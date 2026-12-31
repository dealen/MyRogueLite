//! Keyboard input handling.

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyModifiers};
use std::time::Duration;

#[derive(Default)]
pub struct InputState {
    pub move_up: bool,
    pub move_down: bool,
    pub move_left: bool,
    pub move_right: bool,
    pub attack: bool,
    pub quit: bool,
}

impl InputState {
    /// Poll for pending input events without blocking.
    /// Called once per rendered frame, before the fixed-timestep updates.
    pub fn poll(&mut self) {
        while event::poll(Duration::ZERO).unwrap_or(false) {
            if let Ok(Event::Key(KeyEvent {
                code, modifiers, ..
            })) = event::read()
            {
                match code {
                    KeyCode::Char('q') => self.quit = true,
                    KeyCode::Esc => self.quit = true,
                    KeyCode::Up | KeyCode::Char('k') => self.move_up = true,
                    KeyCode::Down | KeyCode::Char('j') => self.move_down = true,
                    KeyCode::Left | KeyCode::Char('h') => self.move_left = true,
                    KeyCode::Right | KeyCode::Char('l') => self.move_right = true,
                    KeyCode::Char('w') => self.move_up = true,
                    KeyCode::Char('s') => self.move_down = true,
                    KeyCode::Char('a') => self.move_left = true,
                    KeyCode::Char('d') => self.move_right = true,
                    KeyCode::Char(' ') => {
                        if modifiers.contains(KeyModifiers::NONE) {
                            self.attack = true;
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    /// Clear per-frame state. Called after all fixed updates of a frame,
    /// so no keypress is lost between updates.
    pub fn end_frame(&mut self) {
        self.move_up = false;
        self.move_down = false;
        self.move_left = false;
        self.move_right = false;
        self.attack = false;
    }
}
