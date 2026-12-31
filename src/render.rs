//! Rendering: draw the game state to the terminal.

use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

use crate::game::{Game, GameState};
use crate::map::{Tile, MAP_HEIGHT, MAP_WIDTH};

pub fn render(f: &mut Frame, game: &Game) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(MAP_HEIGHT as u16 + 2), // Map + borders
            Constraint::Min(3),                         // HUD
        ])
        .split(f.area());

    render_map(f, game, chunks[0]);
    render_hud(f, game, chunks[1]);

    // Game over overlays
    match game.state {
        GameState::Won => render_game_over(f, game, true),
        GameState::Lost => render_game_over(f, game, false),
        GameState::Playing => {}
    }
}

fn render_map(f: &mut Frame, game: &Game, area: Rect) {
    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::DarkGray));
    let inner = block.inner(area);
    f.render_widget(block, area);

    // Calculate offset to center map if terminal is larger
    let offset_x = inner.width.saturating_sub(MAP_WIDTH as u16) / 2;
    let offset_y = inner.height.saturating_sub(MAP_HEIGHT as u16) / 2;

    let buf = f.buffer_mut();

    // Draw tiles
    for y in 0..MAP_HEIGHT {
        for x in 0..MAP_WIDTH {
            let tile = game.map.get(x, y);
            let (ch, color) = match tile {
                Tile::Wall => ('#', Color::DarkGray),
                Tile::Floor => ('.', Color::Rgb(40, 40, 60)),
            };
            let px = inner.x + offset_x + x as u16;
            let py = inner.y + offset_y + y as u16;
            if px < inner.x + inner.width && py < inner.y + inner.height {
                buf[(px, py)].set_char(ch).set_style(Style::default().fg(color));
            }
        }
    }

    // Draw items (gold)
    for item in &game.items {
        if !item.alive {
            continue;
        }
        draw_entity(buf, inner, offset_x, offset_y, item.x, item.y, '$', Color::Yellow);
    }

    // Draw monsters
    for monster in &game.monsters {
        if !monster.alive {
            continue;
        }
        let color = if monster.aggro { Color::Red } else { Color::Magenta };
        draw_entity(buf, inner, offset_x, offset_y, monster.x, monster.y, 'M', color);
    }

    // Draw player
    if game.player.alive {
        draw_entity(
            buf,
            inner,
            offset_x,
            offset_y,
            game.player.x,
            game.player.y,
            '@',
            Color::Cyan,
        );
    }
}

fn draw_entity(
    buf: &mut ratatui::buffer::Buffer,
    inner: Rect,
    offset_x: u16,
    offset_y: u16,
    x: f64,
    y: f64,
    ch: char,
    color: Color,
) {
    let px = inner.x + offset_x + x as u16;
    let py = inner.y + offset_y + y as u16;
    if px < inner.x + inner.width && py < inner.y + inner.height {
        buf[(px, py)]
            .set_char(ch)
            .set_style(Style::default().fg(color).add_modifier(Modifier::BOLD));
    }
}

fn render_hud(f: &mut Frame, game: &Game, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(2), Constraint::Min(1)])
        .split(area);

    // Stats line
    let hp_pct = game.player.hp as f64 / game.player.max_hp as f64;
    let hp_color = if hp_pct > 0.5 {
        Color::Green
    } else if hp_pct > 0.25 {
        Color::Yellow
    } else {
        Color::Red
    };

    let stats = Line::from(vec![
        Span::styled(" HP: ", Style::default().fg(Color::White)),
        Span::styled(
            format!("{}/{}", game.player.hp, game.player.max_hp),
            Style::default().fg(hp_color).add_modifier(Modifier::BOLD),
        ),
        Span::raw("  "),
        Span::styled("Gold: ", Style::default().fg(Color::White)),
        Span::styled(
            format!("{}", game.gold),
            Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
        ),
        Span::raw("  "),
        Span::styled("Kills: ", Style::default().fg(Color::White)),
        Span::styled(
            format!("{}", game.kills),
            Style::default().fg(Color::Red),
        ),
        Span::raw("  "),
        Span::styled(
            format!("Monsters left: {}", game.monsters.iter().filter(|m| m.alive).count()),
            Style::default().fg(Color::Magenta),
        ),
    ]);

    let stats_widget = Paragraph::new(stats);
    f.render_widget(stats_widget, chunks[0]);

    // Message line
    if game.message_timer > 0.0 {
        let msg = Paragraph::new(game.message.as_str())
            .style(Style::default().fg(Color::Gray));
        f.render_widget(msg, chunks[1]);
    }
}

fn render_game_over(f: &mut Frame, game: &Game, won: bool) {
    let area = f.area();
    let popup = centered_rect(50, 30, area);

    let (title, color) = if won {
        (" Victory! ", Color::Green)
    } else {
        (" Game Over ", Color::Red)
    };

    let block = Block::default()
        .title(title)
        .title_style(Style::default().fg(color).add_modifier(Modifier::BOLD))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(color));

    let text = if won {
        format!(
            "You cleared the dungeon!\n\nGold: {}\nKills: {}\nTime: {:.1}s\n\nPress Q to quit",
            game.gold, game.kills, game.elapsed
        )
    } else {
        format!(
            "You died!\n\nGold: {}\nKills: {}\nTime: {:.1}s\n\nPress Q to quit",
            game.gold, game.kills, game.elapsed
        )
    };

    let paragraph = Paragraph::new(text)
        .block(block)
        .style(Style::default().fg(Color::White));

    f.render_widget(paragraph, popup);
}

fn centered_rect(percent_x: u16, percent_y: u16, area: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(area);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}
