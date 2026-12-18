# Four interfaces the core must have, from matter

Matter (`crates/isostate-matter`, [matter.md](matter.md)) grows a production tree from the world's elements and prices it with one cost recursion. Run on its own, it found four places where the core would break the moment its content came from matter instead of from hand. Stella agreed on 11 December 2026 that the core take their shape before its content grows. The four:

1. **methods that can have several outputs**;
2. **a market that prices co-products and rations a full site**;
3. **no price that climbs without end**, while land and sites are rationed by rent;
4. **demand by need**, each need with several ways to meet it, never demand for one product.

Each section below says what was decided, what is built (checked in the code), and what is left. Where one of the design pages of 17 December decides differently, the section says so; that page is right. When each piece is built is on [the road](../ROADMAP.md).

## The cases they must survive

- **Chalcopyrite gives copper and sulphur.** Copper ore is a sulphide (CuFeS₂ is about 35 per cent copper and 35 per cent sulphur by weight). Smelting frees both, whether or not anybody wants the sulphur.
- **The sheep gives wool and mutton,** in a ratio the shepherd cannot change from one season to the next.
- **The refinery's fixed split.** Crude oil distils into petrol, paraffin, diesel and heavy oil in shares set by the crude. Matter's own run made more diesel and heavy oil than anything took.
- **The gasworks and its coke.** Baking coal for gas leaves coke. Today the game's gasworks (`data/matter/content.toml`) takes coal and gives gas alone, and the coke is written out of the content. That is the core's way round a co-product until interface 2 is on.

## 1. Methods that can have several outputs

**Decided.** A method is run at a level, a *run*. A run takes its inputs, heat and labour, and gives a list of outputs, each a good and its yield a run. A land sector's card lists its outputs the same way. The first output is the method's *named* output: the good its works are called after in the news, on the card and in the pictures. Words and pictures read the named output. Anything that values a run reads all of them, through one function: the run's *revenue*, the sum over its outputs of yield times what the good fetches there. For one output at a yield of 1 this is the same number to the last bit as the good's price, so a content with one output everywhere plays as it did.

**Built.** In `crates/isostate-core/src/content.rs`:

- `Outputs`, a list of pairs (a good's number and its yield), and `Content::method_outputs` and `Content::sector_outputs`, the named output first and the rest by name. `method_out` and `sector_good` stay as the named output.
- A card may say `outputs = { wool = 1.0, mutton = 0.5 }`. One that says nothing has its named output at a yield of 1. A list that leaves out the named output, or gives a yield of nought or less, is refused when the content is read (`outputs_of`).
- `content::revenue` values a run; `weight_of_run` weighs one; `made` gives each output's make for so many runs. Every place that valued a run by its good's price reads `revenue`: the works' month and their choice of site, the land's bid for a square and its hiring, the mines' review, the machines' gain, the books. The land's carriage of a run (`State::ex_tau`) is each output's carriage times its yield.
- `content::one_output_each` refuses to make a game from a content in which any card makes two goods while `joint.enabled` is off. `tree::files` reads it.
- `crates/isostate-core/tests/outputs.rs` holds the type (a sheep's content at the type level), the refusal, and the revenue of one output to the last bit.

Every list in the game's content has one entry today.

**Left.** The yields themselves should be read from chemistry, not chosen: with each good's mass, chalcopyrite's two yields follow from its formula. That comes with the goods compiled from matter ([goods.md](goods.md), pieces 1 to 3 and 8). A works with several steps under one roof is a different thing from a step with several outputs, and is [works.md](works.md)'s (W5).

## 2. A market that prices co-products and rations a full site

**Decided.** Four rules:

- **A works values a run at its whole revenue** (interface 1's function). It runs, grows and is founded on that.
- **Each co-product's price follows its own excess demand, and may fall to nought.**
- **What nobody takes of a co-product is thrown away at the works,** neither stocked nor a cause of short time. A copper works goes on short time only when copper and the sulphur that sells no longer pay for the run.
- **A full site goes to the works that bid most for it.** A site is a square's ground, a deposit's reach or a stand of forest. Each works that wants it bids a rent up to what a unit of ground is worth to it. The works join the auction the farms already hold, instead of taking their ground off the top by rules of room.

The reason, from matter's bench: a market that sets each good's price from the cost of its own works has no cost to follow for a co-product. Without credit for by-products their prices decay to nought, and with credit they chase each other. A co-product nobody wants would sit at today's floor and be stocked for ever, and its glut would put the wrong works on short time. The probe that copied the core's own price rule into matter's bench and tried these rules against it is `crates/isostate-matter/src/bench_core.rs` (its arm B is this section).

**Built.** The first three rules are `crates/isostate-core/src/joint.rs`, behind `joint.enabled` (in `params.rs` as `joint`, off in the game), described in [../rules/joint.md](../rules/joint.md):

- the goods that any card with several outputs makes are listed as *made together* when the game is made (`joint::start`, `joint::made_together`);
- a good made together has a floor of a millionth of its base price (`joint::FLOOR`), not nought, because a price of nought has no logarithm for the price rule to step from;
- the merchants take each output on its own stock and sales (`prices::take_from`, `joint::take`, `joint::land_takes`), the run is valued at the prices of what was taken (`joint::revenue`), and the rest is thrown away where it was made;
- under the switch `joint::check_content` is read in place of `one_output_each`: a pit or a quarry that makes several goods is still refused, since what is dug up together waits for prospecting.

A trial world lays the gasworks' coke and a pasture's mutton into the old content: `data/worlds/joint/`, with its tests in `crates/isostate-core/tests/joint.rs`.

**Where the newer pages decide.** [goods.md](goods.md), piece 8, switches `joint.enabled` on with the honest goods, and [works.md](works.md), W7, does it if that has not happened first. [market.md](market.md) replaces the price rule these three rules were written against: the 12% step, the floor and ceiling, the glut months and the merchants' brake all go, and a price is set each month where what is wanted equals what merchants would rather sell than keep or send. Under that rule a co-product nobody wants has a price of what a buyer pays for one more, which may be next to nothing, and what is not worth keeping or sending is thrown away. So the rules of `joint.rs` are to be carried into the rationing price when it is built, not kept beside the old rule.

**Left.** The full site's auction is not built. Works still stand where a square is under nine tenths built over (`firms::can_stand`), grow to `cell_limit` and then throw off sisters, and are held to `year_room` of a town's trade (`works.rs`). [works.md](works.md) counts the ground a works stands on as one of its real costs and deletes `year_room` in W4. Claude's reading: the auction is the way that cost is paid, and it belongs with W3 and W4.

## 3. No price without end, and land by rent

**Decided on 11 December.** Every good that can be traded was to have a price abroad, by year, read from history: the price at which goods come in by ship, or, for a region alone, the price at which a buyer goes without. It would replace today's ceiling of 40 times a good's base price (`price_ceiling` in `params.rs`, read by `longrun::ceiling`). Land and sites were to have no price abroad: rationed by rent and never capped, their rents kept finite by demand by need (interface 4).

The reason, from matter: a closed region with fixed demand has no equilibrium. When a deposit runs out, the price of what it fed has nowhere to go but up. On one of matter's runs copper bound from 2000 and the rents climbed to 10¹⁶⁰ hours by 2050. A backstop abroad for ore held the run until the land, which had none, exploded.

**Where the newer pages decide.** [market.md](market.md) takes a different road to the same end. The ceiling and the floor go. A price rations: a shortage makes a good dear at once and the poor buy less, so the price stops where buyers go without. A good nobody can make has no price at all. "Somewhere else" in market.md's question is another town of the region, at the last price heard from it, less the cart and the interest. Trade with other regions is after 1.0 on [the road](../ROADMAP.md), so no price abroad is to be built now. What stays of this interface: no good's price is capped by a number chosen by hand, land and sites are rationed by rent and never capped, and going without is always open to a buyer, which is what keeps both finite.

**Built.** Each square goes to the farm, pasture or wood that pays most rent for it, each taking the land its town's buyers ask for at its row's yield, with the wild's bid as the floor (`land.rs`). A deposit's royalty is what is left of the sale after costs (`mines.rs`). Households can go without (`econ::les`). Ideas and settlers come from abroad (`abroad.rs`, `immigration.rs`); no good does.

**Left.** The rationing price, market.md's pieces 2 and 3, and with it the end of `longrun::ceiling` and `longrun::floor`. When trade with other regions comes, its price for a good is the price abroad this section first asked for, and it is a floor for a co-product as well as a ceiling.

## 4. Demand by need

**Decided.** Every final demand is for a need named in the content, met by any good or way with a property for it. Every other demand is a method's inputs, and substitution between inputs is the choice between methods. A way of carrying (a lane, a road, a canal, a railway) is such a method, with its bill on its card, as data. No rule's code names a good in order to ask for it. A need may have one way for a time, but the content says so, with the reason. A household that cannot afford a need goes short, so going without is always a way: that is what keeps rents finite (interface 3).

The reason, from matter: when its basket needed copper in fixed amounts, or air carriage needed oil, and either could not be had, its price rose without end. A good named in code is also one that no content of other goods can change.

**Built.** The households buy needs (food, fuel and light, shelter, clothing and the rest), each met by every good with a property for it (`[services.props]` in the content), shared by a logit of the price of a unit of the need (`econ::service_mix_widths`). The budget is split by a linear expenditure system over a bare living (`econ::les`) and leans with income (`engel.rs`). A works' heat is a need of the same kind, met by any fuel (`econ::heat_mix`). Room as a stock of floor, with needs that have an end, is `wants.rs`, behind `wants.enabled`.

**Where the newer pages decide.** [incomes.md](incomes.md) replaces the way a household chooses: **one rule for every need**. A household spends its next shilling where it does most good, each need's first unit mattering most and some needs having an end, with one number for each need's liking for variety, in the data with its source. That replaces the fixed shares of the linear expenditure system, the special case for meat and milk (`preview_meals.rs`), the landlords' own diet and the lean of 1900. It keeps this interface whole and goes further: no good named in the code of the wants. A household's liking for a good comes from what it does: calories, warmth, hours of light, kilometres ([goods.md](goods.md), piece 7).

**Left.**

- incomes.md's pieces 1 to 3: purses by group, the one rule on a bench and then in the game, the yearly table of need and good.
- The ways' bills are still named in code: `gi("rails")` and `gi("stone")` in `rail.rs`, `railways.rs`, `roads.rs`, `highways.rs`, `crossings.rs`, `courses.rs`, `ports.rs` and `ways.rs`. Each way's bill belongs on its card ([ways.md](ways.md)).
- Machines go to those who use them, as inputs of a method, never as a demand of their own ([goods.md](goods.md), piece 7).
- What the state wants (schools, the university's rooms, the ways it builds) as needs.

## What this page does not decide

- **The price abroad's numbers,** when trade with other regions comes. Each good's path by year is history's, read with its source, and none is chosen to make a region come out right.
- **The spatial recursion,** a good's price at a site as the lower of making it there and hauling it in. The core's trade between towns is the spatial price system already; [works.md](works.md)'s make or buy (W6) is the same sum done by each town once a year.
