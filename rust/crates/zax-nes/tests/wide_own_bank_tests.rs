//! The widescreen extension's second sprite page with an own CHR bank per sprite (lot
//! WAG-CORECHR): a sprite whose flags (`$5401 + 4n`) have bit 1 takes its patterns from the
//! 1 KiB CHR bank at `$5402 + 4n` (low) and `$5403 + 4n` (high), read straight from the
//! cartridge's CHR, whatever banks the game's mapper shows; without the bit nothing changes.
//!
//! The ROM is built here: an MMC3 (or an NROM with CHR-RAM) whose program unlocks the extension,
//! turns the second page on, puts one sprite on it as the configuration bytes at `$E400` say,
//! counts the MMC3's scanline IRQs and stamps each with the CPU cycle count (`$5021`/`$5022`).
//! Every 1 KiB CHR-ROM bank holds its own number in the low plane of each pattern and the
//! pattern's number in the bank in the high plane, so a record says where it was read from.

#![allow(clippy::unwrap_used, clippy::cast_possible_truncation)]

use zax_nes::{NesCore, TileRecord};

/// Bytes of the configuration at `$E400`.
const FLAGS: usize = 0;
const BANK_LOW: usize = 1;
const BANK_HIGH: usize = 2;
const CONTROL: usize = 3;
const TILE: usize = 4;
const LAYOUT: usize = 5;
const ATTRIBUTE: usize = 6;
const MID_DMA: usize = 7;

/// PPUCTRL: NMI, sprites at $1000 (8 x 8), and 8 x 16.
const CTRL_8X8: u8 = 0x88;
const CTRL_8X16: u8 = 0xA8;

const OWN: u8 = 0x02;

#[derive(Clone, Copy)]
struct Config {
    flags: u8,
    bank: u16,
    control: u8,
    tile: u8,
    layout: u8,
    attribute: u8,
    chr_ram: bool,
    /// A second own-bank sprite at the top (y 8, bank `bank`), and an OAM DMA during the
    /// picture, from the frame's first IRQ, after its bank was changed to `bank + 1`.
    mid_dma: bool,
    nmi_flags1: Option<u8>,
    irq_flags1: Option<u8>,
    nmi_flags0: Option<u8>,
    irq_flags0: Option<u8>,
}

impl Config {
    const fn new() -> Self {
        Self {
            flags: 0,
            bank: 0,
            control: CTRL_8X8,
            tile: 0x47,
            layout: 0x04,
            attribute: 0,
            chr_ram: false,
            mid_dma: false,
            nmi_flags1: None,
            irq_flags1: None,
            nmi_flags0: None,
            irq_flags0: None,
        }
    }
}

/// A tiny assembler: the program's bytes from `$E000`.
struct Program(Vec<u8>);

impl Program {
    fn here(&self) -> u16 {
        0xE000 + self.0.len() as u16
    }
    fn bytes(&mut self, bytes: &[u8]) {
        self.0.extend_from_slice(bytes);
    }
    fn abs(&mut self, opcode: u8, address: u16) {
        self.bytes(&[opcode, address as u8, (address >> 8) as u8]);
    }
    fn lda_i(&mut self, value: u8) {
        self.bytes(&[0xA9, value]);
    }
    fn lda(&mut self, address: u16) {
        self.abs(0xAD, address);
    }
    fn sta(&mut self, address: u16) {
        self.abs(0x8D, address);
    }
    fn store(&mut self, address: u16, value: u8) {
        self.lda_i(value);
        self.sta(address);
    }
    /// A branch forward, its offset filled by [`Self::land`].
    fn branch(&mut self, opcode: u8) -> usize {
        self.bytes(&[opcode, 0]);
        self.0.len()
    }
    fn land(&mut self, after_branch: usize) {
        self.0[after_branch - 1] = (self.0.len() - after_branch) as u8;
    }
}

const CFG: u16 = 0xE400;

#[allow(clippy::too_many_lines)] // One program, written out in order.
fn image(config: Config) -> Vec<u8> {
    let mut p = Program(Vec::new());
    // Reset.
    p.bytes(&[0x78, 0xD8, 0xA2, 0xFF, 0x9A]);
    p.store(0x4017, 0x40); // no APU frame IRQ: the MMC3's alone
    p.store(0x4010, 0x00);
    for _ in 0..2 {
        p.bytes(&[0xAD, 0x02, 0x20, 0x10, 0xFB]); // wait for a vblank
    }
    for byte in *b"WIDE" {
        p.store(0x5000, byte);
    }
    p.store(0x5003, 0x40);
    p.lda(CFG + LAYOUT as u16);
    p.sta(0x5007);
    // Both sprite pages hidden ($F8), then sprite 0 of the second page.
    p.bytes(&[0xA2, 0x00, 0xA9, 0xF8]);
    p.bytes(&[0x9D, 0x00, 0x53, 0x9D, 0x00, 0x02, 0xE8, 0xD0, 0xF7]);
    p.store(0x5300, 0x40);
    p.lda(CFG + TILE as u16);
    p.sta(0x5301);
    p.lda(CFG + ATTRIBUTE as u16);
    p.sta(0x5302);
    p.store(0x5303, 0x70);
    p.store(0x5400, 0x00);
    p.lda(CFG + FLAGS as u16);
    p.sta(0x5401);
    p.lda(CFG + BANK_LOW as u16);
    p.sta(0x5402);
    p.lda(CFG + BANK_HIGH as u16);
    p.sta(0x5403);
    // With MID_DMA, sprite 1 of the second page at the top, its own bank the same.
    p.lda(CFG + MID_DMA as u16);
    let no_second = p.branch(0xF0); // BEQ
    p.store(0x5304, 0x08);
    p.lda(CFG + TILE as u16);
    p.sta(0x5305);
    p.store(0x5306, 0x00);
    p.store(0x5307, 0x80);
    p.store(0x5404, 0x00);
    p.lda(CFG + FLAGS as u16);
    p.sta(0x5405);
    p.lda(CFG + BANK_LOW as u16);
    p.sta(0x5406);
    p.lda(CFG + BANK_HIGH as u16);
    p.sta(0x5407);
    p.land(no_second);
    // A console sprite (its fetches at $1000 clock the MMC3's counter).
    p.store(0x0200, 0x20);
    p.store(0x0201, 0x05);
    p.store(0x0202, 0x00);
    p.store(0x0203, 0x30);
    // MMC3: 2 KiB banks 0 and 2 at $0000, 1 KiB banks 8-11 at $1000.
    for (register, bank) in [(0u8, 0u8), (1, 2), (2, 8), (3, 9), (4, 10), (5, 11)] {
        p.store(0x8000, register);
        p.store(0x8001, bank);
    }
    // CHR-RAM: pattern 3 of 1 KiB bank 5 ($1430) gets 16, 15, ..., 1 (ignored by CHR-ROM).
    p.store(0x2006, 0x14);
    p.store(0x2006, 0x30);
    p.bytes(&[0xA2, 0x10, 0x8A, 0x8D, 0x07, 0x20, 0xCA, 0xD0, 0xF9]);
    // The scanline IRQ every 33 lines.
    p.lda_i(0x20);
    p.sta(0xC000);
    p.sta(0xC001);
    p.sta(0xE001);
    p.store(0x0010, 0);
    p.store(0x0011, 0);
    p.bytes(&[0x58]);
    p.lda(CFG + CONTROL as u16);
    p.sta(0x2000);
    p.store(0x2001, 0x18);
    let spin = p.here();
    p.abs(0x4C, spin);
    // NMI: the OAM DMA (which latches the second page), the scroll.
    let nmi = p.here();
    p.bytes(&[0x48]);
    p.store(0x0012, 0); // the frame's first IRQ is still to come
    p.lda(CFG + BANK_LOW as u16);
    p.sta(0x5406); // sprite 1's bank back for this DMA
    p.lda(CFG + 8);
    p.sta(0x5405);
    p.lda(CFG + 10);
    p.sta(0x5401);
    p.sta(0xC001); // the scanline counter restarts with the frame: its IRQs at fixed lines
    p.store(0x2003, 0);
    p.store(0x4014, 2);
    p.lda_i(0);
    p.sta(0x2005);
    p.sta(0x2005);
    p.lda(CFG + CONTROL as u16);
    p.sta(0x2000);
    p.abs(0xEE, 0x0011);
    p.bytes(&[0x68, 0x40]);
    // IRQ: acknowledge, stamp the CPU cycle count.
    let irq = p.here();
    p.bytes(&[0x48, 0x8A, 0x48]);
    p.sta(0xE000);
    p.sta(0xE001);
    p.bytes(&[0xA6, 0x10]);
    p.lda(0x5021);
    p.bytes(&[0x9D, 0x00, 0x03]);
    p.lda(0x5022);
    p.bytes(&[0x9D, 0x00, 0x04]);
    p.bytes(&[0xE6, 0x10]);
    // With MID_DMA, the frame's first IRQ: sprite 1's bank + 1, and an OAM DMA mid-picture.
    p.lda(0x0012);
    let not_first = p.branch(0xD0); // BNE
    p.abs(0xEE, 0x0012);
    p.lda(CFG + MID_DMA as u16);
    let no_dma = p.branch(0xF0); // BEQ
    p.abs(0xEE, 0x5406);
    p.lda(CFG + 9);
    p.sta(0x5405);
    p.lda(CFG + 11);
    p.sta(0x5401);
    p.store(0x2003, 0);
    p.store(0x4014, 2);
    p.land(no_dma);
    p.land(not_first);
    p.bytes(&[0x68, 0xAA, 0x68, 0x40]);
    assert!(p.0.len() < 0x400);

    let prg = 32 * 1024;
    let chr = if config.chr_ram { 0 } else { 64 * 1024 };
    let mut image = vec![0u8; 16 + prg + chr];
    image[..4].copy_from_slice(b"NES\x1A");
    image[4] = (prg / 0x4000) as u8;
    image[5] = (chr / 0x2000) as u8;
    image[6] = if config.chr_ram { 0x00 } else { 0x40 };
    let last = 16 + prg - 0x2000;
    image[last..last + p.0.len()].copy_from_slice(&p.0);
    let cfg = last + 0x400;
    image[cfg + FLAGS] = config.flags;
    image[cfg + BANK_LOW] = config.bank as u8;
    image[cfg + BANK_HIGH] = (config.bank >> 8) as u8;
    image[cfg + CONTROL] = config.control;
    image[cfg + TILE] = config.tile;
    image[cfg + LAYOUT] = config.layout;
    image[cfg + ATTRIBUTE] = config.attribute;
    image[cfg + MID_DMA] = u8::from(config.mid_dma);
    let dflt = if config.mid_dma { config.flags } else { 0 };
    image[cfg + 8] = config.nmi_flags1.unwrap_or(dflt);
    image[cfg + 9] = config.irq_flags1.unwrap_or(dflt);
    image[cfg + 10] = config.nmi_flags0.unwrap_or(config.flags);
    image[cfg + 11] = config.irq_flags0.unwrap_or(config.flags);
    let vectors = 16 + prg - 6;
    for (i, vector) in [nmi, 0xE000, irq].into_iter().enumerate() {
        image[vectors + 2 * i] = vector as u8;
        image[vectors + 2 * i + 1] = (vector >> 8) as u8;
    }
    for bank in 0..chr / 0x400 {
        for tile in 0..64 {
            let at = 16 + prg + (bank * 0x400) + (tile * 16);
            image[at..at + 8].fill(bank as u8);
            image[at + 8..at + 16].fill(tile as u8);
        }
    }
    image
}

fn machine(config: Config) -> NesCore {
    let mut core = NesCore::new();
    core.set_power_on_top(false);
    core.set_ppu_reset_line(false);
    core.set_widescreen_margin(64);
    let load = core.load_rom(&image(config), "OwnBank.nes");
    assert!(load.success, "{:?}", load.error);
    core.set_widescreen_margin(64);
    for _ in 0..8 {
        core.run_frame(0);
    }
    core
}

fn second_page(core: &NesCore) -> Vec<TileRecord> {
    core.frame_batch()
        .records
        .iter()
        .copied()
        .filter(|record| !record.background && record.index >= 128)
        .collect()
}

fn console_sprites(core: &NesCore) -> Vec<TileRecord> {
    core.frame_batch()
        .records
        .iter()
        .copied()
        .filter(|record| !record.background && record.index < 128)
        .collect()
}

const fn rep(byte: u8) -> u64 {
    u64::from_le_bytes([byte; 8])
}

/// (low plane byte, high plane byte, y) of each record: the bank and the pattern in it.
fn sources(records: &[TileRecord]) -> Vec<(u64, u64, i16)> {
    records.iter().map(|r| (r.plane0, r.plane1, r.y)).collect()
}

#[test]
fn an_own_bank_sprite_draws_the_pattern_of_its_bank() {
    let game = machine(Config::new());
    // Without the bit: tile $47 at $1000 is window 5, the game's bank 9, pattern 7.
    assert_eq!(sources(&second_page(&game)), vec![(rep(9), rep(7), 0x41)]);

    let own = machine(Config {
        flags: OWN,
        bank: 40,
        ..Config::new()
    });
    let records = second_page(&own);
    assert_eq!(sources(&records), vec![(rep(40), rep(7), 0x41)]);
    assert_eq!(records[0].x, 0x70);
    assert_eq!(records[0].index, 128);
    // The console's sprite is still drawn from the game's banks.
    assert_eq!(console_sprites(&own), console_sprites(&game));
    assert_eq!(console_sprites(&own)[0].plane0, rep(8));
}

#[test]
fn an_own_bank_past_the_chr_wraps_and_its_high_byte_counts() {
    // 64 banks of 1 KiB: 104 is 40, and $0128 (296) is 40 too.
    for bank in [104, 0x0128] {
        let own = machine(Config {
            flags: OWN | 1,
            bank,
            ..Config::new()
        });
        assert_eq!(sources(&second_page(&own)), vec![(rep(40), rep(7), 0x41)]);
    }
}

#[test]
fn an_own_bank_8x16_sprite_takes_both_halves_from_its_bank() {
    let game = machine(Config {
        control: CTRL_8X16,
        ..Config::new()
    });
    // The game's: tile $47 is the pair $46/$47 at $1000, window 5, bank 9.
    assert_eq!(
        sources(&second_page(&game)),
        vec![(rep(9), rep(6), 0x41), (rep(9), rep(7), 0x49)]
    );
    let own = machine(Config {
        flags: OWN,
        bank: 33,
        control: CTRL_8X16,
        ..Config::new()
    });
    assert_eq!(
        sources(&second_page(&own)),
        vec![(rep(33), rep(6), 0x41), (rep(33), rep(7), 0x49)]
    );
    // Flipped vertically: the halves swap, as the console does.
    let flipped = machine(Config {
        flags: OWN,
        bank: 33,
        control: CTRL_8X16,
        attribute: 0x80,
        ..Config::new()
    });
    let records = second_page(&flipped);
    assert_eq!(
        sources(&records),
        vec![(rep(33), rep(7), 0x41), (rep(33), rep(6), 0x49)]
    );
    assert!(records.iter().all(|r| r.mirror_v));
}

#[test]
fn without_the_bit_the_records_are_those_of_a_bank_never_written() {
    // A bank written but bit 1 clear (the tint bit set): the game's banks, as before the lot.
    for control in [CTRL_8X8, CTRL_8X16] {
        let plain = machine(Config {
            control,
            ..Config::new()
        });
        let banked = machine(Config {
            flags: 1,
            bank: 40,
            control,
            ..Config::new()
        });
        assert_eq!(second_page(&plain), second_page(&banked));
        assert_eq!(console_sprites(&plain), console_sprites(&banked));
    }
}

#[test]
fn an_own_bank_on_chr_ram_reads_the_ram() {
    // An iNES 1.0 image without CHR-ROM has 32 KiB of CHR-RAM (REQ-CORE-012), 32 banks: 37 is
    // 5, pattern 3 of which the program wrote 16..1.
    let own = machine(Config {
        flags: OWN,
        bank: 37,
        tile: 0xC3,
        chr_ram: true,
        ..Config::new()
    });
    let plane0 = u64::from_le_bytes([16, 15, 14, 13, 12, 11, 10, 9]);
    let plane1 = u64::from_le_bytes([8, 7, 6, 5, 4, 3, 2, 1]);
    assert_eq!(sources(&second_page(&own)), vec![(plane0, plane1, 0x41)]);
}

#[test]
fn a_dma_during_the_picture_leaves_the_records_before_it_to_the_page_they_came_from() {
    // Sprite 1 (y 8) is captured before the frame's first IRQ, whose OAM DMA latches its bank
    // + 1; sprite 0 (y $40) after it. Each record has the bank of the page it was captured from.
    let own = machine(Config {
        flags: OWN,
        bank: 40,
        mid_dma: true,
        ..Config::new()
    });
    let mut records = second_page(&own);
    records.sort_by_key(|r| r.y);
    assert_eq!(
        sources(&records),
        vec![(rep(40), rep(7), 0x09), (rep(40), rep(7), 0x41)],
        "sprite 1 from the page before the DMA, sprite 0 from the one after (bank 40 for it)"
    );
    assert_eq!(own.bus().ppu().wide().extra_sprite_bank(1), Some(41), "latched mid-frame");
    // Without the pass at the DMA, sprite 1 would have taken the newer page's bank.
}

/// The IRQ count and each IRQ's CPU cycle stamp, the frame count, and the whole of CPU RAM.
fn timing(core: &NesCore) -> Vec<u8> {
    (0..0x800u16).map(|a| core.read_memory(a)).collect()
}

#[test]
fn own_bank_sprites_leave_the_mmc3_irq_timing_as_it_was() {
    // The second page is captured from the extension's RAM, never fetched by the PPU: its
    // sprites, with or without their own bank, put nothing on the PPU bus the MMC3 watches.
    let none = machine(Config {
        layout: 0,
        ..Config::new()
    });
    let irqs = none.read_memory(0x0010);
    assert!(irqs >= 30, "the scanline IRQ runs: {irqs}");
    for control in [CTRL_8X8, CTRL_8X16] {
        let reference = machine(Config {
            layout: 0,
            control,
            ..Config::new()
        });
        for config in [
            Config {
                control,
                ..Config::new()
            },
            Config {
                flags: OWN,
                bank: 40,
                control,
                ..Config::new()
            },
            Config {
                flags: OWN,
                bank: 0,
                tile: 0x05,
                control,
                ..Config::new()
            },
        ] {
            let mut run = machine(config);
            let mut base = machine(Config {
                layout: 0,
                control,
                ..Config::new()
            });
            assert_eq!(timing(&run), timing(&reference));
            for _ in 0..4 {
                run.run_frame(0);
                base.run_frame(0);
                assert_eq!(timing(&run), timing(&base), "IRQ stamps frame for frame");
            }
        }
    }
}

#[test]
fn a_state_keeps_the_own_banks_and_an_earlier_block_still_loads() {
    let config = Config {
        flags: OWN,
        bank: 40,
        control: CTRL_8X16,
        ..Config::new()
    };
    let mut core = machine(config);
    let state = core.save_state(true).unwrap();
    let version = i32::from_le_bytes(state[4..8].try_into().unwrap());
    assert!(
        version == NesCore::WIDE_STATE_VERSION || version == NesCore::EXTENDED_WIDE_STATE_VERSION,
        "{version}"
    );
    core.run_frame(0);
    let expected = second_page(&core);
    assert_eq!(expected.len(), 2);

    // The round trip, into a core that never ran the program.
    let mut other = NesCore::new();
    other.set_widescreen_margin(64);
    other.try_load_state(&state, 0).unwrap();
    other.set_widescreen_margin(64);
    other.run_frame(0);
    assert_eq!(second_page(&other), expected);
    assert_eq!(timing(&other), timing(&core));

    // The latched page right after the load, before any DMA: what was saved.
    let mut fresh = machine(Config::new());
    fresh.try_load_state(&state, 0).unwrap();
    assert_eq!(fresh.bus().ppu().wide().extra_sprite_bank(0), Some(40));

    // The same state as an earlier build wrote it: version 11 (15 extended), the wide block
    // without the page. The page's 512 bytes as the program built it: sprite 0, the rest
    // hidden ($F8), the high bytes 0, sprite 0's flags and bank.
    let mut page = vec![0xF8u8; 256];
    page[..4].copy_from_slice(&[0x40, 0x47, 0x00, 0x70]);
    page.extend_from_slice(&[0; 64]);
    page.push(OWN);
    page.extend_from_slice(&[0; 63]);
    page.extend_from_slice(&40u16.to_le_bytes());
    page.extend_from_slice(&[0; 126]);
    let at: Vec<usize> = (0..=state.len() - page.len())
        .filter(|&i| state[i..i + page.len()] == page[..])
        .collect();
    assert_eq!(at.len(), 1, "the page's block, once");
    let mut old = state[..at[0]].to_vec();
    old.extend_from_slice(&state[at[0] + page.len()..]);
    let old_version = if version == NesCore::WIDE_STATE_VERSION {
        NesCore::WIDE_STATE_VERSION_11
    } else {
        NesCore::EXTENDED_WIDE_STATE_VERSION_15
    };
    old[4..8].copy_from_slice(&old_version.to_le_bytes());
    let mut earlier = NesCore::new();
    earlier.set_widescreen_margin(64);
    earlier.try_load_state(&old, 0).unwrap();
    assert_eq!(
        earlier.bus().ppu().wide().extra_sprite_bank(0),
        None,
        "empty until a DMA"
    );
    earlier.set_widescreen_margin(64);
    earlier.run_frame(0);
    assert_eq!(second_page(&earlier), expected);
    assert_eq!(timing(&earlier), timing(&core));
}

#[test]
fn judge_mid_dma_none_then_own() {
    // Sprite 1 has no own bank on the page latched at the NMI; the mid-picture DMA latches a page
    // where it has one (bank 41). Its record, captured before that DMA, must keep the game's
    // pattern (bank 9 window, pattern 7).
    let core = machine(Config {
        flags: OWN,
        bank: 40,
        mid_dma: true,
        nmi_flags1: Some(0),
        irq_flags1: Some(OWN),
        nmi_flags0: Some(0),
        irq_flags0: Some(OWN),
        ..Config::new()
    });
    let mut records = second_page(&core);
    records.sort_by_key(|r| r.y);
    assert_eq!(core.bus().ppu().wide().extra_sprite_bank(1), Some(41));
    assert_eq!(
        sources(&records),
        vec![(rep(9), rep(7), 0x09), (rep(40), rep(7), 0x41)]
    );
}

#[test]
fn judge_mid_dma_own_then_none() {
    let core = machine(Config {
        flags: OWN,
        bank: 40,
        mid_dma: true,
        nmi_flags1: Some(OWN),
        irq_flags1: Some(0),
        ..Config::new()
    });
    let mut records = second_page(&core);
    records.sort_by_key(|r| r.y);
    assert_eq!(
        sources(&records),
        vec![(rep(40), rep(7), 0x09), (rep(40), rep(7), 0x41)]
    );
}
fn machine_mode(config: Config, mode: u8) -> NesCore {
    let mut core = NesCore::new();
    core.set_power_on_top(false);
    core.set_ppu_reset_line(false);
    core.set_widescreen_margin(64);
    let load = core.load_rom(&image(config), "OwnBank.nes");
    assert!(load.success, "{:?}", load.error);
    core.set_widescreen_margin(64);
    match mode {
        1 => core.set_fast_core(true),
        2 => core.set_fidelity_plus(true),
        _ => {}
    }
    for _ in 0..8 {
        if mode == 3 {
            let mut until = core.cycle_count();
            loop {
                until += 777;
                if core.run_frame_slice(0, until).is_some() {
                    break;
                }
            }
        } else {
            core.run_frame(0);
        }
    }
    core
}

#[test]
fn judge_own_banks_in_every_frame_path() {
    for config in [
        Config { flags: OWN, bank: 40, ..Config::new() },
        Config { flags: OWN, bank: 40, mid_dma: true, ..Config::new() },
        Config { flags: OWN, bank: 40, control: CTRL_8X16, tile: 0x46, ..Config::new() },
    ] {
        let mut reference = second_page(&machine(config));
        reference.sort_by_key(|r| (r.y, r.index));
        for mode in 1..=3u8 {
            let mut got = second_page(&machine_mode(config, mode));
            got.sort_by_key(|r| (r.y, r.index));
            assert_eq!(sources(&got), sources(&reference), "mode {mode}");
        }
    }
}