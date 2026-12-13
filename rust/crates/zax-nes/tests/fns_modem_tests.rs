//! Lot FNS-MODEM: the Famicom Network System's communication controller, driven through the
//! board's `$40D0-$40D3` exactly as a cartridge's driver does (the sequence of FCNS-Messenger's
//! `cpu2_drv.s`, MIT, which talks to a real CPU2).
#![cfg(feature = "board-fns")]
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use common::mapper_fixture::{MapperMachine, MapperRom};
use zax_nes::cartridges::mappers::{LineEvent, LineRequest};
use zax_nes::cpu::CpuBus;
use zax_nes::NesCore;

/// Spins of the driver's waits before it gives up (its own bound is about 435 ms).
const SPINS: usize = 20_000;

fn fns() -> NesCore {
    let image = MapperRom::new(1)
        .prg(16)
        .chr(0)
        .submapper(6)
        .battery()
        .image();
    let mut core = NesCore::new();
    let load = core.load_rom(&image, "fns.nes");
    assert!(load.success, "{:?}", load.error);
    core
}

fn tick(core: &mut NesCore, cycles: usize) {
    for _ in 0..cycles {
        core.bus_mut().tick();
    }
}

fn ack(core: &mut NesCore) -> u8 {
    core.bus_mut().read(0x40D3)
}

/// Waits (a cycle a spin) until `test` holds on `$40D3`.
fn wait(core: &mut NesCore, test: impl Fn(u8) -> bool) -> bool {
    for _ in 0..SPINS {
        if test(ack(core)) {
            return true;
        }
        tick(core, 1);
    }
    false
}

/// `hw_init` of FCNS-Messenger: CPU2's reset released (`$40B1` D3 clear), then its boot.
fn bring_up(core: &mut NesCore) {
    core.mapper_write(0x40B1, 0xFF);
    core.mapper_write(0x40D3, 0xFF);
    core.mapper_write(0x40B1, 0xF7);
    tick(core, 80_000);
}

/// `cpu2_send_raw`: the Famicom sends `[command][count][0][data]`.
fn send(core: &mut NesCore, command: u8, data: &[u8]) -> Result<(), &'static str> {
    let idle = |v: u8| v & 0xC0 == 0xC0;
    if !wait(core, idle) {
        return Err("busy");
    }
    core.mapper_write(0x40D3, 0x7F);
    if !idle(ack(core)) {
        core.mapper_write(0x40D3, 0xFF);
        return Err("F3");
    }
    core.mapper_write(0x40D3, 0x3F);
    if !wait(core, |v| v & 0x80 == 0) {
        core.mapper_write(0x40D3, 0xFF);
        return Err("F4");
    }
    core.mapper_write(0x40D0, command);
    core.mapper_write(0x40D1, u8::try_from(data.len()).unwrap());
    core.mapper_write(0x40D2, 0);
    let mut shake = 0xBFu8;
    core.mapper_write(0x40D3, shake);
    for chunk in data.chunks(3) {
        let want = shake & 0x80;
        if !wait(core, |v| v & 0x80 == want) {
            core.mapper_write(0x40D3, 0xFF);
            return Err("F5");
        }
        for (i, &byte) in chunk.iter().enumerate() {
            core.mapper_write(0x40D0 + u16::try_from(i).unwrap(), byte);
        }
        shake ^= 0x80;
        core.mapper_write(0x40D3, shake);
    }
    let want = shake & 0x80;
    if !wait(core, |v| v & 0x80 == want) {
        core.mapper_write(0x40D3, 0xFF);
        return Err("F6");
    }
    core.mapper_write(0x40D3, 0xFF);
    Ok(())
}

/// `cpu2_recv_raw`: a response `[command, count, parameter, data...]`, `None` when CPU2 has
/// none.
fn receive(core: &mut NesCore) -> Option<Vec<u8>> {
    if ack(core) & 0xC0 != 0 {
        return None;
    }
    core.mapper_write(0x40D3, 0x7F);
    assert!(wait(core, |v| v & 0x80 != 0), "E3");
    let mut response = vec![
        core.bus_mut().read(0x40D0),
        core.bus_mut().read(0x40D1),
        core.bus_mut().read(0x40D2),
    ];
    let mut shake = 0xFFu8;
    core.mapper_write(0x40D3, shake);
    let count = usize::from(response[1]);
    while response.len() < 3 + count {
        let mine = shake & 0x80;
        assert!(wait(core, |v| v & 0x80 != mine), "E4");
        for address in 0x40D0..=0x40D2u16 {
            if response.len() < 3 + count {
                response.push(core.bus_mut().read(address));
            }
        }
        shake ^= 0x80;
        core.mapper_write(0x40D3, shake);
    }
    assert!(wait(core, |v| v & 0xC0 == 0xC0), "E5");
    core.mapper_write(0x40D3, 0xFF);
    Some(response)
}

fn modem(core: &mut NesCore) -> &mut zax_nes::cartridges::mappers::FnsModem {
    core.fns_modem().expect("a Famicom Network System board")
}

/// The pass of FCNS-Messenger's set-up: `$65` audio, `$60` a bare pipe, then `$00` the dial.
fn dial(core: &mut NesCore, config: [u8; 6]) {
    send(core, 0x65, &[0x01, 0x00]).unwrap();
    send(core, 0x60, &config).unwrap();
    send(core, 0x00, b"B1 15555555555").unwrap();
    assert_eq!(
        vec![LineRequest::Dial("115555555555".into())],
        modem(core).take_requests()
    );
}

#[test]
fn cpu2_is_busy_in_reset_and_idle_after_its_boot() {
    let mut core = fns();
    assert_eq!(0x80, ack(&mut core) & 0xC0, "held in reset");
    core.mapper_write(0x40B1, 0xF7);
    assert_eq!(0x80, ack(&mut core) & 0xC0, "booting");
    tick(&mut core, 80_000);
    assert_eq!(0xC0, ack(&mut core) & 0xC0);
    assert_eq!(None, receive(&mut core));
}

/// `$03`: revision and status, as a real CPU2 (ROM revision 3) answers it at power-on.
#[test]
fn cpu2_answers_its_revision() {
    let mut core = fns();
    bring_up(&mut core);
    send(&mut core, 0x03, &[]).unwrap();
    assert_eq!(
        Some(vec![
            0x83, 0x0A, 0x00, 0x03, 0x0C, 0xAF, 0xA1, 0xFB, 0xFE, 0x00, 0x0D, 0x00, 0x00
        ]),
        receive(&mut core)
    );
    assert_eq!(None, receive(&mut core));
}

/// A send while a response waits fails busy, as the drivers expect ("drain first").
#[test]
fn cpu2_holds_the_mailbox_while_a_response_waits() {
    let mut core = fns();
    bring_up(&mut core);
    send(&mut core, 0x03, &[]).unwrap();
    assert_eq!(Err("busy"), send(&mut core, 0x03, &[]));
    assert!(receive(&mut core).is_some());
    send(&mut core, 0x03, &[]).unwrap();
}

/// `$40` outside a call is refused: `E1 03 00 00 40 <first byte>`.
#[test]
fn cpu2_refuses_a_command_out_of_its_mode() {
    let mut core = fns();
    bring_up(&mut core);
    send(&mut core, 0x40, b"AB").unwrap();
    assert_eq!(
        Some(vec![0xE1, 0x03, 0x00, 0x00, 0x40, b'A']),
        receive(&mut core)
    );
}

/// A whole call: dial, connection, data both ways at 1200 bit/s, the far end hanging up.
#[test]
fn cpu2_carries_a_call() {
    let mut core = fns();
    bring_up(&mut core);
    dial(&mut core, [0x01, 0x80, 0, 0, 0, 0]);
    assert_eq!(None, receive(&mut core));
    modem(&mut core).line_event(LineEvent::Connected);
    assert_eq!(Some(vec![0x80, 0x01, 0x00, 0x00]), receive(&mut core));

    send(&mut core, 0x40, b"HELLO\x03").unwrap();
    tick(&mut core, 7 * 14_915);
    assert_eq!(b"HELLO\x03".to_vec(), modem(&mut core).take_tx());

    modem(&mut core).push_rx(b"\xFFHI\x03MORE");
    tick(&mut core, 9 * 14_915);
    assert_eq!(
        Some(vec![0xC0, 0x04, 0x00, 0xFF, b'H', b'I', 0x03]),
        receive(&mut core)
    );
    assert_eq!(None, receive(&mut core), "no terminator yet");

    // The line drops: what came in without its terminator is handed over first.
    modem(&mut core).line_event(LineEvent::Closed);
    assert_eq!(
        Some(vec![0xC0, 0x04, 0x00, b'M', b'O', b'R', b'E']),
        receive(&mut core)
    );
    assert_eq!(Some(vec![0xE0, 0x01, 0x00, 0x00]), receive(&mut core));
    send(&mut core, 0x40, b"X").unwrap();
    assert_eq!(0xE1, receive(&mut core).unwrap()[0], "no call any more");
}

/// `$85` bit 7 clear: the call is up only once the far end sent "COM" (Super Mario Club's
/// server sends `\r\nCOM\r\n`).
#[test]
fn cpu2_waits_for_com() {
    let mut core = fns();
    bring_up(&mut core);
    dial(&mut core, [0x01, 0x00, 0, 0, 0, 0]);
    modem(&mut core).line_event(LineEvent::Connected);
    tick(&mut core, 3 * 14_915);
    assert_eq!(None, receive(&mut core));
    modem(&mut core).push_rx(b"\r\nCOM\r\n");
    tick(&mut core, 8 * 14_915);
    assert_eq!(Some(vec![0x80, 0x01, 0x00, 0x00]), receive(&mut core));
}

/// A failed dial reports its status, and `$61` gives up a dial without a response.
#[test]
fn cpu2_reports_a_failed_call_and_aborts() {
    let mut core = fns();
    bring_up(&mut core);
    dial(&mut core, [0x01, 0x80, 0, 0, 0, 0]);
    modem(&mut core).line_event(LineEvent::Failed(0x09));
    assert_eq!(Some(vec![0x80, 0x01, 0x00, 0x09]), receive(&mut core));

    dial(&mut core, [0x01, 0x80, 0, 0, 0, 0]);
    send(&mut core, 0x61, &[]).unwrap();
    assert_eq!(vec![LineRequest::HangUp], modem(&mut core).take_requests());
    assert_eq!(None, receive(&mut core));
}

/// `$02` waits for a call; `$01` hangs one up with `$81`.
#[test]
fn cpu2_answers_and_hangs_up() {
    let mut core = fns();
    bring_up(&mut core);
    send(&mut core, 0x02, &[0x03, 0x02]).unwrap();
    assert_eq!(vec![LineRequest::Answer], modem(&mut core).take_requests());
    modem(&mut core).line_event(LineEvent::Connected);
    assert_eq!(Some(vec![0x82, 0x01, 0x00, 0x00]), receive(&mut core));
    send(&mut core, 0x01, &[0x01]).unwrap();
    assert_eq!(vec![LineRequest::HangUp], modem(&mut core).take_requests());
    assert_eq!(Some(vec![0x81, 0x01, 0x00, 0x00]), receive(&mut core));
}

/// `$12`: CRC-16 with the polynomial in reciprocal form; `$8005` (`$40 $03`) over "123456789"
/// from 0 is the CRC-16/ARC check value `$BB3D`.
#[test]
fn cpu2_computes_its_crc() {
    let mut core = fns();
    bring_up(&mut core);
    let mut message = vec![0x00, 0x40, 0x03];
    message.extend_from_slice(b"123456789");
    send(&mut core, 0x12, &message).unwrap();
    assert_eq!(Some(vec![0x92, 0x02, 0x00, 0xBB, 0x3D]), receive(&mut core));
}

/// The controller's state survives a savestate, a response half read included.
#[test]
fn cpu2_state_round_trips() {
    let mut core = fns();
    bring_up(&mut core);
    send(&mut core, 0x03, &[]).unwrap();
    let state = core.save_state(true).unwrap();
    let first = receive(&mut core);
    core.try_load_state(&state, 0).unwrap();
    assert_eq!(first, receive(&mut core));
}
