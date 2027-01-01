# The facts

Everything the world is made of, and everything that is given about people, ideas and
laws, stands in these files. One more good, idea, law or kind of way is one more entry
here and touches no code. The shape of every entry is `crates/facts/src/raw.rs`.

A number carries a `mark`: `read` (in the source named), `read_before` (read there for the
earlier version of the game, and not opened again for this one), `worked_out`, `unchecked`
(from memory, or its nearest kin's) or `chosen` (a guess). **Do not write `read` unless
you had the source open,** and take a number over as `read_before` only from
`comparison/numbers/`, with its source. Never pick a number so that a result comes out right.

An entry has one mark for all its numbers, that of the weakest. Where one field of a good or
a recipe is surer than the rest, it says so: `marks = { hours = "read_before" }`. One number of
several goes by the way to it: `marks = { "takes.charcoal" = "read_before", "formed.0.grade.1" = "read_before" }`.
Every kind of entry can carry them.

## What nobody has written yet

An entry may name something that has no entry of its own. It is no fault. When the facts are
worked out (`crates/facts/src/standing.rs`), the smallest piece that needs the thing goes:
one fuel of several, one material of a wall, the tunnels of a kind of way. An entry goes
whole only when nothing is left that can do its work, and then whatever names it lacks it in
turn. The report of `matter` lists all of it. As soon as the thing has an entry, everything
stands again.

Where something can be done without a thing, say how, and both ways are open:

```toml
wears = { explosives = 0.0004, tools = 0.0008 }
instead = { explosives = { hours = { hauling = 7.5 } } }       # and `takes`, for what goes in in its place
```

A recipe has `instead`, and so has each part of a build. For powder in a mine it can be left
out: `matter` reckons from the hardness of the ore how much longer wedges take.

What stands in for a thing that is only worn goes into `takes` if it is used up. Two things in one
`instead` give four kinds of the recipe, three give eight; the game takes them for one way of making,
but each has to be worked out, so leave out the ones nobody would need.

What a recipe only wears out and that lasts for years is an outfit: whoever founds the works buys it
before the first run. If a machine needs some of them for each plant, say in `wears` what a run uses
up and with the good how many years it lasts (`lasts_years`); the number of machines follows.

**Leave hand tools out.** Whoever works uses up so many grams of `tools` in an hour, and `kit_g_h` in
`people/trades.toml` says how many for each trade; `matter` fills that in. Name `tools` under `wears` only where a
recipe takes clearly more or less than its hours say, and write `tools = 0` where bare hands do. The same goes for the
shoes of horses and oxen: `uses_up` with the beast says how much of them one of it wears out in its life, and wherever a
bill takes so much of a horse (`burns` of a team or a cart, `wears` of a recipe) it takes so much of its shoes.

## A second way to the same good

A good is one number, its amount. Two ways to it compete by what they cost and by nothing else: nobody who
buys can see how a thing was made. So before you write a second way ask: **is it the same thing to whoever
uses it?** If not, the difference stands in a number or in another good. In the note alone it is lost: in
Stella's land of 1883, 81 in 100 of all tools were of stone and wood, which counted as much as steel ones.

| What differs | Where it goes | So written |
|---|---|---|
| It does the same work, only less of it or for a shorter time, and is bought again and again | `makes`: how much of the good thing it is worth. Scale the lesser way down and never the better one up, or matter comes out of nothing | `machinery.wooden` 0.45, `pumps.elm` 0.3, `tools.stone_and_wood` 0.25 |
| It lasts longer or shorter in something that is built once and stands for decades | Two goods, and the part says how long it stands with each: `goods = { pipes = 0.045 }, instead = { pipes = { takes = { wooden_pipes = 0.045 }, years = 20 } }, years = 80`. What stands in for a thing may itself have something that stands in for it. Or the part `asks` for what it must do, and each material brings its own life. `makes` would let the first purchase cost too much | rails, water mains; beams, boilers |
| It cannot do the work at all | A good of its own, named only where it serves. The test: at the honest number, does the lesser way still win? | `cast_rails`, `wooden_pipes` |
| It spares its user hours, fuel or room | A helper, `turns`, or a good of its own whose carrier or helper says what it does | `iron_sailing_ship`, `paddle_steamer` |

`iso-run matter --beside` sets every good with two ways or more side by side: what each makes, what each
costs in five years, which is cheapest, and the notes that say sooner, weaker, less or the like.

**Four questions to ask after adding anything.** `iso-run matter --facts facts` answers them
without compiling:

| Ask | It says |
|---|---|
| `--as-if-written --stuck` | what cannot be begun even if nothing were unwritten: a furnace that needs its own iron. The good at the head of the list is where the ring has to be broken |
| `--as-if-written --late 5` | what can be made only years after history had it, and what it waits for: a pit of 1839 that wants electric motors |
| `--hangs-on` | what a land goes without: whole kinds of land by their weather, two things lacking at once, and each ore and crop by itself. Where much hangs on a small thing, history mostly had a second way. With `--year 1850` by what was known then: early on much more hangs on one crop |
| `--costs --year 1750,1900 --of wheat,coal` | the hours in a thing. `--good NAME` sets its ways side by side, the cheapest first |

The loader stops only for what cannot be read: a missing bracket, a field that is not there,
a key that stands twice.

## Fields that are easily overlooked

| Of | Field | Says |
|---|---|---|
| a good | `burns` | megajoules in one measure, how hot a furnace gets with it, its soot; for a coal also what is in it. One more fuel is one more good with this line |
| a good | `turns` | what an engine, a wheel or a beast gives at its shaft, and what it asks for that. One more engine is one more good with this line |
| a good | `plant_food` | it is spread on fields: kilograms of nitrogen, phosphorus and potassium in one measure that roots can reach, as the element itself. A field has of it what the sack holds and nothing else, so one more fertiliser is one more good with this line |
| a good | `cure` | for what heals and is no hour of anybody's: measures a year for each person of which there is any use, by whose hours it is given, and for how long it holds. What it does to deaths is said by the ideas |
| a good or a recipe | `tells` | that it brings word of others: a letter, a paper, a set. How many hours of it is what it `serves` the want for news with; this says what share of them tells of other towns (`afar`), whether it speaks `to_all` at once or goes between two who know each other, how many days until the next one goes (`waits_days`), whether it goes `by_wire` or somebody has to carry it, and whether the other end needs one too (`both`). One more way of hearing is one more good with this line. A recipe has it where what is made this way goes otherwise: a letter by telegraph |
| a good | `smoked` | it goes up in smoke and into somebody's lungs; its dead come a generation later |
| a trade | `killed` | killed at it in a year, of a thousand. Left out: as many as in most work |
| a law | `upheld_by`, `without` | who has to be paid for it to be heeded (`clerks` or `watch` of a town, the `court`), and how things are where nobody is. Left out where it orders only what the government itself pays or takes |
| a sickness | `by_water`, `by_hunger` | how far it goes by the pump, and how far it is a sickness of those who starve, 0 to 1 |
| a trade | `study_years` | how many of its years at school are at a university |
| a good | `fodder` | that it is nothing but feed, and how much of its weight counts as dry hay (`rough`) or as dry corn (`corn`). Crops that people eat need no line: beasts eat whatever of them keeps |
| a good | `left_of` | for scrap, old cloth and waste paper: of which stuffs it is what is left, and what share by weight is picked up. Every plough, ship and shirt then leaves it when it is worn out, by what it is made of |
| a recipe | `takes` | may name `air` and `water`, in tonnes, so that the weights come out. Both are free |
| a recipe | `campaign_months` | that it works up what is reaped once a year and goes bad, and for how many months it is at it. All of `runs_a_year` falls into them, so a plant is not larger for having a campaign; but so much more is laid in as rots meanwhile |
| a recipe | `moves` | what is carried and lifted. Along is hours of hauling; up is power, from whatever gives it there |
| a good | `travels = "signal"` | that it is made in one place and to be had in the whole region at no cost for the way: a broadcast, an hour of a computer or a model elsewhere |
| a recipe | `sky` | that it lives by the sun or the wind, and for how many full hours a year its runs were written. `land` says how many a place has |
| a recipe | `spares` | trades whose work goes on without them: a car that drives itself, a mill with machine hands and no weaver. A law can keep that work for people, and then nobody may do it so. Say it wherever the same good is also made by the trade itself, by hand |
| a recipe | `dug` | the richness and depth that a digging recipe was reckoned for, where it is not the ordinary one |
| a build | `mine` | how a mine gets at its ore, `from_above`, by `shaft` or by `bore`, and how deep; and for one that is hands and little else its `hand_hours` in a year. Every way of digging that is written for homes (`at_home`) is then open to hired hands there as well |
| a build | `bench_hours`, `fire_c` | whatever hands make at home can be made in it by hired hands, so many hours a year at size 1 and with a fire no hotter than that. One recipe more comes of each that is `at_home`; nobody writes it |
| a build | `within` | it is put into walls that stand, and has none of its own: flats in an old mill |
| a build | `own_hands` | a family can put it up by itself, out of what lies on its ground. What is raw in it is fetched there, and what is made (a door, nails) is bought or done without |
| a build | `for_oneself` | nobody builds it for others to live in |
| a build | `high_m` | how high a bridge stands or a lock lifts |
| a part | `years` | until it is worn out in use. Walls, arches and tanks that are asked for by property last no longer than their material does in the rain, and so it is with beams, piers and roofs that nothing covers |
| a herd | `draught` | that its beasts go before a cart: how much one pulls, how fast it goes and for how long in a day, each beside a horse. How many it takes for a horse's work, their feed and what the butcher gives for them in the end follow from that and from `eats_t`, `grass` and `killed` |
| a herd | `broken_from` | the living good whose beasts can be broken to the same work in a winter |
| a helper | `of` | of what the trades in `at` make, the only goods, recipes, plants or families it is of use for. A spinner also twists rope, and no spinning machine helps her with that. Left out: everything those trades do |
| a helper | `does` | on a farm, which parts of the work it takes: `plough` `sow` `weed` `water` `reap` `lift` `pick` `hay` `thresh` `beasts` `fell` `cart` `other` |
| an ore | `royalty` | the share of the price at the pit that whoever holds the ground gets, where this ore has a custom of its own |
| an ask | `held_m`, `still`, `dug` in its `size` | a wall that floors hold upright, so many metres apart; a rope that never runs; a basin in the ground, whose walls stand by their weight |
| an ore | `wanted_for` | the element it is dug for, by its sign: where a planet has much of that, it has more and richer ore |
| a stuff | `goods`, `back`, `binds`, `into` | what things are made of, for counting (`nature/stuffs.toml`). A new good needs no line there: it is made of what goes into it. Only one that is nothing but iron, or glass, or brick is named under that stuff. What can be won back out of ruins and heaps follows from this too, and nobody writes a way for it. `iso-run matter --made-of` prints all of it, and which recipes give more of an element than goes into them |
| a material | `knows`, `magnet_kj_m3` | ideas it waits for in every use; how strong a magnet it makes |
| an ask | `never` | materials that will not do there, whatever their numbers say |
| a food | | what a good is made of, for how long it keeps (`goods/keeping.toml`): water, sugar, what else holds water, how sour it is, and how long it lives while it is whole. A good with such an entry has its `half_spoiled_days` from the rule, and none stands with the good. `iso-run matter --keeps` prints all of it |
| a vessel | `open`, `shut_days`, `boils` | whether air and damp come to what is in it, how long until half of them leak, and whether it can be boiled when it is shut |
| a keeping | `of`, `ways`, `benches` | what a good that keeps is made of, what is done to it and into what it goes then, and where. Its `half_spoiled_days` stand with the good and are what is asked: how far it has to be dried, boiled down or salted for that is worked out, for each vessel, and nobody writes these recipes |

A pair of two noughts in `limits` says nothing, and is no limit.

What one unit of each want is, by which every good says how much it `serves`, stands at the
head of `people/wants.toml`. A good that can give only a part of a want, however cheap it is, says
so with `at_most`: shoes are a quarter of what somebody wears, and no coat. Food that is only spread, fried or
stirred in says as what (`stirred_in = "fat"`), and the want for food how much of all that is eaten can come of that kind. One that serves several is
bought for whichever would cost more to have another way, unless `bought_for` says which: bacon fills,
and is bought because it is liked. `counts_as` names a good that whoever has this one has had as well:
an hour of a doctor is also one of somebody at a sick bed, for whatever an idea says of such hours.

## Where things stand

| File | Holds |
|---|---|
| `nature/*.toml` | elements, minerals, ores, rocks, stuffs, materials, processes |
| `goods/<family>.toml` | goods of one family, their hand recipes, helpers and plants |
| `goods/keeping.toml` | what lives on food, what food is made of, vessels and benches, and what is made so that it keeps |
| `ask/*.toml` | recipes by property |
| `builds/*.toml` | houses, public buildings, pieces of ways, farm and water works |
| `people/*.toml` | trades, wants, sicknesses |
| `ideas/*.toml`, `laws.toml` | |
| `ways.toml` | kinds of way and their carriers |
| `living/*.toml` | crops, herds, plants, animals |

What the player reads stands apart, in `words/en/`, one `.toml` for each folder above,
as `"good.wheat" = "Wheat"`.

## Keys that several builders use

Trades: `labourer`, `farmhand`, `weaver`, `spinner`, `smith`, `mason`, `carpenter`,
`miner`, `founder` (furnaces and kilns), `fitter`, `machine_hand`, `carter`, `seaman`,
`driver`, `shop_hand`, `servant`, `cook`, `tailor`, `clerk`, `manager`, `engineer`,
`chemist`, `teacher`, `nurse`, `doctor`, `printer`, `artist`, `programmer`.

Wants, in order: `food`, `warmth`, `room`, `clothes`, `light`, `home_things`, `drink`,
`getting_about`, `news_company`, `care`, `pleasure`.

Way kinds: `path`, `dirt_road`, `gravel_road`, `paved_road`, `motorway`, `canal`,
`railway`, `electric_railway`, `tramway`, `river`, `lake_lane`, `sea_lane`, `pipeline`,
`power_line`, `airway`.

Rocks: `granite`, `basalt`, `gneiss`, `schist`, `slate`, `quartzite`, `marble`,
`sandstone`, `red_sandstone`, `shale`, `limestone`, `chalk`, `salt_rock`, `clay`,
`till`, `gravel`, `sand`, `loess`, `silt`, `peat`, `laterite`, `ophiolite`.

Ores (each sold as a good of the same key unless a furnace can use one for the other):
`black_coal`, `coking_coal`, `brown_coal`, `anthracite`, `peat`, `magnetite`,
`hematite`, `siderite`, `limonite`, `chalcopyrite`, `chalcocite`, `galena`,
`sphalerite`, `cassiterite`, `wolframite`, `native_gold`, `argentite`, `pentlandite`,
`garnierite`, `cobaltite`, `chromite`, `platinum_sand`, `bauxite`, `cryolite`,
`stibnite`, `pyrolusite`, `cinnabar`, `monazite`, `spodumene`, `lithium_brine`,
`pitchblende`, `phosphorite`, `sylvite`, `nitratine`, `rock_salt`, `gypsum`,
`native_sulphur`, `pyrite`, `fluorite`, `barite`, `magnesite`, `borax`, `graphite`,
`ilmenite`, `crude_oil`, `natural_gas`, `limestone`, `building_stone`, `slate_stone`,
`clay`, `fireclay`, `china_clay`, `sand_gravel`, `quartz_sand`.

## What ideas and laws can change (`Effect.what`)

A rule asks for one of these by name. `times` multiplies, `to` sets. One that is not in
this list does nothing: add it here together with the rule that reads it.

| Name | `of` | Read by |
|---|---|---|
| `deaths.young`, `deaths.grown`, `deaths.old`, `births` | the good by which it reaches people: a cure, an hour of `treatment` or `ward_care`. Left out: what people do for themselves once they know | people |
| `deaths.childbed` (mothers who die of a birth) | the same | people |
| `deaths.crowding`, `water.clean` (how much of the good of clean water a main brings) | | people |
| `deaths.work` (killed at work) | trade | people |
| `care.saves` (the part of all deaths that enough hours of a nurse or a doctor prevent, by what they know) | | people |
| `births.planned` (1: somebody here knows how a family is planned) | | people |
| `smoke.inhaled` (how deep people draw the smoke of tobacco, a cigarette at 1) | | people |
| `good.liked` (how much people like a good beside others that serve the same want) | good | people |
| `learn.speed` | trade | people |
| `home.hours` (hours the house takes) | | people |
| `crop.yield` | crop | fields |
| `soil.rest` (share left fallow), `soil.back` (goodness put back a year) | | fields |
| `herd.gives`: milk, wool, eggs | herd | fields |
| `herd.meat`: weight at market | herd | fields |
| `wood.grows` | | fields |
| `find.depth_m`, `find.chance` | | knowing |
| `plan.error` (how wrong whoever plans is about its bill) | `ways`, `mines`, `works` | building |
| `idea.pace`; `idea.spread` (how readily people take in what they hear: schools. That news goes quicker by a letter, a paper or a wire is no effect of an idea but `tells` of the thing) | branch | knowing |
| `office.hours` (clerking) | | cost |
| `wire.over_sea` (1: a message goes by wire or through the air to a town that no way over land leads to, if both know how) | | knowing |
| `road.trusts` (1: somebody here knows how a road is kept by a toll) | | building |
| `save.least` (pounds of 1750 a home that a bank takes in at the least: in later years as much as pays for the same hours of common work) | | people |
| `share.hours` (times the hours that a part in a firm costs whoever has it, once and in every year: `cost::Part`) | | people, works |
| `stores.weeks` (ways of keeping stock. That a wire makes stores smaller comes of itself) | | trade, works |
| `carry.load_hours` | medium | trade |
| `law.left_over` (0 lowers taxes, 1 to everybody by head, 2 pays off debts first), `law.tax.pay`, `law.tax.rent`, `law.tax.sales`, `law.tax.works` | | state |
| `law.relief` (share of the least), `law.relief.to` (0 nobody, 1 the parish in a hungry year, 2 workhouse, 3 everybody) | | state |
| `law.common` (1 open), `law.common_to_lords` (share of a fenced common that goes to landlords), `law.trade_open` (1 anybody may learn), `law.union` (0 forbidden, 1 allowed, 2 members only) | | people, fields |
| `law.work_from_age`, `law.school_to_age`, `law.school_paid`, `law.university_paid` (shares paid by all) | | people, state |
| `law.day_hours` (the longest day), `law.free_days` (days a year that everybody has free), `law.wife_purse` (1 her own), `law.women_pay` (1 a man's pay for a man's work) | | `cost::year` asks the first two for all, people |
| `law.pension_age`, `law.pension` (share of a labourer's pay), `law.care_paid` | | state |
| `law.kept_work` (1 kept for people: no machine may take it) | a trade or a task | cost, trade |
| `law.rival` (0 left alone, 1 price set, 2 bought) | | works, state |
| `law.interest_most` (the most a year that a lender may take; 0 no limit), `law.owners_owe` (0 all they have, 1 as much again as they put in, 2 no more than their part) | | banks, cost |
| `law.old_buildings` (protected from so many years on; 0 none is), `law.force_sale` (1 a court may), `law.force_sale_line` (1 for a way alone, by an act of its own) | | towns, building |
| `home.down` (the part of a house's price that is paid on the day), `home.years` (over which the rest is paid off); `law.home_down`, `law.home_years` the same by law | | people |
| `law.roads` (0 nobody's, 1 toll companies', 2 the county's) | | building, state |
| `law.voice` (0 landowners, 1 ratepayers, 2 householders, 3 every adult) | | state |
