# MyRogueLite

A **turn-based** terminal roguelike with pixel-art graphics, inspired by
classic Rogue. Explore procedurally generated dungeons, fight goblins, and
gather gold. Every action you take is one turn — then the monsters move.

Built with [Rust](https://www.rust-lang.org/),
[ratatui](https://ratatui.rs/), and
[crossterm](https://github.com/crossterm-rs/crossterm).

## Play

```bash
cargo run --release
```

Any modern terminal with truecolor support works. The camera follows you,
so the window size just controls how much of the dungeon you can see —
bigger is better (100x30 or more recommended).

## Controls

| Key | Action |
|-----|--------|
| `WASD` / arrows / `hjkl` | Step one tile (hold to walk at a steady pace) |
| `y` `u` `b` `n` | Step diagonally |
| `Space` | Swing sword in the direction you're facing |
| `.` or `5` | Wait one turn (let monsters approach) |
| `Q` / `Esc` | Quit |

## Rules

- **Every action is one turn.** Step, swing, or wait — then every goblin
  takes its turn: adjacent goblins attack, goblins that have noticed you
  step toward you, others idle.
- **Bump to attack**: walk into a goblin to hit it (classic Rogue style).
- **Swings are directional**: `Space` hits everything in a ~140° arc in
  front of you — and costs a turn even if it misses.
- **Bumping a wall is free**: it only turns you around, no turn consumed.
- Step onto gold to pick it up. Slay every goblin to win. If your HP hits
  zero, it's game over.
- Goblins can't stack on the same tile, and never step onto you — they
  attack from adjacent tiles instead.

## Presentation

Gameplay is strictly turn-based, but the presentation is smooth:

- Sprites **slide between tiles** (visual only — logic is instant), with a
  two-frame walk cycle and bob while moving
- **Sword swing**: a blade sweeps in a ~140° arc with a fading slash trail
- **Goblin lunge** when they attack, **hop** while they move
- **Idle breathing**, **gold twinkle**, and a white **hit flash**
- Half-block pixel rendering: each terminal cell shows two truecolor
  pixels, so sprites are real pixel art (one tile = 6x6 pixels, knight
  6x8, goblins 6x6)

## Input model

Input is purely event-based: every key press queues one action, and
actions are processed on a fixed cadence (~8 per second). Holding a
direction therefore walks at a steady pace **regardless of the
terminal's key-repeat rate**, and the queue is capped so extra repeats
are discarded — releasing a key stops you within a step or two instead
of draining a backlog. There is no dependence on key-release events or
the kitty keyboard protocol, so controls behave **identically on every
terminal** (GNOME Terminal, WezTerm, kitty, ...).

Set `MYROGUELITE_DEBUG_INPUT=1` to log raw key events to
`myroguelite-input.log` for diagnosing terminal input issues.

## Project layout

```
src/main.rs     entry point, terminal setup, render loop
src/game.rs     turn logic, monster AI, combat, visual easing
src/map.rs      dungeon generation (rooms + corridors)
src/entity.rs   entities and combat constants
src/gfx.rs      pixel canvas, sprites, half-block presenter
src/sprites.rs  sprite art and color palette
src/render.rs   world rendering, camera, HUD
src/input.rs    keyboard -> action queue
```

## Roadmap

- [ ] Field of view / fog of war
- [ ] Multiple dungeon levels with stairs
- [ ] More monster types (ranged, fast, tanky)
- [ ] Inventory and equipment (weapons, armor, potions)
- [ ] Ranged combat (arrows, magic)
- [ ] Sound effects (terminal bell)
