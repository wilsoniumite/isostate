# The first day of 1750, and new land

Where the plan of the first day and the days after it part, and how a landing fares.

* **The first day has far too many carters: two in three are let go by April, for 0.2 to 0.9 pounds a head are sent where 1.1 were planned** | `first_day/usual.rs`; `trade/carrier.rs`; `first_day/begin.rs` | broken | `iso-run streets`, planet 5: 59,900 hours a day, then 22,600 | towns_hold, leaves_its_plan; look-towns, carters_of_first_day
* **The plan has no line for what a farmer sows against a bad year, so a rule fills the fields with bread: the whole region of planet 1 reaps twice what it uses in 1750, small ones what they use** | `fields/held.rs`, `sows_the_rest` | broken | without it 1900 on planet 7 starves | first_people; look-land, first_day_twice_the_corn
* **Barns of the cool country are too full: farms hold all that is left, and homes, works and merchants more on top** | `fields/open.rs`, `store_up`; `people/opening.rs`, `laid_in` | broken | `iso-run food`: 411 in January, 223 eaten | first_people
* **Half of the clothes in the plan are of skins sewn at home** | `facts/goods/cloth.toml`, `clothes.home_skins`; `first_day/usual.rs` | broken | 54 in 100 on 24 December; not looked at since | households
* **Rows begun in the first ten days of 1750 stand open longest: the plan has joiners, who a month later have no glass** | `first_day/usual.rs`; `towns/streets.rs` | broken | `iso-run housing --rows` | houses_finished
* **The board tells the plan as made in the first months, so the mean of 1750 is nearly twice too high wherever output is in it** | `world/wares.rs`, `stands_good` | broken | planet 5: 11.5 million in January, 2.4 in June | figures
* **By the end of March 1750 the country uses only 39 to 50 in 100 of what the plan of its first day uses** | `first_day/begin.rs`; `first_day/usual.rs` | broken | `iso-run morning --plan --streams`, 24 December | leaves_its_plan
* **In the first year the land takes 475 hours a head where the plan has 340 to 370, much of it for clearing** | `fields/choose.rs` | broken | the same command; ploughland nearly doubled in ten months | leaves_its_plan
* **With years lived beforehand a region opened nearly empty; not tried again since the first day has its plan** | `first_day/begin.rs` | broken | `iso-run run --number 21 --before 20`, the first ready planet, 24 December | none
* **On new land the farm that hires has next to no coin, and what it breaks belongs to none of those who work it** | `fields/ground.rs`; `fields/held.rs`, `would_hold` | broken | 25 December | own_ground
* **Settlers plant for a market that is not there: 4,000 people lay out 650 to 830 ha of orchard in the first month, much of it coffee** | `fields/choose.rs`, `gate` | broken | `iso-run morning --number 21 --start new --settlers --land --days 0,30` | first_people
* **On new land half of the street rooms stand empty at five pounds a year, and landlords hardly come down** | `towns/rooms.rs`; `towns/sale.rs` | broken | `--start new --settlers`, planet 1, 1754 | own_roof
* **On new land a well takes three years or more, and two of sixteen villages begin one in four years** | `building/wells.rs`, `sink_a_well` | broken | planet 7, region 14,-65: poor farms | water_rest
* **Hedges stand round every field of new land on its first morning: ground held since the first day counts as eighty years old** | `scene/fields/fence.rs`, `Fences::of` | broken | picture `new1750/landing.png` | first_people
* **Fruit trees stand full grown in their first spring: an orchard has no age** | `scene/woods.rs`, `Orchard::of`, `rows` | broken | picture `new1750/landing.png` | first_people
* **Tiled brick houses stand at the quay of new land in its first year** | `towns/plan.rs`, `Ages` | broken | picture `new1750/farm.png` | first_people
* **The plan of 1750 leaves some 200 hours a head idle: goods weigh little against wages, and owners soon have all they want** | `first_day/usual.rs`; `people/usual.rs` | hard ground | `iso-run morning --plan` | first_morning
* **New land has dearths: in 2 to 7 of 30 years over one in twenty dies, once one in five, mostly those with a trade and no field** | not looked into | hard ground | `iso-run run --start new --settlers --to 1780` | first_people
* **No country begins with heaps from earlier centuries, only with houses that lie in the grass** | `building/ruins.rs` | not there yet | read in the code | matter_stays
* **The plan of 1750 finds the rent of a field and takes that of a room as given; later years ask what a house costs** | `people/usual.rs`, `first_rent` | not there yet | read in the code | households
* **Those for whom the plan has no work are planned as if they were paid** | `first_day/usual.rs` | not there yet | read; paid by the hour the plan sank to nothing | first_morning; leaves_its_plan
* **The first evening finds farms 103 of the 176 hours that the plan has for them, and others 132 of 178** | `first_day/standing.rs` | not there yet | `iso-run morning`, 24 December | leaves_its_plan
* **The plan leaves out all sugar from cane, since cane sours within days** | `first_day/usual/making.rs`, at `books::FRESH` | not there yet | read in the code | leaves_its_plan
* **A first game does not start in seconds, as page 18 wants: the planet is made first, in one to three minutes** | `packing/`; ready planets packed with a region begun would do it | not there yet | first start of a packed copy | none; SPEED.md
* **A quarter to a third of all rooms are empty on the first morning, in Averil until June: 0.9 are laid out a head, and people rent 0.6** | `towns/given.rs`, `ROOMS_A_HEAD`; `towns/plan.rs` | guess | `iso-run roofs`; at 85 hours of rent 1 in 100 | own_roof, households, towns_hold
* **A room of 1750 lets for 200 hours, from memory: four times what a new one costs at the edge of a town** | `people/given.rs`, `FIRST_ROOM_HOURS`; `ROOMS_A_HEAD` | guess | 3,400 houses begun in the first year | leaves_its_plan; look-towns, streets_do_not_pay
* **Works open with coin for eight weeks and keep two or three; the plan of the first day would have to say who has it instead** | `works/given.rs`, `FIRST_STOCK` | small | a lower figure cost 2,000 lives by the end of 1751 | one_store
* **For some ten rounds of the plan nobody grows corn, since wool, tallow and eggs fetch thousands of hours; without that an opening is a third shorter** | `first_day/begin.rs` | small | 24 Dec | every_need
* **`ward_care` cannot be begun in 1750, though England had infirmaries from about 1730** | `facts/goods/service.toml`; `facts/builds/public.toml`, `hospital` | small | `iso-run matter --strict`, 24 Dec | every_need
* **The first weeks of the menders go into an order that mends nothing** | `building/menders.rs`, `as_ever` | small | read in the code | first_morning
* **The parsons of village churches are not in the plan** | `state/usual.rs`, `usual` | small | read in the code | first_morning
* **Farms of 1750 begin without the drills that some of them are taken to sow with** | `fields/open.rs` | small | read; later first years have their machines | taking_up
* **27 people who live from a business on new land open with 230 to 390 pounds a head and 165 to 230 servants: what the plan has over falls to them** | `first_day/usual.rs`, `owners` | small | planet 21 | first_people
* **Another name for a town is another history: luck is drawn by its name and not by its place** | `people/usual.rs`:62, `people/opening.rs`:46, `banks/found.rs`:66, `trade/founding.rs`:35 | small | read in the code | none
* **New land hardly ever gets a second market: six of eight landings have one town after thirty years, for 6,100 to 13,100 people** | `towns/founders.rs`, `hands_for` | small | `iso-run run --start new --settlers --to 1780` | first_people
* **Few works stand on new land after thirty years, 1 to 27** | not looked into | small | `iso-run run --start new --settlers --to 1780`, four landings on planets 5 and 7 | first_people
* **New land has no council and no government in its first fifteen years** | `state/council.rs` | small | planet 5, 24 Dec; not looked at since `first_people` | law_and_offices
