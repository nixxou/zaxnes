# WIDE: Gargoyle's Quest II (USA)

Night lot of 2026-12-27, game 33 of the list (`widescreen-nuit/PROMPT.md`), done by a widescreen
agent in its own worktrees (`feat/wag-gargoylesquest2`, packs `wag-gargoylesquest2`).

## State: done for every build here (USA, Europe, Japan); not judged yet

A top-down overworld, towns and castle (maps 0-2) and 27 side-view maps (3-29), all from the same
screen layouts. The disassembly (`G:/LB/FakeCatalog/nes/gargoylesquest2-disasm`, copied into
`gargoylesquest2wide/disasm/zaxnes-local`, rebuilt byte for byte) has x and y swapped in its
HANDOFF and `ram.inc`: across is `$0328`/`$033C` and the camera `$FC`/`$F9`.

| | |
|---|---|
| A1 margins | done: decoder `wide_decode/gargoylesquest2.rs` from the map's layouts as `$C9A7`/`$CACA`/`$CEF5` read them, the changeable places' bits `$0680` as `$CF58`; rows modulo 30, columns modulo 32 (side) or 64 (top-down); kept when the 31 visible columns match (tiles and colours, all, or 12 non-blank with 3 misses) |
| A2 enemies in the margins | done (component `margin_enemies`): the spawn list's view (bank 13 `$B584`), the sprite build's screen and band (bank 10 `$8062`), margin sprites on the second page (`$822B`), `$F117` and `$F2F8` made 16-bit; the town people drawn in the margins |
| A3 asleep, tint | done: margin entries skipped by the object loop (bank 12 `$87E4`), out of the collisions (bit 7 cleared at `$803F`), grey on the second page, woken by the game's own spawn test |
| A4 attacks 4:3 | done (`firebrand_attacks_4_3`): shots slots 1-3 removed at the 4:3 edge (257) or past the wide view (386) |
| A5 edge spawns | not here: no generator; every enemy from the spawn lists or from another object at its position (PRG scanned for camera reads) |
| A6 reserve, slotless | done: two slots kept, waiting entries retried, an asleep enemy evicted for the game's own spawn; slotless pictures drawn in a lent slot |
| A7 invincible | done: `DEC $38` at bank 12 `$8390` and `$88F5` made `LDA $38`; deadly floors (kind `$F0`) still kill (label says it). Map 4: life 3 kept over 1500 frames, off 3 to 1 and a death |
| A8 no slowdown | done (`$C0EC`, 255); core lines 1 without the enemies' margin, 96 with it (measured) |
| A9 smooth scrolling | done (`$E479`): x, y, the playfield's bottom 192 in side maps; 538 moving frames offset 0 (or 256, the ring) |
| A10 level select | done: the game's dead debug code `$E49D` reached by Select in play (Left + Select: previous); all 30 maps visited |
| A11 parity | done with one explained difference: margin 0 options off, 6000 frames (map 9 play, and power-on through the intro to the town), RNG pinned: RAM equal but stack, `$E8`/`$A8` (the interrupted PC and Y) and the sound driver's state; the RNG itself mixes `$E8` (D11), so unpinned it differs with any NMI cycle |
| A12 builds | done: Europe `86C495C6` (same places, PAL pack), Red Arremer II (Japan) `530BCCB4` (own pack, `-D JAPAN`, `JAPAN_PLACES`/`JAPAN_HOOKS`): both run into map 9 at margin 128, every part found, level select into maps 10 and 11 |
| A13 | disassembly, doc, probes and the accessors patch in `gargoylesquest2wide/` |

Not checked: shots hitting an awake margin enemy, a block broken in play (bits set by hand), the
vertical smooth report against the picture, the Japanese build past its first maps, the owner's
movies (none).
