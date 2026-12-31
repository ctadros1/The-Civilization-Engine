# Diagnostic (scratch, never merged): a payment is carried, not refused, written without a compiler, built and read for
# the first time.
# The rule was written before the code: PROJECT_PLAN section 9 (2026-12-30, "A payment is carried, not refused"):
# 1. Nothing else moved: where the count finds no row refused for weight and no coin used, digests are equal but for
#    `meta`. If not, it is a fault.
# 2. Scenes at full hours, both kinds of day: before, no grain row for a garment. After, one is bought for no more than
#    its worth, and the walks lived equal the loads its payment weighs.
# 3. Lived worlds, three seeds taught weaving, with and without. The chances are counted first.
#    WORKED: chances occur and garments are sold in at least two of the three, with hunger, deaths and field work inside
#    the spread between seeds. NOT THE BAR: chances hardly occur. FAULT: chances occur and nothing is sold. HARMFUL:
#    hunger or deaths beyond the spread; hold it. No number is moved to make cloth sell.
# Commit 0 only counts: its digests must equal the base's in every world. Commits 1 to 3 are asked the same only where the
# lines "weighed" of commit 0 show no row refused and nothing sold for coin or note.
# The second step (section 9, "What is asked for in payment is worth its price to the seller"): a payment is worth less
# the more of it there is, nobody asks for more of a good than they would still take, and a tool weighs what it is made
# of. The head has both steps. Shown on 2026-12-31 in two taught villages over six months: terms are in cloth, yarn,
# blankets and food instead of 23 sickles, 0 of them past twice the keep, and still no garment is put up for sale, as each
# family weaves for its own. Expect NOT THE BAR from the rule: chances hardly occur. No number is moved for it.
# Read "## purchases of everything else": there fell 58 to 27 and 30 to 31 in the taught villages, 83 to 25 and 70 to 29
# with a third taught; in two more taught seeds 129 to 30 and 40 to 25. HARMFUL if it falls by more than half in every
# taught seed: hold it. The line "purchases of everything else, by the rule" says so.
# Read the EXIT lines, never the job's colour.
set +e; export CARGO_TERM_COLOR=never CARGO_INCREMENTAL=0; SECONDS=0; all=20400
A="$RUNNER_TEMP/arc"; mkdir -p "$A"; W=$(mktemp -d "$RUNNER_TEMP/pay.XXXXXX")
base=271c5c3ed2203bd13f37e21bf401710b84b18e11
count=f5d0e11d3a05438cec81ed4471367ccf77e3bddf   # 0: the count alone
coin=95be87ac75d3038b44d4292c1b9823e1ccb66ef4    # 1: coin by its weight
load=f03b6143f4393ffb994e8f00f51afb864369c0f6    # 2: materials by the load
head=55eb4bc64d07ec7b592bef79d399fbff2b9d6865    # the last: several loads, the mends of the second hand, and payments worth their price
nproc; free -g | sed -n 2p; df -h "$RUNNER_TEMP" | tail -1; uptime
keep=10800 # seconds of the limit kept back from the steps, for the reading after them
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
  # The count beside the digests, where there is one: printed by the program, the world untouched.
  if [ "$1" != base ]; then
    sed -i '0,/^    if a.digest {$/s//    if a.digest {\n        for l in sim.people().terms_weighed.lines(\&sim.rules().catalog.goods) {\n            println!("weighed {l}");\n        }/' \
      "$W/$1/kernel/crates/civ-sim/examples/bench_village.rs"
  fi
  find "$W/$1" -type f -not -name .git -exec touch {} +
}
# One build folder for all the sides; each side's programs are taken out of it before the next is built.
side() { # NAME EXAMPLES...
  local name=$1 e; shift; mkdir -p "$W/bin-$name"
  for e in "$@"; do
    run "build-$name-$e" env CARGO_TARGET_DIR="$W/t-rel" cargo build --release --locked --manifest-path "$W/$name/kernel/Cargo.toml" -p civ-sim --example "$e"
    # Only what this build made: never the side's before it.
    if grep -q "^EXIT build-$name-$e 0" "$A/exits.txt"; then mv "$W/t-rel/release/examples/$e" "$W/bin-$name/$e"; fi
  done
}
digests() { # NAME
  local B="$W/bin-$1/bench_village"; if [ ! -x "$B" ]; then echo "EXIT digests-$1 not begun: not built" | tee -a "$A/exits.txt"; return 0; fi
  ( cd "$W/$1/kernel" || exit 0
  timeout 1200 "$B" --people 500 --days 60 --digest > "$W/d-$1-village.txt" 2>&1 & p1=$!
  timeout 1200 "$B" --seed 1 --people 60 --groups 10 --size 2048 --known --max --days 40 --digest > "$W/d-$1-ten.txt" 2>&1 & p2=$!
  timeout 1200 "$B" --seed 1 --people 60 --groups 10 --size 2048 --known --household 1 --days 40 --digest > "$W/d-$1-house.txt" 2>&1 & p3=$!
  wait $p1; echo "EXIT digest-$1-village $?" >> "$A/exits.txt"; wait $p2; echo "EXIT digest-$1-ten $?" >> "$A/exits.txt"
  wait $p3; echo "EXIT digest-$1-house $?" >> "$A/exits.txt" )
}
against() { # BASE SIDE
  local x n m; for x in village ten house; do
    n=$(grep -c "^digest" "$W/d-$1-$x.txt"); m=$(grep -c "^digest" "$W/d-$2-$x.txt")
    { echo "## $x, $1 against $2: $n and $m digest lines (none on either side says nothing); what differs:"
    diff <(grep "^digest" "$W/d-$1-$x.txt") <(grep "^digest" "$W/d-$2-$x.txt")
    echo "# what $2 counted:"; grep "^weighed" "$W/d-$2-$x.txt" | head -60; } >> "$A/pairs.txt"; done
}
tree base "$base"; tree count "$count"; tree coin "$coin"; tree load "$load"; tree head "$head"
# The example did not compile in the first four commits: the count lives with the head's, which asks the same readings.
cp "$W/head/kernel/crates/civ-sim/examples/payment_weighs.rs" "$W/count/kernel/crates/civ-sim/examples/payment_weighs.rs"
side base bench_village; side count bench_village payment_weighs; side head bench_village payment_weighs
digests base; digests count; digests head; against base count; against base head
# The two between: needed to say which commit moved a world, if the head did.
side coin bench_village; side load bench_village; digests coin; digests load
against base coin; against base load; cat "$A/pairs.txt"
rm -rf "$W/t-rel"; df -h "$RUNNER_TEMP" | tail -1

pushd "$W/head/kernel" > /dev/null; export CARGO_TARGET_DIR="$W/target"
run head-clippy cargo clippy --locked --workspace --all-targets --keep-going -- -D warnings
run head-lib cargo test --locked --profile simcheck --no-fail-fast -p civ-agents -p civ-sim --lib
run head-new cargo test --locked --profile simcheck --no-fail-fast -p civ-sim --test scenes -- \
  a_family_buys_a_garment_for_more_grain no_two_of_a_household a_family_asks_for_no_more_of_a_tool a_tool_weighs_what_goes_into_it copper_is_sold_for_no_more_of_a_tool what_is_taken_to_pass_on several_loads_are_taken_next_door a_trip_short_of_a_load a_seller_short_of_much \
  no_more_than_one_load_of_a_payment a_tool_is_sold_for_more_pieces a_smith_short_of_metal
run head-scenes cargo test --locked --profile simcheck --no-fail-fast -p civ-sim --test scenes -- \
  market:: wants:: worth:: money:: metal:: telegraph:: fetch::
run head-near cargo test --locked --profile simcheck --no-fail-fast -p civ-sim --test scenes -- \
  salvage:: resolution:: spread_day:: going_on_alike:: roundtrip:: carts:: boats:: firms:: iron::
popd > /dev/null; unset CARGO_TARGET_DIR; rm -rf "$W/target"; keep=0; df -h "$RUNNER_TEMP" | tail -1

# The reading: three years of a village of 60, by household. The side without is the count alone (commit 0, which lives as
# the base does if its digests are the base's); the side with is the head. Taught first, pair by pair; untaught after.
if [ -x "$W/bin-count/payment_weighs" ] && [ -x "$W/bin-head/payment_weighs" ]; then
  many=$(nproc); fit=$(( $(free -g | awk 'NR==2 {print $7}') / 2 ))
  if (( fit < many )); then many=$fit; fi; if (( many < 1 )); then many=1; fi
  mkdir -p "$A/pay"; stop=$(( $(date +%s) + all - SECONDS - 300 ))
  echo "$many at once, $(( all - SECONDS - 300 )) s for them all" | tee -a "$A/exits.txt"
  ( export A W stop
  for taught in taught untaught; do for seed in 5 6 7; do for arm in count head; do echo "$arm $seed $taught"; done; done; done |
    xargs -P "$many" -L 1 sh -c \
    'left=$((stop - $(date +%s))); if [ "$left" -lt 600 ]; then echo "EXIT pay-$0-$1-$2 not begun: no time left" >> "$A/exits.txt"; exit 0; fi
     cd "$W/$0/kernel" || exit 0
     timeout -k 30 "$left" "$W/bin-$0/payment_weighs" "$1" 60 37 "$2" "$(( (left - 300) / 60 ))" > "$A/pay/$0-$2-$1.txt" 2>&1; echo "EXIT pay-$0-$1-$2 $?" >> "$A/exits.txt"' )
  # Worlds that did not live all 37 months are not set beside each other as equals: say so before the table.
  grep -H "no time left" "$A"/pay/*.txt | tee -a "$A/exits.txt"
  "$W/bin-head/payment_weighs" table "$A"/pay/count-taught-*.txt -- "$A"/pay/head-taught-*.txt > "$A/pay/table.out" 2>&1
  echo "EXIT pay-table $?" | tee -a "$A/exits.txt"; cat "$A/pay/table.out"
  # What else was bought, side by side: the second step takes terms away.
  echo "## purchases of everything else"
  # By side and seed: how many in all, for firewood, for a tool; then what the rule of the second step says of the three.
  for f in "$A"/pay/*.txt; do awk -v f="$(basename "$f" .txt)" '/^  sold [0-9]+:/ && !/of later:good\/garment for/ {sub(":", "", $2); n += $2
    if (/for [0-9.]+ of core:good\/firewood/) w += $2; if (/for [0-9.]+ of core:good\/(sickle|axe|hoe|spear|quern)/) t += $2}
    END {print f, n + 0, w + 0, t + 0}' "$f"; done | tee "$A/pay/others.txt"
  awk '$1 ~ /^count-taught-/ {sub("count-taught-", "", $1); b[$1] = $2} $1 ~ /^head-taught-/ {sub("head-taught-", "", $1); h[$1] = $2}
    END {for (s in b) if (s in h) {n++; if (2 * h[s] < b[s]) bad++}
      if (n < 3) print "purchases of everything else, by the rule: nothing is said of", n + 0, "pairs"
      else print "purchases of everything else, by the rule:", (bad == n ? "HARMFUL: more than halved in every taught seed. Hold it." : "not harmful: more than halved in " bad + 0 " of " n)}' "$A/pay/others.txt" | tee -a "$A/exits.txt"
  # Untaught: no rule is read of them; whether anything is refused and sold for its weight in a world left alone.
  grep -h "^SUMS" "$A"/pay/*-untaught-*.txt
fi
cat "$A/exits.txt"; git worktree prune; echo "$SECONDS s in all"
