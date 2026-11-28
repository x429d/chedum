use rune::shape::{LineCap, Shape};
use rune::{canvas_with, col, el, row, text, Drag, El, Phase, PointerEvent, Tx};
use rune_kit::{Kit, SegmentedControl};

use crate::domain::analysis::{MoveCategory, MoveEvaluation, Phase as GamePhase};
use crate::domain::game::{Color as GameColor, UserColor};
use crate::domain::stats::AccuracyPoint;
use crate::ui::chess_model::{format_duration, format_eval};
use crate::ui::i18n::{t_category, t_phase};
use crate::ui::state::{AppUiState, ChartHoverState, EvalScope};
use crate::ui::theme::{
    accuracy_color, category_color, phase_color, rgba, ty_caption, ty_mono, ACCENT, ACCENT_BRIGHT,
    BORDER, BORDER_STRONG, CARD, CARD_RAISED, DIM, DRAW_FG, LOSS_FG, MUTED, TEXT, TRACK_BG,
    WIN_FG,
};

pub fn render_accuracy_ring(value: Option<f64>, label: &str, size: f32) -> El {
    let pct = value.unwrap_or(0.0).clamp(0.0, 100.0);
    let has_value = value.is_some();
    let ring_col = if has_value { accuracy_color(pct) } else { DIM };
    let label_text = label.to_string();
    let value_text = value
        .map(|v| format!("{v:.1}%"))
        .unwrap_or_else(|| "—".to_string());

    let ring = canvas_with(move |[w, h]: [f32; 2], _scale: f32| -> Shape {
        let mut sh = Shape::new().view_box(w, h);
        let cx = w * 0.5;
        let cy = h * 0.5;
        let r = (w.min(h) * 0.5 - 5.0).max(8.0);
        let stroke = 4.5;
        sh = sh.stroke_with(
            arc_points(cx, cy, r, 0.0, std::f32::consts::TAU, 36),
            true,
            stroke,
            LineCap::Round,
            BORDER,
        );
        if has_value && pct > 0.5 {
            let start = -std::f32::consts::FRAC_PI_2;
            let span = (pct as f32 / 100.0) * std::f32::consts::TAU;
            let pts = arc_points(cx, cy, r, start, start + span, 36);
            sh = sh.stroke_with(pts, false, stroke, LineCap::Round, ring_col);
        }
        sh
    })
    .size(size, size);

    col()
        .items_center()
        .gap(4.0)
        .child(
            el().size(size, size)
                .child(ring)
                .child(
                    col()
                        .absolute(0.0, 0.0)
                        .w_full()
                        .h_full()
                        .center()
                        .child(text(value_text).font(ty_mono(12.5, 600.0)).color(TEXT)),
                ),
        )
        .child(text(label_text).font(ty_caption()).color(MUTED))
}

pub fn render_eval_chart_card(s: &AppUiState, k: &Kit) -> El {
    let Some(detail) = &s.game_detail else {
        return el();
    };
    let moves = &detail.moves;
    if moves.is_empty() {
        return el();
    }

    let scope_idx = match s.eval_scope {
        EvalScope::User => 0,
        EvalScope::Opponent => 1,
        EvalScope::All => 2,
    };
    let scope_labels = [
        s.t("You", "Вы"),
        s.t("Opponent", "Соперник"),
        s.t("All", "Все"),
    ];

    let chart = build_eval_chart(s, moves, detail.game.user_color);
    let time_bars = build_time_histogram(s, moves);

    col()
        .key("eval-chart-card")
        .w_full()
        .padding(12.0)
        .gap(8.0)
        .radius(10.0)
        .fill(CARD)
        .border(1.0, BORDER)
        .child(
            row()
                .w_full()
                .justify_between()
                .items_center()
                .gap(8.0)
                .child(
                    text(s.t("Evaluation & Move Time", "Оценка и время на ход"))
                        .font(ty_caption())
                        .color(MUTED),
                )
                .child(
                    SegmentedControl::new(&scope_labels, Some(scope_idx))
                        .fit()
                        .on_pick(|st: &mut AppUiState, idx, _| {
                            st.eval_scope = match idx {
                                0 => EvalScope::User,
                                1 => EvalScope::Opponent,
                                _ => EvalScope::All,
                            };
                        })
                        .build(k),
                ),
        )
        .child(chart)
        .child(time_bars)
}

fn eval_score_norm(mv: &MoveEvaluation) -> f32 {
    if let Some(mate) = mv.eval_mate {
        return if mate > 0 { 10.0 } else { -10.0 };
    }
    let pawns = mv.eval_cp.unwrap_or(0) as f32 / 100.0;
    pawns.clamp(-10.0, 10.0)
}

fn scope_matches(mv: &MoveEvaluation, user_color: UserColor, scope: EvalScope) -> bool {
    match scope {
        EvalScope::All => true,
        EvalScope::User => match user_color {
            UserColor::White => mv.player_color == GameColor::White,
            UserColor::Black => mv.player_color == GameColor::Black,
            UserColor::None => true,
        },
        EvalScope::Opponent => match user_color {
            UserColor::White => mv.player_color == GameColor::Black,
            UserColor::Black => mv.player_color == GameColor::White,
            UserColor::None => false,
        },
    }
}

fn build_eval_chart(s: &AppUiState, moves: &[MoveEvaluation], user_color: UserColor) -> El {
    let n = moves.len();
    let current_ply = s.current_ply;
    let scope = s.eval_scope;
    let hover = s.chart_hover.clone();
    let lang = s.lang;

    let series: Vec<f32> = moves.iter().map(eval_score_norm).collect();
    let phases: Vec<GamePhase> = moves.iter().map(|m| m.phase).collect();
    let dots: Vec<(usize, rune::Color, bool)> = moves
        .iter()
        .enumerate()
        .filter(|(_, m)| {
            scope_matches(m, user_color, scope)
                && matches!(
                    m.classification,
                    MoveCategory::Brilliant
                        | MoveCategory::Great
                        | MoveCategory::Inaccuracy
                        | MoveCategory::Mistake
                        | MoveCategory::Miss
                        | MoveCategory::Blunder
                )
        })
        .map(|(idx, m)| (idx, category_color(m.classification), idx + 1 == current_ply))
        .collect();

    let mut transitions: Vec<(usize, GamePhase)> = Vec::new();
    for i in 1..phases.len() {
        if phases[i] != phases[i - 1] {
            transitions.push((i, phases[i]));
        }
    }

    let series_c = series.clone();
    let dots_c = dots.clone();
    let transitions_c = transitions.clone();
    let hover_c = hover.clone();

    let chart_canvas = canvas_with(move |[w, h]: [f32; 2], _scale: f32| -> Shape {
        let mut sh = Shape::new().view_box(w, h);
        let pad_x = 6.0;
        let pad_y = 8.0;
        let plot_w = (w - pad_x * 2.0).max(20.0);
        let plot_h = (h - pad_y * 2.0).max(20.0);
        let mid_y = pad_y + plot_h * 0.5;
        let denom = (n.saturating_sub(1)).max(1) as f32;
        let x_for = |i: usize| pad_x + (i as f32 / denom) * plot_w;
        let y_for = |val: f32| mid_y - (val / 10.0) * (plot_h * 0.46);

        sh = sh.rounded_rect([0.0, 0.0, w, h], 6.0, TRACK_BG);

        for (idx, phase) in &transitions_c {
            let x = x_for(*idx);
            let col = phase_color(*phase);
            sh = sh.line([x, pad_y], [x, pad_y + plot_h], 1.0, LineCap::Butt, col.alpha(0.35));
        }

        sh = sh.line(
            [pad_x, mid_y],
            [pad_x + plot_w, mid_y],
            1.0,
            LineCap::Butt,
            rgba(0xee, 0xe7, 0xd7, 36),
        );

        if !series_c.is_empty() {
            let mut white_poly = vec![[x_for(0), mid_y]];
            let mut black_poly = vec![[x_for(0), mid_y]];
            let mut line_pts = Vec::with_capacity(series_c.len());
            for (i, v) in series_c.iter().enumerate() {
                let x = x_for(i);
                let y = y_for(*v);
                line_pts.push([x, y]);
                white_poly.push([x, y.min(mid_y)]);
                black_poly.push([x, y.max(mid_y)]);
            }
            let last_x = x_for(series_c.len() - 1);
            white_poly.push([last_x, mid_y]);
            black_poly.push([last_x, mid_y]);

            sh = sh.fill(white_poly, rgba(0xee, 0xe7, 0xd7, 46));
            sh = sh.fill(black_poly, rgba(0x0c, 0x11, 0x0b, 145));
            if line_pts.len() >= 2 {
                sh = sh.stroke_with(
                    line_pts,
                    false,
                    1.6,
                    LineCap::Round,
                    rgba(0xc6, 0xa1, 0x5b, 215),
                );
            }
        }

        for (idx, col, is_cur) in &dots_c {
            let x = x_for(*idx);
            let y = y_for(series_c.get(*idx).copied().unwrap_or(0.0));
            let rad = if *is_cur { 4.5 } else { 3.0 };
            sh = sh.fill(circle_poly(x, y, rad, 12), *col);
        }

        if current_ply > 0 && current_ply <= n {
            let cx = x_for(current_ply - 1);
            sh = sh.line([cx, pad_y], [cx, pad_y + plot_h], 1.5, LineCap::Butt, ACCENT_BRIGHT);
        }

        if let Some(hv) = &hover_c {
            let hx = x_for(hv.index.min(n - 1));
            sh = sh.line(
                [hx, pad_y],
                [hx, pad_y + plot_h],
                1.0,
                LineCap::Butt,
                rgba(0xee, 0xe7, 0xd7, 90),
            );
        }

        sh
    })
    .w_full()
    .h(108.0);

    let tooltip_el = hover.as_ref().and_then(|hv| {
        let mv = moves.get(hv.index)?;
        let eval_str = format_eval(mv.eval_cp, mv.eval_mate);
        let cat_str = t_category(lang, mv.classification);
        let move_num = (mv.ply + 1) / 2;
        let prefix = if mv.player_color == GameColor::White {
            "."
        } else {
            "…"
        };
        let phase_str = t_phase(lang, mv.phase);
        let left = (hv.x + 12.0).min((hv.width - 170.0).max(8.0)).max(8.0);
        Some(
            col()
                .key("chart-tooltip")
                .absolute(left, 6.0)
                .w(160.0)
                .padding(8.0)
                .gap(2.0)
                .radius(7.0)
                .fill(CARD_RAISED)
                .border(1.0, BORDER_STRONG)
                .child(
                    row()
                        .w_full()
                        .justify_between()
                        .child(
                            text(format!("{move_num}{prefix} {}", mv.played_san))
                                .font(ty_mono(11.5, 600.0))
                                .color(TEXT),
                        )
                        .child(
                            text(eval_str)
                                .font(ty_mono(11.5, 600.0))
                                .color(ACCENT_BRIGHT),
                        ),
                )
                .child(
                    row()
                        .w_full()
                        .justify_between()
                        .child(
                            text(cat_str)
                                .font(ty_caption())
                                .color(category_color(mv.classification)),
                        )
                        .child(text(phase_str).font(ty_caption()).color(MUTED)),
                ),
        )
    });

    el().key("eval-chart-box")
        .w_full()
        .h(108.0)
        .radius(6.0)
        .border(1.0, BORDER)
        .child(chart_canvas)
        .children(tooltip_el)
        .on_pointer_move_local(move |st: &mut AppUiState, p: PointerEvent, _tx| {
            let count = st.game_detail.as_ref().map_or(0, |d| d.moves.len());
            if count == 0 {
                return;
            }
            let idx = chart_index_at(p.x, p.w, count);
            st.chart_hover = Some(ChartHoverState {
                index: idx,
                x: p.x,
                y: p.y,
                width: p.w,
            });
        })
        .on_hover_change(|st: &mut AppUiState, inside, _tx| {
            if !inside {
                st.chart_hover = None;
            }
        })
        .on_drag(move |st: &mut AppUiState, d: &mut Drag, _tx: &mut Tx| {
            if matches!(d.phase, Phase::Down | Phase::Move) && !d.cancelled() {
                let count = st.game_detail.as_ref().map_or(0, |gd| gd.moves.len());
                if count > 0 {
                    let idx = chart_index_at(d.x, d.w, count);
                    st.jump_to_ply(idx + 1);
                }
            }
        })
}

fn build_time_histogram(s: &AppUiState, moves: &[MoveEvaluation]) -> El {
    let max_time = moves
        .iter()
        .filter_map(|m| m.time_spent_sec)
        .fold(1.0_f64, f64::max);
    let bars: Vec<(bool, f32)> = moves
        .iter()
        .map(|m| {
            let ratio = m
                .time_spent_sec
                .map(|t| (t / max_time).clamp(0.05, 1.0) as f32)
                .unwrap_or(0.0);
            (m.player_color == GameColor::White, ratio)
        })
        .collect();
    let current_ply = s.current_ply;
    let total = bars.len().max(1);
    let max_label = format_duration(Some(max_time));

    let hist = canvas_with(move |[w, h]: [f32; 2], _scale: f32| -> Shape {
        let mut sh = Shape::new().view_box(w, h);
        sh = sh.rounded_rect([0.0, 0.0, w, h], 4.0, TRACK_BG);
        let pad_x = 6.0;
        let plot_w = (w - pad_x * 2.0).max(10.0);
        let bw = (plot_w / total as f32).max(1.5);
        for (i, (is_white, ratio)) in bars.iter().enumerate() {
            if *ratio <= 0.0 {
                continue;
            }
            let bh = (*ratio * (h - 6.0)).max(2.0);
            let x = pad_x + (i as f32 / total as f32) * plot_w;
            let y = h - 3.0 - bh;
            let mut col = if *is_white {
                rgba(0xe0, 0xbf, 0x7d, 175)
            } else {
                rgba(0x7c, 0x9c, 0xc9, 175)
            };
            if i + 1 == current_ply {
                col = ACCENT_BRIGHT;
            }
            sh = sh.rect([x, y, (bw - 0.5).max(1.0), bh], col);
        }
        sh
    })
    .w_full()
    .h(34.0)
    .on_drag(|st: &mut AppUiState, d: &mut Drag, _tx| {
        if d.phase == Phase::Up && !d.cancelled() {
            let count = st.game_detail.as_ref().map_or(0, |gd| gd.moves.len());
            if count > 0 {
                let idx = chart_index_at(d.x, d.w, count);
                st.jump_to_ply(idx + 1);
            }
        }
    });

    row()
        .w_full()
        .items_center()
        .gap(8.0)
        .child(hist.grow(1.0))
        .child(
            text(format!("max {max_label}"))
                .font(ty_mono(10.0, 400.0))
                .color(DIM),
        )
}

pub fn render_accuracy_trend(points: &[AccuracyPoint], lang: crate::ui::i18n::Lang) -> El {
    if points.is_empty() {
        return el();
    }
    let pts: Vec<(f32, rune::Color, i64)> = points
        .iter()
        .map(|p| {
            let col = match p.result.as_str() {
                "win" => WIN_FG,
                "loss" => LOSS_FG,
                _ => DRAW_FG,
            };
            (p.accuracy.clamp(0.0, 100.0) as f32, col, p.game_id)
        })
        .collect();
    let count = pts.len();
    let pts_draw = pts.clone();
    let game_ids: Vec<i64> = pts.iter().map(|p| p.2).collect();

    let trend_canvas = canvas_with(move |[w, h]: [f32; 2], _scale: f32| -> Shape {
        let mut sh = Shape::new().view_box(w, h);
        let pad_x = 12.0;
        let pad_y = 14.0;
        let plot_w = (w - pad_x * 2.0).max(20.0);
        let plot_h = (h - pad_y * 2.0).max(20.0);
        let denom = (count.saturating_sub(1)).max(1) as f32;
        let x_for = |i: usize| pad_x + (i as f32 / denom) * plot_w;
        let y_for = |acc: f32| pad_y + (1.0 - acc / 100.0) * plot_h;

        sh = sh.rounded_rect([0.0, 0.0, w, h], 8.0, TRACK_BG);
        for guide in [50.0_f32, 80.0_f32] {
            let gy = y_for(guide);
            sh = sh.line(
                [pad_x, gy],
                [pad_x + plot_w, gy],
                1.0,
                LineCap::Butt,
                rgba(0xee, 0xe7, 0xd7, 30),
            );
        }

        let line: Vec<[f32; 2]> = pts_draw
            .iter()
            .enumerate()
            .map(|(i, (acc, _, _))| [x_for(i), y_for(*acc)])
            .collect();
        if line.len() >= 2 {
            sh = sh.stroke_with(line, false, 1.8, LineCap::Round, ACCENT);
        }
        for (i, (acc, col, _)) in pts_draw.iter().enumerate() {
            sh = sh.fill(circle_poly(x_for(i), y_for(*acc), 3.8, 12), *col);
        }
        sh
    })
    .w_full()
    .h(146.0)
    .on_drag(move |st: &mut AppUiState, d: &mut Drag, _tx| {
        if d.phase == Phase::Up && !d.cancelled() && !game_ids.is_empty() {
            let idx = chart_index_at(d.x, d.w, game_ids.len());
            if let Some(gid) = game_ids.get(idx).copied() {
                st.open_game(gid);
            }
        }
    });

    col()
        .gap(8.0)
        .w_full()
        .child(trend_canvas)
        .child(
            row()
                .gap(14.0)
                .items_center()
                .child(legend_dot(WIN_FG, crate::ui::i18n::pick(lang, "Win", "Победа")))
                .child(legend_dot(DRAW_FG, crate::ui::i18n::pick(lang, "Draw", "Ничья")))
                .child(legend_dot(LOSS_FG, crate::ui::i18n::pick(lang, "Loss", "Поражение")))
                .child(
                    text(crate::ui::i18n::pick(
                        lang,
                        "Click a point to inspect the game",
                        "Кликните по точке, чтобы открыть партию",
                    ))
                    .font(ty_caption())
                    .color(DIM),
                ),
        )
}

fn legend_dot(color: rune::Color, label: &str) -> El {
    row()
        .gap(5.0)
        .items_center()
        .child(el().size(7.0, 7.0).radius(3.5).fill(color))
        .child(text(label).font(ty_caption()).color(MUTED))
}

fn chart_index_at(x: f32, width: f32, count: usize) -> usize {
    if count <= 1 {
        return 0;
    }
    let ratio = ((x - 6.0) / (width - 12.0).max(1.0)).clamp(0.0, 1.0);
    ((ratio * (count - 1) as f32).round() as usize).min(count - 1)
}

fn arc_points(cx: f32, cy: f32, r: f32, start: f32, end: f32, steps: usize) -> Vec<[f32; 2]> {
    (0..=steps)
        .map(|i| {
            let t = i as f32 / steps as f32;
            let a = start + (end - start) * t;
            [cx + r * a.cos(), cy + r * a.sin()]
        })
        .collect()
}

fn circle_poly(cx: f32, cy: f32, r: f32, steps: usize) -> Vec<[f32; 2]> {
    (0..steps)
        .map(|i| {
            let a = (i as f32 / steps as f32) * std::f32::consts::TAU;
            [cx + r * a.cos(), cy + r * a.sin()]
        })
        .collect()
}
