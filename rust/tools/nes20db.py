"""Lot NES20DB: audit and bench tools for the public NES 2.0 ROM header database
(`nes20db.xml`, NewRisingSun) against Zaxnes's own tables and the owner's ROM collections.

Nothing here is run by the build; every result is written to the output directory given.

    python -I tools/nes20db.py audit  <nes20db.xml> <out dir>
        What a rebuild from that database would change: cartdb.csv rows (cartdb_diffs.csv),
        the expansion table, the mapper numbers (mappers.csv), report.json.
    python -I tools/nes20db.py scan   <nes20db.xml> <out dir> <dir|.nes|.zip|.7z>...
        The data CRC of every image of the collections, and what the database says of it
        (collection_hits.csv). Archives are read in memory (zip) or one at a time (7z, through
        the 7-Zip command line named by the SEVENZIP variable, `7z` by default).
    python -I tools/nes20db.py bench-prep <nes20db.xml> <out dir> <bench dir> [--per N | --pairs M.S,...]
        From collection_hits.csv: up to N images per mapper number (5 by default) plus every image
        whose header disagrees with the database, each written twice: its own header (orig/) and
        a NES 2.0 header built from the database (nes2/). With --pairs, every image the database
        puts on one of the listed mapper.submapper pairs instead (a submapper's own bench).
        Then run, from rust/:
            zax-harness golden-core <bench>/orig <bench>/orig.jsonl 900
            zax-harness golden-core <bench>/nes2 <bench>/nes2.jsonl 900
    python -I tools/nes20db.py changes <old nes20db.xml> <new nes20db.xml> <out.csv>
        Lot 9, at every database release: one row per data CRC and field the two builds give
        differently (added and removed dumps included), the form the selective NES 2.0 header
        update the owner considered would read (crc, field, old, new, title).
    python -I tools/nes20db.py stale-table <old nes20db.xml> <new nes20db.xml> <out.rs>
        Lot 10a: the Rust table of the fields a NES 2.0 header written from the old build may
        carry stale (`crates/zax-nes/src/rom/nes20db_stale.rs`): per data CRC, the field, the old
        value and the new one, for the fields a header holds (not the ROM sizes, the trainer or
        the misc ROMs, which describe another dump).
    python -I tools/nes20db.py bench-report <bench dir> [--baseline <runtime.csv>]
        Verdict per image (ok, frozen, blank, refused) for both headers, runtime.csv; with a
        baseline, every image that was ok and is not any more is a regression (exit code 1).
"""

import collections
import csv
import html
import io
import json
import os
import re
import shutil
import subprocess
import sys
import zipfile
import zlib

RUST = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
CARTDB = os.path.join(RUST, "crates", "zax-nes", "data", "cartdb.csv")
EXPANSION = os.path.join(RUST, "crates", "zax-gamedb", "data", "gamedb_expansion.csv")
REGISTRY = os.path.join(RUST, "crates", "zax-nes", "src", "cartridges", "registry.rs")


def attr(body, tag, name):
    found = re.search(r"<%s\b[^>]*\b%s=\"([^\"]*)\"" % (tag, name), body)
    return found.group(1) if found else None


def read_database(path):
    """Every `<game>` of the database, keyed by its data CRC (upper-case hexadecimal)."""
    games = {}
    text = open(path, encoding="utf-8").read()
    for title, body in re.findall(r"<game>\s*<!--(.*?)-->(.*?)</game>", text, re.S):
        number = lambda tag, name: int(attr(body, tag, name) or 0)
        games[attr(body, "rom", "crc32").upper()] = dict(
            title=html.unescape(title.strip()), prg=number("prgrom", "size"),
            chr=number("chrrom", "size"), chrram=number("chrram", "size"),
            chrnvram=number("chrnvram", "size"), prgram=number("prgram", "size"),
            prgnvram=number("prgnvram", "size"), trainer=number("trainer", "size"),
            mapper=number("pcb", "mapper"), sub=number("pcb", "submapper"),
            mirroring=attr(body, "pcb", "mirroring"), battery=number("pcb", "battery"),
            console=number("console", "type"), region=number("console", "region"),
            expansion=number("expansion", "type"), vs_hardware=number("vs", "hardware"),
            vs_ppu=number("vs", "ppu"), misc=number("miscrom", "number"))
    return games


def read_cartdb():
    rows = {}
    for line in open(CARTDB, encoding="utf-8"):
        if line.startswith("#"):
            continue
        f = line.rstrip("\n").split(",")
        rows[f[0].upper()] = f
    return rows


def zaxnes_mappers():
    """The numbers of `registry::SUPPORTED_MAPPERS` (every board feature counted)."""
    source = open(REGISTRY, encoding="utf-8").read()
    table = source[source.index("pub const SUPPORTED_MAPPERS"):]
    table = table[:table.index("];")]
    return {int(n) for n in re.findall(r"^\s*(\d+),", table, re.M)}


def effective_cartdb(f):
    """What `cartdb::corrected_header` takes from a cartdb.csv row."""
    num = lambda x: int(x) if x.isdigit() else 0
    chip, mapper, sub = f[11], int(f[2]), num(f[3])
    if not sub:
        sub = {(4, "MMC3A"): 4, (1, "MMC1A"): 3}.get((mapper, chip), 1 if mapper == 4 and chip.startswith("MMC6") else 0)
    eeprom = int(f[8][1:]) if f[8].startswith("b") else 0
    sram = 0 if eeprom else num(f[8]) * 1024
    return dict(mapper=mapper, sub=sub, prgram=max(num(f[7]) * 1024 + sram, 8192), nv=eeprom or sram,
                chrram=num(f[6]) * 1024 if num(f[5]) == 0 and num(f[6]) * 1024 > 32768 else None,
                battery=f[9] == "1", four=f[10] == "4",
                region={"NesPal": "Pal", "Dendy": "Dendy"}.get(f[1], "Ntsc"))


def effective_database(g):
    eeprom = g["prgnvram"] if g["prgnvram"] in (128, 256, 512) else 0
    sram = 0 if eeprom else g["prgnvram"]
    return dict(mapper=g["mapper"], sub=g["sub"], prgram=max(g["prgram"] + sram, 8192), nv=eeprom or sram,
                chrram=g["chrram"] if g["chr"] == 0 and g["chrram"] > 32768 else None,
                battery=bool(g["battery"]), four=g["mirroring"] == "4",
                region={1: "Pal", 3: "Dendy"}.get(g["region"], "Ntsc"))


def audit(xml, out):
    os.makedirs(out, exist_ok=True)
    games, cartdb, supported = read_database(xml), read_cartdb(), zaxnes_mappers()
    report = {"games": len(games), "cartdb_rows": len(cartdb)}
    diffs = []
    for crc, f in cartdb.items():
        g = games.get(crc)
        if not g:
            continue
        if int(f[4] or 0) * 1024 != g["prg"] or int(f[5] or 0) * 1024 != g["chr"]:
            diffs.append((crc, "sizes", f"{f[4]}/{f[5]}", f"{g['prg'] // 1024}/{g['chr'] // 1024}", g["title"]))
            continue
        a, b = effective_cartdb(f), effective_database(g)
        diffs.extend((crc, k, a[k], b[k], g["title"]) for k in a if a[k] != b[k])
    with open(os.path.join(out, "cartdb_diffs.csv"), "w", encoding="utf-8", newline="") as file:
        w = csv.writer(file)
        w.writerow(["crc", "field", "cartdb", "nes20db", "title"])
        w.writerows(sorted(diffs, key=lambda d: (d[1], d[4])))
    report["cartdb"] = dict(only_cartdb=sum(1 for c in cartdb if c not in games),
                            only_nes20db=sum(1 for c in games if c not in cartdb),
                            field_changes=dict(collections.Counter(d[1] for d in diffs)))
    per = collections.defaultdict(list)
    for g in games.values():
        per[g["mapper"]].append(g["title"])
    with open(os.path.join(out, "mappers.csv"), "w", encoding="utf-8", newline="") as file:
        w = csv.writer(file)
        w.writerow(["mapper", "games", "zaxnes", "example"])
        for m in sorted(per):
            w.writerow([m, len(per[m]), m in supported, per[m][0]])
    missing = [m for m in per if m not in supported]
    report["mappers"] = dict(in_database=len(per), missing=len(missing),
                             missing_entries=sum(len(per[m]) for m in missing),
                             supported_not_in_database=sorted(supported - set(per)))
    json.dump(report, open(os.path.join(out, "report.json"), "w", encoding="utf-8"), ensure_ascii=False, indent=1)
    print(json.dumps(report, ensure_ascii=True, indent=1))


def parse_image(image):
    if len(image) < 16 or image[:4] != b"NES\x1a":
        return None
    nes20 = (image[7] & 0x0C) == 0x08
    prg = image[4] | ((image[9] & 0x0F) << 8 if nes20 else 0)
    chr_ = image[5] | ((image[9] & 0xF0) << 4 if nes20 else 0)
    mapper = (image[6] >> 4) | (image[7] & 0xF0)
    if nes20:
        mapper |= (image[8] & 0x0F) << 8
    elif any(image[12:16]):
        mapper = image[6] >> 4
    start = 16 + (512 if image[6] & 4 else 0)
    end = min(len(image), start + prg * 16384 + chr_ * 8192)
    return dict(nes20=nes20, mapper=mapper, sub=(image[8] >> 4) if nes20 else 0,
                crc=f"{zlib.crc32(image[start:end]) & 0xFFFFFFFF:08X}",
                crc_tail=f"{zlib.crc32(image[16:]) & 0xFFFFFFFF:08X}")


def each_image(paths, scratch):
    """(where, name, bytes) of every .nes under the paths, archives included."""
    sevenzip = os.environ.get("SEVENZIP", "7z")

    def inside(name, data, where):
        if name.lower().endswith(".nes"):
            yield where, name, data
        elif name.lower().endswith(".zip"):
            try:
                with zipfile.ZipFile(io.BytesIO(data)) as z:
                    for info in z.infolist():
                        if info.file_size < 64 << 20:
                            yield from inside(info.filename, z.read(info), where + "!" + name)
            except zipfile.BadZipFile:
                return

    def walk(path):
        if os.path.isdir(path):
            for root, _, files in os.walk(path):
                for f in sorted(files):
                    yield from walk(os.path.join(root, f))
        elif path.lower().endswith(".7z"):
            target = os.path.join(scratch, "x")
            shutil.rmtree(target, ignore_errors=True)
            subprocess.run([sevenzip, "x", "-y", "-o" + target, path],
                           stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            for root, _, files in os.walk(target):
                for f in sorted(files):
                    full = os.path.join(root, f)
                    if os.path.getsize(full) < 64 << 20:
                        yield from inside(f, open(full, "rb").read(), path)
            shutil.rmtree(target, ignore_errors=True)
        elif path.lower().endswith(".zip"):
            with zipfile.ZipFile(path) as z:
                for info in z.infolist():
                    if info.file_size < 64 << 20 and info.filename.lower().endswith((".nes", ".zip")):
                        yield from inside(info.filename, z.read(info), path)
        elif path.lower().endswith(".nes"):
            yield os.path.dirname(path), os.path.basename(path), open(path, "rb").read()

    for p in paths:
        yield from walk(p)


def scan(xml, out, paths):
    games, cartdb = read_database(xml), read_cartdb()
    diffs = collections.defaultdict(list)
    diff_path = os.path.join(out, "cartdb_diffs.csv")
    if os.path.exists(diff_path):
        for r in csv.DictReader(open(diff_path, encoding="utf-8")):
            diffs[r["crc"]].append(f"{r['field']}: {r['cartdb']} -> {r['nes20db']}")
    rows = []
    for where, name, image in each_image(paths, out):
        p = parse_image(image)
        if not p:
            continue
        key = p["crc"] if p["crc"] in games or p["crc"] in cartdb else p["crc_tail"]
        g = games.get(key)
        notes = [] if p["nes20"] else [f"cartdb {d}" for d in diffs.get(key, [])]
        if g and key not in cartdb and not p["nes20"]:
            notes.append("new database entry")
        if g and (g["mapper"], g["sub"]) != (p["mapper"], p["sub"] if p["nes20"] else g["sub"]):
            notes.append(f"header {p['mapper']}.{p['sub']} != database {g['mapper']}.{g['sub']}")
        rows.append(dict(where=where, name=name, crc=key, nes20=p["nes20"], header_mapper=p["mapper"],
                         header_sub=p["sub"], in_cartdb=key in cartdb, in_nes20db=bool(g),
                         nes20db_title=g["title"] if g else "", notes=" | ".join(notes)))
    with open(os.path.join(out, "collection_hits.csv"), "w", encoding="utf-8", newline="") as file:
        w = csv.DictWriter(file, fieldnames=list(rows[0]))
        w.writeheader()
        w.writerows(rows)
    print(f"{len(rows)} images, {sum(1 for r in rows if r['notes'])} with a note")


def shift(n):
    if n <= 0:
        return 0
    s = 0
    while (64 << s) < n:
        s += 1
    return s


def nes2_header(g, image):
    prg16, chr8 = g["prg"] // 16384, g["chr"] // 8192
    h = bytearray(b"NES\x1a" + bytes(12))
    h[4], h[5] = prg16 & 0xFF, chr8 & 0xFF
    mirroring = {"V": 1, "4": 8}.get(g["mirroring"], 0)
    h[6] = ((g["mapper"] & 0x0F) << 4) | mirroring | (2 if g["battery"] else 0) | (4 if g["trainer"] else 0)
    console = min(g["console"], 3)
    h[7] = (g["mapper"] & 0xF0) | 0x08 | console
    h[8] = ((g["sub"] & 0x0F) << 4) | ((g["mapper"] >> 8) & 0x0F)
    h[9] = ((chr8 >> 8) << 4) | (prg16 >> 8)
    h[10] = shift(g["prgram"]) | (shift(g["prgnvram"]) << 4)
    h[11] = shift(g["chrram"]) | (shift(g["chrnvram"]) << 4)
    h[12] = g["region"] & 3
    h[13] = (g["vs_ppu"] | (g["vs_hardware"] << 4)) if g["console"] == 1 else (g["console"] if g["console"] >= 3 else 0)
    h[14], h[15] = g["misc"], g["expansion"] & 0x3F
    start = 16 + (512 if image[6] & 4 else 0)
    trainer = image[16:start] if g["trainer"] else b""
    return bytes(h) + trainer + image[start:]


def bench_prep(xml, out, bench, per, pairs=None):
    games, supported = read_database(xml), zaxnes_mappers()
    rows = list(csv.DictReader(open(os.path.join(out, "collection_hits.csv"), encoding="utf-8")))
    chosen, counts = {}, collections.Counter()
    for r in sorted(rows, key=lambda r: (0 if "[!" in r["name"] else 1, r["name"])):
        g = games.get(r["crc"])
        if not g or g["mapper"] not in supported or r["crc"] in chosen:
            continue
        disagrees = "!= database" in r["notes"]
        if pairs is not None:
            if (g["mapper"], g["sub"]) in pairs:
                chosen[r["crc"]] = r
        elif disagrees or counts[g["mapper"]] < per:
            chosen[r["crc"]] = r
            counts[g["mapper"]] += 1
    want = collections.defaultdict(dict)
    for crc, r in chosen.items():
        want[r["where"]][r["name"]] = crc
    for sub in ("orig", "nes2"):
        os.makedirs(os.path.join(bench, sub), exist_ok=True)
    index = []
    for where in want:
        for _, name, image in each_image([where.split("!")[0]], bench):
            crc = want[where].get(name)
            if not crc or any(i["crc"] == crc for i in index):
                continue
            g = games[crc]
            file = f"m{g['mapper']:03d}_{crc}.nes"
            open(os.path.join(bench, "orig", file), "wb").write(image)
            open(os.path.join(bench, "nes2", file), "wb").write(nes2_header(g, image))
            p = parse_image(image)
            index.append(dict(file=file, crc=crc, mapper=g["mapper"], sub=g["sub"], header_mapper=p["mapper"],
                              header_sub=p["sub"], header_nes20=p["nes20"], title=g["title"]))
    json.dump(index, open(os.path.join(bench, "index.json"), "w", encoding="utf-8"), ensure_ascii=False, indent=0)
    print(f"{len(index)} images for {len({i['mapper'] for i in index})} mapper numbers")


def verdict(record):
    if record is None:
        return "missing"
    if not record.get("load_ok"):
        return "refused"
    pixels = record.get("pixel_sha256", {})
    if len(set(pixels.values())) <= 1:
        return "frozen"
    tiles = [int(v.split(":")[0]) for v in record.get("tiles_sha256", {}).values()]
    if tiles and max(tiles) == 0:
        return "no tiles"
    return "ok"


def bench_report(bench, baseline):
    index = {i["file"]: i for i in json.load(open(os.path.join(bench, "index.json"), encoding="utf-8"))}
    runs = {}
    for side in ("orig", "nes2"):
        runs[side] = {}
        path = os.path.join(bench, side + ".jsonl")
        if os.path.exists(path):
            for line in open(path, encoding="utf-8"):
                try:
                    record = json.loads(line)
                except json.JSONDecodeError:
                    continue  # a line cut short by an interrupted run
                runs[side][record["rom"]] = record
    rows = []
    for file, i in sorted(index.items()):
        rows.append(dict(file=file, crc=i["crc"], mapper=i["mapper"], sub=i["sub"], header=f"{i['header_mapper']}.{i['header_sub']}",
                         orig=verdict(runs["orig"].get(file)), nes2=verdict(runs["nes2"].get(file)), title=i["title"]))
    with open(os.path.join(bench, "runtime.csv"), "w", encoding="utf-8", newline="") as file:
        w = csv.DictWriter(file, fieldnames=list(rows[0]))
        w.writeheader()
        w.writerows(rows)
    print("verdicts", dict(collections.Counter((r["orig"], r["nes2"]) for r in rows)))
    if not baseline:
        return 0
    before = {r["file"]: r for r in csv.DictReader(open(baseline, encoding="utf-8"))}
    regressions = [(r, before[r["file"]]) for r in rows if r["file"] in before
                   and any(before[r["file"]][s] == "ok" and r[s] != "ok" for s in ("orig", "nes2"))]
    gains = [r for r in rows if r["file"] in before
             and any(before[r["file"]][s] != "ok" and r[s] == "ok" for s in ("orig", "nes2"))]
    for r, b in regressions:
        print(f"REGRESSION {r['file']} orig {b['orig']}->{r['orig']} nes2 {b['nes2']}->{r['nes2']} {r['title']}")
    for r in gains:
        print(f"gain {r['file']} {r['title']}")
    return 1 if regressions else 0


CHANGE_FIELDS = ("mapper", "sub", "mirroring", "battery", "prg", "chr", "chrram", "chrnvram",
                 "prgram", "prgnvram", "trainer", "console", "region", "expansion", "vs_hardware",
                 "vs_ppu", "misc")


def changes(old_xml, new_xml, out_csv):
    """Every per-CRC field difference between two builds of the database (lot 9)."""
    old, new = read_database(old_xml), read_database(new_xml)
    rows = []
    for crc in sorted(set(old) | set(new)):
        a, b = old.get(crc), new.get(crc)
        if a is None or b is None:
            g = a or b
            rows.append((crc, "dump", "" if a is None else "present", "" if b is None else "present",
                         g["title"]))
            continue
        for field in CHANGE_FIELDS:
            if a[field] != b[field]:
                rows.append((crc, field, a[field], b[field], b["title"]))
    with open(out_csv, "w", encoding="utf-8", newline="") as file:
        w = csv.writer(file)
        w.writerow(["crc", "field", "old", "new", "title"])
        w.writerows(rows)
    counts = collections.Counter(r[1] for r in rows)
    print(f"{len(rows)} differences: " + ", ".join(f"{k} {v}" for k, v in sorted(counts.items())))


STALE_FIELDS = {"mapper": "Mapper", "sub": "Submapper", "mirroring": "Mirroring",
                "battery": "Battery", "prgram": "PrgRam", "prgnvram": "PrgNvram",
                "chrram": "ChrRam", "chrnvram": "ChrNvram", "console": "Console",
                "region": "Region", "expansion": "Expansion", "vs_ppu": "VsPpu",
                "vs_hardware": "VsHardware"}
MIRRORING_CODE = {"H": 0, "V": 1, "4": 2, "1": 3}


def stale_table(old_xml, new_xml, out_rs):
    """Lot 10a: the fields the two builds give differently, as a sorted Rust table."""
    old, new = read_database(old_xml), read_database(new_xml)
    rows = []
    for crc in sorted(set(old) & set(new), key=lambda c: int(c, 16)):
        a, b = old[crc], new[crc]
        for field, variant in STALE_FIELDS.items():
            if a[field] == b[field]:
                continue
            value = (lambda v: MIRRORING_CODE[v]) if field == "mirroring" else int
            rows.append((int(crc, 16), variant, value(a[field]), value(b[field]), b["title"]))
    with open(out_rs, "w", encoding="utf-8", newline="\n") as file:
        file.write("// Generated by `tools/nes20db.py stale-table` (lot NES20DB 10a): every field the\n"
                   f"// NES 2.0 header database of {database_date(old_xml)} gives a dump differently from\n"
                   f"// the build of {database_date(new_xml)}, by data CRC. Do not edit by hand.\n\n"
                   "use super::{Field, Stale};\n\n"
                   "#[rustfmt::skip]\n"
                   f"pub(super) static STALE: [Stale; {len(rows)}] = [\n")
        for crc, variant, a, b, title in rows:
            title = title.replace("\\", "/").replace("*/", "* /")
            file.write(f"    Stale {{ crc: 0x{crc:04X}_{crc & 0xFFFF:04X}, field: Field::{variant}, "
                       f"old: {a}, new: {b} }}, // {title}\n".replace(f"0x{crc:04X}_", f"0x{crc >> 16:04X}_"))
        file.write("];\n")
    print(f"{len(rows)} stale fields on {len({r[0] for r in rows})} dumps")


def database_date(path):
    match = re.search(r'<nes20db date="([^"]+)"', open(path, encoding="utf-8").read(4096))
    return match.group(1) if match else "?"


def main():
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    args = sys.argv[1:]
    if args[:1] == ["audit"] and len(args) == 3:
        audit(args[1], args[2])
    elif args[:1] == ["scan"] and len(args) >= 4:
        scan(args[1], args[2], args[3:])
    elif args[:1] == ["bench-prep"] and len(args) == 6 and args[4] == "--pairs":
        pairs = {tuple(int(n) for n in pair.split(".")) for pair in args[5].split(",")}
        bench_prep(args[1], args[2], args[3], 0, pairs)
    elif args[:1] == ["bench-prep"] and len(args) in (4, 6):
        bench_prep(args[1], args[2], args[3], int(args[5]) if len(args) == 6 else 5)
    elif args[:1] == ["changes"] and len(args) == 4:
        changes(args[1], args[2], args[3])
    elif args[:1] == ["stale-table"] and len(args) == 4:
        stale_table(args[1], args[2], args[3])
    elif args[:1] == ["bench-report"] and len(args) in (2, 4):
        sys.exit(bench_report(args[1], args[3] if len(args) == 4 else None))
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main()
