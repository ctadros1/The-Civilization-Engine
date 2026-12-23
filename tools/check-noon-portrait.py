"""Compare raw 1440p captures of the day 545 noon walk. Requires Pillow."""
import argparse
from pathlib import Path
import re
from statistics import median

from PIL import Image, ImageChops, ImageFilter, ImageStat


def measure(folder):
    for name in ("source-save-info.txt", "M2Actions.log"):
        if not (folder / name).is_file():
            raise SystemExit(f"Missing {name} in {folder}. Wait for the packaged run to finish.")
    save = (folder / "source-save-info.txt").read_text(encoding="utf-8", errors="replace")
    if not re.search(r"^snapshot\s+146c049798e23d6c91ea86c23db95776\s*$", save, re.M):
        raise SystemExit(f"{folder} needs the day 545 noon save")
    log = (folder / "M2Actions.log").read_text(encoding="utf-8", errors="replace")
    args = next((line.split() for line in log.splitlines() if "LogInit: Command Line:" in line), [])
    for flag in ("-TCEDemoPerson=100", "-TCECloseFace", "-TCEDemoSnapshot", "-TCEDemoRun",
                 "-TCEDemoRate=0.1", "-TCEDemoYaw=160", "-TCEDemoZoom=650", "-TCEDemoCaptureStart=5"):
        if flag not in args:
            raise SystemExit(f"{folder} needs {flag}")
    if "TCE_CLOSE_FACE_OK id=100 " not in log or "TCE_ROUTE_TURN id=100 " not in log:
        raise SystemExit(f"{folder} needs a live portrait through the bend")
    # Only the last straight stretch holds these patches within the face.
    samples = []
    crown = []
    for number, elapsed in re.findall(r"TCE_DEMO_CAPTURE frame=(\d+) elapsed=([\d.]+)", log):
        if not 10.05 <= float(elapsed) <= 10.9:
            continue
        with Image.open(folder / "frames" / f"frame{int(number):04}.jpg") as im:
            if im.size != (2560, 1440):
                raise SystemExit("Expected original 1440p captures")
            face = im.crop((860, 174, 1700, 1014)).convert("L")
            # Fixed patches on the sunlit and shaded sides of the part.
            # Report texture and changes in brightness over the same
            # frames. These are diagnostics, not a measure of realism.
            row = []
            for rect in ((405, 199, 505, 240), (355, 181, 451, 225)):
                patch = face.crop(rect)
                smooth = patch.filter(ImageFilter.GaussianBlur(1.5))
                row.extend((ImageStat.Stat(patch).mean[0],
                            ImageStat.Stat(ImageChops.difference(patch, smooth)).rms[0]))
            crown.append(row)
            shade = face.crop((324, 456, 394, 511))
            sun = face.crop((540, 332, 578, 376))
            eye = face.crop((432, 413, 500, 447))
            pore = face.crop((451, 331, 495, 375))
            detail = ImageChops.difference(pore, pore.filter(ImageFilter.GaussianBlur(1.5)))
            samples.append((ImageStat.Stat(shade).mean[0], ImageStat.Stat(sun).mean[0],
                            ImageStat.Stat(eye).stddev[0], ImageStat.Stat(detail).rms[0]))
    if len(samples) < 10:
        raise SystemExit(f"{folder} needs at least ten frames after the bend")
    print(f"{folder.name} {len(crown)} frames")
    for side, level, detail in zip(("sun", "shade"), (0, 2), (1, 3)):
        means = [row[level] for row in crown]
        step = max(abs(b - a) for a, b in zip(means, means[1:]))
        rough = median(row[detail] for row in crown)
        print(f"crown {side} median={median(means):.3f} detail_rms={rough:.3f} max_step={step:.3f}")
    return tuple(map(median, zip(*samples)))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("baseline", type=Path)
    parser.add_argument("current", type=Path)
    args = parser.parse_args()
    old, new = measure(args.baseline), measure(args.current)
    for name, a, b in zip(("cheek", "forehead", "eye contrast", "skin detail"), old, new):
        print(f"{name} {a:.3f} -> {b:.3f}")
    # These bounds apply only to the specified save, camera and pre-change build.
    # Require a visible gain in shade without flattening the lit side of the face.
    if not old[0] + 8 <= new[0] <= .60 * new[1]:
        raise SystemExit("Too little cheek lift or too little sun/shade separation")
    if not .92 * old[1] <= new[1] <= 1.08 * old[1]:
        raise SystemExit("Forehead exposure shifted")
    if any(not .75 * a <= b <= 1.35 * a for a, b in zip(old[2:], new[2:])):
        raise SystemExit("Check eye contrast and skin detail")


if __name__ == "__main__":
    main()
