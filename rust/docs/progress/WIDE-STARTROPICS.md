# WIDE: StarTropics (USA)

Night lot of 2026-12-27, game 11 of the list (`widescreen-nuit/PROMPT.md`).

## State: partial

| | |
|---|---|
| A1 margins | overworld and villages done (`wide_decode/startropics.rs`, 939/960 tiles); dungeons not done (flip-screen rooms, 16 x 12 metatiles, 8-wide grid) |
| A2-A4, A6 | not done |
| A5 | not applicable: no generators |
| A7 invincible | done (`SBC PendingDamage` at bank 26 `$A163` to `SBC #$00`) |
| A8 no slowdown | done (overclock in the NMI hook, bank 30 `$80AB`) |
| A9 smooth scrolling | not done (the camera's world x from `$13`/`$14` needs resolving against Mike) |
| A10 level select | done: the game's own debug start (bank 30 `$8001` = 1) |
| A11 parity | done: RAM identical but for dead stack bytes, margin 0, options off |
| A12 | the European build not done yet |
| A13 | done: `startropicswide/disasm/jogalleciez`, `docs/hacks/startropics`, `startropicswide/probes` |

## Study notes

- To reach the game in the probe without the name entry: a copy of the ROM with bank 30 `$8001` =
  1 (`probes/stdbg.py`, written to `C:/zaxbuild/tmp-widenew/stdebug`), Select+Start at power-on,
  A; its states load in the real ROM (the byte is read at the reset only).
- Labels to addresses: assemble a bank with `ca65 -l` (`probes/stlst.sh`); the segment starts at
  the bank's CPU address (cfg).
