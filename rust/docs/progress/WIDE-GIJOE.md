# WIDE: G.I. Joe: A Real American Hero (USA)

Night lot of 2026-12-27 (`widescreen-nuit/PROMPT.md`, model crystaliswide, disassembly
`gijoewide/disasm/zaxnes-local`).

## State: every option done

| | |
|---|---|
| A1 margins | done: decoder `wide_decode/gijoe.rs` from the stage's map (screens `($82)`, metatiles `($84)`/`($86)`, breakable blocks from the ring `$0614`), the playfield and the sky layer (scroll kind 2), self-check 24 of 32 centre tiles, one column redrawn at each 4:3 edge |
| A2 enemies in the margins | done: read-ahead (`$EB5B`, `$EBCC`, `$EC1F`, grown-OM gaps `$EAE6`) and removal band (`$E769`) out by OM (at most 208), sprites on 16 bits to the second page (`$C6F8`, `$C776`, `$C754`, copy `$832D`), the graphics slots shared with the margins (`$E9CB`, `$839A`, `$83CB`); every hook a component of `margin_enemies` |
| A3 asleep, tint | done: list entries made out of the game's span skip their handler (`$E9E3`) until they reach it; the game's own off-screen sleep (`$E7BE`) kept in the margins with the option; grey tint |
| A4 attacks 4:3 | done (`player_attacks_4_3`, bit 7, on): off, a ninth bit for the player's shots (`$05C0` table) set at the allocator `$DD0B`, carried through the scroll `$B475` and the moves `$B524`/`$B58D`/`$B25C`, removal at `[8 - OM, 248 + OM)` (`$B48C`, `$B27C`), draw on the second page (`$21`, `$C5DC`), background test with the high byte (`$D17C`, `$D1B8`, `$D1DC`), 16-bit hit test for boxes wholly in a margin (`$E1BC`) and margin shots left out of the 8-bit test (`$E298`); checked with a DEBUG_HIT build: every margin hit inside the box, none on the far side. Enemy shots from the margins not added: the original's off-screen enemies never fire (`$DD21`) |
| A5 edge spawns | done (never asleep, never a record): kind `$39` fliers (bank `$07` `$AA71`) made at 256 + OM; checked by a RAM-made flier: x `$0180` at margin 128 with the option, `$0100` without |
| A6 reserve, slotless | done: margin spawns leave 4 slots and wait as records (made at the game's span at the latest); slotless sleepers drawn after the object loop (`$E9F1`) with their first picture; checked with a 16-slot build: the 85 entries at the original's places |
| A7 invincible | done: the game's debug constant `$E40E` (damage skipped) and the crush (bank `$0D` `$ABE2`); pits still kill |
| A8 no slowdown | done (`$F016`); off: the whole hack in the timeless zone, JSR hooks made JMPs to per-place trampolines charging the game's cycles of each place (`$501E`), several-path places charging their path, the margins' work held (`$501F`: objects past the band, asleep and woken objects, margin shots, strips and spans, records, pictures), interrupt entries charged back. Six scripts, lag frames: original 630, margin 0 584 (one for one over the first 470 to 1606 play frames, then sub-instruction noise), margin 128 765, shots in the margins 468; matched-camera frames: margin 128 302 original / 260 pack |
| A9 smooth scrolling | done at the scroll latch (bank `$0C` `$8338`): x and y, offsets 0 / 256 |
| A10 level select | done: Up held + Select in play: `$BF` = `$21` (the game's debug stage end) |
| A11 parity | every option off, margins 0 and 128: RAM equal to the original's at every 100th frame to 6600 from power-on ($B8 and the stack included), two scripts; `margin_enemies` on at margin 0: the original's lag frames until the first sub-instruction flip |
| A12 | the game had only the USA release; the 7 fan translations and 5 trainers of the Hackset archive take the pack (all parts found) and the decoder (their CRCs added); the mapper 238 pirate is refused |
| A13 | done (doc `docs/hacks/gijoe/WIDESCREEN-HACK.md`) |

Checks: probe runs (`gijoewide/probes`), see the hack doc section 5. Not checked: stages past
mission 2's first, the fliers made by the game itself, a hit in the left margin, the crush with Invincible.

## State at the end of the 27/12 session (context ran short)

Done and committed: the timeless zone, JMP trampolines with per-place charges (tools/costs.json),
several-path charges, interrupt entries charged back (vector stubs, +7 each), the margins' work
held ($501F: past the band, asleep and woken objects, margin shots, strips, spans, records,
pictures), RAM parity at margins 0 and 128 with every option off. The zone (4096 bytes) is full.

## Round 4 (2026-12-27, done)

1. Zone page 1 ($500B = $C1, Vice-style): cold code (records, reserve, slotless pictures, grown-OM
   gaps, smooth report, level select, dup test / slot search) in page 1 via resident P1_CALL stubs;
   page 1 reaches the game and page 0 only through resident GC_CALL stubs; NMI/IRQ over page 1
   push a frame to p1_rti_n / p1_rti_i that shows page 1 again. Resident to $21FE, page 0 to
   $2DF5, page 1 1354 of 2048 bytes.
2. WV_MARK per slot ($5700): MARK_AHEAD (list entry made out of the game's span, or a record made
   by the hack; set at wide_slot, $DE1B, from WV_LISTING + entry_window / WV_HLV), MARK_EXTRA
   (made while the hack holds, or kept past the original's band, set at wide_band $E769). Marked:
   the whole turn held from $E983 (wide_turn, charges the original's free slot 11 cycles) to
   $E9E9 (wide_next restores $070B). HOLD_OFF returns to WV_THELD so hooks inside a held turn keep
   it held. The old past_band hold at E9CB removed.
3. $DDB3 (wide_dup, JMP) and $DE0B (wide_alloc, JMP): loops at the original's cycles with marked
   slots free; a marked copy found by the game's own scan (no hold, WV_LISTING) is handed over:
   mark cleared, the original's fresh spawn charged (loop, DE0B, DE1B 93, placement 86 + $72 and
   page crossings, kind tail from src/tails.inc measured with ZSPAN=DE0A:ED55 over 6 scripts), then
   PLA/PLA/RTS ($DDC1) or the RTS at $DE0A for the kind that JMPs to DDB3. About 30 handovers over
   t40 m128 (WV_HO watch).
4. Matched-camera (mrun.ps1): same camera at the same frame: 7E1 m128 24 orig / 24 pack, 761 m128
   32 / 33. Camera-paired (within 120): 7E1 228 / 297 (mixed per script: -,+,+,+,-,-), 761 215 /
   179. pairgap.py (t29, j33f4): the gap sits on CPU-bound stretches (idle 0 or 13 cycles in both);
   on differing frames the pack's game ran more of its own objects ($070B, held turns excluded) on
   112/140 and 64/90, with equal objects the lags balance (+0, +2): a world difference (margin
   enemies arrive earlier and stay the game's after handover), not accounting.
5. feat/wide-new merged (df97c9ee, core lot 5cdbdf8d/69ecbbcb: interrupt entry in the zone is game
   time); the +7 charges removed from wide_nmi / wide_irq; m0run.ps1 (7E1 margin 0): lag 102 118
   57 119 50 138 (orig 87 80 51 200 95 117), first flips at play frames 1606 884 1328 470 604 1583,
   as before (one for one to there).
Parity, every option off: RAM equal at every 100th frame to 6600 (t40 at margin 128, j33f4 at
margin 0).

Left: the made-ahead objects' extra game objects after handover (world divergence, see 4); kinds
not in tails.inc use 140 cycles; DE0B in our world may pick another free slot than the original's.

Probe accessors (local, never commit): tools/zaxnes-probe-accessors.patch plus
nes_bus.rs zz_stall_cycles; scratch scripts in G:/3DSen/tmp-ag-gijoe (reapply.py re-inserts them).

