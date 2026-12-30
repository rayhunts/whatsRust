use std::fs::{self, OpenOptions};
use std::path::{Path, PathBuf};

use crate::error::StorageError;

const APP_FOLDER: &str = "whatsRust";

/// The per-user folder for this app's data, following each system's convention.
pub fn default_data_dir() -> Result<PathBuf, StorageError> {
    let home = std::env::home_dir().ok_or(StorageError::NoHomeDir)?;
    let base = if cfg!(target_os = "macos") {
        home.join("Library/Application Support")
    } else {
        std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
            .unwrap_or_else(|| home.join(".local/share"))
    };
    Ok(base.join(APP_FOLDER))
}

/// Creates the folder and an empty database file that only the owner can open.
///
/// SQLite gives its extra `-wal` and `-shm` files the same permissions as the
/// main file, so setting them before SQLite opens it covers all three.
pub fn prepare_private_file(path: &Path) -> Result<(), StorageError> {
    let fail = |source| StorageError::DataDir {
        path: path.to_path_buf(),
        source,
    };
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(fail)?;
        restrict_to_owner(dir, 0o700).map_err(fail)?;
    }
    OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(fail)?;
    restrict_to_owner(path, 0o600).map_err(fail)
}

#[cfg(unix)]
fn restrict_to_owner(path: &Path, mode: u32) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(mode))
}

// Windows profile folders are already private to the user.
#[cfg(not(unix))]
fn restrict_to_owner(_path: &Path, _mode: u32) -> std::io::Result<()> {
    Ok(())
}
