//! Account section: YouTube Music sign-in (embedded Google sign-in window on
//! macOS / Windows, the cookies of an installed browser, or a pasted `cookie`
//! header everywhere), the signed-in account with its channels / Google account
//! index, the other signed-in accounts (switch, add, remove), library sync, play
//! reporting and sign-out (`account.rs`, `account_list.rs`, `browser_import.rs` and
//! `play_report.rs` do the work).

use crate::components::switch::Switch;
use std::cell::Cell;

use gpui::{
    AnyElement, App, AppContext as _, Context, Focusable as _, FontWeight, IntoElement,
    ParentElement as _, SharedString, Styled as _, Window, div, prelude::FluentBuilder as _, px,
};
use gpui_component::{
    ActiveTheme as _, Disableable as _, Selectable as _, Sizable as _, WindowExt as _,
    button::{Button, ButtonVariants as _},
    h_flex,
    input::{Input, InputState},
    spinner::Spinner,
    v_flex,
};
use music_core::innertube::GoogleAccount;

use super::SettingsPanel;
use super::widgets::{group, group_at, note, row, row_at, status_line};
use crate::account::{Busy, GoogleAccountsView};
use crate::account_list::AccountChoice;
use crate::app::{read_app, update_app};
use crate::components::artwork::artwork;
use crate::icons::Lucide;
use crate::util::{local_date, pretty_date};

/// One button per Google account of the login: avatar, name, e-mail.
fn google_account_buttons(
    list: &[GoogleAccount],
    current: u32,
    busy: bool,
    cx: &mut App,
) -> Vec<AnyElement> {
    list.iter()
        .map(|account| {
            let n = account.auth_user;
            let info = &account.info;
            let label = match &info.email {
                Some(email) if *email != info.name => format!("{} · {email}", info.name),
                _ => info.name.clone(),
            };
            Button::new(("account-google", n as usize))
                .small()
                .map(|b| {
                    if n == current {
                        b.primary()
                    } else {
                        b.outline()
                    }
                })
                .disabled(busy)
                .child(artwork(info.thumbnail_url.clone(), px(18.), px(9.), cx))
                .child(SharedString::from(label))
                .on_click(move |_, window, cx| {
                    if n == current {
                        return;
                    }
                    // Another Google account: its own default channel.
                    update_app(cx, |app, cx| app.switch_account(None, n, window, cx));
                })
                .into_any_element()
        })
        .collect()
}

/// Opens the paste-cookie dialog.
/// "Sign in with Google…" opens a web view (macOS: WKWebView, Windows: WebView2);
/// Linux has the cookie dialog only.
const SIGN_IN_WINDOW: bool = cfg!(any(target_os = "macos", target_os = "windows"));

/// The browser's developer-tools shortcut and browsers named in the cookie steps (key and
/// browser names, not translated).
fn devtools_hint() -> (&'static str, &'static str) {
    if cfg!(target_os = "macos") {
        ("⌥⌘I", "Safari / Chrome") // i18n-ignore
    } else {
        ("F12", "Chrome / Edge / Firefox") // i18n-ignore
    }
}

pub fn open_cookie_dialog(window: &mut Window, cx: &mut App) {
    let input = cx.new(|cx| {
        InputState::new(window, cx)
            .placeholder("SID=…; HSID=…; SAPISID=…; …")
            .masked(true)
    });
    let auth_user = cx.new(|cx| InputState::new(window, cx).default_value("0"));
    let focus_once = Cell::new(true);
    window.open_dialog(cx, move |dialog, window, cx| {
        if focus_once.replace(false) {
            let handle = input.read(cx).focus_handle(cx);
            window.focus(&handle, cx);
        }
        let muted = cx.theme().muted_foreground;
        let (input2, auth2) = (input.clone(), auth_user.clone());
        dialog
            .title(div().child(t!("settings.account.cookie_title")))
            .w(px(560.))
            .child(
                v_flex()
                    .gap_3()
                    .child(
                        div()
                            .text_sm()
                            .text_color(muted)
                            .whitespace_normal()
                            .child({
                                let (keys, browsers) = devtools_hint();
                                t!(
                                    "settings.account.cookie_steps",
                                    keys = keys,
                                    browsers = browsers
                                )
                            }),
                    )
                    .child(Input::new(&input))
                    .child(
                        h_flex()
                            .gap_2()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .text_sm()
                                    .text_color(muted)
                                    .child(t!("settings.account.cookie_index")),
                            )
                            .child(
                                div()
                                    .w(px(56.))
                                    .flex_none()
                                    .child(Input::new(&auth_user).small()),
                            ),
                    ),
            )
            .footer(
                h_flex().justify_end().gap_2().child(
                    Button::new("cookie-sign-in")
                        .primary()
                        .label(t!("common.sign_in"))
                        .on_click(move |_, window, cx| {
                            let cookie = input2.read(cx).value().to_string();
                            let index = auth2.read(cx).value().trim().parse().unwrap_or(0);
                            if cookie.trim().is_empty() {
                                return;
                            }
                            update_app(cx, |app, cx| {
                                app.sign_in_with_cookie(cookie, index, window, cx)
                            });
                            window.close_dialog(cx);
                        }),
                ),
            )
    });
}

/// The ways to sign in, as buttons; `add`: for another account (a fresh sign-in
/// profile in the window).
fn sign_in_buttons(add: bool) -> gpui::Div {
    h_flex()
        .gap_2()
        .flex_wrap()
        .pt_1()
        .children(SIGN_IN_WINDOW.then(|| {
            Button::new(if add {
                "account-add-google"
            } else {
                "account-google"
            })
            .when(!add, |b| b.primary())
            .when(add, |b| b.outline())
            .small()
            .icon(gpui_component::IconName::Globe)
            .label(t!("settings.account.sign_in_google"))
            .on_click(move |_, window, cx| {
                #[cfg(any(target_os = "macos", target_os = "windows"))]
                if add {
                    crate::login_webview::open_new(window, cx);
                } else {
                    crate::login_webview::open(window, cx);
                }
                #[cfg(not(any(target_os = "macos", target_os = "windows")))]
                let _ = (window, cx, add);
            })
        }))
        .child(
            Button::new(if add {
                "account-add-browser"
            } else {
                "account-browser"
            })
            .outline()
            .small()
            .icon(gpui_component::IconName::Inbox)
            .label(t!("settings.account.from_browser"))
            .on_click(|_, window, cx| crate::browser_import::open_dialog(window, cx)),
        )
        .child(
            Button::new(if add {
                "account-add-cookie"
            } else {
                "account-cookie"
            })
            .outline()
            .small()
            .icon(Lucide::Cookie)
            .label(t!("settings.account.paste_cookie"))
            .on_click(|_, window, cx| open_cookie_dialog(window, cx)),
        )
}

/// "Your accounts": every signed-in account (switch, remove) and the ways to add one.
fn account_list(choices: &[AccountChoice], busy: bool, cx: &mut App) -> gpui::Div {
    let muted = cx.theme().muted_foreground;
    let rows: Vec<AnyElement> = choices
        .iter()
        .enumerate()
        .map(|(ix, a)| {
            let avatar = artwork(a.avatar.clone(), px(28.), px(14.), cx);
            let action = if a.active {
                div()
                    .text_xs()
                    .text_color(muted)
                    .child(t!("settings.account.in_use"))
                    .into_any_element()
            } else {
                let (switch_id, remove_id) = (a.id.clone(), a.id.clone());
                h_flex()
                    .gap_1()
                    .child(
                        Button::new(("account-switch", ix))
                            .small()
                            .outline()
                            .disabled(busy)
                            .label(t!("settings.account.switch"))
                            .on_click(move |_, window, cx| {
                                let id = switch_id.clone();
                                update_app(cx, |app, cx| app.switch_to_saved(id, window, cx));
                            }),
                    )
                    .child(
                        Button::new(("account-remove", ix))
                            .small()
                            .ghost()
                            .disabled(busy)
                            .icon(Lucide::X)
                            .tooltip(t!("settings.account.remove"))
                            .on_click(move |_, window, cx| {
                                let id = remove_id.clone();
                                update_app(cx, |app, cx| app.remove_saved_account(id, window, cx));
                            }),
                    )
                    .into_any_element()
            };
            h_flex()
                .gap_3()
                .child(avatar)
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .child(
                            div()
                                .text_sm()
                                .truncate()
                                .child(SharedString::from(a.name.clone())),
                        )
                        .children(a.detail.clone().map(|d| {
                            div()
                                .text_xs()
                                .text_color(muted)
                                .truncate()
                                .child(SharedString::from(d))
                        })),
                )
                .child(action)
                .into_any_element()
        })
        .collect();
    group_at("account.list", t!("settings.account.list_group"), cx)
        .child(v_flex().gap_2().children(rows))
        .child(row(
            t!("settings.account.add"),
            Some(t!("settings.account.add_desc")),
            div(),
            cx,
        ))
        .child(sign_in_buttons(true))
        .child(note(t!("settings.account.list_note"), cx))
}

fn busy_line(busy: &Busy, cx: &App) -> Option<AnyElement> {
    let theme = cx.theme();
    match busy {
        Busy::Idle => None,
        Busy::Working(text) => Some(
            h_flex()
                .gap_2()
                .child(Spinner::new().small())
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.muted_foreground)
                        .child(SharedString::from(text.clone())),
                )
                .into_any_element(),
        ),
        Busy::Done(text) => {
            Some(status_line(text.clone().into(), theme.muted_foreground).into_any_element())
        }
        Busy::Failed(text) => {
            Some(status_line(text.clone().into(), theme.danger).into_any_element())
        }
    }
}

/// The keychain didn't hand out the saved sign-in: say so instead of looking
/// signed out, and offer to ask again.
fn keychain_failed(cx: &mut gpui::Context<SettingsPanel>) -> impl IntoElement {
    group_at(
        "account.keychain_failed",
        t!("account.keychain_failed.title"),
        cx,
    )
    .child(note(t!("account.keychain_failed.detail"), cx))
    .child(
        h_flex().child(
            Button::new("account-keychain-retry")
                .small()
                .primary()
                .label(t!("account.keychain_failed.retry"))
                .on_click(cx.listener(|this, _, window, cx| this.load_secrets(window, cx))),
        ),
    )
}

pub(super) fn render(
    panel: &mut SettingsPanel,
    _: &mut Window,
    cx: &mut Context<SettingsPanel>,
) -> AnyElement {
    let saved = panel.settings.library.saved_accounts.clone();
    let Some((signed_in, status, sync, channels, google, expired, choices, switching)) =
        read_app(cx, |app, _| {
            let a = &app.store.account;
            (
                a.is_signed_in(),
                a.status.clone(),
                a.sync.clone(),
                a.channels.clone(),
                a.google_accounts_view(),
                a.expired,
                app.account_choices(&saved),
                a.switching,
            )
        })
    else {
        return note(t!("common.loading"), cx).into_any_element();
    };
    let config = panel.settings.library.account.clone();
    let loading_secret = config.is_some() && !panel.secrets_loaded;
    let mut content = v_flex().gap_5();

    match config.filter(|_| signed_in || loading_secret) {
        None => {
            let mut sign_in = group_at("account.youtube", t!("common.youtube_music"), cx)
                .child(note(t!("settings.account.not_signed_in"), cx))
                .child(sign_in_buttons(false));
            if SIGN_IN_WINDOW {
                sign_in = sign_in
                    .child(note(t!("settings.account.google_refused"), cx))
                    .child(note(t!("settings.account.profile_note"), cx));
            }
            sign_in = sign_in.child(note(t!("settings.account.browser_note"), cx));
            if panel.sign_in_unreadable() {
                content = content.child(keychain_failed(cx));
            }
            content = content.child(sign_in.children(busy_line(&status, cx)));
            // Accounts saved while none is in use (a switch that failed).
            if !choices.is_empty() {
                let busy = switching || matches!(status, Busy::Working(_));
                content = content.child(account_list(&choices, busy, cx));
            }
        }
        Some(account) => {
            let theme = cx.theme();
            let muted = theme.muted_foreground;
            let avatar = artwork(account.thumbnail_url.clone(), px(56.), px(28.), cx);
            let secondary = [account.handle.clone(), account.email.clone()]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join(" · ");
            let last_sync = account
                .last_sync_at
                .map(|t| {
                    t!(
                        "settings.account.last_synced",
                        date = pretty_date(&local_date(t))
                    )
                })
                .unwrap_or_else(|| t!("settings.account.not_synced").into());
            let syncing = matches!(sync, Busy::Working(_));
            // A switch (or sign-in check) is running: the account choices wait.
            let busy = matches!(status, Busy::Working(_));
            let auth_user = account.auth_user;
            let selected_channel = account.data_sync_id.clone();
            let header = h_flex()
                .gap_3()
                .child(avatar)
                .child(
                    v_flex()
                        .min_w_0()
                        .child(
                            div()
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(SharedString::from(account.name.clone())),
                        )
                        .child(div().text_sm().text_color(muted).child(secondary)),
                )
                .child(div().flex_1())
                .child(
                    Button::new("account-sign-out")
                        .outline()
                        .small()
                        .icon(Lucide::LogOut)
                        .label(t!("common.sign_out"))
                        .on_click(|_, window, cx| {
                            update_app(cx, |app, cx| app.sign_out(window, cx));
                        }),
                );
            // YouTube rejected the session and it couldn't be renewed in the background.
            let expired_line = expired.then(|| {
                v_flex()
                    .gap_2()
                    .child(status_line(
                        t!("account.expired.status").into(),
                        cx.theme().danger,
                    ))
                    .child(
                        h_flex().child(
                            Button::new("account-sign-in-again")
                                .primary()
                                .small()
                                .icon(gpui_component::IconName::Globe)
                                .label(t!("account.expired.sign_in_again"))
                                .on_click(|_, window, cx| {
                                    crate::session_keeper::sign_in_again(window, cx)
                                }),
                        ),
                    )
            });
            let mut youtube = group_at("account.youtube", t!("common.youtube_music"), cx)
                .child(header)
                .children(expired_line)
                .children(busy_line(&status, cx));
            if SIGN_IN_WINDOW {
                youtube = youtube.child(note(t!("settings.account.profile_note"), cx));
            }
            content = content.child(youtube);
            content = content.child(account_list(&choices, busy || switching, cx));

            let sync_button = Button::new("account-sync")
                .primary()
                .small()
                .icon(gpui_component::IconName::RefreshCw)
                .label(if syncing {
                    t!("settings.account.syncing")
                } else {
                    t!("settings.account.sync_now")
                })
                .disabled(syncing || !signed_in)
                .on_click(|_, window, cx| {
                    update_app(cx, |app, cx| app.sync_youtube_library(window, cx));
                });
            let library = &panel.settings.library;
            let auto_sync = Switch::new("account-auto-sync")
                .checked(library.auto_sync)
                .on_click(cx.listener(|this, checked: &bool, _, cx| {
                    let on = *checked;
                    this.update_library(|l| l.auto_sync = on, cx);
                }));
            let report_plays = Switch::new("account-report-plays")
                .checked(library.report_plays)
                .on_click(cx.listener(|this, checked: &bool, _, cx| {
                    let on = *checked;
                    this.update_library(|l| l.report_plays = on, cx);
                }));
            let skip_disliked = Switch::new("account-skip-disliked")
                .checked(library.skip_disliked)
                .on_click(cx.listener(|this, checked: &bool, _, cx| {
                    let on = *checked;
                    this.update_library(|l| l.skip_disliked = on, cx);
                }));
            content = content.child(
                group_at("account.sync", t!("settings.account.sync_group"), cx)
                    .child(row(
                        t!("settings.account.sync_row"),
                        Some(t!("settings.account.sync_row_desc")),
                        sync_button,
                        cx,
                    ))
                    .child(note(last_sync, cx))
                    .children(busy_line(&sync, cx))
                    .child(row_at(
                        "account.sync.auto",
                        t!("settings.account.auto_sync"),
                        Some(t!("settings.account.auto_sync_desc")),
                        auto_sync,
                        cx,
                    ))
                    .child(row_at(
                        "account.sync.report_plays",
                        t!("settings.account.report_plays"),
                        Some(t!("settings.account.report_plays_desc")),
                        report_plays,
                        cx,
                    ))
                    .child(row_at(
                        "account.sync.skip_disliked",
                        t!("settings.account.skip_disliked"),
                        Some(t!("settings.account.skip_disliked_desc")),
                        skip_disliked,
                        cx,
                    )),
            );

            let channel_rows: Vec<AnyElement> = channels
                .iter()
                .enumerate()
                .map(|(ix, ch)| {
                    let selected = match &selected_channel {
                        Some(id) => ch.data_sync_id.as_ref() == Some(id),
                        None => ch.selected,
                    };
                    let id = ch.data_sync_id.clone();
                    let label = match &ch.handle {
                        Some(h) => format!("{} ({h})", ch.name),
                        None => ch.name.clone(),
                    };
                    Button::new(("account-channel", ix))
                        .small()
                        .outline()
                        .selected(selected)
                        .disabled(busy)
                        .label(label)
                        .on_click(move |_, window, cx| {
                            let id = id.clone();
                            update_app(cx, |app, cx| app.switch_account(id, auth_user, window, cx));
                        })
                        .into_any_element()
                })
                .collect();
            let mut accounts = group(t!("settings.account.accounts_group"), cx);
            let mut shown = false;
            // Google accounts of the login first: channels belong to the one in use.
            match google {
                GoogleAccountsView::Hidden => {}
                GoogleAccountsView::Single => {
                    accounts = accounts.child(note(t!("settings.account.google_single"), cx));
                    shown = true;
                }
                GoogleAccountsView::Choices(list) => {
                    let choices = google_account_buttons(&list, auth_user, busy, cx);
                    accounts = accounts
                        .child(row(
                            t!("settings.account.google_index"),
                            Some(t!("settings.account.google_index_desc")),
                            div(),
                            cx,
                        ))
                        .child(h_flex().gap_1().flex_wrap().children(choices));
                    shown = true;
                }
            }
            if channel_rows.len() > 1 {
                accounts = accounts
                    .child(note(t!("settings.account.channels"), cx))
                    .child(h_flex().gap_1().flex_wrap().children(channel_rows));
                shown = true;
            }
            if shown {
                content = content.child(accounts);
            }
        }
    }
    content
        .child(note(t!("settings.account.cookie_note"), cx))
        .into_any_element()
}
