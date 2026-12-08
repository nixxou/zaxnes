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
JAW = [0.58, 0.58, 0.60, 1.0]
JAW_TOP = [0.66, 0.66, 0.68, 1.0]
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
    # The hand (after the owner's photo of the real grippers): a small smoked black block at the
    # end of the arm, its screw on top, is only the junction; from it a light grey jaw, wider front
    # to back and tapering toward the middle, reaches the middle line. Its inner face has a V
    # notch, its walls at 45 degrees, so that the two closed jaws hold the stem centred.
    outer, inner = -0.032, -0.021
    m.box(HAND, [0.128, -0.0068, min(flip([(0, outer)])[0][1], flip([(0, inner)])[0][1])],
          [0.148, 0.0068, max(flip([(0, outer)])[0][1], flip([(0, inner)])[0][1])])
    (sx, sz), = flip([(0.138, -0.0265)])
    m.prism(SCREW, circle(sx, sz, 0.0030, 14), 0.0060, 0.0080)
    for piece in jaw_pieces():
        outline = flip(piece)
        m.prism(JAW, outline if side < 0 else list(reversed(outline)), -0.0072, 0.0058,
                top_color=JAW_TOP)
    return m


# The held stem's radius at the jaws' height (the gyro's upper stem, 3.9 to 5.2 mm).
STEM_RADIUS = 0.0045


def jaw_pieces():
    """The left jaw's outline (x, z), as convex pieces: the body, then the two prongs on either
    side of the V notch. The notch's apex is STEM_RADIUS * sqrt(2) from the middle line, so its
    walls touch the stem when the arms are shut; the prongs' tips stop 2 mm short of it."""
    centre, apex, tip = 0.138, -STEM_RADIUS * math.sqrt(2), -0.0020
    reach = tip - apex  # the 45-degree walls
    return [
        [(0.121, -0.021), (0.155, -0.021), (0.150, apex), (0.126, apex)],
        [(centre, apex), (0.150, apex), (0.1495, tip), (centre + reach, tip)],
        [(0.126, apex), (centre, apex), (centre - reach, tip), (0.1265, tip)],
    ]


# The Gyromite accessories (lot ROB, round K1), drawn after photographs of the real kit, in the
# robot's frame (their nodes have identity transforms). Columns: 0 spinner, 1 B tray (red), 2 A
# tray (blue), 3 and 4 holders, at 13 cm from the axis (`column_point` in view.rs). A resting
# gyro's lowest point (its stem tip, 25.4 mm under its origin) is at GYRO_BASE + rest steps:
# 0.0606 on the trays and holders, 0.0886 on the spinner; the caps and stems end exactly there.
KIT = [0.72, 0.72, 0.70, 1.0]
KIT_SHADE = [0.60, 0.60, 0.59, 1.0]
KIT_WHITE = [0.86, 0.86, 0.83, 1.0]
LEVER = [0.33, 0.33, 0.35, 1.0]
LEVER_HOLE = [0.16, 0.16, 0.17, 1.0]
STEM = [0.27, 0.27, 0.29, 1.0]
CUP = [0.07, 0.07, 0.08, 1.0]
CAUTION = [0.86, 0.74, 0.18, 1.0]
CAUTION_TEXT = [0.25, 0.22, 0.10, 1.0]
CAP_RED = [0.74, 0.13, 0.12, 1.0]
CAP_BLUE = [0.15, 0.24, 0.66, 1.0]
PEG = [0.88, 0.87, 0.80, 1.0]
REST_LOW = 0.072 + 0.014 - 0.0254
REST_SPINNER = 0.072 + 3 * 0.014 - 0.0254


def column_xz(column, radius=0.13):
    angle = -(column - 2) * math.pi / 3
    # Godot's rotation_y of (radius, 0, 0): x = cos, z = -sin.
    return (radius * math.cos(angle), -radius * math.sin(angle))


def solid(m, color, corners):
    """A hexahedron from 8 corners (bottom 4 then top 4, each going around): its faces wound to
    face outward."""
    centre = [sum(c[k] for c in corners) / 8 for k in range(3)]
    faces = [(0, 3, 2, 1), (4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7)]
    for face in faces:
        a, b, c, d = (corners[i] for i in face)
        u = [b[k] - a[k] for k in range(3)]
        v = [c[k] - a[k] for k in range(3)]
        n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]]
        mid = [(a[k] + c[k]) / 2 - centre[k] for k in range(3)]
        if sum(n[k] * mid[k] for k in range(3)) < 0:
            a, b, c, d = d, c, b, a
        m.quad(color, a, b, c, d)


def beam(m, color, a, b, width, height):
    """A square beam between the points `a` and `b` (x, y, z), `width` across horizontally and
    `height` across vertically (perpendicular to it)."""
    d = [b[k] - a[k] for k in range(3)]
    side = [-d[2], 0.0, d[0]]
    length = math.hypot(side[0], side[2])
    side = [x / length * width / 2 for x in side] if length > 1e-9 else [width / 2, 0.0, 0.0]
    up = [d[1] * side[2] - d[2] * side[1], d[2] * side[0] - d[0] * side[2], d[0] * side[1] - d[1] * side[0]]
    norm = math.sqrt(sum(x * x for x in up)) or 1.0
    up = [x / norm * height / 2 for x in up]
    if up[1] < 0:
        up = [-x for x in up]

    def ring(p):
        return [[p[k] + sx * side[k] + sy * up[k] for k in range(3)] for sx, sy in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
    r0, r1 = ring(a), ring(b)
    solid(m, color, [r0[0], r0[1], r1[1], r1[0], r0[3], r0[2], r1[2], r1[3]])


def oriented_box(m, color, centre, along, half_along, half_across, y0, y1):
    """A box standing on the table: `centre` (x, z), its long direction `along` (unit x, z)."""
    (cx, cz), (ax, az) = centre, along
    bx, bz = -az, ax
    pts = [(cx + ax * sa * half_along + bx * sb * half_across, cz + az * sa * half_along + bz * sb * half_across)
           for sa, sb in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
    solid(m, color, [[x, y0, z] for x, z in pts] + [[x, y1, z] for x, z in pts])


def lattice(m, color, points, y0, y1, width=0.0035, rail=0.0035, pitch=0.014):
    """A light lattice girder standing on edge along `points` (x, z): a rail at the bottom and the
    top, diagonals zigzagging between them."""
    for (ax, az), (bx, bz) in zip(points, points[1:]):
        beam(m, color, [ax, y0 + rail / 2, az], [bx, y0 + rail / 2, bz], width, rail)
        beam(m, color, [ax, y1 - rail / 2, az], [bx, y1 - rail / 2, bz], width, rail)
        length = math.hypot(bx - ax, bz - az)
        count = max(1, round(length / pitch))
        for k in range(count):
            t0, t1 = k / count, (k + 1) / count
            low, high = (t0, t1) if k % 2 == 0 else (t1, t0)
            p = [ax + (bx - ax) * low, y0 + rail, az + (bz - az) * low]
            q = [ax + (bx - ax) * high, y1 - rail, az + (bz - az) * high]
            beam(m, color, p, q, width * 0.8, rail * 0.6)


def rod_z(m, color, x, y, radius, za, zb, segments=20):
    """A closed cylinder along z from za to zb, both ends capped, faces wound outward."""
    ring = [(x + radius * math.cos(2 * math.pi * k / segments), y + radius * math.sin(2 * math.pi * k / segments))
            for k in range(segments)]
    lo, hi = min(za, zb), max(za, zb)
    for k in range(segments):
        (xa, ya), (xb, yb) = ring[k], ring[(k + 1) % segments]
        solid_face(m, color, [[xa, ya, lo], [xb, yb, lo], [xb, yb, hi], [xa, ya, hi]], [x, y, (lo + hi) / 2])
        solid_face(m, color, [[x, y, hi], [xa, ya, hi], [xb, yb, hi]], [x, y, lo])
        solid_face(m, color, [[x, y, lo], [xa, ya, lo], [xb, yb, lo]], [x, y, hi])


def solid_face(m, color, points, inside):
    """A triangle or quad wound to face away from the point `inside`."""
    a, b, c = points[0], points[1], points[2]
    u = [b[k] - a[k] for k in range(3)]
    v = [c[k] - a[k] for k in range(3)]
    n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]]
    if sum(n[k] * (a[k] - inside[k]) for k in range(3)) < 0:
        points = list(reversed(points))
    if len(points) == 3:
        m.triangle(color, *points)
    else:
        m.quad(color, *points)


def cylinder(m, color, x, z, radius, y0, y1, segments=20, top_color=None):
    m.prism(color, circle(x, z, radius, segments), y0, y1, top_color=top_color)


def spinner_cube():
    """The spinner's motor housing: a light-grey box against the base's corner face, its yellow
    CAUTION label on the outer end."""
    m = Mesh()
    cx, cz = column_xz(0)
    # The base's corner face there runs along (1, -1)/sqrt 2, its outward normal (-1, -1)/sqrt 2.
    n = (-math.sqrt(0.5), -math.sqrt(0.5))
    t = (math.sqrt(0.5), -math.sqrt(0.5))
    inner = -0.0119  # the base body's face, from the tower's axis along n
    depth = 0.058
    mid = inner + depth / 2
    centre = (cx + n[0] * mid, cz + n[1] * mid)
    oriented_box(m, KIT, centre, n, depth / 2, 0.026, 0.0, 0.050)
    oriented_box(m, KIT_SHADE, centre, n, depth / 2 - 0.004, 0.022, 0.050, 0.054)
    # A seam low around it, and the label on its outer end.
    oriented_box(m, KIT_SHADE, centre, n, depth / 2 + 0.0004, 0.0264, 0.008, 0.0095)
    end = inner + depth
    label = (cx + n[0] * (end + 0.0004), cz + n[1] * (end + 0.0004))
    oriented_box(m, CAUTION, label, n, 0.0006, 0.016, 0.018, 0.038)
    for k in range(4):
        y = 0.022 + k * 0.004
        line = (cx + n[0] * (end + 0.0011), cz + n[1] * (end + 0.0011))
        oriented_box(m, CAUTION_TEXT, (line[0] + t[0] * 0.003, line[1] + t[1] * 0.003), n, 0.0003,
                     0.010 if k else 0.006, y, y + 0.0011)
    return m


def spinner_top():
    """The spinner's tower on its housing: a light-grey cylinder, a narrower neck, the black cup
    whose floor the gyro's stem stands on."""
    m = Mesh()
    x, z = column_xz(0)
    cylinder(m, KIT, x, z, 0.0125, 0.054, 0.072, 28)
    cylinder(m, KIT_SHADE, x, z, 0.0118, 0.072, 0.074, 28)
    cylinder(m, KIT, x, z, 0.0105, 0.074, 0.082, 28)
    # The cup: a black ring standing a little above the floor, so the stem's tip sits in it.
    ring_outer, ring_inner = circle(x, z, 0.0105, 28), circle(x, z, 0.0062, 28)
    m.prism(CUP, ring_outer, 0.082, 0.0905, caps=(False, False))
    m.frustum(CUP, ring_outer, ring_inner, 0.0905, 0.0905)
    m.prism(CUP, ring_inner, REST_SPINNER, 0.0905, caps=(False, False))
    # The inner walls face inward: wound the other way.
    m.prism(HOLE, list(reversed(ring_inner)), REST_SPINNER, 0.0904, caps=(False, False))
    m.prism(HOLE, ring_inner, REST_SPINNER - 0.0005, REST_SPINNER, caps=(False, True))
    return m


def holder(column):
    """A gyro holder: a light-grey post on the table and on it a wide black flared cup, the gyro's
    stem standing on the floor of its hole."""
    m = Mesh()
    x, z = column_xz(column)
    neck = REST_LOW - 0.012
    cylinder(m, KIT, x, z, 0.0068, 0.0, neck, 24)
    cylinder(m, KIT_SHADE, x, z, 0.0075, 0.0, 0.006, 24)
    cylinder(m, CUP, x, z, 0.0062, neck, neck + 0.003, 24)
    flare = [circle(x, z, r, 32) for r in (0.0062, 0.0090, 0.0125, 0.0150)]
    for (low, high), (y0, y1) in zip(zip(flare, flare[1:]), ((neck + 0.003, REST_LOW - 0.004),
                                                          (REST_LOW - 0.004, REST_LOW - 0.0005),
                                                          (REST_LOW - 0.0005, REST_LOW + 0.002))):
        m.frustum(CUP, low, high, y0, y1)
    rim, hole = flare[-1], circle(x, z, 0.0058, 32)
    m.prism(CUP, rim, REST_LOW + 0.002, REST_LOW + 0.0035, caps=(False, False))
    m.frustum(CUP, rim, hole, REST_LOW + 0.0035, REST_LOW + 0.0035)
    m.prism(HOLE, list(reversed(hole)), REST_LOW, REST_LOW + 0.0035, caps=(False, False))
    m.prism(HOLE, hole, REST_LOW - 0.0005, REST_LOW, caps=(False, True))
    return m


def struts():
    """The holders' white lattice strut, arched around the outside of the base from one post to
    the other, and a short light-grey arm from each post into its notch of the base."""
    m = Mesh()
    arc = [column_xz(3)]
    for degrees, radius in ((-75, 0.140), (-90, 0.145), (-105, 0.140)):
        angle = math.radians(degrees)
        arc.append((radius * math.cos(angle), -radius * math.sin(angle)))
    arc.append(column_xz(4))
    # Start and end at the posts' surface, not their axis.
    for i, j in ((0, 1), (-1, -2)):
        (ax, az), (bx, bz) = arc[i], arc[j]
        d = math.hypot(bx - ax, bz - az)
        arc[i] = (ax + (bx - ax) / d * 0.0066, az + (bz - az) / d * 0.0066)
    lattice(m, KIT_WHITE, arc, 0.006, 0.022, width=0.004)
    for column in (3, 4):
        x, z = column_xz(column)
        r = math.hypot(x, z)
        beam(m, KIT, [x * 0.110 / r, 0.027, z * 0.110 / r], [x * 0.1236 / r, 0.027, z * 0.1236 / r], 0.006, 0.006)
    return m


def tray_cap(column, color):
    """A tray's mushroom cap and the dark collar under it, which sink when a gyro presses them."""
    m = Mesh()
    x, z = column_xz(column)
    top = REST_LOW
    cylinder(m, STEM, x, z, 0.0050, 0.036, top - 0.0072, 18)
    cylinder(m, STEM, x, z, 0.0095, top - 0.0080, top - 0.0064, 24)
    cylinder(m, color, x, z, 0.0150, top - 0.0064, top - 0.0016, 28)
    m.frustum(color, circle(x, z, 0.0150, 28), circle(x, z, 0.0132, 28), top - 0.0016, top)
    m.prism(color, circle(x, z, 0.0132, 28), top, top, caps=(False, True))
    return m


# The two levers' paths (x, z), from under their cap to the controller's buttons over the trough,
# and the trough, beyond the B tray on the robot's left: the A lever leaves the blue cap forward
# and swings round, the B lever runs out from the red cap; they end side by side.
A_LEVER = [(0.138, 0.0), (0.185, 0.0), (0.185, -0.120), (0.135, -0.165), (0.135, -0.200)]
B_LEVER = [(0.065, -0.1194), (0.065, -0.150), (0.110, -0.180), (0.110, -0.200)]
# The lever ends, which dip when their cap is pressed, run from z -0.200 to -0.236 at the x of the
# controller's A and B buttons their pegs push.
LEVER_END = (-0.200, -0.236)
BUTTON_X = {'A': 0.135, 'B': 0.110}
LEVER_Y = (0.030, 0.038)
BUTTON_Y = 0.034
TROUGH = (0.040, 0.196, -0.284, -0.248)  # x0, x1, z0, z1
# The controller standing on its long edge in the trough, its face toward the levers (+z).
PAD_BOX = (0.058, 0.178, 0.0040, 0.0570, -0.275, -0.257)  # x0, x1, y0, y1, z0, z1
PAD_FACE = -0.2566  # the black face plate's front
BUTTON_FRONT = PAD_FACE + 0.0024


def tray_frame():
    """The trays' white posts, the light lattice under the levers, the clips into the base, the
    long open trough the controller lies in (empty here)."""
    m = Mesh()
    for column in (1, 2):
        x, z = column_xz(column)
        cylinder(m, KIT_WHITE, x, z, 0.0068, 0.0, 0.040, 20)
        cylinder(m, KIT_SHADE, x, z, 0.0074, 0.0, 0.005, 20)
        # The clip arm from the post into the base's notch.
        r = math.hypot(x, z)
        beam(m, KIT, [x * 0.096 / r, 0.026, z * 0.096 / r], [x * 0.124 / r, 0.026, z * 0.124 / r], 0.006, 0.006)
    for path in (A_LEVER, B_LEVER):
        lattice(m, KIT, path, 0.0, LEVER_Y[0], width=0.0045)
    # The block the lever ends rest over, at the trough's inner wall.
    m.box(KIT, [0.096, 0.0, TROUGH[3]], [0.149, LEVER_Y[0] - 0.002, LEVER_END[0] - 0.006])
    # A cross brace between the two girders.
    lattice(m, KIT, [(0.0715, -0.150), (0.150, -0.150)], 0.0, 0.016)
    # The trough: a floor, two long walls and two ends, its outer wall a little higher.
    x0, x1, z0, z1 = TROUGH
    w = 0.0028
    m.box(KIT, [x0, 0.0, z0], [x1, 0.004, z1])
    m.box(KIT, [x0, 0.004, z1 - w], [x1, 0.017, z1])
    m.box(KIT, [x0, 0.004, z0], [x1, 0.020, z0 + w])
    for x in (x0, x1 - w):
        m.box(KIT, [x, 0.004, z0 + w], [x + w, 0.017, z1 - w])
    m.box(KIT_SHADE, [x0 + w, 0.0040, z0 + w], [x1 - w, 0.0045, z1 - w])
    return m


def levers():
    """The two dark-grey channel levers, their row of rectangular holes (their ends apart)."""
    m = Mesh()
    y0, y1 = LEVER_Y
    for path in (A_LEVER, B_LEVER):
        bar(m, LEVER, path, 0.011, y0, y1)
        lever_holes(m, path, y1)
    return m


def lever_holes(m, path, y1):
    for (ax, az), (bx, bz) in zip(path, path[1:]):
        length = math.hypot(bx - ax, bz - az)
        along = ((bx - ax) / length, (bz - az) / length)
        count = int(length / 0.011)
        for k in range(count):
            t = (k + 0.5) / count * length
            oriented_box(m, LEVER_HOLE, (ax + along[0] * t, az + along[1] * t), along, 0.0028, 0.0034,
                         y1, y1 + 0.0004)


def lever_end(button):
    """A lever's last stretch over the trough and the white peg on its end that pushes the
    controller's button; view.rs dips it when the cap is pressed. It starts 1.5 mm inside the
    fixed part (a hair thinner), so the push opens no gap."""
    m = Mesh()
    x = BUTTON_X[button]
    path = [(x, LEVER_END[0] + 0.0015), (x, LEVER_END[1])]
    bar(m, LEVER, path, 0.0104, LEVER_Y[0] + 0.0002, LEVER_Y[1] - 0.0002)
    lever_holes(m, path, LEVER_Y[1] - 0.0002)
    rod_z(m, PEG, x, BUTTON_Y, 0.0026, LEVER_END[1], BUTTON_FRONT, segments=12)
    return m


def pad():
    """Controller 2, a light-grey NES-style pad standing on its long edge in the trough, its
    black face toward the levers: the d-pad at one end, select and start, the two round buttons
    (drawn apart, they move) under the lever ends."""
    m = Mesh()
    x0, x1, y0, y1, z0, z1 = PAD_BOX
    m.box(KIT_WHITE, [x0, y0, z0], [x1, y1, z1])
    # The cable leaving the d-pad end.
    m.box(CUP, [x0 - 0.012, y1 - 0.0145, z0 + 0.007], [x0, y1 - 0.0095, z1 - 0.005])
    # The black face plate, a grey band across it, the red labels' strip.
    face = PAD_FACE
    m.box(CUP, [x0 + 0.006, y0 + 0.006, z1], [x1 - 0.006, y1 - 0.006, face])
    m.box(KIT_SHADE, [x0 + 0.036, y0 + 0.016, face], [x1 - 0.030, y1 - 0.016, face + 0.0003])
    for k in range(3):
        y = y0 + 0.020 + k * 0.0055
        m.box(CUP, [x0 + 0.040, y, face + 0.0003], [x1 - 0.034, y + 0.0022, face + 0.0005])
    # The d-pad, raised dark.
    cx, cy = x0 + 0.022, (y0 + y1) / 2
    m.box(STEM, [cx - 0.0085, cy - 0.0027, face], [cx + 0.0085, cy + 0.0027, face + 0.0020])
    m.box(STEM, [cx - 0.0027, cy - 0.0085, face], [cx + 0.0027, cy + 0.0085, face + 0.0020])
    # Select and start: two small dark pills on the grey band.
    for x in (x0 + 0.048, x0 + 0.060):
        m.box(STEM, [x - 0.0035, cy - 0.0060, face + 0.0003], [x + 0.0035, cy - 0.0030, face + 0.0012])
    # The two button wells.
    for x in BUTTON_X.values():
        rod_z(m, KIT_SHADE, x, BUTTON_Y, 0.0062, face, face + 0.0006)
    return m


def pad_button(button):
    """A red round button of the pad; view.rs pushes it in when its cap is pressed."""
    m = Mesh()
    rod_z(m, CAP_RED, BUTTON_X[button], BUTTON_Y, 0.0048, PAD_FACE, BUTTON_FRONT)
    return m


def accessories():
    return {
        'Robot/GyroHolders/Spinner/Top': spinner_top(),
        'Robot/GyroHolders/Spinner/Cube': spinner_cube(),
        'Robot/GyroHolders/AButton': tray_cap(2, CAP_BLUE),
        'Robot/GyroHolders/BButton': tray_cap(1, CAP_RED),
        'Robot/GyroHolders/Right1': holder(3),
        'Robot/GyroHolders/Right2': holder(4),
        'Robot/GyroHolders/Struts': struts(),
        'Robot/GyroHolders/TrayFrame': tray_frame(),
        'Robot/GyroHolders/Levers': levers(),
        'Robot/GyroHolders/LeverAEnd': lever_end('A'),
        'Robot/GyroHolders/LeverBEnd': lever_end('B'),
        'Robot/GyroHolders/Pad': pad(),
        'Robot/GyroHolders/PadA': pad_button('A'),
        'Robot/GyroHolders/PadB': pad_button('B'),
    }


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
    kit = accessories()
    identity = [1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0]
    known = {node['path'] for node in document['nodes']}
    at = max(i for i, node in enumerate(document['nodes']) if node['path'].startswith('Robot/GyroHolders'))
    for path in [p for p in kit if p not in known]:
        at += 1
        document['nodes'].insert(at, {'path': path, 'transform': identity, 'mesh': None, 'top_level': False})
    for path, mesh in kit.items():
        parts[path] = ('Zax_' + path.split('/')[-1].replace('Spinner', ''), mesh)
    for node in document['nodes']:
        if node['path'] in kit:
            node['transform'] = identity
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
    print('robot body and kit: %d triangles' % triangles)


if __name__ == '__main__':
    main()
