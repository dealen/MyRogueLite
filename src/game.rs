//! Core game state and turn logic.
//!
//! Turn-based rules: each player action (step, swing, wait) consumes one
//! turn, after which every monster takes its turn. Bumping a wall only
//! changes facing and is free. Logical positions move in whole-tile
//! steps; rendered positions ease toward them for smooth visuals.

use std::time::Duration;
use crate::entity::*;
use crate::input::{Action, InputState};
use crate::map::Map;

/// Minimum seconds between processed actions. Held-key walking runs at
/// this cadence regardless of the terminal's key-repeat rate, and repeat
/// bursts are smoothed out instead of teleporting the player.
const STEP_INTERVAL: f64 = 0.12;

pub enum GameState {
    Playing,
    Won,
    Lost,
}

pub struct Game {
    pub map: Map,
    pub player: Entity,
    pub monsters: Vec<Entity>,
    pub items: Vec<Entity>,
    pub input: InputState,
    pub state: GameState,
    pub gold: u32,
    pub message: String,
    pub message_timer: f64,
    pub kills: u32,
    pub turns: u32,
    /// Seconds until the next queued action may be processed.
    pub action_timer: f64,
    /// Camera top-left corner, in pixel coordinates.
    pub cam_x: f64,
    pub cam_y: f64,
    /// Whether the camera has been snapped to its target at least once.
    pub cam_ready: bool,
}

impl Game {
    pub fn new() -> Self {
        let (map, rooms) = Map::generate();

        // Spawn player in the first room
        let (px, py) = rooms.first().copied().unwrap_or((2, 2));
        let player = Entity::player(px as f64 + 0.5, py as f64 + 0.5);

        // Spawn monsters in the other rooms
        let mut monsters = Vec::new();
        for (i, (rx, ry)) in rooms.iter().enumerate().skip(1) {
            let count = if i % 3 == 0 { 2 } else { 1 };
            for _ in 0..count {
                monsters.push(Entity::monster(*rx as f64 + 0.5, *ry as f64 + 0.5));
            }
        }

        // Spawn gold in random rooms
        let mut items = Vec::new();
        for (rx, ry) in rooms.iter().skip(1) {
            if rand::random::<bool>() {
                let value = rand::random::<u32>() % 20 + 5;
                items.push(Entity::gold(*rx as f64 + 0.5, *ry as f64 + 0.5, value));
            }
        }

        Self {
            map,
            player,
            monsters,
            items,
            input: InputState::default(),
            state: GameState::Playing,
            gold: 0,
            message: String::from("Slay every goblin! Each action is one turn."),
            message_timer: 5.0,
            kills: 0,
            turns: 0,
            action_timer: 0.0,
            cam_x: 0.0,
            cam_y: 0.0,
            cam_ready: false,
        }
    }

    /// Advance timers and process queued player actions.
    pub fn update(&mut self, dt: Duration) {
        let dt_secs = dt.as_secs_f64();

        if self.message_timer > 0.0 {
            self.message_timer -= dt_secs;
        }
        self.player.flash = (self.player.flash - dt_secs).max(0.0);
        self.player.attack_anim = (self.player.attack_anim - dt_secs).max(0.0);
        self.player.anim_time += dt_secs;
        for m in &mut self.monsters {
            m.flash = (m.flash - dt_secs).max(0.0);
            m.attack_anim = (m.attack_anim - dt_secs).max(0.0);
            m.anim_time += dt_secs;
        }
        for item in &mut self.items {
            item.anim_time += dt_secs;
        }

        // Process at most one queued action per step interval, so walking
        // speed is set by the game rather than the terminal's repeat rate.
        // An idle timer stays at zero, so a fresh keypress is instant.
        self.action_timer = (self.action_timer - dt_secs).max(0.0);
        if matches!(self.state, GameState::Playing) {
            if self.action_timer <= 0.0 {
                if let Some(action) = self.input.pop_action() {
                    self.action_timer = STEP_INTERVAL;
                    self.player_turn(action);
                }
            }
        } else {
            self.input.clear_actions();
        }

        self.update_visuals(dt_secs);
    }

    /// Perform one player action.
    fn player_turn(&mut self, action: Action) {
        match action {
            Action::Step(dx, dy) => {
                let len = ((dx * dx + dy * dy) as f64).sqrt();
                self.player.facing_x = dx as f64 / len;
                self.player.facing_y = dy as f64 / len;

                let tx = self.player.tile_x() + dx;
                let ty = self.player.tile_y() + dy;
                if !self.map.is_walkable(tx as f64 + 0.5, ty as f64 + 0.5) {
                    return; // bumping a wall only turns you around: free
                }
                if let Some(idx) = self.monster_at(tx, ty) {
                    self.bump_attack(idx);
                    self.finish_turn();
                    return;
                }
                self.player.x = tx as f64 + 0.5;
                self.player.y = ty as f64 + 0.5;
                self.finish_turn();
            }
            Action::Attack => {
                self.swing();
                self.finish_turn();
            }
            Action::Wait => self.finish_turn(),
        }
    }

    /// End a consumed turn: pick up gold, let the monsters act, and
    /// check the end conditions.
    fn finish_turn(&mut self) {
        self.turns += 1;
        self.update_items();
        self.monster_turn();
        self.check_win_loss();
    }

    /// Classic bump-to-attack: walking into a monster hits it.
    fn bump_attack(&mut self, idx: usize) {
        let dx = self.monsters[idx].x - self.player.x;
        let dy = self.monsters[idx].y - self.player.y;
        let len = (dx * dx + dy * dy).sqrt();
        if len > 0.0 {
            self.player.facing_x = dx / len;
            self.player.facing_y = dy / len;
        }
        self.player.swing_x = self.player.facing_x;
        self.player.swing_y = self.player.facing_y;
        self.player.attack_anim = ATTACK_ANIM_TIME;

        let m = &mut self.monsters[idx];
        m.hp = m.hp.saturating_sub(PLAYER_ATTACK_DAMAGE);
        m.flash = HIT_FLASH_TIME;
        m.aggro = true;
        if m.hp == 0 {
            m.alive = false;
            self.kills += 1;
            self.gold += 10;
            self.set_message("Goblin slain! +10 gold");
        } else {
            self.set_message("You hit the goblin!");
        }
    }

    /// Sword swing: hits every monster inside the cone in front of the
    /// player. Consumes a turn even on a miss.
    fn swing(&mut self) {
        self.player.attack_anim = ATTACK_ANIM_TIME;
        self.player.swing_x = self.player.facing_x;
        self.player.swing_y = self.player.facing_y;

        let (px, py) = (self.player.x, self.player.y);
        let (sx, sy) = (self.player.swing_x, self.player.swing_y);
        let mut hit_any = false;
        let mut kills = 0;

        for m in &mut self.monsters {
            if !m.alive {
                continue;
            }
            let dx = m.x - px;
            let dy = m.y - py;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist > PLAYER_ATTACK_RANGE {
                continue;
            }
            if dist > 0.001 {
                let dot = (dx * sx + dy * sy) / dist;
                if dot < PLAYER_ATTACK_CONE_DOT {
                    continue;
                }
            }
            m.hp = m.hp.saturating_sub(PLAYER_ATTACK_DAMAGE);
            m.aggro = true;
            m.flash = HIT_FLASH_TIME;
            hit_any = true;
            if m.hp == 0 {
                m.alive = false;
                kills += 1;
            }
        }

        if kills > 0 {
            self.kills += kills;
            self.gold += 10 * kills;
            self.set_message("Goblin slain! +10 gold");
        } else if !hit_any {
            self.set_message("You swing at thin air...");
        }
    }

    /// Every monster takes its turn: adjacent monsters attack, aggro'd
    /// monsters step one tile toward the player, others idle.
    fn monster_turn(&mut self) {
        let (px, py) = (self.player.x, self.player.y);
        let mut hits = 0u32;

        for i in 0..self.monsters.len() {
            if !self.monsters[i].alive {
                continue;
            }
            let (mx, my) = (self.monsters[i].x, self.monsters[i].y);
            let dx = px - mx;
            let dy = py - my;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist <= MONSTER_AGGRO_RANGE {
                self.monsters[i].aggro = true;
            }

            // Adjacent (including diagonals): attack instead of moving.
            if dx.abs().max(dy.abs()) <= 1.0 {
                self.monsters[i].attack_anim = MONSTER_LUNGE_TIME;
                hits += 1;
                continue;
            }
            if !self.monsters[i].aggro {
                continue;
            }

            // Step toward the player: diagonal first, then each axis.
            // NB: f64::signum(0.0) is 1.0, not 0.0 — use an explicit sign
            // so aligned monsters approach in a straight line.
            let sx = sign(dx);
            let sy = sign(dy);
            for (cx, cy) in [(sx, sy), (sx, 0), (0, sy)] {
                if cx == 0 && cy == 0 {
                    continue;
                }
                let nx = mx.floor() as i32 + cx;
                let ny = my.floor() as i32 + cy;
                if !self.map.is_walkable(nx as f64 + 0.5, ny as f64 + 0.5) {
                    continue;
                }
                if nx as f64 + 0.5 == px && ny as f64 + 0.5 == py {
                    continue; // never step onto the player
                }
                if self.monster_at(nx, ny).is_some() {
                    continue; // never stack on another monster
                }
                self.monsters[i].x = nx as f64 + 0.5;
                self.monsters[i].y = ny as f64 + 0.5;
                break;
            }
        }

        if hits > 0 {
            let dmg = hits * MONSTER_ATTACK_DAMAGE;
            self.player.hp = self.player.hp.saturating_sub(dmg);
            self.player.flash = HIT_FLASH_TIME;
            self.set_message(&format!("Goblins hit you! -{} HP", dmg));
            if self.player.hp == 0 {
                self.player.alive = false;
            }
        }
    }

    /// Index of the living monster on a tile, if any.
    fn monster_at(&self, tx: i32, ty: i32) -> Option<usize> {
        self.monsters
            .iter()
            .position(|m| m.alive && m.tile_x() == tx && m.tile_y() == ty)
    }

    fn update_items(&mut self) {
        let (px, py) = (self.player.x, self.player.y);
        let mut picked_up: u32 = 0;

        self.items.retain(|item| {
            if !item.alive {
                return false;
            }
            let dx = item.x - px;
            let dy = item.y - py;
            if (dx * dx + dy * dy).sqrt() < 0.8 {
                picked_up += item.gold_value;
                false
            } else {
                true
            }
        });

        if picked_up > 0 {
            self.gold += picked_up;
            self.set_message(&format!("Picked up {} gold!", picked_up));
        }
    }

    fn check_win_loss(&mut self) {
        if !self.player.alive || self.player.hp == 0 {
            self.state = GameState::Lost;
            return;
        }
        if self.monsters.iter().all(|m| !m.alive) {
            self.state = GameState::Won;
        }
    }

    /// Ease rendered positions toward logical ones and drive the walk
    /// cycle from the sliding motion. Purely visual.
    fn update_visuals(&mut self, dt: f64) {
        let k = (dt * 18.0).min(1.0);
        Self::ease_entity(&mut self.player, k, dt);
        for m in &mut self.monsters {
            Self::ease_entity(m, k, dt);
        }
    }

    fn ease_entity(e: &mut Entity, k: f64, dt: f64) {
        let dx = e.x - e.vis_x;
        let dy = e.y - e.vis_y;
        let remaining = (dx * dx + dy * dy).sqrt();
        if remaining > 0.05 {
            e.vis_x += dx * k;
            e.vis_y += dy * k;
            e.moving = true;
            e.walk_phase += dt * WALK_PHASE_RATE;
        } else {
            e.vis_x = e.x;
            e.vis_y = e.y;
            e.moving = false;
            e.walk_phase = 0.0;
        }
    }

    fn set_message(&mut self, msg: &str) {
        self.message = msg.to_string();
        self.message_timer = 3.0;
    }
}

/// Sign of a value as -1, 0 or 1. Unlike f64::signum, sign(0.0) is 0.
fn sign(v: f64) -> i32 {
    if v > 0.0 {
        1
    } else if v < 0.0 {
        -1
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::{Tile, MAP_HEIGHT, MAP_WIDTH};
    use crate::FRAME_TIME;

    /// A game on an empty all-floor map, for deterministic logic tests.
    fn open_game() -> Game {
        let mut game = Game::new();
        for y in 0..MAP_HEIGHT {
            for x in 0..MAP_WIDTH {
                game.map.set(x, y, Tile::Floor);
            }
        }
        game.monsters.clear();
        game.items.clear();
        game
    }

    fn step(game: &mut Game, action: Action) {
        game.input.push_for_test(action);
        game.update(FRAME_TIME);
    }

    #[test]
    fn step_moves_exactly_one_tile() {
        let mut game = open_game();
        let (x0, y0) = (game.player.x, game.player.y);
        step(&mut game, Action::Step(1, 0));
        assert_eq!(game.player.x, x0 + 1.0);
        assert_eq!(game.player.y, y0);
        assert_eq!(game.turns, 1);
        assert!(game.player.facing_x > 0.0, "should face the step direction");
    }

    #[test]
    fn diagonal_step_moves_one_tile_each_axis() {
        let mut game = open_game();
        let (x0, y0) = (game.player.x, game.player.y);
        step(&mut game, Action::Step(1, 1));
        assert_eq!(game.player.x, x0 + 1.0);
        assert_eq!(game.player.y, y0 + 1.0);
        assert_eq!(game.turns, 1);
    }

    #[test]
    fn wall_bump_is_free() {
        let mut game = open_game();
        let tx = game.player.tile_x();
        let ty = game.player.tile_y();
        game.map.set((tx + 1) as usize, ty as usize, Tile::Wall);
        let x0 = game.player.x;

        step(&mut game, Action::Step(1, 0));
        assert_eq!(game.player.x, x0, "wall bump should not move the player");
        assert_eq!(game.turns, 0, "wall bump should not consume a turn");
        assert!(game.player.facing_x > 0.0, "but it should turn the player");
    }

    #[test]
    fn bump_monster_attacks_instead_of_moving() {
        let mut game = open_game();
        let (px, py) = (game.player.x, game.player.y);
        game.monsters.push(Entity::monster(px + 1.0, py));

        step(&mut game, Action::Step(1, 0));
        assert_eq!(game.player.x, px, "player should not enter the monster tile");
        assert_eq!(game.monsters[0].hp, 50 - PLAYER_ATTACK_DAMAGE);
        assert_eq!(game.turns, 1);
        assert!(game.player.facing_x > 0.0);
    }

    #[test]
    fn swing_hits_cone_and_monsters_retaliate() {
        let mut game = open_game();
        game.player.facing_x = 1.0;
        game.player.facing_y = 0.0;
        let (px, py) = (game.player.x, game.player.y);
        game.monsters.push(Entity::monster(px + 1.0, py)); // front
        game.monsters.push(Entity::monster(px - 1.0, py)); // behind

        step(&mut game, Action::Attack);
        assert_eq!(
            game.monsters[0].hp,
            50 - PLAYER_ATTACK_DAMAGE,
            "monster in front should be hit"
        );
        assert_eq!(game.monsters[1].hp, 50, "monster behind should be missed");
        assert!(
            game.player.hp < game.player.max_hp,
            "adjacent goblins should retaliate after the swing"
        );
        assert_eq!(game.turns, 1);
    }

    #[test]
    fn out_of_range_swing_misses_but_costs_a_turn() {
        let mut game = open_game();
        game.player.facing_x = 1.0;
        game.player.facing_y = 0.0;
        let (px, py) = (game.player.x, game.player.y);
        game.monsters.push(Entity::monster(px + 5.0, py));

        step(&mut game, Action::Attack);
        assert_eq!(game.monsters[0].hp, 50);
        assert_eq!(game.turns, 1, "a miss still consumes a turn");
    }

    #[test]
    fn wait_lets_aggro_monsters_approach() {
        let mut game = open_game();
        let (px, py) = (game.player.x, game.player.y);
        let mut m = Entity::monster(px + 3.0, py);
        m.aggro = true;
        game.monsters.push(m);

        step(&mut game, Action::Wait);
        assert_eq!(game.monsters[0].x, px + 2.0, "goblin should step closer");
        assert_eq!(
            game.monsters[0].y, py,
            "aligned goblin should approach in a straight line"
        );
        assert_eq!(game.turns, 1);
    }

    #[test]
    fn idle_monsters_stay_put() {
        let mut game = open_game();
        let (px, py) = (game.player.x, game.player.y);
        // Beyond aggro range, so it never notices the player.
        game.monsters.push(Entity::monster(px + 20.0, py));

        step(&mut game, Action::Wait);
        assert_eq!(game.monsters[0].x, px + 20.0);
        assert!(!game.monsters[0].aggro);
    }

    #[test]
    fn monsters_do_not_stack() {
        let mut game = open_game();
        let (px, py) = (game.player.x, game.player.y);
        // A is adjacent (attacks), B wants A's tile but must stay put.
        game.monsters.push(Entity::monster(px + 1.0, py));
        let mut b = Entity::monster(px + 2.0, py);
        b.aggro = true;
        game.monsters.push(b);

        step(&mut game, Action::Wait);
        assert_eq!(game.monsters[1].x, px + 2.0, "B should not enter A's tile");
        assert_eq!(game.monsters[1].y, py);
    }

    #[test]
    fn gold_is_picked_up_by_stepping_on_it() {
        let mut game = open_game();
        let (px, py) = (game.player.x, game.player.y);
        game.items.push(Entity::gold(px + 1.0, py, 15));

        step(&mut game, Action::Step(1, 0));
        assert_eq!(game.gold, 15);
        assert!(game.items.is_empty(), "picked-up gold should be removed");
    }

    #[test]
    fn killing_all_monsters_wins() {
        let mut game = open_game();
        game.monsters.push(Entity::monster(game.player.x + 5.0, game.player.y));
        game.monsters[0].alive = false;

        step(&mut game, Action::Wait);
        assert!(matches!(game.state, GameState::Won));
    }

    #[test]
    fn dead_player_loses() {
        let mut game = open_game();
        game.player.alive = false;
        game.player.hp = 0;

        step(&mut game, Action::Wait);
        assert!(matches!(game.state, GameState::Lost));
    }

    #[test]
    fn attack_triggers_swing_animation() {
        let mut game = open_game();
        step(&mut game, Action::Attack);
        assert!(game.player.attack_anim > 0.0);
        assert_eq!(game.player.swing_y, 1.0, "swing locks to facing (down)");

        for _ in 0..30 {
            game.update(FRAME_TIME);
        }
        assert_eq!(game.player.attack_anim, 0.0, "swing should finish");
    }

    #[test]
    fn monster_attack_triggers_lunge() {
        let mut game = open_game();
        let (px, py) = (game.player.x, game.player.y);
        game.monsters.push(Entity::monster(px + 1.0, py));

        step(&mut game, Action::Wait);
        assert!(game.monsters[0].attack_anim > 0.0);
        assert!(game.player.hp < game.player.max_hp);
    }

    #[test]
    fn sign_handles_zero_and_negatives() {
        // Regression: f64::signum(0.0) is 1.0, which made aligned
        // monsters lurch diagonally. Our sign() must return 0.
        assert_eq!(sign(0.0), 0);
        assert_eq!(sign(-0.0), 0);
        assert_eq!(sign(2.5), 1);
        assert_eq!(sign(-2.5), -1);
    }

    #[test]
    fn diagonal_monster_approaches_diagonally() {
        let mut game = open_game();
        let (px, py) = (game.player.x, game.player.y);
        let mut m = Entity::monster(px + 3.0, py + 2.0);
        m.aggro = true;
        game.monsters.push(m);

        step(&mut game, Action::Wait);
        assert_eq!(game.monsters[0].x, px + 2.0);
        assert_eq!(game.monsters[0].y, py + 1.0);
    }

    #[test]
    fn queued_actions_are_throttled() {
        let mut game = open_game();
        // Keep a live, faraway monster so the game doesn't end after the
        // first turn (an empty monster list counts as "all slain").
        game.monsters
            .push(Entity::monster(game.player.x + 20.0, game.player.y));
        for _ in 0..5 {
            game.input.push_for_test(Action::Wait);
        }

        game.update(FRAME_TIME);
        assert_eq!(game.turns, 1, "the first action should be instant");

        // 7 more frames ~= 0.117s < STEP_INTERVAL (0.12s): nothing new.
        for _ in 0..7 {
            game.update(FRAME_TIME);
        }
        assert_eq!(game.turns, 1, "actions should wait for the step interval");

        // The 8th frame crosses the interval.
        game.update(FRAME_TIME);
        assert_eq!(game.turns, 2);
    }

    #[test]
    fn fresh_keypress_after_idle_is_instant() {
        let mut game = open_game();
        for _ in 0..10 {
            game.update(FRAME_TIME);
        }
        step(&mut game, Action::Wait);
        assert_eq!(game.turns, 1, "an idle game should react on the next frame");
    }

    #[test]
    fn steps_are_visually_smooth() {
        let mut game = open_game();
        let x0 = game.player.x;
        step(&mut game, Action::Step(1, 0));

        assert!(
            game.player.vis_x > x0 && game.player.vis_x < game.player.x,
            "sprite should be sliding toward the new tile"
        );
        assert!(game.player.moving, "walk cycle should play while sliding");

        for _ in 0..60 {
            game.update(FRAME_TIME);
        }
        assert_eq!(game.player.vis_x, game.player.x, "sprite should arrive");
        assert!(!game.player.moving);
    }
}
