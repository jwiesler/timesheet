use std::error::Error as _;
use std::path::PathBuf;
use std::rc::Rc;

use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{Event, KeyCode, MouseEventKind};
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::prelude::{Line, Span, Widget};
use ratatui::style::{Color, Style};
use ratatui::text::Text;
use ratatui::widgets::{Block, Clear, Padding, Paragraph, Wrap};
use times::Date;

use crate::term::app::Control;
use crate::term::components::alert::h_center;
use crate::term::model;
use crate::term::style::{BORDER, BORDERS, HIGHLIGHT};

/// Error dialog shown in place of a month whose timesheet failed to load.
pub struct LoadError {
    date: Date,
    path: Rc<PathBuf>,
    message: String,
    line: Option<usize>,
    scroll: u16,
}

impl LoadError {
    pub fn new(date: Date, path: Rc<PathBuf>, error: &model::Error) -> Self {
        let mut message = error.to_string();
        let mut source = error.source();
        while let Some(err) = source {
            message.push('\n');
            message.push_str(&err.to_string());
            source = err.source();
        }
        Self {
            date,
            path,
            message,
            line: error.line(),
            scroll: 0,
        }
    }

    pub fn date(&self) -> Date {
        self.date
    }

    pub fn path(&self) -> &Rc<PathBuf> {
        &self.path
    }

    /// Line of the first error, or the start of the file if unknown.
    pub fn line(&self) -> u32 {
        self.line.and_then(|line| line.try_into().ok()).unwrap_or(1)
    }

    pub fn controls() -> &'static [(&'static str, KeyCode)] {
        &[("Edit", KeyCode::Char('e')), ("Reload", KeyCode::Char('r'))]
    }

    pub fn render(&mut self, area: Rect, buf: &mut Buffer) -> Line<'static> {
        let error_style = Style::new().fg(Color::Red);
        let mut text = Text::default();
        for line in self.message.lines() {
            text.push_line(Line::from(line.to_owned()).style(error_style));
        }

        // Size the dialog to its content: at most 80 columns, at least wide enough for the
        // buttons, and never larger than the available area
        let content_width = text.width().min(80);
        let width = u16::try_from(content_width + 4)
            .unwrap_or(u16::MAX)
            .min(area.width);
        let inner_width = usize::from(width.saturating_sub(4).max(1));
        // Estimate of the wrapped height
        let text_height = text
            .lines
            .iter()
            .map(|line| line.width().div_ceil(inner_width).max(1))
            .sum::<usize>();

        let height = u16::try_from(text_height + 2)
            .unwrap_or(u16::MAX)
            .min(area.height);
        let dialog = area.centered(Constraint::Length(width), Constraint::Length(height));

        let block = Block::bordered()
            .title(" Error ")
            .border_set(BORDERS)
            .border_style(BORDER)
            .padding(Padding::horizontal(1));
        Clear.render(dialog, buf);
        (&block).render(dialog, buf);
        let text_area = block.inner(dialog);

        let max_scroll = text_height.saturating_sub(usize::from(text_area.height));
        self.scroll = self
            .scroll
            .min(u16::try_from(max_scroll).unwrap_or(u16::MAX));
        Paragraph::new(text)
            .wrap(Wrap { trim: false })
            .scroll((self.scroll, 0))
            .render(text_area, buf);

        Line::from(vec![
            Span::from(format!(
                " Monat {:0>2}-{} ",
                self.date.month(),
                self.date.year()
            ))
            .style(Style::new().fg(Color::White)),
            Span::from("-> invalid ").style(error_style),
        ])
    }

    pub fn handle_event(&mut self, e: &Event) -> Option<Control> {
        match e {
            Event::Mouse(event) => match event.kind {
                MouseEventKind::ScrollUp => self.scroll = self.scroll.saturating_sub(1),
                MouseEventKind::ScrollDown => self.scroll = self.scroll.saturating_add(1),
                _ => {}
            },
            Event::Key(event) if event.is_press() => match event.code {
                KeyCode::Up => self.scroll = self.scroll.saturating_sub(1),
                KeyCode::Down => self.scroll = self.scroll.saturating_add(1),
                KeyCode::Char('e') => return Some(Control::Edit),
                KeyCode::Char('r') => return Some(Control::Reload),
                _ => {}
            },
            _ => {}
        }
        None
    }
}
