# Machines

**`machines.adopt_wagonways` stays off: switched on, it leaves every island
with no railway** (all sixteen in `sens-machines.md`), because the rails the
collieries lay at a loss in their first wagonways are what teach the island
to roll rails at all ("Decisions", below).

Machines that are bought where they pay, that keep getting better, and steel
that matters. Off under the port
(`machines.enabled = false`), on under the game's rules; the code is
`crates/isostate-core/src/machines.rs`, the content changes are
`machines_content` in `content.rs`, and the numbers below come from
`examples/machines.rs`.

## What was wrong

The port gives the land three kinds of machine: pumps and wagonways in the
mines from the start, and farm machinery late in the century. Each is bought
per unit of output whatever it costs, each adds a fixed amount for ever, and
the quarries and clay pits, a fifth of all hands, get none. Three things
followed (`dx-growth.md`, `dx-cycles.md` section 7):

- **History stopped about 1800.** Husbandry had spread by 1790 and tools were
  near their ceiling by 1840. After that nothing raised what a worker on the
  land produces, and three quarters of labour works the land. Output per
  worker fell in the quarries and collieries all century as five times the
  people worked the same ground.
- **Farm machinery arrived as a famine.** The year a town learned of it, every
  farm there bought it in full at any price. Machinery's price rose up to
  thirtyfold and stayed high for twenty years, the pumps went short, and the
  real wage fell by up to a quarter.
- **The converter was found and never built.** Its plant cost five times what
  its steel could carry, it started from nothing while crucible steel stood at
  the top of its learning curve, and a steel rail sold as an iron one.

## What it does

**1. A machine is bought where it pays.** For a farm, the machine's gain on a
unit of grain is the grain's price times the share of that grain the machine
is owed, `boost / (1 + all boosts)`; its cost is the machinery that unit
takes. Both are reckoned at the prices the town's farms hire on, the prices
they expect for the month (`pexp`), not the month's market price; when the
year's land is let the same sum is done on the year's average prices. Farms
differ (the size of a field, the
lie of the land), so they do not all cross from "does not pay" to "pays" at
once: none take the machine where it only earns its cost, all of those who
know how take it where it earns its cost `1 + adopt_span` times over, and a
share in proportion between. A farm that takes the machine buys for its own
output, which is `1 + boost` times that of a farm without one. So a town's
farms ask for the machinery that fully equipped farms need, for the share of
farms that buy: those who know how, times the share of them it pays. When
machinery is dear fewer farms buy, and the price stops where the market
clears instead of running to the ceiling.

**2. A machine stands for years.** Each town keeps, for each use, the share of
its farms (or pits, each counted by what it makes with no machine) whose
machines are standing. At the end of every month it moves one part in
`life_months` towards the share that keeps its machines up (at the prices then
expected for the next month) and was supplied that month (the share of the
town's demand for machinery, or for rails, that its market filled). What a
machine adds comes from the machines standing; what is bought comes from who
keeps theirs up. Counted in machines the two are one account: if an equipped
farm's machines are `input * life_months` for each unit it grows a month,
then replacing what wears out and adding what is new comes to `input` a unit
for every farm that keeps them up, which is what point 1 buys. A month the
engine works cannot deliver does not flood the pits; years of it do. Settlers bring their engines with them: a new town
starts from what its people keep up. This reaches the mines too: their pumps
and wagonways are bought as the port buys them, but what they add now follows
eight years of deliveries, not last month's.

**A district changing market.** With `machines.donor_stock = true`,
land around a new town keeps the shares equipped in the market
it belonged to in December. Use the same old market as for
[the wage at founding](towns.md), even if the wage rule is off.
The shares apply to the land served, so the former market keeps
the same shares on its remaining ground. There is no order,
delivery or payment for the transfer. Each market then replaces
what wears out according to its own deliveries. With no former
market or no month on record, use the usual opening rule.

The option matters even before the first monthly orders. In
[the shaft and clamp comparison](../designs/matter-compile.md#trying-a-different-bill-for-the-same-works)
on landfall 4, Garby first judged a pit at the end of 1829.
Its old market, Wolfbrook, had no pumps or wagonways at work
on iron ore. The ordinary estimate for Garby counted both.
They multiplied output at given work by 3.6. The credit for
the pit came to 337.59 local monthly wages, against ten
required. It opened. The island raised 1.73 loads a month
in 1830.

Replay just that review from the same December, giving Garby
the shares from Wolfbrook. The credit fell to 4.72 and the
pit stayed shut. The first year with at least a load of ore
a month was 1832. Even so, over 1830–1850 the island made
7.89 loads of bars a month in place of 5.85. Leaving the rule
on after that one review gave the same annual outputs of ore,
bars and tools through 1850. This comparison says little about
a district with several old markets. It uses only the one at
the site of the new town. The rule stays off.

**3. Machines get better with the steel poured.** Quality is
`(1 + Q / quality_Q0) ^ quality_b`, where Q is all the steel the island has
made, by any method; it stops at `quality_cap`. This is the law the methods'
own learning curves follow, applied to the engine builders: no dates, no
jumps. Quality multiplies what pumps, wagonways and farm machines add.

**4. Better machines reach the quarries and clay pits.** A machine of quality
q adds `quarry_reach * (q - 1)` to a quarry's or a pit's output, for
`quarry_input` of machinery per unit, where the town knows the pump (the steam
engine is what a crane and a pug mill run on). The engines of 1750 add nothing
there; by 1850 they are worth having in most quarries. Bought by the rule of
point 1.

Which land has which machines is read from each sector's card (since 11
December 2026; before, from its name): a sector whose card says `mine` has the
pumps and wagonways; one that works tilled ground (`field = "fertility"`) the
farm's machinery, nitrogen and breeding and husbandry's lift; one that works
grazing (`field = "pasture"`) breeding and husbandry's lift; and one that digs
and is no mine (`digs`, the quarry and the clay pit) the quarry's machinery.

**5. A new method starts from what the trade knows.** A learned method (one
that starts clumsy and climbs a curve) of making a good for which an earlier
learned method was found before it (in the same year, the one the content
lists first) has `inherit` of that method's skill, if that is more than its
own (and never more than the whole of it). The rule asks only that the earlier
method was found, not that anyone still works it. On this island that is the
converter after crucible steel and the steel rail mill after the rolling mill.
It is a floor, not a gift, and it is worked out again every time the methods'
skills are (`firms::update_productivity`), from the earlier method's skill as
it then stands: once the new method's own curve passes it, the method is on
its own.

**6. Content** (`machines_content`, applied in `default_content`):

- The converter's and the steel rail mill's plant cost `MACHINES_PLANT_SCALE`
  (0.3) of the port's. The port's converter needs 150 bricks and 2 machinery
  for each unit of monthly capacity: 410 at the content's base prices. That
  is 1.6 times a rolling mill (100 bricks and 1 machinery, 250), and never
  more than twice one at any prices, but nearly seven times a crucible steel
  works (30 bricks and 15 clay, 60). This page used to say about a thousand,
  five times a rolling mill. A thousand is what it costs with bricks at about
  three times their base price and machinery a third above its own, and at
  the hurdle rate (12 per cent a year, on 85 per cent of capacity) that is 12
  a unit of steel in capital alone, where crucible steel at the same prices
  carries 2; the "five times" fits no prices. Cut to three tenths, the converter's plant is 123 at base prices
  and the steel rail mill's 96 (from 321); the engine works' (466), the
  rolling mill's and the coke furnace's (147) are all dearer.
- A steel rail outlasts iron ones several times over. There is one good,
  "rails", counted in iron rails, so a ton of steel rail is entered as the
  three iron rails it stands in for (`MACHINES_STEEL_RAIL_WORTH`): the mill
  takes a third of the steel per rail.
- Discovery thresholds (`MACHINES_THRESHOLDS`): converter at 2.8 million of
  steel and 90,000 of machinery (the port's had 30,000 and 170,000); steel
  rail mill at 3.3 million of steel, 350,000 of rails and 150,000 of
  machinery (2.5 million, 400,000 and 300,000). The converter's third
  threshold, 220 years of the iron the island made a year in its warm-up, is
  the port's and is left as it is; discovery waits on the least advanced of
  the three (`tech::discovery`).

The mines' pumps and wagonways are still bought as the port buys them, on
purpose (see "Decisions").

To run the game's rules without the content changes, give the sweep or a run
the port's content file: `--rules game --content data/content.toml`
(`--content port` in `examples/machines.rs`).

## The numbers

| `machines.` | value | |
|---|---|---|
| `enabled` | false; true in the game | |
| `adopt_span` | 6 | a machine is taken by all only where it earns its cost seven times over |
| `adopt_pumps`, `adopt_wagonways` | false | the mines buy as the port does; `adopt_wagonways` on leaves the island with no railway (above) |
| `life_months` | 96 | a machine stands eight years |
| `quality_Q0`, `quality_b`, `quality_cap` | 1,000,000; 0.6; 4 | quality 2 at 2.2 million of steel, 4 at 9 million |
| `quarry_reach` | 1 | a quarry's machine adds q - 1 |
| `quarry_input` | 0.001 | machinery per unit of stone or clay (a farm's and a pump's is 0.0004) |
| `inherit` | 0.5 | half the predecessor's skill |

## What the sweeps showed

Sixteen seeds to 1900, mean and range over seeds, from
`cargo run --release -p isostate-core --example machines -- --seeds 1-16 --rules port|game [--families 6]` (as it was then; since 3 December 2026 the example plays the game's rules alone).
"Game" in this section and under "Decisions" is the game's rules as they were
then, the port with the machines and their content and nothing else; these
numbers are the record of how the machines were built and cannot be read
from today's sweep, which is under "In today's game" at the end.
Real wages are five-year means (1800 is 1798 to 1802, 1900 is 1896 to 1900)
over the mean of 1750 to 1752, on the model's own index (the 1750 basket,
what the sweep's `real_wage` is) and on a chained index of what was actually
bought, which the example links year by year itself.

| | port | game | port, six families | game, six families |
|---|---|---|---|---|
| real wage 1800 | 1.32 [1.22 .. 1.43] | 1.32 [1.24 .. 1.38] | 1.33 [1.07 .. 1.43] | 1.34 [1.28 .. 1.43] |
| real wage 1850 | 1.31 [1.15 .. 1.57] | 1.53 [1.40 .. 1.72] | 1.34 [1.14 .. 1.60] | 1.66 [1.46 .. 1.90] |
| real wage 1900 | 1.31 [1.17 .. 1.42] | 2.08 [1.89 .. 2.21] | 1.34 [1.22 .. 1.41] | 2.16 [1.92 .. 2.32] |
| lowest five-year mean, 1855-85 | 1.09 [0.86 .. 1.40] | 1.57 [1.40 .. 1.82] | 1.27 [1.10 .. 1.45] | 1.74 [1.42 .. 2.02] |
| 1890s over 1850 | 1.01 [0.89 .. 1.19] | 1.36 [1.28 .. 1.41] | 1.01 [0.87 .. 1.21] | 1.31 [1.17 .. 1.45] |
| the same, chained index | 1.10 [0.95 .. 1.31] | 1.54 [1.41 .. 1.61] | 1.12 [0.93 .. 1.38] | 1.51 [1.38 .. 1.68] |
| machinery's peak price after 1850, over its usual price (median of 1836-50) | 14.9 [0.9 .. 31.3] | 2.5 [1.3 .. 4.2] | 8.4 [0.9 .. 18.7] | 2.3 [0.8 .. 5.2] |
| years after 1850 with machinery above three times usual | 14 [0 .. 26] | 1 [0 .. 4] | 9 [0 .. 19] | 2 [0 .. 13] |
| farm output per worker-month 1800 / 1850 / 1900 | 13.1 / 14.2 / 17.9 | 13.1 / 15.4 / 37.8 | 13.2 / 16.2 / 18.7 | 13.6 / 19.8 / 40.4 |
| quarry | 7.6 / 6.9 / 6.1 | 7.7 / 10.6 / 17.9 | 7.7 / 6.9 / 6.1 | 7.7 / 11.2 / 18.7 |
| colliery | 19.8 / 16.3 / 13.5 | 21.7 / 28.2 / 41.8 | 19.5 / 15.8 / 13.7 | 22.5 / 30.0 / 45.6 |
| converter first built | 1892 in 6 of 16 | 1855 [1824 .. 1881] | 1873 in 4 of 16 | 1850 [1839 .. 1867] |
| converter's share of steel, 1880 | 0 | 0.70 [0.00 .. 1.00] | 0.01 | 0.97 [0.55 .. 1.00] |
| steel rail mill first built | 1882 in 3 of 16 | 1862 [1842 .. 1882] | 1893 in 1 of 16 | 1856 [1815 .. 1874] |
| steel rails' share of rails, 1890 | 0 | 0.86 [0.20 .. 1.00] | 0 | 0.96 [0.69 .. 1.00] |

No run failed the monthly money check. The port's columns are the first
helper's; the port has not moved since (the golden test, and seed 3's files
against the night's baseline), so they were not run again. The game's columns
are the review's, after the two changes described under "Decisions".

In the sweep's own scorecard (`--rules game` against the port, seeds 1 to 8
and again 9 to 16, which nothing was tuned on) the real wage is 1.32, 1.58
and 2.10 times its 1750 level in 1800, 1850 and 1900 on the first eight seeds
and 1.32, 1.51 and 2.07 on the second eight, against 1.33, 1.34, 1.29 and
1.34, 1.27, 1.32 for the port. The facts that move clear of the spread
between seeds in both sets are the 1900 real wage and output per head (2.60
against 1.46), the urban and industry shares of 1900 (0.27 and 0.29 against
0.24 and 0.25), steel rails' share, half the alarms in the news, a sixth
less woodland with more pasture and wild land, and the median life of a works
that closed (15 years against 12). Output per head now peaks in 1896 on
average instead of 1867. The first railway (1830 against 1828), the railway's
length and the 1800 wage do not move outside the spread. Farm machinery is
found about ten years sooner (1832 against 1843): its threshold is in
machinery made, and the quarries' buying adds to that.

One fact moves the wrong way. The works are smaller at the top: the ninth
tenth of works is 2.3 times its method's usual size against 2.9 (every seed
of sixteen), and 1.6 against 2.5 with six families. Not traced. There are
twice as many engine works in 1900 (1,140 against 570, and larger: 3.6 units
each against 2.3), so the count is of a different mix of trades; whether the
big works of other trades are also fewer is for the works mechanism's sweep
to say once the two are together.

What each part does alone (eight seeds, model's index):

| | lowest 1855-85 | 1890s over 1850 | machinery peak over usual |
|---|---|---|---|
| port | 1.10 [0.86 .. 1.40] | 0.97 [0.89 .. 1.07] | 11.3 [0.9 .. 24.7] |
| bought where they pay, standing eight years; no quality, no inheritance | 1.27 [1.12 .. 1.39] | 0.98 [0.88 .. 1.08] | 3.7 [1.5 .. 5.6] |
| the whole of `machines`, port's content | 1.59 [1.37 .. 1.84] | 1.32 [1.21 .. 1.40] | 2.2 [1.0 .. 3.6] |
| the game (with the content) | 1.61 [1.41 .. 1.82] | 1.36 [1.28 .. 1.41] | 2.2 [1.3 .. 3.5] |

So the first rule ends the famine and adds no growth; quality gives the
growth; the steel content gives the converter and the steel rail their story
and a little more growth through the steel poured (18,700 a month in 1900
against 10,900 without the content and 7,000 in the port).

Settings far outside anything sensible were tried on seeds 3 and 7 under the
game's rules, to see what breaks: `adopt_span` 0, 0.01 and 100 with
`life_months` 0 and 2,400; `quality_b` 0 and 2 with `quality_cap` 0 and 50
and `quality_Q0` 0 and a million million; `quarry_reach` 0 and 20 with
`quarry_input` 0 and 1 and `inherit` 0 and 5. Of 44 runs, 42 finished and
kept their money. The two that did not are both seeds at `quality_b` 2,
`quality_cap` 50, `quality_Q0` 0, where every machine becomes fifty times
better in the month the first steel is poured: the monthly money check fails
that year by a few millionths. It fails the same way with the first
version's purchases, so it is the port's month that cannot settle a
fifty-fold jump in what every mine raises, not the machines' accounts; no
setting near the game's moves quality by more than a hundredth in a month.
On the first version, `quality_b` 2 with a cap of 50 and the game's
`quality_Q0` gave a 1900 wage of 2.9: steep, not runaway. And `quality_Q0` 0
with the game's cap of 4 and machines that stand a month gave 2.5 in 1850
and 2.1 in 1900: where the cap is reached early the gain is taken back, as
five times the people work the same land with nothing getting better, which
is the port's story after 1800.

## Decisions

- **Pumps and wagonways stay as the port buys them.** Measured both ways (on
  an earlier setting of the other numbers, eight seeds). With the rule on
  both, the 1800 real wage was 1.17 [1.11 .. 1.21] against 1.32
  [1.28 .. 1.39] and the steel rail mill was never found: the collieries lay
  their first wagonways at a loss, and those rails are what teach the island
  to roll rails and build railways. The rule on pumps alone changed nothing
  beyond the spread between seeds (1800 wage 1.30 against 1.32, peak price
  4.5 against 4.8). Both switches are there to measure again.
- **Quality counts all steel, not the converter's.** Counting only converter
  steel was the first design. Discovery is a yearly draw, and in one seed of
  sixteen the converter came in 1889: quality stayed at 1.05 and the wage of
  the 1890s was below 1850's. On all steel the worst seed of sixteen grows by
  a fifth. It also spreads the gain: quality is 2 by 1850, so 1800 to 1850 is
  no longer flat (1.16 times on the model's index, from 0.99), and machinery
  demand builds over fifty years instead of arriving in ten.
- **A farm that buys, buys for its own output** (changed in review). The
  first version asked for `input` times the share of farms that buy times the
  whole sector's output, as if the farms with machines grew only what the
  average farm grows. A farm with a machine grows `1 + boost` times what one
  without does, and its gain was reckoned on that, so its machinery has to be
  too: with three farms in ten equipped and a machine that adds 160 per cent
  the town was asking for 57 per cent of what its own sum says those farms
  need. The two agree where no farm or every farm has the machine. Sixteen
  seeds, before and after, at `adopt_span` 4: wage 1850 1.59 and 1.52, 1900
  2.13 and 2.07, 1890s over 1850 1.33 and 1.35, machinery's peak 2.4
  [1.3 .. 3.9] and 3.0 [1.3 .. 5.3], years above three times usual 0 [0 .. 2]
  and 2 [0 .. 9] (with families 2 [0 .. 11] and 4 [0 .. 20]). The growth is
  the same; the farms' true demand presses the engine works harder.
- **`adopt_span` 6.** At 1 (all farms buy once the machine earns twice its
  cost) machinery's price still peaked at 7 times usual and stayed above 3
  times for 23 years, because a farm machine earns six or seven times its
  cost at usual prices and the engine works answer slowly (below); at 4 the
  peak was 4.8 and 13 years (both on the first design of quality). The first
  version settled on 4. With the farms buying for their own output, 6 gives
  back the calm 4 had: peak 2.5 [1.3 .. 4.2] against 3.0 [1.3 .. 5.3], years
  above three times usual 1 [0 .. 4] against 2 [0 .. 9], and with families
  2.3 [0.8 .. 5.2] and 2 [0 .. 13] against 2.8 [1.2 .. 6.3] and 4 [0 .. 20].
  It costs nothing that sixteen seeds can show: the 1900 wage is 2.08 against
  2.07 (2.16 against 2.12 with families), and 0.83 of farms have the machine
  in 1900 against 0.86.
- **`quality_b` 0.6.** On all steel with `quality_Q0` a million: 0.5 gives
  1890s over 1850 of 1.28 [1.18 .. 1.42] and never reaches the cap; 0.6 gives
  1.33 [1.21 .. 1.45] and reaches the cap of 4 in the late 1890s in about half
  the seeds; 0.7 reaches it in every seed by 1900 with no more growth to show.
  With six families 0.5 left one seed at 1.04. (Measured by the first helper,
  before the two changes above; at the final numbers 0.6 gives 1.36
  [1.28 .. 1.41], and 1.31 [1.17 .. 1.45] with families. The other exponents
  were not run again.)

## Why machinery capacity answers so slowly

Both probes saw machinery's output take 28 years to rise sixfold at twenty
times the usual price. The cause is in two lines of the port:

- A works with anything on order counts as building (`firms::review`), and a
  building works may not grow. An order asks each month for a quarter of what
  is still outstanding (`econ::step_month`, `f_order * 0.25`), so it shrinks
  geometrically and is only struck off when the goods still on order are
  below a millionth of a unit (or the capacity below a billionth): about 70
  months for an engine works' bricks even when every delivery is filled. A
  works can therefore grow once in six or seven years, by half at most.
- So capacity comes from new works, and entry allows one a year per town and
  method, two when the return is above 0.8, each of 0.4 or 0.8 of the usual
  size. An engine works' usual size is 3 units a month.

Seed 7 of the port, 1868 to 1880: machinery's price between 9 and 25 times
usual throughout; the number of engine works rises from 287 to 670, 32 a
year, which is two per town; capacity per works stays between 1.4 and 1.6;
and 97 to 100 per cent of them count as building in every one of those years.

The works mechanism (`night/works`, now in the game's rules) changes the first
line: a works has finished building when under a twentieth of its capacity is
still on order. It changes the second too: a new works is sized to its town's
market and comes one at a time, never two a year in one town and method, nor
doubled (`works.md`).
See the first worry below.

## In company with the works mechanism

The two were tried together in review: `night/works` (at 96f7dbc) laid over
this branch in a scratch copy, nothing committed, and
`examples/machines.rs` run on seeds 1 to 8. Five-year means on the model's
index; "peak" is machinery's highest yearly price after 1850 over its usual
price, "years" the years it spends above three times usual.

Without families, to see which part does what (these five at `adopt_span` 4):

| works, and | wage 1900 | lowest 1855-85 | 1890s over 1850 | peak | years | converter's share 1880 | steel rails' share 1890 | steel a month 1900 |
|---|---|---|---|---|---|---|---|---|
| nothing of machines | 1.52 [1.45 .. 1.60] | 1.23 [0.91 .. 1.45] | 1.01 [0.86 .. 1.07] | 12.4 [3.4 .. 21.9] | 11 [1 .. 16] | 0 | 0 | |
| machines, port's content, `inherit` 0 | 2.59 [2.43 .. 2.79] | 1.95 [1.43 .. 2.34] | 1.42 [1.08 .. 1.87] | 3.7 [1.2 .. 7.9] | 2 [0 .. 7] | 0 | 0 | |
| machines, the game's content, `inherit` 0 | 2.58 [2.42 .. 2.70] | 2.00 [1.66 .. 2.31] | 1.42 [1.09 .. 1.73] | 3.5 [1.3 .. 8.0] | 2 [0 .. 7] | 0 | 0 | 20,600 |
| machines, port's content, `inherit` 0.5 | 2.48 [2.35 .. 2.58] | 1.90 [1.43 .. 2.22] | 1.36 [1.04 .. 1.80] | 4.7 [1.4 .. 8.2] | 4 [0 .. 9] | 0.78 | 0.01 | 30,100 |
| the whole game | 2.22 [1.43 .. 2.63] | 1.88 [1.52 .. 2.13] | 1.23 [0.87 .. 1.51] | 5.0 [1.9 .. 9.4] | 8 [0 .. 20] | 0.91 | 0.18 | 44,200 |

At the final numbers (`adopt_span` 6), without families and then with six,
which is how a game is played:

| works, and | wage 1900 | lowest 1855-85 | 1890s over 1850 | the same, chained | peak | years | converter's share 1880 | steel rails' share 1890 |
|---|---|---|---|---|---|---|---|---|
| the whole game, no families | 2.27 [2.02 .. 2.61] | 1.82 [1.51 .. 2.08] | 1.24 [1.07 .. 1.32] | 1.54 [1.30 .. 1.65] | 4.5 [2.4 .. 7.4] | 7 [0 .. 18] | 0.93 | 0.24 |
| the whole game, six families | 2.05 [1.68 .. 2.39] | 1.92 [1.32 .. 2.18] | 1.04 [0.93 .. 1.27] | 1.33 [1.10 .. 1.72] | 7.9 [2.3 .. 21.1] | 6 [0 .. 12] | 1.00 | 0.67 |
| six families, `inherit` 0 | 2.50 [2.13 .. 2.65] | 2.18 [1.75 .. 2.47] | 1.15 [0.94 .. 1.41] | 1.32 [1.13 .. 1.68] | 3.1 [1.9 .. 4.1] | 2 [0 .. 5] | 0.01 | 0.12 |
| six families, `inherit` 0.5 on the port's content | 2.31 [1.98 .. 2.47] | 2.15 [1.93 .. 2.37] | 1.06 [0.82 .. 1.45] | 1.29 [1.02 .. 1.78] | 3.8 [2.2 .. 5.3] | 3 [0 .. 6] | 0.94 | 0 |
| six families, `quality_Q0` 3 million | 1.90 [1.49 .. 2.16] | 1.62 [1.48 .. 1.81] | 1.20 [0.88 .. 1.32] | 1.51 [1.28 .. 1.60] | 5.4 [2.4 .. 7.7] | 7 [0 .. 15] | 0.85 | 0.80 |

No run of these failed the money check. What they say:

- **The machines do their work beside the works mechanism.** It keeps the
  port's machinery famine on its own (peak 12 times usual); with the machines
  the famine goes and the 1900 wage is 2.5 to 2.6, higher than either alone.
- **The converter's numbers do not carry over.** Under the works rules the
  cheap plant alone no longer gets a converter built, inheritance alone gets
  it four fifths of the steel by 1880, and the two together pour twice the
  steel (44,000 a month and more against 19,000 here) and cost the 1900 wage
  a seventh without families and a fifth with them (2.05 against 2.50), with
  machinery up to twenty times its usual price in the worst seed. At
  `adopt_span` 4 two seeds of eight ended the 1890s below 1850 (seed 4: 1.43
  in 1900, machinery at 200 to 320 from 1891 on, ten times its price of the
  1880s, and a third of its farms' machines given up); at 6 none does without
  families. The first helper saw this coming from a stand-in for the building
  rule, which made it look worse than it is (a 1900 wage of 1.54
  [0.80 .. 2.08]); their reading of one seed was that converter works which
  may grow by half a year, in a method whose skill doubles in a few years,
  overshoot the steel market and drag iron and the toolmakers after it. I
  did not trace it further.
- **The quality curve arrives too soon there.** The works rules pour more
  steel from the start, so quality is 2.2 to 2.5 in 1850 (2.0 to 2.1 here) and at the cap
  of 4 in every seed and every row by 1900, by 1875 to 1885 in the three
  seeds looked at. With six families that leaves the 1890s where 1850 was on
  the model's index (1.04 to 1.15) whatever the converter does, though the
  1900 wage is as high as 2.5: the growth has moved into the first half of
  the century.
  A slower curve (`quality_Q0` 3 million: quality 1.6 in 1850, 3.0 in 1900)
  spreads it out again but, with the converter on, lowers the whole path.
- **The steel rail does not carry over either**: 0.18 to 0.24 of rails in
  1890 without families and 0.67 with, against 0.86 and 0.96 here.

So when the two are merged, the converter's three numbers (`inherit`,
`MACHINES_PLANT_SCALE`, `MACHINES_STEEL_RAIL_WORTH`) and the quality curve
(`quality_Q0`, `quality_b`, `quality_cap`) need tuning again together, on
many seeds, with the works rules and six families on. Until that is done the
safe setting is `machines.inherit = 0`: under the works rules it leaves the
converter unbuilt, and it is the best row of both tables in everything else.

**Since merged.** The life cycle for works is now in the game's rules beside
the machines, the merchants' prices, the curve and the harvests, at its
reviewed numbers (`works.md`, "In company with the rest of the game"; seeds
1 to 12, six families). The wage did not suffer as the trial above feared:
1.56, 2.51 and 2.80 in 1800, 1850 and 1900 for 1.42, 1.84 and 2.45 without
the life cycle, higher on every island. The rest is as foretold. The
converter makes all the steel by 1880 but is found between 1816 and 1830 in
three seeds of six; steel rails are a quarter of rails in 1890 where they
were all of them, iron being half the price it was; and growth has moved
forward, the wage hardly rising after the 1850s. `inherit = 0` gives 2.98 in
1900 for 2.80 on seeds 1 to 6 and no converter; it was left at 0.5, since a
game without a converter is the poorer for it and the wage is not in
danger. The tuning asked for above is still to do, and the steel rail has
gone further the same way since: in today's game it is two thousandths of
the rails of 1890 ("In today's game", below).

## In company with the merchants' prices and the curve

Everything above was measured on the port with the machines alone. When they
were merged into the game's rules the merchants' prices (`prices.md`) and the
Engel curve (`engel.md`) were already there, so the three were run together:
seeds 1 to 6 and then 7 to 12, six families, to 1900, the game's rules before
the machines and with them (`core-steps/machines-before`, `machines-after`,
`machines-s7-12-before` and `machines-s7-12` under `.claude/night/reports/`),
and this page's own example on sixteen seeds with six families and with none
(`core-steps/machines-example-f6` and `-f0`). No run failed. Seeds 1 to 6, the
tally seed for seed, and beside it what the machines did alone:

| six families | prices and curve | with the machines | tally | alone (port, then machines) |
|---|---|---|---|---|
| real wage 1800, 1750 basket (1750 = 1) | 1.40 | 1.42 | 4/2 | 1.33, 1.34 |
| real wage 1850 | 1.49 | 1.95 | 6/0* | 1.34, 1.66 |
| real wage 1900 | 1.45 | 2.48 | 6/0* | 1.34, 2.16 |
| real wage 1900, chained | 1.77 | 3.36 | 6/0* | |
| output per head 1900 (1750 = 1) | 1.50 | 2.60 | 6/0* | 1.46, 2.60 (no families) |
| the year output per head peaks | 1858 | 1888 | 6/0* | 1867, 1896 (no families) |
| towns: share of people, 1900 | 0.320 | 0.432 | 6/0* | 0.24, 0.27 (no families) |
| works: share of labour, 1900 | 0.354 | 0.491 | 6/0* | 0.25, 0.29 (no families) |
| land: share of labour, 1900 | 0.364 | 0.259 | 0/6* | |
| grain output 1900 (1750 = 1) | 7.48 | 10.40 | 6/0* | |
| food, comfort: share of budgets, 1900 | 0.266, 0.145 | 0.150, 0.256 | 0/6*, 6/0* | |
| works standing, 1900 | 6,366 | 6,805 | 5/1 | |
| the ninth tenth of works, size | 2.69 | 1.95 | 0/6* | 2.5, 1.6 |
| median life of a works that closed | 14.8 | 17.5 | 6/0* | 12, 15 (no families) |
| town cells, 1900 | 94.8 | 123.8 | 6/0* | |
| industry cells, 1850 and 1900 | 575, 945 | 668, 959 | 6/0, 5/1 | |
| railway km, 1850 and 1900 | 1,045, 1,077 | 981, 1,003 | 1/5, 2/4 | |
| converter's share of steel, 1880 | 0 | 0.85 [0.13 .. 1.00] | 6/0* | 0.01, 0.97 |
| steel rails' share of rails, 1890 | 0 | 0.90 [0.49 .. 1.00] | 6/0* | 0, 0.96 |
| farm machinery found | 1840 | 1827 | 0/5 | 1843, 1832 (no families) |
| price swings: grain, iron, rails, cloth | 0.032, 0.128, 0.150, 0.024 | 0.026, 0.121, 0.141, 0.018 | cloth 0/6* | |
| farm zigzag | 0.84 | 0.56 | 0/6* | |
| famine notices, alarms a run | 3.3, 2.2 | 1.5, 0.8 | 0/5, 1/3 | |
| seconds a run, back to back | 17 | 18 to 20 | | |

Seeds 7 to 12 say the same: the wage 1.45, 1.74 and 2.44 for 1.47, 1.42 and
1.43, output per head in 1900 2.54 for 1.49, towns 0.433 for 0.327, works'
labour 0.495 for 0.362, 6,892 works for 6,278 with the ninth tenth at 1.86 for
2.67, town cells 125 for 97, the converter 0.99 of steel in 1880 and steel
rails 0.99 of rails in 1890, the zigzag 0.64 for 0.92, famine notices 2.2 for
3.3. The railway of 1900 is the same length there (1,076 km for 1,078) and 7
per cent shorter on seeds 1 to 6 (two islands up, four down), so I read
nothing into it; on seeds 7 to 12 the line of 1850 is a third longer (941 km
for 700, every island), because the first line is laid nine years sooner.

And the example's own numbers on sixteen seeds, beside the columns of "What
the sweeps showed" (five-year means, the model's index unless said):

| | alone, six families | in company, six families | in company, no families |
|---|---|---|---|
| real wage 1800 / 1850 / 1900 | 1.34 / 1.66 / 2.16 | 1.46 / 1.87 / 2.51 | 1.42 / 1.75 / 2.47 |
| lowest five-year mean, 1855-85 | 1.74 [1.42 .. 2.02] | 2.04 [1.65 .. 2.35] | 1.86 [1.58 .. 2.26] |
| 1890s over 1850 | 1.31 [1.17 .. 1.45] | 1.35 [1.15 .. 1.53] | 1.41 [1.18 .. 1.60] |
| the same, chained index | 1.51 [1.38 .. 1.68] | 1.53 [1.33 .. 1.67] | 1.57 [1.38 .. 1.72] |
| machinery's peak after 1850 over usual | 2.3 [0.8 .. 5.2] | 1.4 [0.8 .. 2.7] | 1.6 [0.7 .. 2.7] |
| years above three times usual | 2 [0 .. 13] | 0 in every seed | 0 in every seed |
| farm output per worker-month 1800 / 1850 / 1900 | 13.6 / 19.8 / 40.4 | 14.1 / 23.5 / 51.7 | 13.5 / 19.2 / 50.4 |
| quarry | 7.7 / 11.2 / 18.7 | 7.9 / 11.9 / 21.5 | 7.7 / 11.2 / 21.4 |
| colliery | 22.5 / 30.0 / 45.6 | 24.3 / 34.8 / 52.0 | 24.1 / 33.1 / 52.9 |
| converter first built | 1850 [1839 .. 1867] | 1847 [1826 .. 1876] | 1856 [1839 .. 1871] |
| converter's share of steel, 1880 | 0.97 [0.55 .. 1.00] | 0.94 [0.12 .. 1.00] | 0.85 [0.32 .. 1.00] |
| steel rails' share of rails, 1890 | 0.96 [0.69 .. 1.00] | 0.96 [0.49 .. 1.00] | 0.75 [0.48 .. 1.00] |
| quality of machines 1850, 1900 | 2.0 to 2.1, 3.98 | 2.20, 3.99 | 2.03, 3.95 |

What they say:

- **In company the machines do what they do alone, and a little more.** The
  wage of 1900 is a whole 1750 wage higher on every island (2.48 for 1.45),
  where alone it was four fifths higher (2.16 for 1.34). The 1890s stand a
  third above 1850, as alone. The converter and the steel rail arrive as they
  did, a little less surely in the slowest seed (the converter is found by a
  yearly draw, and in one seed of sixteen it comes in 1875).
- **The machinery famine is gone outright.** Alone, machinery's price still
  peaked at 2.3 times usual and spent up to thirteen years above three times
  usual in the worst seed. With the merchants marking prices on their stock it
  peaks at 1.4 times and spends no year above three times in any of thirty-two
  runs. The two mend different halves of the same trouble: the machines stop
  the farms from all buying at once, the merchants stop the price from running
  on after the shelves have filled.
- **The curve turns the machines' bread into towns.** Alone the machines
  raised the towns' share of people by three points; here by eleven (0.43 for
  0.32), and the works' share of labour by fourteen. A household with more
  than twice the income (8.3 bundles a head for 3.8) spends 15 per cent of it
  on food where it spent 27, and what it buys instead is made in works. The land keeps a quarter of all hands in 1900 and
  grows ten times the grain of 1750. This is the first set of rules under
  which the island urbanises (a quarter of people in towns in 1750, 0.43 in
  1900), and it takes the pair: the curve alone gave six points and the
  machines alone three.
- **Fewer famines and alarms, a calmer farm.** Famine notices halve on seeds
  1 to 6 (fewer on five islands, the same on one) and fall a third on seeds 7
  to 12 (fewer on three, more on two); the farm zigzag falls a third on all
  twelve. The curve had left households nearer the floor in a bad year, and
  cheaper grain lifts them off it.
- **The works at the top are smaller here too**: the ninth tenth is 1.95
  times its method's usual size for 2.69, as alone. Still not traced, still
  for the works mechanism's sweep.
- **One island ends with derelict ground**: 45 cells of it in 1900 on one seed
  of six (34 on another seed before the mend below), none on the rest and
  none before the machines. Not opened; probably the old steel and rail works
  closing together when the converter wins, which the works mechanism's life
  cycle will change anyway.
- **With the machines switched off** (`--set machines.enabled=false --content
  data/content.toml` under the game's rules) the merged code gives every fact
  of every seed exactly as the code before the merge gave it
  (`core-steps/machines-off`): they leak nothing into the others.

**One thing broke in company, and it was not the machines' doing.** On seed 6
a town was founded at the end of 1888. The port never tells a new town what
to expect: its farms and pits hire on `pexp`, and a slot that has never been
a town still holds the prices of 1750. In the port that is three or thirty
years stale and passes unseen. Here grain was three times cheaper than in
1750, so the new town's farms expected three times the price, asked for
thirty-five times the hands the town had, and got them: nothing in the port
rations work to the people there are. The town's wage doubled month after
month, the landlords' purses paid it (the rent share of 1889 is -1.9),
and with that money in households' hands the island's prices rose 3.3 times
in five years and stayed there; the real wage fell from 2.5 to 1.6 on the way
(`core-steps/machines-after-merge`, and seed 6 month by month in
`core-steps/machines-seed6-run`). The mend is in the prices mechanism, where
a new town already took its mother town's anchors: it now also takes what her
people expect, less the carriage from its site to her, which is what a load
from there fetched the day before (`prices::found_town`; `prices.md` has the
account and the count on 48 seeds). The table above is after the mend. Before
it, on seeds 1 to 6, the wage read 1.43, 1.94 and 2.43 and the rest within a
hair of the table, seed 6's last decade aside.

Not done here: the scripted players and the prices probe's shock were not run
on the three together.

## In today's game

Every table above was measured on rules that are no longer the game's: since
the three were run together the harvests, the life cycle for works, the
railways, carting, the people, the towns, the mines, the canals and the books
of account have joined them. This is where the machines' own measures stand
today, read from the sweep of the merged game, seeds 1 to 8 with six
families, on the simulation as main has it since the books of account joined
(`752ad67`; `isostate-core sweep --seeds 1-8 --rules game --families 6`,
under `.claude/night/reports/merged-game-f6-l/`). The facts are the sweep's
own; the rest were worked out from its `annual.csv` by the definitions of
`examples/machines.rs` (five-year means over the mean of 1750 to 1752,
machinery's highest yearly price after 1850 over the median of 1836 to 1850),
without running the example. Two differ from the example's: the chained wage
is the observer's `real_wage_chained`, not the example's own chain, and
quality is reckoned from the yearly output of steel, which the sweep keeps,
not read from the machines.

| six families, seeds 1 to 8 | today |
|---|---|
| real wage 1800 / 1850 / 1900, 1750 basket | 1.63 / 2.01 / 2.58 |
| lowest five-year mean, 1855-85 | 2.22 [1.84 .. 2.51] |
| 1890s over 1850 | 1.32 [1.03 .. 1.57] |
| real wage 1800 / 1850 / 1900, chained | 1.91 / 2.91 / 4.25 |
| the same, 1890s over 1850 | 1.48 [1.23 .. 1.76] |
| machinery's peak after 1850 over usual | 2.1 [1.0 .. 2.5] |
| years above three times usual | 0 in every seed |
| quality of machines 1850, 1900 (reckoned) | 2.47 [1.02 .. 2.93], 3.93 [3.47 .. 4.00] |
| quality reaches the cap of 4 | 1864 to 1883 on seven seeds; never on seed 3 |
| farm machinery found | 1837 [1827 .. 1850] |
| converter found, first built | 1846 [1822 .. 1886], 1848 [1825 .. 1888] |
| converter's share of steel, 1880 | 0.86 [0.00 .. 1.00] |
| steel rail mill found | 1845 [1816 .. 1891] |
| steel rail mill first built | 1831 to 1860 on seven seeds; never on seed 3 |
| steel rails' share of rails, 1890 and 1900 | 0.002 [0 .. 0.012], 0.007 [0 .. 0.041] |
| steel a month, 1898-1900 | 55,300 [31,100 .. 67,400] |

Output per worker on the farms, in the quarries and in the collieries, and the
share of farms worked by machine, are not in the sweep and were not measured
again; the numbers for them above are of their own rules.

What it says. The machinery famine stays gone: machinery's dearest year after
1850 is at most two and a half times its usual price, and never three. The
wage of the 1890s still stands a third above 1850's, and the chained index
puts the century's gain at 4.25 where the 1750 basket says 2.58. The
converter comes as it did in company, making all the steel by 1880 on six
islands of eight; on one (seed 3, which pours the least steel) it is not
built until 1888, quality is still 1.02 in 1850 and never reaches the cap.
The steel rail is the change: the mill is found on every island (on seed 3
only in 1891) and built on seven of the eight, but rolls almost nothing,
where with the machines alone it rolled nearly all the rails of 1890, and a quarter of them once the life cycle for
works had joined. The worry above about the
converter's numbers and the quality curve wanting tuning together, with the
works rules on, now covers the steel rail as well.

## Beside the machines for tasks

The machines here make ground yield more, or a pit's hauling go further: a
boost to the land's output, bought by the unit of output. The machines for
tasks of [tasks.md](tasks.md) are another kind: from 1901, under
`tasks.land`, they take part of a land sector's work itself and are paid out
of the share for work. The two stand side by side and neither changes the
other: the pumps, wagonways, farm machinery and the quarries' machinery are
bought and boost as before, and a unit's work is then done by hands and
machine units together.

## Nitrogen and breeding

Two improvements of the ground join this table with the content after 1900
(stage 6 of the tree's overlay, `tree.stage` 6; with `tree.stage = 1` the
table has its old rows only, to the byte). Each is bought by the rule of
point 1, where it pays, by the share of farms (or pastures) that know of it,
and each stands for years as a machine does (point 2). They are bought with
the nitrogen works' fertiliser (nitrogen) and with soap and chemicals, which
stands for sprays too (breeding):

| | where | known as | adds | bought a unit of output |
|---|---|---|---|---|
| nitrogen | farms | the nitrogen works is known in the town (found on chemicals made, aimed at 1915) | up to 0.6: yield up to 1.6 times | 0.03 fertiliser |
| breeding and sprays | farms; pastures | the invention `breeding` is known in the town (found on chemicals made, aimed at 1950) | up to 0.5 on the farm, 0.4 on the pasture | 0.02 chemicals |

Until 19 November 2026 nitrogen too was bought as soap and chemicals, and
the nitrogen works that was to make them was never built; it now makes
fertiliser, a good of its own ([tree.md](tree.md), "Oil, nitrogen and the
land"). The table below is from before that.

**They multiply; the machines add.** The machines of this table add their
boosts to one another: a farm with every machine it knows makes `1 + sum of
boosts` times what a bare farm makes. By 1900 farm machinery is at quality 4
and adds 3.2, so another 0.6 added to it would lift a farm's yield by a
seventh, not by the 1.6 times nitrogen is meant to give. So an improvement of
the ground multiplies what the farm makes with its machines, `1 + boost *
standing` for each, and what it is owed of a unit of its output, for the
rule of point 1, is `boost / (1 + boost)` of it. Neither boost is multiplied
by the machines' quality: each has its own fixed ceiling (its line in the
content, below). A farm or pasture that keeps one up buys its chemicals
for its own output, which is that of a farm with everything it knows, so the
town's demand counts what the improved farms grow, as for farm machinery.
The land buys the chemicals with its machinery, at the day's fill, out of its
revenue; the books count them among the land's inputs. Each sector has three
columns in the machines standing now (`SLOTS`): the farm's machinery,
nitrogen and breeding, and the pasture's breeding. (Four since 11 December
2026: the fourth is husbandry's, under its switch; see below.)

On islands 1 to 8, six families, to 2050 (`isostate-core sweep --seeds 1-8
--rules game --families 6 --end-year 2050`), the share of the farms' output
grown where each stands, the eight islands' means:

| | 1920 | 1930 | 1940 | 1950 | 1960 | 1970 | 2000 | 2050 |
|---|---|---|---|---|---|---|---|---|
| nitrogen | 0.060 | 0.202 | 0.338 | 0.391 | 0.429 | 0.457 | 0.476 | 0.497 |
| breeding and sprays | 0 | 0 | 0.031 | 0.148 | 0.326 | 0.504 | 0.671 | 0.712 |
| the farms' output a hand, 1900 = 1 (with the tractor, tasks.md) | 0.94 | 1.05 | 1.22 | 1.29 | 1.49 | 1.62 | 1.68 | 1.39 |

The nitrogen works is found in 1920 on the mean island (1910 to 1943) and
breeding in 1945 (1928 to 1974). Neither is taken by all who know it: at the
island's prices of the 1930s (grain about 0.27, chemicals about 0.85, on
island 7) a farm gains `0.27 * 0.6 / 1.6` = 0.10 a unit of grain for 0.026 of
chemicals, four times its cost, which the rule of point 1 (all farms only at
seven times) turns into half of the farms that know of it. The nitrogen works itself was never built (on eight islands of eight): at
1.2 of electricity and 1.5 of coal a unit it could not make chemicals at the
price the soda works sell them for. The farms bought their chemicals from
whoever made them; it was the nitrogen works' know-how that a town needed.
With fertiliser of its own the works stand on every island the year after
they are found, and fertiliser costs about what chemicals did (0.85 a unit
in 1940, 0.98 in 1970), so nitrogen is kept as before: 0.45 of the farms'
output in 1950 and 1970 on islands 1 to 8. What holds it there is the rule
of point 1 at these prices, not the works. Kept by every farm that knows of
it (the lab below), it lifts the farms' output a hand but hardly the wage.
`tests/land_century.rs` holds the table at both stages and the sums above.

## Husbandry bought where it pays

*Step 4, stage 6, built on 11 December 2026 and asleep: `machines.husbandry_bought`, off in
`default_params()`, left out of params.json while off, and fixed when the island is made.*

Today a town's farms and pastures get improved husbandry's whole lift for free, the moment the town
hears of it: `econ::sector_tfp` multiplies their output by `1 + husbandry_boost × know`, with
`husbandry_boost` = 0.6, and nobody pays for the turnip and clover seed, the marl or the extra
stock. With ideas by sea on history's table the rotation's year abroad is 1730, so the whole lift
would land in the island's first years at no cost.

Under the switch husbandry is what nitrogen and breeding are: an improvement of the ground, bought
by the rule of point 1 on the share of farms that know of it and where its yearly cost pays, and
standing for years as a machine does (point 2). One rule goes and none comes in: `sector_tfp`
does not read `husbandry_boost`. Its lift and what it buys are not written in the code but on its
own line in the content (`[[improvement]]` in `data/content.toml`, `Content::improvements`), laid
only under the switch, in a form nitrogen and breeding can take later:

| | where | known as | adds | bought a unit of output |
|---|---|---|---|---|
| nitrogen | farms | the nitrogen works is known in the town | up to 0.6 | 0.03 fertiliser |
| breeding and sprays | farms; pastures | the invention `breeding` is known | up to 0.5 on the farm, 0.4 on the pasture | 0.02 chemicals |
| husbandry (under the switch) | farms; not pastures | the technique `improved_husbandry` is known | its line's lift: **not read yet** | its line's goods (grain for seed and stock, clay for marl, lime): **not read yet** |

What changed in the rule to carry it:

- **A fourth column.** `SLOTS` is 4: the farm's machinery, nitrogen, breeding and husbandry. The
  fourth stays empty while the switch is off, and nothing hashed or written to the record reads the
  shape of the machines standing (saved games keep orders, not the state), so off is the game to
  the digit. An improvement read from the content takes the columns after those the code's own
  uses take on its sector (`machines::improvement_column`).
- **Several goods.** A use the code writes buys one good. An improvement read from the content buys
  every good on its line: its cost is the sum, what the improved farms buy is each good for their
  own output, and in `end_month` it stands as far as the least supplied of its goods allows.
- **Revenue through one function.** Every use's gain reads what a unit of the sector's output
  fetches through `econ::sector_revenue`: interface 1's revenue (`docs/designs/core-interfaces.md`),
  the sum over the sector's outputs of each yield times the good's price in the town
  (`content::revenue`). Every sector has one output today, so it is that good's price, to the digit.
- **A fact.** `husbandry_share_Y`: of the farms' output, the share grown where husbandry stands, at
  every mark from the first, written only while the line is laid.
- **The inspector** says, for `improved_husbandry`, that each farm takes it up only where its
  yearly cost pays, while the switch is on.

**Refused, twice.** The switch is refused while `machines.enabled` is off: husbandry is bought by
this rule, and the game does not run without the lift. And it is refused while husbandry's line has
no lift read from a source. **That is where it stands.** The sources were read first
(`docs/designs/husbandry.md`, written before any of this code): the cost could be read only in
part (how much clover seed and marl an acre, and how long a marling lasts, but not their prices,
nor the stock's loss), and the lift not at all. No work that could be opened gives, for the same
farms, both the output and the hands of an acre with and without the rotation. What they do give
points one way: in corn alone an arable acre gave about the same with the rotation as without (the
four-course takes the corn from two thirds of the land to half, and the rotation added about five
bushels an acre to the wheat and the barley), and the rotation's gain was fodder, that is the
stock, a second output of the farm that waits for interface 1. No stand-in was put on the line;
the page says what is still to read and where.

`tests/husbandry.rs` holds it: off, the switch is not written and nothing is laid; with the
machines off, or with no lift on the line, the switch is refused; on, with a line of the test's own
(today's 0.6 on the farm, and grain and clay bought, numbers of the test and no history's), setting
`husbandry_boost` to 0 or to 5 moves nothing in two years of island 3, no farm keeps husbandry where
its gain is below its cost, every farm that knows it keeps it where its gain is `1 + adopt_span`
times its cost, a town that does not know it keeps none, and it stands as far as its scarcest good.

**What the measure waits on.** The brief's measure (husbandry's share against the town's know,
the wage in grain by decade 1760 to 1850 off and on, with and without ideas by sea on history's
table) is run once the line has its lift. **What is left for the move** (step 4's move, when the
staging switches go): delete `econ::sector_tfp`'s lift, `husbandry_boost` and this switch, and in
stage 4 move nitrogen and breeding onto the line's form.

## The land's machines on the content's lines

*Step 4, stage 4, part 1 (14 December 2026). No switch: the game is main's to the
digit, every golden hash kept and no fact moved on the gate's islands from either start.*

Until this stage the land's machines were written in the code: `machines::uses` named
machinery and rails for the pumps, the wagonways, farm and quarry machinery, fertiliser for
nitrogen and chemicals for breeding, and `econ::sector_tfp` and the books named machinery and
rails again. No content with other goods could change what the land buys (interface 4 of
docs/designs/core-interfaces.md, "demand by need"). Now each is a line of the content, in the
form stage 6 built for husbandry (`[[improvement]]` in data/content.toml), widened as little as
it must be:

| field | what it says | the pump's |
|---|---|---|
| `known_by` | the idea a town knows it by | `steam_pumping` |
| `lift` | by sector, what it lifts output by: a number, or a setting's name | `pump_boost` on the iron mines and the collieries |
| `buys` | by good, what a farm or pit that keeps it up buys a unit of output: a number, or a setting's name | `pump_input` of machinery |
| `adds` | a machine, whose lift adds to the others' (left out: an improvement of the ground, which multiplies) | true |
| `rides` | how the lift rides on the machines' quality q: `"q"`, `"q - 1"`, or not at all | `"q"` |
| `priced` | bought where it pays (the default), the port's way (false), or as a switch says | `machines.adopt_pumps` |

The quarries' machinery rides `"q - 1"`, so that the engines of 1750 add nothing there. The
four machines' boosts and inputs stay settings, since sweeps set them with `--set` and
params.json carries them; each line names the ones it reads, from a short table in
`machines.rs` (`machines::SETTINGS`, `machines::SWITCHES`). Nitrogen's and breeding's numbers
were constants of the code and are now their lines' numbers. The good the quality curve learns
on, steel, is the content's too (`[land_machines]`'s `learns_on`).

What follows from it:

- **A sector's columns** among the machines standing are its lines' order in the content: the
  farm's machinery, nitrogen, breeding and husbandry, as before. The facts find the farm's
  nitrogen and breeding by their lines' names (`machines::column_named`), not by number.
- **A line is laid where the content has its idea and its goods.** Nitrogen and breeding come
  with the tree's stage 6, as they did. Husbandry's line is on the content always, and read only
  under `machines.husbandry_bought`.
- **The goods the land's machines buy** (`Content::land_goods`: the goods of the lines that
  add, machinery and rails in the game) are asked for in the month's ledger a column each, unit
  by unit, as machinery and rails were; what an improvement of the ground buys is asked for
  apart, by town and sector, as before. Every sum is taken in the old order, so the arithmetic is
  the old one to the last bit.
- **With the machines off** (the port's rules and tests only) `econ::sector_tfp` reads the same
  lines (`machines::port_tfp`): each machine at the quality of 1750, bought per unit of output by
  every farm or pit where it is known, whatever it costs. A line that adds nothing at the
  quality of 1750 (the quarries') is not bought there, and no improvement of the ground is.

`tests/machines.rs` plays a content whose farm machinery buys tools in place of machinery: the
farm's bill is in tools, the land asks the market for tools, and a year of the island keeps its
books, with no change of code. The places in the rules' code that name a good to ask for it fall
by 13 (`isostate-core elegance`): seven in `machines.rs`, four in `econ.rs`, two in the books.

## The ceiling's ramp: a stand-in

`machines.ramp` and `machines.ramp_top`: no ramp under the port (`ramp` 0),
and under the game's rules a tenth a year from 1901 to a top of 9. **It is a
stand-in**, for the generations of farm and pit machinery after the steam age
that the content does not have (the motor-drawn implements behind the tractor,
the combine's own later generations, the cutter's successors at the face). It
should go when they come, each lifting the ceiling where it is found.

**What it does.** The land machines' quality (point 2) follows the steel the
island has poured, up to `quality_cap`, 4. From 1901 that ceiling is
`quality_cap + ramp * (year - 1900)`, up to `ramp_top`: 4.1 in 1901, 5 in
1910, 7 in 1930, 9 from 1950 (`machines::close_year`, at each year's turn from
`sim::end_year`, into `State::machine_cap_lift`). Before 1901 it does nothing,
so the played century stands as it was. The year is `machines.ramp_from` (1901,
`machines::RAMP_FROM`), a setting since 3 December 2026 ([years.md](years.md)). It lifts the farm machinery, the
pumps, the wagonways and the quarries' engines together.

**Why the ceiling, and why a ramp.** From 1900 to 1970 the chained wage grew
0.57 per cent a year on islands 1 to 8, where the design asks 1. The decline's
judge found four fifths of the shortfall in this ceiling: it has bound since
about 1895, and the steel curve under it would give a quality of 6.3 in 1900,
10 in 1920 and 19.5 in 1970 (the mean of islands 1 to 16, worked out from the
steel made). The design meant the land's century to be carried by real things
instead, each with its own date and quality: the tractor, the cutter, the
combine ([tasks.md](tasks.md)), nitrogen and breeding (above). Measured one by
one on islands 1 to 8 to 2050, means (growth is that of the chained wage from
1900 to 1970, per cent a year; grain a farm hand is the farms' output over
their hands against 1900's):

| | growth | grain a farm hand 1970 | hands on the land 1970 |
|---|---|---|---|
| as it was (the tractor, the cutter, nitrogen bought as chemicals, breeding) | 0.57 | 1.54 | 0.219 |
| and the combine | 0.61 | 1.75 | 0.202 |
| and the land's machines idle as the works' do | 0.58 | 1.74 | 0.203 |
| and the nitrogen works built, breeding found on time | 0.63 | 1.82 | 0.199 |
| every farm that knows nitrogen and breeding keeping them (a lab from 1901, not adopted) | 0.65 | 2.73 | 0.180 |
| **and the ramp** (the game's rules) | 1.07 | 3.80 | 0.174 |

The real things carry about a seventh of the gap (0.57 to 0.63); even with
every farm keeping both improvements they would carry a sixth. Nitrogen and
breeding act on the farms alone, and the tractor and the combine take the
farms' hands without making the ground yield more; the ceiling holds the
farms, the pastures and the pits alike. So the ramp is needed, and it carries
the rest.

**Its numbers.** On islands 1 to 8, with every real thing above (the ramp a
tenth a year in every row):

| top | growth [least .. greatest island] | 2050 over 1970 | grain a farm hand, 1975 (between 1970 and 1980) |
|---|---|---|---|
| none | 0.63 [0.44 .. 0.82] | 1.08 | 1.9 |
| 8 | 1.02 [0.87 .. 1.10] | 1.13 | 3.6 |
| 9 | 1.07 [0.94 .. 1.13] | 1.13 | 4.0 |
| 10 | 1.10 [0.94 .. 1.20] | 1.14 | 4.3 |
| 12 | 1.11 [0.97 .. 1.23] | 1.18 | 5.0 |

(The row for 12 was measured before the nitrogen works were built, which
moved the growth without the ramp by a twentieth of a point.)

The design reckons a farm hand's output four times 1900's by 1975, and the
decline's brief asks 3.5 to 4; 9 gives the growth with a margin and stays in
that band. A faster ramp adds little: at two or three tenths a year to 12 the
growth is 1.16 and 1.15, since the steel curve sits above the ceiling only
until the 1920s.

**How much of it is fewer births.** Under the people's rules of that time a
richer island had fewer children through the transition ([transition.md](transition.md),
retired on 4 December 2026): with the ramp there are 1.00 million people
in 1970 and 1.10 million in 2050, against 1.17 and 1.55 without it. To part
the two, the lab played islands 1 to 8 with the transition switched off from
1901, so that births no longer fall as the towns grow richer, once without
the ramp and once with it (`isostate-core lab --rule
transition.enabled=false@1901 --rule machines.ramp_top=4,9.0001@1901`; a top
of 4 is no lift). With births held to the incomes of 1900 the ramp lifts
growth from 0.52 to 0.88 per cent a year, where with the transition it lifts
it from 0.63 to 1.07: about four fifths of the ramp's gain to 1970 is more
output a hand, and a fifth is fewer people to share it. (People are 1.49 and
1.47 million in 1970 in those two arms, and in 2050 3.6 and 3.5 million, the
wage halving after 1970 in both: past 1970 the transition is what keeps the
island from crowding its land again, with the ramp or without it.)

**Islands 9 to 16, and the new land.** The same rules on islands 9 to 16,
which nobody tuned on: growth 1.16 per cent a year of the means (0.99 to
1.38 by island), 2050 over 1970 1.13 (1.07 to 1.25), hands on the land 0.248
in 1900 and 0.178 in 2050, grain a farm hand 3.7 times 1900's in 1975 (5.71,
12.83 and 14.53 for the wage in 1900, 1970 and 2050; main had 0.67 per cent
and 1.05, with island 9 falling after 1990 to 0.93 of its 1970). Island 9
now climbs to 13.6 by 2000 and stays there (13.3 to 13.8) to 2050, 1.07 times
its 1970: the late century's stall is still there, as a plateau and not a
fall. Every number above is of the old land (`land.enabled=false`), the
game's default when they were measured. On the new land, the default since
the same evening: on islands 1 to 8, 1.12 per cent a year (0.71 to 1.53),
2050 over 1970 1.13, hands on the land 0.250 to 0.174 and grain a farm hand
3.85 times 1900's in 1975, against 0.63 per cent and 1.03 on main's new land
(its island 7 grows 0.71 and its island 4 0.94); on islands 9 to 16, 1.12
(0.94 to 1.32) and 1.15, against 0.66 and 1.06.

```bash
isostate-core sweep --seeds 1-16 --rules game --families 6 --end-year 2050 --standing --growth --compare MAIN --out DIR
isostate-core sweep --seeds 1-16 --rules game --families 6 --end-year 2050 --set land.enabled=false --standing --growth --compare MAIN_OLD_LAND --out DIR
```

Both end clean: the standing check 12 of 12 inside against main, and the
three asks of growth after 1900 met (on islands 1 to 16, 1.13 per cent a
year on the new land and 1.12 on the old as the check reads it, the mean of
the islands' own rates).

## The land's rungs

*Step 4, stage 4. This section was written on 14 December 2026, from the
sources below, before any island was played with the rungs, so that no
number on it could have been chosen to make the game's results come out.*

The ramp above rises on a date. The design of step 4 puts a ladder in its
place: the land machines' ceiling is a list of rungs, each a generation
carried by an idea of the content, and a town's ceiling moves from one rung
to the next as the town comes to know the rung's idea, in the same sum as
the machines for tasks will have (docs/designs/ladders.md):

```
ceiling(t) = 1 + Σ over the rungs r: (ceiling_r − ceiling_(r−1)) × know(t, r),   ceiling_0 = 1
```

The first rung carries no idea: it is known everywhere from the first
month, and is the ceiling of 4 the land has had since the machines were
built (`machines.quality_cap`). The design's later rungs were 6 where
electrical works are known and 9 where the motor vehicle is: 9 being the
ramp's top and 6 the geometric mean, by reason. Both were to be read from
history first, and the source to win.

**What a ceiling is here.** As in ladders.md: what the land's machines of a
generation do at its best, over what the machines of 1750 do. The measure
read is the labour an acre of wheat took in the United States, by period,
from the Department of Agriculture's series in *Historical Statistics of the
United States* (1975 edition, series K 445–449, p. 500, read). Labour an
acre and not labour a bushel, so that the ratio between periods is the
machines' and not the yield's (nitrogen and breeding, the land's
improvements of the ground, carry the yield). The series parts the hours
before the harvest (ploughing, harrowing, sowing) from the harvest's
(cutting, binding, threshing), which is what lets the tractor's share be
told from the combine's.

| period | hours an acre: all | before harvest | harvest | bushels an acre | hours a 100 bushels |
|---|---|---|---|---|---|
| 1800 | 56.0 | 16.0 | 40.0 | 15.0 | 373 |
| 1840 | 35.0 | 12.0 | 23.0 | 15.0 | 233 |
| 1880 | 20.0 | 8.0 | 12.0 | 13.2 | 152 |
| 1900 | 15.0 | 7.0 | 8.0 | 13.9 | 108 |
| 1910–14 | 15.2 | 7.0 | 8.2 | 14.4 | 106 |
| 1925–29 | 10.5 | 5.1 | 5.4 | 14.1 | 74 |
| 1935–39 | 8.8 | 4.3 | 4.5 | 13.2 | 67 |
| 1950–54 | 4.6 | 2.6 | 2.0 | 17.3 | 27 |
| 1965–69 | 2.9 | 1.8 | 1.1 | 27.5 | 11 |

(1800 and 1840 are the compilers' own estimates; 1880 and 1900 are averages
of five years about the year named.) The farm-machinery timeline usually
quoted (250 to 300 hours a hundred bushels about 1830, 40 to 50 about 1890,
15 to 20 about 1930) was not opened. Its 1890 figure is far below the
series' national mean for 1880 and 1900 (152 and 108), so it is the best
practice of its day, not the average farm, and is not used. Alston and
Pardey's essay in the Millennial edition of the same work (pp. 4-21 to 4-22,
read) warns that these hours are experts' estimates of usual practice, not
samples, and best read as the long run's direction.

**The first rung: 4, read as 3.7.** From 1800 to 1900, the age of the reaper,
the binder, the threshing machine and the gang plough, all drawn by horses
or driven by steam, the hours an acre fell from 56 to 15: 3.7 times. That is
the generation the land's machines carry from 1750 (pumps, wagonways, farm
machinery, the quarries' engines). The game's 4 is within a tenth of it and
is kept: it is the ceiling the whole played century was measured on.
*Fair*: the 1800 figure is an estimate.

**Electrical works: no rise, read.** From 1900 to 1910–14 the hours an acre
of wheat did not fall at all (15.0 to 15.2), while electrical works were
everywhere. In Britain, from Grigg's series of output a male worker and
output a hectare (Grigg 1982, as given by Piesse and Thirtle 2010, tables
7.1 and 7.2, p. 153, read; Grigg not opened), output a worker grew by −0.2,
0.7 and 0.7 per cent a year in the three decades from 1900 and output a
hectare by 0.35, 0.2 and 0.5: the land a worker tilled hardly grew in thirty
years, before the tractor. At the coal face the electric cutter's own rung
in ladders.md is read at 1.0, output a man-shift hardly moving from 1914 to
1927–29. So electricity's generation added nothing that the series can see
on the farm or at the face. The rung is written with a ceiling of 4, the
same as the one below it: read, and found to add nothing, as the cutter's
first rung is. The pits' pumping and haulage by electric motor, which may
have gained something, were not read: *unchecked*.

**The motor vehicle: all of it is the tractor's and the combine's.** From
1910–14 the hours fell five times over by 1965–69 (15.2 to 2.9). Both
halves of that fall belong to machines for tasks that the game already has,
and that already take hands through their own uses
([tasks.md](tasks.md); docs/designs/ladders.md):

- *Before the harvest*, 7.0 hours to 1.8: 3.9 times. This is the tractor's
  work (it hauls on the farms), whose ladder in ladders.md tops out at 4.5,
  read from the same series.
- *The harvest*, 8.2 hours to 1.1: 7.5 times. Of it, 8.2 to 4.5 (1.8 times)
  came before 1935, as combines and tractor-drawn binders replaced the
  threshing ring, which is the combine's own take-up as a machine for
  tasks; 4.5 to 1.1 (4.1 times) came after, which is the combine's ladder
  from its sizing on the machine of 1935 (ceiling 4.1, read from the same
  series). 1.8 × 4.1 is 7.4: the whole of the harvest's fall.

Nothing of the motor's generation is left over for the land's own machines,
so the motor vehicle's rung too has a ceiling of 4. The design said that if
the whole of the motor's generation were the tractor's and the combine's,
the ladder would stop at 6; read, the rung below it adds nothing either,
and the ladder stops at its first rung. The verdict's refusal to double the
ceiling at the tractor, the cutter and the combine rests on the same
counting.

**Where the mapping is not one to one.** A rung's ceiling is a ratio of the
machines' quality, and quality multiplies what a machine adds to a farm's
output (`boost × q`), where the hours an acre are labour. In the land's
arithmetic a farm with every machine makes `1 + boost × q` times a bare
farm's output on the same ground and hands, so the hours its output takes
fall by that factor only where land and hands are held, which they are not
on the island. The ratio between generations is read as ladders.md reads
it, as the fall in the cost of the task at fixed prices of its inputs; the
level of 4 is the game's and is not mapped.

| rung | idea | ceiling | read from | how sure |
|---|---|---|---|---|
| 1 | none (known from the first month) | 4 | *Historical Statistics* (1975), K 445, p. 500: 56 hours an acre of wheat in 1800, 15 in 1900, 3.7 times | fair: 1800 an estimate; the game's 4 kept, within a tenth |
| 2 | `electrical_works` | 4 | the same series, 15.0 hours in 1900 and 15.2 in 1910–14; Grigg's British series (Piesse and Thirtle 2010, p. 153), flat land a worker 1900–1930; ladders.md's cutter, rung 1, 1.0 | fair on the farm; *unchecked* in the pits, and left so: the pits' sources show no rise for the electric pump that this rung would miss, and their haulage after 1900 is the pit's own haulage machine's under `tasks.rungs` ([pit-machines.md](https://github.com/wilsoniumite/isostate/blob/v0.6.0/docs/designs/pit-machines.md), "What it leaves") |
| 3 | `motor_vehicle` | 4 | K 446–447, p. 500: before the harvest 7.0 to 1.8 (the tractor's), the harvest 8.2 to 1.1 (the combine's take-up and ladder, 1.8 × 4.1) | fair: the split between the two uses is reasoned from the series' two columns |

**How it is built** (asleep: `machines.rungs`, off in `default_params()`, left
out of params.json while off, fixed when the island is made, and refused
while `machines.enabled` is off or `longrun.standin_growth` is on):

- **The ladder is the content's**: `[land_machines]` in data/content.toml,
  a list of rungs each with its idea (none for the first), its ceiling and
  its source, beside `learns_on`, the good the curve learns on.
- **The sum is written once**, in its own small module, `ladder.rs`
  (`ladder::ceiling`, with `ladder::Rung` and `ladder::resolve`), for stage
  3 to read for the thirteen machines for tasks. A rung whose idea the
  content does not have is known nowhere; a ladder whose ceiling falls from
  one rung to the next is refused as the content is read, so a town's
  ceiling never falls while its know rises.
- **Under the switch** `machines::quality` takes a town: the steel curve,
  held under that town's ceiling (`machines::ceiling`). `ramp`, `ramp_top`,
  `ramp_from`, `quality_cap` and `State::machine_cap_lift` are not read, and
  `close_year` writes nothing. Off, the ceiling is what it was, the same in
  every town.
- **The examples** that trace the quality for the whole island
  (`examples/machines.rs`, `record_probe.rs`, `steel_trace.rs`,
  `trace_works.rs`) read `machines::island_quality`: under the switch, the
  towns' mean weighted by what each town's land makes, valued at its prices;
  off, the quality itself.
- **A fact**, written only under the switch: `land_machine_ceiling_Y`, the
  towns' mean ceiling weighted the same way, at the facts' marks from 1900
  (kept by the tasks' yearly record, whose field is not written while it is
  nothing).

`tests/land_rungs.rs` holds it: off, the switch is not written and the
ceiling is the ramp's; on, setting the ramp, its top and `quality_cap` to
anything moves nothing in two years of island 3 with the steel curve far
above every ceiling, where off they do; on a test ladder of the design's 4, 6
and 9, a town that knows neither idea has 4, one that knows both in full 9;
the ceiling never falls while know rises; and both refusals.

**What it does to the island** (measured on 14 December 2026, after the
page above was committed; the gate's eight areas, six families, to 2050,
both starts, `isostate-core sweep --seeds gate --rules game --families 6
--start settled,landfall --end-year 2050 --standing`, with `--set
machines.rungs=true` against it). No run failed. Under the ladder as read
the ceiling is 4 in every town and every year (`land_machine_ceiling_Y`),
so the median town never passes 5, 6 or 8; under the ramp it passes them in
1910, 1920 and 1940. The design's ladder of 4, 6 and 9, had it been played
on the same towns' know, would have passed them in the median area in 1927,
1944 and 1961 on the settled island (one area of eight never reaching 5)
and in 1906, 1915 and 1929 from landfall; with ideas by sea, by 1891, 1897
and 1908 on either start, decades before the ramp. Medians of the eight
areas, the ramp against the rungs:

| | settled, ramp | settled, rungs | landfall, ramp | landfall, rungs |
|---|---|---|---|---|
| grain a farm hand, 1950 over 1900 | 2.17 | 1.11 | 1.87 | 1.06 |
| grain a farm hand, 2000 over 1900 | 4.26 | 2.41 | 3.38 | 2.00 |
| hands on the farms, 1950 | 0.18 | 0.21 | 0.20 | 0.23 |
| the chained real wage over 1750, 1950 | 13.4 | 10.0 | 7.4 | 6.0 |
| the chained real wage over 1750, 2050 | 25.7 | 20.0 | 11.0 | 9.0 |
| the linked wage's growth 1900-1970, per cent a year (the written check) | 1.48 | 1.21 | 1.52 | 1.16 |

The farms' output a hand stands still from 1900 to about 1950 under the
rungs, and the collieries' stands still or falls, where the ramp lifted both; what lifts
them afterwards is the tractor, the combine, the cutter, nitrogen and
breeding. The standing check holds (12 of 12 inside on both starts). The
written check meets the same rows on the settled island and one more from
landfall (no year of hunger after 1900); its row for the linked wage's growth
after 1900 is still met on both starts, but with ideas by sea on the settled
island it falls below 1 per cent a year. The colony's check meets 15 of 24
either way: people stop growing once the land is full (−0.12 per cent a
year from 1950, a row now missed), and no year of hunger (a row now met).
History's bands are rulers here, not targets, and nothing was tuned: what
the island shows is that the ramp had been carrying a growth that the
land's own machines, read against the wheat series, do not carry, and that
the uses already built carry only part of. Where the rest of it lies (the
tasks' uses' own ladders, read in stage 3, and the yield of the ground) is
for the move to decide.

**Not opened:** Rogin, *The Introduction of Farm Machinery in its Relation
to the Productivity of Labor in the Agriculture of the United States during
the Nineteenth Century* (University of California Press, 1931): no copy was
found on archive.org or HathiTrust. Parker and Klein, "Productivity growth
in grain production in the United States, 1840–60 and 1900–10" (NBER,
1966), and Olmstead and Rhode, "The Red Queen and the Hard Reds" (2002),
whose finding that biology carried about half of wheat's labour saving to
1909 bears on the first rung: neither could be reached. Grigg, *The
Dynamics of Agricultural Change* (1982), read only through Piesse and
Thirtle. The Department of Agriculture's farm-machinery timeline.

**Read:** United States Bureau of the Census, *Historical Statistics of the
United States, Colonial Times to 1970*, part 1 (1975), chapter K, series
K 445–485, p. 500. Alston, J. M. and Pardey, P. G., "Agricultural
productivity", in *Historical Statistics of the United States*, Millennial
edition (Cambridge University Press, 2006), pp. 4-19 to 4-22. Piesse, J. and
Thirtle, C., "Agricultural productivity in the United Kingdom", chapter 7
of *The Shifting Patterns of Agricultural Production and Productivity
Worldwide* (Iowa State University, 2010), pp. 152–154.

## What worries me

- **A town can still hire more hands than it has.** The mend above stops the
  founding that set it off, not the thing itself, which is the port's: when a
  town's demand for hands is above its people even at twice last month's wage,
  everyone asked for is put to work and paid. Somewhere between one run in
  four and one in twelve has such a "wild year" under any rules, most of them
  small (`prices.md`, "In company with the machines" and its first worry).
  The machines raise the stakes, because the land's output and prices now move
  far from where they were, and anything that still remembers an old price
  can ask for a great many hands. Under the commons scenario a wild year
  can be the end of an island: the loss goes to the common fund, and the
  port's fund charges it to every household by head. The game's rules are
  mended for that (`mines.md`, "Under the commons"); the machines alone over
  the port are not, and seed 3 of sixteen stops there in 1837, ruined since
  the wild year of 1753.
- **A new town's first year of land use is still read off 1750.** The yearly
  land step bids for a new town's cells with that town's average prices and
  wage over the year before it existed (`pbar`, `wbar` in `sim::yearly`): the
  base prices, and a wage of nothing. Land moves a little each year, so it is
  one year's nudge and I saw no harm from it; it is the same kind of stale
  number as the one mended and wants the same look.
- **The converter in company with the works mechanism**: the section above.
- **The cap is reached.** With six families quality is at 4 in nearly every
  seed by 1900 (3.98 on average, 3.81 without families), so the last years
  grow less. Past the cap the land's old arithmetic returns: more people on
  the same ground, and nothing getting better. The cap is `learn_cap`'s twin
  and was left; a curve that flattens without stopping would be more honest
  than a ceiling, and wants its own calibration. Since 19 November 2026 a
  stand-in ramp lifts it from 1901 ("The ceiling's ramp"); the ceiling of
  the played century is unchanged.
- **A steel rail's worth is taken at the mill, so it cheapens new track
  too.** A steel rail outlasts iron ones, which is worth something to a
  railway that must relay its line; a mile of new line needs the same weight
  of rail either way. With one good called rails there is nowhere else to put
  it, so a steel mill's rail is three rails for building as well as for
  relaying.
- **What the pumps add now lags their deliveries by years**, in the game and
  from 1750: part of "machines stand for years" and meant, but it does mean
  the mines of a game differ a little from the port's from the first year
  (the land under mines in 1750 is 3 per cent larger in every seed).
- **Steel still has no use of its own.** It matters here because the engine
  builders learn from it. Households already take nine tenths of their
  implements as steel in 1840 (0.87 on today's eight islands, from
  `share_implements_steel` in the sweep's `annual.csv`, but 0.02 on seed 3,
  which pours the least steel). A steel that goes into the machines themselves
  would be a change to the engine works' recipe, which is content for another
  night.
- **A steel rail mill in 1815.** In one run of thirty-two (seed 6 with
  families) the mill was found by a draw of about one in two thousand and ran
  on crucible steel for twenty-five years before any converter. The discovery
  rule allows such flukes for every method; this one reads oddly.
- **The model's own index understates all of this.** It prices the 1750
  basket, heavy in firewood and wool. On the chained index the game's 1900
  wage was 2.82, not 2.08, when the machines stood alone; in today's game it
  is 4.24, not 2.60 (the sweep's `real_wage_chained_1900_vs_1750` and
  `real_wage_1900_vs_1750`).
- **Farms are never all mechanised** (0.83 of farms in 1900): with
  `adopt_span` 6 the last farms wait until the machine earns seven times its
  cost. That is the price of a calm machinery market while the engine works
  answer slowly; with a faster works sector the span could come down.
- **A farm equips itself only as fast as it will later replace.** A farm that
  takes up the machine buys at the steady monthly rate from the first month,
  and what stands on its land builds up over `life_months`; one that gives it
  up stops buying and its machines wear out as slowly. The account is exact,
  but nobody buys a machine outright. That would be nearer the truth and
  would make demand for machinery lumpier, which is the thing this mechanism
  set out to calm. While a town's machines are still building, its farms pay
  for more than is standing: at the worst (none standing yet) machinery can
  take `boost / (1 + adopt_span)` of the price of what they grow, from a
  ninth with the machines of 1750 (a boost of 0.8) to nearly a half at the
  cap (3.2) at the game's numbers. With `adopt_pumps` on and quality near the cap
  a pump's boost is 8 and that share could pass the whole price; the switch
  is off, and wants this looked at before it is turned on.
- **One wild year in the 1750s, somewhere.** In one seed of sixteen the real
  wage doubles for a single year and falls back (the port: seed 3 in 1753;
  the game: seed 7 in 1755, and not seed 3). It is the port's own oddity,
  moved to another island by the different history, not something the
  machines do; it is worth its own look. (It got one when the machines were
  merged: a town hiring more hands than it has. See the first worry.)
