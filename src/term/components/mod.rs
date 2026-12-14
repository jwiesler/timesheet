//! UI components.
//!
//! Every component exposes the same inherent methods (deliberately without a shared trait):
//! - `render(&mut self, area: Rect, frame: &mut Frame<'_>)` draws the component into `area`
//! - `handle_event(&mut self, event: &Event) -> Option<Output>` processes input and returns the
//!   component's result, if any. Display-only components ([`alert::Alert`],
//!   [`summary::Summary`]) don't handle events.
//! - `controls() -> &'static [(&'static str, KeyCode)]` lists the key bindings to show
//!
//! Main views ([`month::Month`], [`load_error::LoadError`]) additionally provide
//! `title(&self) -> Line<'static>`, shown after the month in the title of the surrounding frame.

use ratatui::Frame;
use ratatui::crossterm::event::{Event, KeyCode, MouseEventKind};
use ratatui::layout::{Constraint, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Clear, ListState, Widget};
use times::{Date, Minutes};

use crate::term::style::{BORDER, BORDERS, NEGATIVE, POSITIVE, TITLE};

pub mod add;
pub mod alert;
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

/// Clears and draws a bordered popup centered in `area` with `inner_height` lines of content.
/// Returns the inner area to render the content into.
fn popup<'a>(
    area: Rect,
    inner_height: u16,
    title: impl Into<Line<'a>>,
    frame: &mut Frame<'_>,
) -> Rect {
    let buf = frame.buffer_mut();
    let area = popup_rect(area, inner_height + 2);
    Clear.render(area, buf);
    let block = Block::bordered()
        .title_top(Span::default())
        .title_top(title)
        .border_set(BORDERS)
        .border_style(BORDER);
    (&block).render(area, buf);
    block.inner(area)
}

/// Month formatted as `MM-YYYY`.
fn month_label(date: Date) -> String {
    format!("{:0>2}-{}", date.month(), date.year())
}

/// Title span of a month view.
pub fn month_title(date: Date) -> Span<'static> {
    Span::from(format!(" Monat {} ", month_label(date))).style(TITLE)
}

/// Difference of `actual` to `expected`, colored by its sign.
pub fn time_delta(actual: Minutes, expected: Minutes) -> Span<'static> {
    let delta = actual.delta(expected);
    let style = if delta.is_deficit() {
        NEGATIVE
    } else {
        POSITIVE
    };
    Span::from(delta.to_string()).style(style)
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
