# Diagnostic (scratch, never merged): what the mends of claude/why-slower give back over fifty years, and whether they
# change any life. Run it on tce-ci-node1, one job at a time, as the two dashboards it is read against were:
#   release 8ee68be6 (run 52836732233): worlds 1 to 5 took 7974 7103 5785 10754 3935 s
#   batch 1231b a81c6fe7 (run 52871563449): 12145 12163 10303 15182 6583 s
# The steps, their order and the identity are the batch's own, so nothing else on the machine differs that we choose.
#
# THE RULE, written before the run:
#   1. SAME LIVES. Every world's record in dashboard.json but its seconds, identity and saves is the batch's own, by hash
#      ("same" five times). One "DIFFERS" and a life was changed, by the join of 1231c or by these mends (held here
#      by two digests of a year against 1231c): run e806f2b8 the same way to tell which, and take nothing on till then.
#   2. FASTER. The batch's five worlds took 56,376 s, 1.59 times the release's 35,551 s. They must take less now. At most 1.35
#      times the release's (48,000 s) lets the batch go on for speed. How far it falls was NOT foreseen: three quiet days
#      in five of the batch's own saves came to 0.98, 1.47, 1.61, 1.65 and 3.46 times the release's instructions. Above 1.35 look first at
#      ways for carts and the walking fields made to weigh a cart (world 1), then the first weighing of a mill (claude/mill-weighing).
#   3. SAVES. Every world's last save loads (the batch's own did not: "names a plan by a missing law").
# Read the lines from "READ" on, never the job's colour.
set +e; export CARGO_TERM_COLOR=never
head=f5434a8e329730130eed6a9b7e44b404d6c2c515
uptime; nproc; ps -eo etime,time,args --sort=-time | head -8 | cut -c1-120
git fetch --no-tags origin claude/why-slower; git checkout --detach "$head" || exit 1
cd kernel || exit 1
cargo build --locked --release -p civ-host || exit 1
cargo build --locked --release -p civ-sim --example bench_village || exit 1
mkdir -p "$RUNNER_TEMP/saves"
target/release/civ-host notables --json "$RUNNER_TEMP/notables.json"
target/release/civ-host dashboard --identity 3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c3c --keep-saves "$RUNNER_TEMP/saves" --keep-from 44 --json "$RUNNER_TEMP/dashboard.json"
echo "READ"
was=(fc1fc1f60a8d580b 7cfce716175c32d7 c92690e2a3673206 fccd484699a6f2ef 3ae772bffd09f25d ); w=0
for h in "${was[@]}"; do
  now=$(jq -cS ".worlds[$w]|del(.seconds,.identity,.saves)" "$RUNNER_TEMP/dashboard.json" | sha256sum | cut -c1-16)
  [ "$now" = "$h" ] && say=same || say=DIFFERS
  echo "world $((w + 1)): $say; $(jq ".worlds[$w].seconds" "$RUNNER_TEMP/dashboard.json") s"; w=$((w + 1))
done
jq '[.worlds[].seconds]|add|{seconds:., of_release:(./35551), of_batch:(./56376)}' "$RUNNER_TEMP/dashboard.json"
for d in "$RUNNER_TEMP"/saves/dashboard-*/; do
  f=$(ls "$d"*.tcesave | tail -1); target/release/examples/bench_village --load "$f" --days 1 --max > /dev/null 2> e.txt; echo "loads $f: exit $? $(grep Malformed e.txt)"
done
