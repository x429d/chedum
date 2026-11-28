# Contributing to Chedum

Thanks for taking the time to contribute. Bug reports, feature ideas, docs and
pull requests are all welcome.

By participating you agree to follow the
[Code of Conduct](CODE_OF_CONDUCT.md) and to keep discussions respectful and
focused on the project. Security issues should follow
[SECURITY.md](SECURITY.md) instead of a public issue.

## Prerequisites

- Rust stable (see `rust-toolchain.toml`)
- Node.js 22 or newer (for `scripts/fetch-stockfish.mjs`)
- Platform toolchain:
  - **macOS**: Xcode Command Line Tools (`xcode-select --install`)
  - **Windows**: Visual Studio Build Tools with the "Desktop development with
    C++" workload
  - **Linux**: X11, Wayland, xkbcommon, Vulkan, ALSA and D-Bus dev packages, for
    example on Debian/Ubuntu:

    ```bash
    sudo apt-get install libx11-dev libxcursor-dev libxi-dev libxrandr-dev \
      libwayland-dev libxkbcommon-dev libdbus-1-dev libasound2-dev libvulkan-dev
    ```

## Setup

```bash
node scripts/fetch-stockfish.mjs   # pinned Stockfish 19 for the current platform
cargo run --bin chedum
```

The Stockfish binary is not stored in git. The fetch script verifies the
pinned SHA-256 checksum and writes
`binaries/chedum-stockfish-<target-triple>` (`.exe` on Windows).

If you already have Stockfish installed, Chedum also finds it on `PATH`, and
`CHEDUM_STOCKFISH=/path/to/stockfish` overrides discovery.

## Checks

Run the same gates as CI before opening a pull request:

```bash
cargo check --all-targets
cargo clippy --all-targets
cargo test
```

## Building release binaries

```bash
cargo build --release --bin chedum --bin chedum-cli
```

Release archives are built across macOS, Linux and Windows via
`.github/workflows/release.yml`.

## Code guidelines

- Keep business logic out of `lib.rs`, `main.rs`, and UI view files.
- The UI is localized in English and Russian; user-facing strings go through
  `src/ui/i18n.rs`, and the backend returns structured tags instead of prose.
- Database access is blocking work; call it through `Db::run` rather than on
  the async runtime.
- Prefer focused commits in the Conventional Commits style
  (`fix(engine): …`, `feat(library): …`, `docs: …`).

## Pull requests

Describe what changed and why, list the platforms you tested on, and mention
any follow-up work. If the change touches analysis or accuracy math, include
the command or fixture you used to verify it. CI runs on macOS, Linux and
Windows, so a green run is expected before review.
