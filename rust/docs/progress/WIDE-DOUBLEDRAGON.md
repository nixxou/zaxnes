# WIDE: Double Dragon (USA)

Agent lot of 2026-12-27 (branch `feat/wag-doubledragon`; packs `wag-doubledragon`, folder
`doubledragonwide`). The hack doc: `rust/docs/hacks/doubledragon/WIDESCREEN-HACK.md`.

## The night's blocker, solved

The title screen reacts to **Select**, not Start: the logo's loop (`$E212`) only waits, and the
NMI (`$E0C5`) goes to the mode menu on `$F7 & $F5 & $20` (Select). The probe's inputs were right;
`300-305:sel,500-505:st` from power-on starts mission 1 (play from about frame 1250).

## State: done for the USA, Japan, Europe and Japan Beta builds

| | Point | State |
|---|---|---|
| A1 | margins from the stage's screens | done (decoder `wide_decode/doubledragon.rs`, self-check, masked column drawn); the animated places (`$0446` records: doors, belts, `$CD29`) drawn at the frame the game last drew (bank 1 tables `$B706`...), a door opened shows open in the margin |
| A2 | `margin_enemies` | done; judge round 1 fixed: every per-frame hook in the `margin_enemies` component (frame settings `$E107` in every NMI, a nested one too; sprites `$E608`/`$FA31`; band `$8C1D`; trigger `$8863`; knives `$DE00`), the core is the reset hook alone (`$FFEE`: the margin asked once, the PPU wait ending on the game's cycle). Margin sprites on the second sprite page `$5300`: no OAM slot taken (`$0503` as without the pack); round 2: the page shown only once cleared and while the game builds sprites (hidden in the demo, cards, transitions). The decoder's row check leaves out the blank tile `$00` |
| A3 | `margin_freeze` + tint | done: the waiting enemies keep the game's triggers (asleep), off moves them out by OM (`$8863`, the band); tint checked by `sprite_tinted` (mission 3, the waiting enemy's 9 sprites tinted, none with the tint or the freeze off); the grey itself is not drawn by the probe's picture |
| A4 | `billy_attacks_4_3` | done and run: the thrower read from the knife's `$039E` in flight (the earlier `$D9B7` mark came too late, at the landing: fixed). Right throw: on removed at `$103`, off flies to `$123` and hits the enemy at `$130`; left throw: on removed at `$74`, off to `$59` hitting the enemy at `$50`; no 8-bit wrap |
| A5 | edge spawns | waived: no generators (all enemies from the sections' lists, `$91EC`, waiting for their triggers `$86A4`) |
| A6 | reserve, slotless | `margin_reserve` (bit 9, on): while the list has entries (`$041E`), an active enemy leaves at the game's 192 px band, the next entry made on the original's frame (poke check: on as without the pack, off it walks on and the entry waits); round 2: a knife lying in a margin gets the game's edges too then, so the next enemy's weapon slot (X + 3, `$92B4`) frees as in the original. Slotless waived: a waiting enemy is never removed by the game (`$8BD2` skips action 3), it holds the original's slot for the original's time |
| A7 | invincible | done (bank 4 `$AA6F`, bank 6 `$B5B1`; falls still kill): life `$40` kept 16000 frames |
| A8 | no slowdown | done (`$E104`); off with `margin_enemies` on, the judge's fighting inputs over 6000 frames: 928 lag frames against the original's 929 at margins 0, 128 and 248, never a frame behind at 128 and 248, one lag frame 88 frames early at margin 0; 0 lines kept (1 line: 925, 2 lines: 923) |
| A9 | smooth scrolling | done (`$E5F3` kept, `$E651` reported): 126 of 127 moving frames +0, margins 128 and 0 |
| A10 | level select | done: Right/Left on the mode menu, the players' records `$06AB`/`$06B7` (`$E2C9`, `$E32F`); missions 2-4 started |
| A11 | parity | done with the judge's `press1.txt` (fighting): options off, margins 0 and 248, RAM identical on every frame of 6000, stack included, in USA, Japan, Europe, Europe VC and Japan Beta |
| A12 | builds | Japan (`6DCE4B23`): the USA pack by signatures. Europe (`A1A0C13F`, PAL) and Europe VC (`6F7649BD`): `-D EUROPE` + `EUROPE_PLACES`. Japan Beta (`41462D21`, a prototype, an earlier program): ported by role, `-D BETA` + `BETA_PLACES`, its pack `doubledragon-japan-beta-widescreen.zxpk`, decoder `DOUBLE_DRAGON_BETA` (animated tables `$2B6` further); without `billy_attacks_4_3` (its knives have no edge removal: `$DDD2` branches to an RTS). PlayChoice-10 GoodSet dump: hooks found, not in the game database |
| A13 | disasm, doc, probes | done (`doubledragonwide/disasm/zaxnes-local`, `probes/`, accessors patch) |

## Not checked

- The vertical sections (missions 2 and 4's upper screens): their sections open once the enemies are beaten, not reached by the scripted fights (mission 4's box at camera x `$200` stayed shut; widening it by hand led to a fall).
- The tint's grey drawn (flags checked; the probe's picture draws no tint).
- The Beta past mission 1's first section (its camera stays at 0 there until the section is
  cleared; mission 3 walked through the level select).
