//! Controller ports and the Zapper byte (REQ-CORE-022, REQ-CORE-024, REQ-CORE-060,
//! REQ-CORE-061, REQ-CORE-062).

// Test indices are small: the narrowing casts cannot lose anything.
#![allow(clippy::cast_possible_truncation, clippy::unwrap_used)]

mod common;

use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::Arc;

use common::{loaded_core, machine_with, minimal, minimal_rom};
use zax_nes::cpu::CpuBus;
use zax_nes::input::{Accessory, ButtonBox, ControllerPortType, InputPorts, Multitap};
use zax_nes::{nes_colors, NesCore, ZapperPosition};

fn controller_reader_program() -> Vec<u8> {
    // LDA #$01 / STA $4016 / LDA #$00 / STA $4016: strobe the controllers.
    let mut program = vec![0xA9, 0x01, 0x8D, 0x16, 0x40, 0xA9, 0x00, 0x8D, 0x16, 0x40];
    for i in 0..8u8 {
        // LDA $4016 / AND #$01 / STA $0300+i
        program.extend([0xAD, 0x16, 0x40, 0x29, 0x01, 0x8D, i, 0x03]);
    }

    for i in 0..8u8 {
        // LDA $4017 / AND #$01 / STA $0310+i
        program.extend([0xAD, 0x17, 0x40, 0x29, 0x01, 0x8D, 0x10 + i, 0x03]);
    }

    // JMP $8000
    program.extend([0x4C, 0x00, 0x80]);
    program
}

/// A read on a cycle well past any strobe these tests write, so that a reload the `$4016`
/// write armed for the next put cycle has always landed (see `InputPorts::write`).
fn read(ports: &mut InputPorts, port: usize, open_bus: u8, light: bool) -> u8 {
    ports.read(port, open_bus, READ_CYCLE, |_| light)
}

/// The cycle [`read`] pretends to be on.
const READ_CYCLE: i64 = 1_000;

#[test]
fn req_core_022_input_word_0x0081_reads_a_then_right_on_port_one() {
    let image = minimal_rom(0x01, Some(&controller_reader_program()), None);
    let mut core = machine_with(&image, "Pads.nes");
    core.run_frame(0x0081);
    // Serial order: A, B, Select, Start, Up, Down, Left, Right.
    let expected = [1u8, 0, 0, 0, 0, 0, 0, 1];
    for (i, want) in expected.iter().enumerate() {
        assert_eq!(*want, core.read_memory(0x0300 + i as u16), "read {i}");
    }
}

#[test]
fn req_core_022_input_word_0x0800_presses_start_on_port_two() {
    let image = minimal_rom(0x01, Some(&controller_reader_program()), None);
    let mut core = machine_with(&image, "Pads.nes");
    core.run_frame(0x0800);
    // Bit 11 is bit 3 of port 2's byte: Start, the fourth bit read on $4017.
    let expected = [0u8, 0, 0, 1, 0, 0, 0, 0];
    for (i, want) in expected.iter().enumerate() {
        assert_eq!(*want, core.read_memory(0x0310 + i as u16), "read {i}");
    }

    // Port 1 saw nothing.
    for i in 0..8u16 {
        assert_eq!(0, core.read_memory(0x0300 + i));
    }
}

#[test]
fn req_core_022_the_ninth_read_and_the_ones_after_it_return_one() {
    let mut ports = InputPorts::new();
    ports.begin_frame(0x0000);
    ports.write(0x01, 10); // A get cycle: the reload lands on cycle 11.
    ports.write(0x00, 14);
    for _ in 0..8 {
        assert_eq!(0, read(&mut ports, 0, 0, false) & 0x01);
    }

    for _ in 0..4 {
        assert_eq!(1, read(&mut ports, 0, 0, false) & 0x01);
    }
}

/// `AccuracyCoin`'s `Controller Strobing` 3 and 4 (REQ-CORE-022): `DEC $4016` holds the strobe
/// high for exactly one cycle — `$41` on its fifth cycle, `$40` on its sixth — and the
/// controllers are reloaded only when the **sixth** cycle, the one the raised line is actually
/// high for, is a put cycle. A put cycle is an odd one in this core's numbering, so the reload
/// happens when the *raising* write lands on an even cycle; `AccuracyCoin` is what pins that
/// mapping, and `InputPorts::write` carries the ROM's cycle annotations.
///
/// Driven on the bus rather than on [`InputPorts`] alone, so that it pins the cycle `NesBus`
/// hands the port as well as the rule itself. The two writes land on consecutive cycles, which
/// is what the ROM's read-modify-write does.
#[test]
fn req_core_022_a_one_cycle_strobe_reloads_only_on_a_put_cycle() {
    // No buttons held, so a reloaded register reads eight zeroes and a register left depleted
    // by the reads before it reads eight ones (the ninth-read rule above).
    fn eight_bits_after_a_one_cycle_strobe(raise_on_even: bool) -> u8 {
        let (_cpu, mut bus) = loaded_core(None);
        bus.input_mut().begin_frame(0x0000);

        // Strobe the ordinary way — two writes four cycles apart, as every game does — and read
        // the eight bits out, which leaves the shift register depleted.
        bus.write(0x4016, 0x01);
        bus.write(0x4016, 0x00);
        for _ in 0..8 {
            bus.read(0x4016);
        }

        // Align so that the *next* cycle, the one the raising write lands on, has the wanted
        // parity.
        while ((bus.cycle_count() + 1) & 1 == 0) != raise_on_even {
            bus.tick();
        }

        // `DEC $4016`'s last two cycles, one after the other.
        bus.write(0x4016, 0x41);
        assert_eq!(
            raise_on_even,
            bus.cycle_count() & 1 == 0,
            "the raising write did not land where the test meant it to"
        );
        bus.write(0x4016, 0x40);

        let mut bits = 0u8;
        for i in 0..8 {
            bits |= (bus.read(0x4016) & 0x01) << i;
        }
        bits
    }

    // Test 3: the raising write is on a get cycle, so the line is high for the put cycle after
    // it and the controllers are strobed. The ROM's `ReadControllerInto50_and_A` must come back
    // with $00.
    assert_eq!(0x00, eight_bits_after_a_one_cycle_strobe(true));

    // Test 4: the raising write is on a put cycle, so the line is high only for a get cycle and
    // the reload it armed for the put cycle after that is taken back by the lowering write.
    // Nothing is strobed and the depleted register keeps answering 1 — the ROM requires $FF.
    assert_eq!(0xFF, eight_bits_after_a_one_cycle_strobe(false));
}

#[test]
fn req_core_022_frontend_action_bits_never_reach_the_core() {
    // The host strips the bits above $FF of a player's mask before composing the word
    // (SPEC-02 §4.4); the core only ever sees 16 bits, 8 per port.
    let mut ports = InputPorts::new();
    ports.begin_frame(0xFFFF);
    assert_eq!(0xFF, ports.port_byte(0));
    assert_eq!(0xFF, ports.port_byte(1));
}

#[test]
fn req_core_024_ports_default_to_controllers_and_can_be_switched() {
    let mut core = machine_with(&minimal(), "Minimal.nes");
    assert_eq!(Ok(ControllerPortType::Controller), core.port_type(0));
    assert_eq!(Ok(ControllerPortType::Controller), core.port_type(1));

    core.set_port_type(1, ControllerPortType::Zapper).unwrap();
    assert_eq!(Ok(ControllerPortType::Zapper), core.port_type(1));

    core.set_port_type(1, ControllerPortType::Controller)
        .unwrap();
    assert_eq!(Ok(ControllerPortType::Controller), core.port_type(1));
}

#[test]
fn req_core_024_an_out_of_range_port_is_rejected() {
    let mut core = NesCore::new();
    assert!(core.port_type(2).is_err());
    assert!(core.set_port_type(2, ControllerPortType::Zapper).is_err());

    let mut ports = InputPorts::new();
    assert!(ports.port_type(2).is_err());
    assert!(ports.set_port_type(2, ControllerPortType::Zapper).is_err());
}

#[test]
fn req_core_061_zapper_byte_is_trigger_in_bit_four_and_light_in_bit_three() {
    let mut ports = InputPorts::new();
    ports.set_port_type(1, ControllerPortType::Zapper).unwrap();
    // Trigger released (bit 4 = 1), aim off screen: no light, so bit 3 is 1 -> $18.
    ports.begin_frame(0x1000);
    ports
        .set_zapper_position(1, ZapperPosition::OFF_SCREEN)
        .unwrap();
    assert_eq!(0x18, read(&mut ports, 1, 0xFF, false));
    // Trigger pressed (bit 4 = 0), light seen: both bits clear -> $00.
    ports.begin_frame(0x0000);
    assert_eq!(0x00, read(&mut ports, 1, 0xFF, true));
    // Trigger released and light seen -> $10.
    ports.begin_frame(0x1000);
    assert_eq!(0x10, read(&mut ports, 1, 0xFF, true));
}

#[test]
fn req_core_061_a_zapper_read_does_not_advance_a_shift_register() {
    let mut ports = InputPorts::new();
    ports.set_port_type(1, ControllerPortType::Zapper).unwrap();
    ports.begin_frame(0x1000);
    for _ in 0..20 {
        assert_eq!(0x18, read(&mut ports, 1, 0x00, false));
    }
}

#[test]
fn req_core_024_switching_back_to_a_controller_restores_serial_reads() {
    let mut ports = InputPorts::new();
    ports.set_port_type(1, ControllerPortType::Zapper).unwrap();
    ports.begin_frame(0x0100); // Port 2 byte = $01: button A pressed, trigger pressed.
                               // Bit 4 of $01 is clear, so the Zapper byte is just "no light".
    assert_eq!(0x08, read(&mut ports, 1, 0x00, false));
    ports
        .set_port_type(1, ControllerPortType::Controller)
        .unwrap();
    ports.write(0x01, 10); // A get cycle: the reload lands on cycle 11.
    ports.write(0x00, 14);
    assert_eq!(1, read(&mut ports, 1, 0x00, false) & 0x01); // A.
    assert_eq!(0, read(&mut ports, 1, 0x00, false) & 0x01); // B.
}

#[test]
fn req_core_062_exactly_nine_of_the_sixty_four_colours_are_dark() {
    // SPEC-02 §5.4 asks for this to be checked exhaustively.
    let mut dark = Vec::new();
    for color in 0..nes_colors::COUNT {
        let color = color as u8;
        if nes_colors::is_dark(color) {
            dark.push(color);
        }

        assert_ne!(nes_colors::is_dark(color), nes_colors::is_light(color));
    }

    assert_eq!(9, dark.len());
    assert_eq!(
        vec![0x0D, 0x0E, 0x0F, 0x1E, 0x1F, 0x2E, 0x2F, 0x3E, 0x3F],
        dark
    );
    assert_eq!(nes_colors::DARK_COLORS.to_vec(), dark);
}

#[test]
fn req_core_062_the_aim_must_be_inside_the_image() {
    assert!(ZapperPosition::new(0, 0).is_on_screen());
    assert!(ZapperPosition::new(255, 239).is_on_screen());
    assert!(!ZapperPosition::new(256, 0).is_on_screen());
    assert!(!ZapperPosition::new(0, 240).is_on_screen());
    assert!(!ZapperPosition::new(-1, 0).is_on_screen());
    assert!(!ZapperPosition::OFF_SCREEN.is_on_screen());
}

#[test]
fn req_core_060_the_position_is_sampled_once_at_the_start_of_the_frame() {
    let mut core = machine_with(&minimal(), "Minimal.nes");
    core.set_port_type(1, ControllerPortType::Zapper).unwrap();

    let frame = Arc::new(AtomicI32::new(0));
    let queries = Arc::new(AtomicI32::new(0));
    let (source_frame, source_queries) = (Arc::clone(&frame), Arc::clone(&queries));
    core.set_zapper_position_source(Some(Box::new(move |port| {
        assert_eq!(1, port); // Only the Zapper port is queried.
        source_queries.fetch_add(1, Ordering::Relaxed);
        let frame = source_frame.load(Ordering::Relaxed);
        ZapperPosition::new(frame, frame + 1)
    })));

    for current in 0..5 {
        frame.store(current, Ordering::Relaxed);
        core.run_frame(0);
        assert_eq!(
            Ok(ZapperPosition::new(current, current + 1)),
            core.bus().input().zapper_position(1)
        );
    }

    assert_eq!(5, queries.load(Ordering::Relaxed));
}

/// A Bandai Hyper Shot (Space Shadow) keeps the Zapper's light and trigger on `$4017` and
/// answers its own buttons, a pad's without A, on D1 of `$4016`: the host gives them with player
/// one's, so D1 says what D0 does.
#[test]
fn a_hyper_shot_answers_its_buttons_on_d1_of_4016() {
    let serial = |ports: &mut InputPorts| -> Vec<u8> {
        ports.write(1, 10);
        ports.write(0, 14);
        (0..8).map(|_| read(ports, 0, 0x00, false)).collect()
    };
    let mut ports = InputPorts::new();
    ports.set_port_type(1, ControllerPortType::Zapper).unwrap();
    // Player one holds B and Start; the trigger is released.
    ports.begin_frame(0x100A);
    assert_eq!(vec![0, 1, 0, 1, 0, 0, 0, 0], serial(&mut ports));
    assert!(!ports.hyper_shot());
    ports.set_hyper_shot(true);
    assert_eq!(vec![0, 3, 0, 3, 0, 0, 0, 0], serial(&mut ports));
    // The gun's side is the Zapper's.
    assert_eq!(0x18, read(&mut ports, 1, 0xFF, false));
    // It stays plugged through a reset, as the devices of the ports do.
    ports.reset();
    assert!(ports.hyper_shot());
}

/// Strobes the ports, then reads `count` times on `port`.
fn strobed(ports: &mut InputPorts, port: usize, count: usize) -> Vec<u8> {
    ports.write(1, 10);
    ports.write(0, 14);
    (0..count).map(|_| read(ports, port, 0x00, false)).collect()
}

/// The Four Score: each port answers its own pad, then the pad of player three or four, then
/// its signature, then ones.
#[test]
fn a_four_score_answers_four_pads_and_its_signature() {
    let mut ports = InputPorts::new();
    ports.set_multitap(Multitap::FourScore);
    // Player one: A. Player two: B. Player three: Start. Player four: Right.
    ports.begin_frame(0x0201);
    ports.set_extra_pads(0x8008);
    let mut one = vec![1, 0, 0, 0, 0, 0, 0, 0];
    one.extend([0, 0, 0, 1, 0, 0, 0, 0]);
    one.extend([0, 0, 0, 1, 0, 0, 0, 0]);
    one.extend([1, 1]);
    assert_eq!(one, strobed(&mut ports, 0, 26));
    let mut two = vec![0, 1, 0, 0, 0, 0, 0, 0];
    two.extend([0, 0, 0, 0, 0, 0, 0, 1]);
    two.extend([0, 0, 1, 0, 0, 0, 0, 0]);
    two.extend([1, 1]);
    assert_eq!(two, strobed(&mut ports, 1, 26));
    // Without the adapter the ninth read is a one, as before.
    ports.set_multitap(Multitap::None);
    assert_eq!(vec![1, 0, 0, 0, 0, 0, 0, 0, 1, 1], strobed(&mut ports, 0, 10));
}

/// The Famicom's adapter: players three and four on D1 of the two ports, beside players one
/// and two on D0.
#[test]
fn the_famicom_adapter_answers_players_three_and_four_on_d1() {
    let mut ports = InputPorts::new();
    ports.set_multitap(Multitap::Famicom);
    assert_eq!(Multitap::Famicom, ports.multitap());
    ports.begin_frame(0x0201);
    ports.set_extra_pads(0x8009);
    // Player one's A with player three's A and Start.
    assert_eq!(vec![3, 0, 0, 2, 0, 0, 0, 0, 3], strobed(&mut ports, 0, 9));
    // Player two's B with player four's Right.
    assert_eq!(vec![0, 1, 0, 0, 0, 0, 0, 2, 3], strobed(&mut ports, 1, 9));
    // While the strobe is held, both lines show their button A.
    ports.write(1, 20);
    assert_eq!(3, read(&mut ports, 0, 0x00, false));
    // Pads given while it is held are taken at once.
    ports.set_extra_pads(0x0000);
    assert_eq!(1, read(&mut ports, 0, 0x00, false));
}

/// The Arkanoid paddle: its knob is a byte between 84 and 244, read inverted from its highest
/// bit, on D4 of `$4017` for the NES one and on D1 for the Famicom's, whose button is on
/// `$4016`.
#[test]
fn the_arkanoid_paddle_answers_its_knob_and_its_button() {
    let knob = |bits: &[u8], shift: u8| -> u8 {
        bits.iter()
            .take(8)
            .fold(0, |value, bit| (value << 1) | ((bit >> shift) & 1))
    };
    let mut ports = InputPorts::new();
    ports.set_accessory(Accessory::VausNes);
    assert_eq!(Accessory::VausNes, ports.accessory());
    ports.set_paddle(0.0, false);
    let bits = strobed(&mut ports, 1, 9);
    assert_eq!(!84_u8, knob(&bits, 4));
    assert!(bits.iter().all(|bit| bit & 0x08 == 0));
    // After its eight bits the knob answers ones.
    assert_eq!(0x10, bits[8] & 0x10);
    ports.set_paddle(1.0, true);
    let bits = strobed(&mut ports, 1, 8);
    assert_eq!(!244_u8, knob(&bits, 4));
    assert!(bits.iter().all(|bit| bit & 0x08 != 0));
    // Port 1 keeps its pad.
    ports.begin_frame(0x0001);
    assert_eq!(1, strobed(&mut ports, 0, 1)[0]);

    ports.set_accessory(Accessory::VausFamicom);
    ports.set_paddle(0.5, true);
    ports.begin_frame(0x0201);
    let bits = strobed(&mut ports, 1, 8);
    assert_eq!(!164_u8, knob(&bits, 1));
    // Pad 2 is still read beside the knob: its B is the second bit.
    assert_eq!(1, bits[1] & 1);
    // The button, beside pad 1's A.
    assert_eq!(3, strobed(&mut ports, 0, 1)[0]);
}

/// The Super NES mouse: 32 bits from the highest, latched when the strobe falls: a zero byte,
/// its buttons and its signature, then the vertical and the horizontal movement.
#[test]
fn the_snes_mouse_answers_what_it_moved_since_the_last_latch() {
    let word = |ports: &mut InputPorts| -> u32 {
        strobed(ports, 1, 32)
            .iter()
            .fold(0, |value, bit| (value << 1) | u32::from(bit & 1))
    };
    let mut ports = InputPorts::new();
    ports.set_accessory(Accessory::SnesMouse);
    ports.move_mouse(5, -3, 0b01);
    ports.move_mouse(2, 0, 0b01);
    // Left button, signature 1; 3 upwards; 7 to the right.
    assert_eq!(0x0041_8307, word(&mut ports));
    // Nothing moved since: the button alone, held, and the up bit kept from the last move.
    assert_eq!(0x0041_8000, word(&mut ports));
    ports.move_mouse(-500, 0, 0b10);
    assert_eq!(0x0081_80FF, word(&mut ports));
    assert_eq!(1, read(&mut ports, 1, 0x00, false));
    // A read while the strobe is held moves the sensitivity on: count 5 is 10 at the medium one.
    ports.write(1, 100);
    read(&mut ports, 1, 0x00, false);
    ports.write(0, 110);
    ports.move_mouse(5, 0, 0);
    let latched = (0..32)
        .map(|_| read(&mut ports, 1, 0x00, false))
        .fold(0_u32, |value, bit| (value << 1) | u32::from(bit & 1));
    ports.write(1, 120);
    ports.write(0, 130);
    let word2 = (0..32)
        .map(|_| read(&mut ports, 1, 0x00, false))
        .fold(0_u32, |value, bit| (value << 1) | u32::from(bit & 1));
    let _ = latched;
    assert_eq!(0x0011_000A, word2 & 0x00FF_00FF);
}

/// The mats: the Power Pad answers eight buttons on D3 and four on D4 of `$4017`, where each
/// button is depends on the side up; the Family Trainer answers the row `$4016` selects, a
/// held button a zero.
#[test]
fn the_mats_answer_their_twelve_buttons() {
    let mut ports = InputPorts::new();
    ports.set_accessory(Accessory::PowerPad { side_b: true });
    // Side B: button 1 is the second bit of D3, button 3 the second bit of D4.
    ports.set_mat(0b0101);
    let bits = strobed(&mut ports, 1, 9);
    let line = |mask: u8| -> Vec<u8> { bits.iter().map(|bit| u8::from(bit & mask != 0)).collect() };
    assert_eq!(vec![0, 1, 0, 0, 0, 0, 0, 0, 1], line(0x08));
    assert_eq!(vec![0, 1, 0, 0, 1, 1, 1, 1, 1], line(0x10));
    ports.set_accessory(Accessory::PowerPad { side_b: false });
    ports.set_mat(0b0100);
    assert_eq!(0x08, strobed(&mut ports, 1, 1)[0] & 0x18);

    ports.set_accessory(Accessory::FamilyTrainer { side_b: false });
    // Button 2, of the row the third output line selects.
    ports.set_mat(0b0010);
    ports.write(0b011, 30);
    assert_eq!((!0b0010 & 0x0F) << 1, read(&mut ports, 1, 0x00, false) & 0x1E);
    // Another row: nothing held, four ones.
    ports.write(0b110, 40);
    assert_eq!(0x1E, read(&mut ports, 1, 0x00, false) & 0x1E);
    // Two rows selected at once are read together: button 2 and button 5.
    ports.set_mat(0b0001_0010);
    ports.write(0b001, 45);
    assert_eq!((!0b0011 & 0x0F) << 1, read(&mut ports, 1, 0x00, false) & 0x1E);
    ports.set_mat(0b0010);
    // Side B turns the row round.
    ports.set_accessory(Accessory::FamilyTrainer { side_b: true });
    ports.write(0b011, 50);
    assert_eq!((!0b0100 & 0x0F) << 1, read(&mut ports, 1, 0x00, false) & 0x1E);
}

/// The Famicom's microphone answers on D2 of `$4016` while it hears something, and never on
/// `$4017`; the pad's own bit stays on D0.
#[test]
fn the_famicom_microphone_answers_on_d2_of_4016() {
    let mut ports = InputPorts::new();
    assert!(!ports.microphone());
    assert_eq!(0x00, read(&mut ports, 0, 0x00, false) & 0x04);
    ports.set_microphone(true);
    assert!(ports.microphone());
    assert_eq!(0x04, read(&mut ports, 0, 0x00, false) & 0x04);
    assert_eq!(0x00, read(&mut ports, 1, 0x00, false) & 0x04);
    // It is live input, not a device: a reset does not keep a breath.
    ports.set_microphone(false);
    assert_eq!(0x00, read(&mut ports, 0, 0x00, false) & 0x04);
}

/// nesdev, "Konami Hyper Shot": Run and Jump of player 1 then player 2 on D1 to D4 of
/// `$4017`, each pair while bit 1 (player 1) or bit 2 (player 2) of the last `$4016` write
/// is 0; the pads stay on D0.
#[test]
fn the_konami_hyper_shot_answers_on_d1_to_d4_of_4017() {
    let mut ports = InputPorts::new();
    assert_eq!(0x00, read(&mut ports, 1, 0x00, false) & 0x1E);
    // Player 1 runs, player 2 jumps.
    ports.set_konami_hyper_shot(Some(0b1001));
    assert_eq!(Some(0b1001), ports.konami_hyper_shot());
    ports.write(0, 10);
    assert_eq!(0x12, read(&mut ports, 1, 0x00, false) & 0x1E);
    assert_eq!(0x00, read(&mut ports, 0, 0x00, false) & 0x1E);
    // Player 1's pair off, then player 2's.
    ports.write(0x02, 20);
    assert_eq!(0x10, read(&mut ports, 1, 0x00, false) & 0x1E);
    ports.write(0x04, 30);
    assert_eq!(0x02, read(&mut ports, 1, 0x00, false) & 0x1E);
    ports.write(0x06, 40);
    assert_eq!(0x00, read(&mut ports, 1, 0x00, false) & 0x1E);
    ports.set_konami_hyper_shot(None);
    ports.write(0, 50);
    assert_eq!(0x00, read(&mut ports, 1, 0x00, false) & 0x1E);
}

/// The Coconuts pachinko controller: 16 bits on D1 of `$4016`, the pad's eight buttons in a
/// pad's order, then the lever inverted from its highest bit, then ones (MesenCE, MAME).
#[test]
fn the_pachinko_controller_answers_its_pad_then_its_lever_on_d1_of_4016() {
    let mut ports = InputPorts::new();
    assert_eq!(0, strobed(&mut ports, 0, 1)[0] & 0x02);
    ports.set_pachinko(Some(200));
    assert_eq!(Some(0x63), ports.pachinko());
    ports.set_pachinko(Some(0b0000_0101));
    // Player one holds B.
    ports.begin_frame(0x0002);
    let bits: Vec<u8> = strobed(&mut ports, 0, 18).iter().map(|bit| (bit >> 1) & 1).collect();
    assert_eq!(vec![0, 1, 0, 0, 0, 0, 0, 0], bits[..8]);
    // !0b0000_0101 from its highest bit: 1 1 1 1 1 0 1 0.
    assert_eq!(vec![1, 1, 1, 1, 1, 0, 1, 0], bits[8..16]);
    assert_eq!(vec![1, 1], bits[16..]);
    // D0 still has the pad.
    assert_eq!(0, strobed(&mut ports, 0, 2)[0] & 0x01);
    ports.set_pachinko(None);
    assert_eq!(0, strobed(&mut ports, 0, 1)[0] & 0x02);
}

/// Lot FNS-MODEM: the Famicom Network Controller, 24 bits on D1 of `$4016`: the pad's eight
/// buttons, then `0`-`9`, `*`, `#`, `.`, `C`, a 0 and 通信終了, then ones (nesdev wiki).
#[test]
fn the_network_controller_answers_its_pad_then_its_keypad_on_d1_of_4016() {
    let mut ports = InputPorts::new();
    // Keys 1, 9, C, and 通信終了; bit 14 is never read 1.
    ports.set_fns_keypad(Some(0b1110_0000_0000_0010 | (1 << 9)));
    assert_eq!(Some(0b1010_0010_0000_0010), ports.fns_keypad());
    // Player one holds Start.
    ports.begin_frame(0x0008);
    let bits: Vec<u8> = strobed(&mut ports, 0, 26).iter().map(|bit| (bit >> 1) & 1).collect();
    assert_eq!(vec![0, 0, 0, 1, 0, 0, 0, 0], bits[..8]);
    assert_eq!(
        vec![0, 1, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 0, 1],
        bits[8..24]
    );
    assert_eq!(vec![1, 1], bits[24..]);
    assert_eq!(1, strobed(&mut ports, 0, 4)[3] & 0x01, "D0 still has the pad");
    ports.set_fns_keypad(None);
    assert_eq!(0, strobed(&mut ports, 0, 1)[0] & 0x02);
}

/// A VT famiclone's pads answer 0 after their eighth bit (NintendulatorNRS
/// `StdPort_StdController::Read`, extended console types 5 and up).
#[test]
fn a_clones_pads_answer_zero_after_their_eighth_bit() {
    let mut ports = InputPorts::new();
    ports.set_clone_pads(true);
    ports.begin_frame(0x0001);
    let bits = strobed(&mut ports, 0, 12);
    assert_eq!(1, bits[0] & 0x01);
    assert!(bits[1..].iter().all(|bit| bit & 0x01 == 0));
    ports.set_clone_pads(false);
    assert_eq!(1, strobed(&mut ports, 0, 9)[8] & 0x01);
}

/// ABL Pinball's controller (NintendulatorNRS `c_e_ablpinball.cpp`): `$4016` D0 low for as many
/// reads as the plunger is drawn, then high once, over and over; D1 Select; `$4017` D0-D2 Start
/// and the flippers; the pads themselves no longer answer.
#[test]
fn abl_pinballs_controller_answers_its_plunger_and_its_buttons() {
    let mut ports = InputPorts::new();
    assert_eq!(1, zax_nes::input::abl_plunger_of(0.0));
    assert_eq!(
        zax_nes::input::ABL_PLUNGER_MAX,
        zax_nes::input::abl_plunger_of(1.0)
    );
    ports.set_abl_pinball(Some(3));
    assert_eq!(Some(3), ports.abl_pinball());
    // Player one holds A (the right flipper) and Select.
    ports.begin_frame(0x0005);
    let pulse: Vec<u8> = (0..9)
        .map(|_| read(&mut ports, 0, 0, false) & 0x01)
        .collect();
    assert_eq!(vec![1, 0, 0, 0, 1, 0, 0, 0, 1], pulse);
    assert_eq!(0x02, read(&mut ports, 0, 0, false) & 0x02);
    assert_eq!(0x04, read(&mut ports, 1, 0, false) & 0x07);
    assert!(!ports.abl_nudge());
    // Up: the nudge.
    ports.begin_frame(0x0010);
    assert!(ports.abl_nudge());
    ports.set_abl_pinball(None);
    assert!(!ports.abl_nudge());
}

/// The boxes of buttons on the expansion port, as MesenCE answers them on `$4017`.
#[test]
fn the_boxes_of_buttons_answer_on_4017() {
    // Party Tap: buttons 1-3 then 4-6 on D2-D4, then the detection value $14.
    let mut ports = InputPorts::new();
    ports.set_button_box(Some((ButtonBox::PartyTap, 0b10_0101)));
    let reads: Vec<u8> = strobed(&mut ports, 1, 3).iter().map(|value| value & 0x1C).collect();
    assert_eq!(vec![0b101 << 2, 0b100 << 2, 0x14], reads);

    // Exciting Boxing: bit 1 of $4016 picks the group, a held sensor reads 0.
    let mut ports = InputPorts::new();
    // Left hook (group 0, D1) and straight (group 1, D4).
    ports.set_button_box(Some((ButtonBox::ExcitingBoxing, 0b1000_0001)));
    ports.write(0x00, 10);
    assert_eq!(0x1C, read(&mut ports, 1, 0x00, false) & 0x1E);
    ports.write(0x02, 20);
    assert_eq!(0x0E, read(&mut ports, 1, 0x00, false) & 0x1E);

    // Jissen Mahjong: row 2 holds A to H from bit 7, serial on D1.
    let mut ports = InputPorts::new();
    // A and H held.
    ports.set_button_box(Some((ButtonBox::JissenMahjong, 0b1000_0001)));
    ports.write(0x05, 30);
    ports.write(0x04, 40);
    let bits: Vec<u8> = (0..8).map(|_| (read(&mut ports, 1, 0x00, false) >> 1) & 1).collect();
    assert_eq!(vec![1, 0, 0, 0, 0, 0, 0, 1], bits);
    // Row 3: Start (button 15) is bit 6.
    ports.set_button_box(Some((ButtonBox::JissenMahjong, 1 << 15)));
    ports.write(0x07, 50);
    ports.write(0x06, 60);
    let bits: Vec<u8> = (0..8).map(|_| (read(&mut ports, 1, 0x00, false) >> 1) & 1).collect();
    assert_eq!(vec![0, 0, 0, 0, 0, 0, 1, 0], bits);
}

/// The Oeka Kids tablet, as MesenCE answers it: a write with bit 0 clear latches the pen, each
/// rise of bit 1 with bit 0 set shifts it, `$4017` D3 is the inverted top bit while bit 1 is set
/// and D2 is set while it is clear.
#[test]
fn the_oeka_kids_tablet_shifts_its_pen_out_on_4017() {
    use zax_nes::input::Tablet;
    let mut ports = InputPorts::new();
    // x 248 -> (256 / 256 * 240) = 240 = 0b1111_0000: its top bit is 1.
    ports.set_tablet(Some(Tablet { x: 248, y: 14, touch: true, click: false }));
    ports.write(0x00, 10);
    ports.write(0x01, 20);
    assert_eq!(0x04, read(&mut ports, 1, 0x00, false) & 0x0C);
    ports.write(0x03, 30);
    let first = read(&mut ports, 1, 0x00, false) & 0x0C;
    let mut bits = vec![first];
    for cycle in 0..17 {
        ports.write(0x01, 40 + cycle * 2);
        ports.write(0x03, 41 + cycle * 2);
        bits.push(read(&mut ports, 1, 0x00, false) & 0x0C);
    }
    // The stream is x (8 bits), y (8 bits), touch, click, inverted on D3.
    let stream: Vec<u8> = bits.iter().map(|value| u8::from(*value == 0)).collect();
    assert_eq!(vec![1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0], stream);
    ports.set_tablet(None);
    assert_eq!(0, read(&mut ports, 1, 0x00, false) & 0x0C);
}

/// ASCII's Turbo File: bit 1 clear rewinds, a fall of bit 2 writes bit 0 and moves on, `$4017`
/// D2 reads the bit at the position (MesenCE).
#[test]
fn the_turbo_file_writes_and_reads_its_bits() {
    let mut ports = InputPorts::new();
    ports.set_turbo_file(Some(&[]));
    // Rewind, then write 1, 0, 1 (bit 1 kept set, bit 2 falling each time).
    ports.write(0x00, 10);
    for (index, bit) in [1_u8, 0, 1].into_iter().enumerate() {
        let cycle = 20 + i64::try_from(index).unwrap_or(0) * 4;
        ports.write(0x06 | bit, cycle);
        ports.write(0x02 | bit, cycle + 2);
    }
    assert_eq!(Some(0b101), ports.turbo_file().map(|file| file[0]));
    // Rewind and read back.
    ports.write(0x04, 40);
    assert_eq!(0x04, read(&mut ports, 1, 0x00, false) & 0x04);
    ports.set_turbo_file(None);
    assert_eq!(0, read(&mut ports, 1, 0x00, false) & 0x04);
}
