//! The Wii Remotes paired with Windows' own Bluetooth, in the Controls window (lot WIIMOTE): the
//! search the program does itself, whether it goes on by itself, the remotes Windows remembers.

use imgui::{TreeNodeFlags, Ui};
use zax_platform::input::wiimote::device::Hold;
use zax_platform::input::wiimote::windows_pair::{self, How};

use super::{ACCENT, COMBO_WIDTH};
use crate::input::wiimote_pairing::Note;
use crate::ui::strings;
use crate::ui::zax_ui::UiFrame;

const WARNING: [f32; 4] = [1.0, 0.45, 0.3, 1.0];

fn text(key: &str) -> String {
    strings::get(key)
}

/// How a Wii Remote without an extension is held: which way its d-pad's up is.
fn draw_hold(ui: &Ui, frame: &mut UiFrame<'_>) {
    let before = frame.input.bindings().passthrough().clone();
    let mut config = before.clone();
    let label = |hold: Hold| text(&format!("controls.wiimote.hold.{}", hold.key()));
    ui.set_next_item_width(COMBO_WIDTH);
    if let Some(_combo) = ui.begin_combo(text("controls.wiimote.hold"), label(config.hold)) {
        for hold in Hold::ALL {
            if ui
                .selectable_config(label(hold))
                .selected(hold == config.hold)
                .build()
            {
                config.hold = hold;
            }
        }
    }
    if ui.is_item_hovered() {
        ui.tooltip_text(text("controls.wiimote.hold.help"));
    }
    if config != before {
        frame
            .input
            .edit(|bindings, _, _| bindings.set_passthrough(config));
    }
}

pub(super) fn draw(ui: &Ui, frame: &mut UiFrame<'_>) {
    draw_hold(ui, frame);
    // Zaxnes pairs the remotes itself on Windows only: elsewhere the system does, and the
    // section says how.
    if !cfg!(windows) {
        if ui.collapsing_header(
            text("controls.pairing.system.title"),
            TreeNodeFlags::empty(),
        ) {
            ui.text_wrapped(text(if cfg!(target_os = "linux") {
                "controls.pairing.system.linux"
            } else if cfg!(target_os = "macos") {
                "controls.pairing.system.macos"
            } else {
                "controls.pairing.system.none"
            }));
        }
        return;
    }
    if !ui.collapsing_header(text("controls.pairing.title"), TreeNodeFlags::empty()) {
        return;
    }
    ui.text_wrapped(text("controls.pairing.intro"));
    let (radio, known) = frame.input.pairing.known();
    let known = known.to_vec();
    if !radio {
        ui.text_colored(WARNING, text("controls.pairing.noradio"));
        return;
    }
    let searching = frame.input.pairing.searching();
    {
        let _disabled = ui.begin_disabled(searching);
        if ui.button(text("controls.pairing.search")) {
            frame.input.pairing.search();
        }
    }
    ui.same_line();
    if searching {
        ui.text_colored(ACCENT, text("controls.pairing.searching"));
    } else {
        draw_note(ui, frame.input.pairing.note());
    }

    let before = frame.input.bindings().passthrough().clone();
    let mut config = before.clone();
    ui.checkbox(text("controls.pairing.always"), &mut config.system_search);
    ui.text_disabled(text("controls.pairing.always.help"));
    let mut off = !config.keep_on_exit;
    if ui.checkbox(text("controls.pairing.off"), &mut off) {
        config.keep_on_exit = !off;
    }
    if config != before {
        frame
            .input
            .edit(|bindings, _, _| bindings.set_passthrough(config));
    }

    if known.is_empty() {
        return;
    }
    ui.text(text("controls.pairing.known"));
    let mut forgotten = None;
    for (index, remote) in known.iter().enumerate() {
        ui.bullet_text(format!(
            "{} ({})",
            windows_pair::display(remote.address),
            remote.name
        ));
        if remote.connected {
            ui.same_line();
            ui.text_colored(ACCENT, text("controls.passthrough.connected"));
        }
        ui.same_line();
        if ui.small_button(format!(
            "{}##forget_system_{index}",
            text("controls.passthrough.forget")
        )) {
            forgotten = Some(remote.address);
        }
    }
    if let Some(address) = forgotten {
        frame.input.pairing.forget(address);
    }
    ui.text_disabled(text("controls.pairing.known.help"));
}

fn draw_note(ui: &Ui, note: Option<Note>) {
    match note {
        None => ui.text_disabled(text("controls.pairing.search.help")),
        Some(Note::NoRadio) => ui.text_colored(WARNING, text("controls.pairing.noradio")),
        Some(Note::Nothing) => ui.text_colored(WARNING, text("controls.pairing.nothing")),
        Some(Note::Linked(address, how)) => ui.text_colored(
            ACCENT,
            strings::format(
                &text(match how {
                    How::Kept => "controls.pairing.kept",
                    How::Passing => "controls.pairing.passing",
                }),
                &[&windows_pair::display(address)],
            ),
        ),
        Some(Note::Failed(address, code)) => ui.text_colored(
            WARNING,
            strings::format(
                &text("controls.pairing.failed"),
                &[&windows_pair::display(address), &code.to_string()],
            ),
        ),
    }
}
