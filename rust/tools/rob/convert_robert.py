"""Converts Robert's Godot scene into the robot asset Zaxnes embeds (lot ROB).

Robert: github.com/Aluminite/Robert, GPL-3.0, by Aluminite. The meshes are stored in
`Robert-Godot/RobotScene.tscn` as Godot 4 `ArrayMesh` surfaces; the three textures are PNG
files next to it. Blender is not needed.

usage: python -I convert_robert.py <RobotScene.tscn> <folder of the three PNGs> <out folder>

Writes `robot.json` (every mesh as plain triangles, every node of the robot with its rest
transform) and the textures resized to 512 x 512.
"""

import base64
import json
import math
import os
import re
import struct
import sys

from PIL import Image

FLAG_COMPRESS = 1 << 29
VERTEX, NORMAL, TANGENT, COLOR, UV = 1, 2, 4, 8, 16

TEXTURES = {
    'res://ROB_head_texture.png': 'head',
    'res://block_texture.png': 'block',
    'res://gyro-texture.png': 'gyro',
}
TEXTURE_SIZE = 512


def field(text, key):
    match = re.search(r'"%s": ([^\n]*)' % key, text)
    return match.group(1).rstrip(',') if match else None


def numbers(text):
    return [float(value) for value in re.findall(r'-?[0-9.]+(?:e-?[0-9]+)?', text)]


def octahedron_decode(u, v):
    x, y = u * 2.0 - 1.0, v * 2.0 - 1.0
    z = 1.0 - abs(x) - abs(y)
    t = min(max(-z, 0.0), 1.0)
    x += -t if x >= 0 else t
    y += -t if y >= 0 else t
    length = math.sqrt(x * x + y * y + z * z) or 1.0
    return [x / length, y / length, z / length]


def resources(scene):
    """Every sub-resource: (type, id) -> its text."""
    found = {}
    for match in re.finditer(r'\[sub_resource type="([^"]+)" id="([^"]+)"\]\n(.*?)(?=\n\[)', scene, re.S):
        found[match.group(2)] = (match.group(1), match.group(3))
    return found


def external(scene):
    return {
        match.group(2): match.group(1)
        for match in re.finditer(r'\[ext_resource type="[^"]+" uid="[^"]+" path="([^"]+)" id="([^"]+)"\]', scene)
    }


def material(resource_id, subs, ext):
    """The look of a material: colour, texture, an overlay texture drawn over it, vertex colours."""
    look = {'color': [1.0, 1.0, 1.0, 1.0], 'texture': None, 'overlay': None, 'vertex_colors': False,
            'emission': None}
    if resource_id is None:
        return look
    _, text = subs[resource_id]
    color = re.search(r'albedo_color = Color\(([^)]*)\)', text)
    if color:
        look['color'] = numbers(color.group(1))
    texture = re.search(r'albedo_texture = ExtResource\("([^"]+)"\)', text)
    if texture:
        look['texture'] = TEXTURES[ext[texture.group(1)]]
    emission = re.search(r'emission = Color\(([^)]*)\)', text)
    if emission:
        look['emission'] = numbers(emission.group(1))
    look['vertex_colors'] = 'vertex_color_use_as_albedo = true' in text
    following = re.search(r'next_pass = SubResource\("([^"]+)"\)', text)
    if following:
        look['overlay'] = material(following.group(1), subs, ext)['texture']
    return look


def surface(text, subs, ext):
    fmt = int(field(text, 'format')) & ((1 << 35) - 1)
    count = int(field(text, 'vertex_count'))
    aabb = numbers(field(text, 'aabb'))
    vertex = base64.b64decode(re.search(r'"vertex_data": PackedByteArray\("([^"]*)"\)', text).group(1))
    attribute = re.search(r'"attribute_data": PackedByteArray\("([^"]*)"\)', text)
    attribute = base64.b64decode(attribute.group(1)) if attribute else b''
    index = base64.b64decode(re.search(r'"index_data": PackedByteArray\("([^"]*)"\)', text).group(1))
    compressed = bool(fmt & FLAG_COMPRESS)
    # Godot 4 keeps the positions of every vertex first, then the normals and tangents of every
    # vertex (not interleaved), so that a depth pass reads the positions alone.
    position_size = 8 if compressed else 12
    normal_size = 0
    if fmt & NORMAL:
        normal_size = 4 if compressed or not fmt & TANGENT else 8
    stride = position_size + normal_size
    normals_at = position_size * count
    attribute_stride = (4 if fmt & COLOR else 0) + ((4 if compressed else 8) if fmt & UV else 0)
    assert stride * count == len(vertex), (stride, count, len(vertex))
    assert attribute_stride * count == len(attribute), (attribute_stride, count, len(attribute))
    positions, normals, uvs, colors = [], [], [], []
    for i in range(count):
        at = i * position_size
        if compressed:
            raw = struct.unpack_from('<3H', vertex, at)
            positions += [aabb[k] + raw[k] / 65535.0 * aabb[3 + k] for k in range(3)]
        else:
            positions += list(struct.unpack_from('<3f', vertex, at))
        if fmt & NORMAL:
            u, v = struct.unpack_from('<2H', vertex, normals_at + i * normal_size)
            normals += octahedron_decode(u / 65535.0, v / 65535.0)
        at = i * attribute_stride
        if fmt & COLOR:
            colors += [c / 255.0 for c in struct.unpack_from('<4B', attribute, at)]
            at += 4
        if fmt & UV:
            if compressed:
                uvs += [c / 65535.0 for c in struct.unpack_from('<2H', attribute, at)]
            else:
                uvs += list(struct.unpack_from('<2f', attribute, at))
    indices = list(struct.unpack('<%dH' % (len(index) // 2), index))
    assert int(field(text, 'index_count')) == len(indices)
    look = material(
        (re.search(r'"material": SubResource\("([^"]+)"\)', text) or [None, None])[1], subs, ext)
    return dict(look, positions=positions, normals=normals, uvs=uvs, colors=colors, indices=indices)


def primitive(kind, text, subs, ext):
    """Godot's generated meshes, rebuilt: a hemisphere, a box, a cylinder."""
    values = dict((key, float(value)) for key, value in re.findall(r'^(\w+) = (-?[0-9.]+)$', text, re.M))
    look = material((re.search(r'material = SubResource\("([^"]+)"\)', text) or [None, None])[1], subs, ext)
    positions, normals, indices = [], [], []

    def quad(a, b, c, d):
        base = len(positions) // 3
        for point in (a, b, c, d):
            positions.extend(point)
        indices.extend([base, base + 1, base + 2, base, base + 2, base + 3])

    if kind == 'BoxMesh':
        size = numbers(re.search(r'size = Vector3\(([^)]*)\)', text).group(1))
        hx, hy, hz = (s / 2 for s in size)
        corners = [[x, y, z] for x in (-hx, hx) for y in (-hy, hy) for z in (-hz, hz)]
        for face in ((0, 1, 3, 2), (4, 6, 7, 5), (0, 4, 5, 1), (2, 3, 7, 6), (0, 2, 6, 4), (1, 5, 7, 3)):
            quad(*(corners[k] for k in face))
    elif kind == 'CylinderMesh':
        radius, half = values.get('top_radius', 0.5), values.get('height', 2.0) / 2
        segments = 24
        ring = [(radius * math.cos(2 * math.pi * k / segments), radius * math.sin(2 * math.pi * k / segments))
                for k in range(segments + 1)]
        for k in range(segments):
            (x0, z0), (x1, z1) = ring[k], ring[k + 1]
            quad([x0, -half, z0], [x1, -half, z1], [x1, half, z1], [x0, half, z0])
            quad([0, half, 0], [x0, half, z0], [x1, half, z1], [0, half, 0])
    elif kind == 'SphereMesh':
        radius = values.get('radius', 0.5)
        rings, segments = 6, 16
        top = 'is_hemisphere = true' in text
        for r in range(rings):
            a0 = math.pi / 2 * r / rings if top else math.pi * r / rings - math.pi / 2
            a1 = math.pi / 2 * (r + 1) / rings if top else math.pi * (r + 1) / rings - math.pi / 2
            for s in range(segments):
                b0, b1 = 2 * math.pi * s / segments, 2 * math.pi * (s + 1) / segments

                def point(a, b):
                    return [radius * math.cos(a) * math.cos(b), radius * math.sin(a), radius * math.cos(a) * math.sin(b)]

                quad(point(a0, b0), point(a0, b1), point(a1, b1), point(a1, b0))
    return dict(look, positions=positions, normals=normals, uvs=[], colors=[], indices=indices)


def nodes(scene):
    found = []
    pattern = r'\[node name="([^"]+)" type="([^"]+)"(?: parent="([^"]*)")?[^\]]*\]\n(.*?)(?=\n\[|\Z)'
    for match in re.finditer(pattern, scene, re.S):
        name, kind, parent, body = match.groups()
        if parent is None:
            continue
        path = name if parent == '.' else parent + '/' + name
        if not path.startswith('Robot'):
            continue
        transform = re.search(r'transform = Transform3D\(([^)]*)\)', body)
        mesh = re.search(r'^mesh = SubResource\("([^"]+)"\)', body, re.M)
        found.append({
            'path': path,
            'transform': numbers(transform.group(1)) if transform else [1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0],
            'mesh': mesh.group(1) if mesh else None,
            'top_level': 'top_level = true' in body,
        })
    return found


def main():
    scene_path, textures_folder, out = sys.argv[1:4]
    scene = open(scene_path, encoding='utf-8').read()
    subs = resources(scene)
    ext = external(scene)
    robot_nodes = nodes(scene)
    meshes = {}
    for node in robot_nodes:
        mesh_id = node['mesh']
        if mesh_id is None or mesh_id in meshes:
            continue
        kind, text = subs[mesh_id]
        if kind == 'ArrayMesh':
            meshes[mesh_id] = [surface(s.group(1), subs, ext) for s in re.finditer(r'\{(.*?)\n\}', text, re.S)]
        else:
            meshes[mesh_id] = [primitive(kind, text, subs, ext)]
    os.makedirs(out, exist_ok=True)
    for source, name in TEXTURES.items():
        picture = Image.open(os.path.join(textures_folder, source[len('res://'):])).convert('RGBA')
        picture.resize((TEXTURE_SIZE, TEXTURE_SIZE), Image.LANCZOS).save(os.path.join(out, name + '.png'), optimize=True)

    def rounded(value):
        if isinstance(value, float):
            return round(value, 6)
        if isinstance(value, list):
            return [rounded(item) for item in value]
        if isinstance(value, dict):
            return {key: rounded(item) for key, item in value.items()}
        return value

    document = {
        'source': 'Robert by Aluminite, github.com/Aluminite/Robert, GPL-3.0 (RobotScene.tscn)',
        'nodes': robot_nodes,
        'meshes': meshes,
    }
    with open(os.path.join(out, 'robot.json'), 'w', encoding='utf-8', newline='\n') as handle:
        json.dump(rounded(document), handle, separators=(',', ':'))
    triangles = sum(len(s['indices']) // 3 for surfaces in meshes.values() for s in surfaces)
    print('%d nodes, %d meshes, %d triangles' % (len(robot_nodes), len(meshes), triangles))


if __name__ == '__main__':
    main()
