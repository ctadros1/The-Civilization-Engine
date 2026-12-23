"""Check the sunlit eyelid during resident 100's bend on the noon route."""
import argparse
from pathlib import Path
import re
from statistics import median

from PIL import Image, ImageChops, ImageStat


def patches(folder, peak):
    log = (folder / "M2Actions.log").read_text(encoding="utf-8", errors="replace")
    save = (folder / "source-save-info.txt").read_text(encoding="utf-8", errors="replace")
    if not re.search(r"^snapshot\s+146c049798e23d6c91ea86c23db95776\s*$", save, re.M):
        raise SystemExit("Expected the day 545 noon walk")
    rows = []
    for frame in (peak - 3, peak):
        view = f"TCE_PORTRAIT_VIEW frame={frame} id=100 distance_cm=151.00 facing=0.914 fov=43.00 avoid=0.0"
        capture = re.search(rf"TCE_DEMO_CAPTURE frame={frame} elapsed=([\d.]+) kernel_minute=870481\.000 ", log)
        if view not in log or not capture or not 8.0 < float(capture[1]) < 8.7:
            raise SystemExit(f"Different framing or moment at {folder.name}/{frame}")
        with Image.open(folder / "frames" / f"frame{frame:04d}.jpg") as image:
            if image.size != (2560, 1440):
                raise SystemExit("Use original 1440p images")
            grey = image.convert("L")
            eye = ImageStat.Stat(grey.crop((1418, 593, 1441, 609)))
            cheek = ImageStat.Stat(grey.crop((1418, 619, 1441, 631)))
            rows.append((eye.mean[0], eye.stddev[0], cheek.mean[0]))
    return rows


def open_surface(folder, log, poses, baseline_contrast):
    """Sample the upper reflection, pupil and adjacent skin before the blink."""
    rows = []
    for frame, elapsed in re.findall(
            r"TCE_DEMO_CAPTURE frame=(\d+) elapsed=([\d.]+) kernel_minute=870481\.000 ", log):
        if not 8.02 < float(elapsed) < 8.30 or poses.get(int(frame), 1.) >= .01:
            continue
        view = f"TCE_PORTRAIT_VIEW frame={frame} id=100 distance_cm=151.00 facing=0.914 fov=43.00 avoid=0.0"
        if view not in log:
            raise SystemExit("Different framing during the open eye check")
        with Image.open(folder / "frames" / f"frame{int(frame):04d}.jpg") as image:
            if image.size != (2560, 1440):
                raise SystemExit("Use original 1440p images")
            grey = image.convert("L")
            eye = ImageStat.Stat(grey.crop((1250, 592, 1329, 612)))
            band, pupil, cheek = (ImageStat.Stat(grey.crop(rect)).mean[0] for rect in (
                (1292, 596, 1311, 601), (1294, 604, 1306, 609), (1260, 622, 1300, 636)))
            far = ImageStat.Stat(grey.crop((1418, 593, 1441, 609)))
            rows.append((eye.stddev[0], band, pupil, cheek, far.stddev[0]))
    if len(rows) < 3:
        raise SystemExit("Need at least three steady open frames before closure")
    contrast, band, pupil, cheek, far = map(median, zip(*rows))
    print(f"open frames={len(rows)} contrast={contrast:.2f} upper={band:.2f} "
          f"pupil={pupil:.2f} cheek={cheek:.2f} far contrast={far:.2f}")
    if not .8 * baseline_contrast <= far <= 1.3 * baseline_contrast:
        raise SystemExit("Inspect the far eye across the open frames")
    # A broad sky stripe used to be nearly as bright as the lit cheek.
    # Retain the smaller reflection and a readable dark pupil.
    if not 55 <= cheek <= 68 or contrast < 14 or not pupil + 20 <= band <= .90 * cheek:
        raise SystemExit("Inspect open eye reflection, pupil and exposure")


def shadow_fold(folder, peak):
    """Measure the lit strip within the shadowed socket at full closure."""
    with Image.open(folder / "frames" / f"frame{peak:04d}.jpg") as image:
        grey = image.convert("L")

        def level(y):
            return ImageStat.Stat(grey.crop((1290, y, 1310, y + 4))).mean[0]

        lid, brow, cheek = level(596), level(588), level(620)
        return lid, brow, cheek


def reopening(folder, log, peak, poses):
    """Compare the two open poses only while the camera faces the same way."""
    first = next((i for i in range(peak + 1, peak + 6) if poses.get(i, 1.) < .01), None)
    if not first or poses[peak - 3] >= .01:
        raise SystemExit("Missing open poses around closure")
    view = f"TCE_PORTRAIT_VIEW frame={first} id=100 distance_cm=151.00 facing=0.914 fov=43.00 avoid=0.0"
    if view not in log or not re.search(rf"TCE_DEMO_CAPTURE frame={first} .* kernel_minute=870481\.000 ", log):
        raise SystemExit("The turn overlaps reopening. Repeat the walk for matching framing.")

    def read(frame):
        with Image.open(folder / "frames" / f"frame{frame:04d}.jpg") as image:
            if image.size != (2560, 1440):
                raise SystemExit("Use original 1440p images")
            return image.convert("L")

    before, after = read(peak - 3), read(first)
    for name, x, width, height, limit in (("near", 1245, 54, 25, 3.8), ("far", 1415, 33, 24, 8.8)):
        y = 603 - height // 2
        ref = before.crop((x, y, x + width, y + height))

        # Allow a small whole-pixel translation during the step.
        def error(u, v):
            patch = after.crop((x + u, y + v, x + u + width, y + v + height))
            return ImageStat.Stat(ImageChops.difference(ref, patch)).mean[0]

        delta = min(error(u, v) for u in range(-3, 4) for v in range(-2, 3))
        print(f"{name} eye frame={first} mean absolute difference={delta:.2f}")
        if delta > limit:
            raise SystemExit(f"Inspect residuals in the {name} eye after reopening")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("baseline", type=Path, help="pre210-pass, visually verified closure at frame 70")
    parser.add_argument("current", type=Path)
    parser.add_argument("--shadow", action="store_true",
                        help="Also check the brow shadow on the nearer closed lid")
    parser.add_argument("--reopening", action="store_true", help="Require a steady view through reopening")
    parser.add_argument("--open", action="store_true", help="Check sky reflection and pupil before closure")
    args = parser.parse_args()
    log = (args.current / "M2Actions.log").read_text(encoding="utf-8", errors="replace")
    poses = dict((int(i), float(lid)) for i, lid in re.findall(
        r"TCE_FACE_MOTION frame=(\d+) id=100 lid=([\d.]+)", log))
    peaks = [i for i, lid in poses.items() if lid >= .98 and poses.get(i-3, 1.) < .05
             and poses.get(i+4, 1.) < .05]
    if len(peaks) != 1:
        raise SystemExit("Expected an isolated full blink between open eyes")
    old, shut = patches(args.baseline, 70)
    new, lid = patches(args.current, peaks[0])
    print(f"frame={peaks[0]} open={new[0]:.2f} closed={lid[0]:.2f} cheek={lid[2]:.2f} "
          f"closed contrast={shut[1]:.2f} -> {lid[1]:.2f}")
    if args.open:
        open_surface(args.current, log, poses, old[1])
    if args.reopening:
        reopening(args.current, log, peaks[0], poses)
    if args.shadow:
        fold, brow, cheek = shadow_fold(args.current, peaks[0])
        print(f"near lid={fold:.2f} brow={brow:.2f} cheek={cheek:.2f}")
        if not brow + 6 < fold <= cheek + 2:
            raise SystemExit("Inspect the near lid in shadow")
    # Require local contrast in the open eye and a smaller step
    # to the cheek at closure. Reject a global exposure change.
    if not .8*old[1] <= new[1] <= 1.3*old[1] or abs(old[0]-new[0]) > 10:
        raise SystemExit("Inspect the exposed eye")
    if abs(lid[2]-new[2]) > 5 or abs(shut[2]-lid[2]) > 20:
        raise SystemExit("Inspect cheek lighting")
    if abs(lid[2]-lid[0]) > .70*abs(shut[2]-shut[0]) or lid[1] >= shut[1]:
        raise SystemExit("Inspect dark traces at closure")


if __name__ == "__main__":
    main()
