"""Builds the catalogue's game database: `crates/zax-gamedb/data/gamedb_roms.csv` (one line per ROM
image, by data CRC) and `crates/zax-gamedb/data/gamedb_games.csv` (one line per game).

Sources:
- the Hackset metadata folder (one JSON per game, named after it: `Blaster Master.json` is the game
  `Blaster Master`), for the No-Intro names, the hashes and the GoodSet whole-file CRCs;
- the Rust tables that name ROMs by data CRC (`builtin_patches.rs`, `wide_decode/*.rs`,
  `fceux_validated.rs`), so that every ROM Zaxnes has a feature for is in the database, a homebrew
  the Hackset does not know included (its game is the one the table gives);
- `profiles/extra_roms.csv`, ROM images the Hackset does not know (`tools/extra_rom.py`);
- `profiles/index.csv`, the 3D profile built in for each game;
- `profiles/3dsen_names.csv`, the 3dSen profiles of each game by name (`tools/threedsen_names.py`);
- optionally (lot BEZELS, owner request 2026-11-27) the No-Intro DAT (`--dat`, clrmamepro format as
  libretro-database ships it), for the current No-Intro name of each data CRC, and a folder of The
  Bezel Project's bezels (`--bezels`, its `NES` and `Famicom` folders of PNGs), for which name of
  each image a bezel is made for. Without them, what the previous `gamedb_roms.csv` says of both is
  kept.

Kept: every No-Intro image and every image a Rust table names. The data CRC is the CRC-32 of the
PRG and CHR at the header's sizes (`builtin_patches::data_crc`), the Hackset's `rom_crc32`.

    gamedb_roms.csv:  data_crc,game,no_intro_name,region,data_md5,file_crc32s,3dsen_profiles,
                      other_no_intro_names,bezel
    gamedb_games.csv: game,profile,3dsen_profiles

`3dsen_profiles` are `|`-separated 3dSen profile names: on a ROM, the ones made only for it.

`no_intro_name` is the Hackset's (the region comes from it); `other_no_intro_names` the other names
the image goes by, `|`-separated: the DAT's when it differs (the Hackset follows an older No-Intro,
as Mesen's cheat sheets do), the bezel's when it is neither. `bezel` is the index of the name The
Bezel Project names the image's bezel after (0 the Hackset's, 1 the first other name...), empty for
none; its folder follows from the region (`Japan` among them: Famicom, else NES), and an image whose
bezel is not where that rule looks has none.

`file_crc32s` are space-separated CRCs of whole files known to hold the image (GoodSet). Lines are
sorted by key; `build.rs` turns both files into Rust tables.

Run:  python tools/gamedb_build.py <Hackset metadata folder> [--dat <NES .dat>] [--bezels <folder>]
      python tools/gamedb_build.py --refresh [--dat <NES .dat>] [--bezels <folder>]

`--refresh` takes the images from the current `gamedb_roms.csv` instead of the Hackset, and only
works out the other names and the bezels again.
"""

import csv
import glob
import io
import json
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..")
OUT = os.path.join(ROOT, "crates", "zax-gamedb", "data")
# No-Intro region names as they appear between parentheses in a No-Intro name.
REGION = re.compile(r"\(([^()]*)\)")
KNOWN_REGIONS = {
    "USA", "Europe", "Japan", "World", "Asia", "Australia", "Brazil", "Canada", "China",
    "France", "Germany", "Hong Kong", "Italy", "Korea", "Netherlands", "Russia", "Spain",
    "Sweden", "Taiwan", "United Kingdom", "Unknown",
}


def region_of(name: str) -> str:
    """The No-Intro regions of `name` (`USA, Europe` -> `USA Europe`), empty when none."""
    for group in REGION.findall(name or ""):
        parts = [part.strip() for part in group.split(",")]
        if parts and all(part in KNOWN_REGIONS for part in parts):
            return " ".join(part.replace(" ", "_") for part in parts)
    return ""


# Images whose data CRC the DAT gives to another game than the Hackset: their DAT name is not
# one of theirs (owner to settle in the Hackset).
DAT_NAME_LEFT_OUT = {
    # The Hackset's `Exerion (Japan) (En) (Proto) [b]`; the DAT's `Exerion II (USA) (NintendoAge)`.
    0xA23F_0A27,
}


def dat_names(path: str) -> dict[int, str]:
    """The No-Intro name of each data CRC of a DAT: its headerless (`.unh`) entry's file name."""
    names: dict[int, str] = {}
    text = open(path, encoding="utf-8").read()
    for name, crc in re.findall(r'rom \( name "(.*?)" size \d+ crc ([0-9A-Fa-f]{8})', text):
        if name.endswith(".unh"):
            names.setdefault(int(crc, 16), name[: -len(".unh")])
    return names


def bezel_files(folder: str) -> dict[str, set[str]]:
    """The names of The Bezel Project's bezels (without `.png`), with the folders they are in."""
    found: dict[str, set[str]] = {}
    for console in ("NES", "Famicom"):
        for file in os.listdir(os.path.join(folder, console)):
            if file.endswith(".png"):
                found.setdefault(file[: -len(".png")], set()).add(console)
    return found


def normalise(name: str) -> str:
    """What names are compared by: letters and digits, lowercase (`gamedb::normalise`)."""
    return "".join(character.lower() for character in name if character.isalnum())


def bezel_console(region: str) -> str:
    """The folder of The Bezel Project an image of `region` has its bezel in."""
    return "Famicom" if "Japan" in region.split() else "NES"


def other_names_and_bezel(crc: int, row: dict, dat: dict[int, str] | None,
                          bezels: dict[str, set[str]] | None, previous: dict[int, dict]) -> None:
    """Sets `others` (the other names of the image) and `bezel` (the index of the name its bezel
    is made for, or None) on `row`, from the DAT and the bezels, else from the previous file."""
    main = row["no_intro_name"]
    if dat is None:
        others = [name for name in previous.get(crc, {}).get("others", []) if name != main]
    else:
        name = dat.get(crc)
        others = [name] if name and name != main and crc not in DAT_NAME_LEFT_OUT else []
    if bezels is None:
        old = previous.get(crc)
        wanted = old["names"][old["bezel"]] if old and old["bezel"] is not None else None
        names = [main] + others
        if wanted and wanted not in names:
            # A bezel name that is neither the Hackset's nor the DAT's stays an other name.
            others.append(wanted)
            names.append(wanted)
        row["others"] = others
        row["bezel"] = names.index(wanted) if wanted else None
        return
    console = bezel_console(region_of(main))
    names = [main] + others
    found = next((name for name in names if console in bezels.get(name, ())), None)
    if found is None and main:
        by_normalised = {normalise(name): name for name, folders in bezels.items() if console in folders}
        found = next((by_normalised[normalise(n)] for n in names if normalise(n) in by_normalised), None)
        if found is not None and found not in names:
            others.append(found)
    row["others"] = others
    row["bezel"] = None if found is None else ([main] + others).index(found)


def read_previous() -> dict[int, dict]:
    """What the current `gamedb_roms.csv` says of each image (all its columns)."""
    previous: dict[int, dict] = {}
    path = os.path.join(OUT, "gamedb_roms.csv")
    if not os.path.isfile(path):
        return previous
    with open(path, encoding="utf-8", newline="") as file:
        for record in csv.reader(line for line in file if not line.startswith("#")):
            crc, game, name, region, md5, files, threedsen = record[:7]
            others = [n for n in (record[7] if len(record) > 7 else "").split("|") if n]
            bezel = record[8] if len(record) > 8 else ""
            previous[int(crc, 16)] = {
                "game": game, "no_intro_name": name, "region": region, "md5": md5,
                "files": set(files.split()), "threedsen": [p for p in threedsen.split("|") if p],
                "others": others, "names": [name] + others,
                "bezel": int(bezel) if bezel else None,
            }
    return previous


def option(name: str) -> str | None:
    """The value after `name` on the command line, if it is there."""
    if name in sys.argv:
        return sys.argv[sys.argv.index(name) + 1]
    return None


def rust_tables() -> dict[int, tuple[str, str]]:
    """Every data CRC the Rust tables name, with the game the table gives (may be empty) and the
    file it is in."""
    found: dict[int, tuple[str, str]] = {}
    crates = os.path.join(ROOT, "crates")
    sources = [
        os.path.join(crates, "zax-nes", "src", "builtin_patches.rs"),
        os.path.join(crates, "zax-app", "src", "emulation", "fceux_validated.rs"),
    ] + sorted(glob.glob(os.path.join(crates, "zax-nes", "src", "wide_decode", "*.rs")))
    for path in sources:
        text = open(path, encoding="utf-8").read()
        name = os.path.relpath(path, ROOT).replace("\\", "/")
        # A struct literal with a game and a CRC (BuiltinPatch, ValidatedRom).
        for block in re.findall(r"\{[^{}]*\}", text):
            game = re.search(r'\bgame: "([^"]*)"', block)
            crc = re.search(r"\b(?:source_crc|crc): 0x([0-9A-Fa-f_]{8,9})\b", block)
            if game and crc:
                found.setdefault(int(crc.group(1).replace("_", ""), 16), (game.group(1), name))
        # A constant (wide_decode's SOURCE_CRC*).
        for crc in re.findall(r"const SOURCE_CRC\w*: u32 = 0x([0-9A-Fa-f_]{8,9});", text):
            found.setdefault(int(crc.replace("_", ""), 16), ("", name))
    return found


def refresh() -> None:
    """Works the other names and the bezels of the current `gamedb_roms.csv` out again."""
    previous = read_previous()
    dat_path, bezel_path = option("--dat"), option("--bezels")
    dat = dat_names(dat_path) if dat_path else None
    bezels = bezel_files(bezel_path) if bezel_path else None
    rows = {crc: dict(row) for crc, row in previous.items()}
    for crc, row in rows.items():
        other_names_and_bezel(crc, row, dat, bezels, previous)
    write_roms(rows)
    print(f"{len(rows)} ROMs, {sum(1 for row in rows.values() if row['bezel'] is not None)} bezels")


def write_roms(rows: dict[int, dict]) -> None:
    """Writes `gamedb_roms.csv`."""
    os.makedirs(OUT, exist_ok=True)
    buffer = io.StringIO()
    buffer.write("# Generated by tools/gamedb_build.py from the Hackset metadata and the Rust tables.\n")
    buffer.write("# data_crc,game,no_intro_name,region,data_md5,file_crc32s,3dsen_profiles,"
                 "other_no_intro_names,bezel\n")
    writer = csv.writer(buffer, lineterminator="\n")
    for crc in sorted(rows):
        row = rows[crc]
        bezel = row.get("bezel")
        writer.writerow([
            f"{crc:08X}", row["game"], row["no_intro_name"],
            row.get("region", region_of(row["no_intro_name"])),
            row["md5"], " ".join(sorted(row["files"])), "|".join(row.get("threedsen", [])),
            "|".join(row.get("others", [])), "" if bezel is None else str(bezel),
        ])
    with open(os.path.join(OUT, "gamedb_roms.csv"), "w", encoding="utf-8", newline="\n") as file:
        file.write(buffer.getvalue())


def main() -> None:
    if "--refresh" in sys.argv:
        refresh()
        return
    folder = sys.argv[1]
    previous = read_previous()
    dat_path, bezel_path = option("--dat"), option("--bezels")
    dat = dat_names(dat_path) if dat_path else None
    bezels = bezel_files(bezel_path) if bezel_path else None
    rows: dict[int, dict] = {}
    seen_games: set[str] = set()
    hackset: dict[int, dict] = {}
    for file in sorted(os.listdir(folder)):
        if not file.endswith(".json"):
            continue
        game = file[: -len(".json")]
        try:
            data = json.load(open(os.path.join(folder, file), encoding="utf-8"))
        except (OSError, ValueError):
            continue
        if not isinstance(data, dict):
            continue
        seen_games.add(game)
        for entry in data.values():
            header = entry.get("nesheaderinfo") or {}
            crc_text = header.get("rom_crc32")
            if not crc_text:
                continue
            crc = int(crc_text, 16)
            row = hackset.setdefault(crc, {
                "game": game, "no_intro_name": "", "md5": (header.get("rom_md5") or "").lower(),
                "files": set(), "games": set(),
            })
            row["games"].add(game)
            nointro = entry.get("nointro") or {}
            if nointro.get("name") and not row["no_intro_name"]:
                row["no_intro_name"] = nointro["name"]
                row["game"] = game
            goodset = entry.get("goodset") or {}
            if goodset.get("crc"):
                row["files"].add(goodset["crc"].upper())

    for crc, row in hackset.items():
        if row["no_intro_name"]:
            rows[crc] = row

    # ROM images the Hackset does not know (homebrews), recorded by tools/extra_rom.py.
    with open(os.path.join(ROOT, "profiles", "extra_roms.csv"), encoding="utf-8", newline="") as file:
        for record in csv.DictReader(line for line in file if not line.startswith("#")):
            crc = int(record["data_crc"], 16)
            if crc in hackset:
                sys.exit(f"profiles/extra_roms.csv: {record['data_crc']} is in the Hackset already")
            rows[crc] = {
                "game": record["game"], "no_intro_name": "", "md5": record["data_md5"].lower(),
                "files": {record["file_crc32"].upper()}, "games": {record["game"]},
            }

    warnings = []
    for crc, (game, source) in sorted(rust_tables().items()):
        if crc in hackset:
            rows[crc] = hackset[crc]
            if game and game != rows[crc]["game"]:
                warnings.append(f"{crc:08X}: {source} says '{game}', the Hackset '{rows[crc]['game']}'")
        elif crc in rows:
            pass
        elif game:
            rows[crc] = {"game": game, "no_intro_name": "", "md5": "", "files": set(), "games": {game}}
            warnings.append(f"{crc:08X}: not in the Hackset, kept as '{game}' ({source})")
        else:
            warnings.append(f"{crc:08X}: not in the Hackset and no game given ({source}), left out")

    profiles = {}
    index = os.path.join(ROOT, "profiles", "index.csv")
    with open(index, encoding="utf-8", newline="") as file:
        for record in csv.DictReader(line for line in file if not line.startswith("#")):
            # The file name only: the app finds the profile by name, wherever it is built in from.
            profiles[record["game"]] = os.path.basename(record["profile"])
            if not os.path.isfile(os.path.join(ROOT, "profiles", record["profile"])):
                sys.exit(f"profiles/index.csv: no file {record['profile']}")
    games_with_rows = {row["game"] for row in rows.values()}
    for game in profiles:
        if game not in games_with_rows:
            sys.exit(f"profiles/index.csv: no ROM of the game '{game}'")
    for path in glob.glob(os.path.join(ROOT, "profiles", "*.3dn")):
        if os.path.basename(path) not in profiles.values():
            sys.exit(f"profiles/index.csv: no line for {os.path.basename(path)}")

    # The 3dSen profiles of each game, by name (profiles/3dsen_names.csv): a profile restricted to
    # some images goes on those images, else on its game. A data CRC No-Intro does not list (a
    # hack) brings its Hackset image into the database.
    threedsen_of_game: dict[str, list[str]] = {}
    by_no_intro = {row["no_intro_name"]: crc for crc, row in rows.items() if row["no_intro_name"]}
    names = os.path.join(ROOT, "profiles", "3dsen_names.csv")
    with open(names, encoding="utf-8", newline="") as file:
        for record in csv.DictReader(line for line in file if not line.startswith("#")):
            profile, game, only = record["profile"], record["game"], record["only"]
            if not game:
                continue
            if game not in {row["game"] for row in rows.values()}:
                sys.exit(f"profiles/3dsen_names.csv: {profile}: no ROM of the game '{game}'")
            if not only:
                threedsen_of_game.setdefault(game, []).append(profile)
                continue
            for item in only.split(";"):
                if re.fullmatch(r"[0-9A-Fa-f]{8}", item):
                    crc = int(item, 16)
                    if crc not in rows and crc in hackset:
                        rows[crc] = hackset[crc]
                elif item in by_no_intro:
                    crc = by_no_intro[item]
                else:
                    sys.exit(f"profiles/3dsen_names.csv: {profile}: no image '{item}'")
                if crc not in rows:
                    sys.exit(f"profiles/3dsen_names.csv: {profile}: no image {item}")
                rows[crc].setdefault("threedsen", []).append(profile)
    games_with_rows = {row["game"] for row in rows.values()}

    for crc, row in rows.items():
        other_names_and_bezel(crc, row, dat, bezels, previous)
    write_roms(rows)

    buffer = io.StringIO()
    buffer.write("# Generated by tools/gamedb_build.py from profiles/index.csv and profiles/3dsen_names.csv.\n")
    buffer.write("# game,profile,3dsen_profiles\n")
    writer = csv.writer(buffer, lineterminator="\n")
    for game in sorted(games_with_rows):
        writer.writerow([game, profiles.get(game, ""), "|".join(threedsen_of_game.get(game, []))])
    with open(os.path.join(OUT, "gamedb_games.csv"), "w", encoding="utf-8", newline="\n") as file:
        file.write(buffer.getvalue())

    for warning in warnings:
        print("warning:", warning)
    print(f"{len(rows)} ROMs, {len(games_with_rows)} games, {len(profiles)} profiles -> {os.path.normpath(OUT)}")


if __name__ == "__main__":
    main()
