# Four interfaces the stable core must have, from matter

Written on 11 December 2026, on her yes of that day (`docs/BACKLOG.md`, "Matter from the world", "Her yes,
11 December"). It is a page and nothing else: no code is built from it yet, and no island moved.

Later the same day she agreed the route by which matter becomes the core ([matter-route.md](https://github.com/wilsoniumite/isostate/blob/v0.6.0/docs/designs/matter-route.md)).
The route changed interface 3, which is now a price abroad for goods that can be traded and never for land, and
it timed interface 2, whose rules for co-products go into the core behind a switch by early January. Both are
carried below.

The matter proof of concept (`crates/isostate-matter`) grew a production tree from the world's elements and
priced it with one cost recursion. Its verdict found five things the core decides today by writing content by
hand, and recommended that four of them go into steps 3 to 5 of the order toward a stable core while those
steps are still being built: as the shape of the core, not as its content. She agreed. The five are in
`matter-verdict.md`, section 3, "What the core would have to decide", and `matter-core.md`, "What the core
would change" and "How it fits the order toward a stable core" (both under `docs/designs/`). The fifth, capital as plants, is step 5 itself.

The four:

1. **methods that can have several outputs**, even while every method has one;
2. **a market that prices co-products and rations a full site**;
3. **a price abroad for goods that can be traded, never for land**, so that no good's price climbs without end,
   while land and sites are rationed by rent;
4. **demand by need**, each need with several ways to meet it, never demand for one product.

For each this page says what the core does today, with file and line (on `main` at fad2bf9c); why that is not
enough, with matter's case; the interface, in plain words; which step builds it, in which piece, and what that
piece must show; and what it costs if it is left until after step 5. Then where step 4's pieces in flight meet
the four, and where one of them should change.

## In short

- **Methods with several outputs.** Today a method and a land sector each make one good (`method_out`,
  `sector_good`), read in 59 and 29 places of the core. The interface: a method is run at a level, a *run*,
  with a list of outputs and their yields a run; every list has one entry today, so nothing moves. Built in
  step 4, in the piece that reads the sectors from the content (roles, part 2), with the whole revenue of a
  run read through one function.
- **The market for co-products and full sites.** Each good's price already follows its own stock, but it
  cannot fall below a twentieth of its base price, a glut of one good puts a works on short time, and a works
  takes ground by rules of room, not by a bid. The interface: a co-product nobody wants falls to nought and is
  thrown away; a full site goes to the works that bid most for it. First a probe in matter's crate, its pass
  mark written before it runs; then the rules for co-products in the core behind a switch by early January,
  tried on the gasworks' coke and a pasture's mutton; the market of plants and the full site's auction in
  step 5, at its heart.
- **A price abroad for goods that can be traded, never for land.** Today no good crosses the sea, and a
  ceiling of 40 times the base price stands in for one. The interface: every good that can be traded has a
  price abroad, by year, in the world's table. The settled island stays alone by default and trade abroad is a
  setting; alone, that price is the price at which a buyer goes without. Land and sites have no price abroad:
  they are rationed by rent and never capped, and demand by need keeps their rents finite. Built in step 5
  (its "door abroad"), with the ways' ground in step 3.
- **Demand by need.** The households already buy needs, each met by several goods. Left: needs met by one good
  (food by grain, care by care), and the ways' and the land's bills written in code as named goods. Step 3
  puts the ways' bills on their cards; step 4 the land machines'; step 5 the plants'.
- **Pieces in flight.** None undoes an interface. Step 4's first chain is on main and undid none. Roles' part 2,
  landed with stages 5 and 6 on 11 December (`night/g-batch-clock-next`), carries interface 1; husbandry
  bought reads a farm's ground through the sector's revenue, and the base per good, not built, should change a
  line (below).

## The cases they must survive

Matter named three, and the game has a fourth of its own:

- **Chalcopyrite giving copper and sulphur.** Copper ore is a sulphide (CuFeS₂ is about 35 per cent copper and
  35 per cent sulphur by weight). Smelting frees both, whether or not anybody wants the sulphur.
- **The sheep giving wool and mutton.** One flock, two goods, in a ratio the shepherd cannot change from one season to the next.
- **The refinery's fixed split.** Crude oil distils into petrol, paraffin, diesel and heavy oil in shares set by
  the crude. Matter's run made more diesel and heavy oil than anything took.
- **The gasworks and its coke**, in the game today. Baking coal for gas leaves coke. `data/content.toml`:926
  says the gasworks' coal "is net of the coke sold back, which is how the design does without by-products".
  That is the core's way round a co-product now: write it out of the content.

## 1. Methods that can have several outputs

**What the core does today.**

- A method makes one good. `Content::method_out` (`crates/isostate-core/src/content.rs`:61) holds one good for
  each method. Its inputs, heat and labour are counted per unit of that good (`m_in`, `m_heat`, `m_labor`,
  :62-65), and its plant per unit of monthly capacity in that good (`m_cap`, :66-67). A works' capacity `K` is
  so many units of its good a month.
- A land sector makes one good. `Content::sector_good` (:53) gives the farm grain and the pasture wool
  (`data/content.toml`:236 and :245). Its output is `A * f * L^(1 - alpha)` of that good alone.
- The one output is read in 59 places in 26 files of the core's source (`grep -c method_out`), and the sector's
  good in 29 places in 16 files. Among them: what a works earns at the month's prices (`econ.rs`:630 and
  :647-648), what a new works expects to earn on a site (`firms.rs`:149-159), the year's review of a works
  (`works.rs`:243), the land's bid for a square (`land.rs`:149 and :172), the record (`record.rs`:1035), and in
  the viewer the firm's card and the live tables.

**Why that is not enough.** Every real ore makes joint products, so this is met the moment any content comes
from matter (the verdict, edge 2). It is met sooner by hand: the pasture cannot give mutton, so food is grain
alone; the gasworks' coke is netted out of its coal; oil cannot be refined into its fractions. Matter's measure
of what is lost by pricing a joint product as if it were the whole: wool priced as the whole sheep comes to 84
hours a kilogram, 19 to 32 times the game's.

**The interface.**

- A method is run at a level, a *run*. A run takes its inputs, heat and labour, and gives a list of outputs,
  each a good and its yield a run. Plant is counted per run a month. A sector's card likewise lists its outputs
  with their yields per unit of its Cobb-Douglas output.
- Today every list has one entry with a yield of 1, so a run is a unit of the one good, and every number reads
  as it did. In Rust the one index a method (`Vec<usize>`, a list with one number for each method) becomes a
  list of pairs for each method, good and yield.
- The first output is the method's *named* output: the good its works are called after in the news, on the
  card and in the pictures. Words and pictures read the named output; anything that values a run reads all of
  them.
- Anything that values a run reads it through one function: the run's *revenue*, the sum over its outputs of
  yield times what the good fetches there (its price less the carriage to market). For one output of yield 1
  this is the same number to the last digit as today's price less carriage, so the game's golden hashes stay.
- The card keeps `output = "wool"` and gains `outputs = { wool = 1.0, mutton = 0.5 }`. A content with more than
  one output on any method or sector is refused by the run, with a message naming interface 2, until step 5's
  market is switched on. Refused, rather than run wrong.

**Which step, which piece, what it must show.** Step 4, in the piece that reads the sectors from the content
(roles, part 2), since that piece rewrites the sector cards and the readers of `sector_good` anyway, and the
readers of `method_out` are the same kind of line. One piece of three to five hours, and it must show:

- the game's golden hashes kept on both starts, and 0 facts differing on the gate's areas;
- a test content in which a smelter turns chalcopyrite into copper and sulphur at their weights, and a pasture
  gives wool and mutton, read into the type with each yield where it belongs, and the books counting each
  output's make;
- the same content refused by a run under today's market, with the message;
- the record gains the list in step 5's first piece, the one that lets a game hold a list longer than one: while
  two outputs are refused, a run file could only write the named output a second time, and the viewer already
  reads `out` and `good` as the named output. (This page said at first that the record writes the list in this
  piece, moving the run file's hash once; roles part 2 chose otherwise, for that reason.)

M2, matter's physical units for the game's goods (each good's mass a unit), is what lets a yield be written from
chemistry: with masses, chalcopyrite's two yields are read from its formula and not chosen.

**What was built (roles part 2, 11 December 2026).** Each method and each sector has its list,
`Content::method_outputs` and `Content::sector_outputs` (in Rust a list of pairs, a good's number and its yield),
the named output first and the rest by name. `method_out` and `sector_good` stay as the named output, for words,
pictures and names. A card may say `outputs = { wool = 1.0, mutton = 0.5 }`; one that says nothing has its
named output at a yield of 1, and no line of `data/content.toml` changed. A list that leaves out the named output,
or gives a yield of nought or less, is refused when the content is read. `content::revenue` values a run, and
every place that valued one by its good's price reads it: the works' month and their choice of site, the land's
bid for a square and its hiring, the mines' review, the weather's loss of rent, the machines' gain, the books'
value and the opening trades. The land's carriage of a run (`State::ex_tau`) is each output's carriage times its
yield. Every count of what was made reads each yield times the runs, and every question of which works make a
good reads any of their outputs. A content in which anything makes two goods is refused when a game is made
from it (`content::one_output_each`, read by `tree::files`), and `tests/outputs.rs` holds the sheep at the type
level, the refusal, and the revenue of one output to the last bit. What still reads the named output where a
co-product would count, a good's glut and its trade (the mines' review, `mines::merchants_take`, the families'
depth of a market), waits for interface 2, which says what a market does with goods made together. The game's
golden hashes did not move.

**If it is left until after step 5.** Step 5 builds plants whose size, whose project and whose closing are all
reckoned in units of one good a month. Each of those becomes a rewrite, on top of today's 88 readers, and the
plants' record and chronicle with them. Generated content (matter's M3 to M6) cannot begin at all.

## 2. A market that prices co-products and rations a full site

**What the core does today.**

- **Each good's price follows its own stock.** At the month's end every good in every town moves by how far
  the merchants' stock stands from their target and by the month's imbalance of asking against arriving
  (`econ.rs`:1535-1565, `prices::mark`). This part of the interface is there already.
- **A price cannot fall below a twentieth of the base.** The floor is `price_floor` 0.05 times the good's base
  price, riding on the cost of living (`params.rs`:646, `longrun.rs`:159-164). A good in surplus stops there,
  and the merchants go on holding it.
- **A glut of a works' one good puts it on short time.** Merchants take a works' make only while their stock of
  its good is short of `glut_months` of sales (`prices::merchants_take`, `prices.rs`:368-374), and the works
  hires for what they take.
- **Only a good that does not keep is thrown away.** Electricity and care (`stock_months = 0`,
  `content.rs`:96-101) are lost at the month's end if unsold. Nothing else is ever thrown away.
- **A works chooses on its one good.** Entry ranks sites by the margin of the one good (`firms.rs`:149-159), and
  the month's work follows that margin through a sigmoid (`econ.rs`:647-648 and the demand for hands after it).
- **A full site is rationed by rules of room, not by rent.** A works may stand on a square that is under nine
  tenths built over (`firms::can_stand`, `firms.rs`:178), grows until it takes `cell_limit` 0.8 of its square
  and then throws off sister works, and each trade in each town has a year's room of `year_room` 0.15 of its
  monthly trade (`works.rs`:15-23, :146-148). The rent a works offers is the farm's rent times 1.25 times its
  ground (`firms.rs`:161), not a bid from its own margin. Works take their ground off the top before the farms,
  pastures and woods bid for the rest (`land.rs`, `update_land_use`).
- **The land sectors do have a rent market.** Farms, pastures, woods and pits bid for each square, and the
  square is shared by a logit (a rule that gives the higher bidder more, not all) of those bids (`land.rs`:137-190
  and `update_land_use`). A working's deposit goes to the first pit head that reaches it, and its royalty is
  what is left after costs (`mines.rs`, parts A, B and D).

**Why that is not enough.** Matter's bench ran a market of the game's kind on its menu (`matter-core.md`, "The
market"):

- a market that sets each good's price from the cost of its own works has no cost to follow for a co-product;
- without credit for by-products the co-products' prices decay to nought, and with credit they chase each other;
- in 300 rounds no co-product's price came within 1 per cent of the right one, and the weighted price error at
  the end was 0.78 to 0.93;
- by-products made beyond use rose from 60 goods in 1850 to 247 in 2000, priced at 1.2 to 7.5 per cent of all
  hours where their true price is nought.

A full deposit whose next maker is abroad had no rent signal under a Ricardian rule. A rent bid by the works
that want the site would give one. In the game: sulphur in surplus would sit at its floor and be stocked for
ever, and its glut would put the copper works on short time, which is the wrong works.

**The interface.** Four rules, each in plain words:

- **A works values a run at its whole revenue** (interface 1's one function). It runs, grows and is founded on
  that.
- **Each co-product's price follows its own excess demand,** as every price does now, **and may fall to
  nought.** For a good that is made jointly the floor is nought, or the price abroad less freight where ships
  take it (interface 3), not a twentieth of its base.
- **What nobody takes of a co-product is thrown away at the works,** neither stocked nor a cause of short time.
  The merchants take each output as far as they will. The works' month follows the margin of its run at the
  prices of what was taken. So a copper works goes on short time only when copper and the sulphur that sells
  no longer pay for the run.
- **A full site goes to the works that bid most for it.** A site is a square's ground, a deposit's reach or a
  stand of forest. Each works that wants it bids a rent up to what a unit of ground is worth to it (its margin,
  less a normal return on its plant). The works join the auction the farms already hold, by the same logit,
  instead of taking their ground off the top. The rules of room (`can_stand`'s nine tenths, `cell_limit`,
  sister works, `year_room`) go. The logit stays, and its cost is said out loud: matter measured that it is
  what lets such a market settle (7 of 7 decades at the game's width of 0.25, 0 of 7 at none), at 6 per cent
  more hours than the cheapest ways.

**When, from the route** ([matter-route.md](https://github.com/wilsoniumite/isostate/blob/v0.6.0/docs/designs/matter-route.md), "When"). The rules for co-products do not wait
for step 5:

- **First, the probe of joint products, in matter's crate.** The core's own rule of stock and price is copied
  into matter's bench and run on copper and sulphur, wool and mutton, the refinery's split and a full deposit.
  Its pass mark is written before it runs. It touches no core file.
- **Then, by early January, the rules go into the core behind a switch** born off, so that no golden hash
  moves. They are tried on the game's own joint products: the gasworks' coke, which the content nets out of its
  coal today, and a pasture's mutton. Each co-product must be steady within a tenth inside 36 months. While the
  switch is on, a content with two outputs on a method or a sector is no longer refused (interface 1).

The probe and that trial are one of the two points that can stop matter's move ([matter-route.md](https://github.com/wilsoniumite/isostate/blob/v0.6.0/docs/designs/matter-route.md),
"When"). A chain that will not settle can be netted into one row, as the gasworks' coke is today.

**Which step, which piece, what it must show.** Step 5: this is the market of plants. Its design study (three
designs and a judge) takes the four rules as binding, and every design must say how it meets them. The three
rules for co-products are in the core by then, behind their switch; the full site's auction, which replaces
the rules of room, is step 5's own and comes first in its building, behind a switch born off. Together they
must show, on a test island laid by a content overlay:

- *copper and sulphur.* A smelter makes both and little sulphur is wanted. Sulphur's price falls to nought and
  stays there, the surplus is thrown away (the books: made equals sold, plus thrown away, plus the change in
  stock), and copper's price settles where the smelter covers its whole cost on copper alone. Add an acid works
  that buys sulphur: sulphur's price rises above nought and copper's falls. That shift is the joint product's
  split, found by the market;
- *wool and mutton.* A pasture gives both, and mutton serves food beside grain. As mutton is wanted more, wool's
  price falls, and the pasture's bid for land reads both;
- *the refinery's split.* A method with fixed shares of three outputs, when the demand for one rises: the other
  two fall toward nought, rather than the refinery being cut back;
- *a full site.* A deposit wanted by three works goes to the highest bidder, at a rent near what the second
  could pay, and no rule of room is read;
- the gate's islands on both starts with the switch on: no run fails and no money is lost.

**What was built (15 December 2026).** The three rules for co-products are in the core behind `joint.enabled`, born
off ([../rules/joint.md](../rules/joint.md)): a good made together has a floor of a millionth of its base (nought
cannot be stepped from), the merchants take each output on its own stock and throw the rest away where it was made,
on the land as on works, and the price step reads what was offered. A pit with two outputs is still refused. Off,
and on with the game's content, the run is the game's to the byte. The trial world (`data/worlds/joint/`, the
gasworks' coke and the pasture's mutton) met the route's bar, every year within a tenth, in 4 runs of 16 for coke
and none for mutton; but its co-products missed the band in 1.8% and 3.0% of island-years, against 19.6% and 9.4%
for the game's own pairs gas and coal, wool and grain, and its misses are the yearly review's teeth and the
harvest. The full site's auction is still step 5's.

**If it is left until after step 5.** Step 5 rewrites who invests, how much and where (its outline). If its
plants are sized and sited on one good's price, by rules of room, the market for co-products and the rent
auction each rewrite that decision a second time, which is what step 5's own outline warns against ("built
apart, that decision and its numbers would be written twice"). And the price floor of a twentieth stays on the
gauge as a number chosen by hand.

## 3. A price abroad for goods that can be traded, never for land

**What the core does today.**

- **No good crosses the sea.** Ideas come by sea (`abroad.rs`, `data/abroad.toml`), and at landfall so do settlers
  (`immigration.rs`, the living abroad 1.5 baskets a head, growing 1 per cent a year from 1820, :53-64).
  Before ideas, "nothing but people crossed the sea" (`docs/rules/abroad.md`:21). The settled island is von
  Thünen's isolated state, and "it stays alone" (the same page).
- **A ceiling stands in for a price abroad.** Every good's price is held under 40 times its base price, riding
  on the cost of living and the wage (`params.rs`:650, `longrun.rs`:151-156). A good nobody makes sits there:
  electricity, oil and care open at their ceilings (`opens_dear`). At the ceiling nothing arrives. The buyers
  go short.
- **Land, deposits and forest have rents, and none can explode.** Land is shared by bids, with the wild's bid
  (`land_fixed_cost` times the wage) as its floor (`land.rs`, `update_land_use`). A deposit's royalty is what is
  left of the sale after costs (`mines.rs`, part B). Rents stay finite because no demand is fixed: a household
  whose budget is below the bare living cuts every need in proportion (`econ::les`, `econ.rs`:122-136), and it
  shifts between goods within a need.
- **The bypass is the one way that counts its land in its price,** at 25 years' purchase of the rent of 2 per
  cent of each square it crosses (`highways.rs`:838, `params.rs`:483). Railways and canals take their ground
  for nothing.

**Why that is not enough.** Matter's first edge, the most dangerous: a closed region with fixed demand has no
equilibrium. On the played area of seed 22, copper binds from 2000 and the rents climb to 10¹⁶⁰ hours by 2050.
A backstop abroad for ore holds the run to 2040, and then the land, which had none, explodes. Without oil, the
hours of air carriage go to infinity from 1950. The game is safe today, but for the wrong reason: a hand-set
ceiling and floor (two numbers on the gauge) at which goods neither arrive nor leave. Once content comes from
the crust, every element worked from deposits takes goods down when its deposits are gone (silicon 261 goods of
2,353), and the ceiling is the only thing standing between the island and a price without end.

**The interface, as the route decided it** (11 December; [matter-route.md](https://github.com/wilsoniumite/isostate/blob/v0.6.0/docs/designs/matter-route.md), "Decided, with
reasons"). Until then this page asked for a price abroad for every input nobody makes, land included, with the
living abroad as land's price. That changed because a price abroad on land would cap the rents of land and
sites, and those rents are what the cost recursion is for. Now:

- **Every good that can be traded has a price abroad,** a path by year, in the world's table: the table that
  already holds each idea's year abroad (`data/abroad.toml`, and history's table, `data/abroad_history.toml`,
  on main since step 4's first stage landed, asleep). It is counted in the units the ceiling rides on today,
  so that it keeps its meaning as money's value drifts.
- **The settled island stays alone by default,** as the game's name says, and trade abroad is a setting of the
  start. Alone, no ship carries goods, and the price abroad is the price at which the buyer goes without:
  today's ceiling, made explicit, read from history and not set at 40 times the base. With ships (at landfall,
  or by the setting), goods come in at the price abroad plus freight and go out at the price abroad less
  freight, which is then a co-product's floor.
- **Land and sites have no price abroad.** A square, a deposit's reach and a stand of forest are rationed by
  rent and never capped.
- **Demand by need keeps those rents finite** (interface 4). Households can go without, as `econ::les` already
  lets them, so no demand is fixed, and a closed region with no fixed demand does not need a cap on its land.
  Matter's land exploded because its demand was fixed.

**Which step, which piece, what it must show.** Step 5, in the piece its outline already names: "the door abroad
at the world's price as a ceiling and a floor". This page adds two things to it. The floor must be allowed to be
nought for a good nobody abroad takes. The door covers every good that can be traded, and no land or site.
Born off, its first form changes no number: each good's price abroad is today's ceiling, and every reader of
`longrun::ceiling` reads the price abroad instead. It must show:

- a test island on which the only deposit of copper is worked out. Copper's price rises to its price abroad and
  stops; the works that use it carry on (with ships) or go without (alone). The rents of land stay finite with
  no cap on them;
- the same on the settled start with no ships: the price stops at the price of going without, and no run fails;
- the gate's islands on both starts: no run fails.

Step 3 carries the same rule for the ground a way takes. A way's card prices the land under it at that land's
rent, as the bypass counts it now, so that a railway and a canal pay for theirs too.

**If it is left until after step 5.** Step 5 balances its plants against a market whose top is a ceiling of 40
times a base price of 1750. Each plant's size and each project's return would be read on that ceiling, then
read again on the price abroad. Matter's runs say what happens to a deep tree with no backstop: it breaks.

## 4. Demand by need

**What the core does today.**

- **The households already buy needs.** Households and landlords buy needs (food, fuel and light, shelter,
  clothing and the rest), each met by every good that has a property for it, shared by a logit of the price of
  a unit of the need (`econ::service_mix_widths`, `econ.rs`:67-99; the properties in `data/content.toml`,
  `[services.props]` and each `[services.change.props]`). The budget is split by a linear expenditure system
  over a bare living (`econ::les`), and leans with income (`engel.rs`). A works' heat is a need of the same kind,
  met by any fuel (`econ::heat_mix`, :101). In form, this is the interface already.
- **Some needs have one way in the content.** Food is grain alone (beer and grain share drink and groceries),
  comfort is services alone, care is care alone (`data/content.toml`:137, :149, :200).
- **Some demand names a good in code.** A railway's bill is rails, timber and stone a square
  (`rail.rs`:33-35, `railways.rs`:130-132). Roads, trunk roads, crossings and courses ask for stone (12 places:
  `roads.rs`:334, `highways.rs`:562, `crossings.rs`:1269 and others). The land's machines are machinery and
  rails (`econ.rs`:192-193 and :433-434, `machines.rs`:239 and :308). The gauge's new counter, built on step 4's
  branch `night/g-roles-1`, counts 147 places in the rules' code naming 20 of the content's 30 goods. Most of
  them only read, but these ask.
- **A method's inputs are fixed amounts of named goods** (`m_in`). That is right as it is: a method is one way,
  and the choice between methods is the choice between ways.

**Why that is not enough.** In matter the basket and the inventions needed copper in fixed amounts, and air
carriage needed oil. When either could not be had, its price had nowhere to go but up, without end. Matter's
cure is demand for needs and services, each with several ways, never for one product (the verdict, edge 1).
The game's households are close. What is left is demand outside any need: the ways' bills, the land's
machines, and later the plants' plant. Each is a good named in code, which no world with other goods can change
(`docs/worlds/for-the-core.md`), and which a generated content of hundreds of goods would have to rewrite.

**The interface.**

- Every final demand is for a need named in the content, met by any good or way with a property for it, by a
  logit: the households' and landlords' baskets, and the state's.
- Every other demand is a method's inputs, and substitution between inputs is the choice between methods. A way
  of carrying (a lane, a road, a canal, a railway) is such a method: its bill is on its card, as data.
- No rule's code names a good in order to ask for it.
- A need may have one way for a time, as care has, but the content's check says so: a need with a single way
  is listed, with the reason.
- A household that cannot afford a need goes short (`econ::les` already does), so going without is always a way.
  That is what keeps the rents of land and sites finite with no price abroad on them (interface 3).

**Which step, which piece, what it must show.**

- *Step 3, ways as data:* each way's bill on its card: rails, timber and stone a square for the railway, stone
  for the roads, clay for the canals. The code then reads the card. What it must show: no `gi("rails")` or
  `gi("stone")` left in the ways' code, the game's golden hashes kept, and a test content that builds a railway
  of iron rails (no steel in the content) with no change of code.
- *Step 4, the land's rungs (its stage 4):* the land's machinery and rails per unit move to the uses' cards. A
  good that an idea brings comes in as a way of meeting a need or as a method's input, never as a demand of its
  own.
- *Step 5:* a plant's plant is its method's capital, as data. The design study says how the state's demand
  (schools, the university's rooms, the ways it builds) is a need.
- *The test with matter's case:* wool and mutton, with mutton a second way to food. On a test island whose
  grain fails, food shifts to mutton, the price of food rises and stops, and no run fails.

**If it is left until after step 5.** Step 5 adds the plants' own demand, and a market for capital that buys
plant. If those name goods in code, the counter rises where every step is meant to lower it, and generated
content must rewrite each place.

## Where step 4's pieces in flight meet the four

Step 4's first chain, `night/g-batch-core-general` (`night/g-rules-once`, `-port-tables`, `-roles-1` and
`-clock-1-causes`), landed on main on 11 December (f1548637), with stage 1 asleep behind `tree.causes`. None
of it undid an interface. Of the pieces in flight now, one carries interface 1 whole, and two later stages
should change a line each.

Landed:

- **rules-once** (each rule says its own switch beside its settings). It does not touch the four. Each interface
  will be born off behind a switch declared in its way.
- **port-tables** (the sixteen goods' decay and opening stock on their cards). It meets interfaces 2 and 3: a
  good's card is where its floor and its price abroad can say they differ from the rule's.
- **roles-1** (each sector's card says its display class and whether it digs). It keeps `good = "wool"`, one good
  a sector, and reads it as before. Its counter of goods named in code is the measure of interface 4: step 3's
  and step 4's pieces should each lower it.
- **clock-1-causes** (ideas found by their causes, behind `tree.causes`). History's table abroad,
  `data/abroad_history.toml`, with its parts `[idea]` and `[use]`, is the form a `[price]` part fits for
  interface 3: a price for each good that can be traded, none for land. Nothing to change.

In flight, or not built:

- **roles, part 2** (`night/g-roles-2`, landed on 11 December in `night/g-batch-clock-next`: the rest of the sectors read from the content). **It carries
  interface 1:** each method and sector gets a list of outputs, one long today, every place that values a run
  reads its revenue through one function, and a content with two outputs is refused. No switch is needed,
  since nothing in the game moves.
- **Stage 2** (readiness a head on one base per good, not built) counts the make of goods, "never its use" (the
  study's verdict, 2.5). With free disposal a thrown-away co-product would count as made, and a copper smelter
  dumping sulphur would teach the island sulphuric acid. **Stage 2 should count the make that is kept: made,
  less thrown away.** It is a line in its rule, and it changes nothing while no method has two outputs. Once
  interface 2's switch comes in, by early January, that line has something to read.
- **Stage 5, history's book** (`night/g-clock-5-book`, landed asleep on 11 December in `night/g-batch-clock-next`). It carries none of the four, and names no good
  in code for the state's demand, which is step 5's to make a need (interface 4).
- **Stage 6, husbandry bought where it pays** (`night/g-clock-6-husbandry`, landed asleep on 11 December in `night/g-batch-clock-next`; it reads the ground through `econ::sector_revenue`, which roles part 2 values through `content::revenue`). It reads what a farm's
  and a pasture's ground earns. **It should read that through the sector's revenue (roles part 2's function,
  or one written beside it if part 2 has not landed)**, so that a pasture's mutton counts when it comes, as it
  will in interface 2's trial.
- **Stage 4, the land's rungs** (not built) is where the land machines' machinery and rails leave the code
  (interface 4, above).

On step 3's side, two of matter's own next pieces meet the four, both built in the core beside the order: M2's
physical units (`night/g-matter-m2-units`, in flight) write a co-product's yields from chemistry (interface 1),
and M1's card of structures, after the rail chain (`night/g-rail-*`) lands, is the first card whose prices come
from outside the island's markets (interface 3: it must read the price abroad for a material the island does not
make).

The route adds one thing to step 4 that is not among the four: the task margin, each method's labour by class
of task, keyed to kinds of process and not to method names ([matter-route.md](https://github.com/wilsoniumite/isostate/blob/v0.6.0/docs/designs/matter-route.md), "The task
margin"). It meets the roles pieces where they stop. Roles takes sector names out of the rules' code, but the
tasks' table (`data/tasks.toml`) still names its methods and sectors, as data naming data. The task margin is
what takes those names away: the classes are read from a method's kind of process, so a method the table never
named still has its tasks.

## Where each sits in the order

| interface | beside the order (the route) | step 3, ways as data | step 4, knowledge and the clock | step 5, capital as plants |
|---|---|---|---|---|
| 1. several outputs | | (M2's units write the yields) | the type and the run's revenue: roles part 2, in flight | the plants are sized in runs |
| 2. co-products and full sites | the probe in matter's crate; then the rules for co-products behind a switch, by early January | | stage 2 counts make kept; stage 6 reads revenue | the full site's auction; the market of plants on the co-product rules |
| 3. a price abroad for traded goods | | a way pays for its ground at its rent | the world's table takes prices | the door abroad for goods that can be traded; land and sites by rent; alone by default |
| 4. demand by need | | the ways' bills on their cards | the land machines' bills on the uses' cards | a plant's plant as data; the state's needs |

Step 5's planned move is also matter's content move ([matter-route.md](https://github.com/wilsoniumite/isostate/blob/v0.6.0/docs/designs/matter-route.md), "When"): the game's
content becomes today's 30 goods compiled from matter, so every island moves once, with all four interfaces in
the shape the core then has.

## What this page does not decide

- **How a co-product's price is found within a month.** Matter measured that following costs does not find it.
  The route's study found that the textbook rule settles on matter's bench (each price moves on its own excess
  demand, each works decides on its whole revenue), and the probe tries the core's own rule before anything is
  built. Step 5's three designs each propose a rule, and the four tests above judge them.
- **The price abroad's numbers.** Each good's path by year is history's, read with its source like the ideas'
  years, and none is chosen to make an island come out right.
- **Whether the settled island ever trades.** It stays alone by default, as the route decided, and trade abroad
  is a setting. The interface only makes the price at which it goes without a number that is read, not set.
- **The spatial recursion** (a good's price at a site is the lower of making it there and hauling it in), which
  the verdict recommends as matter's next proof of concept. It is not asked for yet. The route puts a line in
  step 5's brief that answers it in the core's own terms: the core's trade between towns is the spatial price
  system.
