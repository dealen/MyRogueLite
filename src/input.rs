//! Keyboard input handling.
//!
//! Two modes, switched automatically:
//!
//! - **Protocol mode** (kitty keyboard protocol): once any key release
//!   event has been observed, the terminal is known to report releases,
//!   so a press holds the direction until its release arrives. No bridge
//!   timers, no repeat-delay hitch, instant stops.
//! - **Fallback mode**: for terminals that never send releases. A fresh
//!   press gets a short bridge so a tap moves only a little; a repeat
//!   within the repeat window marks the key as held and extends the
//!   bridge so holding stays smooth between repeats.
//!
//! Set MYROGUELITE_DEBUG_INPUT=1 to log every key event to
//! myroguelite-input.log in the current directory (used for diagnosing
//! terminal input behavior).

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use std::time::{Duration, Instant};

/// Bridge after a fresh press in fallback mode: a quick tap moves only
/// a fraction of a tile at player speed.
const TAP_BRIDGE: Duration = Duration::from_millis(80);
/// Bridge once repeats prove the key is held in fallback mode: covers
/// the gap between repeat events (~30-50ms) with ample margin.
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
    /// Whether this key is considered held (until release in protocol
    /// mode, or via repeat detection in fallback mode).
    held: bool,
}

#[derive(Default)]
pub struct InputState {
    up: KeyState,
    down: KeyState,
    left: KeyState,
    right: KeyState,
    /// Whether any release event has ever been observed.
    saw_release: bool,
    pub attack: bool,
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
            debug_log(&code, &kind);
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
        let now = Instant::now();
        let protocol = self.saw_release;
        let key = self.slot(dir);
        if protocol {
            // Release events exist: hold until the matching release.
            key.held = true;
        } else {
            // Fallback: a press soon after the previous one is a repeat.
            key.held = key
                .last_event
                .is_some_and(|prev| now.duration_since(prev) < REPEAT_WINDOW);
        }
        key.last_event = Some(now);
    }

    fn on_release(&mut self, dir: Dir) {
        self.saw_release = true;
        let key = self.slot(dir);
        key.last_event = None;
        key.held = false;
    }

    fn active(key: &KeyState, protocol: bool) -> bool {
        match key.last_event {
            None => false,
            // Protocol mode: held until the release event arrives.
            Some(_) if protocol && key.held => true,
            Some(t) => t.elapsed() < if key.held { HELD_BRIDGE } else { TAP_BRIDGE },
        }
    }

    pub fn move_up(&self) -> bool {
        Self::active(&self.up, self.saw_release)
    }
    pub fn move_down(&self) -> bool {
        Self::active(&self.down, self.saw_release)
    }
    pub fn move_left(&self) -> bool {
        Self::active(&self.left, self.saw_release)
    }
    pub fn move_right(&self) -> bool {
        Self::active(&self.right, self.saw_release)
    }

    /// Clear per-frame state. Called after all fixed updates of a frame.
    pub fn end_frame(&mut self) {
        self.attack = false;
    }

    /// Test helper: directly set the held directions (fallback mode).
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
    fn protocol_mode_holds_until_release() {
        let mut input = InputState::default();
        input.on_press(Dir::Up);
        input.on_release(Dir::Up); // first release -> protocol mode
        input.on_press(Dir::Up);

        std::thread::sleep(TAP_BRIDGE + HELD_BRIDGE + Duration::from_millis(40));
        assert!(
            input.move_up(),
            "in protocol mode a press holds with no bridge expiry"
        );
        input.on_release(Dir::Up);
        assert!(!input.move_up(), "release stops instantly");
    }
}
