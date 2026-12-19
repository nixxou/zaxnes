# LIBRETRO-PORTABLE: what the application does that the libretro core and the console mode miss

Owner request, 2026-12-19, before 0.7.0: the libretro core and the PortMaster build must not
lag behind the application. Every accessory but the Wii Remote's, R.O.B., the players' sights,
the stick aim (absolute and relative), and whatever else can be carried. Work on `dev`
(`wt-release`), one commit a step.

## Inventory (application against libretro core and console mode)

| Feature | Application | Libretro before | Console mode before |
|---|---|---|---|
| Zapper aimed with the pointer / a light gun | yes | yes (frontend light gun) | yes |
| Zapper aimed with a stick, absolute or relative | yes (`AimMode::StickAbsolute`, `StickRelative`, speed, dead zone) | no | yes |
| Players' sights (PNG files of `crosshairs/`) | yes | no (a drawn cross) | no picture choice |
| Bandai Hyper Shot buttons | yes | no | ? |
| Arkanoid paddle, SNES mouse, mats | yes | yes since `faa99c12` | no tab |
| Four players | yes | yes since `faa99c12` | ? |
| Konami Hyper Shot | yes | no | no tab |
| Pachinko, ABL Pinball | yes | ABL only | no tab |
| Party Tap, Exciting Boxing, Jissen Mahjong | yes | no | no tab |
| Oeka Kids tablet | yes | no | no |
| Famicom microphone | yes | no | ? |
| Turbo File, Battle Box (saved data) | yes | no | ? |
| Barcode Battler | yes (typed code, camera) | no | ? |
| Family BASIC keyboard, Data Recorder | yes | no | ? |
| Subor / PEC-586 / Bit-79 / UM6578 keyboards and mice | yes | no | ? |
| R.O.B. (Gyromite, Stack-Up) | yes (software raster beside the game) | no | ? |
| FNS keypad, City Patrolman | yes | yes | yes |
| Emulation settings `emu.mxm_fast`, `emu.everdrive`, `emu.rainbow_network` | yes | not offered | yes |

Left out on purpose: the Wii Remote and its accessories (desktop hardware), the camera reader.

## Steps

1. **L1 gun aim**: per port, the Zapper's aim from the frontend's light gun (as now), or the
   port's left stick, absolute or relative, with speed and dead zone options; trigger and
   off-screen shot on the pad. The Bandai Hyper Shot's buttons.
2. **L2 sights**: the PNG sights of `<system>/Zaxnes/crosshairs`, one chosen by option, drawn in
   2D and 3D.
3. **L3 expansion devices**: Konami Hyper Shot, pachinko, button boxes, Oeka Kids tablet,
   microphone, Turbo File and Battle Box kept in the save folder.
4. **L4 R.O.B.**: the robot's model and raster in a crate both use, its picture beside the
   game's in the core.
5. **L5 keyboards and computers**: the frontend's keyboard for the Famicom keyboards; their mice.
6. **L6 settings**: the emulation settings the core does not offer yet.
7. **H1 console mode**: the Controls screen's Accessories section with every tab the desktop
   has (paddle, mouse, mat, Konami Hyper Shot, boxes, pachinko, tablet, microphone), the sight
   picture.

## Progress

- L1 done (`fbfafe70`): options *Zapper aim, port 1 / 2* (light gun, pad 1 or 2 stick
  absolute or relative), *Zapper stick speed*, *Zapper stick dead zone*; `zax_ports::aim` holds
  the stick math the application uses too; the Bandai Hyper Shot plugged (`set_hyper_shot`).
- L2 done: `zax-libretro/src/sights.rs`, options *Zapper sight, port 1 / 2* (Cross or a PNG of
  `<system>/Zaxnes/crosshairs`, read when the options are first declared), alpha-blended in
  2D, opaque runs as scissored clears in 3D. Test with a generated PNG in `port_tests.rs`.
- L3 done: `zax-libretro/src/expansion.rs` (Konami Hyper Shot, pachinko, Party Tap, Exciting
  Boxing, Jissen Mahjong, Oeka Kids tablet, microphone), option *Expansion port accessories*;
  Turbo File and Battle Box in `<save folder>/<game>.turbofile|.battlebox`, written every 30 s
  when changed and at unload. Barcode Battler left out: its code is typed or read by a camera,
  neither of which a core option can carry.
- L4 done: crate `zax-rob-view` (the application's `rob/model.rs`, `rob/raster.rs`, the assets,
  and the imgui-free part of `rob/view.rs`: `RobotView::render` and `RobotView::hand`); the
  application keeps the imgui layer (`zax-app/src/rob/view.rs`: picture ids, the glove). The
  core: options *R.O.B.*, *R.O.B. room*, *R.O.B. arm left for right*; the robot's pad 2 bits
  before the frame, `end_frame` after; in 2D a 1236x720 picture (game x3, robot panel), the
  pointer as the hand and a drag turning the view. Checked on Gyromite (`G:/3DSen/rob-roms`):
  the title beside the robot, the robot moving on the game's flashes; 8.5 ms a frame with the
  room. Not drawn in 3D (Gyromite has a 3dSen profile): left, the robot works without its
  picture there.
- L5 done: `zax-ports/src/keys.rs` (the GLFW key codes without SDL) and `keyboards.rs` (moved
  from `zax-app/src/input/family_keyboard.rs`, with the host's choice of keyboard, tape player
  and mice as `devices_of` / `plug`); the application reads it through its SDL keyboard
  (layout-aware letters), the core through `RETROK_*` (`zax-libretro/src/keyboard.rs`). The
  computers' mice from the frontend's mouse. Not carried: tapes, floppies, BIOS files (the
  application's Systems window); no Family BASIC dump on disk to type on by eye, the tables'
  tests and a War Game (Family BASIC) image by CRC instead.
- L6 done: `emu.mxm_fast`, `emu.rainbow_network`, `emu.everdrive` among the core's console
  settings (`machine::SETTINGS`); the EverDrive's SD card `<system>/Zaxnes/systems/everdrive/sd`
  (no archive card: the frontend loads one file). Test: every option of the lot declared.
- H1 done: the console screen's Accessories section has the rows the desktop's tabs had and
  it lacked: the Zapper's sight picture, the Bandai Hyper Shot, the paddle's source, the Konami
  Hyper Shot plugged, and an *Other accessories* group (pachinko plugged and its lever, Oeka Kids
  tablet, microphone shake and voice, four players). Test in `handheld_controls_tests.rs`.
- Full suite (workspace, `--no-fail-fast`): green after two test fixes older than this lot,
  both from the NES20DB cartridge table: `mapper_rom_tests` (`6-MMC3_alt` is submapper 4, it
  passes as the cartridge and fails forced to revision B) and `ppu_golden_tests` (the C# goldens
  are taken without the table, 291/291).

## Second round (owner, 2026-12-19: "tu me gere les trucs manquant, les cassettes/disquettes/bios,
la gestion quand on les package en zip, barcode battler, rob")

- Checked in the owner's RetroArch 1.22.2 (glcore, core and config in `G:/tmp/ra-test`): Duck
  Hunt, Zapper on port 2 from the database, PNG sight on the pointer.
8. **L7 R.O.B. in 3D**: the robot's panel right of the 3D picture (a texture blitted into the
   frontend's framebuffer), the hand on the pointer as in 2D.
9. **L8 barcodes**: Datach and Barcode Battler; the built-in card lists and the player's own
   lists, the card picked in the options, swiped by a button.
10. **L9 systems**: BIOS, floppies and tapes in `<system>/Zaxnes/systems/<id>`, a floppy or a
   tape opened as the content, RetroArch's disk control to change media, archives with their
   media.
- Sights by player (owner, 2026-12-19): red for player one, blue for player two, the files
  `player1.png` / `player2.png` (`zax_ports::sights`, written into `crosshairs` when missing,
  so the picture changes with the file); no name is the player's colour, `cross` the built-in
  cross, in the application (Controls, console screen) and the core (option *Player colour*).
  A lone Zapper is player one's.
- L7 done: R.O.B.'s panel right of the 3D (`Core::rob_panel_3d`, `ffi::draw_rob_panel`: a
  texture read through a framebuffer and blitted), not with side by side. Checked on Gyromite in
  RetroArch 1.22.2 glcore with its 3D profile.
- L8 done: the card lists moved to `zax_gamedb::barcodes` (the application re-exports them as
  `barcode_codes`); option *Barcode card* declared for a game that reads barcodes (its known
  cards, then `<system>/Zaxnes/barcodes/<game>.tsv` or `<CRC>.tsv`), swiped when chosen and
  with pad 1's R3, the Barcode Battler II plugged for Barcode World as the application does. No
  camera reader (the frontend's camera interface is rarely offered).
- Buttons (owner, 2026-12-19, "pas de perte grave, on part la dessus"): one function a button,
  the game's accessory first (`ffi::camera_buttons_taken`: L2 for a Zapper on pad 1's stick and
  the Arkanoid paddle, L/R/X/Y for Exciting Boxing; the camera keeps the right stick). No hotkey:
  RetroArch keeps the Guide button. A lone Zapper reads player one's light gun (RetroArch gives
  port 2's gun the second mouse, which a one-mouse player lacks).
- L9 done: `zax_gamedb::systems` (the machines' table, re-exported by the application),
  `zax-libretro/src/archive.rs` (zip / 7z, read by the core: `block_extract`, and archives come
  as their path through `SET_CONTENT_INFO_OVERRIDE` because RetroArch 1.22 hands none over in
  memory to a core that blocks their extraction), `media.rs` (machine of a medium, start file,
  the disk menu `Shelf`: floppies written back, tapes played, *New recording*), Study Box. Checked
  in RetroArch 1.22.2: `FBASIC.ima` boots Subor F-BASIC on the SB-2000 rev1 BIOS; a zip of two
  floppies starts on the first, both in the disk menu. Not checked by hand: swapping in Disc
  Control, a tape (no Family BASIC dump on disk).
- Note: RetroArch wrote 5 history entries into the owner's `G:/LB/.../content_history.lpl` before
  the test config got its own playlists (kept for the owner to decide).
- Zapper in a profiled game's 2D (owner's Duck Hunt, 2026-12-19, "marche sur aucun hors du centre"):
  two bugs, in the core and in the application. (1) The aim built its view from the bare 3D camera,
  the renderer draws with `Scene::frame_view` (the head-on picture's view in 2D, the framed
  camera in 3D): the aim now takes `frame_view` (core `three_d.rs`; app `update_zapper`,
  `pixel_under`, `picture_point`). (2) The profile's Zapper offset (Duck Hunt's follows its ducks,
  frame by frame, for the raised sprites) was added in 2D too: none in 2D now. Found with a probe
  (`<system>/Zaxnes/debug-aim` makes the core append each shot to `aim.log`: pointer, pixel aimed,
  sprites) and the owner's screenshot. Also: the core's 3D never took the pixel shape option
  (`Scene::pixel_aspect`, which the application sets): set every frame now. Test
  `the_zapper_aims_at_the_pixel_drawn_whatever_the_pixel_shape` (each pixel placed as drawn is the
  pixel aimed at, 3D and 2D, the three shapes).
