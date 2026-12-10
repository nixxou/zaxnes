"""Builds `crates/zax-gamedb/data/gamedb_expansion.csv`: the ROM images whose expansion device is
a Zapper, by data CRC (lot CONTROLLER, phase P3).

Source: the public NES 2.0 ROM header database (`nes20db.xml`, NewRisingSun), the same one the
VS. System table of `crates/zax-nes/src/vs/roms.rs` was made from. Each `<game>` entry gives the
CRC-32 of the data without the header (`<rom crc32= />`, the key `builtin_patches::data_crc`
computes) and its Default Expansion Device (`<expansion type= />`, byte 15 of a NES 2.0 header,
nesdev wiki "NES 2.0"):

    $02  Four Score       -> fourscore   the NES adapter for four players
    $03  Famicom 4 players -> famicom4   the Famicom's adapter, simple protocol
    $08  Zapper ($4017)   -> zapper      a Zapper on port 2
    $0B, $0C  Power Pad   -> powerpad_a, powerpad_b      side A or B up
    $0D, $0E  Family Trainer -> ftrainer_a, ftrainer_b   side A or B up
    $1A  Pokkun Moguraa   -> moguraa     Tsukuda's whack-a-mole mat, read as the Family Trainer
    $0F  Arkanoid paddle (NES)     -> vaus
    $10, $11  Arkanoid paddle (Famicom) -> vaus_famicom
    $29  Super NES mouse  -> snesmouse
    $1F  R.O.B., gyro set -> rob_gyro    the robot in front of the screen (Gyromite)
    $2E  R.O.B., block set -> rob_block  (Stack-Up)
    $09  Two Zappers      -> zappers     a Zapper on each port
    $0A  Bandai Hyper Shot -> hypershot  a Zapper on port 2 with buttons of its own
    $12  Konami Hyper Shot -> konami_hypershot  Run and Jump pairs on the expansion port
    $13  Coconuts Pachinko -> pachinko   a pad with a lever, on the expansion port
    $14  Exciting Boxing  -> exciting_boxing   Konami's punching bag
    $15  Jissen Mahjong   -> jissen_mahjong    Capcom's mahjong controller
    $16  Party Tap        -> party_tap         Yonezawa's six quiz buttons
    $17  Oeka Kids tablet -> oeka_kids         Bandai's drawing tablet
    $21  Turbo File       -> turbo_file        ASCII's save storage
    $22  Battle Box       -> battle_box        IGS's save storage
    $18  Barcode Battler  -> barcode_battler   Epoch's reader on the expansion port (Barcode World)
    $20  Data Recorder    -> data_recorder     Nintendo's cassette player (level editors)
    $23  Family BASIC keyboard -> family_keyboard  the keyboard, its Data Recorder behind it
    $24  Dongda PEC-586 keyboard -> pec586_keyboard  read one key at a time, a tape behind it
    $26  Subor keyboard   -> subor_keyboard    a PC keyboard of Subor's learning machines
    $27  Subor keyboard + mouse (3x8 bits) -> subor_mouse_3x8
    $28  Subor keyboard + mouse (24 bits)  -> subor_mouse_24

Every other device is left out: the standard controllers ($01) are the default of an image the
table does not hold, the VS. System ones ($04, $05, $07) are the cabinet's wiring, which
`vs/roms.rs` already holds, and the other accessories are not emulated.

    gamedb_expansion.csv: data_crc,device,title

`title` is the entry's comment in the database (its category and file name), kept so that a line
can be read; nothing uses it. Lines are sorted by CRC; `build.rs` turns the file into a table.

Run:  python tools/gamedb_expansion.py <nes20db.xml>
"""

import csv
import html
import io
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "..", "crates", "zax-gamedb", "data", "gamedb_expansion.csv")
# NES 2.0 byte 15, Default Expansion Device: the ones the table keeps.
DEVICES = {
    2: "fourscore", 3: "famicom4", 8: "zapper", 9: "zappers", 10: "hypershot",
    11: "powerpad_a", 12: "powerpad_b", 13: "ftrainer_a", 14: "ftrainer_b", 26: "moguraa",
    15: "vaus", 16: "vaus_famicom", 17: "vaus_famicom", 41: "snesmouse",
    31: "rob_gyro", 46: "rob_block", 18: "konami_hypershot", 19: "pachinko",
    20: "exciting_boxing", 21: "jissen_mahjong", 22: "party_tap", 23: "oeka_kids", 33: "turbo_file", 34: "battle_box",
    24: "barcode_battler",
    32: "data_recorder",
    35: "family_keyboard",
    36: "pec586_keyboard",
    38: "subor_keyboard",
    39: "subor_mouse_3x8",
    40: "subor_mouse_24",
    47: "city_patrolman",
    # NintendulatorNRS's own codes past byte 15's six bits (`MapperInterface.h`): the UM6578's
    # PS/2 keyboard and serial mouse ($41) and its PS/2 mouse ($42).
    65: "um6578_keyboard",
    66: "um6578_mouse",
}
# Images the 2021 database gives a standard pad that NintendulatorNRS plugs a device for (lot
# UM6578): data_crc -> device, title.
OVERRIDES = {
    0x715D66AE: ("um6578_mouse", "Plug-and-Play\\Go! Go! Conny-chan Mouse (NintendulatorNRS: PS/2 mouse)"),
}


def main() -> None:
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    text = open(sys.argv[1], encoding="utf-8").read()
    date = re.search(r'<nes20db date="([^"]*)"', text)
    rows: dict[int, tuple[str, str]] = {}
    games = re.findall(r"<game>\s*<!--(.*?)-->(.*?)</game>", text, re.S)
    for title, body in games:
        crc = re.search(r'<rom [^>]*crc32="([0-9A-Fa-f]{8})"', body)
        device = re.search(r'<expansion type="(\d+)"', body)
        if not crc or not device or int(device.group(1)) not in DEVICES:
            continue
        key = int(crc.group(1), 16)
        name = html.unescape(title.strip())
        kind = DEVICES[int(device.group(1))]
        if key in rows and rows[key][0] != kind:
            sys.exit(f"{key:08X}: two devices ({rows[key]} and {kind}, {name})")
        rows.setdefault(key, (kind, name))
    for key, row in OVERRIDES.items():
        rows[key] = row
    out = io.StringIO(newline="")
    build = date.group(1) if date else "unknown"
    out.write("# Generated by tools/gamedb_expansion.py from the NES 2.0 ROM header database\n")
    out.write(f"# (nes20db.xml, NewRisingSun), build {build}, {len(games)} games: the images whose\n")
    out.write("# Default Expansion Device is a Zapper on port 2 (zapper), two Zappers (zappers)\n")
    out.write("# a Bandai Hyper Shot (hypershot) or an adapter for four players (fourscore, famicom4).\n")
    out.write("# data_crc,device,title\n")
    writer = csv.writer(out, lineterminator="\n")
    for key in sorted(rows):
        writer.writerow([f"{key:08X}", *rows[key]])
    with open(OUT, "w", encoding="utf-8", newline="") as file:
        file.write(out.getvalue())
    print(f"{len(rows)} images of {len(games)} games -> {os.path.normpath(OUT)}")


if __name__ == "__main__":
    main()
