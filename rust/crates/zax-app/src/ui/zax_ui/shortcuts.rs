//! The keyboard shortcuts' window (owner request, 2026-11-29): every shortcut with its keys,
//! a button to bind it again (a key with Control, Alt or Shift held as well), one to leave it
//! unbound and one to put its default back; the save and the load of each slot are offered as
//! well, unbound by default.

use imgui::{Condition, TableFlags, Ui};
use zax_settings::catalogue::SettingId;
use zax_settings::values::SettingValue;
use zax_platform::input::Key;

use super::{centre, play, ZaxUi};
use crate::application::AppHost;
use crate::audio::UiSound;
use crate::ui::menu_shortcuts::{self, Action, ShortcutModifiers};
use crate::ui::strings;

const WINDOW_SIZE: [f32; 2] = [720.0, 560.0];

impl ZaxUi {
    pub(super) fn draw_shortcuts(&mut self, ui: &Ui, host: &mut AppHost) {
        let mut open = self.state.shortcuts;
        let window = ui
            .window(strings::get("shortcuts.title"))
            .size(WINDOW_SIZE, Condition::FirstUseEver)
            .position(
                centre(ui, WINDOW_SIZE[0], WINDOW_SIZE[1]),
                Condition::FirstUseEver,
            )
            .opened(&mut open)
            .begin();
        if let Some(_window) = window {
            ui.text_wrapped(strings::get("shortcuts.help"));
            if ui.button(strings::get("shortcuts.reset_all")) {
                host.update_settings(|model| {
                    model.set(SettingId::UiShortcuts, SettingValue::Text(String::new()));
                });
                self.end_shortcut_capture();
                play(host, UiSound::Confirm);
            }
            ui.separator();
            let flags = TableFlags::ROW_BG | TableFlags::SCROLL_Y | TableFlags::BORDERS_INNER_H;
            if let Some(_table) = ui.begin_table_with_flags("##shortcuts", 3, flags) {
                ui.table_setup_column(strings::get("shortcuts.action"));
                ui.table_setup_column(strings::get("shortcuts.keys"));
                ui.table_setup_column("");
                ui.table_headers_row();
                for (index, action) in menu_shortcuts::actions().into_iter().enumerate() {
                    let _id = ui.push_id_usize(index);
                    ui.table_next_row();
                    ui.table_next_column();
                    ui.text(action.label());
                    ui.table_next_column();
                    if self.shortcut_capture == Some(action) {
                        ui.text_colored([1.0, 0.82, 0.3, 1.0], strings::get("shortcuts.press"));
                    } else {
                        let chords: Vec<String> = menu_shortcuts::chords_of(action)
                            .into_iter()
                            .map(menu_shortcuts::chord_text)
                            .collect();
                        if chords.is_empty() {
                            ui.text_disabled(strings::get("shortcuts.none"));
                        } else {
                            ui.text(chords.join("  /  "));
                        }
                    }
                    ui.table_next_column();
                    if ui.small_button(strings::get("shortcuts.change")) {
                        self.shortcut_capture = Some(action);
                        menu_shortcuts::set_capturing(true);
                    }
                    ui.same_line();
                    if ui.small_button(strings::get("shortcuts.clear")) {
                        Self::bind(host, action, &[]);
                    }
                    if menu_shortcuts::is_rebound(action) {
                        ui.same_line();
                        if ui.small_button(strings::get("shortcuts.default")) {
                            host.update_settings(|model| {
                                let text = menu_shortcuts::without_binding(
                                    model.get(SettingId::UiShortcuts).as_text(),
                                    action,
                                );
                                model.set(SettingId::UiShortcuts, SettingValue::Text(text));
                            });
                        }
                    }
                }
            }
        }
        if !open {
            self.end_shortcut_capture();
        }
        self.state.shortcuts = open;
    }

    /// The first key pressed while a shortcut is captured: Escape alone gives up, any other key
    /// (with the modifiers held) becomes the action's only key, taken from any other action
    /// that had it.
    pub(super) fn capture_shortcut(
        &mut self,
        host: &mut AppHost,
        pressed: &[Key],
        modifiers: ShortcutModifiers,
    ) {
        let Some(action) = self.shortcut_capture else {
            return;
        };
        let Some(&key) = pressed
            .iter()
            .find(|key| !menu_shortcuts::is_modifier(**key))
        else {
            return;
        };
        self.end_shortcut_capture();
        if key == Key::Escape && modifiers == ShortcutModifiers::NONE {
            return;
        }
        let chord = (key, modifiers);
        // The chord leaves whatever action had it.
        for other in menu_shortcuts::actions() {
            if other == action {
                continue;
            }
            let chords = menu_shortcuts::chords_of(other);
            if chords.contains(&chord) {
                let kept: Vec<_> = chords.into_iter().filter(|own| *own != chord).collect();
                Self::bind(host, other, &kept);
            }
        }
        Self::bind(host, action, &[chord]);
        play(host, UiSound::Confirm);
    }

    fn bind(host: &mut AppHost, action: Action, chords: &[menu_shortcuts::Chord]) {
        host.update_settings(|model| {
            let text = menu_shortcuts::with_binding(
                model.get(SettingId::UiShortcuts).as_text(),
                action,
                chords,
            );
            model.set(SettingId::UiShortcuts, SettingValue::Text(text.clone()));
            // In force at once, not at the next frame's reading.
            menu_shortcuts::set_overrides(&text);
        });
    }

    fn end_shortcut_capture(&mut self) {
        self.shortcut_capture = None;
        menu_shortcuts::set_capturing(false);
    }
}
