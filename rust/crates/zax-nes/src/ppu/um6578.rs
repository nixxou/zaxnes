//! UMC's UM6578 PPU (lot UM6578, `docs/progress/UM6578.md`): a 2C02 with a 16-bit address space,
//! word nametables, 2 or 4 bits per pixel and a 64-byte palette at CPU `$2040-$207F`.
//!
//! NintendulatorNRS 2026-11-06 (`src-main/src/UM6578.cpp`, GPL-2, read, not copied) is the
//! reference:
//!
//! * the PPU's space: `$0000-$1FFF` 8 KiB of the chip's VRAM, `$2000-$27FF` 2 KiB of the chip's
//!   nametable RAM (not mirrored, `$2800-$7FFF` open), `$8000-$FFFF` the cartridge's 32 KiB of
//!   CHR-RAM; `$2006` keeps bit 15, `$2007` reads are always buffered (no palette window);
//! * `$2008`: D7 4 bpp, D0 nametables in the 2 KiB RAM (one table) instead of the 8 KiB VRAM,
//!   D2-D3 the sprite pattern base (`<< 10`, `$1000`/`$2000`; D3 alone for 8x16 sprites);
//! * a nametable entry is a **word**: the low byte the tile, the high byte's D4-D7 the palette and
//!   D0-D3 the pattern address bits 12-15; in 4 bpp the tile's low bit is ignored and planes 2-3
//!   follow at +16; nametables are 32 rows, the coarse Y wrapping at 31;
//! * a background pixel is `palette nibble * 4 + pattern` (the nibble masked to D2-D3 in 4 bpp),
//!   a sprite pixel `$10 + attribute * 4 + pattern`; a pixel is transparent when its index ANDed
//!   with `$0F` (4 bpp) or `$03` (2 bpp) is 0; the colour is `palette[index & $3F]`;
//! * the horizontal copy is at dot 256 and the vertical copy over dots 279-303 of the pre-render
//!   line copies bit 15 too.
//!
//! The 2C02's timing (vblank, NMI, the odd frame's skipped dot, `$2000`-`$2005`) is the 2C02's
//! own code; only the fetches, the pixels and `$2006`/`$2007` are this file's. The loop is one
//! dot at a time and runs for a UM6578 game alone (`BoardKind::UM6578`), so no other game's
//! frame sees any of it. It fills no tile records: the 3D view shows the flat picture.
use super::{Cart, Ppu2C02, VISIBLE_SCANLINES};
use crate::cartridges::{BoardKind, Cartridge};
use crate::state::{InvalidState, StateReader, StateWriter};

/// Size of the chip's VRAM, the PPU's `$0000-$1FFF`.
const VRAM_SIZE: usize = 0x2000;

/// Size of the chip's nametable RAM, the PPU's `$2000-$27FF`.
const NAMETABLE_SIZE: usize = 0x0800;

/// One background line, as NintendulatorNRS's `TileData`: the two prefetched tiles of the line
/// before at 0-15, the line's 32 tiles from 16, room for the fine scroll and an overrun tile.
const TILE_LINE: usize = 16 + 256 + 16;

/// A sprite of the line, fetched in the horizontal blank before it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct LineSprite {
    /// Eight pixels, left to right: the attribute's palette in D2-D3, the pattern in D0-D1.
    pixels: [u8; 8],
    attribute: u8,
    x: u8,
}

/// The chip's own state beside the 2C02's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Um6578State {
    vram: Box<[u8; VRAM_SIZE]>,
    nametables: Box<[u8; NAMETABLE_SIZE]>,
    palette: [u8; 64],
    mode: u8,
    tile_line: [u8; TILE_LINE],
    nametable_low: u8,
    nametable_high: u8,
    pattern_address: u16,
    sprites: [LineSprite; 8],
    sprite_count: u8,
    sprite_zero_in_line: bool,
    sprite_zero_hit_pending: bool,
}

impl Um6578State {
    pub(crate) fn new() -> Self {
        Self {
            vram: Box::new([0; VRAM_SIZE]),
            nametables: Box::new([0; NAMETABLE_SIZE]),
            palette: [0; 64],
            mode: 0,
            tile_line: [0; TILE_LINE],
            nametable_low: 0,
            nametable_high: 0,
            pattern_address: 0,
            sprites: [LineSprite::default(); 8],
            sprite_count: 0,
            sprite_zero_in_line: false,
            sprite_zero_hit_pending: false,
        }
    }

    /// The colour mask of `$2008` D7: a pixel is opaque when its index has a bit under it.
    const fn color_mask(&self) -> u8 {
        if self.mode & 0x80 != 0 {
            0x0F
        } else {
            0x03
        }
    }

    pub(crate) fn save(&self, writer: &mut StateWriter) {
        writer.write_raw(&self.vram[..]);
        writer.write_raw(&self.nametables[..]);
        writer.write_raw(&self.palette);
        writer.write_u8(self.mode);
        writer.write_raw(&self.tile_line);
        writer.write_u8(self.nametable_low);
        writer.write_u8(self.nametable_high);
        writer.write_u16(self.pattern_address);
        for sprite in &self.sprites {
            writer.write_raw(&sprite.pixels);
            writer.write_u8(sprite.attribute);
            writer.write_u8(sprite.x);
        }
        writer.write_u8(self.sprite_count);
        writer.write_bool(self.sprite_zero_in_line);
        writer.write_bool(self.sprite_zero_hit_pending);
    }

    pub(crate) fn load(&mut self, reader: &mut StateReader) -> Result<(), InvalidState> {
        reader.read_into(&mut self.vram[..])?;
        reader.read_into(&mut self.nametables[..])?;
        reader.read_into(&mut self.palette)?;
        self.mode = reader.read_u8()?;
        reader.read_into(&mut self.tile_line)?;
        self.nametable_low = reader.read_u8()?;
        self.nametable_high = reader.read_u8()?;
        self.pattern_address = reader.read_u16()?;
        for sprite in &mut self.sprites {
            reader.read_into(&mut sprite.pixels)?;
            sprite.attribute = reader.read_u8()?;
            sprite.x = reader.read_u8()?;
        }
        self.sprite_count = reader.read_u8()?.min(8);
        self.sprite_zero_in_line = reader.read_bool()?;
        self.sprite_zero_hit_pending = reader.read_bool()?;
        Ok(())
    }
}

/// Reverses the bits of a pattern byte: the leftmost pixel is D7.
const fn pixel_bit(pattern: u8, column: usize) -> u8 {
    (pattern >> (7 - column)) & 1
}

impl Ppu2C02 {
    /// Turns the chip's PPU on (a UM6578 game) or off (any other); called when a cartridge is
    /// attached, before the power-on.
    pub fn set_um6578(&mut self, on: bool) {
        self.um6578 = on.then(|| Box::new(Um6578State::new()));
    }

    /// The chip's `$2008` and 64-byte palette, for the debugger and the tests; `None` on a 2C02.
    #[must_use]
    pub fn um6578_mode_and_palette(&self) -> Option<(u8, [u8; 64])> {
        self.um6578
            .as_deref()
            .map(|state| (state.mode, state.palette))
    }

    /// Whether this is the UM6578's PPU.
    #[must_use]
    pub fn is_um6578(&self) -> bool {
        self.um6578.is_some()
    }

    /// A CPU read of `$2008` or `$2040-$207F`; `None` for the other addresses, which read the
    /// registers `$2000-$2007` mirror as on the 2C02 (`PPU_UM6578::IntRead`).
    pub(crate) fn um6578_read_register(&self, address: u16) -> Option<u8> {
        let state = self.um6578.as_deref()?;
        match address {
            0x2008 => Some(state.mode),
            0x2040..=0x207F => Some(state.palette[usize::from(address & 0x3F)]),
            _ => None,
        }
    }

    /// A CPU write of `$2008-$3FFF`: `$2008` and the palette; the rest is not decoded
    /// (`PPU_UM6578::IntWrite`: the registers are not mirrored for writes).
    pub(crate) fn um6578_write_register(&mut self, address: u16, value: u8) {
        let Some(state) = self.um6578.as_deref_mut() else {
            return;
        };
        match address {
            0x2008 => state.mode = value,
            0x2040..=0x207F => state.palette[usize::from(address & 0x3F)] = value,
            _ => {}
        }
    }

    /// A byte of the PPU's 16-bit space, as the PPU reads it (rendering and `$2007`).
    fn um6578_read_memory(state: &Um6578State, address: u16, cartridge: Option<&Cartridge>) -> u8 {
        match address {
            0x0000..=0x1FFF => state.vram[usize::from(address)],
            0x2000..=0x27FF => state.nametables[usize::from(address & 0x07FF)],
            0x8000..=0xFFFF => cartridge.map_or(0, |cartridge| {
                let chr = cartridge.chr_ram();
                if chr.is_empty() {
                    0
                } else {
                    chr[(cartridge.um6578_chr_base() + usize::from(address & 0x7FFF)) % chr.len()]
                }
            }),
            // `PPU::OpenBus`: nothing drives the bus there.
            _ => 0,
        }
    }

    /// A byte written to the PPU's space by `$2007` or the chip's DMA.
    pub(crate) fn um6578_write_memory(
        &mut self,
        address: u16,
        value: u8,
        cartridge: Option<&mut Cartridge>,
    ) {
        let Some(state) = self.um6578.as_deref_mut() else {
            return;
        };
        match address {
            0x0000..=0x1FFF => state.vram[usize::from(address)] = value,
            0x2000..=0x27FF => state.nametables[usize::from(address & 0x07FF)] = value,
            0x8000..=0xFFFF => {
                if let Some(cartridge) = cartridge {
                    let base = cartridge.um6578_chr_base();
                    let chr = cartridge.chr_ram_mut();
                    if !chr.is_empty() {
                        let at = (base + usize::from(address & 0x7FFF)) % chr.len();
                        chr[at] = value;
                    }
                }
            }
            _ => {}
        }
    }

    /// `$2007` read: the buffered byte, then the buffer refilled from `v` and `v` stepped.
    pub(super) fn um6578_read_data<K: BoardKind>(&mut self, cart: Cart<'_, '_, K>) -> u8 {
        let value = self.read_buffer;
        if !self.um6578_rendering() {
            if let Some(state) = self.um6578.as_deref() {
                self.read_buffer = Self::um6578_read_memory(state, self.v, cart.as_deref());
            }
        }
        self.um6578_step_address();
        value
    }

    /// `$2007` write: the byte to `v` (not while rendering, `IOMode` 2), then `v` stepped.
    pub(super) fn um6578_write_data<K: BoardKind>(&mut self, value: u8, cart: Cart<'_, '_, K>) {
        if !self.um6578_rendering() {
            self.um6578_write_memory(self.v, value, cart.as_deref_mut());
        }
        self.um6578_step_address();
    }

    /// `$2006`: all 16 bits (`PPU_UM6578::Write6`).
    pub(super) fn um6578_write_address(&mut self, value: u8) {
        if self.write_toggle {
            self.t = (self.t & 0xFF00) | u16::from(value);
            self.v = self.t;
        } else {
            self.t = (self.t & 0x00FF) | (u16::from(value) << 8);
        }
        self.write_toggle = !self.write_toggle;
    }

    /// `$2005`: the 2C02's, without its netlist glitches.
    pub(super) fn um6578_write_scroll(&mut self, value: u8) {
        if self.write_toggle {
            self.t = (self.t & 0x8FFF) | (u16::from(value & 0x07) << 12);
            self.t = (self.t & 0xFC1F) | (u16::from(value & 0xF8) << 2);
        } else {
            self.t = (self.t & 0xFFE0) | u16::from(value >> 3);
            self.fine_x = value & 0x07;
        }
        self.write_toggle = !self.write_toggle;
    }

    /// `$2001`: the mask, without the 2C02's mid-dot rendering switch.
    pub(super) fn um6578_write_mask(&mut self, value: u8) {
        if ((value ^ self.mask) & 0xE0) != 0 {
            self.note_emphasis(value);
        }
        self.mask = value;
    }

    /// Rendering on, on a line that renders (`IsRendering`).
    fn um6578_rendering(&self) -> bool {
        self.rendering_enabled()
            && (self.scanline < VISIBLE_SCANLINES || self.scanline == self.pre_render_scanline())
    }

    /// The address step of a `$2007` access: the scroll increments while rendering, +1 or +32
    /// otherwise, over 16 bits.
    fn um6578_step_address(&mut self) {
        if self.um6578_rendering() {
            self.um6578_increment_v();
            self.um6578_increment_h();
        } else {
            let step = if self.control & 0x04 != 0 { 32 } else { 1 };
            self.v = self.v.wrapping_add(step);
        }
    }

    /// Coarse X, wrapping into the next horizontal table (the 2C02's).
    fn um6578_increment_h(&mut self) {
        if self.v & 0x001F == 0x001F {
            self.v = (self.v & !0x001F) ^ 0x0400;
        } else {
            self.v = self.v.wrapping_add(1);
        }
    }

    /// Fine and coarse Y, the tables being 32 rows high (`PPU_UM6578::IncrementV`).
    fn um6578_increment_v(&mut self) {
        if self.v & 0x7000 == 0x7000 {
            self.v &= 0x0FFF;
            if self.v & 0x03E0 == 0x03E0 {
                self.v ^= 0x0BE0;
            } else {
                self.v = self.v.wrapping_add(0x20);
            }
        } else {
            self.v = self.v.wrapping_add(0x1000);
        }
    }

    /// Runs `count` dots of the chip (`PPU_UM6578::RunNoSkip`): the 2C02's counters, its frame
    /// flags at dot 1, and this file's fetches and pixels.
    pub(super) fn um6578_run_dots<K: BoardKind>(&mut self, count: i64, cart: Cart<'_, '_, K>) {
        for _ in 0..count {
            self.advance_counters();
            self.um6578_dot(cart);
        }
    }

    fn um6578_dot<K: BoardKind>(&mut self, cart: Cart<'_, '_, K>) {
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
            } else if pre_render {
                self.vblank_flag = false;
                self.sprite_zero_hit = false;
                self.sprite_overflow = false;
                self.suppress_vblank = false;
                self.begin_rendered_frame();
                self.after_reset = false;
            }
        }
        let Some(mut state) = self.um6578.take() else {
            return;
        };
        if state.sprite_zero_hit_pending {
            state.sprite_zero_hit_pending = false;
            self.sprite_zero_hit = true;
        }
        if self.dot == 330 {
            // `ppuCycle`: the board's timer counts lines at dot 330 when `$4034` D5 asks.
            #[cfg(feature = "board-405")]
            if let Some(cartridge) = cart.as_deref_mut() {
                if let Some(board) = K::um6578(cartridge.board_mut()) {
                    board.clock_line();
                }
            }
        }
        let visible = self.scanline < VISIBLE_SCANLINES;
        if self.dot == 256 && visible {
            state.tile_line = [0; TILE_LINE];
        }
        if self.rendering_enabled() && (visible || pre_render) {
            self.um6578_fetch(&mut state, cart, pre_render);
        }
        if visible && self.dot < 256 {
            self.um6578_pixel(&mut state);
        }
        self.um6578 = Some(state);
    }

    /// The fetches of a rendering dot, on NintendulatorNRS's dots.
    fn um6578_fetch<K: BoardKind>(
        &mut self,
        state: &mut Um6578State,
        cart: Cart<'_, '_, K>,
        pre_render: bool,
    ) {
        let dot = self.dot;
        if pre_render && (279..=303).contains(&dot) {
            self.v = (self.v & !0xFBE0) | (self.t & 0xFBE0);
        }
        let background = dot < 256 || (320..336).contains(&dot);
        if background {
            match dot & 7 {
                1 => {
                    let mut address =
                        (u16::from(state.mode & 0x01) << 13) | ((self.v << 1) & 0x1FFE);
                    if state.mode & 0x01 != 0 {
                        address &= !0x1800;
                    }
                    state.nametable_low = Self::um6578_read_memory(state, address, cart.as_deref());
                    state.nametable_high =
                        Self::um6578_read_memory(state, address | 1, cart.as_deref());
                    let mut pattern = (u16::from(state.nametable_low) << 4) | (self.v >> 12);
                    if state.mode & 0x80 != 0 {
                        pattern &= !0x10;
                    }
                    state.pattern_address =
                        pattern | ((u16::from(state.nametable_high) << 12) & 0xF000);
                }
                7 => {
                    let base = if dot >= 320 {
                        usize::try_from(dot - 327).unwrap_or(0)
                    } else {
                        usize::try_from(dot + 9).unwrap_or(0)
                    };
                    Self::um6578_store_tile(state, base, cart.as_deref());
                    self.um6578_increment_h();
                    if dot == 255 {
                        self.um6578_increment_v();
                    }
                }
                _ => {}
            }
        } else if dot == 256 {
            self.v = (self.v & !0x041F) | (self.t & 0x041F);
            if !pre_render {
                self.um6578_load_sprites(state, cart);
            } else {
                state.sprite_count = 0;
                state.sprite_zero_in_line = false;
            }
        }
    }

    /// The tile fetched over the last eight dots, into the line at `base`.
    fn um6578_store_tile(state: &mut Um6578State, base: usize, cartridge: Option<&Cartridge>) {
        let four_bpp = state.mode & 0x80 != 0;
        let address = state.pattern_address;
        let plane0 = Self::um6578_read_memory(state, address, cartridge);
        let plane1 = Self::um6578_read_memory(state, address | 8, cartridge);
        let (plane2, plane3) = if four_bpp {
            (
                Self::um6578_read_memory(state, address | 0x10, cartridge),
                Self::um6578_read_memory(state, address | 0x18, cartridge),
            )
        } else {
            (0, 0)
        };
        let nibble = (state.nametable_high >> 4) & if four_bpp { 0x0C } else { 0x0F };
        let fill = nibble << 2;
        for column in 0..8 {
            let index = fill
                | pixel_bit(plane0, column)
                | (pixel_bit(plane1, column) << 1)
                | (pixel_bit(plane2, column) << 2)
                | (pixel_bit(plane3, column) << 3);
            if let Some(cell) = state.tile_line.get_mut(base + column) {
                *cell = index;
            }
        }
    }

    /// The sprites of the next line: the first eight OAM entries in range, their patterns from
    /// `$2008`'s base (`PPU_UM6578::RunNoSkip`, dots 259 and 260 of each sprite slot).
    fn um6578_load_sprites<K: BoardKind>(
        &mut self,
        state: &mut Um6578State,
        cart: Cart<'_, '_, K>,
    ) {
        let tall = self.control & 0x20 != 0;
        let height = if tall { 16 } else { 8 };
        let line = self.scanline;
        let mut count = 0usize;
        state.sprite_zero_in_line = false;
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
            let address = if tall {
                (u16::from(tile & 0xFE) << 4)
                    | ((row & 7) ^ if flip_v { 0x17 } else { 0 } ^ ((row & 8) << 1))
                    | ((u16::from(state.mode) << 10) & 0x2000)
            } else {
                (u16::from(tile) << 4)
                    | ((row & 7) ^ if flip_v { 7 } else { 0 })
                    | ((u16::from(state.mode) << 10) & 0x3000)
            };
            let low = Self::um6578_read_memory(state, address, cart.as_deref());
            let high = Self::um6578_read_memory(state, address | 8, cart.as_deref());
            let mut pixels = [0u8; 8];
            for (column, pixel) in pixels.iter_mut().enumerate() {
                let source = if attribute & 0x40 != 0 {
                    7 - column
                } else {
                    column
                };
                let pattern = pixel_bit(low, source) | (pixel_bit(high, source) << 1);
                *pixel = pattern | ((attribute & 0x03) << 2);
            }
            state.sprites[count] = LineSprite {
                pixels,
                attribute,
                x,
            };
            if index == 0 {
                state.sprite_zero_in_line = true;
            }
            count += 1;
        }
        #[allow(clippy::cast_possible_truncation)] // At most 8.
        {
            state.sprite_count = count as u8;
        }
    }

    /// The pixel of the dot (`PPU_UM6578::RunNoSkip`'s pixel stage and `GetPalIndex`).
    fn um6578_pixel(&mut self, state: &mut Um6578State) {
        #[allow(clippy::cast_sign_loss)] // 0..256 here.
        let x = self.dot as usize;
        let color_mask = state.color_mask();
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
                if column >= 8 {
                    continue;
                }
                let pixel = sprite.pixels[column];
                if pixel & 0x03 == 0 {
                    continue;
                }
                if slot == 0 && state.sprite_zero_in_line && x < 255 {
                    state.sprite_zero_hit_pending = true;
                    state.sprite_zero_in_line = false;
                }
                if !(background & color_mask != 0 && sprite.attribute & 0x20 != 0) {
                    shown = pixel | 0x10;
                }
                break;
            }
        }
        let mut color = if shown & color_mask != 0 {
            state.palette[usize::from(shown & 0x3F)]
        } else {
            state.palette[0]
        } & 0x3F;
        if self.mask & 0x01 != 0 {
            color &= 0x30;
        }
        #[allow(clippy::cast_sign_loss)] // A visible line.
        let at = self.scanline as usize * super::SCREEN_WIDTH + x;
        if let Some(pixel) = self.pixels.get_mut(at) {
            *pixel = color;
        }
    }
}
