use std::{
    cmp::Ordering,
    fs,
    time::{Duration, Instant},
};

use color_eyre::eyre::Result;
use crossterm::event::{self, Event, KeyCode};
use rand;
use ratatui::{
    DefaultTerminal,
    layout::Flex,
    prelude::*,
    text::Line,
    widgets::{Block, Borders, HighlightSpacing, List, ListState, Paragraph, Widget},
};

const HIGH_SCORE_FILE_PATH: &str = "highscore.txt";

#[derive(Default, Debug)]
enum Screen {
    #[default]
    Playing,
    Won,
}

#[derive(Debug)]
enum Message {
    Big,
    Small,
    Invalid,
    Correct,
    RangeError,
}

#[derive(Debug, Default)]
struct GameState {
    secret: u32,
    attempts: u32,
    screen: Screen,
    message: Option<Message>,
    guess: String,
    list_state: ListState,
    best_score: Option<u32>,
    won_at: Option<Instant>,
}

impl GameState {
    fn new() -> Self {
        Self {
            secret: rand::random_range(0..=100),
            attempts: 0,
            screen: Screen::default(),
            message: None,
            guess: String::new(),
            list_state: ListState::default().with_selected(Some(0)),
            won_at: None,
            best_score: load_highscore(),
        }
    }

    fn reset(&mut self) {
        self.attempts = 0;
        self.guess = String::new();
        self.screen = Screen::default();
        self.secret = rand::random_range(0..=100);
        self.message = None;
        self.list_state = ListState::default().with_selected(Some(0));
        self.won_at = None;
    }
}

fn main() -> Result<()> {
    color_eyre::install()?;
    let mut terminal = ratatui::init();
    let app_result = run(&mut terminal);
    ratatui::restore();
    app_result
}

fn run(terminal: &mut DefaultTerminal) -> Result<()> {
    let mut state = GameState::new();

    loop {
        terminal.draw(|f| render(f, &mut state))?;

        if let Some(time) = state.won_at {
            if time.elapsed().as_secs() >= 2 {
                state.screen = Screen::Won;
                state.won_at = None;
            }
        }

        if event::poll(Duration::from_millis(50))? {
            if let Event::Key(key) = event::read()? {
                match state.screen {
                    Screen::Playing => {
                        if handle_playing_key_events(key.code, &mut state)? {
                            break;
                        }
                    }
                    Screen::Won => {
                        if handle_won_key_events(key.code, &mut state)? {
                            break;
                        }
                    }
                }
            }
        }
    }
    Ok(())
}

// To handle playing screen events
fn handle_playing_key_events(key: KeyCode, mut state: &mut GameState) -> Result<bool> {
    match key {
        KeyCode::Esc => return Ok(true),
        KeyCode::Char('R') => {
            state.reset();
        }
        KeyCode::Backspace => {
            state.guess.pop();
        }
        KeyCode::Char(c) => {
            state.guess.push(c);
        }
        KeyCode::Enter => {
            if let Ok(input) = state.guess.trim().parse::<u32>() {
                if !(0..=100).contains(&input) {
                    state.message = Some(Message::RangeError);
                    state.guess.clear();
                    return Ok(false);
                }
                state.attempts += 1;
                match input.cmp(&state.secret) {
                    Ordering::Less => {
                        state.message = Some(Message::Small);
                    }
                    Ordering::Greater => {
                        state.message = Some(Message::Big);
                    }
                    Ordering::Equal => {
                        state.message = Some(Message::Correct);
                        state.won_at = Some(Instant::now());
                        update_highscore(&mut state);
                    }
                }
            } else {
                state.message = Some(Message::Invalid);
            }
            state.guess.clear();
        }
        _ => {}
    }
    Ok(false)
}

// To handle won screen events
fn handle_won_key_events(key: KeyCode, state: &mut GameState) -> Result<bool> {
    match key {
        KeyCode::Down => {
            state.list_state.select_next();
        }
        KeyCode::Up => {
            state.list_state.select_previous();
        }
        KeyCode::Enter => {
            if let Some(selected) = state.list_state.selected() {
                match selected {
                    0 => state.reset(),
                    1 => return Ok(true),
                    _ => {}
                }
            }
        }
        _ => {}
    }

    Ok(false)
}

fn render(frame: &mut Frame, state: &mut GameState) {
    // Outer block
    let [border_area] = Layout::vertical([Constraint::Fill(1)]).areas(frame.area());

    match state.screen {
        Screen::Playing => render_playing_screen(state, border_area, frame),
        Screen::Won => render_won_screen(state, border_area, frame),
    }
}

// Playing screen
fn render_playing_screen(
    state: &GameState,
    border_area: ratatui::prelude::Rect,
    frame: &mut Frame<'_>,
) {
    let instructions = Line::from(vec![
        " Quit ".into(),
        "<Esc>".bold().gray(),
        " Reset ".into(),
        "<R>".bold().gray(),
        " Submit ".into(),
        "<Enter> ".bold().gray(),
    ]);

    Block::bordered()
        .border_style(Style::new().fg(Color::Blue))
        .border_set(symbols::border::ROUNDED)
        .title_top(
            Line::from("Guess The Number")
                .centered()
                .style(Style::new().blue().bold()),
        )
        .title_bottom(instructions.centered())
        .render(border_area, frame.buffer_mut());

    // Main Game area
    let inner = Layout::vertical([Constraint::Fill(1), Constraint::Length(3)])
        .vertical_margin(2)
        .horizontal_margin(1)
        .split(border_area);

    let game_center = Layout::vertical([Constraint::Length(3)])
        .flex(Flex::Center)
        .split(inner[0]);

    let display_style = Style::new().red();
    let styled_message = match state.message {
        Some(Message::Big) => Span::styled("Too big!", display_style),
        Some(Message::Small) => Span::styled("Too small!", display_style),
        Some(Message::Correct) => Span::styled(
            "🎉 You won!",
            Style::default()
                .fg(Color::Green)
                .bold()
                .italic()
                .slow_blink(),
        ),
        Some(Message::Invalid) => Span::styled("Invalid input", display_style),
        Some(Message::RangeError) => Span::styled("1-100 only", display_style),
        _ => Span::styled("?", Style::default().fg(Color::White).bold()),
    };

    let display_lines = vec![
        Line::from(styled_message),
        Line::from(format!("Attempts: {}", state.attempts)),
        Line::from(format!(
            "Best: {}",
            state.best_score.map_or("--".into(), |s| s.to_string())
        )),
    ];

    frame.render_widget(Paragraph::new(display_lines).centered(), game_center[0]);

    let input_text = if state.guess.trim().is_empty() {
        "Enter Your Guess".into()
    } else {
        format!("{}", state.guess.trim())
    };
    frame.render_widget(
        Paragraph::new(input_text).centered().block(
            Block::default()
                .borders(Borders::TOP | Borders::BOTTOM)
                .border_style(Style::new().gray()),
        ),
        inner[1],
    );
}

// Won Screen
fn render_won_screen(
    state: &mut GameState,
    border_area: ratatui::prelude::Rect,
    frame: &mut Frame<'_>,
) {
    let instructions = Line::from(vec![
        " Up ".into(),
        "<Up>".bold().gray(),
        " Down ".into(),
        "<Down>".bold().gray(),
        " Select ".into(),
        "<Enter> ".bold().gray(),
    ]);

    Block::bordered()
        .border_style(Style::new().fg(Color::Green))
        .border_set(symbols::border::ROUNDED)
        .title_top(
            Line::from(" 🎉 You Won ")
                .centered()
                .style(Style::new().green().bold()),
        )
        .title_bottom(instructions.centered().green().bold())
        .render(border_area, frame.buffer_mut());

    let area = Layout::vertical([Constraint::Length(4)])
        .flex(Flex::Center)
        .split(border_area);

    let area = Layout::horizontal([Constraint::Length(20)])
        .flex(Flex::Center)
        .split(area[0]);

    let list_items = ["Play Again", "Quit"];

    let list = List::new(list_items)
        .highlight_style(Style::new().green())
        .highlight_symbol("> ")
        .highlight_spacing(HighlightSpacing::Always);
    frame.render_stateful_widget(list, area[0], &mut state.list_state);
}

fn load_highscore() -> Option<u32> {
    fs::read_to_string(HIGH_SCORE_FILE_PATH)
        .ok()
        .and_then(|score| score.trim().parse::<u32>().ok())
}

fn save_highscore(score: u32) {
    let _ = fs::write(HIGH_SCORE_FILE_PATH, score.to_string());
}

fn update_highscore(state: &mut GameState) {
    if state.best_score.map_or(true, |best| state.attempts < best) {
        state.best_score = Some(state.attempts);
        save_highscore(state.attempts);
    }
}
