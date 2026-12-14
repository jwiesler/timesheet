use ratatui::Frame;
use ratatui::crossterm::event::{Event, KeyCode};
use ratatui::layout::Rect;

use crate::term::components::input::TextInput;
use crate::term::components::popup;

pub struct NewMonth {
    pub name: String,
}

#[derive(Default)]
pub struct New {
    input: TextInput,
}

impl New {
    pub fn handle_event(&mut self, event: &Event) -> Option<NewMonth> {
        self.input.handle_event(event).map(|name| NewMonth { name })
    }

    pub fn controls() -> &'static [(&'static str, KeyCode)] {
        &[("confirm", KeyCode::Enter)]
    }

    pub fn render(&mut self, area: Rect, frame: &mut Frame<'_>) {
        let area = popup(area, 1, "New month", frame);
        self.input.render(area, frame);
    }
}
