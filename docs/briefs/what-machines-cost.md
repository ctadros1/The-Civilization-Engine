# What machines cost, and what they save

**Status: built 2026-12-24 (slice K01, `claude/what-machines-cost`), a test and this page; no content
is changed.** The table is printed from the loaded content by

```sh
cd kernel && cargo test -p civ-content --profile simcheck --test later -- --nocapture
```

so read it again after any change to content; the figures here are the day's. Every machine a later
slice adds gets its row by itself, and the test fails until the slice says what the machine is for.

## The table

```text
WHAT EACH TAKES TO MAKE (kg; earth is stone, clay, brick and lime; wood, ore and coal are what its materials burn and smelt by hand ways)
                          hours no works    iron  copper  timber   earth     wood     ore    coal
atmospheric engine         8371    11984     150     300    1500    3000    29256    7503       0
axe                          15       15       0       0       1       2        0       0       0
blast furnace              5638    10456     200       0    2000   25000    23008    2003       0
converter                 19917    68076    2000       0       0    3000   230000   20000       0
copper axe                   23       23       0       1       1       0       50      20       0
destructor                14564    43460    1200       0     200    8000   138743   12000       0
dynamo                     4365     9181     200     120     100       0    27800    4400       0
fat lamp                      1        1       0       0       0       0        0       0       0
gas burner                    8       20       0       0       0       0       62       5       0
gas engine                 6787    21234     600      30      60       0    70200    6600       0
gas holder                24370    84569    2500       0     500    8000   287502   25001       0
gas retort                 6728    21176     600       0       0    6500    69556    6000       0
hoe                           2        2       0       0       2       0        0       0       0
iron axe                     20       49       1       0       1       0      158      12       0
iron hoe                     14       33       1       0       1       0      107       8       0
iron sickle                   7       17       0       0       0       0       54       4       0
kiln                         69       69       0       0       0     700       50       0       0
lift                      12073        -    1900      60     150       0    48743    8884   10766
oven                         40       40       0       0       0     300       30       0       0
quern                        21       21       0       0       0      30        0       0       0
rolling mill              49047   169447    5000       0    1000    5000   575004   50002       0
rotary quern                 41       41       0       0       2      40        0       0       0
settling tank              2000     2000       0       0       0    6300      797       0       0
sickle                        3        3       0       0       0       0        0       0       0
spear                         3        3       0       0       2       0        0       0       0
telegraph instrument        294      487       8      10       4       0     1320     280       0
tilt hammer                1000     2446      60       0     600     300     6903     601       0
water wheel                 364      364       0       0     600     800        3       1       0
dugout                      295      301       0       0    1300       0        5       2       0
handcart                     45       46       0       0      60       0        0       0       0
locomotive                30506   102745    3000       0       0       0   345000   30000       0
road engine               39175   135494    4000       0       0       0   460000   40000       0
wagon                       143      146       0       0     300       0        1       1       0

A FAMILY'S YEAR: 1009 kg of flour, 382 h hoeing, 356 h reaping, 15 h felling, 0.7 kg of iron worn from its tools, 4073 kg carried home, 1460 h of light

WHAT EACH SAVES A YEAR (cost with all it needs to work; hours)
                        1: cost   saves   years  lasts  10: cost   saves   years  lasts pays from no works
atmospheric engine      not by hours: it bails flooded pits, by the pit's own water; it turns nothing else yet
axe                          15      60     0.3   13.3        15     600     0.0    1.3         1        1
blast furnace              7002      17   408.4   20.0      7002     171    40.8   20.0        21       39
converter               not by hours: steel, which no hand way makes and no family uses
copper axe                   23       1    20.3   20.0        23      11     2.0    4.0         2        2
destructor                19451      54   363.5   20.0     24149     535    45.1   20.0    nobody   nobody
dynamo                     5250      54    98.1   20.0      9948     535    18.6   20.0         9   nobody
fat lamp                not by hours: light, where there was none
gas burner                42716       5    >999   13.7    147284      48    >999   13.7    nobody   nobody
gas engine                42771     -75   never   20.0     47469    -753   never   20.0    nobody   nobody
gas holder                42716       5    >999   20.0    147284      48    >999   20.0    nobody   nobody
gas retort                42716       5    >999   13.7    147284      48    >999   13.7    nobody   nobody
hoe                     not by hours: no field is made ready without one
iron axe                     20       1    17.7   20.0        20      11     1.8    8.0         1        3
iron hoe                     14       5     2.6    2.0        14      54     0.3    0.2    nobody   nobody
iron sickle                   7      11     0.7    1.4         7     111     0.1    0.1         1   nobody
kiln                    not by hours: brick, tile, lime and cement, which no hand way makes
lift                    not by hours: it saves climbing in tall buildings
oven                         40     178     0.2    7.5        40    1783     0.0    0.8         1        1
quern                        21     462     0.0   11.9        42    4620     0.0    2.4         1        1
rolling mill            not by hours: sections and bars of steel, which no family uses
rotary quern                 41     259     0.2   20.0        41    2593     0.0    2.4         1        1
settling tank           not by hours: it cleans a sewer's water: health, not hours
sickle                        3     237     0.0    0.3         3    2374     0.0    0.0         1        1
spear                         3       1     2.2   20.0         3      14     0.2    2.1         1        1
telegraph instrument    not by hours: word sent, which no family's year of farming needs
tilt hammer                1364       4   321.3   20.0      1364      42    32.1   20.0        17       34
water wheel                 364     239     1.5   20.0       364    2387     0.2   20.0         1        1
dugout                      295      62     4.8   12.0       295     619     0.5   12.0         1        1
handcart                     45      57     0.8    8.0        45     565     0.1    8.0         1        1
locomotive                35827      67   534.9   20.0     35827     670    53.5   20.0        27       81
road engine               39175      67   586.0   20.0     39175     669    58.6   20.0        30      102
wagon                      5178      66    78.5   15.0      5178     660     7.8   15.0         6        6

DRIVES SIDE BY SIDE, were each to turn a family's millstones
                           kW  work %    kg/kW    hours    h/kWh  saves 1  years 1 years 10
atmospheric engine        4.0     1.0      112     8371     0.65      198     42.2      4.2
destructor                6.0     5.0      200    14564     0.00      239     61.0      6.1
dynamo                   10.0    80.0       32     4365     0.00        -        -        -
gas engine                3.0    12.0      210     6787     0.39      215    176.4     17.6
water wheel               3.0    30.0        0      364     0.00      239      1.5      0.2
locomotive                7.5     3.0      400    30506     0.22        -        -        -
road engine               6.0     5.0      667    39175     0.13        -        -        -
```

- **hours**: labour to make one from the ground up, wood and ore gathered, charcoal burnt and fires
  fed, by the cheapest way the content allows, with every works at hand (a works' machines counted
  by their wear). **no works**: the same by hand tools, hearths and kilns, the bloomery among them:
  what the first makers pay.
- **1** and **10**: for one family of 4.4 and for ten. **cost** is the machine with all it needs to
  work: the hammer its wheel, the dynamo its wheel and wires, the gas burner its gasworks and main,
  the locomotive its track and wagons. **saves** is hours a year against the best hand way, the
  wait for power counted. **lasts** is years at that use, 20 at most. **pays from** is the fewest
  families who win the cost back while it lasts; **no works** is that at the first makers' price.
- The last table asks what each drive would be worth turning millstones. Only the wheel can today.

**One figure for each thing the content does not say:** skill 0.5; wood, ore, stone, clay, coal and
fields 1 km away; every place as rich as its land rule allows; 300 kg of timber and 30 kg of game a
year; light four hours an evening; 50 m of wire or main a home; two wagons to a locomotive.

## What it shows

- **Gathering is most of the cost.** A dynamo by the first makers' ways is **9,181 hours**, with 28 t
  of wood and 4.4 t of ore; its making alone is under 3,800. The plan's 8,200 to 9,000 was right.
  The 460 kg engine once proposed for B25 comes to between 14,700 and 17,000 hours, as the sceptic
  said, not 5,800. A blast furnace and a hammer cut both to about a third or a half.
- **A family could want alone:** axe, sickle, spear, querns, oven, handcart, dugout, and the **water
  wheel** (364 hours, won back in a year and a half where there is water for it). The iron axe
  and sickle too, but only from furnace iron.
- **Only a workshop or neighbours could want:** the wagon on a kilometre of rails (from 6 families);
  the dynamo with its wheel (from 9, and never at the first makers' price); the tilt hammer (17) and
  blast furnace (21), which pay a smithy or works that sells its bar, as a family wears away only
  0.7 kg of iron a year; the locomotive (27) and road engine (30), and from 81 and 102 at the first
  makers' price. An atmospheric engine turning millstones would pay ten families in about 4 years
  and one family never; the content does not let it.
- **Nobody would, for hours saved:** the iron hoe (it only outlasts five wooden ones, and costs more
  than five); gas light, whose main alone takes 1,250 kg of iron a home; the gas engine burning
  that gas for light; and the destructor, unless burning refuse is worth something in itself.
- **Hours say nothing** of the kiln, converter, rolling mill, lift, settling tank, telegraph and
  pumping engine: each does something a family's
  year of farming does not hold.
- **Light is the weakest reason for a machine.** A tallow lamp costs a home 54 hours a year. Current
  has to turn something (B25's motor) before a dynamo is worth its copper.

**How far it leans on the stated figures** (both runs made, then set back). With places half as
rich, a dynamo is 13,819 hours by the first makers' ways and 5,675 with works, but savings grow too:
the destructor pays from 21 families and the dynamo from 6. With everything 3 km away, loads matter
more: the road engine pays from 10 families and the locomotive from 13. Nothing a family could want
alone stops paying it in either.

## What the test holds

- No recipe gives out more weight or heat than goes in, but for three named ones (water in dough,
  twice, and vaccine matter), nor more metal than its ore could hold. The loader checks none of this.
- No drive gives more work than its fuel's heat; steam at most 5 % (07-06 §2.3), any engine 25 %.
- Metal for each kilowatt: engines 100 to 700 kg (the core's are 112 to 667), a dynamo 15 to 60 (32).
  The engine once proposed, 460 kg for 8 kW, is refused.
- Every tool and vehicle has a use; those ten families never win back, those no hours speak for, and
  goods with no way to be made are each exactly a named list with reasons, so a stale name fails too.
- The parts of every good add up to its price, and the dynamo and the proposed engine stay near what
  was reckoned by hand.
- Named, not mended: the locomotive, road engine and wagon weigh more than what they are made of.

## What it leaves out

The headrace and weir of a mill and the search for a site; how much water there is (the wheel is
taken at its full 3 kW); tending an engine; water in a pit; coke, tar and slag, which no household
reckons; carrying and sorting refuse; learning, spoiling and theft. Ten families count as one
household with ten times the need: no carrying to the mill, no toll. It is no forecast of who will
build what: people weigh with their own beliefs, distances and skill.

## When B17 (`claude/any-drive`) lands

Read from its code, not run: it changes no core figure, so the first table stays. A fuelled engine
or a motor may then stand in a wheel's place. In `use_of`, the gas engine and destructor gain the mill's and the
hammer's lines (the last table shows roughly what the mill's will say: with its gasworks the gas
engine wins ten families' cost back in 17.6 years, the destructor in 6.1), and may leave the list of
those that never pay. The hammer's and furnace's rows may no longer need a wheel beside them. A
drive of the sky's needs a metal range of its own (the test would now judge it as a dynamo) and its
share of the hours; a current motor is judged as a dynamo, which is about right. The atmospheric
engine names no fuel, so it goes on only pumping.
