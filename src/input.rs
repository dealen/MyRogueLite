//! Keyboard input handling.
//!
//! The game is turn-based, so input is purely event-based: every key
//! press (or repeat, when a key is held) queues exactly one action.
//! There are no bridge timers and no dependence on key-release events,
//! so input behaves identically on every terminal.
//!
//! Set MYROGUELITE_DEBUG_INPUT=1 to log every key event to
//! myroguelite-input.log in the current directory.

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// One grid step; dx and dy are each -1, 0 or 1.
    Step(i32, i32),
    /// Swing the sword in the facing direction.
    Attack,
    /// Pass the turn without acting.
    Wait,
}

#[derive(Default)]
pub struct InputState {
    actions: Vec<Action>,
    pub quit: bool,
}

fn debug_enabled() -> bool {
    static DEBUG: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *DEBUG.get_or_init(|| std::env::var_os("MYROGUELITE_DEBUG_INPUT").is_some())
}

fn debug_log(code: &KeyCode, kind: &KeyEventKind) {
    if !debug_enabled() {
        return;
    }
    use std::io::Write;
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open("myroguelite-input.log")
    {
        let _ = writeln!(f, "{kind:?} {code:?}");
    }
}

impl InputState {
    /// Poll for pending input events without blocking.
    /// Called once per rendered frame, before the game update.
    pub fn poll(&mut self) {
        while event::poll(Duration::ZERO).unwrap_or(false) {
            let Ok(Event::Key(KeyEvent {
                code,
                kind,
                modifiers,
                ..
            })) = event::read()
            else {
                continue;
            };
            debug_log(&code, &kind);
            self.handle_key(code, kind, modifiers);
        }
    }

    fn handle_key(&mut self, code: KeyCode, kind: KeyEventKind, modifiers: KeyModifiers) {
        // Act on presses and repeats (holding a key keeps walking);
        // releases are irrelevant in a turn-based game.
        if kind == KeyEventKind::Release {
            return;
        }
        match code {
            KeyCode::Up | KeyCode::Char('k') | KeyCode::Char('w') => {
                self.actions.push(Action::Step(0, -1))
            }
            KeyCode::Down | KeyCode::Char('j') | KeyCode::Char('s') => {
                self.actions.push(Action::Step(0, 1))
            }
            KeyCode::Left | KeyCode::Char('h') | KeyCode::Char('a') => {
                self.actions.push(Action::Step(-1, 0))
            }
            KeyCode::Right | KeyCode::Char('l') | KeyCode::Char('d') => {
                self.actions.push(Action::Step(1, 0))
            }
            KeyCode::Char('y') => self.actions.push(Action::Step(-1, -1)),
            KeyCode::Char('u') => self.actions.push(Action::Step(1, -1)),
            KeyCode::Char('b') => self.actions.push(Action::Step(-1, 1)),
            KeyCode::Char('n') => self.actions.push(Action::Step(1, 1)),
            KeyCode::Char(' ') if modifiers.contains(KeyModifiers::NONE) => {
                self.actions.push(Action::Attack)
            }
            KeyCode::Char('.') | KeyCode::Char('5') => self.actions.push(Action::Wait),
            KeyCode::Char('q') | KeyCode::Esc => self.quit = true,
            _ => {}
        }
    }

    /// Drain the queued actions. Called once per frame by the game.
    pub fn take_actions(&mut self) -> Vec<Action> {
        std::mem::take(&mut self.actions)
    }

    /// Test helper: queue an action directly.
    #[cfg(test)]
    pub fn push_for_test(&mut self, action: Action) {
        self.actions.push(action);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn press_queues_exactly_one_step() {
        let mut input = InputState::default();
        input.handle_key(KeyCode::Char('w'), KeyEventKind::Press, KeyModifiers::NONE);
        assert_eq!(input.take_actions(), vec![Action::Step(0, -1)]);
        assert!(input.take_actions().is_empty(), "queue should be drained");
    }

    #[test]
    fn repeats_keep_walking_and_releases_do_nothing() {
        let mut input = InputState::default();
        input.handle_key(KeyCode::Char('d'), KeyEventKind::Press, KeyModifiers::NONE);
        input.handle_key(KeyCode::Char('d'), KeyEventKind::Repeat, KeyModifiers::NONE);
        input.handle_key(KeyCode::Char('d'), KeyEventKind::Release, KeyModifiers::NONE);
        assert_eq!(
            input.take_actions(),
            vec![Action::Step(1, 0), Action::Step(1, 0)]
        );
    }

    #[test]
    fn attack_wait_diagonals_and_quit() {
        let mut input = InputState::default();
        input.handle_key(KeyCode::Char(' '), KeyEventKind::Press, KeyModifiers::NONE);
        input.handle_key(KeyCode::Char('.'), KeyEventKind::Press, KeyModifiers::NONE);
        input.handle_key(KeyCode::Char('y'), KeyEventKind::Press, KeyModifiers::NONE);
        input.handle_key(KeyCode::Char('n'), KeyEventKind::Press, KeyModifiers::NONE);
        assert_eq!(
            input.take_actions(),
            vec![
                Action::Attack,
                Action::Wait,
                Action::Step(-1, -1),
                Action::Step(1, 1),
            ]
        );

        input.handle_key(KeyCode::Char('q'), KeyEventKind::Press, KeyModifiers::NONE);
        assert!(input.quit);
    }

    #[test]
    fn arrow_keys_work() {
        let mut input = InputState::default();
        input.handle_key(KeyCode::Up, KeyEventKind::Press, KeyModifiers::NONE);
        input.handle_key(KeyCode::Left, KeyEventKind::Press, KeyModifiers::NONE);
        assert_eq!(
            input.take_actions(),
            vec![Action::Step(0, -1), Action::Step(-1, 0)]
        );
    }
}
