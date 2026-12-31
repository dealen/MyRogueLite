# MyRogueLite

A real-time terminal roguelite inspired by classic Rogue. Explore procedurally
generated dungeons, fight monsters, and gather gold — all at 60 FPS in your
terminal.

Built with [Rust](https://www.rust-lang.org/), [ratatui](https://ratatui.rs/),
and [crossterm](https://github.com/crossterm-rs/crossterm).

## Play

```bash
cargo run --release
```

## Controls

| Key | Action |
|-----|--------|
| `WASD` / Arrow keys / `hjkl` | Move |
| `Space` | Attack |
| `Q` / `Esc` | Quit |

## How to play

- **`@`** is you (cyan)
- **`M`** are monsters (magenta when idle, red when aggro'd)
- **`$`** is gold
- **`#`** are walls, **`.`** is floor

Slay every monster in the dungeon to win. Monsters chase you when they get
close — keep your distance, strike when they're in range, and grab gold on
the way. If your HP hits zero, it's game over.

## Tech notes

- Fixed-timestep game loop at 60 FPS (16.67 ms per tick) with an accumulator,
  so game speed is independent of frame rate.
- Smooth sub-tile movement: entities use `f64` positions, rendered to the
  terminal cell grid each frame.
- Procedural dungeon generation: random rooms connected by L-shaped corridors.
- Release build uses LTO + `codegen-units = 1` for maximum runtime performance.

## Roadmap

- [ ] Field of view / fog of war
- [ ] Multiple dungeon levels with stairs
- [ ] More monster types (ranged, fast, tanky)
- [ ] Inventory and equipment (weapons, armor, potions)
- [ ] Ranged combat (arrows, magic)
- [ ] Sound effects (terminal bell)
