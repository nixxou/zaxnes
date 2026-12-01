# Lot CONTROLLER: controls window, pad types, Zapper accessory, hotkeys (owner request, 2026-11-29)

Branch `feat/controller`, worktree `G:/3DSen/wt-controller`. Owner-approved design: the mockup
"Zaxnes – fenêtre Contrôleurs (maquette)", page "Version 2" (screens 0 to 7). This file is the
reference: every decision below comes from the owner's review of that mockup. Accessories stop
at the Zapper for this lot.

## Build and test environment

- `CARGO_TARGET_DIR=G:/3DSen/tgt-controller`, `TMP`/`TEMP=G:/3DSen/tgt-controller/tmp`,
  `CARGO_INCREMENTAL=0`, `cargo ... --offline -j 4`.
- zax-app and zax-platform need `--features bundled`; zax-app needs the demo files in
  `rust/crates/zax-app/demo` (already copied, never committed).
- Tests: `cargo test --offline -j 4 -p zax-app -p zax-settings -p zax-render -p zax-platform
  -p zax-libretro --features zax-app/bundled,zax-platform/bundled --no-fail-fast`, then grep the
  output for `error`, `FAILED`, `panicked` (a broken build can look green otherwise).
- Clippy: `cargo clippy --offline -j 4 -p zax-app --features bundled --all-targets`; no new
  warning in files the lot touches.
- Commits: `git -c user.name=nixxou -c user.email=nixx@nixx.com commit`, no Co-Authored-By, no
  personal data, no user-name paths. Commit after every working step. Never merge, push or touch
  `dev`.
- Safe Rust; `unsafe` only at the platform/FFI boundary (RawInput, libretro FFI).
- Never write French accents through PowerShell 5.1; use Python files (UTF-8) or the editor.

## Already done (before this plan)

- `893d2995` zax-platform `input/raw_mouse.rs`: RawInput mice and guns, each on its own.
- `5fad9c75` Zapper aim modes (system pointer, RawInput device, stick absolute, stick relative),
  settings `input.zapper_*`, `input/zapper_aim.rs`, options section "Light gun". This lot
  replaces that settings model (migrate the values).

## The model the owner chose

1. **Pads are configured per pad type**, not per pad: Xbox/XInput, PlayStation, Nintendo
   (Switch Pro, 8BitDo), generic (SDL mapping), unmapped (raw indices), handheld console,
   keyboard. A new pad gets its type's bindings. A precise pad may hold exceptions on top
   ("Réglages pour : tous les pads de ce type / ce pad seulement").
   - Face buttons per type: by position (NES A right, NES B bottom; today's desktop default) or
     by label.
   - Option per type: the left stick also plays the d-pad (default on; switched off for a pad
     whose left stick aims a Zapper).
   - The NES buttons table only lists the 8 NES buttons; the other pad controls are shortcuts.
2. **Players**: J1 and J2 (the core has two ports; J3/J4 for a Four Score stay out of this lot).
   Each player is Auto (priority list of pad types: first connected pad of the highest type takes
   J1, next J2) or pinned to a precise pad, or nobody. "The keyboard also plays J1" (default on).
   "Pause when a player's pad is unplugged" (default on). A detected-devices list (pads,
   keyboard, RawInput mice/guns) with each device's current role and a Test button.
3. **This game (port assignment)**: console (Auto/NES/Famicom/VS), port 1, port 2: Controller,
   Zapper, Nothing (Famicom extension and other accessories later). Auto order, strongest
   first: the player's choice for this game (persisted per game, by data CRC) > VS cabinet wiring
   > game database (NES 2.0 expansion device: Zapper on port 2, two Zappers) > 3dSen profile
   (`SetInputType`, read only) > console default (controllers). Each slot shows where its value
   comes from; "Pourquoi ce choix" lists the five sources; "Rétablir l'auto pour ce jeu".
   Four Score disabled while a Zapper is plugged.
4. **Accessories, action by action**: Zapper (port 2) and second Zapper (port 1), each with:
   - Aim mode: joystick absolute (its position is the aim), joystick relative (it moves a
     sight), RawInput gun or mouse, system pointer.
   - Joystick modes: a precise pad or "player 1's pad", horizontal axis and vertical axis chosen
     explicitly by axis number ("Axe 0 · stick gauche X", triggers included), invert per axis,
     a Detect button (push right, then down), live stick view with the dead zone, dead-zone
     slider, sight speed (relative only).
   - Aim zone (joystick and relative mouse): game picture visible part without the cut
     overscan (default) / whole game picture 256×240 / whole window. "Game picture" maps the
     stick straight to an NES pixel (no camera ray), so the full stick travel always covers the
     picture whatever the 3D camera, zoom or widescreen.
   - Absolute RawInput gun: zone is always the screen, with a 4-corner calibration.
   - Actions (trigger, shot off the screen): each has up to two triggers, each trigger = a device
     (the player's pad, a precise pad, any keyboard, a precise RawInput device, the system mouse)
     + a control.
   - Fullscreen test screen: game picture framed, cut overscan hatched, 4 corner marks, sight,
     green dot per shot, bottom strip (trigger/offscreen state, stick values, NES pixel aimed);
     Escape or View+Menu leaves.
   - Step 2 (not this lot): recoil, Hook Of The Reaper output; show the greyed block only.
5. **Shortcuts (hotkeys)**: one page, keyboard column and pad column, grouped (Game, Speed and
   time, 3D camera, States, Window and app, VS cabinet), search box. Real current values:
   keyboard = RetroArch layout + fixed keys; pad = today's desktop console set (Guide = console
   menu, X default view, Y held = 2D head-on view, L1/R1 zoom, L2 camera memory, R2 fast
   forward, right stick orbit, R3 rollback). Proposed new pad defaults: quick save Guide+R1,
   quick load Guide+L1.
   - Hotkey button of the pad: Guide (default), View, L3, none.
   - **Fixed rule, no setting**: when an accessory of the running game takes the control of a
     pad shortcut, that shortcut moves to Hotkey + control in that game only. While such a move
     is active, the console menu opens on a **double press of Guide alone**: a single press only
     serves as Hotkey and never opens the menu by mistake. Outside those games Guide opens the
     menu at once, as today. (Guide is `PadButton::Menu`, `ui/platform.rs`.)
6. **Capture dialog** ("Appuie sur une touche"): any device (keyboard, pad, mouse, RawInput gun,
   pedal); shows the device tag and control received; warns when the control is already used and
   offers "Garder et déplacer" / "Réessayer" / "Annuler"; Escape or 5 s idle cancels.
7. **In-game notices** (short toasts): game start with an accessory plugged ("Duck Hunt · Zapper
   branché sur le port 2 / visée : …"), a pad plugged ("Manette 8BitDo branchée · joue J2"),
   a missing device ("Ce jeu attend un pistolet : la visée passe par la souris").
8. **libretro** works differently: the frontend owns input mapping and hotkeys. The core must
   declare its devices per port (`RETRO_ENVIRONMENT_SET_CONTROLLER_INFO`: Auto, NES pad, Zapper
   as a light-gun subclass), honour `retro_set_controller_port_device`, apply the game database
   for Auto, read the light gun through `RETRO_DEVICE_LIGHTGUN` (screen x/y relative to the game
   viewport, trigger, reload/offscreen) and map it to the NES pixel. No hotkey layer in the core.

## One place for everything (owner, 2026-11-30)

Keys, shortcuts, players, ports and accessories are configured in **one window, "Contrôles"**,
with its sections (Ce jeu, Joueurs et manettes, Touches des manettes, Accessoires, Raccourcis),
never scattered over several menus. Every older entry point disappears or only opens that window
on the right section: the key-configuration window (`ui/key_config.rs`, `zax_ui/key_config.rs`),
the keyboard-shortcuts window (`zax_ui/shortcuts.rs`), the options' "Light gun" section, the
menu items that set a port type, any input row of the options. On the handheld/Android
interface the same: one Controls screen with the same sections. The setting rows that move into
the window leave the options pages (update the options goldens and `EXCLUDED`).

## Phases (each committed separately)

- **P1 model and persistence**: pad types, per-type sets + per-pad exceptions, face layout,
  left-stick-as-d-pad, player priority/pins, keyboard-also-J1, pause on unplug; `input.json`
  schema 2 that reads schema 1 (existing per-pad sets become exceptions only where they differ).
  Tests.
- **P2 Zapper accessory**: per-port Zapper config (two Zappers), aim modes, axes/invert/dead zone/
  speed, aim zone with direct NES-pixel mapping, triggers with device-qualified bindings,
  calibration for absolute guns; migrate the `input.zapper_*` settings. Tests.
- **P3 This game**: game database expansion device (from `nes20db.xml`, already the VS source),
  per-game port override persisted, Auto order with reasons, toasts. Tests.
- **P4 Shortcuts**: pad hotkey layer, Hotkey button, the fixed move rule, Guide double press,
  pad defaults for quick save/load. Tests.
- **P5 desktop UI**: the Contrôles window with its sections, capture dialog, fullscreen test,
  axis detection, live stick view; options' old light-gun section and old key-config window
  point to it.
- **P6 handheld/Android UI**: the controls screen on the same model (port choice, Zapper stick
  aim and zone, pad type keys).
- **P7 libretro**: controller info, port devices, Auto from the database, light-gun input to NES
  pixel, aim zone option if needed.

## Progress

(Each phase appends its commits and open points here.)

### P1 model and persistence (2026-11-30)

Commits: `93972130` (pad types in zax-platform), `82bb2904` (model, players, schema 2, tests),
then the clean-up and this entry. Tests: the plan's test command, 1686 passed, 0 failed
(14 new in `zax-app/tests/controller_model_tests.rs`, 4 in `zax-platform` `input/pad_type.rs`);
clippy has no warning in the files touched.

What exists now, for the later phases:

- **Pad type** `zax_platform::input::PadType` (`Xbox`, `PlayStation`, `Nintendo`, `Generic`,
  `Unmapped`, `Handheld`; `pad_type::ALL`, `key()`/`parse()`, `is_standard()`).
  `GamepadDevice::pad_type()` (default: generic when standard, unmapped otherwise); SDL pads are
  told by `pad_type::classify(name, guid, mapped)`: name markers first, then the USB vendor of
  the SDL GUID (Microsoft, Sony, Nintendo, 8BitDo, Valve), `xinput` GUID = Xbox. The keyboard is
  not a pad type: it keeps its two per-player sets (`InputBindings::keyboard`).
- **Bindings** `zax_app::input::InputBindings`:
  - per type: `type_set(t)`, `edit_type_set(t, |set| ..)` ("every pad of this type"; the pads of
    the type follow and keep their exceptions), `type_changes(t)`, `default_type_set(t)`,
    `reset_type(t)`;
  - per pad: `gamepad_of_type_mut(identity, t)` ("this pad only": what is changed there is an
    exception; `gamepad_mut(identity, standard)` still works), `find_gamepad(identity)` (the
    effective set), `pad_type_of`, `exceptions(identity)` (an emptied target is
    `PhysicalControl::NONE`), `has_exceptions`, `clear_exceptions`, `reset_gamepad`;
  - face layout: `face_layout(t)`, `set_face_layout(t, FaceLayout::ByPosition | ByLabel)`,
    `has_chosen_face_layout(t)`; `pad_model::face_controls(t, layout)`;
  - left stick: `left_stick_dpad(t)`, `set_left_stick_dpad(t, bool)`,
    `left_stick_directions(identity)` (what the sampling reads: only the halves the pad's set
    binds to nothing, never for an unmapped pad). P2 must skip it for the pad whose left stick
    aims a Zapper.
  - players: `player_source(p)` / `set_player_source(p, PlayerSource::Auto | Pad(identity) |
    Nobody)`, `pinned_player(identity)`, `auto_priority()` / `set_auto_priority(Some(&[..]) |
    None)`, `has_chosen_auto_priority()`, `keyboard_plays_player_one()` + setter,
    `pause_on_unplug()` + setter.
  Everything goes through `DesktopInputSource::edit(|bindings, pads, session| ..)`, which writes
  `input.json` when the revision moved.
- **Assignment** `GamepadAssignment`: pins first (a pinned player waits for its pad, no other
  takes its place), then for the Auto players: the pad used last (start-up), the free connected
  pads by `auto_priority` (no button press needed; a pad that holds a player is not taken from it
  by a stronger one plugged in later), then the first pad used (REQ-INP-023, the only rule for a
  type that is not in the list). `player_of(hub, identity)` gives a device's role for the
  detected-devices list. `assign()` (the former pad combo) still works: "none" sets the player
  to nobody, a pad chosen for a player that was not on Auto pins it.
- **Events** `DesktopInputSource::take_pad_events()` -> `PadEvent::Assigned { player, identity,
  name }` / `PadEvent::Unplugged { player, identity }`. `application.rs` drains them every frame
  and enqueues `Command::Pause` on an unplug when `pause_on_unplug()`. P3's toasts ("Manette ..
  branchee - joue J2") must read the events at that same place (they are taken there).
- **Defaults**: every mapped type starts on today's default of the device (desktop console set,
  handheld set, Android set); unmapped starts empty. Default priority
  `pad_model::DEFAULT_AUTO_PRIORITY` = handheld, Xbox, PlayStation, Nintendo, generic. The
  program now chooses the device's defaults before reading the file and once more after it
  (`load_bindings`), because the file holds differences over those defaults.
- **`input.json` schema 2**: `padTypes.<type>` = `faceLayout` (only when chosen),
  `leftStickDpad`, `changes` (over the type's defaults); `gamepads.<identity>` = `type` +
  `exceptions` (over the type's set; `""` empties a target), or `type: null` + `bindings` (whole
  set) for a pad whose type is not known yet; `players`, `autoPriority` (only when chosen),
  `keyboardPlaysPlayerOne`, `pauseOnUnplug`. Schema 1 is read: a whole per-pad set takes the type
  its name gives away at once, or the type the pad shows the first time it is plugged in; a set
  still at a default (current or former) follows its type with no exception, the others keep
  only what differs. An older Zaxnes opening a schema 2 file treats it as "newer version": read
  only, pads on defaults, never overwritten.

Choices made here, to confirm or change:

1. **Nintendo pads on the desktop**: SDL numbers a Nintendo pad's face buttons by their labels
   (its A is the right button). The Nintendo type therefore puts NES A on SDL's A, so that A is
   the right button as on the other pads. Before, a Switch Pro pad had NES A on its bottom
   button. Not checked on a real Switch Pro or 8BitDo pad: to verify.
2. **Left stick as d-pad is on by default**, which SPEC-08 REQ-INP-032 did not have (the left
   stick did nothing in game). The owner's model asks for it.
3. **Pads are given without a button press** on a device that chose its defaults (the app):
   before, a new pad waited for its first press. `InputBindings::new()` alone keeps the former
   rule (empty priority list), which is what the SPEC-08 tests exercise.
4. **Unmapped pads are not in the default priority list**: a pedal or a joystick-like device
   would otherwise take player one before a real pad.
5. **Keyboard also plays J1, switched off**: the keyboard's NES buttons stop only while a pad
   plays player one (with no pad the keyboard still plays); camera keys and shortcuts stay.
6. **Handheld type** is told by name (Steam Deck, Retroid, Odin, Anbernic, AYANEO, ROG Ally,
   Legion Go, MSI Claw) or Valve's USB vendor. A handheld whose own pad shows as a plain XInput
   pad is typed Xbox; it changes nothing by default (every type has the same defaults on a
   handheld) but the P5/P6 type list will show it under Xbox.
7. Two identical pads still share one identity (the SDL name), so one set of exceptions and one
   pin for both, as before.

Not done in P1: no UI (the former key-configuration window still edits the assigned pad's set,
which is now that pad's exceptions); no notice on screen for the events; the touch pad and the
web build's virtual pad are not pad types (they do not go through the hub's bindings).

### P2 Zapper accessory (2026-11-30)

Commits: `1e179ec4` (work saved after a crash of the session: settings, model, aim, host),
`84526c12` (migration, sight, the options' section, tests), then the clean-up and this entry.
Tests: the plan's test command, 1709 passed, 0 failed (18 new in `zax-app/tests/zapper_config_tests.rs`, 4 in
`input/zapper_config.rs`, 3 in `input/zapper_aim.rs`); clippy has no warning in the files touched.
The options golden (`goldens/desktop-options-shown.txt`) and the `detail.input.zapper_*` texts
lost the nine rows that left the options.

Where the Zappers are kept: **`input.json`**, with the bindings (`zappers.main`,
`zappers.second`, `gunCalibrations.<device path>`; still schema 2, the section is optional).
Not the settings: a Zapper names pads and RawInput devices, holds lists (its triggers) and a
calibration per gun, which the flat settings table (one value per key, shown in the options'
goldens, reachable from Lua) does not hold; and it is read and edited with the pads it names,
through the same `DesktopInputSource::edit`.

What exists now, for P5's interface:

- **Model** `zax_app::input::zapper_config`:
  - `ZapperSlot::{Main, Second}` (`ALL`, `key()`, `of_port(port, plugged)`);
    `InputBindings::zapper(slot)`, `set_zapper(slot, config)`, `edit_zapper(slot, |config| ..)`,
    `zapper_of_port(port, plugged)`, `zappers_saved()`.
  - `ZapperConfig`: `mode` (`AimMode::{System, Raw, StickAbsolute, StickRelative}`, `ALL` in the
    mockup's order), `raw_device` (RawInput path, empty = every mouse and gun), `pad`
    (`PadRef::Player(n)` or `PadRef::Pad(identity)`), `axes: [AimAxis { index, invert }; 2]`,
    `dead_zone` (0 to `MAX_DEAD_ZONE`), `speed` (`SPEED_RANGE`, zone heights a second), `zone`
    (`AimZone::{Visible, Picture, Window}`, default Visible), `sight` (bool, default on).
    The triggers are private: `actions()` (those in force), `actions_of(family)`,
    `has_chosen_actions(family)`, `set_triggers(ZapperAction::{Trigger, Offscreen}, &[..])` (at
    most `MAX_TRIGGERS` = 2), `reset_actions(family)`. A struct literal cannot build one:
    start from `ZapperConfig::default()` and set the fields.
  - A trigger: `TriggerBinding { device, control }`, `TriggerDevice::{AimDevice, PlayerPad(n),
    Pad(identity), Keyboard, Raw(path), SystemMouse}`, `TriggerControl::{Physical(PhysicalControl),
    Mouse(MOUSE_LEFT | MOUSE_RIGHT | MOUSE_MIDDLE)}`.
  - Axes: `axis_count(device)`, `axis_value(device, index)` (-1 to 1, to the right and
    downwards; 0 to 3 the sticks and 4, 5 the triggers of a pad with a mapping, raw axes of
    another): what the live stick view reads. `AxisDetection::start(device)`, `update(device)`
    every frame -> `DetectionStep::{PushRight, Release, PushDown, Done}`, `horizontal()`,
    `axes()`.
  - Calibration: `GunCalibration::new(corners, target)` (what the gun reported at the top left,
    top right, bottom right, bottom left corners of the screen rectangle `target`; `None` when
    they enclose nothing), `apply(point)`; `InputBindings::gun_calibration(path)`,
    `set_gun_calibration(path, Some(..) | None)`, `gun_calibrations()`.
- **Aim** `zax_app::input::zapper_aim`: `ZapperAimer::sample(port, config, calibration, &AimFrame)`
  -> `ZapperAim { target: AimTarget::{Pointer(point) | Pixel(nes pixel)}, trigger, offscreen,
  sight }` (`sample_with` takes the RawInput devices as a trait, for tests and for a test
  screen); `begin_frame()`, `reset_sight(port)`, `raw_mice().devices()` for the device list;
  `zone_rect(zone, cut)`, `zone_pixel(share, rect)`, `dead_zone`, `square_travel`.
  `EmulationHost::overscan_cut()` gives the cut sides (left, top, right, bottom) the visible
  zone leaves out: `Overscan::from_settings(settings, ntsc).in_force(scene.margin)`, the same
  sides the picture shows cut (the left and right ones only without a widescreen margin).
- **Host**: `EmulationHost::zappers: [ZapperState; 2]` (by port), `zapper_ports()`,
  `zapper_sights()` (render-target points, drawn by `ui/frontend.rs::draw_zapper_sights` on the
  background list, in 2D and 3D alike: an NES pixel is projected through the camera and the
  curvature by `zax_render::zapper::pointer_of_pixel`, the opposite way of `try_aim_bent`).
  `InputSnapshot::zapper_aims: [Option<ZapperAim>; 2]`; a port left at `None` is the pointer's
  with the right button, as before. `SessionFrame` carries `zapper_bytes` and
  `zapper_positions` per port, `routing::core_word_of` a byte per port (`core_word` and
  `GameSession::run_frame` keep their one-Zapper form), the core's position source answers by
  port.
- **Settings**: the eleven `input.zapper_*` settings are gone from the catalogue (the derived
  `input.zapper_enable` stays). Their keys are retired keys whose values the settings file now
  sets aside (`SettingsFile::retired_values`, `SettingsStore::retired_settings`);
  `application::migrate_former_zapper` gives them to the main Zapper once, when `input.json`
  holds no Zappers yet, and the settings file drops them at its next write.
- **Interface, stop-gap**: the options' "Light gun" section is one button that opens a small
  window (`ui/zax_ui/light_gun.rs`, `UiState::light_gun`): mode, device, axes by number, invert,
  dead zone, speed, zone and sight of both Zappers. No interface yet for the pad choice, the
  triggers, the detection, the calibration and the test screen: P5. The classic options layout
  lost its Light gun group; `EXCLUDED` went from 33 to 31.

Choices made here, to confirm or change:

1. **A Zapper alone on port 1 is the main Zapper** (`ZapperSlot::of_port`): the player's gun
   works whatever port the game reads it on (VS games). The second Zapper only serves port 1
   while port 2 holds one too.
2. **Triggers per family of modes** (pointer, RawInput, stick): each family keeps its own, so
   that going from a stick to the mouse does not leave the trigger on a pad button. A family
   the player never touched follows its defaults (right mouse button; gun left button and right
   button off the screen; R2 and L2 of the aiming pad).
3. **`TriggerDevice::AimDevice`**, a sixth device reference beside the five of the plan: "the
   device that aims", which is what the defaults use, so they follow a change of aiming pad or
   gun.
4. **Absolute stick, round travel stretched to the square** (`square_travel`): a stick held in
   a diagonal reads 0.7 on each axis and would never reach the corners of the picture.
5. **Migrated zone**: the former settings had no zone (the window, through the camera); a
   migrated Zapper takes the new default, the visible game picture.
6. **Sight**: drawn for every mode but the system pointer (which has its cursor), on by
   default, a gun included; `sight` switches it off per Zapper. Before this phase the stick
   modes drew nothing.
7. **A mouse that moves by steps in a game-picture zone**: one count is 1/window-height of the
   zone's height (the picture taken as tall as the window), the same distance across.
8. **System pointer and absolute gun ignore the zone** (they aim through the window, as the
   plan says); the pad's own dead zone (0.2, `calibration`) still applies under the Zapper's.

Open points:

- R2/L2 are also the pad's fast forward and camera memory: with a stick aiming they do both
  until P4 moves those shortcuts to Hotkey + control.
- The system mouse has two buttons in the input layer (`PointerDevice`): a middle button is
  only read on a RawInput device.
- A Zapper on "every RawInput device" and another on one precise device, in the same frame,
  share that device's steps unevenly (buttons are right); only matters for two relative mice.
- The sight's position ignores the menu bar's height, as the pointer's aim always did.
- Not checked on real hardware or in the running app: a light gun (absolute RawInput,
  calibration), the sight on screen, the stop-gap window. Only the automated tests ran.
- libretro reads its own light gun (P7); nothing of this phase is in the core.

### P3 This game: port assignment (2026-11-30)

Commits: `5378fc8e` (game database: the Zapper games), `45e0103a` (`games.json`: the player's
choice by data CRC), `bd8aaeb3` (the five sources, the session's locks, the host, the menu's
items), `c322b787` (notices, mouse fallback), `95bc0c28` (state loads, REQ-INP-060 test), then
this entry. Tests: the plan's test command plus `-p zax-gamedb -p zax-scripting`, 1926 passed, 0 failed
(12 new in `zax-app/tests/game_ports_tests.rs`, 6 in `tests/port_notice_tests.rs`, 2 in
`emulation/game_ports.rs`, 2 in `zax-settings/tests/game_config.rs`, 1 in `zax-gamedb`); clippy
has no new warning in the files touched.

What exists now, for P5's "Ce jeu" section (and P7):

- **Game database** `zax_gamedb::expansion(data_crc) -> Expansion::{Controllers, ZapperPort2,
  TwoZappers}` (`Expansion::zappers()`), a sibling table of the catalogue:
  `crates/zax-gamedb/data/gamedb_expansion.csv` (data CRC, device, the database's title), made
  by `tools/gamedb_expansion.py <nes20db.xml>` from the Default Expansion Device of the public
  NES 2.0 header database (`$08` Zapper on `$4017`, `$09` two Zappers), the source of
  `zax-nes/src/vs/roms.rs`, keyed by the same `<rom crc32>` (the data without the header).
  119 images, 5 of them with two Zappers. An image the table does not hold has two controllers.
  The VS devices (`$04`, `$05`, `$07`) stay in `vs/roms.rs`. Mesen's database is not used.
- **Model** `zax_app::emulation::game_ports` (pure, no core, no file):
  `PortDevice::{Controller, Zapper, Nothing}`, `ConsoleKind::{Nes, Famicom, Vs}`,
  `GamePorts { console: Option<ConsoleKind>, ports: [Option<PortDevice>; 2] }` (the player's
  choice, `None` = automatic; these three live in `zax_settings::games`),
  `PortSource::{Player, VsCabinet, Database, Profile, ConsoleDefault}` (`ALL`, strongest
  first), `PortInputs` (what the sources know), `resolve(&PortInputs) -> PortPlan`:
  `plan.console` and `plan.ports[n]` are `Sourced { value, source }` (each slot's value and
  where it comes from), `plan.sources` is the five `SourceLine { source, ports: [Option<
  PortDevice>; 2] }` of "Pourquoi ce choix" (`None` where a source says nothing),
  `plan.line(source)`, `plan.devices()`, `plan.zappers()`, `plan.locks()`.
- **Host** (`emulation/host/game_ports.rs`): `game_port_plan() -> Option<PortPlan>` (none
  outside a game), `game_ports_choice()`, `set_game_port(port, Some(device) | None)`,
  `set_game_console(Some(console) | None)`, `reset_game_ports()` ("Rétablir l'auto pour ce
  jeu"), `set_game_ports_choice(GamePorts)`; in force at once, written to `games.json`
  (`gamePorts.<CRC in 8 hex digits> = { console, port1, port2 }`, only what was chosen; a game
  back on automatic leaves the file). `take_ports_notice() -> Option<PortsNotice { title, plan }>`
  once after a game started or its devices changed.
- **Session** (`game_session.rs`): the devices of the sources stronger than the profile are
  *locks* (`GameSession::set_port_locks`); `Setting:SetInputType` still records what the
  profile asks (`script_ports()`, the Profile line) and plugs the ports left to it, and
  `Setting:GetInputType` reads the device really plugged. A core state carries the port types
  of when it was made: `restore_core` puts the game's devices back (slot loads, rollback,
  script reload, hack switch), except while a movie is recorded or played, whose ports are its
  own; `stop_movie` puts them back.
- **Notices** (`input/port_notices.rs`, strings `notice.*` in both languages):
  `zapper_aims(zappers, bindings, aimer, hub, player_pads) -> [Option<AimDevice>; 2]`,
  `ports_notice(title, &aims)`, `pad_notice(name, player)`. `application.rs` shows them:
  `announce_game_devices` after the host's tick, and the pad notice where the pad events are
  drained. `zapper_aim::AimDevice::{Pointer, Raw(name), Stick(name), Missing}`,
  `aim_device(config, hub, player_pads, RawPresence)` and `ZapperAimer::aim_device` say which
  device aims a Zapper now: P5's device list can show the same.

Behaviour that changed:

- The ports no longer go back to two controllers at each game change to be set again by hand:
  each launch works them out from the five sources. Duck Hunt, Hogan's Alley, Wild Gunman...
  start with their Zapper without a profile; Chiller with two.
- The menu's Port 1 / Port 2 items (`Command::SetPortType`, `number2` 0 controller, 1 Zapper,
  2 nothing) are the player's choice for the game, kept for it. Choosing what the automatic
  choice gives anyway forgets the choice: until P5 the menu is also the way back to automatic.
- A Zapper whose aiming device is not there (its pad unplugged or given to nobody, its gun
  absent, RawInput not read on this system) is aimed with the system pointer and the
  pointer's triggers until the device is back, which is what the notice says.
- A device plugged straight into the session (`GameSession::set_port_type`, tests only) lasts
  until the next launch: the REQ-INP-060 test now plugs its Zapper from a profile script.

Choices made here, to confirm or change:

1. **The database build is the one found on the disk**: `nes20db.xml` dated **2021-12-25**
   (10 399 games; the copies of `ext-tools/puNES-0.111` and `ext-tools/bees-src`), not the
   2026-09-26 build of the VS table (21 339 games), which was downloaded then and is no longer
   on the disk; a download needs the owner. `python tools/gamedb_expansion.py <nes20db.xml>` on
   the newer file refreshes the table (the header of the CSV names the build).
2. **The database only speaks for Zapper games**: an image it gives the standard controllers
   to, or does not know, says nothing, so that a profile's `SetInputType` still plugs its
   Zapper for a game the database does not name (homebrews, hacks, the Super Mario Bros. + Duck
   Hunt multicarts, which the database gives controllers).
3. **A Zapper game of the database gets its Zapper even where the pad also plays** (The
   Adventures of Bayou Billy, Operation Wolf, Gotcha!...): port 2 holds a Zapper, player two's
   pad is gone until the player chooses "Controller" for port 2 of that game.
4. **VS cabinet**: a VS. Zapper cabinet (`VsWiring::Zapper`) puts its gun on **port 1** (the
   cabinet reads it where player one's stick is), the other cabinets two controllers, whatever
   the database says of the same image. See the open point: the core does not emulate the VS.
   Zapper's protocol yet.
5. **Console**: Auto is VS for a VS image, Famicom for an image whose catalogue regions hold
   Japan and no Western one, NES otherwise; the player's choice is kept per game. In this lot
   the console changes one thing: a VS image the player puts on a NES or a Famicom is no longer
   wired as a cabinet (the other sources decide). Nothing else reads it yet (the Famicom's
   expansion port and its accessories come later).
6. **The profile is read per call, both ports at once** (`SetInputType(first, second)`): its
   line shows two values or none. A stronger source wins per port.
7. **Notices**: one notification at a time (the existing area). With a Zapper plugged, the
   notice is "<game> · Zapper branché sur le port N · visée : <device>" when a gun or a stick
   aims, and "Ce jeu attend un pistolet : la visée passe par la souris" when the mouse aims
   (the Zapper left on the system pointer, or its device missing): not both. With two Zappers:
   "<game> · Zappers branchés sur les ports 1 et 2 · visée : a / b".
8. **Pads already plugged in when the program starts are not announced** (the first 120
   displayed frames); a pad plugged in later, or given another player, is.
9. **A state load of the game in play does not announce the devices again**; a launch does,
   the same game relaunched included.
10. `ControllerPortType::Empty` (until now a movie's only) is what "Nothing" plugs.

Open points:

- **The VS. Zapper is not emulated by the core** (`vs/mod.rs`: "the VS. Zapper is not
  emulated", its serial protocol on `$4016`). The resolution plugs the NES Zapper on port 1 of
  such a cabinet as the plan says, which takes player one's stick away and does not make the
  gun work; until the core has the VS. Zapper, the player can put port 1 back on "Controller"
  for these four games (Vs. Duck Hunt, Vs. Hogan's Alley, Vs. Gumshoe, Vs. Freedom Force). To
  decide: leave it, or hold the cabinet line to two controllers until the core is done.
- SPEC-08 REQ-INP-060 / REQ-PERS-012 ("both ports go back to Gamepad at every load of a
  different game") is now "the ports are worked out again at every launch"; the specification
  text is not updated.
- The settings model's `input.port_type[n]` (session layer, what `Setting.ZapperEnable` is
  derived from) still records what the *script asked*, not the device in force: a profile that
  reads `Setting.ZapperEnable` after the player chose "Controller" sees its own request.
- The player's choice is keyed by the data CRC the ROM cache knows at launch
  (`current_rom_data_crc`); a game launched with no ROM path (tests, a bare profile) keeps its
  choice only while it is in play.
- "The mouse aims" is also said on a touch screen, where the finger aims.
- The RawInput device list is filled by its reading thread: a notice asked in the very first
  milliseconds of that reading takes a precise gun to be there.
- Not checked in the running app or on real hardware: the notices on screen, a real Zapper
  game from the catalogue (the tests use synthetic images given the CRC of Duck Hunt and
  Chiller), a real VS image. Only the automated tests ran.
- No interface beyond the menu's two items: the console choice, "Nothing", "Rétablir l'auto"
  and "Pourquoi ce choix" are API only until P5. libretro applies nothing of this yet (P7:
  `zax_gamedb::expansion` is in the crate the core already depends on).

### P4 Shortcuts and the pad's Hotkey (2026-11-30)

Commits: `21023128` (VS. Zapper cabinet), `4c640431` (Hotkey button, combinations, the move
rule, Guide, the table), `b83ad0a9` (tests), `f890a94f` (SPEC-08 / SPEC-09 wording), `48ab50c8`
(clippy clean-up), then this entry. Tests: the plan's test command plus `-p zax-gamedb
-p zax-scripting`, 1941 passed, 0 failed (11 new in `zax-app/tests/shortcut_model_tests.rs`, 4 in
`input/hotkey.rs`; `game_ports_tests`, `controller_model_tests` and the platform's control
round trip updated); clippy has no new warning in the files touched.

The three rules, all fixed (the only choice is the Hotkey button):

1. **Hotkey + control.** A pad shortcut is bound to a control alone or to Hotkey + control.
   While the Hotkey button is held, a control a combination uses runs that combination only
   (Guide + R1 saves and does not zoom); every other control acts as usual (the d-pad of a
   player who runs, the fast forward).
2. **The move.** When a Zapper of the game in play takes a control of a pad that a shortcut of
   that pad uses, the shortcut is Hotkey + control in that game only and the Zapper has the
   control alone. "Takes": a trigger of its actions that is on this pad, or an axis its stick
   aims with. With the P2 defaults and a stick aiming: R2 (trigger) moves the fast forward to
   Guide + R2, L2 (off the screen) moves the camera memory to Guide + L2. Nothing is written:
   the move is worked out from the Zappers plugged and their settings at every sample. The
   eight NES buttons are not shortcuts and never move. While the Hotkey is held, the pad's
   controls pull no Zapper trigger (they are the combinations').
3. **Guide and the console menu** (`MenuRule`), in game:
   - `OnPress`, at once, as before: Guide is not the Hotkey button, or no pad in play has a
     combination (no pad, a touch screen, a pad without a mapping);
   - `OnRelease`: the pads have combinations (the default now: Guide + R1, Guide + L1). The menu
     opens when a Guide pressed **alone** is let go, with no wait; a press a combination's
     control joined is the combination and opens nothing;
   - `DoublePress`: a shortcut is moved in the game in play. A single press, short or long,
     never opens the menu; a second press of Guide alone going down within
     **`DOUBLE_PRESS_SECONDS` = 0.4 s** of the first one's release opens it, on that press. A
     combination's control pressed during the first press or between the two breaks the pair.
   Outside the game (the console's menus) the menu button acts on its press as before, and a
   Guide still held when the game is back opens nothing when let go.

What exists now, for P5's "Raccourcis" section:

- **The table** `zax_app::ui::shortcut_table::table(&InputBindings, Option<&PadColumn>) ->
  ShortcutTable { rows, hotkey, moved, menu_rule }`. `PadColumn { pad_type, identity, player,
  zapper_ports }` chooses the pad column: a type's set ("every pad of this type",
  `PadColumn::of_type`) or one pad's with its exceptions (`identity`), and `player` +
  `zapper_ports` (`AppHost::zapper_ports()`) give the moved state for the running game; `None`
  shows the keys and the console's fixed buttons only. `table.group(g)`, `row(id)`,
  `input_row(action)`, `console_row(shortcut)`, `search(query)` (name, key or pad text,
  whatever the case).
- **A row** `ShortcutRow { id, group, name, menu, input, console, keyboard, pad, activation,
  keyboard_editable, pad_editable }`, `row.moved()`:
  - `group`: `ShortcutGroup::{Game, Speed, Camera, States, Window, VsCabinet}` (`ALL` in the
    page's order, `title()` in both languages);
  - what backs it (more than one for some): `menu: Option<menu_shortcuts::Action>` (keys in
    `ui.shortcuts`), `input: Option<InputAction>` (the hotkeys and camera movements of the
    binding sets, `INPUT_SHORTCUTS`), `console: Option<ConsoleShortcut>` (the console's fixed
    pad buttons: `Menu`, `DefaultView`, `TwoDimensional`, `HeadOn`, `CameraMemory`). Default
    view, 2D/3D and the console menu are one row each (menu command + fixed button);
  - `keyboard: Vec<KeyboardBinding { text, chord, control, fixed }>`: a menu chord, a key of
    player one's keyboard set, or a key the input layer always reads (`FIXED_KEYS`: Tab, Page
    Up/Down, right Control + arrows; `fixed`);
  - `pad: Vec<PadBinding { control, moved, fixed }>`: `control.hotkey` says "bound with the
    Hotkey", `moved` "moved in this game", `needs_hotkey()` either, `text(hotkey_button)`
    spells it ("Guide + Right trigger"); `shortcut_table::hotkey_label(button)`;
  - `activation`: `Activation::{Press, Hold}`.
- **Editing** (existing APIs, nothing new to persist): a menu row's keys through
  `menu_shortcuts::with_binding` / `without_binding` on `ui.shortcuts`; an input row's key
  through `bindings.keyboard_mut(0).set_action(action, key)`; its pad control through
  `edit_type_set(type, |set| set.set_action(action, control))` or
  `gamepad_of_type_mut(identity, type)`, the control being `PhysicalControl::button(..)
  .with_hotkey(true)` for a combination (`plain()` gives the control alone). A capture that
  sees the Hotkey button held with another control should bind that other control
  `with_hotkey(true)`: the capture dialog of P5 (the present `RebindingSession` binds a control
  alone).
- **Hotkey button** `InputBindings::hotkey_button()` / `set_hotkey_button(HotkeyButton::{Guide,
  View, LeftStick, None})` (`ALL`, `key()`, `parse()`, `control()`).
- **Runtime** `zax_app::input::hotkey`: `PadLayer` (per pad and sample: `fires`, `is_moved`,
  `is_taken`, `has_moves`, `has_combos`), `DesktopInputSource::hotkey_status() -> HotkeyStatus
  { held, combined, combos, moved }`, `pad_layer_of(player)`, `console_button(shortcut,
  pressed)` / `console_button_moved(shortcut)` (what `ui/handheld` asks for X, Y and L2),
  `menu_button_held` (set by the application from the console interface's pad),
  `InputBindings::zapper_pad_controls(identity, player, plugged)`; `MenuRule::of`, `GuideMenu`
  (`update`, `idle`), `DOUBLE_PRESS_SECONDS`.
- **`input.json`** (still schema 2, every addition optional): `hotkeyButton` (`guide`, `view`,
  `l3`, `none`; only written when it is not Guide); a combination is the control's text with
  `hotkey+` in front (`"QuickSave": "hotkey+button:5"`) wherever a control is written
  (`changes`, `exceptions`, `bindings`); `gamepads.<identity>.preHotkey: true` on a whole set
  that comes from a schema 1 file and whose pad has not been seen yet. Migration: the files of
  P1 to P3 hold changes over the defaults, so they get the new shortcuts by themselves; a
  schema 1 set gets Hotkey + R1 / Hotkey + L1 where it bound nothing to the quick save / quick
  load (a quick save the player had bound stays theirs), when its pad's type is known; a set
  still at a former default follows its type as before. `ui.shortcuts` is unchanged.
- **VS. Zapper cabinets** (P3's open point): the cabinet's line is two controllers whatever its
  wiring, with `SourceLine::note` / `PortPlan::note(PortSource::VsCabinet) ==
  Some(PortNote::VsZapperNotEmulated)` for "Pourquoi ce choix"; the player can still plug a
  Zapper by hand. To revert when the core emulates the VS. Zapper (`game_ports::resolve`, one
  arm). SPEC-08 REQ-INP-060 and SPEC-09 REQ-PERS-012 carry a "Lot CONTROLLER" paragraph (the
  ports are worked out again at every launch from the five sources).

Choices made here, to confirm or change:

1. **Guide + R1 / Guide + L1 collide with "Guide opens the menu at once"**: today Guide opens
   the console menu on its press, so a combination could never be typed. Hence `OnRelease`
   above: with a pad that has combinations, the menu opens when Guide is let go instead of when
   it goes down (no added wait, any length of press, as long as no combination ran). R1 and L1
   alone stay the zoom. The older Select + right stick down / up (REQ-INP-104) still saves and
   loads the quick slot too.
2. **The new defaults are on the desktop console, handheld and Android sets** (every device
   that chose its defaults), not in the table of SPEC-08 §4.3 (`InputBindings::new()` alone,
   which the SPEC-08 tests exercise).
3. **A combination is part of the control** (`PhysicalControl::hotkey`, zax-platform), so the
   per-type sets, the per-pad exceptions, the differences and the file carry it with no
   parallel table. A keyboard set refuses it.
4. **The console interface's menu button counts as the Hotkey** while that is Guide
   (`menu_button_held`): Guide of any pad, Android's Back, so a handheld whose pad does not
   report a Guide button has the combinations.
5. **The aim axes move shortcuts too**: a Zapper aimed with the right stick makes the camera's
   orbit Hotkey + right stick in that game.
6. **Hotkey = View**: View is also NES Select by default; holding it for a combination presses
   Select in the game (as RetroArch does). Hotkey = none: the combinations and the moved
   shortcuts cannot be reached from the pad.
7. **The console's fixed buttons (Guide, X, Y, L2) are not editable** in this phase
   (`pad_editable: false`): they are still read by `ui/handheld` from its own pad state. They
   go through the same layer (moved to Hotkey + button, silent while a combination has their
   control).
8. `labels::of` spells a combination "Hotkey + <control>" (the old key-configuration window and
   the handheld's controls list show it that way); the table spells the real button.

Open points:

- The capture of a combination (Hotkey held + control) is P5's dialog; until then a
  combination can only be set through the API (or by hand in `input.json`).
- The console interface's pad state merges every pad (SDL events), the layers are per player:
  with two pads, a fixed button moved on one pad needs the Hotkey whichever pad presses it.
- The Select + right stick combinations (REQ-INP-104) are not rows of the table.
- A double press of Guide is only read in game; the first press being a hold of any length is
  accepted (only what is pressed with it or between the two presses breaks the pair).
- Not built or run here: Android, the web build, libretro's frontend path (the core has no
  hotkey layer, as planned). Not checked on real hardware or in the running app: a real pad's
  Guide button through SDL (Steam and Windows' Game Bar may take it first), the feel of the
  menu on release and of the 0.4 s window. Only the automated tests ran.
- The settings model's `input.port_type[n]` and the other P3 open points are unchanged.

### P5a The Controls window, first half (2026-11-30)

Commits: `779ff2b6` (the window, its model, the capture, the texts, the tests), then this entry.
Tests: the plan's test command plus `-p zax-gamedb -p zax-scripting`, 1958 passed, 0 failed
(17 new in `zax-app/tests/controls_window_tests.rs`); clippy has no new warning in the files
touched (the ones it still names there, `handheld/mod.rs` struct bools, `options_new.rs`
`LightGun` arms, `application.rs`, `zax_ui/mod.rs:501`, were there before).

What is done:

- **One window "Contrôles"** (`ui/zax_ui/controls.rs` draws, `ui/controls.rs` is its model, no
  GPU needed): a navigation on the left (Vue d'ensemble, Ce jeu, Joueurs et manettes, Touches
  des manettes, Accessoires, Raccourcis), the section on the right with its title and what its
  settings apply to. `UiState::controls`, `ZaxUi::controls` (`ControlsModel`),
  `ZaxUi::open_controls(in_game)` (on "Ce jeu" from a game, on the overview otherwise),
  `open_controls_on(section)`.
- **Ways in**: `UiCommand::ShowControls` (`ui.show_controls`, first entry of the Tools menu,
  bindable like every interface command), a "Contrôles..." button in the options (Interface
  page, beside the shortcuts' one), and the Controls row of the console mode's options **on the
  desktop** (`HandheldUi::take_desktop_request` -> `DesktopRequest::Controls`: the console mode
  gives way and the window opens; a handheld keeps its own screen until P6).
- **Vue d'ensemble**: the five sections, one line and one scope each (a button goes to the
  section), and the three rules (`controls::RULES`).
- **Ce jeu** (`controls::game_view`, `port_driver`): the game's title, the console combo (Auto
  with what it gives / NES / Famicom / VS), a card per port (device combo Manette / Zapper /
  Rien, AUTO badge when the player did not choose, the source line, "Piloté par" with a button
  to the section that sets it: Joueurs for a controller, Accessoires for a Zapper), the Four
  Score row disabled with its reason, "Pourquoi ce choix" (the five sources, what each says of
  each port, the retained one marked, the VS. Zapper note), "Rétablir l'auto pour ce jeu".
  Without a game: one sentence, nothing editable.
- **Joueurs et manettes** (`player_choices`, `set_player`, `priority`, `move_priority`,
  `outside_priority`, `device_rows`): J1 and J2 combos (Auto with the pad it gives now, each
  connected pad, the pinned pad marked when unplugged, personne), the two checkboxes, the
  priority list with up/down arrows and "Priorité par défaut", the devices found (keyboard,
  pads, RawInput mice and guns) with type, role now (player, aims / fires the Zapper of port N
  of the game in play, shortcuts) and a Test button that shows the controls pressed on that
  device.
- **Touches des manettes** (`PadTab`, `PadScope`, `nes_rows`, `bind_nes_button`, `reset_tab`,
  `copy_type`): a tab per pad type in the mockup's order and the keyboard; "Réglages pour" (every
  pad of the type / one connected pad of it, whose changes are its exceptions, marked in the
  table); face layout; left stick as d-pad; the eight NES buttons with "Changer"; "Copier depuis
  un autre type"; "Rétablir les défauts Zaxnes" (for one pad: "Retirer les exceptions de ce
  pad"); the note that the other controls are shortcuts. The keyboard tab edits player 1's or
  player 2's set.
- **The simple capture** (`input/control_capture.rs`): `ControlCapture::new(CaptureDevice::
  {Keyboard, Pad(identity), PadType(type)})`, `update(seconds, keyboard, hub) ->
  CaptureStep::{Listening, Captured(control), Cancelled}`; what is held at the start is ignored
  until released, Escape or `CAPTURE_SECONDS` (5 s) without a control gives up and changes
  nothing (unlike the former window, which erased the binding as soon as its cell was clicked).
  `held_controls(device, keyboard, hub)`. While the window listens, and until the control that
  ended the capture is released, `DesktopInputSource::hold_for_capture()` keeps the game's
  actions, the bound commands and the keyboard shortcuts silent
  (`capture_in_progress()`, which the application now asks instead of the rebinding session
  alone).
- **Plumbing**: `UiFrame::keyboard` (the keyboard, for the captures and the device test);
  `RawMice::buttons(id)` (the buttons a device holds, nothing taken from its steps).
- Texts: 122 keys `controls.*` + `cmd.ui.show_controls`, English and French (the French ones
  written from Python with escapes, UTF-8).

Nothing was removed: the key-configuration window, the shortcuts' window, the Zappers' window,
the menu's port items and the options' Light gun button are all still there. The Accessoires
and Raccourcis sections only hold a sentence and the buttons that open those former windows.

What P5b must do:

1. **Accessoires**: the Zapper pages on the P2 model (mode, pad choice, axes by number with
   Detect and the live stick view, dead zone, speed, zone, triggers per action with the
   device-qualified capture, calibration of an absolute gun, the fullscreen test screen, the
   greyed step-2 block); then remove `zax_ui/light_gun.rs`, `UiState::light_gun`, the options'
   `Simple::LightGun` and `group.light_gun`.
2. **Raccourcis**: the page over `shortcut_table::table` (keyboard and pad columns, groups,
   search, Hotkey button combo, the moved state in the game in play), editing through the APIs
   listed in P4; then remove `zax_ui/shortcuts.rs` (`UiState::shortcuts`,
   `UiCommand::ShowShortcuts`, `Simple::Shortcuts`).
3. **The capture dialog** of the plan (any device, device tag, "already used: Garder et
   déplacer / Réessayer / Annuler", Hotkey held + control -> `with_hotkey(true)`), replacing the
   in-table capture of this half; `ControlCapture` is the base (it has no conflict check: a
   control bound to a NES button stays on the other button that had it, as in the former
   window).
4. **Redirect the old entry points**: `Command::ShowKeyConfig` (`tools.key_config`) opens the
   Controls window on "Touches des manettes" and `ui/key_config.rs` + `zax_ui/key_config.rs`
   go (the handheld's Controls screen still uses `key_config::set_of/begin`: P6); the menu's
   Port 1 / Port 2 items (`Command::SetPortType`, `choose_port_from_menu`) go or open "Ce jeu";
   update the options goldens and `EXCLUDED` if rows move.
5. The `--ui-shots` plan (`ui/shots.rs`, `Screen::Keys`) has no screen for the new window yet.

Choices made here, to confirm or change:

1. **The port combo has three entries and no "Auto" entry** (the mockup's): choosing a device is
   the player's choice even when it is what Auto gives (the badge goes); "Rétablir l'auto pour
   ce jeu" is the way back, for both ports and the console together.
2. **Four Score reason**: "Indisponible tant qu'un Zapper est branché" with a Zapper,
   "Indisponible dans cette version" otherwise (J3/J4 are out of the lot).
3. **Pinning a pad to a player takes it from the other player's pin**, who goes back to Auto
   (two pins on one pad would fight at every frame).
4. **"Tous les pads de ce type" can only be captured while a pad of that type is connected**
   (any of them is listened to); with none, "Changer" is greyed with a tooltip. Copy and the
   defaults work without a pad.
5. **"Copier depuis un autre type" copies the eight NES buttons and the left-stick option**,
   not the shortcuts nor the face-layout choice, and only between types with a mapping (a pad
   without a mapping has raw indices).
6. **Face layout and left stick belong to the type**: greyed while the settings are one pad's.
7. **The keyboard's role** in the device table: "Joueur N" for each player whose keyboard set
   binds a NES button (player one's only while the keyboard plays beside the pad or no pad
   plays), then "Raccourcis". Player two's default keyboard set binds none, so it shows
   "Joueur 1 · Raccourcis".
8. **The system mouse is not a row** of the device table (pads, keyboard, RawInput devices, as
   the mockup lists them); a Zapper on the system pointer shows on its port's card ("Piloté par :
   la souris").
9. **Showing "Joueurs et manettes" starts the RawInput reader** (`ZapperAimer::raw_mice`), which
   then runs until the program ends, as when a Zapper is set to a RawInput device.
10. **The open order**: from a game the window always lands on "Ce jeu", even when it was left
    on another section; without a game, on the overview.
11. `ui.show_controls` sits first in the Tools menu, before the key configuration and the
    shortcuts entries it will replace.

Open points:

- Not run in the real application nor with real devices: the window was only drawn through the
  headless Dear ImGui harness (every section, with and without a game, both languages, a device
  under test, a capture). Layout, wrapping and sizes (900 x 620, navigation 210) are untested by
  eye; no `--ui-shots` capture was made.
- The console mode's redirect on the desktop (`follow_desktop_request`) has no automated test
  (the front end needs a window); the handheld's own Controls screen is unchanged.
- The pad's Hotkey button can be captured as a NES button here (no special case yet): the P5b
  dialog should treat Hotkey held + control as a combination and never for the eight NES
  buttons.
- A pad of the scope that shares its identity with another pad (two identical pads) shows once.
- The test line of a RawInput device shows its buttons only (no movement).

### P5b The Controls window, second half (2026-11-30)

Commits: `caea54ab` (the capture dialog, the Accessories and Shortcuts sections, the fullscreen
screens, the texts), `19ccd5f3` (the Zappers' stop-gap window and the options' Light gun group
gone), `b4999065` (the keyboard shortcuts' window gone), `7e4e811c` (the key configuration
window gone, the menu's port items gone, `--ui-shots`, the tests), `cfcb2075` (clippy clean-up,
formatting, the pointer blocker), then the last clean-up and this entry. Tests: the plan's test
command plus `-p zax-gamedb -p zax-scripting`, 1974 passed, 0 failed (17 new in
`zax-app/tests/controls_sections_tests.rs`; `controls_window_tests` moved to the dialog;
`key_config_window_tests` became `handheld_control_rows_tests` without its window-drawing
test); clippy has no warning in the files of the window (the ones it still names nearby,
`zax_ui/mod.rs`, `menu_shortcuts.rs`, `handheld/options.rs`, `application.rs`, were there
before).

Where things are: the models in `ui/controls.rs` (`ControlsModel`) and its modules
`ui/controls/{capture,accessories,shortcuts}.rs`; the drawing in `ui/zax_ui/controls.rs` and
`ui/zax_ui/controls/{capture,accessories,shortcuts,aim_test}.rs`; the listening in
`input/control_capture.rs` (`DeviceCapture`).

What is done:

- **The capture dialog** ("Appuie sur une touche"), one for the whole window:
  `ControlsModel::begin(CaptureTarget, bindings, hub)` with `CaptureTarget::{Nes, Trigger,
  ShortcutChord, ShortcutKey, ShortcutPad}`. `DeviceCapture` listens to every device of its
  `CaptureSources` at once (keyboard as keys or as a key with Control/Alt/Shift, one pad, the
  pads of a type or every pad, the buttons of each RawInput device, the system mouse) and says
  which device the control came from (`Captured`). What is held when it opens is ignored until
  released; Escape or 5 s without a control gives up (a held Hotkey or modifier is not
  idleness). The pad's **Hotkey button is never the control**: for a pad shortcut, Hotkey held
  + control is bound `with_hotkey(true)`; for a NES button or a trigger the dialog says the
  Hotkey cannot be bound and a control pressed with it is taken alone. A pad without a mapping
  has no Hotkey button (its button 8 is a button).
  When the control is **already used**, nothing is bound and the dialog shows the device tag,
  the control and who has it, with "Garder et déplacer" (bind here, the others lose it),
  "Réessayer", "Annuler". Conflicts looked for: the other targets of the same binding set (NES
  buttons, shortcuts, bound commands; a combination and the control alone are different), both
  players' keyboard sets and the menu shortcuts on the same bare key, the menu shortcuts on the
  same chord, the other triggers of both Zappers. While the dialog is up, and until the control
  that ended it is released, the game and the shortcuts are silent (`hold_for_capture`), the
  window under it is greyed and stays behind.
- **Accessoires** (`accessories::draw`): tabs "Zapper (port 2)" and "Second Zapper (port 1)",
  one greyed line for the accessories that come later. Per Zapper, only what its mode uses: the
  mode combo with a line of explanation; for a stick: the pad combo ("Le pad du joueur N" with
  the pad it is now, each connected pad, a precise pad marked when unplugged), the two axis
  combos by number with names ("Axe 0 · stick gauche X" ... "Axe 5 · gâchette droite (R2)",
  plain numbers for a pad without a mapping), invert per axis, the live stick view (square,
  dead-zone circle, the point, bright once out of the dead zone), "Détecter : pousse vers la
  droite, puis vers le bas" (P2's `AxisDetection`, cancellable, stops when the pad goes), the
  dead-zone slider, the speed (relative only); for RawInput: the device combo (all, each device
  with its path as a tooltip, the chosen one marked when absent), "Calibrer (viser les 4
  coins)" for a precise device with "calibré / non calibré" and "Oublier", the note that an
  absolute gun always aims at the screen; the zone combo with its line (every mode but the
  system pointer); the sight; the actions table (Gâchette, Tir hors écran): up to two triggers
  each, shown as `[device tag] control` with "Changer" (the dialog), "Aucun", "Ajouter", and
  "Déclencheurs par défaut de ce mode" once the player chose some; "Tester en plein écran"; the
  greyed "Retours vers le pistolet (étape 2)" block (recoil, Hook Of The Reaper).
- **Fullscreen aim test** (`aim_test.rs`, `accessories::AimTest`): over the whole display, in
  place of the window. With a game: the game picture where its camera shows it
  (`AppHost::picture_point`, the projection the Zapper's sight uses), the rest dimmed; without:
  a neutral 4:3 frame. The frame, the sides the overscan cuts hatched, the four corners of the
  Zapper's zone, the sight, a green dot per shot (64 kept), and a strip: the Zapper, its mode
  and zone, trigger and off-screen states, the stick, the NES pixel aimed at, the shot count.
  The test aims with a sight of its own (`ZapperAimer::sample_with` on a separate aimer): the
  game's sight is not moved. Escape, or View + Menu held on a pad, leaves.
- **Calibration** (`accessories::CalibrationFlow`): a fullscreen screen with the four corners
  of the window, one bright at a time; the gun's left button on each records what it reports;
  `GunCalibration::new(corners, window rectangle)` is kept for the device
  (`set_gun_calibration`); four corners that enclose nothing start again with a line saying
  so; a device that reports no point of the screen is told. Escape or View + Menu gives up.
- **Raccourcis** (`shortcuts::draw` over `shortcut_table::table`): the Hotkey button combo
  (Guide, View, L3, none); the fixed-rule block and one line saying how the console menu opens
  as things stand (`MenuRule`); the pad column combo (each type, each connected pad; default:
  the type of player one's pad); the search box (name, key or button); "Disposition RetroArch
  par défaut"; the six groups, each a table Raccourci / Clavier / Manette, "(maintenu)" on the
  held ones, the fixed keys and the console's fixed buttons shown "(fixe)" with no button, a
  badge on the shortcuts an accessory moves: "Guide + R2 dans ce jeu" in the game in play,
  "Guide + R2 dans les jeux à Zapper" otherwise (worked out from a table with a Zapper on port
  2). Per cell: "Changer" (the dialog: a chord for a menu shortcut, a key for a shortcut of the
  bindings, a pad control alone or Hotkey + control), "Aucun", "Défaut" when it is not the
  default.
- **Removed**: `zax_ui/light_gun.rs`, `zax_ui/shortcuts.rs`, `zax_ui/key_config.rs`,
  `UiState::{light_gun, shortcuts, key_config}`, `ZaxUi::keys`, the options' Light gun group
  (`Simple::LightGun`, `OptionsGroup::LightGun`, `group.light_gun`) and shortcuts button, the
  menu's "Key configuration" and "Keyboard shortcuts" entries and its Port 1 / Port 2 submenus,
  the texts `zapper.*`, `setting.input.zapper_*`, `shortcuts.{open,title,help,...}`,
  `menu_shortcuts::{set_capturing, capturing}`. The options keep one way in: the "Controllers"
  tab, a sentence and the "Controls..." button. `EXCLUDED` and the options golden did not move
  (none of those were settings rows).
- **Routed**: `tools.key_config` (`Command::ShowKeyConfig`) opens the window on "Touches des
  manettes", `ui.show_shortcuts` on "Raccourcis" (both give way from the console mode like
  `ui.show_controls`); `emulation.set_port_type` stays a command (scripts, bindings, tests),
  with no menu entry: the port of a game is chosen in "Ce jeu".
- **`--ui-shots`**: the desktop plan photographs the six sections (`controles.png`,
  `controles-ce-jeu`, `-joueurs`, `-touches`, `-accessoires`, `-raccourcis`) in place of the
  key configuration window. A run of this build is in `G:/3DSen/tgt-controller/ui-shots-p5b/`
  (English, no game, no pad; made with `--userdata` on a scratch folder).
- `UiFrame::window_rect` (the window on the screen, for the calibration and the test of a gun
  that reports a point of the screen).

Choices made here, to confirm or change:

1. **The rows model of the old window moved, not deleted**: `ui/key_config.rs` is now
   `ui/handheld/control_rows.rs` (same types), because the console interface's Controls screen
   still lists its rows from it until P6. No desktop code uses it.
2. **`tools.key_config` and `ui.show_shortcuts` stay as commands** (a binding or a script that
   names them still works); only their menu entries and windows went.
3. **The bound commands have no editor any more**: the old window let any menu command be
   bound to a key or a pad button ("Menu commands" section). The Shortcuts page lists the menu
   shortcuts (keyboard only), the hotkeys and camera movements of the bindings (keyboard and
   pad) and the console's fixed buttons, as the mockup does. Command bindings already in
   `input.json` keep working and show as conflicts in the dialog, but cannot be created from
   the desktop window any more.
4. **"Garder et déplacer" empties the other binding** (the other button or shortcut is left
   with nothing); it does not swap the two.
5. **A trigger captured on the device that aims is bound to "the device that aims"**
   (`TriggerDevice::AimDevice`), so it follows a change of aiming pad or gun; on any other
   device, to that precise device (pad identity, RawInput path, "any keyboard", the system
   mouse). "The pad of player N" as a trigger device is only reached through the aiming pad.
6. **Trigger capture and the mouse**: with RawInput read (every mode but the system pointer),
   a click is taken from the RawInput device that made it (a precise mouse or gun); the system
   mouse is only what is captured where RawInput gives nothing (pointer mode, or not Windows).
   Only the left and right buttons of the system mouse are offered (the input layer reads no
   third one, P2's open point).
7. **The zone combo shows for the RawInput mode too**, with a line saying it only counts for a
   mouse that moves a sight; the sight checkbox is hidden for the system pointer (it has its
   cursor).
8. **Calibration needs one precise device** ("Tous les pistolets et souris" greys the button),
   uses the gun's left button as the shot, and its rectangle is the window's client area on the
   screen: calibrate in the window state (fullscreen or not) the gun is used in.
9. **The test screen does not pause the game** and does not switch the window to fullscreen: it
   covers the window. The game's own Zapper keeps being sampled under it (a relative RawInput
   mouse shared with the test moves both unevenly).
10. **"Disposition RetroArch par défaut"** sets `ui.key_layout` to RetroArch, empties
    `ui.shortcuts`, puts the shortcut keys of player one's keyboard set and the shortcut
    controls of the pad type shown back on their defaults. The NES buttons, the other pad
    types and the Zappers stay.
11. **The pad column of a type shows the moved state of the player whose pad is of that type**
    (player one's by default); the "dans les jeux à Zapper" badge assumes the main Zapper on
    port 2 and, without a pad, player one.
12. **The NES buttons table no longer shows an inline "press a control"** in its cell: every
    capture of the window is the dialog.

Open points:

- **Not run with real devices**: no pad, gun or RawInput mouse was used; the dialog, the
  detection, the calibration and the aim test were exercised through the headless Dear ImGui
  harness and fake devices only. The window was looked at through `--ui-shots` (English, empty
  state): the Accessories page in a stick or RawInput mode, the dialog, the test and the
  calibration screens have not been seen on screen. Sizes and wrapping are unverified by eye.
- A NES button or a pad shortcut bound on one of the **console's fixed buttons** (X default
  view, Y 2D, L2 camera memory, Guide) raises no conflict: those are not in the binding sets
  and cannot be moved.
- The aim test in a game frames the picture through the camera; for the system pointer, an
  absolute gun or the "whole window" zone it then shows "à travers la caméra" instead of the NES
  pixel (the camera ray of the game is not asked from the interface). The sight's place ignores
  the menu bar's height, as in game. In side-by-side 3D the framing is one eye's.
- The dialog shows the device tag and the control it received only when it has to ask; a
  control bound at once just closes it (the table shows the result).
- The shortcuts page has no per-pad "this pad only" marker on a cell that is an exception, and
  the Select + right stick combinations (REQ-INP-104) are still not rows.
- `text.rs` / `keys.rs` keep the texts of the old key configuration window (the console
  interface's Controls screen uses some): to prune in P6.
- SPEC-10 (REQ-UI-203, the key configuration window; the menu's port entries) is not updated.
- P6 (handheld / Android Controls screen) and P7 (libretro) are untouched.

### P6 The console interface's Controls screen (2026-12-01)

Commits: `769f200c` (the screen, its model, the old rows model and its texts gone, the tests),
`3d9a6123` ("Auto: pad", the glyph test), `20b401bc` (names of the RawInput devices),
`e766e351` (the devices table of the window), then this entry. Tests: the plan's test command
plus `-p zax-gamedb -p zax-scripting`, 1978 passed, 0 failed (9 new in
`zax-app/tests/handheld_controls_tests.rs`, 1 in `ui/fonts.rs`, 1 in `input/raw_names.rs`;
`handheld_control_rows_tests.rs` is gone with the model it tested, `handheld_ui_tests` lost its
capture test, redone on the new screen, `soft_reset_loop_tests` reads the shortcuts table);
clippy has no warning in the files of the screen (those it still names in
`handheld/mod.rs`, `handheld/options.rs` and `handheld/draw.rs` were there before).

Where things are: the model in `ui/handheld/controls.rs` (`ControlsScreen`, no GPU needed), the
drawing in `ui/handheld/draw.rs::draw_controls`. It owns a `ControlsModel` (`ui/controls.rs`),
the same the desktop's window has, and only calls the P1 to P5 functions: nothing of the model
was written twice.

What is done:

- **One screen**, behind the Controls row of the console interface's options (from the list of
  games or from the in-game menu): a first list names the five sections (the game in play
  beside "This game"); A opens a section, B comes back on its row, B again goes back to the
  options. A section is a list of rows: Up/Down select, Left/Right step a value ("< value >",
  which the pointer and a finger step by its halves), A changes, opens or captures, X empties,
  Y puts the default back. The explanation of the selected row (the window's help lines and
  tooltips) is shown under the list, and the hints at the bottom say what each button does on
  that row.
- **This game** (`Page::Game`): the console (Auto with what it gives, NES, Famicom, VS), each
  port's device with the AUTO mark and its source under the list, "Port N driven by" (A opens
  the section that sets it), the Four Score with its reason, "Why this choice" as a list of its
  own (`Page::Why`: the five sources as titles, both ports under each, the retained one
  marked, the VS. Zapper note), "Back to automatic for this game" (dimmed while nothing was
  chosen). Without a game: one line saying so.
- **Players and controllers**: player 1 and 2 (Auto with the pad it gives, each connected pad,
  nobody), "The keyboard also plays player 1" only where a keyboard is read, the pause on an
  unplugged pad, the priority of the pad types (Left or A raises a type, Right lowers it, the
  selection follows; "Default priority" once it was changed), the devices found with their
  role.
- **Controller buttons**: the pad type (first shown: the type of the pad that plays; the
  keyboard tab only where a keyboard is read), "Settings for" (every pad of the type / one
  connected pad, whose changes are its exceptions, marked), the face layout and the left stick
  (dimmed when the settings are one pad's or the type has no mapping), the eight NES buttons
  (A captures), "Copy from another type" (Left/Right choose, A copies), the defaults of the
  type or the exceptions of the pad removed.
- **Accessories**: Zapper (port 2) / Second Zapper (port 1), then only what the aim mode uses:
  the mode; for a stick the pad, both axes by number with their names, an inversion row for
  each, "Detect the axes" whose value is the stick as it reads now (the live view, as
  numbers) and the step of the detection while it runs, the dead zone (2 % a press), the speed
  (relative only); for RawInput the device, the calibration and "Forget the calibration"; the
  zone, the sight; the triggers of each action (A captures, X removes, "add" while there are
  fewer than two), the default triggers of the mode, "Test in full screen" (the window's own
  screen, which the menu button also leaves), and the step-2 line greyed.
  **RawInput is only offered on Windows** (`aim_modes`: or when the Zapper is already on it);
  on Android the system pointer mode is the finger, which is what its help line says.
- **Shortcuts**: the Hotkey button (with the fixed rule and how the console menu opens now
  under the list), the pad column (a type, a connected pad), then the six groups: each
  shortcut with its pad controls, "(held)", "(fixed)" for the console's own buttons (dimmed),
  "(moved)" on those an accessory moves, the full badge ("Guide + R2 in this game" / "in Zapper
  games") and, where a keyboard is read, its keys under the list. A captures the pad control
  (Hotkey held + control is a combination), X empties it, Y puts the default back.
- **The capture** is the window's (`ControlsModel::begin`, `DeviceCapture`): its message takes
  the place of the list (what is bound, the seconds left, what is listened to, the Hotkey
  line); a control someone else has shows who, and A is "Keep and move", X "Try again", B
  "Cancel". While it listens no button of the screen acts; the menu button gives it up, except
  when Guide is the Hotkey of a combination being captured (then only the 5 s wait, or Escape).
  The press that ends a capture is not a press of the screen, and the game and the shortcuts
  are silent until it is released (`hold_for_capture`), as for the window.
- **Gone**: `ui/handheld/control_rows.rs` (the rows model of the old key configuration window)
  and its tests; the texts nothing uses any more (`keys.section.*`, `window.key_config`,
  `column.{action,keyboard,gamepad}`, `button.{stop_binding,reset_bindings}`,
  `hint.{press_a_control,click_a_cell}`, `value.no_gamepad`, `handheld.controls.player`,
  `menu.port*`) with their `keys.rs` constants and `text.rs` functions; the hints of the old
  screen in `handheld/layout.rs`. `RebindingSession` stays in the input layer (its SPEC-08 tests
  are in `input_binding_tests`), with no interface using it any more.
- 26 texts `controls.handheld.*` in both languages; the rest are the window's.

The three fixes asked during the phase (owner's screenshot of the window):

1. "Auto ? Xbox 360 Controller": the arrow of `controls.player.auto` is not in the font atlas
   (`fonts.rs::GLYPH_RANGES`); it is "Auto: pad" / "Auto : pad" now. It was the only such
   character of the controls' texts; a test (`fonts.rs`) checks every `controls.*` and
   `notice.*` text against the ranges baked.
2. A RawInput device without a product name was shown by its path. `input/raw_names.rs`:
   "Mouse or touchpad (PS/2)" for the ACPI `PNP0F..` devices, "RawInput mouse n" for the others
   (n: the rank among the nameless ones), "RawInput mouse" for one that is unplugged; used by
   the devices found, the device combo of a Zapper, the device tags of the triggers and of the
   capture dialog, and the notices. The path is the tooltip of the name in the devices table
   (it already was in the combo).
3. The devices table: type, role and Test columns as wide as what they hold, the name takes the
   rest of the width and wraps.

Choices made here, to confirm or change:

1. **The console mode of the desktop shows this screen** instead of leaving for the window (the
   P5a behaviour). The console mode is the pad's interface (a television, a pad in hand): being
   thrown to a mouse-and-keyboard window by one row was the only place where it gave way.
   The window is still one press away: the sections' list has a sixth row there, "Controls
   window of the desktop...", which does what the Controls row did (`DesktopRequest::Controls`).
   `tools.key_config`, `ui.show_controls` and `ui.show_shortcuts` still open the window.
2. **The keyboard is read-only on this screen**: the keys of a shortcut are shown, the
   keyboard tab of the buttons captures a key (it is there where a keyboard is read), but the
   shortcuts' keys are changed in the window. "Where a keyboard is read" is
   `UiFrame::keyboard.is_some()`, which the application always gives today: see the open points.
3. **No device test and no search** on this screen: the pad that would be tested is the one
   that goes through the list, and a search needs a keyboard.
4. **The pointer never is the captured control here** (a click or a tap selects rows and
   hints), so a mouse button cannot be given to a trigger from this screen; a RawInput device's
   button can (it is read apart from the pointer).
5. **AUTO, "(exception)" and "(moved)" are written after the value** ("< Zapper > AUTO"): the
   list's badges are fixed texts, and the value has to start with "<" for the pointer.
6. **Destructive rows act on one press** (defaults of a type, exceptions removed, back to
   automatic, default priority, default triggers), as the Reset row of the options does.
7. **A row that cannot be changed stays selectable, dimmed, and says why** under the list (no
   pad of the type connected, belongs to the type, nothing chosen, fixed button).
8. `HandheldUi::draw` takes the frame mutably now (the aim test samples the Zapper).
9. A nameless RawInput device that is unplugged loses its rank ("RawInput mouse"), the list
   that ranks them no longer holding it.

Open points:

- **Not built or run on Android, nor on a handheld, nor in the running application**: only the
  automated tests ran (the models, and every list, the capture and the aim test drawn through
  the headless Dear ImGui harness at 640x480, 720x480 and 720x720 in both languages). Layout
  by eye, the wrapping of long values on a 640 px screen, the note's room under long lists and
  the feel of the capture with a real pad are unverified. No `--ui-shots` run: the handheld
  plan still photographs the screen once (its sections' list), not each section.
- **Android**: nothing Android-specific was written. A touch-only device (no pad in the hub)
  can set everything but cannot capture a NES button or a pad shortcut (the virtual pad is not
  a pad type, P1's open point): those rows are dimmed with "No pad of this type is connected".
  Whether the application gives a keyboard on Android (and so shows the keyboard rows there)
  was not checked on a device.
- The aim test and the calibration are the window's screens: their strip still says "Escape,
  or View + Menu on a pad"; on this screen the menu button leaves too. View + Menu held one
  second is also the exit combination of a handheld: a short press leaves the test first.
- The device rows of "Players and controllers" do not show the path of a RawInput device (the
  note under the list holds its type).
- The U+2212 minus sign of a few older texts (`cmd.audio.volume_down`, the bend and speed
  details) is not in the font atlas either: outside this lot, not touched.
- SPEC-10 (the handheld Controls screen, REQ-UI-203) is not updated.
- P7 (libretro) is untouched.

### P7 libretro (2026-12-01)

Commits: `5babb925` (the ports' resolver in its own crate), `cb048a18` (the core's ports, the
light gun, the tests), then the README and this entry. Tests: the plan's test command plus
`-p zax-gamedb -p zax-scripting -p zax-ports`, 1994 passed, 0 failed (15 new in
`zax-libretro/tests/port_tests.rs`, 1 in `zax-libretro/src/ffi.rs`; the two of
`game_ports.rs` moved with it to `zax-ports`); clippy on `zax-libretro` and `zax-ports` has no
new warning (the one it names, `profiles.rs:208`, was there before).

What was already there before this phase (lots LIBRETRO / LIBRETRO-MORE): two device types per
port (NES pad, Zapper as the plain `RETRO_DEVICE_LIGHTGUN`), `retro_set_controller_port_device`,
the light gun read per port (`SCREEN_X/Y`, `IS_OFFSCREEN`, `TRIGGER`, `RELOAD`), its place
mapped to the NES pixel through the part of the picture shown (the overscan cut) in 2D and
through the camera in 3D (`ThreeD::aim`, `zax_render::zapper::try_aim_bent`, each eye in side
by side), the crosshair option (`zaxnes_zapper_crosshair`). No pointer path
(`RETRO_DEVICE_POINTER`) ever existed, so there is none to keep. P7 adds Auto, Nothing, the
automatic choice, the profile's request, and the tests.

What is done:

- **`zax-ports`**, a new crate: the P3 resolver moved as it was (`PortSource`, `PortInputs`,
  `PortPlan`, `resolve`, `core_type`, `device_of`, `is_japanese`, the VS. Zapper note of P4).
  It depends on `zax-core-api`, `zax-gamedb`, `zax-nes` and `zax-settings`, which the libretro
  core already had; `zax_app::emulation::game_ports` is now `pub use zax_ports::*`, so nothing
  of the application changed. Neither `zax-gamedb` nor `zax-core-api` could hold it (it needs
  `zax_nes::vs::VsWiring` and `zax_settings::games::GamePorts`).
- **Devices per port** (`zax-libretro/src/ports.rs`, `PORT_DEVICES`, declared by
  `ffi::declare_controllers`): **Auto** = `RETRO_DEVICE_JOYPAD` (what a frontend plugs into a
  port nobody chose a device for, hence the default), **NES pad** =
  `RETRO_DEVICE_SUBCLASS(JOYPAD, 0)` (`0x101`), **Zapper** = `RETRO_DEVICE_SUBCLASS(LIGHTGUN, 0)`
  (`0x104`), **Nothing** = `RETRO_DEVICE_NONE` (the core's `ControllerPortType::Empty`).
  `ports::choice_of(device)` turns the frontend's device into the *player's choice* of the
  resolver (`None` for Auto); a plain light gun (`4`, what the core declared before, which a
  frontend's saved setting may still hold) is still the Zapper; a device the core never
  declared leaves the port on Auto.
- **`retro_set_controller_port_device`** -> `Core::set_port_device(port, Option<PortDevice>)`,
  in force at once, during play too (the frontend's choice is also kept for the next game
  loaded, as before). `Core::port_plan()` is the application's plan (`zax_ports::resolve`):
  the frontend's device > the VS. System cabinet (two controllers, a gun cabinet included, with
  P4's note) > `zax_gamedb::expansion(data_crc)` (Zapper on port 2, two Zappers) > the 3dSen
  profile's `Setting:SetInputType` > two controllers. `Core::port_types()`, `zappers()` (now
  read from the console's ports), `chosen_devices()`. The frontend's log says it at each load
  ("port 1: NES pad (the game database), port 2: Zapper (the game database)").
- **The profile** (the core runs the 3D profiles' scripts): `Setting:SetInputType` used to plug
  the console's ports straight away. It is now recorded (`ThreeD::ports_asked`) and only plugs
  the ports no stronger source holds (`ThreeD::set_port_locks`, the plan's `locks()`), as the
  application's session does; `Setting:GetInputType` reads the device really plugged.
- **A state** carries the port types of when it was made (rewind, run-ahead, a slot): after
  `Core::load_state` the ports are put back as the plan gives them now.
- **The light gun**: `ports::Gun { x, y, offscreen, trigger, reload }` (`point()`, `pulls()`),
  read per port by `ffi::aim_zappers` with the base class `RETRO_DEVICE_LIGHTGUN`. `SCREEN_X/Y`
  (-0x7fff to 0x7fff of the game's viewport) is 0 to 1 across the picture the core shows, which
  in 2D is the console's picture less the sides the overscan options cut
  (`Core::shown_area`): the NES pixel is `left + floor(x * width shown)`, so the viewport's
  corners are the first and last pixels shown. One fix: the far edge (0x7fff) gave the pixel
  past the last one (256, 240), it is now the last pixel shown. `IS_OFFSCREEN` or `RELOAD`: no
  light; `RELOAD` also pulls the trigger (a shot off the screen); the AUX buttons, Start,
  Select and the gun's d-pad are not read. In 3D nothing changed: the same 0 to 1 point goes
  through the camera (and through the eye it falls in, side by side), and the crosshair is
  drawn at that point. `Core::zapper_aim(port)` gives the NES pixel aimed at (tests).
- **No core option added, no hotkey**: the crosshair option already existed; the aim zone of
  the application (visible picture / whole picture / window) has no meaning here, the
  frontend's viewport being the visible picture.
- README of the core: the four devices and what Auto follows.

Choices made here, to confirm or change:

1. **Auto is the plain RetroPad's identifier** (`RETRO_DEVICE_JOYPAD`), not a subclass: a port
   the player never touched is then on Auto with no setting to change. The side effect: a
   frontend setting saved as "RetroPad" by an older build of the core now means Auto (Duck Hunt
   gets its Zapper on port 2 where it had a pad). FCEUmm does the same, from memory (not
   checked against its source here).
2. **The frontend's device is the resolver's "player" source**: it wins over the cabinet, the
   database and the profile, port by port. There is no per-game memory in the core: the
   frontend keeps its device per core, per content folder or per game (its own overrides).
3. **A VS. Zapper cabinet keeps two controllers on Auto** (P4's rule, same function); "Zapper"
   chosen in the frontend still plugs the NES Zapper, which such a game does not read.
4. **The console of the plan is not used** by the core (`japanese: false`, no console choice):
   it changes nothing in this lot beyond the VS wiring, which the image decides.
5. **A Zapper game of the database loses player two's pad on Auto** (P3's choice 3: Bayou
   Billy, Operation Wolf...): "NES pad" on port 2 in the frontend gives it back.
6. `zax-ports` rather than a module of `zax-gamedb`: the database crate stays free of
   dependencies.

Open points:

- **Not run in RetroArch or any frontend** (none can be driven from here): the Device Type
  list as the frontend shows it, the subclass identifiers accepted and saved, whether the
  frontend serves the light gun of a port left on "Auto" (the RetroPad) without the player
  choosing "Zapper" for it (not verified in RetroArch's source or documentation; if it does
  not, the player has to choose "Zapper" for the port, which works either way; the mouse or
  gun of port 2 is the frontend's setting), a real gun (Sinden, GUN4IR), the touch screen as a light gun, the crosshair on
  screen. Only the automated tests ran: the core's functions, and the C entry points
  (`declare_controllers`, `retro_set_controller_port_device`, the light gun through an
  `input_state` callback) with a test's own frontend callbacks.
- The frontend is not told what Auto chose other than by the log: its Controls menu still
  shows "Auto" (libretro has no way to push a device back to the frontend). A notification on
  screen ("Duck Hunt: Zapper on port 2") could be added with `SET_MESSAGE`; not done.
- No `RETRO_DEVICE_POINTER` or mouse fallback: a frontend that maps no light gun for a port
  gives a Zapper that never sees light. RetroArch maps the mouse and the touch screen to its
  light gun itself.
- A Famicom 3D System game shown as its two eyes side by side (2D, `zaxnes_sbs_famicom`) takes
  the gun's place across the doubled picture: no such game uses a Zapper.
- With an HD pack the aim is still read in NES pixels (as before); the crosshair is not drawn
  on the pack's picture (as before).
- The input descriptors still name the eight pad buttons of both ports whatever the device,
  and name no light-gun control.
- `zaxnes_libretro.info` is untouched (`display_version` is bumped at release time only).
- The Android, web and Linux builds of the core were not built here (Windows only).

### Signatures: pad signatures in the priority list (2026-12-02)

Commits: `83c89a81` (what the system says of each pad, the SDL device tied to its XInput slot),
`288ae65a` (the list of entries, the criteria, "never reached", `input.json`), `4dc27781` (the
window's list and Advanced area, the console screen, the texts, `pad_probe`, the tests), then
this entry. Tests: the plan's test command plus `-p zax-gamedb -p zax-scripting -p zax-ports`,
2024 passed, 0 failed (18 new in `zax-app/tests/pad_signature_tests.rs`, 10 in `zax-platform`
`input/pad_facts.rs`, 1 in `pad_type.rs`; one assertion of `handheld_controls_tests` follows the
new read-only row). Clippy has no warning in the files touched.

The owner's rule is the model: **the priority list is read top to bottom and the first entry
that matches a pad takes it**. An entry is a pad type or a signature.

What exists now:

- **Facts** `zax_platform::input::PadFacts` (`input/pad_facts.rs`): name, SDL vendor / product /
  revision, GUID, path, mapped, pad type, SDL player index, and `xinput: Option<XInputFacts>`
  (slot, sub-type, real ids, `probably_virtual`). What the system did not give is `None` (an
  empty GUID), never a zero: SDL ids both zero are unknown ids. `GamepadDevice::facts()` gives
  them (default: name, mapping and type only, so every other device and every fake pad of the
  older tests is unchanged); the SDL pads fill them when the hub reopens its devices. Tests
  inject them: `FakeGamepad::with_facts(&facts)` in `tests/common`, the facts built with
  `PadFacts::from_sdl` and `pad_facts::link_xinput(&mut pads, &[XInputSlot { .. }])`.
- **SDL device -> XInput slot** (`pad_facts::link_xinput`, documented at the top of the file;
  checked against the SDL 2.26.4 sources the build bundles):
  1. SDL's own XInput backend: byte 14 of the GUID is `'x'` (byte 15 the sub-type), the path is
     `XInput#<slot>`, and `SDL_JoystickGetDevicePlayerIndex` is the XInput user index
     (`WINDOWS_JoystickGetDevicePlayerIndex`). The slot is exact (the path first, the player
     index otherwise).
  2. Any other SDL driver (RAWINPUT, which is what SDL 2.26 uses for Xbox pads by default, and
     HIDAPI: their player index says nothing of XInput, `RAWINPUT_JoystickGetDevicePlayerIndex`
     returns -1 or SDL's own numbering): by the USB ids, when as many mapped SDL pads as XInput
     slots report the same real vendor and product and those slots have one sub-type. One pad:
     the slot number is known. Several identical pads: sub-type and ids known, slot number
     unknown (`slot: None`).
  Anything else stays unknown (`xinput: None`): a slot whose real ids the hidden call did not
  give and that SDL reads through RAWINPUT cannot be tied.
  `probably_virtual` is `Some` only when the slot's ids are known: the Xbox 360 ids
  (`045E:028E`) while another SDL pad with known ids that is not one is plugged in.
- **Signature** `zax_app::input::pad_signature`: `PadSignature { name, criteria }`,
  `SignatureCriteria` (SDL vendor, product, revision; SDL name contains, ignoring case; GUID
  equals or contains; XInput real vendor, real product, sub-type; probably virtual yes / no).
  All the criteria set must match, each against a known fact; a signature without a criterion
  matches no pad. `PriorityEntry::{Type, Signature}`, `rank_of(entries, device)` (the first
  entry that matches), `normalised`, `never_reached`.
- **Bindings**: `InputBindings::auto_entries()` (the mixed list), `set_auto_entries`,
  `default_auto_entries()`; `auto_priority()` still gives the pad types alone (now a `Vec`) and
  `set_auto_priority(types)` still sets a list of types (it drops the signatures: only the
  former tests and "no list" use it). `GamepadAssignment::assign_by_priority` ranks each free
  pad by `rank_of`.
- **`input.json`** (schema 2, nothing else changed): an entry of `autoPriority` is a string (a
  pad type, as before) or an object: `signature` (its name) and the criteria set, all optional:
  `sdlVendor`, `sdlProduct`, `sdlRevision`, `xinputVendor`, `xinputProduct` (four hexadecimal
  digits, `0x` accepted on reading), `nameContains`, `guidEquals` or `guidContains`,
  `xinputSubType` (its XInput name, a number for a sub-type without one), `probablyVirtual`.
  A file without objects reads as before; a criterion that cannot be read is not set; a
  signature left without any is dropped.
- **Window**, "Joueurs et manettes" (`ui/controls/signatures.rs` the model,
  `ui/zax_ui/controls/signatures.rs` the drawing): the priority list shows every entry with its
  arrows; a signature shows "Signature : name", its criteria in one line, "Modifier" and
  "Supprimer"; an entry never reached shows "jamais atteinte : <entree> au-dessus l'attrape"
  in orange. Under it the area "Avance : signatures de pad" (open from the start once a
  signature exists): what a signature is, the combo of the detected pads (two identical pads
  are two lines), every fact of the one chosen ("inconnu" for what is not known), "Creer une
  signature". The draft: the facts of the pad, the name, a tick and a value per criterion
  (prefilled from the pad), "Correspond maintenant a : ..." (the connected pads the ticked
  criteria match, live) or why it cannot be kept (no name, nothing ticked, an id that is not
  hexadecimal), "Inserer en haut de la liste" / "Enregistrer" (an edited signature stays at its
  rank), "Annuler". "Priorite par defaut" puts the types back in the device's order and keeps
  the signatures, on top.
- **Console screen**: the priority rows show the signatures ("6. Signature: name"), Left /
  Right move them, X deletes a signature (a hint says so; a pad type is not deleted), a row
  never reached has the badge "JAMAIS ATTEINTE" and its note says who catches it and what the
  signature asks. A read-only row "Signatures de pad: n dans la liste" says they are created in
  the Controls window of the desktop version.
- **`pad_probe`** prints, after the SDL joysticks and the XInput slots, which SDL device goes
  with which slot as the program ties them. Run here with one pad: "Xbox 360 Controller"
  (`045E:028E`, SDL RAWINPUT driver, GUID byte 14 `r`, player index 0) tied to slot 1 by its
  ids, type Xbox, not virtual.
- Texts: 59 keys (`controls.signature.*`, `controls.criterion.*`, `controls.fact.*`,
  `controls.priority.{signature,never,never.badge}`), English and French; `controls.priority`
  now reads "Priority of the pads" and its help says the list is read from the top.

Choices made here, to confirm or change:

1. **A signature only ranks.** The pad plays with the bindings of its pad type and its own
   exceptions; a signature has no binding set (a set per signature would need a third layer
   between the type and the pad in the bindings, the schema and the "Touches des manettes"
   tabs). Its only effect is who is player one and two under Auto.
2. **A mapped pad XInput serves is typed "Xbox / XInput"**, whatever its name (an 8BitDo pad in
   its XInput mode read through RAWINPUT was Nintendo by its name; it is Xbox now, which is
   what the type's label says and what its buttons are numbered like). This is also what makes
   the "never reached" rule sound for XInput criteria. A pad `input.json` already remembers
   under another type keeps the bindings of that type (the bindings never re-type a known
   pad): only its rank in the list and its type in the devices table follow. To check on a
   real 8BitDo pad.
3. **"Never reached" is only said when certain** (`never_reached`): a signature is flagged
   when a signature above asks nothing it does not ask at least as strictly, or when every pad
   type its pads may have is an entry above. An XInput criterion leaves one type (Xbox), so
   such a signature under "Xbox / XInput" is flagged, with that entry named. A signature
   without an XInput criterion may match a raw joystick (no criterion tells a mapped pad) or a
   pad XInput serves, so it is flagged only when the unmapped type and Xbox are above too: a
   signature by SDL ids placed under "PlayStation" is in practice useless and is **not**
   flagged. Adding a "mapped: yes / no" criterion would let the rule say it; not done (not in
   the list of criteria asked).
4. **One list, not two**: the mixed list is the priority list of the section, not a second
   copy inside "Avance"; "Avance" holds the creation. The draft is drawn under the area even
   when it is folded, so that "Modifier" always shows something.
5. **A signature lives in the list**: deleting its entry deletes it; there is no separate
   store of signatures out of the list. Names need not be unique.
6. **Prefill**: the values of every criterion are the pad's; ticked by default are SDL's vendor
   and product when SDL reports them, else the slot's real vendor and product, else the
   sub-type, else the name.
7. **Moving or deleting an entry gives up the draft** being edited (its rank would be stale).
8. **Creation is desktop-only**; the console screen moves, deletes and warns.

Open points:

- **Real hardware**: only one pad was at hand (the probe's line above). Not checked: SDL's
  XInput backend path (it is only used when SDL's RAWINPUT driver is off or fails), a DS4 with
  DS4Windows / Steam Input and its virtual pad ("probably virtual" yes), a hidden physical pad
  (HidHide: no other pad is seen, so the virtual pad is not flagged), two identical pads, an
  arcade stick or a wheel sub-type, an 8BitDo pad in XInput mode (choice 2), Linux and Android
  (no XInput: the XInput criteria never match there, the SDL ones do). `pad_probe` shows what
  the program would tie.
- The window was drawn through the headless Dear ImGui harness only (both languages, the list,
  the area, a draft from each kind of pad, an edited one, a draft that cannot be kept); sizes
  and wrapping are unverified by eye, no `--ui-shots` capture was made.
- Two identical pads still share one identity for the assignment (P1, choice 7): a signature
  that matches one of them and not the other ranks that one, but the player holds "the
  identity", so which of the two plays is still the first found.
- A pad that holds a player is not taken from it by a pad of a higher entry plugged in later
  (P1's rule, unchanged), and the pad a player used last comes back first at start-up: a new
  signature shows its effect when the pads are given again (next start, or the pad replugged).
- The facts are read when a pad is plugged or unplugged; "probably virtual" is therefore as of
  the last change of the pad list.
- SPEC-08 / SPEC-09 are not updated for the entries of `autoPriority`.
