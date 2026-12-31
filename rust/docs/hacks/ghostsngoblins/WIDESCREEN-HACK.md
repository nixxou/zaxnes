# Ghosts'n Goblins (USA): the widescreen hack

This document describes completely the modification of *Ghosts'n Goblins (USA)* that Zaxnes ships
as a built-in hack pack, the advanced mode of its widescreen. The appendices hold the new code and
the build script, which writes every hook after checking the bytes it replaces.

The background of the margins is not the hack's work: the emulator's Ghosts'n Goblins margin
decoder reads the stage's map in PRG-ROM (`rust/crates/zax-nes/src/wide_decode/ghostsngoblins.rs`,
see [`../../WIDESCREEN-EXTENSION.md`](../../WIDESCREEN-EXTENSION.md), section 4); it widens the game
on its own, the simple mode. The hack does the objects: the enemies, what they throw and Arthur's
weapons shown and acting in the margins, their sprites with 16-bit x, the stage's placed objects
made as they come into the wide view (asleep until the game would have made them), the flyers sent
from the wide view's edge; and, as components of their own, the camera reported to Zaxnes for its
smooth scrolling and an invincibility aid.

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Ghosts'n Goblins (USA)*, UxROM (mapper 2), 128 KiB PRG (8 banks of 16 KiB, bank 7 fixed at `$C000`), CHR-RAM, vertical mirroring |
| Source data (iNES header excluded) | CRC-32 `B4E4879E` (the file with its header: `87ED54AA`) |
| Pack | `ghostsngoblins-usa-widescreen.zxpk` (`tools/build.py <rom> --pack <out>`), NTSC |
| Other builds | *Ghost'n Goblins (Europe)* (data CRC-32 `9369A2F8`): `ghostsngoblins-europe-widescreen.zxpk` (PAL) and `ghostsngoblins-europe-ntsc-widescreen.zxpk` (`--ntsc`, the ROMs of that code whose header says NTSC); *Makaimura (Japan)* (`BF3635CF`): `makaimura-japan-widescreen.zxpk` |
| Disassembly | `disasm/` (the owner's, of the USA build, byte-identical: `build.py`, `rebuild_ca65.py`) |

The other builds have the same routines a few bytes elsewhere: `tools/build.py` finds each USA
place in them by the bytes around it (the only match in its bank), or takes it from its table
`MOVES`; the bytes a hook replaces must be the USA's, but where `ORIGINALS` gives the build's (an
operand that moved with a table). Europe: the fixed bank's `$DF70`/`$DF80` 2 bytes further,
`$D5CB`/`$D6EE` 9, the scheduler's wait 10 (`$C3A6`), the rest at the USA's places (its other
changes are PAL timings and the sound bank). Makaimura: bank 4's code from `$9CC8` 8 to 25 bytes
further, the fixed bank's `$FA4C`/`$F5E8` 5 further and `$D5CB`/`$D6EE` 22 earlier, the flyers'
generator of bank 2 6 earlier; the code's two bank constants set for it (`OBJECT_ROUTINE` `$9CF2`,
`FLYER_TABLE` `$8712`, ca65 `-D`). The margin decoder serves the three builds (the same lookups,
RAM and width table).

Over the 40 ROMs of the Hackset-NES archive of the game (the three dumps, translations, ROM hacks),
37 take a pack, by their CRC or by the signatures of a pack's hooks and checks: the USA pack its
French, Spanish and Indonesian translations and its hacks (proofread, easy, restoration, hard
type); the European pack (NTSC) the Chinese translation and the "All Hallows' Eve" hack, the PAL
one the restoration hack; the Japanese pack the English translation (whose code is Makaimura's),
the Russian and Spanish translations and the arcade conversion. Each played 2400 frames with the
widescreen (128-pixel margin): sprites in both margins, none past them, no sprite at another x.
The three MMC3 conversions (mapper 4) take none.

**Hack pack.** Zaxnes ships this hack as a hack pack, format 2, written by Zaxnes' shared builder
(`hackpack.py`, with `ZAXNES_TOOLS` set to Zaxnes' `rust/tools`; `docs/HACK-PACKS.md`,
`WIDESCREEN-EXTENSION.md` 7.1). `src/wide.s` is assembled for `$2000`: the zone fantôme
(widescreen MMC5), which Zaxnes shows to instruction fetches only from power-on, the extension
unlocked; the code reads no data of its own (no tables, immediates only), and its registers and RAM
are at `$3000`-`$3FFF` for its instructions. The game's NMI is left alone: the extension's settings
are made by the sprite builder, once a step of the game. Each hook is a 16 KiB bank and a CPU
address with the game's bytes it replaces, checked and applied by Zaxnes; the ROM keeps its size.
The widescreen is in two groups: "core" (Base: the sprites, their 16-bit x) and "enemies" (Enemies
in the margins, needing it), with checks of the game's code the hack's own repeats or relies on
(section 4). "Invincible" is a component of its own, without code; so is "Smooth scrolling"
(`smooth_scroll`, its code in the zone), and so is the level select (`level_select`). Portable savestates: a state made with the pack loads
without it and the other way round (the states section of the pack).

## 2. What the game does, and what changes

The game runs a task scheduler (`$C37D`): up to eight tasks, each yielding with `JSR $C336`; when
all have run, the scheduler waits (`$C39C`: `LDA $4E / CMP $CD / BCC`) until the NMI has counted
`$CD` frames, 3 in play: the game's logic runs every third frame (Zaxnes' idle loop for this pack).
The tasks of play: the camera (`$E68C`), the objects (`$F367`, bank 4 `$9CC8`), the sprites
(`$F34F`, bank 4 `$8000`), the stage (`$DA71`), the sound (`$E569`).

Objects: 25 slots, one byte per slot in each table: `$04F0` status (bit 7 shown, bit 6 being made),
`$0509`/`$0554` screen y/x (8-bit), `$0522` picture, `$053B` attributes, `$056D:$0599` world y
(screen row, line 0-239), `$0583:$05AF` world x, `$05F1` direction, `$0631` type. Slot 0 is
Arthur, 1-16 the enemies (`$DA18`, `$DA28` look for a free one there), 17-19 Arthur's weapons (the
hit test `$F5F2` goes through them), 20-21 what some enemies throw, 22-24 the status lines' sprites.
The object task runs each object's routine by its type (bank 4 `$9CC8`, `JMP ($0026)` at `$9CEA`)
and then works out its screen place (`$F181`). Most routines hide their object while it is off the
screen and go on running it (`JSR $F0A3 / BCC / JSR $F346`, bit 7 cleared): the game plays its
enemies off the screen.

The enemies come from the generators of bank 2 (`$8400`, called by the stage task `$D57C`): each
makes enemies around Arthur or the camera on a timer, by stage (zombies, flying knights, crows...);
and from the stage's list of placed objects (`$D596`): 8 bytes an entry (the screen Arthur makes it
at, a setting, its type, x, y, its status), taken one a step when Arthur's screen (`$0583`) reaches
the entry's.

The camera is `$65:$64` across (fraction `$63`), `$68:$67` down (`$67` 0-239 within the screen row
`$68`); `$E745` writes the scroll the NMI sends (`$3D`).

| Game routine | Original | Hack |
|---|---|---|
| an object's screen place (`$F181`, its end `$F19D`) | the low byte of world x - camera to `$0554` | the high byte (`$78`) kept with it (`WV_SXL`/`WV_SXH`); an object the game places where another is (`$FA4C`) takes its 16-bit x too |
| the sprite builder (bank 4 `$8000`, the whole routine) | lists the shown objects (20 at most) at `$0480`, lays each picture's sprites out on page `$0200` (x = 8-bit x + offset, the sprite hidden past the screen's edges), fills the page, copies it in the other order to page `$0300`; the NMI sends the pages in turn (the flicker) | the same with the x in 16 bits: a sprite shown within `[-M, 256 + M)`, its high byte (and its "asleep" flag) kept per page and written to the extension's per-page high bytes (`$5007` bit 5, `$500C`, `$5100 + 4 n`) with the sprite. Selecting a page there clears its high bytes, and a page is rewritten sprite by sprite: one the NMI sent meanwhile would show sprites at another x (up to 21 sprites a frame, 7 frames in a minute of play, in a first version). So the page laid out is the one the NMI has just sent (`$B1`; the next NMI sends the other, as it was), its high bytes written again at once; the sprites past its 64 wait in an overflow; the other page (the overflow first, then the first page in the other order, as the game's page 3) is rewritten once the NMI has sent it, the builder waiting for that NMI when it has not come yet (less than a frame; 3 frames at most if the NMI were off). The two pages may so swap their orders: the flicker goes on |
| the "on the screen" test (`$F0A3`, its end `$F0B0`) | world - camera on the screen across (high byte 0) and down | across, `[-M, 256 + M)` for the enemies and what they throw (slots 1-16, 20-21; M = 0 with `margin_enemies` off), for Arthur's weapons (17-19) unless `arthur_attacks_4_3`; the original screen for Arthur and the others |
| the distances to Arthur from screen x (bank 4 `$9E20`, `$A444`, `$B268`, `$B786`, `$B8F6`: `LDA $0554,X / SEC / SBC $0554`, then a test of the distance: touching Arthur, being near him) | 8-bit: an enemy 256 pixels away is at 0 | the 16-bit distance held to -128..127 |
| screen x against the screen's edges or Arthur's (bank 4 `$A3F0`, `$A8C5`, `$A8D1`, `$AFA1`, `$AFAF`, `$B077`, `$B4D1`, `$B66D`, `$BD8B`, `$BD97`; `$DF70`, `$DF80`: `LDA $0554,X`) | the low byte | the 16-bit x held to 0..255 (0 left of the screen, 255 right of it) |
| the stage's list (`$D5CB`) | the entry made when Arthur's screen reaches its own | also when its x comes within the wide view's right edge (camera + 255 + M), only while three enemy slots are free or, with `margin_reserve`, into the reserve (made in slot 16 lent, below); with `margin_freeze` the object so made ahead sleeps (below) |
| the list's object made (`$D6EE`, `INC $C1 / RTS`) | | one made ahead noted asleep, with the screen the original makes it at; one made into the reserve moved there from slot 16, slot 16's own object put back |
| the free enemy slot search (`$DA18`) | the first of slots 1-16 free | the same; for the list's object made into the reserve (called from its makers, `$D6xx`-`$D7xx`), slot 16 lent, its own object kept aside |
| the object loop's task (`$F36E`, `JSR $9CC8`) | slots 1-21 run | then each entry of the reserve runs as the loop runs a slot (its routine through `wide_think`, then `$F181`): in a free enemy slot, where it stays, the game's from then on, once on the original screen; or, none free, in slot 16 lent. The sprite builder lists the reserve's shown entries after the game's objects (20 at most, as the game). The reserve is emptied on a jump of the camera of 64 pixels or more (a life lost, a stage's start; nothing of it is drawn past such a jump the loop has not seen yet) |
| an object's routine (bank 4 `$9CDE`, `JSR $9CEA`) | run | an object asleep (once its routine has shown it: they are made hidden) skips it until Arthur reaches the screen the original makes it at, the original screen reaches it, or it is past the wide view; drawn grey with `margin_freeze_tint` |
| the flyers' generator (bank 2 `$86E9`, maps 4 and 5) | flyers made at camera + an offset, some 48 or 64 pixels left of the screen | with `margin_edge_spawns`, those left of the screen M pixels further left |
| the camera task (`$E745`, `LDA $64 / STA $3D`; component `smooth_scroll`) | the scroll for the NMI | a camera reported at `$37F0`-`$37F3` (status `$23` last: across, its fraction, whole pixels) that goes to the game's (`$65:$64`, fraction `$63`) in as many frames as the game's step lasts (`$CD`), from the camera reported for the frame before; then the game's write |
| the NMI's frame count (`$C237`, `INC $4E / LDX #$00`; component `smooth_scroll`) | once a frame | the same, then that camera moves on, on the frames between two steps (the count short of `$CD`), while the camera task reported in the last 4 frames |
| the NMI's DMA (`$C10D`, `STA $4014`; component `smooth_scroll`) | the page `$B1` names | the other page while the game's builder (not the widescreen's) is writing that one (`WV_BUSY`), `$B1` unchanged; the page sent kept in `WV_SENT` |
| the NMI's scroll writes (`$C20C`, `$3D`, `$3E`, `$38` to `$2005`/`$2000`; and `$C267`, its last write of `$38` to `$2000`; component `smooth_scroll`) | the game's scroll | the scroll the sprites of the page sent were laid out with (its tag), when that tag is less than 8 NMIs old and within 8 pixels of the game's scroll; else the game's |
| the game's sprite builder (bank 4 `$803C`, `$8069`, `$8089`; component `smooth_scroll`, dead code under the widescreen's builder) | page 2 laid out, its rest hidden, copied to page 3 | page 2 marked as being written from its lay-out to the copy, then tagged; page 3 marked during the copy, tagged at its end (the swap `$8089` the copy falls into, told from its other two callers by the return address). The widescreen's builder tags its own pages (`smooth_tag`: the page laid out before the NMI that sends the other, the other once rewritten) |
| Arthur hit (`$F5E8`; component `invincible`) | bit 0 of `$04F0` (touched) | with "Invincible": `SEC / RTS` (touched, for the caller, Arthur not flagged) |

M is the margin: `min($5002, 248)`. With M = 0 every routine does what the code it replaces does
(the builder's 16-bit x keeps its sprites within `[0, 256)`, the test its high byte 0).

CPU time: the hack's work costs time. The pack asks for 64 lines of overclock (`$5006`), 255 with
"No slowdown" (on by default); the idle loop ends it early. The overclock removes some of the
game's own lag (it lags in its intro and in busy places), so a replay of the original's inputs
frame for frame drifts from the original.

## 3. The extension

Set by `wide_settings` from the sprite builder: `$5003 = M`, `$5004 = $5005 = 0` (the nametable
columns hidden: the decoder draws the background), `$5007 = $22` (sprites free of those extents,
high bytes and flags per sprite page), `$5006 = 64` or 255.

Variables (extension RAM, at `$3200` for the zone's instructions, `$5200` for the host): `WV_M
$3200`, `WV_MOBJ $3201` (the enemies' margin), `WV_MWEAP $3202` (the weapons'), `WV_FREEZE_ON
$3203`, `WV_TINT_ON $3204`, `WV_EDGE_ON $3205`, `WV_RESERVE_ON $3206`, scratch `WV_T0`-`WV_T3
$3207`-`$320A`, `WV_SL`/`WV_SH $320B`/`$320C` (a 16-bit screen x), `WV_EARLY $320D`, `WV_X`,
`WV_Y $320E`/`$320F`, `WV_HI $3210`, `WV_TINT $3211`, `WV_PAGE_T $3212` (the page laid out this
time); `OVERFLOW $3300` (the sprites past a page's 64, OAM format) and `WV_OVHB $3400` (their high
bytes and flags); per slot: `WV_SXL $3220`, `WV_SXH $3240`
(the screen x `$F181` worked out), `WV_SLEEP $3260`, `WV_STYPE $3280` (the type it was made with: a
slot another object took since is awake), `WV_SPAGE $32A0` (the screen Arthur makes it at in the
original); `WV_HB2 $3500`, `WV_HB3 $3600` (the high bytes and flags of the sprites of pages `$0200`
and `$0300`, + 4 n), `WV_LHI $3700`, `WV_LTINT $3760` (per entry of the builder's list). The
reserve: `WV_TORES $3214` (the list's object at hand goes to it), `WV_LENT $3215` (slot 16 lent),
`WV_RSANY $3216`, `WV_RSCL`/`WV_RSCH $3217`/`$3218` (the camera at its last look), `WV_RN $3219`,
`WV_RSLOT $321B`; `RS_USED $32C0 + n`; `RS_F $3800 + 16 k + n`, field k of entry n (the slot's 18
bytes `$04F0`, `$0509`, `$0522`, `$053B`, `$0554`, `$056D`, `$0583`, `$0599`, `$05AF`, `$05C5`,
`$05DB`, `$05F1`, `$0607`, `$061D`, `$0631`, `$0647`, `$065D`, `$066E`, then its `WV_SXL`, `WV_SXH`,
`WV_SLEEP`, `WV_STYPE`, `WV_SPAGE`); `KEEP $3980` (slot 16's while lent). The smooth scrolling:
`WV_SR0`-`WV_SR2 $32D0`-`$32D2` (the camera reported: fraction, low, high), `WV_SP0`-`WV_SP2
$32D3`-`$32D5` (the one reported for the frame before), `WV_SK $32D6` (the frames left to reach
the game's camera), `WV_SBUSY $32D7` (the camera task at it), `WV_SFRESH $32D8` (the NMI has seen
this frame), `WV_SLIVE $32D9`, `WV_SD0`/`WV_SD1`, `WV_SA0`/`WV_SA1 $32DA`-`$32DD` (the step); the
sprite pages' tags, + page & 1: `WV_PC_X $32E0` (the scroll across they were laid out with),
`WV_PC_H $32E2` (its nametable bit), `WV_PC_Y $32E4` (the scroll down), `WV_PC_LEFT $32E6` (the
NMIs the tag stays good for, 0: none); the NMI's scratch `WV_ND`/`WV_NT $32E8`/`$32E9`, `WV_TY`,
`WV_TX $32EA`/`$32EB`, `WV_SHNT $32EC` (the nametable bit the NMI chose), `WV_BUSY $32ED` (the
game's builder at page 2 or 3), `WV_SENT $32EE` (the page the NMI sends).

## 4. Hooks

Each is checked against the bytes it replaces; NOP (`$EA`) fill to the original length. Bank 7 is
the fixed bank (`$C000-$FFFF`).

| Group | Address | Replaces | With |
|---|---|---|---|
| core | bank 4 `$8000` | `JSR $8089` (the builder's start) | `JMP wide_oam` |
| core | `$F19D` | `LDA $74 / STA $0554,X / RTS` | `JMP wide_sx_store` |
| core | `$FA4C` | `LDA $0554,X / STA $0554,Y` | `JSR wide_copy_sx` |
| enemies | `$F0B0` | `LDA $77 / BNE / LDA $78 / BEQ / SEC / RTS / CLC / RTS` | `JMP wide_onscreen` |
| enemies | bank 4 `$9E20`, `$A444`, `$B268`, `$B786`, `$B8F6` | `LDA $0554,X / SEC / SBC $0554` | `JSR wide_dx` |
| enemies | bank 4 `$A3F0`, `$A8C5`, `$A8D1`, `$AFA1`, `$AFAF`, `$B077`, `$B4D1`, `$B66D`, `$BD8B`, `$BD97`; `$DF70`, `$DF80` | `LDA $0554,X` | `JSR wide_sx_clamp` |
| enemies | `$D5CB` | `LDA ($26),Y / CMP $0583` | `JSR wide_list_due` |
| enemies | `$D6EE` | `INC $C1 / RTS` | `JMP wide_listed` |
| enemies | bank 4 `$9CDE` | `JSR $9CEA` | `JSR wide_think` |
| enemies | `$DA18` | `LDY #$01 / LDA $04F0,Y` (the whole routine) | `JMP wide_slot` |
| enemies | `$F36E` (Makaimura: `JSR $9CD0`) | `JSR $9CC8` | `JSR wide_objects` |
| enemies | bank 2 `$86E9` | `LDA $8718,X / CLC / ADC $64 / STA $05AF,Y / LDA $65 / ADC $8719,X / STA $0583,Y` | `JSR wide_edge_spawn / JMP $86FA` |
| smooth_scroll | `$E745` | `LDA $64 / STA $3D` | `JSR wide_smooth` |
| smooth_scroll | `$C237` | `INC $4E / LDX #$00` | `JSR wide_nmi / NOP` |
| smooth_scroll | `$C10D` | `STA $4014` | `JSR wide_dma` |
| smooth_scroll | `$C20C` | `LDA $3D / STA $2005 / LDA $3E / STA $2005 / LDA $38 / STA $2000` | `JSR wide_scroll / JMP $C21B` |
| smooth_scroll | `$C267` | `LDA $38 / ORA #$80 / STA $38 / STA $2000` | `JSR wide_nmi_end` |
| smooth_scroll | bank 4 `$803C` | `LDA #$80 / STA $29` | `JSR wide_tag_game / NOP` |
| smooth_scroll | bank 4 `$8069` | `LDA $26 / AND #$FC / TAX` | `JSR wide_tag_fill` |
| smooth_scroll | bank 4 `$8089` | `LDA $04F0` | `JSR wide_tag_copy` |
| level_select | `$D3ED` (Europe `$D3EB`, Makaimura `$D3D7`) | `JSR $D57C` (Europe `$D585`, Makaimura `$D566`) | `JSR wide_select` |
| invincible | `$F5E8` | `LDA $04F0 / ORA #$01 / STA $04F0` | `SEC / RTS` |

Checks (the game's code the hack's repeats or relies on): core, the sprite builder (bank 4
`$8003`-`$81EA`: the list, the lay-out, the swap `$8089` it calls, the copy) and the start of
`$F181` and of `$FA2E`; enemies, the start of `$F0A3`, the object loop around its hook (bank 4
`$9CC8`-`$9CDD`, `$9CE1`-`$9CEC`), the stage list's reading (`$D596`-`$D5CA`) and its usual maker
(`$D6C9`-`$D6ED`), the flyers' generator around its hook (bank 2 `$86B6`-`$86E8`, `$86FA`-`$8717`).

## 5. Options

The options the player can turn on or off (the game's hacks screen, with the advanced mode on);
Zaxnes writes their bits at `$500A` (bits 0-7) and `$501D` (8-15) every frame.

| Bit | Key | Label | Default | Effect |
|---|---|---|---|---|
| 0 | `margin_enemies` | Enemies in the margins / Ennemis dans les marges | on | off, M = 0 for the objects: they show and act within the original screen only (the background of the margins stays), nothing made ahead |
| 1 | `invincible` | Invincible | off | a testing aid: Arthur is never hit (pits and the timer still kill); he still stands on the moving platforms (section 7, the fix of 2026-12-31) |
| 2 | `no_slowdown` | No slowdown / Sans ralentissements | on | 255 lines of overclock instead of 64 |
| 3 | `smooth_scroll` | Smooth scrolling (from game RAM) / Défilement lissé (RAM du jeu) | off | a component of its own (with or without the widescreen): a camera reported every frame, moving to the game's a pixel a frame (section 7, the fix of 2026-12-31, mv2); the picture scrolled by the camera its sprite page was laid out with, the world's sprites moving with the background (section 7, the fix of 2026-12-31, mv3). Checked 2026-12-26 (probe `SMOOTHLOG`, stage 1 walking right, 5000 frames): on the 328 frames the camera moved (3 pixels every third frame, the game's logic; 76 in 2400 frames at margin 0) the camera reported is the playfield's scroll the PPU drew, 0 pixels off, lag 0: the next picture's |
| 4 | `level_select` | Level select (Select: next stage) / Sélecteur de niveau (Select : niveau suivant) | off | a component of its own (with or without the widescreen): Select pressed in a stage (either pad) sets `$BF` as the key does; the game's own end of the stage follows (`$D436`), then the next half of the stage (`$C2`, 14 in all) |
| 5 | `margin_freeze` | Enemies asleep in the margins / Ennemis figés dans les marges | off | an object of the stage's list made ahead in the margin sleeps until the game would have made it (or the original screen reaches it); off, it acts at once. The generators' enemies are never asleep: the game makes and runs them off the screen itself |
| 6 | `margin_freeze_tint` | Asleep enemies in grey / Ennemis figés en gris | off | the asleep objects' sprites flagged (bit 0 at `$5101 + 4n`): Zaxnes draws them grey |
| 7 | `arthur_attacks_4_3` | Arthur's attacks limited to 4:3 / Attaques d'Arthur limitées au 4:3 | off | off: his weapons fly on into the margins (to 256 + M) and hit the enemies there (the game's own hit test, in world x) |
| 8 | `margin_edge_spawns` | Enemy generators pushed to the widescreen edge / Générateurs d'ennemis repoussés au bord de l'écran élargi | on | the flyers sent from past the screen's left edge sent from past the wide view's |
| 9 | `margin_reserve` | Extra slots for the margins' enemies / Cases en plus pour les ennemis des marges | on | an object of the stage's list made ahead with fewer than three of the sixteen enemy slots free goes to a reserve of 16 more enemies (section 2); off, it waits until three are free |

Not offered for this game, with the reason:

- `margin_freeze_slotless`: an asleep enemy is the game's object in its slot, and when no slot is free the reserve (`margin_reserve`) holds it; a picture without a slot would be a second reserve.

## 6. Building

Requirements: cc65 (ca65, ld65; run through WSL when not on the PATH), Python 3, the source ROM,
Zaxnes' `rust/tools` in `ZAXNES_TOOLS`.

```
python -I tools/build.py "Ghosts'n Goblins (USA).nes" --pack build/ghostsngoblins-usa-widescreen.zxpk
GNG_USA_ROM="Ghosts'n Goblins (USA).nes" python -I tools/build.py "Ghost'n Goblins (Europe).nes" --pack build/ghostsngoblins-europe-widescreen.zxpk
GNG_USA_ROM="Ghosts'n Goblins (USA).nes" python -I tools/build.py "Ghost'n Goblins (Europe).nes" --pack build/ghostsngoblins-europe-ntsc-widescreen.zxpk --ntsc
GNG_USA_ROM="Ghosts'n Goblins (USA).nes" python -I tools/build.py "Makaimura (Japan).nes" --pack build/makaimura-japan-widescreen.zxpk
python -I tools/make_doc.py <zaxnes_zxpksources>/docs/hacks/ghostsngoblins/WIDESCREEN-HACK.md
```

(`GNG_USA_ROM`: the USA ROM, whose bytes around each place the other builds are searched for.)

## 7. Limits

* No sprite in the vertical margins (the extension carries a high byte for x only); the decoder
  does not draw the vertical margins either.
* The game's logic runs every third frame and its scroll moves 3 pixels a step: the smooth
  scrolling shows the background a pixel a frame (the camera reported a pixel or two behind the
  scroll), which needs Zaxnes' report bit 5 (whole pixels, the core of 2026-12-31 on); the
  sprites that move with the camera (Arthur walking, the status lines) stay where the game puts
  them, the others go with the background (the picture scrolled by the camera their page was
  laid out with: the mv3 fix): a still object (the armour on the ground) a pixel a frame with it,
  an object that walks moving on it by the game's own steps, once every third frame (a zombie
  walking right as fast as the camera wobbles a pixel on the screen, as Arthur would without the
  core keeping him still). In the first 4 frames of a walk Zaxnes has not yet found Arthur as
  moving with the camera (it needs two moves of the picture): he wobbles a pixel, as before.
* The builder lists 20 shown objects at most and lays out 64 sprites a page, as the game: past that
  the other page shows the others first, and the game's flicker stays.
* The builder may wait for the NMI (less than a frame, once a step of the game): see section 2.
  Measured over 3600 frames of the first stage in each build: no sprite showing at another x.
* Only the camera-relative flyers' generator (maps 4 and 5) is moved to the wide edge; the others
  make their enemies around Arthur (zombies rising from the ground, crows...), where the game puts
  them, which the margins now show.
* A margin past the stage's map (left of its first screen, right of its last) shows the backdrop.
* The reserve (`margin_reserve`): measured over 6000 scripted frames of the first stage (USA,
  margin 248), it holds up to 2 entries on 629 frames, 16 enemies at once (14 without), drawn asleep
  in grey in the right margin; option off, the list waits as before (the same counts as the
  previous pack, 46 frames of 6000 differing by a sprite byte, timing); margin 0: RAM equal on every
  frame. The game's other makers (zombies from the ground, flyers, the enemies' shots) keep the
  game's 16 slots.
* The overclock removes lag frames, so a replay of the original's inputs frame for frame may drift
  from the original.

**Fixed 2026-12-31: Arthur fell through the rafts with "Invincible" on** (owner's movie `mv1`,
stage 1, margin 128, options `799`: a jump onto the raft over the water, Arthur through it and
drowned). The cause was the "Invincible" component, not the widescreen: besides `$F5E8` it
returned at once at bank 4 `$B795` and `$B905`, read as "the bodies that push Arthur back". Both
are in fact the moving platforms' "Arthur stands on me" code: `$B905` in the rafts' routine
(types `$0D`/`$0E`, `$B84D`/`$B85A`: Arthur 0 to 12 lines above the raft and within 16 pixels
across, then `$04F0` bit 4 set, Arthur put on top and carried), `$B795` the same in the lift's
(type `$0C`, `$B707`). With the option on, no platform could ever be landed on. The two hooks are
removed; `$F5E8` (an enemy's or a shot's touch) stays the component's only place. Checked:

* the movie replayed with the new pack (margin 128, its options): Arthur lands on the raft at
  frame 139 (`$04F0` = `$98`, then `$90`, y held at `$BE` = the raft's `$CA` less 12) and rides
  it; pictures at frames 160 and 504 show him on it (he fell at frame 140 before);
* from the movie's start state (`--load-state`, the same inputs), the original game
  (`--no-builtin-patches`) lands at the same step; the new pack, options `31` (invincible on),
  margin 0 and margin 128, against it over 200 frames: CPU RAM `$0000`-`$00FF` and
  `$0400`-`$07FF` equal on every frame but the builder's scratch (`$22`, `$26`, `$27`, `$2B`,
  `$2C`, `$47`) and the NMI's saved stack pointer `$46` (5 frames: a hook's return address on
  the stack); the sprite pages differ as the widescreen lays them out;
* "Invincible" still protects: 3000 frames of stage 1 walking right from power-on, margin 128,
  Arthur still in his armour among the zombies with the option, in his shorts (hit) without;
* the packs rebuilt with the previous `build.py` are byte-identical to the ones shipped before,
  so the four new packs differ by the two hooks alone. (Note: a movie replayed with
  `--no-builtin-patches` still ran the pack in the harness used; the original was compared from
  the movie's start state with `--load-state`.)

**Fixed 2026-12-31: the mountains shook with "Smooth scrolling"** (owner's movie `mv2`, stage 1,
margin 128, options `799`: Arthur walking right, frames 43-109 of the movie, the mountains of the
background going by jerks). The camera was reported by the camera task alone, every third frame
(the game's logic: `$4E` counts the NMIs, the scheduler `$C39C` waits for `$CD` = 3), with the
game's fraction `$63`, which is 0 while walking: the core had no fraction to shift by, nothing
reported on the two frames between, and on a display faster than the game it slid the picture by
the motion to the next picture times the part of the frame gone by: by the whole step of 3 pixels
in the frame before the scroll moves, then not at all for two frames (and at 60 Hz, a display
phase near the frame's end moved the step a frame early or not, frame after frame). The playfield
and the mountains scroll together (no split: pictures of frames 47-49 against each other, the
mountain rows and the ground rows both 3 pixels on the frame the scroll moves, margins too), and
the report was the right picture's (the scroll moves at frame 48, reported at 47).

The fix makes a camera that moves a pixel a frame: the camera task starts a step towards the
game's camera from the camera reported for the frame before, a third of the distance (its fraction
kept, `D/4 + D/16 + D/64 + D/256`), the NMI (`$C237`, once a frame) half of what is left on the
next frame, all of it on the third (frames counted by `$CD`, 1 to 3; a jump of more than 8 pixels
reported at once). That camera is a pixel or two behind the scroll the PPU draws, which the core
did not show (it shifted by the fraction alone): Zaxnes' report gains bit 5, "whole pixels", the
picture shifted by the camera reported less its own scroll (held to 8 pixels), and the sprites that
move with the camera found from the moves of the picture's scroll (core branch `fix/gng2-core`,
`wide.rs` / `nes_core.rs`; a report without bit 5 is read as before). The NMI was chosen over the
scheduler's wait: a state is made at the frame's end, when the CPU is in that wait, and a first try
hooked there diverged from the first frame from a state made without the pack (its PC in the
middle of the hook's bytes). Checked:

* the movie replayed with the new pack and core (margin 128, its options), frames 40-115: the
  camera the picture is seen at (the scroll plus the core's shift) goes 0.996, 1.000, 1.004 pixel
  a frame while Arthur walks (63 frames), 0 once the camera stops at 250, never backwards; before,
  3, 0, 0. The core's shift per frame: -2.004, -1.004, 0. The flat pictures (frames 48, 60, 100,
  149) are byte-identical to the shipped pack's: the hack changes the shift only; the movie keeps
  its timing (the camera moves at the same frames as with the shipped pack);
* walking left from the movie's start state (`--load-state`, margin 128): -1 pixel a frame, never
  forwards; margin 0 without the widescreen (an aid): the same shifts;
* the other builds: Makaimura walking, -2.004, -1.004, 0; the European (PAL) pack, the scroll moving
  3.5 pixels a step, the camera seen at 1.16-1.17 pixels a frame, even;
* margin 0, options `9` (smooth scrolling on), from the movie's start state, 300 frames walking
  right, left, jumping: CPU RAM against the original (no pack) equal on every frame but the
  builder's and the tasks' scratch (`$22`-`$30`), the NMI's saved stack pointer `$46`, `$9F`, the
  stack and the sprite pages: the same as the shipped pack against the original, and the new pack
  against the shipped one equal on every frame but those;
* Zaxnes' core tests (`cargo test -p zax-nes --lib`): 265 passed.

**Fixed 2026-12-31: the zombies and the armour on the ground shook** with "Smooth scrolling"
(owner's movie `mv3`, stage 1, margin 128, options `799`, 147 frames, no drawn note: Arthur walking
right past the zombies and the armour lying on the ground). The game's logic runs every third
frame: the camera task writes the scroll (`$3D`, `$3E`, `$38` bit 0) early in the round, the sprite
builder lays its pages out later, and the NMI between shows the new scroll with a page laid out a
round before: with the widescreen's builder always (it lays out the page the NMI just sent and
rewrites the other after the next NMI: the page that NMI sends is the old one), with the game's
every other round (it lays out page 2, then copies it to page 3; the other rounds the NMI sends a
page half written). Measured on the movie: the scroll moves at frames 44, 47, 50..., the sprites at
45, 48, 51...; the original game does the same (its RAM equal, its pages alternately late). The
game moving by steps of 3 pixels, background and sprites together but a frame apart, hid it; with
the camera seen a pixel a frame (the mv2 fix), a still object went +2, -4, -1 pixels a frame on the
screen (the armour, frames 44-70: 260, 256, 255, 257, 253, 252...), a zombie 2 ahead, 6 back.

The fix scrolls the picture with the camera of its sprites: each sprite page is tagged with the
scroll it was laid out with (`smooth_tag`), and the NMI writes the tag of the page it sends
(`$C20C`, and `$C267`, its last `$2000` write, whose nametable bit would have undone the first: a
first try showed the picture 256 pixels off for a frame where the camera crosses 256). Without the
widescreen, the game's builder marks the page it writes and the NMI sends the other, whole, in its
place (`$C10D`, `$B1` unchanged). A tag more than 8 NMIs old or 8 pixels from the game's scroll is
left out (a jump, a builder that did not run): the game's scroll, as before. Nothing of the CPU
RAM changes (the tags are in the extension's RAM); the background moves the frame its sprites do,
a frame later than the game's scroll every round. Checked (harness built from the Zaxnes branch
with the bit-5 core; per-frame trace of the core's shift, the playfield's origin and the sprite
records):

* the movie (margin 128, its options): the armour seen at world x 400 on all 108 frames it shows
  (before: 400, 403, 397 by turns), the camera the picture is seen at 0.996, 1.000, 1.004 pixel a
  frame as with the mv2 fix (never backwards), Arthur kept still (steady, x 123) once found; CPU RAM
  equal to the shipped pack's on all 147 frames; the flat pictures of frames 86 and 147 (and of the camera crossing 256, frame 116 of a walk from the movie's start) show
  the stage, the margins and the armour as expected;
* every non-steady sprite followed from frame to frame (same tile, same line) in world pixels, a
  move followed at once by its opposite counted: USA from the movie's start, 2400 frames walking
  right and jumping (margin 128): 0 (shipped pack 2787); margin 0 with the widescreen builder (300 frames): 0;
  margin 0 without the widescreen (the game's builder): 0 (shipped 1558; 286 with page 2 tagged
  alone, before the busy pages were sent the other way); Europe (PAL, steps of 3.5 pixels) 3000
  frames from power-on: 0 (shipped 1936); Makaimura: 0 (shipped 2739). The camera crossing 256 and
  512 at margin 128: no jump;
* CPU RAM frame by frame: new pack against the shipped one, margin 128 (300 and 2400 frames, all
  three builds 3000 frames) and margin 0 with the widescreen: equal on every frame; margin 0
  without the widescreen, smooth scrolling on, against the same without it: 24 frames of 2400
  differing in the builder's list `$0480`-`$049F`, the swap of slots 0 and 3 and scratch (timing of
  the frame's end), as the shipped pack (18); margin 0, every option off, against the original
  from the movie's start state: the first 3 frames only (`$0490`-`$049B`, `$04F8`-`$04FB`), as the
  shipped pack. Smooth scrolling off: none of these hooks applies.
* No Zaxnes change: the core's bit 5 and steady sprites as they are.

---

## Appendices

### A. `src/wide.s`

```asm
; Ghosts'n Goblins (USA): the widescreen hack (Zaxnes hack pack, advanced mode).
;
; The code is assembled for $2000, the zone fantome (widescreen MMC5): Zaxnes shows it to the
; CPU's instruction fetches only, from power-on; the game's data reads and writes of $2000-$3FFF
; still reach the PPU, so this code reads no data of its own (no tables: immediates only). The
; extension's registers and RAM are at $3000-$3FFF for these instructions. The game reaches the
; code through hooks in its own code (tools/build.py), which Zaxnes checks and applies.
;
; The background of the margins is Zaxnes' margin decoder's work (wide_decode/ghostsngoblins.rs:
; the stage's map in PRG-ROM); the hack does the objects:
;
;  * every object's screen x is kept in 16 bits (the game keeps the low byte, $0554), and the
;    sprite builder (bank 4 $8000) gives each sprite the high byte of its x, for both of the
;    game's sprite pages ($0200 in order, $0300 its reverse: the game's flicker); a sprite past
;    the margins is hidden as the original hides one past the screen's edges;
;  * the game's "on the screen" test ($F0A3, which most objects use to hide themselves while
;    off the screen, and some to end) takes the wide view for the enemies (slots 1-16, and 20-21,
;    what the enemies throw): they show and act in the margins as they do, hidden, in the
;    original (option margin_enemies); Arthur's weapons (slots 17-19) too unless the option
;    arthur_attacks_4_3 keeps them to the original screen; Arthur himself keeps it;
;  * the distances the game works out from the 8-bit screen x of two objects (touching Arthur,
;    the distance to him, which side of the screen) in 16 bits, held to -128..127 (so an enemy
;    256 pixels away no longer touches Arthur), and an object's screen x against the screen's
;    edges held to 0..255;
;  * the stage's list of placed objects ($D596: each made when Arthur reaches the screen before
;    its own) also made when it comes within the wide view's right edge (margin_enemies; only
;    while three enemy slots are free, or, with margin_reserve, into a reserve of 16 enemies more
;    in the extension's RAM); with margin_freeze such an object is
;    asleep (drawn, its routine not run; grey with margin_freeze_tint) until the original would
;    have made it, or the original screen reaches it;
;  * the flying enemies the game sends from past the screen's left edge ($86B6) come from past
;    the wide view's (margin_edge_spawns);
;  * the camera reported to Zaxnes for its smooth scrolling (component smooth_scroll).
;
; With a margin of 0 every routine does exactly what the code it replaces does.

; ---------------------------------------------------------------------------- ;
; The widescreen extension (see Zaxnes, docs/WIDESCREEN-EXTENSION.md).

EXT             = $3000         ; the extension's registers and RAM, in the zone fantome
WIDE_HOST       = EXT + $002    ; R: the margin the host offers
WIDE_REQ        = EXT + $003    ; W: the margin asked for
WIDE_LEFT       = EXT + $004    ; nametable columns shown left of the screen
WIDE_RIGHT      = EXT + $005    ; and right of it
WIDE_OVERCLOCK  = EXT + $006    ; extra scanlines of CPU time per frame
WIDE_LAYOUT     = EXT + $007    ; bit 1 sprites free of the extents, bit 5 high bytes per page
WIDE_OPTIONS    = EXT + $00A    ; R: the options the player turned on (bits 0-7)
WIDE_PAGE       = EXT + $00C    ; the sprite page whose high bytes $5100-$51FF write
WIDE_OPTIONS2   = EXT + $01D    ; R: the options' bits 8-15
WIDE_SPRHI      = EXT + $100    ; + 4 n: high byte of the x of sprite n (+1: its flags)
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

OPT_ENEMIES     = $01           ; enemies in the margins (off: the original's edges)
OPT_NO_SLOWDOWN = $04           ; nearly a frame more of CPU time
OPT_FREEZE      = $20           ; objects made ahead in the margins asleep there
OPT_TINT        = $40           ; the asleep ones in grey
OPT_ATTACKS_4_3 = $80           ; Arthur's weapons kept to the original screen
OPT2_EDGE       = $01           ; bit 8: the flyers sent from the wide view's edge
OPT2_RESERVE    = $02           ; bit 9: extra slots for the margins' enemies (the reserve)

MAX_MARGIN      = 248
OVERCLOCK_LINES = 64
NO_SLOWDOWN_LINES = 255
LAST_ENEMY      = $10           ; enemies: slots 1-16
LAST_WEAPON     = $13           ; Arthur's weapons: slots 17-19
LAST_THROWN     = $15           ; what the enemies throw: slots 20-21
SLOTS           = $19           ; 25 slots
FIRST_SCREEN_SLOT = $16         ; slots 22-24: placed on the screen by the game
LENT_SLOT       = $10           ; the enemy slot the reserve lends (16)

; Variables in the extension's RAM.
WV_M            = EXT + $200    ; the margin of this frame
WV_MOBJ         = EXT + $201    ; the enemies' margin (0 with margin_enemies off)
WV_MWEAP        = EXT + $202    ; the weapons' margin (0: kept to 4:3)
WV_FREEZE_ON    = EXT + $203
WV_TINT_ON      = EXT + $204
WV_EDGE_ON      = EXT + $205
WV_RESERVE_ON   = EXT + $206
WV_T0           = EXT + $207    ; scratch
WV_T1           = EXT + $208
WV_T2           = EXT + $209
WV_T3           = EXT + $20A
WV_SL           = EXT + $20B    ; a 16-bit screen x
WV_SH           = EXT + $20C
WV_EARLY        = EXT + $20D    ; non-zero: the list's object at hand is made ahead
WV_X            = EXT + $20E    ; X kept
WV_Y            = EXT + $20F    ; Y kept
WV_HI           = EXT + $210    ; the x high byte of the list entry being drawn
WV_TINT         = EXT + $211    ; its sprites' flags
WV_PAGE_T       = EXT + $212    ; the sprite page laid out this time ($02 or $03)
WV_SELECT       = EXT + $213    ; level select: Select as held last frame (either pad)
WV_TORES        = EXT + $214    ; non-zero: the list's object at hand goes to the reserve
WV_LENT         = EXT + $215    ; non-zero: slot 16 lent to it
WV_RSANY        = EXT + $216    ; non-zero: the reserve holds an entry
WV_RSCL         = EXT + $217    ; the camera at the reserve's last look (emptied on a jump)
WV_RSCH         = EXT + $218
WV_RN           = EXT + $219    ; the reserve's entry at hand
WV_RSLOT        = EXT + $21B    ; the slot it runs in
WV_SR0          = EXT + $2D0    ; smooth scrolling: the camera reported (fraction, low, high)
WV_SR1          = EXT + $2D1
WV_SR2          = EXT + $2D2
WV_SP0          = EXT + $2D3    ; the camera reported for the frame before (fraction, low, high)
WV_SP1          = EXT + $2D4
WV_SP2          = EXT + $2D5
WV_SK           = EXT + $2D6    ; the frames left (this one included) to reach the game's camera
WV_SBUSY        = EXT + $2D7    ; non-zero: the camera task is at it (the NMI leaves it alone)
WV_SFRESH       = EXT + $2D8    ; non-zero: the NMI has seen this frame (WV_SP* is its own)
WV_SLIVE        = EXT + $2D9    ; frames the NMI still reports (the camera task seen lately)
WV_SD0          = EXT + $2DA    ; the step (fraction, pixels)
WV_SD1          = EXT + $2DB
WV_SA0          = EXT + $2DC    ; scratch of the step's division by 3
WV_SA1          = EXT + $2DD
WV_PC_X         = EXT + $2E0    ; + page & 1: the scroll its sprites were laid out with, low byte
WV_PC_H         = EXT + $2E2    ; + page & 1: its nametable bit (the camera's high byte, bit 0)
WV_PC_Y         = EXT + $2E4    ; + page & 1: its scroll down
WV_PC_LEFT      = EXT + $2E6    ; + page & 1: the NMIs that tag stays good for (0: none)
WV_ND           = EXT + $2E8    ; the NMI's scratch: the game's scroll less the page's
WV_NT           = EXT + $2E9    ; the NMI's scratch: the game's nametable bit
WV_TY           = EXT + $2EA    ; Y kept by smooth_tag
WV_TX           = EXT + $2EB    ; X kept by wide_tag_copy
WV_SHNT         = EXT + $2EC    ; the nametable bit across the NMI chose (wide_scroll)
WV_BUSY         = EXT + $2ED    ; the game's builder at a page: bit 0 page 2, bit 1 page 3
WV_SENT         = EXT + $2EE    ; the sprite page the NMI sends ($02 or $03)
RS_USED         = EXT + $2C0    ; the reserve: 16 entries, non-zero in use
RS_F            = EXT + $800    ; + 16 k + n: field k of entry n (the slot's 18 bytes, then its 5 of WV_SXL-WV_SPAGE)
KEEP            = EXT + $980    ; slot 16's fields while lent
OVERFLOW        = EXT + $300    ; the sprites past a page's 64 (OAM format; $5300, unused here)
OVERFLOW_PAGE   = >OVERFLOW
WV_OVHB         = EXT + $400    ; their high bytes and flags
WV_SXL          = EXT + $220    ; + slot: the screen x the game last worked out ($F181)
WV_SXH          = EXT + $240    ; + slot: its high byte
WV_SLEEP        = EXT + $260    ; + slot: non-zero, asleep
WV_STYPE        = EXT + $280    ; + slot: the type it was made with
WV_SPAGE        = EXT + $2A0    ; + slot: the page Arthur makes it at in the original
WV_HB2          = EXT + $500    ; the high bytes and flags of page $0200's sprites, + 4 n
WV_HB3          = EXT + $600    ; of page $0300's
WV_LHI          = EXT + $700    ; + list offset: the x high byte of the sprite list's entry
WV_LTINT        = EXT + $760    ; + list offset: its flags

; The game.
OBJ_STATUS      = $04F0         ; bit 7: shown
OBJ_SY          = $0509
OBJ_TILE        = $0522         ; the object's picture (sprite list entry)
OBJ_ATTR        = $053B
OBJ_SX          = $0554         ; the screen x, low byte
OBJ_XHI         = $0583         ; world x, high and low bytes
OBJ_XLO         = $05AF
OBJ_TYPE        = $0631
CAM_FRAC        = $63
CAM_LO          = $64
CAM_HI          = $65
SCROLL_X        = $3D
SCROLL_Y        = $3E
PPU_CTRL_COPY   = $38           ; the NMI's $2000 (bit 0: the nametable across)
FRAME_COUNT     = $4E           ; the NMI's count of frames since the scheduler's last round
FRAME_STEP      = $CD           ; the frames a round of the scheduler waits for (3 in play)
REPORT_STATUS   = $23           ; across, its fraction, whole pixels (bit 5)
LIST            = $0480         ; the sprite builder's list of objects (y, picture, attr, x)
SWAP            = $8089         ; bank 4: the builder's swap of slots 0 and 3
.ifndef FLYER_TABLE
FLYER_TABLE     = $8718         ; bank 2: offsets of the flyers' generator (Makaimura: $8712)
.endif
.ifndef OBJECT_ROUTINE
OBJECT_ROUTINE  = $9CEA         ; bank 4: JMP ($0026), an object's routine (Makaimura: $9CF2)
.endif
.ifndef OBJECT_LOOP
OBJECT_LOOP     = $9CC8         ; bank 4: the object loop (slots 1-21) (Makaimura: $9CD0)
.endif
SCREEN_X_ROUTINE = $F181        ; an object's screen x (the object loop's second call)
.ifndef STAGE_STEP
STAGE_STEP      = $D57C         ; the stage loop's call the level select follows (Europe $D585,
                                ; Makaimura $D566)
.endif

.segment "CODE"
.org $2000

; ---------------------------------------------------------------------------- ;
; The extension's settings (once a frame of the game, from the sprite builder).
wide_settings:
    LDA     WIDE_HOST
    CMP     #MAX_MARGIN
    BCC     :+
    LDA     #MAX_MARGIN
:   STA     WV_M
    STA     WIDE_REQ
    LDA     WIDE_OPTIONS
    AND     #OPT_ENEMIES
    BEQ     :+
    LDA     WV_M
:   STA     WV_MOBJ
    BEQ     @weapons
    LDA     WIDE_OPTIONS
    AND     #OPT_ATTACKS_4_3
    BEQ     @reach
    LDA     #$00
    BEQ     @weapons
@reach:
    LDA     WV_MOBJ
@weapons:
    STA     WV_MWEAP
    LDA     WIDE_OPTIONS
    AND     #OPT_FREEZE
    STA     WV_FREEZE_ON
    BEQ     :+
    LDA     WIDE_OPTIONS
    AND     #OPT_TINT
:   STA     WV_TINT_ON
    LDA     WIDE_OPTIONS2
    AND     #OPT2_EDGE
    STA     WV_EDGE_ON
    LDA     WIDE_OPTIONS2
    AND     #OPT2_RESERVE
    STA     WV_RESERVE_ON
    LDA     #$00
    STA     WIDE_LEFT
    STA     WIDE_RIGHT
    LDA     #$22                        ; sprites free of the extents, high bytes per page
    STA     WIDE_LAYOUT
    LDA     WIDE_OPTIONS
    AND     #OPT_NO_SLOWDOWN
    BEQ     :+
    LDA     #NO_SLOWDOWN_LINES
    BNE     :++
:   LDA     #OVERCLOCK_LINES
:   STA     WIDE_OVERCLOCK
    RTS

; ---------------------------------------------------------------------------- ;
; Screen x in 16 bits.

; The screen x of object X into WV_SL/WV_SH: the 16-bit one $F181 worked out, when the game's
; low byte is still the one it wrote; the low byte alone otherwise (an object the game places on
; the screen itself), and for slots 22-24 (the status lines' sprites, which the object loop does
; not run). X and Y kept.
wide_sx16:
    LDA     OBJ_SX,x
    STA     WV_SL
    CPX     #FIRST_SCREEN_SLOT
    BCS     @own
    CMP     WV_SXL,x
    BNE     @own
    LDA     WV_SXH,x
    STA     WV_SH
    RTS
@own:
    LDA     #$00
    STA     WV_SH
    RTS

; $F19D, in place of LDA $74 / STA $0554,X / RTS (the end of $F181, the object's screen place):
; its high byte kept too ($78, the high byte of world x - camera).
wide_sx_store:
    LDA     $74
    STA     OBJ_SX,x
    STA     WV_SXL,x
    LDA     $78
    STA     WV_SXH,x
    RTS

; $FA4C, in place of LDA $0554,X / STA $0554,Y (an object placed where object X is): the 16-bit
; x copied with it.
wide_copy_sx:
    LDA     WV_SXL,x
    STA     WV_SXL,y
    LDA     WV_SXH,x
    STA     WV_SXH,y
    LDA     OBJ_SX,x
    STA     OBJ_SX,y
    RTS

; In place of LDA $0554,X (an object's screen x against the screen's edges, or against Arthur's):
; the screen x held to 0..255 (0 left of the screen, 255 right of it).
wide_sx_clamp:
    JSR     wide_sx16
    LDA     WV_SH
    BEQ     @screen
    BMI     @left
    LDA     #$FF
    RTS
@left:
    LDA     #$00
    RTS
@screen:
    LDA     WV_SL
    RTS

; In place of LDA $0554,X / SEC / SBC $0554 (object X's screen x less Arthur's, the distances
; between them): the 16-bit difference held to -128..127. X and Y kept.
wide_dx:
    JSR     wide_sx16
    LDA     WV_SL
    STA     WV_T0
    LDA     WV_SH
    STA     WV_T1
    STX     WV_X
    LDX     #$00
    JSR     wide_sx16
    LDX     WV_X
    SEC
    LDA     WV_T0
    SBC     WV_SL
    STA     WV_T0
    LDA     WV_T1
    SBC     WV_SH
    BMI     @negative
    BNE     @far_right
    LDA     WV_T0
    BMI     @far_right
    RTS
@far_right:
    LDA     #$7F
    RTS
@negative:
    CMP     #$FF
    BNE     @far_left
    LDA     WV_T0
    BPL     @far_left
    RTS
@far_left:
    LDA     #$80
    RTS

; ---------------------------------------------------------------------------- ;
; The "on the screen" test ($F0B0, in place of the end of $F0A3: carry set when world - camera is
; off the screen, $78:$74 across, $77 the high byte down): across, the wide view for the
; enemies and what they throw (slots 1-16, 20-21), for Arthur's weapons (17-19) unless kept to
; 4:3; the original screen for Arthur and the others.
wide_onscreen:
    LDA     $77
    BNE     @out
    CPX     #$00
    BEQ     @game
    CPX     #LAST_ENEMY + 1
    BCC     @enemy
    CPX     #LAST_WEAPON + 1
    BCC     @weapon
    CPX     #LAST_THROWN + 1
    BCS     @game
@enemy:
    LDA     WV_MOBJ
    JMP     @margin
@weapon:
    LDA     WV_MWEAP
@margin:
    STA     WV_T0
    LDA     $78
    BEQ     @in
    CMP     #$01
    BEQ     @right
    CMP     #$FF
    BNE     @out
    LDA     $74                         ; x < 0: x + M >= 0?
    CLC
    ADC     WV_T0
    BCS     @in
@out:
    SEC
    RTS
@right:
    LDA     $74                         ; 256 <= x: below 256 + M?
    CMP     WV_T0
    BCS     @out
@in:
    CLC
    RTS
@game:
    LDA     $78
    BNE     @out
    CLC
    RTS

; ---------------------------------------------------------------------------- ;
; The stage's list of placed objects ($D596): entry ($26), 8 bytes: the screen Arthur makes it
; at, a setting, its type, x (2 bytes), y (2 bytes), its status.

; $D5CB, in place of LDA ($26),Y / CMP $0583 (BEQ / BCC: made), Y = 0: made as the original
; makes it, or, with the enemies in the margins, as soon as its x is within the wide view's right
; edge (asleep with margin_freeze: WV_EARLY). Z set: made; Z clear and carry set: not yet. Y = 0.
wide_list_due:
    LDA     #$00
    STA     WV_EARLY
    LDA     ($26),y
    CMP     OBJ_XHI
    BEQ     @made
    BCC     @made
    LDA     WV_MOBJ
    BEQ     @later
    STA     WV_T0
    LDA     #$00                        ; three free enemy slots at least, or the reserve
    STA     WV_TORES
    STA     WV_T3
    STA     WV_T1
    STX     WV_X
    LDX     #LAST_ENEMY
@count:
    LDA     OBJ_STATUS,x
    BNE     :+
    INC     WV_T1
:   DEX
    BNE     @count
    LDA     WV_T1
    CMP     #$03
    BCS     @slots
    LDA     WV_RESERVE_ON
    BEQ     @short
    JSR     reserve_room
    BCS     @short
    LDA     #$01
    STA     WV_T3
@slots:
    LDX     WV_X
@edge:
    CLC                                 ; the wide view's right edge: camera + 255 + M
    LDA     CAM_LO
    ADC     #$FF
    STA     WV_T1
    LDA     CAM_HI
    ADC     #$00
    STA     WV_T2
    CLC
    LDA     WV_T1
    ADC     WV_T0
    STA     WV_T1
    LDA     WV_T2
    ADC     #$00
    STA     WV_T2
    LDY     #$03                        ; x <= the edge?
    SEC
    LDA     WV_T1
    SBC     ($26),y
    INY
    LDA     WV_T2
    SBC     ($26),y
    LDY     #$00
    BCC     @later
    LDA     #$01
    STA     WV_EARLY
    LDA     WV_T3
    STA     WV_TORES
@made:
    LDA     #$00
    RTS
@short:
    LDX     WV_X
@later:
    LDY     #$00
    LDA     #$01
    CMP     #$00
    RTS

; $D6EE, in place of INC $C1 / RTS (the list's object made in slot X): one made ahead sleeps,
; with margin_freeze, until Arthur reaches the screen the original makes it at.
wide_listed:
    LDA     WV_EARLY
    BEQ     @next
    LDA     WV_FREEZE_ON
    BEQ     @next
    CPX     #LAST_ENEMY + 1
    BCS     @next
    LDA     OBJ_TYPE,x
    STA     WV_STYPE,x
    STY     WV_Y
    LDY     #$00
    LDA     ($26),y
    STA     WV_SPAGE,x
    LDY     WV_Y
    LDA     #$01
    STA     WV_SLEEP,x
@next:
    LDA     #$00
    STA     WV_EARLY
    STA     WV_TORES
    LDA     WV_LENT                     ; made in slot 16 lent: to the reserve
    BEQ     :+
    JSR     reserve_take
:   INC     $C1
    RTS

; The object loop (bank 4 $9CDE, in place of JSR $9CEA, object X's routine): an object asleep
; (once its routine has shown it: they are made hidden, status $40) skips it, until Arthur reaches the screen the original makes it at, or the original screen
; reaches it, or it is past the wide view (the game's own code then hides it).
wide_think:
    LDA     WV_SLEEP,x
    BEQ     @run
    LDA     OBJ_STATUS,x                ; not shown yet: its routine readies it first
    BPL     @run
    LDA     WV_FREEZE_ON
    BEQ     @wake
    LDA     OBJ_TYPE,x
    CMP     WV_STYPE,x
    BNE     @wake
    LDA     OBJ_XHI
    CMP     WV_SPAGE,x
    BCS     @wake
    SEC                                 ; world x - camera
    LDA     OBJ_XLO,x
    SBC     CAM_LO
    STA     WV_T0
    LDA     OBJ_XHI,x
    SBC     CAM_HI
    BEQ     @wake                       ; on the original screen
    CMP     #$01
    BEQ     @right
    CMP     #$FF
    BNE     @wake
    LDA     WV_T0
    CLC
    ADC     WV_MOBJ
    BCC     @wake
    RTS
@right:
    LDA     WV_T0
    CMP     WV_MOBJ
    BCS     @wake
    RTS
@wake:
    LDA     #$00
    STA     WV_SLEEP,x
@run:
    JMP     OBJECT_ROUTINE

; ---------------------------------------------------------------------------- ;
; The reserve (margin_reserve, option bit 9): 16 enemies more, kept in the extension's RAM (RS_F)
; when the stage's list makes one ahead with fewer than three enemy slots free. That one is made in
; slot 16 lent (the game's own object there kept aside and put back) and moved to the reserve.
; Each frame, after the game's object loop (its task, $F36E), an entry runs as the loop runs a slot
; (its routine through wide_think, then $F181), in a free enemy slot (staying there, the game's from
; then on, once on the original screen) or, none free, in slot 16 lent; the sprite builder lists
; the shown ones after the game's objects. The reserve is emptied on a jump of the camera of 64
; pixels or more (a life lost, a stage's start). With
; margin_reserve off, a margin of 0 or margin_enemies off, nothing of it runs.

; The game's free enemy slot search ($DA18, the whole routine): a list's object made ahead into the
; reserve (WV_TORES, called from the list's makers at $D6xx-$D7xx) gets slot 16 lent.
wide_slot:
    LDA     WV_TORES
    BEQ     @game
    TSX
    LDA     $0102,x
    CMP     #$D6
    BCC     @game
    CMP     #$D8
    BCS     @game
    JMP     slot_lend
@game:
    LDY     #$01
@search:
    LDA     OBJ_STATUS,y
    BEQ     @free
    INY
    CPY     #LAST_ENEMY + 1
    BNE     @search
    SEC
    RTS
@free:
    CLC
    RTS

; Slot 16 lent to the list's object made into the reserve (its own kept).
slot_lend:
    LDA     OBJ_STATUS + LENT_SLOT
    STA     KEEP + 0
    LDA     OBJ_SY + LENT_SLOT
    STA     KEEP + 1
    LDA     OBJ_TILE + LENT_SLOT
    STA     KEEP + 2
    LDA     OBJ_ATTR + LENT_SLOT
    STA     KEEP + 3
    LDA     OBJ_SX + LENT_SLOT
    STA     KEEP + 4
    LDA     $056D + LENT_SLOT
    STA     KEEP + 5
    LDA     OBJ_XHI + LENT_SLOT
    STA     KEEP + 6
    LDA     $0599 + LENT_SLOT
    STA     KEEP + 7
    LDA     OBJ_XLO + LENT_SLOT
    STA     KEEP + 8
    LDA     $05C5 + LENT_SLOT
    STA     KEEP + 9
    LDA     $05DB + LENT_SLOT
    STA     KEEP + 10
    LDA     $05F1 + LENT_SLOT
    STA     KEEP + 11
    LDA     $0607 + LENT_SLOT
    STA     KEEP + 12
    LDA     $061D + LENT_SLOT
    STA     KEEP + 13
    LDA     OBJ_TYPE + LENT_SLOT
    STA     KEEP + 14
    LDA     $0647 + LENT_SLOT
    STA     KEEP + 15
    LDA     $065D + LENT_SLOT
    STA     KEEP + 16
    LDA     $066E + LENT_SLOT
    STA     KEEP + 17
    LDA     WV_SXL + LENT_SLOT
    STA     KEEP + 18
    LDA     WV_SXH + LENT_SLOT
    STA     KEEP + 19
    LDA     WV_SLEEP + LENT_SLOT
    STA     KEEP + 20
    LDA     WV_STYPE + LENT_SLOT
    STA     KEEP + 21
    LDA     WV_SPAGE + LENT_SLOT
    STA     KEEP + 22
    LDA     #$01
    STA     WV_LENT
    LDY     #LENT_SLOT
    CLC
    RTS

; The object made in slot 16 lent into a free entry of the reserve, slot 16's own put back.
reserve_take:
    LDX     #$00
@find:
    LDA     RS_USED,x
    BEQ     @found
    INX
    CPX     #$10
    BNE     @find
    JMP     @back                       ; (wide_list_due made sure of one)
@found:
    LDA     #$01
    STA     RS_USED,x
    TXA
    TAY
    LDX     #LENT_SLOT
    LDA     OBJ_STATUS,x
    STA     RS_F + 0,y
    LDA     OBJ_SY,x
    STA     RS_F + 16,y
    LDA     OBJ_TILE,x
    STA     RS_F + 32,y
    LDA     OBJ_ATTR,x
    STA     RS_F + 48,y
    LDA     OBJ_SX,x
    STA     RS_F + 64,y
    LDA     $056D,x
    STA     RS_F + 80,y
    LDA     OBJ_XHI,x
    STA     RS_F + 96,y
    LDA     $0599,x
    STA     RS_F + 112,y
    LDA     OBJ_XLO,x
    STA     RS_F + 128,y
    LDA     $05C5,x
    STA     RS_F + 144,y
    LDA     $05DB,x
    STA     RS_F + 160,y
    LDA     $05F1,x
    STA     RS_F + 176,y
    LDA     $0607,x
    STA     RS_F + 192,y
    LDA     $061D,x
    STA     RS_F + 208,y
    LDA     OBJ_TYPE,x
    STA     RS_F + 224,y
    LDA     $0647,x
    STA     RS_F + 240,y
    LDA     $065D,x
    STA     RS_F + 256,y
    LDA     $066E,x
    STA     RS_F + 272,y
    LDA     WV_SXL,x
    STA     RS_F + 288,y
    LDA     WV_SXH,x
    STA     RS_F + 304,y
    LDA     WV_SLEEP,x
    STA     RS_F + 320,y
    LDA     WV_STYPE,x
    STA     RS_F + 336,y
    LDA     WV_SPAGE,x
    STA     RS_F + 352,y
    LDA     WV_RSANY
    BNE     @back
    LDA     CAM_LO                      ; the camera its entries go with
    STA     WV_RSCL
    LDA     CAM_HI
    STA     WV_RSCH
    LDA     #$01
    STA     WV_RSANY
@back:
    LDA     KEEP + 0
    STA     OBJ_STATUS + LENT_SLOT
    LDA     KEEP + 1
    STA     OBJ_SY + LENT_SLOT
    LDA     KEEP + 2
    STA     OBJ_TILE + LENT_SLOT
    LDA     KEEP + 3
    STA     OBJ_ATTR + LENT_SLOT
    LDA     KEEP + 4
    STA     OBJ_SX + LENT_SLOT
    LDA     KEEP + 5
    STA     $056D + LENT_SLOT
    LDA     KEEP + 6
    STA     OBJ_XHI + LENT_SLOT
    LDA     KEEP + 7
    STA     $0599 + LENT_SLOT
    LDA     KEEP + 8
    STA     OBJ_XLO + LENT_SLOT
    LDA     KEEP + 9
    STA     $05C5 + LENT_SLOT
    LDA     KEEP + 10
    STA     $05DB + LENT_SLOT
    LDA     KEEP + 11
    STA     $05F1 + LENT_SLOT
    LDA     KEEP + 12
    STA     $0607 + LENT_SLOT
    LDA     KEEP + 13
    STA     $061D + LENT_SLOT
    LDA     KEEP + 14
    STA     OBJ_TYPE + LENT_SLOT
    LDA     KEEP + 15
    STA     $0647 + LENT_SLOT
    LDA     KEEP + 16
    STA     $065D + LENT_SLOT
    LDA     KEEP + 17
    STA     $066E + LENT_SLOT
    LDA     KEEP + 18
    STA     WV_SXL + LENT_SLOT
    LDA     KEEP + 19
    STA     WV_SXH + LENT_SLOT
    LDA     KEEP + 20
    STA     WV_SLEEP + LENT_SLOT
    LDA     KEEP + 21
    STA     WV_STYPE + LENT_SLOT
    LDA     KEEP + 22
    STA     WV_SPAGE + LENT_SLOT
    LDA     #$00
    STA     WV_LENT
    RTS

; Carry clear when the reserve has a free entry.
reserve_room:
    LDX     #$0F
@entry:
    LDA     RS_USED,x
    BEQ     @room
    DEX
    BPL     @entry
    SEC
    RTS
@room:
    CLC
    RTS

; Carry clear while the camera is within 64 pixels of the reserve's last look.
reserve_steady:
    SEC
    LDA     CAM_LO
    SBC     WV_RSCL
    STA     WV_T0
    LDA     CAM_HI
    SBC     WV_RSCH
    BEQ     @ahead
    CMP     #$FF
    BNE     @jump
    LDA     WV_T0
    CMP     #$C1
    BCC     @jump
    CLC
    RTS
@ahead:
    LDA     WV_T0
    CMP     #$40
    RTS
@jump:
    SEC
    RTS

reserve_clear:
    LDA     #$00
    LDX     #$0F
@entry:
    STA     RS_USED,x
    DEX
    BPL     @entry
    STA     WV_RSANY
    RTS

; The object loop's task ($F36E, in place of JSR $9CC8, bank 4 shown): the game's loop, then the
; reserve's turns (nothing while it is empty).
wide_objects:
    JSR     OBJECT_LOOP
    LDA     WV_RSANY
    BNE     @turns
    RTS
@turns:
    JSR     reserve_steady              ; a jump of the camera (64 pixels): emptied
    BCS     @empty
@steady:
    LDA     CAM_LO
    STA     WV_RSCL
    LDA     CAM_HI
    STA     WV_RSCH
    LDA     #$00
    STA     WV_RN
@turn:
    LDX     WV_RN
    LDA     RS_USED,x
    BEQ     @next
    JSR     reserve_turn
@next:
    INC     WV_RN
    LDA     WV_RN
    CMP     #$10
    BNE     @turn
    LDA     #$00                        ; any left
    LDX     #$0F
@any:
    ORA     RS_USED,x
    DEX
    BPL     @any
    STA     WV_RSANY
    RTS
@empty:
    JMP     reserve_clear

; Entry WV_RN's turn: in a free enemy slot (staying there once on the original screen), or in slot
; 16 lent.
reserve_turn:
    LDX     #$01
@find:
    LDA     OBJ_STATUS,x
    BNE     @taken
    JMP     @free
@taken:
    INX
    CPX     #LAST_ENEMY + 1
    BNE     @find
    LDA     OBJ_STATUS + LENT_SLOT
    STA     KEEP + 0
    LDA     OBJ_SY + LENT_SLOT
    STA     KEEP + 1
    LDA     OBJ_TILE + LENT_SLOT
    STA     KEEP + 2
    LDA     OBJ_ATTR + LENT_SLOT
    STA     KEEP + 3
    LDA     OBJ_SX + LENT_SLOT
    STA     KEEP + 4
    LDA     $056D + LENT_SLOT
    STA     KEEP + 5
    LDA     OBJ_XHI + LENT_SLOT
    STA     KEEP + 6
    LDA     $0599 + LENT_SLOT
    STA     KEEP + 7
    LDA     OBJ_XLO + LENT_SLOT
    STA     KEEP + 8
    LDA     $05C5 + LENT_SLOT
    STA     KEEP + 9
    LDA     $05DB + LENT_SLOT
    STA     KEEP + 10
    LDA     $05F1 + LENT_SLOT
    STA     KEEP + 11
    LDA     $0607 + LENT_SLOT
    STA     KEEP + 12
    LDA     $061D + LENT_SLOT
    STA     KEEP + 13
    LDA     OBJ_TYPE + LENT_SLOT
    STA     KEEP + 14
    LDA     $0647 + LENT_SLOT
    STA     KEEP + 15
    LDA     $065D + LENT_SLOT
    STA     KEEP + 16
    LDA     $066E + LENT_SLOT
    STA     KEEP + 17
    LDA     WV_SXL + LENT_SLOT
    STA     KEEP + 18
    LDA     WV_SXH + LENT_SLOT
    STA     KEEP + 19
    LDA     WV_SLEEP + LENT_SLOT
    STA     KEEP + 20
    LDA     WV_STYPE + LENT_SLOT
    STA     KEEP + 21
    LDA     WV_SPAGE + LENT_SLOT
    STA     KEEP + 22
    LDX     #LENT_SLOT
    STX     WV_RSLOT
    JSR     reserve_run
    JSR     reserve_store
    LDA     KEEP + 0
    STA     OBJ_STATUS + LENT_SLOT
    LDA     KEEP + 1
    STA     OBJ_SY + LENT_SLOT
    LDA     KEEP + 2
    STA     OBJ_TILE + LENT_SLOT
    LDA     KEEP + 3
    STA     OBJ_ATTR + LENT_SLOT
    LDA     KEEP + 4
    STA     OBJ_SX + LENT_SLOT
    LDA     KEEP + 5
    STA     $056D + LENT_SLOT
    LDA     KEEP + 6
    STA     OBJ_XHI + LENT_SLOT
    LDA     KEEP + 7
    STA     $0599 + LENT_SLOT
    LDA     KEEP + 8
    STA     OBJ_XLO + LENT_SLOT
    LDA     KEEP + 9
    STA     $05C5 + LENT_SLOT
    LDA     KEEP + 10
    STA     $05DB + LENT_SLOT
    LDA     KEEP + 11
    STA     $05F1 + LENT_SLOT
    LDA     KEEP + 12
    STA     $0607 + LENT_SLOT
    LDA     KEEP + 13
    STA     $061D + LENT_SLOT
    LDA     KEEP + 14
    STA     OBJ_TYPE + LENT_SLOT
    LDA     KEEP + 15
    STA     $0647 + LENT_SLOT
    LDA     KEEP + 16
    STA     $065D + LENT_SLOT
    LDA     KEEP + 17
    STA     $066E + LENT_SLOT
    LDA     KEEP + 18
    STA     WV_SXL + LENT_SLOT
    LDA     KEEP + 19
    STA     WV_SXH + LENT_SLOT
    LDA     KEEP + 20
    STA     WV_SLEEP + LENT_SLOT
    LDA     KEEP + 21
    STA     WV_STYPE + LENT_SLOT
    LDA     KEEP + 22
    STA     WV_SPAGE + LENT_SLOT
    RTS
@free:
    STX     WV_RSLOT
    JSR     reserve_run
    LDX     WV_RSLOT
    LDA     OBJ_STATUS,x
    BEQ     @gone
    LDA     WV_SXH,x                    ; on the original screen: the game's
    BNE     @keep
    LDA     OBJ_SX,x
    CMP     WV_SXL,x
    BNE     @keep
@gone:
    LDX     WV_RN
    LDA     #$00
    STA     RS_USED,x
    RTS
@keep:
    JSR     reserve_store
    LDX     WV_RSLOT
    LDA     #$00
    STA     OBJ_STATUS,x
    RTS

; Entry WV_RN into slot WV_RSLOT, then its turn as the game's loop has it ($9CCA-$9CE3).
reserve_run:
    LDY     WV_RN
    LDX     WV_RSLOT
    LDA     RS_F + 0,y
    STA     OBJ_STATUS,x
    LDA     RS_F + 16,y
    STA     OBJ_SY,x
    LDA     RS_F + 32,y
    STA     OBJ_TILE,x
    LDA     RS_F + 48,y
    STA     OBJ_ATTR,x
    LDA     RS_F + 64,y
    STA     OBJ_SX,x
    LDA     RS_F + 80,y
    STA     $056D,x
    LDA     RS_F + 96,y
    STA     OBJ_XHI,x
    LDA     RS_F + 112,y
    STA     $0599,x
    LDA     RS_F + 128,y
    STA     OBJ_XLO,x
    LDA     RS_F + 144,y
    STA     $05C5,x
    LDA     RS_F + 160,y
    STA     $05DB,x
    LDA     RS_F + 176,y
    STA     $05F1,x
    LDA     RS_F + 192,y
    STA     $0607,x
    LDA     RS_F + 208,y
    STA     $061D,x
    LDA     RS_F + 224,y
    STA     OBJ_TYPE,x
    LDA     RS_F + 240,y
    STA     $0647,x
    LDA     RS_F + 256,y
    STA     $065D,x
    LDA     RS_F + 272,y
    STA     $066E,x
    LDA     RS_F + 288,y
    STA     WV_SXL,x
    LDA     RS_F + 304,y
    STA     WV_SXH,x
    LDA     RS_F + 320,y
    STA     WV_SLEEP,x
    LDA     RS_F + 336,y
    STA     WV_STYPE,x
    LDA     RS_F + 352,y
    STA     WV_SPAGE,x
    LDA     OBJ_TYPE,x
    ASL
    TAY
    LDA     OBJECT_ROUTINE + 3,y
    STA     $26
    LDA     OBJECT_ROUTINE + 4,y
    STA     $27
    JSR     wide_think
    JMP     SCREEN_X_ROUTINE

; Slot WV_RSLOT back into entry WV_RN, or the entry freed when the object is gone.
reserve_store:
    LDX     WV_RSLOT
    LDY     WV_RN
    LDA     OBJ_STATUS,x
    BNE     @alive
    STA     RS_USED,y
    RTS
@alive:
    LDA     OBJ_STATUS,x
    STA     RS_F + 0,y
    LDA     OBJ_SY,x
    STA     RS_F + 16,y
    LDA     OBJ_TILE,x
    STA     RS_F + 32,y
    LDA     OBJ_ATTR,x
    STA     RS_F + 48,y
    LDA     OBJ_SX,x
    STA     RS_F + 64,y
    LDA     $056D,x
    STA     RS_F + 80,y
    LDA     OBJ_XHI,x
    STA     RS_F + 96,y
    LDA     $0599,x
    STA     RS_F + 112,y
    LDA     OBJ_XLO,x
    STA     RS_F + 128,y
    LDA     $05C5,x
    STA     RS_F + 144,y
    LDA     $05DB,x
    STA     RS_F + 160,y
    LDA     $05F1,x
    STA     RS_F + 176,y
    LDA     $0607,x
    STA     RS_F + 192,y
    LDA     $061D,x
    STA     RS_F + 208,y
    LDA     OBJ_TYPE,x
    STA     RS_F + 224,y
    LDA     $0647,x
    STA     RS_F + 240,y
    LDA     $065D,x
    STA     RS_F + 256,y
    LDA     $066E,x
    STA     RS_F + 272,y
    LDA     WV_SXL,x
    STA     RS_F + 288,y
    LDA     WV_SXH,x
    STA     RS_F + 304,y
    LDA     WV_SLEEP,x
    STA     RS_F + 320,y
    LDA     WV_STYPE,x
    STA     RS_F + 336,y
    LDA     WV_SPAGE,x
    STA     RS_F + 352,y
    RTS

; The sprite builder's list: the reserve's shown entries after the game's objects (Y the list's
; offset; carry set when the list is full).
reserve_list:
    LDX     #$00
@entry:
    LDA     RS_USED,x
    BEQ     @next
    LDA     RS_F + 0,x                  ; its status: shown
    BPL     @next
    LDA     RS_F + 16,x
    STA     LIST,y
    LDA     RS_F + 32,x
    STA     LIST + 1,y
    LDA     RS_F + 48,x
    STA     LIST + 2,y
    LDA     RS_F + 64,x
    STA     LIST + 3,y
    LDA     #$00                        ; its x high byte: the 16-bit x's while the low byte is it
    STA     WV_T0
    LDA     RS_F + 64,x
    CMP     RS_F + 16 * 18,x
    BNE     @high
    LDA     RS_F + 16 * 19,x
    STA     WV_T0
@high:
    LDA     WV_T0
    STA     WV_LHI,y
    LDA     WV_TINT_ON                  ; grey: asleep, with the option
    BEQ     @tint
    LDA     RS_F + 16 * 20,x
    BEQ     @tint
    LDA     #$01
@tint:
    STA     WV_LTINT,y
    INY
    INY
    INY
    INY
    CPY     #$50
    BCS     @full
@next:
    INX
    CPX     #$10
    BNE     @entry
    CLC
@full:
    RTS

; ---------------------------------------------------------------------------- ;
; The flyers' generator (bank 2 $86E9, in place of x = camera + the table's offset, X its
; entry, Y the slot): one sent from past the screen's left edge comes from past the wide view's.
wide_edge_spawn:
    LDA     FLYER_TABLE,x
    CLC
    ADC     CAM_LO
    STA     OBJ_XLO,y
    LDA     CAM_HI
    ADC     FLYER_TABLE + 1,x
    STA     OBJ_XHI,y
    LDA     FLYER_TABLE + 1,x
    BPL     @rts
    LDA     WV_EDGE_ON
    BEQ     @rts
    SEC
    LDA     OBJ_XLO,y
    SBC     WV_MOBJ
    STA     OBJ_XLO,y
    LDA     OBJ_XHI,y
    SBC     #$00
    STA     OBJ_XHI,y
@rts:
    RTS

; ---------------------------------------------------------------------------- ;
; The sprite builder (bank 4 $8000, in place of its JSR $8089: the whole routine, the game's
; with the x in 16 bits). The game lists the shown objects (20 at most) at $0480: y, picture,
; attributes, x; then lays each picture's sprites out on page $0200 ($80D0; past 64 sprites on
; into page $0300), fills the rest of the page, and copies it in the other order to page $0300
; (the NMI sends the pages in turn, $B1 the last sent: the flicker). Here each entry has the high
; byte of its x too (WV_LHI), each sprite the high byte of its own, kept per page in WV_HB2 /
; WV_HB3 and in the extension's per-page high bytes ($500C, $5100 + 4 n). Selecting a page there
; clears its high bytes, which are written again at once, and its sprites are rewritten one by
; one: a page the NMI sent meanwhile would show sprites with another x. So the page laid out is
; the one the NMI has just sent (WV_PAGE_T: the next NMI sends the other, as it was), and the
; other is rewritten (the copy in the other order) once the NMI has sent it, waiting for that NMI
; when it has not come yet (less than a frame). The sprites past the page's 64 wait in OVERFLOW
; and open the other page, as the game's page 3 has them first.
wide_oam:
    JSR     wide_settings
    JSR     wide_swap
    LDA     $B1                         ; the page laid out: the one just sent
    AND     #$01
    ORA     #$02
    STA     WV_PAGE_T
    JSR     wide_push                   ; its high bytes, those of its sprites now
    LDY     #$00                        ; the list
    LDX     #$00
@list:
    LDA     OBJ_STATUS,x
    BPL     @next
    LDA     OBJ_SY,x
    STA     LIST,y
    LDA     OBJ_TILE,x
    STA     LIST + 1,y
    LDA     OBJ_ATTR,x
    STA     LIST + 2,y
    JSR     wide_sx16
    LDA     WV_SL
    STA     LIST + 3,y
    LDA     WV_SH
    STA     WV_LHI,y
    LDA     #$00                        ; grey: asleep, with the option
    CPX     #LAST_ENEMY + 1
    BCS     :+
    LDA     WV_TINT_ON
    BEQ     :+
    LDA     WV_SLEEP,x
    BEQ     :+
    LDA     #$01
:   STA     WV_LTINT,y
    INY
    INY
    INY
    INY
    CPY     #$50
    BCS     @end
@next:
    INX
    CPX     #SLOTS
    BNE     @list
    LDA     WV_RSANY                    ; the reserve's shown entries (not past a jump of the
    BEQ     @end                        ; camera the object loop has not seen yet)
    JSR     reserve_steady              ; (Y kept)
    BCS     @end
    JSR     reserve_list
@end:
    LDX     #$04
    LDA     #$FF
:   STA     LIST,y
    INY
    DEX
    BNE     :-
    LDA     #$80                        ; the sprites
    STA     $29
    LDA     #$04
    STA     $2A
    LDA     #$00
    STA     $2B
    LDA     WV_PAGE_T
    STA     $2C
    JSR     wide_lay_out
    LDA     #$00                        ; the overflow's size (bytes), or the rest of the page
    STA     WV_T3                       ; hidden
    LDA     $2C
    CMP     #OVERFLOW_PAGE
    BNE     :+
    LDA     $2B
    STA     WV_T3
    JMP     @copy
:   LDX     $2B
    LDA     WV_PAGE_T
    CMP     #$03
    BEQ     @fill3
@fill2:
    LDA     #$FF
    STA     $0200,x
    LDA     #$00
    STA     WV_HB2,x
    INX
    BNE     @fill2
    BEQ     @copy
@fill3:
    LDA     #$FF
    STA     $0300,x
    LDA     #$00
    STA     WV_HB3,x
    INX
    BNE     @fill3
@copy:
    LDA     #$00                        ; the other page once the NMI has sent it (or after
    STA     WV_T0                       ; some 3 frames: an NMI turned off)
    LDA     #$20
    STA     WV_T1
    LDA     WV_PAGE_T
    JSR     smooth_tag                  ; its sprites laid out with the scroll of this round
    LDA     WV_PAGE_T
    EOR     #$01
@wait:
    CMP     $B1
    BEQ     @sent
    DEC     WV_T0
    BNE     @wait
    DEC     WV_T1
    BNE     @wait
@sent:
    JSR     wide_push
    LDA     WV_PAGE_T
    CMP     #$03
    BNE     :+
    JMP     @to2
:   LDX     #$00                        ; page 3: the overflow first, then page 2's sprites in
@over3:                                 ; the other order
    CPX     WV_T3
    BEQ     @rev3
    LDA     OVERFLOW,x
    STA     $0300,x
    LDA     OVERFLOW + 1,x
    STA     $0301,x
    LDA     OVERFLOW + 2,x
    STA     $0302,x
    LDA     WV_OVHB + 1,x
    STA     WV_HB3 + 1,x
    STA     WIDE_SPRHI + 1,x
    LDA     WV_OVHB,x
    STA     WV_HB3,x
    STA     WIDE_SPRHI,x
    LDA     OVERFLOW + 3,x
    STA     $0303,x
    INX
    INX
    INX
    INX
    BNE     @over3
@rev3:
    LDY     #$FC
@from2:
    LDA     $0200,y
    STA     $0300,x
    LDA     $0201,y
    STA     $0301,x
    LDA     $0202,y
    STA     $0302,x
    LDA     WV_HB2 + 1,y                ; its flags and high byte, then its x
    STA     WV_HB3 + 1,x
    STA     WIDE_SPRHI + 1,x
    LDA     WV_HB2,y
    STA     WV_HB3,x
    STA     WIDE_SPRHI,x
    LDA     $0203,y
    STA     $0303,x
    DEY
    DEY
    DEY
    DEY
    INX
    INX
    INX
    INX
    BNE     @from2
    JMP     @done
@to2:
    LDX     #$00                        ; page 2: the same from page 3
@over2:
    CPX     WV_T3
    BEQ     @rev2
    LDA     OVERFLOW,x
    STA     $0200,x
    LDA     OVERFLOW + 1,x
    STA     $0201,x
    LDA     OVERFLOW + 2,x
    STA     $0202,x
    LDA     WV_OVHB + 1,x
    STA     WV_HB2 + 1,x
    STA     WIDE_SPRHI + 1,x
    LDA     WV_OVHB,x
    STA     WV_HB2,x
    STA     WIDE_SPRHI,x
    LDA     OVERFLOW + 3,x
    STA     $0203,x
    INX
    INX
    INX
    INX
    BNE     @over2
@rev2:
    LDY     #$FC
@from3:
    LDA     $0300,y
    STA     $0200,x
    LDA     $0301,y
    STA     $0201,x
    LDA     $0302,y
    STA     $0202,x
    LDA     WV_HB3 + 1,y
    STA     WV_HB2 + 1,x
    STA     WIDE_SPRHI + 1,x
    LDA     WV_HB3,y
    STA     WV_HB2,x
    STA     WIDE_SPRHI,x
    LDA     $0303,y
    STA     $0203,x
    DEY
    DEY
    DEY
    DEY
    INX
    INX
    INX
    INX
    BNE     @from3
@done:
    LDA     WV_PAGE_T                   ; the other page's too, now rewritten
    EOR     #$01
    JSR     smooth_tag
    JSR     wide_swap
    RTS

; Selects sprite page A for the extension's high bytes (which clears them) and writes those of
; its shadow (WV_HB2 or WV_HB3) again.
wide_push:
    STA     WIDE_PAGE
    LDX     #$00
    CMP     #$03
    BEQ     @page3
@page2:
    LDA     WV_HB2,x
    BEQ     :+
    STA     WIDE_SPRHI,x
:   LDA     WV_HB2 + 1,x
    BEQ     :+
    STA     WIDE_SPRHI + 1,x
:   INX
    INX
    INX
    INX
    BNE     @page2
    RTS
@page3:
    LDA     WV_HB3,x
    BEQ     :+
    STA     WIDE_SPRHI,x
:   LDA     WV_HB3 + 1,x
    BEQ     :+
    STA     WIDE_SPRHI + 1,x
:   INX
    INX
    INX
    INX
    BNE     @page3
    RTS

; The game's swap of slots 0 and 3 (the builder's drawing order), the 16-bit x and sleep kept
; with them.
wide_swap:
    JSR     SWAP
    LDX     #$00
    LDY     #$03
    LDA     WV_SXL,x
    PHA
    LDA     WV_SXL,y
    STA     WV_SXL,x
    PLA
    STA     WV_SXL,y
    LDA     WV_SXH,x
    PHA
    LDA     WV_SXH,y
    STA     WV_SXH,x
    PLA
    STA     WV_SXH,y
    LDA     WV_SLEEP,x
    PHA
    LDA     WV_SLEEP,y
    STA     WV_SLEEP,x
    PLA
    STA     WV_SLEEP,y
    RTS

; The game's $80D0: each entry of the list ($29) laid out as sprites at ($2B), until the list's
; end or past page 3. An entry's picture: ($81EB + 2 picture) points at its count, its layout
; (offsets at ($9491 + 2 layout): x then y per sprite), then a tile and an attribute per sprite
; ($FF: none); the attributes at ($9AE7 + 2 attr) are ORed in. The x in 16 bits: a sprite is
; shown within [-M, 256 + M), its high byte kept per OAM offset.
wide_lay_out:
    LDY     #$02
    LDA     ($29),y
    CMP     #$FF
    BNE     :+
    RTS
:   LDA     $29                         ; the entry's x high byte and flags
    SEC
    SBC     #$80
    TAY
    LDA     WV_LHI,y
    STA     WV_HI
    LDA     WV_LTINT,y
    STA     WV_TINT
    LDY     #$01
    LDA     ($29),y
    LDX     #$00
    LDY     #$00
    CLC
    STA     $24
    LDA     #$00
    STA     $25
    ASL     $24
    ROL     $25
    CLC
    LDA     $24
    ADC     #$EB
    STA     $24
    LDA     $25
    ADC     #$81
    STA     $25
    LDA     ($24),y
    STA     $26
    INY
    LDA     ($24),y
    STA     $27
    LDA     ($26,x)
    STA     $23
    JSR     wide_inc26
    LDA     ($26,x)
    ASL     A
    ADC     #$91
    STA     $24
    LDA     #$00
    ADC     #$94
    STA     $25
    LDY     #$00
    LDA     ($24),y
    STA     $2F
    INY
    LDA     ($24),y
    STA     $30
    JSR     wide_inc26
    LDY     #$02
    LDA     ($29),y
    ASL     A
    ADC     #$E7
    STA     $24
    LDA     #$00
    ADC     #$9A
    STA     $25
    LDY     #$00
    LDA     ($24),y
    STA     $2D
    INY
    LDA     ($24),y
    STA     $2E
@sprite:
    LDY     #$01
    LDA     ($26,x)
    CMP     #$FF
    BNE     :+
    JMP     @skip_x
:   STA     ($2B),y
    LDY     #$03                        ; x = the entry's x + the offset, 16-bit
    LDA     ($2F,x)
    STA     WV_T0
    CLC
    ADC     ($29),y
    STA     WV_T2                       ; written last, with its high byte
    LDA     WV_T0
    BMI     :+
    LDA     WV_HI
    ADC     #$00
    JMP     :++
:   LDA     WV_HI
    ADC     #$FF
:   STA     WV_T1                       ; within [-M, 256 + M)?
    BEQ     @x_done
    CMP     #$01
    BEQ     @x_right
    CMP     #$FF
    BNE     @x_hide
    LDA     WV_T2                       ; x < 0: x + M >= 0?
    CLC
    ADC     WV_M
    BCS     @x_done
@x_hide:
    JMP     @skip_x
@x_right:
    LDA     WV_T2                       ; 256 <= x: below 256 + M?
    CMP     WV_M
    BCS     @x_hide
@x_done:
    JSR     wide_inc2f
    LDA     ($2F,x)                     ; y, as the game
    LDY     #$00
    CLC
    ADC     ($29),y
    STA     ($2B),y
    BCC     @y_done
    LDA     ($2F,x)
    BPL     @y_hide
    EOR     #$FF
    STA     $9F
    INC     $9F
    LDA     ($29),y
    SEC
    SBC     $9F
    BCS     @y_done
@y_hide:
    JMP     @skip_y
@y_done:
    JSR     wide_inc2f
    JSR     wide_inc26
    LDA     ($2D,x)
    LDY     #$02
    ORA     ($26,x)
    STA     ($2B),y
    JSR     wide_inc26
    JSR     wide_inc2d
    LDY     $2B                         ; the sprite's flags and high byte, then its x: to
    LDA     $2C                         ; the extension too on the page laid out (selected)
    CMP     #OVERFLOW_PAGE
    BEQ     @past
    CMP     #$03
    BEQ     @page3
    LDA     WV_TINT
    STA     WV_HB2 + 1,y
    STA     WIDE_SPRHI + 1,y
    LDA     WV_T1
    STA     WV_HB2,y
    STA     WIDE_SPRHI,y
    LDA     WV_T2
    STA     $0203,y
    JMP     @placed
@page3:
    LDA     WV_TINT
    STA     WV_HB3 + 1,y
    STA     WIDE_SPRHI + 1,y
    LDA     WV_T1
    STA     WV_HB3,y
    STA     WIDE_SPRHI,y
    LDA     WV_T2
    STA     $0303,y
    JMP     @placed
@past:
    LDA     WV_T1                       ; past the page's 64 sprites: in the overflow, the
    STA     WV_OVHB,y                   ; other page's first sprites (written there later)
    LDA     WV_TINT
    STA     WV_OVHB + 1,y
    LDA     WV_T2
    STA     OVERFLOW + 3,y
@placed:
    CLC
    LDA     $2B
    ADC     #$04
    STA     $2B
    BNE     @count
    LDA     $2C                         ; the page full: on to the overflow, or the end
    CMP     #OVERFLOW_PAGE
    BNE     :+
    RTS
:   LDA     #OVERFLOW_PAGE
    STA     $2C
@count:
    DEC     $23
    BEQ     :+
    JMP     @sprite
:   CLC
    LDA     $29
    ADC     #$04
    STA     $29
    LDA     $2A
    ADC     #$00
    STA     $2A
    JMP     wide_lay_out
@skip_x:
    JSR     wide_inc2f
@skip_y:
    JSR     wide_inc26
    JSR     wide_inc26
    JSR     wide_inc2d
    JSR     wide_inc2f
    JMP     @count

wide_inc26:
    INC     $26
    BNE     :+
    INC     $27
:   RTS

wide_inc2d:
    INC     $2D
    BNE     :+
    INC     $2E
:   RTS

wide_inc2f:
    INC     $2F
    BNE     :+
    INC     $30
:   RTS

; ---------------------------------------------------------------------------- ;
; Smooth scrolling (the component smooth_scroll; applied with or without the widescreen): the
; camera $65:$64 (fraction $63) reported to Zaxnes. The game's logic runs every third frame and
; its camera moves 3 pixels a step, the picture still in between: reported as it is (the first
; version, from the camera task alone), the core had nothing to smooth (its fraction is 0) and, on
; a display faster than the game, moved the picture between two frames in one of three only, by
; the whole step: the background (the mountains) went by jerks (owner's movie mv2, 2026-12-31).
; Now a camera is reported every frame, moving to the game's in as many frames as the game's step
; lasts ($CD): 1 pixel a frame for 3 pixels in 3 frames, the report a pixel or two behind the
; scroll the PPU draws, with status bit 5 (whole pixels: the core shifts the picture by the whole
; difference). The camera task ($E745, in place of LDA $64 / STA $3D) starts the step; the NMI
; ($C237, in place of INC $4E / LDX #$00: once a frame, its frame count) goes on with it on the
; frames between (the count short of $CD: no logic this frame, the camera stays), while the
; camera task was seen lately. A jump of more than 8 pixels is reported at once. (The NMI, not the
; scheduler's wait: a state is made at the frame's end, when the CPU is in that wait, and a hook
; there would have its PC inside the hook's bytes or in the zone, which a state made or loaded
; without the hack does not have.)

; The camera task: the step starts, from the camera reported for the frame before.
wide_smooth:
    TXA                                 ; X and Y kept for the task
    PHA
    TYA
    PHA
    LDA     #$01
    STA     WV_SBUSY
    LDA     WV_SFRESH
    BNE     :+
    JSR     smooth_commit               ; the wait has not seen this frame (the game ran late)
:   LDA     #$00
    STA     WV_SFRESH
    LDA     #$04
    STA     WV_SLIVE
    LDA     FRAME_STEP                  ; the step's frames: $CD, 1 to 3
    BNE     :+
    LDA     #$01
:   CMP     #$04
    BCC     :+
    LDA     #$03
:   STA     WV_SK
    LDA     WV_SP0
    STA     WV_SR0
    LDA     WV_SP1
    STA     WV_SR1
    LDA     WV_SP2
    STA     WV_SR2
    JSR     smooth_step
    LDA     #$00
    STA     WV_SBUSY
    PLA
    TAY
    PLA
    TAX
    LDA     CAM_LO
    STA     SCROLL_X
    RTS

; The NMI, once a frame: the step goes on (A and Y free, X 0 after, as the NMI's LDX #$00).
wide_nmi:
    INC     FRAME_COUNT
    LDA     WV_SBUSY
    BNE     @done                       ; the camera task was cut by this NMI: its report stands
    LDA     WV_SLIVE
    BEQ     @done
    DEC     WV_SLIVE
    JSR     smooth_commit
    LDA     FRAME_COUNT
    CMP     FRAME_STEP
    BCS     @done                       ; the logic runs this frame: the camera task's step
    LDA     WV_SK
    CMP     #$02
    BCC     :+
    DEC     WV_SK
:   JSR     smooth_step
@done:
    LDX     #$00
    RTS

; A new frame: the camera reported is the frame before's.
smooth_commit:
    LDA     WV_SR0
    STA     WV_SP0
    LDA     WV_SR1
    STA     WV_SP1
    LDA     WV_SR2
    STA     WV_SP2
    LDA     #$01
    STA     WV_SFRESH
    RTS

; The camera reported moves to the game's by its distance over the frames left (WV_SK, 1 to 3),
; then is reported.
smooth_step:
    SEC
    LDA     CAM_FRAC
    SBC     WV_SR0
    STA     WV_SD0
    LDA     CAM_LO
    SBC     WV_SR1
    STA     WV_SD1
    LDA     CAM_HI
    SBC     WV_SR2
    BEQ     @ahead
    CMP     #$FF
    BNE     @jump
    LDA     WV_SD1                      ; behind: 8 pixels at most
    CMP     #$F8
    BCC     @jump
    BCS     @near
@ahead:
    LDA     WV_SD1
    CMP     #$09
    BCS     @jump
@near:
    LDA     WV_SK
    CMP     #$02
    BCC     @jump                       ; the last frame: the game's camera
    BEQ     @half
    LDA     #$00                        ; a third: D/4 + D/16 + D/64 + D/256
    STA     WV_SA0
    STA     WV_SA1
    LDX     #$04
@third:
    JSR     smooth_quarter
    CLC
    LDA     WV_SA0
    ADC     WV_SD0
    STA     WV_SA0
    LDA     WV_SA1
    ADC     WV_SD1
    STA     WV_SA1
    DEX
    BNE     @third
    LDA     WV_SA0
    STA     WV_SD0
    LDA     WV_SA1
    STA     WV_SD1
    JMP     @add
@half:
    JSR     smooth_halve
@add:
    LDY     #$00                        ; the step's sign, for the high byte
    LDA     WV_SD1
    BPL     :+
    DEY
:   CLC
    LDA     WV_SR0
    ADC     WV_SD0
    STA     WV_SR0
    LDA     WV_SR1
    ADC     WV_SD1
    STA     WV_SR1
    TYA
    ADC     WV_SR2
    STA     WV_SR2
    JMP     smooth_report
@jump:
    LDA     CAM_FRAC
    STA     WV_SR0
    LDA     CAM_LO
    STA     WV_SR1
    LDA     CAM_HI
    STA     WV_SR2
smooth_report:
    LDA     WV_SR1
    STA     REPORT + 1
    LDA     WV_SR2
    STA     REPORT + 2
    LDA     WV_SR0
    STA     REPORT + 3
    LDA     #REPORT_STATUS
    STA     REPORT
    RTS

; WV_SD1:WV_SD0 divided by 4, then by 2 (signed).
smooth_quarter:
    JSR     smooth_halve
smooth_halve:
    LDA     WV_SD1
    CMP     #$80
    ROR     WV_SD1
    ROR     WV_SD0
    RTS

; The sprites and the scroll of one picture (fixed 2026-12-31, owner's movie mv3: the zombies and
; the armour lying on the ground shook against the background). The game's logic runs every third
; frame; the camera task writes the scroll ($3D, $3E, $38 bit 0) early in the round, while the
; sprite builder lays its pages out later, the NMI between: the NMI that follows the round shows
; the new scroll with a page laid out a round before (always with the widescreen's builder, which
; lays out the page just sent and rewrites the other after that NMI; every other round with the
; game's, which lays out page 2, then copies it to page 3), the sprites of the world 3 pixels off
; the background for a frame. The game moving by steps of 3 pixels hid it; with the camera seen a
; pixel a frame, those sprites went 2 ahead, 1 behind, 1 ahead... So each page is tagged with the
; scroll its sprites were laid out with (smooth_tag), and the NMI ($C20C, in place of its writes of
; $3D, $3E and $38 to the PPU; and $C267, its last write of $38 to $2000, whose nametable bit
; across would undo the first's) scrolls the picture by the tag of the page it sends: the background
; then moves the frame its sprites do. A tag older than 8 NMIs or more than 8 pixels from the
; game's scroll (a jump, a builder that did not run) is left out: the game's scroll, as it was.

; A = the page ($02 or $03) whose sprites are laid out with the game's scroll of now.
smooth_tag:
    STY     WV_TY
    AND     #$01
    TAY
    LDA     #$00                        ; not read while written (an NMI between)
    STA     WV_PC_LEFT,y
    LDA     SCROLL_X
    STA     WV_PC_X,y
    LDA     SCROLL_Y
    STA     WV_PC_Y,y
    LDA     PPU_CTRL_COPY
    AND     #$01
    STA     WV_PC_H,y
    LDA     #$08
    STA     WV_PC_LEFT,y
    LDY     WV_TY
    RTS

; Without the widescreen (whose builder tags its own pages and never writes the page the NMI
; may send), the game's sprite builder lays page 2 out, hides the rest of it, then copies it to
; page 3 in the other order, and the NMI may come at any time: the page it sends was then half
; new, half old (the original's, a frame in two rounds). Page 2 is marked as being written from
; its lay-out's start (bank 4 $803C, in place of LDA #$80 / STA $29) to the copy's start (bank 4
; $8069, in place of LDA $26 / AND #$FC / TAX), where it is tagged and page 3 marked instead,
; until the copy's end (bank 4 $8089, in place of LDA $04F0: the swap the copy's end falls into,
; also called at the builder's start, from $8000, and by wide_swap, from the zone, where nothing
; is tagged: the copy's end returns to the builder's caller, in the ROM), where page 3 is tagged.
; The NMI's DMA (wide_dma) sends the other page, whole with its tag, in place of one marked.
wide_tag_game:
    LDA     #$01                        ; page 2 being written
    STA     WV_BUSY
    LDA     #$80
    STA     $29
    RTS

wide_tag_fill:
    LDA     #$02
    JSR     smooth_tag
    LDA     #$02                        ; page 3 being written (the copy), page 2 whole
    STA     WV_BUSY
    LDA     $26
    AND     #$FC
    TAX
    RTS

wide_tag_copy:
    STX     WV_TX
    TSX
    LDA     $0104,x                     ; called from the zone (wide_swap)?
    BPL     :++
    CMP     #>BUILDER_RET               ; by the builder's start (JSR $8089 at $8000)?
    BNE     :+
    LDA     $0103,x
    CMP     #<BUILDER_RET
    BEQ     :++
:   LDA     #$03                        ; no: the copy's end
    JSR     smooth_tag
    LDA     #$00
    STA     WV_BUSY
:   LDX     WV_TX
    LDA     $04F0
    RTS

; The NMI's DMA ($C10D, in place of STA $4014; A the page $B1 names): the other page while the
; game's builder writes that one (WV_BUSY; never with the widescreen); $B1 is left as it is.
wide_dma:
    STA     WV_SENT
    SEC
    SBC     #$01                        ; page 2: bit 0, page 3: bit 1
    AND     WV_BUSY
    BEQ     :+
    LDA     WV_SENT
    EOR     #$01
    STA     WV_SENT
:   LDA     WV_SENT
    STA     $4014
    RTS

; The NMI's scroll for the page it sent (A, X free; the NMI goes on at $C21B).
wide_scroll:
    LDA     WV_PC_LEFT                  ; the tags age
    BEQ     :+
    DEC     WV_PC_LEFT
:   LDA     WV_PC_LEFT + 1
    BEQ     :+
    DEC     WV_PC_LEFT + 1
:   LDA     WV_SENT
    AND     #$01
    TAX
    LDA     WV_PC_LEFT,x
    BEQ     @game
    LDA     PPU_CTRL_COPY               ; across: the game's less the tag's, 9 bits
    AND     #$01
    STA     WV_NT
    SEC
    LDA     SCROLL_X
    SBC     WV_PC_X,x
    STA     WV_ND
    LDA     WV_NT
    SBC     WV_PC_H,x
    AND     #$01
    BNE     @behind
    LDA     WV_ND                       ; 0 to 8 pixels ahead
    CMP     #$09
    BCS     @game
    BCC     @down
@behind:
    LDA     WV_ND                       ; 1 to 8 pixels behind
    CMP     #$F8
    BCC     @game
@down:
    SEC                                 ; down: within 8 pixels too
    LDA     SCROLL_Y
    SBC     WV_PC_Y,x
    CLC
    ADC     #$08
    CMP     #$11
    BCS     @game
    LDA     WV_PC_X,x
    STA     $2005
    LDA     WV_PC_Y,x
    STA     $2005
    LDA     WV_PC_H,x
    STA     WV_SHNT
    LDA     PPU_CTRL_COPY
    AND     #$FE
    ORA     WV_SHNT
    STA     $2000
    RTS
@game:
    LDA     SCROLL_X
    STA     $2005
    LDA     SCROLL_Y
    STA     $2005
    LDA     PPU_CTRL_COPY
    STA     $2000
    AND     #$01
    STA     WV_SHNT
    RTS

; The NMI's end ($C267, in place of LDA $38 / ORA #$80 / STA $38 / STA $2000): the same, the
; nametable bit across the one wide_scroll chose; A as the game leaves it (STA $5A follows).
wide_nmi_end:
    LDA     PPU_CTRL_COPY
    ORA     #$80
    STA     PPU_CTRL_COPY
    AND     #$FE
    ORA     WV_SHNT
    STA     $2000
    LDA     PPU_CTRL_COPY
    RTS

; ---------------------------------------------------------------------------- ;
; Level select (the component level_select): the stage loop's JSR STAGE_STEP ($D3ED), then Select
; pressed (on either pad) ends the stage: $BF set, as when Arthur takes the key, and the game's own
; end of the stage follows ($D436), then the next one. A alone is used.
wide_select:
    JSR     STAGE_STEP
    LDA     $42
    ORA     $44
    AND     #$20
    CMP     WV_SELECT
    STA     WV_SELECT
    BEQ     @done
    CMP     #$20
    BNE     @done
    LDA     #$01
    STA     $BF
@done:
    RTS

wide_end:
.assert wide_end <= $3000, error, "widescreen code past the zone's code half"
```

### B. `tools/build.py`

```python
"""Builds the Ghosts'n Goblins widescreen hack packs (advanced mode).

Usage: python -I tools/build.py "<rom>.nes" --pack <out.zxpk> [--ntsc]

The ROM is Ghosts'n Goblins (USA) (the hack's reference: its places are this build's), Ghost'n
Goblins (Europe) (PAL; with --ntsc the same pack for the ROMs of that code whose header says NTSC)
or Makaimura (Japan): the same routines a few bytes elsewhere. Each place of the USA build is found
in the other build by the bytes around it (unique, `place`), or given (MOVES); the original bytes a
hook replaces must be the USA's but where ORIGINALS gives the build's (an operand moved with a
table); the code's few constants of a bank (an object's routine, the flyers' table) are set per
build (DEFINES).

src/wide.s is assembled (ca65 + ld65, run through WSL when not on the PATH) for $2000, the zone
fantome (widescreen MMC5): Zaxnes shows the code to instruction fetches only from power-on (it
reads no data of its own), the extension's registers and RAM at $3000-$3FFF. The pack is written
by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its folder in the environment variable
ZAXNES_TOOLS): the hooks, each a 16 KiB bank and a CPU address with the game's bytes it replaces,
checked and applied by Zaxnes; the ROM keeps its size. The widescreen is in two groups: "core"
(Base: the sprites, their 16-bit x) and "enemies" (Enemies in the margins, needing it: the game's
"on the screen" test, its 8-bit distances, the stage's list made ahead and asleep, the flyers at
the wide edge), with checks of the game's code the hack's own repeats or relies on (CHECKS).
"Invincible" is a component of its own, without code (the place Arthur is hit returns at
once), applied by Zaxnes while the option is on, with or without the widescreen; so is
"smooth_scroll" (the camera task's scroll write and the NMI's frame count: a camera reported
every frame, a pixel a frame to the game's, its code in the zone; the NMI's scroll writes, by the
camera the sprite page it sends was laid out with, and the game's builder tagging its pages) and
"level_select" (the stage loop's call at $D3ED: Select ends the stage, $BF set).
"""

import os
import shutil
import subprocess
import sys
import zlib

SOURCE_CRC = 0xB4E4879E         # Ghosts'n Goblins (USA), data without the iNES header
EUROPE_CRC = 0x9369A2F8         # Ghost'n Goblins (Europe), PAL
JAPAN_CRC = 0xBF3635CF          # Makaimura (Japan)
NAMES = {SOURCE_CRC: "Ghosts'n Goblins (USA)", EUROPE_CRC: "Ghost'n Goblins (Europe)",
         JAPAN_CRC: 'Makaimura (Japan)'}
# Places the signature search does not find in a build (their bytes around changed): the USA
# place, the build's.
MOVES = {
    EUROPE_CRC: {(2, 0x86B6): 0x86B6, (7, 0xD3ED): 0xD3EB},
    JAPAN_CRC: {(7, 0xD3ED): 0xD3D7, (4, 0x9CDE): 0x9CE6, (2, 0x86E9): 0x86E3, (2, 0x86B6): 0x86B0,
                (2, 0x86FA): 0x86F4, (4, 0x9CC8): 0x9CD0, (4, 0x9CE1): 0x9CE9, (7, 0xF36E): 0xF36E},
}
# The original bytes of a hook in a build where an operand differs from the USA's.
ORIGINALS = {
    EUROPE_CRC: {(7, 0xD3ED): '20 85 d5'},
    JAPAN_CRC: {(7, 0xD3ED): '20 66 d5', (4, 0x9CDE): '20 f2 9c', (7, 0xF36E): '20 d0 9c',
                (2, 0x86E9): 'bd 12 87 18 65 64 99 af 05 a5 65 7d 13 87 99 83 05'},
}
# The code's constants of a build (ca65 -D).
DEFINES = {
    SOURCE_CRC: {},
    EUROPE_CRC: {'STAGE_STEP': 0xD585},
    JAPAN_CRC: {'OBJECT_ROUTINE': 0x9CF2, 'FLYER_TABLE': 0x8712, 'STAGE_STEP': 0xD566,
                'OBJECT_LOOP': 0x9CD0},
}
BANK_SIZE = 0x4000
PRG_BANKS = 8
PRG_SIZE = PRG_BANKS * BANK_SIZE
FIXED = 7
PACK_START = 0x2000
PACK_SIZE = 0x1000

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def jsr(target):
    return bytes([0x20, target & 0xFF, target >> 8])


def jmp(target):
    return bytes([0x4C, target & 0xFF, target >> 8])


# The places the game compares an object's 8-bit screen x with Arthur's (LDA $0554,X / SEC /
# SBC $0554): the distances, in 16 bits (wide_dx). Bank 4.
DISTANCES = [0x9E20, 0xA444, 0xB268, 0xB786, 0xB8F6]
# The places the game reads an object's screen x against the screen's edges or Arthur's x
# (LDA $0554,X): held to 0..255 (wide_sx_clamp). (bank, address)
EDGES = [(4, 0xA3F0), (4, 0xA8C5), (4, 0xA8D1), (4, 0xAFA1), (4, 0xAFAF), (4, 0xB077),
         (4, 0xB4D1), (4, 0xB66D), (4, 0xBD8B), (4, 0xBD97), (FIXED, 0xDF70), (FIXED, 0xDF80)]


def hooks(sym, place=lambda bank, address: address):
    """The patches: (group, bank, address, original bytes, new bytes) of the USA build; bank 7 is
    the fixed one. `place` gives the build's address of a USA place (for the JMP back)."""
    out = []

    def put(group, bank, address, original, new):
        out.append((group, bank, address, bytes.fromhex(original), bytes(new)))

    # Core: the sprite builder, the 16-bit screen x of every object.
    put('core', 4, 0x8000, '20 89 80', jmp(sym['wide_oam']))
    put('core', FIXED, 0xF19D, 'a5 74 9d 54 05 60', jmp(sym['wide_sx_store']))
    put('core', FIXED, 0xFA4C, 'bd 54 05 99 54 05', jsr(sym['wide_copy_sx']))
    # Enemies: the "on the screen" test, the 8-bit distances and edges.
    put('enemies', FIXED, 0xF0B0, 'a5 77 d0 04 a5 78 f0 02 38 60 18 60', jmp(sym['wide_onscreen']))
    for address in DISTANCES:
        put('enemies', 4, address, 'bd 54 05 38 ed 54 05', jsr(sym['wide_dx']))
    for bank, address in EDGES:
        put('enemies', bank, address, 'bd 54 05', jsr(sym['wide_sx_clamp']))
    # The stage's list made ahead, asleep; the object loop.
    put('enemies', FIXED, 0xD5CB, 'b1 26 cd 83 05', jsr(sym['wide_list_due']))
    put('enemies', FIXED, 0xD6EE, 'e6 c1 60', jmp(sym['wide_listed']))
    put('enemies', 4, 0x9CDE, '20 ea 9c', jsr(sym['wide_think']))
    # The reserve (margin_reserve): the free enemy slot search, the object loop's task.
    put('enemies', FIXED, 0xDA18, 'a0 01 b9 f0 04', jmp(sym['wide_slot']))
    put('enemies', FIXED, 0xF36E, '20 c8 9c', jsr(sym['wide_objects']))
    # The flyers' generator: from past the wide view's left edge.
    put('enemies', 2, 0x86E9, 'bd 18 87 18 65 64 99 af 05 a5 65 7d 19 87 99 83 05',
        jsr(sym['wide_edge_spawn']) + jmp(place(2, 0x86E9) + 17))
    # Level select (a component of its own): the stage loop's call, then Select ends the stage.
    put('level_select', FIXED, 0xD3ED, '20 7c d5', jsr(sym['wide_select']))
    # Smooth scrolling (a component of its own): the camera task's scroll write.
    put('smooth_scroll', FIXED, 0xE745, 'a5 64 85 3d', jsr(sym['wide_smooth']))
    # and the NMI's frame count, once a frame: the camera reported moves on between two steps of
    # the game (owner's movie mv2, the mountains going by jerks).
    put('smooth_scroll', FIXED, 0xC237, 'e6 4e a2 00', jsr(sym['wide_nmi']) + bytes([0xEA]))
    # and the NMI's scroll writes (and its last $2000 write), by the camera the sprite page it
    # sends was laid out with (owner's movie mv3, the zombies and the armour on the ground shaking
    # against the background); the game's builder marking and tagging its pages (dead code under
    # the widescreen's, which tags its own), the NMI's DMA sending the other page while it writes
    # one.
    put('smooth_scroll', FIXED, 0xC20C, 'a5 3d 8d 05 20 a5 3e 8d 05 20 a5 38 8d 00 20',
        jsr(sym['wide_scroll']) + jmp(place(FIXED, 0xC20C, 15) + 15) + bytes([0xEA] * 9))
    put('smooth_scroll', FIXED, 0xC267, 'a5 38 09 80 85 38 8d 00 20',
        jsr(sym['wide_nmi_end']) + bytes([0xEA] * 6))
    put('smooth_scroll', 4, 0x803C, 'a9 80 85 29', jsr(sym['wide_tag_game']) + bytes([0xEA]))
    put('smooth_scroll', 4, 0x8069, 'a5 26 29 fc aa', jsr(sym['wide_tag_fill']) + bytes([0xEA] * 2))
    put('smooth_scroll', FIXED, 0xC10D, '8d 14 40', jsr(sym['wide_dma']))
    put('smooth_scroll', 4, 0x8089, 'ad f0 04', jsr(sym['wide_tag_copy']))
    # Invincible (a component of its own, no code): where Arthur is hit, back at once (the
    # touch of an enemy or a shot, $F5E3: "touched" to the caller, Arthur not flagged). Bank 4
    # $B795 and $B905 set bit 4 of $04F0 too, but that is Arthur standing on a moving platform
    # (the lift, type $0C, and the rafts, types $0D/$0E): they were hooked here once and Arthur
    # fell through every platform with the option on (owner's movie mv1, stage 1's raft).
    put('invincible', FIXED, 0xF5E8, 'ad f0 04 09 01 8d f0 04', bytes([0x38, 0x60]))
    return out


# The game's code the hack's code repeats or relies on, by group: (bank, address, length),
# checked by Zaxnes to be the reference ROM's bytes. Core: the sprite builder the hack's repeats
# (bank 4 $8003-$81EA: its list, its lay-out, the swap it calls, the copy to page 3) and the end
# of $F181 the screen x comes from. Enemies: the test $F0A3 ends, the object loop around its
# hook, the stage list's reading ($D596-$D5CA) and its usual maker ($D6C9-$D6ED), the flyers'
# generator around its hook.
CHECKS = {
    'core': [(4, 0x8003, 0x80), (4, 0x8083, 0x80), (4, 0x8103, 0x80), (4, 0x8183, 0x68),
             (FIXED, 0xF181, 0x1C), (FIXED, 0xFA2E, 0x1E)],
    'enemies': [(FIXED, 0xF0A3, 0x0D), (4, 0x9CC8, 0x16), (4, 0x9CE1, 0x0C),
                (FIXED, 0xD596, 0x35), (FIXED, 0xD6C9, 0x25), (2, 0x86B6, 0x33),
                (2, 0x86FA, 0x1E), (FIXED, 0xDA1D, 0x0B)],
}


def tool(name):
    return [name] if shutil.which(name) else ['wsl', '-e', name]


def wsl_path(path):
    if shutil.which('ca65'):
        return path
    drive, rest = os.path.splitdrive(os.path.abspath(path))
    return '/mnt/' + drive[0].lower() + rest.replace('\\', '/')


def assemble(defines=None):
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
    flags = [flag for symbol, value in (defines or {}).items()
             for flag in ('-D', f'{symbol}=${value:04X}')]
    subprocess.run(tool('ca65') + ['-g'] + flags
                   + [wsl_path(os.path.join(ROOT, 'src', 'wide.s')), '-o', wsl_path(obj)],
                   check=True)
    subprocess.run(tool('ld65') + ['-C', wsl_path(cfg), '-o', wsl_path(binary), '-Ln',
                                   wsl_path(labels), wsl_path(obj)], check=True)
    sym = {}
    for line in open(labels):
        parts = line.split()
        if len(parts) >= 3 and parts[0] == 'al':
            sym[parts[2].lstrip('.')] = int(parts[1], 16)
    return open(binary, 'rb').read(), sym


def finder(data, crc):
    """The build's address of a USA place (bank, address, length): the given one (MOVES), else
    the only place of that bank where the USA's bytes around it are."""
    reference = None
    if crc != SOURCE_CRC:
        reference = open(os.environ['GNG_USA_ROM'], 'rb').read() if 'GNG_USA_ROM' in os.environ else None

    def place(bank, address, length=3):
        if crc == SOURCE_CRC:
            return address
        moved = MOVES.get(crc, {}).get((bank, address))
        if moved is not None:
            return moved
        assert reference is not None, 'GNG_USA_ROM: the USA ROM, to find the places in this build'
        usa = reference[16 if reference[:4] == b'NES\x1a' else 0:]
        base = 0xC000 if bank == FIXED else 0x8000
        mine = data[bank * BANK_SIZE:(bank + 1) * BANK_SIZE]
        theirs = usa[bank * BANK_SIZE:(bank + 1) * BANK_SIZE]
        offset = address - base
        for before, after in [(8, 8), (4, 8), (0, 8), (0, 4), (6, 0), (0, 0)]:
            start = max(0, offset - before)
            pattern = theirs[start:offset + length + after]
            found = []
            at = mine.find(pattern)
            while at >= 0:
                found.append(at + offset - start)
                at = mine.find(pattern, at + 1)
            if len(found) == 1:
                return base + found[0]
        raise SystemExit(f'bank {bank} ${address:04X}: not found in {NAMES[crc]}')
    return place


def pack(data, out, crc=SOURCE_CRC, ntsc=False):
    tools = os.environ.get('ZAXNES_TOOLS')
    if not tools or not os.path.isfile(os.path.join(tools, 'hackpack.py')):
        sys.exit('ZAXNES_TOOLS: the rust/tools folder of Zaxnes (its hackpack.py) is needed')
    sys.path.insert(0, tools)
    import hackpack
    place = finder(data, crc)
    # The return address of the game's builder's call of its swap (JSR $8089 at $8000), which
    # wide_tag_copy tells from the copy's end falling into it.
    code, sym = assemble({**DEFINES[crc], 'BUILDER_RET': place(4, 0x8000) + 2})
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF
    europe = crc == EUROPE_CRC
    name = NAMES[crc] + (' (NTSC)' if europe and ntsc else '')
    result = hackpack.Pack(f'{name} widescreen', code[:used],
                           region='pal' if europe and not ntsc else 'ntsc', mappers=(2,))
    widescreen = result.component('widescreen')
    groups = {
        'core': widescreen.group('core', label='Base', label_fr='Base'),
        'enemies': widescreen.group('enemies', requires=['core'], label='Enemies in the margins',
                                    label_fr='Ennemis dans les marges'),
    }
    for group, checks in CHECKS.items():
        for bank, address, length in checks:
            groups[group].check(bank, place(bank, address, min(length, 16)), length)
    aids = {
        'invincible': result.component('invincible').group('invincible', label='Invincible',
                                                            label_fr='Invincible'),
        'level_select': result.component('level_select').group(
            'level_select', label='Level select (Select: next stage)',
            label_fr='Sélecteur de niveau (Select : niveau suivant)'),
        'smooth_scroll': result.component('smooth_scroll').group(
            'smooth_scroll', label='Smooth scrolling (from game RAM)',
            label_fr='Défilement lissé (RAM du jeu)'),
    }
    for group, bank, address, original, new in hooks(sym, place):
        target = groups.get(group) or aids[group]
        given = ORIGINALS.get(crc, {}).get((bank, address))
        target.hook(bank, place(bank, address, len(original)),
                    bytes.fromhex(given) if given else original, new)
    # Portable savestates (zax-nes portable_state_tests.rs): a state made with or without the
    # hack goes on the same in the other mode.
    result.states(to_off=True, to_on=True)
    built = result.build(data, PRG_SIZE)
    open(out, 'wb').write(built)
    print(f'{out}: {len(built)} bytes ({used} of code, {sym["wide_end"] - PACK_START} used), '
          f'pack CRC {zlib.crc32(built):08X}')


def main():
    if len(sys.argv) < 4 or sys.argv[2] != '--pack':
        sys.exit(__doc__)
    image = open(sys.argv[1], 'rb').read()
    header = 16 if image[:4] == b'NES\x1a' else 0
    data = image[header:header + PRG_SIZE]
    crc = zlib.crc32(data)
    assert crc in NAMES, "not Ghosts'n Goblins (USA), Ghost'n Goblins (Europe) or Makaimura (Japan)"
    pack(data, sys.argv[3], crc, '--ntsc' in sys.argv[4:])


if __name__ == '__main__':
    main()
```
