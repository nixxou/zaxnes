//! Lot NES20DB 10i: the DIP switches and solder pads of the cartridge in play, as
//! NintendulatorNRS's switch table names them. Two views of one word: the named list (the
//! Emulation options page, the Accessories section) and the cartridge's picture, a DIP block a
//! setting whose switches are flipped by clicking them (the Accessories section, the console's
//! side of the Visualiser, the window Ctrl+D opens over the game).
//!
//! A choice is the game's own option (`emu.cartridge_switches`, kept in `games.json`) and is put
//! on the board at once; the board reads most switches at reset, as the real cartridge would,
//! which the "Reset now" button beside does. A game the table does not list shows nothing.

use imgui::Ui;
use zax_nes::cartridge_switches::SwitchGame;
use zax_settings::catalogue::SettingId;
use zax_settings::values::SettingValue;

use super::play;
use crate::application::AppHost;
use crate::audio::UiSound;
use crate::emulation::commands::{Command, CommandArgs};
use crate::ui::strings;

/// The block of a setting's switches.
const BLOCK: [f32; 4] = [0.75, 0.12, 0.12, 1.0];
/// A switch's slot.
const SLOT: [f32; 4] = [0.12, 0.12, 0.14, 1.0];
/// A switch's knob, on and off.
const KNOB_ON: [f32; 4] = [0.96, 0.96, 0.92, 1.0];
const KNOB_OFF: [f32; 4] = [0.62, 0.62, 0.6, 1.0];
/// The size of one switch.
const SWITCH: [f32; 2] = [16.0, 30.0];

/// The switch settings of the game in play and its word now; `None` with no game, on another
/// engine, or for a game the switch table does not list.
pub(super) fn current(host: &AppHost) -> Option<(&'static SwitchGame, u32)> {
    host.session()
        .and_then(|session| session.core().cartridge_switches())
}

/// Keeps `word` as the game's option (none when it is the table's default) and puts it on the
/// board at once.
fn choose(host: &mut AppHost, game: &SwitchGame, word: u32) {
    if let Some(rom) = host.current_rom_path().map(str::to_owned) {
        let mut options = host.game_options(&rom);
        options.retain(|(id, _)| *id != SettingId::EmuCartridgeSwitches);
        if word != game.default_value() {
            if let Ok(value) = i32::try_from(word) {
                options.push((SettingId::EmuCartridgeSwitches, SettingValue::Int(value)));
            }
        }
        host.set_game_options(&rom, options);
    }
    if let Some(session) = host.session_mut() {
        if let Some(core) = session.core_mut().zaxnes_mut() {
            core.set_cartridge_switches(Some(word));
        }
    }
    play(host, UiSound::Confirm);
}

/// The name of the choice `word` makes for setting `index`, or its raw value.
fn choice_name(game: &SwitchGame, index: usize, word: u32) -> String {
    let setting = &game.settings[index];
    let current = word & setting.mask;
    setting
        .choices
        .iter()
        .find(|choice| choice.value == current)
        .map_or_else(|| format!("${current:X}"), |choice| choice.name.clone())
}

/// The buttons under either view: the cartridge as sold, and the reset that has the board read
/// the switches.
fn draw_buttons(ui: &Ui, host: &mut AppHost, game: &SwitchGame, word: u32) {
    if ui.button(strings::get("cartridge_switches.as_sold")) && word != game.default_value() {
        choose(host, game, game.default_value());
    }
    ui.same_line();
    if ui.button(strings::get("cartridge_switches.reset")) {
        host.enqueue(Command::Reset, CommandArgs::default());
        play(host, UiSound::Confirm);
    }
    ui.text_disabled(strings::get("cartridge_switches.at_reset"));
}

/// The named view: one list per setting, its choices by name.
pub(super) fn draw_list(ui: &Ui, host: &mut AppHost) {
    let Some((game, word)) = current(host) else {
        return;
    };
    ui.text(strings::get("cartridge_switches.title"));
    ui.text_disabled(&game.name);
    let mut chosen = word;
    for (index, setting) in game.settings.iter().enumerate() {
        let current = word & setting.mask;
        let label = format!("{}##cartridge_switch{index}", setting.name);
        if let Some(_combo) = ui.begin_combo(label, choice_name(game, index, word)) {
            for choice in &setting.choices {
                if ui
                    .selectable_config(&choice.name)
                    .selected(choice.value == current)
                    .build()
                {
                    chosen = (chosen & !setting.mask) | (choice.value & setting.mask);
                }
            }
        }
    }
    if chosen != word {
        choose(host, game, chosen);
    }
    draw_buttons(ui, host, game, word);
}

/// The cartridge's picture: a DIP block per setting, one switch per bit of its mask (lowest
/// first, as the switches are numbered), up when set; a click flips it.
pub(super) fn draw_picture(ui: &Ui, host: &mut AppHost) {
    let Some((game, word)) = current(host) else {
        return;
    };
    // The game's name only: the window or the tab around the picture names it already.
    ui.text_disabled(&game.name);
    let mut chosen = word;
    for (index, setting) in game.settings.iter().enumerate() {
        let bits: Vec<u32> = (0..32)
            .filter(|bit| setting.mask & (1 << bit) != 0)
            .collect();
        let origin = ui.cursor_screen_pos();
        let width = f32::from(u8::try_from(bits.len()).unwrap_or(0)) * (SWITCH[0] + 4.0) + 8.0;
        let height = SWITCH[1] + 8.0;
        {
            let list = ui.get_window_draw_list();
            list.add_rect(origin, [origin[0] + width, origin[1] + height], BLOCK)
                .filled(true)
                .rounding(3.0)
                .build();
        }
        for (slot, bit) in bits.iter().enumerate() {
            let left =
                origin[0] + 4.0 + f32::from(u8::try_from(slot).unwrap_or(0)) * (SWITCH[0] + 4.0);
            let top = origin[1] + 4.0;
            ui.set_cursor_screen_pos([left, top]);
            if ui.invisible_button(format!("##dip{index}_{bit}"), SWITCH) {
                chosen ^= 1 << bit;
            }
            let on = word & (1 << bit) != 0;
            let list = ui.get_window_draw_list();
            list.add_rect([left, top], [left + SWITCH[0], top + SWITCH[1]], SLOT)
                .filled(true)
                .build();
            let knob_top = if on { top + 2.0 } else { top + SWITCH[1] / 2.0 };
            list.add_rect(
                [left + 2.0, knob_top],
                [left + SWITCH[0] - 2.0, knob_top + SWITCH[1] / 2.0 - 2.0],
                if on { KNOB_ON } else { KNOB_OFF },
            )
            .filled(true)
            .build();
        }
        ui.set_cursor_screen_pos([origin[0] + width + 8.0, origin[1] + 2.0]);
        ui.text(&setting.name);
        ui.set_cursor_screen_pos([
            origin[0] + width + 8.0,
            origin[1] + 2.0 + ui.text_line_height_with_spacing(),
        ]);
        ui.text_disabled(choice_name(game, index, word));
        ui.set_cursor_screen_pos([origin[0], origin[1] + height + 6.0]);
        ui.dummy([0.0, 0.0]);
    }
    if chosen != word {
        choose(host, game, chosen);
    }
    draw_buttons(ui, host, game, word);
}

impl super::ZaxUi {
    /// The window Ctrl+D opens over the game: the cartridge's picture, or a line saying the game
    /// has no switch the table names.
    pub(super) fn draw_cartridge_switches(&mut self, ui: &Ui, host: &mut AppHost) {
        let mut open = self.state.cartridge_switches;
        let window = ui
            .window(format!(
                "{}###cartridge_switches",
                strings::get("cartridge_switches.title")
            ))
            .size([460.0, 320.0], imgui::Condition::Appearing)
            .position(super::centre(ui, 460.0, 320.0), imgui::Condition::Appearing)
            .flags(
                imgui::WindowFlags::NO_COLLAPSE
                    | imgui::WindowFlags::NO_SAVED_SETTINGS
                    | imgui::WindowFlags::ALWAYS_AUTO_RESIZE,
            )
            .opened(&mut open)
            .begin();
        if window.is_some() {
            if current(host).is_some() {
                draw_picture(ui, host);
            } else {
                ui.text_wrapped(strings::get("cartridge_switches.none"));
            }
        }
        drop(window);
        self.state.cartridge_switches = open;
    }
}
