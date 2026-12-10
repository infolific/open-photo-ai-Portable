//! Portable mode: choosing the folder every file and setting of the application lives in.
//!
//! Added by the Open Photo AI Portable fork. Upstream keeps its data in the platform's per-user folders
//! (`%LOCALAPPDATA%\io.vinicius.opai` and the shared `%LOCALAPPDATA%\io.vinicius.ai` on Windows). A portable copy keeps
//! it beside the program instead:
//!
//! ```text
//! OpenPhotoAI\  OpenPhotoAI.exe  opai.exe  portable.txt
//!   data\app\   models, engines, cache, logs, gui-settings.json, instance.lock
//!   data\deps\  onnx, cuda, cudnn, tensorrt
//!   data\temp\  the process's temporary files
//! ```
//!
//! The choice, made once per process by [`location`] and in this order:
//!
//! 1. `OPAI_HOME` set to a non-empty path: that folder is the data folder. A relative path is taken relative to the
//!    program's folder.
//! 2. `portable.txt` next to the program, or a `data` folder next to it: `<program folder>\data`.
//! 3. Otherwise the platform's per-user folders, exactly as upstream.
//!
//! It touches neither the network nor any thread, so it is safe inside
//! [`prepare_library_path`](crate::prepare_library_path), the first statement of `main`.
//!
//! A portable data folder that cannot be written to (a copy unpacked under `Program Files`, a read-only share) is an
//! error, [`InitError::PortableNotWritable`]: the application never quietly falls back to the per-user folders.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use rust_sak::fs;

use crate::error::InitError;

/// The file whose presence next to the program turns portable mode on. Its contents are ignored.
pub const MARKER_FILE: &str = "portable.txt";

/// The data folder's name next to the program. Its presence alone also turns portable mode on.
pub const DATA_DIR: &str = "data";

/// The variable that names the data folder explicitly, overriding everything else.
pub const HOME_ENV: &str = "OPAI_HOME";

/// Inside the data folder: the application's own files (upstream's `io.vinicius.opai`).
pub const APP_SUB: &str = "app";

/// Inside the data folder: the runtime and GPU libraries (upstream's shared `io.vinicius.ai`).
pub const DEPS_SUB: &str = "deps";

/// Inside the data folder: what the process would otherwise write to `%TEMP%`.
pub const TEMP_SUB: &str = "temp";

/// Why portable mode is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reason {
    /// [`HOME_ENV`] names the data folder.
    Env,
    /// [`MARKER_FILE`] is next to the program.
    Marker,
    /// A [`DATA_DIR`] folder is next to the program.
    DataFolder,
}

/// Where the application keeps its data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Location {
    /// The platform's per-user folders, as upstream.
    Standard,
    /// A portable data folder.
    Portable {
        /// The data folder: `app\`, `deps\` and `temp\` are inside it.
        root: PathBuf,
        /// What turned portable mode on.
        reason: Reason,
    },
}

impl Location {
    /// Whether this is a portable data folder.
    pub fn is_portable(&self) -> bool {
        matches!(self, Self::Portable { .. })
    }

    /// The portable data folder, if this is one.
    pub fn root(&self) -> Option<&Path> {
        match self {
            Self::Portable { root, .. } => Some(root),
            Self::Standard => None,
        }
    }
}

/// Decides the location from the program's folder and the value of [`HOME_ENV`], touching nothing.
///
/// The pure half of [`location`], so the rules can be tested without a real program folder or environment.
pub fn resolve(exe_dir: Option<&Path>, home: Option<&OsStr>) -> Location {
    if let Some(home) = home.filter(|home| !home.is_empty()) {
        let home = Path::new(home);
        let root = match exe_dir {
            Some(exe_dir) if home.is_relative() => exe_dir.join(home),
            _ => home.to_path_buf(),
        };
        return Location::Portable { root, reason: Reason::Env };
    }

    let Some(exe_dir) = exe_dir else {
        return Location::Standard;
    };

    let reason = if exe_dir.join(MARKER_FILE).is_file() {
        Reason::Marker
    } else if exe_dir.join(DATA_DIR).is_dir() {
        Reason::DataFolder
    } else {
        return Location::Standard;
    };

    Location::Portable { root: exe_dir.join(DATA_DIR), reason }
}

/// The location this process uses, decided on first use and the same for the rest of the process.
pub fn location() -> &'static Location {
    static LOCATION: OnceLock<Location> = OnceLock::new();
    LOCATION.get_or_init(|| {
        let exe_dir = std::env::current_exe().ok().and_then(|exe| exe.parent().map(Path::to_path_buf));
        resolve(exe_dir.as_deref(), std::env::var_os(HOME_ENV).as_deref())
    })
}

/// The folder name `name` maps to inside a portable data folder: [`APP_SUB`] for the application, [`DEPS_SUB`] for the
/// shared dependency root, and `name` itself for anything else (the test suite's own names).
fn portable_name(name: &str) -> &str {
    match name {
        crate::APP_NAME => APP_SUB,
        crate::deps::folders::ROOT => DEPS_SUB,
        other => other,
    }
}

/// `<root>/<name>/<sub>` without creating anything: the portable data folder's when `location` is portable, the
/// platform's per-user folder otherwise. `name` and `sub` cannot escape the root.
pub(crate) fn dir_in(location: &Location, name: &str, sub: &str) -> Result<PathBuf, fs::FsError> {
    match location {
        Location::Standard => fs::user_config_dir(name, sub),
        Location::Portable { root, .. } => fs::user_config_dir_in(root, portable_name(name), sub),
    }
}

/// [`dir_in`] for this process's [`location`].
pub(crate) fn dir(name: &str, sub: &str) -> Result<PathBuf, fs::FsError> {
    dir_in(location(), name, sub)
}

/// Resolves and creates `<root>/<name>`, refusing a portable data folder that cannot be written to.
pub(crate) fn mk_dir_in(location: &Location, name: &str) -> Result<PathBuf, InitError> {
    match location {
        Location::Standard => Ok(fs::mk_user_config_dir(name, "")?),
        Location::Portable { root, .. } => {
            ensure_writable(root)?;
            Ok(fs::mk_user_config_dir_in(root, portable_name(name), "")?)
        }
    }
}

/// [`mk_dir_in`] for this process's [`location`].
pub(crate) fn mk_dir(name: &str) -> Result<PathBuf, InitError> {
    mk_dir_in(location(), name)
}

/// Creates the portable data folder if it is missing and proves it can be written to by creating and removing a file.
///
/// # Errors
///
/// [`InitError::PortableNotWritable`] naming the folder, when either step fails.
pub fn ensure_writable(root: &Path) -> Result<(), InitError> {
    let refused = |source| InitError::PortableNotWritable { path: root.to_path_buf(), source };

    std::fs::create_dir_all(root).map_err(refused)?;

    let probe = root.join(format!(".write-test-{}", std::process::id()));
    std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(&probe)
        .map_err(refused)?;
    std::fs::remove_file(&probe).map_err(refused)?;
    Ok(())
}

/// In portable mode, creates `<data>\temp` and points the process's temporary-folder variables at it (`TEMP` and `TMP`
/// on Windows, `TMPDIR` elsewhere), so libraries that write temporary files keep them inside the data folder.
///
/// # Safety
///
/// Mutates the process environment: call only while no other thread exists, as
/// [`prepare_library_path`](crate::prepare_library_path) is.
pub(crate) unsafe fn redirect_temp(location: &Location) -> Result<(), InitError> {
    let Some(root) = location.root() else {
        return Ok(());
    };
    let temp = root.join(TEMP_SUB);
    std::fs::create_dir_all(&temp).map_err(InitError::io(&temp))?;

    #[cfg(windows)]
    const VARS: &[&str] = &["TEMP", "TMP"];
    #[cfg(not(windows))]
    const VARS: &[&str] = &["TMPDIR"];

    for var in VARS {
        // SAFETY: forwarded from this function's contract: no other thread exists.
        unsafe { std::env::set_var(var, &temp) };
    }
    Ok(())
}

/// A short description of the machine's GPUs, recorded in the engines stamp in portable mode so TensorRT engines are
/// rebuilt when the folder is moved to a PC with another GPU or a driver of another CUDA generation.
pub(crate) fn machine_key(
    adapters: &[rust_sak::sysinfo::GpuInfo],
    cuda: Option<&rust_sak::sysinfo::CudaInfo>,
) -> String {
    let mut names: Vec<&str> = adapters.iter().map(|gpu| gpu.name.trim()).collect();
    names.sort_unstable();
    names.dedup();
    let driver =
        cuda.map_or_else(|| "none".to_string(), |cuda| format!("{}.{}", cuda.driver_version.0, cuda.driver_version.1));
    // `;` separates the stamp's fields, so it is kept out of the names.
    format!("gpu={};cuda={driver}", names.join("+").replace(';', ","))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn exe_dir() -> tempfile::TempDir {
        tempfile::tempdir().unwrap()
    }

    #[test]
    fn without_a_marker_the_standard_folders_are_used() {
        let dir = exe_dir();
        assert_eq!(resolve(Some(dir.path()), None), Location::Standard);
    }

    #[test]
    fn without_a_program_folder_the_standard_folders_are_used() {
        assert_eq!(resolve(None, None), Location::Standard);
    }

    #[test]
    fn the_marker_file_selects_the_data_folder_next_to_the_program() {
        let dir = exe_dir();
        std::fs::write(dir.path().join(MARKER_FILE), b"").unwrap();

        let location = resolve(Some(dir.path()), None);

        assert_eq!(location, Location::Portable { root: dir.path().join(DATA_DIR), reason: Reason::Marker });
        // Deciding creates nothing.
        assert!(!dir.path().join(DATA_DIR).exists());
    }

    #[test]
    fn a_data_folder_alone_selects_portable_mode() {
        let dir = exe_dir();
        std::fs::create_dir(dir.path().join(DATA_DIR)).unwrap();

        let location = resolve(Some(dir.path()), None);

        assert_eq!(location, Location::Portable { root: dir.path().join(DATA_DIR), reason: Reason::DataFolder });
    }

    #[test]
    fn a_marker_that_is_a_folder_does_not_count() {
        let dir = exe_dir();
        std::fs::create_dir(dir.path().join(MARKER_FILE)).unwrap();
        assert_eq!(resolve(Some(dir.path()), None), Location::Standard);
    }

    #[test]
    fn the_environment_variable_overrides_the_marker() {
        let dir = exe_dir();
        std::fs::write(dir.path().join(MARKER_FILE), b"").unwrap();
        let home = exe_dir();

        let location = resolve(Some(dir.path()), Some(home.path().as_os_str()));

        assert_eq!(location, Location::Portable { root: home.path().to_path_buf(), reason: Reason::Env });
    }

    #[test]
    fn a_relative_environment_variable_is_relative_to_the_program() {
        let dir = exe_dir();
        let location = resolve(Some(dir.path()), Some(OsStr::new("elsewhere")));
        assert_eq!(location.root(), Some(dir.path().join("elsewhere").as_path()));
    }

    #[test]
    fn an_empty_environment_variable_is_ignored() {
        let dir = exe_dir();
        assert_eq!(resolve(Some(dir.path()), Some(OsStr::new(""))), Location::Standard);
    }

    #[test]
    fn portable_folders_are_app_and_deps_inside_the_data_folder() {
        let dir = exe_dir();
        let location = Location::Portable { root: dir.path().join(DATA_DIR), reason: Reason::Marker };

        let app = mk_dir_in(&location, crate::APP_NAME).unwrap();
        let deps = mk_dir_in(&location, crate::deps::folders::ROOT).unwrap();

        assert_eq!(app, dir.path().join(DATA_DIR).join(APP_SUB));
        assert_eq!(deps, dir.path().join(DATA_DIR).join(DEPS_SUB));
        assert!(app.is_dir() && deps.is_dir());
        // The write probe leaves nothing behind.
        let mut entries: Vec<_> = std::fs::read_dir(dir.path().join(DATA_DIR))
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        entries.sort();
        assert_eq!(entries, [APP_SUB, DEPS_SUB]);

        assert_eq!(dir_in(&location, crate::APP_NAME, "logs").unwrap(), app.join("logs"));
    }

    #[test]
    fn a_portable_lookup_cannot_escape_the_data_folder() {
        let dir = exe_dir();
        let location = Location::Portable { root: dir.path().join(DATA_DIR), reason: Reason::Marker };
        assert!(dir_in(&location, crate::APP_NAME, "../../escape").is_err());
        assert!(dir_in(&location, "../escape", "").is_err());
    }

    #[test]
    fn the_standard_lookup_is_upstreams() {
        assert_eq!(
            dir_in(&Location::Standard, "opai-portable-test", "logs").unwrap(),
            fs::user_config_dir("opai-portable-test", "logs").unwrap()
        );
    }

    #[test]
    fn a_data_folder_that_cannot_be_created_is_a_clear_error() {
        // A file where the data folder has to go fails on every platform, without needing permissions to set up.
        let dir = exe_dir();
        std::fs::write(dir.path().join(DATA_DIR), b"not a folder").unwrap();
        let location = Location::Portable { root: dir.path().join(DATA_DIR), reason: Reason::Marker };

        let error = mk_dir_in(&location, crate::APP_NAME).unwrap_err();

        assert!(matches!(error, InitError::PortableNotWritable { .. }), "got {error:?}");
        let message = error.to_string();
        assert!(message.contains("cannot be written to"), "{message}");
        assert!(message.contains(&dir.path().join(DATA_DIR).display().to_string()), "{message}");
    }

    #[cfg(unix)]
    #[test]
    fn a_read_only_data_folder_is_a_clear_error() {
        use std::os::unix::fs::PermissionsExt;

        let dir = exe_dir();
        let data = dir.path().join(DATA_DIR);
        std::fs::create_dir(&data).unwrap();
        std::fs::set_permissions(&data, std::fs::Permissions::from_mode(0o555)).unwrap();

        let result = ensure_writable(&data);
        std::fs::set_permissions(&data, std::fs::Permissions::from_mode(0o755)).unwrap();

        // Root can write anywhere, so the check is only meaningful for an ordinary user.
        if !is_root() {
            assert!(matches!(result, Err(InitError::PortableNotWritable { .. })), "got {result:?}");
        }
    }

    #[cfg(unix)]
    fn is_root() -> bool {
        // A directory only root may write: `/` itself.
        std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open("/.opai-root-probe")
            .map(|_| {
                let _ = std::fs::remove_file("/.opai-root-probe");
                true
            })
            .unwrap_or(false)
    }

    #[test]
    fn the_machine_key_names_the_gpus_in_a_stable_order() {
        let one = [
            crate::gpu::adapter("NVIDIA GeForce RTX 4090", "NVIDIA"),
            crate::gpu::adapter("Intel UHD", "Intel"),
        ];
        let two = [one[1].clone(), one[0].clone()];

        assert_eq!(machine_key(&one, None), machine_key(&two, None));
        assert_eq!(machine_key(&one, None), "gpu=Intel UHD+NVIDIA GeForce RTX 4090;cuda=none");

        let cuda = crate::gpu::cuda_device("NVIDIA GeForce RTX 4090", (8, 9));
        assert!(machine_key(&one, Some(&cuda)).starts_with("gpu=Intel UHD+NVIDIA GeForce RTX 4090;cuda="));
        assert_ne!(machine_key(&one, Some(&cuda)), machine_key(&one, None));
    }
}
