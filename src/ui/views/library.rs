use rune::{col, el, row, text, El, ScrollSpec, Tx};
use rune_kit::{
    Button, ButtonVariant, Checkbox, ControlSize, Dialog, IconButton, IconButtonVariant, Kit,
    Select, SelectAppearance, TextArea, TextInput,
};

use crate::domain::game::{GameListItem, GameSource, UserColor};
use crate::ui::chess_model::format_date;
use crate::ui::icons;
use crate::ui::i18n::{plural_games, t_outcome, t_time_class};
use crate::ui::state::{AppUiState, ConfirmAction};
use crate::ui::theme::{
    accuracy_color, rgba, ty_body, ty_body_bold, ty_caption, ty_mono, ACCENT, ACCENT_BRIGHT,
    ACCENT_SOFT, BORDER, CARD_RAISED, CHESSCOM_BG, DANGER, DIM, HOVER, LICHESS_BG, LICHESS_GREEN,
    MUTED, TEXT, TRACK_BG, WIN_FG,
};
use crate::ui::views::{card, kpi_box, outcome_pill, page_header, pill};

pub fn render(s: &AppUiState, k: &Kit, layer: &mut Vec<El>) -> El {
    let header_actions = row()
        .gap(8.0)
        .items_center()
        .children((!s.accounts.is_empty()).then(|| {
            Button::new(if s.sync_panel_open {
                s.t("Hide Sync", "Скрыть синк")
            } else {
                s.t("Quick Sync", "Синхронизация")
            })
            .variant(ButtonVariant::Outline)
            .control_size(ControlSize::Regular)
            .icon(&icons::REFRESH_CW)
            .on_press(|st: &mut AppUiState| {
                st.sync_panel_open = !st.sync_panel_open;
            })
            .build(k)
        }))
        .child(
            Button::new(s.t("Paste PGN", "Вставить PGN"))
                .variant(ButtonVariant::Neutral)
                .control_size(ControlSize::Regular)
                .icon(&icons::PLUS)
                .on_press(|st: &mut AppUiState| {
                    st.import_modal_open = true;
                })
                .build(k),
        )
        .child(
            Button::new(s.t("Open PGN…", "Открыть PGN…"))
                .variant(ButtonVariant::Contrast)
                .control_size(ControlSize::Regular)
                .icon(&icons::UPLOAD)
                .on_press_tx(|st: &mut AppUiState, tx: &mut Tx| {
                    st.open_import_files_dialog(tx);
                })
                .build(k),
        );

    let header = page_header(
        s.t("Game Library", "Библиотека партий"),
        s.t(
            "Filter, batch-analyze with Stockfish, import or export PGNs, and open any game in the Studio.",
            "Фильтруйте, запускайте пакетный разбор Stockfish, импортируйте PGN и открывайте партии в студии.",
        ),
        Some(header_actions),
    );

    let stats_strip = row()
        .w_full()
        .gap(12.0)
        .child(kpi_box(
            s.t("Matching", "Найдено"),
            &s.library_total.to_string(),
            None,
            None,
        ))
        .child(kpi_box(
            s.t("Analyzed", "Разобрано"),
            &s.library_analyzed.to_string(),
            None,
            Some(WIN_FG),
        ))
        .child(kpi_box(
            s.t("Favorites", "Избранное"),
            &s.library_favorites.to_string(),
            None,
            Some(ACCENT_BRIGHT),
        ))
        .child(kpi_box(
            s.t("Queue", "Очередь"),
            &s.pending_ids.len().to_string(),
            Some(&format!("{} pos", s.pending_positions)),
            None,
        ));

    let sync_panel = (s.sync_panel_open && !s.accounts.is_empty())
        .then(|| render_sync_panel(s, k, layer));

    let queue_panel = (s.batch.active || !s.pending_ids.is_empty())
        .then(|| render_analysis_queue(s, k));

    let filters = render_filters(s, k, layer);

    let selection_bar = (!s.selected_ids.is_empty()).then(|| render_selection_bar(s, k));

    let table = render_games_table(s, k);

    let pagination = render_pagination(s, k);

    build_import_dialog(s, k, layer);

    let scroll = col()
        .key("library-scroll")
        .grow(1.0)
        .min_w(0.0)
        .min_h(0.0)
        .w_full()
        .padding(24.0)
        .gap(14.0)
        .scroll(ScrollSpec::default())
        .child(
            col()
                .w_full()
                .max_w(1300.0)
                .gap(14.0)
                .child(header)
                .child(stats_strip)
                .children(sync_panel)
                .children(queue_panel)
                .child(filters)
                .children(selection_bar)
                .child(table)
                .child(pagination),
        );

    k.scroll_bar(scroll)
}

fn render_sync_panel(s: &AppUiState, k: &Kit, layer: &mut Vec<El>) -> El {
    let acc_labels: Vec<String> = s
        .accounts
        .iter()
        .map(|a| format!("{} ({})", a.username, a.platform.as_str()))
        .collect();
    let current = s
        .sync_quick_account_id
        .and_then(|id| s.accounts.iter().find(|a| a.id == id))
        .or_else(|| s.accounts.first())
        .map(|a| format!("{} ({})", a.username, a.platform.as_str()));

    card().key("sync-panel").fill(CARD_RAISED).px(14.0).py(12.0).child(
        row()
            .w_full()
            .justify_between()
            .items_center()
            .gap(10.0)
            .child(
                row()
                    .gap(10.0)
                    .items_center()
                    .child(
                        Select::new("lib-sync-acc", &acc_labels)
                            .current(current.as_deref())
                            .appearance(SelectAppearance::Field)
                            .width(220.0)
                            .open(s.open_select == Some("lib-sync-acc"))
                            .on_toggle(|st: &mut AppUiState| {
                                st.open_select = if st.open_select == Some("lib-sync-acc") {
                                    None
                                } else {
                                    Some("lib-sync-acc")
                                };
                            })
                            .on_close(|st: &mut AppUiState| st.open_select = None)
                            .on_choose(|st: &mut AppUiState, chosen, _| {
                                st.open_select = None;
                                st.sync_quick_account_id = st
                                    .accounts
                                    .iter()
                                    .find(|a| {
                                        format!("{} ({})", a.username, a.platform.as_str()) == chosen
                                    })
                                    .map(|a| a.id);
                            })
                            .build(k, layer),
                    )
                    .child(
                        text(if s.is_syncing {
                            s.sync_label.clone()
                        } else {
                            s.t("Fetch recent games from profile", "Загрузить свежие партии")
                                .to_string()
                        })
                        .font(ty_caption())
                        .color(MUTED),
                    ),
            )
            .child(
                row()
                    .gap(6.0)
                    .items_center()
                    .children(if s.is_syncing {
                        Some(
                            Button::new(s.t("Cancel", "Остановить"))
                                .variant(ButtonVariant::Danger)
                                .control_size(ControlSize::Regular)
                                .on_press(|st: &mut AppUiState| st.cancel_sync())
                                .build(k),
                        )
                    } else {
                        let target_id = s
                            .sync_quick_account_id
                            .or_else(|| s.accounts.first().map(|a| a.id));
                        target_id.map(|id| {
                            Button::new(s.t("Sync now", "Синхронизировать"))
                                .variant(ButtonVariant::Contrast)
                                .control_size(ControlSize::Regular)
                                .icon(&icons::REFRESH_CW)
                                .on_press(move |st: &mut AppUiState| {
                                    st.sync_account_async(id, false);
                                })
                                .build(k)
                        })
                    }),
            ),
    )
}

fn render_analysis_queue(s: &AppUiState, k: &Kit) -> El {
    let (pct, subtitle) = if s.batch.active {
        let total = s.batch.total_games.max(1);
        let pct = (s.batch.done_games as f32 / total as f32).clamp(0.02, 1.0);
        let eta = s.batch_eta_label();
        let elapsed = s.batch_elapsed_label();
        let sub = format!(
            "{}/{} · {} · {}{}",
            s.batch.done_games,
            s.batch.total_games,
            s.batch.current_label,
            elapsed,
            if eta.is_empty() {
                String::new()
            } else {
                format!(" · ETA {eta}")
            }
        );
        (pct, sub)
    } else {
        let mut msg = format!(
            "{} · {} positions queued",
            plural_games(s.lang, s.pending_ids.len() as u32),
            s.pending_positions
        );
        if s.pending_excluded > 0 {
            msg.push_str(&format!(
                " ({} skipped after 3 failures)",
                s.pending_excluded
            ));
        }
        (0.0, msg)
    };

    card()
        .key("queue-panel")
        .fill(CARD_RAISED)
        .px(14.0)
        .py(12.0)
        .gap(8.0)
        .child(
            row()
                .w_full()
                .justify_between()
                .items_center()
                .gap(10.0)
                .child(
                    row()
                        .gap(8.0)
                        .items_center()
                        .child(icons::el(&icons::CPU, 15.0, ACCENT_BRIGHT))
                        .child(
                            col()
                                .gap(2.0)
                                .child(
                                    text(if s.batch.active {
                                        s.t("Stockfish Queue Running", "Пакетный анализ Stockfish")
                                    } else {
                                        s.t("Pending Stockfish Queue", "Очередь анализа Stockfish")
                                    })
                                    .font(ty_body_bold())
                                    .color(TEXT),
                                )
                                .child(text(subtitle).font(ty_caption()).color(MUTED)),
                        ),
                )
                .child(if s.batch.active {
                    Button::new(if s.batch.stopping {
                        s.t("Stopping…", "Остановка…")
                    } else {
                        s.t("Stop queue", "Остановить")
                    })
                    .variant(ButtonVariant::Danger)
                    .control_size(ControlSize::Regular)
                    .icon(&icons::SQUARE_STOP)
                    .disabled(s.batch.stopping)
                    .on_press(|st: &mut AppUiState| st.stop_batch_analysis())
                    .build(k)
                } else {
                    Button::new(format!(
                        "{} ({})",
                        s.t("Analyze all pending", "Разобрать все"),
                        s.pending_ids.len()
                    ))
                    .variant(ButtonVariant::Contrast)
                    .control_size(ControlSize::Regular)
                    .icon(&icons::PLAY)
                    .disabled(!s.engine.available || s.pending_ids.is_empty())
                    .on_press(|st: &mut AppUiState| {
                        let ids = st.pending_ids.clone();
                        let pos = st.pending_positions;
                        st.start_batch_analysis(ids, pos);
                    })
                    .build(k)
                }),
        )
        .children(s.batch.active.then(|| {
            el().w_full()
                .h(6.0)
                .radius(3.0)
                .fill(TRACK_BG)
                .clip_rounded(3.0)
                .child(el().w_frac(pct).h_full().radius(3.0).fill(ACCENT))
        }))
}

fn render_filters(s: &AppUiState, k: &Kit, layer: &mut Vec<El>) -> El {
    let color_opts = [
        s.t("All colors", "Все цвета").to_string(),
        s.t("White", "Белые").to_string(),
        s.t("Black", "Чёрные").to_string(),
    ];
    let cur_color = match s.filter_color.as_str() {
        "white" => color_opts[1].clone(),
        "black" => color_opts[2].clone(),
        _ => color_opts[0].clone(),
    };

    let res_opts = [
        s.t("All results", "Все исходы").to_string(),
        s.t("Wins", "Победы").to_string(),
        s.t("Draws", "Ничьи").to_string(),
        s.t("Losses", "Поражения").to_string(),
    ];
    let cur_res = match s.filter_result.as_str() {
        "win" => res_opts[1].clone(),
        "draw" => res_opts[2].clone(),
        "loss" => res_opts[3].clone(),
        _ => res_opts[0].clone(),
    };

    let tc_opts = [
        s.t("All speeds", "Все контроли").to_string(),
        s.t("Bullet", "Пуля").to_string(),
        s.t("Blitz", "Блиц").to_string(),
        s.t("Rapid", "Рапид").to_string(),
        s.t("Classical", "Классика").to_string(),
    ];
    let cur_tc = match s.filter_time_class.as_str() {
        "bullet" => tc_opts[1].clone(),
        "blitz" => tc_opts[2].clone(),
        "rapid" => tc_opts[3].clone(),
        "classical" => tc_opts[4].clone(),
        _ => tc_opts[0].clone(),
    };

    let sort_opts = [
        s.t("Newest first", "Сначала новые").to_string(),
        s.t("Oldest first", "Сначала старые").to_string(),
        s.t("Best accuracy", "Точность ↓").to_string(),
        s.t("Lowest accuracy", "Точность ↑").to_string(),
        s.t("Highest Elo", "Рейтинг ↓").to_string(),
    ];
    let cur_sort = match s.filter_sort.as_str() {
        "date_asc" => sort_opts[1].clone(),
        "acc_desc" => sort_opts[2].clone(),
        "acc_asc" => sort_opts[3].clone(),
        "elo_desc" => sort_opts[4].clone(),
        _ => sort_opts[0].clone(),
    };

    let color_opts_c = color_opts.clone();
    let res_opts_c = res_opts.clone();
    let tc_opts_c = tc_opts.clone();
    let sort_opts_c = sort_opts.clone();

    let top_row = row()
        .w_full()
        .gap(8.0)
        .items_center()
        .child(
            TextInput::new(&s.filter_search)
                .placeholder(s.t(
                    "Search player, opening, ECO, notes…",
                    "Поиск по игроку, дебюту, ECO, заметкам…",
                ))
                .leading_icon(&icons::SEARCH)
                .width(None)
                .height(30.0)
                .on_edit(|st: &mut AppUiState| &mut st.filter_search)
                .on_change(|st: &mut AppUiState, tx: &mut Tx| {
                    st.pending_search_at = Some(st.clock + 0.24);
                    tx.wake_after(std::time::Duration::from_millis(260));
                })
                .on_submit(|st: &mut AppUiState, _| {
                    st.pending_search_at = None;
                    st.page = 0;
                    st.load_games_async();
                })
                .build(k)
                .grow(1.0),
        )
        .child(
            Select::new("lib-color", &color_opts)
                .current(Some(&cur_color))
                .appearance(SelectAppearance::Field)
                .width(126.0)
                .open(s.open_select == Some("lib-color"))
                .on_toggle(|st: &mut AppUiState| {
                    st.open_select = if st.open_select == Some("lib-color") {
                        None
                    } else {
                        Some("lib-color")
                    };
                })
                .on_close(|st: &mut AppUiState| st.open_select = None)
                .on_choose(move |st: &mut AppUiState, v, _| {
                    st.open_select = None;
                    st.filter_color = if v == color_opts_c[1] {
                        "white"
                    } else if v == color_opts_c[2] {
                        "black"
                    } else {
                        ""
                    }
                    .to_string();
                    st.page = 0;
                    st.load_games_async();
                })
                .build(k, layer),
        )
        .child(
            Select::new("lib-res", &res_opts)
                .current(Some(&cur_res))
                .appearance(SelectAppearance::Field)
                .width(130.0)
                .open(s.open_select == Some("lib-res"))
                .on_toggle(|st: &mut AppUiState| {
                    st.open_select = if st.open_select == Some("lib-res") {
                        None
                    } else {
                        Some("lib-res")
                    };
                })
                .on_close(|st: &mut AppUiState| st.open_select = None)
                .on_choose(move |st: &mut AppUiState, v, _| {
                    st.open_select = None;
                    st.filter_result = if v == res_opts_c[1] {
                        "win"
                    } else if v == res_opts_c[2] {
                        "draw"
                    } else if v == res_opts_c[3] {
                        "loss"
                    } else {
                        ""
                    }
                    .to_string();
                    st.page = 0;
                    st.load_games_async();
                })
                .build(k, layer),
        )
        .child(
            Select::new("lib-tc", &tc_opts)
                .current(Some(&cur_tc))
                .appearance(SelectAppearance::Field)
                .width(134.0)
                .open(s.open_select == Some("lib-tc"))
                .on_toggle(|st: &mut AppUiState| {
                    st.open_select = if st.open_select == Some("lib-tc") {
                        None
                    } else {
                        Some("lib-tc")
                    };
                })
                .on_close(|st: &mut AppUiState| st.open_select = None)
                .on_choose(move |st: &mut AppUiState, v, _| {
                    st.open_select = None;
                    st.filter_time_class = if v == tc_opts_c[1] {
                        "bullet"
                    } else if v == tc_opts_c[2] {
                        "blitz"
                    } else if v == tc_opts_c[3] {
                        "rapid"
                    } else if v == tc_opts_c[4] {
                        "classical"
                    } else {
                        ""
                    }
                    .to_string();
                    st.page = 0;
                    st.load_games_async();
                })
                .build(k, layer),
        )
        .child(
            Select::new("lib-sort", &sort_opts)
                .current(Some(&cur_sort))
                .appearance(SelectAppearance::Field)
                .width(156.0)
                .open(s.open_select == Some("lib-sort"))
                .on_toggle(|st: &mut AppUiState| {
                    st.open_select = if st.open_select == Some("lib-sort") {
                        None
                    } else {
                        Some("lib-sort")
                    };
                })
                .on_close(|st: &mut AppUiState| st.open_select = None)
                .on_choose(move |st: &mut AppUiState, v, _| {
                    st.open_select = None;
                    st.filter_sort = if v == sort_opts_c[1] {
                        "date_asc"
                    } else if v == sort_opts_c[2] {
                        "acc_desc"
                    } else if v == sort_opts_c[3] {
                        "acc_asc"
                    } else if v == sort_opts_c[4] {
                        "elo_desc"
                    } else {
                        "date_desc"
                    }
                    .to_string();
                    st.page = 0;
                    st.load_games_async();
                })
                .build(k, layer),
        );

    let bottom_row = row()
        .w_full()
        .justify_between()
        .items_center()
        .gap(10.0)
        .child(
            row()
                .gap(8.0)
                .items_center()
                .child(
                    TextInput::new(&s.filter_eco)
                        .placeholder("ECO (C50)")
                        .width(Some(92.0))
                        .height(28.0)
                        .on_edit(|st: &mut AppUiState| &mut st.filter_eco)
                        .on_change(|st: &mut AppUiState, tx: &mut Tx| {
                            st.pending_search_at = Some(st.clock + 0.24);
                            tx.wake_after(std::time::Duration::from_millis(260));
                        })
                        .build(k),
                )
                .child(
                    TextInput::new(&s.filter_date_from)
                        .placeholder(s.t("From YYYY-MM-DD", "С ГГГГ-ММ-ДД"))
                        .width(Some(126.0))
                        .height(28.0)
                        .on_edit(|st: &mut AppUiState| &mut st.filter_date_from)
                        .on_change(|st: &mut AppUiState, tx: &mut Tx| {
                            st.pending_search_at = Some(st.clock + 0.35);
                            tx.wake_after(std::time::Duration::from_millis(360));
                        })
                        .build(k),
                )
                .child(
                    TextInput::new(&s.filter_date_to)
                        .placeholder(s.t("To YYYY-MM-DD", "По ГГГГ-ММ-ДД"))
                        .width(Some(126.0))
                        .height(28.0)
                        .on_edit(|st: &mut AppUiState| &mut st.filter_date_to)
                        .on_change(|st: &mut AppUiState, tx: &mut Tx| {
                            st.pending_search_at = Some(st.clock + 0.35);
                            tx.wake_after(std::time::Duration::from_millis(360));
                        })
                        .build(k),
                )
                .child(
                    Checkbox::new(s.filter_analyzed_only)
                        .label(s.t("Analyzed only", "Только с разбором"))
                        .on_toggle(|st: &mut AppUiState| {
                            st.filter_analyzed_only = !st.filter_analyzed_only;
                            st.page = 0;
                            st.load_games_async();
                        })
                        .build(k),
                )
                .child(
                    Checkbox::new(s.filter_favorites_only)
                        .label(s.t("Favorites", "Избранное"))
                        .on_toggle(|st: &mut AppUiState| {
                            st.filter_favorites_only = !st.filter_favorites_only;
                            st.page = 0;
                            st.load_games_async();
                        })
                        .build(k),
                )
                .child(
                    Checkbox::new(s.filter_has_notes)
                        .label(s.t("With notes", "С заметками"))
                        .on_toggle(|st: &mut AppUiState| {
                            st.filter_has_notes = !st.filter_has_notes;
                            st.page = 0;
                            st.load_games_async();
                        })
                        .build(k),
                ),
        )
        .children(s.has_active_filters().then(|| {
            Button::new(s.t("Clear", "Сбросить"))
                .variant(ButtonVariant::Ghost)
                .control_size(ControlSize::Regular)
                .icon(&icons::X)
                .on_press(|st: &mut AppUiState| st.reset_filters())
                .build(k)
        }));

    card().key("library-filters").px(14.0).py(12.0).gap(10.0).child(top_row).child(bottom_row)
}

fn render_selection_bar(s: &AppUiState, k: &Kit) -> El {
    let count = s.selected_ids.len();
    card()
        .key("selection-bar")
        .fill(ACCENT_SOFT)
        .border(1.0, ACCENT)
        .px(14.0)
        .py(10.0)
        .child(
            row()
                .w_full()
                .justify_between()
                .items_center()
                .child(
                    text(format!(
                        "{}: {count}",
                        s.t("Selected games", "Выбрано партий")
                    ))
                    .font(ty_body_bold())
                    .color(ACCENT_BRIGHT),
                )
                .child(
                    row()
                        .gap(8.0)
                        .items_center()
                        .child(
                            Button::new(s.t("Analyze selected", "Разобрать выбранные"))
                                .variant(ButtonVariant::Contrast)
                                .control_size(ControlSize::Regular)
                                .icon(&icons::SPARKLES)
                                .disabled(s.batch.active || !s.engine.available)
                                .on_press(|st: &mut AppUiState| {
                                    let ids: Vec<i64> = st.selected_ids.iter().copied().collect();
                                    let est = ids.len() as u64 * 40;
                                    st.start_batch_analysis(ids, est);
                                })
                                .build(k),
                        )
                        .child(
                            Button::new(s.t("Export PGN", "Экспорт PGN"))
                                .variant(ButtonVariant::Outline)
                                .control_size(ControlSize::Regular)
                                .icon(&icons::DOWNLOAD)
                                .on_press_tx(|st: &mut AppUiState, tx: &mut Tx| {
                                    let ids: Vec<i64> = st.selected_ids.iter().copied().collect();
                                    st.export_pgn_dialog(ids, tx);
                                })
                                .build(k),
                        )
                        .child(
                            Button::new(s.t("Delete", "Удалить"))
                                .variant(ButtonVariant::Danger)
                                .control_size(ControlSize::Regular)
                                .icon(&icons::TRASH_2)
                                .on_press(|st: &mut AppUiState| {
                                    let ids: Vec<i64> = st.selected_ids.iter().copied().collect();
                                    st.confirm = Some(ConfirmAction::DeleteGames(ids));
                                })
                                .build(k),
                        )
                        .child(
                            Button::new(s.t("Deselect", "Снять выбор"))
                                .variant(ButtonVariant::Ghost)
                                .control_size(ControlSize::Regular)
                                .on_press(|st: &mut AppUiState| st.selected_ids.clear())
                                .build(k),
                        ),
                ),
        )
}

fn render_games_table(s: &AppUiState, k: &Kit) -> El {
    let page_ids: Vec<i64> = s.library_games.iter().map(|g| g.id).collect();
    let all_selected = !page_ids.is_empty() && page_ids.iter().all(|id| s.selected_ids.contains(id));
    let some_selected =
        !all_selected && page_ids.iter().any(|id| s.selected_ids.contains(id));

    let head = row()
        .w_full()
        .px(14.0)
        .py(9.0)
        .fill(CARD_RAISED)
        .border_sides([0.0, 0.0, 1.0, 0.0], BORDER)
        .items_center()
        .gap(10.0)
        .child(
            Checkbox::new(all_selected)
                .indeterminate(some_selected)
                .label(s.t("Select all on page", "Выбрать все"))
                .hide_label()
                .on_toggle(|st: &mut AppUiState| {
                    let ids: Vec<i64> = st.library_games.iter().map(|g| g.id).collect();
                    let all = !ids.is_empty() && ids.iter().all(|id| st.selected_ids.contains(id));
                    if all {
                        for id in ids {
                            st.selected_ids.remove(&id);
                        }
                    } else {
                        st.selected_ids.extend(ids);
                    }
                })
                .build(k),
        )
        .child(
            el().grow(2.1)
                .child(text(s.t("PLAYERS", "ИГРОКИ")).font(ty_caption()).color(DIM)),
        )
        .child(
            el().grow(1.7)
                .child(text(s.t("OPENING", "ДЕБЮТ")).font(ty_caption()).color(DIM)),
        )
        .child(
            el().w(108.0)
                .child(text(s.t("RESULT", "ИСХОД")).font(ty_caption()).color(DIM)),
        )
        .child(
            el().w(118.0).child(
                text(s.t("SPEED · DATE", "ТЕМП · ДАТА"))
                    .font(ty_caption())
                    .color(DIM),
            ),
        )
        .child(
            el().w(124.0)
                .child(text(s.t("ACCURACY", "ТОЧНОСТЬ")).font(ty_caption()).color(DIM)),
        )
        .child(
            el().w(116.0)
                .items_end()
                .child(text(s.t("ACTIONS", "ДЕЙСТВИЯ")).font(ty_caption()).color(DIM)),
        );

    if s.library_games.is_empty() {
        return card().key("games-table").padding(0.0).clip_rounded(12.0).child(head).child(
            col()
                .w_full()
                .padding(32.0)
                .items_center()
                .gap(8.0)
                .child(icons::el(&icons::LIBRARY, 28.0, MUTED))
                .child(
                    text(if s.library_loading {
                        s.t("Loading games…", "Загрузка партий…")
                    } else {
                        s.t("No games match current filters", "Нет партий по заданным фильтрам")
                    })
                    .font(ty_body_bold())
                    .color(TEXT),
                ),
        );
    }

    card()
        .key("games-table")
        .padding(0.0)
        .gap(0.0)
        .clip_rounded(12.0)
        .child(head)
        .children(s.library_games.iter().map(|g| render_game_row(s, k, g)))
}

fn render_game_row(s: &AppUiState, k: &Kit, g: &GameListItem) -> El {
    let gid = g.id;
    let selected = s.selected_ids.contains(&gid);
    let white_elo = g.white_elo.map(|e| format!("({e})")).unwrap_or_default();
    let black_elo = g.black_elo.map(|e| format!("({e})")).unwrap_or_default();

    let source_pill = match g.source {
        GameSource::Chesscom => pill("C", CHESSCOM_BG, BORDER, ACCENT_BRIGHT),
        GameSource::Lichess => pill("L", LICHESS_BG, BORDER, LICHESS_GREEN),
        GameSource::Manual => pill("P", CARD_RAISED, BORDER, MUTED),
    };

    let outcome = user_outcome_opt(g.user_color, &g.result);
    let outcome_lbl = t_outcome(s.lang, &g.result, g.user_color);
    let speed = t_time_class(s.lang, g.time_class);
    let date = format_date(g.played_at, s.lang.code());
    let tc = g.time_control.as_deref().unwrap_or("");

    let acc_cell = if g.has_analysis {
        let acc_val = g.user_accuracy.unwrap_or(0.0);
        let acpl_txt = g
            .user_acpl
            .map(|a| format!("ACPL {a:.0}"))
            .unwrap_or_default();
        let km_txt = g
            .key_moments_count
            .filter(|&c| c > 0)
            .map(|c| format!(" · {c} !?"))
            .unwrap_or_default();
        col()
            .w(124.0)
            .gap(1.0)
            .child(
                text(format!("{acc_val:.1}%"))
                    .font(ty_mono(13.0, 600.0))
                    .color(accuracy_color(acc_val)),
            )
            .child(text(format!("{acpl_txt}{km_txt}")).font(ty_caption()).color(MUTED))
    } else if g.last_analysis_error.is_some() {
        col()
            .w(124.0)
            .gap(1.0)
            .child(text(s.t("Failed", "Ошибка")).font(ty_caption()).color(DANGER))
            .child(
                text(format!("{}x", g.analysis_attempts))
                    .font(ty_caption())
                    .color(DIM),
            )
    } else {
        col().w(124.0).child(
            text(s.t("Unanalyzed", "Не разобрана"))
                .font(ty_caption())
                .color(DIM),
        )
    };

    let fav = g.is_favorite;

    row()
        .key(format!("game-row-{gid}"))
        .w_full()
        .px(14.0)
        .py(10.0)
        .border_sides([0.0, 0.0, 1.0, 0.0], rgba(0x29, 0x31, 0x23, 140))
        .fill(if selected {
            ACCENT_SOFT
        } else {
            rgba(0, 0, 0, 0)
        })
        .items_center()
        .gap(10.0)
        .hover_fill(if selected { ACCENT_SOFT } else { HOVER })
        .child(
            Checkbox::new(selected)
                .label(format!("Select game {gid}"))
                .hide_label()
                .on_toggle(move |st: &mut AppUiState| {
                    if !st.selected_ids.remove(&gid) {
                        st.selected_ids.insert(gid);
                    }
                })
                .build(k),
        )
        .child(
            row()
                .grow(2.1)
                .shrink()
                .gap(8.0)
                .items_center()
                .on_press(move |st: &mut AppUiState| st.open_game(gid))
                .child(source_pill)
                .child(
                    col()
                        .shrink()
                        .gap(1.0)
                        .child(
                            text(format!(
                                "{} {}  vs  {} {}",
                                g.white_username, white_elo, g.black_username, black_elo
                            ))
                            .font(ty_body_bold())
                            .color(TEXT)
                            .truncate(),
                        )
                        .child(
                            text(format!(
                                "{} · {} moves{}",
                                g.result,
                                (g.total_plies + 1) / 2,
                                if g.notes.trim().is_empty() { "" } else { " · 📝" }
                            ))
                            .font(ty_caption())
                            .color(MUTED),
                        ),
                ),
        )
        .child(
            col()
                .grow(1.7)
                .shrink()
                .gap(1.0)
                .on_press(move |st: &mut AppUiState| st.open_game(gid))
                .child(
                    row()
                        .gap(6.0)
                        .items_center()
                        .children(g.eco.as_deref().map(|eco| {
                            text(eco.to_string())
                                .font(ty_mono(11.0, 600.0))
                                .color(ACCENT_BRIGHT)
                        }))
                        .child(
                            text(g.opening_name.as_deref().unwrap_or("—").to_string())
                                .font(ty_body())
                                .color(TEXT)
                                .truncate(),
                        ),
                ),
        )
        .child(
            el().w(108.0)
                .on_press(move |st: &mut AppUiState| st.open_game(gid))
                .child(outcome_pill(&g.result, outcome, outcome_lbl)),
        )
        .child(
            col()
                .w(118.0)
                .gap(1.0)
                .on_press(move |st: &mut AppUiState| st.open_game(gid))
                .child(text(format!("{speed} {tc}")).font(ty_caption()).color(TEXT))
                .child(text(date).font(ty_caption()).color(MUTED)),
        )
        .child(acc_cell.on_press(move |st: &mut AppUiState| st.open_game(gid)))
        .child(
            row()
                .w(116.0)
                .justify_end()
                .gap(2.0)
                .items_center()
                .child(
                    IconButton::new(if fav {
                        &icons::STAR_FILLED
                    } else {
                        &icons::STAR
                    })
                    .variant(IconButtonVariant::Ghost)
                    .control_size(ControlSize::Regular)
                    .label(s.t("Toggle favorite", "Избранное"))
                    .on_press(move |st: &mut AppUiState| {
                        st.toggle_favorite_async(gid, !fav);
                    })
                    .build(k)
                    .opacity(if fav { 1.0 } else { 0.45 }),
                )
                .child(
                    IconButton::new(&icons::SPARKLES)
                        .variant(IconButtonVariant::Ghost)
                        .control_size(ControlSize::Regular)
                        .label(s.t("Analyze with Stockfish", "Разобрать Stockfish"))
                        .disabled(!s.engine.available || s.analyzing_game_id.is_some())
                        .on_press(move |st: &mut AppUiState| {
                            st.analyze_game_async(gid);
                        })
                        .build(k),
                )
                .child(
                    IconButton::new(&icons::COMPASS)
                        .variant(IconButtonVariant::Ghost)
                        .control_size(ControlSize::Regular)
                        .label(s.t("Open in Studio", "Открыть в студии"))
                        .on_press(move |st: &mut AppUiState| st.open_game(gid))
                        .build(k),
                )
                .child(
                    IconButton::new(&icons::TRASH_2)
                        .variant(IconButtonVariant::Ghost)
                        .control_size(ControlSize::Regular)
                        .label(s.t("Delete game", "Удалить партию"))
                        .on_press(move |st: &mut AppUiState| {
                            st.confirm = Some(ConfirmAction::DeleteGames(vec![gid]));
                        })
                        .build(k),
                ),
        )
}

fn render_pagination(s: &AppUiState, k: &Kit) -> El {
    let total_pages = (s.library_total.max(1) + s.page_size - 1) / s.page_size;
    let cur_page = s.page + 1;
    row()
        .w_full()
        .justify_between()
        .items_center()
        .child(
            text(format!(
                "{} {}",
                s.t("Total:", "Всего:"),
                plural_games(s.lang, s.library_total)
            ))
            .font(ty_caption())
            .color(MUTED),
        )
        .child(
            row()
                .gap(8.0)
                .items_center()
                .child(
                    Button::new(s.t("Previous", "Назад"))
                        .variant(ButtonVariant::Outline)
                        .control_size(ControlSize::Regular)
                        .icon(&icons::CHEVRON_LEFT)
                        .disabled(s.page == 0)
                        .on_press(|st: &mut AppUiState| {
                            if st.page > 0 {
                                st.page -= 1;
                                st.load_games_async();
                            }
                        })
                        .build(k),
                )
                .child(
                    text(format!("{cur_page} / {total_pages}"))
                        .font(ty_mono(12.0, 500.0))
                        .color(TEXT),
                )
                .child(
                    Button::new(s.t("Next", "Вперёд"))
                        .variant(ButtonVariant::Outline)
                        .control_size(ControlSize::Regular)
                        .disabled(cur_page >= total_pages)
                        .on_press(move |st: &mut AppUiState| {
                            if st.page + 1 < total_pages {
                                st.page += 1;
                                st.load_games_async();
                            }
                        })
                        .build(k),
                ),
        )
}

fn build_import_dialog(s: &AppUiState, k: &Kit, layer: &mut Vec<El>) {
    let body = col()
        .padding(16.0)
        .gap(12.0)
        .child(
            TextArea::new(&s.import_pgn_edit)
                .placeholder(s.t(
                    "Paste one or more PGN games here…",
                    "Вставьте одну или несколько партий в формате PGN…",
                ))
                .width(None)
                .rows(10)
                .on_edit(|st: &mut AppUiState| &mut st.import_pgn_edit)
                .build(k),
        )
        .child(
            row()
                .w_full()
                .justify_between()
                .items_center()
                .child(
                    Button::new(s.t("Import files…", "Выбрать файлы…"))
                        .variant(ButtonVariant::Outline)
                        .control_size(ControlSize::Regular)
                        .icon(&icons::UPLOAD)
                        .on_press_tx(|st: &mut AppUiState, tx: &mut Tx| {
                            st.open_import_files_dialog(tx);
                        })
                        .build(k),
                )
                .child(
                    row()
                        .gap(8.0)
                        .child(
                            Button::new(s.t("Cancel", "Отмена"))
                                .variant(ButtonVariant::Ghost)
                                .control_size(ControlSize::Regular)
                                .on_press(|st: &mut AppUiState| {
                                    st.import_modal_open = false;
                                })
                                .build(k),
                        )
                        .child(
                            Button::new(s.t("Import PGN", "Импортировать"))
                                .variant(ButtonVariant::Contrast)
                                .control_size(ControlSize::Regular)
                                .disabled(s.import_pgn_edit.text.trim().is_empty())
                                .on_press(|st: &mut AppUiState| {
                                    st.import_pgn_text_async();
                                })
                                .build(k),
                        ),
                ),
        );

    Dialog::new("import-pgn", s.t("Import PGN", "Импорт PGN"))
        .description(s.t(
            "Paste raw PGN text or select .pgn files from disk.",
            "Вставьте текст PGN или выберите файлы .pgn на диске.",
        ))
        .open(s.import_modal_open)
        .width(560.0)
        .fit()
        .on_close(|st: &mut AppUiState| {
            st.import_modal_open = false;
        })
        .child(body)
        .build(k, layer);
}

fn user_outcome_opt(user_color: UserColor, result: &str) -> Option<&'static str> {
    match user_color {
        UserColor::None => None,
        UserColor::White => match result {
            "1-0" => Some("win"),
            "0-1" => Some("loss"),
            "1/2-1/2" => Some("draw"),
            _ => None,
        },
        UserColor::Black => match result {
            "1-0" => Some("loss"),
            "0-1" => Some("win"),
            "1/2-1/2" => Some("draw"),
            _ => None,
        },
    }
}
