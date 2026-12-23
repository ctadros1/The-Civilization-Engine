"""Compare live seed 3, day 15 ground and a day 120 control. Requires Pillow."""
import argparse
from pathlib import Path
import re

from PIL import Image, ImageChops, ImageStat


def capture(folder, winter, current):
    log = (folder / "M2Actions.log").read_text(encoding="utf-8", errors="replace")
    command = next(line for line in log.splitlines() if "LogInit: Command Line:" in line)
    x, y, yaw, zoom = (578, 2172, 12, 1550) if winter else (580, 2194, 205, 3800)
    for flag in ("Snapshot", "Run", f"FocusX={x}", f"FocusY={y}", f"Yaw={yaw}", f"Zoom={zoom}"):
        if "-TCEDemo" + flag not in command.split():
            raise ValueError(f"{folder} needs the live camera with {flag}")
    state = ("fields=18 soil_triangles=564 crops=0 snow_line_cm=0.0" if winter else
             "fields=36 soil_triangles=1057 crops=4125 snow_line_cm=10000000000.0")
    if "TCE_DEMO_ENVIRONMENT " + state not in log:
        raise ValueError(f"{folder} is not the matching river settlement")
    if current:
        snow = re.search(r"TCE_SNOW_SURFACE_OK line_cm=([\d.]+) valley_mm=([\d.]+) field_triangles=(\d+)", log)
        if not snow or "TCE_SNOW_SURFACE_FAILED" in log:
            raise ValueError(f"{folder} missing terrain or field snow inputs")
        line, water, triangles = map(float, snow.groups())
        if (winter and (line != 0 or water < 5 or triangles != 564)) or (
                not winter and (line != 1e10 or water != 0 or triangles != 1057)):
            raise ValueError(f"{folder} unexpected snow inputs")
    with Image.open(folder / "M3Actions.png") as image:
        if image.size != (2560, 1440):
            raise ValueError("Use raw 1440p captures")
        # Open snow below the builders and above the gravel bank. Exclude UI and GPU counter in summer.
        return image.crop((780, 920, 1220, 1100) if winter else (225, 242, 1785, 1272)).convert("L")


def relief(patch):
    # Measure changes over a short span to reject broad illumination gradients.
    edge = ImageChops.difference(patch.crop((0, 0, patch.width-12, patch.height)),
                                 patch.crop((12, 0, patch.width, patch.height)))
    return ImageStat.Stat(patch).mean[0], ImageStat.Stat(edge).rms[0]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("snow_before", "snow_after", "summer_before", "summer_after"):
        parser.add_argument(name, type=Path)
    args = parser.parse_args()
    before = relief(capture(args.snow_before, True, False))
    after = relief(capture(args.snow_after, True, True))
    difference = ImageChops.difference(capture(args.summer_before, False, False),
                                       capture(args.summer_after, False, True))
    error = ImageStat.Stat(difference).mean[0]
    print(f"snow mean/12px RMS {before} -> {after}, summer mean absolute difference {error:.3f}")
    if not .80 < after[0]/before[0] < 1.10 or after[1] < before[1]*1.5:
        raise SystemExit("Expected more surface relief while preserving bright snow")
    if error > 3:
        raise SystemExit("Inspect summer for a change beyond the moving actors and foliage")


if __name__ == "__main__":
    main()
