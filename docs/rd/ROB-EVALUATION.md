# R.O.B. in Zaxnes — evaluation (rd/rob, 2026-12-08)

Question from the owner: starting from Robert (github.com/Aluminite/Robert) and its Godot
version, can Zaxnes show a virtual 3D R.O.B. that works like the real one? In "R.O.B. mode" the
game picture would sit on the left instead of the centre, the robot on the right.

Owner constraint (2026-12-08): timing, signal recognition and the rest must be consistent with
the real accessory. The goal is not to make the R.O.B. experience nicer than it was.

Verdict: feasible. The signal side is verified on our core (below). The simulation logic exists
in Robert under a compatible licence. The real work is a mesh pass in the renderer, and
checking Robert's timings against a real unit, since they are the author's own figures.

## 1. What is verified here

`rust/crates/zax-nes/examples/rob_probe.rs` runs a ROM with scripted pad 1 presses and prints
the background palette, PPUMASK, PPUCTRL and a digest of both nametables whenever they change.
Run on `Gyromite ~ Gyro [World][!].nes` (hackset, not in the repo):

| Fact | Evidence |
|---|---|
| Menu: Start on the title, then Select moves through TEST / DIRECT / games, Start confirms | probe, frames 120 to 250 |
| The flash is a palette write: all 15 background entries and the backdrop become one colour for the frame; nametables, PPUCTRL and PPUMASK do not change | DIRECT, frames 302 to 314 |
| A command is 13 frames, one bit per frame, light = 1: `0 0 0 1 0 1 w 1 x 1 y 1 z` | Up in DIRECT gave `0001010111011`, so wxyz = 0101 = 5 |
| Command colour is $2A (light green) against $0F (black) | same run |
| TEST alternates $19 (dark green) and $0F every frame, without end | TEST, frames 224 onwards |
| One command per press: Up held 200 frames sent one command | DIRECT, frames 300 to 520 |
| The normal palette is back on the frame after the 13th bit | frame 315 |

The 13-bit pattern and the 4-bit command it carries are exactly what Robert's Mesen script
decodes (mask `0x1FAA`, pattern `0x2AA`), and code 5 is "up two" in its table. So Robert's
command table applies to our core as it stands:

| Code | Command | Code | Command |
|---|---|---|---|
| 0 | blink LED (TEST) | 8 | right |
| 1 | reset | 9 | LED on |
| 2 | down one | 10 | open arms |
| 4 | left | 12 | up one |
| 5 | up two | 13 | down two |
| 6 | close arms | others | invalid |

Not verified: Stack-Up (same protocol expected), whether the sprite palette is also flashed,
every command code other than 5 and 0, the PAL case.

## 2. What Robert is

- Licence GPL-3.0, like Zaxnes: its code may be ported and its assets shipped, with the notice
  and the author credited. Its README says everything in the repository is the author's own work.
- `Robert-Godot/RobotLogic/` (C#, about 900 lines): `Robot.cs` (height 0 to 5, rotation -2 to 2,
  arms 0 to 1, LED, one action at a time), `GyromiteRobot.cs` (two gyros, spinner, two trays that
  press A and B of pad 2, toppling), `StackUpRobot.cs` (five blocks on five columns, held stack,
  toppling). The same logic exists as a console program (`Robert-CLI`).
- `Robert-Godot/RobotVisual.cs`: turns a state into transforms. 60 degrees per rotation step,
  1.4 cm per height step, arms 10 degrees each, gyro spin 50 turns per second at full speed.
- `assets/*.blend` (robot, gyro, gyro holder, block, block holder) and three textures.
  `RobotScene.tscn` is 230 KB and holds the assembled scene.
- `mesen/robert-mesen.lua`: samples 16 pixels each frame, luma threshold 80, sends the 4-bit
  command over TCP, receives A/B presses for pad 2.

## 3. Where Robert departs from a real R.O.B.

Given the owner constraint, each of these needs a decision or a check before it is copied.

1. Time is wall-clock (`Stopwatch`) with a speed setting from 0.2 to 5. In Zaxnes the robot must
   advance on emulated frames: it then pauses, rewinds, fast-forwards and replays with the game.
   No speed setting.
2. Durations are the author's own: 1.75 s per height step, 2.0 s per rotation step, 2.5 s to open
   or close, gyro spin-up 23 s, gyro spin life 315 s. No source is given. They have to be checked
   against footage or a real unit before we call the result faithful. This is the main open point.
3. One stated inaccuracy: in Gyromite mode the arms refuse to go below the gyro's top, "better
   for the player experience". The real robot would go down and hit it. To be undone, which
   needs the real outcome defined (topple, or blocked motor).
4. Collisions are rules on integer cells, applied at the start or end of a move. A toppled gyro
   or block vanishes and comes back through a menu click. On the real toy the player puts it
   back by hand, so a "hand" action is legitimate, but the fall itself is not simulated.
5. Recognition is a brightness threshold on the emulated picture at the end of the frame. The
   real sensor is a photodiode behind a lens aimed at a CRT; distance, brightness and aim made it
   miss commands. Robert never misses. Reading the picture (not RAM, not the palette registers)
   is the honest equivalent; simulating misreads would be invention unless we have data.
6. A command sent while the robot moves is dropped. Plausible for the real unit, not verified.
7. No sound. The real robot's motors and spinner are loud; no recordings exist in Robert.

## 4. How it would fit in Zaxnes

- Sensor and decoder in `zax-nes`, as an accessory beside the Zapper. The Zapper already reads
  light from the frame's tile records (`ppu/tiles.rs`, `sees_light_at`); the sensor would average
  the same information over its field of view once per frame and shift one bit into a 13-bit
  register.
- Simulation: a Rust port of the three logic classes, ticked once per emulated frame, its state
  inside the savestate so that rewind, run-ahead and movies stay deterministic.
- Feedback: OR the two tray buttons into bits 8 and 9 of the input word (pad 2 A and B). A real
  second pad keeps working, as on the console.
- Layout: `zax-app/src/picture_scaling.rs::frame` centres the picture and already returns an
  offset; R.O.B. mode shifts it left and gives the freed area to the robot.
- Rendering: `zax-render` draws tile meshes only and no mesh loader is in the workspace. Needed:
  a small pass for about ten rigid textured parts with one transform each, a fixed camera with
  orbit, simple lighting. Assets converted offline from the `.blend` files into a baked format.
  Blender is not installed on this machine; whether the `.tscn` holds the meshes in a readable
  form is not checked.
- Interface: on by game identity (the two ROMs), an entry in the Contrôles window, clicks on the
  robot view to put a fallen gyro or block back.

## 5. Steps and size

| Step | Content | Size |
|---|---|---|
| R1 | sensor, decoder, command table, tests on both ROMs | small |
| R2 | port of the simulation, per-frame tick, savestate, pad 2 feedback, a headless Gyromite test | medium |
| R3 | left-aligned picture, mesh pass, converted assets | large, the bulk of the lot |
| R4 | Contrôles entry, hand action, strings | small |
| R5 | timing and collision calibration against a real unit or footage | open-ended, depends on sources |

R1 and R2 can be judged without any picture. R3 is where the risk of cost sits. R5 decides
whether the result may be called faithful; without it the robot is "Robert's timings".

## 6. Owner decisions (2026-12-08)

1. No real timings are available. Robert's durations stay, marked as unverified, until footage or
   a unit says otherwise.
2. The hand: a mouse pointer in the shape of a hand in the robot view, used to put fallen gyros
   and blocks back.
3. Desktop first, but nothing in the design may restrict it to the desktop.
4. Robert's models to begin with. The owner finds them ugly: the look is to be reworked
   considerably later, so the asset path must make replacing them easy.

## 7. State of the branch

Done (R1, R2), in `rust/crates/zax-nes/src/rob/`:

- `mod.rs`: `luma` and `brightness` (the sensor: mean composite luma of 16 points of the drawn
  picture, through `Ppu2C02::compose_recorded_color`), `Decoder` (the 13-frame message and the
  TEST alternation), `Command`, and `Rob`, which the host drives with two calls per frame:
  `end_frame(ppu, seconds)` after the frame, `pad_two_bits()` ORed into the next input word.
  The machine itself is untouched, so a game without the robot pays nothing.
- `robot.rs`: the body, the gyros and the blocks, ported from Robert. Three deliberate
  differences are listed at the top of the file (emulated time; a toppled gyro no longer freezes
  the other one's spin; a refused "down two" can no longer move the arms up).
- 13 unit tests, and `tests/rob_rom_tests.rs` on the real Gyromite (`ZAXNES_ROB_ROMS`): the six
  buttons of the DIRECT screen reach the robot through the picture.

| DIRECT button | Command |
|---|---|
| Up / Down | up two / down two |
| Left / Right | left / right |
| A / B | open arms / close arms |

Not done: the robot's state in savestates, rewind and run-ahead; any host wiring; any picture.

Assets: `RobotScene.tscn` holds all the meshes as Godot 4 `ArrayMesh` surfaces (22 surfaces,
8 to 1024 vertices each, 16-bit indices, some with compressed attributes) and the node tree with
its transforms. A converter can read them without Blender. The three textures are PNG files.

Next (R3): the converter and a baked asset format, the mesh pass in `zax-render`, the picture on
the left. Then R4 (Contrôles entry, hand pointer) and the savestate side.

## 8. Playable (2026-12-08, R3)

Gyromite and Stack-Up are recognised by their data CRC (or their file name) when they load. The
game then keeps the left of the window (a 4:3 picture, at most 62 % of the width) and the robot is
drawn on the right: Robert's model (`assets/rob/`, converted by `rust/tools/rob/convert_robert.py`)
posed from the simulation, projected on the CPU and drawn as textured triangles in the
interface's draw list, far ones first. It looks the same with GL and wgpu and on every platform.

- Right drag turns around the robot, the wheel comes closer.
- Over the robot the mouse pointer is a white glove: a click on a fallen gyro or block picks it
  up, a click on a stand or a column puts it there, a click elsewhere drops it again.
- The sensor reads every published frame (tile records and palette, so every engine works); the
  trays are ORed into pad 2; run-ahead is held at 0 while the robot is there.
- Savestates, rewind and resets leave the robot where it is, as with the real accessory.

Checked in the app (GAME A, a movie of Start + command presses): each command starts on the frame
after its message and lasts Robert's durations (210 frames for two heights, 120 per column, 127
to close on a gyro). The ROM test carries the gyro of column 3 onto the B tray and the game
reacts to pad 2's B.

Known gaps: Stack-Up on the real ROM is not tested yet; no sound; the look is Robert's (owner:
to be reworked later); the robot's state is not in savestates; the drawing is a painter's sort,
so a crossing of two parts can show wrong for a frame.

## 9. Our own robot body (2026-12-08)

The robot's body (base and head, spine, shoulders, arms) is now generated by
`rust/tools/rob/build_robot.py`, from primitives, drawn after photographs of the real robot and a
Sketchfab model that was only looked at (not downloadable, no licence; nothing taken from it).
The script keeps every node and pivot of Robert's scene and its accessories, so the robot moves
exactly as before. Rebuild:

    python rust/tools/rob/convert_robert.py RobotScene.tscn <folder of its PNGs> <tmp>
    python rust/tools/rob/build_robot.py <tmp>/robot.json rust/crates/zax-rob-view/assets/robot.json

**Side-by-side check (owner rule: every change of the model):** set `ZAXNES_ROB_COMPARE` to another
`robot.json` (for instance the one `convert_robert.py` writes) and the robot view is split, that
model on the left and the embedded one on the right, both posed from the same simulation. The
captures of the check were taken at the frames of a GAME A movie: rest, column 3 down onto a gyro,
gripped, carried to the B tray; and Stack-Up at rest.

The scene must fit one draw list of the interface (65 536 vertices with the GL renderer):
`each_scene_fits_in_one_draw_list` checks it (about 26 000 for Gyromite, 36 000 for Stack-Up).
The spine is not drawn where the shoulders enclose it (the far-first order would show it through).

## 10. Render loop (2026-12-08)

Owner request: refine the look through a loop between an agent that refines and one that judges
(conformity to the pose reference and render problems), on the captures of
`rust/tools/rob/capture_compare.sh`. Three rounds, accepted at round 2 (commits 4bd0c824,
abf47c04):

- The robot is rasterised in safe Rust with a depth buffer (`src/rob/raster.rs`: clipping,
  perspective-correct texture coordinates, 2x2 supersampling, up to four threads), then shown as
  one picture: no part shows through another, no draw list limit. About 3 ms a frame for a
  1280x720 window.
- Body: ribbed spine, twin-bar arms with black claws closing on the held gyro, visor with two
  rimmed lenses inside the head, warm beige body, no label.

Left (taste only, per the judge): the visor grille is busy, the head reads a little small; the
arm linkage does not articulate. The accessories are still Robert's.

## 11. An accessory among the others (2026-12-08)

Owner request: `rd/rob` merged into the accessories' branch (`feat/wiimote`), the robot made an
accessory of its own with its options in its page.

- Game database: the NES 2.0 Default Expansion Device `$1F` (R.O.B. gyro set) and `$2E` (block
  set) are `zax_gamedb::Expansion::RobGyro` and `RobBlock` (one image each in the 2021-12-25
  build: Gyromite and Stack-Up). `crate::rob::set_for` (data CRC, then the file's name) is kept
  for a dump the database does not hold.
- The robot is in no port: the two controllers stay. `zax_ports::rob(general, inputs)` says
  whether it stands there and with which set (`RobSet::Gyro`, `Blocks`): the player's choice
  for the game first (`GamePorts.rob`, `rob` in `games.json`: `off`, `gyro`, `blocks`), else
  the database while the general setting `video.rob` is on.
- The host (`game_rob`, `set_game_rob`, `follow_game_rob`) puts the robot in the session or
  takes it away (`GameSession::set_rob`); a robot whose set does not change stays as it stands.
- Controls > Accessories > R.O.B.: the general switch, what the game in play has, then the
  room's options (`video.rob_*`), which left the desktop's video options. Controls > This game:
  a R.O.B. line (Auto with what it gives, not there, gyro set, block set), part of "back to
  automatic for this game".

The console interface keeps the robot's options in its 2D picture page, with the new switch;
it has no per-game line yet. A robot forced on a game not made for it reads that game's
picture all the same: it moves when the picture happens to hold a valid message.

## 12. The robot in the savestates, and the extensions' section (2026-12-08)

Owner request: a savestate keeps the robot's state, through an extension of the savestate
format that other extensions can use for data of their own.

- The state file (`persistence/save_state_file.rs`) has an eighth, optional section: a JSON
  object with one member per extension (`extensions_bytes`, `read_extensions`). A reader
  ignores the members it does not know; a file without the section loads as before; older
  builds refuse a file that has it (their reader stops at seven sections).
- The robot's member is `rob`: `{"version": 1, "set": "gyro" | "blocks", "state": [numbers]}`,
  the numbers being `zax_nes::rob::Rob::save` (sensor's frames, last command, action, height,
  rotation, arms, LED, then the gyros or the blocks). Loading puts the robot back when its set
  is the state's; otherwise it stays as it stands, with a line in the log.
- Not covered: the rewind, the rollback and the movies' checkpoints keep core snapshots, not
  state files, so the robot still stays where it is across those.
