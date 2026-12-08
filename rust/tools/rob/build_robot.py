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
LIGHT = [0.71, 0.69, 0.63, 1.0]
LIGHT_SHADE = [0.62, 0.60, 0.55, 1.0]
SEAM = [0.47, 0.46, 0.43, 1.0]
SKIRT = [0.40, 0.39, 0.37, 1.0]
MID = [0.52, 0.52, 0.54, 1.0]
DARK = [0.36, 0.36, 0.39, 1.0]
GROOVE = [0.56, 0.56, 0.55, 1.0]
BLACK = [0.08, 0.08, 0.09, 1.0]
RIM = [0.30, 0.30, 0.33, 1.0]
GLASS = [0.10, 0.12, 0.17, 1.0]
VISOR_EDGE = [0.19, 0.19, 0.21, 1.0]
HIGHLIGHT = [0.40, 0.40, 0.43, 1.0]
ARM = [0.47, 0.47, 0.49, 1.0]
PIN = [0.30, 0.30, 0.32, 1.0]
HAND = [0.09, 0.09, 0.10, 1.0]
PAD = [0.14, 0.14, 0.15, 1.0]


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

    def frustum_x(self, color, x0, x1, back, front, front_color=None):
        """A box along x whose cross-section (y0, y1, z0, z1) goes from `back` at x0 to `front`
        at x1; the back is left open (it sits inside another part)."""
        def corners(x, rect):
            y0, y1, z0, z1 = rect
            return [[x, y0, z0], [x, y0, z1], [x, y1, z1], [x, y1, z0]]
        b, f = corners(x0, back), corners(x1, front)
        for k in range(4):
            self.quad(color, b[k], b[(k + 1) % 4], f[(k + 1) % 4], f[k])
        self.quad(front_color or color, f[0], f[1], f[2], f[3])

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
    m.prism(SKIRT, plinth, 0.0025, 0.012)
    body = inset(plinth, 0.003)
    m.prism(LIGHT, body, 0.012, 0.040, caps=(False, False))
    top = inset(body, 0.012)
    m.frustum(LIGHT, body, top, 0.040, 0.050)
    m.prism(LIGHT, top, 0.050, 0.052, caps=(False, True))
    # The feet notches of the real base: dark slots around the body, none on its front.
    for angle in range(45, 315, 45):
        a = math.radians(angle + 22.5)
        r = 0.103
        cx, cz = r * math.cos(a), r * math.sin(a)
        tx, tz = -math.sin(a) * 0.009, math.cos(a) * 0.009
        nx, nz = math.cos(a) * 0.002, math.sin(a) * 0.002
        m.quad(DARK, [cx - tx + nx, 0.018, cz - tz + nz], [cx + tx + nx, 0.018, cz + tz + nz],
               [cx + tx + nx, 0.034, cz + tz + nz], [cx - tx + nx, 0.034, cz - tz + nz])
    # The turntable and the collar the spine turns in.
    m.prism(LIGHT_SHADE, circle(0, 0, 0.050), 0.052, 0.057)
    m.prism(LIGHT, circle(0, 0, 0.030, 24), 0.057, 0.074)
    # The neck under the head, and the head.
    m.box(LIGHT_SHADE, [-0.018, 0.180, -0.018], [0.018, 0.192, 0.018])
    head = rounded_rect(-0.036, 0.046, -0.050, 0.050, 0.010)
    m.prism(LIGHT, head, 0.190, 0.234, caps=(True, False))
    m.frustum(LIGHT, head, inset(head, 0.006), 0.234, 0.2405)
    m.prism(LIGHT, inset(head, 0.006), 0.2405, 0.2405, caps=(False, True))
    # The visor: a black hood on the head's front, a little narrower than the head, tapering
    # forward, with its two round lenses and the grille between them.
    m.frustum_x(VISOR_EDGE, 0.043, 0.057, (0.196, 0.232, -0.042, 0.042), (0.198, 0.230, -0.040, 0.040),
                front_color=BLACK)
    # A gloss highlight along the top of the visor's face.
    m.box(HIGHLIGHT, [0.0566, 0.2272, -0.037], [0.0574, 0.2284, 0.037])
    for side in (-1, 1):
        m.cylinder_x(RIM, (0.214, side * 0.0195), 0.0130, 0.0565, 0.0590, segments=28)
        m.cylinder_x(GLASS, (0.214, side * 0.0195), 0.0105, 0.0585, 0.0600, segments=28)
    for k in range(5):
        y = 0.2035 + k * 0.0045
        m.box(RIM, [0.0565, y, -0.0055], [0.0580, y + 0.002, 0.0055])
    # The grooves on the two sides of the head.
    for side in (-1, 1):
        for k in range(3):
            x = -0.014 + k * 0.009
            m.box(GROOVE, [x, 0.201, min(side * 0.0496, side * 0.0506)],
                  [x + 0.0025, 0.226, max(side * 0.0496, side * 0.0506)])
    return m


def spine():
    """The column that turns and carries the shoulders: a square post with strong horizontal ribs
    all along it (rings a little wider than the post, never flush with its ends)."""
    m = Mesh()
    m.box(LIGHT, [-0.012, -0.080, -0.013], [0.012, 0.080, 0.013])
    for k in range(26):
        y = -0.0775 + k * 0.006
        m.box(LIGHT_SHADE, [-0.0136, y, -0.0146], [0.0136, y + 0.003, 0.0146])
    return m


def shoulders():
    """The block that slides up and down the spine, rounded at both ends, the arm pivots in it."""
    m = Mesh()
    outline = rounded_rect(-0.042, 0.046, -0.088, 0.088, 0.032)
    m.prism(LIGHT, outline, -0.016, 0.012, caps=(True, False))
    m.frustum(LIGHT, outline, inset(outline, 0.008), 0.012, 0.020)
    m.prism(LIGHT, inset(outline, 0.008), 0.020, 0.020, caps=(False, True))
    # The seam around it, just proud of its sides, and the slot of the front.
    m.prism(SEAM, inset(outline, -0.0006), -0.0035, -0.0015, caps=(False, False))
    return m


def path_outline(points, width):
    """The two sides of a bar `width` wide along `points` (x, z), mitred at the bends."""
    left, right = [], []
    count = len(points)
    for i, (x, z) in enumerate(points):
        normals = []
        for a, b in ((i - 1, i), (i, i + 1)):
            if 0 <= a and b < count:
                dx, dz = points[b][0] - points[a][0], points[b][1] - points[a][1]
                length = math.hypot(dx, dz) or 1.0
                normals.append((-dz / length, dx / length))
        nx, nz = sum(n[0] for n in normals), sum(n[1] for n in normals)
        length = math.hypot(nx, nz) or 1.0
        nx, nz = nx / length, nz / length
        reach = width / 2 / max(0.5, nx * normals[0][0] + nz * normals[0][1])
        left.append((x + nx * reach, z + nz * reach))
        right.append((x - nx * reach, z - nz * reach))
    return left, right


def bar(m, color, points, width, y0, y1):
    """A flat bar along `points` (x, z), `width` wide, from y0 to y1: one solid, no inner faces."""
    left, right = path_outline(points, width)
    for i in range(len(points) - 1):
        quad = [left[i], left[i + 1], right[i + 1], right[i]]
        m.quad(color, *[[x, y1, z] for x, z in quad])
        m.quad(color, *[[x, y0, z] for x, z in reversed(quad)])
        for (ax, az), (bx, bz) in ((left[i], left[i + 1]), (right[i + 1], right[i])):
            m.quad(color, [ax, y0, az], [bx, y0, bz], [bx, y1, bz], [ax, y1, az])
    for (ax, az), (bx, bz) in ((right[0], left[0]), (left[-1], right[-1])):
        m.quad(color, [ax, y0, az], [bx, y0, bz], [bx, y1, bz], [ax, y1, az])


# The arm's pad faces the middle line from this far: a little inside the gyro's stem (about
# 4.5 mm thick there), so that the closed hands clamp it.
PAD_INNER = 0.0042


def arm(side):
    """One arm, `side` -1 for the left (negative z), seen from the pivot on the spine's axis.

    It leaves the shoulder's front corner, bends in towards the middle and ends in its flat black
    claw, whose pad closes on the middle line (z = 0) when the arms are shut, at the height of the
    held object (the arm's y = 0 is 6 mm above the HeldObject node, the top of a held gyro's
    stem), where the held gyro stands.
    """
    m = Mesh()
    flip = (lambda points: [(x, z) for x, z in points]) if side < 0 else \
        (lambda points: [(x, -z) for x, z in points])
    # Two parallel bars, a parallelogram linkage as on the real robot, braced in the middle and
    # pinned at their ends.
    centre = [(0.020, -0.074), (0.068, -0.069), (0.098, -0.034), (0.118, -0.020)]
    rails = path_outline(centre, 0.019)
    for rail in rails:
        bar(m, ARM, flip(rail), 0.0075, -0.0065, 0.0065)
        for x, z in flip(rail)[1:]:
            m.prism(PIN, circle(x, z, 0.003, 12), -0.0078, 0.0078)
    bar(m, ARM, flip([rails[0][1], rails[1][1]]), 0.006, -0.0045, 0.0045)
    # The claw: a flat black plate, and its pad standing against the other claw's.
    claw = flip([(0.110, -0.027), (0.142, -0.027), (0.155, -0.011), (0.153, -0.0055),
                 (0.114, -0.0055), (0.107, -0.014)])
    if side > 0:
        claw.reverse()
    m.prism(HAND, claw, -0.004, 0.004)
    inner, outer = (-PAD_INNER, -0.0078) if side < 0 else (0.0078, PAD_INNER)
    m.box(PAD, [0.115, -0.0072, min(inner, outer)], [0.151, 0.0058, max(inner, outer)])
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
