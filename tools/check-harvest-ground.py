"""Compare field 82 in matched 1440p harvest captures. Needs NumPy and ffmpeg."""

import argparse
from pathlib import Path
import re
import struct
import subprocess

import numpy as np


def capture(folder, dusk=False):
    log = (folder / "M2Crops.log").read_text(encoding="utf-8", errors="replace")
    command = next(line for line in log.splitlines() if "LogInit: Command Line:" in line)
    markers = (
        "TCE_DEMO_CROP_FOCUS id=82 stage=2 growth=1.000 ripe=1 work=0.336 "
        "field_rev=9929913739772119221 snapshot_rev=9929913739772119221",
        "TCE_DEMO_CROPS seedlings=0 leafy=0 headed=625 stubble=625",
        "TCE_SOLAR_OK minute=803.000",
        "TCE_CROP_CONTACT_OK patches=1250",
    )
    flags = ("-TCEDemoSnapshot", "-TCEDemoZoom=1800", "-TCEDemoCropStage=stubble")
    if dusk:
        # A live replay varies slightly in time. Require the same field
        # revision, cut count and camera before comparing the bright tips.
        flags = ("-TCEDemoSnapshot", "-TCEDemoZoom=1800", "-TCEHarvest", "-TCEDemoRun", "-TCEDemoRate=10")
        markers = (markers[0], markers[3],
                   "TCE_DEMO_CROPS seedlings=0 leafy=0 headed=550 stubble=700",
                   "TCE_HARVEST field=82 rev=3339861585277051699 minute=294880.0",
                   "TCE_VIEW_EDGE pitch=-38.942 yaw=0.00 scale=1.0000 exposed=0 rays=64 focus_m=3419.0,1788.0")
        solar = re.search(r"TCE_SOLAR_OK minute=([\d.]+)", log)
        if not solar or abs(float(solar[1]) - 1139.5) > 1.5:
            raise ValueError("Use the 18:59 harvest replay")
    if (not all(flag in command.split() for flag in flags)
            or (not dusk and "-tcedemorun" in command.lower())
            or re.search(r"-(ExecCmds|TCEDemoYaw|TCEDemoFocus|TCEAtmosphericLighting)", command, re.I)
            or not all(marker in log for marker in markers)):
        raise ValueError(f"{folder} needs the matching seed 12 field 82 replay")
    image = folder / "M3Crops.png"
    with image.open("rb") as stream:
        header = stream.read(24)
    if header[:8] != b"\x89PNG\r\n\x1a\n" or struct.unpack(">II", header[16:]) != (2560, 1440):
        raise ValueError(f"{folder} needs the original 1440p capture")
    raw = subprocess.check_output([
        "ffmpeg", "-v", "error", "-i", str(image), "-pix_fmt", "gray", "-f", "rawvideo", "-"
    ])
    y = np.frombuffer(raw, dtype=np.uint8).reshape(1440, 2560).astype(float)
    if dusk:
        return y[900:1140, 875:1515], y[240:370, 715:935]
    # Two interior windows clear of the cut edge, farmer and UI.
    return y[800:990, 1080:1500], y[295:445, 480:740]


def measure(window):
    return np.mean(window), np.mean(np.abs(np.diff(window, axis=1)))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("baseline", type=Path)
    parser.add_argument("candidate", type=Path)
    parser.add_argument("--dusk", action="store_true", help="check the live 10x harvest at sunset")
    args = parser.parse_args()
    old, new = capture(args.baseline, args.dusk), capture(args.candidate, args.dusk)
    for name, views in (("baseline", old), ("candidate", new)):
        for region, view in zip(("cut", "standing"), views):
            mean, detail = measure(view)
            print(f"{name} {region} luma={mean:.2f} horizontal_difference={detail:.3f}")
    for region, a, b in zip(("cut", "standing"), old, new):
        print(f"{region} mean absolute change={np.mean(np.abs(a - b)):.3f}")

    if args.dusk:
        a, b = (np.mean(cut > 90) for cut in (old[0], new[0]))
        print(f"cut pixels above 90 luma {100*a:.3f}% -> {100*b:.3f}%")
        if a < .01 or b > .65*a or abs(old[1].mean()-new[1].mean()) > 4:
            raise SystemExit("Expected fewer bright cut ends and similar light on uncut ears")
        if new[0].mean() < .8*old[0].mean() or measure(new[0])[1] < 1:
            raise SystemExit("Lost the stubble texture or darkened the whole ground")


if __name__ == "__main__":
    main()
