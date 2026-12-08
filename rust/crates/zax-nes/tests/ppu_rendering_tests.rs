//! PPU rendering seen from the outside: the optional 256 x 240 indexed image
//! (REQ-CORE-048), nametable mirroring, the scroll registers, $2007 and the PPUSTATUS flags
//! (REQ-CORE-112, REQ-CORE-116).

mod common;

use common::{loaded_core, TileFixture};
use zax_nes::cpu::CpuBus;
use zax_nes::ppu::{SpriteLimit, PIXEL_COLOR, SCREEN_WIDTH};
use zax_nes::NesCore;

/// Pattern $FF: plane 0 all ones, plane 1 all zeros, so every pixel is colour 1.
const SOLID_TILE: u8 = 0xFF;

/// The NES colour index of REQ-CORE-048 at `(x, y)`: the stored byte with the opacity bit of
/// AMD-050 REQ-CORE-049 masked off (`PIXEL_COLOR`).
fn pixel_at(core: &NesCore, x: usize, y: usize) -> u8 {
    core.pixel_frame_with_mask()[(y * SCREEN_WIDTH) + x] & PIXEL_COLOR
}

#[test]
fn req_core_048_a_disabled_screen_is_filled_with_the_universal_backdrop() {
    let mut fixture = TileFixture::new();
    fixture.write_vram(0x3F00, &[0x21]);
    // `v` out of palette RAM, or the screen shows the entry it points to (next test).
    fixture.write_vram(0x2000, &[]);
    fixture.set_mask(0x00);
    fixture.next_batch();

    assert_eq!(256 * 240, fixture.core.pixel_frame_with_mask().len());
    assert!(
        fixture
            .core
            .pixel_frame_with_mask()
            .iter()
            .all(|&byte| byte == 0x21),
        "rendering off: the backdrop, and the opacity bit clear"
    );
}

/// Lot FIDELITY step 32 (nesdev, "PPU palettes", the background palette hack; Mesen 2 and
/// `TriCNES` do the same): with rendering off and `v` in palette RAM, the screen shows the entry
/// `v` points to, $3F04/$3F08/$3F0C and the $3F1x mirrors of entry 0 folding as palette reads
/// do, the opacity bit still clear (AMD-050).
#[test]
fn fidelity_palette_background_shows_the_entry_v_points_to() {
    fn shown(address: u16) -> u8 {
        let mut fixture = TileFixture::new();
        fixture.write_vram(0x3F00, &[0x21, 0x16, 0x2A, 0x12, 0x05, 0x38]);
        fixture.write_vram(address, &[]);
        fixture.set_mask(0x00);
        fixture.next_batch();
        let frame = fixture.core.pixel_frame_with_mask();
        assert!(frame.iter().all(|&byte| byte == frame[0]), "one colour");
        frame[0]
    }
    assert_eq!(0x2A, shown(0x3F02));
    assert_eq!(0x38, shown(0x3F05));
    assert_eq!(0x05, shown(0x3F04), "$3F04 is shown as written");
    assert_eq!(0x21, shown(0x3F10), "$3F10 mirrors $3F00");
    assert_eq!(0x21, shown(0x2000), "out of palette RAM: entry 0");
}

#[test]
fn req_core_048_a_solid_background_fills_the_image_with_its_palette_colour() {
    let mut fixture = TileFixture::new();
    fixture.write_vram(0x3F00, &[0x0F]);
    fixture.write_vram(0x3F01, &[0x30]);
    fixture.fill_vram(0x2000, 960, SOLID_TILE);
    fixture.set_scroll(0, 0);
    fixture.set_control(0x00);
    fixture.set_mask(0x0A);
    fixture.next_batch();

    assert_eq!(0x30, pixel_at(&fixture.core, 0, 0));
    assert_eq!(0x30, pixel_at(&fixture.core, 128, 120));
    assert_eq!(0x30, pixel_at(&fixture.core, 255, 239));
}

#[test]
fn req_core_048_the_left_column_mask_blanks_the_first_eight_background_pixels() {
    let mut fixture = TileFixture::new();
    fixture.write_vram(0x3F00, &[0x0F]);
    fixture.write_vram(0x3F01, &[0x30]);
    fixture.fill_vram(0x2000, 960, SOLID_TILE);
    fixture.set_scroll(0, 0);
    fixture.set_control(0x00);
    fixture.set_mask(0x08); // background on, leftmost column hidden.
    fixture.next_batch();

    for x in 0..8 {
        assert_eq!(0x0F, pixel_at(&fixture.core, x, 100));
    }
    assert_eq!(0x30, pixel_at(&fixture.core, 8, 100));

    // The records themselves are untouched by the mask: it only shows up in maskX
    // (REQ-CORE-041, notes; REQ-CORE-046).
    assert_eq!(8, fixture.core.ppu().mask_x());
    assert_eq!(32, fixture.core.tile_records().len() / 30);
}

#[test]
fn req_core_047_the_greyscale_bit_only_changes_the_image() {
    let mut fixture = TileFixture::new();
    fixture.write_vram(0x3F00, &[0x0F]);
    fixture.write_vram(0x3F01, &[0x16]);
    fixture.fill_vram(0x2000, 960, SOLID_TILE);
    fixture.set_scroll(0, 0);
    fixture.set_control(0x00);
    fixture.set_mask(0x0B); // background on, greyscale on.
    let batch = fixture.next_batch();

    assert_eq!(0x10, pixel_at(&fixture.core, 100, 100)); // $16 & $30
    assert_eq!(0x16, batch.palette[1]); // the batch palette is untouched
}

#[test]
fn req_core_048_a_sprite_is_drawn_over_the_background_and_behind_it_when_hidden() {
    let mut fixture = TileFixture::new();
    fixture.write_vram(0x3F00, &[0x0F]);
    fixture.write_vram(0x3F01, &[0x01]); // background colour 1
    fixture.write_vram(0x3F11, &[0x02]); // sprite sub-palette 0, colour 1
    fixture.fill_vram(0x2000, 960, SOLID_TILE);
    fixture.set_sprite(0, 99, SOLID_TILE, 0x00, 100); // in front
    fixture.set_sprite(1, 99, SOLID_TILE, 0x20, 120); // behind the background
    fixture.set_scroll(0, 0);
    fixture.set_control(0x00);
    fixture.set_mask(0x1E);
    fixture.next_batch();

    assert_eq!(0x02, pixel_at(&fixture.core, 103, 103));
    assert_eq!(0x01, pixel_at(&fixture.core, 123, 103));
}

#[test]
fn req_core_112_sprite_zero_hit_needs_a_solid_pixel_in_both_layers() {
    fn hit(mask: u8, background_tile: u8) -> bool {
        let mut fixture = TileFixture::new();
        fixture.fill_vram(0x2000, 960, background_tile);
        fixture.set_sprite(0, 99, SOLID_TILE, 0x00, 100);
        fixture.set_scroll(0, 0);
        fixture.set_control(0x00);
        fixture.set_mask(mask);
        fixture.core.run_frame(0);
        fixture.core.run_frame(0);
        fixture.core.ppu().sprite_zero_hit()
    }

    assert!(hit(0x1E, SOLID_TILE));
    assert!(!hit(0x16, SOLID_TILE)); // sprites off
    assert!(!hit(0x0E, SOLID_TILE)); // background off
    assert!(!hit(0x1E, 0x00)); // transparent background
}

/// `AccuracyCoin`'s `$2002 flag timing` (REQ-CORE-112, REQ-CORE-116): the sprite flags and the
/// vblank flag are all cleared on dot 1 of the pre-render line, but a `$2002` read latches the
/// vblank flag at its **start** and samples the sprite flags at its **end**, about 1.9 dots
/// later. So a read landing on dot 0 of that line comes back with bit 7 still set and bits 5 and
/// 6 already gone, and a read one dot earlier still has all three.
#[test]
fn req_core_112_a_2002_read_on_the_pre_render_dot_0_already_sees_the_sprite_flags_cleared() {
    /// Sets both sprite flags, then reads `$2002` on the cycle whose PPU position is
    /// `(line, dot)`. The read's own cycle advances the PPU three dots, so the alignment is
    /// found three dots ahead of the target; the achieved position is asserted, so a phase that
    /// cannot land on it fails loudly rather than measuring the wrong dot.
    fn status_read_at(line: i32, dot: i32) -> u8 {
        let mut fixture = TileFixture::new();
        // Sprite 0 over a solid background sets the hit; nine sprites on the line set overflow.
        fixture.fill_vram(0x2000, 960, SOLID_TILE);
        for n in 0..9u8 {
            fixture.set_sprite(n, 99, SOLID_TILE, 0x00, 8 * n);
        }
        fixture.set_sprite(0, 99, SOLID_TILE, 0x00, 100);
        fixture.set_scroll(0, 0);
        fixture.set_control(0x00);
        fixture.set_mask(0x1E);
        fixture.core.run_frame(0);

        // Three dots before the target, which one read cycle then covers.
        let (want_line, want_dot) = if dot >= 3 {
            (line, dot - 3)
        } else {
            (line - 1, dot + 341 - 3)
        };

        let bus = fixture.core.bus_mut();
        let mut guard = 0;
        loop {
            bus.sync_ppu();
            if bus.ppu().scanline() == want_line && bus.ppu().dot() == want_dot {
                break;
            }
            bus.tick();
            guard += 1;
            assert!(guard < 2_000_000, "never aligned on {want_line}/{want_dot}");
        }

        let status = bus.read(0x2002);
        assert_eq!(
            (line, dot),
            (bus.ppu().scanline(), bus.ppu().dot()),
            "the read did not land where the test meant it to"
        );
        status & 0xE0
    }

    let pre_render = TileFixture::new().core.ppu().pre_render_scanline();

    // Dot 0: the vblank bit is the one this dot still had, the sprite flags are sampled past the
    // dot-1 clear. The ROM's third reading, `$80`.
    assert_eq!(0x80, status_read_at(pre_render, 0));

    // The last dot of the line before: 1.9 dots short of the clear, so all three stand. The
    // ROM's second reading, `$E0`.
    assert_eq!(0xE0, status_read_at(pre_render - 1, 340));
}

/// Runs the machine until the PPU stands on `scanline`, so that a register access made straight
/// on the PPU afterwards happens at that position with no dot in between.
fn park_on_scanline(fixture: &mut TileFixture, scanline: i32) {
    let bus = fixture.core.bus_mut();
    let mut guard = 0;
    loop {
        bus.sync_ppu();
        if bus.ppu().scanline() == scanline {
            return;
        }
        bus.tick();
        guard += 1;
        assert!(guard < 2_000_000, "never reached scanline {scanline}");
    }
}

/// A `$2007` access made while the PPU is fetching does not add the 1 or 32 of PPUCTRL: it
/// triggers a coarse X increment and a Y increment **at once** (nesdev, "PPU scrolling", "$2007
/// (PPUDATA) reads and writes"; `AccuracyCoin`'s `$2007 read w/ rendering` 2, REQ-CORE-112).
///
/// **This test was inverted by lot MF-4d-fix and lot MF-4e flipped it back**, which is the
/// deferral Q-125 asked for closing where the rule returns. It asserts `(6, 8, 3)` on the visible
/// line again. What makes the rule compatible with AMD-021 R2-005 is not the dot the access lands
/// on — the page's condition has no dot in it — but that the borrowed increment no longer reaches
/// `v_row_start`: see [`zax_nes::ppu::Ppu2C02::increment_vram_address`] and Q-137, and
/// `amd_021_r2_005_smb3_emits_no_background_row_at_the_split_line` for the other half of the pair.
///
/// **Behind `ppu-2007-render-read` since lot MF-4e-gate** (Q-139), with the rule it pins. The
/// default build runs
/// `req_core_112_a_2007_read_while_fetching_still_steps_by_the_ppuctrl_amount_q_125` below in its
/// place, so one of the two states the shipped behaviour in every configuration and neither build
/// can change this path silently.
///
/// The access is made on the PPU directly so that no dot passes between the two readings of `v`
/// and the difference is the increment itself and nothing else.
#[cfg(feature = "ppu-2007-render-read")]
#[test]
fn req_core_112_a_2007_read_while_fetching_increments_coarse_x_and_y_at_once() {
    // v = $2105: coarse X 5, coarse Y 8, fine Y 2.
    fn v_after_a_2007_read(scanline: i32) -> (i32, i32, i32) {
        let mut fixture = TileFixture::new();
        fixture.set_control(0x00); // Step of 1.
        fixture.set_mask(0x1E); // Rendering enabled.
        park_on_scanline(&mut fixture, scanline);

        let ppu = fixture.core.bus_mut().ppu_mut();
        ppu.write(6, 0x21, None);
        ppu.write(6, 0x05, None);
        assert_eq!((5, 8, 2), (ppu.coarse_x(), ppu.coarse_y(), ppu.fine_y()));

        ppu.read(7, None);
        (ppu.coarse_x(), ppu.coarse_y(), ppu.fine_y())
    }

    // On a visible line, with rendering on: both increments, so coarse X moves **and** fine Y
    // does. Coarse Y stays at 8 because fine Y was 2 and only carries out of 7.
    assert_eq!((6, 8, 3), v_after_a_2007_read(100));

    // In vblank nothing is fetched, so the PPUCTRL step of 1 applies and fine Y stands.
    assert_eq!((6, 8, 2), v_after_a_2007_read(250));
}

/// **The default build's half of the pair: the rule is off, so a `$2007` access steps by PPUCTRL's
/// amount on every line** — `11407930`'s behaviour, and v0.4.2's (Q-139).
///
/// This is the test lot MF-4d-fix inverted and lot MF-4e flipped back, restored here for the
/// configuration that does not ship the rule. It is `#[cfg]`'d rather than `#[ignore]`d for
/// MF-4d-fix's own reason: an ignored test pins nothing and would let the rule come back by
/// accident, whereas exactly one of this test and
/// `req_core_112_a_2007_read_while_fetching_increments_coarse_x_and_y_at_once` runs in every
/// configuration, each stating the behaviour its build actually ships.
///
/// Why the rule is behind a feature at all is not that it is wrong — nesdev's "PPU scrolling" page
/// and `AccuracyCoin`'s `$2007 read w/ rendering` 2 both have it, and
/// [`zax_nes::ppu::Ppu2C02::increment_vram_address`] carries the whole derivation. It is that R0's
/// A/B of the 3D packs found it moving the picture of Super Mario Bros. 3 and Zelda II, which the
/// owner validates by eye before it is the default.
///
/// **Both row fields are asserted beside the increment**, which the inverted test of MF-4d-fix
/// could not do because the accessors did not exist yet: with the rule off, a `$2007` access is an
/// ordinary CPU address change on every line and so reaches `v_row_start` as well as `v_row_next`.
/// That is what puts Super Mario Bros. 3's banner row back on line 195 and lets
/// `amd_021_r2_005_smb3_emits_no_background_row_at_the_split_line` keep its `smallest_gap >= 3`.
#[cfg(not(feature = "ppu-2007-render-read"))]
#[test]
fn req_core_112_a_2007_read_while_fetching_still_steps_by_the_ppuctrl_amount_q_125() {
    // v = $2105: coarse X 5, coarse Y 8, fine Y 2.
    fn v_after_a_2007_read(scanline: i32) -> (i32, i32, i32) {
        let mut fixture = TileFixture::new();
        fixture.set_control(0x00); // Step of 1.
        fixture.set_mask(0x1E); // Rendering enabled.
        park_on_scanline(&mut fixture, scanline);

        let ppu = fixture.core.bus_mut().ppu_mut();
        ppu.write(6, 0x21, None);
        ppu.write(6, 0x05, None);
        assert_eq!((5, 8, 2), (ppu.coarse_x(), ppu.coarse_y(), ppu.fine_y()));

        ppu.read(7, None);
        (ppu.coarse_x(), ppu.coarse_y(), ppu.fine_y())
    }

    // The three fine Ys the captured rows are decided on, from a `v` whose fine Y is 0.
    fn fine_ys(scanline: i32) -> (i32, i32, i32) {
        let mut fixture = TileFixture::new();
        fixture.set_control(0x00);
        fixture.set_mask(0x1E);
        park_on_scanline(&mut fixture, scanline);

        let ppu = fixture.core.bus_mut().ppu_mut();
        ppu.write(6, 0x01, None); // v = $0105: coarse X 5, coarse Y 8, fine Y 0.
        ppu.write(6, 0x05, None);
        ppu.read(7, None);
        (
            ppu.fine_y(),
            ppu.captured_row_fine_y(),
            ppu.next_row_fine_y(),
        )
    }

    // On a visible line, with rendering on: the PPUCTRL step of 1 applies, so coarse X moves and
    // fine Y does **not**. The feature build gives (6, 8, 3) — Q-125, Q-137, Q-139.
    assert_eq!((6, 8, 2), v_after_a_2007_read(100));

    // In vblank, the same, and here it is the hardware's own answer: nothing is fetched.
    assert_eq!((6, 8, 2), v_after_a_2007_read(250));

    // And the captured rows: a CPU address change reaches both fields on every line, fetching or
    // not, so nothing moves off the fine Y the `$2006` write left. The feature build gives
    // (1, 0, 1) on the visible line — see
    // `amd_021_r2_005_a_2007_read_while_fetching_moves_the_next_lines_row_and_not_this_lines`.
    assert_eq!((0, 0, 0), fine_ys(100));
    assert_eq!((0, 0, 0), fine_ys(250));
}

/// The increment a `$2007` access borrows from the fetch pipeline reaches the row of the **next**
/// line and not the row of the line it is made in (AMD-021 R2-005 criterion 2, Q-137) — the
/// unit-scale statement of what `amd_021_r2_005_smb3_emits_no_background_row_at_the_split_line`
/// measures over 5 000 frames of a commercial ROM.
///
/// Both halves of criterion 2's sentence are here. "N'émet aucune rangée de fond à la ligne où le
/// split écrit `$2006`" is the middle figure staying at the fine Y the `$2006` write left; "la
/// première rangée du bandeau est émise à la ligne suivante" is the third moving to the 1 that
/// emits, which is what makes the row appear on the **next** line rather than being lost. The same
/// access made outside rendering is a CPU address change and reaches both.
///
/// **Behind `ppu-2007-render-read` since lot MF-4e-gate** (Q-139): it pins the rule, so it runs
/// where the rule does. The default build's statement of the same three fields is the last block
/// of `req_core_112_a_2007_read_while_fetching_still_steps_by_the_ppuctrl_amount_q_125`.
#[cfg(feature = "ppu-2007-render-read")]
#[test]
fn amd_021_r2_005_a_2007_read_while_fetching_moves_the_next_lines_row_and_not_this_lines() {
    // fine Y 0 going in, so the pipeline's Y increment takes it to the 1 that emits a row.
    fn fine_ys(scanline: i32) -> (i32, i32, i32) {
        let mut fixture = TileFixture::new();
        fixture.set_control(0x00);
        fixture.set_mask(0x1E);
        park_on_scanline(&mut fixture, scanline);

        let ppu = fixture.core.bus_mut().ppu_mut();
        ppu.write(6, 0x01, None); // v = $0105: coarse X 5, coarse Y 8, fine Y 0.
        ppu.write(6, 0x05, None);
        ppu.read(7, None);
        (
            ppu.fine_y(),
            ppu.captured_row_fine_y(),
            ppu.next_row_fine_y(),
        )
    }

    // Fetching: `v` reaches fine Y 1 and so does the next line's row, while this line's row stays
    // at the 0 the `$2006` write left. Had this line's row followed `v`, Super Mario Bros. 3's
    // split line would emit a spurious row; had the next line's row not followed it, that row
    // would be lost instead of moving down one line.
    assert_eq!((1, 0, 1), fine_ys(100));

    // In vblank the PPUCTRL step applies and both rows follow `v`, all three still at fine Y 0.
    assert_eq!((0, 0, 0), fine_ys(250));
}

/// `AccuracyCoin`'s `Address $2004 behavior` 6, 7 and A (REQ-CORE-112): a `$2004` write made
/// while the PPU is fetching does not reach OAM and bumps the OAM address by four, realigned
/// with `& $FC`.
#[test]
fn req_core_112_a_2004_write_while_fetching_bumps_the_address_by_four_and_writes_nothing() {
    fn write_2004(scanline: i32, from: u8) -> (u8, u8) {
        let mut fixture = TileFixture::new();
        fixture.set_mask(0x1E); // Rendering enabled.
        park_on_scanline(&mut fixture, scanline);

        let ppu = fixture.core.bus_mut().ppu_mut();
        ppu.write(3, from, None); // OAMADDR
        let before = ppu.oam()[usize::from(from)];
        ppu.write(4, before.wrapping_add(1), None); // A byte that cannot already be there.
        (ppu.oam_address(), ppu.oam()[usize::from(from)])
    }

    // Fetching, from an aligned address: +4, and OAM untouched.
    let (address, byte) = write_2004(100, 0);
    assert_eq!(4, address);
    assert_eq!(0xFF, byte, "OAM was written while the PPU was fetching");

    // Fetching, from an unaligned one: (1 + 4) & $FC is 4, not 5 — the ROM's code A.
    assert_eq!(4, write_2004(100, 1).0);

    // In vblank the write is an ordinary one: OAM takes the byte and the address steps by 1.
    let mut fixture = TileFixture::new();
    fixture.set_mask(0x1E);
    park_on_scanline(&mut fixture, 250);
    let ppu = fixture.core.bus_mut().ppu_mut();
    ppu.write(3, 0x00, None);
    ppu.write(4, 0x5A, None);
    assert_eq!(1, ppu.oam_address());
    assert_eq!(0x5A, ppu.oam()[0]);
}

#[test]
fn req_core_116_the_overflow_flag_rises_once_nine_sprites_share_a_line() {
    fn overflow(sprites: u8) -> bool {
        let mut fixture = TileFixture::new();
        for n in 0..sprites {
            fixture.set_sprite(n, 99, SOLID_TILE, 0x00, 8 * n);
        }
        fixture.set_scroll(0, 0);
        fixture.set_control(0x00);
        fixture.set_mask(0x1E);
        fixture.core.run_frame(0);
        fixture.core.run_frame(0);
        fixture.core.ppu().sprite_overflow()
    }

    assert!(!overflow(8));
    assert!(overflow(9));
}

#[test]
fn req_core_041_every_sprite_of_a_line_is_emitted_even_though_only_8_are_drawn() {
    let mut fixture = TileFixture::new();
    fixture.write_vram(0x3F00, &[0x0F]);
    fixture.write_vram(0x3F11, &[0x30]);

    // 32 sprites side by side on the same line, 8 pixels apart.
    for n in 0..32 {
        fixture.set_sprite(n, 99, SOLID_TILE, 0x00, 8 * n);
    }
    fixture.set_scroll(0, 0);
    fixture.set_control(0x00);
    fixture.set_mask(0x1E);
    let sprites = fixture.next_batch().sprites();

    // All 32 are emitted: the hardware limit of 8 per line does not apply to the records
    // (REQ-CORE-041, notes).
    assert_eq!(32, sprites.len());

    // The drawn image, on the other hand, shows the hardware's 8.
    for x in 0..64 {
        assert_eq!(0x30, pixel_at(&fixture.core, x, 103));
    }
    for x in 64..256 {
        assert_eq!(0x0F, pixel_at(&fixture.core, x, 103));
    }
}

#[test]
fn req_core_012_the_header_mirroring_folds_the_four_logical_nametables() {
    for (header_byte6, first, second) in [
        (0x00, 0x2000, 0x2400), // horizontal: $2000 = $2400
        (0x00, 0x2800, 0x2C00),
        (0x01, 0x2000, 0x2800), // vertical: $2000 = $2800
        (0x01, 0x2400, 0x2C00),
    ] {
        let mut fixture = TileFixture::with(header_byte6, None);
        fixture.write_vram(first, &[0x5A]);

        let core = &fixture.core;
        assert_eq!(core.map_nametable(first), core.map_nametable(second));
        assert_eq!(0x5A, core.ppu().vram()[core.map_nametable(second)]);
    }
}

#[test]
fn req_core_012_four_screen_mirroring_keeps_the_four_nametables_apart() {
    let mut fixture = TileFixture::with(0x08, None);
    fixture.write_vram(0x2000, &[0x01]);
    fixture.write_vram(0x2400, &[0x02]);
    fixture.write_vram(0x2800, &[0x03]);
    fixture.write_vram(0x2C00, &[0x04]);

    let core = &fixture.core;
    let vram = core.ppu().vram();
    assert_eq!(0x01, vram[core.map_nametable(0x2000)]);
    assert_eq!(0x02, vram[core.map_nametable(0x2400)]);
    assert_eq!(0x03, vram[core.map_nametable(0x2800)]);
    assert_eq!(0x04, vram[core.map_nametable(0x2C00)]);

    // $3000-$3EFF mirrors $2000-$2EFF.
    assert_eq!(core.map_nametable(0x2400), core.map_nametable(0x3400));
}

#[test]
fn req_core_112_reads_of_2007_outside_the_palette_go_through_a_one_byte_buffer() {
    let mut fixture = TileFixture::new();
    fixture.write_vram(0x2000, &[0x11, 0x22, 0x33]);

    // Point the address back at $2000: the first read returns the stale buffer, the
    // following ones lag one byte behind (nesdev, "PPU registers"; vram_access).
    fixture.core.write_memory(0x2006, 0x20);
    fixture.core.write_memory(0x2006, 0x00);
    fixture.core.ppu_read(7);
    assert_eq!(0x11, fixture.core.ppu_read(7));
    assert_eq!(0x22, fixture.core.ppu_read(7));
    assert_eq!(0x33, fixture.core.ppu_read(7));
}

/// The buffer a `$2007` read fetches is only there for a read **two** CPU cycles later: a read
/// one cycle behind still returns the byte the buffer held before. That is the pair
/// `dmc_dma_during_read4/double_2007_read` makes with `lda $20F7,x`, X=$10 — the dummy read of
/// `$2007` and the read of `$2107` — and `AccuracyCoin`'s `$2007 Stress Test` states the rule:
/// "Reading from $2007 should set up the PPU Read Buffer two ppu cycles after the CPU Read
/// ends" (REQ-CORE-112).
#[test]
fn req_core_112_a_2007_read_one_cycle_after_another_still_sees_the_older_buffer() {
    /// One cycle on PRG, so that the next `$2007` read is far enough to see the last refill.
    fn slack(bus: &mut zax_nes::NesBus) {
        bus.read(0x8000);
    }

    let (_, mut bus) = loaded_core(None);

    // VRAM $2000.. = 11 22 33 44 55 66 77, written with the host accessor so that no cycle runs
    // and the read buffer is untouched, then the address back to $2001 as the ROM leaves it.
    bus.poke(0x2006, 0x20);
    bus.poke(0x2006, 0x00);
    for value in [0x11u8, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77] {
        bus.poke(0x2007, value);
    }
    bus.poke(0x2006, 0x20);
    bus.poke(0x2006, 0x01);
    bus.read(0x2007); // Fills the buffer with $22 and leaves v at $2002.
    slack(&mut bus);

    // The pair one cycle apart: both reads return $22, and the buffer is left holding the byte
    // the *second* one fetched ($44 from $2003), not the first one's ($33 from $2002).
    assert_eq!(0x22, bus.read(0x2007));
    assert_eq!(0x22, bus.read(0x2107));
    slack(&mut bus);
    assert_eq!(0x44, bus.read(0x2007));

    // Reads two cycles apart are the ordinary one-byte lag, with nothing lost.
    slack(&mut bus);
    assert_eq!(0x55, bus.read(0x2007));
    slack(&mut bus);
    assert_eq!(0x66, bus.read(0x2007));
    slack(&mut bus);
    assert_eq!(0x77, bus.read(0x2007));
}

#[test]
fn req_core_112_palette_reads_are_immediate_and_six_bits_wide() {
    let mut fixture = TileFixture::new();
    fixture.write_vram(0x3F01, &[0xFF]);
    fixture.core.write_memory(0x2006, 0x3F);
    fixture.core.write_memory(0x2006, 0x01);

    // Only six bits are stored, and no buffer gets in the way.
    assert_eq!(0x3F, fixture.core.ppu_read(7) & 0x3F);
}

#[test]
fn req_core_112_the_vram_address_increments_by_1_or_by_32() {
    let mut fixture = TileFixture::new();
    fixture.core.write_memory(0x2000, 0x00);
    fixture.write_vram(0x2000, &[0xA0, 0xA1]);
    {
        let core = &fixture.core;
        assert_eq!(0xA0, core.ppu().vram()[core.map_nametable(0x2000)]);
        assert_eq!(0xA1, core.ppu().vram()[core.map_nametable(0x2001)]);
    }

    fixture.core.write_memory(0x2000, 0x04); // increment by 32
    fixture.write_vram(0x2100, &[0xB0, 0xB1]);
    let core = &fixture.core;
    assert_eq!(0xB0, core.ppu().vram()[core.map_nametable(0x2100)]);
    assert_eq!(0xB1, core.ppu().vram()[core.map_nametable(0x2120)]);
}

#[test]
fn req_core_112_the_scroll_registers_follow_the_documented_loopy_layout() {
    let mut fixture = TileFixture::new();

    // The first $2005 write latches fine X straight away; the rest of the scroll goes to
    // the temporary register t and only reaches the internal address on the pre-render
    // line, which is what the V4 to V6 vectors of the tile contract exercise.
    fixture.set_scroll(13, 200);
    assert_eq!(5, fixture.core.ppu().fine_x());

    // A pair of $2006 writes loads the whole address at once.
    fixture.core.write_memory(0x2006, 0x2C);
    fixture.core.write_memory(0x2006, 0x15);
    let ppu = fixture.core.ppu();
    assert_eq!(0x15 & 0x1F, ppu.coarse_x());
    assert_eq!((0x2C15 >> 5) & 0x1F, ppu.coarse_y());
    assert_eq!((0x2C15 >> 10) & 0x03, ppu.nametable_select());
    assert_eq!((0x2C15 >> 12) & 0x07, ppu.fine_y());
}

#[test]
fn req_core_112_reading_2002_clears_the_vblank_flag_and_the_write_toggle() {
    let mut fixture = TileFixture::new();
    fixture.core.run_frame(0);

    assert!(fixture.core.ppu().vblank_flag());
    assert_eq!(0x80, fixture.core.ppu_read(2) & 0x80);
    assert!(!fixture.core.ppu().vblank_flag());
    assert_eq!(0x00, fixture.core.ppu_read(2) & 0x80);

    // One $2006 write then a read of $2002 resets the toggle, so the next $2006 write is
    // treated as a first write again.
    fixture.core.write_memory(0x2006, 0x21);
    fixture.core.ppu_read(2);
    fixture.core.write_memory(0x2006, 0x2C);
    fixture.core.write_memory(0x2006, 0x15);
    assert_eq!((0x2C15 >> 10) & 0x03, fixture.core.ppu().nametable_select());
}

/// A frame with the sprites `place` sets (sprite palette colour 1 = $02 over a $0F backdrop, no
/// background), drawn with `limit`.
fn sprite_frame(limit: SpriteLimit, place: impl Fn(&mut TileFixture)) -> TileFixture {
    let mut fixture = TileFixture::new();
    fixture.write_vram(0x3F00, &[0x0F]);
    fixture.write_vram(0x3F11, &[0x02]);
    for n in 0..64 {
        fixture.set_sprite(n, 0xF0, 0, 0, 0);
    }
    place(&mut fixture);
    fixture.set_scroll(0, 0);
    fixture.set_control(0x00);
    fixture.set_mask(0x14);
    fixture.core.set_sprite_limit(limit);
    fixture.core.run_frame(0);
    fixture.core.run_frame(0);
    fixture
}

#[test]
fn the_sprites_past_the_eighth_of_a_line_show_once_the_limit_is_removed() {
    let ten_in_a_row = |fixture: &mut TileFixture| {
        for n in 0..10 {
            fixture.set_sprite(n, 99, SOLID_TILE, 0x00, 16 * n);
        }
    };
    for (limit, ninth_shows) in [
        (SpriteLimit::Kept, false),
        (SpriteLimit::Removed, true),
        (SpriteLimit::Smart, true),
    ] {
        let fixture = sprite_frame(limit, ten_in_a_row);
        assert_eq!(
            0x02,
            pixel_at(&fixture.core, (16 * 7) + 3, 103),
            "{limit:?}"
        );
        let ninth = if ninth_shows { 0x02 } else { 0x0F };
        assert_eq!(
            ninth,
            pixel_at(&fixture.core, (16 * 8) + 3, 103),
            "{limit:?}"
        );
        assert_eq!(
            ninth,
            pixel_at(&fixture.core, (16 * 9) + 3, 103),
            "{limit:?}"
        );
        // The flag is the hardware's whatever the picture shows.
        assert!(fixture.core.ppu().sprite_overflow(), "{limit:?}");
    }
}

#[test]
fn smart_keeps_the_limit_on_the_lines_a_game_masks_with_eight_stacked_sprites() {
    // The Legend of Zelda at a door: eight blank sprites at one spot, in front of the OAM, hide
    // the sprites after them on their lines (here the lines 100 to 107); others of the same
    // y, but not on one spot, mask nothing.
    let mask = |fixture: &mut TileFixture| {
        for n in 0..8 {
            fixture.set_sprite(n, 99, 0x00, 0x20, 0);
        }
        fixture.set_sprite(8, 103, SOLID_TILE, 0x00, 100);
    };
    for (limit, masked) in [
        (SpriteLimit::Kept, true),
        (SpriteLimit::Removed, false),
        (SpriteLimit::Smart, true),
    ] {
        let fixture = sprite_frame(limit, mask);
        let hidden = if masked { 0x0F } else { 0x02 };
        assert_eq!(hidden, pixel_at(&fixture.core, 103, 106), "{limit:?}");
        // Below the mask the sprite shows in every mode.
        assert_eq!(0x02, pixel_at(&fixture.core, 103, 109), "{limit:?}");
    }

    let spread = |fixture: &mut TileFixture| {
        for n in 0..8 {
            fixture.set_sprite(n, 99, 0x00, 0x20, 8 * n);
        }
        fixture.set_sprite(8, 103, SOLID_TILE, 0x00, 100);
    };
    let fixture = sprite_frame(SpriteLimit::Smart, spread);
    assert_eq!(0x02, pixel_at(&fixture.core, 103, 106));
}

/// With PPUMASK's greyscale bit set, the palette RAM drives only the two colour bits of a grey
/// onto the PPU's data bus, so a `$2007` read of `$3F00-$3FFF` returns the entry masked with
/// `$30` (REQ-CORE-047, REQ-CORE-112). The byte **stored** in palette RAM is untouched.
///
/// `AccuracyCoin`'s `Palette RAM Quirks`, code 6: "With Greyscale Mode enabled, the lower four
/// bits of the value read should all be zero"; code 7: "with Greyscale Mode enabled, the lower
/// four bits of the value written should be unaffected".
#[test]
fn req_core_047_a_palette_read_under_greyscale_returns_the_value_anded_with_30() {
    let mut fixture = TileFixture::new();
    fixture.write_vram(0x3F00, &[0x21, 0x0F, 0x3F]);

    // Greyscale off: the six stored bits, with the two upper bits of the PPU's I/O latch.
    fixture.set_mask(0x00);
    for (address, stored) in [(0x3F00u16, 0x21u8), (0x3F01, 0x0F), (0x3F02, 0x3F)] {
        let [high, low] = address.to_be_bytes();
        fixture.core.write_memory(0x2006, high);
        fixture.core.write_memory(0x2006, low);
        assert_eq!(
            stored,
            fixture.core.ppu_read(7) & 0x3F,
            "greyscale off, ${address:04X}"
        );
    }

    // Greyscale on: the same entries, ANDed with $30 — and the write of $2001 is the last byte
    // on the latch, so the upper two bits are its own.
    fixture.set_mask(0x01);
    for (address, masked) in [(0x3F00u16, 0x20u8), (0x3F01, 0x00), (0x3F02, 0x30)] {
        let [high, low] = address.to_be_bytes();
        fixture.core.write_memory(0x2006, high);
        fixture.core.write_memory(0x2006, low);
        assert_eq!(
            masked,
            fixture.core.ppu_read(7) & 0x3F,
            "greyscale on, ${address:04X}"
        );
    }

    // Code 7: nothing was stored masked. Turning greyscale back off gives all three entries
    // back, so the mask only ever touched what the palette drove onto the bus.
    fixture.set_mask(0x00);
    for (address, stored) in [(0x3F00u16, 0x21u8), (0x3F01, 0x0F), (0x3F02, 0x3F)] {
        let [high, low] = address.to_be_bytes();
        fixture.core.write_memory(0x2006, high);
        fixture.core.write_memory(0x2006, low);
        assert_eq!(
            stored,
            fixture.core.ppu_read(7) & 0x3F,
            "the stored byte of ${address:04X} is unaffected"
        );
    }
}

/// The 2C02G/H's OAMADDR defect (lot FIDELITY step 19): "if OAMADDR is not less than eight when
/// rendering starts, the eight bytes starting at OAMADDR & 0xF8 are copied to the first eight
/// bytes of OAM" (nesdev, "PPU registers"). Not on a PAL 2C07, and not with the setting off.
#[test]
fn fidelity_oamaddr_at_8_or_more_copies_its_row_over_oam_0_when_rendering_starts() {
    fn oam_head_after_start(oamaddr: u8, region: Option<zax_nes::NesRegion>, bug: bool) -> Vec<u8> {
        let mut fixture = TileFixture::new();
        for sprite in 0..8u8 {
            fixture.set_sprite(sprite, 0xF0, sprite, 0, sprite * 16);
        }
        if let Some(region) = region {
            let timing = zax_nes::RegionTiming::for_region(region);
            fixture.core.bus_mut().ppu_mut().set_timing(timing);
        }
        fixture.core.set_oamaddr_bug(bug);
        fixture.set_mask(0x18);
        park_on_scanline(&mut fixture, 250);
        fixture.core.bus_mut().ppu_mut().write(3, oamaddr, None);
        park_on_scanline(&mut fixture, 0);
        fixture.core.bus().ppu().oam()[0..8].to_vec()
    }

    let untouched = vec![0xF0, 0, 0, 0, 0xF0, 1, 0, 16];
    let row_2 = vec![0xF0, 4, 0, 64, 0xF0, 5, 0, 80];
    assert_eq!(
        untouched,
        oam_head_after_start(0x07, None, true),
        "below 8: nothing"
    );
    assert_eq!(
        row_2,
        oam_head_after_start(0x13, None, true),
        "OAMADDR & $F8 = $10"
    );
    assert_eq!(
        untouched,
        oam_head_after_start(0x13, None, false),
        "setting off"
    );
    assert_eq!(
        untouched,
        oam_head_after_start(0x13, Some(zax_nes::NesRegion::Pal), true),
        "the 2C07 does not have it"
    );
}

/// Lot FIDPLUS-E (model measured on one console): with the rendering off, OAM keeps every bit for
/// 7 NTSC frames; past 90 frames every bit has fallen to its own resting value, the same on every
/// run.
/// The row `OAMADDR` points at is held refreshed; a row the address visited in the meantime keeps
/// its bytes; with the rendering on all along, or the setting off, nothing changes.
#[test]
fn fidplus_oam_decays_bit_by_bit_with_the_rendering_off() {
    fn oam_after_blank(frames: usize, decay: bool, touch_row_1: bool) -> Vec<u8> {
        let mut fixture = TileFixture::new();
        for sprite in 0..4u8 {
            fixture.set_sprite(sprite, 0x40, 0x11, 0x01, 0x22);
        }
        fixture.core.set_oam_decay(decay);
        // The rendering goes off mid-picture here; the row corruption that brings (on by default
        // since step 27) is another test's subject.
        fixture.core.set_oam_corruption(false);
        fixture.set_mask(0x18);
        park_on_scanline(&mut fixture, 10);
        fixture.set_mask(0x00);
        for frame in 0..frames {
            park_on_scanline(&mut fixture, 100);
            park_on_scanline(&mut fixture, 0);
            if touch_row_1 && frame % 4 == 0 {
                let ppu = fixture.core.bus_mut().ppu_mut();
                ppu.write(3, 0x08, None);
                ppu.read(4, None);
            }
        }
        fixture.set_mask(0x18);
        fixture.core.bus().ppu().oam()[0..16].to_vec()
    }

    let kept = vec![
        0x40, 0x11, 0x01, 0x22, 0x40, 0x11, 0x01, 0x22, 0x40, 0x11, 0x01, 0x22, 0x40, 0x11, 0x01,
        0x22,
    ];
    assert_eq!(kept, oam_after_blank(100, false, false), "setting off");
    assert_eq!(kept, oam_after_blank(7, true, false), "7 frames: kept");
    let long = oam_after_blank(100, true, false);
    assert_eq!(kept[0..8], long[0..8], "row 0, OAMADDR's, held refreshed");
    assert_ne!(kept[8..16], long[8..16], "100 frames: row 1 decayed");
    assert_eq!(
        long,
        oam_after_blank(100, true, false),
        "the same bits every run"
    );
    assert_eq!(
        long[8..16],
        oam_after_blank(140, true, false)[8..16],
        "settled at rest"
    );
    let touched = oam_after_blank(100, true, true);
    assert_ne!(
        kept[0..8],
        touched[0..8],
        "row 0 left by OAMADDR at frame 0"
    );
    assert_eq!(kept[8..16], touched[8..16], "row 1 held by OAMADDR");
}
/// Plan step 2: with `set_power_on_top`, a power-on puts the PPU at the top of the picture (nesdev,
/// "PPU power up state"; dot 11 as `BeesNES`), and without it at the start of vblank as before.
#[test]
fn fidelity_power_on_top_starts_the_ppu_at_line_0_dot_11() {
    let mut fixture = TileFixture::new();
    fixture.core.set_power_on_top(false);
    fixture.core.reset();
    let ppu = fixture.core.bus().ppu();
    assert_ne!(0, ppu.scanline(), "off: vblank");

    // On (the default since step 27; the fixture asks for vblank, see `machine_with`).
    let mut fixture = TileFixture::new();
    fixture.core.set_power_on_top(true);
    fixture.core.reset();
    let ppu = fixture.core.bus().ppu();
    // Dot 11 when the CPU's reset starts; its seven cycles (21 NTSC dots) have run since.
    assert_eq!((0, 11 + 21), (ppu.scanline(), ppu.dot()));
}

/// Parks the PPU, rendering on, with `dot` the last dot run, on a visible line past 10.
fn park_on_dot(fixture: &mut TileFixture, dot: i32) {
    let bus = fixture.core.bus_mut();
    let mut guard = 0;
    loop {
        bus.tick();
        bus.sync_ppu();
        let ppu = bus.ppu();
        if (10..200).contains(&ppu.scanline()) && ppu.dot() == dot {
            return;
        }
        guard += 1;
        assert!(guard < 2_000_000, "never reached dot {dot}");
    }
}

fn increment_x(v: u16) -> u16 {
    if (v & 0x1F) == 0x1F {
        (v & !0x1F) ^ 0x400
    } else {
        v + 1
    }
}

/// study/access-phase: a second `$2006` write whose delayed load lands on the coarse-X increment
/// of dot 136 (the write at dot 133) loads the written coarse X AND the incremented one, every
/// other field written, into `v` and `t` alike — as measured on the transistor netlists
/// (`$2AD7` over `$210C` gives `$2AC5`). Off, or on another dot, the written address loads.
#[test]
fn fidelity_2006_load_on_a_coarse_x_increment_ands_coarse_x() {
    fn load_at(dot: i32, glitch: bool) -> (u16, u16, u16) {
        let mut fixture = TileFixture::new();
        fixture.core.set_glitch_2006(glitch);
        fixture.set_mask(0x0A);
        park_on_scanline(&mut fixture, 5);
        fixture.core.bus_mut().ppu_mut().write(6, 0x2A, None);
        park_on_dot(&mut fixture, dot);
        let before = fixture.core.bus().ppu().vram_v();
        fixture.core.bus_mut().ppu_mut().write(6, 0xD7, None);
        let ppu = fixture.core.bus().ppu();
        (before, ppu.vram_v(), ppu.vram_t())
    }

    let (before, v, t) = load_at(133, true);
    let expected = (0x2AD7 & !0x1F) | (0x2AD7 & increment_x(before) & 0x1F);
    assert_eq!(
        (expected, expected),
        (v, t),
        "collision at dot 136, v was {before:04X}"
    );
    assert_eq!(
        (0x2AD7, 0x2AD7),
        (load_at(133, false).1, load_at(133, false).2),
        "setting off"
    );
    assert_eq!(0x2AD7, load_at(134, true).2, "no collision on dot 137");
}

/// study/access-phase: a `$2000` write that starts on dot 257 lets the copy of that dot take the
/// nametable-X bit from the CPU's open bus (`$20` for `STA $2000`): that line's v has nametable
/// X 0 although `t` says 1 (nesdev, "PPU registers"; the transistor netlists).
#[test]
fn fidelity_2000_write_on_dot_257_takes_nametable_x_from_open_bus() {
    fn nametable_x_after(dot: i32, glitch: bool) -> u16 {
        nametable_x_in(3, dot, glitch)
    }
    fn nametable_x_in(alignment: u8, dot: i32, glitch: bool) -> u16 {
        nametable_x_on(alignment, dot, glitch, false)
    }
    fn nametable_x_on(alignment: u8, dot: i32, glitch: bool, pal: bool) -> u16 {
        let mut fixture = TileFixture::new();
        if pal {
            fixture.core.set_region(zax_nes::NesRegion::Pal);
        }
        fixture.core.set_cpu_ppu_alignment(alignment);
        fixture.core.set_glitch_2000(glitch);
        fixture.set_mask(0x0A);
        fixture.core.bus_mut().ppu_mut().write(0, 0x01, None);
        park_on_dot(&mut fixture, dot);
        let ppu = fixture.core.bus_mut().ppu_mut();
        ppu.note_cpu_open_bus(0x20);
        ppu.write(0, 0x01, None);
        (ppu.vram_v() >> 10) & 1
    }

    assert_eq!(0, nametable_x_after(257, true), "glitch");
    assert_eq!(1, nametable_x_after(257, false), "setting off");
    assert_eq!(1, nametable_x_after(258, true), "a dot later is safe");
    // Alignment 3 only: the netlist with the CPU's hold time shows it in its phase a4 alone
    // (step 33); TriCNES's alignment 0 on dot 258 does not appear there.
    for alignment in [0, 1, 2] {
        for dot in [257, 258] {
            assert_eq!(
                1,
                nametable_x_in(alignment, dot, true),
                "alignment {alignment}"
            );
        }
    }
    // Lot FIDPLUS-C C3c: the PAL 2C07 has no such glitch, at any CPU/PPU phase (Visual 2C07).
    assert_eq!(1, nametable_x_on(3, 257, true, true), "PAL: no glitch");
}

/// Lot FIDELITY steps 30 and 32 (transistor netlist, `VisualNes`): a `$2005` write that lands on a
/// copy of `t` into `v` still reaches that copy: the first write on dot 257 (coarse X), the second
/// on dot 304 of the pre-render line (fine and coarse Y). In alignment 3, the default, the copy
/// takes the CPU's open bus instead (`$20` for `STA $2005`), under the `$2000` glitch's switch.
#[test]
fn fidelity_2005_write_landing_on_a_copy_of_t_reaches_it() {
    // A tick is three dots and one line a frame does not see every phase: a missed try skips
    // the odd-frame dot once (rendering off over the end of the pre-render line), which moves it.
    fn park(fixture: &mut TileFixture, line: i32, dot: i32) {
        for _ in 0..12 {
            loop {
                let bus = fixture.core.bus_mut();
                bus.tick();
                bus.sync_ppu();
                let (now_line, now_dot) = (bus.ppu().scanline(), bus.ppu().dot());
                if now_line == line && now_dot == dot {
                    return;
                }
                if now_line == line && now_dot > dot + 3 {
                    break;
                }
            }
            let run_until = |fixture: &mut TileFixture, at: (i32, i32)| loop {
                let ppu = fixture.core.bus().ppu();
                if ppu.scanline() == at.0 && ppu.dot() >= at.1 {
                    break;
                }
                fixture.core.bus_mut().tick();
                fixture.core.bus_mut().sync_ppu();
            };
            run_until(fixture, (261, 320));
            fixture.set_mask(0x00);
            run_until(fixture, (0, 20));
            fixture.set_mask(0x0A);
        }
        panic!("never reached line {line} dot {dot}");
    }
    fn after(alignment: u8, second: bool, dot: i32, glitch: bool) -> u16 {
        let mut fixture = TileFixture::new();
        fixture.core.set_cpu_ppu_alignment(alignment);
        fixture.core.set_glitch_2000(glitch);
        fixture.set_mask(0x0A);
        if second {
            fixture.core.bus_mut().ppu_mut().write(5, 0x00, None);
        }
        park(&mut fixture, if second { 261 } else { 100 }, dot);
        let ppu = fixture.core.bus_mut().ppu_mut();
        ppu.note_cpu_open_bus(0x20);
        ppu.write(5, 0xF8, None);
        ppu.vram_v() & if second { 0x73E0 } else { 0x001F }
    }

    for alignment in [0, 1, 2] {
        assert_eq!(
            0x1F,
            after(alignment, false, 257, true),
            "a{alignment}: first write, dot 257"
        );
        assert_eq!(
            0x03E0,
            after(alignment, true, 304, true),
            "a{alignment}: second write, dot 304"
        );
    }
    assert_eq!(
        0x04,
        after(3, false, 257, true),
        "a3: coarse X from the open bus"
    );
    assert_eq!(
        0x0080,
        after(3, true, 304, true),
        "a3: coarse Y from the open bus"
    );
    assert_eq!(0x1F, after(3, false, 257, false), "a3, switch off");
    assert_eq!(0x03E0, after(3, true, 304, false), "a3, switch off");
    // A dot later the copy is behind the write, as before.
    assert_ne!(0x1F, after(3, false, 258, true), "dot 258");
    assert_ne!(0x03E0, after(3, true, 305, true), "dot 305");
}

/// Lot FIDELITY step 32 (transistor netlist, `VisualNes`): a first `$2005` write made on dot `D` of a
/// visible line changes fine X from pixel `D` on, and in alignment 3 pixel `D` takes fine X from
/// the CPU's open bus (`$20`, fine X 0) under the `$2000` glitch's switch.
#[test]
fn fidelity_2005_fine_x_reaches_the_pixel_of_its_dot_per_alignment() {
    // Tile $35 of the minimal ROM: planes $35 and $CA, so its columns alternate colours 2 and 1.
    const PALETTE: [u8; 4] = [0x0F, 0x16, 0x2A, 0x12];
    fn column(k: i32) -> u8 {
        let bit = 7 - (k & 7);
        PALETTE[usize::from(((0x35u8 >> bit) & 1) | (((0xCAu8 >> bit) & 1) << 1))]
    }
    /// Pixels D - 1, D and D + 1 of the line the write lands on, fine X going from 3 to 6.
    fn pixels(alignment: u8, glitch: bool, dot: i32) -> [u8; 3] {
        let mut fixture = TileFixture::new();
        fixture.core.set_cpu_ppu_alignment(alignment);
        fixture.core.set_glitch_2000(glitch);
        fixture.fill_vram(0x2000, 960, 0x35);
        fixture.fill_vram(0x23C0, 64, 0x00);
        fixture.write_vram(0x3F00, &PALETTE);
        fixture.set_control(0x00);
        fixture.set_scroll(3, 0);
        fixture.set_mask(0x0A);
        fixture.core.run_frame(0);
        park_on_dot(&mut fixture, dot);
        let line = usize::try_from(fixture.core.bus().ppu().scanline()).unwrap();
        let ppu = fixture.core.bus_mut().ppu_mut();
        ppu.read(2, None);
        ppu.note_cpu_open_bus(0x20);
        ppu.write(5, 0x06, None);
        let bus = fixture.core.bus_mut();
        while usize::try_from(bus.ppu().scanline()).unwrap() == line {
            bus.tick();
            bus.sync_ppu();
        }
        let x = usize::try_from(dot).unwrap();
        [
            pixel_at(&fixture.core, x - 1, line),
            pixel_at(&fixture.core, x, line),
            pixel_at(&fixture.core, x + 1, line),
        ]
    }

    // A dot where old (3), new (6) and open-bus (0) fine X give different colours around it.
    let dot = (20..200)
        .find(|&d| {
            column(d - 1 + 3) != column(d - 1 + 6)
                && column(d + 6) != column(d)
                && column(d + 3) != column(d + 6)
        })
        .unwrap();
    let old = |x: i32| column(x + 3);
    let new = |x: i32| column(x + 6);
    for alignment in [0, 1, 2] {
        assert_eq!(
            [old(dot - 1), new(dot), new(dot + 1)],
            pixels(alignment, true, dot),
            "a{alignment}"
        );
    }
    assert_eq!(
        [old(dot - 1), column(dot), new(dot + 1)],
        pixels(3, true, dot),
        "a3: open bus"
    );
    assert_eq!(
        [old(dot - 1), new(dot), new(dot + 1)],
        pixels(3, false, dot),
        "a3, switch off"
    );
}

/// Lot FIDELITY steps 32-33 (transistor netlist, `VisualNes`, with the CPU's hold time; alignments
/// 0 to 3 are its phases a2, a0, a6 and a4): written on dot `D` of a visible line, a `$2001` switch
/// off shows the backdrop from pixel `D + 1` in alignments 0 and 1 and `D + 2` in 2 and 3, a switch
/// on shows the tiles from pixel `D + 3` in all four, and with rendering off a `$2006` load into
/// palette RAM shows its palette background from pixel `D + 2` in all four.
#[test]
fn fidelity_switch_and_load_pixel_edges_follow_the_netlist() {
    const PALETTE: [u8; 8] = [0x0F, 0x16, 0x2A, 0x12, 0x05, 0x38, 0x21, 0x1C];
    /// The first pixel from `D - 2` on that `changed` accepts, written `value` to `register`
    /// on dot `D`.
    fn first_changed(
        alignment: u8,
        mask: u8,
        register: u16,
        value: u8,
        dot: i32,
        changed: fn(u8) -> bool,
    ) -> i32 {
        let mut fixture = TileFixture::new();
        fixture.core.set_cpu_ppu_alignment(alignment);
        fixture.fill_vram(0x2000, 960, 0x35);
        fixture.fill_vram(0x23C0, 64, 0x00);
        fixture.write_vram(0x3F00, &PALETTE);
        fixture.write_vram(0x2000, &[]);
        fixture.set_control(0x00);
        fixture.set_scroll(0, 0);
        fixture.set_mask(0x0A);
        fixture.core.run_frame(0);
        if mask == 0x00 && register == 1 {
            // Switched off 18 dots before, as in the netlist loop: the shift registers still hold
            // tiles.
            park_on_dot(&mut fixture, dot - 18);
            fixture.core.bus_mut().ppu_mut().write(1, 0x00, None);
            let bus = fixture.core.bus_mut();
            while bus.ppu().dot() != dot {
                bus.tick();
                bus.sync_ppu();
            }
        } else {
            fixture.set_mask(mask);
            park_on_dot(&mut fixture, dot);
        }
        let line = usize::try_from(fixture.core.bus().ppu().scanline()).unwrap();
        let ppu = fixture.core.bus_mut().ppu_mut();
        if register == 6 {
            ppu.write(6, 0x3F, None);
        }
        ppu.write(register, value, None);
        let bus = fixture.core.bus_mut();
        while usize::try_from(bus.ppu().scanline()).unwrap() == line {
            bus.tick();
            bus.sync_ppu();
        }
        (dot - 2..dot + 8)
            .find(|&x| changed(pixel_at(&fixture.core, usize::try_from(x).unwrap(), line)))
            .unwrap()
            - dot
    }
    for (alignment, off) in [(0, 1), (1, 1), (2, 2), (3, 2)] {
        for dot in [100, 101] {
            assert_eq!(
                off,
                first_changed(alignment, 0x0A, 1, 0x00, dot, |c| c == 0x0F),
                "switch off, alignment {alignment}, dot {dot}"
            );
            assert_eq!(
                3,
                first_changed(alignment, 0x00, 1, 0x0A, dot, |c| c != 0x0F),
                "switch on, alignment {alignment}, dot {dot}"
            );
            assert_eq!(
                2,
                first_changed(alignment, 0x00, 6, 0x05, dot, |c| c == 0x38),
                "$2006 into palette RAM, alignment {alignment}, dot {dot}"
            );
        }
    }
}

/// Lot FIDELITY steps 28-29: a `$2007` read made while rendering latches its buffer six dots after
/// the access in alignments 2 and 3 (3 is the default) and five in 0 and 1, so a read one dot
/// later in alignment 0 buffers exactly what a read one dot earlier does in alignment 3.
#[test]
fn fidelity_2007_latch_dot_follows_the_cpu_ppu_alignment() {
    fn buffered(alignment: u8, dot: i32) -> u8 {
        let mut fixture = TileFixture::new();
        fixture.core.set_cpu_ppu_alignment(alignment);
        fixture.core.set_bus_conflicts(true);
        // A nametable of distinct bytes, so the fetches the buffer can take differ.
        let bytes: Vec<u8> = (0..0x3C0u16)
            .map(|index| (index.wrapping_mul(7) + 3).to_le_bytes()[0])
            .collect();
        fixture.write_vram(0x2000, &bytes);
        fixture.set_mask(0x1E);
        park_on_dot(&mut fixture, dot);
        let ppu = fixture.core.bus_mut().ppu_mut();
        ppu.read(7, None);
        ppu.read(7, None)
    }

    let mut differs = false;
    for dot in (20..240).step_by(3) {
        assert_eq!(buffered(3, dot - 1), buffered(0, dot), "dot {dot}");
        assert_eq!(buffered(2, dot), buffered(3, dot), "dot {dot}");
        assert_eq!(buffered(1, dot), buffered(0, dot), "dot {dot}");
        differs |= buffered(3, dot) != buffered(0, dot);
    }
    assert!(differs, "the two alignments never latched different bytes");
}

/// Lot FIDELITY step 37 (C6): before the 2C02G a `$2007` read of palette RAM is buffered like the
/// rest of the PPU memory (nesdev "PPU registers"); the 2C02G returns the palette at once.
#[test]
fn fidelity_palette_reads_need_the_g_revision() {
    for pre_g in [false, true] {
        let (_, mut bus) = loaded_core(None);
        bus.ppu_mut().set_pre_g_revision(pre_g);
        bus.poke(0x2006, 0x3F);
        bus.poke(0x2006, 0x01);
        bus.poke(0x2007, 0x2A);
        bus.poke(0x2006, 0x3F);
        bus.poke(0x2006, 0x01);
        let first = bus.read(0x2007) & 0x3F;
        if pre_g {
            assert_ne!(0x2A, first, "before G: the buffer, not the palette");
        } else {
            assert_eq!(0x2A, first, "2C02G: the palette at once");
        }
    }
}

/// Lot FIDELITY step 37 (D4, `emu.oamaddr_write_corruption`, off by default): on a 2C02G a
/// `$2003` write copies the OAM row the CPU's previous bus byte points to over the row it writes.
#[test]
fn fidelity_oamaddr_write_copies_the_bus_row_when_switched_on() {
    for enabled in [false, true] {
        let (_, mut bus) = loaded_core(None);
        bus.ppu_mut().set_oamaddr_write_corruption(enabled);
        *bus.ppu_mut().oam_mut() = std::array::from_fn(|index| index.to_le_bytes()[0]);
        bus.write(0x0000, 0x20); // The previous byte on the CPU bus: $20.
        bus.write(0x2003, 0x48);
        let row: Vec<u8> = bus.ppu().oam()[0x48..0x50].to_vec();
        if enabled {
            assert_eq!(
                row,
                (0x20..0x28).collect::<Vec<u8>>(),
                "row $20 copied over row $48"
            );
        } else {
            assert_eq!(row, (0x48..0x50).collect::<Vec<u8>>(), "off: untouched");
        }
    }
}

/// Lot FIDELITY step 39: rendering switched back on mid-line releases on dot `D + 2` of a write on
/// `D`; on an odd dot that dot's fetch happens. In alignments 0 and 1 it reads its own address; in
/// 2 and 3 its ALE was missed and the read takes the low byte of the last address latched before
/// the switch off (the transistor netlist, as `TriCNES`). The minimal ROM's tile `t` has `t` for
/// low plane and `255 - t` for high plane, tile 0 is empty. On a line of coarse Y 8 every tile is
/// tile 1; the switch off lands on dot 97, the nametable fetch of `$2000 | $0E`, and the switch on on dot 127, the
/// high plane fetch of the tile drawn at x 136-143: in 2 and 3 it reads `$000E`, tile 0, and the
/// tile loses its high plane.
#[test]
fn fidelity_switch_on_fetch_reads_the_stale_low_byte_in_alignments_2_and_3() {
    const PALETTE: [u8; 4] = [0x0F, 0x16, 0x2A, 0x12];
    /// Runs to `dot` of one of `lines` (the CPU clock reaches one dot in three); a write through
    /// the bus lands three dots later.
    fn run_to(fixture: &mut TileFixture, lines: std::ops::RangeInclusive<i32>, dot: i32) -> i32 {
        let bus = fixture.core.bus_mut();
        while !lines.contains(&bus.ppu().scanline()) || bus.ppu().dot() != dot {
            bus.tick();
            bus.sync_ppu();
        }
        bus.ppu().scanline()
    }
    for alignment in 0..4u8 {
        let mut fixture = TileFixture::new();
        fixture.core.set_cpu_ppu_alignment(alignment);
        fixture.fill_vram(0x2000, 960, 0x01);
        fixture.fill_vram(0x23C0, 64, 0x00);
        fixture.write_vram(0x3F00, &PALETTE);
        fixture.write_vram(0x2000, &[]);
        fixture.set_control(0x00);
        fixture.set_scroll(0, 0);
        fixture.set_mask(0x0A);
        fixture.core.run_frame(0);
        // Lines 64 to 71 have coarse Y 8: the nametable addresses' low byte is coarse X.
        let line = run_to(&mut fixture, 64..=66, 92);
        fixture.core.bus_mut().write(0x2001, 0x00);
        run_to(&mut fixture, line..=line, 122);
        fixture.core.bus_mut().write(0x2001, 0x0A);
        run_to(&mut fixture, line..=line, 299);
        let y = usize::try_from(line).unwrap();
        let row: Vec<u8> = (136..143).map(|x| pixel_at(&fixture.core, x, y)).collect();
        let expected = if alignment >= 2 { 0x0F } else { 0x2A };
        assert_eq!(row, vec![expected; 7], "alignment {alignment}");
    }
}

/// Lot FIDPLUS-C C3c (Visual 2C07 netlist, `g2001px`): the PAL 2C07 switches the rendering four
/// dots after a `$2001` write, the 2C02 two. Switched off on dot 12, the coarse-X increment of
/// dot 16 still happens on PAL and not on NTSC.
#[test]
fn fidplus_c3c_pal_rendering_switch_takes_four_dots() {
    fn increments(pal: bool, phase: i32) -> bool {
        let mut fixture = TileFixture::new();
        if pal {
            fixture.core.set_region(zax_nes::NesRegion::Pal);
        }
        fixture.set_mask(0x0A);
        fixture.core.run_frame(0);
        park_on_dot(&mut fixture, 12);
        let ppu = fixture.core.bus_mut().ppu_mut();
        if pal {
            ppu.set_dot_accumulator_phase(phase);
        }
        let before = ppu.vram_v();
        ppu.write(1, 0x00, None);
        ppu.vram_v() == increment_x(before)
    }
    assert!(increments(true, 4), "PAL phase 4: dot 16 still renders");
    // Three dots on the cycles whose accumulator is 0 to 3 (`oam`, `g2001px` at the four reset
    // phases, on a bench with the 2A07's M2 duty, 19/32): the switch is in force by dot 16.
    for phase in [0, 1, 2, 3] {
        assert!(!increments(true, phase), "PAL phase {phase}");
    }
    assert!(
        !increments(false, 0),
        "NTSC: the switch is in force by dot 16"
    );
}

/// Lot FIDPLUS-C C3c (Visual 2C07 netlist, `g2006x`): the second `$2006` write's delayed load
/// lands two dots after the write on the PAL 2C07's phase-0 cycle, three on the others (and always
/// three on the 2C02): the write runs that many dots, plus the one after, before returning.
#[test]
fn fidplus_c3c_pal_2006_load_delay_follows_the_cycle_phase() {
    fn dots_run(pal: bool, phase: i32) -> i32 {
        let mut fixture = TileFixture::new();
        if pal {
            fixture.core.set_region(zax_nes::NesRegion::Pal);
        }
        fixture.set_mask(0x0A);
        fixture.core.run_frame(0);
        park_on_dot(&mut fixture, 100);
        let ppu = fixture.core.bus_mut().ppu_mut();
        ppu.set_dot_accumulator_phase(phase);
        ppu.write(6, 0x21, None);
        ppu.write(6, 0x08, None);
        ppu.dot() - 100
    }
    assert_eq!(3, dots_run(true, 0), "PAL, phase 0");
    for phase in 1..5 {
        assert_eq!(4, dots_run(true, phase), "PAL, phase {phase}");
    }
    assert_eq!(4, dots_run(false, 0), "NTSC");
}

/// Lot FIDPLUS-C C3c (Visual 2C07 netlist, `g2005`, `g2005px`): a first `$2005` write landing on
/// the dot-257 copy takes the written coarse X on the PAL 2C07, the CPU's open bus only on the
/// cycle whose dot accumulator is 4 (alignment 3, the default).
#[test]
fn fidplus_c3c_pal_2005_on_dot_257_takes_the_open_bus_one_cycle_in_five() {
    fn coarse_x(phase: i32) -> u16 {
        let mut fixture = TileFixture::new();
        fixture.core.set_region(zax_nes::NesRegion::Pal);
        fixture.set_mask(0x0A);
        fixture.core.run_frame(0);
        park_on_dot(&mut fixture, 257);
        let ppu = fixture.core.bus_mut().ppu_mut();
        ppu.set_dot_accumulator_phase(phase);
        ppu.note_cpu_open_bus(0x20);
        ppu.write(5, 0xF8, None);
        ppu.vram_v() & 0x1F
    }
    for phase in 0..5 {
        let expected = if phase == 4 { 0x04 } else { 0x1F };
        assert_eq!(expected, coarse_x(phase), "accumulator {phase}");
    }
}

/// Lot FIDPLUS-C C3c (Visual 2C07 netlist, `r2007`): on the PAL 2C07 a `$2007` read during
/// rendering latches 6 dots after its access dot on the cycle whose dot accumulator is 4, 5 on
/// the others (bench with the 2A07's M2 duty, 19/32). Read on dot 98: with 6 the latch is dot 104, which increments coarse X anyway,
/// so the two merge (one X step by the end of dot 104); with 5 it is dot 103 (two steps).
#[test]
fn fidplus_c3c_pal_2007_read_latch_follows_the_cycle_phase() {
    fn coarse_x_steps(phase: i32) -> u16 {
        let mut fixture = TileFixture::new();
        fixture.core.set_region(zax_nes::NesRegion::Pal);
        fixture.core.set_bus_conflicts(true);
        fixture.set_mask(0x0A);
        fixture.core.run_frame(0);
        park_on_dot(&mut fixture, 98);
        let ppu = fixture.core.bus_mut().ppu_mut();
        ppu.set_dot_accumulator_phase(phase);
        let before = ppu.vram_v() & 0x1F;
        ppu.read(7, None);
        assert_eq!(104, ppu.dot(), "the read runs to its latch");
        (ppu.vram_v() & 0x1F).wrapping_sub(before) & 0x1F
    }
    for phase in 0..5 {
        let expected = if phase == 4 { 1 } else { 2 };
        assert_eq!(expected, coarse_x_steps(phase), "accumulator {phase}");
    }
}

/// Lot FIDPLUS-C C3c (Visual 2C07 netlist, `g2000`, `g2001px`): the PAL 2C07 copies `t`'s
/// vertical bits into `v` from dot 278 of the pre-render line, the 2C02 from dot 280. By dot 279
/// the copy is in `v` on PAL and not yet on NTSC.
#[test]
fn fidplus_c3c_pal_vertical_copy_starts_on_dot_278() {
    fn copied_by_279(pal: bool) -> bool {
        let mut fixture = TileFixture::new();
        if pal {
            fixture.core.set_region(zax_nes::NesRegion::Pal);
        }
        fixture.set_control(0x00);
        fixture.set_scroll(0, 80);
        fixture.set_mask(0x0A);
        let bus = fixture.core.bus_mut();
        let mut guard = 0;
        loop {
            bus.tick();
            bus.sync_ppu();
            let ppu = bus.ppu();
            if ppu.scanline() == ppu.pre_render_scanline() && ppu.dot() == 279 {
                return (ppu.vram_v() & 0x7BE0) == (ppu.vram_t() & 0x7BE0);
            }
            guard += 1;
            assert!(
                guard < 5_000_000,
                "never reached dot 279 of the pre-render line"
            );
        }
    }
    assert!(copied_by_279(true), "PAL: copied from dot 278");
    assert!(!copied_by_279(false), "NTSC: not before dot 280");
}

/// Lot FIDPLUS-2 (A5, transistor netlist): a `$2001` write landing on dot 254 switches the
/// fetches and increments from dot 257 on, but the horizontal copy of dot 257 still follows the
/// old state in alignments 2 and 3: switched off, the copy is made; switched on, it is not.
/// Nametable 0 holds tile 1, nametable 1 tile 2: a missed copy leaves `v` in the wrong column and
/// nametable, which the next line shows.
#[test]
fn fidplus2_dot_257_copy_follows_the_state_before_a_switch_on_dot_256() {
    const PALETTE: [u8; 4] = [0x0F, 0x16, 0x2A, 0x12];
    fn run_to(fixture: &mut TileFixture, lines: std::ops::RangeInclusive<i32>, dot: i32) -> i32 {
        let bus = fixture.core.bus_mut();
        while !lines.contains(&bus.ppu().scanline()) || bus.ppu().dot() != dot {
            bus.tick();
            bus.sync_ppu();
        }
        bus.ppu().scanline()
    }
    let row = |fixture: &TileFixture, y: usize| -> Vec<u8> {
        (0..256).map(|x| pixel_at(&fixture.core, x, y)).collect()
    };
    for switch_on in [false, true] {
        for alignment in 0..4u8 {
            let mut fixture = TileFixture::new();
            fixture.core.set_cpu_ppu_alignment(alignment);
            fixture.fill_vram(0x2000, 960, 0x01);
            fixture.fill_vram(0x23C0, 64, 0x00);
            fixture.fill_vram(0x2400, 960, 0x02);
            fixture.fill_vram(0x27C0, 64, 0x00);
            fixture.write_vram(0x3F00, &PALETTE);
            fixture.write_vram(0x2000, &[]);
            fixture.set_control(0x00);
            fixture.set_scroll(0, 0);
            fixture.set_mask(0x0A);
            fixture.core.run_frame(0);
            // The CPU reaches one dot in three: 98, 251 and 296 share a phase on one line.
            let line = run_to(&mut fixture, 64..=66, 98);
            if switch_on {
                // Off well before, on with the write landing on dot 254.
                fixture.core.bus_mut().write(0x2001, 0x00);
                run_to(&mut fixture, line..=line, 251);
                fixture.core.bus_mut().write(0x2001, 0x0A);
            } else {
                // Off with the write landing on dot 254, on again before the next line's fetches.
                run_to(&mut fixture, line..=line, 251);
                fixture.core.bus_mut().write(0x2001, 0x00);
                run_to(&mut fixture, line..=line, 296);
                fixture.core.bus_mut().write(0x2001, 0x0A);
            }
            // Past line + 3, whatever the dot.
            let bus = fixture.core.bus_mut();
            while bus.ppu().scanline() <= line + 3 {
                bus.tick();
                bus.sync_ppu();
            }
            let y = usize::try_from(line).unwrap();
            let next = row(&fixture, y + 1);
            let reference = row(&fixture, y + 3);
            // Switched off: the copy happens in 2 and 3 (next line right), not in 0 and 1.
            // Switched on: the copy is missed in 2 and 3, made in 0 and 1.
            let copied = (alignment >= 2) != switch_on;
            assert_eq!(
                next == reference,
                copied,
                "switch on {switch_on}, alignment {alignment}"
            );
        }
    }
}
