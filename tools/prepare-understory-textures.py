"""Normalize licensed understory maps and record the source/prepared checksums."""
import hashlib
import json
from pathlib import Path
from PIL import Image

ROOT = Path(__file__).resolve().parents[1]
source = ROOT / 'dist/vegetation-source/fern_02'
target = ROOT / 'art/vegetation'
provenance = json.loads((source / 'provenance.json').read_text())
for entry in provenance['files']:
    if hashlib.sha256((source / entry['path']).read_bytes()).hexdigest() != entry['sha256']:
        raise RuntimeError('Fern source checksum mismatch: ' + entry['path'])
textures = []
for kind in ('diff', 'nor_gl', 'rough', 'alpha'):
    name = 'fern_02_' + kind + '_1k'
    path = source / 'textures' / (name + ('.jpg' if kind == 'diff' else '.png'))
    output = target / 'textures' / (name + '.png')
    with Image.open(path) as image:
        if image.mode.startswith('I'):
            image = image.point(lambda value: value / 257).convert('L')
        image.convert('L' if kind in ('rough', 'alpha') else 'RGB').save(output)
    textures.append({'file': 'textures/' + output.name, 'family': 'fern', 'kind': kind,
        'source_file': path.name, 'source_sha256': hashlib.sha256(path.read_bytes()).hexdigest(),
        'sha256': hashlib.sha256(output.read_bytes()).hexdigest()})
(target / 'understory-manifest.json').write_text(json.dumps({
    'version': 1, 'source': 'https://polyhaven.com/a/fern_02', 'license': 'CC0-1.0',
    'source_provenance': provenance,
    'materials': [{'name': 'UnderstoryMaterial', 'family': 'fern', 'foliage': True,
        'seasonal': True, 'upward_normal': .15, 'soil_response': True}],
    'meshes': json.loads((source / 'prepared-meshes.json').read_text()),
    'textures': textures}, indent=2) + '\n')
print('TCE_UNDERSTORY_TEXTURES_PREPARED', len(textures))
