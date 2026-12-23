"""Compare two matched, paused field 666 captures. Requires NumPy and ffmpeg."""

import argparse
from pathlib import Path
import re
import struct
import subprocess

import numpy as np


def measure(folder):
    log = (folder / "M2Crops.log").read_text(encoding="utf-8", errors="replace")
    image = folder / "M3Crops.png"
    with image.open("rb") as stream:
        header = stream.read(24)
    if header[:8] != b"\x89PNG\r\n\x1a\n" or struct.unpack(">II", header[16:]) != (2560, 1440):
        raise ValueError(f"{folder} needs the raw 1440p capture")
    # The sampling region is only clear of plot edges and UI at this camera.
    command = next(line for line in log.splitlines() if "LogInit: Command Line:" in line)
    required = ("-TCEDemoSnapshot", "-TCEDemoZoom=5300", "-TCEDemoCropStage=leafy")
    markers = ("TCE_DEMO_CROP_FOCUS id=666 stage=2 growth=0.625 ripe=0 work=1.000 "
               "field_rev=7682556838971371423 snapshot_rev=7682556838971371423",
               "TCE_DEMO_CROPS seedlings=0 leafy=10875 headed=0 stubble=0",
               "TCE_SOLAR_OK minute=360.000", "TCE_CROP_CONTACT_OK patches=10875")
    if (not all(flag in command.split() for flag in required)
            or re.search(r"-(ExecCmds|TCEDemoYaw|TCEDemoFocus|TCEAtmosphericLighting)", command, re.I)
            or not all(marker in log for marker in markers)):
        raise ValueError(f"{folder} needs the standard seed 7 day 1195 wide field replay")
    raw = subprocess.check_output([
        "ffmpeg", "-v", "error", "-i", str(image), "-vf",
        "crop=640:352:884:776,format=gray", "-f", "rawvideo", "-"
    ])
    y = np.frombuffer(raw, dtype=np.uint8).reshape(352, 640).astype(float)
    window = np.outer(np.hanning(352), np.hanning(640))
    power = abs(np.fft.rfft2((y - y.mean()) * window)) ** 2
    # Integrate the neighbourhood of the baseline diagonal peak so a
    # one-bin shift can't masquerade as an improvement.
    stripe = np.sqrt(2 * power[10:13, 13:16].sum()) / window.sum()
    contrast = y.reshape(11, 32, 20, 32).mean((1, 3)).std()
    # Track detail at 3–12 pixels independently of the broad lighting.
    u = np.fft.rfftfreq(y.shape[1])
    v = np.fft.fftfreq(y.shape[0])
    frequency = np.hypot(u[None, :], v[:, None])
    band = (frequency > 1 / 12) & (frequency < 1 / 3)
    weights = np.where(u == 0, 1, 2)
    fine = np.sqrt((power * weights)[band].sum() / (window**2).sum() / y.size)
    print(f"{folder.name} luma={y.mean():.2f} contrast={contrast:.2f} "
          f"stripe={stripe:.4f} fine={fine:.3f}")
    return y.mean(), contrast, stripe, fine


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("baseline", type=Path, help="pre-fix packaged evidence directory")
    parser.add_argument("candidate", type=Path, help="new packaged evidence directory")
    args = parser.parse_args()
    before = measure(args.baseline)
    after = measure(args.candidate)
    if before[2] < .5 or before[1] < 4:
        raise SystemExit("Expected visible stripes and broad canopy contrast in baseline")
    if not .80 < after[0] / before[0] < 1.20 or after[1] < .75 * before[1]:
        raise SystemExit("Exposure changed too far or canopy contrast was lost")
    if after[3] < .65 * before[3]:
        raise SystemExit("Lost fine detail across the stand")
    if after[2] > .5 * before[2]:
        raise SystemExit("Expected at least half the original diagonal RMS removed")


if __name__ == "__main__":
    main()
