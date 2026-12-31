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
}

impl Game {
    pub fn new() -> Self {
        let (map, rooms) = Map::generate();

        // Spawn player in the first room
        let (px, py) = rooms.first().copied().unwrap_or((2, 2));
        let player = Entity::player(px as f64 + 0.5, py as f64 + 0.5);

        // Spawn monsters in other rooms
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
            message: String::from("WASD/arrows to move, SPACE to attack, Q to quit"),
            message_timer: 5.0,
            kills: 0,
            elapsed: 0.0,
        }
    }

    /// Update game state. Returns false if the game should quit.
    pub fn update(&mut self, dt: Duration) -> bool {
        let dt_secs = dt.as_secs_f64();
        self.elapsed += dt_secs;

        self.input.poll();

        if self.input.quit {
            return false;
        }

        match self.state {
            GameState::Playing => self.update_playing(dt_secs),
            GameState::Won | GameState::Lost => {}
        }

        if self.message_timer > 0.0 {
            self.message_timer -= dt_secs;
        }

        self.input.clear_movement();
        true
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

        if self.input.move_up {
            dy -= 1.0;
        }
        if self.input.move_down {
            dy += 1.0;
        }
        if self.input.move_left {
            dx -= 1.0;
        }
        if self.input.move_right {
            dx += 1.0;
        }

        if dx != 0.0 && dy != 0.0 {
            let inv = 1.0 / 2.0_f64.sqrt();
            dx *= inv;
            dy *= inv;
        }

        if dx != 0.0 || dy != 0.0 {
            let speed = PLAYER_SPEED * dt;
            self.player.try_move(dx * speed, dy * speed, &self.map);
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

        let player_x = self.player.x;
        let player_y = self.player.y;
        let mut hit_any = false;
        let mut killed = false;

        for monster in &mut self.monsters {
            if !monster.alive {
                continue;
            }
            let dx = player_x - monster.x;
            let dy = player_y - monster.y;
            if (dx * dx + dy * dy).sqrt() <= PLAYER_ATTACK_RANGE {
                monster.hp = monster.hp.saturating_sub(PLAYER_ATTACK_DAMAGE);
                monster.aggro = true;
                hit_any = true;

                if monster.hp == 0 {
                    monster.alive = false;
                    killed = true;
                }
            }
        }

        if killed {
            self.kills += 1;
            self.gold += 10;
            self.set_message("Monster slain! +10 gold");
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

            if !monster.aggro {
                continue;
            }

            if monster.attack_cooldown > 0.0 {
                monster.attack_cooldown -= dt;
            }

            if dist > MONSTER_ATTACK_RANGE {
                if dist > 0.0 {
                    let speed = MONSTER_SPEED * dt;
                    monster.try_move(dx / dist * speed, dy / dist * speed, &self.map);
                }
            } else if monster.attack_cooldown <= 0.0 {
                monster.attack_cooldown = MONSTER_ATTACK_COOLDOWN;
                player_damaged = true;
            }
        }

        if player_damaged {
            self.player.hp = self.player.hp.saturating_sub(MONSTER_ATTACK_DAMAGE);
            self.set_message("Monster hits you! -10 HP");
            if self.player.hp == 0 {
                self.player.alive = false;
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
