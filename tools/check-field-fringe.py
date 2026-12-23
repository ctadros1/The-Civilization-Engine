"""Compare standing crop edges in two frozen 1440p views of seed 7 field 666."""
import argparse
from pathlib import Path
from statistics import mean
from PIL import Image

# Left edge of the central field, in the 1060 x 596 review view.
# Averaging across the middle of the side avoids corners and the HUD.
VIEWS = {
    5300: ((264, 300), (525, 575), 43700, range(-4, 4)),
    18000: ((454, 293), (533, 352), 103317, range(-4, -1)),
}


def sample(folder):
    log = (folder / "M2Crops.log").read_text(encoding="utf-8", errors="replace")
    command = next(line.split() for line in log.splitlines() if "LogInit: Command Line:" in line)
    zoom = next((z for z in VIEWS if f"-TCEDemoZoom={z}" in command), None)
    if zoom is None:
        raise ValueError("Use zoom 5300 or 18000")
    (x, y), (u, v), area, border = VIEWS[zoom]
    flags = {"-TCEDemoSnapshot", "-TCEDemoFields", "-TCEDemoCropStage=leafy"}
    markers = ("TCE_DEMO_CROP_FOCUS id=666 stage=2 growth=0.625 ripe=0",
               "field_rev=7682556838971371423 snapshot_rev=7682556838971371423",
               "TCE_VIEW_EDGE pitch=-38.942 yaw=0.00 scale=1.0000 exposed=0 rays=64 focus_m=6660.0,3164.0",
               "TCE_SOLAR_OK minute=360.000", "TCE_CROP_CONTACT_OK patches=10875",
               "TCE_DEMO_CROPS seedlings=0 leafy=10875 headed=0 stubble=0",
               f"area_m2={area}.000 expected_m2={area}.000", "TCE_FIELD_CONTACT_OK")
    if not flags.issubset(command) or "-TCEDemoRun" in command or not all(m in log for m in markers):
        raise ValueError(f"{folder} needs the frozen seed 7 crop view")
    with Image.open(folder / "M3Crops.png") as frame:
        if frame.size != (2560, 1440):
            raise ValueError("Use raw 1440p captures")
        pixels = frame.convert("RGB").resize((1060, 596))

    def green(offsets):
        values = []
        for t in range(20, 80):
            for d in offsets:
                point = round(x+(u-x)*t/100+d), round(y+(v-y)*t/100-d)
                red, g, _ = pixels.getpixel(point)
                values.append(g-red)
        return mean(values)

    return zoom, green(border), green(range(12, 26)), green(range(-13, -8))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("baseline", type=Path)
    parser.add_argument("candidate", type=Path)
    args = parser.parse_args()
    zoom, rim, centre, outside = sample(args.baseline)
    view, edge, interior, verge = sample(args.candidate)
    if view != zoom:
        raise ValueError("Use the same zoom for both runs")
    print(f"zoom {zoom}, green minus red at edge {rim:.2f} -> {edge:.2f}, "
          f"inside {centre:.2f} -> {interior:.2f}, outside {outside:.2f} -> {verge:.2f}")
    if rim-edge < 3 or interior < .70*centre or abs(verge-outside) > 2:
        raise SystemExit("Expected a thinner edge with intact green interior and stable exterior")


if __name__ == "__main__":
    main()
