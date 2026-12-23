"""Check the bound sheaf in the live seed 3 close harvest. Requires Pillow."""
import argparse
from pathlib import Path
import re
from statistics import median

from PIL import Image, ImageChops, ImageFilter, ImageStat


def samples(folder):
    info = (folder / "source-save-info.txt").read_text(encoding="utf-8")
    log = (folder / "M2Actions.log").read_text(encoding="utf-8", errors="replace")
    if not re.search(r"^snapshot\s+04595e2c3f3475c1e3db3339f5d0b3df\s*$", info, re.M):
        raise SystemExit("Expected the seed 3 building snapshot")
    if "TCE_HARVEST_SPACE_OK " not in log or "TCE_CLOSE_FACE_OK id=10 " not in log:
        raise SystemExit("Missing harvest or close view")
    views = {int(i) for i in re.findall(
        r"TCE_PORTRAIT_VIEW frame=(\d+) id=10 distance_cm=195\.00 facing=0\.91\d fov=74\.00 avoid=0\.0", log)}
    for i in re.findall(r"TCE_DEMO_CAPTURE frame=(\d+) elapsed=[\d.]+ kernel_minute=85579\.000 ", log):
        if int(i) not in views:
            continue
        with Image.open(folder / "frames" / f"frame{int(i):04}.jpg") as image:
            if image.size != (2560, 1440):
                raise SystemExit("Use raw 1440p frames")
            # Between the palms and clear of both ties. Measure contrast
            # across the stems separately from contrast along their length.
            patch = image.crop((1328, 864, 1508, 998)).convert("L")
            smooth = patch.filter(ImageFilter.GaussianBlur(1.))

            def detail(dx, dy):
                shifted = ImageChops.offset(smooth, dx, dy)
                delta = ImageChops.difference(shifted, smooth).crop((5, 5, 175, 129))
                return ImageStat.Stat(delta).rms[0]

            yield int(i), detail(4, 0), detail(0, 4)


def measure(folder):
    values = list(samples(folder))
    if len(values) < 5:
        raise SystemExit("Need five matching views of the sheaf")
    frames, across, along = zip(*values)
    print(f"{folder.name} frames={frames[0]}..{frames[-1]} n={len(values)} "
          f"across={median(across):.2f} along={median(along):.2f}")
    return median(across), median(along)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("baseline", type=Path)
    parser.add_argument("current", type=Path)
    args = parser.parse_args()
    old, _ = measure(args.baseline)
    across, along = measure(args.current)
    if across < 1.25*old or across < 2*along:
        raise SystemExit("Inspect reed contrast and direction")
