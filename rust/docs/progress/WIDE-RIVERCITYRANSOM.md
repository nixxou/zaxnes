# River City Ransom widescreen (night lot, 2026-12-27) - BLOCKED

Sources: `zaxnes_zxpksources/rivercityransomwide` (the local disassembly copied, rebuild
verified: `REBUILD: OK (byte-identical)`, CRC `E9C387EC`).

Blocked on A1: the game scrolls one nametable wide (horizontal mirroring), so the margins need a
decoder from the sections' layouts, and the code that builds a section's columns was not found
in the time given to the game:

- the VRAM queue (`$0545`, read `$06B7` / write `$06B6`, drained by `$C50B` in the NMI) is filled
  by `$C49C`-`$C505` from a column buffer at `$058E`, but no write to `$058E` showed while walking
  the first section (frames 1050-1100), and the probe's write trace of the queue gave PCs whose
  bytes are data in the bank mapped then;
- the disassembly is the local auto disassembler's (no names; banks mapped at `$A000` are
  labelled as at `$8000`), so the section's layout reader has to be found from the probe.

What is known and ready for the next attempt (see the copied `HANDOFF.md`):

- the 9 entities (0-3 players, 4-8 enemies) keep a 16-bit world x (`$83`/`$8C`): A2 is the cheap
  case (the drawing alone culls at bank 8 `$82C8`), as in Double Dragon II;
- the camera is `$DC`/`$DD`, its bounds per section in bank 1 (`$B9EC`, 4 bytes a section);
- NMI `$FF4F`, IRQ split for the status bar `$F1D9`.

Next step: trace the nametable writes of a section's first draw (the probe's `NTLOG` against the
camera, then the PCs that store the queue's data bytes) to reach the layout data.
