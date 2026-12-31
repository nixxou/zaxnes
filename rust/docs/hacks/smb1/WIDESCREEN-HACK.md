# Super Mario Bros. (World): the widescreen hack

This document describes completely the modification of *Super Mario Bros. (World)* that Zaxnes
ships as a built-in patch for the game's **advanced** widescreen mode. The appendices hold the new
code and the build script, which writes every hook after checking the bytes it replaces: with them
the ROM can be rebuilt identically.

The background of the margins is not the hack's work: Zaxnes' Super Mario Bros. margin decoder
lays the area out by running the game's own area parser in a sandbox (see
[`../../WIDESCREEN-EXTENSION.md`](../../WIDESCREEN-EXTENSION.md), section 4). In the **simple**
mode the ROM is not patched at all and the decoder alone widens the game; the advanced mode adds
this patch: the enemies, platforms and firebars of the margins.

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Super Mario Bros. (World)*, NROM, 32 KiB PRG, 8 KiB CHR |
| Source data (iNES header excluded) | CRC-32 `D445F698` |
| Target data | CRC-32 `666302BB` (the hack's version in savestate headers; `tools/build.py` prints it), 56 KiB: the game's 32 KiB of PRG, a 16 KiB PRG bank added, the 8 KiB of CHR |
| Changes | hooks in the game's PRG (same size as what they replace); the new code in the added bank |
| Patch | `smb1-world-widescreen.bps` (built by `tools/build.py`, kept in the private sources repository, not published), made against the data without header; the CHR-ROM, moved after the new bank, is copied from the player's ROM (BPS SourceCopy), so the patch carries only the hack's bytes |
| Zaxnes declaration | `builtin_patches.rs`: `advanced: true` (applied only in the advanced mode), `boot_window: Some((0x82, 0x00))`, `idle_loop: Some((0x8057, 0x8059))` |

The game has no room left for the code that would unlock the extension. Zaxnes therefore opens
it at power-on and reset for this patch (the boot window): unlocked, the PRG window showing the
added bank (bank 2, page 0) at `$5800-$5FFF`, and on to `$7FFF` (`$5007` bit 4; the game has no
PRG-RAM there). NROM maps the first 32 KiB at `$8000-$FFFF` as before, so the game runs as it was;
its hooks call the new code in the window. The data grows by one PRG bank; Zaxnes raises the
PRG bank count of the player's header accordingly when it applies the patch.

---

**Hack pack.** Zaxnes ships this hack as hack packs (`tools/build.py <rom> --pack <out.zxpk>`,
with `ZAXNES_TOOLS` set to Zaxnes' `rust/tools`; `docs/HACK-PACKS.md`, `WIDESCREEN-EXTENSION.md`
7.1), one per build whose code moved, both from this source: `smb1-world-widescreen.zxpk` (the
PlayChoice-10 ROM's data is the World's) and `smb1-europe-widescreen.zxpk` (`-D EUROPE`: most of
its code from `$C905` on 6 to 8 bytes later, `OffscreenBoundsCheck` and `MoveSmallPlatform` 56
bytes earlier, the same RAM; PAL), with `smb1-europe-ntsc-widescreen.zxpk`, the same for the ROMs
of the European code whose header says NTSC (`--ntsc`). The European places of the hooks, of
the checked code and of the game's routines were found by signature from the World's (the bytes
around them, the ROM operands left out), `EUROPE_PLACES` and the `.ifdef EUROPE` block of
`wide.s`; Europe's `ProcBowserFlame` moves faster (PAL). The packs are format 2, written by Zaxnes'
shared builder (`hackpack.py`): NROM, CNROM and MMC3 (ROM hacks of the same code on those), each
hook a 16 KiB bank and a CPU address with the game's bytes it replaces, checked and applied by
Zaxnes; the ROM keeps its size (no bank added, nothing moved or copied). `src/wide.s` is assembled
with `-D PACK` for `$2000`: the zone fantôme, which Zaxnes shows to instruction fetches only from
power-on, the extension unlocked. The World's pack is a widescreen fantôme (lot WIDE-PARITY): the
zone holds 8 KiB of code and the extension's registers and RAM stay at `$5000`-`$5FFF` (NROM, CNROM
and MMC3 leave them alone), no window. The game's data reads at `$2000`-`$3FFF` reach
the PPU, so the code reads no data of its own: the reserved kinds, the second page's groups and the
worlds with an entrance area are tests (`wide_reserved`, `wide_entry_oam`, `wide_next_level`). The
NMI's start is left alone: the settings are made from its call of `UpdateTopScore` (`$80ED`),
past its video work. The widescreen is in three groups: "core" (Base: the enemies' sprites, the
platforms and the firebars in the margins), "enemies" (Enemies in the margins, needing it: the
reserve and the previews) and "level select" (needing it: the title screen's selector), with
checks of the game's code the hack relies on: `UpdateTopScore`, `GetXOffscreenBits` and where the
firebar hook's branches go; the routines a reserve entry and a preview run through and where
`wide_reserve` goes on (`ProcFireball_Bubble`); where `wide_next_level` goes on (`NullJoypad`).
The option "Invincible" is a component of its own (`LDA #$02` in place of `LDA InjuryTimer`),
applied with or without the advanced mode. The second page's last four sprites, which no group
uses, are hidden each frame (the extension's RAM starts at 0: they would show tile 0 at the
screen's top left). Over a pool of 100 ROMs of the game (the `[!]` dumps, the PlayChoice-10 and
FDS conversion, the French translations, one version of each of the 100 hacks romhacking.net
lists as the most downloaded that the set holds), 69 take a whole pack and 10 more the core; the
others are ROM hacks that move the game's code (a larger PRG on MMC1 or MMC3, a translation 512
bytes later). The BPS patch described here is kept to compare.

## 2. What the game does, and what changes

The game runs everything in its NMI; its main loop is `JMP $8057` (the yield's idle loop).
Enemy slots 0-4 (5 is the special one: power-ups, Bowser's flame...), each variable an array
indexed by the slot: `Enemy_Flag $0F`, `Enemy_ID $16`, `Enemy_State $1E`, `Enemy_MovingDir $46`,
`Enemy_X_Speed $58`, `Enemy_PageLoc $6E`, `Enemy_X_Position $87`, `Enemy_Y_Speed $A0`,
`Enemy_Y_HighPos $B6`, `Enemy_Y_Position $CF`, ... Screen left edge `ScreenLeft_PageLoc $071A` /
`ScreenLeft_X_Pos $071C`, right edge `$071B` / `$071D`. Every relative coordinate the game uses
(drawing, bounding boxes, collisions) is 8-bit: `x - screen left`.

| Part | The game | The hack |
|---|---|---|
| NMI (`$8082`) | | the extension's settings each frame: `$5003 = min($5002, 248)`, extents 0 (the decoder draws the background), `$5007 = $16` (sprites free of the extents, second sprite page, window to `$7FFF`), `$5006` = 255 with the option "No slowdown" else 0 |
| an enemy's sprites (`SprObjectOffscrChk`, `$EB64`) | hides the sprite columns of an enemy off the screen | within the wide view (`-M-16 <= x < 256+M`, x the enemy's 16-bit screen x): its six sprites get their high byte (left column the enemy's x, right column 8 pixels on) and only its vertical offscreen bits apply |
| an enemy too far (`OffscreenBoundsCheck`, `TooFar`, `$D6D2`) | erases an enemy 72 pixels past an edge | an enemy of a reserved kind within the wide view goes to the **reserve** instead (then erased as the game does, its slot freed at the same moment); a reserve entry stays, or is erased past the view |
| the reserve (start of `GameEngine`, `$AEFE`) | | each entry runs once a frame, before the game's enemies, in a free slot (or slot 4 borrowed, its enemy set aside meanwhile): the game's own frame of its kind minus its collisions with Mario and the other enemies (see below); its six sprites are copied to the second sprite page with their high bytes and hidden in the first; back within the game's range in a free slot, it stays there |
| previews (after the reserve) | creates an enemy of its list when the screen's right edge comes 48 pixels near, if a slot is free | the list is read ahead, unconsumed: each enemy of a reserved kind not yet created, within the wide view, is drawn still (the game's drawing routine in a free or borrowed slot) in the second page |
| large platforms (`DrawLargePlatform`, `$E60A`) | hides each sprite off the screen (`GetXOffscreenBits`) | within the wide view: the six sprites get their high byte (8 pixels apart), none hidden |
| small platforms (`DrawSmallPlatform`, `$EDB3`) | hides the columns off the screen | within the wide view: high bytes (three columns, two rows), horizontal bits left out |
| firebars (`ProcFirebar` `$CD3F`, centre `$CD85`, parts `$CDD4`, `FirebarCollision` `$CE0D`) | skips a firebar off the screen; a part's x is the centre's 8-bit x plus its offset, hidden when that wrapped; each part checked against Mario | drawn when the centre is within 96 pixels of the view; each part's high byte from the centre's 16-bit x plus the signed offset, shown within the view; a part off the screen does not touch Mario |
| level select (`$826C`, `$829C`) | the hidden world select (B on the title screen once the game is beaten) | with the option on: B goes through every level, 1-1 to 8-4, shown at `$2073` ("w-l"); the second quest is not turned on |
| injury (`InjurePlayer`, `$D92C`) | | with the option "Invincible": as if the injury timer ran; falls and the timer still kill |

**Reserved kinds** (`wide_reserved_kinds`): Koopas `$00` `$03`, Buzzy Beetle `$02`, Hammer Bro
`$05`, Goomba `$06`, Bloober `$07`, Bullet Bill `$08`, Cheep Cheeps `$0A` `$0B`, Podoboo `$0C`,
Piranha Plant `$0D`, Paratroopas `$0E` `$0F` `$10`, Spiny `$12`, short firebars `$1B`-`$1E`, large
platforms `$25`-`$2A`, small platforms `$2B` `$2C`. Not: Lakitu (`$11`: the game sends him again
once erased), the balance (`$24`: two linked slots), long firebars (`$1F`-`$22`: a second slot for
their sprites), Bowser and the other special objects. Those keep the game's limits (72 pixels).

**Collisions.** The game's bounding boxes and collisions use 8-bit screen x: an object 100 pixels
left of the screen would collide at x 156. The reserve's runs therefore leave out
`EnemiesCollision` and `PlayerEnemyCollision` (normal enemies: `RunNormalEnemies` minus those) and
the platforms' collision with Mario (`RunLargePlatform` / `RunSmallPlatform` minus their bounding
box and collision); a firebar's parts off the screen are skipped by `FirebarCollision`.

**What an entry keeps** (`EACH_FIELD`, 23 arrays per slot): `$0F`, `$16`, `$1E`, `$46`, `$58`,
`$6E`, `$87`, `$A0`, `$B6`, `$CF`, `Enemy_SprAttrib $03C5`, `Enemy_X_MoveForce $0401`,
`Enemy_YMF_Dummy $0417`, `Enemy_Y_MoveForce $0434`, `Enemy_CollisionBits $0491`,
`Enemy_BoundBoxCtrl $049A`, `EnemyFrameTimer $078A`, `EnemyIntervalTimer $0796`,
`ShellChainCounter $0125`, `HammerBroJumpTimer $3C`, `HammerThrowingTimer $03A2`,
`FirebarSpinDirection $34`, `FirebarSpinSpeed $0388` (the kinds' other variables are aliases of
these). The game counts down its slots' timers in the NMI; the reserve counts its entries' the
same way (frame timers every frame, interval timers when `IntervalTimerControl $077F` was just
reloaded to `$14`), none while `TimerControl $0747` is set. The reserve belongs to one area
(`AreaData $E7/$E8`) and goes forward with the screen: another area or the screen going back
(Mario restarting, a castle loop) empties it.

**Previews.** The list (`EnemyData $E9`, offset `EnemyDataOffset $0739`, page
`EnemyObjectPageLoc $073A`, page select `$073B`) is read as `ProcessEnemyData` reads it: 2-byte
records, the first byte the column (high nibble) and row (low nibble; `$0F` a page control, `$0E`
an area pointer of 3 bytes, skipped), the second the next-page bit (7), the hard mode bit (6,
skipped unless `SecondaryHardMode $06CC`) and the kind (a Goomba is a Buzzy Beetle in primary hard
mode, `$076A`). Records left of the screen's right edge are skipped as the game does; reading stops
past the wide view, or after 16 records. A single enemy shows at its column, y = row x 16 (+ 8
for kinds below `$15`, as `CheckpointEnemyID` adds); a group (`$37`-`$3E`: Goombas or Koopas, 2 or
3, low or high) shows 48 pixels before its record, 24 pixels apart (the game creates it at the
screen's right edge when its record comes 48 pixels near; the real ones may land up to 15 pixels
off). A preview is drawn facing left, state 0 (1 for a red Koopa).

**The second sprite page** (`$5300`, high bytes at `$5400 + 4n`) holds ten groups of six sprites:
0-5 the reserve's entries, 6-9 the previews; unused groups are hidden (y `$F8`).

## 3. Variables (extension RAM)

`WV_M $5200` margin, `WV_T0 $5201` / `WV_T1 $5202` an object's 16-bit screen x, `WV_ENTRY $5203`,
`WV_SLOT $5204`, `WV_BORROW $5205`, `WV_RUNNING $5206`, `WV_FAR $5207`, `WV_SHOWN $5208`,
`WV_COUNT $520B`, `WV_AREA $520C` (2), `WV_SCREEN $520E` (2), `WV_SAVE $5210` (23, a borrowed
slot's enemy), `WV_T2 $5227`, `WV_HI6 $5228` (6, the high bytes of the object drawn last),
`WV_T3 $522E`, `WV_FB_OFF $522F`, `WV_LEVEL $5230`, the previews' `WV_P_* $5231-$523F`, the reserve
`RES $5240` (field f of entry e at `$5240 + 6 f + e`, 23 fields), `WV_ON $52CA` (option bit 4 for the frame), the second sprite page
`$5300-$54FF`. The code is at `$5800`-`$7FFF` (the window).

## 4. Hooks

Each is checked against the bytes it replaces; NOP (`$EA`) fill to the original length.

| Address | Replaces | With |
|---|---|---|
| `$8082` | `LDA $0778` (NMI) | `JSR wide_nmi` |
| `$EB64` | `LDX $08 / LDA $03D1` | `JSR wide_enemy_sprites` |
| `$D6D2` | `JSR EraseEnemyObject` (`TooFar`) | `JSR wide_too_far` |
| `$AEFE` | `JSR ProcFireball_Bubble` (start of `GameEngine`) | `JSR wide_reserve` |
| `$826C` | `LDX WorldSelectEnableFlag` | `JSR wide_select_on` |
| `$829C` | `LDX WorldSelectNumber` | `JMP wide_next_level` |
| `$D92C` | `LDA InjuryTimer` | `JSR wide_injury` |
| `$E60A` | `JSR GetXOffscreenBits` (in `DrawLargePlatform`) | `JSR wide_large_platform_bits` |
| `$EDB3` | `LDA $03D1` (in `DrawSmallPlatform`) | `JSR wide_small_platform_bits` |
| `$CD3F` | `LDA $03D1` (in `ProcFirebar`) | `JSR wide_firebar_bits` |
| `$CD85` | `LDA #$01 / STA $00` (the firebar's centre) | `JSR wide_firebar_center / NOP` |
| `$CDD4` | the 26 bytes of the part's distance test (`CMP Enemy_Rel_XPos` ... `BNE SetVFbr`) | `JSR wide_firebar_ball / BCC $CDEE / LDA #$F8 / BNE $CE03` |
| `$CE0D` | `LDA StarInvincibleTimer` (`FirebarCollision`) | `JSR wide_firebar_hurts` |
| `$C208` | `STA Enemy_ID,x / LDA #$01 / STA Enemy_Flag,x / JSR InitEnemyObject` (`ProcessEnemyData`, a single enemy) | `JSR wide_create` (a record created ahead takes the reserve's enemy, or nothing) |
| `$E41B` | `LDA ($06),y / STA $03` (`BlockBufferCollision`) | `JSR wide_terrain` (an enemy's terrain past the game's 32 columns, from the host) |
| `$C71B` | `LDY #$00 / SEC / SBC #$37` (`HandleGroupEnemies`) | `JSR wide_group` (a group created ahead is consumed without enemies) |
| `$C5D8` | `STA Enemy_Y_Position,x` ... `STA Enemy_PageLoc,x` (`PutAtRightExtent`, 17 bytes) | `JSR wide_right_extent` (option `margin_edge_spawns`, bit 8 at `$501D`: the water generator's Cheep Cheeps, a frenzy's Bullet Bills and Bowser's flames and Lakitu coming back made 32 pixels past the wide view's right edge, the margin when wider; Lakitu stays in his game slot within the wide view, the game looking for him in its slots) |
| `$D26B` | `LDA Enemy_OffscreenBits` (`ProcBowserFlame`) | `JSR wide_flame_bits` (the flame's three sprites shown in the margins; the reserve keeps a flame, run by `ProcBowserFlame`, no collision off the screen) |
| `$B6E1` | `LDA FBall_OffscreenBits / AND #$CC / BNE EraseFB / JSR FireballEnemyCollision / JMP DrawFireball` (`FireballObjCore`) | `JMP wide_fireball` (a fireball kept and drawn within the wide view, the game's 8-bit test only on the screen) |
| `$B6F6` | `JMP DrawExplosion_Fireball` | `JMP wide_fb_explosion` (its four sprites in the margins) |
| `$8144` | `LDA GamePauseStatus` (after `Sprite0Clr`) | `JSR wide_pause_highs` (paused: the sprites' x high bytes of the last frame drawn written again) |
| `$C55C` | `LDA #$DF / STA BowserFireBreathTimer / STA Enemy_MovingDir,x` (`InitBowser`) | `JSR wide_bowser_init` (Bowser facing left at once with the margins on) |
| `$B14C` | `JSR ScrollHandler` (`PlayerCtrlRoutine`) | `JSR wide_smooth` (aid `smooth_scroll`: the camera of the next picture reported, `$57F0`-`$57F3`) |
| `$C6A1` | `LDA AreaType / BNE DoBulletBills` (`BulletBillCheepCheep`) | `JSR wide_frenzy` (option `margin_edge_spawns`: the water generator waits while 3 of its Cheep Cheeps would hold the game's slots 0-2, those of the reserve past the screen's right edge counted) |

Routines of the game the hack calls: `EraseEnemyObject $C998`, `GetEnemyOffscreenBits $F1AF`,
`RelativeEnemyPosition $F152`, `EnemyGfxHandler $E87D`, `GetEnemyBoundBox $E243`,
`EnemyToBGCollisionDet $DFC1`, `EnemyMovementSubs $C905`, `OffscreenBoundsCheck $D67A`,
`ProcFireball_Bubble $B624`, `GetXOffscreenBits $F1F6`, `LargePlatformSubroutines $C982`,
`DrawLargePlatform $E5C8`, `DrawSmallPlatform $ED66`, `MoveSmallPlatform $D655`,
`ProcFirebar $CD3C`; and the title screen's `NullJoypad $82BB`.

## 5. Options

Zaxnes writes their bits at `$500A` (bits 0-7) and `$501D` (bits 8-15) every frame (the game's hacks screen, "Advanced mode" on).

| Bit | Key | Label | Default | Effect |
|---|---|---|---|---|
| 0 | `level_select` | Level select (B on the title screen) / Sélecteur de niveau | off | a testing aid: B goes through the 32 levels (level 2 of worlds 1, 2, 4 and 7 starts past its entrance area) |
| 1 | `invincible` | Invincible | off | a testing aid: no injury; falls and the timer still kill |
| 2 | `no_slowdown` | No slowdown / Sans ralentissements | on | `$5006 = 255`: no lag frame; with Zaxnes' yield (`idle_loop`), a frame that does not need it costs nothing more |
| 3 | `smooth_scroll` | Smooth scrolling (from game RAM) / Défilement lissé (RAM du jeu) | off | an aid of its own (with or without the widescreen): after the game's `ScrollHandler`, the screen's left edge is reported to Zaxnes as the camera of the next picture, with Mario's x fraction (`SprObject_X_MoveForce`, `$0400`) when the screen moved as far as he did, else none; Zaxnes slides the playfield. Other modes (pipes, the walk at the end of a level, the title) are not smoothed |
| 4 | `margin_enemies` | Enemies in the margins / Ennemis dans les marges | on | the reserve, the previews, the platforms and the firebars in the margins (Kirby's key and bit). Off: every hook runs the game's own code (sprites hidden off the screen, enemies erased 72 pixels past an edge, the firebars' own distance test), the reserve and the previews are emptied and their sprites hidden; only the decoder's background fills the margins. Read once a frame (`WV_ON $52CA`), it can change during play: the reserve starts again from the screen when it comes back on |
| 5 | `margin_freeze` | Enemies asleep in the margins / Ennemis figés dans les marges | **off** (the common default) | on: the previews as before (the list's enemies shown still until the game creates them). Off (Kirby's default): a single enemy of the area's list (a kind the reserve keeps among `$00`-`$14`, not the Spiny) entering the right margin is created ahead in a free entry of the reserve, as the game creates it (`InitEnemyObject` in a free or borrowed slot), and plays there; a memo of 10 places (`$52D0`-`$52ED`) notes its record. The game's own creation of that record (`$C208`) takes the reserve's enemy as it is, or creates nothing when it died or already took a slot by itself. A group (2 or 3 Goombas or Koopas, `$37`-`$3E`) is created ahead whole, each enemy in an entry where the game puts it (from the screen's right edge, 24 pixels apart), when the memo has a place and the reserve an entry for each; the game's creation of the group (`$C71B`) is then consumed without enemies, which take the game's slots on their own once within its range. The short firebars (`$1B`-`$1E`) are created ahead too: they turn in the reserve and the game takes them at their angle (a reserve entry is kept up to 16 pixels past the wide view's right edge, for the 4 pixels a firebar's initialisation adds). Long firebars (`$1F`-`$22`, two of the game's slots) are made ahead in the game's own slots when four are free at least, the memo consuming their record, and kept there within the wide view. Platforms stay previews |
| 6 | `margin_freeze_tint` | Asleep enemies in grey / Ennemis figés en gris | **off** (the common default) | the enemies shown still in the right margin (the previews) drawn in grey: their sprites of the second page flagged (`$5401 + 4n` bit 0, `WV_TINT`) |
| 7 | `mario_attacks_4_3` | Mario's attacks limited to 4:3 / Attaques de Mario limitées au 4:3 | **off** (the common default) | on: a kicked shell hits the enemies within the game's own collisions only, as the original. Off (Kirby's default): during the bumps' pass (`wide_bump`), a kicked shell (state `$06` and over, d7) meeting an enemy the game leaves out puts both in slots (free ones, else slots 4 and 3 borrowed and given back) and calls the game's `ProcEnemyCollisions` (`$DAB4`) on them: the enemy is defeated as the game defeats it, with its points (`SetupFloateyNumber`, the shell's chain). Mario's fireballs go on within the wide view (their vertical offscreen bits only), drawn there with their explosion; off the screen the game's 8-bit test is left out, and a pass every other frame (`wide_fireballs`) tests each flying fireball in 16 bits against the enemies the game leaves out (the reserve's, those partly off the screen; all of them for a fireball off the screen), the kinds `FireballEnemyCollision` tests, a hit running the game's `HandleEnemyFBallCol` with the enemy in a slot. On: fireballs and shells as the original |
| 8 | `margin_edge_spawns` | Enemy generators pushed to the widescreen edge / Générateurs d'ennemis repoussés au bord de l'écran élargi | on | a widescreen option, read at `$501D` bit 0 (the eight bits of `$500A` all taken), and a common one (its default set for every widescreen hack in the Widescreen page): the hooks `$C5D8` and `$C6A1` belong to the enemies of the margins and their code chooses; on, the objects the game makes at its screen's edge (the water generator's Cheep Cheeps, a frenzy's Bullet Bills, Bowser's flames, Lakitu coming back) made at the wide view's edge, the generator's Cheep Cheeps 3 at most with those the reserve holds. Off: the game's place, 32 pixels past the 4:3 edge, inside the margin (the original rhythm) |

## 6. Building

Requirements: cc65 (ca65, ld65; run through WSL when not on the PATH), Python 3, the source ROM.

```
python -I tools/build.py "Super Mario Bros. (World).nes" build/smb1wide.bps
python -I tools/make_doc.py <zaxnes_zxpksources>/docs/hacks/smb1/WIDESCREEN-HACK.md
```

`build.py` assembles `src/wide.s` for `$5800` (a 16 KiB bank, `$FF` fill), writes the hooks into the
game's PRG (checked), the target data (PRG, the bank, CHR), `build/smb1wide.nes` (header with 3 PRG
banks) and the BPS patch (`make_bps.py`: SourceRead, SourceCopy for the moved CHR, TargetRead,
TargetCopy for runs of one value). `WIDE_SKIP=<hex addresses>` leaves hooks out, for testing.

## 7. Limits

* The terrain of the margins: the game keeps 32 columns of 16 pixels of terrain (some 100 pixels
  past the screen's right edge, 512 behind). An enemy's lookups past them (`wide_terrain`) take the
  area's terrain from Zaxnes through the extension's terrain port (`$500D`-`$501C`, its margin
  decoder parsing the area with the game's own parser): the terrain as the area builds it, so a
  brick Mario broke far behind (with a margin over some 144 pixels) is whole there for an enemy.
  Zaxnes stores the scenery (a metatile under `BlockBuffLowBounds` of its sub-palette) as 0, as the
  game does.
* The reserve holds 10 entries (`RES $5500`, the whole second sprite page); a preview takes the group of an entry left free that frame (the second page's 64 sprites); past that, an
  enemy is erased as the game does and a preview is not shown.
* A reserve entry coming back within the game's range while the five slots are taken stays in the
  reserve: it does not touch Mario (rare).
* Bumps in the margins (`wide_bump`): every other frame, as the game's `EnemiesCollision` (not in
  water areas), the enemies the game leaves out of its collisions (the reserve's, and its own
  partly off the screen, `EnemyOffscrBitsMasked`) are gathered with their 16-bit boxes (the game's
  `BoundBoxCtrlData`, `$E1FD`, worked out once a pass), each pair with one of them at least is
  tested in 16 bits, and two that touch while closing in turn round as `EnemyTurnAround` turns
  them (closing in stands for the game's collision bits). Pairs on the screen stay the game's.
* Paused, the game draws nothing: each sprite's x high byte is kept with the game's `FrameCounter` (`$5800`, `$5900`, pack build), and those of the last frame drawn are written again each paused frame (`wide_pause_highs`, `$8144`, in the NMI's free time after `Sprite0Clr`; four tags a frame cleared in turn while playing), or the margins' sprites would come back on the screen. Work done earlier in the NMI delays the status bar's split (lines 32-40 drawn with its scroll).
* Bowser is made facing left with the margins on (`$C55C`, `wide_bowser_init`): the game leaves `$DF` in his direction until `BowserControl` sets `$02`, bit 0 drawing him facing right, his rear on his left, for a few frames (unseen past the screen's edge).
* The game keeps two screens of terrain in its block buffer: an enemy far in the left margin (with a
  very large margin) may meet the wrong terrain.
* Groups' previews may be up to 15 pixels off where the game creates them.
* Two objects of the screen on the same lines can exceed the PPU's eight sprites per line: the game
  flickers as on the console.

### A. `src/wide.s`

```asm
; Super Mario Bros. (World): the widescreen hack (Zaxnes, advanced mode).
;
; This code is a 16 KiB PRG bank added after the game's 32 KiB; the widescreen extension's PRG
; window shows it at $5800-$7FFF ($5007 bit 4), Zaxnes opening it at power-on (the patch's boot
; window: bank 2, page 0). The game reaches it through hooks in its own code (tools/build.py).
; The background of the margins is not the hack's work: Zaxnes' margin decoder draws it.
;
; In a Zaxnes hack pack (-D PACK) the code is assembled for $2000 instead: the zone fantôme, which
; Zaxnes shows to instruction fetches only from power-on, the extension unlocked; the game's data
; reads there still reach the PPU, so the code reads no data of its own (its lists are tests).
; Widescreen fantôme (lot WIDE-PARITY): the zone holds 8 KiB of code, the extension's registers
; and RAM stay at $5000-$5FFF (the World's pack; NROM, CNROM and MMC3 leave $5000-$5FFF alone).
; The settings are made from the NMI's call of
; UpdateTopScore, past its video work, instead of its start. Super Mario Bros. (Europe) (-D EUROPE)
; has most of its code from $C905 on 6 to 8 bytes later, and some 56 bytes earlier.

; ---------------------------------------------------------------------------- ;
; The widescreen extension (see Zaxnes, docs/WIDESCREEN-EXTENSION.md).

.ifdef PACK
EXT             = $5000         ; widescreen fantôme: the zone holds code only (8 KiB), the
                                ; extension's registers and RAM stay at $5000-$5FFF
.else
EXT             = $5000
.endif
WIDE_HOST       = EXT + $002    ; R: the margin the host offers
WIDE_REQ        = EXT + $003    ; W: the margin asked for
WIDE_LEFT       = EXT + $004    ; nametable columns shown left of the screen
WIDE_RIGHT      = EXT + $005    ; and right of it
WIDE_OVERCLOCK  = EXT + $006    ; extra scanlines of CPU time per frame
WIDE_LAYOUT     = EXT + $007    ; bit 1 sprites free of the extents, 2 second page, 4 window to $7FFF
WIDE_OPTIONS    = EXT + $00A    ; R: the options the player turned on
WIDE_OPTIONS_HI = EXT + $01D    ; R: their bits 8-15 (bit 8: edge spawns at the wide view's edge)
WIDE_SPRHI      = EXT + $100    ; + 4 n: high byte of the x of sprite n, for the next OAM DMA
WIDE_TERRAIN_LO = EXT + $00D    ; W: the terrain port's world column (16 pixels wide), low byte
WIDE_TERRAIN_HI = EXT + $00E    ; W: its high byte, which asks the host
WIDE_TERRAIN_OK = EXT + $00F    ; R: 1 when the host knows that column's terrain
WIDE_TERRAIN    = EXT + $010    ; R: its 13 metatiles, from the top (EXT + $010 to EXT + $01C)

MAX_MARGIN      = 248           ; the most the extension shows sprites in

; Extension RAM (EXT + $200 to EXT + $7FF; in the BPS build $5800 up is the window).
WV_M            = EXT + $200    ; margin of this frame
WV_T0           = EXT + $201    ; scratch
WV_T1           = EXT + $202
WV_ENTRY        = EXT + $203    ; the reserve entry at hand
WV_SLOT         = EXT + $204    ; the enemy slot it runs in
WV_BORROW       = EXT + $205    ; non-zero: that slot's own enemy is set aside meanwhile
WV_RUNNING      = EXT + $206    ; non-zero while a reserve entry runs
WV_FAR          = EXT + $207    ; set by the game's off-screen check during a run: 1 kept, 2 erased
WV_SHOWN        = EXT + $208    ; set when the object drawn last shows (WV_HI6)
WV_T4           = EXT + $209    ; scratch
WV_COUNT        = EXT + $20B
WV_T2           = EXT + $227    ; scratch
WV_T3           = EXT + $22E
WV_AREA         = EXT + $20C    ; 2 bytes: the area the reserve belongs to ($E7/$E8)
WV_SCREEN       = EXT + $20E    ; 2 bytes: the screen's left edge last frame (page, x)
WV_SAVE         = EXT + $210    ; the borrowed slot's enemy (FIELDS bytes, to EXT + $226)
RES_COUNT       = 10            ; reserve entries (second page groups 0-9); a preview takes the
                                ; group of an entry left free this frame
RES             = EXT + $500    ; field f of entry e at RES + RES_COUNT f + e (to EXT + $5E5)
WV_PV           = EXT + $5F0    ; + entry: its group holds a preview this frame
RES_FLAG        = RES           ; field 0, Enemy_Flag: 0 = empty
EXTRA_OAM       = EXT + $300    ; the extension's second sprite page: 6 sprites per entry
EXTRA_HIGH      = EXT + $400    ; + 4 n: high byte of the x of its sprite n

; The game.
OBJECT_OFFSET   = $08
ENEMY_FLAG      = $0F           ; + slot
ENEMY_ID        = $16
ENEMY_STATE     = $1E
ENEMY_PAGE      = $6E           ; + slot
ENEMY_X         = $87           ; + slot
ENEMY_SPR_ATTR  = $03C5
ENEMY_FRAME_TIMER = $078A
ENEMY_X_SPEED   = $58
ENEMY_BOX_CTRL  = $049A
ENEMY_MASKED    = $03D8         ; EnemyOffscrBitsMasked: partly off the screen, out of the game's
                                ; enemy-to-enemy collisions
FRAME_COUNTER   = $09
AREA_TYPE       = $074E         ; 0: water
ENEMY_INTERVAL_TIMER = $0796
SHELL_CHAIN     = $0125
ENEMY_REL_X     = $03AE         ; Enemy_Rel_XPos
ENEMY_OFFSCREEN = $03D1         ; Enemy_OffscreenBits: d0-d3 horizontal, d4-d7 vertical
ENEMY_SPR_DATA  = $06E5         ; + slot: OAM offset of the enemy's six sprites
AREA_DATA       = $E7
SCREEN_PAGE     = $071A         ; ScreenLeft_PageLoc
SCREEN_X        = $071C         ; ScreenLeft_X_Pos
TIMER_CONTROL   = $0747
INTERVAL_CONTROL = $077F
MIRROR_PPU_CTRL = $0778
SPRITES         = $0200
ENEMY_SLOTS     = 5             ; slots 0-4; 5 is the special one (power-ups)

WORLD_NUMBER    = $075F
AREA_NUMBER     = $0760         ; the internal area number (level 2 of worlds 1, 2, 4, 7 has an
LEVEL_NUMBER    = $075C         ; entrance area before it)
OFF_WORLD       = $0766         ; the other player's
OFF_AREA        = $0767
OFF_LEVEL       = $0763
VRAM_BUFFER1    = $0300         ; its length, then PPU address, count, tiles, 0
INJURY_TIMER    = $079E
DASH_TILE       = $28

; The patch's options ($500A).
OPT_LEVEL_SELECT = $01          ; the title screen's B selects any level
OPT_INVINCIBLE  = $02           ; a testing aid: Mario is never hurt
OPT_NO_SLOWDOWN = $04           ; nearly a frame more of CPU time: the game never runs late
OPT_MARGINS     = $10           ; the enemies, platforms and firebars in the margins (off: the game's
                                ; own code at every hook, the reserve and the previews emptied)
OPT_ATTACKS_4_3 = $80           ; Mario's attacks kept to the original screen (the shells: the game's
                                ; own collisions only)
OPT_TINT        = $40           ; the asleep enemies (the previews) drawn in grey
OPT_FREEZE      = $20           ; the enemies of the right margin shown still (previews) instead of
                                ; created ahead in the reserve, where they play
NO_SLOWDOWN_LINES = 255

WV_HI6          = EXT + $228    ; 6 bytes: the high byte of the x of each sprite of the object drawn
                                ; last, when WV_SHOWN
WV_FB_OFF       = EXT + $22F    ; the firebar part drawn last is off the screen: no collision
WV_LEVEL        = EXT + $230    ; the level selected on the title screen, 0-31
WV_P_COUNT      = EXT + $231    ; previews drawn this frame
WV_P_OFF        = EXT + $232    ; the list read ahead: offset, page, page select
WV_P_PAGE       = EXT + $233
WV_P_SEL        = EXT + $234
WV_P_LIM        = EXT + $235    ; 2 bytes: the wide view's right edge (x, page)
WV_P_LEFT       = EXT + $237    ; list entries left to read
WV_P_B0         = EXT + $238    ; the record at hand
WV_P_B1         = EXT + $239
WV_P_X          = EXT + $23A    ; its x (page WV_P_PAGE)
WV_P_ID         = EXT + $23B    ; the enemy to show, its y, its place, how many (group)
WV_P_Y          = EXT + $23C
WV_P_EX         = EXT + $23D
WV_P_EPAGE      = EXT + $23E
WV_P_N          = EXT + $23F
WV_ON           = EXT + $2CA    ; OPT_MARGINS of this frame
WV_ACTIVE       = EXT + $2CB    ; non-zero: the margins on and not frozen, enemies created ahead
WV_P_SINGLE     = EXT + $2CC    ; non-zero: the preview at hand is a single enemy's record
WV_NEW          = EXT + $2CD    ; the entry an enemy is created ahead in
WV_NEW_TK       = EXT + $2CE    ; and its place in the memo
WV_COL_LO       = EXT + $2CF    ; the world column an enemy's terrain is looked up at
WV_COL_HI       = EXT + $2EE
WV_EDGE_LO      = EXT + $2EF    ; the column the game builds next (scratch)
WV_P_GROUP      = EXT + $5FA    ; the group a preview is drawn in
; The bumps of the margins (wide_bump): the enemies gathered, one place per enemy, OB_COUNT of them.
OB_MAX          = ENEMY_SLOTS + RES_COUNT
OB_COUNT        = EXT + $61F
OB_SRC          = EXT + $620    ; 0-4 a game slot, 5 up an entry of the reserve (+ 5)
OB_XL           = EXT + $630    ; its 16-bit x
OB_XH           = EXT + $640
OB_Y            = EXT + $650
OB_BOX          = EXT + $660    ; its bounding box control x 4 (the offset in BOX_DATA)
OB_OUT          = EXT + $670    ; non-zero: a pair with it is the hack's (an entry, or an enemy the
                                ; game leaves out of its collisions: partly off the screen)
OB_ST           = EXT + $680    ; its state
OB_SPD          = EXT + $690    ; its horizontal speed
OB_ID           = EXT + $6A0    ; its kind
WV_BI           = EXT + $6B0    ; the pair at hand
WV_BJ           = EXT + $6B1
OB_LL           = EXT + $6C0    ; its box, worked out once a pass: left (16-bit), right, top, bottom
OB_LH           = EXT + $6D0
OB_RL           = EXT + $6E0
OB_RH           = EXT + $6F0
OB_T            = EXT + $700
OB_B            = EXT + $710
WV_SAVE2        = EXT + $720    ; a second borrowed slot's enemy (FIELDS bytes, to EXT + $736)
WV_SLOT_A       = EXT + $740    ; the slots a shell's pair is run in, and how each was had: 0 its
WV_SLOT_B       = EXT + $741    ; own slot, 1 a free one, 2 one borrowed
WV_HOW_A        = EXT + $742
WV_HOW_B        = EXT + $743
WV_HI_KEPT      = EXT + $800    ; + 4 n (pack build): the x high byte last written for sprite n
WV_HI_FRAME     = EXT + $900    ; + 4 n: the game's FrameCounter when it was written
WV_HI_SWEEP     = EXT + $744    ; the next tags the sweep clears
GAME_PAUSE      = $0776         ; GamePauseStatus: d0 paused
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling ($57F0-$57F7)
PLAYER_X_SCROLL = $06FF         ; Player_X_Scroll: how far Mario moved this frame (the scroll's force)
SCROLL_AMOUNT   = $0775         ; ScrollAmount: how far the screen moved this frame
FIREBALL_STATE  = $24           ; + fireball (0-1): 0 none, 1 flying, d7 exploding
FB_X            = $8D
FB_PAGE         = $74
FB_Y            = $D5
FB_BOX_CTRL     = $04A0
FB_SPR_DATA     = $06F1
FB_OFFSCREEN    = $03D2         ; FBall_OffscreenBits: d0-d3 across, d4-d7 down
ALT_SPR_DATA    = $06EC         ; + fireball: its explosion's four sprites
FLOATEY_X       = $0117         ; FloateyNum_X_Pos, + slot
ENEMY_MASKED_OFF = $03D8        ; EnemyOffscrBitsMasked, + slot
WV_FB_T0        = EXT + $745    ; the fireball at hand's x on the screen (16 bits)
WV_FB_T1        = EXT + $746
WV_FB_I         = EXT + $747    ; the fireball the pass tests
WV_FB_LL        = EXT + $748    ; its box: left (16 bits), right, top, bottom
WV_FB_LH        = EXT + $749
WV_FB_RL        = EXT + $74A
WV_FB_RH        = EXT + $74B
WV_FB_T         = EXT + $74C
WV_FB_B         = EXT + $74D
WV_FB_SRC       = EXT + $74E    ; the enemy hit: 0-4 a slot, 5 up an entry (+ 5)
WV_FB_W0        = EXT + $74F    ; scratch of the fireballs' pass (16 bits)
WV_FB_W1        = EXT + $750
WV_TINT         = EXT + $751    ; the flags of the sprites wide_entry_sprites copies (1: grey)
PLAYER_X_FORCE  = $0400         ; SprObject_X_MoveForce (Mario): the fraction of his x (MoveObjectHorizontally)
WV_P_LEFT_N     = EXT + $5FB    ; a group's enemies left to create ahead
; The memo of the records created ahead (TK_COUNT places): the record's offset in the area's enemy
; list, the entry that holds its enemy + 1 (0: no longer in the reserve: dead, or taken by the
; game's slots on its own), the place in use. The game's own creation of a record of the memo
; takes the reserve's enemy, or nothing.
TK_COUNT        = 10
WV_TK_OFF       = EXT + $2D0
WV_TK_ENT       = EXT + $2DA
WV_TK_USED      = EXT + $2E4

SCREEN_RIGHT_PAGE = $071B       ; ScreenRight_PageLoc
SCREEN_RIGHT_X  = $071D         ; ScreenRight_X_Pos
ENEMY_DATA      = $E9           ; the area's enemy list
ENEMY_DATA_OFFSET = $0739
ENEMY_PAGE_LOC  = $073A         ; EnemyObjectPageLoc
ENEMY_PAGE_SEL  = $073B         ; EnemyObjectPageSel
PRIMARY_HARD    = $076A
SECONDARY_HARD  = $06CC
ENEMY_MOVING_DIR = $46          ; + slot: 1 right, 2 left
ENEMY_Y_HIGH    = $B6
ENEMY_Y         = $CF
GOOMBA          = $06
BUZZY_BEETLE    = $02
RED_KOOPA       = $03

FIRST_FIREBAR   = $1B           ; short firebars $1B-$1E; long ones $1F-$22 use a second slot
LAST_SHORT_FIREBAR = $1E
LAST_FIREBAR    = $22
STAR_TIMER      = $079F
FIREBAR_RADIUS  = 96            ; how far a firebar's parts reach from its centre, at most
FIRST_LARGE_PLATFORM = $25      ; $25-$2A (not $24, the balance, two linked slots)
LAST_LARGE_PLATFORM = $2A
FIRST_SMALL_PLATFORM = $2B      ; $2B-$2C
LAST_SMALL_PLATFORM = $2C

; Routines.
NULL_JOYPAD     = $82BB         ; the title screen, after its world selection
UPDATE_TOP_SCORE = $8F97
PROC_FIREBALL_BUBBLE = $B624
SPR_X           = $86           ; SprObject_X_Position, + object
SPR_PAGE        = $6D           ; SprObject_PageLoc, + object
CURRENT_PAGE    = $0725         ; CurrentPageLoc: the column the area parser builds next
CURRENT_COLUMN  = $0726         ; CurrentColumnPos
; The game's routines and tables: Europe's places (found by signature from the World's), then the
; World's.
.ifdef EUROPE
ERASE_ENEMY     = $C99E
GET_OFFSCREEN_BITS = $F1B6
RELATIVE_POSITION = $F159
ENEMY_GFX       = $E884
GET_BOUND_BOX   = $E24B
ENEMY_BG_COLLISION = $DFC9
ENEMY_MOVEMENT  = $C90B
OFFSCREEN_BOUNDS = $D642
GET_X_OFFSCREEN_BITS = $F1FD
LARGE_PLATFORM_SUBS = $C988
DRAW_LARGE_PLATFORM = $E5CF
DRAW_SMALL_PLATFORM = $ED6D
MOVE_SMALL_PLATFORM = $D61D
PROC_FIREBAR    = $CD42
PROC_BOWSER_FLAME = $D1B3     ; its speeds PAL's ($70/$90)
SCROLL_HANDLER  = $AF93
FIREBALL_ENEMY_COLLISION = $D6D9
DRAW_FIREBALL   = $ECE5
DRAW_FB_EXPLOSION = $ED10
HANDLE_FB_HIT   = $D73E
BOX_DATA        = $E205
PROC_ENEMY_COLLISIONS = $DAB6
INIT_ENEMY      = $C22C
BLOCK_X_ADDER   = $E3B8
INC_2B          = $C264
DO_BULLET_BILLS = $C703
.else
ERASE_ENEMY     = $C998
GET_OFFSCREEN_BITS = $F1AF
RELATIVE_POSITION = $F152
ENEMY_GFX       = $E87D
GET_BOUND_BOX   = $E243
ENEMY_BG_COLLISION = $DFC1
ENEMY_MOVEMENT  = $C905
OFFSCREEN_BOUNDS = $D67A
GET_X_OFFSCREEN_BITS = $F1F6
LARGE_PLATFORM_SUBS = $C982     ; LargePlatformSubroutines
DRAW_LARGE_PLATFORM = $E5C8
DRAW_SMALL_PLATFORM = $ED66
MOVE_SMALL_PLATFORM = $D655
PROC_FIREBAR    = $CD3C
PROC_BOWSER_FLAME = $D1EB     ; ProcBowserFlame
SCROLL_HANDLER  = $AF93       ; ScrollHandler
FIREBALL_ENEMY_COLLISION = $D6D9 ; FireballEnemyCollision
DRAW_FIREBALL   = $ECDE         ; DrawFireball
DRAW_FB_EXPLOSION = $ED09       ; DrawExplosion_Fireball
HANDLE_FB_HIT   = $D73E         ; HandleEnemyFBallCol
BOX_DATA        = $E1FD         ; BoundBoxCtrlData: left, top, right, bottom per control
PROC_ENEMY_COLLISIONS = $DAB4         ; ProcEnemyCollisions: X the first enemy, Y and $01 the second
INIT_ENEMY      = $C226         ; InitEnemyObject
BLOCK_X_ADDER   = $E3B0         ; BlockBuffer_X_Adder
INC_2B          = $C25E         ; Inc2B: the record consumed, X = ObjectOffset, RTS
DO_BULLET_BILLS = $C6FD         ; DoBulletBills
.endif

; The enemy variables a reserve entry keeps, per slot (each is an array indexed by the slot).
.macro HIGH_STA offset              ; a sprite's x high byte (Y its OAM offset), kept for the pause
    STA     WIDE_SPRHI+offset,y
.ifdef PACK
    STA     WV_HI_KEPT+offset,y
    PHA
    LDA     FRAME_COUNTER
    STA     WV_HI_FRAME+offset,y
    PLA
.endif
.endmacro

.macro EACH_FIELD m
    m $0F, 0                    ; Enemy_Flag
    m $16, 1                    ; Enemy_ID
    m $1E, 2                    ; Enemy_State
    m $46, 3                    ; Enemy_MovingDir
    m $58, 4                    ; Enemy_X_Speed
    m $6E, 5                    ; Enemy_PageLoc
    m $87, 6                    ; Enemy_X_Position
    m $A0, 7                    ; Enemy_Y_Speed
    m $B6, 8                    ; Enemy_Y_HighPos
    m $CF, 9                    ; Enemy_Y_Position
    m $03C5, 10                 ; Enemy_SprAttrib
    m $0401, 11                 ; Enemy_X_MoveForce
    m $0417, 12                 ; Enemy_YMF_Dummy
    m $0434, 13                 ; Enemy_Y_MoveForce
    m $0491, 14                 ; Enemy_CollisionBits
    m $049A, 15                 ; Enemy_BoundBoxCtrl
    m $078A, 16                 ; EnemyFrameTimer
    m $0796, 17                 ; EnemyIntervalTimer
    m $0125, 18                 ; ShellChainCounter
    m $3C, 19                   ; HammerBroJumpTimer
    m $03A2, 20                 ; HammerThrowingTimer
    m $34, 21                   ; FirebarSpinDirection
    m $0388, 22                 ; FirebarSpinSpeed
.endmacro
FIELDS          = 23
RES_FRAME_TIMER = RES + RES_COUNT * 16
RES_INTERVAL_TIMER = RES + RES_COUNT * 17

.macro TO_ENTRY address, field         ; slot X -> entry Y
    LDA     address,x
    STA     RES + RES_COUNT * field,y
.endmacro
.macro TO_SLOT address, field          ; entry Y -> slot X
    LDA     RES + RES_COUNT * field,y
    STA     address,x
.endmacro
.macro TO_SAVE address, field          ; slot X -> WV_SAVE
    LDA     address,x
    STA     WV_SAVE + field
.endmacro
.macro FROM_SAVE address, field        ; WV_SAVE -> slot X
    LDA     WV_SAVE + field
    STA     address,x
.endmacro
.macro TO_SAVE2 address, field         ; slot X -> WV_SAVE2
    LDA     address,x
    STA     WV_SAVE2 + field
.endmacro
.macro FROM_SAVE2 address, field       ; WV_SAVE2 -> slot X
    LDA     WV_SAVE2 + field
    STA     address,x
.endmacro

.segment "CODE"

; ---------------------------------------------------------------------------- ;
.ifdef PACK
; The NMI's call of UpdateTopScore ($80ED, in place of JSR UpdateTopScore, past the frame's video
; work): the extension's settings, then the game's routine.
wide_frame:
    JSR     wide_settings
    JMP     UPDATE_TOP_SCORE

; The sprites' x high bytes go with each OAM DMA. Paused, the game draws nothing (its OAM stays,
; its FrameCounter too): those written while it drew its last frame (their tag that FrameCounter)
; are written again. Done in the NMI's free time before the status bar's split ($8144, after
; Sprite0Clr, in place of LDA GamePauseStatus); playing, four tags a frame are cleared in turn, so
; that a tag 256 frames old does not come back. (Done before the split, a loop over the 64 delayed
; it: lines 32-40 drawn with the bar's scroll.)
wide_pause_highs:
    LDA     GAME_PAUSE
    LSR
    BCC     @sweep
    LDY     #0
@again:
    LDA     WV_HI_FRAME,y
    CMP     FRAME_COUNTER
    BNE     @next
    LDA     WV_HI_KEPT,y
    STA     WIDE_SPRHI,y
@next:
    INY
    INY
    INY
    INY
    BNE     @again
    LDA     GAME_PAUSE
    RTS
@sweep:
    LDY     WV_HI_SWEEP
    LDA     FRAME_COUNTER
    CLC
    ADC     #$80                        ; a tag no recent frame has
    STA     WV_HI_FRAME,y
    STA     WV_HI_FRAME+4,y
    STA     WV_HI_FRAME+8,y
    STA     WV_HI_FRAME+12,y
    TYA
    CLC
    ADC     #16
    STA     WV_HI_SWEEP
    LDA     GAME_PAUSE
    RTS
.else
; NMI ($8082, in place of LDA Mirror_PPU_CTRL_REG1): the extension's settings for the frame.
wide_nmi:
    JSR     wide_settings
    LDA     MIRROR_PPU_CTRL
    RTS
.endif

; The extension's settings: the margin, the extents, the layout and the overclock.
wide_settings:
    LDA     WIDE_HOST
    CMP     #MAX_MARGIN
    BCC     @margin
    LDA     #MAX_MARGIN
@margin:
    STA     WV_M
    STA     WIDE_REQ
    LDA     #$00                        ; no nametable columns: the decoder draws the background
    STA     WIDE_LEFT
    STA     WIDE_RIGHT
.ifdef PACK
    LDA     #$06                        ; sprites free of those extents, second sprite page
.else
    LDA     #$16                        ; the same, and the window on over $6000-$7FFF
.endif
    STA     WIDE_LAYOUT
    LDA     WIDE_OPTIONS                ; no slowdown (option bit 2)
    AND     #OPT_NO_SLOWDOWN
    BEQ     @overclock
    LDA     #NO_SLOWDOWN_LINES
@overclock:
    STA     WIDE_OVERCLOCK
    LDA     WIDE_OPTIONS                ; the enemies in the margins (option bit 4), for the frame
    AND     #OPT_MARGINS
    STA     WV_ON
    LDA     WIDE_OPTIONS                ; created ahead: the margins on, not frozen (bit 5)
    AND     #OPT_MARGINS | OPT_FREEZE
    CMP     #OPT_MARGINS
    BEQ     @active
    LDA     #0
    BEQ     @set_active
@active:
    LDA     #1
@set_active:
    STA     WV_ACTIVE
    LDA     #$F8                        ; the second page's last 4 sprites, past the 10 groups,
    STA     EXTRA_OAM + 240             ; hidden (the extension's RAM starts at 0: each would
    STA     EXTRA_OAM + 244             ; show tile 0 at the screen's top left)
    STA     EXTRA_OAM + 248
    STA     EXTRA_OAM + 252
    RTS

; ---------------------------------------------------------------------------- ;
; Where enemy X is on the screen, 16-bit, into WV_T0 (low) and WV_T1 (high); C set when some of it
; (16 pixels wide) is within the margins or the screen: -M-16 <= x < 256+M.
wide_in_view:
    SEC
    LDA     ENEMY_X,x
    SBC     SCREEN_X
    STA     WV_T0
    LDA     ENEMY_PAGE,x
    SBC     SCREEN_PAGE
    STA     WV_T1
    BEQ     @in                         ; on the screen
    CMP     #$01
    BEQ     @right
    CMP     #$FF
    BNE     @out
    LDA     WV_T0                       ; left: x + 16 + M >= 0
    CLC
    ADC     #16
    BCS     @in
    ADC     WV_M
    RTS                                 ; C: within
@right:
    LDA     WV_T0                       ; 256 .. 256+M-1
    CMP     WV_M
    BCS     @out
@in:
    SEC
    RTS
@out:
    CLC
    RTS

; As wide_in_view, with 16 pixels past the wide view's right edge: a reserve entry made at the
; edge and moved on by its initialisation (a firebar's 4 pixels) is kept.
wide_in_reach:
    JSR     wide_in_view
    BCS     @in
    LDA     WV_T1
    CMP     #$01
    BNE     @out
    LDA     WV_T0
    SEC
    SBC     #16
    BCC     @in
    CMP     WV_M
    BCS     @out
@in:
    SEC
    RTS
@out:
    CLC
    RTS

; C set when the reserve keeps an enemy of kind A that the game finds too far: its kinds, and
; Bowser's flame ($15, made at the right edge, not a kind of the area's list: no preview).
BOWSER_FLAME    = $15
LAKITU          = $11
wide_kept:
    CMP     #BOWSER_FLAME
    BNE     @kinds
    SEC
    RTS
@kinds:
    JMP     wide_reserved

; Bowser's flame's sprites (ProcBowserFlame, $D26B, in place of LDA Enemy_OffscreenBits; X the
; slot, Y its OAM offset): its three sprites, 8 pixels apart, shown in the margins within the wide
; view (their x high bytes to the extension), its horizontal offscreen bits left out.
wide_flame_bits:
    LDA     #$00
    STA     WV_SHOWN
    LDA     WV_ON
    BEQ     @hidden
    JSR     wide_in_view
    BCC     @hidden
    INC     WV_SHOWN
    LDA     WV_T1
    STA     WV_HI6
    LDA     WV_T0
    CLC
    ADC     #$08
    LDA     WV_T1
    ADC     #$00
    STA     WV_HI6+1
    LDA     WV_T0
    CLC
    ADC     #$10
    LDA     WV_T1
    ADC     #$00
    STA     WV_HI6+2
    STA     WV_HI6+3
    STA     WV_HI6+4
    STA     WV_HI6+5
    LDY     ENEMY_SPR_DATA,x
    JSR     wide_put_high
    LDY     ENEMY_SPR_DATA,x
    LDA     ENEMY_OFFSCREEN
    AND     #$F0
    RTS
@hidden:
    LDY     ENEMY_SPR_DATA,x
    LDA     ENEMY_OFFSCREEN
    RTS

; ---------------------------------------------------------------------------- ;
; An enemy's sprites ($EB64, SprObjectOffscrChk, in place of LDX ObjectOffset / LDA
; Enemy_OffscreenBits). The game hides the sprite columns of an enemy off the screen. One within
; the margins shows there: the high byte of the x of its six sprites (left column at the enemy's
; x, right column 8 pixels on) goes to the extension (WV_HI6 and WV_SHOWN for the reserve), and
; its horizontal offscreen bits are left out; its vertical ones stay.
; Out: X the enemy slot, A the offscreen bits to apply.
wide_enemy_sprites:
    LDX     OBJECT_OFFSET
    LDA     #$00
    STA     WV_SHOWN
    LDA     WV_ON
    BEQ     @hidden
    JSR     wide_in_view
    BCC     @hidden
    INC     WV_SHOWN
    LDY     ENEMY_SPR_DATA,x
    LDA     WV_T1                       ; left column
    STA     WV_HI6
    STA     WV_HI6+2
    STA     WV_HI6+4
    LDA     WV_T0                       ; right column: 8 pixels on
    CLC
    ADC     #$08
    LDA     WV_T1
    ADC     #$00
    STA     WV_HI6+1
    STA     WV_HI6+3
    STA     WV_HI6+5
    JSR     wide_put_high
    LDA     ENEMY_OFFSCREEN
    AND     #$F0
    RTS
@hidden:
    LDA     ENEMY_OFFSCREEN
    RTS

; ---------------------------------------------------------------------------- ;
; The reserve: enemies past the 72 pixels the game keeps them alive in off the screen, within the
; margins. They take no enemy slot: each frame, before the game's enemies, each one runs in a free
; slot (or one borrowed, its own enemy set aside meanwhile) through the game's own routines minus
; the collisions with Mario and the other enemies (which compare 8-bit screen x), then goes back
; to its entry; its sprites go to the second sprite page. One back within the game's own range
; stays in its slot when it ran in a free one.

; Only these kinds go to the reserve (the others are erased as the game does): C set when kind A
; is one, A kept. Koopas ($00, $03), Buzzy Beetle ($02), Hammer Bro ($05), Goomba ($06), Bloober
; ($07), Bullet Bill ($08), Cheep Cheeps ($0A, $0B), Podoboo ($0C), Piranha Plant ($0D),
; Paratroopas ($0E, $0F, $10), Spiny ($12), the short firebars ($1B-$1E), the large platforms
; ($25-$2A, not the balance, $24) and the small ones ($2B, $2C). Not Lakitu ($11): the game sends
; him again when it has erased him.
wide_reserved:
    CMP     #$11
    BCS     @high
    CMP     #$01
    BEQ     @no
    CMP     #$04
    BEQ     @no
    CMP     #$09
    BEQ     @no
@yes:
    SEC
    RTS
@high:
    BEQ     @no                         ; Lakitu
    CMP     #$12
    BEQ     @yes
    CMP     #FIRST_FIREBAR
    BCC     @no
    CMP     #LAST_SHORT_FIREBAR + 1
    BCC     @yes
    CMP     #FIRST_LARGE_PLATFORM
    BCC     @no
    CMP     #LAST_SMALL_PLATFORM + 1
    BCC     @yes
@no:
    CLC
    RTS

; The game's off-screen check ($D6D2, TooFar, in place of JSR EraseEnemyObject): an enemy too far
; from the screen. A game enemy of a reserved kind within the margins goes to the reserve (its slot
; freed as the game does); a reserve entry within them stays (WV_FAR 1); any other is erased.
wide_too_far:
    LDA     WV_RUNNING
    BEQ     @game
    JSR     wide_in_reach               ; a reserve entry
    BCC     @gone
    LDA     #1
    STA     WV_FAR
    RTS
@gone:
    LDA     #2
    STA     WV_FAR
    JMP     ERASE_ENEMY
@game:
    LDA     WV_ON                       ; the option off: erased as the game does
    BEQ     @erase
    JSR     wide_in_view
    BCS     @within
@erase:
    JMP     ERASE_ENEMY
@within:
    LDA     ENEMY_ID,x
    CMP     #LAKITU                     ; Lakitu stays in his slot (the game looks for him there)
    BNE     @not_lakitu
    RTS
@not_lakitu:
    CMP     #LAST_SHORT_FIREBAR + 1     ; a long firebar too (two slots, made ahead there)
    BCC     @not_long
    CMP     #LAST_FIREBAR + 1
    BCS     @not_long
    RTS
@not_long:
    JSR     wide_kept
    BCS     @free_entry
    JMP     ERASE_ENEMY
@free_entry:
    LDY     #RES_COUNT - 1
@find:
    LDA     RES_FLAG,y
    BEQ     @store
    DEY
    BPL     @find
    JMP     ERASE_ENEMY
@store:
    JSR     wide_unlink                 ; no record of the memo points at it any more
    EACH_FIELD TO_ENTRY
    JMP     ERASE_ENEMY

; ---------------------------------------------------------------------------- ;
; Objects the game makes at the screen's right edge (with the common option "edge spawns", bit 8 at
; $501D; PutAtRightExtent, $C5D8, jumped to, in place
; of STA Enemy_Y_Position,x and the x 32 pixels past ScreenRight; A the y): the water generator's
; Cheep Cheeps, the Bullet Bills of a frenzy and Bowser's flames, kinds the reserve keeps, are
; made 32 pixels past the wide view's right edge instead (the margin when wider than 32), so that
; they come from outside it as on the screen; the game finds them too far and gives them to the
; reserve. Lakitu comes back there too: he stays in his game slot within the wide view (the game
; looks for him in its slots), drawn by the enemies' sprite hook.
CHEEP_GREY      = $0A
CHEEP_RED       = $0B

wide_right_extent:
    STA     ENEMY_Y,x
    LDA     #$20
    STA     WV_T0
    LDA     WIDE_OPTIONS_HI             ; the common option "edge spawns" (bit 8): off, the game's
    LSR     A                           ; place
    BCC     @put
    LDA     WV_ACTIVE
    BEQ     @put
    LDA     ENEMY_ID,x
    CMP     #LAKITU                     ; Lakitu coming back: kept in his slot within the view
    BEQ     @wide
    JSR     wide_kept
    BCC     @put
@wide:
    LDA     WV_M
    CMP     #$20
    BCC     @put
    STA     WV_T0
@put:
    LDA     SCREEN_RIGHT_X
    CLC
    ADC     WV_T0
    STA     ENEMY_X,x
    LDA     SCREEN_RIGHT_PAGE
    ADC     #0
    STA     ENEMY_PAGE,x
    RTS

; The water generator (BulletBillCheepCheep, $C6A1, in place of LDA AreaType / BNE DoBulletBills,
; X a free slot): the game makes its Cheep Cheeps in slots 0-2 only, each holding its slot while
; it crosses the screen, so 3 at most. Those the reserve holds past the screen's right edge would
; hold one: with them the generator waits as when the three slots are taken.
wide_frenzy:
    LDA     AREA_TYPE
    BEQ     @water
    PLA
    PLA
    JMP     DO_BULLET_BILLS
@water:
    LDA     WIDE_OPTIONS_HI             ; edge spawns off (bit 8): the game's own count
    LSR     A
    BCC     @go
    LDA     WV_ACTIVE
    BEQ     @go
    LDA     #0
    STA     WV_T0
    LDY     #2
@slot:
    LDA     ENEMY_FLAG,y
    BEQ     @slot_next
    INC     WV_T0
@slot_next:
    DEY
    BPL     @slot
    LDY     #RES_COUNT - 1
@entry:
    LDA     RES_FLAG,y
    BEQ     @entry_next
    LDA     RES + RES_COUNT * 1,y       ; Enemy_ID
    CMP     #CHEEP_GREY
    BEQ     @cheep
    CMP     #CHEEP_RED
    BNE     @entry_next
@cheep:
    LDA     SCREEN_RIGHT_X              ; past the screen's right edge
    CMP     RES + RES_COUNT * 6,y
    LDA     SCREEN_RIGHT_PAGE
    SBC     RES + RES_COUNT * 5,y
    BCS     @entry_next
    INC     WV_T0
@entry_next:
    DEY
    BPL     @entry
    LDA     WV_T0
    CMP     #3
    BCC     @go
    PLA                                 ; no room: the generator leaves (ExF17)
    PLA
@go:
    RTS

; ---------------------------------------------------------------------------- ;
; Smooth scrolling (the aid smooth_scroll, option bit 3; PlayerCtrlRoutine, $B14C, in place of JSR
; ScrollHandler): the screen moved, its left edge is the camera of the next picture, reported to
; Zaxnes (status $57F0 last). The game scrolls by whole pixels, Mario's own; when the screen moved
; with him (as far as he did), its fraction is his, else none. Other modes (pipes, the walk at the
; end of a level, the title) do not report: Zaxnes does not smooth them.
wide_smooth:
    JSR     SCROLL_HANDLER
    LDA     SCREEN_X
    STA     REPORT + 1
    LDA     SCREEN_PAGE
    STA     REPORT + 2
    LDA     #0
    LDY     SCROLL_AMOUNT
    BEQ     @fraction
    CPY     PLAYER_X_SCROLL
    BNE     @fraction
    LDA     PLAYER_X_FORCE
@fraction:
    STA     REPORT + 3
    LDA     #$03                        ; across, its fraction
    STA     REPORT
    RTS

; Bowser's creation (InitBowser, $C55C, in place of LDA #$DF / STA BowserFireBreathTimer / STA
; Enemy_MovingDir,x): the game also leaves $DF in his direction, bit 0 facing right, his rear drawn
; on his left, until BowserControl sets $02 (facing left) on the next sixteenth frame; only the
; drawing reads that bit. Unseen past the screen's edge, it shows in the margins: with them on, he
; is made facing left at once.
BOWSER_FIRE_TIMER = $0790       ; BowserFireBreathTimer

wide_bowser_init:
    LDA     #$DF
    STA     BOWSER_FIRE_TIMER
    LDY     WV_ON
    BEQ     @game
    LDA     #$02
@game:
    STA     ENEMY_MOVING_DIR,x
    RTS

; ---------------------------------------------------------------------------- ;
; Mario's fireballs in the margins, unless his attacks are limited to 4:3. The game erases a
; fireball as soon as it leaves the screen (FBall_OffscreenBits & $CC) and tests it against the
; enemies with 8-bit screen coordinates. Within the wide view it goes on (its vertical bits only),
; is drawn there (its sprite's high byte), and off the screen the game's 8-bit test is left out
; (it would hit an enemy on the screen at the wrapped x): wide_fireballs tests it in 16 bits.

; C set when the margins take Mario's attacks.
wide_attacks_wide:
    LDA     WV_ON
    BEQ     @no
    LDA     WIDE_OPTIONS
    AND     #OPT_ATTACKS_4_3
    BNE     @no
    SEC
    RTS
@no:
    CLC
    RTS

; Fireball X's x on the screen in WV_FB_T0/T1; C set within the wide view.
wide_fb_in_view:
    SEC
    LDA     FB_X,x
    SBC     SCREEN_X
    STA     WV_FB_T0
    LDA     FB_PAGE,x
    SBC     SCREEN_PAGE
    STA     WV_FB_T1
    BEQ     @in
    CMP     #$01
    BEQ     @right
    CMP     #$FF
    BNE     @out
    LDA     WV_FB_T0                    ; left: x + 8 + M >= 0
    CLC
    ADC     #8
    BCS     @in
    ADC     WV_M
    RTS
@right:
    LDA     WV_FB_T0
    CMP     WV_M
    BCS     @out
@in:
    SEC
    RTS
@out:
    CLC
    RTS

; FireballObjCore's end ($B6E1, jumped to, in place of LDA FBall_OffscreenBits / AND #$CC / BNE
; EraseFB / JSR FireballEnemyCollision / JMP DrawFireball; X the fireball).
wide_fireball:
    LDA     #0
    STA     WV_FB_T1
    JSR     wide_attacks_wide
    BCC     @game
    JSR     wide_fb_in_view
    BCC     @game
    LDA     FB_OFFSCREEN                ; within the wide view: its vertical bits only
    AND     #$C0
    BNE     @erase
    LDA     WV_FB_T1                    ; off the screen: no 8-bit test
    BNE     @draw
    JSR     FIREBALL_ENEMY_COLLISION
@draw:
    JSR     DRAW_FIREBALL
    LDY     FB_SPR_DATA,x
    LDA     WV_FB_T1
    HIGH_STA 0
    RTS
@game:
    LDA     FB_OFFSCREEN
    AND     #$CC
    BNE     @erase
    JSR     FIREBALL_ENEMY_COLLISION
    JMP     DRAW_FIREBALL
@erase:
    LDA     #0
    STA     FIREBALL_STATE,x
    RTS

; A fireball's explosion ($B6F6, jumped to, in place of JMP DrawExplosion_Fireball): its four
; sprites (x - 4 and x + 4) shown in the margins.
wide_fb_explosion:
    JSR     DRAW_FB_EXPLOSION
    JSR     wide_attacks_wide
    BCC     @done
    LDX     OBJECT_OFFSET
    JSR     wide_fb_in_view
    BCC     @done
    LDY     ALT_SPR_DATA,x
    LDA     WV_FB_T0
    SEC
    SBC     #4
    LDA     WV_FB_T1
    SBC     #0
    HIGH_STA 0
    HIGH_STA 4
    LDA     WV_FB_T0
    CLC
    ADC     #4
    LDA     WV_FB_T1
    ADC     #0
    HIGH_STA 8
    HIGH_STA 12
@done:
    RTS

; The fireballs' 16-bit pass (each odd frame, the game's own test running on even ones): each
; flying fireball against the enemies the game leaves out (all of them for a fireball off the
; screen; else those of the reserve and those partly off the screen, EnemyOffscrBitsMasked), the
; kinds the game tests (FireballEnemyCollision: not $24-$2A, not a defeated Goomba, not d5). A hit
; runs the game's HandleEnemyFBallCol with the enemy in a slot (an entry's in a free or borrowed
; one, given back), its floatey score held to the screen's edges.
wide_fireballs:
    JSR     wide_attacks_wide
    BCS     @on
    RTS
@on:
    LDA     FRAME_COUNTER
    LSR
    BCS     @odd
    RTS
@odd:
    LDX     #1
@fireball:
    STX     WV_FB_I
    LDA     FIREBALL_STATE,x
    CMP     #1
    BNE     @next_fireball
    JSR     wide_fb_in_view
    BCC     @next_fireball
    JSR     wide_fb_box
    JSR     wide_fb_enemies
@next_fireball:
    LDX     WV_FB_I
    DEX
    BPL     @fireball
    RTS

; Fireball X's 16-bit box.
wide_fb_box:
    LDA     FB_BOX_CTRL,x
    ASL
    ASL
    TAY
    LDA     FB_X,x
    CLC
    ADC     BOX_DATA,y
    STA     WV_FB_LL
    LDA     FB_PAGE,x
    ADC     #0
    STA     WV_FB_LH
    LDA     FB_X,x
    CLC
    ADC     BOX_DATA+2,y
    STA     WV_FB_RL
    LDA     FB_PAGE,x
    ADC     #0
    STA     WV_FB_RH
    LDA     FB_Y,x
    CLC
    ADC     BOX_DATA+1,y
    STA     WV_FB_T
    LDA     FB_Y,x
    CLC
    ADC     BOX_DATA+3,y
    STA     WV_FB_B
    RTS

; C set when kind A (state in WV_T3) is one a fireball hits.
wide_fb_kind:
    CMP     #$24
    BCC     @goomba
    CMP     #$2B
    BCC     @no
@goomba:
    CMP     #GOOMBA
    BNE     @yes
    LDA     WV_T3
    CMP     #$02
    BCS     @no
@yes:
    SEC
    RTS
@no:
    CLC
    RTS

; The enemies against the fireball's box: the game's slots, then the reserve's entries.
wide_fb_enemies:
    LDX     #ENEMY_SLOTS - 1
@slot:
    LDA     ENEMY_FLAG,x
    BEQ     @next_slot
    LDA     ENEMY_Y_HIGH,x
    CMP     #1
    BNE     @next_slot
    LDA     ENEMY_STATE,x
    STA     WV_T3
    AND     #$20
    BNE     @next_slot
    LDA     WV_FB_T1                    ; the fireball on the screen: the game tests those it sees
    BNE     @test_slot
    LDA     ENEMY_MASKED_OFF,x
    BEQ     @next_slot
@test_slot:
    LDA     ENEMY_ID,x
    JSR     wide_fb_kind
    BCC     @next_slot
    LDA     ENEMY_BOX_CTRL,x
    STA     WV_T4
    LDA     ENEMY_X,x
    STA     WV_T0
    LDA     ENEMY_PAGE,x
    STA     WV_T1
    LDA     ENEMY_Y,x
    STA     WV_T2
    JSR     wide_fb_meets
    BCC     @next_slot
    STX     WV_FB_SRC
    JMP     wide_fb_hit
@next_slot:
    DEX
    BPL     @slot
    LDX     #RES_COUNT - 1
@entry:
    LDA     RES_FLAG,x
    BEQ     @next_entry
    LDA     RES + RES_COUNT * 8,x       ; Enemy_Y_HighPos
    CMP     #1
    BNE     @next_entry
    LDA     RES + RES_COUNT * 2,x       ; Enemy_State
    STA     WV_T3
    AND     #$20
    BNE     @next_entry
    LDA     RES + RES_COUNT * 1,x       ; Enemy_ID
    JSR     wide_fb_kind
    BCC     @next_entry
    LDA     RES + RES_COUNT * 15,x      ; Enemy_BoundBoxCtrl
    STA     WV_T4
    LDA     RES + RES_COUNT * 6,x
    STA     WV_T0
    LDA     RES + RES_COUNT * 5,x
    STA     WV_T1
    LDA     RES + RES_COUNT * 9,x
    STA     WV_T2
    JSR     wide_fb_meets
    BCC     @next_entry
    TXA
    CLC
    ADC     #ENEMY_SLOTS
    STA     WV_FB_SRC
    JMP     wide_fb_hit
@next_entry:
    DEX
    BPL     @entry
    RTS

; C set when the enemy at WV_T1:WV_T0, y WV_T2, box control WV_T4 meets the fireball's box; X kept.
wide_fb_meets:
    LDA     WV_T4
    ASL
    ASL
    TAY
    ; enemy left <= fireball right
    LDA     WV_T0
    CLC
    ADC     BOX_DATA,y
    STA     WV_FB_W0
    LDA     WV_T1
    ADC     #0
    STA     WV_FB_W1
    LDA     WV_FB_RL
    CMP     WV_FB_W0
    LDA     WV_FB_RH
    SBC     WV_FB_W1
    BCC     @no
    ; fireball left <= enemy right
    LDA     WV_T0
    CLC
    ADC     BOX_DATA+2,y
    STA     WV_FB_W0
    LDA     WV_T1
    ADC     #0
    STA     WV_FB_W1
    LDA     WV_FB_W0
    CMP     WV_FB_LL
    LDA     WV_FB_W1
    SBC     WV_FB_LH
    BCC     @no
    ; enemy top <= fireball bottom, fireball top <= enemy bottom
    LDA     WV_T2
    CLC
    ADC     BOX_DATA+1,y
    CMP     WV_FB_B
    BEQ     @top_ok
    BCS     @no
@top_ok:
    LDA     WV_T2
    CLC
    ADC     BOX_DATA+3,y
    CMP     WV_FB_T
    BCC     @no
    SEC
    RTS
@no:
    CLC
    RTS

; The fireball WV_FB_I hits the enemy WV_FB_SRC: as FireballEnemyCollision does (the fireball's
; d7 set, HandleEnemyFBallCol with $01 the enemy's slot), an entry run in a slot and given back.
wide_fb_hit:
    LDA     WV_FB_SRC
    JSR     wide_pair_slot_b
    LDX     WV_FB_I
    LDA     #$80
    STA     FIREBALL_STATE,x
    STX     OBJECT_OFFSET
    LDX     WV_SLOT_B
    STX     $01
    JSR     HANDLE_FB_HIT
    ; The floatey score at the enemy's place held to the screen's edges.
    LDX     WV_SLOT_B
    SEC
    LDA     ENEMY_X,x
    SBC     SCREEN_X
    TAY
    LDA     ENEMY_PAGE,x
    SBC     SCREEN_PAGE
    BEQ     @back
    BMI     @left
    LDY     #240
    BNE     @held
@left:
    LDY     #0
@held:
    TYA
    STA     FLOATEY_X,x
@back:
    LDA     WV_FB_SRC
    LDX     WV_SLOT_B
    LDY     WV_HOW_B
    JMP     wide_pair_back_b

; The reserve's frame ($AEFE, start of GameEngine, in place of JSR ProcFireball_Bubble).
wide_reserve:
    LDA     WV_ON
    BNE     @on
    JMP     wide_reserve_off
@on:
    JSR     wide_reserve_check
    LDA     #1
    STA     WV_RUNNING
    LDY     #RES_COUNT - 1
@entry:
    STY     WV_ENTRY
    LDA     RES_FLAG,y
    BNE     @busy
    JSR     wide_hide_entry
    JMP     @next
@busy:
    ; Its timers, as the game counts its slots' (the master timer control stops them all).
    LDA     TIMER_CONTROL
    BNE     @timed
    LDA     RES_FRAME_TIMER,y
    BEQ     @frame_done
    SEC
    SBC     #1
    STA     RES_FRAME_TIMER,y
@frame_done:
    LDA     INTERVAL_CONTROL            ; just reloaded: the interval timers counted
    CMP     #$14
    BNE     @timed
    LDA     RES_INTERVAL_TIMER,y
    BEQ     @timed
    SEC
    SBC     #1
    STA     RES_INTERVAL_TIMER,y
@timed:
    ; A free slot, or slot 4 borrowed.
    LDX     #ENEMY_SLOTS - 1
@slot:
    LDA     ENEMY_FLAG,x
    BEQ     @free
    DEX
    BPL     @slot
    LDX     #ENEMY_SLOTS - 1
    JSR     wide_save_slot
    LDA     #1
    BNE     @borrowed
@free:
    LDA     #0
@borrowed:
    STA     WV_BORROW
    STX     WV_SLOT
    LDY     WV_ENTRY
    EACH_FIELD TO_SLOT
    STX     OBJECT_OFFSET
    LDA     #0
    STA     WV_FAR
    JSR     wide_run_enemy
    LDX     WV_SLOT
    LDY     WV_ENTRY
    JSR     wide_entry_sprites
    LDX     WV_SLOT
    LDY     WV_ENTRY
    ; Back in the game's range, run in a free slot: it stays there.
    LDA     ENEMY_FLAG,x
    BEQ     @out
    LDA     WV_FAR
    ORA     WV_BORROW
    BNE     @out
    LDA     #0
    STA     RES_FLAG,y
    JMP     @next
@out:
    EACH_FIELD TO_ENTRY                 ; an erased one leaves Enemy_Flag 0: the entry is free
    LDA     WV_BORROW
    BEQ     @release
    JSR     wide_restore_slot
    JMP     @next
@release:
    LDA     #0
    STA     ENEMY_FLAG,x
    STA     ENEMY_STATE,x
@next:
    LDY     WV_ENTRY
    LDA     RES_FLAG,y                  ; free (erased, or kept by the game's slot): the memo's
    BNE     @held                       ; record no longer has its enemy here
    JSR     wide_unlink
@held:
    DEY
    BMI     @done
    JMP     @entry
@done:
    LDA     #0
    STA     WV_RUNNING
    JSR     wide_bump
    JSR     wide_fireballs
    JSR     wide_previews
    JMP     PROC_FIREBALL_BUBBLE

; ---------------------------------------------------------------------------- ;
; The bumps of the margins. The game's enemy-to-enemy collisions (EnemiesCollision) compare 8-bit
; screen boxes and leave out an enemy partly off the screen: in the margins enemies went through
; each other. Every other frame as the game (not in water areas), the hack gathers the enemies the
; game leaves out (the reserve's, and the game's own partly off the screen), tests each pair with
; at least one of them in 16 bits with the game's boxes, and two that touch while closing in turn
; round as the game's EnemyTurnAround turns them (closing in stands for the game's collision
; bits: once per meeting). A pair with a shell (state $06 and up) is left to the next step.
wide_bump:
    LDA     FRAME_COUNTER
    LSR
    BCS     @odd
    RTS
@odd:
    LDA     AREA_TYPE
    BNE     @land
    RTS
@land:
    LDX     #0
    LDY     #0
@slot:
    LDA     ENEMY_FLAG,y
    BEQ     @no_slot
    LDA     ENEMY_Y_HIGH,y
    CMP     #1
    BNE     @no_slot
    LDA     ENEMY_ID,y
    JSR     wide_bump_kind
    BCC     @no_slot
    STA     OB_ID,x
    TYA
    STA     OB_SRC,x
    LDA     ENEMY_X,y
    STA     OB_XL,x
    LDA     ENEMY_PAGE,y
    STA     OB_XH,x
    LDA     ENEMY_Y,y
    STA     OB_Y,x
    LDA     ENEMY_BOX_CTRL,y
    ASL
    ASL
    STA     OB_BOX,x
    LDA     ENEMY_STATE,y
    STA     OB_ST,x
    LDA     ENEMY_X_SPEED,y
    STA     OB_SPD,x
    LDA     ENEMY_MASKED,y
    STA     OB_OUT,x
    INX
@no_slot:
    INY
    CPY     #ENEMY_SLOTS
    BCC     @slot
    LDY     #0
@entry:
    LDA     RES_FLAG,y
    BEQ     @no_entry
    LDA     RES + RES_COUNT * 8,y       ; Enemy_Y_HighPos
    CMP     #1
    BNE     @no_entry
    LDA     RES + RES_COUNT * 1,y       ; Enemy_ID
    JSR     wide_bump_kind
    BCC     @no_entry
    STA     OB_ID,x
    TYA
    CLC
    ADC     #ENEMY_SLOTS
    STA     OB_SRC,x
    LDA     RES + RES_COUNT * 6,y       ; Enemy_X_Position
    STA     OB_XL,x
    LDA     RES + RES_COUNT * 5,y       ; Enemy_PageLoc
    STA     OB_XH,x
    LDA     RES + RES_COUNT * 9,y       ; Enemy_Y_Position
    STA     OB_Y,x
    LDA     RES + RES_COUNT * 15,y      ; Enemy_BoundBoxCtrl
    ASL
    ASL
    STA     OB_BOX,x
    LDA     RES + RES_COUNT * 2,y       ; Enemy_State
    STA     OB_ST,x
    LDA     RES + RES_COUNT * 4,y       ; Enemy_X_Speed
    STA     OB_SPD,x
    LDA     #1
    STA     OB_OUT,x
    INX
@no_entry:
    INY
    CPY     #RES_COUNT
    BCC     @entry
    STX     OB_COUNT
    CPX     #2
    BCS     @boxes
    RTS
@boxes:
    DEX                                 ; each box once (the pairs only compare)
@box:
    LDY     OB_BOX,x
    LDA     OB_XL,x
    CLC
    ADC     BOX_DATA,y
    STA     OB_LL,x
    LDA     OB_XH,x
    ADC     #0
    STA     OB_LH,x
    LDA     OB_XL,x
    CLC
    ADC     BOX_DATA+2,y
    STA     OB_RL,x
    LDA     OB_XH,x
    ADC     #0
    STA     OB_RH,x
    LDA     OB_Y,x
    CLC
    ADC     BOX_DATA+1,y
    STA     OB_T,x
    LDA     OB_Y,x
    CLC
    ADC     BOX_DATA+3,y
    STA     OB_B,x
    DEX
    BPL     @box
@pairs:
    LDX     #0
@first:
    STX     WV_BI
    TXA
    TAY
@second:
    INY
    CPY     OB_COUNT
    BCS     @next_first
    STY     WV_BJ
    LDA     OB_OUT,x                    ; both on the screen: the game's own
    ORA     OB_OUT,y
    BEQ     @next_second
    LDA     OB_ST,x                     ; d5: leave them (as ProcEnemyCollisions)
    ORA     OB_ST,y
    AND     #$20
    BNE     @next_second
    LDA     OB_ST,x                     ; a shell (state $06 and up): the game's reaction
    CMP     #$06
    BCS     @shell
    LDA     OB_ST,y
    CMP     #$06
    BCS     @shell
    JSR     wide_boxes_meet
    BCC     @next_second
    JSR     wide_closing_in
    BCC     @next_second
    JSR     wide_turn                   ; X
    LDX     WV_BJ
    JSR     wide_turn                   ; Y's
    LDX     WV_BI
    LDY     WV_BJ
@next_second:
    LDX     WV_BI
    LDY     WV_BJ
    JMP     @second
@shell:
    LDA     WIDE_OPTIONS                ; Mario's attacks kept to 4:3: the game's own collisions
    AND     #OPT_ATTACKS_4_3
    BNE     @next_second
    JSR     wide_boxes_meet
    BCC     @next_second
    JSR     wide_shell_hit
    JMP     @next_second
@next_first:
    LDX     WV_BI
    INX
    CPX     OB_COUNT
    BCC     @first
    RTS

; A shell's pair that touch (gathered enemies WV_BI and WV_BJ): the game's ProcEnemyCollisions with
; both in slots, as EnemiesCollision runs it (the enemy killed, its points, the shell's chain). An
; entry of the reserve is run in a free slot, else one borrowed (not its partner's), and goes back
; to its entry; the floatey score shows at the first one's place held to the screen's edges.
wide_shell_hit:
    LDX     WV_BI
    LDY     WV_BJ
    LDA     OB_SRC,y                    ; the second's slot first (so the first's avoids it)
    JSR     wide_pair_slot_b
    LDX     WV_BI
    LDA     OB_SRC,x
    JSR     wide_pair_slot_a
    ; The floatey score's x: the first's on the screen, held to 0-240.
    LDX     WV_SLOT_A
    SEC
    LDA     ENEMY_X,x
    SBC     SCREEN_X
    TAY
    LDA     ENEMY_PAGE,x
    SBC     SCREEN_PAGE
    BEQ     @on_screen
    BMI     @left
    LDY     #240
    BNE     @on_screen
@left:
    LDY     #0
@on_screen:
    CPY     #241
    BCC     @rel
    LDY     #240
@rel:
    STY     ENEMY_REL_X
    STX     OBJECT_OFFSET
    LDY     WV_SLOT_B
    STY     $01
    JSR     PROC_ENEMY_COLLISIONS
    ; Back: the entries to their entries, the slots as they were.
    LDX     WV_BI
    LDA     OB_SRC,x
    LDX     WV_SLOT_A
    LDY     WV_HOW_A
    JSR     wide_pair_back_a
    LDX     WV_BJ
    LDA     OB_SRC,x
    LDX     WV_SLOT_B
    LDY     WV_HOW_B
    JSR     wide_pair_back_b
    ; Their states as they are now, for the next pairs.
    LDX     WV_BI
    LDY     WV_SLOT_A
    LDA     ENEMY_STATE,y
    JSR     wide_pair_state
    LDX     WV_BJ
    LDY     WV_SLOT_B
    LDA     ENEMY_STATE,y
    JMP     wide_pair_state

; OB_ST of gathered enemy X: A, or its entry's state when it went back to one.
wide_pair_state:
    STA     OB_ST,x
    LDA     OB_SRC,x
    CMP     #ENEMY_SLOTS
    BCC     @done
    SEC
    SBC     #ENEMY_SLOTS
    TAY
    LDA     RES + RES_COUNT * 2,y       ; Enemy_State
    STA     OB_ST,x
@done:
    RTS

; The slot for the pair's second (source A): its own, or for an entry a free slot, else slot 4
; borrowed (set aside in WV_SAVE2), the entry run there.
wide_pair_slot_b:
    CMP     #ENEMY_SLOTS
    BCS     @entry
    STA     WV_SLOT_B
    LDA     #0
    STA     WV_HOW_B
    RTS
@entry:
    SEC
    SBC     #ENEMY_SLOTS
    PHA
    LDX     #ENEMY_SLOTS - 1
@free:
    LDA     ENEMY_FLAG,x
    BNE     @near875
    JMP     @found
@near875:
    DEX
    BPL     @free
    LDX     #ENEMY_SLOTS - 1
    EACH_FIELD TO_SAVE2
    LDA     #2
    BNE     @how
@found:
    LDA     #1
@how:
    STA     WV_HOW_B
    STX     WV_SLOT_B
    PLA
    TAY
    EACH_FIELD TO_SLOT
    RTS

; The slot for the pair's first (source A): as wide_pair_slot_b, never the second's slot (a free
; one, else slot 4 or 3 borrowed, set aside in WV_SAVE).
wide_pair_slot_a:
    CMP     #ENEMY_SLOTS
    BCS     @entry
    STA     WV_SLOT_A
    LDA     #0
    STA     WV_HOW_A
    RTS
@entry:
    SEC
    SBC     #ENEMY_SLOTS
    PHA
    LDX     #ENEMY_SLOTS - 1
@free:
    CPX     WV_SLOT_B
    BEQ     @taken
    LDA     ENEMY_FLAG,x
    BNE     @near910
    JMP     @found
@near910:
@taken:
    DEX
    BPL     @free
    LDX     #ENEMY_SLOTS - 1
    CPX     WV_SLOT_B
    BNE     @borrow
    DEX
@borrow:
    EACH_FIELD TO_SAVE
    LDA     #2
    BNE     @how
@found:
    LDA     #1
@how:
    STA     WV_HOW_A
    STX     WV_SLOT_A
    PLA
    TAY
    EACH_FIELD TO_SLOT
    RTS

; The pair's first back (source A, slot X, how Y): an entry's enemy back to its entry, the slot
; restored (borrowed) or freed.
wide_pair_back_a:
    CPY     #0
    BNE     @near936
    JMP     @done
@near936:
    STY     WV_T4
    SEC
    SBC     #ENEMY_SLOTS
    TAY
    EACH_FIELD TO_ENTRY
    LDA     WV_T4
    CMP     #2
    BEQ     @restore
    LDA     #0
    STA     ENEMY_FLAG,x
    STA     ENEMY_STATE,x
@done:
    RTS
@restore:
    JMP     wide_restore_slot

; The pair's second back, as wide_pair_back_a (its borrowed slot from WV_SAVE2).
wide_pair_back_b:
    CPY     #0
    BNE     @near956
    JMP     @done
@near956:
    STY     WV_T4
    SEC
    SBC     #ENEMY_SLOTS
    TAY
    EACH_FIELD TO_ENTRY
    LDA     WV_T4
    CMP     #2
    BEQ     @restore
    LDA     #0
    STA     ENEMY_FLAG,x
    STA     ENEMY_STATE,x
@done:
    RTS
@restore:
    EACH_FIELD FROM_SAVE2
    RTS

; C set when kind A takes part in the game's enemy-to-enemy collisions (as EnemiesCollision:
; below $15, not Lakitu, not a Piranha Plant); A kept.
wide_bump_kind:
    CMP     #$15
    BCS     @no
    CMP     #$11                        ; Lakitu
    BEQ     @no
    CMP     #$0D                        ; Piranha Plant
    BEQ     @no
    SEC
    RTS
@no:
    CLC
    RTS

; C set when the boxes of gathered enemies X and Y overlap (X, Y kept).
wide_boxes_meet:
    LDA     OB_T,x                      ; the first's top <= the second's bottom
    CMP     OB_B,y
    BEQ     @y1
    BCS     @no
@y1:
    LDA     OB_T,y                      ; the second's top <= the first's bottom
    CMP     OB_B,x
    BEQ     @y2
    BCS     @no
@y2:
    SEC                                 ; the first's left <= the second's right
    LDA     OB_RL,y
    SBC     OB_LL,x
    LDA     OB_RH,y
    SBC     OB_LH,x
    BMI     @no
    SEC                                 ; the second's left <= the first's right
    LDA     OB_RL,x
    SBC     OB_LL,y
    LDA     OB_RH,x
    SBC     OB_LH,y
    BMI     @no
    SEC
    RTS
@no:
    CLC
    RTS

; C set when gathered enemies WV_BI and WV_BJ close in: their relative speed carries the first
; towards the second.
wide_closing_in:
    LDX     WV_BI
    LDY     WV_BJ
    LDA     OB_SPD,x                    ; the first's speed less the second's
    SEC
    SBC     OB_SPD,y
    BEQ     @no
    STA     WV_T2
    SEC                                 ; the second's x less the first's
    LDA     OB_XL,y
    SBC     OB_XL,x
    STA     WV_T3
    LDA     OB_XH,y
    SBC     OB_XH,x
    BNE     @sign
    LDA     WV_T3
    BEQ     @yes                        ; the same x: either way
    LDA     #0                          ; positive
@sign:
    EOR     WV_T2                       ; the same signs: closing in
    BMI     @no
@yes:
    SEC
    RTS
@no:
    CLC
    RTS

; Gathered enemy X turned round as EnemyTurnAround turns one (not a Piranha Plant, Lakitu or
; Hammer Bro; a Spiny, a jumping green Paratroopa, or any kind below $07): its speed negated, its
; direction inverted, in its slot or its entry.
wide_turn:
    LDA     OB_ID,x
    CMP     #$12                        ; Spiny
    BEQ     @turn
    CMP     #$0E                        ; GreenParatroopaJump
    BEQ     @turn
    CMP     #$05                        ; Hammer Bro
    BEQ     @no
    CMP     #$07
    BCS     @no
@turn:
    LDA     OB_SPD,x
    EOR     #$FF
    CLC
    ADC     #1
    STA     OB_SPD,x
    LDA     OB_SRC,x
    CMP     #ENEMY_SLOTS
    BCS     @entry
    TAY
    LDA     OB_SPD,x
    STA     ENEMY_X_SPEED,y
    LDA     ENEMY_MOVING_DIR,y
    EOR     #$03
    STA     ENEMY_MOVING_DIR,y
@no:
    RTS
@entry:
    SEC
    SBC     #ENEMY_SLOTS
    TAY
    LDA     OB_SPD,x
    STA     RES + RES_COUNT * 4,y       ; Enemy_X_Speed
    LDA     RES + RES_COUNT * 3,y       ; Enemy_MovingDir
    EOR     #$03
    STA     RES + RES_COUNT * 3,y
    RTS

; The option off: the reserve emptied, its entries' and the previews' sprites hidden, the area
; forgotten (the reserve starts again from the screen when the option comes back on).
wide_reserve_off:
    LDA     #0
    STA     WV_P_COUNT
    STA     WV_AREA
    STA     WV_AREA+1
    LDY     #RES_COUNT - 1
@empty:
    STA     RES_FLAG,y
    DEY
    BPL     @empty
    LDY     #RES_COUNT - 1
@hide:
    JSR     wide_hide_entry
    DEY
    BPL     @hide
    JSR     wide_memo_clear
    JMP     PROC_FIREBALL_BUBBLE

; The memo emptied (with the reserve).
wide_memo_clear:
    LDA     #0
    LDY     #TK_COUNT - 1
@clear:
    STA     WV_TK_USED,y
    DEY
    BPL     @clear
    RTS

; The memo's place of the record at offset A: C set and Y the place when there is one; X kept.
wide_memo_find:
    STA     WV_T4
    LDY     #TK_COUNT - 1
@look:
    LDA     WV_TK_USED,y
    BEQ     @other
    LDA     WV_TK_OFF,y
    CMP     WV_T4
    BEQ     @found
@other:
    DEY
    BPL     @look
    CLC
    RTS
@found:
    SEC
    RTS

; Entry Y no longer holds the enemy of a record of the memo (X and Y kept).
wide_unlink:
    TXA
    PHA
    INY
    STY     WV_T4
    DEY
    LDX     #TK_COUNT - 1
@look:
    LDA     WV_TK_ENT,x
    CMP     WV_T4
    BNE     @other
    LDA     #0
    STA     WV_TK_ENT,x
@other:
    DEX
    BPL     @look
    PLA
    TAX
    RTS

; ---------------------------------------------------------------------------- ;
; The terrain of the margins. The game keeps the terrain of 32 columns of 16 pixels in its block
; buffer, the last ones its area parser built: up to some 100 pixels past the screen's right edge,
; 512 pixels behind that. An enemy of the margins past them would meet the terrain of 512 pixels
; before (it walks in the air, sinks into a wall). Its lookups there take the terrain from the host
; instead, through the extension's terrain port: Zaxnes' margin decoder parses the whole area with
; the game's own parser (the area's terrain as built, before Mario changed it).

; BlockBufferCollision ($E41B, in place of LDA ($06),y / STA $03; X the object, Y = $02 the
; metatile row x 16, $04 the offset in the adder tables): the content of the block, in $03 too.
; Only an enemy (objects 1-5) past the columns the game holds goes to the host; Mario, his
; fireballs and anything within those columns read the block buffer as the game does.
wide_terrain:
    LDA     WV_ON
    BEQ     @game
    CPX     #1
    BCC     @game
    CPX     #ENEMY_SLOTS + 1
    BCS     @game
    CPY     #$D0                        ; rows 0-12 only
    BCS     @game
    ; Its world column: (page, x + adder) / 16.
    LDY     $04
    LDA     BLOCK_X_ADDER,y
    CLC
    ADC     SPR_X,x
    STA     WV_COL_LO
    LDA     SPR_PAGE,x
    ADC     #0
    JSR     wide_column                 ; A page, WV_COL_LO x: the column in WV_COL_LO/HI
    ; The game's own when 2 to 31 columns before the one the parser builds next.
    LDA     CURRENT_COLUMN
    AND     #$0F
    STA     WV_EDGE_LO
    LDA     CURRENT_PAGE
    ASL
    ASL
    ASL
    ASL
    ORA     WV_EDGE_LO
    SEC
    SBC     WV_COL_LO
    STA     WV_EDGE_LO                  ; the distance, low byte
    PHP                                 ; its borrow, past the shifts
    LDA     CURRENT_PAGE
    LSR
    LSR
    LSR
    LSR
    PLP
    SBC     WV_COL_HI
    BNE     @host
    LDA     WV_EDGE_LO
    CMP     #2
    BCC     @host
    CMP     #32
    BCC     @game
@host:
    LDA     WV_COL_LO
    STA     WIDE_TERRAIN_LO
    LDA     WV_COL_HI
    STA     WIDE_TERRAIN_HI             ; asks: the host answers at once
    LDA     WIDE_TERRAIN_OK
    BEQ     @game
    LDA     $02
    LSR
    LSR
    LSR
    LSR
    TAY
    LDA     WIDE_TERRAIN,y
    STA     $03
    RTS
@game:
    LDY     $02
    LDA     ($06),y
    STA     $03
    RTS

; The world column of x WV_COL_LO in page A, into WV_COL_LO (low byte) and WV_COL_HI.
wide_column:
    STA     WV_EDGE_LO
    LSR
    LSR
    LSR
    LSR
    STA     WV_COL_HI
    LDA     WV_COL_LO
    LSR
    LSR
    LSR
    LSR
    STA     WV_COL_LO
    LDA     WV_EDGE_LO
    ASL
    ASL
    ASL
    ASL
    ORA     WV_COL_LO
    STA     WV_COL_LO
    RTS

; The game's creation of a single enemy (ProcessEnemyData, $C208, in place of STA Enemy_ID,x /
; LDA #$01 / STA Enemy_Flag,x / JSR InitEnemyObject; A the kind, X the free slot). A record the
; reserve created ahead: its enemy, still in the reserve, comes into the slot as it is (its entry
; freed), the record consumed as the game does; gone (dead, or already in a slot of its own), the
; record is consumed and nothing created. Any other: the game's own creation.
wide_create:
    STA     ENEMY_ID,x
    LDA     ENEMY_DATA_OFFSET
    JSR     wide_memo_find
    BCS     @ahead
    LDA     #$01
    STA     ENEMY_FLAG,x
    JMP     INIT_ENEMY
@ahead:
    LDA     #0
    STA     WV_TK_USED,y
    LDA     WV_TK_ENT,y
    BNE     @held
    JMP     @gone
@held:
    TAY
    DEY
    EACH_FIELD TO_SLOT
    LDA     #0
    STA     RES_FLAG,y
    TXA                                 ; its sprites of this frame out of the second page
    PHA
    JSR     wide_hide_entry
    PLA
    TAX
    RTS                                 ; Enemy_Flag set: the game consumes the record
@gone:
    LDA     #0
    STA     ENEMY_ID,x
    PLA                                 ; the record consumed without an enemy: on to Inc2B
    PLA                                 ; in place of the game's test of the flag
    JMP     INC_2B

; The game's frame of a normal enemy (RunNormalEnemies) without its collisions with Mario and the
; other enemies; X the slot.
wide_run_enemy:
    LDA     ENEMY_ID,x
    CMP     #BOWSER_FLAME
    BNE     @not_flame
    JSR     PROC_BOWSER_FLAME           ; moved and drawn, no collision off the screen
    JMP     OFFSCREEN_BOUNDS
@not_flame:
    CMP     #FIRST_FIREBAR
    BCC     @not_firebar
    CMP     #LAST_FIREBAR + 1
    BCS     @not_firebar
    JSR     PROC_FIREBAR                ; RunFirebarObj
    JMP     OFFSCREEN_BOUNDS
@not_firebar:
    CMP     #FIRST_LARGE_PLATFORM
    BCC     @normal
    CMP     #FIRST_SMALL_PLATFORM
    BCC     @large
    JMP     wide_run_small_platform
@large:
    JMP     wide_run_large_platform
@normal:
    LDA     #$00
    STA     ENEMY_SPR_ATTR,x
    JSR     GET_OFFSCREEN_BITS
    JSR     RELATIVE_POSITION
    JSR     ENEMY_GFX
    JSR     GET_BOUND_BOX
    JSR     ENEMY_BG_COLLISION
    LDY     TIMER_CONTROL
    BNE     @still
    JSR     ENEMY_MOVEMENT
@still:
    JMP     OFFSCREEN_BOUNDS

; The game's frame of a large platform (RunLargePlatform) without its collision with Mario.
wide_run_large_platform:
    JSR     GET_OFFSCREEN_BITS
    JSR     RELATIVE_POSITION
    LDA     TIMER_CONTROL
    BNE     @still
    JSR     LARGE_PLATFORM_SUBS
@still:
    JSR     RELATIVE_POSITION
    JSR     DRAW_LARGE_PLATFORM
    JMP     OFFSCREEN_BOUNDS

; The game's frame of a small platform (RunSmallPlatform) without its collision with Mario.
wide_run_small_platform:
    JSR     GET_OFFSCREEN_BITS
    JSR     RELATIVE_POSITION
    JSR     RELATIVE_POSITION
    JSR     DRAW_SMALL_PLATFORM
    JSR     MOVE_SMALL_PLATFORM
    JMP     OFFSCREEN_BOUNDS

; WV_HI6 to the extension for the six sprites at OAM offset Y.
wide_put_high:
    LDA     WV_HI6
    HIGH_STA 0
    LDA     WV_HI6+1
    HIGH_STA 4
    LDA     WV_HI6+2
    HIGH_STA 8
    LDA     WV_HI6+3
    HIGH_STA 12
    LDA     WV_HI6+4
    HIGH_STA 16
    LDA     WV_HI6+5
    HIGH_STA 20
    RTS

; WV_HI6 for six sprites side by side from the object's x (WV_T0/T1), 8 pixels apart; with
; WV_T2 = 3, three side by side twice (a small platform).
wide_row_high:
    LDA     WV_T0
    STA     WV_T3
    LDA     WV_T1
    LDY     #0
@sprite:
    STA     WV_HI6,y
    PHA
    LDA     WV_T3
    CLC
    ADC     #8
    STA     WV_T3
    PLA
    ADC     #0
    INY
    CPY     WV_T2
    BNE     @sprite
    CPY     #6
    BEQ     @done
    LDA     WV_HI6                      ; the second row of a small platform
    STA     WV_HI6+3
    LDA     WV_HI6+1
    STA     WV_HI6+4
    LDA     WV_HI6+2
    STA     WV_HI6+5
@done:
    RTS

; A large platform's sprites (DrawLargePlatform, $E60A, in place of JSR GetXOffscreenBits, X the
; slot + 1): within the wide view, its six sprites get their high byte and none is hidden.
wide_large_platform_bits:
    DEX
    LDA     WV_ON
    BEQ     @native
    JSR     wide_in_view
    BCC     @native
    LDA     #6
    STA     WV_T2
    JSR     wide_row_high
    INC     WV_SHOWN
    LDY     ENEMY_SPR_DATA,x
    JSR     wide_put_high
    INX
    LDA     #0
    RTS
@native:
    LDA     #0
    STA     WV_SHOWN
    INX
    JMP     GET_X_OFFSCREEN_BITS

; A small platform's sprites (DrawSmallPlatform, $EDB3, in place of LDA Enemy_OffscreenBits, Y the
; OAM offset): within the wide view, its sprites get their high byte and none is hidden
; horizontally.
wide_small_platform_bits:
    LDX     OBJECT_OFFSET
    LDA     #0
    STA     WV_SHOWN
    TYA
    PHA
    LDA     WV_ON
    BEQ     @native
    JSR     wide_in_view
    BCC     @native
    LDA     #3
    STA     WV_T2
    JSR     wide_row_high
    INC     WV_SHOWN
    PLA
    TAY
    JSR     wide_put_high
    LDA     ENEMY_OFFSCREEN
    AND     #$F1
    RTS
@native:
    PLA
    TAY
    LDA     ENEMY_OFFSCREEN
    RTS

; ---------------------------------------------------------------------------- ;
; Firebars. The game draws a firebar's parts at its centre's 8-bit screen x plus each part's offset,
; hides the parts that wrapped, skips a firebar off the screen, and checks each part against Mario
; with those 8-bit coordinates. Within the wide view a firebar is drawn, each part getting the high
; byte of its true x (the centre's 16-bit x plus the offset, signed), shown when within the view;
; a part off the screen does not touch Mario.

; ProcFirebar ($CD3F, in place of LDA Enemy_OffscreenBits; X the slot): within reach of the wide
; view, the firebar is not skipped.
wide_firebar_bits:
    LDA     #0
    STA     WV_SHOWN
    STA     WV_FB_OFF
    LDA     WV_ON
    BEQ     @native
    JSR     wide_firebar_near
    BCC     @native
    INC     WV_SHOWN
    LDA     ENEMY_OFFSCREEN
    AND     #$F7
    RTS
@native:
    LDA     ENEMY_OFFSCREEN
    RTS

; C set when the firebar X's centre is within FIREBAR_RADIUS of the wide view; its 16-bit x on the
; screen in WV_T0/T1.
wide_firebar_near:
    SEC
    LDA     ENEMY_X,x
    SBC     SCREEN_X
    STA     WV_T0
    LDA     ENEMY_PAGE,x
    SBC     SCREEN_PAGE
    STA     WV_T1
    BEQ     @near
    CMP     #$01
    BEQ     @right
    CMP     #$FF
    BNE     @far
    LDA     WV_T0                       ; left: x + RADIUS + M >= 0
    CLC
    ADC     #FIREBAR_RADIUS
    BCS     @near
    ADC     WV_M
    RTS
@right:
    LDA     WV_T0                       ; right: x - 256 < M + RADIUS
    SEC
    SBC     #FIREBAR_RADIUS
    BCC     @near
    CMP     WV_M
    BCS     @far
@near:
    SEC
    RTS
@far:
    CLC
    RTS

; The firebar's centre (ProcFirebar, $CD85, in place of LDA #$01 / STA $00; Y its OAM offset): the
; high byte of its sprite, whether it is off the screen.
wide_firebar_center:
    LDA     WV_ON                       ; the option off: the game's own instructions
    BEQ     @native
    TXA
    PHA
    LDX     OBJECT_OFFSET
    JSR     wide_firebar_near
    LDA     #0
    JSR     wide_firebar_part
    PLA
    TAX
@native:
    LDA     #$01
    STA     $00
    RTS

; A part of a firebar (DrawFirebar_Collision, $CDD4, in place of the test of its distance from the
; centre; A its 8-bit x, Y its OAM offset): C clear when it shows (within the wide view).
wide_firebar_ball:
    STA     WV_T2
    LDA     WV_ON
    BNE     @wide
    LDA     WV_T2                       ; the option off: the game's test, its distance from the
    CMP     ENEMY_REL_X                 ; centre under $59
    BCS     @past
    LDA     ENEMY_REL_X
    SEC
    SBC     WV_T2
    JMP     @distance
@past:
    SEC
    SBC     ENEMY_REL_X
@distance:
    CMP     #$59
    RTS
@wide:
    TXA
    PHA
    LDX     OBJECT_OFFSET
    JSR     wide_firebar_near
    LDA     WV_T2                       ; the part's offset from the centre, signed
    SEC
    SBC     ENEMY_REL_X
    JSR     wide_firebar_part
    PLA
    TAX
    LDA     WV_T1                       ; within the view: -M-8 <= x < 256+M
    BEQ     @shown
    CMP     #$01
    BEQ     @right
    CMP     #$FF
    BNE     @hidden
    LDA     WV_T0
    CLC
    ADC     #8
    BCS     @shown
    ADC     WV_M
    BCS     @shown
    BCC     @hidden
@right:
    LDA     WV_T0
    CMP     WV_M
    BCS     @hidden
@shown:
    CLC
    RTS
@hidden:
    SEC
    RTS

; Adds the signed offset A to the centre's x (WV_T0/T1), gives the part's sprite (OAM offset Y) its
; high byte (kept in WV_HI6 too for one of the slot's six), and WV_FB_OFF whether it is off the
; screen.
wide_firebar_part:
    STA     WV_T3
    CLC
    ADC     WV_T0
    STA     WV_T0
    LDA     WV_T3
    AND     #$80                        ; the sign, extended
    BEQ     @positive
    LDA     #$FF
@positive:
    ADC     WV_T1
    STA     WV_T1
    HIGH_STA 0
    BEQ     @on_screen
    LDA     #1
@on_screen:
    STA     WV_FB_OFF
    TYA                                 ; one of the slot's own six sprites: kept for the reserve
    SEC
    SBC     ENEMY_SPR_DATA,x
    BCC     @done
    CMP     #24
    BCS     @done
    LSR
    LSR
    STA     WV_T3
    TYA
    PHA
    LDY     WV_T3
    LDA     WV_T1
    STA     WV_HI6,y
    PLA
    TAY
@done:
    RTS

; FirebarCollision ($CE0D, in place of LDA StarInvincibleTimer): a part off the screen does not
; touch Mario, as if he had a star.
wide_firebar_hurts:
    LDA     WV_FB_OFF
    ORA     STAR_TIMER
    RTS

; The six sprites the game drew for slot X go to entry Y's place in the second page, with their
; high bytes; they are hidden in the first.
wide_entry_sprites:
    LDA     ENEMY_SPR_DATA,x
    STA     WV_T0
    JSR     wide_entry_oam
    STX     WV_T1
    LDY     WV_T0
    LDA     #24
    STA     WV_COUNT
@copy:
    LDA     SPRITES,y
    STA     EXTRA_OAM,x
    INY
    INX
    DEC     WV_COUNT
    BNE     @copy
    LDY     WV_T0
    LDA     #$F8
    STA     SPRITES,y
    STA     SPRITES+4,y
    STA     SPRITES+8,y
    STA     SPRITES+12,y
    STA     SPRITES+16,y
    STA     SPRITES+20,y
    LDX     WV_T1
    LDY     #0
@high:
    LDA     WV_SHOWN
    BEQ     @hidden
    LDA     WV_HI6,y
@hidden:
    STA     EXTRA_HIGH,x
    LDA     WV_TINT                     ; its flags: bit 0 the "asleep" tint
    STA     EXTRA_HIGH+1,x
    INX
    INX
    INX
    INX
    INY
    CPY     #6
    BNE     @high
    RTS

; Entry Y's sprites hidden in the second page.
wide_hide_entry:
    JSR     wide_entry_oam
    LDA     #$F8
    STA     EXTRA_OAM,x
    STA     EXTRA_OAM+4,x
    STA     EXTRA_OAM+8,x
    STA     EXTRA_OAM+12,x
    STA     EXTRA_OAM+16,x
    STA     EXTRA_OAM+20,x
    RTS

; Slot X's enemy set aside in WV_SAVE, and put back.
wide_save_slot:
    EACH_FIELD TO_SAVE
    RTS
wide_restore_slot:
    EACH_FIELD FROM_SAVE
    RTS

; X = 24 Y: entry Y's group of six sprites in the second page (Y 0-9); A lost.
wide_entry_oam:
    TYA
    ASL
    ASL
    ASL
    STA     WV_T4                       ; 8 Y
    ASL                                 ; 16 Y, C clear
    ADC     WV_T4
    TAX
    RTS

; The reserve belongs to one area and goes forward with the screen: another area, or the screen
; back (Mario restarting, a castle loop), empties it.
wide_reserve_check:
    LDA     AREA_DATA
    CMP     WV_AREA
    BNE     @clear
    LDA     AREA_DATA+1
    CMP     WV_AREA+1
    BNE     @clear
    LDA     SCREEN_X
    CMP     WV_SCREEN+1
    LDA     SCREEN_PAGE
    SBC     WV_SCREEN
    BPL     @keep
@clear:
    JSR     wide_memo_clear
    LDA     #0
    LDY     #RES_COUNT - 1
@empty:
    STA     RES_FLAG,y
    DEY
    BPL     @empty
    LDA     AREA_DATA
    STA     WV_AREA
    LDA     AREA_DATA+1
    STA     WV_AREA+1
@keep:
    LDA     SCREEN_PAGE
    STA     WV_SCREEN
    LDA     SCREEN_X
    STA     WV_SCREEN+1
    RTS

; ---------------------------------------------------------------------------- ;
; Previews: the enemies of the area's list the game has not created yet, within the wide view
; past the screen's right edge, shown standing where they will appear (as still as the game's own
; drawing leaves them: an animation, no movement). The list is read ahead as the game reads it
; (ProcessEnemyData: the page control rows $0F, the next-page bit, the area pointer rows $0E, the
; hard mode bit), without being consumed; the game creates each one when it would anyway. A group
; ($37-$3E: 2 or 3 Goombas or Koopas) appears at the screen's right edge when its record comes 48
; pixels near: shown 48 pixels before the record, 24 pixels apart. Each is drawn by the game's own
; routines in a free or borrowed slot, its sprites going to the extension's second page.

PREVIEW_ENTRIES = 16            ; list entries read ahead at most

wide_previews:
    LDA     #0
    STA     WV_P_COUNT
    LDY     #RES_COUNT - 1
@unmark:
    STA     WV_PV,y
    DEY
    BPL     @unmark
    LDA     ENEMY_DATA_OFFSET
    STA     WV_P_OFF
    LDA     ENEMY_PAGE_LOC
    STA     WV_P_PAGE
    LDA     ENEMY_PAGE_SEL
    STA     WV_P_SEL
    LDA     SCREEN_X                    ; the wide view's right edge: left edge + 256 + M
    CLC
    ADC     WV_M
    STA     WV_P_LIM
    LDA     SCREEN_PAGE
    ADC     #1
    STA     WV_P_LIM+1
    LDA     #PREVIEW_ENTRIES
    STA     WV_P_LEFT
@entry:
    LDY     WV_P_OFF
    LDA     (ENEMY_DATA),y
    CMP     #$FF
    BNE     @record
@done:
    JMP     wide_previews_hide
@record:
    STA     WV_P_B0
    INY
    LDA     (ENEMY_DATA),y
    STA     WV_P_B1
    BPL     @row                        ; the next-page bit, once
    LDA     WV_P_SEL
    BNE     @row
    INC     WV_P_SEL
    INC     WV_P_PAGE
@row:
    LDA     WV_P_B0
    AND     #$0F
    CMP     #$0F
    BNE     @not_page
    LDA     WV_P_SEL                    ; page control: the page, unless just set
    BNE     @page_set
    LDA     WV_P_B1
    AND     #$3F
    STA     WV_P_PAGE
@page_set:
    LDA     #1
    STA     WV_P_SEL
    LDA     #2
    BNE     @advance_kept
@not_page:
    CMP     #$0E
    BNE     @enemy
    LDA     #3                          ; an area pointer: skipped
    BNE     @advance
@enemy:
    ; Not yet created: from the screen's right edge on (the game skips those behind it).
    LDA     WV_P_B0
    AND     #$F0
    STA     WV_P_X
    CMP     SCREEN_RIGHT_X
    LDA     WV_P_PAGE
    SBC     SCREEN_RIGHT_PAGE
    BCC     @next2
    ; Beyond the wide view: neither it nor the next ones show.
    LDA     WV_P_X
    CMP     WV_P_LIM
    LDA     WV_P_PAGE
    SBC     WV_P_LIM+1
    BCS     @done
    LDA     WV_P_B1                     ; hard mode only
    AND     #$40
    BEQ     @kind
    LDA     SECONDARY_HARD
    BEQ     @next2
@kind:
    JSR     wide_preview_record
@next2:
    LDA     #2
@advance:
    LDX     #0
    STX     WV_P_SEL
@advance_kept:
    CLC
    ADC     WV_P_OFF
    STA     WV_P_OFF
    DEC     WV_P_LEFT
    BEQ     @last
    JMP     @entry
@last:
    JMP     wide_previews_hide

; The enemy (or group) of the record in WV_P_B0/B1 at WV_P_PAGE:WV_P_X.
wide_preview_record:
    LDA     #0
    STA     WV_P_SINGLE
    LDA     WV_P_B1
    AND     #$3F
    CMP     #$37
    BCC     @single
    CMP     #$3F
    BCS     @single
    ; A group: Goombas ($37-$3A) or Koopas ($3B-$3E), 2 or 3 (bit 0), low or high (bit 1).
    SEC
    SBC     #$37
    STA     WV_T0
    LDY     #$00                        ; green Koopa
    CMP     #$04
    BCS     @group_kind
    LDY     #GOOMBA
    LDA     PRIMARY_HARD
    BEQ     @group_kind
    LDY     #BUZZY_BEETLE
@group_kind:
    STY     WV_P_ID
    LDY     #$B8                        ; y $B0 or $70, plus the 8 the game adds
    LDA     WV_T0
    AND     #$02
    BEQ     @group_y
    LDY     #$78
@group_y:
    STY     WV_P_Y
    LDA     WV_T0
    AND     #$01
    CLC
    ADC     #2
    STA     WV_P_N
    SEC                                 ; the first 48 pixels before the record
    LDA     WV_P_X
    SBC     #48
    STA     WV_P_EX
    LDA     WV_P_PAGE
    SBC     #0
    STA     WV_P_EPAGE
    LDA     WV_P_OFF                    ; created ahead already: its enemies are the reserve's
    JSR     wide_memo_find
    BCC     @group_new
    RTS
@group_new:
    LDA     WV_ACTIVE
    BEQ     @group_one
    JSR     wide_group_ahead
    BCC     @group_one
    RTS
@group_one:
    JSR     wide_preview_one
    LDA     WV_P_EX
    CLC
    ADC     #24
    STA     WV_P_EX
    LDA     WV_P_EPAGE
    ADC     #0
    STA     WV_P_EPAGE
    DEC     WV_P_N
    BNE     @group_one
    RTS
@single:
    CMP     #GOOMBA                     ; a Goomba is a Buzzy Beetle in primary hard mode
    BNE     @single_kind
    LDY     PRIMARY_HARD
    BEQ     @single_kind
    LDA     #BUZZY_BEETLE
@single_kind:
    STA     WV_P_ID
    LDA     #1
    STA     WV_P_SINGLE
    LDA     WV_P_B0                     ; row * 16, plus the 8 the game adds to enemies ($00-$14)
    ASL
    ASL
    ASL
    ASL
    LDY     WV_P_ID
    CPY     #$15
    BCS     @y
    CLC
    ADC     #8
@y:
    STA     WV_P_Y
    LDA     WV_P_X
    STA     WV_P_EX
    LDA     WV_P_PAGE
    STA     WV_P_EPAGE
    ; fall through

; One enemy of kind WV_P_ID at WV_P_EPAGE:WV_P_EX, y WV_P_Y, drawn still in the next preview
; group of the second page (a kind the reserve keeps only).
wide_preview_one:
    LDA     WV_P_SINGLE
    BEQ     @preview
    LDA     WV_P_OFF                    ; created ahead already: the reserve draws it (or it is gone)
    JSR     wide_memo_find
    BCC     @not_ahead
    RTS
@not_ahead:
    LDA     WV_ACTIVE
    BEQ     @preview
    LDA     WV_P_ID
    CMP     #LAST_SHORT_FIREBAR + 1
    BCC     @not_long
    CMP     #LAST_FIREBAR + 1
    BCS     @not_long
    JMP     wide_long_firebar
@not_long:
    JSR     wide_ahead_kind
    BCC     @preview
    JSR     wide_find_place
    BCC     @preview
    JSR     wide_find_entry
    BCC     @preview
    JSR     wide_make_ahead
    BCC     @preview
    JMP     wide_memo_note              ; the record, its enemy in entry WV_NEW
@preview:
    LDA     WV_P_ID
    JSR     wide_reserved
    BCS     @kept
@skip:
    RTS
@kept:
    JSR     wide_preview_group          ; a free entry's group for it this frame, or none
    BCC     @skip
@drawn:
    LDX     #ENEMY_SLOTS - 1            ; a free slot, or slot 4 borrowed
@slot:
    LDA     ENEMY_FLAG,x
    BEQ     @free
    DEX
    BPL     @slot
    LDX     #ENEMY_SLOTS - 1
    JSR     wide_save_slot
    LDA     #1
    BNE     @borrowed
@free:
    LDA     #0
@borrowed:
    STA     WV_BORROW
    STX     WV_SLOT
    LDA     #1
    STA     ENEMY_FLAG,x
    STA     ENEMY_Y_HIGH,x
    LDA     WV_P_ID
    STA     ENEMY_ID,x
    LDY     #0                          ; a red Koopa walks in state 1
    CMP     #RED_KOOPA
    BNE     @state
    INY
@state:
    TYA
    STA     ENEMY_STATE,x
    STA     ENEMY_SPR_ATTR,x
    LDA     #2                          ; facing left
    STA     ENEMY_MOVING_DIR,x
    LDA     WV_P_EPAGE
    STA     ENEMY_PAGE,x
    LDA     WV_P_EX
    STA     ENEMY_X,x
    LDA     WV_P_Y
    STA     ENEMY_Y,x
    STX     OBJECT_OFFSET
    JSR     GET_OFFSCREEN_BITS
    JSR     RELATIVE_POSITION
    LDA     WV_P_ID
    CMP     #FIRST_FIREBAR
    BCC     @enemy
    CMP     #LAST_FIREBAR + 1
    BCS     @platform
    JSR     PROC_FIREBAR
    JMP     @drawn_copy
@platform:
    CMP     #FIRST_LARGE_PLATFORM
    BCC     @enemy
    CMP     #FIRST_SMALL_PLATFORM
    BCC     @large
    JSR     DRAW_SMALL_PLATFORM
    JMP     @drawn_copy
@large:
    JSR     DRAW_LARGE_PLATFORM
    JMP     @drawn_copy
@enemy:
    JSR     ENEMY_GFX
    LDA     WIDE_OPTIONS                ; an asleep enemy: grey with the option
    AND     #OPT_TINT
    BEQ     @drawn_copy
    LDA     #1
    STA     WV_TINT
@drawn_copy:
    LDY     WV_P_GROUP
    LDX     WV_SLOT
    JSR     wide_entry_sprites
    LDA     #0
    STA     WV_TINT
    LDX     WV_SLOT
    LDA     WV_BORROW
    BEQ     @release
    JSR     wide_restore_slot
    JMP     @counted
@release:
    LDA     #0
    STA     ENEMY_FLAG,x
    STA     ENEMY_STATE,x
@counted:
    INC     WV_P_COUNT
    RTS

; C set when kind A is created ahead: a kind the reserve keeps among the enemies ($00-$14), not the
; Spiny ($12, whose initialisation starts a frenzy), and the short firebars ($1B-$1E: they turn in
; the reserve, the game takes them at their angle). The platforms stay previews.
wide_ahead_kind:
    CMP     #$15
    BCC     @enemy
    CMP     #FIRST_FIREBAR
    BCC     @no
    CMP     #LAST_SHORT_FIREBAR + 1
    BCS     @no
    SEC
    RTS
@enemy:
    CMP     #$12
    BEQ     @no
    JMP     wide_reserved
@no:
    CLC
    RTS

; The lowest free entry of the reserve no preview took this frame, in WV_NEW: C set when one.
wide_find_entry:
    LDY     #0
@entry:
    LDA     RES_FLAG,y
    ORA     WV_PV,y
    BEQ     @found_entry
    INY
    CPY     #RES_COUNT
    BCC     @entry
    CLC
    RTS
@found_entry:
    STY     WV_NEW
    SEC
    RTS

; How many entries wide_find_entry could give, in A.
wide_free_entries:
    LDA     #0
    STA     WV_T4
    LDY     #RES_COUNT - 1
@count:
    LDA     RES_FLAG,y
    ORA     WV_PV,y
    BNE     @taken
    INC     WV_T4
@taken:
    DEY
    BPL     @count
    LDA     WV_T4
    RTS

; A free place of the memo, in WV_NEW_TK: C set when one.
wide_find_place:
    LDY     #TK_COUNT - 1
@place:
    LDA     WV_TK_USED,y
    BEQ     @found_place
    DEY
    BPL     @place
    CLC
    RTS
@found_place:
    STY     WV_NEW_TK
    SEC
    RTS

; The record at hand in the memo (WV_NEW_TK): its enemy in entry A + 1 (0: a group, its enemies
; on their own).
wide_memo_note:
    LDA     WV_NEW
    CLC
    ADC     #1
wide_memo_note_a:
    LDY     WV_NEW_TK
    STA     WV_TK_ENT,y
    LDA     #1
    STA     WV_TK_USED,y
    LDA     WV_P_OFF
    STA     WV_TK_OFF,y
    RTS

; A group's enemies (WV_P_N of kind WV_P_ID from WV_P_EPAGE:WV_P_EX, 24 pixels apart, y WV_P_Y)
; created ahead together, each in an entry, when the memo has a place and the reserve an entry for
; each: C set then. The game's creation of the group consumes it without enemies (wide_group); its
; enemies take the game's slots on their own once within its range.
wide_group_ahead:
    JSR     wide_find_place
    BCC     @no
    JSR     wide_free_entries
    CMP     WV_P_N
    BCC     @no
    LDA     WV_P_N
    STA     WV_P_LEFT_N
@one:
    JSR     wide_find_entry
    JSR     wide_make_ahead
    LDA     WV_P_EX
    CLC
    ADC     #24
    STA     WV_P_EX
    LDA     WV_P_EPAGE
    ADC     #0
    STA     WV_P_EPAGE
    DEC     WV_P_LEFT_N
    BNE     @one
    LDA     #0
    JSR     wide_memo_note_a
    SEC
    RTS
@no:
    CLC
    RTS

; The game's creation of a group (HandleGroupEnemies, $C71B, jumped to, in place of LDY #$00 /
; SEC / SBC #$37; A the record's kind): a group created ahead is consumed without enemies.
wide_group:
    STA     WV_T2
    LDA     ENEMY_DATA_OFFSET
    JSR     wide_memo_find
    BCC     @game
    LDA     #0
    STA     WV_TK_USED,y
    PLA
    PLA
    JMP     INC_2B
@game:
    LDA     WV_T2
    LDY     #$00
    SEC
    SBC     #$37
    RTS

; The enemy of the record at hand (WV_P_ID at WV_P_EPAGE:WV_P_EX, y WV_P_Y) created ahead, as the
; game creates it (ProcessEnemyData then InitEnemyObject) in a free slot or slot 4 borrowed, drawn
; this frame in its entry's group, then kept in entry WV_NEW, where it plays: C set, else C clear
; (its initialisation took it back).
wide_make_ahead:
    LDX     #ENEMY_SLOTS - 1
@slot:
    LDA     ENEMY_FLAG,x
    BEQ     @free
    DEX
    BPL     @slot
    LDX     #ENEMY_SLOTS - 1
    JSR     wide_save_slot
    LDA     #1
    BNE     @borrowed
@free:
    LDA     #0
@borrowed:
    STA     WV_BORROW
    STX     WV_SLOT
    LDA     #0                          ; as EraseEnemyObject leaves a slot
    STA     ENEMY_STATE,x
    STA     ENEMY_INTERVAL_TIMER,x
    STA     SHELL_CHAIN,x
    STA     ENEMY_SPR_ATTR,x
    STA     ENEMY_FRAME_TIMER,x
    LDA     #2                          ; facing left, towards the screen
    STA     ENEMY_MOVING_DIR,x
    LDA     WV_P_EPAGE
    STA     ENEMY_PAGE,x
    LDA     WV_P_EX
    STA     ENEMY_X,x
    LDA     #1
    STA     ENEMY_Y_HIGH,x
    LDA     WV_P_Y                      ; the row's y: InitEnemyObject adds the 8 again to
    LDY     WV_P_ID                     ; the enemies ($00-$14)
    CPY     #$15
    BCS     @y
    SEC
    SBC     #8
@y:
    STA     ENEMY_Y,x
    LDA     WV_P_ID
    STA     ENEMY_ID,x
    LDA     #1
    STA     ENEMY_FLAG,x
    STX     OBJECT_OFFSET
    JSR     INIT_ENEMY
    LDX     WV_SLOT
    LDA     ENEMY_FLAG,x                ; its initialisation took it back: nothing
    BNE     @made
    JMP     @back
@made:
    STX     OBJECT_OFFSET
    JSR     GET_OFFSCREEN_BITS
    JSR     RELATIVE_POSITION
    JSR     ENEMY_GFX
    LDX     WV_SLOT
    LDY     WV_NEW
    JSR     wide_entry_sprites
    LDX     WV_SLOT
    LDY     WV_NEW
    EACH_FIELD TO_ENTRY
    JSR     wide_slot_back
    SEC
    RTS
@back:
    JSR     wide_slot_back
    CLC
    RTS

; The slot an enemy was made in given back: restored when borrowed, freed otherwise.
wide_slot_back:
    LDX     WV_SLOT
    LDA     WV_BORROW
    BEQ     @release
    JMP     wide_restore_slot
@release:
    LDA     #0
    STA     ENEMY_FLAG,x
    STA     ENEMY_STATE,x
    RTS

; A long firebar ($1F-$22, two of the game's slots: InitLongFirebar duplicates it) entering the
; wide view: made ahead in the game's slots, as the game makes it, when four slots are free at
; least (two left for the other enemies) and the memo has a place; the game's own creation of
; its record then consumes it without one (wide_create). It turns there, drawn by the firebars'
; hooks, kept within the wide view (wide_too_far). Else nothing: the game makes it at its range.
wide_long_firebar:
    JSR     wide_find_place
    BCC     @no
    LDA     #0
    STA     WV_T4
    LDX     #ENEMY_SLOTS - 1
@count:
    LDA     ENEMY_FLAG,x
    BNE     @taken
    INC     WV_T4
    STX     WV_SLOT
@taken:
    DEX
    BPL     @count
    LDA     WV_T4
    CMP     #4
    BCC     @no
    LDX     WV_SLOT
    LDA     #0
    STA     ENEMY_STATE,x
    STA     ENEMY_INTERVAL_TIMER,x
    STA     SHELL_CHAIN,x
    STA     ENEMY_SPR_ATTR,x
    STA     ENEMY_FRAME_TIMER,x
    LDA     WV_P_EPAGE
    STA     ENEMY_PAGE,x
    LDA     WV_P_EX
    STA     ENEMY_X,x
    LDA     #1
    STA     ENEMY_Y_HIGH,x
    LDA     WV_P_Y
    STA     ENEMY_Y,x
    LDA     WV_P_ID
    STA     ENEMY_ID,x
    LDA     #1
    STA     ENEMY_FLAG,x
    STX     OBJECT_OFFSET
    JSR     INIT_ENEMY
    LDA     #0                          ; in the memo without an entry: the game's slots hold it
    JSR     wide_memo_note_a
@no:
    RTS

; The previews' groups are those of free entries, hidden at the start of the frame by the
; reserve's run: nothing left to hide.
wide_previews_hide:
    RTS

; A group for a preview this frame: the highest free entry not taken by another preview (the
; enemies created ahead take the lowest), in WV_P_GROUP; C clear when there is none.
wide_preview_group:
    LDY     #RES_COUNT - 1
@look:
    LDA     RES_FLAG,y
    ORA     WV_PV,y
    BEQ     @found
    DEY
    BPL     @look
    CLC
    RTS
@found:
    LDA     #1
    STA     WV_PV,y
    STY     WV_P_GROUP
    SEC
    RTS

;---------------------------------------------------------------------------- ;
; The level selector (option bit 0): the game's hidden world selection (B on the title screen,
; otherwise open once the game is beaten) through every level, 1-1 to 8-4, shown in place of the
; title screen's "1-1"; it does not turn the second quest on as the hidden one does.

; ChkWorldSel ($826C, in place of LDX WorldSelectEnableFlag): Z clear when the selector is on;
; A (the buttons) kept.
wide_select_on:
    PHA
    LDA     WIDE_OPTIONS
    AND     #OPT_LEVEL_SELECT
    TAX
    PLA
    CPX     #0
    RTS

; IncWorldSel ($829C, jumped to in place of LDX WorldSelectNumber): the next level.
wide_next_level:
    LDX     WV_LEVEL
    INX
    TXA
    AND     #31
    STA     WV_LEVEL
    LSR
    LSR
    STA     WORLD_NUMBER
    STA     OFF_WORLD
    TAY
    LDA     WV_LEVEL
    AND     #3
    STA     LEVEL_NUMBER
    STA     OFF_LEVEL
    BEQ     @area                       ; level 1: area 0
    CPY     #2                          ; worlds 1, 2, 4 and 7 (Y 0, 1, 3, 6): level 2 starts
    BCC     @entrance                   ; with an entrance area
    CPY     #3
    BEQ     @entrance
    CPY     #6
    BNE     @area
@entrance:
    CLC
    ADC     #1
@area:
    STA     AREA_NUMBER
    STA     OFF_AREA
    LDA     #6                          ; "w-l" at $2073
    STA     VRAM_BUFFER1
    LDA     #$20
    STA     VRAM_BUFFER1+1
    LDA     #$73
    STA     VRAM_BUFFER1+2
    LDA     #3
    STA     VRAM_BUFFER1+3
    LDY     WORLD_NUMBER
    INY
    STY     VRAM_BUFFER1+4
    LDA     #DASH_TILE
    STA     VRAM_BUFFER1+5
    LDY     LEVEL_NUMBER
    INY
    STY     VRAM_BUFFER1+6
    LDA     #0
    STA     VRAM_BUFFER1+7
    JMP     NULL_JOYPAD

; ---------------------------------------------------------------------------- ;
; Invincibility (option bit 1, a testing aid): InjurePlayer ($D92C, in place of LDA InjuryTimer)
; finds the injury timer running. Falling off the screen and the time running out still kill.
wide_injury:
    LDA     WIDE_OPTIONS
    AND     #OPT_INVINCIBLE
    ORA     INJURY_TIMER
    RTS

wide_end:
.ifdef PACK
.assert wide_end <= $4000, error, "widescreen code past the zone fantôme"
.else
.assert wide_end <= $8000, error, "widescreen code past the window"
.endif
```

### B. `tools/build.py`

```python
"""Builds the Super Mario Bros. (World) widescreen hack (advanced mode) and its BPS patch.

Usage: python -I tools/build.py <Super Mario Bros. (World).nes> [out.bps]
       python -I tools/build.py <Super Mario Bros. (World) or (Europe).nes> --pack <out.zxpk> [--ntsc]

1. Assembles src/wide.s (ca65 + ld65, run through WSL when not on the PATH) for $5800: a 16 KiB
   PRG bank added after the game's 32 KiB, which the widescreen extension's PRG window shows at
   $5800-$5FFF (Zaxnes opens it at power-on for this patch: the game has no room left for the
   code that would). NROM maps the first 32 KiB at $8000-$FFFF, so the game runs as it was.
2. Writes the hooks into the game's PRG-ROM, each checked against the bytes it replaces.
3. Writes build/smb1wide.nes (header: 3 PRG banks) and, if asked, the BPS patch (data without
   iNES header; the CHR-ROM, moved after the new bank, is copied from the player's ROM).

With --pack, a Zaxnes hack pack, format 2, instead, written by Zaxnes' shared builder
(tools/hackpack.py of Zaxnes, its folder in the environment variable ZAXNES_TOOLS): NROM, CNROM
and MMC3 (ROM hacks of the same code on those), each hook a 16 KiB bank and a CPU address, the ROM
keeping its size. src/wide.s is assembled with -D PACK for $2000: the zone fantôme, which Zaxnes
shows to instruction fetches from power-on (widescreen fantôme: 8 KiB of code, the extension's
registers and RAM at $5000-$5FFF); the
settings are made from the NMI's call of UpdateTopScore instead of its start. The widescreen is
in two groups, "core" (Base: the enemies' sprites, the platforms and the firebars in the margins)
and "enemies" (Enemies in the margins: the reserve and the previews), each with checks of the
game's code the hack relies on. The aids are components of their own, applied by Zaxnes while
their option is on, with or without the widescreen: "level_select" (the title screen's selector,
its code in the zone with the widescreen's) and "invincible" (LDA #$02, the injury timer found
running). A pack per build whose code moved: the World one (the
PlayChoice-10's too) and Europe's (-D EUROPE, PAL; --ntsc: the same for the ROMs of its code whose
header says NTSC).
"""

import os
import shutil
import subprocess
import sys
import zlib

SOURCE_CRC = 0xD445F698
EUROPE = 0x9A2DB086
PRG_SIZE = 0x8000
CHR_SIZE = 0x2000
BANK_SIZE = 0x4000
CODE_START = 0x5800

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

BCS, BCC, BEQ, BNE = 0xB0, 0x90, 0xF0, 0xD0
NOP = 0xEA


def jsr(target):
    return bytes([0x20, target & 0xFF, target >> 8])


def jmp(target):
    return bytes([0x4C, target & 0xFF, target >> 8])


def branch(opcode, at, target):
    offset = target - (at + 2)
    assert -128 <= offset <= 127, (hex(at), hex(target))
    return bytes([opcode, offset & 0xFF])


def hooks(sym):
    """The patches of the game's PRG-ROM: (address, original bytes, new bytes)."""
    out = []

    def put(address, original, new):
        original = bytes.fromhex(original)
        new = bytes(new) + bytes([NOP]) * (len(original) - len(new))
        assert len(new) == len(original), hex(address)
        out.append((address, original, new))

    if 'wide_frame' in sym:
        # The NMI's call of UpdateTopScore: the extension's settings for the frame first.
        put(0x80ED, '20 97 8f', jsr(sym['wide_frame']))
    else:
        # NMI: the extension's settings for the frame (LDA Mirror_PPU_CTRL_REG1 done there).
        put(0x8082, 'ad 78 07', jsr(sym['wide_nmi']))
    # The sprites' high bytes kept for the pause, in the free time before the status bar's split.
    put(0x8144, 'ad 76 07', jsr(sym['wide_pause_highs']))
    # An enemy's sprites: shown in the margins (SprObjectOffscrChk).
    put(0xEB64, 'a6 08 ad d1 03', jsr(sym['wide_enemy_sprites']))
    # The reserve: enemies too far for the game kept within the margins, run each frame.
    put(0xD6D2, '20 98 c9', jsr(sym['wide_too_far']))
    put(0xAEFE, '20 24 b6', jsr(sym['wide_reserve']))
    # The game's creation of a single enemy: a record created ahead takes the reserve's enemy.
    put(0xC208, '95 16 a9 01 95 0f 20 26 c2', jsr(sym['wide_create']))
    # An enemy's terrain past the columns the game holds: the host's (the extension's port).
    put(0xE41B, 'b1 06 85 03', jsr(sym['wide_terrain']))
    # Objects made at the screen's right edge: the reserve's kinds at the wide view's edge.
    put(0xC5D8, '95 cf ad 1d 07 18 69 20 95 87 ad 1b 07 69 00 95 6e', jsr(sym['wide_right_extent']))
    # Bowser made facing left with the margins on (the game's $DF faces right for a few frames).
    put(0xC55C, 'a9 df 8d 90 07 95 46', jsr(sym['wide_bowser_init']))
    # Mario's fireballs in the margins (unless his attacks are limited to 4:3).
    put(0xB6E1, 'ad d2 03 29 cc d0 06 20 d9 d6 4c de ec', jmp(sym['wide_fireball']))
    put(0xB6F6, '4c 09 ed', jmp(sym['wide_fb_explosion']))
    # Bowser's flame's three sprites in the margins.
    put(0xD26B, 'ad d1 03', jsr(sym['wide_flame_bits']))
    # The water generator's Cheep Cheeps: 3 at most with those the reserve holds.
    put(0xC6A1, 'ad 4e 07 d0 57', jsr(sym['wide_frenzy']))
    # The game's creation of a group: one created ahead is consumed without enemies.
    put(0xC71B, 'a0 00 38 e9 37', jsr(sym['wide_group']))
    # Smooth scrolling: the camera of the next picture reported after the game's scroll.
    put(0xB14C, '20 93 af', jsr(sym['wide_smooth']))
    # Options: the level selector on the title screen, invincibility.
    put(0x826C, 'ae fc 07', jsr(sym['wide_select_on']))
    put(0x829C, 'ae 6b 07', jmp(sym['wide_next_level']))
    put(0xD92C, 'ad 9e 07', jsr(sym['wide_injury']))
    # Platforms' sprites in the margins.
    put(0xE60A, '20 f6 f1', jsr(sym['wide_large_platform_bits']))
    put(0xEDB3, 'ad d1 03', jsr(sym['wide_small_platform_bits']))
    # Firebars in the margins: drawn, their parts placed, no collision off the screen.
    put(0xCD3F, 'ad d1 03', jsr(sym['wide_firebar_bits']))
    put(0xCD85, 'a9 01 85 00', jsr(sym['wide_firebar_center']))
    put(0xCDD4, 'cd ae 03 b0 09 ad ae 03 38 e5 06 4c e6 cd 38 ed ae 03 c9 59 90 04 a9 f8 d0 15',
        jsr(sym['wide_firebar_ball']) + branch(BCC, 0xCDD7, 0xCDEE) + bytes([0xA9, 0xF8])
        + branch(BNE, 0xCDDB, 0xCE03))
    put(0xCE0D, 'ad 9f 07', jsr(sym['wide_firebar_hurts']))
    return out


def tool(name):
    return [name] if shutil.which(name) else ['wsl', '-e', name]


def wsl_path(path):
    if shutil.which('ca65'):
        return path
    drive, rest = os.path.splitdrive(os.path.abspath(path))
    return '/mnt/' + drive[0].lower() + rest.replace('\\', '/')


PACK_START = 0x2000             # the pack's code: the zone fantôme
PACK_SIZE = 0x2000              # widescreen fantôme: the whole zone ($2000-$3FFF) holds code


def assemble(defines=()):
    build = os.path.join(ROOT, 'build')
    os.makedirs(build, exist_ok=True)
    cfg = os.path.join(build, 'wide.cfg')
    start, size = (PACK_START, PACK_SIZE) if 'PACK' in defines else (CODE_START, BANK_SIZE)
    open(cfg, 'w', newline='\n').write(
        f'MEMORY {{ CODE: start = ${start:04X}, size = ${size:04X}, '
        'fill = yes, fillval = $FF, file = %O; }\n'
        'SEGMENTS { CODE: load = CODE, type = ro; }\n')
    obj = os.path.join(build, 'wide.o')
    binary = os.path.join(build, 'wide.bin')
    labels = os.path.join(build, 'wide.labels')
    subprocess.run(tool('ca65') + ['-g'] + [flag for symbol in defines for flag in ('-D', symbol)]
                   + [wsl_path(os.path.join(ROOT, 'src', 'wide.s')), '-o', wsl_path(obj)],
                   check=True)
    subprocess.run(tool('ld65') + ['-C', wsl_path(cfg), '-o', wsl_path(binary), '-Ln', wsl_path(labels),
                                   wsl_path(obj)], check=True)
    sym = {}
    for line in open(labels):
        parts = line.split()
        if len(parts) >= 3 and parts[0] == 'al':
            sym[parts[2].lstrip('.')] = int(parts[1], 16)
    return open(binary, 'rb').read(), sym


# The hook of the option "Invincible" and its bytes in the pack's "invincible" component.
INVINCIBLE = {0xD92C: bytes([0xA9, 0x02, NOP])}     # LDA #$02: the injury timer running


def pack_place(offset, address):
    """The place of format 2 for `offset` in the PRG-ROM, run at `address`: its 16 KiB bank, and
    the address with the offset's place in that bank (an 8 KiB bank's half of it)."""
    return offset // 0x4000, (address & 0xC000) | (offset & 0x3FFF)


# Where Super Mario Bros. (Europe) has the World's places the pack hooks or checks (the same
# instructions; its RAM is the World's).
EUROPE_PLACES = {
    0xEB64: 0xEB6B, 0xD6D2: 0xD69A, 0xD92C: 0xD92D, 0xE60A: 0xE611, 0xEDB3: 0xEDBA,
    0xCD3F: 0xCD45, 0xCD85: 0xCD8B, 0xCDD4: 0xCDDA, 0xCE0D: 0xCE13, 0xC998: 0xC99E,
    0xF1AF: 0xF1B6, 0xF152: 0xF159, 0xE87D: 0xE884, 0xE243: 0xE24B, 0xDFC1: 0xDFC9,
    0xC905: 0xC90B, 0xD67A: 0xD642, 0xF1F6: 0xF1FD, 0xC982: 0xC988, 0xE5C8: 0xE5CF,
    0xED66: 0xED6D, 0xD655: 0xD61D, 0xCD3C: 0xCD42, 0xCDEE: 0xCDF4, 0xCE03: 0xCE09,
    # Found by signature from the World's (lot WIDE-PARITY, 2026-12-21).
    0xC208: 0xC20E, 0xC226: 0xC22C, 0xC25E: 0xC264, 0xC55C: 0xC562, 0xC5D8: 0xC5DE,
    0xC6A1: 0xC6A7, 0xC71B: 0xC721, 0xD26B: 0xD233, 0xE3B0: 0xE3B8, 0xE41B: 0xE423,
}
# Its hooks whose bytes differ (a JSR's or a JMP's target moved): the World's bytes, then its own.
EUROPE_ORIGINAL = {0xD6D2: '20 9e c9', 0xE60A: '20 fd f1',
                   0xCDD4: 'cd ae 03 b0 09 ad ae 03 38 e5 06 4c ec cd 38 ed ae 03 c9 59 90 04 a9 f8 '
                           'd0 15',
                   0xB6E1: 'ad d2 03 29 cc d0 06 20 d9 d6 4c e5 ec', 0xB6F6: '4c 10 ed',
                   0xC208: '95 16 a9 01 95 0f 20 2c c2'}

# The groups past the core: (World address).
ENEMIES = {0xD6D2, 0xAEFE, 0xC208, 0xE41B, 0xC71B, 0xD26B, 0xC55C, 0xB6E1, 0xB6F6}
EDGE_SPAWNS = {0xC5D8, 0xC6A1}
LEVEL_SELECT = {0x826C, 0x829C}
SMOOTH = {0xB14C}

# The game's code the hack's code relies on, by group: (World address, length), checked by Zaxnes
# to be the reference ROM's bytes. Core: UpdateTopScore (where wide_frame goes on), GetXOffscreenBits
# (a large platform off the wide view), where the firebar hook's branches go. Enemies: the routines
# a reserve entry and a preview run through, and where wide_reserve goes on. Level select: where
# wide_next_level goes on. Smooth scrolling: ScrollHandler, which wide_smooth calls.
CHECKS = {
    'core': [(0x8F97, 3), (0xF1F6, 3), (0xCDEE, 3), (0xCE03, 3)],
    'enemies': [(0xC226, 3), (0xC25E, 3), (0xE3B0, 4), (0xB624, 3), (0xC998, 6), (0xF1AF, 3), (0xF152, 3), (0xE87D, 3), (0xE243, 3),
                (0xDFC1, 3), (0xC905, 3), (0xD67A, 3), (0xC982, 3), (0xE5C8, 3), (0xED66, 3),
                (0xD655, 3), (0xCD3C, 3)],
    'level select': [(0x82BB, 3)],
    'smooth': [(0xAF93, 3)],
}


def pack(data, crc, out, ntsc=False):
    tools = os.environ.get('ZAXNES_TOOLS')
    if not tools or not os.path.isfile(os.path.join(tools, 'hackpack.py')):
        sys.exit('ZAXNES_TOOLS: the rust/tools folder of Zaxnes (its hackpack.py) is needed')
    sys.path.insert(0, tools)
    import hackpack
    europe = crc == EUROPE
    code, sym = assemble(['PACK'] + (['EUROPE'] if europe else []))
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF

    def place(address):
        if europe:
            address = EUROPE_PLACES.get(address, address)
        return pack_place(address - 0x8000, address)

    region = 'pal' if europe and not ntsc else 'ntsc'
    name = 'Super Mario Bros. (Europe)' if europe else 'Super Mario Bros. (World)'
    name += ' (NTSC)' if europe and ntsc else ''
    pack = hackpack.Pack(name + ' widescreen', code[:used], region=region, mappers=(0, 3, 4))
    widescreen = pack.component('widescreen')
    groups = {
        'core': widescreen.group('core', label='Base', label_fr='Base'),
        'enemies': widescreen.group('enemies', requires=['core'], label='Enemies in the margins',
                                    label_fr='Ennemis dans les marges'),
        # An aid: a component of its own, applied while its option is on, with or without the
        # widescreen (its code in the zone, its hooks its own).
        'level select': pack.component('level_select').group(
            'level_select', label='Level select', label_fr='Sélecteur de niveau'),
        'smooth': pack.component('smooth_scroll').group(
            'smooth_scroll', label='Smooth scrolling (from game RAM)',
            label_fr='Défilement lissé (RAM du jeu)'),
    }
    for group, checks in CHECKS.items():
        for address, length in checks:
            groups[group].check(*place(address), length)
    aid = pack.component('invincible').group('invincible', label='Invincible',
                                             label_fr='Invincible')
    for address, original, new in hooks(sym):
        if europe and address in EUROPE_ORIGINAL:
            original = bytes.fromhex(EUROPE_ORIGINAL[address])
        if address in INVINCIBLE:
            aid.hook(*place(address), original, INVINCIBLE[address])
        else:
            group = ('enemies' if address in ENEMIES else
                     'level select' if address in LEVEL_SELECT else
                     'smooth' if address in SMOOTH else
                     # The common option "Enemy generators pushed to the widescreen edge" (bit 8, read at
                     # $501D): hooked with the enemies of the margins, the code choosing.
                     'enemies' if address in EDGE_SPAWNS else 'core')
            groups[group].hook(*place(address), original, bytes(new))
    assert len(aid.hooks) == len(INVINCIBLE)
    # Portable savestates (zax-nes portable_state_tests.rs): a state made with or without the
    # hack goes on the same in the other mode.
    pack.states(to_off=True, to_on=True)
    result = pack.build(data, 0x8000)
    open(out, 'wb').write(result)
    print(f'{out}: {len(result)} bytes ({used} of code, '
          f'{" + ".join(str(len(group.hooks)) for group in groups.values())} hooks), '
          f'pack CRC {zlib.crc32(result):08X}')


def main():
    rom_path = sys.argv[1]
    image = bytearray(open(rom_path, 'rb').read())
    header = 16 if image[:4] == b'NES\x1a' else 0
    data = image[header:header + PRG_SIZE + CHR_SIZE]
    crc = zlib.crc32(data)
    assert crc in (SOURCE_CRC, EUROPE), 'not Super Mario Bros. (World) or (Europe)'

    if len(sys.argv) > 3 and sys.argv[2] == '--pack':
        pack(bytes(data), crc, sys.argv[3], ntsc='--ntsc' in sys.argv[4:])
        return
    assert crc == SOURCE_CRC, 'Super Mario Bros. (Europe): a pack only (--pack)'
    code, sym = assemble()
    assert len(code) == BANK_SIZE
    prg = bytearray(data[:PRG_SIZE])
    skip = {int(a, 16) for a in os.environ.get('WIDE_SKIP', '').split(',') if a}
    for address, original, new in hooks(sym):
        if address in skip:
            continue
        at = address - 0x8000
        assert prg[at:at + len(original)] == original, f'${address:04X}: not the expected bytes'
        prg[at:at + len(new)] = new
    target = bytes(prg) + code + bytes(data[PRG_SIZE:])

    out_header = bytearray(image[:header])
    if header:
        out_header[4] = (PRG_SIZE + BANK_SIZE) // BANK_SIZE
    out = os.path.join(ROOT, 'build', 'smb1wide.nes')
    open(out, 'wb').write(bytes(out_header) + target)
    print(f'{out}: data CRC {zlib.crc32(target):08X}')
    if len(sys.argv) > 2:
        sys.path.insert(0, os.path.join(ROOT, 'tools'))
        import make_bps
        moved = [(PRG_SIZE + BANK_SIZE, PRG_SIZE + BANK_SIZE + CHR_SIZE, PRG_SIZE)]
        patch = make_bps.make(bytes(data), target, moved)
        open(sys.argv[2], 'wb').write(patch)
        print(f'{sys.argv[2]}: {len(patch)} bytes')


if __name__ == '__main__':
    main()
```

### C. `tools/make_bps.py`

```python
"""Writes a BPS patch from an original ROM's data to the widescreen build's, both without their
iNES header.

Only the bytes the hack writes travel in the patch (TargetRead); everything else is copied from the
player's own ROM: SourceRead where a byte sits where it was, SourceCopy for data the build moved
(the CHR-ROM, after the PRG bank the hack adds). The patch carries no data of the game.
"""

import zlib


def number(value):
    out = bytearray()
    while True:
        low = value & 0x7F
        value >>= 7
        if value == 0:
            out.append(0x80 | low)
            return bytes(out)
        out.append(low)
        value -= 1


def make(source, target, moved=()):
    """`moved`: (target start, target end, source start) of data the build moved."""
    patch = bytearray(b'BPS1')
    patch += number(len(source)) + number(len(target)) + number(0)
    source_relative = 0
    target_relative = 0

    def origin(position):
        """Where target byte `position` comes from in the source, when it may come from there."""
        for start, end, from_ in moved:
            if start <= position < end:
                return from_ + position - start
        return position

    position = 0
    while position < len(target):
        def same(at):
            at_source = origin(at)
            return at_source < len(source) and source[at_source] == target[at]

        copied = same(position)
        shifted = origin(position) != position
        end = position
        while end < len(target) and same(end) == copied and (origin(end) != end) == shifted:
            end += 1
        length = end - position
        pending_start = position
        if not copied:
            # Bytes of the hack; a run of one value (the bank's $FF fill) as its first byte, then
            # a TargetCopy of it.
            run = position
            while position < end:
                run = position + 1
                while run < end and target[run] == target[position]:
                    run += 1
                if run - position >= 8:
                    if pending_start < position:
                        patch += number(((position - pending_start - 1) << 2) | 1) + target[pending_start:position]
                    patch += number(1) + target[position:position + 1]
                    delta = position - target_relative
                    patch += number(((run - position - 2) << 2) | 3)
                    patch += number((abs(delta) << 1) | (1 if delta < 0 else 0))
                    target_relative = position + (run - position - 1)
                    pending_start = run
                position = run
            if pending_start < end:
                patch += number(((end - pending_start - 1) << 2) | 1) + target[pending_start:end]
        elif not shifted:
            patch += number(((length - 1) << 2) | 0)
        else:
            start = origin(position)
            delta = start - source_relative
            patch += number(((length - 1) << 2) | 2)
            patch += number((abs(delta) << 1) | (1 if delta < 0 else 0))
            source_relative = start + length
        position = end
    patch += zlib.crc32(source).to_bytes(4, 'little')
    patch += zlib.crc32(target).to_bytes(4, 'little')
    patch += zlib.crc32(bytes(patch)).to_bytes(4, 'little')
    return bytes(patch)
```
