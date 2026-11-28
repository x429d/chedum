fn main() {
    // The bundled Stockfish binary is named after the Rust target triple, so
    // runtime discovery needs the same value the build script saw.
    println!(
        "cargo:rustc-env=CHEDUM_TARGET={}",
        std::env::var("TARGET").unwrap_or_default()
    );
}
