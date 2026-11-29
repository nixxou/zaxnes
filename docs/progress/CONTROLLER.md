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
