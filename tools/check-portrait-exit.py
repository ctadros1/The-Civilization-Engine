"""Check portrait framing through the Willowstead exit with the 22 s recording."""
import argparse
from math import radians, tan
from pathlib import Path
import re


def check(folder):
    log = (folder / "M2Actions.log").read_text(encoding="utf-8", errors="replace")
    if "TCE_CLOSE_FACE_OK id=1365 " not in log:
        raise SystemExit("Expected a validated turn by resident 1365")
    views = {int(i): (float(d), float(f)) for i, d, f in re.findall(
        r"TCE_PORTRAIT_VIEW frame=(\d+) id=1365 distance_cm=([\d.]+) facing=[-\d.]+ fov=([\d.]+)", log)}
    frames = [int(i) for i in re.findall(r"TCE_DEMO_CAPTURE frame=(\d+) ", log)]
    if sorted(views) != frames or frames != list(range(len(frames))) or len(frames) < 60:
        raise SystemExit("Missing portrait views")
    steps = re.findall(r"TCE_PORTRAIT_CLEARANCE id=1365 capture=(\d+) .*?held=(\d) "
                       r"dt=([\d.]+) step_cm=([\d.]+)", log)
    if not steps or not any(held == "1" for _, held, _, _ in steps):
        raise SystemExit("No recorded hold at the door")
    for i, held, dt, travel in steps:
        if held == "1" and (float(dt) > .16 or float(travel) > 48.):
            raise SystemExit(f"Stale lens at {i}")
    start, end = min(int(s[0]) for s in steps)-1, max(int(s[0]) for s in steps)+1
    if start not in views or end not in views:
        raise SystemExit("Need the approach and release in frame")
    widths = []
    for i in range(start, end+1):
        distance, fov = views[i]
        if not 0 < fov < 180 or distance <= 0:
            raise SystemExit(f"Invalid lens at {i}")
        widths.append(2*distance*tan(radians(.5*fov)))
    # Horizontal span is a proxy. Check pitch and occlusion visually.
    change = max(widths)/min(widths)-1
    print(f"frames={start}..{end} span_cm={min(widths):.2f}..{max(widths):.2f} change={change:.2%}")
    if change > .10:
        raise SystemExit("Camera zooms during the crossing")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    check(parser.parse_args().folder)
