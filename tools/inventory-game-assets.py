"""Read installed-game manifests and formats; never modify a game installation.

The inventory contains metadata only. Private samples belong under ignored dist/local-assets.
"""
import argparse
import collections
import json
import os
from pathlib import Path
import re

FORMATS = {'.fbx', '.obj', '.gltf', '.glb', '.dae', '.dds', '.png', '.tga', '.jpg',
           '.wav', '.ogg', '.mp3', '.vpk', '.pak', '.utoc', '.ucas', '.uasset',
           '.bundle', '.assets', '.unity3d', '.zip', '.nif', '.ba2', '.bsa', '.mdl',
           '.vmt', '.vtf', '.mesh', '.crp', '.i3d', '.shapes', '.rpf', '.rda',
           '.ovl', '.ovs', '.ms2', '.msh', '.blob', '.mwm', '.bank', '.pck',
           '.vox', '.wad', '.vfs', '.package', '.cas', '.psarc', '.cok', '.cdae'}
TERMS = re.compile(r'wood|timber|stone|brick|roof|thatch|plank|grass|tree|crop|wheat|rock|wall|door|window|water|fire|smoke', re.I)

def fields(path):
    return dict(re.findall(r'"([^"\n]+)"\s+"([^"\n]*)"', path.read_text(encoding='utf-8', errors='replace')))

def inspect(name, path, source):
    counts = collections.Counter()
    samples = []
    indicators = set()
    for root, dirs, files in os.walk(path):
        dirs[:] = sorted(d for d in dirs if d not in ('__pycache__', 'webcache', 'shadercache'))
        for filename in sorted(files):
            p = Path(root) / filename
            ext = p.suffix.lower()
            if filename == 'UnityPlayer.dll' or filename.endswith('.assets'):
                indicators.add('Unity serialized assets')
            if ext in ('.utoc', '.ucas') or filename.endswith('-Win64-Shipping.exe'):
                indicators.add('Unreal cooked packages')
            if ext == '.vpk':
                indicators.add('Valve VPK')
            if ext == '.i3d':
                indicators.add('GIANTS i3D')
            if ext in ('.ovl', '.ovs'):
                indicators.add('Cobra OVL/OVS archives')
            if ext == '.rda':
                indicators.add('Anno RDA archives')
            if ext == '.rpf':
                indicators.add('Rockstar RPF archives')
            if ext == '.ba2':
                indicators.add('Bethesda BA2 archives')
            if ext not in FORMATS:
                continue
            if ext == '.obj':
                # Windows object code also uses .obj; it is not a Wavefront mesh.
                with p.open('rb') as stream:
                    prefix = stream.read(4096)
                if not re.search(rb'(?m)^(v |vn |vt |#.*[Oo][Bb][Jj]|o )', prefix):
                    continue
            counts[ext] += 1
            if len(samples) < 24 and TERMS.search(filename):
                samples.append(str(p.relative_to(path)))
    loose = sum(counts[x] for x in ('.fbx', '.obj', '.gltf', '.glb', '.dae'))
    return dict(source=name, installation=str(path), launcher=source,
                format_evidence=sorted(indicators), formats=dict(sorted(counts.items())),
                candidate_identifiers=samples, loose_meshes=loose,
                status='inventoried; not imported',
                workflow='Copy loose files or inspect unencrypted archives in private staging; retain source hash and identifier. Cooked/serialized formats need engine-specific export; no key recovery.')

def inventory(steam):
    config = (steam / 'steamapps/libraryfolders.vdf').read_text(encoding='utf-8')
    roots = [Path(x.replace('\\\\', '\\')) for x in re.findall(r'"path"\s+"([^"]+)"', config)]
    result = []
    for library in roots:
        for manifest in sorted((library / 'steamapps').glob('appmanifest_*.acf')):
            f = fields(manifest)
            path = library / 'steamapps/common' / f.get('installdir', '')
            if not path.is_dir():
                continue
            item = inspect(f.get('name', manifest.stem), path, 'Steam '+f.get('appid', ''))
            if item:
                result.append(item)
    epic = Path(os.environ.get('PROGRAMDATA', 'C:/ProgramData')) / 'Epic/EpicGamesLauncher/Data/Manifests'
    for manifest in sorted(epic.glob('*.item')):
        f = json.loads(manifest.read_text(encoding='utf-8-sig'))
        if f.get('AppName', '').startswith('UE_') or 'UE_' in f.get('InstallLocation', ''):
            continue
        path = Path(f.get('InstallLocation', ''))
        if any(str(path).lower() == i['installation'].lower() for i in result):
            continue
        if path.is_dir():
            item = inspect(f.get('DisplayName', manifest.stem), path, 'Epic')
            if item:
                result.append(item)
    # Inspect recognizable game roots only, not backup drives or protected WindowsApps.
    additional_roots = [Path(p) for p in (
        'A:/XboxGames', 'B:/Xbox', 'C:/XboxGames', 'D:/Xbox', 'B:/Blizzard Games',
        'A:/Program Files (x86)/Origin Games', 'A:/Program Files (x86)/Rockstar Games',
        'A:/Program Files (x86)/Oculus Library/Software', 'D:/Program Files/EA Games')]
    additional_games = [Path('B:/Program Files/The Sims 4')]
    for root in additional_roots:
        if root.is_dir():
            additional_games.extend(sorted(p for p in root.iterdir() if p.is_dir()))
    for path in additional_games:
        if path.is_dir() and not any(str(path).lower() == i['installation'].lower() for i in result):
            item = inspect(path.name, path, 'Local game directory (presence, not launch-tested)')
            if item:
                result.append(item)
    return dict(version=2, purpose='Local personal-development metadata; no source assets redistributed',
                libraries=[str(p) for p in roots], additional_roots=[str(p) for p in additional_roots],
                games=result)

if __name__ == '__main__':
    parser = argparse.ArgumentParser(__doc__)
    parser.add_argument('--steam', type=Path, default=Path('C:/Program Files (x86)/Steam'))
    parser.add_argument('--out', type=Path, default=Path('art/local-assets/inventory.json'))
    args = parser.parse_args()
    data = inventory(args.steam)
    args.out.parent.mkdir(parents=True, exist_ok=True)
    args.out.write_text(json.dumps(data, indent=2)+'\n', encoding='utf-8')
    print(f"Inventoried {len(data['games'])} installations into {args.out}")
    for item in data['games']:
        if item['loose_meshes'] or item['formats'].get('.zip') or item['formats'].get('.i3d'):
            print(item['source'], item['formats'], item['candidate_identifiers'][:3])
