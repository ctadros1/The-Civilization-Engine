# Diagnostic (scratch, never merged): what a mill is worth, read a second time (slice B29; claude/mill-weighing),
# by the same rule as homelab run 52844845393: PROJECT_PLAN section 9, "What a mill is worth" (2026-12-30).
# 1. Digests against the batch it was made from, where nobody could weigh a mill: equal but for `meta`, or stop there.
# 2. Clippy with warnings denied, the crates' own tests, the scenes the slice touches.
# 3. mill_worth, the same ten worlds, and what the rule says of them. Before: 71.2 s the longest weighing (harm over
#    2 s), and 3,202 kg of toll of 15,323 counted on, 0.21 (works from 0.5, harm under 0.2).
# Read the EXIT lines, never the job's colour.
set +e; export CARGO_TERM_COLOR=never CARGO_INCREMENTAL=0; SECONDS=0; all=20400
A="$RUNNER_TEMP/arc"; mkdir -p "$A"; W=$(mktemp -d "$RUNNER_TEMP/mill.XXXXXX")
base=a4689a8fd6bd1d6de3986831b57357ff624d9daf
head=dba62b0c443601145fe91f4f3cb3cf4882224144
nproc; free -g | sed -n 2p; df -h "$RUNNER_TEMP" | tail -1; uptime
keep=0 # seconds of the limit kept back from the steps, for the reading after them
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
  git worktree add --detach "$W/$1" "$2" && echo "$1 is $2" | tee -a "$A/exits.txt"
  find "$W/$1" -type f -not -name .git -exec touch {} +
}
# The two sides, each with a build folder of its own.
pair() { # NAME
  run "build-$1" env CARGO_TARGET_DIR="$W/t-$1" cargo build --release --locked --manifest-path "$W/$1/kernel/Cargo.toml" -p civ-sim --example bench_village
  local B="$W/t-$1/release/examples/bench_village"; ( cd "$W/$1/kernel" || exit 0
  timeout 1500 "$B" --people 500 --days 60 --digest > "$W/d-$1-village.txt" 2>&1; echo "EXIT digest-$1-village $?" >> "$A/exits.txt"
  timeout 1500 "$B" --seed 1 --people 60 --groups 10 --size 2048 --known --max --days 40 --digest > "$W/d-$1-ten.txt" 2>&1; echo "EXIT digest-$1-ten $?" >> "$A/exits.txt"
  timeout 1500 "$B" --seed 1 --people 60 --groups 10 --size 2048 --known --household 1 --days 40 --digest > "$W/d-$1-house.txt" 2>&1; echo "EXIT digest-$1-house $?" >> "$A/exits.txt" )
}
against() { # BASE SIDE
  local x; for x in village ten house; do { echo "## $x, $1 against $2: $(grep -c "^digest" "$W/d-$1-$x.txt") and $(grep -c "^digest" "$W/d-$2-$x.txt") digest lines"
    diff <(grep "^digest" "$W/d-$1-$x.txt") <(grep "^digest" "$W/d-$2-$x.txt"); tail -4 "$W/d-$2-$x.txt"; } >> "$A/pairs.txt"; done
}
tree base "$base"; tree mill "$head"
pair base; pair mill; against base mill; cat "$A/pairs.txt"
rm -rf "$W/t-base"

# The reading is what the rule is about: the checks may not eat its time (three hours, its build with it).
keep=10800
pushd "$W/mill/kernel" > /dev/null; export CARGO_TARGET_DIR="$W/target"
run mill-clippy cargo clippy --locked --workspace --all-targets --keep-going -- -D warnings
run mill-lib cargo test --locked --profile simcheck --no-fail-fast -p civ-content -p civ-land -p civ-agents
run mill-host cargo test --locked --profile simcheck --no-fail-fast -p civ-host --lib
run mill-scenes cargo test --locked --profile simcheck -p civ-sim --test scenes -- mills:: drives:: ditches:: resolution:: roundtrip:: old_saves:: mill_town::
run mill-near cargo test --locked --profile simcheck -p civ-sim --test scenes -- best_way:: progress:: works:: worth:: observation::
popd > /dev/null; df -h "$RUNNER_TEMP" | tail -1
rm -rf "$W/target"; keep=0

# The reading: release, in the folder the mill side of the pair was built in. As many worlds at once as cores and
# memory allow (3 GB each), and the time left shared among them.
export CARGO_TARGET_DIR="$W/t-mill"
run build-worth cargo build --release --locked --manifest-path "$W/mill/kernel/Cargo.toml" -p civ-sim --example mill_worth
M="$W/t-mill/release/examples/mill_worth"
if [ -x "$M" ]; then
  many=$(( $(nproc) < 10 ? $(nproc) : 10 )); fit=$(( $(free -g | awk 'NR==2 {print $7}') / 3 ))
  if (( fit < many )); then many=$fit; fi; if (( many < 1 )); then many=1; fi
  rounds=$(( (10 + many - 1) / many )); budget=$(( (all - SECONDS - 600) / rounds / 60 ))
  # A round may run ten minutes past its budget (founding a world, the weighings, the last day); all rounds
  # together must end inside the limit, or the numbers of the last worlds are lost.
  budget=$(( budget - 10 ))
  if (( budget < 10 )); then echo "EXIT worth not begun: $budget minutes a world is too little" | tee -a "$A/exits.txt"; many=0; fi
fi
if [ -x "$M" ] && (( many > 0 )); then
  echo "ten worlds, $many at once, $budget minutes each" | tee -a "$A/exits.txt"
  mkdir -p "$A/worth"; ( cd "$W/mill/kernel" || exit 0; export A M budget
  seq 1 10 | xargs -P "$many" -I{} sh -c \
    'timeout -k 30 $((budget * 60 + 600)) "$M" {} 730 730 "$budget" > "$A/worth/seed-{}.txt" 2>&1; echo "EXIT worth-{} $?" >> "$A/exits.txt"' )
  "$M" table "$A"/worth/seed-*.txt > "$A/worth/table.txt" 2>&1; echo "EXIT worth-table $?" | tee -a "$A/exits.txt"
  cat "$A/worth/table.txt"
  # How long the low flow takes by itself: the weighings read come long after it is known and do not show it.
  grep -H "low flow, " "$A"/worth/seed-*.txt | sed "s|.*/worth/||" | tee -a "$A/exits.txt"
fi
cat "$A/exits.txt"; git worktree prune; echo "$SECONDS s in all"
