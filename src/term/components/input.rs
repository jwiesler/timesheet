use ratatui::crossterm::event::{Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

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
