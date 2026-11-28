use std::collections::HashSet;

use chrono::{DateTime, Local, Utc};
use rune::Color;
use shakmaty::fen::Fen;
use shakmaty::san::SanPlus;
use shakmaty::uci::UciMove;
use shakmaty::{CastlingMode, Chess, Color as ChessColor, Position, Role, Square};

use crate::domain::analysis::{MoveCategory, MoveEvaluation};
use crate::domain::game::Color as GameColor;
use crate::ui::theme::{rgb, rgba};

pub const START_FEN: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

#[derive(Clone, Debug, PartialEq)]
pub struct ArrowSpec {
    pub from: String,
    pub to: String,
    pub color: Color,
    pub opacity: f32,
    pub dashed: bool,
    pub width: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SquareHighlight {
    pub square: String,
    pub color: Color,
}

#[derive(Clone, Copy, Debug)]
pub struct BoardPiece {
    pub square: Square,
    pub square_name: &'static str,
    pub color: GameColor,
    pub role: Role,
    pub col: u8,
    pub row: u8,
}

#[derive(Clone, Debug)]
pub struct PlayedMove {
    pub uci: String,
    pub san: String,
    pub fen_after: String,
}

#[derive(Clone, Debug)]
pub struct MovePair<'a> {
    pub number: usize,
    pub white: Option<&'a MoveEvaluation>,
    pub black: Option<&'a MoveEvaluation>,
}

pub fn position_from_fen(fen: &str) -> Option<Chess> {
    let parsed: Fen = fen.parse().ok()?;
    parsed.into_position(CastlingMode::Standard).ok()
}

pub fn side_to_move(fen: &str) -> GameColor {
    match position_from_fen(fen).map(|pos| pos.turn()) {
        Some(ChessColor::Black) => GameColor::Black,
        _ => GameColor::White,
    }
}

pub fn check_square(fen: &str) -> Option<String> {
    let pos = position_from_fen(fen)?;
    if !pos.is_check() {
        return None;
    }
    let king = pos.board().king_of(pos.turn())?;
    Some(square_name(king).to_string())
}

pub fn own_pieces(pos: &Chess) -> HashSet<String> {
    let mut out = HashSet::new();
    for (sq, piece) in pos.board().iter() {
        if piece.color == pos.turn() {
            out.insert(square_name(sq).to_string());
        }
    }
    out
}

pub fn legal_dests(pos: &Chess, from_name: &str) -> HashSet<String> {
    let Ok(from_sq) = from_name.parse::<Square>() else {
        return HashSet::new();
    };
    let mut out = HashSet::new();
    for mv in pos.legal_moves() {
        if mv.from() == Some(from_sq) {
            out.insert(square_name(mv.to()).to_string());
        }
    }
    out
}

pub fn play_move(fen: &str, from_name: &str, to_name: &str) -> Option<PlayedMove> {
    let pos = position_from_fen(fen)?;
    let from: Square = from_name.parse().ok()?;
    let to: Square = to_name.parse().ok()?;
    let candidates: Vec<_> = pos
        .legal_moves()
        .into_iter()
        .filter(|mv| mv.from() == Some(from) && mv.to() == to)
        .collect();
    if candidates.is_empty() {
        return None;
    }
    let chosen = candidates
        .iter()
        .find(|mv| mv.promotion() == Some(Role::Queen))
        .or_else(|| candidates.first())?
        .clone();
    let uci = chosen.to_uci(CastlingMode::Standard).to_string();
    let mut next = pos;
    let san = SanPlus::from_move_and_play_unchecked(&mut next, chosen).to_string();
    let fen_after = Fen::from_position(&next, shakmaty::EnPassantMode::Legal).to_string();
    Some(PlayedMove {
        uci,
        san,
        fen_after,
    })
}

pub fn apply_uci(fen: &str, uci_str: &str) -> Option<PlayedMove> {
    let pos = position_from_fen(fen)?;
    let uci: UciMove = uci_str.parse().ok()?;
    let mv = uci.to_move(&pos).ok()?;
    let mut next = pos;
    let san = SanPlus::from_move_and_play_unchecked(&mut next, mv).to_string();
    let fen_after = Fen::from_position(&next, shakmaty::EnPassantMode::Legal).to_string();
    Some(PlayedMove {
        uci: uci_str.to_string(),
        san,
        fen_after,
    })
}

pub fn square_name(sq: Square) -> &'static str {
    const NAMES: [&str; 64] = [
        "a1", "b1", "c1", "d1", "e1", "f1", "g1", "h1", "a2", "b2", "c2", "d2", "e2", "f2", "g2",
        "h2", "a3", "b3", "c3", "d3", "e3", "f3", "g3", "h3", "a4", "b4", "c4", "d4", "e4", "f4",
        "g4", "h4", "a5", "b5", "c5", "d5", "e5", "f5", "g5", "h5", "a6", "b6", "c6", "d6", "e6",
        "f6", "g6", "h6", "a7", "b7", "c7", "d7", "e7", "f7", "g7", "h7", "a8", "b8", "c8", "d8",
        "e8", "f8", "g8", "h8",
    ];
    NAMES[sq as usize]
}

pub fn square_coords(name: &str) -> Option<(u8, u8)> {
    let sq: Square = name.parse().ok()?;
    Some((sq.file() as u8, sq.rank() as u8))
}

pub fn cell_col_row(name: &str, orientation: GameColor) -> Option<(u8, u8)> {
    let (file, rank) = square_coords(name)?;
    let col = match orientation {
        GameColor::White => file,
        GameColor::Black => 7 - file,
    };
    let row = match orientation {
        GameColor::White => 7 - rank,
        GameColor::Black => rank,
    };
    Some((col, row))
}

pub fn square_at(nx: f32, ny: f32, orientation: GameColor) -> Option<&'static str> {
    if !(0.0..1.0).contains(&nx) || !(0.0..1.0).contains(&ny) {
        return None;
    }
    let col = (nx * 8.0).floor() as u8;
    let row = (ny * 8.0).floor() as u8;
    if col >= 8 || row >= 8 {
        return None;
    }
    let file = match orientation {
        GameColor::White => col,
        GameColor::Black => 7 - col,
    };
    let rank = match orientation {
        GameColor::White => 7 - row,
        GameColor::Black => row,
    };
    let idx = (rank as usize) * 8 + (file as usize);
    Some(square_name(Square::new(idx as u32)))
}

pub fn build_pieces(pos: &Chess, orientation: GameColor) -> Vec<BoardPiece> {
    let mut out = Vec::with_capacity(32);
    for (sq, piece) in pos.board().iter() {
        let file = sq.file() as u8;
        let rank = sq.rank() as u8;
        let col = match orientation {
            GameColor::White => file,
            GameColor::Black => 7 - file,
        };
        let row = match orientation {
            GameColor::White => 7 - rank,
            GameColor::Black => rank,
        };
        let color = match piece.color {
            ChessColor::White => GameColor::White,
            ChessColor::Black => GameColor::Black,
        };
        out.push(BoardPiece {
            square: sq,
            square_name: square_name(sq),
            color,
            role: piece.role,
            col,
            row,
        });
    }
    out
}

pub fn target_square(uci: &str) -> Option<&str> {
    if uci.len() >= 4 {
        Some(&uci[2..4])
    } else {
        None
    }
}

pub fn build_arrows(move_eval: &MoveEvaluation) -> Vec<ArrowSpec> {
    let mut result = Vec::new();
    let first = move_eval.pv_lines.first();
    let second = move_eval.pv_lines.get(1);
    let best = first
        .and_then(|l| l.uci_moves.first().map(String::as_str))
        .or(move_eval.best_uci.as_deref());
    if let Some(best) = best {
        if best.len() >= 4 {
            result.push(ArrowSpec {
                from: best[0..2].to_string(),
                to: best[2..4].to_string(),
                color: rgb(0x14, 0xb8, 0xa6),
                opacity: 1.0,
                dashed: false,
                width: 0.15,
            });
        }
    }
    if let Some(second_move) = second.and_then(|l| l.uci_moves.first()) {
        if second_move.len() >= 4 {
            result.push(ArrowSpec {
                from: second_move[0..2].to_string(),
                to: second_move[2..4].to_string(),
                color: rgb(0x3b, 0x82, 0xf6),
                opacity: 0.72,
                dashed: false,
                width: 0.115,
            });
        }
    }
    if matches!(
        move_eval.classification,
        MoveCategory::Inaccuracy | MoveCategory::Mistake | MoveCategory::Miss | MoveCategory::Blunder
    ) && move_eval.played_uci.len() >= 4
    {
        result.push(ArrowSpec {
            from: move_eval.played_uci[0..2].to_string(),
            to: move_eval.played_uci[2..4].to_string(),
            color: rgb(0xef, 0x44, 0x44),
            opacity: 0.9,
            dashed: false,
            width: 0.13,
        });
    }
    if let Some(threat) = first.and_then(|l| l.uci_moves.get(1)) {
        if threat.len() >= 4 {
            result.push(ArrowSpec {
                from: threat[0..2].to_string(),
                to: threat[2..4].to_string(),
                color: rgb(0xf9, 0x73, 0x16),
                opacity: 0.8,
                dashed: true,
                width: 0.115,
            });
        }
    }
    result
}

pub fn group_moves(list: &[MoveEvaluation]) -> Vec<MovePair<'_>> {
    let mut pairs = Vec::with_capacity(list.len().div_ceil(2));
    for (idx, chunk) in list.chunks(2).enumerate() {
        pairs.push(MovePair {
            number: idx + 1,
            white: chunk.first(),
            black: chunk.get(1),
        });
    }
    pairs
}

// ---------- Formatting Helpers ----------

pub fn format_eval(cp: Option<i32>, mate: Option<i32>) -> String {
    if let Some(m) = mate {
        return if m > 0 {
            format!("#+{m}")
        } else {
            format!("#{m}")
        };
    }
    match cp {
        Some(v) => {
            let pawns = v as f64 / 100.0;
            if pawns > 0.0 {
                format!("+{pawns:.2}")
            } else {
                format!("{pawns:.2}")
            }
        }
        None => "0.00".to_string(),
    }
}

pub fn format_eval_pawns(pawns: Option<f64>) -> String {
    match pawns {
        Some(v) if v.is_finite() => {
            if v > 0.0 {
                format!("+{v:.2}")
            } else {
                format!("{v:.2}")
            }
        }
        _ => "—".to_string(),
    }
}

pub fn format_clock(sec: Option<f64>) -> String {
    let Some(v) = sec else {
        return String::new();
    };
    if !v.is_finite() || v < 0.0 {
        return String::new();
    }
    if v < 10.0 {
        format!("{v:.1}s")
    } else if v < 60.0 {
        format!("{}s", v.round() as i64)
    } else {
        let total = v.round() as i64;
        format!("{}:{:02}", total / 60, total % 60)
    }
}

pub fn format_duration(sec: Option<f64>) -> String {
    let Some(v) = sec else {
        return "—".to_string();
    };
    if !v.is_finite() || v < 0.0 {
        return "—".to_string();
    }
    let total = v.round() as i64;
    if total < 60 {
        format!("{total}s")
    } else if total < 3600 {
        format!("{}m {:02}s", total / 60, total % 60)
    } else {
        let h = total / 3600;
        let m = (total % 3600) / 60;
        format!("{h}h {m:02}m")
    }
}

pub fn format_date(ts: i64, lang: &str) -> String {
    let Some(dt) = DateTime::<Utc>::from_timestamp(ts, 0) else {
        return "—".to_string();
    };
    let local = dt.with_timezone(&Local);
    if lang == "ru" {
        local.format("%d.%m.%Y").to_string()
    } else {
        local.format("%b %d, %Y").to_string()
    }
}

pub fn format_datetime(rfc3339: &str) -> Option<String> {
    let dt = DateTime::parse_from_rfc3339(rfc3339).ok()?;
    let local = dt.with_timezone(&Local);
    Some(local.format("%Y-%m-%d %H:%M").to_string())
}

pub fn annotation_color_for_mods(mods: rune::Mods) -> Color {
    if mods.ctrl || mods.cmd {
        rgba(0xef, 0x44, 0x44, 255)
    } else if mods.alt {
        rgba(0x3b, 0x82, 0xf6, 255)
    } else if mods.shift {
        rgba(0x22, 0xc5, 0x5e, 255)
    } else {
        rgba(0xfa, 0xcc, 0x15, 255)
    }
}
