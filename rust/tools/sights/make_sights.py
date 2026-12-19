"""Draws the default light-gun sights of rust/crates/zax-ports/assets/sights.

    python -I make_sights.py player1.png 255,45,45
    python -I make_sights.py player2.png 50,130,255
"""
import math, struct, zlib, sys

def coverage(dist, half_width):
    # Antialiased coverage of a stroke of half width `half_width` at distance `dist`.
    return max(0.0, min(1.0, half_width + 0.5 - dist))

def sight(size=64, tint=(255, 60, 60)):
    c = (size - 1) / 2
    pixels = []
    for y in range(size):
        for x in range(size):
            dx, dy = x - c, y - c
            r = math.hypot(dx, dy)
            ring = abs(r - 22)
            # Four ticks with a gap around the centre.
            tick = 99.0
            if 7 <= abs(dy) <= 17:
                tick = min(tick, abs(dx))
            if 7 <= abs(dx) <= 17:
                tick = min(tick, abs(dy))
            dot = r
            core = max(coverage(ring, 1.6), coverage(tick, 1.3), coverage(dot, 1.8))
            outline = max(coverage(ring, 3.2), coverage(tick, 2.9), coverage(dot, 3.4))
            # Bright core over a dark outline.
            a_out = outline * 0.75
            a = core + a_out * (1 - core)
            if a <= 0:
                pixels.append((0, 0, 0, 0))
                continue
            col = [tint[k] * core + 10 * a_out * (1 - core) for k in range(3)]
            rgb = tuple(int(min(255, v / a)) for v in col)
            pixels.append((rgb[0], rgb[1], rgb[2], int(a * 255)))
    return pixels

def write_png(path, size, pixels):
    raw = b"".join(b"\x00" + bytes(v for p in pixels[y * size:(y + 1) * size] for v in p) for y in range(size))
    def chunk(t, d):
        return struct.pack(">I", len(d)) + t + d + struct.pack(">I", zlib.crc32(t + d) & 0xFFFFFFFF)
    data = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0))
    data += chunk(b"IDAT", zlib.compress(raw, 9)) + chunk(b"IEND", b"")
    open(path, "wb").write(data)

size = 64
tint = tuple(int(v) for v in sys.argv[2].split(','))
write_png(sys.argv[1], size, sight(size, tint))
print("ok")
