//! MyRogueLite — a turn-based terminal roguelike
//!
//! A dungeon crawler inspired by classic Rogue, rendered as pixel art
//! with half-block characters. Every action is one turn; sprites slide
//! smoothly between tiles for presentation.

mod game;
mod gfx;
mod input;
mod map;
mod entity;
mod render;
mod sprites;

use std::io::{self, stdout};
use std::time::Duration;
use crossterm::{
    event::{
        DisableMouseCapture, EnableMouseCapture, KeyboardEnhancementFlags,
        PopKeyboardEnhancementFlags, PushKeyboardEnhancementFlags,
    },
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};

use game::Game;

/// Target frame time for 60 FPS
pub const TARGET_FPS: u32 = 60;
pub const FRAME_TIME: Duration = Duration::from_nanos(1_000_000_000 / TARGET_FPS as u64);

fn main() -> io::Result<()> {
    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    // Request raw key press/release events (kitty keyboard protocol) so
    // movement doesn't depend on the terminal's delayed key-repeat.
    // Best effort: unsupported terminals simply ignore the sequence.
    let _ = execute!(
        stdout,
        PushKeyboardEnhancementFlags(
            KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES
                | KeyboardEnhancementFlags::REPORT_EVENT_TYPES
        )
    );
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Run the game
    let result = run_game(&mut terminal);

    // Restore terminal
    let _ = execute!(terminal.backend_mut(), PopKeyboardEnhancementFlags);
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    result
}

fn run_game(terminal: &mut Terminal<CrosstermBackend<io::Stdout>>) -> io::Result<()> {
    let mut game = Game::new();
    let mut last_frame = std::time::Instant::now();

    loop {
        let now = std::time::Instant::now();
        // Real elapsed time drives animations only; gameplay is turn-based.
        // Clamp so a stalled window doesn't fast-forward animations.
        let dt = (now - last_frame).min(Duration::from_millis(100));
        last_frame = now;

        game.input.poll();
        if game.input.quit {
            return Ok(());
        }

        game.update(dt);
        terminal.draw(|f| render::render(f, &mut game))?;

        // Cap the render rate to avoid busy-waiting.
        let elapsed = last_frame.elapsed();
        if elapsed < FRAME_TIME {
            std::thread::sleep(FRAME_TIME - elapsed);
        }
    }
}
