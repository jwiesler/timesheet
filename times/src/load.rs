//! Loading timesheet files.

use std::fs::File;
use std::io::{self, BufReader};
use std::path::{Path, PathBuf};

use thiserror::Error;

use crate::Date;
use crate::convert::{self, Month};
use crate::parse::{self, from_stem, parse};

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
    #[must_use]
    pub fn line(&self) -> Option<usize> {
        match self {
            Error::Open { .. } => None,
            Error::Parse { source, .. } => source.line(),
            Error::Convert { source, .. } => Some(source.line()),
        }
    }
}

/// Month of a timesheet file named `YYYY-MM.<extension>`.
#[must_use]
pub fn date_from_path(path: &Path) -> Option<Date> {
    from_stem(path.file_stem()?.to_str()?)
}

/// Loads and validates the timesheet of `month` from the file at `path`.
pub fn load(month: Date, path: &Path) -> Result<Month, Error> {
    let file = File::open(path).map_err(|source| Error::Open {
        path: path.to_owned(),
        source,
    })?;
    let days = parse(BufReader::new(file), month).map_err(|source| Error::Parse {
        path: path.to_owned(),
        source,
    })?;
    let days = days
        .into_iter()
        .map(convert::Day::try_from)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|source| Error::Convert {
            path: path.to_owned(),
            source,
        })?;
    Ok(Month::new(days))
}
