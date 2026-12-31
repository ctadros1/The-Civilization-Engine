# Diagnostic (scratch, never merged): slice B20d, beasts for families, written without a compiler, built and read for
# the first time. The rule was written before any run: PROJECT_PLAN section 7, "Beasts for families, slice B20d". In short:
# 1. Digests of the default start against the commit it was made from: equal but for `meta` and what holds the content's
#    ids, or stop there (five goods and an activity are new, so sections that list goods by index may differ in length:
#    look at which differ before calling it a change of lives).
# 2. Clippy with warnings denied, the crates' own tests, the slice's scenes and those beside them.
# 3. herds: seeds 1 to 3, five years by household, lived three ways (plain, herds, uncut); `table` says of each line of
#    the rule HOLDS, FAILS, FAULT, UNREAD, REACHED or NOT REACHED. No number is moved to bring a line nearer.
# Read the EXIT lines, never the job's colour.
set +e; export CARGO_TERM_COLOR=never CARGO_INCREMENTAL=0; SECONDS=0; all=20400
A="$RUNNER_TEMP/arc"; mkdir -p "$A"; W=$(mktemp -d "$RUNNER_TEMP/beasts.XXXXXX")
base=a81c6fe7
head=a1974dbda73e7e264fbf719373d2071ea7096b53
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
pair() { # NAME: the digests of one side, each side with a build folder of its own
  run "build-$1" env CARGO_TARGET_DIR="$W/t-$1" cargo build --release --locked --manifest-path "$W/$1/kernel/Cargo.toml" -p civ-sim --example bench_village
  local B="$W/t-$1/release/examples/bench_village"; ( cd "$W/$1/kernel" || exit 0
  timeout 1500 "$B" --people 500 --days 60 --digest > "$W/d-$1-village.txt" 2>&1; echo "EXIT digest-$1-village $?" >> "$A/exits.txt"
  timeout 1500 "$B" --seed 1 --people 60 --groups 10 --size 2048 --known --household 1 --days 40 --digest > "$W/d-$1-house.txt" 2>&1; echo "EXIT digest-$1-house $?" >> "$A/exits.txt" )
}
against() { # BASE SIDE
  local x; for x in village house; do { echo "## $x, $1 against $2: $(grep -c "^digest" "$W/d-$1-$x.txt") and $(grep -c "^digest" "$W/d-$2-$x.txt") digest lines"
    diff <(grep "^digest" "$W/d-$1-$x.txt") <(grep "^digest" "$W/d-$2-$x.txt"); tail -4 "$W/d-$1-$x.txt"; tail -4 "$W/d-$2-$x.txt"; } >> "$A/pairs.txt"; done
}
tree base "$base"; tree beasts "$head"
pair base; pair beasts; against base beasts; cat "$A/pairs.txt"
rm -rf "$W/t-base"

# The checks may not eat the reading's time (two and a half hours, its build with it).
keep=9000
pushd "$W/beasts/kernel" > /dev/null; export CARGO_TARGET_DIR="$W/target"
run beasts-clippy cargo clippy --locked --workspace --all-targets --keep-going -- -D warnings
run beasts-lib cargo test --locked --profile simcheck --no-fail-fast -p civ-agents -p civ-content -p civ-sim --lib
run beasts-content cargo test --locked --profile simcheck --no-fail-fast -p civ-content --test content
run beasts-scenes cargo test --locked --profile simcheck --no-fail-fast -p civ-sim --test scenes -- beasts::
run beasts-near cargo test --locked --profile simcheck --no-fail-fast -p civ-sim --test scenes -- second_crop:: resolution:: roundtrip:: old_saves:: giving_up:: start:: discovery:: market:: going_on_alike::
popd > /dev/null; df -h "$RUNNER_TEMP" | tail -1
rm -rf "$W/target"; keep=0

# The reading: release, one world one way in each program, as many at once as cores and memory allow (3 GB each), seed by
# seed, so that whatever time is left holds whole seeds: only those lived all three ways count.
export CARGO_TARGET_DIR="$W/t-beasts"
run build-reading cargo build --release --locked --manifest-path "$W/beasts/kernel/Cargo.toml" -p civ-sim --example herds
H="$W/t-beasts/release/examples/herds"
if [ -x "$H" ]; then
  many=$(nproc); fit=$(( $(free -g | awk 'NR==2 {print $7}') / 3 ))
  if (( fit < many )); then many=$fit; fi; if (( many < 1 )); then many=1; fi
  mkdir -p "$A/herds"; stop=$(( $(date +%s) + all - SECONDS - 300 ))
  echo "$many at once, $(( all - SECONDS - 300 )) s for them all" | tee -a "$A/exits.txt"
  ( cd "$W/beasts/kernel" || exit 0; export A H stop
  for seed in 1 2 3; do for arm in plain herds uncut; do echo "$seed $arm"; done; done |
    xargs -P "$many" -L 1 sh -c \
    'left=$((stop - $(date +%s))); if [ "$left" -lt 60 ]; then echo "EXIT herds-$0-$1 not begun: no time left" >> "$A/exits.txt"; exit 0; fi
     timeout -k 30 "$left" "$H" "$0" "$1" 5 60 > "$A/herds/$0-$1.txt" 2>&1; echo "EXIT herds-$0-$1 $?" >> "$A/exits.txt"' )
  "$H" table "$A"/herds/*.txt > "$A/herds/table.out" 2>&1; echo "EXIT herds-table $?" | tee -a "$A/exits.txt"
  cat "$A/herds/table.out"
fi
cat "$A/exits.txt"; git worktree prune; echo "$SECONDS s in all"
