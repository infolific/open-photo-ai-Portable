# Changes made by the Open Photo AI Portable fork

This folder is [rust-sak](https://github.com/vegidio/rust-sak) at tag `26.12.0` (d6da163), brought in with
`git subtree add --prefix vendor/rust-sak ... 26.12.0 --squash`. It is licensed under Apache-2.0 (see `LICENSE`).
As Apache-2.0 §4(b) asks, the files changed here carry a notice at the top, and the changes are listed below.

Kept small so `git subtree pull --prefix vendor/rust-sak https://github.com/vegidio/rust-sak.git <tag> --squash`
merges cleanly.

## 2026-12-10

- `src/fs/user_config_dir.rs`: added `user_config_dir_in(root, name, sub_path)`, the non-creating lookup under a
  caller-chosen root, with the same path-escape validation as `user_config_dir`.
- `src/fs/mk_user_config_dir.rs`: added `mk_user_config_dir_in(root, name, sub_path)`, the creating variant.
- `src/fs/mod.rs`: exports both and registers their tests.
- `src/fs/tests_in.rs` (new): tests for the two functions.
