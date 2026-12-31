# Diagnostic (scratch, never merged): slice B14a, ways that get better with a place's practice (claude/ways-get-better),
# written without a compiler, is built for the first time. Clippy with warnings denied, the crates' own tests, the scenes
# it touches; the commits that say they change no life, every section compared; then the reading its rule asks for: hours of
# practice a year by craft and settlement, in the default worlds and in those that start with kilns and copper.
# Read the EXIT lines and figures.txt, never the job's colour. The rule was written before (PROJECT_PLAN.md section 9).
set +e; export CARGO_TERM_COLOR=never CARGO_INCREMENTAL=0; SECONDS=0; all=20400
base=d0a80ae98a50d3a7c79ed44b576d5e198431a5c1    # what it was made from
counted=880ac5857b172d0a0abdc25b2e68f20cd3b35ee8 # the reading alone
paced=d4679aeed6d182891e91a6f3d77490602012a284   # one function for the pace of hands
kept=8768ac71f074b458ba77032a3edc2443dcae070f    # practice kept and saved, and nobody quicker for it yet
head=90f6a47be64e18a67d0a60ec42a4fa85909b1045    # hours fall; the scenes; the page
A="$RUNNER_TEMP/arc"; mkdir -p "$A"; W=$(mktemp -d "$RUNNER_TEMP/better.XXXXXX")
nproc; free -g | sed -n 2p; df -h "$RUNNER_TEMP" | tail -1; uptime
run() { # NAME COMMAND: its whole output kept, its end and its failures in the results
  local name=$1 code=0 left=$(( all - SECONDS )); shift
  if (( left < 120 )); then echo "EXIT $name not begun: no time left" | tee -a "$A/exits.txt"; return 0; fi
  timeout -k 30 "$left" "$@" > "$W/$name.log" 2>&1 || code=$?
  echo "EXIT $name $code; $SECONDS s in all; $(grep -h '^test result' "$W/$name.log" | tr '\n' ' ')" | tee -a "$A/exits.txt"
  if (( code )); then { echo "##### $name"; grep -nE -A14 '^(error|warning)' "$W/$name.log" | head -400
    grep -nE '\.\.\. FAILED|panicked at' -A6 "$W/$name.log" | head -300; tail -15 "$W/$name.log"; } > "$A/fail-$name.txt"; fi
  return 0
}
tree() { # NAME REF: a tree of its own, every file newer than the last build
  git worktree add --detach "$W/$1" "$2"; echo "$1 is $2" | tee -a "$A/exits.txt"
  # The batch these were made from left one type unnamed and did not build (mended in 21786ce2); every side gets the same mend.
  sed -i 's/|l: &Law, old: bool|/|l: \&civ_agents::polity::Law, old: bool|/' "$W/$1/kernel/crates/civ-sim/src/persist/agents.rs"
  find "$W/$1" -type f -not -name .git -exec touch {} +
}
# 1. The head, built and tested.
tree head "$head"; pushd "$W/head/kernel" > /dev/null; export CARGO_TARGET_DIR="$W/target"
run fmt cargo fmt --all --check
run clippy cargo clippy --locked --workspace --all-targets --keep-going -- -D warnings
run lib cargo test --locked --profile simcheck --no-fail-fast -p civ-content -p civ-land -p civ-agents
# The words of the arc are tried inside civ-host itself, so its own tests run too, and those inside the save and the schema.
run host cargo test --locked --profile simcheck --no-fail-fast -p civ-host --lib --test arc
run units cargo test --locked --profile simcheck --no-fail-fast -p civ-sim -p civ-schema --lib
# What the slice is, first and with its words; then every scene that makes, hires, moves, learns or saves.
run scenes-better cargo test --locked --profile simcheck --no-fail-fast -p civ-sim --test scenes -- better_ways:: works:: --nocapture --test-threads 2
run scenes-rest cargo test --locked --profile simcheck --no-fail-fast -p civ-sim --test scenes -- \
  batches:: best_way:: births:: copper:: culture:: deposits:: diffusion:: discovery:: doors:: drives:: firms:: \
  going_on_alike:: hiring:: homes:: inventions:: iron:: knowledge:: letting_go:: market:: mills:: money:: old_saves:: \
  polity:: progress:: residues:: resolution:: roundtrip:: salvage:: settlements:: start:: trying:: wages:: wants:: ways:: worth::
popd > /dev/null; df -h "$RUNNER_TEMP" | tail -1
# 2. The commits that say no life changes: each its own folder and its own build. Expected of `counted` and `paced`: nothing
# but meta. Of `kept`: meta, whatever names the content, and the new section `levels`, empty. The head is expected to differ
# from `kept` in meta and content alone here, for nobody in these worlds knows a craft that gets better: if anything else
# does, look first whether somebody found one, and if nobody did it is a fault and the slice does not land.
pair() { # NAME REF
  [[ -d "$W/$1" ]] || tree "$1" "$2"
  run "pair-build-$1" env CARGO_TARGET_DIR="$W/t-$1" cargo build --release --locked --manifest-path "$W/$1/kernel/Cargo.toml" -p civ-sim --example bench_village -p civ-host --bin civ-host
  local B="$W/t-$1/release/examples/bench_village"; ( cd "$W/$1/kernel" || exit 0
  timeout 1200 "$B" --people 500 --days 60 --digest > "$W/d-$1-village.txt" 2>&1 &
  timeout 1200 "$B" --seed 1 --people 60 --groups 10 --size 2048 --known --max --days 40 --digest > "$W/d-$1-ten.txt" 2>&1 &
  timeout 1200 "$B" --seed 1 --people 60 --groups 10 --size 2048 --known --household 1 --days 40 --digest > "$W/d-$1-house.txt" 2>&1 &
  wait )
}
against() { # BASE SIDE
  local x; for x in village ten house; do { echo "## $x, $1 against $2: $(grep -c "^digest" "$W/d-$1-$x.txt") and $(grep -c "^digest" "$W/d-$2-$x.txt") digest lines"
    diff <(grep "^digest" "$W/d-$1-$x.txt") <(grep "^digest" "$W/d-$2-$x.txt"); tail -4 "$W/d-$2-$x.txt"; } >> "$A/pairs.txt"; done
}
unset CARGO_TARGET_DIR
rm -rf "$W/target"
for s in base counted paced kept head; do pair "$s" "${!s}"; done
against base counted; against counted paced; against paced kept; against kept head
sha256sum "$W"/t-*/release/examples/bench_village "$W"/t-*/release/civ-host | tee -a "$A/exits.txt"
rm -rf "$W/t-base" "$W/t-counted" "$W/t-paced"; df -h "$RUNNER_TEMP" | tail -1
# 3. The reading. `kept` counts the hours with nobody quicker for them: `half_h` is judged by it alone. The head beside it
# says what the hours came to and what they took off, and is a first look at the pair that is owed, not the pair.
one() { # NAME SIDE ARGS...
  local name=$1 s=$2 code=0 left=$(( all - SECONDS )); shift 2
  if (( left < 300 )); then echo "NOT BEGUN $name-$s: no time left" | tee -a "$A/exits.txt"; return 0; fi
  cd "$W/$s/kernel" || return 0 # each side reads its own tree's content
  timeout -k 30 "$left" "$W/t-$s/release/civ-host" arc --years 50 --every 5 --json \
    --identity 5d5d5d5d5d5d5d5d5d5d5d5d5d5d5d5d "$@" > "$A/$name-$s.jsonl" 2> "$A/$name-$s.err" || code=$?
  echo "EXIT $name-$s $code (124: cut short, its rows so far count); $(wc -l < "$A/$name-$s.jsonl") lines; $SECONDS s in all" | tee -a "$A/exits.txt"
}
start() { while (( $(jobs -rp | wc -l) >= $(nproc) )); do wait -n || true; done; one "$@" & }
K=(--start core:start/kilns_and_copper)
# The worlds that know the crafts first, both sides together; the five default worlds; then one large place.
for n in 1 2 3; do for s in kept head; do start "kilns-seed$n" $s --seed $n "${K[@]}"; done; done
for n in 1 2 3 4 5; do start "default-seed$n" kept --seed $n; done
for n in 1 2 3; do start "default-seed$n" head --seed $n; done
for s in kept head; do start kilns-large $s --seed 1 --size 2048 --groups 10 --band 100 --known "${K[@]}"; done
wait
# The rule's figures: for each craft, the median of the hours a year over settlements and rows with any, times 14.4.
python3 -I - "$A" > "$A/figures.txt" 2>&1 <<'PY'
import glob, json, os, statistics, sys
A = sys.argv[1]
SAY = {'Firing brick and tile', 'Burning lime', 'Burning charcoal', 'Smelting copper', 'The bloomery', 'Forging iron'}
def find(x, key):
    """Every value under `key`, however deep: the rows' shape may grow."""
    if isinstance(x, dict):
        for k, v in x.items():
            if k == key: yield v
            else: yield from find(v, key)
    elif isinstance(x, list):
        for v in x: yield from find(v, key)
hours, least, places = {}, {}, {}
for f in sorted(glob.glob(os.path.join(A, '*.jsonl'))):
    name = os.path.basename(f)[:-6]; rows = 0
    for line in open(f):
        try: row = json.loads(line)
        except ValueError: continue
        rows += 1
        for p in (p for ps in find(row, 'practised') for p in ps):
            if name.endswith('-kept'):
                hours.setdefault(p['craft'], []).append(p['hours_a_year'])
                places.setdefault(p['craft'], set()).add((name, p['settlement']))
        for l in (l for ls in find(row, 'learnt') for l in ls):
            if name.endswith('-head'):
                if l['hours_share'] < least.get(l['craft'], (2,))[0]: least[l['craft']] = (l['hours_share'], l['hours'], l['settlement'], name)
    print(f'{name}: {rows} lines')
print('\nPRACTICE, hours a year, side `kept`, all worlds together')
for c, h in sorted(hours.items(), key=lambda x: -statistics.median(x[1])):
    m = statistics.median(h); t = 14.4 * m
    print(f'  {c}: median {m:.1f} of {len(h)} rows at {len(places[c])} places (least {min(h):.1f}, most {max(h):.1f}); times 14.4 = {t:.0f}: '
          + ('between 250 and 4,000, a half of 1,000 stays' if 250 <= t <= 4000 else f'outside: a half would go once to {min(5000, max(200, float(f"{t:.0e}"))):.0f}')
          + ('' if c in SAY else ' (not a craft that says it gets better: its number is nobody\'s)'))
print('  a craft not named here was practised nowhere: nothing was learned of it, and its number stays')
print('\nWHETHER IT IS SEEN, side `head`: the least share of its first hours each craft came to')
for c, (s, h, place, name) in sorted(least.items(), key=lambda x: x[1][0]): print(f'  {c}: {s:.3f} after {h:.0f} hours at {place} ({name})')
if not least or min(v[0] for v in least.values()) > 0.95: print('  nowhere 0.95 or less: built and seldom felt')
PY
cat "$A/figures.txt"
# Owed after this, by the rule: the pair itself, `kept` against `head`, in the paired dashboard over fifty years with the
# default start and with kilns_and_copper, three seeds each and one place of 1,000 people or more: hunger and deaths first,
# then an hour's pay at practised works.
echo "end; $SECONDS s in all" | tee -a "$A/exits.txt"
