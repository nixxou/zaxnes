// Board names (UxROM, AxROM) read as prose; the register structs carry the IRQ flags of the
// hardware, which are independent bits.
#![allow(clippy::doc_markdown, clippy::struct_excessive_bools)]
//! The mapper boards (port of `src/Zax.Nes/Cartridges/Mappers`).
//!
//! Every board is a small struct that implements [`Mapper`]; the [`super::Board`] enum
//! dispatches to it. The memories shared by all boards stay in the
//! [`CartridgeMemory`] the cartridge owns and are passed to each call.

/// Implements [`Mapper::banks`] for a board with a `banks: BankWindows` field.
macro_rules! banked {
    () => {
        fn banks(&self) -> Option<&$crate::cartridges::BankWindows> {
            Some(&self.banks)
        }

        fn banks_mut(&mut self) -> Option<&mut $crate::cartridges::BankWindows> {
            Some(&mut self.banks)
        }
    };
}

#[cfg(any(feature = "board-256", feature = "board-436", feature = "board-163"))]
mod adpcm3bit;
#[cfg(feature = "board-530")]
mod ax5705;
#[cfg(feature = "board-small-boards")]
mod bandai74161;
mod bandai_fcg;
#[cfg(feature = "board-188")]
mod bandai_karaoke;
#[cfg(feature = "board-bbk")]
mod bbk171;
#[cfg(feature = "board-small-boards")]
mod bf9096;
#[cfg(feature = "board-468")]
mod blaze468;
#[cfg(feature = "board-111")]
mod cheapocabra;
#[cfg(feature = "board-chip-switch")]
mod chip_switch;
#[cfg(any(feature = "board-162", feature = "board-163"))]
mod chr_window;
#[cfg(feature = "board-266")]
mod city_fighter;
#[cfg(feature = "board-small-boards")]
mod cnrom_protect;
#[cfg(feature = "board-cony")]
mod cony;
#[cfg(feature = "board-342")]
mod cool_girl;
mod daou306;
#[cfg(feature = "board-decode-boards")]
mod decode_boards;
mod discrete;
#[cfg(feature = "board-284")]
mod drip;
#[cfg(feature = "board-eeprom")]
mod eeprom24c0x;
#[cfg(any(feature = "board-164", feature = "board-irq-p"))]
mod eeprom93c66;
#[cfg(feature = "board-323")]
mod farid_slrom;
#[cfg(any(
    feature = "board-405",
    feature = "board-169",
    feature = "board-518",
    feature = "board-bbk"
))]
pub(crate) mod fdc;
#[cfg(feature = "board-fds")]
pub mod fds;
#[cfg(feature = "board-fine-rom")]
mod fine_rom;
#[cfg(feature = "board-176")]
mod fk23c;
#[cfg(feature = "board-800")]
mod flame800;
mod fme7;
#[cfg(feature = "board-fns")]
pub(crate) mod fns_2me;
#[cfg(feature = "board-fns")]
pub mod fns_modem;
#[cfg(feature = "board-ffe")]
mod front_fareast;
#[cfg(feature = "board-246")]
mod g0151;
#[cfg(feature = "board-562")]
mod game_doctor;
#[cfg(feature = "board-huang1")]
mod huang1;
mod irem_h3001;
#[cfg(feature = "board-77")]
mod irem_lrog017;
#[cfg(feature = "board-small-boards")]
mod irem_tam_s1;
mod iremg101;
mod irq_boards;
#[cfg(feature = "board-irq-latch")]
mod irq_latch;
#[cfg(feature = "board-irq-p")]
mod irq_p;
#[cfg(feature = "board-small-boards")]
mod jaleco_jf11;
#[cfg(feature = "board-636")]
mod top_star;
#[cfg(feature = "board-jaleco-72-92-86")]
mod jaleco_jf13;
#[cfg(feature = "board-jaleco-72-92-86")]
mod jaleco_jf17;
mod jaleco_ss88006;
#[cfg(feature = "board-jv001")]
mod jv001;
#[cfg(feature = "board-jy-asic")]
mod jy_company;
#[cfg(feature = "board-303")]
mod kaiser7017;
#[cfg(feature = "board-latch-multi")]
mod latch_multi;
#[cfg(feature = "board-lpc10")]
mod lpc10;
#[cfg(feature = "board-218")]
mod magic_floor;
#[cfg(feature = "board-91")]
mod mapper091;
#[cfg(feature = "board-234")]
mod maxi15;
#[cfg(feature = "board-misc-n")]
mod misc_n;
mod mmc1;
#[cfg(feature = "board-mmc1-outer")]
mod mmc1_outer;
#[cfg(feature = "board-111")]
mod mmc1_parallel;
mod mmc2;
mod mmc3;
#[cfg(feature = "board-219-a9461")]
mod mmc3_a9461;
#[cfg(feature = "board-mmc3-chrram")]
mod mmc3_chrram;
#[cfg(feature = "board-mmc3-clones")]
mod mmc3_clones;
#[cfg(feature = "board-292")]
mod mmc3_dragonfighter;
#[cfg(feature = "board-208")]
mod mmc3_gouder208;
#[cfg(feature = "board-263")]
mod mmc3_kof97;
#[cfg(feature = "board-268")]
mod mmc3_outer;
#[cfg(feature = "board-mmc3-p")]
mod mmc3_p;
#[cfg(feature = "board-mmc3-scramble")]
mod mmc3_scramble;
#[cfg(feature = "board-262")]
mod mmc3_shero;
#[cfg(feature = "board-189")]
mod mmc3_txc189;
#[cfg(feature = "board-215")]
mod mmc3_unl8237;
mod mmc5;
#[cfg(feature = "board-594")]
mod msm6585;
mod multicart;
#[cfg(feature = "board-multi-p")]
mod multicart_p;
mod namco163;
#[cfg(feature = "board-namcot108")]
mod namcot108;
#[cfg(feature = "board-105")]
mod nes_event;
#[cfg(feature = "board-nina03")]
mod nina03;
#[cfg(feature = "board-515")]
mod noraebang;
mod nrom;
#[cfg(feature = "board-nrs-latch")]
mod nrs_latch;
#[cfg(feature = "board-nrs-mmc1")]
mod nrs_mmc1;
#[cfg(feature = "board-nrs-mmc3")]
mod nrs_mmc3;
#[cfg(feature = "board-nrs-simple")]
mod nrs_simple;
#[cfg(feature = "board-nrs-vrc24")]
mod nrs_vrc24;
#[cfg(feature = "board-96")]
mod oeka_kids;
#[cfg(any(feature = "board-256", feature = "board-436"))]
mod one_bus;
#[cfg(feature = "board-164")]
mod pec9588;
#[cfg(feature = "board-355")]
mod pic16c54;
#[cfg(feature = "board-168")]
mod racermate;
#[cfg(feature = "board-mxm")]
mod mxm;
#[cfg(feature = "board-mxm")]
mod mxm_audio;
#[cfg(feature = "board-mxm")]
mod mxm0;
#[cfg(feature = "board-mxm")]
mod mxm128;
#[cfg(feature = "board-682")]
mod rainbow;
#[cfg(feature = "board-682")]
mod rainbow_esp;
mod rambo1;
#[cfg(feature = "board-133")]
mod sachen_72008;
#[cfg(feature = "board-sachen8259")]
mod sachen_8259;
#[cfg(feature = "board-sachen-8reg")]
mod sachen_8reg;
#[cfg(any(
    feature = "board-29",
    feature = "board-38",
    feature = "board-107",
    feature = "board-143",
    feature = "board-144",
    feature = "board-145",
    feature = "board-149",
    feature = "board-190"
))]
mod single_latch;
#[cfg(feature = "board-small-boards")]
mod small_boards;
#[cfg(feature = "board-116")]
mod somari;
#[cfg(feature = "board-186")]
pub mod study_box;
#[cfg(feature = "board-518")]
mod subor518;
#[cfg(feature = "board-small-boards")]
mod sunsoft1;
#[cfg(feature = "board-small-boards")]
mod sunsoft2;
mod sunsoft3;
#[cfg(feature = "board-68")]
mod sunsoft4;
#[cfg(feature = "board-529")]
mod t230;
#[cfg(feature = "board-small-boards")]
mod taito_tc0190;
mod taito_tc0690;
#[cfg(feature = "board-taito-x1")]
mod taito_x1005;
#[cfg(feature = "board-taito-x1")]
mod taito_x1017;
#[cfg(feature = "board-bit79")]
pub mod bit79;
#[cfg(feature = "board-124")]
mod mega_type3;
#[cfg(feature = "board-drpcjr")]
pub mod drpcjr;
#[cfg(feature = "board-405")]
pub(crate) mod um6578;
#[cfg(feature = "board-405")]
pub(crate) mod um6578_ps2;
#[cfg(feature = "board-small-boards")]
mod vrc1;
mod vrc2_vrc4;
mod vrc3;
mod vrc6;
mod vrc7;
mod vrc_irq;
#[cfg(feature = "board-vrc-p")]
mod vrc_p;
#[cfg(feature = "board-vs-system")]
mod vs_system;
#[cfg(any(feature = "board-256", feature = "board-436"))]
mod vt369_gpio;
#[cfg(any(feature = "board-256", feature = "board-436"))]
mod vt369_sound;
#[cfg(any(feature = "board-256", feature = "board-436"))]
mod vt32_pcm;
#[cfg(feature = "board-252")]
mod waixing252;
#[cfg(feature = "board-253")]
mod waixing253;
#[cfg(feature = "board-178")]
mod waixing_fs305;
#[cfg(feature = "board-169")]
pub(crate) mod yuxing;

#[cfg(feature = "board-530")]
pub use ax5705::Ax5705;
#[cfg(feature = "board-small-boards")]
pub use bandai74161::Bandai74161;
pub use bandai_fcg::BandaiFcg;
#[cfg(feature = "board-188")]
pub use bandai_karaoke::BandaiKaraoke;
#[cfg(feature = "board-small-boards")]
pub use bf9096::Bf9096;
#[cfg(feature = "board-468")]
pub use blaze468::Blaze468;
#[cfg(feature = "board-111")]
pub use cheapocabra::Cheapocabra;
#[cfg(feature = "board-chip-switch")]
pub use chip_switch::{ChipSwitch, ChipSwitchKind};
#[cfg(any(feature = "board-162", feature = "board-163"))]
pub use chr_window::{ChrWindowBoard, ChrWindowKind};
#[cfg(feature = "board-266")]
pub use city_fighter::CityFighter;
#[cfg(feature = "board-small-boards")]
pub use cnrom_protect::CnRomProtect;
#[cfg(feature = "board-cony")]
pub use cony::Cony;
pub use daou306::Daou306;
#[cfg(feature = "board-decode-boards")]
pub use decode_boards::DecodeBoard;
pub use discrete::{
    AxRom, CnRom, Codemasters, ColorDreams, CpRom, GxRom, Mapper078, UnRom512, UxRom,
};
#[cfg(feature = "board-284")]
pub use drip::Drip;
#[cfg(feature = "board-eeprom")]
pub use eeprom24c0x::{Eeprom24C0X, EepromKind, EepromPort};
#[cfg(any(feature = "board-164", feature = "board-irq-p"))]
pub use eeprom93c66::Eeprom93C66;
#[cfg(feature = "board-323")]
pub use farid_slrom::FaridSlrom;
#[cfg(any(
    feature = "board-405",
    feature = "board-169",
    feature = "board-518",
    feature = "board-bbk"
))]
pub use fdc::{Fdc, FloppyDisk};
#[cfg(feature = "board-fine-rom")]
pub use fine_rom::{FineRom, FineRomKind};
#[cfg(feature = "board-176")]
pub use fk23c::Fk23c;
pub use fme7::Fme7;
#[cfg(feature = "board-fns")]
pub use fns_2me::Fns2me;
#[cfg(feature = "board-fns")]
pub use fns_modem::{FnsModem, LineEvent, LineRequest};
#[cfg(feature = "board-ffe")]
pub use front_fareast::FrontFareast;
#[cfg(feature = "board-246")]
pub use g0151::G0151;
#[cfg(feature = "board-huang1")]
pub use huang1::Huang1;
pub use irem_h3001::IremH3001;
#[cfg(feature = "board-77")]
pub use irem_lrog017::IremLrog017;
#[cfg(feature = "board-small-boards")]
pub use irem_tam_s1::IremTamS1;
pub use iremg101::IremG101;
pub use irq_boards::IrqBoard;
#[cfg(feature = "board-irq-latch")]
pub use irq_latch::{IrqLatch, IrqLatchKind};
#[cfg(feature = "board-irq-p")]
pub use irq_p::{IrqP, IrqPKind};
#[cfg(feature = "board-small-boards")]
pub use jaleco_jf11::JalecoJf11;
#[cfg(feature = "board-636")]
pub use top_star::TopStar;
#[cfg(feature = "board-jaleco-72-92-86")]
pub use jaleco_jf13::JalecoJf13;
#[cfg(feature = "board-jaleco-72-92-86")]
pub use jaleco_jf17::JalecoJf17;
pub use jaleco_ss88006::JalecoSs88006;
#[cfg(feature = "board-jv001")]
pub use jv001::Jv001;
#[cfg(feature = "board-jy-asic")]
pub use jy_company::JyCompany;
#[cfg(feature = "board-303")]
pub use kaiser7017::Kaiser7017;
#[cfg(feature = "board-latch-multi")]
pub use latch_multi::{LatchKind, LatchMulti};
#[cfg(feature = "board-218")]
pub use magic_floor::MagicFloor;
#[cfg(feature = "board-91")]
pub use mapper091::Mapper091;
#[cfg(feature = "board-234")]
pub use maxi15::Maxi15;
#[cfg(feature = "board-misc-n")]
pub use misc_n::{MiscKind, MiscN};
pub use mmc1::Mmc1;
#[cfg(feature = "board-mmc1-outer")]
pub use mmc1_outer::{Mmc1Outer, Mmc1OuterKind};
#[cfg(feature = "board-111")]
pub use mmc1_parallel::Mmc1Parallel;
pub use mmc2::Mmc2;
#[cfg(feature = "board-191")]
pub use mmc3::Mmc3ChrRam191;
#[cfg(feature = "board-mmc3-multicart")]
pub use mmc3::Mmc3Multicart;
#[cfg(feature = "board-119")]
pub use mmc3::Tqrom;
pub use mmc3::{McAcc, Mmc3};
#[cfg(feature = "board-mmc3-chrram")]
pub use mmc3::{Mmc3ChrRam, Mmc3ChrRam192, Mmc3ChrRam194, Mmc3ChrRam74, WaixingFs303};
#[cfg(feature = "board-219-a9461")]
pub use mmc3_a9461::Mmc3A9461;
#[cfg(feature = "board-mmc3-chrram")]
pub use mmc3_chrram::Mmc3ChrRamBoard;
#[cfg(feature = "board-mmc3-clones")]
pub use mmc3_clones::{Mmc3Clone, Mmc3CloneKind};
#[cfg(feature = "board-292")]
pub use mmc3_dragonfighter::Mmc3Dragonfighter;
#[cfg(feature = "board-208")]
pub use mmc3_gouder208::Mmc3Gouder208;
#[cfg(feature = "board-263")]
pub use mmc3_kof97::Mmc3Kof97;
#[cfg(feature = "board-268")]
pub use mmc3_outer::Mmc3Outer;
#[cfg(feature = "board-mmc3-p")]
pub use mmc3_p::{Mmc3P, Mmc3PKind};
#[cfg(feature = "board-mmc3-scramble")]
pub use mmc3_scramble::Mmc3Scramble;
#[cfg(feature = "board-262")]
pub use mmc3_shero::Mmc3Shero;
#[cfg(feature = "board-189")]
pub use mmc3_txc189::Mmc3Txc189;
#[cfg(feature = "board-215")]
pub use mmc3_unl8237::Mmc3Unl8237;
pub use mmc5::Mmc5;
#[cfg(feature = "board-mmc5-exattr-split")]
pub use mmc5::Mmc5Ext;
pub use multicart::{
    Action52, Action53, Caltron6In1, JalecoJ87, Mapper015, Mapper034, Multicart225,
};
#[cfg(feature = "board-multi-p")]
pub use multicart_p::{MultiP, MultiPKind};
pub use namco163::{Namco163, NamcoVariant};
#[cfg(feature = "board-namcot108")]
pub use namcot108::Namcot108;
#[cfg(feature = "board-105")]
pub use nes_event::NesEvent;
#[cfg(feature = "board-nina03")]
pub use nina03::Nina03;
#[cfg(feature = "board-515")]
pub use noraebang::Noraebang;
pub use nrom::Nrom;
#[cfg(feature = "board-nrs-latch")]
pub use nrs_latch::NrsLatch;
#[cfg(feature = "board-nrs-mmc1")]
pub use nrs_mmc1::NrsMmc1;
#[cfg(feature = "board-nrs-mmc3")]
pub use nrs_mmc3::NrsMmc3;
#[cfg(feature = "board-nrs-simple")]
pub use nrs_simple::NrsSimple;
#[cfg(feature = "board-nrs-vrc24")]
pub use nrs_vrc24::NrsVrc24;
#[cfg(feature = "board-96")]
pub use oeka_kids::OekaKids;
#[cfg(feature = "board-164")]
pub use pec9588::Pec9588;
#[cfg(feature = "board-168")]
pub use racermate::Racermate;
#[cfg(feature = "board-mxm")]
pub use mxm::Mxm;
#[cfg(feature = "board-mxm")]
pub use mxm0::Mxm0;
#[cfg(feature = "board-mxm")]
pub use mxm128::Mxm128;
#[cfg(feature = "board-682")]
pub use rainbow::Rainbow;
#[cfg(feature = "board-158")]
pub use rambo1::Tengen800037;
pub use rambo1::{Rambo1, Rambo1Board};
#[cfg(feature = "board-133")]
pub use sachen_72008::Sachen72008;
#[cfg(feature = "board-sachen8259")]
pub use sachen_8259::Sachen8259;
#[cfg(feature = "board-sachen-8reg")]
pub use sachen_8reg::Sachen8Reg;
#[cfg(any(
    feature = "board-29",
    feature = "board-38",
    feature = "board-107",
    feature = "board-143",
    feature = "board-144",
    feature = "board-145",
    feature = "board-149",
    feature = "board-190"
))]
pub use single_latch::{LatchBoard, SingleLatch};
#[cfg(feature = "board-small-boards")]
pub use small_boards::SmallBoard;
#[cfg(feature = "board-116")]
pub use somari::Somari;
#[cfg(feature = "board-small-boards")]
pub use sunsoft1::Sunsoft1;
#[cfg(feature = "board-small-boards")]
pub use sunsoft2::Sunsoft2;
pub use sunsoft3::Sunsoft3;
#[cfg(feature = "board-68")]
pub use sunsoft4::Sunsoft4;
#[cfg(feature = "board-529")]
pub use t230::T230;
#[cfg(feature = "board-small-boards")]
pub use taito_tc0190::TaitoTc0190;
pub use taito_tc0690::TaitoTc0690;
#[cfg(feature = "board-taito-x1")]
pub use taito_x1005::TaitoX1005;
#[cfg(feature = "board-taito-x1")]
pub use taito_x1017::TaitoX1017;
#[cfg(feature = "board-bit79")]
pub use bit79::Bit79;
#[cfg(feature = "board-124")]
pub use mega_type3::MegaType3;
#[cfg(feature = "board-drpcjr")]
pub use drpcjr::DrPcJr;
#[cfg(feature = "board-405")]
pub use um6578::Um6578;
#[cfg(feature = "board-405")]
pub use um6578_ps2::Um6578Ps2;
#[cfg(feature = "board-small-boards")]
pub use vrc1::Vrc1;
pub use vrc2_vrc4::Vrc2Vrc4;
pub use vrc3::Vrc3;
pub use vrc6::Vrc6;
pub use vrc7::Vrc7;
#[cfg(feature = "board-vrc-p")]
pub use vrc_p::{VrcP, VrcPKind};
#[cfg(feature = "board-vs-system")]
pub use vs_system::VsBoard;
#[cfg(feature = "board-252")]
pub use waixing252::Waixing252;
#[cfg(feature = "board-253")]
pub use waixing253::Waixing253;
#[cfg(feature = "board-178")]
pub use waixing_fs305::WaixingFs305;
#[cfg(feature = "board-169")]
pub use yuxing::Yuxing;

use super::{BankWindows, CartridgeMemory, ChrFetch, ChrView};
use crate::state::{InvalidState, StateReader, StateWriter};

/// What [`Mapper::cpu_read_windows`] settles for the CPU read path, cached on
/// [`Cartridge`](crate::cartridges::Cartridge) after every CPU write to the cartridge.
///
/// One struct from one dispatch, which is the point: lot MF-CART step 4 measured the three
/// questions asked separately at `mm2/core` +0.005 %.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CpuReadWindows {
    /// [`Mapper::rom_windows`]: where each 8 KiB window of $8000-$FFFF starts in PRG-ROM, or
    /// [`NO_ROM_WINDOW`].
    pub rom: [usize; 4],
    /// The byte offset in PRG-RAM of $6000 ([`Mapper::prg_ram_window`]'s base).
    pub prg_ram_base: usize,
    /// The length that offset wraps at, and **zero when a CPU read of $6000-$7FFF is not RAM**
    /// — the board has it disabled ([`Mapper::prg_ram_enabled`]), or the cartridge carries none.
    /// The enable is folded in here so that the read is one test; see
    /// `Cartridge::default_cpu_read`.
    pub prg_ram_wrap: usize,
}

/// The behaviour a board adds to the shared cartridge state (REQ-CORE-100). Every method has
/// the default of a board that does nothing special; banked boards expose their
/// [`BankWindows`] through [`Mapper::banks`] and get PRG and CHR access for free.
pub trait Mapper {
    /// iNES mapper number.
    fn mapper_number(&self) -> i32;

    /// The bank windows of a banked board.
    fn banks(&self) -> Option<&BankWindows> {
        None
    }

    /// The bank windows of a banked board, mutably.
    fn banks_mut(&mut self) -> Option<&mut BankWindows> {
        None
    }

    /// Appends the registers of the board, beyond its bank windows, to `writer`
    /// (REQ-CORE-090).
    fn save_registers(&self, _writer: &mut StateWriter) {}

    /// Restores the registers written by [`Mapper::save_registers`] (REQ-CORE-091).
    ///
    /// # Errors
    /// [`InvalidState`] when the block is truncated or holds an impossible value.
    fn load_registers(&mut self, _reader: &mut StateReader) -> Result<(), InvalidState> {
        Ok(())
    }

    /// Appends the bank windows and the registers of the board to `writer`
    /// (REQ-CORE-090).
    fn save_state(&self, writer: &mut StateWriter) {
        if let Some(banks) = self.banks() {
            banks.save_state(writer);
        }

        self.save_registers(writer);
    }

    /// Restores what [`Mapper::save_state`] wrote (REQ-CORE-091).
    ///
    /// # Errors
    /// [`InvalidState`] when the block is truncated or holds an impossible value.
    fn load_state(&mut self, reader: &mut StateReader) -> Result<(), InvalidState> {
        if let Some(banks) = self.banks_mut() {
            banks.load_state(reader)?;
        }

        self.load_registers(reader)
    }

    /// Called once the whole state is back, PPU included, with the nametable address of the
    /// PPU's last background fetch before the state was written (`None` when the rendering was
    /// off). A board deriving state from the PPU's reads, rather than storing it, takes back
    /// here what the reads before the boundary left it: the MMC5's repeat of line 239's two
    /// dummy fetches, which the pre-render line's first read may continue.
    fn after_state_load(&mut self, _last_nametable_read: Option<u16>) {}

    /// Puts the registers back to their power-on values and recomputes the windows.
    ///
    /// This is the **power-on** path (REQ-CORE-004): `NesCore::reset` is a power cycle
    /// (DEC-02-Q3), and [`Mapper::soft_reset`] is what a press on RESET does.
    fn reset(&mut self, _memory: &mut CartridgeMemory) {}

    /// What a press on the console's **RESET** button does to the board.
    ///
    /// **Nothing**, and that is the hardware's answer rather than a simplification. nesdev's
    /// "Cartridge connector" lists every pin of both the 60-pin Famicom and the 72-pin NES edge
    /// — power, the CPU address, data and control lines, the PPU lines, CIRAM, audio, `/IRQ`,
    /// `M2`, `/ROMSEL`, `SYSTEM CLK`, the expansion pins and the CIC's two — and there is **no
    /// `/RESET` among them**. A mapper cannot see the reset button, so its registers, its IRQ
    /// unit and its A12 watcher hold whatever the game last put there, across as many resets as
    /// the player presses. nesdev, "CPU power up state", *after reset*: the internal RAM is
    /// "unchanged", and the cartridge is not mentioned at all.
    ///
    /// A board **may** still react, and two or three do: the *reset-detecting multicarts* notice
    /// the **absence of M2** rather than a reset line. nesdev, "NES 2.0 Mapper 313" (reset-based
    /// multicarts around the MMC3 ASIC): *"When an interruption of the M2 signal is detected, the
    /// higher address lines are automatically incremented."* Of the boards this build has, one is
    /// of that family — see `Mmc3Unl8237::soft_reset`, whose page states the behaviour in so many
    /// words — and it is the only one that overrides this.
    ///
    /// Overriding it is therefore a claim about a **documented** reset reaction of a particular
    /// board, and the default is what every ordinary cartridge does. (AMD proposed for
    /// REQ-CORE-122: `docs/review/AMD-REQ-CORE-122-mapper-reset.md`.)
    fn soft_reset(&mut self, _memory: &mut CartridgeMemory) {}

    /// Whether the board asserts the CPU IRQ line.
    fn irq_asserted(&self) -> bool {
        false
    }

    /// PPU dots during which the IRQ line cannot change through what the PPU does (address
    /// bus, scanline signals), so that the PPU may run behind the CPU for that long:
    /// `Some(i64::MAX)` for a board that does not follow the PPU, `None` when no bound is
    /// known (the PPU then runs in step with the CPU). A board that overrides
    /// [`Mapper::on_ppu_address_bus`] or [`Mapper::on_ppu_scanline`] overrides this too.
    fn ppu_irq_horizon(&self) -> Option<i64> {
        Some(i64::MAX)
    }

    /// True when $6000-$7FFF is readable and writable.
    fn prg_ram_enabled(&self) -> bool {
        true
    }

    /// True when $6000-$7FFF accepts writes.
    fn prg_ram_writable(&self) -> bool {
        self.prg_ram_enabled()
    }

    /// Where $6000-$7FFF lands in PRG-RAM: the byte offset of $6000, and the length the offset
    /// wraps at — the chip, or the part of it the window reaches. The index of `address` is
    /// `(base + (address - 0x6000)) % wrap`, which is what every board that banks its PRG-RAM
    /// computes and the only shape any of the four overrides needs.
    ///
    /// **Asked once per CPU write and not once per CPU read**, which is the whole reason it is a
    /// window and not an offset: [`Cartridge`](crate::cartridges::Cartridge) caches the answer
    /// beside `rom_windows`, so `Cartridge::default_cpu_read` — on the MMC5's every CPU read —
    /// holds no `Board` dispatch for $6000-$7FFF at all. Lot MF-CART is why; its step 1 priced
    /// the dispatch this replaces at one hoisted `leaq` per read.
    ///
    /// A board whose window moves at some other time than a CPU write, a reset or a loaded state
    /// has nowhere to say so, exactly as [`Mapper::rom_windows`] already requires; none does.
    fn prg_ram_window(&self, memory: &CartridgeMemory) -> (usize, usize) {
        (0, memory.prg_ram().len())
    }

    /// Where each 8 KiB window of $8000-$FFFF starts in PRG-ROM when a CPU read of it is a plain
    /// ROM read, with no side effect and no wrap inside the window; [`NO_ROM_WINDOW`] for the
    /// others. Asked again after every CPU write to the cartridge, a reset and a loaded state:
    /// a board whose windows move at another time, or whose reads of $8000-$FFFF go through
    /// [`Mapper::cpu_read_override`], must return `NO_ROM_WINDOW` for them.
    fn rom_windows(&self, memory: &CartridgeMemory) -> [usize; 4] {
        let rom = memory.rom().prg_rom().len();
        self.banks()
            .map_or([NO_ROM_WINDOW; 4], |banks| banks.rom_windows(rom))
    }

    /// Everything the CPU **read** path needs settled, in **one** call: the four windows of
    /// [`Mapper::rom_windows`], and [`Mapper::prg_ram_window`] with
    /// [`Mapper::prg_ram_enabled`] folded into its wrap (see [`CpuReadWindows`]).
    ///
    /// **It exists to be one `Board` dispatch and not three** (lot MF-CART step 4). This runs
    /// after every CPU write to the cartridge, and the three questions it answers used to be
    /// three dispatches on that path — the shape MF-CART step 3 measured at `mm2/core`
    /// **+0.005 %**, Mega Man 2 being an MMC1 that writes its registers often. **No board
    /// overrides this method**: the default body calls the three on `Self`, which is
    /// monomorphised per board, so inside one arm there is no dispatch left to pay.
    fn cpu_read_windows(&self, memory: &CartridgeMemory) -> CpuReadWindows {
        let (prg_ram_base, wrap) = self.prg_ram_window(memory);
        CpuReadWindows {
            rom: self.rom_windows(memory),
            prg_ram_base,
            prg_ram_wrap: if self.prg_ram_enabled() && !memory.prg_ram().is_empty() {
                debug_assert!(wrap != 0, "a readable PRG-RAM window of length zero");
                wrap
            } else {
                0
            },
        }
    }

    /// Reads PRG-ROM, or a readable register, at `address`.
    fn try_read_prg(&self, memory: &CartridgeMemory, address: u16) -> Option<u8> {
        self.banks()
            .and_then(|banks| banks.read_prg(address, memory.rom().prg_rom(), memory.prg_ram()))
    }

    /// Lets a board answer a CPU read of $4020-$FFFF before the default decode (MMC5
    /// registers, MMC6 RAM halves). `Some(value)` means the board handled it, `value` being
    /// what it drives. Boards with read side effects override this and
    /// [`Mapper::cpu_peek_override`] separately.
    fn cpu_read_override(&mut self, memory: &CartridgeMemory, address: u16) -> Option<Option<u8>> {
        self.cpu_peek_override(memory, address)
    }

    /// Side-effect-free counterpart of [`Mapper::cpu_read_override`].
    fn cpu_peek_override(&self, _memory: &CartridgeMemory, _address: u16) -> Option<Option<u8>> {
        None
    }

    /// Lets a board take a CPU write before the PRG-RAM and the register decode see it
    /// (boards whose registers sit below $8000). Returns true when the write is consumed.
    fn intercept_cpu_write(
        &mut self,
        _memory: &mut CartridgeMemory,
        _address: u16,
        _value: u8,
    ) -> bool {
        false
    }

    /// Handles a write that is not PRG-RAM.
    fn write_register(&mut self, _memory: &mut CartridgeMemory, _address: u16, _value: u8) {}

    /// Reads CHR as the PPU would, side effects included.
    fn ppu_read(&mut self, memory: &mut CartridgeMemory, address: u16, fetch: ChrFetch) -> u8 {
        self.ppu_peek(memory, address, fetch)
    }

    /// The CHR the rendering fetches read, for the PPU's fast path: `None` when a fetch has
    /// a side effect or another source (a board that overrides [`Mapper::ppu_read`],
    /// [`Mapper::ppu_peek`] or [`Mapper::on_ppu_address_bus`] must override this one too).
    /// The default matches the default [`Mapper::ppu_peek`].
    fn chr_view<'m>(&self, memory: &'m CartridgeMemory) -> Option<ChrView<'m>> {
        let chr_rom = memory.rom().chr_rom();
        let chr = if chr_rom.is_empty() {
            memory.chr_ram()
        } else {
            chr_rom
        };
        Some(
            self.banks()
                .map_or(ChrView::linear(&[]), |banks| ChrView::new(chr, banks)),
        )
    }

    /// The CHR [`Mapper::ppu_peek`] reads, as a view: what the patterns look like with the
    /// banks in place now, whether or not the rendering fetches have side effects (a board
    /// whose fetches only clock an IRQ counter, MMC3, has one even though [`Mapper::chr_view`]
    /// gives none). `None` when the peek reads another source. Defaults to
    /// [`Mapper::chr_view`].
    fn chr_peek_view<'m>(&self, memory: &'m CartridgeMemory) -> Option<ChrView<'m>> {
        self.chr_view(memory)
    }

    /// Reads CHR without any side effect.
    fn ppu_peek(&self, memory: &CartridgeMemory, address: u16, _fetch: ChrFetch) -> u8 {
        self.banks().map_or(0, |banks| {
            let chr_rom = memory.rom().chr_rom();
            banks.read_chr(
                address,
                if chr_rom.is_empty() {
                    memory.chr_ram()
                } else {
                    chr_rom
                },
            )
        })
    }

    /// Writes CHR-RAM; ignored on a CHR-ROM board.
    fn ppu_write(&mut self, memory: &mut CartridgeMemory, address: u16, value: u8) {
        if memory.rom().chr_rom().is_empty() {
            if let Some(banks) = self.banks() {
                banks.write_chr(address, value, memory.chr_ram_mut());
            }
        }
    }

    /// Opaque CHR latch state (MMC2/MMC4).
    fn chr_latch_state(&self) -> i32 {
        0
    }

    /// Restores the CHR latch state.
    fn set_chr_latch_state(&mut self, _state: i32) {}

    /// Moves the CHR latches on as the fetch of `tile` from `pattern_table` would.
    fn advance_chr_latch(&mut self, _pattern_table: i32, _tile: i32) {}

    /// The PPU put `address` on its bus (A12 counters).
    fn on_ppu_address_bus(&mut self, _memory: &mut CartridgeMemory, _address: u16, _clock: i64) {}

    /// A write to PPUCTRL.
    fn on_ppu_control(&mut self, _control: u8) {}

    /// A CPU write of `$2000-$3FFF` (mirrors folded to `$2000-$2007`) that the board snoops, for
    /// mapper 682 alone: the bus asks only when [`Cartridge::snoops_cpu_bus`] said so at attach.
    ///
    /// [`Cartridge::snoops_cpu_bus`]: crate::cartridges::Cartridge::snoops_cpu_bus
    #[cfg(any(feature = "board-682", feature = "board-mxm"))]
    fn snoop_cpu_bus_write(&mut self, _address: u16, _value: u8) {}

    /// A CPU read of the 2A03's `$4011` the board answers, `None` for the open bus (mapper 682).
    #[cfg(feature = "board-682")]
    fn snoop_cpu_bus_read(&mut self, _address: u16) -> Option<u8> {
        None
    }

    /// The emulation option `emu.rainbow_network` (mapper 682's ESP), off by default.
    #[cfg(feature = "board-682")]
    fn set_network_enabled(&mut self, _enabled: bool) {}

    /// A CPU write of `$2000-$3FFF` as the CPU drove it (the BBK computers copy three PPU
    /// registers into their RAM, NES20DB step 8); the bus asks only when
    /// `Cartridge::sees_ppu_register_writes` said so at attach.
    #[cfg(feature = "board-bbk")]
    fn see_ppu_register_write(&mut self, _memory: &mut CartridgeMemory, _address: u16, _value: u8) {
    }

    /// A CPU write of `$2007` with the PPU's VRAM address `v` at that moment (the Doctor PC
    /// Jr. keeps a byte per nametable cell, NES20DB lot 10c); the bus asks only when
    /// `Cartridge::sees_ppu_data_writes` said so at attach.
    #[cfg(feature = "board-drpcjr")]
    fn see_ppu_data_write(&mut self, _v: u16, _value: u8) {}

    /// The PPU's line (-1 the pre-render one) and dot at the end of a frame, the lines a frame
    /// has and whether the PPU runs at PAL's 3.2 dots a CPU cycle, for the BBK computers alone
    /// (NES20DB step 8), which count them from the CPU's cycles in between.
    #[cfg(feature = "board-bbk")]
    fn sync_ppu_position(&mut self, _line: i32, _dot: i32, _lines: i32, _pal: bool) {}

    /// The start of a scanline.
    fn on_ppu_scanline(&mut self, _memory: &mut CartridgeMemory, _scanline: i32, _rendering: bool) {
    }

    /// Physical nametable page of logical table `table`, or a negative `FOLLOW_MIRRORING` /
    /// `SERVED_BY_CARTRIDGE`.
    fn nametable_page(&self, _table: i32) -> i32 {
        -1
    }

    /// Reads a nametable byte the board serves itself.
    ///
    /// `memory` is passed because a board may serve its nametables out of the memories the
    /// cartridge owns rather than out of its own registers: the UNROM 512's four-screen mode
    /// takes them from the last 8 KiB of CHR-RAM (MR-30-6), where the MMC5's come from its
    /// `ExRAM` and its fill registers. Only a board whose [`Mapper::nametable_page`] answers
    /// `SERVED_BY_CARTRIDGE` is ever asked, so this is not on any other game's fetch path.
    fn read_nametable(&self, _memory: &CartridgeMemory, _address: u16) -> u8 {
        0
    }

    /// [`Mapper::read_nametable`] with the console's VRAM, for the one board that answers every
    /// nametable fetch while some of the four tables are still CIRAM's: the MMC5 in extended
    /// attribute mode or with the vertical split on (lot MF-LEG-2).
    ///
    /// It exists so that the two features cost **no other board anything**, feature on or off.
    /// `Ppu2C02::read_nametable_as` already branches on `page == SERVED_BY_CARTRIDGE`, so a
    /// board that answers it is asked for the byte and the rest of the PPU's path is untouched;
    /// the only thing the MMC5 lacked there was a way to read the CIRAM page `$5105` names, and
    /// that is `vram`. The default body forwards, so no board but the MMC5 overrides it, and
    /// **the `read_nametable` dispatch keeps its two arms** — the bitset `Board`'s own doc
    /// comment says a third body turns into a jump table.
    #[cfg(feature = "board-mmc5-exattr-split")]
    fn read_nametable_from_vram(&self, memory: &CartridgeMemory, address: u16, _vram: &[u8]) -> u8 {
        self.read_nametable(memory, address)
    }

    /// Where a **write** to nametable-space `address` lands in console VRAM on a board that
    /// answers `SERVED_BY_CARTRIDGE` for a table CIRAM still backs, or `None` when the board
    /// keeps or drops the byte itself — which is every board but the MMC5 with
    /// `board-mmc5-exattr-split` on, and the MMC5 itself whenever `$5105` picks `ExRAM` or
    /// fill mode. See [`Mapper::read_nametable_from_vram`].
    #[cfg(feature = "board-mmc5-exattr-split")]
    fn nametable_write_offset(&self, _address: u16) -> Option<usize> {
        None
    }

    /// Whether the board substitutes a background tile's nametable byte, its attribute or its
    /// pattern bank — the MMC5 with `board-mmc5-exattr-split` and either mode armed, and no
    /// other board ever.
    ///
    /// The tile capture asks **once per row**, before its column loop, so that the loop of every
    /// other board holds no `&mut Cartridge` reborrow at all: carrying one cost `Ppu2C02::run_dots`
    /// up to **+9.5 M instructions over 300 frames (+0.128 % on `duelito`)**, measured, and
    /// `docs/progress/MF-LEG-2.md` step 4 has the attribution.
    #[cfg(feature = "board-mmc5-exattr-split")]
    fn substitutes_background_tiles(&self) -> bool {
        false
    }

    /// Opaque per-tile state of the two MMC5 substituting modes, for the tile capture to hold
    /// while it walks a row out of display order and put back afterwards — the same
    /// save/walk/restore REQ-CORE-033 and REQ-CORE-039 already make the capture do for the
    /// MMC2 and MMC4 latches. Always 0 on every other board.
    #[cfg(feature = "board-mmc5-exattr-split")]
    fn background_capture_state(&self) -> u64 {
        0
    }

    /// Restores what [`Mapper::background_capture_state`] took.
    #[cfg(feature = "board-mmc5-exattr-split")]
    fn set_background_capture_state(&mut self, _state: u64) {}

    /// Positions that per-tile state on the tile the capture is about to read: its nametable
    /// `address`, its screen tile `column` (which may be negative or above 31 under the
    /// widescreen extension) and the screen `line` its top row is drawn on.
    #[cfg(feature = "board-mmc5-exattr-split")]
    fn position_captured_background_tile(&mut self, _address: u16, _column: i32, _line: i32) {}

    /// The eight pixel rows of the background tile whose nametable byte is at `address` (its
    /// byte `tile`, the background's pattern table `pattern_table`), as the board's own
    /// substitution draws them, for a board whose fetches change per pixel row (the MXM-1's
    /// metatiles and descriptors): each row's low plane, high plane and palette (`$FF`: the
    /// tile's attribute). `None`: the capture reads the tile the usual way. Lot WAG-FORMERDAWN:
    /// the widescreen margins of Former Dawn.
    /// Whether [`Mapper::captured_background_rows`] answers for this frame's rows: asked once
    /// per row before the column loop, so that the boards that do not give rows (the MMC5, 284,
    /// 682) pay nothing per tile.
    #[cfg(feature = "board-mmc5-exattr-split")]
    fn gives_background_rows(&self) -> bool {
        false
    }

    #[cfg(feature = "board-mmc5-exattr-split")]
    fn captured_background_rows(
        &self,
        _memory: &CartridgeMemory,
        _address: u16,
        _tile: u8,
        _lap: i32,
        _pattern_table: u16,
    ) -> Option<[[u8; 3]; 8]> {
        None
    }

    /// Writes a nametable byte the board serves itself.
    fn write_nametable(&mut self, _memory: &mut CartridgeMemory, _address: u16, _value: u8) {}

    /// One CPU cycle elapsed (`memory.cpu_cycle()` already incremented).
    fn on_cpu_cycle(&mut self, _memory: &mut CartridgeMemory) {}

    /// Whether the board takes the EverDrive N8 Pro's next file read itself (lot MXM).
    fn takes_file_stream(&self) -> bool {
        false
    }

    /// The bytes of that read (lot MXM).
    fn file_stream(&mut self, _memory: &mut CartridgeMemory, _position: u64, _data: &[u8]) {}

    /// The frame's input word (`NesCore::run_frame`), once at the start of each frame, for a
    /// board with an input device of its own: mapper 188's microphone buttons (lot MAPPERS-N).
    fn set_input_word(&mut self, _word: u16) {}

    /// Mapper 365's keyboard row (`$4904`), the number of rows a `$4906` read clocks the Family
    /// BASIC keyboard past; `None` on every other board (NES20DB lot 8).
    #[cfg(feature = "board-365")]
    fn keyboard_row(&self) -> Option<u8> {
        None
    }

    /// Whether the player's microphone hears something this frame (the Famicom's, given by the
    /// host), once at the start of each frame, for a board with a microphone of its own:
    /// mapper 188's.
    fn set_microphone(&mut self, _heard: bool) {}

    /// `M` of REQ-CORE-073: the board's expansion audio in the mixer's integer units
    /// (REQ-CORE-075, AMD-054), or `None` for a board without any — which is every board but
    /// the MMC5, so the bus never looks at the expansion audio for them.
    ///
    /// Only the Famicom's cartridge connector carries an audio input pin, so no NES cartridge
    /// can make such a channel sound. REQ-CORE-075 as amended requires the MMC5's own sound
    /// and leaves the others (VRC6, VRC7, Namco 163, Sunsoft 5B, FDS) optional.
    fn expansion_audio_output(&self) -> Option<i32> {
        None
    }

    /// Lot FRAME-BLEND: which of the two halves of its picture the game drew this frame, for a
    /// board whose games alternate two pictures (Something Nerdy's MXM-1 flips `$5081` every
    /// frame); `None` for every other board. Asked once a frame, and only while a front end
    /// mixes the halves.
    fn display_phase(&self) -> Option<bool> {
        None
    }

    /// The program a copier's BIOS would have loaded before the game starts, run at power-on
    /// only (lot MAPPERS-P, puNES `EXTCL_CPU_INIT_PC`); `None` for every board but the copier
    /// loaders, so a power-on asks once and does nothing more.
    fn boot_program(&self, _memory: &CartridgeMemory) -> Option<BootProgram> {
        None
    }

    /// Lot FDS: the disk sides of a disk drive, 0 for every board without one.
    fn disk_sides(&self) -> usize {
        0
    }

    /// The side in the drive, `None` when it is empty or there is no drive.
    fn disk_side(&self) -> Option<usize> {
        None
    }

    /// Puts `side` in the drive (a disk in it comes out first, the new one a moment later).
    fn insert_disk(&mut self, _side: usize) {}

    /// Takes the disk out.
    fn eject_disk(&mut self) {}

    /// Lot BARCODE: whether the board has a barcode reader (the Datach's).
    fn reads_barcodes(&self) -> bool {
        false
    }

    /// Swipes the card of `digits` (as [`crate::barcode::parse`] gives them) through the board's
    /// barcode reader on CPU cycle `cycle`; `false` without one.
    fn swipe_barcode(&mut self, _digits: &[u8], _cycle: i64) -> bool {
        false
    }

    /// Turns the drive's automatic disk changes on or off.
    fn set_disk_auto_insert(&mut self, _enabled: bool) {}

    /// Whether the BIOS looked for a disk this frame, so that the core reads what it looks for.
    fn disk_wanted(&self) -> bool {
        false
    }

    /// Lot FNS-MODEM: the Famicom Network System's communication controller, for the host to
    /// connect its line; `None` on any other board.
    #[cfg(feature = "board-fns")]
    fn fns_modem(&mut self) -> Option<&mut FnsModem> {
        None
    }

    /// Once per frame: the drive's delayed and automatic disk changes, `header` what the BIOS
    /// looks for when [`Mapper::disk_wanted`].
    fn disk_end_frame(&mut self, _header: Option<[u8; 10]>) {}

    /// A save medium the board keeps itself, outside [`CartridgeMemory`]'s PRG-RAM and flash
    /// (lot MAPPERS-P: the COOLGIRL's save area), as the file a host keeps; `None` for every
    /// other board.
    fn export_save_area(&self) -> Option<Vec<u8>> {
        None
    }

    /// Applies a file written by [`Mapper::export_save_area`]; `false` when the board has no such
    /// medium or the file is not one it reads, the medium then left as it was.
    fn import_save_area(&mut self, _data: &[u8]) -> bool {
        false
    }

    /// A CPU write to an APU register (`$4000-$4013`, `$4015`, `$4017`) seen by a board whose
    /// chip shares the APU's address space, and the value the APU then gets (lot MAPPERS-P,
    /// the `OneBus` PCM channel of 256 and 436, puNES `extcl_wr_apu_OneBus`).
    #[cfg(any(feature = "board-256", feature = "board-436"))]
    fn snoop_apu_write(&mut self, _address: u16, value: u8) -> u8 {
        value
    }

    /// The `$4015` status as such a board alters it (puNES `extcl_rd_apu_OneBus`).
    #[cfg(any(feature = "board-256", feature = "board-436"))]
    fn apu_status(&self, status: u8) -> u8 {
        status
    }

    /// NES20DB step 7b: a byte of a VT famiclone's 64 KiB PPU pattern space (`$0000`/`$4000` the
    /// `$2007` sets, `$8000`/`$C000` the background's low and high planes, `$A000`/`$E000` the
    /// sprites'), `eva` the fetch's extended address bits (1 KiB units, already shifted), or with
    /// the address's low 10 bits clear a linear offset past the window (the VT32's 8 bpp mode).
    #[cfg(any(feature = "board-256", feature = "board-436"))]
    fn vt_chr(&self, _memory: &CartridgeMemory, _address: u16, _eva: u32) -> u8 {
        0
    }

    /// NES20DB step 7d: a byte of the VT369's linear pattern data (its enhanced mode): `offset`
    /// past the relative bank (`source` 0), the background data register (1, `$2020-$2021`) or
    /// the sprite data register (2, `$2022-$2023`), within the PRG ROM.
    #[cfg(any(feature = "board-256", feature = "board-436"))]
    fn vt_rom(&self, _memory: &CartridgeMemory, _source: u8, _offset: u32) -> u8 {
        0
    }

    /// NES20DB step 7: a `$4016` write as a `OneBus` board's own devices see it (mapper 419's
    /// ADPCM clock).
    #[cfg(any(feature = "board-256", feature = "board-436"))]
    fn vt_input_write(&mut self, _value: u8) {}

    /// NES20DB lot 10h: the coin line of an arcade cartridge (mapper 124), held by the host as a
    /// VS. System's coin slot is; nothing on any other board.
    fn set_coin(&mut self, _held: bool) {}

    /// NES20DB lot 10h: a coin dropped once (a host's key press): the line held for a few
    /// frames from the CPU cycle `memory` gives.
    fn pulse_coin(&mut self, _memory: &CartridgeMemory) {}

    /// NES20DB lot 10h: whether the cartridge answers the console's RAM addresses
    /// (`$0000-$1FFF`) now, which sends its frames down [`crate::cartridges::CartRamKind`]'s
    /// path; asked once per frame, never on a read.
    #[cfg(feature = "board-cpu-ram")]
    fn answers_cpu_ram(&self, _memory: &CartridgeMemory) -> bool {
        false
    }

    /// NES20DB lot 10h: a CPU read of `$0000-$1FFF` the cartridge drives, `None` to leave it to
    /// the console's RAM. Reached on [`crate::cartridges::CartRamKind`]'s path alone.
    #[cfg(feature = "board-cpu-ram")]
    fn cpu_ram_read(&self, _memory: &CartridgeMemory, _address: u16) -> Option<u8> {
        None
    }

    /// NES20DB lot 10h: a CPU write of `$0000-$1FFF` the cartridge takes; `true` keeps it from
    /// the console's RAM.
    #[cfg(feature = "board-cpu-ram")]
    fn cpu_ram_write(&mut self, _memory: &mut CartridgeMemory, _address: u16, _value: u8) -> bool {
        false
    }

    /// NES20DB step 7: a `$4016`/`$4017` read (`port` 0 or 1) as such a board alters it.
    #[cfg(any(feature = "board-256", feature = "board-436"))]
    fn vt_input_read(&self, _port: u8, value: u8) -> u8 {
        value
    }

    /// NES20DB step 7b: the VT PPU's dot 256 of a line (`ppuCycle`), for the chip's line counter;
    /// `rendering` whether the line renders.
    #[cfg(any(feature = "board-256", feature = "board-436"))]
    fn vt_scanline(&mut self, _rendering: bool) {}

    /// NES20DB step 7b: a VT chip register, `$2000`-page by its low byte (`index` < `$100`),
    /// `$4000`-page at `$200` and up (`$4000`-`$403F`), `$4100`-page otherwise.
    #[cfg(any(feature = "board-256", feature = "board-436"))]
    fn vt_register(&self, _index: usize) -> u8 {
        0
    }

    /// An opcode as the CPU decodes it, for a famiclone whose CPU fetches its opcodes with
    /// data lines swapped (NES20DB step 7, 256 submappers 10-15); the byte itself otherwise.
    #[cfg(any(feature = "board-256", feature = "board-436"))]
    fn unscramble_opcode(&self, opcode: u8) -> u8 {
        opcode
    }

    /// A byte the board's PCM channel wrote to the APU's `$4011` since the last call.
    #[cfg(any(feature = "board-256", feature = "board-436"))]
    fn take_dac_write(&mut self) -> Option<u8> {
        None
    }
}

/// A copier loader's boot (puNES `extcl_cpu_init_pc_561`): `data` copied to `address` (CPU RAM
/// below `$2000`, work RAM above), then, when `init` is not 0, the CPU started at `$0700` on
/// `JSR init` / `JMP ($FFFC)` written there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BootProgram {
    pub address: u16,
    pub init: u16,
    pub data: Vec<u8>,
}

/// A window of [`Mapper::rom_windows`] that is not a plain PRG-ROM read.
pub const NO_ROM_WINDOW: usize = usize::MAX;

/// A fresh window table sized for the memories of `memory`.
pub(crate) fn windows_for(memory: &CartridgeMemory) -> BankWindows {
    let chr_rom = memory.rom().chr_rom().len();
    let chr_len = if chr_rom == 0 {
        memory.chr_ram().len()
    } else {
        chr_rom
    };
    BankWindows::new(
        memory.rom().prg_rom().len(),
        chr_len,
        memory.prg_ram().len(),
    )
}
