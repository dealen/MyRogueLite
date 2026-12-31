//! Game entities: player, monsters, items.

use crate::map::Map;

/// Movement speed in tiles per second.
pub const PLAYER_SPEED: f64 = 7.0;
pub const MONSTER_SPEED: f64 = 3.0;

/// Combat constants (distances in tiles, times in seconds).
pub const PLAYER_ATTACK_RANGE: f64 = 1.4;
pub const PLAYER_ATTACK_DAMAGE: u32 = 25;
pub const PLAYER_ATTACK_COOLDOWN: f64 = 0.4;
/// Directional attack cone: dot product threshold between the swing
/// direction and the direction to the target. 0.34 ~= 70 degrees half
/// angle, matching the visual swing arc.
pub const PLAYER_ATTACK_CONE_DOT: f64 = 0.34;

pub const MONSTER_ATTACK_RANGE: f64 = 1.1;
pub const MONSTER_ATTACK_DAMAGE: u32 = 10;
pub const MONSTER_ATTACK_COOLDOWN: f64 = 1.0;

/// How close the player must be (in tiles) for a monster to notice him.
/// Kept moderate so monsters generally aggro on-screen at the current
/// zoom level.
pub const MONSTER_AGGRO_RANGE: f64 = 6.0;

/// Duration of the white hit-flash effect, in seconds.
pub const HIT_FLASH_TIME: f64 = 0.15;

/// Duration of the player's sword-swing animation, in seconds.
pub const ATTACK_ANIM_TIME: f64 = 0.18;

/// Duration of a monster's attack lunge, in seconds.
pub const MONSTER_LUNGE_TIME: f64 = 0.15;

/// Walk cycle advance rate, in phase units per second. One full
/// two-frame cycle takes 2 / WALK_PHASE_RATE seconds.
pub const WALK_PHASE_RATE: f64 = 8.0;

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
    /// Last movement direction (unit vector); drives attack swings.
    pub facing_x: f64,
    pub facing_y: f64,
    /// Locked direction of the current sword swing.
    pub swing_x: f64,
    pub swing_y: f64,
    /// Remaining attack animation time (sword swing / monster lunge).
    pub attack_anim: f64,
    /// Walk cycle phase; advances while moving, resets when idle.
    pub walk_phase: f64,
    /// Whether the entity actually moved this tick.
    pub moving: bool,
    /// Always-advancing animation clock (idle breathing, gold twinkle).
    pub anim_time: f64,
}

impl Entity {
    fn base(x: f64, y: f64) -> Self {
        Self {
            x,
            y,
            hp: 0,
            max_hp: 0,
            attack_cooldown: 0.0,
            alive: true,
            flash: 0.0,
            gold_value: 0,
            aggro: false,
            facing_x: 0.0,
            facing_y: 1.0,
            swing_x: 0.0,
            swing_y: 1.0,
            attack_anim: 0.0,
            walk_phase: 0.0,
            moving: false,
            anim_time: 0.0,
        }
    }

    pub fn player(x: f64, y: f64) -> Self {
        Self {
            hp: 100,
            max_hp: 100,
            ..Self::base(x, y)
        }
    }

    pub fn monster(x: f64, y: f64) -> Self {
        Self {
            hp: 50,
            max_hp: 50,
            ..Self::base(x, y)
        }
    }

    pub fn gold(x: f64, y: f64, value: u32) -> Self {
        Self {
            gold_value: value,
            ..Self::base(x, y)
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
