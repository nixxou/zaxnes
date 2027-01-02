//! The 3dSen-specific tile emission contract (SPEC-02 §3.5) and the colour composition the
//! Zapper reads back from it (REQ-CORE-062).
//!
//! Every pattern byte needed here is read through the *inert* cartridge path (`ppu_peek`),
//! so capturing records cannot count an A12 rise, toggle an MMC2/MMC4 latch or disturb the
//! $2007 read buffer: the emulation is identical whether or not the host registered a video
//! callback (REQ-CORE-033). Capture therefore always runs.
//!
//! The records of a frame are cleared on the pre-render line, not when "run one frame"
//! starts: a frame runs from the end of one vblank to the start of the next, so the host
//! still receives the records of the frame that was just drawn during the vblank. The
//! Zapper no longer reads them there — AMD-021 R2-006 makes the vblank and the pre-render
//! line see the universal backdrop only.

use super::{
    palette_index, Cart, Ppu2C02, TileBuffer, SCREEN_WIDTH, SCREEN_WIDTH_I32, VISIBLE_SCANLINES,
};
use crate::cartridges::{AnyBoard, BoardKind, Cartridge, ChrFetch};
use crate::wide_decode::{
    BackgroundRow, DecodedTile, DecoderMemory, MarginDecoder, MaskingSprites,
};
use crate::{nes_colors, NametableMirroring, TileRecord};

/// The screen x where screen column `column` of a row with fine X `fine_x` starts (0 at least).
#[allow(clippy::cast_possible_truncation)] // 0..256.
fn column_x(column: i32, fine_x: i32) -> i16 {
    ((8 * column) - fine_x).max(0) as i16
}

/// Clears the pixels of background record `record` outside the screen's 256 columns (it is
/// never flipped): bit 7 of each row's byte is its leftmost pixel.
fn clip_to_screen(record: &mut TileRecord) {
    let x = i32::from(record.x);
    // The record's pixel columns 0-7 kept: those whose screen x is in 0..256.
    let first = (-x).clamp(0, 8);
    let end = (256 - x).clamp(0, 8);
    let mut row_mask = 0u64;
    for column in first..end {
        row_mask |= 1 << (7 - column);
    }
    let mask = row_mask * 0x0101_0101_0101_0101;
    record.plane0 &= mask;
    record.plane1 &= mask;
}

/// In the wide picture's palette entries, the first of the margin palette's (after the 32 of the
/// PPU's).
const MARGIN_ENTRIES: u8 = 0x20;

/// In the wide picture's palette entries, the first of the sprites drawn in the "asleep" tint
/// (their own entries, `0x10` up, here `TINT_ENTRIES` up).
const TINT_ENTRIES: u8 = 0x30;

/// How many lines below a pixel the Zapper still sees it lit, under Fidelite+.
const ZAPPER_LIGHT_LINES: i32 = 20;

/// The "asleep" tint of NES colour `colour`: its brightness in grey, the blacks kept.
const fn asleep_tint(colour: u8) -> u8 {
    if colour & 0x0F >= 0x0D {
        colour
    } else {
        colour & 0x30
    }
}

/// Where a background row of the frame was read from, kept for a margin decoder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct CapturedRow {
    row: BackgroundRow,
    y: i16,
    pattern_table: u16,
    /// The CHR banks the row was drawn with ([`crate::cartridges::ChrView::offsets`]), for a
    /// board that has a side-effect-free view: a game that switches banks during the frame (a
    /// status bar, animated tiles) has others in place once the frame is over.
    chr: Option<[usize; crate::cartridges::BankWindows::CHR_WINDOWS]>,
    /// The nametable mirroring the row was drawn with: a game that switches it during the frame
    /// (Ninja Gaiden III's status bar) has another in place once the frame is over.
    layout: NametableMirroring,
}

impl Ppu2C02 {
    /// Upper bound on the bytes the tile records of one frame occupy in a savestate, so that
    /// the host can announce a state size before serialising (REQ-ARCH-013).
    pub const MAX_TILE_RECORD_STATE_SIZE: usize = 12 + (TileBuffer::CAPACITY * 26);

    /// First column of the right-hand band the Zapper always sees as the universal backdrop
    /// (AMD-021 R2-006).
    pub const ZAPPER_BACKDROP_COLUMN: i32 = 239;

    /// Width of the unreliable left and right bands, in NES pixels (REQ-CORE-046).
    #[must_use]
    pub const fn mask_x(&self) -> i32 {
        self.mask_x
    }

    /// Width of the unreliable top and bottom bands, in NES pixels (REQ-CORE-046).
    #[must_use]
    pub const fn mask_y(&self) -> i32 {
        self.mask_y
    }

    /// Background records dropped by the capacity limit in this frame (REQ-CORE-032).
    #[must_use]
    pub const fn dropped_background_records(&self) -> usize {
        self.tiles.dropped_background()
    }

    /// Sprite records dropped by the capacity limit in this frame (REQ-CORE-032).
    #[must_use]
    pub const fn dropped_sprite_records(&self) -> usize {
        self.tiles.dropped_sprites()
    }

    pub(super) fn reset_tile_state(&mut self) {
        self.tiles.clear();
        self.frame_margin = 0;
        self.frame_vertical_margin = 0;
        self.visible_rows = crate::STANDARD_ROWS;
        self.captured_rows = [None; 31];
        self.centre_lines = (0, 240);
        self.hides_overscan = false;
        self.redrawn_from = [256; 30];
        self.redrawn_to = [0; 30];
        self.split_lines = [0; 4];
        self.row_breaks = [0; 4];
        self.uncaptured_lines = [0; 4];
        self.margin_palette = None;
        self.tiles.set_extra_columns(0);
        self.mask_x = 0;
        self.mask_y = 0;
    }

    /// Starts a new rendered frame: the record list of the previous one is dropped, and the
    /// widescreen margin of the new one is latched.
    pub(super) fn begin_rendered_frame(&mut self) {
        self.tiles.clear();
        self.vram_clock = self.vram_clock.wrapping_add(1);
        self.frame_margin = self.wide.margin();
        self.frame_vertical_margin = self.wide.vertical_margin();
        self.tinted_sprites = 0;
        self.tinted_extra = 0;
        self.tiles
            .set_extra_area(self.frame_margin / 8, self.frame_vertical_margin / 8);
        #[allow(clippy::cast_possible_truncation)] // At most 128.
        let margin = self.frame_margin as i16;
        self.visible_rows = [(-margin, 256 + margin); 30];
        self.captured_rows = [None; 31];
        self.centre_lines = (0, 240);
        self.hides_overscan = false;
        self.redrawn_from = [256; 30];
        self.redrawn_to = [0; 30];
        self.split_lines = [0; 4];
        self.row_breaks = [0; 4];
        self.uncaptured_lines = [0; 4];
        self.margin_palette = None;
    }

    /// Runs the captures owed by visible line `line` at its first dot: the sprite band, and
    /// the masks on line 0.
    ///
    /// Sprites still come before the background row of the same line (REQ-CORE-044): the
    /// row is now emitted at the *end* of that same line (R2-005), so nothing else can slip
    /// between the two.
    pub(super) fn begin_capture_line<K: BoardKind>(&mut self, line: i32, cart: Cart<'_, '_, K>) {
        if line == 0 {
            // REQ-CORE-046 reads the masks from the state at the start of visible line 0;
            // R2-005 moved the background row, not this.
            self.compute_masks(cart.as_deref());
        }

        if self.sprites_enabled() && (line & 7) == 7 {
            // REQ-CORE-039: on MMC2 and MMC4 the pattern a tile shows depends on the tiles
            // fetched before it on the line, through the $FD/$FE latches. A capture
            // therefore walks the line in display order and moves the latch forward as it
            // goes — which is why the sprites of one capture must be emitted by increasing x
            // on those two boards (REQ-CORE-044) — and puts the real latch back afterwards,
            // so that the emulation is unchanged whether or not records were built
            // (REQ-CORE-033).
            let saved_latch = cart.as_deref().map_or(0, Cartridge::chr_latch_state);
            self.capture_sprites(line, cart);
            restore_chr_latch(cart, saved_latch);
        }
    }

    /// Emits the background row owed by visible line `line`, at its last dot (R2-005).
    pub(super) fn end_capture_line<K: BoardKind>(&mut self, line: i32, cart: Cart<'_, '_, K>) {
        if self.tracks_line_scroll {
            self.keep_line_scroll(line);
        }
        if self.background_enabled() {
            let saved_latch = cart.as_deref().map_or(0, Cartridge::chr_latch_state);
            self.capture_background_row(line, cart);
            restore_chr_latch(cart, saved_latch);
        }
    }

    /// maskX and maskY, decided from the state at the start of visible line 0
    /// (REQ-CORE-046).
    fn compute_masks(&mut self, cartridge: Option<&Cartridge>) {
        (self.mask_x, self.mask_y) = match self.layout_of(cartridge) {
            NametableMirroring::Horizontal => (8, 0),
            NametableMirroring::Vertical => (0, 8),
            _ => (0, 0),
        };

        if self.left_column_masked() {
            self.mask_x = self.mask_x.max(8);
        }
    }

    // ---------------------------------------------------------------- background rows

    /// Keeps the row of line `line` for the margin decoder: its scroll, pattern table, CHR banks
    /// and mirroring as they are while it is drawn.
    fn keep_captured_row(
        &mut self,
        line: i32,
        y: i16,
        pattern_table: u16,
        cart: Option<&Cartridge>,
    ) {
        let layout = self.layout_of(cart);
        let captured = CapturedRow {
            row: BackgroundRow {
                line,
                v: self.v_row_start,
                fine_x: self.fine_x,
            },
            y,
            pattern_table,
            chr: cart
                .and_then(Cartridge::chr_peek_view)
                .map(|view| view.offsets()),
            layout,
        };
        if let Some(slot) = usize::try_from(line / 8)
            .ok()
            .and_then(|row| self.captured_rows.get_mut(row))
        {
            *slot = Some(captured);
        }
    }

    /// Emits the background row of line `line` when the fine Y scroll used to draw it is 1
    /// (REQ-CORE-037, REQ-CORE-038).
    ///
    /// **One runtime test per row, and a `const` for the column loop** (lot MF-LEG-2). The MMC5
    /// with `board-mmc5-exattr-split` and either substituting mode armed needs its per-tile
    /// state positioned on each captured column, which takes a `&mut Cartridge`; carrying that
    /// reborrow inside the loop cost `Ppu2C02::run_dots` — the function this capture inlines into
    /// — **+8.9 M instructions over 300 frames, +0.120 % on `duelito`**, on boards with nothing
    /// to position, and gating it on a `bool` did not help (+0.128 % → +0.120 %). Monomorphising
    /// the loop does: in the `false` instantiation the reborrow does not exist, and that
    /// instantiation is the only one every other board reaches. Step 4 of the progress note has
    /// the three measurements.
    fn capture_background_row<K: BoardKind>(&mut self, line: i32, cart: Cart<'_, '_, K>) {
        // AMD-021 R2-005 (supersedes point 3 of the answer to Q-004 and DEC-02-Q4 on this
        // point): the scroll is the left-edge shadow of the internal address read at the END
        // of the line, so a $2006 write made during line L reaches the row of line L itself,
        // while the vertical increment and the horizontal reload of the end of the line only
        // reach line L + 1. The one-line tolerance of REQ-CORE-037 no longer applies to the
        // instant of capture.
        let fine_y = (self.v_row_start >> 12) & 0x07;
        if fine_y != 1 {
            return;
        }

        // Exception of the original: no row is captured on line 0 under vertical mirroring
        // (REQ-CORE-037, justification).
        if line == 0 && self.layout_of(cart.as_deref()) == NametableMirroring::Vertical {
            return;
        }

        #[cfg(feature = "board-mmc5-exattr-split")]
        if cart
            .as_deref()
            .is_some_and(Cartridge::substitutes_background_tiles)
        {
            self.capture_background_row_substituted(line, cart);
            return;
        }

        self.capture_background_row_as::<K, false>(line, cart);
    }

    /// The substituting instantiation, **behind a call**: `Ppu2C02::run_dots` inlines the
    /// capture, and letting the `true` body in beside the `false` one grew that function by
    /// **+7.5 M instructions over 300 frames (+0.101 % on `duelito`)** even though an NROM never
    /// reaches it — the register pressure of a second copy, which is `docs/progress/MF-2.md`
    /// step 0's trap in the largest function of the crate. Only the MMC5 pays the call.
    #[cfg(feature = "board-mmc5-exattr-split")]
    #[inline(never)]
    fn capture_background_row_substituted<K: BoardKind>(
        &mut self,
        line: i32,
        cart: Cart<'_, '_, K>,
    ) {
        self.capture_background_row_as::<K, true>(line, cart);
    }

    fn capture_background_row_as<K: BoardKind, const SUBSTITUTED: bool>(
        &mut self,
        line: i32,
        cart: Cart<'_, '_, K>,
    ) {
        let coarse_x = self.v_row_start & 0x1F;
        let coarse_y = (self.v_row_start >> 5) & 0x1F;
        let nametable = (self.v_row_start >> 10) & 0x03;
        let fine_x_scroll = i32::from(self.fine_x);
        let pattern_table: u16 = if (self.control & 0x10) != 0 {
            0x1000
        } else {
            0x0000
        };
        let row_index = line / 8;
        #[allow(clippy::cast_possible_truncation)] // line is 0..240.
        let y = (line - 1) as i16;
        self.keep_captured_row(line, y, pattern_table, cart.as_deref());

        // Widescreen extension: `extra` more columns on each side, read on through the
        // horizontally neighbouring nametables (a 512-pixel plane that wraps), and only those
        // inside the visible range of this band kept. Standard frames have extra = 0.
        let extra = self.frame_margin / 8;
        let (visible_low, visible_high) = if extra > 0 {
            self.wide.visible_range()
        } else {
            (0, SCREEN_WIDTH_I32)
        };
        let row_width = 33 + (2 * extra);
        if extra > 0 {
            if let Some(row) = usize::try_from(line / 8)
                .ok()
                .and_then(|row| self.visible_rows.get_mut(row))
            {
                #[allow(clippy::cast_possible_truncation)] // -128 to 384.
                let range = (visible_low as i16, visible_high as i16);
                *row = range;
            }
        }

        // Lot MF-LEG-2, and the same contract as the MMC2/MMC4 latch `end_capture_line` holds
        // around this call: the MMC5's per-tile state is positioned per column below and has to
        // come back, because the tile whose nametable byte was fetched at dot 337 has its
        // attribute and pattern fetches on the **next** line (REQ-CORE-033).
        //
        // It is saved **here**, inside the monomorphised body, and not beside the latch in
        // `end_capture_line`: a `cart.as_deref_mut()` there is a reborrow in a function
        // `Ppu2C02::run_dots` inlines, and it cost `duelito` +7.1 M instructions over 300
        // frames (+0.096 %) with the loop itself already monomorphised. In the `false`
        // instantiation neither line exists.
        #[cfg(feature = "board-mmc5-exattr-split")]
        let saved_capture = if SUBSTITUTED {
            cart.as_deref()
                .map_or(0, Cartridge::background_capture_state)
        } else {
            0
        };
        // Lot WAG-FORMERDAWN: asked once per row, so that the boards that substitute without
        // giving rows (the MMC5, 284, 682) pay nothing more per tile.
        #[cfg(feature = "board-mmc5-exattr-split")]
        let board_rows = SUBSTITUTED
            && cart
                .as_deref()
                .is_some_and(Cartridge::gives_background_rows);

        for k in -extra..=(32 + extra) {
            let x = (8 * k) - fine_x_scroll;
            if x >= SCREEN_WIDTH_I32 + (8 * extra) {
                // k = 32 + extra with fine X at 0: a row has 32 records, otherwise 33
                // (REQ-CORE-038), plus the extra columns.
                continue;
            }

            if extra > 0 && (x + 8 <= visible_low || x >= visible_high) {
                continue;
            }

            let wrapped = (i32::from(coarse_x) + k).rem_euclid(64);
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // 0..64.
            let mut column = wrapped as u16;
            let mut table = nametable;
            if column > 31 {
                // The horizontally neighbouring nametable, mirroring then applied.
                table ^= 1;
                column -= 32;
            }

            let nametable_address = 0x2000 | (table << 10) | (coarse_y << 5) | column;
            // Lot MF-LEG-2: on the MMC5 with `board-mmc5-exattr-split`, the palette and the
            // CHR bank of a background tile are per tile — mode 1 reads them from the `ExRAM`
            // byte at the tile's own nametable offset, and the vertical split reads the tile
            // itself from `ExRAM` — so the board's per-tile state has to be put on *this*
            // column before its three reads below. It is restored after the loop, exactly as
            // the MMC2/MMC4 latch is (REQ-CORE-033). No other board has anything to position.
            #[cfg(feature = "board-mmc5-exattr-split")]
            if SUBSTITUTED {
                // Lot WAG-FORMERDAWN: a board whose substitution changes per pixel row (the
                // MXM-1) gives the tile's eight rows itself, a record per palette they use.
                let rows = if board_rows {
                    let tile = self.read_nametable_inner::<K>(nametable_address, cart.as_deref());
                    cart.as_deref().and_then(|cartridge| {
                        cartridge.captured_background_rows(
                            nametable_address,
                            tile,
                            (i32::from(coarse_x) + k).div_euclid(64),
                            pattern_table,
                        )
                    })
                } else {
                    None
                };
                if let Some(rows) = rows {
                    let attribute_address =
                        0x23C0 | (table << 10) | ((coarse_y & 0x1C) << 1) | (column >> 2);
                    let attribute =
                        self.read_nametable_inner::<K>(attribute_address, cart.as_deref());
                    let shift = ((coarse_y & 0x02) << 1) | (column & 0x02);
                    #[allow(clippy::cast_possible_truncation)] // x is -519..768.
                    self.add_row_records(
                        &rows,
                        (attribute >> shift) & 0x03,
                        x as i16,
                        y,
                        (row_index * row_width) + k + extra,
                    );
                    continue;
                }
                if let Some(cartridge) = cart.as_deref_mut() {
                    cartridge.position_captured_background_tile(nametable_address, k, i32::from(y));
                }
            }

            let tile = self.read_nametable_inner::<K>(nametable_address, cart.as_deref());
            let attribute_address =
                0x23C0 | (table << 10) | ((coarse_y & 0x1C) << 1) | (column >> 2);
            let attribute = self.read_nametable_inner::<K>(attribute_address, cart.as_deref());
            let shift = ((coarse_y & 0x02) << 1) | (column & 0x02);
            let palette = (attribute >> shift) & 0x03;

            let (plane0, plane1) = self.pattern_planes_as::<K>(
                pattern_table + (u16::from(tile) * 16),
                ChrFetch::Background,
                cart.as_deref(),
            );
            if let Some(cartridge) = cart.as_deref_mut() {
                cartridge.advance_chr_latch_as::<K>(i32::from(pattern_table), i32::from(tile));
            }

            #[allow(clippy::cast_possible_truncation)] // x is -519..768.
            let record = TileRecord::new(
                plane0,
                plane1,
                x as i16,
                y,
                (row_index * row_width) + k + extra,
                false,
                false,
                false,
                palette,
                true,
            );
            self.tiles.add(record);
        }

        #[cfg(feature = "board-mmc5-exattr-split")]
        if SUBSTITUTED {
            if let Some(cartridge) = cart.as_deref_mut() {
                cartridge.set_background_capture_state_as::<K>(saved_capture);
            }
        }
    }

    /// The records of a background tile given row by row ([`Cartridge::captured_background_rows`],
    /// lot WAG-FORMERDAWN): one per palette its rows use (a row's `$FF` palette is the tile's
    /// attribute `attribute`), each holding only its own rows; a tile of one palette is one
    /// record, as any board's.
    #[cfg(feature = "board-mmc5-exattr-split")]
    #[inline(never)]
    fn add_row_records(&mut self, rows: &[[u8; 3]; 8], attribute: u8, x: i16, y: i16, index: i32) {
        let palette_of = |row: &[u8; 3]| if row[2] == 0xFF { attribute } else { row[2] & 0x03 };
        let mut done = 0u8;
        let mut parts = [TileRecord::default(); 8];
        let mut count = 0;
        for first in 0..8 {
            if done & (1 << first) != 0 {
                continue;
            }
            let palette = palette_of(&rows[first]);
            let (mut plane0, mut plane1) = (0u64, 0u64);
            for (r, row) in rows.iter().enumerate().skip(first) {
                if palette_of(row) == palette {
                    done |= 1 << r;
                    plane0 |= u64::from(row[0]) << (8 * r);
                    plane1 |= u64::from(row[1]) << (8 * r);
                }
            }
            // A part with no pixel adds nothing to the picture (its tile keeps its first).
            if count > 0 && plane0 | plane1 == 0 {
                continue;
            }
            parts[count] =
                TileRecord::new(plane0, plane1, x, y, index, false, false, false, palette, true);
            count += 1;
        }
        self.tiles.add_tile_parts(&parts[..count]);
    }

    /// Replaces the margins of the frame just captured with the tiles `decoder` reads from the
    /// game's memory, row by row; a row the decoder does not handle keeps its nametable
    /// columns. The centre 256 pixels are left as captured.
    #[allow(clippy::too_many_lines)] // One pass over the rows, its parts sharing their locals.
    #[inline(never)]
    pub(crate) fn decode_margins(
        &mut self,
        decoder: &dyn MarginDecoder,
        memory: &DecoderMemory<'_>,
        cart: Option<&Cartridge>,
    ) {
        self.set_row_breaks(decoder);
        let extra = self.frame_margin / 8;
        if extra == 0 {
            self.find_playfield_end(decoder, memory, cart);
            return;
        }
        let row_width = 33 + (2 * extra);
        // Column 0 too, for a decoder that draws it while the game hides it.
        let masked_column = decoder.decodes_masked_column() && (self.mask & 0x02) == 0;
        // And the centre's first columns, for a decoder that redraws them.
        let left_columns = decoder.redrawn_left_columns().clamp(0, 31);
        let first_centre = i32::from(masked_column).max(left_columns);
        // And the centre's last columns, for a decoder that redraws them, from the column of
        // sprites that only mask the background, if any, which go.
        let masking = decoder.masking_sprites(memory);
        let first_right = masking.map_or(32, |sprites| i32::from(sprites.x.clamp(8, 248)) / 8);
        let first_right = first_right.min(32 - decoder.redrawn_right_columns().clamp(0, 31));
        let mut decoded_rows = [false; 31];
        // The decoded rows with empty margins whose edge columns are cut at the screen's edges.
        let clips = decoder.clips_empty_rows();
        let mut clipped_rows = [false; 31];
        let mut redrawn_from = [256i16; 30];
        let mut redrawn_to = [0i16; 30];
        let mut tiles = Vec::new();
        let mut records = Vec::new();
        self.margin_palette = decoder.margin_palette(memory);
        // Sub-palettes 4-7 are the decoder's margin palette's, when it has one.
        let palette_mask = if self.margin_palette.is_some() { 7 } else { 3 };
        let mut decoded_above = None;
        let host_options = self.wide.host_options();
        let row_ends = self.row_ends();
        self.playfield_end = None;
        let strips = decoder.decodes_split_strips();
        let top_strip = strips && decoder.decodes_top_strip();
        for (row_index, ref captured, strip) in self.rows_to_decode(top_strip) {
            if strip && (!strips || decoded_above != Some(row_index)) {
                continue; // A strip goes with the row above it (its number), once decoded.
            }
            // The decoder may read the nametables, as the PPU saw them for this row: with the
            // mirroring the row was drawn with, not the one in place now that the frame is over.
            // Until 2026-11 the decoders read them with the frame's last mirroring. Ninja Gaiden
            // III switches it during the frame (vertical for the playfield, horizontal from its
            // status bar's split on): its desert's rows were checked against the wrong nametable
            // ($2400 read as $2000), fell now and then under the layout's matching threshold and
            // took the stale ring beside the screen, the rock platforms vanishing from the margins
            // and the sand going out of step. If a margin shows tiles of the other nametable, or
            // flickers between the layout and old columns, check the mirroring the game has at
            // that row first. Measured when the fix was made, playing each game a few minutes in
            // widescreen: only Ninja Gaiden III draws rows under another mirroring than the
            // frame's last (Mega Man 2 one row of a transition's frame; none in Super Mario Bros.
            // 3, Mega Man 6, Metal Force, Metroid; the NROM, UxROM and CNROM games cannot).
            let layout = captured.layout;
            let nametable =
                |address: u16| self.read_nametable_as::<AnyBoard>(address, cart, layout);
            let written =
                |address: u16| self.nametable_written_as::<AnyBoard>(address, cart, layout);
            let memory = &DecoderMemory {
                nametable: &nametable,
                nametable_written: &written,
                ..*memory
            };
            let fine_x = i32::from(captured.row.fine_x);
            // Screen columns 0 to 31 are the centre; the right margin starts at 32, whose pixels
            // begin at 256 - fine X, and goes on while it starts left of the edge.
            let last = 32 + extra - i32::from(fine_x == 0);
            let mut columns = (-extra..first_centre).chain(first_right..=last);
            tiles.clear();
            if !decoder.decode_row(memory, &captured.row, &mut columns, &mut tiles) {
                continue;
            }
            decoded_above = Some(row_index);
            decoded_rows[row_index] = true;
            if fine_x > 0 && clips && !tiles.iter().any(|tile| tile.kept(host_options)) {
                clipped_rows[row_index] = true;
            }
            let end = (captured.y + 8).min(row_ends[row_index]);
            self.playfield_end = Some(self.playfield_end.map_or(end, |last| last.max(end)));
            if let Some(to) = redrawn_to.get_mut(row_index).filter(|_| left_columns > 0) {
                *to = column_x(left_columns, fine_x);
            }
            if let Some(from) = redrawn_from.get_mut(row_index).filter(|_| first_right < 32) {
                *from = column_x(first_right, fine_x);
            }
            // With a fine X, the PPU shows the last `fine X` pixels of the line from the 33rd
            // column it fetches, the one at the seam a scrolling game is writing (hidden by a
            // TV's overscan on the console). In a wide picture it sits in the middle: a game
            // that writes that column late or blanks it first shows a thin black or stale band
            // there (Adventure Island II, 2026-12-29). When the decoder placed that column, those
            // pixels are composed from its record, as the margin right of them is.
            let seam_decoded = fine_x > 0
                && tiles
                    .iter()
                    .any(|tile| tile.column == 32 && tile.kept(host_options));
            if let Some(from) = redrawn_from.get_mut(row_index).filter(|_| seam_decoded) {
                *from = (*from).min(column_x(32, fine_x));
            }
            for &DecodedTile {
                column,
                tile,
                palette,
            } in tiles.iter().filter(|tile| tile.kept(host_options))
            {
                let (plane0, plane1) = self.read_row_planes(captured, tile, cart);
                #[allow(clippy::cast_possible_truncation)] // -519..768.
                let x = ((8 * column) - fine_x) as i16;
                records.push(TileRecord::new(
                    plane0,
                    plane1,
                    x,
                    captured.y,
                    (i32::try_from(row_index).unwrap_or(0) * row_width) + column + extra,
                    false,
                    false,
                    false,
                    palette & palette_mask,
                    true,
                ));
            }
        }

        // Too few rows placed: not the game's screen (the decoder's minimum), no margins at all.
        let placed = decoded_rows.iter().filter(|decoded| **decoded).count();
        let (edge_rows, centre_lines) = if placed < decoder.minimum_rows() {
            records.clear();
            decoded_rows = [false; 31];
            clipped_rows = [false; 31];
            redrawn_from = [256; 30];
            redrawn_to = [0; 30];
            self.playfield_end = None;
            (Vec::new(), (0, 240))
        } else {
            self.decode_extra_rows(decoder, memory, cart, &mut tiles, &mut records)
        };
        self.centre_lines = centre_lines;
        self.hides_overscan = decoder.hides_overscan();
        self.redrawn_from = redrawn_from;
        self.redrawn_to = redrawn_to;

        #[allow(clippy::cast_possible_truncation)] // At most 512.
        let margin = self.frame_margin as i16;
        for (range, _) in self
            .visible_rows
            .iter_mut()
            .zip(decoded_rows)
            .filter(|(_, decoded)| *decoded)
        {
            *range = (-margin, 256 + margin);
        }

        // The decoded rows lose their nametable margins, then get the decoded ones; a row across
        // the screen's top or bottom edge whose centre was decoded (`edge_rows`) loses its centre
        // too.
        self.tiles.retain_background(|record| {
            let row = usize::try_from(record.index / row_width).unwrap_or(usize::MAX);
            let column = (record.index % row_width) - extra;
            if edge_rows.contains(&row) {
                return false;
            }
            !decoded_rows.get(row).copied().unwrap_or(false)
                || (first_centre..first_right).contains(&column)
                || (column == 32 && clipped_rows.get(row).copied().unwrap_or(false))
        });
        // A row with empty margins the decoder wants cut at the edges: the pixels of its first
        // column left of the screen, and of its 33rd right of it, cleared (transparent).
        if clipped_rows.iter().any(|clipped| *clipped) {
            for record in self.tiles.records_mut().iter_mut().filter(|record| record.background) {
                let row = usize::try_from(record.index / row_width).unwrap_or(usize::MAX);
                if clipped_rows.get(row).copied().unwrap_or(false) {
                    clip_to_screen(record);
                }
            }
        }
        for record in records {
            self.tiles.add(record);
        }
        if let Some(sprites) = masking {
            self.drop_masking_sprites(sprites);
        }
    }

    /// The rows [`Ppu2C02::decode_margins`] decodes, by row number and with whether each is a
    /// strip: the captured rows, each followed, when the next captured row starts more than 8
    /// but less than 16 lines below it (a split: a status bar under the playfield), by the strip
    /// in between, read on with its scroll one tile row down under its number. The PPU keeps a
    /// row on the line its fine Y scroll is 1, so a strip of a few lines above a split has none,
    /// and those lines would have no margin.
    /// Without margins, the playfield's bottom only ([`Ppu2C02::playfield_end`]), for the smooth
    /// scrolling without the widescreen: the rows the decoder places, nothing painted. Only when
    /// asked ([`Ppu2C02::set_wants_playfield_end`]): nothing read otherwise.
    #[inline(never)]
    pub(crate) fn find_playfield_end(
        &mut self,
        decoder: &dyn MarginDecoder,
        memory: &DecoderMemory<'_>,
        cart: Option<&Cartridge>,
    ) {
        self.playfield_end = None;
        if !self.wants_playfield_end {
            return;
        }
        let row_ends = self.row_ends();
        let mut tiles = Vec::new();
        let mut placed = 0;
        for (row_index, ref captured, strip) in self.rows_to_decode(false) {
            if strip {
                continue;
            }
            let layout = captured.layout;
            let nametable =
                |address: u16| self.read_nametable_as::<AnyBoard>(address, cart, layout);
            let written =
                |address: u16| self.nametable_written_as::<AnyBoard>(address, cart, layout);
            let memory = &DecoderMemory {
                nametable: &nametable,
                nametable_written: &written,
                ..*memory
            };
            if decoder.decode_row(memory, &captured.row, &mut std::iter::empty(), &mut tiles) {
                placed += 1;
                let end = (captured.y + 8).min(row_ends[row_index]);
                self.playfield_end = Some(self.playfield_end.map_or(end, |last| last.max(end)));
            }
        }
        if placed < decoder.minimum_rows() {
            self.playfield_end = None;
        }
    }

    /// Keeps the scroll line `line` is drawn with (the left-edge shadow of the internal address
    /// at its end, as the rows: R2-005), or none for a line without background.
    ///
    /// **`#[inline(never)]`, and it has to stay** (lot KIRBY-MERGE step 4). Its caller
    /// `end_capture_line` is inlined into `Ppu2C02::run_dots`, the largest function of the crate
    /// and the one `docs/progress/MF-2.md` step 0 and MF-LEG-2 both warn about: letting this
    /// body in beside it, for a test that is false on every line of every game that asked for no
    /// smooth scrolling, cost `duelito` **+5.6 M instructions over 300 frames** in `run_dots`
    /// alone and every other ROM of the PR-1 set between +1.2 M and +2.4 M — the register
    /// pressure of code that never runs. Behind a call, only the test remains.
    #[inline(never)]
    fn keep_line_scroll(&mut self, line: i32) {
        let Ok(line) = usize::try_from(line) else {
            return;
        };
        if self.line_scroll.len() < 240 {
            self.line_scroll.resize(240, None);
        }
        let v = self.v_row_start;
        let scroll = self.background_enabled().then(|| {
            let x = ((v >> 10) & 1) << 8 | (v & 0x1F) << 3 | u16::from(self.fine_x);
            let y = ((v >> 11) & 1) * 240 + ((v >> 5) & 0x1F) * 8 + ((v >> 12) & 7);
            (x, y)
        });
        // A write the line's end takes (a split's, from an IRQ past its pixels) shows from the line
        // after: the scroll kept at the end of line L is the one line L + 1 is drawn with; line 0
        // is drawn with the one it starts with.
        if line == 0 {
            self.line_scroll[0] = scroll.map(|(x, y)| (x, (y + 479) % 480));
        }
        if let Some(slot) = self.line_scroll.get_mut(line + 1) {
            *slot = scroll;
        }
    }

    /// The band of the picture that scrolls, as the PPU drew it: the most lines in a row drawn
    /// with one scroll across and going on one line down each (a status bar, at the top, at the
    /// bottom or both, has a scroll of its own and breaks the run), at least 16. Its scroll across
    /// on the 512-pixel plane, its first line and the line after its last: what the smooth
    /// scrolling from the run-ahead knows of a game without reading its memory. `None` while the
    /// lines' scroll is not kept ([`Ppu2C02::set_tracks_line_scroll`]) or no band is long enough.
    #[must_use]
    pub fn playfield_scroll(&self) -> Option<(i32, i16, i16)> {
        let mut best: Option<(i32, usize, usize)> = None;
        let mut start = 0;
        let mut previous: Option<(u16, u16)> = None;
        let lines = self.line_scroll.len();
        for line in 0..=lines {
            let here = self.line_scroll.get(line).copied().flatten();
            let goes_on = matches!((previous, here), (Some((px, py)), Some((x, y)))
                if x == px && y == (py + 1) % 480);
            if !goes_on {
                if let Some((x, _)) = previous {
                    let length = line - start;
                    if length >= 16 && best.is_none_or(|(_, from, to)| length > to - from) {
                        best = Some((i32::from(x), start, line));
                    }
                }
                start = line;
            }
            previous = here;
        }
        let (x, from, to) = best?;
        Some((x, i16::try_from(from).ok()?, i16::try_from(to).ok()?))
    }

    /// Lot HD-PACK: where the playfield's picture starts on the 512 × 480 plane, the scroll an
    /// HD pack's background with a scroll ratio follows: the band of
    /// [`Ppu2C02::playfield_scroll`] across, and down the line its first line shows less that
    /// line's number. Without such a band, the first line with a background. `None` while the
    /// lines' scroll is not kept or no line has a background.
    #[must_use]
    pub fn playfield_origin(&self) -> Option<(i32, i32)> {
        let line = match self.playfield_scroll() {
            Some((_, from, _)) => usize::try_from(from).ok()?,
            None => self.line_scroll.iter().position(Option::is_some)?,
        };
        let (x, y) = self.line_scroll.get(line).copied().flatten()?;
        let line = i32::try_from(line).ok()?;
        // The lines' scroll down is kept one line short of the one each line shows (measured:
        // a scroll of 20 keeps 19 for line 0 and goes on from there), which the smooth
        // scrolling, reading only the scroll across and the band's lines, never saw.
        Some((i32::from(x), (i32::from(y) + 1 - line).rem_euclid(480)))
    }

    fn rows_to_decode(&self, top_strip: bool) -> Vec<(usize, CapturedRow, bool)> {
        let mut rows = Vec::with_capacity(32);
        let row_ends = self.row_ends();
        let mut first = true;
        for (index, captured) in self.captured_rows.iter().enumerate() {
            let Some(captured) = *captured else {
                continue;
            };
            rows.push((index, captured, false));
            // The screen's top row, shown from a fine Y past 1 (a few lines above the first row
            // kept), read on one tile row up with that row's scroll, for a decoder that asks
            // ([`MarginDecoder::decodes_top_strip`]): after its row, whose number it takes.
            if std::mem::take(&mut first) && top_strip && captured.y > 0 {
                let v = captured.row.v;
                let v = match (v >> 5) & 0x1F {
                    0 => (v | (29 << 5)) ^ 0x0800,
                    30 | 31 => (v & !0x03E0) | (29 << 5),
                    _ => v - 0x20,
                };
                let row = BackgroundRow {
                    line: captured.row.line - 8,
                    v,
                    ..captured.row
                };
                let y = captured.y - 8;
                rows.push((index, CapturedRow { row, y, ..captured }, true));
            }
            let Some(next_y) = self.captured_rows[index + 1..]
                .iter()
                .flatten()
                .map(|next| next.y)
                .next()
            else {
                continue;
            };
            let strip = captured.y + 8;
            // A whole row under it (the next row kept 16 lines down) is no strip, unless a split
            // ends the playfield within it ([`Ppu2C02::row_breaks`]): Gargoyle's Quest II's
            // status bar shows from line 192, its first row uncaptured, the next kept row on 198,
            // and a last row of the playfield on 182 left lines 190 and 191 without margins.
            if next_y <= strip || (next_y >= strip + 8 && row_ends[index] >= strip + 8) {
                continue;
            }
            if row_ends[index] <= strip {
                continue; // A split ends the playfield before it ([`Ppu2C02::row_breaks`]).
            }
            let v = captured.row.v;
            let v = match (v >> 5) & 0x1F {
                29 => (v & !0x03E0) ^ 0x0800,
                31 => v & !0x03E0,
                _ => v + 0x20,
            };
            let row = BackgroundRow {
                line: captured.row.line + 8,
                v,
                ..captured.row
            };
            rows.push((
                index,
                CapturedRow {
                    row,
                    y: strip,
                    ..captured
                },
                true,
            ));
        }
        rows
    }

    /// The picture line each background row's records stop at in the wide picture: the start
    /// of the next row the PPU kept, when it comes before the row's end (a split's row, the
    /// status bar, begins higher than the row above it ends), by row number.
    /// Or, for a decoder that asks ([`Ppu2C02::row_breaks`]), the first split under the row's
    /// line of fine Y 1 when it comes first.
    fn row_ends(&self) -> [i16; 31] {
        let mut ends = [i16::MAX; 31];
        let mut next = i16::MAX;
        for (end, row) in ends.iter_mut().zip(self.captured_rows.iter()).rev() {
            *end = next;
            if let Some(row) = row {
                next = row.y;
            }
        }
        if self.row_breaks != [0; 4] {
            for (end, row) in ends.iter_mut().zip(self.captured_rows.iter()) {
                let Some(row) = row else {
                    continue;
                };
                let first =
                    (i32::from(row.y) + 2..240).find(|&line| line_set(&self.row_breaks, line));
                if let Some(line) = first.and_then(|line| i16::try_from(line).ok()) {
                    *end = (*end).min(line);
                }
            }
        }
        ends
    }

    /// The splits the rows of the frame just run end at, and the lines from each to the next row
    /// the PPU kept, when `decoder` asks ([`MarginDecoder::ends_rows_at_splits`]); none
    /// otherwise. A captured row starts on the line before its fine Y 1 line, so one starting
    /// on the split's line or the line before (a split to fine Y 0 or 1) leaves nothing
    /// uncaptured. The screen's top counts as a split: the lines above the first row kept (a
    /// fine Y past 1 at the frame's start) had the redrawn columns of their band, with no record
    /// under them (the three top lines of the owner's movie of 2026-12-31, frame 304).
    fn set_row_breaks(&mut self, decoder: &dyn MarginDecoder) {
        self.row_breaks = [0; 4];
        self.uncaptured_lines = [0; 4];
        if !decoder.ends_rows_at_splits() {
            return;
        }
        self.row_breaks = self.split_lines;
        // The frame's top too: a first row whose fine Y starts past 1 is not kept either.
        let top = std::iter::once(0);
        for split in top.chain((1..240).filter(|&line| line_set(&self.split_lines, line))) {
            let next = self
                .captured_rows
                .iter()
                .flatten()
                .map(|row| i32::from(row.y))
                .find(|&y| y >= split - 1)
                .unwrap_or(240);
            for line in split..next {
                if let Ok(line) = usize::try_from(line) {
                    if let Some(word) = self.uncaptured_lines.get_mut(line / 64) {
                        *word |= 1 << (line % 64);
                    }
                }
            }
        }
    }

    /// The picture line `record` stops at in the wide picture: a background row stops where the
    /// next row the PPU kept begins (a split higher than its end: the status bar's top a few
    /// lines under the playfield's last row); `ends` is [`Ppu2C02::row_ends`].
    fn record_end(&self, record: &TileRecord, ends: &[i16; 31]) -> i32 {
        if !record.background {
            return i32::MAX;
        }
        let row_width = 33 + (2 * (self.frame_margin / 8));
        usize::try_from(record.index / row_width)
            .ok()
            .and_then(|row| ends.get(row))
            .map_or(i32::MAX, |&end| i32::from(end))
    }

    /// Moves the sprites `steady` (record indices) of the wide picture `picture` (made by
    /// [`Ppu2C02::wide_picture_into`]) to `overlay`, a picture of the same size, transparent
    /// (`0xFF`) but for them; where they showed, `picture` gets what is under them. For the
    /// experimental smooth scrolling: the playfield is shifted by the camera's fraction of a
    /// pixel, but a sprite that moves with the camera (Kirby, the camera on him) must not be.
    pub fn split_steady_sprites(&self, picture: &mut [u8], overlay: &mut Vec<u8>, steady: &[i32]) {
        overlay.clear();
        overlay.resize(picture.len(), 0xFF);
        let margin = self.frame_margin;
        let margin_y = self.frame_vertical_margin;
        let width = SCREEN_WIDTH_I32 + (2 * margin);
        let height = i32::try_from(picture.len()).unwrap_or(0) / width.max(1);
        let is_steady = |record: &TileRecord| !record.background && steady.contains(&record.index);
        for record in self
            .tiles
            .records()
            .iter()
            .filter(|record| is_steady(record))
        {
            for py in 0..8 {
                for px in 0..8 {
                    let (x, y) = (i32::from(record.x) + px, i32::from(record.y) + py);
                    let (column, row) = (x + margin, y + margin_y);
                    if !(0..width).contains(&column) || !(0..height).contains(&row) {
                        continue;
                    }
                    let Ok(at) = usize::try_from((row * width) + column) else {
                        continue;
                    };
                    let (entry, steady_chosen) = self.composed_entry(x, y, &is_steady, false);
                    if !steady_chosen || overlay[at] != 0xFF {
                        continue;
                    }
                    overlay[at] = self.entry_colour(entry);
                    let (under, _) = self.composed_entry(x, y, &is_steady, true);
                    picture[at] = self.entry_colour(under);
                }
            }
        }
    }

    /// The palette entry shown at (`x`, `y`) composed from the records in the NES order, the
    /// records `skip` says left out when `skipping`, and whether a record `skip` names won.
    fn composed_entry(
        &self,
        x: i32,
        y: i32,
        skip: &dyn Fn(&TileRecord) -> bool,
        skipping: bool,
    ) -> (u8, bool) {
        let mut front: Option<(i32, u8, bool)> = None;
        let mut behind: Option<(i32, u8, bool)> = None;
        let mut background: Option<u8> = None;
        for record in self.tiles.records() {
            let named = skip(record);
            if skipping && named {
                continue;
            }
            let (Ok(column), Ok(row)) = (
                usize::try_from(x - i32::from(record.x)),
                usize::try_from(y - i32::from(record.y)),
            ) else {
                continue;
            };
            let Some(pixel) = record
                .displayed_pixel(column, row)
                .filter(|&pixel| pixel != 0)
            else {
                continue;
            };
            if record.background {
                background = Some(if record.palette >= 4 {
                    MARGIN_ENTRIES + ((record.palette - 4) * 4) + pixel
                } else {
                    (record.palette * 4) + pixel
                });
                continue;
            }
            let entry = self.sprite_entry(record, pixel);
            let slot = if record.hidden {
                &mut behind
            } else {
                &mut front
            };
            if slot.is_none_or(|(index, _, _)| record.index < index) {
                *slot = Some((record.index, entry, named));
            }
        }
        match (front, background, behind) {
            (Some((_, entry, named)), _, _) | (None, None, Some((_, entry, named))) => {
                (entry, named)
            }
            (None, Some(entry), _) => (entry, false),
            (None, None, None) => (0, false),
        }
    }

    /// Whether sprite record `record` is one of the frame's sprites in the "asleep" tint.
    fn tinted(&self, record: &TileRecord) -> bool {
        let mask = if record.index >= 128 {
            self.tinted_extra
        } else {
            self.tinted_sprites
        };
        u32::try_from(record.index % 64).is_ok_and(|n| mask & (1 << n) != 0)
            && record.index < 192
    }

    /// The wide picture's palette entry of pixel `pixel` of sprite record `record`: its own, or
    /// the "asleep" tint's.
    fn sprite_entry(&self, record: &TileRecord, pixel: u8) -> u8 {
        if self.tinted(record) {
            TINT_ENTRIES + (record.palette * 4) + pixel
        } else {
            0x10 + (record.palette * 4) + pixel
        }
    }

    /// The colour of palette entry `entry` of the wide picture (the margin palette's from
    /// `MARGIN_ENTRIES` up), as the frame ended.
    /// AMD-050 REQ-CORE-049 in the widescreen margins: a composed pixel's palette entry is 0
    /// exactly where nothing was painted there — the universal backdrop for want of an opaque
    /// pixel — which is the same rule as `render::span_pixel`'s, so the opacity bit of
    /// [`super::OPAQUE_PIXEL`] comes from the entry.
    ///
    /// Lot KIRBY-MERGE: this is the **one** place the wide picture's entries become colours.
    /// `dev` had the mapping as a closure of [`Ppu2C02::wide_picture_into`] and the branch added
    /// this function for [`Ppu2C02::split_steady_sprites`], which writes into the very picture
    /// that closure produced; two copies would have differed by exactly the opacity bit, and the
    /// overlay's pixels — bit 6 clear — read as transparent in `gl/picture.rs`.
    fn entry_colour(&self, entry: u8) -> u8 {
        let colour = if let Some(sprite) = entry.checked_sub(TINT_ENTRIES) {
            asleep_tint(self.frame_palette[palette_index(0x3F10 | u16::from(sprite))])
        } else {
            match (self.margin_palette, entry.checked_sub(MARGIN_ENTRIES)) {
                (Some(margin_palette), Some(entry)) => margin_palette[usize::from(entry & 15)],
                _ => self.frame_palette[palette_index(0x3F00 | u16::from(entry))],
            }
        };
        if entry == 0 {
            colour
        } else {
            colour | super::OPAQUE_PIXEL
        }
    }

    /// Drops the sprite records of `sprites` ([`MarginDecoder::masking_sprites`]): both halves
    /// of an 8 x 16 sprite (its number, and 64 more for the lower half); the second page (128 up)
    /// is not the game's OAM.
    fn drop_masking_sprites(&mut self, sprites: MaskingSprites) {
        self.tiles.retain_sprites(|record| {
            record.x != sprites.x
                || record.index >= 128
                || !(sprites.first..=sprites.last).contains(&(record.index % 64))
        });
    }

    /// The rows of the vertical margin, for a decoder that can read rows the PPU did not draw
    /// ([`MarginDecoder::decode_extra_row`]): as many rows above the first background row of the
    /// frame and below the last as cover `frame_vertical_margin` lines past the screen, whole
    /// width. A first or last row reaching past the screen (fine Y scrolling) is decoded too,
    /// whole width: past the screen its centre is a row the game does not show (the overscan),
    /// often another one of its nametables'. Returns the frame rows whose centre was decoded so,
    /// and the lines of the screen whose centre stays the PPU's: those of a decoded row (an edge
    /// row, or the first row past the captured ones) are left out.
    fn decode_extra_rows(
        &self,
        decoder: &dyn MarginDecoder,
        memory: &DecoderMemory<'_>,
        cart: Option<&Cartridge>,
        tiles: &mut Vec<DecodedTile>,
        records: &mut Vec<TileRecord>,
    ) -> (Vec<usize>, (i32, i32)) {
        let mut edge_rows = Vec::new();
        let mut lines = (0, 240);
        let margin_y = i32::from(u16::try_from(self.frame_vertical_margin).unwrap_or(0));
        let first = self
            .captured_rows
            .iter()
            .enumerate()
            .find_map(|(index, row)| Some((index, row.as_ref()?)));
        let last = self
            .captured_rows
            .iter()
            .enumerate()
            .rev()
            .find_map(|(index, row)| Some((index, row.as_ref()?)));
        let (Some(first), Some(last)) = (first, last) else {
            return (edge_rows, lines);
        };
        let extra = self.frame_margin / 8;
        let row_width = 33 + (2 * extra);
        if margin_y == 0 {
            self.decode_first_row_margins(decoder, memory, cart, tiles, records, first.1, extra);
            return (edge_rows, lines);
        }
        // Lines from the screen's edge to the margin's: down to -margin_y above, up to
        // 240 + margin_y below.
        // A decoder that covers the overscan (`MarginDecoder::covers_overscan`) gets the rows
        // that fill the margin whole and the rows across the screen's edges; any other gets
        // margin_y / 8 rows on each side, and the screen stays the PPU's.
        let overscan = decoder.covers_overscan();
        let (above, below) = if overscan {
            (
                (i32::from(first.1.y) + margin_y + 7).max(0) / 8,
                (240 + margin_y - (i32::from(last.1.y) + 8) + 7).max(0) / 8,
            )
        } else {
            (margin_y / 8, margin_y / 8)
        };
        // The rows at the screen's edges (across them, or ending on them).
        let crosses = [
            overscan && first.1.y <= 0,
            overscan && i32::from(last.1.y) + 8 >= 240,
        ];
        for ((index, from), step, rows, crosses) in
            [(first, -1, above, crosses[0]), (last, 1, below, crosses[1])]
        {
            for distance in i32::from(!crosses)..=rows {
                let offset = step * distance;
                // The row `offset` rows away on the plane of two stacked nametables of 30 rows.
                let stacked = (i32::from(from.row.nametable_y()) * 30)
                    + i32::from(from.row.coarse_y())
                    + offset;
                let stacked = stacked.rem_euclid(60);
                #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // 0..60.
                let (table, coarse_y) = ((stacked / 30) as u16, (stacked % 30) as u16);
                let row = BackgroundRow {
                    line: from.row.line + (8 * offset),
                    v: (from.row.v & !0x0BE0) | (table << 11) | (coarse_y << 5),
                    fine_x: from.row.fine_x,
                };
                let fine_x = i32::from(row.fine_x);
                let last_column = 32 + extra - i32::from(fine_x == 0);
                tiles.clear();
                if distance == 0 {
                    // The edge row itself: its centre (the margins are decode_row's).
                    if !decoder.decode_extra_row(memory, &row, &mut (0..32), tiles) {
                        continue;
                    }
                    edge_rows.push(index);
                } else if !decoder.decode_extra_row(
                    memory,
                    &row,
                    &mut (-extra..=last_column),
                    tiles,
                ) {
                    break;
                }
                // The screen's lines this decoded row covers are composed from its records.
                let top = i32::from(from.y) + (8 * offset);
                if overscan && step < 0 {
                    lines.0 = lines.0.max(top + 8);
                } else if overscan {
                    lines.1 = lines.1.min(top);
                }
                #[allow(clippy::cast_possible_truncation)] // Within 240 pixels of the screen.
                let y = from.y + (8 * offset) as i16;
                // Rows past the frame: the record index is not a row of the frame; the edge
                // row's centre keeps its own.
                #[allow(clippy::cast_possible_wrap, clippy::cast_possible_truncation)] // 0..31.
                let first_index = (distance == 0).then_some((index as i32 * row_width) + extra);
                self.push_decoded(tiles, from, y, first_index, cart, records);
            }
        }
        let mut found = (edge_rows, lines);
        if overscan {
            self.decode_overscan_band(
                decoder,
                memory,
                cart,
                tiles,
                records,
                &mut found,
                (row_width, extra),
            );
        }
        found
    }

    /// Without a vertical margin, a decoder may still fill the side margins of the screen's first
    /// row when the PPU kept none of it (a fine Y scroll past 1: the row's line with fine Y 1 is
    /// above the screen), its centre staying the PPU's but for the masked and the redrawn columns
    /// (`MarginDecoder::fills_first_row_margins`: Felix the Cat, which scrolls vertically without a
    /// status bar on top). `first` is the frame's first captured row, `extra` the margin's columns.
    #[allow(clippy::too_many_arguments)]
    fn decode_first_row_margins(
        &self,
        decoder: &dyn MarginDecoder,
        memory: &DecoderMemory<'_>,
        cart: Option<&Cartridge>,
        tiles: &mut Vec<DecodedTile>,
        records: &mut Vec<TileRecord>,
        first: &CapturedRow,
        extra: i32,
    ) {
        if !decoder.fills_first_row_margins() || first.y <= 0 {
            return;
        }
        let stacked =
            (i32::from(first.row.nametable_y()) * 30 + i32::from(first.row.coarse_y()) - 1)
                .rem_euclid(60);
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // 0..60.
        let (table, coarse_y) = ((stacked / 30) as u16, (stacked % 30) as u16);
        let row = BackgroundRow {
            line: first.row.line - 8,
            v: (first.row.v & !0x0BE0) | (table << 11) | (coarse_y << 5),
            fine_x: first.row.fine_x,
        };
        let last_column = 32 + extra - i32::from(row.fine_x == 0);
        tiles.clear();
        if decoder.decode_extra_row(memory, &row, &mut (-extra..=0).chain(31..=last_column), tiles)
        {
            self.push_decoded(tiles, first, first.y - 8, None, cart, records);
        }
    }

    /// The captured rows next to the edge rows, starting or ending within `overscan_lines` of
    /// the screen's edge (`MarginDecoder::overscan_lines`): their centre too, added to `found`
    /// (the edge rows, the lines of the screen that stay the PPU's). `layout` is the record
    /// row's width and its first centre column.
    #[allow(clippy::too_many_arguments)]
    fn decode_overscan_band(
        &self,
        decoder: &dyn MarginDecoder,
        memory: &DecoderMemory<'_>,
        cart: Option<&Cartridge>,
        tiles: &mut Vec<DecodedTile>,
        records: &mut Vec<TileRecord>,
        found: &mut (Vec<usize>, (i32, i32)),
        (row_width, extra): (i32, i32),
    ) {
        let (edge_rows, lines) = found;
        let band = decoder.overscan_lines();
        if band <= 0 {
            return;
        }
        for (index, captured) in self
            .captured_rows
            .iter()
            .enumerate()
            .filter_map(|(index, row)| Some((index, row.as_ref()?)))
        {
            let top = i32::from(captured.y);
            let (at_top, at_bottom) = (top <= band, top + 8 >= 240 - band);
            if edge_rows.contains(&index) || !(at_top || at_bottom) {
                continue;
            }
            tiles.clear();
            if !decoder.decode_extra_row(memory, &captured.row, &mut (0..32), tiles) {
                continue;
            }
            edge_rows.push(index);
            if at_top {
                lines.0 = lines.0.max(top + 8);
            } else {
                lines.1 = lines.1.min(top);
            }
            #[allow(clippy::cast_possible_wrap, clippy::cast_possible_truncation)] // 0..31.
            let first_index = (index as i32 * row_width) + extra;
            self.push_decoded(
                tiles,
                captured,
                captured.y,
                Some(first_index),
                cart,
                records,
            );
        }
    }

    /// The records of the decoded `tiles` of a row at `y`, read as `from`'s background (its
    /// pattern table, fine X); their index `first_index` + column, or -1 (a row past the frame).
    fn push_decoded(
        &self,
        tiles: &[DecodedTile],
        from: &CapturedRow,
        y: i16,
        first_index: Option<i32>,
        cart: Option<&Cartridge>,
        records: &mut Vec<TileRecord>,
    ) {
        let fine_x = i32::from(from.row.fine_x);
        let host_options = self.wide.host_options();
        for &DecodedTile {
            column,
            tile,
            palette,
        } in tiles.iter().filter(|tile| tile.kept(host_options))
        {
            let (plane0, plane1) = self.read_row_planes(from, tile, cart);
            #[allow(clippy::cast_possible_truncation)] // -519..768.
            let x = ((8 * column) - fine_x) as i16;
            records.push(TileRecord::new(
                plane0,
                plane1,
                x,
                y,
                first_index.map_or(-1, |first| first + column),
                false,
                false,
                false,
                palette & if self.margin_palette.is_some() { 7 } else { 3 },
                true,
            ));
        }
    }

    // ---------------------------------------------------------------- sprites

    /// Emits one record per OAM sprite whose 8-pixel band starts in the band of line `line`
    /// (REQ-CORE-041, REQ-CORE-042).
    ///
    /// The hardware limit of eight sprites per line does *not* apply: all 64 sprites are
    /// emitted, which is what keeps 3D sprites from flickering (REQ-CORE-041, notes).
    /// Left-column masking removes no record either; it is only reported through maskX.
    fn capture_sprites<K: BoardKind>(&mut self, line: i32, cart: Cart<'_, '_, K>) {
        let band = line / 8;
        let mut count = 0;
        for n in 0..64 {
            let top = i32::from(self.oam[n * 4]) + 1;
            if top >= VISIBLE_SCANLINES || top / 8 != band {
                continue;
            }

            self.sprite_order[count] = n;
            count += 1;
        }

        let sprite_table: u16 = if (self.control & 0x08) != 0 {
            0x1000
        } else {
            0x0000
        };
        if count == 0 {
            // The extension's second page may have sprites in a band the console's have none in.
            self.capture_extra_sprites(band, sprite_table, cart);
            return;
        }

        // Mappers 9 and 10 emit the sprites of one capture by increasing x, OAM number
        // breaking ties (REQ-CORE-044). The reference uses an unstable sort there; the
        // deterministic tie-break is required by REQ-ARCH-012.
        if matches!(cart.as_deref().map(Cartridge::mapper_number), Some(9 | 10)) {
            self.sort_sprites_by_x(count);
        }

        let tall = (self.control & 0x20) != 0;
        for i in 0..count {
            let n = self.sprite_order[i];
            let oam_y = self.oam[n * 4];
            let tile = u16::from(self.oam[(n * 4) + 1]);
            let attribute = self.oam[(n * 4) + 2];
            let oam_x = self.oam[(n * 4) + 3];
            if self.frame_margin > 0 && self.wide.sprite_tinted(n) {
                self.tinted_sprites |= 1 << n;
            }
            let x = if self.frame_margin > 0 {
                let x = self.wide.sprite_x(n, oam_x);
                let (visible_low, visible_high) = self.wide.sprite_range();
                if x + 8 <= visible_low || x >= visible_high {
                    continue;
                }
                x
            } else {
                i32::from(oam_x)
            };
            let sprite = SpriteAttributes {
                #[allow(clippy::cast_possible_truncation)] // -32768..32767 by construction.
                x: x as i16,
                mirror_h: (attribute & 0x40) != 0,
                mirror_v: (attribute & 0x80) != 0,
                hidden: (attribute & 0x20) != 0,
                palette: attribute & 0x03,
            };
            let top = i16::from(oam_y) + 1;
            #[allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap)] // n < 64.
            let index = n as i32;

            if !tall {
                self.emit_sprite(index, top, sprite_table + (tile * 16), &sprite, cart);
                continue;
            }

            // 8x16: the table comes from bit 0 of the tile number and the pair is
            // (T & $FE, T | 1); vertical flip swaps the halves as well as flipping each.
            let tall_table: u16 = if (tile & 1) != 0 { 0x1000 } else { 0x0000 };
            let upper = if sprite.mirror_v {
                tile | 1
            } else {
                tile & 0xFE
            };
            let lower = if sprite.mirror_v {
                tile & 0xFE
            } else {
                tile | 1
            };
            self.emit_sprite(index, top, tall_table + (upper * 16), &sprite, cart);

            if i32::from(top) + 8 < VISIBLE_SCANLINES {
                self.emit_sprite(
                    64 + index,
                    top + 8,
                    tall_table + (lower * 16),
                    &sprite,
                    cart,
                );
            }
        }
        self.capture_extra_sprites(band, sprite_table, cart);
    }

    /// The sprites of the extension's second page whose band starts in `band`, after the
    /// console's 64: indices 128 and up, so below them all. They take the console's sprite size:
    /// 8 x 16 (PPUCTRL bit 5) draws each as the console does, both halves under the same index.
    fn capture_extra_sprites<K: BoardKind>(
        &mut self,
        band: i32,
        sprite_table: u16,
        cart: Cart<'_, '_, K>,
    ) {
        let (visible_low, visible_high) = self.wide.sprite_range();
        let oam = *self.wide.extra_oam();
        for n in 0..64 {
            let top = i32::from(oam[n * 4]) + 1;
            if top >= VISIBLE_SCANLINES || top / 8 != band {
                continue;
            }
            let attribute = oam[(n * 4) + 2];
            let x = self.wide.extra_sprite_x(n, oam[(n * 4) + 3]);
            if x + 8 <= visible_low || x >= visible_high {
                continue;
            }
            if self.wide.extra_sprite_tinted(n) {
                self.tinted_extra |= 1 << n;
            }
            let sprite = SpriteAttributes {
                #[allow(clippy::cast_possible_truncation)] // -32768..32767 by construction.
                x: x as i16,
                mirror_h: (attribute & 0x40) != 0,
                mirror_v: (attribute & 0x80) != 0,
                hidden: (attribute & 0x20) != 0,
                palette: attribute & 0x03,
            };
            #[allow(clippy::cast_possible_truncation)] // 0..256.
            let top = top as i16;
            #[allow(clippy::cast_possible_wrap, clippy::cast_possible_truncation)] // n < 64.
            let index = 128 + n as i32;
            let tile = u16::from(oam[(n * 4) + 1]);
            if (self.control & 0x20) == 0 {
                self.emit_sprite(index, top, sprite_table + (tile * 16), &sprite, cart);
                continue;
            }
            let tall_table: u16 = if (tile & 1) != 0 { 0x1000 } else { 0x0000 };
            let (upper, lower) = if sprite.mirror_v {
                (tile | 1, tile & 0xFE)
            } else {
                (tile & 0xFE, tile | 1)
            };
            self.emit_sprite(index, top, tall_table + (upper * 16), &sprite, cart);
            if i32::from(top) + 8 < VISIBLE_SCANLINES {
                self.emit_sprite(index, top + 8, tall_table + (lower * 16), &sprite, cart);
            }
        }
    }

    /// Lot WAG-CORECHR: gives the second page's sprites with their own CHR bank the patterns of
    /// that bank, in the records captured since the last call of this frame. Called at the
    /// frame's end, and at an OAM DMA before the extension latches the next page (a DMA during
    /// the picture: the records before it are those of the page it replaces).
    ///
    /// **A pass over the records, and not a test in the capture.** The capture is inlined into
    /// the PPU's dot loop (`run_dots`), whose register allocation any change of it moves: an
    /// own-bank test in [`Self::capture_extra_sprites`], even with its path out of line, cost
    /// every game a spilled PPU pointer at each dot (callgrind +1.5 to +2.7 % on SMB1, Mega Man 2
    /// and Duelito, a game without the extension). The capture is the one before the lot; this
    /// pass, out of line, runs only once a pack latched an own bank.
    ///
    /// Each record of sprite n (index `128 + n`) is rewritten from the page latched now (the one
    /// it was captured from): the pattern of its tile in the bank
    /// ([`Cartridge::chr_bank_tile_planes`], never through the board), its tile number's low six
    /// bits picking it (the pattern-table bits do not apply). In 8 x 16 both halves come from the
    /// bank: `T & $3E` above and `T | 1` below, swapped by a vertical flip as the console does;
    /// the record at the sprite's top + 8 is its lower half, and a sprite is 8 x 16 when that
    /// half was captured, or (its lower half past the picture) when PPUCTRL bit 5 says so now.
    /// The capture's CHR latch walk (MMC2, MMC4) saw these sprites as the game's tiles, as it
    /// always did. Nothing reaches the board: no bank, no latch, no PPU bus watch.
    #[cold]
    #[inline(never)]
    pub(crate) fn apply_own_banks(&mut self, cartridge: Option<&Cartridge>) {
        let frame = self.vram_clock;
        let records = self.tiles.records().len();
        let from = self.wide.take_own_bank_cursor(frame, records);
        if !self.wide.has_own_banks() || from >= records {
            return;
        }
        let oam = *self.wide.extra_oam();
        let tall_now = (self.control & 0x20) != 0;
        let mut tall = 0u64;
        for record in &self.tiles.records()[from..] {
            if let Some(n) = Self::extra_sprite_number(record) {
                let top = i32::from(oam[n * 4]) + 1;
                if i32::from(record.y) == top + 8 || (top + 8 >= VISIBLE_SCANLINES && tall_now) {
                    tall |= 1 << n;
                }
            }
        }
        let wide = &self.wide;
        for record in &mut self.tiles.records_mut()[from..] {
            let Some(n) = Self::extra_sprite_number(record) else {
                continue;
            };
            let Some(bank) = wide.extra_sprite_bank(n) else {
                continue;
            };
            let tile = oam[(n * 4) + 1];
            let top = i32::from(oam[n * 4]) + 1;
            let pattern = if tall & (1 << n) == 0 {
                tile
            } else {
                // The pattern below the pair's top: the lower half, or the upper one flipped.
                let second = (i32::from(record.y) == top + 8) ^ record.mirror_v;
                if second {
                    tile | 1
                } else {
                    tile & 0x3E
                }
            };
            (record.plane0, record.plane1) = cartridge.map_or((0, 0), |cartridge| {
                cartridge.chr_bank_tile_planes(bank, pattern)
            });
        }
    }

    /// An OAM DMA just copied a new sprite page from CPU page `page` (the bus, once its last byte
    /// is written): the own-bank pass first does the records of the page it replaces, then the
    /// extension latches the new one ([`WideExtension::latch_sprites`]).
    #[inline(never)]
    pub(crate) fn latch_wide_sprites(&mut self, page: u8, cartridge: Option<&Cartridge>) {
        if self.wide.has_own_banks() {
            self.apply_own_banks(cartridge);
        }
        self.wide.latch_sprites(page);
        // The records captured so far came from the page just replaced: when it had no own bank
        // the pass above did not run, so the cursor moves past them here, or the frame-end pass
        // would give them the new page's banks.
        if self.wide.has_own_banks() {
            let records = self.tiles.records().len();
            let _ = self.wide.take_own_bank_cursor(self.vram_clock, records);
        }
    }

    /// The second page's sprite number of a sprite record (index 128 and up), `None` for any
    /// other record.
    fn extra_sprite_number(record: &TileRecord) -> Option<usize> {
        if record.background {
            return None;
        }
        usize::try_from(record.index - 128).ok().filter(|&n| n < 64)
    }

    fn sort_sprites_by_x(&mut self, count: usize) {
        // Insertion sort: the lists are at most 64 long and the order must be stable so
        // that equal x values stay in OAM order (REQ-CORE-044, REQ-ARCH-012).
        for i in 1..count {
            let current = self.sprite_order[i];
            let current_x = self.oam[(current * 4) + 3];
            let mut j = i;
            while j > 0 && self.oam[(self.sprite_order[j - 1] * 4) + 3] > current_x {
                self.sprite_order[j] = self.sprite_order[j - 1];
                j -= 1;
            }

            self.sprite_order[j] = current;
        }
    }

    fn emit_sprite<K: BoardKind>(
        &mut self,
        index: i32,
        y: i16,
        pattern_address: u16,
        sprite: &SpriteAttributes,
        cart: Cart<'_, '_, K>,
    ) {
        let (plane0, plane1) =
            self.pattern_planes_as::<K>(pattern_address, ChrFetch::Sprite, cart.as_deref());
        if let Some(cartridge) = cart.as_deref_mut() {
            cartridge.advance_chr_latch_as::<K>(
                i32::from(pattern_address & 0x1000),
                i32::from((pattern_address >> 4) & 0xFF),
            );
        }

        self.tiles.add(TileRecord::new(
            plane0,
            plane1,
            sprite.x,
            y,
            index,
            sprite.mirror_h,
            sprite.mirror_v,
            sprite.hidden,
            sprite.palette,
            false,
        ));
    }

    /// Reads the 16 CHR bytes of the pattern at `address` through the side-effect-free path
    /// and packs them as REQ-CORE-034 requires.
    /// The planes of background tile `tile` as row `captured` showed it: through the CHR
    /// banks in place when it was drawn, when the board has a side-effect-free view.
    fn read_row_planes(
        &self,
        captured: &CapturedRow,
        tile: u8,
        cartridge: Option<&Cartridge>,
    ) -> (u64, u64) {
        let address = captured.pattern_table + (u16::from(tile) * 16);
        let view = cartridge.and_then(Cartridge::chr_peek_view);
        let (Some(view), Some(offsets)) = (view, captured.chr) else {
            return self.read_pattern_planes(address, ChrFetch::Background, cartridge);
        };
        let view = view.with_offsets(offsets);
        let mut plane0 = 0u64;
        let mut plane1 = 0u64;
        for row in 0..8u16 {
            plane0 |= u64::from(view.read(address + row)) << (8 * row);
            plane1 |= u64::from(view.read(address + 8 + row)) << (8 * row);
        }
        (plane0, plane1)
    }

    /// [`Self::read_pattern_planes`], read through the CHR peek view in one go on the fast
    /// core's paths (lot FAST-1): the view is what the peek of these boards reads.
    #[allow(clippy::inline_always)] // Once per captured tile.
    #[inline(always)]
    fn pattern_planes_as<K: BoardKind>(
        &self,
        address: u16,
        fetch: ChrFetch,
        cartridge: Option<&Cartridge>,
    ) -> (u64, u64) {
        if K::FAST {
            if let Some(view) = cartridge.and_then(Cartridge::chr_peek_view_as::<K>) {
                return view.tile_planes(address);
            }
        }
        self.read_pattern_planes(address, fetch, cartridge)
    }

    fn read_pattern_planes(
        &self,
        address: u16,
        fetch: ChrFetch,
        cartridge: Option<&Cartridge>,
    ) -> (u64, u64) {
        let mut plane0 = 0u64;
        let mut plane1 = 0u64;
        for row in 0..8u16 {
            plane0 |=
                u64::from(self.peek_vram::<AnyBoard>(address.wrapping_add(row), fetch, cartridge))
                    << (8 * row);
            plane1 |= u64::from(self.peek_vram::<AnyBoard>(
                address.wrapping_add(8 + row),
                fetch,
                cartridge,
            )) << (8 * row);
        }

        (plane0, plane1)
    }

    // ---------------------------------------------------------------- Zapper

    /// Universal backdrop colour, entry 0 of the palette ($3F00), as the Zapper sees it
    /// (REQ-CORE-062, AMD-021 R2-006).
    #[must_use]
    pub const fn universal_backdrop_color(&self) -> u8 {
        self.palette[palette_index(0x3F00)]
    }

    /// Whether the Zapper sees light at (`x`, `y`) (REQ-CORE-062, AMD-021 R2-006).
    ///
    /// The three conditions of REQ-CORE-062: the aim is inside the image, the scan has
    /// already passed that pixel in the frame being drawn, and the colour displayed there is
    /// light.
    ///
    /// R2-006 replaces what "the colour displayed there" means in two cases, and in doing so
    /// supersedes points 1 and 3 of the answer to Q-005 and the notes of REQ-CORE-062.
    /// Outside the visible scan — the vblank and the pre-render line — the records of the
    /// frame just drawn are no longer consulted at all: the colour considered is the
    /// universal backdrop, so a game that polls during the vblank sees light exactly when
    /// entry 0 of the palette is light. And from column 239 on, the colour considered is the
    /// universal backdrop as well, whatever the records say.
    #[must_use]
    pub fn sees_light_at(&self, x: i32, y: i32) -> bool {
        if !(0..SCREEN_WIDTH_I32).contains(&x) || !(0..VISIBLE_SCANLINES).contains(&y) {
            return false;
        }

        // R2-006: every line past the last visible one — the post-render line, the vblank
        // and the pre-render line — reads the backdrop and nothing else. Q-059: the
        // post-render line is neither of the two R2-006 names, and is read with them.
        if self.scanline >= VISIBLE_SCANLINES {
            return nes_colors::is_light(self.universal_backdrop_color());
        }

        if self.scanline <= y {
            return false;
        }

        // Fidelite+: the photodiode only sees a pixel for a while after the beam lit it: up to
        // 20 lines below it (MesenCE, `Zapper.h`; nesdev, "Zapper": light for about 19 to 26
        // lines). Outside Fidelite+ the frame's whole scan keeps it lit (REQ-CORE-062).
        if self.fid.fidelity_plus && self.scanline - y > ZAPPER_LIGHT_LINES {
            return false;
        }

        // R2-006: the right-hand band is always seen with the universal backdrop colour —
        // light when that colour is light, which the previous reading of Q-005 point 3 never
        // allowed.
        nes_colors::is_light(if x >= Self::ZAPPER_BACKDROP_COLUMN {
            self.universal_backdrop_color()
        } else {
            self.compose_recorded_color(x, y)
        })
    }

    /// [`Self::sees_light_at`] for a gun that sees more than one pixel: light at the aim or
    /// within `reach` pixels of it, across or down. A real Zapper's lens takes in a patch of the
    /// screen, not a point (FCEUX looks 4 pixels around the aim, NesHawk about 10); a reach of 0
    /// is the single pixel of REQ-CORE-062. An aim outside the image sees nothing.
    #[must_use]
    pub fn sees_light_near(&self, x: i32, y: i32, reach: i32) -> bool {
        if reach <= 0 {
            return self.sees_light_at(x, y);
        }
        if !(0..SCREEN_WIDTH_I32).contains(&x) || !(0..VISIBLE_SCANLINES).contains(&y) {
            return false;
        }
        (y - reach..=y + reach)
            .any(|near_y| (x - reach..=x + reach).any(|near_x| self.sees_light_at(near_x, near_y)))
    }

    /// Colour displayed at (`x`, `y`), composed from the records already emitted in the
    /// current frame (REQ-CORE-062).
    ///
    /// NES composition order: a non-transparent pixel of the first sprite (lowest index)
    /// that is not "hidden"; otherwise a non-transparent background pixel; otherwise a
    /// non-transparent pixel of a hidden sprite; otherwise the universal backdrop.
    #[must_use]
    pub fn compose_recorded_color(&self, x: i32, y: i32) -> u8 {
        let mut front_index = i32::MAX;
        let mut front_entry: Option<u16> = None;
        let mut behind_index = i32::MAX;
        let mut behind_entry: Option<u16> = None;
        let mut background_entry: Option<u16> = None;

        for record in self.tiles.records() {
            let (Ok(column), Ok(row)) = (
                usize::try_from(x - i32::from(record.x)),
                usize::try_from(y - i32::from(record.y)),
            ) else {
                continue;
            };

            let Some(pixel) = record.displayed_pixel(column, row) else {
                continue;
            };

            if pixel == 0 {
                continue;
            }

            if record.background {
                // Q-005: two background rows can cover the same pixel after a mid-frame
                // scroll change; the one captured later wins, which is the order the scan
                // drew them in.
                background_entry = Some(u16::from(record.palette * 4 + pixel));
                continue;
            }

            let entry = 0x10 + u16::from(record.palette * 4 + pixel);
            if record.hidden {
                if record.index < behind_index {
                    behind_index = record.index;
                    behind_entry = Some(entry);
                }
            } else if record.index < front_index {
                front_index = record.index;
                front_entry = Some(entry);
            }
        }

        let chosen = front_entry
            .or(background_entry)
            .or(behind_entry)
            .unwrap_or(0);
        self.palette[palette_index(0x3F00 | chosen)]
    }
}

impl Ppu2C02 {
    /// The picture of the frame just drawn, as wide as its widescreen margin: one NES colour
    /// index per pixel, row 0 first, `256 + 2 * margin` pixels a row (the 2D mode). The 256
    /// middle columns are the PPU's own picture; the sides are composed from the tile records
    /// in the NES order (a sprite in front, then the background, then a sprite behind, a lower
    /// sprite number winning) over the universal backdrop.
    /// The picture line the rows the margin decoder decoded this frame end at (the playfield's
    /// bottom, a status bar under it), `None` when it decoded none.
    #[must_use]
    pub const fn playfield_end(&self) -> Option<i16> {
        self.playfield_end
    }

    /// Whether the frames to come find their playfield's bottom without margins too (the smooth
    /// scrolling without the widescreen).
    pub fn set_wants_playfield_end(&mut self, wanted: bool) {
        self.wants_playfield_end = wanted;
    }

    /// The scroll each line was drawn with ([`Self::set_tracks_line_scroll`]).
    #[must_use]
    pub fn line_scrolls(&self) -> &[Option<(u16, u16)>] {
        &self.line_scroll
    }

    /// Whether the frames to come keep the scroll of each line ([`Ppu2C02::playfield_scroll`]):
    /// nothing kept otherwise.
    pub fn set_tracks_line_scroll(&mut self, tracked: bool) {
        self.tracks_line_scroll = tracked;
        if !tracked {
            self.line_scroll.clear();
        }
    }

    /// Whether the decoder of the frame just run asks the screen's top and bottom lines hidden
    /// with a vertical margin too ([`crate::wide_decode::MarginDecoder::hides_overscan`]).
    #[must_use]
    pub const fn hides_overscan(&self) -> bool {
        self.hides_overscan
    }

    pub fn wide_picture_into(&self, out: &mut Vec<u8>) -> usize {
        let margin = usize::try_from(self.frame_margin.max(0)).unwrap_or(0);
        let margin_y = usize::try_from(self.frame_vertical_margin.max(0)).unwrap_or(0);
        let width = SCREEN_WIDTH + (2 * margin);
        let height = super::SCREEN_HEIGHT + (2 * margin_y);
        out.clear();
        let extra_sprites = self
            .tiles
            .records()
            .iter()
            .any(|record| !record.background && record.index >= 128);
        if margin == 0 && margin_y == 0 && !extra_sprites {
            out.extend_from_slice(&self.pixels);
            return height;
        }

        // The PPU blanks its first 8 columns when the game asks for it, which in a wide picture
        // would be a black band in the middle: they are composed too.
        //
        // PPUMASK **as the frame ended** (`frame_mask`), not as it stands now, for the reason
        // `Ppu2C02::frame_palette` gives: with run-ahead the host composes this picture once the
        // real frame's state is back, a frame older than the pixels and records it holds. The
        // test is `left_column_masked`'s, on that snapshot.
        let composed_from = if (self.frame_mask & 0x06) == 0x06 {
            0
        } else {
            8
        };
        // The PPU's own lines; a row across the top or bottom edge whose centre was decoded is
        // composed from its records, on the screen too.
        let (top, bottom) = self.centre_lines;
        let top = usize::try_from(top.clamp(0, 240)).unwrap_or(0);
        let bottom = usize::try_from(bottom.clamp(0, 240)).unwrap_or(240);
        let screen_rows = margin_y + top..margin_y + bottom;
        // And from the right columns a decoder redraws, band by band.
        // And up to the left columns a decoder redraws: the centre's x range, by picture row.
        let centre = |row: usize| -> (i32, i32) {
            // The uncaptured lines of a split keep the PPU's centre whole: no record shows them.
            let line = row
                .checked_sub(margin_y)
                .and_then(|line| i32::try_from(line).ok());
            if line.is_some_and(|line| line_set(&self.uncaptured_lines, line)) {
                return (composed_from, SCREEN_WIDTH_I32);
            }
            let band = row.checked_sub(margin_y).map(|line| line / 8);
            let to = band.and_then(|band| self.redrawn_to.get(band));
            let from = band.and_then(|band| self.redrawn_from.get(band));
            (
                to.map_or(composed_from, |&to| i32::from(to).max(composed_from)),
                from.map_or(SCREEN_WIDTH_I32, |&from| i32::from(from)),
            )
        };
        // The centre's x range of every picture row, worked out once (empty off the screen's
        // rows): a pixel in it is the PPU's own, every other one is composed from the records.
        let centres: Vec<(i32, i32)> = (0..height)
            .map(|row| {
                if screen_rows.contains(&row) {
                    centre(row)
                } else {
                    (0, 0)
                }
            })
            .collect();
        // Palette entries of the sides (0 = nothing), composed first, then turned into colours. A
        // sprite behind is painted first so that an opaque background pixel covers it.
        out.resize(width * height, 0);
        // The best priority of the sprites behind the background at each pixel: a sprite in front
        // of a lower priority does not show there (the NES picks the sprite first, then puts it
        // behind the background; Super Mario Bros. 3 hides its piranha plants in their pipes so).
        let mut behind = vec![i32::MAX; width * height];
        let row_ends = self.row_ends();
        let mut paint = |record: &TileRecord, base: u8, out: &mut Vec<u8>| {
            let end = self.record_end(record, &row_ends);
            self.paint_side_tile(record, base, out, width, &centres, &mut behind, end);
        };
        let records = self.tiles.records();
        for record in records.iter().filter(|r| !r.background && r.hidden).rev() {
            paint(record, 0x10, out);
        }
        for record in records.iter().filter(|r| r.background) {
            paint(record, 0x00, out);
        }
        let mut front: Vec<&TileRecord> = records
            .iter()
            .filter(|r| !r.background && !r.hidden)
            .collect();
        // OAM order: the lower the number, the higher the priority; the second page is below.
        front.sort_by_key(|record| std::cmp::Reverse(sprite_priority(record.index)));
        for record in front {
            paint(record, 0x10, out);
        }

        // The entries of the margins and of the composed centre become colours through the one
        // mapping [`Ppu2C02::entry_colour`] holds: the margin palette, the "asleep" tint, the
        // frame's last palette and the opacity bit of AMD-050 REQ-CORE-049, in a loop that only
        // runs for a frame with a widescreen margin.
        let colour = |entry: u8| -> u8 { self.entry_colour(entry) };
        for row in 0..height {
            let line = &mut out[row * width..(row + 1) * width];
            // The centre of a screen row is the PPU's picture, copied whole; the rest is turned
            // from palette entries into colours.
            let (first, end) = if screen_rows.contains(&row) {
                let (start, stop) = centres[row];
                let first = margin + usize::try_from(start).unwrap_or(0);
                let end = margin + usize::try_from(stop).unwrap_or(SCREEN_WIDTH);
                if first < end {
                    (first, end.min(width))
                } else {
                    (0, 0)
                }
            } else {
                (0, 0)
            };
            if first < end {
                let source = ((row - margin_y) * SCREEN_WIDTH) + first - margin;
                line[first..end].copy_from_slice(&self.pixels[source..source + (end - first)]);
            }
            let (before, after) = line.split_at_mut(end);
            for slot in before[..first].iter_mut().chain(after.iter_mut()) {
                *slot = colour(*slot);
            }
        }

        self.paint_extra_sprites(out, width, &screen_rows);
        height
    }

    /// Paints the pixels of `record` that fall outside the centre (`centres`: the centre's x range
    /// of each picture row) into the palette entries `out` of a picture `width` wide; `base` is
    /// the first entry of its kind of palette (0x00 for the background, 0x10 for the sprites).
    /// `behind` keeps, per pixel, the best priority of the sprites behind the background painted
    /// there: a sprite in front of a lower priority is left out where one is.
    #[allow(clippy::too_many_arguments)] // The picture and the state of its composition.
    fn paint_side_tile(
        &self,
        record: &TileRecord,
        base: u8,
        out: &mut [u8],
        width: usize,
        centres: &[(i32, i32)],
        behind: &mut [i32],
        end: i32,
    ) {
        let priority = sprite_priority(record.index);
        let top = i32::from(record.y) + self.frame_vertical_margin;
        let left = i32::from(record.x);
        // A tile wholly in the centre (most of them) paints nothing: skipped at once.
        let hidden = (0..8i32).all(|py| {
            usize::try_from(top + py)
                .ok()
                .and_then(|row| centres.get(row))
                .is_none_or(|&(from, to)| from <= left && left + 8 <= to)
        });
        if hidden {
            return;
        }
        // In the margins, its lines from `end` on are another row's (picture lines, the record's
        // own coordinates); in the centre, the columns a decoder redraws keep them whole.
        let lines = (end - i32::from(record.y)).clamp(0, 8);
        for py in 0..8i32 {
            let Ok(row) = usize::try_from(top + py) else {
                continue;
            };
            let Some(&(from, to)) = centres.get(row) else {
                continue;
            };
            // Past a split ([`Ppu2C02::row_breaks`]) a background row ends on the screen too: a
            // redrawn column left of a centre from 8 (a game hiding its first column) would show
            // the row above's tile under the split, which the PPU hides (Gargoyle's Quest II's
            // column 0 beside its status bar's top, lines 192 to 198).
            let cut = py >= lines && (record.background && self.row_breaks != [0; 4]);
            for px in 0..8i32 {
                let x = left + px;
                if (from..to).contains(&x)
                    || (cut && (0..SCREEN_WIDTH_I32).contains(&x))
                    || (py >= lines && !(0..SCREEN_WIDTH_I32).contains(&x))
                {
                    continue;
                }
                let Ok(column) = usize::try_from(x + self.frame_margin) else {
                    continue;
                };
                if column >= width {
                    continue;
                }
                #[allow(clippy::cast_sign_loss)] // 0..8.
                let Some(pixel) = record.displayed_pixel(px as usize, py as usize) else {
                    continue;
                };
                let at = (row * width) + column;
                if pixel != 0 && !record.background {
                    if record.hidden {
                        behind[at] = behind[at].min(priority);
                    } else if behind[at] < priority {
                        continue;
                    }
                }
                let slot = &mut out[at];
                if pixel != 0 {
                    // A background tile in sub-palette 4-7 is the margin palette's: entries
                    // MARGIN_ENTRIES up.
                    *slot = if record.background && record.palette >= 4 {
                        MARGIN_ENTRIES + ((record.palette - 4) * 4) + pixel
                    } else if !record.background && self.tinted(record) {
                        TINT_ENTRIES + (record.palette * 4) + pixel
                    } else {
                        base + (record.palette * 4) + pixel
                    };
                }
            }
        }
    }

    /// Draws over the centre of a wide picture the sprites the PPU did not draw there: those of
    /// the extension's second page (records 128 and up), and those across the left edge of the
    /// screen, whose high byte keeps them out of the PPU's picture (their x is negative). A
    /// sprite behind the background shows only where the centre has the backdrop colour.
    fn paint_extra_sprites(
        &self,
        out: &mut [u8],
        width: usize,
        screen_rows: &std::ops::Range<usize>,
    ) {
        let records = self.tiles.records();
        // The frame's last palette, as everywhere in this picture (`Ppu2C02::frame_palette`).
        // `backdrop` is the transparent pixel's byte (no opacity bit), which a sprite behind the
        // background may replace.
        //
        // The colour written below carries the opacity bit of AMD-050 REQ-CORE-049, as every
        // other painted pixel does (`entry_colour`). KIRBY-MERGE had kept `dev`'s bytes here,
        // without the bit (`docs/progress/KIRBY-MERGE.md` §2.4); the OpenGL 2D picture then drew
        // these sprites transparent, which is the sky-coloured band FlappyZaxNes showed over its
        // clouds at the left 4:3 edge (owner report, 2026-11-12; Vulkan ignored the bit).
        let backdrop = self.frame_palette[palette_index(0x3F00)];
        for record in records
            .iter()
            .filter(|r| !r.background && (r.index >= 128 || r.x < 0))
            .rev()
        {
            for py in 0..8i32 {
                let Ok(row) =
                    usize::try_from(i32::from(record.y) + py + self.frame_vertical_margin)
                else {
                    continue;
                };
                if !screen_rows.contains(&row) {
                    continue;
                }
                for px in 0..8i32 {
                    let x = i32::from(record.x) + px;
                    if !(0..SCREEN_WIDTH_I32).contains(&x) {
                        continue;
                    }
                    #[allow(clippy::cast_sign_loss)] // 0..8.
                    let Some(pixel) = record
                        .displayed_pixel(px as usize, py as usize)
                        .filter(|&pixel| pixel != 0)
                    else {
                        continue;
                    };
                    let Ok(column) = usize::try_from(x + self.frame_margin) else {
                        continue;
                    };
                    let entry = 0x3F10 | u16::from(record.palette * 4) | u16::from(pixel);
                    let slot = &mut out[(row * width) + column];
                    if !record.hidden || *slot == backdrop {
                        *slot = self.frame_palette[palette_index(entry)] | super::OPAQUE_PIXEL;
                    }
                }
            }
        }
    }
}

/// The OAM fields one sprite capture copies into its records.
#[allow(clippy::struct_excessive_bools)] // The three attribute flags of the OAM byte.
struct SpriteAttributes {
    x: i16,
    mirror_h: bool,
    mirror_v: bool,
    hidden: bool,
    palette: u8,
}

fn restore_chr_latch<K: BoardKind>(cart: Cart<'_, '_, K>, saved_latch: i32) {
    if let Some(cartridge) = cart.as_deref_mut() {
        cartridge.set_chr_latch_state_as::<K>(saved_latch);
    }
}

/// Drawing priority of a sprite record of index `index` (lower first): its OAM number, the two
/// halves of an 8 x 16 sprite sharing it, the second page's after all of them.
const fn sprite_priority(index: i32) -> i32 {
    if index >= 128 {
        index
    } else {
        index % 64
    }
}

/// Whether picture line `line` (0..240) is set in the line bits `lines`.
fn line_set(lines: &[u64; 4], line: i32) -> bool {
    usize::try_from(line)
        .ok()
        .and_then(|line| {
            lines
                .get(line / 64)
                .map(|word| word & (1 << (line % 64)) != 0)
        })
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::{clip_to_screen, TileRecord};

    #[test]
    fn a_clipped_record_keeps_its_pixels_on_the_screen_only() {
        let full = TileRecord::new(u64::MAX, u64::MAX, -3, 8, 0, false, false, false, 0, true);
        let mut left = full;
        clip_to_screen(&mut left);
        // x -3: its pixel columns 0-2 are left of the screen, 3-7 (bits 4-0) kept.
        assert_eq!(left.plane0, 0x1F1F_1F1F_1F1F_1F1F);
        assert_eq!(left.plane1, left.plane0);
        let mut right = TileRecord { x: 253, ..full };
        clip_to_screen(&mut right);
        // x 253: columns 0-2 (bits 7-5) on the screen.
        assert_eq!(right.plane0, 0xE0E0_E0E0_E0E0_E0E0);
        let mut inside = TileRecord { x: 100, ..full };
        clip_to_screen(&mut inside);
        assert_eq!(inside, TileRecord { x: 100, ..full });
    }
}
