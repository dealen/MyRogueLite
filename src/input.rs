//! Keyboard input handling.
//!
//! Movement uses raw key press/release tracking (kitty keyboard protocol
//! when the terminal supports it) instead of relying on key-repeat events:
//! terminals delay repeats by ~0.5s after the initial press, which made
//! movement feel laggy and stuttery.
//!
//! Because terminals without release events can't distinguish a quick tap
//! from a held key during the initial repeat delay, the bridge is
//! adaptive:
//! - a fresh press gets a short bridge, so a tap moves about one tile;
//! - once a repeat event arrives within the repeat window, the key is
//!   considered held and gets a longer bridge, so holding stays smooth;
//! - a release event (kitty protocol) stops movement instantly and clears
//!   the repeat history, so the next press is always treated as fresh.

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use std::time::{Duration, Instant};

/// Bridge after a fresh press: a quick tap moves ~1 tile at player speed.
const TAP_BRIDGE: Duration = Duration::from_millis(120);
/// Bridge once repeats prove the key is held: covers the gap between
/// repeat events (~30-50ms) with ample margin.
const HELD_BRIDGE: Duration = Duration::from_millis(250);
/// A press arriving within this window after the previous one for the
/// same direction counts as a repeat (covers the initial repeat delay).
const REPEAT_WINDOW: Duration = Duration::from_millis(700);

#[derive(Clone, Copy)]
enum Dir {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Default)]
struct KeyState {
    last_event: Option<Instant>,
    /// Whether repeats have proven this key is being held.
    held: bool,
}

#[derive(Default)]
pub struct InputState {
    up: KeyState,
    down: KeyState,
    left: KeyState,
    right: KeyState,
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

            let dir = match code {
                KeyCode::Up | KeyCode::Char('k') | KeyCode::Char('w') => Dir::Up,
                KeyCode::Down | KeyCode::Char('j') | KeyCode::Char('s') => Dir::Down,
                KeyCode::Left | KeyCode::Char('h') | KeyCode::Char('a') => Dir::Left,
                KeyCode::Right | KeyCode::Char('l') | KeyCode::Char('d') => Dir::Right,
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
            if pressed {
                self.on_press(dir);
            } else {
                self.on_release(dir);
            }
        }
    }

    fn slot(&mut self, dir: Dir) -> &mut KeyState {
        match dir {
            Dir::Up => &mut self.up,
            Dir::Down => &mut self.down,
            Dir::Left => &mut self.left,
            Dir::Right => &mut self.right,
        }
    }

    fn on_press(&mut self, dir: Dir) {
        let key = self.slot(dir);
        let now = Instant::now();
        // A press soon after the previous one for this direction is a
        // repeat: the key is being held, not tapped.
        key.held = key
            .last_event
            .is_some_and(|prev| now.duration_since(prev) < REPEAT_WINDOW);
        key.last_event = Some(now);
    }

    fn on_release(&mut self, dir: Dir) {
        let key = self.slot(dir);
        key.last_event = None;
        key.held = false;
    }

    fn active(key: &KeyState) -> bool {
        key.last_event.is_some_and(|t| {
            t.elapsed() < if key.held { HELD_BRIDGE } else { TAP_BRIDGE }
        })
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
        for (dir, on) in [
            (Dir::Up, up),
            (Dir::Down, down),
            (Dir::Left, left),
            (Dir::Right, right),
        ] {
            let key = self.slot(dir);
            key.last_event = on.then_some(now);
            key.held = on;
        }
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

    #[test]
    fn release_stops_instantly() {
        let mut input = InputState::default();
        input.on_press(Dir::Right);
        assert!(input.move_right());
        input.on_release(Dir::Right);
        assert!(!input.move_right(), "release should stop movement at once");
    }

    #[test]
    fn fresh_tap_expires_quickly() {
        let mut input = InputState::default();
        input.on_press(Dir::Up);
        assert!(input.move_up());
        std::thread::sleep(TAP_BRIDGE + Duration::from_millis(40));
        assert!(!input.move_up(), "a tap should stop after the short bridge");
    }

    #[test]
    fn repeats_extend_the_bridge() {
        let mut input = InputState::default();
        input.on_press(Dir::Up);
        input.on_press(Dir::Up); // repeat within the window -> held
        std::thread::sleep(TAP_BRIDGE + Duration::from_millis(40));
        assert!(input.move_up(), "a held key should still be active");
        std::thread::sleep(HELD_BRIDGE + Duration::from_millis(40));
        assert!(!input.move_up(), "movement stops after repeats stop");
    }

    #[test]
    fn release_resets_repeat_history() {
        let mut input = InputState::default();
        input.on_press(Dir::Up);
        input.on_press(Dir::Up);
        input.on_release(Dir::Up);
        input.on_press(Dir::Up); // fresh press again, not a repeat
        std::thread::sleep(TAP_BRIDGE + Duration::from_millis(40));
        assert!(
            !input.move_up(),
            "press after release should use the short tap bridge"
        );
    }
}
