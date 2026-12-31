# Castlevania III: Dracula's Curse (USA): the widescreen hack

This document describes completely the modification of *Castlevania III: Dracula's Curse (USA)*
that Zaxnes ships as a built-in hack pack. The appendices hold the new code and the build script,
which writes every hook after checking the bytes it replaces.

Studied from the disassemblies in `cv3wide/disasm` (`SOURCE.txt`): cyneprepou4uk's, which rebuilds
the ROM byte for byte and names most of the RAM, and vinheim3's, which names the room data and
reads the room maps (`tools/genTilemap.py`).

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Castlevania III - Dracula's Curse (USA)*, MMC5, 256 KiB PRG, 128 KiB CHR-ROM |
| Source data (iNES header excluded) | CRC-32 `ED2465BE` (file SHA-1 `F91281D5D9CC26BCF6FB4DE2F5BE086BC633D49B`) |
| Packs | `castlevania3-widescreen.zxpk` (NTSC), `castlevania3-europe-widescreen.zxpk` (PAL), `akumajou-densetsu-widescreen.zxpk` (*Akumajou Densetsu*, Japan, VRC6, NTSC); format 2 |
| Other builds | World `3095A71C` and the USA's Virtual Console release `E7015A29` (the USA pack: the same code where the hack hooks and checks it); Europe `671F23A8` and its Virtual Console release `04C2DC72` (the Europe pack); *Akumajou Densetsu* (Japan) `E349AF38` (its own pack) |
| Changes | new code in the zone fantôme (`$2000`, widescreen MMC5: the extension's registers and RAM at `$3000`-`$3FFF`), hooks in the fixed bank (`$1F`, at `$E000`) and in banks `$09`, `$1A` and `$1C`; nothing in the game's free space, the ROM keeps its size |

## 2. The game

- MMC5 in PRG mode 2: 16 KiB at `$8000`, 8 KiB at `$C000` (bank `$1E` there in play) and the
  fixed 8 KiB bank `$1F` at `$E000`. The places below are written as an 8 KiB bank and a CPU
  address.
- The game runs all of its frame in the NMI (`$E053`): the OAM's DMA, the PPU buffer, the
  scanline IRQ under the status bar (`$E103`), the scroll and the CHR banks, the camera's copy
  for the frame (`$E098`: `$6F`/`$70` from `$56`/`$57`), the sound (`$E0A0`, `JSR $E24E`), the
  buttons (`$E27A`, pressed `$F8`, held `$FA`), the main script (`$E37B`, `$18`: 0 the title, 4
  the game, 7 the debug menu), the sprites (bank `$1A`, `$8001`). The main loop (`$E047`) only
  stirs the random value `$1F`.
- A room is a group, a section and a room (`$32`, `$33`, `$34`). Its map is a byte (its screens
  less one, `$71`) and 6 rows of 8 blocks of 32 x 32 pixels a screen (8 a screen in a room that
  scrolls down, `$68` bit 7); the game keeps its address in `$50` (16 KiB at `$8000`), its
  blocks' tiles in `$5D` (16 bytes a block) and their attributes in `$5F` (one byte a block). The
  16 KiB is the room group's, from the fixed bank's table `$C94B` (four rooms of groups `$0D` and
  `$0E` are read in another group's, `$C900`).
- The camera across is `$57:$56` (its fraction `$58`). The game draws each 32-pixel column as
  it scrolls, keeping in the ring of two nametables the blocks from 64 pixels left of the screen
  to 16 right of it at least (`$59`, `$5A`, `$CFCB`). The map's first block row is nametable row
  4; the status bar is rows 0-5, the playfield from row 6.
- The damage a hit deals is `$8263` of bank `$1C` (`$3C` the life; Z set: still alive). Pits
  and crushers kill through `$8398` and `$83F4`.
- The objects are parallel arrays by slot (28, 0 the player): `$0438` the x, `$041C` the y,
  `$054E` the kind, `$0400` the picture (0: none), `$0470` the flags: bit 0 the x's other page
  (in a room that scrolls down, the y's), bit 3 hidden, bit 7 not drawn. The x is 9 bits: each
  move (bank `$0B` `$8001`) and the scroll's shift (bank 9 `$B906`) carry into bit 0.
- Each frame an object on the other page (or hidden) is marked not drawn (bank 9 `$B73E`); one
  of kinds `$90` up is then removed, one of kinds `$40`-`$76` as a table says (`$B806`): at once,
  or once its x is in [`$31`, `$D0`) (`$B7AD`; kind `$59`: [`$41`, `$C0`)). The game keeps such
  objects within 48 pixels of the screen's edges. Not drawn, they touch nothing.
- The sprites' build (bank `$1A` `$8001`) skips an object without a picture or not drawn; a
  sprite's x is the object's plus a signed offset (`$F8` less it for an object facing right),
  hidden (y `$F4`) when the sum leaves the screen.
- The enemies come from 6 generators (`$07C2`, their x `$07DA`, its page `$07E0`) the game
  loads 64 pixels at a time as the camera goes; a generator makes its objects only on the
  screen's page, each kind where its script puts them, and is dropped on the other page
  (`$8401`).
- The game holds a debug menu (script 7, `$E543`) that no button reaches: it sets the room
  group, section, room and character, and starts there.

- **The European build** (PAL) has the same code but for its fixed bank and bank 9: its NMI adds a
  PAL step, so the frame's camera copy is `$E0A9`, the sound `JSR $E273` at `$E0B1`, the title's wait
  `$E3E3`, the main loop `$E058`; bank 9's band is 8 bytes on (`$B7F6`). `tools/build.py` takes these places
  for it (`EUROPE_PLACES`) and the code the sound's address (`-D EUROPE`).
- **Akumajou Densetsu** (Japan) is the same engine on VRC6 (16 KiB at `$8000`, 8 KiB at `$C000`, the last
  8 KiB fixed), with the same rooms at the same places of the same PRG banks. Its fixed bank's code
  moved (the camera copy `$E0B1`, the sound `JSR $E238` at `$E0B9`, the title's wait `$E39F`, the main
  loop `$E04B`), the band is in bank `$16` (`$8203`), the sprites' build 9 bytes back in bank `$1A` and the
  damage 10 back (bank `$1C` `$8259`); part of its zero page moved: the room group, section and room
  `$34`-`$36`, the lives `$37`, the map `$4D`, the camera `$53`-`$55` and its copy `$6C`, the blocks `$5A`/`$5C`,
  the room's kind `$65`. The group table at `$C94B` holds the VRC6 16 KiB bank. `tools/build.py` takes
  its places (`JAPAN_PLACES`), `src/wide.s` its zero page (`-D JAPAN`), the decoder its RAM (`JAPAN`).

## 3. The hack

| Place | The game's | The hack's |
|---|---|---|
| `$E0A0` (`JSR $E24E`) | the NMI's sound | `wide_nmi`: the frame's settings (the margin, up to 248; the extents; the objects' margin and band; the CPU time of `no_slowdown`), then the sound |

The margins are the margin decoder's (Zaxnes, `wide_decode/castlevania3.rs`): for each row of
the playfield, the tiles of the room's map at the margins' places, from the blocks and their
attributes the game keeps the addresses of. A column the nametables still hold for its place, as
the game drew it, is taken from them (the game redraws blocks: broken walls, crumbling floors):
a column 48 pixels left of the screen to 8 right of it, 16 of whose 22 playfield rows show the
map. The two columns at each edge are left to the map: the game draws its new columns there over
a few pictures, and a column it has not drawn yet still holds the one 256 pixels away, whose rows
of plain sky match the map's (with 8 rows asked, the owner's movie mv11 showed the old trees
under the new sky for three pictures as the camera went left past `$0100`). A
row whose centre does not show what the map gives (the title, a transition) keeps the
nametables; past the room's ends the margins are empty. The PPU's x on the plane of two
nametables is the camera plus a multiple of 256: a room can start on the second nametable
(Akumajou Densetsu 1-3, camera + 256), so the map's columns are found from the camera on a ring of
256 (on one of 512 that was a tie, resolved 256 pixels off: the check failed and the margins fell
back to the nametables, old or repeated, from one picture to the next). In a room (main script `$18` 4, or 5
while Trevor dies) the status bar's margins and those of a room that scrolls down (a screen wide)
are empty too, on every row: the nametables would repeat the bar and the screen there.

### The objects

| Place | The game's | The hack's |
|---|---|---|
| bank 9 `$B7EE` (`LDA $0438,X` / `CMP #$D0` / `BCS` / `CMP #$31`) | an object on the other page removed in [`$31`, `$D0`) | `wide_band`: with `margin_enemies` the band [MO, 256 − MO) |
| bank `$1A` `$800A` (`LDA #$00` / `STA $05`) | the sprites' build: its start | `wide_draw_start`: the sprites' high bytes of the last frame cleared |
| bank `$1A` `$8026` (`LDA $0470,X` / `BMI`) | an object not drawn skipped | `wide_vis`: also one not drawn only for being on the other page (bits 7 and 0 set, bit 3 clear), its x's high byte kept (`$FF` from x `$80`: the left margin; else 1: the right one) |
| bank `$1A` `$80CE` and `$812A` (the x's sum and `STA $0203,X`, facing left and right) | a sprite's x, hidden off the screen | `wide_sxl`, `wide_sxr`: the sum on 16 bits; on the screen as the game's, in a margin its high byte given (`$3100`), past the wide view hidden |

With `margin_enemies` an object on the other page is kept within MO = M + 48 pixels of an edge
(the game: 48), at most 120 (the 9 bits hold the screen and 2 x 128: a band of 16 pixels is kept
for the removal), and drawn in the margin it is in; it moves, acts and is removed as the game has
it, its behaviour the game's. Still not drawn for the game, it touches nothing until it is back
on the screen. In a room that scrolls down bit 0 is the page down: there the objects stay the
game's.

### The edge spawns

| Place | The game's | The hack's |
|---|---|---|
| bank `$14` `$85F6`, `$866C`, `$8696`, `$86DF` (`LDA tbl_85E4,Y`), `$883F`, `$88A7`, `$89A6`, `$8A4E` (`LDA tbl_8882,Y`), `$8900` (`LDA tbl_891D,Y`) | a spawner's x at a screen's edge (8 or 248) | `wide_edge_85e4`, `_8882`, `_891d`: the same value and flags, the edge's x noted |
| bank `$14` `$8E05` (`LDA $00` / `STA $0438,X` in `sub_8DFF`) | the made object's x | `wide_spawn`: with `margin_edge_spawns`, an object made at the noted edge's x moved E pixels out, on the other page (bit 0 of `$0470,X`) |

The enemies come from the 6 spawners; a spawner makes its objects only while on the screen's
page. Most place them at the spawner's own place; those that send an enemy in from a side of the
screen (the zombies of the towns, the bats, the fish, the ravens of the forest) take its x from
three tables of two edges, x 8 and 248, then make it with `sub_8DFF`. With `margin_edge_spawns`
(default on, needing `margin_enemies`) such an enemy is made E pixels farther out, E = M at most
72, on the other page: the game keeps it there (its band, above), the margins show it, and it
comes in as from the screen's edge, touching nothing until it is on the screen. 72 keeps the 56
pixels the game leaves an object past the edge before its band (`MO` 120 less 48). The game
removes some kinds at once on the other page (`tbl_B806` 0: `$40`-`$48`, `$4B`, `$51`; `$90`
up): three of them are the edge spawners' own, the zombie (`$48`), the Medusa head (`$4B`) and the
bat (`$51`). With `margin_enemies` those three get the band instead (bank 9 `$B7B9`, in place of
`LDA tbl_B806,Y`: `wide_kind_band` answers 2), so they are pushed out and kept in the margins as
the others are; `$40`-`$47` and the candles stay the game's, at its edges.

The ground: the game keeps the room's ground in RAM (`$06E0`, 12 columns of 32 pixels by 12 rows
of 16 lines, from 64 + (camera & 31) left of the screen, so 288 is always in it) and finds it
for an object by adding its 8-bit x to the camera (fixed bank `sub_FCED`, `$FD02`): an object on
the other page found the ground 256 pixels off, and a zombie pushed 72 pixels out, past the
ground the game keeps, fell (the player's movie, room 1-3). With `margin_enemies`:

- `wide_terrain` (at `$FD02`, in place of `LDA $56` / `CLC` / `ADC $10` / `STA $13` / `LDA $57`
  / `ADC #$00`) takes the x on 9 bits for an object on the other page (the one being run, `$6C`,
  or during the spawners' turn the one just made), up to 288 on the right and from -32 on the
  left; past that, the ground at that limit. Only for the objects' entry of the look-up
  (`sub_0x03FC26`, `$FC16`, noted by `wide_tile`), never for the player's (`sub_0x03FCED`,
  `$FCE8`, `wide_tile_player`): during the player's own look-ups `$6C` is another object's
  index, and a margin object's there made the player find no ground and fall to his death (the
  player's fourth movie, frame 140; with this, he walks on as in the game);
- a zombie (`$48`) is pushed at most 40 pixels (to 288 or -32), then back 8 pixels at a time
  until `wide_ground` finds ground under it (`$B0`, or the step at `$A4` its spawner tests), at
  the game's edge if none.

Checked on the player's movie of room 1-3 (`$030F`): no zombie falls in the margins any more (two
fell at x 289 before); the ones that fall on the screen fall there with every option off too
(the movie's inputs, frames 820-840).

An object on the other page faced away from the player: the AI's turn to the player (bank `$16`
`sub_8230`) compares the 8-bit x's, and the game turns it round after only in `sub_8243`; the
other handlers calling `sub_8230` (the Medusa head's among them) do not. With
`margin_enemies` the turn is made in `sub_8230` itself (`wide_facing`, a JMP at `$8230`) and
`sub_8243`'s own left out (`wide_facing_page` at `$8246`), and the aim at the player (bank `$12`
handler 41, `JSR $FF30`, an angle from the 8-bit x's) is taken from the screen's edge the object
is past (`wide_aim`): a Medusa head sent 72 pixels out flies in, it went away before. An enemy
in a margin now faces the player as a wider screen would show it, so it can shoot at him from
there (room 7-0-0: 15 objects of kind `$42` made instead of 10). Akumajou Densetsu numbers every kind from `$40` up `$10`
lower (its removal tests `$30`-`$66`, its candles `$80` up): its build of the hack takes the same
kinds less `$10` (`KIND_SHIFT`).

### The spawners in the wide view (margin_freeze off)

| Place | The game's | The hack's |
|---|---|---|
| bank `$14`: `$86C9`, `$8A63`, `$8AB5`, `$8AC5`, `$8AF5`, `$8B1C`, `$8B32`, `$8B53`, `$8B67`, `$8BB1`, `$8C02`, `$8C18`, `$8C57`, `$8C84`, `$8CBB`, `$8D6A`, `$8D73`, `$8D7B`, `$8D83`, `$8D8B`, `$8D99`, `$8DCB` (`LDA $07E0,X` before `BNE` or `BEQ`) | a script makes nothing while its spawner is off the screen's page | `wide_page`: from a margin too |
| bank `$14` `$8E1A` (`SEC` / `LDA $07DA,X`, `sub_8E1A`) | the spawner's distance to the player, 8-bit | `wide_spawner_distance`: on 9 bits from a margin |
| bank `$14` `$8E05` (`wide_spawn`, above) | the made object's x | on the other page when made from a margin |

Without the previews (`margin_freeze` off, the player's choice), an enemy of a spawner with a
place of its own was made when its spawner reached the screen's page: at x 255, popping in at the
4:3 edge (the player's movie of room 1-3: a flea man and a bone pillar). With `margin_enemies`
and `margin_freeze` off, outside a room that scrolls down, a spawner on the other page inside the
wide view and the objects' band (its x's low byte below M and MO on the right, from 256 - M and
256 - MO on the left) reads as on the screen's page: its script makes its enemy there, awake, at
its place in the margin (on the other page, as its spawner), as a wider screen would. With
`margin_reserve` such a spawn waits until two enemy slots are free. The bosses' tests (`$8CD9`,
`$8EF4`, `$9002`, `$90A9`, `$90E6`, `$9153`: slot 1 and `$07F3`) and the loader's (`$83E3`,
`$83F7`, `$8401`) stay the game's. Akumajou Densetsu has the same tests but `$8AC5`'s (bank `$14`
`$86AA` to `$8D42`, its distance `$8D91`, its spawner index `$69`).

Checked (USA, the player's movie of room 1-3, options `$030F`): the flea man made at x 288 (frame
85, at 255 on frame 118 before), the bone pillar at 264 (frame 432, at 255 on frame 459 before).
Made in 1500 frames walking right, `margin_freeze` off against every option off: the same in
rooms 0-0-0, 3-1-0, 6-0-1, 4-0-0, 5-0-0; 2-1-0 8 owls for 6 and 8-1-0 12 of kind `$4A` for 8
(spawners that make again once theirs is gone start earlier); `margin_freeze` on: unchanged.

The 6 spawners hold 384 pixels of the room around the screen; a margin of 128 shows 512. With
`margin_freeze` off, the columns of the margins no slot holds get extra spawners (up to 4, kept
in the hack's RAM, `wide_vspawners`): a column's spawner is made from its template as `sub_80FC`
makes it (script, x, y, its two settings, its delay) once its place is in a margin, and a slot's
is kept as it is when the game reloads that slot while its place is still in a margin (the
column left behind). Each frame each one runs through the game's own code on a slot lent for
the turn (slot 5: its 7 bytes put aside and given back; the script `sub_8505` unless `$B2`, the
move `sub_83CD`), so its enemy is made in the margin as soon as its place shows, as a loaded
spawner's is (wide_page). When the game loads its column, the slot takes the extra spawner's
bytes in place of its fresh copy (`wide_load_after`, bank `$14` `$817E`): no second enemy. Out
of the margins it is dropped, its object's bit 2 cleared as the game does a slot's; a room's
start clears them all (`$81F8`). The edge scripts and the kinds outside the enemies' are left
out (as the previews). Checked: the player's first movie, the flea man made in the right margin
from its start (x 363 on frame 10, drawn, jumping in from frame 50; was 288 on frame 85), the
bone pillar made at 375 at frame 102 (was 264 at frame 432); room 4-0-0, its second pillar made at 375 and once (walking right
then left, no copy made when its column loads); rooms 2-1-0, 7-0-0, 8-1-0: more enemies of the
spawners that make again (theirs started in the margins). Loading the columns 64 pixels further
the way the camera goes was tried first and left out: the column behind is then dropped early.
With `margin_freeze` on, the spawners past the loaded ones are previews (below).

The player's sixth movie (USA, `$030F`), fixed:

- the bone-throwing skeleton (`$4D`) turns round itself on the other page after `sub_8230`
  (bank `$16` `$9379`, `EOR #$01` on its facing): with `wide_facing` already turning it, it
  faced away and threw its bones away from the player. `wide_skeleton_face` leaves its own turn
  out with `margin_enemies`; it now faces the player from the margin (facing 1 from 289);
- a boss's fight: the game's spawners around its arena are on the other page and make nothing,
  but `wide_page` and the extra spawners made their zombies and kind `$4B` in the margins through
  the 1-4 boss's fight (none in the game, checked from the same state with every option off).
  While a game slot holds a boss script (05-07, 1B-26, 43) past its first step
  (`wide_boss_on`), neither makes anything in the margins. The boss itself appears as in the
  game (`$07F3` set at the same frame with every option off, before the camera stops);
- a Medusa head drawn from a sprite set not loaded: the extra spawners were kept through a
  restart at the room's start (same room numbers, `sub_8369` not called on that way), and one put
  a generator of the room's end back at its start. They are now cleared when the room's numbers
  change or the camera moves more than 16 pixels at once (`wide_vs_room`), and a slot's spawner
  is kept as one only for an enemy script (not the edges');
- the ground past the one the game keeps: the objects' probe relative to an object (fixed bank
  `sub_0x03FC2E`, already on 9 bits for an object on the other page) took an x from `$21` up as
  the left margin's (the game's 48 pixels), so a skeleton at 289-321 found the ground 512 pixels
  off (`wide_probe_side`, `$FC39`: below `$80` the right margin with `margin_enemies`). Past 288
  and before -32 the ground is read from the room's map (`wide_probe` at `$FC79`, `wide_terrain`
  for the other entry): the block of the map, its tile row 2 x (row & 1), its first or third
  tile, through the game's own `sub_D3B9`, in the room's bank (`sub_C905`, the bank in use kept in
  `$21` given back). Checked against the ground the game keeps on the movie's frames: 240 of 240
  cells the same at a room's start. The skeleton now lands at its ledge's height; once standing
  it slides on in some of its states without looking for ground (as in the game, where it would
  be out of the screen by then), so it can still stand past a ledge's end in the margin.

The player's seventh movie (the second skeleton of room 1-2: throwing with no bone, backing
away as the player came, a jump back and then frozen), fixed:

- frozen: the removal's code (bank 9 `$B7C2`) turns an object's AI off (bit 6) on the other
  page past 32 pixels from the screen. With `margin_enemies` and `margin_freeze` off it stays on
  within the objects' band (`wide_wake`); with `margin_freeze` on the game's 32 pixels stay (the
  enemies asleep in the margins);
- backing away: on the other page the skeleton reads its 8-bit distance the other way (bank
  `$16` `$9369`: near for far), now that `wide_object_distance` gives the 9-bit one it backed
  away from a far player; with `margin_enemies` it takes the screen's path (`wide_skeleton_page`);
- no bone: the bone (`$43`), like every kind the game removes at once on the other page
  (`tbl_B806` 0: $40-$48, $4B, $51), gets the band with `margin_enemies` (`wide_kind_band`).

Checked on the movie: the skeleton made at 288 walks in, facing the player, and throws its bones
from frame 111 (x 250, 214, 162...); the game's (every option off) is made at 255 on frame 258.

### The asleep enemies (previews) and the slot kept

| Place | The game's | The hack's |
|---|---|---|
| bank `$14` `$80FC` (`LDY $76` / `LDX tbl_840C,Y` in `sub_80FC`) | a spawner slot loaded with a room column | `wide_load`: the column noted for that slot (`$3240` + slot) |
| `$FE8B` (`JSR $84EA`) | the spawners' turn, after the objects' loop | `wide_spawners`: the game's spawners, then the previews listed |
| bank `$1A` `$8041` (`LDX $04` / `LDY $07`) | the sprites' build, before the unused sprites are hidden | `wide_previews`: each preview drawn through the game's own picture routine (`sub_8079`) on an empty slot lent for the call |
| bank 9 `$B7EE` (the band, above) | | with `margin_reserve`, an object past the game's 48 pixels is kept only while an enemy slot (1-12) is free |

The 6 spawners hold one column of 64 pixels each (`tbl_840C`: the column mod 6), from 64 pixels
left of the screen to 64 right of it ([-64 - k, 320 - k), k the camera's pixel in its column;
the room's data two bytes a column at `$98`, the template `tbl_A03F`: script, x, y). The game puts
column c at 64 c - 64 less the camera from the screen's left (`sub_0x028057` loads column
camera / 64 at `$1C0` - k, `sub_80FC` the next one at 256 or -64 once k is 0). The column's
second byte is its candle (`tbl_A644`: kind, -, x, y), made with the column in the object slot
`$0D` + its spawner slot, unless broken (a bit a column at `$F0`, `sub_843C`): a column not loaded
yet has no candle, though its place can be well inside a margin (the right one reaches 384,
loading stops at 320 - k). In a room across, a spawner on the other page stays loaded, and its
script makes nothing there (its test of `$07E0`).

With `margin_freeze` (default off) each such spawner inside a margin, and the room's columns no
slot holds within reach of the margins (d = -2, -1, 5, 6, 7 from the camera's column, read from
the room's data as `sub_80FC` reads it, the quest's rule for D0-FF included), is shown as the
enemy its script makes (`tbl_92DA`), still, at its place: a picture only, no object, no slot. The
same columns' candles are shown as well, whatever `margin_freeze` (needing `margin_enemies` only):
a candle is still and does nothing, so showing it ahead changes nothing but the picture, which is
the game's own (never grey). A preview's place is the column's plus its x, kept when it is in a
margin's reach: [256, 384) on the right, its x's low byte below `$80`, [-128, 0) on the left,
from `$80` (the other page's byte, as a spawner there holds it). A look (picture, sprite set,
palette, facing) is the first the game drew of that kind in this stage (kept at `$3400`, `$3500`,
`$3600`, `$3800` by kind, learned again at each stage); a kind not met yet in the stage has no
preview. With `margin_freeze_tint` (default off) the enemies' pictures are grey. When the spawner
reaches the screen's page its script runs as in the game and makes the real enemy, and a column
loaded makes its candle: the play is the game's. Scripts that send their enemy from a screen's
edge (01, 03, 04, 0C, 12, 2B, 3A, 3B) have no place of their own and no preview
(`margin_edge_spawns` has them).

Checked (room 2-1, margin 128, walking right 1300 frames): owls (kind `$5F`) shown ahead in both
margins, grey with the tint (the preview's pixels only differ); with `margin_freeze` on and off
the CPU RAM is the same at frame 400 but for the random value `$1F` and the stack (the main loop
stirs `$1F` while the NMI runs, so any hook's cycles change it, as in Castlevania II), everything
after following from it. Europe (fixed bank `$FEA9`) and Akumajou Densetsu (bank `$14` `$8106`,
its tables `$91EC`, `$9F6E`, `$8410`, `$A56B`, zero page `$73`, `$95`; `$1A` `$8038`, `$8070`)
checked the same.

Checked again after the places were found 64 pixels off (the previews of the columns were drawn
64 pixels right of where the game makes them, and a place from 384 on read as the left margin):
room 2-1 (USA, margin 128, walking right) an owl shown from x 378, sliding to 257, made at 255
the next frames; a candle shown from 378 to 290, made at 287. Akumajou Densetsu stage 1-1 with
`margin_freeze` off (the options of the player's movie, `$030D`): the brazier shown from x 382,
126 frames ahead, sliding to 258, made at 255; a wall candle shown from x 330, made at 263; the
picture with every option off differs only by those candles.

## 4. Options and aids

| Bit | Key | Label | Default | Places |
|---|---|---|---|---|
| 0 | `margin_enemies` | Enemies in the margins / Ennemis dans les marges | on | the objects on the other page kept within M + 48 pixels (120 at most) and drawn in the margins (bank 9 `$B7EE`, bank `$1A` `$800A`, `$8026`, `$80CE`, `$812A`) |
| 1 | `invincible` | Invincible | off | bank `$1C` `$8263` (`LDA $054E` becomes `LDA #$00` / `RTS`): a hit deals no damage; its knockback, the pits and the crushers stay the game's |
| 2 | `no_slowdown` | No slowdown / Sans ralentissements | on | `$5006` = 255 in `wide_nmi`: nearly a frame more of CPU time |
| 3 | `smooth_scroll` | Smooth scrolling (from game RAM) | off | `$E0B1` (`LDA #$00` / `JSR $ED14`, the NMI's last call; Europe `$E0D6`, Japan `$E0CA`): `wide_smooth`, the camera `$57:$56` and its fraction `$58` reported once the main script has moved it for the next picture (at the NMI's copy, `$E098`, it was one picture late: the PPU's scroll of the frame is written before); in a room that scrolls down the same bytes are the camera down, 240 lines a screen (`$CA62`), reported down as `$57` x 240 + `$56` (the core smooths across only: no shift there, where reporting them across shook the picture by half a pixel, the fraction going `$80`, `$00`) |
| 4 | `level_select` | Level select (title: Select, room menu) | off | `$E3BE` (`LDA $F8` / `AND #$30`): `wide_title`; on the title Select, which there does what Start does, opens the game's debug menu (A and B change the number, Select moves, Start plays), the lives set to 2 as a new game sets them |
| 8 | `margin_edge_spawns` | Enemy generators pushed to the widescreen edge / Générateurs d'ennemis repoussés au bord de l'écran élargi | on | the enemies the spawners send in at the screen's edges sent from E pixels farther (bank `$14`, nine table reads and `$8E05`); needs `margin_enemies` |
| 5 | `margin_freeze` | Enemies asleep in the margins (spawners shown ahead) / Ennemis figés dans les marges (générateurs montrés en avance) | off | the spawners in the margins and the room's columns past the loaded ones shown as still pictures of their enemy, no slot (section 3); the candles of those columns are shown with `margin_enemies` alone; off, the spawners in the wide view make their enemies there, awake, the margins' columns no slot holds included (extra spawners, section 3) |
| 6 | `margin_freeze_tint` | Asleep enemies in grey / Ennemis figés en gris | off | those pictures in grey |
| 9 | `margin_reserve` | The margins' enemies never take the last free slot / Les ennemis des marges ne prennent jamais la dernière case libre | on | an object past the game's 48 pixels kept only while an enemy slot is free |

Not offered for this game, with the reason:

- `<hero>_attacks_4_3`: the game keeps every object past the edge out of its collisions (bit 7,
  not drawn), the player's whip and sub-weapons included; reaching the margins would need the
  collision tests run on those objects with their 9-bit x, a test the game does not make. Left to
  4:3, as the original.
- `margin_freeze_slotless`: the asleep enemies are pictures, never in a slot; there is no slotted sleeper to choose instead.

With every option off or a margin of 0 the game is the original: `wide_nmi` only sets the
extension's registers before the game's sound, and the objects' hooks compute what the game
does (the band [`$31`, `$D0`), the skip, the sprites' x).

## 5. Checks

- Every room of the game (140, through the debug menu, walking right then left, M = 128): the
  margins show the room's map, end at its ends, and are empty in the rooms that scroll down; with
  `margin_enemies`, no stray sprite.
- The objects (M = 128): an enemy kept and drawn into the left margin up to 100 pixels out (the
  forest's ravens, room 2-1-0), the candles and braziers in both margins.
- Smooth scrolling: stage 1 walking right, 1200 frames: on the 512 frames the camera moved, the
  camera reported is the playfield's scroll the PPU drew (0 pixels off; one picture late before
  the fix, at `$E098`). Akumajou Densetsu room 1-2 (scrolls down), the player's movie: no shift
  across reported there any more (it shook the picture); stage 1-1 across still smoothed.
- The player's movies of Akumajou Densetsu (three, notes and drawings): the brazier that popped
  in at the right edge of the 4:3 picture is shown ahead (above); room 1-2 (scrolls down): the
  margins and those of the status bar empty, where they repeated the screen and the bar.
- Two more: a Medusa head made at the screen's edge (`$3B` there) is made at x 320 and flies in
  (it faced right and left at 375 with the first fix, the turn above); room 1-3 entered at
  camera 15 on the second nametable: the margins the map's every picture (empty left of the
  room), where they changed from one picture to the next.
- Made as many (margin 128, walking right, 1500 frames, kinds `$40`-`$8F`): rooms 2-1-0, 0-0-0,
  3-1-0, 6-0-1, 4-0-0, 5-0-0 the same with `margin_enemies` on and off; 7-0-0 five more of kind
  `$42` (enemies in the margins facing the player); 8-1-0 more of kind `$68` (39 against 16; 64
  before the turn's fix), a lead left open.
- The edge spawns (M = 128, every group, sections 0-2, walking right then left, 1500 frames
  each): pushed in 18 of 90 runs (groups 5, 6, 8, 9, A, C, E; up to 26 in room 8-1-0); room
  8-1-0: a fish of kind `$4A` made 64 pixels into the left margin and flying in, drawn there;
  the counts of the edge kinds equal with and without the option (above).
- Made as many: the enemies made walking right, left and right again in 6 rooms (2-1-0, 0-0-0,
  3-1-0, 6-0-1, 7-0-0, 4-0-0), the same counts by kind with `margin_enemies` on and off (11, 0,
  4, 14, 43, 36).
- The European build: room 2-1-0 through the debug menu with `margin_enemies` (the margins and a
  raven drawn in the left margin), the room menu from the title with `level_select` (as the USA's).
- Akumajou Densetsu: room 2-1-0 through the debug menu (``-``), the margins and the ravens drawn in
  the left margin; the room menu from the title; invincible: the life stays `` (`` without).
- Invincible (USA, Europe): the same walk in room 2-1-0, the life `` stays `` (``, `` without).
- The aids: the room menu from the title (Select), then the room chosen; the smooth scrolling's
  report read in the code.
- Off: the RAM is not compared frame by frame against the base pack, the random value `$1F`
  being stirred by the main loop while it waits for the NMI (each cycle the hooks add moves it);
  without a margin the hooks' paths are the game's instructions.

### A. `src/wide.s`

```asm
; Castlevania III: Dracula's Curse (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates and the extension's RAM). Its registers and RAM are at
; $3000-$3FFF. Talks to the Zaxnes widescreen extension (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The game (MMC5, PRG mode 2: 16 KiB at $8000, 8 KiB at $C000 and $E000, the last fixed) runs
; all of its frame in the NMI; its main loop only stirs the random value ($E047). The margins are
; the margin decoder's (wide_decode/castlevania3.rs: the room's map the game keeps in RAM); a
; room that scrolls down shows none.

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: margin the host offers on each side
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_LEFT       = EXT + $004    ; W: background extents
WIDE_RIGHT      = EXT + $005
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
OPT_ENEMIES     = $01           ; margin_enemies
OPT_NO_SLOWDOWN = $04           ; no_slowdown
OPT_FREEZE      = $20           ; margin_freeze: the previews of the spawners in the margins
OPT_TINT        = $40           ; margin_freeze_tint: the previews in grey
WIDE_OPTIONS_HI = EXT + $01D    ; R: the options' bits 8-15
OPT2_EDGE       = $01           ; (bit 8) margin_edge_spawns
OPT2_RESERVE    = $02           ; (bit 9) margin_reserve: the margins never take the last slot
WIDE_SPRHI      = EXT + $100    ; W: + 4 n: high byte of the x of sprite n; + 4 n + 1 its flags
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

; The hack's RAM (the extension's, $3200 up).
WV_M            = EXT + $200    ; the margin in use
WV_MO           = EXT + $201    ; the objects' margin: kept within it past an edge (0: the game's)
WV_FLO          = EXT + $202    ; the other page's band an object is removed in [FLO, FHI)
WV_FHI          = EXT + $203
WV_LOL          = EXT + $204    ; 256 - M: a sprite left of the screen is shown from it
WV_BASEH        = EXT + $205    ; the high byte of the x of the object being drawn
WV_DIRTY        = EXT + $206    ; a sprite's high byte was set (cleared at the next draw)
WV_T            = EXT + $207    ; a sprite's x, low byte
WV_H            = EXT + $208    ; its high byte
WV_EDGE         = EXT + $209    ; the edge spawns' push E (0: the game's edges)
WV_EDGEP        = EXT + $20A    ; non-zero: an edge spawner just read its edge's x
WV_EDGEX        = EXT + $20B    ; that x ($08 the left edge, $F8 the right one)
WV_PUSHES       = EXT + $20C    ; the edge spawns pushed out so far (a count for the checks)
WV_TINT         = EXT + $20D    ; the flags of the sprites being drawn in a margin (bit 0: grey)
WV_STAGE        = EXT + $20E    ; the stage the kinds' cache was filled in ($FF: none yet)
WV_PVN          = EXT + $20F    ; the previews listed this frame
WV_SAVE0        = EXT + $210    ; zero page $00/$01 kept while the previews are listed
WV_SAVE1        = EXT + $211
WV_PVI          = EXT + $212    ; the preview being drawn
WV_SLOT         = EXT + $213    ; the empty slot it is drawn through
WV_KTYPE        = EXT + $214    ; that slot's own type and facing, given back after
WV_KFACE        = EXT + $215
WV_PCOL         = EXT + $216    ; the room data's index of the column a preview is read from
PV_TX           = EXT + $217    ; the preview being listed: its x's low byte,
PV_TY           = EXT + $218    ;   its y,
PV_TS           = EXT + $219    ;   its spawner's script
PV_TI           = EXT + $21A    ; the spawner or column being looked at
PV_TH           = EXT + $21B    ; a column's place, high byte
PV_CAMCOL       = EXT + $21C    ; the camera's column of 64 pixels
PV_SLOTCOL      = EXT + $240    ; the column each spawner slot was last loaded with (6)
PV_DIDX         = EXT + $246    ; a column's index in the room's data (2 a column)
PV_PBL          = EXT + $247    ; a column's place 64 d - k, low byte
PV_PBH          = EXT + $248    ;   and high
WV_PVE          = EXT + $249    ; margin_freeze on: the spawners' previews too (candles: always)
WV_SMOOTH       = EXT + $24A    ; the smooth scrolling's own (NMI time): 16 x the camera's screen
WV_SPMARGIN     = EXT + $24B    ; the spawner (index + 1) told it is on the screen's page from a margin
WV_FREE         = EXT + $24C    ; enemy slots free (margin_reserve's count)
WV_INSPAWN      = EXT + $24F    ; non-zero during the spawners' turn
WV_LASTPAGE     = EXT + $250    ; the side of the object just made on the other page (1 right, $FF left, 0)
WV_GX           = EXT + $251    ; wide_ground's screen x, low
WV_GXH          = EXT + $252    ;   and high
WV_GLO          = EXT + $253    ; its room x, low
WV_GROW         = EXT + $254    ; its row
WV_GCOL         = EXT + $255    ; (4 x the column)
WV_GT           = EXT + $256    ; (scratch)
WV_PUSH         = EXT + $257    ; the edge push of this spawn
ZOMBIE_PUSH     = 40            ; the ground the game keeps: 288 at most, -32 at least
LEVEL_DATA      = $06E0         ; the ground the game keeps, 12 columns of 12 rows
PV_MAX          = 16            ; six spawners, five columns' spawner and candle (one list's worth)
PV_KIND         = EXT + $260    ; the previews: the kind each spawner or candle makes,
PV_X            = EXT + $270    ;   its x's low byte on the other page,
PV_H            = EXT + $280    ;   the margin (1 right, $FF left),
PV_Y            = EXT + $290    ;   its y
VS_MAX          = 4             ; the spawners past the game's 6 (margin_freeze off): the margins'
VS_COL          = EXT + $2A0    ;   columns no slot holds; each its column + 1 (0: none),
VS_ST           = EXT + $2A8    ;   its 7 bytes (8 a spawner; the 5th: the lent slot's own)
VS_SCRATCH      = 4 * 8
VS_I            = EXT + $2D0    ; the extra spawner being run
VS_CAPT         = EXT + $2D1    ; a slot's spawner kept as it is reloaded: its object + 1 (0 none)
VS_KEEP4        = EXT + $2D2    ;   that object's bit 2 of its flags (owned by its spawner)
VS_IO           = EXT + $2D3    ; VS_I x 8
WV_TOBJ         = EXT + $2D4    ; non-zero: the ground looked up is an object's (not the player's)
WV_BX           = EXT + $2D5    ; wide_boss_on's X kept
WV_VCAML        = EXT + $2D6    ; the camera and the room the extra spawners were last run in
WV_VCAMH        = EXT + $2D7
WV_VROOM        = EXT + $2D8    ;   (3: group, section, room)
WV_RXL          = EXT + $2DB    ; the room x of a ground looked up past the kept one,
WV_RXH          = EXT + $2DC
WV_MG           = EXT + $2DD    ;   its ground nibble from the map,
WV_MSIDE        = EXT + $2DE    ;   the kept ground's edge it is past ($20 or $E0),
WV_GS           = EXT + $2DF    ;   its screen
.ifdef JAPAN
PRG_SHADOW      = $23           ; the game's copy of its bank at $8000 (VRC6 $8000)
PRG_SELECT      = $E2D0         ; the bank at $8000 selected and noted (A)
ROOM_MAP        = $4D           ; the room's map and its blocks' tiles (CPU addresses at $8000)
ROOM_TILES      = $5A
CONVERT_TILE    = $D367         ; a tile's ground (A in, Y out)
GROUND_TAIL     = $FD0E         ; the ground look-up after its room x (STA $14 / TAY / ...)
.else
PRG_SHADOW      = $21           ; the game's copy of its MMC5 $5115
.ifdef EUROPE
PRG_SELECT      = $E30B
GROUND_TAIL     = $FD2B
.else
PRG_SELECT      = $E2E6         ; sub_E2E6: the bank at $8000 selected and noted (A)
GROUND_TAIL     = $FD0D         ; sub_FCED after its room x (STA $14 / TAY / ...)
.endif
ROOM_MAP        = $50           ; the room's map and its blocks' tiles (CPU addresses at $8000)
ROOM_TILES      = $5D
CONVERT_TILE    = $D3B9         ; sub_D3B9: a tile's ground (A in, Y out)
.endif
SELECT_ROOM_BANK = $C905        ; sub_C905: the room group's bank at $8000 (every build)
VS_LENT         = 5             ; the game's slot lent to an extra spawner for its turn
CACHE_ANIM      = EXT + $400    ; the kinds' cache, by kind: the first picture drawn of it
CACHE_TYPE      = EXT + $500    ;   (anim 0: not met yet), its sprite set,
CACHE_PAL       = EXT + $600    ;   its palette,
CACHE_FACE      = EXT + $800    ;   its facing
EDGE_CAP        = 72            ; E at most MO's cap (120) less the game's own slack of 48 pixels
SPAWN_X         = $00           ; the spawning object's x (sub_8DE7 and the edge tables)
SPAWN_ID        = $03           ; its kind
.ifdef JAPAN
EDGE_TBL_A      = $85DE         ; Akumajou Densetsu's three edge tables (bank $14)
EDGE_TBL_B      = $8863
EDGE_TBL_C      = $88F7
.else
EDGE_TBL_A      = $85E4         ; tbl_85E4, tbl_8882, tbl_891D (bank $14)
EDGE_TBL_B      = $8882
EDGE_TBL_C      = $891D
.endif
OBJ_MARGIN_CAP  = 120           ; 9 bits hold the screen and 2 x 128: a band of 16 pixels kept
OBJECT_LINES    = 8             ; the time the objects' extra code takes

.ifndef MAX_MARGIN
MAX_MARGIN      = 248
.endif
.ifndef OVERCLOCK_LINES
OVERCLOCK_LINES = 0
NO_SLOWDOWN_LINES = 255
.endif

; The game.
SCRIPT          = $18           ; the main script: 0 the title, 7 the debug menu
SUBSCRIPT       = $19
.ifdef JAPAN
; Akumajou Densetsu (VRC6): the same engine, part of its zero page moved.
LIVES           = $37
CAMERA_LOW      = $53
CAMERA_HIGH     = $54
CAMERA_FRACTION = $55
CAMERA_COPY     = $6C
ROOM_KIND       = $65
.else
LIVES           = $35
CAMERA_LOW      = $56           ; the camera in the room, $57 its screen
CAMERA_HIGH     = $57
CAMERA_FRACTION = $58
CAMERA_COPY     = $6F           ; the frame's copy of $56
ROOM_KIND       = $68           ; bit 7: the room scrolls down
.endif
OBJ_FLAGS       = $0470         ; bit 0: the x's other page; bit 7: not drawn; bit 3: hidden
OBJ_X           = $0438
OBJ_ID          = $054E         ; the object's kind (0: none)
OBJ_ANIM        = $0400         ; its picture (0: none)
OBJ_TYPE        = $048C         ; its sprite set
OBJ_FACE        = $04A8         ; its facing (0: right)
OBJ_PAL         = $0454         ; its palette (the sprites' build's $00)
ENEMY_LAST      = $0C           ; the enemies' slots, 1-12
SP_SCRIPT       = $07C2         ; the 6 spawners: their script (0: none),
SP_Y            = $07D4         ;   their y,
SP_X            = $07DA         ;   their x,
SP_PAGE         = $07E0         ;   bit 0 their x's other page
.ifdef JAPAN
SPAWNER_INDEX   = $69           ; the spawner or object being run (Akumajou Densetsu)
SP_HANDLER      = $8501         ; bank $14: a spawner's turn (its script), its move with the camera,
SP_MOVE         = $83D1         ;   the spawners cleared (a room's start)
SP_CLEAR        = $836D
.else
SPAWNER_INDEX   = $6C           ; the spawner or object being run (bank $14 LDX $6C)
SP_HANDLER      = $8505         ; bank $14 sub_8505: a spawner's turn (its script),
SP_MOVE         = $83CD         ;   sub_83CD: its move with the camera,
SP_CLEAR        = $8369         ;   sub_8369: the spawners cleared (a room's start)
SP_PAUSE        = $B2           ; the spawners' turn skipped while non-zero (bank $14 $84F3)
.endif
SP_ALL          = $07C2         ; the spawners' 7 arrays of 6, from SP_SCRIPT
QUEST           = $07F6         ; 0 the first quest
.ifdef JAPAN
SP_DATA         = $95           ; Akumajou Densetsu: its zero page and bank $14's tables moved
LOAD_COLUMN     = $73
BLK_HI          = $34
SLOT_OF_COLUMN  = $8410
SPAWNER_OBJ_ID  = $91EC
SPAWNER_TPL     = $9F6E
CANDLE_TPL      = $A56B
SPRITE_PICTURE  = $8070
KIND_SHIFT      = $10           ; its kinds are $10 below the other builds' (bank 9 $B7AD)
.else
SP_DATA         = $98           ; the room's spawner data, two bytes a column of 64 pixels
LOAD_COLUMN     = $76           ; the column a spawner slot is loaded with (sub_80FC)
BLK_HI          = $32           ; the room group (the stage)
SLOT_OF_COLUMN  = $840C         ; bank $14 tbl_840C: a column's spawner slot (mod 6)
SPAWNER_OBJ_ID  = $92DA         ; bank $14: the kind a spawner script makes
SPAWNER_TPL     = $A03F         ; bank $14: the spawner templates (script, x, y, ...)
CANDLE_TPL      = $A644         ; bank $14: the candle templates (kind, -, x, y)
SPRITE_PICTURE  = $8079         ; bank $1A: an object's sprites (X its slot, $00-$02 set)
KIND_SHIFT      = 0
.endif
ENEMY_KINDS     = $40 - KIND_SHIFT  ; the enemies' kinds [ENEMY_KINDS, CANDLE_KINDS)
CANDLE_KINDS    = $90 - KIND_SHIFT  ; the candles' from there (bank $14 $81D7)
STILL_KIND      = $56 - KIND_SHIFT  ; the bone pillar: its own look in a preview (margin_freeze)
STILL_ANIM      = $3E           ;   its picture, sprite set (as the game sets them), palette 0
STILL_TYPE      = $08
CANDLES_BROKEN  = $F0           ; a bit a column: its candle broken (bank $14 sub_843C)
SPRITES_LEFT    = $07           ; the sprites' build's count of sprites left
OAM_AT          = $04           ; its OAM offset
DRAW_X          = $02           ; the drawn object's x
SPRITE_DATA     = $0A           ; the drawn object's sprite list (a pointer)
OAM             = $0200
DRAW_INDEX      = $05           ; the object being drawn
PRESSED         = $F8           ; the buttons pressed this frame
HELD            = $FA           ; the buttons held
BTN_START       = $10
BTN_SELECT      = $20
.ifdef JAPAN
SOUND           = $E238         ; the NMI's sound update (Akumajou Densetsu's)
.elseif .defined(EUROPE)
SOUND           = $E273         ; the NMI's sound update (the European build's)
.else
SOUND           = $E24E         ; the NMI's sound update
.endif
.ifdef JAPAN
AIM             = $FF7A         ; the fixed bank's angle to $04/$05 (sub_0x03FF40)
KINDS_BAND      = $821B         ; bank 9 tbl_B806 (Akumajou Densetsu: bank $16): the removal's
.elseif .defined(EUROPE)        ;   kind of band (0: removed at once on the other page)
KINDS_BAND      = $B80E
.else
KINDS_BAND      = $B806
.endif
.ifdef EUROPE
AIM             = $FF4E
.elseif .not .defined(JAPAN)
AIM             = $FF30
.endif
PLAYER_X        = $0438         ; the player's x (object 0)
.ifdef JAPAN
BUFFER_BYTE     = $EC72         ; the NMI's last call (a byte to the PPU buffer)
.elseif .defined(EUROPE)
BUFFER_BYTE     = $ED3C
.else
BUFFER_BYTE     = $ED14
.endif

.segment "CODE"
.org $2000

; The NMI's sound ($E0A0, in place of JSR $E24E): the settings of the frame.
wide_nmi:
    LDA      WIDE_HOST
    CMP      #MAX_MARGIN
    BCC      @margin
    LDA      #MAX_MARGIN
@margin:
    AND      #$F8
    STA      WIDE_REQ
    STA      WV_M
    EOR      #$FF                   ; 256 - M (0 when M is 0: no margin)
    CLC
    ADC      #$01
    STA      WV_LOL
    LDA      #$FF
    STA      WIDE_LEFT
    STA      WIDE_RIGHT
    ; The objects' margin (margin_enemies): kept on the other page within MO = M + 48 pixels of
    ; an edge (the game: 48), at most 120; the band [MO, 256 - MO) removed.
    LDA      #$00
    STA      WV_MO
    STA      WV_EDGE
    STA      WV_EDGEP
    LDA      WV_M
    BEQ      @objects_set
    LDA      ROOM_KIND               ; a room that scrolls down: bit 0 is the page down
    BMI      @objects_set
    LDA      WIDE_OPTIONS
    AND      #OPT_ENEMIES
    BEQ      @objects_set
    LDA      WV_M
    CLC
    ADC      #48
    BCS      @cap
    CMP      #OBJ_MARGIN_CAP
    BCC      @mo
@cap:
    LDA      #OBJ_MARGIN_CAP
@mo:
    STA      WV_MO
    STA      WV_FLO
    EOR      #$FF
    CLC
    ADC      #$01
    STA      WV_FHI
    ; The edge spawns (margin_edge_spawns, needing the objects): a spawner that sends its
    ; enemies in from the screen's edge (x 8 or 248) sends them from E pixels farther, in the
    ; margin, E = M at most 72: the object keeps the 56 pixels the game leaves it before its band.
    LDA      WIDE_OPTIONS_HI
    AND      #OPT2_EDGE
    BEQ      @objects_set
    LDA      WV_M
    CMP      #EDGE_CAP
    BCC      @edge
    LDA      #EDGE_CAP
@edge:
    STA      WV_EDGE
@objects_set:
    LDA      WIDE_OPTIONS
    AND      #OPT_NO_SLOWDOWN
    BEQ      @normal
    LDA      #NO_SLOWDOWN_LINES
    BNE      @clock
@normal:
    LDA      #OVERCLOCK_LINES
    LDX      WV_MO
    BEQ      @clock
    CLC
    ADC      #OBJECT_LINES
@clock:
    STA      WIDE_OVERCLOCK
    JMP      SOUND

; Smooth scrolling (the component smooth_scroll): the NMI's last call, after the main script
; has moved the camera for the next picture ($E0B1, in place of LDA #$00 / JSR $ED14): the
; camera ($57:$56 and its fraction $58) reported, then the game's call. (Reported at the NMI's
; copy of the camera, $E098, it was one picture late: the PPU's scroll of this frame was written
; before that copy.) In a room that scrolls down ($68 bit 7) the same bytes are the camera down,
; 240 lines a screen (fixed bank $CA62: $F0 carries into $57): reported down, $57 x 240 + $56.
wide_smooth:
    LDA      ROOM_KIND
    BMI      @down
    LDA      CAMERA_LOW
    STA      REPORT + 1
    LDA      CAMERA_HIGH
    STA      REPORT + 2
    LDA      CAMERA_FRACTION
    STA      REPORT + 3
    LDA      #$03
    STA      REPORT
    LDA      #$00
    JMP      BUFFER_BYTE
@down:
    LDA      CAMERA_HIGH            ; 256 h - 16 h + the line
    ASL      A
    ASL      A
    ASL      A
    ASL      A
    STA      WV_SMOOTH
    LDA      CAMERA_LOW
    SEC
    SBC      WV_SMOOTH
    STA      REPORT + 4
    LDA      CAMERA_HIGH
    SBC      #$00
    STA      REPORT + 5
    LDA      CAMERA_FRACTION
    STA      REPORT + 6
    LDA      #$0C
    STA      REPORT
    LDA      #$00
    JMP      BUFFER_BYTE

; Level select (the component level_select): the title's wait for Start or Select ($E3BE, in
; place of LDA $F8 / AND #$30). Select, which there does what Start does, opens the game's own
; debug menu instead (script 7: the room group, section, room and character, A and B to change,
; Select to move, Start to play), the lives set as a new game sets them; Start is the title's.
wide_title:
    LDA      PRESSED
    AND      #BTN_SELECT
    BEQ      @title
    LDA      #$07
    STA      SCRIPT
    LDA      #$00
    STA      SUBSCRIPT
    LDA      #$02
    STA      LIVES
    LDA      #$00                   ; Z set: the title stays where it is this frame
    RTS
@title:
    LDA      PRESSED
    AND      #(BTN_START | BTN_SELECT)
    RTS

; The objects in the margins (margin_enemies). An object's x is 9 bits: $0438,X and bit 0 of
; its flags $0470,X, the other page (each move and the scroll's shift carry into it, bank $0B
; $8001, bank 9 $B906). The game marks an object on the other page not drawn (bit 7, bank 9
; $B73E) and removes those of kinds $40-$76 that have a page band once their x is in [$31,
; $D0) ($B7AD): it keeps them within 48 pixels of the screen's edges. Here the band is
; [MO, 256 - MO) and an object on the other page is drawn in the margin it is in (x from $80:
; the left one, high byte $FF; below: the right one, high byte 1).
;
; The removal's band (bank 9 $B7EE, in place of LDA $0438,X / CMP #$D0 / BCS / CMP #$31):
; carry set, the object is removed.
wide_band:
    LDA      WV_MO
    BEQ      @game
    LDA      OBJ_X,X
    CMP      WV_FHI
    BCS      @wide
    CMP      WV_FLO
    BCS      @remove                ; in the wide band: removed
@wide:
    ; Kept past the game's band (margin_reserve): only while an enemy slot is free, so that the
    ; margins never take the last one the game's own spawns need.
    LDA      WIDE_OPTIONS_HI
    AND      #OPT2_RESERVE
    BEQ      @keep
    LDY      #ENEMY_LAST
@free:
    LDA      OBJ_ID,Y
    BEQ      @keep
    DEY
    BNE      @free
    JMP      @game                  ; none free: the game's band
@remove:
    SEC
    RTS
@game:
    LDA      OBJ_X,X
    CMP      #$D0
    BCS      @keep
    CMP      #$31
    RTS
@keep:
    CLC
    RTS

; The removal's kind (bank 9 $B7B9, in place of LDA tbl_B806,Y; Y the kind less $40, A and Z
; read after): 0 an object removed at once on the other page, 1 or 2 a band. With margin_enemies
; the kinds the edge spawners send, the zombie ($48), the Medusa head ($4B) and the bat ($51),
; get the band (2) instead, kept in the margins as the others are; the rest stay the game's.
wide_kind_band:
    LDA      KINDS_BAND,Y
    BNE      @game
    LDA      WV_MO
    BEQ      @game
    LDA      #$02                   ; every kind the band keeps (the skeleton's bones, $43, thrown
@game:                              ;   from the margin, were removed at once: the sixth and
    RTS                             ;   seventh movies)

; The AI's turn to the player (bank $16 sub_8230, in place of LDA #$00 / LDY $0438,X: a JMP,
; the routine's own end left unused): facing right (0) when the object's x is below the
; player's, else left (1), from the 8-bit x's, so that an object on the other page (a margin)
; faces away. The game turns it round after in sub_8243 only, and only right while the player is
; on the screen's far side of the 8-bit x; with margin_enemies an object on the other page faces
; the screen here for every handler (left in the right margin, right in the left one: the Medusa
; heads sent from 72 pixels out fly in), and sub_8243's own turn is left out (below). A the
; facing, Y the object's x, as the game's.
wide_facing:
    LDA      OBJ_X,X
    CMP      PLAYER_X
    LDA      #$00
    BCC      @side
    LDA      #$01
@side:
    LDY      WV_MO
    BEQ      @store
    LDY      ROOM_KIND
    BMI      @store
    PHA
    LDA      OBJ_FLAGS,X
    LSR      A
    PLA
    BCC      @store                 ; on the screen's page: the compare holds
    LDA      #$01                   ; the right margin: the player is left of it
    LDY      OBJ_X,X
    BPL      @store
    LDA      #$00                   ; the left one: right of it
@store:
    STA      OBJ_FACE,X
    LDY      OBJ_X,X
    LDA      OBJ_FACE,X
    RTS
; sub_8243's turn round on the other page ($8246, in place of LDA $0470,X / AND #$01 before
; BEQ): with margin_enemies none (wide_facing made it).
; The bone-throwing skeleton's own turn on the other page (bank $16 $9379, in place of LDA
; $04A8,X / EOR #$01, after its JSR sub_8230): with margin_enemies sub_8230 has turned it
; already (wide_facing), so not twice (it faced away and threw its bones away from the player,
; the player's sixth movie).
; Its page test before (bank $16 $9369, in place of LDA $0470,X / AND #$01): on the other page
; the game turns it round and reads its 8-bit distance the other way (near for far). With
; margin_enemies the turn and the distance are the 9-bit ones already (wide_facing,
; wide_object_distance): the screen's path (the seventh movie: from the margin it backed away
; when the player came, its distance read the wrong way).
wide_skeleton_page:
    LDA      WV_MO
    BEQ      @game
    LDA      #$00
    RTS
@game:
    LDA      OBJ_FLAGS,X
    AND      #$01
    RTS

wide_skeleton_face:
    LDA      OBJ_FACE,X
    LDY      WV_MO
    BNE      @keep
    EOR      #$01
@keep:
    RTS

wide_facing_page:
    LDA      WV_MO
    BEQ      @game
    LDA      #$00
    RTS
@game:
    LDA      OBJ_FLAGS,X
    AND      #$01
    RTS
; The AI's aim at the player (bank $12 $9C6D, handler 41, in place of JSR $FF30: the angle from
; the object to $04/$05, from the 8-bit x's): with margin_enemies an object on the other page
; aims from the screen's edge it is past ($FF right, 0 left), its x given back after, so that a
; Medusa head sent from the margin flies in, not away.
wide_aim:
    LDA      WV_MO
    BEQ      @plain
    LDA      OBJ_FLAGS,X
    AND      #$01
    BEQ      @plain
    LDA      OBJ_X,X
    PHA
    BMI      @left
    LDA      #$FF
    BNE      @edge
@left:
    LDA      #$00
@edge:
    STA      OBJ_X,X
    JSR      AIM
    PLA
    STA      OBJ_X,X
    RTS
@plain:
    JMP      AIM
; The spawners in the wide view (bank $14: in place of LDA $07E0,X before a BNE or BEQ, a
; script's test that its spawner is on the screen's page; 0 there, else 1). With margin_enemies
; and margin_freeze off (the previews' place), outside a room that scrolls down, a spawner on the
; other page inside the wide view and the objects' band (x low byte below M and MO on the right,
; from 256 - M and 256 - MO on the left) reads as on the screen's page: its script makes its
; enemy there, awake, at its place in the margin (wide_spawn), as a wider screen would; with
; margin_reserve only while two enemy slots are free (one kept for the game's own). A Z.
wide_page:
    LDA      SP_PAGE,X
    BEQ      @done
    LDA      WV_MO
    BEQ      @off
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BNE      @off
    LDA      ROOM_KIND
    BMI      @off
    JSR      wide_boss_on
    BCS      @off
    LDA      SP_X,X
    BMI      @left
    CMP      WV_M
    BCS      @off
    CMP      WV_FLO
    BCS      @off
    BCC      @slots
@left:
    CMP      WV_LOL
    BCC      @off
    CMP      WV_FHI
    BCC      @off
@slots:
    LDA      WIDE_OPTIONS_HI
    AND      #OPT2_RESERVE
    BEQ      @in
    TYA
    PHA
    LDA      #$00
    STA      WV_FREE
    LDY      #ENEMY_LAST
@count:
    LDA      OBJ_ID,Y
    BNE      @taken
    INC      WV_FREE
@taken:
    DEY
    BNE      @count
    PLA
    TAY
    LDA      WV_FREE
    CMP      #$02
    BCC      @off
@in:
    TXA                             ; the spawner noted for wide_spawn
    CLC
    ADC      #$01
    STA      WV_SPMARGIN
    LDA      #$00
    RTS
@off:
    LDA      SP_PAGE,X
@done:
    RTS
; The spawner's distance to the player (bank $14 sub_8E1A, in place of SEC / LDA $07DA,X: a
; JMP): from the 8-bit x's, on the other page 256 off; with wide_page's conditions on 9 bits,
; at most 255.
wide_spawner_distance:
    LDA      SP_PAGE,X
    BEQ      @plain
    LDA      WV_MO
    BEQ      @plain
    LDA      ROOM_KIND
    BMI      @plain
    LDA      SP_X,X
    BMI      @left
    SEC                             ; the right margin: 256 + x - the player's
    SBC      PLAYER_X
    BCS      @far
    RTS
@left:
    LDA      PLAYER_X               ; the left one: the player's + 256 - x
    SEC
    SBC      SP_X,X
    BCS      @far
    RTS
@far:
    LDA      #$FF
    RTS
@plain:
    SEC
    LDA      SP_X,X
    SBC      PLAYER_X
    BCS      @abs
    EOR      #$FF
    ADC      #$01
@abs:
    RTS
; The AI's side of the player (bank $16 sub_9127 and sub_9134, in place of LDY #imm / LDA $0438:
; a JMP): Y 1 when the player is left of the object (sub_9127) or right of it (sub_9134), from
; the 8-bit x's, so that an object on the other page (a margin) went the wrong way (the mermen
; of room 8-1-0, made 72 pixels out, swam away). With margin_enemies such an object sees the
; player on the screen's side: left of it in the right margin, right of it in the left one. A the
; player's x, as the game's.
wide_side_left:
    JSR      wide_side
    BCS      @game
    TAY                             ; 1: the player left of it (the right margin)
    LDA      PLAYER_X
    CPY      #$00
    RTS
@game:
    LDY      #$01
    LDA      PLAYER_X
    CMP      OBJ_X,X
    BCC      @left
    LDY      #$00
@left:
    RTS
wide_side_right:
    JSR      wide_side
    BCS      @game
    EOR      #$01                   ; 1: the player right of it (the left margin)
    TAY
    LDA      PLAYER_X
    CPY      #$00
    RTS
@game:
    LDY      #$00
    LDA      PLAYER_X
    CMP      OBJ_X,X
    BCC      @right
    LDY      #$01
@right:
    RTS
; Carry clear and A 1 (right margin) or 0 (left): the object X is on the other page, with
; margin_enemies, in a room across.
wide_side:
    LDA      WV_MO
    BEQ      @no
    LDA      ROOM_KIND
    BMI      @no
    LDA      OBJ_FLAGS,X
    AND      #$01
    BEQ      @no
    LDA      OBJ_X,X
    BMI      @left
    LDA      #$01
    CLC
    RTS
@left:
    LDA      #$00
    CLC
    RTS
@no:
    SEC
    RTS
; The object's distance to the player across (bank $16 sub_80B3, in place of LDA $0438,X: a JMP
; to it, then sub_80B6): on 9 bits on the other page (at most 255), as for the spawners.
wide_object_distance:
    JSR      wide_side
    BCS      @game
    CMP      #$01
    BNE      @left
    LDA      OBJ_X,X                ; the right margin: 256 + x - the player's
    SEC
    SBC      PLAYER_X
    BCS      @far
    RTS
@left:
    LDA      PLAYER_X               ; the left one: the player's + 256 - x
    SEC
    SBC      OBJ_X,X
    BCS      @far
    RTS
@far:
    LDA      #$FF
    RTS
@game:
    LDA      OBJ_X,X
    SEC
    SBC      PLAYER_X
    BCS      @abs
    EOR      #$FF
    ADC      #$01
@abs:
    RTS
; The sprites' build's start (bank $1A $800A, in place of LDA #$00 / STA $05): the sprites'
; high bytes of the last frame cleared.
wide_draw_start:
    LDA      WV_DIRTY
    BEQ      @clean
    LDX      #$00
    TXA
@clear:
    STA      WIDE_SPRHI,X
    STA      WIDE_SPRHI + 1,X
    INX
    INX
    INX
    INX
    BNE      @clear
    STA      WV_DIRTY
@clean:
    LDA      #$00
    STA      DRAW_INDEX
    RTS

; An object drawn (bank $1A $8026, in place of LDA $0470,X before BMI): N set, it is not. Its
; x's high byte kept for its sprites.
wide_vis:
    LDA      #$00
    STA      WV_BASEH
    STA      WV_TINT
    ; The kinds' cache (margin_freeze's previews): the first picture of a kind, its sprite set,
    ; palette and facing, as the game draws it.
    LDY      OBJ_ID,X
    BEQ      @cached
    LDA      CACHE_ANIM,Y
    BNE      @cached
    LDA      OBJ_ANIM,X
    STA      CACHE_ANIM,Y
    LDA      OBJ_TYPE,X
    STA      CACHE_TYPE,Y
    LDA      OBJ_PAL,X
    STA      CACHE_PAL,Y
    LDA      OBJ_FACE,X
    STA      CACHE_FACE,Y
@cached:
    LDA      OBJ_FLAGS,X
    BPL      @drawn
    LDY      WV_MO
    BEQ      @drawn                  ; the game's: not drawn
    AND      #$09                   ; on the other page, not hidden for its own sake
    CMP      #$01
    BNE      @not
    LDA      OBJ_X,X
    BMI      @left
    LDA      #$01
    BNE      @base
@left:
    LDA      #$FF
@base:
    STA      WV_BASEH
    LDA      #$00                   ; N clear: drawn
@drawn:
    RTS
@not:
    LDA      #$80
    RTS

; A sprite's x, the object facing left (bank $1A $80CE, in place of LDA ($0A),Y / BMI / CLC /
; ADC $02 / BCS / STA $0203,X): the object's x plus the sprite's signed offset, on 16 bits.
wide_sxl:
    LDA      (SPRITE_DATA),Y
    JMP      wide_sx

; The same, the object facing right ($812A, in place of LDA #$F8 / SEC / SBC ($0A),Y / BMI /
; CLC / ADC $02 / BCS / STA $0203,X): the offset is $F8 less the sprite's.
wide_sxr:
    LDA      #$F8
    SEC
    SBC      (SPRITE_DATA),Y
wide_sx:
    BMI      @negative
    CLC
    ADC      DRAW_X
    STA      WV_T
    LDA      WV_BASEH
    ADC      #$00
    JMP      @place
@negative:
    CLC
    ADC      DRAW_X
    STA      WV_T
    LDA      WV_BASEH
    ADC      #$FF
@place:
    BEQ      @screen
    STA      WV_H                    ; (Y is the sprite list's index: kept)
    LDA      WV_M
    BEQ      @hide
    LDA      WV_H
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @hide
    LDA      WV_T                    ; the left margin: from 256 - M
    CMP      WV_LOL
    BCC      @hide
    LDA      #$FF
    BNE      @high
@right:
    LDA      WV_T                    ; the right margin: below M
    CMP      WV_M
    BCS      @hide
    LDA      #$01
@high:
    STA      WIDE_SPRHI,X
    LDA      WV_TINT
    STA      WIDE_SPRHI + 1,X
    LDA      #$01
    STA      WV_DIRTY
@screen:
    LDA      WV_T
    STA      OAM + 3,X
    RTS
@hide:
    LDA      #$F4
    STA      OAM,X
    RTS

; The edge spawns (margin_edge_spawns). The spawners of bank $14 that send an enemy in from an
; edge of the screen read its x from one of three tables of two edges, x 8 and 248 (tbl_85E4
; at $85F6, $866C, $8696, $86DF; tbl_8882 at $883F, $88A7, $89A6, $8A4E; tbl_891D at $8900),
; then make the object with sub_8DFF ($8E05: its x from $00, its kind from $03). The table's
; read (in place of LDA tbl,Y: the same value, its flags kept) notes the edge's x; the making
; then moves an object of that x E pixels out, on the other page (bit 0 of its flags), where
; the game keeps it and the margins show it, moving in as from the screen's edge. Kinds the game
; removes at once on the other page stay at the game's edge: $40-$48, $4B, $51 (tbl_B806 0) and
; $90 up.
wide_edge_85e4:
    LDA      #$01
    STA      WV_EDGEP
    LDA      EDGE_TBL_A,Y
    STA      WV_EDGEX
    RTS
wide_edge_8882:
    LDA      #$01
    STA      WV_EDGEP
    LDA      EDGE_TBL_B,Y
    STA      WV_EDGEX
    RTS
wide_edge_891d:
    LDA      #$01
    STA      WV_EDGEP
    LDA      EDGE_TBL_C,Y
    STA      WV_EDGEX
    RTS

; The object's making (sub_8DFF $8E05, in place of LDA $00 / STA $0438,X): its x, pushed out
; for an edge spawn.
wide_spawn:
    TYA                             ; (Y the caller's)
    PHA
    JSR      wide_spawn_x
    PLA
    TAY
    RTS
wide_spawn_x:
    LDA      SPAWN_X
    STA      OBJ_X,X
    LDA      #$00
    STA      WV_LASTPAGE
    ; Made by a spawner wide_page let run from a margin: on the other page, as the spawner, when
    ; its x is on the spawner's side.
    LDY      SPAWNER_INDEX
    INY
    CPY      WV_SPMARGIN
    BNE      @edge
    DEY
    LDA      SP_PAGE,Y
    BEQ      @edge
    LDA      SPAWN_X
    EOR      SP_X,Y
    BMI      @edge
    LDA      OBJ_FLAGS,X
    ORA      #$01
    STA      OBJ_FLAGS,X
    JSR      wide_note_page
@edge:
    LDA      WV_EDGEP
    BNE      @edge_spawn
    RTS
@edge_spawn:
    LDA      #$00
    STA      WV_EDGEP
    LDA      WV_EDGE
    BEQ      @far_done
    LDA      SPAWN_X
    CMP      WV_EDGEX
    BNE      @far_done
    LDA      SPAWN_ID               ; the kinds the game removes at once on the other page
    CMP      #CANDLE_KINDS
    BCS      @far_done
    CMP      #ENEMY_KINDS
    BCC      @push
    CMP      #$48 - KIND_SHIFT
    BCS      @push
@far_done:
    RTS
@push:
    LDA      WV_EDGE
    STA      WV_PUSH
    LDA      SPAWN_ID
    CMP      #$48 - KIND_SHIFT
    BNE      @place
    ; A zombie walks: pushed no farther than the ground the game keeps (40 pixels past the
    ; edge), and back 8 pixels at a time until there is ground under it ($B0, or the step it
    ; climbs onto at $A4, as its spawner tests).
    LDA      WV_PUSH
    CMP      #ZOMBIE_PUSH
    BCC      @ground
    LDA      #ZOMBIE_PUSH
    STA      WV_PUSH
@ground:
    LDA      WV_PUSH
    BEQ      @done                  ; no ground out there: the game's edge
    JSR      wide_push_rel
    LDA      #$B0
    JSR      wide_ground
    BNE      @place
    JSR      wide_push_rel
    LDA      #$A4
    JSR      wide_ground
    BNE      @place
    LDA      WV_PUSH
    SEC
    SBC      #$08
    BCS      @less
    LDA      #$00
@less:
    STA      WV_PUSH
    JMP      @ground
@place:
    LDA      SPAWN_X
    BMI      @right
    SEC                             ; the left edge: x 8 - E, on the other page
    SBC      WV_PUSH
    JMP      @page
@right:
    CLC                             ; the right edge: x 248 + E, past the page
    ADC      WV_PUSH
@page:
    STA      OBJ_X,X
    LDA      OBJ_FLAGS,X
    ORA      #$01
    STA      OBJ_FLAGS,X
    JSR      wide_note_page
    INC      WV_PUSHES
@done:
    RTS
; The made object's side noted for the spawner's own tests of the ground under it (wide_terrain).
wide_note_page:
    LDA      OBJ_X,X
    BMI      @left
    LDA      #$01
    STA      WV_LASTPAGE
    RTS
@left:
    LDA      #$FF
    STA      WV_LASTPAGE
    RTS
; The pushed place from the screen's left, on 16 bits (WV_GX/WV_GXH): 248 + E or 8 - E.
wide_push_rel:
    LDA      SPAWN_X
    BMI      @right
    SEC
    SBC      WV_PUSH
    STA      WV_GX
    LDA      #$00
    SBC      #$00
    STA      WV_GXH
    RTS
@right:
    CLC
    ADC      WV_PUSH
    STA      WV_GX
    LDA      #$00
    ADC      #$00
    STA      WV_GXH
    RTS
; The ground the game keeps at the screen's x WV_GXH:WV_GX and the line A, as sub_FCED reads it:
; $06E0 + 12 x the column of 32 pixels (mod 12) + the row of 16 lines from $20, its high nibble
; for the column's left 16 pixels, the low one for the right. A and Z: none 0.
wide_ground:
    SEC
    SBC      #$20
    BCC      @none
    CMP      #$C0
    BCS      @none
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    STA      WV_GROW
    LDA      CAMERA_LOW
    CLC
    ADC      WV_GX
    STA      WV_GLO
    LDA      CAMERA_HIGH
    ADC      WV_GXH
    BMI      @none                  ; before the room
    AND      #$03
    ASL      A
    ASL      A
    ASL      A
    STA      WV_GT
    LDA      WV_GLO
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    ORA      WV_GT
@mod:
    CMP      #$0C
    BCC      @column
    SBC      #$0C
    JMP      @mod
@column:
    STA      WV_GT                  ; 12 x the column: 8 x + 4 x
    ASL      A
    ASL      A
    STA      WV_GCOL
    ASL      A
    CLC
    ADC      WV_GCOL
    ADC      WV_GROW
    TAY
    LDA      LEVEL_DATA,Y
    PHA
    LDA      WV_GLO
    AND      #$10
    BNE      @low
    PLA
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    RTS
@low:
    PLA
    AND      #$0F
    RTS
@none:
    LDA      #$00
    RTS

; The ground's two entries: the objects' (fixed bank $FC16 sub_0x03FC26, in place of STY $10 /
; TAY / LDA $10) noted, the player's (sub_0x03FCED, $FCE8, in place of TXA / CLC / ADC $041C)
; not: $6C is not the player during his own look-ups (a margin object's index there made the
; player find no ground, the player's fourth movie).
wide_tile:
    STY      $10
    TAY
    LDA      #$01
    STA      WV_TOBJ
    LDA      $10
    RTS
wide_tile_player:
    LDA      #$00
    STA      WV_TOBJ
    TXA
    CLC
    ADC      $041C
    RTS

; The ground under an object (fixed bank $FD02, in place of LDA $56 / CLC / ADC $10 / STA $13 /
; LDA $57 / ADC #$00 in sub_FCED: the room x of the screen's x $10, the high byte in A). The game
; adds the 8-bit x to the camera, so an object on the other page (a margin) finds the ground 256
; pixels off. With margin_enemies the x is 9 bits for such an object (the object being run, $6C,
; or during the spawners' turn the one just made), up to 288 on the right and from -32 on the
; left: the ground the game keeps ($06E0, 12 columns of 32 pixels from 64 + (camera & 31) left of
; the screen: it always holds 288); past it, the ground at that edge.
wide_terrain:
    LDA      WV_TOBJ                ; an object's look-up only (the player's own entry is 8 bits)
    BEQ      @pl
    LDA      #$00
    STA      WV_TOBJ
    LDA      WV_MO
    BEQ      @pl
    LDA      WV_INSPAWN
    BEQ      @object
    LDA      WV_LASTPAGE
    BEQ      @pl
    BNE      @side
@object:
    LDY      SPAWNER_INDEX
    CPY      #$1C
    BCS      @pl
    LDA      OBJ_FLAGS,Y
    AND      #$01
    BEQ      @pl
    LDA      OBJ_X,Y
    BMI      @left_side
    LDA      #$01
    BNE      @side
@left_side:
    LDA      #$FF
    BNE      @side
@pl:
    JMP      @plain
@side:
    BMI      @left
    LDA      $10                    ; right: 256 + x, unless back on the screen
    CMP      #$C0
    BCS      @plain
    CMP      #$21
    BCC      @right
    CLC                             ; past the ground the game keeps: the room's map's
    ADC      CAMERA_LOW
    STA      WV_RXL
    LDA      CAMERA_HIGH
    ADC      #$01
    STA      WV_RXH
    LDA      #$20
    JMP      wide_map_terrain
@right:
    CLC
    ADC      CAMERA_LOW
    STA      $13
    LDA      CAMERA_HIGH
    ADC      #$01
    RTS
@left:
    LDA      $10                    ; left: x - 256, unless back on the screen
    CMP      #$40
    BCC      @plain
    CMP      #$E0
    BCS      @left_x
    CLC                             ; past the ground the game keeps: the room's map's
    ADC      CAMERA_LOW
    STA      WV_RXL
    LDA      CAMERA_HIGH
    ADC      #$FF
    BMI      @before                ; before the room: its start, as below
    STA      WV_RXH
    LDA      #$E0
    JMP      wide_map_terrain
@before:
    LDA      #$E0
@left_x:
    CLC
    ADC      CAMERA_LOW
    STA      $13
    LDA      CAMERA_HIGH
    ADC      #$FF
    BPL      @in_room
    LDA      #$00                   ; before the room: its start
    STA      $13
@in_room:
    RTS
@plain:
    LDA      CAMERA_LOW
    CLC
    ADC      $10
    STA      $13
    LDA      CAMERA_HIGH
    ADC      #$00
    RTS

; The ground past the one the game keeps (an object beyond 288 or -32, room x WV_RXH:WV_RXL, A
; the kept ground's edge $20 or $E0): read from the room's map as the game builds its ground
; ($CC23-$CC3B, as the column drawer writes a block's tile row to the nametables: a row of 16
; lines takes tile row 2 x (row & 1) of its block, its left 16 pixels the block row's first tile,
; its right ones the third, through the game's own tile-to-ground sub_D3B9). The game's look-up
; then runs on the kept edge for its own outputs (Y, $13, $14), its answer the map's: A (Z set
; when no ground) and $A5 (0 the left 16 pixels, 1 the right ones), back to its caller. The
; player's sixth movie: a skeleton jumped back to 305-321 stood in the air, on the ground of 288.
wide_map_terrain:
    JSR      wide_map_answer
    PLA                             ; past the hook's return: to the look-up's caller
    PLA
    LDA      WV_MG
    RTS

; The objects' probe relative to an object (fixed bank sub_0x03FC2E, $FC79, in place of JMP
; loc_FD0D, A:$13 the room x, already on 9 bits for an object on the other page): past the
; ground the game keeps (beyond 288, before -32 from the screen) the map's, as above (the
; skeleton of the player's sixth movie: its own probes).
wide_probe:
    STA      WV_RXH
    LDA      $13
    STA      WV_RXL
    LDA      WV_MO
    BEQ      @plain
    LDA      WV_RXL
    SEC
    SBC      CAMERA_LOW
    STA      WV_T
    LDA      WV_RXH
    BMI      @plain                 ; before the room
    SBC      CAMERA_HIGH
    BEQ      @plain                 ; on the screen's page
    CMP      #$01
    BNE      @left
    LDA      WV_T
    CMP      #$21
    BCC      @plain
    LDA      #$20
    JMP      wide_map_answer
@left:
    CMP      #$FF
    BNE      @plain
    LDA      WV_T
    CMP      #$E0
    BCS      @plain
    LDA      #$E0
    JMP      wide_map_answer
@plain:
    LDA      WV_RXH
    JMP      GROUND_TAIL

; That probe's side of an object on the other page (sub_0x03FC2E $FC39, in place of LDA
; $0438,X / CMP #$21, carry clear: the right page): the game's 48 pixels make an x below $21
; the right margin, any other the left one; with margin_enemies the objects' band reaches 120,
; so below $80 (a skeleton at 289-321 of the player's sixth movie found the ground 512 pixels
; off, its room x below the room). Y (the probe's y) kept.
wide_probe_side:
    LDA      WV_MO
    BEQ      @game
    LDA      OBJ_X,X
    CMP      #$80
    RTS
@game:
    LDA      OBJ_X,X
    CMP      #$21
    RTS

; The game's sleep of an object on the other page (bank 9 $B7C2, in place of LDA $0438,X /
; CMP #$E0 / BCS / CMP #$20 / BCS, the kinds of band 1): its AI on (bit 6 of its flags) within
; 32 pixels of the screen, off past them, so off the screen it waits, frozen. With
; margin_enemies and margin_freeze off its AI runs within the objects' band (as the extra
; spawners make enemies there awake); with margin_freeze on they sleep, the game's 32 pixels (the
; player's sixth movie: a skeleton jumped back to 289 froze in the air there). Carry set: asleep.
wide_wake:
    LDA      WV_MO
    BEQ      @game
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BNE      @game
    LDA      OBJ_X,X
    BMI      @left
    CMP      WV_FLO                 ; the right margin: awake below FLO
    RTS
@left:
    CMP      WV_FHI                 ; the left one: awake from FHI
    BCS      @awake
    SEC
    RTS
@game:
    LDA      OBJ_X,X
    CMP      #$E0
    BCS      @awake
    CMP      #$20
    RTS
@awake:
    CLC
    RTS

; The map's answer for WV_RXH:WV_RXL past the kept ground's edge A ($20 or $E0): the game's
; look-up run on that edge for Y, $13 and $14, then A the map's nibble (Z) and $A5 its half.
wide_map_answer:
    STA      WV_MSIDE
    JSR      wide_map_ground
    STA      WV_MG
    LDA      WV_MSIDE
    CLC
    ADC      CAMERA_LOW
    STA      $13
    LDA      WV_MSIDE
    BMI      @left
    LDA      CAMERA_HIGH
    ADC      #$01
    JMP      @tail
@left:
    LDA      CAMERA_HIGH
    ADC      #$FF
    BPL      @tail
    LDA      #$00                   ; the edge before the room: its start
    STA      $13
@tail:
    JSR      @game
    LDA      #$00
    STA      $A5
    LDA      WV_RXL
    AND      #$10
    BEQ      @half
    INC      $A5
@half:
    LDA      WV_MG
    RTS
@game:
    JMP      GROUND_TAIL

; The ground nibble of room x WV_RXH:WV_RXL, ground row $11 (0-11), from the room's map in its
; group's bank (sub_C905 selects it, the bank in use kept and given back, $00/$01 too).
wide_map_ground:
    LDA      $00
    PHA
    LDA      $01
    PHA
    LDA      PRG_SHADOW
    PHA
    JSR      SELECT_ROOM_BANK
    LDY      #$00
    LDA      WV_RXH                 ; its screen, the room's last at most
    STA      WV_GS
    LDA      (ROOM_MAP),Y
    CMP      WV_GS
    BCS      @screen
    STA      WV_GS
@screen:
    LDA      WV_GS                  ; 48 a screen
    STA      $00
    STY      $01
    ASL      $00
    ROL      $01
    ASL      $00
    ROL      $01
    ASL      $00
    ROL      $01
    ASL      $00
    ROL      $01
    LDA      $00
    STA      WV_T
    LDA      $01
    STA      WV_H
    ASL      $00
    ROL      $01
    LDA      $00
    CLC
    ADC      WV_T
    STA      $00
    LDA      $01
    ADC      WV_H
    STA      $01
    LDA      $11                    ; + 1 + 8 a block row + its block column
    LSR      A
    ASL      A
    ASL      A
    ASL      A
    STA      WV_T
    LDA      WV_RXL
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    CLC
    ADC      WV_T
    ADC      #$01
    CLC
    ADC      $00
    STA      $00
    LDA      $01
    ADC      #$00
    STA      $01
    LDA      $00
    CLC
    ADC      ROOM_MAP
    STA      $00
    LDA      $01
    ADC      ROOM_MAP + 1
    STA      $01
    LDA      ($00),Y                ; its block
    STA      $00                    ; 16 bytes a block, + 8 its odd row, + 2 its right half
    STY      $01
    ASL      $00
    ROL      $01
    ASL      $00
    ROL      $01
    ASL      $00
    ROL      $01
    ASL      $00
    ROL      $01
    LDA      $11
    AND      #$01
    ASL      A
    ASL      A
    ASL      A
    STA      WV_T
    LDA      WV_RXL
    AND      #$10
    LSR      A
    LSR      A
    LSR      A
    ORA      WV_T
    CLC
    ADC      $00
    STA      $00
    LDA      $01
    ADC      #$00
    STA      $01
    LDA      $00
    CLC
    ADC      ROOM_TILES
    STA      $00
    LDA      $01
    ADC      ROOM_TILES + 1
    STA      $01
    LDA      ($00),Y                ; its tile
    JSR      CONVERT_TILE
    STY      WV_MG
    PLA
    JSR      PRG_SELECT
    PLA
    STA      $01
    PLA
    STA      $00
    LDA      WV_MG
    RTS

; The previews (margin_freeze). The game makes its enemies from 6 spawners, one a column of 64
; pixels ([-64 - k, 320 - k) around the screen, k = the camera & 63; bank $14 sub_80FC loads
; each from the room's data, template tbl_A03F: script, x, y), and a spawner's script makes
; nothing while the spawner is on the other page (bit 0 of $07E0). Here, after the spawners'
; turn (fixed bank $FE8B, in place of JSR $84EA), each spawner on the other page inside a margin,
; and the room's next column past the loaded ones (right of 320 - k), is listed as the kind its
; script makes (tbl_92DA) at its place; the sprites' build then draws each through the game's
; own picture routine, grey, taking no slot (below). The real spawner's script runs as in the
; game: once on the screen's page it makes its enemy, and the preview is gone.
; Scripts that send their enemy in from a screen's edge (01, 03, 04, 0C, 12, 2B, 3A, 3B) have
; no place of their own: no preview (margin_edge_spawns has them).
wide_spawners:
    LDA      #$01
    STA      WV_INSPAWN
    JSR      $84EA                  ; the game's spawners
    JSR      wide_vspawners         ; and the margins' columns no slot holds
    LDA      #$00
    STA      WV_INSPAWN
    STA      WV_SPMARGIN            ; (wide_page's note, for this turn only)
    STA      WV_PVN
    LDA      WV_MO
    BNE      @on
    RTS
@on:
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    STA      WV_PVE
    ; A new stage: the kinds' pictures are learned again (its sprite banks are its own).
    LDA      BLK_HI
    CMP      WV_STAGE
    BEQ      @stage
    STA      WV_STAGE
    LDX      #$00
    TXA
@clear:
    STA      CACHE_ANIM,X
    INX
    BNE      @clear
@stage:
    LDX      #$05
    LDA      WV_PVE
    BEQ      @columns               ; the candles only
@spawner:
    LDY      SP_SCRIPT,X
    BEQ      @next
    LDA      SP_PAGE,X
    AND      #$01
    BEQ      @next                  ; on the screen's page: the game's
    LDA      SP_X,X
    STA      PV_TX
    LDA      SP_Y,X
    STA      PV_TY
    STY      PV_TS
    STX      PV_TI
    JSR      wide_pv_add
    LDX      PV_TI
@next:
    DEX
    BPL      @spawner
@columns:
    ; The room's columns around the loaded ones that no spawner slot holds: each read from the
    ; room's data as sub_80FC reads it (d = -2, -1, 5, 6, 7 from the camera's column (camera + 2)
    ; >> 6, as sub_8001; the places outside the margins are left out).
    LDA      CAMERA_LOW
    CLC
    ADC      #$02
    STA      WV_T
    LDA      CAMERA_HIGH
    ADC      #$00
    ASL      WV_T
    ROL      A
    ASL      WV_T
    ROL      A
    STA      PV_CAMCOL              ; the camera's column of 64 pixels
    LDA      $00
    STA      WV_SAVE0
    LDA      $01
    STA      WV_SAVE1
    LDA      #$FE                   ; d = -2
    JSR      wide_pv_try
    LDA      #$FF                   ; d = -1
    JSR      wide_pv_try
    LDA      #$05                   ; d = 5
    JSR      wide_pv_try
    LDA      #$06                   ; d = 6
    JSR      wide_pv_try
    LDA      #$07                   ; d = 7: its start enters the margin once x < k
    JSR      wide_pv_try
    LDA      WV_SAVE0
    STA      $00
    LDA      WV_SAVE1
    STA      $01
@done:
    RTS

; The column d (A) of the camera's: read from the room's data unless a spawner slot holds it
; (its slot: tbl_840C, the column mod 6).
wide_pv_try:
    CLC
    ADC      PV_CAMCOL
    STA      WV_PCOL
    TAY
    LDA      SLOT_OF_COLUMN,Y
    TAY
    LDA      PV_SLOTCOL,Y
    CMP      WV_PCOL
    BEQ      @loaded
    LDA      WV_PCOL
    JMP      wide_pv_column
@loaded:
    RTS
; One column of the room's data (A its index c, in WV_PCOL too), read as sub_80FC reads it: two
; bytes, its spawner's template (tbl_A03F, the quest's rule for D0-FF) and its candle's
; (tbl_A644: kind, -, x, y; none once broken, a bit a column at $F0). The game puts column c at
; 64 c - 64 less the camera from the screen's left (sub_0x028057 loads column camera / 64 at
; $1C0 - k, sub_80FC the next one at 256 or -64 once k is 0); each is listed there plus its x
; when in a margin.
wide_col_read:
    ASL      A
    STA      PV_DIDX
    LDA      WV_PCOL                ; the column's place: 64 c - camera - 64, on 16 bits
    STA      PV_PBL
    LDA      #$00
    STA      PV_PBH
    LDX      #$06
@times64:
    ASL      PV_PBL
    ROL      PV_PBH
    DEX
    BNE      @times64
    LDA      PV_PBL
    SEC
    SBC      CAMERA_LOW
    STA      WV_H
    LDA      PV_PBH
    SBC      CAMERA_HIGH
    STA      PV_PBH
    LDA      WV_H
    SEC
    SBC      #$40
    STA      PV_PBL
    LDA      PV_PBH
    SBC      #$00
    STA      PV_PBH
    LDY      PV_DIDX
    LDA      (SP_DATA),Y
    ASL      A
    BCS      @second
    TAY
    LDA      SPAWNER_TPL,Y
    STA      $00
    LDA      SPAWNER_TPL + 1,Y
    JMP      @template
@second:
    LDY      QUEST
    BNE      @second_table
    CMP      #$A0
    BCC      @second_table
    LDA      SPAWNER_TPL
    STA      $00
    LDA      SPAWNER_TPL + 1
    JMP      @template
@second_table:
    TAY
    LDA      SPAWNER_TPL + $100,Y
    STA      $00
    LDA      SPAWNER_TPL + $101,Y
@template:
    STA      $01
    RTS
wide_pv_column:
    JSR      wide_col_read          ; its place (PV_PBL, PV_PBH), its template at $00
    LDY      #$00
    LDA      ($00),Y                ; its script (0: none)
    BEQ      @candle
    STA      PV_TS
    LDY      #$02
    LDA      ($00),Y                ; its y
    STA      PV_TY
    DEY
    LDA      ($00),Y                ; its x in the column
    JSR      wide_pv_place
    BNE      @candle
    LDY      PV_TS
    JSR      wide_pv_add
@candle:
    ; Its candle, unless broken: bit (column & 7) of $F0 + column / 8.
    LDA      WV_PCOL
    AND      #$07
    TAX
    LDA      #$01
@bit:
    DEX
    BMI      @mask
    ASL      A
    BNE      @bit
@mask:
    STA      WV_H
    LDA      WV_PCOL
    LSR      A
    LSR      A
    LSR      A
    TAX
    LDA      CANDLES_BROKEN,X
    AND      WV_H
    BNE      @none
    LDY      PV_DIDX
    INY
    LDA      (SP_DATA),Y
    BEQ      @none
    ASL      A
    TAY
    BCS      @candle_second
    LDA      CANDLE_TPL,Y
    STA      $00
    LDA      CANDLE_TPL + 1,Y
    JMP      @candle_template
@candle_second:
    LDA      CANDLE_TPL + $100,Y
    STA      $00
    LDA      CANDLE_TPL + $101,Y
@candle_template:
    STA      $01
    LDY      #$00
    LDA      ($00),Y                ; its kind
    STA      PV_TS
    LDY      #$03
    LDA      ($00),Y                ; its y
    STA      PV_TY
    DEY
    LDA      ($00),Y                ; its x in the column
    JSR      wide_pv_place
    BNE      @none
    LDA      PV_TS
    JMP      wide_pv_add_candle
@none:
    RTS
; A preview's place: the column's plus A (its x in the column), PV_TX its low byte. Z set: in a
; margin's reach (the right one [256, 384), the left one [-128, 0)), the x's low byte being the
; other page's, as a spawner there holds it.
wide_pv_place:
    CLC
    ADC      PV_PBL
    STA      PV_TX
    LDA      PV_PBH
    ADC      #$00
    CMP      #$01
    BNE      @left
    LDA      PV_TX                  ; the right margin: below 384 (low byte below $80)
    AND      #$80
    RTS
@left:
    CMP      #$FF
    BNE      @out
    LDA      PV_TX                  ; the left one: from -128 (low byte from $80)
    EOR      #$80
    AND      #$80
@out:
    RTS
; A spawner slot loaded with a column of the room (bank $14 sub_80FC, in place of LDY $76 /
; LDX tbl_840C,Y): the column noted for that slot.
; With the extra spawners on (below), the slot's spawner is kept as one of them first when its
; place is still in a margin (the column left behind as the camera goes on): the game drops its
; object's bit 2 then (sub_80FC), given back after (wide_load_after).
wide_load:
    JSR      wide_vs_room
    LDY      LOAD_COLUMN
    LDX      SLOT_OF_COLUMN,Y
    LDA      #$00
    STA      VS_CAPT
    JSR      wide_vs_active
    BCS      @note
    LDA      SP_SCRIPT,X
    BEQ      @note
    LDA      SP_PAGE,X
    AND      #$01
    BEQ      @note
    LDA      SP_X,X
    STA      PV_TX
    JSR      wide_pv_side
    BCS      @note
    LDY      SP_SCRIPT,X            ; as the extra spawners made from the room's data
    JSR      wide_vs_kind
    BCS      @note
    JSR      wide_vs_free
    BCS      @note
    LDA      PV_SLOTCOL,X
    CLC
    ADC      #$01
    STA      VS_COL,Y
    TYA
    ASL      A
    ASL      A
    ASL      A
    TAY
    JSR      wide_vs_save
    TXA
    PHA
    LDA      SP_ALL + 6,X           ; its object (the subscript's high nibble)
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    TAX
    LDA      OBJ_FLAGS,X
    AND      #$04
    STA      VS_KEEP4
    INX
    STX      VS_CAPT
    PLA
    TAX
@note:
    LDY      LOAD_COLUMN
    TYA
    STA      PV_SLOTCOL,X
    RTS

; The slot loaded (bank $14 $817E, in place of TXA / CLC / ADC #$0D, X the slot): the kept
; spawner's object its bit 2 back; an extra spawner holding the column just loaded goes on in
; the slot, as it is (no second enemy made: the slot's fresh copy of the column given up).
wide_load_after:
    LDA      VS_CAPT
    BEQ      @transfer
    TXA
    PHA
    LDX      VS_CAPT
    DEX
    LDA      OBJ_FLAGS,X
    ORA      VS_KEEP4
    STA      OBJ_FLAGS,X
    LDA      #$00
    STA      VS_CAPT
    PLA
    TAX
@transfer:
    LDA      PV_SLOTCOL,X
    CLC
    ADC      #$01
    LDY      #VS_MAX - 1
@held:
    CMP      VS_COL,Y
    BEQ      @found
    DEY
    BPL      @held
    BMI      @done
@found:
    LDA      #$00
    STA      VS_COL,Y
    TYA
    ASL      A
    ASL      A
    ASL      A
    TAY
    JSR      wide_vs_load
@done:
    TXA
    CLC
    ADC      #$0D
    RTS

; A room's start (bank $14 $81F8, in place of JSR sub_8369): the extra spawners cleared too.
wide_clear_spawners:
    LDA      #$00
    LDY      #VS_MAX - 1
@clear:
    STA      VS_COL,Y
    DEY
    BPL      @clear
    JMP      SP_CLEAR

; The extra spawners (margin_enemies on, margin_freeze off, a room across): the game's 6 slots
; hold 384 pixels around the screen, the margins show up to 512. A column of the room no slot
; holds, whose spawner's place is in a margin, gets one of these: its 7 bytes kept here (the
; template's, as sub_80FC sets them), run each frame through the game's own code on a slot lent
; for the turn (slot 5, its own bytes kept aside and given back). Its enemy is then made in the
; margin as soon as its place shows, as the loaded ones' are. Given to the slot when the game
; loads its column (wide_load_after), dropped once out of the margins (its object's bit 2
; cleared, as the game does).
wide_vs_active:
    LDA      WV_MO
    BEQ      @no
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BNE      @no
    LDA      ROOM_KIND
    BMI      @no
    JMP      wide_boss_on
@no:
    SEC
    RTS

; A boss on (carry set): a game slot holding a boss script (05-07, 1B-26, 43: sub_8ED7's family,
; sub_8FFC, sub_90A0, sub_90DD, sub_914A, sub_8CD9) past its first step. Its arena is the
; screen: the game's spawners around it are on the other page and make nothing, so the margins
; make nothing either (the player's sixth movie: zombies and kind $4B came in from the margins
; through the 1-4 boss's fight, none in the game). X and Y kept.
wide_boss_on:
    STX      WV_BX
    LDX      #$05
@slot:
    LDA      SP_SCRIPT,X
    CMP      #$05
    BCC      @next
    CMP      #$08
    BCC      @boss
    CMP      #$1B
    BCC      @next
    CMP      #$27
    BCC      @boss
    CMP      #$43
    BNE      @next
@boss:
    LDA      SP_ALL + 6,X
    AND      #$0F
    BEQ      @next
    LDX      WV_BX
    SEC
    RTS
@next:
    DEX
    BPL      @slot
    LDX      WV_BX
    CLC
    RTS

; Another room, or the camera moved more than 16 pixels at once (a death's restart at the room's
; start keeps the room's numbers, and sub_8369 is not called on every way in): the extra
; spawners are another place's, cleared (the objects they made are the game's to clear). The
; player's sixth movie: kept through a restart, one put a Medusa head generator of the room's
; end back at its start, the head drawn from a sprite set not loaded there.
wide_vs_room:
    LDA      BLK_HI
    CMP      WV_VROOM
    BNE      @clear
    LDA      BLK_HI + 1
    CMP      WV_VROOM + 1
    BNE      @clear
    LDA      BLK_HI + 2
    CMP      WV_VROOM + 2
    BNE      @clear
    LDA      CAMERA_LOW
    SEC
    SBC      WV_VCAML
    STA      WV_T
    LDA      CAMERA_HIGH
    SBC      WV_VCAMH
    TAY                             ; the move's high byte: 0 forward, $FF back
    LDA      WV_T
    CLC
    ADC      #$10
    BCC      @back
    INY
@back:
    CPY      #$00
    BNE      @clear
    CMP      #$21
    BCC      @keep
@clear:
    LDA      #$00
    LDY      #VS_MAX - 1
@empty:
    STA      VS_COL,Y
    DEY
    BPL      @empty
@keep:
    LDA      BLK_HI
    STA      WV_VROOM
    LDA      BLK_HI + 1
    STA      WV_VROOM + 1
    LDA      BLK_HI + 2
    STA      WV_VROOM + 2
    LDA      CAMERA_LOW
    STA      WV_VCAML
    LDA      CAMERA_HIGH
    STA      WV_VCAMH
    RTS

wide_vspawners:
    JSR      wide_vs_room
    JSR      wide_vs_active
    BCC      @on
    LDY      #VS_MAX - 1
@off:
    LDA      VS_COL,Y
    BEQ      @offnext
    TYA
    PHA
    JSR      wide_vs_drop
    PLA
    TAY
@offnext:
    DEY
    BPL      @off
    RTS
@on:
    LDA      $00
    STA      WV_SAVE0
    LDA      $01
    STA      WV_SAVE1
    LDA      CAMERA_LOW             ; the camera's column, as the previews' (camera + 2) >> 6
    CLC
    ADC      #$02
    STA      WV_T
    LDA      CAMERA_HIGH
    ADC      #$00
    ASL      WV_T
    ROL      A
    ASL      WV_T
    ROL      A
    STA      PV_CAMCOL
    LDA      #$FE
    JSR      wide_vs_try
    LDA      #$FF
    JSR      wide_vs_try
    LDA      #$05
    JSR      wide_vs_try
    LDA      #$06
    JSR      wide_vs_try
    LDA      #$07
    JSR      wide_vs_try
    LDA      WV_SAVE0
    STA      $00
    LDA      WV_SAVE1
    STA      $01
    LDY      #$00
@run:
    STY      VS_I
    LDA      VS_COL,Y
    BEQ      @next
    SEC                             ; its column loaded meanwhile (no transfer made): the slot's
    SBC      #$01
    TAX
    LDA      SLOT_OF_COLUMN,X
    TAX
    LDA      PV_SLOTCOL,X
    CLC
    ADC      #$01
    CMP      VS_COL,Y
    BNE      @own
    LDA      #$00
    STA      VS_COL,Y
    BEQ      @next
@own:
    JSR      wide_vs_turn
@next:
    LDY      VS_I
    INY
    CPY      #VS_MAX
    BCC      @run
    RTS

; Column d (A) of the camera's: an extra spawner made for it unless a slot or one holds it, its
; script none, an edge's or no enemy's, or its place in no margin.
wide_vs_try:
    CLC
    ADC      PV_CAMCOL
    STA      WV_PCOL
    TAY
    LDA      SLOT_OF_COLUMN,Y
    TAY
    LDA      PV_SLOTCOL,Y
    CMP      WV_PCOL
    BEQ      @rts
    LDA      WV_PCOL
    CLC
    ADC      #$01
    LDY      #VS_MAX - 1
@held:
    CMP      VS_COL,Y
    BEQ      @rts
    DEY
    BPL      @held
    LDA      WV_PCOL
    JSR      wide_col_read
    LDY      #$00
    LDA      ($00),Y
    BEQ      @rts
    STA      PV_TS
    TAY
    JSR      wide_vs_kind
    BCS      @rts
    LDY      #$01
    LDA      ($00),Y
    JSR      wide_pv_place
    BNE      @rts
    JSR      wide_pv_side
    BCS      @rts
    JSR      wide_vs_free
    BCS      @rts
    LDA      WV_PCOL
    CLC
    ADC      #$01
    STA      VS_COL,Y
    TYA
    ASL      A
    ASL      A
    ASL      A
    TAX
    LDA      PV_TS
    STA      VS_ST,X                ; script
    LDA      #$00
    STA      VS_ST + 1,X            ; subscript
    LDY      #$04
    LDA      ($00),Y
    STA      VS_ST + 2,X            ; delay
    LDY      #$02
    LDA      ($00),Y
    STA      VS_ST + 3,X            ; y
    LDA      PV_TX
    STA      VS_ST + 4,X            ; x, on the other page
    LDA      #$01
    STA      VS_ST + 5,X
    LDY      #$03
    LDA      ($00),Y
    STA      VS_ST + 6,X
@rts:
    RTS

; A script (Y) an extra spawner runs: carry clear. Not the edges' (no place of their own), an
; enemy's kind only (as the previews').
wide_vs_kind:
    CPY      #$01
    BEQ      @no
    CPY      #$03
    BEQ      @no
    CPY      #$04
    BEQ      @no
    CPY      #$0C
    BEQ      @no
    CPY      #$12
    BEQ      @no
    CPY      #$2B
    BEQ      @no
    CPY      #$3A
    BEQ      @no
    CPY      #$3B
    BEQ      @no
    LDA      SPAWNER_OBJ_ID,Y
    CMP      #ENEMY_KINDS
    BCC      @no
    CMP      #CANDLE_KINDS
    BCS      @no
    CLC
    RTS
@no:
    SEC
    RTS

; A free extra spawner: Y its index, carry set: none.
wide_vs_free:
    LDY      #$00
@free:
    LDA      VS_COL,Y
    BEQ      @found
    INY
    CPY      #VS_MAX
    BCC      @free
    SEC
    RTS
@found:
    CLC
    RTS

; Extra spawner Y dropped: its object's bit 2 cleared, as sub_80FC does a slot's.
wide_vs_drop:
    LDA      #$00
    STA      VS_COL,Y
    TYA
    ASL      A
    ASL      A
    ASL      A
    TAY
    LDA      VS_ST + 1,Y
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    TAX
    LDA      OBJ_FLAGS,X
    AND      #$FB
    STA      OBJ_FLAGS,X
    RTS

; Extra spawner VS_I's turn on the lent slot: its script (unless the game's pause), its move with
; the camera, as the game's loop (bank $14 $84EC).
wide_vs_turn:
    TYA
    ASL      A
    ASL      A
    ASL      A
    STA      VS_IO
    LDX      #VS_LENT
    LDY      #VS_SCRATCH
    JSR      wide_vs_save
    LDY      VS_IO
    JSR      wide_vs_load
    LDA      #$00
    STA      WV_SPMARGIN
    STX      SPAWNER_INDEX
.ifndef JAPAN
    LDA      SP_PAUSE
    BNE      @move
.endif
    JSR      SP_HANDLER
@move:
    LDX      #VS_LENT
    JSR      SP_MOVE
    LDX      #VS_LENT
    LDY      VS_IO
    JSR      wide_vs_save
    LDY      #VS_SCRATCH
    JSR      wide_vs_load
    LDA      #$00
    STA      WV_SPMARGIN
    LDY      VS_IO
    LDA      VS_ST,Y
    BEQ      @ended
    LDA      VS_ST + 5,Y
    AND      #$01
    BEQ      @keep
    LDA      VS_ST + 4,Y
    STA      PV_TX
    JSR      wide_pv_side
    BCC      @keep
    LDY      VS_I
    JMP      wide_vs_drop
@ended:
    LDY      VS_I                   ; its script over: nothing more to run
    LDA      #$00
    STA      VS_COL,Y
@keep:
    RTS

; The 7 bytes of spawner slot X to an extra one's (Y its index x 8), and back.
wide_vs_save:
    LDA      SP_ALL,X
    STA      VS_ST,Y
    LDA      SP_ALL + 6,X
    STA      VS_ST + 1,Y
    LDA      SP_ALL + 12,X
    STA      VS_ST + 2,Y
    LDA      SP_ALL + 18,X
    STA      VS_ST + 3,Y
    LDA      SP_ALL + 24,X
    STA      VS_ST + 4,Y
    LDA      SP_ALL + 30,X
    STA      VS_ST + 5,Y
    LDA      SP_ALL + 36,X
    STA      VS_ST + 6,Y
    RTS
wide_vs_load:
    LDA      VS_ST,Y
    STA      SP_ALL,X
    LDA      VS_ST + 1,Y
    STA      SP_ALL + 6,X
    LDA      VS_ST + 2,Y
    STA      SP_ALL + 12,X
    LDA      VS_ST + 3,Y
    STA      SP_ALL + 18,X
    LDA      VS_ST + 4,Y
    STA      SP_ALL + 24,X
    LDA      VS_ST + 5,Y
    STA      SP_ALL + 30,X
    LDA      VS_ST + 6,Y
    STA      SP_ALL + 36,X
    RTS

; A preview listed: PV_TS its script (in Y too), PV_TX its x's low byte on the other page,
; PV_TY its y. Left out: a place in no margin (the right one below M, the left one from
; 256 - M), the edge scripts, kinds outside the enemies', a full list.
wide_pv_add:
    JSR      wide_pv_side
    BCS      @out
    CPY      #$01
    BEQ      @out
    CPY      #$03
    BEQ      @out
    CPY      #$04
    BEQ      @out
    CPY      #$0C
    BEQ      @out
    CPY      #$12
    BEQ      @out
    CPY      #$2B
    BEQ      @out
    CPY      #$3A
    BEQ      @out
    CPY      #$3B
    BEQ      @out
    LDA      SPAWNER_OBJ_ID,Y
    CMP      #ENEMY_KINDS
    BCC      @out
    CMP      #CANDLE_KINDS
    BCS      @out
    LDX      WV_PVE
    BEQ      @out                   ; margin_freeze off: the extra spawners make them (below)
    JMP      wide_pv_store
@out:
    RTS
; A candle listed (A its kind, PV_TX, PV_TY as above).
wide_pv_add_candle:
    STA      PV_TS
    JSR      wide_pv_side
    BCS      @out
    LDA      PV_TS
    CMP      #CANDLE_KINDS
    BCC      @out
    JMP      wide_pv_store
@out:
    RTS
; The margin PV_TX is in (WV_H: 1 right, $FF left); carry set: in none.
wide_pv_side:
    LDA      PV_TX
    BMI      @left
    CMP      WV_M
    BCS      @out
    LDA      #$01
    BNE      @side
@left:
    CMP      WV_LOL
    BCC      @out
    LDA      #$FF
@side:
    STA      WV_H
    CLC
    RTS
@out:
    SEC
    RTS
; The preview stored: A its kind.
wide_pv_store:
    LDX      WV_PVN
    CPX      #PV_MAX
    BCS      @out
    STA      PV_KIND,X
    LDA      PV_TX
    STA      PV_X,X
    LDA      WV_H
    STA      PV_H,X
    LDA      PV_TY
    STA      PV_Y,X
    INC      WV_PVN
@out:
    RTS
; The sprites' build's end (bank $1A $8041, in place of LDX $04 / LDY $07, before the unused
; sprites are hidden): each preview drawn through the game's picture routine (sub_8079), its
; kind's picture from the cache (none until the game drew one of that kind in this stage), on
; an empty slot lent for the call (no picture: the build drew nothing of it) and given back.
wide_previews:
    LDA      #$00
    STA      WV_PVI
@preview:
    LDX      WV_PVI
    CPX      WV_PVN
    BCC      @room
    JMP      @end
@room:
    LDA      SPRITES_LEFT
    CMP      #$10
    BCS      @left
    JMP      @end
@left:                   ; keep room: the routine pulls out at 0
    LDY      PV_KIND,X
    LDA      CACHE_ANIM,Y
    BNE      @cached
    CPY      #STILL_KIND            ; the bone pillar before the game drew one: its own look
    BEQ      @still
    JMP      @skip
@still:
    LDA      #STILL_ANIM
    STA      CACHE_ANIM,Y
    LDA      #STILL_TYPE
    STA      CACHE_TYPE,Y
    LDA      #$00
    STA      CACHE_PAL,Y
    LDA      #$01
    STA      CACHE_FACE,Y
@cached:    ; An empty slot to draw through.
    LDX      #$01
@empty:
    LDA      OBJ_ANIM,X
    BNE      @busy
    LDA      OBJ_ID,X
    BEQ      @lend
@busy:
    INX
    CPX      #$1C
    BCC      @empty
    JMP      @end
@lend:
    STX      WV_SLOT
    LDA      OBJ_TYPE,X
    STA      WV_KTYPE
    LDA      OBJ_FACE,X
    STA      WV_KFACE
    LDA      CACHE_ANIM,Y
    STA      OBJ_ANIM,X
    LDA      CACHE_TYPE,Y
    STA      OBJ_TYPE,X
    LDA      CACHE_FACE,Y
    CPY      #STILL_KIND            ; a still enemy faces the screen: left in the right margin
    BNE      @face
    LDA      #$00
    STX      WV_SLOT
    LDX      WV_PVI
    LDY      PV_H,X
    LDX      WV_SLOT
    CPY      #$01
    BNE      @face_y
    LDA      #$01
@face_y:
    STA      OBJ_FACE,X
    LDX      WV_PVI                 ; Y the kind again
    LDY      PV_KIND,X
    LDX      WV_SLOT
    JMP      @faced
@face:
    STA      OBJ_FACE,X
@faced:
    LDA      CACHE_PAL,Y
    STA      $00
    LDY      WV_PVI
    LDA      PV_Y,Y
    STA      $01
    LDA      PV_X,Y
    STA      DRAW_X
    LDA      PV_H,Y
    STA      WV_BASEH
    LDA      #$00
    STA      WV_TINT
    LDA      PV_KIND,Y
    CMP      #CANDLE_KINDS
    BCS      @draw                  ; a candle: as the game draws it (it sleeps anyway)
    LDA      WV_PVE
    BEQ      @draw                  ; margin_freeze off: a still enemy, as the game draws it
    LDA      WIDE_OPTIONS
    AND      #OPT_TINT
    BEQ      @draw
    LDA      #$01
    STA      WV_TINT
@draw:
    JSR      SPRITE_PICTURE
    LDX      WV_SLOT
    LDA      #$00
    STA      OBJ_ANIM,X
    LDA      WV_KTYPE
    STA      OBJ_TYPE,X
    LDA      WV_KFACE
    STA      OBJ_FACE,X
@skip:
    INC      WV_PVI
    JMP      @preview
@end:
    LDA      #$00
    STA      WV_TINT
    STA      WV_BASEH
    LDX      OAM_AT
    LDY      SPRITES_LEFT
    RTS

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the Castlevania III: Dracula's Curse (USA) widescreen hack pack.

Usage: python -I tools/build.py <Castlevania III - Dracula's Curse (USA) or (Europe).nes>
       --pack <out.zxpk>

The European build (PAL) gets its own pack: the same code, its moved places (EUROPE_PLACES), the
sound's address passed to the code (-D EUROPE).

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, MMC5 (256 KiB of PRG in mode 2: 16 KiB at
$8000, 8 KiB at $C000 and $E000, the last 8 KiB fixed). A hook's place is written here as an 8 KiB
bank and a CPU address; the pack counts in 16 KiB banks, of which only the low 14 bits of the
address are the offset, so an 8 KiB bank n is 16 KiB bank n / 2 at the half n % 2. Each hook
carries the game's bytes it replaces, checked by Zaxnes before it applies them, with checks of
the game's code the hack relies on. src/wide.s is assembled (ca65 + ld65, run through WSL when
not on the PATH) for $2000: the zone fantome, which Zaxnes shows to instruction fetches from
power-on, the extension unlocked, its registers and RAM at $3000-$3FFF. Nothing goes in the
game's free space and the ROM keeps its size.
"""

NAME = 'Castlevania III: Dracula\'s Curse (USA) widescreen'
SOURCE_CRC = 0xED2465BE         # Castlevania III - Dracula's Curse (USA), data without the header
EUROPE = 0x671F23A8             # Castlevania III - Dracula's Curse (Europe), PAL
# Where the European build has the USA's places the pack hooks or checks (8 KiB bank, address):
# its fixed bank's NMI moved by 17 bytes (a PAL step added), its code after it by 37; bank 9's
# band by 8. Banks $1A and $1C are the USA's.
EUROPE_PLACES = {
    (0x1F, 0xE0A0): (0x1F, 0xE0B1), (0x1F, 0xE098): (0x1F, 0xE0A9), (0x1F, 0xE0B1): (0x1F, 0xE0D6),
    (0x1F, 0xE24E): (0x1F, 0xE273), (0x1F, 0xE3BE): (0x1F, 0xE3E3),
    (0x09, 0xB7EE): (0x09, 0xB7F6), (0x09, 0xB7F7): (0x09, 0xB7FF), (0x09, 0xB7B9): (0x09, 0xB7C1), (0x09, 0xB7C2): (0x09, 0xB7CA), (0x12, 0x9C6D): (0x12, 0x9C6D), (0x1F, 0xFD02): (0x1F, 0xFD20),
    (0x1F, 0xFE8B): (0x1F, 0xFEA9), (0x1F, 0xFC16): (0x1F, 0xFC34), (0x1F, 0xFCE8): (0x1F, 0xFD06), (0x1F, 0xFD0D): (0x1F, 0xFD2B), (0x1F, 0xFC79): (0x1F, 0xFC97), (0x1F, 0xFC39): (0x1F, 0xFC57),
}
# The European bytes where they are not the USA's: the NMI's call of its moved sound.
EUROPE_ORIGINAL = {0xE0A0: '20 73 e2', (0x1F, 0xFC79): '4c 2b fd', 0xE0B1: 'a9 00 20 3c ed', (0x09, 0xB7B9): 'b9 0e b8',
                   (0x12, 0x9C6D): '20 4e ff'}
EUROPE_ON = False               # set by main() for the European build

JAPAN = 0xE349AF38              # Akumajou Densetsu (Japan), VRC6, NTSC
# Where Akumajou Densetsu has the USA's places (8 KiB bank, address): the same engine on VRC6
# (16 KiB at $8000, 8 KiB at $C000, the last 8 KiB fixed), its fixed bank's code moved, the
# band in bank $16, the sprites' build (bank $1A, at $8000) 9 bytes back, the damage (bank $1C)
# 10 back; its zero page moved too (src/wide.s, -D JAPAN).
JAPAN_PLACES = {
    (0x1F, 0xE0A0): (0x1F, 0xE0B9), (0x1F, 0xE098): (0x1F, 0xE0B1), (0x1F, 0xE0B1): (0x1F, 0xE0CA),
    (0x1F, 0xE24E): (0x1F, 0xE238), (0x1F, 0xE3BE): (0x1F, 0xE39F),
    (0x09, 0xB7EE): (0x16, 0x8203), (0x09, 0xB7F7): (0x16, 0x820C), (0x09, 0xB7B9): (0x16, 0x81D8),
    (0x09, 0xB7C2): (0x16, 0x81E1),
    (0x16, 0x8230): (0x16, 0x839C), (0x16, 0x9127): (0x16, 0x91B6), (0x16, 0x9134): (0x16, 0x91C3),
    # The spawners' page tests (found by their code; $8AC5 has none) and the distance's sub_8E1A.
    **{(0x14, a): (0x14, b) for a, b in ((0x86C9, 0x86AA), (0x8A63, 0x8A19), (0x8AB5, 0x8A6B),
       (0x8AF5, 0x8AA6), (0x8B1C, 0x8ACD), (0x8B32, 0x8AE3), (0x8B53, 0x8B04), (0x8B67, 0x8B18),
       (0x8BB1, 0x8B2C), (0x8C02, 0x8B7D), (0x8C18, 0x8B93), (0x8C57, 0x8BD2), (0x8C84, 0x8BFF),
       (0x8CBB, 0x8C36), (0x8D6A, 0x8CE1), (0x8D73, 0x8CEA), (0x8D7B, 0x8CF2), (0x8D83, 0x8CFA),
       (0x8D8B, 0x8D02), (0x8D99, 0x8D10), (0x8DCB, 0x8D42), (0x8E1A, 0x8D91))},
    (0x1F, 0xFD02): (0x1F, 0xFD03), (0x16, 0x8246): (0x16, 0x83B2), (0x16, 0x9379): (0x16, 0x940A), (0x16, 0x9369): (0x16, 0x93FA), (0x12, 0x9C6D): (0x12, 0x9B80),
    (0x1C, 0x8263): (0x1C, 0x8259),
    **{(0x1A, a): (0x1A, a - 9) for a in (0x800A, 0x8026, 0x802B, 0x80CE, 0x80DA, 0x812A, 0x8139,
                                          0x8041, 0x8045, 0x8079)},
    (0x1F, 0xFE8B): (0x1F, 0xFE7B), (0x1F, 0xFC16): (0x1F, 0xFC17), (0x1F, 0xFCE8): (0x1F, 0xFCE9), (0x1F, 0xFD0D): (0x1F, 0xFD0E), (0x1F, 0xFC79): (0x1F, 0xFC7A), (0x1F, 0xFC39): (0x1F, 0xFC3A),
    # The spawners of bank $14 (found by their code, the operands into the bank left out).
    **{(0x14, a): (0x14, b) for a, b in ((0x85F6, 0x85F0), (0x866C, 0x8666), (0x8696, 0x8690),
       (0x86DF, 0x86C0), (0x883F, 0x8820), (0x88A7, 0x8888), (0x89A6, 0x8969), (0x8A4E, 0x8A04),
       (0x8900, 0x88DA), (0x8E05, 0x8D7C), (0x8E0A, 0x8D81), (0x85E4, 0x85DE), (0x8882, 0x8863),
       (0x891D, 0x88F7), (0x80FC, 0x8106), (0x8101, 0x810B), (0x840C, 0x8410), (0x92DA, 0x91EC),
       (0xA03F, 0x9F6E), (0x817E, 0x8182), (0x81F8, 0x81FC), (0x8505, 0x8501),
       (0x8369, 0x836D))},
}
JAPAN_ORIGINAL = {0xE0A0: '20 38 e2', 0xE098: 'a5 53 85 6c', 0xE0B1: 'a9 00 20 72 ec',
                  # the edge tables' reads, the tables moved
                  **{(0x14, a): 'b9 de 85' for a in (0x85F6, 0x866C, 0x8696, 0x86DF)},
                  **{(0x14, a): 'b9 63 88' for a in (0x883F, 0x88A7, 0x89A6, 0x8A4E)},
                  (0x14, 0x8900): 'b9 f7 88',
                  # the spawner load's zero page and slot table moved
                  (0x14, 0x80FC): 'a4 73 be 10 84', (0x1F, 0xFC79): '4c 0e fd', (0x14, 0x81F8): '20 6d 83',
                  # the removal's kinds table moved
                  (0x09, 0xB7B9): 'b9 1b 82', (0x09, 0xB7C2): 'bd 38 04 c9 e0 b0 04 c9 20 b0 0d',
                  # the fixed bank's aim moved
                  (0x12, 0x9C6D): '20 7a ff',
                  (0x1F, 0xFD02): 'a5 53 18 65 10 85 13 a5 54 69 00'}
JAPAN_ON = False                # set by main() for Akumajou Densetsu
JAPAN_NONE = {(0x14, 0x8AC5), (0x16, 0x80B3)}   # USA places Akumajou Densetsu has no counterpart of


def cpu(address):
    """A CPU address of the sprites' build (bank $1A at $8000) in the build being made."""
    return address - 9 if JAPAN_ON and 0x8000 <= address < 0xA000 else address
MAPPERS = (5,)
PRG_BANKS = 16                  # of 16 KiB
FIXED = 0x1F                    # the fixed 8 KiB bank, at $E000

# The widescreen's patches: (place, the game's bytes, the new bytes); a place is a CPU address of
# the fixed bank, or (8 KiB bank, CPU address). The NMI's sound (JSR $E24E): the frame's settings.
HOOKS = [
    (0xE0A0, '20 4e e2', lambda s: jsr(s['wide_nmi'])),
    # The objects in the margins (margin_enemies, its bit read by the code): the removal's band
    # of an object on the other page (bank 9), the sprites' build (bank $1A): its start, an
    # object drawn, a sprite's x facing left and facing right.
    ((0x09, 0xB7EE), 'bd 38 04 c9 d0 b0 03 c9 31', lambda s: jsr(s['wide_band'])),
    # The removal's kind (bank 9, LDA tbl_B806,Y): the edge kinds the game removes at once on the
    # other page (zombie, Medusa head, bat) given the band instead.
    ((0x09, 0xB7B9), 'b9 06 b8', lambda s: jsr(s['wide_kind_band'])),
    # The removal's sleep of an object on the other page (bank 9 $B7C2: its AI off past 32 pixels
    # from the screen): awake within the objects' band with margin_freeze off.
    ((0x09, 0xB7C2), 'bd 38 04 c9 e0 b0 04 c9 20 b0 12',
     lambda s: jsr(s['wide_wake']) + bytes([0xB0, 0x13 if JAPAN_ON else 0x18]) + bytes([NOP] * 6)),
    # The AI's turn to the player (bank $16 sub_8230, from the 8-bit x's): the other page's fix
    # the game makes in sub_8243 only, made in sub_8230 itself (every handler calling it), and
    # left out of sub_8243 then (not turned twice).
    ((0x16, 0x8230), 'a9 00 bc 38 04', lambda s: jmp(s['wide_facing'])),
    ((0x16, 0x8246), 'bd 70 04 29 01', lambda s: jsr(s['wide_facing_page'])),
    # The bone-throwing skeleton's own turn on the other page (bank $16 $9379): not twice.
    ((0x16, 0x9369), 'bd 70 04 29 01', lambda s: jsr(s['wide_skeleton_page']) + bytes([NOP, NOP])),
    ((0x16, 0x9379), 'bd a8 04 49 01', lambda s: jsr(s['wide_skeleton_face']) + bytes([NOP, NOP])),
    # The AI's side of the player and its distance to him (bank $16 sub_9127, sub_9134,
    # sub_80B3), from the 8-bit x's: on the other page, the screen's side and 9 bits.
    ((0x16, 0x9127), 'a0 01 ad 38 04', lambda s: jmp(s['wide_side_left'])),
    ((0x16, 0x9134), 'a0 00 ad 38 04', lambda s: jmp(s['wide_side_right'])),
    ((0x16, 0x80B3), 'bd 38 04 38 ed 38 04', lambda s: jmp(s['wide_object_distance'])),
    # The spawners' tests of their page (bank $14, LDA $07E0,X before BNE or BEQ: a script
    # makes nothing off the screen's page), the bosses' left out; and the spawner's distance to
    # the player (sub_8E1A, SEC / LDA $07DA,X): made in the wide view (wide_page, wide_spawn).
    *[((0x14, a), 'bd e0 07', lambda s: jsr(s['wide_page'])) for a in (
        0x86C9, 0x8A63, 0x8AB5, 0x8AC5, 0x8AF5, 0x8B1C, 0x8B32, 0x8B53, 0x8B67, 0x8BB1, 0x8C02,
        0x8C18, 0x8C57, 0x8C84, 0x8CBB, 0x8D6A, 0x8D73, 0x8D7B, 0x8D83, 0x8D8B, 0x8D99, 0x8DCB)],
    ((0x14, 0x8E1A), '38 bd da 07', lambda s: jmp(s['wide_spawner_distance'])),
    # The ground under an object (fixed bank sub_FCED, the room x of its 8-bit x).
    ((0x1F, 0xFD02), 'a5 56 18 65 10 85 13 a5 57 69 00', lambda s: jsr(s['wide_terrain'])),
    # Its two entries: the objects' (sub_0x03FC26, STY $10 / TAY / LDA $10) and the player's
    # (sub_0x03FCED, TXA / CLC / ADC $041C): only the objects' get the 9 bits.
    (0xFC16, '84 10 a8 a5 10', lambda s: jsr(s['wide_tile']) + bytes([NOP, NOP])),
    (0xFCE8, '8a 18 6d 1c 04', lambda s: jsr(s['wide_tile_player']) + bytes([NOP, NOP])),
    # The objects' probe relative to an object (sub_0x03FC2E, JMP loc_FD0D with the room x on 9
    # bits): past the ground the game keeps, the room's map's.
    ((0x1F, 0xFC79), '4c 0d fd', lambda s: jmp(s['wide_probe'])),
    ((0x1F, 0xFC39), 'bd 38 04 c9 21', lambda s: jsr(s['wide_probe_side']) + bytes([NOP, NOP])),
    # The AI's aim at the player (bank $12, handler 41: JSR $FF30, an angle from the 8-bit x's):
    # an object on the other page aims from the screen's edge.
    ((0x12, 0x9C6D), '20 30 ff', lambda s: jsr(s['wide_aim'])),
    ((0x1A, 0x800A), 'a9 00 85 05', lambda s: jsr(s['wide_draw_start'])),
    ((0x1A, 0x8026), 'bd 70 04 30 12',
     lambda s: jsr(s['wide_vis']) + branch(0x30, cpu(0x8029), cpu(0x803D))),
    ((0x1A, 0x80CE), 'b1 0a 30 18 18 65 02 b0 18 9d 03 02',
     lambda s: jsr(s['wide_sxl']) + jmp(cpu(0x80DA))),
    ((0x1A, 0x812A), 'a9 f8 38 f1 0a 30 18 18 65 02 b0 18 9d 03 02',
     lambda s: jsr(s['wide_sxr']) + jmp(cpu(0x8139))),
    # The edge spawns (margin_edge_spawns, its bit read by the code): the spawners' reads of an
    # edge's x (bank $14: tbl_85E4, tbl_8882, tbl_891D), the object's making (sub_8DFF).
    *[((0x14, a), 'b9 e4 85', lambda s: jsr(s['wide_edge_85e4'])) for a in (0x85F6, 0x866C, 0x8696, 0x86DF)],
    *[((0x14, a), 'b9 82 88', lambda s: jsr(s['wide_edge_8882'])) for a in (0x883F, 0x88A7, 0x89A6, 0x8A4E)],
    ((0x14, 0x8900), 'b9 1d 89', lambda s: jsr(s['wide_edge_891d'])),
    ((0x14, 0x8E05), 'a5 00 9d 38 04', lambda s: jsr(s['wide_spawn']) + bytes([NOP, NOP])),
    # The previews (margin_freeze, its bit read by the code): a spawner slot loaded with a column
    # (bank $14 sub_80FC), the spawners' turn of the objects' loop (the fixed bank, JSR $84EA),
    # the sprites' build's end, before the unused sprites are hidden (LDX $04 / LDY $07).
    ((0x14, 0x80FC), 'a4 76 be 0c 84', lambda s: jsr(s['wide_load'])),
    # The extra spawners (margin_freeze off): the slot just loaded (bank $14 sub_80FC, TXA / CLC /
    # ADC #$0D), a room's start (JSR sub_8369).
    ((0x14, 0x817E), '8a 18 69 0d', lambda s: jsr(s['wide_load_after']) + bytes([NOP])),
    ((0x14, 0x81F8), '20 69 83', lambda s: jsr(s['wide_clear_spawners'])),
    (0xFE8B, '20 ea 84', lambda s: jsr(s['wide_spawners'])),
    ((0x1A, 0x8041), 'a6 04 a4 07', lambda s: jsr(s['wide_previews'])),
]
# The game's code the hack's code relies on: (place, length): the sound update the hook goes on
# to, the band's RTS, the sprites' build after the x (both facings) and after the object test.
CHECKS = [(0xE24E, 0x06), ((0x14, 0x85E4), 2), ((0x14, 0x8882), 2), ((0x14, 0x891D), 4),
          ((0x14, 0x8E0A), 0x10), ((0x09, 0xB7F7), 0x01), ((0x1A, 0x80DA), 0x10), ((0x1A, 0x8139), 0x10),
          ((0x1A, 0x802B), 0x12), ((0x14, 0x8101), 0x08), ((0x14, 0x84EA), 0x03),
          ((0x14, 0x840C), 0x20), ((0x14, 0x92DA), 0x40), ((0x14, 0xA03F), 0x04),
          ((0x1A, 0x8045), 0x0E), ((0x1A, 0x8079), 0x10), ((0x14, 0x8505), 0x05),
          ((0x14, 0x8369), 0x06),
          ((0x1F, 0xFD0D), 0x05)]
# The aids: (component, label, label_fr, hooks).
AIDS = [
    # Invincible: the damage a hit deals ($8263 of bank $1C, Z set: still alive) is none; the
    # hit's knockback and the instant deaths (pits, crushers) stay the game's.
    ('invincible', 'Invincible', 'Invincible', [
        ((0x1C, 0x8263), 'ad 4e 05', 'a9 00 60'),
    ]),
    # Smooth scrolling: the NMI's last call, after the main script moved the camera (LDA #$00 /
    # JSR $ED14).
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'Défilement lissé (RAM du jeu)', [
        (0xE0B1, 'a9 00 20 14 ed', lambda s: jsr(s['wide_smooth']) + bytes([NOP, NOP])),
    ]),
    # Level select: the title's wait for Start or Select (LDA $F8 / AND #$30): Select opens the
    # game's debug menu.
    ('level_select', 'Level select (title: Select, room menu)',
     'Sélecteur de niveau (titre : Select, menu des salles)', [
         (0xE3BE, 'a5 f8 29 30', lambda s: jsr(s['wide_title'])),
     ]),
]


# ---------------------------------------------------------------------------------------------
# The builder (MMC5 in PRG mode 2: places in 8 KiB banks, the pack's in 16 KiB ones).

import os
import shutil
import subprocess
import sys
import zlib


PACK_START = 0x2000
PACK_SIZE = 0x1000
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
NOP = 0xEA


def jsr(target):
    return bytes([0x20, target & 0xFF, target >> 8])


def jmp(target):
    return bytes([0x4C, target & 0xFF, target >> 8])


def branch(opcode, at, target):
    offset = target - (at + 2)
    assert -128 <= offset <= 127, (hex(at), hex(target))
    return bytes([opcode, offset & 0xFF])


def bank8k(place):
    """A place as (8 KiB bank, CPU address): a CPU address alone is of the fixed bank."""
    if not isinstance(place, tuple):
        assert place >= 0xE000, hex(place)
        place = (FIXED, place)
    if EUROPE_ON:
        return EUROPE_PLACES.get(place, place)
    if JAPAN_ON:
        return JAPAN_PLACES.get(place, place)
    return place


def pack_place(place):
    """The pack's place: the 16 KiB bank and an address whose low 14 bits are the offset."""
    bank, address = bank8k(place)
    return bank >> 1, 0x8000 | ((bank & 1) << 13) | (address & 0x1FFF)


def offset_of(place):
    bank, address = bank8k(place)
    return bank * 0x2000 + (address & 0x1FFF)


def new_bytes(value, sym):
    """A hook's new bytes: bytes, a hex string, or a function of the symbols."""
    if callable(value):
        value = value(sym)
    if isinstance(value, str):
        value = bytes.fromhex(value)
    return bytes(value)


def tool(name):
    return [name] if shutil.which(name) else ['wsl', '-e', name]


def wsl_path(path):
    if shutil.which('ca65'):
        return path
    drive, rest = os.path.splitdrive(os.path.abspath(path))
    return '/mnt/' + drive[0].lower() + rest.replace('\\', '/')


def assemble(defines=()):
    build = os.path.join(ROOT, 'build')
    os.makedirs(build, exist_ok=True)
    cfg = os.path.join(build, 'wide.cfg')
    open(cfg, 'w', newline='\n').write(
        f'MEMORY {{ CODE: start = ${PACK_START:04X}, size = ${PACK_SIZE:04X}, '
        'fill = yes, fillval = $FF, file = %O; }\n'
        'SEGMENTS { CODE: load = CODE, type = ro; }\n')
    obj = os.path.join(build, 'wide.o')
    binary = os.path.join(build, 'wide.bin')
    labels = os.path.join(build, 'wide.labels')
    subprocess.run(tool('ca65') + ['-g'] + [a for d in defines for a in ('-D', d)]
                   + [wsl_path(os.path.join(ROOT, 'src', 'wide.s')), '-o', wsl_path(obj)], check=True)
    subprocess.run(tool('ld65') + ['-C', wsl_path(cfg), '-o', wsl_path(binary), '-Ln',
                                   wsl_path(labels), wsl_path(obj)], check=True)
    sym = {}
    for line in open(labels):
        parts = line.split()
        if len(parts) >= 3 and parts[0] == 'al':
            sym[parts[2].lstrip('.')] = int(parts[1], 16)
    return open(binary, 'rb').read(), sym


def pack(data, out):
    tools = os.environ.get('ZAXNES_TOOLS')
    if not tools or not os.path.isfile(os.path.join(tools, 'hackpack.py')):
        sys.exit('ZAXNES_TOOLS: the rust/tools folder of Zaxnes (its hackpack.py) is needed')
    sys.path.insert(0, tools)
    import hackpack
    extra = [d for d in os.environ.get('WIDE_DEFINES', '').split(',') if d]
    code, sym = assemble((['EUROPE'] if EUROPE_ON else []) + (['JAPAN'] if JAPAN_ON else [])
                         + extra)
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF
    name = NAME.replace('(USA)', '(Europe)') if EUROPE_ON else NAME
    if JAPAN_ON:
        name = 'Akumajou Densetsu (Japan) widescreen'
    result = hackpack.Pack(name, code[:used], region='pal' if EUROPE_ON else 'ntsc',
                           mappers=(24,) if JAPAN_ON else MAPPERS)

    def hook(group, place, original, new):
        if EUROPE_ON and place in EUROPE_ORIGINAL:
            original = EUROPE_ORIGINAL[place]
        if JAPAN_ON and place in JAPAN_ORIGINAL:
            original = JAPAN_ORIGINAL[place]
        original = bytes.fromhex(original)
        new = new_bytes(new, sym)
        new = new + bytes([NOP]) * (len(original) - len(new))
        assert len(new) == len(original), place
        at = offset_of(place)
        assert data[at:at + len(original)] == original, f'{place}: not the expected bytes'
        group.hook(*pack_place(place), original, new)

    core = result.component('widescreen').group('core', label='Base', label_fr='Base')
    for place, length in CHECKS:
        core.check(*pack_place(place), length)
    for place, original, new in HOOKS:
        if JAPAN_ON and place in JAPAN_NONE:
            continue
        hook(core, place, original, new)
    for component, label, label_fr, places in AIDS:
        group = result.component(component).group(component, label=label, label_fr=label_fr)
        for place, original, new in places:
            hook(group, place, original, new)
    # Portable savestates: a state made with or without the hack goes on the same in the other
    # mode (the hack keeps nothing of the game's state of its own).
    result.states(to_off=True, to_on=True)
    built = result.build(data, PRG_BANKS * 0x4000)
    open(out, 'wb').write(built)
    print(f'{out}: {len(built)} bytes ({used} of code, {len(core.hooks)} hooks), '
          f'pack CRC {zlib.crc32(built):08X}')


def main():
    image = open(sys.argv[1], 'rb').read()
    header = 16 if image[:4] == b'NES\x1a' else 0
    data = image[header:]
    global EUROPE_ON, JAPAN_ON
    assert zlib.crc32(data) in (SOURCE_CRC, EUROPE, JAPAN), f'not {NAME[:-11]}, its European build or Akumajou Densetsu'
    EUROPE_ON = zlib.crc32(data) == EUROPE
    JAPAN_ON = zlib.crc32(data) == JAPAN
    if len(sys.argv) > 3 and sys.argv[2] == '--pack':
        pack(data, sys.argv[3])
        return
    sys.exit('usage: build.py <rom> --pack <out.zxpk>')


if __name__ == '__main__':
    main()
```
