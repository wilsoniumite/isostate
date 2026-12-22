# One bill for everything built

Written on 22 December 2026 by Claude (Opus 5.6). The first of the core systems of 0.11 ([ROADMAP.md](../ROADMAP.md#now-the-core-systems-011)). The first half is the design in plain words, about ten minutes. The second half, [For the builders](#for-the-builders), is exact. The form of a bill, its reader and piece 1 were settled in a first cut the same day and are being built.

Stella, 22 December 2026: "So many things should be using matter's inputs in a kind of generalized format, like so you compute the cost of building a building, and that goes into, you know, cost of houses, but also cost of works, and then how many buildings does a works have, and how many custom things does a works have".

## The idea

**A wall is made as a loaf is made: from goods, heat and hours. The only difference is that it stays where it is made.**

So a thing built has a recipe like any good, and its parts may be other things built. A railway is cuttings, viaducts and track. A viaduct is arches on piers, a pier is brickwork, and brickwork is bricks, lime, sand and a mason's hours. A cutting is so many cubic metres dug. A cubic metre dug is a navvy's hour and a horse's hay, or a few minutes and a millionth of a steam shovel.

- **Matter writes the recipes:** one list, every way of making each thing, by its size.
- **The game prices them** in one place, at a town's own prices, and takes the cheapest way the town knows.
- **One builder** buys the goods and hires the hours, month by month, for whoever pays.

**Then anything that stands can say what it is made of.** Click on a viaduct: so many tonnes of brick, so many of lime, so many hands for so many months, who paid, and why it is brick and not iron here.

## What is there today

Nearly everything built has a rule of its own, with amounts picked by hand. Matter could speak for most of them and is not asked.

| | What it takes in the game | Who pays | What matter can say | Read in |
|---|---|---|---|---|
| Railway, plain line | rails, timber and stone by the square, 30 to 500 times too light | those who subscribe | a metre is 82 kg of iron rail, 93 kg of oak and 1.5 t of stone | `railways.rs`, matter's `carriage.rs` |
| Its cuttings, viaducts, tunnels | nothing: they are only drawn. On the branch `rail-true`, hands and no goods | nobody | viaducts by height, tunnels by cover, earth by three ways of digging | `rail_course.rs`, matter's `templates.rs` |
| Bridge | 8 stone a metre of water and twice that in wages. The longest allowed goes by date. It stands for ever | the parish | a deck by its span, from 30 m up. No piers in the river, no foundations, no ferry | `crossings.rs`, `templates.rs` |
| Canal | stone, bricks, timber and clay by the square, locks by a count | those who subscribe | a metre of cut, a lock by its rise | `canals.rs`, `templates.rs` |
| Road | a worn road nothing, a turnpike stone, a trunk road 360 hand-months a km | nobody; the trust; the treasury | five surfaces, but only as they wear | `courses.rs`, `highways.rs`, `carriage.rs` |
| Quay | a sum of hand-months by kind of berth, no goods | the parish's rate | a crane, and nothing of the quay | `ports.rs`, `data/ports.toml` |
| Pit | 40 hands for a year, whatever its depth | the landowner | how deep each kind of deposit lies, and one colliery | `mines.rs`, matter's `deposits.toml`, `plant.toml` |
| Works | goods, and no hours to put it up. 166 recipes have no bill of matter's for their plant, so a year of running cost stands in for it | its town's landlords | bills for 11 of 51 kinds of process | `firms.rs`, `content.toml`, `plant.toml` |
| Home | two things at once, see [below](#homes-works-pits-and-trains) | nobody builds one. Families pay rent, and for walls by the month | a square metre by storeys. The one home the game uses is a softwood tower of 32 storeys with stairs, from 1750 | `towns.rs`, `econ.rs`, `content.toml` |
| Train, boat, wagon | none is bought. A fare is the horse wagon's cost times a ratio | whoever sends the load | engines, carriages, ships and lorries, each as a recipe | `transport.rs`, matter's `inventions.toml` |

Two more things I found on the way, both between matter and the game.

- **Walls are sold in shops.** Nineteen of the game's 237 goods are pieces of a building: brickwork, concrete, floor, outer wall, "8-storey floor". By our own words "a good is something that changes hands and can leave the yard" ([goods.md](goods.md)). A brick can. A wall cannot.
- **The hours of putting things together are lost.** Matter writes half an hour to lay a square metre of floor and 8,000 hours to build a steam shovel. The game's recipes have 41 seconds and 62 hours. The rule that reads a smelter's hours from its ore cannot see a fitter's, and drops them. Of 57 machines, 36 keep less than a fiftieth of their hours. I take it for a mistake, to be mended before anything leans on the price of a machine.

## Two ends, and the middle I would build

- **Simple: a fixed list.** A metre of viaduct is so many bricks and so many hours. It is what the railway does now, with true amounts. Quick to build and easy to read. But then a viaduct is brick for ever, a steam shovel changes nothing, and every new way needs a date typed in. The recursion is not in it.
- **Complex: matter runs inside the game.** Every town designs every beam, wall and furnace at its own prices. It is the truest. But nobody could read why a bridge came out as it did, and the game would do a great many small sums that nearly all come out alike.
- **The middle: matter does the physics once and leaves a list.** The game does only the choosing, part by part. A whole bill fits on a page, and everything that should move the choice still does: dear brick, cheap steel, a new digger, a taller pier.

What the middle gives up: a size between two in the list is read off the line between them, and no town invents a shape that matter has not drawn. I think that is the right thing to give up.

## One chain, with matter's numbers

In hours of work, by the game's own recipes at its opening prices, with the machines' full hours. The sums are mine.

| | Before | After |
|---|---|---|
| A kilo of cast iron | 3.3 h, with charcoal | 0.19 h, with coke |
| A steam shovel: 28 t of iron, an engine, 8,000 hours | 125,000 h | 22,000 h |
| A cubic metre dug, carried 500 m and placed | 6.0 h by spade and cart | 0.33 h by the dear shovel, 0.20 h by the cheap one |
| A kilometre of line, with 40 m³ of earth a metre | 270,000 h | 37,000 h |
| What 20 km of that line adds to a tonne of coal, at 200,000 t a year | 3.5 h | 0.5 h (a tonne at the pit is 22 h) |
| A tonne of iron made with that coal | 194 h | 189 h |
| The next shovel, and the next cubic metre by shovel | | a sixtieth less again |

**What it shows.** Once round, the ring gives back a sixtieth: it is real, and thin. The strength is in the breadth. The same cubic metre lies under every canal, road, dock, pit and cellar, and the same iron is in every engine, bridge and rail. One new digger touches all of them in the year it is known, and nobody writes a rule for it. A price list by hand can never do that.

**Two of matter's numbers here I do not believe.** Its shovel has too few hands about it, and its cart's horse eats too much. By the books I could find, the whole job by hand is 3.85 h, and by shovel at least 0.65 h. So a shovel is six times better than a spade at the most, and not thirty. The chain stands either way. Both are among the [mends](#what-matter-must-mend-and-when).

## Homes, works, pits and trains

**A home is two things at once today, and nobody builds either.** A town's square comes with room for people, free, and the families pay rent for the room. Beside that each family buys floor, wall and sawn timber every month, and nothing is left standing. I would keep the rooms and the rent, make the rooms something built, and take the monthly walls away.

- A home is square metres of floor on a square of the map, so many storeys high, in timber, brick, stone, steel or concrete. It is built by the bill, it wears, and it stands until it falls or is pulled down.
- A family rents floor as it buys bread: a little it cannot do without, and more when it has more to spend. Rent is all it pays for shelter.
- Whoever owns the ground builds when a new house's rent pays a tenth of its bill each year and its wear. What is left of the rent belongs to the ground. So where ground is dear they build upward, because one more storey costs less than more ground. Crowding, brick terraces and towers come out of that, and no year is written anywhere. Cheap ground keeps the country's cottages low, by the same rule.

**A works is floor, vessels and machines.** Its floor is the same square metre a home is made of, so many for each hand. Its vessels are its own: a blast furnace, a row of coke ovens, a vat. Its machines are goods it buys. A weaving shed is nearly all floor, a blast furnace nearly all vessel. A vessel's shell grows more slowly than what it holds, so a large furnace costs less for each tonne. That is where the gain from size comes from. The bill is also what the works is worth, to its founder and to a bank.

**A pit is a shaft** as deep as the seam, lined, with an engine to wind and to pump. So deep coal waits for the engine that can drain it.

**A train is bought,** and so are wagons, boats, carts and lorries. They wear out, and they burn coal or eat hay that somebody sold. So the fare holds the price of iron and coal. Today a train costs more when hay is dear, and no less when coal is cheap.

**Upkeep is the same bill, a little each year:** every part over its life, and somebody to tend it. What is not kept wears away. And since what stands is worth its bill less its wear, pulling it down has a price too, for the day a road wants to go through a row of houses.

**More goods, and truer ones.** Nineteen pieces of wall go. About as many machines and vehicles come: cart, wagon, barge, ship, three engines, carriage, excavator, crane, lift, pump. Beside them stands a second list, of some sixty things that are built and are no goods. If one of them turns out not to matter, it is one line to cut.

## Who pays

**Whoever will be paid by it.** For a home that is the owner of the ground, out of the rent. For a works its founders, out of what it earns. For a railway, a canal or a dock those who subscribe, out of a toll in every fare; today they get nothing back ([rules/railways.md](../rules/railways.md)), and piece 9 mends that. For a pit the landowner, out of the royalty. A bridge, a road or a sewer can seldom charge everyone who uses it, so the parish, the town or the state pays from a rate. A turnpike and a toll bridge can, and go with the first kind.

**With today's money** nearly all of it comes from one purse, the landlords' cash. Each kind takes a share of its own from it: a quarter for works, 35 parts in 100 for a railway, 2 for bridges (`firms.rs`, `ways.rs`, `crossings.rs`). I would put everything that is meant to earn in one queue instead, the best return first. Then a town that needs houses builds houses, and one that needs a railway builds that.

**With banks** the purse is deeper. Whoever builds puts in a third, and a bank lends the rest against the thing itself. The loan falls due as the thing wears. The banks page is written to read this same bill.

## To 2050

Each step is an idea the game finds or hears of. The years are a ruler for reading the table, and no rule reads them. Sizes grow by practice: nobody builds more than twice the largest that stands, be it a span, a tower or a furnace. A star marks what matter has no recipe for yet.

| | 1750 | 1850 | 1950 | 2050 |
|---|---|---|---|---|
| Digging | spade, cart, black powder | steam shovel | excavator, lorry, rock drill, dynamite | boring machine, electric digger* |
| Bridge | stone arch, timber | iron girder, chain | steel truss and cable, reinforced concrete | prestressed deck*, cable stays* |
| Home | timber, stone, brick | brick terrace, gas and water laid on | steel or concrete frame, lift, wires | insulated walls, heat pump, rooms made in a works* |
| Works | mill, charcoal furnace | engine house, coke furnace | assembly hall, power station, refinery | chip works, data centre, battery works |
| Road | worn track, broken stone | macadam | tar, trunk road | concrete motorway |
| Railway | horse wagonway | iron rail on oak | steel rail, diesel and electric engines | fast line on concrete |
| Water | river quay*, canal | dock*, iron ship | deep quay*, motor ship | container port |
| Wires and pipes | wooden water main | gas and water mains, telegraph* | pylons, telephone, sewers*, masts* | wind and solar farms, fibre |

## Where it is weakest

- **Matter's numbers.** 896 of its 1,136 rows have never been read against a source. I trust least how much a digger digs in an hour, how many stand about it, and how long it lasts.
- **The true weight of a railway.** A kilometre of plain line is 82 tonnes of iron. Our regions stand alone, and a small one may not be able to make that. I would still not make it light again. A region that cannot yet make the iron should not yet have the railway.
- **Homes that stand** change how every family lives in the game. It is the largest step here, and the one whose detail I am least sure of.

# For the builders

## The file: `data/matter/built.toml`

Written by the export beside `content.toml` (`cargo run -p isostate-matter -- compile`), never by hand.

```toml
[[built]]
key  = "dig"
unit = "m3"
name = "a cubic metre of earth dug, carried 500 m and placed"

[[built.way]]
way   = "by steam shovel"
needs = ["make_steam_shovel"]             # ideas of the game the town must know
work  = "earthworks and tunnels"          # matter's kind of work: whose hours they are
hours = [0.15]                            # hands' hours for one unit
heat  = [0.0009]                          # in the game's unit of heat, bought as the cheapest fuel
goods = { steam_shovel = [0.00000125] }   # its wear: one shovel over all it digs in its life

[[built]]
key  = "pier"
unit = "m"
name = "the piers under a metre of line"
size = [10, 20, 30, 50, 70, 100, 150]     # metres tall

[[built.way]]
way   = "solid, of brick"
parts = [ { of = "brickwork", amount = [17.2, 48.5, 97.3, 262, 540, 1230, 3350] } ]
```

1. **One size.** A thing has at most one measure: a pier its height, a tunnel its cover, an arch its span. What differs otherwise is another thing (`tunnel_rock`, `tunnel_clay`) or a part.
2. **A list has one number for each size, or one number for all.** A list that is shorter than `size` stops where that way stops: past it, it cannot be done so.
3. **Between two sizes** every amount goes straight in the logarithm of both, as matter's `templates::on_grid` does. Under the first size, the first size's amount.
4. **Parts stand before wholes** in the file, so one pass prices everything. A part names the thing, its size and how many of it.
5. **Goods are the game's goods** in the game's units, folded by `compile::Folder` as a method's inputs are. Two kinds of good are folded and never named: what stands where it is made (`mat_brickwork_*`, `mat_ashlar`, `mat_*concrete`, `floor`, `envelope`), and a horse's work, which becomes grain, hay and care by `draught.toml`'s yearly keep.
6. **A machine is a good among the goods:** the share of it worn out by one unit of the work. No other machine hours are written. This is the link that makes a cheaper digger a cheaper cutting.
7. **`life`** is years until it must be made again. A way with no `life` of its own lasts as its parts last. A cutting lasts for good.
8. **`needs`** are ideas by the game's names. A key of matter's that is no idea of the game yet leaves its way out, and the export prints which.
9. **No year, no price and no choice is in the file.** Ground is not in it either: nobody makes ground. What a thing stands on follows from its size, and the game's own rent prices it.
10. **Hours are the ones the row writes** (`Row.labour`, `principles::build_hours`), not `tasks::split_with`'s, which drops them for these kinds.

## The reader and the builder

`crates/isostate-core/src/bill.rs` is the one place that reads and prices a bill. Nothing else in the game may hold an amount, a wage share or a price for something built.

```rust
pub struct Ask { pub thing: usize, pub size: f64, pub amount: f64 }                          // one thing asked for
pub struct Bill { pub goods: Vec<f64>, pub heat: f64, pub hours: Vec<f64>, pub wear: Wear }  // what it takes; what wears out in a year
pub fn price(b: &Built, town: &Town, thing: usize, size: f64) -> (f64, usize);               // the money for one, and the way taken
pub fn bill(b: &Built, town: &Town, asks: &[Ask]) -> Bill;                                   // walked down by the ways `price` takes
pub fn money(bill: &Bill, town: &Town) -> f64;                                               // equal to the sum of the prices
```

- The way is chosen at each level by itself, parts first: brick piers may carry iron girders. A way that needs a good nobody sells there costs without end. What a town knows is the firms' own test (`State::know` over 0.02).
- **Piece 2 changes the choice: cheapest to own, not to buy.** The way taken is the one that costs least a year: its price times the rate (0.10, [given.md](given.md)) and what wears out of it. `Town` gains `rate`, and `price` gives money, year and way. Without this, timber beats everything that lasts.
- **Piece 2 adds `keep` to a way,** in the form of `parts`: what it asks for every year it stands, such as a lengthman's year on a metre of track.
- **Piece 2 adds what stands:** `Stands { bill, left }`, one for each line, bridge, works and square of homes, its goods kept as a short list. Each year its owner buys its wear and its keep. What is not bought comes off `left`. Under a half (my number) it is shut, and mending costs what is gone. Its worth is `left` times the lower of what was paid and today's bill, which is the banks page's rule.
- **Piece 3 adds `stood` to a thing whose size is dared,** a span, a height, a furnace: the largest of 1750, with its source beside it. The region keeps the largest it has built, by any way, and nobody builds more than twice that.

`ways::Project` is the one builder: goods still to buy (`need`, `order`), hours still to do (`works`, `works_left`), the gang (`take_gangs`, `pay_gang`), the cash and who put it in. A bill's goods go into the first and its hours into the second. Heat is bought as the cheapest fuel of the month.

## What matter must mend, and when

- **Now, a small piece by itself: the lost hours.** In `kinds.toml` the kinds `inventions`, `machine`, `plant`, `structures`, `buildings`, `ways and waterways`, `vessels and hulls` and `lines` give no `total`, so `tasks::reads_total` rebuilds their hours from carting, counting and drawing alone. Give them `total = "written"` and export again.
- **With 1:** the shovel's crew. 0.15 h a cubic metre is six people at 40 m³ an hour, with no trains' crews and no gang at the tip; read Hermann 1894 ([Project Gutenberg 47187](https://www.gutenberg.org/ebooks/47187)). The cart, whose horse takes half a day to carry one cubic metre 500 m. An idea of its own for the excavator.
- **With 2:** track is written as a million tonnes wear it. Write it as laid, and its wear apart. Iron rail and steel rail are one good today and last very differently.
- **With 3:** spans from 5 m. The load by what crosses, where today it is always 12.5 t a metre. Piers in water, foundations, abutments. A ferry. Prestressed decks and stays.
- **With 4:** a lock for narrow boats beside the river barge's 60 by 10 m, and a metre of quay by its depth. **With 5:** a road as laid.
- **With 6:** a building's first cost apart from a century's renewals. Foundations. Timber held by the length of its stick, and fire as a shorter life. The climbing of its people out of the bill, since it is time and not brick: it lowers what a top floor lets for, until there are lifts.
- **With 7:** plant for 40 kinds of process. **With 8:** a shaft by its depth; timbering and pumps for tunnels in soft ground, which come out at a third to a fifth of history. **With 10:** sewers, masts, substations.

## The pieces

Two builders can work side by side: 1 to 5 are the ways, 6 to 8 the roofs. Matter's halves of 6, 7 and 8 can start now; the game's halves need what piece 2 adds to the reader. 9 needs 2 and 4, 10 needs 6, 11 comes after 7. Each piece takes the old rule out in the same commit. Each is judged by reading, by the small tests named here, by the quick set and by ten years from each start, as the first rule says. After each, cut what it made idle.

1. **The railway's earth, viaducts and tunnels** (being built, in two halves).
   - *Matter:* `built.rs` writes `dig`, the materials laid, `arch`, `girder`, `pier`, `viaduct`, `lining` and `tunnel` out of the rows of `templates.rs`. *Tests:* the file is what the export writes; every part, good and idea exists; walked at matter's own prices a viaduct and a tunnel cost what `templates::card` says; the ten works of `data/works.toml` keep their place (`tests/card.rs`).
   - *Game:* `bill.rs`; the finder's five numbers (`finder::BuildStep`) are read off `price` once a year at the line's home town; the survey (`rail_course::survey`) adds up what a course asks for and the project gets the bill. *Tests:* `money` equals the prices; dear bricks turn a viaduct to stone; a town that does not know the shovel digs by hand; cheaper iron makes a cheaper cubic metre by shovel.
   - *Goes:* `EARTH_HM`, `DECK_HM`, `VIADUCT_HM`, `TUNNEL_HM`, `COVER_HM`. Their sources become rulers in matter's `works.toml`.
2. **The plain line and its keep.**
   - *Matter:* `track` laid, by axle load; `track_worn` by a million tonnes; `track_kept`, a lengthman's year; `station`. *Game:* the three additions to the reader above; the survey asks for every metre; the owners buy the wear and the keep, as on `rail-true`.
   - *Goes:* `cost_mult`, `rail_rails_per_cell`, `rail_timber_per_cell`, `rail_stone_per_cell`, the three tenths for wages, the ground prices of `railways::build_cost`, and from `rail-true` `UPKEEP_HM`, `TRACK_LIFE`, `RUINED_COST`, `YARD_M2`. *Tests:* a kilometre weighs what matter's track weighs; an idle line loses its sleepers and not its rails; steel rails are laid where they cost more and last longer.
3. **Bridges and ferries,** on the branch `steep-2`.
   - *Matter:* `deck_road` and `deck_rail` by span, `pier_water` by depth, `abutment`, `ferry` with its crew as `keep`. *Game:* a crossing tries every number of spans and takes the cheapest with its piers. Approaches are `dig`.
   - *Goes:* `bridge_stone`, its `wages`, the flat `ferry`, `longest_span`, `bridge_hands`. *Tests:* `steep-2`'s nine real bridges; deep water makes fewer, longer spans; no span passes twice the longest that stands; a ferry costs its crew though nobody crosses.
4. **Canals, locks and quays.**
   - *Matter:* `canal` by the metre, `lock` by its rise, `quay` by its depth. *Game:* `canals::promoted` reckons from the course already, so its asks go to the bill; a berth asks for metres of quay and for cranes, which are goods.
   - *Goes:* the canal's stone, bricks, timber, clay and wages by the square, `lock_cells`, `EARTH_CELLS`, `take_navvies`, `count_navvies`, a project's `navvy_pay`, and `hand_months` in `data/ports.toml`. *Tests:* a flat canal asks for no lock; a deeper quay takes more stone a metre; the canal and the railway hire one kind of gang.
5. **Roads.**
   - *Matter:* `road` laid and `road_worn`, by surface. *Game:* a made road, a turnpike, a trunk road and a motorway ask for the same thing by kind, and an unkept one goes back to earth.
   - *Goes:* `courses::EARTH`, `TURNPIKE_STONE`, `TURNPIKE_WAGES`, `highways::SURFACE`, `highways::WAGES`. *Tests:* tar is laid when it is known and pays; a road nobody pays for wears out.
6. **Buildings, then homes** (two builders, matter's first).
   - *Matter:* `building`, a square metre by storeys, in timber, brick on timber floors, stone, steel frame and concrete frame, out of `floor`, `wall`, `roof`, `foundation`, `stairs` or `lift`, `services`.
   - *Game:* each square keeps its floor, its storeys and what is left of them. The need for shelter is met by floor at its rent. The rent clears the town's floor from the first year, by the rule that starts in 1900 now. Once a year each square finds the storeys that leave the most for the ground: the rent less the climb, less the bill's cost a year. If that beats what the ground earns, its owner builds, on free ground first, then in place of what leaves less.
   - *Goes:* `d_new`, `d_old`, `d_old_growth`, `tau`, `works_room`, `dens_rate`, `floors`, `floors_frame`, `urban_rent_rate`, and thirteen goods: `shelter`, `floor`, `envelope`, `line_house`, `pipe_water_main`, `building_1` to `building_80`. *Tests:* a family pays for shelter once; no rent, no house; dear timber turns walls to brick; dear ground builds upward; a house nobody keeps falls.
7. **Works.**
   - *Matter:* `works:<method>`, its size what it makes in a month and its first size the least works. First a pass that gives all 51 kinds their floor by the hand and their machines by power. Then the vessels from sources, in groups that builders can take side by side: iron and steel, chemicals, cloth, clay and glass, engines and cars, food. *Game:* founding asks for the bill at a size, and growth for the difference. The goods come, then the hours are worked.
   - *Goes:* `PLANT_YEARS`, `plant_worth`, `caps::PlantWorth`, the 15 per cent on founding, the one `depreciation`, `MACHINES_PLANT_SCALE`, `capital` in `content.toml`, and the six goods that are laid walls (`mat_brickwork_*`, `mat_ashlar`, `mat_*concrete`). *Tests:* founder and lender read one worth; twice the furnace is less than twice the iron; a works whose walls are not up does not run.
8. **Pits.** *Matter:* `shaft` by depth, its lining, its engine; what lies over an open pit is `dig`. *Game:* a working has a depth, from its deposit, and goes deeper as the shallow part is worked out. *Goes:* `mines.sink`. *Tests:* the shallow seam is worked first; deep coal waits for a pump.
9. **What moves,** on the branch `carriage-sourced`. *Matter:* cart, wagon, barge, ship and the engines chosen as goods in `choices.toml`; `haul`, a tonne carried a kilometre by each way, with its feed or fuel, its crew and its wear. *Game:* a fare is the price of a haul where the carrier lives, and a toll to the way's owners: what the way costs them a year over the tonnes it bears (it can come earlier, with the banks page's companies). Carriers buy what they burn and wear out. *Goes:* `RAIL_COST`, `RIVER_COST`, `SEA_COST` and `ROAD_MULT` as prices. *Tests:* dear hay raises the cart's fare and not the train's; cheap coal lowers the train's; the coal is bought from a pit; an idle line earns its owners nothing.
10. **Wires and pipes.** *Matter:* `line` by its power, `main` by its bore, `telegraph`, `fibre`, `mast`. *Game:* current, gas and water reach a town by a line somebody built, and a home by its `services`. I found no line or main in the core's sources today. *Tests:* no line, no light.
11. **One queue for the money,** or with banks if they come first. *Game:* all that is meant to earn stands in one list in its town, by what it earns over the rate and its wear, and the purse goes down the list. *Goes:* `invest_frac_lord`, the 0.35 and 0.08 of `ways::subscribe`. *Tests:* a town short of rooms builds homes before a line that earns less.

## Questions, each with my answer

- **Who chooses the way?** The game, at the town's prices. Matter says only what can be done.
- **Are walls goods?** No. Bricks are. ([matter-plant-bills.md](matter-plant-bills.md) lets a works buy brickwork by the tonne; piece 7 ends that.)
- **What holds back a size?** Practice, not a date. From memory, the longest span stood at 43 m in 1756, 72 in 1796, 137 in 1820, 176 in 1826, 486 in 1883, 1,067 in 1931 and 2,023 in 2022. Most records passed the last by less than half, the boldest by a little under twice.
- **How long does building take?** Each kind keeps the months its builder plans for, until banks give waiting a price.
- **Who employs the masons?** Whoever pays. A contractor can come when there are banks to borrow from.
- **What stands in 1750?** All that the opening's people and trades need, half worn, paid for by nobody.

## Read, sourced, guessed

- **Read today:** the table of what is there, on 0.10.0; matter's rows; the hours lost (`content.toml`'s comments beside `inventions.toml`); the branches `rail-true`, `steep-2` and `carriage-sourced`, partly by their builders' accounts. The count of unread rows is the Edit physics page's.
- **From sources:** earth by hand at 3.85 h (Gillespie 1847, Vose 1857, read by `rail-true`'s builder). Seen only in a search's summary, not opened: Hermann 1894, a shovel's 600 cubic yards of damp clay in a day of average delays, and 6½ to 7 cents a yard for the men about it.
- **From memory:** 15 cents an hour for those men, which makes 0.6 h of the 0.65; the longest spans. **Guessed:** a shovel's life of 20,000 hours at 40 m³ an hour; the chain's 40 m³ a metre, 20 km and 200,000 t, with 3 per cent a year for the line's wear.
