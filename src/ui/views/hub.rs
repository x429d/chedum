use rune::{col, el, row, text, El};
use rune_kit::{Button, ButtonVariant, ControlSize, Kit, SegmentedControl, Select, SelectAppearance};

use crate::domain::game::GameSource;
use crate::domain::stats::{ColorRecord, OpeningStat};
use crate::ui::charts::render_accuracy_trend;
use crate::ui::chess_model::format_eval_pawns;
use crate::ui::icons;
use crate::ui::i18n::{plural_games, t_phase};
use crate::ui::state::{AppUiState, OpeningSort, View};
use crate::ui::theme::{
    accuracy_color, phase_color, ty_body, ty_body_bold, ty_caption, ty_mono, ACCENT,
    ACCENT_BRIGHT, ACCENT_SOFT, BORDER, CARD_RAISED, CHESSCOM_BG, DIM, DRAW_FG, HOVER, LICHESS_BG,
    LICHESS_GREEN, LOSS_FG, MUTED, TEXT, TRACK_BG, WIN_FG,
};
use crate::ui::views::{card, card_title, kpi_box, page_header, pill, scroll_page, subcard};

pub fn render(s: &AppUiState, k: &Kit, layer: &mut Vec<El>) -> El {
    let mut acc_options = vec![s.t("All accounts", "Все аккаунты").to_string()];
    for acc in &s.accounts {
        acc_options.push(format!("{} ({})", acc.username, acc.platform.as_str()));
    }
    let current_acc_label = s
        .settings
        .active_account_id
        .and_then(|id| s.accounts.iter().find(|a| a.id == id))
        .map(|a| format!("{} ({})", a.username, a.platform.as_str()))
        .unwrap_or_else(|| s.t("All accounts", "Все аккаунты").to_string());

    let account_select = Select::new("hub-account", &acc_options)
        .current(Some(&current_acc_label))
        .appearance(SelectAppearance::Field)
        .width(220.0)
        .open(s.open_select == Some("hub-account"))
        .on_toggle(|st: &mut AppUiState| {
            st.open_select = if st.open_select == Some("hub-account") {
                None
            } else {
                Some("hub-account")
            };
        })
        .on_close(|st: &mut AppUiState| st.open_select = None)
        .on_choose(|st: &mut AppUiState, chosen, _| {
            st.open_select = None;
            let picked = st
                .accounts
                .iter()
                .find(|a| format!("{} ({})", a.username, a.platform.as_str()) == chosen)
                .map(|a| a.id);
            st.set_active_account(picked);
        })
        .build(k, layer);

    let header = page_header(
        s.t("Analytics Hub", "Центр аналитики"),
        s.t(
            "Aggregate performance, opening pricing, phase accuracy, and time habits.",
            "Сводная статистика, ценность дебютов, точность по стадиям и контроль времени.",
        ),
        Some(
            row()
                .gap(8.0)
                .items_center()
                .child(account_select)
                .child(
                    Button::new(s.t("Refresh", "Обновить"))
                        .variant(ButtonVariant::Outline)
                        .control_size(ControlSize::Regular)
                        .icon(&icons::REFRESH_CW)
                        .on_press(|st: &mut AppUiState| st.load_hub_async())
                        .build(k),
                ),
        ),
    );

    let Some(stats) = &s.hub_stats else {
        let empty = card().child(
            col()
                .padding(24.0)
                .items_center()
                .gap(8.0)
                .child(icons::el(&icons::BAR_CHART_3, 28.0, MUTED))
                .child(
                    text(if s.hub_loading {
                        s.t("Loading analytics…", "Загрузка статистики…")
                    } else {
                        s.t("No games available yet", "Пока нет партий")
                    })
                    .font(ty_body_bold())
                    .color(TEXT),
                ),
        );
        return scroll_page(
            k,
            "hub-scroll",
            col().w_full().max_w(1240.0).gap(16.0).child(header).child(empty),
        );
    };

    let config_banner = stats.config.as_ref().and_then(|cfg| {
        if cfg.upgrade_game_ids.is_empty() && cfg.included >= cfg.total {
            return None;
        }
        let upgrade_cnt = cfg.upgrade_game_ids.len();
        let summary = match s.lang {
            crate::ui::i18n::Lang::En => format!(
                "Profile: Stockfish depth {} · MultiPV {} · {}/{} analyses matching current settings",
                cfg.depth, cfg.multipv, cfg.included, cfg.total
            ),
            crate::ui::i18n::Lang::Ru => format!(
                "Профиль: Stockfish глубина {} · MultiPV {} · {}/{} партий в текущих настройках",
                cfg.depth, cfg.multipv, cfg.included, cfg.total
            ),
        };
        Some(
            card().fill(CARD_RAISED).px(14.0).py(10.0).child(
                row()
                    .w_full()
                    .justify_between()
                    .items_center()
                    .gap(12.0)
                    .child(
                        row()
                            .gap(8.0)
                            .items_center()
                            .child(icons::el(&icons::SPARKLES, 15.0, ACCENT_BRIGHT))
                            .child(text(summary).font(ty_caption()).color(TEXT)),
                    )
                    .children((upgrade_cnt > 0).then(|| {
                        Button::new(format!(
                            "{} ({upgrade_cnt})",
                            s.t("Upgrade shallower", "Переанализировать")
                        ))
                        .variant(ButtonVariant::Contrast)
                        .control_size(ControlSize::Regular)
                        .on_press(|st: &mut AppUiState| st.start_hub_reanalyze())
                        .build(k)
                    })),
            ),
        )
    });

    let kpis = &stats.kpis;
    let avg_acc_str = kpis
        .avg_accuracy
        .map(|v| format!("{v:.1}%"))
        .unwrap_or_else(|| "—".to_string());
    let avg_acc_col = kpis.avg_accuracy.map(accuracy_color);
    let acpl_sub = kpis
        .avg_acpl
        .map(|a| format!("ACPL {a:.1} cp"))
        .unwrap_or_else(|| s.t("Needs analyzed games", "Нужен разбор партий").to_string());
    let elo_str = kpis
        .avg_perf_elo
        .map(|e| format!("{e:.0}"))
        .unwrap_or_else(|| "—".to_string());
    let elo_sub = kpis
        .avg_perf_elo_spread
        .map(|sp| format!("±{sp:.0} σ"))
        .unwrap_or_else(|| s.t("Estimated performance", "Оценка перформанса").to_string());

    let kpi_strip = row()
        .w_full()
        .gap(12.0)
        .child(kpi_box(
            s.t("Games", "Партии"),
            &kpis.total_games.to_string(),
            Some(&format!(
                "{}: {}",
                s.t("Analyzed", "Разобрано"),
                kpis.analyzed_games
            )),
            None,
        ))
        .child(kpi_box(
            s.t("Win Rate", "Винрейт"),
            &format!("{:.1}%", kpis.win_rate),
            Some(&format!("{}W · {}D · {}L", kpis.wins, kpis.draws, kpis.losses)),
            Some(WIN_FG),
        ))
        .child(kpi_box(
            s.t("Avg Accuracy", "Средняя точность"),
            &avg_acc_str,
            Some(&acpl_sub),
            avg_acc_col,
        ))
        .child(kpi_box(
            s.t("Perf Elo", "Перформанс Elo"),
            &elo_str,
            Some(&elo_sub),
            Some(ACCENT_BRIGHT),
        ));

    let middle_row = row()
        .w_full()
        .gap(14.0)
        .items_start()
        .child(render_ratings_card(s, stats))
        .child(render_colors_card(s, kpis))
        .child(render_time_card(s, &stats.time));

    let charts_row = row()
        .w_full()
        .gap(14.0)
        .items_start()
        .child(render_phases_card(s, &stats.phases))
        .child(
            card()
                .grow(1.4)
                .child(card_title(
                    s.t("Accuracy Trend", "Динамика точности"),
                    Some(s.t("Recent analyzed games", "Последние разобранные партии")),
                ))
                .child(render_accuracy_trend(&stats.trend, s.lang)),
        );

    let openings_card = render_openings_card(s, k, &stats.openings);

    let content = col()
        .w_full()
        .max_w(1240.0)
        .gap(16.0)
        .child(header)
        .children(config_banner)
        .child(kpi_strip)
        .child(middle_row)
        .child(charts_row)
        .child(openings_card);

    scroll_page(k, "hub-scroll", content)
}

fn render_ratings_card(s: &AppUiState, stats: &crate::domain::stats::HubStats) -> El {
    card()
        .grow(1.0)
        .child(card_title(
            s.t("Platforms & Elo", "Платформы и рейтинг"),
            None,
        ))
        .child(if stats.ratings.is_empty() {
            text(s.t("No platform data", "Нет данных"))
                .font(ty_body())
                .color(MUTED)
        } else {
            col()
                .w_full()
                .gap(8.0)
                .children(stats.ratings.iter().map(|r| {
                    let (bg, fg, label) = match r.platform {
                        GameSource::Chesscom => (CHESSCOM_BG, ACCENT_BRIGHT, "Chess.com"),
                        GameSource::Lichess => (LICHESS_BG, LICHESS_GREEN, "Lichess"),
                        GameSource::Manual => (CARD_RAISED, MUTED, "PGN"),
                    };
                    let title = r
                        .account_username
                        .clone()
                        .unwrap_or_else(|| label.to_string());
                    let elo = r
                        .avg_user_elo
                        .map(|e| format!("{e:.0}"))
                        .unwrap_or_else(|| "—".to_string());
                    let perf = r
                        .perf_elo
                        .map(|e| format!("Perf {e:.0}"))
                        .unwrap_or_else(|| "—".to_string());
                    subcard().child(
                        row()
                            .w_full()
                            .justify_between()
                            .items_center()
                            .child(
                                row()
                                    .gap(8.0)
                                    .items_center()
                                    .child(pill(label, bg, BORDER, fg))
                                    .child(
                                        col()
                                            .gap(1.0)
                                            .child(text(title).font(ty_body_bold()).color(TEXT))
                                            .child(
                                                text(plural_games(s.lang, r.games))
                                                    .font(ty_caption())
                                                    .color(MUTED),
                                            ),
                                    ),
                            )
                            .child(
                                col()
                                    .items_end()
                                    .gap(1.0)
                                    .child(text(elo).font(ty_mono(13.5, 600.0)).color(TEXT))
                                    .child(text(perf).font(ty_caption()).color(ACCENT_BRIGHT)),
                            ),
                    )
                }))
        })
}

fn render_colors_card(s: &AppUiState, kpis: &crate::domain::stats::HubKpis) -> El {
    card()
        .grow(1.0)
        .child(card_title(
            s.t("Results by Color", "Результаты по цвету"),
            None,
        ))
        .child(color_bar_row(s, s.t("White", "Белые"), true, &kpis.white))
        .child(color_bar_row(s, s.t("Black", "Чёрные"), false, &kpis.black))
}

fn color_bar_row(s: &AppUiState, title: &str, white: bool, rec: &ColorRecord) -> El {
    let total = rec.games.max(1) as f32;
    let w_pct = rec.wins as f32 / total;
    let d_pct = rec.draws as f32 / total;
    let l_pct = rec.losses as f32 / total;
    let acc_str = rec
        .accuracy
        .map(|a| format!("{a:.1}%"))
        .unwrap_or_else(|| "—".to_string());

    subcard().child(
        col()
            .w_full()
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
                            .child(
                                el().size(10.0, 10.0)
                                    .radius(2.0)
                                    .fill(if white { TEXT } else { TRACK_BG })
                                    .border(1.0, BORDER),
                            )
                            .child(text(title.to_string()).font(ty_body_bold()).color(TEXT))
                            .child(
                                text(plural_games(s.lang, rec.games))
                                    .font(ty_caption())
                                    .color(MUTED),
                            ),
                    )
                    .child(
                        text(acc_str)
                            .font(ty_mono(12.5, 600.0))
                            .color(rec.accuracy.map(accuracy_color).unwrap_or(MUTED)),
                    ),
            )
            .child(
                row()
                    .w_full()
                    .h(8.0)
                    .radius(4.0)
                    .fill(TRACK_BG)
                    .clip_rounded(4.0)
                    .children((w_pct > 0.0).then(|| el().grow(w_pct).h_full().fill(WIN_FG)))
                    .children((d_pct > 0.0).then(|| el().grow(d_pct).h_full().fill(DRAW_FG)))
                    .children((l_pct > 0.0).then(|| el().grow(l_pct).h_full().fill(LOSS_FG))),
            )
            .child(
                text(format!("{}W · {}D · {}L", rec.wins, rec.draws, rec.losses))
                    .font(ty_caption())
                    .color(MUTED),
            ),
    )
}

fn render_time_card(s: &AppUiState, t: &crate::domain::stats::TimeStats) -> El {
    let avg_spent = t
        .avg_time_spent
        .map(|v| format!("{v:.1}s"))
        .unwrap_or_else(|| "—".to_string());
    let pressure_acc = t
        .pressure_accuracy
        .map(|v| format!("{v:.1}%"))
        .unwrap_or_else(|| "—".to_string());

    card()
        .grow(1.0)
        .child(card_title(
            s.t("Time Management", "Контроль времени"),
            None,
        ))
        .child(time_stat_line(
            s.t("Avg move time", "Среднее время хода"),
            &avg_spent,
            TEXT,
        ))
        .child(time_stat_line(
            s.t("Pressure accuracy", "Точность в цейтноте"),
            &pressure_acc,
            t.pressure_accuracy.map(accuracy_color).unwrap_or(MUTED),
        ))
        .child(time_stat_line(
            s.t("Time-trouble moves", "Ходов в цейтноте"),
            &t.time_trouble_moves.to_string(),
            DRAW_FG,
        ))
        .child(time_stat_line(
            s.t("Impulsive errors", "Поспешных ошибок"),
            &t.impulsive_errors.to_string(),
            LOSS_FG,
        ))
        .child(time_stat_line(
            s.t("Overthink moves", "Долгих раздумий"),
            &t.overthink_moves.to_string(),
            MUTED,
        ))
}

fn time_stat_line(label: &str, value: &str, color: rune::Color) -> El {
    row()
        .w_full()
        .justify_between()
        .items_center()
        .py(3.0)
        .child(text(label.to_string()).font(ty_body()).color(MUTED))
        .child(text(value.to_string()).font(ty_mono(13.0, 600.0)).color(color))
}

fn render_phases_card(s: &AppUiState, phases: &[crate::domain::stats::PhaseStat]) -> El {
    card()
        .grow(1.0)
        .child(card_title(
            s.t("Phase Breakdown", "Точность по стадиям"),
            Some(s.t(
                "Identify where your accuracy drops most.",
                "Показывает, в какой стадии вы теряете больше точности.",
            )),
        ))
        .child(col().w_full().gap(10.0).children(phases.iter().map(|ps| {
            let pct = ps.accuracy.unwrap_or(0.0).clamp(0.0, 100.0) as f32;
            let bar_col = phase_color(ps.phase);
            let acc_txt = ps
                .accuracy
                .map(|a| format!("{a:.1}%"))
                .unwrap_or_else(|| "—".to_string());
            col()
                .w_full()
                .gap(4.0)
                .child(
                    row()
                        .w_full()
                        .justify_between()
                        .child(text(t_phase(s.lang, ps.phase)).font(ty_body_bold()).color(TEXT))
                        .child(
                            text(format!("{acc_txt} · {} moves", ps.moves))
                                .font(ty_mono(12.0, 500.0))
                                .color(ps.accuracy.map(accuracy_color).unwrap_or(MUTED)),
                        ),
                )
                .child(
                    el().w_full()
                        .h(8.0)
                        .radius(4.0)
                        .fill(TRACK_BG)
                        .clip_rounded(4.0)
                        .child(
                            el().w_frac((pct / 100.0).max(0.02))
                                .h_full()
                                .radius(4.0)
                                .fill(bar_col),
                        ),
                )
        })))
}

fn render_openings_card(s: &AppUiState, k: &Kit, openings: &[OpeningStat]) -> El {
    let sort_idx = match s.opening_sort {
        OpeningSort::Games => 0,
        OpeningSort::Price => 1,
        OpeningSort::Accuracy => 2,
        OpeningSort::WinRate => 3,
    };
    let sort_labels = [
        s.t("Games", "Партии"),
        s.t("Cost", "Цена"),
        s.t("Accuracy", "Точность"),
        s.t("Win %", "Винрейт"),
    ];

    let mut sorted: Vec<&OpeningStat> = openings.iter().collect();
    sorted.sort_by(|a, b| {
        let ord = match s.opening_sort {
            OpeningSort::Games => a.games.cmp(&b.games),
            OpeningSort::Price => a.price.total_cmp(&b.price),
            OpeningSort::Accuracy => a.accuracy.unwrap_or(-1.0).total_cmp(&b.accuracy.unwrap_or(-1.0)),
            OpeningSort::WinRate => a.win_rate.total_cmp(&b.win_rate),
        };
        if s.opening_sort_desc {
            ord.reverse()
        } else {
            ord
        }
    });

    card()
        .child(
            row()
                .w_full()
                .justify_between()
                .items_center()
                .gap(12.0)
                .child(card_title(
                    s.t("Opening Matrix", "Матрица дебютов"),
                    Some(s.t(
                        "Click any opening to filter your Library. Accuracy shows once 5+ games are analyzed.",
                        "Нажмите на дебют для фильтрации библиотеки. Точность достоверна от 5 партий.",
                    )),
                ))
                .child(
                    row()
                        .gap(6.0)
                        .items_center()
                        .child(
                            SegmentedControl::new(&sort_labels, Some(sort_idx))
                                .fit()
                                .on_pick(|st: &mut AppUiState, idx, _| {
                                    let picked = match idx {
                                        0 => OpeningSort::Games,
                                        1 => OpeningSort::Price,
                                        2 => OpeningSort::Accuracy,
                                        _ => OpeningSort::WinRate,
                                    };
                                    if st.opening_sort == picked {
                                        st.opening_sort_desc = !st.opening_sort_desc;
                                    } else {
                                        st.opening_sort = picked;
                                        st.opening_sort_desc = true;
                                    }
                                })
                                .build(k),
                        ),
                ),
        )
        .child(if sorted.is_empty() {
            text(s.t("No openings recorded yet", "Дебюты не найдены"))
                .font(ty_body())
                .color(MUTED)
        } else {
            col()
                .w_full()
                .gap(6.0)
                .children(sorted.into_iter().take(24).map(|op| {
                    let eco = op.eco.clone();
                    let acc_txt = if op.reliable {
                        op.accuracy
                            .map(|a| format!("{a:.1}%"))
                            .unwrap_or_else(|| "—".to_string())
                    } else {
                        op.accuracy
                            .map(|a| format!("{a:.1}%*"))
                            .unwrap_or_else(|| "—".to_string())
                    };
                    let exit_txt = format_eval_pawns(op.exit_eval);
                    row()
                        .key(format!("op-{}-{}", op.eco, op.name))
                        .w_full()
                        .px(12.0)
                        .py(9.0)
                        .radius(8.0)
                        .fill(CARD_RAISED)
                        .border(1.0, BORDER)
                        .items_center()
                        .justify_between()
                        .gap(10.0)
                        .hover_fill(HOVER)
                        .on_press(move |st: &mut AppUiState| {
                            st.filter_eco.replace_text(&eco);
                            st.page = 0;
                            st.view = View::Library;
                            st.load_games_async();
                        })
                        .child(
                            row()
                                .grow(1.0)
                                .shrink()
                                .gap(10.0)
                                .items_center()
                                .child(pill(&op.eco, ACCENT_SOFT, BORDER, ACCENT_BRIGHT))
                                .child(
                                    text(op.name.clone())
                                        .font(ty_body_bold())
                                        .color(TEXT)
                                        .truncate(),
                                ),
                        )
                        .child(
                            row()
                                .gap(16.0)
                                .items_center()
                                .child(
                                    text(format!("{}W · {}D · {}L", op.wins, op.draws, op.losses))
                                        .font(ty_mono(11.5, 400.0))
                                        .color(MUTED),
                                )
                                .child(
                                    text(format!("{:.0}%", op.win_rate))
                                        .font(ty_mono(12.0, 600.0))
                                        .color(WIN_FG),
                                )
                                .child(
                                    text(format!("exit {exit_txt}"))
                                        .font(ty_mono(11.5, 400.0))
                                        .color(DIM),
                                )
                                .child(
                                    text(format!("−{:.1}", op.price))
                                        .font(ty_mono(11.5, 500.0))
                                        .color(ACCENT),
                                )
                                .child(
                                    el().min_w(58.0).items_end().child(
                                        text(acc_txt)
                                            .font(ty_mono(12.5, 600.0))
                                            .color(
                                                op.accuracy
                                                    .filter(|_| op.reliable)
                                                    .map(accuracy_color)
                                                    .unwrap_or(MUTED),
                                            ),
                                    ),
                                ),
                        )
                }))
        })
}
