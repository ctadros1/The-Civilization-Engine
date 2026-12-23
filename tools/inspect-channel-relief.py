"""Measure bank relief from terrain_inspect exports, without changing a saved world."""
import argparse
import array
import json
import math
from pathlib import Path
import statistics
import sys


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('folder', type=Path)
    args = parser.parse_args()
    meta = json.loads((args.folder / 'metadata.json').read_text(encoding='utf-8'))
    bed = array.array('f')
    bed.frombytes((args.folder / 'bed.f32').read_bytes())
    if sys.byteorder != 'little':
        bed.byteswap()
    water = (args.folder / 'water.u8').read_bytes()
    w, h, cell = meta['width'], meta['height'], meta['cell_size_m']
    if len(bed) != w * h or len(water) != w * h:
        raise ValueError('Terrain export dimensions disagree')

    def height(x, y):
        x, y = max(0, min(w-1, x/cell-.5)), max(0, min(h-1, y/cell-.5))
        i, j = int(x), int(y)
        a, b = x-i, y-j
        row0, row1 = j*w, min(j+1, h-1)*w
        right = min(i+1, w-1)
        return ((1-b)*((1-a)*bed[row0+i] + a*bed[row0+right])
                + b*((1-a)*bed[row1+i] + a*bed[row1+right]))

    rows = []
    reaches = json.loads((args.folder / 'channels.json').read_text(encoding='utf-8'))
    for reach in reaches:
        if reach['width_m'] < cell:
            continue
        for section in reach['sections'][1:-1]:
            x, y = section['centre_m']
            dx, dy = section['half_span_m']
            radius = math.hypot(dx, dy)
            if radius <= 0:
                continue
            banks = [(x+sign*dx*(1+cell/radius), y+sign*dy*(1+cell/radius))
                     for sign in (-1, 1)]
            # A near-confluence sample in another water cell is not a dry bank.
            if any(not (0 <= bx < w*cell and 0 <= by < h*cell)
                   or water[int(by/cell)*w+int(bx/cell)] != 0 for bx, by in banks):
                continue
            relief = min(height(*bank) for bank in banks) - height(x, y)
            rows.append((relief, reach['mean_stage_m'], reach['bankfull_stage_m']))
    if not rows:
        raise ValueError('No resolved channels with two dry-bank samples')
    print(json.dumps({
        'source': meta['source'], 'generator': meta['saved_generator_version'],
        'sampling': 'interior sections at least one cell wide; dry banks one cell beyond each edge; base terrain',
        'cross_sections': len(rows),
        'median_low_bank_m': statistics.median(r[0] for r in rows),
        'median_mean_stage_m': statistics.median(r[1] for r in rows),
        'median_bankfull_stage_m': statistics.median(r[2] for r in rows),
        'mean_stage_above_low_bank_fraction': sum(a < b for a, b, _ in rows) / len(rows),
    }, indent=2))


if __name__ == '__main__':
    main()
