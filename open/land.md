# Land and farms

What is wrong or missing in `fields` and in the ground itself: fields, crops, herds, woods, seed, who holds what. New land is in `first-day.md`.

* **A horse still costs 19 to 46 pounds on planet 7 in 1775, two to five times what it takes to rear one, though there are twice as many since mares no longer eat the oats of a horse at work** | `fields/breed.rs`, `week`; `ground.rs`, `herds` | broken | `run --number 7 --cut 120,160 --to 1776`, two lucks | carts_and_horses, mad_prices; look-markets, horses-died-out
* **Each town lacks seed about once in three years: in January it costs up to ten times bread corn, and such fields then lie bare for years** | `fields/seed.rs`, `sow_others` | broken | `iso-run echo --good rye`; the News of planet 7 | no_echo, harvests; look-land, fields_without_seed
* **Tobacco runs away: 1,400 to 17,000 hectares in ten months of 1750, and 63,000 to 90,000 in the second year from 1900, where the plan has 1,500** | `fields/choose.rs` | broken | `iso-run morning --plan --streams`; `iso-run food --from 1900` | leaves_its_plan, first_bread
* **Firewood costs ten times as much after four years: woods are felled faster than they grow** | `fields/forest.rs`, `choose.rs` | broken | `iso-run food --number 3 --luck 6 --months 84` | corn_over; look-merchants, markets_do_not_grow_together
* **Half of all fruit, beets and vegetables rot: they come in when nobody has idle hours** | `people/putting_by.rs` | broken | `iso-run food --goods` | corn_over; look-markets, fruit-and-greens-rot
* **Whoever wants ore takes the highest bid that any one town made in vain as the price of all that is lacking anywhere** | `knowing/search.rs`, `wanted` | broken | read in the code, 28 Dec | who_hears; read-same, look-ideas: slate-rush
* **Farmers give up their dams within weeks: the bill moves three to fifty times between plan and market** | `building/water.rs`, `dams_for_fields` | broken | planets 1 and 3, eight years: 4,800 pounds became 249,000 | water_and_wires
* **Orchards are laid out by what the best tree would bring, and nobody asks who eats the fruit** | `fields/choose.rs`, `lies`; `fields/open.rs`, `as_wanted` | broken | four tenths of the fruit rots | look-land, orchards_without_trees; look-markets, fruit-and-greens-rot
* **Families mean to sow more than they can: no sum of theirs knows that the weeks of sowing are dear** | `fields/choose.rs`, `small.hour` | broken | `iso-run follow --thinks fields` | harvests
* **In many towns corn and milk fetch only what flail, pail and cart cost, for farms bring more than towns buy** | `fields/open.rs` | broken | first years of planet 7 | harvests; look-land, first_day_twice_the_corn
* **Farmland sells for about ten years of what it leaves, where England paid twenty to thirty** | `people/stakes.rs`, `GROUND_ASKS` | broken | sales of the first years, 23 December | land_and_herds
* **Goats crowd out cows, in a cool country too: no rule says what kept them out of England** | `facts/living/herds.toml`; `fields/range.rs` | broken | 180,000 to 320,000 in a region after 5 to 12 years | harvests
* **In a dear year pigs grow tenfold in number, though the plan has no sty that loses money** | `fields/breed.rs`; `SHEDS_DIFFER` | broken | 24 December, not looked at since | harvests
* **Potatoes cost 30 to 40 pounds a tonne beside maize at one to three: planters pay any price** | `fields/seed.rs` | broken | `iso-run gaps`, planet 7, 24 December; not seen since no_echo | gaps_close
* **Since benches are full 2.4 in 100 fewer live in the cool country in 1753: less corn, more sheep** | `people/own.rs`, `week`; `fields/held.rs` | hard ground | `iso-run food --number 5 --region 48,-20,120,160`, four lucks | at_the_bench
* **The cool country has dearths in 1755 and 1760; it eats a third more than it reaps, and whether it can feed 390,000 is not known** | `fields/soil.rs` | hard ground | `iso-run food --number 5 --region 48,-20,120,160` | corn_over
* **Nobody wins ground from a river: a wall opens no new land to a town, and no loop can be cut off** | `building/walls.rs`; `land/rivers.rs` | hard ground | read in the code; cells, tracts, boats, bridges and walls hang on the line | water_rest
* **Vegetables cannot be soured: there is no such good** | `facts/goods/food.toml` | not there yet | read in the facts | corn_over
* **Field beans give fodder and nothing to eat, though peas and beans were the bread of the poor** | `facts/living/crops.toml`, `field_beans` | not there yet | read in the facts | feeds_itself
* **A farm sells in one market all year, though the next may pay half as much again** | `fields/sell.rs`, `markets` | not there yet | `iso-run dearth`; on foot it does not pay, by cart nobody goes | bread_moves
* **Bones broken for the fields, as in Yorkshire before 1842, are missing; the rule of the plan that drove them out has changed since** | facts/goods; `first_day/usual/making.rs`, `new_and_plain` | not there yet | read in the code, 28 Dec | every_need
* **No family owns a team, so none has an ox to sell in a bad year** | `fields/held.rs` | not there yet | read in the code | own_ground; read-design, many-farmers
* **Two districts are equally alike however far apart they lie, and rain and warmth know nothing of each other** | `fields/sky.rs`, `SKY_SHARED` | not there yet | no figure for the distance was found | harvests
* **Potato blight is missing, and what some thirty crops fear is from memory** | `facts/living/crops.toml` | not there yet | read in the facts | harvests
* **New ground begins without mould, though black prairie earth bore for decades without dung** | `fields/ground.rs`, `Soil` | not there yet | read in the code; no figure was looked for | harvests
* **No family borrows to buy a field, or the beasts of the farm on which it means to begin: only whoever has coin over can. No lender takes a beast on the grass as security** | `people/stakes.rs`; `people/farms.rs` | not there yet | read in the code | land_and_herds; farm-door
* **There are no furs, so hunters bring meat and hides alone** | `facts/goods` | not there yet | read in the facts | land_and_herds
* **Foul ground and its cleaning do not exist** | nowhere in the code | not there yet | read in the code | later_life
* **A family that sells corn does not ask what it is worth in a beast of its own** | `people/own.rs`, `sell` | not there yet | read in the code, 28 Dec | money
* **No source says how dear firewood was beside wheat in England** | `facts/` | guess | only G. Clark (2004) has it, as faggots; it rose tenfold from 1540 to 1620 | corn_over
* **Some 20 of 165 that beasts give goes bad: larders buy for a week, and barns churn and salt too little** | `people/putting_by.rs`, `fields/dairy.rs` | small | `iso-run food --goods` | corn_over
* **Farmers who might sell in another town know its price of today, not what has been told of it** | `fields/choose.rs`, `gate` (`tf.price`) | small | read in the code, 28 Dec | who_hears
* **All of a group hold land alike, and nobody who farms for himself hires a hand: a farmer with thirteen hectares works them alone or lets some go, where in England two in three had servants living in** | `fields/held.rs` | not there yet | `iso-run livings`, planet 5, 80 by 100 km; comparison/reading/holdings.md | own_ground; read-design, whose-field; farm-door
* **The seed that is kept in the lofts of families comes out of the ricks of all of them, and whoever has just begun and could not pay for his has it from the others** | `fields/seed.rs`, `gains` | small | read in the code | farm-door
* **Nobody knows which tract a family farms, so its house goes where most are lacking and not to its own field** | `fields/held.rs`; `towns/farmsteads.rs` | small | read in the code | own_roof; read-design, whose-field
* **A family that sells its field stays on it as a tenant, and nobody notes whose the walls are** | `fields/estates.rs`; `people/roofs.rs` | small | read in the code | own_roof
* **The rent of a family's ground is one figure for the whole town, however good or poor its tracts are** | `fields/owners.rs`, `leaves_m2` | small | read in the code | own_ground
* **Where land passes between two markets that both have landlords, those of the new one have it afterwards** | `fields/owners.rs`:96 | small | read in the code | few_markets
* **A ditch nobody scours and a mill nobody minds cost hours, and no harvest suffers where the hours are lacking** | `fields/digs.rs`, `Keeps` | small | read in the code | water_rest
* **A pump house burns only what a farm's engine burns in the same hours, which is too little** | `fields/given.rs`, `LIFTS_HOURS`; `fields/digs.rs`, `Keeps` | small | read in the code | water_rest
* **Which woods belong to an estate is luck, by the share of let land** | `fields/choose.rs`, `keeper` | small | read in the code | land_and_herds
* **All fields of one crop in a climate are ripe on one day, where hill and valley are weeks apart** | `fields/lay.rs`, `calendar_of` | small | read in the code; seen in the picture | field_work
* **A farm of a hundred hectares and one of a thousand count as one size when a machine is weighed** | `fields/taking.rs`, `usual_ha` | small | read in the code | taking_up
* **The harvest on a tract's card counts only what still stands: a last patch of millet read as 236 in 100** | `fields/show.rs`, `harvest` | small | card of a tract | harvests
* **The oxen on sale in a town are its farms' own teams, at what one saves them, so carriers get few** | `fields/open.rs` | small | `iso-run gaps --watch`, 24 December; not seen since mad_prices | carts_and_horses
* **Boats that stay in keep their hands as long as they are hired, and pay them for nothing** | `fields/yards.rs`, `goes_out` | small | read in the code | water_rest
