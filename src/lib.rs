#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]
#![deny(clippy::panic)]
#![deny(clippy::todo)]
#![deny(clippy::unimplemented)]

pub mod analytics;
pub mod chesscom;
pub mod commands;
pub mod db;
pub mod domain;
pub mod eco;
pub mod engine;
pub mod lichess;
pub mod paths;
pub mod pgn;
pub mod service;
pub mod state;
pub mod ui;

use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, OnceLock};

use tracing_appender::non_blocking::WorkerGuard;
use tracing_subscriber::prelude::*;

use crate::db::{analyses_repo, seed, Db};
use crate::engine::EngineState;
use crate::state::AppState;

static LOG_GUARD: OnceLock<WorkerGuard> = OnceLock::new();

fn init_logging() -> Option<PathBuf> {
    let log_dir = paths::log_dir();
    std::fs::create_dir_all(&log_dir).ok()?;
    let appender = tracing_appender::rolling::daily(&log_dir, "chedum.log");
    let (writer, guard) = tracing_appender::non_blocking(appender);
    let _ = LOG_GUARD.set(guard);
    let _ = tracing_subscriber::registry()
        .with(
            tracing_subscriber::fmt::layer()
                .with_writer(writer)
                .with_ansi(false)
                .with_target(false)
                .with_filter(tracing_subscriber::filter::LevelFilter::INFO),
        )
        .try_init();
    Some(log_dir)
}

fn log_backfill(name: &str, result: crate::domain::error::AppResult<usize>) {
    match result {
        Ok(0) => {}
        Ok(count) => tracing::info!("{name}: {count} records updated"),
        Err(err) => tracing::warn!("{name} failed: {err}"),
    }
}

pub fn run() {
    let log_dir = init_logging();
    let db_path = paths::database_path();
    if let Some(parent) = db_path.parent() {
        if let Err(err) = std::fs::create_dir_all(parent) {
            tracing::error!("Could not create the data directory: {err}");
            return;
        }
    }
    let db = match Db::open(&db_path) {
        Ok(db) => db,
        Err(err) => {
            tracing::error!("Could not open the database: {err}");
            return;
        }
    };
    let seeded = match seed::ensure_demo(&db) {
        Ok(count) => {
            if count > 0 {
                tracing::info!("Loaded {count} demo games");
            }
            count
        }
        Err(err) => {
            tracing::warn!("Could not load demo games: {err}");
            0
        }
    };
    log_backfill(
        "Lichess accuracy backfill",
        analyses_repo::backfill_lichess_accuracy(&db, seeded > 0),
    );
    log_backfill(
        "Analysis config-key backfill",
        analyses_repo::backfill_config_keys(&db),
    );
    log_backfill(
        "FEN accuracy backfill",
        analyses_repo::backfill_fen_accuracy(&db),
    );
    log_backfill(
        "Analysis summary backfill",
        analyses_repo::backfill_summaries(&db),
    );
    log_backfill(
        "Key moments backfill",
        analyses_repo::backfill_key_moments(&db),
    );
    log_backfill(
        "Opening backfill",
        crate::service::openings::backfill_openings(&db).map(|count| count as usize),
    );
    let engine = EngineState::discover();
    let state = Arc::new(AppState {
        db,
        engine,
        sync_cancel: AtomicBool::new(false),
        db_path,
        log_path: log_dir
            .as_deref()
            .map(|path| path.display().to_string())
            .unwrap_or_else(|| "stderr".to_string()),
    });
    let rt = match tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
    {
        Ok(rt) => Arc::new(rt),
        Err(err) => {
            tracing::error!("Could not start async runtime: {err}");
            return;
        }
    };
    ui::run(state, rt);
}
