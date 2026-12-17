# The compile, part by part: what matter will write into a world's content, and what stays by hand

Written on 11 December 2026, read from `main` at a42e8f53, the commit that landed M2. Every line number on this
page is `main`'s at that commit, and they move. It is the page that the route's first step asks for, "a page that maps the compile: land
sectors, heat by band, needs" ([matter-route.md](https://github.com/wilsoniumite/isostate/blob/v0.6.0/docs/designs/matter-route.md), "When", point 1), and it answers one question
of that step: what must the core gain to take matter's content? It builds nothing and changes no code, and no
island moves.

It will go stale as two pieces change the keys it describes. M2, physical units, landed as this was written
([units.md](units.md)): every good now has a mass a unit, `unit_t`, or says why it has none, `no_mass`, and
nothing in play reads either. Roles part 2 (11 December 2026) gives every method and sector card a list of
outputs and the sector's card three words ([core-interfaces.md](core-interfaces.md), interface 1), and is not
on `main` as this is written. Where a key "comes with roles part 2", it is not yet a key the core reads, and
where a hard name "goes with roles part 2", it is still in the code today.

## In short

- **16 December 2026. A smith's hours survive the hand pass.** For tools and machinery the workshop sets the total. The hand pass divides those hours among tasks. Inferring the total from the tasks we could read had left almost nothing for forging. The smith and the powered shop now have separate rows. Where an engine powers the preparation of its own coal, the compile charges the gross work needed to give the net drive. For a fraction `f` spent on the fuel itself, each MJ delivered takes `1 / (1 - f)` MJ at the shaft. If the inputs use up the whole output, the compile records the unsatisfied demand. See [the workshops](https://github.com/wilsoniumite/isostate/blob/v0.6.0/docs/worlds/matter.md#the-workshops-16-december-2026).
- **15 December 2026: the compile is built and its world played.** `data/worlds/matter/`, compiled from the hand file by `cargo run --profile work -p isostate-matter --example compile`, plays the gate's areas to 2050 on both starts with no failed run, and is not the game made richer: matter's goods cost 0.002 to 0.05 of the game's hours while carriage costs what it did, so carters take a quarter of the hands, and a kept saw pit that never hires starves the machinery and the railway ([../worlds/matter.md](https://github.com/wilsoniumite/isostate/blob/v0.6.0/docs/worlds/matter.md)).
- **The form the core reads cannot hold most of what the route says matter writes.** Of the route's five
  contents (goods with a mass, methods with several outputs, plants with a life, deposits, ideas with parents
  and sources), the goods' mass has had its key since M2 landed today, plant has half of one, and three have
  none: several outputs (whose key comes with roles part 2, and which a run then refuses until step 5's
  market), deposits, and ideas' parents and sources. Every content file is read with `deny_unknown_fields`
  (`crates/isostate-core/src/tree.rs`:138-264), so a file that writes any of them is refused, not merely
  ignored.
- **So the compile writes two things.** An overlay in today's keys (`tree.world`), which re-keys today's 30
  goods and 51 methods by name and plays with no core change, so that the world of today's goods can be played
  in January; and a sidecar beside it, read by nothing in a run, which lists line by line what those keys
  cannot hold. The sidecar is the requirement list of interfaces 1 to 3 and of the keys no agreed piece adds
  (it held M2's lines too, until M2 landed), and each core piece that comes later is measured by how many of
  its lines go.
- **What matter can say of today's content.** Of the 30 goods, 25 are written by matter's rules and templates,
  3 only by its hand-written top layer (machinery, electrical goods, care as things) and 2 not at all
  (services, beer). Of the 51 methods, 38, 6 and 7 (services, the brewhouse, the steam brewery, the emporium,
  oil from coal, the offices and the care homes).
- **The core holds its content by name in many places.** 34 lookups of a good by name that panic when the name
  is missing, in 12 files; five ideas, the woods, the works of 1750 and the families' trades by name; two needs
  by position; seven sectors. A compile that re-keys today's names keeps all of them; any other world meets them.
- **Ten silent skips**, where a content says something and the core passes over it without a word; and
  **four sets of hand fits** that the gauge should count as chosen: the ideas' thresholds, the machines for
  tasks, the island's own years abroad, and the sources of history's years, which live only in comments.
- **At 300 goods and 1,200 methods** the books alone reserve about 1.35 GB an island at the start, against
  about 79 MB today, worked from the tables' shapes and not measured.
- **The compiler is about 25 pieces**, at the top of a critical reading's 20 to 25 and well above an earlier
  reckoning's 14: each of the parts this page maps is one to two pieces of its own.

## How content reaches a run today

```text
 data/content.toml, stage 0 ──► content_from_str ──► machines_content ──► tasks::fill    = default_content()
   (tree.rs:460, content_of)      (content.rs:596-622:     (the classes of task,
                                   bessemer and the steel    data/tasks.toml)
                                   rail mill's plant x 0.3,
                                   five thresholds)
                                                                   │
 stages 1 to tree.stage of the same file, laid by name ◄──────────┘   (tree.rs:403-454, lay_all)
   tree.leave_out: names of stages 1 and on only (:414-421)
   tree.world:     a file laid after the tree, its entries read at stages 1 to tree.stage (:433)
                                                                   │
 files(): abroad.file, tasks.file, each read in place of the one built in (:802-813)
                                                                   ▼
                                 the content a run plays  (tree::game_content_at(6), tree.rs:818-821)

 --content FILE: the file's stage 0 alone (content.rs:567-570): no machines_content, no table of tasks,
                 and tasks.file is then refused (tree.rs:807-809).
```

The content a run plays is not the file: `machines_content` changes two methods' plant and steel and five
thresholds, and the stages lay over each other by name. Everything on this page about today's content is read
from the content as played at stage 6, the game's ceiling, under the game's rules (`tree.causes` off, the
ideas of medicine laid since the people are played): 30 goods, 107 method entries for 51 methods, and 15
inventions, so 66 ideas.

## What the compile writes

```text
 matter's data (crates/isostate-matter/data/)              the hand file (one, named, every number counted
 elements, minerals, deposits, materials, inventions,       as chosen): needs' bare living and shares,
 history's years, and the source check's verdicts           services, care, beer, shops and offices, the
                │                                           classes of task and presence, words
                └───────────────┬───────────────────────────────────────┘
                                ▼
                      the compile (runs once a world, never in the month)
                                │
   data/worlds/NAME/            ▼
     params.toml      tree.world, tasks.file, abroad.file, tree.stage = 6
     content.toml     the overlay, in today's keys: 30 goods, 7 sectors, 51 methods, 15 inventions, by name
     tasks.toml       every method at work in a kind, and the machines for tasks
     abroad.toml      each idea's year abroad, from history
     sidecar.toml     what today's keys cannot hold; read by nothing in a run
```

The world folder is the form `docs/worlds/README.md` describes ([../worlds/README.md](../worlds/README.md),
"What a world is"). The sidecar is new and the core does not read it; `tests/worlds.rs` would read the folder
whole, as it reads every world kept there.

## Part by part

For each part of the content the core reads: (a) what the core reads today, (b) what matter holds, (c) how the
compile writes it, (d) what today's keys cannot carry, which goes to the sidecar, and (e) the core change it
waits for.

### Goods

**(a) Today.** Each good is an inline table in `[meta] goods` (`data/content.toml`:76-107; read by
`tree.rs`:160-178). A new good must give `name`, `label`, `weight`, `price` and `color` (`tree.rs`:526-531);
it may give `decay` (its monthly loss of stock), `stock0` (its opening stock a head), `stock_months` (the
months of sales the merchants mean to hold; 0 is a good that does not keep), `traded` (false: made where it is
used), `opens_dear` (it opens at its ceiling price) and `begins` (the idea it comes with). Since M2 every good
of the game's content also says `unit_t`, the tonnes a unit weighs, or `no_mass`, why it has none; nothing in
play reads either ([units.md](units.md)). Three of the older keys matter more than they look.

- `weight` is carriage bulk a unit, not mass: what a unit costs to cart beside a unit of grain. Freight is the
  freight rate times the good's weight times the path's cost (`crates/isostate-core/src/econ.rs`:648 and
  :1411). Since 11 December the game's rules turn on `carting.sourced`, so a step by river, sea, canal or
  harbour costs what history says it cost beside the turnpike ([../rules/modes.md](../rules/modes.md)); weight
  is what turns those costs a step into a cost a unit.
- `price` is the base price. It is the opening price, and it also sets every price's floor, 0.05 of it, and
  ceiling, 40 times it, both riding on the cost of living (`params.rs`:813-814, `longrun.rs`:155-170). A good
  that opens dear sits at its ceiling until someone makes it.
- `stock_months = 0` throws away at the month's end what was not sold: electricity and care today.

**(b) Matter.** Each good is a material, a compound or a product of a template, with its atoms, so it has a
mass; the row that makes it has a cost in hours a kilogram. M2's units say what a unit of each of today's goods
weighs: `unit_t` in tonnes for 25 of them, and `no_mass` with its reason for the five that have none
(services, building work, town gas, electricity and care). M2 found that for every carted good `weight`
already reads as mass relative to grain, a unit of grain being a month's bread grain for one person, 18.1 kg.

**(c) The compile.**

- `name`, `label`, `color`: today's, by name, for the 30 goods it re-keys; a new good's label from matter's
  name for the material, and its colour from the hand file.
- `weight` from mass, by one rule: **a carted good's weight is its `unit_t` over grain's, 0.0181 t**, to two
  figures, and its `unit_t` is written beside it. That is M2's reading turned round, so today's weights come
  back as they are. A good with `no_mass`
  keeps a weight from the hand file, since its weight is a reason to stay at home, not a load (building work
  12, gas and electricity 20).
- `price`: for the world of January, **today's base price, by name, counted as hand.** History's prices for the
  game's goods are not in the repository (matter's `data/prices.csv` holds five metals as ratios to iron about
  1750 and 1900, written as remembered and not yet read against a source), and the base price is also the floor
  and the ceiling, so a base price from matter's hours would carry matter's errors of level (the land's raw
  goods 17 to 100 times cheaper than the game's, [matter-core.md](https://github.com/wilsoniumite/isostate/blob/v0.6.0/docs/designs/matter-core.md), "The bridge") into every
  opening price and every ceiling before matter is mended. After the move, the base price is matter's
  full-chain hours a unit at 1750's keys, in hand-months of 208 hours, at the wage the content's own comments
  reckon at (2.5 a month, `data/content.toml`:54-55), and the ceiling's work passes to the price abroad
  (below, "Prices abroad").
- `decay` and `stock0`: today's by name, hand. A new good's decay from its material's class by a stated rule
  in the hand file (grain and beer spoil, metals and stone barely); its opening stock nothing, with
  `opens_dear`.
- `stock_months = 0` for energy delivered by wire or pipe and for any good that is an hour of a person's time
  (care); otherwise not written.
- `traded = false` for a good made where it is used: building work, town gas, electricity, care, and any good
  the compile makes of high heat (below, "Heat").
- `opens_dear` for every good whose first row needs a key unknown in 1750; `begins` is the idea that brings
  that key (below, "Ideas").

**(d) Sidecar.** Nothing: since M2 landed, `unit_t` and `no_mass` are keys. Before it, each good's mass was a
line here, thirty in all.

**(e) Waits for.** Nothing for the mass, which M2 brought. Interface 3 for the ceiling to become a price abroad, and interface 2 for a
good made jointly to fall below a twentieth of its base price ([core-interfaces.md](core-interfaces.md)).

### The seven land sectors

**(a) Today.** Each sector's card gives `label`, `good`, `alpha`, `A`, `field` and `class`, all required for a
new sector (`tree.rs`:598-605), and `digs` and `mine` (`data/content.toml`:259-333). A square's output is
`A * f * L^(1 - alpha)` of its one good, f being the square's field, and the land's rent is the alpha share
(the file's own words, `data/content.toml`:249-250). The field is one of seven the world makes by name:
fertility, pasture, forest_pot, rock, clay, ore and coal (`world.rs`:53-64), any other a panic; "forest" is
read as the current tree cover, not a world field (`land.rs`:162-164). Deposits are not content: they are
those fields square by square, worked by pit heads under the mines' rule
([../rules/mines.md](../rules/mines.md)). Roles part 2 reads the farm, the pasture and the woods by their field
and refuses a sector whose field the world does not make when a game is made.

**(b) Matter.** Nature rows on sites (farmland, forest, falling water, wind) and mine rows on 64 types of
deposit at grades and depths (`crates/isostate-matter/data/deposits.toml`), each with its hours a tonne at the
face. The animals are written twice: once whole, a row with several outputs, and once split by value in the
markets of 1750 to 1900 (`src/living.rs`:229-241: of a sheep's keep, wool carries a quarter, meat a half,
tallow and hide a tenth each).

**(c) The compile.**

- **alpha is the site's share of cost at matter's rents**: in matter's recursion at 1750's keys, the rent of
  the site a unit of the sector's good takes, over that rent plus the hours at the wage. Rents are what the cost
  recursion (Leontief's and Sraffa's) gives the scarce sites, so this is matter's own number, not a choice.
- **A is from the hours a tonne at the face, with carting and dressing** (the carting and depth mends write
  those): set so that a square of the field's mean value on the world, worked by the hands such a square holds
  at 1750's wage, takes matter's hours for a unit, a unit being M2's mass of the good.
- **The field** stays the world's. The compile writes which of matter's deposit types each field stands for:
  ore for the four kinds of ironstone and iron ore, coal for the five coals from peat to anthracite, rock for
  limestone, dolomite and silica sand, clay for fireclay and kaolin. On Earth those fields come from the globe,
  as now.
- **The pasture** is written from matter's split row for wool: wool carries its quarter of the sheep, and the
  rest of the sheep goes to the sidecar. So food stays grain alone, as it is today.
- **Standing wood** (16 December 2026). The thirty-good world writes `forest_capacity` when it writes
  the land. Take the air-dry tonnes of wood standing on a hectare in full cover, multiply by 400 hectares
  and divide by the tonnes in a unit of timber. The core applies the share of the square and its cover
  when the woodmen cut. The yield each year, the initial stock and any salvage from clearing are three
  different quantities. Only the stock per square is set here.
- **Delivery** (16 December 2026). Where the hand file gives `delivered_h_t`, the good starts the price
  calculation at this local value in hours of wages per tonne, converted by the unit's mass. It includes
  the land. Keep the hours worked for the calculation of A and the table of labour. Only timber has
  such an estimate so far. The [woodland comparison](https://github.com/wilsoniumite/isostate/blob/v0.6.0/docs/worlds/matter.md#standing-wood-16-december-2026)
  separates its effect from the change in stock.

**(d) Sidecar.** Each deposit type folded into a field, with its grade and depth (13 lines for today's four
fields that dig); every type with no field (copper, tin, lead and zinc among them) as unplaced; the sheep's
outputs beyond its wool (meat, tallow and hide, and the manure's nitrogen, phosphorus and potash: six lines);
each sector's rent from matter beside the alpha it implies.

**(e) Waits for.** Copper, tin, lead and zinc cannot be placed without a core change: the world has no field
for them and `World::field` panics on a name it does not know. Deposits as content need a change in the world
and the globe and in the core, which no agreed piece makes. The pasture's mutton waits for interface 1, whose
key comes with roles part 2, and for interface 2's market, without which a run refuses two outputs. With roles part 2
an eighth sector runs and is read; the tasks rule's list of sector names (`tasks.rs`:91) and the count
of the land's hands by sector number (`sim.rs`:468) still take seven.

### Heat by band

**(a) Today.** `[heat]` gives each fuel one value, units of heat a unit (`data/content.toml`:237-247: timber
1.0, charcoal 1.8, coal 2.4, electricity 5.0, oil 3.5), and the fuels are the goods with heat above nought
(`content.rs`:430-433). A method has one `heat`, units of heat a unit of its good. A works' heat is bought as a
logit over every fuel by its price a unit of heat, of width 0.2 (`econ.rs`:101-118, `params.rs`:807), so any
fuel serves any heat. The logit keeps fixed buffers of eight (`econ.rs`:103-104), and a ninth fuel indexes past
them and panics. Furnaces that reduce ore take their fuel as a named input with heat nought: the charcoal
furnace takes 2 charcoal a unit, the coke furnace 2.3 coal.

**(b) Matter.** Thirteen bands of temperature, from 200 to 3,000 C (`crates/isostate-matter/src/energy.rs`:25).
A process at T takes heat from the first band at or above T, and heat of a band may serve the band below. A
fuel's flame, from its atoms and its blast, bounds the band it reaches, and a furnace held near its reach
delivers little of a fuel's heat (`energy.rs`:1-20).

**(c) The compile.** One cut, by a stated rule: **the cut is the highest band that every fuel of the world
reaches with a natural draught**, read from matter's flame.

- At or below the cut, heat goes to the core's heat: the method's `heat` is its megajoules a unit over the
  megajoules of a unit of the core's heat (timber's, at 1.0), and each fuel's value is its megajoules a unit on
  the same scale. Nothing is lost there, since every fuel reaches it.
- Above the cut, heat is a good made where it is used. In the form the core already has, that is the furnace
  taking its fuel as a named input with heat nought, one method for each fuel that reaches the band, as the
  charcoal and coke furnaces are today. Where a band's heat is better written as a good of its own (heat at
  1,600 C, say, made from whichever fuel reaches it), that good is `traded = false`.
- No more than eight fuels: the compile folds fuels of the same use (the coals into coal) until the buffer
  holds, and lists what it folded.

What is lost: below the cut, nothing; above it, the core's logit can no longer move a furnace from one fuel to
another as prices change, only the slower choice between methods can. And everywhere, today, no fuel is ever
barred from a temperature: under the core's heat, a unit of heat from wood serves a glass furnace as well as
one from coal, which matter's bands forbid.

**(d) Sidecar.** Each method's band and its heat in megajoules: 32 of today's 51 methods take heat. Each fuel's
reach, the highest band its flame serves: 5 lines. Each fuel folded into another.

**(e) Waits for.** None of M2 and interfaces 1 to 3 brings bands: a band on a method and a reach on a fuel are
new keys, with a logit that leaves out the fuels that do not reach. The buffer of eight is a mend of a few lines
in `econ.rs`, which a world of more fuels needs first. Step 5's "each plant keeps its fuel for life"
([matter-route.md](https://github.com/wilsoniumite/isostate/blob/v0.6.0/docs/designs/matter-route.md), "When", point 4) meets the same rows.

### Needs

**(a) Today.** `[services]` gives the needs' `names` and `labels`, their bare living a head a month
(`subsistence`), the shares of the budget above it (`shares`, `shares_rich`, `shares_lean`, `lord_shares`),
the logit's width within each need (`theta`) and each good's `props`, the units of a need a unit of the good
serves (`data/content.toml`:147-235; read by `tree.rs`:185-199). At stage 6 there are nine needs: food, warmth
(shown as "Fuel and light"), shelter, clothing, implements, comfort, table (shown as "Drink and groceries"),
wares (household goods) and care. Food has one way, grain; comfort one, services; care one, care; table two,
clothing two, implements four, warmth six, shelter six, wares seven. The lists may only grow, the old names
first and in their order (`tree.rs`:703-706). Two needs are read by position: need 0 is food, which feeds the
people, and need 4 implements, which makes every land worker better (`econ.rs`:1660-1665). Engel's richer set
names six needs (`engel.rs`:125-126).

**(b) Matter.** Nine needs too (`crates/isostate-matter/src/needs.rs`:17), but not the same nine: food,
warmth, light, shelter, clothing, implements, table, wares and carriage. Matter splits light from warmth, has
carriage, and has neither comfort nor care. Its basket a head a year is physical (food in megacalories, floor
in square metres, light in lumen-hours, carriage in tonne-kilometres) and is "a stated stand-in, not history"
(`needs.rs`:5-10).

**(c) The compile.** Properties from physical ones, each by a rule written once:

- **food by energy**: a unit of a food serves its megacalories over those of a month's bread grain, M2's unit
  of grain, which is food 1.0 today;
- **warmth by megajoules**: delivered in a household's grate or stove, over timber's; and light, which the core
  keeps inside "Fuel and light", folded in at one value of a lumen-hour in megajoules, a number in the hand
  file. Gas's 4.5 and electricity's 11 today are that value by another name;
- **shelter by floor**: square metres a unit, from matter's building template;
- **clothing** by kilograms of cloth worn, **implements** by matter's implement;
- table, wares, comfort and care by hand, since matter's wares are a template of round numbers and it has no
  comfort or care.

Carriage is left out: in the core carriage is the carters and the ways, bought by works, never a need of a
household. The bare living and the shares stay hand data. The compile keeps food at position 0 and implements at
4, and the six needs of stage 0 first and in their order.

**(d) Sidecar.** Light as its own need, in lumen-hours, and carriage as a need; the basket's physical amounts by
era, which nothing reads; each need with a single way, and its reason (food: grain alone until mutton; comfort:
services; care: care).

**(e) Waits for.** Interface 4, demand by need, is the core's form already
([core-interfaces.md](core-interfaces.md), interface 4). Which need is food and which implements, and Engel's
set by name, want a role on the need's line, a new key that no agreed piece adds (the inventory's second
"cheapest generalisation", [../worlds/inventory.md](https://github.com/wilsoniumite/isostate/blob/v0.6.0/docs/worlds/inventory.md)). Food's second way waits for the
pasture's mutton, so for interfaces 1 and 2.

### Methods

**(a) Today.** A method's card (`tree.rs`:217-264) gives `label`, one `output` (`content.rs`:448-449),
`inputs` (units of each good a unit), `heat`, `labor` (worker-months a unit), `capital` (units of each good a
unit of monthly capacity), `K0` (the size at which it is reasonably efficient), `known`, the learning numbers
`A0`, `Q0` and `b` (the works' skill is `A0 * (1 + Q/Q0)^b` on what the method has made, capped:
`firms.rs`:37-38), `discover`, `headline`, `story`, `group` (the family trade), `seed`, `target`,
`found_after`, `causes`, `per_head`, `medicine`, `ground` and `ground_history`. `site` is read and ignored.

Three things a compile must know about these numbers:

- **They are bases.** Each month a works' inputs are multiplied by `(1 + 0.1r) / prod^0.35`, its heat by
  `(1 + 0.2r) / prod^0.5` and its labour by `(1 + 0.8r) / prod`, where r is `min(sqrt(K0/K), 10)` and prod its
  skill (`econ.rs`:171-178; care's labour is the card's at any size). At K = K0 and a skill of 1 a works uses
  1.1 times the card's inputs, 1.2 its heat and 1.8 its labour; fully learnt, 0.68, 0.60 and 0.45.
- **Plant has no life.** Every works' plant wears 4 per cent a year (`depreciation`, `params.rs`:838), and
  works are founded and reviewed at a hurdle of 0.12 (`params.rs`:833). Only the machines for tasks have a
  life.
- **The families' trades are six** (`families.rs`:55-66). The 15 works of stage 0 that a family may own are
  given theirs by name (`families.rs`:88-100), the rest by `group`, which must be one of the six
  (`tree.rs`:674-677).

**(b) Matter.** A row (`crates/isostate-matter/src/menu.rs`:97-110) has a class, inputs, several outputs, the
waste with its atoms, labour in hours, plant as hours, the sites it takes, the know-how it needs, and the
output it is written for (`main`). After the mends, its labour is split by class of task, its plant is a bill
of goods with a life and a least size, and its interest is charged at r = 0.06.

**(c) The compile.**

- **One output, the row's `main`.** Co-products are netted the gasworks' way until interfaces 1 and 2: the
  gasworks' coal "is net of the coke sold back" (`data/content.toml`:964). In order: a co-product that is also
  an input of the row or its chain is netted against that input; otherwise matter's row split by value is
  taken (as for the sheep); otherwise the co-product is dropped, and goes to the sidecar.
- **Labour in worker-months**: matter's hours a unit, at M2's unit, over 208 hours a month
  (`crates/isostate-matter/src/haul.rs`:51).
- **Written for a stated size and skill.** A card is written for a works at its usual size, K0, and at the
  skill it is found with, A0: labour is matter's worker-months times A0 over 1.8, inputs matter's times
  A0^0.35 over 1.1, heat matter's times the root of A0 over 1.2. Then a new works of the usual size uses what
  matter says. A finding comes with it: the core lets size and skill change a works' *materials* too, so mass
  holds at that one size and skill and at no other. A fully learnt works makes a unit from 0.68 of the card's
  ore.
- **Capital as a bill a unit of monthly capacity**: the plant bill's goods over the plant's make a month. Its
  life has no key; every works wears 4 per cent a year whatever it is. Matter charges plant at r + 1/life with
  r = 0.06; the core at the hurdle of 0.12 and wear of 0.04. For a plant of twenty years' life that is 0.11 a
  year in matter and 0.16 in the core; for fifty years, 0.08 against 0.16. Both are given wherever the two are
  set side by side.
- **K0 from the least size**: the plant's least make a month, in units.
- **The learning numbers**: matter has none. For January, today's by name (35 of the 51 methods learn; the
  other 16 carry A0 1, Q0 10^12, b 0, which is no learning), counted as hand. After the move I would remove them:
  matter writes a row by hand and a row by machine and lets the tasks rule bring machines by era, which is the
  gain over time that learning stands in for, and both at once would count it twice. The labour report at the
  move measures it.
- **The family trade** from matter's kind of process: furnaces to iron, spinning and weaving to textiles, pits
  and coal's chemistry to coal, machines to engineering, kilns and building to building, farm and brewing to
  estates; for stage 0's methods, today's by name.

**(d) Sidecar.** Each output beyond the first, with its yield; each plant's life and least size; the size and
skill the cards are written for (one line for the world); the rate matter priced plant at; where mass is not
kept.

**(e) Waits for.** The list of outputs is interface 1, whose key `outputs` comes with roles part 2; a run
refuses a list longer than one until interface 2's market, in step 5. Plant with a life, and the rate, wait for
step 5. M2's masses let a yield be written from chemistry. A material input that does not shrink with size and
skill is a rule of its own, which no agreed piece makes.

### Ideas

**(a) Today.** Ideas are the methods in order, then the inventions (`content.rs`:454-456). An idea is found
by a hazard of 0.18 a year times p⁴ / (1 + p⁴), p the least over its goods of what has been made since 1750
over its threshold ([../rules/tree.md](../rules/tree.md)). A threshold is a number of units, or "xN", N times
the warm-up's mean yearly make (`content.rs`:462-469, resolved at `sim.rs`:671-686; a good not made in the
warm-up gets 10^18, never reached). `target` is history's year, read by no run; `found_after` the first year it
may be found. Five ideas are read by name (`sim.rs`:205-209). An idea has no parents and no source key.

**(b) Matter.** Thirty keys of know-how, each with history's year "for the reader only"
(`crates/isostate-matter/src/capability.rs`:10-41); 140 inventions and 76 ways of the top layer, each invention
with `year`, `abroad` (the core's idea it is, where there is one), `keys` (the know-how it needs besides its
own) and `src`, a mark saying where each number came from (`data/inventions.toml`). So matter holds parents, in
part (an invention's `keys` and the inventions among its inputs), and sources, as marks.

**(c) The compile.** Each of matter's keys that a compiled row needs becomes an idea: the method that first
needs it, or an invention where no method does. History's year goes to the world's table of years abroad, and
to `target`. For today's 66 ideas, re-keyed by name, the thresholds are today's, counted as hand; if the
compiled world's make differs, the fitter is run again on a sweep of it
(`crates/isostate-core/tools/tree_fit.py`, [../rules/tree.md](../rules/tree.md), "The fitter"). Under step 4's
first stage, `tree.causes`, the years are history's and the thresholds give way to causes
([../rules/causes.md](../rules/causes.md)).

**(d) Sidecar.** Each idea's parents and its source: 66 lines for today's world.

**(e) Waits for.** A new key: `parents` and `source` on an idea. No agreed piece adds it; step 4, knowledge and
the clock, is where it belongs. The five ideas read by name need a role each before a world may rename them.

### Prices abroad

**(a) Today.** No good crosses the sea. A ceiling of 40 times the base price stands in for a price abroad
(`params.rs`:814). The world's tables abroad hold years, never prices: `data/abroad.toml` (45 ideas and 13
machines for tasks) and `data/abroad_history.toml` (54 ideas, read under `tree.causes`), and `abroad.file`
reads a world's own in place of the first (`tree.rs`:803-805). The table's reader refuses any part it does not
know (`abroad.rs`:121-126), so a `[price]` part is refused today.

**(b) Matter.** History's prices of five metals as ratios to iron's, about 1750 and 1900
(`crates/isostate-matter/data/prices.csv`), written as remembered; and its own recursion's price of every good
on every world it runs.

**(c) The compile.** On Earth, history's sourced price wherever history has one, each line with its source;
the files in matter's data where those prices and years are to come from (`data/prices.csv`,
`data/history.csv`, `data/inventions.toml`) are to have each row read against its source by this round's
source check, and this page opens none. On another world, Earth's price times matter's ratio of that world's
price to Earth's. A good Earth lacks has no ratio and plays at matter's own price, so matter's errors of level
must be mended, not cancelled. **Never a price abroad for land**: a square, a deposit and a stand of forest are
rationed by rent and never capped ([matter-route.md](https://github.com/wilsoniumite/isostate/blob/v0.6.0/docs/designs/matter-route.md), "Decided, with reasons"). For January,
nothing is written into a run: the ceiling stays as it is.

**(d) Sidecar.** One price path for each good that can be traded (26 of today's 30: building work, gas,
electricity and care are not), with its source.

**(e) Waits for.** Interface 3, built in step 5's door abroad, and a `[price]` part in the world's table that
the core reads.

### Tasks

**(a) Today.** `data/tasks.toml` gives the five classes (haul, tend, clerk, judge, presence, :22-24) and how far
machines may go in each; thirteen kinds of works, each a set of shares by class and a list of methods by name
(:38-123); the land's sectors by name (:134-148); and thirteen machines for tasks, each with its plant, its
running, its minders, its life and its `scale` (from :218). A method no kind names has no classes, and no
machine ever touches it (:33-35); a name the content lacks is passed over (`tasks.rs`:438-443). The header says
"the game's 46 methods" (:34); every one of today's 51 is in a kind. The tasks rule names the seven sectors
(`tasks.rs`:91). Machines are priced at the hurdle of 0.12 and wear of one over their life (the hoist's comment,
`data/tasks.toml`:205). A world's tasks file is read in place of the built-in one (`tree.rs`:806-812);
`--content` has no table of tasks, and `tasks.file` is then refused.

**(b) Matter.** Its rows are written under some eighty class and template names (a grep of the crate's
sources finds 67 to 77, by what one counts). The hooks' kinds file is coming: it groups them into about 35 to
50 kinds of process, each naming its nearest kind or land sector of `data/tasks.toml` and flagged *schedule*
(machines take its hours through the tasks rule) or *keyed* (its rows come already in hand and machine
variants). Each row's hand hours come split by class: hauling from physics, tending, clerking and judging from
the process, presence by hand. The machines' plant and running will come from matter's own bills (the plant
bills and the machines' pieces write them), priced at r = 0.06.

**(c) The compile.** For January, today's file as it is: it names all 51 methods, and a re-keyed world keeps the
names. For a world with methods of its own, the compile writes the world's own tasks file: one kind for each of
matter's kinds, with the shares that matter's hours by class give, the machines from matter's bills, and every
method at work in a kind, since a method left out has no classes without a word. The machines' cost is given
at both rates: matter's 0.06 and the core's `hurdle` of 0.12 (`params.rs`:833).

The split between work bought as energy (lifting, pumping, crushing) and tasks taken through the tasks rule
(handling, hewing, tending, clerking, judging) is the matter session's decision of 11 December, which she may
overrule. Whether new processes should bring tasks that machines reach only as each process is learnt is not
agreed; this page designs nothing for it.

**(d) Sidecar.** Each method's hours by class where matter's split differs from its kind's shares, and its
matter kind; each machine's bill and running at r = 0.06.

**(e) Waits for.** None of the four interfaces. A method's own shares by class are a new key (today shares are
by kind only); a world's tasks file laid over the game's by name, entry by entry, is asked for in
[../worlds/for-the-core.md](https://github.com/wilsoniumite/isostate/blob/v0.6.0/docs/worlds/for-the-core.md), part 4, and not built.

### Words

**(a) Today.** `data/words.toml` is the viewer's glossary: 51 terms, each with its name, its sentences, other
spellings, related terms and Wikipedia's titles. It holds no goods. It is compiled into the viewer when the
viewer is built (`crates/isostate-viewer/src/words.rs`:19), and no run reads it. A good's label and colour are on
its card, as are a method's label, headline and story and a sector's label. A sector's words for a square, a
district and its trade (`square`, `district`, `trade`) come onto its card with roles part 2, and so do the
news's groups.

**(b) Matter.** Each material's and product's name ("cast (pig) iron", "fireclay as dug"), each row's name
("burn wood to lump charcoal"), each invention's name.

**(c) The compile.** For the re-keyed goods, today's labels, which follow the game's glossary
([words.md](words.md)); for a new good, matter's name made plain by hand; headlines and stories of new methods
from the hand file.

**(d) Sidecar.** Nothing the keys cannot hold. One thing a world cannot do at all: carry its own glossary,
since the glossary is part of the viewer's build.

**(e) Waits for.** Roles part 2 for the sector's words. A world's own glossary needs the viewer to read one at
run time, which nothing asks for yet.

### Papermaking and masonry, 16 December 2026

The [paper and stone comparison](https://github.com/wilsoniumite/isostate/blob/v0.6.0/docs/worlds/matter.md#paper-and-stone-16-december-2026)
follows three more rows through the hand pass. For papermaking and for the
cutting and laying of dressed stone, a return for the whole job supplies
the hours. What can be read of the haul and the books divides up that total.
Paper no longer reads its hours from a tanning pit. The vat and the machine
already have separate rows, so matter's optional task rule leaves both at
their own hours. For a mixture such as
masonry the materials file can now give `mix_h_m3`. Divide by the density
in kilograms per cubic metre for the labour per kilogram. The plant still
costs one mixing operation. Only dressed limestone uses this measure.

### From material to ware, 16 December 2026

The [pottery and glass comparison](https://github.com/wilsoniumite/isostate/blob/v0.6.0/docs/worlds/matter.md#pottery-and-glass-16-december-2026)
follows a kilogram from the works to the buyer. A glasshouse melts the
batch and blows the glass. The two jobs have separate rows in matter and
one card in the thirty-good world. The method's `row` owns the furnace
and its `finish` names a forming row. Both supply their own hours by task
per kilogram. The later date applies. A finish must make a single product
from an equal weight of the works' own material. Only energy and wear of
the furnace lining may go in with it. These are bought in the usual way.
The works never buys its own output. A kiln roof takes the same weight
of tiles as before. In this world they are sold with bricks.

The material, the finished product and its use for a year have different
keys. In matter a year's use of porcelain takes one third of a kilogram
of finished china, with no second allowance for shaping it. A wall buys
sheet glass and still takes work to fit the panes. When the material
itself has a market, the two stages can be sold separately.

### Prices and opening stocks, 16 December 2026

The physical card still describes a new works of size K0. A base price
sets the terms on which a town buys a good long after the works has grown.
The cost recursion now uses the large-works limit of `econ::unit_factors`
at the method's initial skill. This drops the extra labour, materials and
heat of a small works. The wage, margin and charge for plant stay. Care
homes use their stated labour at every scale. The comparison at K0 keeps
this correction too. A delivered `import_price` in the hand file can price
a good independently of its domestic card. The present island has no such
seller of oil. It can turn coal into oil and its ports bring knowledge.

The compiler takes one measurement from the core, made on this very
world before warm-up. Measure the first month's orders with the shelves
empty. Start that month again with each town supplied for its orders and
read actual sales. If supplying an input causes a new order that exhausts
stock, restore the start and increase that town's stock of that good.
Fail if four such retries still leave a shortage. Goods unavailable at
the start and goods the town cannot store get no stock. Average the
sales per resident with equal weight for each area and each start.
At the two-month target the core opens with twice that amount on the
shelves and once that amount as the estimated monthly outflow.

The [world page](https://github.com/wilsoniumite/isostate/blob/v0.6.0/docs/worlds/matter.md#the-files) gives the commands.
The table can be measured again from the finished world. The probe
clears the inherited stocks before it does anything with them.

The hand file also sets `works_capacity` for the diagnostic world.
The game's limit is 60,000 firms ever founded. Two areas still filled
the table at 200,000, so the compiler writes `F_max = 500000` for this
world. This limits the issue of new firm numbers. It has no bearing
on the size of a works, the cost of its plant or the room for it at a
site. Check `works_slots_used` and any `works_table_full` warning before
using a result from the later years.

## What stays by hand

The route keeps "needs, services and the classes of task" as hand data, "in named files that the gauge counts"
([matter-route.md](https://github.com/wilsoniumite/isostate/blob/v0.6.0/docs/designs/matter-route.md), "How matter goes in: a compiler"). The file the compile reads is one:
`crates/isostate-matter/data/hand.toml`, beside matter's other data, and it does not exist yet. It holds:

- the needs' bare living a head and their shares (plain, rich, lean and the landlords'), and the logit's widths;
- services (the good, its method, its unit of a hand-month), shops (the emporium) and offices;
- care: the good, the care homes, and the need it alone serves;
- beer: matter has no fermentation, so the brewhouse and the steam brewery are written by hand;
- the classes of task and presence: the five classes and how far machines may go in each, and presence's share
  in each kind;
- for January, every number of today's content that the compile keeps by name: base prices, decay and opening
  stock, the learning numbers, the thresholds;
- the few chosen values the rules above need: the weight of a good with no mass, the worth of a lumen-hour of
  light in megajoules, the classes of material that decay.

The gauge should count every number in it as chosen, beside its other counts (the gauge's own rule,
[../rules/gauges.md](../rules/gauges.md)), so that the world of today's goods shows how much of it is still the
hand's.

## The two outputs

### An overlay in today's keys

A world folder whose `params.toml` names `tree.world` (the overlay), `tasks.file` and `abroad.file`, with
`tree.stage = 6`. The overlay re-keys today's 30 goods, 7 sectors and 51 methods, and today's 15 inventions, by
name, in no key the core does not read today. Each entry changes only the keys it writes, and a table written
(inputs, plant, thresholds) replaces the old one whole (`tree.rs`:623-669). It plays with no core change. Its
traps:

- **An entry written at stage 0 is skipped without a word.** A world's entries are laid at stages 1 to
  `tree.stage` (`tree.rs`:433), and an entry that says `stage = 0` is outside that window (`:504`). The
  overlay writes no stage, which a world reads as stage 1, for stage 0's goods and methods too: an entry whose
  name the tree has changes it, whatever stage first wrote it.
- **Stage 0's goods and methods cannot be left out.** `tree.leave_out` takes names of stages 1 and on only, and
  refuses any other (`tree.rs`:414-421). The compiled world keeps all sixteen of stage 0's goods and methods,
  re-keyed; a method matter has no use for stays, unfound or dear.
- **The tasks file must name every method at work.** A world that gives `tasks.file` gives the whole table, read
  in place of the built-in one; one that does not keeps the built-in kinds, and a method they do not list, new
  or renamed, has no classes and no machine touches it, without a word.
- **Not by `--content`.** A content given by file loses `machines_content` and the table of tasks, and then
  `tasks.file` is refused (`tree.rs`:807-809). The compiled world goes by `--params`.
- **`machines_content` runs first.** It changes stage 0's converter and steel rail mill before the tree and the
  world are laid (`content.rs`:596-622). An overlay that writes their `capital` or `discover` replaces the
  changed tables whole, so the compile writes what it means to be played, and says where it drops those
  changes on purpose.
- **Ideas of medicine and of `tree.causes`** are laid only while the people are played and only under that
  switch (`tree.rs`:623).

### A sidecar of what those keys cannot hold

`sidecar.toml` in the same folder, read by nothing in a run, one line an entry, each line naming the entry, what
it would say, and the core piece whose key takes it. For the world of today's goods, worked from the shapes of
this page and not measured:

| kind of line | lines | the core piece that takes them |
|---|---|---|
| mass a unit, or why none | none now (30 before M2) | M2, landed: all went |
| each output beyond the first | 7 or more (the sheep's six, the gasworks' coke) | interface 1's key (roles part 2); played only with interface 2 (step 5) |
| a plant's life and least size | 51 | step 5 |
| a method's heat band, a fuel's reach | 37 (32 methods, 5 fuels) | a new key; none agreed |
| a deposit type folded into a field | 13, and every unplaced type | the world, the globe and the core; none agreed |
| an idea's parents and source | 66 | a new key; step 4 |
| a price abroad | 26 | interface 3 (step 5) |
| a method's hours by class | up to 51 | a new key in the tasks rule; none agreed |

About 250 lines, and about 280 before M2 took its thirty. Of what is left, step 5 takes the most of any agreed
piece, some 84, a third (the plants, the prices abroad, and the co-products played). Two thirds, some 167 (the
heat bands, the deposits, the parents and sources, the hours by class), wait for keys that no agreed piece adds,
which is this page's main answer to the question of what the core must gain.

## The five contents, against the keys

| the route's content | key today | what the core reads instead | the missing key | the core piece that adds it |
|---|---|---|---|---|
| goods with a mass a unit | `unit_t` or `no_mass` since M2 landed; read by nothing in play (`weight` is still carriage bulk) | `weight`, `price` | none now (it was `unit_t`, `no_mass`) | M2, physical units, landed 11 December 2026 |
| methods with several outputs | none (`output` is one good) | one output; a co-product netted (`data/content.toml`:964) | `outputs` on a method's and a sector's card | interface 1 (roles part 2); its market, interface 2 (step 5) |
| plants as bills of goods with a life | half: `capital` is a bill a unit of monthly capacity | `capital`, `K0`, `depreciation` 0.04 for all | a life, a least size, a rate | step 5 |
| deposits | none: the world's seven fields | `World::field` (`world.rs`:53-64), the mines' rule | deposit types as content, fields of any name | the world and the core; none agreed |
| ideas with parents and sources | none | `discover`, `found_after`, the tables abroad; sources only in comments | `parents`, `source` | a new key; step 4 |

## Today's goods and methods against matter

From matter's own table of the game's content (`crates/isostate-matter/examples/history.rs`:686-770), which
lists 30 goods and 49 methods; the offices and the care homes, added since, are placed by matter's inventions
page ([matter-inventions.md](matter-inventions.md): "a shop's selling and an office's work are not matter at
all", and care as a need met is not). *Rules* means written by matter's rules and templates; *top* only by its
hand-written top layer of inventions; *cannot* that matter has no word for it.

| good | stage | matter's counterpart | how |
|---|---|---|---|
| grain | 0 | wheat, from farmland | rules |
| wool | 0 | wool, from the sheep (a joint row) | rules |
| timber | 0 | softwood cut on forest land | rules |
| stone | 0 | limestone quarried and dressed | rules |
| clay | 0 | fireclay and kaolin, dug | rules |
| iron ore | 0 | six iron deposit types | rules |
| coal | 0 | four coals, peat and lignite | rules |
| charcoal | 0 | charcoal, wood burnt | rules |
| iron | 0 | cast and wrought iron | rules |
| steel | 0 | steel by cementation, crucible, converter, open hearth, oxygen, arc | rules |
| tools | 0 | an implement by hardness | rules |
| cloth | 0 | fibres spun and woven | rules |
| bricks | 0 | fired clay | rules |
| machinery | 0 | engines and machines as inventions | top |
| rails | 0 | track by axle load and rail material | rules |
| services | 0 | none: hours of service with nothing made | cannot |
| building work | 1 | buildings of 1 to 150 storeys | rules |
| sawn timber | 1 | the timber material, sawn | rules |
| lime and cement | 1 | quicklime, hydraulic lime, Portland cement | rules |
| beer | 1 | none: no fermentation | cannot |
| pottery | 1 | fired clay and porcelain | rules |
| town gas | 1 | coal gas and natural gas | rules |
| soap and chemicals | 1 | soda, the acids, chlor-alkali | rules |
| glass | 1 | soda and potash glass | rules |
| paper | 1 | rag and wood-pulp paper | rules |
| electricity | 6 | engines and generators | rules |
| electrical goods | 6 | motors, lamps, sets as inventions | top |
| oil | 6 | crude oil refined | rules |
| fertiliser | 6 | nitrogen from clover, nitre, ammonia | rules |
| care | 6 | medicines and scanners as things; care as a need met is not matter | top |

Goods: 25 by rules, 3 top, 2 cannot.

| method | stage | how | method | stage | how |
|---|---|---|---|---|---|
| charcoal_burning | 0 | rules | potbank | 1 | rules |
| bloomery | 0 | rules | pottery_works | 1 | rules |
| charcoal_furnace | 0 | rules | gasworks | 1 | rules (coke a co-product) |
| coke_furnace | 0 | rules | edge_tool_works | 1 | rules |
| services | 0 | cannot | tool_factory | 1 | rules |
| smithy | 0 | rules | hot_blast | 1 | rules |
| hand_loom | 0 | rules | machine_shop | 1 | top |
| textile_mill | 0 | rules | engineering_works | 1 | top |
| brickworks | 0 | rules | continuous_kiln | 1 | rules (no kiln of its own) |
| millwright | 0 | top | emporium | 1 | cannot |
| engine_works | 0 | top | soap_boilers | 1 | rules |
| crucible_steel | 0 | rules | alkali_works | 1 | rules |
| bessemer | 0 | rules | ammonia_soda | 1 | rules |
| forge_rails | 0 | rules | glasshouse | 1 | rules |
| rolling_mill | 0 | rules | sheet_glass | 1 | rules |
| steel_rolling | 0 | rules | tank_furnace | 1 | rules |
| masons | 1 | rules | paper_mill | 1 | rules |
| carpenters | 1 | rules | machine_paper | 1 | rules |
| bricklayers | 1 | rules | electrical_works | 6 | top |
| contract_builders | 1 | rules | coal_power_station | 6 | top |
| saw_pit | 1 | rules | oil_from_coal | 6 | cannot (no coal-to-liquid row) |
| steam_sawmill | 1 | rules | nitrogen_works | 6 | rules |
| lime_kiln | 1 | rules | offices | 6 | cannot |
| cement_works | 1 | rules | steel_frame | 6 | rules |
| brewhouse | 1 | cannot | care_homes | 6 | cannot |
| steam_brewery | 1 | cannot | | | |

Methods: 38 by rules, 6 top, 7 cannot. So the compile can write 28 of the 30 goods and 44 of the 51 methods; the
rest is the hand file's.

## Hard names

What the core reads by name or by position, so that a content without the name stops the run or quietly does
something else. Counted on `main` at a42e8f53 (the same as before M2 landed).

- **Good lookups that panic on a missing name**: `Content::gi` (`content.rs`:182-185), called with a good's
  name 34 times in 12 files outside test modules: stone 11 (the roads, trunk roads, crossings, courses and
  railways), rails 10, machinery 6, timber 3, and iron, tools, charcoal and bricks once each. With the tests a
  plain search finds 38. The places: `accounts.rs`:939, `courses.rs`:821, `crossings.rs`:1271 and :1386,
  `econ.rs`:192-193 and :433-434, `gauges.rs`:418, `highways.rs`:564, :674 and :744, `land.rs`:377,
  `machines.rs`:243 and :312, `rail.rs`:33-35 and :54, `railways.rs`:134-136 and :152, `roads.rs`:338, :367 and
  :518, `sim.rs`:308.
- **The plan of 1750** (`sim.rs`:308-314): the works of `tools`, `cloth`, `iron`, `charcoal`, `bricks` and
  `services`, with recipes in code (0.55 iron a tool, 2.3 charcoal an iron, 0.03 bricks a head).
- **Five ideas by name** (`sim.rs`:205-209): steam_pumping, wagonway, railway, improved_husbandry and
  farm_machinery, through `tech_index`, which panics (`content.rs`:641-643), as `method_index` does (:645-647).
- **The woods** (`sim.rs`:210): a sector named `forestry`, or the run stops. Goes with roles part 2, which finds
  the woods by their field.
- **The land's machines** name the farm and the pasture (`econ.rs`:197 and :209). Goes with roles part 2.
- **Needs by position** (`econ.rs`:1660-1665): need 0 is food, need 4 implements. Engel's richer set by name
  (`engel.rs`:125-126).
- **Seven sectors and their fields**: the world's seven fields (`world.rs`:53-64), the tasks rule's seven names
  (`tasks.rs`:91), the land's hands counted by sector number, 0 to 2 being farming (`sim.rs`:468), and the
  record's twelve display classes (`record.rs`:205-206).
- **The families' six trades** (`families.rs`:55-66), and stage 0's works given theirs by name
  (`families.rs`:93-100). The land's sectors, given theirs by name (`families.rs`:107-110), go with roles part 2,
  which reads `digs` and `mine`.
- **`machines_content`** names the converter, the steel rail mill, steel, machinery and rails
  (`content.rs`:596-637).

Beside the gauge's count: [core-interfaces.md](core-interfaces.md) gives 147 places in the rules' code naming 20
of the content's 30 goods. That counts every place a good's name is written, most of them only reading (a
word in the news, a column of a table). The 34 here are the places that stop a run if the name is not there. A
re-keyed world keeps every name and meets none of them; a world with other goods meets all of them.

## Silent skips

Where a content says something and the core passes over it without a word.

1. An entry of a world file that says `stage = 0` is not laid (`tree.rs`:433 with :504).
2. Whatever names a good of a later stage, a good left out, or a good the world's tree did not lay (an input, a
   line of plant, a threshold, a row of the needs or of heat) is dropped (`tree.rs`:509, :545-552, :579-582,
   :694 and :731; the rule in words at :74-79).
3. A method that makes a good left out is left out with it (`tree.rs`:493-496).
4. An idea of medicine is laid only while the people are played, and an entry marked `causes` only under
   `tree.causes` (`tree.rs`:623).
5. Needs' lists written for fewer needs than the content has are passed over (`tree.rs`:691-692).
6. `site` on a method is read and ignored (`tree.rs`:260-262).
7. A method that no kind of the tasks file names has no classes, and no machine touches it
   (`data/tasks.toml`:33-35); a method or sector the content lacks is passed over, and a machine that names a
   good or an idea the content lacks is not laid (`tasks.rs`:438-443).
8. A threshold "xN" on a good not made in the warm-up becomes 10^18, never reached (`sim.rs`:680-681).
9. A content given by `--content` has no machines' changes and no table of tasks (`content.rs`:567-570), so
   the tasks rule does nothing ([../worlds/inventory.md](https://github.com/wilsoniumite/isostate/blob/v0.6.0/docs/worlds/inventory.md), part 4).
10. A stage-0 method a family owns by name, renamed, belongs to no trade (`families.rs`:88-100).

## Hand fits, counted as chosen

- **The thresholds of the ideas.** 88 thresholds on 45 of the 66 ideas: 74 plain numbers of units and 14
  "xN". The tree's are fitted to target years by `crates/isostate-core/tools/tree_fit.py`, which the content's
  own header says (`data/content.toml`:58-65); five are overwritten in code (`content.rs`:633-637). None is read
  from a source.
- **The machines for tasks** (`data/tasks.toml`, from :218): thirteen machines, each with its plant (21 lines
  of goods), its running (13), its minders and a `scale` "refitted once in its first sweep so that it takes its
  first share when found", and 8 lines of thresholds set where one island had made enough.
- **`data/abroad.toml`'s island medians**: 7 of its 58 years (6 ideas and 1 machine) are the median year the
  settled island found the idea, not history's; the other 51 are the content's `target`.
- **`data/abroad_history.toml`'s sources** live only in its comments, which the reader drops: no source reaches a
  run. Of its 54 years, 7 are not checked against a source read, as its header says.
- And, for the world of January, every number this page keeps by name: base prices, decay, opening stock, the
  learning numbers, `machines_content`'s 0.3 and 3.

## Sizes at 300 goods and 1,200 methods

The core's tables that grow with the goods (G), the methods (M) and the ideas, worked from their shapes in
`state.rs`, `accounts.rs` (:737-752 and :777-781, 22 fields a good and 14 a method), `sim.rs` (:142) and
`firms.rs` (:42-61), for 48 towns, 60,000 works, 10,080 squares (84 by 120) and a run of 301 years. Worked from
the shapes, not measured; the timing of a year at this size is for later.

| table | shape | 30 goods, 51 methods | 300 goods, 1,200 methods |
|---|---|---|---|
| the books' history of methods, reserved at the start | years x towns x M x 14, 4 bytes | 41.3 MB | 970.9 MB |
| the books' history of goods, reserved at the start | years x towns x G x 22, 4 bytes | 38.1 MB | 381.4 MB |
| the books' uses of each good by each method | towns x M x G x 3, 8 bytes | 1.8 MB | 414.7 MB |
| works' plant on order | 60,000 x G, 8 bytes | 14.4 MB | 144.0 MB |
| works of the same method near each square, kept and refreshed | M x 10,080, 8 bytes, two at the refresh | 4.1 MB each | 96.8 MB each |
| delivered prices over the map | G x 10,080, 8 bytes | 2.4 MB | 24.2 MB |
| the books' trade | towns x towns x G x 3, 8 bytes | 1.7 MB | 16.6 MB |
| a table by town and good | towns x G, 8 bytes | 11.5 kB | 115 kB |

What a run reserves at its start for the books' history goes from about 79 MB to about 1.35 GB an island, and
the gate's sweep runs eight islands at once. The tables that hold every good for every method (the uses, the
plant on order) are what grow by the product of the two; held only for the goods a method uses, they grow by
the sum.

## The save, and the name

**A save that copies its world's folder is new work.** Content is not saved today: a save names its rules, and
the rules' print of the content is hashed into that name (`save.rs`:266-274), so a save is played again on the
content the rules make on the day. The route's rule, that a save copies its world's folder and plays from the
copy ([matter-route.md](https://github.com/wilsoniumite/isostate/blob/v0.6.0/docs/designs/matter-route.md), "How matter goes in: a compiler"), needs the save to carry the folder
and the loader to lay a content from it.

**Mithril's name is open.** It may be a registered trade mark for game software, and that is to be settled
before any world ships; this page has opened no register. The name is in these of matter's files:
`crates/isostate-matter/README.md`; `data/worlds/mithril.toml`, `mithril-plentiful.toml`,
`mithril-scarce.toml`, `others/plentiful-mithril.toml` and `others/scarce-mithril.toml`; `examples/edges3.rs`,
`history.rs` and `principles.rs`; and `src/carriage.rs`, `crust.rs`, `elements.rs`, `machines.rs`,
`materials.rs`, `world.rs` and `worlds.rs`. Outside the crate, a test of the core uses it as a good no content
has (`crates/isostate-core/tests/tree.rs`:179), and five design pages speak of it.

## The compiler's size

An earlier reckoning put the compiler at 14 pieces, a piece being three to five hours of a builder's work: the
command, the pruning and folding of rows, hours as worker-months, the kinds of task, keys as ideas, the stamps,
one door in the core and one in the viewer. A critical reading found it silent on the parts where the economy
lives (the land sectors, heat, the needs, base prices, the learning numbers, the families' groups and a hand
file) and put it at 20 to 25. The route page gives only matter's total, about 70.

Part by part, this page finds:

| part | pieces | why |
|---|---|---|
| the command, choosing rows, folding what never leaves a works | 3 | as the earlier reckoning had it |
| rounding, stamping each number with its source, the same bytes twice | 1 | |
| goods: weight from mass, the price rule, the flags | 1.5 | the base price's two jobs, opening price and floor and ceiling |
| the land sectors: alpha from rents, A from hours at the face, deposit types to fields, the pasture | 2 | waits on the carting and depth mends |
| heat: the cut, high heat as goods or as named fuels, at most eight fuels | 1.5 | |
| needs: properties from physical ones, light folded, carriage left out | 1.5 | |
| methods: netting, size and skill, plant as a bill, least size, learning, trades | 2 | the size and skill the card is written for is new |
| ideas: keys to ideas, history's years, the fitter run again | 1.5 | |
| prices abroad, written for interface 3 | 1 | |
| tasks: kinds to kinds, or a world's own file, machines from the bills | 1.5 | |
| words and the hand file, counted by the gauge | 1.5 | |
| the sidecar and its count of lines | 1 | |
| the world folder and its traps, read by `tests/worlds.rs` | 1 | |
| the viewer opens a world | 1 | as the earlier reckoning had it |
| the world of today's goods played to 2050 on the gate's areas, both starts, beside the game | 1.5 | |
| a save that copies its world's folder | 1.5 | in the route, not in either count |
| **all** | **about 25** | |

So about 25, at the top of the critical reading's band, with the reason that each part it named is a piece or
two of its own once its rule is written down, and that the save's copy of the folder is work neither count
held. Against the earlier reckoning one piece goes: the door in the core, "a world may name a whole content",
is not needed for the world of January, since `tree.world` re-keys every entry of stage 0 so long as none says
`stage = 0`. It is needed only for a world that drops stage 0's names, and the hard names forbid that anyway.

## Where the repository says otherwise than the plan

- The route says matter writes its content "in the form the core already reads". Four of its five contents
  have no key, and the reader refuses them.
- The plan's world folder holds words. The glossary is part of the viewer's build, and a world cannot carry
  one.
- The plan names `tools/tree_fit.py`. The fitter is `crates/isostate-core/tools/tree_fit.py`.
- `data/tasks.toml` says the game has 46 methods (:34), and matter's own table lists 49
  (`crates/isostate-matter/examples/history.rs`:720). There are 51.
- The plan takes history's prices on Earth as given. They are not in the repository: matter holds five metals
  as ratios to iron, as remembered, and the core's tables abroad hold years.
- The plan has ideas' parents and sources only as missing keys. Matter already holds parents in part (an
  invention's `keys`) and a mark of where each number came from (`src`); it is the core that has no key.
- The plan puts r at 0.06 for matter's plant and machines. The core charges works and machines at 0.12 and
  railways at 0.06 (`params.rs`:833 and :869), so every comparison of the two gives both.
- The card's numbers are not what a works uses: size and skill multiply them by 0.45 to 1.8, materials
  included, so the mass matter keeps holds at one size and skill only.

## Two ways of harvesting the same wheat, 16 December 2026

`cargo run -p isostate-matter --example crops` reads all 33 wheat
rows. Add `-- --out field.toml` to write the first pair for a buyer
to compare. The example uses calendar years to ask what a historical
farmer could know. The file gives the requirements of each method and
leaves the date of discovery to the island.

Both ways give 1,500 kg per hectare. Keep 120 kg for seed and there
are 1,380 to eat. At this yield the soil needs the same nutrients
either way. The reaper cuts field work from 165 hours to 59 but needs
400 MJ of draught against the sickle's 300. Someone feeds those horses.

| Per unit of the mixed staple | Sickle | Horse reaper |
|---|---:|---:|
| Kilograms of wheat and foods it stands for | 11.632 | 11.632 |
| Hours on the wheat and its horses | 1.9571 | 1.2524 |
| Hours on the whole basket | 8.2597 | 7.5550 |
| Hectare-years for the whole basket | 0.037202 | 0.038341 |

This holds the rest of the diet and its own draught unchanged.
At the reference rent of 150 hours per hectare-year the extra pasture
costs 0.171 hours. Of the 0.705 hours saved, 0.534 remain to pay for
equipment. A farmer facing different wages, rent or machinery prices
may choose differently. The plant hours on the rows are estimates.
A buyer who pays to keep a machine in service owes that bill once.

The comparison leaves the compiled world as it was. For a live choice
there is one field, one bid for it and one harvest. A reaper doing the
cutting must take the place of the improvement for that job. A purchase
order alone does no cutting.

### Sharing the machinery

`cargo run -p isostate-matter --example crops -- --service-out service.toml`
writes a second table. The 59 hours of field labour per hectare assume
both cutting and threshing by horse machinery. Read the mass of one
whole reaper and one whole thresher from the two invention rows. Let
the same pair work 100 acres of wheat a year, hired by several farms.
This is assumed annual work. The two machines can wear out at quite
different rates.

The [reaper account](https://www.gutenberg.org/cache/epub/19547/pg19547-images.html)
still had a sound machine after about 700 acres. Allow that much
service and charge the reported repairs per hundred acres against
the [smaller machine's price](https://ldsgenealogy.com/MD/books/The-Baltimore-directory-for-containing-the-names-of-the-inhabitants-their-places-of-business-and-dwelling-houses-the-City-register-1845-part-41.htm).
For the horse thresher take [Sullivan's 1846 budget](https://electricscotland.com/agriculture/aberdeenshire04.pdf#page=8)
for loss of value, oil and repairs. His crop was oats. Applying his
annual charges to wheat is the weakest part of the estimate.

| Bill per hectare of wheat | Units of machinery |
|---|---:|
| Replacement | 0.13562 |
| Oil and repairs, at the same value | 0.03027 |
| Total | 0.16589 |

At 0.4135 a unit this costs 5.71 hours of wages per wheat hectare.
It leaves about 57.6 hours of the saving after allowing for the
horses' care and feed. At 4.59 a unit that advantage is gone.
The calculation excludes interest and any further plant for the
horses. The file gives both maker keys so a world with the two
separate machines can require both. The combined bill is for a
trial with the general machinery trade.

### Let the farms choose

From the repository root, write two trials and run each through
1900. Use the same command with `reaper` in place of `sickle` for the
second run. Each settings file sets the end year. Later on the task
rules offer tractors and combines. Extending the trial would require
deciding which machine does which job.

```
cargo run --profile work -p isostate-matter --example crops -- --trial runs/harvest
cargo run --profile work -p isostate-core -- sweep --seeds gate --rules game --families 6 --start settled,landfall --params runs/harvest/sickle/params.toml --faults --standing --out runs/harvest/sickle/results
```

The two trials start with the compiled world's prices, stocks and
tasks. Both can discover farm machinery as usual. On one island the
farmer keeps the sickle. On the other a farmer who knows of the
reaper may order machinery at the local price. Both replace the
same line on the same field. There is one bid for the land.

Call the hours and hectares for the whole basket `h` and `a`. At
fixed supplies of both, the field's production rule gives the ratio

```
(h_sickle / h_reaper) ^ (1 - alpha) * (a_sickle / a_reaper) ^ alpha
```

The land share `alpha` is 0.4032. The ratio is 1.04192. Allowing
for the horses' work and feed cuts the gain to 4.19% on the
mixed staple. This expresses a change of technique as a change
in output at the old land share. It cannot say which farmer has
cheap pasture. Steel production makes no further change to a
horse reaper.

A farm keeping the pair in service orders 0.00139827 units of
machinery per unit of its own output. A better equipped farm
produces more than the average. The [machine rule](../rules/machines.md)
allows for that when totalling the orders. The stock in use moves
towards the share keeping machines up, reduced by any shortfall
in deliveries, by one part in 96 each month. This common time to
equip a farm is an approximation. The service bill already pays
for wear on the two machines at their separate rates.

See [the island runs](https://github.com/wilsoniumite/isostate/blob/v0.6.0/docs/worlds/matter.md#bringing-in-the-harvest-16-december-2026).

## Which rows reach a market, 16 December 2026

Run the catalogue from the root of the repository.

```
cargo run --profile work -p isostate-matter --example catalogue -- --out runs/catalogue
```

The catalogue follows 2,622 goods and 22,476 processes. A process
can meet the requirements for knowing how to do it before anyone
can supply all its inputs. To count it in the third column, require
a finite price for each input and some product left over after
deducting what the process itself uses. The dates are the decades of
the compiler's history. A town on an island has to find its own way.

| Year | Processes known | Processes with supplies | Goods with a price | Compiled methods with supplies |
|---|---:|---:|---:|---:|
| 1750 | 12,555 | 6,999 | 1,738 | 21 |
| 1850 | 12,979 | 7,959 | 1,784 | 28 |
| 1900 | 21,137 | 16,510 | 2,227 | 36 |
| 2050 | 22,475 | 20,895 | 2,515 | 37 |

The last column counts the methods selected for the thirty-good
world whose rows meet those tests. A further fourteen methods keep
their existing cards. To trace a product, start with its key in
`goods.tsv`, follow the numbers in `flows.tsv` to `processes.tsv`,
then look in `cards.tsv` for what the compiler did with it. Two
processes can have the same name. The numbers identify them within
one catalogue. Use the keys when comparing editions of the menu.

### A supplier of lump coke

Twenty furnace rows use `nat:coke`. The two that reach the island
used to include the oven in the ironworks. In the trial, an oven
can stand in another town, buy the coal and sell the coke. Freight
and the chance of a shortage now enter twice, once on each journey.

The gasworks gets its methane from another process. That process
also yields carbon (`el:C`), tar and hydrogen. It supplies no lump
coke. In the thirty-good world on area 7, iron from a coke furnace
first appeared in 1784 on the settled start and 1778 on landfall.
The first gas came in 1806 and 1813. Tying the supply to gas would
have kept both furnaces waiting.

One load is 29 kg, the same as coal. The [plant bill](../../crates/isostate-matter/data/plant.toml)
estimates 403,879 kg a year for one oven. Divide by twelve and
by 29 for a monthly capacity of 1,161 loads. The oven is known
from the start and runs at the skill used for the bill. Its product
keeps like coal and can be traded. It has no use for household
warmth or general heat in this comparison.

| At a new works of the usual size | Amount |
|---|---:|
| Loads of coal per load of coke, including preparation | 1.80187 |
| Units of heat per load | 0.73774 |
| Hours in the oven and its preparation per load | 0.74015 |
| Loads of coke per 18.1 kg of iron, cold blast | 0.98497 |
| Loads of coke per 18.1 kg of iron, hot blast | 0.57048 |

For each furnace put its new bill beside the bill for making its
coke. Together they need exactly as much coal, heat and labour in
each of the five classes as before, before rounding. A separate
oven also has to buy the materials to build it. The game still
omits the labour and heat of erecting plant.

### Running the two islands

The new good needs its own opening measurement. From the repository
root, run the three steps in order, then play the island.

```
cargo run --profile work -p isostate-matter --example compile -- --trades crates/isostate-matter/data/trades/coke.toml --out runs/coke
cargo run --profile work -p isostate-core --example opening_sales -- --world runs/coke --out runs/coke/opening.toml
cargo run --profile work -p isostate-matter --example compile -- --trades crates/isostate-matter/data/trades/coke.toml --opening runs/coke/opening.toml --out runs/coke
cargo run --profile work -p isostate-core -- sweep --seeds gate --rules game --families 6 --start settled,landfall --end-year 2050 --params runs/coke/params.toml --faults --standing --out runs/coke/results
```

Repeat with `runs/inside` in place of `runs/coke` throughout and add
`--keep-folded` to both compile commands. The oven is still known,
so a town considering sites for new works draws sites for it in
both runs. Without this check even the first year differs. In the
second run every furnace continues to make its own coke.

Both measurements gave the same sales for the thirty existing goods
as in the smaller world. The oven opens with no coke in stock. The
two runs agree on every observation of the opening and the warm-up.
Only the two furnaces change their bills and tasks.

### A second trade, firebrick

A furnace needs a lining. To offer another trade on the
same island, add this argument to each of the two compile
commands for coke.

```
--trades crates/isostate-matter/data/trades/firebrick.toml
```

Keep the coke argument. Use a fresh output directory for each
comparison, including the sales measurement and the sweep. The
first run has both trades. In the next, add `--fold firebrick` to
the two compile commands. The furnaces still buy coke but make
their own linings. `--keep-folded` would leave both trades inside the
works. The compiler refuses a name absent from the extra trades.

Like common bricks, firebricks come in loads of 29 kg. The kiln's
bill is an estimate from that of a brickworks. At the smallest
plant in the account the kiln makes 2,098 loads in a month.
It fires clay and quartz. Its own lining at 1,200 °C can be
firestone, so the first kiln can be built before there is a trade
in firebrick.

Three blast furnaces, the crucible works and the converter buy
firebrick while running. The weight bought, put through the kiln,
gives the clay, stone, heat and hours by class taken off their
bills. The gasworks and the coke oven also buy it when building.
Their old plant bills charged the clay and stone alone. Buying
the finished brick pays for the kiln's work as well. The base
price of gas rises from 0.002769 to 0.002980, that of coke from
0.01129 to 0.01153.

### Two trades from the quarry

Keep coke and firebrick. Add these arguments to both compiles
and measure opening sales afresh in each world. For the comparison
also add `--fold crushed_limestone --fold calcium_carbonate` to both
compiles. The two makers are still known, but their customers do
the work themselves.

```
--trades crates/isostate-matter/data/trades/crushed_limestone.toml
--trades crates/isostate-matter/data/trades/calcium_carbonate.toml
```

A load weighs 39.9 kg, the same as stone. The crusher takes the
row called rich. The cap on valuable minerals gives it exactly the
quarry's typical composition of 90% calcite, 6% dolomite and 4%
quartz. The island still has one stone market for limestone,
dolomite and silica sand. Hand sorting yields 0.45 kg of calcite
per kg crushed, purification 0.98 kg of carbonate per kg of calcite.
Three blast furnaces, the lime kiln, cement works and carbonate
works buy crushed stone. The glasshouses and soda works buy the
purified compound. No plant bill changes.

Both worlds have 34 goods. With six families on the eight gate
areas, both suppliers produced on every traded island by 1900.
On landfall 5 both started in 1753. On landfall 39 the carbonate
works stopped for 34 years and resumed in 1790.

The table gives median output per resident in 1900 to the nearest
kilogram.

| Start | Where made | Crushed limestone | Calcium carbonate | Soap and chemicals | Glass |
| --- | --- | ---: | ---: | ---: | ---: |
| Settled | Separate works | 1,412 | 229 | 393 | 333 |
| Settled | Inside the buyer | 0 | 0 | 1,983 | 700 |
| Landfall | Separate works | 2,626 | 567 | 1,111 | 395 |
| Landfall | Inside the buyer | 0 | 0 | 2,717 | 515 |

With separate works, glass per resident was lower in all 16
comparisons, soap and chemicals in 15 and the real wage in 14.
The soap and chemicals total counts
16.3 kg loads for every use. In 1900 over 99.9% came from the
Leblanc and Solvay works in every run. With separate works on
area 7, households, landlords and families bought 93% of that
trade settled and 94% on landfall. Bulk soda itself serves as
household wares.

Scale and skill still reduce material inputs. In those two runs
the Solvay works used 8.52 and 8.26 kg of calcium carbonate per
load of soda against 15.39 kg in the recipe. Keep the two sales
as a comparison while those quantities are in question.

### A price for something nobody can yet make

The game starts some goods at the highest price the market allows.
Try that for every good with no land sector and no known maker
by adding `--open-dear` to both compile commands. Repeat the sales
measurement between them. The base price stays on the card. Only
the opening price of steel and gas changes in these worlds.

In the 32-good trial the first orders per resident, giving both
starts and their eight islands equal weight, were as follows.

| Firebrick | Opening prices | Gas | Steel | Coal | Tools |
|---|---|---:|---:|---:|---:|
| Made inside | Usual | 56.54 | 1.365 | 1.539 | <0.001 |
| Bought | Usual | 51.58 | 1.365 | 2.477 | <0.001 |
| Made inside | At the ceiling where unsupplied | <0.001 | <0.001 | 52.817 | 0.0449 |
| Bought | At the ceiling where unsupplied | <0.001 | <0.001 | 52.817 | 0.0449 |

Neither gas nor steel sells a unit. The order matters because a
household that plans to heat its home with gas asks for less coal.
At the higher opening prices the measured month calls for over
a tonne and a half of coal per resident. In the tenth year of
warm-up the shops sell just 1.30 and 1.40 loads a month,
respectively. At the end of that year the shops have 12.79 and
12.29 loads left per resident, against 14.25 and 11.47 with the
usual prices. The opening quote explains the very different first
orders. It does little to explain how much stays on the shelves.
Keep this comparison separate from the thirty-good world.

### Cast and wrought iron

Add `--trades crates/isostate-matter/data/trades/bar_iron.toml` to
the two compile commands in the firebrick trial. Make another world
with the same three trades and `--fold bar_iron`. Measure sales
afresh in both. Each now has 33 goods. The finery has a place in
both lists of works, even in the comparison where no buyer asks
for its bars.

The old `iron` market accepts cast and wrought iron alike. To take
one of them out, `separate_from` names the market it is leaving and
gives the remaining good a label. The product leaving must be a
second name on that card, sold by the same weight. The bloomery
now makes wrought iron straight from ore. The finery makes it
from pig. The blast furnaces still sell cast iron. At the estimated
size of a forge the finery can turn out 2,339 loads of 18.1 kg
a month.

Smiths, millwrights, engine builders and crucible steelmakers buy
bars. So do the builders of the furnaces themselves. Reuniting
the irons recovers the former quantities on every old works bill,
including the iron to build it. A rail works that does its own
refining still takes pig. So does the Bessemer converter.

| First quote per load | Together | Apart |
|---|---:|---:|
| Cast iron | 0.1110 | 0.2497 |
| Wrought iron | 0.1110 | 0.1117 |
| Tools | 0.2448 | 0.2451 |
| Rails | 0.1639 | 0.3420 |
| Steel | 0.1103 | 0.2468 |

A smith can still buy from a bloomery. A buyer who needs cast
iron has lost the cheap offer. Take care with the figures. The
core's founding plan, purchases by name and the history of the
iron trade still follow `iron`. On the separate islands the
bloomery no longer counts towards that output. The first forge
itself needs some bars to build, and the opening allowance comes
from actual sales on the provisional islands. Check the first
years of production before reading a high price as a shortage
of ore.

### Keeping the ingredients fixed

In the limestone comparison with both trades, add
`--fixed-inputs ammonia_soda` to **both** compiler calls for
one island. Repeat the flag for each additional method. Measure
the opening again for each world. Use the same trades and the
same opening procedure for the control. As with the trade files,
write to a fresh directory.

The [rule for a works](../rules/works.md#fixed-ingredients)
takes the quantities on a fixed card as they stand. The compiler
therefore writes the quantities in the bill directly. Usually
it multiplies them by `A0^0.35 / 1.1` so they come out right
after the size and skill adjustments at the reference works.
The price calculation uses the same fixed quantities at both
the usual size and the established works. Heat, labour and
plant stay on their former rules.

For instance the Solvay process takes 15.3923 kg of calcium
carbonate for a 16.3 kg unit of soda. A load of carbonate
weighs 39.9 kg. The ordinary card says 0.3507 loads, to be
multiplied by 1.1 at the reference works and less as it learns.
The fixed card says 0.3858 loads at any size, or 15.3934 kg
after rounding.

Only the inputs that reach the works as goods are fixed. The
brine pan is still part of the works and the calcium chloride
made alongside the soda has no price here. No share of material
has been assigned to that chloride. The compiler refuses a
bill split between outputs by value, any dropped inputs or a
method with heat folded into the goods by `heat_as`. It also
refuses a kept method, a method with no material input and
a name given twice. The checked-in world uses the ordinary
cards throughout.

### Learning a further method

A file given to `--trades` can add a `[[technique]]` to an
existing trade. For example, use the same opening procedure as
for coke with this argument on both compiles.

```
--trades crates/isostate-matter/data/trades/spinning_mule.toml
```

The island knows how to spin and weave wool by hand. The new
row spins on the mule but still weaves by hand. A third row,
already in the world, drives the loom too. All three sell the
same load of cloth, 17.27 square metres. Their bills give
88.25, 49.08 and 7.63 hours per load respectively before the
rent of the site. Nearly all those hours are estimates. The
middle works uses the same estimate from a cotton mill as the
last, including the looms. Its usual size comes from the
bill's least plant of 483,835 square metres a year, or 2,335
loads a month. The old powered mill keeps its usual 150.

`experience = 40.0` means the amount of cloth made in forty
years at the island's own rate in the warm-up. The chance of
finding the method rises with the amount actually made.
This is the powered mill's test for cloth, without its test
for machinery. If there was no output the core sets the
amount required to 10¹⁸. A list such as
`needs = ["hand_loom"]` adds parents. Name each method once,
after it has been added. On the island the mule and the
powered mill can be found in either order. Only the powered
mill is in the table of ideas from abroad.

The first decade in matter is a note on the card. It sets
no year for discovery. The compiler checks that the new
process has one product, a plant bill and inputs available
at the opening. It folds the dye and the water wheel as on
the existing cards. A row needing a new fuel or a new
source of power will need that supply accounted for first.
The new method begins with ordinary skill and has no separate
learning curve. Its task mix comes from its own work.

### A trade that starts with an invention

A new `[[trade]]` may name the methods the island must learn
first. With no `needs` it must be possible in 1750 as before.
With parents the island starts without the method or the
trade. When the last parent is known it can find the new
method by the ordinary chance for an idea with parents.
The works still has to pay its way. The opening price is
reckoned from the first maker, as for the other goods
missing at the start. Try this pair of arguments.

```
--trades crates/isostate-matter/data/trades/hard_soap.toml --fixed-inputs soap_works
```

The [soap card](../../crates/isostate-matter/data/trades/hard_soap.toml)
asks for a single addition to matter's menu. The example
installs it on reading the row. A library caller can use
`soap::add(&mut mx)` before compiling. The process waits on
`alkali_works`. The dates for knowing about alkali and for
being able to supply soda in matter can be decades apart.
Here any works selling the good called chemicals can supply
the soda, even one burning wood for potash.

The [pan and its sources](../../crates/isostate-matter/data/soap.toml)
give a wet bar. A 16.3 kg load takes 10.64 kg of tallow
and buys 0.1164 loads of soda and 0.04877 loads of lime.
The lye is made in the works. There is no credit for spent
lye or precipitated chalk. The small pan is an estimate,
3,000 lb a charge and forty charges a year, or 278 loads a
month. Its brickwork, iron and timber enter the bill.

The `fold` names the hay crop in the staple diet. The
compiler charges for the tallow's share of keeping a cow,
including 74.49 kg of hay a load. The site rent enters the
labour bill. Neither pasture nor the number of cows on the
island limits this supply yet.

`wares = { value = 1.3, shop_when_known = true }` gives a load
the same use to a household as a load of soap and chemicals
once the island knows the method. Omit `shop_when_known` to
offer the bar from the start. See [the opening orders](../rules/goods.md#when-households-can-order-a-new-good).
Omit the whole line to leave the bar out of household purchases.
Add `replaces = "chemicals"` inside the braces to take
that use away from the previous good from the start. Its
industrial uses remain. This comparison can change the
opening as well as the later demand for soap. Measure sales
afresh in each world.

### Soap for washing at home

Use the opening survey for the bar without any wares use.
Give its world folder to the example.

```
cargo run --profile work -p isostate-core --example washing -- WORLD 7 settled 1900
```

The example plays one island with rent and limits to demand.
At the first year after the island learns to boil a bar, it
makes a copy. Both copies stop counting sacks of chemicals
as household wares. They keep the industrial uses of soda.
One transfers two percentage points of its budget
above the floors from wares to washing. The other gives it none.
Append `0.01` to try one point.

The rows marked `common` run through the year of discovery.
When the end year comes first, or is the year of discovery,
only these rows appear. The example says which happened on
standard error. Keep these islands in the count of how many
found the method by the end year. Only the runs with a full
year to compare have `control` and `washing` rows.

The comparison counts the soap needed to wash a kilogram
of cloth. It leaves out the water, heat and time taken to
wash it. The hand washing row allows 15 g of tallow a
kilogram. Each kilogram of wet bar contains 0.653 kg of
tallow, enough for about 43.5 kg of cloth. The trial uses
matter's high example of 300 kg of washing a head a year
as the upper limit to demand. That would take just under
6.9 kg of bars a head a year.

A [household budget of 1852](https://radar.brookes.ac.uk/radar/file/e6330d00-0efd-0710-c9fe-92f7f2b2900e/1/dubber1997making.pdf#page=168)
allowed three pence a week for soap for five people. That
is 2.18% of the total including rent. The trial weights
are guesses. A share of the whole year's spending on soap
does not tell us how much of the next penny would go to
the wash.

### Trying a different bill for the same works

To test the cost of putting up a works, a `[[plant_bill]]`
names the method and its row. Give the mass in kilograms
of each material in the building and equipment, and the
kilograms of product a year the works could turn out.
These are the goods the builder buys in the compiled world.
Each must have a weight per unit. To find the load of a
material per unit of monthly capacity, divide its mass
by the mass of one load of it. Multiply by twelve times
the mass of one load of the product and divide by the
annual capacity.

Use `--plant-bill FILE` as often as needed on both passes
of the compiler. Each method takes at most one bill. The
row must supply the whole method. There is no new method
or product. Apart from [repairs](#repairing-a-shaft-between-firings),
operating costs still come from the row, the
usual size from the original plant or the game's card,
and wear from the game's rule. Base prices are calculated
again, so take a fresh survey for an ordinary comparison.

For example, with the coke, firebrick and bar iron trades,
add both of these arguments.

```
--plant-bill crates/isostate-matter/data/plant_trials/clay_shaft.toml
--plant-bill crates/isostate-matter/data/plant_trials/brick_clamp.toml
```

The [clay shaft](../../crates/isostate-matter/data/plant_trials/clay_shaft.toml)
and [brick clamp](../../crates/isostate-matter/data/plant_trials/brick_clamp.toml)
put an optimistic lower cost on the first buildings. The
ordinary bloomery inherits the rolls and other equipment
of a much later works. It needs both sorts of iron before
it can make a bar. A smithy needs forty loads of bricks.
The brickworks needs 28.32 loads of bricks for its kiln.
Replacing just the equipment at the bloomery still leaves
a smith short of bricks.

The shaft comparison lets five kilograms of rough bloom
stand for as much finished bar every week. It charges
70 kg of clay to put up the shaft. At 4% wear that
allows 2.8 kg of clay a year for renewal. Rebuilding
it every week would take 3,640 kg. The clamp uses the
bricks being fired and a shelter of rough poles.
The estimates leave out lost metal, tools and extra work.

On landfall 4 with the three trades and `works.plant_parts`,
hold the opening stocks fixed at those of the original
33 goods. Recalculate the base prices. These are loads
a month in 1850, after the same ten years of warm-up and
a century of play.

| Plant | Ore | Bars | Bricks | Tools |
|---|---:|---:|---:|---:|
| Ordinary | 0 | 0 | 0 | 0 |
| Shaft alone | 0 | 0 | 0 | 0 |
| Clamp alone | 22.19 | 0 | 73.13 | 0 |
| Both | 68.50 | 12.67 | 231.13 | 23.84 |
| Both, with half the annual output per shaft | 43.95 | 16.27 | 293.52 | 31.05 |
| Both, with sawn boards for the shelter | 12.79 | 5.44 | 0 | 0 |

With both changes and the weekly shaft the first local ore
came in 1830. From 1851 to 1900 there were 549 months
with bars and 577 with tools out of 600. The island
still went without cast iron and machinery.

With the [spinning mule](#learning-a-further-method),
try `--plant-bill crates/isostate-matter/data/plant_trials/spinning.toml`.
The [bill](../../crates/isostate-matter/data/plant_trials/spinning.toml)
keeps the cotton mill's shell and annual capacity but leaves
out the power looms. It allows wood for hand looms outside
the mill. The machinery bill falls from 2.427 loads to 1.312
per unit of monthly capacity. Sawn timber rises from 0.7204
to 1.163. On settled 7 no annual reading changed to 2050.

Repeat [the smaller mill comparison](https://github.com/wilsoniumite/isostate/blob/v0.6.0/docs/worlds/matter.md#can-anyone-afford-the-mill)
at a usual size of 150 loads a month. With the lighter plant
the first output comes in 1788. Its share of cloth peaks at
9.78% in 1852 but comes to just 0.283% over all the years
to 1900. Neither size is a reading of the capacity of an
actual woollen mill.

### The first cast iron

Take the shaft and clamp on landfall 4 above. To try the
charcoal furnace without a bill for its own iron, add the
[dry stack](../../crates/isostate-matter/data/plant_trials/dry_stack.toml).
To grind the clay for firebrick before machinery is available,
add the [stone mill](../../crates/isostate-matter/data/plant_trials/stone_mill.toml).
To burn lime before buying machinery, add the
[field kiln](../../crates/isostate-matter/data/plant_trials/field_kiln.toml).

```
--plant-bill crates/isostate-matter/data/plant_trials/dry_stack.toml
--plant-bill crates/isostate-matter/data/plant_trials/stone_mill.toml
--plant-bill crates/isostate-matter/data/plant_trials/field_kiln.toml
```

As before keep the opening stocks of the 33 goods, with new
base prices. The table counts the first year with any cast
output after the warm-up and the mean monthly output in loads
in two years. A dash means the trial stopped in 1850.

| Add to shaft and clamp | First cast | Cast in 1850 | Cast in 1900 |
|---|---:|---:|---:|
| Neither | None by 1850 | 0 | – |
| Stack alone | None by 1850 | 0 | – |
| Mill alone | None by 1850 | 0 | – |
| Stack and mill | 1853 | 0 | 44.75 |
| Stack and mill, heavier ironwork | 1848 | 2.97 | 32.41 |
| Stack, mill and kiln | 1836 | 46.98 | 2,053.15 |
| All three, half as many lime burns a year | 1837 | 141.27 | 3,877.18 |

The furnace needs a little firebrick every month. At the old
yard, 104,061 units of capacity to make that brick were waiting
for machinery in 1850. With the new bills the first furnace
can open while lime is still scarce. It takes lime to build
a coke oven or a coke furnace. A change to the lime kiln can
therefore make a great difference to how much iron the island
makes. The earlier or smaller kiln need not give the lower
output fifty years later.

Do the three new works depend on stores of the very goods
they make? Take away the starting ore, bar and cast iron,
lime, steel, firebrick, machinery and rails. Start without
the inherited charcoal furnace and lime kilns. Now no bars,
cast iron, lime or firebrick are made in the warm-up. The
first local ore comes in 1838, lime in 1839, firebrick in
December 1840 and charcoal iron in January 1841. This test
still has tools, fuel, stone and ordinary bricks. It still
allows a builder to put up a fraction of a working furnace.

### Repairing a shaft between firings

An estimate for the material used up in a firing can go on
the plant bill as `renewal_kg_per_kg`. Give the kilograms of
each material used up per kilogram of product. Use materials
already in the plant and keep the works' own product out.
This requires `--fixed-inputs` for the method. Otherwise a
more skilful smith would wear away less clay at every firing
without our having made any estimate of the saving.

For example, replace the clay shaft argument above with these
two arguments.

```
--plant-bill crates/isostate-matter/data/plant_trials/renewed_shaft.toml
--fixed-inputs bloomery
```

The [Elba experiment](https://elearning.uniroma1.it/pluginfile.php/609056/course/section/78525/Benvenuti%20et%20al.%2C%202016.pdf#page=5)
used 70 kg of clay for a furnace. The researchers broke part
of the front to get out about 5 kg of rough bloom. They give
no weight for a repair. Try the whole mass after each smelt
as a high allowance, keeping the optimistic yield of 5 kg
of finished bar. That adds 14 kg of clay per kilogram of bar,
or about 6.98 loads of clay for one load of bar. At 52 smelts
a year it adds 3,640 kg a year. A tenth of that repair needs
364 kg.

The builder still buys the first shaft and allows for ordinary
wear. The smith now buys the extra clay with the ore. Both
the new price and the orders for clay count it. To compare
against no extra clay, give the bloomery the original shaft
and keep `--fixed-inputs bloomery` in both runs.

### A pair of hammers before the first stamp mill

The lime kiln and charcoal furnace buy broken stone in the
trial with the two quarry trades. A stamp mill to break the
stone needs lime and iron. To put the work in the hands of
labourers instead, give the compiler these two arguments as
well as the trade in crushed limestone.

```
--fixed-inputs limestone_crusher
--plant-bill crates/isostate-matter/data/plant_trials/hand_breaking.toml
```

[Boulnois, pp. 52 and 57](https://www.gutenberg.org/files/55935/55935-h/55935-h.htm)
describes the hammers and quotes Codrington's rate of two
cubic yards of hard limestone a day. Allow 55% solid stone
at 2,700 kg to the cubic metre. That comes to about 2,271 kg
a day of road stone. The ordinary ring is about 64 mm across.
Our mill works to 10 mm. Try a quarter of the road rate for
the finer work. That last adjustment is a guess.

At ten hours a day this gives 17.62 hours a tonne, or 0.703
hours for the 39.9 kg load. The breaker buys a load of stone
for each load sold. The blows count as hand work in the same
class as hewing. The works buys two hammers weighing 2.722 kg
together for every 170 tonnes of yearly capacity, a year's
work of 300 days. The yard can still employ many breakers.
It keeps the same least size as the mill so that a cheaper
way to start a small business is a separate trial.

### Learning to use the stamp mill

A process learnt from `experience` waits on a multiple of the
average annual output in the warm-up. If that output is zero
the core uses a very large number, 10¹⁸. A new trade can be
busy for a century without bringing the island any nearer
to learning its next method in practice.

A `[[technique]]` can give `loads` instead. Set exactly one
of the two measures. One load means a unit of the good in
the game. The core compares the island's cumulative production
with this quantity. At the stated quantity the yearly chance
of discovery has reached half its maximum under the ordinary
rule. The quantity is an estimate. It sets no date.

For example, keep the two arguments for hand breaking above
and add these.

```
--trades crates/isostate-matter/data/trades/limestone_stamps.toml
--fixed-inputs limestone_stamps
```

The island knows how to break stone by hand. It can learn to
build a mill after gaining experience of the product. The
trial sets `loads = 136440.0`, a year at a mill's capacity of
11,370 loads a month. That is about 5,444 tonnes. Each method
buys the same weight of stone. The stamp mill pays for its
power and plant and needs about a fifth as much labour.

This is the one case where two techniques may take the same
row. The first is a hand breaker with its own tools and
hours. The second names it as a parent and takes the whole
original bill, including the drive. The two yards can go on
competing once a town has learnt both methods.

## Where things are

- [matter-route.md](https://github.com/wilsoniumite/isostate/blob/v0.6.0/docs/designs/matter-route.md): the route this page serves.
- [core-interfaces.md](core-interfaces.md): the four interfaces, the first of which comes with roles part 2.
- [matter-core.md](https://github.com/wilsoniumite/isostate/blob/v0.6.0/docs/designs/matter-core.md): "The bridge" and "A migration path", M1 to M6.
- [units.md](units.md): M2, the goods' units, `unit_t` and `no_mass`.
- [matter-inventions.md](matter-inventions.md): what matter cannot express.
- [../worlds/README.md](../worlds/README.md), [../worlds/inventory.md](https://github.com/wilsoniumite/isostate/blob/v0.6.0/docs/worlds/inventory.md),
  [../worlds/for-the-core.md](https://github.com/wilsoniumite/isostate/blob/v0.6.0/docs/worlds/for-the-core.md): what a world is, what ties the core to our history,
  and what the worlds ask of the core.
- [../rules/tasks.md](../rules/tasks.md), [../rules/goods.md](../rules/goods.md),
  [../rules/tree.md](../rules/tree.md), [../rules/abroad.md](../rules/abroad.md),
  [../rules/land.md](../rules/land.md), [../rules/mines.md](../rules/mines.md): the rules each part maps onto.
