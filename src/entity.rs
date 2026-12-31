//! Game entities: player, monsters, items.

use crate::map::Map;

/// Movement speed in tiles per second.
pub const PLAYER_SPEED: f64 = 7.0;
pub const MONSTER_SPEED: f64 = 3.0;

/// Combat constants (distances in tiles, times in seconds).
pub const PLAYER_ATTACK_RANGE: f64 = 1.4;
pub const PLAYER_ATTACK_DAMAGE: u32 = 25;
pub const PLAYER_ATTACK_COOLDOWN: f64 = 0.4;

pub const MONSTER_ATTACK_RANGE: f64 = 1.1;
pub const MONSTER_ATTACK_DAMAGE: u32 = 10;
pub const MONSTER_ATTACK_COOLDOWN: f64 = 1.0;

pub const MONSTER_AGGRO_RANGE: f64 = 8.0;

/// Duration of the white hit-flash effect, in seconds.
pub const HIT_FLASH_TIME: f64 = 0.15;

pub struct Entity {
    /// Position in tile coordinates (fractional for smooth movement).
    pub x: f64,
    pub y: f64,
    pub hp: u32,
    pub max_hp: u32,
    pub attack_cooldown: f64,
    pub alive: bool,
    /// Hit-flash timer, set when the entity takes damage.
    pub flash: f64,
    /// Gold amount for pickups.
    pub gold_value: u32,
    /// Monster AI: whether it has noticed the player.
    pub aggro: bool,
}

impl Entity {
    pub fn player(x: f64, y: f64) -> Self {
        Self {
            x,
            y,
            hp: 100,
            max_hp: 100,
            attack_cooldown: 0.0,
            alive: true,
            flash: 0.0,
            gold_value: 0,
            aggro: false,
        }
    }

    pub fn monster(x: f64, y: f64) -> Self {
        Self {
            x,
            y,
            hp: 50,
            max_hp: 50,
            attack_cooldown: 0.0,
            alive: true,
            flash: 0.0,
            gold_value: 0,
            aggro: false,
        }
    }

    pub fn gold(x: f64, y: f64, value: u32) -> Self {
        Self {
            x,
            y,
            hp: 0,
            max_hp: 0,
            attack_cooldown: 0.0,
            alive: true,
            flash: 0.0,
            gold_value: value,
            aggro: false,
        }
    }

    /// Move with collision detection against walls, sliding along each axis.
    pub fn try_move(&mut self, dx: f64, dy: f64, map: &Map) -> bool {
        let new_x = self.x + dx;
        let new_y = self.y + dy;

        if map.is_walkable(new_x, self.y) {
            self.x = new_x;
        } else {
            return false;
        }

        if map.is_walkable(self.x, new_y) {
            self.y = new_y;
        } else {
            return false;
        }

        true
    }
}
