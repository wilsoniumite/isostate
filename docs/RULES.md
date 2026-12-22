# The rules of a new game

*17 December 2026, read from the code after the day's deletions. A new game is `params::default_params()` (crates/isostate-core/src/params.rs), the Matter content (`tree::content`, data/matter/*.toml, laid on stage 0 of data/content.toml) and, on the landing start, `landfall::landfall` (landfall.rs:84-90), which turns on `frontier` and `immigration` (it also set `longrun.freight_from` to 1750 until 21 December 2026, when carting became hands at the wage). Paths are under crates/isostate-core/src/ unless they start with data/. Nothing was built or run to write this page.*

## At a glance

- **Rules running: 40 of the 45** that `params::RULES` lists (params.rs:551), on the settled start. Off: `frontier`, `immigration`, `joint`, `carriage`; `start` is the choice of start, not a rule. Of the 40, 8 only watch or keep records and move nothing: `chronicle`, `accounts`, `gauges`, `linked`, `pay`, `traffic`, `squares`, `rail_course` (`ways`); `reckoning` watched until 19 December 2026, and the works' plans read it now. About fifteen more mechanisms run with no table of their own, on the plain fields at the top of `Params`; they have rows below.
- **Numbers picked by hand: about 350** (365 on 17 December; `who_works` lost three on 18 December; on 19 December `husbandry_boost` went and `farm_mach_boost` was read from a source; on 20 December the month's line took fifteen and brought two: gone the operating rate's margin and band, the works' crumb, the hurdle's tripling (three), `SPELL` and `SITE_USE`, the year's room and its two shares, the port's doubling (three), and the rate, now given; come the line's `SETTLED` and `PASSES`, a search's bounds; on 21 December the search went with those two, and the month played once brought `BASIS` and `HOME_STEP`, the works `PLANT_YEARS` and `WORN_OUT`, and the households' floor `FLOOR_WIDTH`; the same day `entry_K_frac` went and the least sizes brought `shop_hands` and `factory_hands`, a rule from a source; on 22 December what the land grows went onto the month's line and brought five, each a search's or a reading's fineness: `RISE`, `AT`, `WALL`, `LADDER` and `SHORT_NONE`). Counted as: 69 plain numbers at the top of `Params` that a new game reads (params.rs:778-865, the two news detectors left out); 161 numbers in the tables of the 31 rules that move the game (`Default`/`game()`; the land maker's own numbers left out, as world making); 91 named `const`s in those rules' modules that set behaviour (indexes, unit conversions and drawing left out); and about 55 bare numbers written into rule code (the ones named in the tables below). Some of these carry a written source (the life table, births, the freight pence, the university and berth tables, the bridge spans); they are counted too. Content data (Matter's 113 discovery thresholds, the needs' shares in data/content.toml) is not counted.
- **Calendar years that change behaviour: 12 places on the settled start, 13 on the landing.** Counted as each place in rule code or rule data where the year of the calendar, not a cause, decides what happens: nine single years (1792 and 1877 count as one rule), two dated tables, and one trend by the year. The list is at the foot of the page.

Grades: **true** = a cause that holds for any good, town or person, numbers from a source or physics; **half** = a real cause with a shape or a number picked by hand carrying weight; **made up** = a cap, a fixed share, a smoothing, a named special case or a date in place of a cause; **given** = the state of 1750 taken from history with its source, as the game's opening and not a rule of its running ([designs/given.md](designs/given.md)).

## Goods and knowledge

| Rule, file | Cause | Grade | Numbers picked by hand |
|---|---|---|---|
| Content laid: `tree`, tree.rs:849 | the Matter world: 221 goods, 242 methods, 8 sectors (data/matter/content.toml, written by `cargo run -p isostate-matter -- compile`) | half | `GAME_STAGE` 6 (tree.rs:40); `canal_stone` 0.35 (tree.rs:113); every number chosen for the goods themselves is listed in [designs/goods-choices.md](designs/goods-choices.md); a second way to one of the tree's goods from matter's rows: oil from crude (1860) and gas from a gas field beside coal's, lamp oil a household's ware (goods-choices.md, "The other ways"), the still's heat from coal picked by hand |
| Steel fixes, content.rs:1016-1059 | a converter costs what its steel can carry | made up | plant × 0.3, a steel rail worth 3 iron rails, five thresholds 2.8M/90k/3.3M/350k/150k; laid on stage 0, and the Matter world lays its own `bessemer` card over it |
| Discovery, tech.rs (`discovery`, `ready`) | history's schedule: no idea before history's year, then found once its parents are known and the goods of its practice are made in the region | half | history's years read (`data/abroad_history.toml`, else matter's row, the export's `[history]`); parents read from history, each with its source (choices.toml, `[[idea]]`); `discovery_rate` 0.18 a year once ready, read off the band of the first adopters in the adoption lags of 31 technologies (designs/schedule.md); "in use" is more than a crumb made in the year, the crumb picked by hand; know 0.25 in the finding town picked by hand. `tree.pace` 0 moves every year at once. No counts: matter's 8,000 and 15,000 loads, the tree's years of 1750's making and science's lag of 27.69 years went on 19 December 2026 |
| Diffusion, tech.rs:226-247 | knowledge spreads by contact | half | `diffusion_rate` 0.3, `diffusion_dist` 35, weight 0.7 on contact |
| Learning by doing, firms.rs | experience curves | half | capped at `learn_cap` 4 |
| Ideas found by causes: `tree.causes` on (params.rs:898) | no idea has a year before which it cannot be found | true | every `found_after` unlaid (tree.rs, `lay_all`; tasks.rs:476) |
| Machines, machines.rs | machines bought where they pay, better with steel poured | half | `adopt_span` 6, `life_months` 96, `quality_Q0` 1M, `quality_b` 0.6, `quality_cap` 4, `quarry_reach` 1, `quarry_input` 0.001, `inherit` 0.5; mine and farm boosts `pump_input` 0.0004, `pump_boost` 2, `wagon_input` 0.002, `wagon_boost` 0.6, `farm_mach_input` 0.0004 (`farm_mach_boost` 0.6467 is read at both ends of q, machines.md), `tools_boost` 0.5, `tools_scale` 0.01 |
| Machines' ceiling ramp, machines.rs:105-119 | none: a date | made up | +0.1 a year from 1901 to 9 in 1950 |
| Machines for tasks with rungs: `tasks`, `tasks.rungs` on (params.rs:903) | a machine takes a task when cheaper than hands | half | five fixed classes (`K` 5, tasks.rs:77); `adopt_years` 8, `dial` 1; `ladder::USE` 0.02 |
| Harvest, harvest.rs | weather | half | `island_sd` 0.05, `district_sd` 0.05, `reach` 30, pasture 0.4, `foreseen` 0.5, `dearth_rise` 0.15; `LEAN_Z` 0.5, `LEAN_YEARS` 3, `DEARTH_QUIET` 3; news at z 1.8 / 2.3 |
| Woods, woods.rs, land.rs | woods regrow and are managed | half | `forest_capacity` 1,635,448 loads, `forest_regrow` 0.12, `clearing_timber` 3000, managed `regrow` 3 |
| Mines, mines.rs | deposits, depth, haulage; every ore dug by a mine on its ground (goods.md, piece 4) | half | a new mine's A from the iron mine's measured 1750 and its alpha the iron mine's (export.rs, `mine_of`); every ground but coal on iron's scale and floor; `reach` 2, `haul` 0.05, `sink` 40, `open_at` 10, `idle_years` 10, `memory` 0.3, `year_room` 0.15, `reserve` 2e7, 8000 hands a cell, `CELL_LIMIT` 0.5 of a cell, `FIRST_ROUNDS` 3 |
| Fish, fish.rs, mines.rs ([fish.md](rules/fish.md)) | the water holds so many fish, and a stock fished hard gives less the year after | made up | every number: `BOAT_REACH` 5 squares, `SEA_T_KM2` 48, `RIVER_T_KM2` 30, `RIVER_WIDTH_M` 4, `REGROW` 0.51, `LEAST_STOCK` 0.02; the landing's A from the iron mine's measured 1750 |
| Crops from the climate, crop_climate.rs (matter), landcells.rs, globeland.rs ([land.md](rules/land.md)) | each crop grows where its year fits it, by FAO's EcoCrop | half | `NIGHT_BELOW_MEAN_C` 5; each cereal yields wheat's grain where it fits as well; the fibres' yields (goods-choices.md, "Crops") |
| Surveys, market_news.rs:213-260, prospect.rs | prospecting | half | one test a town a month; every sector whose field is a ground; score divisor 10; depth bands 50/150/300 m (prospect.rs); a test proves a seam whose top is within its town's reach: rods 183 m, deep boring 548 m, cable tool 2,251 m, each history's with its source (market_news.rs, `MarketNewsParams::reach`; rules/market-news.md); `COAL_FLOOR` 0.18, `ORE_FLOOR` 0.15 |
| The land, landform.rs, globeland.rs | a region of a made planet | true | the land maker's own numbers (not counted here) |

## Prices and trade

| Rule, file | Cause | Grade | Numbers picked by hand |
|---|---|---|---|
| The month's line: `line`, line.rs, line/sweep.rs, econ.rs (20 December 2026; played as one sweep since 21 December 2026) | a made good costs what the last way needed costs: a works here at its run, brought, the shelf, by hand, or the next works to be built. The month is played once: every way costed from what its maker reckons it pays, each good found once from the households' goods back to the raw, a month at home's price moved once | true in form | the rate, given at 10% a year ([designs/given.md](designs/given.md)); `BASIS` a third, the share of the way a works' reckoning of what it pays moves to each month's price, and `HOME_STEP` 0.15, the share of its step a month at home's price takes: both picked by hand (21 December 2026); `HOME_HELD` a thousandth and `HOME_REACH` a thousandfold, bounds. `SETTLED` and `PASSES` went with the search on 21 December 2026 |
| No price without a maker: `priced`, prices.rs ([rules/prices.md](rules/prices.md), item 5; the maker's own needs since 21 December 2026) | a good that nobody in a town can make, bring or holds has no price there, and nobody asks for it or founds a works that needs it; a maker is a method known or a hand that can get every good of its run and its plant, found by taking away those that cannot until none goes | true | none (`KNOWN` 0.02 is entry's) |
| A burner burns what is to be had: econ.rs (`heat_mix_had`), line.rs (`fuels_had`), prices.rs (`open_new`), 21 December 2026 ([rules/prices.md](rules/prices.md), item 8) | a furnace is fired on the fuels its town gets: each fuel in a burner's mix is counted by the share of what the town asked of it that the town has lately got, and a made fuel newly priced opens at none; a quoted price that is the cost of a works not yet built does not say that none comes | half: true in its cause, and it stands in for the scarce good's price in one use (supply.md, piece 4, step 2) | none of its own (`LAND_LEARN` 0.3 is the row below's; `heat_theta` 0.2 is the mix's) |
| What a town's works expect of the land's goods: line.rs (`land_share`, 21 December 2026) | a works expects of a good the land gives the share its town has lately got of what it asked, not last month's alone | half | `LAND_LEARN` 0.3, the weight a works' own fill gives its last month (econ.rs `f_fill`), picked by hand |
| What the land grows, on the month's line: `line::land`, line/land.rs, line/sweep.rs, line.rs (`kitchen`), econ.rs (22 December 2026; [rules/prices.md](rules/prices.md), "What the land grows") | grain, wool, fodder, flax, hemp and cotton cost what the last step of the land's own slope needed costs, with its hands come, the same month in every town a load can reach; no step stands dearer than a load kept from last month is worth; a short shelf is the kitchens' to pay for, at a price of their own; a shelf's surplus is another town's to fetch, on a ladder by the months its loads would wait | half: true in its cause where a shelf holds stock; where it is bare, the land's reach stands in for a bound the game lacks (an ask that reads no price has neither a purse nor a worth), until the made goods' half of supply's piece 4, and on the long runs it is the price rule in a quarter of grain's town-months after 1950 on planet 7; a glut sheds none of the land's hands, and a town's buying can run away with what its merchants may owe (backlog, Small pieces) | five, each a search's or a reading's fineness: `RISE` 2%, 6% and 25% a step; `AT`, eight points from 1.05 to 20 times the price that keeps the land's hands; `WALL` 0.01; `LADDER` 24 months; `SHORT_NONE` 0.05. The reach has none of its own (each good's `decay` and the given rate) |
| Merchants' prices of what is felled, dug or caught: `prices`, prices.rs, econ.rs | merchants raise prices as shelves thin | made up in form | `markup` 0.5, the pits' glut brake 4 to 8 months, a crumb of a unit `UNIT_CRUMB` 0.01 read as nothing; `price_speed` 0.03, `price_flow` 0.08, target stock `price_target_months` 2; each move within `MAX_STEP` ±0.12 in logs a month (prices.rs:41); made goods are the line's since 20 December 2026 |
| Goods that spoil not stocked, prices.rs:180 | services and town gas cannot be kept | true | cut at `SPOILS` 0.1 a month |
| Ceiling and floor, longrun.rs | none: a numeric guard | made up | `price_ceiling` 40×, `price_floor` 0.05× the base; the ceiling rides on the higher of the cost of living and the wage scale, the floor on the cost of living, over `anchor_years` 5 (longrun.rs:122-140) |
| Wage search, econ.rs, longrun.rs:39-40 | the labour market clears | half | within half to twice last month's; `WAGE_LO` 0.02, `WAGE_HI` 500 × the higher of the anchor and the wage scale (longrun.rs:144) |
| Carting in hands, carriage.rs | carriage costs hands | half | `carriage.hands` 0.0033 hands a month a unit of weight (18.1 kg) over a cell (2 km), picked by hand (the old coin over 1750's wage); the sources give 0.00096, a day's wage a ton-mile (Bogart and others, multi-modal model, Table 1, after Gerhold 2005; Clark, farm wages 1670-1850, p. 13), not yet landed; paid at the town's wage; no coin and no year (until 21 December 2026, `freight` 0.015 coins fixed until 1900); `handling` 3% of the price a shipment |
| Cost graph, transport.rs:14-79 | carriage costs by ground, road, water, rail | half | `TERRAIN_COST` [0, 1, 1.7, 3.2], `ROAD_MULT` [1, 0.7, 0.45, 0.3], `RAIL_COST` 0.07, `RIVER_COST` 0.3, `SEA_COST` 0.22, `PORT_COST` 0.6, `BEACH_COST` 4, `SLOPE_K` 8; the pence (7.5, 2, 0.168, 22.9, 13.9, 24.1) are sourced |
| Merchants' trade, agents.rs, econ.rs:1709 | arbitrage over freight | half | ship `trade_k` 0.6 × (value/cost − 1) of stock; all routes out of a town ≤ `trade_cap` 30% of its stock a month; `merchant_spread` 6% |
| Buyer's room, agents.rs:150-151 | a buyer orders what it can sell | half | a month's sales + the reserve − stock |
| Market news: `market_news`, market_news.rs | prices travel by post | half | every connected pair hears in one month, whatever the distance; skill weighed by meetings/12 |
| Expected prices, econ.rs | adaptive expectations | made up | `expect_rate` 0.3 a month |
| Smoothings, econ.rs:1352-1353, 1832 | none | made up | fill 0.7/0.3, use 0.9/0.1, sales 0.8/0.2 |
| Merchants' and firms' cash, econ.rs | working capital | made up | firms keep `firm_buffer_months` 4, pay `firm_div_rate` 40% of the excess; merchants 2 months, 15% |
| Money issue: `money`, money.rs:45 | new money, to the hands and the owners as far as each holds money | made up | 1.75% a year |
| Paying and lending: `money::pay`, money.rs | nobody pays with money they lack | half | lenders the town's landlords and households, at no interest; a merchants' stock counted to `SELLABLE_MONTHS` 8 of its sales |
| Common fund, commons.rs, econ.rs:1893 | rent shared by head | made up | pays 0.9 a month of what it holds, nothing while in debt |
| Land market, land.rs | land goes to the highest rent | half | logit `land_theta` 3, `land_adjust` 0.2 a year, `land_fixed_cost` 0.15 |
| Pace of plant orders: `pace`, pace.rs | plant comes in over a year | half | one twelfth a month (`months` 12); the warm-up's quarter (`QUARTER_SHARE` 0.25) |

## Works and investment

| Rule, file | Cause | Grade | Numbers picked by hand |
|---|---|---|---|
| Operating rate, line.rs | a works runs as far as the line needs it | true | none (the margin and band went on 20 December 2026) |
| Hands rationed, hands.rs, land.rs:199-268 | a town cannot hire hands it lacks; a cell bids only for the work its town's hands could do | true | |
| Labour adjusts partly, econ.rs | hiring takes time | made up | `labor_adjust_ex` 0.15, `labor_adjust_firm` 0.35 a month |
| Entry: weighing sites, firms.rs:217-255, entry.rs | invest where the return is best | half | return 12 × (K × the share it sells × margin − rent)/capital, at the price it leaves; rent bid 1.25 × land rent, at least 0.01; delivered price ≥ 0.25 × town price; `candidates` 32; `agglo_same` 0.08; `footprint_K_mult` 4; a new works is built at its trade's least size (the row "A works' least size") |
| Entry: hurdle, entry.rs, firms.rs | the rate money is worth, and the plant's wear | given | `hurdle` 10%, given ([designs/given.md](designs/given.md)); the tripling went on 20 December 2026; know > 0.02 (entry.rs) |
| Entry: funds, firms.rs | the owners' savings finance works; the hands, who live on their wages, put nothing in (18 December 2026) | made up | `invest_frac_lord` 25% of landlords' cash (`invest_frac_hh` 8% is now only the hands' put into the lorries' till, tasks.rs) |
| Founding cost, firms.rs:593, works.rs:472 | founding costs more than plant | made up | 1.15 × the plant bill |
| What a plan reads: line.rs, firms.rs | a founder reads a year, not a month: the price the plan would leave on the year's line, with the plans before it on order, and is built to the load that earns most | true in form | the year's means move a twelfth of the way a month (a year); none picked (the path to the reckoned price, `SPELL` and `SITE_USE` went on 20 December 2026); a newcomer never under its trade's least size |
| A plant's worth: firms.rs (`plant_worth`, 21 December 2026) | a plant is reckoned at its bill of goods, and at no less than history's capital to output while the content's bills are fragments | made up in form: a floor until matter writes the whole bill (W3) | `PLANT_YEARS` 1 year of its run's cost, picked by hand under history's: Britain's capital stood at 2.0 to 2.3 years of its income, 1760 to 1860 (Allen 2005, opened 21 December 2026) |
| A works' least size: works.rs (`least_K`, 21 December 2026) | a works is founded at its trade's least works (`K0`, the next row) and never at less than one pair of hands at the book's labour; less is by-work at home | half: the size is the next row's; that every new works is founded at just its least, and the line says how many, is the rule's own | `WORN_OUT` 0.5 of it, under which a works' plant has worn out, picked by hand |
| An order lapses: econ.rs (21 December 2026) | a standing works gives up the part of a month's instalment of plant that did not come; a first plant waits | half | none (the pace is `pace::share`) |
| Cell limit and sister works, works.rs | land holds so much plant | half | `cell_limit` 0.8 of a cell; `hands_per_cell` 2000 m² a hand; shops in blocks of `block_m2` 65, `block_weight` 4; `BUILD_YEARS` 6 |
| Walk to work, works.rs | commuting costs | half | 2% more labour a unit of path (`walk`) |
| Review: grow, shrink, close, firms.rs (`review_month`) | a works grows where a step pays at the price it leaves, and closes when its town's year's line has no need of it at a price that pays its keep | half | grow if return > hurdle, the step's return > hurdle and use > 0.65; shrink to 0.85 below use 0.25; close on `IDLE_YEARS` 3 years of no need (a good of the land's: 3 loss years under 15% use), cash < −max(6 months, 0.4 × capital), size < 0.03 of K0, or plant worn under half its least size: all picked by hand |
| Least size `K0`: `works` L, isostate-matter compile.rs `Sizes`, export.rs | a works is worked at the size history worked it | sourced (13 rows: matter's trials and bills); a rule from a source (209 rows: a shop of 2 hands, the least factory of 16, Atack, Bateman and Margo 2008); picked by hand (the rows kept in data/content.toml) | `shop_hands` 2, `factory_hands` 16 (crates/isostate-matter/data/choices.toml) |
| Counted shops: `works` L, works.rs | small trades are many like shops, followed as a number | the computer's number | `counted_hands` 20 hands at the least size; a counted works' shops close as a flow, a third, a half and the rest in its three years of loss (the review's 3 spread). Held to agree with the works played one by one (tests/works_counted.rs) |
| Depreciation, by_month.rs | wear | half | `depreciation` 4% a year for every plant |
| Owners' shares, owners.rs | who paid in is paid out | true | |
| Fuel ration, fuel.rs | works burn the fuel that came | true | |
| Opening works of 1750, sim.rs (`seed_firms`) | 1750's trades | half | the trades that feed them by the content's recipes (`opening_chain`); bricks 0.03 a head; 1.25 × need; the goods named |
| Railways and canals: `railways`, `canals`, ways.rs | promoters build where the saving pays | half | top 30 town pairs (ways.rs:895); saving × `rail_induced` 2.5; hurdles `rail_hurdle` 0.06, canals 0.1; subscribed 35% of landlords' cash, 8% of households', refused under half (ways.rs:653-680); rail 5 × (40 rails, 30 timber, 30 stone) a cell; 24 months; `RULING` 1/100, `BANK` 1/37.7; 40 lines at once; branches: 8 districts, gaps 3 and 6, 5 years' rest; canals: a step 0.08 and the wharf 0.45 (history's, rules/modes.md; `cost` 0.13 and `wharf` 0.4 weigh only a journey's time), stone 150, bricks 80, timber 60, clay 200, `lock_cells` 218 (history: the Grantham Canal's locks against its cut), earth at 3½d a cubic yard on a cut 14 m wide with sides of 1.5 (`EARTH_CELLS`, `CUT_WIDTH_M`, `CUT_SLOPE`, `MAX_CUT_M` 18 m), `wages` 2, 36 months, 12 at once, navvies ≤ 0.2 of hands; a canal's course: a town's square `TOWN` 30, a cell of cut through houses billed as 30 more, its point `APART` 0.06 cell from the roads', a basin up to `BASIN_REACH` 0.5 cell past a town's cell (canals.rs) |

## People and wants

| Rule, file | Cause | Grade | Numbers picked by hand |
|---|---|---|---|
| Household budget, econ.rs:557 | spending out of income and wealth | made up | `cons_income` 0.9 of last month's income + `cons_wealth` 0.035 of cash |
| Owners, econ.rs (households) | those who live on rent, royalties, the works' and the shops' dividends and their part of the new money, among the town's people | made up | `lord_share` 1% of each town's people; 0.75 / 0.04 |
| One rule for every need, wants.rs | the next shilling where it does most good; floors first, the cheapest way; some needs end | half | floors and weights by hand in the content; ends: food 1.7 (sourced in the content), drink 1.0 load |
| Goods chosen for a need, wants.rs `Shop` | above its floor a need is bought by a logit over the goods that serve it | half | food's width 2.0 (fitted to Allen et al. 2009, data/content.toml); the others 0.25 and 2.0 by hand |
| A town's market cleared with its households, wants.rs `clear_town` | one budget: every group chooses at the month's prices, and money a short good leaves stays in the purse | half: one round; the later rounds wait for the rate | |
| Fuels chosen for heat, econ.rs:103 | buyers burn the fuels that give heat most cheaply, by a logit | made up in form | `heat_theta` 0.2 |
| Kitchens, preview_meals.rs | each group eats from its cupboard and keeps the rest | half | appetite 1.12, 4.28, 0.87, 24, 0.65, 1.35 |
| People by age, ages.rs | a people is its cohorts | true | |
| Deaths, ages.rs | food and cures | half | life table `hazard` [0.0349, 0.0222, 0.1095] sourced; `food` [0.77, 0.57, 0.32], `food_full` 6, `toll` [1.6, 0.7, 1], `PROFILE` (17 values), `movers` 3, `dearth` 2 |
| Births, ages/births.rs | living now against childhood, schooling, the town's deaths | true | `RISE` 0.40, `TFR_LOW` 1.7, `LINE` sourced; `low` computed from `TFR_LOW` and the hazards; `SCHOOL_YEARS_BACK` 10 has none |
| Crowding and dearth: `people`, peopling.rs | cities killed until drains; hunger | half | `town_deaths` 0.012 at `town_size` 10,000; drains from `clean_from` 4 over `clean_span` 6 baskets; dearth 1.0 to 0.6, 3% deaths, 2% leave; `y_still` 1.3 |
| Migration, people.rs:90-94 | people go where living is better | half | `migration_rate` 5% a year, willingness ≤ 1, `exp(−cost/60)`; arrivals ≤ `arrivals_max` 10% of a town |
| Who works: `who_works`, who_works.rs | men, women and children work at history's rates by age and sex, each a hand at their pay over a man's; students and the old work less | half: sourced, but the rates of about 1800 hold to 2050 until hours are chosen ([designs/hours.md](designs/hours.md), piece 2) | `pensioned` 0.08; the rest sourced (docs/rules/hands.md), the house's work of the hours at home too (`house` 0.435, Sheng 2023): men 1 and old men 0.5, women 1, 1/6, 1/3 and 1/6 of a year (Horrell, Humphries and Weisdorf 2020), women's pay 0.5 (Humphries and Weisdorf 2016), boys 0.42 and girls 0.24 at ten to fourteen (Kirby 2003, the census of 1851), a child's pay 0.25 (read off Horrell and Humphries 2018) |
| Carters are people: `carting`, carting.rs | carting takes hands | true | `labor` 1, ≤ `max_share` 0.5 of hands, `adjust` 0.25 |
| The far cost, far.rs | goods carted to a farm cost more | true | `MOTOR` 0.127, `FAR` 20; journeys named |
| Care: `care`, care.rs | the old and the rich buy care | made up | `base` 0, `per_old` 0.65, over-80s × 3, `cap` 0.5; `BASE_AFTER` 10 only dates a watched price (care.rs:233, 320) |
| First people, sim.rs, params.rs | 1750's people where land is fertile, on the settled start | made up | `pop0` 135,000 and `n_towns` 6 to a map of 84 by 120 cells, times the map's area over that (`globeland::AREA_OVER_OLD`, 2 since 20 December 2026: 270,000 and 12); the towns of the half-settled start too, those on the old country's half (landfall.rs, `halve`) |
| The old country's people, landfall.rs (`half_people`), the half-settled start, the game's | as full as England in 1751, shared among the old country's towns by the corn land round each | given | `start.density` 45.4 a km² of the old country's open land (`ENGLAND_1751`): 5.92 million people (Wrigley and others 1997, p. 614) on England's 130,310 km² of land (ONS Standard Area Measurements, December 2023); the island's setting `density` takes a fifth to all of it ([rules/landfall.md](rules/landfall.md), "Half settled"). Since 21 December 2026, in place of `pop0`'s share |

## Towns

| Rule, file | Cause | Grade | Numbers picked by hand |
|---|---|---|---|
| Market areas, land.rs, transport.rs | each farm trades at its cheapest market | true | |
| First towns, landcells.rs:923-945 | fertile, watered sites | half | 6 towns, `SITES_APART` 17 cells |
| New towns, peopling.rs:367-650 | a market where carting costs too much | half | one a year; 6 peaks 5 cells apart; 2 tries; `found_saving` 8% of wages; `found_cells` 40; `found_people` 3000; `found_spacing` 8; `donor_max` 0.2; `donor_rest` 8 years; site +0.3 river, +0.3 coast, −0.2 a step of terrain; `T_max` 48 towns ever; a district's change of market told in the news from a tenth of the giver's people and a thousandth of the region's (the chronicle's and the sailings' floors) |
| Town ground, towns.rs | towns grow out from their centres | half | `d_new` 300, `d_old` 530 + `d_old_growth` 6 a year since the start (towns.rs:124); `tau` 30; `works_room` 0.5; `smooth` 0.5; decline after `DECLINE_YEARS` 15 below `empty` 0.6; `back_years` 60, `BACK_SPAN` 40 |
| Townsfolk share, towns.rs:297 | industry lives in towns | made up | 0.04 + 0.8 × industry share, clamped 0.06-0.95 |
| House rent before 1900, econ.rs:566 | rent falls from the centre | half | `urban_rent_rate` 0.12; rent ≤ half the budget |
| Ground: `ground`, ground.rs | rent clears the room; reach; building higher | half | from 1900, over 20 years; `beta` 0.09, `room_min` 0.3, `dens_rate` 0.02; floors 1.5, 3 with `steel_frame`; reach 5 cells on foot, 8 by tram; tram at 30,000 people and 0.02 `electricals` a head made; `park` 0.1, `outbid` 1 |
| The first city: `city`, city.rs | jobs pull people; gains of size | made up in timing | from 1900, over 10 years; `jobs` 2, `power` 0.07 against 20,000, `room_elasticity` 0.5 |

## Ways

| Rule, file | Cause | Grade | Numbers picked by hand |
|---|---|---|---|
| Roads worn by traffic, sim.rs:435-452 | traffic makes roads | made up | `road_thresholds` 1500/9000/40000; a road falls a level after 6 years under 0.2 of its threshold; nobody pays |
| Roads kept: `lorry`, lorry.rs:85-124 | hard roads are maintained | made up | from 1901 a made road or turnpike is kept; the lorry's saving had in full on a made road, a quarter on a track (`SURFACE`) |
| Station and road wear: `haulage`, haulage.rs:66 | goods are transshipped | half | it starts in 1901 |
| Trunk roads and bypasses: `highways`, highways.rs:92-115 | the state betters roads that pay | half | from 1909; towns of ≥ 4% of the townsfolk, at most 10; 1% of pay; `HURDLE` 0.05; `TRUNK_MULT` 0.2; `SURFACE` 360 a km; `FRONTAGE` 0.15; `LAND_TAKEN` 0.02 |
| Courses: `courses`, courses.rs | where the carts wore | true | prices trunk roads for `highways` (highways.rs:318-343) |
| Crossings: `crossings`, crossings.rs | crossing water costs; parishes bridge it | half | ford 0.03 a metre, `ford_width` 25, ferry 1.5, `bridge_stone` 8, `wages` 2, 12 months, rate 2% of landlords, `hurdle` 0.05; `WIDTH_PER_ROOT_FLOW` 4.4; menders ≤ 0.1 of hands; longest span by year (1792, 1877) |
| Ports: `ports`, ports.rs | a trust builds a berth where its saving pays | half | `priced` 3 shore cells a town, `wages` 2; the berths' charges by year in data/ports.toml (half sourced, half "memory") |
| Roads, paths and locks as drawn: the viewer's network.rs ([rules/courses.md](rules/courses.md), [rules/canals.md](rules/canals.md)) | what a link carries by cart; what a canal climbs | half: the causes are the record's, the bounds a choice of the picture | read by no rule; `ROAD_CARRIES` 40,000 and `PATH_CARRIES` 1,500 (the core's `road_thresholds`), each kept to half of it, `LOOK_BACK` 5, `PATHS_FROM` 22; `LOCK_LEAST_M` 5, `LOCK_SHOWN_M` 25, `LOCK_PITCH` 0.16 |
| Open range as drawn: the viewer's world.rs ([rules/land.md](rules/land.md)) | the hands on a square's farmed land | half | read by no rule; `RANGE_HANDS` 2, `FENCED_HANDS` 10 a km², `RANGE_FARMS` 0.15 |
| Rail course: rail_course.rs (always laid) | where the line runs | true | read by no rule |

## The state

| Rule, file | Cause | Grade | Numbers picked by hand |
|---|---|---|---|
| Treasury and rate on pay: `state`, purse.rs | a purse that balances | half | `reserve_months` 2, `rate_cap` 0.5, `year_room` 0.15, `GROWTH_YEARS` 10; pay's growth held between −5% and +10% a year (purse.rs:742) |
| The book of acts, purse.rs:136-151 | schools and pensions met by the island | made up in timing | none before 1900; schools when towns hold 30%, then 6, 9, 11 years each 25 years; pension when over-64s pass 5.5% (70, 0.2 of the wage), later at 12 baskets a head (65, 0.25); teachers `school_hands` 0.1 a pupil, ≤ 0.25 of the hands left after carters, sinkers, navvies and menders (purse.rs:150, 353); school from 5 |
| The university, university.rs | higher schooling paid by the treasury | half | first 5 years after the first schools act, second 50 after; intake by the table of years 1900-2050 (sourced); 3 years; staff 0.15 a student, two thirds teaching; rooms 60 a student, wear 0.02; ≤ 0.25 of the hands the teachers leave (university.rs:89, 555); a sixth of the treasury a month |
| Pay by class: `pay`, pay.rs | (watches only) | | `bend` 0.3, `follow_years` 10 move nothing |
| The rent dividend, econ.rs (`pay_rent`), [laws.md](rules/laws.md) | a part of the rent paid by head through the fund | made up: a law with no cause yet | the chips none, 25%, 50%, all; the game plays at none |
| Who pays and who gets, laws.rs ([laws.md](rules/laws.md)) | last year's books read under each other answer (watches only) | | a farthing a head is neither for nor against |
| The rate on rent: `state.tax`, purse.rs ([state.md](rules/state.md)) | the budget laid on the land's rent first, pay for the rest | made up: a law with no cause yet | the answers pay and rent; the game plays at pay; the rent's growth taken as pay's |
| Poor relief: `state.relief`, purse.rs ([relief.md](rules/relief.md)) | the workers short of food given the money to buy it, out of a rate on the town's rent | made up: a law with no cause yet | the answers none and the parish; the game plays at none; fills to `dearth_from`, the dearth's line |
| Laws by voice: `state.voice`, voice.rs ([voice.md](rules/voice.md)) | each law left to Automatic weighed each year on last year's books, by voice × people × the share of income moved; a step whose support holds `SPAN` years is made | half: a cause, read with a small view | `SPAN` 4 years (the mean of three of Britain's spans from first bill to act, sourced); the game plays by the book |
| The vote: `state.vote`, voice.rs ([voice.md](rules/voice.md)) | who has a voice: owners, town householders, householders, everybody; widened when what the voiceless cost those with a voice (workers who sailed or starved, each a worker's share of the owners' income) passes what the first step a wider vote carries would cost them | made up in part: strikes and riots left out | the workers' voices 2/7 and 2/3 (England and Wales after 1867 and 1884, sourced); the owners' 1 and the workers' 0 under the owners: the game has no middle class |
| Coverage, purse.rs ([gauges.md](rules/gauges.md)) | the year's rent over a modest living for everybody, Allen's respectable basket a head; beside it the rent over everybody's floors (watches only) | | none |

## Rules that only watch

`chronicle` (the news), `accounts` (the books), `gauges` (work's share and such, read through `reckoning`), `reckoning` (what each good costs to make or bring in each town; the rate on plant, `hurdle`, 10% and given, and two numbers of its own, `SETTLED` and `PASSES`, picked by hand; read by the plans since 19 December 2026), `linked` (a cost of living linked every 5 years), `pay`, `traffic` (each way's load), `squares` (125 m squares kept from 1750), `rail_course`. Two are read by another: `courses`, which prices trunk roads for `highways`, reads `traffic`'s cart weights at the year's end, and `rail_course` prices `squares`' house blocks and parks as town ground (rail_course.rs:343).

Rulers in the core's examples watch from outside and change nothing; one has a page, [the butterfly](rules/butterfly.md) (`examples/butterfly.rs`): how far the smallest change moves a region, against a law's, and whether a copy and a save play the same game.

## Switches that may be off in a new game

All still in the code; each is off in `default_params` unless a start turns it on.

- `joint.enabled` (joint.rs:67, off): several goods from one run. Waits for the rules for goods made together, which the road does not name.
- `machines.rungs` (machines.rs:98, off): the land machines' ceiling from their rungs in place of the 1901 ramp. Waits for the land's ramp to go, under "No dates left in the rules".
- `lorry.from_motor` (lorry.rs:65, off): roads kept, and trunk roads begun, from the motor vehicle's discovery in place of 1901 and 1909. Waits for "No dates left in the rules".
- `works.plant_parts` and `works.whole_plant` (works.rs:122-123, off): a works needs every part of its plant bill, and is built at its real least size. Wait for "W3 and W4: plant at its real size, savings and one rate of interest".
- `frontier` (`::game()` since 20 December 2026, the half-settled start's; off on the settled start) and `immigration` (`::default()`, off): the landing start turns both on (landfall.rs), with frontier's hamlets and claimed land and immigration's shunning of hungry towns. Frontier: births 0.4 on free land, a cell full at 10 hands, farmers 0.5, hamlets of 500, claims forgotten over 30 years. Immigration: home's living 1.5, rising 1% a year from 1820, 400 ships, rate 0.015, at most 5% of a port's people, ages fixed (`AGES`, immigration.rs:47).

## Calendar years that change behaviour

| Where | Year | What it does |
|---|---|---|
| ground.rs:98-99 | 1900, over 20 years | rent clears room, reach, floors |
| city.rs:70, 74 | 1900, over 10 years | people follow jobs; gains of size |
| longrun.rs:71 | 1900 (settled) | freight rides on the cost of living |
| landfall.rs:61 | 1750 (landing) | the same from the start |
| purse.rs:138 | 1900 | no act of the book before it |
| university.rs:54-65 | table, 1900 to 2050 | the share of a cohort that enters |
| machines.rs:105 | 1901 to 1950 | the land machines' ceiling rises |
| lorry.rs:85 | 1901 | made roads stop falling back |
| haulage.rs:66 | 1901 | stations charge; roads worn by road traffic only |
| highways.rs:92 | 1909 | trunk roads begin |
| crossings.rs:143-144 | 1792, 1877 | the longest bridge span |
| towns.rs:124 | each year since the start | town ground's ceiling rises 6 a year |
| data/ports.toml:49, 62, 83, 106 and rows | from 1600, 1778, 1966; rows 1750-2000 | which berths can be built; what a berth charges |
| immigration.rs:94 | 1820 (landing) | home's living starts to rise |

Not counted: pace.rs:63 (1750, the first year of every game, so it changes nothing in one begun then); the `found_after` years in data/content.toml and data/matter/tasks.toml (1901 to 2022), not read under `tree.causes` (tasks.rs:476).

## Goods, methods, sectors and ideas named in rule code

| Where | Name | What it does |
|---|---|---|
| sim.rs:186-190 | ideas `steam_pumping`, `wagonway`, `railway`, `improved_husbandry`, `farm_machinery` | the mine and farm boosts (`improved_husbandry` lifts nothing since 19 December 2026); panics if absent |
| sim.rs:300-304 | `iron`, `tools`, `charcoal`, `bricks`, `cloth`, `services` | the works of 1750 |
| content.rs:381-392 | sector fields `fertility`, `pasture`, `forest` | which sectors till, graze, cut |
| content.rs:1018-1050 | methods `bessemer`, `steel_rolling`; goods `steel`, `rails`, `machinery` | the steel fixes |
| world.rs:55 | fields `fertility`, `pasture`, `forest_pot`, `rock`, `clay`, `ore`, `coal` | what the land can hold |
| tasks.rs:87 | sectors `farm`, `pasture`, `forestry`, `quarry`, `claypit`, `ironmine`, `coalmine` | the land's tasks |
| tasks.rs:426, 442, 1812 | `carting`; sector `farm` | lorries; the farm's machines |
| market_news.rs:88-90 | sector fields `coal`, `ore` | the only deposits surveyed |
| railways.rs:114-116, 134 | `rails`, `timber`, `stone` | rail materials; the rails' order book |
| canals.rs:245, 403 | idea `canal`; `stone`, `bricks`, `timber`, `clay` | canal materials |
| canals.rs:285 | `coal`, `stone` | the old canal survey, not run under `tree.causes` |
| tree.rs:1103 | `stone` | `canal_stone` |
| ways.rs:745 | `coal` | a branch serves collieries |
| courses.rs:820; crossings.rs:1311, 1426; highways.rs:544, 656, 726; ports.rs:462, 619 | `stone` | roads, bridges, highways, berths |
| land.rs:363; woods.rs:38, 137 | `timber`; method `managed_woodland` | clearing; managed woods |
| far.rs:78, 133, 161, 441 | `services`, `building`, `care`; sector `farm`; `grain`, `timber` | journeys; the farm's share; units |
| ground.rs:242, 328 | method `steel_frame`; `electricals` | floors; the tramway |
| care.rs:44-46 | need and good `care`, method `care_homes` | care |
| peopling.rs:345; purse.rs:591 | `services` | a district's kind; the state's sums |
| university.rs:493, 587 | `building` | the university's rooms |
| lorry.rs:88 | idea `motor_vehicle` | read only under `lorry.from_motor` |

No town is named in rule code. Names in chronicle.rs, gauges.rs, squares.rs and inspect.rs only word the news, the gauges and the panels.
