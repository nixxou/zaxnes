//! The V.R. Technology VT02/VT03/VT09 PPU of the `OneBus` famiclones (lot NES20DB step 7b).
//!
//! `NintendulatorNRS` (`src-main/src/OneBus.cpp`, `PPU_OneBus::RunNoSkip`, `IntRead`, `IntWrite`,
//! `PPU_VT03::GetPalIndex`; `GFX.cpp`'s VT03 palette; read, not copied) is the reference. Over
//! the 2C02 the chip adds, from `$2010`:
//!
//! * D1 `BK16EN`, D2 `SP16EN`: 4 bpp background and sprites, planes 2-3 fetched from the
//!   pattern space's high half (`$C000`/`$E000`) and landing in bits 5-6 of the pixel;
//! * D0 `PIX16EN`: 4 bpp sprites 16 pixels wide;
//! * D4 `BKEXTEN`: the attribute's two bits are background address bits 10-11 (EVA) instead
//!   of a palette; D3 `SPEXTEN`: sprite attribute D2-D4 are its address bits 10-12;
//! * D7 `COLCOMP`: the palette's two halves make a 12-bit colour (`$3F80+n` high, `$3F00+n`
//!   low), an NTSC-style hue/luma/chroma triplet decoded by [`vt03_rgb`].
//!
//! The pattern space is the chip's (`Mapper::vt_chr`); the palette is 256 bytes, a write to an
//! entry whose index has no bit of `$63` copying itself to `index ^ $10`. A pixel is opaque when
//! its code has a bit of `$63`. The 2C02's timing (vblank, NMI, the odd frame's skipped dot,
//! `$2000`-`$2006`) is the 2C02's own code; the fetches, the pixels and `$2007` are this file's,
//! one dot at a time for a `OneBus` game alone (`BoardKind::VT`). It fills no tile records: the
//! 3D view shows the flat picture.
//!
//! Each pixel also goes to a second frame ([`Ppu2C02::vt_frame`]): the NES colour index, or with
//! `COLCOMP` the 12-bit colour, for the hosts that show the chip's colours; the index frame
//! takes the nearest of the 64 NES colours there (FIDELITY-LEADS NS12).
use super::{Cart, Ppu2C02, VISIBLE_SCANLINES};
use crate::cartridges::mappers::Mapper;
use crate::cartridges::BoardKind;
use crate::state::{InvalidState, StateReader, StateWriter};

/// One background line: the two prefetched tiles of the line before at 0-15, the line's 32
/// tiles from 16, room for the fine scroll.
const TILE_LINE: usize = 16 + 256 + 16;

/// In [`Ppu2C02::vt_frame`], the flag of a colour of the chip's own (the low 24 bits, `0xRRGGBB`);
/// without it the entry is a NES colour index.
pub const VT_COLOR: u32 = 0x0100_0000;

/// Which V.R. Technology chip draws: the VT02/VT03/VT09's NTSC-decoded 12-bit colours, or the
/// VT32's RGB 4-4-4 ones (NES 2.0 extended console type 9).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum VtChip {
    #[default]
    Vt03,
    Vt32,
    /// The VT369 (console type 10): RGB 5-5-5 colours, and its enhanced mode (`$201E` D3).
    Vt369,
}

/// The RGB (`0x00RRGGBB`) of a VT369 15-bit colour: D10-D14 red, D5-D9 green, D0-D4 blue
/// (`GFX.cpp`'s VT369 palette).
#[must_use]
pub fn vt369_rgb(color: u16) -> u32 {
    let channel = |shift: u16| u32::from((color >> shift) & 0x1F) * 0xFF / 0x1F;
    (channel(10) << 16) | (channel(5) << 8) | channel(0)
}

/// A sprite of the VT369's enhanced mode (`VT369Sprite`, `VT369SpriteHi`): its pixel codes, its
/// width (0: `$201D` D1's 8 or 16, read as it draws), X (-256..256), whether it hides behind the
/// background and whether it is sprite 0.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Vt369Sprite {
    pixels: [u8; 32],
    width: u8,
    x: i16,
    behind: bool,
    zero: bool,
}

/// The pattern sources of [`Mapper::vt_rom`]: the VT369's relative bank, its background and its
/// sprite data registers (`$2020-$2023`).
pub(crate) const VT_ROM_RELATIVE: u8 = 0;
pub(crate) const VT_ROM_BACKGROUND: u8 = 1;
pub(crate) const VT_ROM_SPRITES: u8 = 2;

/// The RGB (`0x00RRGGBB`) of a VT32 12-bit colour: D0-D3 red, D4-D7 green, D8-D11 blue
/// (`GFX.cpp`'s VT32 palette, without its optional bluish-cast correction).
#[must_use]
pub fn vt32_rgb(color: u16) -> u32 {
    let channel = |shift: u16| u32::from((color >> shift) & 0x0F) * 0xFF / 0x0F;
    (channel(0) << 16) | (channel(4) << 8) | channel(8)
}

/// A sprite of the line: up to 16 pixel codes, its attribute and X.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct VtSprite {
    pixels: [u8; 16],
    attribute: u8,
    x: u8,
}

/// The chip's own state beside the 2C02's.
#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(clippy::struct_excessive_bools)] // The chip's flags, as the UM6578's.
pub(crate) struct VtState {
    /// The palette: 256 bytes, 512 on the VT32 (`$3E00-$3EFF` its upper half), 1024 in the
    /// VT369's enhanced mode (`$3C00-$3FFF`, two bytes a colour).
    palette: [u8; 1024],
    tile_line: [u8; TILE_LINE],
    nametable: u8,
    attribute: u8,
    pattern: u16,
    eva: u16,
    planes: [u8; 4],
    sprites: [VtSprite; 8],
    sprite_count: u8,
    sprite_zero_in_line: bool,
    sprite_zero_hit_pending: bool,
    /// The sprite pattern addresses of the line, for the board's view of the bus.
    sprite_patterns: [u16; 8],
    /// The frame of colours ([`VT_COLOR`]), and whether this frame and the last one drew one.
    colors: Vec<u32>,
    /// The chip, and its 4096 12-bit colours decoded once: `(VT_COLOR | rgb, nearest index)`,
    /// `(0, 0)` until first drawn.
    chip: VtChip,
    decoded: Vec<(u32, u8)>,
    used: bool,
    shown_used: bool,
    /// A VT03 NTSC transfer to `$2007` is running ([`Ppu2C02::set_vt_dma_quirk`]); never saved,
    /// a transfer runs within one call.
    dma_quirk: bool,
    /// The VT32's 8 bpp mode (`$2010` = `$80`): the next line's sprites, 32 pixels wide, with
    /// their attribute and X.
    big_sprites: Vec<([u8; 32], u8, u8)>,
    /// The VT369's enhanced mode: OAM's upper 256 bytes, the `$2004` page (`SprAddrHigh`), the
    /// mode flags as of the last dot (`$201E` D3, `$201D` D0), the fetch latches and the
    /// sprites of the next line.
    oam_high: [u8; 256],
    oam_page: bool,
    /// The VT369's clock divider (`CPU_VT369::RunCycle`): CPU cycles per PPU/APU step, 1
    /// normally, 3 with `$411C` D7 (the CPU at three times the speed), doubled by `$411F` D0.
    clock_divider: u8,
    /// The VT369's high-speed DMA (`vt369DMARequest`): source, length, `$2007` or `$2004`, and
    /// the `$2007` target its own `$2006` tracker keeps.
    dma_from: u16,
    dma_length: u16,
    dma_to_data: bool,
    dma_target: u16,
    /// `$4201`'s eight-byte sprite entries (`eightByteSprites`, until power or reset).
    eight_byte: bool,
    enhanced: bool,
    oam_wide: bool,
    render: [u8; 2],
    pattern369: u32,
    sprites369: Vec<Vt369Sprite>,
}

impl VtState {
    pub(crate) fn new() -> Self {
        Self {
            palette: [0; 1024],
            tile_line: [0; TILE_LINE],
            nametable: 0,
            attribute: 0,
            pattern: 0,
            eva: 0,
            planes: [0; 4],
            sprites: [VtSprite::default(); 8],
            sprite_count: 0,
            sprite_zero_in_line: false,
            sprite_zero_hit_pending: false,
            sprite_patterns: [0; 8],
            colors: vec![0; super::SCREEN_WIDTH * super::SCREEN_HEIGHT],
            chip: VtChip::Vt03,
            decoded: vec![(0, 0); 4096],
            used: false,
            shown_used: false,
            dma_quirk: false,
            big_sprites: Vec::new(),
            oam_high: [0; 256],
            oam_page: false,
            clock_divider: 1,
            dma_from: 0,
            dma_length: 0x100,
            dma_to_data: false,
            dma_target: 0,
            eight_byte: false,
            enhanced: false,
            oam_wide: false,
            render: [0; 2],
            pattern369: 0,
            sprites369: Vec::new(),
        }
    }

    pub(crate) fn save(&self, writer: &mut StateWriter) {
        writer.write_raw(&self.palette);
        writer.write_raw(&self.tile_line);
        writer.write_raw(&[self.nametable, self.attribute]);
        writer.write_u16(self.pattern);
        writer.write_u16(self.eva);
        writer.write_raw(&self.planes);
        for sprite in &self.sprites {
            writer.write_raw(&sprite.pixels);
            writer.write_u8(sprite.attribute);
            writer.write_u8(sprite.x);
        }
        writer.write_u8(self.sprite_count);
        writer.write_bool(self.sprite_zero_in_line);
        writer.write_bool(self.sprite_zero_hit_pending);
        for pattern in self.sprite_patterns {
            writer.write_u16(pattern);
        }
        writer.write_u8(u8::try_from(self.big_sprites.len()).unwrap_or(0));
        for (pixels, attribute, x) in &self.big_sprites {
            writer.write_raw(pixels);
            writer.write_raw(&[*attribute, *x]);
        }
        writer.write_raw(&self.oam_high);
        writer.write_bool(self.oam_page);
        writer.write_u8(self.clock_divider);
        writer.write_u16(self.dma_from);
        writer.write_u16(self.dma_length);
        writer.write_bool(self.dma_to_data);
        writer.write_u16(self.dma_target);
        writer.write_bool(self.eight_byte);
        writer.write_raw(&self.render);
        writer.write_u32(self.pattern369);
        writer.write_u8(u8::try_from(self.sprites369.len()).unwrap_or(0));
        for sprite in &self.sprites369 {
            writer.write_raw(&sprite.pixels);
            writer.write_u8(sprite.width);
            writer.write_u16(u16::from_ne_bytes(sprite.x.to_ne_bytes()));
            writer.write_bool(sprite.behind);
            writer.write_bool(sprite.zero);
        }
    }

    pub(crate) fn load(&mut self, reader: &mut StateReader) -> Result<(), InvalidState> {
        reader.read_into(&mut self.palette)?;
        reader.read_into(&mut self.tile_line)?;
        let mut raw = [0; 2];
        reader.read_into(&mut raw)?;
        [self.nametable, self.attribute] = raw;
        self.pattern = reader.read_u16()?;
        self.eva = reader.read_u16()?;
        reader.read_into(&mut self.planes)?;
        for sprite in &mut self.sprites {
            reader.read_into(&mut sprite.pixels)?;
            sprite.attribute = reader.read_u8()?;
            sprite.x = reader.read_u8()?;
        }
        self.sprite_count = reader.read_u8()?.min(8);
        self.sprite_zero_in_line = reader.read_bool()?;
        self.sprite_zero_hit_pending = reader.read_bool()?;
        for pattern in &mut self.sprite_patterns {
            *pattern = reader.read_u16()?;
        }
        self.big_sprites.clear();
        for _ in 0..reader.read_u8()?.min(64) {
            let mut pixels = [0; 32];
            reader.read_into(&mut pixels)?;
            let mut raw = [0; 2];
            reader.read_into(&mut raw)?;
            self.big_sprites.push((pixels, raw[0], raw[1]));
        }
        reader.read_into(&mut self.oam_high)?;
        self.oam_page = reader.read_bool()?;
        self.clock_divider = reader.read_u8()?.clamp(1, 6);
        self.dma_from = reader.read_u16()?;
        self.dma_length = reader.read_u16()?.clamp(1, 0x100);
        self.dma_to_data = reader.read_bool()?;
        self.dma_target = reader.read_u16()?;
        self.eight_byte = reader.read_bool()?;
        reader.read_into(&mut self.render)?;
        self.pattern369 = reader.read_u32()?;
        self.sprites369.clear();
        for _ in 0..reader.read_u8()?.min(128) {
            let mut sprite = Vt369Sprite::default();
            reader.read_into(&mut sprite.pixels)?;
            sprite.width = reader.read_u8()?;
            sprite.x = i16::from_ne_bytes(reader.read_u16()?.to_ne_bytes());
            sprite.behind = reader.read_bool()?;
            sprite.zero = reader.read_bool()?;
            self.sprites369.push(sprite);
        }
        Ok(())
    }
}

/// `$2010`'s bits.
const PIX16EN: u8 = 0x01;
const BK16EN: u8 = 0x02;
const SP16EN: u8 = 0x04;
const SPEXTEN: u8 = 0x08;
const BKEXTEN: u8 = 0x10;
const COLCOMP: u8 = 0x80;

/// A pattern byte's pixel `column` (0 the leftmost), in bit 0.
const fn bit(pattern: u8, column: usize) -> u8 {
    (pattern >> (7 - column)) & 1
}

/// The RGB (`0x00RRGGBB`) of a VT03 12-bit colour: `GFX.cpp`'s decoder (NTSC with its analogue
/// effects, `NintendulatorNRS`'s default): D0-D3 the phase, D4-D7 the luma, D8-D11 the chroma.
#[must_use]
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    clippy::many_single_char_names // GFX.cpp's Y, U, V, R, G, B.
)]
pub fn vt03_rgb(color: u16) -> u32 {
    const ALT_PHASES: [i32; 16] = [13, 7, 8, 9, 10, 11, 12, 1, 2, 3, 4, 5, 6, 0, 14, 15];
    let mut phase = i32::from(color & 0x0F);
    let mut luma = i32::from((color >> 4) & 0x0F);
    let mut chroma = i32::from((color >> 8) & 0x0F);
    if luma < (chroma + 1) >> 1 || luma > 15 - (chroma >> 1) {
        phase = ALT_PHASES[usize::try_from(phase).unwrap_or(0)];
        chroma = 16 - chroma;
        luma = (luma - 8) & 0x0F;
    }
    let mut y = luma as f32 / 15.0;
    let f_chroma = chroma as f32 / 30.0;
    let mut c = f_chroma;
    let angle = (phase - 2) as f32 * 30.0 - 15.0 * y;
    if color & 0x0FFF == 0x0D0 {
        y = 1.0; // "Pure white for Cube Tech titles".
    }
    if phase == 0 || phase > 12 {
        c = 0.0;
    }
    if phase == 0 {
        y += f_chroma;
    }
    if phase == 13 {
        y -= f_chroma;
    }
    if phase >= 14 {
        y = 0.0;
    }
    let radians = angle.to_radians();
    let v = radians.sin() * c;
    let u = radians.cos() * c;
    let channel = |value: f32| {
        let value = (value - 4.0 / 15.0) / (1.0 - 4.0 / 15.0) * 15.0 / 13.0;
        let value = ((value - 0.075) / 0.925).clamp(0.0, 1.0);
        (value * 255.0) as u32
    };
    let r = channel(y + 1.14 * v);
    let g = channel(y - 0.5807 * v - 0.394 * u);
    let b = channel(y + 2.029 * u);
    (r << 16) | (g << 8) | b
}

/// The 2C02's 64 colours (a common NTSC rendering), only to pick the nearest index of a VT03
/// colour for the index frame.
const NES_RGB: [u32; 64] = [
    0x0066_6666,
    0x0000_2A88,
    0x0014_12A7,
    0x003B_00A4,
    0x005C_007E,
    0x006E_0040,
    0x006C_0600,
    0x0056_1D00,
    0x0033_3500,
    0x000B_4800,
    0x0000_5200,
    0x0000_4F08,
    0x0000_404D,
    0x0000_0000,
    0x0000_0000,
    0x0000_0000,
    0x00AD_ADAD,
    0x0015_5FD9,
    0x0042_40FF,
    0x0075_27FE,
    0x00A0_1ACC,
    0x00B7_1E7B,
    0x00B5_3120,
    0x0099_4E00,
    0x006B_6D00,
    0x0038_8700,
    0x000C_9300,
    0x0000_8F32,
    0x0000_7C8D,
    0x0000_0000,
    0x0000_0000,
    0x0000_0000,
    0x00FF_FEFF,
    0x0064_B0FF,
    0x0092_90FF,
    0x00C6_76FF,
    0x00F3_6AFF,
    0x00FE_6ECC,
    0x00FE_8170,
    0x00EA_9E22,
    0x00BC_BE00,
    0x0088_D800,
    0x005C_E430,
    0x0045_E082,
    0x0048_CDDE,
    0x004F_4F4F,
    0x0000_0000,
    0x0000_0000,
    0x00FF_FEFF,
    0x00C0_DFFF,
    0x00D3_D2FF,
    0x00E8_C8FF,
    0x00FB_C2FF,
    0x00FE_C4EA,
    0x00FE_CCC5,
    0x00F7_D8A5,
    0x00E4_E594,
    0x00CF_EF96,
    0x00BD_F4AB,
    0x00B3_F3CC,
    0x00B5_EBF2,
    0x00B8_B8B8,
    0x0000_0000,
    0x0000_0000,
];

/// The NES colour index nearest to a VT03 12-bit colour (squared RGB distance).
#[must_use]
pub fn vt03_nearest_index(color: u16) -> u8 {
    nearest_index(vt03_rgb(color))
}

/// The NES colour index nearest to an RGB colour (squared distance).
fn nearest_index(rgb: u32) -> u8 {
    let part = |value: u32, shift: u32| i32::try_from((value >> shift) & 0xFF).unwrap_or(0);
    let mut best = (i32::MAX, 0x0F);
    for (index, nes) in NES_RGB.iter().enumerate() {
        let distance = [16, 8, 0]
            .iter()
            .map(|&shift| (part(rgb, shift) - part(*nes, shift)).pow(2))
            .sum::<i32>();
        if distance < best.0 {
            best = (distance, index);
        }
    }
    u8::try_from(best.1).unwrap_or(0x0F)
}

impl Ppu2C02 {
    /// Turns the VT PPU on (a `OneBus` game) or off; called when a cartridge is attached.
    pub fn set_vt(&mut self, chip: Option<VtChip>) {
        self.vt = chip.map(|chip| {
            let mut state = Box::new(VtState::new());
            state.chip = chip;
            if chip == VtChip::Vt369 {
                state.decoded = vec![(0, 0); 0x8000];
            }
            state
        });
    }

    /// The frame of colours of the last frame, when it drew a VT03 12-bit colour: each entry the
    /// NES colour index, or [`VT_COLOR`] with the 12-bit colour ([`vt03_rgb`]). `None` for a
    /// frame the index frame shows exactly.
    #[must_use]
    pub fn vt_frame(&self) -> Option<&[u32]> {
        self.vt
            .as_deref()
            .filter(|state| state.shown_used)
            .map(|state| state.colors.as_slice())
    }

    /// The VT chip's palette (`$3F00-$3FFF`, the VT32's `$3E00-$3EFF` above, the VT369's
    /// enhanced 1024 bytes), for a debugger.
    #[must_use]
    pub fn vt_palette(&self) -> Option<&[u8]> {
        self.vt.as_deref().map(|state| state.palette.as_slice())
    }

    /// The VT chip drawing, if any.
    #[must_use]
    pub fn vt_chip(&self) -> Option<VtChip> {
        self.vt.as_deref().map(|state| state.chip)
    }

    /// A chip register (`Mapper::vt_register`).
    fn vt_reg<K: BoardKind>(cart: Cart<'_, '_, K>, index: usize) -> u8 {
        cart.as_deref().map_or(0, |cartridge| {
            K::board(cartridge.board()).vt_register(index)
        })
    }

    /// A byte of the VT369's linear pattern data (`Mapper::vt_rom`).
    fn vt_rom<K: BoardKind>(cart: Cart<'_, '_, K>, source: u8, offset: u32) -> u8 {
        cart.as_deref().map_or(0, |cartridge| {
            K::board(cartridge.board()).vt_rom(cartridge.memory(), source, offset)
        })
    }

    /// NES20DB step 7d: a `$2004` write (CPU or OAM DMA) in the VT369's enhanced mode
    /// (`PPU_VT369::IntWrite`): to the 512-byte OAM, whole bytes, rendering or not. Whether it
    /// took the write.
    pub(super) fn vt_oam_write(&mut self, value: u8) -> bool {
        let Some(state) = self.vt.as_deref_mut().filter(|state| state.enhanced) else {
            return false;
        };
        if !state.oam_wide {
            state.oam_page = false;
        }
        if state.oam_page {
            state.oam_high[usize::from(self.oam_address)] = value;
        } else {
            self.oam[usize::from(self.oam_address)] = value;
        }
        self.oam_address = self.oam_address.wrapping_add(1);
        if self.oam_address == 0 {
            state.oam_page = !state.oam_page;
        }
        true
    }

    /// NES20DB step 7d: the VT369's power-on and reset (`PPU_VT369::PowerOn`, `Reset`): the
    /// eight-byte sprite entries off, OAM's upper half and page cleared.
    pub(super) fn vt_reset(&mut self) {
        if let Some(state) = self.vt.as_deref_mut() {
            state.eight_byte = false;
            state.oam_page = false;
            if state.clock_divider != 1 {
                state.clock_divider = 1;
                self.timing.dots_per_cycle_denominator =
                    crate::RegionTiming::for_region(self.timing.region).dots_per_cycle_denominator;
                self.dot_accumulator = 0;
            }
            state.dma_from = 0;
            state.dma_length = 0x100;
            state.dma_to_data = false;
            state.dma_target = 0;
            state.oam_high = [0; 256];
        }
    }

    /// NES20DB step 7d: a `$2006` write as the VT369's DMA sees it (`PPU_VT369::IntWrite`: the
    /// target of its `$2007` transfers, kept even while rendering).
    pub(super) fn vt_track_2006(&mut self, value: u8) {
        let first = !self.write_toggle;
        if let Some(state) = self
            .vt
            .as_deref_mut()
            .filter(|state| state.chip == VtChip::Vt369)
        {
            state.dma_target = if first {
                (state.dma_target & 0x00FF) | ((u16::from(value) << 8) & 0x3F00)
            } else {
                (state.dma_target & 0x3F00) | u16::from(value)
            };
        }
    }

    /// NES20DB step 7d: the VT369's DMA registers (`APU_VT369::IntWrite`): `$4024` the source's
    /// low byte, `$4034` the length, target and source middle, `$412D` = 0 the middle cleared.
    pub fn vt369_dma_register(&mut self, address: u16, value: u8) {
        let Some(state) = self
            .vt
            .as_deref_mut()
            .filter(|state| state.chip == VtChip::Vt369)
        else {
            return;
        };
        match address {
            0x4024 => state.dma_from = (state.dma_from & 0xFF00) | u16::from(value),
            0x4034 => {
                let shift = match (value >> 1) & 7 {
                    0 => 8,
                    shift => shift,
                };
                state.dma_from = (state.dma_from & 0xFF00) | u16::from(value & 0xF0);
                state.dma_length = 1 << shift;
                state.dma_to_data = value & 0x01 != 0;
            }
            0x412D if value == 0 => state.dma_from &= 0xFF00,
            _ => {}
        }
    }

    /// NES20DB step 7d: a `$4014` write on the VT369 (`APU_VT369::IntWrite`, `CPU_VT369::MemGet`):
    /// a transfer `(source, length, to $2007, $2007 target)` that runs at once, the OAM DMA
    /// unit untouched. `None` on the other chips.
    pub fn vt369_dma_start(&mut self, page: u8) -> Option<(u16, u16, bool, u16)> {
        let state = self
            .vt
            .as_deref_mut()
            .filter(|state| state.chip == VtChip::Vt369)?;
        state.dma_from = (state.dma_from & 0x00FF) | (u16::from(page) << 8);
        let request = (
            state.dma_from,
            state.dma_length,
            state.dma_to_data,
            state.dma_target,
        );
        state.dma_target = state.dma_target.wrapping_add(state.dma_length);
        Some(request)
    }

    /// One byte of a VT369 transfer: to the nametables or the enhanced palette at `target`
    /// whatever the rendering, or through `$2007`/`$2004`.
    pub fn vt369_dma_byte<K: BoardKind>(
        &mut self,
        to_data: bool,
        target: &mut u16,
        value: u8,
        mut cartridge: Option<&mut crate::cartridges::Cartridge>,
    ) {
        if !to_data {
            self.write_as::<K>(4, value, cartridge);
            return;
        }
        let address = *target & 0x3FFF;
        let enhanced = cartridge
            .as_deref()
            .is_some_and(|cartridge| K::board(cartridge.board()).vt_register(0x1E) & 0x08 != 0);
        if address < 0x3C00 {
            if address >= 0x2000 {
                let mut slot = super::CartSlot::<K>::new(cartridge.as_deref_mut());
                self.write_vram_inner(address, value, super::PpuBusAccess::Inert, &mut slot);
            }
        } else if enhanced {
            if let Some(state) = self.vt.as_deref_mut() {
                state.palette[usize::from(address & 0x03FF)] = value;
            }
        } else {
            self.write_as::<K>(7, value, cartridge);
        }
        *target = target.wrapping_add(if self.control & 0x04 != 0 { 32 } else { 1 });
    }

    /// Lot 10j: the VT369 maps the PPU's video RAM to CPU `$3000-$3FFF`, mirrored as the
    /// nametables are (NintendulatorNRS `h_OneBus.cpp` `readNT`/`writeNT`); `None` on the other
    /// chips, whose `$3xxx` stays the register decode.
    pub fn vt369_cpu_vram_write<K: BoardKind>(
        &mut self,
        address: u16,
        value: u8,
        cartridge: Option<&mut crate::cartridges::Cartridge>,
    ) -> bool {
        if self.vt_chip() != Some(VtChip::Vt369) {
            return false;
        }
        let mut slot = super::CartSlot::<K>::new(cartridge);
        self.write_vram_inner(
            0x2000 | (address & 0x0FFF),
            value,
            super::PpuBusAccess::Inert,
            &mut slot,
        );
        true
    }

    /// The read side of [`Self::vt369_cpu_vram_write`].
    pub fn vt369_cpu_vram_read<K: BoardKind>(
        &self,
        address: u16,
        cartridge: Option<&crate::cartridges::Cartridge>,
    ) -> Option<u8> {
        (self.vt_chip() == Some(VtChip::Vt369))
            .then(|| self.read_nametable_inner::<K>(0x2000 | (address & 0x0FFF), cartridge))
    }

    /// NES20DB step 7d: the VT369's clock divider from `$411C` and `$411F` (`CPU_VT369::RunCycle`):
    /// the PPU's dots per CPU cycle are divided by it, and the bus runs the APU every that many
    /// cycles ([`Self::vt_clock_divider`]).
    pub fn set_vt_clock(&mut self, speed: u8, half: u8) {
        let divider = if speed & 0x80 != 0 { 3 } else { 1 } * if half & 0x01 != 0 { 2 } else { 1 };
        if let Some(state) = self
            .vt
            .as_deref_mut()
            .filter(|state| state.chip == VtChip::Vt369)
        {
            if state.clock_divider != divider {
                state.clock_divider = divider;
                let timing = crate::RegionTiming::for_region(self.timing.region);
                self.timing.dots_per_cycle_denominator = timing.dots_per_cycle_denominator;
                self.vt_apply_clock();
            }
        }
    }

    /// Folds the clock divider into the region's dots-per-cycle ratio.
    pub(super) fn vt_apply_clock(&mut self) {
        let divider = self.vt_clock_divider();
        if divider > 1 {
            self.timing.dots_per_cycle_denominator *= i32::from(divider);
        }
        self.dot_accumulator = self
            .dot_accumulator
            .rem_euclid(self.timing.dots_per_cycle_denominator);
    }

    /// CPU cycles per PPU/APU step on the VT369 (1 elsewhere).
    #[must_use]
    pub fn vt_clock_divider(&self) -> u8 {
        self.vt.as_deref().map_or(1, |state| state.clock_divider)
    }

    /// NES20DB step 7d: `$2008` on the VT369, OAM's `$2004` page.
    pub fn vt_write_2008(&mut self, value: u8) {
        if let Some(state) = self.vt.as_deref_mut() {
            state.oam_page = value & 0x01 != 0;
        }
    }

    /// NES20DB step 7d: the VT369's `$4201` (`APU_VT369::IntWrite`, the Lexibook Retro TV's
    /// sprite transfer): 512 bytes at once into OAM.
    pub fn vt_oam_fill(&mut self, page: &[u8]) {
        if let Some(state) = self.vt.as_deref_mut() {
            state.eight_byte = true;
            for (index, &byte) in page.iter().enumerate().take(0x200) {
                if index < 0x100 {
                    self.oam[index] = byte;
                } else {
                    state.oam_high[index & 0xFF] = byte;
                }
            }
        }
    }

    /// The chip's `$2010`.
    fn vt_mode<K: BoardKind>(cart: Cart<'_, '_, K>) -> u8 {
        cart.as_deref()
            .map_or(0, |cartridge| K::board(cartridge.board()).vt_register(0x10))
    }

    /// A byte of the chip's pattern space.
    fn vt_chr<K: BoardKind>(cart: Cart<'_, '_, K>, address: u16, eva: u32) -> u8 {
        cart.as_deref().map_or(0, |cartridge| {
            K::board(cartridge.board()).vt_chr(cartridge.memory(), address, eva)
        })
    }

    /// Shows the board an address the PPU drives (its A12 counter).
    fn vt_bus<K: BoardKind>(&self, cart: Cart<'_, '_, K>, address: u16) {
        if let Some(cartridge) = cart.as_deref_mut() {
            cartridge.on_ppu_address_bus_as::<K>(address & 0x3FFF, self.ppu_clock);
        }
    }

    /// A nametable byte.
    fn vt_nametable<K: BoardKind>(&self, cart: Cart<'_, '_, K>, address: u16) -> u8 {
        self.read_nametable_inner::<K>(0x2000 | (address & 0x0FFF), cart.as_deref())
    }

    /// `$2007` read (`PPU_OneBus::IntRead`): the palette at once, the rest buffered.
    pub(super) fn vt_read_data<K: BoardKind>(&mut self, cart: Cart<'_, '_, K>) -> u8 {
        let address = self.v & 0x3FFF;
        let value = if address >= 0x3F00 {
            let entry = self
                .vt
                .as_deref()
                .map_or(0, |state| state.palette[usize::from(address & 0xFF)]);
            let entry = if self.mask & 0x01 != 0 {
                entry & 0x30
            } else {
                entry
            };
            self.read_buffer = self.vt_nametable(cart, address);
            entry
        } else {
            let value = self.read_buffer;
            if !self.vt_rendering() {
                self.read_buffer = if address < 0x2000 {
                    Self::vt_chr(cart, address, 0)
                } else {
                    self.vt_nametable(cart, address)
                };
            }
            value
        };
        self.vt_step_address();
        value
    }

    /// `$2007` write (`PPU_OneBus::IntWrite`): the 256-byte palette, the nametables (the
    /// pattern space is ROM).
    pub(super) fn vt_write_data<K: BoardKind>(&mut self, value: u8, cart: Cart<'_, '_, K>) {
        let address = self.v & 0x3FFF;
        if address & 0x3C00 == 0x3C00 {
            if let Some(state) = self
                .vt
                .as_deref_mut()
                .filter(|state| state.chip == VtChip::Vt369)
                .filter(|_| Self::vt_reg(cart, 0x1E) & 0x08 != 0)
            {
                // The VT369's enhanced palette (`PPU_VT369::IntWrite`).
                state.palette[usize::from(address & 0x03FF)] = value;
                self.vt_step_address();
                return;
            }
        }
        let vt32 = self
            .vt
            .as_deref()
            .is_some_and(|state| state.chip == VtChip::Vt32);
        if vt32 && address & 0x3F00 == 0x3E00 {
            // The VT32's upper palette half.
            if let Some(state) = self.vt.as_deref_mut() {
                state.palette[0x100 | usize::from(address & 0xFF)] = value;
            }
        } else if address >= 0x3F00 {
            let colcomp = Self::vt_mode(cart) & COLCOMP != 0;
            if let Some(state) = self.vt.as_deref_mut() {
                let mut index = usize::from(address & 0xFF);
                if state.dma_quirk {
                    index = index.wrapping_sub(1) & 0xFF;
                }
                state.palette[index] = value;
                // The VT32 in COLCOMP keeps the two halves apart (`PPU_OneBus::IntWrite`).
                let mirrors = !(state.chip == VtChip::Vt32 && colcomp);
                if index & 0x63 == 0 && mirrors {
                    state.palette[index ^ 0x10] = value;
                }
            }
        } else if address >= 0x2000 && !self.vt_rendering() {
            self.write_vram_inner(address, value, super::PpuBusAccess::Inert, cart);
        }
        self.vt_step_address();
        if self.v == 0x4000 && self.vt.as_deref().is_some_and(|state| state.dma_quirk) {
            self.v = 0x3F00;
        }
    }

    /// NES20DB step 7b: a VT03 NTSC `$4034` transfer to `$2007` is running (or over).
    pub(crate) fn set_vt_dma_quirk(&mut self, on: bool) {
        if let Some(state) = self.vt.as_deref_mut() {
            state.dma_quirk = on;
        }
    }

    /// Rendering on, on a line that renders.
    fn vt_rendering(&self) -> bool {
        self.rendering_enabled()
            && (self.scanline < VISIBLE_SCANLINES || self.scanline == self.pre_render_scanline())
    }

    fn vt_step_address(&mut self) {
        if self.vt_rendering() {
            self.vt_increment_v();
            self.vt_increment_h();
        } else {
            let step = if self.control & 0x04 != 0 { 32 } else { 1 };
            self.v = self.v.wrapping_add(step) & 0x7FFF;
        }
    }

    fn vt_increment_h(&mut self) {
        if self.v & 0x001F == 0x001F {
            self.v = (self.v & !0x001F) ^ 0x0400;
        } else {
            self.v += 1;
        }
    }

    fn vt_increment_v(&mut self) {
        if self.v & 0x7000 == 0x7000 {
            self.v &= 0x0FFF;
            match self.v & 0x03E0 {
                0x03A0 => self.v ^= 0x0BA0,
                0x03E0 => self.v &= !0x03E0,
                _ => self.v += 0x20,
            }
        } else {
            self.v += 0x1000;
        }
    }

    /// Runs `count` dots of the chip: the 2C02's counters and frame flags, this file's fetches
    /// and pixels.
    pub(super) fn vt_run_dots<K: BoardKind>(&mut self, count: i64, cart: Cart<'_, '_, K>) {
        for _ in 0..count {
            self.advance_counters();
            self.vt_dot(cart);
        }
    }

    fn vt_dot<K: BoardKind>(&mut self, cart: Cart<'_, '_, K>) {
        let pre_render = self.scanline == self.pre_render_scanline();
        if self.dot == super::SKIP_DECISION_DOT && pre_render {
            self.skip_latch = self.rendering_enabled();
        }
        if self.dot == 1 {
            if self.scanline == self.timing.vblank_scanline {
                self.vblank_just_started = true;
                self.frame_palette = self.palette;
                self.frame_mask = self.mask;
                if !self.suppress_vblank {
                    self.vblank_flag = true;
                }
                self.suppress_vblank = false;
                if let Some(state) = self.vt.as_deref_mut() {
                    state.shown_used = state.used;
                    state.used = false;
                }
            } else if pre_render {
                self.vblank_flag = false;
                self.sprite_zero_hit = false;
                self.sprite_overflow = false;
                self.suppress_vblank = false;
                self.begin_rendered_frame();
                self.after_reset = false;
            }
        }
        let Some(mut state) = self.vt.take() else {
            return;
        };
        if state.sprite_zero_hit_pending {
            state.sprite_zero_hit_pending = false;
            self.sprite_zero_hit = true;
        }
        let visible = self.scanline < VISIBLE_SCANLINES;
        if self.dot == 256 && visible {
            state.tile_line = [0; TILE_LINE];
        }
        let mode = Self::vt_mode(cart);
        if self.dot == 256 && (self.scanline < 242 || pre_render) {
            // `ppuCycle`: the dot-256 line counter (TSYNEN or BK16EN), before the line's fetches.
            let rendering = self.rendering_enabled() && (visible || pre_render);
            if let Some(cartridge) = cart.as_deref_mut() {
                K::board_mut(cartridge.board_mut()).vt_scanline(rendering);
            }
        }
        let eight = state.chip == VtChip::Vt32 && mode == COLCOMP;
        if state.chip == VtChip::Vt369 {
            state.enhanced = Self::vt_reg(cart, 0x1E) & 0x08 != 0;
            state.oam_wide = Self::vt_reg(cart, 0x1D) & 0x01 != 0;
        }
        if state.enhanced {
            if self.rendering_enabled() && (visible || pre_render) {
                self.vt_fetch369(&mut state, cart, pre_render);
            }
            if visible && self.dot < 256 {
                self.vt_pixel369(&mut state, cart);
            }
            self.vt = Some(state);
            return;
        }
        if self.rendering_enabled() && (visible || pre_render) {
            if eight {
                self.vt_fetch8(&mut state, cart, pre_render);
            } else {
                self.vt_fetch(&mut state, cart, pre_render, mode);
            }
        }
        if visible && self.dot < 256 {
            if eight {
                self.vt_pixel8(&mut state);
            } else {
                self.vt_pixel(&mut state, mode);
            }
        }
        self.vt = Some(state);
    }

    /// The fetches of a rendering dot, on `NintendulatorNRS`'s dots.
    fn vt_fetch<K: BoardKind>(
        &mut self,
        state: &mut VtState,
        cart: Cart<'_, '_, K>,
        pre_render: bool,
        mode: u8,
    ) {
        let dot = self.dot;
        if pre_render && (279..=303).contains(&dot) {
            self.v = (self.v & !0x7BE0) | (self.t & 0x7BE0);
        }
        let background = dot < 256 || (320..336).contains(&dot);
        if background {
            match dot & 7 {
                1 => {
                    // `reg4100[6]` D1: "idiosyncratic implementation of one-screen mirroring".
                    let one_screen = cart.as_deref().is_some_and(|cartridge| {
                        K::board(cartridge.board()).vt_register(0x106) & 0x02 != 0
                    });
                    if one_screen {
                        self.v &= !0x0C00;
                    }
                    let address = 0x2000 | (self.v & 0x0FFF);
                    self.vt_bus(cart, address);
                    state.nametable = self.vt_nametable(cart, address);
                    state.pattern = (u16::from(state.nametable) << 4)
                        | (self.v >> 12)
                        | ((u16::from(self.control) << 8) & 0x1000);
                }
                3 => {
                    let address = 0x23C0
                        | (self.v & 0x0C00)
                        | ((self.v >> 4) & 0x38)
                        | ((self.v >> 2) & 0x07);
                    self.vt_bus(cart, address);
                    let byte = self.vt_nametable(cart, address);
                    state.attribute = (byte >> (((self.v >> 4) & 4) | (self.v & 2))) & 3;
                    state.eva = if mode & BKEXTEN != 0 {
                        u16::from(state.attribute) << 10
                    } else {
                        0
                    };
                }
                5 => {
                    self.vt_bus(cart, state.pattern);
                    state.planes[0] =
                        Self::vt_chr(cart, 0x8000 | state.pattern, u32::from(state.eva));
                    state.planes[2] = if mode & BK16EN != 0 {
                        Self::vt_chr(cart, 0xC000 | state.pattern, u32::from(state.eva))
                    } else {
                        0
                    };
                }
                7 => {
                    self.vt_bus(cart, state.pattern | 8);
                    state.planes[1] =
                        Self::vt_chr(cart, 0x8000 | state.pattern | 8, u32::from(state.eva));
                    state.planes[3] = if mode & BK16EN != 0 {
                        Self::vt_chr(cart, 0xC000 | state.pattern | 8, u32::from(state.eva))
                    } else {
                        0
                    };
                    let base = if dot >= 320 {
                        usize::try_from(dot - 327).unwrap_or(0)
                    } else {
                        usize::try_from(dot + 9).unwrap_or(0)
                    };
                    let palette = if mode & BKEXTEN != 0 {
                        0
                    } else {
                        state.attribute << 2
                    };
                    for column in 0..8 {
                        let code = palette
                            | bit(state.planes[0], column)
                            | (bit(state.planes[1], column) << 1)
                            | (bit(state.planes[2], column) << 5)
                            | (bit(state.planes[3], column) << 6);
                        if let Some(cell) = state.tile_line.get_mut(base + column) {
                            *cell = code;
                        }
                    }
                    self.vt_increment_h();
                    if dot == 255 {
                        self.vt_increment_v();
                    }
                }
                _ => {}
            }
        } else if dot == 256 {
            self.v = (self.v & !0x041F) | (self.t & 0x041F);
            if pre_render {
                state.sprite_count = 0;
                state.sprite_zero_in_line = false;
            } else {
                self.vt_load_sprites(state, cart, mode);
            }
        } else if (257..320).contains(&dot) && dot & 7 == 4 {
            // The sprite pattern fetches, for the board's counter.
            let slot = usize::try_from((dot - 256) >> 3).unwrap_or(0) & 7;
            self.vt_bus(cart, state.sprite_patterns[slot]);
        }
    }

    /// A word of the 8 bpp mode's nametable (`base` `$2000` or `$2400`).
    fn vt_word<K: BoardKind>(&self, cart: Cart<'_, '_, K>, base: u16) -> u32 {
        let address = (self.v & 0x001E) | ((self.v >> 1) & 0x07E0) | base;
        u32::from(self.vt_nametable(cart, address))
            | (u32::from(self.vt_nametable(cart, address + 1)) << 8)
    }

    /// The VT32's 8 bpp mode (`PPU_VT32::RunNoSkip8bpp`): one byte of a 16-bit-entry nametable
    /// a dot, a pixel's colour index a byte (or, with `$201C` D0, two 4 bpp layers); 32-pixel
    /// sprites of 4 bpp gathered over dots 256-319, one OAM entry a dot.
    #[allow(clippy::if_not_else)] // The background dots read first, as the reference does.
    fn vt_fetch8<K: BoardKind>(
        &mut self,
        state: &mut VtState,
        cart: Cart<'_, '_, K>,
        pre_render: bool,
    ) {
        let dot = self.dot;
        if pre_render && (279..=303).contains(&dot) {
            self.v = (self.v & !0x7BE0) | (self.t & 0x7BE0);
        }
        #[allow(clippy::cast_sign_loss)] // 0..=340.
        let column = dot as u32;
        if !(256..320).contains(&dot) {
            #[allow(clippy::cast_sign_loss)]
            let slot = if dot >= 320 { dot - 320 } else { dot + 16 } as usize;
            let v = u32::from(self.v);
            let layered = cart
                .as_deref()
                .is_some_and(|cartridge| K::board(cartridge.board()).vt_register(0x1C) & 0x01 != 0);
            let value = if layered {
                let nibble = |byte: u8| {
                    if column & 1 != 0 {
                        byte >> 4
                    } else {
                        byte & 0x0F
                    }
                };
                let pattern = |word: u32| {
                    ((word << 6) & 0x3_FFC0)
                        | (v & 0x20)
                        | ((v >> 10) & 0x10)
                        | ((v >> 9) & 0x08)
                        | ((column >> 1) & 0x07)
                };
                let high = v & 0x2000 != 0;
                let word = self.vt_word(cart, 0x2400);
                let back = nibble(Self::vt_chr(
                    cart,
                    if high { 0xC000 } else { 0x8000 },
                    pattern(word),
                )) | u8::try_from((word >> 8) & 0xF0).unwrap_or(0);
                let word = self.vt_word(cart, 0x2000);
                let front = nibble(Self::vt_chr(
                    cart,
                    if high { 0xC800 } else { 0x8800 },
                    pattern(word),
                ));
                if front != 0 {
                    front | u8::try_from((word >> 8) & 0xF0).unwrap_or(0)
                } else {
                    back
                }
            } else {
                let word = self.vt_word(cart, 0x2000);
                let pattern = (word << 7)
                    | ((v << 1) & 0x40)
                    | ((v >> 9) & 0x30)
                    | ((v << 3) & 0x08)
                    | (column & 0x07);
                Self::vt_chr(cart, if v & 0x1000 != 0 { 0xC000 } else { 0x8000 }, pattern)
            };
            if let Some(cell) = state.tile_line.get_mut(slot) {
                *cell = value;
            }
            if dot & 7 == 7 {
                self.vt_increment_h();
                if dot == 255 {
                    self.vt_increment_v();
                }
            }
        } else {
            if dot == 256 {
                state.big_sprites.clear();
                state.sprite_zero_in_line = false;
                self.v = (self.v & !0x041F) | (self.t & 0x041F);
            }
            let number = usize::try_from(column & 0x3F).unwrap_or(0);
            let entry = &self.oam[number * 4..number * 4 + 4];
            let line = if pre_render { -1 } else { self.scanline };
            let row = line + 1 - i32::from(entry[0]);
            if (0..=31).contains(&row) {
                let (tile, attribute, x) = (entry[1], entry[2], entry[3]);
                #[allow(clippy::cast_sign_loss)] // 0..=31.
                let mut row = row as u32;
                if attribute & 0x80 != 0 {
                    row ^= 31;
                }
                let set = if row & 1 != 0 { 0xD000 } else { 0x9000 };
                let base = (u32::from(tile) << 8) | ((row << 3) & 0xF0);
                let mut pixels = [0; 32];
                for (offset, pair) in pixels.chunks_exact_mut(2).enumerate() {
                    let byte = Self::vt_chr(cart, set, base + u32::try_from(offset).unwrap_or(0));
                    pair[0] = byte & 0x0F;
                    pair[1] = byte >> 4;
                }
                // Lot 10f: sprite 0 in range comes first in the list (`Spr0InLine`).
                if number == 0 {
                    state.sprite_zero_in_line = true;
                }
                state.big_sprites.push((pixels, attribute, x));
            }
        }
    }

    /// The 8 bpp mode's pixel (`RunNoSkip8bpp`'s pixel stage, `PPU_VT32::GetPalIndex`).
    fn vt_pixel8(&mut self, state: &mut VtState) {
        #[allow(clippy::cast_sign_loss)] // 0..256 here.
        let x = self.dot as usize;
        let clip_left = x < 8;
        let background = if self.mask & 0x08 != 0 && (!clip_left || self.mask & 0x02 != 0) {
            state.tile_line[x + usize::from(self.fine_x)]
        } else {
            0
        };
        let mut shown = background;
        if self.mask & 0x10 != 0 && (!clip_left || self.mask & 0x04 != 0) {
            for (slot, (pixels, attribute, sprite_x)) in state.big_sprites.iter().enumerate() {
                let Some(column) = x.checked_sub(usize::from(*sprite_x)) else {
                    continue;
                };
                let Some(&pixel) = pixels.get(column) else {
                    continue;
                };
                if pixel == 0 {
                    continue;
                }
                // Lot 10f: the 8 bpp mode's sprite 0 hit (`RunNoSkip8bpp`): the first sprite of
                // the line, sprite 0, over any background bit, before dot 255.
                if slot == 0 && state.sprite_zero_in_line && background != 0 && x < 255 {
                    state.sprite_zero_hit_pending = true;
                    state.sprite_zero_in_line = false;
                }
                if !(background != 0 && attribute & 0x20 != 0) {
                    shown = pixel | ((attribute << 4) & 0xF0);
                }
                break;
            }
        }
        let index = usize::from(shown & 0x7F) | ((usize::from(shown) << 1) & 0x100);
        let twelve = ((u16::from(state.palette[index ^ 0x80]) << 6)
            | u16::from(state.palette[index] & 0x3F))
            & 0x0FFF;
        state.used = true;
        let decoded = &mut state.decoded[usize::from(twelve)];
        if decoded.0 == 0 {
            let rgb = vt32_rgb(twelve);
            *decoded = (VT_COLOR | rgb, nearest_index(rgb));
        }
        let (nes, color) = (decoded.1, decoded.0);
        #[allow(clippy::cast_sign_loss)] // A visible line.
        let at = self.scanline as usize * super::SCREEN_WIDTH + x;
        if let Some(pixel) = self.pixels.get_mut(at) {
            *pixel = nes;
        }
        if let Some(cell) = state.colors.get_mut(at) {
            *cell = color;
        }
    }

    /// The sprites of the next line: the first eight OAM entries in range, their 2 or 4 bpp
    /// patterns, 8 or 16 pixels wide.
    fn vt_load_sprites<K: BoardKind>(
        &mut self,
        state: &mut VtState,
        cart: Cart<'_, '_, K>,
        mode: u8,
    ) {
        let tall = self.control & 0x20 != 0;
        let height = if tall { 16 } else { 8 };
        let line = self.scanline;
        let wide = mode & SP16EN != 0 && mode & PIX16EN != 0;
        let mut count = 0usize;
        state.sprite_zero_in_line = false;
        state.sprite_patterns = [if tall {
            0x0FF0
        } else {
            0x0FF0 | ((u16::from(self.control) & 0x08) << 9)
        }; 8];
        for index in 0..64 {
            let entry = &self.oam[index * 4..index * 4 + 4];
            let row = line - i32::from(entry[0]);
            if !(0..height).contains(&row) {
                continue;
            }
            if count == 8 {
                self.sprite_overflow = true;
                break;
            }
            let (tile, attribute, x) = (entry[1], entry[2], entry[3]);
            #[allow(clippy::cast_sign_loss, clippy::cast_possible_truncation)] // 0..16.
            let row = row as u16;
            let flip_v = attribute & 0x80 != 0;
            let pattern = if tall {
                (u16::from(tile & 0xFE) << 4)
                    | (u16::from(tile & 0x01) << 12)
                    | ((row & 7) ^ if flip_v { 0x17 } else { 0 } ^ ((row & 8) << 1))
            } else {
                (u16::from(tile) << 4)
                    | ((row & 7) ^ if flip_v { 7 } else { 0 })
                    | ((u16::from(self.control) & 0x08) << 9)
            };
            state.sprite_patterns[count] = pattern;
            let eva = if mode & SPEXTEN != 0 {
                (u16::from(attribute) << 8) & 0x1C00
            } else {
                0
            };
            let planes = [
                Self::vt_chr(cart, 0xA000 | pattern, u32::from(eva)),
                Self::vt_chr(cart, 0xA000 | pattern | 8, u32::from(eva)),
            ];
            let high = if mode & SP16EN != 0 {
                [
                    Self::vt_chr(cart, 0xE000 | pattern, u32::from(eva)),
                    Self::vt_chr(cart, 0xE000 | pattern | 8, u32::from(eva)),
                ]
            } else {
                [0, 0]
            };
            let flip_h = attribute & 0x40 != 0;
            let palette = (attribute & 0x03) << 2;
            let code = |planes: [u8; 2], column: usize| {
                let column = if flip_h { 7 - column } else { column };
                palette | bit(planes[0], column) | (bit(planes[1], column) << 1)
            };
            let mut pixels = [0u8; 16];
            if wide {
                // Planes 2-3 are a second 8-pixel half; flipped, the halves swap.
                let (left, right) = if flip_h {
                    (high, planes)
                } else {
                    (planes, high)
                };
                for column in 0..8 {
                    pixels[column] = code(left, column);
                    pixels[column + 8] = code(right, column);
                }
            } else {
                for (column, pixel) in pixels.iter_mut().take(8).enumerate() {
                    let source = if flip_h { 7 - column } else { column };
                    *pixel = code(planes, column)
                        | (bit(high[0], source) << 5)
                        | (bit(high[1], source) << 6);
                }
            }
            state.sprites[count] = VtSprite {
                pixels,
                attribute,
                x,
            };
            if index == 0 {
                state.sprite_zero_in_line = true;
            }
            count += 1;
        }
        state.sprite_count = u8::try_from(count).unwrap_or(8);
    }

    /// The pixel of the dot (`RunNoSkip`'s pixel stage and `PPU_VT03::GetPalIndex`).
    fn vt_pixel(&mut self, state: &mut VtState, mode: u8) {
        #[allow(clippy::cast_sign_loss)] // 0..256 here.
        let x = self.dot as usize;
        let width = if mode & SP16EN != 0 && mode & PIX16EN != 0 {
            16
        } else {
            8
        };
        let clip_left = x < 8;
        let background = if self.mask & 0x08 != 0 && (!clip_left || self.mask & 0x02 != 0) {
            state.tile_line[x + usize::from(self.fine_x)]
        } else {
            0
        };
        let mut shown = background;
        if self.mask & 0x10 != 0 && (!clip_left || self.mask & 0x04 != 0) {
            for slot in 0..usize::from(state.sprite_count) {
                let sprite = state.sprites[slot];
                let Some(column) = x.checked_sub(usize::from(sprite.x)) else {
                    continue;
                };
                if column >= width {
                    continue;
                }
                let pixel = sprite.pixels[column];
                if pixel & 0x63 == 0 {
                    continue;
                }
                if slot == 0 && state.sprite_zero_in_line && background & 0x63 != 0 && x < 255 {
                    state.sprite_zero_hit_pending = true;
                    state.sprite_zero_in_line = false;
                }
                if !(background & 0x63 != 0 && sprite.attribute & 0x20 != 0) {
                    shown = pixel | 0x10;
                }
                break;
            }
        }
        let index = usize::from(if shown & 0x63 == 0 { 0 } else { shown });
        let gray = if self.mask & 0x01 != 0 { 0x30 } else { 0x3F };
        let (nes, color) = if mode & COLCOMP != 0 && state.chip == VtChip::Vt369 {
            // `PPU_VT369::GetPalIndex`: RGB 5-5-5, `$3F80+n` high byte, `$3F00+n` low.
            let fifteen = ((u16::from(state.palette[index | 0x80]) << 8)
                + u16::from(state.palette[index]))
                & 0x7FFF;
            Self::vt369_decode(state, fifteen)
        } else if mode & COLCOMP != 0 {
            let twelve = ((u16::from(state.palette[index | 0x80]) << 6)
                + u16::from(state.palette[index]))
                & 0x0FFF;
            let twelve = twelve & (0x0FC0 | u16::from(gray));
            state.used = true;
            let decoded = &mut state.decoded[usize::from(twelve)];
            if decoded.0 == 0 {
                let rgb = match state.chip {
                    VtChip::Vt03 => vt03_rgb(twelve),
                    VtChip::Vt32 | VtChip::Vt369 => vt32_rgb(twelve),
                };
                *decoded = (VT_COLOR | rgb, nearest_index(rgb));
            }
            (decoded.1, decoded.0)
        } else {
            let nes = state.palette[index] & gray;
            (nes, u32::from(nes))
        };
        #[allow(clippy::cast_sign_loss)] // A visible line.
        let at = self.scanline as usize * super::SCREEN_WIDTH + x;
        if let Some(pixel) = self.pixels.get_mut(at) {
            *pixel = nes;
        }
        if let Some(cell) = state.colors.get_mut(at) {
            *cell = color;
        }
    }

    /// A VT369 15-bit colour, as `(nearest NES index, VT_COLOR | rgb)`, decoded once.
    fn vt369_decode(state: &mut VtState, fifteen: u16) -> (u8, u32) {
        state.used = true;
        let decoded = &mut state.decoded[usize::from(fifteen & 0x7FFF)];
        if decoded.0 == 0 {
            let rgb = vt369_rgb(fifteen);
            *decoded = (VT_COLOR | rgb, nearest_index(rgb));
        }
        (decoded.1, decoded.0)
    }

    /// The fetches of a dot in the VT369's enhanced mode (`PPU_VT369::RunNoSkipEnhanced`): one
    /// or two nametable bytes a tile, its 4 or 8 bpp pixels read linearly from the ROM.
    #[allow(clippy::too_many_lines)] // One port of the reference's dot stage.
    fn vt_fetch369<K: BoardKind>(
        &mut self,
        state: &mut VtState,
        cart: Cart<'_, '_, K>,
        pre_render: bool,
    ) {
        let dot = self.dot;
        if pre_render && (279..=303).contains(&dot) {
            self.v = (self.v & !0x7BE0) | (self.t & 0x7BE0);
        }
        let background = dot < 256 || (320..336).contains(&dot);
        if background {
            let wide = Self::vt_reg(cart, 0x50) & 0x01 != 0;
            match dot & 7 {
                0 => {
                    if Self::vt_reg(cart, 0x106) & 0x02 != 0 {
                        self.v &= !0x0C00;
                    }
                    let address = if wide {
                        (self.v << 1) & 0x0FFF
                    } else {
                        self.v & 0x0FFF
                    };
                    state.render[0] = self.vt_nametable(cart, 0x2000 | address);
                }
                2 => {
                    let hires_flat = Self::vt_reg(cart, 0x1C) & 0x0C == 0x0C;
                    state.render[1] = if wide {
                        self.vt_nametable(cart, 0x2000 | (((self.v << 1) | 1) & 0x0FFF))
                    } else {
                        let address = 0x23C0
                            | (self.v & 0x0C00)
                            | ((self.v >> 4) & 0x38)
                            | ((self.v >> 2) & 0x07);
                        if hires_flat {
                            0
                        } else {
                            (self.vt_nametable(cart, address)
                                >> (((self.v >> 4) & 4) | (self.v & 2)))
                                & 3
                        }
                    };
                }
                3 => {
                    let r1c = Self::vt_reg(cart, 0x1C);
                    let high = if r1c & 0x08 != 0 && r1c & 0x04 == 0 {
                        0
                    } else {
                        u32::from(state.render[1]) << 12
                    };
                    state.pattern369 = (high
                        | (u32::from(state.render[0]) << 4)
                        | u32::from((self.v >> 11) & 0x0E))
                        << (r1c & 3);
                }
                5 if Self::vt_reg(cart, 0x1C) & 0x04 != 0 => {
                    // `RunNoSkipHiRes`: 16 by 16 pixels a tile, of which the frame keeps the even
                    // column of the even line (NS14).
                    #[allow(clippy::cast_sign_loss)] // 5..=253 or 325/333.
                    let slot = if dot < 256 { dot + 11 } else { dot - 325 } as usize;
                    let r1c = Self::vt_reg(cart, 0x1C);
                    let pattern = state.pattern369 << 2;
                    let (source, offset) = if Self::vt_reg(cart, 0x1E) & 0x01 != 0 {
                        (VT_ROM_BACKGROUND, pattern)
                    } else {
                        let index = if self.control & 0x10 != 0 { 0x12 } else { 0x16 };
                        let unit = if r1c & 0x08 != 0 { 10 } else { 13 };
                        let bank = u32::from(Self::vt_reg(cart, index));
                        (
                            VT_ROM_RELATIVE,
                            pattern.wrapping_add(bank.wrapping_shl(unit + u32::from(r1c & 3))),
                        )
                    };
                    let mut cells = [0u8; 8];
                    // Only the 8 bpp form exists (4 bpp "not implemented yet" in the reference).
                    if wide || r1c & 3 == 2 {
                        for (at, cell) in (0u32..).zip(cells.iter_mut()) {
                            *cell = Self::vt_rom(cart, source, offset + 2 * at);
                        }
                    }
                    if let Some(line) = state.tile_line.get_mut(slot..slot + 8) {
                        line.copy_from_slice(&cells);
                    }
                    state.pattern369 = 0;
                }
                5 => {
                    let r1c = Self::vt_reg(cart, 0x1C);
                    #[allow(clippy::cast_sign_loss)] // 5..=253 or 325/333.
                    let slot = if dot < 256 { dot + 11 } else { dot - 325 } as usize;
                    let (source, offset) = if Self::vt_reg(cart, 0x1E) & 0x01 != 0 {
                        (VT_ROM_BACKGROUND, state.pattern369)
                    } else {
                        // The prefetched tiles use no background bank offset.
                        let bg = if dot < 256 { state.render[1] >> 1 } else { 0 };
                        let index = if self.control & 0x10 != 0 { 0x12 } else { 0x16 };
                        let bank = u32::from(Self::vt_reg(cart, (index + usize::from(bg)) & 0xFF))
                            .wrapping_sub(u32::from(bg));
                        let unit = if r1c & 0x08 != 0 { 10 } else { 13 };
                        (
                            VT_ROM_RELATIVE,
                            state
                                .pattern369
                                .wrapping_add(bank.wrapping_shl(unit + u32::from(r1c & 3))),
                        )
                    };
                    let mut cells = [0u8; 8];
                    if r1c & 3 == 2 {
                        for (at, cell) in (0u32..).zip(cells.iter_mut()) {
                            *cell = Self::vt_rom(cart, source, offset + at);
                        }
                    } else {
                        for (at, pair) in (0u32..).zip(cells.chunks_exact_mut(2)) {
                            let byte = Self::vt_rom(cart, source, offset + at);
                            pair[0] = byte & 0x0F;
                            pair[1] = byte >> 4;
                        }
                    }
                    if let Some(line) = state.tile_line.get_mut(slot..slot + 8) {
                        line.copy_from_slice(&cells);
                    }
                    state.pattern369 = 0;
                }
                7 => {
                    self.vt_increment_h();
                    if dot == 255 {
                        self.vt_increment_v();
                    }
                }
                _ => {}
            }
        } else if dot == 256 {
            self.v = (self.v & !0x041F) | (self.t & 0x041F);
            let line = if pre_render { -1 } else { self.scanline };
            if Self::vt_reg(cart, 0x1C) & 0x04 != 0 {
                self.vt_sprites369_hires(state, cart, line);
            } else {
                self.vt_sprites369(state, cart, line);
            }
        }
    }

    /// A byte of the 512-byte enhanced OAM.
    fn vt_oam369(&self, state: &VtState, index: usize) -> u8 {
        if index < 0x100 {
            self.oam[index]
        } else {
            state.oam_high[index & 0xFF]
        }
    }

    /// `PPU_VT369::ProcessSpritesEnhanced`: the sprites of the next line, all of them (64, or
    /// 128 with `$201D` D0), highest number first so that sprite 0 draws last.
    #[allow(clippy::too_many_lines)] // One port of the reference's sprite stage.
    fn vt_sprites369<K: BoardKind>(
        &mut self,
        state: &mut VtState,
        cart: Cart<'_, '_, K>,
        line: i32,
    ) {
        state.sprites369.clear();
        let (r10, r1c, r1d, r1e) = (
            Self::vt_reg(cart, 0x10),
            Self::vt_reg(cart, 0x1C),
            Self::vt_reg(cart, 0x1D),
            Self::vt_reg(cart, 0x1E),
        );
        let count = if r1d & 0x01 != 0 { 128 } else { 64 };
        for number in (0..count).rev() {
            let (y, x, mut tile, attribute) = if r1e & 0x04 == 0 {
                let base = number << 2;
                (
                    self.vt_oam369(state, base),
                    self.vt_oam369(state, base + 3),
                    u16::from(self.vt_oam369(state, base + 1))
                        | ((u16::from(self.vt_oam369(state, base + 2)) << 6) & 0x700),
                    self.vt_oam369(state, base + 2),
                )
            } else {
                (
                    self.vt_oam369(state, number),
                    self.vt_oam369(state, 0x180 | number),
                    u16::from(self.vt_oam369(state, 0x080 | number))
                        | ((u16::from(self.vt_oam369(state, 0x100 | number)) << 6) & 0x700),
                    self.vt_oam369(state, 0x100 | number),
                )
            };
            let negative = r1d & 0x08 != 0;
            let (mut x, mut y) = (i32::from(x), i32::from(y));
            let (palette, flip_h, flip_v, behind) = if negative {
                if attribute & 0x40 != 0 {
                    x -= 256;
                }
                if attribute & 0x80 != 0 {
                    y -= 256;
                }
                (
                    ((attribute << 4) & 0x30) | ((attribute << 1) & 0x40),
                    false,
                    false,
                    false,
                )
            } else {
                (
                    (attribute << 4) & 0x30,
                    attribute & 0x40 != 0,
                    attribute & 0x80 != 0,
                    attribute & 0x20 != 0,
                )
            };
            if r1c & 0x80 != 0 {
                tile &= 0xFF;
            }
            if r1e == 0x0F && r1d == 0x0B && r10 & 0x10 != 0 {
                // "Needed for Cross River".
                tile = (tile & 0x3F) | ((tile >> 2) & !0x3F);
            }
            let tall_control = self.control & 0x20 != 0;
            let right_table = if r1e & 0x01 == 0 {
                if tall_control {
                    tile & 0x01 != 0
                } else {
                    self.control & 0x08 != 0
                }
            } else {
                false
            };
            if tall_control {
                tile &= !0x01;
            }
            let height = if r1d & 0x04 != 0 || tall_control {
                15
            } else {
                7
            };
            let mut row = line - y;
            if !(0..=height).contains(&row) {
                continue;
            }
            if flip_v {
                row = height - row;
            }
            #[allow(clippy::cast_sign_loss)] // 0..=15.
            let row = row as u32;
            let mut pattern = u32::from(tile) << 6;
            if r1d & 0x04 != 0 {
                pattern <<= 1;
            }
            pattern += row << 3;
            let narrow = r1d & 0x02 == 0 && r1d & 0x04 == 0 && r1c & 0x20 == 0;
            if narrow {
                pattern >>= 1;
            }
            let (source, offset) = if r1e & 0x01 != 0 {
                (VT_ROM_SPRITES, pattern)
            } else {
                let bank = u32::from(Self::vt_reg(cart, if right_table { 0x12 } else { 0x16 }));
                let unit = if r1c & 0x80 != 0 { 10 } else { 13 };
                (
                    VT_ROM_RELATIVE,
                    pattern.wrapping_add(bank << (unit + u32::from((r1c >> 4) & 3))),
                )
            };
            let mut byte = |at: u32| Self::vt_rom(cart, source, offset.wrapping_add(at));
            let mut pixels = [0u8; 32];
            if r1d & 0x02 != 0 {
                // 16 pixels of 4 bpp.
                for (at, pair) in (0u32..).zip(pixels[..16].chunks_exact_mut(2)) {
                    let value = byte(at);
                    pair[0] = palette | (value & 0x0F);
                    pair[1] = palette | (value >> 4);
                }
                if flip_h {
                    pixels[..16].reverse();
                }
                for pixel in &mut pixels[..16] {
                    if *pixel == palette {
                        *pixel = 0;
                    }
                }
            } else if narrow {
                for (at, pair) in (0u32..).zip(pixels[..8].chunks_exact_mut(2)) {
                    let value = byte(at);
                    pair[0] = palette | (value & 0x0F);
                    pair[1] = palette | (value >> 4);
                }
                if flip_h {
                    pixels[..8].reverse();
                }
                for pixel in &mut pixels[..8] {
                    if *pixel == palette {
                        *pixel = 0;
                    }
                }
            } else {
                // 8 pixels of 8 bpp.
                for (at, pixel) in (0u32..).zip(pixels[..8].iter_mut()) {
                    *pixel = byte(at);
                }
                if flip_h {
                    pixels[..8].reverse();
                }
            }
            #[allow(clippy::cast_possible_truncation)] // -256..256.
            state.sprites369.push(Vt369Sprite {
                pixels,
                width: 0,
                x: x as i16,
                behind,
                zero: number == 0,
            });
        }
    }

    /// `PPU_VT369::ProcessSpritesHiRes`: the `HiRes` mode's sprites, 4 to 32 pixels wide, of which
    /// the frame keeps the even column of the even line (as [`Self::vt_fetch369`]'s tiles).
    #[allow(clippy::too_many_lines)] // One port of the reference's sprite stage.
    fn vt_sprites369_hires<K: BoardKind>(
        &mut self,
        state: &mut VtState,
        cart: Cart<'_, '_, K>,
        line: i32,
    ) {
        state.sprites369.clear();
        let (r1c, r1d) = (Self::vt_reg(cart, 0x1C), Self::vt_reg(cart, 0x1D));
        let count = if r1d & 0x01 != 0 { 128 } else { 64 };
        let tall = r1d & 0x04 != 0 || self.control & 0x20 != 0;
        for number in (0..count).rev() {
            let mut eight_bpp = r1c & 0x10 == 0;
            let (mut width, mut height) = (8u32, 8i32);
            let (mut flip_h, mut flip_v, mut behind) = (false, false, false);
            let (mut x, mut y, mut tile, palette);
            if state.eight_byte {
                // The "VT389" eight-byte entries.
                let entry = |at: usize| self.vt_oam369(state, ((number << 3) + at) & 0x1FF);
                y = i32::from(entry(0)) - 1;
                x = i32::from(entry(7));
                tile = u32::from(entry(1)) | (u32::from(entry(2)) << 8);
                palette = entry(6) << 4;
                width = 4 << ((entry(3) >> 4) & 3);
                height = 4 << ((entry(3) >> 2) & 3);
                eight_bpp = entry(3) & 0x80 != 0;
                flip_h = entry(6) & 0x40 != 0;
                flip_v = entry(6) & 0x80 != 0;
            } else {
                let (y_raw, x_raw, tile_low, attribute) = if r1d & 0x01 == 0 {
                    let base = number << 2;
                    (
                        i32::from(self.vt_oam369(state, base)) - 1,
                        self.vt_oam369(state, base + 3),
                        self.vt_oam369(state, base + 1),
                        self.vt_oam369(state, base + 2),
                    )
                } else {
                    (
                        i32::from(self.vt_oam369(state, number)),
                        self.vt_oam369(state, 0x180 | number),
                        self.vt_oam369(state, 0x080 | number),
                        self.vt_oam369(state, 0x100 | number),
                    )
                };
                y = y_raw;
                x = i32::from(x_raw);
                tile = u32::from(tile_low) | ((u32::from(attribute) << 6) & 0x700);
                if tall {
                    height = 16;
                    tile >>= 1;
                }
                if r1d & 0x08 != 0 {
                    if attribute & 0x40 != 0 {
                        x -= 256;
                    }
                    if attribute & 0x80 != 0 {
                        y -= 256;
                    }
                    palette = ((attribute << 4) & 0x30) | ((attribute << 1) & 0x40);
                } else {
                    flip_h = attribute & 0x40 != 0;
                    flip_v = attribute & 0x80 != 0;
                    behind = attribute & 0x20 != 0;
                    palette = (attribute << 4) & 0x30;
                }
            }
            let mut row = line - y;
            if flip_v {
                row = height - 1 - row;
            }
            if !(0..height).contains(&row) {
                continue;
            }
            #[allow(clippy::cast_sign_loss)] // 0..32.
            let (row, height) = (row as u32, height as u32);
            // A flipped sprite shows its odd line and, horizontally, its odd column.
            let odd_line = |size: u32| if flip_v { size } else { 0 };
            let mut pixels = [0u8; 32];
            if eight_bpp {
                let base = tile * width * height * 4 + row * width * 4 + odd_line(width * 2);
                for (column, pixel) in (0..width).zip(pixels.iter_mut()) {
                    let at = if flip_h {
                        2 * width - 1 - 2 * column
                    } else {
                        2 * column
                    };
                    *pixel = Self::vt_rom(cart, VT_ROM_SPRITES, base + at);
                }
            } else {
                let base = tile * width * height * 2 + row * width * 2 + odd_line(width);
                for (column, pixel) in (0..width).zip(pixels.iter_mut()) {
                    let value = if flip_h {
                        Self::vt_rom(cart, VT_ROM_SPRITES, base + width - 1 - column) >> 4
                    } else {
                        Self::vt_rom(cart, VT_ROM_SPRITES, base + column) & 0x0F
                    };
                    *pixel = if value == 0 { 0 } else { palette | value };
                }
            }
            #[allow(clippy::cast_possible_truncation)] // -256..256, 4..=32.
            state.sprites369.push(Vt369Sprite {
                pixels,
                width: width as u8,
                x: x as i16,
                behind,
                zero: number == 0,
            });
        }
    }

    /// The pixel of a dot in the VT369's enhanced mode (`RunNoSkipEnhanced`'s pixel stage,
    /// `PPU_VT369::GetPalIndex`): every sprite of the line is tried, the last opaque one wins.
    fn vt_pixel369<K: BoardKind>(&mut self, state: &mut VtState, cart: Cart<'_, '_, K>) {
        #[allow(clippy::cast_sign_loss)] // 0..256 here.
        let x = self.dot as usize;
        let clip_left = x < 8;
        let background = if self.mask & 0x08 != 0 && (!clip_left || self.mask & 0x02 != 0) {
            state.tile_line[x + usize::from(self.fine_x)]
        } else {
            0
        };
        let mut shown = u16::from(background);
        if self.mask & 0x10 != 0 && (!clip_left || self.mask & 0x04 != 0) {
            let register_mask = if Self::vt_reg(cart, 0x1D) & 0x02 != 0 {
                15
            } else {
                7
            };
            #[allow(clippy::cast_possible_wrap, clippy::cast_possible_truncation)] // 0..256.
            let at = x as i32;
            for sprite in &state.sprites369 {
                let column = at - i32::from(sprite.x);
                let width_mask = if sprite.width == 0 {
                    register_mask
                } else {
                    i32::from(sprite.width) - 1
                };
                if column & !width_mask != 0 {
                    continue;
                }
                #[allow(clippy::cast_sign_loss)] // 0..=15.
                let pixel = sprite.pixels[column as usize];
                if pixel == 0 {
                    continue;
                }
                if sprite.zero {
                    state.sprite_zero_hit_pending = true;
                }
                if !(background != 0 && sprite.behind) {
                    shown = u16::from(pixel) | 0x100;
                }
            }
        }
        let index = usize::from(shown) << 1;
        let fifteen =
            (u16::from(state.palette[index]) | (u16::from(state.palette[index | 1]) << 8)) & 0x7FFF;
        let (nes, color) = Self::vt369_decode(state, fifteen);
        #[allow(clippy::cast_sign_loss)] // A visible line.
        let at = self.scanline as usize * super::SCREEN_WIDTH + x;
        if let Some(pixel) = self.pixels.get_mut(at) {
            *pixel = nes;
        }
        if let Some(cell) = state.colors.get_mut(at) {
            *cell = color;
        }
    }
}
