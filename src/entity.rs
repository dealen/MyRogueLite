//! Game entities: player, monsters, items.
//!
//! The game is turn-based: logical positions (x, y) always sit at tile
//! centers and change in whole-tile steps. Rendered positions
//! (vis_x, vis_y) ease toward the logical ones every frame, so steps
//! look smooth without affecting gameplay.

/// Player swing reach in tiles (includes diagonals at ~1.41).
pub const PLAYER_ATTACK_RANGE: f64 = 1.5;
pub const PLAYER_ATTACK_DAMAGE: u32 = 25;
/// Directional attack cone: dot product threshold between the swing
/// direction and the direction to the target. 0.34 ~= 70 degrees half
/// angle, matching the visual swing arc.
pub const PLAYER_ATTACK_CONE_DOT: f64 = 0.34;

pub const MONSTER_ATTACK_DAMAGE: u32 = 10;
/// How close the player must be (in tiles) for a monster to notice him.
pub const MONSTER_AGGRO_RANGE: f64 = 6.0;

/// Duration of the white hit-flash effect, in seconds.
pub const HIT_FLASH_TIME: f64 = 0.15;
/// Duration of the player's sword-swing animation, in seconds.
pub const ATTACK_ANIM_TIME: f64 = 0.18;
/// Duration of a monster's attack lunge, in seconds.
pub const MONSTER_LUNGE_TIME: f64 = 0.15;
/// Walk cycle advance rate while a sprite is sliding between tiles.
pub const WALK_PHASE_RATE: f64 = 8.0;

pub struct Entity {
    /// Logical position in tile coordinates (always at tile centers).
    pub x: f64,
    pub y: f64,
    /// Rendered position; eases toward (x, y) every frame.
    pub vis_x: f64,
    pub vis_y: f64,
    pub hp: u32,
    pub max_hp: u32,
    pub alive: bool,
    /// Hit-flash timer, set when the entity takes damage.
    pub flash: f64,
    /// Gold amount for pickups.
    pub gold_value: u32,
    /// Monster AI: whether it has noticed the player.
    pub aggro: bool,
    /// Last step direction (unit vector); drives attack swings.
    pub facing_x: f64,
    pub facing_y: f64,
    /// Locked direction of the current sword swing.
    pub swing_x: f64,
    pub swing_y: f64,
    /// Remaining attack animation time (sword swing / monster lunge).
    pub attack_anim: f64,
    /// Walk cycle phase; advances while the sprite is sliding.
    pub walk_phase: f64,
    /// Whether the sprite is currently sliding between tiles.
    pub moving: bool,
    /// Always-advancing animation clock (idle breathing, gold twinkle).
    pub anim_time: f64,
}

impl Entity {
    fn base(x: f64, y: f64) -> Self {
        Self {
            x,
            y,
            vis_x: x,
            vis_y: y,
            hp: 0,
            max_hp: 0,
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

    /// Tile coordinates of the entity's logical position.
    pub fn tile_x(&self) -> i32 {
        self.x.floor() as i32
    }

    pub fn tile_y(&self) -> i32 {
        self.y.floor() as i32
    }
}
