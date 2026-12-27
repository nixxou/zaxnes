# WIDE: Ninja Gaiden II - The Dark Sword of Chaos (USA)

Night lot of 2026-12-27 (`widescreen-nuit/AGENT-BRIEF.md`), every option of the Options window,
modelled on Ninja Gaiden III's pack (same Tecmo engine).

## State: every option done but the edge spawns (no generator in the game); five builds

| | |
|---|---|
| A1 margins | done: decoder `wide_decode/ninjagaiden2.rs` from the areas' layouts in PRG-ROM (blocks, sub-blocks, attributes), the ring's columns placing the world; bands scrolled alone (parallax) placed by their own columns |
| A2 enemies in the margins | done: the enemy list and the orbs' list read MO / 16 blocks ahead, the removal band (`$D478`, `$D494`) moved out by MO, 16-bit x per slot, behaviours translated, background collision from the layout, sprites on 16 bits, collisions from 16-bit distances; entries behind Ryu pushed to the wide edge |
| A3 asleep, tint | done: entries made ahead sleep after their first turn until on the screen or hit |
| A4 attacks 4:3 | done: on, removed at the edge, nothing hit outside; off, the weapons fly on and hit in the margins |
| A5 edge spawns | waived: no generator (every enemy is a list entry, or a shot or child of an enemy or a boss) |
| A6 reserve, slotless | done: 4 reserve records run through a borrowed slot; 8 slotless records drawn through lent slots |
| A7 invincible | done: `$CBFC` and `$CC6D` take 0 (pits and the timer still kill) |
| A8 no slowdown | done (`$D4F3`); off: 0 / 64 / 160 lines in play frames only, measured: the original's timer ticks |
| A9 smooth scrolling | done (`$E242`): 146 moving frames at M = 128, 260 at M = 0, offset 0 |
| A10 level select | done: the game's own stage select (`$DC37`) called again at a new game (`$CD36`) |
| A11 parity | every option off, margin 0 and 128: RAM the original's over 6000 frames (the widescreen's hooks are the component `margin_enemies`; the reset alone otherwise) |
| A12 | done: Virtual Console `75CE6EE2`, sample `7D5F149B`, Europe `BC25A18B` (PAL, code moved), Japan `7BF8A890` (code moved, level select from the zone); each checked in 1-1 and area 5 |
| A13 | done: doc `rust/docs/hacks/ninjagaiden2/WIDESCREEN-HACK.md` |

Judge round 1 fixed: parity (component), pieces with margin_enemies off, level select bounded, margin pieces on the second page, reserve entries free between frames, decoder rows with sub-palettes, doc.

Checks: probe runs (`ninjagaiden2wide/probes`), see the hack doc section 5. Not checked: a whole
playthrough, the bosses with margins, enemies in a left-scrolling area, the PAL build's lag with
`no_slowdown` off.
