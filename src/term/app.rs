use std::fmt::Display;
use std::path::PathBuf;
use std::rc::Rc;

use anyhow::Context;
use chrono::NaiveDate;
use derive_more::From;
use fs_err::OpenOptions;
use ratatui::Frame;
use ratatui::crossterm::event;
use ratatui::crossterm::event::{Event, KeyCode, KeyModifiers};
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::prelude::{Color, Line, Span, Style, Widget};
use ratatui::widgets::{Block, Padding};
use times::convert::AccumulatedTime;
use times::generate::Template;
use times::parse::from_stem;
use times::{Date, Minutes};

use crate::append_to_file;
use crate::term::components::add::Add;
use crate::term::components::alert::Alert;
use crate::term::components::command::Command;
use crate::term::components::load_error::LoadError;
use crate::term::components::month::Month;
use crate::term::components::months::Months;
use crate::term::components::new::New;
use crate::term::components::summary::Summary;
use crate::term::components::{add, command, months, new};
use crate::term::data::Data;
use crate::term::editor::run_editor;
use crate::term::model::Model;
use crate::term::style::{BORDERS, border};

enum Focus {
    Input,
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

/// The main view: either a successfully loaded month or the error that occurred loading it.
pub enum View {
    Month(Month),
    Error(LoadError),
}

impl View {
    pub fn load(date: Date, path: Rc<PathBuf>) -> Self {
        match Model::load(date, &path) {
            Ok(model) => View::Month(Month::new(model)),
            Err(err) => View::Error(LoadError::new(date, path, &err)),
        }
    }

    /// Reloads the current file, keeping the UI state of the month if possible.
    fn reload(&mut self) {
        let (date, path) = (self.date(), self.path().clone());
        match Model::load(date, &path) {
            Ok(model) => {
                if let View::Month(month) = self {
                    month.reload(model);
                } else {
                    *self = View::Month(Month::new(model));
                }
            }
            Err(err) => *self = View::Error(LoadError::new(date, path, &err)),
        }
    }

    fn date(&self) -> Date {
        match self {
            View::Month(month) => month.date(),
            View::Error(error) => error.date(),
        }
    }

    fn path(&self) -> &Rc<PathBuf> {
        match self {
            View::Month(month) => month.path(),
            View::Error(error) => error.path(),
        }
    }

    fn line(&self) -> u32 {
        match self {
            View::Month(month) => month.line(),
            View::Error(error) => error.line(),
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
    fn draw(&mut self, area: Rect, frame: &mut Frame<'_>) {
        match self {
            Dialog::Alert(alert) => {
                alert.draw(area, frame.buffer_mut());
            }
            Dialog::Add(dialog) => {
                dialog.render(area, frame);
            }
            Dialog::Summary(summary) => {
                summary.render(area, frame);
            }
            Dialog::Months(months) => {
                months.render(area, frame.buffer_mut());
            }
            Dialog::New(new) => {
                new.render(area, frame);
            }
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
    command: Command,
    data: Data,
    view: View,
    today: Date,
}

impl App {
    pub fn new(data: Data, today: Date, view: View) -> Self {
        let mut command = Command::new();
        command.set_completions(&[
            "month",
            "month prev",
            "month next",
            "month last",
            "month first",
            "expand",
            "collapse",
            "add normal",
            "add full",
            "add holiday",
            "add empty",
            "add ill",
            "add timeoff",
            "reload",
        ]);
        Self {
            view,
            data,
            focus: Focus::View,
            command,
            today,
        }
    }

    fn find_month(&self, month: u32, year: i32) -> Option<&(Date, Rc<PathBuf>)> {
        let needle = Date::new(NaiveDate::from_ymd_opt(year, month, 1)?);
        self.data
            .months
            .binary_search_by(|(date, _)| date.cmp(&needle))
            .ok()
            .and_then(|i| self.data.months.get(i))
    }

    fn current_month(&self) -> usize {
        self.data
            .months
            .iter()
            .enumerate()
            .find(|(_, (date, _))| date == &self.view.date())
            .unwrap()
            .0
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
                }
                Some(Control::Edit) => {
                    run_editor(terminal, self.view.path(), self.view.line())?;
                    self.view.reload();
                }
                Some(Control::Reload) => {
                    self.view.reload();
                }
                Some(Control::Alert(message)) => {
                    self.focus = Focus::Dialog(Alert::from(message).into());
                }
                Some(Control::Summary { month }) => {
                    let summary = self
                        .data
                        .months
                        .iter()
                        .filter(|(date, _)| date.year() == month.year())
                        .try_fold(
                            (AccumulatedTime::default(), Minutes::default()),
                            |acc, (date, path)| {
                                let month = Model::load(*date, path)?;
                                Ok::<_, anyhow::Error>((
                                    acc.0 + month.month().times.clone(),
                                    acc.1 + month.month().expected_min_work,
                                ))
                            },
                        );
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
        let area = if let Focus::Input = self.focus {
            let [input_area, rest] =
                Layout::vertical([Constraint::Length(3), Constraint::Min(1)]).areas(frame.area());
            self.command.draw(input_area, frame);
            rest
        } else {
            frame.area()
        };
        let [view_area, controls_area] =
            Layout::vertical([Constraint::Fill(1), Constraint::Length(1)]).areas(area);

        let border = border(matches!(self.focus, Focus::View));
        let block = Block::bordered()
            .border_style(border)
            .border_set(BORDERS)
            .padding(Padding::horizontal(1));

        let inner = block.inner(view_area);
        let title = match &mut self.view {
            View::Month(month) => month.render(inner, frame.buffer_mut()),
            View::Error(error) => error.render(inner, frame.buffer_mut()),
        };
        block.title_top(title).render(view_area, frame.buffer_mut());

        let mut controls: Vec<(&'static str, KeyCode)> = Vec::new();
        match &mut self.focus {
            Focus::Input => &[("Confirm", KeyCode::Enter), ("Cancel", KeyCode::Esc)],
            Focus::View => {
                let c = match self.view {
                    View::Month(_) => Month::controls(),
                    View::Error(_) => LoadError::controls(),
                };
                controls.extend(c);
            }
            Focus::Dialog(dialog) => {
                dialog.draw(view_area, frame);
                controls.extend(dialog.controls());
                controls.push(("Dismiss", KeyCode::Esc));
            }
        }
        if matches!(self.focus, Focus::View) {
            controls.extend([
                ("Add", KeyCode::Char('a')),
                ("Month", KeyCode::Char('m')),
                ("Summary", KeyCode::Char('s')),
            ]);
        }
        let controls = Self::format_controls(controls.iter());
        controls.render(controls_area, frame.buffer_mut());
    }

    fn format_controls<'a>(
        controls: impl Iterator<Item = &'a (&'a str, KeyCode)>,
    ) -> Line<'static> {
        let mut res = Vec::with_capacity(2 * controls.size_hint().0);
        for (i, (name, key)) in controls.into_iter().enumerate() {
            if i > 0 {
                res.push(Span::from(" | "));
            }
            res.push(Span::from(format!("{name}: <{key}>")));
        }
        Line::from(res).style(Style::default().fg(Color::Blue))
    }

    #[allow(clippy::too_many_lines)]
    fn handle_event(&mut self, event: &Event) -> Option<Control> {
        if let Event::Key(event) = event
            && event.is_press()
            && event.code == KeyCode::Char('c')
            && event.modifiers == KeyModifiers::CONTROL
        {
            return Some(Control::Quit);
        }
        match &mut self.focus {
            Focus::Input => match self.command.handle_event(event)? {
                command::Control::Command(command) => {
                    self.focus = Focus::View;
                    let mut iter = command.split_whitespace();
                    if let Some(command) = iter.next() {
                        let args = iter.collect::<Vec<&str>>();
                        return self
                            .handle_command(command, &args)
                            .unwrap_or_else(|e| Some(Control::Alert(e.0)));
                    }
                }
                command::Control::Hide => {
                    self.focus = Focus::View;
                }
            },
            Focus::View => {
                if let Event::Key(event) = event
                    && event.is_press()
                {
                    match event.code {
                        KeyCode::Char(':') => {
                            self.focus = Focus::Input;
                            return None;
                        }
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
                                month: self.view.date(),
                            });
                        }
                        _ => {}
                    }
                }
                return match &mut self.view {
                    View::Month(month) => month.handle_event(event),
                    View::Error(error) => error.handle_event(event),
                };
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
                    Dialog::Alert(_) | Dialog::Summary(_) => (),
                    Dialog::Add(dialog) => {
                        return match dialog.handle_event(event)? {
                            add::Control::Add { template, args } => {
                                self.focus = Focus::View;
                                self.execute_template(
                                    template,
                                    &args.iter().map(String::as_str).collect::<Vec<_>>(),
                                )
                                .map_or_else(|e| Some(Control::Alert(e.0)), |()| None)
                            }
                        };
                    }
                    Dialog::Months(months) => {
                        return match months.handle_event(event)? {
                            months::Control::Month(month) => {
                                let month = self.data.months.len() - 1 - month;
                                self.focus = Focus::View;
                                self.data
                                    .months
                                    .get(month)
                                    .map(|(date, path)| Control::Month(*date, path.clone()))
                            }
                        };
                    }
                    Dialog::New(new) => {
                        return match new.handle_event(event)? {
                            new::Control::New { name } => {
                                let Some(date) = from_stem(&name) else {
                                    return Some(Control::Alert(format!(
                                        "{name:?} is not a valid month, use the format YYYY-MM"
                                    )));
                                };

                                let mut path = self.data.dir.join(name);
                                path.set_extension("tsh");
                                OpenOptions::new()
                                    .create(true)
                                    .write(true)
                                    .open(&path)
                                    .unwrap();
                                self.focus = Focus::View;
                                let path = Rc::new(path);
                                let value = (date, path.clone());
                                if !self.data.months.contains(&value) {
                                    self.data.months.push(value);
                                    self.data.months.sort_unstable_by_key(|(date, _)| *date);
                                }
                                Some(Control::Month(date, path))
                            }
                        };
                    }
                }
            }
        }
        None
    }

    fn handle_command(&mut self, command: &str, args: &[&str]) -> Result<Option<Control>, Error> {
        match command {
            "q" => Ok(Some(Control::Quit)),
            "month" => {
                let date = match *args {
                    ["last"] => self.data.months.last(),
                    ["first"] => self.data.months.first(),
                    ["prev"] => {
                        let current = self.current_month();
                        self.data.months.get(current.saturating_sub(1))
                    }
                    ["next"] => {
                        let current = self.current_month();
                        self.data.months.get(current.saturating_add(1))
                    }
                    [month] => {
                        let month = month
                            .parse::<u32>()
                            .map_err(|err| format!("Failed to parse month {month:?}: {err}"))?;
                        let year = self.today.year();
                        self.find_month(month, year)
                    }
                    [month, year] => {
                        let month = month
                            .parse::<u32>()
                            .map_err(|err| format!("Failed to parse month {month:?}: {err}"))?;
                        let year = year
                            .parse::<i32>()
                            .map_err(|err| format!("Failed to parse year {year:?}: {err}"))?;
                        self.find_month(month, year)
                    }
                    _ => return Err(format!("Unknown args to `month`: {args:?}").into()),
                };
                Ok(date.map(|(date, path)| Control::Month(*date, path.clone())))
            }
            "add" => {
                let [template_name, args @ ..] = args else {
                    return Err("Missing template name argument to `add`".to_owned().into());
                };
                let template = match *template_name {
                    "empty" => Template::Empty,
                    "holiday" => Template::Holiday,
                    "normal" => Template::Normal,
                    "ill" => Template::Ill,
                    "full" => Template::Full,
                    "timeoff" => Template::TimeOff,
                    _ => {
                        return Err(
                            format!("Unknown template arg to `add`: {template_name}").into()
                        );
                    }
                };
                self.execute_template(template, args)?;
                Ok(None)
            }
            "reload" | "r" => Ok(Some(Control::Reload)),
            _ => match &mut self.view {
                View::Month(month) => month.command(command, args).map(|()| None).ok(),
                View::Error(_) => None,
            }
            .ok_or_else(|| format!("Unknown command: {command}").into()),
        }
    }

    fn execute_template(&mut self, template: Template, args: &[&str]) -> Result<(), Error> {
        let View::Month(month) = &self.view else {
            return Err("Fix the errors in the timesheet before adding entries"
                .to_owned()
                .into());
        };
        let date = month
            .days()
            .last()
            .map_or(month.date(), |d| d.date.value)
            .following_weekday_in_month();
        if let Some(date) = date {
            let rendered = template
                .execute(date, args)
                .map_err(|e| format!("Failed to run template {template:?}: {e}"))?;
            append_to_file(month.path(), &rendered).map_err(anyhow::Error::from)?;
            self.view.reload();
            if let View::Month(month) = &mut self.view {
                month.select_last();
            }
            Ok(())
        } else {
            Err(Error("No more working days in this month".into()))
        }
    }
}

pub fn output_time_delta(lhs: Minutes, rhs: Minutes) -> Span<'static> {
    if lhs < rhs {
        let delta = rhs - lhs;
        let duration = delta.into_duration();
        Span::from(format!("-{duration}")).style(Style::default().fg(Color::Red))
    } else {
        let delta = lhs - rhs;
        let duration = delta.into_duration();
        Span::from(format!("+{duration}")).style(Style::default().fg(Color::Green))
    }
}

struct Error(String);

impl From<String> for Error {
    fn from(s: String) -> Self {
        Error(s)
    }
}

impl From<anyhow::Error> for Error {
    fn from(s: anyhow::Error) -> Self {
        Error(format!("{s:?}"))
    }
}

impl Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}
