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
use std::collections::VecDeque;
use std::time::Duration;

/// Maximum number of buffered actions. Held-key repeats beyond this are
/// discarded: the game only needs "the key is still down" signals, not
/// every repeat, and a capped queue means releasing a key stops you
/// within a step or two instead of draining a long backlog.
const MAX_QUEUED_ACTIONS: usize = 2;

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
    actions: VecDeque<Action>,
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
                self.push(Action::Step(0, -1))
            }
            KeyCode::Down | KeyCode::Char('j') | KeyCode::Char('s') => {
                self.push(Action::Step(0, 1))
            }
            KeyCode::Left | KeyCode::Char('h') | KeyCode::Char('a') => {
                self.push(Action::Step(-1, 0))
            }
            KeyCode::Right | KeyCode::Char('l') | KeyCode::Char('d') => {
                self.push(Action::Step(1, 0))
            }
            KeyCode::Char('y') => self.push(Action::Step(-1, -1)),
            KeyCode::Char('u') => self.push(Action::Step(1, -1)),
            KeyCode::Char('b') => self.push(Action::Step(-1, 1)),
            KeyCode::Char('n') => self.push(Action::Step(1, 1)),
            KeyCode::Char(' ') if modifiers.contains(KeyModifiers::NONE) => {
                self.push(Action::Attack)
            }
            KeyCode::Char('.') | KeyCode::Char('5') => self.push(Action::Wait),
            KeyCode::Char('q') | KeyCode::Esc => self.quit = true,
            _ => {}
        }
    }

    /// Queue an action, dropping it if the backlog is full.
    fn push(&mut self, action: Action) {
        if self.actions.len() < MAX_QUEUED_ACTIONS {
            self.actions.push_back(action);
        }
    }

    /// Pop the oldest queued action, if any. The game calls this at most
    /// once per step interval to keep walking speed independent of the
    /// terminal's key-repeat rate.
    pub fn pop_action(&mut self) -> Option<Action> {
        self.actions.pop_front()
    }

    /// Drop all queued actions (used when the game ends).
    pub fn clear_actions(&mut self) {
        self.actions.clear();
    }

    /// Test helper: queue an action directly.
    #[cfg(test)]
    pub fn push_for_test(&mut self, action: Action) {
        self.push(action);
    }

    /// Test helper: number of queued actions.
    #[cfg(test)]
    pub fn queued(&self) -> usize {
        self.actions.len()
    }

    /// Test helper: drain the queue into a Vec.
    #[cfg(test)]
    pub fn take_actions(&mut self) -> Vec<Action> {
        self.actions.drain(..).collect()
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
        assert_eq!(
            input.take_actions(),
            vec![Action::Attack, Action::Wait]
        );

        input.handle_key(KeyCode::Char('y'), KeyEventKind::Press, KeyModifiers::NONE);
        input.handle_key(KeyCode::Char('n'), KeyEventKind::Press, KeyModifiers::NONE);
        assert_eq!(
            input.take_actions(),
            vec![Action::Step(-1, -1), Action::Step(1, 1)]
        );

        input.handle_key(KeyCode::Char('q'), KeyEventKind::Press, KeyModifiers::NONE);
        assert!(input.quit);
    }

    #[test]
    fn queue_is_capped_so_repeats_cannot_backlog() {
        let mut input = InputState::default();
        for _ in 0..10 {
            input.handle_key(KeyCode::Char('w'), KeyEventKind::Repeat, KeyModifiers::NONE);
        }
        assert_eq!(
            input.queued(),
            MAX_QUEUED_ACTIONS,
            "repeats beyond the cap should be discarded"
        );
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
