# Gauges and the linked measure

What share of the price of everything ends up as wages, and what a wage buys,
read off the records once a year. This page holds two rules that only watch:
`gauges` (`gauges.rs`) and `linked` (`linked.rs`). Nothing in the economy
reads either, and neither draws a random number.

## How it works

### The gauges

1. `gauges::init` (from `sim::start_from`) turns them on only when
   `gauges.enabled` and `accounts.enabled` are both on. Without the books
   they do nothing. `add_series` registers 17 `gauge_` series after the
   books' own (`observer::init`).
2. At each year's end `sim::end_year` calls `gauges::close_year` right after
   `accounts::close_year`, and `reckon` reads that year's books alone.
3. **The cost system**, good by good, island-wide. On the land a sector's
   value is wages and carting (work), rent, the merchants' spread (`rest`) and
   its inputs, shared among the goods the land bought by what each cost. In
   works a method's value is wages and carting in and out (work),
   site rent, materials and fuel split by the books' `uses`, and profit. The
   plant worn out (capacity times `depreciation` times the method's `m_cap`
   bundle at the town's prices) is taken out of profit and counted as goods
   used up. Carting between towns is work in the good carried.
4. **The whole chain** is the reckoning's ([reckoning.md](reckoning.md)),
   town by town: of each good's reckoned price in each town, hours and
   carriage are wages, ground is rent, waiting is the rest, and the presence
   among the hours is the floor's. A good with no reckoned price in a town
   is all the rest there. A good's island chain is its towns' weighted by
   what each spent on it (by what each made of it where none spent, and
   alike over the towns that reckon it where none made it, as machinery
   before its first mill; while no town can make a good at all, its chain
   has no number). The
   first three add to one; the worst miss is `chain_error`. Without the
   reckoning every figure read through the chain is no number. (Until 18
   December 2026 the gauges solved `(I - a)^-1` on the island's input shares
   of the year's books, with the owners' profit as the rest.)
5. From the chain: the share of spending paid out as wages, rent and the
   rest, each town's spending through its own chain; the households' basket
   alone; the floor (below); labour inside machinery and inside new plant;
   each town's gauges (`TownGauge`): pay over income, and the shares of what
   was bought in the town that come to rest as wages, rent (house rent among
   it) and the rest, which add to one. The last two are the wage card's and
   are not kept in a save (`state_file`): a game opened from a save has them
   for the years played since.
6. **What a wage buys.** The people-weighted mean wage over the first year's,
   over chained Fisher indexes of what households bought, a link a year on
   the goods bought in both years: made goods, the land's goods (a good some
   land sector makes) and all. These are `gauge_fork_*`.
7. Hours worked in works over hours by each good's hand method (`hand_methods`:
   of the methods known in the first year, the one with the most work a
   unit); hands in methods found within `NEW_WORK_YEARS`; services spoiled.
8. The machines for tasks are plant too: `tasks::book_of` adds their book and
   their wear, and `tasks::land_return_of` splits the land's rent into the
   machines' return and the ground's part.
9. Each figure fills the twelve months of its series. `GaugeYear` keeps the
   rest, for the run file's header and `LiveYear::gauges`.

**The floor under work's share.** Every hand's work is made free except the
class of presence, work no machine may do (`tasks::PRESENCE`, read from the
content's classes of task; the shops and the emporium hold a tenth, care homes
all of it). Each good's price falls by the free work through its chain;
rent, the rest and the recipe a unit stay in money, and spending keeps its
money shares good by good. The floor is the share of that spending still
paid as presence wages. `presence_today` is the same work at today's prices.

### Coverage

How much of everybody's living the land's rent could pay, each year, after the
coverage ratio of *Pinning the Wage to Scarcity and Technology*: the year's rent over what a modest living for every person costs.
The paper's figures for the United States are 0.30 in 2025 (0.15 to 0.59 by its
specifications) and about 0.05 in the 1950s.

**What the paper divides by.** A fixed bundle of goods, priced at each year's
prices: the poverty line Mollie Orshansky drew in 1963, for one person living
alone or a head of a family of four, times the people. It is not a living of the
day; it is a 1963 living carried forward at the day's prices. As a share of
income a head in 2025 it is about a ninth (a head of a family of four) to a
fifth (one person alone), against personal income a head (estimated, from the
census's thresholds and the national accounts as remembered, not looked up); so the paper's 0.30
says the rent was about 3 to 7% of income.

**The game's nearest.** The game has one priced bundle of a decent working
living: Allen's respectable basket ([engel.md](engel.md), "Allen's reading";
`basket.rs`), a man's year of bread, beans, meat, eggs, butter, cheese, beer,
soap, linen, light and fuel, at each town's prices. Coverage takes a head's share of
a family's baskets (a man, a woman and two young children: three baskets and 5%
for rent, over four), as the paper takes a head of a family of four, and every
town's people: `basket::respectable_living`, read each month in `purse::rents`
and summed. Like the paper's line it is a fixed bundle at the day's prices; it is
a living of 1750, where the paper's is one of 1963. The year's rent is every
town's above nothing, as `econ::pay_rent` paid it out. `purse::close_year`
divides the two sums: `PurseYear::coverage` and the series `state_coverage`, the
year's figure in its twelve months as the gauges' are. It stands on the Laws tab
beside the rent dividend, with its graph in the tooltip. It watches only.

**And the rent over the floors.** Beside it the purse keeps the rent over
everybody's floors: each need's floor a head at the cheapest good that serves
it (`State::subcost`) times the people. It is the least a head can live on in
the game, not a living anyone would choose: `PurseYear::over_floors` and the
series `state_rent_over_floors`. It is not on the Laws tab.

**What they read.** Planets 1 and 7, half settled at England's density (21
December 2026):

| year | coverage, 1 | coverage, 7 | rent over the floors, 1 | rent over the floors, 7 | the basket's share of income a head, 1 | rent over income, 1 |
|---|---|---|---|---|---|---|
| 1750 | 0.13 | 0.14 | 0.61 | 0.63 | 1.2 | 0.16 |
| 1800 | 0.15 | 0.21 | 0.63 | 0.79 | 0.84 | 0.13 |
| 1850 | 0.59 | 0.42 | 1.1 | 1.0 | 0.16 | 0.10 |
| 1900 | 1.4 | 1.2 | 3.0 | 3.6 | 0.07 | 0.09 |
| 1950 | 0.15 | 1.8 | 0.77 | 5.2 | 0.18 | 0.03 |

In 1750 a respectable living for everybody costs about all the region's income
(1.2 and 0.95 of it), and the rent would pay a seventh of it. The paper's 1950s
figure is near the game's 1750. By 1850 the basket is a sixth of income, the
share the paper's line is in 2025, and coverage is 0.4 to 0.6, above the
paper's 0.30 because the game's rent is a tenth of income where the paper's is
3 to 7%. By 1900 the basket of 1750 is 7% of income, and coverage passes one. That the game passes one by 1900, where the United States stands at 0.30 in 2025, is the game's people growing rich too early ([opening.md](../designs/opening.md)), not a fault of the gauge: read it as a ruler. Planet 7 goes on rising, to 2.4 by 1974. Planet 1 turns down after 1930: its rent falls from 7% of income to 3% and its people from 4.7 million to 3.6 million by 1974, through dearths every few years, and its coverage of 0.06 to 0.15 from 1950 lies near the paper's for the 1950s for a reason the paper's does not share.
After that it says how cheap 1750's living became; to read the paper's question
in the game's later years, the basket would have to be one of the day, which the
game does not draw (the backlog's item on coverage).
On the Laws tab the tooltip says so: above 100% it gives how many times over the
year's rent could have paid that living. The figure is the last closed year's and
moves only when a year closes; on 21 December an explorer saw it move from 100% to
154% with the clock stopped in January 1890, which was the tab showing a figure kept
from 1850 until something made it ask again. The tab now asks as each year comes in.

### The linked measure

1. `linked::start` (from `sim::start_from`, once the warm-up is over) makes
   the first link from the warm-up's last month, where the basket of 1750
   and the chained index ([engel.md](engel.md)) begin too.
2. Each month `linked::record_month` (from `observer::record_month`) reads
   what households and landlords bought of each good, and its price weighted
   by what was bought in each town (the island price where nothing was
   bought). It writes three series:
   - `cpi_linked`: the link's basket at the month's prices over its cost at
     the link's prices, times the level the link began at.
   - `real_wage_linked`: the mean wage over it, 1 at the warm-up's end.
   - `made_linked`: every good made (gross) at the link's island prices, in
     money of the warm-up's last month.
3. A link begins every `link` years from the first (`begins`). `new_link`
   takes the means of the `window` years before it as the new basket and
   prices, and joins it to the old over that window, so the series has no
   step where a link begins.
4. `observer::clock_series` makes the news's slump clock read `made_linked`
   in place of `gdp_real` while the rule is on, and `observer::wage_series`
   makes the news (the real wage's milestones, what a wage buys in a dearth)
   and the report read `real_wage_linked` in place of `real_wage`. `pay.rs` reads
   `real_wage_linked` ([pay.md](pay.md)); the viewer's charts read the
   linked wage and what is made a head (`ui.rs`, `work_charts.rs`).

## Its numbers

| name | value | what it does | where it comes from |
|---|---|---|---|
| `gauges.enabled` | on | read the gauges (needs `accounts.enabled`) | |
| `MADE_AT_LEAST` | 1e-5 | a good worth less than this share of all made is taken as not made | picked by hand |
| `NEW_WORK_YEARS` | 40 | years a method counts as new work | picked by hand |
| `depreciation` | 0.04 | the wear the gauges price (the economy's own rate) | `Params` |
| `merchant_spread` | 0.06 | the merchants' part of a value | `Params` |
| `years_purchase` | 25 | land valued at this many years of its rent | `Params` |
| `linked.enabled` | on | keep the three series; the slump clock reads what is made | |
| `linked.link` | 5 | years a link keeps its basket | the shortest that kept the wage inside a fixed-basket band on every island tried |
| `linked.window` | 5 | years before a link whose means make it | one turn of timber's price cycle |

`linked` is fixed whole when the island is made (`AtStart::Whole`). Both
rules default to off and are on in `game()`.

## What must stay true

- **They change nothing.** A run with either rule on is the same run, number
  for number, as with it off. Only the series and the run file differ.
- **The gauges' and the pay's series are the books' own**
  (`accounts::own_series` counts `gauge_` and `pay_`), so a save's
  fingerprint leaves them out and the golden test hashes them with the books.
- `tests/gauges.rs`: off, nothing is kept, no `gauge_` series exists and
  `params.json` does not mention them; without the books they do nothing;
  on, each series holds the year's figure in all twelve months.
- **A good made in next to nothing has no direct shares.** A few works
  making almost nothing carry their whole wear on a value of almost nothing
  (it once put the old solve's check out by 5.7). That is why
  `MADE_AT_LEAST` exists.
- **A link's means come from the years before it, never round it.** The
  series is written month by month and the news reads each year as it ends.
- **Links of a year drift where prices bounce.** Timber swings fivefold
  against the wage every few years; a yearly chain weighs it by the cheap
  year going up and the dear year coming down, and the halves do not cancel.
  An index of what is made, chained yearly, grew far faster than any fixed
  basket allowed. A link of five years stayed inside; one of 25 misses how
  fast households leave what grew dear.
- **The basket of 1750 misleads after 1900.** By then it is mostly a price
  of timber, and real output on it reads a depression every dear-timber year.
  It goes on pricing what nobody buys any more. The report's real wage read
  it until 20 December 2026. On planet 2's landing
  it read 0.03 in 2050, where the people lived on 3.6 baskets a head and the
  linked wage read 0.20: timber, a fifth of that basket's cost in 1750, was
  84% of it in 1960, when nobody bought any. On planet 1's settled start it
  read 2.42 in 1900, inside history's band, where the linked wage read 14.8:
  wool and services, 42% of the basket in 1750 and nothing bought in 1900,
  were 69% of its cost, the households having turned from wool to cloth at a
  fifth of its old price. The report and the news now read the linked wage,
  as the game's chart does (`observer::wage_series`); the report keeps the
  basket of 1750 as a column of its own (`report::BASKET`).
- `linked.rs` tests: a new link has the old one's mean over its window;
  links begin every `link` years.
- The input shares are G by G a year: the run file writes them a row at a
  time (`record::Rows`).

## What is wrong with it

- The chain is the reckoning's cost, not what was paid: the rest is 12% on
  the plant, not the owners' profit.
- Wear is reckoned at the year's prices, not paid.
- Labour inside machinery swings with its makers' profit.
- The floor counts presence in works only; the land's sectors that hold
  some (`data/matter/tasks.toml`) are left out.
- `lost_services` and `labour_in_machinery` read goods by the names
  `services` and `machinery`: a content without them has no number (NaN)
  for them, and the land's inputs go to the goods it has of machinery and
  `rails`.
- `fork_room` starts when the room rule acts (`ground::acts_in`), which is
  itself `ground.from`, a date.
- `made_linked` is gross output: iron counts again in the rails.
- A new good enters a link only at the next one; its arrival is not counted.

Incomes from work and property ([incomes](../designs/incomes.md), in
docs/ROADMAP.md's Economy line) replace much of what the gauges reckon from
outside with real incomes.
