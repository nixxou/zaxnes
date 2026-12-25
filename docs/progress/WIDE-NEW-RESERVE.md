# WIDE-NEW: extra slots for the margins' enemies (`margin_reserve`)

Owner, 2026-12-25: behind the option only (off: today's behaviour, the rule that leaves slots for
the game's own entries). `margin_reserve` ("Extra slots for the margins' enemies") must mean a
complementary table that raises the number of objects, as SMB1/SMB2/NG3 do, and the margins'
enemies must not be limited by the game's slots.

Today (judge round) none of the 11 new packs has extra slots: `margin_reserve` only keeps N of the
game's slots free for its own spawns (Contra, Jackie Chan, DuckTales 1/2, Batman: 2; GnG, Felix: 3;
JTS: 1; Shadow of the Ninja: 2); Chip 'n Dale and Shatterhand have no rule. Only DuckTales 1 was
measured (3000 frames of the Amazon at margin 248: 17 entries without a slot before its rule, 0
after).

The model (NG3 `docs/hacks/ng3`, "The reserve"): objects past the game's slots kept in the
extension's RAM; each frame each takes its turn of the object loop through a free slot (its bytes
put in, the game's routine run, its bytes kept back, the slot's own put back); with no free slot it
only follows the scroll; handed to the game when the game makes its entry or when it reaches the
original screen (a free slot gets it); emptied on an area change or a death.

## Per game (to do one at a time, measured before and after)

| Game | Enemy slots | Fields (to confirm) | State |
|---|---|---|---|
| Batman | 6 of the list (1-6) | `$0500`-`$05F0` (16 x 16) + `$04F4` (the creation `$8CCC` writes those; `$0400`-`$0480` are banks 2-4, not objects); active bits `$A4`/`$A5`; `$AF` drifts in the game itself (shots), not a count to trust | DONE: reserve of 14 (17 bytes each, `$3400`): made through slot 6 lent (`$8CB5`/`$8D25`), run after the object loop (`$DD89`, `$80B4` with `$1D`/`$1E` = 0), drawn after `$CA20` (`$DD9D`, slot 6 lent, `$EC` = 0), handed to the game by the list's own entry or at the original window with 2 slots free; emptied on `$88` change or a camera jump. 6000 frames at margin 248: 8-9 alive at once (6 before), mean 4.8 (2.6-3.3), awake or asleep; margin 0 and option off: RAM equal to the previous pack (5000 frames). Pitfalls met: 32-byte entries overflow Y past 8 entries; the wide window reaches M + 95 past the screen (16-bit test) |
| Jackie Chan | 9 (7-15) | DONE (packs 2d7355a): 16 entries, 29 fields; made by the pass ahead (slot 7 lent if none free), run in slot 7 lent: scroll (bank 11 far call `$B4AD` + `$D660`), AI (bank 8 far table `$8009` -> `wide_ai`), sprites (`$C33B`), dup (`$F6B1`, keeps A/Y: its caller reads Y). Stage 1 m248: 6 max / 2.75 mean as before (slots never full there); KEEP_RESERVE probe build: entries behave in the reserve. m0: 15 transient frames (NMI timing, as documented) | DONE |
| Chip 'n Dale | 10 (15-6) | DONE: new option bit 9 in the catalogue; 16 entries, 38 fields; spawn free search `$8118` -> `wide_free` (margin entry, <2 free: slot 15 lent), dup `$80FA`, turns after bank 6 `$8000` (`$C7F5`, enter `$8004` with `$4D`=15) and bank 5 `$8000` (`$C837`, `$802F` with `$96`=15). Zone A m248: 17 / 7.4 (10 / 4.5); off and m0: RAM equal every frame | DONE |
| Felix | 12 (10-21) | DONE: new option bit 9; 16 entries, 23 fields (`$0600 + 22 k`, SLEEP); every object the pass ahead makes goes to the reserve (slot 21 lent if none free), run after `$E144`, animated/drawn at `$FB04`/`$FB0A`, handed over in the game's window (cell stays alive: no dup hook needed), removed past the wide view (cell freed). Stage 1 never takes 10 slots: same counts; off and m0 RAM equal | DONE |
| Shatterhand | 12 (0-11) | DONE: new option bit 9; 16 entries, 21 fields ($0600-$06F0, zp $A0-$D0, WSLEEP); making `$AEAB` (TYA/PHA/LDX: the loop returns to `$AEAF`, so the hook cannot cover it), turns at the object loop's end `$C981` through `$C985`; dup by the game's live flags `$0560` (cleared on emptying). USA stage 1 asleep: 8 / 3.15 (7 / 2.6); off and m0 RAM equal | DONE |
| Contra | 16 | DONE (packs 69e5318): 16 entries, 27 fields (`$030A`/`$0324`/`$033E`/`$0358`, `$04B8`-`$05E8` by 16, PL/PH/DORM, at `$3800`); `wide_spawn` sends a margin entry past the two slots kept to the reserve (made in slot 15 lent via `wide_make`, moved by `reserve_take`), waiting only when slots + reserve are short; turns at `wide_enemies`' end through `wide_enemy`, free slot or slot 15 lent, hand-over on the original screen; drawn at `wide_obj_next`'s end as object 25 (`$AEE3`); emptied at `wide_level`. Level 1 never needs it (15 max); FEW_SLOTS build: 519 of 6000 frames, up to 3, asleep in grey in the right margin. Off/m0: the game's random number ($34, the idle loop) and the pad-read frame move with any cycle, so RAM parity is checked with $34 pinned: timing only | DONE |
| DuckTales | 15 (1-15) | DONE (packs 94635ed): 16 entries, 34 fields (`$0600`-`$07F0`, SHX, DORMANT); made in slot 15 lent (`wide_slot` + `$AED5`/`$AF0E` wrappers; `wide_wait` pops one more level), dup `$AF4F`, AI after `$DB78` (own dispatch by kind, `$4A` = slot), sprites after `$DBCF`/`$DB5F` (`$80BE`, `$96`), hand-over on the original screen to a free slot or a swap with the farthest off-screen object; the slot rules now unconditional. Amazon m248: 23 max / 15.5 mean (15 / 9.9); off = old pack RAM every frame; m0 1 frame. Pitfall: `reserve_room` clobbered Y (the entry) | DONE |
| DuckTales 2 | 16 (10 Europe/Japan) | DONE: 16 entries, 19 fields + DORMANT; made in the last slot lent (`wide_gate` + `wide_spawned`), dup `$F493`, turns at the object loop's end inside `wide_next` (covers the 4 callers of `$F221`; call-site hooks failed to port to France/Germany/Japan). 10-slot builds reach the USA counts (12 / 7.94); off and m0: 1 frame | DONE |
| Ghosts'n Goblins | 16 | DONE (packs 34a0928): 16 entries, 23 fields (18 parallel arrays of slots 1-16 + WV_SXL..WV_SPAGE, at `$3800`); the list's object made ahead with <3 free goes to the reserve: `$DA18` -> `wide_slot` lends slot 16 when called from the list's makers (return address `$D6xx`/`$D7xx`), `wide_listed` moves it; turns after the object loop's task (`$F36E`, `$9CC8`; Makaimura `$9CD0`) through the routine table + `wide_think` + `$F181`, free slot or slot 16 lent; the builder lists shown entries (not past an unseen camera jump: game over). USA 6000 frames m248: 16 at once (14), reserve on 629 frames, up to 2; off = old counts, 46 timing frames; m0 RAM equal. Europe/Japan runs never need it (equal counts) | DONE |
| Journey to Silius | 16 | DONE (packs ebc1945): 16 entries, 22 fields (the slot's 16 bytes + `$3500` x 6, at `$3800`); slot search `$90C0` -> `wide_free` (margin entry, <2 free; game's column, none: reserve), turns in `wide_oam_start` (`$C0E3`, not paused) through `$E356`/`wide_dispatch`/`$E407`, free slot or slot 15 lent, hand-over on the original screen; emptied on a 64 px jump and at `$DDFD` (`$CE32`). Stage 1 m248: 15 / 4.39 as before (never full); FEW_SLOTS probe build: reserve on 4788 of 6000 frames, up to 7, 16 at once. Off/m0: timing frames only (Europe: one late frame from the 7-cycle test, then the scripted run drifts). Raf World rebuilt from the Hackset [!!] | DONE |
| Shadow of the Ninja | 8 (8-15) | DONE: 16 entries, 32 fields; zone test sends past-ring entries with <2 free to it (`WV_TORES`), making `$D000` (TYA/PHA/LDX, loop at `$D004`), turns after the enemy loop's call `$FF3E` through `$8FA6`; marks `$0540`. reserve_check costs nothing while empty (else PAL timing shifted the run). 1-1 never needs it (counts as the game); forced probe build OK; off/m0 RAM as before but 10 timing frames | DONE |

Label "Extra slots for the margins' enemies / Cases en plus pour les ennemis des marges" now on
every game of this lot with a reserve (Contra, GnG, Journey to Silius included). Left as they are:
SMB3, Blaster Master and Metal Force (Korea), outside this lot, whose margin_reserve is still the
slot rule alone ("A slot kept for the game's enemies"; SMB3 has margin_freeze_slotless instead).

Probe kept outside the repo: C:/zaxbuild/tmp-widenew/zz_probe_reserve.rs (probe_run, probe_batman_count, probe_ram_hash; needs the contra accessors patch).
