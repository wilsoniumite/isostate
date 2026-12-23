# Left open after the mending of 22 December 2026

218 findings came of the five walks and five readings, and 44 more of looking again. What
follows was asked of a crate in the very last round, when nobody was left to do it. Check
each in the code first: some were done by their owner in the same hour.

* **building** (asked by planet, land and ways): begin.rs `find_place_again` (line 359) asks with `reuse: false`, so after one refusal a road is looked for as if no old track or road were there. It should ask as promote.rs `leg` does: `reuse: kind.medium == Medium::Road`. It matters less now, since the first line already goes round yards, but a yard built between plan and staking still leads there.
* **building** (asked by planet, land and ways): begin.rs `asks` grants a right of way (paid, no say) only where a plan betters one single link. A road along several old tracks goes through `ground::price` and `cost::way`, where the holder of a field may refuse (cost FIELD_WILL_NOT, 3 in 100 for each use of a tract, until a court may force a sale). The finder therefore leaves the old track in such a tract, and finds nothing if the tract at the end of the line is one of them. If carts' old ground is to give nobody a say, building and cost have to allow it for every stretch on a worn track, and `LinePrices::ground` would have to tell the finder the court's price there.
* **building** (asked by planet, land and ways): A lane that a parish paid for is counted by the measure (ground.rs `pay_for_ground` turns fields into `Use::Way`). ending.rs gives that ground back through `lay_open_track` only where a plan betters one single link. Where a road takes the place of several lanes, or a lane grows over, those metres stay `Use::Way` for good, though the new road takes its own ground from the fields beside them.
* **building** (asked by books, market and banks): links.rs:337-346, `best_better`: when a full way gets another lane or track, `saves` and `tolls` are sent on without the upkeep of that lane, while the betterment above it (lines 333-335) takes `keeps` off. That figure becomes `plan.a_year` through `pay_as_owner_for`, `pay_for_road` or `undertake`, although the board says a_year is after everything it takes. Banks now value a way over 100 years, so this counts for a little more than before. Take one lane's `bill::wear` off both figures.
* **towns** (asked by books, market and banks): streets.rs:318, `replace`: the years left in old walls are `b.parts.first().years - age`, the part at its best, and not of what the row is built of. It should ask `homes::walls_last(look.facts, b, h.material)`, as new homes do. Until then towns keeps a mud-brick row standing in its sums for up to 100 years while banks now use the shorter life.
* **towns** (asked by books, market and banks): homes.rs:46 and streets.rs:252: `keep` is the bill's upkeep, which already contains the walls anew every so many years, and the same sum also ends when the walls are through. This is the double count of Z1.7, for houses. It needs one decision for all parts, see still_weak.
* **works** (asked by cost, knowing and state): `works/src/page.rs:40-41` has its own copy of the old rule (`law.min(usual)`), so `WorksLine::hands` on the board now disagrees with `works::page::hands` and everything else that asks `cost::day_hours`. Under the eight-hour law the board would show about a fifth too few hands. Replace both lines by `let full = cost::day_by_law(night.givens, board.effects.to(Some(w.town), "law.day_hours", None));`.
* **building** (asked by cost, knowing and state): `building/src/posting.rs:65` divides by `cost::usual_day(night.givens)`, while `project.rs:678` divides by `cost::day_hours`. Under the eight-hour law `ProjectLine::hands` is about a quarter too low. `write_lines` has the board: hand the law from `board.effects` to `line_of` and divide by `cost::day_by_law`.
* **people** (asked by cost, knowing and state): `people/src/telling.rs:255` and `:270` show `cost::usual_day` as the day on a trade's card, whatever the law says. It should follow the law, for instance by `cost::day_by_law` with the region's `law.day_hours`.
* **fields** (asked by cost, knowing and state): `fields/src/tools.rs:132` and `show.rs:86` reckon the days of a farm's machines with `cost::usual_day`, while `town.rs:242` and `week.rs:402` use `cost::day_hours`. With the law now biting, the first two count on about a third more machine hours a day than the last two allow under the eight-hour law. One of the two should be chosen for all four.
* **cost** (asked by works): A wish, not a fault: a public function for what a helper does in an hour in a town (`Sheet::does`). works/src/machine.rs has to repeat the power of NOVICE by hand, and would go wrong again if `Practice` changes.
* **people** (asked by works): INTO_ONE (0.3) and the form of `gives` in stakes.rs are now mirrored by works::VENTURE and `found::joins`. Whoever changes one has to change the other. A word beside INTO_ONE would help.
* **state** (asked by works): Only a comment: the head of state/src/firms.rs says a bought firm `is run as before`. It is, but `works` now holds its price to cost and a fair return, so the chest gets less from it than a monopolist would.
* **building** (asked by works): src/posting.rs:65 divides hours by `cost::usual_day`, while project.rs:678 divides by `cost::day_hours`. Under a law on the day the board and the card show different numbers of hands. `cost::day_by_law` with the board's effects would serve both.
* **cost** (asked by fields and trade): Wish, not a break: a door such as `pub fn does(look, town, helper: usize) -> f64` that hands out `Sheet::does`. The formula for practice with a machine now stands twice, in cost/src/town.rs and fields/src/tools.rs, and works, building and screens need it too (see also_found). With that door, `does_here` in fields becomes one call.
* **screens** (asked by world, record and game): Optional; nothing is wrong without it. `Ctx::shade` in screens/src/pages.rs still gives nothing where the played and the compared history number a thing differently. `game` can answer for those now. Pass the figure as the compared history numbers it: the figure itself while the history on show is the `Without` one, otherwise `self.twin(figure)`. The comment there, that the coin histories are asked by number, is no longer true.
* **screens** (asked by world, record and game): screens/src/twins.rs holds a second copy of `same` and `figure`. Use `record::twins::{same, figure}` and keep only `thing` and `is_to_come` there, so that the rule stands once.
* **works** (asked by ui, views, screens and app): works/src/machine.rs:41 reckons the hands' hours a machine saves as wear * life / (1 + upkeep) * h.does_hours, the full rate. The wear comes from `cost::run`, which since D4 divides does_hours by the town's practice (cost/src/hands.rs, `Crew::set`). So where the idea is young, `does`, `instead` and `saves` come out too large, by up to NOVICE (2.5) times and bounded only by `most`, and a works would buy machines that do not pay. It should use the practised rate, as fields/src/tools.rs `does_here` does. Read in the code, not run.
* **building** (asked by ui, views, screens and app): building/src/bill.rs:106 (`by_hand`) divides the minding by the full h.does_hours, while the hired machine on the bill was reckoned at the practised rate. Where the idea is young the extra hours for hands come out somewhat too many. Small. Read in the code, not run.
* **cost** (asked by ui, views, screens and app): A wish, not a fault: a public `cost::does(look, town, helper) -> f64` would give one answer for what a machine does in an hour in a town. cost and fields each have the sum, works and building lack it, and screens now has a third copy because it has no Look.

## Known to be weak

What each mender said of their own work, before anything had been run. Check in the code first.

**facts and matter**
* Hewing in mines is still paid as a labourer's hour, though words/en/ideas.toml says the miner hews coal and ore and is paid above a labourer. To give it to the miner, the tunnel machines must first be kept out of the mines. `Helper` can name trades and recipes but not builds, so this needs a list of builds on `facts::Helper` that `cost::packed` and matter's closing.rs both read.
* Recipes with craft carter, seaman or farmhand (carriage.cart, two of the posts, fish.shore, fish.boats, fish.ponds) still give their hauling to the labourer, so a forklift may help a cart or a post rider. For the farmhand a plain change would do harm: closing.rs does not look at `does` outside farm work, so plough teams and forest harvesters would help in fish ponds.
* Sinking shafts, opening pits and boring holes (shaft_mine, open_pit, quarry, diggings, sluice, borehole_metre) also name the miner but are no way pieces. Their hauling stays with the labourer, so a rock drill does not help to sink a shaft.

**planet, land and ways**
* A new line is held against the outlines of yards with its whole width and a margin. Only along an old track is it not: a yard whose wall stands within half a road's width of one can still be refused at the staking, since the new road is 7 to 9 m wide and the track 5 m. Houses along a street are still looked at by the middle of the line, every fifteen metres.
* A turnpike along old tracks now costs its ground, so fewer will pay than before. That is the true bill, but the numbers for tolls and parish purses were guessed without it.

**books, market and banks**
* The two findings pull against each other. For plants (works/src/prospect.rs:246), homes, quays and field works, a_year is also told after `bill.upkeep`, which renews every part, so by the reasoning of Z1.7 those should not end with their materials either. I carried out Z4.6 because `building` and `towns` reckon the same way, so lender and asker now agree, but for such plans it values poor stuff somewhat lower than the reasoning of Z1.7 would. It is plainly right for finished houses, where KEEP_UP is a flat share whatever they are built of. My view: write a treaty that upkeep renews all parts, and let every plan whose a_year is after upkeep be valued over one common horizon in banks, building, works and towns.
* For a standing works the material is a guess from today's prices. If timber has become dear since it was built, a timber shed is valued as brick. A material on WorksLine would settle it.

**cost, knowing and state**
* `WORKED_DAY` = 10.5 is from memory. The size of every effect of an hours law hangs on it: at 12 hours the ten-hour law would take off 17 in a hundred and not 5.
* `people` has `LONG_DAY` = 10.5 for a neighbouring thing (all that somebody can do in a day, house and children counted). The two are separate givens with the same number, and a player who changes one does not change the other.
* A hall looks at the posts of a trade once a week, on that trade's market day. Until then it still counts people who left or cut their hours during the week.

**people**
* Government stock is not handed down. `can_pass` covers shares and farm leases only, so when holders die the stock stays with their group until that group folds into another. What has been paid back in coin is handed down. Ending and agreeing anew, as is done for shares, would pay the loan off, so this needs an act in the books that changes who is owed.
* Interest is entered evenly week by week from the promise, while the coin comes each quarter. In the quarter in which the state first fails to pay, up to three months of interest have been counted that did not come. The slow mean corrects it over about a quarter.

**works**
* `joins` uses the mean patience (WAITING). The groups of a small town can differ from it, so some lists will still close too thin, above all for plans that earn little more than waiting costs.
* VENTURE and INTO_ONE are one guess written in two crates, because `works` may not read the givens of `people`.
* If the price of an input and of the product move apart between two monthly reckonings, the plan of the week (`pays` in week.rs) still compares today's income with a cost up to a month old. That was so before.

**fields and trade**
* A new town takes over the tools of the town its land came from, with that town's `does`, until its own first weekly look, at most seven days later.
* Cost and the farms now agree on what a machine does in an hour, but not on the waiting for it: cost reckons whole machines on a farm of fixed size, fields spreads the waiting over the hours of the season and halves it where the machine already stands in the yard. So the posted cost of corn and the farmers' own sum can still differ somewhat.

**building and towns**
* least_own guesses at the bank from outside: the usual patience, the pencil's weeks, the life of the first metre-build. A bank much less patient than usual still lends less than the owners count on. The margins (DEARER, and OWNERS_PUT above the least) cover a line that such a bank finds worth about 0.15 of its bill less.
* A line under way that runs short soon after its owners were last asked still waits until ASKS_AGAIN (1 year) is over. The finding named this as well. I left the given alone, because the larger first asking should make it rare.
* Lines that only just pay now need 0.55 to 0.65 of their cost from owners, so in poor regions fewer of them will be founded. That follows from what banks lend and is not a fault of the sum, but it will show in the histories.
* On a bettered track the few metres in front of a works' gate are left out of the road's ground as well, since they lie within the margin of its yard.

**world, record and game**
* Where a coin history has the town but no figure for some month, that month's shade is made of the histories that have one, as before.
* A town founded after the parting on another spot, or a works, way or group begun on another day, has another key and so counts as another thing. Such figures get no shade, even where a person would call them the same.

**ui, views, screens and app**
* A machine nobody knows is shown at its full rate and one just learnt at its practised rate, so the figure jumps up on the day the idea arrives. In the list and in `nearest_machine` an unknown machine can therefore stand before a known one. The tooltip gives the reason.
* The outline of a town is a circle of the size of its built ground, as `scene::outline` makes it, not its true edge.
* The outline follows a click one picture later, because the maps are laid before clicks are carried out. The map views have the same delay.
* The outline has the panels' orange (201, 96, 42), while draw marks pieces in a lighter orange of its own (0.93, 0.50, 0.16). A chosen street or site can show both at once.

## The look of towns, after the twenty faults of 23 December 2026 were mended

All twenty are mended at their cause; the full list is in `.claude/reports/townstrue.json`. From afar a
town keeps its true size, as decided that evening (ROADMAP.md). What is still open:

* **A ship at the quay keeps her sails set.** `quays` puts her down with a turn from 4 up, and from
  there on her sails are to be furled; that is drawn in the branch with the new ships.
* **Between the towers and the terraces there is only a thin belt of flats.** Round a court (4 to 6
  storeys) they win over a terrace only where a room saves some 85 hours a year, one street in
  twenty about 1900, and offices take many of those: 60 blocks, two rooms in a hundred, in a city of
  300,000 in 1950. What a journey and the custom of passers-by are worth (`TOWN_TRIPS`, `CUSTOM_HOURS`)
  are guesses, and they say how broad the belt is.
* **Nearly half of all rooms in a city of 2040 are in council estates** (45 in 100). The sample reckons
  in hours and knows no council that has to find the money.
* **A great pit is a bare sheet from afar.** At a kilometre across, with one road round it, it looks
  like a missing tile beside a town of 1750 (Stratcreek and Ulfkopje on planet 7). It is laid by `mines`.
* **Shadows cost the most in a large city**: 14 to 22 million triangles in the shadows and 1 to 3
  million in the picture, between 2.5 and 15 km over a city of 300,000. It was 12 to 19 before the
  greens and trees came.
* Slabs still have an end wall without a window (`drawn`).
* **Half of all houses stand empty by the books in March 1750** (planet 7, region 120 by 160 km). A town
  with its villages: Stratcreek 20,901 houses, 13,938 of them empty, 43,441 of 70,834 rooms free;
  Marfell 8,591 of 16,903; Ulfkopje 8,192 of 20,121. The picture drew shells without roofs from it. It
  does so no more in the first ten years, but the count is wrong or far too much was built
  (`towns`: what the first day lays out against who moves in).
* The region of planet 7 that was looked at has no frost. Snow on roofs and slush in the streets
  were looked at before the last merge only.

## Numbers to look up or fit when tuning begins

* **The land** (planet, 23 December 2026). The causes are real, the sizes were chosen by trying
  some eighty mixtures on planets 1 to 8 and looked at once more on 9 to 16: SWELL 500, SWELLS_LAST
  15, HEAT_LIFTS 1000 (1,600 by memory of the source), CUTS_SHALE 1 (granite is then cut at a third
  of the least its source gives), CHALK_FALLS 20, STREAM_BEGINS 100, MELTS 20, HILLSIDE_KM2 2,
  CREEPS 0.1. Middle height is 217 m where the Earth has 376, land over 2,000 m 1 part in 100 where
  it has 6, coal under 2.4 parts in 100 where page 3 says 4. The builder's guess at the next cause:
  the floor of the sea grows too old (270 to 310 million years, the Earth's 60 to 80), so little of
  it sinks and arcs add little new land. That would move the continents.
* **The first day** (fields, trade): FIRST_HAULS (6 t km a head a year), BEAST_WORKS (6 years for an
  ox) and GROUND_HOURS (200) are from memory.
* **Purses and prices of the first day**: the first price of scrap iron (0.2 hours a tonne) is far
  too low; within four months it stands at 48,000 times that.

## Wishes for the picture

* The relief hardly shows: the globe is coloured by climate with a faint shade, and trees hide the
  tablelands from afar. A stronger shade of the hills in scene and draw would show what planet now
  makes.
* The crowd in the sounds comes from people() in sound/src/made/towns.rs, one number for a town.
  Nobody has listened yet.
