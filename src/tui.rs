use std::io;
use std::time::Duration;

use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use crossterm::execute;
use crossterm::terminal::{self, EnterAlternateScreen, LeaveAlternateScreen};
use ratatui::Frame;
use ratatui::backend::CrosstermBackend;
use ratatui::layout::{Alignment, Position, Rect};
use ratatui::style::{Color, Style};
use ratatui::widgets::{Block, Borders, Paragraph};

use crate::game::Game;

pub type Backend = CrosstermBackend<std::io::Stdout>;
pub type Terminal = ratatui::Terminal<Backend>;

pub fn setup() -> io::Result<Terminal> {
    terminal::enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = Backend::new(stdout);
    Terminal::new(backend)
}

pub fn teardown(terminal: &mut Terminal) -> io::Result<()> {
    terminal::disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()
}

pub fn poll_key(timeout: Duration) -> io::Result<Option<KeyCode>> {
    if !event::poll(timeout)? {
        return Ok(None);
    }
    match event::read()? {
        Event::Key(key) if key.kind != KeyEventKind::Release => Ok(Some(key.code)),
        _ => Ok(None),
    }
}

pub fn wait_for_key() -> io::Result<()> {
    loop {
        if poll_key(Duration::from_millis(100))?.is_some() {
            return Ok(());
        }
    }
}

pub fn render(frame: &mut Frame, game: &Game) {
    let area = frame.area();

    if area.width < 32 || area.height < 17 {
        let msg = "Terminal too small";
        let para = Paragraph::new(msg)
            .style(Style::default().fg(Color::White))
            .alignment(Alignment::Center);
        frame.render_widget(para, area);
        return;
    }

    let board_width = game.width() + 2;
    let board_height = game.height() + 2;
    let x_offset = (area.width.saturating_sub(board_width)) / 2;
    let y_offset = (area.height.saturating_sub(board_height)) / 2;

    let board_area = Rect::new(x_offset, y_offset, board_width, board_height);

    let title = title_text(game.score, game.snake().len(), board_width.saturating_sub(2));

    let block = Block::default()
        .title(title)
        .title_alignment(Alignment::Center)
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::White));

    let inner = block.inner(board_area);
    frame.render_widget(block, board_area);

    // Draw food
    {
        let pos = Position::new(inner.left() + game.food().x, inner.top() + game.food().y);
        if inner.contains(pos)
            && let Some(cell) = frame.buffer_mut().cell_mut(pos)
        {
            cell.set_char('@').set_fg(Color::Red);
        }
    }

    // Draw snake
    for (i, &seg) in game.snake().iter().enumerate() {
        let pos = Position::new(inner.left() + seg.x, inner.top() + seg.y);
        if !inner.contains(pos) {
            continue;
        }
        if let Some(cell) = frame.buffer_mut().cell_mut(pos) {
            if i == 0 {
                cell.set_char('█').set_fg(Color::Rgb(0, 255, 0));
            } else {
                cell.set_char('█').set_fg(Color::Rgb(0, 180, 0));
            }
        }
    }

    // Draw pause overlay
    if game.paused {
        let msg = " PAUSED — Press SPACE to resume ";
        draw_overlay(frame, area, msg);
    }
}

pub fn render_game_over(frame: &mut Frame, game: &Game, blink_on: bool, show_prompt: bool) {
    let area = frame.area();

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::White))
        .style(Style::default().bg(Color::Black));

    frame.render_widget(block, area);

    let score_line = format!("Score: {}  |  Length: {}", game.score, game.snake().len());

    let game_over_y = area.height.saturating_sub(4) / 2;
    let score_y = game_over_y + 2;

    if blink_on {
        render_centered(
            frame,
            area,
            game_over_y,
            "GAME OVER",
            Color::Rgb(255, 80, 80),
        );
    }
    render_centered(frame, area, score_y, &score_line, Color::White);
    if show_prompt {
        render_centered(
            frame,
            area,
            score_y + 2,
            "Press any key to exit",
            Color::Gray,
        );
    }
}

fn render_centered(frame: &mut Frame, area: Rect, y: u16, text: &str, color: Color) {
    let x = area.left() + (area.width.saturating_sub(text.len() as u16)) / 2;
    let style = Style::default().fg(color).bg(Color::Black);
    for (i, ch) in text.chars().enumerate() {
        let pos = Position::new(x + i as u16, y);
        if area.contains(pos)
            && let Some(cell) = frame.buffer_mut().cell_mut(pos)
        {
            cell.set_char(ch).set_style(style);
        }
    }
}

fn draw_overlay(frame: &mut Frame, area: Rect, text: &str) {
    let y = area.top() + (area.height / 2).saturating_sub(1);
    let bg = Style::default().bg(Color::Black).fg(Color::Yellow);
    let x = area.left() + (area.width.saturating_sub(text.len() as u16)) / 2;
    for (i, ch) in text.chars().enumerate() {
        let pos = Position::new(x + i as u16, y);
        if area.contains(pos)
            && let Some(cell) = frame.buffer_mut().cell_mut(pos)
        {
            cell.set_char(ch).set_style(bg);
        }
    }
}

fn title_text(score: u32, len: usize, max_width: u16) -> String {
    let full = format!(" Snake Game  |  Score: {}  |  Len: {} ", score, len);
    if full.len() as u16 <= max_width {
        return full;
    }
    let compact = format!(" Score: {} | Len: {} ", score, len);
    if compact.len() as u16 <= max_width {
        return compact;
    }
    format!(" S:{} L:{} ", score, len)
}
