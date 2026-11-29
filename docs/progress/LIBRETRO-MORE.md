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
