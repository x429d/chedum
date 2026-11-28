use std::collections::HashSet;

use rune::shape::{LineCap, Path, Shape};
use rune::{canvas_with, col, el, row, text, Drag, El, Key, Phase, PointerButton, SurfaceFit, Tx};
use rune_kit::{Button, ButtonVariant, ControlSize, IconButton, IconButtonVariant, Kit};

use crate::domain::analysis::MoveCategory;
use crate::domain::game::Color as GameColor;
use crate::ui::chess_model::{
    build_arrows, build_pieces, cell_col_row, check_square, format_eval, legal_dests, own_pieces,
    position_from_fen, square_at, target_square, ArrowSpec, BoardPiece,
};
use crate::ui::icons;
use crate::ui::state::AppUiState;
use crate::ui::theme::{
    board_palette, category_color, rgb, rgba, ty_mono, ACCENT_BRIGHT, BORDER, CARD, TEXT,
};

pub fn board_orientation(s: &AppUiState) -> GameColor {
    if s.board_flipped {
        GameColor::Black
    } else {
        GameColor::White
    }
}

pub fn render_eval_bar(s: &AppUiState, height: f32) -> El {
    let (cp, mate) = active_eval(s);
    let white_pct = eval_white_pct(cp, mate);
    let flipped = s.board_flipped;
    let label = format_eval(cp, mate);
    let label_is_white_side = cp.unwrap_or(0) >= 0 && !mate.is_some_and(|m| m < 0);
    let white_ratio = (white_pct / 100.0).clamp(0.04, 0.96);

    let white_color = rgb(0xe8, 0xe2, 0xd4);
    let black_color = rgb(0x1f, 0x24, 0x1c);

    let bar_shape = move |[w, h]: [f32; 2], _scale: f32| -> Shape {
        let mut shape = Shape::new().view_box(w, h);
        shape = shape.rounded_rect([0.0, 0.0, w, h], 4.0, black_color);
        let white_h = h * white_ratio;
        let wy = if flipped { 0.0 } else { h - white_h };
        shape = shape.rect([0.0, wy, w, white_h], white_color);
        shape = shape.line(
            [0.0, h * 0.5],
            [w, h * 0.5],
            1.0,
            LineCap::Butt,
            rgba(0xc6, 0xa1, 0x5b, 160),
        );
        shape
    };

    let (top_text, bottom_text) = if label_is_white_side {
        if flipped {
            (label, String::new())
        } else {
            (String::new(), label)
        }
    } else if flipped {
        (String::new(), label)
    } else {
        (label, String::new())
    };

    el().key("eval-bar")
        .w(20.0)
        .h(height)
        .radius(4.0)
        .border(1.0, BORDER)
        .clip_rounded(4.0)
        .child(canvas_with(bar_shape).w_full().h_full())
        .child(
            col()
                .absolute(0.0, 0.0)
                .w_full()
                .h_full()
                .justify_between()
                .items_center()
                .py(4.0)
                .child(
                    text(top_text).font(ty_mono(8.5, 600.0)).color(if flipped {
                        rgb(0x1b, 0x1e, 0x17)
                    } else {
                        rgb(0xe8, 0xe2, 0xd4)
                    }),
                )
                .child(
                    text(bottom_text).font(ty_mono(8.5, 600.0)).color(if flipped {
                        rgb(0xe8, 0xe2, 0xd4)
                    } else {
                        rgb(0x1b, 0x1e, 0x17)
                    }),
                ),
        )
}

fn active_eval(s: &AppUiState) -> (Option<i32>, Option<i32>) {
    if s.live_enabled {
        if let Some(live) = &s.live_update {
            if let Some(best) = live.lines.first() {
                return (best.cp, best.mate);
            }
        }
    }
    if let Some(mv) = s.active_move() {
        return (mv.eval_cp, mv.eval_mate);
    }
    (Some(20), None)
}

fn eval_white_pct(cp: Option<i32>, mate: Option<i32>) -> f32 {
    if let Some(m) = mate {
        return if m > 0 { 97.0 } else { 3.0 };
    }
    let val = cp.unwrap_or(0) as f32;
    let clamped = val.clamp(-1000.0, 1000.0);
    let sigmoid = 1.0 / (1.0 + (-0.0038 * clamped).exp());
    (sigmoid * 100.0).clamp(4.0, 96.0)
}

pub fn render_board(s: &AppUiState, size: f32) -> El {
    let orient = board_orientation(s);
    let palette = board_palette(&s.settings.board_theme);
    let fen = s.current_fen();
    let pos = position_from_fen(&fen);
    let check_sq = check_square(&fen);
    let last_uci = s.active_last_move_uci();
    let last_from = last_uci.as_deref().and_then(|u| u.get(0..2));
    let last_to = last_uci.as_deref().and_then(target_square);
    let selected = s.board_ui.selected_square.as_deref();
    let legal: HashSet<String> = match (&pos, selected) {
        (Some(p), Some(sel)) => legal_dests(p, sel),
        _ => HashSet::new(),
    };
    let pieces: Vec<BoardPiece> = pos
        .as_ref()
        .map(|p| build_pieces(p, orient))
        .unwrap_or_default();
    let occupied: HashSet<&'static str> = pieces.iter().map(|p| p.square_name).collect();

    let pad = 6.0;
    let inner_size = (size - pad * 2.0).max(200.0);
    let sq_size = inner_size / 8.0;

    let custom_highlights: Vec<(u8, u8, rune::Color)> = s
        .board_ui
        .custom_highlights
        .iter()
        .filter_map(|(sq, col)| cell_col_row(sq, orient).map(|(c, r)| (c, r, *col)))
        .collect();
    let last_from_cr = last_from.and_then(|sq| cell_col_row(sq, orient));
    let last_to_cr = last_to.and_then(|sq| cell_col_row(sq, orient));
    let sel_cr = selected.and_then(|sq| cell_col_row(sq, orient));
    let check_cr = check_sq.as_deref().and_then(|sq| cell_col_row(sq, orient));
    let cursor_cr = s
        .board_ui
        .cursor_square
        .as_deref()
        .and_then(|sq| cell_col_row(sq, orient));
    let legal_dots: Vec<(u8, u8, bool)> = legal
        .iter()
        .filter_map(|sq| {
            cell_col_row(sq, orient).map(|(c, r)| (c, r, occupied.contains(sq.as_str())))
        })
        .collect();

    let squares_canvas = canvas_with(move |[w, h]: [f32; 2], _scale: f32| -> Shape {
        let mut sh = Shape::new().view_box(w, h);
        let cw = w / 8.0;
        let ch = h / 8.0;
        for row in 0..8u8 {
            for col in 0..8u8 {
                let is_light = (row + col) % 2 == 0;
                let base = if is_light {
                    palette.sq_light
                } else {
                    palette.sq_dark
                };
                sh = sh.rect([col as f32 * cw, row as f32 * ch, cw, ch], base);
            }
        }
        let last_tint = rgba(0xe0, 0xbf, 0x56, 108);
        if let Some((c, r)) = last_from_cr {
            sh = sh.rect([c as f32 * cw, r as f32 * ch, cw, ch], last_tint);
        }
        if let Some((c, r)) = last_to_cr {
            sh = sh.rect([c as f32 * cw, r as f32 * ch, cw, ch], last_tint);
        }
        if let Some((c, r)) = sel_cr {
            sh = sh.rect(
                [c as f32 * cw, r as f32 * ch, cw, ch],
                rgba(0x5a, 0x9b, 0x62, 128),
            );
        }
        if let Some((c, r)) = check_cr {
            sh = sh.rect(
                [c as f32 * cw, r as f32 * ch, cw, ch],
                rgba(0xe0, 0x45, 0x40, 155),
            );
        }
        for (c, r, col) in &custom_highlights {
            sh = sh.rect([*c as f32 * cw, *r as f32 * ch, cw, ch], *col);
        }
        if let Some((c, r)) = cursor_cr {
            let x = c as f32 * cw + 2.0;
            let y = r as f32 * ch + 2.0;
            sh = sh.stroke_with(
                vec![
                    [x, y],
                    [x + cw - 4.0, y],
                    [x + cw - 4.0, y + ch - 4.0],
                    [x, y + ch - 4.0],
                ],
                true,
                2.0,
                LineCap::Butt,
                ACCENT_BRIGHT,
            );
        }
        for (c, r, is_capture) in &legal_dots {
            let cx = (*c as f32 + 0.5) * cw;
            let cy = (*r as f32 + 0.5) * ch;
            if *is_capture {
                let rad = cw * 0.42;
                sh = sh.stroke_with(
                    circle_polygon(cx, cy, rad, 24),
                    true,
                    (cw * 0.08).max(2.5),
                    LineCap::Round,
                    rgba(0x15, 0x1b, 0x13, 105),
                );
            } else {
                let rad = cw * 0.16;
                sh = sh.fill(circle_polygon(cx, cy, rad, 18), rgba(0x15, 0x1b, 0x13, 100));
            }
        }
        sh
    })
    .w_full()
    .h_full();

    let mut coord_layer = el()
        .key("board-coords")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .a11y_hidden();
    for idx in 0..8usize {
        let rank_num = if orient == GameColor::White {
            8 - idx
        } else {
            idx + 1
        };
        let is_light_left = idx % 2 == 0;
        let rank_col = if is_light_left {
            palette.sq_dark
        } else {
            palette.sq_light
        };
        coord_layer = coord_layer.child(
            text(rank_num.to_string())
                .font(ty_mono(9.5, 600.0))
                .color(rank_col)
                .absolute(3.0, idx as f32 * sq_size + 2.0),
        );

        let file_ch = if orient == GameColor::White {
            (b'a' + idx as u8) as char
        } else {
            (b'h' - idx as u8) as char
        };
        let is_light_bottom = (7 + idx) % 2 == 0;
        let file_col = if is_light_bottom {
            palette.sq_dark
        } else {
            palette.sq_light
        };
        coord_layer = coord_layer.child(
            text(file_ch.to_string())
                .font(ty_mono(9.5, 600.0))
                .color(file_col)
                .absolute((idx + 1) as f32 * sq_size - 10.0, inner_size - 13.0),
        );
    }

    let mut piece_layer = el()
        .key("board-pieces")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full();
    let dragging_from = s.board_ui.dragging_from.as_deref();
    let mut dragged_piece: Option<(GameColor, shakmaty::Role)> = None;
    for bp in &pieces {
        let is_dragged = dragging_from == Some(bp.square_name) && s.board_ui.drag_moved;
        if is_dragged {
            dragged_piece = Some((bp.color, bp.role));
        }
        if let Some(img) = s.piece_image(bp.color, bp.role) {
            let x = bp.col as f32 * sq_size + sq_size * 0.06;
            let y = bp.row as f32 * sq_size + sq_size * 0.06;
            let pw = sq_size * 0.88;
            piece_layer = piece_layer.child(
                el().key(format!("pc-{}", bp.square_name))
                    .absolute(x, y)
                    .size(pw, pw)
                    .opacity(if is_dragged { 0.25 } else { 1.0 })
                    .pixels_fit(img.pixels(), SurfaceFit::Fit),
            );
        }
    }

    let mut arrows: Vec<ArrowSpec> = Vec::new();
    if s.settings.show_arrows {
        if s.live_enabled {
            if let Some(live) = &s.live_update {
                for (idx, line) in live.lines.iter().take(2).enumerate() {
                    if let Some(uci) = line.uci_moves.first() {
                        if let (Some(f), Some(t)) = (uci.get(0..2), uci.get(2..4)) {
                            arrows.push(ArrowSpec {
                                from: f.to_string(),
                                to: t.to_string(),
                                color: if idx == 0 {
                                    rgb(0x4c, 0xa8, 0x62)
                                } else {
                                    rgb(0x7c, 0x9c, 0xc9)
                                },
                                opacity: if idx == 0 { 0.84 } else { 0.56 },
                                dashed: false,
                                width: if idx == 0 { 1.0 } else { 0.72 },
                            });
                        }
                    }
                }
            }
        } else if let Some(mv) = s.active_move() {
            arrows.extend(build_arrows(mv));
        }
    }
    arrows.extend(s.board_ui.custom_arrows.iter().cloned());

    let arrows_canvas = render_arrows_canvas(arrows, orient);
    let badge_el = render_board_badge(s, orient, sq_size);

    let ghost_el = match (dragged_piece, s.board_ui.drag_board_xy) {
        (Some((c, r)), Some((nx, ny))) => s.piece_image(c, r).map(|img| {
            let gw = sq_size * 1.04;
            let gx = nx * inner_size - gw * 0.5;
            let gy = ny * inner_size - gw * 0.5;
            el().key("drag-ghost")
                .absolute(gx, gy)
                .size(gw, gw)
                .pixels_fit(img.pixels(), SurfaceFit::Fit)
        }),
        _ => None,
    };

    let board_inner = el()
        .key("board-surface")
        .size(inner_size, inner_size)
        .radius(3.0)
        .clip_rounded(3.0)
        .focusable(true)
        .child(squares_canvas)
        .child(coord_layer)
        .child(piece_layer)
        .child(arrows_canvas)
        .children(badge_el)
        .children(ghost_el)
        .on_any_press(move |st: &mut AppUiState, btn, p, _tx| {
            if btn == PointerButton::Secondary
                && p.x >= 0.0
                && p.y >= 0.0
                && p.x <= p.w
                && p.y <= p.h
            {
                let orient = board_orientation(st);
                if let Some(sq) = square_at(p.x / p.w.max(1.0), p.y / p.h.max(1.0), orient) {
                    st.board_ui.right_drag_from = Some(sq.to_string());
                }
            }
        })
        .on_secondary_press_local(move |st: &mut AppUiState, p, tx| {
            let orient = board_orientation(st);
            let end_sq = square_at(p.x / p.w.max(1.0), p.y / p.h.max(1.0), orient);
            let start_sq = st.board_ui.right_drag_from.take();
            let color = crate::ui::chess_model::annotation_color_for_mods(tx.mods());
            match (start_sq.as_deref(), end_sq) {
                (Some(from), Some(to)) if from != to => {
                    if let Some(idx) = st
                        .board_ui
                        .custom_arrows
                        .iter()
                        .position(|a| a.from == from && a.to == to)
                    {
                        st.board_ui.custom_arrows.remove(idx);
                    } else {
                        st.board_ui.custom_arrows.push(ArrowSpec {
                            from: from.to_string(),
                            to: to.to_string(),
                            color,
                            opacity: 0.85,
                            dashed: false,
                            width: 0.9,
                        });
                    }
                }
                (_, Some(sq)) => {
                    if st.board_ui.custom_highlights.contains_key(sq) {
                        st.board_ui.custom_highlights.remove(sq);
                    } else {
                        st.board_ui
                            .custom_highlights
                            .insert(sq.to_string(), color.alpha(0.45));
                    }
                }
                _ => {}
            }
        })
        .on_drag(move |st: &mut AppUiState, d: &mut Drag, tx| {
            handle_board_drag(st, d, tx);
        })
        .on_key(|st: &mut AppUiState, ev, tx| handle_board_key(st, ev, tx));

    el().key("board-frame")
        .size(size, size)
        .padding(pad)
        .radius(8.0)
        .fill(palette.frame)
        .border(1.0, palette.border)
        .child(board_inner)
}

fn handle_board_drag(s: &mut AppUiState, d: &mut Drag, tx: &mut Tx) {
    let orient = board_orientation(s);
    let w = d.w.max(1.0);
    let h = d.h.max(1.0);
    let nx = (d.x / w).clamp(0.0, 0.9999);
    let ny = (d.y / h).clamp(0.0, 0.9999);

    match d.phase {
        Phase::Down => {
            s.board_ui.custom_arrows.clear();
            s.board_ui.custom_highlights.clear();
            let Some(sq) = square_at(nx, ny, orient) else {
                return;
            };
            s.board_ui.cursor_square = Some(sq.to_string());
            let fen = s.current_fen();
            if let Some(pos) = position_from_fen(&fen) {
                let own = own_pieces(&pos);
                if own.contains(sq) {
                    s.board_ui.dragging_from = Some(sq.to_string());
                    s.board_ui.drag_board_xy = Some((nx, ny));
                    s.board_ui.drag_moved = false;
                }
            }
        }
        Phase::Move => {
            if s.board_ui.dragging_from.is_some() {
                let dist = ((d.x - d.start_x).powi(2) + (d.y - d.start_y).powi(2)).sqrt();
                if dist > 4.0 {
                    s.board_ui.drag_moved = true;
                }
                s.board_ui.drag_board_xy = Some((nx, ny));
                tx.instant();
            }
        }
        Phase::Up => {
            let drag_from = s.board_ui.dragging_from.take();
            let drag_moved = s.board_ui.drag_moved;
            s.board_ui.drag_board_xy = None;
            s.board_ui.drag_moved = false;

            if d.cancelled() {
                return;
            }
            let drop_sq = square_at(nx, ny, orient);
            if drag_moved {
                if let (Some(from), Some(to)) = (drag_from.as_deref(), drop_sq) {
                    if from != to && s.try_board_move(from, to, tx) {
                        return;
                    }
                }
                return;
            }
            let Some(clicked) = drop_sq else {
                s.board_ui.selected_square = None;
                return;
            };
            if let Some(sel) = s.board_ui.selected_square.clone() {
                if sel == clicked {
                    s.board_ui.selected_square = None;
                    return;
                }
                if s.try_board_move(&sel, clicked, tx) {
                    return;
                }
            }
            let fen = s.current_fen();
            if let Some(pos) = position_from_fen(&fen) {
                if own_pieces(&pos).contains(clicked) {
                    s.board_ui.selected_square = Some(clicked.to_string());
                } else {
                    s.board_ui.selected_square = None;
                }
            }
        }
    }
}

fn handle_board_key(s: &mut AppUiState, ev: &rune::KeyEvent, tx: &mut Tx) -> bool {
    if ev.mods != rune::Mods::default() {
        return false;
    }
    let orient = board_orientation(s);
    let cur = s
        .board_ui
        .cursor_square
        .clone()
        .unwrap_or_else(|| "e4".to_string());
    let (mut col, mut row) = cell_col_row(&cur, orient).unwrap_or((4, 4));
    match &ev.key {
        Key::Up => row = row.saturating_sub(1),
        Key::Down => row = (row + 1).min(7),
        Key::Left => col = col.saturating_sub(1),
        Key::Right => col = (col + 1).min(7),
        Key::Enter => {
            if let Some(sel) = s.board_ui.selected_square.clone() {
                if sel == cur {
                    s.board_ui.selected_square = None;
                } else if !s.try_board_move(&sel, &cur, tx) {
                    s.board_ui.selected_square = Some(cur);
                }
            } else {
                let fen = s.current_fen();
                if position_from_fen(&fen).is_some_and(|p| own_pieces(&p).contains(&cur)) {
                    s.board_ui.selected_square = Some(cur);
                }
            }
            return true;
        }
        Key::Text(t) if t == " " => {
            if let Some(sel) = s.board_ui.selected_square.clone() {
                if sel == cur {
                    s.board_ui.selected_square = None;
                } else if !s.try_board_move(&sel, &cur, tx) {
                    s.board_ui.selected_square = Some(cur);
                }
            } else {
                let fen = s.current_fen();
                if position_from_fen(&fen).is_some_and(|p| own_pieces(&p).contains(&cur)) {
                    s.board_ui.selected_square = Some(cur);
                }
            }
            return true;
        }
        _ => return false,
    }
    let sq = square_at((col as f32 + 0.5) / 8.0, (row as f32 + 0.5) / 8.0, orient);
    if let Some(sq) = sq {
        s.board_ui.cursor_square = Some(sq.to_string());
    }
    true
}

fn render_arrows_canvas(arrows: Vec<ArrowSpec>, orient: GameColor) -> El {
    canvas_with(move |[w, h]: [f32; 2], _scale: f32| -> Shape {
        let mut sh = Shape::new().view_box(w, h);
        let sq = w / 8.0;
        for a in &arrows {
            let Some((fc, fr)) = cell_col_row(&a.from, orient) else {
                continue;
            };
            let Some((tc, tr)) = cell_col_row(&a.to, orient) else {
                continue;
            };
            let x1 = (fc as f32 + 0.5) * sq;
            let y1 = (fr as f32 + 0.5) * sq;
            let x2 = (tc as f32 + 0.5) * sq;
            let y2 = (tr as f32 + 0.5) * sq;
            let col = a.color.alpha(a.opacity);
            let stroke_w = (sq * 0.14 * a.width.max(0.7)).max(3.5);
            let head_len = stroke_w * 2.1;
            let head_half = stroke_w * 1.45;

            let dc = tc as i32 - fc as i32;
            let dr = tr as i32 - fr as i32;
            let is_knight = (dc.abs() == 1 && dr.abs() == 2) || (dc.abs() == 2 && dr.abs() == 1);

            if is_knight {
                let (cx, cy) = if dc.abs() == 1 { (x1, y2) } else { (x2, y1) };
                let vx = x2 - cx;
                let vy = y2 - cy;
                let vlen = (vx * vx + vy * vy).sqrt().max(1.0);
                let ux = vx / vlen;
                let uy = vy / vlen;
                let tip_x = x2 - ux * (sq * 0.14);
                let tip_y = y2 - uy * (sq * 0.14);
                let end_x = tip_x - ux * (head_len * 0.72);
                let end_y = tip_y - uy * (head_len * 0.72);
                let sx = x1 + ux * (sq * 0.15);
                let sy = y1 + uy * (sq * 0.15);
                let path = Path::new()
                    .move_to([sx, sy])
                    .quad_to([cx, cy], [end_x, end_y]);
                sh = sh.stroke_path(&path, stroke_w, LineCap::Round, col);
                sh = sh.fill(arrow_head(tip_x, tip_y, ux, uy, head_len, head_half), col);
            } else {
                let dx = x2 - x1;
                let dy = y2 - y1;
                let len = (dx * dx + dy * dy).sqrt().max(1.0);
                let ux = dx / len;
                let uy = dy / len;
                let sx = x1 + ux * (sq * 0.18);
                let sy = y1 + uy * (sq * 0.18);
                let tip_x = x2 - ux * (sq * 0.14);
                let tip_y = y2 - uy * (sq * 0.14);
                let ex = tip_x - ux * (head_len * 0.72);
                let ey = tip_y - uy * (head_len * 0.72);
                if a.dashed {
                    let segs = 5;
                    for i in 0..segs {
                        let t0 = i as f32 / segs as f32;
                        let t1 = (i as f32 + 0.55) / segs as f32;
                        sh = sh.line(
                            [sx + (ex - sx) * t0, sy + (ey - sy) * t0],
                            [sx + (ex - sx) * t1, sy + (ey - sy) * t1],
                            stroke_w * 0.85,
                            LineCap::Round,
                            col,
                        );
                    }
                } else {
                    sh = sh.line([sx, sy], [ex, ey], stroke_w, LineCap::Round, col);
                }
                sh = sh.fill(arrow_head(tip_x, tip_y, ux, uy, head_len, head_half), col);
            }
        }
        sh
    })
    .absolute(0.0, 0.0)
    .w_full()
    .h_full()
    .a11y_hidden()
}

fn render_board_badge(s: &AppUiState, orient: GameColor, sq_size: f32) -> Option<El> {
    if s.retry.active {
        if !(s.retry.solved || s.retry.revealed) {
            return None;
        }
        let sq = target_square(&s.retry.best_uci)?;
        let (col, row) = cell_col_row(sq, orient)?;
        let bw = (sq_size * 0.34).clamp(18.0, 26.0);
        let x = (col as f32 + 1.0) * sq_size - bw * 0.85;
        let y = row as f32 * sq_size - bw * 0.15;
        let bg = category_color(MoveCategory::Best);
        return Some(
            el().key("retry-badge")
                .absolute(x.max(0.0), y.max(0.0))
                .size(bw, bw)
                .radius(bw * 0.5)
                .fill(bg)
                .border(1.5, rgb(0x0c, 0x11, 0x0b))
                .center()
                .child(icons::el(
                    icons::category_icon(MoveCategory::Best),
                    bw * 0.55,
                    rgb(0xff, 0xff, 0xff),
                )),
        );
    }

    let mv = s.active_move()?;
    if mv.classification == MoveCategory::Good || mv.classification == MoveCategory::Excellent {
        return None;
    }
    let sq = target_square(&mv.played_uci)?;
    let (col, row) = cell_col_row(sq, orient)?;
    let bw = (sq_size * 0.34).clamp(18.0, 26.0);
    let x = (col as f32 + 1.0) * sq_size - bw * 0.85;
    let y = row as f32 * sq_size - bw * 0.15;
    let bg = category_color(mv.classification);
    Some(
        el().key("move-badge")
            .absolute(x.max(0.0), y.max(0.0))
            .size(bw, bw)
            .radius(bw * 0.5)
            .fill(bg)
            .border(1.5, rgb(0x0c, 0x11, 0x0b))
            .center()
            .child(icons::el(
                icons::category_icon(mv.classification),
                bw * 0.55,
                rgb(0xff, 0xff, 0xff),
            )),
    )
}

pub fn render_board_controls(s: &AppUiState, k: &Kit) -> El {
    let at_start = s.current_ply == 0 && s.variation_base_ply.is_none() && !s.preview.active;
    let at_end = if s.preview.active {
        s.preview.step + 1 >= s.preview.fens.len()
    } else if s.variation_base_ply.is_some() {
        s.variation_cursor >= s.variation_moves.len()
    } else {
        s.current_ply >= s.move_count()
    };

    let active_mv = s.active_move();
    let best_pv_ucis = active_mv
        .and_then(|m| m.pv_lines.first())
        .map(|l| l.uci_moves.clone())
        .filter(|v| !v.is_empty());

    row()
        .key("board-controls")
        .w_full()
        .justify_between()
        .items_center()
        .gap(8.0)
        .px(10.0)
        .py(6.0)
        .radius(9.0)
        .fill(CARD)
        .border(1.0, BORDER)
        .child(
            row()
                .gap(4.0)
                .items_center()
                .child(
                    IconButton::new(&icons::CHEVRON_FIRST)
                        .variant(IconButtonVariant::Ghost)
                        .control_size(ControlSize::Regular)
                        .label(s.t("Start", "В начало"))
                        .disabled(at_start)
                        .on_press(|st: &mut AppUiState| st.jump_to_ply(0))
                        .build(k),
                )
                .child(
                    IconButton::new(&icons::CHEVRON_LEFT)
                        .variant(IconButtonVariant::Ghost)
                        .control_size(ControlSize::Regular)
                        .label(s.t("Back", "Назад"))
                        .disabled(at_start)
                        .on_press(|st: &mut AppUiState| st.step_back())
                        .build(k),
                )
                .child(
                    text(format!("{}/{}", s.current_ply, s.move_count()))
                        .font(ty_mono(11.5, 500.0))
                        .color(TEXT)
                        .px(6.0),
                )
                .child(
                    IconButton::new(&icons::CHEVRON_RIGHT)
                        .variant(IconButtonVariant::Ghost)
                        .control_size(ControlSize::Regular)
                        .label(s.t("Forward", "Вперёд"))
                        .disabled(at_end)
                        .on_press(|st: &mut AppUiState| st.step_forward())
                        .build(k),
                )
                .child(
                    IconButton::new(&icons::CHEVRON_LAST)
                        .variant(IconButtonVariant::Ghost)
                        .control_size(ControlSize::Regular)
                        .label(s.t("End", "В конец"))
                        .disabled(at_end)
                        .on_press(|st: &mut AppUiState| {
                            let end = st.move_count();
                            st.jump_to_ply(end);
                        })
                        .build(k),
                ),
        )
        .child(
            row()
                .gap(6.0)
                .items_center()
                .children(if s.preview.active {
                    Some(
                        Button::new(s.t("Stop line", "Стоп"))
                            .variant(ButtonVariant::Outline)
                            .control_size(ControlSize::Regular)
                            .icon(&icons::SQUARE_STOP)
                            .on_press(|st: &mut AppUiState| st.stop_preview())
                            .build(k),
                    )
                } else {
                    best_pv_ucis.map(|ucis| {
                        let best_san = active_mv
                            .and_then(|m| m.best_san.clone())
                            .unwrap_or_default();
                        let base_ply = active_mv
                            .map(|m| m.ply.saturating_sub(1) as usize)
                            .unwrap_or(s.current_ply);
                        Button::new(s.t("Best line", "Линия"))
                            .variant(ButtonVariant::Neutral)
                            .control_size(ControlSize::Regular)
                            .icon(&icons::PLAY)
                            .on_press_tx(move |st: &mut AppUiState, tx: &mut Tx| {
                                st.start_preview_line(
                                    base_ply,
                                    format!("Best: {best_san}"),
                                    ucis.clone(),
                                    tx,
                                );
                            })
                            .build(k)
                    })
                })
                .child(
                    IconButton::new(&icons::REPEAT_FLIP)
                        .variant(IconButtonVariant::Ghost)
                        .control_size(ControlSize::Regular)
                        .label(s.t("Flip board (F)", "Перевернуть доску (F)"))
                        .on_press(|st: &mut AppUiState| {
                            st.board_flipped = !st.board_flipped;
                        })
                        .build(k),
                )
                .child(
                    IconButton::new(if s.fullscreen_board {
                        &icons::MINIMIZE_2
                    } else {
                        &icons::MAXIMIZE_2
                    })
                    .variant(IconButtonVariant::Ghost)
                    .control_size(ControlSize::Regular)
                    .label(s.t("Toggle fullscreen", "На весь экран"))
                    .on_press(|st: &mut AppUiState| {
                        st.fullscreen_board = !st.fullscreen_board;
                    })
                    .build(k),
                ),
        )
}

fn circle_polygon(cx: f32, cy: f32, r: f32, steps: usize) -> Vec<[f32; 2]> {
    (0..steps)
        .map(|i| {
            let theta = (i as f32 / steps as f32) * std::f32::consts::TAU;
            [cx + r * theta.cos(), cy + r * theta.sin()]
        })
        .collect()
}

fn arrow_head(
    tip_x: f32,
    tip_y: f32,
    ux: f32,
    uy: f32,
    len: f32,
    half_width: f32,
) -> Vec<[f32; 2]> {
    let bx = tip_x - ux * len;
    let by = tip_y - uy * len;
    let px = -uy;
    let py = ux;
    vec![
        [tip_x, tip_y],
        [bx + px * half_width, by + py * half_width],
        [bx - px * half_width, by - py * half_width],
    ]
}
