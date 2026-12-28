# Towns, streets and houses

Who builds where, who lives where, what a room lets for, what holds a building up (`towns`, houses and menders in `building`).

* **Doors and glass hold up all building: 1 to 300 tonnes of doors a year, where mending alone would take 340** | `people/making.rs`; `works/demand.rs` | broken | `iso-run housing`, planet 5 | houses_finished
* **Timber holds up most of the houses that stand open: 160 rows of 262 lacked it for the part at hand** | `building/project.rs`; `fields/gather.rs` | broken | planet 5, luck 5, end of 1751 | houses_finished
* **What is finished in the streets are sod houses and log cabins** | `towns/homes.rs`; `facts/builds/homes.toml` | broken | `iso-run housing`, planet 5 to 1754: one of 634 plain town houses was finished | towns_hold, houses_finished
* **Old houses in the streets are pulled down for better ones that then wait for years** | `towns/streets.rs`, `replace` | broken | Averil: 2,200 of 114,100 rooms gone by the end of 1751 | towns_hold
* **Clerks and masters live in town no more than before** | `people/near.rs`, `works_at`; offices founded in villages | broken | `iso-run streets`, planet 5: of office people 37 in 100, then 27 in 1754 | towns_hold; look-towns: no_city
* **Building to let stops for half a year and more, in six of eight runs, and then thousands of houses are begun** | `towns/streets.rs`, `would_come` | broken | `iso-run housing`, planets 5 and 7 | houses_finished
* **A room lets for three to seven times what a new one has to bring, and yet a house takes 63 months and one in three is given up** | `towns/rooms.rs`; `building/project.rs` | broken | `iso-run housing`; Stella's game, January 1844 | refute-towns-state (the twelfth of look-towns was a month held against a year)
* **Half-built rows are hardly ever taken on, 357 of 6,000: looked at once a year, from their own street, for the same kind** | `building/ruins.rs`, `ruin_for`; `towns/streets.rs` | broken | planet 5, seven years | houses_finished, few_markets
* **Hardly a mason's farmhouse is finished: 52 were begun in two years and stood at a quarter done, for want of doors** | `people/roofs.rs`, `masons` | broken | `iso-run roofs`; with `--give` 28 of 44 | own_roof
* **A market with 20,000 people round it has 2 to 1,000 in its own streets: who deals there does not think of living there** | `people/rooms.rs`; `towns/founders.rs` | broken | `iso-run towns` | few_markets; look-towns, post_called_town
* **Rows of cottages that a works asks for are never finished; two bills grew from some 800 pounds to over 7,000** | `towns/cottages.rs`; `works/rooms.rs` | broken | `iso-run run --works` | few_markets
* **Builders gave 15,000 pounds for nails worth 1,800: a week's delay is priced by what the founder dreams of** | `building/buying.rs`, `most_for` | broken | small region, two years | true_bills; look-works, founders-count-buyers
* **A quarter to a half of what wants mending is done: rising sites bid timber, boards and doors away** | `building/menders.rs` | broken | `iso-run coin`, last table | nothing_stuck
* **Where a founder and a landlord want the same old walls on one day the second pays and gets nothing** | `towns/lofts.rs`, `loft`; `works/refit.rs`, `walls_taken` | broken | read in the code | later_life
* **Few build in the streets of towns, and whoever does is served no sooner** | `towns/streets.rs`, `building/project.rs` | hard ground | `iso-run housing`: 19 months in the streets, 16 in the lanes, planet 7 | towns_hold; look-towns: streets_do_not_pay
* **Parks, churches, a well at the door, fever and smoke are not in the choice between street and lane** | `people/near.rs`, `Choice` | not there yet | read in the code, 28 Dec | towns_hold
* **Nobody builds himself a house on a plot in a street: he puts up a cabin or buys what a landlord built** | `people/roofs.rs` | not there yet | read in the code | own_roof
* **Nobody looks for a better street: the rich live where rooms were free on the day** | `people/rooms.rs`; `towns/card.rs`, `tenants` | not there yet | seen on street cards | told_truly
* **No street of a large town has been seen to grow offices and shops in a game, only in towns laid out for a look** | `towns/streets.rs`; `works/begin.rs` | not there yet | `iso-run view --town` | town_look; look-towns, no_city
* **A cottage of three rooms costs 9 pounds to build, where a steward of 1775 reckoned with 50 to 70** | `facts/builds/homes.toml` | guess | N. Kent, from memory; look it up first | houses_finished
* **Nearly half of all rooms in a laid-out city of 2040 are council estates: no council is asked for the money** | `towns/sample.rs`; `towns/homes.rs` | guess | `iso-run view --town`: 45 in 100 | town_look
* **What a master owns is weighed by parts: a thousand of a merchant's house, some hundreds of a farm** | `people/near.rs`, `works_at` | small | read in the code, 28 Dec | towns_hold
* **Three in five of the houses begun are lanes by the fields, since every field is looked at once a year** | `towns/streets.rs` | small | `iso-run housing`, luck 1, planets 5 and 7 | houses_finished
* **Landlords in old towns build rows of turf houses; `for_oneself = true` on `sod_house` ends that, once doors are made** | `facts/builds/homes.toml`:71 | small | tried: nobody builds after the first year | houses_finished
* **What a dearer or cheaper room does to poor families nobody has looked at** | `people/rooms.rs` | small | rents follow the silver that is found, not the houses | houses_finished
* **One room is like another: nobody rents a house, and a group can have half a room a head in ten streets** | `people/rooms.rs` | small | read in the code | own_roof
* **Nobody was ever seen to go home for the winter** | `people/moving.rs`; `WINTERS_AT_HOME` | small | `iso-run roofs --people 60000 --on 1750-11-10 --into Darkholt` | own_roof
* **Whoever weighs a house by his field leaves out the walk from the lane every day** | `people/roofs.rs`, `wishes` | small | read in the code | own_roof
* **Whoever puts up a cabin in a street asks nobody and pays the owner of the ground nothing** | `towns/farmsteads.rs`, `cabins_stand` | small | read in the code | own_roof
* **Bare guesses that are no givens: 1.25, 4.0, 0.25, `SOME`; 800 and 1,500 m; `HALL_WITHIN_M`, `NEXT_STREET_M`, `STONES`** | `people/journeys.rs`; `towns/cottages.rs`, `founders.rs`, `sale.rs`; `building/ruins.rs` | small | read in the code | few_markets
* **A works made into flats stands for ever, even where the flats are given up or fall** | `works/refit.rs`, `walls_taken` | small | read in the code | later_life
* **Nobody asks whether old walls suit what goes in: only the floor is counted** | `works/refit.rs`, `empty_walls`, `weigh` | small | a charcoal furnace moved into a coach works | later_life
* **Nobody can order doors: who hears that the line is long goes away, and the joiner never learns of him** | `towns/streets.rs`, `would_come` | wish | orders without a day were tried and built fewer | houses_finished
