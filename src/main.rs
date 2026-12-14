#![deny(rust_2018_idioms, nonstandard_style)]
#![warn(future_incompatible)]
#![warn(clippy::pedantic)]
#![allow(clippy::missing_errors_doc)]
#![allow(clippy::missing_panics_doc)]

use std::borrow::Cow;
use std::fs::OpenOptions;
use std::io::{BufWriter, Write, stdout};
use std::path::{Path, PathBuf};

use anyhow::Context;
use chrono::Datelike;
use clap::{Parser, Subcommand, ValueEnum};
use times::generate::Template;
use times::load::date_from_path;

use crate::term::run_term;

mod term;

#[derive(Parser)]
struct Args {
    /// Input path timesheet
    #[clap(short, long)]
    file: Option<PathBuf>,
}

#[derive(ValueEnum, Copy, Clone)]
pub enum TemplateName {
    Empty,
    Holiday,
    TimeOff,
    Normal,
    Ill,
    Full,
}

impl From<TemplateName> for Template {
    fn from(value: TemplateName) -> Self {
        match value {
            TemplateName::Empty => Template::Empty,
            TemplateName::Holiday => Template::Holiday,
            TemplateName::TimeOff => Template::TimeOff,
            TemplateName::Normal => Template::Normal,
            TemplateName::Ill => Template::Ill,
            TemplateName::Full => Template::Full,
        }
    }
}

#[derive(Subcommand)]
enum Command {
    Check {
        #[clap(flatten)]
        args: Args,
    },
    Report {
        #[clap(flatten)]
        args: Args,
    },
    Output {
        #[clap(flatten)]
        args: Args,
    },
    Add {
        template: TemplateName,
        #[clap(flatten)]
        args: Args,
        template_args: Vec<String>,
    },
    Terminal {
        #[clap(flatten)]
        args: Args,
    },
}

#[derive(Parser)]
struct Cli {
    #[clap(subcommand)]
    commands: Option<Command>,
}

fn run(cli: &Command, path: &Path) -> anyhow::Result<()> {
    let date = date_from_path(path).with_context(|| {
        format!(
            "Failed to parse month from input file {}, expected format YYYY-MM.tsh",
            path.display()
        )
    })?;
    let month = times::load(date, path)?;

    match cli {
        Command::Check { .. } => {}
        Command::Report { .. } => {
            let output = times::report::Output(&month);
            write!(&mut stdout(), "{output}")?;
        }
        Command::Output { .. } => {
            let output = times::format::Output(&month.days);
            write!(&mut stdout(), "{output}")?;
        }
        Command::Add {
            template,
            template_args,
            ..
        } => {
            let template: Template = (*template).into();
            let date = month
                .days
                .last()
                .map_or(date, |d| d.date.value)
                .following_weekday_in_month()
                .context("No more working days in this month")?;
            let template_args = template_args.iter().map(String::as_str).collect::<Vec<_>>();
            let rendered = template
                .execute(date, &template_args)
                .with_context(|| format!("Failed to run template {template:?}"))?;
            println!("{}", indent(&rendered));
            append_to_file(path, &rendered)
                .with_context(|| format!("Failed to append to {}", path.display()))?;
        }
        Command::Terminal { .. } => unreachable!(),
    }
    Ok(())
}

fn main() -> anyhow::Result<()> {
    let command = Cli::parse().commands.unwrap_or(Command::Terminal {
        args: Args { file: None },
    });
    let path = match &command {
        Command::Check { args, .. }
        | Command::Report { args, .. }
        | Command::Output { args, .. }
        | Command::Terminal { args }
        | Command::Add { args, .. } => args.file.as_deref(),
    };
    let path = path.map_or_else(
        || {
            let mut cd = std::env::home_dir().unwrap();
            cd.push("timesheets");
            let now = chrono::offset::Local::now();
            let year = now.year();
            let month = now.month();
            cd.push(format!("{year}-{month:0>2}.tsh"));
            Cow::Owned(cd)
        },
        Cow::Borrowed,
    );
    let path = path.as_ref();
    if let Command::Terminal { .. } = command {
        run_term(path)
    } else {
        run(&command, path)
    }
}

fn append_to_file(path: &Path, text: &str) -> Result<(), std::io::Error> {
    let file = OpenOptions::new().append(true).open(path)?;
    BufWriter::new(file).write_all(text.as_bytes())
}

fn indent(s: &str) -> String {
    let mut res = String::new();
    for l in s.lines() {
        res.push_str("+ ");
        res.push_str(l);
        res.push('\n');
    }
    if s.ends_with('\n') {
        res.push_str("+ ");
    }
    res
}
