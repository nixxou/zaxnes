# Lot WIIMOTE: native Wii Remote support (owner request, 2026-12-04)

Plan only, nothing built yet. The owner wants the Wii Remote handled by Zaxnes itself, without a
third-party program feeding vJoy, ViGEm or raw input: as a pad, as a Zapper with real IR aiming
(the OpenFIRE emitter layouts he uses), later as a Power Glove; and, as in Dolphin, over a
Bluetooth adapter in passthrough so that the remote stays paired when going from Dolphin to
Zaxnes. SDL 2.26.4's Wii driver is not used (off by default, no IR camera, no aiming).

Branch `feat/wiimote`, worktree `G:/3DSen/wt-wiimote`, made from `feat/controller` at be6a43c4
(owner, 2026-12-04): the pad types, the priority list, the Zapper page and the pad lights are its
base; rebase on `dev` once `feat/controller` is merged. Target dir `G:/3DSen/tgt-wiimote`, TMP
`G:/3DSen/tmp-build`. Other environment and commit rules: as `CONTROLLER.md`.

## References read (2026-12-04) and their licences

| Source | What it gave | Licence |
|---|---|---|
| WiiBrew wiki, `Wiimote`, `Wiimote/Extension_Controllers` | protocol, IR init, extensions, pairing, -TR | CC BY-SA (facts only) |
| Dolphin `IOS/USB/Bluetooth/BTReal.cpp`, `LibUSBBluetoothAdapter.cpp` | passthrough, link keys | GPL-2.0-or-later |
| Dolphin `HW/WiimoteReal/IOWin.cpp` | Windows HID path, pairing passkey | GPL-2.0-or-later |
| libogc `lwbt/` (`bte.c`, `hci.c`, `l2cap.c`, `physbusif.c`) | HCI bring-up and Wiimote accept flow of the real Wii | BSD-style / zlib |
| OpenFIRE firmware `libraries/OpenFIREPosition/` (`OpenFIRE_Square.cpp`, `OpenFIRE_Perspective.cpp`) | square layout, point ordering, 4-point homography | LGPL-2.1 |
| Gunmote `Input/WiiProvider/Pointer/ScreenPositionCalculator.cs`, `WiimoteControl.cs` | one bar, diamond, square modes | GPL |

All may be read (clean room only for incompatible licences). Not yet read: OpenFIRE's call site
of `warp()` and its calibration storage (`OpenFIREprefs.cpp`), `DFRobotIRPositionEx.cpp`
(sensitivity values), Gunmote's square branch past its start (`Warper.cs` is not in the repo),
lwBT `hci.c`/`l2cap.c` past 40 k characters, libogc `wpad.c`.

## Architecture

Three layers, each testable alone:

1. **Transport** (zax-platform, `input/wiimote/transport/`): moves raw HID reports.
   - `windows_hid`: a remote paired in Windows, opened as a HID device. Dolphin `IOWin.cpp`:
     writes with `WriteFile` minus the leading HID byte, reads prefixed with `0xA1`; a status
     request (0x15) tells a live remote; the Microsoft stack can fail writes with
     `ERROR_OPERATION_ABORTED` (Windows 11) and the DolphinBar with `ERROR_GEN_FAILURE`.
   - `passthrough`: a dedicated Bluetooth USB adapter (WinUSB or libusbK through Zadig, as for
     Dolphin), driven by our own minimal stack (below). Needs a USB library dependency: owner
     approval before download.
2. **Protocol** (zax-platform, `input/wiimote/`): one remote over any transport. Report mode,
   status, memory reads and writes, LEDs, rumble, IR camera, accelerometer calibration,
   extensions (Nunchuk, Classic, Classic Pro, MotionPlus later), -TR quirks. Pure state machine
   fed with bytes: unit-tested with recorded reports, no hardware.
3. **Uses** (zax-app): the remote as a `GamepadDevice` (pad type Nintendo, held sideways or with
   an extension), as a Zapper aim source, later as a Power Glove source.

## Protocol facts (WiiBrew)

- HID over L2CAP: control PSM 0x11, data PSM 0x13; authenticate before opening 0x13 (a -TR
  powers off otherwise). Output reports: 0x10 rumble, 0x11 LEDs (bits 4-7), 0x12 data mode (bit
  2 continuous), 0x13 IR enable, 0x15 status, 0x16 write (21 bytes), 0x17 read, 0x1A IR enable 2;
  bit 0 of every output report is rumble. Input: 0x20 status, 0x21 read data, 0x22 ack,
  0x30-0x3F data.
- IR camera init: 0x04 to 0x13, 0x04 to 0x1A, 0x08 to 0xB00030, sensitivity block 1 (9 bytes) to
  0xB00000, block 2 (2 bytes) to 0xB0001A, mode to 0xB00033, 0x08 to 0xB00030; about 50 ms
  between steps. Modes: basic 1 (10 bytes for 4 points), extended 3 (3 bytes a point, with size),
  full 5. Extended (report 0x33: buttons, accelerometer, 12 IR bytes) is enough for aiming.
  Camera 1024x768, 4 points, about 100 Hz.
- Accelerometer calibration in EEPROM 0x16 (zero g) and 0x1A (one g), mirrored at 0x20/0x24.
- Extensions: 0x55 to 0xA400F0, 0x00 to 0xA400FB, then 6 id bytes at 0xA400FA. Nunchuk
  `0000 A420 0000`, Classic `0000 A420 0101`, Classic Pro `0100 A420 0101`, MotionPlus at
  0xA60000 (`... 0405` active).
- Pairing PIN: the host address bytes for a SYNC bond, the remote's for 1+2. Dolphin passes the
  raw address bytes (in "reverse of display order") without reordering: check on hardware.
  A bonded remote pages its saved host on any button press.

## Passthrough stack (from lwBT and Dolphin)

- USB: HCI commands by control transfer (class, device, request 0 per Dolphin; 0x20 per
  libogc's IOS path), events on interrupt 0x81, ACL in bulk 0x82, ACL out 0x02.
- Bring-up (libogc `bte.c`): Reset, Read Buffer Size, Read BD_ADDR, Read Local Version/Features,
  class of device, local name, PIN type, page timeout, Write Scan Enable (page scan so bonded
  remotes reconnect; inquiry for SYNC).
- Accept the remote's connection, request authentication, answer Link Key Request from our
  store (or PIN Code Request with the address on a SYNC), then L2CAP 0x11 then 0x13 listeners;
  keep the link key from Link Key Notification.
- **Pairings shared with Dolphin**: Dolphin keeps the link keys in its own config
  (`MAIN_BLUETOOTH_PASSTHROUGH_LINK_KEYS`, "MAC=hex,...") and rewrites them into the adapter
  (Delete then Write Stored Link Key) on every HCI reset, because some adapters forget them.
  Zaxnes does the same with its own store, and imports Dolphin's keys at first use (read
  Dolphin's config; the adapter's stored keys as a fallback with Read Stored Link Key). A remote
  bonded in Dolphin then reconnects to Zaxnes on the same adapter without a new SYNC, and the
  other way round once Zaxnes writes back what it learnt. One program at a time owns the
  adapter.
- Adapters (Dolphin wiki): CSR8510 (0A12:0001) mostly works; Broadcom BCM2070 Foxconn, Realtek
  RTL8822CE/RTL8852AE fail; the Wii's own module (057E:0305) is the reference; the DolphinBar is
  not an adapter (it is its own HID device: supported through `windows_hid` only).

## Aiming

- Layouts: one sensor bar (2 points, relative aim: midpoint and roll, exact only where
  calibrated), **square** (two bars above and below the screen: OpenFIRE's preferred layout, the
  owner's), diamond (4 points at the middle of the edges).
- Square, after OpenFIRE: points sorted into quadrants against the median; a hidden point mirrored
  through the median or rebuilt from the last frame's angles and edge lengths; roll from the edge
  angles; then a true 4-point homography (`OpenFIRE_Perspective.cpp`, after Johnny Lee's
  WiiWhiteboard `Warper`) from the 4 emitters to the screen.
- Calibration: OpenFIRE shoots centre, then top, bottom, left, right edges, then centre. Ours
  reuses the Zapper calibration page; a test screen shows the 4 camera points live (like
  OpenFIRE's test mode).
- Output: an aim position in the picture, fed to the existing Zapper (`input/zapper_aim.rs`) as a
  new aim mode "Wii Remote (IR)", per Zapper slot, with trigger/actions from the remote's buttons.

## Owner additions (2026-12-04)

- **Import from Gunmote**: its configuration and calibration (layout, emitter positions, screen
  bounds `settings.Left/Top/Right/Bottom`, smoothing, button mapping where it maps), so a player
  coming from Gunmote keeps his setup. Read Gunmote's settings files and their format first.
- **Shared pairing file with Dolphin**: in passthrough the player can pick Dolphin's config file
  (the one holding `[BluetoothPassthrough] LinkKeys`, normally `Dolphin.ini`) and Zaxnes then
  reads **and writes** its link keys there instead of its own store, so both programs stay on the
  same pairings whichever made the last SYNC. Without that choice Zaxnes keeps its own store and
  offers a one-time import. Write only the link-key entry, keep the rest of the file byte for
  byte, never while Dolphin holds the adapter.
- **A full interface** in the Controls window (and the console screen): remotes found and their
  battery, transport (Windows or passthrough adapter), SYNC button and pairings list (forget one,
  forget all), layout and emitter setup with a drawing, IR sensitivity, calibration, live test
  screen (the 4 camera points, the aim, the buttons, both accelerometers), button mapping as for
  other pads (a pad type "Wii Remote" with its own sets: sideways, with Nunchuk, with Classic).
- **Nunchuk**: stick, C, Z and its own accelerometer (calibration bytes of the extension), usable
  as bindable controls (tilts and shakes as half-axes and buttons), like the remote's own
  accelerometer; the base the Power Glove gestures will build on.

## Hardware at hand (owner, 2026-12-04)

- Official Wii Remotes.
- A Bluetooth adapter built on the Wii's own module (057E:0305): the reference adapter for
  passthrough (Dolphin skips its vendor-command workarounds for it, `IsWiiBTModule`). Not yet
  plugged into the dev machine; it needs Zadig (WinUSB or libusbK on that device) before use,
  which takes it away from Windows' Bluetooth.
- Emitters: the OpenFIRE square layout (two bars above and below the screen).

## Steps

1. **W1 protocol core**: report parsing and building, IR/extension init sequences, accelerometer
   calibration; recorded-report tests.
2. **W2 Windows HID transport**: find paired remotes, open, read/write with the Dolphin rules;
   Nunchuk and Classic, both accelerometers as bindable controls, pad type "Wii Remote";
   remotes appear in "Devices found"; pad use (sideways layout, Nunchuk, Classic); LEDs as player
   lights; rumble.
3. **W3 IR aiming**: camera on, 4-point tracking, square/diamond/one-bar layouts, homography,
   setup/calibration/test interface, import of Gunmote's configuration and calibration,
   calibration and test screen, Zapper aim mode.
4. **W4 passthrough**: adapter selection, our HCI/L2CAP subset, link-key store, Dolphin's config
   file as a shared store (read and write) or a one-time import, pairings interface,
   SYNC button in the UI; same protocol layer above. Dependency approval first.
5. **W5 later**: MotionPlus, Power Glove gestures, pairing helper for the Windows stack.

## Open questions for the owner

- USB library for passthrough (e.g. `rusb`, libusb-based): approve the download at W4.
- Where Gunmote keeps its settings on the owner's machine (for the import tests), and a copy of
  his Dolphin.ini (link keys can stay out of it: only the format matters).

## Progress (autonomous session, 2026-12-04; owner away, no hardware at hand)

- `914e24d8` **W1** `zax-platform/src/input/wiimote/`: `report.rs` (output builders, input
  parsing, layouts 0x30-0x37), `ir.rs` (start-up writes, the five Wii sensitivity levels, basic and
  extended points), `extension.rs` (unencrypted start-up, ids, Nunchuk with calibration, Classic),
  `session.rs` (`Remote`: start-up queue, acks and reads with a 0.5 s timeout, extension plugged
  or pulled, camera on/off, rumble bit on every report, data mode 0x37 with the camera, 0x35
  without). Tests on hand-built reports.
- `738f68a6` **W3 core** `aim.rs`: square/diamond/bar tracking (roll-straightened quadrants, a
  hidden emitter carried by the affine map of the three seen, two seen: the last shape moved and
  scaled), 4-point homography (Gauss-Jordan), emitter-frame aim, calibration by centre + edge
  shots with each half-axis on its own scale (a mirrored camera is absorbed).
- `c1547a85` **W2** `windows_hid.rs` (remotes found in `RawInput`'s HID list by 057E:0306/0330,
  one overlapped read kept pending and drained each frame, `WriteFile` then
  `HidD_SetOutputReport`, lost after 8 failures), `device.rs` (`WiimoteDevice`: sideways NES pad
  alone, upright with Nunchuk, Classic's own layout; player lights from the pad-lights
  assignment), pad type `WiiRemote` ("Wiimote", after Nintendo in the default priority, never
  guessed for an SDL pad), `GamepadDevice::update/is_lost/wii_remote/set_ir_camera`, the SDL hub
  scans for remotes every 2 s and updates them each frame.
- Not checked on hardware: everything above. First things to check when the owner is back: the
  remote shows up, buttons, LEDs, Nunchuk, the camera points (`Remote::state().ir`).
- Open: two remotes share the identity "Wii Remote" (as two identical SDL pads do): the
  assignment tells them apart by place only; the pad lights off leaves the remote's LEDs
  blinking; tilt/shake controls of both accelerometers not bound yet (need new standard codes).
- `212a175a` **W3 Zapper**: aim mode `WiiRemote` ("Wiimote (caméra IR)"), family `Remote` (B fires,
  A shoots off the screen), `irLayout`/`irSensitivity` persisted, the camera turned on for the
  remote a Zapper aims with (`DesktopInputSource::follow_ir_cameras`), the emitter frame as the
  window or through the existing four-corner gun calibration under the key `wiiremote`
  (`REMOTE_POINT_SCALE` = 1000), the calibration screen reads the remote's point and B, desktop
  panel with the live view of the camera's spots, console rows (pad, layout, sensitivity,
  calibrate/forget), notices "caméra de …".
- `2eed56fc` end-to-end tests `tests/wiimote_aim_tests.rs` (real state machine fed with 0x37
  reports, aim through the window, calibration, settings round trip).
- `d22ae9a7` **W4 without USB** `passthrough/`: `hci.rs` (commands, events), `stack.rs` (bring-up
  with the stored keys rewritten as Dolphin does, page scan, accept a paging remote, link key
  reply, SYNC inquiry + create connection + PIN = adapter address, L2CAP 0x11/0x13 both ways,
  HID 0xA1/0xA2), `link_keys.rs` (`Dolphin.ini` `[BluetoothPassthrough] LinkKeys`, rewritten in
  place). Tests are scripted conversations.
- `8ce28c7f` **Gunmote import**: `input/gunmote_import.rs` reads `settings.json`
  (`pointer_4IRMode`: none = bar, square, diamond) and `CalibrationData.json` (active profile,
  first remote's Left/Top/Right/Bottom), taken as the screen's edges in Zaxnes's emitter frame
  (a guess to check: Gunmote's warped frame may differ); button "Importer depuis Gunmote..."
  in the desktop remote panel opens the folder dialog (`BrowserPurpose::Gunmote`). Not in the
  console screen yet.
- Next, needs the owner: hardware checks of W2/W3; the USB transport of W4 (a USB library to
  download, `rusb` proposed) and the passthrough UI (adapter choice, SYNC, pairings, the
  Dolphin.ini file); a real `Dolphin.ini` to confirm the MAC/key byte order; Gunmote's settings
  files for the import; aim smoothing if the camera jitters on hardware.

## IR study follow-up (2026-12-05, 312b6cce)

The R&D branch `rd/ir-tracking` (worktree `wt-irtrack`, `docs/rd/COMPARATIF-VISEE-IR.md`) compared
our aiming with OpenFIRE's and Gunmote's on a simulated camera. Applied here:

- `aim::RollFilter`: the accelerometer's roll smoothed, readings far from 1 g left out;
  `Tracker::follow(spots, acceleration)` uses it.
- `aim::shape_roll`: with four spots the roll is read from the shape, the accelerometer only
  picks among the possible orientations (it may be wrong by up to 45 degrees). A wrong sign of
  the accelerometer's roll is therefore survived up to about 22 degrees of roll only: **the
  sign is still to check on hardware** (aim with the remote turned 30 degrees).
- `GunCalibration::apply_perspective`: the remote's four calibration corners solved as one
  perspective (exact wherever the emitters sit in the screen's plane); other guns keep the
  bilinear patch.
- `aim::AimFilter` (one euro) on the remote's aim, option `irSmoothing` ("Steady the aim", on by
  default), in both interfaces.
- Measured on the real `Tracker` (bench 1, section 7): two emitters in view 4 to 9 mm RMS,
  worst 36 mm; three in view 2 to 5 mm RMS.

Not done: a three-point pose solve, lens undistortion (only worth it with an added lens), the
real camera's field of view and noise (needs hardware).

## Emitter placement guide (2026-12-05)

Owner request: offer the OpenFIRE placement, with its on-screen marks. The reference is the
alignment page of the Samco/OpenFIRE guns (diylightgun.com/align): square = two emitters above
and two below, a third in from each side (or two bars centred); diamond = the middle of each
edge. Our "Square" setting already is that layout; what was missing is the guide.

- `accessories::emitter_places(layout)`: the marks as shares of the screen.
- A fullscreen guide (`ControlsModel::emitter_guide`, drawn in `aim_test.rs`), left like the
  calibration; button "Where to put the emitters" next to the layout (desktop), a row on the
  console interface.
- Test `the_placement_guide_marks_where_the_emitters_go`. Not seen on a real screen yet.

## Tracking plan from the IR study (2026-12-05)

Owner-approved plan, lots on `feat/wiimote`:

1. **Naming by continuity** (done): `Tracker::reference_roll`, the roll of the last frame's shape
   is the reference while the emitters are followed; the accelerometer only decides when they
   come into view, and again after half a second of saying the shape is upside down (more than
   three eighths of a turn away). An inverted accelerometer sign then holds to about 67 degrees
   of roll once followed (22 before). Still wrong: emitters coming into view with the remote
   rolled 22 to 67 degrees and an inverted sign (a quarter-turn misnaming that nothing corrects)
   - the hardware check of the sign stays the first test.
2. **Off screen** (done): `Departure` in `zapper_aim.rs`. Emitters lost while the aim was leaving
   the screen (carried 0.15 s ahead): the Zapper is `offscreen` at once; lost otherwise: the aim
   is held 0.3 s, then off screen. Values chosen by judgement.
3. Extended IR mode (spot sizes) and reflection rejection: to do; real check needs hardware.
4. Optional centre shot in the calibration: to do; worth to confirm on hardware.
5. Three-point pose solve: after the real camera's focal length is measured.
6. Passthrough, complete: USB transport with `nusb` (as the owner's x360wheel-ffb does; download
   awaits his OK), a built-in "install / restore WinUSB" button by SetupAPI with the inbox
   `winusb.inf` (same project, `src/winusb.rs`), Zadig as a fallback, pairings UI, Dolphin.ini.
7. Linux transports (hidraw, passthrough): only if the owner wants it. Android dropped
   (owner, 2026-12-05: emitters around a handheld's screen are not a realistic use).

## Lot 6, passthrough complete in code (2026-12-05, 830fea13)

Owner said "go": `nusb` 0.2.9 downloaded (pure Rust, Windows dependency only for now).

- `7a1c4f61` `passthrough/usb.rs`: adapters listed (class E0/01/01 or the Wii module), an
  adapter opened on interface 0, HCI commands by class control transfer, events on 0x81, ACL on
  0x82/0x02; three threads (two readers, one running the `Stack`). `passthrough/host.rs`: the
  adapter's events turned into pads (`Remotes`, tested without USB), `WiimoteDevice` now over a
  `RemoteLink` (Windows HID or the adapter). Hub: `open_passthrough`, `close_passthrough`,
  `passthrough_status`, `sync_passthrough`, `take_passthrough_keys` on `GamepadHub`.
- `40358d36` `passthrough/driver.rs`: WinUSB put on the adapter with Windows' own `winusb.inf`
  through SetupAPI (as the owner's x360wheel-ffb `src/winusb.rs`), taken off with
  `pnputil /remove-device` + `/scan-devices`; the program starts itself elevated with
  `--wiimote-adapter-driver install|restore vvvv:pppp <report file>` (handled first in
  `program::run`). Example `wiimote_adapters` lists the adapters and their drivers (read only):
  on the dev machine it shows the system's own adapter with BTHUSB.
- `9130c3b7` `zax-app/src/input/wiimote_passthrough.rs`: `PassthroughConfig` (kept in the
  bindings file as `wiimotePassthrough`: enabled, adapter, dolphinIni, linkKeys) and
  `PassthroughRunner` in `DesktopInputSource::sample` (opens once per setting, lets go when off
  or while the driver changes, saves the pairings, writes Dolphin's file when shared).
- `830fea13` the page: Controls window, Players section, "Wii Remotes: dedicated Bluetooth
  adapter" (adapter choice, driver install/restore, on/off, status, SYNC, pairings with Forget,
  Dolphin.ini path with "use the one found").

Not verified: nothing ran against a real adapter (the only one on the dev machine is the
system's, left alone); the WinUSB install on a Bluetooth adapter is a transposition of code that
works on another device class; the byte order of Dolphin's link keys; the page was not seen on
screen; the non-Windows stubs were not compiled here (the cross toolchains need their C
environment). Not done: the console interface's page, Linux transports.

## First run on hardware (2026-12-05): the Wii's own module in a Windows VM

Owner's set-up: the Wii's Bluetooth module (057e:0305, BCM2045A) passed from a Linux host to the
Windows VM, a Wii Remote (Nintendo address), a plain sensor bar for now (no 4-emitter kit at hand).

- Windows could not start the module with its own Bluetooth driver (problem code 31): the USB
  library did not list it. Fixed (`52c5ed3a`): the adapters come from the system's device list
  (SetupAPI), whatever their state.
- **The WinUSB install by the program worked** on it (the transposition from x360wheel-ffb), the
  adapter came up, SYNC paired the remote, it reconnects on a button press with the stored key.
- The remote refused every output report (acknowledgement error 3) and kept blinking: the reports
  were padded to 22 bytes as Windows' HID path wants. Over Bluetooth each report has its own
  length (`report::output_length`). Fixed: the start-up now completes (calibration read, status,
  camera registers acknowledged with 0, data mode 0x37 streaming).
- Seen and not understood: the input reports come with 0x00 as their HID header instead of 0xa1.
  The stack takes both.
- `ZAXNES_WIIMOTE_TRACE=<file>` writes every HCI command, event and ACL packet (it holds the link
  keys): what found the two faults above.
- Sensor bar mode hardened (`fc24872d`): ends chosen as the two furthest spots, one end out of
  sight carried by the other, names carried from frame to frame; a hint when two spots are seen
  with a four-emitter layout.

Still to check on hardware: buttons in a game, the camera's spots and the aim with the bar, the
roll sign, Dolphin taking the adapter with WinUSB.

**2026-12-05, owner on hardware, 7fd92989:** after a new calibration the aim with the sensor bar
"seems to work well" (passthrough on the Wii's module, test screen). Two faults fixed on the way:
the aim test read a gun's calibration instead of the remote's, and the camera counts its rows from
the bottom (`Tracker::follow` turns them over). Not yet checked: a game, the roll at 30 degrees,
Dolphin with the adapter in WinUSB, the Windows HID path, a four-emitter layout.

## Windows' own Bluetooth, console interface, comfort (2026-12-05 to 2026-12-08, 3c4fdaee)

Done since the first run, on `feat/wiimote`:

- pairing with Windows' own Bluetooth from the program, Forget, "Keep searching"
  (`windows_pair.rs`);
- the remotes drive the console interface; in a game only Home reaches it; in the interface the
  remote's A validates and its trigger cancels (remotes only, not the other guns);
- the d-pad of a remote alone follows how it is held (Auto, Sideways, Pointing);
- the Zapper's light reach (default 4 px, validated by the owner on Duck Hunt);
- the remotes are switched off when the program closes, on both paths (Windows' Bluetooth with
  the `keepOnExit` option, and the passthrough adapter when it is let go);
- with a Nunchuk plugged, the remote's own buttons keep the numbers they have alone; only the
  d-pad is read as printed.

Seen working by the owner: pairing from the program, Forget, the easier aim on Duck Hunt.

**Left to check on hardware (owner away on 2026-12-08, to come back to):**

1. one button press reconnects a paired remote after the program is restarted;
2. no stray shot on Duck Hunt;
3. the d-pad hold in Auto (sideways when the camera sees no emitter, as printed when it does);
4. the console interface driven by the remote, A validating and the trigger cancelling;
5. the remote switched off at close: Windows' Bluetooth, then the passthrough adapter;
6. a Nunchuk plugged: A, trigger, 1 and 2 bound as when alone, the Zapper's trigger still on the
   trigger; bindings made with a Nunchuk under the old numbering are to be made again;
7. from before: the roll at 30 degrees, a four-emitter layout, a Wii Remote Plus, Dolphin taking
   the adapter in WinUSB.

Not done: the pairing, crosshair, reach and hold settings in the console interface (desktop
window only); the Nunchuk's stick in the menus; `keepOnExit` for the passthrough; lots 3 to 5 of
the tracking plan; MotionPlus and the Power Glove (W5); Linux.

## Bandai Hyper Shot (2026-12-08)

Owner request: the Hyper Shot's own buttons as more actions of the main Zapper, a tick box
"Bandai Hyper Shot in the game that asks for one", and the gun plugged by itself for the game
that needs it (Space Shadow, by the game database).

- core: `InputPorts::set_hyper_shot` (D1 of `$4016` answers player one's buttons);
- game database: `Expansion::HyperShot` (`$0A`), a Zapper on port 2 as far as the ports go;
- bindings: `GunButton` (grenade, Start, Select, four ways), `ZapperAction::Button`, kept per
  family of modes like the trigger; `ZapperConfig::hyper_shot` (on by default);
- defaults: nothing with the pointer or a gun (player one's pad and keys press the buttons);
  with a stick, the aiming pad's d-pad, A for the grenade, Start, Back; with a Wii Remote, the
  Nunchuk's stick and the remote's d-pad, Z and C for the grenade, Plus and Minus;
- Controls > Accessories > Zapper: the tick box and seven more rows in the table of actions.

Not done: the console interface's page; the recoil motor; the other engines. Left to check: the
game itself, with the mouse then with a Wii Remote and its Nunchuk.

The Famicom's Zapper needs nothing: it answers on the same two bits of `$4017` as the NES one,
and the game database gives its games a Zapper on port 2.

## Four players (2026-12-08)

Owner request: under the pad combos of players 1 and 2, one choice for the adapter (Auto, Off,
Forced), then the combos of players 3 and 4, which work as those of players 1 and 2 do.

- core: `Multitap` (`FourScore`, `Famicom`), the two extra pads given beside the input word;
- game database: `Expansion::FourScore` and `FamicomFourPlayers`, merged from the NES 2.0
  header database at hand into the table (`tools/gamedb_expansion.py` knows the two types);
- `zax_ports::multitap`: the database's adapter in Auto; Forced plugs the console's own for
  any game (the Famicom's on a Famicom, the Four Score otherwise); none beside a Zapper, none
  on a VS. cabinet;
- `PLAYER_COUNT` is 4 (`BASE_PLAYERS` 2): a keyboard set, a source (Auto, a pad, nobody) and
  a remembered pad per player; players three and four start without a key;
- `GamepadAssignment::set_four_players`: players three and four only have a pad while an
  adapter is plugged for the game in play, or with Forced; their pads are free again, without
  an event, when it goes;
- `InputBindings::four_players` (`fourPlayers` in `input.json`);
- Controls > Players and devices: the combo and players 3 and 4; "This game" says which adapter
  the game has.

Not done: the choice in the console interface (it lists players 3 and 4; the adapter stays on
what the desktop window set, Auto by default); the libretro core; the movies. Left to check: a
Four Score game and a Famicom one with three or four pads.

## Arkanoid paddle, Super NES mouse, mats (2026-12-08)

Owner request: the paddle as an accessory (he has a rotary sensor on a Raspberry Pi that shows
as a one-axis joystick; several ways to read such a device, RawInput among them; look at how
MAME does), and in passing the Super NES mouse (pointer or RawInput) and the Power Pad / Family
Trainer (assignment only, nothing pre-filled).

MAME's model (its input system docs): a paddle is an absolute field with a range; an absolute
device axis gives its position, a relative device (mouse, spinner) adds its movement times a
sensitivity, two digital controls move it at a set speed. Here the paddle is set as a Zapper is
(`ZapperSlot::Paddle`): where the aim is from left to right is where the knob is, which gives
the pointer, a RawInput device that reports steps or a point, a stick whose position is the
knob's, a stick that moves it, a Wii Remote; the trigger is the button.

- `PortDevice::Paddle`, `Mouse`, `Mat` (port 2), plugged by the game database, chosen by hand
  in "This game"; `zax_ports::accessory` picks the NES or the Famicom model and the mat's side;
- `ZapperSlot::Paddle`, `Mouse`, `Mat`: three more sets of the Zapper's settings in
  `input.json` (`zappers.paddle`, `.mouse`, `.mat`); `ZapperAction::Mat(0..12)`;
- `input/accessory_input.rs`: read once a displayed frame, given to the core;
- Controls > Accessories: three more tabs.

Not done: a mode for an axis that wraps round (a spinner seen as a joystick axis that counts
up and starts again): to be added once the owner's device is seen; two digital controls for
the paddle; the console interface's pages (its Zapper page lists the new tabs as Zappers);
conflicts between an accessory's controls and the players' are not looked for. Left to check:
Arkanoid with the mouse and with the owner's device, a mat game, a mouse homebrew (Thwaite).

## R.O.B. as an accessory (2026-12-08)

`rd/rob` merged here (8657971f) and the robot made an accessory: database devices `$1F`/`$2E`,
general switch `video.rob`, per-game choice (`GamePorts.rob`), its tab in Controls >
Accessories with the room's options, its line in "This game". Details in
`docs/rd/ROB-EVALUATION.md`, section 11. Left to check on screen: the tab, the per-game line,
the robot leaving and coming back during a game.

## Calibration with emitters out of sight (2026-12-08)

Owner report: the four-emitter calibration could not be done when the four were not in sight,
which is the usual case when aiming at a corner of the screen. Cause: the tracker
(`wiimote/aim.rs`) rebuilt hidden emitters from three or two spots but gave up with one.

- One spot now carries the last frame's shape: moved with it, turned by how far the remote
  rolled since (accelerometer). True for a remote that turns without moving; an approximation
  otherwise, which the calibration shots absorb at the places they are taken.
- Still needed: the four seen once (to name them), and at least one in sight afterwards. With
  none in sight the emitters are lost and the four must be seen again.
- The calibration screen shows what the camera sees (`draw_camera_view`): the camera's frame in
  a wider area, a dot for each spot, a numbered ring for each emitter where the tracker has it.

Not done: a pose solved from three spots and the layout's known geometry (the rebuild is an
affine carry of the last shape); the console interface's calibration screen has no view.
Left to check on hardware: a calibration with one emitter in sight at each corner, and how far
the aim is off there afterwards.

## Linux: the Wii Remote over hidraw (2026-12-09)

Owner go: the Wii Remote on Linux, the only other build where the whole of it can be had (the
IR camera too). Only the transport was Windows': `wiimote/windows_hid.rs` now has a `linux`
module (safe code only) with the same four calls.

- `list`: the entries of `/sys/class/hidraw` whose `device/uevent` has a `HID_ID` of a Wii
  Remote (`057E:0306`, `057E:0330`); the device is `/dev/hidrawN`.
- `open`: read and write, `O_NONBLOCK`. `read_reports` drains what came; `write` sends one
  output report, its id first.
- Pairing is the system's (BlueZ: SYNC, or 1 and 2 held); the Controls window says so instead
  of offering Zaxnes' own pairing, which stays Windows'. The Bluetooth passthrough stays
  Windows' too.
- The user must be allowed to open the device. A udev rule, for instance in
  `/etc/udev/rules.d/70-zaxnes-wiimote.rules`:

      KERNEL=="hidraw*", KERNELS=="*057E:0306*", TAG+="uaccess"
      KERNEL=="hidraw*", KERNELS=="*057E:0330*", TAG+="uaccess"

  then `sudo udevadm control --reload` and the remote connected again.

Checked: `cargo clippy` of `zax-platform` and `zax-app` for Linux in WSL (no error, no remark on
these files); the `HID_ID` parsing has a test. **Not checked: any real remote on Linux.** To
see there: whether the kernel's `hid-wiimote` driver, which drives the remote too (reporting
mode, LEDs, extensions), gets in the way of ours; whether the udev rule above matches as
written; the IR camera; a Nunchuk plugged while playing.

Android: no raw HID for a Bluetooth device from an application, and pairing a Wii Remote there
is known not to work: left aside. Web: WebHID could carry it on desktop Chrome; nothing written.

## Famicom microphone (2026-12-09)

Owner request: several sources for the microphone of the Famicom's second controller: a key
(L3), a row of the in-game menu for the games that need it, a shake of the pad, a real
microphone.

- core: `InputPorts::set_microphone`, D2 of `$4016` (nesdev, "Standard controller"); live input
  given each displayed frame, outside the savestate;
- `InputAction::MICROPHONE` ("Microphone" in `input.json`), held: L3 on the pads by default, V
  on the keyboard in both layouts (M is a RetroArch shortcut); its binding does not stop L3
  from switching the camera to R.O.B., no game having both;
- `input/microphone.rs`: the games that read it, from nesdev's page
  `User:TakuikaNinja/Microphone_games` (34 entries, read 2026-12-09): 30 database games by
  their normalised name, the others (disk images among them) by their file's name;
- the in-game menu's "Blow into the microphone" row, shown for those games: back to the game,
  the microphone hearing a breath of 1.5 s;
- Controls > Shortcuts: the action in the Game group, held;
- a shake: `GamepadDevice::acceleration` (g, gravity included), SDL's accelerometer behind
  zax-platform's `pad-sensors` feature (on with `bundled` and `android`, whose SDL is built
  here; off with the firmware's SDL, which may lack the sensor functions) and the Wii Remote's;
  the strongest |length - 1 g| of the pads against a strength (1.2 g by default) keeps the
  microphone hearing for 0.25 s; on by default;
- the machine's microphone: `zax_platform::MicrophoneInput`, SDL's capture (16 kHz mono, blocks
  of 256), its loudest sample against a level (0.25 by default); off by default, opened when
  asked for, a refusal shown and kept until asked again;
- both kept in `input.json` (`microphone`: `shake`, `shakeStrength`, `voice`, `voiceLevel`);
- Controls > Accessories > Famicom microphone: what the game in play does with it, the two
  sources with their strength and level and what they read now.

Not done yet: Android's `RECORD_AUDIO` permission (SDL 2.26 does not ask for it: the open fails
there and says so); the console interface's page for the two sources; the other engines
(FCEUX, NesHawk) and the libretro core. Left to check: Zelda's Pols Voice, Kid Icarus' shop,
Takeshi; a DualSense and a Wii Remote shaken; the browser's prompt on the web page.
