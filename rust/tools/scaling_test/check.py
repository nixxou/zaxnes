"""Checks the pixel aspect, the overscan and the scaling of the 2D picture on screenshots of the
scaling test ROMs (lot SCALING). Runs zaxnes in smoke-test mode once per case, then measures the
picture in each shot and compares it with what the settings ask.

Usage: python -I check.py <zaxnes.exe> <rom folder> <work folder> [case ...]

The rom folder holds the ROMs make_roms.py writes. Each case runs with a fresh user data folder
under the work folder; its shot and log stay there. Exit status 0 when every case passes.

What is measured, in screen pixels: the picture's height (twice the distance from the view's
centre to its bottom edge: the picture is centred, and the menu bar may cover its top), its
width (along a row three quarters down, below any open menu), and the size of the tiles (the
runs between two colour changes, which are 8 console pixels). From them: the console rows shown,
the pixel aspect, and whether the scaling is a whole multiple.
"""

import json
import subprocess
import sys
from pathlib import Path

from PIL import Image

VIEW = (1600, 900)
NTSC, PAL = 8 / 7, 9_440_000 * 240 / (6_384_411 * 256)

# name, ROM region, settings, expected: rows shown, pixel aspect (None: not checked),
# integer rows, integer columns, fills the height, fills the width.
CASES = [
    ("ntsc-auto", "USA", {"video.pixel_aspect": 0}, dict(rows=224, aspect=NTSC, fill_h=True)),
    ("pal-auto", "Europe", {"video.pixel_aspect": 0}, dict(rows=240, aspect=PAL, fill_h=True)),
    ("dendy-auto", "Russia", {"video.pixel_aspect": 0}, dict(rows=240, aspect=PAL, fill_h=True)),
    ("ntsc-87-on-pal", "Europe", {"video.pixel_aspect": 1}, dict(rows=240, aspect=NTSC)),
    # The default pixel aspect: square (the other cases pin Auto unless they say otherwise).
    ("ntsc-square", "USA", {}, dict(rows=224, aspect=1.0, defaults=True)),
    ("ntsc-43", "USA", {"video.pixel_aspect": 3}, dict(rows=224, picture_ratio=4 / 3)),
    ("ntsc-stretch", "USA", {"video.pixel_aspect": 4}, dict(rows=224, fill_h=True, fill_w=True)),
    ("ntsc-no-overscan", "USA", {"video.overscan_ntsc_top": 0, "video.overscan_ntsc_bottom": 0},
     dict(rows=240, aspect=NTSC)),
    ("ntsc-int-rows", "USA", {"video.scaling": 2}, dict(rows=224, aspect=NTSC, int_rows=True)),
    ("ntsc-int-strict", "USA", {"video.scaling": 3},
     dict(rows=224, int_rows=True, int_cols=True, aspect=5 / 4)),
    # 900 rows: x5 would need 180 rows, 22 more a side, beyond the 12 the fill allows: x4 stays.
    ("ntsc-int-fill", "USA", {"video.scaling": 2, "video.scaling_fill_height": True},
     dict(rows=224, aspect=NTSC, int_rows=True)),
    ("pal-int-rows", "Europe", {"video.scaling": 2}, dict(rows=240, aspect=PAL, int_rows=True)),
    # 1080 rows: x4 leaves 184 rows of black; the fill cuts 4 more a side, 216 rows at x5.
    ("ntsc-int-fill-1080", "USA", {"video.scaling": 2, "video.scaling_fill_height": True},
     dict(rows=216, aspect=NTSC, int_rows=True, fill_h=True, view=(1920, 1080))),
    # Nearest: no colour but the twelve of the picture; sharp: some blended pixels.
    ("ntsc-nearest", "USA", {"video.scaling": 4}, dict(rows=224, aspect=NTSC, pure=True)),
    ("ntsc-sharp", "USA", {"video.scaling": 1}, dict(rows=224, aspect=NTSC, blended=True)),
    # The default: sharp rows, soft columns (more blended pixels than sharp-bilinear).
    ("ntsc-default", "USA", {}, dict(rows=224, aspect=NTSC, blended=True)),
    # The same through wgpu (scene.wgsl rather than scene.frag).
    ("vulkan-default", "USA", {}, dict(rows=224, aspect=NTSC, blended=True, args=["--backend", "vulkan"])),
    ("vulkan-int-strict", "USA", {"video.scaling": 3},
     dict(rows=224, int_rows=True, int_cols=True, aspect=5 / 4, pure=True, args=["--backend", "vulkan"])),
    ("dx12-default", "USA", {}, dict(rows=224, aspect=NTSC, blended=True, args=["--backend", "dx12"])),
    ("dx12-pal-int-rows", "Europe", {"video.scaling": 2},
     dict(rows=240, aspect=PAL, int_rows=True, pure=True, args=["--backend", "dx12"])),
]


def far(a, b, limit=60):
    return sum(abs(x - y) for x, y in zip(a[:3], b[:3])) > limit


def boundaries(pixels):
    """Where the colour changes along a line of pixels: one place per tile edge, the pixels a
    blend spreads over (sharp-bilinear, bilinear) counted as one, at their middle."""
    edges = [i for i in range(1, len(pixels)) if far(pixels[i], pixels[i - 1], 30)]
    merged = []
    for edge in edges:
        if merged and edge - merged[-1][-1] <= 3:
            merged[-1].append(edge)
        else:
            merged.append([edge])
    return [sum(group) / len(group) for group in merged]


def tile_size(pixels):
    """The size of a tile along a line: between the first and the last edge, over the tiles."""
    edges = boundaries(pixels)
    if len(edges) < 2:
        return 0.0, []
    gaps = [round(b - a) for a, b in zip(edges, edges[1:])]
    return (edges[-1] - edges[0]) / (len(edges) - 1), gaps


def measure(path):
    image = Image.open(path).convert("RGB")
    w, h = image.size
    px = image.load()
    back = px[w - 1, h - 1] if not far(px[w - 1, h - 1], (0, 0, 0)) else (0, 0, 0)
    cx, cy = w // 2, h // 2
    # Height: from the centre down to the last row that is not the backdrop.
    bottom = cy
    while bottom + 1 < h and far(px[cx, bottom + 1], back):
        bottom += 1
    height = 2 * (bottom + 1 - cy)
    y = cy + (bottom - cy) // 2
    left, right = cx, cx
    while left > 0 and far(px[left - 1, y], back):
        left -= 1
    while right + 1 < w and far(px[right + 1, y], back):
        right += 1
    width = right + 1 - left
    # Measure through the middle of a tile, away from the blends of its edges: a column in the
    # middle of a tile near the centre, then a row in the middle of a tile in the lower half.
    def middle_between(edges, near):
        pairs = [(a, b) for a, b in zip(edges, edges[1:]) if b - a > 4]
        if not pairs:
            return near
        a, b = min(pairs, key=lambda pair: abs((pair[0] + pair[1]) / 2 - near))
        return int((a + b) / 2)

    row = [px[x, y] for x in range(left, right + 1)]
    x = left + middle_between(boundaries(row), cx - left)
    column = [px[x, yy] for yy in range(cy, bottom + 1)]
    y = cy + middle_between(boundaries(column), (bottom - cy) // 2)
    row = [px[xx, y] for xx in range(left, right + 1)]
    tile_w, col_runs = tile_size(row)
    tile_h, row_runs = tile_size(column)
    # The colours inside the picture, to tell a blended picture from a nearest one.
    # The share of pixels outside the picture's twelve colours: blends. A nearest picture has
    # next to none (the seam between the two triangles of the picture's quad leaves a few stray
    # pixels along its diagonal, in every mode); a sharp one has one per tile edge.
    from collections import Counter
    counts = Counter(px[xx, yy] for yy in range(cy, bottom - 2) for xx in range(left + 2, right - 2))
    total = sum(counts.values())
    main = sum(n for _, n in counts.most_common(12))
    colours = round(100 * (total - main) / max(total, 1), 2)
    return dict(width=width, height=height, tile_w=tile_w, tile_h=tile_h,
                col_runs=col_runs, row_runs=row_runs, view=(w, h), colours=colours)


def evaluate(m, expect):
    problems = []
    tile_w, tile_h = m["tile_w"], m["tile_h"]
    scale_h = m["height"] / expect["rows"]
    rows_seen = m["height"] / tile_h * 8 if tile_h else 0
    if abs(rows_seen - expect["rows"]) > 4:
        problems.append(f"rows {rows_seen:.1f} != {expect['rows']}")
    # The pixel aspect from the picture's size, which a blend does not blur: its width over the
    # console columns (all 256 shown: the overscan cases cut none at the sides), over its height
    # per console row. The tiles' own sizes only check the rows and the whole multiples.
    aspect = (m["width"] / 256) / (m["height"] / expect["rows"]) if m["height"] else 0
    if expect.get("aspect") and abs(aspect - expect["aspect"]) > 0.03:
        problems.append(f"pixel aspect {aspect:.3f} != {expect['aspect']:.3f}")
    if expect.get("picture_ratio"):
        ratio = m["width"] / m["height"]
        if abs(ratio - expect["picture_ratio"]) > 0.02:
            problems.append(f"picture ratio {ratio:.3f} != {expect['picture_ratio']:.3f}")
    if expect.get("fill_h") and abs(m["height"] - m["view"][1]) > 2:
        problems.append(f"height {m['height']} does not fill {m['view'][1]}")
    if expect.get("fill_w") and abs(m["width"] - m["view"][0]) > 2:
        problems.append(f"width {m['width']} does not fill {m['view'][0]}")
    if expect.get("int_rows"):
        if abs(scale_h - round(scale_h)) > 0.01 or len(set(m["row_runs"])) > 1:
            problems.append(f"rows not whole: x{scale_h:.3f}, tile heights {sorted(set(m['row_runs']))}")
    if expect.get("int_cols") and len(set(m["col_runs"])) > 1:
        problems.append(f"columns not whole: tile widths {sorted(set(m['col_runs']))}")
    if expect.get("pure") and m["colours"] > 0.05:
        problems.append(f"{m['colours']} % blended pixels in a nearest picture")
    if expect.get("blended") and m["colours"] < 0.5:
        problems.append(f"{m['colours']} % blended pixels: no blend in a sharp picture")
    summary = (f"{m['width']}x{m['height']} tile {tile_w:.2f}x{tile_h:.2f} "
               f"aspect {aspect:.3f} rows {rows_seen:.1f} blends {m['colours']} %")
    return problems, summary


def main():
    exe, roms, work = Path(sys.argv[1]), Path(sys.argv[2]), Path(sys.argv[3])
    wanted = set(sys.argv[4:])
    failed = 0
    for name, region, settings, expect in CASES:
        if wanted and name not in wanted:
            continue
        folder = work / name
        if folder.exists():
            for item in sorted(folder.rglob("*"), reverse=True):
                item.unlink() if item.is_file() else item.rmdir()
        (folder / "ud").mkdir(parents=True, exist_ok=True)
        base = {} if expect.get("defaults") else {"video.pixel_aspect": 0}
        values = {"ui.key_layout_applied": "RetroArch", **base, **settings}
        (folder / "ud" / "settings.json").write_text(
            json.dumps({"schemaVersion": 1, "values": values}, indent=2), encoding="utf-8")
        shot = folder / "shot.png"
        command = [str(exe), "--userdata", str(folder / "ud"),
                   "--rom", str(roms / f"Scaling Test ({region}).nes"),
                   "--size", "{}x{}".format(*expect.get("view", VIEW)), "--no-audio", "--smoke-test",
                   "--smoke-frames", "600", "--smoke-emulated", "30",
                   "--smoke-shot", str(shot), "--profile", "2D Mode", *expect.get("args", [])]
        with open(folder / "run.log", "w", encoding="utf-8") as log:
            try:
                subprocess.run(command, stdout=log, stderr=subprocess.STDOUT, timeout=180, check=False)
            except subprocess.TimeoutExpired:
                pass
        if not shot.exists():
            print(f"FAIL {name}: no shot (see {folder / 'run.log'})")
            failed += 1
            continue
        problems, summary = evaluate(measure(shot), expect)
        print(f"{'FAIL' if problems else 'ok  '} {name}: {summary}" +
              ("".join(f"\n       - {p}" for p in problems)))
        failed += bool(problems)
    print(f"{failed} failed")
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()
