# The probe of joint products: the core's own rule of stock and price, on four cases

Written on 11 December 2026, as the first item of step 1 of matter's route
([matter-route.md](matter-route.md), "When"). It answers the route's second question: can a monthly market
of the core's kind price joint products? Every ore gives several goods, so if matter is to become the core,
the core's market must find the prices of co-products. Matter's old bench never brought a co-product within
1 per cent of its price ([matter-core.md](matter-core.md), "The market"), but that bench ran a rule of its
own. The core's own rule had never been tried on a works that makes two goods. Here it is copied line by
line into matter's bench (`crates/isostate-matter/src/bench_core.rs`) and run on four cases small enough to
know the answer (`src/bench_cases.rs`), two ways: as the core reads a works today (arm A) and under the four
rules of interface 2 ([core-interfaces.md](core-interfaces.md), section 2; arm B). Nothing in the game
changes: the crate is matter's, and the game does not use it.

This page reports and does not decide. What a result means for step 5's market of plants is for the order of
work to read.

## In short

- **Interface 2's rules find the programme's answer.** Under arm B, with the flow term reading what the works
  offered, every case settles inside 25 years: a weighted price error under a ten-thousandth against the
  programme's duals grossed up by the margin the core holds on purpose, and quantities and hours equal to the
  programme's.
  Copper settles in 20 to 32 months, the deposit in 14 to 26, the two flocks in 74 to 95, and an unwanted
  co-product's price reaches nought (a thousandth of its base) in 192 to 227 months.
- **Today's rule finds the quantities but not the prices of a joint pair.** Under arm A the two flocks run
  exactly as the programme runs them, but wool's price sits at 26.2 hours against the programme's 2.6 (4.8
  grossed up): the wool sheep's whole cost is charged to its wool. Unwanted co-products are stocked for ever
  (diesel's stock is 608 units after 25 years, heavy oil's 904), and a full deposit shared by rooms runs the
  dearer works, at 22 per cent more hours than the programme.
- **The flow term must read what was offered.** Read as the core reads it today, what the merchants refuse
  never shows as a surplus, so an unwanted co-product's price falls only on the stock's gap, about 1.8 per
  cent a month, and has not arrived after 25 years. Read as what the works offered, it arrives.
- **Two numbers are not the price rule's.** Read at full use, the capacity rule of the brief sends the price
  of any good with one maker to its ceiling of 40 times base; and a site held by one works whose capacity
  is the site's cap never shows a rent, since it is never over-asked.

Arm B comes nearer, because valuing the run at its whole revenue gives the market the programme's own
equations, each marginal row's outputs worth its cost (grossed up by the margin its works hold), where arm A's
valuation on one named output charges a joint row's whole cost to that good alone.

## The bar, and the commit that holds it

The bar is the head of `bench_core.rs`, committed on its own in decf18b5 ("The probe of joint products has
its bar, written before the rule exists or runs"), before any code of the rule and before any run. Each line
is read within 300 rounds of a month each, 300 months, which is 25 years:

1. no price moves more than 1 per cent a round over the last 50 rounds;
2. the weighted price error against the programme's duals is under 0.1, weighed as the old bench weighs it
   (each good with a final demand at its value at the programme's prices, goods the programme prices above
   nought only), and each co-product the programme prices above nought is within 10 per cent of its dual;
3. made = sold + thrown away + change in stock, every good, every month, to 1e-9;
4. an unwanted co-product (dual nought) sits at its floor: thrown away under arm B, stocked under arm A.

A line is met when it holds in each of the last 50 rounds. Decided beside it, before the run:

- **Each arm's reading.** Both arms are read against the same prices, since the question is whether each
  finds the programme's answer. Arm A's line 4 asks for the price within 1 per cent of its floor of 0.05 of
  base and nine tenths of what is made beyond use going into the stock; arm B's asks for the price to count
  as nought and nine tenths thrown away.
- **A co-product at nought** is judged by quantities, hours and joint value, never by a relative error at
  nought: the programme disposes freely, and a tiny change in demand can flip its split between two joint
  rows while each row's joint value holds.
- **A price heading for nought.** A multiplicative step can fall about 11 per cent a month for ever and never
  arrive, so a price under a thousandth of its base counts as nought, and line 1 does not count its moves. At
  the speed limit a price gets there from base in 58 months.
- **The core's wedge.** The bar is read against the duals grossed up by the margin the core's works hold, and
  the raw error is printed beside it. A works runs at half its capacity at a margin of 0.03 of its price and
  near full at about 0.2, so at a use u it holds m*(u) = 0.03 + 0.04 ln(u / (1 - u)): below nought under a
  use of about a third, unbounded at one. The grossed-up prices make each row the programme runs (and that
  is not on a site with a rent) worth its hours and inputs over one less m* at its programme use. The
  merchants' spread of 0.06 is not in the wedge: the core's use margin (`econ.rs`, `firm_demand`) leaves it
  out, and it reaches only the yearly review's return, which is off here.
- **The speed limit.** A price and its anchor move at most 0.12 in logs a month: halving a price takes six
  months, falling from base to a floor of 0.05 at least 25.
- **Capacity**, below.

## The rule as copied

One town, a month a round, no trade between towns and no carriage, the wage one an hour (the unit the
programme's duals are in). The core's labour market is left out: every works hires what it asks for. The
order of the month is `econ::step_month`'s, and every number is the core's, at its line on main at f1c0b83f
(`crates/isostate-core/src/`):

| what | the core's number | where |
|---|---|---|
| sales smoothed | 0.8 old, 0.2 new | `econ.rs` :1541 |
| the stock's gap against two months of sales | `price_target_months` 2 | `tree.rs` :858-876; `params.rs` :812 |
| the anchor's speed on the gap | `price_speed` 0.03 | `params.rs` :808 |
| the anchor's speed on the month's imbalance | `price_flow` 0.08; nought under 1e-9 | `params.rs` :809; `econ.rs` :1550 |
| the most a price or anchor moves a month | 0.12 in logs | `prices.rs` :40 (`MAX_STEP`) |
| the merchants' markup on the gap | 0.5; none on a good losing above 0.1 a month | `prices.rs` :97, :221, :241-243 |
| floor and ceiling | 0.05 and 40 times base; the long-run riding off, since there is no cost of living here | `params.rs` :813-814; `longrun.rs` :155-168 |
| the expected price | 0.7 old, 0.3 new | `econ.rs` :1565; `params.rs` :855 |
| the merchants' take | all up to 4 months of sales, none from 8; a stock under 0.01 of a month's make is a crumb, no glut | `prices.rs` :350-357, :371-381, :394-399, :117, :122 |
| the works' use | sigmoid((m / pout - 0.03) / 0.04) times the take | `econ.rs` :53-55, :697-705; `params.rs` :836-837 |
| hands | 0.35 of the way a month; kept hands cut by the fill, at most 1.5 times need | `params.rs` :811; `econ.rs` :1137-1138 |
| the month's make | hands over hours and last month's fill (at least 0.05), within capacity | `econ.rs` :916-921 |
| fill | the stock at the month's start over what was asked | `econ.rs` :1033-1039 |
| revenue | less the spread of 0.06 | `econ.rs` :1164-1165; `params.rs` :829 |
| the yearly review (written, off) | grow above a return of 0.12 and a use of 0.65 by K min(0.5, 0.2 return / 0.12); shrink by 0.15 under a use of 0.25; a loss year at a return under nought and a use under 0.15, closing after three; wear 0.04 | `firms.rs` :501-575; `params.rs` :833, :838 |

The start is the core's: every price and anchor at base, the cost recursion's whole-cost price with rents at
nought (Leontief and Sraffa's recursion, `Joint::Whole`, applied over the programme's columns); every stock
at two months of sales, sales at the good's whole demand; fill at one. The review's plant is a stand-in (a
unit of capacity's plant is a year of its row's hours) and step 2 replaces it.

## The arms and the readings

**Arm A, today's rule with outputs added as the core would read them.** A works is valued on its named
output alone, and no co-product is credited to it: merchants stock the co-products and sell them at their
own prices, but the works' margin reads the named output, since today's core has one output to a method.
The merchants' brake falls on the named output, every floor is 0.05 of base, and a deposit its works would
overrun is shared in proportion to their capacity, as fixed rooms, at no rent.

**Arm B, interface 2's rules.** A run is valued at its whole revenue, at the prices of what the merchants
took. The brake falls on each output, and what the merchants refuse is thrown away at the works, neither
stocked nor a cause of short time. A co-product's floor is nought; a good no row makes jointly keeps 0.05 of
base. A full site goes to the works that bid most, by their surplus a unit of site, in that order and with
no logit; its rent moves at the core's speed for land (`land_adjust`, 0.2 a month, `params.rs` :853)
toward the surplus of the last works served while the works ask for more ground than the site holds, and
toward nought otherwise. It is never set against an importer.

**The flow term, two readings.** *Today*: what arrives is what entered the merchants' stock, so under arm B
what was left after their refusal. *Offered*: what arrives is what the works made and offered; under arm A,
where the brake shortens the works rather than refusing goods, that is what was made plus what the brake held
back of the named output.

## The cases

Every number is the crate's own stand-in, chosen so that the programme's answer is unique and plain, and
each says on its line in `bench_cases.rs` why it is what it is. A month's figures, in hours. There is no door
abroad. A test checks that `lp::solve` gives each answer, that every activity in it is strictly above
nought, and that every idle row is strictly dearer than its outputs are worth.

| case | rows (hours a unit) | demand | the programme's answer |
|---|---|---|---|
| copper and sulphur | sulphide smelter {Cu 1, S 1} 6, on a site of 8; oxide smelter {Cu 1} 14; pyrite {S 1} 3; acid works S 1 to acid 1, 2 | Cu 10, acid 15 | Cu 14, S 3, acid 5, the site's rent 11; 127 hours |
| wool and mutton | wool sheep {W 0.2, M 1} 5; meat sheep {W 0.05, M 1.2} 5.5 | W 3, M 20 | W 2.632, M 4.474, both flocks run; 97.4 hours |
| one flock (the control) | a sheep {W 0.2, M 1} 5, named for its mutton | W 3, M 20 | W 0 (4 made, 3 wanted), M 5; 100 hours |
| the refinery's split | crude 1; refining Cr 1 into {Pe 0.45, Di 0.30, Hv 0.25} 0.5 | Pe 9, Di 4, Hv 2 | Pe 3.333, Di and Hv 0 (6 and 5 made); 30 hours |
| a full deposit | works A, B and C on a deposit of 10, at 4, 6 and 8; a works off it at 10 | lead 15 | lead 10, rent 6 (the best works' surplus against the works off it); what the second could pay, 4; 90 hours |

Each row's main good is the one the core would name its method for: the sulphide smelter copper, the wool
sheep wool, the meat sheep mutton, the refinery petrol. The one flock is named for its mutton, since a flock
kept alone is kept for its meat, and arm A then has a co-product to stock.

## Capacity

Capacity is set by a rule stated from the case, never from the programme's activity, and frozen: **each row
can meet the whole demand for its main good at a use of 0.65, within its site's cap.** The whole demand of a
good is its final demand plus what the rows that take it would take at the scale that meets their own main
good's. The 0.65 is the core's: the use above which its yearly review grows a works, so it is the smallest
works that review would leave standing to meet that demand.

The brief that set the probe asked for the whole demand at full use. Read that way, every row that is a
final good's only maker (the acid works, the refinery) must run at a use of one in the programme's answer,
which the core's sigmoid reaches only as the margin goes to infinity, so that good's price would climb to
its ceiling whatever the joint product does. That was decided before the run, and the control at full use
shows it (below). A second control sets each row at twice the programme's activity; it hands the rule the
programme's answer as its scale.

## What it found

`cargo run --profile work -p isostate-matter --example probe -- --out DIR` prints every case under the stated
rule and its two controls, each arm and reading, 60 runs of 300 months in under a second. Two runs print the
same to the byte. The books close in every month of every run: the largest gap is 5.7e-14.

**At the stated capacity, 300 months (25 years).** Months are the first from which a line holds to the end;
"never" is never in 300 months (25 years). Errors are the weighted price error at month 300, grossed up and
raw.

| case | arm, flow | bar | steady from | prices from | unwanted at its floor from | error grossed | error raw | hours / programme's |
|---|---|---|---|---|---|---|---|---|
| copper | A, either | met | 27 | 15 | none in the case | 3e-7 | 0.048 | 1.000 |
| copper | B, either | met | 32 | 20 | none in the case | 4e-8 | 0.048 | 1.000 |
| wool | A, either | **not** | 16 | never | none in the case | 0.404 | 0.726 | 1.000 |
| wool | B, today | met | 91 | 112 | none in the case | 3e-9 | 0.108 | 1.000 |
| wool | B, offered | met | 74 | 95 | none in the case | 2e-10 | 0.108 | 1.000 |
| one flock | A, either | met | 74 | 5 | 73 | 4e-11 | 0.058 | 1.000 |
| one flock | B, today | **not** | never | 90 | never | 2.3e-3 | 0.056 | 1.000 |
| one flock | B, offered | met | 228 | 59 | 227 | 8e-5 | 0.058 | 1.000 |
| refinery | A, either | met | 64 | 8 | 63 | 6e-11 | 0.099 | 1.000 |
| refinery | B, today | **not** | never | 96 | never | 2.0e-3 | 0.097 | 1.000 |
| refinery | B, offered | met | 193 | 50 | 192 | 1.3e-5 | 0.099 | 1.000 |
| deposit | A, either | met | 22 | 9 | none in the case | 7e-4 | 0.020 | **1.224** |
| deposit | B, either | met | 26 | 14 | none in the case | 3e-9 | 0.021 | 1.000 |

What sits behind the table:

- **The grossed-up error is near nought wherever a run settles with the programme's quantities, and that is
  nearly by construction.** With fixed demand and frozen capacity, a settled run that makes what the
  programme makes has each works at the programme's use, so at the margin m* its sigmoid holds, so its
  prices solve the grossed-up equations. What the probe tests is therefore whether a run settles, how
  fast, with what quantities, and whether an arm's equations are the programme's. The raw error, 0.02 to
  0.11, is the wedge itself: copper 13.38 against 14, petrol 3.66 against 3.33.
- **The split of a joint pair is fragile; its joint value is not.** The two flocks' grossed-up duals are
  wool 4.80 and mutton 4.28, against the programme's 2.63 and 4.47: wool moves 83 per cent for a wedge of
  a few per cent, because the two flocks' splits are close. The wool sheep's joint value, 0.2 wool and a
  mutton, moves only from 5.00 to 5.24, and arm B finds it to the fourth figure.
- **Arm A on the two flocks.** Both flocks run exactly as the programme runs them, since fixed demand for
  both goods leaves only one way to meet it. But each flock is paid for its named good alone, so wool
  settles at 26.2, the wool sheep's whole cost over its wool grossed up, and mutton at 4.47. Line 2 never
  holds: wool is 445 per cent above its grossed-up dual. The wool sheep's outputs are worth 9.7 hours a
  unit against a cost of 5.
- **Arm A on unwanted co-products** meets the bar as it was written, and the cost shows in the stock: the
  one flock's wool sits at its floor of 1.25 from month 73 with 306 units held after 25 years; the
  refinery's diesel and heavy oil at theirs from month 63, with 608 and 904 held, growing by 2 and 3 a
  month for ever.
- **Arm B on unwanted co-products, flow read today.** What the merchants refuse is thrown away and never
  arrives, so the flow term sees what they sell set against what entered their stock, a balance. Only the
  stock's gap moves the price: with five months of wool held (the brake keeps it between four and eight),
  the gap is -0.6 and the price falls 1.8 per cent a month. After 25 years wool is at 0.088 against a mark of
  nought of 0.025, still falling faster than line 1 allows; diesel and heavy oil likewise (0.012 and 0.008,
  2.1 per cent a month). What fails is that the surplus is invisible to the flow term.
- **Arm B, flow read as offered.** The refused part counts as arriving, the imbalance reads the surplus, and
  the price falls faster, about 3 per cent a month on average: wool crosses the mark in month 227, diesel and
  heavy oil in 192.
  Mutton and petrol hold their grossed-up duals meanwhile. The offered reading changes nothing under arm A in
  these cases, since no named output is ever glutted there.
- **The full deposit.** Under arm A the rooms rule gives each of the three works a third of the deposit, so
  the dearer two make 6.6 of the 10 a month that the programme gives the best one alone: 110 hours against 90.
  The price is right (9.79, the works off the deposit's cost over its held margin). Under arm B the best works
  takes the whole deposit and the hours are the programme's. Its rent ends at 3.79, which is what the second
  works could pay at the market's price (its surplus, 9.79 less 6), not the programme's 6.00, the best works'
  surplus against the works off the deposit: the best works never quite reaches full use, the second takes
  the crumb of ground left, and so it is the last served and sets the rent. Interface 2's words, "near what the
  second could pay", are what the rule does. Any rent between the second works' surplus and the best's
supports the same allocation, so the quantities do not tell the two apart.
- **Copper's site.** One works stands on it, with its capacity at the site's cap, so the works never ask for
  more ground than the site holds, and arm B's rent stays at nought against the programme's 11. The smelter's
  surplus a unit of site, 10.4 at the market's prices, is the rent it would bear.

**The controls.** At full use (the brief's words), copper's acid climbs to its ceiling of 200, forty times
its base, by about month 220; petrol reaches its own ceiling, and the one flock's mutton reaches it under
arm A and is still climbing under arm B. In these three cases the bar is never met, under any arm. The two flocks and the deposit, where no final good has a single maker, settle as under the
stated rule. At twice the programme's activity every verdict is the stated rule's, with smaller raw errors
(the wedge is 1/0.97 for every price-setting row).

## Pictures

*The pictures `matter-probe-copper.png`, `matter-probe-wool.png`, `matter-probe-sheep.png`,
`matter-probe-refinery.png` and `matter-probe-deposit.png` (written by `probe` into its `--out` folder, not
kept in the repository) draw each case's prices by month at the stated capacity, the best of its four runs on
the left and the worst on the right, the programme's duals dashed and the grossed-up duals dotted, on a
logarithm. `matter-probe-copper-full-use.png` draws copper under the control at full use, the acid climbing
to its ceiling.*

The best to look at first is `matter-probe-refinery.png`: arm A holds diesel and heavy oil at their floors
while their stocks grow, and arm B with the flow read today lets them slide for 25 years without arriving.

## What it leaves

- Demand is fixed and capacity frozen, so quantities are forced wherever the programme's rows are as many as
  its demands. Step 2 takes the rule to matter's real rows and whole menus, with demand by need and capacity
  that follows use.
- The interface's first test, a smelter whose sulphur nobody wants, and the shift of demand it asks for
  (mutton wanted more, wool's price falling), are not among these cases.
- Arm B's full site is shared by bid order with no logit; the interface keeps the farms' logit, which would
  give the dearer works a share by design.
- The yearly review is written and off.

## Step 2's results

Step 2 takes the same copied rule to matter's own rows: two hand cases with fields, four cases cut from
matter's menus, and the whole menus s1-all and s2 at 1900. Everything is one town, no trade, no carriage. A
month is one round of the rule, so "months" below are rounds too. The bar's new lines (the shock and its
ruler, demand by need, the capacity rule each run names) are in the head of `src/bench_core.rs`, committed
before their first run; where a line was changed after a first look and before the reported runs, the
head says so and why.

```
cargo run --profile work -p isostate-matter --example probe -- step2 --menu-caps both --menu-shocks --out DIR
cargo run --profile work -p isostate-matter --example probe -- find PATTERN --menu s1-all --cap 1900
```

s2's whole menu is run with no needs, as the bench runs it (`MATTER_BENCH_NO_NEEDS=1` in the
environment). The whole of step 2, 216 runs and their shocks, takes 17 seconds; two runs print the same to
the byte but for the wall times, and each setup's own check (two runs of arm B, flow as offered, capacity
following use, shocked up) is the same to the bit.

**What was added.**

- *Capacity that follows use.* Step 1's yearly review, switched on as the core has it (hurdle 0.12, wear
  0.04, grow at a use of 0.65). The return counts wages only, and a row's plant is 120 times matter's plant
  hours a month (twelve months of capital at a rent of 0.06 and wear of 0.04). Entry, sister works, room and
  lease, finance, the tasks' machines and trade are left out.
- *Demand by need.* The game's two needs at stage 6 (food and clothing, read from `data/content.toml` at run
  time) by the logit within a need and the linear expenditure system across needs, as the core's
  `econ.rs` does. Food is served by meat and grain, clothing by wool and flax. Each head's budget is twice
  the subsistence bundle at the opening prices, stated and never read from the programme; "fixed" beside
  "need" is what the households ask at those prices.
- *The shock.* Every final demand (or the heads) times 1.1 and times 0.9 from month 300, run to month
  600. "Back" is the first month after which a good stays within a tenth of its new rest (the mean of months
  541 to 600); the ruler is back within 36 months.
- *A control.* Every row at twice the programme's activity, frozen, as in step 1.

**The cases.**

| case | from | goods | rows (joint) | capped sites |
|---|---|---|---|---|
| wool and mutton, grain and flax | by hand | 4 | 4 (2) | 0 |
| one flock, grain and flax | by hand | 4 | 3 (1) | 0 |
| copper and SO2, then acid | s1-all, 1900 | 75 | 80 (15) | 6 |
| the refinery's crude split and the coke ovens | s1-all, 1900 | 31 | 33 (6) | 6 |
| the whole sheep (without the rows that split an animal) | s2, 1900 | 37 | 41 (6) | 0 |
| a full deposit: tin, copper, zinc and lithium, 1750's four binding sites | the history menu, 1750 | 119 | 153 (19) | 16 |
| s1-all whole | 1900 | 1191 | 3295 (593) | 388 |
| s2 whole, no needs | 1900 | 1191 | 3295 (593) | 388 |

The real cases are cut by a rule stated before any run (`bench_cases::cut`): the seed rows, the two or
three cheapest makers of each good a few steps up, and whatever else they take bought from the rest of the
menu at its whole-cost price. With no needs, s2's programme is s1-all's to the row: what s2 adds is farms
and animals, which only the needs ask for. The door abroad stays as rows; the programme takes none of its
hours from abroad, and no run takes more than nought per cent in its last year.

**At 300 months (25 years).** The bar is step 1's: steady and prices within 1 per cent, books, unwanted
goods at their floor. Error is the weighted price error at month 300 against the programme's duals (raw;
grossed up as well on the hand cases). "Best" and "worst" are over the two arms and two flow readings.

| case | capacity | demand | bar met | error, best to worst | hours / programme's | shock, goods back within 36 months |
|---|---|---|---|---|---|---|
| hand cases | frozen | fixed | 8 of 8 runs, steady from 26 to 212 months | 0.058 (grossed 4e-11 to 7e-11) | 1.000 | all, no swing |
| hand cases | following | fixed | none: prices within 1 per cent from month 14 to 18, steady only from 262 | 0.171 (grossed 6e-3) | 0.994 | all, 8 per cent swing |
| hand cases | frozen | need | none: never steady, prices still moving 12 per cent a month | 0.065 to 0.096 | 0.93 to 0.97 | all but one, 10 to 16 per cent |
| hand cases | following | need | none | 0.078 to 0.200 | 0.89 to 0.93 | mostly; arm B offered takes 157 to 169 months |
| copper and acid | frozen | fixed | none | 0.227 to 0.604 | 1.06 to 1.34 | 1 or 2 of 6 |
| copper and acid | following | fixed | none | 0.343 to 0.759 | 1.02 to 1.27 | 0 to 4 of 6 |
| copper and acid | twice | fixed | none | 0.156 to 16.0 | 0.59 to 1.00 | 2 to 4 of 6 |
| refinery and coke | frozen | fixed | none | 0.104 to 0.120 | 1.00 to 1.17 | 0 or 1 of 4 |
| refinery and coke | following | fixed | none | 0.235 to 0.410 | 0.99 to 1.02 | 1 or 2 of 4 |
| refinery and coke | twice | fixed | none | 0.090 to 0.213 | 0.99 to 1.08 | 1 to 4 of 4 |
| whole sheep | frozen | fixed | none | 39.0 (at the ceiling) | 0.80 to 0.90 | 1 to 4 of 6 |
| whole sheep | frozen | need | none | 0.406 to 0.546 | 0.83 to 0.93 | 0 to 4 of 6 |
| whole sheep | following | fixed | none | 39.0 | 0.30 to 0.46 | 4 or 5 of 6 |
| whole sheep | following | need | none | 3.4 to 3.5 | 0.31 to 0.45 | 1 to 4 of 6 |
| whole sheep | twice | fixed / need | none, but within 6 per cent | 0.032 to 0.055 | 0.98 to 1.00 | 5 or 6 of 6 (fixed); 0 to 6 (need) |
| full deposit | frozen | fixed | none | 0.230 to 26.7 | 1.10 to 1.31 | 0 to 3 of 11 |
| full deposit | following | fixed | none | 1.97 to 33.6 | 0.11 to 1.19 | 3 to 8 of 11 |
| full deposit | twice | fixed | none | 0.214 to 0.332 | 0.99 to 1.02 | 0 to 8 of 11 |
| s1-all and s2 | frozen | fixed | none | 39.6 to 40.1 | 0.74 to 1.41 | 14 to 48 of 94 |
| s1-all and s2 | following | fixed | none | 39.4 to 40.1 | 0.01 to 0.80 | 12 to 82 of 94 |

The books close in every month of every run to 1e-12 of the good's make and stock (1.5e-13 in hours on the
hand cases; 63 units at most on the whole menus, whose largest stocks run to 1e14).

**What it found.**

- *On the hand cases the rule still does what step 1 found.* Frozen with fixed demand, every arm meets
  the bar and a shock of a tenth is back at once. Under following use the prices come within 1 per cent of
  the programme's grossed-up duals by month 18, but the yearly review moves capacity in steps, so the
  quantities hold only from month 262 and a price still moves up to 3.5 per cent in a month. Demand by need
  never settles: the households' asks answer the prices month by month, a price still moves by the rule's
  largest step (12 per cent) in the last four years, and the error stays at 0.06 to 0.10 with hours 3 to 11
  per cent under the programme at the households' last asks.
- *No real case meets the bar, under any arm, reading or capacity.* The best real run is the refinery,
  frozen, arm A with the flow read as offered, at an error of 0.104; under the control at twice the
  programme the whole sheep comes within 0.032 to 0.055 and the refinery within 0.090. A dozen goods on
  each case still move 10 to 12 per cent a month in their last four years (the rule's largest step), as a
  two-month chatter: sulphur and H2S on copper, and kerogen, crude oil and the light ends on the
  refinery, swap between a month of glut and a month of want.
- *A good whose row takes no hours cannot carry a price.* Matter's farmland and the air are rows with no
  hours, so their whole cost is nought, and the copied rule's floor and ceiling (0.05 and 40 times the
  base) hold their price within a few hundredths of nothing. On the whole sheep with fixed demand the
  farmland is short (asked four times what is on the shelf) while its price sits at its ceiling of
  4e-11 hours; wheat, flax and hay above it run at under half the programme's activity with spare capacity
  and every other input on the shelf, and their prices, and wool's, go to their ceilings. Under need the
  households turn from grain and flax to wool and meat and the error is 0.4 to 0.5; at twice the programme
  there is land enough and the sheep comes within 3 per cent.
- *Capacity following use can close a case down.* On the whole sheep and the full deposit the review
  shrinks rows whose return is under the hurdle while their goods are at their floor, and once a row is
  small the market has no way to grow it faster than a share of what stands: the deposit's arm B, flow
  offered, ends at a ninth of the programme's hours with prices at their ceilings, and the whole menus end
  at one to eighty per cent.
- *The whole menus are far from the programme.* Frozen, at the capacities the bar's rule gives, the final
  goods (copper, iron, lead, zinc, tin) sit at 8 to 49 times the programme's duals, 25 to 43 goods of 1191
  at their ceilings and a quarter to a half of them still moving. Carbon is the plainest want: the coke ovens
  run at a twelfth of the programme's activity with coal and heat on the shelf and capacity to spare, so
  iron, which needs carbon, sits at 42 times its dual.
- *Arm B does not save the real cases.* Interface 2's rules gave the programme's answer on every hand
  case in step 1; on the real cases neither arm is the better: arm B is worse as often as better (on the full deposit,
  read as offered, it is the worst run of all). Its whole-revenue valuation needs prices that are already right to pick the
  right row, and here the prices are not.

The textbook rule the route proposes is not on main, so it is not compared.

**Pictures.** `matter-probe-2-{case}.png` draws each real case's best and worst runs, frozen above and
following use below; `matter-probe-2-sheep-real-need.png` draws the sheep with fixed demand beside demand by
need; `matter-probe-2-{case}-shock.png` draws a shock path with the 36-month mark and the band of a tenth.
The best to look at first is `matter-probe-2-fuels.png`: arm A holds the light ends at their floors and
the dearest goods near their duals, while arm B lets the light ends slide for 25 years.

**What it leaves.** The farmland and the air need a price that is not tied to hours (a rent the copied
rule cannot show; interface 2's bid rent is for sites, not for a row with no hours). The chatter of a
month of glut and a month of want is the rule's own and is not mended here. The cut cases take the
rest of the menu at its whole-cost price, so their upstream is never short; on the whole menus it is.

## The verdict, 14 December

The order of work read the two steps and decided: go on to interface 2, with one mend first. Under demand by
need, on both hand cases, arm B with the flow read as offered was the odd one out. With capacity frozen its
prices never held line 2, the only run of the four that did not; with capacity following use a shock of a tenth
took 157 to 169 months to come back, where the other three came back in 13 (the ruler is 36). A guess at the
cause was to be tested, not trusted: that refused goods, counted as arriving, make the imbalance overshoot
whenever the merchants' brake bites on alternate months. The bench now keeps, for every month, what its price
rule read (each good's smoothed sales, gap and imbalance, each works' use at its margin), and two commands print
it:

```
cargo run --profile work -p isostate-matter --example probe -- trace --case wool-need --shock 1.1 --from 290 --to 340
cargo run --profile work -p isostate-matter --example probe -- need --out DIR
```

`need` reads every number below in under a second, under the core's rule and under two diagnostics that are not
cures: the flow term's asked and arriving smoothed as sales are (0.8 old, 0.2 new), and the merchants' markup on
the stock's gap cut from 0.5 to 0.15. Both sit in `Settings`, at the core's values in every other run; every run
of steps 1 and 2 prints as before.

**The guess is wrong: nothing is refused.** In all twelve runs of arm B read as offered under need (two cases,
frozen and following use, unshocked and shocked each way), the merchants refuse wool only in months 2 to 16 or 2
to 18, and never anything else. From then on what the offered reading counts as arriving is what entered the
stock, as it would be read today. What the two readings decide is the opening. Read today, wool's surplus never
shows and its price stays near 21 hours (its base is 25), with every unit thrown away and the households asking
for none. Read as offered, its price falls to between 3 and 5 hours by month 20, where the households buy all of
it. Under need wool is not an unwanted co-product: it is wanted, at a price. Arm B read as offered is the only
run of the four that credits the flock with it. By joint value (a fifth of a unit of wool and a unit of mutton,
step 1's measure for a co-product) its flock is 2.4 per cent off the reference on the one flock, against 14 per
cent under arm A, which charges the whole flock to mutton, and 80 per cent under arm B read today.

**The 157 and 169 months are a sawtooth, not a slow return.** With capacity following use, the yearly review
lets a flock wear 4 per cent a year for five or six years and then grows it in one step of about a quarter (23
to 25 per cent; 32 to 35 in arm B read as offered when shocked up), and mutton's price follows: after month 360
it runs between 4.76 and 5.61 hours under arm B read as offered and between 5.02 and 5.64 under arm A. The
ruler's rest is the mean of months 541 to 600, and sixty months is less than one of arm B's 72-month teeth, so
its rest sits 1.4 per cent under the mean of months 361 to 600. Five months at one tooth's peak (464 to 468,
11.2 per cent above that rest) set "back" at 169; on the one flock a single month (456, 10.0 per cent above)
sets 157. Read against the mean of months 361 to 600, the same runs are back at once or in 15 months, but for
one run (month 469); read by their yearly means, three are back at once and one in 20 months. The same runs
without a shock never leave the band. And the ruler fails single goods in every arm: flax, a single good, is
back in 274 months or never under arm A. `matter-probe-need-sawtooth.png` (written by `need` into its `--out`
folder) draws it.

**Frozen, "prices never" is a reference on a knife edge.** Line 2 reads a run under need against the programme
at the households' last asks. When the households buy wool to the last unit, that programme sits on a vertex: on
the two flocks they ask 1.1 per cent more wool than is made under arm B read as offered, so the programme runs
the wool sheep as well and prices wool at 2.63, where the market holds 4.86, while the grossed-up duals do not
exist (the run's wool sheep was sized at nought). Under arm A they ask 0.35 per cent less, wool's dual is nought
and line 2 holds from month 4. A diagnostic flips it: with the flow term smoothed, arm A asks 0.17 per cent more
and fails line 2 too. On the one flock the households ask 0.5 per cent less wool than is made, so the reference
prices wool at nought and charges the whole sheep to mutton, 5.43 grossed up, where the market, crediting wool
at 3.30, holds mutton at 4.90 (-9.8 per cent).

**The chatter is the markup's, here and on copper.** Every run by need, in either arm, moves a price by the
rule's largest step, 12 per cent, a month of glut and a month of want in turn. The merchants put half the
stock's gap on the price within the month, and the other side answers within the month: the households' logit
(wool's ask swings between 0.31 and 0.89 units, month by month) or a works whose margin is a thin slice of its
inputs (copper's sulphur works take a thousandth of an hour a unit, and their use swings between 0.07 and 0.93).
With the markup at 0.15 the chatter stops (the largest move on the frozen hand cases falls from 12 per cent to
nought, but for arm B read today, whose thrown wool still moves 5 per cent), but the review then grows in steps
of up to 46 per cent and the shocks read no better on the whole. Smoothing the flow term changes nothing.
`matter-probe-need-chatter.png` draws both.

**Copper at twice the programme.** Of the 21 goods arm B read as offered moves more than 1 per cent a month, 11
swap glut and want every month with nothing refused, 3 (methane, ethane, propane) are thrown away whole and fall
to nought as they should (the programme prices them at nought), 6 that nothing makes drift down 3 per cent a
month (chalcopyrite, blister copper, carbon, hematite, goethite and SiO2, each at nought in the programme), and
one, heat at 1200 C, moves without that rhythm. Arm A's 5 are the same chatter on the native-copper chain. Arm A
has fewer only because its sulphur chain is shut: the gas plant is valued on its methane alone, stops, and the
Claus process, the burning of sulphur and the contact process stand idle with their prices at the ceiling, where
nothing moves.

**So there is no cure in the flow term, and none is needed there.** Step 1's result stands: the one flock's wool
and the refinery's diesel and heavy oil reach nought in months 227 and 192 under arm B read as offered, and not
read today (a test now holds it). The offered reading goes on into interface 2 as it is. What failed lies
elsewhere, each part of it for the order of work: the ruler reads a sawtooth's peak against a window shorter
than one tooth (a rest over whole cycles, or yearly means, would read it); the review grows in lumps; the markup
chatters against anything elastic; and a co-product the households buy to the last unit is better judged by
joint value, as step 1 judges one at nought, than by a reference that must choose a vertex.
