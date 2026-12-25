# Lot WIDE-NEW: Shatterhand (USA) widescreen (new game)

Branch `feat/wn-shatterhand` (worktree `C:/zaxbuild/wt-wn-shatterhand`, from dev). Pack sources in
`zaxnes_zxpksources/shatterhandwide` (not committed there: the coordinator commits). One ROM first:
Shatterhand (USA), data CRC-32 `AA20F73D` (whole file `80B3FFAF`), MMC3, 128 KiB PRG + 128 KiB
CHR. The other builds (Europe, Japan's Tokkyuu Shirei Solbrain) at the end.

## Steps

- [x] 1. Disassembly: the owner's (`G:/LB/FakeCatalog/nes/shatterhand-disasm`, read only) copied
      to `shatterhandwide/disasm` with `SOURCE.txt`; `disasm/assemble.py` assembles its listings
      with ca65/ld65 (WSL) and compares each bank with the ROM: byte-identical. Caution: the
      owner's files show every switchable bank at `$8000`; the game maps the odd banks at `$A000`
      (bank n at `$8000`, n + 1 at `$A000`), so an odd bank's `L_8xxx` runs at `$Axxx`. A second,
      linear listing at the runtime addresses (`tools/disasm.py`, realigned on the addresses a probe
      saw executed, `probes/traced.txt`) is in `disasm/linear`. The HANDOFF's section 3 (spawn
      interpreter in bank 0, records at `$03D0`) is the sound driver, not the enemies.
- [x] 2a. Margin decoder (`wide_decode/shatterhand.rs`, for the unpatched ROM too): the stage map
      (`$1E` screens 16 a row, `$14` 8 x 8 blocks of 32 px, `$12` 4 metatiles, `$10` 4 tiles,
      `$16` attribute: palette in bits 6-7, bit 5 + flag `$0540` a swapped metatile `$18`), banks
      `$C4D6 + $55`. Nametables: a ring of 64 x 30 tiles (world tile row mod 30). Checked: 768/768
      tiles of the screen match at stage 1; margins cut at the camera bounds `$38`-`$3B`.
- [x] 2b. Pack (`shatterhandwide`, `tools/build.py --pack`, code in the zone fantôme, widescreen
      MMC5): every sprite routine widened to a signed 16-bit x with its high byte (pair `$E2BA`,
      single `$E772`, metasprite loops `$F1F7`/`$F209`); the object window (`$C9E6`) kept 64 px
      past the wide view; the stage's enemy list (bank 9 `$AE8B` cell test moved by M, `$AE30`
      the neighbouring screens' groups read too: without them an entry of the next screen was never
      made at M = 248, a tower the player must break, stuck behind it); the player's shots (bank 13
      `$B5AE`); wrapping objects (bank 3 `$A19A`). M = 0: 600 frames from a plain state, RAM + OAM
      the original's every frame (a build without overclock).
- [x] 3. Options (Mega Man's bits): 0 `margin_enemies`, 1 `invincible` (bank 8 `$83B0` `SBC $9D` ->
      `SBC #0`), 2 `no_slowdown`, 3 `smooth_scroll` (component, `$FE79`), 5 `margin_freeze`, 6
      `margin_freeze_tint`, 7 `shatterhand_attacks_4_3`, 8 `margin_edge_spawns`; defaults = the
      common ones. No reserve/slotless (an asleep object is the game's own in its slot).
- [x] 4. Catalogue `SHATTERHAND_USA`, `patches/shatterhand-usa-widescreen.zxpk`, hack doc
      `docs/hacks/shatterhand/WIDESCREEN-HACK.md` (from `tools/doc_body.md`, `tools/make_doc.py`).
- [x] 5. Other builds (Hackset, `[!]`/`[!!]` dumps): Europe (PAL, `348D3FF1`,
      `shatterhand-europe-widescreen.zxpk`, a PAL pack) and Tokkyuu Shirei Solbrain (Japan,
      `B70129F4`, `solbrain-japan-widescreen.zxpk`): the same code, -D EUROPE / -D JAPAN, places
      found by signature (`tools/relocate.py`, ROM-address operands masked), checked against the
      USA code at build time (but the Japanese bank switch `$C92C` and OAM reset `$C72D`, their
      own code). The decoder per build (stage bank table `$C4D6` / `$C4D8` / `$C965`). Checked:
      both boot to stage 1 with margins and objects in the margins; M = 0 parity (no-overclock
      build) 600 frames from a plain state, RAM + OAM identical; portable states survey: no load
      refused, pictures identical (Japan at 900: 28 frames later, the margins' enemies). The USA
      translations of the Hackset (Spanish, Arabic) take the USA pack by its signatures and play;
      the USA beta (`15A1CBB0`, other code) takes none: not adapted.

Packs (pack CRC-32): USA `CF4B86C2`, Europe `D7C137E8`, Japan `7224B185`.

Checks done: M = 0 RAM + OAM parity (USA, Europe, Japan); stage 1 at margins 128 / 200 / 248,
objects asleep and awake, through to the vertical shaft; the second stage reached from the stage
select; invincible (life `$05C5` stays 8 over 4000 frames, 8 -> 5 without); smooth scrolling
(`picture_camera()` the drawn camera, steady 1.375 px steps walking); `cargo test -p zax-nes`
green (whole suite, after the three builds); zax-app `packs_follow_the_common_defaults` green
(`--features bundled`, the demo files copied from another worktree, ignored by git).

Open: the satellite robot (summoned in a probe by `$05C4 = $15`, a combination of three letters)
is a `$0700` object drawn beside the player; shots of the `$0700` table leaving the screen and the
wrapping objects (bank 3 `$A19A`) not met in the probes' play: checked by code only; bank 13 `$A792` (an object pinned to a screen edge) keeps the
original edge; the stage select / cut scenes keep the nametables' margins; owner test in the app.

## The game (study)

- Coordinates are 12.4 fixed point everywhere: camera `$31:$30` (x), `$33:$32` (y); player
  `$81:$80`, `$83:$82`; objects `$B0,X:$A0,X` and `$D0,X:$C0,X`, 12 slots (0-11), `$0600,X`
  non-zero in use (bit 6: never removed, bits 0-5 its spawn entry), `$0650` behaviour, `$0660`/`$0670` its
  picture, `$0680` facing, `$06E0` age.
- Object loop `$C97C` (fixed): per slot, `$C9A3` places it (`$5C`-`$5F` = position minus the camera
  in 12.4) and removes it outside a 12 x 12 grid of 64-pixel cells around the camera (table
  `$CA19`: kept from -64 to +320 px across and down, the cell code returned), `$CA85` draws it
  (metasprite `$F16C`), then its behaviour (bank 2 `$8004` = `$81A9`: dispatch on `$0650`, hit tests
  `$C02A`/`$C02D`).
- Spawning (bank 9 `$AE1D`, at each new strip of background drawn, `$05EC`): the strip's group of
  entries (x, y in 12.4), each made when `$8059` (bank 8) puts it in the 64-pixel band around the
  screen (codes 1 left, 2 right/bottom, 3 top; table `$8072`) and its side flag allows; `$0560` the
  entries' live flags.
- Sprites: every sprite goes through `$E281` (a pair from 12.4, `$E2B9` from pixels) or the
  metasprite routines (`$F16C` from 12.4, `$F18E` from pixels; per-sprite clipping `$F20F` forward,
  `$F30E` backward; `$F413` unclipped), the OAM order rotating every frame (`$6B`).
- Frame wait `$FF79`-`$FF7E` (`LDA $0F / CMP #$FF / BEQ`).
