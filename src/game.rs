use rand::RngExt;
use std::collections::VecDeque;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Position {
    pub x: u16,
    pub y: u16,
}

impl Position {
    pub fn new(x: u16, y: u16) -> Self {
        Self { x, y }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    pub fn is_opposite(self, other: Direction) -> bool {
        matches!(
            (self, other),
            (Direction::Up, Direction::Down)
                | (Direction::Down, Direction::Up)
                | (Direction::Left, Direction::Right)
                | (Direction::Right, Direction::Left)
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TickResult {
    None,
    Ate,
    Died,
}

pub struct Game {
    snake: VecDeque<Position>,
    direction: Direction,
    next_direction: Direction,
    food: Position,
    pub score: u32,
    width: u16,
    height: u16,
    pub game_over: bool,
    pub paused: bool,
}

impl Game {
    pub fn new(width: u16, height: u16) -> Self {
        assert!(width > 0 && height > 0, "grid dimensions must be positive");
        let start_x = width / 2;
        let start_y = height / 2;

        let snake: VecDeque<Position> = (0..3)
            .map(|i| Position::new(start_x - i, start_y))
            .collect();

        let mut game = Self {
            snake,
            direction: Direction::Right,
            next_direction: Direction::Right,
            food: Position::new(0, 0),
            score: 0,
            width,
            height,
            game_over: false,
            paused: false,
        };

        game.place_food();
        game
    }

    pub fn tick(&mut self) -> TickResult {
        if self.game_over || self.paused {
            return TickResult::None;
        }

        if !self.next_direction.is_opposite(self.direction) {
            self.direction = self.next_direction;
        }

        let head = self.next_head();
        if !self.is_in_bounds(head) {
            self.game_over = true;
            return TickResult::Died;
        }

        self.snake.push_front(head);

        let ate = if head == self.food {
            self.score += 1;
            self.place_food();
            true
        } else {
            self.snake.pop_back();
            false
        };

        let head = self.snake[0];
        if self.snake.iter().skip(1).any(|&p| p == head) {
            self.game_over = true;
            return TickResult::Died;
        }

        if ate {
            TickResult::Ate
        } else {
            TickResult::None
        }
    }

    pub fn change_direction(&mut self, dir: Direction) -> Result<(), ()> {
        if dir.is_opposite(self.direction) {
            return Err(());
        }
        self.next_direction = dir;
        Ok(())
    }

    pub fn toggle_pause(&mut self) {
        self.paused = !self.paused;
    }

    pub fn snake(&self) -> &VecDeque<Position> {
        &self.snake
    }

    pub fn food(&self) -> Position {
        self.food
    }

    pub fn width(&self) -> u16 {
        self.width
    }

    pub fn height(&self) -> u16 {
        self.height
    }

    fn next_head(&self) -> Position {
        let head = self.snake[0];
        match self.direction {
            Direction::Up => Position::new(head.x, head.y.wrapping_sub(1)),
            Direction::Down => Position::new(head.x, head.y.wrapping_add(1)),
            Direction::Left => Position::new(head.x.wrapping_sub(1), head.y),
            Direction::Right => Position::new(head.x.wrapping_add(1), head.y),
        }
    }

    fn is_in_bounds(&self, pos: Position) -> bool {
        pos.x < self.width && pos.y < self.height
    }

    fn is_occupied_by_snake(&self, pos: Position) -> bool {
        self.snake.iter().any(|&p| p == pos)
    }

    fn place_food(&mut self) {
        let mut rng = rand::rng();
        let max_attempts = (self.width as usize) * (self.height as usize);

        for _ in 0..max_attempts {
            let pos = Position::new(
                rng.random_range(0..self.width),
                rng.random_range(0..self.height),
            );
            if !self.is_occupied_by_snake(pos) {
                self.food = pos;
                return;
            }
        }

        for y in 0..self.height {
            for x in 0..self.width {
                let pos = Position::new(x, y);
                if !self.is_occupied_by_snake(pos) {
                    self.food = pos;
                    return;
                }
            }
        }
        // If we reach here, every cell is occupied by the snake — game won.
        self.game_over = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // --- Construction ---

    #[test]
    fn test_new_game_initial_state() {
        let game = Game::new(20, 15);
        assert_eq!(game.snake().len(), 3);
        assert_eq!(game.score, 0);
        assert!(!game.game_over);
        assert!(!game.paused);
    }

    #[test]
    fn test_new_game_food_not_on_snake() {
        for _ in 0..50 {
            let game = Game::new(20, 15);
            let food = game.food();
            for &seg in game.snake() {
                assert_ne!(food, seg, "food placed on snake segment");
            }
        }
    }

    #[test]
    fn test_new_game_snake_starts_center_moving_right() {
        let game = Game::new(20, 15);
        let head = game.snake()[0];
        assert_eq!(head.x, 10);
        assert_eq!(head.y, 7);
        assert_eq!(game.snake()[1].x, 9);
        assert_eq!(game.snake()[2].x, 8);
    }

    // --- Movement ---

    #[test]
    fn test_tick_moves_snake_forward() {
        let mut game = Game::new(20, 15);
        let old_head = game.snake()[0];
        game.tick();
        let new_head = game.snake()[0];
        assert_eq!(new_head.x, old_head.x + 1);
        assert_eq!(new_head.y, old_head.y);
    }

    #[test]
    fn test_tick_removes_tail_when_not_eating() {
        let mut game = Game::new(20, 15);
        let old_len = game.snake().len();
        game.tick();
        assert_eq!(game.snake().len(), old_len);
    }

    // --- Direction ---

    #[test]
    fn test_change_direction_valid() {
        let mut game = Game::new(20, 15);
        assert!(game.change_direction(Direction::Down).is_ok());
    }

    #[test]
    fn test_change_direction_180_rejected() {
        let mut game = Game::new(20, 15);
        // Snake starts moving right, so left should be rejected
        assert!(game.change_direction(Direction::Left).is_err());
    }

    #[test]
    fn test_change_direction_90_degree_turns() {
        let mut game = Game::new(20, 15);
        // Moving right → down and up are ok
        assert!(game.change_direction(Direction::Down).is_ok());
        assert!(game.change_direction(Direction::Up).is_ok());
        // But not left (opposite)
        assert!(game.change_direction(Direction::Left).is_err());
    }

    #[test]
    fn test_direction_buffering_one_turn_per_tick() {
        let mut game = Game::new(20, 15);
        // Queue up, then immediately queue left — should be accepted because
        // direction hasn't been applied yet (still right)
        assert!(game.change_direction(Direction::Down).is_ok());
        // current direction is still right, so left is still opposite
        assert!(game.change_direction(Direction::Left).is_err());
    }

    #[test]
    fn test_is_opposite() {
        assert!(Direction::Up.is_opposite(Direction::Down));
        assert!(Direction::Down.is_opposite(Direction::Up));
        assert!(Direction::Left.is_opposite(Direction::Right));
        assert!(Direction::Right.is_opposite(Direction::Left));
        assert!(!Direction::Up.is_opposite(Direction::Left));
        assert!(!Direction::Up.is_opposite(Direction::Right));
        assert!(!Direction::Up.is_opposite(Direction::Up));
    }

    // --- Collisions ---

    #[test]
    fn test_wall_collision_right() {
        let mut game = Game::new(10, 10);
        while game.snake()[0].x < 9 {
            game.tick();
        }
        assert!(!game.game_over);
        let result = game.tick();
        assert_eq!(result, TickResult::Died);
        assert!(game.game_over);
    }

    #[test]
    fn test_wall_collision_top() {
        let mut game = Game::new(10, 10);
        game.change_direction(Direction::Up).unwrap();
        while game.snake()[0].y > 0 {
            game.tick();
        }
        assert!(!game.game_over);
        let result = game.tick();
        assert_eq!(result, TickResult::Died);
        assert!(game.game_over);
    }

    #[test]
    fn test_wall_collision_left() {
        let mut game = Game::new(10, 10);
        game.change_direction(Direction::Up).unwrap();
        game.tick();
        game.change_direction(Direction::Left).unwrap();
        while game.snake()[0].x > 0 {
            game.tick();
        }
        assert!(!game.game_over);
        let result = game.tick();
        assert_eq!(result, TickResult::Died);
        assert!(game.game_over);
    }

    #[test]
    fn test_wall_collision_bottom() {
        let mut game = Game::new(10, 10);
        game.change_direction(Direction::Down).unwrap();
        while game.snake()[0].y < 9 {
            game.tick();
        }
        assert!(!game.game_over);
        let result = game.tick();
        assert_eq!(result, TickResult::Died);
        assert!(game.game_over);
    }

    #[test]
    fn test_self_collision() {
        let mut game = Game::new(20, 20);
        // Grow the snake to length 6 by eating food directly ahead
        let head = game.snake()[0];
        game.food = Position::new(head.x + 1, head.y);
        game.tick(); // len 4
        let head = game.snake()[0];
        game.food = Position::new(head.x + 1, head.y);
        game.tick(); // len 5
        let head = game.snake()[0];
        game.food = Position::new(head.x + 1, head.y);
        game.tick(); // len 6

        // Now make a tight loop: down, left, up → hits own body
        game.change_direction(Direction::Down).unwrap();
        game.tick();
        game.change_direction(Direction::Left).unwrap();
        game.tick();
        // Turning up should cause head to run into an older body segment
        game.change_direction(Direction::Up).unwrap();
        let result = game.tick();
        assert_eq!(result, TickResult::Died);
        assert!(game.game_over);
    }

    // --- Scoring ---

    #[test]
    fn test_score_increments_on_food() {
        let mut game = Game::new(20, 15);
        // Place food directly in front of the snake
        let head = game.snake()[0];
        game.food = Position::new(head.x + 1, head.y);
        let result = game.tick();
        assert_eq!(result, TickResult::Ate);
        assert_eq!(game.score, 1);
    }

    #[test]
    fn test_snake_grows_when_eating() {
        let mut game = Game::new(20, 15);
        let old_len = game.snake().len();
        let head = game.snake()[0];
        game.food = Position::new(head.x + 1, head.y);
        game.tick();
        assert_eq!(game.snake().len(), old_len + 1);
    }

    #[test]
    fn test_new_food_not_on_snake_after_eating() {
        let mut game = Game::new(20, 15);
        let head = game.snake()[0];
        game.food = Position::new(head.x + 1, head.y);
        game.tick();
        // Verify new food is not on any snake segment
        for &seg in game.snake() {
            assert_ne!(game.food(), seg);
        }
    }

    // --- Pause ---

    #[test]
    fn test_pause_prevents_movement() {
        let mut game = Game::new(20, 15);
        let before = game.snake()[0];
        game.toggle_pause();
        assert!(game.paused);
        game.tick();
        assert_eq!(game.snake()[0], before);
    }

    #[test]
    fn test_unpause_resumes_movement() {
        let mut game = Game::new(20, 15);
        game.toggle_pause();
        game.toggle_pause();
        assert!(!game.paused);
        let before = game.snake()[0];
        game.tick();
        assert_ne!(game.snake()[0], before);
    }

    // --- Game over stops movement ---

    #[test]
    fn test_game_over_stops_movement() {
        let mut game = Game::new(10, 10);
        // Move head to right wall
        game.change_direction(Direction::Up).unwrap();
        game.tick();
        game.change_direction(Direction::Right).unwrap();
        while game.snake()[0].x < 9 {
            game.tick();
        }
        let result = game.tick();
        assert_eq!(result, TickResult::Died);
        assert!(game.game_over);
        // More ticks shouldn't change anything
        let head = game.snake()[0];
        game.tick();
        assert_eq!(game.snake()[0], head);
        assert!(game.game_over);
    }
}
