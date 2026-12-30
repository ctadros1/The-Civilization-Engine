# Laws that nobody came to, and landmarks that no flood makes wrong, checked against the code

Written 2026-12-24 by a read-only pass over claude/batch-1224d (b9fce7cc): a reader for each piece
and a sceptic for each reader. Two saved worlds were decoded; nothing was built or run. The
sceptic's verdict stands over the reader's.

## LAWS1. Laws that nobody came to

**Built 2026-12-24** as the sceptic's verdict asks, on `claude/everyone-may-come`; what was read before
and after, and what is left, in plan §7, "Slice LAWS1". The review after a town-wide gathering is
dear (8.3 s at 10,000 people), so a bound was proposed there as a slice of its own, **LAWS2** (built
2026-12-25 without a bound: the cost was judging every decision again for each member, not the number
who weigh). The
election a town's new laws led to was dearer still: word of 655 candidates went round to everyone, 315
MB of saved state and days two to three times as long for a week. That is bounded in the slice: a person
takes in word of 50 candidates at most.

### The sceptic's verdict (stands over the rest)

The diagnosis is right and I would also choose A: ask the four hearth facts at sunset in a
household-resolved day's planning. B reopens Gate C for every evening, C was dropped for good
reason, and D does nothing while 0 come. But I would not land A as the bare two lines. As written,
it does three harmful things. It puts whole villages at the hearth while scoring them as nearly
alone. It puts every comer among those who weigh proposals at the next weekly review, a cost nobody
has measured for a town. And its first test can pass with only the sponsor present. So the slice
should be: (1) the hearth minute; (2) those who attend, poll or petition join the evening's company
pool and keep company, as in a Detailed day; (3) a scene in which word has really gone round,
asserting that the quorum was met, that someone who heard stayed home, and that nobody came who had
not heard, plus the same for a contested poll; (4) before promotion, a reading of the number who
heard, the number who came, body size, laws a year, polity bytes and the weekly review's time, for a
village and for household-resolved towns of 2,000 and 10,000. If the review is dear in a town, bound
who weighs in a separate slice; do not lower the quorum or raise the cost of proposing to hide it.
Size it as a small slice, not a two-line fix. Expect laws to bind, works to begin and saves to grow.
It will not shrink L10's problem. No owner decision is needed for A itself. If the reading shows
towns still failing for want of word, or hamlets ruled by a council of one, those are follow-up
slices on the deepen-later list.

### What the reader had wrong

- In the focused, Detailed settlement 87 % (m10) and 95 % (m11) of members came on average, so a
  village's adult gathering would draw about 8-10 of 11, 26-32 of 34 and 65-80 of 86. **In the
  code:** The 87 % is not a village turnout. I decoded the same two saves by the size of the body
  that sat. In m10's focused settlement 76 of the 78 laws that met a quorum were decided by bodies
  of under 16 members (it now has a seated council of 5); only 2 were decided by the wide body (64
  and 54 of 73, 81 %). m11 has 4 small and 4 wide (93 %). So the village figures rest on six
  gatherings, all in year 0. In m10's other villages the 44 wide gatherings that met a quorum drew
  on average 66 % (village 147, some as low as 21 of 84, 27 of 84, 34 of 101), 75 % (585), 73 %
  (729), 90 % (435) and 91 % (291). Those averages leave out the wide gatherings that missed the
  quorum. About half to nine tenths is the honest range, and 25 % has been grazed. A tester told to
  expect 87-95 % will be misled. The members rule and seat counts are in
  kernel/crates/civ-agents/src/population/polity.rs:2002-2019.
- The quorum hand sums (3, 9, 22, 285: a quarter of the adults) describe what m10's failing laws
  needed. **In the code:** That is only the founding custom
  (content/core/people/early_farmers.toml:674). By the save, 11 of m10's 13 polities now sit as
  councils with quorum_share 0.5. 1,157 of the 2,951 no-quorum laws (39 %) were before bodies of
  under 16 members, and 425 of them before bodies of 1 to 3. There the quorum is half of those
  seated (kernel/crates/civ-agents/src/polity.rs:1841-1843, 1933-1935), so a body of 1 or 2 has a
  quorum of 1. After the mend a sponsor who comes alone can decide the law in those hamlets. The
  brief does not mention this, and it bears on 'passing for people's own reasons'.
- Test 1: call a gathering with propose_for_tests, live past its evening, and assert that the
  decided law has stances. **In the code:** As written it is close to a false proof. In a lived
  world the proposal is made in on_day and the household day is lived after it, at the same midnight
  (kernel/crates/civ-sim/src/lib.rs:2210 on_day, 2272 live_household_days), so word goes round the
  hearth that day. A test calls propose_for_tests after advance_to_midnight, when that midnight's
  household day is already lived (lib.rs:2135-2150). The gathering is for the next day
  (population/polity.rs:5546), and at that midnight people are weighed before the settlement keeps
  company (population/resolution.rs:761-762 against 1031-1036). So only the sponsor and those told
  at home (word_day, population/word.rs:360-430) can have heard. The stances assertion can pass with
  the sponsor alone, on a law that still fails for want of a quorum. The scene must either let a
  review make the proposal, or tell the adults first with hear_of_gatherings_called (word.rs:237),
  and must assert the outcome and the number who came.
- plan_evening's calls at :1005 and :1100: 'after sunset those calls would now see the gathering
  too'. **In the code:** Half wrong. The water call at population/resolution.rs:1005 is made at
  `wake`, sunrise, so it can never see a gathering. Only next_field (:1100), at the minute of the
  repetition, can be after sunset, and it keeps only field candidates of the same activity. The
  conclusion (nothing changes) holds; the check asked for on the water call is empty.
- Unit check: for every day of the year the hearth minute + 15 is no later than the gathering's end,
  'so the two clocks cannot drift apart again'. **In the code:** With the mend that check compares
  sunset + 15 with sunset + 60 (evening_start = sunset - 60, population.rs:5720; end = start + 120).
  It is arithmetic on one expression, true for every latitude and day, so it guards nothing about
  the real calls. The guard has to go through plan_day at the minute live_household_days uses, and
  find an Attend candidate for someone who has heard. It should be written so that a later change of
  either the 60 at resolution.rs:762 or gathering_minutes fails it.
- Saves and midnights may grow by stance and knower rows, plus deciding, elections and works. **In
  the code:** The largest midnight cost is missing. Everyone who came to a decided gathering in the
  last seven days, and everyone who learnt a law then, joins those who weigh proposals at the next
  weekly review (population/polity.rs:4159-4170, chained at :4212). Each of them builds and scores a
  full list of moves (loop from :4518). Today nobody comes in a household-resolved place, so only
  the notables and those something pressed weigh. After the mend a gathering puts most of its comers
  in, which is close to the every-adult setting that ADR-0014 section 4 keeps to small fixtures. A
  town's weekly review has no figure at all (docs/briefs/mill-and-scale-prep.md:772-775). For a town
  of 2,000 that is several hundred deliberators where there were some dozens.

### Left out, and would sink it

- Those who come keep no company in a household day. In a Detailed day, arriving at a gathering,
  poll or petition runs keep_company with those present (population.rs start_work, about
  :8397-8410). In the household day only Socialize is put in `company`
  (population/resolution.rs:948-955). The pool, and so the hearth's quality, is made from that list
  alone (:1031, :1043-1050), while the attended minutes are counted as hearth time (:944). So on an
  evening when most of the village comes, the pool is small or empty and 80 people at one hearth are
  scored as nearly alone. They make no ties, pass on no word, and feel lonelier the next day. The
  fault is dormant today and the mend wakes it, about once a week per village. Mend it in the same
  slice: add those who attended, polled or petitioned to the pool and to keep_company.
- The rule on who weighs proposals (polity.rs:4159-4170) must be read before promotion, with a
  weekly review timed for a household-resolved town of 2,000 and one of 10,000. If it is large,
  decide the bound (for instance the periodic turn already in the code at :4224) as a slice of its
  own. Otherwise the mend works against the shorter-midnight work and the owner's 50,000 to
  1,000,000 people.
- Decided laws of the last year are copied with every stance for each review (decisions_seen,
  polity.rs:3530-3557), and searched by household and by person (:4323, :4334, :5258). A curfew
  looks up a person's stance by walking the list at every weighing (:6552). With empty laws all of
  this cost nothing; with hundreds or thousands of comers it grows with the square of the town.
- Word gets one round at the hearth and one at home before a household day's gathering, because the
  day's company comes after its weighings (resolution.rs:1031 on). A Detailed village also has the
  hearth on the day itself. In a village one round is probably enough (0.6 a contact, 3 companions a
  session: my estimate, not a reading). In a town of 10,000 it may well leave fewer than a quarter
  having heard, so the town would still never govern itself. The reading should record how many had
  heard, not only how many came.
- Councils that nobody sits in are not helped by this mend alone. Seven of m10's thirteen polities
  had fewer seated than seats, four of them none. In the first villages contested elections closed
  with no ballot in 13 of 14, 8 of 10, 2 of 2 and 5 of 5 cases, which the poll part of the mend may
  help. In the hamlets elections mostly end with nobody standing. So the poll scene is as important
  as the gathering scene.
- Laws passed begin works at once: crossings, wells, banks, sewers, palisades, buildings, street
  lamps (polity.rs:6117-6190). In household-resolved worlds these would start in several villages in
  the first weeks after a load of an old save. Read labour and food on an old m10 save lived on, not
  only on a fresh world.
- The rounding of shares can still hide a dead result. Attend is one of several options over about
  three hours of evening, capped at one and rounded by largest remainder (resolution.rs whole_counts
  and shares). The scene must require more comers than the quorum among people who heard, with at
  least one who heard and stayed away, or a 'mended' day may round to the same answer for everyone.
- What would make it look built and change nothing: a scene that passes with only the sponsor
  present; a unit check on sunset arithmetic; and a before-and-after table that counts laws and not
  the number who heard, the number who came and the size of the body.
- Not checked by me: nothing was built or run; the turnout after the mend, the cost of a review with
  many deliberators, Gate C and the dashboards are unmeasured; whether the wide gatherings that met
  a quorum out of focus happened while a village was held Detailed for a move, band or fire I also
  did not confirm.

### State (as the reader had it)

Yes. It is a plain fault with a mend of about two lines: no save number, no content change, nothing
for the owner to decide. The code shows the cause and two saved worlds bear it out. The fault is in
the household-resolved day. The quorum is not at fault, no content value is, and people are not
choosing to stay home. The evening of a household-resolved day is weighed at sunset + 60, which is
the minute the gathering ends, so nobody there can come and no quorum can be met at any size.

### Decision (as the reader had it)

No owner decision is needed: the mend makes true what ADR-0032's DH amendment already says. The
builder's choice is:
(A) In a household-resolved day's planning, ask the four hearth facts at sunset, when that day's
evening part begins. All else is still weighed at sunset + 60.
(B) Move the whole evening weighing to sunset. This changes every household evening and reopens the
DI amendment and Gate C.
(C) Hold a settlement Detailed for each gathering. ADR-0032's DH amendment dropped this.
(D) Lower the quorum. This does nothing, since 0 come.
Recommended: A. It is the cheapest, it leaves evenings with nothing sitting as they are, and it
writes in no outcome: people still weigh coming by their own stake, regard, company and the rain.

### Can start now (as the reader had them)

- The failing scene and the mend (steps 1 and 2). Of the six running builders, only b06 and b17 have
  committed or uncommitted edits to population.rs, and only b06 to population/resolution.rs. The
  mend touches only population.rs, so expect a small merge at most.
- Correcting the briefs (step 5): words only.
- The 'before' reading needs no build: it was taken from saved worlds and is given under proofs.

### Stale in the spec (as the reader had them)

- docs/briefs/live-scale-slices.md:180 and docs/briefs/wave-f-prep.md:985 and :1103 say 2,987 of
  m10's 3,178 laws and 479 of m11's 484 failed for want of a quorum. Those are all the laws that did
  not pass. Decoded from the two saves: m10 has 191 passed, 21 voted down, 15 tied and 2,951 without
  a quorum (92.9 %). m11 has 5, 1, 2 and 476 (98.3 %). The conclusion stands.
- live-scale-slices.md:180, 'A mend there may remove most of the growth': likely the reverse for
  bytes. In the m10 save a law nobody came to takes about 100 bytes of the polity section, and a
  decided one about 2,600 to 5,800 in the first villages. The mend should cut the number of laws and
  of chronicle entries but make each law 25 to 50 times bigger.
- Any claim that sponsors learn from the failure: they do not when nobody came.
  population/polity.rs:5439 looks for an earlier like law in which the sponsor has a stance row, and
  such a law has no rows. So the same law comes back: in one m10 village 722 failed laws are only 49
  distinct ones, one of them put forward 111 times.
- '16 to 30 laws a year whatever the polity's size': m10's household-resolved villages decide about
  52 a year, one at every weekly review.
- ADR-0032's DH amendment (decisions/0032-resolution-per-settlement.md:207-213) says a
  household-resolved settlement takes part in its polity's decisions. As built it cannot.
- PROJECT_PLAN.md:5593-5620 lists coming to a gathering, poll or petition as lived in a household
  day. None of the tests it names covers one, and I found no such scene in
  civ-sim/tests/resolution.rs.
- The quorum has no research figure to be out of line with: early_farmers.toml:672-674 says so
  itself.
- The task's 'bell or notice': there is neither. Word goes by company at the hearth and at home,
  with one day's notice.

### Steps (as the reader had them)

- 1. Failing scene in civ-sim/tests/resolution.rs: a household-resolved settlement with a gathering
  called by propose_for_tests. Assert that some who heard came, and that those who had not heard or
  are not members did not. Commit it with step 2 so the branch stays green, and show it red first.
- 2. The mend, in decide() in population.rs: `let hearth_minute = if self.planning {
  minute.min(sun.1) } else { minute };`, passed to gathering_facts, sitting_facts, petition_facts
  and poll_facts only. No new field is needed: `planning` is set only in plan_day. The sunrise and
  noon weighings stay before the gathering opens, so only the evening one changes. Add a note to
  ADR-0032 and an entry in PROJECT_PLAN.md section 9.
- 3. The same scene for a contested poll, a petition and a forum sitting, plus the day-of-year check
  on the two clocks (see proofs).
- 4. Reading, on the homelab: one m10-like world before and after. Per settlement: laws a year,
  share that came, laws nobody came to, how many had heard by the evening, polity bytes a year,
  midnight time. Then the dashboards and Gate C. Record it before promoting.
- 5. Correct the two briefs. L10's bound on ended laws comes after this mend and is sized on its
  reading.
- 6. Only if step 4 still shows the same law put forward week after week: let a sponsor learn how
  their own proposal ended though absent (`|| l.sponsor == d` at population/polity.rs:5439). This
  changes Detailed worlds too, so it is a slice of its own.
- Deepen later: the hour of the gathering before sunset; a keyed draw in place of rounding by
  largest remainder for once-an-evening choices; longer notice, criers or bells for towns;
  ADR-0046's option C (proposing by how many moves there are), which still awaits its own review.

### Touchpoints (as the reader had them)

- /home/user/tce-mig/kernel/crates/civ-agents/src/population.rs:5712-5726 (minute, evening_start),
  :5870-5880 (the four calls), :912 (`planning`)
- /home/user/tce-mig/kernel/crates/civ-agents/src/population/resolution.rs:757-762 (weighings at
  noon and sunset + 60), :1067 (plan_evening), :1119 (plan_day): read only
- /home/user/tce-mig/kernel/crates/civ-agents/src/population/polity.rs:1387 (LEAST_SITTING_MIN 15),
  :6377-6410 (gathering_facts), :6436 (sitting_facts); population/elections.rs:28 (LEAST_POLL_MIN
  10), :898 (poll_facts); population/faction.rs about :1968-2005 (petition_facts): read only
- /home/user/tce-mig/content/core/people/early_farmers.toml:671 (gathering_minutes 120): not changed
- /home/user/tce-mig/kernel/crates/civ-sim/tests/resolution.rs: new scenes
- /home/user/tce-mig/decisions/0032-resolution-per-settlement.md, /home/user/tce-mig/PROJECT_PLAN.md
  section 9, /home/user/tce-mig/docs/briefs/live-scale-slices.md:180,
  /home/user/tce-mig/docs/briefs/wave-f-prep.md:985 and :1103
- Step 6 only: population/polity.rs:5439

### Risks (as the reader had them)

- Every household-resolved world will live differently, because levies, watches, offices, councils
  and works by law will at last bind there. Dashboards and Gate C will move. Detailed worlds must
  not.
- Saves and midnights may grow: stance and knower rows for each law, plus deciding, elections and
  works. Hand estimate for a village of 150: from about 5 KB of laws a year in the polity section to
  60 KB or more.
- The household day shares hours by largest remainder with no draw, so a small wish to go could
  round to nobody or to everybody alike. The scene should print the share that came.
- Word in a town of 2,000 may not reach enough people in one day's notice, so a thin gathering there
  could be honest. Unmeasured.
- plan_evening is also called at :1005 and :1100 for water and the next field. After sunset those
  calls would now see the gathering too. They look for one kind of candidate, so nothing should
  change, but check it.
- Attending, polling and petitioning on one evening may crowd a short evening.
- Merge with b06 and b17 in population.rs.

### Proofs (as the reader had them)

- Already read, before any change (saves decoded, nothing built). m10 at year 15.2: nobody at all
  came to 2,931 of its 2,951 no-quorum laws. m11 at year 2.2: nobody came to any of its 476, all in
  the five settlements out of focus. In the focused, Detailed settlement of the same worlds, 78 of
  82 laws (m10) and all 8 (m11) had a quorum, and 87 % and 95 % of members came on average. In m10's
  other villages, the few laws that did meet a quorum drew 75 to 85 %.
- Hand sums, taking adults as about 57 % of people. 20 people: 11 adults, quorum 3. 60: 34, quorum
  9. 150: 86, quorum 22. 2,000: 1,140, quorum 285. Comers in a Detailed day at the 75 to 95 % seen
  above: about 8-10, 26-32 and 65-80; for 2,000 there is no measurement. Comers in a
  household-resolved day: 0 in every case, since sunset + 60 + 15 is past the end at sunset + 60.
- Scene, red without the change: a called gathering in a household-resolved settlement has comers.
- Scenes, red without the change: ballots cast, petition joined and forum attended in a
  household-resolved day.
- Unit check over every day of the year: the evening's hearth minute + 15 is no later than the
  gathering's end, so the two clocks cannot drift apart again.
- Unchanged: digests of Detailed worlds, and of household-resolved days on which nothing sits, equal
  before and after.
- After, in the m10-like world: laws nobody came to become rare, turnout nears the Detailed
  settlement's, and laws a village-year fall below 52. These are readings to record, not targets to
  tune to.

### What held under attack

- The cause. live_household_days weighs at sunrise, noon and sunset + 60
  (population/resolution.rs:753-762). A gathering sits from sunset - 60 for 120 minutes
  (population.rs:5720; early_farmers.toml:671). gathering_facts and sitting_facts refuse once minute
  + 15 is past the end (population/polity.rs:1387, 6377-6455), petitions likewise
  (population/faction.rs, petition_facts), and polls at minute + 10 (population/elections.rs:28 and
  about :898). So in a household-resolved day none of the four can be offered. With no fact there is
  no candidate (decide.rs:2202-2206).
- It has never worked. ADR-0032's DH amendment (2026-10-20) says coming is a block. At that date the
  day was weighed once at sunrise, and DI moved the evening to sunset + 60. Neither minute falls
  inside the window, so 'not true until now' is fair.
- The saved evidence. I re-ran the scout's decoders and my own on both saves: m10 passed 191, voted
  down 21, tied 15, no quorum 2,951, of which nobody came to 2,931. m11 5, 1, 2 and 476, with nobody
  at any of the 476. The briefs' 2,987 and 479 are indeed all the laws that did not pass.
- Sponsors do not learn when nobody comes: the search at population/polity.rs:5439 wants a stance
  row of their own. Village 147 has 722 failed laws of 49 kinds, one put forward 111 times, and
  about 52 a year.
- Byte sizes: about 100 B for a law nobody came to, 2,600 to 5,800 B for a decided one in the five
  first villages out of focus. The correction to 'a mend may remove most of the growth' stands.
- `planning` is set only in plan_day (population/resolution.rs:1119-1123), so the mend cannot reach
  a Detailed day. With it, minute = sunset gives a 60 minute sitting. Attend, Poll and Petition are
  shared once a day (resolution.rs:140-182) and enact counts the arrival (resolution.rs:1224-1229)
  dated that day, so the later steps do work.
- The household day has no other bar to coming: the options' walk, the once-a-day cap and the curfew
  exemption for Attend (population.rs:7360-7378) all let it through.
- The quorum has no research figure: early_farmers.toml:672-674 says so. ADR-0046 option C still
  awaits its review (decisions/0046, lines 167-168).
- Builders: only b06 and b17 change population.rs, and only b06 changes resolution.rs. None of their
  hunks is near population.rs:5712-5880, so the merge is small.
- No scene in civ-sim/tests/resolution.rs covers a gathering, poll, petition or sitting.

### Not checked

- Nothing was built or run. The mend, its turnout and its cost are reasoned from the code.
- How far word spreads in a household-resolved settlement by the evening, and any turnout in a town
  of 2,000.
- The 20 m10 laws where some came but too few, and the household-resolved villages' laws that did
  pass. I think those places were held Detailed for a band or a fire at the time, but did not
  confirm it.
- How much this fault explains empty councils. Ten of m10's elections ended because nobody polled,
  all in two villages out of focus; about 370 of some 650 ended because nobody stood, mostly in
  places of 1 to 3 adults. That looks like a separate cause and deserves its own look.
- Some Detailed coast worlds in old smoke logs also show many no-quorum laws. The one whose commit I
  traced lacks the 2026-11-18 council fix (06d020e4), as does main; I did not trace the others.
- One saved town of 10,000 (5,899 adults) has a single law nobody came to. I did not establish which
  day mode it was in then.
- Whether Gate C or the dashboards move, and by how much.
- Builders' worktrees were only listed for changed files, not read.
- I wrote two small read-only decoding scripts, q.py and e.py, to
  /tmp/claude-0/-home-user/bd5ef89e-7e5f-5d80-b6eb-89b55275d9a4/scratchpad/quorum. Nothing in any
  worktree was changed.

## L05a. Landmarks on the fastest ground

**Built 2026-12-25 in the sceptic's order, steps 1 to 4** (PROJECT_PLAN.md §7, "slice L05a"). The helper
is left for after B06, and the homelab's paired wet year is still to be read.

### The sceptic's verdict (stands over the rest)

Agree with A: landmarks on the fastest ground there can be, today's water still ruling every step. I
tried to break the bound by reading the code and could not. B only hides the wait, and C leaves
cut-off places slow and builds again for every gate. I would change five things.

1. ORDER. First a build counter and the base reading. Then cut-off places known at once, then the
  fastest ground, with a paired wet year straight after as a point where it may be sent back. The
  trim and the smaller scratch are exact, and can go in before or beside these. The helper comes
  last, after b06 has landed and in agreed order with L02. Most of the gain is in the fastest
  ground: about four builds in four days become one.

2. SPARES. Under the new key they would almost never be taken up, so keeping them adds a rule and up
  to 0.7 GB for nothing. Drop them in the same commit that makes them useless. The brief kept them
  because they were a cure for daily rebuilding, which is then gone.

3. CUT-OFF PLACES. Try the fill from both ends before a table of labels for the whole map. It is
  coarser and keeps nothing.

4. RECORD. Amend the entry of 2026-11-20 in the plan openly: the owner's water rule stands, and only
  the search aid is no longer laid again. Correct PROJECT_PLAN.md:19475. Do not write that the plan
  had already decided the method.

5. CLAIM. Say that it removes the 14 to 21 s stops and cuts landmarks from 956 to about 239 MB. Do
  not say that no event passes 250 ms, since travel fields and the midnight remain.

What could still go wrong with A: searches on flooded days may look at many more cells, and nobody
has measured that. If the paired year shows walks lost between places that do join, let those
searches run on past the budget rather than going back to daily rebuilding.

Not checked: nothing was built or run. I did not read the train and boat routing, the ADRs beyond
the passages on landmarks and threads, or the prep pages beyond the landmark and walking-grid parts.

### What the reader had wrong

- Commit 2 (less scratch) MUST come before commit 4, or building on a second grid empties the step
  table the day's searches use. **In the code:** Only a matter of speed, and a small one. The table
  is kept for one grid per thread (kernel/crates/civ-world/src/nav.rs:1063, StepSpeeds::ready about
  540) and is already emptied on every day whose flood changes the ground, since the new grid has a
  new id (nav.rs:828 keeps the old id only when nothing changed). After commit 4 the extra emptying
  happens about once a month. After commit 5 the build runs on another thread with its own table.
  Commit 2 is worth doing for memory, but it need not hold up commits 3 and 4, which cure the stop.
- The plan already decided A (2026-12-24). **In the code:** PROJECT_PLAN.md:20360 decides only that
  landmarks are mended before larger maps are offered. It does not name the way. The way is in
  docs/briefs/live-scale-slices.md:91-93, which calls it the sceptic's inference and says it must
  first be shown by a test against true times. The recorded answer of the owner still reads 'the
  walking ground and its landmarks stay laid again for each day's flood depths'
  (PROJECT_PLAN.md:19869), and :14355 says the speed pass waits on that choice. The owner's own
  words there are only about walkability, so A is within them, but a §9 entry amending :19869 is
  part of the work and not a courtesy.
- Proof 4c: a deck falls, the world is saved in flood and loaded, both live ten days with equal
  sections. It must fail when the key leaves out fallen decks. **In the code:** It will often pass
  with the fault in place. Landmarks built with a deck that has since fallen are still true lower
  bounds, so only equal-time ties and searches near the budget can differ (nav.rs search 1231-1300).
  Ten days may show neither. Compare the key and the landmark tables themselves in the running and
  the loaded world, bit for bit. Keep the ten days as a second check.
- Commit 3 is expected to move nothing in most worlds. **In the code:** This is a guess, and the
  code speaks against it on large maps. Asked a second time about a pair kept as 'no route',
  route_today searches again without landmarks and up to 600,000 cells
  (kernel/crates/civ-agents/src/population/giving_up.rs:812-828). On a 2,048 map (4.2 million cells)
  that ends as Unknown whenever the start's side is larger than the budget. Commit 3 turns this into
  'no route'. The answer reaches households giving up (:447, :1023), and founding, moving and market
  through walk_today (founding.rs:764, moving.rs:119 and 144, market.rs:1227). Declare it as a
  change, count how often the answer differs, and do not promise equal digests.
- With the helper, a search never goes on without landmarks: the first search always waits. **In the
  code:** Not true of all readers as the code stands. route_read_only uses landmarks only if they
  are already built, and otherwise searches without them (population.rs:8045-8055, called from
  giving_up.rs:1017). With a helper its answer would depend on when the helper finished. It feeds
  only the seed probe's report, which no decision reads, but the report would no longer repeat. It
  takes &self, so waiting there, and keeping commit 3's labels there, needs a cell or lock that the
  steps do not mention.
- Take the base reading on a quiet machine, and hold it against 20.7, 17.6, 15.9 and 14.1 s. **In
  the code:** Those wall times were taken at a load of 10.8 to 12 on 4 processors (scratchpad
  l01/aged-all.txt, the header and DAY lines). A quiet machine would show a much shorter hold with
  no code changed. The scout's own proof line asks for 'a like load', which contradicts step 0.
  Judge by builds counted, by CPU on the other threads (12.8, 10.4, 8.8 and 9.0 s) and by landmark
  bytes. Wall time only beside those.
- READY NOW: no breadth slice has to land first. **In the code:** True of commits 1 to 4. Commit 5
  is not free. It changes kernel/crates/civ-host/src/engine.rs and kernel/crates/civ-sim/src/lib.rs.
  b06 already changes both, and also population.rs and ward.rs (git diff
  b9fce7cc...claude/trying-and-pace). L02 names engine.rs and civ-sim lib.rs as its files too
  (live-scale-slices.md:56). Commit 5 should wait for b06 and be ordered with L02.

### Left out, and would sink it

- THE CLOCK WILL STILL STOP FOR SECONDS on days the ground changes. Floods still drop the travel
  fields (population.rs:3208) and each is worked out again on the main thread. In the aged run the
  midnight's 'prospect' took 1.8, 0.8 and 2.8 s of CPU on the first three nights and 0.003 s on the
  fourth. In the paired household run the next day then needed no landmark build. That this follows
  changed ground is my inference. On 4,096 cells wave-f-prep.md:1483 counts 30 to 45 fields in a
  morning. So L05a removes the 14 to 21 s and does not meet 250 ms. Say so at landing, or it will
  read as done.
- A DECK THAT OPENS IN THE DAYTIME gives the helper no lead. The next walker waits for a whole
  build, 9 to 13 s of CPU on 2,048 cells and 40 to 60 on 4,096. The steps say only that another job
  starts. It is rare, but it is the one full stop left between surveys: count it and record it.
- A STOP RULE FOR LOOSER BOUNDS. Nobody knows how many more cells flooded-day searches look at. On a
  map wet for months, rebuilding less could be paid back in slower searches on the engine thread.
  Run the old branch's harness, or its counters carried forward, on a wet seed right after commits 3
  and 4 and before the helper. Fix beforehand what would send it back: any new search that gives up
  although its ends join, or more main-thread CPU a day than the build saved.
- ADR-0028 §3 ALREADY SETS THE CONTRACT for helper threads and is not cited: a private, bounded
  pool; pure work only; results never keyed by worker or wall time; equal digests at 1, 2, 4 and 8
  workers. Commit 5 must meet it or amend it. Four landmark threads beside the engine on a 4-core
  machine also need a figure.
- THE LABELS HAVE NO HOME AND NO PRICE ON 4,096 CELLS. They must fall with every change of ground,
  survive a refresh that changed nothing (nav.rs:828), and be reachable from &self. At 16.8 million
  cells they are 64 MB and perhaps half a second on the main thread (my estimate). A cheaper form to
  try first: once a search has looked at 20,000 cells, fill outwards from both ends in turn. If one
  side runs out, they are not joined, at about twice the cost of the smaller side, with nothing
  kept.
- THREE TRAPS IN THE SMALLER BUFFER of commit 2. A search that stops early leaves tentative times
  that must not be copied out. Walkable cells not reached at the cap are written as minus the
  stopping time. Unwalkable cells not reached in reverse stay infinite (nav.rs fill_area 1614-1705).
  The bit-equal test must include a search that stops at the cap and one that ends early beside
  water.
- CHECK THE KEY WHERE LANDMARKS ARE USED, not only in sync_routes, which returns early when the
  route revision is unchanged (population.rs:3173).
- TEST WORLDS WITH AN EDITED MAP. map_mut_for_tests changes the map but leaves the walking grid as
  made. A fastest ground laid from the edited map would then not match the grid the search walks.
  Let the grid keep what the fastest ground needs, or have the debug check fail loudly there.
- LATER SLICES CAN BREAK THE BOUND SILENTLY: anything that opens or quickens ground between surveys
  (a road laid, a river dammed or turned, land raised). Put the rule in a comment beside
  with_decks_and_flood and keep the debug check on in every test. ADR-0028 §4 already asks for a
  test with a way faster than any trail.
- LOADING WILL TAKE LONGER by a whole build when it is done on the loading thread: 9 to 13 s of CPU
  now, more on 4,096. That is better than a stopped clock, but the page should say what it is doing.

### State (as the reader had it)

READY NOW. No breadth slice has to land first.

THE BOUND HOLDS. A landmark bound is d(L,t) - d(L,v) or d(v,L) - d(t,L), with both times taken on
one ground (nav.rs:200-233). On that ground it is at most d(v,t), by the triangle inequality. If
every step today takes at least as long as on that ground, d_today(v,t) >= d_fast(v,t) >= the bound.
A flood raises only the true time, never the bound. PROJECT_PLAN.md:19475 ("not a safe bound where a
flood slows a step") is wrong. What would break it is a step FASTER than on the built ground, or
mixing times from two grounds.

THE GRID KEEPS THE ORDER, cell by cell:
- A ford needs its MEAN flow and today's flow both at or under the limit (nav.rs:749-767).
- Flood depth only lowers a cell, barriers only take a minimum, and decks take a maximum after
  floods.
- step_ground (863) and step seconds never get faster when a cell gets slower.
- The rounding margin SURE (178) serves as before.

So `NavGrid::with_decks(map, params, decks)` already IS the fastest ground: mean flows, no flood, no
barriers.

It was already half built. Branch origin/claude/dry-landmarks-diag (9ceed6db, bf2e07a6, 4f4f010d)
has the change behind a switch, a 400-pair test and a harness. I found no result for it in the plan.

### Decision (as the reader had it)

CHOICE: may landmarks stay as built while floods come and go? On 2026-11-20 the owner said
walkability stays daily, and the plan records it as "the walking ground AND ITS LANDMARKS stay laid
again for each day's flood depths" (PROJECT_PLAN.md:19869). The reason given was only that a flooded
route must not stay usable, nor a reopened one stay blocked.

- (A) Landmarks on the fastest ground, with a test that knows a cut-off place at once. Today's water
  still governs every step, every route time and every closed way.
- (B) Keep exact daily landmarks and only build them on a helper. On a wet 4,096 map a build is 40
  to 60 CPU s (wave-f-prep's arithmetic), so the first walker still waits.
- (C) Land the old branch as it is. It lays a second grid at every flood refresh, builds again when
  a gate moves, and lets searches for cut-off places run to the budget.

RECOMMEND A. It meets the owner's reason in full and removes the rebuild instead of hiding it. The
plan already decided it (2026-12-24). Tell the owner in one line that it changes the wording of
2026-11-20 but not the water rule.

### Can start now (as the reader had them)

- Commits 1 and 2 (exact): kernel/crates/civ-world/src/nav.rs only. No running builder's branch
  (b06, b17, f01, l02a, mid1) changes that file
- Commit 3 (places known to be cut off): nav.rs, population.rs route_between and route_read_only,
  population/giving_up.rs route_today
- Commit 4 (fastest ground): b06 and b17 also change population.rs, but in other hunks. The nearest
  are b06's struct fields at 882-920, beside `landmarks` at 850
- With no code: a base reading of the aged save, which is still in the session scratchpad at
  live-measure/sm11/g0000000001-manual.tcesave. Run it before commit 1, on a quiet machine

### Stale in the spec (as the reader had them)

- PROJECT_PLAN.md:19475: dry-ground landmarks are 'not a safe bound where a flood slows a step'.
  Wrong, as argued under `ready`. Its other point stands: ties and the budget do depend on landmarks
- PROJECT_PLAN.md:14681 names `exp/dry-landmarks` as in hand. The branch is
  origin/claude/dry-landmarks-diag. GitHub lists 0 workflow runs for it
- Brief: 'only a survey or a new deck builds them again'. That is enough for the bound. It is not
  enough for a loaded world to go on alike: landmarks are not saved, so after a deck FALLS a loaded
  world would build without it while the running one kept it. The key must be the whole set of open
  decks
- Brief: 'fords open'. This must mean fords whose mean flow is within the limit, as the grid has it
  (nav.rs:750). Rivers over it never open
- Brief's proof 'every digest equal over 60 days' fits commits 1, 2 and 5 only. Commit 4 moves
  digests, and commit 3 may
- Brief's Files list (nav.rs, civ-land/src/lib.rs) is short. It needs civ-agents population.rs,
  giving_up.rs and memory.rs, civ-sim/src/lib.rs, and civ-host engine.rs. civ-land's lib.rs is only
  for the hunt's copied block, a separate matter
- 'Spare sets stay as they are': the code can stay, but its key must become the deck set. The spares
  then stand nearly idle, because a survey already drops everything (population.rs:3214-3236)
- wave-f-prep's 209 bytes a cell while building leaves out the main thread's StepSpeeds table, 64
  bytes a cell on maps up to 2,048 (nav.rs:1331-1339). There it is 273, about 1.15 GB for a full
  box. 209 is right for 4,096 (about 3.5 GB)
- ADR-0028 §4 still says landmarks are built per region. ADR-0034's amendment (2026-10-22) measured
  that as slower and keeps one set
- ADR-0004:108 and ADR-0034 §1 say landmarks are kept until walking costs change. Both need a line
- Moved lines: sync_routes is population.rs:3171, route_between 8081, refresh_nav
  civ-sim/src/lib.rs:2383, landmarks nav.rs:1314, travel_field 1709

### Steps (as the reader had them)

- 0. BASE READING, no code. Run bench_live on the aged save with the options printed in the first
  line of scratchpad l01/aged-all.txt (year 3, 783 people, 2,048 cells, 4 days at 1x, all Detailed).
- 1. TRIM (exact, nav.rs). After fill_field and at the end of composed, copy the times down to the
  reached cells' box plus one cell, clipped to the old box, and shrink `reached` to its length.
  Times, order and reach_box do not change. If fields still pass 10 MB each, record the shortfall.
- 2. LESS SCRATCH (exact, nav.rs). (a) Drop the pre-pass step_speeds_out in `landmarks` and hand
  step_costs an empty speed table: 64 bytes a cell and main-thread time saved, the same arithmetic.
  (b) Give each worker one reused buffer over the reach (a 4-byte time and a done mark) in place of
  a 12-byte DenseScores over the whole map plus its own `times`. (c) Write each finished search into
  the final table under a lock and reuse the buffer. By arithmetic 273 (209) bytes a cell become
  about 117: 0.5 GB at 2,048 and 2 GB at 4,096. Keep the old body under cfg(test) as the oracle.
  This MUST come before commit 4: with_speeds holds one grid a thread, so building on a second grid
  would empty the table the day's searches use.
- 3. CUT OFF IS KNOWN AT ONCE (declared; expected to move nothing in most worlds). Label the
  walkable cells of today's grid by which can walk to each other. Between walkable cells a step is
  open both ways or neither, since the same corners and the same steepness count, so plain connected
  parts are exact. A walk from a cell nobody can stand in asks the cells it can step to. Work the
  labels out only when a search has expanded some 20,000 cells without arriving, then answer
  Unreachable or search on with the full budget. Use it in route_between, route_read_only and
  route_today's second asking.
- 4. FASTEST GROUND (declared). NavGrid keeps its deck list, and `fastest_ground(map)` is with_decks
  over it. RegionLandmarks is keyed by (survey revision, sorted deck list), and so are the spares.
  Drop digests_read and the reads box; travel fields keep their tile digests. Build from ctx.nav's
  decks, not the land's: inside the event where a deck falls the grid still has it, and landmarks
  without it would be too high. Count builds in route_counts. A debug check holds that no cell today
  is faster than the built ground.
- 5. ON A HELPER (exact against 4). The host's loading thread builds after persist::load. The
  month's survey starts a thread that owns clones of the map's and grid's Arc and a copy of the
  surveyed view. The first search that needs landmarks WAITS for it. A new deck lets a running job
  go and starts another. Tests and Sim::assemble do not start one on load, or every test world would
  pay.
- 6. RECORD. Plan §9 entry, one line each in ADR-0004, ADR-0028 §4 and ADR-0034, the brief, and the
  readings.
- WHAT MUST FALL, from l01/aged-all.txt. Morning holds of 20.7, 17.6, 15.9 and 14.1 s of wall time.
  CPU on other threads (every thread less the main one) of 12.8, 10.4, 8.8 and 9.0 s a day.
  Landmarks at 956 MB after four days. Most memory held, 2,190 MB. TARGET: one build over the four
  days, so days 2 to 4 have under 1 s of CPU on other threads and no landmark hold; landmarks about
  239 MB.
- DEEPEN LATER: two-byte times rounded the safe way (halves the kept table), four landmarks instead
  of eight on large maps, labels mended in place, reached cells as row spans, a graph between places
  (L12), and the hunt's copied block.

### Touchpoints (as the reader had them)

- kernel/crates/civ-world/src/nav.rs: composed 326, StepSpeeds 584, with_decks 719,
  with_decks_and_flood 729, step_ground 863, route_steps and search 1100-1300, landmarks 1314,
  landmark_reach 1421, step_costs 1551, fill_area 1614, travel_field 1709, fill_field 1747
- kernel/crates/civ-agents/src/population.rs: ROUTE_BUDGET 208, RegionLandmarks to digests_read
  222-262, route_counts 842, landmarks field 850, index rebuild 2359, sync_routes 3171,
  route_read_only 8020, route_between 8081
- kernel/crates/civ-agents/src/population/giving_up.rs: route_today 786, above all its second search
  with no landmarks at 813-828
- kernel/crates/civ-agents/src/population/memory.rs:74-78
- kernel/crates/civ-agents/src/population/ward.rs, only if a field is added
- kernel/crates/civ-sim/src/lib.rs: the month's survey 2294, nav_with_decks 2357, refresh_nav 2383
- kernel/crates/civ-host/src/engine.rs:908 (the loading thread)
- Tests: nav.rs tests, civ-sim/tests/crossings.rs (swell_fords, 659) and enclosures.rs, and the test
  and harness of commits 9ceed6db and bf2e07a6 to take over
- Docs: PROJECT_PLAN.md §9, decisions/0004, 0028 and 0034, docs/briefs/live-scale-slices.md
- CAN MAKE A STEP FASTER, and is seen by the grid only through a rebuild: trail wear and kept or
  paved ways, both only at the month's survey (Wear::factor reads the surveyed view, capped at 1,
  paths.rs); a deck that opens
- FASTER THAN YESTERDAY BUT NEVER THAN THE BUILT GROUND: a flood falling, a ford reopening, a gate
  opened, a fence gone or rotted
- NOT IN THE WALKING GRID AT ALL: cleared fields and plants; ice and frozen ground (only digging and
  sowing read them); boats and ferries (composed fields); trains; carts (their own router,
  civ-land/src/carting.rs); a walker's own pace (minutes divided afterwards). Map heights and water
  do not change in play
- ONLY SLOWER OR SHUT: flood depth, a swollen reach, a gate shut, a fence raised, a deck fallen,
  wear fading at a survey
- LEAST FACTS THAT FORCE A REBUILD: the month's survey and the set of open decks. For the bound
  alone, a survey or a deck opened

### Risks (as the reader had them)

- CUT-OFF PLACES, the real danger of commit 4 without commit 3. Today landmarks built on flooded
  ground show a cut-off place at once. On the fastest ground the bound stays finite, so the search
  sweeps everything it can reach, up to 600,000 cells for each pair of cells. Ending on the budget
  is not the same answer: route_today then says Unknown, not no route, and a household's move is
  held instead of dropped (giving_up.rs:447, 810)
- A fault that exists today: route_today searches again without landmarks for a route kept as none,
  and can answer Unknown where its first answer was no route. So the answer depends on whether the
  pair was asked before, and a loaded world with an empty cache can differ. Commit 3 mends it
- Reachable places on flooded days: bounds are looser where a ford on the trail is shut, so more
  cells are looked at and a few searches may newly hit the budget and lose a route. Count them. If
  any appear once the ends are known to join, let those searches run on
- Ties: another equally fast route may be walked, which wears other cells and moves digests once.
  Times can differ in the last places: the old branch's test allows 1 part in 10,000, where today's
  same-ground test asks for equality
- A helper can change an outcome only if a search goes on without it, if it reads live state, or if
  its job was for another survey or deck set. Always wait, own the inputs, check the key
- The first of a month still builds. If household days run just after the survey (L06.3), the helper
  has no lead and they wait
- A build and an autosave at a month's end raise memory together
- Other morning costs stay: travel fields and routes are still dropped by floods. The aged run also
  shows a 0.95 s CPU step at 06:17 on day 1 that is not the landmark hold. L05a's 'no event over 250
  ms' will probably still fail; say so
- B12's later grid slice edits with_decks_and_flood (wave-d-prep.md:1101)

### Proofs (as the reader had them)

- 1 (fails today): a field's kept box is no wider than its reached cells plus one each way. Beside
  it, seconds_to, cells, within_by_cell, reach_box and composed equal an untrimmed copy on random
  ground, map edges included. 60-day digests equal on village500 and ten60
- 2: all sixteen tables bit-equal to the old body's on random hills, lakes, trails, islands, areas
  whose searches stop at their cap, and a reach smaller than the map. 60-day digests equal. The gain
  is the bench's most memory held; no unit test fails without it
- 3 (fails today): a river in flood splits a map and the budget is smaller than the near bank. Today
  the answer is BudgetExhausted; it must be Unreachable. route_today asked twice gives the same
  answer both times. On random grids with one-way corners and steep steps, the labels agree with a
  full search for every pair, starts in unwalkable cells included
- 4a (fails today): after a survey, fords swell and fall for several days and a gate shuts and
  opens. Landmarks are built once
- 4b: on flooded, gated, decked and worn ground, 400 pairs take the time an unbounded search finds,
  within 1 in 10,000, and the same pairs are unreachable. A deck then opens: a second build, and
  times match again. Break it by keeping the old set after the deck opens; the test must fail
- 4c: a deck falls in mid-month, the world is saved in flood and loaded, and both live ten days with
  equal sections. It must fail when the key leaves out fallen decks
- 4d: a paired run of the aged save and of a wet seed (3 or 4), a year each with and without:
  builds, seconds, cells searched, searches that gave up although the ends join, people, moves,
  hunger
- 5: the same world with no helper, with one, and with one made to sleep gives equal digests, in
  mid-build saves too. With the sleep, a search is seen to wait
- ALL: the aged bench of step 0 repeated on the same machine at a like load, against the figures
  under `steps`

### What held under attack

- THE BOUND HOLDS. Built ground is max(mean ground, deck). Today's is min(max(min(today's fords,
  flood), deck), barrier), which can never be more: a ford needs both its mean and today's flow
  under the limit (nav.rs:749-767), flood only lowers (770-776), decks take the maximum (780),
  barriers the minimum (700). step_ground (862-871) and the seconds of a step keep that order.
  PROJECT_PLAN.md:19475 is wrong on this point.
- NOTHING ELSE FASTER WAS FOUND. Wear::factor reads only the surveyed view, 0 to 1 (paths.rs factor
  and survey), and in play the only survey is the monthly one (civ-sim/src/lib.rs:2294). The map is
  changed only by a test hook (lib.rs:1683). Extra river flow, ditches and the observer's river rise
  cannot open a ford whose mean is over the limit.
- READ THE DECKS FROM THE GRID, NOT THE LAND. refresh_nav runs only after the event (lib.rs:2341),
  so inside the event the grid still has a fallen deck. Landmarks without it would be too high.
- THE KEY MUST BE THE WHOLE SET OF OPEN DECKS. Landmarks are not saved and are dropped on load
  (population.rs:2359). The walked area comes from the surveyed view, which is saved (paths.rs
  walked_area), so survey plus decks is a function of saved state.
- CUT-OFF PLACES ARE THE REAL DANGER of commit 4 alone. Today an infinite landmark time ends such a
  search at once (nav.rs bound, and the is_finite test in search). On the fastest ground it would
  sweep up to 600,000 cells (population.rs:208) and answer Unknown, which holds a move
  (giving_up.rs:447, 810). start_walk and cut_off_from treat both endings alike, so for them it
  costs only time.
- PLAIN CONNECTED PARTS ARE EXACT between walkable cells. The diagonal rule reads the same two
  corner cells both ways (nav.rs:862-871) and steepness is tested by its size alone (903). A start
  in an unwalkable cell must ask its neighbours, as the scout says.
- THE MEMORY SUMS. Table 64, step costs 33, four score arrays 48, sixteen result copies 64 and the
  main thread's speeds 64 make 273 bytes a cell, or 209 above 2,048 cells a side (nav.rs:1314-1400,
  1551; DENSE_SCORES_MAX_CELLS). About 117 after commit 2 follows. Dropping the main-thread pre-pass
  is exact, as shared_speed works out a missing step by the same arithmetic.
- THE TRIM IS EXACT. The box is private to TravelField, and reach_box already clips to the reached
  cells plus one. Fields are 22.5 MB each on 2,048 cells, of which 16.8 MB is the whole map's box.
- THE MORNING STOPS ARE LANDMARK BUILDS, more surely than the scout says. The aged run ends with
  956.3 MB of landmarks, four sets of 239 MB after four days. The household-lived run has 717.2 MB,
  three sets, and its fourth day shows no helper CPU at all (scratchpad l01/aged-all.txt and
  aged-none.txt).
- NO BUILDER IN b06, b17, f01, l02a OR mid1 CHANGES nav.rs, memory.rs or giving_up.rs, by diff
  against b9fce7cc. The branch claude/dry-landmarks-diag has a switch, a 400-pair test and a
  harness, and it does build again when a gate moves. I also found no recorded result, in the plan
  or by a text search of the scratchpad.

### Not checked

- Nothing was compiled or run. Every size after a change is arithmetic from the structures' field
  sizes
- That the four morning holds are landmark builds is inferred by the plan and by me from the CPU on
  other threads and the memory growth. No timer names them. Commit 4's build count will settle it
- How many cells flooded-day searches look at with looser bounds, and whether any newly run out of
  budget. The old branch's harness was made to measure this, and I found no recorded result
- The cost of labelling 4 million cells. I expect about a tenth of a second
- Trimmed field sizes. On 2,048 cells the map's edge already clips the box, so the gain there is
  smaller than on 4,096
- Whether 4 threads or fewer is best on the helper with the engine and publisher running
- Whether the aged save in the scratchpad still loads on the head after the next save number, and
  the machine's load when it is read again
- Worktrees were compared with claude/batch-1224d by diff only. mid1 had no changes yet, so what it
  will touch in civ-sim/src/lib.rs is unknown
- I read only the parts of the wave B to E prep pages that a search for nav.rs, sync_routes and
  landmarks turned up, not those pages whole. mill-and-scale-prep.md and what-machines-cost.md were
  searched in the same way
- The bodies of train and boat routing. I saw only that no call from them uses landmarks
