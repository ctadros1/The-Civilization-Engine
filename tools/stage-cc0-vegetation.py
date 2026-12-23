"""Cache licensed vegetation sources for offline preparation. Powered by Poly Haven."""
import argparse
import hashlib
import json
from pathlib import Path
import urllib.request

ROOT = Path(__file__).resolve().parents[1]
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--asset', choices=('fir_tree_01', 'grass_medium_01', 'fern_02', 'tree_small_02'), default='fir_tree_01')
ASSET = parser.parse_args().asset
DEST = ROOT / 'dist' / 'vegetation-source' / ASSET
DEST.mkdir(parents=True, exist_ok=True)
HEADERS = {'User-Agent': 'TCE-asset-preparation/1.0'}


def request(url):
    return urllib.request.urlopen(urllib.request.Request(url, headers=HEADERS), timeout=120)


manifest = DEST / 'files.json'
if not manifest.exists():
    with request('https://api.polyhaven.com/files/' + ASSET) as response:
        manifest.write_bytes(response.read())
files = json.loads(manifest.read_text())
model = files['blend']['1k']['blend']
entries = {ASSET + '_1k.blend': model, **model['include']}
if ASSET in ('grass_medium_01', 'fern_02', 'tree_small_02'):
    # Keep the artist's Blend dependencies, plus lossless maps for Unreal preparation.
    for label, role in (('nor_gl', 'nor_gl'), ('Rough', 'rough')):
        entries['textures/' + ASSET + '_' + role + '_1k.png'] = files[label]['1k']['png']
provenance = []
for name, entry in entries.items():
    path = DEST / name
    path.parent.mkdir(parents=True, exist_ok=True)
    if not path.exists() or hashlib.md5(path.read_bytes()).hexdigest() != entry['md5']:
        partial = path.with_suffix(path.suffix + '.partial')
        with request(entry['url']) as response, partial.open('wb') as output:
            while chunk := response.read(1024 * 1024):
                output.write(chunk)
        if hashlib.md5(partial.read_bytes()).hexdigest() != entry['md5']:
            raise RuntimeError('Source checksum mismatch: ' + name)
        partial.replace(path)
    provenance.append({'path': name, 'url': entry['url'],
                       'sha256': hashlib.sha256(path.read_bytes()).hexdigest(),
                       'bytes': path.stat().st_size})
    print(name, path.stat().st_size, flush=True)
(DEST / 'provenance.json').write_text(json.dumps({
    'source': 'https://polyhaven.com/a/' + ASSET,
    'license': 'CC0-1.0', 'license_url': 'https://polyhaven.com/license',
    'api_credit': 'Powered by Poly Haven', 'files': provenance,
}, indent=2) + '\n')
