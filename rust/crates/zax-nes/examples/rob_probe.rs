//! R&D probe (rd/rob): what does the screen do, frame by frame, while a R.O.B. game talks to
//! the robot? Prints the background palette and PPUMASK of every frame of a window where they
//! change, after a scripted input sequence.
//!
//! usage: `rob_probe` <rom.nes> <first frame> <last frame> [<frame>:<hex pad 1 byte>:<frames held>]...

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::print_stdout)]

use zax_nes::NesCore;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let image = std::fs::read(&args[1]).expect("rom");
    let first: u32 = args[2].parse().unwrap();
    let last: u32 = args[3].parse().unwrap();
    let presses: Vec<(u32, u16, u32)> = args[4..]
        .iter()
        .map(|p| {
            let mut it = p.split(':');
            (
                it.next().unwrap().parse().unwrap(),
                u16::from_str_radix(it.next().unwrap(), 16).unwrap(),
                it.next().unwrap().parse().unwrap(),
            )
        })
        .collect();
    let mut core = NesCore::new();
    let _ = core.load_rom(&image, "rob");
    let mut previous = String::new();
    for frame in 0..=last {
        let mut word = 0u16;
        for &(at, pad, held) in &presses {
            if frame >= at && frame < at + held {
                word |= pad;
            }
        }
        core.run_frame(word);
        if frame >= first {
            let palette = core.ppu().snapshot_palette();
            let vram = core.ppu().vram();
            let sum = |range: std::ops::Range<usize>| {
                vram[range].iter().fold(0u32, |acc, &byte| {
                    acc.wrapping_mul(31).wrapping_add(u32::from(byte))
                })
            };
            let state = format!(
                "{:02X} bg {:02X?} mask {:02X} ctrl {:02X} nt0 {:08X} nt1 {:08X}",
                palette[0],
                &palette[1..16],
                core.ppu().mask(),
                core.ppu().control(),
                sum(0..0x400),
                sum(0x400..0x800),
            );
            if state != previous {
                println!("{frame}: {state}");
                previous = state;
            }
        }
    }
}
