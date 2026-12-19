//! The "Accessories" section of the Controls window, drawn (lot CONTROLLER, P5b): a tab per
//! Zapper, each with only what its aim mode uses. [`crate::ui::controls::accessories`] holds
//! what it shows.

use imgui::{ItemHoveredFlags, TabItem, TabItemFlags, TableFlags, Ui};
use zax_platform::input::raw_mouse::RawMouseInfo;
use zax_settings::catalogue::SettingId;
use zax_settings::values::SettingValue;

use super::capture::draw_tag;
use super::{ACCENT, COMBO_WIDTH};
use crate::audio::UiSound;
use crate::input::zapper_aim::uses_raw_devices;
use crate::input::zapper_config::{
    AimMode, AimZone, GunArea, ZapperConfig, ZapperSlot, IR_LAYOUTS, MAX_DEAD_ZONE, SPEED_RANGE,
};
use crate::ui::controls::accessories::{self, StickView, TagContext};
use crate::ui::controls::capture::{zapper_name, CaptureTarget};
use crate::ui::controls::ControlsModel;
use crate::ui::strings;
use crate::ui::zax_ui::{play, UiFrame};

/// Side of the live stick view, in pixels.
const STICK_VIEW: f32 = 110.0;

/// What a Zapper's page asks for beyond its settings, carried out once it is drawn.
#[derive(Default)]
#[allow(clippy::struct_excessive_bools)] // one flag per button of the page
struct Asked {
    detect: bool,
    cancel_detection: bool,
    calibrate: bool,
    guide: bool,
    forget_calibration: bool,
    test: bool,
    capture: Option<CaptureTarget>,
    remove: Option<(crate::input::zapper_config::ZapperAction, usize)>,
    reset_actions: bool,
    gunmote: bool,
}

pub(super) fn draw(ui: &Ui, model: &mut ControlsModel, frame: &mut UiFrame<'_>) {
    ui.text_wrapped(strings::get("controls.zapper.intro"));
    if let Some(_bar) = ui.tab_bar("##zappers") {
        // Sent here from the "Visualiser" section: its tab is chosen, a frame late.
        let pending = model.reveal_tab_pending();
        let aimed = |model: &ControlsModel, slot: Option<ZapperSlot>| {
            pending
                && model
                    .reveal
                    .as_ref()
                    .is_some_and(|reveal| reveal.is_accessory(slot))
        };
        let flags = |wanted: bool| {
            if wanted {
                TabItemFlags::SET_SELECTED
            } else {
                TabItemFlags::empty()
            }
        };
        for slot in ZapperSlot::ALL {
            let wanted = aimed(model, Some(slot));
            if let Some(_item) = TabItem::new(zapper_name(slot))
                .flags(flags(wanted))
                .begin(ui)
            {
                if pending && !wanted {
                    continue;
                }
                if wanted {
                    model.reveal_tab_reached();
                }
                model.select_zapper(slot);
                match slot {
                    ZapperSlot::Main | ZapperSlot::Second => draw_zapper(ui, model, frame, slot),
                    ZapperSlot::Paddle => {
                        ui.text_wrapped(strings::get("controls.paddle.intro"));
                        draw_paddle(ui, model, frame);
                        draw_pachinko(ui, frame);
                    }
                    ZapperSlot::Mouse => {
                        draw_mouse(ui, model, frame);
                        draw_tablet(ui, frame);
                    }
                    ZapperSlot::Mat => draw_mat(ui, model, frame),
                    ZapperSlot::KonamiHyperShot => draw_runner(ui, model, frame),
                    ZapperSlot::ButtonBoxes => draw_boxes(ui, model, frame),
                }
            }
        }
        // Lot ROB: the robot has no control to bind, only its settings.
        if let Some(_item) = ui.tab_item(strings::get("controls.rob")) {
            draw_rob(ui, frame);
        }
        // Lot MIC: the Famicom's microphone and what hears for it.
        let wanted = aimed(model, None);
        if let Some(_item) = TabItem::new(strings::get("controls.microphone"))
            .flags(flags(wanted))
            .begin(ui)
        {
            if wanted {
                model.reveal_tab_reached();
            }
            if !pending || wanted {
                draw_microphone(ui, model, frame);
            }
        }
        // Lot FNS-MODEM: the Famicom Network System adapter's modem, an accessory with no
        // control: the server it dials, the number it answers to, its call.
        let wanted = pending && model.reveal.as_ref().is_some_and(|reveal| reveal.is_modem());
        let shot = std::env::var("ZAXNES_SHOTS_ACCESSORY").is_ok_and(|a| a == "modem");
        if let Some(_item) = TabItem::new(strings::get("controls.modem.tab"))
            .flags(flags(wanted || shot))
            .begin(ui)
        {
            if wanted {
                model.reveal_tab_reached();
            }
            if (!pending || wanted) && crate::ui::network_view::draw_modem(ui, frame.host) {
                play(frame.host, UiSound::Confirm);
            }
        }
        // Lot BARCODE: the Datach's reader and the Barcode Battler II.
        if let Some(_item) = ui.tab_item(strings::get("controls.barcode")) {
            draw_barcode(ui, model, frame);
        }
        // Lot KEYBOARDS: the Family BASIC keyboard and the Data Recorder.
        if let Some(_item) = ui.tab_item(strings::get("controls.keyboard")) {
            draw_keyboard(ui, model, frame);
        }
        // Lot NES20DB 10i: the cartridge's DIP switches and solder pads (Ctrl+D over the game).
        if let Some(_item) = ui.tab_item(strings::get("controls.cartridge")) {
            if super::super::cartridge_switches::current(frame.host).is_some() {
                super::super::cartridge_switches::draw_picture(ui, frame.host);
            } else {
                ui.text_wrapped(strings::get("cartridge_switches.none"));
            }
        }
    }
    ui.spacing();
    ui.text_disabled(strings::get("controls.accessories.later"));
}

/// Lot BARCODE (owner request, 2026-12-09): what reads a code for the games that read cards:
/// the code typed (the reader's window, Ctrl+B) or a camera, chosen here; the reader's window
/// shows what the camera sees.
fn draw_barcode(ui: &Ui, model: &mut ControlsModel, frame: &mut UiFrame<'_>) {
    ui.text_wrapped(strings::get("controls.barcode.intro"));
    ui.spacing();
    ui.text(strings::get("controls.barcode.source"));
    ui.indent();
    let camera = frame
        .host
        .settings()
        .get(SettingId::InputBarcodeCamera)
        .as_bool();
    let mut chosen = None;
    if ui.radio_button_bool(strings::get("controls.barcode.typed"), !camera) {
        chosen = Some(false);
    }
    #[cfg(feature = "camera")]
    {
        if ui.radio_button_bool(strings::get("controls.barcode.camera"), camera) {
            chosen = Some(true);
        }
        draw_barcode_camera(ui, frame, camera);
    }
    #[cfg(not(feature = "camera"))]
    {
        {
            let _disabled = ui.begin_disabled(true);
            ui.radio_button_bool(strings::get("controls.barcode.camera"), false);
        }
        ui.text_disabled(strings::get("controls.barcode.camera.unavailable"));
    }
    if let Some(on) = chosen.filter(|on| *on != camera) {
        frame.host.update_settings(|settings| {
            settings.set(SettingId::InputBarcodeCamera, SettingValue::Bool(on));
        });
    }
    ui.unindent();
    ui.spacing();
    if ui.button(strings::get("controls.barcode.open")) {
        model.barcode_requested = true;
    }
    if frame.host.reads_barcodes() {
        ui.same_line();
        ui.text_colored(ACCENT, strings::get("controls.barcode.game"));
    }
}

/// Lot KEYBOARDS (owner request, 2026-12-10): the Family BASIC keyboard (the typing mode) and
/// the Data Recorder (its tapes), and the floppy drive of the computers that have one.
fn draw_keyboard(ui: &Ui, model: &mut ControlsModel, frame: &mut UiFrame<'_>) {
    draw_keyboard_and_tape(ui, model, frame);
    draw_floppy_drive(ui, model, frame);
}

/// The keyboard's typing mode and the Data Recorder.
fn draw_keyboard_and_tape(ui: &Ui, model: &mut ControlsModel, frame: &mut UiFrame<'_>) {
    ui.text_wrapped(strings::get("controls.keyboard.intro"));
    ui.spacing();
    let host = &mut *frame.host;
    if let Some(kind) = host.typing_keyboard() {
        let mut typing = host.keyboard_typing();
        if ui.checkbox(strings::get("controls.keyboard.typing"), &mut typing) {
            host.toggle_keyboard_typing();
        }
        ui.indent();
        ui.text_disabled(strings::get(match kind {
            crate::emulation::host::TypingKeyboard::Family => "controls.keyboard.typing.detail",
            crate::emulation::host::TypingKeyboard::Subor => "controls.keyboard.typing.subor",
            crate::emulation::host::TypingKeyboard::Pec586
            | crate::emulation::host::TypingKeyboard::Bit79
            | crate::emulation::host::TypingKeyboard::Um6578
            | crate::emulation::host::TypingKeyboard::DrPcJr
            | crate::emulation::host::TypingKeyboard::Yuxing => "controls.keyboard.typing.pc",
        }));
        if host.subor_mouse().is_some() {
            ui.text_disabled(strings::get("controls.keyboard.subor_mouse"));
        }
        if host.um6578_ps2().is_some() {
            ui.text_disabled(strings::get("controls.keyboard.um6578_mouse"));
        }
        ui.unindent();
    } else {
        ui.text_disabled(strings::get("controls.keyboard.no_keyboard"));
    }
    ui.spacing();
    ui.separator();
    ui.text(strings::get("controls.keyboard.tape"));
    let status = host.tape_status();
    let Some(status) = status else {
        ui.text_disabled(strings::get("controls.keyboard.no_recorder"));
        draw_tape_folder(ui, model, frame);
        return;
    };
    let clock = |seconds: f64| {
        // Seconds of a tape: far below 2^31.
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let whole = seconds.max(0.0) as u32;
        format!("{}:{:02}", whole / 60, whole % 60)
    };
    let state = if status.recording {
        strings::format(&strings::get("controls.keyboard.recording"), &[&clock(status.seconds)])
    } else if status.playing {
        strings::format(
            &strings::get("controls.keyboard.playing"),
            &[
                &clock(status.seconds),
                &clock(status.length.unwrap_or_default()),
            ],
        )
    } else {
        strings::get("controls.keyboard.stopped")
    };
    ui.text_colored(ACCENT, state);
    let mut outcome: Option<Result<Option<std::path::PathBuf>, String>> = None;
    if ui.button(strings::get("controls.keyboard.record")) {
        outcome = Some(host.record_tape().map(|()| None));
    }
    ui.same_line();
    {
        let _disabled = ui.begin_disabled(!status.recording && !status.playing);
        if ui.button(strings::get("controls.keyboard.stop")) {
            outcome = Some(host.stop_tape());
        }
    }
    if let Some(path) = host.opened_tape().map(std::path::Path::to_path_buf) {
        let name = path
            .file_name()
            .map_or_else(String::new, |name| name.to_string_lossy().into_owned());
        if ui.selectable(format!("{name}##openedtape")) {
            outcome = Some(host.play_tape(&path).map(|()| None));
        }
    }
    for name in host.archive_tapes() {
        if ui.selectable(format!(
            "{name} {}##ziptape{name}",
            strings::get("controls.from_archive")
        )) {
            outcome = Some(host.play_archive_tape(&name).map(|()| None));
        }
    }
    let tapes = host.tape_files();
    if tapes.is_empty() && host.archive_tapes().is_empty() {
        ui.text_disabled(strings::get("controls.keyboard.no_tapes"));
    } else {
        ui.text(strings::get("controls.keyboard.play"));
        for path in &tapes {
            let name = path
                .file_stem()
                .map_or_else(String::new, |stem| stem.to_string_lossy().into_owned());
            if ui.selectable(format!("{name}##tape{}", path.display())) {
                outcome = Some(host.play_tape(path).map(|()| None));
            }
        }
    }
    match outcome {
        Some(Ok(Some(path))) => {
            let name = path
                .file_name()
                .map_or_else(String::new, |name| name.to_string_lossy().into_owned());
            host.show_notification(
                &strings::format(&strings::get("controls.keyboard.saved"), &[&name]),
                false,
            );
        }
        Some(Err(error)) => host.show_notification(&error, true),
        _ => {}
    }
    draw_tape_folder(ui, model, frame);
}

/// Lots SB2000 and MAPPERS-R: the floppy drive of a computer that has one.
fn draw_floppy_drive(ui: &Ui, model: &mut ControlsModel, frame: &mut UiFrame<'_>) {
    let host = &mut *frame.host;
    if !host.has_floppy_drive() {
        return;
    }
    ui.spacing();
    ui.separator();
    ui.text(strings::get("controls.floppy.title"));
    let mut outcome: Option<Result<(), String>> = None;
    match host.floppy_in_drive() {
        Some(path) => {
            let name = path
                .file_name()
                .map_or_else(String::new, |name| name.to_string_lossy().into_owned());
            ui.text_colored(ACCENT, name);
            if ui.button(strings::get("controls.floppy.eject")) {
                outcome = Some(host.eject_floppy());
            }
        }
        None => ui.text_disabled(strings::get("controls.floppy.empty")),
    }
    for name in host.archive_floppies() {
        if ui.selectable(format!(
            "{name} {}##zipfloppy{name}",
            strings::get("controls.from_archive")
        )) {
            outcome = Some(host.insert_archive_floppy(&name));
        }
    }
    let disks = host.floppy_files();
    if disks.is_empty() && host.archive_floppies().is_empty() {
        ui.text_disabled(strings::get("controls.floppy.no_disks"));
    } else {
        ui.text(strings::get("controls.floppy.insert"));
        for path in &disks {
            let name = path
                .file_name()
                .map_or_else(String::new, |name| name.to_string_lossy().into_owned());
            if ui.selectable(format!("{name}##floppy{}", path.display())) {
                outcome = Some(host.insert_floppy(path));
            }
        }
    }
    if let Some(Err(error)) = outcome {
        host.show_notification(&error, true);
    }
    if ui.button(strings::get("controls.floppy.folder")) {
        model.reveal_folder = Some(frame.host.floppies_folder());
    }
}

/// The button that opens the tapes' folder.
fn draw_tape_folder(ui: &Ui, model: &mut ControlsModel, frame: &UiFrame<'_>) {
    if ui.button(strings::get("controls.keyboard.folder")) {
        model.reveal_folder = Some(frame.host.tapes_folder());
    }
}

/// Lot BARCODE: the camera that reads the cards, among the system's.
#[cfg(feature = "camera")]
fn draw_barcode_camera(ui: &Ui, frame: &mut UiFrame<'_>, camera: bool) {
    let _disabled = ui.begin_disabled(!camera);
    ui.indent();
    let refresh = ui.button(strings::get("controls.barcode.camera.refresh"));
    let devices = crate::barcode_camera::listed_devices(refresh);
    let named = frame
        .host
        .settings()
        .get(SettingId::InputBarcodeCameraDevice)
        .as_text()
        .to_owned();
    match devices {
        Err(error) => {
            ui.same_line();
            ui.text_colored(
                [1.0, 0.6, 0.3, 1.0],
                strings::format(&strings::get("controls.barcode.camera.error"), &[&error]),
            );
        }
        Ok(devices) if devices.is_empty() => {
            ui.same_line();
            ui.text_disabled(strings::get("controls.barcode.camera.none"));
        }
        Ok(devices) => {
            ui.same_line();
            let shown = crate::barcode_camera::chosen_device(&named)
                .map_or_else(String::new, |device| device.name);
            ui.set_next_item_width(COMBO_WIDTH * 1.5);
            if let Some(_combo) = ui.begin_combo("##barcode_camera", &shown) {
                for device in &devices {
                    if ui
                        .selectable_config(&device.name)
                        .selected(device.name == shown)
                        .build()
                        && device.name != named
                    {
                        let name = device.name.clone();
                        frame.host.update_settings(|settings| {
                            settings.set(
                                SettingId::InputBarcodeCameraDevice,
                                SettingValue::Text(name.clone()),
                            );
                        });
                    }
                }
            }
        }
    }
    ui.text_disabled(strings::get("controls.barcode.camera.hint"));
    ui.unindent();
}

/// Lot MIC: the key and the pad control that hold the microphone, bound here as a Zapper's
/// actions are (owner request). In a game that reads it, its pad control is the microphone's:
/// a shortcut on it moves to Hotkey + control in that game.
fn draw_microphone_binding(ui: &Ui, model: &mut ControlsModel, frame: &mut UiFrame<'_>) {
    use super::shortcuts::{carry_out, draw_column_choice, draw_keyboard_cell, draw_pad_cell};
    use crate::ui::controls::shortcuts::{self as page, ShortcutLine};
    let column = page::column_in_force(
        model.shortcut_column.as_ref(),
        frame.input.pads(),
        frame.hub,
        frame.input.bindings(),
    );
    let player = page::column_player(
        &column,
        frame.input.pads(),
        frame.hub,
        frame.input.bindings(),
    );
    let tables = page::tables(
        frame.input.bindings(),
        &column,
        player,
        frame.host.zapper_ports(),
        crate::ui::controls::shortcuts::GameAccessories {
            microphone: frame.host.microphone_game(),
            pachinko: frame.host.expects_lever(),
            paddle: frame.host.has_paddle(),
        },
        crate::ui::controls::shortcuts::device_standard(&column, frame.hub),
    );
    let line = ShortcutLine {
        row: page::microphone_row(frame.input.bindings(), &column, player),
        badge: None,
    };
    ui.text_wrapped(strings::get("controls.microphone.held"));
    draw_column_choice(ui, model, frame, &column);
    let can_capture_pad = column.identity.is_some()
        || !crate::ui::controls::pads_of_type(frame.hub, frame.input.bindings(), column.pad_type)
            .is_empty();
    let mut asked = None;
    let flags = TableFlags::ROW_BG | TableFlags::BORDERS_INNER_H | TableFlags::SIZING_STRETCH_PROP;
    if let Some(_table) = ui.begin_table_with_flags("##microphone_binding", 2, flags) {
        ui.table_next_row();
        ui.table_next_column();
        ui.text_disabled(strings::get("controls.shortcuts.keyboard"));
        ui.table_next_column();
        ui.text_disabled(strings::get("controls.shortcuts.pad"));
        ui.table_next_row();
        ui.table_next_column();
        if let Some(request) = draw_keyboard_cell(ui, frame, &line, 0, 0) {
            asked = Some(request);
        }
        ui.table_next_column();
        if let Some(request) = draw_pad_cell(
            ui,
            frame,
            &line,
            &tables.now,
            &column,
            can_capture_pad,
            (0, 0),
        ) {
            asked = Some(request);
        }
    }
    if let Some(asked) = asked {
        let row = line.row.clone();
        carry_out(model, frame, &column, asked, move |_, _| Some(row.clone()));
    }
    let moved: Vec<String> = tables
        .with_microphone
        .rows
        .iter()
        .filter(|row| row.moved())
        .map(|row| row.name.clone())
        .collect();
    if !moved.is_empty() {
        ui.text_colored(
            ACCENT,
            strings::format(
                &strings::get("controls.microphone.moves"),
                &[&moved.join(", ")],
            ),
        );
    }
}

/// Lot MIC: the Famicom's microphone: what the game in play makes of it, its held action and
/// the in-game menu's row, then a shake of the pads and the machine's microphone, each with how
/// hard or how loud and what it reads now.
fn draw_microphone(ui: &Ui, model: &mut ControlsModel, frame: &mut UiFrame<'_>) {
    use crate::input::microphone::{SHAKE_RANGE, VOICE_RANGE};
    ui.text_wrapped(strings::get("controls.microphone.intro"));
    if frame.host.game_port_plan().is_some() {
        ui.text(strings::get(if frame.host.microphone_game() {
            "controls.microphone.game_uses"
        } else {
            "controls.microphone.game_ignores"
        }));
    }
    draw_microphone_binding(ui, model, frame);
    ui.separator();
    let mut config = *frame.input.bindings().microphone();
    let meter = frame.input.microphone_meter.clone();
    let mut changed = ui.checkbox(strings::get("controls.microphone.shake"), &mut config.shake);
    {
        let _disabled = ui.begin_disabled(!config.shake);
        ui.set_next_item_width(COMBO_WIDTH);
        changed |= ui
            .slider_config(
                strings::get("controls.microphone.shake_strength"),
                SHAKE_RANGE.0,
                SHAKE_RANGE.1,
            )
            .display_format("%.1f g")
            .build(&mut config.shake_strength);
        match meter.shake {
            Some(shake) => {
                let reached = shake >= config.shake_strength;
                let text = strings::format(
                    &strings::get("controls.microphone.shake_now"),
                    &[&format!("{shake:.1}")],
                );
                if reached && config.shake {
                    ui.text_colored(ACCENT, text);
                } else {
                    ui.text_disabled(text);
                }
            }
            None => ui.text_disabled(strings::get("controls.microphone.no_sensor")),
        }
    }
    ui.spacing();
    changed |= ui.checkbox(strings::get("controls.microphone.voice"), &mut config.voice);
    {
        let _disabled = ui.begin_disabled(!config.voice);
        ui.set_next_item_width(COMBO_WIDTH);
        changed |= ui
            .slider_config(
                strings::get("controls.microphone.voice_level"),
                VOICE_RANGE.0,
                VOICE_RANGE.1,
            )
            .display_format("%.2f")
            .build(&mut config.voice_level);
        if let Some(error) = &meter.voice_error {
            ui.text_colored(
                [1.0, 0.45, 0.2, 1.0],
                strings::format(&strings::get("controls.microphone.voice_error"), &[error]),
            );
        } else if let Some(voice) = meter.voice {
            let colour = if voice >= config.voice_level {
                ACCENT
            } else {
                [0.6, 0.6, 0.6, 1.0]
            };
            let _bar = ui.push_style_color(imgui::StyleColor::PlotHistogram, colour);
            imgui::ProgressBar::new(voice.clamp(0.0, 1.0))
                .size([COMBO_WIDTH, 0.0])
                .overlay_text(format!("{voice:.2}"))
                .build(ui);
        }
    }
    if changed {
        frame
            .input
            .edit(|bindings, _, _| bindings.set_microphone(config));
    }
}

/// The switches and the strengths of the robot's room, in the order they are shown.
const ROB_ROOM: [SettingId; 8] = [
    SettingId::VideoRobRoom,
    SettingId::VideoRobTv,
    SettingId::VideoRobTvScreen,
    SettingId::VideoRobRoomLight,
    SettingId::VideoRobTvLight,
    SettingId::VideoRobFlashLight,
    SettingId::VideoRobStemMarker,
    SettingId::VideoRobInvertTurn,
];

/// Lot ROB: R.O.B.'s page: whether it stands in front of the games made for it, what the game
/// in play has, then its room and its light (the options `video.rob_*`).
fn draw_rob(ui: &Ui, frame: &mut UiFrame<'_>) {
    ui.text_wrapped(strings::get("controls.rob.intro"));
    ui.spacing();
    let enabled = strings::get("controls.rob.enabled");
    draw_rob_setting(ui, frame, SettingId::VideoRobEnabled, &enabled);
    if frame.host.game_port_plan().is_some() {
        ui.text(strings::format(
            &strings::get("controls.rob.now"),
            &[&crate::ui::controls::rob_name(frame.host.game_rob())],
        ));
        ui.same_line();
        ui.text_disabled(strings::get("controls.rob.per_game"));
    }
    {
        // The camera's controls (pad, keys) on the robot's view: a command, also in the Video
        // menu and among the shortcuts.
        use crate::emulation::commands::{Command, CommandArgs};
        let args = CommandArgs::default();
        let _disabled =
            ui.begin_disabled(!frame.host.can_execute(Command::ToggleRobotCamera, &args));
        let mut on = frame.host.is_checked(Command::ToggleRobotCamera);
        if ui.checkbox(strings::get("cmd.video.robot_camera"), &mut on) {
            frame.host.enqueue(Command::ToggleRobotCamera, args);
        }
    }
    draw_rob_hand_and_speed(ui, frame);
    ui.separator();
    ui.text(strings::get("controls.rob.room"));
    for id in ROB_ROOM {
        // The options' own names, without the "R.O.B.: " they start with elsewhere.
        let label = strings::get(&format!("setting.{}", id.key()));
        let label = label
            .split_once(": ")
            .map_or(label.as_str(), |(_, rest)| rest);
        draw_rob_setting(ui, frame, id, label);
    }
    ui.spacing();
    ui.text_disabled(strings::get("controls.rob.help"));
}

/// The hand without the mouse (a command, bound among the shortcuts), then the motors' speed,
/// with the warning that anything but 1 is not the real robot's.
fn draw_rob_hand_and_speed(ui: &Ui, frame: &mut UiFrame<'_>) {
    use crate::emulation::commands::{Command, CommandArgs};
    let args = CommandArgs::default();
    {
        let _disabled = ui.begin_disabled(!frame.host.can_execute(Command::RobPutBack, &args));
        if ui.button(strings::get("cmd.emulation.rob_put_back")) {
            frame.host.enqueue(Command::RobPutBack, args);
        }
    }
    ui.same_line();
    ui.text_disabled(strings::get("controls.rob.put_back.help"));

    let mut speed = frame
        .host
        .settings()
        .get(SettingId::VideoRobSpeed)
        .as_float();
    ui.set_next_item_width(COMBO_WIDTH);
    if ui
        .slider_config(strings::get("controls.rob.speed"), 1.0, 4.0)
        .display_format("x%.1f")
        .build(&mut speed)
    {
        let value = SettingValue::Float((speed * 2.0).round() / 2.0);
        frame
            .host
            .update_settings(|model| model.set(SettingId::VideoRobSpeed, value));
    }
    if speed > 1.0 {
        ui.text_colored(
            [1.0, 0.45, 0.2, 1.0],
            strings::get("controls.rob.speed.warning"),
        );
    } else {
        ui.text_disabled(strings::get("controls.rob.speed.real"));
    }
}

/// One of the robot's settings: a check box, or a strength from 0 to 3.
fn draw_rob_setting(ui: &Ui, frame: &mut UiFrame<'_>, id: SettingId, label: &str) {
    let value = frame.host.settings().get(id);
    let changed = if let SettingValue::Float(mut strength) = value {
        ui.set_next_item_width(COMBO_WIDTH);
        ui.slider_config(label, 0.0, 3.0)
            .display_format("%.1f")
            .build(&mut strength)
            .then_some(SettingValue::Float((strength * 10.0).round() / 10.0))
    } else {
        let mut on = value.as_bool();
        ui.checkbox(label, &mut on)
            .then_some(SettingValue::Bool(on))
    };
    if let Some(value) = changed {
        frame.host.update_settings(|model| model.set(id, value));
    }
}

/// The side of a sight's picture in the window that chooses one.
const SIGHT_THUMBNAIL: f32 = 72.0;
/// How many sights a row of that window shows.
const SIGHTS_A_ROW: usize = 6;

/// The sight's picture: a button that says which one, and the window it opens, with every
/// picture of the `crosshairs` folder to click on.
fn draw_crosshair_choice(ui: &Ui, config: &mut ZapperConfig, frame: &mut UiFrame<'_>) {
    let title = format!(
        "{}###crosshairs",
        strings::get("controls.zapper.crosshair.title")
    );
    let shown = crate::ui::crosshairs::label(&config.crosshair);
    let user_data = frame.host.paths().root.clone();
    {
        let _disabled = ui.begin_disabled(!config.sight);
        ui.same_line();
        if ui.button(format!(
            "{}: {shown}###crosshair",
            strings::get("controls.zapper.crosshair")
        )) {
            // The folder as it is now: the player may just have put a file there.
            frame.host.crosshairs.scan(&user_data);
            ui.open_popup(&title);
        }
    }
    ui.modal_popup_config(&title)
        .always_auto_resize(true)
        .build(|| {
            let folder = crate::ui::crosshairs::folder(&user_data);
            ui.text(strings::format(
                &strings::get("controls.zapper.crosshair.help"),
                &[&folder.display().to_string()],
            ));
            ui.spacing();
            // The player's colour (the default), then the cross drawn by the program.
            for value in ["", zax_ports::sights::BUILT_IN_CROSS] {
                if ui
                    .selectable_config(crate::ui::crosshairs::label(value))
                    .selected(config.crosshair == value)
                    .build()
                {
                    value.clone_into(&mut config.crosshair);
                    ui.close_current_popup();
                }
            }
            ui.separator();
            let sights = frame.host.crosshairs.all().to_vec();
            if sights.is_empty() {
                ui.text_disabled(strings::get("controls.zapper.crosshair.none"));
            }
            for (index, sight) in sights.iter().enumerate() {
                if index % SIGHTS_A_ROW != 0 {
                    ui.same_line();
                }
                // The picture within the thumbnail, its shape kept.
                let fit = SIGHT_THUMBNAIL / sight.size[0].max(sight.size[1]).max(1.0);
                let size = [sight.size[0] * fit, sight.size[1] * fit];
                let chosen = sight.name.eq_ignore_ascii_case(&config.crosshair);
                let _mark = chosen.then(|| ui.push_style_color(imgui::StyleColor::Button, ACCENT));
                if ui
                    .image_button_config(
                        format!("##sight_{index}"),
                        imgui::TextureId::new(sight.id),
                        size,
                    )
                    .build()
                {
                    config.crosshair.clone_from(&sight.name);
                    ui.close_current_popup();
                }
                if ui.is_item_hovered() {
                    ui.tooltip_text(&sight.name);
                }
            }
            ui.separator();
            if ui.button(strings::get("controls.zapper.crosshair.refresh")) {
                frame.host.crosshairs.scan(&user_data);
            }
            ui.same_line();
            if ui.button(strings::get("controls.zapper.crosshair.close")) {
                ui.close_current_popup();
            }
        });
}

/// The Super NES mouse: what moves it, and how fast.
fn draw_mouse(ui: &Ui, model: &mut ControlsModel, frame: &mut UiFrame<'_>) {
    let slot = ZapperSlot::Mouse;
    let before = frame.input.bindings().zapper(slot).clone();
    let mut config = before.clone();
    // The pointer or a device of its own: nothing else moves a mouse.
    if !matches!(config.mode, AimMode::System | AimMode::Raw) {
        config.mode = AimMode::System;
    }
    ui.text_wrapped(strings::get("controls.mouse.intro"));
    let raw: Vec<RawMouseInfo> = if config.mode == AimMode::Raw {
        frame.host.zapper_aimer.raw_mice().devices()
    } else {
        Vec::new()
    };
    let mut asked = Asked::default();
    ui.set_next_item_width(COMBO_WIDTH);
    if let Some(_combo) = ui.begin_combo(
        strings::get("controls.mouse.source"),
        accessories::mode_name(config.mode),
    ) {
        for mode in [AimMode::System, AimMode::Raw] {
            if ui
                .selectable_config(accessories::mode_name(mode))
                .selected(mode == config.mode)
                .build()
            {
                config.mode = mode;
            }
        }
    }
    if config.mode == AimMode::Raw {
        draw_raw(ui, &mut config, frame, &raw, None, &mut asked);
    }
    ui.set_next_item_width(COMBO_WIDTH);
    let (slowest, fastest) = crate::input::zapper_config::SPEED_RANGE;
    ui.slider(
        strings::get("controls.mouse.speed"),
        slowest,
        fastest,
        &mut config.speed,
    );
    if config != before {
        frame
            .input
            .edit(|bindings, _, _| bindings.set_zapper(slot, config.clone()));
    }
    // Neither a calibration nor an aim test: a mouse reports how far it moved.
    asked.calibrate = false;
    asked.forget_calibration = false;
    carry_out(model, frame, slot, &config, asked);
}

/// The mat: its twelve buttons, each on a key or a button of a pad.
fn draw_mat(ui: &Ui, model: &mut ControlsModel, frame: &mut UiFrame<'_>) {
    let slot = ZapperSlot::Mat;
    let config = frame.input.bindings().zapper(slot).clone();
    ui.text_wrapped(strings::get("controls.mat.intro"));
    let mut asked = Asked::default();
    draw_actions(ui, &config, frame, slot, &[], &mut asked);
    carry_out(model, frame, slot, &config, asked);
}

/// The paddle's tab (owner request, 2026-12-09): what turns the knob, one of three (player
/// one's L2 and R2, an axis of a chosen pad or joystick, a chosen `RawInput` mouse) with only
/// that source's settings, then its button.
#[allow(clippy::too_many_lines)] // one block per source, each short
fn draw_paddle(ui: &Ui, model: &mut ControlsModel, frame: &mut UiFrame<'_>) {
    use crate::input::paddle::{knob_of_axis, KnobSource, RAW_SPEED_RANGE, SPEED_RANGE};
    use crate::input::zapper_config::axis_value;
    let mut paddle = frame.input.bindings().paddle().clone();
    let name =
        |source: KnobSource| strings::get(&format!("controls.paddle.source.{}", source.key()));
    let mut changed = false;
    ui.set_next_item_width(COMBO_WIDTH);
    if let Some(_combo) =
        ui.begin_combo(strings::get("controls.paddle.source"), name(paddle.source))
    {
        for source in KnobSource::ALL {
            if ui
                .selectable_config(name(source))
                .selected(source == paddle.source)
                .build()
            {
                paddle.source = source;
                changed = true;
            }
        }
    }
    ui.text_disabled(strings::get(&format!(
        "controls.paddle.source.{}.help",
        paddle.source.key()
    )));
    match paddle.source {
        KnobSource::Triggers => {
            ui.set_next_item_width(COMBO_WIDTH);
            changed |= ui
                .slider_config(
                    strings::get("controls.paddle.speed"),
                    SPEED_RANGE.0,
                    SPEED_RANGE.1,
                )
                .display_format("%.1f")
                .build(&mut paddle.speed);
            if ui.is_item_hovered() {
                ui.tooltip_text(strings::get("controls.paddle.speed.help"));
            }
        }
        KnobSource::Axis => {
            // The device: player one's pad, or one of the connected pads and joysticks.
            let player_one = frame
                .input
                .pads()
                .device(frame.hub, 0)
                .map(|device| device.display_name().to_owned());
            let first = strings::format(
                &strings::get("controls.paddle.device.player_one"),
                &[player_one.as_deref().unwrap_or("-")],
            );
            let mut choices = vec![(String::new(), first)];
            for device in frame.hub.devices() {
                choices.push((
                    device.identity().to_owned(),
                    device.display_name().to_owned(),
                ));
            }
            let shown = choices
                .iter()
                .find(|(identity, _)| identity.eq_ignore_ascii_case(&paddle.axis_device))
                .map_or_else(|| paddle.axis_device.clone(), |(_, label)| label.clone());
            ui.set_next_item_width(COMBO_WIDTH);
            if let Some(_combo) = ui.begin_combo(strings::get("controls.paddle.device"), &shown) {
                for (index, (identity, label)) in choices.iter().enumerate() {
                    if ui
                        .selectable_config(format!("{label}##device_{index}"))
                        .selected(identity.eq_ignore_ascii_case(&paddle.axis_device))
                        .build()
                    {
                        paddle.axis_device.clone_from(identity);
                        changed = true;
                    }
                }
            }
            let device = if paddle.axis_device.is_empty() {
                frame.input.pads().device(frame.hub, 0)
            } else {
                frame
                    .hub
                    .devices()
                    .iter()
                    .find(|pad| pad.identity().eq_ignore_ascii_case(&paddle.axis_device))
                    .map(AsRef::as_ref)
            };
            // The axis, each with where it is now, so that the one that moves is seen.
            let axes = accessories::axis_choices(device);
            let live = |index: i32| device.map_or(0.0, |device| axis_value(device, index));
            let current = axes
                .iter()
                .find(|(index, _)| *index == paddle.axis)
                .map_or_else(String::new, |(_, label)| label.clone());
            ui.set_next_item_width(COMBO_WIDTH);
            if let Some(_combo) = ui.begin_combo(strings::get("controls.paddle.axis"), &current) {
                for (index, label) in &axes {
                    if ui
                        .selectable_config(format!("{label}  ({:+.2})##axis_{index}", live(*index)))
                        .selected(*index == paddle.axis)
                        .build()
                    {
                        paddle.axis = *index;
                        changed = true;
                    }
                }
            }
            changed |= ui.checkbox(strings::get("controls.paddle.invert"), &mut paddle.invert);
            let knob = knob_of_axis(live(paddle.axis), paddle.invert);
            imgui::ProgressBar::new(knob)
                .overlay_text(strings::get("controls.paddle.knob_now"))
                .size([COMBO_WIDTH, 0.0])
                .build(ui);
            if device.is_none() {
                ui.text_disabled(strings::get("controls.pads.none_connected"));
            }
        }
        KnobSource::Raw => {
            let devices = frame.host.zapper_aimer.raw_mice().devices();
            let mut choices = vec![(String::new(), strings::get("controls.zapper.raw.all"))];
            choices.extend(devices.iter().map(|device| {
                (
                    device.id.clone(),
                    crate::input::raw_names::of(&device.id, &devices),
                )
            }));
            let shown = choices
                .iter()
                .find(|(id, _)| *id == paddle.raw_device)
                .map_or_else(|| paddle.raw_device.clone(), |(_, label)| label.clone());
            ui.set_next_item_width(COMBO_WIDTH);
            if let Some(_combo) = ui.begin_combo(strings::get("controls.zapper.raw.device"), &shown)
            {
                for (index, (id, label)) in choices.iter().enumerate() {
                    if ui
                        .selectable_config(format!("{label}##raw_{index}"))
                        .selected(*id == paddle.raw_device)
                        .build()
                    {
                        paddle.raw_device.clone_from(id);
                        changed = true;
                    }
                    if !id.is_empty() && ui.is_item_hovered() {
                        ui.tooltip_text(id);
                    }
                }
            }
            if devices.is_empty() {
                ui.text_disabled(strings::get("controls.zapper.raw.none"));
            }
            ui.set_next_item_width(COMBO_WIDTH);
            changed |= ui
                .slider_config(
                    strings::get("controls.paddle.raw_speed"),
                    RAW_SPEED_RANGE.0,
                    RAW_SPEED_RANGE.1,
                )
                .display_format("%.1f")
                .build(&mut paddle.raw_speed);
        }
    }
    if changed {
        frame
            .input
            .edit(|bindings, _, _| bindings.set_paddle(paddle));
    }

    // The button: what the player binds, else A of player one's pad (and the chosen mouse's
    // left button).
    ui.spacing();
    let slot = ZapperSlot::Paddle;
    let mut config = frame.input.bindings().zapper(slot).clone();
    config.mode = AimMode::System;
    let context = TagContext {
        pads: frame.input.pads(),
        hub: frame.hub,
        raw: &[],
    };
    let mut rows = accessories::action_rows(&config, &context).to_vec();
    rows.truncate(1);
    let chosen = config.has_chosen_actions(config.mode.family());
    if let Some(row) = rows.first_mut() {
        row.name = strings::get("controls.paddle.button");
        if !chosen {
            row.cells.clear();
        }
    }
    if !chosen {
        ui.text_disabled(strings::get("controls.paddle.button.default"));
    }
    let mut asked = Asked::default();
    draw_action_rows(ui, &config, slot, &rows, &mut asked);
    carry_out(model, frame, slot, &config, asked);
}

/// The Coconuts pachinko controller, in the paddle's tab (owner request): whether the games made
/// for it get it, and what pulls its lever.
fn draw_pachinko(ui: &Ui, frame: &mut UiFrame<'_>) {
    use crate::input::pachinko::LeverSource;
    ui.separator();
    ui.text_colored(ACCENT, strings::get("controls.pachinko"));
    ui.text_wrapped(strings::get("controls.pachinko.intro"));
    if frame.host.game_port_plan().is_some() && frame.host.expects_pachinko() {
        ui.text(strings::get("controls.pachinko.game_uses"));
    }
    ui.text_wrapped(strings::get("controls.pachinko.abl"));
    if frame.host.game_port_plan().is_some() && frame.host.expects_abl_pinball() {
        ui.text(strings::get("controls.pachinko.abl_game"));
    }
    let mut config = frame.input.bindings().pachinko();
    let mut plugged = !config.off;
    let mut changed = ui.checkbox(strings::get("controls.pachinko.plugged"), &mut plugged);
    config.off = !plugged;
    {
        let _disabled = ui.begin_disabled(config.off);
        let name = |source: LeverSource| {
            strings::get(&format!("controls.pachinko.lever.{}", source.key()))
        };
        ui.set_next_item_width(COMBO_WIDTH);
        if let Some(_combo) =
            ui.begin_combo(strings::get("controls.pachinko.lever"), name(config.lever))
        {
            for source in LeverSource::ALL {
                if ui
                    .selectable_config(name(source))
                    .selected(source == config.lever)
                    .build()
                {
                    config.lever = source;
                    changed = true;
                }
            }
        }
        ui.text_disabled(strings::get(&format!(
            "controls.pachinko.lever.{}.help",
            config.lever.key()
        )));
    }
    if changed {
        frame
            .input
            .edit(|bindings, _, _| bindings.set_pachinko(config));
        play(frame.host, UiSound::Confirm);
    }
}

/// The Oeka Kids tablet, in the mouse's tab (owner request: no tab of its own): whether the
/// games made for it get it; its pen is the pointer, its button the left mouse button.
fn draw_tablet(ui: &Ui, frame: &mut UiFrame<'_>) {
    ui.separator();
    ui.text_colored(ACCENT, strings::get("controls.tablet"));
    ui.text_wrapped(strings::get("controls.tablet.intro"));
    if frame.host.game_port_plan().is_some() && frame.host.expects_tablet() {
        ui.text(strings::get("controls.tablet.game_uses"));
    }
    let mut plugged = frame.input.bindings().tablet();
    if ui.checkbox(strings::get("controls.tablet.plugged"), &mut plugged) {
        frame
            .input
            .edit(|bindings, _, _| bindings.set_tablet(plugged));
        play(frame.host, UiSound::Confirm);
    }
}

/// The boxes of buttons on the expansion port (Party Tap, Exciting Boxing, Jissen Mahjong): a
/// sub-tab each, its buttons bound as the mat's are; one bound to nothing has its default.
fn draw_boxes(ui: &Ui, model: &mut ControlsModel, frame: &mut UiFrame<'_>) {
    use crate::input::zapper_config::{box_default, BUTTON_BOXES};
    use crate::ui::controls::capture::box_key;
    let slot = ZapperSlot::ButtonBoxes;
    let config = frame.input.bindings().zapper(slot).clone();
    ui.text_wrapped(strings::get("controls.boxes.intro"));
    let in_play = frame.host.expected_button_box();
    let context = TagContext {
        pads: frame.input.pads(),
        hub: frame.hub,
        raw: &[],
    };
    let mut asked = Asked::default();
    // Sent here from the "Visualiser" section: the box of the game is chosen.
    let chosen = model
        .reveal
        .as_mut()
        .filter(|reveal| !reveal.tab_pending)
        .is_some_and(|reveal| std::mem::take(&mut reveal.box_pending));
    if let Some(_bar) = ui.tab_bar("##boxes") {
        for (device, start) in BUTTON_BOXES {
            let key = box_key(device);
            let flags = if chosen && in_play == Some(device) {
                TabItemFlags::SET_SELECTED
            } else {
                TabItemFlags::empty()
            };
            if let Some(_item) = TabItem::new(strings::get(&format!("controls.box.{key}")))
                .flags(flags)
                .begin(ui)
            {
                ui.text_wrapped(strings::get(&format!("controls.box.{key}.intro")));
                if in_play == Some(device) {
                    ui.text_colored(ACCENT, strings::get("controls.boxes.game_uses"));
                }
                let rows = accessories::box_rows(&config, &context, device);
                for (button, row) in rows.iter().enumerate() {
                    if row.cells.is_empty() {
                        let place = start + u8::try_from(button).unwrap_or(0);
                        let default: Vec<String> = box_default(place)
                            .iter()
                            .map(|trigger| accessories::trigger_text(trigger, &config, &context))
                            .collect();
                        ui.text_disabled(format!("{}: {}", row.name, default.join(", ")));
                    }
                }
                draw_action_rows(ui, &config, slot, &rows, &mut asked);
            }
        }
    }
    carry_out(model, frame, slot, &config, asked);
}

/// The Konami Hyper Shot (Hyper Olympic, Hyper Sports): whether the games made for it get it,
/// and its four buttons; one bound to nothing is the B or A of its player's pad.
fn draw_runner(ui: &Ui, model: &mut ControlsModel, frame: &mut UiFrame<'_>) {
    let slot = ZapperSlot::KonamiHyperShot;
    let config = frame.input.bindings().zapper(slot).clone();
    ui.text_wrapped(strings::get("controls.runner.intro"));
    if frame.host.game_port_plan().is_some() {
        ui.text(strings::get(if frame.host.expects_konami_hyper_shot() {
            "controls.runner.game_uses"
        } else {
            "controls.runner.game_ignores"
        }));
    }
    let mut plugged = frame.input.bindings().konami_hyper_shot();
    if ui.checkbox(strings::get("controls.runner.plugged"), &mut plugged) {
        frame
            .input
            .edit(|bindings, _, _| bindings.set_konami_hyper_shot(plugged));
        play(frame.host, UiSound::Confirm);
    }
    let _disabled = ui.begin_disabled(!plugged);
    for button in crate::input::zapper_config::RunnerButton::ALL {
        if config
            .actions()
            .of(crate::input::zapper_config::ZapperAction::Runner(button))
            .is_empty()
        {
            ui.text_disabled(format!(
                "{}: {}",
                crate::ui::controls::capture::zapper_action_name(
                    crate::input::zapper_config::ZapperAction::Runner(button)
                ),
                accessories::runner_default(button)
            ));
        }
    }
    let mut asked = Asked::default();
    draw_actions(ui, &config, frame, slot, &[], &mut asked);
    carry_out(model, frame, slot, &config, asked);
}

/// What the gun itself is: how far around its aim it sees light and, for the main Zapper,
/// whether it is a Bandai Hyper Shot in the game that asks for one.
fn draw_gun(ui: &Ui, config: &mut ZapperConfig, slot: ZapperSlot) {
    let mut reach = i32::from(config.light_reach);
    ui.set_next_item_width(COMBO_WIDTH);
    if ui.slider(
        strings::get("controls.zapper.reach"),
        0,
        i32::from(crate::input::zapper_config::MOST_REACH),
        &mut reach,
    ) {
        config.light_reach = u8::try_from(reach).unwrap_or(0);
    }
    if ui.is_item_hovered() {
        ui.tooltip_text(strings::get("controls.zapper.reach.help"));
    }
    if slot == ZapperSlot::Main {
        ui.checkbox(
            strings::get("controls.zapper.hyper_shot"),
            &mut config.hyper_shot,
        );
        if ui.is_item_hovered() {
            ui.tooltip_text(strings::get("controls.zapper.hyper_shot.help"));
        }
    }
}

fn draw_zapper(ui: &Ui, model: &mut ControlsModel, frame: &mut UiFrame<'_>, slot: ZapperSlot) {
    let before = frame.input.bindings().zapper(slot).clone();
    let mut config = before.clone();
    let raw: Vec<RawMouseInfo> = if uses_raw_devices(&config) {
        frame.host.zapper_aimer.raw_mice().devices()
    } else {
        Vec::new()
    };
    // What the device chosen reported so far: a point of the screen (a gun) or steps (a mouse).
    let reports_point = if config.mode == AimMode::Raw && !config.raw_device.is_empty() {
        frame
            .host
            .zapper_aimer
            .raw_mice()
            .reports_point(&config.raw_device)
    } else {
        None
    };
    let mut asked = Asked::default();

    ui.set_next_item_width(COMBO_WIDTH);
    if let Some(_combo) = ui.begin_combo(
        strings::get("controls.zapper.mode"),
        accessories::mode_name(config.mode),
    ) {
        for mode in AimMode::ALL {
            if ui
                .selectable_config(accessories::mode_name(mode))
                .selected(mode == config.mode)
                .build()
            {
                config.mode = mode;
            }
        }
    }
    ui.text_disabled(accessories::mode_help(config.mode));

    match config.mode {
        AimMode::System | AimMode::Touch => {}
        AimMode::Raw => draw_raw(
            ui,
            &mut config,
            frame,
            &raw,
            Some(reports_point),
            &mut asked,
        ),
        AimMode::StickAbsolute | AimMode::StickRelative => {
            draw_stick(ui, model, &mut config, frame, slot, &mut asked);
        }
        AimMode::WiiRemote => {
            draw_remote(ui, &mut config, frame, &mut asked);
            asked.gunmote = ui.button(strings::get("controls.zapper.gunmote"));
            ui.same_line();
            ui.text_disabled(strings::get("controls.zapper.gunmote.help"));
            if let Some(result) = &model.gunmote_result {
                ui.text_colored(ACCENT, result);
            }
        }
    }

    if accessories::has_zone(config.mode) {
        ui.set_next_item_width(COMBO_WIDTH);
        if let Some(_combo) = ui.begin_combo(
            strings::get("controls.zapper.zone"),
            accessories::zone_name(config.zone),
        ) {
            for zone in AimZone::ALL {
                if ui
                    .selectable_config(accessories::zone_name(zone))
                    .selected(zone == config.zone)
                    .build()
                {
                    config.zone = zone;
                }
            }
        }
        ui.text_disabled(accessories::zone_help(config.zone));
        if config.mode == AimMode::Raw {
            ui.text_disabled(strings::get("controls.zapper.zone.gun"));
        }
        ui.checkbox(strings::get("controls.zapper.sight"), &mut config.sight);
        draw_crosshair_choice(ui, &mut config, frame);
    }
    // The system pointer has its cursor; in full screen with the pointer hidden, the sight is
    // drawn in its place.
    if config.mode.is_pointer() {
        ui.checkbox(strings::get("controls.zapper.sight"), &mut config.sight);
        draw_crosshair_choice(ui, &mut config, frame);
        if config.mode == AimMode::System {
            ui.text_disabled(strings::get("controls.zapper.sight.pointer"));
        }
    }
    if slot.is_zapper() {
        draw_gun(ui, &mut config, slot);
    }

    ui.separator();
    draw_actions(ui, &config, frame, slot, &raw, &mut asked);
    ui.separator();
    asked.test = ui.button(strings::get("controls.zapper.test"));
    ui.same_line();
    ui.text_disabled(strings::get("controls.zapper.test.help"));

    // Step 2, not in this lot: shown, greyed.
    ui.separator();
    {
        let _disabled = ui.begin_disabled(true);
        ui.text(strings::get("controls.zapper.feedback"));
        let mut off = false;
        ui.checkbox(strings::get("controls.zapper.feedback.recoil"), &mut off);
        ui.checkbox(strings::get("controls.zapper.feedback.hotr"), &mut off);
    }

    if config != before {
        frame
            .input
            .edit(|bindings, _, _| bindings.set_zapper(slot, config.clone()));
    }
    carry_out(model, frame, slot, &config, asked);
}

fn carry_out(
    model: &mut ControlsModel,
    frame: &mut UiFrame<'_>,
    slot: ZapperSlot,
    config: &ZapperConfig,
    asked: Asked,
) {
    if asked.cancel_detection {
        model.cancel_detection();
    }
    if asked.detect {
        let device = accessories::aiming_pad(config, frame.input.pads(), frame.hub);
        if let Some(device) = device {
            model.begin_detection(slot, device);
        }
    }
    if asked.calibrate {
        // A Wii Remote aims at targets inside the screen; a gun, at the screen's corners.
        let margin = if config.mode == AimMode::WiiRemote {
            config.calibration_margin
        } else {
            0.0
        };
        model.begin_calibration_within(slot, config.calibration_key(), margin);
    }
    if asked.guide {
        model.begin_emitter_guide(config.ir_layout);
    }
    if asked.forget_calibration {
        let device = config.calibration_key().to_owned();
        frame
            .input
            .edit(|bindings, _, _| bindings.set_gun_calibration(&device, None));
    }
    if asked.test {
        model.begin_aim_test(slot);
    }
    if asked.gunmote {
        model.gunmote_ask = Some(slot);
    }
    if let Some((for_slot, folder)) = model.gunmote_folder.take() {
        model.gunmote_result = Some(import_gunmote(frame, for_slot, &folder));
    }
    if let Some((action, index)) = asked.remove {
        frame.input.edit(|bindings, _, _| {
            bindings.edit_zapper(slot, |config| {
                accessories::remove_trigger(config, action, index);
            });
        });
    }
    if asked.reset_actions {
        frame.input.edit(|bindings, _, _| {
            bindings.edit_zapper(slot, |config| config.reset_actions(config.mode.family()));
        });
        play(frame.host, UiSound::Confirm);
    }
    if let Some(target) = asked.capture {
        model.begin(target, frame.input.bindings(), frame.hub);
    }
}

/// A gun or a mouse of its own: its device, and the calibration of a gun that reports a point
/// of the screen. `gun` is what the device chosen reported so far (a point or steps, none
/// before it reported anything), for a Zapper; none for the SNES mouse, which has no
/// calibration.
fn draw_raw(
    ui: &Ui,
    config: &mut ZapperConfig,
    frame: &UiFrame<'_>,
    raw: &[RawMouseInfo],
    gun: Option<Option<bool>>,
    asked: &mut Asked,
) {
    let (selected, choices) = accessories::raw_choices(config, raw);
    let shown = choices
        .get(selected)
        .map_or_else(String::new, |(_, name)| name.clone());
    ui.set_next_item_width(COMBO_WIDTH);
    if let Some(_combo) = ui.begin_combo(strings::get("controls.zapper.raw.device"), &shown) {
        for (index, (id, name)) in choices.iter().enumerate() {
            if ui
                .selectable_config(format!("{name}##raw_{index}"))
                .selected(index == selected)
                .build()
            {
                config.raw_device.clone_from(id);
            }
            if !id.is_empty() && ui.is_item_hovered() {
                ui.tooltip_text(id);
            }
        }
    }
    if raw.is_empty() {
        ui.text_disabled(strings::get("controls.zapper.raw.none"));
    }
    let Some(reports_point) = gun else {
        return;
    };
    let precise = !config.raw_device.is_empty();
    // What the device is decides whether there is anything to calibrate (owner report,
    // 2026-12-09: the calibration was offered to a mouse, which cannot be calibrated).
    let kind = if !precise {
        "controls.zapper.raw.kind.all"
    } else {
        match reports_point {
            Some(true) => "controls.zapper.raw.kind.point",
            Some(false) => "controls.zapper.raw.kind.steps",
            None => "controls.zapper.raw.kind.unknown",
        }
    };
    ui.text_wrapped(strings::get(kind));
    // What the gun's own setting covers: the whole screen, or a centred 4:3 area.
    if precise && reports_point != Some(false) {
        let name =
            |area: GunArea| strings::get(&format!("controls.zapper.gun_area.{}", area.key()));
        ui.set_next_item_width(COMBO_WIDTH);
        if let Some(_combo) = ui.begin_combo(
            strings::get("controls.zapper.gun_area"),
            name(config.gun_area),
        ) {
            for area in GunArea::ALL {
                if ui
                    .selectable_config(name(area))
                    .selected(area == config.gun_area)
                    .build()
                {
                    config.gun_area = area;
                }
            }
        }
        ui.text_disabled(strings::get("controls.zapper.gun_area.help"));
    }
    let calibrated = precise
        && frame
            .input
            .bindings()
            .gun_calibration(&config.raw_device)
            .is_some();
    // A mouse has nothing to calibrate; a calibration kept from before can still be forgotten.
    if precise && reports_point == Some(false) && !calibrated {
        return;
    }
    let disabled = ui.begin_disabled(!precise);
    asked.calibrate = ui.button(strings::get("controls.zapper.calibrate"));
    drop(disabled);
    if !precise && ui.is_item_hovered_with_flags(ItemHoveredFlags::ALLOW_WHEN_DISABLED) {
        ui.tooltip_text(strings::get("controls.zapper.calibrate.choose"));
    }
    if precise {
        ui.same_line();
        if calibrated {
            ui.text_colored(ACCENT, strings::get("controls.zapper.calibrated"));
            ui.same_line();
            asked.forget_calibration =
                ui.small_button(strings::get("controls.zapper.calibration.forget"));
        } else {
            ui.text_disabled(strings::get("controls.zapper.not_calibrated"));
        }
    }
    ui.text_disabled(strings::get("controls.zapper.calibrate.how"));
}

/// A Wii Remote: its pad, the emitters around the screen, the camera's sensitivity, the
/// calibration and the live view of what the camera sees.
fn draw_remote(ui: &Ui, config: &mut ZapperConfig, frame: &UiFrame<'_>, asked: &mut Asked) {
    let (selected, choices) = accessories::pad_choices(config, frame.input.pads(), frame.hub);
    let shown = choices
        .get(selected)
        .map_or_else(String::new, |choice| choice.label.clone());
    ui.set_next_item_width(COMBO_WIDTH);
    if let Some(_combo) = ui.begin_combo(strings::get("controls.zapper.pad"), &shown) {
        for (index, choice) in choices.iter().enumerate() {
            if ui
                .selectable_config(format!("{}##remote_{index}", choice.label))
                .selected(index == selected)
                .build()
            {
                config.pad = choice.pad.clone();
            }
        }
    }
    ui.set_next_item_width(COMBO_WIDTH);
    if let Some(_combo) = ui.begin_combo(
        strings::get("controls.zapper.ir.layout"),
        accessories::ir_layout_name(config.ir_layout),
    ) {
        for layout in IR_LAYOUTS {
            if ui
                .selectable_config(accessories::ir_layout_name(layout))
                .selected(layout == config.ir_layout)
                .build()
            {
                config.ir_layout = layout;
            }
        }
    }
    ui.same_line();
    asked.guide = ui.button(strings::get("controls.zapper.ir.guide"));
    ui.text_disabled(accessories::ir_layout_help(config.ir_layout));
    ui.set_next_item_width(COMBO_WIDTH);
    if let Some(_combo) = ui.begin_combo(
        strings::get("controls.zapper.ir.sensitivity"),
        accessories::ir_sensitivity_name(config.ir_sensitivity),
    ) {
        for level in 0..zax_platform::input::wiimote::ir::SENSITIVITY.len() {
            if ui
                .selectable_config(accessories::ir_sensitivity_name(level))
                .selected(level == config.ir_sensitivity)
                .build()
            {
                config.ir_sensitivity = level;
            }
        }
    }
    ui.checkbox(
        strings::get("controls.zapper.ir.smoothing"),
        &mut config.ir_smoothing,
    );
    // How far inside the screen the four targets stand.
    let mut margin = config.calibration_margin * 100.0;
    ui.set_next_item_width(COMBO_WIDTH);
    if ui
        .slider_config(strings::get("controls.zapper.calibrate.margin"), 0.0, 40.0)
        .display_format("%.0f %%")
        .build(&mut margin)
    {
        config.calibration_margin = (margin.round() / 100.0)
            .clamp(0.0, crate::input::zapper_config::MOST_CALIBRATION_MARGIN);
    }
    if ui.is_item_hovered() {
        ui.tooltip_text(strings::get("controls.zapper.calibrate.margin.help"));
    }
    asked.calibrate = ui.button(strings::get("controls.zapper.calibrate.targets"));
    ui.same_line();
    if frame
        .input
        .bindings()
        .gun_calibration(config.calibration_key())
        .is_some()
    {
        ui.text_colored(ACCENT, strings::get("controls.zapper.calibrated"));
        ui.same_line();
        asked.forget_calibration =
            ui.small_button(strings::get("controls.zapper.calibration.forget"));
    } else {
        ui.text_disabled(strings::get("controls.zapper.not_calibrated"));
    }
    ui.text_disabled(strings::get("controls.zapper.ir.calibrate.note"));
    let spots = accessories::ir_spots(config, frame.input.pads(), frame.hub);
    // Two spots with a four-emitter layout: most likely a plain sensor bar.
    let seen = spots.map_or(0, |spots| spots.iter().flatten().count());
    if config.ir_layout != crate::input::zapper_config::IrLayout::Bar && (1..=2).contains(&seen) {
        ui.text_colored(ACCENT, strings::get("controls.zapper.ir.bar.hint"));
    }
    draw_ir_view(ui, spots);
}

/// Imports the Gunmote setup of `folder` into the Zapper `slot`: its layout, and its
/// calibration for the window as it is now. Says what was taken.
fn import_gunmote(frame: &mut UiFrame<'_>, slot: ZapperSlot, folder: &str) -> String {
    let setup = crate::input::gunmote_import::read(std::path::Path::new(folder));
    if setup.is_empty() {
        return strings::get("controls.zapper.gunmote.nothing");
    }
    let target = frame.window_rect.unwrap_or([0.0, 0.0, 1920.0, 1080.0]);
    let mut config = frame.input.bindings().zapper(slot).clone();
    let calibration = setup.apply(&mut config, target);
    let calibrated = calibration.is_some();
    frame.input.edit(|bindings, _, _| {
        bindings.set_zapper(slot, config.clone());
        if let Some(calibration) = calibration {
            bindings.set_gun_calibration(config.calibration_key(), Some(calibration));
        }
    });
    strings::format(
        &strings::get(if calibrated {
            "controls.zapper.gunmote.done_calibrated"
        } else {
            "controls.zapper.gunmote.done"
        }),
        &[&accessories::ir_layout_name(config.ir_layout)],
    )
}

/// What the Wii Remote's camera sees: its frame, and a dot for each emitter.
fn draw_ir_view(ui: &Ui, spots: Option<[Option<zax_platform::input::wiimote::ir::Point>; 4]>) {
    use zax_platform::input::wiimote::ir::{CAMERA_HEIGHT, CAMERA_WIDTH};
    let Some(spots) = spots else {
        ui.text_disabled(strings::get("controls.zapper.ir.none"));
        return;
    };
    let seen = spots.iter().flatten().count();
    ui.text(strings::format(
        &strings::get("controls.zapper.ir.seen"),
        &[&seen.to_string()],
    ));
    let size = [192.0, 144.0];
    let origin = ui.cursor_screen_pos();
    let list = ui.get_window_draw_list();
    list.add_rect(
        origin,
        [origin[0] + size[0], origin[1] + size[1]],
        [0.4, 0.4, 0.4, 1.0],
    )
    .build();
    for spot in spots.iter().flatten() {
        let at = [
            origin[0] + f32::from(spot.x) / f32::from(CAMERA_WIDTH) * size[0],
            origin[1] + f32::from(spot.y) / f32::from(CAMERA_HEIGHT) * size[1],
        ];
        list.add_circle(at, 4.0, ACCENT).filled(true).build();
    }
    drop(list);
    ui.dummy(size);
}

/// A stick: its pad, its two axes by number, the live view, the detection, the dead zone and
/// the speed.
fn draw_stick(
    ui: &Ui,
    model: &ControlsModel,
    config: &mut ZapperConfig,
    frame: &UiFrame<'_>,
    slot: ZapperSlot,
    asked: &mut Asked,
) {
    let (selected, choices) = accessories::pad_choices(config, frame.input.pads(), frame.hub);
    let shown = choices
        .get(selected)
        .map_or_else(String::new, |choice| choice.label.clone());
    ui.set_next_item_width(COMBO_WIDTH);
    if let Some(_combo) = ui.begin_combo(strings::get("controls.zapper.pad"), &shown) {
        for (index, choice) in choices.iter().enumerate() {
            if ui
                .selectable_config(format!("{}##pad_{index}", choice.label))
                .selected(index == selected)
                .build()
            {
                config.pad = choice.pad.clone();
            }
        }
    }
    let device = accessories::aiming_pad(config, frame.input.pads(), frame.hub);
    if device.is_none() {
        ui.same_line();
        ui.text_disabled(strings::get("controls.zapper.pad.missing"));
    }

    let axes = accessories::axis_choices(device);
    let standard = device.is_none_or(zax_platform::input::GamepadDevice::is_standard);
    ui.group(|| {
        for (which, label) in [
            "controls.zapper.axis.horizontal",
            "controls.zapper.axis.vertical",
        ]
        .into_iter()
        .enumerate()
        {
            let _id = ui.push_id_usize(which);
            let current = config.axes[which].index;
            ui.set_next_item_width(COMBO_WIDTH - 60.0);
            if let Some(_combo) = ui.begin_combo(
                strings::get(label),
                accessories::axis_name(current, standard),
            ) {
                for (index, name) in &axes {
                    if ui
                        .selectable_config(name)
                        .selected(*index == current)
                        .build()
                    {
                        config.axes[which].index = *index;
                    }
                }
            }
            ui.same_line();
            ui.checkbox(
                strings::get("controls.zapper.axis.invert"),
                &mut config.axes[which].invert,
            );
        }
        if let Some(step) = model.detection(slot) {
            ui.text_colored(ACCENT, accessories::detection_text(step));
            ui.same_line();
            asked.cancel_detection = ui.small_button(strings::get("controls.capture.cancel"));
        } else {
            let disabled = ui.begin_disabled(device.is_none());
            asked.detect = ui.button(strings::get("controls.zapper.detect"));
            drop(disabled);
        }
        ui.set_next_item_width(COMBO_WIDTH - 60.0);
        ui.slider(
            strings::get("controls.zapper.dead_zone"),
            0.0,
            MAX_DEAD_ZONE,
            &mut config.dead_zone,
        );
        if config.mode == AimMode::StickRelative {
            ui.set_next_item_width(COMBO_WIDTH - 60.0);
            ui.slider(
                strings::get("controls.zapper.speed"),
                SPEED_RANGE.0,
                SPEED_RANGE.1,
                &mut config.speed,
            );
        }
    });
    ui.same_line();
    draw_stick_view(ui, accessories::stick_view(config, device));
}

/// The live stick view: a square, the circle of the dead zone, and the point where the stick
/// is (bright once it is out of the dead zone).
fn draw_stick_view(ui: &Ui, view: StickView) {
    let origin = ui.cursor_screen_pos();
    ui.dummy([STICK_VIEW, STICK_VIEW]);
    let list = ui.get_window_draw_list();
    let centre = [origin[0] + STICK_VIEW * 0.5, origin[1] + STICK_VIEW * 0.5];
    let half = STICK_VIEW * 0.5 - 4.0;
    list.add_rect(
        origin,
        [origin[0] + STICK_VIEW, origin[1] + STICK_VIEW],
        [0.5, 0.5, 0.5, 1.0],
    )
    .build();
    list.add_line(
        [centre[0] - half, centre[1]],
        [centre[0] + half, centre[1]],
        [0.3, 0.3, 0.3, 1.0],
    )
    .build();
    list.add_line(
        [centre[0], centre[1] - half],
        [centre[0], centre[1] + half],
        [0.3, 0.3, 0.3, 1.0],
    )
    .build();
    if view.dead_zone > 0.0 {
        list.add_circle(centre, half * view.dead_zone, [0.8, 0.4, 0.3, 1.0])
            .num_segments(32)
            .build();
    }
    let out = view.aim != [0.0, 0.0];
    let point = [
        centre[0] + view.position[0] * half,
        centre[1] + view.position[1] * half,
    ];
    list.add_circle(point, 4.0, if out { ACCENT } else { [0.7, 0.7, 0.7, 1.0] })
        .filled(true)
        .build();
}

/// The actions: the trigger and the shot off the screen, each with up to two triggers, each a
/// device tag and a control.
fn draw_actions(
    ui: &Ui,
    config: &ZapperConfig,
    frame: &UiFrame<'_>,
    slot: ZapperSlot,
    raw: &[RawMouseInfo],
    asked: &mut Asked,
) {
    ui.text(strings::get("controls.zapper.actions"));
    let context = TagContext {
        pads: frame.input.pads(),
        hub: frame.hub,
        raw,
    };
    let mut rows = accessories::action_rows(config, &context).to_vec();
    match slot {
        ZapperSlot::Main if config.hyper_shot => {
            rows.extend(accessories::gun_rows(config, &context));
        }
        ZapperSlot::Main | ZapperSlot::Second | ZapperSlot::Mouse => {}
        // The paddle has one button.
        ZapperSlot::Paddle => rows.truncate(1),
        ZapperSlot::Mat => rows = accessories::mat_rows(config, &context),
        ZapperSlot::KonamiHyperShot => rows = accessories::runner_rows(config, &context),
        ZapperSlot::ButtonBoxes => rows.clear(),
    }
    draw_action_rows(ui, config, slot, &rows, asked);
}

/// The table of `rows`, the actions of the slot `slot`, with their triggers and buttons.
fn draw_action_rows(
    ui: &Ui,
    config: &ZapperConfig,
    slot: ZapperSlot,
    rows: &[accessories::ActionRow],
    asked: &mut Asked,
) {
    let flags = TableFlags::ROW_BG | TableFlags::BORDERS_INNER_H | TableFlags::SIZING_STRETCH_PROP;
    if let Some(_table) = ui.begin_table_with_flags("##zapper_actions", 2, flags) {
        ui.table_setup_column(strings::get("controls.zapper.action"));
        ui.table_setup_column(strings::get("controls.zapper.triggers"));
        ui.table_headers_row();
        for (place, row) in rows.iter().enumerate() {
            let _id = ui.push_id_usize(place);
            ui.table_next_row();
            ui.table_next_column();
            ui.text(&row.name);
            ui.table_next_column();
            for (index, cell) in row.cells.iter().enumerate() {
                let _id = ui.push_id_usize(index);
                draw_tag(ui, &cell.tag);
                ui.same_line();
                ui.text(&cell.control);
                ui.same_line();
                if ui.small_button(strings::get("controls.change")) {
                    asked.capture = Some(CaptureTarget::Trigger {
                        slot,
                        action: row.action,
                        index,
                    });
                }
                ui.same_line();
                if ui.small_button(strings::get("controls.remove")) {
                    asked.remove = Some((row.action, index));
                }
            }
            if row.cells.is_empty() {
                ui.text_disabled(strings::get("controls.zapper.no_trigger"));
            }
            if row.can_add && ui.small_button(strings::get("controls.zapper.add_trigger")) {
                asked.capture = Some(CaptureTarget::Trigger {
                    slot,
                    action: row.action,
                    index: row.cells.len(),
                });
            }
        }
    }
    if config.has_chosen_actions(accessories::family(config)) {
        asked.reset_actions = ui.small_button(strings::get("controls.zapper.actions.reset"));
    }
}
