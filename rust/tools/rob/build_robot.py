"""Builds Zaxnes's own R.O.B. body (lot ROB) and writes it into the robot asset.

The body is generated here from primitives (prisms, bevelled boxes, cylinders), drawn after
photographs of the real robot; no third-party geometry is used. It replaces the robot's own
meshes in `robot.json` (base and head, spine, shoulders, the two arms) and keeps every node, every
pivot and every accessory (gyros, spinner, trays, holders, blocks) as `convert_robert.py` wrote
them, so the robot moves exactly as before.

usage: python build_robot.py <robot.json from convert_robert.py> <out robot.json>

Units are metres, the robot about 24 cm tall, as in the scene it fits into: x points at the
television (column 2), y up, z to the robot's right; the left arm is on the negative z side.
"""

import json
import math
import sys

# Colours of the real robot (NES grey version).
LIGHT = [0.80, 0.79, 0.76, 1.0]
LIGHT_SHADE = [0.70, 0.69, 0.66, 1.0]
MID = [0.52, 0.52, 0.54, 1.0]
DARK = [0.36, 0.36, 0.39, 1.0]
BLACK = [0.08, 0.08, 0.09, 1.0]
GLASS = [0.20, 0.22, 0.27, 1.0]
LABEL = [0.55, 0.12, 0.14, 1.0]


class Mesh:
    """Surfaces by colour; each a list of triangles with their flat normals."""

    def __init__(self):
        self.surfaces = {}

    def triangle(self, color, a, b, c):
        surface = self.surfaces.setdefault(tuple(color), {'positions': [], 'normals': [], 'indices': []})
        u = [b[k] - a[k] for k in range(3)]
        v = [c[k] - a[k] for k in range(3)]
        n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]]
        length = math.sqrt(sum(x * x for x in n)) or 1.0
        n = [x / length for x in n]
        base = len(surface['positions']) // 3
        for point in (a, b, c):
            surface['positions'].extend(point)
            surface['normals'].extend(n)
        surface['indices'].extend([base, base + 1, base + 2])

    def quad(self, color, a, b, c, d):
        self.triangle(color, a, b, c)
        self.triangle(color, a, c, d)

    def prism(self, color, outline, y0, y1, caps=(True, True), top_color=None):
        """A vertical prism: `outline` is a list of (x, z) going around, from y0 to y1."""
        count = len(outline)
        for i in range(count):
            (x0, z0), (x1, z1) = outline[i], outline[(i + 1) % count]
            self.quad(color, [x0, y0, z0], [x1, y0, z1], [x1, y1, z1], [x0, y1, z0])
        cx = sum(p[0] for p in outline) / count
        cz = sum(p[1] for p in outline) / count
        for i in range(count):
            (x0, z0), (x1, z1) = outline[i], outline[(i + 1) % count]
            if caps[1]:
                self.triangle(top_color or color, [cx, y1, cz], [x1, y1, z1], [x0, y1, z0])
            if caps[0]:
                self.triangle(color, [cx, y0, cz], [x0, y0, z0], [x1, y0, z1])

    def frustum(self, color, lower, upper, y0, y1):
        """Joins two outlines of as many points: a bevel or a taper."""
        count = len(lower)
        for i in range(count):
            a, b = lower[i], lower[(i + 1) % count]
            c, d = upper[(i + 1) % count], upper[i]
            self.quad(color, [a[0], y0, a[1]], [b[0], y0, b[1]], [c[0], y1, c[1]], [d[0], y1, d[1]])

    def box(self, color, lo, hi):
        outline = [(lo[0], lo[2]), (hi[0], lo[2]), (hi[0], hi[2]), (lo[0], hi[2])]
        self.prism(color, outline, lo[1], hi[1])

    def cylinder_x(self, color, centre, radius, x0, x1, segments=20, cap_color=None):
        """A cylinder along x (a lens), at height and side `centre` = (y, z)."""
        y, z = centre
        ring = [(y + radius * math.cos(2 * math.pi * k / segments), z + radius * math.sin(2 * math.pi * k / segments))
                for k in range(segments)]
        for k in range(segments):
            (ya, za), (yb, zb) = ring[k], ring[(k + 1) % segments]
            self.quad(color, [x0, ya, za], [x0, yb, zb], [x1, yb, zb], [x1, ya, za])
            self.triangle(cap_color or color, [x1, y, z], [x1, ya, za], [x1, yb, zb])

    def surfaces_json(self):
        return [
            {'color': list(color), 'texture': None, 'overlay': None, 'vertex_colors': False, 'emission': None,
             'positions': [round(v, 6) for v in s['positions']], 'normals': [round(v, 5) for v in s['normals']],
             'uvs': [], 'colors': [], 'indices': s['indices']}
            for color, s in self.surfaces.items()
        ]


def rounded_rect(x0, x1, z0, z1, radius, steps=5):
    """A rectangle in the xz plane with rounded corners, counter-clockwise seen from above."""
    radius = min(radius, (x1 - x0) / 2, (z1 - z0) / 2)
    corners = [(x1 - radius, z1 - radius, 0), (x0 + radius, z1 - radius, 90),
               (x0 + radius, z0 + radius, 180), (x1 - radius, z0 + radius, 270)]
    points = []
    for cx, cz, start in corners:
        for k in range(steps + 1):
            angle = math.radians(start + 90 * k / steps)
            points.append((cx + radius * math.cos(angle), cz + radius * math.sin(angle)))
    return points


def cut_rect(x0, x1, z0, z1, cut):
    """An octagon: a rectangle with its corners cut at 45 degrees."""
    return [(x1 - cut, z0), (x1, z0 + cut), (x1, z1 - cut), (x1 - cut, z1),
            (x0 + cut, z1), (x0, z1 - cut), (x0, z0 + cut), (x0 + cut, z0)]


def inset(outline, amount):
    cx = sum(p[0] for p in outline) / len(outline)
    cz = sum(p[1] for p in outline) / len(outline)
    result = []
    for x, z in outline:
        dx, dz = x - cx, z - cz
        length = math.hypot(dx, dz) or 1.0
        result.append((x - dx / length * amount, z - dz / length * amount))
    return result


def circle(cx, cz, radius, segments=32):
    return [(cx + radius * math.cos(2 * math.pi * k / segments), cz + radius * math.sin(2 * math.pi * k / segments))
            for k in range(segments)]


def base_and_head():
    """The fixed part: the octagonal base, the turntable, the head on its neck."""
    m = Mesh()
    # The base: a dark plinth, the light body with a bevelled top, the turntable.
    plinth = cut_rect(-0.098, 0.100, -0.112, 0.112, 0.045)
    m.prism(MID, plinth, 0.0025, 0.012)
    body = inset(plinth, 0.003)
    m.prism(LIGHT, body, 0.012, 0.040, caps=(False, False))
    top = inset(body, 0.012)
    m.frustum(LIGHT, body, top, 0.040, 0.050)
    m.prism(LIGHT, top, 0.050, 0.052, caps=(False, True))
    # The feet notches of the real base: dark slots around the body.
    for angle in range(0, 360, 45):
        a = math.radians(angle + 22.5)
        r = 0.103
        cx, cz = r * math.cos(a), r * math.sin(a)
        tx, tz = -math.sin(a) * 0.009, math.cos(a) * 0.009
        nx, nz = math.cos(a) * 0.002, math.sin(a) * 0.002
        m.quad(DARK, [cx - tx + nx, 0.018, cz - tz + nz], [cx + tx + nx, 0.018, cz + tz + nz],
               [cx + tx + nx, 0.034, cz + tz + nz], [cx - tx + nx, 0.034, cz - tz + nz])
    # The red label on the front.
    m.box(LABEL, [0.0985, 0.022, -0.035], [0.1005, 0.027, 0.035])
    # The turntable and the collar the spine turns in.
    m.prism(LIGHT_SHADE, circle(0, 0, 0.064), 0.052, 0.058)
    m.prism(LIGHT, circle(0, 0, 0.030, 24), 0.058, 0.074)
    # The neck under the head, and the head.
    m.box(LIGHT_SHADE, [-0.018, 0.180, -0.018], [0.018, 0.192, 0.018])
    head = rounded_rect(-0.036, 0.046, -0.050, 0.050, 0.010)
    m.prism(LIGHT, head, 0.190, 0.234, caps=(True, False))
    m.frustum(LIGHT, head, inset(head, 0.006), 0.234, 0.2405)
    m.prism(LIGHT, inset(head, 0.006), 0.2405, 0.2405, caps=(False, True))
    # The visor: a black frame on the front with its two lenses and the grille between them.
    m.box(BLACK, [0.044, 0.196, -0.047], [0.054, 0.233, 0.047])
    visor_front = [(0.054, -0.047), (0.054, 0.047)]
    m.quad(BLACK, [0.054, 0.196, -0.047], [0.058, 0.199, -0.043], [0.058, 0.230, -0.043], [0.054, 0.233, -0.047])
    m.quad(BLACK, [0.054, 0.233, 0.047], [0.058, 0.230, 0.043], [0.058, 0.199, 0.043], [0.054, 0.196, 0.047])
    m.quad(BLACK, [0.054, 0.233, -0.047], [0.058, 0.230, -0.043], [0.058, 0.230, 0.043], [0.054, 0.233, 0.047])
    m.quad(BLACK, [0.054, 0.196, 0.047], [0.058, 0.199, 0.043], [0.058, 0.199, -0.043], [0.054, 0.196, -0.047])
    m.box(DARK, [0.0575, 0.199, -0.043], [0.058, 0.230, 0.043])
    del visor_front
    for side in (-1, 1):
        m.cylinder_x(BLACK, (0.2145, side * 0.0235), 0.0135, 0.057, 0.061, cap_color=GLASS)
    for k in range(5):
        y = 0.203 + k * 0.0055
        m.box(BLACK, [0.058, y, -0.0085], [0.0595, y + 0.0025, 0.0085])
    # The grilles on the two sides of the head.
    for side in (-1, 1):
        z = side * 0.0502
        for k in range(4):
            x = -0.022 + k * 0.009
            m.box(MID, [x, 0.202, min(z, z + side * 0.002)], [x + 0.005, 0.226, max(z, z + side * 0.002)])
    return m


def spine():
    """The column that turns and carries the shoulders: a square post with a rack on its front."""
    m = Mesh()
    m.box(LIGHT, [-0.014, -0.080, -0.015], [0.014, 0.080, 0.015])
    for k in range(18):
        y = -0.072 + k * 0.0085
        m.box(LIGHT_SHADE, [0.014, y, -0.011], [0.0165, y + 0.004, 0.011])
    return m


def shoulders():
    """The block that slides up and down the spine, rounded at both ends, the arm pivots on it."""
    m = Mesh()
    outline = rounded_rect(-0.042, 0.046, -0.088, 0.088, 0.032)
    m.prism(LIGHT, outline, -0.016, 0.012, caps=(True, False))
    m.frustum(LIGHT, outline, inset(outline, 0.008), 0.012, 0.020)
    m.prism(LIGHT, inset(outline, 0.008), 0.020, 0.020, caps=(False, True))
    # The seam around it and the slot of the front.
    m.box(LIGHT_SHADE, [-0.040, -0.003, -0.086], [0.0465, -0.0015, 0.086])
    m.box(DARK, [0.0455, -0.008, -0.028], [0.0475, 0.004, 0.028])
    # The pivots of the arms on its front corners.
    for side in (-1, 1):
        m.box(DARK, [0.020, -0.012, min(side * 0.070, side * 0.086)], [0.040, 0.009, max(side * 0.070, side * 0.086)])
    return m


def bar(m, color, points, width, y0, y1):
    """A flat bar along `points` (x, z), `width` wide, from y0 to y1."""
    for (ax, az), (bx, bz) in zip(points, points[1:]):
        dx, dz = bx - ax, bz - az
        length = math.hypot(dx, dz) or 1.0
        nx, nz = -dz / length * width / 2, dx / length * width / 2
        outline = [(ax - nx, az - nz), (bx - nx, bz - nz), (bx + nx, bz + nz), (ax + nx, az + nz)]
        m.prism(color, outline, y0, y1)


def arm(side):
    """One arm, `side` -1 for the left (negative z), seen from the pivot on the spine's axis.

    It leaves the shoulder's front corner, bends in towards the middle and ends in its hand, whose
    pad closes on the middle line (z = 0) when the arms are shut, where the held gyro stands.
    """
    m = Mesh()
    path = [(0.028, -0.075), (0.072, -0.068), (0.098, -0.036), (0.122, -0.026)]
    path = [(x, z * -side) if side > 0 else (x, z) for x, z in path]
    bar(m, DARK, path, 0.012, -0.005, 0.005)
    # The parallel link under the main bar.
    link = [(0.040, -0.064), (0.096, -0.044)]
    link = [(x, z * -side) if side > 0 else (x, z) for x, z in link]
    bar(m, MID, link, 0.006, -0.009, -0.005)
    # The hand: a block and its black pad facing the other hand.
    z_outer, z_inner = (-0.026, -0.006) if side < 0 else (0.006, 0.026)
    m.box(DARK, [0.116, -0.008, min(z_outer, z_inner)], [0.150, 0.008, max(z_outer, z_inner)])
    pad = (-0.006, -0.002) if side < 0 else (0.002, 0.006)
    m.box(BLACK, [0.118, -0.0065, pad[0]], [0.148, 0.0065, pad[1]])
    return m


def main():
    source, out = sys.argv[1:3]
    document = json.load(open(source, encoding='utf-8'))
    parts = {
        'Robot/BaseAndHead': ('Zax_BaseAndHead', base_and_head()),
        'Robot/Rotation/Spine': ('Zax_Spine', spine()),
        'Robot/Rotation/Height/Shoulders': ('Zax_Shoulders', shoulders()),
        'Robot/Rotation/Height/Arms/LeftArm': ('Zax_LeftArm', arm(-1)),
        'Robot/Rotation/Height/Arms/RightArm': ('Zax_RightArm', arm(1)),
    }
    for node in document['nodes']:
        if node['path'] in parts:
            mesh_id, mesh = parts[node['path']]
            node['mesh'] = mesh_id
            document['meshes'][mesh_id] = mesh.surfaces_json()
    used = {node['mesh'] for node in document['nodes'] if node['mesh']}
    document['meshes'] = {k: v for k, v in document['meshes'].items() if k in used}
    document['source'] = ('Robot body: Zaxnes (rust/tools/rob/build_robot.py), GPL-3.0. Accessories: Robert by '
                          'Aluminite, github.com/Aluminite/Robert, GPL-3.0 (RobotScene.tscn)')
    with open(out, 'w', encoding='utf-8', newline='\n') as handle:
        json.dump(document, handle, separators=(',', ':'))
    triangles = sum(len(s['indices']) // 3 for k, (mesh_id, mesh) in parts.items() for s in mesh.surfaces_json())
    print('robot body: %d triangles' % triangles)


if __name__ == '__main__':
    main()
