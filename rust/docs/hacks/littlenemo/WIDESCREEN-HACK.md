# Little Nemo: The Dream Master (USA): the widescreen hack

This document describes completely the modification of *Little Nemo: The Dream Master (USA)* that
Zaxnes ships as a built-in hack pack. The appendices hold the new code and the build script, which
writes every hook after checking the bytes it replaces.

Studied from the local disassembly in `littlenemowide/disasm/zaxnes-local` (`SOURCE.txt`: rebuilt
byte for byte; its `HANDOFF.md` and `ram.inc` are static notes, several of them wrong: the
corrections are listed in `SOURCE.txt`). Its banks are 8 KiB banks shown at `$8000`; the code
the game runs from a bank mapped at `$A000` (the strip drawer of bank 0, the enemies' handlers of
banks 0-8) was read from the ROM's bytes with a 6502 disassembler at its `$A000` addresses, as
this document gives them.

Every option of the list is here, in the three builds: the USA's, the European (PAL) and the
Japanese *Pajama Hero Nemo* (section 3, "The other builds").

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Little Nemo: The Dream Master (USA)*, MMC3, 128 KiB PRG, 128 KiB CHR-ROM |
| Source data (iNES header excluded) | CRC-32 `5B4B6056` |
| Pack | `littlenemo-widescreen.zxpk` (format 2, NTSC, MMC3) |
| Other builds | *Little Nemo: The Dream Master (Europe)*, `E0FFFBD2`, `littlenemo-europe-widescreen.zxpk` (PAL); *Pajama Hero Nemo (Japan)*, `3BE91A23`, `pajamahero-japan-widescreen.zxpk` |
| Changes | new code in the zone fantome (`$2000`; the extension's registers and RAM at `$3000`-`$3FFF`), hooks in the fixed banks and in banks 5, 6 and 10; nothing in the game's free space |

## 2. The game

- MMC3 in PRG mode 0: banks 14 and 15 fixed at `$C000`/`$E000`; `$4A` and `$4B` keep the banks
  put at `$8000` and `$A000` (`$FCA3`, `$FCB0`).
- **Tasks.** The logic runs in four cooperative tasks (the scheduler `$FC1B`; a task sleeps N
  frames with `$FC7F`); when every task waits, the scheduler waits for the NMI at `$FC33`
  (`LDA $13 / BEQ`, the catalogue's idle loop). The NMI (`$F4D9`) does the sprite DMA from
  `$0200`, the nametable strip and the palette, the scroll (`$F819`: `$1C` across, `$1D` down),
  the status bar's IRQ split (`$15` on in play), the sound (banks 12 and 13), the pads (`$25`
  held, `$29` new: A `$01`, B `$02`, Select `$04`, Start `$08`, Up `$10`, Down `$20`, Left `$40`,
  Right `$80`) and sets `$13 = $88` (`$F9C0`).
- **The play task** (`$D0AB`, each frame): the attack's input (`$D4C0`), the object loop
  (`$D581`), bank 0 at `$A000` and its camera (`$B26F`) and strip drawer (`$B6B2`), Nemo's
  attacks against the enemies (`$DD9A`) and the list's scan (`$D34A`). The sprite task (`$D0E5`)
  puts banks 10 and 11 in and builds the sprites (bank 10 `$8000`).
- **The camera**: across `$55:$56` (high, low; `$57` its fraction), down `$58:$59` (`$5A` its
  fraction); `$1C` is `$56`, `$1D` the camera down modulo 240. `$97` is the dream (0-7), `$99`
  the area; an area's screens are `$69`-`$6A` across and `$6B`-`$6C` down.
- **A dream's world**: the bank `$4A` (the dream's number) at `$8000` holds it. The screen
  (256 x 256 pixels) at the word `$6D` plus `((x_high >> 1) & 8 | y_high) << 4 | (x_high & 15)`
  (`$FF`: none); its 32x32 blocks, 64 bytes at `$8900 + 64 x screen`; a block's four 16x16
  metatiles at the pages `$85`-`$88`; a metatile's four tiles at the pages `$80`-`$83`, its
  colours in bits 6-7 of `$8400` + the metatile, its kind in bits 0-3 (6: a lock, whose opened
  form is listed at `$06A2`, `$9D` bytes, its tiles at `$9E`-`$A1`). The game draws a row of 32
  tiles when the camera moves down or up and a column when it moves across (bank 0 `$B6B7` and
  `$B8BC`, the NMI `$F51A`/`$F594`), into the nametable at `$2000` and the same into rows 0-23
  of `$2800`, whose rows 24-29 hold the status bar; the mirroring is horizontal: the columns are
  modulo 32, the rows modulo 240 (the table at the word `$67`).
- **The objects.** 16 slots (`$0480` + slot and every `$10` up to `$0690`): 0 Nemo, 1 the animal
  he rides or feeds, 2-13 the enemies (`$D8FB`), 14 and 15 his candy and his scepter's swing
  (`$D8E1`). An object's x is `$04C0:$04D0`, its y `$04F0:$0500`, in the world, on 16 bits.
- **The list.** Each frame (`$D34A`) the scan looks at three screens across (from the camera less
  32) and one down (alternating), and makes each entry (a kind, a place in the screen by 16
  pixels) whose place is in `[camera - 32, camera + 288)` across and `[camera - 40,
  camera + 232)` down and whose made flag (`$0780` + entry) is clear, through its kind's handler
  (`$D424`, the table `$EB9D`). The object loop (`$D581`) removes the objects past the same band
  (`$D5B9`) and clears their made flag (`$D8B4`), so the list makes them again. Some kinds are
  made only off the screen plus 16 (`$D43C`) or only on it (`$D48B`).
- **The enemies' CHR.** An enemy's kind is its CHR bank (`$D8FB`'s A): the area's (`$49`, group
  3) or the changing one (`$48`, group 2, `$4E` of them alive): a kind of group 2 other than
  `$48` is not made while one is alive (`$D91A`).
- **The collisions** take 16-bit distances in the world: an enemy against Nemo (`$E031`, its flag
  8 out of it), Nemo's candy and scepter (slots 14, 15) against the enemies (`$DD9A`, flag 4 out
  of it). A touch costs Nemo one life point (`$E0C4`, `$05D0` of slot 0) unless he blinks
  (`$0630`). The pits (`$D621`), the spikes (tile kind 7, in his handlers of banks 3, 7 and 8) and
  the scrolling's squeeze (`$D66A`) kill at once (`$D887`).
- **The game's own dream select**: on the title, the code Up, Select, Left, Right, A, A, B
  (`$C9F7`, the table `$CAD7`) opens "DREAM SELECT" (`$CA1E`): A picks the next dream (`$97`, at
  most 7), Start begins it.

## 3. The hack

- **The margins** are Zaxnes' margin decoder for this game
  (`rust/crates/zax-nes/src/wide_decode/littlenemo.rs`): each margin column read from the dream's
  map as the strip drawer reads it (the screen, the block, the metatile, the tile and its colours,
  a lock's opened tiles from `$06A2`), at the world row whose nametable row is the row's nearest
  the camera down, within the area's screens. A row is kept only when 26 of its 32 visible
  columns show the dream's tile with its palette in the attributes, and of the columns whose tile
  is not the row's fill (its most frequent tile: the sky, a wall's blank) nor tile 0, four at
  least (all of them when the row has fewer): blank tiles alone never make a row match, so the
  title, the story screens, the dialogues and the status bar keep empty margins. The decoder draws
  the masked left column (`$19` = `$18`).
- **The core** is the reset vector alone (`$FFFC`, `wide_boot`): the margin asked for once, then
  the game's reset after its `SEI / CLD`; the path takes 14 cycles more, two polls exactly of the
  reset's wait for the PPU (`LDA $2002 / BPL`, 7 cycles), which so ends on the game's own cycle.
  No code of the core runs in a frame: with every option off the game is the original, byte for
  byte (section 5). Every other part is an option's component, applied only with its option on.
- **The enemies in the margins** (component `margin_enemies`: every hook below but the aids';
  the options that depend on it read their bits in its code). The sprite task's build
  (`wide_spr_build`) asks for the margin again each frame (after a state load) and declares the
  sprite page `$02`. The objects' margin OM is the host's margin, at most 160, a multiple of 8.
  With OM:
  - the scan's window starts at the camera less 32 less OM (`$D35C`, `wide_win_left`), tries four
    screens across (`$D3C5`, `wide_win_count`) and takes an entry within 320 + 2 x OM (`$D3F7`,
    `wide_win_dx`), which also notes whether it is outside the original's window;
  - the removal band becomes `[-32 - OM, 288 + OM)` (`$D5B9`, `wide_band`);
  - the pop-in tests of an entry outside the original's window use the wide view (`$D44D`,
    `$D49C`); an entry of the original's window keeps the game's test, or one that came in while
    the scan could not make it (its slots, the CHR banks), and is now in the wide view, would
    never be made (found in Dream 8, the camera rising to its first spider);
  - the sprite build (`$D0F6`, `wide_spr_build`, the page `$02` declared at `$500C`; bank 10
    `$8043`, `wide_spr_obj`; bank 10 `$812E`, `wide_spr_x`) places each sprite on 16 bits: on the
    screen as the game does, in the console's page; in a margin of OM on the extension's second
    sprite page (`$3300`, `$5007` bit 2 while it holds sprites; its tile and attributes as the
    game's `$8133`-`$8145` makes them, its high byte and grey flag at `$3400 + 4n`), and skipped in
    the console's page; past it skipped as the game skips one past the screen's edge. The game's
    own build (its order turning each frame, its stop at `$75` = `$40`, `$80F7`) so fills the
    console's page with the original's sprites only: a margin's sprite never takes the slot of one
    on the screen. The build's carry is kept for the random number's stir after it (`$D0FE`).
  An object in a margin acts and collides with 16-bit distances as on the screen; the scan's
  window being the band, the list makes every entry it makes in the original, the wide band's
  added. Without OM (margin 0) each test is the game's own code.
- **Asleep enemies** (`margin_freeze`, tint `margin_freeze_tint`). An entry of the list (only the
  list's: the game's other spawns never sleep) made outside the original's window sleeps
  (`$D41E`, `wide_spawn`): the object loop's call of its handler (`$D599`, `wide_ai`) is skipped,
  Nemo's touch (`$E038`) and his attacks (`$DDB6`) leave it out (as the game's own flags 8 and 4),
  until it reaches the place the original would have made it (`wide_band`): the original's band,
  `[-32, 288)`, or, for a kind the game makes only on the screen (`$D48B`, its `$A2` set: across
  in `[0, 256)` and down above `$C1`; made in a margin through `wide_pop_in`, noted per slot in
  `WV_WAKE`), that same test on the object's place. Its sprites are grey with the tint. A slot
  given back clears its sleep (`$D8B4`, `wide_kill`).
- **Slotless sleepers** (`margin_freeze_slotless`). An asleep spawn that made one enemy slot
  (2-13: the animal's slot 1 keeps its own), linked to
  its entry (`$04A0`, made flag set), is kept as a record (8): every byte of its slot (`$0480` to
  `$0690`) copied out, the slot given back as the game gives one back (`$D8B9`: its group's count
  less 1), its made flag kept so that the list does not make it again. After the game's sprites
  (`wide_spr_build`) each record whose CHR bank is shown is drawn by the game's own drawing of an
  object (bank 10 `$8043`) on a free slot whose bytes are put back after. At the scan's first
  screen each frame while a record is in use (`records_upkeep`) a record that reaches the place
  the original makes its entry (the sleepers' wake test, its own per record) is put back in the
  first free slot of 2-13 with its group's count, its CHR bank allowed, else it waits; one past
  the wide band is dropped and its made flag cleared (the list makes it again); one whose made
  flag the game cleared is dropped (a death's restart: the objects removed, `$CB32`, the flags
  counted down, `$DB05`); all are dropped on another area or a camera jump.
- **The reserve** (`margin_reserve`). A spawn outside the original's window, kept in its slot or
  as a record (which goes back to a slot under the same CHR rule), leaves two of the slots 2-13
  free and never takes the changing CHR bank of group 2 (a kind the game would then refuse in the
  original's window, `$D91A`): the slot finder (`$D8FB`, `wide_slot_rule`) leaves the handler as
  the game does when no slot is free (`$D90B`), and the scan tries it again at each frame, at the
  latest in the original's window by the game's own tests. Six kinds find their slot with a loop
  of their own (their spawn handlers): kind `$50` (bank 3 `$BC42`), `$35` (bank 4 `$B66C`), `$57`
  and `$58` (bank 6 `$BE61`, `$BEE4`), one slot of group 3 each; kind `$3F` (bank 3 `$B7EA`, slots
  X and X - 1 free, group 1) and kind `$24` (bank 6 `$B641`, slots X and X - 1, both made, group
  3) take two. Their slot found (`wide_inline_*`, in place of its first store) runs the same
  test, two slots more for the two-slot kinds, and a spawn that waits leaves the handler as the
  loop's own end. The other kinds of the list take one slot through `$D8FB` (a scan of the 96
  spawn handlers, `probes/multislot.py`; its other calls, bank 5 `$9897` and bank 6 `$9883` /
  `$9A3A`, are handlers of awake objects). The animal's slot 1 (its finder `$D8CF`, the slot found
  at `$D8DB`, `wide_slot_animal`): the game has one, so a margin's spawn never takes it (an asleep
  animal there would make the game refuse the original's next animal entry) and leaves the handler
  as the finder's own `$D8D8`. Checked by a build where every margin spawn waits (section 5).
- **Edge spawns** (`margin_edge_spawns`). The objects the enemies' handlers make at the screen's
  edge rather than from the list: at the camera plus 256 (bank 5 `$B0E9`, the AI of kind `$18`;
  bank 6 `$B809`, `$BC2C`, `$BD27`, the kinds `$2C`, `$3B` and `$3C`) and at a random one of the
  camera less 8, plus 264 or the screen's bottom (bank 5 `$B164`, kind `$1C`, the table `$B1C0`).
  With the option they are made OM further out (`wide_edge_right`, `wide_edge_table`): past the
  wide view's edge by as much as the game puts them past the screen's, with the band's 32 pixels
  of slack kept. Capped by the game: the handlers' own counts and slots.
- **Nemo's attacks** (`nemo_attacks_4_3`, off by default). Slots 14 and 15 (the candy thrown, the scepter's
  swing; the enemies never take them, `$D8FB`): on, they keep the original's band and are not
  drawn in the margins; off, they fly on to the wide band, drawn there, and hit an enemy there
  (the game's 16-bit test, `$DD9A`). The candy flies some 40 pixels and the scepter swings at
  Nemo's side, so they reach a margin only near the screen's edge.
- **CPU time.** The hack's work runs in the play and sprite tasks. With `margin_enemies` on and
  `no_slowdown` off, the sprite build asks for 16 lines of overclock without an objects' margin
  (the hooks' own work, some 2000 cycles in a frame of many objects) and 128 with one (the scan's
  fourth screen, the margins' objects and sprites), which Zaxnes ends at the scheduler's wait
  (`$FC33`). Measured from power-on, Dream 1, the same inputs, 6000 frames, on the lag frames (a
  task still running at the frame's end): the original 19; margin 0, 0 lines 51, 12 lines 25, 16
  lines 19 (other frames), 20 lines 14; margin 128, 64 lines 1820, 96 lines 68, 112 lines 34, 116
  lines 29, 118 lines 30, 120 lines 28, 122 lines 21, 123 lines 22, 124 lines 1680 (the run on another
  path), 125 lines 16, 126 lines 17, 128 lines 16: no value gives 19 exactly, 128 keeps clear of 124. With
  `margin_enemies` off no code runs and no line is asked for.
- **No slowdown** (component `no_slowdown`, on): the NMI's start (`$F4E0`, `LDA $18 / AND #$7B`)
  becomes `JSR wide_clock`: overclock 255 first (and the margin asked for again).
- **Smooth scrolling** (component `smooth_scroll`): the scheduler's end of the frame (`$FC2F`,
  `LDA #$00 / STA $13`), every task done: in play only (the split `$15` on), the camera across
  `$55:$56` and its fraction `$57`, down `$58:$59` and `$5A`, the playfield over the status bar
  from line 192.
- **Invincible** (component `invincible`), bytes only: an enemy's touch or its shot no longer
  costs life (`$E0BE`: `LDA $0630` made `LDA #$01`, the game's own skip while Nemo blinks after a
  hit). The pits (`$D621`), the spikes (tile kind 7) and the scrolling's squeeze (`$D66A`) still
  kill (the label names them): they
  are the game's instant deaths (`$D887`), without a way out. The game has no debug
  invincibility of its own.
- **Level select** (component `level_select`): Select on the title (`$CA0A`, `wide_title_select`)
  opens the game's own hidden dream select, the one its code opens (`$CA1E`): A picks the next
  dream, Start begins it. Its story flags are the game's (a dream reached so is as the select
  gives it).

**The other builds** (`tools/build.py`, `BUILDS`). *Little Nemo: The Dream Master (Europe)*
(`E0FFFBD2`, PAL) and *Pajama Hero Nemo (Japan)* (`3BE91A23`), from the Hackset's archive, share
one RAM layout, found against the USA's code (`probes/reloc.py`, `probes/zpmap.py`): the hooks of
banks 5, 6 and 10 are the USA's; the fixed bank's code is moved by a few bytes (Europe 4 to 5
bytes down, Japan 2 to 3 up, the Japanese title's select 7 up), every absolute operand with it;
their zero page is one byte lower than the USA's from `$7B` up (the scan's counter `$A4` is their
`$A3`, the area `$99` their `$98`, the dream `$97` their `$96`, the opened locks' count and tiles
`$9D`/`$9E` their `$9C`/`$9D`). Each build's pack lists its places, the game's bytes its two
relocated calls and the scan's counter have there, and the `wide.s` defines of its addresses
(`SCAN_TRY`, `AREA`, `LIST_SPAWN`, `AI_DISPATCH`, `SELECT_MODE`); the decoder reads their locks
at their own zero page (`EUROPE_JAPAN`). The European pack is a PAL pack.

Not here, for this game: nothing of the list.

## 4. Options and aids

| Key | Bit | Default | What it does |
|---|---|---|---|
| `margin_enemies` | 0 | on | the enemies made, moving and drawn in the margins (up to 160 pixels) |
| `invincible` | 1 | off | an enemy's touch or shot costs no life; pits, spikes and the scrolling's squeeze still kill |
| `no_slowdown` | 2 | on | extra CPU time each frame (overclock 255): no lag frames |
| `smooth_scroll` | 3 | off | the camera across and down reported to Zaxnes |
| `level_select` | 4 | off | Select on the title opens the game's dream select |
| `margin_freeze` | 5 | off | enemies made in a margin asleep until they reach where the game makes them |
| `margin_freeze_tint` | 6 | off | the asleep enemies in grey |
| `nemo_attacks_4_3` | 7 | off | the candy and the scepter's swing kept to the original's band, unseen in the margins |
| `margin_edge_spawns` | 8 | on | the objects made at the screen's edge made at the wide view's edge |
| `margin_reserve` | 9 | on | margin spawns leave two slots free, never take the changing CHR bank, wait when they cannot |
| `margin_freeze_slotless` | 10 | off | asleep enemies are pictures and take no slot |

With the widescreen off, the game is the original (the pack's widescreen is not applied). With
every option off, at any margin, it is the original byte for byte (no code runs in a frame). With
`margin_enemies` on at margin 0 the game's logic is the original's but its timing is not: the
hooks' work and their overclock lines are not cycle-exact, the lag frames differ (19 against 19, at other frames,
on the run of section 5) and with them the random number stirred once per run of the sprite task
(`$AD`-`$B0`, `$D0FE`); a movie recorded without the pack may lose sync there (section 5).

## 5. Checks

All with the probe (`probes/`), from power-on, margin 128 unless said.

- The decoder against the nametables (Dream 1, 7 places of a run across and down): every visible
  row and column the game has drawn matched (918 to 949 of 960 tiles; the others the row or column
  the game is drawing and the rows past the playfield). Pictures of Dreams 1-8 at margin 128: the
  margins joined to the centre, empty past the area's screens (again with the row check comparing
  palettes and the non-blank tiles: Dreams 1, 3, 4, 6, 8). The row check's unit tests
  (`littlenemo.rs`): a row of the dream matches; the same row with its six non-blank tiles blank
  (26 of 32 still matching, the old count's pass) and the same row in other colours do not.
- The enemies (Dream 1): drawn in both margins with their 16-bit x (three hedgehogs at -116 to
  -11 in the left margin at frame 4300); the made entries of Dreams 1-8 against the original over
  4000 to 8000 frames, the same paths: every entry the original makes is made, earlier for those
  the wide window reaches first, and a few more (the wide band's).
- The margins' sprites: from a state of Dream 1 at frame 4100 with 18 sprites on the second page,
  four frames at margin 128 and at margin 0: the console's page shows the same visible sprites
  (24, 24, 24, 27), the margins' only on the second page.
- The reserve: the build where every margin spawn waits (`RES_KEEP=12`): Dreams 1-8 make the
  original's entries, at the original's frames for the kinds that take an enemy slot (Dream 1: the
  entries `$1D`, `$1E`, `$1F` at frames 3918, 4146, 4192 as the original's); with slotless on, the
  same build takes no record in 6000 frames of Dream 1 (before the fix: records of entries `$1C`,
  `$20`, `$21`, made through the kinds' own loops and while the record test skipped the rule), and
  Dreams 2-8 make the original's entries, every one first made at the original's frame (before
  the animal's slot was held: Dream 2 entry `$1E` at 2440 against 2626, Dream 8 entry `$07` at
  1502 against 1626, an animal made in a margin through `$D8CF`). The original of these checks
  is the run without the pack and with no option set: the probe applies a ROM's pack components
  as aids even with its built-in patches off (`PATCH=0` with `OPTS` 7E1 runs `margin_enemies`).
- The screen's wake test: Dream 1, a kind of `$D48B` made asleep in the right margin (x `$03C0`,
  frame 3900); from a state at frame 4100 (camera `$0258`), its x put at the camera plus 270 (in the
  original's band, off the screen) it stays asleep 40 frames; at the camera plus 200 it wakes at
  once (x 200, down `$1E`).
- A death's restart: a state at frame 3900 with two records (entries `$1C`, `$1D`), Nemo dropped
  into the pit (`POKE 3:04F0:03`): the game clears their made flags; the records are dropped at the
  scan's first frame after the restart (frame 330), the list makes the entries again.
- Asleep: Dream 1, frame 4030: slots 3-5 asleep at x 346 to 354, their 13 sprites tinted (the
  extension's sprite flags); slotless: records taken and put back at x 285 to 287 (the band's
  edge).
- Edge spawns: Dream 1, an object made at the camera plus 256 (`wide_edge_right`) made at x 384
  with the option, 256 without.
- Nemo's attacks: a candy put at x 328: removed at once with the option, kept and drawn to x 360
  without it.
- Invincible: Dream 1, 8000 frames: life 3 kept (without it: 2 from frame 4624).
- Level select: Select then A three times on the title, Start: Dream 4, Night Sea (`$97` = 3);
  every dream reached this way.
- Smooth scrolling (`SMOOTHLOG`, Dream 1, M = 128): 566 moving frames, offset 0 (the playfield's
  nametable bit is not the camera's: a constant 256, harmless).
- Parity, from power-on, the same inputs (Dream 1, 6000 frames), nothing pinned: every option off
  at margin 0 and at margin 128 against no pack: RAM, PRG-RAM and nametables the same at frames
  1000 to 6000, stack included (the reset's two polls). The same for the European and Japanese
  builds (4000 frames). `margin_enemies` on at margin 0: the logic the original's, the lag frames
  19 against 19 at other frames (section 4), the run then differs by its timing and the random number.
- The other builds, each with its pack (every part found, 28 of 28 hooks and checks): Dream 2
  reached through the game's own code, its margins and enemies drawn (pictures); the made entries
  of Dreams 2 and 8 against the build's original over 4000 frames: none lost (Europe 4 and 1 more
  from the wide band, Japan 1 and 1); the level select gives Dream 3 after A twice (`$96` = 2);
  invincible: Dream 2, life 3 kept at frame 3200 (without it: Europe 0, Japan 2 at frame 2600).
- Not checked in play: a lock opened (no key carried that far by the probe; the decoder reads the
  list as `$B80B`-`$B83F`), the edge spawns of banks 5 and 6 other than the bee (Dreams 2-7 not
  played far), the vertical smooth y against the picture (only x measured), the smooth scrolling,
  Nemo's attacks and the CPU lines in the European and Japanese builds (the USA's code at their
  places; the PAL build's longer frame leaves the same lines enough).

### A. `src/wide.s`

```asm
; Little Nemo: The Dream Master (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates, the game's RAM and ROM, the extension's RAM). Its
; registers and RAM are at $3000-$3FFF. Talks to the Zaxnes widescreen extension
; (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The margins are the decoder's (rust/crates/zax-nes/src/wide_decode/littlenemo.rs): the dream's
; screens, from the game's own map.
;
; The game runs its logic in tasks (the scheduler $FC1B, its wait for the NMI at $FC33); the NMI
; ($F4D9) uploads, plays the sound and reads the pads. The margin is asked for once, at the reset
; (wide_boot: the core's only hook, whose path ends the reset's wait on the game's own cycle): no
; code of the core runs in a frame. The enemies' code below is the component margin_enemies (its
; hooks applied only with that option on; the options that depend on it read their bits), and
; with no objects' margin it gives the game's own results. Each aid's code runs only while its
; option is on.

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: the margin the host offers
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_LAYOUT     = EXT + $007    ; bit 5: the sprites' high bytes kept per sprite page
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
WIDE_PAGE       = EXT + $00C    ; W: the sprite page built (its high bytes cleared)
WIDE_OPTIONS_HI = EXT + $01D    ; R: the options' bits 8-15
WIDE_SPRHI      = EXT + $100    ; W: sprite n's high byte of x at +4n, its flags at +4n+1
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

OPT_ENEMIES     = $01           ; bit 0: margin_enemies
OPT_NO_SLOWDOWN = $04           ; bit 2: no_slowdown
OPT_FREEZE      = $20           ; bit 5: margin_freeze
OPT_TINT        = $40           ; bit 6: margin_freeze_tint
OPT_ATTACKS_4_3 = $80           ; bit 7: nemo_attacks_4_3
OPT_EDGE        = $01           ; bit 8 (second byte): margin_edge_spawns
OPT_RESERVE     = $02           ; bit 9 (second byte): margin_reserve
OPT_SLOTLESS    = $04           ; bit 10 (second byte): margin_freeze_slotless

.ifndef MAX_MARGIN
MAX_MARGIN      = 248           ; the decoder fills any margin the host offers
.endif
OM_MAX          = 160           ; the objects' margin at most: the scan's window of 320 + 2 x OM
                                ; pixels spans 4 screens at most (the scan tries 4)
.ifndef HACK_LINES
HACK_LINES      = 128           ; the scanlines of CPU time the margins' objects take (the scan's
.endif                          ; fourth screen, the objects made in the margins, their sprites):
                                ; measured from power-on, Dream 1, the same inputs, 6000 frames,
                                ; margin 128: lag frames 1820 at 64 lines, 68 at 96, 34 at 112,
                                ; 29 at 116, 30 at 118, 28 at 120, 21 at 122, 22 at 123, 1680 at
                                ; 124 (another path), 16 at 125, 17 at 126, 16 at 128; 19 without
                                ; the pack. None gives 19 exactly; 128 keeps clear of 124.
.ifndef HACK_LINES_0
HACK_LINES_0    = 16            ; margin_enemies on, no objects' margin: the hooks' own work (their
.endif                          ; JSRs, in a frame of many objects some 2000 cycles). Measured from
                                ; power-on, Dream 1, the same inputs, 6000 frames, margin 0: lag
                                ; frames 19 without the pack; with it 51 at 0 lines, 25 at 12, 19 at
                                ; 16 (other frames), 14 at 20. margin_enemies off: no code, no lines.
.ifndef RES_KEEP
RES_KEEP        = 2             ; enemy slots a margin's spawn leaves free (a test build sets 12:
.endif                          ; every margin spawn waits for the original's window)

; The game.
CAMERA_X_HIGH   = $55           ; the camera across: high byte, low byte, fraction
CAMERA_X        = $56
CAMERA_X_FRAC   = $57
CAMERA_Y_HIGH   = $58           ; the camera down: high byte, low byte, fraction
CAMERA_Y        = $59
CAMERA_Y_FRAC   = $5A
SPLIT_ON        = $15           ; the status bar's IRQ split (0 on the title and story screens)
FRAME_FLAG      = $13           ; the NMI's flag for the scheduler
.ifndef AREA
AREA            = $99           ; the dream's area
.endif
.ifndef SCAN_TRY
SCAN_TRY        = $A4           ; the spawn scan's screen across (0-2, the hack's 0-3)
.endif
ENTRY           = $42           ; the list entry being made
CHR_GROUP2      = $48           ; the CHR bank of the enemies of group 2 (the one that changes)
CHR_GROUP3      = $49           ; the CHR bank of the enemies of group 3 (the area's)
GROUP2_COUNT    = $4E           ; how many objects of group 2 are alive
GROUP_COUNTS    = $4C           ; the groups' counts ($4C + the group, $D8B4)
MADE            = $0780         ; the list's made flags, by entry
SPRITES         = $75           ; the sprite build's next sprite
TEMP_X          = $3F           ; the sprite build's x of the sprite (low byte)
OBJ_TYPE        = $0480         ; per slot: 0 free, $80 an enemy or Nemo, $20, $40
OBJ_GROUP       = $04B0
OBJ_XHI         = $04C0
OBJ_X           = $04D0
OBJ_YHI         = $04F0
OBJ_Y           = $0500
OBJ_FLIP        = $0580
OBJ_FRAME       = $05C0
OBJ_FLAGS       = $05E0
OBJ_HURT        = $0630
OBJ_STUN        = $0650
.ifndef LIST_SPAWN
LIST_SPAWN      = $D424         ; the list's spawn of entry $42 (its kind's handler)
.endif
.ifndef AI_DISPATCH
AI_DISPATCH     = $D6C3         ; an object's handler
.endif
SPRITE_BUILD    = $8000         ; bank 10: the sprite build (the sprite task, $D0F6)
SPRITE_OBJECT   = $8043         ; bank 10: one object's sprites
.ifndef RESET_NEXT
RESET_NEXT      = $F446         ; the reset after its SEI and CLD ($F444)
.endif
.ifndef SELECT_MODE
SELECT_MODE     = $CA1E         ; the title's dream select (after its code is entered)
.endif

; Hack RAM.
WV_LO           = EXT + $200    ; scratch
WV_HI           = EXT + $201
WV_LIM          = EXT + $202
WV_LIMH         = EXT + $203
WV_BM           = EXT + $204    ; the band's margin of the test
WV_K            = EXT + $205    ; the test's offset and width (wide_test)
WV_WL           = EXT + $206
WV_WH           = EXT + $207
WV_OMW          = EXT + $208    ; the objects' margin of this scan
WV_MARGIN       = EXT + $209    ; the entry being made is outside the original's window
WV_INSPAWN      = EXT + $20A    ; a margin spawn runs (1: the reserve's rules, 2: a record)
WV_OMS          = EXT + $20B    ; the objects' margin of this sprite build
WV_SLOT         = EXT + $20C    ; the sprite build's object
WV_ISREC        = EXT + $20D    ; the sprite build draws a record
WV_H            = EXT + $20E    ; a sprite's x high byte
WV_TF           = EXT + $20F    ; a sprite's tint
WV_SLEEP        = EXT + $210    ; 16: a slot asleep (made in a margin)
WV_PRE          = EXT + $220    ; 16: the slots' types before a margin spawn
WV_AREA         = EXT + $230    ; the area and the camera of the records
WV_CAMH         = EXT + $231
WV_N            = EXT + $232    ; scratch: a count, a record, a slot
WV_R            = EXT + $233
WV_S            = EXT + $234
WV_NEWS         = EXT + $235    ; the new slot of a margin spawn, how many
WV_NEWN         = EXT + $236
WV_E            = EXT + $237
WV_SAVE         = EXT + $238    ; 8: a slot's bytes kept while a record is drawn with it
RES_SIZE        = 8             ; records of slotless sleepers
WV_RUSE         = EXT + $240    ; 8: a record in use
WV_RENT         = EXT + $248    ; 8: its list entry
WV_RKIND        = EXT + $250    ; 8: its CHR bank (group 2)
WV_RWAKE        = EXT + $258    ; 8: its wake test (as WV_WAKE)
WV_WAKE         = EXT + $260    ; 16: a sleeper's wake test: 0 the band's, 1 the screen's ($D48B)
WV_P2N          = EXT + $270    ; the second sprite page's sprites this build
WV_PTEST        = EXT + $271    ; the spawn being made passed the screen's test in a margin
WV_RN           = EXT + $272    ; the records in use
WV_NEED         = EXT + $273    ; the reserve's test: the slots a spawn takes, then the free needed
WV_XS           = EXT + $274    ; X kept by the reserve's count
WV_REC          = EXT + $500    ; 34 x 8: a record's copy of the slot's bytes $0480-$0690
REC_ARRAYS      = 34
PAGE2           = EXT + $300    ; with WIDE_LAYOUT bit 2: the second sprite page (OAM format)
PAGE2_HI        = EXT + $400    ; its sprite n's high byte of x at +4n, its flags at +4n+1

.segment "CODE"
.org $2000

; ---------------------------------------------------------------------------------------------
; The reset (the vector at $FFFC points here instead of the game's reset): the game's SEI and
; CLD, the margin asked for (the most the decoder fills; the extension gives the host's when it is
; less), then the game's code after them. Its wait for the PPU polls $2002 every 7 cycles (LDA 4,
; BPL 3); this path takes 14 cycles more than the game's SEI and CLD (LDA 2, STA 4, NOP 2, BIT 3,
; JMP 3), two polls exactly: the wait ends on the same cycle, the game runs as without the hack.
wide_boot:
    SEI
    CLD
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    NOP
    BIT      $00
    JMP      RESET_NEXT

; OM: the host's margin, at most OM_MAX, a multiple of 8; 0 with margin_enemies off or no margin:
; the original. Z set when 0.
objects_margin:
    LDA      WIDE_OPTIONS
    AND      #OPT_ENEMIES
    BEQ      :++
    LDA      WIDE_HOST
    CMP      #OM_MAX
    BCC      :+
    LDA      #OM_MAX
:   AND      #$F8
:   RTS

; The band's margin for slot X: OM, but the original's 0 for Nemo's attacks (slots 14 and 15, the
; candy and the scepter's shots; the enemies take 2-13, $D8FB) with nemo_attacks_4_3.
band_margin:
    CPX      #$0E
    BCC      :+
    LDA      WIDE_OPTIONS
    AND      #OPT_ATTACKS_4_3
    BEQ      :+
    LDA      #$00
    RTS
:   JMP      objects_margin

; The game's band tests, widened: t = WV_HI:WV_LO + WV_K + WV_BM; the carry set when t is
; negative or t >= WV_WH:WV_WL + 2 x WV_BM (the game's own result with WV_BM 0).
wide_test:
    LDA      WV_LO
    CLC
    ADC      WV_K
    STA      WV_LO
    LDA      WV_HI
    ADC      #$00
    STA      WV_HI
    LDA      WV_LO
    CLC
    ADC      WV_BM
    STA      WV_LO
    LDA      WV_HI
    ADC      #$00
    STA      WV_HI
    BMI      @out
    LDA      WV_BM
    ASL      A
    STA      WV_LIM
    LDA      #$00
    ROL      A
    STA      WV_LIMH
    LDA      WV_LIM
    CLC
    ADC      WV_WL
    STA      WV_LIM
    LDA      WV_LIMH
    ADC      WV_WH
    STA      WV_LIMH
    LDA      WV_LO
    CMP      WV_LIM
    LDA      WV_HI
    SBC      WV_LIMH
    RTS
@out:
    SEC
    RTS

; $2C:$2D (an object's x less the camera's, or less the scan window's edge) into WV_LO:WV_HI.
load_dx:
    LDA      $2C
    STA      WV_LO
    LDA      $2D
    STA      WV_HI
    RTS

; ---------------------------------------------------------------------------------------------
; Enemies in the margins (margin_enemies).
;
; The game keeps an object's x and y on 16 bits in the world ($04C0:$04D0, $04F0:$0500). Its
; list of an area's enemies is scanned each frame ($D34A): the entries of three screens across
; (from the camera less 32) and one down whose place is in [camera - 32, camera + 288) across
; and [camera - 40, camera + 232) down, not made yet (MADE), are made; the objects are removed
; past those bands ($D5AA), their made flags cleared ($D8B4), so that the list makes them again.
; The sprite build (bank 10, $8000) skips a sprite whose x on the screen has a high byte. The
; collisions take 16-bit distances in the world ($E031 the enemies against Nemo, $DD9A Nemo's
; attacks against the enemies).
;
; The hack moves the scan's window and the removal band out by OM across (the scan tries four
; screens), and draws the sprites that fall in a margin on the extension's second sprite page,
; their high bytes beside them (PAGE2_HI): the console's page keeps the original's sprites.

; The scan's window, left edge ($D35C, in place of SEC / LDA $56 / SBC #$20 / STA $38 / LDA $55
; / SBC #$00; the game's STA $39 follows): the camera less 32 less OM. The records' upkeep on the
; scan's first screen, while a record is in use.
wide_win_left:
    LDA      SCAN_TRY
    BNE      :+
    LDA      WV_RN
    BEQ      :+
    JSR      records_upkeep
:   JSR      objects_margin
    STA      WV_OMW
    CLC
    ADC      #$20
    STA      WV_LO
    LDA      CAMERA_X
    SEC
    SBC      WV_LO
    STA      $38
    LDA      CAMERA_X_HIGH
    SBC      #$00
    RTS

; The scan's screens ($D3C5, in place of LDA $A4 / CMP #$03, its BEQ kept): four with OM.
wide_win_count:
    JSR      objects_margin
    BEQ      :+
    LDA      SCAN_TRY
    CMP      #$04
    RTS
:   LDA      SCAN_TRY
    CMP      #$03
    RTS

; The entry's place across ($D3F7, in place of LDA $2C / CMP #$40 / LDA $2D / SBC #$01, its BCS
; kept): $2C:$2D is the place less the window's left edge; the carry set when it is past the
; window of 320 + 2 x OM. WV_MARGIN set when it is outside the original's window.
wide_win_dx:
    LDA      WV_OMW                 ; no objects' margin: the game's test
    BNE      :+
    STA      WV_MARGIN
    LDA      $2C
    CMP      #$40
    LDA      $2D
    SBC      #$01
    RTS
:   LDA      $2C
    SEC
    SBC      WV_OMW
    STA      WV_LO
    LDA      $2D
    SBC      #$00
    BMI      @margin
    CMP      #$02
    BCS      @margin
    CMP      #$01
    BNE      @inside
    LDA      WV_LO
    CMP      #$40
    BCS      @margin
@inside:
    LDA      #$00
    BEQ      :+
@margin:
    LDA      #$01
:   STA      WV_MARGIN
    LDA      $2D                    ; t = (dx - OM) + OM against 320 + 2 x OM
    SEC
    LDA      $2C
    SBC      WV_OMW
    STA      WV_LO
    LDA      $2D
    SBC      #$00
    STA      WV_HI
    LDA      #$00
    STA      WV_K
    LDA      #$40
    STA      WV_WL
    LDA      #$01
    STA      WV_WH
    LDA      WV_OMW
    STA      WV_BM
    JMP      wide_test

; The list's spawn ($D41E, in place of JSR $D424). An entry of the original's window: the game's.
; An entry in a margin: the game's spawn, then its new slots asleep (margin_freeze), or kept as a
; record and their slot given back (margin_freeze_slotless). The reserve's rules run in $D8FB.
wide_spawn:
.ifdef DEBUG_WAKE
    LDA      ENTRY                  ; a test build keeps the last spawn's entry, flag and place
    STA      EXT + $2F7
    LDA      WV_MARGIN
    STA      EXT + $2F8
    LDA      $2C
    STA      EXT + $2F9
    LDA      $2D
    STA      EXT + $2FA
.endif
    LDA      WV_MARGIN
    BNE      :+
    JMP      LIST_SPAWN
:   LDX      #$0D                   ; the slots' types before
:   LDA      OBJ_TYPE,X
    STA      WV_PRE,X
    DEX
    BNE      :-
    LDA      #$01                   ; the reserve's rules, or a record to take it
    STA      WV_INSPAWN
    JSR      slotless_on
    BEQ      :+
    JSR      record_free
    BCS      :+
    LDA      #$02
    STA      WV_INSPAWN
:   LDA      #$00
    STA      WV_PTEST
    JSR      LIST_SPAWN
    LDA      #$00
    STA      WV_NEWN
    LDX      #$0D                   ; the new slots, their wake test the spawn's
@new:
    LDA      WV_PRE,X
    BNE      @next
    LDA      OBJ_TYPE,X
    BEQ      @next
    STX      WV_NEWS
    INC      WV_NEWN
    LDA      WV_PTEST
    STA      WV_WAKE,X
.ifdef DEBUG_WAKE
    BEQ      :+
    INC      EXT + $2F4             ; a test build counts the margin spawns of the screen's test
:
.endif
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BEQ      @next
    LDA      #$01
    STA      WV_SLEEP,X
@next:
    DEX
    BNE      @new
    LDA      WV_INSPAWN             ; one new slot: kept as a record
    CMP      #$02
    BNE      :+
    LDA      WV_NEWN
    CMP      #$01
    BNE      :+
    LDX      WV_NEWS                ; made from this entry: linked to it ($D9A7), made flag set;
    CPX      #$02                   ; an enemy's slot (2-13: slot 1, the animal's ($D8D9), keeps
    BCC      :+                     ; its own)
.ifdef DEBUG_WAKE
    STX      EXT + $2F6             ; a test build keeps the last slot recorded
.endif
    LDA      $04A0,X
    CMP      ENTRY
    BNE      :+
    TAY
    LDA      MADE,Y
    BEQ      :+
    JSR      record_take
:   LDA      #$00
    STA      WV_INSPAWN
    RTS

; The slot finder of the enemies ($D8FB, in place of STA $3C / LDX #$02): with margin_reserve, a
; margin's spawn (kept in its slot or as a record: the record goes back to a slot later, under
; the same CHR rule) leaves RES_KEEP of the slots 2-13 free and never takes the changing CHR bank
; of group 2 (a kind the game would then refuse in the original's window, $D91A): it waits, made
; again at a later frame of the scan, at the latest in the original's window (the game's own).
; A kind made only off the view ($D43C) that waits is made in the original's window by the game's
; own test (wide_pop_out), where the original makes it. The kinds of the list that call this
; finder take one slot at their spawn (its other calls, bank 5 $9897 and bank 6 $9883 / $9A3A,
; are in handlers of awake objects); six kinds find their slots with loops of their own, two of
; them two slots (wide_inline_*).
wide_slot_rule:
    STA      $3C
    LDA      #$01
    JSR      reserve_wait
    BCS      @wait
    LDA      WV_INSPAWN
    BEQ      @game
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_RESERVE
    BEQ      @game
    LDA      $3C                    ; the CHR bank: the area's, or group 2's while it is in use
    CMP      CHR_GROUP3
    BEQ      @game
    LDX      GROUP2_COUNT
    BEQ      @wait
    CMP      CHR_GROUP2
    BNE      @wait
@game:
    LDA      $3C
    LDX      #$02
    RTS
@wait:
    PLA                             ; out of the finder and of the handler, as $D90B
    PLA
    PLA
    PLA
    RTS

; The carry set when a margin's spawn that takes A slots waits (margin_reserve): fewer than
; RES_KEEP + A of the slots 2-13 free. X kept.
reserve_wait:
    STA      WV_NEED
    LDA      WV_INSPAWN
    BEQ      @go
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_RESERVE
    BEQ      @go
    STX      WV_XS
    LDA      #$00                   ; the free slots 2-13
    STA      WV_N
    LDX      #$02
:   LDA      OBJ_TYPE,X
    BNE      :+
    INC      WV_N
:   INX
    CPX      #$0E
    BNE      :--
    LDX      WV_XS
    LDA      WV_NEED
    CLC
    ADC      #RES_KEEP
    STA      WV_NEED
    LDA      WV_N
    CMP      WV_NEED
    BCC      @wait
@go:
    CLC
    RTS
@wait:
    SEC
    RTS

; The kinds that find their slot with a loop of their own rather than $D8FB (their spawn handlers:
; kind $50 bank 3 $BC42, $35 bank 4 $B66C, $57 bank 6 $BE61, $58 bank 6 $BEE4, each one slot of
; group 3; kind $3F bank 3 $B7EA, slots X and X - 1 free, group 1; kind $24 bank 6 $B641, slots X
; and X - 1, both made, group 3): the same reserve, at the loop's slot found (in place of its
; first store, done here); a spawn that waits leaves the handler as the loop's own end (RTS).
wide_inline_g3:
    LDA      #$01
    JSR      reserve_wait
    BCS      inline_wait
    LDA      #$03
    STA      OBJ_GROUP,X
    RTS
wide_inline_680:
    LDA      #$01
    JSR      reserve_wait
    BCS      inline_wait
    LDA      #$00
    STA      $0680,X
    RTS
wide_inline_pair_g1:
    LDA      #$02
    JSR      reserve_wait
    BCS      inline_wait
    LDA      #$01
    STA      OBJ_GROUP,X
    RTS
wide_inline_pair_g3:
    LDA      #$02
    JSR      reserve_wait
    BCS      inline_wait
    LDA      #$03
    STA      OBJ_GROUP,X
    RTS
; The animal's slot found ($D8DB, in place of LDA #$01 / STA $04B0,X; its finder $D8CF takes slot
; 1 alone): the game has one such slot, so a margin's spawn never takes it with margin_reserve
; (an asleep animal there would make the game refuse the original's next animal): it waits, made
; at the latest in the original's window.
wide_slot_animal:
    LDA      WV_INSPAWN
    BEQ      :+
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_RESERVE
    BNE      @wait
:   LDA      #$01
    STA      OBJ_GROUP,X
    RTS
@wait:
    PLA                             ; out of the hook, of the finder and of the handler, as
    PLA                             ; the finder's own $D8D8
    PLA
    PLA
    RTS
inline_wait:
    PLA                             ; out of the hook, then of the handler
    PLA
    RTS

; The pop-in tests of a spawn's place (the kind's handler; $2C:$2D its x less the camera's).
; Made only off the screen plus 16 ($D44D, in place of CLC / LDA $2C / ADC #$10 / STA $2C /
; LDA $2D / ADC #$00 / STA $2D / LDA $2C / CMP #$20 / LDA $2D / SBC #$01, its BCS kept): an entry
; of a margin, off the wide view plus 16; an entry of the original's window keeps the game's test,
; or one that came in while the scan could not make it (its slots, the CHR banks) and is now in
; the wide view would never be made (Dream 8's first spider, the camera rising).
wide_pop_out:
    LDA      WV_MARGIN              ; an entry of the original's window, or no objects' margin:
    BEQ      :+                     ; the game's test (made where the original makes it)
    JSR      objects_margin
    BNE      :++
:   CLC
    LDA      $2C
    ADC      #$10
    STA      $2C
    LDA      $2D
    ADC      #$00
    STA      $2D
    LDA      $2C
    CMP      #$20
    LDA      $2D
    SBC      #$01
    RTS
:   JSR      load_dx
    LDA      #$10
    STA      WV_K
    LDA      #$20
    STA      WV_WL
    LDA      #$01
    STA      WV_WH
    JSR      objects_margin
    STA      WV_BM
    JMP      wide_test

; Made only on the screen ($D49C, in place of LDA $2C / CMP #$00 / LDA $2D / SBC #$01, its BCS
; kept): an entry of a margin, in the wide view, its sleep then ended by the game's test (on the
; screen, and down above $C1: WV_PTEST, the slot's WV_WAKE); one of the original's window, the
; game's test.
wide_pop_in:
    LDA      WV_MARGIN              ; an entry of the original's window, or no objects' margin:
    BEQ      :+                     ; the game's test (made where the original makes it)
    JSR      objects_margin
    BNE      :++
:   LDA      $2C
    CMP      #$00
    LDA      $2D
    SBC      #$01
    RTS
:   LDA      #$01
    STA      WV_PTEST
    JSR      load_dx
    LDA      #$00
    STA      WV_K
    STA      WV_WL
    LDA      #$01
    STA      WV_WH
    JSR      objects_margin
    STA      WV_BM
    JMP      wide_test

; The removal band across ($D5B9, in place of CLC / LDA $2C / ADC #$20 / STA $2C / LDA $2D /
; ADC #$00 / STA $2D / LDA $2C / CMP #$40 / LDA $2D / SBC #$01, its BCS kept): removed past
; [-32 - BM, 288 + BM). An asleep enemy wakes where the original would have made it: in the
; original's band, or on the screen and down above $C1 for a kind the game makes only there
; ($D48B: WV_WAKE).
wide_band:
    LDA      WV_SLEEP,X             ; awake and no objects' margin (the sprite build's): the
    ORA      WV_OMS                 ; game's test, at once
    BNE      :+
    CLC
    LDA      $2C
    ADC      #$20
    STA      $2C
    LDA      $2D
    ADC      #$00
    STA      $2D
    LDA      $2C
    CMP      #$40
    LDA      $2D
    SBC      #$01
    RTS
:   LDA      WV_SLEEP,X
    BNE      :+
    JMP      @awake
:   LDA      WV_WAKE,X
    BEQ      @asleep
    LDA      $2D                    ; on the screen across
    BNE      @still
    SEC                             ; and down: the object less the camera, below $C1
    LDA      OBJ_Y,X
    SBC      CAMERA_Y
    STA      WV_LO
    LDA      OBJ_YHI,X
    SBC      CAMERA_Y_HIGH
    BNE      @still
    LDA      WV_LO
    CMP      #$C1
    BCS      @still
    LDA      #$00
    STA      WV_SLEEP,X
.ifdef DEBUG_WAKE
    INC      EXT + $2F2             ; a test build counts these wakes, keeps the last place
    LDA      $2C
    STA      EXT + $2F3
    LDA      WV_LO
    STA      EXT + $2F5
.endif
@still:
    JSR      band_margin
    JMP      @wide
@awake:
    JSR      band_margin            ; awake, no margin: the game's test
    BNE      @wide
    CLC
    LDA      $2C
    ADC      #$20
    STA      $2C
    LDA      $2D
    ADC      #$00
    STA      $2D
    LDA      $2C
    CMP      #$40
    LDA      $2D
    SBC      #$01
    RTS
@asleep:
    JSR      load_dx
    LDA      #$00
    STA      WV_BM
    LDA      #$20
    STA      WV_K
    LDA      #$40
    STA      WV_WL
    LDA      #$01
    STA      WV_WH
    JSR      wide_test
    BCS      :+
    LDA      #$00
    STA      WV_SLEEP,X
:   JSR      band_margin
@wide:
    STA      WV_BM
    JSR      load_dx
    LDA      #$20
    STA      WV_K
    LDA      #$40
    STA      WV_WL
    LDA      #$01
    STA      WV_WH
    JMP      wide_test

; An object removed ($D8B4, in place of LDA #$00 / STA $0480,X): no longer asleep.
wide_kill:
    LDA      #$00
    STA      WV_SLEEP,X
    STA      OBJ_TYPE,X
    RTS

; ---------------------------------------------------------------------------------------------
; Asleep enemies (margin_freeze, margin_freeze_tint). A spawn of the list in a margin sleeps: its
; handler does not run (the object loop's call, $D599), it touches neither Nemo ($E038) nor his
; attacks ($DDB6), until it reaches the original's band ([-32, 288) across, wide_band). With the
; tint its sprites are grey.

; The object loop's call of the handler ($D599, in place of JSR $D6C3).
wide_ai:
    LDA      WV_SLEEP,X
    BEQ      :+
    JSR      freeze_on
    BEQ      :+
    RTS
:   JMP      AI_DISPATCH

; Z clear when margin_freeze is on.
freeze_on:
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    RTS

; Nemo's touch of the enemy X ($E038, in place of LDA $05E0,X / AND #$08, its BNE kept): an
; asleep enemy is out of it (as the game's flag 8).
wide_touch_gate:
    LDA      WV_SLEEP,X
    BEQ      :+
    JSR      freeze_on
    BEQ      :+
    LDA      #$08
    RTS
:   LDA      OBJ_FLAGS,X
    AND      #$08
    RTS

; Nemo's attacks against the enemy X ($DDB6, in place of LDA $05E0,X / AND #$04, its BNE
; kept): an asleep enemy is out of it (as the game's flag 4).
wide_hit_gate:
    LDA      WV_SLEEP,X
    BEQ      :+
    JSR      freeze_on
    BEQ      :+
    LDA      #$04
    RTS
:   LDA      OBJ_FLAGS,X
    AND      #$04
    RTS

; ---------------------------------------------------------------------------------------------
; The sprites.

; The sprite task's build ($D0F6, in place of JSR $8000, bank 10 at $8000), each frame: the margin
; asked for (again, after a state load), the CPU time (without no_slowdown, whose own 255 the NMI
; asks: HACK_LINES with an objects' margin, else HACK_LINES_0; Zaxnes ends it at the scheduler's
; wait, $FC33), the console page's flags cleared, last frame's second page emptied, the objects'
; margin of this build; the game's build, then the records' pictures; the second page shown while
; it holds sprites.
wide_spr_build:
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    JSR      objects_margin
    STA      WV_OMS
    LDA      WIDE_OPTIONS
    AND      #OPT_NO_SLOWDOWN
    BNE      @clocked
    LDA      #HACK_LINES_0
    LDX      WV_OMS
    BEQ      :+
    LDA      #HACK_LINES
:   STA      WIDE_OVERCLOCK
@clocked:
    LDA      #$02
    STA      WIDE_PAGE
    LDX      WV_P2N                 ; last frame's second page: off the screen
    BEQ      @empty
:   DEX
    TXA
    ASL      A
    ASL      A
    TAY
    LDA      #$F0
    STA      PAGE2,Y
    TXA
    BNE      :-
@empty:
    LDA      #$00
    STA      WV_P2N
    STA      WV_ISREC
    JSR      SPRITE_BUILD
    PHP                             ; its carry: the random number's stir after it ($D0FE ADC)
    JSR      records_draw
    LDA      #$00
    STA      WV_ISREC
    LDA      WV_P2N
    BEQ      :+
    LDA      #$24                   ; per-page flags, the second page
    STA      WIDE_LAYOUT
    PLP
    RTS
:   LDA      #$20                   ; per-page flags
    STA      WIDE_LAYOUT
    PLP
    RTS

; One object's sprites (bank 10 $8043, in place of LDY $05C0,X / CPY #$FF, its BNE kept): the
; object kept for its sprites' x.
wide_spr_obj:
    STX      WV_SLOT
    LDY      OBJ_FRAME,X
    CPY      #$FF
    RTS

; A sprite's x (bank 10 $812E, in place of TXA / ADC $2D, its BNE kept: the carry of the low
; byte's ADC $2C): Z set to draw it. On the screen: the game's, in the console's page. In a margin
; of OM: written to the second page (its tile and attributes as the game's $8133-$8145 makes
; them), its high byte set, and skipped in the console's page, whose sprites are then the
; original's (a margin's sprite never takes a slot of one on the screen); Nemo's attacks hidden
; there with nemo_attacks_4_3; past it: skipped, as the game skips one past the screen's edge.
; Y kept.
wide_spr_x:
    TXA
    ADC      $2D
    BNE      @off
    LDX      WV_OMS                 ; on the screen, no objects' margin: drawn (Z set)
    BNE      :+
    RTS
:   STA      WV_H
    JMP      @room
@off:
    STA      WV_H
    LDA      WV_OMS                 ; past the edge, no objects' margin: skipped (Z clear)
    BNE      @room
    LDA      #$01
    RTS
@room:
    LDA      #$00                   ; the tint
    STA      WV_TF
    JSR      freeze_on
    BEQ      @tinted
    LDA      WIDE_OPTIONS
    AND      #OPT_TINT
    BEQ      @tinted
    LDA      WV_ISREC
    BNE      :+
    LDX      WV_SLOT
    LDA      WV_SLEEP,X
    BEQ      @tinted
:   LDA      #$01
    STA      WV_TF
@tinted:
    LDA      WV_H
    BEQ      @shown
    LDA      WV_OMS
    BEQ      @hide
    LDA      WV_ISREC
    BNE      :+
    LDA      WV_SLOT
    CMP      #$0E
    BCC      :+
    LDA      WIDE_OPTIONS
    AND      #OPT_ATTACKS_4_3
    BNE      @hide
:   LDA      WV_H
    CMP      #$FF
    BEQ      @left
    CMP      #$01
    BNE      @hide
    LDA      TEMP_X                 ; right: x - 256 < OM
    CMP      WV_OMS
    BCS      @hide
    LDA      #$01
    BNE      @margin
@left:
    LDA      TEMP_X                 ; left: x >= 256 - OM
    CLC
    ADC      WV_OMS
    BCC      @hide
    LDA      #$FF
@margin:
    STA      WV_H
    LDA      WV_P2N                 ; the second page full: skipped
    CMP      #$40
    BCS      @hide
    ASL      A
    ASL      A
    TAX
    DEY                             ; the tile and attributes, as $8133-$8145
    LDA      ($34),Y
    ORA      $3D
    STA      PAGE2 + 1,X
    INY
    LDA      ($34),Y
    EOR      $3E
    STA      PAGE2 + 2,X
    LDA      TEMP_X
    STA      PAGE2 + 3,X
    LDA      $3C
    STA      PAGE2,X
    LDA      WV_H
    STA      PAGE2_HI,X
    LDA      WV_TF
    STA      PAGE2_HI + 1,X
    INC      WV_P2N
    LDA      #$01                   ; not in the console's page
    RTS
@shown:
    LDA      WV_TF
    BEQ      :+
    LDA      SPRITES
    ASL      A
    ASL      A
    TAX
    LDA      #$01
    STA      WIDE_SPRHI + 1,X
:   LDA      #$00
    RTS
@hide:
    LDA      #$01
    RTS

; ---------------------------------------------------------------------------------------------
; Slotless sleepers (margin_freeze_slotless). A spawn in a margin that made one slot, asleep, is
; kept as a record (RES_SIZE of them): every byte of its slot ($0480-$0690) is copied out and the
; slot given back as the game gives one back ($D8B4: its group's count less 1), its made flag
; kept, so that the list does not make it again. The record is drawn each frame as a still
; picture (asleep, grey with the tint), through the game's own drawing of an object (bank 10
; $8043) on a free slot whose bytes are put back after. It is put back in a slot where the
; original makes its entry (wide_band's wake: the original's band, or the screen for a kind of
; $D48B), a slot free (2-13, as $D8FB) and its CHR bank the one of its group, else it waits; it
; is dropped, its made flag cleared, past the wide band or when the area or the camera jumps, and
; dropped alone when the game cleared its made flag (a death's restart).

slotless_on:
    JSR      freeze_on
    BEQ      :+
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_SLOTLESS
:   RTS

; A free record in Y, the carry clear; the carry set when none.
record_free:
    LDY      #RES_SIZE - 1
:   LDA      WV_RUSE,Y
    BEQ      :+
    DEY
    BPL      :-
    SEC
    RTS
:   CLC
    RTS

; The slot X kept as a record (a free one: record_free), the slot given back.
record_take:
    JSR      record_free
    BCC      @take
    RTS
@take:
    .repeat REC_ARRAYS, k
    LDA      OBJ_TYPE + k * 16,X
    STA      WV_REC + k * 8,Y
    .endrepeat
    LDA      $04A0,X
    STA      WV_RENT,Y
    LDA      CHR_GROUP2
    STA      WV_RKIND,Y
    LDA      WV_WAKE,X
    STA      WV_RWAKE,Y
    LDA      WV_RN                  ; the first record: the area and the camera it is kept in
    BNE      :+
    LDA      AREA
    STA      WV_AREA
    LDA      CAMERA_X_HIGH
    STA      WV_CAMH
:   INC      WV_RN
    LDA      #$01
    STA      WV_RUSE,Y
    LDA      #$00
    STA      WV_SLEEP,X
    STA      OBJ_TYPE,X
    STY      WV_R
    LDY      OBJ_GROUP,X            ; its group's count less 1, as $D8B9
    LDA      GROUP_COUNTS,Y
    SEC
    SBC      #$01
    STA      GROUP_COUNTS,Y
    LDY      WV_R
    RTS

; Y's record dropped: its made flag cleared, the list makes the entry again.
record_drop:
    LDA      #$00
    LDX      WV_RENT,Y
    STA      MADE,X
record_gone:
    LDA      #$00
    STA      WV_RUSE,Y
    DEC      WV_RN
    RTS

; Each frame (the scan's first screen) while a record is in use: every record put back, kept or
; dropped. A record whose made flag the game cleared (its death restart: the objects removed,
; $CB32, the flags counted down, $DB05) is dropped: the list makes the entry again.
records_upkeep:
    LDA      AREA                   ; another area or a camera jump of a screen: all dropped
    CMP      WV_AREA
    BNE      @drop_all
    LDA      CAMERA_X_HIGH
    SEC
    SBC      WV_CAMH
    BEQ      @each
    CMP      #$01
    BEQ      @each
    CMP      #$FF
    BEQ      @each
@drop_all:
    LDY      #RES_SIZE - 1
:   LDA      WV_RUSE,Y
    BEQ      :+
    JSR      record_drop
:   DEY
    BPL      :--
    LDA      AREA
    STA      WV_AREA
@each:
    LDA      CAMERA_X_HIGH
    STA      WV_CAMH
    LDY      #RES_SIZE - 1
@next:
    LDA      WV_RUSE,Y
    BEQ      @skip
    STY      WV_R
    LDX      WV_RENT,Y              ; its made flag cleared by the game: gone
    LDA      MADE,X
    BNE      :+
    JSR      record_gone
    JMP      @skip
:   JSR      record_wakes           ; where the original makes it: put back
    BCS      @outside
    JSR      record_put
    JMP      @skip
@outside:
    JSR      record_place           ; past the wide band: dropped
    JSR      objects_margin
    STA      WV_BM
    JSR      band_k
    BCC      @skip
    LDY      WV_R
    JSR      record_drop
@skip:
    LDY      WV_R
    DEY
    STY      WV_R
    BPL      @next
    RTS

; wide_test with the band's offset and width.
band_k:
    LDA      #$20
    STA      WV_K
    LDA      #$40
    STA      WV_WL
    LDA      #$01
    STA      WV_WH
    JMP      wide_test

; The carry clear when the record WV_R is where the original makes its entry: the original's band
; across, or on the screen and down above $C1 for a kind made only there ($D48B, WV_RWAKE).
record_wakes:
    JSR      record_place
    LDA      WV_RWAKE,Y
    BNE      @screen
    LDA      #$00
    STA      WV_BM
    JMP      band_k
@screen:
    LDA      WV_HI
    BNE      @no
    LDA      WV_REC + 8 * 8,Y       ; $0500
    SEC
    SBC      CAMERA_Y
    STA      WV_LO
    LDA      WV_REC + 7 * 8,Y       ; $04F0
    SBC      CAMERA_Y_HIGH
    BNE      @no
    LDA      WV_LO
    CMP      #$C1
    RTS
@no:
    SEC
    RTS

; The record WV_R's x less the camera's, into WV_HI:WV_LO.
record_place:
    LDY      WV_R
    LDA      WV_REC + 5 * 8,Y       ; $04D0
    SEC
    SBC      CAMERA_X
    STA      WV_LO
    LDA      WV_REC + 4 * 8,Y       ; $04C0
    SBC      CAMERA_X_HIGH
    STA      WV_HI
    RTS

; The record WV_R put back in a free slot of 2-13 (the first, as $D8FB), its CHR bank allowed.
record_put:
    LDY      WV_R
    LDA      WV_REC + 3 * 8,Y       ; group 2: its bank the one in use, or none in use
    CMP      #$02
    BNE      :+
    LDA      GROUP2_COUNT
    BEQ      :+
    LDA      WV_RKIND,Y
    CMP      CHR_GROUP2
    BNE      @wait
:   LDX      #$02
:   LDA      OBJ_TYPE,X
    BEQ      @slot
    INX
    CPX      #$0E
    BNE      :-
@wait:
    RTS
@slot:
    .repeat REC_ARRAYS, k
    LDA      WV_REC + k * 8,Y
    STA      OBJ_TYPE + k * 16,X
    .endrepeat
    LDA      #$00
    STA      WV_RUSE,Y
    STA      WV_SLEEP,X
    DEC      WV_RN
    LDA      OBJ_GROUP,X            ; its group's count again
    CMP      #$02
    BNE      :+
    LDA      GROUP2_COUNT
    BNE      :+
    LDA      WV_RKIND,Y
    STA      CHR_GROUP2
:   LDY      OBJ_GROUP,X
    LDA      GROUP_COUNTS,Y
    CLC
    ADC      #$01
    STA      GROUP_COUNTS,Y
    RTS

; The records' pictures (the sprite task, after the game's build; bank 10 at $8000): each record
; whose CHR bank is shown, drawn on a free slot (its bytes kept and put back).
records_draw:
    LDA      WV_OMS
    BEQ      @done
    LDY      #RES_SIZE - 1
@next:
    STY      WV_R
    LDA      WV_RUSE,Y
    BEQ      :+
    JSR      record_draw
:   LDY      WV_R
    DEY
    BPL      @next
@done:
    RTS

; The record WV_R (Y) drawn, its CHR bank shown.
record_draw:
    LDA      WV_REC + 3 * 8,Y       ; group 2: its bank the one in use, or none
    CMP      #$02
    BNE      :+
    LDA      GROUP2_COUNT
    BEQ      :+
    LDA      WV_RKIND,Y
    CMP      CHR_GROUP2
    BEQ      :+
    RTS
:   LDX      #$0D                   ; a free slot
:   LDA      OBJ_TYPE,X
    BEQ      :+
    DEX
    BNE      :-
    RTS
:   STX      WV_S
    LDA      OBJ_XHI,X              ; its bytes kept
    STA      WV_SAVE + 0
    LDA      OBJ_X,X
    STA      WV_SAVE + 1
    LDA      OBJ_YHI,X
    STA      WV_SAVE + 2
    LDA      OBJ_Y,X
    STA      WV_SAVE + 3
    LDA      OBJ_FRAME,X
    STA      WV_SAVE + 4
    LDA      OBJ_GROUP,X
    STA      WV_SAVE + 5
    LDA      OBJ_FLIP,X
    STA      WV_SAVE + 6
    LDA      OBJ_STUN,X
    STA      WV_SAVE + 7
    LDA      WV_REC + 4 * 8,Y       ; the record's
    STA      OBJ_XHI,X
    LDA      WV_REC + 5 * 8,Y
    STA      OBJ_X,X
    LDA      WV_REC + 7 * 8,Y
    STA      OBJ_YHI,X
    LDA      WV_REC + 8 * 8,Y
    STA      OBJ_Y,X
    LDA      WV_REC + 20 * 8,Y      ; $05C0
    STA      OBJ_FRAME,X
    LDA      WV_REC + 3 * 8,Y
    STA      OBJ_GROUP,X
    LDA      WV_REC + 16 * 8,Y      ; $0580
    STA      OBJ_FLIP,X
    LDA      #$00
    STA      OBJ_STUN,X
    LDA      #$01
    STA      WV_ISREC
    JSR      SPRITE_OBJECT
    LDA      #$00
    STA      WV_ISREC
    LDX      WV_S
    LDA      WV_SAVE + 0
    STA      OBJ_XHI,X
    LDA      WV_SAVE + 1
    STA      OBJ_X,X
    LDA      WV_SAVE + 2
    STA      OBJ_YHI,X
    LDA      WV_SAVE + 3
    STA      OBJ_Y,X
    LDA      WV_SAVE + 4
    STA      OBJ_FRAME,X
    LDA      WV_SAVE + 5
    STA      OBJ_GROUP,X
    LDA      WV_SAVE + 6
    STA      OBJ_FLIP,X
    LDA      WV_SAVE + 7
    STA      OBJ_STUN,X
    RTS

; ---------------------------------------------------------------------------------------------
; Edge spawns (margin_edge_spawns). The objects the game makes at the screen's edge rather than
; from the list (the enemies' handlers): at the camera plus 256 (bank 5 $B0E9, bank 6 $B809,
; $BC2C, $BD27) and at a random one of the camera less 8, plus 264 or the screen's bottom
; (bank 5 $B164, the table $B1C0). With the option they are made OM further out: past the wide
; view's edge by as much as the game puts them past the screen's, with the band's 32 pixels of
; slack kept (OM out, the band OM out). Capped by the game: its handler's counts and slots.

edge_margin:
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_EDGE
    BEQ      :+
    JMP      objects_margin
:   RTS

; At the camera plus 256 (in place of LDA $56 / ADC #$00 / STA $04D0,X / LDA $55 / ADC #$01 /
; STA $04C0,X, the game's CLC before).
wide_edge_right:
.ifdef DEBUG_EDGE
    INC      EXT + $2F0             ; a test build counts the edge spawns
.endif
    JSR      edge_margin
    CLC
    ADC      CAMERA_X
    STA      OBJ_X,X
    LDA      CAMERA_X_HIGH
    ADC      #$01
    STA      OBJ_XHI,X
    RTS

; At the camera plus the table's (bank 5 $B164, in place of LDA $56 / ADC $B1C0,Y / STA $04D0,X /
; STA $2C / LDA $55 / ADC $B1C1,Y / STA $04C0,X / STA $2D, the game's CLC before): Y 0 the left
; edge (less OM), 4 the right one (plus OM), 8 the bottom (as the game's).
wide_edge_table:
.ifdef DEBUG_EDGE
    INC      EXT + $2F1             ; a test build counts the edge spawns
.endif
    LDA      CAMERA_X
    CLC
    ADC      $B1C0,Y
    STA      WV_LO
    LDA      CAMERA_X_HIGH
    ADC      $B1C1,Y
    STA      WV_HI
    JSR      edge_margin
    STA      WV_E
    BEQ      @store                 ; none: the game's place and carry
    CPY      #$00
    BEQ      @left
    CPY      #$04
    BNE      @store
    LDA      WV_LO
    CLC
    ADC      WV_E
    STA      WV_LO
    LDA      WV_HI
    ADC      #$00
    STA      WV_HI
    JMP      @store
@left:
    LDA      WV_LO
    SEC
    SBC      WV_E
    STA      WV_LO
    LDA      WV_HI
    SBC      #$00
    STA      WV_HI
@store:
    LDA      WV_LO
    STA      OBJ_X,X
    STA      $2C
    LDA      WV_HI
    STA      OBJ_XHI,X
    STA      $2D
    RTS

; ---------------------------------------------------------------------------------------------
; The aids (components; each one works without the widescreen).

; No slowdown (no_slowdown): the NMI's start ($F4E0, in place of LDA $18 / AND #$7B): nearly a
; frame more of CPU time (overclock 255), then the game's two instructions.
wide_clock:
    LDA      #$FF
    STA      WIDE_OVERCLOCK
    LDA      #MAX_MARGIN            ; the margin asked for again (after a state load)
    STA      WIDE_REQ
    LDA      $18
    AND      #$7B
    RTS

; Smooth scrolling (smooth_scroll): the scheduler's end of the frame ($FC2F, in place of
; LDA #$00 / STA $13; its STA kept), every task waiting: the camera the next NMI scrolls to
; ($1C = $56, $1D the camera down modulo 240), across and down with their fractions, the
; playfield over the status bar from line 192. In play only (the status bar's split on).
wide_smooth:
    LDA      #MAX_MARGIN            ; the margin asked for again (after a state load)
    STA      WIDE_REQ
    LDA      SPLIT_ON
    BEQ      @done
    LDA      CAMERA_X
    STA      REPORT + 1
    LDA      CAMERA_X_HIGH
    STA      REPORT + 2
    LDA      CAMERA_X_FRAC
    STA      REPORT + 3
    LDA      CAMERA_Y
    STA      REPORT + 4
    LDA      CAMERA_Y_HIGH
    STA      REPORT + 5
    LDA      CAMERA_Y_FRAC
    STA      REPORT + 6
    LDA      #$C0
    STA      REPORT + 7
    LDA      #$1F
    STA      REPORT
@done:
    LDA      #$00
    RTS

; Level select (level_select): the title's test of Start ($CA0A, in place of CMP #$08 / BNE
; $CA11; A the buttons pressed): Select opens the game's own dream select, the one its code
; (Up, Select, Left, Right, A, A, B) opens: A picks the next dream, Start begins it.
wide_title_select:
    CMP      #$08
    BEQ      :+
    CMP      #$04
    BNE      :+
    PLA
    PLA
    JMP      SELECT_MODE
:   RTS

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the Little Nemo: The Dream Master (USA) widescreen hack pack.

Usage: python -I tools/build.py <Little Nemo - The Dream Master (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, MMC3 (128 KiB of PRG in 8 KiB banks, PRG
mode 0: the file's bank 14 fixed at $C000, 15 at $E000). A hook's place is written here as an
8 KiB bank of the file and a CPU address, or a CPU address of the fixed banks; the pack counts in
16 KiB banks, of which only the low 14 bits of the address are the offset. Each hook carries the
game's bytes it replaces, checked by Zaxnes before it applies them, with checks of the game's
code the hack relies on. src/wide.s is assembled (ca65 + ld65, run through WSL when not on the
PATH) for $2000: the zone fantome, which Zaxnes shows to instruction fetches from power-on, the
extension unlocked, its registers and RAM at $3000-$3FFF. Nothing goes in the game's free space
and the ROM keeps its size. The margins are the decoder's (Zaxnes, wide_decode/littlenemo.rs).
"""

NAME = 'Little Nemo: The Dream Master (USA) widescreen'
SOURCE_CRC = 0x5B4B6056         # Little Nemo: The Dream Master (USA), data without the header
# The builds: (name, region, places moved from the USA's, wide.s defines, the game's bytes at a
# hook when they differ from the USA's: a relocated operand). Europe and Japan share one RAM
# layout, which differs from the USA's from $7B up (the scan's counter $A4 is their $A3, the area
# $99 their $98): their fixed bank's code moved by a few bytes, banks 5, 6 and 10 the USA's.
def moved_by(deltas):
    """The places of the fixed banks, each moved by its delta."""
    return {place: place + delta for place, delta in deltas.items()}


EUROPE = moved_by({
    0xF9C0: -5, 0xD35C: -4, 0xD3C5: -4, 0xD3F7: -4, 0xD44D: -4, 0xD49C: -4, 0xD5B9: -4,
    0xD0F6: -4, 0xD41E: -4, 0xD599: -4, 0xD8B4: -5, 0xE038: -5, 0xDDB6: -5, 0xD8FB: -5, 0xD8DB: -5,
    0xF4E0: -5, 0xFC2F: -5, 0xE0BE: -5, 0xD424: -4, 0xD6C3: -5, 0xD90B: -5, 0xD8B9: -5})
JAPAN = moved_by({
    0xF9C0: 2, 0xD35C: 3, 0xD3C5: 3, 0xD3F7: 3, 0xD44D: 3, 0xD49C: 3, 0xD5B9: 3,
    0xD0F6: 3, 0xD41E: 3, 0xD599: 3, 0xD8B4: 2, 0xE038: 2, 0xDDB6: 2, 0xD8FB: 2, 0xD8DB: 2,
    0xF4E0: 2, 0xFC2F: 2, 0xE0BE: 2, 0xD424: 3, 0xD6C3: 2, 0xD90B: 2, 0xD8B9: 2,
    0xCA0A: 7, 0xCA1E: 7})
BUILDS = {
    0x5B4B6056: (NAME, 'ntsc', {}, (), {}),
    0xE0FFFBD2: ('Little Nemo: The Dream Master (Europe) widescreen', 'pal', EUROPE,
                 ('SCAN_TRY=$A3', 'AREA=$98', 'LIST_SPAWN=$D420', 'AI_DISPATCH=$D6BE',
                  'SELECT_MODE=$CA1E'),
                 {0xD41E: '20 20 d4', 0xD599: '20 be d6', 0xD3C5: 'a5 a3 c9 03'}),
    0x3BE91A23: ('Pajama Hero Nemo (Japan) widescreen', 'ntsc', JAPAN,
                 ('SCAN_TRY=$A3', 'AREA=$98', 'LIST_SPAWN=$D427', 'AI_DISPATCH=$D6C5',
                  'SELECT_MODE=$CA25'),
                 {0xD41E: '20 27 d4', 0xD599: '20 c5 d6', 0xD3C5: 'a5 a3 c9 03'}),
}
BUILD = BUILDS[SOURCE_CRC]       # set by main() for the build being made
MAPPERS = (4,)
PRG_BANKS = 8                   # of 16 KiB
FIXED = 0x0F                    # the last 8 KiB bank, at $E000 (the one before it at $C000)

EDGE_RIGHT = 'a5 56 69 00 9d d0 04 a5 55 69 01 9d c0 04'

# The widescreen's patches: (place, the game's bytes, the new bytes). The core: the reset vector
# alone (the reset goes through wide_boot first: the margin asked for once, the reset's wait ends
# on the game's own cycle), its bytes the build's (None: read by pack()). No code of the core
# runs in a frame.
HOOKS = [
    (0xFFFC, None, lambda s: bytes([s['wide_boot'] & 0xFF, s['wide_boot'] >> 8])),
]
# The enemies in the margins, a component of their own (applied only with the option
# margin_enemies on: with it off no code of the pack runs in a frame, the game's timing and its
# random numbers the original's). The options that depend on it read their bits in its code.
ENEMIES = ('margin_enemies', 'Enemies in the margins', 'Ennemis dans les marges', [
    # The list's scan (the window's left edge, its screens, an entry's place), the pop-in tests
    # of the kinds' handlers (off the screen, on the screen), the removal band across, the sprite
    # task's build, an object's sprites and a sprite's x (bank 10).
    (0xD35C, '38 a5 56 e9 20 85 38 a5 55 e9 00', lambda s: jsr(s['wide_win_left'])),
    (0xD3C5, 'a5 a4 c9 03', lambda s: jsr(s['wide_win_count'])),
    (0xD3F7, 'a5 2c c9 40 a5 2d e9 01', lambda s: jsr(s['wide_win_dx'])),
    (0xD44D, '18 a5 2c 69 10 85 2c a5 2d 69 00 85 2d a5 2c c9 20 a5 2d e9 01',
     lambda s: jsr(s['wide_pop_out'])),
    (0xD49C, 'a5 2c c9 00 a5 2d e9 01', lambda s: jsr(s['wide_pop_in'])),
    (0xD5B9, '18 a5 2c 69 20 85 2c a5 2d 69 00 85 2d a5 2c c9 40 a5 2d e9 01',
     lambda s: jsr(s['wide_band'])),
    (0xD0F6, '20 00 80', lambda s: jsr(s['wide_spr_build'])),
    ((10, 0x8043), 'bc c0 05 c0 ff', lambda s: jsr(s['wide_spr_obj'])),
    ((10, 0x812E), '8a 65 2d', lambda s: jsr(s['wide_spr_x'])),
    # Asleep enemies (margin_freeze and its tint, their bits read by the code): the list's spawn
    # (JSR $D424), the object loop's call of the handler (JSR $D6C3), an object removed, Nemo's
    # touch and his attacks' (the flags' tests, their BNE kept).
    (0xD41E, '20 24 d4', lambda s: jsr(s['wide_spawn'])),
    (0xD599, '20 c3 d6', lambda s: jsr(s['wide_ai'])),
    (0xD8B4, 'a9 00 9d 80 04', lambda s: jsr(s['wide_kill'])),
    (0xE038, 'bd e0 05 29 08', lambda s: jsr(s['wide_touch_gate'])),
    (0xDDB6, 'bd e0 05 29 04', lambda s: jsr(s['wide_hit_gate'])),
    # The reserve (margin_reserve, its bit read by the code): the enemies' slot finder, and the
    # slot found by the six kinds' own loops (their first store; kinds $3F and $24 take two),
    # and the animal's slot 1 ($D8CF, found at $D8DB): margin spawns never take it.
    (0xD8FB, '85 3c a2 02', lambda s: jsr(s['wide_slot_rule'])),
    (0xD8DB, 'a9 01 9d b0 04', lambda s: jsr(s['wide_slot_animal'])),
    ((3, 0xBC51), 'a9 03 9d b0 04', lambda s: jsr(s['wide_inline_g3'])),
    ((4, 0xB67B), 'a9 00 9d 80 06', lambda s: jsr(s['wide_inline_680'])),
    ((6, 0xBE70), 'a9 03 9d b0 04', lambda s: jsr(s['wide_inline_g3'])),
    ((6, 0xBEF3), 'a9 03 9d b0 04', lambda s: jsr(s['wide_inline_g3'])),
    ((3, 0xB7FC), 'a9 01 9d b0 04', lambda s: jsr(s['wide_inline_pair_g1'])),
    ((6, 0xB653), 'a9 03 9d b0 04', lambda s: jsr(s['wide_inline_pair_g3'])),
    # Edge spawns (margin_edge_spawns, its bit read by the code): the enemies' handlers that make
    # an object at the camera plus 256 (banks 5 and 6), or at a random edge (bank 5, $B1C0).
    ((5, 0xB0E9), EDGE_RIGHT, lambda s: jsr(s['wide_edge_right'])),
    ((6, 0xB809), EDGE_RIGHT, lambda s: jsr(s['wide_edge_right'])),
    ((6, 0xBC2C), EDGE_RIGHT, lambda s: jsr(s['wide_edge_right'])),
    ((6, 0xBD27), EDGE_RIGHT, lambda s: jsr(s['wide_edge_right'])),
    ((5, 0xB164), 'a5 56 79 c0 b1 9d d0 04 85 2c a5 55 79 c1 b1 9d c0 04 85 2d',
     lambda s: jsr(s['wide_edge_table'])),
])
# The game's code the hack relies on: (place, length): the list's spawn and the handlers'
# dispatch, the finder's way out, the sprite build and one object's drawing (bank 10), the
# title's dream select, the random-edge table (bank 5).
CHECKS = [(0xD424, 0x16), (0xD6C3, 0x1B), (0xD90B, 0x03), ((10, 0x8000), 0x43),
          (0xCA1E, 0x1A), ((5, 0xB1C0), 0x0C), (0xD8B9, 0x16)]
# The aids: (component, label, label_fr, hooks).
AIDS = [
    ENEMIES,
    # No slowdown: the NMI's start (LDA $18 / AND #$7B): the overclock first.
    ('no_slowdown', 'No slowdown', 'Sans ralentissements', [
        (0xF4E0, 'a5 18 29 7b', lambda s: jsr(s['wide_clock'])),
    ]),
    # Smooth scrolling: the scheduler's end of the frame (LDA #$00 / STA $13), every task done.
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'Défilement lissé (RAM du jeu)', [
        (0xFC2F, 'a9 00 85 13', lambda s: jsr(s['wide_smooth'])),
    ]),
    # Invincible, bytes only: Nemo's touch of an enemy or its shot no longer costs life (the test
    # of his blinking after a hit, LDA $0630 / BEQ, made LDA #$01: the game's own skip, as while
    # he blinks). The pits, the spikes (tile kind 7) and the scrolling's squeeze ($D66A) still
    # kill: the game's instant deaths ($D887).
    ('invincible', "Invincible (pits, spikes and the scrolling's squeeze still kill)",
     'Invincible (les trous, les pics et l’écrasement du défilement tuent toujours)', [
        (0xE0BE, 'ad 30 06 f0 01', 'a9 01 ea f0 01'),
    ]),
    # Level select: Select on the title opens the game's own hidden dream select.
    ('level_select', 'Level select (Select on the title: A picks the dream, Start)',
     'Choix du niveau (Select sur le titre : A choisit le rêve, Start)', [
        (0xCA0A, 'c9 08 d0 03', lambda s: jsr(s['wide_title_select'])),
    ]),
]

# ---------------------------------------------------------------------------------------------
# The builder (MMC3: places in 8 KiB banks, the pack's in 16 KiB ones).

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


def bank8k(place):
    """A place as (8 KiB bank, CPU address): a CPU address alone is of the fixed banks ($C000
    and $E000, PRG mode 0)."""
    if not isinstance(place, tuple):
        assert place >= 0xC000, hex(place)
        place = (FIXED - 1 if place < 0xE000 else FIXED, place)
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
    name, region, moved, defines, originals = BUILD
    # The reset: its vector, and its code the game's SEI / CLD, then its wait for the PPU
    # (LDA $2002 / BPL, LDA $2002 / BMI, DEX / BPL) as wide_boot counts it.
    vector = offset_of(0xFFFC)
    reset = data[vector] | data[vector + 1] << 8
    at = offset_of(reset)
    assert data[at:at + 2] == b'\x78\xd8', 'the reset: not SEI / CLD'
    assert data[at + 0x18:at + 0x24] == bytes.fromhex('a2 02 ad 02 20 10 fb ad 02 20 30 fb'), \
        'the reset: not its wait for the PPU'
    code, sym = assemble(extra + list(defines) + [f'RESET_NEXT=${reset + 2:04X}'])
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF
    result = hackpack.Pack(name, code[:used], region=region, mappers=MAPPERS)

    def hook(group, place, original, new):
        if original is None:
            at = offset_of(moved.get(place, place))
            original = data[at:at + 2].hex()
        original = bytes.fromhex(originals.get(place, original))
        new = new_bytes(new, sym)
        new = new + bytes([NOP]) * (len(original) - len(new))
        assert len(new) == len(original), place
        place = moved.get(place, place)
        at = offset_of(place)
        assert data[at:at + len(original)] == original, f'{place}: not the expected bytes'
        group.hook(*pack_place(place), original, new)

    core = result.component('widescreen').group('core', label='Base', label_fr='Base')
    core.check(*pack_place(reset), 0x27)
    for place, length in CHECKS:
        core.check(*pack_place(moved.get(place, place)), length)
    for place, original, new in HOOKS:
        hook(core, place, original, new)
    for component, label, label_fr, places in AIDS:
        group = result.component(component).group(component, label=label, label_fr=label_fr)
        for place, original, new in places:
            hook(group, place, original, new)
    # Portable savestates: a state made with or without the hack goes on the same in the other
    # mode. The hack's own records (asleep pictures, waiting spawns) are lost going to the
    # original, which makes those entries again at their columns.
    result.states(to_off=True, to_on=True)
    built = result.build(data, PRG_BANKS * 0x4000)
    open(out, 'wb').write(built)
    print(f'{out}: {len(built)} bytes ({used} of code, {len(core.hooks)} hooks), '
          f'pack CRC {zlib.crc32(built):08X}')


def main():
    image = open(sys.argv[1], 'rb').read()
    header = 16 if image[:4] == b'NES\x1a' else 0
    data = image[header:]
    global BUILD
    crc = zlib.crc32(data)
    assert crc in BUILDS, f'not a known build of {NAME[:-11]}'
    BUILD = BUILDS[crc]
    if len(sys.argv) > 3 and sys.argv[2] == '--pack':
        pack(data, sys.argv[3])
        return
    sys.exit('usage: build.py <rom> --pack <out.zxpk>')


if __name__ == '__main__':
    main()
```
