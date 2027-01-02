# Testing Zaxnes on a Mac

Thank you for trying this build. It is the first one made for macOS, and nobody has run it on a
real Mac yet, so anything you see helps, even "it does not start".

It runs on macOS 11 (Big Sur) or later, on Apple Silicon (M1 and later) and on Intel Macs: the
same `Zaxnes.app` works on both.

## 1. Opening the app

The app is not notarised by Apple, so the first opening needs one extra step.

1. Unzip `Zaxnes-<version>-macos-universal.zip` and move the folder where you like (Desktop,
   Applications...). Keep `Zaxnes.app` and the `profiles` folder side by side.
2. Right-click (or Control-click) `Zaxnes.app`, choose **Open**, then **Open** again in the
   warning. macOS remembers the choice.

If macOS says the app "is damaged" or offers no Open button, remove the quarantine flag in the
Terminal, then double-click the app:

    xattr -dr com.apple.quarantine /path/to/Zaxnes.app

(Drag `Zaxnes.app` into the Terminal window to type its path.)

## 2. Where Zaxnes keeps its files

    ~/Library/Application Support/Zaxnes

Settings, save states, battery saves, the ROM list, covers and logs go there. In the Finder:
**Go > Go to Folder...** and paste the path above. To keep everything beside the app instead, put
an empty file named `portable.txt` next to `Zaxnes.app`: the data then goes into a `userdata`
folder there.

The BIOS files (Famicom Disk System and the rest) go into the `systems` folders inside the data
folder, as on Windows.

## 3. What to test first

In this order, and stop at the first thing that fails:

1. **The console list.** The app opens on the list of consoles and games. Move with the arrow
   keys or a pad. FlappyZaxNes, the game shipped with Zaxnes, is in the list.
2. **A ROM in 2D.** Open a game (menu **File > Open a ROM…**, or `Cmd+O`). The file browser is
   Zaxnes's own for now, not the Mac one. Check the picture, the sound, and the speed (it should
   run at full speed, without stutter).
3. **A ROM in 3D.** FlappyZaxNes has a 3D profile; so do Faxanadu and Metal Force, if you have
   them. Switch the 3D view on and move the camera.
4. **The Metal renderer.** In the options, **Video > Graphics API**, choose **Metal**, restart
   Zaxnes, and run a game again. Then try a shader (the **Shaders** window, from the **Video** menu), which needs Metal.
5. **A pad.** Plug or pair a controller (Xbox, PlayStation, Switch Pro, 8BitDo...) and play.
   macOS may ask for the "Input Monitoring" permission: allow it.
6. **The keyboard shortcuts.** The menus show `Cmd+` (Cmd+O, Cmd+Q, Cmd+R...); Ctrl works too.
7. **The libretro core in RetroArch.** Unzip `Zaxnes-<version>-libretro-macos.zip`. Put
   `zaxnes_libretro.dylib` in RetroArch's cores folder and `zaxnes_libretro.info` in its info
   folder (RetroArch's **Settings > Directory** shows both; by default
   `~/Library/Application Support/RetroArch/cores` and `.../info`). In RetroArch set
   **Settings > Drivers > Video** to `glcore`, restart it, then **Load Core > Zaxnes** and load a
   game.

Not available on macOS for now: the native Wii Remote (Windows and Linux only) and the raw mouse
input for the Zapper (Windows only).

## 4. Sending back what happened

Please send:

- the log file: `~/Library/Application Support/Zaxnes/logs/zaxnes.log` (it is rewritten at each
  start, so copy it right after the run that went wrong);
- your Mac model and chip (Apple menu > About This Mac) and the macOS version;
- for a crash, the report macOS offers to send: click **Report...**, copy the text, or find it in
  **Console.app > Crash Reports** (the entries named `zaxnes`);
- a screenshot when the picture is wrong (`Cmd+Shift+4`).

If the app does not even open, start it from the Terminal to see its messages:

    /path/to/Zaxnes.app/Contents/MacOS/zaxnes

and send what it prints.
