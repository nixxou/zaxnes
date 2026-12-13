//! Lot FNS-MODEM: the Network tab's own panel. The Famicom Network System server Zaxnes can
//! run (where it listens, which number leads to which service, whether consoles may call each
//! other) and the modem of the adapter (the server it dials, the number it answers to).
//!
//! The two switches are ordinary rows of the tab; the texts are edited here, a change taking
//! effect when the field is left or Enter pressed.

use imgui::Ui;
use zax_settings::catalogue::SettingId;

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

/// The panel, drawn above the tab's switches. Answers whether a setting changed.
pub fn draw(ui: &Ui, host: &mut AppHost) -> bool {
    let mut changed = false;
    ui.text_wrapped(strings::get(keys::NET_INTRO));
    ui.spacing();
    ui.separator();
    ui.text(strings::get(keys::NET_SERVER_HEADING));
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
    match host.fns_server_status() {
        Ok(Some(address)) => ui.text(strings::format(
            &strings::get(keys::NET_SERVER_RUNNING),
            &[&address],
        )),
        Ok(None) => ui.text_disabled(strings::get(keys::NET_SERVER_STOPPED)),
        Err(error) => ui.text_colored(
            [1.0, 0.45, 0.4, 1.0],
            strings::format(&strings::get(keys::NET_SERVER_ERROR), &[&error]),
        ),
    }
    ui.spacing();
    ui.separator();
    ui.text(strings::get(keys::NET_MODEM_HEADING));
    changed |= draw_modem(ui, host);
    ui.spacing();
    changed
}

/// The modem's own settings and state: in the Network tab, and in the Controls window's "This
/// game" section for a Famicom Network System cartridge. Answers whether a setting changed.
pub fn draw_modem(ui: &Ui, host: &mut AppHost) -> bool {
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
    if let Some(state) = host.fns_modem_state() {
        ui.text(state);
    }
    ui.text_disabled(strings::get(keys::NET_KEYPAD_HINT));
    changed
}
