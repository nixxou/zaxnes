//! NES 2.0 mappers 800 and 801, Something Nerdy Studios' **MXM-1** board (*Former Dawn*'s demo
//! v3.2 and later on 800, the *Hover Boots* demo on 801).
//!
//! **Ported from nesgoemu** (`retroenv/nesgoemu`, Apache-2.0, `pkg/mapper/mapperdb/mxm1`, commit
//! `20300f0c` of 2026-12-14), the only public implementation: its author reconstructed it from the
//! demos and from the FPGA configuration the Hover Boots release ships for the EverDrive N8 Pro.
//! The register map, the fetch detector and the substitution rules below are his; where this core
//! has to differ (the PPU hooks, the dummy attribute fetch), the note says so. FIDELITY-LEADS MX1
//! to MX9 list what nesgoemu itself leaves unknown.
//!
//! The board banks PRG-ROM and a large WorkRAM through five 8 KiB CPU windows (`$6000-$FFFF`,
//! the last fixed), sixteen 512-byte PPU windows and four banked nametables, and rewrites the
//! PPU's background fetches from tables the game uploads into WorkRAM: per-tile descriptors
//! (pattern bank and palette, one per pixel row in "8x1" mode) and predecoded metatiles. It tells
//! the fetches apart by counting nametable reads: 42 a line, the first 33 the background's, a line
//! ending on three identical nametable reads (the MMC5's rule), a frame ending on the read of the
//! NMI vector.
//!
//! In this core the per-fetch decisions are taken in [`Mapper::on_ppu_address_bus`], which the
//! PPU calls with every address it reads while rendering just before the read, and the byte is
//! handed back by [`Mapper::ppu_peek`] (patterns) and [`Mapper::read_nametable_from_vram`]
//! (nametables, which may come from console VRAM). The Rainbow (682) is built the same way.
//!
//! The expansion audio is [`MxmAudio`], reverse-engineered from MesenMXM since nesgoemu has
//! none. Not here: mapper 128 (*Bad Apple*) and the older MXM-0 (220.1), which have their own
//! modules; the 3D tile capture of the substituted backgrounds.
use super::mxm_audio::MxmAudio;
use super::{Mapper, NO_ROM_WINDOW};
use crate::cartridges::{BankWindows, Cartridge, CartridgeMemory, ChrFetch, ChrView};
use crate::state::{InvalidState, StateReader, StateWriter};

/// The bytes `$5000-$5005` read back (nesgoemu: "for compatibility... the purpose of the
/// six-byte readback is unknown"); 801 answers the N8 Pro build's.
const READBACK_800: [u8; 6] = [0x9F, 0x00, 0x17, 0x14, 0x17, 0x14];
const READBACK_801: [u8; 6] = [0x8C, 0x00, 0x00, 0x00, 0x00, 0x00];

const PRG_BANK: usize = 0x2000;
const CHR_BANK: usize = 0x0200;
const NT_BANK: usize = 0x0400;
/// The extra nametable page the board adds to the WorkRAM the header declares.
const EXTRA_RAM: usize = NT_BANK;
const DESCRIPTOR_BANK: usize = 0x0800;
const PATTERN_PAGE: usize = 0x1000;

const SOURCE_RAM: u8 = 0x80;
const GRAPHICS_LATCH: u8 = 0x40;
const PRG_FLAGS: u8 = 0xF8;
const EXTENDED_ENABLE: u8 = 0x80;
const PATTERN_RAM: u8 = 0x40;

const ATTR_TILE: u8 = 0;
const ATTR_FINE_Y: u8 = 1;
const ATTR_PACKED_ROWS: u8 = 2;
const ATTR_PATTERN_ONLY: u8 = 3;

/// Nametable reads a line, the background's share of them, and the offset of the phase gate:
/// "the mapper replaces background data only when (nameReads + 2) % 42 < 33".
const FETCH_PHASES: u32 = 42;
const FETCH_OFFSET: u32 = 2;
const BACKGROUND_FETCHES: u32 = 33;
/// The sprite phase's name reads, counted from the line's first: the 32 tiles' after dot 1,
/// then the eight slots'.
const SPRITE_NAME_READS: std::ops::Range<u32> = 32..40;

const METATILE_PLANES: usize = 0x8_0000;
const METATILE_PALETTES: usize = 0xB_0000;
const METATILE_TABLE0: usize = 0xB_8000;
const METATILE_TABLE1: usize = 0xB_C000;
const METATILE_EXTRA: usize = 0xE_4000;
const METATILE_TABLE: usize = 0x4000;
const METATILE_FALLBACK: usize = 0xB_A800;
const METATILE_ANIMATION: usize = 0xC_0000;

const REMAP_TABLE: usize = 1024;
/// The most CHR memory the transfers may add above the ROM (the N8 Pro's 8 MiB in all).
const CHR_EXTENSION_MAX: usize = 0x80_0000;

/// 801's constants (`mapper0801_mxm1.go`).
const PRG_BANK_MASK_801: u16 = 0x01FF;
const CHR_ADDRESS_MASK_801: usize = 0x7F_FFFF;
const NT_HEIGHT_801: u8 = 240;
const REMAP_START_801: u8 = 80;

/// What one memory window reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Source {
    /// Nothing: an unset nametable window, which leaves the table to console VRAM.
    #[default]
    None,
    Prg,
    Chr,
    /// The WorkRAM and the extra nametable page.
    Ram,
    /// The WorkRAM alone (801's CPU windows).
    RamShort,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Window {
    source: Source,
    offset: usize,
    writable: bool,
}

/// The byte a fetch is answered with, decided before the read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Answer {
    None,
    Value(u8),
    /// A byte of console VRAM, the four-screen offset.
    Ciram(u16),
}

/// The MXM-1 board.
#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(clippy::struct_excessive_bools)] // The board's own flags, one per register bit.
pub struct Mxm {
    mxm801: bool,

    prg_banks: [u16; 5],
    prg_flags: [u8; 5],
    prg_mode: u8,
    prg_select: u8,
    read_latch: u8,
    alt_bank: u16,
    alt_enabled: bool,
    alt_ram: bool,

    chr_banks: [u16; 16],
    chr_mode: u8,
    chr_ram: [bool; 16],
    chr_select: u8,

    irq_enabled: bool,
    irq_offset: u8,
    irq_pending: bool,
    irq_line: bool,
    irq_phase: u8,
    irq_target: u8,
    previous_pending: bool,
    scanline: u8,

    attribute_mode: u8,
    descriptor_banks: [u16; 4],
    descriptor_enabled: bool,
    descriptor_selected: u8,
    descriptor_ram: [bool; 4],
    pattern_ram: [bool; 4],

    nt_banks: [u16; 4],
    nt_enabled: bool,
    nt_selected: u8,
    nt_mode: u8,
    nt_ram: [bool; 4],

    second_plane: bool,
    sprite_mode: bool,
    sprite_second_plane: bool,
    wide_banks: bool,

    read_inhibit: u8,
    write_bank: u16,

    copy_destination: u8,
    copy_from: u16,
    copy_source: u8,
    copy_to: u16,

    metatile_enabled: bool,
    metatile_frame: u8,
    metatile_stride: u8,
    metatile_tables: [u8; 4],

    remap_cursor: u16,
    remap_enabled: bool,
    remap_page: u8,
    remap_table: Box<[u8; REMAP_TABLE]>,
    remap_nt_flip_801: bool,
    remap_offset_801: u8,
    remap_position_801: u8,

    stream_cursor: u8,
    manual_scroll: u8,
    ppu_registers: [u8; 8],
    scroll_dirty: bool,
    vertical_position: u8,

    // The fetch detector.
    frame_start: bool,
    in_frame: bool,
    last_address: u16,
    name_reads: u32,
    previous_name_reads: u8,
    repeat_count: u8,
    previous_nametable_read: bool,
    metatile_left: u8,
    metatile_high: u8,
    metatile_low: u8,
    metatile_palette: u8,
    descriptor_left: u8,
    tile_fine_y: u8,
    tile_offset: u16,
    tile_table: u8,

    cpu_windows: [Window; 5],
    nt_windows: [Window; 4],
    ppu_windows: [Window; 16],

    extra_ram: Box<[u8; EXTRA_RAM]>,

    answer_address: u16,
    answer: Answer,

    /// The N8 build's world transfer (`$5095-$509B`, MX10): on, armed for one block, the
    /// destination bytes, where the next block lands, and the CHR memory above the ROM.
    transfer_enabled: bool,
    transfer_armed: bool,
    transfer_target: [u8; 4],
    transfer_offset: Option<usize>,
    chr_extension: Vec<u8>,

    /// The sound chip, kept across a reset like the RAM.
    audio: MxmAudio,

    /// `emu.mxm_fast`: the optimised paths, which must give the same bytes as the reference
    /// ones (the identity test runs both). A host option, not a register: kept across a reset,
    /// never saved.
    fast: bool,
}

const fn repeat_palette(palette: u8) -> u8 {
    (palette & 0x03) * 0x55
}

const fn nametable_slot(address: u16) -> u8 {
    ((address >> 10) & 0x03) as u8
}

fn set_bank_byte(bank: &mut u16, high: bool, value: u8) {
    *bank = if high {
        (*bank & 0x00FF) | (u16::from(value) << 8)
    } else {
        (*bank & 0xFF00) | u16::from(value)
    };
}

impl Mxm {
    /// Whether a mapper-800 image is an MXM-1 rather than the FlameCyclone multicart that
    /// NintendulatorNRS puts on the same number: *Former Dawn*'s headers declare 1 MiB of
    /// WorkRAM and four-screen VRAM, the multicart keeps its 2 MiB inside the board.
    #[must_use]
    pub(crate) fn is_mxm800(memory: &CartridgeMemory) -> bool {
        let header = memory.rom().header();
        header.is_nes20 && header.prg_ram_size >= 0x4_0000 && header.byte6 & 0x08 != 0
    }

    pub(crate) fn new(memory: &CartridgeMemory, mxm801: bool) -> Self {
        let mut board = Self::blank(mxm801);
        board.reset_registers(memory);
        board.audio = MxmAudio::new(memory.rom().header().region);
        board
    }

    /// `Reset`: the registers, not the RAM.
    fn reset_registers(&mut self, memory: &CartridgeMemory) {
        let mxm801 = self.mxm801;
        let extra = std::mem::replace(&mut self.extra_ram, Box::new([0; EXTRA_RAM]));
        let table = std::mem::replace(&mut self.remap_table, Box::new([0; REMAP_TABLE]));
        let chr_extension = std::mem::take(&mut self.chr_extension);
        let audio = std::mem::replace(&mut self.audio, MxmAudio::new(crate::NesRegion::Ntsc));
        let fast = self.fast;
        *self = Self {
            extra_ram: extra,
            remap_table: table,
            chr_extension,
            audio,
            fast,
            ..Self::blank(mxm801)
        };
        self.remap_table.fill(0);
        self.prg_banks = [0, 0, 1, 2, 0xFFFF];
        if !self.mxm801 && Self::ram_len(memory) > NT_BANK {
            self.prg_flags[0] = SOURCE_RAM;
        }
        for slot in 0..5 {
            self.map_cpu(memory, slot, self.prg_banks[slot], self.prg_flags[slot]);
        }
        for (slot, window) in self.ppu_windows.iter_mut().enumerate() {
            *window = Window {
                source: Source::Chr,
                offset: if self.mxm801 {
                    0
                } else {
                    // "Reset maps banks $100..$10F, except slot 10, which maps bank 3."
                    (0x100 + slot) * CHR_BANK
                },
                writable: false,
            };
        }
        if !self.mxm801 {
            self.ppu_windows[10].offset = 3 * CHR_BANK;
        }
        self.nt_windows = [Window::default(); 4];
    }

    /// The register file at power-on, before `Reset`'s mappings.
    fn blank(mxm801: bool) -> Self {
        Self {
            mxm801,
            prg_banks: [0; 5],
            prg_flags: [0; 5],
            prg_mode: 0,
            prg_select: 0,
            read_latch: 0,
            alt_bank: 0,
            alt_enabled: false,
            alt_ram: false,
            chr_banks: [0; 16],
            chr_mode: 0,
            chr_ram: [false; 16],
            chr_select: 0,
            irq_enabled: false,
            irq_offset: 0,
            irq_pending: false,
            irq_line: false,
            irq_phase: 0,
            irq_target: 0,
            previous_pending: false,
            scanline: 0,
            attribute_mode: 0,
            descriptor_banks: [0; 4],
            descriptor_enabled: false,
            descriptor_selected: 0,
            descriptor_ram: [false; 4],
            pattern_ram: [false; 4],
            nt_banks: [0; 4],
            nt_enabled: false,
            nt_selected: 0,
            nt_mode: 0,
            nt_ram: [false; 4],
            second_plane: false,
            sprite_mode: false,
            sprite_second_plane: false,
            wide_banks: false,
            read_inhibit: 0,
            write_bank: 0,
            copy_destination: 1,
            copy_from: 0,
            copy_source: 0,
            copy_to: 0,
            metatile_enabled: false,
            metatile_frame: 0,
            metatile_stride: 8,
            metatile_tables: [0; 4],
            remap_cursor: 0,
            remap_enabled: false,
            remap_page: 0,
            remap_table: Box::new([0; REMAP_TABLE]),
            remap_nt_flip_801: false,
            remap_offset_801: 0,
            remap_position_801: 0,
            stream_cursor: 0,
            manual_scroll: 0,
            ppu_registers: [0; 8],
            scroll_dirty: false,
            vertical_position: 0,
            frame_start: false,
            in_frame: false,
            last_address: 0,
            name_reads: 0,
            previous_name_reads: 0,
            repeat_count: 0,
            previous_nametable_read: false,
            metatile_left: 0,
            metatile_high: 0,
            metatile_low: 0,
            metatile_palette: 0,
            descriptor_left: 0,
            tile_fine_y: 0,
            tile_offset: 0,
            tile_table: 0,
            cpu_windows: [Window::default(); 5],
            nt_windows: [Window::default(); 4],
            ppu_windows: [Window::default(); 16],
            extra_ram: Box::new([0; EXTRA_RAM]),
            answer_address: 0,
            answer: Answer::None,
            transfer_enabled: false,
            transfer_armed: false,
            transfer_target: [0; 4],
            transfer_offset: None,
            chr_extension: Vec::new(),
            audio: MxmAudio::new(crate::NesRegion::Ntsc),
            fast: true,
        }
    }

    /// `emu.mxm_fast` (on by default): the optimised paths or the reference ones.
    pub(crate) fn set_fast(&mut self, fast: bool) {
        self.fast = fast;
    }

    /// Whether the optimised paths are on: the frame then runs on `MxmKind`.
    #[must_use]
    /// [`crate::cartridges::BoardKind::expansion_quiet`] for this board (lot MXM-FAST): the APU,
    /// caught up after a cycle, runs the next `n + 1` cycles in one batch with the `M` of the
    /// last of them, so every cycle of the batch but the first must leave `M` as it is. With
    /// `q` the cycles from the next one on that leave it unchanged, that is `q - 1` (or none).
    pub(crate) const fn apu_quiet_cycles(&self) -> u32 {
        self.audio.quiet_steps().saturating_sub(1)
    }

    #[must_use]
    pub const fn is_fast(&self) -> bool {
        self.fast
    }

    // ------------------------------------------------------------------ memories

    /// The WorkRAM with the extra page: nesgoemu's `ram`.
    fn ram_len(memory: &CartridgeMemory) -> usize {
        memory.prg_ram().len() + EXTRA_RAM
    }

    fn source_len(&self, memory: &CartridgeMemory, source: Source) -> usize {
        match source {
            Source::None => 0,
            Source::Prg => memory.rom().prg_rom().len(),
            Source::Chr => memory.rom().chr_rom().len() + self.chr_extension.len(),
            Source::Ram => Self::ram_len(memory),
            Source::RamShort => memory.prg_ram().len(),
        }
    }

    /// The byte at `offset` of `source`, which must be below its length.
    fn source_byte(&self, memory: &CartridgeMemory, source: Source, offset: usize) -> u8 {
        match source {
            Source::None => 0,
            Source::Prg => memory.rom().prg_rom()[offset],
            Source::Chr => {
                let rom = memory.rom().chr_rom();
                if offset < rom.len() {
                    rom[offset]
                } else {
                    self.chr_extension[offset - rom.len()]
                }
            }
            Source::Ram | Source::RamShort => {
                let ram = memory.prg_ram();
                if offset < ram.len() {
                    ram[offset]
                } else {
                    self.extra_ram[offset - ram.len()]
                }
            }
        }
    }

    /// `readWrapped`.
    fn read_wrapped(
        &self,
        memory: &CartridgeMemory,
        source: Source,
        offset: usize,
        fallback: u8,
    ) -> u8 {
        if self.fast {
            return self.read_wrapped_fast(memory, source, offset, fallback);
        }
        let len = self.source_len(memory, source);
        if len == 0 {
            return fallback;
        }
        self.source_byte(memory, source, offset % len)
    }

    /// [`Self::read_wrapped`] without the division: an offset inside the source's first buffer
    /// (the ROM, or the WorkRAM the header declares) is its own wrap, which is nearly every read;
    /// the rest goes through the reference code.
    #[inline]
    fn read_wrapped_fast(
        &self,
        memory: &CartridgeMemory,
        source: Source,
        offset: usize,
        fallback: u8,
    ) -> u8 {
        let first = match source {
            Source::None => return fallback,
            Source::Prg => memory.rom().prg_rom(),
            Source::Chr => memory.rom().chr_rom(),
            Source::Ram | Source::RamShort => memory.prg_ram(),
        };
        if let Some(&byte) = first.get(offset) {
            return byte;
        }
        let len = self.source_len(memory, source);
        if len == 0 {
            return fallback;
        }
        self.source_byte(memory, source, offset % len)
    }

    /// A WorkRAM write at `offset`, which must be below [`Self::ram_len`].
    fn ram_set(&mut self, memory: &mut CartridgeMemory, offset: usize, value: u8) {
        let ram = memory.prg_ram_mut();
        if offset < ram.len() {
            ram[offset] = value;
        } else if let Some(byte) = self.extra_ram.get_mut(offset - ram.len()) {
            *byte = value;
        }
    }

    /// `writeWrapped` on a RAM window.
    fn write_wrapped(
        &mut self,
        memory: &mut CartridgeMemory,
        window: Window,
        offset: usize,
        v: u8,
    ) {
        let len = self.source_len(memory, window.source);
        if len > 0 && matches!(window.source, Source::Ram | Source::RamShort) {
            self.ram_set(memory, offset % len, v);
        }
    }

    /// `ramByte`: no wrap, zero past the end.
    fn ram_byte(&self, memory: &CartridgeMemory, offset: usize) -> u8 {
        if offset >= Self::ram_len(memory) {
            return 0;
        }
        self.source_byte(memory, Source::Ram, offset)
    }

    const fn pattern_source(ram: bool) -> Source {
        if ram {
            Source::Ram
        } else {
            Source::Chr
        }
    }

    // ------------------------------------------------------------------ CPU map

    /// `mapCPU`.
    fn map_cpu(&mut self, memory: &CartridgeMemory, slot: usize, bank: u16, flags: u8) {
        let bank = if self.mxm801 {
            bank & PRG_BANK_MASK_801
        } else {
            bank
        };
        let mut window = Window {
            source: Source::Prg,
            offset: 0,
            writable: false,
        };
        if flags & SOURCE_RAM != 0 {
            window.source = if self.mxm801 {
                Source::RamShort
            } else {
                Source::Ram
            };
            window.writable = true;
        }
        let len = |board: &Self, source| board.source_len(memory, source);
        if flags & GRAPHICS_LATCH != 0 {
            // "Graphics-aperture banks use unsigned offsets without wrap. A bank after the end
            // of the memory does not change the current mapping."
            if flags & SOURCE_RAM == 0 {
                window.source = Source::Chr;
            }
            window.offset = usize::from(bank) * PRG_BANK;
            if window.offset + PRG_BANK > len(self, window.source) {
                return;
            }
        } else {
            let banks = len(self, window.source) / PRG_BANK;
            if banks > 0 {
                // A bank of $8000 or more is a negative 16-bit number, taken as unsigned 32 bits
                // modulo the bank count: $FFFF is the last bank.
                #[allow(clippy::cast_sign_loss, clippy::cast_possible_wrap)]
                let signed = i32::from(bank as i16) as u32;
                window.offset = (signed as usize % banks) * PRG_BANK;
            }
        }
        self.cpu_windows[slot] = window;
    }

    fn map_selected_cpu(&mut self, memory: &CartridgeMemory) {
        let slot = usize::from(self.prg_select);
        if slot == 3 && self.alt_enabled {
            return;
        }
        self.map_cpu(memory, slot, self.prg_banks[slot], self.prg_flags[slot]);
    }

    fn map_alternate_cpu(&mut self, memory: &CartridgeMemory) {
        if self.alt_enabled {
            let flags = if self.alt_ram { SOURCE_RAM } else { 0 };
            self.map_cpu(memory, 3, self.alt_bank, flags);
        } else {
            self.map_cpu(memory, 3, self.prg_banks[3], self.prg_flags[3]);
        }
    }

    /// `cpuReadWindow`: the alternate bank replaces `$C000` while it is on (800 only).
    fn cpu_read_window(&self, slot: usize) -> Window {
        if self.mxm801 || slot != 3 || !self.alt_enabled {
            return self.cpu_windows[slot];
        }
        Window {
            source: if self.alt_ram {
                Source::Ram
            } else {
                Source::Prg
            },
            offset: usize::from(self.alt_bank) * PRG_BANK,
            writable: false,
        }
    }

    /// A CPU read of `$6000-$FFFF`, with the frame boundary on the NMI vector.
    fn read_cpu(&mut self, memory: &CartridgeMemory, address: u16) -> u8 {
        if address == 0xFFFA || address == 0xFFFB {
            self.in_frame = false;
            self.last_address = 0;
            self.repeat_count = 0;
            self.scanline = 0;
            self.irq_pending = false;
            self.irq_line = false;
        }
        let slot = usize::from(address - 0x6000) / PRG_BANK;
        let window = self.cpu_read_window(slot);
        let value = self.read_wrapped(
            memory,
            window.source,
            window.offset + usize::from(address) % PRG_BANK,
            0,
        );
        if self.prg_flags[slot] & GRAPHICS_LATCH != 0 {
            self.read_latch = value;
            return 0;
        }
        value
    }

    fn peek_cpu(&self, memory: &CartridgeMemory, address: u16) -> u8 {
        let slot = usize::from(address - 0x6000) / PRG_BANK;
        if self.prg_flags[slot] & GRAPHICS_LATCH != 0 {
            return 0;
        }
        let window = self.cpu_read_window(slot);
        self.read_wrapped(
            memory,
            window.source,
            window.offset + usize::from(address) % PRG_BANK,
            0,
        )
    }

    fn write_cpu(&mut self, memory: &mut CartridgeMemory, address: u16, value: u8) {
        let window = self.cpu_windows[usize::from(address - 0x6000) / PRG_BANK];
        if window.writable {
            self.write_wrapped(
                memory,
                window,
                window.offset + usize::from(address) % PRG_BANK,
                value,
            );
        }
    }

    // ------------------------------------------------------------------ registers

    /// `writeRegister`, `$4020-$5FFF`.
    #[allow(clippy::too_many_lines)] // One arm per register group, as in the reference.
    fn write_register_value(&mut self, memory: &mut CartridgeMemory, address: u16, value: u8) {
        if self.mxm801 && self.write_bank_801(memory, address, value) {
            return;
        }
        match address & 0xFFF0 {
            0x5000 => {
                if address == 0x5007 {
                    self.stream_cursor = value;
                }
            }
            0x5010 => self.write_cpu_registers(memory, address, value),
            0x5020 => match address {
                0x5020 => self.chr_mode = value & 0x03,
                0x5021 => {
                    self.chr_select = value & 0x0F;
                    self.chr_ram[usize::from(self.chr_select)] = value & SOURCE_RAM != 0;
                }
                0x5022 | 0x5023 => {
                    let slot = self.chr_select;
                    let ram = self.chr_ram[usize::from(slot)];
                    self.write_chr_bank(slot, address == 0x5022, value, ram);
                }
                _ => {}
            },
            0x5030 => match address {
                0x5030 => self.irq_enabled = value & 0x01 != 0,
                0x5031 => self.irq_target = value,
                0x5032 => self.irq_offset = value,
                _ => {}
            },
            0x5040 => {
                match address {
                    0x5040 => self.descriptor_enabled = value & EXTENDED_ENABLE != 0,
                    0x5041 => self.descriptor_selected = value & 0x03,
                    0x5042 => set_bank_byte(
                        &mut self.descriptor_banks[usize::from(self.descriptor_selected)],
                        true,
                        value,
                    ),
                    0x5043 => set_bank_byte(
                        &mut self.descriptor_banks[usize::from(self.descriptor_selected)],
                        false,
                        value,
                    ),
                    _ => {}
                }
                match address {
                    0x5040 => self.attribute_mode = value & 0x03,
                    0x5041 => {
                        let slot = usize::from(self.descriptor_selected);
                        self.descriptor_ram[slot] = value & SOURCE_RAM != 0;
                        self.pattern_ram[slot] = value & PATTERN_RAM != 0;
                    }
                    0x504E => self.manual_scroll = value,
                    0x504F => self.vertical_position = value,
                    _ => {}
                }
            }
            0x5050 => self.write_nametable_registers(memory, address, value),
            0x5080 | 0x5090 => match address {
                0x5080 => {
                    self.wide_banks = value & 0x01 != 0;
                    self.sprite_mode = value & 0x02 != 0;
                }
                0x5081 => {
                    self.second_plane = value & 0x01 != 0;
                    self.sprite_second_plane = value & 0x02 != 0;
                }
                0x5082 => self.read_inhibit = value,
                0x5092 => set_bank_byte(&mut self.write_bank, true, value),
                0x5095 => self.transfer_armed = self.transfer_enabled && value & 0x01 != 0,
                0x5097 => {
                    self.transfer_enabled = value & 0x01 != 0;
                    self.transfer_armed &= self.transfer_enabled;
                }
                0x5098..=0x509B => {
                    self.transfer_target[usize::from(address - 0x5098)] = value;
                    self.transfer_offset = None;
                }
                0x5093 => set_bank_byte(&mut self.write_bank, false, value),
                _ => {}
            },
            0x50C0 => match address {
                0x50C1 => self.copy_source = value & 0x03,
                0x50C2 => self.copy_destination = value & 0x03,
                // The copy unit's pairs put the low byte first.
                0x50C3 | 0x50C4 => set_bank_byte(&mut self.copy_from, address == 0x50C4, value),
                0x50C5 | 0x50C6 => set_bank_byte(&mut self.copy_to, address == 0x50C6, value),
                0x50C7 => self.copy_blocks(memory, value),
                _ => {}
            },
            0x50D0 => match address {
                0x50D0 => self.metatile_enabled = value & 0x01 != 0,
                0x50D1..=0x50D4 => {
                    self.metatile_tables[usize::from(address - 0x50D1)] = value;
                }
                0x50D5 => self.metatile_stride = 8 << (value & 0x03),
                0x50D6 => self.metatile_frame = value,
                _ => {}
            },
            0x50E0 => match address {
                0x50E0 => self.remap_enabled = value & 0x01 != 0,
                0x50E1 => {
                    // "The cursor does not wrap at page ends"; writes past the table are lost.
                    if let Some(byte) = self.remap_table.get_mut(usize::from(self.remap_cursor)) {
                        *byte = value;
                    }
                    self.remap_cursor = self.remap_cursor.wrapping_add(1);
                }
                0x50E2 => {
                    self.remap_page = value & 0x03;
                    if self.mxm801 {
                        self.remap_page &= 0x01;
                    }
                }
                0x50E3 if self.mxm801 => self.remap_offset_801 = value,
                0x50E5 if self.mxm801 => self.remap_nt_flip_801 = value & 0x01 != 0,
                0x50E4 | 0x50E6 if self.mxm801 => self.remap_position_801 = value,
                _ => {}
            },
            _ => {}
        }
    }

    fn write_cpu_registers(&mut self, memory: &CartridgeMemory, address: u16, value: u8) {
        match address {
            0x5010 => self.prg_mode = value & 0x03,
            0x5011 => {
                // The register file changes at once; only a bank byte rebuilds the window.
                self.prg_select = value & 0x03;
                self.prg_flags[usize::from(self.prg_select)] = value & PRG_FLAGS;
            }
            0x5012 | 0x5013 => self.write_prg_bank(memory, address == 0x5012, value),
            0x5014 => {
                let enabled = value & 0x01 != 0;
                if enabled != self.alt_enabled {
                    self.alt_enabled = enabled;
                    self.map_alternate_cpu(memory);
                }
            }
            0x5015 => self.alt_ram = value & SOURCE_RAM != 0,
            0x5016 | 0x5017 => {
                set_bank_byte(&mut self.alt_bank, address == 0x5016, value);
                if self.alt_enabled {
                    self.map_alternate_cpu(memory);
                }
            }
            _ => {}
        }
    }

    fn write_prg_bank(&mut self, memory: &CartridgeMemory, high: bool, value: u8) {
        let slot = usize::from(self.prg_select);
        set_bank_byte(&mut self.prg_banks[slot], high, value);
        self.map_selected_cpu(memory);
    }

    fn write_chr_bank(&mut self, slot: u8, high: bool, value: u8, ram: bool) {
        let slot = usize::from(slot);
        set_bank_byte(&mut self.chr_banks[slot], high, value);
        self.ppu_windows[slot] = Window {
            source: Self::pattern_source(ram),
            offset: usize::from(self.chr_banks[slot]) * CHR_BANK,
            writable: ram,
        };
    }

    fn write_nametable_registers(&mut self, _memory: &CartridgeMemory, address: u16, value: u8) {
        match address {
            0x5050 => {
                self.nt_enabled = value & EXTENDED_ENABLE != 0;
                self.nt_mode = value & 0x03;
                if !self.nt_enabled {
                    // "Empty windows use the ordinary mirrored nametables of the PPU."
                    self.nt_windows = [Window::default(); 4];
                }
            }
            0x5051 => {
                self.nt_selected = value & 0x03;
                self.nt_ram[usize::from(self.nt_selected)] = value & SOURCE_RAM != 0;
            }
            0x5052 | 0x5053 => {
                let slot = usize::from(self.nt_selected);
                set_bank_byte(&mut self.nt_banks[slot], address == 0x5052, value);
                if self.nt_enabled {
                    let ram = self.nt_ram[slot];
                    self.nt_windows[slot] = Window {
                        source: Self::pattern_source(ram),
                        offset: usize::from(self.nt_banks[slot]) * NT_BANK,
                        writable: ram,
                    };
                }
            }
            _ => {}
        }
    }

    /// `writeBank801`: the 801's own bank ports; `true` when the write was one of them.
    fn write_bank_801(&mut self, memory: &CartridgeMemory, address: u16, value: u8) -> bool {
        match address {
            0x5022 => {
                self.prg_select = value & 0x03;
                self.prg_flags[usize::from(self.prg_select)] = value & SOURCE_RAM;
                self.map_selected_cpu(memory);
            }
            0x5020 => self.write_prg_bank(memory, true, value & 0x07),
            0x5010 => self.write_prg_bank(memory, false, value),
            0x5021 => self.chr_select = value & 0x3F,
            0x5011 | 0x5013 => {
                let slot = self.chr_select;
                if slot < 16 {
                    let value = if address == 0x5011 {
                        value & 0x3F
                    } else {
                        value
                    };
                    self.write_chr_bank(slot, address == 0x5011, value, false);
                }
            }
            // "These addresses have no bank-write function on mapper 801."
            0x5012 | 0x5023 => {}
            0x5015 => {
                self.alt_ram = value & SOURCE_RAM != 0;
                if self.alt_enabled {
                    self.map_alternate_cpu(memory);
                }
            }
            0x5016 => self.write_cpu_registers(memory, address, value & 0x01),
            _ => return false,
        }
        true
    }

    /// `copyBlocks`: 8 KiB blocks into WorkRAM at once, a forward byte loop (overlaps repeat).
    fn copy_blocks(&mut self, memory: &mut CartridgeMemory, count: u8) {
        let source = match self.copy_source {
            1 | 3 => Source::Ram,
            2 => Source::Chr,
            _ => Source::Prg,
        };
        let from = usize::from(self.copy_from) * PRG_BANK;
        let to = usize::from(self.copy_to) * PRG_BANK;
        let size = usize::from(count) * PRG_BANK;
        if from + size > self.source_len(memory, source) || to + size > Self::ram_len(memory) {
            return;
        }
        for index in 0..size {
            let byte = self.source_byte(memory, source, from + index);
            self.ram_set(memory, to + index, byte);
        }
    }

    /// `readRegister`, with its side effects when `live`.
    fn read_register(&mut self, address: u16, live: bool) -> Option<u8> {
        let readback = if self.mxm801 {
            READBACK_801
        } else {
            READBACK_800
        };
        if let Some(value) = address
            .checked_sub(0x5000)
            .and_then(|offset| readback.get(usize::from(offset)))
        {
            return Some(*value);
        }
        if let Some(value) = self.read_bank_status(address) {
            return Some(value);
        }
        match address {
            0x5006 => {
                let cursor = self.stream_cursor;
                if live {
                    self.stream_cursor = self.stream_cursor.wrapping_add(1);
                }
                Some(self.stream_value(cursor))
            }
            0x5007 => Some(self.stream_cursor),
            0x501C => Some(self.prg_select | self.prg_flags[usize::from(self.prg_select)]),
            0x5033 => {
                if live {
                    self.irq_pending = false;
                    self.irq_line = false;
                }
                Some(self.irq_phase)
            }
            0x50B0 => Some(self.read_latch),
            // The transfer is done at once: never busy, no error (MX10).
            0x5096 | 0x5098 => Some(0),
            0x50E0 => {
                if live {
                    self.remap_cursor = 0;
                }
                Some(u8::from(self.remap_enabled))
            }
            0x5116 => Some(self.scanline),
            _ => None,
        }
    }

    fn read_bank_status(&self, address: u16) -> Option<u8> {
        if self.mxm801 {
            return match address {
                0x5010 => Some(self.prg_flags[0]),
                0x5011..=0x5013 | 0x5021 => Some(0),
                0x5014..=0x501B => Some(self.prg_bank_record(address)),
                0x5020 => Some(self.prg_banks[0].to_le_bytes()[0]),
                0x5022 => Some(self.prg_banks[0].to_le_bytes()[1]),
                _ => None,
            };
        }
        (0x5010..=0x501B)
            .contains(&address)
            .then(|| self.prg_bank_record(address))
    }

    /// One byte of the four `{flags, bank high, bank low}` records.
    fn prg_bank_record(&self, address: u16) -> u8 {
        let offset = address - 0x5010;
        let slot = usize::from(offset / 3);
        match offset % 3 {
            #[allow(clippy::cast_possible_truncation)] // Slot 0 to 3.
            0 => slot as u8 | self.prg_flags[slot],
            1 => self.prg_banks[slot].to_le_bytes()[1],
            _ => self.prg_banks[slot].to_le_bytes()[0],
        }
    }

    /// The sparse `$5006` snapshot stream; `$FF` where nesgoemu has nothing (MX4).
    fn stream_value(&self, cursor: u8) -> u8 {
        match cursor {
            0x00 => self.prg_mode,
            0x01 => self.prg_select,
            0x02 => {
                let bank = if self.mxm801 {
                    self.prg_banks[0] & PRG_BANK_MASK_801
                } else {
                    self.prg_banks[0]
                };
                bank.to_le_bytes()[1]
            }
            0x03 => self.prg_banks[0].to_le_bytes()[0],
            0x32 => self.descriptor_selected,
            0x33 => self.descriptor_banks[0].to_le_bytes()[1],
            0x34 => self.descriptor_banks[0].to_le_bytes()[0],
            0x50 => u8::from(self.wide_banks),
            0x51 => u8::from(self.sprite_mode),
            0x52 => u8::from(self.second_plane),
            0x53 => u8::from(self.sprite_second_plane) * 0x02,
            _ => 0xFF,
        }
    }

    // ------------------------------------------------------------------ PPU fetches

    /// `observeFetch`: counts the name reads, finds the lines and moves the vertical position.
    fn observe_fetch(&mut self, address: u16) -> bool {
        let name = (0x2000..0x3000).contains(&address) && address & 0x03FF < 0x03C0;
        if name {
            self.name_reads += 1;
            if !self.in_frame && self.frame_start {
                self.frame_start = false;
                self.in_frame = true;
            }
        }
        self.track_repeated(address);
        self.last_address = address;

        if self.name_reads == BACKGROUND_FETCHES
            && u32::from(self.previous_name_reads) != BACKGROUND_FETCHES
        {
            self.vertical_position = self.vertical_position.wrapping_add(1);
            if self.mxm801 {
                self.remap_position_801 = self.remap_position_801.wrapping_add(1);
                if self.vertical_position == NT_HEIGHT_801 {
                    self.vertical_position = 0;
                }
            }
        }
        if self.manual_scroll == 0 && self.scroll_dirty {
            self.vertical_position = self.ppu_registers[5];
            self.scroll_dirty = false;
        }
        #[allow(clippy::cast_possible_truncation)] // nesgoemu's `byte(m.fetch.nameReads)`.
        {
            self.previous_name_reads = self.name_reads as u8;
        }
        name
    }

    /// `trackRepeated`: three identical nametable-space reads end a line.
    fn track_repeated(&mut self, address: u16) {
        if !(0x2000..0x3000).contains(&address) || address != self.last_address {
            self.repeat_count = 0;
            return;
        }
        self.repeat_count = self.repeat_count.saturating_add(1);
        if self.repeat_count <= 1 {
            return;
        }
        self.name_reads = 0;
        if !self.in_frame && !self.frame_start {
            self.frame_start = true;
            self.scanline = 0;
            return;
        }
        self.scanline = self.scanline.wrapping_add(1);
        if self.scanline == self.irq_target {
            self.irq_pending = true;
            if self.irq_enabled {
                self.irq_line = true;
            }
        }
    }

    /// `readVRAM`: the answer of one PPU read.
    fn fetch(&mut self, memory: &CartridgeMemory, raw: u16) -> Answer {
        let mut address = raw;
        let nametable = (0x2000..0x3000).contains(&address);
        // nesgoemu reads the second dummy fetch of each sprite slot (dots 259 + 8k) as an
        // attribute fetch, "so the phase gate keeps the timing that the demo expects". This
        // core's PPU puts a nametable address there, as the 2C02 does (the netlist's two garbage
        // nametable fetches), so the same rewrite is made here: the second of two nametable reads
        // in a row while the sprite phase's name reads are being counted.
        if nametable && self.previous_nametable_read && SPRITE_NAME_READS.contains(&self.name_reads)
        {
            address =
                0x23C0 | (address & 0x0C00) | ((address >> 4) & 0x38) | ((address >> 2) & 0x07);
            self.previous_nametable_read = false;
        } else {
            self.previous_nametable_read = nametable;
        }

        let name = self.observe_fetch(address);

        let mut y = self.vertical_position;
        let mut mapped = address;
        if self.remap_enabled && self.mxm801 {
            (y, mapped) = self.remap_address_801(address, self.remap_position_801);
        } else if self.remap_enabled {
            y = self.remap_table[usize::from(self.remap_page) * 256 + usize::from(y)];
            mapped = (address & 0xFC1F) | (u16::from(y >> 3) << 5);
        }

        if self.read_inhibit != 0 {
            return Answer::Value(0);
        }

        let phase = self.name_reads + FETCH_OFFSET;
        // The line's end resets the count, so it is nearly always below 42: no division then.
        let phase = if self.fast && phase < FETCH_PHASES {
            phase
        } else {
            phase % FETCH_PHASES
        };
        let eligible = phase < BACKGROUND_FETCHES;
        if eligible {
            if let Some(answer) = self.read_background(memory, address, mapped, y, name) {
                return answer;
            }
        }
        if name || !self.sprite_mode {
            return self.mapped_vram(memory, mapped);
        }
        if !self.sprite_second_plane {
            return self.mapped_vram(memory, address);
        }
        let slot = (usize::from(address) / CHR_BANK) & 0x0F;
        Answer::Value(self.read_wrapped(
            memory,
            Self::pattern_source(self.chr_ram[slot]),
            usize::from(self.chr_banks[slot]) * CHR_BANK
                + PATTERN_PAGE
                + (usize::from(address) & (CHR_BANK - 1)),
            0,
        ))
    }

    /// `readBackground`: metatiles first, then descriptors.
    fn read_background(
        &mut self,
        memory: &CartridgeMemory,
        address: u16,
        mapped: u16,
        y: u8,
        name: bool,
    ) -> Option<Answer> {
        if self.metatile_enabled {
            if name {
                self.fetch_metatile(memory, mapped, y & 0x07);
                return Some(Answer::Value(0));
            }
            if self.metatile_left != 0 {
                self.metatile_left -= 1;
                let bytes = [self.metatile_high, self.metatile_low, self.metatile_palette];
                return Some(Answer::Value(bytes[usize::from(self.metatile_left)]));
            }
        }
        if self.descriptor_enabled {
            return self.read_descriptor(memory, address, mapped, y, name);
        }
        None
    }

    fn read_descriptor(
        &mut self,
        memory: &CartridgeMemory,
        address: u16,
        mapped: u16,
        y: u8,
        name: bool,
    ) -> Option<Answer> {
        if name {
            self.descriptor_left = 3;
            self.tile_table = nametable_slot(mapped);
            self.tile_offset = mapped & 0x03FF;
            self.tile_fine_y = y & 0x07;
            let table = usize::from(self.tile_table);
            if self.nt_enabled && self.nt_ram[table] {
                return Some(Answer::Value(self.read_wrapped(
                    memory,
                    Source::Ram,
                    usize::from(self.nt_banks[table]) * NT_BANK + usize::from(self.tile_offset),
                    0,
                )));
            }
            return Some(self.mapped_vram(memory, mapped));
        }
        if self.descriptor_left == 0 {
            return None;
        }
        self.descriptor_left -= 1;
        if self.descriptor_left == 2 && (self.mxm801 || self.attribute_mode != ATTR_PATTERN_ONLY) {
            return Some(Answer::Value(self.fetch_attribute(memory, y)));
        }
        Some(Answer::Value(self.fetch_pattern(memory, address)))
    }

    fn descriptor_offset(&self) -> usize {
        usize::from(self.descriptor_banks[usize::from(self.tile_table)]) * DESCRIPTOR_BANK
            + usize::from(self.tile_offset) * 2
    }

    fn descriptor_byte(&self, memory: &CartridgeMemory, offset: usize) -> u8 {
        let ram = self.descriptor_ram[usize::from(self.tile_table)];
        self.read_wrapped(memory, Self::pattern_source(ram), offset, 0)
    }

    /// `fetchAttribute`: the "8x1 attributes", a palette per pixel row of a tile.
    fn fetch_attribute(&self, memory: &CartridgeMemory, y: u8) -> u8 {
        let mut base = self.descriptor_offset();
        let palette = match self.attribute_mode {
            ATTR_PACKED_ROWS => {
                let y = if self.mxm801 { self.tile_fine_y } else { y };
                let value = self.descriptor_byte(
                    memory,
                    base + DESCRIPTOR_BANK + usize::from((y & 0x07) >> 2),
                );
                (value >> (6 - 2 * (y & 0x03))) & 0x03
            }
            mode => {
                if mode == ATTR_FINE_Y {
                    base += usize::from(self.tile_fine_y) * DESCRIPTOR_BANK;
                }
                let value = self.descriptor_byte(memory, base);
                if self.wide_banks && self.second_plane {
                    (value >> 4) & 0x03
                } else {
                    value >> 6
                }
            }
        };
        let _ = ATTR_TILE;
        repeat_palette(palette)
    }

    fn fetch_pattern(&self, memory: &CartridgeMemory, address: u16) -> u8 {
        let mut base = self.descriptor_offset();
        if self.mxm801 && self.attribute_mode == ATTR_FINE_Y {
            base += usize::from(self.tile_fine_y) * DESCRIPTOR_BANK;
        }
        let descriptor = (u16::from(self.descriptor_byte(memory, base)) << 8)
            | u16::from(self.descriptor_byte(memory, base + 1));
        let address = if self.remap_enabled {
            (address & 0xFFF8) | u16::from(self.tile_fine_y)
        } else {
            address
        };
        let mut bank = descriptor & 0x0FFF;
        if self.mxm801 {
            bank = if self.attribute_mode == ATTR_PATTERN_ONLY {
                bank & 0x00FF
            } else {
                bank & 0x07FF
            };
        }
        let mut offset = usize::from(bank) * PATTERN_PAGE;
        if self.wide_banks {
            offset *= 2;
            if self.second_plane {
                offset += PATTERN_PAGE;
            }
        }
        if self.mxm801 {
            offset &= CHR_ADDRESS_MASK_801;
        }
        let ram = self.pattern_ram[usize::from(self.tile_table)];
        self.read_wrapped(
            memory,
            Self::pattern_source(ram),
            offset + (usize::from(address) & (PATTERN_PAGE - 1)),
            0,
        )
    }

    /// `fetchMetatile`: the three bytes of a metatile row, from the tables in WorkRAM.
    fn fetch_metatile(&mut self, memory: &CartridgeMemory, address: u16, fine_y: u8) {
        const BASES: [usize; 9] = [
            METATILE_TABLE0,
            METATILE_TABLE1,
            METATILE_EXTRA,
            METATILE_EXTRA + METATILE_TABLE,
            METATILE_EXTRA + 2 * METATILE_TABLE,
            METATILE_EXTRA + 3 * METATILE_TABLE,
            METATILE_EXTRA + 4 * METATILE_TABLE,
            METATILE_EXTRA + 5 * METATILE_TABLE,
            METATILE_EXTRA + 6 * METATILE_TABLE,
        ];
        let selector = self.metatile_tables[usize::from(nametable_slot(address))];
        let base = BASES
            .get(usize::from(selector))
            .copied()
            .unwrap_or(METATILE_FALLBACK);
        let offset = usize::from(address & 0x03FF);
        let cell = 2 * ((offset >> 5) * 8 * 32 + usize::from(fine_y) * 32 + (offset & 0x1F));
        let mut id = (u16::from(self.ram_byte(memory, base + cell)) << 8)
            | u16::from(self.ram_byte(memory, base + cell + 1));
        if id & 0xC000 == 0xC000 {
            // One animation indirection; the replacement is final.
            let index = METATILE_ANIMATION
                + 2 * (usize::from(self.metatile_stride) * usize::from(id & 0x3FFF)
                    + usize::from(self.metatile_frame));
            id = (u16::from(self.ram_byte(memory, index)) << 8)
                | u16::from(self.ram_byte(memory, index + 1));
        }
        let mut data = METATILE_PLANES + usize::from(id) * 4;
        let packed = self.ram_byte(memory, METATILE_PALETTES + usize::from(id >> 1));
        let mut shift = if id & 1 != 0 { 2 } else { 6 };
        if self.wide_banks && self.second_plane {
            data += 2;
            shift -= 2;
        }
        self.metatile_low = self.ram_byte(memory, data);
        self.metatile_high = self.ram_byte(memory, data + 1);
        self.metatile_palette = repeat_palette((packed >> shift) & 0x03);
        self.metatile_left = 3;
    }

    /// `remapAddress801`.
    fn remap_address_801(&self, address: u16, position: u8) -> (u8, u16) {
        let index = 2 * (usize::from(self.remap_page) * 256 + usize::from(position));
        let mut row = usize::from(self.remap_table[(index + 1) % REMAP_TABLE])
            + usize::from(self.remap_offset_801);
        let mut table = (row / usize::from(NT_HEIGHT_801)) & 1 != 0;
        table ^= self.remap_table[index % REMAP_TABLE] & 0x01 != 0;
        table ^= self.remap_nt_flip_801;
        if position < REMAP_START_801 {
            row = usize::from(position);
        }
        let mut mapped = address & (0xFC1F & !0x0800);
        if table {
            mapped |= 0x0800;
        }
        let row = row % usize::from(NT_HEIGHT_801);
        #[allow(clippy::cast_possible_truncation)] // Below 240.
        (row as u8, mapped | (((row >> 3) as u16) << 5))
    }

    /// `mappedVRAM`: the byte the windows give, console VRAM for a table without one.
    fn mapped_vram(&self, memory: &CartridgeMemory, address: u16) -> Answer {
        #[allow(clippy::cast_possible_truncation)] // nesgoemu's `byte(address)` open bus.
        let open = address as u8;
        if address < 0x2000 {
            let window = self.ppu_windows[usize::from(address) / CHR_BANK];
            return Answer::Value(self.read_wrapped(
                memory,
                window.source,
                window.offset + usize::from(address) % CHR_BANK,
                open,
            ));
        }
        if address < 0x3F00 {
            let window = self.nt_windows[usize::from(nametable_slot(address))];
            if window.source != Source::None {
                return Answer::Value(self.read_wrapped(
                    memory,
                    window.source,
                    window.offset + usize::from(address) % NT_BANK,
                    open,
                ));
            }
            return Answer::Ciram(Self::ciram_offset(address));
        }
        Answer::Value(open)
    }

    /// The four-screen CIRAM offset of a nametable address (both MXM-1 headers are four-screen).
    const fn ciram_offset(address: u16) -> u16 {
        address & 0x0FFF
    }

    fn resolve(answer: Answer, vram: &[u8]) -> u8 {
        match answer {
            Answer::Value(value) => value,
            Answer::Ciram(offset) => vram.get(usize::from(offset)).copied().unwrap_or(0),
            Answer::None => 0,
        }
    }

    /// The answer of the read of `address` the PPU announced, if it was that read.
    fn answer_for(&self, address: u16) -> Option<Answer> {
        (self.answer != Answer::None && self.answer_address == address & 0x3FFF)
            .then_some(self.answer)
    }

    // ------------------------------------------------------------------ PPU writes

    // ------------------------------------------------------------------ tile capture

    /// The eight pixel rows of the background tile whose nametable byte is at `address`, as
    /// [`Mxm::read_background`] draws them on the lines of that tile, without moving any of the
    /// fetch state (lot WAG-FORMERDAWN). The fetch takes the row from its own line count
    /// (`vertical_position`), which follows the PPU's fine y while no remap is on: the rows are
    /// those of fine y 0 to 7. `None` with the remap on, or neither mode: the capture's own read.
    ///
    /// `lap` is the number of 512-pixel planes the tile's column is past the plane the PPU
    /// reads (the widescreen's margins may reach past the two nametables across). The
    /// descriptors' nametables are windows on a world held in memory, a page a screen and the
    /// screens at a constant step (Former Dawn keeps its world in CHR-ROM, the windows moved
    /// as the camera crosses screens): a tile one lap off reads the screen past the other
    /// table, its window's page and descriptor bank stepped on twice the distance between the
    /// two tables across, as the game would set them. Metatiles have no such windows: blank
    /// off the plane.
    fn background_rows(
        &self,
        memory: &CartridgeMemory,
        address: u16,
        tile: u8,
        lap: i32,
        pattern_table: u16,
    ) -> Option<[[u8; 3]; 8]> {
        if self.remap_enabled || self.read_inhibit != 0 {
            return None;
        }
        let mut rows = [[0u8; 3]; 8];
        if self.metatile_enabled {
            if lap != 0 {
                return Some(rows);
            }
            for (fine_y, row) in (0u8..).zip(rows.iter_mut()) {
                *row = self.metatile_row(memory, address, fine_y);
            }
            return Some(rows);
        }
        if !self.descriptor_enabled {
            return None;
        }
        let table = nametable_slot(address);
        let other = table ^ 1;
        let offset = address & 0x03FF;
        let step = |banks: &[u16; 4]| -> usize {
            let here = i64::from(banks[usize::from(table)]);
            let page = if lap == 0 {
                here
            } else {
                here + 2 * (i64::from(banks[usize::from(other)]) - here)
            };
            usize::try_from(page.max(0)).unwrap_or(0)
        };
        let descriptors =
            step(&self.descriptor_banks) * DESCRIPTOR_BANK + usize::from(offset) * 2;
        let tile = if lap == 0 {
            tile
        } else {
            let window = self.nt_windows[usize::from(table)];
            if window.source == Source::None {
                return Some(rows);
            }
            self.read_wrapped(
                memory,
                window.source,
                step(&self.nt_banks) * NT_BANK + usize::from(offset),
                0,
            )
        };
        let pattern = pattern_table | (u16::from(tile) << 4);
        for (fine_y, row) in (0u8..).zip(rows.iter_mut()) {
            let palette = if self.attribute_mode == ATTR_PATTERN_ONLY {
                0xFF
            } else {
                self.row_palette(memory, table, descriptors, fine_y) & 0x03
            };
            let low = self.row_pattern(memory, table, descriptors, pattern | u16::from(fine_y));
            let high =
                self.row_pattern(memory, table, descriptors, pattern | 8 | u16::from(fine_y));
            *row = [low, high, palette];
        }
        Some(rows)
    }

    /// [`Mxm::fetch_metatile`]'s row, its two planes and palette, the state untouched.
    fn metatile_row(&self, memory: &CartridgeMemory, address: u16, fine_y: u8) -> [u8; 3] {
        const BASES: [usize; 9] = [
            METATILE_TABLE0,
            METATILE_TABLE1,
            METATILE_EXTRA,
            METATILE_EXTRA + METATILE_TABLE,
            METATILE_EXTRA + 2 * METATILE_TABLE,
            METATILE_EXTRA + 3 * METATILE_TABLE,
            METATILE_EXTRA + 4 * METATILE_TABLE,
            METATILE_EXTRA + 5 * METATILE_TABLE,
            METATILE_EXTRA + 6 * METATILE_TABLE,
        ];
        let selector = self.metatile_tables[usize::from(nametable_slot(address))];
        let base = BASES
            .get(usize::from(selector))
            .copied()
            .unwrap_or(METATILE_FALLBACK);
        let offset = usize::from(address & 0x03FF);
        let cell = 2 * ((offset >> 5) * 8 * 32 + usize::from(fine_y) * 32 + (offset & 0x1F));
        let mut id = (u16::from(self.ram_byte(memory, base + cell)) << 8)
            | u16::from(self.ram_byte(memory, base + cell + 1));
        if id & 0xC000 == 0xC000 {
            let index = METATILE_ANIMATION
                + 2 * (usize::from(self.metatile_stride) * usize::from(id & 0x3FFF)
                    + usize::from(self.metatile_frame));
            id = (u16::from(self.ram_byte(memory, index)) << 8)
                | u16::from(self.ram_byte(memory, index + 1));
        }
        let mut data = METATILE_PLANES + usize::from(id) * 4;
        let packed = self.ram_byte(memory, METATILE_PALETTES + usize::from(id >> 1));
        let mut shift = if id & 1 != 0 { 2 } else { 6 };
        if self.wide_banks && self.second_plane {
            data += 2;
            shift -= 2;
        }
        [
            self.ram_byte(memory, data),
            self.ram_byte(memory, data + 1),
            (packed >> shift) & 0x03,
        ]
    }

    /// [`Mxm::fetch_attribute`] for the tile whose descriptor is at `descriptors` (its table
    /// `table`) and pixel row `fine_y`.
    fn row_palette(&self, memory: &CartridgeMemory, table: u8, descriptors: usize, fine_y: u8) -> u8 {
        let mut base = descriptors;
        let ram = self.descriptor_ram[usize::from(table)];
        let byte = |at: usize| self.read_wrapped(memory, Self::pattern_source(ram), at, 0);
        match self.attribute_mode {
            ATTR_PACKED_ROWS => {
                let value = byte(base + DESCRIPTOR_BANK + usize::from((fine_y & 0x07) >> 2));
                (value >> (6 - 2 * (fine_y & 0x03))) & 0x03
            }
            mode => {
                if mode == ATTR_FINE_Y {
                    base += usize::from(fine_y) * DESCRIPTOR_BANK;
                }
                let value = byte(base);
                if self.wide_banks && self.second_plane {
                    (value >> 4) & 0x03
                } else {
                    value >> 6
                }
            }
        }
    }

    /// [`Mxm::fetch_pattern`] for the tile whose descriptor is at `descriptors` (its table
    /// `table`) and the pattern address `address`.
    fn row_pattern(&self, memory: &CartridgeMemory, table: u8, descriptors: usize, address: u16) -> u8 {
        let base = descriptors;
        let ram = self.descriptor_ram[usize::from(table)];
        let byte = |at: usize| self.read_wrapped(memory, Self::pattern_source(ram), at, 0);
        let descriptor = (u16::from(byte(base)) << 8) | u16::from(byte(base + 1));
        let mut offset = usize::from(descriptor & 0x0FFF) * PATTERN_PAGE;
        if self.wide_banks {
            offset *= 2;
            if self.second_plane {
                offset += PATTERN_PAGE;
            }
        }
        self.read_wrapped(
            memory,
            Self::pattern_source(self.pattern_ram[usize::from(table)]),
            offset + (usize::from(address) & (PATTERN_PAGE - 1)),
            0,
        )
    }

    /// `writeVRAM` in extended-nametable mode: every PPU write goes to WorkRAM, the raw address
    /// the low 16 bits of the destination.
    fn upload(&mut self, memory: &mut CartridgeMemory, address: u16, value: u8) {
        let offset = (usize::from(self.write_bank) << 16) | usize::from(address);
        if offset < Self::ram_len(memory) {
            self.ram_set(memory, offset, value);
        }
    }
}

impl Mapper for Mxm {
    fn mapper_number(&self) -> i32 {
        if self.mxm801 {
            801
        } else {
            800
        }
    }

    fn banks(&self) -> Option<&BankWindows> {
        None
    }

    fn banks_mut(&mut self) -> Option<&mut BankWindows> {
        None
    }

    #[allow(clippy::too_many_lines)] // Every register, in declaration order.
    fn save_registers(&self, writer: &mut StateWriter) {
        for word in self
            .prg_banks
            .iter()
            .chain(&self.chr_banks)
            .chain(&self.descriptor_banks)
            .chain(&self.nt_banks)
            .chain([
                &self.alt_bank,
                &self.write_bank,
                &self.copy_from,
                &self.copy_to,
                &self.remap_cursor,
                &self.tile_offset,
                &self.last_address,
                &self.answer_address,
            ])
        {
            writer.write_u16(*word);
        }
        writer.write_raw(&self.prg_flags);
        writer.write_raw(&self.metatile_tables);
        writer.write_raw(&self.ppu_registers);
        for flags in [
            &self.chr_ram[..],
            &self.descriptor_ram[..],
            &self.pattern_ram[..],
            &self.nt_ram[..],
        ] {
            for flag in flags {
                writer.write_bool(*flag);
            }
        }
        for byte in [
            self.prg_mode,
            self.prg_select,
            self.read_latch,
            self.chr_mode,
            self.chr_select,
            self.irq_offset,
            self.irq_phase,
            self.irq_target,
            self.scanline,
            self.attribute_mode,
            self.descriptor_selected,
            self.nt_selected,
            self.nt_mode,
            self.read_inhibit,
            self.copy_destination,
            self.copy_source,
            self.metatile_frame,
            self.metatile_stride,
            self.remap_page,
            self.remap_offset_801,
            self.remap_position_801,
            self.stream_cursor,
            self.manual_scroll,
            self.vertical_position,
            self.previous_name_reads,
            self.repeat_count,
            self.metatile_left,
            self.metatile_high,
            self.metatile_low,
            self.metatile_palette,
            self.descriptor_left,
            self.tile_fine_y,
            self.tile_table,
        ] {
            writer.write_u8(byte);
        }
        for flag in [
            self.alt_enabled,
            self.alt_ram,
            self.irq_enabled,
            self.irq_pending,
            self.irq_line,
            self.previous_pending,
            self.descriptor_enabled,
            self.nt_enabled,
            self.second_plane,
            self.sprite_mode,
            self.sprite_second_plane,
            self.wide_banks,
            self.metatile_enabled,
            self.remap_enabled,
            self.remap_nt_flip_801,
            self.scroll_dirty,
            self.frame_start,
            self.in_frame,
            self.previous_nametable_read,
        ] {
            writer.write_bool(flag);
        }
        writer.write_u32(self.name_reads);
        for window in self
            .cpu_windows
            .iter()
            .chain(&self.nt_windows)
            .chain(&self.ppu_windows)
        {
            writer.write_u8(window.source as u8);
            writer.write_usize(window.offset);
            writer.write_bool(window.writable);
        }
        match self.answer {
            Answer::None => writer.write_u8(0),
            Answer::Value(value) => {
                writer.write_u8(1);
                writer.write_u16(u16::from(value));
            }
            Answer::Ciram(offset) => {
                writer.write_u8(2);
                writer.write_u16(offset);
            }
        }
        writer.write_raw(&self.remap_table[..]);
        writer.write_raw(&self.extra_ram[..]);
        writer.write_bool(self.transfer_enabled);
        writer.write_bool(self.transfer_armed);
        writer.write_raw(&self.transfer_target);
        writer.write_u64(
            self.transfer_offset
                .map_or(u64::MAX, |offset| offset as u64),
        );
        writer.write_blob(&self.chr_extension);
        self.audio.save_state(writer);
    }

    #[allow(clippy::too_many_lines)] // The mirror of `save_registers`.
    fn load_registers(&mut self, reader: &mut StateReader) -> Result<(), InvalidState> {
        let mut next = self.clone();
        for word in next
            .prg_banks
            .iter_mut()
            .chain(next.chr_banks.iter_mut())
            .chain(next.descriptor_banks.iter_mut())
            .chain(next.nt_banks.iter_mut())
            .chain([
                &mut next.alt_bank,
                &mut next.write_bank,
                &mut next.copy_from,
                &mut next.copy_to,
                &mut next.remap_cursor,
                &mut next.tile_offset,
                &mut next.last_address,
                &mut next.answer_address,
            ])
        {
            *word = reader.read_u16()?;
        }
        reader.read_into(&mut next.prg_flags)?;
        reader.read_into(&mut next.metatile_tables)?;
        reader.read_into(&mut next.ppu_registers)?;
        for flags in [
            &mut next.chr_ram[..],
            &mut next.descriptor_ram[..],
            &mut next.pattern_ram[..],
            &mut next.nt_ram[..],
        ] {
            for flag in flags {
                *flag = reader.read_bool()?;
            }
        }
        for byte in [
            &mut next.prg_mode,
            &mut next.prg_select,
            &mut next.read_latch,
            &mut next.chr_mode,
            &mut next.chr_select,
            &mut next.irq_offset,
            &mut next.irq_phase,
            &mut next.irq_target,
            &mut next.scanline,
            &mut next.attribute_mode,
            &mut next.descriptor_selected,
            &mut next.nt_selected,
            &mut next.nt_mode,
            &mut next.read_inhibit,
            &mut next.copy_destination,
            &mut next.copy_source,
            &mut next.metatile_frame,
            &mut next.metatile_stride,
            &mut next.remap_page,
            &mut next.remap_offset_801,
            &mut next.remap_position_801,
            &mut next.stream_cursor,
            &mut next.manual_scroll,
            &mut next.vertical_position,
            &mut next.previous_name_reads,
            &mut next.repeat_count,
            &mut next.metatile_left,
            &mut next.metatile_high,
            &mut next.metatile_low,
            &mut next.metatile_palette,
            &mut next.descriptor_left,
            &mut next.tile_fine_y,
            &mut next.tile_table,
        ] {
            *byte = reader.read_u8()?;
        }
        for flag in [
            &mut next.alt_enabled,
            &mut next.alt_ram,
            &mut next.irq_enabled,
            &mut next.irq_pending,
            &mut next.irq_line,
            &mut next.previous_pending,
            &mut next.descriptor_enabled,
            &mut next.nt_enabled,
            &mut next.second_plane,
            &mut next.sprite_mode,
            &mut next.sprite_second_plane,
            &mut next.wide_banks,
            &mut next.metatile_enabled,
            &mut next.remap_enabled,
            &mut next.remap_nt_flip_801,
            &mut next.scroll_dirty,
            &mut next.frame_start,
            &mut next.in_frame,
            &mut next.previous_nametable_read,
        ] {
            *flag = reader.read_bool()?;
        }
        next.name_reads = reader.read_u32()?;
        for window in next
            .cpu_windows
            .iter_mut()
            .chain(next.nt_windows.iter_mut())
            .chain(next.ppu_windows.iter_mut())
        {
            window.source = match reader.read_u8()? {
                0 => Source::None,
                1 => Source::Prg,
                2 => Source::Chr,
                3 => Source::Ram,
                4 => Source::RamShort,
                _ => {
                    return Err(InvalidState::corrupt(
                        "MXM-1: unknown window or answer kind".to_string(),
                    ))
                }
            };
            window.offset = reader.read_usize()?;
            window.writable = reader.read_bool()?;
        }
        next.answer = match reader.read_u8()? {
            0 => Answer::None,
            1 => Answer::Value(reader.read_u16()?.to_le_bytes()[0]),
            2 => Answer::Ciram(reader.read_u16()? & 0x0FFF),
            _ => {
                return Err(InvalidState::corrupt(
                    "MXM-1: unknown window or answer kind".to_string(),
                ))
            }
        };
        reader.read_into(&mut next.remap_table[..])?;
        reader.read_into(&mut next.extra_ram[..])?;
        next.transfer_enabled = reader.read_bool()?;
        next.transfer_armed = reader.read_bool()?;
        reader.read_into(&mut next.transfer_target)?;
        let offset = reader.read_u64()?;
        next.transfer_offset =
            (offset != u64::MAX).then(|| usize::try_from(offset).unwrap_or(usize::MAX));
        next.chr_extension = reader.read_blob()?;
        next.audio.load_state(reader)?;
        if next.chr_extension.len() > CHR_EXTENSION_MAX {
            return Err(InvalidState::corrupt(
                "MXM-1: CHR extension too large".to_string(),
            ));
        }
        if next.prg_select > 3 || next.chr_select > 0x3F || next.tile_table > 3 {
            return Err(InvalidState::corrupt(
                "MXM-1: register out of range".to_string(),
            ));
        }
        *self = next;
        Ok(())
    }

    fn reset(&mut self, memory: &mut CartridgeMemory) {
        self.reset_registers(memory);
    }

    fn irq_asserted(&self) -> bool {
        self.irq_line
    }

    /// The scanline IRQ follows the PPU's fetches. On the reference path no bound is given
    /// (`IrqBoard` answers `None` for every board it holds), so the PPU runs in step with the CPU.
    ///
    /// Lot MXM-FAST, `MxmKind`'s path alone: what the CPU side sees of the fetches — the IRQ
    /// line, `irq_pending` which [`Mapper::on_cpu_cycle`] reads every cycle, and the registers
    /// the bus catches the PPU up for (`BoardKind::SYNC_CART_READS`) — only moves at the line end
    /// that brings the scanline counter to `irq_target`. Line ends come at least 340 dots apart
    /// (three identical nametable reads, dots 337 to 340), so the ones before that one leave the
    /// CPU's view as it is. The read inhibit, counted down by the CPU and read by every fetch,
    /// keeps the PPU in step while it runs. A frame start puts the counter back to 0 without a
    /// test, which can only bring the risky line end nearer: counted from 0 then.
    fn ppu_irq_horizon(&self) -> Option<i64> {
        if !self.fast {
            return None;
        }
        if self.read_inhibit != 0 {
            return Some(0);
        }
        let mut safe = self.irq_target.wrapping_sub(self.scanline.wrapping_add(1));
        if !self.in_frame {
            safe = safe.min(self.irq_target.wrapping_sub(1));
        }
        Some((i64::from(safe) * 340 - 16).max(0))
    }

    /// `ClockCPU`: the IRQ-entry phase, the read inhibit and the sound chip.
    fn on_cpu_cycle(&mut self, memory: &mut CartridgeMemory) {
        self.audio.step_cpu_cycle(memory.rom().prg_rom());
        self.irq_phase = (self.irq_phase + 1) & 0x0F;
        if self.irq_pending && !self.previous_pending {
            self.irq_phase = 3;
        }
        self.previous_pending = self.irq_pending;
        self.read_inhibit = self.read_inhibit.saturating_sub(1);
    }

    fn display_phase(&self) -> Option<bool> {
        // Former Dawn flips the sprites' second plane every frame, its two halves.
        Some(self.sprite_second_plane)
    }

    /// `M` of REQ-CORE-073: the chip's output, which MesenMXM adds to its APU mix at unit
    /// gain, in this mixer's units (MX16). **Bipolar**, unlike every other board's `M`: the chip
    /// mixes signed samples about zero, so a silent chip is exactly 0 and the lower clip is
    /// the only one that can bind, as for the others.
    fn expansion_audio_output(&self) -> Option<i32> {
        Some(self.audio.level())
    }

    fn prg_ram_enabled(&self) -> bool {
        false
    }

    fn takes_file_stream(&self) -> bool {
        self.transfer_armed
    }

    /// One block of the N8 build's world transfer. **The destination is a guess** (MX10): the
    /// CHR memory at `$509A << 16 | $5099 << 8 | $5098`, the blocks one after another, the part
    /// above the CHR-ROM kept by the board.
    fn file_stream(&mut self, memory: &mut CartridgeMemory, _position: u64, data: &[u8]) {
        self.transfer_armed = false;
        let [low, middle, high, _] = self.transfer_target;
        let start = *self.transfer_offset.get_or_insert(
            (usize::from(high) << 16) | (usize::from(middle) << 8) | usize::from(low),
        );
        self.transfer_offset = Some(start + data.len());
        let rom = memory.rom().chr_rom().len();
        let Some(first) = start.checked_sub(rom) else {
            return;
        };
        let end = (first + data.len()).min(CHR_EXTENSION_MAX);
        if end <= first {
            return;
        }
        if self.chr_extension.len() < end {
            self.chr_extension.resize(end, 0);
        }
        self.chr_extension[first..end].copy_from_slice(&data[..end - first]);
    }

    fn rom_windows(&self, _memory: &CartridgeMemory) -> [usize; 4] {
        [NO_ROM_WINDOW; 4]
    }

    fn cpu_read_override(&mut self, memory: &CartridgeMemory, address: u16) -> Option<Option<u8>> {
        match address {
            0x5000..=0x5FFF => Some(self.read_register(address, true)),
            0x6000..=0xFFFF => Some(Some(self.read_cpu(memory, address))),
            _ => None,
        }
    }

    fn cpu_peek_override(&self, memory: &CartridgeMemory, address: u16) -> Option<Option<u8>> {
        match address {
            0x5000..=0x5FFF => {
                let mut copy = self.clone();
                Some(copy.read_register(address, false))
            }
            0x6000..=0xFFFF => Some(Some(self.peek_cpu(memory, address))),
            _ => None,
        }
    }

    fn intercept_cpu_write(
        &mut self,
        memory: &mut CartridgeMemory,
        address: u16,
        value: u8,
    ) -> bool {
        match address {
            0x4200..=0x42FF | 0x5120..=0x5125 => self.audio.write(address, value),
            0x5000..=0x5FFF => self.write_register_value(memory, address, value),
            0x6000..=0xFFFF => self.write_cpu(memory, address, value),
            _ => return false,
        }
        true
    }

    /// `ObservePPURegisterWrite`: the `$2000-$2006` writes, `$2005`'s for the vertical position.
    /// The bus hands the register number, so its mirrors count too (nesgoemu ignores them, MX8).
    fn snoop_cpu_bus_write(&mut self, address: u16, value: u8) {
        if (0x2000..=0x2006).contains(&address) {
            self.ppu_registers[usize::from(address & 0x07)] = value;
            if address == 0x2005 {
                self.scroll_dirty = true;
            }
        }
    }

    fn on_ppu_address_bus(&mut self, memory: &mut CartridgeMemory, address: u16, _clock: i64) {
        let address = address & 0x3FFF;
        if address >= 0x3F00 {
            self.answer = Answer::None;
            return;
        }
        self.answer = self.fetch(memory, address);
        self.answer_address = address;
    }

    fn nametable_page(&self, _table: i32) -> i32 {
        Cartridge::SERVED_BY_CARTRIDGE
    }

    /// Lot WAG-FORMERDAWN: the tile capture (the widescreen's margins, the 3D tiles) reads the
    /// metatiles and descriptors through [`Mapper::captured_background_rows`].
    fn substitutes_background_tiles(&self) -> bool {
        !self.mxm801 && (self.metatile_enabled || self.descriptor_enabled)
    }

    fn gives_background_rows(&self) -> bool {
        self.substitutes_background_tiles() && !self.remap_enabled && self.read_inhibit == 0
    }

    fn captured_background_rows(
        &self,
        memory: &CartridgeMemory,
        address: u16,
        tile: u8,
        lap: i32,
        pattern_table: u16,
    ) -> Option<[[u8; 3]; 8]> {
        self.background_rows(memory, address & 0x3FFF, tile, lap, pattern_table)
    }

    fn read_nametable(&self, memory: &CartridgeMemory, address: u16) -> u8 {
        let address = address & 0x3FFF;
        match self.answer_for(address) {
            Some(Answer::Value(value)) => value,
            _ => match self.mapped_vram(memory, address) {
                Answer::Value(value) => value,
                _ => 0,
            },
        }
    }

    fn read_nametable_from_vram(&self, memory: &CartridgeMemory, address: u16, vram: &[u8]) -> u8 {
        let address = address & 0x3FFF;
        let answer = self
            .answer_for(address)
            .unwrap_or_else(|| self.mapped_vram(memory, address));
        Self::resolve(answer, vram)
    }

    /// Console VRAM takes the write unless the extended nametables send every PPU write to
    /// WorkRAM.
    fn nametable_write_offset(&self, address: u16) -> Option<usize> {
        (!self.nt_enabled).then(|| usize::from(Self::ciram_offset(address)))
    }

    fn write_nametable(&mut self, memory: &mut CartridgeMemory, address: u16, value: u8) {
        if self.nt_enabled {
            self.upload(memory, address & 0x3FFF, value);
        }
    }

    fn chr_view<'m>(&self, _memory: &'m CartridgeMemory) -> Option<ChrView<'m>> {
        None
    }

    fn chr_peek_view<'m>(&self, _memory: &'m CartridgeMemory) -> Option<ChrView<'m>> {
        None
    }

    fn ppu_peek(&self, memory: &CartridgeMemory, address: u16, _fetch: ChrFetch) -> u8 {
        let address = address & 0x3FFF;
        match self.answer_for(address) {
            Some(Answer::Value(value)) => value,
            _ => match self.mapped_vram(memory, address) {
                Answer::Value(value) => value,
                _ => 0,
            },
        }
    }

    fn ppu_write(&mut self, memory: &mut CartridgeMemory, address: u16, value: u8) {
        let address = address & 0x1FFF;
        if self.nt_enabled {
            self.upload(memory, address, value);
            return;
        }
        let window = self.ppu_windows[usize::from(address) / CHR_BANK];
        if window.writable {
            self.write_wrapped(
                memory,
                window,
                window.offset + usize::from(address) % CHR_BANK,
                value,
            );
        }
    }
}

#[cfg(test)]
#[path = "mxm_tests.rs"]
mod tests;
