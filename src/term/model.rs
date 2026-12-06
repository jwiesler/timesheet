use std::fs::File;
use std::io::{self, BufReader};
use std::path::PathBuf;
use std::rc::Rc;

use thiserror::Error;
use times::Date;
use times::convert::{self, Month};
use times::parse::{self, parse};

/// Errors that can occur while loading the timesheet of a month.
#[derive(Debug, Error)]
pub enum Error {
    #[error("Failed to open {path:?}")]
    Open {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("Error trying to parse {path:?}")]
    Parse {
        path: PathBuf,
        #[source]
        source: parse::Error,
    },
    #[error("Timesheets under {path:?} are invalid")]
    Convert {
        path: PathBuf,
        #[source]
        source: convert::Error,
    },
}

impl Error {
    /// Line of the first error in the timesheet, if known.
    pub fn line(&self) -> Option<usize> {
        match self {
            Error::Open { .. }
            | Error::Parse {
                source: parse::Error::Io(_),
                ..
            } => None,
            Error::Parse {
                source: parse::Error::Many(errors),
                ..
            } => errors.0.iter().map(|e| e.line).min(),
            Error::Parse {
                source: parse::Error::ExpectedDay(line),
                ..
            } => Some(*line),
            Error::Convert { source, .. } => Some(match source {
                convert::Error::NotTerminated(line)
                | convert::Error::TimeNotMultipleOfThree(line)
                | convert::Error::EndsBeforeItStarts(line)
                | convert::Error::OverlapWithPrevious(line)
                | convert::Error::AcrossTravelTime(line) => *line,
            }),
        }
    }
}

pub struct Model {
    path: Rc<PathBuf>,
    converted: Month,
    date: Date,
}

impl Model {
    pub fn load(date: Date, path: &Rc<PathBuf>) -> Result<Model, Error> {
        let file = File::open(path.as_path()).map_err(|source| Error::Open {
            path: path.to_path_buf(),
            source,
        })?;
        let days = parse(&mut BufReader::new(file), date).map_err(|source| Error::Parse {
            path: path.to_path_buf(),
            source,
        })?;
        Model::new(date, days, path.clone()).map_err(|source| Error::Convert {
            path: path.to_path_buf(),
            source,
        })
    }

    pub fn new(
        date: Date,
        days: Vec<times::Day>,
        path: Rc<PathBuf>,
    ) -> Result<Self, convert::Error> {
        let month = Self::convert(days)?;
        Ok(Self {
            converted: month,
            path,
            date,
        })
    }

    fn convert(days: Vec<times::Day>) -> Result<Month, convert::Error> {
        let converted = days
            .into_iter()
            .map(times::convert::Day::try_from)
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Month::new(converted))
    }

    pub fn path(&self) -> &Rc<PathBuf> {
        &self.path
    }

    pub fn date(&self) -> Date {
        self.date
    }

    pub fn month(&self) -> &Month {
        &self.converted
    }
}
