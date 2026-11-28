use rune::{col, el, row, text, El, Icon};
use rune_kit::{Badge, IconButton, IconButtonVariant, Kit};

use crate::ui::icons;
use crate::ui::state::{AppUiState, View};
use crate::ui::theme::{
    rgba, ty_body, ty_body_bold, ty_caption, ty_mono, ACCENT, ACCENT_BRIGHT, ACCENT_SOFT, BG_SOFT,
    BORDER, BRAND_MARK_BG, CARD_RAISED, DANGER, DIM, ENGINE_ONLINE, HOVER, MUTED, TEXT,
};

pub fn render(s: &AppUiState, k: &Kit) -> El {
    let width = if s.sidebar_collapsed { 62.0 } else { 218.0 };
    let collapsed = s.sidebar_collapsed;

    let brand = row()
        .w_full()
        .justify_between()
        .items_center()
        .gap(8.0)
        .child(
            row()
                .gap(9.0)
                .items_center()
                .child(
                    el().size(30.0, 30.0)
                        .radius(8.0)
                        .fill(BRAND_MARK_BG)
                        .border(1.0, BORDER)
                        .center()
                        .child(icons::el(&icons::BRAND_MARK, 18.0, ACCENT_BRIGHT)),
                )
                .children((!collapsed).then(|| {
                    col()
                        .gap(1.0)
                        .child(text("CHEDUM").font(ty_body_bold()).color(TEXT))
                        .child(text("Chess Studio").font(ty_caption()).color(DIM))
                })),
        )
        .children((!collapsed).then(|| {
            IconButton::new(&icons::PANEL_LEFT)
                .variant(IconButtonVariant::Ghost)
                .label(s.t("Collapse sidebar", "Свернуть панель"))
                .on_press(|st: &mut AppUiState| {
                    st.sidebar_collapsed = !st.sidebar_collapsed;
                })
                .build(k)
        }));

    let expand_btn = collapsed.then(|| {
        row()
            .w_full()
            .justify_center()
            .child(
                IconButton::new(&icons::PANEL_LEFT)
                    .variant(IconButtonVariant::Ghost)
                    .label(s.t("Expand sidebar", "Развернуть панель"))
                    .on_press(|st: &mut AppUiState| {
                        st.sidebar_collapsed = false;
                    })
                    .build(k),
            )
    });

    let lib_badge = (s.library_total > 0).then(|| s.library_total.to_string());
    let acc_badge = (!s.accounts.is_empty()).then(|| s.accounts.len().to_string());
    let analysis_dot = s.game_detail.is_some();

    let nav = col()
        .w_full()
        .gap(4.0)
        .child(nav_item(
            s,
            k,
            View::Library,
            &icons::LIBRARY,
            s.t("Library", "Библиотека"),
            lib_badge.as_deref(),
            false,
        ))
        .child(nav_item(
            s,
            k,
            View::Analysis,
            &icons::COMPASS,
            s.t("Studio", "Разбор"),
            None,
            analysis_dot,
        ))
        .child(nav_item(
            s,
            k,
            View::Hub,
            &icons::BAR_CHART_3,
            s.t("Analytics", "Статистика"),
            None,
            false,
        ))
        .child(nav_item(
            s,
            k,
            View::Accounts,
            &icons::USER,
            s.t("Accounts", "Аккаунты"),
            acc_badge.as_deref(),
            false,
        ))
        .child(nav_item(
            s,
            k,
            View::Settings,
            &icons::SETTINGS,
            s.t("Settings", "Настройки"),
            None,
            false,
        ));

    let sf_dot_color = if s.engine.available {
        ENGINE_ONLINE
    } else {
        DANGER
    };
    let sf_title = if s.engine.available {
        s.engine
            .name
            .as_deref()
            .unwrap_or("Stockfish")
            .to_string()
    } else {
        s.t("Engine missing", "Движок не найден").to_string()
    };

    let engine_box = row()
        .key("sidebar-engine-status")
        .w_full()
        .px(if collapsed { 6.0 } else { 10.0 })
        .py(8.0)
        .radius(8.0)
        .fill(CARD_RAISED)
        .border(1.0, BORDER)
        .items_center()
        .justify_center()
        .gap(8.0)
        .on_press(|st: &mut AppUiState| {
            st.view = View::Settings;
        })
        .child(el().size(8.0, 8.0).radius(4.0).fill(sf_dot_color))
        .children((!collapsed).then(|| {
            col()
                .grow(1.0)
                .shrink()
                .gap(1.0)
                .child(
                    text(sf_title)
                        .font(ty_mono(11.0, 500.0))
                        .color(TEXT)
                        .truncate(),
                )
                .child(
                    text(if s.batch.active {
                        s.t("Batch analyzing…", "Идёт анализ…")
                    } else if s.engine.available {
                        s.t("Stockfish ready", "Stockfish готов")
                    } else {
                        s.t("Open Settings", "Настроить")
                    })
                    .font(ty_caption())
                    .color(MUTED),
                )
        }));

    col()
        .key("sidebar")
        .w(width)
        .h_full()
        .fill(BG_SOFT)
        .border_sides([0.0, 1.0, 0.0, 0.0], BORDER)
        .pt(if cfg!(target_os = "macos") { 38.0 } else { 14.0 })
        .pb(14.0)
        .px(10.0)
        .justify_between()
        .gap(12.0)
        .child(
            col()
                .w_full()
                .gap(14.0)
                .child(brand)
                .children(expand_btn)
                .child(nav),
        )
        .child(engine_box)
}

fn nav_item(
    s: &AppUiState,
    k: &Kit,
    target: View,
    ic: &'static Icon,
    label: &str,
    badge: Option<&str>,
    active_dot: bool,
) -> El {
    let active = s.view == target;
    let collapsed = s.sidebar_collapsed;
    let fg = if active { ACCENT_BRIGHT } else { MUTED };
    let bg = if active { ACCENT_SOFT } else { rgba(0, 0, 0, 0) };
    let border = if active {
        rgba(0xc6, 0xa1, 0x5b, 70)
    } else {
        rgba(0, 0, 0, 0)
    };

    let mut item = row()
        .key(format!("nav-{target:?}"))
        .w_full()
        .h(36.0)
        .px(if collapsed { 0.0 } else { 10.0 })
        .radius(8.0)
        .fill(bg)
        .border(1.0, border)
        .items_center()
        .justify_between()
        .gap(8.0)
        .hover_fill(if active { ACCENT_SOFT } else { HOVER })
        .on_press(move |st: &mut AppUiState| {
            st.view = target;
            st.open_select = None;
            if target == View::Hub && st.hub_stats.is_none() {
                st.load_hub_async();
            }
        });

    if collapsed {
        item = item.justify_center().child(icons::el(ic, 17.0, fg));
        return item;
    }

    let left = row()
        .items_center()
        .gap(9.0)
        .child(icons::el(ic, 16.0, fg))
        .child(
            text(label.to_string())
                .font(if active { ty_body_bold() } else { ty_body() })
                .color(if active { TEXT } else { MUTED }),
        );

    let right = badge
        .map(|b| Badge::new(b).build(k))
        .or_else(|| active_dot.then(|| el().size(6.0, 6.0).radius(3.0).fill(ACCENT)));

    item.child(left).children(right)
}
