# Mega Man 2 (USA): the widescreen hack

This document describes completely the modification of *Mega Man 2 (USA)* that Zaxnes ships as a
built-in patch. The appendices hold the new code and the build script, which writes every hook
after checking the bytes it replaces: with them the ROM can be rebuilt identically.

The background of the margins is not the hack's work: the emulator's Mega Man 2 margin decoder
reads the stage layout in PRG-ROM (see [`../../WIDESCREEN-EXTENSION.md`](../../WIDESCREEN-EXTENSION.md),
section 4). The hack does the objects: enemies that spawn, live and show in the margins.

---

## 1. Identity

| | |
|---|---|
| Source ROM | *Mega Man 2 (USA)*, MMC1, 256 KiB PRG (16 banks of 16 KiB, bank 15 fixed at `$C000`), CHR-RAM |
| Source data (iNES header excluded) | CRC-32 `0FCFC04D` |
| Target data | CRC-32 `CE1870B9` (the hack's version in savestate headers; `tools/build.py` prints it) |
| Changes | new code at `$F300` of bank 15 (in the `$FF` fill `$F2E3`-`$F8FF`), hooks in bank 15, bank 14 and bank 11 |
| Patch | `megaman2-usa-widescreen.bps` (built by `tools/build.py`, kept in the private sources repository, not published), made against the data without header |

---

**Hack pack.** Zaxnes ships this hack as a hack pack,
`rust/crates/zax-nes/patches/megaman2-usa-widescreen.zxpk`, with `megaman2-europe-widescreen` and
`rockman2-japan-widescreen.zxpk` (`tools/build.py <rom> --pack <out.zxpk>`, with `ZAXNES_TOOLS` set
to Zaxnes' `rust/tools`; `docs/HACK-PACKS.md`, `WIDESCREEN-EXTENSION.md` 7.1). The packs are
format 2, written by Zaxnes' shared builder (`hackpack.py`): MMC1, UxROM, MMC3 or MMC5 (conversions
keep the banks; the code reaches the extension at `$3000`-`$3FFF`, Zaxnes' zone data, leaving
`$5000`-`$5FFF` to an MMC5), each hook a bank and a CPU address. The widescreen is in three groups: "core" (Base: the NMI and the sprites),
"enemies" (their spawn window, removal, collisions and dormancy) and "stage fixes" (Air Man's cloud
devils' palette, Bubble Man's lantern fish's), each needing the one before. Checks (`CHECKS`) hold
the game's code the hack's code relies on: the routine removing an object, the enemy loop's next
slot, the game's read of the stage's enemy types (`$B900,Y`; Mega Man 2 DA moved it, it keeps the
core), the cloud devils' fade-in step and background palette 2's writer.

The same source makes three packs: the USA's; the European ROM's (the same code where the hack
hooks and calls, the same stage layouts: the same pack, PAL); and Rockman 2's (`-D JAPAN`: its
fixed bank's code 3 bytes earlier from `$C700` and `$22` from `$E9C0`, `JAPAN_MOVED`; banks 11 and
14, the RAM and the stage layouts as the USA's). Against a set of 703 Mega Man 2 and Rockman 2 ROMs:
636 take a whole pack, 61 in part (ROM hacks that changed Air Man's or Bubble Man's enemies keep
the core and the enemies, Mega Man 2 DA the core, trainers lose the aid), 6 none (Rockman CX, a bad
dump).

The pack leaves the game's NMI alone: in a vertical transition its vblank is full (the next
section's rows and attributes), and the hook that set the extension there pushed the game's scroll
writes past it (the picture scrolled twice as fast, from the wrong place, then jumped).
`wide_settings` runs from `wide_clear_oam` instead, in the frame's logic; the BPS build keeps its
NMI hook (it unlocks the extension again after a state made without the hack). Over a movie, the
picture's centre is now the same as the game's without the hack, frame by frame.

In a vertical transition the game moves the objects' screen (`$0440`) to the next section's
before the camera's (`$20`), and draws with the low byte only (`$CE7D`): Mega Man showed a screen to
the right, in the margin. Mega Man being always on the screen, `wide_clear_oam` (each frame's first
sprite routine) sets `WV_XCORR` to the screen he is drawn away from (1 or -1, only ever with the
camera on a screen edge: a transition), and `wide_draw_origin` draws every object of the frame back
by it.

The code goes to the extension's execution zone instead of the game's free space described here
(the source assembled for `$2000`, without the reset hook and the NMI's unlock: Zaxnes unlocks the
extension and shows the code to instruction fetches only from power-on, its data at `$3000`-`$3FFF`
for the code's own accesses, `$500B` = `$C0`; the code reads no data of its own, the list of the
enemies never dormant compared inline), and the hooks, each with the game's bytes it replaces, are
checked and applied by Zaxnes; the ROM keeps its size (nothing written in its free space). The
option "Invincible" is a component of its own (the four invincibility hooks, their routines' result
inline), applied with or without the advanced mode. The BPS patch described here is kept to
compare.

## 2. What the game does, and what changes

Object slots: `$00`-`$0F` Mega Man and his weapons, `$10`-`$1F` enemies and their shots. Per slot:
`$0400` type, `$0420` flags (bit 7 active, bits 0-1 collision kinds), `$0440`/`$0460` x screen /
pixel, `$04A0` y, `$06E0` screen x low byte. Camera `$20:$1F`; the section being played spans
screens `$14` to `$15`.

| Game routine | Original | Hack |
|---|---|---|
| spawn window (`$D658`) | enemies of the stage list (`$B600` screen, `$B700` x, ... sorted by x) spawn between camera and camera + 255 | camera - M to camera + 255 + M, within the section |
| what comes in from above (`$D68B` going left, `$D6FA` going right: the list's spawns) | Bubble Man's shrimp, jellyfish and crab generators (types `$03`, `$05`, `$07`, `$09`), Metal Man's clowns on wheels (`$29`) and Air Man's lightning lords' clouds (`$3E`) spawn at the screen's edge, so they fall on Mega Man or come by as he needs them | the original window for these types: born in a margin they fell ahead of Mega Man, and the lightning lords never threw their lightning and their clouds, the platforms, came too early (Mega Man stuck). The list loop stops at such an entry until it reaches the original screen (the list is sorted by x: the entries after it wait too) |
| object moved left / right (`$EF20`, tests at `$EF43`, `$EF75`) | removed when its screen x leaves `[8, 248)` | enemies: removed when it leaves `[LO + 8, HI - 8)` |
| object that did not move sideways (`$EFE8`) | removed when off the screen (`$2F != 0`) | enemies: removed outside `[LO, HI)` |
| still on the screen? (`$E4E9`) | removed outside `[0, 256)` | enemies: outside `[LO, HI)` |
| collisions (`$EEBE`, `$EFB7`: `LDA $0420,X / AND #$03`; bit 0 Mega Man's touch, `$E55A`, bit 1 his weapons, `$E5EC`) | on 8-bit screen x | an enemy outside the original screen: the weapons' hits only, while they reach the margins (option `megaman_attacks_4_3` off); never Mega Man's touch |
| a weapon's hit test across (`$E612`: `SEC / LDA $2E / SBC $06E0,X / BCS / EOR #$FF / ADC #1`) | the 8-bit distance from the enemy's screen x to the weapon's | the game's when both are on the original screen; otherwise their level x apart in 16 bits, `$FF` (no hit) at 256 or more |
| Mega Man standing on an object (bank 14 `$8D23` platforms, `$8D8A` Items 1-3: `SEC / LDA $0470,X / SBC $1F / STA $0C`) | the object's screen x and its distance to Mega Man on 8 bits: a platform 256 pixels away in a margin lies under him (he stands on nothing, and Bubble Man's falling platforms count him on them and fall on their own) | past the original screen the object is out of reach (A made 128 pixels from Mega Man, wider than any platform); on it, the game's value |
| sprites (`$CE7D`, `$CECE`) | x = 8-bit screen x + signed offset, hidden when it carries | 16-bit x, shown within `[-M, 256 + M)`, high byte to `$5100 + OAM offset` |

| sprite loop of an object (`$CE9A`-`$CEF8`) | stops when the 64 sprites are used (the objects left over flicker, drawn first every other frame) | the same loop, moving on to the extension's second page (`$5300`) when the first is full |
| hiding the sprites (`$CC6C`) | the 64 sprites | both pages |
| energy bars (`$CFAD`, `$CFC9`, `$CFCE`, `$CFD3`) | write to `$0200` | write to the page in use |
| enemy spawn (`$D763`) and enemy loop (bank 14 `$9283`) | | with "Enemies asleep in the margins" (off by default, the common default), an enemy of the stage list that spawns in a margin is dormant: drawn (in grey with `margin_freeze_tint`, its sprites' flags bit 0 at `$5101 + 4n` / `$5401 + 4n`), but its behaviour is skipped until it comes onto the original screen; it then wakes for good (margins included). A dormant enemy is still removed outside `[LO, HI)`. Off, it lives at once: the game keeps every object's x in the level (`$0440:$0460`), so its behaviour and its background run there as on the screen |
| the frame's wait (`$C087`, `JSR $C427`; component `smooth_scroll`) | | the camera `$20:$1F` reported at `$57F0`-`$57F3` (status `$03` last) while Mega Man is in play; when the camera moved as far as he did, its fraction is his (`$0480`); then the game's call |
| cloud devil palette marker (bank 14 `$AF9D`, in place of `JSR $AF4C`) | an object of type `$42`/`$43` resets the palette of the heads of type `$40`/`$41` (2 or 3) to the first step of their fade-in (sky) when it reaches the screen | resets it only when no head of that type is alive (slots `$10`-`$1F`, `$0420` bit 7); otherwise the head before, still in the left margin, keeps its colours and the next one shows at once (the game skips the fade-in of a head whose palette is in colour, `$AE61`) |
| shrimp spawner's palette (bank 14 `$95AB`: `LDY #$17` / `JSR $998D` becomes `JSR wide_water_palette` / `NOP` / `NOP`) | the spawner (type `$03`) sets background palette 2 to the water's colours every frame; the lantern fish (type `$0F`) sets its own colours there every frame, and the one the enemy loop runs last wins | the spawner leaves the palette alone while a lantern fish is alive (slots `$10`-`$1F`), so the fish shows whatever slot it spawned into |
| an enemy's touch (`$E596`: `LDA $4B` / `BNE` / `SEC` becomes `JSR wide_touch` / `BNE $E5CC`) | no damage while the hit timer `$4B` runs | nor when the option "Invincible" is on (`$500A` bit 1) |
| Mega Man's damage (bank 11 `$A564`: `LDA $4B` / `BNE` / `LDY $B3` becomes `JSR wide_hurt` / `BNE $A59C` / `NOP`) | no damage while the hit timer `$4B` runs | nor when the option "Invincible" is on (`$500A` bit 1, off by default, a testing aid) |
| spikes (bank 14 `$8A5E` and `$8CC2`: `LDA #0` / `STA $2C` / `JMP $C10B` becomes `JSR wide_spike` / `JMP $8A65` (or `$8CC9`) / `NOP`) | a spike tile kills Mega Man unless the hit timer runs | invincible, the game goes on to its next test, A kept; falling off the screen still kills |

`LO = max(-M, section start - camera)`, `HI = min(256 + M, section end - camera)`; M is the margin,
0 for Mega Man (slot 0), and for his weapons (slots `$01`-`$0F`) with the option
`megaman_attacks_4_3`. The game's collisions compare
8-bit screen x, so an object 256 pixels away would collide; outside the original screen nothing
collides, which keeps the game's logic exactly the original's on the screen. With M = 0 every
routine does exactly what the code it replaces does.

Margin: `M = min($5002, 248)` (248: the widest the extension's 8-bit registers carry; sprites show that far with `$5007` bit 1). Enemies use
`MOBJ`: `M`, or 0 when the player turns the option "Enemies in the margins" off (`$500A` bit 0,
on by default): they then spawn and go at the original edges, the second sprite page and the 16-bit
sprite x staying.

CPU time: the hack's work and the enemies of the margins cost time the console does not have; the
game, which builds its sprites during the frame, would run out of it and show half-built sprite
pages. The hack asks for 64 lines of overclock (`$5006`), which leaves the picture and the sound
untouched; 255 with the option "No slowdown" (`$500A` bit 2, on by default), which removes the
game's lag frames, its own and those of the enemies in the margins.

## 3. The extension

Unlocked at reset (`$FFE4`, `JMP $F2D1` becomes `JMP wide_reset`, which unlocks then jumps on) and
checked every NMI (`$CFFD`, `LDA $F7 / AND #$7C / STA $F7` becomes `JSR wide_nmi`, which unlocks
again if needed, then writes `$5003 = M`, `$5004 = $5005 = 0` (the nametable columns are hidden:
the decoder draws the background), `$5007 = $0E` (sprites free of those extents, second sprite page, high bytes kept from one page
to the next: the hack writes one for every sprite it places, so a frame the game runs late keeps
them with its half-built page), `$5006 = 64` (255 with `$500A` bit 2), `MOBJ` from `$500A`,
and does the replaced instructions).

Variables (extension RAM): `WV_M $5200`, `WV_PAGE $5209` (bit 7: the second page is in use),
`WV_MOBJ $520A`, `WV_DORMANT $5220 + slot`, the live range `WV_LO $5201`/`$5202` and `WV_HI
$5203`/`$5204` (signed 16-bit), the object's screen x `WV_S $5205`/`$5206`, scratch `$5207`,
`$5208`.

## 4. Hooks

Each is checked against the bytes it replaces; NOP (`$EA`) fill to the original length.

| Address | Replaces | With |
|---|---|---|
| `$FFE4` | `JMP $F2D1` | `JMP wide_reset` |
| `$CFFD` | `LDA $F7 / AND #$7C / STA $F7` | `JSR wide_nmi` |
| `$D65F` | `CLC / LDA $1F / STA $0A / ADC #$FF / STA $08 / LDA $20 / STA $0B / ADC #0 / STA $09` | `JSR wide_spawn_window / JMP $D670` |
| `$D68B` | `JSR $D753` (spawns list entry Y, camera going left) | `JSR wide_spawn_left` |
| `$D6FA` | `JSR $D753` (spawns list entry Y, camera going right) | `JSR wide_spawn_right` |
| `$EF43` | the 23-byte test "off the screen or x < 8" | `JSR wide_cull_left / BCS $EF8C / BCC $EF8A` |
| `$EF75` | the 21-byte test "off the screen or x >= 248" | `JSR wide_cull_right / BCS $EF8C` (then `CLC / RTS` at `$EF8A`) |
| `$E4E9` | "x - camera not on this screen" (15 bytes) | `JSR wide_cull_screen / BCS $E4FA` |
| `$EFE8` | `LDA $2F / BNE $EF8C / CLC / RTS` | `JMP wide_cull_still` |
| `$EEBE`, `$EFB7` | `LDA $0420,X / AND #$03 / BEQ` | `JSR wide_hit_flags / BEQ` (same target) |
| `$E612` (Japan `$E60F`) | `SEC / LDA $2E / SBC $06E0,X / BCS / EOR #$FF / ADC #1` (a weapon's distance across) | `JSR wide_weapon_dx` |
| `$C087` (component `smooth_scroll`) | `JSR $C427` (the frame's wait) | `JSR wide_smooth` |
| `$CE7D` | `SEC / LDA $0460,X / SBC $1F / STA $00 / LDA $0440,X / SBC $20` | `JSR wide_draw_origin` |
| `$CECE` | the 13-byte add and carry tests of a sprite's x | `JSR wide_sprite_x / BCS $CEDB / JMP $CEE2` (the loop around it is replaced, see `$CE9A`) |
| `$CC6C` | the loop hiding the 64 sprites | `JMP wide_clear_oam` |
| `$CE9A` | `LDX $06 / LDY $07` (head of an object's sprite loop) | `JMP wide_draw_loop` |
| `$CFAD`, `$CFC9`, `$CFCE`, `$CFD3` | `STA $0200,X`, `$0201,X`, `$0202,X`, `$0203,X` | `JSR wide_put_y` / `_tile` / `_attribute` / `_x` |
| `$D763` | `TYA / STA $0100,X` | `JSR wide_spawned` |
| bank 14 `$9283` | `LDY $0400,X` | `JSR wide_wake` |
| bank 14 `$8D23` | `SEC / LDA $0470,X / SBC $1F / STA $0C` (a platform under Mega Man) | `JSR wide_platform_x` |
| bank 14 `$8D8A` | `SEC / LDA $0462,X / SBC $1F / STA $0C` (an Item under Mega Man) | `JSR wide_item_x` |
| bank 14 `$AF9D` | `JSR $AF4C` (a cloud devil marker resets its palette) | `JSR wide_tikki_reset` |
| bank 14 `$95AB` | `LDY #$17 / JSR $998D` (the shrimp spawner sets palette 2 to the water's) | `JSR wide_water_palette / NOP / NOP` |
| `$E596` | `LDA $4B / BNE $E5CC / SEC` (an enemy's touch) | `JSR wide_touch / BNE $E5CC` |
| bank 11 `$A564` | `LDA $4B / BNE $A59C / LDY $B3` (other damage) | `JSR wide_hurt / BNE $A59C / NOP` |
| bank 14 `$8A5E`, `$8CC2` | `LDA #0 / STA $2C / JMP $C10B` (a spike kills) | `JSR wide_spike / JMP $8A65` (or `$8CC9`) `/ NOP` |

`$EF8C` is the game's own removal (it also lets an enemy of the list spawn again); `$CEDB` hides a
sprite (OAM y `$F8`).

## 5. Options

The options the player can turn on or off (Video menu, "Hack options"); Zaxnes writes their bits at
`$500A` every frame, the hack reads them there (`WIDE_OPTIONS`).

| Bit | Key | Label | Default | Effect |
|---|---|---|---|---|
| 0 | `margin_enemies` (`enemies_in_margins` until 2026-12-23) | Enemies in the margins / Ennemis dans les marges | on | off, `MOBJ = 0`: enemies spawn, live and are removed at the original edges (the background of the margins stays) |
| 1 | `invincible` | Invincible | off | a testing aid: no damage, spikes harmless (`wide_touch`, `wide_hurt`, `wide_spike`); falling off the screen still kills |
| 2 | `no_slowdown` | No slowdown / Sans ralentissements | on | 255 lines of overclock instead of 64: the game never runs late (no lag frame) |
| 3 | `smooth_scroll` | Smooth scrolling (from game RAM) / Défilement lissé (RAM du jeu) | off | a component of its own (with or without the widescreen): the camera reported at the frame's wait (`$C087`, section 2) |
| 5 | `margin_freeze` | Enemies asleep in the margins / Ennemis figés dans les marges | **off** (the common default) | on: an enemy that spawns in a margin is dormant until it reaches the original screen (the hack's behaviour until 2026-12-23) |
| 6 | `margin_freeze_tint` | Asleep enemies in grey / Ennemis figés en gris | **off** (the common default) | the dormant enemies' sprites flagged (bit 0 at `$5101 + 4n`, `$5401 + 4n` on the second page): Zaxnes draws them grey |
| 7 | `megaman_attacks_4_3` | Mega Man's attacks limited to 4:3 / Attaques de Mega Man limitées au 4:3 | **off** (the common default) | off: his weapons live within the margins and hit the enemies there (section 2); on, they keep the original limits |

The options live in Zaxnes (`rust/crates/zax-nes/src/builtin_patches.rs`, `CATALOGUE`); the ROM does
not depend on them being set (all 0 is the hack without enemies in the margins, 64 lines).

## 6. Building

Requirements: cc65 (ca65, ld65; run through WSL when not on the PATH), Python 3, the source ROM.

```
python -I tools/build.py "Mega Man 2 (USA).nes" build/mm2wide.bps
```

assembles `src/wide.s` for `$F300`-`$F8FF` (`-g`, labels from `ld65 -Ln`), checks the code space is
still `$FF`, writes the code and the hooks, `build/mm2wide.nes` and the BPS patch (`tools/make_bps.py`,
SourceRead / TargetRead only). `WIDE_SKIP=<hex addresses>` leaves hooks out, for testing.

## 7. Limits

* With the enemies asleep (option on), more of them wait in the margins: on a 3000-frame run of
  Wood Man's stage the game misses 84 to 91 frames even with "No slowdown" (the hack before had
  20 there, asleep always; awake, the default, none). Not studied yet.
* Weapons flying on into the margins live longer: the buster's three shots are in use longer, so
  Mega Man fires a little less often while they are out.

* Enemies a stage's own code removes when off the screen, other than through the routines above,
  still go at the original edge.
* More enemies alive means more CPU time: at 64 lines of overclock the game's slowdowns come more
  often (a 2216-frame Air Man run: 230 lag frames with the enemies in the margins); "No slowdown"
  (255 lines) leaves none, the game's own included.
* No vertical margin yet (the decoder draws the sides only).
* Objects that share a resource with another one (a background palette, as the cloud devils and the
  lantern fish do) can meet in a wide view where the original screen never shows them together;
  the two cases met so far are handled (section 2), others may remain.

---

## Appendices

### A. `src/wide.s`

```asm
; Mega Man 2 (USA) widescreen hack: the code the patched fixed bank calls.
;
; Assembled for $F300 of the fixed bank (PRG bank 15), the unused $FF fill from $F2E3 to $F8FF;
; or, with PACK defined (a Zaxnes hack pack), for $2000: the extension's execution zone, which
; Zaxnes shows to instruction fetches only from power-on, the extension unlocked: no reset hook
; then, and no unlock in the NMI (the code only runs while the extension is unlocked). Data reads
; at $2000-$2FFF reach the PPU: the code reads no data of its own (its variables are in the
; extension's RAM, at $3200 in a pack).
; Talks to the Zaxnes widescreen extension (rust/docs/WIDESCREEN-EXTENSION.md); the background of
; the margins comes from the emulator's Mega Man 2 margin decoder, the hack does the objects:
;
;  * enemies (object slots $10-$1F) spawn when they come within the margin of the screen, and
;    live until they leave it, all within the section being played (screens $14-$15);
;  * every object's sprites get the high byte of their 16-bit x, so they show in the margins;
;  * an enemy outside the original screen touches nothing and nothing touches it: the game's
;    collisions work on 8-bit screen x, and keep doing so on the original screen only;
;  * Mega Man keeps the original limits; his weapons (slots $01-$0F) live within the margins and
;    hit the enemies there, unless the option megaman_attacks_4_3 keeps them to the original
;    screen (their hit test across in 16 bits from the objects' level x past it);
;  * an enemy that spawns in a margin is dormant (drawn, not run) until it reaches the original
;    screen only with the option margin_freeze (off by default: it lives there at once), drawn
;    in grey with margin_freeze_tint;
;  * the camera is reported to Zaxnes at the frame's wait (the component smooth_scroll).
;
; With a margin of 0 every routine does exactly what the code it replaces does.

; The extension's registers and RAM: at $5000-$5FFF, or, in a pack, at $3000-$3FFF, where the
; execution zone holds them for its own instructions (Zaxnes, BuiltinPatch::zone_data):
; $5000-$5FFF is then the cartridge's alone (an MMC5 conversion keeps its registers there).
.ifdef PACK
EXT             = $3000
.else
EXT             = $5000
.endif
WIDE_SIG        = EXT + $000         ; W: unlock "WIDE"; R: $57 once unlocked
WIDE_HOST       = EXT + $002         ; R: margin the host offers on each side
WIDE_REQ        = EXT + $003         ; W: margin asked for
WIDE_LEFT       = EXT + $004         ; W: background extents (the decoder draws the margins)
WIDE_RIGHT      = EXT + $005
WIDE_OVERCLOCK  = EXT + $006         ; W: extra CPU time each frame, in scanlines
WIDE_LAYOUT     = EXT + $007         ; W: bit 1, sprites free of the background extents
WIDE_OPTIONS    = EXT + $00A         ; R: the options the player turned on (bit 0: enemies in the margins,
                                ; bit 1: invincible, bit 2: no slowdown, bit 3: smooth scrolling,
                                ; bit 5: enemies asleep in the margins, bit 6: asleep in grey,
                                ; bit 7: Mega Man's attacks kept to 4:3)
OPT_SMOOTH      = $08
OPT_FREEZE      = $20
OPT_TINT        = $40
OPT_ATTACKS_4_3 = $80
REPORT          = EXT + $7F0         ; the camera report of the smooth scrolling (+1 x, +2 x high,
                                ; +3 its fraction; the status last)
WIDE_SPRHI      = EXT + $100         ; W: high byte of the x of sprite n at $5100 + 4n
EXTRA_OAM       = EXT + $300         ; the second sprite page ($5007 bit 2), OAM format
EXTRA_SPRHI     = EXT + $400         ; high byte of the x of its sprite n at $5400 + 4n
OAM             = $0200

MAX_MARGIN      = 248           ; the widest margin the extension's 8-bit registers carry
.ifndef OVERCLOCK_LINES
OVERCLOCK_LINES = 64            ; pays for the hack's work and the enemies of the margins
NO_SLOWDOWN_LINES = 255         ; with the option "No slowdown": the game never runs late
.endif

; Variables in the extension's RAM.
WV_M            = EXT + $200         ; margin of this frame
WV_LOL          = EXT + $201         ; screen x range objects may live in: [LO, HI), signed 16-bit
WV_LOH          = EXT + $202
WV_HIL          = EXT + $203
WV_HIH          = EXT + $204
WV_SL           = EXT + $205         ; screen x of the object at hand, signed 16-bit
WV_SH           = EXT + $206
WV_T0           = EXT + $207
WV_T1           = EXT + $208
WV_PAGE         = EXT + $209         ; bit 7: the sprites being placed go to the second page
WV_XCORR        = EXT + $20B         ; screens the objects are drawn back by: 1 in a vertical transition
WV_MOBJ         = EXT + $20A         ; margin enemies spawn and live in: WV_M, or 0 with the option off
WV_DORMANT      = EXT + $220         ; + slot ($10-$1F): non-zero while an enemy that spawned out of
                                ; sight has not come onto the original screen yet
WV_FREEZE_ON    = EXT + $240         ; non-zero: enemies that spawn in a margin are dormant (option)
WV_TINT_ON      = EXT + $241         ; non-zero: the dormant enemies in grey (option)
WV_TINT         = EXT + $242         ; the flags of the sprites of the object being drawn
WV_MWEAP        = EXT + $243         ; margin Mega Man's weapons live in (0: kept to 4:3)
WV_CAM_PREV     = EXT + $244         ; the smooth scrolling: the camera x and Mega Man's last frame
WV_PX_PREV      = EXT + $245
WV_SAVE_Y       = EXT + $246         ; a weapon's hit test: Y kept
WV_DL           = EXT + $247         ; its distance across, 16-bit
WV_DH           = EXT + $248

; Game RAM (original meanings).
CAM_LO          = $1F           ; camera x, pixel
CAM_HI          = $20           ; camera x, screen
SECTION_FIRST   = $14           ; first screen of the section
SECTION_LAST    = $15           ; last screen of the section
OBJ_FLAGS       = $0420         ; object flags: bit 7 active
OBJ_X_HI        = $0440         ; object x, screen
OBJ_X_LO        = $0460         ; object x, pixel

ORIGINAL_RESET  = $F2D1
.ifdef JAPAN
KILL            = $EF6A         ; Rockman 2 (Japan): its fixed bank's code $22 earlier there
.else
KILL            = $EF8C         ; removes object X (and lets its enemy spawn again), SEC / RTS
.endif
NEXT_ENEMY      = $9299         ; bank 14: the enemy loop's next slot
TIKKI_PALETTE   = $AF4C         ; bank 14: writes step Y/4 of a cloud devil's fade-in to palette X
LAST_SLOT       = $1F           ; the last enemy slot
DEATH           = $C10B         ; Mega Man dies ($2C: how)
PALETTE_2       = $998D         ; bank 14: background palette 2, colours 1-3 = $99F9 + Y - 2 .. Y
LANTERN_FISH    = $0F           ; Bubble Man's lantern fish
FRAME_SOUND     = $C427         ; the frame's wait's first call (then $1D cleared, the wait)
MEGAMAN_X_FRAC  = $0480         ; Mega Man's x fraction (slot 0)
ENEMY_SLOT      = $2B           ; the enemy loop's slot
ENEMY_SCREEN_LO = $2E           ; the enemy's screen x, low and high bytes (the enemy loop)
ENEMY_SCREEN_HI = $2F
SCREEN_X        = $06E0         ; per slot: the screen x the hit tests use (low byte)
STAGE_ENEMY_TYPE = $B900        ; stage bank: the type of each entry of the enemy list
FIRST_ENEMY     = $10

.segment "CODE"
.ifdef PACK
.org $2000
.else
.org $F300

; ---------------------------------------------------------------------------- ;
; Reset ($FFE4, in place of JMP $F2D1).
wide_reset:
    JSR      wide_unlock
    JMP      ORIGINAL_RESET

wide_unlock:
    LDA      #$57
    STA      WIDE_SIG
    LDA      #$49
    STA      WIDE_SIG
    LDA      #$44
    STA      WIDE_SIG
    LDA      #$45
    STA      WIDE_SIG
    LDA      #$00
    STA      WV_M
    RTS
.endif

; ---------------------------------------------------------------------------- ;
; NMI ($CFFD, in place of LDA $F7 / AND #$7C / STA $F7; the BPS build only): the extension's
; settings for the next frame (unlocked again first if a state made without the hack left it
; locked). The pack leaves the NMI alone: its vblank is full in a vertical transition (the rows and
; attributes of the next section), and the settings' cycles there pushed the game's scroll writes
; past it (the picture scrolled wrong); it sets them from wide_clear_oam, in the frame's logic.
.ifndef PACK
wide_nmi:
    LDA      WIDE_SIG
    CMP      #$57
    BEQ      @set
    JSR      wide_unlock
@set:
    JSR      wide_settings
    LDA      $F7
    AND      #$7C
    STA      $F7
    RTS
.endif

; The extension's settings: the margin, the extents, the layout and the overclock.
wide_settings:
    LDA      WIDE_HOST
    CMP      #MAX_MARGIN
    BCC      @margin
    LDA      #MAX_MARGIN
@margin:
    STA      WV_M
    STA      WIDE_REQ
    LDA      WIDE_OPTIONS               ; enemies in the margins (option bit 0)
    AND      #$01
    BEQ      @objects
    LDA      WV_M
@objects:
    STA      WV_MOBJ
    BEQ      @weapons                   ; Mega Man's weapons in the margins, unless kept to 4:3
    LDA      WIDE_OPTIONS
    AND      #OPT_ATTACKS_4_3
    BEQ      @reach
    LDA      #$00
    BEQ      @weapons
@reach:
    LDA      WV_MOBJ
@weapons:
    STA      WV_MWEAP
    LDA      WIDE_OPTIONS               ; enemies asleep in the margins, in grey
    AND      #OPT_FREEZE
    STA      WV_FREEZE_ON
    LDA      WIDE_OPTIONS
    AND      #OPT_TINT
    STA      WV_TINT_ON
    LDA      #$00
    STA      WIDE_LEFT
    STA      WIDE_RIGHT
    LDA      #$0E                       ; sprites free of the extents, second sprite page,
                                        ; high bytes kept (every sprite placed gets one)
    STA      WIDE_LAYOUT
    LDA      WIDE_OPTIONS               ; no slowdown (option bit 2): nearly a frame more
    AND      #$04
    BEQ      @overclock
    LDA      #NO_SLOWDOWN_LINES - OVERCLOCK_LINES
@overclock:
    CLC
    ADC      #OVERCLOCK_LINES
    STA      WIDE_OVERCLOCK
    RTS

; ---------------------------------------------------------------------------- ;
; The screen x range objects of slot X may live in, into WV_LO/WV_HI:
;   LO = max(-M, section start - camera), HI = min(256 + M, section end - camera),
; M being 0 for Mega Man (slot 0), WV_MWEAP for his weapons. The original's range is [0, 256).
wide_bounds:
    LDA      WV_MOBJ
    CPX      #FIRST_ENEMY
    BCS      @margin
    LDA      WV_MWEAP
    CPX      #$01
    BCS      @margin
    LDA      #$00
@margin:
    STA      WV_T0
    SEC                                 ; LO = section start - camera
    LDA      #$00
    SBC      CAM_LO
    STA      WV_LOL
    LDA      SECTION_FIRST
    SBC      CAM_HI
    STA      WV_LOH
    CLC                                 ; LO + M < 0: LO = -M
    LDA      WV_LOL
    ADC      WV_T0
    LDA      WV_LOH
    ADC      #$00
    BPL      @hi
    SEC
    LDA      #$00
    SBC      WV_T0
    STA      WV_LOL
    LDA      #$00
    SBC      #$00
    STA      WV_LOH
@hi:
    SEC                                 ; HI = section end - camera
    LDA      #$00
    SBC      CAM_LO
    STA      WV_HIL
    LDA      SECTION_LAST
    SBC      CAM_HI
    CLC
    ADC      #$01
    STA      WV_HIH
    SEC                                 ; HI - (256 + M) >= 0: HI = 256 + M
    LDA      WV_HIL
    SBC      WV_T0
    LDA      WV_HIH
    SBC      #$01
    BMI      @rts
    LDA      WV_T0
    STA      WV_HIL
    LDA      #$01
    STA      WV_HIH
@rts:
    RTS

; WV_S = screen x of object X (object x - camera).
wide_screen_x:
    SEC
    LDA      OBJ_X_LO,x
    SBC      CAM_LO
    STA      WV_SL
    LDA      OBJ_X_HI,x
    SBC      CAM_HI
    STA      WV_SH
    RTS

; Carry set when WV_S - (WV_LO + A) < 0 (A an unsigned offset).
wide_below_lo:
    CLC
    ADC      WV_LOL
    STA      WV_T1
    LDA      WV_LOH
    ADC      #$00
    STA      WV_T0
    LDA      WV_SL
    CMP      WV_T1
    LDA      WV_SH
    SBC      WV_T0
    BMI      @below
    CLC
    RTS
@below:
    SEC
    RTS

; Carry set when WV_S - (WV_HI - A) >= 0 (A an unsigned offset).
wide_from_hi:
    STA      WV_T1
    SEC
    LDA      WV_HIL
    SBC      WV_T1
    STA      WV_T1
    LDA      WV_HIH
    SBC      #$00
    STA      WV_T0
    LDA      WV_SL
    CMP      WV_T1
    LDA      WV_SH
    SBC      WV_T0
    BMI      @inside
    SEC
    RTS
@inside:
    CLC
    RTS

; ---------------------------------------------------------------------------- ;
; Object moved left ($EF43, in place of the 8-bit test "off the screen, or x < 8"): carry set
; when it goes (x < LO + 8, or x >= HI). $08 gets the screen x low byte, as before.
wide_cull_left:
    JSR      wide_bounds
    JSR      wide_screen_x
    LDA      WV_SL
    STA      $08
    LDA      #$08
    JSR      wide_below_lo
    BCS      @rts
    LDA      #$00
    JMP      wide_from_hi
@rts:
    RTS

; Object moved right ($EF75, in place of "off the screen, or x >= 248"): carry set when it goes
; (x >= HI - 8, or x < LO).
wide_cull_right:
    JSR      wide_bounds
    JSR      wide_screen_x
    LDA      WV_SL
    STA      $08
    LDA      #$08
    JSR      wide_from_hi
    BCS      @rts
    LDA      #$00
    JMP      wide_below_lo
@rts:
    RTS

; Object still on the screen? ($E4E9, in place of "x - camera not on this screen"): carry set
; when it goes (x < LO or x >= HI).
wide_cull_screen:
    JSR      wide_bounds
    JSR      wide_screen_x
    LDA      #$00
    JSR      wide_below_lo
    BCS      @rts
    LDA      #$00
    JMP      wide_from_hi
@rts:
    RTS

; Object that did not move sideways ($EFE8, in place of LDA $2F / BNE $EF8C / CLC / RTS: removed
; when off the screen): removed when outside [LO, HI).
wide_cull_still:
    JSR      wide_cull_screen
    BCC      @keep
    JMP      KILL
@keep:
    RTS

; ---------------------------------------------------------------------------- ;
; Collision flags of object X ($EEBE and $EFB7, in place of LDA $0420,X / AND #$03): 0 (Z set)
; when the object is outside the original screen, so it touches nothing.
wide_hit_flags:
    LDA      $0420,x
    AND      #$03
    BEQ      @rts
    STA      WV_T1
    JSR      wide_screen_x
    LDA      WV_SH
    BEQ      @on
    LDA      WV_MWEAP                   ; outside the screen: the weapons' hits only, with them
    BEQ      @none                      ; in the margins (Mega Man's touch never)
    LDA      WV_T1
    AND      #$02
    RTS
@none:
    LDA      #$00
    RTS
@on:
    LDA      WV_T1
@rts:
    RTS

; Mega Man standing on an object (bank 14, $8CF4): the game takes the object's screen x on 8 bits
; ($0C), the distance to Mega Man's on 8 bits too. An object 256 pixels away in a margin (Bubble
; Man's falling platforms) then lies under him: he stands on nothing, and the platform counts him
; on it and falls on its own. Past the original screen the object is out of reach: A is made 128
; pixels from Mega Man ($08), wider than any platform; on it, the game's own value.

; $8D23, in place of SEC / LDA $0470,X / SBC $1F / STA $0C (X the enemy slot - $10): the stage's
; platforms; $8D8A, in place of SEC / LDA $0462,X / SBC $1F / STA $0C (X the slot - 2): Items 1-3.
wide_platform_x:
    SEC
    LDA      $0470,x
    SBC      CAM_LO
    STA      $0C
    LDA      $0450,x
    JMP      wide_platform_reach
wide_item_x:
    SEC
    LDA      $0462,x
    SBC      CAM_LO
    STA      $0C
    LDA      $0442,x
wide_platform_reach:
    SBC      CAM_HI
    BEQ      @on
    LDA      WV_M
    BEQ      @on
    LDA      $08
    EOR      #$80
    RTS
@on:
    LDA      $0C
    RTS

; A weapon's hit test across ($E612, in place of SEC / LDA $2E / SBC $06E0,X / BCS / EOR #$FF /
; ADC #$01: A = the 8-bit distance from enemy $2B to weapon X). Both on the original screen: the
; game's test. Otherwise their level x apart, in 16 bits: $FF when 256 or more (no hit).
wide_weapon_dx:
    LDA      ENEMY_SCREEN_HI
    BNE      @wide
    JSR      wide_screen_x              ; the weapon's screen x
    LDA      WV_SH
    BNE      @wide
    SEC
    LDA      ENEMY_SCREEN_LO
    SBC      SCREEN_X,x
    BCS      @rts
    EOR      #$FF
    ADC      #$01
@rts:
    RTS
@wide:
    STY      WV_SAVE_Y
    LDY      ENEMY_SLOT
    SEC
    LDA      OBJ_X_LO,y
    SBC      OBJ_X_LO,x
    STA      WV_DL
    LDA      OBJ_X_HI,y
    SBC      OBJ_X_HI,x
    STA      WV_DH
    BPL      @positive
    SEC                                 ; |d|
    LDA      #$00
    SBC      WV_DL
    STA      WV_DL
    LDA      #$00
    SBC      WV_DH
    STA      WV_DH
@positive:
    LDY      WV_SAVE_Y
    LDA      WV_DH
    BNE      @far
    LDA      WV_DL
    RTS
@far:
    LDA      #$FF
    RTS

; ---------------------------------------------------------------------------- ;
; Sprite drawing. Origin ($CE7D, in place of SEC / LDA $0460,X / SBC $1F / STA $00 /
; LDA $0440,X / SBC $20): $00 = screen x low byte, WV_S = the 16-bit screen x.
wide_draw_origin:
    LDA      #$00                       ; a dormant enemy in grey (option): its sprites' flags
    CPX      #FIRST_ENEMY
    BCC      @tint
    LDA      WV_TINT_ON
    BEQ      @tint
    LDA      WV_DORMANT,x
    BEQ      @tint
    LDA      #$01
@tint:
    STA      WV_TINT
    JSR      wide_screen_x
    SEC                                 ; drawn back by WV_XCORR screens (a vertical transition)
    LDA      WV_SH
    SBC      WV_XCORR
    STA      WV_SH
    LDA      WV_SL
    STA      $00
    RTS

; One sprite ($CECE, in place of the 8-bit add and its off-screen tests): A = the sprite's
; signed x offset, X = its OAM offset. Carry set: hidden (outside [-M, 256 + M)); otherwise
; A = OAM x and the high byte is written for the extension.
wide_sprite_x:
    STA      WV_T1
    LDA      #$00
    BIT      WV_T1
    BPL      @positive
    LDA      #$FF
@positive:
    STA      WV_T0                      ; sign of the offset
    CLC
    LDA      WV_SL
    ADC      WV_T1
    STA      WV_T1                      ; x low
    LDA      WV_SH
    ADC      WV_T0
    STA      WV_T0                      ; x high
    BMI      @left
    BEQ      @show                      ; 0 <= x < 256
    CMP      #$01
    BNE      @hide
    LDA      WV_T1                      ; 256 <= x: below 256 + M?
    CMP      WV_M
    BCS      @hide
    BCC      @show
@left:
    CMP      #$FF
    BNE      @hide
    LDA      WV_T1                      ; x < 0: x + M >= 0?
    CLC
    ADC      WV_M
    BCC      @hide
@show:
    LDA      WV_T0
    BIT      WV_PAGE
    BMI      @second
    STA      WIDE_SPRHI,x
    LDA      WV_TINT
    STA      WIDE_SPRHI + 1,x
    JMP      @low
@second:
    STA      EXTRA_SPRHI,x
    LDA      WV_TINT
    STA      EXTRA_SPRHI + 1,x
@low:
    LDA      WV_T1
    CLC
    RTS
@hide:
    SEC
    RTS

; ---------------------------------------------------------------------------- ;
; Spawn window ($D65F, in place of $0B:$0A = camera, $09:$08 = camera + 255): widened by the
; margin, within the section being played.
wide_spawn_window:
    SEC                                 ; left = camera - M
    LDA      CAM_LO
    SBC      WV_MOBJ
    STA      $0A
    LDA      CAM_HI
    SBC      #$00
    STA      $0B
    BCC      @left_section              ; before the level
    CMP      SECTION_FIRST
    BCS      @right
@left_section:
    LDA      #$00                       ; before the section: its start
    STA      $0A
    LDA      SECTION_FIRST
    STA      $0B
@right:
    CLC                                 ; right = camera + 255 + M
    LDA      CAM_LO
    ADC      #$FF
    STA      $08
    LDA      CAM_HI
    ADC      #$00
    STA      $09
    CLC
    LDA      $08
    ADC      WV_MOBJ
    STA      $08
    LDA      $09
    ADC      #$00
    STA      $09
    CMP      SECTION_LAST
    BCC      @rts
    BEQ      @rts
    LDA      #$FF                       ; past the section: its last pixel
    STA      $08
    LDA      SECTION_LAST
    STA      $09
@rts:
    RTS

; ---------------------------------------------------------------------------- ;
; The stage list's spawns ($D68B camera going left, $D6FA going right, in place of JSR $D753;
; Y the entry). What comes down from above (Bubble Man's jellyfish, shrimp and crab generators,
; Metal Man's clowns on wheels) spawns at the original edges, as in the game: born in a margin, it
; would fall ahead of Mega Man, no longer on him. So do Air Man's lightning lords' clouds: born in
; the margin, the lord never threw its lightning and the clouds, the stage's platforms, no longer
; came by when Mega Man needs them. Until it reaches the original screen the loop
; stops there (the list is sorted by x: the entries after it wait too, as in the game).
.ifdef JAPAN
SPAWN           = $D750         ; spawns stage list entry Y
SPAWN_LEFT_DONE = $D68F         ; after the loop of entries coming in on the left
SPAWN_RIGHT_DONE = $D6FE        ; after the loop of entries coming in on the right
.else
SPAWN           = $D753
SPAWN_LEFT_DONE = $D692
SPAWN_RIGHT_DONE = $D701
.endif
wide_spawn_left:
    JSR      wide_ceiling_wait
    BCS      @wait
    JMP      SPAWN
@wait:
    PLA                                 ; out of the loop, the entry left pending
    PLA
    JMP      SPAWN_LEFT_DONE
wide_spawn_right:
    JSR      wide_ceiling_wait
    BCS      @wait
    JMP      SPAWN
@wait:
    PLA
    PLA
    JMP      SPAWN_RIGHT_DONE

; C set when entry Y comes from above and is not yet on the original screen.
wide_ceiling_wait:
    LDA      WV_MOBJ
    BEQ      @spawn                     ; margin enemies off: the original window already
    LDA      $B900,y                    ; (compares: the pack's code zone reads back as the PPU)
    CMP      #$03                       ; Bubble Man: shrimp, jellyfish, crab generators (y 8)
    BEQ      @above
    CMP      #$05
    BEQ      @above
    CMP      #$07
    BEQ      @above
    CMP      #$09
    BEQ      @above
    CMP      #$29                       ; Metal Man: clown on a wheel (falls in)
    BEQ      @above
    CMP      #$3E                       ; Air Man: lightning lord's cloud (a platform)
    BEQ      @above
@spawn:
    CLC
    RTS
@above:
    SEC                                 ; its x on the original screen (0-255 from the camera)?
    LDA      $B700,y
    SBC      CAM_LO
    LDA      $B600,y
    SBC      CAM_HI
    BEQ      @spawn
    SEC
    RTS

; ---------------------------------------------------------------------------- ;
; Sprite pages. The console has 64 sprites; the extension a second page of 64 at $5300, which the
; game's sprite loop moves on to when the first is full, instead of stopping (the objects left
; over then flickered, the game drawing them in the other order every other frame).

; $CC6C (in place of the loop that hides the 64 sprites): both pages, their high bytes back to
; 0 (they are kept from one page to the next: the page and its high bytes are rebuilt together),
; back to the first page.
wide_clear_oam:
.ifdef PACK
    JSR      wide_settings
.endif
    ; Mega Man (slot 0) is always on the screen: drawn a screen away from the camera's, a vertical
    ; transition has moved the objects' screens ahead of it (the game draws with the low byte
    ; only, $CE7D): this frame's objects are drawn back by that screen.
    LDX      #$00
    STX      WV_XCORR
    LDA      OBJ_FLAGS
    BPL      @set
    JSR      wide_screen_x
    LDA      WV_SH
    CMP      #$01
    BEQ      @transition
    CMP      #$FF
    BNE      @set
@transition:
    STA      WV_XCORR
@set:
    LDX      #$00
@hide:
    LDA      #$00
    STA      WIDE_SPRHI,x
    STA      EXTRA_SPRHI,x
    LDA      #$F8
    STA      OAM,x
    STA      EXTRA_OAM,x
    INX
    BNE      @hide
    STX      WV_PAGE
    RTS

; Stores A at byte k of the sprite at offset X of the page in use (flags N and V change).
.macro PUT k
    BIT      WV_PAGE
    BMI      :+
    STA      OAM+k,x
    JMP      :++
:   STA      EXTRA_OAM+k,x
:
.endmacro

; The writes of the energy bars' sprites ($CFAD, $CFC9, $CFCE, $CFD3, in place of STA $020k,X).
wide_put_y:
    PUT      0
    RTS
wide_put_tile:
    PUT      1
    RTS
wide_put_attribute:
    PUT      2
    RTS
wide_put_x:
    PUT      3
    PHA                                 ; the bars are on the original screen: high byte 0
    LDA      #$00
    BIT      WV_PAGE
    BMI      @second
    STA      WIDE_SPRHI,x
    PLA
    RTS
@second:
    STA      EXTRA_SPRHI,x
    PLA
    RTS

; The sprite loop of one object ($CE9A-$CEF8, entered in place of LDX $06 / LDY $07): the
; original's, the sprites written to the page in use; carry set on return when both are full.
; $04 sprites, $07 index in the tile/attribute list ($08) and the position list ($0A), $00/$01
; screen x/y, $02 horizontal flip, $03 palette override, $06 OAM offset.
wide_draw_loop:
@sprite:
    LDX      $06
    LDY      $07
    LDA      ($08),y                    ; tile
    PUT      1
    CLC
    LDA      ($0A),y                    ; y
    ADC      $01
    PUT      0
    INY
    LDA      $03
    BEQ      @own_palette
    LDA      ($08),y
    AND      #$F0
    ORA      $03
    BNE      @attribute
@own_palette:
    LDA      ($08),y
@attribute:
    EOR      $02
    PUT      2
    LDA      $02
    BEQ      @offset
    LDA      ($0A),y                    ; flipped: the mirrored offset
    TAY
    LDA      $8600,y
    JMP      @x
@offset:
    LDA      ($0A),y
@x:
    JSR      wide_sprite_x
    BCS      @hidden
    PUT      3
    CLC
    TXA
    ADC      #$04
    STA      $06
    BEQ      @full
@next:
    INC      $07
    INC      $07
    DEC      $04
    BNE      @sprite
    CLC
    RTS
@hidden:
    LDA      #$F8
    PUT      0
    JMP      @next
@full:
    BIT      WV_PAGE                    ; the first page: on to the second
    BMI      @both
    LDA      #$80
    STA      WV_PAGE
    JMP      @next
@both:
    SEC
    RTS

; ---------------------------------------------------------------------------- ;
; Dormant enemies. An enemy of the stage list that spawns in a margin shows but does not move
; until it comes onto the original screen; from then on it lives as the original does, margins
; included.

; Spawn ($D763, in place of TYA / STA $0100,X; X the enemy slot - $10, Y its list entry, the
; stage bank mapped). Enemies that draw themselves into the background (Air Man's cloud devils)
; are never dormant: they draw as soon as they spawn, as the original does at its screen edge.
wide_spawned:
    TYA
    STA      $0100,x
    LDA      STAGE_ENEMY_TYPE,y
    CMP      #TIKKI                     ; compared inline: no table in the code (the pack's
    BEQ      @awake                     ; code is read by instruction fetches only)
    CMP      #TIKKI + 1
    BEQ      @awake
    LDA      WV_FREEZE_ON               ; asleep only with the option (else awake at once)
    BEQ      @set
    LDA      #$01
    BNE      @set
@awake:
    LDA      #$00
@set:
    STA      WV_DORMANT+FIRST_ENEMY,x
    LDY      $0100,x                    ; Y back to the list entry
    RTS

TIKKI           = $40                   ; Air Tikki (cloud devil), both kinds: $40 and $41

; The enemy loop (bank 14, $9283, in place of LDY $0400,X; $2E/$2F the enemy's screen x): a
; dormant enemy off the original screen skips its behaviour (it is still removed past the
; margins); one on it wakes up.
wide_wake:
    LDA      WV_DORMANT,x
    BEQ      @behave
    LDA      $2F
    BNE      @asleep
    LDA      #$00
    STA      WV_DORMANT,x
@behave:
    LDY      $0400,x
    RTS
@asleep:
    JSR      wide_cull_screen
    BCC      @skip
    JSR      KILL
@skip:
    PLA                                 ; not back to the loop's dispatch: its next slot
    PLA
    JMP      NEXT_ENEMY

; ---------------------------------------------------------------------------- ;
; Air Man's cloud devils share two background palettes: a head of type $40 is drawn in palette 2,
; one of type $41 in palette 3. A marker of the stage list (type $42 or $43) sets its palette back
; to the first step of the fade-in (sky) when it reaches the screen, so that the next head of
; that type fades in; on the original screen the head before it is gone by then, in a wide view
; it is still in the left margin and would vanish with it. So the palette is reset only when no
; head of that type is alive; otherwise the next head finds it in colour and shows at once (the
; game's own test, $AE61).

; Bank 14, $AF9D, in place of JSR $AF4C (X the palette's offset in the buffer, $08 or $0C; Y 0).
wide_tikki_reset:
    TXA
    LSR
    LSR
    CLC
    ADC      #$3E                       ; $08 -> $40, $0C -> $41
    STA      WV_T0
    LDY      #LAST_SLOT
@slot:
    LDA      $0420,y
    BPL      @next
    LDA      $0400,y
    CMP      WV_T0
    BEQ      @kept
@next:
    DEY
    CPY      #FIRST_ENEMY - 1
    BNE      @slot
    LDY      #$00
    JMP      TIKKI_PALETTE
@kept:
    RTS

; ---------------------------------------------------------------------------- ;
; Bubble Man's lantern fish is drawn in background palette 2 and sets its colours every frame;
; the shrimp spawner (type $03) sets that palette to the water's every frame. Whichever of the two
; the enemy loop runs last wins: with the enemies of the margins the fish can spawn into a slot
; before the spawner's and stay invisible. So the spawner leaves the palette alone while a lantern
; fish is alive.

; Bank 14, $95AB, in place of LDY #$17 / JSR PALETTE_2.
wide_water_palette:
    LDY      #LAST_SLOT
@slot:
    LDA      $0420,y
    BPL      @next
    LDA      $0400,y
    CMP      #LANTERN_FISH
    BEQ      @fish
@next:
    DEY
    CPY      #FIRST_ENEMY - 1
    BNE      @slot
    LDY      #$17
    JMP      PALETTE_2
@fish:
    RTS

; ---------------------------------------------------------------------------- ;
; Invincibility (option bit 1, a testing aid): Mega Man takes no damage and spikes do not kill him.
; Falling off the bottom of the screen still does.

; Bank 11, $A564, in place of LDA $4B / BNE no_damage / LDY $B3 (then BNE no_damage, $A567):
; Z clear when the hit does nothing (the hit timer $4B running, or invincible), Y = $B3.
wide_hurt:
    LDY      $B3
; An enemy's touch ($E596, in place of LDA $4B / BNE no_damage / SEC, then BNE no_damage): the
; same test, C set.
wide_touch:
    LDA      WIDE_OPTIONS
    AND      #$02
    ORA      $4B
    SEC
    RTS

; Bank 14, $8A5E and $8CC2, in place of LDA #$00 / STA $2C / JMP DEATH (then JMP past it): a spike
; tile met with the hit timer off. Invincible, back to the caller's next test, A kept.
wide_spike:
    PHA
    LDA      WIDE_OPTIONS
    AND      #$02
    BEQ      @die
    PLA
    RTS
@die:
    PLA
    PLA                                 ; not back to the hook
    PLA
    LDA      #$00
    STA      $2C
    JMP      DEATH

; ---------------------------------------------------------------------------- ;
; Smooth scrolling (the component smooth_scroll, option bit 3; applied with or without the
; widescreen): the frame's wait ($C087, in place of JSR $C427, the frame's work done) reports the
; camera $20:$1F to Zaxnes while Mega Man is in play (slot 0 active); when the camera moved as far
; as he did, its fraction is his ($0480).
wide_smooth:
    LDA      WIDE_OPTIONS
    AND      #OPT_SMOOTH
    BEQ      @done
    LDA      OBJ_FLAGS
    BPL      @done
    LDA      CAM_LO
    STA      REPORT + 1
    LDA      CAM_HI
    STA      REPORT + 2
    LDA      CAM_LO                     ; the camera's move this frame
    SEC
    SBC      WV_CAM_PREV
    BEQ      @still
    STA      WV_T1
    LDA      OBJ_X_LO                   ; Mega Man's
    SEC
    SBC      WV_PX_PREV
    CMP      WV_T1
    BNE      @still
    LDA      MEGAMAN_X_FRAC
    JMP      @fraction
@still:
    LDA      #$00
@fraction:
    STA      REPORT + 3
    LDA      #$03
    STA      REPORT
    LDA      CAM_LO
    STA      WV_CAM_PREV
    LDA      OBJ_X_LO
    STA      WV_PX_PREV
@done:
    JMP      FRAME_SOUND

wide_end:
.assert wide_end <= $F900, error, "widescreen code past $F8FF"
```

### B. `tools/build.py`

```python
"""Builds the Mega Man 2 (USA) widescreen hack and its BPS patch.

Usage: python -I tools/build.py <Mega Man 2 (USA).nes> [out.bps]
       python -I tools/build.py <Mega Man 2 (USA).nes, (Europe) or Rockman 2> --pack <out.zxpk>

1. Assembles src/wide.s (ca65 + ld65, run through WSL when not on the PATH) for $F300 of the
   fixed bank, into the unused $FF fill from $F2E3 to $F8FF.
2. Writes the hooks into the fixed bank, each checked against the bytes it replaces.
3. Writes build/mm2wide.nes and, if asked, the BPS patch (data without iNES header).

With --pack, a Zaxnes hack pack, format 2, instead, written by Zaxnes' shared builder
(tools/hackpack.py of Zaxnes, its folder in the environment variable ZAXNES_TOOLS): NTSC, MMC1;
src/wide.s assembled with PACK for $2000 (2 KiB at most): the extension's execution zone, which
Zaxnes shows to instruction fetches only from power-on, the extension unlocked (the code reads no
data of its own); the hooks, but for the reset hook,
each a bank and a CPU address with the game's bytes it replaces, checked by Zaxnes before it
applies them. The widescreen is in three groups: "core" (Base), "enemies" (needing it) and "stage
fixes" (needing the enemies), with checks of the game's code the hack relies on (CHECKS). MMC1,
UxROM, MMC3 or MMC5 (conversions; the code reaches the extension at $3000-$3FFF, the zone holding
its data there); from the European ROM, the same pack for PAL; from Rockman 2
(Japan), its pack (-D JAPAN; JAPAN_MOVED, its fixed bank's places). Nothing goes in the game's free space and the
ROM keeps its size. The invincibility hooks a component of their own, "invincible", whose bytes do what the hack's routines do when the
option is on: Zaxnes applies it while that option is on, with or without the widescreen.
"""

import os
import shutil
import subprocess
import sys
import zlib

SOURCE_CRC = 0x0FCFC04D
EUROPE_CRC = 0xA6638CBA         # Mega Man 2 (Europe): the same code where the hack hooks; a pack only
JAPAN_CRC = 0x6150517C          # Rockman 2 (Japan): its fixed bank's code moved; a pack only

# Rockman 2 (Japan): where the fixed bank's places of the USA build are (its code 3 bytes earlier
# from $C700, $22 from $E9C0; banks 11 and 14, the RAM and the routines there as the USA's). A
# hook's relative branches move with it; its absolute jumps into the game are moved here too.
JAPAN_MOVED = {
    0xCFFD: 0xCFFA, 0xD65F: 0xD65C, 0xD670: 0xD66D, 0xEF43: 0xEF21, 0xEF75: 0xEF53,
    0xE4E9: 0xE4E6, 0xEFE8: 0xEFC6, 0xEEBE: 0xEE9C, 0xEFB7: 0xEF95, 0xCE7D: 0xCE7A,
    0xCECE: 0xCECB, 0xCEE2: 0xCEDF, 0xD763: 0xD760, 0xE596: 0xE593, 0xCC6C: 0xCC69,
    0xCE9A: 0xCE97, 0xCFAD: 0xCFAA, 0xCFC9: 0xCFC6, 0xCFCE: 0xCFCB, 0xCFD3: 0xCFD0,
    0xEF8C: 0xEF6A, 0xD779: 0xD776, 0xE612: 0xE60F, 0xC087: 0xC087, 0xD68B: 0xD688,
    0xD6FA: 0xD6F7,
}
BANK = 15
BANK_SIZE = 0x4000
FIXED = 0xC000
CODE_START = 0xF300
CODE_END = 0xF900
PACK_START = 0x2000             # the pack's code: the extension's execution zone
PACK_SIZE = 0x800
PRG_SIZE = 16 * BANK_SIZE

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def jsr(target):
    return bytes([0x20, target & 0xFF, target >> 8])


def jmp(target):
    return bytes([0x4C, target & 0xFF, target >> 8])


def branch(opcode, at, target):
    offset = target - (at + 2)
    assert -128 <= offset <= 127, (hex(at), hex(target))
    return bytes([opcode, offset & 0xFF])


BCS, BCC, BEQ, BNE = 0xB0, 0x90, 0xF0, 0xD0
NOP = 0xEA


def hooks(sym, pack=False):
    """The patches: (address, original bytes, new bytes) of the fixed bank, and
    (bank, address, original bytes, new bytes) of a switchable bank ($8000-$BFFF). The pack has
    no reset hook: Zaxnes unlocks the extension."""
    out = []
    banked = []

    def put(address, original, new):
        original = bytes.fromhex(original)
        new = bytes(new) + bytes([NOP]) * (len(original) - len(new))
        assert len(new) == len(original), hex(address)
        out.append((address, original, new))

    # Reset: unlock the extension first.
    if not pack:
        put(0xFFE4, '4c d1 f2', jmp(sym['wide_reset']))
    # NMI: the extension's settings for the next frame.
    # (the pack leaves the NMI alone: wide_clear_oam sets the extension each frame)
    if not pack:
        put(0xCFFD, 'a5 f7 29 7c 85 f7', jsr(sym['wide_nmi']))
    # Spawn window.
    put(0xD65F, '18 a5 1f 85 0a 69 ff 85 08 a5 20 85 0b 69 00 85 09',
        jsr(sym['wide_spawn_window']) + jmp(0xD670))
    # The stage list's spawns: what comes down from above spawns at the original edges.
    put(0xD68B, '20 53 d7', jsr(sym['wide_spawn_left']))
    put(0xD6FA, '20 53 d7', jsr(sym['wide_spawn_right']))
    # Objects moving left / right: the off-screen tests.
    put(0xEF43, '38 bd 60 04 e5 1f 85 08 bd 40 04 e5 20 d0 3a a5 08 c9 08 90 34 b0 30',
        jsr(sym['wide_cull_left']) + branch(BCS, 0xEF46, 0xEF8C) + branch(BCC, 0xEF48, 0xEF8A))
    put(0xEF75, '38 bd 60 04 e5 1f 85 08 bd 40 04 e5 20 d0 08 a5 08 c9 f8 b0 02',
        jsr(sym['wide_cull_right']) + branch(BCS, 0xEF78, 0xEF8C))
    # Object still on the screen?
    put(0xE4E9, '38 bd 60 04 e5 1f bd 40 04 e5 20 90 04 d0 02',
        jsr(sym['wide_cull_screen']) + branch(BCS, 0xE4EC, 0xE4FA))
    # Object that did not move sideways: removed off the screen.
    put(0xEFE8, 'a5 2f d0 a0 18 60', jmp(sym['wide_cull_still']))
    # Collision flags of an enemy, both object loops.
    put(0xEEBE, 'bd 20 04 29 03 f0 2a', jsr(sym['wide_hit_flags']) + branch(BEQ, 0xEEC1, 0xEEEF))
    put(0xEFB7, 'bd 20 04 29 03 f0 2a', jsr(sym['wide_hit_flags']) + branch(BEQ, 0xEFBA, 0xEFE8))
    # A weapon's hit test across: in 16 bits when the enemy or the weapon is past the screen.
    put(0xE612, '38 a5 2e fd e0 06 b0 04 49 ff 69 01', jsr(sym['wide_weapon_dx']))
    # The frame's wait: the camera reported (smooth scrolling, a component of its own).
    put(0xC087, '20 27 c4', jsr(sym['wide_smooth']))
    # Sprites: the origin and each sprite's x.
    put(0xCE7D, '38 bd 60 04 e5 1f 85 00 bd 40 04 e5 20', jsr(sym['wide_draw_origin']))
    put(0xCECE, '18 30 06 65 00 90 0d b0 04 65 00 b0 07',
        jsr(sym['wide_sprite_x']) + branch(BCS, 0xCED1, 0xCEDB) + jmp(0xCEE2))
    # Dormant enemies: marked at spawn, woken in the enemy loop (bank 14).
    put(0xD763, '98 9d 00 01', jsr(sym['wide_spawned']))
    banked.append((14, 0x9283, bytes.fromhex('bc 00 04'), jsr(sym['wide_wake'])))
    # Mega Man standing on a platform or an Item: an object past the original screen is out of reach.
    banked.append((14, 0x8D23, bytes.fromhex('38 bd 70 04 e5 1f 85 0c'), jsr(sym['wide_platform_x']) + bytes([NOP] * 5)))
    banked.append((14, 0x8D8A, bytes.fromhex('38 bd 62 04 e5 1f 85 0c'), jsr(sym['wide_item_x']) + bytes([NOP] * 5)))
    # Cloud devils: a marker resets its palette only once no head of its type is alive.
    banked.append((14, 0xAF9D, bytes.fromhex('20 4c af'), jsr(sym['wide_tikki_reset'])))
    # Lantern fish: the shrimp spawner leaves its palette alone while one is alive.
    banked.append((14, 0x95AB, bytes.fromhex('a0 17 20 8d 99'),
                   jsr(sym['wide_water_palette']) + bytes([NOP, NOP])))
    # Invincibility: an enemy's touch, other damage (bank 11) and spikes (bank 14).
    put(0xE596, 'a5 4b d0 32 38', jsr(sym['wide_touch']) + branch(BNE, 0xE599, 0xE5CC))
    banked.append((11, 0xA564, bytes.fromhex('a5 4b d0 34 a4 b3'),
                   jsr(sym['wide_hurt']) + branch(BNE, 0xA567, 0xA59C) + bytes([NOP])))
    for spike, past in ((0x8A5E, 0x8A65), (0x8CC2, 0x8CC9)):
        banked.append((14, spike, bytes.fromhex('a9 00 85 2c 4c 0b c1'),
                       jsr(sym['wide_spike']) + jmp(past) + bytes([NOP])))
    # Sprite pages: both hidden, the loop of one object, the energy bars' writes.
    put(0xCC6C, 'a9 f8 a2 00 9d 00 02 e8 d0 fa 60', jmp(sym['wide_clear_oam']))
    put(0xCE9A, 'a6 06 a4 07', jmp(sym['wide_draw_loop']))
    put(0xCFAD, '9d 00 02', jsr(sym['wide_put_y']))
    put(0xCFC9, '9d 01 02', jsr(sym['wide_put_tile']))
    put(0xCFCE, '9d 02 02', jsr(sym['wide_put_attribute']))
    put(0xCFD3, '9d 03 02', jsr(sym['wide_put_x']))
    return out, banked


def tool(name):
    return [name] if shutil.which(name) else ['wsl', '-e', name]


def wsl_path(path):
    if shutil.which('ca65'):
        return path
    drive, rest = os.path.splitdrive(os.path.abspath(path))
    return '/mnt/' + drive[0].lower() + rest.replace('\\', '/')


def assemble(pack=False, defines=()):
    build = os.path.join(ROOT, 'build')
    os.makedirs(build, exist_ok=True)
    cfg = os.path.join(build, 'wide.cfg')
    start, size = (PACK_START, PACK_SIZE) if pack else (CODE_START, CODE_END - CODE_START)
    open(cfg, 'w', newline='\n').write(
        f'MEMORY {{ CODE: start = ${start:04X}, size = ${size:04X}, '
        'fill = yes, fillval = $FF, file = %O; }\n'
        'SEGMENTS { CODE: load = CODE, type = ro; }\n')
    obj = os.path.join(build, 'wide.o')
    binary = os.path.join(build, 'wide.bin')
    labels = os.path.join(build, 'wide.labels')
    subprocess.run(tool('ca65') + ['-g'] + (['-D', 'PACK'] if pack else [])
                   + [flag for symbol in defines for flag in ('-D', symbol)]
                   + [wsl_path(os.path.join(ROOT, 'src', 'wide.s')), '-o', wsl_path(obj)], check=True)
    subprocess.run(tool('ld65') + ['-C', wsl_path(cfg), '-o', wsl_path(binary), '-Ln', wsl_path(labels),
                                   wsl_path(obj)], check=True)
    sym = {}
    for line in open(labels):
        parts = line.split()
        if len(parts) >= 3 and parts[0] == 'al':
            sym[parts[2].lstrip('.')] = int(parts[1], 16)
    return open(binary, 'rb').read(), sym


# The invincibility hooks (in place of a JSR to the hack's routine) and what they become in the
# pack's "invincible" component: the routine's result when the option is on, inline.
INVINCIBLE = {
    (15, 0xE596): bytes([0x38, 0xA9, 0x02, 0xD0, 0x31]),          # SEC / LDA #$02 / BNE $E5CC
    (11, 0xA564): bytes([0xA4, 0xB3, 0xA9, 0x02, 0xD0, 0x32]),    # LDY $B3 / LDA #$02 / BNE $A59C
    (14, 0x8A5E): jmp(0x8A65) + bytes([NOP] * 4),                 # past the death, A kept
    (14, 0x8CC2): jmp(0x8CC9) + bytes([NOP] * 4),
}


# The groups of the widescreen, by hook (bank, address), when not the "core" (the NMI and the
# sprites): the enemies in the margins (their spawn window, removal, collisions and dormancy), and
# two stage fixes the margins need (Air Man's cloud devils' palette, Bubble Man's lantern fish's),
# which a ROM hack that changed those enemies lacks (Mega Man 2 DA).
GROUPS = {
    (BANK, 0xD65F): 'enemies', (BANK, 0xD68B): 'enemies', (BANK, 0xD6FA): 'enemies', (BANK, 0xEF43): 'enemies', (BANK, 0xEF75): 'enemies',
    (BANK, 0xE4E9): 'enemies', (BANK, 0xEFE8): 'enemies', (BANK, 0xEEBE): 'enemies',
    (BANK, 0xEFB7): 'enemies', (BANK, 0xD763): 'enemies', (14, 0x9283): 'enemies',
    (BANK, 0xE612): 'enemies', (14, 0x8D23): 'enemies', (14, 0x8D8A): 'enemies', (BANK, 0xC087): 'smooth_scroll',
    (14, 0xAF9D): 'stage fixes', (14, 0x95AB): 'stage fixes',
}

# The game's code the hack's code relies on, by group: (bank, address, length), checked by Zaxnes
# to be the reference ROM's bytes. Enemies: the routine that removes an object (whole), the enemy
# loop's next slot, the game's read of the stage's enemy types ($B900,Y). Stage fixes: the cloud
# devils' fade-in step and background palette 2's writer (their starts).
CHECKS = {
    'enemies': [(BANK, 0xEF8C, 18), (14, 0x9299, 9), (BANK, 0xD779, 3)],
    'stage fixes': [(14, 0xAF4C, 8), (14, 0x998D, 7)],
}


def pack(data, out, crc=SOURCE_CRC):
    tools = os.environ.get('ZAXNES_TOOLS')
    if not tools or not os.path.isfile(os.path.join(tools, 'hackpack.py')):
        sys.exit('ZAXNES_TOOLS: the rust/tools folder of Zaxnes (its hackpack.py) is needed')
    sys.path.insert(0, tools)
    import hackpack
    japan = crc == JAPAN_CRC
    code, sym = assemble(pack=True, defines=['JAPAN'] if japan else [])
    fixed, banked = hooks(sym, pack=True)
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF

    def place(number, address):
        """The build's place of a USA one: Rockman 2's fixed bank moved."""
        return (number, JAPAN_MOVED[address]) if japan and number == BANK else (number, address)

    def moved_jumps(new):
        """A hook's absolute jumps into the game, at the build's places."""
        if japan:
            for usa in (0xD670, 0xCEE2):
                new = bytes(new).replace(jmp(usa), jmp(JAPAN_MOVED[usa]))
        return new

    # The European build is the same pack for a PAL ROM. MMC3, UxROM and MMC5 conversions keep
    # the banks where they are; the pack's code reaches the extension at $3000-$3FFF (Zaxnes'
    # zone_data), leaving $5000-$5FFF to an MMC5's registers.
    europe = crc == EUROPE_CRC
    name = 'Rockman 2 (Japan)' if japan else 'Mega Man 2 (Europe)' if europe else 'Mega Man 2 (USA)'
    pack = hackpack.Pack(f'{name} widescreen', code[:used], region='pal' if europe else 'ntsc',
                         mappers=(1, 2, 4, 5))
    widescreen = pack.component('widescreen')
    groups = {
        'core': widescreen.group('core', label='Base', label_fr='Base'),
        'enemies': widescreen.group('enemies', requires=['core'], label='Enemies in the margins',
                                    label_fr='Ennemis dans les marges'),
        'stage fixes': widescreen.group('stage fixes', requires=['enemies'], label='Stage fixes',
                                        label_fr='Correctifs de niveaux'),
    }
    core = groups['core']
    for name, checks in CHECKS.items():
        for bank, address, length in checks:
            groups[name].check(*place(bank, address), length)
    aid = pack.component('invincible').group('invincible', label='Invincible',
                                             label_fr='Invincible')
    groups['smooth_scroll'] = pack.component('smooth_scroll').group(
        'smooth_scroll', label='Smooth scrolling (from game RAM)',
        label_fr='Défilement lissé (RAM du jeu)')
    for number, address, original, new in [(BANK, a, o, n) for a, o, n in fixed] + banked:
        group = aid if (number, address) in INVINCIBLE else groups[GROUPS.get((number, address), 'core')]
        new = INVINCIBLE.get((number, address), new)
        if japan and original == jsr(0xD753):    # the spawn hooks: the routine 3 bytes earlier too
            original = jsr(0xD750)
        group.hook(*place(number, address), original, moved_jumps(new))
    assert len(aid.hooks) == len(INVINCIBLE)
    # Portable savestates (zax-nes portable_state_tests.rs): a state made with or without the
    # hack goes on the same in the other mode.
    pack.states(to_off=True, to_on=True)
    result = pack.build(data, PRG_SIZE)
    open(out, 'wb').write(result)
    print(f'{out}: {len(result)} bytes ({used} of code, {len(core.hooks)} hooks), '
          f'pack CRC {zlib.crc32(result):08X}')


def main():
    rom_path = sys.argv[1]
    image = bytearray(open(rom_path, 'rb').read())
    header = 16 if image[:4] == b'NES\x1a' else 0
    data = image[header:]
    crc = zlib.crc32(data)
    assert crc in (SOURCE_CRC, EUROPE_CRC, JAPAN_CRC), 'not Mega Man 2 (USA), (Europe) or Rockman 2'

    if len(sys.argv) > 3 and sys.argv[2] == '--pack':
        pack(bytes(data), sys.argv[3], crc)
        return
    assert crc == SOURCE_CRC, 'Mega Man 2 (Europe) and Rockman 2: a pack only (--pack)'
    code, sym = assemble()
    bank = BANK * BANK_SIZE
    start = bank + CODE_START - FIXED
    assert all(b == 0xFF for b in data[start:start + len(code)]), 'the code space is not free'
    data[start:start + len(code)] = code

    skip = {int(a, 16) for a in os.environ.get('WIDE_SKIP', '').split(',') if a}
    fixed, banked = hooks(sym)
    for number, address, original, new in banked:
        if address in skip:
            continue
        at = number * BANK_SIZE + address - 0x8000
        assert data[at:at + len(original)] == original, f'bank {number} ${address:04X}: not the expected bytes'
        data[at:at + len(new)] = new
    for address, original, new in fixed:
        if address in skip:
            continue
        at = bank + address - FIXED
        assert data[at:at + len(original)] == original, f'${address:04X}: not the expected bytes'
        data[at:at + len(new)] = new

    out = os.path.join(ROOT, 'build', 'mm2wide.nes')
    open(out, 'wb').write(bytes(image[:header]) + bytes(data))
    print(f'{out}: data CRC {zlib.crc32(data):08X}')
    if len(sys.argv) > 2:
        sys.path.insert(0, os.path.join(ROOT, 'tools'))
        import make_bps
        open(sys.argv[2], 'wb').write(make_bps.make(bytes(image[header:]), bytes(data)))
        print(f'{sys.argv[2]}: written')


if __name__ == '__main__':
    main()
```

### C. `tools/make_bps.py`

```python
"""Writes a BPS patch from an original ROM to the widescreen build, both without their iNES header.

Usage: python -I tools/make_bps.py <original.nes> <build/z2wide.nes> <out.bps>

Only the bytes the hack changes travel in the patch (TargetRead); everything else is copied from
the player's own ROM (SourceRead), so the patch carries no data of the game.
"""

import sys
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


def body(path):
    data = open(path, 'rb').read()
    return data[16:] if data[:4] == b'NES\x1a' else data


def make(source, target):
    patch = bytearray(b'BPS1')
    patch += number(len(source)) + number(len(target)) + number(0)
    position = 0
    while position < len(target):
        same = position < len(source) and source[position] == target[position]
        end = position
        while end < len(target) and (end < len(source) and source[end] == target[end]) == same:
            end += 1
        length = end - position
        if same:
            patch += number(((length - 1) << 2) | 0)
        else:
            patch += number(((length - 1) << 2) | 1) + target[position:end]
        position = end
    patch += zlib.crc32(source).to_bytes(4, 'little')
    patch += zlib.crc32(target).to_bytes(4, 'little')
    patch += zlib.crc32(bytes(patch)).to_bytes(4, 'little')
    return bytes(patch)


def main():
    source = body(sys.argv[1])
    target = body(sys.argv[2])
    patch = make(source, target)
    open(sys.argv[3], 'wb').write(patch)
    print(f'{sys.argv[3]}: {len(patch)} bytes, source crc {zlib.crc32(source):08X}, '
          f'target crc {zlib.crc32(target):08X}')


if __name__ == '__main__':
    main()
```
