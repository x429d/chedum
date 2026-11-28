use rune::{col, el, row, text, El, ScrollSpec, Tx};
use rune_kit::{
    Button, ButtonVariant, ControlSize, IconButton, IconButtonVariant, Kit, SegmentedControl,
    TextArea, TextInput,
};

use crate::domain::analysis::{CategoryCounts, MoveCategory, MoveEvaluation};
use crate::domain::game::{Color as GameColor, UserColor};
use crate::ui::board::{board_orientation, render_board, render_board_controls, render_eval_bar};
use crate::ui::charts::{render_accuracy_ring, render_eval_chart_card};
use crate::ui::chess_model::{
    format_clock, format_date, format_duration, format_eval, group_moves,
};
use crate::ui::icons;
use crate::ui::i18n::{analysis_progress_label, t_category, t_coach, t_outcome, t_time_class};
use crate::ui::state::{AnalysisTab, AppUiState, View};
use crate::ui::theme::{
    category_color, rgba, ty_body, ty_body_bold, ty_caption, ty_mono, ty_title, ACCENT,
    ACCENT_BRIGHT, ACCENT_SOFT, BORDER, BORDER_STRONG, CARD, CARD_RAISED, DIM,
    FULLSCREEN_BACKDROP, HOVER, LOSS_FG, MUTED, TEXT, TRACK_BG, WIN_FG,
};
use crate::ui::views::{card, card_title, outcome_pill, pill, subcard};

pub fn render(s: &AppUiState, k: &Kit) -> El {
    let Some(detail) = &s.game_detail else {
        return render_empty_state(s, k);
    };

    if s.fullscreen_board {
        return render_fullscreen(s, k, detail);
    }

    let game_id = detail.game.id;
    let is_analyzing_this = s.analyzing_game_id == Some(game_id);
    let fav = detail.game.is_favorite;

    let players = format!(
        "{}{}  vs  {}{}",
        detail.game.white_username,
        detail.game.white_elo.map(|e| format!(" ({e})")).unwrap_or_default(),
        detail.game.black_username,
        detail.game.black_elo.map(|e| format!(" ({e})")).unwrap_or_default(),
    );
    let meta = format!(
        "{}{} · {} · {}",
        detail
            .game
            .eco
            .as_deref()
            .map(|e| format!("{e} "))
            .unwrap_or_default(),
        detail.game.opening_name.as_deref().unwrap_or("—"),
        t_time_class(s.lang, detail.game.time_class),
        format_date(detail.game.played_at, s.lang.code())
    );
    let outcome_lbl = t_outcome(s.lang, &detail.game.result, detail.game.user_color);
    let user_outcome = detail.game.user_result();

    let header = row()
        .key("studio-header")
        .w_full()
        .justify_between()
        .items_center()
        .gap(12.0)
        .child(
            row()
                .gap(10.0)
                .items_center()
                .shrink()
                .child(
                    IconButton::new(&icons::ARROW_LEFT)
                        .variant(IconButtonVariant::Neutral)
                        .control_size(ControlSize::Regular)
                        .label(s.t("Back to Library", "В библиотеку"))
                        .on_press(|st: &mut AppUiState| st.view = View::Library)
                        .build(k),
                )
                .child(
                    col()
                        .gap(2.0)
                        .shrink()
                        .child(
                            row()
                                .gap(8.0)
                                .items_center()
                                .child(text(players).font(ty_body_bold()).color(TEXT).truncate())
                                .child(outcome_pill(&detail.game.result, user_outcome, outcome_lbl)),
                        )
                        .child(text(meta).font(ty_caption()).color(MUTED).truncate()),
                ),
        )
        .child(
            row()
                .gap(6.0)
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
                        st.toggle_favorite_async(game_id, !fav);
                    })
                    .build(k)
                    .opacity(if fav { 1.0 } else { 0.45 }),
                )
                .child(
                    Button::new("PGN")
                        .variant(ButtonVariant::Outline)
                        .control_size(ControlSize::Regular)
                        .icon(&icons::DOWNLOAD)
                        .on_press_tx(move |st: &mut AppUiState, tx: &mut Tx| {
                            st.export_pgn_dialog(vec![game_id], tx);
                        })
                        .build(k),
                )
                .child(
                    Button::new(if s.live_enabled {
                        s.t("Live: On", "Live: Вкл")
                    } else {
                        s.t("Live Engine", "Live-анализ")
                    })
                    .variant(if s.live_enabled {
                        ButtonVariant::Contrast
                    } else {
                        ButtonVariant::Outline
                    })
                    .control_size(ControlSize::Regular)
                    .icon(&icons::CPU)
                    .disabled(!s.engine.available)
                    .on_press(|st: &mut AppUiState| st.toggle_live_analysis())
                    .build(k),
                )
                .child(if is_analyzing_this {
                    Button::new(s.t("Stop", "Стоп"))
                        .variant(ButtonVariant::Danger)
                        .control_size(ControlSize::Regular)
                        .icon(&icons::SQUARE_STOP)
                        .on_press(|st: &mut AppUiState| st.stop_single_analysis())
                        .build(k)
                } else {
                    Button::new(if detail.analysis.is_some() {
                        s.t("Re-analyze", "Переанализ")
                    } else {
                        s.t("Analyze Game", "Разобрать")
                    })
                    .variant(ButtonVariant::Contrast)
                    .control_size(ControlSize::Regular)
                    .icon(&icons::SPARKLES)
                    .disabled(!s.engine.available || s.analyzing_game_id.is_some())
                    .on_press(move |st: &mut AppUiState| st.analyze_game_async(game_id))
                    .build(k)
                }),
        );

    let progress_banner = is_analyzing_this.then(|| render_progress_banner(s));

    let orient = board_orientation(s);
    let top_is_white = orient == GameColor::Black;
    let board_px = 448.0;
    let left_col = col()
        .w(board_px + 28.0)
        .gap(8.0)
        .child(player_bar(s, detail, top_is_white))
        .child(
            row()
                .gap(8.0)
                .items_center()
                .child(render_eval_bar(s, board_px))
                .child(render_board(s, board_px)),
        )
        .child(player_bar(s, detail, !top_is_white))
        .child(render_board_controls(s, k))
        .children(render_variation_banner(s, k))
        .children(render_preview_banner(s, k))
        .children(render_live_panel(s, k));

    let km_count = detail
        .moves
        .iter()
        .filter(|m| m.is_key_moment)
        .count();
    let tab_idx = match s.analysis_tab {
        AnalysisTab::Report => 0,
        AnalysisTab::Moves => 1,
        AnalysisTab::Moments => 2,
    };
    let moments_tab = if km_count > 0 {
        format!("{} ({km_count})", s.t("Moments", "Моменты"))
    } else {
        s.t("Moments", "Моменты").to_string()
    };
    let tab_labels = [
        s.t("Report", "Отчёт").to_string(),
        s.t("Moves & Coach", "Ходы и разбор").to_string(),
        moments_tab,
    ];

    let tab_body = match s.analysis_tab {
        AnalysisTab::Report => render_report_tab(s, k, detail),
        AnalysisTab::Moves => render_moves_tab(s, k, detail),
        AnalysisTab::Moments => render_moments_tab(s, k, detail),
    };

    let right_col = col()
        .grow(1.0)
        .min_w(380.0)
        .h(board_px + 124.0)
        .min_h(480.0)
        .gap(10.0)
        .child(
            row()
                .w_full()
                .justify_between()
                .items_center()
                .child(
                    SegmentedControl::new(&tab_labels, Some(tab_idx))
                        .fit()
                        .as_tabs()
                        .on_pick(|st: &mut AppUiState, idx, _| {
                            st.analysis_tab = match idx {
                                0 => AnalysisTab::Report,
                                1 => AnalysisTab::Moves,
                                _ => AnalysisTab::Moments,
                            };
                        })
                        .build(k),
                )
                .children(
                    (!s.undo_stack.is_empty() || !s.redo_stack.is_empty()).then(|| {
                        row()
                            .gap(4.0)
                            .child(
                                IconButton::new(&icons::UNDO_2)
                                    .variant(IconButtonVariant::Ghost)
                                    .label(s.t("Undo (Cmd+Z)", "Назад (Cmd+Z)"))
                                    .disabled(s.undo_stack.is_empty())
                                    .on_press(|st: &mut AppUiState| {
                                        st.undo_board();
                                    })
                                    .build(k),
                            )
                            .child(
                                IconButton::new(&icons::REDO_2)
                                    .variant(IconButtonVariant::Ghost)
                                    .label(s.t("Redo (Cmd+Shift+Z)", "Вперёд (Cmd+Shift+Z)"))
                                    .disabled(s.redo_stack.is_empty())
                                    .on_press(|st: &mut AppUiState| {
                                        st.redo_board();
                                    })
                                    .build(k),
                            )
                    }),
                ),
        )
        .child(tab_body.grow(1.0).min_h(0.0));

    let workspace = col()
        .key("studio-scroll")
        .grow(1.0)
        .min_h(0.0)
        .w_full()
        .padding(20.0)
        .gap(14.0)
        .scroll(ScrollSpec::default())
        .child(
            col()
                .w_full()
                .max_w(1340.0)
                .gap(12.0)
                .child(header)
                .children(progress_banner)
                .child(
                    row()
                        .w_full()
                        .gap(18.0)
                        .items_start()
                        .child(left_col)
                        .child(right_col),
                )
                .child(render_eval_chart_card(s, k)),
        );

    k.scroll_bar(workspace)
}

fn render_empty_state(s: &AppUiState, k: &Kit) -> El {
    col()
        .key("studio-empty")
        .grow(1.0)
        .w_full()
        .center()
        .gap(12.0)
        .padding(32.0)
        .child(icons::el(&icons::COMPASS, 36.0, ACCENT))
        .child(
            text(s.t("Analysis Studio", "Студия разбора"))
                .font(ty_title())
                .color(TEXT),
        )
        .child(
            text(s.t(
                "Pick any game from your Library to inspect moves, eval curves, and coach insights.",
                "Выберите партию в библиотеке для разбора ходов, графика оценки и подсказок тренера.",
            ))
            .font(ty_body())
            .color(MUTED),
        )
        .child(
            row()
                .gap(10.0)
                .child(
                    Button::new(s.t("Go to Library", "Открыть библиотеку"))
                        .variant(ButtonVariant::Contrast)
                        .control_size(ControlSize::Regular)
                        .icon(&icons::LIBRARY)
                        .on_press(|st: &mut AppUiState| st.view = View::Library)
                        .build(k),
                )
                .children(s.library_games.first().map(|g| {
                    let gid = g.id;
                    Button::new(s.t("Open latest game", "Открыть последнюю"))
                        .variant(ButtonVariant::Outline)
                        .control_size(ControlSize::Regular)
                        .on_press(move |st: &mut AppUiState| st.open_game(gid))
                        .build(k)
                })),
        )
}

fn render_fullscreen(
    s: &AppUiState,
    k: &Kit,
    detail: &crate::domain::game::GameDetail,
) -> El {
    let orient = board_orientation(s);
    let top_is_white = orient == GameColor::Black;
    let board_px = 620.0;

    col()
        .key("studio-fullscreen")
        .grow(1.0)
        .w_full()
        .h_full()
        .fill(FULLSCREEN_BACKDROP)
        .padding(16.0)
        .center()
        .gap(8.0)
        .child(
            row()
                .w(board_px + 28.0)
                .justify_between()
                .items_center()
                .child(player_bar(s, detail, top_is_white))
                .child(
                    Button::new(s.t("Exit Fullscreen (Esc)", "Выйти (Esc)"))
                        .variant(ButtonVariant::Outline)
                        .control_size(ControlSize::Regular)
                        .icon(&icons::MINIMIZE_2)
                        .on_press(|st: &mut AppUiState| st.fullscreen_board = false)
                        .build(k),
                ),
        )
        .child(
            row()
                .gap(10.0)
                .items_center()
                .child(render_eval_bar(s, board_px))
                .child(render_board(s, board_px)),
        )
        .child(el().w(board_px + 28.0).child(player_bar(s, detail, !top_is_white)))
        .child(el().w(board_px + 28.0).child(render_board_controls(s, k)))
}

fn render_progress_banner(s: &AppUiState) -> El {
    let (label, pct) = match &s.analyzing_progress {
        Some(p) => {
            let pct = if p.total > 0 {
                (p.ply as f32 / p.total as f32).clamp(0.03, 1.0)
            } else {
                0.08
            };
            (analysis_progress_label(s.lang, p), pct)
        }
        None => (
            s.t("Starting Stockfish analysis…", "Запуск анализа Stockfish…")
                .to_string(),
            0.05,
        ),
    };

    card()
        .fill(CARD_RAISED)
        .px(14.0)
        .py(10.0)
        .gap(6.0)
        .child(
            row()
                .w_full()
                .justify_between()
                .child(text(label).font(ty_caption()).color(ACCENT_BRIGHT))
                .child(
                    text(format!("{:.0}%", pct * 100.0))
                        .font(ty_mono(11.5, 600.0))
                        .color(TEXT),
                ),
        )
        .child(
            el().w_full()
                .h(5.0)
                .radius(2.5)
                .fill(TRACK_BG)
                .clip_rounded(2.5)
                .child(el().w_frac(pct).h_full().radius(2.5).fill(ACCENT)),
        )
}

fn player_bar(s: &AppUiState, detail: &crate::domain::game::GameDetail, white_side: bool) -> El {
    let name = if white_side {
        &detail.game.white_username
    } else {
        &detail.game.black_username
    };
    let elo = if white_side {
        detail.game.white_elo
    } else {
        detail.game.black_elo
    };
    let is_turn = (s.side_to_move_color() == GameColor::White) == white_side;
    let is_user = matches!(
        (white_side, detail.game.user_color),
        (true, UserColor::White) | (false, UserColor::Black)
    );
    let clock_str = detail
        .moves
        .iter()
        .take(s.current_ply)
        .rev()
        .find(|m| (m.player_color == GameColor::White) == white_side)
        .and_then(|m| m.clock_remaining_sec)
        .map(|sec| format_clock(Some(sec)))
        .unwrap_or_default();

    row()
        .w_full()
        .px(10.0)
        .py(6.0)
        .radius(8.0)
        .fill(CARD)
        .border(1.0, if is_turn { BORDER_STRONG } else { BORDER })
        .justify_between()
        .items_center()
        .child(
            row()
                .gap(8.0)
                .items_center()
                .child(
                    el().size(11.0, 11.0)
                        .radius(3.0)
                        .fill(if white_side { TEXT } else { TRACK_BG })
                        .border(1.0, BORDER_STRONG),
                )
                .child(text(name.clone()).font(ty_body_bold()).color(TEXT))
                .children(
                    elo.map(|e| text(format!("({e})")).font(ty_mono(11.5, 400.0)).color(MUTED)),
                )
                .children(is_user.then(|| pill(s.t("You", "Вы"), ACCENT_SOFT, BORDER, ACCENT_BRIGHT))),
        )
        .child(
            row()
                .gap(8.0)
                .items_center()
                .children((!clock_str.is_empty()).then(|| {
                    text(clock_str).font(ty_mono(12.5, 600.0)).color(TEXT)
                }))
                .children(is_turn.then(|| el().size(7.0, 7.0).radius(3.5).fill(WIN_FG))),
        )
}

fn render_variation_banner(s: &AppUiState, k: &Kit) -> Option<El> {
    s.variation_base_ply?;
    let line = s
        .variation_moves
        .iter()
        .map(|m| m.san.as_str())
        .collect::<Vec<_>>()
        .join(" ");
    Some(
        card()
            .fill(ACCENT_SOFT)
            .border(1.0, ACCENT)
            .px(12.0)
            .py(8.0)
            .child(
                row()
                    .w_full()
                    .justify_between()
                    .items_center()
                    .gap(8.0)
                    .child(
                        col()
                            .shrink()
                            .gap(2.0)
                            .child(
                                text(s.t("Exploring variation", "Свой вариант"))
                                    .font(ty_caption())
                                    .color(ACCENT_BRIGHT),
                            )
                            .child(
                                text(line)
                                    .font(ty_mono(12.0, 500.0))
                                    .color(TEXT)
                                    .wrap()
                                    .w_full(),
                            ),
                    )
                    .child(
                        Button::new(s.t("Main line", "К партии"))
                            .variant(ButtonVariant::Outline)
                            .control_size(ControlSize::Regular)
                            .on_press(|st: &mut AppUiState| st.exit_variation())
                            .build(k),
                    ),
            ),
    )
}

fn render_preview_banner(s: &AppUiState, k: &Kit) -> Option<El> {
    if !s.preview.active {
        return None;
    }
    let line = s.preview.san_moves.join(" ");
    Some(
        card()
            .fill(CARD_RAISED)
            .border(1.0, ACCENT)
            .px(12.0)
            .py(8.0)
            .child(
                row()
                    .w_full()
                    .justify_between()
                    .items_center()
                    .gap(8.0)
                    .child(
                        col()
                            .shrink()
                            .gap(2.0)
                            .child(
                                text(format!(
                                    "{} ({}/{})",
                                    s.preview.title,
                                    s.preview.step,
                                    s.preview.san_moves.len()
                                ))
                                .font(ty_caption())
                                .color(ACCENT_BRIGHT),
                            )
                            .child(
                                text(line)
                                    .font(ty_mono(12.0, 500.0))
                                    .color(TEXT)
                                    .wrap()
                                    .w_full(),
                            ),
                    )
                    .child(
                        Button::new(s.t("Stop", "Стоп"))
                            .variant(ButtonVariant::Ghost)
                            .control_size(ControlSize::Regular)
                            .on_press(|st: &mut AppUiState| st.stop_preview())
                            .build(k),
                    ),
            ),
    )
}

fn render_live_panel(s: &AppUiState, k: &Kit) -> Option<El> {
    if !s.live_enabled {
        return None;
    }
    let depth_txt = s
        .live_update
        .as_ref()
        .map(|u| format!("depth {}", u.depth))
        .unwrap_or_else(|| s.t("thinking…", "расчёт…").to_string());

    let lines = s
        .live_update
        .as_ref()
        .map(|u| u.lines.as_slice())
        .unwrap_or(&[]);

    Some(
        card()
            .padding(12.0)
            .gap(6.0)
            .child(
                row()
                    .w_full()
                    .justify_between()
                    .items_center()
                    .child(
                        row()
                            .gap(6.0)
                            .items_center()
                            .child(icons::el(&icons::CPU, 14.0, ACCENT_BRIGHT))
                            .child(
                                text(s.t("Live Stockfish", "Живой движок"))
                                    .font(ty_body_bold())
                                    .color(TEXT),
                            ),
                    )
                    .child(
                        text(depth_txt)
                            .font(ty_mono(11.5, 500.0))
                            .color(ACCENT_BRIGHT),
                    ),
            )
            .children(lines.iter().map(|line| {
                let eval = format_eval(line.cp, line.mate);
                let san_preview = line
                    .san_moves
                    .iter()
                    .take(6)
                    .cloned()
                    .collect::<Vec<_>>()
                    .join(" ");
                let ucis = line.uci_moves.clone();
                let title = format!("PV{}: {eval}", line.rank);
                row()
                    .w_full()
                    .px(8.0)
                    .py(5.0)
                    .radius(6.0)
                    .fill(CARD_RAISED)
                    .items_center()
                    .justify_between()
                    .gap(8.0)
                    .child(
                        row()
                            .gap(8.0)
                            .items_center()
                            .shrink()
                            .child(text(eval).font(ty_mono(12.0, 600.0)).color(ACCENT_BRIGHT))
                            .child(
                                text(san_preview)
                                    .font(ty_mono(11.5, 400.0))
                                    .color(TEXT)
                                    .truncate(),
                            ),
                    )
                    .child(
                        Button::new(s.t("Play", "Показ"))
                            .variant(ButtonVariant::Ghost)
                            .control_size(ControlSize::Small)
                            .on_press_tx(move |st: &mut AppUiState, tx: &mut Tx| {
                                let base_ply = st.current_ply;
                                st.start_preview_line(base_ply, title.clone(), ucis.clone(), tx);
                            })
                            .build(k),
                    )
            })),
    )
}

fn render_report_tab(
    s: &AppUiState,
    k: &Kit,
    detail: &crate::domain::game::GameDetail,
) -> El {
    let mut inner = col().w_full().gap(12.0);

    if let Some(analysis) = &detail.analysis {
        let rings = card().child(
            row()
                .w_full()
                .justify_around()
                .items_center()
                .gap(12.0)
                .child(render_accuracy_ring(
                    analysis.white_accuracy,
                    s.t("White Accuracy", "Точность белых"),
                    84.0,
                ))
                .child(
                    col()
                        .items_center()
                        .gap(4.0)
                        .child(
                            text(format!(
                                "ACPL {} / {}",
                                analysis
                                    .white_acpl
                                    .map(|v| format!("{v:.1}"))
                                    .unwrap_or_else(|| "—".into()),
                                analysis
                                    .black_acpl
                                    .map(|v| format!("{v:.1}"))
                                    .unwrap_or_else(|| "—".into()),
                            ))
                            .font(ty_mono(12.0, 500.0))
                            .color(MUTED),
                        )
                        .children(
                            analysis
                                .white_perf_elo
                                .zip(analysis.black_perf_elo)
                                .map(|(we, be)| {
                                    text(format!("Perf Elo ~{we} / ~{be}"))
                                        .font(ty_caption())
                                        .color(ACCENT_BRIGHT)
                                }),
                        )
                        .child(
                            text(format!("{} · depth {}", analysis.engine_name, analysis.depth))
                                .font(ty_caption())
                                .color(DIM),
                        ),
                )
                .child(render_accuracy_ring(
                    analysis.black_accuracy,
                    s.t("Black Accuracy", "Точность чёрных"),
                    84.0,
                )),
        );

        let counts = render_counts_table(s, &analysis.counts);
        let paragraphs = s.game_summary_paragraphs();
        let summary_card = (!paragraphs.is_empty()).then(|| {
            card()
                .child(card_title(s.t("Coach Summary", "Вердикт тренера"), None))
                .children(
                    paragraphs
                        .into_iter()
                        .map(|p| text(p).font(ty_body()).color(TEXT).wrap().w_full()),
                )
        });

        inner = inner.child(rings).child(counts).children(summary_card);
    } else {
        inner = inner.child(
            card().child(
                col()
                    .padding(16.0)
                    .items_center()
                    .gap(8.0)
                    .child(icons::el(&icons::SPARKLES, 24.0, ACCENT))
                    .child(
                        text(s.t("Not analyzed yet", "Партия ещё не разобрана"))
                            .font(ty_body_bold())
                            .color(TEXT),
                    )
                    .child(
                        text(s.t(
                            "Run Stockfish analysis above to unlock accuracy scores, key moments, and coach feedback.",
                            "Запустите анализ Stockfish сверху, чтобы получить точность, ключевые моменты и отчёт тренера.",
                        ))
                        .font(ty_body())
                        .color(MUTED)
                        .wrap()
                        .w_full(),
                    ),
            ),
        );
    }

    let notes_card = card()
        .child(
            row()
                .w_full()
                .justify_between()
                .items_center()
                .child(card_title(s.t("Game Notes", "Заметки к партии"), None))
                .child(
                    Button::new(s.t("Save", "Сохранить"))
                        .variant(ButtonVariant::Outline)
                        .control_size(ControlSize::Small)
                        .on_press(|st: &mut AppUiState| st.save_notes_now())
                        .build(k),
                ),
        )
        .child(
            TextArea::new(&s.notes_edit)
                .placeholder(s.t(
                    "Write your thoughts, opening ideas, or takeaways…",
                    "Запишите выводы, дебютные идеи или заметки по партии…",
                ))
                .width(None)
                .rows(4)
                .on_edit(|st: &mut AppUiState| &mut st.notes_edit)
                .on_change(|st: &mut AppUiState, tx: &mut Tx| {
                    st.pending_notes_save_at = Some(st.clock + 0.7);
                    tx.wake_after(std::time::Duration::from_millis(750));
                })
                .build(k),
        );

    inner = inner.child(notes_card);
    let vp = col()
        .key("report-tab-scroll")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .scroll(ScrollSpec::default())
        .child(inner);
    k.scroll_bar(vp)
}

fn render_counts_table(s: &AppUiState, counts: &CategoryCounts) -> El {
    let cats = [
        MoveCategory::Brilliant,
        MoveCategory::Great,
        MoveCategory::Best,
        MoveCategory::Excellent,
        MoveCategory::Good,
        MoveCategory::Book,
        MoveCategory::Inaccuracy,
        MoveCategory::Mistake,
        MoveCategory::Miss,
        MoveCategory::Blunder,
        MoveCategory::Forced,
    ];

    let rows = cats.into_iter().filter_map(|cat| {
        let w = counts.get(GameColor::White, cat);
        let b = counts.get(GameColor::Black, cat);
        if w == 0 && b == 0 {
            return None;
        }
        let col = category_color(cat);
        Some(
            row()
                .w_full()
                .px(8.0)
                .py(5.0)
                .radius(6.0)
                .fill(CARD_RAISED)
                .items_center()
                .justify_between()
                .child(
                    row()
                        .gap(8.0)
                        .items_center()
                        .child(icons::el(icons::category_icon(cat), 13.0, col))
                        .child(text(t_category(s.lang, cat)).font(ty_body()).color(TEXT)),
                )
                .child(
                    row()
                        .gap(20.0)
                        .child(
                            el().w(34.0)
                                .items_end()
                                .child(text(w.to_string()).font(ty_mono(12.5, 600.0)).color(TEXT)),
                        )
                        .child(
                            el().w(34.0)
                                .items_end()
                                .child(text(b.to_string()).font(ty_mono(12.5, 600.0)).color(MUTED)),
                        ),
                ),
        )
    });

    card()
        .child(
            row()
                .w_full()
                .justify_between()
                .items_center()
                .child(card_title(s.t("Move Quality", "Качество ходов"), None))
                .child(
                    row()
                        .gap(20.0)
                        .child(el().w(34.0).items_end().child(text("W").font(ty_caption()).color(DIM)))
                        .child(el().w(34.0).items_end().child(text("B").font(ty_caption()).color(DIM))),
                ),
        )
        .child(col().w_full().gap(4.0).children(rows))
}

fn render_moves_tab(
    s: &AppUiState,
    k: &Kit,
    detail: &crate::domain::game::GameDetail,
) -> El {
    let pairs = group_moves(&detail.moves);
    let move_rows = col().w_full().gap(2.0).children(pairs.into_iter().map(|pair| {
        row()
            .w_full()
            .gap(6.0)
            .items_center()
            .child(
                el().w(32.0).child(
                    text(format!("{}.", pair.number))
                        .font(ty_mono(11.5, 500.0))
                        .color(DIM),
                ),
            )
            .child(move_cell(s, pair.white).grow(1.0))
            .child(move_cell(s, pair.black).grow(1.0))
    }));

    let move_scroll = k.scroll_bar(
        col()
            .key("moves-list-scroll")
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .padding(10.0)
            .fill(CARD)
            .radius(10.0)
            .border(1.0, BORDER)
            .scroll(ScrollSpec::default())
            .child(move_rows),
    );

    let coach_card = render_selected_move_coach(s, k);

    col()
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .gap(10.0)
        .child(move_scroll)
        .children(coach_card)
}

fn move_cell(s: &AppUiState, mv: Option<&MoveEvaluation>) -> El {
    let Some(m) = mv else {
        return el().h(26.0);
    };
    let active = s.current_ply == m.ply as usize && s.variation_base_ply.is_none();
    let ply = m.ply as usize;
    let cat_col = category_color(m.classification);
    let show_dot =
        m.classification != MoveCategory::Good && m.classification != MoveCategory::Excellent;
    let eval_txt = format_eval(m.eval_cp, m.eval_mate);

    row()
        .key(format!("mv-{}", m.ply))
        .h(27.0)
        .px(8.0)
        .radius(6.0)
        .fill(if active { ACCENT_SOFT } else { rgba(0, 0, 0, 0) })
        .border(1.0, if active { ACCENT } else { rgba(0, 0, 0, 0) })
        .hover_fill(if active { ACCENT_SOFT } else { HOVER })
        .justify_between()
        .items_center()
        .gap(6.0)
        .on_press(move |st: &mut AppUiState| st.jump_to_ply(ply))
        .child(
            row()
                .gap(5.0)
                .items_center()
                .children(show_dot.then(|| el().size(7.0, 7.0).radius(3.5).fill(cat_col)))
                .child(
                    text(m.played_san.clone())
                        .font(ty_mono(12.5, if active { 700.0 } else { 500.0 }))
                        .color(if active { ACCENT_BRIGHT } else { TEXT }),
                ),
        )
        .child(text(eval_txt).font(ty_mono(10.5, 400.0)).color(MUTED))
}

fn render_selected_move_coach(s: &AppUiState, k: &Kit) -> Option<El> {
    let mv = s.active_move()?;
    let col = category_color(mv.classification);
    let move_num = (mv.ply + 1) / 2;
    let prefix = if mv.player_color == GameColor::White {
        "."
    } else {
        "…"
    };
    let coach_line = mv
        .explanation_tag
        .as_deref()
        .and_then(|tag| {
            let params = mv.explanation_params.as_ref()?;
            t_coach(s.lang, tag, params)
        })
        .or_else(|| mv.explanation_text.clone());

    let meta = [
        mv.best_san
            .as_deref()
            .filter(|b| *b != mv.played_san)
            .map(|b| format!("{} {b}", s.t("Best:", "Лучший:"))),
        mv.time_spent_sec
            .map(|t| format!("⏱ {}", format_duration(Some(t)))),
        (mv.win_prob_loss > 1.0).then(|| format!("−{:.1}% win%", mv.win_prob_loss)),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join("  ·  ");

    let pv = mv
        .pv_lines
        .first()
        .map(|l| l.uci_moves.clone())
        .unwrap_or_default();
    let best_title = format!("Best: {}", mv.best_san.as_deref().unwrap_or(&mv.played_san));

    Some(
        card()
            .padding(12.0)
            .gap(8.0)
            .child(
                row()
                    .w_full()
                    .justify_between()
                    .items_center()
                    .child(
                        row()
                            .gap(8.0)
                            .items_center()
                            .child(icons::el(icons::category_icon(mv.classification), 15.0, col))
                            .child(
                                text(format!(
                                    "{move_num}{prefix} {} — {}",
                                    mv.played_san,
                                    t_category(s.lang, mv.classification)
                                ))
                                .font(ty_body_bold())
                                .color(TEXT),
                            ),
                    )
                    .children((!pv.is_empty()).then(|| {
                        let base_ply = mv.ply.saturating_sub(1) as usize;
                        Button::new(s.t("Preview best", "Показать линию"))
                            .variant(ButtonVariant::Outline)
                            .control_size(ControlSize::Small)
                            .icon(&icons::PLAY)
                            .on_press_tx(move |st: &mut AppUiState, tx: &mut Tx| {
                                st.start_preview_line(base_ply, best_title.clone(), pv.clone(), tx);
                            })
                            .build(k)
                    })),
            )
            .children((!meta.is_empty()).then(|| {
                text(meta).font(ty_mono(11.5, 500.0)).color(ACCENT_BRIGHT)
            }))
            .children(
                coach_line.map(|line| text(line).font(ty_body()).color(MUTED).wrap().w_full()),
            )
            .child(
                row()
                    .w_full()
                    .gap(6.0)
                    .items_center()
                    .child(
                        TextInput::new(&s.move_comment_edit)
                            .placeholder(s.t("Add comment to this move…", "Комментарий к ходу…"))
                            .width(None)
                            .height(28.0)
                            .on_edit(|st: &mut AppUiState| &mut st.move_comment_edit)
                            .on_submit(|st: &mut AppUiState, _| st.save_move_comment_now())
                            .build(k)
                            .grow(1.0),
                    )
                    .child(
                        Button::new(s.t("Save", "Сохр."))
                            .variant(ButtonVariant::Neutral)
                            .control_size(ControlSize::Regular)
                            .on_press(|st: &mut AppUiState| st.save_move_comment_now())
                            .build(k),
                    ),
            ),
    )
}

fn render_moments_tab(
    s: &AppUiState,
    k: &Kit,
    detail: &crate::domain::game::GameDetail,
) -> El {
    let retry_banner = s.retry.active.then(|| {
        let (status, col_status) = if s.retry.solved {
            (
                s.t("Solved! Best move found:", "Решено! Найден лучший ход:")
                    .to_string(),
                WIN_FG,
            )
        } else if s.retry.revealed {
            (
                s.t("Revealed solution:", "Ответ показан:").to_string(),
                ACCENT_BRIGHT,
            )
        } else if let Some(wrong) = &s.retry.last_wrong_san {
            (
                format!(
                    "{}: {wrong}. {}",
                    s.t("Played", "Сыграно"),
                    s.t(
                        "Try another move on the board!",
                        "Попробуйте другой ход на доске!"
                    )
                ),
                LOSS_FG,
            )
        } else {
            (
                s.t(
                    "Play the best move directly on the chess board.",
                    "Сделайте лучший ход прямо на доске.",
                )
                .to_string(),
                ACCENT_BRIGHT,
            )
        };
        retry_card_body(s, k, &status, col_status)
    });

    let moments: Vec<&MoveEvaluation> = detail.moves.iter().filter(|m| m.is_key_moment).collect();

    let body = if moments.is_empty() {
        card().child(
            col()
                .padding(20.0)
                .items_center()
                .gap(6.0)
                .child(icons::el(&icons::TARGET, 24.0, MUTED))
                .child(
                    text(s.t("No key moments flagged", "Ключевые моменты не выделены"))
                        .font(ty_body_bold())
                        .color(TEXT),
                ),
        )
    } else {
        col()
            .w_full()
            .gap(8.0)
            .children(moments.into_iter().map(|km| render_moment_card(s, k, km)))
    };

    let vp = col()
        .key("moments-tab-scroll")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .gap(10.0)
        .scroll(ScrollSpec::default())
        .children(retry_banner)
        .child(body);
    k.scroll_bar(vp)
}

fn retry_card_body(s: &AppUiState, k: &Kit, status: &str, col_status: rune::Color) -> El {
    card()
        .fill(ACCENT_SOFT)
        .border(1.0, ACCENT)
        .padding(12.0)
        .gap(8.0)
        .child(
            row()
                .w_full()
                .justify_between()
                .items_center()
                .child(
                    row()
                        .gap(6.0)
                        .items_center()
                        .child(icons::el(&icons::TARGET, 15.0, ACCENT_BRIGHT))
                        .child(
                            text(s.t("Interactive Retry", "Тренировка момента"))
                                .font(ty_body_bold())
                                .color(TEXT),
                        ),
                )
                .child(
                    text(format!("{} {}", s.t("Attempts:", "Попытки:"), s.retry.attempts))
                        .font(ty_mono(11.5, 500.0))
                        .color(MUTED),
                ),
        )
        .child(text(status.to_string()).font(ty_body()).color(col_status))
        .children((s.retry.solved || s.retry.revealed).then(|| {
            text(format!("{} {}", s.t("Solution:", "Решение:"), s.retry.best_san))
                .font(ty_mono(13.0, 600.0))
                .color(WIN_FG)
        }))
        .child(
            row()
                .gap(8.0)
                .children((!s.retry.solved && !s.retry.revealed).then(|| {
                    Button::new(s.t("Reveal answer", "Показать ответ"))
                        .variant(ButtonVariant::Outline)
                        .control_size(ControlSize::Regular)
                        .on_press(|st: &mut AppUiState| {
                            st.retry.revealed = true;
                        })
                        .build(k)
                }))
                .child(
                    Button::new(s.t("Close trainer", "Выйти"))
                        .variant(ButtonVariant::Ghost)
                        .control_size(ControlSize::Regular)
                        .on_press(|st: &mut AppUiState| {
                            st.retry.active = false;
                        })
                        .build(k),
                ),
        )
}

fn render_moment_card(s: &AppUiState, k: &Kit, km: &MoveEvaluation) -> El {
    let ply = km.ply as usize;
    let active = s.current_ply == ply;
    let cat_col = category_color(km.classification);
    let moment_clone = km.clone();
    let best_part = km
        .best_san
        .as_deref()
        .map(|b| format!(" → {} {b}", s.t("Best", "Лучше")))
        .unwrap_or_default();
    let reason = km
        .explanation_tag
        .as_deref()
        .and_then(|tag| km.explanation_params.as_ref().and_then(|p| t_coach(s.lang, tag, p)))
        .or_else(|| km.explanation_text.clone());

    subcard()
        .border(1.0, if active { ACCENT } else { BORDER })
        .child(
            row()
                .w_full()
                .justify_between()
                .items_center()
                .gap(8.0)
                .child(
                    row()
                        .gap(8.0)
                        .items_center()
                        .child(icons::el(icons::category_icon(km.classification), 15.0, cat_col))
                        .child(
                            col()
                                .gap(1.0)
                                .child(
                                    text(format!(
                                        "{}{}. {}{}",
                                        (km.ply + 1) / 2,
                                        if km.player_color == GameColor::White {
                                            ""
                                        } else {
                                            "…"
                                        },
                                        km.played_san,
                                        best_part
                                    ))
                                    .font(ty_mono(12.5, 600.0))
                                    .color(TEXT),
                                )
                                .child(
                                    text(format!(
                                        "{} · −{:.1}% win%",
                                        t_category(s.lang, km.classification),
                                        km.win_prob_loss
                                    ))
                                    .font(ty_caption())
                                    .color(cat_col),
                                ),
                        ),
                )
                .child(
                    row()
                        .gap(6.0)
                        .child(
                            Button::new(s.t("Retry", "Решить"))
                                .variant(ButtonVariant::Contrast)
                                .control_size(ControlSize::Small)
                                .icon(&icons::TARGET)
                                .on_press(move |st: &mut AppUiState| {
                                    st.start_retry(&moment_clone);
                                })
                                .build(k),
                        )
                        .child(
                            Button::new(s.t("View", "К ходу"))
                                .variant(ButtonVariant::Outline)
                                .control_size(ControlSize::Small)
                                .on_press(move |st: &mut AppUiState| {
                                    st.jump_to_ply(ply);
                                })
                                .build(k),
                        ),
                ),
        )
        .children(reason.map(|r| text(r).font(ty_caption()).color(MUTED).wrap().w_full()))
}
