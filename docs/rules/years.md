# The years in the rules

Not a rule of its own: the list of every rule that acts only from a year of the calendar, and the setting that holds the year. A year is not a cause; each of these stands in for one that is missing.

## How it works

Each gate is a field of `Params`, so `--set NAME=YEAR` moves it in a sweep or the laboratory, and the Rules tab lists it with its rule. Where the year was a constant, the constant stays as the default (`haulage::FROM`, `lorry::KEEP_FROM`, `machines::RAMP_FROM`, `highways::TRUNK_FROM`, `purse::book::FROM`). The rule reads the setting each year and does nothing, or the old thing, before it.

## Its numbers

The settings, under the game's rules (`default_params`):

| Setting | Default | What acts from it | Page |
|---|---|---|---|
| `engel.lean_from` | 1900 | from the year after, a richer household's further shilling leans from shelter and clothing to comfort, a step a year over `lean_years` (70) | [engel.md](engel.md) |
| `ground.from` | 1900 | from the year after, rent clears room, a town's reach, building higher, blended in over `blend_years` (20) | [ground.md](ground.md) |
| `city.from` | 1900 | from the year after, people follow jobs and work gathers where work is, ramped over `ramp_years` (10) | [ground.md](ground.md) |
| `longrun.freight_from` | 1900 settled, 1750 at landfall (`landfall::landfall`) | freight rides on the cost of living; not read under `carriage.in_hands` | [longrun.md](longrun.md) |
| `state.book_from` | 1900 | the book's acts can be met: schools, pensions, the university | [state.md](state.md) |
| `haulage.handling_from` | 1901 | the railway a layer of its own, a station's charge at each end; always under `carriage.in_hands` | [haulage.md](haulage.md) |
| `haulage.wear_from` | 1901 | a road worn by its own traffic, not the trains' | [haulage.md](haulage.md) |
| `lorry.keep_from` | 1901 | a made road or a turnpike is kept whatever its traffic | [tasks.md](tasks.md) |
| `machines.ramp_from` | 1901 | the land machines' ceiling rises `ramp` (0.1) a year to `ramp_top` (9), so in 1950 | [machines.md](machines.md) |
| `highways.trunk_from` | 1909 | at the year's end the treasury may put trunk roads in hand | [highways.md](highways.md) |
| `immigration.abroad_from` | 1820 | the living abroad grows `abroad_growth` (1%) a year; landing start only, where immigration is on | [immigration.md](immigration.md) |

Years in rule code or data that are not settings:

| Where | Year | What it does |
|---|---|---|
| `crossings::longest_span` | 1792, 1877 | the longest bridge span a link may hold: 373 m, then 1,062 m, then any |
| `university::book::SHARE` | a table, 1900 to 2050 | the share of a cohort that enters, sourced |
| `towns::ceiling` | each year since the start | an old cell's room rises `d_old_growth` (6) a year |
| data/ports.toml | each berth's `from` and dated rows | which berths can be built; what a berth charges |
| `pace::FROM` | 1750 | the first paced year; the first year of every game, so it changes nothing |
| `pay::FROM` | 1900 | the reckoning of pay by class; watches only |

The years the facts are read at, and the standing check's, are not gates.

## What must stay true

- **Each setting moves its own rule alone.** `tests/years.rs` holds every default, that each of the ten settings it names sets its year and no other, the five constants' values, and that `lorry.from_motor` is off. A new calendar gate gets its line there and in this page.
- **The defaults are the game.** The golden test plays the settings at their defaults; moving one moves the hashes.
- **`lorry.from_motor`** (off) begins kept roads and trunk roads with the island's find of the idea `motor_vehicle` in place of `lorry.keep_from` and `highways.trunk_from`, which are then not read. On, a game before the find is the game with both set to never. Against the game as it is, a road the game keeps from 1901 falls back until the find, and with the wear from 1901 half the turnpikes beside a railway go quiet and never come back. A keep begun with the find wants the wear begun with it too.
- **Two years never bound and were taken out.** The tramway is found by its floor of electrical goods made, looked for only while the ground acts ([ground.md](ground.md)). A bypass waits only for an open trunk road through its town ([highways.md](highways.md)). Set to 1750 they gave the same runs, so the rules stayed and the years went.
- **The gates differ in how much they move.** Set back to 1750 one at a time on the 30-goods game, the trunk roads' year, the made roads kept and the railway's handling and wear moved little. The state's book, the ramp, the city, the lean, the ground and the freight each moved the run a good deal. Those want a cause before they move.

## What is wrong with it

Every row of the first table is a date standing in for a cause. ROADMAP, "No dates left in the rules", removes them; pieces come earlier with their causes:

- the lean, with "Incomes from work and property, one rule for every need" ([designs/incomes.md](../designs/incomes.md));
- the ground and the city, with "Towns by cause";
- the ramp, with "Who knows how: one number for all ideas";
- the freight, with carriage paid in hands (`carriage.in_hands`, [carting.md](carting.md#carriage-in-hands-off));
- the kept roads and trunk roads, with the motor vehicle (`lorry.from_motor`) and the ways ([designs/ways.md](../designs/ways.md));
- the state's book, with the political mode after 1.0.

The university's table and the bridge spans are progress on a schedule; they wait for ideas the island finds by cause.
