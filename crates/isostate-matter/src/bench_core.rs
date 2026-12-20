//! The probe of joint products: the core's own monthly rule of stock and price, copied line by line
//! from `isostate-core` into matter's bench, and run on four cases small enough to know the answer
//! (`bench_cases.rs`; docs/designs/matter-probe.md at v0.6.0).
//!
//! The question it answers is the route's second: can a monthly market of the core's kind price
//! joint products? Every ore gives several goods, so if matter is to become the core, the core's
//! market must find the prices of co-products. The rule here is the core's, for one town, with no
//! trade between towns and no carriage.
//!
//! # The bar, written before the probe runs
//!
//! This head was committed on its own, before the rule below it existed and before any run, so
//! that git log shows the bar ahead of the first result. Each line is read within 300 rounds of a
//! month each: 300 months, which is 25 years. Every result is given with "25 years" beside it.
//!
//! 1. **Steady.** No price moves more than 1 per cent a round over the last 50 rounds.
//! 2. **The programme's prices.** The weighted price error against the programme's duals is under
//!    0.1, weighed as the old bench weighs it (`bench_market.rs`, `dem_value` and the error loop at
//!    its end): each good with a final demand at its value at the programme's prices, goods the
//!    programme prices above nought only. And each co-product the programme prices above nought is
//!    within 10 per cent of its dual.
//! 3. **The books.** Made = sold + thrown away + change in stock, for every good in every month, to
//!    1e-9. (Sold counts what the works took as inputs as well as what final buyers took; a good
//!    that is lost a month would be booked by name beside what is thrown away. No good in these
//!    cases is lost.)
//! 4. **The unwanted co-product.** A co-product the programme prices at nought sits at its floor:
//!    thrown away under arm B, stocked under arm A.
//!
//! A line is met when it holds in every one of the last 50 rounds (rounds 251 to 300). The probe
//! prints, for each line, the first month from which it holds to the end, or "never in 300 months
//! (25 years)". Whether any arm meets the bar is reported, never required: an honest "does not
//! settle" is a finding.
//!
//! ## Decided before the run, with reasons
//!
//! **Each arm's reading of the bar.** Both arms are read against the same prices, the programme's
//! duals grossed up by the core's wedge (below), because the question is whether each finds the
//! programme's answer; arm A's not crediting a co-product is what the probe measures, so its
//! target is not bent to suit it.
//! - *Arm A* (today's rule). Line 1 as written; a price at its floor of 0.05 of base does not move.
//!   Line 2 on the same goods as arm B. Line 3 with nothing thrown away, since arm A throws nothing
//!   away: what nobody buys stays in the merchants' stock. Line 4: the unwanted co-product's price
//!   is within 1 per cent of its floor, 0.05 of its base, in each of the last 50 rounds, and at
//!   least nine tenths of what is made of it beyond use over those rounds goes into the stock.
//! - *Arm B* (interface 2's rules). Line 1 as written, with a price under a thousandth of its base
//!   counted as nought, its moves not counted (below). Line 2 the same. Line 3 with what the
//!   merchants refused thrown away at the works. Line 4: the unwanted co-product's price counts as
//!   nought in each of the last 50 rounds, and at least nine tenths of what is made of it beyond use
//!   over those rounds is thrown away.
//!
//! **How a co-product at nought is judged.** By quantities, hours and joint value, never by a
//! relative error at nought. The programme disposes freely, so an unwanted co-product's dual is
//! nought, and a relative error against nought means nothing. Worse, a tiny change in demand can
//! flip the programme's split between two joint rows while the joint value of each row holds. So
//! for every case the probe prints what is thrown away or stocked against the programme's surplus,
//! each row's activity and the whole hours against the programme's, and each joint row's joint
//! value (its outputs at the market's prices) against its cost and against the programme's.
//!
//! **A price heading for a floor of nought.** Under arm B a multiplicative step can fall about 11
//! per cent a month for ever and never arrive, so line 1 would fail it by construction. A price
//! under a thousandth of its base counts as nought: from base it gets there in 58 months at the
//! speed limit (ln 1000 / 0.12), well inside 300, and a thousandth is below anything the other lines
//! can read. Line 1 skips a month whose price stood under that mark at both ends.
//!
//! **The core's own wedge.** The bar is read against the programme's duals grossed up by the
//! wedge the core holds on purpose, worked out from the capacity rule before the run; the raw error
//! is printed beside it in every case. The wedge is the margin the works' sigmoid holds at the use
//! the programme's answer would give it. A works runs at half its capacity at a margin of 0.03 of
//! its price and needs about 0.2 to run near full, so the margin it holds at use u is
//! m*(u) = 0.03 + 0.04 ln(u / (1 - u)): 0.03 at a half, below nought under a use of about a third,
//! and unbounded at a use of one. For each row the programme runs and that is not held at its
//! site's cap, with u its programme activity over its capacity, the grossed-up prices solve
//! (1 - m*(u)) x (the row's outputs at those prices) = its hours + its inputs at those prices;
//! a good the programme prices at nought stays at nought; a row at its site's cap takes the rent and
//! sets no price. Where a row the programme runs would need a use of one or more, the grossed-up
//! prices do not exist and that run is read raw.
//! - The merchants' spread of 0.06 is not in the wedge. The core's use margin (econ.rs, `firm_demand`)
//!   is the price less the inputs and the wages, without the spread; the spread comes off the
//!   works' revenue in the books (econ.rs, `rev`) and so reaches only the yearly review's return,
//!   which is off in this step. With the review on (step 2) the spread joins the wedge through the
//!   return a works must earn to grow.
//! - Worked by hand before the run, under the stated capacity rule (use 0.65, below): copper 13.38,
//!   sulphur 2.99, acid 5.28 (the duals 14, 3, 5); wool 4.80, mutton 4.28 (the duals 2.63 and 4.47:
//!   the split of a pair of joint rows is ill-conditioned, while the wool sheep's joint value,
//!   0.2 wool + 1 mutton, moves only from 5.00 to 5.24); crude 1.058, petrol 3.663 (1 and 3.333);
//!   lead 9.79 (10); the one-sheep control's mutton 5.29 (5). At twice the programme's activity
//!   every row that sets a price runs at a half, m* is 0.03, and every price is grossed up by 1/0.97.
//!
//! **The speed limit.** A price and its anchor move at most 0.12 in logs a month (`MAX_STEP`).
//! Halving a price takes at least six months, and falling from base to a floor of 0.05 at least 25.
//! No line can be met sooner than that allows.
//!
//! **Capacity.** It is set by a rule stated from the case, never from the programme's activity,
//! and frozen: each row can meet the whole demand for its main good at a use of 0.65, within its
//! site's cap. The whole demand of a good is its final demand plus what each row that takes it would
//! take at the scale that meets its own main good's whole demand. The 0.65 is the core's: the use
//! above which its yearly review grows a works (firms.rs, `review_these`), so it is the smallest
//! works that review would leave standing to meet that demand. Read at full use, the brief's words
//! put every row that is a final good's only maker (the acid works, the refinery) at a use of one in
//! the programme's answer, which the core's sigmoid reaches only as the margin goes to infinity: that
//! good's price would climb to its ceiling whatever the joint product does, and the probe would test
//! the capacity rule, not the price rule. Two labelled controls run beside it:
//! - *the brief's words at full use* (each row can meet the whole demand for its main good at a use
//!   of one, within its site's cap), to show what that reading does;
//! - *twice the programme's activity*, within each site's cap. This control hands the rule the
//!   programme's answer as its scale.
//!
//! **Main goods.** Each row has one named good, the one the core would name its method for: the
//! sulphide smelter copper; the wool sheep wool and the meat sheep mutton; the one sheep of the wool
//! and mutton control mutton (kept alone on an island, a flock is kept for its meat, and arm A then
//! has a co-product to stock); the refinery petrol; every other row its only output.
//!
//! **Arm A, today's rule with outputs added as the core would read them.** A run is valued on its
//! named output alone, and no co-product is credited to the works: merchants stock the co-products
//! and sell them at their own prices, but the works' margin reads the named output alone, since
//! today's core has one output to a method. The merchants' brake falls on the named output, and
//! every floor is 0.05 of base. A deposit that its works would overrun is shared in proportion to
//! their capacity, as fixed rooms, at no rent: today's core shares a full site by rules of room,
//! not by rent.
//!
//! **Arm B, interface 2's rules** (docs/designs/core-interfaces.md, section 2). A run is valued at
//! its whole revenue, at the prices of what the merchants took. Each co-product's price moves on its
//! own excess demand, with a floor of nought; a good no row makes jointly keeps the floor of 0.05
//! of base. The brake falls on each output, and what the merchants refuse is thrown away at the
//! works, neither stocked nor a cause of short time. A full site goes to the works that bid most (its
//! surplus a unit of site at the month's prices), in that order, with no logit; its rent moves at the
//! core's speed for the land (`land_adjust`, 0.2 a month) toward the surplus a unit of site of the
//! last works served while the works ask for more of the site than it holds, and toward nought
//! otherwise. It is never set against an importer.
//!
//! **The flow term, two readings.** *Today*, what arrives is what entered the merchants' stock:
//! under arm B what was left after the merchants' refusal; under arm A everything made, the named
//! output already cut by the brake. *Offered*, what arrives is what the works made and offered:
//! under arm B everything made, before the refusal; under arm A, where the brake shortens the works
//! rather than refusing goods, everything made plus what the brake held back of the named output
//! (its capacity times its use at the month's margin times one less the take, at the month's fill).
//! The offered reading is a fourth change beside the route's three, and a finding to test, not to
//! assume: read today's way, a refused co-product shows as a shortage, so a deep glut lifts the
//! anchor about 5 per cent a month, and the core's guard on tiny asks (1e-9) does not catch an ask
//! of a few millionths.
//!
//! # The bar's new lines for step 2, written before any run that uses them
//!
//! Step 2 takes the rule to matter's own joint rows (four cases cut from the real menus, in
//! `bench_cases.rs`) and to two whole menus (s1-all and s2, in `examples/probe.rs`), with the yearly
//! review switched on and with demand by need. These lines were committed on their own, before the
//! code that runs them and before any run, so that git log shows them first. Step 1's four lines and
//! its decisions above stand as they are, for every run: each arm's reading of the bar, the wedge, the
//! speed limit, and a co-product at nought judged by quantities, hours and joint value. Every run is
//! still one town, with no trade and no carriage, and 300 rounds are 300 months, 25 years.
//!
//! **Each run names its capacity rule and its demand.**
//! - *Frozen*: step 1's stated rule (each row can meet the whole demand for its main good at a use of
//!   0.65, within its site's cap), held for the whole run.
//! - *Following use*: the same capacities at the start, then the yearly review below, each twelfth
//!   month.
//! - *The control at twice the programme's activity*, labelled as such wherever it is run. A rule handed
//!   the programme's own activity as its scale finds the programme's answer by construction, so it is
//!   never run alone.
//! - Demand is *fixed* (a stated quantity a month of each final good) or *by need* (the households
//!   below, choosing at the month's prices).
//!
//! **The whole demand on a real menu.** Step 1's whole demand adds, for each good, what every row that
//! takes it would take at the scale meeting its own main good's whole demand. With a few rows that is
//! plain. On a real menu, where a good has many makers (a hay field at six yields and three methods),
//! it would count each input once for every way of making the good that takes it, and the capacities
//! would stand for menus nobody would build. So on the real cases and the whole menus each way of
//! making a good is counted once, in two parts (`whole_demand_once`). First the whole demand is carried
//! upstream through one maker of each good, the one the cost recursion chooses at the step (each row's
//! whole cost charged to each output, rents at nought), to a fixed point. Then each good that leaves at
//! nought and that some row asks for is filled, once, with the most any row would take of it at the
//! scale meeting that row's own named good's whole demand, pass by pass, so that a way of making off the
//! chosen chain has an upstream too. It is read from the menu, never from the programme, and it gives
//! the same capacities as step 1's on every hand case (a test holds this). Every row is still sized to
//! meet its own main good's whole demand at a use of 0.65.
//! - *Changed twice before the reported runs.* As first committed, this line carried the whole demand
//!   through the chosen makers alone. A first run of the real cases showed what that does: a row off the
//!   chosen chain is sized at nought, and stays at nought under the review, whose growth is a share of
//!   what stands (the copper converter that keeps its SO2, chalcopyrite's mine below it). It was then
//!   changed to count, for each named good, the most demanding of its makers, summed over the goods; on
//!   the whole menus that ran away (its fixed point did not close in 2,000 sweeps, the capacities reached
//!   10^130), since the most demanding way of making a good can take more of what feeds it than it gives
//!   back round a loop. The rule above keeps the chosen chain's fixed point and fills only what it leaves
//!   at nought, once, so it cannot run away. No run made under the two first rules is reported.
//! - *The real cases' named goods.* Each row of a real case is named for matter's own main good (the
//!   menu's `Row::main`), except two, each for a stated reason. The whole sheep is named for its wool, as
//!   matter names it; step 1's one flock was named for its mutton, and that stays for the hand cases, but
//!   on matter's numbers of 1900 a unit of food from meat costs about ten times one from grain at the
//!   opening prices, the households ask almost no meat there, and a sheep sized to its meat would be
//!   sized at nought. The refinery is named for its lamp oil (C12H26), not for matter's petroleum coke
//!   (carbon), whose whole demand is the coke ovens' and would size the refinery for all the island's
//!   coke, nor for step 1's petrol, which on the case's demands is the smaller trade: about 1900 a
//!   refinery was run for its lamp oil (memory, not a source; it chooses a name, sets no number).
//! - *A joint row named for a good nobody wants* (changed before the reported runs, on the same first
//!   run): a row with several outputs whose named good has no whole demand is named instead for the
//!   output it would have to make least of to meet that output's whole demand, where one has any
//!   (`named_for_demand`). The first run showed why: matter names the evaporation of lithium brine for
//!   its lithium chloride, which nothing in the sheep's case asks for, so it was sized at nought, and
//!   with it the potash that the wheat needs; the wheat stopped, and every price rose to its ceiling.
//!   The least, not the most: named for the most it must make, a dairy cow (matter's, named for its
//!   milk) was named for its manure's nitrogen and sized to give the wheat all its nitrogen, and the
//!   whole demand ran away through the cow's hay (a second trial run, also before any reported run).
//!   Under arm A the new name is also the good the row is valued on.
//!
//! **The yearly review, switched on** (firms.rs `review_these`, :501-575, each constant at its line
//! below). Each twelfth month: wear of 0.04; a loss year at a return under nought with a use under
//! 0.15, closing after three; a use under 0.25 shrinks a works by 0.15; a return above 0.12 with a
//! use above 0.65 grows it by K x min(0.5, 0.2 x return / 0.12). The use is the core's smoothed use
//! (0.9 old, 0.1 new, of the use times the fill). Left out, each said so on the page: entry
//! (`spawn_sister`, firms.rs :592), sister works, the town's room (gone from the core on
//! 19 December 2026) and the lease (`cell_fits`, `max_K`), finance (`back_firm`, :324), the tasks' machines
//! (`machines_a_unit`, :580), and trade between towns. Growth arrives at once, with no plant to order.
//! - *The return* is the year's profit over the plant of the works' capacity, as the core reads it:
//!   revenue less the spread, the inputs, the rent and the wages of its labour, its plant's own hours
//!   not taken off (the core takes no charge for its plant from the profit; its plant wears instead).
//! - *The plant.* A row of matter's states its plant as hours a unit (`Row::plant`, a charge of hours,
//!   rules.rs). That charge is read as the plant's yearly cost at r + wear = 0.06 + 0.04 = 0.10 (r the
//!   one rate, the core's `rail_hurdle`, params.rs :869; wear the core's 0.04), so a unit of capacity
//!   a month carries plant worth 12 x plant / 0.10 = 120 x plant hours. The hurdle the review reads is
//!   the core's 0.12, not r: both are reported. A row with no plant hours (the hand cases, nature's rows
//!   and the stand-ins for the rest of the menu) keeps step 1's stand-in, a year of its row's hours,
//!   with every hour then counted as labour: estimated, because such a row states no plant of its own.
//!
//! **Demand by need**, a small copy of the core's households (econ.rs, below, each line cited).
//! - A logit within each need over the goods that serve it (`service_mix_widths`): each good's price a
//!   unit of service, the shares exp(-(that / the least - 1) / width); and the linear expenditure
//!   system across needs (`les`): each need's subsistence a head, and the marginal shares of the budget
//!   above it; the goods asked are each need's units over each good's units of service a unit
//!   (`goods_from_services`). Engel's lean with income is left out.
//! - Food is served by meat (the probe's mutton) and grain, clothing by wool and flax. The two needs'
//!   subsistence, marginal shares and widths are the game's calibration, read from `data/content.toml`
//!   at run time, the game's own stage (6), each change laid over the one before: food 1.0 and
//!   clothing 0.03 a head a month, weights 0.25 and 0.17, widths 2.0 and 0.25 as the file now stands (the game itself spends them by the one rule for every need, docs/rules/wants.md, not by this system).
//!   The other needs are outside the case: their subsistence is left out and their marginal shares go
//!   to them, spent outside the case. So the budget a head is what is left after the other needs'
//!   subsistence.
//! - *The game's units of service brought to matter's.* The game's unit of food is a unit of grain
//!   (`grain = { food = 1.0 }`), which weighs 0.0181 t (`unit_t`, content.toml), and a kilogram of
//!   wheat is 3.4 Mcal (living.rs, `write_food`): a unit of food is 61.5 Mcal. Meat is 2.5 Mcal a kg
//!   (`write_food`). So grain serves 1 / 18.1 = 0.0552 food a kg and meat 2.5 / 61.5 = 0.0406. The
//!   game's unit of clothing is what 1 / 0.35 units of wool serve (`wool = { clothing = 0.35 }`), and a
//!   unit of wool weighs 0.0109 t: a unit of clothing is 31.1 kg of wool, so wool serves 0.0321 a kg.
//!   Flax's against wool's is matter's own (`write_cloth`): warmth a kg 0.4 / 0.18 against 1.0 / 0.30,
//!   two thirds, so flax serves 0.0214 a kg. The reason: the game's calibration is in its own units,
//!   and its own units weigh, so a weight and matter's energy and warmth a kg carry them over with no
//!   number from outside.
//! - *The hand cases' units* are units of service, one for one: a unit of mutton or of grain serves a
//!   unit of food, a unit of wool a unit of clothing, a unit of flax two thirds of one (matter's ratio,
//!   above). Estimated, because the hand cases' goods have no weight; it keeps the game's subsistence
//!   and shares at the scale they were written for.
//! - *Heads and the budget.* The real sheep's island has the bench's 135,000 people (`bench::PEOPLE`);
//!   the hand cases have 20 heads, so that food's subsistence asks 20 units, the size of step 1's fixed
//!   mutton. In both a head's budget is twice the subsistence bundle at the case's opening (whole-cost)
//!   prices: estimated, because neither has a budget stated in its own hours. The hand cases' hours are
//!   stand-ins, and matter's hours are a mechanised works' of about 1900 at every date (its rules'
//!   opening comment), far fewer a good than history's, so a budget in history's hours (matter's month of
//!   208 hours times the workers a head) would buy each need many times over and leave the households
//!   nowhere near the subsistence the game's are near. Twice leaves about half the budget above
//!   subsistence. (Written first as 83 hours a month a head, a worker's month times two workers in five,
//!   and changed before any run when the opening prices showed a bundle of 1.3 hours: 83 would have
//!   asked about 690 kg of grain a head a month.) The budget is never read from the programme.
//! - *Fixed demand beside it.* Where a case is run both ways, its fixed demand is what the households
//!   ask at the opening (whole-cost) prices, so the two runs start from the same quantities.
//! - Goods that serve no need (copper, acid, the fractions, the coke, the deposits' metals) keep
//!   fixed demand.
//!
//! **What the programme is under demand by need.** With the households choosing there is no fixed
//! demand for the programme to meet. Such a run is set against *the programme at the households' last
//! asks*: the programme solved at the quantities the households asked, the mean of the last 12 months,
//! at the run's prices, labelled as such everywhere. Line 2 reads its duals (grossed up where they
//! exist, at the run's capacities in its last month); the books, quantities and joint value are read
//! as always.
//!
//! **The shock and its ruler** (the route's step 2: a co-product steady within a tenth inside 36 months
//! after a shock of a tenth; a ruler, not a gate).
//! - The shock: the case's demand times 1.1 (up), and in a second run times 0.9 (down), applied from the
//!   rule's own state at the end of month 300 and held for 300 months more (to month 600, 50 years from
//!   the opening). On a hand or real case the demand shocked is the case's main good's final demand (it
//!   is named with the case); on a whole menu it is the metals basket's (every metal's demand at once);
//!   under demand by need it is the heads (every need's demand at once). Never started from the
//!   programme's answer.
//! - "Back" is measured against two references, each labelled: *the rule's new rest*, the mean of each
//!   price over the last 60 months after the shock (months 541 to 600); and *the programme at the
//!   shocked demand*, its duals grossed up where they exist at the run's capacities in month 300 (raw
//!   where they do not), the households' asks of the last 12 months before the shock times the shock's
//!   factor under demand by need.
//! - A good is back from the first month after the shock from which it stays within a tenth of the
//!   reference in every month to month 600; the ruler is met for a good when that month is no later
//!   than 36 months after the shock (month 336). Its swing is the largest move of its price after the
//!   shock against its price in month 300, |p / p(300) - 1|.
//! - The ruler reads each co-product the programme prices above nought (at the shocked demand); each
//!   single good is reported beside it, with the same measures, so the two can be compared. A
//!   co-product at nought is read as step 1 decided: what is thrown away or stocked, the hours, and
//!   the joint value, before the shock and after.
//! - A shock started at the programme's own solution, a measure of stability, is not run in this step.
//!
//! **The whole menus.** Built as the bench builds them (`bench::build`, then `bench::demand` with no
//! needs basket for s2, the rows near their wall left out, `bench::lift_caps`, `bench::add_abroad`,
//! `sites_lp::menu_problem`), with the bench's door abroad kept as rows of the menu at 100 times the
//! island's price: it is sized and run by the rule like any row, and its share of the hours is reported.
//! Under arm B a full site's rent is set only by the bids of the works on it, never against the door
//! abroad. A row whose main good the programme does not keep is named for its output of most worth at
//! the recursion's prices. Every line of the bar reads a whole menu as it reads a case.
//!
//! # The verdict of 14 December, read on the bench
//!
//! Nothing in the bar above changed. Each month's record now keeps what the price rule read (each good's
//! smoothed sales, gap and imbalance, each works' use at its margin), so that a run can be traced month by
//! month (`probe -- trace`, `probe -- need`). Two diagnostics sit in `Settings`, each at the core's value
//! unless a run names it: the flow term's asked and arriving smoothed (`flow_new`), and the merchants' markup
//! on the gap (`markup`). They are there to find a cause, never as a cure; what they found is on the page,
//! "The verdict, 14 December".
//!
//! # The rule as copied
//!
//! One town, one month a round, the wage the unit of account (one an hour, as the programme's duals
//! are in hours). The core's labour market is left out: the wage stays at one and every works hires
//! what it asks for. There is no trade between towns and no carriage, so a works' gate price is the
//! town's price and an input costs the town's price. Line numbers are `isostate-core`'s, `src/`, on
//! main at f1c0b83f. The order of a month, from `econ::step_month` (econ.rs :423):
//!
//! 1. Prices are fixed for the month; works hire on them.
//! 2. The merchants' take of each works' make is read from last month's stock and smoothed sales
//!    (`prices::merchants_take`, prices.rs :371-377; `take_from` :394-399, a stock under a crumb of
//!    0.01 of a month's make is no glut, `CRUMB` :381, the game's setting at :122; `take_at`
//!    :350-357, all taken up to 4 months of sales, nothing from 8, the floor `GLUT_FLOOR` nought,
//!    :117, the months at :97).
//! 3. Each works' use follows its margin through a sigmoid, times the take (econ.rs :697-705):
//!    u = sigmoid((m / pout - 0.03) / 0.04), m = pout - inputs - hours x wage (`util_target_margin`
//!    and `util_band`, params.rs :836-837; `sigmoid` clamps at 50, econ.rs :53-55). Hands move 0.35 of
//!    the way a month toward capacity x use x hours x last month's fill (`labor_adjust_firm`,
//!    params.rs :811).
//! 4. A full site is shared (arm A by rooms, arm B by bid, as above), which sets each works'
//!    capacity for the month. (In the core this comes before the month, in the room each works
//!    holds; it is read here before the hands are hired so that no hand is hired for ground a works
//!    does not hold.)
//! 5. The month's desired make is the hands over the hours a unit and last month's fill (never under
//!    0.05), within capacity (econ.rs :916-921).
//! 6. Every buyer asks: the final demand and the works' inputs. Each good's fill is its stock at the
//!    month's start over what was asked, at most one (econ.rs :1033-1039): what is made this month
//!    sells next month.
//! 7. Each works makes its desired make times the least fill of its inputs (econ.rs :1117-1118).
//!    Last month's fill is smoothed 0.7 old and 0.3 new, the use 0.9 and 0.1 (:1140-1141). The hands
//!    kept are those hired, cut by the fill against last month's, and never more than one and a half
//!    times what the make needs (:1137-1138, kept at :1704).
//! 8. Money: revenue less the spread, q (pout - 0.06 p) (`merchant_spread`, params.rs :829;
//!    econ.rs :1164-1165), less the inputs, the wages and (arm B) the rent.
//! 9. Stocks: what was sold goes out, what spoils is lost, what was made comes in, never under
//!    nought (econ.rs :1362-1375). No good in these cases spoils.
//! 10. Prices (econ.rs :1535-1567). Sales are smoothed 0.8 old and 0.2 new (:1540-1542). The gap is
//!     the stock against two months of sales as a share of the larger (`tree::price_gap`, tree.rs
//!     :858-876; `price_target_months`, params.rs :812); a good that does not keep would read asked
//!     against made, and none here is such. The imbalance is (asked - arriving) / (asked + arriving),
//!     nought where the two together are under 1e-9 (:1547-1550). The anchor moves by
//!     exp(0.03 gap + 0.08 imbalance), at most 0.12 in logs, within the floor and ceiling; the price
//!     heads for anchor x exp(0.5 gap), at most 0.12 in logs a month, within the same (`prices::mark`,
//!     prices.rs :203-212; `price_speed` and `price_flow`, params.rs :808-809; `MAX_STEP`, prices.rs
//!     :40; the markup 0.5, :97, none on a good that loses more than 0.1 a month, `SPOILS` :221 and
//!     `markup_for` :241-243, the game's `no_spoil_markup` at :122). The floor is 0.05 of base and
//!     the ceiling 40 times base (`price_floor` and `price_ceiling`, params.rs :813-814;
//!     `longrun::floor` and `ceiling`, longrun.rs :155-168). The long-run riding is off: there is no
//!     cost of living here for the bounds to ride on, so they stay at base's multiples.
//! 11. The expected price follows, 0.7 old and 0.3 new (econ.rs :1565; `expect_rate`, params.rs :855).
//!     Nothing here hires on it; it is kept and reported because the core keeps it.
//!
//! **The start**, as the core opens (sim.rs, the opening): every price, anchor and expected price at
//! base, the whole-cost price of the cost recursion (`whole_cost`, below); every stock at two months
//! of sales, its sales at the good's whole demand; every fill at one; each works' hands those its
//! capacity would hire at its use at the opening prices.
//!
//! **The yearly review** (firms.rs `review_these`, :501-575) is written and switched off in this
//! step's runs; step 2 turns it on. Each twelfth month: the return is the year's profit over the
//! capacity's plant; wear takes 0.04 (`depreciation`, params.rs :838); a year with a return below
//! nought and a use under 0.15 is a loss year, and a works closes after three (:523-531) or when its
//! capacity falls under 0.03 of where it began (:529); a use under 0.25 shrinks it by 0.15 (:535-536);
//! a return above 0.12 (`hurdle`, params.rs :833) with a use above 0.65 grows it by
//! K x min(0.5, 0.2 x return / 0.12) (:538-540). The growth arrives at once here, with no plant
//! orders, no year's room and no cash to check. The cases carry no plant, so a unit of capacity's
//! plant is `plant_months` months of the row's hours (12, estimated, because a works' plant in the
//! core is worth about a year of what it makes; step 2 replaces it with matter's own).

use crate::lp::{self, Problem};

// ---- the core's numbers, each at its line (isostate-core/src, main at f1c0b83f)

/// `price_speed`, params.rs :808: the anchor's move a month for a whole gap.
pub const PRICE_SPEED: f64 = 0.03;
/// `price_flow`, params.rs :809: the anchor's move a month for a whole imbalance.
pub const PRICE_FLOW: f64 = 0.08;
/// `labor_adjust_firm`, params.rs :811: the share of the way hands move a month.
pub const LABOR_ADJUST: f64 = 0.35;
/// `price_target_months`, params.rs :812: the merchants' target stock, in months of sales.
pub const TARGET_MONTHS: f64 = 2.0;
/// `price_floor`, params.rs :813, as a share of base.
pub const PRICE_FLOOR: f64 = 0.05;
/// `price_ceiling`, params.rs :814, as a multiple of base.
pub const PRICE_CEILING: f64 = 40.0;
/// `merchant_spread`, params.rs :829.
pub const SPREAD: f64 = 0.06;
/// `hurdle`, params.rs :833: the return above which the review grows a works.
pub const HURDLE: f64 = 0.12;
/// `util_target_margin`, params.rs :836.
pub const TARGET_MARGIN: f64 = 0.03;
/// `util_band`, params.rs :837.
pub const BAND: f64 = 0.04;
/// `depreciation`, params.rs :838: the wear of a year.
pub const WEAR: f64 = 0.04;
/// `land_adjust`, params.rs :853: the share of the way the land's use moves a month, the speed arm
/// B's rent moves at.
pub const LAND_ADJUST: f64 = 0.2;
/// `expect_rate`, params.rs :855.
pub const EXPECT_RATE: f64 = 0.3;
/// `MAX_STEP`, prices.rs :40: the most a price or anchor moves a month, in logs.
pub const MAX_STEP: f64 = 0.12;
/// The merchants' markup, prices.rs :97 (default and game).
pub const MARKUP: f64 = 0.5;
/// `glut_months`, prices.rs :97.
pub const GLUT_MONTHS: f64 = 4.0;
/// `glut_stop_months`, prices.rs :97.
pub const GLUT_STOP_MONTHS: f64 = 8.0;
/// `GLUT_FLOOR`, prices.rs :117.
pub const GLUT_FLOOR: f64 = 0.0;
/// `CRUMB`, prices.rs :381, the game's (`PriceParams::game`, :122).
pub const CRUMB: f64 = 0.01;
/// `SPOILS`, prices.rs :221: a good losing more than this a month carries no markup.
pub const SPOILS: f64 = 0.1;
/// Sales smoothed 0.8 old, 0.2 new: econ.rs :1541.
pub const SALES_NEW: f64 = 0.2;
/// The use above which the review grows a works (firms.rs :538), and the stated capacity rule's use.
pub const GROW_USE: f64 = 0.65;
/// A price under this share of its base counts as nought (the bar, above).
pub const NOUGHT: f64 = 1e-3;

/// `econ::sigmoid`, econ.rs :53-55.
pub fn sigmoid(x: f64) -> f64 {
    1.0 / (1.0 + (-x.clamp(-50.0, 50.0)).exp())
}

/// The margin a works holds at use `u`, the inverse of the use rule: m*(u) = 0.03 + 0.04 ln(u/(1-u)).
pub fn held_margin(u: f64) -> f64 {
    TARGET_MARGIN + BAND * (u / (1.0 - u)).ln()
}

/// `prices::take_at`, prices.rs :350-357.
pub fn take_at(stock: f64, outflow: f64) -> f64 {
    if stock <= 0.0 {
        return 1.0;
    }
    let months = stock / outflow.max(1e-12);
    let width = (GLUT_STOP_MONTHS - GLUT_MONTHS).max(1e-9);
    (1.0 - (months - GLUT_MONTHS) / width).clamp(GLUT_FLOOR, 1.0)
}

/// `prices::take_from`, prices.rs :394-399: a stock under a crumb of the month's make is no glut.
pub fn take_from(stock: f64, outflow: f64, month: f64) -> f64 {
    if stock < CRUMB * month {
        return 1.0;
    }
    take_at(stock, outflow)
}

/// `tree::price_gap` for a good that keeps, tree.rs :868-875.
pub fn price_gap(stock: f64, outflow: f64) -> f64 {
    let target = TARGET_MONTHS * outflow;
    (target - stock) / target.max(stock).max(1e-9)
}

/// `prices::markup_for` under the game's `no_spoil_markup`, prices.rs :241-243.
pub fn markup_for(loss: f64) -> f64 {
    if loss > SPOILS { 0.0 } else { MARKUP }
}

/// `prices::mark`, prices.rs :203-212: the anchor and the price, each moved at most `MAX_STEP`.
pub fn mark(anchor: &mut f64, price: &mut f64, gap: f64, imbalance: f64, lo: f64, hi: f64, loss: f64) {
    mark_with(anchor, price, gap, imbalance, lo, hi, markup_for(loss));
}

/// `mark` with the merchants' markup on the gap given (the core's is `markup_for`; a diagnostic may lower it).
pub fn mark_with(anchor: &mut f64, price: &mut f64, gap: f64, imbalance: f64, lo: f64, hi: f64, markup: f64) {
    let a = (*anchor * (PRICE_SPEED * gap + PRICE_FLOW * imbalance).clamp(-MAX_STEP, MAX_STEP).exp()).clamp(lo, hi);
    *anchor = a;
    let p0 = *price;
    let want = a * (markup * gap).exp();
    let newp = p0 * (want / p0).ln().clamp(-MAX_STEP, MAX_STEP).exp();
    *price = newp.clamp(lo, hi);
}

// ---- the households: demand by need (step 2)

/// One need as the game's content gives it: subsistence a head a month, the marginal share of the
/// budget above subsistence, and the logit's width within the need. The game's calibration.
#[derive(Clone, Debug, PartialEq)]
pub struct Need {
    pub name: String,
    pub sub: f64,
    pub share: f64,
    pub theta: f64,
}

/// The needs named, from the text of the game's `data/content.toml` (read by the caller at run time):
/// `[services]`, then each `[[services.change]]` of a stage no later than `stage`, laid over it in turn,
/// a list it gives replacing the one before (content.rs reads it so). A width the file does not give
/// is the port's one, 0.25 (stage 0 has none). Err names what is missing.
pub fn needs_from_content(text: &str, stage: i64, names: &[&str]) -> Result<Vec<Need>, String> {
    let v: toml::Value = toml::from_str(text).map_err(|e| format!("content.toml: {e}"))?;
    let svc = v.get("services").ok_or("content.toml has no [services]")?;
    let list = |t: &toml::Value, key: &str| -> Option<Vec<toml::Value>> { t.get(key).and_then(|x| x.as_array()).cloned() };
    let num = |x: &toml::Value| x.as_float().or_else(|| x.as_integer().map(|i| i as f64));
    let mut cur_names = list(svc, "names").ok_or("no services.names")?;
    let mut sub = list(svc, "subsistence").ok_or("no services.subsistence")?;
    let mut shares = list(svc, "weights").ok_or("no services.weights")?;
    let mut theta = list(svc, "theta");
    if let Some(changes) = svc.get("change").and_then(|c| c.as_array()) {
        for ch in changes {
            if ch.get("stage").and_then(|s| s.as_integer()).unwrap_or(0) > stage {
                continue;
            }
            if let Some(x) = list(ch, "names") {
                cur_names = x;
            }
            if let Some(x) = list(ch, "subsistence") {
                sub = x;
            }
            if let Some(x) = list(ch, "weights") {
                shares = x;
            }
            if let Some(x) = list(ch, "theta") {
                theta = Some(x);
            }
        }
    }
    names
        .iter()
        .map(|n| {
            let i = cur_names.iter().position(|x| x.as_str() == Some(n)).ok_or(format!("no need {n}"))?;
            Ok(Need {
                name: n.to_string(),
                sub: sub.get(i).and_then(num).ok_or(format!("no subsistence for {n}"))?,
                share: shares.get(i).and_then(num).ok_or(format!("no share for {n}"))?,
                theta: theta.as_ref().and_then(|t| t.get(i)).and_then(num).unwrap_or(0.25),
            })
        })
        .collect()
}

/// A good's unit weight (`unit_t`, tonnes) and its property for a need, from the content's text.
pub fn content_good(text: &str, good: &str, need: &str) -> Result<(f64, f64), String> {
    let v: toml::Value = toml::from_str(text).map_err(|e| format!("content.toml: {e}"))?;
    let goods = v.get("goods").or_else(|| v.get("meta").and_then(|m| m.get("goods"))).and_then(|g| g.as_array()).ok_or("no goods")?;
    let g = goods.iter().find(|g| g.get("name").and_then(|n| n.as_str()) == Some(good)).ok_or(format!("no good {good}"))?;
    let unit_t = g.get("unit_t").and_then(|x| x.as_float()).ok_or(format!("{good} has no unit_t"))?;
    let prop = v
        .get("services")
        .and_then(|s| s.get("props"))
        .and_then(|p| p.get(good))
        .and_then(|p| p.get(need))
        .and_then(|x| x.as_float().or_else(|| x.as_integer().map(|i| i as f64)))
        .ok_or(format!("no {need} property for {good}"))?;
    Ok((unit_t, prop))
}

/// The households of one town (econ.rs, the households' month): `heads` people with `budget` hours a
/// head a month to spend on `needs`, each good serving a need by `props` (good, need, units of service a
/// unit of the good).
#[derive(Clone, Debug)]
pub struct Households {
    pub heads: f64,
    pub budget: f64,
    pub needs: Vec<Need>,
    pub props: Vec<(usize, usize, f64)>,
}

impl Households {
    /// What the households ask of each good at `price` (`ng` goods), times `scale` heads: the logit
    /// within each need (`service_mix_widths`, econ.rs :67-99), the linear expenditure system across
    /// needs (`les`, :122-136), and each need's units turned into goods (`goods_from_services`, :138-154).
    pub fn asks(&self, price: &[f64], ng: usize, scale: f64) -> Vec<f64> {
        let ns = self.needs.len();
        let mut unit = vec![0.0; ns];
        let mut share: Vec<Vec<(usize, f64, f64)>> = vec![Vec::new(); ns];
        for s in 0..ns {
            // price a unit of service; the least of them (econ.rs :77-82)
            let serving: Vec<(usize, f64)> = self.props.iter().filter(|x| x.1 == s && x.2 > 0.0).map(|x| (x.0, x.2)).collect();
            let sv: Vec<f64> = serving.iter().map(|&(g, pr)| price[g] / pr).collect();
            let smin = sv.iter().cloned().fold(f64::INFINITY, f64::min);
            // the logit (:83-87)
            let z: Vec<f64> = sv.iter().map(|&v| (-(v / smin - 1.0) / self.needs[s].theta).exp()).collect();
            let zsum: f64 = z.iter().sum();
            // shares and the mean price of a unit of service (:88-94)
            let mut u = 0.0;
            for (i, &(g, pr)) in serving.iter().enumerate() {
                let sh = z[i] / zsum;
                share[s].push((g, sh, pr));
                u += sh * sv[i];
            }
            unit[s] = u;
        }
        // les (:126-134)
        let subcost: f64 = (0..ns).map(|s| self.needs[s].sub * unit[s]).sum();
        let extra = (self.budget - subcost).max(0.0);
        let sc = if self.budget < subcost { self.budget / subcost.max(1e-12) } else { 1.0 };
        let mut d = vec![0.0; ng];
        for s in 0..ns {
            let q = self.needs[s].sub * sc + self.needs[s].share * extra / unit[s].max(1e-12);
            // goods_from_services (:142-151), times the heads (econ.rs :479-483)
            for &(g, sh, pr) in &share[s] {
                d[g] += self.heads * scale * q * sh / pr;
            }
        }
        d
    }

    /// The cost of the subsistence bundle a head at `price`, each need at its mean price a unit.
    pub fn subsistence_cost(&self, price: &[f64]) -> f64 {
        let mut c = 0.0;
        for (s, n) in self.needs.iter().enumerate() {
            let serving: Vec<(usize, f64)> = self.props.iter().filter(|x| x.1 == s && x.2 > 0.0).map(|x| (x.0, x.2)).collect();
            let sv: Vec<f64> = serving.iter().map(|&(g, pr)| price[g] / pr).collect();
            let smin = sv.iter().cloned().fold(f64::INFINITY, f64::min);
            let z: Vec<f64> = sv.iter().map(|&v| (-(v / smin - 1.0) / n.theta).exp()).collect();
            let zsum: f64 = z.iter().sum();
            c += n.sub * (0..sv.len()).map(|i| z[i] / zsum * sv[i]).sum::<f64>();
        }
        c
    }
}

/// Final demand in a run: fixed (the problem's own), or the households'.
#[derive(Clone, Debug)]
pub enum Demand {
    Fixed,
    Need(Households),
}

/// What step 2 adds to a run: the review's plant and the share of a row's hours that is labour, the
/// demand, and the shock.
#[derive(Clone, Debug)]
pub struct Opts {
    /// each column's plant a unit of capacity a month, hours (None: step 1's stand-in, `plant_months`
    /// of the row's hours)
    pub plant: Option<Vec<f64>>,
    /// each column's labour share of its hours (None: all labour)
    pub labour_share: Option<Vec<f64>>,
    pub demand: Demand,
    /// the shock: from the end of this month on, the shocked goods' fixed demand (or, by need, the
    /// heads) times the factor
    pub shock: Option<(usize, f64)>,
    /// which goods the shock moves under fixed demand
    pub shock_goods: Vec<bool>,
}

impl Opts {
    pub fn none() -> Opts {
        Opts { plant: None, labour_share: None, demand: Demand::Fixed, shock: None, shock_goods: Vec::new() }
    }
}

/// The plant of each column a unit of capacity a month, from matter's plant hours a unit (the bar's
/// lines for step 2): 12 x plant / (r + wear), with r the one rate, 0.06, passed in. A column with no
/// plant hours gets None in its place, and the run gives it the stand-in.
pub fn plant_from_hours(plant_h: &[f64], r: f64) -> Vec<Option<f64>> {
    plant_h.iter().map(|&h| if h > 0.0 { Some(12.0 * h / (r + WEAR)) } else { None }).collect()
}

// ---- the arms, the readings and the capacity rules

/// Which reading of a works with several outputs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arm {
    /// today's rule: valued on the named output, the brake on it, every floor 0.05 of base, a full
    /// site shared by rooms
    A,
    /// interface 2: whole revenue, a brake on each output with the refused thrown away, a co-product's
    /// floor nought, a full site by bid with a rent
    B,
}

/// What the flow term counts as arriving.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flow {
    /// what entered the merchants' stock
    Today,
    /// what the works made and offered
    Offered,
}

/// How each row's capacity is set.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Capacity {
    /// each row can meet the whole demand for its main good at this use, within its site's cap
    /// (`GROW_USE` is the stated rule; 1 is the brief's words at full use, a control)
    Demand(f64),
    /// twice the programme's activity, within each site's cap: a control that hands the rule the
    /// programme's answer as its scale
    Twice,
}

impl Arm {
    pub fn name(self) -> &'static str {
        match self {
            Arm::A => "arm A (today's rule)",
            Arm::B => "arm B (interface 2)",
        }
    }
}

impl Flow {
    pub fn name(self) -> &'static str {
        match self {
            Flow::Today => "flow read today",
            Flow::Offered => "flow read as offered",
        }
    }
}

impl Capacity {
    pub fn name(self) -> String {
        match self {
            Capacity::Demand(u) if u == GROW_USE => "stated rule: each row meets the whole demand for its main good at a use of 0.65".to_string(),
            Capacity::Demand(u) if u == 1.0 => "control: the brief's words at full use (each row meets the whole demand at a use of one)".to_string(),
            Capacity::Demand(u) => format!("each row meets the whole demand at a use of {u}"),
            Capacity::Twice => "control: twice the programme's activity (it hands the rule the programme's answer as its scale)".to_string(),
        }
    }
}

/// A programme read as the market reads it: each column's outputs and inputs, its main good, and
/// which goods are co-products (an output of a column with two or more).
pub struct Shape {
    pub ng: usize,
    pub nr: usize,
    pub ns: usize,
    /// each row's outputs (good, a unit of activity)
    pub outs: Vec<Vec<(usize, f64)>>,
    /// each row's inputs (good, a unit of activity), as positive amounts
    pub ins: Vec<Vec<(usize, f64)>>,
    /// each row's main good and its yield a unit of activity
    pub main: Vec<usize>,
    pub y_main: Vec<f64>,
    pub co: Vec<bool>,
}

impl Shape {
    pub fn of(p: &Problem, main: &[usize]) -> Shape {
        let (ng, nr, ns) = (p.demand.len(), p.cost.len(), p.cap.len());
        let mut outs = vec![Vec::new(); nr];
        let mut ins = vec![Vec::new(); nr];
        let mut co = vec![false; ng];
        let mut y_main = vec![0.0; nr];
        for j in 0..nr {
            for &(g, a) in &p.cols[j] {
                if a > 0.0 {
                    outs[j].push((g, a));
                } else if a < 0.0 {
                    ins[j].push((g, -a));
                }
            }
            if outs[j].len() > 1 {
                for &(g, _) in &outs[j] {
                    co[g] = true;
                }
            }
            y_main[j] = outs[j].iter().filter(|o| o.0 == main[j]).map(|o| o.1).sum();
            assert!(y_main[j] > 0.0, "bench_core: row {j}'s main good is not among its outputs");
        }
        Shape { ng, nr, ns, outs, ins, main: main.to_vec(), y_main, co }
    }
}

/// The whole-cost prices the core opens at: the cost recursion's `Joint::Whole` (solve.rs,
/// `recursion`), each row's whole cost charged to each output in turn, rents nought, applied over the
/// programme's columns instead of a menu's rows (Leontief 1936; Sraffa 1960).
pub fn whole_cost(p: &Problem) -> Vec<f64> {
    let ng = p.demand.len();
    let mut price = vec![f64::INFINITY; ng];
    for _ in 0..10_000 {
        let mut changed = false;
        for j in 0..p.cost.len() {
            let mut c = p.cost[j];
            let mut ok = true;
            for &(g, a) in &p.cols[j] {
                if a < 0.0 {
                    if !price[g].is_finite() {
                        ok = false;
                        break;
                    }
                    c += -a * price[g];
                }
            }
            if !ok {
                continue;
            }
            for &(g, a) in &p.cols[j] {
                if a > 0.0 {
                    let cand = (c / a).max(0.0);
                    if cand < price[g] * (1.0 - 1e-13) - 1e-300 {
                        price[g] = cand;
                        changed = true;
                    }
                }
            }
        }
        if !changed {
            break;
        }
    }
    price
}

/// The whole demand of each good: its final demand plus what each row that takes it would take at the
/// scale that meets its own main good's whole demand, to a fixed point.
pub fn whole_demand(p: &Problem, sh: &Shape) -> Vec<f64> {
    let mut d = p.demand.clone();
    for _ in 0..1000 {
        let mut next = p.demand.clone();
        for j in 0..sh.nr {
            let scale = d[sh.main[j]] / sh.y_main[j];
            for &(g, a) in &sh.ins[j] {
                next[g] += a * scale;
            }
        }
        let same = next.iter().zip(&d).all(|(a, b)| (a - b).abs() <= 1e-12 * a.abs().max(1.0));
        d = next;
        if same {
            break;
        }
    }
    d
}

/// The maker of each good the cost recursion chooses: the column with the least whole cost a unit of the
/// good at the whole-cost prices (each column's whole cost charged to each of its outputs, rents
/// nought), the lowest index on a tie; None for a good no column makes.
pub fn chosen_makers(p: &Problem) -> Vec<Option<usize>> {
    let base = whole_cost(p);
    let mut best: Vec<(f64, Option<usize>)> = vec![(f64::INFINITY, None); p.demand.len()];
    for j in 0..p.cost.len() {
        let mut c = p.cost[j];
        for &(g, a) in &p.cols[j] {
            if a < 0.0 {
                c += -a * base[g];
            }
        }
        if !c.is_finite() {
            continue;
        }
        for &(g, a) in &p.cols[j] {
            if a > 0.0 && c / a < best[g].0 {
                best[g] = (c / a, Some(j));
            }
        }
    }
    best.into_iter().map(|b| b.1).collect()
}

/// The whole demand with each way of making a good counted once (the bar's lines for step 2), in two
/// parts. First, carried upstream through the maker of each good the cost recursion chooses, to a fixed
/// point (2,000 sweeps at most; whether it closed is returned): each good's final demand, plus what the
/// chosen makers' inputs are at the scale meeting the whole demand of the goods they are chosen for.
/// Then the goods that part leaves at nought and that a row asks for are filled, once each, with the most
/// any row would take of them at the scale meeting its own named good's whole demand, pass by pass until
/// none is left, so that a way off the chosen chain has an upstream too. Where no good that is taken has
/// two makers (every hand case), this is step 1's `whole_demand`.
pub fn whole_demand_once(p: &Problem, sh: &Shape) -> (Vec<f64>, bool) {
    let ng = sh.ng;
    let chosen = chosen_makers(p);
    let mut d = p.demand.clone();
    let mut closed = false;
    for _ in 0..2000 {
        let mut scale = vec![0.0f64; sh.nr];
        for g in 0..ng {
            if let Some(j) = chosen[g] {
                let y: f64 = sh.outs[j].iter().filter(|o| o.0 == g).map(|o| o.1).sum();
                if y > 0.0 {
                    scale[j] = scale[j].max(d[g] / y);
                }
            }
        }
        let mut next = p.demand.clone();
        for j in 0..sh.nr {
            if scale[j] > 0.0 {
                for &(g, a) in &sh.ins[j] {
                    next[g] += a * scale[j];
                }
            }
        }
        let same = (0..ng).all(|g| (next[g] - d[g]).abs() <= 1e-12 * next[g].abs().max(1e-300));
        d = next;
        if same {
            closed = true;
            break;
        }
    }
    // the goods left at nought, filled once each from the rows that ask for them
    loop {
        let mut fill = vec![0.0f64; ng];
        for j in 0..sh.nr {
            let scale = d[sh.main[j]] / sh.y_main[j];
            if scale > 0.0 {
                for &(g, a) in &sh.ins[j] {
                    if d[g] <= 0.0 {
                        fill[g] = fill[g].max(a * scale);
                    }
                }
            }
        }
        if fill.iter().all(|&x| x <= 0.0) {
            break;
        }
        for g in 0..ng {
            if fill[g] > 0.0 {
                d[g] = fill[g];
            }
        }
    }
    (d, closed)
}

/// The named goods of a real menu with the bar's one change for step 2: a row with several outputs whose
/// named good has no whole demand is named instead for the output it would have to make least of to meet
/// that output's whole demand (the least whole demand over its yield), where any has one. Repeated until
/// the names hold (at most ten passes), since a new name moves the whole demand upstream.
pub fn named_for_demand(p: &Problem, main: &[usize]) -> Vec<usize> {
    let mut main = main.to_vec();
    for _ in 0..10 {
        let sh = Shape::of(p, &main);
        let (d, _) = whole_demand_once(p, &sh);
        let mut changed = false;
        for j in 0..sh.nr {
            if sh.outs[j].len() > 1 && d[main[j]] <= 0.0 {
                let best = sh.outs[j].iter().filter(|o| d[o.0] > 0.0).min_by(|a, b| (d[a.0] / a.1).total_cmp(&(d[b.0] / b.1)).then(a.0.cmp(&b.0)));
                if let Some(&(g, _)) = best {
                    main[j] = g;
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }
    main
}

/// Step 1's stated rule on a real menu (the bar's lines for step 2): each row can meet the whole demand
/// for its main good, each way of making a good counted once, at use `u`, within its site's cap.
pub fn capacity_once(p: &Problem, sh: &Shape, u: f64) -> (Vec<f64>, bool) {
    let (d, ok) = whole_demand_once(p, sh);
    let k = (0..sh.nr)
        .map(|j| {
            let mut k = d[sh.main[j]] / sh.y_main[j] / u;
            for &(s, a) in &p.site_cols[j] {
                if a > 0.0 {
                    k = k.min(p.cap[s] / a);
                }
            }
            k
        })
        .collect();
    (k, ok)
}

/// Each row's capacity under a rule, frozen for the run. `lp_x` is read only by the control.
pub fn capacity(p: &Problem, sh: &Shape, rule: Capacity, lp_x: &[f64]) -> Vec<f64> {
    let d = whole_demand(p, sh);
    (0..sh.nr)
        .map(|j| {
            let mut k = match rule {
                Capacity::Demand(u) => d[sh.main[j]] / sh.y_main[j] / u,
                Capacity::Twice => 2.0 * lp_x[j],
            };
            for &(s, a) in &p.site_cols[j] {
                if a > 0.0 {
                    k = k.min(p.cap[s] / a);
                }
            }
            k
        })
        .collect()
}

/// The programme's duals grossed up by the wedge the core holds on purpose (the bar, above): for each
/// row the programme runs and that is not on a site with a rent, (1 - m*(u)) x its outputs' worth =
/// its hours + its inputs' worth, u its programme activity over its capacity; a good priced at nought
/// stays at nought. None where a row the programme runs would need a use of one or more, or the
/// system is not square and solvable.
pub fn grossed(p: &Problem, sh: &Shape, k: &[f64], lp: &lp::Solution) -> Option<Vec<f64>> {
    let ng = sh.ng;
    let mut rows: Vec<(Vec<f64>, f64)> = Vec::new();
    for g in 0..ng {
        if lp.prices[g] <= 1e-9 {
            let mut r = vec![0.0; ng];
            r[g] = 1.0;
            rows.push((r, 0.0));
        }
    }
    for j in 0..sh.nr {
        if lp.x[j] <= 1e-9 {
            continue;
        }
        if p.site_cols[j].iter().any(|&(s, a)| a > 0.0 && lp.rents[s] > 1e-9) {
            continue;
        }
        let u = lp.x[j] / k[j].max(1e-300);
        if u >= 1.0 - 1e-12 {
            return None;
        }
        let keep = 1.0 - held_margin(u);
        let mut r = vec![0.0; ng];
        for &(g, a) in &sh.outs[j] {
            r[g] += keep * a;
        }
        for &(g, a) in &sh.ins[j] {
            r[g] -= a;
        }
        rows.push((r, p.cost[j]));
    }
    if rows.len() != ng {
        return None;
    }
    solve_square(rows)
}

/// Gaussian elimination with partial pivoting, in a fixed order.
fn solve_square(mut rows: Vec<(Vec<f64>, f64)>) -> Option<Vec<f64>> {
    let n = rows.len();
    for c in 0..n {
        let mut piv = c;
        for r in c + 1..n {
            if rows[r].0[c].abs() > rows[piv].0[c].abs() {
                piv = r;
            }
        }
        if rows[piv].0[c].abs() < 1e-12 {
            return None;
        }
        rows.swap(c, piv);
        for r in 0..n {
            if r != c {
                let f = rows[r].0[c] / rows[c].0[c];
                if f != 0.0 {
                    for k in c..n {
                        let v = rows[c].0[k];
                        rows[r].0[k] -= f * v;
                    }
                    let b = rows[c].1;
                    rows[r].1 -= f * b;
                }
            }
        }
    }
    Some((0..n).map(|i| rows[i].1 / rows[i].0[i]).collect())
}

// ---- the month

/// How a run is played.
#[derive(Clone, Copy, Debug)]
pub struct Settings {
    pub arm: Arm,
    pub flow: Flow,
    pub months: usize,
    /// the yearly review; off in step 1
    pub review: bool,
    /// a unit of capacity's plant, in months of the row's hours (the review's stand-in)
    pub plant_months: f64,
    /// Two diagnostics of the verdict of 14 December, never cures and never the core's: the share of the new
    /// month in the flow term's asked and arriving (1, the core's, reads the month's own; under one smooths
    /// them as sales are smoothed), and the merchants' markup on the gap (the core's `MARKUP`, 0.5).
    pub flow_new: f64,
    pub markup: f64,
}

impl Settings {
    /// Step 1's settings: 300 months (25 years), the review off, the core's flow term and markup.
    pub fn new(arm: Arm, flow: Flow) -> Settings {
        Settings { arm, flow, months: 300, review: false, plant_months: 12.0, flow_new: 1.0, markup: MARKUP }
    }
}

/// One month's record.
#[derive(Clone, Debug, Default)]
pub struct Month {
    pub price: Vec<f64>,
    pub anchor: Vec<f64>,
    pub expected: Vec<f64>,
    pub stock: Vec<f64>,
    pub asked: Vec<f64>,
    /// the final demand of the month (fixed, shocked or the households')
    pub wanted: Vec<f64>,
    pub made: Vec<f64>,
    pub sold: Vec<f64>,
    pub thrown: Vec<f64>,
    pub lost: Vec<f64>,
    /// what the flow term counted as arriving
    pub arriving: Vec<f64>,
    /// the price rule's inputs this month, kept to trace how a price moves: each good's smoothed sales
    /// after the month, its gap and its imbalance
    pub sales: Vec<f64>,
    pub gap: Vec<f64>,
    pub imbalance: Vec<f64>,
    /// each row's use at the month's margin, before the merchants' brake
    pub use_sig: Vec<f64>,
    /// each row's activity, hours kept and capacity this month
    pub q: Vec<f64>,
    pub hours: Vec<f64>,
    pub capacity: Vec<f64>,
    /// each site's rent a unit
    pub rent: Vec<f64>,
    /// the largest |made - sold - thrown - lost - change in stock| over the goods
    pub books: f64,
    /// the same over the larger of one, what was made and the stock before and after (step 2: on a real
    /// menu a good is made by the hundred thousand kilograms a month, where 1e-9 is below a double's
    /// rounding)
    pub books_rel: f64,
}

/// A run: the opening as month 0, then each month played.
pub struct Run {
    pub months: Vec<Month>,
    pub base: Vec<f64>,
    pub floor: Vec<f64>,
    pub secs: f64,
}

/// The merchants' take: of each works' main good (arm A), or of each of its outputs (arm B).
struct Takes {
    main: Vec<f64>,
    each: Vec<Vec<f64>>,
}

fn takes(sh: &Shape, inv: &[f64], of: &[f64], k: &[f64], arm: Arm) -> Takes {
    let mut main = vec![1.0; sh.nr];
    let mut each: Vec<Vec<f64>> = sh.outs.iter().map(|o| vec![1.0; o.len()]).collect();
    for j in 0..sh.nr {
        match arm {
            Arm::A => {
                let g = sh.main[j];
                main[j] = take_from(inv[g], of[g], k[j] * sh.y_main[j]);
            }
            Arm::B => {
                for (o, &(g, a)) in sh.outs[j].iter().enumerate() {
                    each[j][o] = take_from(inv[g], of[g], k[j] * a);
                }
            }
        }
    }
    Takes { main, each }
}

/// Each works' use at the month's margin before the brake (`u_sig`) and with it (`u`), and its
/// surplus a unit of activity at the prices of what is taken (its bid for a site).
struct Margins {
    u_sig: Vec<f64>,
    u: Vec<f64>,
    surplus: Vec<f64>,
    take: Takes,
}

fn margins(sh: &Shape, p: &Problem, price: &[f64], inv: &[f64], of: &[f64], k: &[f64], arm: Arm) -> Margins {
    let take = takes(sh, inv, of, k, arm);
    let mut u_sig = vec![0.0; sh.nr];
    let mut u = vec![0.0; sh.nr];
    let mut surplus = vec![0.0; sh.nr];
    for j in 0..sh.nr {
        let inputs: f64 = sh.ins[j].iter().map(|&(g, a)| a * price[g]).sum();
        // the gate price: the named output's (arm A), or the whole run's at what is taken (arm B)
        let pout = match arm {
            Arm::A => sh.y_main[j] * price[sh.main[j]],
            Arm::B => sh.outs[j].iter().enumerate().map(|(o, &(g, a))| take.each[j][o] * a * price[g]).sum(),
        };
        let m = pout - inputs - p.cost[j];
        u_sig[j] = if pout > 0.0 { sigmoid((m / pout.max(1e-9) - TARGET_MARGIN) / BAND) } else { 0.0 };
        u[j] = match arm {
            Arm::A => u_sig[j] * take.main[j],
            Arm::B => u_sig[j],
        };
        surplus[j] = m;
    }
    Margins { u_sig, u, surplus, take }
}

/// The core's month for one town, played `s.months` times on programme `p`, with each row's main good
/// `main`, each good's share lost a month `loss`, and frozen capacities `k`.
pub fn run(p: &Problem, main: &[usize], loss: &[f64], k: &[f64], s: &Settings) -> Run {
    run_with(p, main, loss, k, s, &Opts::none())
}

/// `run` with step 2's options: the review's plant from matter's rows, demand by need, and a shock.
pub fn run_with(p: &Problem, main: &[usize], loss: &[f64], k: &[f64], s: &Settings, o: &Opts) -> Run {
    let t0 = std::time::Instant::now();
    let sh = Shape::of(p, main);
    let (ng, nr, ns) = (sh.ng, sh.nr, sh.ns);
    // a good whose whole cost is nought (what a free row makes) opens at a tiny price, so that its
    // multiplicative steps have something to move
    let base: Vec<f64> = whole_cost(p).into_iter().map(|b| b.max(1e-12)).collect();
    // the review's plant a unit of capacity, and each column's labour share of its hours
    let plant_unit: Vec<f64> = (0..nr).map(|j| o.plant.as_ref().map(|v| v[j]).filter(|&x| x > 0.0).unwrap_or(s.plant_months * p.cost[j])).collect();
    let labour_share: Vec<f64> = (0..nr).map(|j| o.labour_share.as_ref().map_or(1.0, |v| v[j])).collect();
    // the opening's sales: the whole demand with each way of making a good counted once, which is step 1's
    // on every hand case (a test holds this) and stays finite on a real menu
    let dwhole = whole_demand_once(p, &sh).0;
    let floor: Vec<f64> = (0..ng).map(|g| if s.arm == Arm::B && sh.co[g] { 0.0 } else { PRICE_FLOOR * base[g] }).collect();
    let ceil: Vec<f64> = base.iter().map(|b| PRICE_CEILING * b).collect();
    // which works stand on each site, and how much of it a unit takes
    let on: Vec<Vec<(usize, f64)>> = (0..ns).map(|site| (0..nr).flat_map(|j| p.site_cols[j].iter().filter(|x| x.0 == site && x.1 > 0.0).map(move |x| (j, x.1))).collect()).collect();
    let mut kk = k.to_vec();
    let k0 = k.to_vec();
    // the opening
    let mut price = base.clone();
    let mut anchor = base.clone();
    let mut pexp = base.clone();
    let mut inv: Vec<f64> = dwhole.iter().map(|d| TARGET_MONTHS * d).collect();
    let mut of = dwhole.clone();
    let mut phi = vec![1.0; nr];
    let mut fu = vec![0.0; nr];
    let mut rent = vec![0.0; ns];
    let mut profit = vec![0.0; nr];
    let mut loss_years = vec![0usize; nr];
    let mut hands = vec![0.0; nr];
    let mut fa = dwhole.clone();
    let mut fr = dwhole.clone();
    {
        let m0 = margins(&sh, p, &price, &inv, &of, &kk, s.arm);
        for j in 0..nr {
            fu[j] = m0.u[j];
            hands[j] = kk[j] * m0.u[j] * p.cost[j];
        }
    }
    let mut months = vec![Month {
        price: price.clone(),
        anchor: anchor.clone(),
        expected: pexp.clone(),
        stock: inv.clone(),
        q: vec![0.0; nr],
        hours: hands.clone(),
        capacity: kk.clone(),
        rent: rent.clone(),
        ..Month::default()
    }];
    for month in 1..=s.months {
        // 1-3. at the month's prices: the merchants' take and each works' use
        let mm = margins(&sh, p, &price, &inv, &of, &kk, s.arm);
        // 4. a full site is shared, which sets each works' capacity this month
        let mut keff = kk.clone();
        for site in 0..ns {
            match s.arm {
                Arm::A => {
                    // rooms in proportion to capacity, at no rent, where the works would overrun it
                    let all: f64 = on[site].iter().map(|&(j, a)| kk[j] * a).sum();
                    if all > p.cap[site] {
                        for &(j, a) in &on[site] {
                            let room = p.cap[site] * kk[j] * a / all;
                            keff[j] = keff[j].min(room / a);
                        }
                    }
                }
                Arm::B => {
                    // the works that bid most take the site, in order of their surplus a unit of it
                    let want: f64 = on[site].iter().map(|&(j, a)| kk[j] * mm.u[j] * a).sum();
                    let mut target = 0.0;
                    if want > p.cap[site] {
                        let mut order: Vec<(usize, f64, f64)> = on[site].iter().map(|&(j, a)| (j, a, mm.surplus[j] / a)).collect();
                        order.sort_by(|x, y| y.2.total_cmp(&x.2).then(x.0.cmp(&y.0)));
                        let mut left = p.cap[site];
                        for &(j, a, bid) in &order {
                            let got = (kk[j] * mm.u[j] * a).min(left.max(0.0));
                            if got > 0.0 {
                                // the works at the margin: the last one served
                                target = bid.max(0.0);
                            }
                            // its capacity this month: the ground it was given, as a make at its use
                            keff[j] = if mm.u[j] > 0.0 { (got / a / mm.u[j]).min(kk[j]) } else { 0.0 };
                            left -= got;
                        }
                    }
                    rent[site] += LAND_ADJUST * (target - rent[site]);
                }
            }
        }
        // the take on the month's capacity (a crumb is read against the month's make)
        let take = if keff == kk { mm.take } else { takes(&sh, &inv, &of, &keff, s.arm) };
        let mut u = vec![0.0; nr];
        let mut lf = vec![0.0; nr];
        let mut qdes = vec![0.0; nr];
        for j in 0..nr {
            u[j] = match s.arm {
                Arm::A => mm.u_sig[j] * take.main[j],
                Arm::B => mm.u_sig[j],
            };
            lf[j] = (hands[j] + LABOR_ADJUST * (keff[j] * u[j] * p.cost[j] * phi[j] - hands[j])).max(0.0);
            // 5. the month's desired make
            // (a row that takes no hours, as matter's farmland and air are drawn, needs no hands: it makes
            // its capacity times its use; every row of step 1's cases takes hours, so they are as before)
            qdes[j] = if p.cost[j] > 0.0 { (lf[j] / (p.cost[j] * phi[j].max(0.05)).max(1e-12)).min(keff[j]) } else { keff[j] * u[j] };
        }
        // 6. every buyer asks; the fill is read against the stock at the month's start. Final demand is
        // fixed or the households', at the month's prices; a shock moves it from the month after its own
        let shocked = o.shock.filter(|&(at, _)| month > at).map_or(1.0, |x| x.1);
        let final_d: Vec<f64> = match &o.demand {
            Demand::Fixed => (0..ng).map(|g| p.demand[g] * if o.shock_goods.get(g).copied().unwrap_or(false) { shocked } else { 1.0 }).collect(),
            Demand::Need(h) => {
                let mut d = h.asks(&price, ng, shocked);
                // goods that serve no need keep their fixed demand
                for g in 0..ng {
                    if !h.props.iter().any(|x| x.0 == g) {
                        d[g] = p.demand[g];
                    }
                }
                d
            }
        };
        let mut asked = final_d.clone();
        for j in 0..nr {
            for &(g, a) in &sh.ins[j] {
                asked[g] += qdes[j] * a;
            }
        }
        let fill: Vec<f64> = (0..ng).map(|g| if asked[g] > 1e-12 { (inv[g] / asked[g].max(1e-12)).min(1.0) } else { 1.0 }).collect();
        // 7. each works makes
        let mut q = vec![0.0; nr];
        let mut made = vec![0.0; ng];
        let mut entering = vec![0.0; ng];
        let mut held = vec![0.0; ng];
        let mut sold: Vec<f64> = (0..ng).map(|g| fill[g] * final_d[g]).collect();
        let mut hours = vec![0.0; nr];
        let mut rev = vec![0.0; nr];
        let mut spend = vec![0.0; nr];
        for j in 0..nr {
            let f = sh.ins[j].iter().map(|&(g, _)| fill[g]).fold(1.0, f64::min);
            q[j] = qdes[j] * f;
            for &(g, a) in &sh.ins[j] {
                sold[g] += q[j] * a;
                spend[j] += q[j] * a * price[g];
            }
            for (o, &(g, a)) in sh.outs[j].iter().enumerate() {
                made[g] += q[j] * a;
                match s.arm {
                    Arm::A => {
                        entering[g] += q[j] * a;
                        if g == sh.main[j] {
                            // no co-product is credited to the works
                            rev[j] += q[j] * a * price[g] * (1.0 - SPREAD);
                            // what the brake held back of the named output, for the offered reading
                            held[g] += keff[j] * mm.u_sig[j] * (1.0 - take.main[j]) * f * a;
                        }
                    }
                    Arm::B => {
                        let t = take.each[j][o];
                        entering[g] += q[j] * a * t;
                        rev[j] += q[j] * a * t * price[g] * (1.0 - SPREAD);
                    }
                }
            }
            let kept = lf[j] * if phi[j] > 0.0 { (f / phi[j].max(0.05)).min(1.0) } else { 0.0 };
            hours[j] = kept.min(q[j] * p.cost[j] * 1.5 + 1e-9);
            fu[j] = 0.9 * fu[j] + 0.1 * u[j] * f;
            phi[j] = 0.7 * phi[j] + 0.3 * f;
        }
        hands.clone_from(&hours);
        // 8. money: revenue less the spread, less the inputs, the wages and the rent
        for j in 0..nr {
            let r: f64 = p.site_cols[j].iter().map(|&(st, a)| rent[st] * q[j] * a).sum();
            // the return the review reads takes off the wages of labour only (the bar's lines for step 2)
            profit[j] += rev[j] - spend[j] - hours[j] * labour_share[j] - r;
        }
        // 9. stocks, and the books
        let mut thrown = vec![0.0; ng];
        let mut lost = vec![0.0; ng];
        let mut books = 0.0f64;
        let mut books_rel = 0.0f64;
        for g in 0..ng {
            thrown[g] = made[g] - entering[g];
            let before = inv[g];
            let mut v = before - sold[g];
            lost[g] = v * loss[g];
            v -= lost[g];
            v += entering[g];
            inv[g] = v.max(0.0);
            let gap = made[g] - (sold[g] + thrown[g] + lost[g] + (inv[g] - before));
            books = books.max(gap.abs());
            books_rel = books_rel.max(gap.abs() / made[g].max(before).max(inv[g]).max(1.0));
        }
        // 10. prices, 11. the expected price
        let mut arriving = vec![0.0; ng];
        let mut gaps = vec![0.0; ng];
        let mut imbs = vec![0.0; ng];
        for g in 0..ng {
            of[g] = (1.0 - SALES_NEW) * of[g] + SALES_NEW * sold[g];
            let gap = price_gap(inv[g], of[g]);
            arriving[g] = match (s.flow, s.arm) {
                (Flow::Today, _) => entering[g],
                (Flow::Offered, Arm::B) => made[g],
                (Flow::Offered, Arm::A) => made[g] + held[g],
            };
            // the flow term's asked and arriving, smoothed only where a diagnostic asks for it (`flow_new` under
            // one); at one they are the month's own, as the core reads them
            fa[g] = (1.0 - s.flow_new) * fa[g] + s.flow_new * asked[g];
            fr[g] = (1.0 - s.flow_new) * fr[g] + s.flow_new * arriving[g];
            let (r, ar) = (fa[g], fr[g]);
            let imbalance = if r + ar > 1e-9 { (r - ar) / (r + ar).max(1e-9) } else { 0.0 };
            gaps[g] = gap;
            imbs[g] = imbalance;
            mark_with(&mut anchor[g], &mut price[g], gap, imbalance, floor[g], ceil[g], if loss[g] > SPOILS { 0.0 } else { s.markup });
            pexp[g] = (1.0 - EXPECT_RATE) * pexp[g] + EXPECT_RATE * price[g];
        }
        // the yearly review, off in step 1
        if s.review && month % 12 == 0 {
            for j in 0..nr {
                let kj = kk[j];
                if kj <= 0.0 {
                    continue;
                }
                let capval = kj.max(1e-9) * plant_unit[j];
                let roi = profit[j] / capval.max(1e-9);
                kk[j] = kj * (1.0 - WEAR);
                if roi < 0.0 && fu[j] < 0.15 {
                    loss_years[j] += 1;
                } else {
                    loss_years[j] = 0;
                }
                if kk[j] < 0.03 * k0[j] || loss_years[j] >= 3 {
                    kk[j] = 0.0;
                    continue;
                }
                if fu[j] < 0.25 {
                    kk[j] *= 0.85;
                }
                if roi > HURDLE && fu[j] > GROW_USE {
                    kk[j] += kj * 0.5f64.min(0.2 * roi / HURDLE);
                }
            }
            profit.iter_mut().for_each(|x| *x = 0.0);
        }
        months.push(Month {
            price: price.clone(),
            anchor: anchor.clone(),
            expected: pexp.clone(),
            stock: inv.clone(),
            asked,
            wanted: final_d,
            made,
            sold,
            thrown,
            lost,
            arriving,
            sales: of.clone(),
            gap: gaps,
            imbalance: imbs,
            use_sig: mm.u_sig.clone(),
            q,
            hours,
            capacity: keff,
            rent: rent.clone(),
            books,
            books_rel,
        });
    }
    Run { months, base, floor, secs: t0.elapsed().as_secs_f64() }
}

// ---- the bar, read

/// The rounds over which a line must hold: the last 50.
pub const LAST: usize = 50;

/// One line of the bar, read on a run.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Line {
    /// false where the case has nothing for the line to read (line 4 without an unwanted co-product)
    pub applies: bool,
    /// the first month from which the line holds in every month to the end (None: it does not hold
    /// at the end)
    pub from: Option<usize>,
    /// held in each of the last 50 rounds (and, for line 4, its quantities placed as the arm says)
    pub met: bool,
}

/// An unwanted co-product (one the programme prices at nought), read on a run.
#[derive(Clone, Debug)]
pub struct Unwanted {
    pub good: usize,
    pub price: f64,
    pub floor: f64,
    pub base: f64,
    /// over the last 50 rounds, a month: made beyond use, thrown away, put into the stock
    pub beyond_use: f64,
    pub thrown: f64,
    pub stocked: f64,
    /// the programme's surplus of it, a month
    pub lp_surplus: f64,
}

/// A run read against the bar and the programme.
#[derive(Clone, Debug)]
pub struct Verdict {
    pub lines: [Line; 4],
    /// the weighted price error at the last month, against the duals as they are and as grossed up
    /// (None where the grossed-up duals do not exist)
    pub werr_raw: f64,
    pub werr_grossed: Option<f64>,
    /// the reading the bar's line 2 used
    pub read_grossed: bool,
    pub unwanted: Vec<Unwanted>,
    /// the means over the last 12 months: each row's activity, each good's price, the hours kept
    pub q: Vec<f64>,
    pub price: Vec<f64>,
    pub hours: f64,
    /// the books' largest gap in any month
    pub books: f64,
    /// the largest move of any price, in logs, over the last 50 rounds, and the drift of each price
    /// over them (ln of its last over its 250th)
    pub last_move: f64,
    pub drift: Vec<f64>,
}

impl Verdict {
    pub fn passes(&self) -> bool {
        self.lines.iter().all(|l| !l.applies || l.met)
    }
}

/// One good after a shock (the bar's lines for step 2).
#[derive(Clone, Debug)]
pub struct ShockGood {
    pub good: usize,
    /// a co-product (an output of a row with two or more)
    pub co: bool,
    /// its price in the shock's month, and its largest move after against it, |p / p(at) - 1|
    pub p_at: f64,
    pub swing: f64,
    /// the rule's new rest (the mean over the last 60 months) and the months after the shock from which
    /// the price stays within a tenth of it (None: not by the run's end)
    pub rest: f64,
    pub back_rest: Option<usize>,
    /// the programme at the shocked demand, and the months back within a tenth of it
    pub prog: Option<f64>,
    pub back_prog: Option<usize>,
}

impl ShockGood {
    /// The ruler: back within a tenth of the rule's new rest inside 36 months.
    pub fn ruler_met(&self) -> bool {
        self.back_rest.is_some_and(|m| m <= 36)
    }
}

/// Each good's path after a shock applied at the end of month `at`: its swing, and the months it takes
/// to come back within a tenth of the rule's new rest and of the programme at the shocked demand
/// (`prog`, where given and above nought).
pub fn shock_read(r: &Run, sh: &Shape, at: usize, goods: &[usize], prog: Option<&[f64]>) -> Vec<ShockGood> {
    let end = r.months.len() - 1;
    let back = |g: usize, target: f64| -> Option<usize> {
        if !(target > 0.0) || !target.is_finite() {
            return None;
        }
        let within = |t: usize| (r.months[t].price[g] / target - 1.0).abs() <= 0.1;
        if !within(end) {
            return None;
        }
        let mut t = end;
        while t > at + 1 && within(t - 1) {
            t -= 1;
        }
        // a price that never leaves the band is back at once
        Some(if t == at + 1 && within(at + 1) { 0 } else { t - at })
    };
    goods
        .iter()
        .map(|&g| {
            let p_at = r.months[at].price[g];
            let swing = (at + 1..=end).map(|t| (r.months[t].price[g] / p_at - 1.0).abs()).fold(0.0, f64::max);
            let from = end.saturating_sub(59).max(at + 1);
            let rest = (from..=end).map(|t| r.months[t].price[g]).sum::<f64>() / (end + 1 - from) as f64;
            let pg = prog.map(|v| v[g]).filter(|&x| x > 1e-12);
            ShockGood { good: g, co: sh.co[g], p_at, swing, rest, back_rest: back(g, rest), prog: pg, back_prog: pg.and_then(|x| back(g, x)) }
        })
        .collect()
}

fn first_from(holds: &[bool]) -> Option<usize> {
    // months are 1-based: holds[0] is month 1
    let n = holds.len();
    if n == 0 || !holds[n - 1] {
        return None;
    }
    let mut m = n;
    while m > 0 && holds[m - 1] {
        m -= 1;
    }
    Some(m + 1)
}

/// Read a run against the bar (the head of this module) and the programme's answer `lp`, with the
/// grossed-up duals `gross` where they exist.
pub fn judge(r: &Run, p: &Problem, main: &[usize], lp: &lp::Solution, gross: Option<&[f64]>, arm: Arm) -> Verdict {
    let sh = Shape::of(p, main);
    let ng = sh.ng;
    let t_end = r.months.len() - 1;
    let target: Vec<f64> = gross.map_or(lp.prices.clone(), |g| g.to_vec());
    let total: f64 = (0..ng).map(|g| p.demand[g] * lp.prices[g].abs()).sum::<f64>().max(1e-300);
    let werr = |price: &[f64], tgt: &[f64]| -> f64 {
        (0..ng).filter(|&g| p.demand[g] > 0.0 && lp.prices[g] > 1e-9).map(|g| p.demand[g] * lp.prices[g] / total * (price[g] - tgt[g]).abs() / tgt[g]).sum()
    };
    let unwanted_goods: Vec<usize> = (0..ng).filter(|&g| sh.co[g] && lp.prices[g] <= 1e-9).collect();
    let nought = |g: usize, x: f64| x < NOUGHT * r.base[g];
    let mut h1 = Vec::new();
    let mut h2 = Vec::new();
    let mut h3 = Vec::new();
    let mut h4 = Vec::new();
    for t in 1..=t_end {
        let (a, b) = (&r.months[t - 1].price, &r.months[t].price);
        let steady = (0..ng).all(|g| (arm == Arm::B && sh.co[g] && nought(g, a[g]) && nought(g, b[g])) || (b[g] / a[g] - 1.0).abs() <= 0.01);
        h1.push(steady);
        let co_ok = (0..ng).filter(|&g| sh.co[g] && lp.prices[g] > 1e-9).all(|g| (b[g] - target[g]).abs() <= 0.1 * target[g]);
        h2.push(werr(b, &target) < 0.1 && co_ok);
        h3.push(r.months[t].books <= 1e-9);
        let at_floor = unwanted_goods.iter().all(|&g| match arm {
            Arm::B => nought(g, b[g]),
            Arm::A => b[g] <= r.floor[g] * 1.01,
        });
        h4.push(at_floor);
    }
    let start = t_end.saturating_sub(LAST) + 1; // the first of the last 50 months
    let window = |f: &dyn Fn(&Month) -> f64| -> f64 { (start..=t_end).map(|t| f(&r.months[t])).sum::<f64>() };
    // the programme's surplus of each good, a month
    let mut lp_made = vec![0.0; ng];
    for j in 0..sh.nr {
        for &(g, a) in &p.cols[j] {
            lp_made[g] += a * lp.x[j];
        }
    }
    let n = (t_end + 1 - start) as f64;
    let unwanted: Vec<Unwanted> = unwanted_goods
        .iter()
        .map(|&g| {
            let beyond = window(&|m: &Month| m.made[g] - m.sold[g]) / n;
            let thrown = window(&|m: &Month| m.thrown[g]) / n;
            let stocked = (r.months[t_end].stock[g] - r.months[start - 1].stock[g]) / n;
            Unwanted { good: g, price: r.months[t_end].price[g], floor: r.floor[g], base: r.base[g], beyond_use: beyond, thrown, stocked, lp_surplus: lp_made[g] - p.demand[g] }
        })
        .collect();
    let quantities_ok = unwanted.iter().all(|u| {
        u.beyond_use > 1e-12
            && match arm {
                Arm::B => u.thrown >= 0.9 * u.beyond_use,
                Arm::A => u.stocked >= 0.9 * u.beyond_use,
            }
    });
    let line = |holds: &[bool], applies: bool, extra: bool| -> Line {
        let from = first_from(holds);
        Line { applies, from, met: applies && extra && from.is_some_and(|m| m <= start) }
    };
    let lines = [line(&h1, true, true), line(&h2, true, true), line(&h3, true, true), line(&h4, !unwanted_goods.is_empty(), quantities_ok)];
    let last12 = t_end.saturating_sub(11).max(1);
    let k12 = (t_end + 1 - last12) as f64;
    let q: Vec<f64> = (0..sh.nr).map(|j| (last12..=t_end).map(|t| r.months[t].q[j]).sum::<f64>() / k12).collect();
    let price: Vec<f64> = (0..ng).map(|g| (last12..=t_end).map(|t| r.months[t].price[g]).sum::<f64>() / k12).collect();
    let hours = (last12..=t_end).map(|t| r.months[t].hours.iter().sum::<f64>()).sum::<f64>() / k12;
    let books = r.months.iter().map(|m| m.books).fold(0.0, f64::max);
    let mut last_move = 0.0f64;
    for t in start..=t_end {
        for g in 0..ng {
            let (a, b) = (r.months[t - 1].price[g], r.months[t].price[g]);
            if !(arm == Arm::B && sh.co[g] && nought(g, a) && nought(g, b)) {
                last_move = last_move.max((b / a).ln().abs());
            }
        }
    }
    let drift: Vec<f64> = (0..ng).map(|g| (r.months[t_end].price[g] / r.months[start - 1].price[g]).ln()).collect();
    let end = &r.months[t_end].price;
    Verdict {
        lines,
        werr_raw: werr(end, &lp.prices),
        werr_grossed: gross.map(|g| werr(end, g)),
        read_grossed: gross.is_some(),
        unwanted,
        q,
        price,
        hours,
        books,
        last_move,
        drift,
    }
}
