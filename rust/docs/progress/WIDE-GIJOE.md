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

## Round 5 (2026-12-28, coordinator's exactness round, partial)

Done:
- Charges one instruction at a time (CYC macro, trampolines from tools/cycles.py checked against
  costs.json), so an interrupt lands at the original's instruction end; dup test and slot search
  charged per instruction; the long 4-cycle charges and the measured tail table removed.
- Handover by the game's own spawn: a made-ahead copy found by the game's read-ahead is not a
  duplicate; the game spawns the entry in the original's slot (real time, exact by construction)
  and the copy is dropped (never ran: asleep with margin_freeze) or replaces the new object's
  state (ran: freeze off). AHEAD sleepers no longer wake at the span: they wait for the handover.
- Slot search (DE0B) picks the original's slot (marked slots free); a marked object there is
  moved (move_slot, page 2, its shots' parent links remapped) or dropped; the hack's held spawns
  take the lowest free slot. Slot loops: bank 08 $A092 / $BA6B, bank 0A $9792 see marked slots as
  empty, with the empty slot's cycles. Band (E769) at OM charges the game's own path, and an
  object the original removes is marked extra with the removal charged.
- RNG ($B8/$B9) kept through every hold (held work's $C512 draws undone).
- Held turns give back the site's cycles that ran held (E9E9 JMP + charge, AFFB JMP).
- HOLD_IN (item 26) at every zone entry (trampolines, JMP hooks, NMI/IRQ stack-free with a 22-cycle
  debt): from a PATCH=0 state, 300 frames, every sync place equal frame for frame except the
  first NMI's own entry (paid back by the debt), no lag mismatch.
- Zone pages 1 and 2 (page 2 called from page 1 only); NMI/IRQ restore whatever page they broke in.

Results:
- Margin 0, 7E1: lag one for one until the first flips (play frames 1606 884 1380 470 604 1583),
  RNG first differs at play frames 580, 220, 1186, 175, 480, 1158. flipchk.ps1 traces the first
  timing difference of every script: each is the NMI taken 1-3 cycles off inside a hook's
  charges (t40 E9E9, t29 C776 left path, t53 C636, j33f4 AFFB, j47f6l C789/C79B, j61f5 AFFB),
  the open core item (an interrupt asserted on an instruction's last cycle is taken by the
  console after the next one, by the pack at the charge's end).
- Margin 128, 7E1 (m128suite.ps1, objcmp.py, slotcmp.py): same camera at the same frame lag
  86 orig / 85 pack (5/5, 10/9, 5/5, 40/39, 5/5, 21/22); objects the game ran per such frame
  1.65/1.54, 2.05/2.01, 1.96/1.95, 1.76/1.79, 2.28/2.26, 2.17/2.16; game objects in the
  original's slots on 93% of those frames (384/425 ... 567/585).
- Options off: RAM equal at every 100th frame to 6600 (t40 m128, j33f4 m0), stack included.

Left (not exact yet):
- The graphics slots ($07C4-$07CA, C143): margin objects load their sets into the game's three
  sprite graphics slots, so the game's own request takes another path (+39 cycles seen at
  margin 128, freeze off, from a PATCH=0 state, frame 2) and its state differs from the
  original's. Exactness there needs the margins' sprites to stop sharing the game's CHR slots.
- With freeze off (381) the original's off-screen sleep (E7BE) of objects the hack runs is not
  charged; the CDL tool (cdldiff.py, probe GPR=1) attributes debts to game PCs, so its per-PC
  numbers are not yet usable; only the sync/trace tools are.
- Enemy shots made by held objects (table $0520) are not marked: the shot loop (bank 0D $95C7)
  runs them in game time.
- The 761 table and the camera-paired table were not re-run this round.

Probe accessors (local, never commit): tools/zaxnes-probe-accessors.patch plus
nes_bus.rs zz_stall_cycles; scratch scripts in G:/3DSen/tmp-ag-gijoe (reapply.py re-inserts them).


## Round 6 (2026-12-28)

Done (pack wag-gijoe 79ad9476..ae0e057d, probes 715acab8, bded588f):
- Graphics slots: $07C4-$07CF kept through every hold and put back at its end; a held turn draws
  only with a set already loaded (WV_NODRAW aborts its picture); the game's request at C143 takes
  the original's path. Margin CHR of their own would need core support: a CHR bank per sprite of
  the second page (for example a 1 KiB bank in the flags byte $5401 + 4n, fetched for that sprite
  alone); the second page is drawn with the game's banks of the moment, 8x8 only.
- Freeze off: the original's sleep after E7BE is charged by its caller (E7FB 16, bank 08 B101 and
  AFB6 8, bank 07 A4BC's off-screen path 46), the rest of the turn held (sleep_cost_x, page 2).
- Enemy shots ($0520): made by held work marked (WV_SMARK, DD72); the search DD14 is the
  original's (a marked shot in its entry moved or dropped); the loop B5CD/B61E holds a marked
  shot's turn as the original's free entry.
- Player's shots, attacks out of 4:3: a shot the original removes at B524/B48C/B27C and the hack
  keeps is marked (WV_PMARK); the removal and its RTS chain back to AFFB charged, the rest held;
  its later turns held; the allocator DD04 takes its entry where the original does; the entry gets
  the original's bytes back (WV_PSHADOW) when the shot is gone.
- Free slots: a slot an object the original does not have takes keeps the original's 18 arrays
  (WV_SHADOW, EXT+$800) and gets them back when it leaves (move, drop, gone in its turn: settled
  after each turn and before each search).
- Held work's scratch: $10-$3F, $F0-$F8, $74 kept through a hold (the interrupts write none).
  Held work's sprites go to the second page (the game's OAM index untouched).
- CDL tool: the probe (GPR=1) counts each game instruction's own cycles, a held one's real ones
  (none), and credits the stall a debt makes game instructions pay to the hook last entered
  (w gdebt); cdldiff.py prints it. trcmp2.py aligns traces by PC sequence (difflib), dropping
  zero-time (held) instructions. cdl.ps1 takes -Margin and any options list.
- Code moved for room: wide_step, the shot helpers, sleep_cost to page 2; the player's shot hooks
  to the resident part; the CYC/ADJ macros before the resident code.

Results:
- From PATCH=0 states replayed with the pack (st_o4400 120 frames; st3, st4, m21 300 frames):
  every sync place equal frame for frame with 7E1, 761 and 21, and with 01 in st3/st4/m21, but
  the first NMI's entry (HOLD_IN debt). 01 from st_o4400 differs at frame 12: the object that
  acts in the margin where the original's sleeps reaches the screen sooner (freeze off's design).
- Margin 128 tables (m128suite, matched.py, objcmp.py, slotcmp.py; 6 scripts, frames 4200-6600):
  7E1 total lag 88 135 58 158 59 117 = 615 (orig 87 80 51 200 95 117 = 630); same camera
  38/38 24/25 10/10 17/17 12/12 71/71; camera-paired orig 360 pack 372; objects per same-camera
  frame 1.83/1.83 1.93/1.98 1.99/2.02 2.05/2.02 2.09/2.14 2.09/2.10.
  761 total 113 148 48 134 48 73 = 564; same camera 3/3 3/3 5/5 12/13 3/1 0/0; camera-paired
  orig 220 pack 153. The 761 first sync difference (t40, frame 4312) is an NMI taken one cycle
  late inside wide_next's charges (the core lot 2 item).
- Options off: RAM equal every 100th frame to 6600 (t40 m128, j33f4 m0). A pack state played on
  without the pack: 300 frames, frame counter and camera moving.
- Tests: lib 260 passed, portable_state 5 passed.

Left:
- Margin 0 tables wait for core lot 2 (interrupt on an instruction's last cycle).
- Freeze off (01): objects the original has act in the margins where its
  own sleep; the worlds differ from the first one that walks in (by design); exactness there
  would need a shadow of the original's sleeping copy.
- Bank 07 A4BC's off-screen path writes ($0420,X, $0420, $04F0, $0500, y) are not made when the
  object acts in the margin.
- A player's shot moved off-screen by the scroll correction (hi set without the removal test) is
  not marked.
## Round 7 (2026-12-28)

- Bank 07 A4BC's off-screen path (freeze off, an object the original has acting in the margin):
  its writes to slot 0's bytes (INC $0420, $04F0 = $DC, $0500 = $80) made as the original's;
  its writes to the object itself left out (the object acts). Not for held work.
- Player's shots (attacks out of 4:3): the edge test marks on the low byte alone, the original's
  test, so a shot the scroll correction (B475) took past the edge is marked at its next test
  below 8. The original keeps a wrapped shot of 8 or more on the far side: left as an open point.
- WV_NODRAW measured (NDCOUNT build, $59B8/$59BA, ndsuite.ps1 + ndcount.py, 7E1 m128, play frames
  4200-6600): held objects not drawn on 457/408/393/544/390/460 frames of 2401 (t40 t29 t53
  j33f4 j47f6l j61f5: 19.0, 17.0, 16.4, 22.7, 16.2, 19.2%), 1.04/1.12/1.10/1.13/1.01/1.51
  objects per such frame, runs up to 108/68/188/89/210/129 frames. Not a rare flicker. No exact
  pack-side cure (last set: wrong tiles; borrowing an unused slot: the slot-state leak; MMC3 CHR
  ROM: no spare bank). Core feature written in the hack doc's open points: per second-page sprite
  CHR bank (flags $5401+4n bit 1, bank table $5500+n, 1 KiB banks).
- Freeze off (01) documented as designed in the hack doc.
- 761 table unchanged (113 148 48 134 48 73; same camera 26/25); CDL from st_o4400: 21, 761, 7E1
  equal 120 frames.
Judge round (2026-12-30, main session): the decoder tries the place one screen either side when
`$54`'s nametable bit is not the frame's (blank margins at 4 of 12 camera crossings before, none
after over 2300 frames); two redrawn columns on the left (a stale tile every 16 pixels of scroll
before: 85 bad frames of 2018, 0 of 605 after); the slotless records whose set is not loaded drawn
from their own CHR bank like held objects (half of them were invisible). Kind `$39` found by a
static read of the stages' lists in mission 4 stage 4, not reached in play (the scripts end in
mission 1). Parity, every option off, margins 0 and 128: RAM equal at the 60 shots (stack and
`$B8` left out). Not checked: the breakable blocks in the margins against the game's redraw.