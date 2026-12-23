"""Stage scanned roof maps with checksums. Powered by Poly Haven."""
import hashlib
import json
from pathlib import Path
import urllib.request
from PIL import Image

ROOT = Path(__file__).resolve().parents[1]
DEST = ROOT / 'art/vernacular/thatch'
CACHE = ROOT / 'dist/thatch-source'
ASSET = 'thatch_roof_angled'


def fetch(url):
    request = urllib.request.Request(url, headers={'User-Agent': 'TCE-asset-preparation/1.0'})
    with urllib.request.urlopen(request, timeout=120) as response:
        return response.read()


def main():
    DEST.mkdir(parents=True, exist_ok=True)
    CACHE.mkdir(parents=True, exist_ok=True)
    cached = CACHE / 'files.json'
    if not cached.exists():
        cached.write_bytes(fetch('https://api.polyhaven.com/files/' + ASSET))
    files = json.loads(cached.read_text())
    maps = []
    for kind, source in [('Color', 'Diffuse'), ('Normal', 'nor_gl'), ('Roughness', 'Rough')]:
        entry = files[source]['2k']['png']
        original = CACHE / Path(entry['url']).name
        if not original.exists() or hashlib.md5(original.read_bytes()).hexdigest() != entry['md5']:
            data = fetch(entry['url'])
            if hashlib.md5(data).hexdigest() != entry['md5']:
                raise RuntimeError('Source checksum mismatch: ' + original.name)
            original.write_bytes(data)
        path = DEST / original.name
        with Image.open(original) as image:
            if image.mode in ('I', 'I;16', 'I;16B'):
                image = image.point(lambda value: value / 257).convert('L')
            image.convert('L' if kind == 'Roughness' else 'RGB').save(path)
        maps.append({'kind': kind, 'file': path.name, 'url': entry['url'],
                     'source_sha256': hashlib.sha256(original.read_bytes()).hexdigest(),
                     'sha256': hashlib.sha256(path.read_bytes()).hexdigest(),
                     'conversion': 'Pillow 8-bit RGB or grayscale; 16-bit grayscale divided by 257'})
        print(path.name, path.stat().st_size, flush=True)
    (DEST / 'manifest.json').write_text(json.dumps({
        'source': 'https://polyhaven.com/a/' + ASSET,
        'license': 'CC0-1.0', 'license_url': 'https://polyhaven.com/license',
        'authors': {'Dimitrios Savva': 'Photography', 'Rob Tuytel': 'Processing'},
        'api_credit': 'Powered by Poly Haven', 'tile_metres': .54, 'maps': maps,
    }, indent=2) + '\n', encoding='utf-8')


if __name__ == '__main__':
    main()
