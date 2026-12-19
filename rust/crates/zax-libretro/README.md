# Zaxnes libretro core

Zaxnes as a [libretro](https://www.libretro.com/) core, for RetroArch and the other libretro
frontends.

## What it does

- The NES core of Zaxnes (`zax-nes`): over 400 mappers, NTSC, PAL and Dendy.
- The **widescreen hacks** of the games that have one (Super Mario Bros. 3, Zelda II, Mega Man,
  Kirby's Adventure, Faxanadu...), with their options. Turning the widescreen on or off switches
  at once for the games whose hack pack carries its states both ways; for the others it applies
  at the next load.
- States, so the frontend's save states, rewind and run-ahead (in 3D too).
- The battery RAM (`.srm`), and **RetroAchievements**: the core declares its memory map (the
  console's 2 KiB at `$0000`, the cartridge's work RAM at `$6000`, battery or not, the Disk
  System's 32 KiB up to `$DFFF`) and that it supports achievements.
- Sound at 48 kHz, two NES pads, the Zapper, the accessories of port 2 and four players. Each
  port's device is chosen in the frontend
  (RetroArch: Quick Menu > Controls > Port N Controls > Device Type): **Auto** (the default),
  **NES pad**, **Zapper**, **Arkanoid paddle**, **SNES mouse**, **Power Pad / Family
  Trainer**, **Nothing**. Auto follows the game: a VS. System cabinet's two
  sticks, then the game database (Duck Hunt and the other Zapper games get their Zapper on
  port 2, Chiller two, Arkanoid its paddle, World Class Track Meet the Power Pad), then what a
  3dSen profile asks, then two pads. An accessory is played on port 2, in the model the game
  database names (the NES or the Famicom paddle, the Power Pad or the Family Trainer):
  - the paddle's knob turns with port 2's mouse, or pad 1's (or port 2's) left stick and L2 /
    R2; its button is the mouse's left button or port 2's A or B;
  - the Super NES mouse is port 2's mouse, its two buttons;
  - the mat's twelve buttons are port 2's RetroPad: B, A, Y, X, L, R, Left, Right, Up, Down,
    Select, Start for buttons 1 to 12 (button 1 at the top left of side B, row after row).
  The Famicom accessories of the expansion port, for the games the game database names them
  for (option *Expansion port accessories*, on):
  - the Konami Hyper Shot (Hyper Olympic, Hyper Sports): Run and Jump are the B and A of
    pads 1 and 2;
  - the pachinko controller: pad 1's R2, as deep as it is pressed;
  - the Party Tap: the keys 1 to 6, or pad 2's B, A, Y, X, L, R;
  - Exciting Boxing: pad 1's L, Right, Left, R (hooks and moves), Y, B, A, X (jabs, body,
    straight);
  - Jissen Mahjong: the keys A to N (tiles), right Shift (Select), Enter (Start), 1 to 5 (the
    calls);
  - the Oeka Kids tablet: the frontend's pointer (its mouse or a touch screen) is the pen;
  - the Turbo File and the Battle Box: their content is kept in the save folder,
    `<game>.turbofile` and `<game>.battlebox`, as the application names them;
  - the microphone of the Famicom's second pad, for every game: pad 2's L3 (pad 1's for a
    game without a coin slot).
  **R.O.B.** (option *R.O.B.*, on) stands in front of the screen for Gyromite and Stack-Up, as
  in the application: it sees the screen's flashes and its trays press pad 2's A and B. In 2D
  the picture shows the game on the left, three times its size, and the robot in its room on
  the right (option *R.O.B. room*: off, a plain floor, lighter to draw; *R.O.B. arm left for
  right*). The frontend's pointer (mouse or touch) is your hand over the robot: click a fallen
  gyro or block, then the place to put it; drag to turn the view. In 3D the robot's panel is
  on the right of the 3D picture, the same way (not with the side by side picture).
  The **keyboards** of the Famicom and its computers (Family BASIC, Subor, Dongda PEC-586,
  Bit-79, the UM6578's and the Doctor PC Jr.'s PS/2 keyboards, the Yuxing computers') are the
  frontend's keyboard, laid out as in the application (a letter is the letter the key prints,
  the other keys by their place); in RetroArch turn the **Game Focus** on (Scroll Lock) so that
  the keys reach the game. The computers' mice (Subor's, the BBK's and the UM6578's PS/2) are
  the frontend's mouse. The **machines' media** follow the application's `systems` tree under
  `<system folder>/Zaxnes/systems/<id>/bios|tapes|floppies` (created empty): a floppy image
  (`.ima`, `.img`, `.ddi`) or a tape (`.tape`) opened as the content starts its machine from
  the BIOS of its `bios` folder (the SB-2000, Yuxing, SB-97, BBK, Doctor PC Jr.; for a tape the
  Family BASIC or PEC-586 cartridge, or the Bit-79's BIOS), then Quick Menu > Disc Control lists
  the machine's media: the content, an archive's, the folder's. A floppy goes in the drive at
  once and is written back when the machine wrote to it (out of an archive, to a copy in the
  machine's `floppies` folder, which wins next time). A tape waits for `LOAD`, then Insert Disc
  plays it; the last entry, *New recording*, records a tape written to the machine's `tapes`
  folder when ejected. A `.zip` or `.7z` brings its game, or its first floppy or tape, with the
  other media inside it; Study Box tapes (`.studybox`) need `StudyBox.bin`.
  The option *Four players* plugs the adapter for players three and four, whose pads are ports
  3 and 4: Auto for the games the game database names one for (the Four Score, the Famicom's
  adapter), On for every game, Off never. The Zapper is the
  frontend's light gun of that port (its mouse, a gun, a touch screen, as the frontend maps
  them): where it points on the picture, its trigger, and its reload button as a shot off the
  screen. Or, with the options *Zapper aim, port 1 / port 2*, the left stick of pad 1 or pad 2,
  **absolute** (the stick's place is the aim, the middle at rest) or **relative** (the stick
  moves a sight that stays where it is left; *Zapper stick speed*), with a *dead zone*; R2 is
  then the trigger and L2 the shot off the screen, as in the application. The Bandai Hyper
  Shot of the games made for it (its Zapper on port 2) takes its buttons from pad 1.
  The crosshair (option *Zapper crosshair*) is, for each port (*Zapper sight, port 1 / port
  2*), the player's colour (red for player one, blue for player two: the files `player1.png`
  and `player2.png`, written there once, which you can change; a lone Zapper is player one's),
  the built-in cross, or one of your PNG pictures of `<RetroArch system folder>/Zaxnes/crosshairs`, as
  the application's `crosshairs` folder (up to 64 files, 512 pixels a side), drawn the size it
  has on a screen 720 lines high, in 2D and in 3D. Key mapping and hotkeys are the frontend's.
  The **barcode readers** (the Datach's, Barcode World's Barcode Battler II) take the card of
  the option *Barcode card*, swiped as soon as it is chosen, again with pad 1's R3: the game's
  known cards, then yours in `<system folder>/Zaxnes/barcodes/<game file name>.tsv` (or the
  game's CRC, `1A2B3C4D.tsv`), one card a line: its code, a tab, its name.
- **Famicom Disk System** images (`.fds`, `.qd`), with the BIOS `disksys.rom` (8 KiB, which you
  supply) in the RetroArch system folder, or in `<system folder>/Zaxnes/systems/fds/bios` as the
  desktop program arranges it, or in the same `.zip` / `.7z` as the image (which then wins; the
  same goes for `StudyBox.bin` with a Study Box tape, the kanji ROM `LH5323M1.bin` with a Famicom
  Network System cartridge, and a computer's BIOS with its floppies or tapes). The frontend's disk
  menu (Quick Menu > Disc Control)
  opens the drive and turns the disk over: each side of a disk is one "disc", labelled
  "Disk 1 side A" and so on; the drive also changes sides by itself when a game asks for one.
- **VS. System** games: the cabinet's DIP switches are core options; the coins and the service
  button are the keyboard's **5**, **6** and **9** (MAME's keys, and the application's), and
  pad 1's L3 / R3 for the coins.
- The frontend's cheats (Game Genie, Pro Action Replay, RAM writes).
- **HD packs** (Mesen's `hires.txt` packs) in 2D, with the option *HD pack* (2D picture page):
  the pack is a folder in `<RetroArch system folder>/Zaxnes/hdpacks`, named like the ROM (its
  tags may be left out; the No-Intro names the game database knows for the ROM count too). The
  picture grows by the pack's scale (up to 4). Not during the 120 Hz smooth scrolling.
- The **120 Hz smooth scrolling** of the application, for a display at 120 Hz (below).

## 3D

A game with a 3D profile plays **in 3D**, drawn with the frontend's OpenGL (a 3.3 core context;
in RetroArch the `glcore` or `gl` video driver): the conversion engine, the profile's Lua scripts
and the renderer of the application. The profiles are looked for in this order:

- the ones the core carries: the profiles made for Zaxnes
  (`rust/profiles/`: Faxanadu, Metal Force). The core ships no
  game: FlappyZaxNes, its profile included, stays with the application;
- the `.3dn` files of `<RetroArch system folder>/Zaxnes/profiles` (your profiles, imported from
  3dSen by the Zaxnes application for instance).

The folder `<RetroArch system folder>/Zaxnes/import` imports by itself, when a game loads: put
there 3dSen's `defaultprofiles_assets_all_*.bundle`, a `.zip` or `.7z` holding it (or a whole
3dSen folder), or `.3dn`/`.3dh` profiles. Their profiles go to `Zaxnes/profiles`, and each file
gets a `.done` beside it so that it is imported once (its `README.txt` says the same).

A profile suits a ROM whose file name is its title, or starts with it, as in the application's
ROM list. When none does, the core asks the application's game database: from the ROM's data
(its CRC, whatever the file is called) it knows which 3dSen profiles go with the game, and takes
the one of those names in the profile folder (*Adventure Island (USA)* finds
`Hudson s Adventure Island (U).3dn`). A profile that suits the file name always wins. A game without one plays in 2D, as does every game with the renderer option on "2D
only".

| RetroPad (pad 1) | 3D, at the places of the application |
|---|---|
| Right stick | turn and tilt the camera |
| L / R | the camera farther / nearer |
| Y (west) | the 2D picture / the 3D; held, the 2D seen head on |
| X (north) | the default view, where the profile puts the camera |
| L2 | held, keeps the camera's angle and distance; pressed, puts them back |

The keyboard steers the camera too (but in a game typed on): the keypad's 4 / 6 turn it, 8 / 2
tilt it, 5 gives the default view; + and - (the keypad's or the main keyboard's: RetroArch's
default hotkeys give the keypad's to the volume) bring it nearer and farther.

One function a button: a game's accessory keeps the buttons of pad 1 it reads and the camera
leaves them, the right stick still turning it. L2 goes to a Zapper aimed with pad 1's stick and
to the Arkanoid paddle; L, R, X and Y to the Exciting Boxing controller.

In 2D seen head on the right stick pulls the picture, which gives way to the camera past a
limit, as in the application. The settings a profile's scripts change while playing (the light,
the field of view, the sky...) reach the picture at the next frame.

What the scripts raise through `NotiCenter` shows on the frontend's screen.

**Side by side** (as the application's): the option *Side by side 3D* draws the 3D for two
eyes next to each other, for a 3D television (Half SBS: the picture keeps one eye's shape and the
television squeezes each eye into half the screen) or video glasses and headsets (Full SBS: twice
as wide, each eye at full size). *Side by side 3D strength* sets how far apart the eyes are (1 is
about 2 degrees each side). The Zapper aims through the eye it points at, its crosshair in both.

*Side by side Famicom 3D System* (2D picture page, Half SBS by default): once a Famicom 3D System
game's own 3D mode is on, it draws one picture for each eye in turn; the core shows the two side
by side, as the shutter glasses did, or the left one alone (Off), without the flicker.

In 3D a state carries the machine and the scripts' 64 `PData` values, as the application's
rollback does. The editor mode is the application's only.

## 120 Hz smooth scrolling

With the option on and the game in 2D, the core runs at twice the game's frame rate (120.2 Hz
for NTSC): between two frames it shows the playfield half way along the camera's motion, the
sprites that move with the camera left where they are. The motion is the camera the game's hack
reports (Kirby's Adventure, its hack option "Smooth scrolling (from game RAM)"), or for any game
the scroll of a frame run ahead (the second option). The picture is four times as wide, so that
it slides by quarters of a pixel; its shape stays the game's.

It needs a display at 120 Hz with RetroArch's refresh rate set to it: at 60 Hz the game would run
at half speed. Leave RetroArch's own run-ahead off; the core keeps its pace with it, but its
frame run ahead already takes the latency.

## Core options

| Option | Choices |
|---|---|
| Widescreen (games with a widescreen hack) | enabled, disabled |
| Widescreen ratio | 16:9, 16:10, 3:2, 21:9 |
| Widescreen advanced mode | enabled, disabled |
| Widescreen extra margin | 0% to 300%: the margins and the height that much larger, so that the 3D objects at the edges are whole |
| Widescreen strict edges (3D) | disabled, enabled |
| Widescreen on other versions of a game (restart) | disabled, enabled: the hack of another version of the game, forced |
| Smooth scrolling 120 Hz | disabled, enabled |
| Smooth scrolling of every game | enabled, disabled: a frame run ahead gives the motion |
| Region | Auto, NTSC, PAL, Dendy |
| Sprite limit | 8 per line, Removed, Smart |
| Four players | Auto, Off, On: the adapter for players three and four (ports 3 and 4) |
| MXM acceleration, Rainbow board network, EverDrive N8 Pro | the application's Emulation settings; the EverDrive's SD card is `<system folder>/Zaxnes/systems/everdrive/sd` |
| MXM flicker fix | enabled, disabled: the last two frames of Former Dawn, Hover Boots and the other games of Something Nerdy's MXM boards mixed, as a CRT showed their two alternating pictures |
| Palette | the eleven palettes of the application |
| Overscan top, bottom, left, right | 0 to 32 pixels left out; left and right without widescreen only |
| Hack: ... | the options of the game's hack, when it has some |
| Renderer (restart) | 3D for games with a profile, 2D only |
| 3D resolution (restart) | 1280x720, 1920x1080, 2560x1440, 3840x2160, 960x540 |
| 3D anti-aliasing | MSAA 4x, Off, MSAA 8x, SMAA |
| 3D shadows | enabled, disabled |
| 3D visual style | Classic, Enhanced |
| 3D reflections (Enhanced style) | disabled, enabled |
| 3D sky | Default, Colour, Gradient, Fantasy |
| 3D optimised Lua (restart) | disabled, enabled: the application's faster Lua paths, `unsafe` code |

The 3D options apply at once; they are the application's settings, so a profile or its scripts
may still change them.

The picture has square pixels, like the application's 2D picture: keep RetroArch's aspect ratio
on "Core provided" so that the widescreen keeps its shape.

## Building

```
cd rust/crates/zax-libretro
make
```

`make` runs `cargo build --profile libretro -p zax-libretro` in the workspace and copies the
result as `zaxnes_libretro.dll`, `.so` or `.dylib`. The `libretro` profile is the release one
(it once kept `zax-engine3d` at opt-level 2: rustc 1.99.1 crashed generating that crate's machine
code at 3, until `space_bend.rs`'s `compose` was kept out of line). `zaxnes_libretro.info` is the
core's information file for the frontends.

## Code

`src/core.rs` (the game in play), `src/options.rs` (the core options), `src/profiles.rs` (the
profile of a game) and `src/three_d.rs` (the 3D, put together as the harness's headless runner
does) are safe Rust, as are `src/scene_settings.rs`, `src/head_on_pull.rs` and
`src/overscan.rs`, copies of the application's code (keep them the same). `src/ffi.rs`,
the C interface of `libretro.h`, is the only `unsafe` code of the crate.

Tests: `cargo test -p zax-libretro --profile libretro`. They play the FlappyZaxNes demo, and with
`ZAXNES_LIBRETRO_ROMS` (folders separated like `PATH`) Kirby's Adventure and The Legend of Zelda;
`ZAXNES_LIBRETRO_SHOTS` names a folder for their pictures. The 3D tests draw into an offscreen
OpenGL context (`zax-render`'s `offscreen` feature) and skip without one.
