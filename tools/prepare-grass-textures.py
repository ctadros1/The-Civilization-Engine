"""Normalize CC0 grass maps and record the source/derived provenance for Unreal."""
import hashlib
import json
from pathlib import Path
from PIL import Image

ROOT = Path(__file__).resolve().parents[1]
source = ROOT / 'dist/vegetation-source/grass_medium_01'
target = ROOT / 'art/vegetation'
textures = []
for kind in ('diff','dry_diff','nor_gl','rough','alpha'):
    name = 'grass_medium_01_' + kind + '_1k'
    path = source / 'textures' / (name + ('.jpg' if kind=='diff' else '.png'))
    output = target / 'textures' / (name + '.png')
    with Image.open(path) as image:
        if image.mode.startswith('I'):
            image = image.point(lambda value: value/257).convert('L')
        image.convert('L' if kind in ('rough','alpha') else 'RGB').save(output)
    textures.append({'file':'textures/'+output.name,'family':'grass','kind':kind,
        'source_file':path.name,'source_sha256':hashlib.sha256(path.read_bytes()).hexdigest(),
        'sha256':hashlib.sha256(output.read_bytes()).hexdigest()})
(target/'grass-manifest.json').write_text(json.dumps({
    'version':1,'source':'https://polyhaven.com/a/grass_medium_01','license':'CC0-1.0',
    'source_provenance':json.loads((source/'provenance.json').read_text()),
    'materials':[{'name':'GrassMaterial','family':'grass','foliage':True,'seasonal':True}],
    'meshes':[json.loads((source/record).read_text()) for record in ('prepared-mesh.json','prepared-thatching.json')],
    'textures':textures},indent=2)+'\n')
print('TCE_GRASS_TEXTURES_PREPARED',len(textures))
