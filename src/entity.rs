//! Game entities: player, monsters, items.

use crate::map::Map;

/// Movement speed in tiles per second
pub const PLAYER_SPEED: f64 = 8.0;
pub const MONSTER_SPEED: f64 = 3.0;

/// Combat constants
pub const PLAYER_ATTACK_RANGE: f64 = 1.5;
pub const PLAYER_ATTACK_DAMAGE: u32 = 25;
pub const PLAYER_ATTACK_COOLDOWN: f64 = 0.4; // seconds

pub const MONSTER_ATTACK_RANGE: f64 = 1.2;
pub const MONSTER_ATTACK_DAMAGE: u32 = 10;
pub const MONSTER_ATTACK_COOLDOWN: f64 = 1.0; // seconds

pub const MONSTER_AGGRO_RANGE: f64 = 8.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum EntityKind {
    Player,
    Monster,
    Gold,
}

pub struct Entity {
    #[allow(dead_code)]
    pub kind: EntityKind,
    pub x: f64,
    pub y: f64,
    pub hp: u32,
    pub max_hp: u32,
    pub attack_cooldown: f64,
    pub alive: bool,
    /// For gold pickups
    pub gold_value: u32,
    /// Simple AI state for monsters
    pub aggro: bool,
}

impl Entity {
    pub fn player(x: f64, y: f64) -> Self {
        Self {
            kind: EntityKind::Player,
            x,
            y,
            hp: 100,
            max_hp: 100,
            attack_cooldown: 0.0,
            alive: true,
            gold_value: 0,
            aggro: false,
        }
    }

    pub fn monster(x: f64, y: f64) -> Self {
        Self {
            kind: EntityKind::Monster,
            x,
            y,
            hp: 50,
            max_hp: 50,
            attack_cooldown: 0.0,
            alive: true,
            gold_value: 0,
            aggro: false,
        }
    }

    pub fn gold(x: f64, y: f64, value: u32) -> Self {
        Self {
            kind: EntityKind::Gold,
            x,
            y,
            hp: 0,
            max_hp: 0,
            attack_cooldown: 0.0,
            alive: true,
            gold_value: value,
            aggro: false,
        }
    }

    #[allow(dead_code)]
    pub fn distance_to(&self, other: &Entity) -> f64 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        (dx * dx + dy * dy).sqrt()
    }

    /// Move with collision detection against walls.
    /// Returns true if movement succeeded.
    pub fn try_move(&mut self, dx: f64, dy: f64, map: &Map) -> bool {
        let new_x = self.x + dx;
        let new_y = self.y + dy;

        // Check X axis
        if map.is_walkable(new_x, self.y) {
            self.x = new_x;
        } else {
            return false;
        }

        // Check Y axis
        if map.is_walkable(self.x, new_y) {
            self.y = new_y;
        } else {
            return false;
        }

        true
    }
}
