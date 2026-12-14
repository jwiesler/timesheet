use ratatui::Frame;
use ratatui::crossterm::event::{Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::layout::Rect;
use ratatui::text::Line;
use ratatui::widgets::Widget;
use tui_input::Input;
use tui_input::backend::crossterm::EventHandler;

#[derive(Default)]
pub struct SimpleInput {
    value: String,
}

impl SimpleInput {
    pub fn handle_event(&mut self, e: &Event) -> bool {
        let Event::Key(KeyEvent {
            code,
            modifiers,
            kind,
            state: _,
        }) = e
        else {
            return false;
        };
        let valid_event = *kind == KeyEventKind::Press || *kind == KeyEventKind::Repeat;
        if !valid_event {
            return false;
        }
        match (*code, *modifiers) {
            (KeyCode::Char(c), KeyModifiers::SHIFT | KeyModifiers::NONE) => {
                self.value.push(c);
                true
            }
            (KeyCode::Backspace, KeyModifiers::NONE) => {
                self.value.pop();
                true
            }
            (KeyCode::Backspace, KeyModifiers::ALT) => {
                self.value.clear();
                true
            }
            _ => false,
        }
    }

    pub fn value(&self) -> &str {
        &self.value
    }
}

/// Single-line text input that is submitted with enter.
#[derive(Default)]
pub struct TextInput {
    input: Input,
}

impl TextInput {
    /// Returns the entered text and clears the input if enter was pressed on a non-empty input.
    pub fn handle_event(&mut self, event: &Event) -> Option<String> {
        if let Event::Key(key) = event
            && event.is_key_press()
            && key.code == KeyCode::Enter
            && !self.input.value().is_empty()
        {
            return Some(self.input.value_and_reset());
        }
        self.input.handle_event(event);
        None
    }

    pub fn render(&self, area: Rect, frame: &mut Frame<'_>) {
        Line::from(self.input.value()).render(area, frame.buffer_mut());
        let scroll = self.input.visual_scroll(area.width as usize);

        // Ratatui hides the cursor unless it's explicitly set. Position the cursor past the
        // end of the input text on the input line
        let x = self.input.visual_cursor().max(scroll) - scroll;
        frame.set_cursor_position((area.x + u16::try_from(x).unwrap(), area.y));
    }
}
