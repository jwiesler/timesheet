use ratatui::Frame;
use ratatui::crossterm::event::KeyCode;
use ratatui::layout::{Alignment, Constraint, Rect};
use ratatui::prelude::Span;
use ratatui::text::Text;
use ratatui::widgets::{Cell, Row, Table, Widget};
use times::convert::AccumulatedTime;
use times::{Date, Minutes};

use crate::term::components::{popup, time_delta};

pub struct Summary {
    date: Date,
    time: AccumulatedTime,
    expected_min_work: Minutes,
}

impl Summary {
    pub fn new(date: Date, time: AccumulatedTime, expected_min_work: Minutes) -> Summary {
        Self {
            date,
            time,
            expected_min_work,
        }
    }

    pub fn controls() -> &'static [(&'static str, KeyCode)] {
        &[]
    }

    fn minutes_to_span(minutes: Minutes) -> Span<'static> {
        Span::from(format!("{}", minutes.into_duration()))
    }

    pub fn render(&mut self, area: Rect, frame: &mut Frame<'_>) {
        let stats = [
            ("Work time", Self::minutes_to_span(self.time.work_time())),
            (
                "Travel time",
                Self::minutes_to_span(self.time.travel_time()),
            ),
            (
                "Billable time",
                Self::minutes_to_span(self.time.billable_time()),
            ),
            (
                "Expected time",
                Self::minutes_to_span(self.expected_min_work),
            ),
            (
                "Difference",
                time_delta(self.time.billable_time(), self.expected_min_work),
            ),
        ];
        let title = format!("Summary of year {}", self.date.year());
        let area = popup(area, stats.len().try_into().unwrap(), title, frame);
        let table = Table::new(
            stats.into_iter().map(|(name, time)| {
                Row::new([
                    Cell::from(Text::from(name).alignment(Alignment::Right)),
                    Cell::from("│"),
                    Cell::from(time),
                ])
            }),
            [
                Constraint::Fill(1),
                Constraint::Length(1),
                Constraint::Fill(1),
            ],
        );
        table.render(area, frame.buffer_mut());
    }
}
