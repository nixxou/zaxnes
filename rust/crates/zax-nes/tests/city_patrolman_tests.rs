//! Lot UM6578: City Patrolman's gun takes its trigger from port 2's Zapper byte, which reads as
//! the port does: bit 4 set while the trigger is released (owner's test of 0.7.0, 2026-12-19:
//! the gun fired by itself while the mouse moved).
#![allow(clippy::unwrap_used)] // test code

use zax_nes::input::{ControllerPortType, InputPorts, ZapperPosition};

/// The 19 bits the game shifts out of `$4016` after a latch, with port 2's byte `zapper`.
fn latched(zapper: u8) -> u32 {
    let mut ports = InputPorts::new();
    ports.set_port_type(1, ControllerPortType::Zapper).unwrap();
    ports.set_city_patrolman(true);
    ports
        .set_zapper_position(1, ZapperPosition::new(100, 80))
        .unwrap();
    ports.begin_frame(u16::from(zapper) << 8);
    ports.write(0x02, 10_000);
    let mut word = 0;
    for pair in 0..10 {
        word |= u32::from(ports.read(0, 0, 10_001, |_| false) & 0x03) << (2 * pair);
    }
    word
}

#[test]
fn a_released_trigger_is_no_shot() {
    // 0x10: what a Zapper port reads with the trigger released.
    let word = latched(0x10);
    assert_eq!(0, word & (1 << 16), "trigger");
    assert_eq!(0, word & (1 << 17), "reload");
    assert_ne!(0, word & (1 << 18), "on screen");
}

#[test]
fn a_pulled_trigger_is_a_shot() {
    let word = latched(0x00);
    assert_ne!(0, word & (1 << 16), "trigger");
    assert_eq!(0, word & (1 << 17), "reload");
}
