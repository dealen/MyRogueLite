//! Sprite art and the game palette.
//!
//! Sprites are defined as ASCII art where each character maps to a color
//! ('.' is transparent). One map tile is TILE_PX x TILE_PX pixels.

use crate::gfx::{Rgb, Sprite};

/// Size of one map tile in pixels. The world is drawn at this zoom and
/// the camera follows the player, so a bigger window shows more dungeon.
pub const TILE_PX: i32 = 8;

// -- Palette ----------------------------------------------------------------

pub const FLOOR_A: Rgb = Rgb(20, 22, 32);
pub const FLOOR_B: Rgb = Rgb(25, 27, 40);
pub const FLOOR_SPECK: Rgb = Rgb(34, 37, 52);

pub const WALL: Rgb = Rgb(62, 66, 86);
pub const WALL_TOP: Rgb = Rgb(104, 110, 142);
pub const WALL_BOTTOM: Rgb = Rgb(33, 35, 47);
pub const WALL_MORTAR: Rgb = Rgb(48, 52, 68);

pub const FLASH: Rgb = Rgb(255, 255, 255);

// Player colors (also matched in tests)
pub const PLAYER_HAIR: Rgb = Rgb(236, 240, 255);
pub const PLAYER_FACE: Rgb = Rgb(255, 205, 148);
pub const PLAYER_EYE: Rgb = Rgb(35, 28, 40);
pub const PLAYER_TUNIC: Rgb = Rgb(70, 160, 255);
pub const PLAYER_TUNIC_SHADE: Rgb = Rgb(40, 100, 180);
pub const PLAYER_BELT: Rgb = Rgb(140, 95, 55);
pub const PLAYER_LEGS: Rgb = Rgb(40, 60, 110);

// Monster colors
pub const MONSTER_BODY: Rgb = Rgb(90, 200, 120);
pub const MONSTER_EYES: Rgb = Rgb(255, 60, 60);
pub const MONSTER_TEETH: Rgb = Rgb(240, 240, 240);

// Gold colors
pub const GOLD: Rgb = Rgb(255, 210, 60);
pub const GOLD_SPARKLE: Rgb = Rgb(255, 255, 200);

// Sword swing colors
pub const BLADE: Rgb = Rgb(240, 240, 250);
pub const HILT: Rgb = Rgb(220, 170, 90);
/// Slash trail, brightest (closest to the blade) first.
pub const SWORD_TRAIL: [Rgb; 5] = [
    Rgb(160, 210, 255),
    Rgb(110, 160, 220),
    Rgb(70, 110, 170),
    Rgb(45, 70, 120),
    Rgb(30, 45, 80),
];

// -- Sprites ----------------------------------------------------------------

const PLAYER_PALETTE: [(char, Rgb); 7] = [
    ('h', PLAYER_HAIR),
    ('f', PLAYER_FACE),
    ('e', PLAYER_EYE),
    ('b', PLAYER_TUNIC),
    ('B', PLAYER_TUNIC_SHADE),
    ('n', PLAYER_BELT),
    ('l', PLAYER_LEGS),
];

/// The player: a little knight, 8x10 pixels. He overflows his 8x8 tile
/// by one pixel top and bottom so he looks like he stands on the ground.
/// This is the idle / standing frame.
pub fn player_sprite() -> Sprite {
    Sprite::from_art(
        &[
            "..hhhh..",
            ".hhhhhh.",
            ".hffffh.",
            ".feffef.",
            "..ffff..",
            ".bbbbbb.",
            "bbbbbbbb",
            ".bBBBBb.",
            ".bnnnnb.",
            "..l..l..",
        ],
        &PLAYER_PALETTE,
    )
}

/// Contact frame of the walk cycle: legs in a wide stride.
pub fn player_walk_a() -> Sprite {
    Sprite::from_art(
        &[
            "..hhhh..",
            ".hhhhhh.",
            ".hffffh.",
            ".feffef.",
            "..ffff..",
            ".bbbbbb.",
            "bbbbbbbb",
            ".bBBBBb.",
            ".bnnnnb.",
            ".l....l.",
        ],
        &PLAYER_PALETTE,
    )
}

/// Passing frame of the walk cycle: arms and legs together. Rendered
/// two pixels higher than the contact frame to create a walking bob.
pub fn player_walk_b() -> Sprite {
    Sprite::from_art(
        &[
            "..hhhh..",
            ".hhhhhh.",
            ".hffffh.",
            ".feffef.",
            "..ffff..",
            ".bbbbbb.",
            ".bbbbbb.",
            ".bBBBBb.",
            ".bnnnnb.",
            "...ll...",
        ],
        &PLAYER_PALETTE,
    )
}

/// A goblin, 8x8 pixels: horns, wide head, glowing red eyes, teeth.
pub fn monster_sprite() -> Sprite {
    Sprite::from_art(
        &[
            "g......g",
            ".gggggg.",
            "gggggggg",
            "grrggrrg",
            "gggggggg",
            ".gwwwwg.",
            "..gggg..",
            "..g..g..",
        ],
        &[
            ('g', MONSTER_BODY),
            ('r', MONSTER_EYES),
            ('w', MONSTER_TEETH),
        ],
    )
}

/// A pile of gold with a sparkle.
pub fn gold_sprite() -> Sprite {
    Sprite::from_art(
        &[
            "........",
            "........",
            "..yyyy..",
            ".yyyyyy.",
            "yyywyyyy",
            ".yyyyyy.",
            "..yyyy..",
            "........",
        ],
        &[
            ('y', GOLD),
            ('w', GOLD_SPARKLE),
        ],
    )
}

/// Gold pile without the sparkle: the alternate frame of the twinkle
/// animation.
pub fn gold_sprite_dim() -> Sprite {
    Sprite::from_art(
        &[
            "........",
            "........",
            "..yyyy..",
            ".yyyyyy.",
            "yyyyyyyy",
            ".yyyyyy.",
            "..yyyy..",
            "........",
        ],
        &[('y', GOLD)],
    )
}
