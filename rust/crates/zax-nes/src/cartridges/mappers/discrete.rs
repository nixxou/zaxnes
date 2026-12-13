//! The discrete-logic boards: one latch, a handful of banks (REQ-CORE-100).

use super::{windows_for, Mapper};
use crate::cartridges::{BankWindows, CartridgeMemory};
use crate::state::{InvalidState, StateReader, StateWriter};
use crate::NametableMirroring;

/// iNES mappers 2, 94 and 180, UxROM: a write in $8000-$FFFF selects a 16 KiB bank, the other
/// window is fixed, CHR is not switched (nesdev, "UxROM", "INES Mapper 094" and
/// "INES Mapper 180").
///
/// **Mapper 180 is the same board with the other half of the 74 series.** Its page gives the
/// board name as "UNROM" too and explains the difference in one sentence: it "uses AND logic
/// (74HC08) instead of OR logic (74HC32), producing a fixed first bank at $8000 rather than a
/// fixed last bank at $C000". So it is a wiring of this board, decided at load, and not a
/// `Board` variant of its own — the enum's note says why that matters. *Crazy Climber* is the
/// only game.
///
/// **Mapper 94 is the HVC-UN1ROM**, the third wiring of the same board and the one *Senjou no
/// Ookami* — the Japanese *Commando* — runs on. nesdev ("INES Mapper 094") gives it
/// `xxxP PPxx`, "very similar to UxROM, but the register is shifted by two bits", with the same
/// switchable window at $8000-$BFFF and the same "16 KB PRG ROM bank, fixed to the last bank" at
/// $C000. So it is the mapper-180 shape of difference — a load-time wiring, not a `Board`
/// variant — and `shifted_field` is it. The test writes one value through both numbers so that
/// the parameter cannot be got backwards.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UxRom {
    banks: BankWindows,
    /// 2, 94 or 180, for [`Mapper::mapper_number`].
    mapper_number: i32,
    /// Mapper 94's wiring: the bank field is bits 4-2 of the latch, not bits 3-0. Decided at
    /// load, and read only by [`Mapper::write_register`] — a CPU write to $8000-$FFFF — so no
    /// read, fetch or cycle path of mapper 2 or 180 sees it.
    shifted_field: bool,
    /// Mapper 180's wiring: the **first** bank fixed at $8000 and the register switching
    /// $C000-$FFFF, where mapper 2 does the opposite. Decided at load.
    fixed_first: bool,
    bank: u8,
}

impl UxRom {
    pub(crate) fn new(memory: &CartridgeMemory, mapper_number: i32) -> Self {
        Self {
            banks: windows_for(memory),
            mapper_number,
            fixed_first: mapper_number == 180,
            // `cfg!` and not `#[cfg]`: with `board-94` off this folds to `false` and
            // the comparison is gone, so the UxROM proper is the code it always was.
            shifted_field: cfg!(feature = "board-94") && mapper_number == 94,
            bank: 0,
        }
    }

    fn update_banks(&mut self) {
        if self.fixed_first {
            self.banks.map_prg_16k(0, 0);
            self.banks.map_prg_16k(2, i32::from(self.bank));
        } else {
            self.banks.map_prg_16k(0, i32::from(self.bank));
            self.banks.map_prg_16k(2, -1);
        }

        self.banks.map_chr_8k(0);
    }
}

impl Mapper for UxRom {
    banked!();

    fn save_registers(&self, writer: &mut StateWriter) {
        writer.write_u8(self.bank);
    }

    fn load_registers(&mut self, reader: &mut StateReader) -> Result<(), InvalidState> {
        self.bank = reader.read_u8()?;
        Ok(())
    }

    fn mapper_number(&self) -> i32 {
        self.mapper_number
    }

    fn reset(&mut self, _memory: &mut CartridgeMemory) {
        self.bank = 0;
        self.update_banks();
    }

    fn write_register(&mut self, _memory: &mut CartridgeMemory, address: u16, value: u8) {
        if address >= 0x8000 {
            self.bank = if self.shifted_field {
                (value >> 2) & 0x07
            } else {
                value
            };
            self.update_banks();
        }
    }
}

/// iNES mapper 3, CNROM: a write in $8000-$FFFF selects the 8 KiB CHR bank.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CnRom {
    banks: BankWindows,
    bank: u8,
}

impl CnRom {
    pub(crate) fn new(memory: &CartridgeMemory) -> Self {
        Self {
            banks: windows_for(memory),
            bank: 0,
        }
    }

    fn update_banks(&mut self) {
        self.banks.map_prg_32k(0);
        self.banks.map_chr_8k(i32::from(self.bank));
    }
}

impl Mapper for CnRom {
    banked!();

    fn save_registers(&self, writer: &mut StateWriter) {
        writer.write_u8(self.bank);
    }

    fn load_registers(&mut self, reader: &mut StateReader) -> Result<(), InvalidState> {
        self.bank = reader.read_u8()?;
        Ok(())
    }

    fn mapper_number(&self) -> i32 {
        3
    }

    fn reset(&mut self, _memory: &mut CartridgeMemory) {
        self.bank = 0;
        self.update_banks();
    }

    fn write_register(&mut self, _memory: &mut CartridgeMemory, address: u16, value: u8) {
        if address >= 0x8000 {
            self.bank = value;
            self.update_banks();
        }
    }
}

/// iNES mapper 7, AxROM: 32 KiB PRG bank and single-screen page from one register.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AxRom {
    banks: BankWindows,
    register: u8,
}

impl AxRom {
    pub(crate) fn new(memory: &CartridgeMemory) -> Self {
        Self {
            banks: windows_for(memory),
            register: 0,
        }
    }

    fn update_banks(&mut self, memory: &mut CartridgeMemory) {
        self.banks.map_prg_32k(i32::from(self.register & 0x0F));
        self.banks.map_chr_8k(0);
        memory.set_mirroring(if self.register & 0x10 != 0 {
            NametableMirroring::SingleScreenB
        } else {
            NametableMirroring::SingleScreenA
        });
    }
}

impl Mapper for AxRom {
    banked!();

    fn save_registers(&self, writer: &mut StateWriter) {
        writer.write_u8(self.register);
    }

    fn load_registers(&mut self, reader: &mut StateReader) -> Result<(), InvalidState> {
        self.register = reader.read_u8()?;
        Ok(())
    }

    fn mapper_number(&self) -> i32 {
        7
    }

    fn reset(&mut self, memory: &mut CartridgeMemory) {
        self.register = 0;
        self.update_banks(memory);
    }

    fn write_register(&mut self, memory: &mut CartridgeMemory, address: u16, value: u8) {
        if address >= 0x8000 {
            self.register = value;
            self.update_banks(memory);
        }
    }
}

/// iNES mapper 78, the Irem IF-12 of *Holy Diver* and the Jaleco board of *Uchuusen - Cosmo
/// Carrier*: "a CNROM and a UNROM" in discrete logic, with one register doing all three jobs
/// (nesdev, "INES Mapper 078"; the number is outside REQ-CORE-100's table, which REQ-CORE-102
/// allows).
///
/// The register is `CCCC MPPP` over the whole of $8000-$FFFF: bits 0-2 the 16 KiB PRG bank at
/// $8000-$BFFF, bit 3 the mirroring, bits 4-7 the 8 KiB CHR bank. $C000-$FFFF is fixed to the
/// last 16 KiB. The board is "Subject to bus conflicts: Yes", unconditionally, which
/// [`super::super::registry::has_bus_conflicts`] records.
///
/// Registers in `$4020-$5FFF`: **none**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mapper078 {
    banks: BankWindows,
    /// Which pair of arrangements bit 3 picks: the *Uchuusen* wiring, decided at load
    /// ([`Mapper078::is_one_screen`]).
    one_screen: bool,
    register: u8,
}

impl Mapper078 {
    pub(crate) fn new(memory: &CartridgeMemory) -> Self {
        Self {
            banks: windows_for(memory),
            one_screen: Self::is_one_screen(memory),
            register: 0,
        }
    }

    /// Which of the two boards this image is on.
    ///
    /// nesdev gives bit 3 of the register two meanings, one per cartridge: *Holy Diver*
    /// "0 = H, 1 = V", through "a 74HC00, which serves as a 2:1 mux of PPU A10 and PPU A11 into
    /// CIRAM A10", and *Cosmo Carrier* "0 = 1scA, 1 = 1scB". "Emulators SHOULD support NES 2.0
    /// submappers: 1 for Uchuusen and 3 for Holy Diver", and for an image that carries none the
    /// page gives the heuristic: "iNES1 ROM image headers often set the 'alternative nametables'
    /// flag for Holy Diver and cleared it for Cosmo Carrier" — byte 6 bit 3, which our loader
    /// reads as a four-screen header. Nothing comes of that reading here: `update_banks` sets the
    /// arrangement from the register on the first reset, so `memory.mirroring()` is never left at
    /// `FourScreen`.
    ///
    /// Mesen 2 reads bit 3 the same way for each board (`JalecoJf16.h:25-31`) but has **no**
    /// heuristic: it takes the submapper alone, so an iNES 1.0 *Holy Diver* gets Cosmo Carrier's
    /// one-screen wiring there. AMD-061 §1 makes the documentation prevail, so the heuristic is
    /// implemented.
    fn is_one_screen(memory: &CartridgeMemory) -> bool {
        let header = memory.rom().header();
        if header.is_nes20 && (header.submapper == 1 || header.submapper == 3) {
            return header.submapper == 1;
        }

        header.byte6 & 0x08 == 0
    }

    fn update_banks(&mut self, memory: &mut CartridgeMemory) {
        self.banks.map_prg_16k(0, i32::from(self.register & 0x07));
        self.banks.map_prg_16k(2, -1);
        self.banks
            .map_chr_8k(i32::from((self.register >> 4) & 0x0F));

        let high = self.register & 0x08 != 0;
        memory.set_mirroring(if self.one_screen {
            if high {
                NametableMirroring::SingleScreenB
            } else {
                NametableMirroring::SingleScreenA
            }
        } else if high {
            NametableMirroring::Vertical
        } else {
            NametableMirroring::Horizontal
        });
    }
}

impl Mapper for Mapper078 {
    banked!();

    fn save_registers(&self, writer: &mut StateWriter) {
        writer.write_u8(self.register);
    }

    fn load_registers(&mut self, reader: &mut StateReader) -> Result<(), InvalidState> {
        self.register = reader.read_u8()?;
        Ok(())
    }

    fn mapper_number(&self) -> i32 {
        78
    }

    fn reset(&mut self, memory: &mut CartridgeMemory) {
        self.register = 0;
        self.update_banks(memory);
    }

    fn write_register(&mut self, memory: &mut CartridgeMemory, address: u16, value: u8) {
        if address >= 0x8000 {
            self.register = value;
            self.update_banks(memory);
        }
    }
}

/// iNES mapper 66, GxROM: 32 KiB PRG bank in bits 4-5, 8 KiB CHR bank in bits 0-1.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GxRom {
    banks: BankWindows,
    register: u8,
}

impl GxRom {
    pub(crate) fn new(memory: &CartridgeMemory) -> Self {
        Self {
            banks: windows_for(memory),
            register: 0,
        }
    }

    fn update_banks(&mut self) {
        self.banks
            .map_prg_32k(i32::from((self.register >> 4) & 0x03));
        self.banks.map_chr_8k(i32::from(self.register & 0x03));
    }
}

impl Mapper for GxRom {
    banked!();

    fn save_registers(&self, writer: &mut StateWriter) {
        writer.write_u8(self.register);
    }

    fn load_registers(&mut self, reader: &mut StateReader) -> Result<(), InvalidState> {
        self.register = reader.read_u8()?;
        Ok(())
    }

    fn mapper_number(&self) -> i32 {
        66
    }

    fn reset(&mut self, _memory: &mut CartridgeMemory) {
        self.register = 0;
        self.update_banks();
    }

    fn write_register(&mut self, _memory: &mut CartridgeMemory, address: u16, value: u8) {
        if address >= 0x8000 {
            self.register = value;
            self.update_banks();
        }
    }
}

/// iNES mapper 13, CPROM: 16 KiB of CHR-RAM, the upper 4 KiB banked.
///
/// The board page gives the RAM as "16 KiB RAM (in two 8KiB RAMs)" (MR-13-1) and the nametable
/// arrangement as "Vertical", with no solder pad among its characteristics, so the arrangement
/// is wiring and not a header default (MR-13-2). *Videomation* is the only cartridge.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CpRom {
    banks: BankWindows,
    bank: u8,
}

impl CpRom {
    /// MR-13-1: the CHR-RAM the board carries, four 4 KiB banks, whatever the header says.
    /// Settled at load by `registry::board_memory_sizes`.
    pub(crate) const CHR_RAM_SIZE: usize = 0x4000;

    pub(crate) fn new(memory: &CartridgeMemory) -> Self {
        Self {
            banks: windows_for(memory),
            bank: 0,
        }
    }

    fn update_banks(&mut self) {
        self.banks.map_prg_32k(0);
        self.banks.map_chr_4k(0, 0);
        self.banks.map_chr_4k(4, i32::from(self.bank));
    }
}

impl Mapper for CpRom {
    banked!();

    fn save_registers(&self, writer: &mut StateWriter) {
        writer.write_u8(self.bank);
    }

    fn load_registers(&mut self, reader: &mut StateReader) -> Result<(), InvalidState> {
        self.bank = reader.read_u8()?;
        Ok(())
    }

    fn mapper_number(&self) -> i32 {
        13
    }

    fn reset(&mut self, memory: &mut CartridgeMemory) {
        self.bank = 0;
        // MR-13-2: the arrangement is wired, so a mis-headered dump does not get to choose.
        memory.set_mirroring(NametableMirroring::Vertical);
        self.update_banks();
    }

    fn write_register(&mut self, _memory: &mut CartridgeMemory, address: u16, value: u8) {
        if address >= 0x8000 {
            self.bank = value & 0x03;
            self.update_banks();
        }
    }
}

/// iNES mapper 11, Color Dreams: 32 KiB PRG in bits 0-1, 8 KiB CHR in bits 4-7.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ColorDreams {
    banks: BankWindows,
    register: u8,
}

impl ColorDreams {
    pub(crate) fn new(memory: &CartridgeMemory) -> Self {
        Self {
            banks: windows_for(memory),
            register: 0,
        }
    }

    fn update_banks(&mut self) {
        self.banks.map_prg_32k(i32::from(self.register & 0x03));
        self.banks.map_chr_8k(i32::from(self.register >> 4));
    }
}

impl Mapper for ColorDreams {
    banked!();

    fn save_registers(&self, writer: &mut StateWriter) {
        writer.write_u8(self.register);
    }

    fn load_registers(&mut self, reader: &mut StateReader) -> Result<(), InvalidState> {
        self.register = reader.read_u8()?;
        Ok(())
    }

    fn mapper_number(&self) -> i32 {
        11
    }

    fn reset(&mut self, _memory: &mut CartridgeMemory) {
        self.register = 0;
        self.update_banks();
    }

    fn write_register(&mut self, _memory: &mut CartridgeMemory, address: u16, value: u8) {
        if address >= 0x8000 {
            self.register = value;
            self.update_banks();
        }
    }
}

/// iNES mapper 71, Codemasters: 16 KiB PRG at $C000-$FFFF writes, optional single-screen
/// select at $9000 (Fire Hawk).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Codemasters {
    banks: BankWindows,
    bank: u8,
    single_screen: bool,
    single_screen_b: bool,
}

impl Codemasters {
    pub(crate) fn new(memory: &CartridgeMemory) -> Self {
        Self {
            banks: windows_for(memory),
            bank: 0,
            single_screen: false,
            single_screen_b: false,
        }
    }

    fn update_banks(&mut self, memory: &mut CartridgeMemory) {
        self.banks.map_prg_16k(0, i32::from(self.bank));
        self.banks.map_prg_16k(2, -1);
        self.banks.map_chr_8k(0);
        if self.single_screen {
            memory.set_mirroring(if self.single_screen_b {
                NametableMirroring::SingleScreenB
            } else {
                NametableMirroring::SingleScreenA
            });
        }
    }
}

impl Mapper for Codemasters {
    banked!();

    fn save_registers(&self, writer: &mut StateWriter) {
        writer.write_u8(self.bank);
        writer.write_bool(self.single_screen);
        writer.write_bool(self.single_screen_b);
    }

    fn load_registers(&mut self, reader: &mut StateReader) -> Result<(), InvalidState> {
        self.bank = reader.read_u8()?;
        self.single_screen = reader.read_bool()?;
        self.single_screen_b = reader.read_bool()?;
        Ok(())
    }

    fn mapper_number(&self) -> i32 {
        71
    }

    fn reset(&mut self, memory: &mut CartridgeMemory) {
        self.bank = 0;
        self.single_screen = false;
        self.single_screen_b = false;
        self.update_banks(memory);
    }

    fn write_register(&mut self, memory: &mut CartridgeMemory, address: u16, value: u8) {
        if address & 0xF000 == 0x9000 {
            self.single_screen = true;
            self.single_screen_b = value & 0x10 != 0;
        } else if address >= 0xC000 {
            self.bank = value;
        } else {
            return;
        }

        self.update_banks(memory);
    }
}

/// What bit 7 of the UNROM 512 register does to the nametable arrangement.
///
/// nesdev ("UNROM 512") decodes header byte 6 bits 0 and 3 **together** — "`%....0..0`
/// Vertical, `%....0..1` Horizontal, `%....1..0` 1-Screen, switchable, `%....1..1` 4-Screen,
/// cartridge VRAM" — where iNES reads bit 3 alone (MR-30-1); and NES 2.0 submapper 3 is "No
/// bus conflicts, mapper-controlled horizontal/vertical nametable arrangement" (MR-30-3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum UnRom512Mirroring {
    /// The header's arrangement is wired: vertical or horizontal. Bit 7 does nothing.
    Fixed,
    /// Byte 6 `%....1..0`: bit 7 picks screen A or screen B.
    OneScreen,
    /// Submapper 3: bit 7 picks vertical (set) or horizontal (clear) mirroring.
    HorizontalVertical,
    /// Byte 6 `%....1..1`, "4-Screen with cartridge VRAM": the board serves all four
    /// nametables, and the scratch RAM at PPU $3000-$3EFF with them, out of the last 8 KiB of
    /// its CHR-RAM (MR-30-6). Bit 7 does nothing.
    FourScreenCartridgeVram,
}

/// iNES mapper 30, UNROM 512: 16 KiB PRG, 8 KiB CHR-RAM bank and a nametable select from one
/// register.
///
/// **Where the register is depends on the configuration (Q-117).** nesdev ("UNROM 512") gives it
/// as `D~[NCCP PPPP] A~[1... .... .... ....]` — all of $8000-$FFFF — and then: "For
/// self-flashable configurations, the address range shifts to `$C000-$FFFF`" with
/// `A~[11.. .... .... ....]`, $8000-$BFFF becoming the flash write window. A self-flashable
/// configuration is one without bus conflicts, since they "interfere with the self-flashing
/// procedure": submapper 0 with the battery bit, and submappers 1, 3 and 4. That is the same set
/// `registry::has_bus_conflicts` already decides, so one load-time value says both things.
///
/// MR-30-5 falls out of it: submapper 4's LED register is at `D~[BYGR bygr]
/// A~[10.. .... .... ....]`, $8000-$BFFF, which is where that board's flash window is too, and
/// its bank register is at $C000-$FFFF like every other self-flashable board's. Nothing in the
/// engine lights, so an LED write is just a write the latch does not take.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnRom512 {
    banks: BankWindows,
    mirroring_control: UnRom512Mirroring,
    /// First CPU address the bank latch answers: $C000 on a self-flashable configuration,
    /// $8000 otherwise (Q-117). Decided at load, and it decides the flash window with it —
    /// everything in $8000-$FFFF *below* this address goes to the flash chip, which on a
    /// non-flashable board is nothing at all. One compare in `write_register` for both
    /// questions, and the field replaces MF-2's `can_flash` and `has_led_register` bools.
    latch_base: u16,
    /// Where the board is in an SST39SF040 command sequence: 0 when none is open, then one
    /// step per byte of the prologue (MR-30-4).
    flash_step: u8,
    /// Whether the open sequence is the six-byte erase rather than the four-byte byte-write.
    flash_erasing: bool,
    /// What [`Mapper::nametable_page`] answers, precomputed at load:
    /// `SERVED_BY_CARTRIDGE` in the four-screen mode and `FOLLOW_MIRRORING` otherwise.
    ///
    /// A field and not a `match`, because `Board::nametable_page` is consulted **once per
    /// nametable fetch for every game**: an arm that branches grows that dispatch enough to
    /// push `Ppu2C02::read_nametable_as` out of line, and then every game pays a call per
    /// fetch. Measured: it took `read_pattern_planes` from 106 instructions to 122. See
    /// `docs/progress/MF-2.md`, step 7.
    nametable_answer: i32,
    /// First byte of CHR-RAM the four-screen mode serves nametables from, precomputed for the
    /// same reason as `nametable_answer`.
    cartridge_vram_base: usize,
    register: u8,
}

impl UnRom512 {
    /// Bytes of CHR-RAM the four-screen mode takes for its nametables and scratch RAM.
    const CARTRIDGE_VRAM_SIZE: usize = 8 * 1024;

    pub(crate) fn new(memory: &CartridgeMemory) -> Self {
        let header = memory.rom().header();
        let submapper = if header.is_nes20 { header.submapper } else { 0 };
        let four_screen_vram =
            header.byte6 & 0x09 == 0x09 && memory.chr_ram().len() >= Self::CARTRIDGE_VRAM_SIZE;
        let mirroring_control = if submapper == 3 {
            UnRom512Mirroring::HorizontalVertical
        } else if header.byte6 & 0x09 == 0x08 {
            UnRom512Mirroring::OneScreen
        } else if four_screen_vram {
            UnRom512Mirroring::FourScreenCartridgeVram
        } else {
            UnRom512Mirroring::Fixed
        };
        Self {
            banks: windows_for(memory),
            mirroring_control,
            nametable_answer: if four_screen_vram {
                super::super::Cartridge::SERVED_BY_CARTRIDGE
            } else {
                super::super::Cartridge::FOLLOW_MIRRORING
            },
            cartridge_vram_base: memory
                .chr_ram()
                .len()
                .saturating_sub(Self::CARTRIDGE_VRAM_SIZE),
            // Q-117: only the self-flashable board moves its latch up to $C000, and the flash
            // exists with the battery bit alone (NintendulatorNRS `mapper030.cpp` builds its
            // `FlashROM` on `INES_Flags & 2`; Mesen's `UnRom512.h` gates the window on
            // `HasBattery()`). Lot 10j: no bus conflicts does not make a board flashable (the
            // iam8bit *Mega Man 2*, 30.3, switches banks at $8000-$BFFF). Submapper 4's LED
            // register keeps $8000-$BFFF the same way (`writeLED`).
            latch_base: if header.has_battery || submapper == 4 { 0xC000 } else { 0x8000 },
            flash_step: 0,
            flash_erasing: false,
            register: 0,
        }
    }

    /// Offset in CHR-RAM of PPU `address`, which is $2000-$3EFF here: the four nametables fill
    /// the first 4 KiB of the window and the scratch RAM of $3000-$3EFF follows them, so the
    /// thirteen low bits of the address are the offset (nesdev, "UNROM 512").
    const fn cartridge_vram_offset(&self, address: u16) -> usize {
        self.cartridge_vram_base + (address & 0x1FFF) as usize
    }

    /// The address the flash chip sees for a CPU write in its window: "bank × $4000 +
    /// (address & $3FFF)", the latch driving the chip's upper address lines (Q-117, R0's answer).
    const fn chip_address(&self, address: u16) -> u32 {
        (self.register & 0x1F) as u32 * 0x4000 + (address & 0x3FFF) as u32
    }

    /// The two SST39SF040 command addresses, on the **chip's** address lines (Q-117).
    const UNLOCK_5555: u32 = 0x5555;
    const UNLOCK_2AAA: u32 = 0x2AAA;

    /// Advances the SST39SF040 command state machine on a CPU write to the flash window, and
    /// runs the command when its last byte lands (MR-30-4, Q-117).
    ///
    /// nesdev ("UNROM 512") gives the two sequences with their bank writes, which is what makes
    /// them work at all:
    ///
    /// * erase a 4 KiB sector — `$C000:$01, $9555:$AA`; `$C000:$00, $AAAA:$55`;
    ///   `$C000:$01, $9555:$80`; `$C000:$01, $9555:$AA`; `$C000:$00, $AAAA:$55`;
    ///   `$C000:BANK, ADDR:$30`;
    /// * program a byte — `$C000:$01, $9555:$AA`; `$C000:$00, $AAAA:$55`;
    ///   `$C000:$01, $9555:$A0`; `$C000:BANK, ADDR:DATA`.
    ///
    /// Each unlock write is preceded by the bank that puts it on the chip address the chip
    /// expects: bank 1 at $9555 is chip $5555, bank 0 at $AAAA is chip $2AAA. **So the chip
    /// recognises its sequences on chip addresses, not on CPU addresses** — this is the
    /// substance of R0's answer to Q-117, and it is why the state machine below matches
    /// [`Self::chip_address`]. The bank writes land at $C000, outside the window, so they never
    /// perturb the state machine; what MF-2 had to reason about — the latch moving under the
    /// chip's feet — simply does not happen.
    ///
    /// A side effect a real driver has to live with: `$C000:$01` and `$C000:$00` also set the
    /// CHR-RAM bank (bits 5-6) to 0 and the arrangement bit (bit 7) to 0, because they are
    /// writes to the whole register. That is the hardware.
    ///
    /// Either command completes before the CPU can look, so the verification reads the page
    /// describes ("read the written location twice until you get $FF twice", and the same for
    /// the data) succeed at once and the board never has to answer a read with status — which
    /// is what keeps `rom_windows` a plain window and this off every other board's read path.
    /// Persistence of a reprogrammed ROM stays out of scope (Q-117, to be settled with
    /// REQ-CORE-095): the flash is changed in memory and a reload loses it.
    fn step_flash(&mut self, memory: &mut CartridgeMemory, address: u16, value: u8) {
        match (self.flash_step, self.chip_address(address), value) {
            (0 | 3, Self::UNLOCK_5555, 0xAA) | (1 | 4, Self::UNLOCK_2AAA, 0x55) => {
                self.flash_step += 1;
            }
            (2, Self::UNLOCK_5555, 0x80) => {
                self.flash_erasing = true;
                self.flash_step = 3;
            }
            (2, Self::UNLOCK_5555, 0xA0) => {
                self.flash_erasing = false;
                self.flash_step = 6;
            }
            (5, _, 0x30) if self.flash_erasing => {
                self.erase_sector(memory, address);
                self.flash_step = 0;
            }
            (6, _, _) => {
                self.program_byte(memory, address, value);
                self.flash_step = 0;
            }
            // Anything else aborts the sequence.
            _ => self.flash_step = 0,
        }
    }

    /// Erases the 4 KiB flash sector `address` falls in, to $FF.
    fn erase_sector(&self, memory: &mut CartridgeMemory, address: u16) {
        let Some(offset) = self.banks.prg_rom_offset(address) else {
            return;
        };

        let sector = offset & !0x0FFF;
        let rom = memory.prg_rom_mut();
        let end = (sector + 0x1000).min(rom.len());
        if sector < end {
            rom[sector..end].fill(0xFF);
        }
    }

    /// Programs one byte. Flash can only clear bits, so the byte written is ANDed with what is
    /// already there — a game that has not erased the sector first sees exactly that.
    fn program_byte(&self, memory: &mut CartridgeMemory, address: u16, value: u8) {
        let Some(offset) = self.banks.prg_rom_offset(address) else {
            return;
        };

        let rom = memory.prg_rom_mut();
        if let Some(byte) = rom.get_mut(offset) {
            *byte &= value;
        }
    }

    fn update_banks(&mut self, memory: &mut CartridgeMemory) {
        self.banks.map_prg_16k(0, i32::from(self.register & 0x1F));
        self.banks.map_prg_16k(2, -1);
        self.banks
            .map_chr_8k(i32::from((self.register >> 5) & 0x03));
        let high = self.register & 0x80 != 0;
        match self.mirroring_control {
            UnRom512Mirroring::Fixed | UnRom512Mirroring::FourScreenCartridgeVram => {}
            UnRom512Mirroring::OneScreen => memory.set_mirroring(if high {
                NametableMirroring::SingleScreenB
            } else {
                NametableMirroring::SingleScreenA
            }),
            // Lot 10j: bit 7 set is vertical mirroring (NintendulatorNRS `mapper030.cpp`
            // `Mirror_V`, Mesen `UnRom512.h`); nesdev's "vertical arrangement" is the opposite
            // word for the same wiring. The iam8bit *Mega Man 2* (30.3) proves it.
            UnRom512Mirroring::HorizontalVertical => memory.set_mirroring(if high {
                NametableMirroring::Vertical
            } else {
                NametableMirroring::Horizontal
            }),
        }
    }
}

impl Mapper for UnRom512 {
    banked!();

    fn save_registers(&self, writer: &mut StateWriter) {
        writer.write_u8(self.register);
        // Written last, so a mapper-30 state from before this lot loads with no flash command
        // open — which is the state of a board the moment a game is not in the middle of a
        // sequence, i.e. almost always (REQ-CORE-091).
        writer.write_u8(self.flash_step);
        writer.write_bool(self.flash_erasing);
    }

    fn load_registers(&mut self, reader: &mut StateReader) -> Result<(), InvalidState> {
        self.register = reader.read_u8()?;
        if reader.remaining() > 0 {
            self.flash_step = reader.read_u8()?;
            self.flash_erasing = reader.read_bool()?;
        } else {
            self.flash_step = 0;
            self.flash_erasing = false;
        }

        Ok(())
    }

    fn mapper_number(&self) -> i32 {
        30
    }

    fn reset(&mut self, memory: &mut CartridgeMemory) {
        self.register = 0;
        self.flash_step = 0;
        self.flash_erasing = false;
        self.update_banks(memory);
    }

    /// MR-30-6. All four nametables come from the board in the four-screen mode, and only
    /// there: every other arrangement leaves the layout to `memory.mirroring()` as before.
    fn nametable_page(&self, _table: i32) -> i32 {
        self.nametable_answer
    }

    fn read_nametable(&self, memory: &CartridgeMemory, address: u16) -> u8 {
        let offset = self.cartridge_vram_offset(address);
        memory.chr_ram().get(offset).copied().unwrap_or(0)
    }

    fn write_nametable(&mut self, memory: &mut CartridgeMemory, address: u16, value: u8) {
        let offset = self.cartridge_vram_offset(address);
        if let Some(byte) = memory.chr_ram_mut().get_mut(offset) {
            *byte = value;
        }
    }

    fn write_register(&mut self, memory: &mut CartridgeMemory, address: u16, value: u8) {
        if address < 0x8000 {
            return;
        }

        // Q-117. The latch and the flash chip split $8000-$FFFF between them, at `latch_base`:
        // on a self-flashable configuration the chip has $8000-$BFFF and the latch $C000-$FFFF,
        // and on every other one the latch has the lot and there is no chip to write. One
        // compare decides, and no other board reaches this line.
        if address < self.latch_base {
            self.step_flash(memory, address, value);
            return;
        }

        self.register = value;
        self.update_banks(memory);
    }
}
