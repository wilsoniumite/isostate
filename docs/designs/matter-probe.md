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

*Left for step 2 of the probe, which takes the rule to matter's real rows and whole menus.*
