mod config;
mod game;
mod tui;

use std::io;
use std::time::{Duration, Instant};

use clap::Parser;
use crossterm::event::KeyCode;
use crossterm::terminal::size;

use config::{Cli, GameConfig};
use game::{Direction, Game};

fn main() -> io::Result<()> {
    let cli = Cli::parse();

    let config = match &cli.config {
        Some(path) => GameConfig::from_file(path).unwrap_or_else(|e| {
            eprintln!("Failed to load config: {e}");
            std::process::exit(1);
        }),
        None => GameConfig::default(),
    };

    let (term_w, term_h) = size()?;
    let need_w = config.grid_width + 2;
    let need_h = config.grid_height + 2;
    if term_w < need_w || term_h < need_h {
        eprintln!(
            "Terminal too small: need at least {}x{}, current is {}x{}",
            need_w, need_h, term_w, term_h
        );
        std::process::exit(1);
    }

    let mut terminal = tui::setup()?;
    let mut game = Game::new(config.grid_width, config.grid_height);
    let run_result = run_game(&mut game, &mut terminal, &config);
    let teardown_result = tui::teardown(&mut terminal);
    run_result?;
    println!(
        "Score: {}  |  Length: {}",
        game.score,
        game.snake().len()
    );
    teardown_result
}

fn run_game(game: &mut Game, terminal: &mut tui::Terminal, config: &GameConfig) -> io::Result<()> {
    loop {
        let tick_ms = tick_interval(game.score, config);

        if let Some(key) = tui::poll_key(Duration::from_millis(tick_ms))? {
            match key {
                KeyCode::Char('q') | KeyCode::Esc => return Ok(()),
                KeyCode::Char(' ') => game.toggle_pause(),
                KeyCode::Up | KeyCode::Char('w') => {
                    let _ = game.change_direction(Direction::Up);
                }
                KeyCode::Down | KeyCode::Char('s') => {
                    let _ = game.change_direction(Direction::Down);
                }
                KeyCode::Left | KeyCode::Char('a') => {
                    let _ = game.change_direction(Direction::Left);
                }
                KeyCode::Right | KeyCode::Char('d') => {
                    let _ = game.change_direction(Direction::Right);
                }
                _ => {}
            }
        }

        if !game.paused && !game.game_over {
            game.tick();
        }

        if game.game_over {
            let start = Instant::now();
            let wait_ms = config.game_over_wait_ms;

            loop {
                let elapsed = start.elapsed().as_millis() as u64;
                let done = elapsed >= wait_ms;
                let blink_on = done || (elapsed / 500).is_multiple_of(2);

                terminal.draw(|f| tui::render_game_over(f, game, blink_on, done))?;

                if done {
                    tui::wait_for_key()?;
                    return Ok(());
                }

                // Drain keys silently during mandatory wait
                let _ = tui::poll_key(Duration::from_millis(50));
            }
        }

        terminal.draw(|f| tui::render(f, game))?;
    }
}

fn tick_interval(score: u32, config: &GameConfig) -> u64 {
    let reduction = (score / config.speedup_interval) as u64 * config.speedup_amount;
    config
        .initial_tick_ms
        .saturating_sub(reduction)
        .max(config.min_tick_ms)
}
