use rune::{col, el, row, text, El, SurfaceFit, Tx};
use rune_kit::{Button, ButtonVariant, ControlSize, Kit, SegmentedControl, Switch, TextInput};
use shakmaty::Role;

use crate::domain::game::Color as GameColor;
use crate::domain::stats::AppSettings;
use crate::ui::icons;
use crate::ui::pieces::PIECE_SETS;
use crate::ui::state::{AppUiState, ToastKind, View};
use crate::ui::theme::{
    board_palette, ty_body, ty_body_bold, ty_caption, ty_mono, ACCENT, ACCENT_BRIGHT,
    ACCENT_SOFT, BORDER, BORDER_STRONG, CARD_RAISED, DANGER, DANGER_FG, ENGINE_ONLINE, HOVER,
    INPUT_BG, MUTED, TEXT,
};
use crate::ui::views::{card, card_title, page_header, scroll_page, section_label, subcard};

pub fn render(s: &AppUiState, k: &Kit) -> El {
    let header = page_header(
        s.t("Settings", "Настройки"),
        s.t(
            "Configure Stockfish depth, interface language, board appearance, and diagnostics.",
            "Настройте глубину Stockfish, язык интерфейса, оформление доски и диагностику.",
        ),
        Some(
            Button::new(s.t("Reset defaults", "Сбросить настройки"))
                .variant(ButtonVariant::Outline)
                .control_size(ControlSize::Regular)
                .on_press(|st: &mut AppUiState| {
                    st.settings = AppSettings::default();
                    st.settings_player_edit.replace_text("");
                    st.save_settings();
                })
                .build(k),
        ),
    );

    let left_col = col()
        .grow(1.0)
        .min_w(360.0)
        .gap(14.0)
        .child(render_language_card(s, k))
        .child(render_analysis_card(s, k))
        .child(render_engine_card(s, k))
        .child(render_profile_card(s, k));

    let right_col = col()
        .grow(1.0)
        .min_w(360.0)
        .gap(14.0)
        .child(render_board_theme_card(s, k))
        .child(render_piece_set_card(s, k))
        .child(render_diagnostics_card(s, k));

    let content = col()
        .w_full()
        .max_w(1200.0)
        .gap(16.0)
        .child(header)
        .child(
            row()
                .w_full()
                .gap(16.0)
                .items_start()
                .child(left_col)
                .child(right_col),
        );

    scroll_page(k, "settings-scroll", content)
}

fn render_language_card(s: &AppUiState, k: &Kit) -> El {
    let lang_idx = if s.settings.language == "ru" { 1 } else { 0 };
    card().child(
        row()
            .w_full()
            .justify_between()
            .items_center()
            .gap(12.0)
            .child(card_title(
                s.t("Interface Language", "Язык интерфейса"),
                Some(s.t(
                    "Applies to labels, move classifications, and coach summaries.",
                    "Применяется ко всем подписям, классификации ходов и отчёту тренера.",
                )),
            ))
            .child(
                SegmentedControl::new(&["English", "Русский"], Some(lang_idx))
                    .fit()
                    .on_pick(|st: &mut AppUiState, idx, _| {
                        st.settings.language = if idx == 1 { "ru" } else { "en" }.to_string();
                        st.save_settings();
                    })
                    .build(k),
            ),
    )
}

fn render_analysis_card(s: &AppUiState, k: &Kit) -> El {
    let depth = s.settings.analysis_depth;
    let multipv = s.settings.multipv;
    let threads = s.settings.analysis_threads;
    let max_workers = s
        .app_info
        .as_ref()
        .map_or(8, |info| info.max_analysis_workers.max(2));

    let multipv_idx = match multipv {
        1 => 0,
        3 => 2,
        _ => 1,
    };

    card()
        .child(card_title(
            s.t("Engine Analysis", "Настройки анализа"),
            Some(s.t(
                "Higher depth increases accuracy classification precision and CPU time.",
                "Большая глубина повышает точность оценки и время расчёта.",
            )),
        ))
        .child(
            subcard().child(
                row()
                    .w_full()
                    .justify_between()
                    .items_center()
                    .child(
                        col()
                            .gap(2.0)
                            .child(
                                text(s.t("Search Depth", "Глубина поиска"))
                                    .font(ty_body_bold())
                                    .color(TEXT),
                            )
                            .child(
                                text(s.t(
                                    "Recommended: 12–16 ply for fast reviews",
                                    "Рекомендуется 12–16 полуходов",
                                ))
                                .font(ty_caption())
                                .color(MUTED),
                            ),
                    )
                    .child(
                        row()
                            .gap(6.0)
                            .items_center()
                            .child(
                                Button::new("−")
                                    .variant(ButtonVariant::Outline)
                                    .control_size(ControlSize::Regular)
                                    .disabled(depth <= 6)
                                    .on_press(|st: &mut AppUiState| {
                                        if st.settings.analysis_depth > 6 {
                                            st.settings.analysis_depth -= 1;
                                            st.save_settings();
                                        }
                                    })
                                    .build(k),
                            )
                            .child(
                                el().min_w(44.0)
                                    .h(26.0)
                                    .radius(6.0)
                                    .fill(INPUT_BG)
                                    .border(1.0, BORDER)
                                    .center()
                                    .child(
                                        text(format!("{depth}"))
                                            .font(ty_mono(13.0, 600.0))
                                            .color(ACCENT_BRIGHT),
                                    ),
                            )
                            .child(
                                Button::new("+")
                                    .variant(ButtonVariant::Outline)
                                    .control_size(ControlSize::Regular)
                                    .disabled(depth >= 24)
                                    .on_press(|st: &mut AppUiState| {
                                        if st.settings.analysis_depth < 24 {
                                            st.settings.analysis_depth += 1;
                                            st.save_settings();
                                        }
                                    })
                                    .build(k),
                            ),
                    ),
            ),
        )
        .child(
            subcard().child(
                row()
                    .w_full()
                    .justify_between()
                    .items_center()
                    .child(
                        col()
                            .gap(2.0)
                            .child(
                                text(s.t("Principal Variations (MultiPV)", "Варианты (MultiPV)"))
                                    .font(ty_body_bold())
                                    .color(TEXT),
                            )
                            .child(
                                text(s.t(
                                    "2+ tracks alternatives to identify forced or great moves.",
                                    "2+ позволяет находить единственные и блестящие ходы.",
                                ))
                                .font(ty_caption())
                                .color(MUTED),
                            ),
                    )
                    .child(
                        SegmentedControl::new(&["1", "2", "3"], Some(multipv_idx))
                            .fit()
                            .on_pick(|st: &mut AppUiState, idx, _| {
                                st.settings.multipv = (idx as u32) + 1;
                                st.save_settings();
                            })
                            .build(k),
                    ),
            ),
        )
        .child(
            subcard().child(
                row()
                    .w_full()
                    .justify_between()
                    .items_center()
                    .child(
                        col()
                            .gap(2.0)
                            .child(
                                text(s.t("Worker Threads", "Потоки воркеров"))
                                    .font(ty_body_bold())
                                    .color(TEXT),
                            )
                            .child(
                                text(format!(
                                    "{} (max {max_workers})",
                                    if threads == 0 {
                                        s.t("Auto", "Авто")
                                    } else {
                                        s.t("Manual", "Вручную")
                                    }
                                ))
                                .font(ty_caption())
                                .color(MUTED),
                            ),
                    )
                    .child(
                        row()
                            .gap(4.0)
                            .items_center()
                            .child(worker_btn(k, s.t("Auto", "Авто"), 0, threads == 0))
                            .child(worker_btn(k, "1", 1, threads == 1))
                            .child(worker_btn(k, "2", 2, threads == 2))
                            .child(worker_btn(k, "4", 4, threads == 4))
                            .children((max_workers > 4).then(|| {
                                worker_btn(
                                    k,
                                    &max_workers.to_string(),
                                    max_workers,
                                    threads == max_workers,
                                )
                            })),
                    ),
            ),
        )
        .child(
            subcard()
                .child(
                    row()
                        .w_full()
                        .justify_between()
                        .items_center()
                        .child(
                            text(s.t(
                                "Auto-analyze newly imported games",
                                "Автоанализ новых партий",
                            ))
                            .font(ty_body())
                            .color(TEXT),
                        )
                        .child(
                            Switch::new(s.settings.auto_analyze)
                                .label(s.t("Auto-analyze", "Автоанализ"))
                                .hide_label()
                                .flat()
                                .on_toggle(|st: &mut AppUiState| {
                                    st.settings.auto_analyze = !st.settings.auto_analyze;
                                    st.save_settings();
                                })
                                .build(k),
                        ),
                )
                .child(
                    row()
                        .w_full()
                        .justify_between()
                        .items_center()
                        .child(
                            text(s.t(
                                "Auto-resume unfinished queue",
                                "Продолжать очередь при запуске",
                            ))
                            .font(ty_body())
                            .color(TEXT),
                        )
                        .child(
                            Switch::new(s.settings.auto_resume_analysis)
                                .label(s.t("Auto-resume", "Автопродолжение"))
                                .hide_label()
                                .flat()
                                .on_toggle(|st: &mut AppUiState| {
                                    st.settings.auto_resume_analysis =
                                        !st.settings.auto_resume_analysis;
                                    st.save_settings();
                                })
                                .build(k),
                        ),
                ),
        )
}

fn worker_btn(k: &Kit, label: &str, value: u32, active: bool) -> El {
    Button::new(label)
        .variant(if active {
            ButtonVariant::Contrast
        } else {
            ButtonVariant::Outline
        })
        .control_size(ControlSize::Regular)
        .on_press(move |st: &mut AppUiState| {
            st.settings.analysis_threads = value;
            st.save_settings();
        })
        .build(k)
}

fn render_engine_card(s: &AppUiState, k: &Kit) -> El {
    let dot = if s.engine.available {
        ENGINE_ONLINE
    } else {
        DANGER
    };
    card().child(
        row()
            .w_full()
            .justify_between()
            .items_start()
            .gap(12.0)
            .child(
                col()
                    .grow(1.0)
                    .shrink()
                    .gap(4.0)
                    .child(
                        row()
                            .gap(8.0)
                            .items_center()
                            .child(el().size(9.0, 9.0).radius(4.5).fill(dot))
                            .child(
                                text(
                                    s.engine
                                        .name
                                        .clone()
                                        .unwrap_or_else(|| "Stockfish UCI".to_string()),
                                )
                                .font(ty_body_bold())
                                .color(TEXT),
                            ),
                    )
                    .child(
                        text(
                            s.engine
                                .path
                                .clone()
                                .unwrap_or_else(|| s.t("Not located", "Не найден").to_string()),
                        )
                        .font(ty_mono(11.0, 400.0))
                        .color(MUTED)
                        .wrap()
                        .w_full(),
                    )
                    .children(
                        s.engine
                            .error
                            .as_ref()
                            .map(|e| text(e.clone()).font(ty_caption()).color(DANGER_FG)),
                    ),
            )
            .child(
                Button::new(s.t("Re-probe", "Проверить"))
                    .variant(ButtonVariant::Outline)
                    .control_size(ControlSize::Regular)
                    .icon(&icons::REFRESH_CW)
                    .on_press(|st: &mut AppUiState| st.probe_engine_async())
                    .build(k),
            ),
    )
}

fn render_profile_card(s: &AppUiState, k: &Kit) -> El {
    card()
        .child(card_title(
            s.t(
                "Player Profile (Manual PGNs)",
                "Профиль игрока (ручные PGN)",
            ),
            Some(s.t(
                "Used to identify your side in pasted or imported PGN files without a linked account.",
                "Определяет ваш цвет в загруженных вручную PGN-файлах.",
            )),
        ))
        .child(
            row()
                .w_full()
                .gap(8.0)
                .items_center()
                .child(
                    TextInput::new(&s.settings_player_edit)
                        .placeholder(s.t("Your PGN name", "Ваше имя в PGN"))
                        .width(None)
                        .height(32.0)
                        .on_edit(|st: &mut AppUiState| &mut st.settings_player_edit)
                        .on_submit(|st: &mut AppUiState, _| {
                            st.settings.player_username =
                                st.settings_player_edit.text.trim().to_string();
                            st.save_settings();
                        })
                        .build(k)
                        .grow(1.0),
                )
                .child(
                    Button::new(s.t("Save", "Сохранить"))
                        .variant(ButtonVariant::Neutral)
                        .control_size(ControlSize::Large)
                        .on_press(|st: &mut AppUiState| {
                            st.settings.player_username =
                                st.settings_player_edit.text.trim().to_string();
                            st.save_settings();
                        })
                        .build(k),
                ),
        )
        .child(
            row()
                .w_full()
                .justify_between()
                .items_center()
                .child(
                    text(format!(
                        "{}: {}",
                        s.t("Connected accounts", "Подключённых аккаунтов"),
                        s.accounts.len()
                    ))
                    .font(ty_caption())
                    .color(MUTED),
                )
                .child(
                    Button::new(s.t("Manage accounts", "Аккаунты"))
                        .variant(ButtonVariant::Ghost)
                        .control_size(ControlSize::Regular)
                        .on_press(|st: &mut AppUiState| st.view = View::Accounts)
                        .build(k),
                ),
        )
}

fn render_board_theme_card(s: &AppUiState, k: &Kit) -> El {
    let themes = [
        ("walnut", s.t("Walnut Wood", "Орех")),
        ("midnight", s.t("Midnight", "Полночь")),
        ("slate", s.t("Slate", "Сланец")),
    ];

    card()
        .child(card_title(s.t("Board Theme", "Тема доски"), None))
        .child(
            row()
                .w_full()
                .gap(10.0)
                .children(themes.into_iter().map(|(id, name)| {
                    let selected = s.settings.board_theme == id;
                    let pal = board_palette(id);
                    let mut swatch = col()
                        .w(76.0)
                        .h(76.0)
                        .padding(4.0)
                        .radius(6.0)
                        .fill(pal.frame)
                        .border(1.0, pal.border);
                    for r in 0..4u8 {
                        let mut r_el = row().w_full().grow(1.0);
                        for c in 0..4u8 {
                            let sq = if (r + c) % 2 == 0 {
                                pal.sq_light
                            } else {
                                pal.sq_dark
                            };
                            r_el = r_el.child(el().grow(1.0).h_full().fill(sq));
                        }
                        swatch = swatch.child(r_el);
                    }

                    let theme_id = id.to_string();
                    col()
                        .key(format!("theme-{id}"))
                        .grow(1.0)
                        .padding(10.0)
                        .gap(8.0)
                        .items_center()
                        .radius(9.0)
                        .fill(if selected { ACCENT_SOFT } else { CARD_RAISED })
                        .border(1.0, if selected { ACCENT } else { BORDER })
                        .hover_border(BORDER_STRONG)
                        .on_press(move |st: &mut AppUiState| {
                            st.settings.board_theme = theme_id.clone();
                            st.save_settings();
                        })
                        .child(swatch)
                        .child(
                            text(name.to_string())
                                .font(if selected {
                                    ty_body_bold()
                                } else {
                                    ty_caption()
                                })
                                .color(if selected { ACCENT_BRIGHT } else { TEXT }),
                        )
                })),
        )
        .child(
            subcard().child(
                row()
                    .w_full()
                    .justify_between()
                    .items_center()
                    .child(
                        text(s.t(
                            "Show Stockfish arrows on board",
                            "Показывать стрелки движка",
                        ))
                        .font(ty_body())
                        .color(TEXT),
                    )
                    .child(
                        Switch::new(s.settings.show_arrows)
                            .label(s.t("Show arrows", "Стрелки движка"))
                            .hide_label()
                            .flat()
                            .on_toggle(|st: &mut AppUiState| {
                                st.settings.show_arrows = !st.settings.show_arrows;
                                st.save_settings();
                            })
                            .build(k),
                    ),
            ),
        )
}

fn render_piece_set_card(s: &AppUiState, _k: &Kit) -> El {
    let mut rows = col().w_full().gap(8.0);
    for chunk in PIECE_SETS.chunks(2) {
        let mut r = row().w_full().gap(8.0);
        for meta in chunk {
            let selected = s.settings.piece_set == meta.id;
            let set_id = meta.id;
            let preview_pieces = row()
                .gap(4.0)
                .items_center()
                .children(
                    [
                        (GameColor::White, Role::King),
                        (GameColor::White, Role::Knight),
                        (GameColor::Black, Role::Queen),
                    ]
                    .into_iter()
                    .filter_map(|(c, role)| {
                        s.atlas.get(set_id, c, role).map(|img| {
                            el().size(28.0, 28.0)
                                .pixels_fit(img.pixels(), SurfaceFit::Fit)
                        })
                    }),
                );

            let cell = col()
                .key(format!("piece-set-{}", meta.id))
                .grow(1.0)
                .padding(10.0)
                .gap(6.0)
                .radius(9.0)
                .fill(if selected { ACCENT_SOFT } else { CARD_RAISED })
                .border(1.0, if selected { ACCENT } else { BORDER })
                .hover_fill(if selected { ACCENT_SOFT } else { HOVER })
                .on_press(move |st: &mut AppUiState| {
                    st.settings.piece_set = set_id.to_string();
                    st.save_settings();
                })
                .child(preview_pieces)
                .child(
                    text(meta.label)
                        .font(ty_body_bold())
                        .color(if selected { ACCENT_BRIGHT } else { TEXT }),
                )
                .child(
                    text(format!("{} · {}", meta.author, meta.license))
                        .font(ty_caption())
                        .color(MUTED)
                        .truncate(),
                );
            r = r.child(cell);
        }
        rows = rows.child(r);
    }

    card()
        .child(card_title(s.t("Chess Pieces", "Набор фигур"), None))
        .child(rows)
}

fn render_diagnostics_card(s: &AppUiState, k: &Kit) -> El {
    let info = s.app_info.as_ref();
    let version = info.map_or("0.1.0", |i| i.version.as_str());
    let eco_count = info.map_or(0, |i| i.eco_openings);
    let db_path = info.map_or("—", |i| i.db_path.as_str());
    let log_path = info.map_or("—", |i| i.log_path.as_str());

    card()
        .child(
            row()
                .w_full()
                .justify_between()
                .items_center()
                .child(card_title(
                    s.t("System & Diagnostics", "Система и диагностика"),
                    None,
                ))
                .child(
                    Button::new(s.t("Copy diagnostics", "Скопировать"))
                        .variant(ButtonVariant::Outline)
                        .control_size(ControlSize::Regular)
                        .icon(&icons::CLIPBOARD)
                        .on_press_tx(|st: &mut AppUiState, tx: &mut Tx| {
                            tx.copy(st.diagnostics.clone());
                            st.push_toast(
                                ToastKind::Success,
                                st.t(
                                    "Diagnostics copied to clipboard",
                                    "Диагностика скопирована",
                                ),
                            );
                        })
                        .build(k),
                ),
        )
        .child(
            col()
                .gap(5.0)
                .child(diag_line("Chedum", &format!("v{version} (Rune GPU)")))
                .child(diag_line(
                    s.t("ECO Book", "База дебютов"),
                    &format!("{eco_count} openings"),
                ))
                .child(diag_line(s.t("Database", "База данных"), db_path))
                .child(diag_line(s.t("Logs", "Логи"), log_path)),
        )
}

fn diag_line(label: &str, value: &str) -> El {
    row()
        .w_full()
        .gap(10.0)
        .items_start()
        .child(el().w(110.0).child(section_label(label)))
        .child(
            text(value.to_string())
                .font(ty_mono(11.0, 400.0))
                .color(MUTED)
                .wrap()
                .grow(1.0),
        )
}
