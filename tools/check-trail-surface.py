"""Compare the dry seed 2 tread, shoulders and off-path control in two packaged captures."""
import argparse
from pathlib import Path
import statistics
import struct
import subprocess


def sample(folder, wide=False):
    log = (folder / "M2Village.log").read_text(encoding="utf-8", errors="replace")
    command = next(line for line in log.splitlines() if "LogInit: Command Line:" in line)
    zoom = 1450 if wide else 600
    flags = {"-TCEDemoSnapshot", "-TCEDemoTrails", f"-TCEDemoZoom={zoom}", "-TCEDemoYaw=90"}
    markers = (
        "TCE_DEMO_TRAIL_FOCUS x_m=796.000 y_m=4720.000 wear=0.8172",
        "TCE_TRAILS_OK rev=1 segments=581 centres=72 missing=0 grass_overlap=0",
        "TCE_GROUND_WEATHER_OK soil=0.0452 precip_mm=0.000 mean_c=18.405",
        "TCE_SOLAR_OK minute=720.000",
        "TCE_DEMO_SCENE people=1363 buildings=389",
    )
    if not flags.issubset(command.split()) or not all(token in log for token in markers):
        raise ValueError(f"{folder} needs the frozen day 545 seed 2 noon trail replay")
    frame = folder / "M3Village.png"
    with frame.open("rb") as image:
        header = image.read(24)
    if header[:8] != b"\x89PNG\r\n\x1a\n" or struct.unpack(">II", header[16:]) != (2560, 1440):
        raise ValueError(f"{folder} needs the original 1440p PNG")
    raw = subprocess.check_output([
        "ffmpeg", "-v", "error", "-i", str(frame), "-pix_fmt", "gray", "-f", "rawvideo", "-"
    ])
    if len(raw) != 2560 * 1440:
        raise ValueError("expected one frame")
    if wide:
        # Three level strips across the dry clearing, clear of the HUD and trees.
        return {
            name: [sum(raw[i:i+12])/12 for y in range(top, top+60)
                   for i in range(y*2560+570, y*2560+1686, 12)]
            for name, top in (("centre", 698), ("far", 586), ("near", 830))
        }
    # The trail runs across this fixed view. Average 12 px squares to
    # separate broad soil variation from single-pixel grain or compression.
    regions = {}
    for name, top in (("centre", 682), ("near edge", 784), ("far edge", 596), ("ground", 986)):
        cells = []
        for y in range(top, top + 72, 12):
            for x in range(380, 1748, 12):
                cells.append(sum(sum(raw[j:j+12]) for j in range(y*2560+x, (y+12)*2560+x, 2560))/144)
        regions[name] = cells
    return regions


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("baseline", type=Path)
    parser.add_argument("candidate", type=Path)
    parser.add_argument("--wide", action="store_true",
                        help="check contrast against the wider approaches at zoom 1450")
    args = parser.parse_args()
    before, after = sample(args.baseline, args.wide), sample(args.candidate, args.wide)
    for name, old in before.items():
        new = after[name]
        change = statistics.mean(abs(a-b) for a, b in zip(old, new))
        print(f"{name} mean {statistics.mean(old):.2f} -> {statistics.mean(new):.2f} "
              f"sd {statistics.pstdev(old):.2f} -> {statistics.pstdev(new):.2f} "
              f"mean absolute change {change:.3f}")

    if args.wide:
        def contrast(regions):
            return statistics.mean(regions["centre"]) - statistics.mean(regions["far"] + regions["near"])

        old, new = contrast(before), contrast(after)
        print(f"tread contrast {old:.2f} -> {new:.2f} levels")
        if old <= 0 or new < old * .75:
            raise SystemExit("Broad wear obscures the dry trail or the reference lacks a clear tread.")


if __name__ == "__main__":
    main()
