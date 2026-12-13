//! File access, behind a port so tests can use an in-memory file system.

use std::{
    fs::{self, File},
    io::{self, Write},
    path::{Path, PathBuf},
};

/// File access, injected so tests can use an in-memory file system.
pub trait FileSystem {
    fn read_to_string(&self, path: &Path) -> io::Result<String>;
    /// Writes `contents` to `path` and flushes it to disk.
    fn write(&self, path: &Path, contents: &str) -> io::Result<()>;
    /// Copies `from` to `to` and flushes the copy to disk.
    fn copy(&self, from: &Path, to: &Path) -> io::Result<()>;
    /// Replaces `to` with `from` in one step, keeping `to`'s permissions.
    fn rename(&self, from: &Path, to: &Path) -> io::Result<()>;
    fn remove(&self, path: &Path) -> io::Result<()>;
    /// Returns the file `path` refers to, following symlinks; `path` itself if it
    /// isn't a symlink or doesn't exist.
    fn resolve(&self, path: &Path) -> PathBuf;
}

/// The file system of the computer the application runs on.
pub struct RealFileSystem;

impl FileSystem for RealFileSystem {
    fn read_to_string(&self, path: &Path) -> io::Result<String> {
        fs::read_to_string(path)
    }

    fn write(&self, path: &Path, contents: &str) -> io::Result<()> {
        let mut file = File::create(path)?;
        file.write_all(contents.as_bytes())?;
        file.sync_all()
    }

    fn copy(&self, from: &Path, to: &Path) -> io::Result<()> {
        fs::copy(from, to)?;
        File::open(to)?.sync_all()
    }

    fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        if let Ok(metadata) = fs::metadata(to) {
            fs::set_permissions(from, metadata.permissions())?;
        }
        fs::rename(from, to)?;
        // Flush the folder too, so the rename itself survives a power loss.
        let folder = match to.parent() {
            Some(parent) if !parent.as_os_str().is_empty() => parent,
            _ => Path::new("."),
        };
        File::open(folder)?.sync_all()
    }

    fn remove(&self, path: &Path) -> io::Result<()> {
        fs::remove_file(path)
    }

    fn resolve(&self, path: &Path) -> PathBuf {
        fs::canonicalize(path).unwrap_or_else(|_| path.to_owned())
    }
}

/// Returns the file's contents, or `None` if it doesn't exist.
pub(super) fn read_if_exists(fs: &dyn FileSystem, path: &Path) -> io::Result<Option<String>> {
    match fs.read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}
