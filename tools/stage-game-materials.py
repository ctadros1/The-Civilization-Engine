"""Extract a bounded, reproducible set of unencrypted BeamNG textures into private staging.

Run with the project-local Python environment containing Pillow. No game files are changed.
"""
import hashlib
import io
import json
from pathlib import Path
import zipfile
from PIL import Image

ROOT = Path(__file__).resolve().parents[1]
SOURCE = Path('A:/SteamLibrary/steamapps/common/BeamNG.drive/content/assets/materials')
OUT = ROOT / 'dist/local-assets/beamng'
SAMPLES = {
    'oak': ('tileable.zip', 'assets/materials/tileable/wood/m_wood_oak_raw_01/'),
    'stone': ('tileable.zip', 'assets/materials/tileable/stone/m_stonebrick_mixed_01/'),
    'brick': ('tileable.zip', 'assets/materials/tileable/brick/brick_plain/'),
    'soil': ('terrain.zip', 'assets/materials/terrain/grass/dirt_dry_grassy/'),
    'wheat': ('foliage.zip', 'assets/materials/foliage/grass/t_cut_wheat/'),
}
records = []
for family, (archive, prefix) in SAMPLES.items():
    with zipfile.ZipFile(SOURCE / archive) as container:
        for member in sorted(container.namelist()):
            if not member.startswith(prefix) or not member.endswith(('.dds', '.png')):
                continue
            raw = container.read(member)
            # Write only the known basename under a fixed family directory, never archive paths.
            directory = OUT / family
            directory.mkdir(parents=True, exist_ok=True)
            original = directory / Path(member).name
            original.write_bytes(raw)
            entry = dict(source='BeamNG.drive', archive=str(SOURCE / archive), identifier=member,
                         sha256=hashlib.sha256(raw).hexdigest(), family=family,
                         source_bytes=len(raw), intended_use='Reusable material on simulation-designed geometry')
            try:
                with Image.open(io.BytesIO(raw)) as image:
                    entry['source_dimensions'] = list(image.size)
                    rgba = image.convert('RGBA')
                    rgba.thumbnail((1024, 1024), Image.Resampling.LANCZOS)
                    destination = directory / (original.stem + '.png')
                    rgba.save(destination)
                    entry.update(converted=str(destination.relative_to(ROOT)).replace('\\','/'),
                                 dimensions=list(rgba.size), status='converted; private Unreal import candidate',
                                 compatibility='RGBA PNG; base color sRGB; normal orientation/packing requires verification')
            except (OSError, NotImplementedError) as error:
                entry.update(status='staged; conversion unsupported', limitation=str(error))
            records.append(entry)
manifest = ROOT / 'art/local-assets/samples.json'
manifest.write_text(json.dumps(dict(version=1, samples=records), indent=2)+'\n', encoding='utf-8')
print(f'Staged {len(records)} texture maps; {sum("converted" in e for e in records)} converted. {manifest}')
