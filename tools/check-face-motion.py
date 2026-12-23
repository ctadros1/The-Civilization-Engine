"""Verify facial motion history in a recorded Unreal Actions portrait."""
import argparse
from pathlib import Path
import re


def check(folder, activity):
    log = (folder / "M2Actions.log").read_text(encoding="utf-8", errors="replace")
    subject = re.search(r"TCE_CLOSE_FACE_OK id=(\d+) ", log)
    if not subject or "TCE_PORTRAITS_OK" not in log:
        raise SystemExit("Expected a validated close portrait")
    person = subject[1]
    events = re.findall(
        r"\[\s*(\d+)\]LogTemp: Display: TCE_FACE_MOTION frame=(\d+) id=(\d+) "
        r"lid=([\d.]+) previous=([\d.]+) jaw=([\d.]+) previous_jaw=([\d.]+)", log)
    frames = re.findall(r"TCE_DEMO_CAPTURE frame=(\d+) ", log)
    if len(frames) < 60 or [event[1] for event in events] != frames:
        raise SystemExit("Expected motion data for every captured frame")
    previous = None
    contiguous = rising = falling = 0
    values = []
    for expected, (tick, frame, owner, lid, last_lid, jaw, last_jaw) in enumerate(events):
        if owner != person or int(frame) != expected:
            raise SystemExit(f"Unexpected resident or capture number at {frame}")
        if not (folder / "frames" / f"frame{expected:04d}.jpg").is_file():
            raise SystemExit(f"Missing capture at {frame}")
        pose = (float(lid), float(jaw))
        old = (float(last_lid), float(last_jaw))
        if any(not 0 <= value <= 1 for value in pose + old):
            raise SystemExit(f"Expression out of range at {frame}")
        # Unreal's log frame counter wraps every thousand ticks.
        # Only consecutive render ticks share an observable prior sample.
        channel = 0 if activity == "blink" else 1
        if previous and (int(tick) - previous[0]) % 1000 == 1:
            contiguous += 1
            if previous[1] != old:
                raise SystemExit(f"Stale expression at {frame}: {old} after {previous[1]}")
            rising += pose[channel] - old[channel] > .001
            falling += old[channel] - pose[channel] > .001
        previous = (int(tick), pose)
        values.append(pose[channel])
    if activity == "bite" and f"TCE_MEAL id={person} " not in log:
        raise SystemExit("Expected the meal probe")
    if contiguous < 30 or not rising or not falling:
        raise SystemExit("Need successive ticks on both sides of the movement")
    limit = .1 if activity == "blink" else .45
    rests = [i for i, value in enumerate(values) if value < limit]
    if len(rests) < 2 or rests[-1] - rests[0] < 2:
        raise SystemExit("Missing resting poses around the action")
    peak = max(range(rests[0] + 1, rests[-1]), key=values.__getitem__)
    if values[peak] < .90:
        raise SystemExit("Missing a complete action between resting poses")
    print(f"{activity} resident={person} frames={len(events)} matched={contiguous} "
          f"rising={rising} falling={falling} peak={peak} value={values[peak]:.5f}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    parser.add_argument("activity", choices=("blink", "bite"))
    args = parser.parse_args()
    check(args.folder, args.activity)
