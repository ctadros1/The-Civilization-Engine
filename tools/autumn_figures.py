# Diagnostic (scratch, never merged): sums the figures of run.sh's rule (PROJECT_PLAN section 9 at 0f5163c2).
# python3 -I autumn_figures.py FOLDER, the folder holding what the programs printed.
import os, re, sys

O = sys.argv[1]
WORLDS = ["seed2-band050", "seed2-band125", "seed3-band050", "seed3-band125"]
VALLEY = {"mild valley": WORLDS[:2], "cold valley": WORLDS[2:]}
SIDES = "ABCD"
AUTUMN = [(1, m) for m in (8, 9, 10, 11)]
WINTER = [(1, m) for m in range(8, 13)] + [(2, m) for m in range(1, 5)]
WHOLE = [(1, m) for m in range(3, 13)] + [(2, m) for m in range(1, 6)]
OPEN = ("wanted and free, nothing begun", "wanted and free, ground it holds comes first", "begun")
# What commit 1 alone prints in arc.
NEW = ("  ground broken and left unsown as the sowing window closed: ", "  deaths of hunger by month: ")
F = r"(-?\d+(?:\.\d+)?)"
EPS = 1e-9


def text(kind, w, s):
    try:
        return open(f"{O}/{kind}-{w}-{s}.txt", errors="replace").read()
    except OSError:
        return ""


def ended(t):
    return bool(t) and not re.search(r"(?m)^(NOT FINISHED|the world stopped|no world:|thread .*panicked)", t)


def nums(pattern, t):
    q = re.search(r"(?m)" + pattern, t)
    return [float(x) for x in q.groups()] if q else None


def months(t):
    """The ledger's months. A line that is not there is not in the month, never nought."""
    out = {}
    for part in re.split(r"(?m)^(?=== )", t)[1:]:
        q = re.match(r"== year (\d+), month (\d+)(?: \(cut short\))?: as it opened", part)
        if not q:
            continue
        m = out[int(q[1]), int(q[2])] = {}
        days = nums(rf"^   (\d+) days, \d+ of them too wet.*?; {F} people in", part)
        sleep = nums(rf"^   HOURS a head, people's own with their walks: (?:.*?, )?sleep {F} \(", part)
        if days and sleep:
            m["person-days"] = days[0] * days[1]
            m["sleep"] = sleep[0] * days[1]
        for key, line in (("hands", rf"^   HANDS capable adults a head {F}: {F} days of one over {F} person-days$"),
                          ("water", rf"^   WATER fetched {F} l over {F} person-days, {F} a head a day$"),
                          ("fuel", rf"^   STORE as it closed, {F} people: fuel {F} kg of firewood by heat, {F} a head")):
            if (q := nums(line, part)):
                m[key] = q
        # The ground as the month closed: the one held line of its section (the window's close has its own).
        body = re.split(r"(?m)^\*\* ", part)[0]
        if (q := nums(rf"^   held, broken +{F} ha", body)):
            m["broken"] = q[0]
        fields = {}
        for q in re.finditer(rf"(?m)^   FIELDS on \d+ days, (.+?): \d+ household-days, {F} person-days, {F} capable, "
                             rf"planned {F} h, worked {F} h, preparing {F} h;", part):
            fields[q[1]] = [float(q[2]), float(q[3]), float(q[4]), float(q[5])]
        # The line of all is written last of them, and on every month, so without it some may be missing.
        if "all" in fields:
            m["fields"] = fields
    return out


def years(t):
    """arc's years 1 and 2, by what is told as their windows close and on their 1 November."""
    out = {}
    for part in re.split(r"(?m)^(?=year \d+ \()", t)[1:]:
        y = out[int(re.match(r"year (\d+)", part)[1])] = {}
        if (q := nums(rf"^  as the sowing window closed: (\d+) people, {F} ha sown, {F} with each piece of ground once "
                      rf"\(.*?\), {F} prepared and lapsed", part)) and q[0] > 0:
            y["people"], y["sown"], y["once"], y["lapsed"] = q
        if (q := nums(rf"^{NEW[0]}{F} ha \({F} a head\)$", part)):
            y["unsown"] = q[0]
        if (q := nums(r"^  households without a roof on 1 November: (\d+) of (\d+)$", part)) and q[1] > 0:
            y["roofed"] = 100 * (1 - q[0] / q[1])
        if (q := re.search(rf"(?m)^{NEW[1]}(.*)$", part)):
            y["hunger"] = q[1]
    return out


CHECKS = ("the world is untouched", "the hours heard at fields are the engine's", "hours balance",
          "states add to every household-day", "the gates one by one say what the engine's wants_new_field says")


def whole(w, s):
    """A ledger that ended and made every one of its checks; any other is as good as not printed."""
    t = text("ledger", w, s)
    return ended(t) and t.rstrip().endswith("finished") and all(re.search(rf"(?m)^CHECK {c}: (PASS|FAIL)", t) for c in CHECKS)


L = {(w, s): months(text("ledger", w, s)) if whole(w, s) else {} for w in WORLDS for s in SIDES}
for (w, s), m in L.items():
    if not m:
        print(f"NOT READ: the ledger of {w}, side {s}, was not printed whole with its checks")
Y = {(w, s): years(text("arc", w, s)) for w in WORLDS for s in SIDES}


def ratio(key, a, b, when, scale=1.0):
    """Sums over the months `when` before they are divided; None if any month lacks its line."""
    def f(w, s):
        got = [L[w, s].get(m, {}).get(key) for m in when]
        if any(g is None for g in got):
            return None
        under = sum(g[b] for g in got)
        return scale * sum(g[a] for g in got) / under if under > 0 else None
    return f


def fields(names):
    def f(w, s):
        got = [L[w, s].get(m, {}).get("fields") for m in AUTUMN]
        if any(g is None for g in got):
            return None
        rows = [g[n] for g in got for n in names if n in g]
        people = sum(r[0] for r in rows)
        return sum(r[3] for r in rows) / people if people > 0 else None
    return f


def share_open(w, s):
    got = [L[w, s].get(m, {}).get("fields") for m in AUTUMN]
    if any(g is None for g in got):
        return None
    people = sum(g["all"][0] for g in got)
    return 100 * sum(g[n][0] for g in got for n in OPEN if n in g) / people if people > 0 else None


def sleep(when):
    def f(w, s):
        got = [L[w, s].get(m, {}) for m in when]
        if any("sleep" not in g for g in got):
            return None
        return sum(g["sleep"] for g in got) / sum(g["person-days"] for g in got)
    return f


def broken(w, s):
    m = L[w, s].get((1, 11), {})
    return m["broken"] / m["fuel"][0] if "broken" in m and "fuel" in m and m["fuel"][0] > 0 else None


def wood(w, s):
    got = [L[w, s].get(m, {}).get("fuel") for m in WINTER]
    if any(g is None or g[0] <= 0 for g in got):
        return None
    return sum(g[1] / g[0] for g in got) / len(got)


def closed(key, year, head=True):
    def f(w, s):
        y = Y[w, s].get(year, {})
        if key not in y or (head and "people" not in y):
            return None
        return y[key] / y["people"] if head else y[key]
    return f


def mean(got):
    return None if not got or None in got else sum(got) / len(got)


PLACES = [(w, [w]) for w in WORLDS] + list(VALLEY.items()) + [("mean of the four", WORLDS)]


def table(name, f, told):
    """`f` of every world and side: each world, the two valleys and the mean, of which one gap makes a gap."""
    T = {(p, s): mean([f(w, s) for w in ws]) for p, ws in PLACES for s in SIDES}
    show = lambda x, sign="": "NOT PRINTED" if x is None else format(x, sign + told)
    print(f"\n{name}\n  {'':<18}" + "".join(f"{s:>13}" for s in SIDES) + "".join(f"{d:>13}" for d in ("B-A", "C-A", "D-A", "D-B")))
    for p, _ in PLACES:
        pairs = [diff(T, p, a, b) for a, b in ("BA", "CA", "DA", "DB")]
        print(f"  {p:<18}" + "".join(f"{show(T[p, s]):>13}" for s in SIDES) + "".join(f"{show(x, '+'):>13}" for x in pairs))
    return T


def diff(T, p, a, b):
    return None if None in (T[p, a], T[p, b]) else T[p, a] - T[p, b]


FOUR = "mean of the four"
LAST = {}
stop = []  # why nothing below may be read


def final(n, words, why=""):
    if stop and n not in (0, 5):
        words = f"NOT READ ({'; '.join(stop)}); it would have been: {words}"
    LAST[n] = f"RULE {n}: {words}" + (f" ({why})" if why else "")


print("\n=== RULE 0, VALIDITY")
hands = table("Capable adults a head, all months", ratio("hands", 1, 2, WHOLE), ".3f")
h = hands[FOUR, "A"]
lived = lambda t: [x for x in t.split("\n") if not x.startswith(NEW) and not x.startswith("  wall seconds a simulated year: ")]
bad, gone = [], []
for w in WORLDS:
    a, b = text("arc", w, "A"), text("arc", w, "base")
    if not ended(a) or not ended(b) or not all("once" in Y[w, "A"].get(y, {}) for y in (1, 2)):
        gone.append(f"arc {w}")
        word = "NOT READ, one was not printed whole"
    else:
        same = lived(a) == lived(b)
        word = "equal" if same else "DIFFERENT"
        if not same:
            bad.append(f"arc {w}")
            for x, y in [(x, y) for x, y in zip(lived(b), lived(a)) if x != y][:3]:
                print(f"    base {x[:170]}\n    A    {y[:170]}")
    a, b = text("ledger", w, "A"), text("digests", w, "base")
    da, db = (re.findall(r"(?m)^DIGEST \S+ \d+ [0-9a-f]{16}$", t) for t in (a, b))
    if not ended(a) or not ended(b) or not da or not db or not b.rstrip().endswith("finished"):
        gone.append(f"digests {w}")
        more = "NOT READ, one was not printed whole"
    else:
        more = f"{len(db)} saved sections equal" if da == db else f"{len(set(da) ^ set(db))} of {len(da)} and {len(db)} lines DIFFERENT"
        if da != db:
            bad.append(f"digests {w}")
    print(f"  {w}: A against base: arc {word}; the save as year 2's window closes: {more}")
# The readings' own tests: a side whose ledger touched its world, or misheard it, is not read at all.
for w in WORLDS:
    for s in SIDES:
        t = text("ledger", w, s)
        for q in re.finditer(rf"(?m)^CHECK ({'|'.join(CHECKS)}): FAIL.*$", t):
            stop.append(f"{w} {s}: {q[0][:110]}")
        seen, ledger = Y[w, s].get(2, {}).get("sown"), nums(rf"^\*\* the sowing window closes, year 2: {F} ha", t)
        if seen is not None and ledger and abs(seen - ledger[0]) > 0.011:
            stop.append(f"{w} {s}: arc has {seen} ha sown in year 2 and the ledger {ledger[0]}")
if bad:
    stop.insert(0, "A is not the base: " + ", ".join(bad))
    final(0, "FAILED, stop", "differ: " + ", ".join(bad))
elif gone:
    stop.insert(0, "A was not shown to be the base")
    final(0, "NOT PASSED", "not printed: " + ", ".join(gone))
elif h is None:
    stop.insert(0, "capable adults a head were not printed")
    final(0, "NOT PASSED", "A is the base to the byte; capable adults a head were not printed")
elif not 0.50 - EPS <= h <= 0.65 + EPS:
    stop.insert(0, f"{h:.3f} capable adults a head: every yardstick is to be reckoned again first")
    final(0, "A IS THE BASE, BUT RECKON EVERY YARDSTICK AGAIN", f"{h:.3f} capable adults a head, not .50 to .65")
else:
    out = [w for w in WORLDS if not 0.50 - EPS <= hands[w, "A"] <= 0.65 + EPS]
    final(0, "PASSED", f"A is the base to the byte; {h:.3f} capable adults a head" + (f", but outside .50 to .65 by itself in {', '.join(out)}" if out else ""))
for x in stop:
    print("  STOP: " + x)

print("\n=== RULE 1, DOES THE PRESS DO WHAT IT SAYS")
hours = table("Field hours a head on workable days, August to November of year 1, households with ground open", fields(OPEN), ".2f")
table("The same of all households, not judged", fields(("all",)), ".2f")
dug = table("Ground broken by 30 November of year 1, ha a head", broken, ".4f")
works = None
one, two = diff(hours, FOUR, "B", "A"), diff(dug, FOUR, "B", "A")
for p, _ in PLACES:
    x, y = diff(hours, p, "B", "A"), diff(dug, p, "B", "A")
    word = "NOT PRINTED" if None in (x, y) else "both" if x >= 0.4 - EPS and y >= 0.03 - EPS else "not both"
    print(f"RULE 1, {p}: {word}" + ("" if None in (x, y) else f" ({x:+.2f} h, 0.40 wanted; {y:+.4f} ha, .0300 wanted)"))
if None in (one, two):
    final(1, "NOT PASSED", "a figure was not printed")
else:
    works = one >= 0.4 - EPS and two >= 0.03 - EPS
    final(1, "THE PRESS DOES WHAT IT SAYS" if works else "THE PRESS DOES NOT WORK AS WRITTEN",
          f"{one:+.2f} h of 0.40 wanted, {two:+.4f} ha a head of .0300")
shut = "" if works else "NO EVIDENCE ABOUT THE CAUSE, as line 1 does not hold; it would have been: "

print("\n=== RULE 2, WAS IT THE CAUSE")
ground = table("Ground sown as year 2's window closed, each piece once, ha a head", closed("once", 2), ".4f")
table("The same, hectares, not judged", closed("once", 2, False), ".2f")
up = diff(ground, FOUR, "B", "A")
for p, _ in PLACES:
    x = diff(ground, p, "B", "A")
    word = "NOT PRINTED" if x is None else "up .03 or more" if x >= 0.03 - EPS else "up less than .01" if x < 0.01 - EPS else "between"
    print(f"RULE 2, {p}: {word}" + ("" if x is None else f" ({x:+.4f} ha a head)"))
print("  In the mild valley no more than .015 (band of 50) and .039 (band of 125) was to be expected.")
if up is None:
    final(2, "NOT PASSED", "a figure was not printed")
else:
    n = sum(diff(ground, w, "B", "A") > EPS for w in WORLDS)
    word = "IT ANSWERS FOR THE CAUSE" if up >= 0.03 - EPS and n >= 3 else "WRONG AS AN ACCOUNT OF THE SHORTFALL, withdraw it" if up < 0.01 - EPS else "HELD"
    final(2, shut + word, f"{up:+.4f} ha a head, up in {n} worlds of 4")

print("\n=== RULE 3, WHICH COMES FIRST")
for p, _ in PLACES:
    c, d = diff(ground, p, "C", "A"), diff(ground, p, "D", "B")
    print(f"RULE 3, {p}: " + ("NOT PRINTED" if None in (up, c, d) else f"C-A {c:+.4f}, B-A {diff(ground, p, 'B', 'A'):+.4f}, D-B {d:+.4f}"))
c, d = diff(ground, FOUR, "C", "A"), diff(ground, FOUR, "D", "B")
if None in (up, c, d):
    final(3, "NOT PASSED", "a figure was not printed")
else:
    first = "THE PRESS COMES FIRST" if c < 0.01 - EPS and up >= 0.03 - EPS else "WHICH COMES FIRST IS NOT SHOWN"
    both = "TAKE BOTH" if d >= 0.02 - EPS else "THE SEED LINE GOES ON ONLY AS A CORRECTED SUM"
    final(3, f"{shut}{first}; {both}", f"C-A {c:+.4f}, B-A {up:+.4f}, D-B {d:+.4f}")

print("\n=== RULE 4, COSTS")
# How much worse a side is than A, and the most it may be: in the unit told, or as a share of A's own.
COSTS = [
    ("roofs whole on 1 November of year 1, % of households", closed("roofed", 1, False), ".1f", "down", 5.0),
    ("wood in store, kg a head at the closes of August to April", wood, ".1f", "share", 0.10),
    ("water fetched, litres a head a day", ratio("water", 0, 1, WHOLE), ".2f", "share", 0.10),
    ("ground broken but unsown as year 2's window closed, ha a head", closed("unsown", 2), ".4f", "up", 0.010),
    ("ground prepared and lapsed as year 2's window closed, ha a head", closed("lapsed", 2), ".4f", "up", 0.010),
    ("sleep, hours a head a day, August to November", sleep(AUTUMN), ".2f", "down", 0.5),
    ("sleep, hours a head a day, all months", sleep(WHOLE), ".2f", "down", 0.5),
]
crossed, missing = {s: [] for s in "BCD"}, {s: [] for s in "BCD"}
for name, f, told, how, most in COSTS:
    T = table(name[0].upper() + name[1:], f, told)
    for s in "BCD":
        told_all = []
        for p, ws in PLACES:
            d = diff(T, p, s, "A")
            if d is not None and how == "share":
                d = d / T[p, "A"] if T[p, "A"] > 0 else None
            worse = None if d is None else d if how == "up" else -d
            unit = (lambda x: f"{100 * x:+.1f} %") if how == "share" else (lambda x: f"{x:+{told}}")
            word = "NOT PASSED, not printed" if worse is None else "OVER" if worse > most + EPS else "within"
            told_all.append(f"{p} {word}" + ("" if worse is None else f" ({unit(worse)})"))
            if len(ws) == 1:  # a single world is printed and not judged
                continue
            if worse is None:
                missing[s].append(f"{name}, {p}")
            elif worse > most + EPS:
                crossed[s].append(f"{name}, {p} {unit(worse)}")
        print(f"RULE 4, {s} worse than A by, {unit(most)} allowed: " + "; ".join(told_all))
words = []
for s in "BDC":
    word = "STOPPED by " + "; ".join(crossed[s]) if crossed[s] else ""
    if missing[s]:
        word += ("; and " if word else "") + "NOT PASSED, not printed: " + "; ".join(missing[s])
    words.append(f"{s}{' (not judged by the rule)' if s == 'C' else ''} {word or 'passes, no cost over its figure'}")
final(4, " | ".join(words))

print("\n=== PRINTED, NOT JUDGED")
table("Roofs whole on 1 November of year 2, % of households", closed("roofed", 2, False), ".1f")
table("Ground broken but unsown as year 1's window closed, ha a head", closed("unsown", 1), ".4f")
unsown, lapsed = closed("unsown", 2), closed("lapsed", 2)
table("Broken but unsown and prepared and lapsed together, year 2, ha a head (rule 4 holds each apart)",
      lambda w, s: None if None in (unsown(w, s), lapsed(w, s)) else unsown(w, s) + lapsed(w, s), ".4f")
table("Of all person-days on workable days, August to November, those of households with ground open, % (rule 1's hours are theirs alone)",
      share_open, ".1f")
for w in WORLDS:
    for y in (1, 2):
        for s in SIDES:
            print(f"  deaths of hunger, arc's year {y}, {w} {s}: {Y[w, s].get(y, {}).get('hunger', 'NOT PRINTED')}")

final(5, "NOT RUN HERE: the seven founding worlds are owed before any promotion")
print("\n=== THE RULE, LINE BY LINE")
for n in range(6):
    print(LAST[n])
