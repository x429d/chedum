pub mod accounts;
pub mod analysis;
pub mod hub;
pub mod library;
pub mod settings;
pub mod sidebar;

use rune::{col, el, row, text, El, ScrollSpec};
use rune_kit::Kit;

use crate::ui::theme::{
    ty_body, ty_caption, ty_card_title, ty_display, ty_label, ty_mono, ty_title, BORDER, CARD,
    CARD_RAISED, DIM, DRAW_BG, DRAW_BORDER, DRAW_FG, LOSS_BG, LOSS_BORDER, LOSS_FG, MUTED, TEXT,
    WIN_BG, WIN_BORDER, WIN_FG,
};

pub fn card() -> El {
    col()
        .w_full()
        .padding(16.0)
        .gap(12.0)
        .radius(12.0)
        .fill(CARD)
        .border(1.0, BORDER)
}

pub fn subcard() -> El {
    col()
        .w_full()
        .padding(12.0)
        .gap(8.0)
        .radius(9.0)
        .fill(CARD_RAISED)
        .border(1.0, BORDER)
}

pub fn page_header(title: &str, subtitle: &str, right: Option<El>) -> El {
    row()
        .w_full()
        .justify_between()
        .items_center()
        .gap(16.0)
        .child(
            col()
                .gap(4.0)
                .shrink()
                .child(text(title.to_string()).font(ty_title()).color(TEXT))
                .child(text(subtitle.to_string()).font(ty_body()).color(MUTED)),
        )
        .children(right)
}

pub fn card_title(title: &str, subtitle: Option<&str>) -> El {
    col()
        .gap(3.0)
        .child(text(title.to_string()).font(ty_card_title()).color(TEXT))
        .children(subtitle.map(|s| text(s.to_string()).font(ty_caption()).color(MUTED)))
}

pub fn section_label(label: &str) -> El {
    text(label.to_uppercase()).font(ty_label()).color(DIM)
}

pub fn kpi_box(label: &str, value: &str, sub: Option<&str>, accent: Option<rune::Color>) -> El {
    card()
        .grow(1.0)
        .px(14.0)
        .py(12.0)
        .gap(4.0)
        .child(section_label(label))
        .child(
            text(value.to_string())
                .font(ty_display(24.0))
                .color(accent.unwrap_or(TEXT)),
        )
        .children(sub.map(|s| text(s.to_string()).font(ty_caption()).color(MUTED)))
}

pub fn pill(label: &str, bg: rune::Color, border: rune::Color, fg: rune::Color) -> El {
    el().px(8.0)
        .py(3.0)
        .radius(999.0)
        .fill(bg)
        .border(1.0, border)
        .child(text(label.to_string()).font(ty_mono(11.0, 600.0)).color(fg))
}

pub fn outcome_pill(result: &str, outcome: Option<&str>, label: &str) -> El {
    let (bg, border, fg) = match outcome {
        Some("win") => (WIN_BG, WIN_BORDER, WIN_FG),
        Some("loss") => (LOSS_BG, LOSS_BORDER, LOSS_FG),
        Some("draw") => (DRAW_BG, DRAW_BORDER, DRAW_FG),
        _ => (CARD_RAISED, BORDER, MUTED),
    };
    let text_val = if label.is_empty() { result } else { label };
    pill(text_val, bg, border, fg)
}

pub fn scroll_page(k: &Kit, key: &'static str, content: El) -> El {
    let vp = col()
        .key(key)
        .grow(1.0)
        .min_h(0.0)
        .w_full()
        .padding(24.0)
        .gap(16.0)
        .scroll(ScrollSpec::default())
        .child(content);
    k.scroll_bar(vp)
}
