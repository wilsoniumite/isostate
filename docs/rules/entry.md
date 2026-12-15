# Entry's weighing: only the methods that could pay

Since 15 December 2026 (`night/g-speed-entry-sparse`). Not a rule of its own and no switch: a page on how
`firms::entry` weighs the towns' methods, which since this date does the same sums with less work
(`crates/isostate-core/src/entry.rs`). It chooses exactly what the full weighing chose, to the bit: both
golden tests, the gate's sweeps and every run are what they were.

## Why

Every year each town weighs every method it knows for a new works: it draws the method's candidate sites,
sizes the works, and reckons its return on every site, and the best site is proposed if its return passes the
hurdle ([works.md](works.md)). On today's content (30 goods, 51 methods) that is 0.03 s of a year. At 300 goods
and 1,200 methods (the synthetic content of the speed bar's measure, fed to an island the size of today's on
landfall area 17), it was 1.70 s of a mean year of 3.27 s: half the year, though in a town most methods could
not pay on any of its sites. The switch to the game engine is to bring that many goods, so entry was to weigh
only what could pay before the first new family of goods arrives.

## How it weighs

1. **Every method's draw is still made.** The candidate sites are drawn from the firms' random stream, and how
   many numbers a draw takes depends on the sites' weights (a draw that lands on a site already chosen is drawn
   again). A method passed over without its draw would move every later draw, and the game with it. So each
   method's draw is made as before; what can be left out is everything after it. A method with no works near
   any of the town's sites has the same weights to the bit as every other such method, so the town works them
   out once, with their running sums. Whether a method has works near is read from the counts of works near
   each site (`same_counts`) only for a method some works of which has stood since those counts were made:
   they are made once a year from the works then standing, each of which still stands or has closed since,
   and a works never changes its method, so any other method's counts are nought. The draw itself (numpy's choice without replacement) now finds its hits by halving on running
   sums, adding again only the sums after the first site taken out in each round: the same draws to the bit
   (`rng::tests` holds it against numpy's algorithm on 3,000 populations).
2. **A bound before any site is weighed.** The best return the method could make on any site of the town is
   bounded from above: its output at the town's price less the merchant's spread (carriage to market only
   lowers it); each input at its cheapest delivered price on any of the town's sites; the works as productive
   as the site with most works of its own nearby allows; no walk to work; heat at the cheapest fuel; the
   town's lowest rent; and its plant at the town's prices. Where even that, with a margin of a part in a
   thousand million for rounding, is below the hurdle, no site can pass it, and the method is passed over.
   A method with a share of its labour in the tasks' classes ([tasks.md](tasks.md)) is never passed over by
   the bound, since the machines change its hands and its plant; under the game's rules that is every method
   of today's content, so on today's content the bound does nothing and costs nothing.
3. **Only the goods the method uses.** A method the bound leaves in has its return on each site reckoned over
   its own inputs, not all goods: the same sums in the same order, so the same numbers, since a good it does
   not use adds exactly nothing (every delivered price is a number; the unreachable are carted at a million).
   The price of heat on a site is the same for every method that burns, and is reckoned once a town.
4. **The proposal keeps its best site's sums.** A method whose best site passes the hurdle keeps the full
   sums (every good) of that site alone, for the record of why its works stands; the sums on one site do not
   depend on the others, except where the tasks' machines price their plant at the sites' mean hands, which is
   weighed in full as before.

## The check

The full weighing stays in the code as entry's definition (`firms::proposals_full`). With
`ISOSTATE_ENTRY_CHECK=1` in the environment (or `entry::set_check(true)` on the thread), every entry runs both,
the full one on a copy of the random stream, and stops the run where they differ: in any proposal (town,
method, site, return, size, and every field of the sums kept), in any weighed method's return on any site, in
a method the bound passed over that the full weighing would have proposed, or in the state of the stream.
`tests/entry_sparse.rs` runs the check on settled area 7 to 1850 and landfall area 17 to 1900 under the game's
rules, and on landfall area 17 to 1850 with the tasks' rule off so that the bound is met.
`ISOSTATE_ENTRY_COUNTS=1` prints one line a year: the draws made, the methods the bound passed over, those with
no site with room, those weighed site by site, and those proposed. Neither is read by any rule.

## What it measured

Processor seconds a year (a work build on a machine kept busy by other builds; each year's share of the
turn timer's wall-time part scaled by its processor time), 1750 to 2050, six families, on the speed bar's
synthetic content fed to an island the size of today's (fed2: 300 goods, 1,201 methods, found from the 1760s
to the 1930s):

| run | entry a year, before | after | times less | entry's share of the mean year, before | after |
|---|---|---|---|---|---|
| landfall, area 17 | 1.700 s | 0.153 s | 11.1 | 52.1% | 9.3% |
| settled, area 7 | 0.903 s | 0.091 s | 9.9 | 44.0% | 7.6% |

The whole run: 1,009 s of processor time before and 514 s after on landfall, 638 s and 378 s settled; the
slowest year on landfall 6.33 s before and 3.75 s after (1961 both times). The series and events of every run
before and after are the same to the byte. On today's content entry is a quarter quicker (0.023 to 0.017 s a
year on landfall area 17) and the runs are the same to the byte.

Of the 4.3 million weighings of a town's method over the landfall run, the bound passes over 78 per cent.
Of what is left, most are proposed: the bound is close. What entry costs now is mostly the draws, which an
exact entry must make.

Two other designs were measured and refused, on the same run (each method's case as the full weighing saw it):
- *Methods indexed by their output, weighed only where the output's market signals entry* (its market went
  short last month): passes over 92 per cent, but loses 80 per cent of the full weighing's proposals. Works
  mostly enter to undercut a market that is served, not to fill a shortage.
- *A bound kept from last year* (a refused method weighed again only once its output's price passes the
  price its best site would have needed): passes over 79 per cent, about as many as the bound, but loses 3.4
  per cent of the proposals, since a method's chance moves with its inputs, the wage, the rents and the works
  near, not only its output's price. Made exact it would be the bound.

Both would change the game and need a switch; the bound changes nothing, so there is no switch.
