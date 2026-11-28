#!/usr/bin/env python3
"""Check the shipped orb content, model geometry, and original sound assets."""
import argparse
import json
from pathlib import Path
import zipfile
from collections import Counter

import generate_orbs as generator

ROOT=Path(__file__).resolve().parents[1]

def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--luanti',type=Path)
    args=parser.parse_args()
    variants=[('precision','Precision','#dc143c',''),('homing','Homing','#800080','_purple'),('bouncing','Bouncing','#00ff00','_green')]
    lang=json.loads((ROOT/'assets/lunatic/lang/en_us.json').read_text())
    creative=json.loads((ROOT/'data/lunatic/horizon/creative_tab/lunatic.json').read_text())['items']
    for key,label,color,suffix in variants:
        name='yin_yang_orb_'+key
        item=json.loads((ROOT/f'data/lunatic/horizon/item/{name}.json').read_text())
        assert item['max_stack_size']==16
        assert item['components']['minecraft:item_name']['color']==color
        assert lang['item.lunatic.'+name]=='Yin Yang Orb - '+label
        assert creative.count('lunatic:'+name)==1
        model=json.loads((ROOT/f'assets/lunatic/items/{name}.json').read_text())['model']
        assert model['property']=='minecraft:display_context'
        assert model['cases'][0]['when']=='gui'
    primary = ROOT / 'assets/lunatic'
    for assets in (primary, ROOT / 'sdk/assets/lunatic'):
        if not assets.is_dir():
            continue
        sphere = json.loads((assets / generator.MODEL).read_text())
        assert sphere['loader'] == 'neoforge:obj' and sphere['flip_v']
        assert sphere['model'] == 'lunatic:' + generator.MESH
        mesh = (assets / generator.MESH).read_text()
        assert mesh == generator.mesh_text()
        assert (assets / generator.MATERIAL).read_text() == 'newmtl orb\nmap_Kd #orb\n'
        lines = [line.split() for line in mesh.splitlines()]
        uvs = [tuple(map(float, line[1:])) for line in lines if line[0] == 'vt']
        faces = [[tuple(map(int, corner.split('/'))) for corner in line[1:]]
                 for line in lines if line[0] == 'f']
        assert Counter(map(len, faces)) == {3: 16, 4: 16}
        edges = Counter()
        for face in faces:
            u, v = zip(*(uvs[tex - 1] for _, tex in face))
            assert min(u) >= 0 and max(u) <= 1 and max(u) - min(u) == 0.25
            assert min(v) >= 0 and max(v) <= 1 and max(v) - min(v) == 0.25
            for (a, _), (b, _) in zip(face, face[1:] + face[:1]):
                edges[a, b] += 1
        assert all(count == 1 and edges[b, a] == 1 for (a, b), count in edges.items())
        for variant in generator.VARIANTS:
            child = json.loads((assets / f'models/item/yin_yang_orb_{variant}.json').read_text())
            assert child['parent'] == 'lunatic:item/yin_yang_orb_sphere'
            texture = child['textures']['orb'].removeprefix('lunatic:') + '.png'
            source = texture.replace('_surface.png', '.png')
            assert source != texture
            assert (assets / 'textures' / texture).read_bytes() == generator.opaque_texture(assets / 'textures' / source)
    # Original explosion sprites plus Luanti's two derived colorize palettes.
    particle_files=[]
    atlas=json.loads((ROOT/'assets/lunatic/atlases/orb_particles.json').read_text())
    expected={f'lunatic:particle/yin_yang_orb/{kind}_{i}'
              for kind in ('precision','homing','bouncing') for i in range(1,9)}
    assert {r['sprite'] for s in atlas['sources'] for r in s['regions']}==expected
    for sprite in expected:
        path=ROOT/('assets/lunatic/textures/'+sprite.split(':',1)[1]+'.png')
        assert path.read_bytes().startswith(b'\x89PNG\r\n\x1a\n')
        particle_files.append(path)
    sound_paths={
        'item/purification_rod/activate':'se_option.ogg',
        'item/purification_rod/no_target':'se_ophide.ogg',
        'entity/yin_yang_orb/shoot':'se_plst00.ogg',
        'entity/yin_yang_orb/bounce':'se_graze.ogg',
        'entity/yin_yang_orb/impact':'se_kira00.ogg',
        'entity/explosion_old':'mcl_tnt_tnt_explode.ogg',
        'entity/fairy/jump':'se_kira02.ogg',
        'entity/fairy/cancel':'se_ophide.ogg',
    }
    events=json.loads((ROOT/'assets/lunatic/sounds.json').read_text())
    assert {p.replace('/','.') for p in sound_paths} <= set(events)
    for event,data in events.items():
        if data.get('subtitle', '').startswith('subtitles.lunatic.'):assert data['subtitle'] in lang
        for sound in data['sounds']:
            namespace, name = sound['name'].split(':', 1)
            if namespace == 'lunatic':
                file = ROOT / f'assets/lunatic/sounds/{name}.ogg'
                assert file.read_bytes().startswith(b'OggS')
    if args.luanti:
        for i in range(1,9):
            original=args.luanti/f'lunatic_textures/mods/mcl_lun_items/textures/touhou_particle_red_32x_{i}.png'
            assert (ROOT/f'assets/lunatic/textures/particle/yin_yang_orb/precision_{i}.png').read_bytes()==original.read_bytes()
        source=args.luanti/'Mineclonia-Lunatic/mods/mcl_lun_sounds/sounds'
        for target,original in sound_paths.items():
            assert (ROOT/('assets/lunatic/sounds/'+target+'.ogg')).read_bytes()==(source/original).read_bytes()
        for original in (args.luanti/'lunatic_textures/mods/mcl_lun_items/textures').glob('yin_yang*.png'):
            assert (ROOT/'assets/lunatic/textures/item'/original.name).read_bytes()==original.read_bytes()
    package=ROOT/'target/horizon-mod/lunatic.hmod'
    if package.exists():
        with zipfile.ZipFile(package) as archive:
            for path in particle_files:
                assert archive.read(path.relative_to(ROOT).as_posix())==path.read_bytes()
            for path in (ROOT/'assets/lunatic/sounds').rglob('*.ogg'):
                assert archive.read(path.relative_to(ROOT).as_posix())==path.read_bytes()
    print('PASS: original names/colors, stack size 16, creative entries, sphere geometry/UVs, original textures and original weapon/fairy sound files/events')

if __name__=='__main__':main()
