# Diagnostic (scratch, never merged): slice B08, "make what is short" (ADR-0048), the second trial. The first
# (run 52862959774 at 33c76caf) read NO-GO: in eight years no taught settlement finished a dynamo or a gas engine.
# Since then one fault is mended (what a household had in the fire was lost when it moved, joined another or died out),
# and the months say who builds, what they lack and where a part-built machine goes. NOTHING IS TUNED: the one pass the
# rule allows is not spent (PROJECT_PLAN section 7, "why no machine was finished"); this trial is to say which number, if
# any, it would be spent on.
#
# THE RULE, written before the first trial and unchanged (top of kernel/crates/civ-sim/examples/m11_world.rs):
#   GO: within the years lived, some taught settlement has finished a whole dynamo or gas engine. NO-GO: none has.
#   One pass of tuning may answer a no-go; still none after it, nothing that waits on such a machine is built, and none
#   is given to anyone. Where no taught household ever has a way to both copper and iron, it is the land that says no.
# The world is the same: seed 1, six bands of 120, three of them taught, 2048 cells, eight years. (The mend moves some
# lives, so days will not match the first trial's.)
# HOW TO READ IT (read-trial.txt, then m11-trial.txt):
#   1. the verdict, the last lines before "speed:";
#   2. "household ... had ... and has": each part-built machine that went from the household that had it, and where to;
#   3. "who builds one or wants one": a home, a lamp, a fall; "one would save ... and take ...": worth and cost in hours;
#      "made this month" against "wants yet" and "holds": the link of ore, wood, charcoal, bloom and bar that is slowest.
#   Reckoned beforehand (scene worlds): a dynamo takes 32,700 h of beginners and 13,100 h of middling smiths; it saves
#   a dark home 1,460 h a year (16,600 h in all) and one with a lamp 128 h (1,450 h in all).
# Read the EXIT lines, never the job's colour.
set +e; export CARGO_TERM_COLOR=never CARGO_INCREMENTAL=0; SECONDS=0; all=20400
A="$RUNNER_TEMP/arc"; mkdir -p "$A"; W=$(mktemp -d "$RUNNER_TEMP/machine.XXXXXX")
head=c811fda4e43e9c4718da5637cf1c48427cae7858
nproc; free -g | sed -n 2p; df -h "$RUNNER_TEMP" | tail -1; uptime
keep=0 # seconds of the limit kept back from the steps, for what comes after them
run() { # NAME COMMAND: its whole output kept, its end and its failures in the results
  local name=$1 code=0 left=$(( all - keep - SECONDS )); shift
  if (( left < 120 )); then echo "EXIT $name not begun: no time left" | tee -a "$A/exits.txt"; return 0; fi
  timeout -k 30 "$left" "$@" > "$W/$name.log" 2>&1 || code=$?
  echo "EXIT $name $code; $SECONDS s in all; $(grep -h '^test result' "$W/$name.log" | tr '\n' ' ')" | tee -a "$A/exits.txt"
  if (( code )); then { echo "##### $name"; grep -nE -A14 '^(error|warning)' "$W/$name.log" | head -400
    grep -nE '\.\.\. FAILED|panicked at' -A6 "$W/$name.log" | head -300; tail -15 "$W/$name.log"; } > "$A/fail-$name.txt"; fi
  return 0
}
tree() { # NAME REF: a checkout of its own, every file newer than any build
  git cat-file -e "$2^{commit}" 2>/dev/null || git fetch --no-tags origin "$2"
  git worktree add --detach "$W/$1" "$2" && echo "$1 is $2" | tee -a "$A/exits.txt"
  find "$W/$1" -type f -not -name .git -exec touch {} +
}
tree trial "$head"
# The world first: nothing may eat its time. The first trial took 2 h 5 min, and its build some minutes.
run build-trial env CARGO_TARGET_DIR="$W/t" cargo build --release --locked --manifest-path "$W/trial/kernel/Cargo.toml" -p civ-sim --example m11_world
M="$W/t/release/examples/m11_world"; mkdir -p "$W/saves"
trial() { # its lines are kept as they come
  local code=0
  ( cd "$W/trial/kernel" && timeout -k 30 $(( all - SECONDS - 240 )) "$M" "$W/saves" 6 120 8 2048 ) > "$A/m11-trial.txt" 2>&1 || code=$?
  echo "EXIT m11-trial $code; $SECONDS s in all" >> "$A/exits.txt"
}
checks() (
  cd "$W/trial/kernel" || exit 0; export CARGO_TARGET_DIR="$W/target"
  run clippy cargo clippy --locked --workspace --all-targets --keep-going -- -D warnings
  run lib cargo test --locked --profile simcheck --no-fail-fast -p civ-agents -p civ-sim --lib
  run scenes cargo test --locked --profile simcheck --no-fail-fast -p civ-sim --test scenes -- batches:: over_years:: wires:: drives:: telegraph:: giving_up:: firms:: works:: coal:: iron:: people:: settlements:: raids:: diffusion:: market:: resolution:: roundtrip:: going_on_alike::
)
# The checks run beside the world only where there are cores to spare, else after it.
if [ -x "$M" ]; then trial & w=$!; if (( $(nproc) < 4 )); then wait "$w"; fi; fi
checks; wait

for x in trial; do
  f="$A/m11-$x.txt"; [ -s "$f" ] || continue
  { echo "######## $x"; echo "-- the verdict"; sed -n '/^.*dynamos and gas engines finished in the taught/,/GO/p' "$f"
    echo "-- where a part-built machine went"; grep -E "household .* had .* and has" "$f" | tail -40
    echo "-- the most of one ever built, by machine"
    awk '/the most of one built/ {k=$1; for (i=2;i<NF;i++) if ($i=="built") {v=$(i+1); sub(";","",v); if (v+0>m[k]+0) m[k]=v}} END {for (k in m) print k, m[k]}' "$f"
    echo "-- months anybody weighed one over its life"; grep -cE "weighed over its life by [1-9]" "$f"
    echo "-- months something was asked for toward one"; grep -E "^ *short: " "$f" | grep -vc "short: nothing"
    echo "-- who built or wanted one, the last month told of before each year ends"
    awk '/who builds one or wants one, anywhere:/ {n=1; m[1]=$0; on=1; next} on && /household .* knowing the craft/ {m[++n]=$0; next} {on=0} /^ *year [0-9]+: / {for (i=1;i<=n;i++) print m[i]; n=0}' "$f" | cut -c1-700 | head -90
    echo "-- the years"; grep -E "year [0-9]+: " "$f"; tail -4 "$f"; } > "$A/read-$x.txt" 2>&1
  cat "$A/read-$x.txt"
done
# The world as it stands at the end, to be looked into: its newest save, where it is small enough to keep.
s=$(find "$W/saves" -type f -printf '%T@ %p\n' 2>/dev/null | sort -n | tail -1 | cut -d' ' -f2-)
if [ -n "$s" ] && [ "$(stat -c %s "$s")" -lt 400000000 ]; then cp "$s" "$A/end-$(basename "$s")"; fi
cat "$A/exits.txt"; rm -rf "$W/target"; git worktree prune; echo "$SECONDS s in all"
