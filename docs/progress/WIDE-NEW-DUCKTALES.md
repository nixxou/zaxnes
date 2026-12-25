# DuckTales — a new widescreen pack (lot WIDE-PARITY, new game)

Branch `feat/wn-ducktales` (worktree `C:/zaxbuild/wt-wn-ducktales`, from dev). Pack sources in
`zaxnes_zxpksources/ducktaleswide` (private repository, committed by the coordinator). First ROM:
**DuckTales (USA)**, mapper 2 (UNROM, 8 x 16 KiB PRG, CHR-RAM), vertical mirroring, data CRC-32
`EFB09075`. Other builds at the very end (owner rule: one ROM first).

## Step 1 — the disassembly (done)

`ducktaleswide/disasm`: the owner's byte-identical disassembly (from
`G:/LB/FakeCatalog/nes/ducktales-disasm`, 2026-12-24) with `SOURCE.txt`; `tools/check_disasm.py`
runs its `build.py` (the disassembler and rebuild check) in a temporary copy and checks it writes
the committed listings: `REBUILD: OK (byte-identical)`. Its HANDOFF.md is a first map; several of
its guesses are wrong (below), the findings here are from the code and traces.

## What the game does (read in the disassembly, checked with probes)

- **Camera:** `$F3:$F2` (screen of the grid row, pixel); `$2D` the grid index of the screen at the
  camera, `$F1` the grid row, `$F6` the level, `$F7` its tileset bank. The NMI writes `$FD/$FC`
  (0, the status bar at the top) then waits for sprite 0 and writes `$F2/$F0` and `$2000` with
  `$F3 & 1` (or `$2006` `$EE:$ED` during a vertical transition, `$E9` set): the playfield split.
- **Level layout:** a grid of screens per level (`$CE57,X` rows, `$CE61,X` width, pointer
  `$CF7F/$CF89,X`), `$FF` no screen. Screen `s` is 72 bytes at `$8000 + 72 s` of bank 4: 64 bytes
  of 32 x 32 metatiles (row first, 8 x 8), then 8 bytes of one bit per metatile (row byte, bit
  `$80 >> column`) choosing the second page of definitions. A 32 x 32 metatile is 4 bytes at
  `$B300 + $400 page + 4 m` of the tileset bank `$F7` (16 x 16 tiles, row first); a 16 x 16 tile
  `t` is CHR tiles `$BB00/$BC00/$BD00/$BE00 + t` (top left, top right, bottom left, bottom right),
  sub-palette `$BF00 + t` bits 0-1, collision bits 4-5. Checked: the decoded screen equals the
  nametables (rows 6-29; rows 0-5 of nametable 0 hold the status bar).
- **Columns:** the game draws 128 pixels ahead; the collision map `$0580` holds the two screens
  of the nametable ring (64 metatiles each).
- **Vertical moves** are transitions (`$C976`, `$E9` set): the camera scrolls a screen in a loop.
- **Objects:** 16 slots, slot 0 Scrooge; `$0700` flags (bit 7 active, bit 5 world object, bit 4
  hidden), `$0600` flags (bit 7 on the screen this frame, bit 6 facing), `$0710` kind,
  `$0720/$0730` x, `$0670` x fraction, `$0640` y (a screen y: no vertical camera), `$0650` the
  screen x for the sprites, `$07F0` the level list entry. AI loop: bank 6 `$8000` (slots 1-15, by
  kind); drawing and off-screen cull: bank 5 `$8000`/`$80BE` (an object more than 64 pixels off
  the screen is removed, one within 64 hidden and flagged off the screen); the sprite loop
  `$81DD`-`$8239` (8-bit x, 64 sprites).
- **Spawning:** bank 6 `$AEA0`: the level's list (per grid row, sorted by x) spawns an entry when
  it enters `[camera, camera + 255]` (`$AEA5`); `$B0AB` the edge spawner (one at a time, `$4F`):
  made at camera + 248 or camera + 8.
- **Distances:** player/object and object/object tests take the low byte of a 16-bit difference
  (`$D23E`, `$D2AD`, `$F383`, `$F3EC`, `$F460`, bank 6 `$80FB`): aliases past 256 pixels.

## Step 2 — the widescreen (done)

- Margin decoder `wide_decode/ducktales.rs`: the grid row's screens either side, nothing past the
  row's ends (black, the backdrop); the status bar's rows go on with its blank tile; during a
  vertical transition each row takes the grid row (played or a neighbour) whose layout it shows.
  Checked on the five lands (Amazon, Transylvania, Himalayas, Moon; African Mines needs the key).
- Hack pack (`ducktaleswide/src/wide.s`, `tools/build.py`), code in the zone fantôme at `$2000`
  (widescreen MMC5, extension at `$3000`), about 1.6 KiB:
  - cull (bank 5 `$80C5`): objects kept and drawn within `[-M, 256 + M)`, removed 64 pixels past
    the margins; the sprite loop (bank 5 `$81DD`) rewritten: 16-bit x, high bytes and flags, the
    second sprite page when the 64 are full; the frame's sprite clear (`$DBC7`, `$DB57`) makes the
    extension's settings and clears the pages;
  - spawn window (bank 6 `$AEA5`) widened by M; the edge spawner (`$B14F`) at the wide edges;
  - terrain (`$D3B5`): a point off the original screen read from the level's layout (banks 4 and
    `$F7`), the game's map holding only the two screens of the ring; the rebuilt map equals
    `$0580` on the ring's screens (64/64);
  - distances in 16 bits, saturated (`$F7DA`, `$D23E`, `$D2AD`, `$F460`, `$F383`, `$F3EC`,
    bank 6 `$80FB`).
- Vertical scrolling: the game has transitions only (a screen scrolled in a loop, `$C976`); the
  margins follow the rows (above); no vertical margin (left empty).

## Step 3 — the common options (done)

Bits as the Mega Man packs: 0 `margin_enemies`, 1 `invincible` (component: `$EB22` the hit point
loss left out), 2 `no_slowdown`, 3 `smooth_scroll` (component: `$DC26`, camera `$F3:$F2`,
Scrooge's fraction `$0670`; probe: steady 1.5 px steps), 5 `margin_freeze` (enemies only: contact
flags `$07D0` bits 4-6; wake on the original screen or when hit), 6 `margin_freeze_tint`,
7 `scrooge_attacks_4_3` (kind `$09`, the blocks his cane sends flying; probe: a gorilla at x 475
hit at margin 248 with it off, never with it on), 8 `margin_edge_spawns` (probe: the gorilla at
376 at margin 128), 9 `margin_reserve` (bank 6 `$AF61`: an entry in a margin waits for two free
slots, the scan stopping at it; one reaching the screen takes the farthest slot behind; probe:
3000 frames, entries lost 0 at margins 0 / 96 / 248, 22 at 248 without it). Defaults = the common
ones. `level_select`: none (the game's own land select).

## Step 4 — catalogue, pack, doc

- Catalogue: `DUCKTALES_USA` (`ducktales-usa-widescreen.zxpk`), `DUCKTALES_OPTIONS`, idle loop
  `$FF38`-`$FF4D` (the task scheduler's wait). Hack doc `rust/docs/hacks/ducktales/WIDESCREEN-HACK.md`
  (from `ducktaleswide/tools/doc_body.md`, `tools/make_doc.py`).
- Portable states survey (`ZAXNES_PACK_ROMS`): loads both ways, the idle loop reached.

## Step 5 — other builds

Hackset archive `DuckTales.7z` (metadata `DuckTales.json`): 30 dumps.
- **DuckTales (Europe) [!]** `D029F841`, PAL: same code but five fixed-bank places (the gameplay
  loop's calls and the hurt call 20 bytes earlier), same level data: its own pack (PAL) and an NTSC
  twin, the same decoder.
- **Wanpaku Duck Yume Bouken (Japan) [!!]** `DCB7C0A1`: the same engine, its fixed bank's code
  moved (15577 bytes) and its own screens: its own pack (`-D JAPAN`: `$C274`, `$FFD4`, `$F706`;
  `JAPAN_PLACES` in `tools/build.py`, each place found by the bytes around it) and the decoder with
  its grid tables at `$CE95`/`$CE9F`/`$CFBD`/`$CFC7` (`ducktales::JAPAN`). Checked as the USA's.
- The USA translations, the control fix hack and DuckTales (World) (The Disney Afternoon
  Collection, `45C33A1B`, 31 bytes of bank 5): every hook and check of the USA pack matches.
- All checked with probes (`ducktaleswide/probes/zz_dt_probe.rs`, `probe_builds`): each takes its
  pack, objects in the margins (33-47 sprites at once), margins decoded; Europe and Japan also
  invincibility, smooth scrolling and the attacks' option; portable states survey on the three packs.
- Not tried: the two USA betas, the Japanese beta, the other ROM hacks of the archive.

Packs (pack CRC): `ducktales-usa-widescreen.zxpk` `C0B6CF61`, `ducktales-europe-widescreen.zxpk`
`B67D24F6`, `ducktales-europe-ntsc-widescreen.zxpk` `0BA6ECD8`, `ducktales-japan-widescreen.zxpk`
`8A7BE909`.
