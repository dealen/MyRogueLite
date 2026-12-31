# MyRogueLite

A real-time terminal roguelite inspired by classic Rogue — but rendered as
**pixel art**, not ASCII. Explore procedurally generated dungeons, fight
goblins, and gather gold at a fixed 60 FPS.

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

## Terminal input support

For the most precise controls (instant stops, no key-repeat hitch), use a
terminal with the kitty keyboard protocol: kitty, foot, or WezTerm with
this in `~/.config/wezterm/wezterm.lua`:

```lua
local wezterm = require 'wezterm'
local config = wezterm.config_builder and wezterm.config_builder() or {}
config.enable_kitty_keyboard = true
return config
```

Other terminals (e.g. GNOME Terminal) use an automatic fallback: taps move
a small fixed amount and holding moves continuously after the OS key-repeat
delay. Set `MYROGUELITE_DEBUG_INPUT=1` to log raw key events to
`myroguelite-input.log` for diagnosing input issues.

## Controls

| Key | Action |
|-----|--------|
| `WASD` / Arrow keys / `hjkl` | Move |
| `Space` | Attack |
| `Q` / `Esc` | Quit |

## How to play

- You are the little **blue knight**
- **Green goblins** with red eyes want to hit you — they aggro when close
- **Gold piles** sparkle yellow on the floor
- Walls have a lit top edge and a dark base for a fake-3D look

Slay every goblin in the dungeon to win. Goblins chase you when they get
close — keep your distance, strike when they're in range, and grab gold on
the way. If your HP hits zero, it's game over. Everything flashes white
when it takes a hit.

**Attacks are directional**: a swing only hits goblins inside the arc in
front of you. Face a goblin by moving toward it before you swing.

## Animations

- **Walk cycle**: two strongly contrasting frames (wide stride / legs
  together) with a one-pixel vertical bob, advancing only while you
  actually move
- **Idle breathing**: a slow one-pixel bob so the knight feels alive
  when standing still
- **Sword swing**: attacking sweeps a blade in a ~140° arc toward the
  direction you're facing, with a fading slash trail behind it
- **Goblin hop + lunge**: goblins hop while chasing you and dart toward
  you when they attack
- **Gold twinkle**: gold piles blink their sparkle pixel
- **Hit flash**: anything that takes damage flashes white

## How the rendering works

The world is drawn into an RGB pixel buffer, then presented with the
upper-half-block character `▀`: each terminal cell shows two stacked pixels
(foreground = top, background = bottom). Because terminal cells are about
twice as tall as they are wide, the pixels come out roughly square — so
sprites look like real pixel art and sub-tile movement is actually visible
at 60 FPS.

- One map tile = 6x6 pixels; the knight is 6x8 and goblins are 6x6,
  hand-drawn as ASCII art + color palettes in `src/sprites.rs`.
  The camera follows you, so maximize your window to see more dungeon.
- Fixed-timestep game loop (60 Hz) with an accumulator, so game speed is
  independent of frame rate
- Input uses raw key press/release tracking (kitty keyboard protocol)
  when the terminal reports releases, with an adaptive bridge-timer
  fallback otherwise. A quick tap moves about one tile; holding moves
  continuously.
- Smoothly following camera, clamped to the map
- Deterministic floor speckle: texture without flicker

## Project layout

```
src/main.rs     entry point, terminal setup, game loop
src/game.rs     game state, combat, monster AI, camera state
src/map.rs      dungeon generation (rooms + corridors)
src/entity.rs   entities, movement, collision, combat constants
src/gfx.rs      pixel canvas, sprites, half-block presenter
src/sprites.rs  sprite art and color palette
src/render.rs   world rendering, camera, HUD
src/input.rs    keyboard handling
```

## Roadmap

- [ ] Field of view / fog of war
- [ ] Multiple dungeon levels with stairs
- [ ] More monster types (ranged, fast, tanky) with bigger sprites
- [ ] Inventory and equipment (weapons, armor, potions)
- [ ] Ranged combat (arrows, magic)
- [ ] Particle effects (hit sparks, gold pickup sparkles)
- [ ] Sound effects (terminal bell)
