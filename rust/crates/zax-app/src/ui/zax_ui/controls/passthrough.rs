//! The Wii Remotes' Bluetooth adapter in the Controls window (lot WIIMOTE, W4): the adapter
//! chosen and its driver, the remotes paired and connected, the SYNC button, the file shared
//! with Dolphin.

use imgui::{TreeNodeFlags, Ui};
use zax_platform::input::wiimote::passthrough::link_keys;
use zax_platform::input::wiimote::passthrough::{usb, AdapterInfo};

use super::{ACCENT, COMBO_WIDTH};
use crate::input::wiimote_passthrough::{self, PassthroughConfig};
use crate::ui::controls::ControlsModel;
use crate::ui::strings;
use crate::ui::zax_ui::UiFrame;

fn text(key: &str) -> String {
    strings::get(key)
}

fn adapter_label(adapter: &AdapterInfo) -> String {
    format!(
        "{} ({}) - {}",
        adapter.name,
        adapter.key(),
        adapter
            .driver
            .as_deref()
            .unwrap_or(&text("controls.passthrough.driver.unknown"))
    )
}

pub(super) fn draw(ui: &Ui, model: &mut ControlsModel, frame: &mut UiFrame<'_>) {
    if !ui.collapsing_header(text("controls.passthrough.title"), TreeNodeFlags::empty()) {
        return;
    }
    ui.text_wrapped(text("controls.passthrough.intro"));
    let before = frame.input.bindings().passthrough().clone();
    let mut config = before.clone();

    // The adapters are listed when the page opens, after a driver action and on request.
    let running = frame.input.passthrough.driver_running();
    if running {
        model.adapters_stale = true;
    } else if std::mem::take(&mut model.adapters_stale) {
        model.adapters = None;
    }
    let adapters = model.adapters.get_or_insert_with(usb::list).clone();
    let chosen = adapters
        .iter()
        .find(|adapter| adapter.key() == config.adapter);
    draw_adapter_choice(ui, model, &adapters, &mut config);
    draw_driver(ui, frame, chosen, running);

    let ready = chosen.is_some_and(AdapterInfo::ready);
    {
        let _disabled = ui.begin_disabled(!ready && !config.enabled);
        ui.checkbox(text("controls.passthrough.enabled"), &mut config.enabled);
    }
    if let Some(error) = frame.input.passthrough.error() {
        ui.text_colored([1.0, 0.45, 0.3, 1.0], error);
        ui.same_line();
        if ui.small_button(text("controls.passthrough.retry")) {
            frame.input.passthrough.retry();
        }
    }
    draw_status(ui, frame);
    draw_pairings(ui, frame, &mut config);
    draw_dolphin(ui, &mut config);

    if config != before {
        frame
            .input
            .edit(|bindings, _, _| bindings.set_passthrough(config));
    }
}

fn draw_adapter_choice(
    ui: &Ui,
    model: &mut ControlsModel,
    adapters: &[AdapterInfo],
    config: &mut PassthroughConfig,
) {
    let shown = adapters
        .iter()
        .find(|adapter| adapter.key() == config.adapter)
        .map_or_else(
            || {
                if config.adapter.is_empty() {
                    text("controls.passthrough.adapter.none")
                } else {
                    strings::format(
                        &text("controls.passthrough.adapter.absent"),
                        &[&config.adapter],
                    )
                }
            },
            adapter_label,
        );
    ui.set_next_item_width(COMBO_WIDTH * 1.5);
    if let Some(_combo) = ui.begin_combo(text("controls.passthrough.adapter"), &shown) {
        if ui
            .selectable_config(text("controls.passthrough.adapter.none"))
            .selected(config.adapter.is_empty())
            .build()
        {
            config.adapter.clear();
            config.enabled = false;
        }
        for (index, adapter) in adapters.iter().enumerate() {
            let label = format!("{}##adapter_{index}", adapter_label(adapter));
            if ui
                .selectable_config(&label)
                .selected(adapter.key() == config.adapter)
                .build()
                && adapter.key() != config.adapter
            {
                config.adapter = adapter.key();
                // Another adapter is not taken before the player says so.
                config.enabled = false;
            }
        }
    }
    ui.same_line();
    if ui.small_button(text("controls.passthrough.refresh")) {
        model.adapters = None;
    }
}

fn draw_driver(ui: &Ui, frame: &mut UiFrame<'_>, chosen: Option<&AdapterInfo>, running: bool) {
    if let Some(adapter) = chosen {
        let _disabled = ui.begin_disabled(running);
        if adapter.ready() {
            ui.text_colored(ACCENT, text("controls.passthrough.driver.ready"));
            ui.same_line();
            if ui.small_button(text("controls.passthrough.driver.restore")) {
                frame
                    .input
                    .passthrough
                    .start_driver("restore", &adapter.key());
            }
        } else {
            ui.text_wrapped(text(if adapter.for_dolphin_only() {
                "controls.passthrough.driver.libusbk"
            } else {
                "controls.passthrough.driver.needed"
            }));
            if ui.button(text("controls.passthrough.driver.install")) {
                frame
                    .input
                    .passthrough
                    .start_driver("install", &adapter.key());
            }
        }
    }
    if running {
        ui.text_disabled(text("controls.passthrough.driver.running"));
    } else if let Some(report) = frame.input.passthrough.driver_report() {
        match report {
            Ok(report) => {
                // The last line says what was done; the others are the steps.
                ui.text_colored(ACCENT, report.lines().last().unwrap_or_default());
            }
            Err(report) => ui.text_colored([1.0, 0.45, 0.3, 1.0], report),
        }
    }
}

fn draw_status(ui: &Ui, frame: &mut UiFrame<'_>) {
    let Some(status) = frame.hub.passthrough_status() else {
        return;
    };
    if let Some(failed) = &status.failed {
        ui.text_colored(
            [1.0, 0.45, 0.3, 1.0],
            strings::format(&text("controls.passthrough.failed"), &[failed]),
        );
        return;
    }
    match status.address {
        Some(address) => ui.text(strings::format(
            &text("controls.passthrough.up"),
            &[
                &link_keys::display(address),
                &status.remotes.len().to_string(),
            ],
        )),
        None => ui.text_disabled(text("controls.passthrough.starting")),
    }
    if ui.button(text("controls.passthrough.sync")) {
        frame.input.passthrough.ask_sync();
    }
    ui.same_line();
    ui.text_disabled(text("controls.passthrough.sync.help"));
}

fn draw_pairings(ui: &Ui, frame: &mut UiFrame<'_>, config: &mut PassthroughConfig) {
    if config.keys.is_empty() {
        return;
    }
    ui.text(text("controls.passthrough.paired"));
    let connected = frame
        .hub
        .passthrough_status()
        .map(|status| status.remotes)
        .unwrap_or_default();
    let mut forgotten = None;
    for (index, (address, _)) in config.keys.iter().enumerate() {
        ui.bullet_text(link_keys::display(*address));
        if connected.contains(address) {
            ui.same_line();
            ui.text_colored(ACCENT, text("controls.passthrough.connected"));
        }
        ui.same_line();
        if ui.small_button(format!(
            "{}##forget_{index}",
            text("controls.passthrough.forget")
        )) {
            forgotten = Some(*address);
        }
    }
    if let Some(address) = forgotten {
        wiimote_passthrough::forget(config, address, &mut frame.input.passthrough);
    }
}

fn draw_dolphin(ui: &Ui, config: &mut PassthroughConfig) {
    ui.spacing();
    ui.set_next_item_width(COMBO_WIDTH * 1.5);
    ui.input_text(
        text("controls.passthrough.dolphin"),
        &mut config.dolphin_ini,
    )
    .build();
    if config.dolphin_ini.is_empty() {
        if let Some(found) = wiimote_passthrough::find_dolphin_ini() {
            ui.same_line();
            if ui.small_button(text("controls.passthrough.dolphin.find")) {
                config.dolphin_ini = found;
            }
        }
    } else if !std::path::Path::new(&config.dolphin_ini).is_file() {
        ui.text_colored(
            [1.0, 0.45, 0.3, 1.0],
            text("controls.passthrough.dolphin.missing"),
        );
    }
    ui.text_disabled(text("controls.passthrough.dolphin.help"));
}
