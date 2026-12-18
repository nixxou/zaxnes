//! Lot FD-SMOOTH: Former Dawn's camera across, for the smooth scrolling (no margins).
//!
//! Former Dawn (Something Nerdy Studios, MXM-1 board, mapper 800) keeps its camera in whole
//! pixels and walks it two pixels every three frames, which shows as steps of 1, 1 and 0: the
//! judder of its scrolling. It keeps no fraction of a pixel, but the beat is the game's own
//! frame counter modulo 3, so the fraction can be worked out. Found in the game's CPU RAM on
//! movies of the Mesen build (lot FD-SMOOTH, 2026-12-18):
//!
//! * `$85` is the camera's pixels across, the scroll of the next picture (the RAM is a frame
//!   ahead of the picture, as in every game that writes its scroll in its NMI), in 994 frames
//!   of 996; `$8A` and `$90` hold copies. Its high byte was not found (no room of the movies
//!   went past 255), so the pixels are the low byte's: a camera crossing 256 reads as a jump,
//!   which the smooth scrolling leaves out as it does a room changed;
//! * `$05E4` goes 0, 2, 1, 0... every frame. Walking, the camera moves one pixel from a read
//!   with the phase 0 or 2 to the next, none from a read with the phase 1;
//! * `$0049` is where the hero faces (1 right, 0 left), `$005A` the directions held (bit 3
//!   right, bit 2 left, as the game keeps them).
//!
//! With the camera moving right, its reads are `x + 2/3` (phase 0), `x + 1 + 1/3` (phase 2),
//! `x + 2` (phase 1): the pixels a read gives and the fraction its phase gives make even steps of
//! two thirds. Left, the same backwards: 0, 1/3 and 2/3. The camera is moving when a direction is
//! held and its pixels moved on one of the last two reads (they move on two reads of three): on
//! a camera at rest (the hero walking where the camera does not follow him, or standing) the
//! fraction is 0 and the picture still. On the two movies checked, 461 steps of 470 come out at
//! exactly two thirds of a pixel; the others are the walk's first and last steps.

use super::{BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder};

/// The decoder.
pub struct FormerDawn;

/// CRC-32 of the ROM's data, NES 2.0 header excluded: the Mesen build of the demo, v3.2
/// (`former_dawn_demo_v3_2_mesen.nes`).
pub const SOURCE_CRC: u32 = 0x6A92_7AE7;

const CAMERA_X: u16 = 0x0085;
const BEAT: u16 = 0x05E4;
const FACING: u16 = 0x0049;
const HELD: u16 = 0x005A;
const HELD_SIDEWAYS: u8 = 0x0C;

/// Two thirds and one third of a pixel, in 256ths.
const TWO_THIRDS: u8 = 171;
const ONE_THIRD: u8 = 85;

impl MarginDecoder for FormerDawn {
    fn decode_row(
        &self,
        _memory: &DecoderMemory<'_>,
        _row: &BackgroundRow,
        _columns: &mut dyn Iterator<Item = i32>,
        _out: &mut Vec<DecodedTile>,
    ) -> bool {
        false
    }

    fn camera_position(&self, memory: &DecoderMemory<'_>) -> Option<(i32, u8)> {
        Some((i32::from(memory.ram(CAMERA_X)), 0))
    }

    fn camera_position_seen(
        &self,
        memory: &DecoderMemory<'_>,
        previous: [Option<i32>; 2],
    ) -> Option<(i32, u8)> {
        let pixels = i32::from(memory.ram(CAMERA_X));
        Some((pixels, fraction(memory, pixels, previous)))
    }
}

/// The camera's fraction of a pixel at a read whose pixels are `pixels`, the two reads before it
/// `previous`.
fn fraction(memory: &DecoderMemory<'_>, pixels: i32, previous: [Option<i32>; 2]) -> u8 {
    let [Some(last), Some(before)] = previous else {
        return 0;
    };
    let held = memory.ram(HELD) & HELD_SIDEWAYS != 0;
    if !held || (pixels == last && last == before) {
        return 0;
    }
    let right = memory.ram(FACING) != 0;
    match (right, memory.ram(BEAT)) {
        (true, 0) | (false, 1) => TWO_THIRDS,
        (_, 2) => ONE_THIRD,
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn memory(ram: &[u8]) -> DecoderMemory<'_> {
        DecoderMemory { ram, prg_ram: &[], prg_rom: &[], nametable: &|_| 0, nametable_written: &|_| 0 }
    }

    /// The camera walking right then left on the game's beat: its reads, fractions added, step
    /// by two thirds of a pixel.
    #[test]
    fn the_beat_makes_even_steps() {
        for (right, held, step) in [(1u8, 0x08u8, 1i32), (0, 0x04, -1)] {
            let mut ram = vec![0u8; 0x800];
            let (mut pixels, mut history) = (100i32, [Some(100), Some(100)]);
            let mut shown = Vec::new();
            for frame in 0..30usize {
                let beat = [0u8, 2, 1][frame % 3];
                ram[usize::from(CAMERA_X)] = u8::try_from(pixels).unwrap();
                ram[usize::from(BEAT)] = beat;
                ram[usize::from(FACING)] = right;
                ram[usize::from(HELD)] = held;
                let (read, fraction) = FormerDawn.camera_position_seen(&memory(&ram), history).unwrap();
                shown.push(f64::from(read) + f64::from(fraction) / 256.0);
                history = [Some(read), history[0]];
                if beat != 1 {
                    pixels += step;
                }
            }
            for pair in shown[3..].windows(2) {
                let third = (pair[1] - pair[0]) * 3.0;
                assert!((third - f64::from(2 * step)).abs() < 0.02, "{shown:?}");
            }
        }
    }

    #[test]
    fn a_camera_at_rest_has_no_fraction() {
        let mut ram = vec![0u8; 0x800];
        ram[usize::from(CAMERA_X)] = 40;
        ram[usize::from(HELD)] = 0x08;
        ram[usize::from(FACING)] = 1;
        for beat in [0u8, 1, 2] {
            ram[usize::from(BEAT)] = beat;
            let read = FormerDawn.camera_position_seen(&memory(&ram), [Some(40), Some(40)]);
            assert_eq!(read, Some((40, 0)));
        }
    }
}
