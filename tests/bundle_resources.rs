//! Guards the documents that must ship inside every Chedum repository and release.

use std::fs;
use std::path::{Path, PathBuf};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
}

fn read(relative: &str) -> String {
    let path = repo_root().join(relative);
    fs::read_to_string(&path).unwrap_or_else(|err| panic!("cannot read {}: {err}", path.display()))
}

#[test]
fn license_text_is_present_and_is_mit() {
    let license = read("LICENSE");
    assert!(
        license.contains("MIT License"),
        "LICENSE must start with the MIT heading"
    );
    assert!(
        license.contains("Permission is hereby granted, free of charge"),
        "LICENSE must contain the full MIT grant"
    );
}

#[test]
fn third_party_notices_are_present() {
    let notices = read("docs/THIRD-PARTY.md");
    assert!(notices.contains("# Third-party notices"));
    assert!(notices.contains("Stockfish"));
    assert!(notices.contains("GPL-3.0"));
}

#[test]
fn resources_ship_third_party_licenses_and_datasets() {
    for expected in [
        "resources/STOCKFISH-COPYING.txt",
        "resources/CHESS-PIECE-LICENSES.txt",
        "resources/JETBRAINS-MONO-OFL.txt",
        "resources/eco.json",
        "resources/demo_seed.json",
    ] {
        assert!(
            repo_root().join(expected).is_file(),
            "missing required resource {expected}"
        );
    }
}
