#!/usr/bin/env python3
"""Generate the 32-face orb mesh with one texture repeat per vertical hemisphere."""
import json
import math
from pathlib import Path

from generate_mushroom_blocks import png_bytes, read_png

ROOT = Path(__file__).resolve().parents[1]
SLICES = 8
BANDS = 4
MODEL = 'models/item/yin_yang_orb_sphere.json'
MESH = 'models/obj/yin_yang_orb_sphere.obj'
MATERIAL = 'models/obj/yin_yang_orb_sphere.mtl'
VARIANTS = ('precision', 'homing', 'bouncing')


def mesh_text():
    vertices = [(0.5, 1, 0.5)]
    for ring in range(1, BANDS):
        latitude = math.pi * ring / BANDS
        radius = 0.5 * math.sin(latitude)
        for column in range(SLICES):
            longitude = -math.pi / 2 + 2 * math.pi * column / SLICES
            vertices.append((0.5 + radius * math.sin(longitude),
                             0.5 + 0.5 * math.cos(latitude),
                             0.5 + radius * math.cos(longitude)))
    vertices.append((0.5, 0, 0.5))
    lines = ['mtllib yin_yang_orb_sphere.mtl', 'o yin_yang_orb']
    lines.extend(f'v {x:.8f} {y:.8f} {z:.8f}' for x, y, z in vertices)
    uvs = {}
    faces = []
    for band in range(BANDS):
        for column in range(SLICES):
            repeat = SLICES // 2
            left = (column % repeat) / repeat
            right = left + 1 / repeat
            top, bottom = 1 - band / BANDS, 1 - (band + 1) / BANDS
            next_column = (column + 1) % SLICES
            upper_left = 2 + (band - 1) * SLICES + column
            upper_right = 2 + (band - 1) * SLICES + next_column
            lower_left = 2 + band * SLICES + column
            lower_right = 2 + band * SLICES + next_column
            if band == 0:
                corners = [(1, (left + right) / 2, top),
                           (lower_left, left, bottom), (lower_right, right, bottom)]
            elif band == BANDS - 1:
                corners = [(upper_left, left, top), (len(vertices), (left + right) / 2, bottom),
                           (upper_right, right, top)]
            else:
                corners = [(upper_left, left, top), (lower_left, left, bottom),
                           (lower_right, right, bottom), (upper_right, right, top)]
            faces.append('f ' + ' '.join(
                f'{vertex}/{uvs.setdefault((u, v), len(uvs) + 1)}' for vertex, u, v in corners))
    lines.extend(f'vt {u:.6f} {v:.6f}' for u, v in uvs)
    return '\n'.join([*lines, 'usemtl orb', *faces, ''])


def opaque_texture(source):
    width, height, pixels = read_png(source)
    # The old mesh used a white inner shell to fill the circular texture's transparent corners.
    opaque = [tuple(255 - ((255 - channel) * alpha + 127) // 255 for channel in (r, g, b))
              + (255,) for r, g, b, alpha in pixels]
    return png_bytes(width, height, opaque)


def main():
    primary = ROOT / 'assets/lunatic'
    model = json.loads((primary / MODEL).read_text())
    model.pop('elements', None)
    model['textures'].pop('core', None)
    model.update(loader='neoforge:obj', model='lunatic:' + MESH, flip_v=True, shade_quads=False)
    for assets in (primary, ROOT / 'sdk/assets/lunatic'):
        if not assets.is_dir():
            continue
        (assets / MODEL).write_text(json.dumps(model, indent=2) + '\n')
        (assets / MESH).parent.mkdir(parents=True, exist_ok=True)
        (assets / MESH).write_text(mesh_text())
        (assets / MATERIAL).write_text('newmtl orb\nmap_Kd #orb\n')
        for variant in VARIANTS:
            path = assets / f'models/item/yin_yang_orb_{variant}.json'
            child = json.loads(path.read_text())
            name = child['textures']['orb'].split(':', 1)[1].removesuffix('_surface')
            output = f'{name}_surface'
            child['textures']['orb'] = 'lunatic:' + output
            path.write_text(json.dumps(child, indent=2) + '\n')
            (assets / f'textures/{output}.png').write_bytes(
                opaque_texture(assets / f'textures/{name}.png'))


if __name__ == '__main__':
    main()
