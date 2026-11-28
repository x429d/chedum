use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::time::{Duration, Instant};

use rune::{Env, Key, KeyEvent, Runtime};

use chedum_lib::db::{accounts_repo, analyses_repo, games_repo, seed, Db};
use chedum_lib::domain::account::AccountPlatform;
use chedum_lib::engine::EngineState;
use chedum_lib::state::AppState;
use chedum_lib::ui::app_for;
use chedum_lib::ui::i18n::Lang;
use chedum_lib::ui::state::{AnalysisTab, AppUiState, ConfirmAction, EvalScope, View};

fn test_backend() -> (Arc<AppState>, Arc<tokio::runtime::Runtime>) {
    let db = Db::in_memory().expect("in-memory db");
    let seeded = seed::ensure_demo(&db).expect("seed demo");
    assert!(seeded >= 4, "expected at least 4 demo games");
    let engine = EngineState::discover();
    let backend = Arc::new(AppState {
        db,
        engine,
        sync_cancel: AtomicBool::new(false),
        db_path: PathBuf::from(":memory:"),
        log_path: "test".to_string(),
    });
    let rt = Arc::new(
        tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("tokio rt"),
    );
    (backend, rt)
}

fn new_runtime() -> (
    Arc<AppState>,
    Arc<tokio::runtime::Runtime>,
    Runtime<AppUiState>,
) {
    let (backend, rt) = test_backend();
    let mut app_rt = app_for(Arc::clone(&backend), Arc::clone(&rt))
        .headless_runtime((1480.0, 940.0), Env::default());
    app_rt.frame(0.016);
    (backend, rt, app_rt)
}

fn click_at(rt: &mut Runtime<AppUiState>, x: f32, y: f32) {
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(0.016);
}

fn click_key(rt: &mut Runtime<AppUiState>, key: &str) {
    let (x, y) = rt
        .find(key)
        .unwrap_or_else(|| panic!("element with key `{key}` not found"));
    click_at(rt, x, y);
}

fn click_text(rt: &mut Runtime<AppUiState>, label: &str) {
    let elements = rt.elements();
    let el = elements
        .iter()
        .find(|e| !e.exiting && e.text.as_deref() == Some(label))
        .unwrap_or_else(|| panic!("element with text `{label}` not found"));
    click_at(rt, el.rect[0] + el.rect[2] * 0.5, el.rect[1] + el.rect[3] * 0.5);
}

fn click_last_text(rt: &mut Runtime<AppUiState>, label: &str) {
    let elements = rt.elements();
    let el = elements
        .iter()
        .rfind(|e| !e.exiting && e.text.as_deref() == Some(label))
        .unwrap_or_else(|| panic!("element with text `{label}` not found"));
    click_at(rt, el.rect[0] + el.rect[2] * 0.5, el.rect[1] + el.rect[3] * 0.5);
}

fn click_text_prefix(rt: &mut Runtime<AppUiState>, prefix: &str) {
    let elements = rt.elements();
    let el = elements
        .iter()
        .find(|e| {
            !e.exiting
                && e.text
                    .as_deref()
                    .is_some_and(|t| t.starts_with(prefix))
        })
        .unwrap_or_else(|| panic!("element with text prefix `{prefix}` not found"));
    click_at(rt, el.rect[0] + el.rect[2] * 0.5, el.rect[1] + el.rect[3] * 0.5);
}

fn click_label(rt: &mut Runtime<AppUiState>, label: &str) {
    let elements = rt.elements();
    let el = elements
        .iter()
        .find(|e| !e.exiting && e.label.as_deref() == Some(label))
        .unwrap_or_else(|| panic!("element with label `{label}` not found"));
    click_at(rt, el.rect[0] + el.rect[2] * 0.5, el.rect[1] + el.rect[3] * 0.5);
}

fn has_text(rt: &Runtime<AppUiState>, needle: &str) -> bool {
    rt.elements()
        .iter()
        .any(|e| !e.exiting && e.text.as_deref() == Some(needle))
}

fn has_text_containing(rt: &Runtime<AppUiState>, needle: &str) -> bool {
    rt.elements().iter().any(|e| {
        !e.exiting
            && e.text
                .as_deref()
                .is_some_and(|t| t.contains(needle))
    })
}

fn type_str(rt: &mut Runtime<AppUiState>, s: &str) {
    for ch in s.chars() {
        rt.key(KeyEvent::from(Key::Text(ch.to_string())));
    }
    rt.frame(0.016);
}

fn pump_until(
    rt: &mut Runtime<AppUiState>,
    timeout: Duration,
    pred: impl Fn(&AppUiState) -> bool,
) -> bool {
    let start = Instant::now();
    while start.elapsed() < timeout {
        rt.frame(0.05);
        if pred(&rt.state) {
            return true;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    false
}

fn square_center(board_rect: [f32; 4], sq: &str, flipped: bool) -> (f32, f32) {
    let b = sq.as_bytes();
    let file = (b[0] - b'a') as f32;
    let rank = (b[1] - b'1') as f32;
    let col = if flipped { 7.0 - file } else { file };
    let row = if flipped { rank } else { 7.0 - rank };
    let sq_w = board_rect[2] / 8.0;
    let sq_h = board_rect[3] / 8.0;
    (
        board_rect[0] + (col + 0.5) * sq_w,
        board_rect[1] + (row + 0.5) * sq_h,
    )
}

#[test]
fn e2e_navigation_sidebar_and_layout() {
    let (_backend, _rt, mut app_rt) = new_runtime();

    // Check root & sidebar & library layout bounds
    let tree = app_rt.elements();
    let root = tree
        .iter()
        .find(|e| e.key.as_deref() == Some("chedum-root"))
        .expect("chedum-root");
    assert_eq!(root.rect, [0.0, 0.0, 1480.0, 940.0]);

    let sidebar = tree
        .iter()
        .find(|e| e.key.as_deref() == Some("sidebar"))
        .expect("sidebar");
    assert!((sidebar.rect[2] - 218.0).abs() < 1.0);

    // Collapse & expand sidebar via real clicks (allow layout spring to settle)
    click_label(&mut app_rt, "Collapse sidebar");
    assert!(app_rt.state.sidebar_collapsed);
    for _ in 0..30 {
        app_rt.frame(0.05);
    }
    let collapsed_w = app_rt
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some("sidebar"))
        .expect("collapsed sidebar")
        .rect[2];
    assert!(
        (collapsed_w - 62.0).abs() < 1.0,
        "expected collapsed sidebar width ~62.0, got {collapsed_w}"
    );

    click_label(&mut app_rt, "Expand sidebar");
    assert!(!app_rt.state.sidebar_collapsed);

    // Navigate to Studio when no game is loaded -> empty state + "Go to Library" button
    click_key(&mut app_rt, "nav-Analysis");
    assert_eq!(app_rt.state.view, View::Analysis);
    assert!(app_rt.find("studio-empty").is_some());
    click_text(&mut app_rt, "Go to Library");
    assert_eq!(app_rt.state.view, View::Library);

    // Verify all main scroll views fit cleanly inside viewport width
    for (nav_key, scroll_key, expected_view) in [
        ("nav-Library", "library-scroll", View::Library),
        ("nav-Hub", "hub-scroll", View::Hub),
        ("nav-Accounts", "accounts-scroll", View::Accounts),
        ("nav-Settings", "settings-scroll", View::Settings),
    ] {
        click_key(&mut app_rt, nav_key);
        assert_eq!(app_rt.state.view, expected_view);
        let scroll = app_rt
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some(scroll_key))
            .unwrap_or_else(|| panic!("{scroll_key} not found"));
        assert!(scroll.rect[2] > 500.0 && scroll.rect[3] > 300.0);
        assert!(
            scroll.rect[0] + scroll.rect[2] <= 1480.5,
            "{scroll_key} overflowed viewport: {:?}",
            scroll.rect
        );
    }
}

#[test]
fn e2e_library_filters_selection_batch_import_delete() {
    let (backend, _rt, mut app_rt) = new_runtime();
    let initial_total = app_rt.state.library_total;
    assert!(initial_total >= 4);

    // 1. Select dropdowns (Color, Result, Speed, Sort)
    click_key(&mut app_rt, "lib-color-trigger");
    assert_eq!(app_rt.state.open_select, Some("lib-color"));
    click_text(&mut app_rt, "White");
    assert_eq!(app_rt.state.filter_color, "white");

    click_key(&mut app_rt, "lib-res-trigger");
    click_text(&mut app_rt, "Wins");
    assert_eq!(app_rt.state.filter_result, "win");

    click_key(&mut app_rt, "lib-tc-trigger");
    click_text(&mut app_rt, "Classical");
    assert_eq!(app_rt.state.filter_time_class, "classical");

    click_key(&mut app_rt, "lib-sort-trigger");
    click_text(&mut app_rt, "Oldest first");
    assert_eq!(app_rt.state.filter_sort, "date_asc");

    // Toggle checkboxes: Analyzed only, Favorites, With notes
    click_text(&mut app_rt, "Analyzed only");
    assert!(app_rt.state.filter_analyzed_only);
    click_text(&mut app_rt, "Favorites");
    assert!(app_rt.state.filter_favorites_only);
    click_text(&mut app_rt, "With notes");
    assert!(app_rt.state.filter_has_notes);
    assert!(app_rt.state.has_active_filters());

    // Clear button clears all filters
    click_text(&mut app_rt, "Clear");
    assert!(!app_rt.state.has_active_filters());
    assert!(pump_until(&mut app_rt, Duration::from_secs(2), |s| {
        s.library_total == initial_total
    }));

    // 2. Typing into search bar & filtering ("pawn_storm" appears in 1 of 4 demo games)
    let target_player = "pawn_storm";
    let (color_x, color_y) = app_rt
        .find("lib-color-trigger")
        .expect("lib-color-trigger");
    click_at(&mut app_rt, color_x - 150.0, color_y);
    type_str(&mut app_rt, target_player);
    assert_eq!(app_rt.state.filter_search.text, target_player);
    app_rt.key(KeyEvent::from(Key::Enter));
    assert!(
        pump_until(&mut app_rt, Duration::from_secs(4), |s| {
            s.library_total == 1
        }),
        "expected library_total == 1 for pawn_storm, got {}, filter={:?}, clock={}",
        app_rt.state.library_total,
        app_rt.state.current_filter(),
        app_rt.state.clock
    );
    click_text(&mut app_rt, "Clear");
    assert!(pump_until(&mut app_rt, Duration::from_secs(4), |s| {
        s.library_total == initial_total
    }));

    // 3. Toggle favorite on first game -> verify Favorites filter finds it -> toggle back
    let fav_gid = app_rt.state.library_games[0].id;
    click_label(&mut app_rt, "Toggle favorite");
    assert!(pump_until(&mut app_rt, Duration::from_secs(2), |s| {
        s.library_favorites == 1
    }));
    click_text(&mut app_rt, "Favorites");
    assert!(pump_until(&mut app_rt, Duration::from_secs(2), |s| {
        s.library_total == 1 && s.library_games.first().is_some_and(|g| g.id == fav_gid)
    }));
    click_text(&mut app_rt, "Favorites");
    click_label(&mut app_rt, "Toggle favorite");
    assert!(pump_until(&mut app_rt, Duration::from_secs(2), |s| {
        s.library_favorites == 0 && s.library_total == initial_total
    }));

    // 4. Import a short PGN via Paste PGN modal & toast dismissal
    click_text(&mut app_rt, "Paste PGN");
    assert!(app_rt.state.import_modal_open);
    let sample_pgn = r#"[Event "E2E Batch Test"]
[Site "Local"]
[Date "2026.11.28"]
[Round "1"]
[White "E2EWhite"]
[Black "E2EBlack"]
[Result "1-0"]

1. e4 e5 2. Nf3 Nc6 3. Bb5 a6 1-0"#;
    app_rt.update(|s: &mut AppUiState, _| {
        s.import_pgn_edit.replace_text(sample_pgn);
    });
    app_rt.frame(0.016);
    click_last_text(&mut app_rt, "Import PGN");
    assert!(pump_until(&mut app_rt, Duration::from_secs(3), |s| {
        !s.import_modal_open && s.library_total == initial_total + 1
    }));
    assert!(!app_rt.state.toasts.is_empty());
    // Dismiss toast by clicking it
    let tid = app_rt.state.toasts[0].id;
    click_key(&mut app_rt, &format!("toast-{tid}"));
    assert!(app_rt.state.toasts.is_empty());

    // 5. Select the newly imported unanalyzed game and run real Stockfish batch analysis
    let new_gid = app_rt
        .state
        .library_games
        .iter()
        .find(|g| g.white_username == "E2EWhite")
        .expect("newly imported game")
        .id;
    let new_row = app_rt
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(&format!("game-row-{new_gid}")))
        .expect("new game row");
    // Click checkbox on left side of game row
    click_at(
        &mut app_rt,
        new_row.rect[0] + 22.0,
        new_row.rect[1] + new_row.rect[3] * 0.5,
    );
    assert!(app_rt.state.selected_ids.contains(&new_gid));
    assert!(has_text(&app_rt, "Selected games: 1"));

    if app_rt.state.engine.available {
        // Use fast depth for batch test so it finishes quickly
        app_rt.update(|s: &mut AppUiState, _| {
            s.settings.analysis_depth = 6;
            s.settings.multipv = 1;
        });
        app_rt.frame(0.016);
        let btn_el = app_rt
            .elements()
            .into_iter()
            .find(|e| !e.exiting && e.label.as_deref() == Some("Analyze selected"))
            .expect("Analyze selected button");
        let bx = btn_el.rect[0] + btn_el.rect[2] * 0.5;
        let by = btn_el.rect[1] + btn_el.rect[3] * 0.5;
        let picked = app_rt.element_at(bx, by).map(|p| p.path().to_string());
        app_rt.pointer_move(bx, by);
        app_rt.frame(0.016);
        app_rt.pointer_down(bx, by);
        app_rt.frame(0.016);
        app_rt.pointer_up(bx, by);
        app_rt.frame(0.016);
        assert!(
            app_rt.state.batch.active
                || app_rt
                    .state
                    .library_games
                    .iter()
                    .find(|g| g.id == new_gid)
                    .is_some_and(|g| g.has_analysis),
            "expected batch.active or completed analysis, batch={:?}, selected={:?}, rect={:?}, focusable={}, inert={}, picked={:?}",
            app_rt.state.batch.active,
            app_rt.state.selected_ids,
            btn_el.rect,
            btn_el.focusable,
            btn_el.inert,
            picked
        );
        assert!(
            pump_until(&mut app_rt, Duration::from_secs(15), |s| !s.batch.active),
            "expected Stockfish batch analysis to finish"
        );
        assert!(pump_until(&mut app_rt, Duration::from_secs(3), |s| {
            s.library_games
                .iter()
                .find(|g| g.id == new_gid)
                .is_some_and(|g| g.has_analysis)
        }));
        assert!(games_repo::get_game(&backend.db, new_gid).is_ok());
        assert!(analyses_repo::get_analysis(&backend.db, new_gid)
            .expect("get_analysis")
            .is_some());
    }

    // 6. Delete the imported game via selection bar + Confirm dialog
    if !app_rt.state.selected_ids.contains(&new_gid) {
        click_at(
            &mut app_rt,
            new_row.rect[0] + 22.0,
            new_row.rect[1] + new_row.rect[3] * 0.5,
        );
    }
    click_text(&mut app_rt, "Delete");
    assert!(has_text(&app_rt, "Delete games?"));
    click_last_text(&mut app_rt, "Delete");
    assert!(pump_until(&mut app_rt, Duration::from_secs(3), |s| {
        s.confirm.is_none() && s.library_total == initial_total
    }));
}

#[test]
fn e2e_analysis_studio_board_charts_notes_comments_retry_live() {
    let (backend, _rt, mut app_rt) = new_runtime();

    let analyzed_gid = app_rt
        .state
        .library_games
        .iter()
        .find(|g| g.has_analysis)
        .expect("analyzed game")
        .id;
    click_key(&mut app_rt, &format!("game-row-{analyzed_gid}"));
    assert!(pump_until(&mut app_rt, Duration::from_secs(2), |s| {
        s.view == View::Analysis && s.game_detail.is_some()
    }));

    // Ensure starting at ply 0 with White orientation so e2/d2/d4 coords are predictable
    app_rt.update(|s: &mut AppUiState, _| {
        s.jump_to_ply(0);
        s.board_flipped = false;
    });
    app_rt.frame(0.016);

    // 1. Real mouse click-to-move on board-surface (tests square_at mapping!)
    let board_rect = app_rt
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some("board-surface"))
        .expect("board-surface")
        .rect;

    let (e2x, e2y) = square_center(board_rect, "e2", false);
    click_at(&mut app_rt, e2x, e2y);
    assert_eq!(app_rt.state.board_ui.selected_square.as_deref(), Some("e2"));

    let (d2x, d2y) = square_center(board_rect, "d2", false);
    click_at(&mut app_rt, d2x, d2y);
    assert_eq!(app_rt.state.board_ui.selected_square.as_deref(), Some("d2"));

    let (d4x, d4y) = square_center(board_rect, "d4", false);
    click_at(&mut app_rt, d4x, d4y);
    assert!(app_rt.state.variation_base_ply.is_some());
    assert_eq!(app_rt.state.variation_moves[0].san, "d4");

    // Exit variation via "Main line" button
    click_text(&mut app_rt, "Main line");
    assert!(app_rt.state.variation_base_ply.is_none());

    // 2. Board controls: Forward, End, Back, Start, Flip, Fullscreen + Escape
    click_label(&mut app_rt, "Forward");
    assert_eq!(app_rt.state.current_ply, 1);
    click_label(&mut app_rt, "End");
    assert_eq!(app_rt.state.current_ply, app_rt.state.move_count());
    click_label(&mut app_rt, "Back");
    assert_eq!(app_rt.state.current_ply, app_rt.state.move_count() - 1);
    click_label(&mut app_rt, "Start");
    assert_eq!(app_rt.state.current_ply, 0);

    let flipped_before = app_rt.state.board_flipped;
    click_label(&mut app_rt, "Flip board (F)");
    assert_ne!(app_rt.state.board_flipped, flipped_before);
    click_label(&mut app_rt, "Flip board (F)");

    click_label(&mut app_rt, "Toggle fullscreen");
    assert!(app_rt.state.fullscreen_board);
    assert!(app_rt.find("studio-fullscreen").is_some());
    app_rt.key(KeyEvent::from(Key::Escape));
    app_rt.frame(0.016);
    assert!(!app_rt.state.fullscreen_board);

    // 3. Report tab: scroll down to Game Notes, edit and save -> verify persisted in SQLite
    app_rt.update(|s: &mut AppUiState, _| {
        s.analysis_tab = AnalysisTab::Report;
        s.notes_edit.replace_text("E2E tactical note");
    });
    app_rt.frame(0.016);
    if let Some((rx, ry)) = app_rt.find("report-tab-scroll") {
        app_rt.wheel(rx, ry, -1200.0);
        app_rt.frame(0.016);
    }
    click_text(&mut app_rt, "Save");
    assert!(pump_until(&mut app_rt, Duration::from_secs(2), |_| {
        games_repo::get_game(&backend.db, analyzed_gid)
            .map(|g| g.notes == "E2E tactical note")
            .unwrap_or(false)
    }));

    // 4. Moves & Coach tab: click moves, save move comment, preview best line
    click_text(&mut app_rt, "Moves & Coach");
    assert_eq!(app_rt.state.analysis_tab, AnalysisTab::Moves);
    click_key(&mut app_rt, "mv-2");
    assert_eq!(app_rt.state.current_ply, 2);

    app_rt.update(|s: &mut AppUiState, _| {
        s.move_comment_edit.replace_text("Check this move");
    });
    app_rt.frame(0.016);
    click_last_text(&mut app_rt, "Save");
    assert!(pump_until(&mut app_rt, Duration::from_secs(2), |_| {
        analyses_repo::get_moves(&backend.db, analyzed_gid)
            .map(|ms| {
                ms.iter()
                    .find(|m| m.ply == 2)
                    .is_some_and(|m| m.user_comment == "Check this move")
            })
            .unwrap_or(false)
    }));

    // Preview best line if available on any move
    let preview_ply = app_rt
        .state
        .game_detail
        .as_ref()
        .and_then(|d| {
            d.moves
                .iter()
                .find(|m| m.pv_lines.first().is_some_and(|l| !l.uci_moves.is_empty()))
                .map(|m| m.ply as usize)
        });
    if let Some(ply) = preview_ply {
        click_key(&mut app_rt, &format!("mv-{ply}"));
        if has_text(&app_rt, "Best line") {
            click_text(&mut app_rt, "Best line");
            assert!(app_rt.state.preview.active);
            app_rt.frame(0.8);
            click_text(&mut app_rt, "Stop line");
            assert!(!app_rt.state.preview.active);
        }
    }

    // 5. Moments tab: Retry key moment and solve it on the board
    click_text_prefix(&mut app_rt, "Moments");
    assert_eq!(app_rt.state.analysis_tab, AnalysisTab::Moments);
    if has_text(&app_rt, "Retry") {
        click_text(&mut app_rt, "Retry");
        assert!(app_rt.state.retry.active);
        assert!(app_rt.find("retry-badge").is_some());
        let best_uci = app_rt.state.retry.best_uci.clone();
        let from = best_uci[0..2].to_string();
        let to = best_uci[2..4].to_string();
        app_rt.update(move |s: &mut AppUiState, tx| {
            assert!(s.try_board_move(&from, &to, tx));
        });
        app_rt.frame(0.016);
        assert!(app_rt.state.retry.solved);
        assert!(has_text_containing(&app_rt, "Solved!"));
    }

    // 6. Eval chart hover, tooltip, scrub click, and scope filter
    let chart_rect = app_rt
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some("eval-chart-box"))
        .expect("eval-chart-box")
        .rect;
    let cx = chart_rect[0] + chart_rect[2] * 0.5;
    let cy = chart_rect[1] + chart_rect[3] * 0.5;
    app_rt.pointer_move(cx, cy);
    app_rt.frame(0.016);
    assert!(app_rt.state.chart_hover.is_some());
    assert!(app_rt.find("chart-tooltip").is_some());

    click_at(&mut app_rt, cx, cy);
    assert!(app_rt.state.current_ply >= 1);

    click_last_text(&mut app_rt, "You");
    assert_eq!(app_rt.state.eval_scope, EvalScope::User);
    click_text(&mut app_rt, "Opponent");
    assert_eq!(app_rt.state.eval_scope, EvalScope::Opponent);
    click_text(&mut app_rt, "All");
    assert_eq!(app_rt.state.eval_scope, EvalScope::All);

    // 7. Live Stockfish Engine
    if app_rt.state.engine.available {
        click_text(&mut app_rt, "Live Engine");
        assert!(app_rt.state.live_enabled);
        assert!(pump_until(&mut app_rt, Duration::from_secs(5), |s| {
            s.live_update
                .as_ref()
                .is_some_and(|u| u.depth >= 1 && !u.lines.is_empty())
        }));
        click_text(&mut app_rt, "Live: On");
        assert!(!app_rt.state.live_enabled);
    }

    // 8. Back to Library button
    click_label(&mut app_rt, "Back to Library");
    assert_eq!(app_rt.state.view, View::Library);
}

#[test]
fn e2e_hub_accounts_and_settings() {
    let (backend, _rt, mut app_rt) = new_runtime();

    // 1. Hub: navigate and click an opening in Opening Matrix -> filters Library
    click_key(&mut app_rt, "nav-Hub");
    assert_eq!(app_rt.state.view, View::Hub);
    assert!(has_text(&app_rt, "Analytics Hub"));
    assert!(has_text(&app_rt, "Phase Breakdown"));
    assert!(has_text(&app_rt, "Accuracy Trend"));
    assert!(has_text(&app_rt, "Opening Matrix"));

    let op_key = app_rt
        .elements()
        .into_iter()
        .find_map(|e| {
            e.key
                .as_deref()
                .filter(|k| k.starts_with("op-"))
                .map(str::to_string)
        });
    if let Some(key) = op_key {
        click_key(&mut app_rt, &key);
        assert_eq!(app_rt.state.view, View::Library);
        assert!(!app_rt.state.filter_eco.text.is_empty());
        click_text(&mut app_rt, "Clear");
    }

    // 2. Accounts: platform toggle, account filtering, confirm dialogs, removal
    let acc = accounts_repo::create(&backend.db, AccountPlatform::Lichess, "TestLichessUser")
        .expect("insert test account");
    app_rt.update(|s: &mut AppUiState, _| s.load_accounts_async());
    assert!(pump_until(&mut app_rt, Duration::from_secs(2), |s| {
        s.accounts.iter().any(|a| a.id == acc.id)
    }));
    click_key(&mut app_rt, "nav-Accounts");
    assert_eq!(app_rt.state.view, View::Accounts);
    click_text(&mut app_rt, "Refresh");

    click_text(&mut app_rt, "Lichess");
    assert_eq!(app_rt.state.add_account_platform, "lichess");
    click_text(&mut app_rt, "Chess.com");
    assert_eq!(app_rt.state.add_account_platform, "chesscom");

    click_text(&mut app_rt, "Filter games");
    assert_eq!(app_rt.state.view, View::Library);
    assert_eq!(app_rt.state.settings.active_account_id, Some(acc.id));

    click_key(&mut app_rt, "nav-Accounts");
    click_text(&mut app_rt, "Show all");
    assert_eq!(app_rt.state.settings.active_account_id, None);

    click_text(&mut app_rt, "Clear history");
    assert!(matches!(
        app_rt.state.confirm,
        Some(ConfirmAction::ResetSyncHistory { .. })
    ));
    click_text(&mut app_rt, "Cancel");
    assert!(app_rt.state.confirm.is_none());

    click_text(&mut app_rt, "Remove");
    assert!(matches!(
        app_rt.state.confirm,
        Some(ConfirmAction::RemoveAccount { .. })
    ));
    click_last_text(&mut app_rt, "Remove");
    assert!(pump_until(&mut app_rt, Duration::from_secs(2), |s| {
        s.confirm.is_none() && !s.accounts.iter().any(|a| a.id == acc.id)
    }));

    // 3. Settings: depth, multipv, workers, switches, themes, piece sets, language, profile, reset
    click_key(&mut app_rt, "nav-Settings");
    assert_eq!(app_rt.state.view, View::Settings);

    let depth0 = app_rt.state.settings.analysis_depth;
    click_text(&mut app_rt, "+");
    assert_eq!(app_rt.state.settings.analysis_depth, depth0 + 1);
    click_text(&mut app_rt, "−");
    assert_eq!(app_rt.state.settings.analysis_depth, depth0);

    click_text(&mut app_rt, "2");
    assert_eq!(app_rt.state.settings.multipv, 2);

    let auto_before = app_rt.state.settings.auto_analyze;
    click_label(&mut app_rt, "Auto-analyze");
    assert_ne!(app_rt.state.settings.auto_analyze, auto_before);

    let arrows_before = app_rt.state.settings.show_arrows;
    click_label(&mut app_rt, "Show arrows");
    assert_ne!(app_rt.state.settings.show_arrows, arrows_before);

    click_key(&mut app_rt, "theme-midnight");
    assert_eq!(app_rt.state.settings.board_theme, "midnight");
    click_key(&mut app_rt, "theme-slate");
    assert_eq!(app_rt.state.settings.board_theme, "slate");

    click_key(&mut app_rt, "piece-set-merida");
    assert_eq!(app_rt.state.settings.piece_set, "merida");
    click_key(&mut app_rt, "piece-set-cburnett");
    assert_eq!(app_rt.state.settings.piece_set, "cburnett");

    click_text(&mut app_rt, "Русский");
    assert_eq!(app_rt.state.lang, Lang::Ru);
    assert!(has_text(&app_rt, "Настройки"));
    click_text(&mut app_rt, "English");
    assert_eq!(app_rt.state.lang, Lang::En);

    app_rt.update(|s: &mut AppUiState, _| {
        s.settings_player_edit.replace_text("BobbyFischer");
    });
    app_rt.frame(0.016);
    click_text(&mut app_rt, "Save");
    assert_eq!(app_rt.state.settings.player_username, "BobbyFischer");

    click_text(&mut app_rt, "Re-probe");
    click_text(&mut app_rt, "Reset defaults");
    assert_eq!(app_rt.state.settings.board_theme, "walnut");
    assert_eq!(app_rt.state.settings.analysis_depth, 14);
    assert_eq!(app_rt.state.settings.multipv, 2);
}
