# Lot MXM: Something Nerdy Studios' MXM-1 (mappers 800, 801) and relatives

Branch `feat/mxm` (worktree `wt-mxm`), started from `feat/everdrive` 289b323d on 2026-12-15.

## Sources

- nesgoemu (`github.com/retroenv/nesgoemu`, Apache-2.0, commit `20300f0c`), cloned read-only in
  `ext-tools/nesgoemu`: `pkg/mapper/mapperdb/mxm1` (800, 801, 128) and `mxm0` (220.1). Ported, not
  copied; the module header says so.
- Something Nerdy's own releases (owner's go-ahead), in `ext-tools/somethingnerdy-dl/<zip>/x`:
  Former Dawn v3.2 for MesenMXM and for the N8 Pro, Hover Boots, Bad Apple, House of Truth (N8,
  N8 Pro, PowerPak). The N8 zips carry the FPGA configurations: `mxm.rbf` (two builds),
  `BAD_APPLE.RBF`, `220.RBF` (two), and the PowerPak's `MAPDC.MAP`.
- The developer, on Discord (relayed by the owner): MXM-1 is still alpha; the MesenMXM and N8
  builds differ (GDS was not working on the N8 when v3.2 shipped, so the Mesen build bakes more
  into CHR-ROM; silhouette sprites and IRQ-free mid-frame palette swaps exist on the N8 only).

## Dumps

| File | Is | State |
|---|---|---|
| m800_6A927AE7 | Former Dawn v3.2 for MesenMXM (index label "v4.8" was wrong) | reaches the game |
| m800_54EF47AC | Former Dawn v3.2 for the N8 Pro | loads its world from the SD card and plays |
| m800_9EE84603 | the MesenMXM build with one CHR byte changed | as 6A927AE7 |
| m801_AE6DD191 | Hover Boots demo | plays (title, flight over the map) |
| m128_227DDDF2 | Bad Apple (N8 Pro) | the video streams from the SD card (PCM to check by ear) |
| HoT_SNS_n8_pro.nes | House of Truth 220.1, nesgoemu's target | the house draws; frame blending is the display's |
| m220_FE2118E1 | EZNSF "What A Terrible" [b1], an iNES 220 that is not an MXM at all | out of scope |

## Steps

1. [x] Port 800/801 (`cartridges/mappers/mxm.rs`, feature `board-mxm`, an `IrqBoard` arm beside the
   Rainbow's). Mapper 800 is the MXM-1 when the NES 2.0 header declares >= 256 KiB of WorkRAM and
   four-screen VRAM, the FlameCyclone multicart otherwise.
2. [x] The N8 world transfer ("GDS"), below: the EverDrive hands an armed F_FRD to the board.
3. [x] Trace the registers each dump uses against nesgoemu's map (below): over 3000 frames the three 800/801 demos read no register the port leaves unanswered, and write none it ignores but `$5120-$5125`.
4. [x] 128 (Bad Apple, `mxm128.rs`) and 220.1 (`mxm0.rs`), both ported from nesgoemu.
5. [ ] Savestates, run-ahead, tests, perf (callgrind, clean builds), FIDELITY-LEADS entries.

## The N8 build's world transfer (from its code, bank `$1FE` at `$C000`)

```
$5097 = 1                      ; transfer on
$5098, $5099, $509A, $509B = 00 00 40 40
loop: $5095 = 1                ; arm one block
      FIFO: 2B D4 CA 35 00 10 00 00   ; F_FRD, 4 KiB
      wait until $5096 == 0    ; busy flag
      $5098 != 0 -> error screen
$5096 == 0, then $5097 = 0
```

nesgoemu's 128 has the same shape ($5097 enable, $5095 mode, $5096 status, the read diverted from
the CPU FIFO into the board's memory). Where the 800's blocks land is open: the world files are
in the MesenMXM build's 19 MiB CHR-ROM, but not as one contiguous copy (4 KiB blocks of
`jekus_house_bedroom.chr` match at `$10E000`, `$110000`, `$152000`...). The working guess is the
N8's upper 4 MiB of CHR memory (`$40_0000`), the `40` of `$509A`/`$509B`.

The N8 build also writes `$5121`, `$5123`, `$5125` thousands of times; nesgoemu has nothing at
`$51xx` but `$5116` (scanline). Next: what they are.

## Register audit (dynamic, 3000 frames each, 2026-12-15)

Unanswered reads: none, on the MesenMXM and N8 builds of Former Dawn and on Hover Boots. Ignored
writes: only `$5120`/`$5122`/`$5124` (once each) and then `$5121` x1024, `$5123` x4096, `$5125`
x4096: an address set once per port and a table uploaded through it, at boot. That is the expansion
audio's (one routine, bank 508), emulated since, see below. Savestates round-trip on all five demos
(240 frames identical after a load).

## Perf (callgrind, clean builds from `git archive`, 300 frames, 2026-12-15)

`feat/everdrive` 289b323d against `feat/mxm` 8dfbe212, the PR-1 set: every ROM within
-0.0006 % and +0.0011 % (m0), under the +0.02 % a board may cost. MMC5 0.0000 %, smb3 +0.0001 %,
mm2 -0.0005 %.

## Collisions (2026-12-15)

`mxm_tests.rs` checks each release's header against the other users of its number: 800 against
the FlameCyclone multicart of the cartridge database (`64201CFC`, no PRG-RAM), 128 against an old
iNES 128 (T-262, now 265), 220.1 against the N8 build (MX13), an iNES 220 and a 220.0. Real dumps:
Gyruss `D0FD4140` (an iNES 220 header) still goes to 302 through the database and plays. Counts:
nes20db has one 800 (FlameCyclone), no 128/220/801; G:\ever has 1 x 128, 3 x 220, 3 x 800, 1 x 801.

## Expansion audio (2026-12-15)

`mxm_audio.rs`, reverse-engineered from MesenMXM (`MXM1ExpansionAudio` in the Former Dawn v3.2
`MesenCore.dll`, read with Ghidra; no code copied, the behaviour rewritten). Register map in the
module's own note. `$4200-$42FF` and `$5120-$5125` go to the chip; it runs on every CPU cycle and
outputs at 44 100 Hz. Checks:

- Former Dawn (MesenMXM and N8 builds): 30 s from power-on, the chip's part alone (the difference
  with a run where it is muted) is tonal (spectral flatness 0.15, harmonics at 37, 74, 148,
  223 Hz), RMS 1 097 against the APU's 802, no clipped sample in the mix.
- Savestate: pixels and audio identical over 240 frames after a load, Former Dawn and Hover Boots.
- Hover Boots writes the init sequence (`$42FF=$83`, `$42FE=$70`) but no note in 30 s of
  scripted Start presses: unverified (MX17).
- Unit tests: register map, voice step and loop, output formula, delay settling, state round trip.

Leads MX14-MX17 (interpolation phases against the blog's 2048-entry table, delay addressing,
level, region). The blog ("Expansion Evolution") confirms 8 voices of 8-bit PCM (4 SFX, 4 music),
44.1 kHz at most, windowed sinc and two echo buffers.

## Tile capture (lot WAG-FORMERDAWN, 2026-12-31)

- `substitutes_background_tiles` is now true on the MXM-1 (mapper 800, not 801) whenever its
  metatile or descriptor mode is armed, for every mapper-800 game, not only Former Dawn: the tile
  capture (widescreen margins, 3D tiles) then asks the board for each tile's eight rows
  (`captured_background_rows`), one record per palette the rows use. The capture asks once per
  row (`gives_background_rows`, false with the remap or the read inhibit) before its column
  loop; the MMC5, 284 and 682 pay nothing more per tile.
- A tile past the two-screen plane (the widescreen's margins, `lap` != 0) is read with the
  nametable and descriptor windows extrapolated: `here + 2 * (other - here)`. That assumes Former
  Dawn's layout (the world in CHR-ROM a page a screen at a constant step, the two windows one
  screen apart); another game with windows laid out otherwise gets wrong margins there (its
  on-screen tiles are unaffected). Metatile mode gives blank rows past the plane.
