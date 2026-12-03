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
| `pace.from` | 1901 | a works asks each month for a twelfth of its plant still to come, not a quarter | [pace.md](pace.md) |
| `engel.lean_from` | 1900 | a well-off household's further shilling leans from shelter and clothing to comfort | [engel.md](engel.md) |
| `longrun.freight_from` | 1900 (landfall 1750) | carriage that rides on the cost of living | [longrun.md](longrun.md) |
| `haulage.handling_from` | 1901 | the railway a layer of its own, a station's charge at each end of a haul | [haulage.md](haulage.md) |
| `haulage.wear_from` | 1901 | a road worn by its own traffic, not the trains' | [haulage.md](haulage.md) |
| `who_works.from` | 1901 | hands counted by age, coming in over ten years | [who-works.md](who-works.md) |
| `lorry.keep_from` | 1901 | a made road or a turnpike kept whatever its traffic | [lorry.md](lorry.md) |
| `machines.ramp_from` | 1901 | the land machines' ceiling rises a tenth a year (a stand-in) | [machines.md](machines.md) |
| `highways.trunk_from` | 1909 | the treasury puts trunk roads in hand | [highways.md](highways.md) |
| `state.book_from` | 1900 | the default book meets its acts: schools, pensions, the university | [state.md](state.md) |
| `tasks.ceiling_from` | 1950 | the ceiling on yield, read only while `tasks.yield_cap` is set (never, under either set of rules) | [tasks.md](tasks.md) |

The first six were settings already; the rest were constants in the code, which stay as the defaults' values
(`haulage::FROM`, `who_works::FROM`, `lorry::KEEP_FROM`, `machines::RAMP_FROM`, `highways::TRUNK_FROM`,
`purse::book::FROM`, `tasks::CEILING_FROM`). Each takes `--set NAME=YEAR` in a sweep or the laboratory, and the
Rules tab lists it with its rule. `tests/years.rs` holds every default and that each name sets its year alone.

The ceiling on yield's year is not a gate on a cause: it is the ceiling's own measure, the best years before it,
and the ceiling is a tool for sweeps that no set of rules turns on. It stays a year.

Years that are not gates, and stay as they are: the years the facts are read at (`facts.rs`, the standing
check, every rule's `facts`); the watchers' own (`pay::FROM`, the reckoning of pay by class, which writes series
only; `longrun::BOUND_FROM`, which counts prices at a bound); and the schedules by the calendar, which are
progress on a schedule (the clean-out's note 4) and wait for machines that learn: the three waves of medicine
(`ages::MEDICINE`), history's share at university (`university::book::SHARE`), and the 22 ideas and uses of the
content that cannot be found before a year (below).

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

MOTOR_NUMBERS

## Each gate set back to 1750: the table

TABLE4

## The ideas that wait on a year

Twenty-two ideas and uses of the content cannot be found before a year (`found_after`), 1895 to 2030. They stay:
machines that learn (step 4 of the order of work toward a stable core) replace them with a cause. In
`data/game.toml`: offices (1901), the steel-frame builders (1901), hospitals and homes of care (1908), managed
woodland (1895), the moving line (1908), the automatic machine (1952), the industrial robot (1978), the line that
runs itself (2030), the motor vehicle (1905). In `data/tasks.toml`: the hoist (1901), the electric drive (1901),
the tractor (1915), the cutter (1920), the combine (1935), office machines (1901), office computing (1960),
models (2022), the moving line (1908), the automatic machine (1952), the robot (1978), the line that runs itself
(2030), the lorry (1905).
