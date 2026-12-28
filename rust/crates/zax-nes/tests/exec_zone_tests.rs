//! The widescreen extension's execution zone: the CPU's instruction fetches (opcodes, operands
//! and its dummy reads of the program counter) tell themselves from data reads, and the bus
//! shows a hack pack's code to the former only in `$2000`-`$3FFF`.

// Test addresses and bytes are small, and the PPU's scroll accessors are masked bit-fields, so
// they are never negative.
#![allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]

mod common;

use common::{bus_with, loaded_core, minimal_rom, TestBus};
use zax_nes::cpu::CpuBus;

#[test]
fn opcodes_and_operands_are_code_fetches_and_data_is_not() {
    let mut bus = TestBus::new();
    bus.load(0x1000, &[0xAD, 0x00, 0x03]); // LDA $0300
    let mut cpu = bus.cpu();
    cpu.step(&mut bus);
    assert_eq!(vec![0x1000, 0x1001, 0x1002], bus.code_log);
    assert_eq!(vec![0x1000, 0x1001, 0x1002, 0x0300], bus.access_log);
}

#[test]
fn the_dummy_reads_of_the_program_counter_are_code_fetches() {
    // NOP: the opcode, then a dummy read of the next byte.
    let mut bus = TestBus::new();
    bus.load(0x1000, &[0xEA]);
    let mut cpu = bus.cpu();
    cpu.step(&mut bus);
    assert_eq!(vec![0x1000, 0x1001], bus.code_log);

    // A taken branch across a page: the operand, the dummy read, the page fix-up.
    let mut bus = TestBus::new();
    bus.load(0x10F0, &[0xD0, 0x20]); // BNE +$20 with Z clear
    let mut cpu = bus.create_cpu(0x10F0, 0xFD);
    cpu.step(&mut bus);
    assert_eq!(vec![0x10F0, 0x10F1, 0x10F2, 0x1012], bus.code_log);

    // RTS: the dummy read of the PC, then of the return address.
    let mut bus = TestBus::new();
    bus.load(0x1000, &[0x60]);
    bus.load(0x01FE, &[0x02, 0x30]); // return to $3003
    let mut cpu = bus.create_cpu(0x1000, 0xFD);
    cpu.step(&mut bus);
    assert_eq!(vec![0x1000, 0x1001, 0x3002], bus.code_log);
    assert_eq!(0x3003, cpu.pc);
}

#[test]
fn an_interrupt_entry_reads_the_program_counter_as_code() {
    let mut bus = TestBus::new();
    bus.load(0x1000, &[0xEA, 0xEA]);
    bus.load(0xFFFA, &[0x00, 0x40]);
    let mut cpu = bus.cpu();
    bus.nmi_asserted = true;
    cpu.step(&mut bus);
    bus.code_log.clear();
    cpu.step(&mut bus);
    assert_eq!(
        vec![0x1001, 0x1001],
        bus.code_log,
        "the two reads before the pushes"
    );
    assert_eq!(0x4000, cpu.pc);
}

/// The minimal ROM with `program` at $8000, the extension unlocked, `code` the pack's code and
/// the zone on, page `page`.
fn zone_machine(program: &[u8], code: &[u8], page: u8) -> (zax_nes::cpu::Cpu6502, zax_nes::NesBus) {
    let (cpu, mut bus) = loaded_core(Some(program));
    for byte in *b"WIDE" {
        bus.write(0x5000, byte);
    }
    bus.ppu_mut().wide_mut().set_code(code);
    bus.write(0x500B, 0x80 | page);
    (cpu, bus)
}

#[test]
fn code_in_the_zone_runs_and_its_data_reads_still_reach_the_ppu() {
    // At $2000: LDA $2002 / STA $0300 / LDA #$5A / STA $0301 / JMP $200A (an endless loop).
    let code = [
        0xAD, 0x02, 0x20, 0x8D, 0x00, 0x03, 0xA9, 0x5A, 0x8D, 0x01, 0x03, 0x4C, 0x0B, 0x20,
    ];
    let (mut cpu, mut bus) = zone_machine(&[0x4C, 0x00, 0x20], &code, 0);
    for _ in 0..8 {
        cpu.step(&mut bus);
    }
    assert_eq!(0x5A, bus.ram()[0x0301], "the code ran from the zone");
    assert_ne!(
        0xAD,
        bus.ram()[0x0300],
        "LDA $2002 read the PPU, not the code"
    );
    assert_eq!(0x200B, cpu.pc, "looping in the zone");
}

#[test]
fn the_paged_part_shows_the_page_asked_for() {
    let mut code = vec![0xFF; 0x800 + 2 * 0x1800];
    code[0] = 0x11;
    code[0x800 + 0x1800] = 0x22; // page 1 at $2800
    let (_, mut bus) = zone_machine(&[0x4C, 0x00, 0x80], &code, 1);
    assert_eq!(0x11, bus.read_code(0x2000));
    assert_eq!(0x22, bus.read_code(0x2800));
    assert_eq!(0xFF, bus.read_code(0x3FFF), "past the code");
}

#[test]
fn without_the_zone_a_fetch_there_is_a_plain_read() {
    let (_, mut bus) = zone_machine(&[0x4C, 0x00, 0x80], &[0x11; 16], 0);
    bus.write(0x500B, 0x00);
    let fetched = bus.read_code(0x2000);
    assert_ne!(0x11, fetched, "the zone off: the PPU answers");
    // Data reads never see the code, the zone on or off.
    bus.write(0x500B, 0x80);
    assert_ne!(0x11, bus.read(0x2000));
    assert_eq!(0x11, bus.read_code(0x2000));
}

#[test]
fn with_its_data_the_zone_reaches_the_extension_at_3000_and_the_game_still_the_ppu() {
    // The game, at $8000: LDA #$22 / STA $3205 (a PPU mirror) / JMP $2000.
    let program = [0xA9, 0x22, 0x8D, 0x05, 0x32, 0x4C, 0x00, 0x20];
    // The zone, at $2000: LDA #$40 / STA $3003 / LDA $3003 / STA $0300 / LDA #$77 / STA $3210 /
    // JMP $2010 (an endless loop).
    let code = [
        0xA9, 0x40, 0x8D, 0x03, 0x30, 0xAD, 0x03, 0x30, 0x8D, 0x00, 0x03, 0xA9, 0x77, 0x8D, 0x10,
        0x32, 0x4C, 0x10, 0x20,
    ];
    let (mut cpu, mut bus) = zone_machine(&program, &code, 0x40);
    for _ in 0..10 {
        cpu.step(&mut bus);
    }
    assert_eq!(0x2010, cpu.pc, "looping in the zone");
    let wide = bus.ppu().wide();
    assert!(wide.zone_data());
    assert_eq!(
        Some(0x40),
        wide.read(0x5003),
        "the zone's STA $3003: the margin asked for"
    );
    assert_eq!(0x40, bus.ram()[0x0300], "the zone's LDA $3003 read it back");
    assert_eq!(
        Some(0x77),
        wide.read(0x5210),
        "the zone's STA $3210: the extension's RAM"
    );
    assert_eq!(
        Some(0x00),
        wide.read(0x5205),
        "the game's STA $3205 went to the PPU"
    );
    // $5000-$5FFF is the cartridge's: the game reads no register there.
    assert_ne!(0x40, bus.read(0x5003));
    // The zone's code stops at $2FFF: $3000 is no code fetch.
    assert_eq!(None, bus.ppu().wide().zone_offset(0x3000));
    assert!(bus.ppu().wide().zone_offset(0x2FFF).is_some());
}

// ---------------------------------------------------------------------------------------------
// A code fetch from the zone and the DMA units (lots ZR-1 and ZR-2).
//
// The zone is `$2000`-`$3FFF` — the PPU's registers — and the byte a fetch takes there comes from
// the pack's code buffer, never from the bus. So **nothing** about the fetch may read a register:
// not the fetch itself (lot ZR-1), and not the halt cycle's or the dummy cycles' repeats of the
// fetch address inside `run_dma` and `dmc_only_dma` (lot ZR-2). On real hardware those repeats
// always happen, because the CPU is stopped with its address on the bus; but no NES runs code from
// the PPU's register window, so for a zone fetch there is no hardware behaviour to preserve.
//
// `acfa6e20` broke the first half by routing the halted zone fetch through
// `NesBus::halted_read_cycle`, which since that commit ends in a real read on both its paths; it
// cost Super Mario Bros. 3 the row of ground above its status bar. ZR-1 took that read away and
// the row stayed broken, because 3 166 of the DMA's own repeats were left — 441 of `$2002` and
// 442 of `$2007` in 1 500 frames, and a `$2007` read during rendering moves `v` by a coarse X and
// a Y at once (MF-4d step 6).
//
// The DMA units' reads of their **own** addresses are not this read, and every test below asserts
// they are untouched: the sample fetch happens, the transfer lands in OAM byte for byte, and the
// access spends exactly the cycles it would have spent.
// ---------------------------------------------------------------------------------------------

/// The PPU's internal `v`, from the four halves the public accessors expose.
fn vram_address(bus: &zax_nes::NesBus) -> u16 {
    let ppu = bus.ppu();
    let bits = (ppu.fine_y() << 12)
        | (ppu.nametable_select() << 10)
        | (ppu.coarse_y() << 5)
        | ppu.coarse_x();
    (bits & 0x7FFF) as u16
}

/// Rendering off, the `$2007` step 1, a recognisable run in VRAM at `$2345`, `v` back at `$2345`
/// with the read buffer filled from it, and the write toggle **set** by a lone `$2006` write.
///
/// Every observable the fetch must not touch is then live: `v`, the buffer, and `w`.
fn prime_the_ppu(bus: &mut zax_nes::NesBus) {
    // Written right after power-on, which the PPU's reset line would ignore (lot FIDELITY step
    // 34): the machine is one without it.
    bus.ppu_mut().set_reset_line(false);
    bus.write(0x2000, 0x00); // Rendering flags clear, the $2007 step 1.
    bus.write(0x2001, 0x00);
    bus.write(0x2006, 0x23);
    bus.write(0x2006, 0x45);
    for byte in [0x11, 0x22, 0x33, 0x44] {
        bus.write(0x2007, byte);
    }
    bus.write(0x2006, 0x23);
    bus.write(0x2006, 0x45);
    bus.read(0x2007); // The buffer is filled from $2345; v is $2346.
    bus.write(0x2006, 0x11); // A first write and no second: w is set, v untouched.
}

/// Arms the DMC and starts a sample. The load fetch a `$4015` write queues may not halt a cycle
/// for two or three more (nesdev, "DMA"), so on return the request is **held**: `dma` is
/// non-zero and no unit may take the bus yet.
fn hold_a_dmc_request(bus: &mut zax_nes::NesBus) {
    bus.write(0x4010, 0x00); // Fastest rate, no IRQ, no loop.
    bus.write(0x4012, 0x00); // Sample at $C000.
    bus.write(0x4013, 0x01); // 17 bytes, so the fetch is not the last one.
    bus.write(0x4015, 0x10);
}

/// The zone on with 64 `NOP`s of pack code, the PPU primed, and nothing pending.
fn zone_fetch_machine() -> zax_nes::NesBus {
    let (_, mut bus) = zone_machine(&[0x4C, 0x00, 0x80], &[0xEA; 64], 0);
    prime_the_ppu(&mut bus);
    bus
}

/// REQ-CORE-113. A **held** DMC request is the one state where `dma` is non-zero and no unit may
/// halt. The fetch must then be what it is on any quiet cycle: one tick and a byte out of the
/// code buffer, with the PPU's `v`, read buffer and `w` exactly where they were.
///
/// The control spends the same single cycle on a write of CPU RAM, which touches no register and
/// which a DMA unit may not halt either, so the two machines differ only by the fetch.
#[test]
fn req_core_113_a_zone_fetch_under_a_held_dmc_request_touches_no_ppu_register() {
    let mut bus = zone_fetch_machine();
    hold_a_dmc_request(&mut bus);
    let mut control = bus.clone();

    let before = vram_address(&bus);
    assert_eq!(
        0xEA,
        bus.read_code(0x2007),
        "the byte came from the pack's code, not from $2007"
    );
    control.write(0x0000, 0x00);

    assert_eq!(0, bus.dmc_dma_count(), "the request is still held");
    assert_eq!(before, vram_address(&bus), "the fetch did not move v");
    assert_eq!(
        vram_address(&control),
        vram_address(&bus),
        "v is the control's"
    );
    assert_eq!(
        control.read(0x2007),
        bus.read(0x2007),
        "the read buffer is the control's: the fetch did not refill it"
    );

    // The write toggle, last: the probe consumes it. A second $2006 write loads v only if the
    // first one is still remembered, which a read of $2002 — or of any mirror of it — would have
    // forgotten.
    bus.write(0x2006, 0x99);
    control.write(0x2006, 0x99);
    assert_eq!(
        vram_address(&control),
        vram_address(&bus),
        "w is the control's: the fetch did not clear the write toggle"
    );
    assert_eq!(0x1199, vram_address(&bus), "w was still set in both");

    // And the request the fetch declined to serve is still a request.
    for _ in 0..8 {
        bus.read(0x8000);
    }
    assert_eq!(1, bus.dmc_dma_count(), "the held fetch ran once it was due");
}

/// Lets a held DMC request come due: a write cannot be halted, so these three spend the load's
/// delay without giving the unit the bus. The next **read** cycle is the halt.
fn let_the_dmc_request_come_due(bus: &mut zax_nes::NesBus) {
    for _ in 0..3 {
        bus.write(0x0000, 0x00);
    }
}

/// REQ-CORE-113. The halted case: the zone fetch must make **none** of the reads the data read it
/// stands for makes — neither the CPU's own (lot ZR-1) nor the halt's and the dummy cycles'
/// repeats (lot ZR-2).
///
/// `$2007` is the instrument because its read is the only one whose effect accumulates: `v` steps
/// once per read. So `v` counts the reads for us, and the claim is the sharpest one there is —
/// after the fetch `v` is **exactly** where it was, while the data read moved it.
#[test]
fn req_core_113_a_halted_zone_fetch_makes_none_of_the_reads_the_data_read_it_stands_for_makes() {
    let mut bus = zone_fetch_machine();
    hold_a_dmc_request(&mut bus);
    let_the_dmc_request_come_due(&mut bus);

    let before = vram_address(&bus);
    let mut data = bus.clone();
    let mut fetch = bus;
    data.read(0x2007);
    assert_eq!(0xEA, fetch.read_code(0x2007));

    assert_eq!(1, data.dmc_dma_count(), "the data read was halted");
    assert_eq!(
        1,
        fetch.dmc_dma_count(),
        "and so was the fetch, and it fetched"
    );
    assert!(
        vram_address(&data) > before,
        "the halt repeats the CPU's read, so the data read moved v more than once"
    );
    assert_eq!(
        before,
        vram_address(&fetch),
        "the fetch moved v not at all: it made neither its own read nor the halt's"
    );
}

/// REQ-CORE-113. The same, with an OAM transfer pending instead — a different unit, a different
/// path through `NesBus::run_dma`, and 512 cycles instead of three or four.
#[test]
fn req_core_113_a_zone_fetch_halted_by_an_oam_transfer_lets_it_finish_and_reads_nothing_itself() {
    let mut bus = zone_fetch_machine();
    for (index, slot) in bus.ram_mut()[0x0200..0x0300].iter_mut().enumerate() {
        *slot = (index as u8) ^ 0x5A;
    }
    bus.write(0x4014, 0x02); // The transfer halts the next read cycle.

    let before = vram_address(&bus);
    let mut data = bus.clone();
    let mut fetch = bus;
    data.read(0x2007);
    assert_eq!(0xEA, fetch.read_code(0x2007));

    assert_eq!(1, data.oam_dma_count(), "the data read was halted");
    assert_eq!(1, fetch.oam_dma_count(), "and so was the fetch");
    for (index, byte) in fetch.ppu().oam().iter().enumerate() {
        // Every byte as the page held it, except that bits 2-4 of a sprite's attribute byte are
        // not implemented and read back as 0 (nesdev, "PPU OAM").
        let mask = if index % 4 == 2 { 0xE3 } else { 0xFF };
        assert_eq!(((index as u8) ^ 0x5A) & mask, *byte, "OAM byte {index}");
    }
    assert_eq!(
        data.ppu().oam(),
        fetch.ppu().oam(),
        "the transfer is the data read's, byte for byte"
    );
    assert!(vram_address(&data) > before);
    assert_eq!(
        before,
        vram_address(&fetch),
        "the fetch moved v not at all, and the transfer ran all the same"
    );
}

// ---------------------------------------------------------------------------------------------
// The same two halts **during rendering** (lot ZR-2), which is the state the picture broke in.
//
// Rendering off, a `$2007` read steps `v` by the control register's stride. During rendering it
// moves a coarse X and a Y at once instead (MF-4d step 6), which is the rule that turned the
// reads ZR-1 left behind into a visible break at Super Mario Bros. 3's status-bar split. So these
// two run the halt where it did its damage, and they ask for more than `v`: the write toggle, the
// read buffer, and the cycles the access spent.
//
// The counterpart is a **control** rather than the data read: a halted read of `$8000`, which is
// the same halt, the same unit and the same cycles, on an address that is not a register. A
// halted zone fetch must be indistinguishable from it in the PPU — that is the whole rule, and
// it is also what pins the cycles, because during rendering the PPU moves `v` by itself and two
// machines only agree on it if they stopped on the same dot.
// ---------------------------------------------------------------------------------------------

/// Everything the fetch must leave alone, read out of `bus` and consuming it, because the last two
/// probes are destructive.
#[derive(Debug, PartialEq, Eq)]
struct Observed {
    /// Where the PPU stopped, which counts the cycles the access spent.
    position: (i32, i32),
    /// `v`.
    vram: u16,
    /// What `$2007` hands over, which is the read buffer as the access left it.
    buffered: u8,
    /// What a second `$2006` write makes of `v`: it loads the low byte only while the write
    /// toggle is still set, so this is the toggle (a read of `$2002`, or of any mirror of it,
    /// would have cleared it).
    write_toggle_probe: u16,
}

fn observe(mut bus: zax_nes::NesBus) -> Observed {
    bus.sync_ppu();
    let position = (bus.ppu().scanline(), bus.ppu().dot());
    let vram = vram_address(&bus);
    let buffered = bus.read(0x2007);
    bus.write(0x2006, 0x99);
    Observed {
        position,
        vram,
        buffered,
        write_toggle_probe: vram_address(&bus),
    }
}

/// Whether the PPU stands well inside a visible line, fetching: where a `$2007` read moves `v`
/// by a coarse X and a Y at once rather than by the control register's stride.
fn rendering_a_visible_line(bus: &mut zax_nes::NesBus) -> bool {
    bus.sync_ppu();
    (16..200).contains(&bus.ppu().scanline()) && (16..240).contains(&bus.ppu().dot())
}

/// Turns rendering on and spends CPU cycles — writes of work RAM, which no unit may halt and
/// which touch no register — until it gets there. One frame is under 30 000 CPU cycles, so the
/// bound is three frames' worth and the assertion after the loop never fires.
fn render_into_a_visible_line(bus: &mut zax_nes::NesBus) {
    bus.write(0x2001, 0x18); // Background and sprites shown: the PPU fetches.
    for _ in 0..90_000 {
        if rendering_a_visible_line(bus) {
            break;
        }
        bus.write(0x0000, 0x00);
    }
    assert!(
        rendering_a_visible_line(bus),
        "the PPU never reached a visible line"
    );
}

/// The machine of the halted tests above, rendering, with the zone on and the PPU primed.
fn rendering_zone_fetch_machine() -> zax_nes::NesBus {
    let mut bus = zone_fetch_machine();
    render_into_a_visible_line(&mut bus);
    bus
}

/// Asserts that a zone fetch of `address` left the PPU exactly as the control's halted read of
/// `$8000` left it, both halted from `armed`.
fn a_zone_fetch_is_the_controls_halted_read(armed: &zax_nes::NesBus, address: u16, what: &str) {
    let mut control = armed.clone();
    let mut fetch = armed.clone();
    control.read(0x8000);
    assert_eq!(
        0xEA,
        fetch.read_code(address),
        "{what}: the byte came from the pack's code"
    );
    assert_eq!(
        control.dmc_dma_count(),
        fetch.dmc_dma_count(),
        "{what}: the DMC fetched as it did for the control"
    );
    assert_eq!(
        control.oam_dma_count(),
        fetch.oam_dma_count(),
        "{what}: the transfer ran as it did for the control"
    );
    assert_eq!(
        control.ppu().oam(),
        fetch.ppu().oam(),
        "{what}: OAM is the control's, byte for byte"
    );
    assert_eq!(
        observe(control),
        observe(fetch),
        "{what}: the PPU is not the control's — the fetch read a register, \
         or spent the wrong cycles"
    );
}

/// REQ-CORE-113. A zone fetch halted by a DMC sample fetch, during rendering: `v`, the write
/// toggle and the read buffer are the control's, and so are the cycles.
///
/// Fetched at a `$2007` mirror and at a `$2002` mirror, which are the two reads with something to
/// lose: `$2007` moves `v` and refills the buffer, `$2002` clears the toggle. At the tip of ZR-1
/// those are 442 and 441 reads of Super Mario Bros. 3's 1 500 frames.
#[test]
fn req_core_113_a_zone_fetch_halted_by_a_dmc_fetch_during_rendering_moves_no_ppu_register() {
    for address in [0x2007, 0x2002] {
        let mut armed = rendering_zone_fetch_machine();
        hold_a_dmc_request(&mut armed);
        let_the_dmc_request_come_due(&mut armed);
        a_zone_fetch_is_the_controls_halted_read(&armed, address, &format!("${address:04X}"));
    }
}

/// REQ-CORE-113. The same during rendering with an OAM transfer — the other unit, the other path
/// through `NesBus::run_dma`, and 512 cycles of repeats instead of two or three.
#[test]
fn req_core_113_a_zone_fetch_halted_by_an_oam_transfer_during_rendering_moves_no_ppu_register() {
    for address in [0x2007, 0x2002] {
        let mut armed = rendering_zone_fetch_machine();
        for (index, slot) in armed.ram_mut()[0x0200..0x0300].iter_mut().enumerate() {
            *slot = (index as u8) ^ 0x5A;
        }
        armed.write(0x4014, 0x02); // The transfer halts the next read cycle.
        a_zone_fetch_is_the_controls_halted_read(&armed, address, &format!("${address:04X}"));
    }
}

// ---------------------------------------------------------------------------------------------
// The timeless zone (`$5007` bit 6): its charges and its clock.
// ---------------------------------------------------------------------------------------------

/// The zone's machine with `$5007` bit 6, held by a first fetch from the zone.
fn held_zone_machine() -> zax_nes::NesBus {
    let (_, mut bus) = zone_machine(&[0x4C, 0x00, 0x80], &[0xEA; 64], 0);
    bus.write(0x5007, 0x40);
    bus.read_code(0x2000);
    assert!(bus.ppu().wide().holding());
    bus
}

#[test]
fn a_write_cycle_charge_at_5023_runs_the_machine_that_many_cycles_from_the_5000_window() {
    for register in [0x501E, 0x5023] {
        let mut bus = held_zone_machine();
        let before = bus.cycle_count();
        bus.write(register, 5);
        assert_eq!(
            before + 5,
            bus.cycle_count(),
            "${register:04X}: the write's own cycle held, the five charged ones the game's"
        );
        assert!(
            bus.ppu().wide().holding(),
            "${register:04X}: the hold back on"
        );
    }
}

#[test]
fn the_cycle_count_reads_through_the_5000_window() {
    let mut bus = held_zone_machine();
    let cycles = bus.cycle_count();
    let low = bus.read(0x5021);
    let high = bus.read(0x5022);
    assert_eq!(cycles.to_le_bytes()[0], low, "held: the count stands still");
    assert_eq!(cycles.to_le_bytes()[1], high, "the high byte $5021 latched");
}

/// An NMI taken while the program counter is in the timeless zone: its seven entry cycles are
/// the game's time, as the original's entry from the game's own code would be.
#[test]
fn an_interrupt_entry_from_the_timeless_zone_is_the_games_time() {
    // The zone, at $2000: LDA #100 / STA $501E (100 cycles charged) / JMP $2002; the NMI handler
    // at $8000 goes back there.
    let code = [0xA9, 100, 0x8D, 0x1E, 0x50, 0x4C, 0x02, 0x20];
    let (mut cpu, mut bus) = zone_machine(&[0x4C, 0x00, 0x20], &code, 0);
    bus.write(0x5007, 0x40);
    bus.write(0x2000, 0x80); // NMI at vertical blank.
    let mut entries = 0;
    for _ in 0..100_000 {
        let in_zone = (0x2000..0x4000).contains(&cpu.pc);
        let before = bus.cycle_count();
        cpu.step(&mut bus);
        if in_zone && cpu.pc == 0x8000 {
            assert_eq!(7, bus.cycle_count() - before, "the entry's seven cycles");
            assert!(!bus.ppu().wide().holding(), "no hold through the entry");
            entries += 1;
            if entries == 3 {
                return;
            }
        }
    }
    panic!("no NMI taken from the zone");
}

/// The entry's dummy reads at a program counter in the zone read its code but run the machine;
/// an instruction fetch there holds it.
#[test]
fn an_interrupt_entry_dummy_read_in_the_zone_runs_the_machine() {
    let mut bus = held_zone_machine();
    let before = bus.cycle_count();
    assert_eq!(
        0xEA,
        bus.read_interrupt_dummy(0x2001),
        "the zone's code byte"
    );
    assert_eq!(before + 1, bus.cycle_count(), "the game's cycle");
    assert!(!bus.ppu().wide().holding(), "the hold over");
    bus.read_code(0x2001);
    assert_eq!(before + 1, bus.cycle_count(), "a fetch: held again");
}

/// An FME-7 cartridge (mapper 69) with the extension unlocked, the zone on and `$5007` bit 6,
/// its IRQ counter at `counter` and counting, the APU's frame IRQ off.
fn fme7_zone_machine(counter: u16) -> zax_nes::NesBus {
    let mut image = minimal_rom(0x50, None, None);
    image[7] = 0x40; // Mapper 0x45.
    let mut bus = bus_with(&image, "FME-7.nes");
    bus.write(0x4017, 0x40);
    for byte in *b"WIDE" {
        bus.write(0x5000, byte);
    }
    bus.ppu_mut().wide_mut().set_code(&[0xEA; 64]);
    bus.write(0x500B, 0x80);
    bus.write(0x5007, 0x40);
    let [low, high] = counter.to_le_bytes();
    for (command, parameter) in [(0x0E, low), (0x0F, high), (0x0D, 0x81)] {
        bus.write(0x8000, command);
        bus.write(0xA000, parameter);
    }
    bus
}

/// CPU cycles of the game's code until the FME-7 raises its IRQ (None: not in 10 000).
fn cycles_to_the_irq(bus: &mut zax_nes::NesBus) -> Option<u32> {
    (0..10_000).find(|_| {
        let asserted = bus.irq_asserted();
        if !asserted {
            bus.read(0x0000);
        }
        asserted
    })
}

/// Lot WAG-GREMLINS2 (the Japanese FME-7 build): a zone hold and the debt it leaves are no time
/// for the board either, its IRQ counter of CPU cycles stands still through them; the overclock
/// would count on it.
#[test]
fn an_fme7_irq_counter_stands_still_through_a_zone_hold_and_its_debt() {
    let mut control = fme7_zone_machine(0x0100);
    control.read_code(0x8000);
    let expected = cycles_to_the_irq(&mut control);
    assert!(expected.is_some(), "the control's IRQ");

    let mut held = fme7_zone_machine(0x0100);
    for _ in 0..100 {
        held.read_code(0x2000);
    }
    held.read_code(0x8000);
    assert_eq!(expected, cycles_to_the_irq(&mut held), "the hold");

    let mut owed = fme7_zone_machine(0x0100);
    owed.read_code(0x2000);
    owed.write(0x5020, 50);
    owed.read_code(0x8000);
    assert_eq!(
        expected.map(|cycles| cycles + 50),
        cycles_to_the_irq(&mut owed),
        "the debt's 50 cycles"
    );
}

// ---------------------------------------------------------------------------------------------
// Lot WAG-CORE2: the timeless zone polls interrupts where the game's instructions its charges
// stand for would, and a DMA halts only its read cycles. Each test runs a game's code twice on
// the same machine, once as the game has it and once with a patch's `JMP`/`JSR` into the zone,
// whose code charges the replaced instructions one by one ($501E reads, $5023 writes, $5024 the
// cycles of an instruction with more to come), and wants the same game cycles from both.
// ---------------------------------------------------------------------------------------------

/// A 32 KiB-PRG image of `mapper` (0 or 69, the FME-7) with `game` at $E000 (the fixed bank of
/// both), `handler` at $E100: the reset vector at $E000, the NMI's and the IRQ's at $E100.
fn timed_image(mapper: u8, game: &[u8], handler: &[u8]) -> Vec<u8> {
    let mut image = minimal_rom(0x00, None, None);
    image[6] = (mapper & 0x0F) << 4;
    image[7] = mapper & 0xF0;
    let base = 16 + 0x6000;
    image[base..base + game.len()].copy_from_slice(game);
    image[base + 0x100..base + 0x100 + handler.len()].copy_from_slice(handler);
    let vectors = 16 + 0x8000 - 6;
    image[vectors..vectors + 6].copy_from_slice(&[0x00, 0xE1, 0x00, 0xE0, 0x00, 0xE1]);
    image
}

/// The machine of [`timed_image`], reset, the APU's frame IRQ off, the extension unlocked with
/// `zone` as the pack's code and the timeless zone on (both runs alike: the game's own code never
/// reaches the zone).
fn timed_machine(image: &[u8], zone: &[u8]) -> (zax_nes::cpu::Cpu6502, zax_nes::NesBus) {
    let mut bus = bus_with(image, "timed.nes");
    let mut cpu = zax_nes::cpu::Cpu6502::new();
    cpu.reset(&mut bus);
    bus.write(0x4017, 0x40);
    for byte in *b"WIDE" {
        bus.write(0x5000, byte);
    }
    bus.ppu_mut().wide_mut().set_code(zone);
    bus.write(0x500B, 0x80);
    bus.write(0x5007, 0x40);
    (cpu, bus)
}

/// Steps until `count` interrupt entries into the handler at $E100 (or `limit` steps): for each,
/// the game cycle the entry began on and the return address it pushed.
fn interrupt_entries(
    cpu: &mut zax_nes::cpu::Cpu6502,
    bus: &mut zax_nes::NesBus,
    count: usize,
    limit: usize,
) -> Vec<(i64, u16)> {
    let mut entries = Vec::new();
    for _ in 0..limit {
        let before = bus.cycle_count();
        let pc = cpu.pc;
        cpu.step(bus);
        if cpu.pc == 0xE100 && pc != 0xE100 {
            let s = u16::from(cpu.s);
            let low = bus.peek(0x0100 + ((s + 2) & 0xFF));
            let high = bus.peek(0x0100 + ((s + 3) & 0xFF));
            entries.push((before, u16::from_le_bytes([low, high])));
            if entries.len() == count {
                break;
            }
        }
    }
    entries
}

/// The game instruction boundary a pushed return address stands for, from `(first, last,
/// boundary)` address ranges of one run; `None` for an address that is no boundary of the
/// game's. In the zone a boundary lasts from the end of a charge to the next charge (the hook's
/// own instructions in between take no game time).
fn boundary_of(ranges: &[(u16, u16, u8)], address: u16) -> Option<u8> {
    ranges
        .iter()
        .find(|range| (range.0..=range.1).contains(&address))
        .map(|range| range.2)
}

/// The FME-7 game: CLI / LDA $0300 / LDA $0300 / STA $0300 / INC $0300 / NOP / JSR $E020
/// (LDA $0300 / RTS) / JMP $E011.
const IRQ_GAME: [u8; 0x24] = [
    0x58, 0xAD, 0x00, 0x03, 0xAD, 0x00, 0x03, 0x8D, 0x00, 0x03, 0xEE, 0x00, 0x03, 0xEA, 0x20,
    0x20, 0xE0, 0x4C, 0x11, 0xE0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0xAD, 0x00, 0x03, 0x60,
];

/// Its patched form: the CLI, then JMP $2000 in place of the first LDA (its first three cycles),
/// and JSR $2040 in place of the JSR (its six).
fn irq_patched_game() -> Vec<u8> {
    let mut game = IRQ_GAME.to_vec();
    game[1..4].copy_from_slice(&[0x4C, 0x00, 0x20]);
    game[0x0E..0x11].copy_from_slice(&[0x20, 0x40, 0x20]);
    game
}

/// The zone: at $2000 the rest of the first LDA (1), the second (4), the STA (3 reads with more
/// to come, then its write), the INC (4 reads, then its two writes), the NOP (2), JMP $E00E; at
/// $2040 a charge of 0 (the JSR ended with its own cycles), the LDA (4), the RTS (6), RTS.
fn irq_zone() -> Vec<u8> {
    let mut zone = vec![0xEA; 0x50];
    let a: [u8; 0x26] = [
        0xA9, 0x01, 0x8D, 0x1E, 0x50, 0xA9, 0x04, 0x8D, 0x1E, 0x50, 0xA9, 0x03, 0x8D, 0x24, 0x50,
        0xA9, 0x01, 0x8D, 0x23, 0x50, 0xA9, 0x04, 0x8D, 0x24, 0x50, 0xA9, 0x02, 0x8D, 0x23, 0x50,
        0xA9, 0x02, 0x8D, 0x1E, 0x50, 0x4C, 0x0E, 0xE0,
    ];
    zone[..a.len()].copy_from_slice(&a);
    let b: [u8; 0x10] = [
        0xA9, 0x00, 0x8D, 0x1E, 0x50, 0xA9, 0x04, 0x8D, 0x1E, 0x50, 0xA9, 0x06, 0x8D, 0x1E, 0x50,
        0x60,
    ];
    zone[0x40..0x40 + b.len()].copy_from_slice(&b);
    zone
}

/// The game's boundaries (after the CLI, each instruction, the RTS and the loop) by address.
const IRQ_GAME_BOUNDARIES: [(u16, u16, u8); 8] = [
    (0xE001, 0xE001, 0),
    (0xE004, 0xE004, 1),
    (0xE007, 0xE007, 2),
    (0xE00A, 0xE00A, 3),
    (0xE00D, 0xE00D, 4),
    (0xE00E, 0xE00E, 5),
    (0xE020, 0xE020, 6),
    (0xE023, 0xE023, 7),
];
/// The zone's: between the two charges of the STA ($200F-$2013) and of the INC ($2019-$201D)
/// there is none.
const IRQ_ZONE_BOUNDARIES: [(u16, u16, u8); 10] = [
    (0xE001, 0xE001, 0),
    (0x2005, 0x2007, 1),
    (0x200A, 0x200C, 2),
    (0x2014, 0x2016, 3),
    (0x201E, 0x2020, 4),
    (0x2023, 0x2023, 5),
    (0xE00E, 0xE00E, 5),
    (0x2045, 0x2047, 6),
    (0x204A, 0x204C, 7),
    (0x204F, 0x204F, 8),
];

/// Items 1 and 2: an FME-7 IRQ raised on every cycle of the sequence in turn is taken at the same
/// game cycle and the same boundary of the game's code with the patch as without: never on the
/// patch's entry, never between the two charges of one store, one instruction later when it rose
/// on a charge's last cycle, at the `JSR`'s own end through a charge of 0.
#[test]
fn an_irq_is_taken_at_the_games_own_boundary_through_the_zones_charges() {
    let handler = [0x4C, 0x00, 0xE1];
    let original = timed_image(69, &IRQ_GAME, &handler);
    let patched = timed_image(69, &irq_patched_game(), &handler);
    let zone = irq_zone();
    for counter in 0u16..64 {
        let mut runs = Vec::new();
        for image in [&original, &patched] {
            let (mut cpu, mut bus) = timed_machine(image, &zone);
            let [low, high] = counter.to_le_bytes();
            for (command, parameter) in [(0x0E, low), (0x0F, high), (0x0D, 0x81)] {
                bus.write(0x8000, command);
                bus.write(0xA000, parameter);
            }
            let entries = interrupt_entries(&mut cpu, &mut bus, 1, 200);
            assert_eq!(1, entries.len(), "counter {counter}: one IRQ");
            runs.push(entries[0]);
        }
        let (game, hack) = (runs[0], runs[1]);
        assert_eq!(game.0, hack.0, "counter {counter}: the entry's game cycle ({runs:04X?})");
        let game_boundary = boundary_of(&IRQ_GAME_BOUNDARIES, game.1);
        let hack_boundary = boundary_of(&IRQ_ZONE_BOUNDARIES, hack.1);
        if game.1 == 0xE011 {
            // Past the sequence: the loop, the zone's last return included.
            assert!(
                hack.1 == 0xE011 || hack_boundary == Some(8),
                "counter {counter}: {runs:04X?}"
            );
        } else {
            assert!(game_boundary.is_some(), "counter {counter}: {runs:04X?}");
            assert_eq!(game_boundary, hack_boundary, "counter {counter}: {runs:04X?}");
        }
    }
}

/// The loop game of the NMI and DMC tests: LDA $0300 / STA $0300 / INC $0300 / JMP $E000.
const LOOP_GAME: [u8; 12] = [
    0xAD, 0x00, 0x03, 0x8D, 0x00, 0x03, 0xEE, 0x00, 0x03, 0x4C, 0x00, 0xE0,
];

/// Its patched form, JMP $2000 in place of the LDA, and the zone: the LDA's last cycle, the
/// STA's three reads then its write, the INC's four reads then its two writes, JMP $E009.
fn loop_patched() -> (Vec<u8>, Vec<u8>) {
    let mut game = LOOP_GAME.to_vec();
    game[0..3].copy_from_slice(&[0x4C, 0x00, 0x20]);
    let zone = vec![
        0xA9, 0x01, 0x8D, 0x1E, 0x50, 0xA9, 0x03, 0x8D, 0x24, 0x50, 0xA9, 0x01, 0x8D, 0x23, 0x50,
        0xA9, 0x04, 0x8D, 0x24, 0x50, 0xA9, 0x02, 0x8D, 0x23, 0x50, 0x4C, 0x09, 0xE0,
    ];
    (game, zone)
}

const LOOP_GAME_BOUNDARIES: [(u16, u16, u8); 4] = [
    (0xE003, 0xE003, 1),
    (0xE006, 0xE006, 2),
    (0xE009, 0xE009, 3),
    (0xE000, 0xE000, 4),
];
const LOOP_ZONE_BOUNDARIES: [(u16, u16, u8); 5] = [
    (0x2005, 0x2007, 1),
    (0x200F, 0x2011, 2),
    (0x2019, 0x2019, 3),
    (0xE009, 0xE009, 3),
    (0xE000, 0xE000, 4),
];

/// Item 1 with the NMI: vertical blanking's NMI, from loops started on every cycle of their
/// period, is taken at the same game cycle and boundary with the patch, frame after frame (the
/// handler's `RTI` going back into the zone).
#[test]
fn an_nmi_is_taken_at_the_games_own_boundary_through_the_zones_charges() {
    let handler = [0x40];
    let original = timed_image(0, &LOOP_GAME, &handler);
    let (patched_game, zone) = loop_patched();
    let patched = timed_image(0, &patched_game, &handler);
    for delay in 0..17 {
        let mut runs = Vec::new();
        for image in [&original, &patched] {
            let (mut cpu, mut bus) = timed_machine(image, &zone);
            bus.write(0x2000, 0x80);
            for _ in 0..delay {
                bus.read(0x0000);
            }
            runs.push(interrupt_entries(&mut cpu, &mut bus, 4, 200_000));
        }
        assert_eq!(4, runs[0].len(), "delay {delay}: four NMIs");
        for (game, hack) in runs[0].iter().zip(&runs[1]) {
            assert_eq!(game.0, hack.0, "delay {delay}: the entry's game cycle");
            assert!(boundary_of(&LOOP_GAME_BOUNDARIES, game.1).is_some());
            assert_eq!(
                boundary_of(&LOOP_GAME_BOUNDARIES, game.1),
                boundary_of(&LOOP_ZONE_BOUNDARIES, hack.1),
                "delay {delay}: {game:04X?} {hack:04X?}"
            );
        }
    }
}

/// Items 3 and 4: with the DMC fetching a byte every 432 cycles, the loop's turns start on the
/// same game cycles with the patch as without, from every phase: a fetch due on a charge's last
/// read halts it there and owes the read (the zone's next fetch no longer takes that halt held),
/// one due on a store's write waits for the next read as on the console (a `$5023` charge), and a
/// halt the zone's fetch takes after a write charge is the game's cycle.
#[test]
fn a_dmc_fetch_halts_the_charges_on_their_read_cycles_alone_and_costs_the_games_cycles() {
    let original = timed_image(0, &LOOP_GAME, &[0x40]);
    let (patched_game, zone) = loop_patched();
    let patched = timed_image(0, &patched_game, &[0x40]);
    for delay in 0..17 {
        let mut runs = Vec::new();
        for image in [&original, &patched] {
            let (mut cpu, mut bus) = timed_machine(image, &zone);
            // Rate 15 with the loop flag, one byte at $C000, playing.
            for (register, value) in [(0x4010, 0x4F), (0x4012, 0x00), (0x4013, 0x00), (0x4015, 0x10)] {
                bus.write(register, value);
            }
            for _ in 0..delay {
                bus.read(0x0000);
            }
            let mut turns = Vec::new();
            while turns.len() < 400 {
                let pc = cpu.pc;
                cpu.step(&mut bus);
                if cpu.pc == 0xE000 && pc != 0xE000 {
                    turns.push(bus.cycle_count());
                }
            }
            runs.push(turns);
        }
        let first = runs[0].iter().zip(&runs[1]).position(|(a, b)| a != b);
        assert_eq!(None, first, "delay {delay}: the turns' game cycles");
    }
}

/// Item 5: the console's reset puts the extension back to its power-on registers: locked, the
/// timeless zone off (`$5007`), no overclock, its RAM cleared, as a pack's reset path finds it at
/// power-on (it then unlocks it again itself).
#[test]
fn a_soft_reset_puts_the_extension_back_to_its_power_on_state() {
    let mut core = common::machine_with(&minimal_rom(0x01, None, None), "Minimal.nes");
    for byte in *b"WIDE" {
        core.write_memory(0x5000, byte);
    }
    core.write_memory(0x5007, 0x44);
    core.write_memory(0x5006, 12);
    core.write_memory(0x5200, 0x5A);
    assert_eq!(Some(0x44), core.bus().ppu().wide().read(0x5007));
    core.soft_reset();
    let wide = core.bus().ppu().wide();
    assert!(!wide.unlocked(), "locked again");
    assert_eq!((0, 0), (wide.layout(), wide.overclock()));
    for byte in *b"WIDE" {
        core.write_memory(0x5000, byte);
    }
    assert_eq!(Some(0), core.bus().ppu().wide().read(0x5200), "the RAM cleared");
}

/// The demo game's ROM (`zax-app/demo`, kept out of git), whose built-in hack pack runs its code
/// in the zone; `None` without it (the tests below then return early).
fn flappy() -> Option<Vec<u8>> {
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../zax-app/demo/FlappyZaxNes.nes");
    std::fs::read(path).ok()
}

fn flappy_core(image: &[u8], patches: bool) -> zax_nes::NesCore {
    let mut core = zax_nes::NesCore::new();
    core.set_builtin_patches(patches);
    assert!(core.load_rom(image, "FlappyZaxNes.nes").success);
    core.set_widescreen_margin(if patches { 64 } else { 0 });
    core
}

/// Item 5 with a pack: after the reset the pack's zone is booted again as at power-on (unlocked,
/// the zone on), with `$5007` and the overclock at their power-on values.
#[test]
fn a_soft_reset_boots_a_packs_zone_again_as_at_power_on() {
    let Some(image) = flappy() else {
        eprintln!("skipped: no FlappyZaxNes.nes in zax-app/demo");
        return;
    };
    let mut core = flappy_core(&image, true);
    for frame in 0..300 {
        core.run_frame(if (90..95).contains(&frame) { 0x08 } else { 0 });
    }
    let wide = core.bus_mut().ppu_mut().wide_mut();
    // From the zone with its data at $3000: the registers as the zone's code reaches them.
    wide.write(0x5006, 9);
    wide.write(0x5007, wide.layout() | 0x40);
    assert_eq!((0x40, 9), (wide.layout() & 0x40, wide.overclock()));
    core.soft_reset();
    let wide = core.bus().ppu().wide();
    assert!(wide.unlocked(), "booted again");
    assert_eq!(Some(0x80 | 0x40), wide.read(0x500B).map(|zone| zone & 0xC0), "the zone on");
    assert_eq!((0, 0), (wide.layout(), wide.overclock()));
}

/// Item 6: a state made with the pack and its overclock asked for, loaded without the pack, runs
/// the original game: the extension locked and no overclock left, whether the state carries the
/// ROM's image or restores onto the ROM loaded (that case kept the hack's extension).
#[test]
fn a_state_of_the_pack_loaded_without_it_keeps_no_overclock() {
    let Some(image) = flappy() else {
        return;
    };
    let mut core = flappy_core(&image, true);
    for frame in 0..200 {
        core.run_frame(if (90..95).contains(&frame) { 0x08 } else { 0 });
    }
    core.bus_mut().ppu_mut().wide_mut().write(0x5006, 30);
    assert_eq!(30, core.bus().ppu().wide().overclock());
    for with_image in [true, false] {
        let state = core.save_state(with_image).expect("a state");
        let mut without = flappy_core(&image, false);
        without.try_load_state(&state, 0).expect("the state loads");
        let wide = without.bus().ppu().wide();
        assert!(!wide.unlocked(), "image {with_image}: locked");
        assert_eq!(0, wide.overclock(), "image {with_image}: no overclock");
        without.run_frame(0);
        assert!(!without.bus().ppu().wide().stalling());
        // Loaded with the pack, the state keeps what it asked for.
        let mut with = flappy_core(&image, true);
        with.try_load_state(&state, 0).expect("the state loads");
        assert_eq!(30, with.bus().ppu().wide().overclock(), "image {with_image}: with the pack");
    }
}