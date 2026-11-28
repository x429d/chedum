use crate::db::settings_repo;
use crate::domain::error::AppResult;
use crate::domain::game::GameDetail;
use crate::domain::stats::EngineStatus;
use crate::engine::EngineUpdate;
use crate::service::analysis::{self, ProgressSink};
use crate::state::AppState;

pub async fn analyze_game(
    state: &AppState,
    game_id: i64,
    depth: Option<u32>,
    multipv: Option<u32>,
    parallel: Option<bool>,
    on_progress: Option<ProgressSink>,
) -> AppResult<GameDetail> {
    let settings = settings_repo::get_settings(&state.db)?;
    let depth = depth.unwrap_or(settings.analysis_depth).clamp(6, 24);
    let multipv = multipv.unwrap_or(settings.multipv).clamp(1, 3);
    if parallel.unwrap_or(false) {
        let pool = state.engine.pool_for(settings.analysis_threads).await?;
        return analysis::analyze_game_parallel(
            &state.db,
            &pool,
            game_id,
            depth,
            multipv,
            on_progress,
        )
        .await;
    }
    let lease = state.engine.acquire(settings.analysis_threads).await?;
    analysis::analyze_game(
        &state.db,
        lease.manager(),
        game_id,
        depth,
        multipv,
        on_progress,
    )
    .await
}

pub async fn analyze_position<F>(
    state: &AppState,
    fen: &str,
    depth: Option<u32>,
    multipv: Option<u32>,
    on_progress: F,
) -> AppResult<EngineUpdate>
where
    F: Fn(&EngineUpdate) + Send + Sync,
{
    let settings = settings_repo::get_settings(&state.db)?;
    let lease = state.engine.acquire(settings.analysis_threads).await?;
    let engine = lease.manager();
    let depth = depth.unwrap_or(16).clamp(6, 30);
    let multipv = multipv.unwrap_or(3).clamp(1, 3);
    let _job = engine.begin_job().await?;
    engine.analyze(fen, depth, multipv, on_progress).await
}

pub async fn stop_engine(state: &AppState) -> AppResult<()> {
    state.engine.request_stop().await;
    Ok(())
}

pub async fn get_engine_status(state: &AppState) -> AppResult<EngineStatus> {
    state.engine.probe().await;
    Ok(state.engine.status())
}
