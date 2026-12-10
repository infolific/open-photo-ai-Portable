// Modified by the Open Photo AI Portable fork (2026-12-10): added the root-taking `*_in` variant below. See
// vendor/rust-sak/PORTABLE-CHANGES.md.

use std::path::{Path, PathBuf};

use super::user_dir::user_path;
use super::{FsError, Result};

/// Computes the path of an application's configuration directory **without creating anything**.
///
/// The result is `<platform config dir>/<name>/<sub_path>` — `~/.config/my-app/themes` on Linux,
/// `~/Library/Application Support/my-app/themes` on macOS, `%LOCALAPPDATA%\my-app\themes` on Windows. Pass `""` as
/// `sub_path` for the application's directory itself. On Windows it is the local application data folder, which does
/// not roam with the user's profile, so large files kept there stay on the machine.
///
/// Both `name` and `sub_path` are validated the same way archive entries are, so a `sub_path` of
/// `../../.ssh/authorized_keys` is refused rather than quietly resolved — the trap in composing this path from
/// untrusted input.
///
/// ```
/// use rust_sak::fs::user_config_dir;
///
/// let dir = user_config_dir("my-app", "themes")?;
/// assert!(dir.ends_with("my-app/themes"));
///
/// assert!(user_config_dir("my-app", "../../escape").is_err());
/// # Ok::<(), rust_sak::fs::FsError>(())
/// ```
///
/// # Errors
///
/// Returns [`FsError::EmptyName`] if `name` is empty, [`FsError::NoConfigDir`] if the platform has no configuration
/// directory, and [`FsError::IllegalPath`] if `name` or `sub_path` could escape it.
pub fn user_config_dir(name: &str, sub_path: impl AsRef<Path>) -> Result<PathBuf> {
    user_path(&config_root()?, name, sub_path.as_ref())
}

/// Computes the path of an application's directory under an explicit `root`, **without creating anything**.
///
/// The same as [`user_config_dir`] with the caller choosing the root instead of the platform: the result is
/// `<root>/<name>/<sub_path>`, and `name` and `sub_path` are validated exactly the same way, so neither can escape
/// `root`. Follows the pattern of [`mk_temp_dir_in`](super::mk_temp_dir_in). Useful for a portable application that
/// keeps its data next to its executable.
///
/// ```
/// use rust_sak::fs::user_config_dir_in;
///
/// let dir = user_config_dir_in("/portable/data", "my-app", "themes")?;
/// assert!(dir.ends_with("my-app/themes"));
/// assert!(dir.starts_with("/portable/data"));
///
/// assert!(user_config_dir_in("/portable/data", "my-app", "../../escape").is_err());
/// # Ok::<(), rust_sak::fs::FsError>(())
/// ```
///
/// # Errors
///
/// Returns [`FsError::EmptyName`] if `name` is empty, and [`FsError::IllegalPath`] if `name` or `sub_path` could
/// escape `root`.
pub fn user_config_dir_in(root: impl AsRef<Path>, name: &str, sub_path: impl AsRef<Path>) -> Result<PathBuf> {
    user_path(root.as_ref(), name, sub_path.as_ref())
}

/// Returns the platform's configuration directory: `%LOCALAPPDATA%` on Windows, which does not roam, and
/// [`dirs::config_dir`] elsewhere.
///
/// # Errors
///
/// Returns [`FsError::NoConfigDir`] if the platform has none, or the environment does not say where it is.
pub(super) fn config_root() -> Result<PathBuf> {
    #[cfg(target_os = "windows")]
    let root = dirs::data_local_dir();
    #[cfg(not(target_os = "windows"))]
    let root = dirs::config_dir();

    root.ok_or(FsError::NoConfigDir)
}
