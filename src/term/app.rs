use std::path::PathBuf;
use std::rc::Rc;

use anyhow::{Context, bail};
use derive_more::From;
use ratatui::Frame;
use ratatui::crossterm::event;
use ratatui::crossterm::event::{Event, KeyCode, KeyModifiers};
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::prelude::{Line, Span, Widget};
use ratatui::widgets::{Block, Padding};
use times::Date;
use times::generate::Template;

use crate::append_to_file;
use crate::term::components::add::Add;
use crate::term::components::alert::Alert;
use crate::term::components::load_error::LoadError;
use crate::term::components::month::Month;
use crate::term::components::months::Months;
use crate::term::components::new::New;
use crate::term::components::summary::Summary;
use crate::term::components::{add, month_title, months, new};
use crate::term::data::Data;
use crate::term::editor::run_editor;
use crate::term::style::{BORDERS, KEY, border};

enum Focus {
    View,
    Dialog(Dialog),
}

#[must_use]
pub(crate) enum Control {
    Quit,
    Month(Date, Rc<PathBuf>),
    Summary { month: Date },
    Edit,
    Reload,
    Alert(String),
}

/// The main view: a month and either its successfully loaded timesheet or the error that occurred
/// loading it.
pub struct View {
    date: Date,
    path: Rc<PathBuf>,
    content: Result<Month, LoadError>,
}

impl View {
    pub fn load(date: Date, path: Rc<PathBuf>) -> Self {
        let content = times::load(date, &path)
            .map(Month::new)
            .map_err(LoadError::new);
        Self {
            date,
            path,
            content,
        }
    }

    /// Reloads the current file, keeping the UI state of the month if possible.
    fn reload(&mut self) {
        match (times::load(self.date, &self.path), &mut self.content) {
            (Ok(data), Ok(month)) => month.reload(data),
            (Ok(data), content) => *content = Ok(Month::new(data)),
            (Err(err), content) => *content = Err(LoadError::new(err)),
        }
    }

    fn line(&self) -> u32 {
        match &self.content {
            Ok(month) => month.line(),
            Err(error) => error.line(),
        }
    }

    fn title(&self) -> Line<'static> {
        let mut title = match &self.content {
            Ok(month) => month.title(),
            Err(error) => error.title(),
        };
        title.spans.insert(0, month_title(self.date));
        title
    }

    fn render(&mut self, area: Rect, frame: &mut Frame<'_>) {
        match &mut self.content {
            Ok(month) => month.render(area, frame),
            Err(error) => error.render(area, frame),
        }
    }

    fn handle_event(&mut self, event: &Event) -> Option<Control> {
        match &mut self.content {
            Ok(month) => month.handle_event(event),
            Err(error) => error.handle_event(event),
        }
    }

    fn controls(&self) -> &'static [(&'static str, KeyCode)] {
        match self.content {
            Ok(_) => Month::controls(),
            Err(_) => LoadError::controls(),
        }
    }
}

#[derive(From)]
enum Dialog {
    Alert(Alert),
    Add(Add),
    New(New),
    Months(Months),
    Summary(Summary),
}

impl Dialog {
    fn render(&mut self, area: Rect, frame: &mut Frame<'_>) {
        match self {
            Dialog::Alert(alert) => alert.render(area, frame),
            Dialog::Add(add) => add.render(area, frame),
            Dialog::New(new) => new.render(area, frame),
            Dialog::Months(months) => months.render(area, frame),
            Dialog::Summary(summary) => summary.render(area, frame),
        }
    }

    fn controls(&self) -> &'static [(&'static str, KeyCode)] {
        match self {
            Dialog::Alert(_) => Alert::controls(),
            Dialog::Add(_) => Add::controls(),
            Dialog::New(_) => New::controls(),
            Dialog::Months(_) => Months::controls(),
            Dialog::Summary(_) => Summary::controls(),
        }
    }
}

pub struct App {
    focus: Focus,
    data: Data,
    view: View,
}

impl App {
    pub fn new(data: Data, view: View) -> Self {
        Self {
            view,
            data,
            focus: Focus::View,
        }
    }

    fn current_month(&self) -> usize {
        self.data
            .months
            .iter()
            .position(|(date, _)| *date == self.view.date)
            .unwrap()
    }

    pub fn run(&mut self, terminal: &mut ratatui::DefaultTerminal) -> anyhow::Result<()> {
        loop {
            terminal
                .draw(|frame| self.draw(frame))
                .with_context(|| "Failed to draw frame")?;
            match self
                .handle_event(&event::read().with_context(|| "Failed to read terminal event")?)
            {
                None => {}
                Some(Control::Quit) => break,
                Some(Control::Month(date, path)) => {
                    self.view = View::load(date, path);
                    self.focus = Focus::View;
                }
                Some(Control::Edit) => {
                    run_editor(terminal, &self.view.path, self.view.line())?;
                    self.view.reload();
                }
                Some(Control::Reload) => {
                    self.view.reload();
                }
                Some(Control::Alert(message)) => {
                    self.focus = Focus::Dialog(Alert::from(message).into());
                }
                Some(Control::Summary { month }) => {
                    let summary = self.data.year_summary(month.year());
                    self.focus = match summary {
                        Ok((time, expected_min_work)) => {
                            Focus::Dialog(Summary::new(month, time, expected_min_work).into())
                        }
                        Err(err) => Focus::Dialog(Alert::from(format!("{err:#}")).into()),
                    };
                }
            }
        }
        Ok(())
    }

    fn draw(&mut self, frame: &mut Frame<'_>) {
        let area = frame.area();
        let [view_area, controls_area] =
            Layout::vertical([Constraint::Fill(1), Constraint::Length(1)]).areas(area);

        let border = border(matches!(self.focus, Focus::View));
        let block = Block::bordered()
            .border_style(border)
            .border_set(BORDERS)
            .padding(Padding::horizontal(1));

        self.view.render(block.inner(view_area), frame);
        block
            .title_top(self.view.title())
            .render(view_area, frame.buffer_mut());

        let mut controls: Vec<(&'static str, KeyCode)> = Vec::new();
        match &mut self.focus {
            Focus::View => {
                controls.extend(self.view.controls());
                controls.extend([
                    ("add", KeyCode::Char('a')),
                    ("new month", KeyCode::Char('n')),
                    ("months", KeyCode::Char('m')),
                    ("summary", KeyCode::Char('s')),
                ]);
            }
            Focus::Dialog(dialog) => {
                dialog.render(view_area, frame);
                controls.extend(dialog.controls());
                controls.push(("dismiss", KeyCode::Esc));
            }
        }
        let controls = Self::format_controls(controls.iter());
        controls.render(controls_area, frame.buffer_mut());
    }

    fn format_controls<'a>(
        controls: impl Iterator<Item = &'a (&'static str, KeyCode)>,
    ) -> Line<'static> {
        let mut res = Vec::with_capacity(2 * controls.size_hint().0);
        for (i, (name, key)) in controls.into_iter().enumerate() {
            if i > 0 {
                res.push(Span::from("  "));
            }
            res.push(Span::from(format!("{key}")).style(KEY));
            res.push(Span::from(":"));
            res.push(Span::from(*name));
        }
        Line::from(res)
    }

    fn handle_event(&mut self, event: &Event) -> Option<Control> {
        if let Event::Key(event) = event
            && event.is_press()
            && event.code == KeyCode::Char('c')
            && event.modifiers == KeyModifiers::CONTROL
        {
            return Some(Control::Quit);
        }
        match &mut self.focus {
            Focus::View => {
                if let Event::Key(event) = event
                    && event.is_press()
                {
                    match event.code {
                        KeyCode::Char('m') => {
                            let current = self.current_month();
                            self.focus = Focus::Dialog(
                                Months::new(
                                    self.data.months.iter().rev().map(|(a, _)| *a),
                                    self.data.months.len() - 1 - current,
                                )
                                .into(),
                            );
                            return None;
                        }
                        KeyCode::Char('n') => {
                            self.focus = Focus::Dialog(New::default().into());
                            return None;
                        }
                        KeyCode::Char('a') => {
                            self.focus = Focus::Dialog(Add::new().into());
                            return None;
                        }
                        KeyCode::Char('s') => {
                            return Some(Control::Summary {
                                month: self.view.date,
                            });
                        }
                        _ => (),
                    }
                }
                self.view.handle_event(event)
            }
            Focus::Dialog(dialog) => {
                if let Event::Key(event) = event
                    && event.is_press()
                    && event.code == KeyCode::Esc
                {
                    self.focus = Focus::View;
                    return None;
                }
                match dialog {
                    Dialog::Alert(_) | Dialog::Summary(_) => None,
                    Dialog::Add(dialog) => {
                        let add::TemplateInst { template, args } = dialog.handle_event(event)?;
                        self.focus = Focus::View;
                        self.execute_template(
                            template,
                            &args.iter().map(String::as_str).collect::<Vec<_>>(),
                        )
                        .err()
                        .map(|e| Control::Alert(format!("{e:#}")))
                    }
                    Dialog::Months(months) => {
                        let months::MonthSelected { index } = months.handle_event(event)?;
                        let month = self.data.months.len() - 1 - index;
                        self.focus = Focus::View;
                        self.data
                            .months
                            .get(month)
                            .map(|(date, path)| Control::Month(*date, path.clone()))
                    }
                    Dialog::New(new) => {
                        let new::NewMonth { name } = new.handle_event(event)?;
                        match self.data.create_month(&name) {
                            Ok((date, path)) => Some(Control::Month(date, path)),
                            Err(e) => Some(Control::Alert(format!("{e:#}"))),
                        }
                    }
                }
            }
        }
    }

    fn execute_template(&mut self, template: Template, args: &[&str]) -> anyhow::Result<()> {
        let Ok(month) = &self.view.content else {
            bail!("Fix the errors in the timesheet before adding entries");
        };
        let date = month
            .days()
            .last()
            .map_or(self.view.date, |d| d.date.value)
            .following_weekday_in_month()
            .context("No more working days in this month")?;
        let rendered = template
            .execute(date, args)
            .with_context(|| format!("Failed to run template {template:?}"))?;
        append_to_file(&self.view.path, &rendered)
            .with_context(|| format!("Failed to append to {}", self.view.path.display()))?;
        self.view.reload();
        if let Ok(month) = &mut self.view.content {
            month.select_last();
        }
        Ok(())
    }
}
