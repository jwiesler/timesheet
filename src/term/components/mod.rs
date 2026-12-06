use ratatui::crossterm::event::{Event, KeyCode, MouseEventKind};
use ratatui::layout::{Constraint, Rect};
use ratatui::widgets::ListState;

pub mod add;
pub mod alert;
pub mod command;
mod input;
pub mod load_error;
pub mod month;
pub mod months;
pub mod new;
pub mod select;
pub mod summary;

fn popup_rect(area: Rect, height: u16) -> Rect {
    let min_width = 30;
    let width = if area.width > min_width {
        min_width + (area.width - min_width) / 4
    } else {
        area.width
    };

    area.centered(Constraint::Length(width), Constraint::Length(height))
}

fn handle_scroll(state: &mut ListState, e: &Event) {
    if let Event::Mouse(event) = e {
        match event.kind {
            MouseEventKind::ScrollUp => {
                state.scroll_up_by(1);
            }
            MouseEventKind::ScrollDown => {
                state.scroll_down_by(1);
            }
            _ => {}
        }
    }
    if let Event::Key(event) = e
        && event.is_press()
    {
        match event.code {
            KeyCode::Down => {
                state.scroll_down_by(1);
            }
            KeyCode::Up => {
                state.scroll_up_by(1);
            }
            _ => {}
        }
    }
}
