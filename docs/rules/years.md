# The years in the rules: every gate on the calendar a setting

Since 3 December 2026 (`night/g-one-rules-c`). Not a rule of its own: a page that keeps, in one place, every
rule that acts only from a year of the calendar, the setting that holds that year, which years never bound and
were taken out, and what each does to the islands when it is set back to 1750. It is piece 3 of "The first
century laid out anew" and the clean-out's note 3 in [../BACKLOG.md](../BACKLOG.md).

## Why

About a dozen rules of the game act only from 1901 (or 1909, or 1920): each was put there so that 1750 to 1900
could not move while the run to 2050 was built. A year is not a cause. Stella, 26 November 2026: "having them at
1901 is arbitrary". Before a gate can be set back, or replaced by a cause, it must be a setting that can be
turned, and the idle ones found. This page is that step. It moves no run: every setting's default is the year
the code held, and both golden tests and the gate's sweeps are what they were.

## The gates and their settings

| setting | default | what acts from it | page |
|---|---|---|---|
| `ground.from` | 1900 | the ground: room that clears, a town's reach, a square filled whole (from the year after) | [ground.md](ground.md) |
| `city.from` | 1900 | people follow jobs; work gathers where work is | [city.md](city.md) |
| `pace.from` | 1901 | a works asks each month for a twelfth of its plant still to come, not a quarter; not read with `firms.by_month` on, which paces from 1750 | [pace.md](pace.md) |
| `engel.lean_from` | 1900 | a well-off household's further shilling leans from shelter and clothing to comfort | [engel.md](engel.md) |
| `longrun.freight_from` | 1900 (landfall 1750) | carriage that rides on the cost of living | [longrun.md](longrun.md) |
| `haulage.handling_from` | 1901 | the railway a layer of its own, a station's charge at each end of a haul | [haulage.md](haulage.md) |
| `haulage.wear_from` | 1901 | a road worn by its own traffic, not the trains' | [haulage.md](haulage.md) |
| `lorry.keep_from` | 1901 | a made road or a turnpike kept whatever its traffic | [lorry.md](lorry.md) |
| `machines.ramp_from` | 1901 | the land machines' ceiling rises a tenth a year (a stand-in) | [machines.md](machines.md) |
| `highways.trunk_from` | 1909 | the treasury puts trunk roads in hand | [highways.md](highways.md) |
| `state.book_from` | 1900 | the default book meets its acts: schools, pensions, the university | [state.md](state.md) |
| `tasks.ceiling_from` | 1950 | the ceiling on yield, read only while `tasks.yield_cap` is set (never, under either set of rules) | [tasks.md](tasks.md) |

**Under history's book** (`state.book = "history"`, asleep since 11 December 2026; [state.md](state.md),
"History's book"), three of these are not read. `state.book_from` goes because each act is a line of data
with the year it came in force in history, England's for the settled island and New Zealand's for the colony,
each with its source: the year is history's and in the open, not a gate in the code, and no condition of the
island's stands in for the franchise and the parties that brought the acts. `lorry.keep_from` goes because
made roads are kept from the year of the start's roads line, the act that put main roads on the rates
(England's Local Government Act 1888, in force in 1889), which came before the first motor car; and
`lorry.from_motor` is not read either. `highways.trunk_from` goes because the state built main roads before
the motor too: a trunk road is put in hand wherever it pays out of the purse, as the rule already prices it,
and before the first act the treasury has no rate on pay to fund one. While the stage sleeps the three
settings stay, read under the default book as before; the move deletes them.

The first six were settings already; the rest were constants in the code, which stay as the defaults' values
(`haulage::FROM`, `lorry::KEEP_FROM`, `machines::RAMP_FROM`, `highways::TRUNK_FROM`,
`purse::book::FROM`, `tasks::CEILING_FROM`). Each takes `--set NAME=YEAR` in a sweep or the laboratory, and the
Rules tab lists it with its rule. `tests/years.rs` holds every default and that each name sets its year alone.

A thirteenth gate, `who_works.from` (1901, hands counted by age, coming in over ten years), went on 4 December
2026 with the people kept by town and age: the hands are counted by age from the first month of 1750
([who-works.md](who-works.md), [played.md](played.md)).

**The pace of building, with each works in its own month.** With `firms.by_month` on (off under the game's
rules; [works.md](works.md), part K), every works is reviewed in its own month and each town's entrants come
in the town's month, so the year's end no longer turns the works' year; and pace is the time to build from
1750, the first month of the recorded run, whatever `pace.from` says (`pace::first_year`). So the switch
takes this gate away and keeps the rule behind it, by the rule written before its measure: without pace, the months alone left timber's and bricks' swing
larger than the game's on both starts ([pace.md](pace.md), "With each works in its own month"). The table below
measured `pace.from` at 1750 with the year's-end review; the switch's own measure is in pace.md.

The ceiling on yield's year is not a gate on a cause: it is the ceiling's own measure, the best years before it,
and the ceiling is a tool for sweeps that no set of rules turns on. It stays a year.

Years that are not gates, and stay as they are: the years the facts are read at (`facts.rs`, the standing
check, every rule's `facts`); the watchers' own (`pay::FROM`, the reckoning of pay by class, which writes series
only; `longrun::BOUND_FROM`, which counts prices at a bound); and the schedules by the calendar, which are
progress on a schedule (the clean-out's note 4) and wait for machines that learn: history's share at university (`university::book::SHARE`), and the 22 ideas and uses of the
content that cannot be found before a year (below). The three waves of medicine on the calendar (`ages::MEDICINE`)
were one of these until 4 December 2026; medicine is now three ideas the island finds ([medicine.md](medicine.md)).

## The idle years, taken out

Two gates never bound. Set to 1750, islands 1 to 8 to 2050 on both starts were the same runs as with them at
their years: every year of every one of the 300 or so annual series, and every fact but the run's own timing, on
all sixteen runs. So the years were taken out and the rules stay, ungated:

- **The tramway's year** (`ground.tram_after`, 1901). The tram is found once the island has made 0.02
  electrical goods a head since 1750 (`ground.tram_floor`), and it is looked for only in the years the
  ground's rule acts, which are those after `ground.from` (1900): from 1901, the tram's own year. So the year
  never decided anything (the tram was found from 1901 to 1914 on the sixteen). With the ground set back,
  the floor alone holds the tram: some islands make electrical goods from the 1860s.
- **The bypasses' year** (`highways.bypass_from`, 1920). A bypass is priced only for a town a trunk road,
  open all its length, passes through, and only where it saves its cost. The first trunk roads are open by
  1920 on two islands of sixteen (88 and 82 km, islands 5 and 7, settled), and none of them paid for a
  bypass before 1920 with the year at 1750; none is built before 1930 on any island. A bypass now waits on
  its trunk road alone.

The commands: the control and the two arms,

```bash
isostate-core sweep --seeds 1-8 --rules game --families 6 --start settled,landfall --end-year 2050 --standing --out CONTROL
isostate-core sweep --seeds 1-8 --rules game --families 6 --start settled,landfall --end-year 2050 --set ground.tram_after=1750 --out TRAM
isostate-core sweep --seeds 1-8 --rules game --families 6 --start settled,landfall --end-year 2050 --set highways.bypass_from=1750 --out BYPASS
```

and each arm's `annual.csv` and `facts.csv` set row by row against the control's.

## Begun with the motor vehicle

`lorry.from_motor`, off under both sets of rules ([lorry.md](lorry.md)). With it on, made roads are kept, and
the trunk roads begin, from the year the island finds the motor vehicle (an idea of the content, `found_after`
1905, sought only with the lorry), and `lorry.keep_from` and `highways.trunk_from` are not read. The lorry's
saving on a made road needs no such switch: it is nothing until the lorry has carted.

**Against the island with neither rule ever begun** (`lorry.keep_from` and `highways.trunk_from` set to 3000):
on islands 1 to 8 to 2050, on both starts, no year before the find differs, on any of the sixteen runs; the
runs part in the year of the find or the next. So the switch reads nothing before the find. `tests/years.rs`
holds island 7 the same to the bit, month by month, to the end of the year of its find (1908).

**Against the game as it is, the months before the find cannot all agree,** and do not: the game keeps made
roads from 1901 and the motor vehicle is not found before 1905 (1908 to 1945 on the settled islands, 1915 at
landfall, where abroad brings it), so from 1901 to the find a road the game keeps falls back with the switch
on. The sixteen runs part in 1901 to 1903. What that does is large on the ways and small on the rest:

| | the game | `from_motor` on |
|---|---|---|
| turnpikes, km, 1910, settled / landfall | 3,561 / 3,205 | 1,564 / 1,604 |
| turnpikes, km, 1950 | 4,602 / 4,454 | 2,730 / 3,071 |
| trunk roads, km, 1950 | 172 / 133 | 193 / 122 |
| facts standing apart (every island of one above every island of the other), of 5,153 | | 16 / 18 |
| the written check, settled / landfall; the colony's | 18 of 29 / 12 of 25; 14 of 24 | the same |
| runs failed | 0 | 0 |

Half the turnpikes fall back within ten years of 1901 and they never come back. The cause is the wear: from
1901 (`haulage.wear_from`) a road is worn by its own traffic and not by the trains beside it, so a turnpike
along a railway goes quiet, and keeping the made roads was what held it. A road kept from the find wants its
wear begun with the find too, or the keep's year left where the wear's is. That is for whoever turns it on.

Commands: the control above, and

```bash
isostate-core sweep --seeds 1-8 --rules game --families 6 --start settled,landfall --end-year 2050 --set lorry.from_motor=true --standing --out MOTOR
isostate-core sweep --seeds 1-8 --rules game --families 6 --start settled,landfall --end-year 2050 --set lorry.keep_from=3000 --set highways.trunk_from=3000 --out NEVER
```

## Each gate set back to 1750: the table

Each gate set back to 1750 alone, every other rule as the game has it, on islands 1 to 8 to 2050 on both
starts (16 runs an arm), set against the control (the game as it is) and read with the standing check
(`--standing`). Nothing is turned on by it. No run of any arm failed.

- *parts in*: the first year any annual series differs from the control's, on the sixteen runs.
- *apart*: of the 5,153 facts, those that stand apart (every island of one arm above, or below, every island
  of the other), settled / landfall. With eight islands a side about one fact in 6,435 does so by chance, so
  about one of the 5,153 is chance alone.
- *twelve*: of the old twelve facts of the played century, those whose mean leaves the control's spread across
  the islands, settled / landfall.
- *written*: the written check met, settled (of 29) / landfall (of 25); the control meets 18 / 12.
- *colony*: the colony's check met, of 24; the control meets 14.

| gate, at 1750 | parts in | apart | twelve | written | colony | what moves most (arm against control, means) | reading |
|---|---|---|---|---|---|---|---|
| `trunk_from` | 3 runs of 16 (1793 to 1849) | 0 / 0 | 0 / 0 | 18 / 12 | 14 | nothing: the treasury has no budget for works before its first act | cheap: nearly idle |
| `lorry.keep_from` | 1750 to 1757 | 5 / 5 | 0 / 0 | 19 / 13 | 14 | made roads in 1900 2,580 against 2,886 (settled) | cheap |
| `pace.from` | 1750 | 3 / 2 | 1 / 1 | 19 / 13 | 13 | towns in 1900 18.6 against 21.6; linked wage 1900 to 1970 1.58 against 1.41 per cent a year (settled) | cheap |
| `who_works.from` (gone since 4 December: counted from 1750) | 1751 | 3 / 21 | 0 / 1 | 17 / 12 | 16 | towns in 1900 19.1 against 21.6 (settled); the colony's check up two | cheap |
| `haulage.handling_from` | with the first railway, 1815 to 1850 | 26 / 20 | 1 / 0 | 18 / 13 | 15 | towns in 1900 24.6 against 21.6; years of hunger after 1900 1.0 against 0.4 (settled) | cheap enough; its hunger to be read |
| `haulage.wear_from` | 1751 to 1755 | 34 / 39 | 0 / 2 | 19 / 13 | 15 | landfall: the first railway and its km in 1900 leave the spread; years of hunger to 1900 0.8 against 0.1 | cheap enough; its hunger to be read |
| `state.book_from` | 1751 | 75 / 86 | 2 / 2 | 18 / 14 | 17 | people 2050 over 1900 2.09 against 1.82 (settled); the colony's best arm | middling; it is the politics to come, and stays a book |
| `machines.ramp_from` | 1875 to 1898 | 34 / 31 | 2 / 1 | 18 / 11 | 13 | wage in grain in 1900 57 against 38 (settled), 52 against 44 (landfall); the linked wage after 1900 1.21 against 1.41 per cent a year | needs a cause: a stand-in, for machines that learn |
| `city.from` | 1751 | 44 / 130 | 1 / 2 | 19 / 13 | 11 | wage in grain in 1900 33 against 38 (settled), 36 against 44 (landfall); landfall's people 2050 over 1900 3.68 against 2.91 | needs a cause (move B) |
| `engel.lean_from` | 1751 to 1760 | 177 / 154 | 3 / 4 | 19 / 13 | 12 | the linked wage over 1750 in 1900 6.49 against 5.93 (settled); people 2050 over 1900 1.57 against 1.82 | needs a cause: the lean by income |
| `ground.from` | 1750 | 337 / 301 | 1 / 2 | 20 / 12 | 15 | people 2050 over 1900 2.28 against 1.82 (settled); the land's share of income in 1900 leaves the spread on both | needs a cause (move B, after the dear room's reference) |
| `longrun.freight_from` | 1751 (settled; landfall's is 1750 already, and its runs are the control's) | 398 / 0 | 2 / 0 | 20 / 12 | 13 | towns in 1900 13.6 against 21.6; people 2050 over 1900 1.51 against 1.82 (settled) | needs a cause: carriage in hands |

**Cheap** (no run fails, none or one of the twelve leaves the spread, a few tens of facts apart at most): the
trunk roads' year, made roads kept, the pace of building, who works by age, and the railway's handling and a
road's own wear, the last two with a little more hunger on some islands to read first. (Who works by age went
back to 1750 with the people kept by age on 4 December 2026, and its setting with it.) These are the gates of
move A that can go back to 1750 as they stand. **Middling**: the state's book, which lifts the colony's check
most of any arm (17 of 24) and stays a book by the study's word. **Need a cause**: the ramp (a stand-in), the
city, the lean, the ground and the freight, each moving a hundred facts or more on one start, or the wage in
grain by a fifth or more. These are what the study said: move B for the ground and the city, the lean by
income, carriage in hands for the freight, machines that learn for the ramp.

**The six cheap ones together** (`pace.from`, `haulage.handling_from`, `haulage.wear_from`, `who_works.from`,
`lorry.keep_from`, `highways.trunk_from`, all at 1750; one more arm, beyond the brief, since move A would turn
them together): no run failed; 49 facts apart on the settled island and 64 at landfall; three of the twelve
leave the spread on the settled island (people in 1850, the chained wage of 1850, the land's share of 1900) and
one at landfall; the written check 17 of 29 and 13 of 25, the colony's 17 of 24 (the control 18, 12 and 14).
The linked wage over 1750 in 1900 is 4.78 against 5.93 on the settled island and the linked wage grows 1.71 per
cent a year from 1900 to 1970 against 1.41; years of hunger after 1900 0.6 against 0.4. So together they still
go back without a fault, and the settled island's early riches fall by a fifth.

The command for an arm (one each, `NAME` each gate's setting):

```bash
isostate-core sweep --seeds 1-8 --rules game --families 6 --start settled,landfall --end-year 2050 --set NAME=1750 --standing --out ARM
```

and each arm's `facts.csv` and `annual.csv` set against the control's, island by island.

## The ideas that wait on a year

Twenty-two ideas and uses of the content cannot be found before a year (`found_after`), 1895 to 2030. They stay:
machines that learn (step 4 of the order of work toward a stable core) replace them with a cause. In
`data/content.toml`: offices (1901), the steel-frame builders (1901), hospitals and homes of care (1908), managed
woodland (1895), the moving line (1908), the automatic machine (1952), the industrial robot (1978), the line that
runs itself (2030), the motor vehicle (1905). In `data/tasks.toml`: the hoist (1901), the electric drive (1901),
the tractor (1915), the cutter (1920), the combine (1935), office machines (1901), office computing (1960),
models (2022), the moving line (1908), the automatic machine (1952), the robot (1978), the line that runs itself
(2030), the lorry (1905). Under `tree.causes` (off; [causes.md](causes.md), 10 December 2026) none of them is
laid: each machine waits on an idea of its own, and every idea is found by one chance or comes by sea.
