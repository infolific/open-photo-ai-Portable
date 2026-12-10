# Notice

**Open Photo AI Portable** is a modified version of [Open Photo AI](https://github.com/vegidio/open-photo-ai) by
Vinicius Egidio, licensed under the GNU Affero General Public License v3.0 (see [LICENSE](LICENSE)). It is not an
official build and is not supported by the upstream author. Its complete source code is published at
<https://github.com/infolific/open-photo-ai-Portable>.

## Changes from upstream (AGPL-3.0 §5)

Based on upstream commit `afcbec5` (2026-12-07, version 26.10.0). Modified starting 2026-12-10:

- **Portable mode** (`crates/opai/src/portable.rs`): when `portable.txt` or a `data` folder is next to the program, or
  `OPAI_HOME` is set, every file the application writes goes to `data\app` (models, engines, cache, logs, settings,
  instance lock), `data\deps` (ONNX Runtime, CUDA, cuDNN, TensorRT) and `data\temp`, instead of `%LOCALAPPDATA%`.
  A data folder that cannot be written to is reported as an error and the application stops; it never falls back to
  the per-user folders. The cleanup of the old `%APPDATA%` folder is skipped in portable mode, and the TensorRT
  engine stamp also records the GPUs so engines are rebuilt when the folder moves to another PC.
- **Renamed** to "Open Photo AI Portable" in the window title, the About dialog, the Windows file properties and
  the CLI's `--version`.
- **Update check** and the About dialog's repository link point at this fork's repository and releases.
- **Packaging**: a Windows-only zip (`just package-portable`) and build workflow; upstream's release, pages and
  pull-request workflows and its FUNDING.yml are removed.
- **rust-sak** is vendored under `vendor/rust-sak` (Apache-2.0, see its `LICENSE`) with small additions listed in
  `vendor/rust-sak/PORTABLE-CHANGES.md`.
