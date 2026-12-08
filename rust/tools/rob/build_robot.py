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
VISOR = [0.11, 0.11, 0.12, 1.0]
VISOR_EDGE = [0.19, 0.19, 0.21, 1.0]
LENS = [0.17, 0.18, 0.21, 1.0]
LENS_RIM = [0.08, 0.08, 0.09, 1.0]
GLINT = [0.42, 0.43, 0.47, 1.0]
RED = [0.62, 0.16, 0.15, 1.0]
COLUMN = [0.40, 0.40, 0.41, 1.0]
COLUMN_FIN = [0.45, 0.45, 0.46, 1.0]
SLIT = [0.20, 0.20, 0.21, 1.0]
ARM = [0.50, 0.50, 0.52, 1.0]
ARM_INSET = [0.40, 0.40, 0.42, 1.0]
ARM_LOWER = [0.32, 0.32, 0.34, 1.0]
BONE = [0.62, 0.62, 0.62, 1.0]
HOLE = [0.06, 0.06, 0.06, 1.0]
HAND = [0.11, 0.11, 0.12, 1.0]
PAD = [0.15, 0.15, 0.16, 1.0]
SCREW = [0.30, 0.30, 0.32, 1.0]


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

    def loft_x(self, color, back, front, x0, x1, front_color=None):
        """Joins two outlines of (y, z) points, `back` at x0 and `front` at x1, and closes the front
        (the back sits inside another part)."""
        count = len(back)
        for i in range(count):
            (ya, za), (yb, zb) = back[i], back[(i + 1) % count]
            (yc, zc), (yd, zd) = front[(i + 1) % count], front[i]
            self.quad(color, [x0, ya, za], [x0, yb, zb], [x1, yc, zc], [x1, yd, zd])
        cy = sum(p[0] for p in front) / count
        cz = sum(p[1] for p in front) / count
        for i in range(count):
            (ya, za), (yb, zb) = front[i], front[(i + 1) % count]
            self.triangle(front_color or color, [x1, cy, cz], [x1, ya, za], [x1, yb, zb])

    def prism_z(self, color, outline, z0, z1):
        """A prism along z: `outline` is a convex list of (x, y), from z0 to z1."""
        count = len(outline)
        cx = sum(p[0] for p in outline) / count
        cy = sum(p[1] for p in outline) / count
        for i in range(count):
            (xa, ya), (xb, yb) = outline[i], outline[(i + 1) % count]
            self.quad(color, [xa, ya, z0], [xb, yb, z0], [xb, yb, z1], [xa, ya, z1])
            for z in (z0, z1):
                self.triangle(color, [cx, cy, z], [xa, ya, z], [xb, yb, z])

    def plate(self, color, centre, tangent, normal, half, depth, y0, y1):
        """A small box standing on a vertical face: `centre` (x, z) on the face, `tangent` and
        `normal` its unit directions there, `half` its half width, `depth` = (in, out) along the
        normal."""
        (cx, cz), (tx, tz), (nx, nz) = centre, tangent, normal
        outline = []
        for along, out in ((-half, depth[0]), (half, depth[0]), (half, depth[1]), (-half, depth[1])):
            outline.append((cx + tx * along + nx * out, cz + tz * along + nz * out))
        # Wind it as the other outlines (counter-clockwise from above), so its outer faces show.
        area = sum(outline[i][0] * outline[i - 1][1] - outline[i - 1][0] * outline[i][1] for i in range(4))
        if area > 0:
            outline.reverse()
        self.prism(color, outline, y0, y1)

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


def chamfered(y0, y1, z0, z1, cut):
    """An octagon in the (y, z) plane, its corners cut."""
    return [(y0, z0 + cut), (y0, z1 - cut), (y0 + cut, z1), (y1 - cut, z1), (y1, z1 - cut),
            (y1, z0 + cut), (y1 - cut, z0), (y0 + cut, z0)]


def face_at(outline, angle):
    """Where the ray from the middle at `angle` (radians, in the xz plane) leaves the convex
    `outline`: the point, the face's tangent and its outward normal."""
    dx, dz = math.cos(angle), math.sin(angle)
    best = None
    count = len(outline)
    for i in range(count):
        (ax, az), (bx, bz) = outline[i], outline[(i + 1) % count]
        ex, ez = bx - ax, bz - az
        det = dx * (-ez) - dz * (-ex)
        if abs(det) < 1e-12:
            continue
        t = (ax * (-ez) - az * (-ex)) / det
        u = (dx * az - dz * ax) / det
        if t > 0 and -1e-9 <= u <= 1 + 1e-9 and (best is None or t < best[0]):
            length = math.hypot(ex, ez)
            tangent = (ex / length, ez / length)
            normal = (tangent[1], -tangent[0])
            if normal[0] * dx + normal[1] * dz < 0:
                normal = (-normal[0], -normal[1])
            best = (t, (dx * t, dz * t), tangent, normal)
    return best[1:]


def base_and_head():
    """The fixed part: the octagonal base and its turntable, the head."""
    m = Mesh()
    # The base: a dark skirt, the light body with a sloped upper edge, the top.
    plinth = cut_rect(-0.098, 0.100, -0.112, 0.112, 0.045)
    m.prism(SKIRT, plinth, 0.0025, 0.012)
    body = inset(plinth, 0.003)
    m.prism(LIGHT, body, 0.012, 0.040, caps=(False, False))
    top = inset(body, 0.012)
    m.frustum(LIGHT, body, top, 0.040, 0.050)
    m.prism(LIGHT, top, 0.050, 0.052, caps=(False, True))
    # The small raised tabs of the columns (1 to 4), in body colour, a notch in each top.
    for column in (1, 2, 3, 4):
        angle = -(column - 2) * math.pi / 3
        point, tangent, normal = face_at(body, -angle)
        m.plate(LIGHT, point, tangent, normal, 0.006, (-0.001, 0.0015), 0.020, 0.034)
        notch = (point[0] + normal[0] * 0.0015, point[1] + normal[1] * 0.0015)
        m.plate(LIGHT_SHADE, notch, tangent, normal, 0.0016, (-0.0006, 0.0004), 0.029, 0.0342)
    # The small red label on the front-right face (the one the default view faces), beside its tab, flush.
    point, tangent, normal = face_at(body, math.radians(42))
    m.plate(RED, point, tangent, normal, 0.008, (-0.0005, 0.0007), 0.024, 0.029)
    # The vents on the rear wall, five slits.
    point, tangent, normal = face_at(body, math.pi)
    for k in range(5):
        y = 0.017 + k * 0.0042
        m.plate(SLIT, point, tangent, normal, 0.024, (-0.001, 0.0006), y, y + 0.0018)
    # The large turntable disc, in a ring a little darker.
    m.prism(SEAM, circle(0, 0, 0.070, 48), 0.0512, 0.0523)
    m.prism(LIGHT, circle(0, 0, 0.068, 48), 0.0512, 0.0527)
    # The head: a long box with well-rounded edges, a small lip under it.
    head = rounded_rect(-0.060, 0.044, -0.042, 0.042, 0.014, steps=6)
    m.prism(LIGHT_SHADE, inset(head, -0.0015), 0.1875, 0.1910)
    m.prism(LIGHT, head, 0.1895, 0.2355, caps=(True, False))
    m.frustum(LIGHT, head, inset(head, 0.006), 0.2355, 0.242)
    m.prism(LIGHT, inset(head, 0.006), 0.242, 0.242, caps=(False, True))
    # The seam across the top, two thirds back.
    m.box(SEAM, [-0.026, 0.2415, -0.033], [-0.0245, 0.2424, 0.033])
    # The raised panels toward the back of the sides, with three vertical grooves each.
    panel = [(-0.052, 0.200), (-0.022, 0.200), (-0.018, 0.204), (-0.018, 0.226), (-0.022, 0.230),
             (-0.052, 0.230), (-0.056, 0.226), (-0.056, 0.204)]
    for side in (-1, 1):
        m.prism_z(LIGHT, panel, side * 0.040, side * 0.0440)
        for k in range(3):
            x = -0.045 + k * 0.0075
            m.box(SEAM, [x, 0.205, min(side * 0.0436, side * 0.0444)],
                  [x + 0.002, 0.225, max(side * 0.0436, side * 0.0444)])
    # The light bezel wrapping the visor, a small ear on each side.
    m.loft_x(LIGHT, chamfered(0.1890, 0.2395, -0.0480, 0.0480, 0.010),
             chamfered(0.1895, 0.2390, -0.0475, 0.0475, 0.010), 0.040, 0.0490, front_color=LIGHT)
    for side in (-1, 1):
        m.box(LIGHT_SHADE, [0.040, 0.205, min(side * 0.0475, side * 0.0515)],
              [0.047, 0.223, max(side * 0.0475, side * 0.0515)])
    # The visor: a smoked black frame wrapping the front, chamfered, its face smooth with two
    # large round lenses showing through it.
    m.loft_x(VISOR_EDGE, chamfered(0.1925, 0.2365, -0.0455, 0.0455, 0.009),
             chamfered(0.1945, 0.2345, -0.0435, 0.0435, 0.010), 0.038, 0.0535, front_color=VISOR)
    for side in (-1, 1):
        z = side * 0.0200
        m.cylinder_x(LENS_RIM, (0.2145, z), 0.0168, 0.0525, 0.0545, segments=32)
        m.cylinder_x(LENS, (0.2145, z), 0.0150, 0.0540, 0.0550, segments=32)
        m.cylinder_x(GLINT, (0.2205, z - side * 0.006), 0.0022, 0.0545, 0.0553, segments=10)
    return m


def spine():
    """The square mid-grey column: a dense comb of fine fins on its sides, fine slits all along
    its front, from the turntable up into the head."""
    m = Mesh()
    m.box(COLUMN, [-0.012, -0.080, -0.012], [0.012, 0.080, 0.012])
    for k in range(52):
        y = -0.0775 + k * 0.003
        for side in (-1, 1):
            m.box(COLUMN_FIN, [-0.010, y, min(side * 0.0115, side * 0.0140)],
                  [0.010, y + 0.0012, max(side * 0.0115, side * 0.0140)])
        m.box(SLIT, [0.0118, y + 0.0004, -0.0065], [0.0123, y + 0.0016, 0.0065])
    return m


def shoulders():
    """The wide housing that slides up and down the column, big rounded ends, a split line around
    it, the square sleeve on top and the matte panel on its front."""
    m = Mesh()
    outline = rounded_rect(-0.042, 0.046, -0.090, 0.090, 0.042, steps=8)
    m.prism(LIGHT, outline, -0.016, 0.012, caps=(True, False))
    m.frustum(LIGHT, outline, inset(outline, 0.008), 0.012, 0.020)
    m.prism(LIGHT, inset(outline, 0.008), 0.020, 0.020, caps=(False, True))
    m.prism(SEAM, inset(outline, -0.0006), -0.0035, -0.0015, caps=(False, False))
    # The sleeve the column rises from.
    m.box(LIGHT, [-0.019, 0.016, -0.019], [0.019, 0.028, 0.019])
    m.box(LIGHT_SHADE, [-0.0175, 0.0279, -0.0175], [0.0175, 0.0285, 0.0175])
    # The shallow recessed panel on the front, under the sleeve: body colour, shadow on its upper
    # and side edges, light on its lower lip.
    m.box(LIGHT_SHADE, [0.0454, -0.010, -0.021], [0.0461, 0.008, 0.021])
    m.box(SEAM, [0.0454, 0.0068, -0.022], [0.0464, 0.0085, 0.022])
    for side in (-1, 1):
        m.box(SEAM, [0.0454, -0.010, min(side * 0.0205, side * 0.022)], [0.0464, 0.0085, max(side * 0.0205, side * 0.022)])
    m.box(LIGHT, [0.0454, -0.0112, -0.022], [0.0466, -0.0098, 0.022])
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

    A flat mid-grey bar with long recessed panels on its top leaves the side of the housing and
    goes forward with an inward dogleg, a darker bar under it (the parallel linkage); a short
    light bone-shaped link with two round holes joins it to the smoked black hand, whose pad closes
    on the middle line (z = 0) when the arms are shut, at the height of the held object (the arm's
    y = 0 is 6 mm above the HeldObject node, the top of a held gyro's stem).
    """
    m = Mesh()
    flip = (lambda points: list(points)) if side < 0 else (lambda points: [(x, -z) for x, z in points])
    path = [(0.012, -0.075), (0.074, -0.072), (0.090, -0.051)]
    bar(m, ARM, flip(path), 0.020, -0.005, 0.005)
    # The long recessed panel: a darker inset along the top, round the bend.
    for (ax, az), (bx, bz), (t0, t1) in ((path[0], path[1], (0.40, 0.97)), (path[1], path[2], (0.10, 0.62))):
        inset_path = [(ax + (bx - ax) * t, az + (bz - az) * t) for t in (t0, t1)]
        bar(m, ARM_INSET, flip(inset_path), 0.011, 0.0045, 0.0053)
    # The lower bar of the linkage, partly hidden under the first.
    bar(m, ARM_LOWER, flip([(0.030, -0.066), (0.072, -0.063), (0.086, -0.045)]), 0.013, -0.0095, -0.0042)
    # The bone: a long light link with a round hole near each end, from the bar's end to the hand.
    bone = [(0.0985, -0.0445), (0.1215, -0.0355)]
    bar(m, BONE, flip([(0.088, -0.0485)] + bone + [(0.133, -0.031)]), 0.0075, -0.0035, 0.0035)
    for x, z in flip(bone):
        m.prism(BONE, circle(x, z, 0.0056, 16), -0.0035, 0.0035)
        m.prism(HOLE, circle(x, z, 0.0026, 12), 0.0030, 0.0040)
    # The hand: a smoked black block across the arm, a little taller than the bar, its screw on
    # top, and its pad standing against the other hand's.
    outer, inner = -0.032, -0.0070
    m.box(HAND, [0.128, -0.0068, min(flip([(0, outer)])[0][1], flip([(0, inner)])[0][1])],
          [0.148, 0.0068, max(flip([(0, outer)])[0][1], flip([(0, inner)])[0][1])])
    (sx, sz), = flip([(0.138, -0.019)])
    m.prism(SCREW, circle(sx, sz, 0.0030, 14), 0.0060, 0.0080)
    pad_inner, pad_outer = (-PAD_INNER, -0.0078) if side < 0 else (0.0078, PAD_INNER)
    m.box(PAD, [0.125, -0.0072, min(pad_inner, pad_outer)], [0.151, 0.0058, max(pad_inner, pad_outer)])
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
