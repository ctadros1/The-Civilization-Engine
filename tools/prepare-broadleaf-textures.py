"""Normalize the CC0 broadleaf maps while retaining source and prepared provenance."""
import hashlib
import json
from pathlib import Path
from PIL import Image

ROOT = Path(__file__).resolve().parents[1]
source = ROOT / 'dist/vegetation-source/tree_small_02'
target = ROOT / 'art/vegetation'
provenance = json.loads((source / 'provenance.json').read_text())
for entry in provenance['files']:
    if hashlib.sha256((source / entry['path']).read_bytes()).hexdigest() != entry['sha256']:
        raise RuntimeError('Broadleaf source checksum mismatch: ' + entry['path'])
textures = []
for family, suffix in [('broadleaf_branch', '_branch'), ('broadleaf_leaves', '_leaves'), ('broadleaf_trunk', '')]:
    for kind in ('diff', 'nor_gl', 'rough', 'alpha'):
        if kind == 'alpha' and family != 'broadleaf_leaves':
            continue
        name = 'tree_small_02' + suffix + '_' + kind + '_1k'
        path = source / 'textures' / (name + ('.jpg' if not suffix and kind == 'diff' else '.png'))
        output = target / 'textures' / (name + '.png')
        with Image.open(path) as image:
            if image.mode.startswith('I'):
                image = image.point(lambda value: value / 257).convert('L')
            image.convert('L' if kind in ('rough', 'alpha') else 'RGB').save(output)
        textures.append({'file': 'textures/' + output.name, 'family': family, 'kind': kind,
            'source_file': path.name, 'source_sha256': hashlib.sha256(path.read_bytes()).hexdigest(),
            'sha256': hashlib.sha256(output.read_bytes()).hexdigest()})
(target / 'broadleaf-manifest.json').write_text(json.dumps({
    'version': 1, 'source': 'https://polyhaven.com/a/tree_small_02', 'license': 'CC0-1.0',
    'source_provenance': provenance,
    'materials': [
        {'name': 'BroadleafBranches', 'family': 'broadleaf_branch'},
        {'name': 'BroadleafLeaves', 'family': 'broadleaf_leaves', 'foliage': True, 'deciduous': True},
        {'name': 'BroadleafTrunk', 'family': 'broadleaf_trunk'}],
    'meshes': json.loads((source / 'prepared-meshes.json').read_text()),
    'textures': textures}, indent=2) + '\n')
print('TCE_BROADLEAF_TEXTURES_PREPARED', len(textures))
