use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use anyhow::{Context, Error, bail};
use fs_err::OpenOptions;
use times::convert::AccumulatedTime;
use times::load::date_from_path;
use times::parse::from_stem;
use times::{Date, Minutes};

pub struct Data {
    pub months: Vec<(Date, Rc<PathBuf>)>,
    pub dir: PathBuf,
}

impl Data {
    pub fn from_dir(path: &Path) -> anyhow::Result<Self> {
        let mut months = Vec::new();
        for file in path
            .read_dir()
            .with_context(|| format!("Failed to read dir {}", path.display()))?
        {
            let file = file?;
            if !file.file_type()?.is_file() {
                continue;
            }
            let path = file.path();
            if path.extension() != Some(OsStr::new("tsh")) {
                continue;
            }

            let date = date_from_path(&path).with_context(|| {
                format!(
                    "Failed to parse month from input file {}, expected format YYYY-MM.tsh",
                    path.display()
                )
            })?;

            months.push((date, path.into()));
        }
        months.sort_unstable_by_key(|(date, _)| *date);
        Ok(Self {
            months,
            dir: path.into(),
        })
    }

    pub fn year_summary(&self, year: i32) -> anyhow::Result<(AccumulatedTime, Minutes)> {
        self.months
            .iter()
            .filter(|(date, _)| date.year() == year)
            .try_fold(
                (AccumulatedTime::default(), Minutes::default()),
                |acc, (date, path)| {
                    let month = times::load(*date, path)?;
                    Ok::<_, Error>((acc.0 + month.times, acc.1 + month.expected_min_work))
                },
            )
    }

    pub fn create_month(&mut self, name: &str) -> anyhow::Result<(Date, Rc<PathBuf>)> {
        let Some(date) = from_stem(name) else {
            bail!("{name:?} is not a valid month, use the format YYYY-MM");
        };

        let mut path = self.dir.join(name);
        path.set_extension("tsh");
        OpenOptions::new().create(true).write(true).open(&path)?;
        let path = Rc::new(path);
        let value = (date, path.clone());
        if !self.months.contains(&value) {
            self.months.push(value);
            self.months.sort_unstable_by_key(|(date, _)| *date);
        }
        Ok((date, path))
    }
}
