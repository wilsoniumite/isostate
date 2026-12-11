//! The probe of joint products: the core's own monthly rule of stock and price, copied line by line
//! from `isostate-core` into matter's bench, and run on four cases small enough to know the answer
//! (`bench_cases.rs`; docs/designs/matter-probe.md).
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
