//! Lot CONTROLLER, phase P3: the short notices of the devices, shown in the notification area.
//!
//! - a game starts with an accessory plugged: "Duck Hunt · Zapper plugged into port 2 · aim:
//!   stick of Xbox Controller";
//! - the game expects a gun and none aims (the Zapper is left on the system pointer, or its
//!   gun or pad is not there): "This game expects a light gun: the mouse aims";
//! - a pad starts playing a player: "Controller 8BitDo plugged in · plays P2".
//!
//! Only texts are made here, from what the caller found of the devices.

use zax_platform::input::GamepadHub;

use super::zapper_aim::{AimDevice, ZapperAimer};
use super::InputBindings;
use crate::ui::strings;

/// The device that aims the Zapper of each port now, none for a port without one (`zappers`):
/// each Zapper as `bindings` set it, among the pads of `hub` (the pad of each player in
/// `player_pads`) and the system's `RawInput` devices.
pub fn zapper_aims(
    zappers: [bool; 2],
    bindings: &InputBindings,
    aimer: &mut ZapperAimer,
    hub: &dyn GamepadHub,
    player_pads: [Option<&str>; 2],
) -> [Option<AimDevice>; 2] {
    [0, 1].map(|port| {
        zappers[port].then(|| {
            let config = bindings.zapper_of_port(port, zappers);
            aimer.aim_device(config, hub, player_pads)
        })
    })
}

/// How the device that aims a Zapper is named in a notice; nothing for the system pointer.
fn aim_text(device: &AimDevice) -> Option<String> {
    match device {
        AimDevice::Pointer | AimDevice::Missing => None,
        AimDevice::Raw(Some(name)) if !name.is_empty() => Some(strings::format(
            &strings::get("notice.aim.raw"),
            &[name.as_str()],
        )),
        AimDevice::Raw(_) => Some(strings::get("notice.aim.raw_any")),
        AimDevice::Stick(name) => Some(strings::format(
            &strings::get("notice.aim.stick"),
            &[name.as_str()],
        )),
        AimDevice::Remote(name) => Some(strings::format(
            &strings::get("notice.aim.remote"),
            &[name.as_str()],
        )),
    }
}

/// The notice of the devices of the game `title`: `aims` holds, for each port with a Zapper,
/// the device that aims it. Nothing for a game with no accessory.
#[must_use]
pub fn ports_notice(title: &str, aims: &[Option<AimDevice>; 2]) -> Option<String> {
    let zappers: Vec<(usize, &AimDevice)> = aims
        .iter()
        .enumerate()
        .filter_map(|(port, aim)| aim.as_ref().map(|aim| (port, aim)))
        .collect();
    if zappers.is_empty() {
        return None;
    }
    // A Zapper the mouse aims: the game expects a gun, and the player is told what aims.
    if zappers.iter().any(|(_, aim)| aim.is_the_pointer()) {
        return Some(strings::get("notice.ports.gun_missing"));
    }
    let mut texts: Vec<String> = zappers
        .iter()
        .filter_map(|(_, aim)| aim_text(aim))
        .collect();
    texts.dedup();
    let aim = texts.join(" / ");
    Some(match zappers.as_slice() {
        [(port, _)] => strings::format(
            &strings::get("notice.ports.zapper"),
            &[title, &(port + 1).to_string(), &aim],
        ),
        _ => strings::format(&strings::get("notice.ports.zappers"), &[title, &aim]),
    })
}

/// The notice of the game paused because the pad of `player` (0 or 1) was unplugged.
#[must_use]
pub fn unplugged_notice(player: usize) -> String {
    strings::format(
        &strings::get("notice.pad.unplugged"),
        &[&(player + 1).to_string()],
    )
}

/// The notice of the pad `name` that starts playing `player` (0 or 1).
#[must_use]
pub fn pad_notice(name: &str, player: usize) -> String {
    strings::format(
        &strings::get("notice.pad.plugged"),
        &[name, &(player + 1).to_string()],
    )
}
