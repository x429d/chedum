# Chedum

> Fast, private, local-first chess analytics for your desktop.

[![CI](https://github.com/x429d/chedum/actions/workflows/ci.yml/badge.svg)](https://github.com/x429d/chedum/actions/workflows/ci.yml)
[![Release](https://github.com/x429d/chedum/actions/workflows/release.yml/badge.svg)](https://github.com/x429d/chedum/actions/workflows/release.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

[English](README.md) • [Русский](README.ru.md)

**Chedum** is a native desktop chess analytics studio built for players who want deep game review without subscriptions, cloud dependencies, or telemetry. Your games and database stay strictly on your machine.

Built with **Rust**, [**Rune**](https://github.com/anomalyco/rune) (`wgpu` + `winit`), **SQLite**, and **Stockfish 19**.

---

## Preview

![Analysis Studio](docs/screenshots/analysis.png)

<details>
<summary><b>More Screenshots (Library & Player Hub)</b></summary>

### Game Library
![Library](docs/screenshots/library.png)

### Player Hub & Openings
![Player Hub](docs/screenshots/hub.png)

</details>

---

## Highlights

- **Private & Offline-first** — Games are stored in a local SQLite database. No account required, no tracking, and no internet needed after setup.
- **Sync & PGN Library** — Connect Chess.com and Lichess accounts or import PGN files. Filter by opening, opponent, time control, color, or custom notes.
- **Deep Stockfish Analysis** — Local engine evaluation with win-probability graphs, accuracy metrics (CAPS / ACPL), eval bars, and move classification from *Brilliant* to *Blunder*.
- **Coach & Mistake Trainer** — Clear explanations for turning points and an interactive trainer to replay mistakes with immediate engine feedback.
- **Player Hub & Openings** — Track your rating trends, explore your repertoire across 3,800+ ECO lines, and spot weaknesses across openings, middlegames, and endgames.
- **Native GPU Board & Dark UI** — High-DPI Rune interface, multiple SVG piece sets and board themes (`Walnut`, `Midnight`, `Slate`), move arrows, square highlights, and full keyboard navigation.

---

## Automated Releases & Installation

All release archives are built automatically via **GitHub Actions** upon pushing a release tag (`v*`).

Pre-built binaries are available on the [**Releases**](https://github.com/x429d/chedum/releases) page:

| OS | Architecture | Format |
| --- | --- | --- |
| **macOS** | Apple Silicon (`aarch64-apple-darwin`) | `.tar.gz` |
| **Windows** | x64 (`x86_64-pc-windows-msvc`) | `.tar.gz` |
| **Linux** | x64 (`x86_64-unknown-linux-gnu`) | `.tar.gz` |

Each release automatically bundles the pinned Stockfish 19 binary, ECO opening book, and resources for your target platform.

### Unsigned builds

Release binaries are not code-signed or notarized yet, so your operating system may warn you the first time you open Chedum. Only download releases from the official [**Releases**](https://github.com/x429d/chedum/releases) page.

- **macOS** — If Gatekeeper blocks the binary, remove the quarantine attribute: `xattr -dr com.apple.quarantine ./chedum`
- **Windows** — When SmartScreen warns about an unrecognized app, click **More info → Run anyway**.
- **Linux** — Ensure the binary is executable (`chmod +x chedum`) and Vulkan/Wayland or X11 drivers are installed.

---

## Tech Stack

- **Native UI**: [**Rune**](https://github.com/anomalyco/rune) (`wgpu`, `winit`, `rune-kit`)
- **Backend & Analytics**: Rust, Tokio, `shakmaty`, `pgn-reader`
- **Engine**: [Stockfish 19](https://stockfishchess.org/) (bundled per-platform binary)
- **Database**: SQLite (`rusqlite` with WAL mode)
- **CI / CD**: GitHub Actions (automated clippy, unit tests, headless Rune E2E UI tests, and draft release builds)

---

## Getting Started (Development)

### Prerequisites
- **Rust** (stable toolchain, see `rust-toolchain.toml`)
- **Node.js** 22+ (only for running `scripts/fetch-stockfish.mjs` to download Stockfish 19)
- Platform build dependencies (see [CONTRIBUTING.md](CONTRIBUTING.md))

### Run locally

```bash
# Download the pinned Stockfish 19 binary for your platform
node scripts/fetch-stockfish.mjs

# Launch the native Rune app
cargo run --bin chedum
```

To build a release binary locally:

```bash
cargo build --release --bin chedum --bin chedum-cli
```

---

## Data & Storage

Your data stays on your machine. Chedum stores your library and analysis in a single SQLite database:

- **macOS**: `~/Library/Application Support/com.chedum.studio/chedum.db`
- **Linux**: `~/.local/share/com.chedum.studio/chedum.db`
- **Windows**: `%APPDATA%\com.chedum.studio\chedum.db`

Exact paths for the database and log file can be viewed inside the app under **Settings → System & Diagnostics**.

---

## Project Documents

- [Contributing guide](CONTRIBUTING.md)
- [Code of Conduct](CODE_OF_CONDUCT.md)
- [Security policy](SECURITY.md)
- [Changelog](CHANGELOG.md)
- [Third-party notices](docs/THIRD-PARTY.md)

---

## License & Credits

- Chedum source code is released under the [MIT License](LICENSE).
- Stockfish is licensed under [GPLv3](resources/STOCKFISH-COPYING.txt).
- Piece sets, font, and opening datasets are open-source works credited in [`docs/THIRD-PARTY.md`](docs/THIRD-PARTY.md).
