"""Check fine contrast in the Willowstead turn. Requires Pillow and original captures."""
import argparse
from pathlib import Path
import re
from statistics import median

from PIL import Image, ImageChops, ImageFilter, ImageStat


# Fixed on the left cheek, visible eye and mouth before 1365 turns.
PATCHES = {
    "cheek": (1230, 633, 1308, 695),
    "eye": (1282, 585, 1332, 616),
    "lip": (1340, 725, 1407, 749),
}


def check_view(log, folder):
    """Use per-frame framing when available. Legacy recordings only logged the end."""
    if not re.search(r"TCE_CLOSE_FACE_OK id=1365 .*facing=0\.914 ", log):
        raise SystemExit(f"{folder} lacks the final portrait check")
    if "TCE_PORTRAIT_VIEW" not in log:
        if not re.search(r"TCE_CLOSE_FACE_OK id=1365 .*distance_cm=128\.02 .*facing=0\.914 ", log):
            raise SystemExit(f"{folder} has a different view")
        return
    # This resident carries a load at the end of the current recording.
    # Check that view separately from the initial 28 degree orbit.
    if not re.search(r"TCE_CLOSE_FACE_OK id=1365 slot=\d+ distance_cm=165\.33 "
                     r"height_cm=138\.78 facing=0\.914 avoid=0\.0 covers=0\b", log):
        raise SystemExit(f"{folder} needs the final carrying view")
    for index in range(4):
        rows = re.findall(rf"TCE_PORTRAIT_VIEW frame={index} ([^\r\n]*)", log)
        if len(rows) != 1 or rows[0].strip() != (
                "id=1365 distance_cm=128.02 facing=0.883 fov=43.00 avoid=0.0"):
            raise SystemExit(f"{folder} needs the unobstructed opening view at frame {index}")


def measure(folder, current):
    snapshot = (folder / "source-save-info.txt").read_text(encoding="utf-8", errors="replace")
    if not re.search(r"^snapshot\s+bfd6aafe90042e6dc0b993eff8aa980c\s*$", snapshot, re.M):
        raise SystemExit(f"{folder} needs the minimum-long485 save")
    log = (folder / "M2Actions.log").read_text(encoding="utf-8", errors="replace")
    flags = next((line.split() for line in log.splitlines() if "LogInit: Command Line:" in line), ())
    for flag in ("-TCECloseFace", "-TCEDemoPerson=1365", "-TCEDemoRate=0.125",
                 "-TCEDemoSnapshot", "-TCEDemoRun", "-TCEDemoCaptureStart=13", "-TCEDemoZoom=650"):
        if flag not in flags:
            raise SystemExit(f"{folder} needs {flag}")
    check_view(log, folder)
    if current and "TCE_SKIN_PROFILE detailed=128 shared=1" not in log:
        raise SystemExit(f"{folder} lacks the shared skin profile")
    values = {name: [] for name in PATCHES}
    for i in range(4):
        capture = re.search(rf"TCE_DEMO_CAPTURE frame={i} elapsed=([\d.]+) kernel_minute=783722\.000 ", log)
        if not capture or not 13 <= float(capture[1]) < 13.35:
            raise SystemExit(f"{folder} frame {i} outside the matched opening")
        with Image.open(folder / "frames" / f"frame{i:04}.jpg") as image:
            if image.size != (2560, 1440):
                raise SystemExit("Use uncropped 1440p frames")
            for name, box in PATCHES.items():
                patch = image.crop(box).convert("L")
                smooth = patch.filter(ImageFilter.GaussianBlur(1.5))
                values[name].append(ImageStat.Stat(ImageChops.difference(patch, smooth)).rms[0])
    return {name: median(samples) for name, samples in values.items()}


def shadow(folder):
    # measure() already checked this camera, opening pose and time.
    gaps = []
    for i in range(4):
        with Image.open(folder / "frames" / f"frame{i:04}.jpg") as image:
            patch = image.crop((1122, 616, 1162, 672)).convert("L")
            rows = []
            for y in range(patch.height):
                row = [patch.getpixel((x, y)) for x in range(patch.width)]
                rows.append(sum(row[-10:])/10 - min(row))
            gaps.append(median(rows))
    return median(gaps)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("baseline", type=Path)
    parser.add_argument("current", type=Path)
    parser.add_argument("--check-ear", action="store_true",
                        help="Compare with the pre-join mesh at the 13 s opening")
    args = parser.parse_args()
    before = measure(args.baseline, False)
    after = measure(args.current, True)
    if args.check_ear:
        old, new = shadow(args.baseline), shadow(args.current)
        print(f"ear to cheek shadow {old:.2f} -> {new:.2f}")
        if not 40 < old < 60 or not 10 < new < .8*old:
            raise SystemExit("Inspect ear attachment and lighting")
    for name in PATCHES:
        print(f"{name} median high-pass RMS {before[name]:.3f} -> {after[name]:.3f}")
    # Catch broad smoothing or excessive high-frequency noise. These limits
    # apply to this camera only. Inspect motion and skin colour separately.
    for name, minimum in (("cheek", .50), ("eye", .85), ("lip", .80)):
        if not minimum * before[name] <= after[name] <= 1.65 * before[name] or before[name] < .5:
            raise SystemExit(f"Inspect fine contrast at the {name}")


if __name__ == "__main__":
    main()
