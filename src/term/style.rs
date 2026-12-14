use ratatui::style::{Color, Style};
use ratatui::symbols::border;

pub const HIGHLIGHT: Style = Style::new().bg(Color::Blue).bold();
pub const BORDER: Style = Style::new().fg(Color::Green);
pub const BORDER_INACTIVE: Style = Style::new().fg(Color::Gray);
pub const PROJECT: Style = Style::new().fg(Color::LightGreen);
pub const TIME: Style = Style::new().fg(Color::LightMagenta);
pub const DATE: Style = Style::new().fg(Color::LightYellow);
pub const TITLE: Style = Style::new().fg(Color::White);
pub const KEY: Style = Style::new().fg(Color::LightCyan).bold();
pub const ERROR: Style = Style::new().fg(Color::Red);
pub const POSITIVE: Style = Style::new().fg(Color::Green);
pub const NEGATIVE: Style = Style::new().fg(Color::Red);
pub const BORDERS: border::Set<'static> = border::ROUNDED;

pub fn border(active: bool) -> Style {
    if active { BORDER } else { BORDER_INACTIVE }
}
