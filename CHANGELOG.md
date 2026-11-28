# Changelog

## [0.2.0] - 2026-11-28

- Ported the entire desktop application from Tauri + SolidJS/Vite to a native GPU-rendered Rust UI powered by **Rune** (`wgpu`, `winit`, `rune-kit`).
- Ported all views, themes, and workflows: Game Library, Analysis Studio (interactive board, click-to-move, drag-and-drop, variations, custom arrows/highlights, eval bar & chart, time histogram, coach insights, retry trainer, live Stockfish panel), Analytics Hub, Accounts sync, and Settings.
- Added headless Rune E2E UI tests (`tests/ui_smoke.rs`) covering mouse clicks, keyboard navigation, text input, modals, board interaction, and live/batch Stockfish analysis.
- Updated GitHub Actions CI and release workflows for native Rust builds across macOS (Apple Silicon), Linux, and Windows.

## [0.1.1] - 2026-11-01

- Right-clicking a square on the board now highlights it, with modifier colours
  matching the arrow palette (Shift green, Alt blue, Ctrl/Cmd red). A left click
  clears all square marks and user arrows in one undoable step.
- The Analytics dashboard uses a masonry layout: cards are packed into the
  shortest column, so different account counts, opening lists, and sort orders
  no longer leave holes between the columns. The opening table also gives the
  win-rate bar the free horizontal space.
- macOS builds are now Apple Silicon only; the Intel target was dropped from the
  release matrix.

## [0.1.0] - 2026-11-01

- Chedum now builds and runs on macOS (Apple Silicon and Intel), Windows and
  Linux. Stockfish is fetched as a per-platform Tauri sidecar, the database
  path and engine lookup are platform-aware, and CI/release workflows cover
  all three operating systems.
- The project is prepared for open source: MIT license, contributing guide,
  security policy, issue and pull-request templates.
- Coach explanations, game summaries, sync progress, and error messages are now localized in
  the UI; the backend stores structured tags and parameters instead of prose.
- Sync results separate new games, duplicates, filtered games, and parse errors. Long syncs can
  be cancelled, and an account's sync history can be reset.
- Settings are validated in one place, including depth, MultiPV, workers, board theme, piece
  set, and language.
- Database migrations run in transactions and create a `VACUUM INTO` backup before upgrading.
- Blocking SQLite work runs on the blocking pool instead of async runtime workers.
- Added structured file logging, a diagnostics command, and a UI error boundary.
- Keyboard and screen-reader support for the board, library rows, evaluation chart, and toasts.
- Added Vitest coverage for localization helpers and summary generation; CI now checks
  `cargo fmt`, frontend tests, and `npm audit`.
- Corrected the bundled font license (JetBrains Mono OFL), subset the fonts to WOFF2
  (13 MB → 316 KB), and removed the Stockfish binary from git in favor of a pinned
  fetch script.

[0.2.0]: https://github.com/x429d/chedum/releases/tag/v0.2.0
[0.1.1]: https://github.com/x429d/chedum/releases/tag/v0.1.1
[0.1.0]: https://github.com/x429d/chedum/releases/tag/v0.1.0
