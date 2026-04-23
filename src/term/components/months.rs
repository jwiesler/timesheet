use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{Event, KeyCode};
use ratatui::layout::Rect;
use ratatui::prelude::{Line, Span};
use ratatui::widgets::{Block, Clear, Widget};
use times::Date;

use crate::term::components::input::SimpleInput;
use crate::term::components::popup_rect;
use crate::term::components::select::ListSelect;
use crate::term::style::{BORDER, BORDERS};

pub struct Months {
    list: Box<ListSelect>,
    input: SimpleInput,
    options: Vec<usize>,
    unfiltered: Vec<String>,
}

pub enum Control {
    Hide,
    Month(usize),
}

impl Months {
    pub fn new(months: impl IntoIterator<Item = Date>, current: usize) -> Months {
        let all_months: Vec<_> = months
            .into_iter()
            .map(|date| format!("{:0>2}-{}", date.month(), date.year()))
            .collect();
        Self {
            list: Box::new(Self::build_list(all_months.iter().cloned(), Some(current))),
            options: (0..all_months.len()).collect(),
            input: SimpleInput::default(),
            unfiltered: all_months,
        }
    }

    fn build_list(months: impl IntoIterator<Item = String>, current: Option<usize>) -> ListSelect {
        ListSelect::new(
            months.into_iter().map(|date| (date.into(), None)).collect(),
            current,
        )
    }

    pub fn render(&mut self, area: Rect, buf: &mut Buffer) {
        let height = self.list.height().min(12) + 2;
        let area = popup_rect(area, height);
        Clear.render(area, buf);
        let input = self.input.value();
        let months = Span::from("Months");
        let title = if input.is_empty() {
            Line::from(months)
        } else {
            Line::from(vec![
                months,
                Span::from(" · /"),
                Span::from(input),
                Span::from("_"),
            ])
        };
        let block = Block::bordered()
            .title_top(Span::default())
            .title_top(title)
            .border_set(BORDERS)
            .border_style(BORDER);
        let inner = block.inner(area);
        block.render(area, buf);
        self.list.render(inner, buf);
    }

    pub fn handle_event(&mut self, e: &Event) -> Option<Control> {
        if let Event::Key(key) = e
            && e.is_key_press()
            && let KeyCode::Esc = key.code
        {
            return Some(Control::Hide);
        }
        if self.input.handle_event(e) {
            let mut current = self
                .list
                .current()
                .and_then(|c| self.options.get(c))
                .copied();
            let mut new_values = Vec::new();
            let mut options = Vec::new();
            for (i, value) in self.unfiltered.iter().enumerate() {
                if Some(i) == current {
                    current = Some(new_values.len());
                }
                if value.contains(self.input.value()) {
                    new_values.push(value.clone());
                    options.push(i);
                }
            }
            self.options = options;
            if !new_values.is_empty() && current.is_none() {
                current = Some(0);
            }
            self.list = Self::build_list(new_values, current).into();
        }
        self.list
            .handle_event(e)
            .map(|i| Control::Month(self.options[i]))
    }

    pub fn controls() -> &'static [(&'static str, KeyCode)] {
        &[("Confirm", KeyCode::Enter), ("Cancel", KeyCode::Esc)]
    }
}
