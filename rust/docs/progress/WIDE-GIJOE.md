# WIDE: G.I. Joe: A Real American Hero (USA)

Night lot of 2026-12-27 (`widescreen-nuit/PROMPT.md`, model crystaliswide, disassembly
`gijoewide/disasm/zaxnes-local`).

## State: every option done but A4, waived for a reason of the game's code (below)

| | |
|---|---|
| A1 margins | done: decoder `wide_decode/gijoe.rs` from the stage's map (screens `($82)`, metatiles `($84)`/`($86)`, breakable blocks from the ring `$0614`), the playfield and the sky layer (scroll kind 2), self-check 24 of 32 centre tiles, one column redrawn at each 4:3 edge |
| A2 enemies in the margins | done: read-ahead (`$EB5B`, `$EBCC`, `$EC1F`, grown-OM gaps `$EAE6`) and removal band (`$E769`) out by OM (at most 208), sprites on 16 bits to the second page (`$C6F8`, `$C776`, `$C754`, copy `$832D`), the graphics slots shared with the margins (`$E9CB`, `$839A`, `$83CB`); every hook a component of `margin_enemies` |
| A3 asleep, tint | done: list entries made out of the game's span skip their handler (`$E9E3`) until they reach it; the game's own off-screen sleep (`$E7BE`) kept in the margins with the option; grey tint |
| A4 attacks 4:3 | WAIVED: the player's shots (`$05C0`) have an 8-bit x and no high byte (removal bank `$0D` `$B48C`/`$B524`, scroll `$B474`, hit test `$E298` against the clipped boxes `$E1BC`, creation at six places): a ninth bit through all of it, not a hook. They stay the original's (unseen past the edge) |
| A5 edge spawns | done: kind `$39` (helicopters, bank `$07` `$AA71`) made at 256 + OM |
| A6 reserve, slotless | done: margin spawns leave 4 slots and wait as records (made at the game's span at the latest); slotless sleepers drawn after the object loop (`$E9F1`) with their first picture; checked with a 16-slot build: the 85 entries at the original's places |
| A7 invincible | done: the game's debug constant `$E40E` (damage skipped) and the crush (bank `$0D` `$ABE2`); pits still kill |
| A8 no slowdown | done (`$F016`); off: 24 lines without the objects' margin, 96 with it (lag measured: 87 original, 68 and 61) |
| A9 smooth scrolling | done at the scroll latch (bank `$0C` `$8338`): x and y, offsets 0 / 256 |
| A10 level select | done: Up held + Select in play: `$BF` = `$21` (the game's debug stage end) |
| A11 parity | every option off, margin 0: RAM equal to the original's at every 100th frame to 6600 from power-on ($B8 included); `margin_enemies` on at margin 0 shifts lag frames (overclock) |
| A12 | the game had only the USA release; the 7 fan translations and 5 trainers of the Hackset archive take the pack (all parts found) and the decoder (their CRCs added); the mapper 238 pirate is refused |
| A13 | done (doc `docs/hacks/gijoe/WIDESCREEN-HACK.md`) |

Checks: probe runs (`gijoewide/probes`), see the hack doc section 5. Not checked: stages past
mission 2's first, the helicopters' spawn on screen, the crush with Invincible.
