# WIDE-GOONIES2: The Goonies II (USA) widescreen

Branch `feat/wag-goonies2` (Zaxnes), `wag-goonies2` (packs, `goonies2wide/`). The hack doc is
`docs/hacks/goonies2/WIDESCREEN-HACK.md`; everything below is detailed there.

## State (2026-12-27)

| Point | State |
|---|---|
| A1 margins | done: decoder `wide_decode/goonies2.rs`, the game's ring (96 pixels a side) limited to the area; status bar and other views empty |
| A2 enemies | done: `margin_enemies` component (draw, band `[OM + 32, 224 - OM)`, lists A, B, C widened, OM up to 88) |
| A3 asleep + tint | done: `margin_freeze`, `margin_freeze_tint` (wake at the entry's own place) |
| A4 attacks | done: `mikey_attacks_4_3` (stones and bombs into the margins, 16-bit hits), checked in play (slingshot and bombs given by RAM, an enemy held in the left margin: killed with the option off, untouched with it on, no hit on the far side) in the three builds |
| A5 edge spawns | done: `margin_edge_spawns` (type 7's waiting place) |
| A6 reserve, slotless | done: `margin_reserve` (slot priority, give-back, list B records), `margin_freeze_slotless` (8 picture records); list C records (`wide_c_slot`, `listc_retry`) |
| A7 invincible | done (pits still kill) |
| A8 no slowdown | done; without it 64 / 16 lines (USA, Japan), 47 / 14 (Europe), measured in busy scenes unpinned |
| A9 smooth | done, 627/627 moving frames offset 0 at margins 128 and 0 |
| A10 level select | done: Right / Left + Select, next / previous area of the world |
| A11 parity | done: every option off at margin 0, 6000 frames, RAM equal to the unpatched game's (stack included); options on at margin 0: only the idle-loop random number `$0F` |
| A12 builds | done: Europe `8897A8F1` (PAL pack) and Japan `92F04530`, their own packs (`-D EUROPE`, `-D JAPAN`, places found by role), catalogue entries, decoders; parity exact over 6000 frames at margins 0 and 128 |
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
- The CPU lines with the margins on were compared to the original up to frame 2400 ($0F
  pinned); past that the runs differ through play (a life lost a frame apart), so the counter is
  one frame off there in the USA and Europe runs, by the play, not by lag.

## Results of the second session (2026-12-27)

- List C (the things, slots 5-7): the game drops an entry it finds no slot for (bank 0
  `$B77D`-`$B782`, `$51` already advanced; the left path `$B7AF` the same). The margins cannot
  cause it: a thing never moves in x, is made at most 240 + OM ahead and kept until OM + 32
  behind, so two live together only within 448 pixels (OM 88); four entries of one area never fit
  in that (smallest span 480, world 2 area 10, `probes/listc_span.py`), and nothing else takes
  slots 5-7 in the side view. So no retry routine was added (the request was to add one only when
  the margins cause the loss).
- Attacks in play: `s_right.st` (USA), `jp1000.st`, `eu1000.st` (scratch), slingshot `$0517` = 1
  and `$050E` stones, bombs `$0518` = 1 and `$0501`; enemy pinned at `$D0` with its page bit.
  Off: the stone crosses the edge with its page and kills it; on: removed at x 7. Far side (page
  clear): no hit. Bombs the same in the USA build.
- Europe and Japan: banks 0 and 2 identical to the USA's, the fixed bank shifted (+7 / -$BE),
  Japan's bank 6 places -$0A; places in `tools/build.py` `EUROPE_PLACES`, `JAPAN_PLACES`, the
  fixed-bank constants in `wide.s` under `-D EUROPE` / `-D JAPAN`. Checked: every part found;
  parity exact (RAM with the stack, PRG-RAM, nametables) over 6000 frames at margins 0 and 128 vs
  `PATCH=0 OPTS=0`; margins and margin enemies drawn; invincible, level select, smooth, CPU lines.
- The pack's French smooth label had broken accents (mojibake), fixed (the catalogue's was right).

## Judge round 1 (CHANGES) and the fixes

1. Lag with no_slowdown off: lines measured from saved states in busy scenes, nothing pinned
   (`mylag.ps1`, `trylines.ps1` in the scratch): USA / Japan 64 and 16 (original 0 / 0, now 0 / 0
   in a3, w2a2, u1500np, jp1000), Europe 47 and 14 (eu4450: original 10, now 8 at 128 and 10 at 0).
2. List A's margin entry waits for its slot's respawn timer ($049E,X negative).
3. Types 8 and $1F (mirror at $9784) are recorded and made at the game's own edge (`deferred_b`).
4. The list C argument was wrong ($39 and $3A walk): records added (`wide_c_slot` at $B776,
   `listc_retry` from list C's start); $39's turn back off the screen moved with the band
   ($8276, $828A).
5. A slot held past the original's 64-pixel band is given back at the game's own reads, the
   records' last try and the reserve's scan (`past_band`).
6. Margin objects drawn by a second pass after the screen's, while $6F leaves room, from a slot
   turned each frame.
7. $94AF and $97D8 distances to Mikey 16-bit for a margin object (`wide_mdx`).
- `margin_at_reset` gives 88 for the three Goonies II entries (a state made without the pack).
- Parity still exact in the three builds (6000 frames, margins 0 and 128). Not re-run by a judge.
