# WIDE: Gargoyle's Quest II (USA)

Night lot of 2026-12-27, game 33 of the list (`widescreen-nuit/PROMPT.md`), done by a widescreen
agent in its own worktrees (`feat/wag-gargoylesquest2`, packs `wag-gargoylesquest2`).

## State: done for every build here (USA, Europe, Japan); judged CHANGES once, the changes made

A top-down overworld, towns and castle (maps 0-2) and 27 side-view maps (3-29), all from the same
screen layouts. The disassembly (`G:/LB/FakeCatalog/nes/gargoylesquest2-disasm`, copied into
`gargoylesquest2wide/disasm/zaxnes-local`, rebuilt byte for byte) has x and y swapped in its
HANDOFF and `ram.inc`: across is `$0328`/`$033C` and the camera `$FC`/`$F9`.

| | |
|---|---|
| A1 margins | done: decoder `wide_decode/gargoylesquest2.rs` from the map's layouts as `$C9A7`/`$CACA`/`$CEF5` read them, the changeable places' bits `$0680` as `$CF58`; rows modulo 30, columns modulo 32 (side) or 64 (top-down); kept when the 31 visible columns match (tiles and colours, all, or 12 non-blank with 3 misses) |
| A2 enemies in the margins | done (component `margin_enemies`): the spawn list's view (bank 13 `$B584`), the sprite build's screen and band (bank 10 `$8062`), margin sprites on the second page (`$822B`), `$F117` (the game's own result within 255 pixels or at margin 0: 400,000 pairs compared), `$F2F8` and the block breaker's screen x (bank 12 `$8B90`) made 16-bit; the town people drawn in the margins |
| A3 asleep, tint | done: margin entries skipped by the object loop (bank 12 `$87E4`), out of the collisions (bit 7 cleared at `$803F`), grey on the second page, woken by the game's own spawn test |
| A4 attacks 4:3 | done (`firebrand_attacks_4_3`): shots slots 1-3 removed at the 4:3 edge (257) or past the wide view (386); with it on an enemy off the 4:3 screen is not hit (bank 12 `$882A`, code read only) |
| A5 edge spawns | not here: no generator; every enemy from the spawn lists or from another object at its position (PRG scanned for camera reads) |
| A6 reserve, slotless | done: two slots kept, waiting entries retried, an asleep enemy evicted for the game's own spawn; slotless pictures drawn in a lent slot |
| A7 invincible | done: `DEC $38` at bank 12 `$8390` and `$88F5` made `LDA $38`; deadly floors (kind `$F0`) made hurting ones (`$E408` `INY` made `NOP`: state 5, not 6). Map 4: life 3 kept over 1500 frames, off 3 to 1 and a death; `$68` = `$F0` poked: state 5, life kept (off: state 6, a life lost) |
| A8 no slowdown | done (`$C0EC`, 255); off: the hack's own cycles counted per path and event each frame (`cost_lines`, measured with the probe's `CYCLOG`), asked as lines (the more of two frames), 0 once no build ran for two frames. Lag frames over 2000 frames, judge's inputs, original against `6E3`: margin 0 maps 4, 6, 7, 8: 100, 54, 16, 5 against 95, 53, 17, 5; margin 128 (the runs part ways): 175 against 121, and 133 against 130 with the inputs 40 frames later (before: map 7 16 against 122) |
| A9 smooth scrolling | done (`$E479`): x, y, the playfield's bottom 192 in side maps; x: 538 moving frames offset 0 (or 256, the ring); y: the next picture's playfield y on all 7 moving frames of a vertical sweep |
| A10 level select | done: the game's dead debug code `$E49D` reached by Select in play (Left + Select: previous); all 30 maps visited |
| A11 parity | done: the core is the reset vector alone (21 cycles, a multiple of the `$2002` wait), every per-frame hook in its option's component; options off, nothing pinned, 6000 frames from power-on (margin 0 and 128) and from a map 9 state: all RAM byte for byte (stack, `$E4`-`$E8`, `$A8` included) and nametables; the same from power-on for Europe and Japan |
| A12 builds | done: Europe `86C495C6` (same places, PAL pack), Red Arremer II (Japan) `530BCCB4` (own pack, `-D JAPAN`, `JAPAN_PLACES`/`JAPAN_HOOKS`): both run into map 9 at margin 128, every part found, level select into maps 10 and 11 |
| A13 | disassembly, doc, probes and the accessors patch in `gargoylesquest2wide/` |

Not checked: shots hitting an awake margin enemy (map 4's margin kinds cannot be shot, `$03DC` bit 6 clear), the hit kept from one off the 4:3 screen with attacks 4:3 and the block breaker in a margin (code read only), a block broken in play (bits set by hand), the Japanese build past its first maps, the owner's
movies (none).

The branch has feat/wide-new merged in (the judge's request); that branch's `builtin_patches.rs` held 357 lines of doubly encoded UTF-8 text, put back as the original text in the merge.
