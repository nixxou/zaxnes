//! The barcode reader's window (lot BARCODE, owner request 2026-12-09): the code typed on the
//! keyboard or on the keypad drawn here, a random EAN-13, and beside it, on the right, the known
//! cards of the game when their codes were published. Ctrl+B opens it; a code is swiped with
//! Enter or the "Swipe" button. With the camera chosen in the accessories (step 8), the window
//! shows what it sees, and a card it reads is swiped as a typed one.

use imgui::{Condition, InputTextFlags, Ui, WindowFlags};

use super::ZaxUi;
use crate::barcode_codes::{self, KnownCode};
use crate::ui::strings;
use crate::ui::zax_ui::AppHost;

/// The keypad's keys, row by row: a digit, or the two edit keys.
const KEYPAD: [[&str; 3]; 4] = [
    ["7", "8", "9"],
    ["4", "5", "6"],
    ["1", "2", "3"],
    ["<", "0", "C"],
];

/// The size of a key of the keypad.
const KEY_SIZE: [f32; 2] = [56.0, 44.0];

/// The width of the camera's picture in the window.
#[cfg(feature = "camera")]
const PREVIEW_WIDTH: f32 = 360.0;

/// The fields of the window.
#[derive(Debug, Default)]
pub(super) struct BarcodeWindow {
    /// The code being typed.
    digits: String,
    /// Whether the list of known cards is shown on the right.
    known_shown: bool,
    /// What the last swipe did: the code, and whether the game took it.
    last: Option<(String, bool)>,
    /// The known cards of the game, with the CRC they were read for.
    known: Option<(u32, Vec<KnownCode>)>,
    /// The state of the random codes.
    seed: u64,
    /// The text field takes the keyboard when the window opens.
    focus: bool,
    /// The filter of the known cards.
    filter: String,
    /// The camera that reads the cards, while the window is open in the camera mode.
    #[cfg(feature = "camera")]
    camera: Option<crate::barcode_camera::CameraReader>,
    /// What the camera is doing, for the window.
    #[cfg(feature = "camera")]
    camera_status: CameraStatus,
    /// The size of the camera's picture last sent to the renderer.
    #[cfg(feature = "camera")]
    preview: Option<[f32; 2]>,
    /// The pictures to send to the renderer.
    pictures: Vec<zax_platform::ui_image::PictureUpdate>,
}

/// What the camera is doing.
#[cfg(feature = "camera")]
#[derive(Debug, Default)]
enum CameraStatus {
    #[default]
    Opening,
    Live([u32; 2]),
    Failed(String),
}

impl BarcodeWindow {
    /// Twelve random digits and their check digit.
    fn random_code(&mut self) -> String {
        if self.seed == 0 {
            self.seed = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0x9E37_79B9_7F4A_7C15, |time| {
                    u64::try_from(time.as_nanos() & u128::from(u64::MAX)).unwrap_or(1)
                })
                | 1;
        }
        let mut digits = [0_u8; 12];
        for digit in &mut digits {
            // xorshift64: a code is a toy, not a secret.
            self.seed ^= self.seed << 13;
            self.seed ^= self.seed >> 7;
            self.seed ^= self.seed << 17;
            #[allow(clippy::cast_possible_truncation)] // under 10
            let value = (self.seed % 10) as u8;
            *digit = value;
        }
        zax_nes::barcode::ean13_from(digits)
    }

    /// Closes the camera, and forgets its picture.
    pub(super) fn release_camera(&mut self) {
        #[cfg(feature = "camera")]
        {
            self.camera = None;
            if self.preview.take().is_some() {
                self.pictures.push(zax_platform::ui_image::PictureUpdate {
                    id: crate::barcode_camera::PREVIEW_PICTURE_ID,
                    picture: None,
                });
            }
        }
    }

    /// The pictures to send to the renderer since the last call.
    pub(super) fn take_pictures(&mut self) -> Vec<zax_platform::ui_image::PictureUpdate> {
        std::mem::take(&mut self.pictures)
    }

    /// The camera's part of the window, in the camera mode: opens the chosen camera, shows
    /// what it sees, and swipes each card it reads.
    #[cfg(feature = "camera")]
    fn draw_camera(&mut self, ui: &Ui, host: &mut AppHost, reads: bool) {
        use crate::barcode_camera::{chosen_device, CameraEvent, CameraReader};
        use zax_settings::catalogue::SettingId;
        let settings = host.settings();
        if !settings.get(SettingId::InputBarcodeCamera).as_bool() {
            self.release_camera();
            return;
        }
        let named = settings
            .get(SettingId::InputBarcodeCameraDevice)
            .as_text()
            .to_owned();
        let Some(device) = chosen_device(&named) else {
            self.release_camera();
            ui.text_colored([1.0, 0.6, 0.3, 1.0], strings::get("barcode.camera.none"));
            return;
        };
        if self
            .camera
            .as_ref()
            .is_none_or(|reader| reader.name != device.name)
        {
            self.release_camera();
            self.camera = Some(CameraReader::start(&device));
            self.camera_status = CameraStatus::Opening;
        }
        let events = self
            .camera
            .as_ref()
            .map(CameraReader::poll)
            .unwrap_or_default();
        for event in events {
            match event {
                CameraEvent::Opened { width, height } => {
                    self.camera_status = CameraStatus::Live([width, height]);
                }
                CameraEvent::Preview(picture) => {
                    // Picture sides: far below 2^24, exact as f32.
                    #[allow(clippy::cast_precision_loss)]
                    let size = [picture.width as f32, picture.height as f32];
                    self.preview = Some(size);
                    self.pictures.push(zax_platform::ui_image::PictureUpdate {
                        id: crate::barcode_camera::PREVIEW_PICTURE_ID,
                        picture: Some(picture),
                    });
                }
                CameraEvent::Code(code) => {
                    let taken = reads && host.swipe_barcode(&code);
                    self.digits.clone_from(&code);
                    self.last = Some((code, taken));
                }
                CameraEvent::Failed(error) => self.camera_status = CameraStatus::Failed(error),
            }
        }
        match &self.camera_status {
            CameraStatus::Opening => ui.text_disabled(strings::format(
                &strings::get("barcode.camera.opening"),
                &[&device.name],
            )),
            CameraStatus::Live([width, height]) => ui.text_disabled(strings::format(
                &strings::get("barcode.camera.live"),
                &[&device.name, &width.to_string(), &height.to_string()],
            )),
            CameraStatus::Failed(error) => ui.text_colored(
                [1.0, 0.6, 0.3, 1.0],
                strings::format(
                    &strings::get("barcode.camera.failed"),
                    &[&device.name, error],
                ),
            ),
        }
        if let Some([width, height]) = self.preview {
            let shown = PREVIEW_WIDTH;
            let size = [shown, shown * height / width.max(1.0)];
            imgui::Image::new(
                imgui::TextureId::new(crate::barcode_camera::PREVIEW_PICTURE_ID),
                size,
            )
            .build(ui);
            // The reticle: the card in it is the one read first.
            let (min, max) = (ui.item_rect_min(), ui.item_rect_max());
            let [share_x, share_y] = crate::barcode_camera::RETICLE;
            let (margin_x, margin_y) = (
                (max[0] - min[0]) * (1.0 - share_x) / 2.0,
                (max[1] - min[1]) * (1.0 - share_y) / 2.0,
            );
            ui.get_window_draw_list()
                .add_rect(
                    [min[0] + margin_x, min[1] + margin_y],
                    [max[0] - margin_x, max[1] - margin_y],
                    [1.0, 0.25, 0.25, 0.9],
                )
                .thickness(2.0)
                .build();
        }
        ui.text_disabled(strings::get("barcode.camera.hint"));
        ui.separator();
    }

    fn known_of(&mut self, host: &AppHost) -> &[KnownCode] {
        let crc = host.current_rom_data_crc().unwrap_or(0);
        if self.known.as_ref().is_none_or(|(own, _)| *own != crc) {
            self.known = Some((crc, barcode_codes::known(crc)));
        }
        self.known
            .as_ref()
            .map_or(&[], |(_, codes)| codes.as_slice())
    }
}

/// What the typed digits make, in words: an EAN-13, an EAN-8, its check digit, or too few.
fn describe(digits: &str) -> (String, bool) {
    let Some(code) = zax_nes::barcode::parse(digits) else {
        return (strings::get("barcode.incomplete"), false);
    };
    let text: String = code.iter().map(|digit| char::from(b'0' + digit)).collect();
    let key = match (digits.len(), zax_nes::barcode::check_is_standard(&code)) {
        (12 | 7, _) => "barcode.check_added",
        (_, true) => "barcode.check_ok",
        _ => "barcode.check_own",
    };
    (strings::format(&strings::get(key), &[&text]), true)
}

impl ZaxUi {
    /// Opens the reader's window, the text field ready for the keyboard.
    pub(super) fn open_barcode(&mut self) {
        self.state.barcode = true;
        self.barcode.focus = true;
    }

    /// The reader's window.
    pub(super) fn draw_barcode(&mut self, ui: &Ui, host: &mut AppHost) {
        let mut open = self.state.barcode;
        let display = ui.io().display_size;
        let window = ui
            .window(strings::get("barcode.title"))
            .opened(&mut open)
            .flags(WindowFlags::NO_COLLAPSE | WindowFlags::ALWAYS_AUTO_RESIZE)
            .position([display[0] * 0.5, display[1] * 0.92], Condition::Appearing)
            .position_pivot([0.5, 1.0])
            .begin();
        let mut main_rect = None;
        if let Some(_window) = window {
            let window = &mut self.barcode;
            let reads = host.reads_barcodes();
            if !reads {
                ui.text_colored([1.0, 0.6, 0.3, 1.0], strings::get("barcode.no_reader"));
            }
            #[cfg(feature = "camera")]
            window.draw_camera(ui, host, reads);
            // The code, typed on the keyboard or on the keypad below.
            if window.focus {
                ui.set_keyboard_focus_here();
                window.focus = false;
            }
            ui.set_next_item_width(KEY_SIZE[0] * 3.0 + 16.0);
            let entered = ui
                .input_text("##barcode", &mut window.digits)
                .flags(InputTextFlags::CHARS_DECIMAL | InputTextFlags::ENTER_RETURNS_TRUE)
                .hint(strings::get("barcode.hint"))
                .build();
            window.digits.retain(|character| character.is_ascii_digit());
            window.digits.truncate(13);
            let (meaning, complete) = describe(&window.digits);
            ui.same_line();
            if complete {
                ui.text(&meaning);
            } else {
                ui.text_disabled(&meaning);
            }
            // The keypad.
            for row in KEYPAD {
                for (index, key) in row.into_iter().enumerate() {
                    if index > 0 {
                        ui.same_line();
                    }
                    let label = match key {
                        "<" => strings::get("barcode.key.back"),
                        "C" => strings::get("barcode.key.clear"),
                        digit => digit.to_owned(),
                    };
                    if ui.button_with_size(format!("{label}##key{key}"), KEY_SIZE) {
                        match key {
                            "<" => {
                                window.digits.pop();
                            }
                            "C" => window.digits.clear(),
                            digit if window.digits.len() < 13 => window.digits.push_str(digit),
                            _ => {}
                        }
                    }
                }
            }
            let wide = [KEY_SIZE[0] * 3.0 + 16.0, 0.0];
            if ui.button_with_size(strings::get("barcode.random"), wide) {
                window.digits = window.random_code();
            }
            let swipe = {
                let _disabled = ui.begin_disabled(!complete || !reads);
                ui.button_with_size(strings::get("barcode.swipe"), [wide[0], KEY_SIZE[1]])
            };
            if (swipe || entered) && complete && reads {
                let taken = host.swipe_barcode(&window.digits);
                window.last = Some((window.digits.clone(), taken));
                window.focus = true;
            }
            if let Some((code, taken)) = &window.last {
                let key = if *taken {
                    "barcode.swiped"
                } else {
                    "barcode.refused"
                };
                ui.text_disabled(strings::format(&strings::get(key), &[code]));
            }
            let label = if window.known_shown {
                strings::get("barcode.known.hide")
            } else {
                strings::get("barcode.known.show")
            };
            if ui.button_with_size(label, wide) {
                window.known_shown = !window.known_shown;
            }
            main_rect = Some((ui.window_pos(), ui.window_size()));
        }
        self.state.barcode = open;
        if let (true, Some((pos, size))) = (open && self.barcode.known_shown, main_rect) {
            self.draw_known_codes(ui, host, [pos[0] + size[0] + 6.0, pos[1]], size[1]);
        }
    }

    /// The known cards of the game, beside the reader's window: a click puts a code in the
    /// field, a double click swipes it.
    fn draw_known_codes(&mut self, ui: &Ui, host: &mut AppHost, at: [f32; 2], height: f32) {
        let display = ui.io().display_size;
        let width = (display[0] - at[0] - 8.0).clamp(220.0, 460.0);
        let window = ui
            .window(strings::get("barcode.known.title"))
            .flags(
                WindowFlags::NO_COLLAPSE
                    | WindowFlags::NO_MOVE
                    | WindowFlags::NO_RESIZE
                    | WindowFlags::NO_SAVED_SETTINGS,
            )
            .position(at, Condition::Always)
            .size([width, height.max(260.0)], Condition::Always)
            .begin();
        let Some(_window) = window else {
            return;
        };
        let reads = host.reads_barcodes();
        let window = &mut self.barcode;
        let codes = window.known_of(host).to_vec();
        if codes.is_empty() {
            ui.text_wrapped(strings::get("barcode.known.none"));
            return;
        }
        ui.set_next_item_width(-1.0);
        ui.input_text("##known_filter", &mut window.filter)
            .hint(strings::get("barcode.known.filter"))
            .build();
        let filter = window.filter.to_lowercase();
        let mut chosen = None;
        let mut swiped = None;
        for (index, card) in codes.iter().enumerate() {
            if !filter.is_empty()
                && !card.name.to_lowercase().contains(&filter)
                && !card.details.to_lowercase().contains(&filter)
                && !card.code.contains(&filter)
            {
                continue;
            }
            let label = format!("{}##card{index}", card.name);
            if ui
                .selectable_config(label)
                .selected(window.digits == card.code)
                .allow_double_click(true)
                .build()
            {
                chosen = Some(card.code.clone());
                if ui.is_mouse_double_clicked(imgui::MouseButton::Left) {
                    swiped = Some(card.code.clone());
                }
            }
            ui.same_line_with_pos(width * 0.55);
            ui.text_disabled(&card.code);
            if !card.details.is_empty() {
                ui.indent();
                ui.text_wrapped(&card.details);
                ui.unindent();
            }
        }
        if let Some(code) = chosen {
            window.digits = code;
        }
        if let Some(code) = swiped.filter(|_| reads) {
            let taken = host.swipe_barcode(&code);
            window.last = Some((code, taken));
        }
    }
}
