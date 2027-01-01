//! Rendering: pixel-art world canvas, half-block presentation, and HUD.

use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

use crate::entity::{Entity, ATTACK_ANIM_TIME, MONSTER_LUNGE_TIME};
use crate::game::{Game, GameState};
use crate::gfx::{present, Canvas, Rgb, Sprite};
use crate::map::{Map, Tile, MAP_HEIGHT, MAP_WIDTH};
use crate::sprites::*;

const HUD_HEIGHT: u16 = 3;
const HUD_BG: Color = Color::Rgb(14, 14, 22);
const TEXT: Color = Color::Rgb(200, 200, 216);
const TEXT_DIM: Color = Color::Rgb(110, 110, 132);

pub fn render(f: &mut Frame, game: &mut Game) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(1), Constraint::Length(HUD_HEIGHT)])
        .split(f.area());

    let map_area = chunks[0];
    let hud_area = chunks[1];

    // Draw the whole world into a pixel canvas.
    let mut canvas = Canvas::new(
        MAP_WIDTH as i32 * TILE_PX,
        MAP_HEIGHT as i32 * TILE_PX,
    );
    draw_map(&mut canvas, &game.map);
    draw_entities(&mut canvas, game);

    // Camera follows the player, then blit the visible region.
    update_camera(game, map_area);
    present(
        &canvas,
        game.cam_x.round() as i32,
        game.cam_y.round() as i32,
        map_area,
        f.buffer_mut(),
    );

    render_hud(f, game, hud_area);

    match game.state {
        GameState::Won => render_game_over(f, game, true),
        GameState::Lost => render_game_over(f, game, false),
        GameState::Playing => {}
    }
}

// -- World ------------------------------------------------------------------

fn draw_map(canvas: &mut Canvas, map: &Map) {
    let cap = (TILE_PX / 4).max(1);
    let t = TILE_PX as u32;
    for ty in 0..MAP_HEIGHT as i32 {
        for tx in 0..MAP_WIDTH as i32 {
            let px = tx * TILE_PX;
            let py = ty * TILE_PX;
            match map.get(tx as usize, ty as usize) {
                Tile::Floor => {
                    let base = if (tx + ty) % 2 == 0 { FLOOR_A } else { FLOOR_B };
                    canvas.fill_rect(px, py, TILE_PX, TILE_PX, base);
                    // Deterministic speckles so the floor has texture but
                    // never flickers between frames.
                    let h = hash(tx, ty);
                    if h % 4 == 0 {
                        canvas.set(
                            px + (h % t) as i32,
                            py + ((h / t) % t) as i32,
                            FLOOR_SPECK,
                        );
                        canvas.set(
                            px + ((h / 64) % t) as i32,
                            py + ((h / 512) % t) as i32,
                            FLOOR_SPECK,
                        );
                    }
                }
                Tile::Wall => {
                    canvas.fill_rect(px, py, TILE_PX, TILE_PX, WALL);
                    // Brick texture: a mortar line across the middle.
                    canvas.fill_rect(px, py + TILE_PX / 2, TILE_PX, 1, WALL_MORTAR);
                    // Fake depth: lit cap where the wall faces open floor
                    // to the north, shadow where it meets floor to the south.
                    if map.get(tx as usize, (ty - 1) as usize) == Tile::Floor {
                        canvas.fill_rect(px, py, TILE_PX, cap, WALL_TOP);
                    }
                    if map.get(tx as usize, (ty + 1) as usize) == Tile::Floor {
                        canvas.fill_rect(px, py + TILE_PX - cap, TILE_PX, cap, WALL_BOTTOM);
                    }
                }
            }
        }
    }
}

fn draw_entities(canvas: &mut Canvas, game: &Game) {
    let gold = gold_sprite();
    let gold_dim = gold_sprite_dim();
    let monster = monster_sprite();
    let player_stand = player_sprite();
    let player_walk_a = player_walk_a();
    let player_walk_b = player_walk_b();

    for item in &game.items {
        if item.alive {
            // Twinkle: alternate the sparkle pixel twice a second.
            let sprite = if (item.anim_time % 1.0) < 0.5 {
                &gold
            } else {
                &gold_dim
            };
            blit_centered(canvas, sprite, item.vis_x, item.vis_y, 0, 0, None);
        }
    }
    for m in &game.monsters {
        if !m.alive {
            continue;
        }
        let tint = if m.flash > 0.0 { Some(FLASH) } else { None };
        // Attack lunge: dart towards the player and back.
        let (mut ox, mut oy) = (0, 0);
        if m.attack_anim > 0.0 {
            let t = 1.0 - m.attack_anim / MONSTER_LUNGE_TIME;
            let lunge = (t * std::f64::consts::PI).sin() * (TILE_PX as f64 * 0.4);
            let dx = game.player.x - m.x;
            let dy = game.player.y - m.y;
            let len = (dx * dx + dy * dy).sqrt();
            if len > 0.0 {
                ox = (dx / len * lunge).round() as i32;
                oy = (dy / len * lunge).round() as i32;
            }
        }
        // Hop while moving.
        if m.moving && (m.walk_phase % 2.0) >= 1.0 {
            oy -= (TILE_PX / 4).max(1);
        }
        blit_centered(canvas, &monster, m.vis_x, m.vis_y, ox, oy, tint);
    }
    if game.player.alive {
        let p = &game.player;
        let tint = if p.flash > 0.0 { Some(FLASH) } else { None };
        let (sprite, bob) = if p.moving {
            // Two-frame walk cycle; the passing frame bobs up a little.
            if (p.walk_phase % 2.0) < 1.0 {
                (&player_walk_a, 0)
            } else {
                (&player_walk_b, -(TILE_PX / 4).max(1))
            }
        } else {
            // Idle: gentle breathing bob on a slow cycle.
            let breathe = if (p.anim_time % 1.6) < 0.8 { 0 } else { -1 };
            (&player_stand, breathe)
        };
        blit_centered(canvas, sprite, p.vis_x, p.vis_y, 0, bob, tint);
        draw_sword_swing(canvas, p);
    }
}

/// Draw the player's sword swing: a blade sweeping in an arc around the
/// locked swing direction, with a fading slash trail behind it.
/// All distances scale with TILE_PX so the sword matches the zoom level.
fn draw_sword_swing(canvas: &mut Canvas, p: &Entity) {
    if p.attack_anim <= 0.0 {
        return;
    }
    let t = 1.0 - p.attack_anim / ATTACK_ANIM_TIME; // 0..1 progress
    let base = p.swing_y.atan2(p.swing_x);
    const SWEEP: f64 = 2.4; // total arc in radians (~140 degrees)
    let angle = base - SWEEP / 2.0 + SWEEP * t;

    let cx = p.vis_x * TILE_PX as f64;
    let cy = p.vis_y * TILE_PX as f64;
    let (cos, sin) = (angle.cos(), angle.sin());

    let hilt_r = TILE_PX as f64 * 0.5;
    let blade_start = TILE_PX as f64 * 0.625;
    let blade_end = TILE_PX as f64 * 1.5;

    // Slash trail: fading arc pixels behind the blade tip.
    for (k, color) in SWORD_TRAIL.iter().enumerate() {
        let a = angle - (k as f64 + 1.0) * 0.14;
        let px = (cx + a.cos() * blade_end).round() as i32;
        let py = (cy + a.sin() * blade_end).round() as i32;
        canvas.set(px, py, *color);
    }
    // Blade: a two-pixel-thick line along the swing angle.
    let mut r = blade_start;
    while r <= blade_end {
        let bx = cx + cos * r;
        let by = cy + sin * r;
        canvas.set(bx.round() as i32, by.round() as i32, BLADE);
        canvas.set((bx - sin).round() as i32, (by + cos).round() as i32, BLADE);
        r += 1.0;
    }
    // Hilt, at the base of the blade.
    canvas.set(
        (cx + cos * hilt_r).round() as i32,
        (cy + sin * hilt_r).round() as i32,
        HILT,
    );
}

/// Blit a sprite centered on a position given in tile coordinates,
/// with an additional pixel offset (walk bob, attack lunge).
fn blit_centered(
    canvas: &mut Canvas,
    sprite: &Sprite,
    tx: f64,
    ty: f64,
    off_x: i32,
    off_y: i32,
    tint: Option<Rgb>,
) {
    let cx = (tx * TILE_PX as f64).round() as i32 + off_x;
    let cy = (ty * TILE_PX as f64).round() as i32 + off_y;
    canvas.blit(sprite, cx - sprite.w / 2, cy - sprite.h / 2, tint);
}

fn update_camera(game: &mut Game, area: Rect) {
    let view_w = area.width as f64;
    let view_h = area.height as f64 * 2.0;
    let map_w = (MAP_WIDTH as i32 * TILE_PX) as f64;
    let map_h = (MAP_HEIGHT as i32 * TILE_PX) as f64;

    let px = game.player.vis_x * TILE_PX as f64;
    let py = game.player.vis_y * TILE_PX as f64;

    let target_x = if map_w <= view_w {
        (map_w - view_w) / 2.0
    } else {
        (px - view_w / 2.0).clamp(0.0, map_w - view_w)
    };
    let target_y = if map_h <= view_h {
        (map_h - view_h) / 2.0
    } else {
        (py - view_h / 2.0).clamp(0.0, map_h - view_h)
    };

    if !game.cam_ready {
        game.cam_x = target_x;
        game.cam_y = target_y;
        game.cam_ready = true;
    } else {
        // Smooth follow; the game runs at a fixed 60 FPS so a per-frame
        // lerp is fine here.
        game.cam_x += (target_x - game.cam_x) * 0.25;
        game.cam_y += (target_y - game.cam_y) * 0.25;
    }
}

fn hash(x: i32, y: i32) -> u32 {
    let mut h = (x as u32).wrapping_mul(73856093) ^ (y as u32).wrapping_mul(19349663);
    h ^= h >> 13;
    h = h.wrapping_mul(0x5bd1e995);
    h ^ (h >> 15)
}

// -- HUD --------------------------------------------------------------------

fn render_hud(f: &mut Frame, game: &Game, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Min(0),
        ])
        .split(area);

    let base = Style::default().bg(HUD_BG);

    // Line 1: HP bar + gold + kills + monsters left.
    let hp_ratio = game.player.hp as f64 / game.player.max_hp as f64;
    let bar_width = 20;
    let filled = (hp_ratio * bar_width as f64).round() as usize;
    let hp_color = if hp_ratio > 0.5 {
        Color::Rgb(80, 220, 120)
    } else if hp_ratio > 0.25 {
        Color::Rgb(240, 200, 60)
    } else {
        Color::Rgb(240, 80, 80)
    };
    let monsters_left = game.monsters.iter().filter(|m| m.alive).count();

    let stats = Line::from(vec![
        Span::styled(" HP ", base.fg(TEXT_DIM)),
        Span::styled("█".repeat(filled), base.fg(hp_color)),
        Span::styled(
            "░".repeat(bar_width - filled),
            base.fg(Color::Rgb(55, 55, 75)),
        ),
        Span::styled(
            format!(" {:>3}/{:<3}", game.player.hp, game.player.max_hp),
            base.fg(TEXT),
        ),
        Span::raw("   "),
        Span::styled("◆ ", base.fg(GOLD.to_color())),
        Span::styled(format!("{:<5}", game.gold), base.fg(Color::Rgb(255, 230, 140))),
        Span::raw("  "),
        Span::styled("☠ ", base.fg(Color::Rgb(255, 90, 90))),
        Span::styled(format!("{:<4}", game.kills), base.fg(TEXT)),
        Span::raw("  "),
        Span::styled(
            format!("Goblins left: {}", monsters_left),
            base.fg(Color::Rgb(140, 240, 160)),
        ),
        Span::raw("  "),
        Span::styled(format!("Turn {}", game.turns), base.fg(TEXT_DIM)),
    ]);
    f.render_widget(Paragraph::new(stats).style(base), chunks[0]);

    // Line 2: message log.
    if game.message_timer > 0.0 {
        f.render_widget(
            Paragraph::new(game.message.as_str())
                .style(base.fg(TEXT_DIM).add_modifier(Modifier::ITALIC)),
            chunks[1],
        );
    }

    // Line 3: controls hint.
    f.render_widget(
        Paragraph::new("WASD/arrows step (hold to walk)  ·  SPACE swing  ·  . wait  ·  Q quit")
            .style(base.fg(Color::Rgb(70, 70, 92))),
        chunks[2],
    );
}

fn render_game_over(f: &mut Frame, game: &Game, won: bool) {
    let area = f.area();
    let popup = centered_rect(50, 40, area);

    let (title, color) = if won {
        (" Victory! ", Color::Rgb(80, 220, 120))
    } else {
        (" Game Over ", Color::Rgb(240, 80, 80))
    };

    let block = Block::default()
        .title(title)
        .title_style(Style::default().fg(color).add_modifier(Modifier::BOLD))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(color))
        .style(Style::default().bg(Color::Rgb(10, 10, 18)));

    let text = if won {
        format!(
            "You cleared the dungeon!\n\n◆ Gold: {}\n☠ Kills: {}\nTurns: {}\n\nPress Q to quit",
            game.gold, game.kills, game.turns
        )
    } else {
        format!(
            "You died!\n\n◆ Gold: {}\n☠ Kills: {}\nTurns: {}\n\nPress Q to quit",
            game.gold, game.kills, game.turns
        )
    };

    f.render_widget(
        Paragraph::new(text)
            .block(block)
            .style(Style::default().fg(TEXT).bg(Color::Rgb(10, 10, 18))),
        popup,
    );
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

// -- Tests ------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::{backend::TestBackend, Terminal};

    fn draw_frame(width: u16, height: u16) -> Terminal<TestBackend> {
        let backend = TestBackend::new(width, height);
        let mut terminal = Terminal::new(backend).unwrap();
        let mut game = Game::new();
        terminal.draw(|f| render(f, &mut game)).unwrap();
        terminal
    }

    fn buffer_text(terminal: &Terminal<TestBackend>) -> String {
        terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(|c| c.symbol())
            .collect::<Vec<_>>()
            .concat()
    }

    #[test]
    fn renders_half_blocks_and_hud() {
        let terminal = draw_frame(100, 30);
        let text = buffer_text(&terminal);
        assert!(text.contains('▀'), "expected half-block pixels");
        assert!(text.contains("HP"), "expected HP bar in HUD");
        assert!(text.contains("Turn"), "expected turn counter in HUD");
        assert!(text.contains("WASD"), "expected controls hint");
    }

    #[test]
    fn renders_tiny_terminal_without_panicking() {
        draw_frame(15, 5);
        draw_frame(8, 3);
    }

    #[test]
    fn renders_large_terminal_without_panicking() {
        draw_frame(220, 70);
    }

    /// Drives the real loop (input -> update -> render) for 120 frames,
    /// the same way main.rs does, and checks turns and rendering.
    #[test]
    fn simulates_120_frames_end_to_end() {
        let backend = TestBackend::new(100, 30);
        let mut terminal = Terminal::new(backend).unwrap();
        let mut game = Game::new();
        // Survive any number of goblin retaliations during the test.
        game.player.hp = 1_000_000;
        game.player.max_hp = 1_000_000;

        for _ in 0..120 {
            game.input.push_for_test(crate::input::Action::Wait);
            game.update(crate::FRAME_TIME);
            terminal.draw(|f| render(f, &mut game)).unwrap();
        }

        assert_eq!(
            game.turns, 15,
            "120 frames with one action every 8 frames should give 15 turns"
        );
        let text = buffer_text(&terminal);
        assert!(text.contains('▀'), "frames should render half blocks");
        assert!(text.contains("HP"), "HUD should still render");
        assert!(text.contains("Turn"), "HUD should count turns");
    }

    #[test]
    fn player_sprite_is_drawn_at_player_position() {
        let game = Game::new();
        let mut canvas = Canvas::new(
            MAP_WIDTH as i32 * TILE_PX,
            MAP_HEIGHT as i32 * TILE_PX,
        );
        draw_map(&mut canvas, &game.map);
        draw_entities(&mut canvas, &game);

        let cx = (game.player.vis_x * TILE_PX as f64).round() as i32;
        let cy = (game.player.vis_y * TILE_PX as f64).round() as i32;
        // Player art row 0 is ".hhhh." -> first hair pixel at offset
        // (1, 0); the 6x8 sprite's top-left is (cx - 3, cy - 4).
        assert_eq!(canvas.get(cx - 3 + 1, cy - 4), PLAYER_HAIR);
        // Row 2 is ".ffff." -> face pixel at offset (1, 2).
        assert_eq!(canvas.get(cx - 3 + 1, cy - 4 + 2), PLAYER_FACE);
    }

    /// Renders the whole world canvas as text so the pixel art can be
    /// eyeballed in `cargo test -- --nocapture` output.
    #[test]
    fn print_world_preview() {
        let game = Game::new();
        let mut canvas = Canvas::new(
            MAP_WIDTH as i32 * TILE_PX,
            MAP_HEIGHT as i32 * TILE_PX,
        );
        draw_map(&mut canvas, &game.map);
        draw_entities(&mut canvas, &game);

        let mut out = String::new();
        // Downsample by 2 so the preview stays a readable size at high zoom.
        for y in (0..canvas.h).step_by(2) {
            let mut row = String::new();
            for x in (0..canvas.w).step_by(2) {
                row.push(pixel_char(canvas.get(x, y)));
            }
            out.push_str(&row);
            out.push('\n');
        }
        println!("\n{out}");
        assert!(!out.contains('?'), "unexpected color in canvas");
        assert!(!out.contains('!'), "undrawn pixel in canvas");
        assert!(out.contains('P'), "player not visible");
        assert!(out.contains('M'), "no monster visible");
    }

    fn pixel_char(c: Rgb) -> char {
        if c == BLADE {
            return 'B';
        }
        if c == HILT {
            return 'H';
        }
        if let Some(i) = SWORD_TRAIL.iter().position(|&t| t == c) {
            return char::from(b'1' + i as u8);
        }
        match c {
            WALL | WALL_MORTAR => '#',
            WALL_TOP => '=',
            WALL_BOTTOM => 'v',
            FLOOR_A | FLOOR_B => ' ',
            FLOOR_SPECK => '.',
            PLAYER_HAIR | PLAYER_FACE | PLAYER_EYE | PLAYER_TUNIC
            | PLAYER_TUNIC_SHADE | PLAYER_BELT | PLAYER_LEGS => 'P',
            MONSTER_BODY | MONSTER_EYES | MONSTER_TEETH => 'M',
            GOLD | GOLD_SPARKLE => 'G',
            Rgb::BLACK => '!',
            _ => '?',
        }
    }

    fn blade_pixels(game: &Game) -> Vec<(i32, i32)> {
        let mut canvas = Canvas::new(
            MAP_WIDTH as i32 * TILE_PX,
            MAP_HEIGHT as i32 * TILE_PX,
        );
        draw_map(&mut canvas, &game.map);
        draw_entities(&mut canvas, game);
        let mut out = Vec::new();
        for y in 0..canvas.h {
            for x in 0..canvas.w {
                if canvas.get(x, y) == BLADE {
                    out.push((x, y));
                }
            }
        }
        out
    }

    #[test]
    fn swing_sweeps_blade_across_arc() {
        let mut game = Game::new();
        game.player.swing_x = 1.0;
        game.player.swing_y = 0.0;

        game.player.attack_anim = ATTACK_ANIM_TIME; // t = 0 (swing start)
        let start = blade_pixels(&game);
        game.player.attack_anim = ATTACK_ANIM_TIME * 0.01; // t ~ 1 (swing end)
        let end = blade_pixels(&game);

        assert!(!start.is_empty(), "blade should be visible at swing start");
        assert!(!end.is_empty(), "blade should be visible at swing end");
        assert_ne!(start, end, "blade should move during the swing");

        // Facing right: the swing starts above the player and ends below.
        let cy = (game.player.y * TILE_PX as f64).round() as i32;
        assert!(start.iter().all(|&(_, y)| y < cy), "swing should start high");
        assert!(end.iter().all(|&(_, y)| y > cy), "swing should end low");
    }

    #[test]
    fn no_sword_pixels_when_idle() {
        let game = Game::new();
        assert!(blade_pixels(&game).is_empty());
    }

    #[test]
    fn walk_frames_differ_clearly() {
        let a = player_walk_a();
        let b = player_walk_b();
        let mut diff = 0;
        for y in 0..a.h {
            for x in 0..a.w {
                if a.get(x, y) != b.get(x, y) {
                    diff += 1;
                }
            }
        }
        assert!(
            diff >= 4,
            "walk frames should differ in several pixels, got {diff}"
        );
    }

    /// Prints the sword swing at five points in the arc so the animation
    /// can be eyeballed in `cargo test -- --nocapture` output.
    #[test]
    fn print_swing_preview() {
        let mut game = Game::new();
        game.player.swing_x = 1.0;
        game.player.swing_y = 0.0;
        let cx = (game.player.x * TILE_PX as f64).round() as i32;
        let cy = (game.player.y * TILE_PX as f64).round() as i32;

        for step in 0..5 {
            let t = step as f64 / 4.0 * 0.98;
            game.player.attack_anim = ATTACK_ANIM_TIME * (1.0 - t);
            let mut canvas = Canvas::new(
                MAP_WIDTH as i32 * TILE_PX,
                MAP_HEIGHT as i32 * TILE_PX,
            );
            draw_map(&mut canvas, &game.map);
            draw_entities(&mut canvas, &game);

            println!("\n--- swing t={t:.2} (B=blade H=hilt 1-5=trail) ---");
            for y in (cy - 14)..(cy + 14) {
                let mut row = String::new();
                for x in (cx - 10)..(cx + 22) {
                    row.push(pixel_char(canvas.get(x, y)));
                }
                println!("{row}");
            }
        }
    }
}
