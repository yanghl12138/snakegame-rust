use std::path::{Path, PathBuf};

use clap::Parser;
use serde::{Deserialize, Serialize};

const AFTER_HELP: &str = "\
Controls:

  Arrow keys / WASD    Change direction
  Space                Pause / Resume
  Q, Esc               Quit

Config file format (YAML):

  grid_width         u16   Grid width in cells            (default: 30)
  grid_height        u16   Grid height in cells           (default: 15)
  initial_tick_ms    u64   Starting tick interval in ms   (default: 200)
  min_tick_ms        u64   Minimum tick interval in ms    (default: 50)
  speedup_interval   u32   Score increment per speedup    (default: 5)
  speedup_amount     u64   Tick interval reduction (ms) per speedup (default: 15)
  game_over_wait_ms  u64   GAME OVER screen wait time (ms) (default: 3000)

  All fields are optional — missing fields fall back to the defaults shown above.
  Tick interval decreases every speedup_interval points by speedup_amount ms,
  clamped to min_tick_ms.  Example: game starts at 200ms, after 5 food the
  tick drops to 185ms, after 10 food to 170ms, bottoming out at 50ms.

  Example config.yaml:

    grid_width: 40
    grid_height: 20
    initial_tick_ms: 150
";

#[derive(Parser)]
#[command(name = "snakegame", about = "A TUI snake game", after_help = AFTER_HELP)]
pub struct Cli {
    #[arg(short = 'c', long = "config", help = "Path to YAML config file")]
    pub config: Option<PathBuf>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct GameConfig {
    pub grid_width: u16,
    pub grid_height: u16,
    pub initial_tick_ms: u64,
    pub min_tick_ms: u64,
    pub speedup_interval: u32,
    pub speedup_amount: u64,
    pub game_over_wait_ms: u64,
}

impl Default for GameConfig {
    fn default() -> Self {
        Self {
            grid_width: 30,
            grid_height: 15,
            initial_tick_ms: 200,
            min_tick_ms: 50,
            speedup_interval: 5,
            speedup_amount: 15,
            game_over_wait_ms: 3000,
        }
    }
}

impl GameConfig {
    pub fn from_file(path: &Path) -> Result<Self, Box<dyn std::error::Error>> {
        let content = std::fs::read_to_string(path)?;
        let config = serde_yaml::from_str(&content)?;
        Ok(config)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn test_default_config_values() {
        let cfg = GameConfig::default();
        assert_eq!(cfg.grid_width, 30);
        assert_eq!(cfg.grid_height, 15);
        assert_eq!(cfg.initial_tick_ms, 200);
        assert_eq!(cfg.min_tick_ms, 50);
        assert_eq!(cfg.speedup_interval, 5);
        assert_eq!(cfg.speedup_amount, 15);
        assert_eq!(cfg.game_over_wait_ms, 3000);
    }

    #[test]
    fn test_config_from_yaml() {
        let yaml = "\
grid_width: 40
grid_height: 20
initial_tick_ms: 150
min_tick_ms: 30
speedup_interval: 3
speedup_amount: 10
game_over_wait_ms: 5000
";
        let cfg: GameConfig = serde_yaml::from_str(yaml).unwrap();
        assert_eq!(cfg.grid_width, 40);
        assert_eq!(cfg.grid_height, 20);
        assert_eq!(cfg.initial_tick_ms, 150);
        assert_eq!(cfg.min_tick_ms, 30);
        assert_eq!(cfg.speedup_interval, 3);
        assert_eq!(cfg.speedup_amount, 10);
        assert_eq!(cfg.game_over_wait_ms, 5000);
    }

    #[test]
    fn test_config_partial_yaml() {
        let yaml = "grid_width: 50\n";
        let cfg: GameConfig = serde_yaml::from_str(yaml).unwrap();
        assert_eq!(cfg.grid_width, 50);
        // Missing fields fall back to default values
        assert_eq!(cfg.grid_height, GameConfig::default().grid_height);
        assert_eq!(cfg.initial_tick_ms, GameConfig::default().initial_tick_ms);
        assert_eq!(cfg.min_tick_ms, GameConfig::default().min_tick_ms);
        assert_eq!(cfg.speedup_interval, GameConfig::default().speedup_interval);
    }

    #[test]
    fn test_config_from_file() {
        let yaml = "grid_width: 25\ngrid_height: 10\n";
        let dir = std::env::temp_dir();
        let path = dir.join("snakegame_test_config.yaml");
        {
            let mut f = std::fs::File::create(&path).unwrap();
            f.write_all(yaml.as_bytes()).unwrap();
        }
        let cfg = GameConfig::from_file(&path).unwrap();
        assert_eq!(cfg.grid_width, 25);
        assert_eq!(cfg.grid_height, 10);
        // Clean up
        let _ = std::fs::remove_file(&path);
    }
}
