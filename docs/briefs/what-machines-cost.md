# What machines cost, and what they save

**Status: built 2026-12-24 (slice K01, `claude/what-machines-cost`), a test and this page; no content
is changed.** The table is printed from the loaded content by

```sh
cd kernel && cargo test -p civ-content --profile simcheck --test later -- --nocapture
```

so read it again after any change to content; the figures here are the day's. **Changed 2026-12-25:**
the wagon, the locomotive and the road engine now weigh what they are made of (see the end of "What
the test holds"). Their rows here, and the family counts marked † below, are worked out by hand from
the printed table and wait for the next run; every other figure is as printed. A garment, a
blanket and soap (slice B05) have rows too, as goods a household holds as tools; no hours say their
worth, and their rows are not in the table below, which was printed before them. Soap takes ash, so
ash now has a cost, sorted out of a home's own heap, and leaves the list of what has no way. Every machine a later
slice adds gets its row by itself, and the test fails until the slice says what the machine is for
(`use_of`) and what it expects it to cost (`HELD`).

## The table

```text
WHAT EACH TAKES TO MAKE (kg; earth is stone, clay, brick and lime; wood, ore and coal are what its materials burn and smelt by hand ways)
                          hours no works    iron  copper  timber   earth     wood     ore    coal
atmospheric engine         8570    12366     150     300    1500    3000    29258    7503       0
axe                          15       15       0       0       1       2        0       0       0
blast furnace              5723    10784     200       0    2000   25000    23011    2004       0
converter                 20291    70877    2000       0       0    3000   230000   20000       0
copper axe                   24       24       0       1       1       0       50      20       0
destructor                14799    45151    1200       0     200    8000   138743   12000       0
dynamo                     4462     9521     200     120     100       0    27801    4400       0
fat lamp                      1        1       0       0       0       0        0       0       0
gas burner                    8       20       0       0       0       0       62       5       0
gas engine                 6913    22089     600      30      60       0    70200    6600       0
gas holder                24847    88080    2500       0     500    8000   287503   25001       0
gas retort                 6846    22022     600       0       0    6500    69556    6000       0
hoe                           2        2       0       0       2       0        0       0       0
iron axe                     21       51       1       0       1       0      158      12       0
iron hoe                     14       34       1       0       1       0      107       8       0
iron sickle                   7       17       0       0       0       0       54       4       0
kiln                         70       70       0       0       0     700       50       0       0
lift                      12184        -    1900      60     150       0    48744    8885   10766
oven                         40       40       0       0       0     300       30       0       0
quern                        21       21       0       0       0      30        0       0       0
rolling mill              49995   176462    5000       0    1000    5000   575005   50002       0
rotary quern                 41       41       0       0       2      40        0       0       0
settling tank              2010     2010       0       0       0    6300      797       0       0
sickle                        3        3       0       0       0       0        0       0       0
spear                         3        3       0       0       2       0        0       0       0
telegraph instrument        300      503       8      10       4       0     1320     280       0
tilt hammer                1021     2540      60       0     600     300     6903     601       0
water wheel                 373      374       0       0     600     800        3       1       0
dugout                      315      322       0       0    1300       0        7       3       0
handcart                     46       47       0       0      60       0        0       0       0
locomotive                51644   183168    5200       0       0       0   598000   52000       0
road engine               39918   141090    4000       0       0       0   460000   40000       0
wagon                       174      177       0       0     600       0        2       1       0

A FAMILY'S YEAR: 1009 kg of flour, 382 h hoeing, 356 h reaping, 20 h felling, 0.4 kg of new iron for its tools, 4073 kg carried home, 188 h of light

WHAT EACH SAVES A YEAR (cost with all it needs to work; hours)
                        1: cost   saves   years  lasts  10: cost   saves   years  lasts pays from no works
atmospheric engine      not by hours: it bails flooded pits, by the pit's own water; it turns nothing else yet
axe                          15      78     0.2   10.2        15     782     0.0    1.0         1        1
blast furnace              7118      10   720.0   20.0      7118      99    72.0   20.0        37       70
converter               not by hours: steel, which no hand way makes and no family uses
copper axe                   24       1    15.9   20.0        24      15     1.6    3.1         1        1
destructor                19798      44   446.0   20.0     24632     444    55.5   20.0    nobody   nobody
dynamo                     5372      48   111.4   20.0     10206     482    21.2   20.0        12   nobody
fat lamp                not by hours: light, where there was none
gas burner                43544      42    >999   20.0    150202     419   358.1   20.0    nobody   nobody
gas engine                43605      32    >999   20.0     48439     317   152.9   20.0    nobody   nobody
gas holder                43544      42    >999   20.0    150202     419   358.1   20.0    nobody   nobody
gas retort                43544      42    >999   20.0    150202     419   358.1   20.0    nobody   nobody
hoe                     not by hours: no field is made ready without one
iron axe                     20       1    13.5   20.0        19      15     1.3    6.1         1        2
iron hoe                     13       5     2.4    2.0        13      54     0.2    0.2    nobody   nobody
iron sickle                   7      11     0.6    1.4         7     111     0.1    0.1         1        1
kiln                    not by hours: brick, tile, lime and cement, which no hand way makes
lift                    not by hours: it saves climbing in tall buildings
oven                         40     181     0.2    7.5        40    1814     0.0    0.8         1        1
quern                        21     476     0.0   11.9        42    4761     0.0    2.4         1        1
rolling mill            not by hours: sections and bars of steel, which no family uses
rotary quern                 41     259     0.2   20.0        41    2593     0.0    2.4         1        1
settling tank           not by hours: it cleans a sewer's water: health, not hours
sickle                        3     237     0.0    0.3         3    2374     0.0    0.0         1        1
spear                         3      13     0.2    2.2         3     135     0.0    0.2         1        1
telegraph instrument    not by hours: word sent, which no family's year of farming needs
tilt hammer                1395       2   580.6   20.0      1395      24    58.1   20.0        30       61
water wheel                 373     239     1.6   20.0       373    2387     0.2   20.0         1        1
dugout                      315      11    28.4   12.0       315      60     5.3   12.0         4        4
handcart                     46      57     0.8    8.0        46     565     0.1    8.0         1        1
locomotive                57800      16    >999   20.0     57800     110   523.1   20.0    nobody   nobody
road engine               39918      16    >999   20.0     39918     110   363.8   20.0    nobody   nobody
wagon                      5983      15   394.0   15.0      5983     100    59.7   15.0        42       42

DRIVES SIDE BY SIDE, were each to turn a family's millstones
                           kW  work %    kg/kW    hours    h/kWh  saves 1  years 1 years 10
atmospheric engine        4.0     1.0      112     8570     0.65      198     43.2      4.3
destructor                6.0     5.0      200    14799     0.00      167     88.8      8.9
dynamo                   10.0    80.0       32     4462     0.00        -        -        -
gas engine                3.0    12.0      210     6913     0.39      215    179.8     18.0
water wheel               3.0    30.0        0      373     0.00      239      1.6      0.2
locomotive                7.5     3.0      693    51644     0.22        -        -        -
road engine               6.0     5.0      667    39918     0.13        -        -        -
```

- **hours**: labour to make one from the ground up, wood and ore gathered, charcoal burnt and fires
  fed, by the cheapest way the content allows, with every works at hand (a works' machines counted
  by their wear). **no works**: the same by hand tools, hearths and kilns, the bloomery among them:
  what the first makers pay.
- **1** and **10**: for one family of 4.4 and for ten. **cost** is the machine with all it needs to
  work: the hammer its wheel, the dynamo its wheel and wires, the gas burner its gasworks and main,
  the locomotive its track and wagons. **saves** is hours a year against the best way without it, the
  wait for power counted. **lasts** is years at that use, 20 at most. **pays from** is the fewest
  families who win the cost back while it lasts; **no works** is that at the first makers' price.
- A vehicle is set against the cheapest of walking and the simpler carriers, whose own making is
  spread over the years they last: the dugout and the wagon against a handcart, the engines against
  a handcart and against wagons pushed by hand on the same rails.
- An iron tool's cost is less the bar its scrap welds into. A refuse burner has only what its
  families throw away (803 kg a family a year), burnt fresh.
- Light saves hours only where a lamp was burnt: 188 hours a year, what the fat of the family's one
  deer gives. Light it never had is worth something, but not hours.
- The last table asks what each drive would be worth turning millstones. Only the wheel can today.

**One figure for each thing the content does not say:** skill 0.5; wood, ore, stone, clay, coal and
fields 1 km away; every place as good as the habitat richest in the thing, with what the land rule
leaves standing there when nobody has worked it; 300 kg of timber and 30 kg of game a year; 50 m of
wire or main a home; two wagons to a locomotive. Goods are carried on foot in all the prices.

## What it shows

- **Gathering is most of the cost.** A dynamo by the first makers' ways is **9,521 hours**, with 28 t
  of wood and 4.4 t of ore; its making alone is under 3,800. The plan's 8,200 to 9,000 was near.
  The 460 kg engine once proposed for B25 comes to between 14,700 and 17,000 hours, as the sceptic
  said, not 5,800. A blast furnace and a hammer cut both to about a third or a half.
- **A family could want alone:** axe, sickle, spear, querns, oven, handcart, copper and iron axes, the
  iron sickle, and the **water wheel** (373 hours, won back in 1.6 years where there is water for
  it). By the first makers' bar the iron axe wants two families; the sickle still pays one, as half
  its iron comes back as scrap. The dugout pays from 4 families where a handcart could go instead.
- **Only a workshop or neighbours could want:** the dynamo with its wheel, for light (from 12
  families, and never at the first makers' price); the tilt hammer (30) and blast furnace (37),
  which pay a smithy or works that sells its bar, as a family takes only 0.4 kg of new iron a year;
  the wagon on a kilometre of rails (42), since a handcart of 46 hours has already saved most of the
  walking. An atmospheric engine turning millstones would pay ten families in about 4 years
  and one family never; the content does not let it.
- **Nobody would, for hours saved:** the locomotive and road engine, up to 10,000 families, because
  wagons pushed by hand carry nearly as cheaply over 1 km and loading is most of the work (where no
  rails can be laid and the rival is the handcart, the road engine pays from 191†; the locomotive
  against the handcart from 276†; neither at the first makers' price); the iron hoe (it only
  outlasts five wooden ones, and costs more than five); gas light, whose main alone takes 1,250 kg
  of iron a home; the gas engine burning that gas for light; and the destructor.
- **Hours say nothing** of the kiln, converter, rolling mill, lift, settling tank, telegraph and
  pumping engine: each does something a family's
  year of farming does not hold.
- **Light saves few hours, but it is dear light.** The lamp a dynamo replaces costs a home 48 hours
  a year for 47 evenings. Lit every evening it would cost 375, nearly all of it hunting: 234 kg of
  game, some eight deer a family, which would take the yearly increase of about 1,700 ha. So most
  homes sit dark, and a dynamo gives light nobody could otherwise have; what that is worth is for
  people to weigh. For hours alone, current has to turn something (B25's motor).
- **Refuse is scarce.** To light one home all evening takes 6.8 t a year, what eight or nine families
  throw away.

**How far it leans on the stated figures** (each run made, then set back).

- *Places half as rich:* a dynamo is 9,860 hours by the first makers' ways and 4,559 with works.
  Game is what changes: light costs nearly twice as much, so the dynamo pays from 4 families and the
  destructor from 18.
- *Everything 3 km away* (read with the old weights of the wagon and the road engine; the new ones
  move these little): the road engine pays from 282 families, the wagon from 56, the dugout from 2,
  and the dynamo nobody. Nothing else a family could want alone stops paying it in either.
- *Eight deer a year, a lamp every evening:* the dynamo pays from one family, the gas engine from
  10 and the destructor from 24; gas light still pays nobody. The light rows hang on this figure
  more than on any other.

## What the test holds

- No recipe gives out more weight or heat than goes in, but for three named ones (water in dough,
  twice, and vaccine matter), nor more metal than its ore could hold. The loader checks none of this.
- **Each machine's own figures are held** (`HELD`): hours of work, weight of what goes in, hours from
  the ground up both ways, life, and kilowatts or load; and for each powered recipe the hours and
  kWh a unit. One more than half as much again off, either way, fails, so a new machine states what
  it expects to cost and a change of that size is written down openly. A test puts a tenfold slip,
  up and down, in the work, chief material, life, power and load of every one, and in every powered
  recipe's kWh, and ten times too much of each other part: all are caught, but for parts under a
  fifteenth of the weight, which move the cost little.
- No drive gives more work than its fuel's heat; steam at most 5 % (07-06 §2.3), any engine 25 %.
- Metal for each kilowatt: engines 100 to 700 kg (the core's are 112 to 693), a dynamo 15 to 60 (32).
  The engine once proposed, 460 kg for 8 kW, is refused.
- Every tool and vehicle has a use; those ten families never win back, those no hours speak for, and
  goods with no way to be made are each exactly a named list with reasons, so a stale name fails too.
  No limit in years of spare hours is set, as B07's text asked: the lists and the held figures stand
  in its place.
- The parts of every good add up to its price, and the dynamo and the proposed engine stay near what
  was reckoned by hand.
- **A vehicle weighs what it is made of, less its waste.** A timber one keeps 60 to 90 % of what
  goes into it and an iron one 90 to 98 % (`STAYS_IN`: authoring priors, as no report read gives what
  hewing or forging wastes; each vehicle's file states its own). An engine pulls no more than a
  fifth of its weight, what its wheels hold before they slip ([m10-rail-gas.md](m10-rail-gas.md)
  §1.2). A boat's file names no weight. Until 2026-12-25 three were named here as heavier than what
  they were made of, and were mended so:

  | | Goes into it | Its weight | Its pull |
  | --- | --- | --- | --- |
  | Wagon | 300 → **600 kg** of timber | 500 kg, kept (a sixth cut away) | a person's 200 N |
  | Locomotive | 3,000 → **5,200 kg** of iron | 5,000 kg, kept (a twenty-fifth lost) | 9,810 N, kept |
  | Road engine | 4,000 kg of iron, kept | 6,000 → **3,840 kg** (a twenty-fifth lost) | 9,000 → **7,530 N** |

  The wagon and the locomotive move as before and cost more: a wagon 26 hours, a locomotive 20,580
  with works and 76,225 without, and 14.0 t of ore by the blast furnace where it took 8.1. The road
  engine costs the same and goes better: loaded, it reaches its top speed of 2.2 m/s on a level way,
  where it made 2.04, and climbs 6.8 % where it climbed 6.2; on a trail's roughness it would make
  0.98 m/s for 0.76. A trip burns coal by the hour, so a quicker one burns less. No vehicle leaves
  scrap when it is worn out, so nothing given back changes.

## What it leaves out

The headrace and weir of a mill and the search for a site; how much water there is (the wheel is
taken at its full 3 kW); tending an engine; water in a pit; coke, tar and slag, which no household
reckons; carrying and sorting refuse, and what a heap loses as it lies; learning, spoiling and theft. Ten families count as one
household with ten times the need: no carrying to the mill, no toll. A tool's wear in the price of
other goods is counted whole, without its scrap, as households count it. It is no forecast of who will
build what: people weigh with their own beliefs, distances and skill.

## When B17 (`claude/any-drive`) lands

Read from its code, not run: it changes no core figure, so the first table stays. A fuelled engine
or a motor may then stand in a wheel's place. In `use_of`, the gas engine and destructor gain the mill's and the
hammer's lines (the last table shows roughly what the mill's will say: with its gasworks the gas
engine wins ten families' cost back in 18.0 years; the destructor in 8.9, their refuse turning 70 %
of their milling), and may leave the list of those that never pay. The hammer's and furnace's rows may no longer need a wheel beside them. A
drive of the sky's needs a metal range of its own (the test would now judge it as a dynamo) and its
share of the hours; a current motor is judged as a dynamo, which is about right. The atmospheric
engine names no fuel, so it goes on only pumping.
