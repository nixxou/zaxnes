# WIDE-GOONIES2: The Goonies II (USA) widescreen

Branch `feat/wag-goonies2` (Zaxnes), `wag-goonies2` (packs, `goonies2wide/`). The hack doc is
`docs/hacks/goonies2/WIDESCREEN-HACK.md`; everything below is detailed there.

## State (2026-12-27)

| Point | State |
|---|---|
| A1 margins | done: decoder `wide_decode/goonies2.rs`, the game's ring (96 pixels a side) limited to the area; status bar and other views empty |
| A2 enemies | done: `margin_enemies` component (draw, band `[OM + 32, 224 - OM)`, lists A, B, C widened, OM up to 88) |
| A3 asleep + tint | done: `margin_freeze`, `margin_freeze_tint` (wake at the entry's own place) |
| A4 attacks | done: `mikey_attacks_4_3` (stones and bombs into the margins, 16-bit hits) |
| A5 edge spawns | done: `margin_edge_spawns` (type 7's waiting place) |
| A6 reserve, slotless | done: `margin_reserve` (slot priority, give-back, list B records), `margin_freeze_slotless` (8 picture records) |
| A7 invincible | done (pits still kill) |
| A8 no slowdown | done; 16 / 32 lines measured without it |
| A9 smooth | done, 627/627 moving frames offset 0 at margins 128 and 0 |
| A10 level select | done: Right / Left + Select, next / previous area of the world |
| A11 parity | done: every option off at margin 0, 6000 frames, RAM equal to the unpatched game's (stack included); options on at margin 0: only the idle-loop random number `$0F` |
| A12 builds | Europe (PAL) and Japan looked at: ports of their own, not done yet |
| A13 | disassembly, doc, probes, accessors patch in `goonies2wide/` |

## Choices made without asking

- The ring rather than a ROM-map decoder: it shows the doors, locks and things exactly as the game
  drew them (REVIEW point 3), and fills a 16:9 picture (85 pixels a side); the objects' margin 88
  is the most the band on the other page allows.
- Every option is a component (Blades of Steel's way): with all off no code runs in a frame, so
  the random number the main loop stirs stays the original's.
- Level select: the game has no stages; the warp goes through the game's own area restart.

## Not checked

- The judge's REVIEW.md round; the owner's movies (none for this game).
- List C (the things, three slots): an entry the game finds no slot for is lost as in the
  original, not kept in a record.
- Mikey's bombs thrown into a margin were not exercised in play (the slingshot's stones were not
  either: they need the slingshot found).
