//! Lot FNS-MODEM: the FNS server's tab of the options. The server is an application of its own
//! (the standalone `zaxnes-fns-server` runs the same), so it has its own tab: a general page
//! (whether it runs, who may call, where it listens, which number leads to which service), then
//! one page per game it serves. The modem and the network controller are accessories, set in
//! the Controls window ([`draw_modem`]).
//!
//! The texts change when the field is left or Enter pressed.

use imgui::{TabItem, TabItemFlags, Ui};
use zax_settings::catalogue::SettingId;
use zax_settings::values::SettingValue;

use crate::application::AppHost;
use crate::ui::{keys, strings};

/// One text setting as a field; the setting changes when the edit is finished.
fn text_field(ui: &Ui, host: &mut AppHost, id: SettingId, label: &str, hint: &str) -> bool {
    let mut text = host.settings().get(id).as_text().to_owned();
    let width = ui.push_item_width(ui.text_line_height() * 16.0);
    ui.input_text(label, &mut text).hint(hint).build();
    drop(width);
    let finished = ui.is_item_deactivated_after_edit();
    if finished {
        let value = text.trim().to_owned();
        host.update_settings(|model| model.set(id, value.as_str()));
    }
    finished
}

/// One switch setting as a check box, labelled by its setting's own string.
fn switch(ui: &Ui, host: &mut AppHost, id: SettingId, key: &str) -> bool {
    let mut on = host.settings().get(id).as_bool();
    let changed = ui.checkbox(strings::get(&format!("setting.{key}")), &mut on);
    if changed {
        host.update_settings(|model| model.set(id, SettingValue::Bool(on)));
    }
    changed
}

/// A service's own number, at the top of its page: the number other programs calling this
/// server dial for it (beside the game, any number leads to the game's service).
pub fn service_number(ui: &Ui, host: &mut AppHost, id: SettingId) -> bool {
    let changed = text_field(
        ui,
        host,
        id,
        &strings::get(keys::NET_SERVICE_NUMBER),
        &strings::get(keys::NET_SERVICE_NUMBER_NONE),
    );
    ui.text_disabled(strings::get(keys::NET_SERVICE_NUMBER_NOTE));
    ui.spacing();
    changed
}

/// The server's pages.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    General,
    JraPat,
    SuperMarioClub,
}

/// The page the UI shots ask for (`ZAXNES_SHOTS_SERVER`: `jrapat`, `smc`), once.
fn shots_page() -> Option<Page> {
    use std::sync::atomic::{AtomicBool, Ordering};
    static TAKEN: AtomicBool = AtomicBool::new(false);
    let page = match std::env::var("ZAXNES_SHOTS_SERVER").ok()?.as_str() {
        "jrapat" => Page::JraPat,
        "smc" => Page::SuperMarioClub,
        _ => Page::General,
    };
    (!TAKEN.swap(true, Ordering::Relaxed)).then_some(page)
}

/// The tab. Answers whether a setting changed.
pub fn draw(ui: &Ui, host: &mut AppHost) -> bool {
    let mut changed = false;
    ui.text_wrapped(strings::get(keys::NET_INTRO));
    ui.spacing();
    let forced = shots_page();
    let Some(_bar) = ui.tab_bar("##fns_server") else {
        return false;
    };
    for (page, title) in [
        (Page::General, strings::get(keys::NET_PAGE_GENERAL)),
        (Page::JraPat, "JRA-PAT".to_owned()),
        (Page::SuperMarioClub, "Super Mario Club".to_owned()),
    ] {
        let flags = if forced == Some(page) {
            TabItemFlags::SET_SELECTED
        } else {
            TabItemFlags::empty()
        };
        let Some(_tab) = TabItem::new(&title).flags(flags).begin(ui) else {
            continue;
        };
        ui.spacing();
        changed |= match page {
            Page::General => draw_general(ui, host),
            Page::JraPat => crate::ui::jrapat_view::draw(ui, host),
            Page::SuperMarioClub => draw_smc(ui, host),
        };
    }
    changed
}

/// Whether it runs and when, who may call, where it listens, the numbers, its state.
fn draw_general(ui: &Ui, host: &mut AppHost) -> bool {
    let mut changed = switch(
        ui,
        host,
        SettingId::NetServerEnabled,
        "network.server.enabled",
    );
    changed |= switch(
        ui,
        host,
        SettingId::NetServerOnlyFns,
        "network.server.only_fns",
    );
    changed |= switch(
        ui,
        host,
        SettingId::NetServerAnyNumber,
        "network.server.any_number",
    );
    ui.spacing();
    changed |= switch(
        ui,
        host,
        SettingId::NetServerRestrict,
        "network.server.restrict",
    );
    if host.settings().get(SettingId::NetServerRestrict).as_bool() {
        changed |= text_field(
            ui,
            host,
            SettingId::NetServerAllowed,
            &strings::get(keys::NET_SERVER_ALLOWED),
            "local",
        );
        ui.text_disabled(strings::get(keys::NET_SERVER_ALLOWED_HINT));
    } else {
        ui.text_colored(
            [1.0, 0.75, 0.35, 1.0],
            strings::get(keys::NET_SERVER_EVERYONE),
        );
    }
    ui.spacing();
    changed |= text_field(
        ui,
        host,
        SettingId::NetServerListen,
        &strings::get(keys::NET_SERVER_LISTEN),
        "127.0.0.1:7451",
    );
    changed |= text_field(
        ui,
        host,
        SettingId::NetServerNumbers,
        &strings::get(keys::NET_SERVER_NUMBERS),
        "0000=echo; *=smc",
    );
    ui.text_disabled(strings::get(keys::NET_SERVER_SERVICES));
    changed |= switch(
        ui,
        host,
        SettingId::NetServerConsoleCalls,
        "network.server.console_calls",
    );
    ui.spacing();
    ui.separator();
    let settings = host.settings();
    let waits_for_game = settings.get(SettingId::NetServerEnabled).as_bool()
        && settings.get(SettingId::NetServerOnlyFns).as_bool();
    match host.fns_server_status() {
        Ok(Some(address)) => ui.text(strings::format(
            &strings::get(keys::NET_SERVER_RUNNING),
            &[&address],
        )),
        Ok(None) if waits_for_game && host.fns_modem_state().is_none() => {
            ui.text_disabled(strings::get(keys::NET_SERVER_WAITING));
        }
        Ok(None) => ui.text_disabled(strings::get(keys::NET_SERVER_STOPPED)),
        Err(error) => ui.text_colored(
            [1.0, 0.45, 0.4, 1.0],
            strings::format(&strings::get(keys::NET_SERVER_ERROR), &[&error]),
        ),
    }
    changed
}

/// Super Mario Club: its pages (built in, or live from nintendo.com) and the folder its
/// content may come from instead of the built-in one.
fn draw_smc(ui: &Ui, host: &mut AppHost) -> bool {
    ui.text_wrapped(strings::get(keys::NET_SMC_INTRO));
    ui.spacing();
    let mut changed = service_number(ui, host, SettingId::NetSmcNumber);
    // Lot SMC-LIVE: the pages it serves.
    ui.text(strings::get(keys::NET_SMC_PAGES));
    let live = host.settings().get(SettingId::NetSmcLive).as_bool();
    for (value, key) in [(false, keys::NET_SMC_OFFLINE), (true, keys::NET_SMC_LIVE)] {
        if ui.radio_button_bool(strings::get(key), live == value) && live != value {
            host.update_settings(|model| {
                model.set(SettingId::NetSmcLive, SettingValue::Bool(value))
            });
            changed = true;
        }
    }
    if live {
        ui.indent();
        let state = host.smc_live();
        if state.fetching {
            ui.text(strings::get(keys::NET_SMC_LIVE_FETCHING));
        } else if state.fetched.is_empty() {
            ui.text(strings::get(keys::NET_SMC_LIVE_NONE));
        } else {
            ui.text_wrapped(strings::format(
                &strings::get(keys::NET_SMC_LIVE_STATE),
                &[
                    &state.fetched,
                    &state.upcoming.to_string(),
                    &state.recent.to_string(),
                    &state.news.to_string(),
                ],
            ));
        }
        if let Some(error) = &state.error {
            ui.text_colored(
                [1.0, 0.45, 0.4, 1.0],
                strings::format(&strings::get(keys::NET_SMC_LIVE_ERROR), &[error]),
            );
        }
        let disabled = ui.begin_disabled(state.fetching);
        if ui.button(strings::get(keys::NET_SMC_REFRESH)) {
            host.refresh_smc_live();
        }
        disabled.end();
        // A long note: greyed, and to the line in the window.
        let colour = ui.style_color(imgui::StyleColor::TextDisabled);
        let colour = ui.push_style_color(imgui::StyleColor::Text, colour);
        ui.text_wrapped(strings::get(keys::NET_SMC_LIVE_NOTE));
        colour.pop();
        ui.unindent();
    }
    ui.spacing();
    changed |= text_field(
        ui,
        host,
        SettingId::NetSmcSite,
        &strings::get(keys::NET_SMC_SITE),
        &strings::get(keys::NET_SMC_SITE_HINT),
    );
    ui.text_disabled(strings::get(keys::NET_SMC_SITE_NOTE));
    changed
}

/// The modem's own settings and state, an accessory of the Famicom Network System: in the
/// Controls window's accessories. Answers whether a setting changed.
pub fn draw_modem(ui: &Ui, host: &mut AppHost) -> bool {
    ui.text_wrapped(strings::get(keys::NET_MODEM_INTRO));
    ui.spacing();
    let mut changed = text_field(
        ui,
        host,
        SettingId::NetModemServer,
        &strings::get(keys::NET_MODEM_SERVER),
        &strings::get(keys::NET_MODEM_SERVER_HINT),
    );
    changed |= text_field(
        ui,
        host,
        SettingId::NetModemNumber,
        &strings::get(keys::NET_MODEM_NUMBER),
        "1234",
    );
    ui.spacing();
    match host.fns_modem_state() {
        Some(state) => ui.text(state),
        None => ui.text_disabled(strings::get(keys::NET_MODEM_NO_GAME)),
    }
    changed
}
