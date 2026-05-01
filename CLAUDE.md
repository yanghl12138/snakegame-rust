# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Commands

```
cargo build              # compile
cargo test               # run all tests (25 tests)
cargo test -- --nocapture               # run all tests with output
cargo test test_self_collision          # run a single test by name filter
cargo clippy             # lint
cargo fmt                # format
cargo run -- -h          # print help (controls + config docs)
cargo run                # run with default config
cargo run -- -c data/config.yaml        # run with custom config
```

## Architecture

Four modules with strict separation:

- **`game.rs`** — Pure game logic, zero I/O. `Game` struct holds all state (snake as `VecDeque<Position>`, food, score, direction). All methods are deterministic given state, making the module fully unit-testable (21 tests in `#[cfg(test)]`). Accessor methods (`snake()`, `food()`, `width()`, `height()`) provide read-only access for the renderer.
- **`tui.rs`** — Terminal I/O and rendering. `setup()`/`teardown()` manage raw mode and alternate screen. `poll_key(Duration)` uses `crossterm::event::poll` for synchronous input with timeout. `render()` and `render_game_over()` draw using ratatui. Exports type aliases `Backend` and `Terminal`.
- **`config.rs`** — CLI argument parsing (`Cli` via clap derive) and game configuration (`GameConfig` via serde). `GameConfig::default()` provides built-in defaults. `GameConfig::from_file(path)` loads YAML. `#[serde(default)]` allows partial config files.
- **`main.rs`** — Entry point. Parses CLI, loads config (file or default), checks terminal size against grid requirements and exits with a clear error if too small. Wires `game` + `tui` + `config` together in `run_game()`. On game-over, runs a timed loop (`game_over_wait_ms`) with blinking "GAME OVER" text before accepting quit input. Prints final score to stdout on exit.

Example config at `data/config.yaml`.

### Key design details

- **Direction buffering**: `Game` has both `direction` (current) and `next_direction` (queued). `change_direction()` validates against `direction` (rejects 180° reversals). In `tick()`, `direction` is synced from `next_direction` first, then `next_head()` uses `self.direction` (the confirmed direction) — this ensures the 180° guard in `tick()` is effective.
- **Snake as VecDeque**: Head is `snake[0]`. On tick: `push_front(new_head)`, if no food eaten `pop_back()`. O(1) per tick.
- **Game loop**: Single-threaded, no async runtime. `event::poll(timeout)` blocks for at most the tick interval (starts 200ms, speeds up every 5 food to min 50ms). When poll returns `false` (timeout), the game ticks.
- **GAME OVER screen**: After death, a mandatory wait period (`game_over_wait_ms`, default 3s) shows the score with blinking red "GAME OVER" text (500ms on/off cycle). Keys are ignored during this period. After the wait, "Press any key to exit" appears and any key quits. Score is also printed to stdout after the terminal is restored.
- **Grid aspect ratio**: Terminal cells are ~2:1 height:width. `GRID_WIDTH=30`, `GRID_HEIGHT=15` gives a roughly square visual play area so vertical/horizontal movement speed appears equal.
- **Snake rendering**: Use `'█'` (FULL BLOCK, U+2588) which fills the entire terminal cell. `'■'` (BLACK SQUARE, U+25A0) leaves visible gaps between cells vertically, making the snake look disconnected.
- **Adaptive title**: `title_text()` in `tui.rs` picks a title format that fits the board width. Three levels: full (` Snake Game | Score: X | Len: X `) → compact (` Score: X | Len: X `) → minimal (` S:X L:X `).
- **Terminal size check**: On startup (before raw mode), `crossterm::terminal::size()` is compared against `grid + 2` borders. If the terminal is too small, prints required vs current size to stderr and exits with code 1.

### Critical invariants

- `next_head()` uses `wrapping_sub`/`wrapping_add` — NOT `saturating_sub`/`saturating_add`. Saturating arithmetic at `x=0` or `y=0` produces `0` which passes `is_in_bounds()`, breaking wall collision at top and left edges. Wrapping produces `u16::MAX` which correctly fails the bounds check.
- All collision/death tests must verify both `game_over` AND `TickResult::Died` — the old top/left wall tests passed only because saturating arithmetic caused accidental self-collision instead.

## Dependencies and API notes

- **Rust edition 2024**, `rustc 1.95.0`
- **ratatui 0.30**: `Rect::contains()` takes `ratatui::layout::Position`, not `(x, y)`. `Buffer::cell_mut(pos)` returns `Option<&mut Cell>`. `Frame::area()` replaces deprecated `size()`.
- **crossterm 0.29**: `event::poll(Duration)` for synchronous timeout polling; filter `KeyEventKind::Release` to avoid double-firing.
- **rand 0.10**: `rand::rng()` replaces the old `thread_rng()`. Range generation is `RngExt::random_range(lo..hi)`, trait `rand::RngExt` must be in scope.
- **clap 4** (derive): `Cli::parse()` for CLI args. `after_help` field adds controls + config format docs to `--help` output.
- **serde 1** + **serde_yaml 0.9**: `GameConfig` deserialized from YAML with `#[serde(default)]` — missing fields auto-fill from `Default`.
