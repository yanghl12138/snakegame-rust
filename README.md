# snakegame

A terminal-based Snake game built in Rust using [ratatui](https://ratatui.rs) + [crossterm](https://github.com/crossterm-rs/crossterm).

## Requirements

- Rust 1.85+ (edition 2024)

## Quick Start

```
cargo run
```

## Controls

| Key | Action |
|---|---|
| Arrow keys / WASD | Change direction |
| Space | Pause / Resume |
| Q, Esc | Quit |

## Configuration

Game parameters can be customized via a YAML config file:

```
cargo run -- -c config.yaml
```

All fields are optional — missing ones fall back to defaults.

| Field | Type | Default | Description |
|---|---|---|---|
| `grid_width` | u16 | 30 | Grid width in cells |
| `grid_height` | u16 | 15 | Grid height in cells |
| `initial_tick_ms` | u64 | 200 | Starting tick interval (ms) |
| `min_tick_ms` | u64 | 50 | Minimum tick interval (ms) |
| `speedup_interval` | u32 | 5 | Score increment per speedup step |
| `speedup_amount` | u64 | 15 | Tick reduction per speedup (ms) |
| `game_over_wait_ms` | u64 | 3000 | GAME OVER screen wait (ms) |

The tick interval starts at `initial_tick_ms` and decreases by `speedup_amount` every `speedup_interval` points, clamped to `min_tick_ms`.

See `data/config.yaml` for an annotated example.

## GAME OVER

After dying, the GAME OVER screen displays for a mandatory wait period (`game_over_wait_ms`, default 3s) with a blinking red title. Keys are ignored during this time. After the wait, press any key to exit. Final score is also printed to stdout.

## Project Structure

```
src/
├── main.rs    # Entry point, game loop
├── game.rs    # Pure game logic + unit tests
├── tui.rs     # Terminal I/O and rendering
└── config.rs  # CLI args and YAML config
data/
└── config.yaml  # Example config file
```

## Development

```
cargo build               # compile
cargo test                # run all tests
cargo clippy              # lint
cargo fmt                 # format
cargo run -- -h           # print help
```
