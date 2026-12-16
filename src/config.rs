//! The config file: `$XDG_CONFIG_HOME/tijdje/config.yaml`, with the Moco
//! credentials.

use std::{
    ffi::OsStr,
    fmt, fs, io,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
};

use serde::Deserialize;

use crate::moco::MocoCredentials;

/// Returns where the config file is: under `xdg_config_home` (the value of
/// `XDG_CONFIG_HOME`), or under `~/.config` when it is unset or empty.
pub fn path(xdg_config_home: Option<&OsStr>, home: &Path) -> PathBuf {
    let base = match xdg_config_home.filter(|dir| !dir.is_empty()) {
        Some(dir) => PathBuf::from(dir),
        None => home.join(".config"),
    };
    base.join("tijdje").join("config.yaml")
}

/// Why the config file at `path` stops Tijdje from starting.
#[derive(Debug)]
pub enum ConfigError {
    /// Its group or others have a permission, which exposes the API key.
    AccessibleByOthers(PathBuf),
    /// It can't be read.
    Read { path: PathBuf, error: io::Error },
    /// It isn't valid YAML of the expected shape.
    Parse {
        path: PathBuf,
        error: serde_yaml_ng::Error,
    },
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AccessibleByOthers(path) => {
                let path = path.display();
                write!(f, "{path} is accessible by others; run: chmod 600 {path}")
            }
            Self::Read { path, error } => write!(f, "{}: {error}", path.display()),
            Self::Parse { path, error } => write!(f, "{}: {error}", path.display()),
        }
    }
}

impl std::error::Error for ConfigError {}

/// The config file's content.
#[derive(Deserialize)]
struct ConfigFile {
    moco: Option<MocoSection>,
}

/// The config file's `moco` section.
#[derive(Deserialize)]
struct MocoSection {
    account: Option<String>,
    api_key: Option<String>,
}

/// Returns the Moco credentials from the config file at `path`, if it
/// exists and has both `moco.account` and `moco.api_key`, not empty.
pub fn load_moco_credentials(path: &Path) -> Result<Option<MocoCredentials>, ConfigError> {
    let read_error = |error| ConfigError::Read {
        path: path.to_owned(),
        error,
    };
    let metadata = match fs::metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(read_error(error)),
    };
    if metadata.permissions().mode() & 0o077 != 0 {
        return Err(ConfigError::AccessibleByOthers(path.to_owned()));
    }
    let content = fs::read_to_string(path).map_err(read_error)?;
    let file: ConfigFile =
        serde_yaml_ng::from_str(&content).map_err(|error| ConfigError::Parse {
            path: path.to_owned(),
            error,
        })?;
    let not_empty = |value: Option<String>| value.filter(|value| !value.is_empty());
    Ok(file.moco.and_then(|moco| {
        Some(MocoCredentials {
            account: not_empty(moco.account)?,
            api_key: not_empty(moco.api_key)?,
        })
    }))
}
