# Lot LIBRETRO-MORE: what the application does that the libretro core does not yet

Branch `feat/scaling` (worktree `G:\3DSen\wt-scaling`). Owner request 2026-11-29, from the list
of what works in the application and not in the core:

1. FDS discs (the BIOS in the system folder, the disk menu).
2. VS. System coins and service button, on the keyboard as MAME and the application (5, 6, 9).
3. HD packs in 2D.
4. The 3D profile also found by the ROM's data CRC (the game database), the file name first
   when it matches.
5. SBS output and the Famicom 3D System.
6. RetroAchievements (memory map, achievements declared).
7. Cheats declared in the `.info`.
8. (NesHawk and FCEUX engines: not needed, owner.)

No regression on GitHub issue #2: 3D at 4:3, 3D resolutions down to 240p, the picture upright
with glcore in 2D and 3D, the Zapper (port device, crosshair), untitled 3dSen profiles found by
their file name. Its open points are what step 4 fixes: *Adventures of Lolo (U)*, *Arkanoid (U)*
and *Hudson s Adventure Island (U)* not found for the (USA) ROMs. `empty.3dn` is 3dSen's blank
template profile, known to the database with no game on purpose.

## Done

- The game database moved from zax-app into the crate `zax-gamedb` (data CSVs, build.rs,
  the checks needing the application kept in `zax-app/src/gamedb_checks.rs`); zax-app re-exports
  it as `crate::gamedb`.
- Step 4: the core's profile search (`profiles::find_titled`) takes the file name first, then
  the game database's profile names for the data CRC, compared with the profile file names (as
  the application). Test `tests/profile_tests.rs` with *Adventure Island (USA)* (issue #2).
- Step 7: `cheats = "true"` in `zaxnes_libretro.info` (the core already took RetroArch's cheat
  menu: Game Genie, PAR, raw RAM writes through zax-cheats).
- Step 2: VS. System coins and service as levels read each frame (run-ahead and netplay replay
  frames): keyboard 5, 6, 9 (MAME's and the application's keys), pad 1 L3 / R3 for the coins;
  `NesCore::vs_set_coin` / `vs_set_service`, test `the_cabinet_lines_follow_the_host`.
- Step 1: `.fds` / `.qd` (and `.unf` / `.unif`) accepted; a disk image packaged with
  `<system>/disksys.rom` (missing: an error in the log, the load refused); the frontend's disk
  menu through the extended disk control interface (the first one for an older frontend): one
  "image" a side, labels "Disk N side A/B", tray open / closed, the side going in reported while
  it does. `.info`: extensions, FDS database, firmware entry, disk_control. Test
  `the_disk_menu_turns_the_sides`; RetroArch loads a synthetic two-disk image (ext interface
  taken). Not checked with a real game: no `disksys.rom` on this machine.
- The scratch RetroArch config now turns the history off and keeps its playlists in the
  scratchpad: before, test runs were written into the owner's `content_history.lpl` (this
  session's two entries removed, older test entries left).
- Step 6: SET_MEMORY_MAPS (system RAM at $0000, the cartridge's whole work RAM at $6000, 8 KiB or
  the Disk System's 32 KiB, flagged save RAM when battery-backed) once the game is in its box,
  and SET_SUPPORT_ACHIEVEMENTS; `.info` memory_descriptors. `Cartridge::work_ram_mut` in zax-nes
  (a state is read into the same buffer, so the pointers stay good). RetroArch takes both
  (SMB1 log). A banked work RAM (MMC5) shows its first 8 KiB, as `FCEUmm` does.
- Step 5: options *Side by side 3D* (Off / Half / Full, three_d), its strength (0.25 to 3), and
  *Side by side Famicom 3D System* (Half by default, image page). 3D: each eye drawn into the
  core's target (`stereo_eye` = -/+ 0.035 x strength, the left first so its shadow map serves
  the right) and blitted into its half; the output twice as wide, Half SBS reports one eye's
  aspect, Full twice it; an eye at most 1920 wide. Zapper aimed through the eye it points at,
  crosshair in both. 2D: `StereoTracker` on OUT1 of `$4016`, each eye's picture kept, both
  side by side (or the left alone); not during the 120 Hz smoothing. Tests
  `a_famicom_3d_system_game_shows_its_two_eyes_side_by_side` (synthetic game flipping OUT1) and
  `side_by_side_gives_the_frontend_both_eyes`; RetroArch: SMB1 Full SBS 2560x720, two eyes.
- Step 3: HD packs in 2D (`src/hd_pack.rs`): option `zaxnes_hd_pack` (off), a folder with a
  `hires.txt` in `<system>/Zaxnes/hdpacks` named like the ROM (exact, then tags cut, then a
  single prefix; No-Intro names from the game database too), read on its own thread, composed
  by `zax_hdpacks` each 2D frame (not with the 120 Hz smoothing), the shown area cut from the HD
  picture; max height x4. A panic in the drawing turns the pack off and logs instead of
  aborting the frontend. **rayon left out of the core** (`zax-hdpacks` feature `rayon`, default
  on for the app): with it RetroArch crashed (C0000409 / segfaults, 3 of 3 runs, then 2 of 10),
  the global pool's threads outliving the library the frontend unloads; the core now shares a
  frame among threads joined before it returns (`zax_hdpacks::scoped`): 0 of 10. Tests
  `the_pack_named_like_the_rom_is_found`, `an_hd_pack_draws_the_picture_at_its_scale`
  (ZAXNES_HD_PACK = the PoC Castlevania pack); RetroArch: Castlevania 1024x960.
- Issue #2, no regression (2026-11-29, RetroArch scratch config, glcore): 3D at 4:3 and 240p
  (SMB1, 320x240, aspect 1.333, picture upright); 2D upright (Castlevania); profiles found by
  file name first (test); Zapper tests pass (port device, crosshair, aim in 3D). The issue's
  open profiles (Adventure Island, Lolo, Arkanoid) are found by CRC now.

## Left

Merge into `dev` (owner); the release's `.info` (display_version) and zips as usual. Not
checked by hand: a real FDS game (no `disksys.rom` here), a VS. System game's coin in RetroArch,
RetroAchievements signed in, Half SBS on a 3D television.
