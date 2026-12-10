// Added by the Open Photo AI Portable fork (2026-12-10). See vendor/rust-sak/PORTABLE-CHANGES.md.

//! Tests for the root-taking `*_in` directory helpers.

use std::path::Path;

use tempfile::TempDir;

use super::*;

#[test]
fn user_config_dir_in_joins_under_the_given_root_and_creates_nothing() {
    let root = TempDir::new().unwrap();

    let dir = user_config_dir_in(root.path(), "app", "logs").unwrap();

    assert_eq!(dir, root.path().join("app").join("logs"));
    assert!(
        !root.path().join("app").exists(),
        "the non-creating lookup created something"
    );
}

#[test]
fn user_config_dir_in_rejects_escapes_and_empty_names() {
    let root = TempDir::new().unwrap();

    assert!(matches!(
        user_config_dir_in(root.path(), "", ""),
        Err(FsError::EmptyName)
    ));
    assert!(matches!(
        user_config_dir_in(root.path(), "../evil", ""),
        Err(FsError::IllegalPath { .. })
    ));
    assert!(matches!(
        user_config_dir_in(root.path(), "app", "../../escape"),
        Err(FsError::IllegalPath { .. })
    ));
    assert!(matches!(
        user_config_dir_in(root.path(), "app", "/etc/passwd"),
        Err(FsError::IllegalPath { .. })
    ));
}

#[test]
fn mk_user_config_dir_in_creates_the_root_and_the_directory() {
    let parent = TempDir::new().unwrap();
    let root = parent.path().join("data");

    let dir = mk_user_config_dir_in(&root, "app", Path::new("")).unwrap();

    assert_eq!(dir, root.join("app"));
    assert!(dir.is_dir());

    // Again, over the existing directory.
    std::fs::write(dir.join("keep"), b"x").unwrap();
    assert_eq!(mk_user_config_dir_in(&root, "app", "").unwrap(), dir);
    assert!(dir.join("keep").is_file());
}

#[test]
fn mk_user_config_dir_in_refuses_an_escape_before_creating_anything() {
    let parent = TempDir::new().unwrap();
    let root = parent.path().join("data");

    assert!(mk_user_config_dir_in(&root, "app", "../../escape").is_err());
    assert!(!root.exists());
}
