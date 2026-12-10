# SYSTEMS — machines, their BIOS and their media (owner request, 2026-12-10)

Owner's points (2026-12-10):

1. One folder per machine: `systems/<id>/bios`, `systems/<id>/tapes`, `systems/<id>/floppies`...
2. Opening a game that needs a BIOS (a `.fds`): the BIOS is looked for beside the file first, then
   in the machine's `bios` folder.
3. The BIOS window asked for earlier, enriched: missing BIOS (expected name, size, MD5), the
   machine's tapes / floppies, power a machine on and off (cold).
4. Opening a tape file directly: which machine (mapper) it belongs to is the open question.
5. Opening an archive whose `.nes` is the BIOS of a supported machine: the archive's tapes and
   floppies are offered, whatever `systems/` holds.

## The machines

Two families:

- **Cartridge + medium**: the medium or the cartridge is opened like a game; no cold boot of its
  own. Disk System (`fds`), Study Box (`study-box`), Family BASIC + Data Recorder
  (`family-basic`), Dongda PEC-586 (`pec586`).
- **Computers**: the BIOS *is* the machine; it boots with nothing in the drive, and the software
  is chosen once it runs. Subor SB-2000 (`sb2000`), Yuxing (`yuxing`); later Bit-79 (`bit79`),
  BBK (`bbk`), Subor SB97 (`sb97`).

| id | BIOS (expected) | media | cold boot |
| --- | --- | --- | --- |
| `fds` | `disksys.rom`, 8 KiB | disks `.fds` `.qd` (opened as games) | no |
| `study-box` | `StudyBox.bin`, 256 KiB | tapes `.studybox` (opened as games) | no |
| `family-basic` | none: the Family BASIC cartridge is the host | tapes | the cartridge |
| `pec586` | none: its cartridges are the host | tapes | the cartridge |
| `sb2000` | `SB-2000 (rev1).nes`, PRG CRC `8D1678BC`, MD5 `7a267b0b91860ca1b3f1cbbb7a9cdc3e` | floppies | yes |
| `yuxing` | YX-98 `6085FEE8`, YX-D `2B1B969E`, D V8.3 `A70FD0F3`, YX-F v1 `5C6CE13E` / fix `6F17123D`, v2 `2A1E4D89` / fix `1965BE8A` (PRG CRC) | floppies | yes |

A BIOS is recognised by the digest of its **data** (PRG, without the iNES header), never by its
header: the Yuxing dumps in circulation say mapper 72, and the same data has several headers. A
recognised `.nes` BIOS gets its machine's header (mapper 169 for the Yuxing) whatever its own says.
The table carries only digests measured on real dumps (the ones above are the owner's); a BIOS
without a known digest is listed by name and size only.

## Decisions taken (R0)

- **Search order of a BIOS**: beside the game, then `systems/<id>/bios` (by expected name, or any
  file there whose digest matches), then the old places (beside the program, `firmware/`) so that
  no install breaks.
- **Media folders**: `systems/<id>/tapes`, `systems/<id>/floppies`. The `tapes/` folder of the
  keyboards lot stays read (its tapes listed after the machine's); `tapes/<machine>` and
  `floppies/<machine>` of 2026-12-10 move to `systems/` (never released).
- **Writes to a medium inside an archive** (a floppy the machine wrote to): written as a copy in
  `systems/<id>/floppies`, which wins over the archive's next time; the archive is never rewritten.
- **libretro**: the same tree under RetroArch's system folder, `system/zaxnes/<id>/...`.

## Open: opening a tape or a floppy directly (owner's point 4)

A `.tape` (MesenCE's format) and a raw `.ima` carry no machine. Proposal:
- inside `systems/<id>/tapes|floppies`: the folder says the machine;
- elsewhere: a floppy is recognised by its content where possible (SB-2000 disks carry
  `SB-WIN.EXE`/SB-DOS files, Yuxing disks their own), else the player picks the machine;
- a tape needs its host cartridge as well (Family BASIC must be running and the player types
  `LOAD`): opening a tape starts the machine's host cartridge from `systems/<id>/bios` and puts the
  tape in the recorder; without a host, the window says what is missing.

## Steps

1. [x] `systems/` paths, BIOS search order (FDS, Study Box), media folders moved, old places
   read (`zax-app/src/systems.rs`). Owner (2026-12-10): **every machine's folders are created,
   empty, at start-up** (`systems::create_folders`, from `UserDataPaths::ensure_directories`).
2. [x] The machine table (`systems::MACHINES`: name, folders, known BIOS with size and data
   CRC/MD5 from real dumps, `boots_alone`), `scan_bios` (digest, else name and size for the BIOS
   with no reference digest: `disksys.rom`, `StudyBox.bin`), `machine_of_bios`. Header override:
   `cartdb::MACHINE_BIOS` (zax-nes), a hand-written supplement to Mesen's table for the SB-2000
   rev1 and the seven Yuxing BIOS, allowed to change the mapper (the Yuxing dumps say 72). The
   six owner Yuxing dumps and D V8.3 now boot unmodified; the two `_Fix` ones are VCD models and
   open on their VCD screen ("press the computer key to return").
3. [x] The Systems window (Tools > Systems..., `ui/zax_ui/systems.rs`): per machine its known
   BIOS (present / missing, expected name, size, MD5 or "no reference dump"), the files of its
   `bios` folder it does not recognise (size, MD5), its tapes / floppies, buttons to open each
   folder. Read when it opens and on Refresh. A BIOS still beside the program or in `firmware/`
   shows as present.
4. [x] Power on (a computer with a recognised BIOS: opens it as a game) and Power off (Stop);
   while a computer runs, its floppies go in the drive from the window.
5. [x] Opening a floppy (`.ima`, `.img`) or a tape (`.tape`) as a game
   (`emulation/host/media_open.rs`): the machine is the `systems/<id>` folder it sits in, else
   (a floppy) an SB-2000 disk by its system's files, else the only machine whose start file is
   in place (for a tape, Family BASIC before the PEC-586). The machine starts from its recognised
   BIOS, or for a tape machine from the first game file of its `bios` folder (its cartridge);
   then the floppy goes in the drive, the tape waits in the tape panel (type `LOAD`, click it).
   A machine that cannot start says which `bios` folder to fill. The ROM dialog's filters take
   the three extensions; the library does not list them.
6. [x] Archives (point 5): any archive's `.ima` / `.img` / `.tape` come with its game
   (`GameContent::media`), listed "(from the archive)" in the floppy and tape panels and the
   Systems window beside the machine's folder ones; a floppy the machine writes to is saved as a
   copy of the same name in `systems/<id>/floppies`, which then hides the archive's; the archive
   is never rewritten.
7. [x] libretro: `disksys.rom` in the system folder as RetroArch keeps BIOS, else in
   `<system>/Zaxnes/systems/fds/bios` (the core's existing `Zaxnes/` folder, not `zaxnes/`),
   created empty when a disk loads. The core has no Study Box and no machine with a drive or a
   tape panel, so nothing else moves there. Tested `cargo test -j 1 --profile libretro -p
   zax-libretro` (with `-j 2`/`-j 4` rustc crashed on `zax-engine3d`, STATUS_ACCESS_VIOLATION:
   memory, not code).
