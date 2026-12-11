# Matter's market by the textbook: the bench run again, both faults mended

Written on 11 December 2026. This is route step 4's first measure, brought forward (`matter-route.md`, "When").
It serves the second of the route's four questions: can a monthly market of the core's kind price joint
products? Stage 4's bench ran one market rule on matter's menus and never brought a joint product within 1 per
cent of the linear programme in 300 rounds (`matter-core.md`, "The market"). The route found two faults in that
rule. A row ran only for its main good, and a full site's rent was set against the importer at a hundred times
the price. This page mends both, runs the textbook rule on matter's real menus at the core's own monthly speeds,
starts it as the game would start it, and judges it on hours and quantities as well as on prices. Its results go
to step 5's design study (`docs/BACKLOG.md`, step 5, "Capital as a market, built of plants"), so that the study
starts from a rule whose behaviour is known. The reading of them is the managing session's; this page states
them.

Nothing here touches the game. The crate is matter's, and the old rule is still the bench's default.

## In short

- **Both faults are mended, and the mend is shown to hold.** When the market starts at the programme's answer
  with the programme's own activity as its supply scale, nothing moves but rounding: every running row breaks even, every
  priced good is made as fast as it is asked for, and every full site's rent is what its own row can bid. That
  is a test (`tests/bench.rs`), not a measured start.
- **From the game's start the rule does not find the programme on matter's real menus within the game's 300
  years.** On the smallest menu (s1-4types) it comes within 1 per cent of the programme's prices and hours at
  1800 and 1850, warm from the decade before, after 28 to 135 months, and stays there from month 221 to 759. It
  never does at 1900, the measured step, from any start or at any speed. On the full menu (s1-all, and s2, whose
  programme is the same) it settles nowhere.
- **At the game's speeds the rule sits on the edge of stability.** For one good and one row near the answer, a
  swing neither grows nor dies, because the core's `price_flow` (0.08) is exactly twice its `util_band` (0.04).
  On matter's chains and loops the swings grow: activities run to 10^18 times the programme's.
- **Three causes can be named**, each something step 5 already plans to build: the edge of stability above; a
  new way of making a thing cannot come in from a small scale while the market imports it (a supply around a
  scale has to see a margin of width × ln(what is wanted / its scale) before it makes what is wanted); and a
  good that a row still asks for a trickle of, with nothing made, rises in price without end, there being no
  door abroad for it and no ceiling.
- **A round costs 0.36 to 0.91 ms on s1-4types and 3 to 11 ms on s1-all** (the median of five runs), so twelve
  months cost 4 to 11 ms and 36 to 126 ms. Matter's market, a year at s1-4types: it does not come within 1 per cent
  from 1850's state in 3,600 months, which takes 1.3 to 3.3 s in all.

## What was built

All in `crates/isostate-matter`:

- **`bench_market::textbook`**, the textbook rule, beside the old `bench_market::run`, which is kept as it was:
  `textbook(problem, main, start, scale, smoothing, against, max_rounds)`. It takes a programme (`lp::Problem`),
  each column's main good, a starting state (`Start`: prices, rents, activities), each column's supply scale,
  the smoothing (`Smoothing`), and the programme's answer to measure against if there is one, and returns its
  run and its measures (`Textbook`). The probe of joint products calls it on its own hand cases
  (`docs/designs/matter-probe.md`).
- **`bench::step_programme`**, which builds one step's programme from its own copy of the menu, as the bench's
  `size` does, so that the rows from abroad are added once a step.
- **The NaN guard.** In the old rule a cost that was not a number became a price of nought (`f64::max` reads NaN
  as the other side), and so the cheapest of all. Now it is no price: the row does not run, and its good is never
  free. The saved runs printed what they printed before, to the digit, so no NaN was in them.
- **`site_scale`**, built in the old rule and never read, is gone. The new rule's rent takes its first step from
  the bid (below), which is the scale it needs.

The commands:

```
bench -- size <s1-4types|s1-all|s2> --rule textbook [--market-csv FILE] [--traces DIR] [--explain]
      [--steps 1750,1800,1850,1900,1950,2000] [--measured 1900] [--smoothing game|small|middle|both|all]
      [--rounds 3600] [--repeat 5]
bench -- market-curves --traces DIR --out FILE [--sizes s1-4types,s1-all,s2] [--smoothings game,small]
```

each with `cargo run --profile work -p isostate-matter --example` in front, and s2 with
`MATTER_BENCH_NO_NEEDS=1`, as the old bench ran it. `--rule old` is the default, and the old command's CSV line
and its lines on stderr are as they were. `--market-csv` writes one line a run (and a file of timings beside it);
`--traces` one file a run, a line a month.

## The rule

A round is a month.

1. **Each row's margin, on its whole revenue.** Every output at its price, less its inputs, its hours and its
   sites' rents, over that whole cost. No output is the row's own: this mends the first fault.
2. **What the row asks of its hands**: its supply scale times e^(margin / width). The hands move 0.35 of the way
   there each month, and rise by no more than 0.12 in logs a month above their own level or the scale, whichever
   is larger. (The core's works are bounded by their capacity, which grows only by investment; the bench has
   neither, so the cap on a price's move is borrowed for this one bound.)
3. **The month's make, all at once.** Each good is shared among the rows that ask for it and the final demand,
   in proportion to their asks, out of what is made this month; each site among its rows, out of its room. A row
   runs at its hands times the least share of its inputs and sites. What a row was given and could not use goes
   to the final demand first, and the rest of what was made is thrown away (free disposal). So for each good,
   every month: made = taken by the rows + final demand met + thrown away. The tests hold that to 10^-9, and
   every run that settles keeps it. In a runaway the month's make is sometimes not found within the 1,000
   sweeps allowed (up to 243 months of 3,600 on s1-all), and in those months the rows take up to 1.8 per cent
   more of a good than was made: the books still add up, but one of their terms goes below nought.
4. **Each price moves on its own excess demand**: by 0.08 times (asked − offered) / (asked + offered) in logs.
   It never falls below 10^-9 hours a unit, which is read as nought.
5. **Each full site's rent moves on the site's own excess demand** by the same step, toward the price less the
   row's cost: it rises no further than the bid, what a unit of the site is worth to the row that values it most
   (its revenue less its cost before this site's rent). A rent at nought cannot move by a multiple, so its first
   step is the price's step times the excess demand, taken as a share of the bid. This mends the second fault:
   `ABROAD` (a hundred times the island's price) plays no part in the rent. It stays the programme's door abroad.

The rule as first written had three faults of its own, found on its first runs on s1-4types and mended before
any run reported here (git log shows the order). Rows that cost nothing, drawing air and water, asked for
nothing, so no heat was ever made. Last month's make as this month's supply let no loop of rows start from
nothing. And a new row could leap to e^50 times its scale in one month. The bound on the hands' rise in step 2
is the third mend.

## The speeds, from the core's

| the core's | its value | where | what it becomes here |
|---|---|---|---|
| `MAX_STEP` | 0.12 in logs a month | `prices.rs` :40; the old price step, `econ.rs` :1561 | the most any price or rent moves in a month; also the hands' rise (step 2) |
| `price_flow` | 0.08 a unit of imbalance | `params.rs` :809; the imbalance, `econ.rs` :1550 | the price step: the core's imbalance has this rule's form, asked against arriving over their sum |
| `price_speed` | 0.03 a unit of stock gap | `params.rs` :808 | dropped: it reads a stock's gap from its target, and the bench keeps no stocks. The price, moving on each month's imbalance, already sums the imbalances that a stock would sum |
| `util_band` | 0.04 | `params.rs` :837; the sigmoid, `econ.rs` :702 | the width: the margin that moves a row's answer by a factor of e |
| `labor_adjust_firm` | 0.35 a month | `params.rs` :811; `kf`, `econ.rs` :689 and :703 | the share of the way the hands move toward the answer each month |
| `util_target_margin` | 0.03 | `params.rs` :836 | left out: it stands for a normal return on plant, which the programme's hours already carry; kept, every price would sit about 3 per cent above the programme's |

Line numbers are the core's on main at f1c0b83f. Two smoothings beside the game's:

- **The small copy's**, a width of 0.1 and a price step of half that, 0.05.
- **The game's at half capacity**, a width of 0.08. The core's sigmoid of a works' use is half as steep, in logs,
  at half its capacity as at its foot (its slope is (1 − use) / band), so reading the band as the width is
  reading the core at its foot. This one is not asked for by the route; it is reported because the edge of
  stability below turns on it.

**What the speeds imply.** For one good and one row near the answer, in logs, the price moves by −(step / 2)
times the activity's gap, and the hands a share h of the way toward e^(price's gap / width). The two roots of
that pair are complex, with a product of 1 − h + h × step / (2 × width), so a swing shrinks each month by that
product's square root:

| smoothing | width | step | product | a swing a month |
|---|---|---|---|---|
| the game's | 0.04 | 0.08 | 1.000 | neither grows nor dies |
| at half capacity | 0.08 | 0.08 | 0.825 | × 0.91 |
| the small copy's | 0.1 | 0.05 | 0.738 | × 0.86, halved in four or five months |

## The starts and their scales

Fixed and committed before any run.

- **Warm, as the game would start.** The measured run is 1850 into 1900's capability. 1850's state comes from
  the chain 1750, 1800, 1850 (`principles::steps`), each warm from the one before; 1750 has no step before, so it
  starts cold. A step starts from the step before's state at its end (at rest if it came to rest, otherwise at
  the limit): its prices, its rents, and its activities, which are also its supply scale. State is carried by
  the menu's own numbers of goods, sites and rows, never by the programme's columns; a row from abroad is carried
  by the good it brings in. A good new at a step starts at an hour a unit.
- **A row new at a step, or one that ran below 10 units a year at the step before, takes a scale of 10**, the
  cold start's: so a row the step before had no use for can still come in. At 1900 on s1-4types 144 of 390
  columns were new and 100 to 147 took the floor; on s1-all 1,744 of 3,295 were new and 832 to 1,083 took it.
- **Shock.** At 1900, from the programme's own prices, rents and activities, with demand raised by a tenth,
  measured against the programme solved again at the raised demand. Its scale is the warm start's. It starts at
  the answer, so it is a measure of stability.
- **Cold.** Every price an hour a unit, no rent (as the old rule starts), nothing running, and a scale of 10 on
  every row. Ten units a year is far below any demanded good's flow (tin's, the least, is 40,500 kg a year).
- **The limit** is 3,600 months, the game's 300 years. A run also stops when nothing moves by more than a part in
  10^10 in a month.

The supply scale is never the programme's activity, from any start. The chain runs on to 1950 and 2000.

## The measures

Against the programme at the same step, each month:

- **prices**: each demanded good's relative error, weighted by the value of its demand at the programme's prices
  (as the old rule weighs them); and the largest;
- **hours**: the whole hours against the programme's objective;
- **quantities**: each row's activity against the programme's, weighted by its hours: Σ hours × |x − x*| over
  Σ hours × x*; also over the rows of one output and over the joint rows alone;
- **joint value**: a joint row's revenue a unit at the market's prices against the programme's, weighted by the
  programme's revenue of each;
- **rents**: each site's rent against the programme's, weighted by its room.

"Within 1 per cent" is counted as the old rule counts it: the first month with both the weighted price error and
the hours error under 1 per cent. Beside it, the month from which both stayed under it to the end. A round is a
month: 12 rounds a year, 3,600 the game's span.

## Results

### s1-4types (302 goods, 1,238 rows; at 1900 a programme of 136 goods and 33 sites by 390 columns)

The warm chain, at each smoothing: the month the prices and hours first came within 1 per cent, the month from
which they stayed, and the errors at the end (prices, hours, quantities).

| step | the game's | at half capacity | the small copy's |
|---|---|---|---|
| 1750, cold | never; 0.59, 0.027, 0.029 | never; 1.16, 0.018, 0.020 | never; 1.46, 0.021, 0.023 |
| 1800 | month 30, never stays; 0.003, 112, 112 | month 42, never stays; 0.004, 0.025, 0.027 | **month 47, stays from 759** (63 years); 0.001, 0.008, 0.010 |
| 1850 | never; 0.003, 0.026, 0.028 | **month 135, stays from 221** (18 years), at rest at 3,482; 0.002, 0.0004, 0.0007 | **month 28, stays from 696** (58 years); 0.0009, 0.0004, 0.0007 |
| **1900** | never; 0.026, 4×10^18, 4×10^18 | never; 0.049, 8×10^11, 8×10^11 | never; 0.023, 0.21, 0.26 |
| 1950 | never; 0.014, 8×10^7, 8×10^7 | never; 0.029, 4×10^6, 4×10^6 | never; 0.029, 0.28, 0.34 |
| 2000 | never; 0.001, 1.1, 1.2 | never; 0.001, 17, 18 | never; 0.022, 0.057, 0.072 |

At 1900 from each start (end errors: prices, hours, quantities, and the nearest month to the programme, with
the larger of its price and hours errors):

| start | the game's | at half capacity | the small copy's |
|---|---|---|---|
| warm (1850's state) | 0.026, 4×10^18, 4×10^18; nearest at month 66, 0.29 | 0.049, 8×10^11, 8×10^11; month 58, 0.32 | 0.023, 0.21, 0.26; month 85, 0.037 |
| shock (the answer, demand + 10 %) | 0.030, 0.81, 0.88; nearest at month 1, 0.029 | 0.048, 5×10^14, 5×10^14; month 1, 0.023 | 0.011, 0.18, 0.22; month 1, 0.023 |
| cold | 0.62, 2×10^8, 2×10^8; month 774, 0.087 | 1.21, 2×10^10, 2×10^10; month 476, 0.16 | 1.51, 4.2, 4.3; month 80, 1.0 |

The old rule on the same programme: 300 rounds, never within 1 per cent, a weighted price error of 0.88 and an
hours error of 0.996 at the end, and its quantities ran away in 148 of the 300 rounds.

**The shock never comes back.** Its nearest month is its first: from the answer, with the warm start's scale and
the old answer's quantities, the market walks away to the place its scale makes. The gap between warm and shock
is small at the small copy's speeds (0.21 and 0.18 of the hours at the end), so the trouble is the scale's, not
the start's. The gap between warm and cold is large (0.21 against 4.2): a cold start's scale of 10 is far from
any answer.

### s1-all (1,596 goods, 5,167 rows; at 1900 1,191 goods and 388 sites by 3,295 columns) and s2

s2 without its needs is the same programme as s1-all at every step (1,298 columns at 1750, 3,295 at 1900, 4,103
at 1950), as `matter-core.md` found for 1900, so its runs are s1-all's: the market reads only the programme. Its
lines match s1-all's in every measure but the time: all 24 runs.

Nothing settles, at any step, from any start, at any speed. The errors at the end (prices, hours), and in
brackets the nearest month and the larger of its two errors:

| run | the game's | at half capacity | the small copy's |
|---|---|---|---|
| 1750, cold | 150, 110 (month 1, 33) | 145, 47 (month 1, 33) | 76, 5.0 (month 1, 32) |
| 1800, warm | 97, 110 (month 2,519, 77) | 60, 3×10^10 (month 1,124, 2.2) | 23, 322 (month 1,130, 2.1) |
| 1850, warm | 98, 2×10^15 (month 98, 64) | 0.80, 1×10^5 (never under 10^5) | 4.4, 3,100 (month 1,117, 0.72) |
| **1900, warm** | 109, 9×10^24 | 6×10^75, 3×10^21 (month 24, 4.6) | 7×10^35, 8×10^20 (month 52, 226) |
| 1900, shock | 216, 2×10^25 (month 1, 1.6×10^4) | 2×10^38, 6×10^21 (month 1, 0.29) | 4×10^36, 1×10^21 (month 1, 0.45) |
| 1900, cold | 142, 4×10^17 (month 1, 45) | 5×10^28, 9×10^17 (month 1, 45) | 2×10^7, 8×10^15 (month 1, 43) |

From the cold start at 1750 the prices end 76 to 150 times the programme's, weighted: the island's own routes
never come in, and the demanded metals are bought from abroad at a hundred times the island's price. Every warm
step starts from a state already far off, and every run from 1850 on runs away. The shock's first month is
already 0.29 to 0.45 off at the slower speeds and 1.6×10^4 at the game's: the warm start's scale, carried from a
runaway 1850, pulls the hands far from the answer at once. At 1900, 93 goods are made only beside another row's main good; at the end of the warm runs 6 to 14 of
them sit at nought in both the market and the programme, 0 to 8 in the market alone and 49 to 57 in the
programme alone.

The old rule on the same programme, 300 rounds, as `matter-core.md` gives it: never within 1 per cent, a weighted
price error of 0.78 and the hours 6.3 times off at the end. Its errors stay near 1, where the textbook rule's run
away: the old rule's merit order and its rule of prices following cost keep it bounded, and wrong.

### Matter's market, a year at s1-4types, and the time a round

The median of five runs of the warm run at 1900, each of 3,600 months, on a machine shared with other work
(wall-clock, the market being one thread):

| menu | smoothing | a round | twelve rounds | to within 1 per cent from 1850's state |
|---|---|---|---|---|
| s1-4types | the game's | 0.91 ms | 10.9 ms | not within 3,600 months: 3.3 s in all |
| s1-4types | at half capacity | 0.45 ms | 5.4 ms | not within: 1.6 s |
| s1-4types | the small copy's | 0.36 ms | 4.3 ms | not within: 1.3 s |
| s1-all | the game's | 6.1 ms | 73 ms | not within: 22 s |
| s1-all | at half capacity | 3.0 ms | 36 ms | not within: 11 s |
| s1-all | the small copy's | 10.5 ms | 126 ms | not within: 38 s |
| s2 | the game's, at half capacity, the small copy's | 7.0, 2.9, 11.9 ms | 84, 35, 142 ms | the same programme as s1-all, run at the same time as it |

A round costs more when the market swings: the month's make takes more sweeps to find (up to the 1,000 allowed).
In a calm run a round on s1-4types costs about 0.03 ms (the cold run at 1750, 215 columns: 0.033 ms). This is matter's own
market at a few hundred goods. The core's year at 300 goods and 1,200 methods is another measure, not made here.

### Co-products at nought

At 1900 on s1-4types, 19 goods are made only beside another row's main good. At the end of the warm run at the
small copy's speeds, 6 of them sit at nought in both the market and the programme (molybdenite, heterogenite,
malachite, MgO, a calcine's condensate, sphalerite's condensate), none in the market alone, and 8 at nought in
the programme alone. Two of those eight are the trickle the third cause names: gallium oxide at 5×10^4 hours a
kilogram and tellurium oxide at 3×10^4, asked for by idle rows and made by no row that runs. At the game's
speeds every co-product's price ran away with the swings (FeSO4 to 6×10^52).

**Joint rows.** The quantity error on the joint rows stays near 1 at every start (0.87 warm at the small copy's
speeds): the market runs the joint rows the programme does not, and not the ones it does. Their hours are small,
so the whole quantity error (0.26) is mostly the rows of one output. This is not the flip between two joint rows
that a tiny change of demand can cause with the joint value holding: the joint value is wrong too (0.39), and the
hours with it. It is the second cause below. The programme at 1900 crushes and separates lean porphyry copper ore
at 1.8×10^9 kg a year; the market does so at 0.6 kg, and brings in 1.6×10^7 kg of iron from abroad against the
programme's 1.3×10^7.

## What emerged

1. **The faults are mended.** The programme's answer is a rest point of the textbook rule when the scale is the
   programme's activity: the first month leaves it by less than a part in 10^12 on s1-4types, at all three
   speeds, and ten years leave it by less than a part in 10^5. So the route's reading holds as far as the rest
   point goes: the verdict's "no rule exists" was the old rule's two faults.
2. **The game's speeds are on the edge of stability.** `price_flow` is twice `util_band`, which for one good
   leaves a swing undamped; chains and loops tip it over. Read at half capacity (width 0.08), or at the small
   copy's speeds, swings die for one good, and on s1-4types the market settles at 1800 and 1850.
3. **A new route cannot come in from a small scale.** When the warm start's scale for a new or idle row is 10,
   the row needs a margin of width × ln(what is wanted / 10) to make what is wanted: at the small copy's width,
   1.9 (190 per cent) for 1.8×10^9 kg. While it waits, the market imports at a hundred times the island's price,
   and the route's own goods are cheap because nobody downstream yet asks for them. 1900's capability brings 144
   new columns of 390 on s1-4types, and that is where every run on it fails; on s1-all (1,744 new of 3,295)
   nothing had settled before.
4. **A trickle with nothing made has no price.** A row that loses money still asks scale × e^(margin / width),
   which is small but not nought, and a good asked for and not made at all has an excess demand of 1 whatever the
   size of the ask. Its price climbs 8 per cent a month without end. On s1-all this goes further: prices of whole
   chains climb together, so hours become a small part of every cost, every row's margin looks good at any
   scale, and the activities run to 10^20 and more.

A side trial, not adopted: letting prices read each row's effective ask (what it could use given what it got of
its other inputs) in place of its notional one kept the game's speeds on s1-4types from running to 10^18, but
settled nothing, and at the small copy's speeds it did worse at 1850 (an hours error of 0.026 against 0.0004).
It is `Smoothing::effective()`, and `--smoothing effective` runs it.

## What it means for step 5's design study

These are results; which design follows from them is the study's to judge.

- The four rules of interface 2 (`core-interfaces.md`) are what the textbook rule is, and with them mended the
  programme's answer is the market's rest point. The bench is a witness that they are the right rules at rest.
- It is not a witness that they reach the rest from where a game starts. Each of the three causes is met by
  something step 5 or its interfaces plan: capacity built as plants bounds a row's answer (cause 1 and the
  runaways); a plant as a project, built when demand outruns capacity, brings a new route in whole rather than
  from a scale of 10 (cause 2); a door abroad for every good, interface 3, puts a ceiling on a good nobody makes
  (cause 3).
- The speeds matter as much as the rules. At the game's (`price_flow` 0.08 against `util_band` 0.04) a lone good
  sits on the edge; at half the slope it does not.

**Beside the route's 6 to 19 months.** The route cites, from an earlier small model not in the repository,
co-products settling again in 6 to 19 months after a shock of a tenth and single goods in 6 to 11. That model
took its supply scale and its costs from the programme's own answer. Here, with the scale the game would have, the
shock never comes back within 300 years, at any speed, and the best warm runs come within 1 per cent in 28 to
135 months and stay from month 221 to 759, at 1800 and 1850 only.

## Left open

- No `core` rule (the core's own stock-and-markup rule copied): the probe builds that.
- The probe's four hand cases: the probe had not landed when this ran.
- A hand-back of what a starved row cannot use to the other rows that asked (here it goes to final demand or is
  thrown away). It would change the way from a cold start, not the rest point.
- The books in a runaway's unsettled months (above, the rule's step 3): a repair that finds the make exactly
  when the sweeps run out was not built.
- The runs are on the generic endowment at the island's 40,000 km² and 135,000 people; the menus' numbers rest on
  rows not yet read against their sources.
