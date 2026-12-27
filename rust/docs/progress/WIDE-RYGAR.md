# WIDE: Rygar (USA)

Night lot of 2026-12-27, game 9 of the list (`widescreen-nuit/PROMPT.md`).

## State: blocked on A1

Done: the disassembly (`rygarwide/disasm/zaxnes-local`, rebuilt byte for byte, SHA-1
`8D0DB0EE...`), the probe wrapper (`ryg.sh`), stage 1 reached and walked (Start once at the
title; a second Start opens the status screen).

## What is known

- UNROM, 8 banks of 16 KiB, CHR-RAM; the stage code in bank 6.
- The camera: x = (`$15` & `$0F`) screens + `$17` pixels (`$17` is also the PPU's x scroll `$10`),
  y = (`$14` & `$0F`) + `$16`; direction `$18`/`$19`.
- The drawing goes through a task (`$C155` with `#$47`) and a software stack at `$0100,X`
  (`$FF` its top): bank 6 `$91BC`-`$9234` pushes the strip to draw; the fixed bank's
  `$C2A0`-`$C410` draws it:
  - the strip's key (`$0A`/`$0B`) from the pushed coordinates;
  - the area's element lists: the word at `$C922 + 4 x ($1C / 2)` (+2 for the other direction,
    `$20` bit 0), 5 bytes of header (a count and the lists' pointers, copied to `$03`-`$07`), then
    three parallel lists: a sorted coordinate (`($02)`, binary search `$C2F9`-`$C30C`), an extent
    (`($04)`) and a block (`($06)`);
  - the strip's block ids land in `$0378` (`$C345`), then each 8x8 tile is read through the
    block pointer `$B000,X` (bank 6) and its quarter pages (`$C374`-`$C3CB`) into the queue
    `$0330`, the PPU addresses into `$0320` (`$C3FE`), sent by the NMI (bank 6 `$8CA9`).
- So a decoder has to rebuild a strip from the element lists (each element covers a run of the
  strip from its coordinate over its extent), then the tiles from the block pointers.

## Not started

The pack, the doc.
