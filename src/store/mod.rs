//! Loads and saves the timesheet YAML file.

mod file_system;
mod format;

use std::{
    fmt,
    hash::{DefaultHasher, Hash, Hasher},
    io,
    path::{Path, PathBuf},
};

use serde::Deserialize;

use crate::domain::Timesheet;

pub use file_system::{FileSystem, RealFileSystem};

use file_system::read_if_exists;
use format::{FileModel, to_yaml};

/// What the file looked like when it was last loaded or saved, to detect
/// changes made outside the application.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fingerprint(Option<u64>);

impl Fingerprint {
    /// Returns the fingerprint of a file's contents, or of a missing file (`None`).
    fn of(text: Option<&str>) -> Self {
        Self(text.map(|text| {
            let mut hasher = DefaultHasher::new();
            text.hash(&mut hasher);
            hasher.finish()
        }))
    }
}

/// Why a timesheet couldn't be loaded.
#[derive(Debug)]
pub enum LoadError {
    Io(io::Error),
    Parse(String),
    /// The file has a schema version this application can't read, as written
    /// in the file.
    UnsupportedSchemaVersion(String),
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LoadError::Io(e) => write!(f, "cannot read the timesheet file: {e}"),
            LoadError::Parse(e) => write!(f, "cannot parse the timesheet file: {e}"),
            LoadError::UnsupportedSchemaVersion(version) => write!(
                f,
                "the timesheet file has schema version {version}, \
                 but this version of tijdje only reads schema version {SCHEMA_VERSION}"
            ),
        }
    }
}

/// Why a timesheet couldn't be saved.
#[derive(Debug)]
pub enum SaveError {
    /// The file changed on disk since it was loaded or last saved.
    ChangedOnDisk,
    Io(io::Error),
}

impl fmt::Display for SaveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SaveError::ChangedOnDisk => write!(f, "the file changed on disk"),
            SaveError::Io(e) => write!(f, "cannot save the timesheet file: {e}"),
        }
    }
}

/// Whether saving may replace a file that changed on disk.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Overwrite {
    IfUnchanged,
    Always,
}

/// Whether saving keeps the file it replaces as `<file>.bak`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Backup {
    Create,
    Skip,
}

/// The schema version this application reads and writes. It increases only
/// on breaking changes to the file format.
const SCHEMA_VERSION: u64 = 1;

/// The schema version of a file without one: files from before the version
/// was written. Stays 1 even when `SCHEMA_VERSION` increases.
const UNVERSIONED_SCHEMA_VERSION: u64 = 1;

/// Loads the timesheet at `path`. A missing or empty file is an empty
/// timesheet, and a file without a schema version has version 1.
pub fn load(fs: &dyn FileSystem, path: &Path) -> Result<(Timesheet, Fingerprint), LoadError> {
    let text = read_if_exists(fs, path).map_err(LoadError::Io)?;
    let fingerprint = Fingerprint::of(text.as_deref());
    let Some(text) = text.filter(|text| !text.trim().is_empty()) else {
        return Ok((Timesheet::default(), fingerprint));
    };
    check_schema_version(&text)?;
    let file: FileModel =
        serde_yaml_ng::from_str(&text).map_err(|e| LoadError::Parse(e.to_string()))?;
    Ok((
        file.into_timesheet().map_err(LoadError::Parse)?,
        fingerprint,
    ))
}

/// Checks the schema version before anything else is parsed, so a newer file
/// with new keys still gets the clear version message.
fn check_schema_version(text: &str) -> Result<(), LoadError> {
    #[derive(Deserialize)]
    struct VersionOnly {
        #[serde(default)]
        schema_version: Option<serde_yaml_ng::Value>,
    }
    let version_only: VersionOnly =
        serde_yaml_ng::from_str(text).map_err(|e| LoadError::Parse(e.to_string()))?;
    let version = match version_only.schema_version {
        None | Some(serde_yaml_ng::Value::Null) => UNVERSIONED_SCHEMA_VERSION,
        Some(serde_yaml_ng::Value::Number(n)) if n.as_u64().is_some() => {
            n.as_u64().expect("checked")
        }
        Some(other) => {
            let written = serde_yaml_ng::to_string(&other).unwrap_or_default();
            return Err(LoadError::UnsupportedSchemaVersion(
                written.trim().to_owned(),
            ));
        }
    };
    if version == SCHEMA_VERSION {
        Ok(())
    } else {
        Err(LoadError::UnsupportedSchemaVersion(version.to_string()))
    }
}

/// Saves the timesheet to `path`. If `path` is a symlink, the file it points
/// to is replaced and the symlink stays; the temporary file and the backup
/// go next to that file.
///
/// The YAML is written to a temporary file, flushed to disk and renamed over
/// the old file, so a crash never leaves a half-written file. With
/// `Overwrite::IfUnchanged`, saving is refused when the file changed on disk
/// since `expected` was taken.
pub fn save(
    fs: &dyn FileSystem,
    path: &Path,
    timesheet: &Timesheet,
    expected: &Fingerprint,
    overwrite: Overwrite,
    backup: Backup,
) -> Result<Fingerprint, SaveError> {
    let target = fs.resolve(path);
    let current = read_if_exists(fs, &target).map_err(SaveError::Io)?;
    if overwrite == Overwrite::IfUnchanged && Fingerprint::of(current.as_deref()) != *expected {
        return Err(SaveError::ChangedOnDisk);
    }
    let text = to_yaml(timesheet);
    let temporary = with_suffix(&target, ".tmp");
    let replace = || {
        fs.write(&temporary, &text)?;
        if backup == Backup::Create && current.is_some() {
            fs.copy(&target, &with_suffix(&target, ".bak"))?;
        }
        fs.rename(&temporary, &target)
    };
    if let Err(e) = replace() {
        let _ = fs.remove(&temporary);
        return Err(SaveError::Io(e));
    }
    Ok(Fingerprint::of(Some(&text)))
}

fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    PathBuf::from(name)
}
