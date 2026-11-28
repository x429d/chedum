pub mod board;
pub mod charts;
pub mod chess_model;
pub mod i18n;
pub mod icons;
pub mod pieces;
pub mod state;
pub mod theme;
pub mod views;

use std::sync::Arc;
use std::time::Duration;

use rune::{col, el, row, text, App, AppSpec, Chrome, Cx, El, Tx};
use rune_kit::{Button, ButtonVariant, ControlSize, Dialog};

use crate::commands;
use crate::state::AppState;
use crate::ui::state::{AppUiState, ConfirmAction, ToastKind, View};
use crate::ui::theme::{ty_body, ACCENT, BG, BORDER, CARD_RAISED, DANGER, TEXT, WIN_FG};

pub fn app_for(backend: Arc<AppState>, rt: Arc<tokio::runtime::Runtime>) -> App<AppUiState> {
    let spec_backend = Arc::clone(&backend);
    let spec_rt = Arc::clone(&rt);
    static INIT_CTX: std::sync::OnceLock<(Arc<AppState>, Arc<tokio::runtime::Runtime>)> =
        std::sync::OnceLock::new();
    let _ = INIT_CTX.set((spec_backend, spec_rt));

    fn init_state() -> AppUiState {
        let dummy_waker: rune::Waker = Arc::new(|| {});
        if let Some((b, r)) = INIT_CTX.get() {
            return AppUiState::new(Arc::clone(b), Arc::clone(r), dummy_waker);
        }
        let db_path = crate::paths::database_path();
        let db = match crate::db::Db::open(&db_path).or_else(|_| crate::db::Db::in_memory()) {
            Ok(db) => db,
            Err(err) => {
                tracing::error!("Failed to open fallback database: {err}");
                std::process::exit(1);
            }
        };
        let engine = crate::engine::EngineState::discover();
        let backend = Arc::new(AppState {
            db,
            engine,
            sync_cancel: std::sync::atomic::AtomicBool::new(false),
            db_path,
            log_path: "stderr".to_string(),
        });
        let rt = match tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
        {
            Ok(rt) => Arc::new(rt),
            Err(err) => {
                tracing::error!("Failed to start Tokio runtime: {err}");
                std::process::exit(1);
            }
        };
        AppUiState::new(backend, rt, dummy_waker)
    }

    let mut spec = AppSpec::new("Chedum", (1480.0, 940.0), init_state, view);
    spec.min_size = Some((1180.0, 760.0));
    spec.fonts = theme::FONTS;
    spec.families = theme::FAMILIES;
    spec.scenes = SCENES;
    spec.setup = Some(|s: &mut AppUiState, waker: rune::Waker| {
        s.waker = waker.clone();
        s.atlas = pieces::PieceAtlas::new(waker);
        s.spawn_init();
    });
    spec.poll = Some(|s: &mut AppUiState, clock: f64, tx: &mut Tx| s.poll(clock, tx));
    spec.on_key = Some(|s: &mut AppUiState, ev: &rune::KeyEvent, tx: &mut Tx| s.handle_key(ev, tx));

    fn on_app_quit(s: &mut AppUiState, _tx: &mut Tx) {
        let backend = Arc::clone(&s.backend);
        s.rt.block_on(async {
            let _ = tokio::time::timeout(Duration::from_secs(3), backend.engine.shutdown()).await;
        });
    }

    App::new(spec)
        .init(move || AppUiState::new(Arc::clone(&backend), Arc::clone(&rt), Arc::new(|| {})))
        .chrome(Chrome {
            full_size_content: cfg!(target_os = "macos"),
            traffic_lights: cfg!(target_os = "macos").then_some((14.0, 12.0)),
            drag_regions: cfg!(target_os = "macos"),
        })
        .on_quit(on_app_quit)
}

pub fn run(backend: Arc<AppState>, rt: Arc<tokio::runtime::Runtime>) {
    app_for(backend, rt).run();
}

fn view(s: &AppUiState, _cx: &mut Cx<AppUiState>) -> El {
    let k = theme::kit();
    let mut layer = Vec::new();

    let main_view = match s.view {
        View::Library => views::library::render(s, k, &mut layer),
        View::Analysis => views::analysis::render(s, k),
        View::Hub => views::hub::render(s, k, &mut layer),
        View::Accounts => views::accounts::render(s, k),
        View::Settings => views::settings::render(s, k),
    };

    build_confirm_dialog(s, k, &mut layer);
    build_toasts(s, &mut layer);

    let root_row = row()
        .key("chedum-root")
        .w_full()
        .h_full()
        .fill(BG)
        .child(views::sidebar::render(s, k))
        .child(col().grow(1.0).min_w(0.0).min_h(0.0).h_full().child(main_view));

    rune_kit::root(root_row, layer)
}

fn build_confirm_dialog(s: &AppUiState, k: &rune_kit::Kit, layer: &mut Vec<El>) {
    let Some(action) = s.confirm.clone() else {
        return;
    };
    let (title, description, confirm_label) = match &action {
        ConfirmAction::DeleteGames(ids) => (
            s.t("Delete games?", "Удалить партии?").to_string(),
            match s.lang {
                i18n::Lang::En => format!(
                    "Permanently delete {} selected games and their analysis data?",
                    ids.len()
                ),
                i18n::Lang::Ru => format!(
                    "Безвозвратно удалить выбранные партии ({}) и их анализы?",
                    ids.len()
                ),
            },
            s.t("Delete", "Удалить"),
        ),
        ConfirmAction::RemoveAccount { username, .. } => (
            s.t("Remove account?", "Удалить аккаунт?").to_string(),
            format!(
                "{}: {username}. {}",
                s.t("Account", "Аккаунт"),
                s.t(
                    "Imported games stay in your library.",
                    "Загруженные партии останутся в библиотеке."
                )
            ),
            s.t("Remove", "Удалить"),
        ),
        ConfirmAction::ResetSyncHistory { username, .. } => (
            s.t("Clear sync history?", "Сбросить историю синхронизации?")
                .to_string(),
            format!(
                "{}: {username}. {}",
                s.t("Account", "Аккаунт"),
                s.t(
                    "Next sync will re-check all historical archives.",
                    "Следующая синхронизация перепроверит весь архив."
                )
            ),
            s.t("Reset", "Сбросить"),
        ),
    };

    let body = row()
        .w_full()
        .padding(16.0)
        .justify_end()
        .gap(8.0)
        .child(
            Button::new(s.t("Cancel", "Отмена"))
                .variant(ButtonVariant::Ghost)
                .control_size(ControlSize::Regular)
                .on_press(|st: &mut AppUiState| st.confirm = None)
                .build(k),
        )
        .child(
            Button::new(confirm_label)
                .variant(ButtonVariant::Danger)
                .control_size(ControlSize::Regular)
                .on_press(move |st: &mut AppUiState| {
                    let act = st.confirm.take();
                    match act {
                        Some(ConfirmAction::DeleteGames(ids)) => st.delete_games_async(ids),
                        Some(ConfirmAction::RemoveAccount { id, .. }) => {
                            st.remove_account_async(id)
                        }
                        Some(ConfirmAction::ResetSyncHistory { id, .. }) => {
                            st.reset_sync_history_async(id)
                        }
                        None => {}
                    }
                })
                .build(k),
        );

    Dialog::new("chedum-confirm", title)
        .description(description)
        .open(true)
        .width(440.0)
        .fit()
        .on_close(|st: &mut AppUiState| st.confirm = None)
        .child(body)
        .build(k, layer);
}

fn build_toasts(s: &AppUiState, layer: &mut Vec<El>) {
    if s.toasts.is_empty() {
        return;
    }
    let stack = col()
        .key("toast-layer")
        .pin(None, None, Some(18.0), Some(18.0))
        .gap(8.0)
        .max_w(360.0)
        .children(s.toasts.iter().map(|t| {
            let dot_col = match t.kind {
                ToastKind::Success => WIN_FG,
                ToastKind::Error => DANGER,
                ToastKind::Info => ACCENT,
            };
            let tid = t.id;
            row()
                .key(format!("toast-{tid}"))
                .px(12.0)
                .py(9.0)
                .radius(9.0)
                .fill(CARD_RAISED)
                .border(1.0, BORDER)
                .items_center()
                .gap(8.0)
                .on_press(move |st: &mut AppUiState| {
                    st.toasts.retain(|item| item.id != tid);
                })
                .child(el().size(7.0, 7.0).radius(3.5).fill(dot_col))
                .child(text(t.message.clone()).font(ty_body()).color(TEXT).wrap())
        }));
    layer.push(stack);
}

// ---------- Headless Scenes (`cargo run -- --scene ... --snap ...`) ----------

const SCENES: &[(&str, fn(&mut AppUiState))] = &[
    ("library", |s| {
        s.view = View::Library;
        s.wait_active_pieces();
    }),
    ("analysis", |s| {
        s.open_first_game_sync();
        if let Some(d) = &s.game_detail {
            if !d.moves.is_empty() {
                s.current_ply = (d.moves.len() / 2).clamp(1, 16);
            }
        }
        s.view = View::Analysis;
        s.analysis_tab = crate::ui::state::AnalysisTab::Moves;
        s.sync_move_comment_editor();
        s.wait_active_pieces();
    }),
    ("hub", |s| {
        s.view = View::Hub;
        s.wait_active_pieces();
    }),
    ("accounts", |s| {
        s.view = View::Accounts;
        s.wait_active_pieces();
    }),
    ("settings", |s| {
        s.view = View::Settings;
        for ps in pieces::PIECE_SETS {
            s.atlas.wait_set(ps.id);
        }
    }),
];

const _: () = {
    let _ = commands::stats::get_app_info;
};
