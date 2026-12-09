# Lot BARCODE (owner request, 2026-12-09)

Barcode readers: the Bandai Datach (mapper 157, 7 games, reader in the base unit) and the
Barcode Battler II on the Famicom expansion port (Barcode World, NES 2.0 expansion device 24).

## Owner's design

- Accessory configuration: either "use camera" (choose the device) or code entry.
- Code entry: an on-screen keypad in an overlay, which also answers the real keyboard, a
  "random EAN-13" button, and a drop-down list in an overlay on the right with the known codes
  and what they give, for the games whose codes were published.
- Yu Yu Hakusho (Datach) and Barcode World read everyday barcodes (any EAN-13).

## References (read, not copied)

- Datach stream: BizHawk `DatachBarcode.cs` (from Nestopia) and FCEUX `boards/bandai.cpp`:
  33 quiet modules, guard, EAN-13 or EAN-8 bars, the check digit recomputed, guard, 32 quiet;
  one module per 1000 CPU cycles; read on bit 3 of `$6000-$7FFF`.
- Barcode Battler II: FCEUX `input/bworld.cpp`: 20 bytes (13 digits then `SUNSOFT`) on D2 of
  `$4017`, one bit per read, start bit then 8 bits inverted.
- Known codes: retrostuff.org lists for Dragon Ball Z (40 cards), Ultraman Club (40), SD Gundam
  Wars (all); unverified by their author: check each in the emulator.

## Steps

1. [x] Core: Datach stream in `BandaiFcg` (157), `scan_barcode` through the board, cartridge,
   core, engine handle. Transient (outside the savestate), recorded in FIDELITY-LEADS.
2. [x] Core: Barcode Battler on the expansion port (`InputPorts`).
3. [x] gamedb: expansion 24 -> `barcode_battler`, `Expansion::BarcodeBattler`.
4. [x] Host: `expects_barcode_reader`, `scan_barcode`.
5. [x] UI: overlay (keypad, keyboard, random EAN-13, known codes on the right), shortcut to open.
6. [x] UI: Accessories tab "Barcode reader": entry or camera (camera = step 8).
7. [~] Known codes files per game: DBZ, SD Gundam, Ultraman from retrostuff (no names on the pages); unverified, no Datach ROM on this machine.
8. [~] Camera (owner approved nokhwa + rxing, 2026-12-10), feature `camera`: `barcode_camera.rs`
   (thread, preview, EAN-13/8 read, same card ignored 2.5 s), settings `input.barcode_camera` and
   `input.barcode_camera_device`, choice in Accessories, preview in the reader window. To do:
   owner test with a real card, add `camera` to the packaging scripts.
9. [ ] Android (system camera) and web (`getUserMedia`, asked only when the camera mode is
   chosen; dropped if the browser cannot) - owner idea 2026-12-10.
