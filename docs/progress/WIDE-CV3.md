# Castlevania III (USA) widescreen

Owner request (2026-12-26): Castlevania III and Zelda 1 from the GitHub disassemblies, Castlevania III
first. Disassemblies downloaded with the owner's OK into `G:/3DSen/ext-disasm` (cyneprepou4uk's
NES-Games-Disassembly, aldonunez's zelda1-disassembly; their executables never run), the
Castlevania III ones copied into `zaxnes_zxpksources/cv3wide/disasm` (cyneprepou4uk, vinheim3, Trax).
ROM: the Hackset's `Castlevania III-DC [USA][!!].nes` (SHA-1 F91281D5..., the disassembly's).

## Done

- `c17a874d` margin decoder `wide_decode/castlevania3.rs`: the room's map from the RAM pointers
  `$50`/`$5D`/`$5F` in the room group's 16 KiB (table `$C94B`, 4 special rooms), camera `$57:$56`,
  map row 0 = nametable row 4, rooms that scroll down left empty. Checked on all 140 rooms through
  the game's debug menu (script 7: `$18` = 7, `$19` = 0, then `$32`-`$34`, Start).
- `591aa397` / packs `cf1ccbf` catalogue entry `CASTLEVANIA3_USA` (data CRC `ED2465BE`), pack
  `cv3wide` (MMC5 places in 8 KiB banks converted to the pack's 16 KiB ones), aids invincible
  (bank `$1C` `$8263`), no_slowdown, smooth_scroll (`$E098`), level_select (Select on the title opens
  the debug menu).
- `dce3db3e` / packs `4d6bfe7` margin_enemies: the game already keeps a 9th bit of x (bit 0 of
  `$0470`); the removal band of the other page widened to [MO, 256 − MO), MO = min(M + 48, 120),
  the sprites' build draws those objects in the margins with SPRHI. Same enemy counts on and off
  in 6 rooms.

## Not done

- No margin_edge_spawns: the generators are per page and each kind places its objects itself.
- Off parity frame by frame not possible: the random value `$1F` runs in the idle loop.
- Akumajou Densetsu (Japan, VRC6) and other builds: at the end (one ROM first).

## Test tools (C:/zaxbuild/tmp-widenew)

`cv3_build.sh`, `cv3shot.sh` (title route), `cv3room.sh` (G S R OPTS: one room via the debug menu),
`cv3survey.py` + `cv3sheets.py` (all rooms), `cv3count.py` / `cv3birth.py` (enemies made), the probe
`zz_new.rs` gained POKE (one-shot writes), FM2 (movie input; the walkthrough movies desync) and
RAMFILL.

## Other builds (2026-12-26)

- World, USA Virtual Console: the USA pack. Europe and its VC: castlevania3-europe-widescreen.zxpk
  (PAL; fixed bank moved: camera copy $E0A9, sound $E273 called at $E0B1, title $E3E3, idle $E058;
  bank 9 band +8). 164e2ea1.
- Akumajou Densetsu (VRC6): akumajou-densetsu-widescreen.zxpk (ddc3f0dc, packs 7713836). Same
  rooms and engine; places in JAPAN_PLACES (band bank $16 $8203, sprites bank $1A -9, damage
  $1C:$8259), zero page via -D JAPAN (group $34-$36, lives $37, map $4D, camera $53-$55, copy
  $6C, blocks $5A/$5C, kind $65), group table holds VRC6 16 KiB banks. Decoder statics USA/JAPAN.
- Checked: Europe and Japan room 2-1-0 margins + margin enemies, level select (script 7), invincible
  (USA/Europe life $3C kept $40; Japan $4A kept $40).
