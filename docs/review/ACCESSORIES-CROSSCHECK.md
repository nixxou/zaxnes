# Accessories: cross-check of Zaxnes against other emulators (2026-12-09)

Owner request: check every accessory Zaxnes implements against other emulators, MesenCE first
(FCEUX is not the reference for accuracy). Code read:

- **MesenCE** `nesdev-org/MesenCE` master, `Core/NES/Input/*.h`, `Core/SNES/Input/SnesMouse.h`,
  `Core/NES/NesPpu.cpp` (GPL-3). Identical to Mesen2 for every device below except Pachinko (port
  bit, see the table).
- **MAME** `src/devices/bus/nes_ctrl/` (`konamihs.cpp`, `bandaihs.cpp`, `arkpaddle.cpp`,
  `pachinko.cpp`, BSD-3-Clause).
- **NesHawk** (BizHawk) `NESControllers.cs`, local copy in `ext-tools/bizhawk-src`.
- **FCEUX** `src/input/*.cpp`, local copy in `cleanroom/third_party/fceux` (secondary).
- **nesdev wiki** pages, and, where the sources disagree, **the game's own code**.

Zaxnes: `rust/crates/zax-nes/src/input/mod.rs` (the ports), `zax-nes/src/ppu/tiles.rs` (Zapper
light), the app's `input/` (what the player's devices give).

## Summary

| Accessory | Zaxnes | MesenCE | Others | Verdict |
|---|---|---|---|---|
| Zapper (port 1/2, Famicom) | trigger D4, light D3 low; light = the beam has passed the aim in this frame; reach 4 px by default | trigger D4, light D3 low; light only while the beam is **0 to 20 lines** below the aim; brightness >= 85; radius 0 by default | FCEUX: reach 4; NesHawk: about 10 | **Gap**: Zaxnes sees light for the rest of the frame once the beam passed, MesenCE only for 20 lines (the photodiode's decay). To align, behind Fidelite+ or always (lead Z1) |
| Two Zappers | same per port | same | same | OK |
| Bandai Hyper Shot | D1 of `$4016` = player one's pad, serial, A included | D1 of `$4016` = the pad byte, A first | MAME: bit 0 unused (no A) | OK with MesenCE; MAME differs on the unused A bit only |
| Konami Hyper Shot | `$4017` D1 P1 Run, D2 P1 Jump, D3 P2 Run, D4 P2 Jump; `$4016` bit 1 = 0 enables P1, bit 2 = 0 enables P2 | D1 P1 **Jump**, D2 P1 **Run**, D3 P2 Jump, D4 P2 Run; bit 1 enables **P2**, bit 2 enables **P1** | MAME and nesdev: as Zaxnes. FCEUX: 4 unnamed bits on D1-D4 latched at strobe, no enable | **Zaxnes kept**, confirmed by Hyper Sports' code (below). MesenCE has both pairs swapped. The enable bits are not observable in Hyper Sports (it always writes 0) |
| Four Score | pads 1-8, 9-16 the second pad, signature `$10`/`$20` (read 20 on `$4016`, 19 on `$4017`), then ones | same | NesHawk: same | OK |
| Famicom 4-player adapter (simple) | players 3/4 on D1, then ones | `TwoPlayerAdapter`: D1 of the sub pads, then ones | NesHawk: same | OK. MesenCE also has the Hori adapter (Four Score protocol with reversed signatures on D1): not in Zaxnes, no database entry uses it |
| Arkanoid paddle NES | knob D4 MSB first inverted, button D3; value **98-242** | same bits; value **84-244** (`0x54-0xF4`) | NesHawk: 84-244; FCEUX: 98-242; MAME: 9 bits `0x78-0x1F8` | **Gap** on the range: Zaxnes follows FCEUX. Widen to 84-244 (lead A1) |
| Arkanoid paddle Famicom | button D1 of `$4016`, knob D1 of `$4017` | same | NesHawk, FCEUX: same | OK, same range gap |
| Arkanoid II (two paddles + recorder) | first paddle only | (not separate) | | Known limitation, already listed |
| Super NES mouse | 32 bits on D0 of `$4017`, latch on strobe fall, sensitivity cycles on reads while strobe high; speed x1 / x1.5 / x2 | same frame; sensitivity by **table** `{0,1,2,3,8,10,12,21}` (medium) and `{0,1,4,9,12,20,24,28}` (high) on the count clamped to 7; **direction bits keep the last direction moved** | FCEUX: x1.56/x2.25/x4 on X only | **Gap**: adopt MesenCE's tables and sticky direction bits (lead M1) |
| Power Pad | D3/D4 serial, FCEUX tables, side A / side B | same serial order, but MesenCE's **side A** is Zaxnes's side B (it inverts each row of four for side B) | FCEUX, NesHawk: as Zaxnes; nesdev numbers side B 1-12 | **To settle**: only the numbering of the buttons shown to the player differs, not the bits. Check with the Power Pad test cartridge (lead P1) |
| Family Trainer | `$4016` OUT0-2 pick **one** row (first 0 wins), 4 bits active low on D1-D4 | rows whose bit is 0 are **OR-ed** together; columns in the reverse order (same side swap as the Power Pad) | FCEUX: as Zaxnes | **Gap**: OR of the selected rows (lead P2); side numbering as for the Power Pad |
| Famicom microphone | D2 of `$4016` while held | D2 of `$4016`, held only **one frame in three** | MAME (not read) | **To check**: MesenCE turns the bit on and off; some games may wait for a change (lead MIC1) |
| R.O.B. | own model | none | none | No reference to compare with |
| Famicom 3D glasses | OUT1 of `$4016` read | not an input device | | Not an input; nothing to compare |
| VS. Zapper | cabinet wiring (`zax_nes::vs`) | `VsZapper.h` | NesHawk `VSZapper` | Not re-read this time |

## Konami Hyper Shot: what Hyper Sports does

`Hyper Sports [Japan][!!].nes` (NROM, PRG at `$C000`), its controller routine at `$C183`:

```
C183  LDX #$01 / STX $4016 / DEX / STX $4016   strobe
C18C  8 x: LDA $4016 / LSR / ROL $E0           pad 1 -> $E0 (A in bit 7 ... Right in bit 0)
           LDA $4017 / LSR / ROL $E1           pad 2 -> $E1
C19D  LDA #$00 / STA $4016                     both pairs enabled
C1A2  LDA $4017 / TAY / AND #$06 / LSR / TAX
C1AA  LDA $E0 / AND #$30 / ORA $C1F0,X / STA $E0   keeps Select/Start of pad 1 only
C1B3  TYA / LSR x3 / AND #$03 / TAX / LDA $C1F0,X / STA $E1
C1F0  .db $00, $40, $01, $41                  D1 -> B bit ($40), D2 -> bit 0
```

So the game never reads A, B or the d-pad of the pads: the Hyper Shot is the only way to play it,
which is why Zaxnes gives it the pads' B and A by default. The button on D1 becomes the game's B
bit, and the event code that speeds the runner up on each press (`$E645`: `LDA $05,X / AND #$C0
/ BEQ / INC $7F`) counts that bit: **D1 is Run**, as nesdev and MAME say. MesenCE's
`KonamiHyperShot.h` puts Jump on D1.

## Follow-up, same day: what was changed and added

Applied (commit `b2adcac9`):

- **A1** Arkanoid knob 84-244, centre 164 (MesenCE, NesHawk).
- **M1** Super NES mouse: MesenCE's sensitivity tables, direction bits kept from the last move.
- **P2** Family Trainer: every row whose `$4016` line is low is read, ORed (MesenCE).
- **Z1** Zapper: light seen only up to 20 lines below the aim, **under Fidelite+ only** (the
  default keeps REQ-CORE-062 / AMD-021 R2-006, which the owner validated).

Left open: **P1** (side numbering, to settle on the Power Pad test cartridge) and **MIC1**
(MesenCE pulses the Famicom microphone one frame in three; no game was found to need it).

Added, every protocol from MesenCE unless said:

| Accessory | Games (nes20db) | Where in the app | Source check |
|---|---|---|---|
| Konami Hyper Shot | 7 | own tab | nesdev + MAME + Hyper Sports' code (MesenCE swaps Run/Jump) |
| Coconuts pachinko | 6 | Arkanoid paddle tab (owner: no tab of its own); lever on R2's depth or on the paddle's knob | MesenCE + MAME agree (0-99, inverted, MSB first after the pad byte) |
| Party Tap | 5 | "Other controllers" tab | MesenCE only |
| Exciting Boxing | 1 | "Other controllers" tab | MesenCE only |
| Jissen Mahjong | 6 | "Other controllers" tab | MesenCE only |
| Karaoke Studio microphone (mapper 188) | 2 | none: the Famicom microphone's sources drive it, the game counts as a microphone game | MesenCE (`BandaiMicrophone`, level on one frame in two) |
| Oeka Kids tablet | 2 | a box in the mouse's tab; pen on the pointer through the camera, touch below line 48, left button | MesenCE (BizHawk has the same scaling) |
| ASCII Turbo File | 42 | none: plugged by the database, `<rom>.turbofile` | MesenCE |
| IGS Battle Box | 9 | none: plugged by the database, `<rom>.battlebox` | MesenCE |
| ABL Pinball (NES20DB 7e) | 1 | the pachinko's section of the paddle tab: plunger on its lever's settings, flippers Left/B and Right/A, nudge Up/Down; its own Visualise view | NintendulatorNRS `c_e_ablpinball.cpp` (MesenCE has none); the game reaches its table |

None of these was played on a real game image in this session: core tests reproduce the
reference's register behaviour, app tests cover the bindings and the shortcut moves.

Not done, and why:

- **Hori Track** (trackball): no image in nes20db 2021 names it; would be a box in the mouse's
  tab.
- **Subor keyboard + mouse, Family BASIC keyboard, data recorder, Doremikko, PEC-586**: they
  need a keyboard passthrough and a tape UI, a lot of their own.
- **Barcode Battler, Datach**: a barcode entry UI.
- **Pokkun Moguraa, Top Rider, Double-Fisted, RacerMate, U-Force, Miracle Piano, City
  Patrolman, Excalibor, Golden Nugget**: MesenCE does not support them ("not
  supported yet"); no reference to check against.

## Leads (also in FIDELITY-LEADS.md)

- **Z1** Zapper light window: MesenCE sees light only up to 20 lines below the aim after the beam
  passed it.
- **A1** Arkanoid knob range 84-244 (MesenCE, NesHawk) instead of 98-242 (FCEUX).
- **M1** Super NES mouse: MesenCE's sensitivity tables and sticky direction bits.
- **P1** Power Pad / Family Trainer side numbering: Zaxnes (FCEUX, nesdev) vs MesenCE swapped;
  settle on the Power Pad test cartridge.
- **P2** Family Trainer: OR of every selected row (MesenCE) instead of the first.
- **MIC1** Famicom microphone: MesenCE pulses the bit one frame in three while held.
