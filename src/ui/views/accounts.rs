use rune::{col, row, text, El, Tx};
use rune_kit::{Button, ButtonVariant, ControlSize, Kit, SegmentedControl, TextInput};

use crate::domain::account::{Account, AccountPlatform};
use crate::ui::chess_model::format_datetime;
use crate::ui::icons;
use crate::ui::i18n::plural_games;
use crate::ui::state::{AppUiState, ConfirmAction, View};
use crate::ui::theme::{
    ty_body, ty_body_bold, ty_caption, ty_mono, ACCENT_BRIGHT, ACCENT_SOFT, BORDER, CARD_RAISED,
    CHESSCOM_BG, LICHESS_BG, LICHESS_GREEN, MUTED, TEXT,
};
use crate::ui::views::{card, card_title, page_header, pill, scroll_page, subcard};

pub fn render(s: &AppUiState, k: &Kit) -> El {
    let header_actions = (!s.accounts.is_empty()).then(|| {
        row()
            .gap(8.0)
            .items_center()
            .child(
                Button::new(s.t("Refresh", "Обновить"))
                    .variant(ButtonVariant::Outline)
                    .control_size(ControlSize::Regular)
                    .icon(&icons::REFRESH_CW)
                    .on_press(|st: &mut AppUiState| st.load_accounts_async())
                    .build(k),
            )
            .children(s.is_syncing.then(|| {
                Button::new(s.t("Cancel sync", "Отменить"))
                    .variant(ButtonVariant::Danger)
                    .control_size(ControlSize::Regular)
                    .icon(&icons::SQUARE_STOP)
                    .on_press(|st: &mut AppUiState| st.cancel_sync())
                    .build(k)
            }))
    });

    let header = page_header(
        s.t("Connected Accounts", "Подключённые аккаунты"),
        s.t(
            "Link public Chess.com or Lichess profiles to import and update your games.",
            "Подключите профили Chess.com или Lichess для автоматической загрузки партий.",
        ),
        header_actions,
    );

    let add_card = render_add_account_card(s, k);

    let sync_banner = s.is_syncing.then(|| {
        card().fill(CARD_RAISED).child(
            row()
                .w_full()
                .justify_between()
                .items_center()
                .gap(12.0)
                .child(
                    row()
                        .gap(10.0)
                        .items_center()
                        .child(icons::el(&icons::REFRESH_CW, 16.0, ACCENT_BRIGHT))
                        .child(
                            col()
                                .gap(2.0)
                                .child(
                                    text(s.t("Synchronization in progress", "Идёт синхронизация"))
                                        .font(ty_body_bold())
                                        .color(TEXT),
                                )
                                .child(text(s.sync_label.clone()).font(ty_caption()).color(MUTED)),
                        ),
                )
                .child(
                    Button::new(s.t("Cancel", "Остановить"))
                        .variant(ButtonVariant::Danger)
                        .control_size(ControlSize::Regular)
                        .on_press(|st: &mut AppUiState| st.cancel_sync())
                        .build(k),
                ),
        )
    });

    let list_section = if s.accounts.is_empty() {
        card().child(
            col()
                .px(16.0)
                .py(24.0)
                .items_center()
                .gap(8.0)
                .child(icons::el(&icons::USER, 28.0, MUTED))
                .child(
                    text(s.t("No accounts linked yet", "Нет подключённых аккаунтов"))
                        .font(ty_body_bold())
                        .color(TEXT),
                )
                .child(
                    text(s.t(
                        "Add a Chess.com or Lichess username above to fetch your archive.",
                        "Добавьте ник Chess.com или Lichess выше, чтобы загрузить архив партий.",
                    ))
                    .font(ty_body())
                    .color(MUTED),
                ),
        )
    } else {
        col()
            .w_full()
            .gap(10.0)
            .children(s.accounts.iter().map(|acc| render_account_row(s, k, acc)))
    };

    let info_card = card().child(
        col()
            .gap(6.0)
            .child(card_title(
                s.t("How sync works", "Как устроена синхронизация"),
                None,
            ))
            .child(
                text(s.t(
                    "• Chess.com fetches monthly public game archives sequentially and skips already-imported months once verified.\n• Lichess streams new rated and casual games since your last sync timestamp.\n• Public APIs are used — no passwords or API tokens required.",
                    "• Chess.com загружает помесячные архивы и пропускает уже проверенные месяцы.\n• Lichess загружает партии в потоке с момента последней синхронизации.\n• Используются только публичные API — пароли и токены не требуются.",
                ))
                .font(ty_body())
                .color(MUTED)
                .wrap()
                .w_full(),
            ),
    );

    let content = col()
        .w_full()
        .max_w(1040.0)
        .gap(16.0)
        .child(header)
        .children(sync_banner)
        .child(add_card)
        .child(list_section)
        .child(info_card);

    scroll_page(k, "accounts-scroll", content)
}

fn render_add_account_card(s: &AppUiState, k: &Kit) -> El {
    let platform_idx = if s.add_account_platform == "lichess" {
        1
    } else {
        0
    };
    card()
        .child(card_title(
            s.t("Add Chess Account", "Добавить профиль"),
            Some(s.t(
                "Enter your handle on either platform.",
                "Укажите ваш ник на выбранной платформе.",
            )),
        ))
        .child(
            row()
                .w_full()
                .gap(10.0)
                .items_center()
                .child(
                    SegmentedControl::new(&["Chess.com", "Lichess"], Some(platform_idx))
                        .fit()
                        .on_pick(|st: &mut AppUiState, idx, _| {
                            st.add_account_platform = if idx == 1 { "lichess" } else { "chesscom" };
                        })
                        .build(k),
                )
                .child(
                    TextInput::new(&s.add_account_username)
                        .placeholder(s.t("Username (e.g. MagnusCarlsen)", "Ник (например, hikaru)"))
                        .leading_icon(&icons::USER)
                        .width(None)
                        .height(32.0)
                        .on_edit(|st: &mut AppUiState| &mut st.add_account_username)
                        .on_submit(|st: &mut AppUiState, _tx: &mut Tx| st.add_account_async())
                        .build(k)
                        .grow(1.0),
                )
                .child(
                    Button::new(if s.adding_account {
                        s.t("Adding…", "Добавление…")
                    } else {
                        s.t("Connect", "Подключить")
                    })
                    .variant(ButtonVariant::Contrast)
                    .control_size(ControlSize::Large)
                    .icon(&icons::PLUS)
                    .disabled(
                        s.adding_account || s.add_account_username.text.trim().is_empty(),
                    )
                    .on_press(|st: &mut AppUiState| st.add_account_async())
                    .build(k),
                ),
        )
}

fn render_account_row(s: &AppUiState, k: &Kit, acc: &Account) -> El {
    let acc_id = acc.id;
    let username = acc.username.clone();
    let username_rm = username.clone();
    let is_active_filter = s.settings.active_account_id == Some(acc.id);
    let is_chesscom = acc.platform == AccountPlatform::Chesscom;

    let platform_badge = if is_chesscom {
        pill("Chess.com", CHESSCOM_BG, BORDER, ACCENT_BRIGHT)
    } else {
        pill("Lichess", LICHESS_BG, BORDER, LICHESS_GREEN)
    };

    let sync_text = acc
        .last_synced_at
        .as_deref()
        .and_then(format_datetime)
        .unwrap_or_else(|| s.t("Never synced", "Ещё не синхронизирован").to_string());

    let stats_line = format!(
        "{} · {}: {}/{} · {}: {}",
        plural_games(s.lang, acc.games),
        s.t("Analyzed", "Разобрано"),
        acc.analyzed,
        acc.games,
        s.t("Synced", "Обновлён"),
        sync_text
    );

    subcard().child(
        row()
            .w_full()
            .justify_between()
            .items_center()
            .gap(12.0)
            .child(
                row()
                    .gap(12.0)
                    .items_center()
                    .child(platform_badge)
                    .child(
                        col()
                            .gap(2.0)
                            .child(
                                row()
                                    .gap(8.0)
                                    .items_center()
                                    .child(
                                        text(acc.username.clone())
                                            .font(ty_mono(14.0, 600.0))
                                            .color(TEXT),
                                    )
                                    .children(is_active_filter.then(|| {
                                        pill(
                                            s.t("Active filter", "Активный фильтр"),
                                            ACCENT_SOFT,
                                            BORDER,
                                            ACCENT_BRIGHT,
                                        )
                                    })),
                            )
                            .child(text(stats_line).font(ty_caption()).color(MUTED)),
                    ),
            )
            .child(
                row()
                    .gap(6.0)
                    .items_center()
                    .child(
                        Button::new(if is_active_filter {
                            s.t("Show all", "Показать все")
                        } else {
                            s.t("Filter games", "Фильтр партий")
                        })
                        .variant(ButtonVariant::Outline)
                        .control_size(ControlSize::Regular)
                        .on_press(move |st: &mut AppUiState| {
                            let next = if st.settings.active_account_id == Some(acc_id) {
                                None
                            } else {
                                Some(acc_id)
                            };
                            st.set_active_account(next);
                            if next.is_some() {
                                st.view = View::Library;
                            }
                        })
                        .build(k),
                    )
                    .child(
                        Button::new(s.t("Sync", "Обновить"))
                            .variant(ButtonVariant::Contrast)
                            .control_size(ControlSize::Regular)
                            .icon(&icons::REFRESH_CW)
                            .disabled(s.is_syncing)
                            .on_press(move |st: &mut AppUiState| {
                                st.sync_account_async(acc_id, false);
                            })
                            .build(k),
                    )
                    .child(
                        Button::new(s.t("Full resync", "Полный ресинк"))
                            .variant(ButtonVariant::Neutral)
                            .control_size(ControlSize::Regular)
                            .disabled(s.is_syncing)
                            .on_press(move |st: &mut AppUiState| {
                                st.sync_account_async(acc_id, true);
                            })
                            .build(k),
                    )
                    .child(
                        Button::new(s.t("Clear history", "Сбросить историю"))
                            .variant(ButtonVariant::Ghost)
                            .control_size(ControlSize::Regular)
                            .disabled(s.is_syncing)
                            .on_press(move |st: &mut AppUiState| {
                                st.confirm = Some(ConfirmAction::ResetSyncHistory {
                                    id: acc_id,
                                    username: username.clone(),
                                });
                            })
                            .build(k),
                    )
                    .child(
                        Button::new(s.t("Remove", "Удалить"))
                            .variant(ButtonVariant::Danger)
                            .control_size(ControlSize::Regular)
                            .icon(&icons::TRASH_2)
                            .on_press(move |st: &mut AppUiState| {
                                st.confirm = Some(ConfirmAction::RemoveAccount {
                                    id: acc_id,
                                    username: username_rm.clone(),
                                });
                            })
                            .build(k),
                    ),
            ),
    )
}
