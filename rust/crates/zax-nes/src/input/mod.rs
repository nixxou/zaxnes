//! Controller ports (port of `src/Zax.Nes/Input`): the standard pad, the Zapper and the two
//! ports at $4016 and $4017 (REQ-CORE-022, REQ-CORE-024, REQ-CORE-060, REQ-CORE-061).

use crate::state::{InvalidState, StateReader, StateWriter};
use crate::RegionTiming;

// What is plugged into a port, and a port number out of range, are on the `Engine` trait
// (`port_type`/`set_port_type`), so they live in `zax-core-api` since lot FCEUX-23 step 2 beside
// the input word; re-exported here at the paths they were at. The ports *themselves* below — the
// shift registers, the strobe, the Zapper — are Zaxnes's machine and stay here.
pub use zax_core_api::{ControllerPortType, InvalidPort};

mod battle_box;
pub use battle_box::{BattleBox, BATTLE_BOX_BYTES};
mod keyboard;
pub use keyboard::{
    FamilyKey, FamilyKeyboard, SerialKeyboard, SerialKeyboardKind, SuborKey, SuborKeyboard,
    FAMILY_KEYS, SUBOR_ROWS,
};
mod subor_mouse;
pub use subor_mouse::{SuborMouse, SuborMouseProtocol};
mod ps2_mouse;
pub use ps2_mouse::Ps2Mouse;
mod tape;
pub use tape::{DataRecorder, TapeMark, TapeWiring};
mod city_patrolman;
pub use city_patrolman::CityPatrolman;

/// What the Data Recorder does, for the host (lot KEYBOARDS).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TapeStatus {
    /// A tape plays.
    pub playing: bool,
    /// The recorder records.
    pub recording: bool,
    /// Where the tape is, in seconds.
    pub seconds: f64,
    /// The length of the tape playing, in seconds.
    pub length: Option<f64>,
}

/// Where a Zapper is aimed, in image pixels; outside the image means "pointing off screen"
/// (REQ-CORE-060).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ZapperPosition {
    /// Column, 0 to 255 when on screen.
    pub x: i32,
    /// Line, 0 to 239 when on screen.
    pub y: i32,
}

impl ZapperPosition {
    /// The aim of a gun pointing away from the screen.
    pub const OFF_SCREEN: Self = Self { x: -1, y: -1 };

    /// Creates a position.
    #[must_use]
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    /// Whether the aim is inside the image (REQ-CORE-062, condition 1).
    #[must_use]
    pub const fn is_on_screen(self) -> bool {
        self.x >= 0 && self.x < 256 && self.y >= 0 && self.y < RegionTiming::VISIBLE_SCANLINES
    }
}

/// The adapter that brings players three and four to the two ports.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Multitap {
    /// None: two players.
    #[default]
    None,
    /// The NES Four Score or Satellite: on D0 of each port, the port's own pad, then the pad
    /// of player three (`$4016`) or four (`$4017`), then a signature of eight bits (nesdev,
    /// "Four Score": `$4016` answers 0,0,0,1,0,0,0,0 and `$4017` 0,0,1,0,0,0,0,0), then ones.
    FourScore,
    /// The Famicom's four players adapter in its simple protocol: the pads of players three
    /// and four on D1 of `$4016` and of `$4017`, beside those of players one and two on D0.
    Famicom,
}

/// The Oeka Kids tablet's pen, as the host gives it ([`InputPorts::set_tablet`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Tablet {
    /// Where the pen is, in NES pixels.
    pub x: i32,
    /// Where the pen is, in NES pixels.
    pub y: i32,
    /// Whether the pen touches the tablet.
    pub touch: bool,
    /// Whether the pen's button is pressed.
    pub click: bool,
}

/// A box of buttons on the Famicom's expansion port, answered on `$4017` beside the pads
/// (MesenCE `PartyTap.h`, `ExcitingBoxingController.h`, `JissenMahjongController.h`). The
/// buttons held are given by the host in [`InputPorts::set_button_box`], in the order of each
/// device's list below.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ButtonBox {
    /// Yonezawa's Party Tap: six quiz buttons, three a read on D2 to D4 for two reads, then
    /// `$14` (the detection value). Buttons 1 to 6.
    PartyTap,
    /// Konami's Exciting Boxing punching bag: `$4016` bit 1 picks one of two groups of four
    /// sensors, read active low on D1 to D4. Left hook, move right, move left, right hook, left
    /// jab, body, right jab, straight.
    ExcitingBoxing,
    /// Capcom's Jissen Mahjong controller: `$4016` bits 1-2 pick a row, read serially on D1.
    /// Tiles A to N, Select, Start, Kan, Pon, Chii, Riichi, Ron.
    JissenMahjong,
    /// The Famicom Network Controller's keypad (HVC-051): 0 to 9, `*`, `#`, `.`, C, 通信終了.
    /// Not a box on a port: the host gives its keys to [`InputPorts::set_fns_keypad`] (see
    /// [`ButtonBox::keypad_word`]), its d-pad and buttons are player one's.
    NetworkController,
}

impl ButtonBox {
    /// How many buttons it has.
    #[must_use]
    pub const fn buttons(self) -> u8 {
        match self {
            Self::PartyTap => 6,
            Self::ExcitingBoxing => 8,
            Self::JissenMahjong => 21,
            Self::NetworkController => 15,
        }
    }

    /// The Famicom Network Controller's keys held, its buttons 0 to 14 (`held` bit n), as
    /// [`InputPorts::set_fns_keypad`] takes them: bit 14 is not a key, 通信終了 is bit 15.
    #[must_use]
    pub const fn keypad_word(held: u32) -> u16 {
        let low = (held & 0x3FFF) as u16;
        if held & (1 << 14) != 0 {
            low | 0x8000
        } else {
            low
        }
    }
}

/// An accessory that takes the place of the second pad, or sits on the Famicom's expansion
/// port. What the host reads of the player goes through [`InputPorts::set_paddle`],
/// [`InputPorts::move_mouse`] and [`InputPorts::set_mat`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Accessory {
    /// None.
    #[default]
    None,
    /// The Arkanoid paddle of the NES, on port 2: on `$4017`, D3 its button and D4 its knob,
    /// eight bits from the highest, then ones.
    VausNes,
    /// The Arkanoid paddle of the Famicom, on the expansion port: its button on D1 of `$4016`,
    /// its knob on D1 of `$4017`.
    VausFamicom,
    /// The Super NES mouse on port 2: 32 bits on D0 of `$4017`, latched when the strobe falls.
    SnesMouse,
    /// The Power Pad on port 2, side A or side B up: twelve buttons, eight on D3 and four on
    /// D4 of `$4017`.
    PowerPad {
        /// Whether side B is up.
        side_b: bool,
    },
    /// The Family Trainer mat on the Famicom's expansion port: the row `$4016` selects, on D1
    /// to D4 of `$4017`.
    FamilyTrainer {
        /// Whether side B is up.
        side_b: bool,
    },
}

/// The size of ASCII's Turbo File, in bytes.
pub const TURBO_FILE_BYTES: usize = 0x2000;

/// How far the pachinko controller's lever goes (MesenCE and MAME: 0 to 99).
pub const PACHINKO_LEVER_MAX: u8 = 0x63;

/// How far ABL Pinball's plunger goes back (`NintendulatorNRS` `c_e_ablpinball.cpp`: 1 to 20).
pub const ABL_PLUNGER_MAX: u8 = 20;

/// ABL Pinball's plunger for a draw of `pull`, 0 (at rest) to 1 (all the way): 1 to
/// [`ABL_PLUNGER_MAX`].
#[must_use]
pub fn abl_plunger_of(pull: f32) -> u8 {
    let pull = if pull.is_finite() {
        pull.clamp(0.0, 1.0)
    } else {
        0.0
    };
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // 0 to 19
    let drawn = (pull * f32::from(ABL_PLUNGER_MAX - 1)).round() as u8;
    1 + drawn
}

/// The Super NES mouse's counts at its two higher sensitivities, by count 0 to 7 (MesenCE,
/// `SnesMouse.h`).
const MOUSE_SENSITIVITY: [[u8; 8]; 2] = [[0, 1, 2, 3, 8, 10, 12, 21], [0, 1, 4, 9, 12, 20, 24, 28]];

/// Where each button of a mat, 1 to 12, is in the Power Pad's two registers, by side (FCEUX,
/// `src/input/powerpad.cpp`): the eight low bits are read on D3, the next four on D4.
const POWER_PAD_BITS: [[u8; 12]; 2] = [
    [8, 9, 0, 1, 11, 7, 4, 2, 10, 6, 5, 3],
    [1, 0, 9, 8, 2, 4, 7, 11, 3, 5, 6, 10],
];

/// The two controller ports at $4016 and $4017 (REQ-CORE-022).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InputPorts {
    types: [ControllerPortType; Self::PORT_COUNT],
    shift: [u8; Self::PORT_COUNT],
    shift_count: [u32; Self::PORT_COUNT],
    zapper: [ZapperPosition; Self::PORT_COUNT],
    input_word: u16,
    strobe: bool,
    /// The cycle from which a raised strobe's reload of the shift registers counts, 0 while none
    /// is waiting. See [`InputPorts::write`]; transient, derived, and outside the savestate.
    reload_at: i64,
    /// The three output lines OUT0-OUT2 of the last `$4016` write (bits 0-2 of the value): OUT0 is
    /// the strobe, OUT1 and OUT2 reach the expansion port. The Famicom 3D System's shutter
    /// glasses read OUT1 (nesdev, "Famicom 3D System": 0 = the next field is for the left eye,
    /// 1 = for the right eye). Transient and outside the savestate, like [`Self::reload_at`]:
    /// a game writes `$4016` every frame, and nothing the console computes depends on it.
    outputs: u8,
    /// Whether the gun on the Famicom's expansion port is a Bandai Hyper Shot (Space Shadow):
    /// besides the Zapper's light and trigger on `$4017`, it has buttons of its own (every one
    /// of a pad but A) on a shift register read on D1 of `$4016`. The host gives them with
    /// player one's buttons, so D1 answers what D0 does. Configuration set by the host, like
    /// [`Self::types`], and outside the savestate.
    hyper_shot: bool,
    /// City Patrolman's gun on the expansion port (lot UM6578): it answers `$4016` D0-D1 in place
    /// of the pad, from the aim and the trigger of the Zapper of port 2.
    city_patrolman: Option<CityPatrolman>,
    /// Whether the microphone of the Famicom's second controller hears something: D2 of a
    /// `$4016` read (nesdev, "Standard controller", Famicom: "D2: Microphone in controller 2
    /// on Famicom"; the games test it set while the player blows or speaks). Live input given
    /// by the host each frame, like the pads' word, and outside the savestate.
    microphone: bool,
    /// The Konami Hyper Shot on the Famicom's expansion port (Hyper Olympic, Hyper Sports),
    /// with the buttons held: bit 0 player 1's Run, bit 1 their Jump, bit 2 player 2's Run,
    /// bit 3 their Jump. `None` when it is not plugged. nesdev, "Konami Hyper Shot": the four
    /// buttons are read on D1 to D4 of `$4017` in that order, and `$4016` writes enable each
    /// player's pair, player 1 with bit 1 at 0 and player 2 with bit 2 at 0. Live input given by
    /// the host each frame, outside the savestate.
    konami_hyper_shot: Option<u8>,
    /// The Coconuts pachinko controller on the Famicom's expansion port, with how far its lever
    /// is pulled, 0 to [`PACHINKO_LEVER_MAX`]; `None` when it is not plugged. It answers 16 bits
    /// on D1 of `$4016` (MesenCE `PachinkoController.h`, MAME `pachinko.cpp`): its pad's eight
    /// buttons in a pad's order (player one's, given by the host), then the lever, inverted and
    /// from its highest bit, then ones. Live input given by the host each frame.
    pachinko: Option<u8>,
    /// What the pachinko controller's register still holds, latched by the strobe.
    pachinko_shift: u32,
    /// Lot FNS-MODEM: the Famicom Network Controller (HVC-051) of the Famicom Network System,
    /// with the keys of its keypad held; `None` when it is not plugged. It answers 24 bits on
    /// D1 of `$4016` (nesdev wiki, "Famicom Network Controller"): its pad's eight buttons in the
    /// standard controller's order, then `0` to `9`, `*`, `#`, `.`, `C`, a 0, and 通信終了 (end
    /// of communication); ones after. Live input given by the host, outside the savestate.
    fns_keypad: Option<u16>,
    /// What the network controller's register still holds, latched by the strobe.
    fns_keypad_shift: u32,
    /// ABL Pinball's controller (NES 2.0 expansion device `$33`, `NintendulatorNRS`
    /// `c_e_ablpinball.cpp`) on the expansion port of its VT03 console, with how far its plunger
    /// is drawn, 1 to [`ABL_PLUNGER_MAX`], and the count of its plunger's pulse; `None` when it
    /// is not plugged. It takes the pads' place: `$4016` D0 is the plunger's pulse (low for as
    /// many reads as the plunger is drawn, then high once), D1 Select; `$4017` D0 Start, D1 the
    /// left flipper, D2 the right one; the nudge is the chip's IOP3 (`$410F` D7). Its buttons
    /// are player one's pad (the flippers Left or B and Right or A, the nudge Up or Down). Live
    /// input given by the host each frame, outside the savestate.
    abl_pinball: Option<(u8, i16)>,
    /// What a pad answers after its eighth bit: 1 on an official controller, 0 on the pads of
    /// the famiclones of NES 2.0 extended console types 5 and up (`NintendulatorNRS`
    /// `StdPort_StdController::Read`, `ConsoleType >= 5`). Configuration set with the cartridge.
    ninth_bit: u8,
    /// The box of buttons on the expansion port and the buttons held ([`ButtonBox`]), what its
    /// register holds and how many times it was read since the strobe. Live input given by the
    /// host each frame, outside the savestate.
    button_box: Option<(ButtonBox, u32)>,
    /// Bandai's Oeka Kids tablet on the expansion port: where the pen is (NES pixels), whether
    /// it touches the tablet and whether its button is pressed, as the host gives them; `None`
    /// when it is not plugged. MesenCE `OekaKidsTablet.h`: a `$4016` write with bit 0 clear
    /// latches 18 bits (x scaled to 240 in bits 10-17, y scaled to 256 in bits 2-9, touch, click);
    /// with bit 0 set, each rise of bit 1 shifts them left, and `$4017` answers D3 the inverted
    /// top bit while bit 1 is set, D2 set while it is clear. Live input, outside the savestate.
    tablet: Option<Tablet>,
    /// ASCII's Turbo File on the expansion port: its 8 KiB, the bit it points at and the last
    /// `$4016` write (MesenCE `AsciiTurboFile.h`). Its content is the player's save, which the
    /// host reads and writes as a file; the position is transient.
    turbo_file: Option<Box<[u8; TURBO_FILE_BYTES]>>,
    turbo_position: usize,
    turbo_last_write: u8,
    /// IGS's Battle Box on the expansion port ([`BattleBox`]): its content is the player's
    /// save, which the host reads and writes as a file.
    battle_box: Option<Box<BattleBox>>,
    /// Lot BARCODE: Epoch's Barcode Battler II on the expansion port (Barcode World), and the
    /// card it is sending ([`crate::barcode::BarcodeBattler`]); transient.
    barcode_battler: Option<Box<crate::barcode::BarcodeBattler>>,
    /// Lot KEYBOARDS: the Family BASIC keyboard on the expansion port ([`FamilyKeyboard`]);
    /// its keys are the host's, its scan transient.
    family_keyboard: Option<Box<FamilyKeyboard>>,
    /// Lot KEYBOARDS: the Data Recorder on the keyboard's tape jack ([`DataRecorder`]).
    data_recorder: Option<Box<DataRecorder>>,
    data_recorder_wiring: Option<TapeWiring>,
    /// Lot KEYBOARDS: the Subor keyboard on the expansion port ([`SuborKeyboard`]).
    subor_keyboard: Option<Box<SuborKeyboard>>,
    /// Lot KEYBOARDS: Subor's mouse on the first port, in place of the pad ([`SuborMouse`]).
    subor_mouse: Option<Box<SuborMouse>>,
    /// NES20DB step 8: the BBK computers' PS/2 mouse on the second port ([`Ps2Mouse`]).
    ps2_mouse: Option<Box<Ps2Mouse>>,
    /// Lot KEYBOARDS: the Bit-79's or the PEC-586's keyboard ([`SerialKeyboard`]), and which.
    serial_keyboard: Option<(SerialKeyboardKind, Box<SerialKeyboard>)>,
    tablet_shift: u32,
    tablet_clock: bool,
    button_box_shift: u32,
    button_box_reads: u8,
    /// The adapter for players three and four. Configuration set by the host, like
    /// [`Self::types`], and outside the savestate.
    multitap: Multitap,
    /// The accessory plugged, its state as the host gives it and what the strobe latched of
    /// it. Configuration and transient state, outside the savestate like the adapters'.
    accessory: Accessory,
    /// The paddle's knob (the byte the game reads, 84 at one end and 244 at the other) and its
    /// button.
    paddle: (u8, bool),
    /// The mouse's movement since the last latch, and its buttons (bit 0 left, bit 1 right).
    mouse: (i32, i32, u8),
    /// The mouse's sensitivity, 0 to 2: a read while the strobe is held moves it on.
    mouse_sensitivity: u8,
    /// The mouse's direction bits, left and up: they keep the last direction moved, as the real
    /// mouse's do (MesenCE, `SnesMouse.h`).
    mouse_directions: (bool, bool),
    /// The buttons held on the mat, button 1 in bit 0.
    mat: u16,
    /// What the strobe latched of the accessory, and how many of its bits were read.
    accessory_latch: u32,
    accessory_count: u32,
    /// The pads of players three (low byte) and four (high byte), given by the host beside the
    /// input word, which holds two players. Outside the savestate, as is what the registers
    /// took of it ([`Self::extra_shift`]): a state loaded between a strobe and its reads
    /// answers no button of players three and four until the next strobe.
    extra_word: u16,
    /// What the strobe latched of [`Self::extra_word`], by port.
    extra_shift: [u8; Self::PORT_COUNT],
    /// The VS. System of the image loaded, or `None` for a NES image — which is **every** image
    /// as far as the paths above are concerned, this field being read only by the `$4016` and
    /// `$4017` arms of `NesBus::read_io_register`, which are `#[cold]` and out of line.
    ///
    /// It lives here, and not beside the cartridge, because what it carries is the cabinet: two
    /// coin slots, a service button and eight DIP switches that answer on the two controller
    /// ports (lot MF-VS). Like [`Self::types`], it is **configuration** and survives
    /// [`Self::reset`]: a power cycle does not unplug the arcade board.
    #[cfg(feature = "board-vs-system")]
    vs: Option<Box<crate::vs::VsSystem>>,
}

impl Default for InputPorts {
    fn default() -> Self {
        Self::new()
    }
}

impl InputPorts {
    /// Number of ports.
    pub const PORT_COUNT: usize = 2;

    /// Creates the ports with two standard pads and no button pressed.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            types: [ControllerPortType::Controller; Self::PORT_COUNT],
            shift: [0; Self::PORT_COUNT],
            shift_count: [0; Self::PORT_COUNT],
            zapper: [ZapperPosition::OFF_SCREEN; Self::PORT_COUNT],
            input_word: 0,
            strobe: false,
            reload_at: 0,
            outputs: 0,
            hyper_shot: false,
            city_patrolman: None,
            microphone: false,
            konami_hyper_shot: None,
            pachinko: None,
            pachinko_shift: 0,
            fns_keypad: None,
            fns_keypad_shift: 0,
            abl_pinball: None,
            ninth_bit: 1,
            button_box: None,
            tablet: None,
            turbo_file: None,
            turbo_position: 0,
            turbo_last_write: 0,
            battle_box: None,
            barcode_battler: None,
            family_keyboard: None,
            data_recorder: None,
            data_recorder_wiring: None,
            subor_keyboard: None,
            subor_mouse: None,
            ps2_mouse: None,
            serial_keyboard: None,
            tablet_shift: 0,
            tablet_clock: false,
            button_box_shift: 0,
            button_box_reads: 0,
            multitap: Multitap::None,
            accessory: Accessory::None,
            paddle: (164, false),
            mouse: (0, 0, 0),
            mouse_sensitivity: 0,
            mouse_directions: (false, false),
            mat: 0,
            accessory_latch: 0,
            accessory_count: 0,
            extra_word: 0,
            extra_shift: [0; Self::PORT_COUNT],
            #[cfg(feature = "board-vs-system")]
            vs: None,
        }
    }

    /// Plugs in (or unplugs) the VS. System of the image loaded; see [`Self::vs`].
    #[cfg(feature = "board-vs-system")]
    pub fn set_vs_system(&mut self, vs: Option<crate::vs::VsSystem>) {
        self.vs = vs.map(Box::new);
    }

    /// The VS. System of the image loaded, or `None` for a NES image.
    #[cfg(feature = "board-vs-system")]
    #[must_use]
    pub fn vs(&self) -> Option<&crate::vs::VsSystem> {
        self.vs.as_deref()
    }

    /// The same, to drive the cabinet: insert a coin, hold the service button, set the DIP
    /// switches.
    #[cfg(feature = "board-vs-system")]
    pub fn vs_mut(&mut self) -> Option<&mut crate::vs::VsSystem> {
        self.vs.as_deref_mut()
    }

    /// Plugs a Bandai Hyper Shot on the expansion port (or takes it away): see
    /// Whether the Famicom's microphone hears something ([`Self::microphone`]).
    pub const fn set_microphone(&mut self, heard: bool) {
        self.microphone = heard;
    }

    /// Whether the Famicom's microphone hears something, as the host last said.
    #[must_use]
    pub const fn microphone(&self) -> bool {
        self.microphone
    }

    /// Plugs the Konami Hyper Shot with the buttons held, or takes it away
    /// ([`Self::konami_hyper_shot`]).
    pub const fn set_konami_hyper_shot(&mut self, buttons: Option<u8>) {
        self.konami_hyper_shot = match buttons {
            Some(buttons) => Some(buttons & 0x0F),
            None => None,
        };
    }

    /// The Konami Hyper Shot's buttons, `None` when it is not plugged.
    #[must_use]
    pub const fn konami_hyper_shot(&self) -> Option<u8> {
        self.konami_hyper_shot
    }

    /// What the Konami Hyper Shot gives on D1 to D4 of `$4017`: each player's pair while the
    /// last `$4016` write enables it.
    const fn konami_bits(&self) -> u8 {
        let Some(buttons) = self.konami_hyper_shot else {
            return 0;
        };
        let mut enabled = 0;
        if self.outputs & 0x02 == 0 {
            enabled |= 0x03;
        }
        if self.outputs & 0x04 == 0 {
            enabled |= 0x0C;
        }
        (buttons & enabled) << 1
    }

    /// Plugs the pachinko controller with its lever pulled `lever` (0 to
    /// [`PACHINKO_LEVER_MAX`]), or takes it away ([`Self::pachinko`]).
    pub fn set_pachinko(&mut self, lever: Option<u8>) {
        self.pachinko = lever.map(|lever| lever.min(PACHINKO_LEVER_MAX));
    }

    /// The pachinko controller's lever, `None` when it is not plugged.
    #[must_use]
    pub const fn pachinko(&self) -> Option<u8> {
        self.pachinko
    }

    /// The pachinko controller's 16 bits as the strobe latches them, ones after.
    fn pachinko_word(&self) -> u32 {
        let lever = self.pachinko.unwrap_or(0);
        let pad = u32::from(self.port_byte(0));
        pad | (u32::from(!lever.reverse_bits()) << 8) | 0xFFFF_0000
    }

    /// The pachinko controller's next bit, on D1.
    fn pachinko_bit(&mut self) -> u8 {
        if self.pachinko.is_none() {
            return 0;
        }
        if self.strobe {
            return u8::from(self.pachinko_word() & 1 != 0) << 1;
        }
        let bit = u8::from(self.pachinko_shift & 1 != 0) << 1;
        self.pachinko_shift = (self.pachinko_shift >> 1) | 0x8000_0000;
        bit
    }

    /// Plugs the Famicom Network Controller with the keypad keys held (bit 0 the `0` key to
    /// bit 13 `C`, bit 15 通信終了; bit 14 is always read 0), or takes it away.
    pub const fn set_fns_keypad(&mut self, keys: Option<u16>) {
        self.fns_keypad = match keys {
            Some(keys) => Some(keys & 0xBFFF),
            None => None,
        };
    }

    /// The network controller's keypad, `None` when it is not plugged.
    #[must_use]
    pub const fn fns_keypad(&self) -> Option<u16> {
        self.fns_keypad
    }

    /// The network controller's 24 bits as the strobe latches them, ones after.
    fn fns_keypad_word(&self) -> u32 {
        let keys = u32::from(self.fns_keypad.unwrap_or(0));
        u32::from(self.port_byte(0)) | (keys << 8) | 0xFF00_0000
    }

    /// The network controller's next bit, on D1.
    fn fns_keypad_bit(&mut self) -> u8 {
        if self.fns_keypad.is_none() {
            return 0;
        }
        if self.strobe {
            return u8::from(self.fns_keypad_word() & 1 != 0) << 1;
        }
        let bit = u8::from(self.fns_keypad_shift & 1 != 0) << 1;
        self.fns_keypad_shift = (self.fns_keypad_shift >> 1) | 0x8000_0000;
        bit
    }

    /// Plugs ABL Pinball's controller with its plunger drawn `plunger` (clamped to 1 to
    /// [`ABL_PLUNGER_MAX`]), or takes it away ([`Self::abl_pinball`]).
    pub fn set_abl_pinball(&mut self, plunger: Option<u8>) {
        self.abl_pinball = plunger.map(|plunger| {
            let count = self.abl_pinball.map_or(-1, |(_, count)| count);
            (plunger.clamp(1, ABL_PLUNGER_MAX), count)
        });
    }

    /// ABL Pinball's plunger, `None` when its controller is not plugged.
    #[must_use]
    pub fn abl_pinball(&self) -> Option<u8> {
        self.abl_pinball.map(|(plunger, _)| plunger)
    }

    /// ABL Pinball's buttons in `NintendulatorNRS`'s order (D0 Start, D1 the left flipper, D2 the
    /// right one, D3 the nudge, D4 Select), from player one's pad.
    fn abl_buttons(&self) -> u8 {
        let pad = self.port_byte(0);
        let held = |mask: u8| pad & mask != 0;
        u8::from(held(0x08))
            | u8::from(held(0x40 | 0x02)) << 1
            | u8::from(held(0x80 | 0x01)) << 2
            | u8::from(held(0x10 | 0x20)) << 3
            | u8::from(held(0x04)) << 4
    }

    /// Whether ABL Pinball's nudge is held: the chip's IOP3, `$410F` D7.
    #[must_use]
    pub fn abl_nudge(&self) -> bool {
        self.abl_pinball.is_some() && self.abl_buttons() & 0x08 != 0
    }

    /// ABL Pinball's bits on a read of `port` (`Read1`, `Read2`).
    fn abl_bits(&mut self, port: usize) -> u8 {
        let buttons = self.abl_buttons();
        let Some((plunger, count)) = self.abl_pinball.as_mut() else {
            return 0;
        };
        if port == 1 {
            return buttons & 0x07;
        }
        let pulse = u8::from(*count < 0 || *count >= i16::from(*plunger));
        *count += 1;
        if *count >= i16::from(*plunger) {
            *count = -1;
        }
        pulse | ((buttons >> 3) & 0x02)
    }

    /// Whether the pads are a famiclone's, answering 0 after their eighth bit (see
    /// [`Self::ninth_bit`]).
    pub fn set_clone_pads(&mut self, clone: bool) {
        self.ninth_bit = u8::from(!clone);
    }

    /// Plugs ASCII's Turbo File with the content `data` (its 8 KiB, shorter data padded with
    /// zeros), or takes it away.
    pub fn set_turbo_file(&mut self, data: Option<&[u8]>) {
        self.turbo_file = data.map(|data| {
            let mut file = Box::new([0_u8; TURBO_FILE_BYTES]);
            let length = data.len().min(TURBO_FILE_BYTES);
            file[..length].copy_from_slice(&data[..length]);
            file
        });
        self.turbo_position = 0;
    }

    /// The Turbo File's content, none when it is not plugged.
    #[must_use]
    pub fn turbo_file(&self) -> Option<&[u8]> {
        self.turbo_file.as_deref().map(|file| &file[..])
    }

    /// Plugs IGS's Battle Box with the content `data`, or takes it away.
    pub fn set_battle_box(&mut self, data: Option<&[u8]>) {
        self.battle_box = data.map(|data| Box::new(BattleBox::new(data)));
    }

    /// The Battle Box's content, none when it is not plugged.
    #[must_use]
    pub fn battle_box(&self) -> Option<Vec<u8>> {
        self.battle_box.as_deref().map(BattleBox::data)
    }

    /// Plugs the Barcode Battler II on the expansion port, or takes it away (lot BARCODE).
    pub fn set_barcode_battler(&mut self, plugged: bool) {
        if plugged != self.barcode_battler.is_some() {
            self.barcode_battler = plugged.then(Box::default);
        }
    }

    /// The state of the expansion port's devices that the savestate does not hold (the
    /// Barcode Battler's card, the Turbo File's and the Battle Box's content and position, the
    /// keyboard's scan, the tape's recording), for the run-ahead's restore: the extra frames
    /// must leave no trace in them. `None` when no such device is plugged.
    #[must_use]
    pub fn expansion_snapshot(&self) -> Option<ExpansionSnapshot> {
        if self.barcode_battler.is_none()
            && self.turbo_file.is_none()
            && self.battle_box.is_none()
            && self.family_keyboard.is_none()
            && self.data_recorder.is_none()
            && self.subor_keyboard.is_none()
            && self.subor_mouse.is_none()
            && self.ps2_mouse.is_none()
            && self.serial_keyboard.is_none()
            && self.city_patrolman.is_none()
        {
            return None;
        }
        Some(ExpansionSnapshot {
            battler: self.barcode_battler.as_deref().cloned(),
            turbo_file: self
                .turbo_file
                .clone()
                .map(|file| (file, self.turbo_position, self.turbo_last_write)),
            battle_box: self.battle_box.as_deref().cloned(),
            keyboard: self.family_keyboard.as_deref().cloned(),
            tape: self.data_recorder.as_deref().map(DataRecorder::mark),
            subor_keyboard: self.subor_keyboard.as_deref().cloned(),
            subor_mouse: self.subor_mouse.as_deref().cloned(),
            ps2_mouse: self.ps2_mouse.as_deref().cloned(),
            serial_keyboard: self
                .serial_keyboard
                .as_ref()
                .map(|(_, keyboard)| (**keyboard).clone()),
            city_patrolman: self.city_patrolman,
        })
    }

    /// Puts back what [`Self::expansion_snapshot`] took, for the devices still plugged.
    pub fn restore_expansion(&mut self, snapshot: ExpansionSnapshot) {
        if let (Some(battler), Some(state)) =
            (self.barcode_battler.as_deref_mut(), snapshot.battler)
        {
            *battler = state;
        }
        if let (Some(file), Some((state, position, last))) =
            (self.turbo_file.as_deref_mut(), snapshot.turbo_file)
        {
            *file = *state;
            self.turbo_position = position;
            self.turbo_last_write = last;
        }
        if let (Some(battle_box), Some(state)) =
            (self.battle_box.as_deref_mut(), snapshot.battle_box)
        {
            *battle_box = state;
        }
        if let (Some(keyboard), Some(state)) =
            (self.family_keyboard.as_deref_mut(), snapshot.keyboard)
        {
            // The keys are the host's, already set for the next frame.
            let keys = keyboard.keys();
            *keyboard = state;
            keyboard.set_keys(keys);
        }
        if let (Some(recorder), Some(mark)) = (self.data_recorder.as_deref_mut(), snapshot.tape) {
            recorder.restore(mark);
        }
        if let (Some(keyboard), Some(state)) =
            (self.subor_keyboard.as_deref_mut(), snapshot.subor_keyboard)
        {
            let keys = keyboard.keys();
            *keyboard = state;
            keyboard.set_keys(keys);
        }
        if let (Some(mouse), Some(state)) = (self.subor_mouse.as_deref_mut(), snapshot.subor_mouse)
        {
            *mouse = state;
        }
        if let (Some(mouse), Some(state)) = (self.ps2_mouse.as_deref_mut(), snapshot.ps2_mouse) {
            *mouse = state;
        }
        if let (Some((_, keyboard)), Some(state)) =
            (self.serial_keyboard.as_mut(), snapshot.serial_keyboard)
        {
            let keys = keyboard.keys();
            **keyboard = state;
            keyboard.set_keys(keys);
        }
        if let (Some(gun), Some(state)) = (self.city_patrolman.as_mut(), snapshot.city_patrolman) {
            *gun = state;
        }
    }

    /// Plugs the Bit-79's or the PEC-586's keyboard, or takes it away (lot KEYBOARDS).
    pub fn set_serial_keyboard(&mut self, kind: Option<SerialKeyboardKind>) {
        if kind != self.serial_keyboard.as_ref().map(|(own, _)| *own) {
            self.serial_keyboard = kind.map(|kind| (kind, Box::new(SerialKeyboard::new(kind))));
        }
    }

    /// The keys of that keyboard down from now on, bit `row * 8 + n`.
    pub fn set_serial_keys(&mut self, down: u128) {
        if let Some((_, keyboard)) = self.serial_keyboard.as_mut() {
            keyboard.set_keys(down);
        }
    }

    /// Plugs the BBK computers' PS/2 mouse on the second port, or takes it away (NES20DB
    /// step 8).
    pub fn set_ps2_mouse(&mut self, plugged: bool) {
        if plugged != self.ps2_mouse.is_some() {
            self.ps2_mouse = plugged.then(Box::default);
        }
    }

    /// Whether the PS/2 mouse is plugged.
    #[must_use]
    pub const fn ps2_mouse_plugged(&self) -> bool {
        self.ps2_mouse.is_some()
    }

    /// The host's mouse for the PS/2 mouse: a move and the buttons (D0 left, D1 right).
    pub fn move_ps2_mouse(&mut self, dx: i32, dy: i32, buttons: u8) {
        if let Some(mouse) = self.ps2_mouse.as_deref_mut() {
            mouse.move_by(dx, dy, buttons);
        }
    }

    /// Plugs the Subor keyboard on the expansion port, or takes it away (lot KEYBOARDS).
    pub fn set_subor_keyboard(&mut self, plugged: bool) {
        if plugged != self.subor_keyboard.is_some() {
            self.subor_keyboard = plugged.then(Box::default);
        }
    }

    /// The keys of the Subor keyboard down from now on ([`SuborKey::bits`]).
    pub fn set_subor_keys(&mut self, down: u128) {
        if let Some(keyboard) = self.subor_keyboard.as_deref_mut() {
            keyboard.set_keys(down);
        }
    }

    /// Plugs Subor's mouse speaking `protocol` on the first port, or takes it away.
    pub fn set_subor_mouse(&mut self, protocol: Option<SuborMouseProtocol>) {
        if protocol != self.subor_mouse.as_deref().map(SuborMouse::protocol) {
            self.subor_mouse = protocol.map(|protocol| Box::new(SuborMouse::new(protocol)));
        }
    }

    /// Whether Subor's mouse is plugged.
    #[must_use]
    pub const fn subor_mouse_plugged(&self) -> bool {
        self.subor_mouse.is_some()
    }

    /// Moves Subor's mouse by `dx`, `dy` counts, its buttons `buttons` (bit 0 left, bit 1
    /// right).
    pub fn move_subor_mouse(&mut self, dx: i32, dy: i32, buttons: u8) {
        if let Some(mouse) = self.subor_mouse.as_deref_mut() {
            mouse.add_motion(dx, dy, buttons);
        }
    }

    /// Plugs the Family BASIC keyboard on the expansion port, or takes it away (lot KEYBOARDS).
    pub fn set_family_keyboard(&mut self, plugged: bool) {
        if plugged != self.family_keyboard.is_some() {
            self.family_keyboard = plugged.then(Box::default);
        }
    }

    /// Whether the Family BASIC keyboard is plugged.
    #[must_use]
    pub const fn family_keyboard(&self) -> bool {
        self.family_keyboard.is_some()
    }

    /// The keys of the Family BASIC keyboard down from now on, bit `n` for key number `n`
    /// ([`FAMILY_KEYS`]).
    pub fn set_family_keys(&mut self, down: u128) {
        if let Some(keyboard) = self.family_keyboard.as_deref_mut() {
            keyboard.set_keys(down);
        }
    }

    /// Plugs a tape player on the lines `wiring`, for a console of `clocks_per_cycle` master
    /// clocks a CPU cycle, or takes it away (lot KEYBOARDS).
    pub fn set_data_recorder(&mut self, plugged: Option<(u32, TapeWiring)>) {
        match plugged {
            Some((clocks, wiring)) if self.data_recorder_wiring.is_none_or(|own| own != wiring) => {
                self.data_recorder = Some(Box::new(DataRecorder::wired(clocks, wiring)));
                self.data_recorder_wiring = Some(wiring);
            }
            None => {
                self.data_recorder = None;
                self.data_recorder_wiring = None;
            }
            Some(_) => {}
        }
    }

    /// Whether the tape player is on a board's lines rather than `$4016`'s.
    fn tape_on_board(&self) -> bool {
        matches!(
            self.data_recorder_wiring,
            Some(TapeWiring::Pec586Board | TapeWiring::Pec586BoardLarge)
        )
    }

    /// The board-wired tape's input (mappers 257 and 371): what a `$5xxx` read at `address`
    /// gets on D2, `None` when no such player answers there (`$55xx`, `$53xx` on 257's large
    /// board).
    #[must_use]
    pub fn board_tape_read(&self, address: u16, cycle: i64) -> Option<u8> {
        let page = match self.data_recorder_wiring {
            Some(TapeWiring::Pec586Board) => 5,
            Some(TapeWiring::Pec586BoardLarge) => 3,
            _ => return None,
        };
        ((address >> 8) & 7 == page)
            .then(|| self.data_recorder.as_deref().map_or(0, |r| r.read(cycle)))
    }

    /// The board-wired tape's `$51xx` write: D0 (or D2 on 257's large board) to the tape.
    pub fn board_tape_write(&mut self, value: u8, cycle: i64) {
        if self.tape_on_board() {
            if let Some(recorder) = self.data_recorder.as_deref_mut() {
                recorder.write(value, cycle);
            }
        }
    }

    /// The Data Recorder, when it is plugged.
    #[must_use]
    pub fn data_recorder(&self) -> Option<&DataRecorder> {
        self.data_recorder.as_deref()
    }

    /// The Data Recorder to drive (play, record, stop), when it is plugged.
    pub fn data_recorder_mut(&mut self) -> Option<&mut DataRecorder> {
        self.data_recorder.as_deref_mut()
    }

    /// Whether the Barcode Battler II is on the expansion port.
    #[must_use]
    pub const fn barcode_battler(&self) -> bool {
        self.barcode_battler.is_some()
    }

    /// Swipes the card of `digits` (as [`crate::barcode::parse`] gives them) through the
    /// Barcode Battler II; `false` when it is not plugged.
    pub fn swipe_battler(&mut self, digits: &[u8]) -> bool {
        self.barcode_battler.as_deref_mut().is_some_and(|battler| {
            battler.swipe(digits);
            true
        })
    }

    fn write_turbo_file(&mut self, value: u8) {
        let Some(file) = self.turbo_file.as_deref_mut() else {
            return;
        };
        if value & 0x02 == 0 {
            self.turbo_position = 0;
        }
        if value & 0x04 == 0 && self.turbo_last_write & 0x04 != 0 {
            let (byte, bit) = (self.turbo_position / 8, self.turbo_position % 8);
            if value & 0x01 != 0 {
                file[byte] |= 1 << bit;
            } else {
                file[byte] &= !(1 << bit);
            }
            self.turbo_position = (self.turbo_position + 1) % (TURBO_FILE_BYTES * 8);
        }
        self.turbo_last_write = value;
    }

    /// What the Turbo File answers on `$4017`: the bit at its position, on D2.
    fn turbo_file_bits(&self) -> u8 {
        self.turbo_file.as_deref().map_or(0, |file| {
            let (byte, bit) = (self.turbo_position / 8, self.turbo_position % 8);
            ((file[byte] >> bit) & 1) << 2
        })
    }

    /// Plugs the Oeka Kids tablet with where its pen is, or takes it away.
    pub fn set_tablet(&mut self, tablet: Option<Tablet>) {
        self.tablet = tablet;
    }

    /// The Oeka Kids tablet's pen, `None` when it is not plugged.
    #[must_use]
    pub const fn tablet(&self) -> Option<Tablet> {
        self.tablet
    }

    /// The tablet's share of a `$4016` write (MesenCE `OekaKidsTablet::WriteRam`).
    fn write_tablet(&mut self, value: u8) {
        let Some(pen) = self.tablet else {
            return;
        };
        let clock = value & 0x02 != 0;
        if value & 0x01 != 0 {
            if !self.tablet_clock && clock {
                self.tablet_shift <<= 1;
            }
            self.tablet_clock = clock;
        } else {
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // within a byte
            let scale = |value: i32, from: f64, to: f64| {
                ((f64::from(value.max(0)) / from * to) as u32) & 0xFF
            };
            let x = scale(pen.x + 8, 256.0, 240.0);
            let y = scale(pen.y - 14, 240.0, 256.0);
            self.tablet_shift =
                (x << 10) | (y << 2) | (u32::from(pen.touch) << 1) | u32::from(pen.click);
        }
    }

    /// What the tablet answers on `$4017` (MesenCE `OekaKidsTablet::ReadRam`).
    fn tablet_bits(&self) -> u8 {
        if self.tablet.is_none() || self.outputs & 0x01 == 0 {
            return 0;
        }
        if self.tablet_clock {
            if self.tablet_shift & 0x4_0000 != 0 {
                0x00
            } else {
                0x08
            }
        } else {
            0x04
        }
    }

    /// Plugs a box of buttons with the buttons held (bit `n` is its button `n`), or takes it
    /// away.
    pub fn set_button_box(&mut self, button_box: Option<(ButtonBox, u32)>) {
        self.button_box = button_box;
    }

    /// The box of buttons plugged and the buttons held.
    #[must_use]
    pub const fn button_box(&self) -> Option<(ButtonBox, u32)> {
        self.button_box
    }

    /// What the strobe latches of the box of buttons.
    fn button_box_word(&self) -> u32 {
        let Some((device, held)) = self.button_box else {
            return 0;
        };
        let bit = |button: u32, value: u32| if held & (1 << button) != 0 { value } else { 0 };
        match device {
            ButtonBox::PartyTap => held & 0x3F,
            ButtonBox::ExcitingBoxing => 0,
            // The row of the last `$4016` write's bits 1-2 (MesenCE's table).
            ButtonBox::JissenMahjong => match (self.outputs >> 1) & 0x03 {
                1 => (8..14).fold(0, |word, tile| word | bit(tile, 0x80 >> (tile - 8))),
                2 => (0..8).fold(0, |word, tile| word | bit(tile, 0x80 >> tile)),
                3 => [14, 15, 16, 17, 18, 19, 20]
                    .into_iter()
                    .zip([0x80, 0x40, 0x20, 0x10, 0x08, 0x04, 0x02])
                    .fold(0, |word, (button, value)| word | bit(button, value)),
                _ => 0,
            },
            ButtonBox::NetworkController => 0,
        }
    }

    /// What the box of buttons answers on `$4017`.
    fn button_box_bits(&mut self) -> u8 {
        let Some((device, held)) = self.button_box else {
            return 0;
        };
        match device {
            ButtonBox::PartyTap => {
                if self.strobe {
                    self.button_box_shift = self.button_box_word();
                    self.button_box_reads = 0;
                }
                if self.button_box_reads < 2 {
                    let value = ((self.button_box_shift & 0x07) as u8) << 2;
                    self.button_box_shift >>= 3;
                    self.button_box_reads += 1;
                    value
                } else {
                    0x14
                }
            }
            ButtonBox::ExcitingBoxing => {
                let group = if self.outputs & 0x02 == 0 {
                    held
                } else {
                    held >> 4
                };
                ((!group & 0x0F) as u8) << 1
            }
            ButtonBox::JissenMahjong => {
                if self.strobe {
                    self.button_box_shift = self.button_box_word();
                }
                let value = ((self.button_box_shift & 1) as u8) << 1;
                self.button_box_shift >>= 1;
                value
            }
            ButtonBox::NetworkController => 0,
        }
    }

    /// Plugs City Patrolman's gun, or takes it away (lot UM6578). Port 2 is to be a Zapper:
    /// the gun takes its aim and trigger.
    pub fn set_city_patrolman(&mut self, plugged: bool) {
        if plugged != self.city_patrolman.is_some() {
            self.city_patrolman = plugged.then(CityPatrolman::new);
        }
    }

    /// Whether City Patrolman's gun is plugged.
    #[must_use]
    pub const fn city_patrolman(&self) -> bool {
        self.city_patrolman.is_some()
    }

    /// [`Self::hyper_shot`].
    pub const fn set_hyper_shot(&mut self, plugged: bool) {
        self.hyper_shot = plugged;
    }

    /// Whether a Bandai Hyper Shot is on the expansion port.
    #[must_use]
    pub const fn hyper_shot(&self) -> bool {
        self.hyper_shot
    }

    /// Plugs an accessory, or takes it away.
    pub fn set_accessory(&mut self, accessory: Accessory) {
        if self.accessory != accessory {
            self.accessory = accessory;
            self.accessory_latch = 0;
            self.accessory_count = 0;
            self.mouse = (0, 0, 0);
        }
    }

    /// The accessory plugged.
    #[must_use]
    pub const fn accessory(&self) -> Accessory {
        self.accessory
    }

    /// Where the paddle's knob is, 0 at one end of its travel and 1 at the other, and whether
    /// its button is held. The game reads a byte between 84 and 244 (MesenCE and NesHawk, `0x54`
    /// to `0xF4`; FCEUX's 98 to 242 leaves out both ends).
    pub fn set_paddle(&mut self, position: f32, button: bool) {
        let position = if position.is_finite() {
            position.clamp(0.0, 1.0)
        } else {
            0.5
        };
        // 0 to 160, within a byte.
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let travel = (position * 160.0).round() as u8;
        self.paddle = (84 + travel.min(160), button);
    }

    /// Moves the mouse by `dx` to the right and `dy` downwards, in its own counts, and gives its
    /// buttons (bit 0 the left one, bit 1 the right one). The movement adds up until the game
    /// latches it.
    pub fn move_mouse(&mut self, dx: i32, dy: i32, buttons: u8) {
        self.mouse.0 = self.mouse.0.saturating_add(dx);
        self.mouse.1 = self.mouse.1.saturating_add(dy);
        self.mouse.2 = buttons & 0x03;
    }

    /// The buttons held on the mat, button 1 in bit 0 to button 12 in bit 11.
    pub const fn set_mat(&mut self, buttons: u16) {
        self.mat = buttons & 0x0FFF;
    }

    /// Plugs the adapter for players three and four, or takes it away.
    pub const fn set_multitap(&mut self, multitap: Multitap) {
        self.multitap = multitap;
    }

    /// The adapter for players three and four.
    #[must_use]
    pub const fn multitap(&self) -> Multitap {
        self.multitap
    }

    /// Gives the pads of players three (low byte) and four (high byte), in a pad's order: the
    /// registers take them at the next strobe, or at once while the strobe is held.
    pub fn set_extra_pads(&mut self, word: u16) {
        if self.extra_word != word {
            self.extra_word = word;
            if self.strobe {
                self.extra_shift = word.to_le_bytes();
            }
        }
    }

    /// The input word of the current frame: port 0 in the low byte, port 1 in the high byte.
    #[must_use]
    pub const fn input_word(&self) -> u16 {
        self.input_word
    }

    const fn check(port: usize) -> Result<(), InvalidPort> {
        if port < Self::PORT_COUNT {
            Ok(())
        } else {
            Err(InvalidPort(port))
        }
    }

    /// What is plugged into `port`.
    ///
    /// # Errors
    ///
    /// [`InvalidPort`] when `port` is not 0 or 1.
    pub const fn port_type(&self, port: usize) -> Result<ControllerPortType, InvalidPort> {
        match Self::check(port) {
            Ok(()) => Ok(self.types[port]),
            Err(error) => Err(error),
        }
    }

    /// Plugs `kind` into `port`.
    ///
    /// # Errors
    ///
    /// [`InvalidPort`] when `port` is not 0 or 1.
    pub fn set_port_type(
        &mut self,
        port: usize,
        kind: ControllerPortType,
    ) -> Result<(), InvalidPort> {
        Self::check(port)?;
        self.types[port] = kind;
        Ok(())
    }

    /// Latches the input word of a new frame (REQ-CORE-022). While the strobe is held high
    /// the shift registers reload continuously.
    pub fn begin_frame(&mut self, input_word: u16) {
        // A VS. System's cabinet counts its coin lines down and its wiring presents the word to
        // the two ports its own way: **once a frame, here, and never per read** (lot MF-VS
        // step 5, `crate::vs::VsSystem::input_word`).
        #[cfg(feature = "board-vs-system")]
        let input_word = match self.vs.as_deref_mut() {
            Some(vs) => {
                vs.begin_frame();
                vs.input_word(input_word)
            }
            None => input_word,
        };

        self.input_word = input_word;
        if self.strobe {
            self.reload();
            self.reload_at = 0;
        }
    }

    /// Replaces the input word inside a frame (lot FIDPLUS-B step 2): the shift registers take it
    /// when the game next strobes `$4016`, or at once while the strobe is held. The VS. System's
    /// cabinet keeps its once-a-frame word.
    pub fn set_live_word(&mut self, input_word: u16) {
        #[cfg(feature = "board-vs-system")]
        if self.vs.is_some() {
            return;
        }
        if self.input_word == input_word {
            // The same word: nothing to take (a slice that only goes on with the frame).
            return;
        }
        self.input_word = input_word;
        if self.strobe {
            // The strobe held high reloads the registers continuously: they show the new word
            // now. A reload already scheduled for the strobe's fall stays as it was.
            self.reload();
        }
    }

    /// Stores where the Zapper of `port` is aimed this frame (REQ-CORE-060).
    ///
    /// # Errors
    ///
    /// [`InvalidPort`] when `port` is not 0 or 1.
    pub fn set_zapper_position(
        &mut self,
        port: usize,
        position: ZapperPosition,
    ) -> Result<(), InvalidPort> {
        Self::check(port)?;
        self.zapper[port] = position;
        Ok(())
    }

    /// Asks `source` for the aim of every port that has a Zapper plugged in (REQ-CORE-060).
    pub fn aim_zappers(&mut self, mut source: impl FnMut(usize) -> ZapperPosition) {
        for port in 0..Self::PORT_COUNT {
            if self.types[port] == ControllerPortType::Zapper {
                self.zapper[port] = source(port);
            }
        }
    }

    /// Where the Zapper of `port` is aimed.
    ///
    /// # Errors
    ///
    /// [`InvalidPort`] when `port` is not 0 or 1.
    pub const fn zapper_position(&self, port: usize) -> Result<ZapperPosition, InvalidPort> {
        match Self::check(port) {
            Ok(()) => Ok(self.zapper[port]),
            Err(error) => Err(error),
        }
    }

    /// The eight buttons of `port` as a byte: A, B, Select, Start, Up, Down, Left, Right
    /// from bit 0 to bit 7 (REQ-CORE-022). Zero for a port that does not exist.
    #[must_use]
    pub const fn port_byte(&self, port: usize) -> u8 {
        if port < Self::PORT_COUNT {
            self.input_word.to_le_bytes()[port]
        } else {
            0
        }
    }

    /// Reads $4016 (port 0) or $4017 (port 1) on CPU cycle `cycle`. Bits 5 to 7 are the stale bus
    /// contents. `sees_light` answers the Zapper's light detection for an aim (REQ-CORE-062); it
    /// is only called for a Zapper port.
    pub fn read(
        &mut self,
        port: usize,
        open_bus: u8,
        cycle: i64,
        sees_light: impl FnOnce(ZapperPosition) -> bool,
    ) -> u8 {
        if port == 0 {
            if let Some(gun) = self.city_patrolman.as_mut() {
                return gun.read() | (open_bus & 0xE0);
            }
        }
        if self.accessory == Accessory::None || port >= Self::PORT_COUNT {
            return self.read_plain(port, open_bus, cycle, sees_light);
        }
        self.settle_strobe(cycle);
        let high = open_bus & 0xE0;
        match (self.accessory, port) {
            (Accessory::VausNes, 1) => {
                (self.paddle_bit() << 4) | (u8::from(self.paddle.1) << 3) | high
            }
            (Accessory::SnesMouse, 1) => self.mouse_bit() | high,
            (Accessory::PowerPad { .. }, 1) => {
                let count = self.accessory_count;
                self.accessory_count = count.saturating_add(1);
                let latch = self.accessory_latch;
                let mut value = 0;
                // Eight buttons on D3 and four on D4, then ones.
                if count >= 8 || (latch >> count) & 1 != 0 {
                    value |= 0x08;
                }
                if count >= 4 || (latch >> (count + 8)) & 1 != 0 {
                    value |= 0x10;
                }
                value | high
            }
            (Accessory::VausFamicom, 0) => {
                self.read_plain(port, open_bus, cycle, sees_light) | (u8::from(self.paddle.1) << 1)
            }
            (Accessory::VausFamicom, _) => {
                let knob = self.paddle_bit() << 1;
                self.read_plain(port, open_bus, cycle, sees_light) | knob
            }
            (Accessory::FamilyTrainer { side_b }, 1) => {
                let row = self.family_trainer_row(side_b) << 1;
                self.read_plain(port, open_bus, cycle, sees_light) | row
            }
            _ => self.read_plain(port, open_bus, cycle, sees_light),
        }
    }

    /// The next bit of the paddle's knob: eight from the highest, then ones.
    fn paddle_bit(&mut self) -> u8 {
        let count = self.accessory_count;
        if count >= 8 {
            return 1;
        }
        self.accessory_count = count + 1;
        u8::from((self.accessory_latch >> (7 - count)) & 1 != 0)
    }

    /// The next bit of the mouse: 32 from the highest, then ones. A read while the strobe is
    /// held moves its sensitivity on.
    fn mouse_bit(&mut self) -> u8 {
        if self.strobe {
            self.mouse_sensitivity = (self.mouse_sensitivity + 1) % 3;
        }
        let count = self.accessory_count;
        if count >= 32 {
            return 1;
        }
        self.accessory_count = count + 1;
        u8::from((self.accessory_latch >> (31 - count)) & 1 != 0)
    }

    /// The row of the Family Trainer mat the last `$4016` write selects, four bits, a held
    /// button a zero (FCEUX, `ftrainer.cpp`).
    fn family_trainer_row(&self, side_b: bool) -> u8 {
        let mat = u32::from(self.mat);
        // Every row whose line is low is read at once, their buttons together (MesenCE,
        // `FamilyMatTrainer.h`; FCEUX reads the first one only).
        let mut row = 0;
        if self.outputs & 0x01 == 0 {
            row |= mat >> 8;
        }
        if self.outputs & 0x02 == 0 {
            row |= mat >> 4;
        }
        if self.outputs & 0x04 == 0 {
            row |= mat;
        }
        let row = (!row & 0x0F).to_le_bytes()[0];
        if side_b {
            ((row & 0x08) >> 3) | ((row & 0x04) >> 1) | ((row & 0x02) << 1) | ((row & 0x01) << 3)
        } else {
            row
        }
    }

    /// What the strobe latches of the accessory.
    fn latch_accessory(&mut self) {
        self.accessory_count = 0;
        match self.accessory {
            Accessory::VausNes | Accessory::VausFamicom => {
                self.accessory_latch = u32::from(!self.paddle.0);
            }
            Accessory::PowerPad { side_b } => {
                let places = POWER_PAD_BITS[usize::from(side_b)];
                self.accessory_latch = (0..12)
                    .filter(|button| (self.mat >> button) & 1 != 0)
                    .fold(0, |bits, button| bits | (1_u32 << places[button]));
            }
            // The mouse latches when the strobe falls ([`Self::write`]).
            Accessory::SnesMouse | Accessory::FamilyTrainer { .. } | Accessory::None => {}
        }
    }

    /// The mouse's 32 bits, as the strobe's fall latches them: a zero byte, its buttons,
    /// sensitivity and signature, then the vertical and the horizontal movement as a sign and
    /// seven bits.
    fn latch_mouse(&mut self) {
        let (dx, dy, buttons) = self.mouse;
        self.mouse = (0, 0, buttons);
        let sensitivity = u32::from(self.mouse_sensitivity);
        // The direction bits keep the last direction moved.
        if dx != 0 {
            self.mouse_directions.0 = dx < 0;
        }
        if dy != 0 {
            self.mouse_directions.1 = dy < 0;
        }
        // The sensitivity is the mouse's acceleration: the low and medium settings turn a count
        // into another by MesenCE's tables (`SnesMouse.h`), counts from 7 on as 7.
        let part = |moved: i32, negative: bool| -> u32 {
            let length = moved.unsigned_abs().min(127);
            let length = match sensitivity {
                0 => length,
                level => {
                    let row = MOUSE_SENSITIVITY[(level as usize - 1).min(1)];
                    u32::from(row[length.min(7) as usize])
                }
            };
            length | if negative { 0x80 } else { 0 }
        };
        let status = 0x01 | (sensitivity << 4) | (u32::from(buttons) << 6);
        let (left, up) = self.mouse_directions;
        self.accessory_latch = (status << 16) | (part(dy, up) << 8) | part(dx, left);
        self.accessory_count = 0;
    }

    /// [`Self::read`] without an accessory.
    fn read_plain(
        &mut self,
        port: usize,
        open_bus: u8,
        cycle: i64,
        sees_light: impl FnOnce(ZapperPosition) -> bool,
    ) -> u8 {
        if port >= Self::PORT_COUNT {
            return open_bus & 0xE0;
        }

        self.settle_strobe(cycle);

        if self.types[port] == ControllerPortType::Zapper {
            // Bit 4 is the trigger, copied straight from the input word; bit 3 is 0 when
            // light is seen; every other bit is zero (REQ-CORE-061).
            let mut value = self.port_byte(port) & 0x10;
            if !sees_light(self.zapper[port]) {
                value |= 0x08;
            }

            return value;
        }

        // The adapters for four players are not a cabinet's.
        #[cfg(feature = "board-vs-system")]
        let multitap = if self.vs.is_some() {
            Multitap::None
        } else {
            self.multitap
        };
        #[cfg(not(feature = "board-vs-system"))]
        let multitap = self.multitap;

        let count = self.shift_count[port];
        let bit = if self.strobe {
            // Reads taken while the strobe is high always show button A.
            let mut bit = self.shift[port] & 0x01;
            if multitap == Multitap::Famicom {
                bit |= (self.extra_shift[port] & 0x01) << 1;
            }
            bit
        } else if count >= 8 {
            match multitap {
                // The pad of player three or four, then the signature, then ones.
                Multitap::FourScore if count < 24 => {
                    self.shift_count[port] += 1;
                    if count < 16 {
                        (self.extra_shift[port] >> (count - 8)) & 0x01
                    } else {
                        u8::from(count == if port == 0 { 19 } else { 18 })
                    }
                }
                Multitap::Famicom => 0x03,
                // The ninth read and the ones after it return 1 on an official controller
                // (REQ-CORE-022, notes), 0 on a VT famiclone's ([`Self::ninth_bit`]).
                _ => self.ninth_bit,
            }
        } else {
            let mut bit = self.shift[port] & 0x01;
            if multitap == Multitap::Famicom {
                bit |= ((self.extra_shift[port] >> count) & 0x01) << 1;
            }
            self.shift[port] >>= 1;
            self.shift_count[port] += 1;
            bit
        };

        // Bits 5 to 7 of a $4016/$4017 read are the stale bus contents (nesdev) — **except on a
        // VS. System**, where the cabinet drives bits 2 to 7 with the coin slots, the service
        // button and the eight DIP switches (`crate::vs::VsSystem::port_bits`). One test of an
        // `Option`, on a path `NesBus::read_io_register` already keeps `#[cold]` and out of line.
        #[cfg(feature = "board-vs-system")]
        if let Some(vs) = self.vs.as_deref() {
            return bit | vs.port_bits(port);
        }

        // A Bandai Hyper Shot's own buttons are read on D1 of `$4016`, in a pad's order.
        let gun = if port == 0 && self.hyper_shot {
            (bit & 0x01) << 1
        } else {
            0
        };
        // The Famicom's microphone, on D2 of `$4016`.
        let microphone = if port == 0 && self.microphone {
            0x04
        } else {
            0
        };
        // The Konami Hyper Shot, on D1 to D4 of `$4017`.
        let runner = if port == 1 { self.konami_bits() } else { 0 };
        // A box of buttons on the expansion port, on `$4017`.
        let buttons = if port == 1 {
            self.button_box_bits()
                | self.tablet_bits()
                | self.turbo_file_bits()
                | self.battle_box.as_deref_mut().map_or(0, BattleBox::read)
                | self
                    .barcode_battler
                    .as_deref_mut()
                    .map_or(0, crate::barcode::BarcodeBattler::read)
        } else {
            0
        };
        // The pachinko controller, on D1 of `$4016`.
        let pachinko = if port == 0 {
            self.pachinko_bit() | self.fns_keypad_bit()
        } else {
            0
        };
        // ABL Pinball's controller, in the pads' place.
        let (bit, pachinko) = if self.abl_pinball.is_some() {
            (0, pachinko | self.abl_bits(port))
        } else {
            (bit, pachinko)
        };
        // Lot KEYBOARDS: Subor's mouse in place of the first pad.
        let bit = match (port, self.subor_mouse.as_deref_mut()) {
            (0, Some(mouse)) => mouse.read(),
            _ => bit,
        };
        // NES20DB step 8: the BBK's PS/2 mouse in place of the second pad.
        let bit = match (port, self.ps2_mouse.as_deref_mut()) {
            (1, Some(mouse)) => mouse.read(cycle),
            _ => bit,
        };
        // Lot KEYBOARDS: the Family BASIC keyboard on D1-D4 of `$4017`, the tape on D1 of
        // `$4016`.
        let serial = match (port, self.serial_keyboard.as_mut()) {
            (0, Some((SerialKeyboardKind::Bit79, keyboard)))
            | (1, Some((SerialKeyboardKind::Pec586, keyboard))) => keyboard.read(),
            _ => 0,
        };
        let keyboard = serial
            | match port {
                0 if !self.tape_on_board() => self
                    .data_recorder
                    .as_deref()
                    .map_or(0, |recorder| recorder.read(cycle)),
                0 => 0,
                _ => {
                    self.family_keyboard
                        .as_deref()
                        .map_or(0, FamilyKeyboard::read)
                        | self
                            .subor_keyboard
                            .as_deref()
                            .map_or(0, SuborKeyboard::read)
                }
            };
        bit | gun | microphone | runner | pachinko | buttons | keyboard | (open_bus & 0xE0)
    }

    /// Writes $4016 on CPU cycle `cycle`: bit 0 is the strobe (REQ-CORE-022).
    ///
    /// **The shift registers reload on a put cycle the strobe line is high for, and the line a
    /// write raises is high from the cycle *after* it.** `AccuracyCoin`'s `Controller Strobing`
    /// 3 and 4 ask it as a question — "Do controller strobes only happen when the CPU
    /// transitions from a get cycle to a put cycle?" — and answer it with `DEC $4016`, which
    /// writes `$41` on its fifth cycle and `$40` on its sixth, holding the line high for exactly
    /// one cycle. The ROM annotates both runs cycle by cycle, and the `LDA <$00` before the
    /// second one carries three tokens for its three cycles, which fixes the alignment: each
    /// `DEC` carries seven tokens for six cycles, so the last one is the cycle *after* the
    /// instruction.
    ///
    /// * test 3 — `(get) (put) (get) (put) (get) [PUT]`: the raising write is on cycle 5, a
    ///   **get** cycle, and cycle 6 is a **put**. The controllers **are** strobed, and the test
    ///   reads the pad and requires `$00`, the unpressed buttons.
    /// * test 4 — `(put) (get) (put) (get) (put) [GET]`: the raising write is on a **put** cycle
    ///   and cycle 6 is a **get**. They are **not strobed at all**, and the test requires `$FF`,
    ///   a shift register left depleted by the reads before it.
    ///
    /// Both rows are the same rule: the value a write puts on the bus latches at the **end** of
    /// its cycle, so the line raised on cycle 5 is high *during cycle 6* and the reload fires on
    /// cycle 6 exactly when cycle 6 is a put cycle. The cycle-6 write of `$40` only takes the
    /// line low from cycle 7, which is why it does not undo test 3's reload — and why in test 4,
    /// where the reload was waiting for cycle 7, it does.
    ///
    /// So a write that raises the line arms the reload for the first put cycle **after** its own
    /// cycle — a put cycle is an **odd** one in this core's numbering, where a get cycle is even
    /// ([`NesBus::run_dma`](crate::NesBus)) — and a write that lowers it applies a reload armed
    /// for a cycle at or before its own and cancels any armed for a later one.
    ///
    /// A line held high for more than one cycle necessarily covers a put cycle, which is why the
    /// `LDA #1 / STA $4016 / LDA #0 / STA $4016` of every game reads the pad exactly as it did
    /// before: the two writes are at least two cycles apart, and the armed cycle is at most
    /// `cycle + 2`.
    ///
    /// The reload is applied **lazily**, by [`Self::settle_strobe`] from the next read or write:
    /// nothing per cycle has to ask.
    pub fn write(&mut self, value: u8, cycle: i64) {
        let strobe = value & 0x01 != 0;
        self.outputs = value & 0x07;
        self.write_tablet(value);
        self.write_turbo_file(value);
        if let Some(battle_box) = self.battle_box.as_deref_mut() {
            battle_box.write(value);
        }
        if let Some(keyboard) = self.family_keyboard.as_deref_mut() {
            keyboard.write(value);
        }
        let on_board = self.tape_on_board();
        if let Some(recorder) = self.data_recorder.as_deref_mut().filter(|_| !on_board) {
            recorder.write(value, cycle);
        }
        if let Some(keyboard) = self.subor_keyboard.as_deref_mut() {
            keyboard.write(value);
        }
        if let Some(mouse) = self.subor_mouse.as_deref_mut() {
            mouse.write(value);
        }
        if let Some(mouse) = self.ps2_mouse.as_deref_mut() {
            mouse.write(value, cycle);
        }
        if let Some((_, keyboard)) = self.serial_keyboard.as_mut() {
            keyboard.write(value);
        }
        if self.city_patrolman.is_some() {
            // The trigger pulled with the aim off the screen is the reload (the Zapper's "shot
            // off the screen"), FIDELITY-LEADS UM5. The Zapper's byte is what its port reads:
            // bit 4 set while the trigger is released (`zax_render::zapper::RELEASED_BYTE`).
            let aim = self.zapper[1];
            let held = self.port_byte(1) & 0x10 == 0;
            let on_screen = aim.is_on_screen();
            if let Some(gun) = self.city_patrolman.as_mut() {
                gun.write(value, cycle, || {
                    CityPatrolman::word(aim, held && on_screen, held && !on_screen)
                });
            }
        }

        // A reload armed for this cycle or an earlier one has happened: this write's own level
        // only reaches the line from the next cycle, so it cannot take it back.
        self.settle_strobe(cycle);

        // The first put cycle this level covers, counted from the cycle after this one, or none
        // while the line is low.
        self.reload_at = if strobe { (cycle + 1) | 1 } else { 0 };
        if self.strobe && !strobe && self.accessory == Accessory::SnesMouse {
            self.latch_mouse();
        }
        // The mahjong controller latches the row the write that ends the strobe selects
        // (MesenCE: the row is set before the strobe is processed).
        if self.strobe && !strobe && matches!(self.button_box, Some((ButtonBox::JissenMahjong, _)))
        {
            self.button_box_shift = self.button_box_word();
        }
        self.strobe = strobe;
    }

    /// Reloads the shift registers when a strobe armed by [`Self::write`] has reached a put cycle
    /// at or before `through`. Called from every observer of the registers, so the deferral costs
    /// nothing per cycle; the reload itself is idempotent while `input_word` stands still.
    fn settle_strobe(&mut self, through: i64) {
        if self.reload_at != 0 && through >= self.reload_at {
            self.reload_at = 0;
            self.reload();
        }
    }

    /// The OUT0-OUT2 lines of the last `$4016` write (see [`Self::outputs`]).
    #[must_use]
    pub const fn outputs(&self) -> u8 {
        self.outputs
    }

    /// Returns the ports to their power-on state; the plugged devices stay (as in the
    /// reference).
    pub fn reset(&mut self) {
        self.input_word = 0;
        self.strobe = false;
        self.reload_at = 0;
        self.outputs = 0;
        self.extra_word = 0;
        self.extra_shift = [0; Self::PORT_COUNT];
        self.shift = [0; Self::PORT_COUNT];
        self.shift_count = [0; Self::PORT_COUNT];
        self.zapper = [ZapperPosition::OFF_SCREEN; Self::PORT_COUNT];
    }

    fn reload(&mut self) {
        for port in 0..Self::PORT_COUNT {
            self.shift[port] = self.port_byte(port);
            self.shift_count[port] = 0;
        }
        self.extra_shift = self.extra_word.to_le_bytes();
        if self.pachinko.is_some() {
            self.pachinko_shift = self.pachinko_word();
        }
        if self.fns_keypad.is_some() {
            self.fns_keypad_shift = self.fns_keypad_word();
        }
        if self.button_box.is_some() {
            self.button_box_shift = self.button_box_word();
            self.button_box_reads = 0;
        }
        if self.accessory != Accessory::None {
            self.latch_accessory();
        }
    }
}

/// What [`InputPorts::expansion_snapshot`] keeps.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExpansionSnapshot {
    battler: Option<crate::barcode::BarcodeBattler>,
    turbo_file: Option<(Box<[u8; TURBO_FILE_BYTES]>, usize, u8)>,
    battle_box: Option<BattleBox>,
    keyboard: Option<FamilyKeyboard>,
    tape: Option<TapeMark>,
    subor_keyboard: Option<SuborKeyboard>,
    subor_mouse: Option<SuborMouse>,
    ps2_mouse: Option<Ps2Mouse>,
    serial_keyboard: Option<SerialKeyboard>,
    city_patrolman: Option<CityPatrolman>,
}

impl InputPorts {
    /// Appends the port state to `writer` (REQ-CORE-090).
    pub fn save_state(&self, writer: &mut StateWriter) {
        writer.write_u16(self.input_word);
        writer.write_bool(self.strobe);
        for port in 0..Self::PORT_COUNT {
            writer.write_u8(self.types[port] as u8);
            writer.write_u8(self.shift[port]);
            writer.write_u32(self.shift_count[port]);
            writer.write_i32(self.zapper[port].x);
            writer.write_i32(self.zapper[port].y);
        }

        // The cabinet, **for a VS machine only**, so that a NES block is byte for byte the block
        // it was: see `crate::vs::VsSystem::save_state` for why that leaves the format version
        // alone.
        #[cfg(feature = "board-vs-system")]
        if let Some(vs) = self.vs.as_deref() {
            vs.save_state(writer);
        }
    }

    /// Restores the port state from `reader` (REQ-CORE-091).
    ///
    /// # Errors
    /// [`InvalidState`] when the block is truncated or names an unknown device.
    pub fn load_state(&mut self, reader: &mut StateReader) -> Result<(), InvalidState> {
        self.input_word = reader.read_u16()?;
        self.strobe = reader.read_bool()?;
        // Not in the block, and nothing is lost (REQ-CORE-091, the format is unchanged). A strobe
        // that is **high** reloads on every put cycle it is high for, so a reload is always due:
        // 1 is before any cycle a loaded state can be at, and the first observer settles it. A
        // strobe that is low can have no reload armed, [`Self::write`] having taken it back.
        //
        // The reload is armed rather than performed here so that the bytes just read stay exactly
        // as the block gave them and saving again writes the same ones (REQ-CORE-092). In the
        // ordinary case — a `$4016` write of 1 some cycles ago — it settles to a no-op anyway,
        // the registers already holding `port_byte` with a count of 0.
        self.reload_at = i64::from(self.strobe);
        for port in 0..Self::PORT_COUNT {
            self.types[port] = match reader.read_u8()? {
                0 => ControllerPortType::Controller,
                1 => ControllerPortType::Zapper,
                other => {
                    return Err(InvalidState::corrupt(format!(
                        "Corrupt savestate: unknown controller port type {other}."
                    )))
                }
            };
            self.shift[port] = reader.read_u8()?;
            self.shift_count[port] = reader.read_u32()?;
            let x = reader.read_i32()?;
            let y = reader.read_i32()?;
            self.zapper[port] = ZapperPosition::new(x, y);
        }

        // The machine the block is being loaded into is the one the block was written from — the
        // state carries the ROM — so the reader knows whether these bytes are there.
        #[cfg(feature = "board-vs-system")]
        if let Some(vs) = self.vs.as_deref_mut() {
            vs.load_state(reader)?;
        }

        Ok(())
    }
}
