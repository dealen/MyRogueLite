//! Keyboard input handling.
//!
//! Movement uses raw key press/release tracking (kitty keyboard protocol
//! when the terminal supports it) instead of relying on key-repeat events:
//! terminals delay repeats by ~0.5s after the initial press, which made
//! movement feel laggy and stuttery. A bridge timer keeps a direction
//! active between repeats on terminals that don't report key releases,
//! and guarantees a key can never get stuck down.

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use std::time::{Duration, Instant};

/// How long a direction stays active after its last press/repeat event.
/// Bridges the terminal key-repeat delay on terminals without release
/// events. On terminals with release events the stop is instant.
const KEY_BRIDGE: Duration = Duration::from_millis(800);

#[derive(Default)]
pub struct InputState {
    up: Option<Instant>,
    down: Option<Instant>,
    left: Option<Instant>,
    right: Option<Instant>,
    pub attack: bool,
    pub quit: bool,
}

impl InputState {
    /// Poll for pending input events without blocking.
    /// Called once per rendered frame, before the fixed-timestep updates.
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
            let pressed = matches!(kind, KeyEventKind::Press | KeyEventKind::Repeat);
            let released = kind == KeyEventKind::Release;
            if !pressed && !released {
                continue;
            }

            let slot = match code {
                KeyCode::Up | KeyCode::Char('k') | KeyCode::Char('w') => &mut self.up,
                KeyCode::Down | KeyCode::Char('j') | KeyCode::Char('s') => &mut self.down,
                KeyCode::Left | KeyCode::Char('h') | KeyCode::Char('a') => &mut self.left,
                KeyCode::Right | KeyCode::Char('l') | KeyCode::Char('d') => &mut self.right,
                KeyCode::Char(' ') if pressed && modifiers.contains(KeyModifiers::NONE) => {
                    self.attack = true;
                    continue;
                }
                KeyCode::Char('q') | KeyCode::Esc if pressed => {
                    self.quit = true;
                    continue;
                }
                _ => continue,
            };
            *slot = if pressed { Some(Instant::now()) } else { None };
        }
    }

    fn active(slot: &Option<Instant>) -> bool {
        slot.is_some_and(|t| t.elapsed() < KEY_BRIDGE)
    }

    pub fn move_up(&self) -> bool {
        Self::active(&self.up)
    }
    pub fn move_down(&self) -> bool {
        Self::active(&self.down)
    }
    pub fn move_left(&self) -> bool {
        Self::active(&self.left)
    }
    pub fn move_right(&self) -> bool {
        Self::active(&self.right)
    }

    /// Clear per-frame state. Called after all fixed updates of a frame.
    pub fn end_frame(&mut self) {
        self.attack = false;
    }

    /// Test helper: directly set the held directions.
    #[cfg(test)]
    pub fn hold_for_test(&mut self, up: bool, down: bool, left: bool, right: bool) {
        let now = Instant::now();
        self.up = up.then_some(now);
        self.down = down.then_some(now);
        self.left = left.then_some(now);
        self.right = right.then_some(now);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn held_direction_is_active_and_release_clears() {
        let mut input = InputState::default();
        assert!(!input.move_right());

        input.hold_for_test(false, false, false, true);
        assert!(input.move_right());
        assert!(!input.move_left());

        input.hold_for_test(false, false, false, false);
        assert!(!input.move_right());
    }
}
