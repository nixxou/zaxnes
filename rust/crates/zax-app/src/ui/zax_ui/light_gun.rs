//! The Zappers' window (lot CONTROLLER, P2): what aims each Zapper, with only what its mode
//! uses. A stop-gap until the Controls window of P5 takes all of it over (axis detection, the
//! triggers, the calibration and the test screen are in the model, without their interface
//! yet).

use imgui::{Condition, Ui};

use super::{centre, play, UiFrame, ZaxUi};
use crate::audio::UiSound;
use crate::input::zapper_config::{
    AimMode, AimZone, ZapperConfig, ZapperSlot, MAX_DEAD_ZONE, SPEED_RANGE, STANDARD_AXES,
};
use crate::ui::strings;

const WINDOW_SIZE: [f32; 2] = [520.0, 420.0];

fn mode_name(mode: AimMode) -> String {
    strings::get(match mode {
        AimMode::System => "zapper.mode.pointer",
        AimMode::Raw => "zapper.mode.raw",
        AimMode::StickAbsolute => "zapper.mode.stick_absolute",
        AimMode::StickRelative => "zapper.mode.stick_relative",
    })
}

fn zone_name(zone: AimZone) -> String {
    strings::get(match zone {
        AimZone::Visible => "zapper.zone.visible",
        AimZone::Picture => "zapper.zone.picture",
        AimZone::Window => "zapper.zone.window",
    })
}

impl ZaxUi {
    pub(super) fn draw_light_gun(&mut self, ui: &Ui, frame: &mut UiFrame<'_>) {
        let mut open = self.state.light_gun;
        let window = ui
            .window(strings::get("zapper.title"))
            .size(WINDOW_SIZE, Condition::FirstUseEver)
            .position(
                centre(ui, WINDOW_SIZE[0], WINDOW_SIZE[1]),
                Condition::FirstUseEver,
            )
            .opened(&mut open)
            .begin();
        if let Some(_window) = window {
            for slot in ZapperSlot::ALL {
                let _id = ui.push_id(slot.key());
                ui.separator();
                ui.text(strings::get(match slot {
                    ZapperSlot::Main => "zapper.main",
                    ZapperSlot::Second => "zapper.second",
                }));
                let before = frame.input.bindings().zapper(slot).clone();
                let mut config = before.clone();
                let devices = if config.mode == AimMode::Raw {
                    frame.host.zapper_aimer.raw_mice().devices()
                } else {
                    Vec::new()
                };
                Self::draw_zapper(ui, &mut config, &devices);
                if config != before {
                    frame
                        .input
                        .edit(|bindings, _, _| bindings.set_zapper(slot, config));
                    play(frame.host, UiSound::Confirm);
                }
            }
        }
        self.state.light_gun = open;
    }

    fn draw_zapper(
        ui: &Ui,
        config: &mut ZapperConfig,
        devices: &[zax_platform::input::raw_mouse::RawMouseInfo],
    ) {
        let label = strings::get("setting.input.zapper_aim");
        if let Some(_combo) = ui.begin_combo(&label, mode_name(config.mode)) {
            for mode in AimMode::ALL {
                if ui
                    .selectable_config(mode_name(mode))
                    .selected(mode == config.mode)
                    .build()
                {
                    config.mode = mode;
                }
            }
        }
        match config.mode {
            AimMode::System => return,
            AimMode::Raw => {
                let all = strings::get("zapper.device_all");
                let shown = if config.raw_device.is_empty() {
                    all.clone()
                } else {
                    devices
                        .iter()
                        .find(|device| device.id == config.raw_device)
                        .map_or_else(|| config.raw_device.clone(), |device| device.name.clone())
                };
                let label = strings::get("setting.input.zapper_device");
                if let Some(_combo) = ui.begin_combo(&label, &shown) {
                    if ui
                        .selectable_config(&all)
                        .selected(config.raw_device.is_empty())
                        .build()
                    {
                        config.raw_device.clear();
                    }
                    for (index, device) in devices.iter().enumerate() {
                        let name = format!("{}##device_{index}", device.name);
                        if ui
                            .selectable_config(&name)
                            .selected(device.id == config.raw_device)
                            .build()
                        {
                            config.raw_device.clone_from(&device.id);
                        }
                        if ui.is_item_hovered() {
                            ui.tooltip_text(&device.id);
                        }
                    }
                }
                if devices.is_empty() {
                    ui.text_disabled(strings::get("zapper.device_none"));
                }
            }
            AimMode::StickAbsolute | AimMode::StickRelative => {
                ui.text_disabled(strings::get("zapper.pad_player"));
                for (which, (axis_key, invert_key)) in [
                    ("setting.input.zapper_axis_x", "setting.input.zapper_invert_x"),
                    ("setting.input.zapper_axis_y", "setting.input.zapper_invert_y"),
                ]
                .into_iter()
                .enumerate()
                {
                    let mut index = config.axes[which].index;
                    ui.set_next_item_width(120.0);
                    if ui
                        .input_int(strings::get(axis_key), &mut index)
                        .step(1)
                        .build()
                    {
                        config.axes[which].index = index.clamp(0, STANDARD_AXES - 1);
                    }
                    ui.same_line();
                    ui.checkbox(
                        format!("{}##invert{which}", strings::get(invert_key)),
                        &mut config.axes[which].invert,
                    );
                }
                ui.slider(
                    strings::get("setting.input.zapper_deadzone"),
                    0.0,
                    MAX_DEAD_ZONE,
                    &mut config.dead_zone,
                );
                if config.mode == AimMode::StickRelative {
                    ui.slider(
                        strings::get("setting.input.zapper_speed"),
                        SPEED_RANGE.0,
                        SPEED_RANGE.1,
                        &mut config.speed,
                    );
                }
            }
        }
        let label = strings::get("zapper.zone");
        if let Some(_combo) = ui.begin_combo(&label, zone_name(config.zone)) {
            for zone in AimZone::ALL {
                if ui
                    .selectable_config(zone_name(zone))
                    .selected(zone == config.zone)
                    .build()
                {
                    config.zone = zone;
                }
            }
        }
        ui.checkbox(strings::get("zapper.sight"), &mut config.sight);
    }
}
