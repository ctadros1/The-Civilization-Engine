"""Stage the shared terrain surfaces with provenance. Powered by Poly Haven."""
import hashlib
import io
import json
from pathlib import Path
import urllib.request
import zipfile
from PIL import Image

ROOT = Path(__file__).resolve().parents[1]
DEST = ROOT / 'art' / 'terrain'
CACHE = ROOT / 'dist' / 'terrain-source'
HEADERS = {'User-Agent': 'TCE-asset-preparation/1.0'}


def request(url):
    return urllib.request.urlopen(urllib.request.Request(url, headers=HEADERS), timeout=120)


def fresh_grass():
    """Pinned ambientCG source, separate from the existing dry-grass photograph."""
    filename = 'Grass004_2K-PNG.zip'
    url = 'https://ambientcg.com/get?file=' + filename
    digest = '08dc98c95a936794b01b4c406bac578137688e603c678f98bb0512bf1222b274'
    archive = CACHE / filename
    if not archive.exists():
        partial = archive.with_suffix('.partial')
        with request(url) as response, partial.open('wb') as output:
            while chunk := response.read(1024 * 1024):
                output.write(chunk)
        if hashlib.sha256(partial.read_bytes()).hexdigest() != digest:
            raise RuntimeError('Fresh grass archive differs from the reviewed source')
        partial.replace(archive)
    if hashlib.sha256(archive.read_bytes()).hexdigest() != digest:
        raise RuntimeError('Fresh grass archive checksum mismatch')
    maps, average = [], []
    with zipfile.ZipFile(archive) as bundle:
        for kind, suffix in [('Color', 'Color'), ('Normal', 'NormalGL'), ('Roughness', 'Roughness')]:
            member = 'Grass004_2K-PNG_' + suffix + '.png'
            raw = bundle.read(member)
            path = DEST / member
            with Image.open(io.BytesIO(raw)) as image:
                if image.mode in ('I', 'I;16', 'I;16B'):
                    image = image.point(lambda value: value / 257).convert('L')
                image = image.convert('L' if kind == 'Roughness' else 'RGB')
                image.save(path)
                if kind == 'Color':
                    for channel in image.split():
                        average.append(sum(count * ((value/255)/12.92 if value/255 <= .04045 else
                                                    ((value/255+.055)/1.055)**2.4)
                                           for value, count in enumerate(channel.histogram())) / (image.width * image.height))
            maps.append({'kind': kind, 'file': path.name, 'url': url, 'archive_member': member,
                         'source_sha256': hashlib.sha256(raw).hexdigest(),
                         'conversion': 'Pillow 8-bit RGB or grayscale; 16-bit grayscale divided by 257',
                         'sha256': hashlib.sha256(path.read_bytes()).hexdigest(), 'bytes': path.stat().st_size})
            print(path.name, path.stat().st_size, flush=True)
    return {'name': 'FreshGrass', 'source': 'https://ambientcg.com/a/Grass004',
            'license_url': 'https://docs.ambientcg.com/license/', 'creation_method': 'PBRProcedural',
            'source_archive_sha256': digest, 'tile_metres': 1.4,
            'average_linear_rgb': average, 'maps': maps}


def main():
    DEST.mkdir(parents=True, exist_ok=True)
    CACHE.mkdir(parents=True, exist_ok=True)
    surfaces = []
    for asset, name, metres in [('grass_ground', 'Grass', 2.51),
                                ('forest_ground_04', 'Forest', 3.2),
                                ('rock_01', 'Rock', 1.5),
                                ('river_small_rocks', 'Riverbed', 2.9),
                                ('dry_mud_field_001', 'FieldSoil', 3.0)]:
        cached = CACHE / (asset + '.json')
        if not cached.exists():
            with request('https://api.polyhaven.com/files/' + asset) as response:
                cached.write_bytes(response.read())
        files = json.loads(cached.read_text())
        maps = []
        average = []
        for kind, source in [('Color', 'Diffuse'), ('Normal', 'nor_gl'), ('Roughness', 'Rough')]:
            entry = files[source]['2k']['png']
            path = DEST / Path(entry['url']).name
            original = CACHE / path.name
            if not original.exists() and path.exists() and hashlib.md5(path.read_bytes()).hexdigest() == entry['md5']:
                original.write_bytes(path.read_bytes())
            if not original.exists() or hashlib.md5(original.read_bytes()).hexdigest() != entry['md5']:
                partial = original.with_suffix('.partial')
                with request(entry['url']) as response, partial.open('wb') as output:
                    while chunk := response.read(1024 * 1024):
                        output.write(chunk)
                if hashlib.md5(partial.read_bytes()).hexdigest() != entry['md5']:
                    raise RuntimeError('Source checksum mismatch: ' + path.name)
                partial.replace(original)
            # Normalize source precision explicitly before the real-time texture importer.
            with Image.open(original) as image:
                if image.mode in ('I', 'I;16', 'I;16B'):
                    image = image.point(lambda value: value / 257).convert('L')
                image = image.convert('L' if kind == 'Roughness' else 'RGB')
                image.save(path)
                if kind == 'Color':
                    for channel in image.split():
                        histogram = channel.histogram()
                        average.append(sum(count * ((value/255)/12.92 if value/255 <= .04045 else
                                                     ((value/255+.055)/1.055)**2.4)
                                           for value, count in enumerate(histogram)) / (image.width * image.height))
            maps.append({'kind': kind, 'file': path.name, 'url': entry['url'],
                         'source_sha256': hashlib.sha256(original.read_bytes()).hexdigest(),
                         'conversion': 'Pillow 8-bit RGB or grayscale; 16-bit grayscale divided by 257',
                         'sha256': hashlib.sha256(path.read_bytes()).hexdigest(),
                         'bytes': path.stat().st_size})
            print(path.name, path.stat().st_size, flush=True)
        surfaces.append({'name': name, 'source': 'https://polyhaven.com/a/' + asset,
                         'tile_metres': metres, 'average_linear_rgb': average, 'maps': maps})
    surfaces.append(fresh_grass())
    (DEST / 'manifest.json').write_text(json.dumps({
        'license': 'CC0-1.0', 'license_url': 'https://creativecommons.org/publicdomain/zero/1.0/',
        'source_license_urls': ['https://polyhaven.com/license', 'https://docs.ambientcg.com/license/'],
        'api_credit': 'Powered by Poly Haven', 'surfaces': surfaces,
    }, indent=2) + '\n', encoding='utf-8')


if __name__ == '__main__':
    main()
