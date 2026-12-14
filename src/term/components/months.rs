use ratatui::Frame;
use ratatui::crossterm::event::{Event, KeyCode};
use ratatui::layout::Rect;
use ratatui::prelude::{Line, Span};
use times::Date;

use crate::term::components::input::SimpleInput;
use crate::term::components::select::ListSelect;
use crate::term::components::{month_label, popup};

pub struct Months {
    list: Box<ListSelect>,
    input: SimpleInput,
    options: Vec<usize>,
    unfiltered: Vec<String>,
}

pub struct MonthSelected {
    pub index: usize,
}

impl Months {
    pub fn new(months: impl IntoIterator<Item = Date>, current: usize) -> Months {
        let all_months: Vec<_> = months.into_iter().map(month_label).collect();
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

    pub fn render(&mut self, area: Rect, frame: &mut Frame<'_>) {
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
        let inner = popup(area, self.list.height().min(12), title, frame);
        self.list.render(inner, frame);
    }

    pub fn handle_event(&mut self, e: &Event) -> Option<MonthSelected> {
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
        self.list.handle_event(e).map(|i| MonthSelected {
            index: self.options[i],
        })
    }

    pub fn controls() -> &'static [(&'static str, KeyCode)] {
        &[("confirm", KeyCode::Enter)]
    }
}
