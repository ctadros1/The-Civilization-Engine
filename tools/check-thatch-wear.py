"""Compare matching house 70 upkeep replays before and after the thatch change."""
import argparse
from pathlib import Path

import numpy as np
from PIL import Image


def sample(folder, phase):
    log = (folder / "M2Upkeep.log").read_text(encoding="utf-8", errors="replace")
    command = next(line.split() for line in log.splitlines() if "LogInit: Command Line:" in line)
    flags = {"-TCEDemoYaw=160", "-TCEDemoZoom=1150", "-TCEObserveBuilding=70",
             f"-TCEDemoImage=M3Upkeep-{phase}.png", "-TCEValidateBuildingBatches"}
    resumed = phase == "resumed"
    if resumed:
        flags.add("-TCEDemoUntil=1491060")
    minute, moisture = (1491060, "0.1552") if resumed else (1489680, "0.1541")
    component = [line for line in log.splitlines() if "TCE_COMPONENT id=70 group=50333440 " in line]
    expected = ("loss=0.000000 repaired=1491024 state=0 repair_group=0" if resumed else
                "loss=0.151746 repaired=437076 state=1 repair_group=50333440")
    markers = ("TCE_VIEW_EDGE pitch=-38.942 yaw=160.00 scale=1.0000 exposed=0 rays=64 focus_m=1754.7,824.3",
               "TCE_ROOF_FIT id=70 rafters=23", f"TCE_ROOF_WEATHER_OK fuel_moisture={moisture}",
               "TCE_BUILDING_REPAIR id=70 group=50333440 progress=0.337539 share=0.151746 "
               "loss_before=0.151746 loss_presented=0.100526")
    if (not flags.issubset(command) or not component or not component[-1].endswith(expected)
            or not all(marker in log for marker in markers)
            or not any("TCE_DEMO_ENVIRONMENT " in line and line.endswith(f"minute={minute}")
                       for line in log.splitlines())):
        raise ValueError(f"{folder} needs the {phase} house 70 replay")
    with Image.open(folder / f"M3Upkeep-{phase}.png") as image:
        if image.size != (2560, 1440):
            raise ValueError("Use the raw 1440p image")
        pixels = np.asarray(image.convert("RGB"), dtype=float)
    # Lit slope away from the crown and eave. Use bare ground to control exposure.
    return pixels[450:695, 1070:1370], pixels[540:740, 420:650]


def compare(baseline, candidate, phase):
    roof, soil = sample(baseline, phase)
    new, ground = sample(candidate, phase)
    drift = np.abs(soil - ground).mean()
    delta = np.abs(new - roof).mean()
    # Blue deficiency in straw decreases as the fibres turn grey.
    def warmth(p):
        return (p[..., 0] - p[..., 2]).mean()

    def detail(p):
        return np.abs(np.diff(p.mean(axis=2), axis=1)).mean()

    print(f"{phase} roof MAE {delta:.2f}, ground MAE {drift:.2f}, "
          f"red minus blue {warmth(roof):.2f} -> {warmth(new):.2f}, "
          f"horizontal detail {detail(roof):.2f} -> {detail(new):.2f}")
    if drift > 2 or (phase == "resumed" and delta > 2):
        raise SystemExit("Ground or restored roof changed")
    if phase == "during" and (warmth(new) > .90 * warmth(roof) or
                               detail(new) < .70 * detail(roof) or new.mean() < .72 * roof.mean()):
        raise SystemExit("Worn reeds need visible greying without losing fibre detail")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("old_during", "new_during", "old_resumed", "new_resumed"):
        parser.add_argument(name, type=Path)
    args = parser.parse_args()
    compare(args.old_during, args.new_during, "during")
    compare(args.old_resumed, args.new_resumed, "resumed")
