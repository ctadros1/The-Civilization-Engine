"""Track the visible thatch silhouette above the daub in house 70's live repair."""
import argparse
from pathlib import Path

import numpy as np
from PIL import Image


def measure(folder):
    log = (folder / 'M2Actions.log').read_text(encoding='utf-8', errors='replace')
    markers = ('TCE_VIEW_EDGE pitch=-32.883 yaw=89.00 scale=1.0000 exposed=0 rays=64 focus_m=1755.0,819.6',
               'TCE_GROUND_STROKE_OK id=28 building=70 ', 'TCE_REPAIR_PAIR_OK building=70 ',
               'TCE_BUILDING_REPAIR id=70 group=50333440 progress=0.337539 ',
               '-TCEDemoRate=0.25 ', '-TCEDemoZoom=600 ', '-TCEAtmosphericLighting ')
    if not all(value in log for value in markers):
        raise ValueError('Use the live 0.25x house 70 replay at yaw 89')
    with Image.open(folder / 'M3Actions.png') as image:
        if image.size != (2560, 1440):
            raise ValueError('Use a raw 1440p view')
        rgb = np.asarray(image.convert('RGB'), dtype=float)
    # Find the dark lip immediately above the lighter wall. Avoid
    # wall posts and the workers. Median over five columns rejects noise.
    parts = []
    for a, b in ((105, 302), (456, 696), (815, 1000)):
        strip = rgb[560:805, a:b]
        wall = (strip[..., 0] > 96) & (strip[..., 2] < strip[..., 0]+1)
        y = np.argmax(wall, axis=0)
        if np.any(y == 0):
            raise ValueError('Missing wall or obstructed view')
        parts.append(np.median(np.lib.stride_tricks.sliding_window_view(y, 5), axis=1))
    height = np.concatenate(parts)
    # Deviation from a straight chord spanning 24 screen pixels.
    kinks = np.concatenate([2*y[12:-12]-y[:-24]-y[24:] for y in parts])
    roughness = np.mean(np.abs(kinks)) / 2
    print(f'{folder.name} columns={len(height)} chord deviation={roughness:.3f} px')
    return height, roughness


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('baseline', type=Path)
    parser.add_argument('candidate', type=Path)
    args = parser.parse_args()
    ref, before = measure(args.baseline)
    current, after = measure(args.candidate)
    if after < 1.35*before or np.abs(ref-current).mean() > 12:
        raise SystemExit('Expected shorter reed ends along the same eave')
