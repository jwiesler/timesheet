use ratatui::Frame;
use ratatui::crossterm::event::{Event, KeyCode};
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Clear, Widget};
use tui_input::Input;
use tui_input::backend::crossterm::EventHandler;

use crate::term::components::popup_rect;
use crate::term::style::{BORDER, BORDERS};

pub enum Control {
    New { name: String },
    Hide,
}

#[derive(Default)]
pub struct New {
    input: Input,
}

impl New {
    pub fn handle_event(&mut self, event: &Event) -> Option<Control> {
        if let Event::Key(key) = event
            && event.is_key_press()
            && let KeyCode::Esc = key.code
        {
            return Some(Control::Hide);
        }

        if let Event::Key(key) = event
            && event.is_key_press()
            && key.code == KeyCode::Enter
            && !self.input.value().is_empty()
        {
            return Some(Control::New {
                name: self.input.value_and_reset(),
            });
        }
        self.input.handle_event(event);
        None
    }

    pub fn controls() -> &'static [(&'static str, KeyCode)] {
        &[("Confirm", KeyCode::Enter), ("Cancel", KeyCode::Esc)]
    }

    pub fn render(&mut self, area: Rect, frame: &mut Frame<'_>) {
        let height = 1 + 2;
        let area = popup_rect(area, height);
        Clear.render(area, frame.buffer_mut());
        let title = Line::from(Span::from("Create month"));
        let block = Block::bordered()
            .title_top(Span::default())
            .title_top(title)
            .border_set(BORDERS)
            .border_style(BORDER);
        (&block).render(area, frame.buffer_mut());
        let area = block.inner(area);
        Line::from(self.input.value()).render(area, frame.buffer_mut());
        let scroll = self.input.visual_scroll(area.width as usize);

        // Ratatui hides the cursor unless it's explicitly set. Position the  cursor past the
        // end of the input text and one line down from the border to the input line
        let x = self.input.visual_cursor().max(scroll) - scroll;
        frame.set_cursor_position((area.x + u16::try_from(x).unwrap(), area.y));
    }
}
