"""Verify the paired river views from the M3 replay. Requires Pillow."""
import argparse
from pathlib import Path
import re

from PIL import Image, ImageChops, ImageStat


def read(folder, updated):
    log = (folder / "M2Actions.log").read_text(encoding="utf-8", errors="replace")
    command = next(line for line in log.splitlines() if "LogInit: Command Line:" in line)
    for flag in ("Snapshot", "Run", "FocusX=580", "FocusY=2194", "Yaw=205", "Zoom=3800"):
        if "-TCEDemo" + flag not in command.split():
            raise ValueError(f"{folder} needs the live camera with {flag}")
    match = re.search(r"TCE_CHANNEL_CONTACT_OK sections=(\d+) hidden=(\d+) source_hidden=(\d+) "
                      r"shallow=\d+ max_error_cm=([\d.]+) stage_m=([\d.]+)\.\.([\d.]+)", log)
    if not match or "TCE_CHANNEL_CONTACT_FAILED" in log:
        raise ValueError(f"{folder} needs the centreline probe")
    count, hidden, source, error, low, high = map(float, match.groups())
    if not (count == 141 and low == high and low in (.1355, .2566) and source == 2):
        raise ValueError("Use the seed 3 March or June river replay")
    if updated and (hidden or error >= .01):
        raise ValueError("Water must retain the reported stage at every sampled centre")
    if not updated and (hidden != source or error < 35):
        raise ValueError("Expected the original contact fault in the baseline")
    with Image.open(folder / "M3Actions.png") as image:
        if image.size != (2560, 1440):
            raise ValueError("Use raw 1440p captures")
        return low, image.convert("L")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("baseline", "updated", "repeat"):
        parser.add_argument(name, type=Path)
    args = parser.parse_args()
    a, before = read(args.baseline, False)
    b, after = read(args.updated, True)
    c, repeat = read(args.repeat, True)
    if a != b or b != c:
        raise ValueError("All captures must use the same day")
    change = ImageChops.difference(before, after)
    river = ImageStat.Stat(change.crop((225, 242, 1785, 570))).mean[0]
    village = ImageStat.Stat(change.crop((225, 570, 1785, 1272))).mean[0]
    replay = ImageChops.difference(after, repeat)
    whole = ImageStat.Stat(replay.crop((225, 242, 1785, 1272))).mean[0]
    print(f"stage {a} m, mean absolute differences: river {river:.3f}, village {village:.3f}, repeat {whole:.3f}")
    if river < 3 or village > 3 or whole > 3:
        raise SystemExit("Inspect the river change, unaffected settlement and full replay")


if __name__ == "__main__":
    main()
