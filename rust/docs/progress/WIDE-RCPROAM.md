# WIDE: R.C. Pro-Am (USA)

Night lot of 2026-12-27, game 7 of the list (`widescreen-nuit/PROMPT.md`).

## State: blocked on A1 (the margin decoder)

Done: the disassembly (`rcproamwide/disasm/zaxnes-local`, rebuilt byte for byte, SHA-1
`31367A6C...`), the probe wrapper (`rcp.sh`), a race reached (B held is the gas; Start pauses).

## What is known

- AxROM: two 32 KiB banks, the game's code in bank 0 at `$8000`-`$FFFF`; **one-screen
  mirroring**: a single nametable holds the track and the status bar (bottom of the screen).
- The camera is `$33:$32` across (also the PPU's x scroll) and `$37:$36` down; `$0401` the y
  scroll; the projection is tilted (camX = X - Y, camY = (X + Y) / 2, `$AE56`).
- The row drawer `$9A4E` (and the column drawer `$9BD6`) reads, for a plane point (px, py)
  (px = camX + 7, py = camY or camY + `$E0`):
  - a map cell of 256 x 128 pixels: `$064C` (RAM) + `$9BC8[py >> 7]` + (px >> 8) (13 cells a row);
  - its block: the word `$E6FA[m]` / `$E729[m]` (high), then the byte at + (px >> 7) & 1;
  - its 4 x 4 cells of 32 pixels: the word `$E7B6[u]` / `$E7F8[u]`, then the byte at
    + ((py >> 5) & 3) x 4 + ((px >> 5) & 3);
  - the tile: the pointer at `$9B1D + ((py >> 3) & 3) x 8 + ((px >> 3) & 3) x 2`, + the cell's byte.
  The row is pushed to a 32-byte stack buffer (`$0100`-`$011F`, column n at `$011F - n`).
- What is not resolved: how a nametable row maps to py. The status bar shares the one nametable
  (rows 2-6 of the dump hold it), so the track's ring is not the 30 rows the formula above was
  first fitted with: the fit against a race's nametable gave 23 of 960 tiles. The next step is to
  read the copy of the row buffer to the PPU (after `$9B81`) for the nametable row a py goes to,
  and the scroll split under the status bar.

## Not started

The pack (A2-A11), the doc. The CPU cars have 16-bit positions (`$049C`/`$04EC`, `$04C4`/`$0514`),
so A2 should be possible once A1 is.
