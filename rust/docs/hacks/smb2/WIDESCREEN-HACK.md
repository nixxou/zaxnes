# Super Mario Bros. 2 (USA) — widescreen hack

The game shown wider than its 256 pixels in Zaxnes: the background of the margins drawn by a
margin decoder from the area kept in PRG-RAM, the objects drawn and played in the margins by a
hack pack (`smb2wide`, built by `tools/build.py --pack`). Reference disassembly:
`smb2wide/disasm` (Xkeeper0/smb2, asm6f). The ROMs: Super Mario Bros. 2 (USA) (PRG0, data CRC
`57AC67AF`, pack `smb2-usa-widescreen.zxpk`) and its Rev 1 (PRG1, `CA594ACE`,
`smb2-usa-rev1-widescreen.zxpk`, `-D REV1`: some code a few bytes later, the same RAM).

## The background (Zaxnes, `zax-nes/src/wide_decode/smb2.rs`)

The game decodes a whole area into PRG-RAM before it starts (`DecodedLevelData`, `$6000`): up to
10 pages of `$F0` bytes, 15 rows of 16 metatiles of 16 x 16 pixels, row first. A horizontal area
(`IsHorizontalLevel`, `$EC`, non-zero) puts its pages side by side, `CurrentLevelPages` (`$053F`)
the last one; the camera's x is `ScreenBoundaryLeftHi:Lo` (`$04BE`:`$04C0`). A metatile `t` is four
CHR tiles at `TileQuads[t >> 6] + 4 (t & $3F)` (top left, top right, bottom left, bottom right),
its pointers at `TileQuadPointersLo`/`Hi` (`$F7E9` of the fixed bank, both builds), its
sub-palette `t >> 6`. Past the area's first and last pages the margins are the backdrop.

A vertical area (`$EC` zero) is one page wide, the screen's own width: nothing is beside it, so
its margins are the backdrop (owner, 2026-12-21: repeating the shaft across the width made no
sense). The screens out of an area with `$EC` zero (the title, the character select) get the same.

The decoder checks itself against the PPU: a row whose centre does not show the tile map (the
title, the character select, a jar, subspace, the bonus chance, a title card, a transition) is
left to the nametables.

## The hack pack

Widescreen fantôme: 8 KiB of code in the zone fantôme (`$2000`-`$3FFF`), the extension's registers
and RAM at `$5000`-`$5FFF` (MMC3 leaves them alone). The game keeps every object's x in 16 bits and
tests its collisions in world coordinates, so what the margins need is the drawing and the game's
own bounds moved out.

### Base (group "core")

| Place | The game's code | The hack |
|---|---|---|
| `$EC59` | `JSR UpdateJoypads` (gameplay NMI) | `JSR wide_frame`: the extension's settings (the margin asked, no nametable columns, sprites free of the extents, the overclock of "No slowdown", the options for the frame) |
| `$88C9` | `ScreenSpriteClipping_Horizontal`'s test of each 8-pixel column against the screen | `JSR wide_clip`: a column within the wide view is shown |
| `$9D5A`, `$9DD4` | `SetSpriteTiles` writes its sprites' x (16 x 16, 24 x 16) | the x high bytes (`$5100 + 4n`) from the object's 16-bit x on the screen; the grey flags (`$5101 + 4n`) of an asleep enemy |
| `$8629`, `$9E35`, `$8F3A` | a bomb's explosion, Porcupo's spines, the heart place their sprites | `JSR wide_x3`: the same high byte |
| `$AF4F`, `$B116` | the whale's spout, the Hawkmouth boss | `JSR wide_x4col` |

### Enemies in the margins (group "enemies", option `margin_enemies`, bit 4, on)

| Place | The game's code | The hack |
|---|---|---|
| `$816C` | `JSR CheckObjectSpawnBoundaries` | twice: the wide column, then the game's own (an enemy the wide column found no slot for is made where the game makes it; with the five slots taken, the slot of an enemy past the game's own bounds is lent, its enemy kept in the reserve or despawned as the game would have) |
| `$8264` | the spawn column: 24 pixels past the screen's right edge going right, 32 before its left going left | the same past the wide view's edges |
| `$8144` | an area's start: 24 columns from 48 pixels before the screen | from 48 pixels before the wide view, `2 M / 16` columns more |
| `$8964` | the despawn bounds, 48 pixels past the screen's edges | 48 pixels past the wide view's (what the player threw: the game's, with "Throws limited to 4:3") |
| `$81ED` | the object loop's `JSR HandleEnemyState` | `JSR wide_behavior`: an asleep enemy is drawn, not run |
| `$81F5` | `LDA SwarmType`, after the object loop | `JSR wide_reserve_run`: the reserve's entries |
| `$8106` | `LDA #<RawEnemyDataAddr` (an area's start) | the reserve emptied |
| `$8B72`, `$8BA1` | the swarms' x (Albatoss, Beezo) | moved out by the margin with "Edge spawns" |

### The aids (components of their own, with or without the widescreen)

* `invincible` (bit 1): `DamagePlayer`'s test of `DamageInvulnTime` made `LDA #$01` (`$B9FA` of
  bank 1, `$BABF` of bank 0); falling still kills.
* `smooth_scroll` (bit 3): `WaitForNMI`'s `LDA #$00 / STA NMIWaitFlag` (`$EAB9`, Rev 1 `$EABF`),
  the game's frame done, in the gameplay: the camera the next NMI scrolls to reported at `$57F0`
  (reported from the NMI it was one picture late, a jerk at every wrap of the subpixel), with the player's fraction while the screen follows him (its
  left at his x - `$78`). `ApplyPlayerPhysics` adds the speed's magnitude to `PlayerXSubpixel`
  whichever way he goes: going left (his last way, kept while he stands) the camera is one pixel
  less plus 1 - the subpixel, else it jerked by 2 pixels every few frames. No fraction at the area's
  left edge; nothing in a vertical area or on a late frame.

## Options

| Bit | Key | Label | Default | |
|---|---|---|---|---|
| 0 | `level_select` | Level select (Select on the character screen: next level) | off | an aid, a component of the pack (below) |
| 1 | `invincible` | Invincible | off | an aid |
| 2 | `no_slowdown` | No slowdown | on | 255 lines of overclock a frame |
| 3 | `smooth_scroll` | Smooth scrolling (from game RAM) | off | an aid |
| 4 | `margin_enemies` | Enemies in the margins | on | off: the game's own bounds at every hook |
| 5 | `margin_freeze` | Enemies asleep in the margins | **off** (the common default) | an enemy of the area's records made past the game's own column sleeps (drawn, its timers running) until that column reaches it |
| 6 | `margin_freeze_tint` | Asleep enemies in grey | **off** (the common default) | |
| 7 | `smb2_attacks_4_3` | Throws limited to 4:3 | off | what the player threw (`ObjectProjectileTimer` set) despawned at the game's own bounds |
| 8 | `margin_edge_spawns` | Enemy generators pushed to the widescreen edge | on | read at `$501D` bit 0 |
| 9 | `margin_reserve` | Extra slots for the margins' enemies | on | read at `$501D` bit 1 |

## The level select (`level_select`)

A component of its own, its code in the zone with the rest. On the character select screen
(`CharacterSelectMenuLoop`, `$E3A5`: `LDA Player1JoypadPress / AND #$80` becomes `JSR
wide_char_select / NOP`), Select goes on to the next level, 1-1 after 7-2: `CurrentLevel` (`$0531`)
and its `_Init` (`$04E7`), `CurrentWorld` (`$0635`) worked out from `WorldStartingLevel` (`$E012`),
the area reset as for a level's start (`InitializeSomeLevelStuff`, `$E1FA`). "WORLD x LEVEL y" is
written on row 8 above PLEASE SELECT (`$2108`) through the game's PPU buffer at `$0301`, with an NMI
waited for (`WaitForNMI_TurnOnPPU`, `$EAA7`, Rev 1 `$EAAD`): the loop writes that buffer again
before its own NMI. It is written when the screen comes up (its setup's `JSR $FE6E`, the CHR banks,
at `$E232`, becomes `JSR wide_select_entry`, which sets the flag) and after each Select. The
screen's font has a Z at `$F3`, where the title card's has its dash: the text spells LEVEL out. The
places are the same in both builds; the pack checks `WorldStartingLevel` and the two routines.
The code writes the text with immediates: the zone's code reads no data of its own (a data read at
`$2000`-`$3FFF` reaches the PPU).

## The reserve (`margin_reserve`)

The game has 9 object slots: the area's enemies go in 0-4 (`CheckObjectHorizontalSpawnBoundaries`,
`LDX #$04`), the things made during play (vegetables, projectiles, an enemy's children) in 5-8.
With the margins five slots are often taken (measured on 1-1: a fifth of the frames at margin 128,
over half at 248). The reserve keeps 8 more enemies, each the game's 35 per-object tables
(`RES + 8 f + e`, `$5300`). An enemy the wide column makes while the five slots are taken goes
there (slot 4 shown empty for the spawning, its own enemy set aside in the entry, then the two
exchanged); each frame, after the object loop, an entry goes into a spawning slot left free, and
each other one runs in a free slot of 5-8 (the game's own turn of an object, `AreaMainRoutine`'s
loop body at `$8198`, from which `wide_behavior` returns), the slot left empty after it, so the
game's own things always find their slots. It works in a horizontal area only, and is emptied at
an area's start.

## Checks

Probes on 1-1 (PRG0): the tile map against the nametables, 896 tiles of 896; the area's records
made live, the same 53 with the margins (128 and 248, with or without the reserve) as without,
plus those seen farther; asleep enemies woken at the game's column (276 pixels on the screen),
their sprites grey; the portable states (`portable_pack_survey_tests`), both builds.
