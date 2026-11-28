use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};
use std::time::Duration;

use rune::image::Image;
use rune::{FileDialogOptions, Key, TextEdit, Tx, Waker};
use shakmaty::Position;

use crate::commands;
use crate::domain::account::Account;
use crate::domain::analysis::{AnalysisProgress, MoveEvaluation};
use crate::domain::error::AppError;
use crate::domain::game::{Color, GameDetail, GameFilter, GameListItem, ImportSummary, TimeClass, UserColor};
use crate::domain::stats::{AppInfo, AppSettings, EngineStatus, HubStats};
use crate::domain::sync::{SyncProgress, SyncResult};
use crate::engine::EngineUpdate;
use crate::state::AppState;
use crate::ui::chess_model::{
    apply_uci, play_move, position_from_fen, side_to_move, ArrowSpec, PlayedMove, START_FEN,
};
use crate::ui::i18n::{
    analysis_progress_label, build_game_summary, error_message, pick, sync_progress_label, Lang,
};
use crate::ui::pieces::PieceAtlas;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    Library,
    Analysis,
    Hub,
    Accounts,
    Settings,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnalysisTab {
    Report,
    Moves,
    Moments,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EvalScope {
    User,
    Opponent,
    All,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpeningSort {
    Games,
    Price,
    Accuracy,
    WinRate,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToastKind {
    Success,
    Error,
    Info,
}

#[derive(Clone, Debug)]
pub struct ToastItem {
    pub id: u64,
    pub kind: ToastKind,
    pub message: String,
    pub expires_at: f64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConfirmAction {
    DeleteGames(Vec<i64>),
    RemoveAccount { id: i64, username: String },
    ResetSyncHistory { id: i64, username: String },
}

#[derive(Clone, Debug)]
pub struct BoardNavSnapshot {
    pub ply: usize,
    pub variation_base: Option<usize>,
    pub variation_moves: Vec<PlayedMove>,
    pub variation_cursor: usize,
}

#[derive(Clone, Debug, Default)]
pub struct PreviewState {
    pub active: bool,
    pub base_ply: usize,
    pub title: String,
    pub uci_moves: Vec<String>,
    pub san_moves: Vec<String>,
    pub fens: Vec<String>,
    pub step: usize,
    pub next_tick_at: f64,
}

#[derive(Clone, Debug, Default)]
pub struct RetryState {
    pub active: bool,
    pub moment_ply: i32,
    pub pre_fen: String,
    pub best_uci: String,
    pub best_san: String,
    pub attempts: u32,
    pub solved: bool,
    pub revealed: bool,
    pub last_wrong_san: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct BoardInteraction {
    pub selected_square: Option<String>,
    pub cursor_square: Option<String>,
    pub dragging_from: Option<String>,
    pub drag_board_xy: Option<(f32, f32)>,
    pub drag_moved: bool,
    pub right_drag_from: Option<String>,
    pub custom_arrows: Vec<ArrowSpec>,
    pub custom_highlights: HashMap<String, rune::Color>,
}

#[derive(Clone, Debug)]
pub struct ChartHoverState {
    pub index: usize,
    pub x: f32,
    pub y: f32,
    pub width: f32,
}

#[derive(Clone, Debug, Default)]
pub struct BatchState {
    pub active: bool,
    pub stopping: bool,
    pub queue: Vec<i64>,
    pub total_games: usize,
    pub done_games: usize,
    pub total_positions: u64,
    pub completed_positions: u64,
    pub active_positions: HashMap<i64, (u32, u32)>,
    pub excluded_count: u32,
    pub started_at: f64,
    pub last_error: Option<String>,
    pub current_label: String,
    pub finished_since_refresh: usize,
}

#[derive(Clone, Debug)]
pub enum UiMsg {
    InitialLoaded {
        settings: AppSettings,
        accounts: Vec<Account>,
        engine: EngineStatus,
        app_info: AppInfo,
        diagnostics: String,
    },
    GamesLoaded {
        total: u32,
        analyzed: u32,
        favorites: u32,
        games: Vec<GameListItem>,
        pending_ids: Vec<i64>,
        pending_positions: u64,
        pending_excluded: u32,
    },
    GameLoaded {
        detail: Box<GameDetail>,
    },
    HubLoaded(Box<HubStats>),
    AccountsLoaded(Vec<Account>),
    EngineStatusLoaded(EngineStatus),
    DiagnosticsLoaded(String),
    ImportFinished(ImportSummary),
    ExportFinished(String),
    SyncProgress(SyncProgress),
    SyncFinished {
        account_id: i64,
        result: SyncResult,
    },
    SyncFailed(String),
    GameAnalysisProgress(AnalysisProgress),
    GameAnalysisFinished {
        game_id: i64,
        detail: Box<GameDetail>,
    },
    GameAnalysisFailed {
        game_id: i64,
        message: String,
    },
    LiveAnalysisUpdate {
        fen: String,
        update: EngineUpdate,
    },
    LiveAnalysisFailed(String),
    BatchWorkerProgress {
        game_id: i64,
        progress: AnalysisProgress,
    },
    BatchGameDone {
        game_id: i64,
        ok: Result<u32, String>,
    },
    BatchFinished,
    SavedFavorite {
        game_id: i64,
        favorite: bool,
    },
    SavedNotes,
    SavedComment {
        ply: i32,
        comment: String,
    },
    GamesDeleted(u32),
    SettingsSaved,
    Error(String),
}

pub struct AppUiState {
    pub backend: Arc<AppState>,
    pub rt: Arc<tokio::runtime::Runtime>,
    pub tx_msg: mpsc::Sender<UiMsg>,
    pub rx_msg: mpsc::Receiver<UiMsg>,
    pub waker: Waker,
    pub clock: f64,

    // Navigation & shell
    pub view: View,
    pub sidebar_collapsed: bool,
    pub lang: Lang,
    pub confirm: Option<ConfirmAction>,
    pub toasts: Vec<ToastItem>,
    pub next_toast_id: u64,
    pub open_select: Option<&'static str>,

    // Global / settings / engine
    pub settings: AppSettings,
    pub accounts: Vec<Account>,
    pub engine: EngineStatus,
    pub app_info: Option<AppInfo>,
    pub diagnostics: String,
    pub hub_stats: Option<HubStats>,
    pub hub_loading: bool,
    pub opening_sort: OpeningSort,
    pub opening_sort_desc: bool,
    pub is_syncing: bool,
    pub sync_label: String,
    pub sync_panel_open: bool,

    // Assets & piece cache
    pub atlas: PieceAtlas,

    // Library state
    pub library_games: Vec<GameListItem>,
    pub library_total: u32,
    pub library_analyzed: u32,
    pub library_favorites: u32,
    pub library_loading: bool,
    pub selected_ids: HashSet<i64>,
    pub page: u32,
    pub page_size: u32,
    pub pending_ids: Vec<i64>,
    pub pending_positions: u64,
    pub pending_excluded: u32,
    pub batch: BatchState,
    pub batch_cancel: Arc<AtomicBool>,
    pub queue_panel_open: bool,

    // Library filters & dialogs
    pub filter_search: TextEdit,
    pub filter_eco: TextEdit,
    pub filter_date_from: TextEdit,
    pub filter_date_to: TextEdit,
    pub filter_color: String,
    pub filter_result: String,
    pub filter_time_class: String,
    pub filter_sort: String,
    pub filter_analyzed_only: bool,
    pub filter_favorites_only: bool,
    pub filter_has_notes: bool,
    pub pending_search_at: Option<f64>,
    pub import_modal_open: bool,
    pub import_pgn_edit: TextEdit,
    pub import_account_id: Option<i64>,

    // Analysis Studio state
    pub game_detail: Option<GameDetail>,
    pub game_loading: bool,
    pub analyzing_game_id: Option<i64>,
    pub analyzing_progress: Option<AnalysisProgress>,
    pub current_ply: usize,
    pub board_flipped: bool,
    pub fullscreen_board: bool,
    pub analysis_tab: AnalysisTab,
    pub eval_scope: EvalScope,
    pub chart_hover: Option<ChartHoverState>,

    // Variation, undo/redo, live Stockfish, preview, retry
    pub variation_base_ply: Option<usize>,
    pub variation_moves: Vec<PlayedMove>,
    pub variation_cursor: usize,
    pub undo_stack: Vec<BoardNavSnapshot>,
    pub redo_stack: Vec<BoardNavSnapshot>,
    pub live_enabled: bool,
    pub live_running: bool,
    pub live_update: Option<EngineUpdate>,
    pub live_request_fen: Option<String>,
    pub preview: PreviewState,
    pub retry: RetryState,
    pub board_ui: BoardInteraction,

    // Studio text inputs
    pub notes_edit: TextEdit,
    pub move_comment_edit: TextEdit,
    pub move_comment_ply: Option<i32>,
    pub pending_notes_save_at: Option<f64>,

    // Accounts view form
    pub add_account_platform: &'static str,
    pub add_account_username: TextEdit,
    pub adding_account: bool,

    // Settings view inputs
    pub settings_player_edit: TextEdit,

    // Sync quick picker in Library
    pub sync_quick_account_id: Option<i64>,
}

impl AppUiState {
    pub fn new(backend: Arc<AppState>, rt: Arc<tokio::runtime::Runtime>, waker: Waker) -> Self {
        let (tx_msg, rx_msg) = mpsc::channel();
        let atlas = PieceAtlas::new(waker.clone());
        let batch_cancel = Arc::new(AtomicBool::new(false));
        let mut s = Self {
            backend,
            rt,
            tx_msg,
            rx_msg,
            waker,
            clock: 0.0,
            view: View::Library,
            sidebar_collapsed: false,
            lang: Lang::En,
            confirm: None,
            toasts: Vec::new(),
            next_toast_id: 1,
            open_select: None,
            settings: AppSettings::default(),
            accounts: Vec::new(),
            engine: EngineStatus {
                available: false,
                path: None,
                name: None,
                error: None,
            },
            app_info: None,
            diagnostics: String::new(),
            hub_stats: None,
            hub_loading: false,
            opening_sort: OpeningSort::Games,
            opening_sort_desc: true,
            is_syncing: false,
            sync_label: String::new(),
            sync_panel_open: false,
            atlas,
            library_games: Vec::new(),
            library_total: 0,
            library_analyzed: 0,
            library_favorites: 0,
            library_loading: true,
            selected_ids: HashSet::new(),
            page: 0,
            page_size: 50,
            pending_ids: Vec::new(),
            pending_positions: 0,
            pending_excluded: 0,
            batch: BatchState::default(),
            batch_cancel,
            queue_panel_open: true,
            filter_search: TextEdit::default(),
            filter_eco: TextEdit::default(),
            filter_date_from: TextEdit::default(),
            filter_date_to: TextEdit::default(),
            filter_color: String::new(),
            filter_result: String::new(),
            filter_time_class: String::new(),
            filter_sort: "date_desc".to_string(),
            filter_analyzed_only: false,
            filter_favorites_only: false,
            filter_has_notes: false,
            pending_search_at: None,
            import_modal_open: false,
            import_pgn_edit: TextEdit::default(),
            import_account_id: None,
            game_detail: None,
            game_loading: false,
            analyzing_game_id: None,
            analyzing_progress: None,
            current_ply: 0,
            board_flipped: false,
            fullscreen_board: false,
            analysis_tab: AnalysisTab::Report,
            eval_scope: EvalScope::All,
            chart_hover: None,
            variation_base_ply: None,
            variation_moves: Vec::new(),
            variation_cursor: 0,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            live_enabled: false,
            live_running: false,
            live_update: None,
            live_request_fen: None,
            preview: PreviewState::default(),
            retry: RetryState::default(),
            board_ui: BoardInteraction::default(),
            notes_edit: TextEdit::default(),
            move_comment_edit: TextEdit::default(),
            move_comment_ply: None,
            pending_notes_save_at: None,
            add_account_platform: "chesscom",
            add_account_username: TextEdit::default(),
            adding_account: false,
            settings_player_edit: TextEdit::default(),
            sync_quick_account_id: None,
        };
        s.bootstrap_sync_snapshot();
        s
    }

    pub fn spawn_init(&mut self) {
        self.load_initial_async();
        self.load_games_async();
        self.load_hub_async();
    }

    /// Synchronously primes the first frame from SQLite so headless scenes and
    /// initial paint never flash an empty state before async tasks settle.
    pub fn bootstrap_sync_snapshot(&mut self) {
        if let Ok(settings) = crate::db::settings_repo::get_settings(&self.backend.db) {
            self.lang = Lang::from_code(&settings.language);
            self.settings_player_edit.replace_text(&settings.player_username);
            self.settings = settings;
        }
        if let Ok(accounts) = crate::db::accounts_repo::list(&self.backend.db) {
            self.sync_quick_account_id = accounts.first().map(|a| a.id);
            self.accounts = accounts;
        }
        self.engine = self.backend.engine.status();
        self.app_info = Some(commands::stats::get_app_info(&self.backend));
        self.diagnostics = commands::stats::get_diagnostics(&self.backend);
        let filter = self.current_filter();
        if let Ok(paged) = crate::db::games_repo::list_games(&self.backend.db, &filter) {
            self.library_total = paged.total;
            self.library_analyzed = paged.analyzed;
            self.library_favorites = paged.favorites;
            self.library_games = paged.games;
            self.library_loading = false;
        }
        if let Ok(config_key) = crate::service::queue::target_config_key(&self.backend.db, &self.settings)
        {
            if let Ok(pending) = crate::db::games_repo::pending_analysis(
                &self.backend.db,
                &filter,
                &config_key,
                self.settings.analysis_depth,
                self.settings.multipv,
            ) {
                self.pending_ids = pending.ids;
                self.pending_positions = pending.positions;
                self.pending_excluded = pending.excluded;
            }
        }
        if let Ok(hub) =
            crate::db::stats_repo::hub_stats(&self.backend.db, self.settings.active_account_id)
        {
            self.hub_stats = Some(hub);
        }
    }

    pub fn open_first_game_sync(&mut self) {
        let first_id = self
            .library_games
            .iter()
            .find(|g| g.has_analysis)
            .or_else(|| self.library_games.first())
            .map(|g| g.id);
        if let Some(id) = first_id {
            if let Ok(game) = crate::db::games_repo::get_game(&self.backend.db, id) {
                let analysis = crate::db::analyses_repo::get_analysis(&self.backend.db, id)
                    .ok()
                    .flatten();
                let moves = crate::db::analyses_repo::get_moves(&self.backend.db, id)
                    .unwrap_or_default();
                let detail = GameDetail {
                    game,
                    analysis,
                    moves,
                };
                self.apply_loaded_game(detail);
            }
        }
    }

    pub fn wait_active_pieces(&self) {
        self.atlas.wait_set(&self.settings.piece_set);
    }

    pub fn piece_image(&self, color: Color, role: shakmaty::Role) -> Option<&Image> {
        self.atlas.get(&self.settings.piece_set, color, role)
    }

    fn send(&self, msg: UiMsg) {
        let _ = self.tx_msg.send(msg);
        (self.waker)();
    }

    pub fn push_toast(&mut self, kind: ToastKind, message: impl Into<String>) {
        let id = self.next_toast_id;
        self.next_toast_id += 1;
        self.toasts.push(ToastItem {
            id,
            kind,
            message: message.into(),
            expires_at: self.clock + 4.5,
        });
        if self.toasts.len() > 4 {
            self.toasts.remove(0);
        }
    }

    pub fn t<'a>(&self, en: &'a str, ru: &'a str) -> &'a str {
        pick(self.lang, en, ru)
    }

    pub fn current_filter(&self) -> GameFilter {
        let search = self.filter_search.text.trim().to_string();
        let eco = self.filter_eco.text.trim().to_string();
        let date_from = parse_date_input(&self.filter_date_from.text, false);
        let date_to = parse_date_input(&self.filter_date_to.text, true);
        GameFilter {
            search: (!search.is_empty()).then_some(search),
            account_id: self.settings.active_account_id,
            color: UserColor::from_str_opt(&self.filter_color),
            result: (!self.filter_result.is_empty()).then_some(self.filter_result.clone()),
            time_class: TimeClass::from_str_opt(&self.filter_time_class),
            eco: (!eco.is_empty()).then_some(eco),
            date_from,
            date_to,
            analyzed_only: self.filter_analyzed_only,
            favorites_only: self.filter_favorites_only,
            has_notes: self.filter_has_notes,
            limit: Some(self.page_size),
            offset: Some(self.page * self.page_size),
            sort: Some(self.filter_sort.clone()),
        }
    }

    pub fn has_active_filters(&self) -> bool {
        !self.filter_search.text.trim().is_empty()
            || !self.filter_eco.text.trim().is_empty()
            || !self.filter_date_from.text.trim().is_empty()
            || !self.filter_date_to.text.trim().is_empty()
            || !self.filter_color.is_empty()
            || !self.filter_result.is_empty()
            || !self.filter_time_class.is_empty()
            || self.filter_analyzed_only
            || self.filter_favorites_only
            || self.filter_has_notes
    }

    pub fn reset_filters(&mut self) {
        self.filter_search.replace_text("");
        self.filter_eco.replace_text("");
        self.filter_date_from.replace_text("");
        self.filter_date_to.replace_text("");
        self.filter_color.clear();
        self.filter_result.clear();
        self.filter_time_class.clear();
        self.filter_analyzed_only = false;
        self.filter_favorites_only = false;
        self.filter_has_notes = false;
        self.page = 0;
        self.selected_ids.clear();
        self.pending_search_at = None;
        self.load_games_async();
    }

    // ---------- Async loaders & commands ----------

    pub fn load_initial_async(&self) {
        let backend = Arc::clone(&self.backend);
        let tx = self.tx_msg.clone();
        let waker = self.waker.clone();
        self.rt.spawn(async move {
            let settings = commands::games::get_settings(&backend)
                .await
                .unwrap_or_default();
            let accounts = commands::accounts::list_accounts(&backend)
                .await
                .unwrap_or_default();
            let engine = commands::analysis::get_engine_status(&backend)
                .await
                .unwrap_or_else(|_| backend.engine.status());
            let app_info = commands::stats::get_app_info(&backend);
            let diagnostics = commands::stats::get_diagnostics(&backend);
            let _ = tx.send(UiMsg::InitialLoaded {
                settings,
                accounts,
                engine,
                app_info,
                diagnostics,
            });
            waker();
        });
    }

    pub fn load_games_async(&mut self) {
        self.library_loading = true;
        let filter = self.current_filter();
        let pending_filter = GameFilter {
            limit: None,
            offset: None,
            ..filter.clone()
        };
        let backend = Arc::clone(&self.backend);
        let tx = self.tx_msg.clone();
        let waker = self.waker.clone();
        let lang = self.lang;
        self.rt.spawn(async move {
            match commands::games::list_games(&backend, filter).await {
                Ok(paged) => {
                    let pending = commands::games::list_pending_analysis(&backend, pending_filter)
                        .await
                        .ok();
                    let (pending_ids, pending_positions, pending_excluded) = pending
                        .map(|p| (p.ids, p.positions, p.excluded))
                        .unwrap_or_default();
                    let _ = tx.send(UiMsg::GamesLoaded {
                        total: paged.total,
                        analyzed: paged.analyzed,
                        favorites: paged.favorites,
                        games: paged.games,
                        pending_ids,
                        pending_positions,
                        pending_excluded,
                    });
                }
                Err(err) => {
                    let _ = tx.send(UiMsg::Error(error_message(lang, &err)));
                }
            }
            waker();
        });
    }

    pub fn load_hub_async(&mut self) {
        self.hub_loading = true;
        let backend = Arc::clone(&self.backend);
        let account_id = self.settings.active_account_id;
        let tx = self.tx_msg.clone();
        let waker = self.waker.clone();
        let lang = self.lang;
        self.rt.spawn(async move {
            match commands::stats::get_hub_stats(&backend, account_id).await {
                Ok(stats) => {
                    let _ = tx.send(UiMsg::HubLoaded(Box::new(stats)));
                }
                Err(err) => {
                    let _ = tx.send(UiMsg::Error(error_message(lang, &err)));
                }
            }
            waker();
        });
    }

    pub fn load_accounts_async(&self) {
        let backend = Arc::clone(&self.backend);
        let tx = self.tx_msg.clone();
        let waker = self.waker.clone();
        self.rt.spawn(async move {
            if let Ok(accounts) = commands::accounts::list_accounts(&backend).await {
                let _ = tx.send(UiMsg::AccountsLoaded(accounts));
                waker();
            }
        });
    }

    pub fn open_game(&mut self, game_id: i64) {
        self.view = View::Analysis;
        self.game_loading = true;
        self.open_select = None;
        self.chart_hover = None;
        let backend = Arc::clone(&self.backend);
        let tx = self.tx_msg.clone();
        let waker = self.waker.clone();
        let lang = self.lang;
        self.rt.spawn(async move {
            match commands::games::get_game(&backend, game_id).await {
                Ok(detail) => {
                    let _ = tx.send(UiMsg::GameLoaded {
                        detail: Box::new(detail),
                    });
                }
                Err(err) => {
                    let _ = tx.send(UiMsg::Error(error_message(lang, &err)));
                }
            }
            waker();
        });
    }

    pub fn apply_loaded_game(&mut self, detail: GameDetail) {
        self.board_flipped = detail.game.user_color == UserColor::Black;
        self.notes_edit.replace_text(&detail.game.notes);
        self.pending_notes_save_at = None;
        self.current_ply = 0;
        self.variation_base_ply = None;
        self.variation_moves.clear();
        self.variation_cursor = 0;
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.preview = PreviewState::default();
        self.retry = RetryState::default();
        self.board_ui = BoardInteraction::default();
        self.chart_hover = None;
        self.move_comment_ply = None;
        self.move_comment_edit.replace_text("");
        self.game_detail = Some(detail);
        self.game_loading = false;
        self.sync_move_comment_editor();
        self.maybe_start_live_analysis();
    }

    // ---------- Settings & Engine ----------

    pub fn save_settings(&mut self) {
        let settings = self.settings.clone();
        self.lang = Lang::from_code(&settings.language);
        let backend = Arc::clone(&self.backend);
        let tx = self.tx_msg.clone();
        let waker = self.waker.clone();
        let lang = self.lang;
        self.rt.spawn(async move {
            match commands::games::save_settings(&backend, settings).await {
                Ok(()) => {
                    let _ = tx.send(UiMsg::SettingsSaved);
                }
                Err(err) => {
                    let _ = tx.send(UiMsg::Error(error_message(lang, &err)));
                }
            }
            waker();
        });
    }

    pub fn set_active_account(&mut self, account_id: Option<i64>) {
        self.settings.active_account_id = account_id;
        self.page = 0;
        self.selected_ids.clear();
        self.save_settings();
        self.load_games_async();
        self.load_hub_async();
    }

    pub fn probe_engine_async(&self) {
        let backend = Arc::clone(&self.backend);
        let tx = self.tx_msg.clone();
        let waker = self.waker.clone();
        self.rt.spawn(async move {
            if let Ok(status) = commands::analysis::get_engine_status(&backend).await {
                let _ = tx.send(UiMsg::EngineStatusLoaded(status));
                let _ = tx.send(UiMsg::DiagnosticsLoaded(commands::stats::get_diagnostics(
                    &backend,
                )));
                waker();
            }
        });
    }

    // ---------- Import / Export / Delete / Favorite / Notes / Comments ----------

    pub fn import_pgn_text_async(&mut self) {
        let text = self.import_pgn_edit.text.clone();
        if text.trim().is_empty() {
            return;
        }
        let account_id = self.import_account_id;
        let backend = Arc::clone(&self.backend);
        let tx = self.tx_msg.clone();
        let waker = self.waker.clone();
        let lang = self.lang;
        self.rt.spawn(async move {
            match commands::games::import_pgn_text(&backend, text, account_id).await {
                Ok(summary) => {
                    let _ = tx.send(UiMsg::ImportFinished(summary));
                }
                Err(err) => {
                    let _ = tx.send(UiMsg::Error(error_message(lang, &err)));
                }
            }
            waker();
        });
    }

    pub fn open_import_files_dialog(&mut self, tx_ui: &mut Tx) {
        let account_id = self.import_account_id;
        let title = self.t("Import PGN files", "Импортировать PGN файлы").to_string();
        let opts = FileDialogOptions {
            title,
            ..FileDialogOptions::default()
        }
        .filter("PGN", &["pgn"]);
        tx_ui.open_files(opts, move |s: &mut AppUiState, paths_res, _tx| {
            let paths = match paths_res {
                Ok(Some(paths)) => paths,
                Ok(None) => return,
                Err(err) => {
                    s.push_toast(ToastKind::Error, err.to_string());
                    return;
                }
            };
            let path_strings: Vec<String> = paths
                .into_iter()
                .map(|p| p.display().to_string())
                .collect();
            if path_strings.is_empty() {
                return;
            }
            let backend = Arc::clone(&s.backend);
            let tx = s.tx_msg.clone();
            let waker = s.waker.clone();
            let lang = s.lang;
            s.rt.spawn(async move {
                match commands::games::import_pgn_files(&backend, path_strings, account_id).await {
                    Ok(summary) => {
                        let _ = tx.send(UiMsg::ImportFinished(summary));
                    }
                    Err(err) => {
                        let _ = tx.send(UiMsg::Error(error_message(lang, &err)));
                    }
                }
                waker();
            });
        });
    }

    pub fn export_pgn_dialog(&mut self, ids: Vec<i64>, tx_ui: &mut Tx) {
        if ids.is_empty() {
            return;
        }
        let title = self.t("Export PGN", "Экспортировать PGN").to_string();
        let opts = FileDialogOptions {
            title,
            file_name: Some("chedum-export.pgn".to_string()),
            ..FileDialogOptions::default()
        }
        .filter("PGN", &["pgn"]);
        tx_ui.save_file(opts, move |s: &mut AppUiState, path_res, _tx| {
            let path = match path_res {
                Ok(Some(path)) => path,
                Ok(None) => return,
                Err(err) => {
                    s.push_toast(ToastKind::Error, err.to_string());
                    return;
                }
            };
            let path_str = path.display().to_string();
            let backend = Arc::clone(&s.backend);
            let tx = s.tx_msg.clone();
            let waker = s.waker.clone();
            let lang = s.lang;
            let count = ids.len();
            s.rt.spawn(async move {
                match commands::games::export_games_to_file(&backend, ids, path_str).await {
                    Ok(()) => {
                        let msg = match lang {
                            Lang::En => format!("Exported {count} games to PGN"),
                            Lang::Ru => format!("Экспортировано партий: {count}"),
                        };
                        let _ = tx.send(UiMsg::ExportFinished(msg));
                    }
                    Err(err) => {
                        let _ = tx.send(UiMsg::Error(error_message(lang, &err)));
                    }
                }
                waker();
            });
        });
    }

    pub fn toggle_favorite_async(&mut self, game_id: i64, favorite: bool) {
        if let Some(item) = self.library_games.iter_mut().find(|g| g.id == game_id) {
            item.is_favorite = favorite;
        }
        if let Some(detail) = &mut self.game_detail {
            if detail.game.id == game_id {
                detail.game.is_favorite = favorite;
            }
        }
        let backend = Arc::clone(&self.backend);
        let tx = self.tx_msg.clone();
        let waker = self.waker.clone();
        let lang = self.lang;
        self.rt.spawn(async move {
            match commands::games::toggle_favorite(&backend, game_id, favorite).await {
                Ok(()) => {
                    let _ = tx.send(UiMsg::SavedFavorite { game_id, favorite });
                }
                Err(err) => {
                    let _ = tx.send(UiMsg::Error(error_message(lang, &err)));
                }
            }
            waker();
        });
    }

    pub fn delete_games_async(&mut self, ids: Vec<i64>) {
        if ids.is_empty() {
            return;
        }
        let backend = Arc::clone(&self.backend);
        let tx = self.tx_msg.clone();
        let waker = self.waker.clone();
        let lang = self.lang;
        self.rt.spawn(async move {
            match commands::games::delete_games(&backend, ids).await {
                Ok(n) => {
                    let _ = tx.send(UiMsg::GamesDeleted(n));
                }
                Err(err) => {
                    let _ = tx.send(UiMsg::Error(error_message(lang, &err)));
                }
            }
            waker();
        });
    }

    pub fn save_notes_now(&mut self) {
        let Some(detail) = &mut self.game_detail else {
            return;
        };
        let game_id = detail.game.id;
        let notes = self.notes_edit.text.clone();
        if detail.game.notes == notes {
            return;
        }
        detail.game.notes = notes.clone();
        let backend = Arc::clone(&self.backend);
        let tx = self.tx_msg.clone();
        let waker = self.waker.clone();
        let lang = self.lang;
        self.rt.spawn(async move {
            match commands::games::update_notes(&backend, game_id, notes).await {
                Ok(()) => {
                    let _ = tx.send(UiMsg::SavedNotes);
                }
                Err(err) => {
                    let _ = tx.send(UiMsg::Error(error_message(lang, &err)));
                }
            }
            waker();
        });
    }

    pub fn save_move_comment_now(&mut self) {
        let Some(detail) = &mut self.game_detail else {
            return;
        };
        let Some(ply) = self.move_comment_ply else {
            return;
        };
        let game_id = detail.game.id;
        let comment = self.move_comment_edit.text.clone();
        if let Some(m) = detail.moves.iter_mut().find(|m| m.ply == ply) {
            m.user_comment = comment.trim().to_string();
        }
        let backend = Arc::clone(&self.backend);
        let tx = self.tx_msg.clone();
        let waker = self.waker.clone();
        let lang = self.lang;
        self.rt.spawn(async move {
            match commands::games::save_user_comment(&backend, game_id, ply, comment.clone()).await
            {
                Ok(()) => {
                    let _ = tx.send(UiMsg::SavedComment { ply, comment });
                }
                Err(err) => {
                    let _ = tx.send(UiMsg::Error(error_message(lang, &err)));
                }
            }
            waker();
        });
    }

    // ---------- Accounts & Sync ----------

    pub fn add_account_async(&mut self) {
        let username = self.add_account_username.text.trim().to_string();
        if username.is_empty() || self.adding_account {
            return;
        }
        self.adding_account = true;
        let platform = self.add_account_platform.to_string();
        let backend = Arc::clone(&self.backend);
        let tx = self.tx_msg.clone();
        let waker = self.waker.clone();
        let lang = self.lang;
        self.rt.spawn(async move {
            match commands::accounts::add_account(&backend, &platform, &username).await {
                Ok(acc) => {
                    let accounts = commands::accounts::list_accounts(&backend)
                        .await
                        .unwrap_or_default();
                    let _ = tx.send(UiMsg::AccountsLoaded(accounts));
                    let _ = tx.send(UiMsg::ExportFinished(match lang {
                        Lang::En => format!("Added account {}", acc.username),
                        Lang::Ru => format!("Аккаунт {} добавлен", acc.username),
                    }));
                }
                Err(err) => {
                    let _ = tx.send(UiMsg::Error(error_message(lang, &err)));
                }
            }
            waker();
        });
    }

    pub fn sync_account_async(&mut self, account_id: i64, force: bool) {
        if self.is_syncing {
            return;
        }
        self.is_syncing = true;
        self.sync_label = self.t("Connecting…", "Подключение…").to_string();
        let backend = Arc::clone(&self.backend);
        let tx = self.tx_msg.clone();
        let waker = self.waker.clone();
        let lang = self.lang;
        self.rt.spawn(async move {
            let tx_prog = tx.clone();
            let waker_prog = waker.clone();
            let res = commands::accounts::sync_account(&backend, account_id, force, move |p| {
                let _ = tx_prog.send(UiMsg::SyncProgress(p.clone()));
                waker_prog();
            })
            .await;
            match res {
                Ok(result) => {
                    let _ = tx.send(UiMsg::SyncFinished { account_id, result });
                }
                Err(err) => {
                    let _ = tx.send(UiMsg::SyncFailed(error_message(lang, &err)));
                }
            }
            waker();
        });
    }

    pub fn cancel_sync(&mut self) {
        commands::accounts::cancel_sync(&self.backend);
    }

    pub fn remove_account_async(&mut self, account_id: i64) {
        let backend = Arc::clone(&self.backend);
        let tx = self.tx_msg.clone();
        let waker = self.waker.clone();
        let lang = self.lang;
        self.rt.spawn(async move {
            match commands::accounts::remove_account(&backend, account_id).await {
                Ok(()) => {
                    let accounts = commands::accounts::list_accounts(&backend)
                        .await
                        .unwrap_or_default();
                    let _ = tx.send(UiMsg::AccountsLoaded(accounts));
                }
                Err(err) => {
                    let _ = tx.send(UiMsg::Error(error_message(lang, &err)));
                }
            }
            waker();
        });
    }

    pub fn reset_sync_history_async(&mut self, account_id: i64) {
        let backend = Arc::clone(&self.backend);
        let tx = self.tx_msg.clone();
        let waker = self.waker.clone();
        let lang = self.lang;
        self.rt.spawn(async move {
            match commands::accounts::reset_sync_history(&backend, account_id).await {
                Ok(()) => {
                    let accounts = commands::accounts::list_accounts(&backend)
                        .await
                        .unwrap_or_default();
                    let _ = tx.send(UiMsg::AccountsLoaded(accounts));
                    let _ = tx.send(UiMsg::ExportFinished(match lang {
                        Lang::En => "Sync history cleared".to_string(),
                        Lang::Ru => "История синхронизации сброшена".to_string(),
                    }));
                }
                Err(err) => {
                    let _ = tx.send(UiMsg::Error(error_message(lang, &err)));
                }
            }
            waker();
        });
    }

    // ---------- Single-game & Batch Analysis ----------

    pub fn analyze_game_async(&mut self, game_id: i64) {
        if self.analyzing_game_id.is_some() {
            return;
        }
        self.analyzing_game_id = Some(game_id);
        self.analyzing_progress = None;
        let backend = Arc::clone(&self.backend);
        let tx = self.tx_msg.clone();
        let waker = self.waker.clone();
        let lang = self.lang;
        self.rt.spawn(async move {
            let tx_prog = tx.clone();
            let waker_prog = waker.clone();
            let sink: crate::service::analysis::ProgressSink = Arc::new(move |p| {
                let _ = tx_prog.send(UiMsg::GameAnalysisProgress(p));
                waker_prog();
            });
            match commands::analysis::analyze_game(&backend, game_id, None, None, Some(true), Some(sink))
                .await
            {
                Ok(detail) => {
                    let _ = tx.send(UiMsg::GameAnalysisFinished {
                        game_id,
                        detail: Box::new(detail),
                    });
                }
                Err(err) => {
                    let _ = tx.send(UiMsg::GameAnalysisFailed {
                        game_id,
                        message: error_message(lang, &err),
                    });
                }
            }
            waker();
        });
    }

    pub fn stop_single_analysis(&mut self) {
        let backend = Arc::clone(&self.backend);
        let tx = self.tx_msg.clone();
        let waker = self.waker.clone();
        self.analyzing_game_id = None;
        self.analyzing_progress = None;
        self.live_running = false;
        self.rt.spawn(async move {
            let _ = commands::analysis::stop_engine(&backend).await;
            let _ = tx.send(UiMsg::EngineStatusLoaded(backend.engine.status()));
            waker();
        });
    }

    pub fn start_batch_analysis(&mut self, ids: Vec<i64>, positions: u64) {
        if self.batch.active || ids.is_empty() {
            return;
        }
        self.batch_cancel.store(false, Ordering::SeqCst);
        let workers = if self.settings.analysis_threads == 0 {
            crate::engine::default_workers()
        } else {
            (self.settings.analysis_threads as usize).max(1)
        }
        .min(ids.len().max(1));

        self.batch = BatchState {
            active: true,
            stopping: false,
            queue: ids.clone(),
            total_games: ids.len(),
            done_games: 0,
            total_positions: positions,
            completed_positions: 0,
            active_positions: HashMap::new(),
            excluded_count: self.pending_excluded,
            started_at: self.clock,
            last_error: None,
            current_label: self.t("Starting Stockfish…", "Запуск Stockfish…").to_string(),
            finished_since_refresh: 0,
        };

        let backend = Arc::clone(&self.backend);
        let cancel = Arc::clone(&self.batch_cancel);
        let tx = self.tx_msg.clone();
        let waker = self.waker.clone();
        let lang = self.lang;

        self.rt.spawn(async move {
            let queue = Arc::new(tokio::sync::Mutex::new(std::collections::VecDeque::from(ids)));
            let mut handles = Vec::with_capacity(workers);
            for _ in 0..workers {
                let backend = Arc::clone(&backend);
                let cancel = Arc::clone(&cancel);
                let tx = tx.clone();
                let waker = waker.clone();
                let queue = Arc::clone(&queue);
                handles.push(tokio::spawn(async move {
                    loop {
                        if cancel.load(Ordering::SeqCst) {
                            break;
                        }
                        let next_id = {
                            let mut q = queue.lock().await;
                            q.pop_front()
                        };
                        let Some(game_id) = next_id else {
                            break;
                        };
                        let tx_p = tx.clone();
                        let waker_p = waker.clone();
                        let sink: crate::service::analysis::ProgressSink = Arc::new(move |p| {
                            let _ = tx_p.send(UiMsg::BatchWorkerProgress {
                                game_id,
                                progress: p,
                            });
                            waker_p();
                        });
                        let res = commands::analysis::analyze_game(
                            &backend,
                            game_id,
                            None,
                            None,
                            Some(false),
                            Some(sink),
                        )
                        .await;
                        match res {
                            Ok(detail) => {
                                let _ = tx.send(UiMsg::BatchGameDone {
                                    game_id,
                                    ok: Ok(detail.moves.len() as u32),
                                });
                            }
                            Err(err) => {
                                let _ = tx.send(UiMsg::BatchGameDone {
                                    game_id,
                                    ok: Err(error_message(lang, &err)),
                                });
                            }
                        }
                        waker();
                    }
                }));
            }
            for h in handles {
                let _ = h.await;
            }
            let _ = tx.send(UiMsg::BatchFinished);
            waker();
        });
    }

    pub fn stop_batch_analysis(&mut self) {
        if !self.batch.active {
            return;
        }
        self.batch.stopping = true;
        self.batch_cancel.store(true, Ordering::SeqCst);
        let backend = Arc::clone(&self.backend);
        self.rt.spawn(async move {
            let _ = commands::analysis::stop_engine(&backend).await;
        });
    }

    pub fn start_hub_reanalyze(&mut self) {
        let Some(hub) = &self.hub_stats else {
            return;
        };
        let Some(cfg) = &hub.config else {
            return;
        };
        if cfg.upgrade_game_ids.is_empty() {
            return;
        }
        let ids = cfg.upgrade_game_ids.clone();
        let est = ids.len() as u64 * 45;
        self.view = View::Library;
        self.queue_panel_open = true;
        self.start_batch_analysis(ids, est);
    }

    // ---------- Board position, variations, preview, live engine & retry ----------

    pub fn initial_fen(&self) -> &str {
        self.game_detail
            .as_ref()
            .and_then(|d| d.game.initial_fen.as_deref())
            .filter(|f| !f.trim().is_empty())
            .unwrap_or(START_FEN)
    }

    pub fn move_count(&self) -> usize {
        self.game_detail.as_ref().map_or(0, |d| d.moves.len())
    }

    pub fn active_move(&self) -> Option<&MoveEvaluation> {
        if self.variation_base_ply.is_some() || self.preview.active {
            return None;
        }
        if self.current_ply == 0 {
            return None;
        }
        self.game_detail
            .as_ref()
            .and_then(|d| d.moves.get(self.current_ply - 1))
    }

    pub fn current_fen(&self) -> String {
        if self.retry.active && !self.retry.solved && !self.retry.revealed {
            return self.retry.pre_fen.clone();
        }
        if self.preview.active {
            if let Some(f) = self.preview.fens.get(self.preview.step) {
                return f.clone();
            }
        }
        if self.variation_base_ply.is_some() {
            if self.variation_cursor > 0 {
                if let Some(m) = self.variation_moves.get(self.variation_cursor - 1) {
                    return m.fen_after.clone();
                }
            }
            if let Some(base) = self.variation_base_ply {
                return self.fen_at_main_ply(base);
            }
        }
        self.fen_at_main_ply(self.current_ply)
    }

    pub fn fen_at_main_ply(&self, ply: usize) -> String {
        if ply == 0 {
            return self.initial_fen().to_string();
        }
        if let Some(detail) = &self.game_detail {
            if let Some(m) = detail.moves.get(ply - 1) {
                if !m.fen_after.is_empty() {
                    return m.fen_after.clone();
                }
            }
            // Fallback replay via shakmaty if an older record omitted fen_after.
            let mut fen = self.initial_fen().to_string();
            for mv in detail.moves.iter().take(ply) {
                if let Some(played) = apply_uci(&fen, &mv.played_uci) {
                    fen = played.fen_after;
                }
            }
            return fen;
        }
        START_FEN.to_string()
    }

    pub fn active_last_move_uci(&self) -> Option<String> {
        if self.retry.active {
            if (self.retry.solved || self.retry.revealed) && !self.retry.best_uci.is_empty() {
                return Some(self.retry.best_uci.clone());
            }
            return None;
        }
        if self.preview.active {
            if self.preview.step > 0 {
                return self.preview.uci_moves.get(self.preview.step - 1).cloned();
            }
            return None;
        }
        if self.variation_base_ply.is_some() {
            if self.variation_cursor > 0 {
                return self
                    .variation_moves
                    .get(self.variation_cursor - 1)
                    .map(|m| m.uci.clone());
            }
            let base = self.variation_base_ply?;
            if base == 0 {
                return None;
            }
            return self
                .game_detail
                .as_ref()
                .and_then(|d| d.moves.get(base - 1))
                .map(|m| m.played_uci.clone());
        }
        self.active_move().map(|m| m.played_uci.clone())
    }

    fn snapshot_nav(&self) -> BoardNavSnapshot {
        BoardNavSnapshot {
            ply: self.current_ply,
            variation_base: self.variation_base_ply,
            variation_moves: self.variation_moves.clone(),
            variation_cursor: self.variation_cursor,
        }
    }

    fn apply_nav_snapshot(&mut self, snap: BoardNavSnapshot) {
        self.current_ply = snap.ply;
        self.variation_base_ply = snap.variation_base;
        self.variation_moves = snap.variation_moves;
        self.variation_cursor = snap.variation_cursor;
        self.board_ui.selected_square = None;
        self.board_ui.dragging_from = None;
        self.sync_move_comment_editor();
        self.maybe_start_live_analysis();
    }

    pub fn jump_to_ply(&mut self, ply: usize) {
        let clamped = ply.min(self.move_count());
        self.stop_preview();
        self.retry.active = false;
        self.variation_base_ply = None;
        self.variation_moves.clear();
        self.variation_cursor = 0;
        if clamped != self.current_ply {
            let snap = self.snapshot_nav();
            self.undo_stack.push(snap);
            if self.undo_stack.len() > 64 {
                self.undo_stack.remove(0);
            }
            self.redo_stack.clear();
        }
        self.current_ply = clamped;
        self.board_ui.selected_square = None;
        self.board_ui.dragging_from = None;
        self.sync_move_comment_editor();
        self.maybe_start_live_analysis();
    }

    pub fn step_back(&mut self) {
        if self.preview.active {
            if self.preview.step > 0 {
                self.preview.step -= 1;
            }
            return;
        }
        if self.variation_base_ply.is_some() {
            if self.variation_cursor > 0 {
                self.variation_cursor -= 1;
                if self.variation_cursor == 0 {
                    self.variation_base_ply = None;
                    self.variation_moves.clear();
                }
                self.board_ui.selected_square = None;
                self.maybe_start_live_analysis();
            }
            return;
        }
        if self.current_ply > 0 {
            self.jump_to_ply(self.current_ply - 1);
        }
    }

    pub fn step_forward(&mut self) {
        if self.preview.active {
            if self.preview.step + 1 < self.preview.fens.len() {
                self.preview.step += 1;
            }
            return;
        }
        if self.variation_base_ply.is_some() {
            if self.variation_cursor < self.variation_moves.len() {
                self.variation_cursor += 1;
                self.board_ui.selected_square = None;
                self.maybe_start_live_analysis();
            }
            return;
        }
        if self.current_ply < self.move_count() {
            self.jump_to_ply(self.current_ply + 1);
        }
    }

    pub fn exit_variation(&mut self) {
        self.variation_base_ply = None;
        self.variation_moves.clear();
        self.variation_cursor = 0;
        self.board_ui.selected_square = None;
        self.maybe_start_live_analysis();
    }

    pub fn undo_board(&mut self) -> bool {
        let Some(prev) = self.undo_stack.pop() else {
            return false;
        };
        let curr = self.snapshot_nav();
        self.redo_stack.push(curr);
        self.apply_nav_snapshot(prev);
        true
    }

    pub fn redo_board(&mut self) -> bool {
        let Some(next) = self.redo_stack.pop() else {
            return false;
        };
        let curr = self.snapshot_nav();
        self.undo_stack.push(curr);
        self.apply_nav_snapshot(next);
        true
    }

    pub fn try_board_move(&mut self, from: &str, to: &str, tx: &mut Tx) -> bool {
        let fen = self.current_fen();
        let Some(played) = play_move(&fen, from, to) else {
            return false;
        };
        if self.retry.active && !self.retry.solved && !self.retry.revealed {
            self.retry.attempts += 1;
            if played.uci == self.retry.best_uci {
                self.retry.solved = true;
                self.retry.last_wrong_san = None;
                self.push_toast(
                    ToastKind::Success,
                    format!(
                        "{}: {}",
                        self.t("Best move found", "Лучший ход найден"),
                        self.retry.best_san
                    ),
                );
            } else {
                self.retry.last_wrong_san = Some(played.san);
                self.push_toast(
                    ToastKind::Info,
                    self.t(
                        "Not Stockfish's top choice — try another move",
                        "Не лучший ход Stockfish — попробуйте ещё",
                    ),
                );
            }
            self.board_ui.selected_square = None;
            self.board_ui.dragging_from = None;
            return true;
        }

        // Check if this move follows the game's next mainline move directly.
        if self.variation_base_ply.is_none() && !self.preview.active {
            if let Some(detail) = &self.game_detail {
                if let Some(next_mv) = detail.moves.get(self.current_ply) {
                    if next_mv.played_uci == played.uci {
                        self.jump_to_ply(self.current_ply + 1);
                        return true;
                    }
                }
            }
        }

        // Otherwise fork / extend variation.
        self.stop_preview();
        let snap = self.snapshot_nav();
        self.undo_stack.push(snap);
        self.redo_stack.clear();

        if self.variation_base_ply.is_none() {
            self.variation_base_ply = Some(self.current_ply);
            self.variation_moves.clear();
            self.variation_cursor = 0;
        } else if self.variation_cursor < self.variation_moves.len() {
            self.variation_moves.truncate(self.variation_cursor);
        }
        self.variation_moves.push(played);
        self.variation_cursor = self.variation_moves.len();
        self.board_ui.selected_square = None;
        self.board_ui.dragging_from = None;
        let _ = tx;
        self.maybe_start_live_analysis();
        true
    }

    pub fn start_preview_line(
        &mut self,
        base_ply: usize,
        title: String,
        uci_moves: Vec<String>,
        tx: &mut Tx,
    ) {
        let start_fen = self.fen_at_main_ply(base_ply);
        let mut fens = vec![start_fen.clone()];
        let mut sans = Vec::new();
        let mut cur = start_fen;
        let mut valid_ucis = Vec::new();
        for uci in uci_moves.into_iter().take(10) {
            let Some(played) = apply_uci(&cur, &uci) else {
                break;
            };
            cur = played.fen_after.clone();
            fens.push(played.fen_after);
            sans.push(played.san);
            valid_ucis.push(played.uci);
        }
        if fens.len() <= 1 {
            return;
        }
        self.variation_base_ply = None;
        self.variation_moves.clear();
        self.variation_cursor = 0;
        self.retry.active = false;
        self.preview = PreviewState {
            active: true,
            base_ply,
            title,
            uci_moves: valid_ucis,
            san_moves: sans,
            fens,
            step: 1,
            next_tick_at: self.clock + 0.75,
        };
        tx.wake_after(Duration::from_millis(750));
    }

    pub fn stop_preview(&mut self) {
        self.preview = PreviewState::default();
    }

    pub fn start_retry(&mut self, moment: &MoveEvaluation) {
        let ply_idx = (moment.ply - 1).max(0) as usize;
        let pre_fen = if moment.fen_before.is_empty() {
            self.fen_at_main_ply(ply_idx)
        } else {
            moment.fen_before.clone()
        };
        let best_uci = moment
            .best_uci
            .clone()
            .or_else(|| {
                moment
                    .pv_lines
                    .first()
                    .and_then(|l| l.uci_moves.first().cloned())
            })
            .unwrap_or_default();
        if best_uci.is_empty() {
            self.jump_to_ply(moment.ply as usize);
            return;
        }
        let best_san = moment
            .best_san
            .clone()
            .unwrap_or_else(|| best_uci.clone());
        self.stop_preview();
        self.variation_base_ply = None;
        self.variation_moves.clear();
        self.variation_cursor = 0;
        self.current_ply = moment.ply as usize;
        if let Some(pos) = position_from_fen(&pre_fen) {
            let color = pos.turn();
            self.board_flipped = color == shakmaty::Color::Black;
        }
        self.retry = RetryState {
            active: true,
            moment_ply: moment.ply,
            pre_fen,
            best_uci,
            best_san,
            attempts: 0,
            solved: false,
            revealed: false,
            last_wrong_san: None,
        };
        self.board_ui.selected_square = None;
    }

    pub fn toggle_live_analysis(&mut self) {
        self.live_enabled = !self.live_enabled;
        if self.live_enabled {
            self.maybe_start_live_analysis();
        } else {
            self.live_running = false;
            self.live_update = None;
            let backend = Arc::clone(&self.backend);
            self.rt.spawn(async move {
                let _ = commands::analysis::stop_engine(&backend).await;
            });
        }
    }

    pub fn maybe_start_live_analysis(&mut self) {
        if !self.live_enabled || self.view != View::Analysis {
            return;
        }
        let fen = self.current_fen();
        if self.live_request_fen.as_deref() == Some(fen.as_str()) && self.live_running {
            return;
        }
        self.live_request_fen = Some(fen.clone());
        self.live_running = true;
        self.live_update = None;
        let backend = Arc::clone(&self.backend);
        let tx = self.tx_msg.clone();
        let waker = self.waker.clone();
        let lang = self.lang;
        let depth = (self.settings.analysis_depth + 2).clamp(12, 22);
        let multipv = self.settings.multipv.clamp(1, 3);
        self.rt.spawn(async move {
            let _ = commands::analysis::stop_engine(&backend).await;
            let tx_u = tx.clone();
            let waker_u = waker.clone();
            let fen_cb = fen.clone();
            let res = commands::analysis::analyze_position(
                &backend,
                &fen,
                Some(depth),
                Some(multipv),
                move |upd| {
                    let _ = tx_u.send(UiMsg::LiveAnalysisUpdate {
                        fen: fen_cb.clone(),
                        update: upd.clone(),
                    });
                    waker_u();
                },
            )
            .await;
            match res {
                Ok(final_upd) => {
                    let _ = tx.send(UiMsg::LiveAnalysisUpdate {
                        fen,
                        update: final_upd,
                    });
                }
                Err(err) => {
                    let _ = tx.send(UiMsg::LiveAnalysisFailed(error_message(lang, &err)));
                }
            }
            waker();
        });
    }

    pub fn sync_move_comment_editor(&mut self) {
        let Some(mv) = self.active_move() else {
            self.move_comment_ply = None;
            self.move_comment_edit.replace_text("");
            return;
        };
        let ply = mv.ply;
        let text = mv.user_comment.clone();
        self.move_comment_ply = Some(ply);
        self.move_comment_edit.replace_text(&text);
    }

    // ---------- Poll & message draining ----------

    pub fn poll(&mut self, clock: f64, tx: &mut Tx) -> bool {
        self.clock = clock;
        let mut changed = false;

        // Drain async messages
        while let Ok(msg) = self.rx_msg.try_recv() {
            self.handle_msg(msg);
            changed = true;
        }

        // Expire toasts
        let before_toasts = self.toasts.len();
        self.toasts.retain(|t| t.expires_at > clock);
        if self.toasts.len() != before_toasts {
            changed = true;
        }
        if let Some(soonest) = self.toasts.iter().map(|t| t.expires_at).reduce(f64::min) {
            let rem = (soonest - clock).max(0.05);
            tx.wake_after(Duration::from_secs_f64(rem));
        }

        // Search debounce (240 ms)
        if let Some(due) = self.pending_search_at {
            if clock >= due {
                self.pending_search_at = None;
                self.page = 0;
                self.load_games_async();
                changed = true;
            } else {
                tx.wake_after(Duration::from_secs_f64((due - clock).max(0.02)));
            }
        }

        // Notes auto-save debounce (600 ms)
        if let Some(due) = self.pending_notes_save_at {
            if clock >= due {
                self.pending_notes_save_at = None;
                self.save_notes_now();
                changed = true;
            } else {
                tx.wake_after(Duration::from_secs_f64((due - clock).max(0.05)));
            }
        }

        // Best-line animated preview (750 ms per half-move)
        if self.preview.active {
            if clock >= self.preview.next_tick_at {
                if self.preview.step + 1 < self.preview.fens.len() {
                    self.preview.step += 1;
                    self.preview.next_tick_at = clock + 0.75;
                    tx.wake_after(Duration::from_millis(750));
                } else {
                    self.preview.next_tick_at = f64::INFINITY;
                }
                changed = true;
            } else if self.preview.next_tick_at.is_finite() {
                tx.wake_after(Duration::from_secs_f64(
                    (self.preview.next_tick_at - clock).max(0.05),
                ));
            }
        }

        // Refresh elapsed/ETA indicator during batch analysis
        if self.batch.active {
            tx.wake_after(Duration::from_millis(500));
        }

        changed
    }

    fn handle_msg(&mut self, msg: UiMsg) {
        match msg {
            UiMsg::InitialLoaded {
                settings,
                accounts,
                engine,
                app_info,
                diagnostics,
            } => {
                self.lang = Lang::from_code(&settings.language);
                self.settings_player_edit.replace_text(&settings.player_username);
                self.settings = settings;
                self.sync_quick_account_id = accounts.first().map(|a| a.id);
                self.accounts = accounts;
                self.engine = engine;
                self.app_info = Some(app_info);
                self.diagnostics = diagnostics;
            }
            UiMsg::GamesLoaded {
                total,
                analyzed,
                favorites,
                games,
                pending_ids,
                pending_positions,
                pending_excluded,
            } => {
                self.library_total = total;
                self.library_analyzed = analyzed;
                self.library_favorites = favorites;
                self.library_games = games;
                self.library_loading = false;
                self.pending_ids = pending_ids;
                self.pending_positions = pending_positions;
                self.pending_excluded = pending_excluded;
            }
            UiMsg::GameLoaded { detail } => {
                self.apply_loaded_game(*detail);
            }
            UiMsg::HubLoaded(stats) => {
                self.hub_stats = Some(*stats);
                self.hub_loading = false;
            }
            UiMsg::AccountsLoaded(accounts) => {
                self.adding_account = false;
                self.add_account_username.replace_text("");
                if self.sync_quick_account_id.is_none() {
                    self.sync_quick_account_id = accounts.first().map(|a| a.id);
                }
                self.accounts = accounts;
            }
            UiMsg::EngineStatusLoaded(status) => {
                self.engine = status;
            }
            UiMsg::DiagnosticsLoaded(diag) => {
                self.diagnostics = diag;
            }
            UiMsg::ImportFinished(summary) => {
                self.import_modal_open = false;
                self.import_pgn_edit.replace_text("");
                let msg = match self.lang {
                    Lang::En => format!(
                        "Imported {} games (skipped {})",
                        summary.imported, summary.skipped
                    ),
                    Lang::Ru => format!(
                        "Импортировано партий: {} (пропущено: {})",
                        summary.imported, summary.skipped
                    ),
                };
                self.push_toast(ToastKind::Success, msg);
                self.load_games_async();
                self.load_hub_async();
            }
            UiMsg::ExportFinished(text) => {
                self.adding_account = false;
                self.push_toast(ToastKind::Success, text);
            }
            UiMsg::SyncProgress(p) => {
                self.sync_label = sync_progress_label(self.lang, &p);
            }
            UiMsg::SyncFinished { result, .. } => {
                self.is_syncing = false;
                self.sync_label.clear();
                let skipped = result.duplicates + result.filtered;
                let msg = match self.lang {
                    Lang::En => format!(
                        "Synced: +{} new ({} skipped)",
                        result.games_imported, skipped
                    ),
                    Lang::Ru => format!(
                        "Синхронизировано: +{} новых (пропущено: {})",
                        result.games_imported, skipped
                    ),
                };
                self.push_toast(ToastKind::Success, msg);
                self.load_accounts_async();
                self.load_games_async();
                self.load_hub_async();
            }
            UiMsg::SyncFailed(err) => {
                self.is_syncing = false;
                self.sync_label.clear();
                self.push_toast(ToastKind::Error, err);
            }
            UiMsg::GameAnalysisProgress(p) => {
                self.analyzing_progress = Some(p);
            }
            UiMsg::GameAnalysisFinished { game_id, detail } => {
                if self.analyzing_game_id == Some(game_id) {
                    self.analyzing_game_id = None;
                    self.analyzing_progress = None;
                }
                let keep_ply = self
                    .game_detail
                    .as_ref()
                    .is_some_and(|d| d.game.id == game_id)
                    .then_some(self.current_ply);
                self.apply_loaded_game(*detail);
                if let Some(ply) = keep_ply {
                    self.current_ply = ply.min(self.move_count());
                    self.sync_move_comment_editor();
                }
                self.push_toast(
                    ToastKind::Success,
                    self.t("Analysis complete", "Анализ завершён").to_string(),
                );
                self.load_games_async();
                self.load_hub_async();
            }
            UiMsg::GameAnalysisFailed { game_id, message } => {
                if self.analyzing_game_id == Some(game_id) {
                    self.analyzing_game_id = None;
                    self.analyzing_progress = None;
                }
                self.push_toast(ToastKind::Error, message);
                self.load_games_async();
            }
            UiMsg::LiveAnalysisUpdate { fen, update } => {
                if self.current_fen() == fen {
                    self.live_running = !update.finished;
                    self.live_update = Some(update);
                }
            }
            UiMsg::LiveAnalysisFailed(err) => {
                self.live_running = false;
                self.push_toast(ToastKind::Error, err);
            }
            UiMsg::BatchWorkerProgress { game_id, progress } => {
                self.batch
                    .active_positions
                    .insert(game_id, (progress.ply, progress.total));
                self.batch.current_label = analysis_progress_label(self.lang, &progress);
            }
            UiMsg::BatchGameDone { game_id, ok } => {
                self.batch.active_positions.remove(&game_id);
                self.batch.done_games += 1;
                match ok {
                    Ok(plies) => {
                        self.batch.completed_positions += u64::from(plies);
                    }
                    Err(err) => {
                        self.batch.last_error = Some(err);
                    }
                }
                self.batch.finished_since_refresh += 1;
                if self.batch.finished_since_refresh >= 3 {
                    self.batch.finished_since_refresh = 0;
                    self.load_games_async();
                    self.load_hub_async();
                }
            }
            UiMsg::BatchFinished => {
                let done = self.batch.done_games;
                let total = self.batch.total_games;
                self.batch.active = false;
                self.batch.stopping = false;
                self.batch.active_positions.clear();
                self.load_games_async();
                self.load_hub_async();
                let msg = match self.lang {
                    Lang::En => format!("Batch analysis finished ({done}/{total})"),
                    Lang::Ru => format!("Пакетный анализ завершён ({done}/{total})"),
                };
                self.push_toast(ToastKind::Success, msg);
            }
            UiMsg::SavedFavorite { .. } => {
                self.load_games_async();
            }
            UiMsg::SavedNotes => {}
            UiMsg::SavedComment { .. } => {
                self.push_toast(
                    ToastKind::Success,
                    self.t("Comment saved", "Комментарий сохранён").to_string(),
                );
            }
            UiMsg::GamesDeleted(n) => {
                self.selected_ids.clear();
                let msg = match self.lang {
                    Lang::En => format!("Deleted {n} games"),
                    Lang::Ru => format!("Удалено партий: {n}"),
                };
                self.push_toast(ToastKind::Info, msg);
                self.load_games_async();
                self.load_hub_async();
            }
            UiMsg::SettingsSaved => {
                self.push_toast(
                    ToastKind::Success,
                    self.t("Settings saved", "Настройки сохранены").to_string(),
                );
            }
            UiMsg::Error(err) => {
                self.library_loading = false;
                self.game_loading = false;
                self.hub_loading = false;
                self.adding_account = false;
                self.push_toast(ToastKind::Error, err);
            }
        }
    }

    // ---------- Global Keyboard Shortcuts ----------

    pub fn handle_key(&mut self, ev: &rune::KeyEvent, tx: &mut Tx) -> bool {
        if self.open_select.is_some() || self.confirm.is_some() || self.import_modal_open {
            return false;
        }
        if ev.key == Key::Escape {
            if self.fullscreen_board {
                self.fullscreen_board = false;
                return true;
            }
            if !self.board_ui.custom_arrows.is_empty() || !self.board_ui.custom_highlights.is_empty()
            {
                self.board_ui.custom_arrows.clear();
                self.board_ui.custom_highlights.clear();
                return true;
            }
            if self.board_ui.selected_square.is_some() {
                self.board_ui.selected_square = None;
                return true;
            }
            if self.preview.active {
                self.stop_preview();
                return true;
            }
            if self.variation_base_ply.is_some() {
                self.exit_variation();
                return true;
            }
            return false;
        }
        if self.view != View::Analysis {
            return false;
        }
        // Undo/Redo (Cmd/Ctrl+Z, Cmd/Ctrl+Shift+Z, Ctrl+Y)
        let cmd_or_ctrl = ev.mods.cmd || ev.mods.ctrl;
        if cmd_or_ctrl {
            match &ev.key {
                Key::Command('z') => {
                    if ev.mods.shift {
                        return self.redo_board();
                    }
                    return self.undo_board();
                }
                Key::Command('y') => {
                    return self.redo_board();
                }
                Key::Text(c) if c.eq_ignore_ascii_case("z") => {
                    if ev.mods.shift {
                        return self.redo_board();
                    }
                    return self.undo_board();
                }
                Key::Text(c) if c.eq_ignore_ascii_case("y") => {
                    return self.redo_board();
                }
                _ => {}
            }
        }
        if !ev.mods.cmd && !ev.mods.ctrl && !ev.mods.alt {
            match &ev.key {
                Key::Left => {
                    self.step_back();
                    return true;
                }
                Key::Right => {
                    self.step_forward();
                    return true;
                }
                Key::Home => {
                    self.jump_to_ply(0);
                    return true;
                }
                Key::End => {
                    self.jump_to_ply(self.move_count());
                    return true;
                }
                Key::Text(c) if c.eq_ignore_ascii_case("f") => {
                    self.board_flipped = !self.board_flipped;
                    return true;
                }
                Key::Text(c) if c.eq_ignore_ascii_case("l") => {
                    self.toggle_live_analysis();
                    return true;
                }
                _ => {}
            }
        }
        let _ = tx;
        false
    }

    // ---------- Helpers ----------

    pub fn game_summary_paragraphs(&self) -> Vec<String> {
        let Some(detail) = &self.game_detail else {
            return Vec::new();
        };
        let Some(analysis) = &detail.analysis else {
            return Vec::new();
        };
        let text = build_game_summary(self.lang, analysis, &detail.game, &detail.moves);
        if text.trim().is_empty() {
            Vec::new()
        } else {
            vec![text]
        }
    }

    pub fn side_to_move_color(&self) -> Color {
        side_to_move(&self.current_fen())
    }

    pub fn batch_eta_label(&self) -> String {
        if !self.batch.active || self.batch.done_games == 0 {
            return String::new();
        }
        let elapsed = (self.clock - self.batch.started_at).max(0.5);
        let active_done: u64 = self
            .batch
            .active_positions
            .values()
            .map(|(cur, _)| u64::from(*cur))
            .sum();
        let done_pos = (self.batch.completed_positions + active_done).max(1);
        let rate = done_pos as f64 / elapsed;
        let remaining_pos = self.batch.total_positions.saturating_sub(done_pos);
        if rate <= 0.1 || remaining_pos == 0 {
            return String::new();
        }
        let eta_secs = (remaining_pos as f64 / rate).round() as u64;
        let mins = eta_secs / 60;
        let secs = eta_secs % 60;
        if mins > 0 {
            format!("~{mins}m {secs:02}s")
        } else {
            format!("~{secs}s")
        }
    }

    pub fn batch_elapsed_label(&self) -> String {
        if !self.batch.active {
            return String::new();
        }
        let elapsed = (self.clock - self.batch.started_at).max(0.0).round() as u64;
        let mins = elapsed / 60;
        let secs = elapsed % 60;
        format!("{mins}:{secs:02}")
    }
}

pub fn parse_date_input(raw: &str, end_of_day: bool) -> Option<i64> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let date = chrono::NaiveDate::parse_from_str(trimmed, "%Y-%m-%d").ok()?;
    let dt = if end_of_day {
        date.and_hms_opt(23, 59, 59)?
    } else {
        date.and_hms_opt(0, 0, 0)?
    };
    Some(dt.and_utc().timestamp())
}

pub fn app_error_text(lang: Lang, err: &AppError) -> String {
    error_message(lang, err)
}
