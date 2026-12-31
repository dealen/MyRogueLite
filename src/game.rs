//! Core game state and update logic.

use std::time::Duration;
use crate::entity::*;
use crate::input::InputState;
use crate::map::Map;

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
    pub elapsed: f64,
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
            message: String::from("Slay every goblin in the dungeon!"),
            message_timer: 5.0,
            kills: 0,
            elapsed: 0.0,
            cam_x: 0.0,
            cam_y: 0.0,
            cam_ready: false,
        }
    }

    /// Advance the game by one fixed timestep.
    /// Input is polled by the caller once per rendered frame.
    pub fn update(&mut self, dt: Duration) {
        let dt_secs = dt.as_secs_f64();
        self.elapsed += dt_secs;

        match self.state {
            GameState::Playing => self.update_playing(dt_secs),
            GameState::Won | GameState::Lost => {}
        }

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
    }

    fn update_playing(&mut self, dt: f64) {
        self.update_player(dt);
        self.update_monsters(dt);
        self.update_items();
        self.check_win_loss();
    }

    fn update_player(&mut self, dt: f64) {
        if !self.player.alive {
            return;
        }

        let mut dx = 0.0;
        let mut dy = 0.0;

        if self.input.move_up() {
            dy -= 1.0;
        }
        if self.input.move_down() {
            dy += 1.0;
        }
        if self.input.move_left() {
            dx -= 1.0;
        }
        if self.input.move_right() {
            dx += 1.0;
        }

        if dx != 0.0 && dy != 0.0 {
            let inv = 1.0 / 2.0_f64.sqrt();
            dx *= inv;
            dy *= inv;
        }

        let (ox, oy) = (self.player.x, self.player.y);
        if dx != 0.0 || dy != 0.0 {
            // Face the input direction even when a wall blocks the move.
            self.player.facing_x = dx;
            self.player.facing_y = dy;
            let speed = PLAYER_SPEED * dt;
            self.player.try_move(dx * speed, dy * speed, &self.map);
        }

        // The walk cycle advances only on actual displacement.
        self.player.moving =
            (self.player.x - ox).abs() > 1e-9 || (self.player.y - oy).abs() > 1e-9;
        if self.player.moving {
            self.player.walk_phase += dt * WALK_PHASE_RATE;
        } else {
            self.player.walk_phase = 0.0;
        }

        if self.player.attack_cooldown > 0.0 {
            self.player.attack_cooldown -= dt;
        }

        if self.input.attack && self.player.attack_cooldown <= 0.0 {
            self.player_attack();
        }
    }

    fn player_attack(&mut self) {
        self.player.attack_cooldown = PLAYER_ATTACK_COOLDOWN;
        self.player.attack_anim = ATTACK_ANIM_TIME;
        self.player.swing_x = self.player.facing_x;
        self.player.swing_y = self.player.facing_y;

        let player_x = self.player.x;
        let player_y = self.player.y;
        let (swing_x, swing_y) = (self.player.swing_x, self.player.swing_y);
        let mut hit_any = false;
        let mut killed = false;

        for monster in &mut self.monsters {
            if !monster.alive {
                continue;
            }
            let dx = monster.x - player_x;
            let dy = monster.y - player_y;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist > PLAYER_ATTACK_RANGE {
                continue;
            }
            // Directional cone: only hit monsters inside the swing arc.
            if dist > 0.001 {
                let dot = (dx * swing_x + dy * swing_y) / dist;
                if dot < PLAYER_ATTACK_CONE_DOT {
                    continue;
                }
            }
            monster.hp = monster.hp.saturating_sub(PLAYER_ATTACK_DAMAGE);
            monster.aggro = true;
            monster.flash = HIT_FLASH_TIME;
            hit_any = true;

            if monster.hp == 0 {
                monster.alive = false;
                killed = true;
            }
        }

        if killed {
            self.kills += 1;
            self.gold += 10;
            self.set_message("Goblin slain! +10 gold");
        } else if !hit_any {
            self.set_message("You swing at thin air...");
        }
    }

    fn update_monsters(&mut self, dt: f64) {
        let player_x = self.player.x;
        let player_y = self.player.y;
        let mut player_damaged = false;

        for monster in &mut self.monsters {
            if !monster.alive {
                continue;
            }

            let dx = player_x - monster.x;
            let dy = player_y - monster.y;
            let dist = (dx * dx + dy * dy).sqrt();

            if dist <= MONSTER_AGGRO_RANGE {
                monster.aggro = true;
            }

            monster.moving = false;
            if !monster.aggro {
                monster.walk_phase = 0.0;
                continue;
            }

            if monster.attack_cooldown > 0.0 {
                monster.attack_cooldown -= dt;
            }

            if dist > MONSTER_ATTACK_RANGE {
                if dist > 0.0 {
                    let (ox, oy) = (monster.x, monster.y);
                    let speed = MONSTER_SPEED * dt;
                    monster.try_move(dx / dist * speed, dy / dist * speed, &self.map);
                    monster.moving =
                        (monster.x - ox).abs() > 1e-9 || (monster.y - oy).abs() > 1e-9;
                }
            } else if monster.attack_cooldown <= 0.0 {
                monster.attack_cooldown = MONSTER_ATTACK_COOLDOWN;
                monster.attack_anim = MONSTER_LUNGE_TIME;
                player_damaged = true;
            }

            if monster.moving {
                monster.walk_phase += dt * WALK_PHASE_RATE;
            } else {
                monster.walk_phase = 0.0;
            }
        }

        if player_damaged {
            self.player.hp = self.player.hp.saturating_sub(MONSTER_ATTACK_DAMAGE);
            self.player.flash = HIT_FLASH_TIME;
            self.set_message("A goblin hits you! -10 HP");
            if self.player.hp == 0 {
                self.player.alive = false;
            }
        }

        self.separate_monsters();
    }

    /// Push overlapping monsters apart so their sprites don't stack.
    fn separate_monsters(&mut self) {
        const MIN_DIST: f64 = 0.75;
        let n = self.monsters.len();
        let mut push = vec![(0.0_f64, 0.0_f64); n];

        for i in 0..n {
            if !self.monsters[i].alive {
                continue;
            }
            for j in (i + 1)..n {
                if !self.monsters[j].alive {
                    continue;
                }
                let dx = self.monsters[j].x - self.monsters[i].x;
                let dy = self.monsters[j].y - self.monsters[i].y;
                let dist = (dx * dx + dy * dy).sqrt();
                if dist < 0.0001 {
                    // Exactly stacked: no direction vector, so nudge them
                    // apart along x and let normal separation take over.
                    push[i].0 -= 0.05;
                    push[j].0 += 0.05;
                } else if dist < MIN_DIST {
                    let overlap = (MIN_DIST - dist) * 0.5;
                    let ux = dx / dist * overlap;
                    let uy = dy / dist * overlap;
                    push[i].0 -= ux;
                    push[i].1 -= uy;
                    push[j].0 += ux;
                    push[j].1 += uy;
                }
            }
        }

        for i in 0..n {
            let (px, py) = push[i];
            if px != 0.0 || py != 0.0 {
                self.monsters[i].try_move(px, py, &self.map);
            }
        }
    }

    fn update_items(&mut self) {
        let player_x = self.player.x;
        let player_y = self.player.y;
        let mut picked_up: u32 = 0;

        self.items.retain(|item| {
            if !item.alive {
                return false;
            }
            let dx = item.x - player_x;
            let dy = item.y - player_y;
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

    fn set_message(&mut self, msg: &str) {
        self.message = msg.to_string();
        self.message_timer = 3.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::FRAME_TIME;

    #[test]
    fn attack_damages_adjacent_monster() {
        let mut game = Game::new();
        game.monsters.clear();
        game.player.facing_x = 1.0;
        game.player.facing_y = 0.0;
        game.monsters
            .push(Entity::monster(game.player.x + 1.0, game.player.y));

        game.input.attack = true;
        game.update(FRAME_TIME);

        assert_eq!(game.monsters[0].hp, 50 - PLAYER_ATTACK_DAMAGE);
        assert!(game.monsters[0].flash > 0.0, "hit flash should trigger");
        assert!(game.monsters[0].aggro, "hit monster should aggro");
    }

    #[test]
    fn attack_only_hits_in_facing_direction() {
        let mut game = Game::new();
        game.monsters.clear();
        game.player.facing_x = 1.0;
        game.player.facing_y = 0.0;
        game.monsters
            .push(Entity::monster(game.player.x + 1.0, game.player.y)); // front
        game.monsters
            .push(Entity::monster(game.player.x - 1.0, game.player.y)); // behind
        game.monsters
            .push(Entity::monster(game.player.x, game.player.y + 1.0)); // side

        game.input.attack = true;
        game.update(FRAME_TIME);

        assert_eq!(
            game.monsters[0].hp,
            50 - PLAYER_ATTACK_DAMAGE,
            "monster in front should be hit"
        );
        assert_eq!(game.monsters[1].hp, 50, "monster behind should be missed");
        assert_eq!(game.monsters[2].hp, 50, "monster to the side should be missed");
    }

    #[test]
    fn out_of_range_attack_misses() {
        let mut game = Game::new();
        game.monsters.clear();
        game.monsters
            .push(Entity::monster(game.player.x + 5.0, game.player.y));

        game.input.attack = true;
        game.update(FRAME_TIME);

        assert_eq!(game.monsters[0].hp, 50, "distant monster unharmed");
    }

    #[test]
    fn player_moves_when_input_held() {
        let mut game = Game::new();
        let start_x = game.player.x;

        game.input.hold_for_test(false, false, false, true);
        for _ in 0..10 {
            game.update(FRAME_TIME);
            game.input.end_frame();
        }

        assert!(game.player.x > start_x, "player should move right");
    }

    #[test]
    fn killing_all_monsters_wins() {
        let mut game = Game::new();
        for m in &mut game.monsters {
            m.alive = false;
        }
        game.update(FRAME_TIME);
        assert!(matches!(game.state, GameState::Won));
    }

    #[test]
    fn dead_player_loses() {
        let mut game = Game::new();
        game.player.alive = false;
        game.player.hp = 0;
        game.update(FRAME_TIME);
        assert!(matches!(game.state, GameState::Lost));
    }

    #[test]
    fn monsters_separate_when_stacked() {
        let mut game = Game::new();
        game.monsters.clear();
        let px = game.player.x;
        let py = game.player.y;
        // Two monsters on the player's own tile (guaranteed floor),
        // exactly stacked.
        game.monsters.push(Entity::monster(px, py));
        game.monsters.push(Entity::monster(px, py));

        game.update(FRAME_TIME);

        let dx = game.monsters[0].x - game.monsters[1].x;
        let dy = game.monsters[0].y - game.monsters[1].y;
        let dist = (dx * dx + dy * dy).sqrt();
        assert!(dist > 0.0, "exactly stacked monsters should push apart");
    }

    #[test]
    fn nearby_monsters_separate_to_min_distance() {
        let mut game = Game::new();
        game.monsters.clear();
        let px = game.player.x;
        let py = game.player.y;
        game.monsters.push(Entity::monster(px + 0.2, py));
        game.monsters.push(Entity::monster(px - 0.2, py));

        game.update(FRAME_TIME);

        let dx = game.monsters[0].x - game.monsters[1].x;
        let dy = game.monsters[0].y - game.monsters[1].y;
        let dist = (dx * dx + dy * dy).sqrt();
        assert!(dist > 0.4, "monsters should push apart, got {dist}");
    }

    #[test]
    fn walk_phase_advances_only_when_moving() {
        let mut game = Game::new();

        game.input.hold_for_test(false, false, false, true);
        for _ in 0..5 {
            game.update(FRAME_TIME);
            game.input.end_frame();
        }
        assert!(game.player.moving, "player should be in walking state");
        assert!(game.player.walk_phase > 0.0);
        assert!(game.player.facing_x > 0.0, "player should face right");

        game.input.hold_for_test(false, false, false, false);
        game.update(FRAME_TIME);
        assert!(!game.player.moving);
        assert_eq!(game.player.walk_phase, 0.0, "idle resets the walk cycle");
    }

    #[test]
    fn attack_triggers_swing_animation() {
        let mut game = Game::new();
        game.input.attack = true;
        game.update(FRAME_TIME);
        game.input.end_frame();

        assert!(game.player.attack_anim > 0.0);
        assert_eq!(game.player.swing_y, 1.0, "swing locks to facing (down)");

        for _ in 0..30 {
            game.update(FRAME_TIME);
        }
        assert_eq!(game.player.attack_anim, 0.0, "swing should finish");
    }

    #[test]
    fn monster_attack_triggers_lunge() {
        let mut game = Game::new();
        game.monsters.clear();
        game.monsters
            .push(Entity::monster(game.player.x + 1.0, game.player.y));

        game.update(FRAME_TIME);

        assert!(game.monsters[0].attack_anim > 0.0);
        assert!(game.player.hp < game.player.max_hp);
    }
}
