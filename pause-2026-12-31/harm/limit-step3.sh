#!/usr/bin/env bash
set -euo pipefail
# Diagnostic (scratch, never merged): time past a once-a-day limit, step 3 (harm, the seven founding worlds
# of run 51677503220, four years) and step 4's Gate C (PROJECT_PLAN section 9 at 57728e90). Without the mend
# and with it. The rule was written before any run. The clock starts before the builds.
all=20400; SECONDS=0; byte=5d # the worlds' identity, sixteen times this byte; AGAIN: once more with 5e
export CARGO_TERM_COLOR=never CARGO_INCREMENTAL=0
declare -A at=( [without]=0012a45e71295c1d37982cba2e6c835be2a27ac1 [with]=77a3a296572bbf3c84be3ed8a598dcfe3b6754ac )
# The ledger of 51120e0a with `harm` added, in this branch's own commit. Only its reading tells deaths under
# five, food on 1 April and ground held on a day; if it will not build, arc lives the worlds without those.
file=kernel/crates/civ-sim/examples/field_ledger.rs
want=7aa6f852605de9951a3a1d5be826813ca6776a09c94eef04a07be9f44f9560a4
A="$RUNNER_TEMP/arc"; mkdir -p "$A"; W=$(mktemp -d "$RUNNER_TEMP/harm.XXXXXX")
if [[ $(git show "$GITHUB_SHA:$file" | sha256sum | cut -d' ' -f1) != "$want" ]]; then echo "EXIT ledger 1; not the ledger made for this"; exit 1; fi
nproc; free -g | sed -n 2p; df -h "$RUNNER_TEMP" | tail -1; uptime; command -v python3 || echo "NO python3 HERE: sum the figures from what is printed below"
for s in without with; do git cat-file -e "${at[$s]}" || git fetch --no-tags origin claude/time-past-the-limit; done

in_time() { local left=$(( all - 3600 - SECONDS )); timeout -k 30 "$(( left > 1 ? left : 1 ))" "$@"; }
reader=harm
for s in without with; do # a tree and a build folder for each side: one shared folder once gave a false "equal"
  git worktree add --detach "$W/$s" "${at[$s]}"; code=0
  ( cd "$W/$s/kernel"; export CARGO_TARGET_DIR="$W/target-$s"; in_time cargo build --locked --release -p civ-host ) > "$W/build-$s.txt" 2>&1 || code=$?
  echo "EXIT build-$s $code; civ-agents compiled $(grep -c 'Compiling civ-agents ' "$W/build-$s.txt" || true) time(s); $SECONDS s in all" | tee -a "$A/exits.txt"
  if (( code )); then tail -60 "$W/build-$s.txt"; exit 1; fi
  git show "$GITHUB_SHA:$file" > "$W/$s/$file"
  ( cd "$W/$s/kernel"; export CARGO_TARGET_DIR="$W/target-$s"; in_time cargo build --locked --release -p civ-sim --example field_ledger ) > "$W/ledger-$s.txt" 2>&1 || code=$?
  echo "EXIT ledger-$s $code; $SECONDS s in all" | tee -a "$A/exits.txt"
  if (( code )); then reader=arc; grep -nE -A14 '^(error|warning)' "$W/ledger-$s.txt" | head -200 || true; fi
done
sha256sum "$W"/target-*/release/civ-host | tee -a "$A/exits.txt"
if (( $(sha256sum "$W"/target-*/release/civ-host | cut -d' ' -f1 | sort -u | wc -l) != 2 )); then echo "EXIT programs 1; the sides are one program"; exit 1; fi

run() { # NAME KEPT COMMAND: held to what is left of the whole but for KEPT seconds, with an EXIT line
  local name=$1 code=0 left=$(( all - $2 - SECONDS )); shift 2
  if (( left < 120 )); then echo "NOT FINISHED $name: no time was left to begin it" > "$A/$name.txt"; echo "EXIT $name not begun" | tee -a "$A/exits.txt"; return 0; fi
  timeout -k 30 "$left" "$@" > "$A/$name.txt" 2>&1 || code=$?
  if (( code )) && [[ $name != gatec-* ]]; then printf '\nNOT FINISHED %s: stopped with %s (124 is its timeout)\n' "$name" "$code" >> "$A/$name.txt"; fi
  echo "EXIT $name $code; $SECONDS s in all" | tee -a "$A/exits.txt"
}
arc() { # NAME KEPT SIDE SEED BAND GROUPS YEARS
  cd "$W/$3/kernel" # each side reads its own tree's content
  run "$1" "$2" "$W/target-$3/release/civ-host" arc --size 2048 --every 1 --seed "$4" --band "$5" --groups "$6" --years "$7" \
    --identity "$(printf "$byte%.0s" {1..16})"
}
world() { # WORLD KEPT SIDE SEED BAND GROUPS
  if [[ $reader == arc ]]; then arc "arc-$1-$3" "$2" "$3" "$4" "$5" "$6" 4; return; fi
  cd "$W/$3/kernel"
  run "harm-$1-$3" "$2" "$W/target-$3/release/examples/field_ledger" harm "$4" "$5" household 2048 "$6" 4 "$(( 16#$byte ))"
}
# Seven worlds at once are what run 51677503220 lived in 15 GB on twelve threads: no more are begun together.
slots=$(( $(nproc) < 7 ? $(nproc) : 7 ))
first() { # SIDE: one year of the smallest world as the ledger reads it
  cd "$W/$1/kernel"
  run "first-$1" "$(( all - SECONDS - 1800 ))" "$W/target-$1/release/examples/field_ledger" harm 2 40 household 2048 4 1 "$(( 16#$byte ))"
}
start() { while (( $(jobs -rp | wc -l) >= slots )); do wait -n || true; done; "$@" & }
# Before hours are spent on the ledger's reading, it must say what arc says of one year of one of the worlds, on
# both sides. If it does not, or does not end, arc lives them all and what only the ledger tells is NOT READ.
told() { sed -nE '/^year 1 \(/,$ { s/ in [0-9]+ settlements?.*//; s/, fields on another.s ground.*//; /^(year 1 \(|  deaths: |  as the sowing window closed: |  households without a roof on 1 November: )/p }' "$1"; }
if [[ $reader == harm ]]; then
  for s in without with; do
    start arc "check-seed2-band40-$s" "$(( all - SECONDS - 1800 ))" $s 2 40 4 1
    start first $s
  done
  wait
  for s in without with; do
    if [[ $(told "$A/first-$s.txt" | wc -l) == 4 ]] && diff <(told "$A/check-seed2-band40-$s.txt") <(told "$A/first-$s.txt"); then
      echo "EXIT first-$s 0; the ledger says what arc says of a year; $SECONDS s in all" | tee -a "$A/exits.txt"
    else reader=arc; echo "EXIT first-$s 1; the ledger does not say what arc says: arc lives the worlds" | tee -a "$A/exits.txt"; fi
  done
fi
# The largest first, both sides of a world together. The twenty bands lived three years in run 51677503220;
# here four, but they stop in time to leave Gate C its hour, and may lack the fourth year without harm to the rest.
for s in without with; do start world seed2-20x050 4500 $s 2 50 20; done
for s in without with; do start world seed3-band125 120 $s 3 125 4; done
for b in 125 100; do for s in without with; do start world "seed2-band$b" 120 $s 2 $b 4; done; done
for s in without with; do start world seed3-band50 120 $s 3 50 4; done
for b in 70 40; do for s in without with; do start world "seed2-band$b" 120 $s 2 $b 4; done; done
# The ledger's reading is held against arc's own in a second world, for two years.
if [[ $reader == harm ]]; then for s in without with; do start arc "check-seed2-band125-$s" 4500 $s 2 125 4 2; done; fi
wait
echo "step 3 lived; $SECONDS s in all"

gate() { # LIVES: Gate C, one side after the other with all the cores; exit 1 is a red gate, and its report is still written
  for s in without with; do
    cd "$W/$s/kernel"
    run "gatec-$1-$s" 120 "$W/target-$s/release/civ-host" consistency --household --household-runs "$1" --threads "$(nproc)" --json "$A/gatec-$1-$s.json"
  done
}
cat > "$W/figures.py" <<'PY'
import json, os, re, sys

A = sys.argv[1]
BIG = "seed2-20x050"
WORLDS = [BIG, "seed2-band125", "seed2-band100", "seed2-band70", "seed2-band40", "seed3-band125", "seed3-band50"]
SIDES = ("without", "with")
JUNE, APRIL, MARCH = (1, 6), (2, 4), (2, 3)
NUM = r"(-?[\d.]+)"


def read(path):
    """A world's whole years and closed months, from the ledger's words or arc's; whether it was cut."""
    if not os.path.exists(path):
        return {}, {}, "no output"
    t = open(path, errors="replace").read()
    cut = re.search(r"(?m)^(NOT FINISHED|the world stopped|no world:|thread .*panicked).*", t)
    years, months = {}, {}
    for part in re.split(r"(?m)^(?=year \d+ \(|== )", t)[1:]:
        if q := re.match(r"== year (\d+), month (\d+) closed, (\d+) people: food for (\d+) days", part):
            if b := re.search(r"held, broken +" + NUM + " ha", part):
                months[int(q[1]), int(q[2])] = {"food": float(q[4]), "broken": float(b[1]) / max(1, int(q[3]))}
            continue
        head = re.match(r"year (\d+) \(.*?\): (\d+) people", part)
        roofs = re.search(r"(?m)without a roof on 1 November: (?:none|(\d+) of (\d+))$", part)
        if not head or int(head[1]) == 0 or not roofs:  # a row cut in its middle is not read
            continue
        d = years[int(head[1])] = {"people": int(head[2])}
        if roofs[1]:
            d["roofless"], d["homes"] = int(roofs[1]), int(roofs[2])
        for key, name in (("all", "deaths"), ("young", "deaths under five")):
            if q := re.search(rf"(?m)^  {name}: (\d+) \((.*)\)$", part):
                d[key], d[key + " by"] = int(q[1]), q[2]
                h = re.search(r"hunger (\d+)", q[2])
                d[key + " hunger"] = int(h[1]) if h else 0
        if q := re.search(rf"closed: (\d+) people, {NUM} ha sown, {NUM} with .*?\), {NUM} prepared", part):
            d["at"], d["lapsed"] = int(q[1]), abs(float(q[4]))
            if d["at"]:
                d["once"] = float(q[3])
    return years, months, cut and cut[0]


FROM = "harm"
if not any(os.path.exists(f"{A}/harm-{w}-{s}.txt") for w in WORLDS for s in SIDES):
    FROM = "arc"
    print("NO LEDGER: read from arc, which tells neither deaths under five nor food and ground held on a day")
Y, M, CUT = {}, {}, {}
for w in WORLDS:
    for s in SIDES:
        Y[w, s], M[w, s], cut = read(f"{A}/{FROM}-{w}-{s}.txt")
        CUT[w, s] = cut or ""
        last = max(Y[w, s], default=0)
        if last and Y[w, s][last]["people"] == 0:  # nobody is left to die, and the program ends there
            print(f"DIED OUT {w} {s}, in year {last}: no deaths after it, and no ground or roofs to read")
            for n in range(last + 1, 5):
                Y[w, s][n] = {"people": 0, "all": 0, "all hunger": 0, "young": 0, "young hunger": 0}
        if cut:
            print(f"CUT SHORT {w} {s}, whole years read {sorted(Y[w, s])}: {cut}")

# Told beforehand: the twenty bands may lack their fourth year, as they lived three in run 51677503220. Only for
# want of time: a world that stopped of itself there is missing like any other.
LATE = all(4 in Y[BIG, s] or re.search(r"stopped with 124\b", CUT[BIG, s]) for s in SIDES)
broken = []  # why nothing here may be judged
held = 0
print("\n=== CHECKS")
for w in WORLDS if FROM == "harm" else []:
    for s in SIDES:
        path = f"{A}/check-{w}-{s}.txt"
        if not read(path)[0]:
            if w in ("seed2-band40", "seed2-band125"):
                print(f"CHECK the ledger's lines are arc's, {w} {s}: NOT MADE")
            continue
        arc, cut = read(path)[0], read(path)[2]
        same = arc and all(v == Y[w, s].get(n, {}).get(k) for n, d in arc.items() for k, v in d.items())
        print(f"CHECK the ledger's lines are arc's, {w} {s}: {'PASS' if same else 'FAIL'} (years {sorted(arc)}; {cut or 'whole'})")
        held += 1
        if arc and not same:
            broken.append(f"the ledger and arc differ in {w} {s}")
if FROM == "harm" and not held:
    broken.append("the ledger was held against arc nowhere")
both = [w for w in WORLDS if Y[w, "with"] and Y[w, "without"]]
alike = [w for w in both if Y[w, "with"] == Y[w, "without"] and M[w, "with"] == M[w, "without"]]
print(f"CHECK the mend is seen: {'PASS' if both and len(alike) < len(both) else 'FAIL'} ({len(alike)} of {len(both)} worlds alike)")
if both and len(alike) == len(both):
    broken.append("no world differs, so the two programs live alike")

SAID = []
FLAT = 1e-9


def say(name, verdict, why):
    if broken:
        verdict, why = "NOT READ", "; ".join(broken) + "; it would have been: " + verdict + ", " + why
    SAID.append((name, verdict))
    print(f"RULE {name}: {verdict} ({why})")


def table(name, f, pool, keys, told=".3f"):
    """`f(world, side, key)` of every world, and `pool` of those both sides have. What is missing is named."""
    have = [(w, k) for w in WORLDS for k in keys if None not in (f(w, "without", k), f(w, "with", k))]
    gone = [(w, k) for w in WORLDS for k in keys if (w, k) not in have]
    out = {}
    print(f"\n{name}\n  {'':<8}" + "".join(f"{w[4:]:>14}" for w in WORLDS) + f"{'pooled':>14}")
    for s in SIDES:
        cells = []
        for w in WORLDS:
            got = [f(w, s, k) for k in keys if (w, k) in have]
            cells.append(format(pool(got), told) if got else "-")
        got = [f(w, s, k) for w, k in have]
        out[s] = pool(got) if got else None
        cells.append(format(out[s], told) if got else "-")
        print(f"  {s:<8}" + "".join(f"{c:>14}" for c in cells))
    if gone:
        print("  left out of both sides: " + ", ".join(f"{w} {k}" for w, k in gone))
    short = [g for g in gone if g != (BIG, 4) or not LATE]
    return out["without"], out["with"], short


def year(key, over=None, scale=1.0):
    def f(w, s, n):
        d = Y[w, s].get(n, {})
        return None if key not in d else (d[key] * scale, d[over]) if over else d[key]
    return f


mean = lambda got: sum(got) / len(got)
share = lambda got: sum(a for a, _ in got) / max(1e-9, sum(b for _, b in got))
one = lambda key: lambda w, s, k: M[w, s].get(k, {}).get(key)
ALL = (1, 2, 3, 4)


def line(name, worse, good, bad, short, unit, more=""):
    """`worse` is how much worse the side with the mend is: a figure, or None."""
    if worse is None or short:
        rest = "" if worse is None else f"; of the rest: {worse:+{unit}} worse"
        return say(name, "NOT READ", "missing " + ", ".join(f"{w} {k}" for w, k in short) + rest)
    word = "NO HARM" if worse <= good + FLAT else "HOLD" if worse > bad + FLAT else "AGAIN"
    say(name, word, f"{worse:+{unit}} worse with it; no harm to {good:{unit}}, hold above {bad:{unit}}{more}")


print("\n=== STEP 3")
for n in (1, 2):
    a, b, short = table(f"Ground sown as year {n}'s window closed, each piece once, ha a head", lambda w, s, k:
                        Y[w, s][k]["once"] / Y[w, s][k]["at"] if "once" in Y[w, s].get(k, {}) else None, mean, (n,), ".4f")
    fell = [(Y[w, "without"][n]["once"] / Y[w, "without"][n]["at"] - Y[w, "with"][n]["once"] / Y[w, "with"][n]["at"], w)
            for w in WORLDS if all("once" in Y[w, s].get(n, {}) for s in SIDES)]
    if fell and max(fell)[0] > 0.04 + FLAT:
        say(f"ground sown, year {n}", "HOLD", f"{max(fell)[1]} is down {max(fell)[0]:.4f}, more than .04")
    else:
        line(f"ground sown, year {n}", None if a is None else a - b, 0.005, 0.010, short, ".4f",
             f"; the most any world is down: {max(fell)[0]:.4f}" if fell else "")
for name, keys in (("years 1 and 2", (1, 2)), ("years 1 to 4", ALL)):
    a, b, short = table(f"Ground lapsed on 5 May, {name}, ha a head", year("lapsed", "at"), share, keys, ".4f")
    line(f"ground lapsed, {name}", None if a is None else b - a, 0.010, 0.010, short, ".4f")
for name, keys in (("year 1", (1,)), ("years 1 to 4", ALL)):
    a, b, short = table(f"Households without a roof on 1 November, {name}, %", year("roofless", "homes", 100.0), share, keys, ".1f")
    line(f"without a roof, {name}, points", None if a is None else b - a, 5, 5, short, ".1f")
a, b, short = table("Food in store on 1 April of year 2, as it opened, days", one("food"), mean, (MARCH,), ".1f")
line("food in store, days", None if a is None else a - b, 5, 12, short, ".1f")
for name, key, keys in (("deaths under five", "young", ALL), ("all deaths", "all", ALL), ("hunger deaths, years 2 to 4", "all hunger", ALL[1:])):
    a, b, short = table(name[0].upper() + name[1:] + ("" if "years" in name else ", years 1 to 4"), year(key), sum, keys, "d")
    more = None if a is None else 0.0 if a == b else float("inf") if a == 0 else 100.0 * (b / a - 1)
    line(f"{name}, %", more, 10, 20, short, ".1f", "" if a is None else f"; {a} without, {b} with")
    if key == "all hunger" and more is not None and not short and not broken:
        print(f"MAY 'hunger is mended' be said: {'YES' if a and more <= -100 / 3 else 'NO'} (a third fewer wanted, {more:+.1f} % found)")
for n in ALL:
    table(f"Printed, not judged: hunger deaths under five, year {n}", year("young hunger"), sum, (n,), "d")

print("\n=== ON 'AUTUMN MATTERS LITTLE'")
for name, k in (("the end of June, year 1", JUNE), ("the end of April, year 2", APRIL)):
    table(f"Ground held and broken at {name}, ha a head", one("broken"), mean, (k,), ".4f")
rise = lambda w, s, _: M[w, s][APRIL]["broken"] - M[w, s][JUNE]["broken"] if JUNE in M[w, s] and APRIL in M[w, s] else None
a, b, short = table("Its rise between the two, ha a head", rise, mean, ("",), ".4f")
if short or broken or a is None:
    print("CLAIM autumn matters little: NOT READ")
else:
    print(f"CLAIM autumn matters little: {'STANDS' if b - a < 0.005 else 'IS WRONG, open the autumn again' if b - a > 0.015 else 'NOT SHOWN'} "
          f"({b - a:+.4f} ha a head with it less without; stands under .005, wrong above .015)")

words = [v for _, v in SAID]
step3 = next((v for v in ("HOLD", "NOT READ", "AGAIN") if v in words), "NO HARM")
print("\n=== STEP 3 IN ALL: " + step3 + " (" + "; ".join(f"{n}: {v}" for n, v in SAID if v != "NO HARM") + ")")
print("    AGAIN: the seven once more under one more identity. Of ground and food it means between the rule's two columns, 'not shown'.")

print("\n=== STEP 4, GATE C")


def gate(side, lives):
    """The gate's rows by fixture and name, and what else keeps it from being read."""
    try:
        r = json.load(open(f"{A}/gatec-{lives}-{side}.json"))
    except (OSError, ValueError) as e:
        return None, [f"no report ({e.__class__.__name__})"]
    why = [f"{sum(1 for x in r['runs'] if x['failures'])} runs failed their checks"] if any(x["failures"] for x in r["runs"]) else []
    why += [f"fixture {x['fixture'] + 1} gave {x['distinct']} of {x['wanted']} lives" for x in r["household_samples"] if x["distinct"] < x["wanted"]]
    rows = {(c["fixture"] + 1, c["aggregate"]): c for c in r["comparisons"]}
    return rows, why + ([f"{len(rows)} rows, not 20"] if len(rows) != 20 else [])


def judge(lives):
    got = {s: gate(s, lives) for s in SIDES}
    why = [f"{s}: {x}" for s in SIDES for x in got[s][1]]
    a, b = got["without"][0], got["with"][0]
    left = []
    for k in sorted(set(a or ()) & set(b or ())):
        p, q = a[k], b[k]
        if p["detailed"] != q["detailed"]:
            why.append(f"the minute's own mean moved in {k}, which the mend may not do")
        if p["pass"] and not q["pass"]:
            left.append(k)
        cell = lambda c: f"{100 * c['difference']:+.1f} %{'' if c['pass'] else ' OUT'}" if c["difference"] is not None else "-"
        print(f"  {lives} lives, fixture {k[0]} {k[1]:<10} without {cell(p):>12}  with {cell(q):>12}  tolerance {100 * q['tolerance']:.0f} %")
    if not why and all(a[k]["accelerated"] == b[k]["accelerated"] for k in a):
        why.append("no row moved at all: the two programs live alike")
    word = "NOT READ" if why else "IT MAY NOT GO IN" if left else "IT MAY GO IN"
    print(f"RULE Gate C, {lives} lives: {word} (rows that left their tolerance with the mend: {left or 'none'}{'; ' + '; '.join(why) if why else ''})")
    return word, left


word, left = judge(3)
if word == "IT MAY NOT GO IN" and left == [(2, "gini")]:
    print("LONE RED on the coast's inequality: by the plan's decision 4 of 2026-12-30 it is read again with ten lives")
    word, left = judge(10)
print(f"=== GATE C IN ALL: {word}")
PY
figures() { timeout 100 python3 -I "$W/figures.py" "$A" > "$A/figures.txt" 2>&1 || echo "EXIT figures $?"; }
gate 3; figures
if grep -q '^LONE RED' "$A/figures.txt"; then gate 10; figures; fi
echo "=== not finished"; grep -h '^NOT FINISHED' "$A"/*.txt || echo 'all finished'
echo "=== figures"; cat "$A/figures.txt"
for f in "$A"/*.txt; do if [[ $f != */figures.txt ]]; then echo "=== $f"; cat "$f"; fi; done
echo "EXIT all 0; $SECONDS s in all"
