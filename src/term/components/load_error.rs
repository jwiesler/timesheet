use ratatui::Frame;
use ratatui::crossterm::event::{Event, KeyCode, MouseEventKind};
use ratatui::layout::{Constraint, Rect};
use ratatui::prelude::{Line, Span, Widget};
use ratatui::text::Text;
use ratatui::widgets::{Block, Clear, Padding, Paragraph, Wrap};

use crate::term::app::Control;
use crate::term::style::{BORDER, BORDERS, ERROR};

/// Error dialog shown in place of a month whose timesheet failed to load.
pub struct LoadError {
    message: String,
    line: Option<usize>,
    scroll: u16,
}

impl LoadError {
    pub fn new(error: times::load::Error) -> Self {
        let line = error.line();
        // Error followed by its causes, one per line
        let message = anyhow::Error::from(error)
            .chain()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("\n");
        Self {
            message,
            line,
            scroll: 0,
        }
    }

    /// Line of the first error, or the start of the file if unknown.
    pub fn line(&self) -> u32 {
        self.line.and_then(|line| line.try_into().ok()).unwrap_or(1)
    }

    pub fn controls() -> &'static [(&'static str, KeyCode)] {
        &[("edit", KeyCode::Char('e')), ("reload", KeyCode::Char('r'))]
    }

    #[expect(clippy::unused_self, reason = "uniform component interface")]
    pub fn title(&self) -> Line<'static> {
        Line::from(Span::from("-> invalid ").style(ERROR))
    }

    pub fn render(&mut self, area: Rect, frame: &mut Frame<'_>) {
        let buf = frame.buffer_mut();
        let mut text = Text::default();
        for line in self.message.lines() {
            text.push_line(Line::from(line.to_owned()).style(ERROR));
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
