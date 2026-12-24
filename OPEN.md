# Left open after the mending of 22 December 2026

218 findings came of the five walks and five readings, and 44 more of looking again. What
follows was asked of a crate in the very last round, when nobody was left to do it. Check
each in the code first: some were done by their owner in the same hour.

* **building**: a lane that a parish paid for is counted by the measure (`Use::Way`). Where a made road takes its place the ground is given back, however many links it had; where a lane only grows over, those metres stay `Use::Way` for good.
* **cost** (seen by whoever checked the losses, 24 December): `town.rs` `price` and `had` take the mark of the last market for the price of a good, however little was sold there. Where somebody gave a fortune for the last kilogram, everybody plans with that as if it were the price of a load: on planet 7 a farmyard still stands at 235 million pounds and a planner of houses hopes for 1.6 million a year. `building` reckons its bills by the slow price now, in which every market counts for what was sold on it. The page of costs, the founders' sums (`works`) and the rents that `towns` plans with should do the same, or weigh the last mark by its amount.
* **works** (the same): `roofs::host` and `roofs::firm_of` never act. In three whole regions (0.8 to 1.2 million people) not one step shares a roof or a firm on the first day: the first day has one or two works of twenty hands, cloth both times, and all others are rows of small ones, which the rule leaves out. Whoever writes the plan for the first day decides whether rows can share a roof too.
* **towns** (asked by books, market and banks): homes.rs:46 and streets.rs:252: `keep` is the bill's upkeep, which already contains the walls anew every so many years, and the same sum also ends when the walls are through. This is the double count of Z1.7, for houses. It needs one decision for all parts, see still_weak.
* **works** (asked by cost, knowing and state): `works/src/page.rs:40-41` has its own copy of the old rule (`law.min(usual)`), so `WorksLine::hands` on the board now disagrees with `works::page::hands` and everything else that asks `cost::day_hours`. Under the eight-hour law the board would show about a fifth too few hands. Replace both lines by `let full = cost::day_by_law(night.givens, board.effects.to(Some(w.town), "law.day_hours", None));`.
* **people** (asked by cost, knowing and state): `people/src/telling.rs:255` and `:270` show `cost::usual_day` as the day on a trade's card, whatever the law says. It should follow the law, for instance by `cost::day_by_law` with the region's `law.day_hours`.
* **fields** (asked by cost, knowing and state): `fields/src/tools.rs:132` and `show.rs:86` reckon the days of a farm's machines with `cost::usual_day`, while `town.rs:242` and `week.rs:402` use `cost::day_hours`. With the law now biting, the first two count on about a third more machine hours a day than the last two allow under the eight-hour law. One of the two should be chosen for all four.
* **cost** (asked by works): A wish, not a fault: a public function for what a helper does in an hour in a town (`Sheet::does`). works/src/machine.rs has to repeat the power of NOVICE by hand, and would go wrong again if `Practice` changes.
* **people** (asked by works): INTO_ONE (0.3) and the form of `gives` in stakes.rs are now mirrored by works::VENTURE and `found::joins`. Whoever changes one has to change the other. A word beside INTO_ONE would help.
* **state** (asked by works): Only a comment: the head of state/src/firms.rs says a bought firm `is run as before`. It is, but `works` now holds its price to cost and a fair return, so the chest gets less from it than a monopolist would.
* **cost** (asked by fields and trade): Wish, not a break: a door such as `pub fn does(look, town, helper: usize) -> f64` that hands out `Sheet::does`. The formula for practice with a machine now stands twice, in cost/src/town.rs and fields/src/tools.rs, and works, building and screens need it too (see also_found). With that door, `does_here` in fields becomes one call.
* **works** (asked by ui, views, screens and app): works/src/machine.rs:41 reckons the hands' hours a machine saves as wear * life / (1 + upkeep) * h.does_hours, the full rate. The wear comes from `cost::run`, which since D4 divides does_hours by the town's practice (cost/src/hands.rs, `Crew::set`). So where the idea is young, `does`, `instead` and `saves` come out too large, by up to NOVICE (2.5) times and bounded only by `most`, and a works would buy machines that do not pay. It should use the practised rate, as fields/src/tools.rs `does_here` does. Read in the code, not run.
* **cost** (asked by ui, views, screens and app): A wish, not a fault: a public `cost::does(look, town, helper) -> f64` would give one answer for what a machine does in an hour in a town. cost and fields each have the sum, works and building lack it, and screens now has a third copy because it has no Look.

## Known to be weak

* **ground of one's own** (`OWNGROUND.md`): (a) Inherited land does not run out by family: all of a group hold alike, and a farm hand's group that has come to enough ground is still called farm hands. (b) A craftsman or labourer who starves beside free land takes up the land only by changing trade, which takes months; on new land those are the hungry, and farm families are not. (c) Rent of a family's ground follows one figure for the whole town (`leaves_m2`) and not the goodness of its tracts. (d) What families burn is still bought: they should cut their own firewood on common and waste. (e) They own no teams, so nobody has a cow and an ox of his own to sell in a bad year. (f) Councils tax the great farm by what its ground should leave; with little coin about, that is more than it takes in (seen in 1751: £300 to £700 a month from a purse that took £300). (g) With the new share of people on the land there are 1 to 2.5 hectares of fields to a head of them, and in February 1750 still 35 to 60 in a hundred of their hours are idle. (h) When a town's farms hire nobody for some weeks, the idle go on asking most of the wage they remember: they come down over `HOLDS_WEEKS` (20) and stop at a fifth of it, while an hour more on their own ground brings a twentieth. In a town of the small region farm hands offered 200,000 to 300,000 hours a month from December 1750 to May 1751 and next to none were sold, beside unthreshed ricks. Since families bring in all of their own harvest it is seen less, but another town had such a year in 1751. What somebody holds out for should be worth no more than the chance of getting it. (i) New land opens with a great farm on more than half of the fields, by the reckoning of an old country, though nobody there has yet had time to be anybody's hand. (j) A family that sails pays no fare.

What each mender said of their own work, before anything had been run. Check in the code first.

**facts and matter**
* **Goods weigh too little against wages**, as `comparison/reading/ways.md` says too. By `iso-run matter --real` things come to 0.28 of what they sold for, in the middle of sixteen, when the price is turned into hours by a labourer's wage: corn and coal of 1750, tunnels and a lock 0.28 to 0.47, bricks 0.57, but bar iron 0.19, steel rails of 1902 0.13, a tramway 0.12, meat 0.10 and light in 1800 0.03. A sum in hours leaves out the road between one works and the next, stocks that lie about, merchants, taxes and tithe, and the land that lies fallow beside the corn. The region adds all of these by itself when it runs; nobody has yet looked at how much of the gap is left then.
* Tallow and hides are reckoned at a quarter of what the meat beside them costs by the tonne (`matter::closing::BESIDE`), one number for straw, hides, manure and slag, while its own source line says that tallow and hides stood above beef. With meat too cheap besides, a candle of 1800 costs a thirtieth of what it did. The young of whatever is kept for milk are shared out by the same quarter: a goat of 1750 comes to two hours and a buffalo to 76, beside an ox at 901.
* `charcoal.kiln`, the brick beehive, needs 14 hours a tonne from memory and no idea, beside 77 that were read for the clamp. So nobody of 1750 would build a clamp. It was common only in the nineteenth century.
* A digging recipe is written out for classes of richness, and one class holds all that lies within two and a half times of its leanest (`spine/lodes.rs`, `classes`). A small step in the richness that is ordinary can move it into another class: nickel ore went from 5.5 to 4.0 in 100 as read, and its cost from 129 to 638 hours of 1750, since the poor and the ordinary stand in one class now and are reckoned at their middle.
* Only coke wants a stove (`needs_at_home`), and coal and wood burn in an open fire for ever. By the share that was read an open fire keeps an eighth, so a tonne of coke warms a room nearly four times as well as one of coal once there are stoves. A stove that burns coal or wood is missing, and so is Rumford's narrow fireplace of 1796.
* A hearth in the yard takes as many hours for a tonne of tools as a smithy does now (1,516, counted in a shop that laid steel into its axes), and asks for no steel and no building. So no smithy that makes tools stands on the first day, where five did in the usual small region. Either the hearth is slower or what it makes is worth less, and nobody has read which.
* The lining of a railway tunnel is asked to carry 60 t on each metre (`arch_tunnel_rail`, from memory), which brick in lime cannot do at all; the tunnels of 1840 were lined with it.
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

* **Ways that get built (24 December 2026).** In a run left alone nothing beyond stone on short stretches is laid before the
  country is richer; each kind was watched in a country that is given what it lacks (`iso-run ways --trial KIND`). There
  companies or councils laid every kind but the motorway, which nobody there has the traffic for.
  A pipeline takes about half a year from the first spade, a canal or a railway one to three.
* **A canal once stood still for good** (planet 7, `--trial canal`, an earlier build): 63 of 100 done, "no lime to be had" for
  three years, though lime was sold and the company had coin. Four other runs of the same trial finished in one to two years
  and it could not be made to happen again under watch. Lime spoils in the yard and is bought anew each week, and clay at
  twice its remembered price is refused for some two months before it is paid (`project::go_on`, `waited`): begin there.
* Stone comes in short stretches that touch nothing: a stretch ends where a village takes half of the load off (`stretch::along`).
* A railway between towns has a station at both ends. Roads to a works are laid; a branch of rails into its yard is planned
  (`promote::pits`) and none was seen laid.
* A power line whose town wanted no more current, and toll roads that nobody used, were given up after five lean years. A
  canal or a railway was not watched so long.
* Who plans a line counts all that passes on the quietest stretch of the present way, but for carts to market (`Link::near`).
  What turns off to a third town on the way is still counted as going all the way.
* While a line waits for its last stage its coin lies idle, and one that is refused its first place starts with what was
  gathered for the first bill: such lines take two years where one would do.
* A road that sets out along a street may go some metres up it and back again (`bends::round`): both old ways are followed.
* A toll is not told from a turnpike's length: whoever goes round a gate by a lane is not modelled.
* Who goes on foot from town to town (`trade`, ON_FOOT_KM, 60 km a head a year) is a guess, and the same for poor and rich.
* A wire's worth is what those offer who went without (`turned_away`). Where a town has never asked, promoters suppose
  half as much again as it costs elsewhere.
* A way drawn by hand that nobody knows yet is priced by its hours, as if everybody knew it. Goods that are bought today keep
  their price of today.
* least_own guesses at the bank from outside: the usual patience, the pencil's weeks, the life of the first metre-build. A bank much less patient than usual still lends less than the owners count on. The margins (DEARER, and OWNERS_PUT above the least) cover a line that such a bank finds worth about 0.15 of its bill less.
* A line under way that runs short soon after its owners were last asked waits until ASKS_AGAIN (1 year) is over, unless what is wanting is a crumb (DEARER of its bill): that is asked for at once.
* Lines that only just pay now need 0.55 to 0.65 of their cost from owners, so in poor regions fewer of them will be founded. That follows from what banks lend and is not a fault of the sum, but it will show in the histories.
* On a bettered track the few metres in front of a works' gate are left out of the road's ground as well, since they lie within the margin of its yard.

**world, record and game**
* Where a coin history has the town but no figure for some month, that month's shade is made of the histories that have one, as before.
* A town founded after the parting on another spot, or a works, way or group begun on another day, has another key and so counts as another thing. Such figures get no shade, even where a person would call them the same.

**ui, views, screens and app**
* A machine nobody knows is shown at its full rate and one just learnt at its practised rate, so the figure jumps up on the day the idea arrives. In the list and in `nearest_machine` an unknown machine can therefore stand before a known one. The tooltip gives the reason.
* The outline has the panels' orange (201, 96, 42), while draw marks pieces in a lighter orange of its own (0.93, 0.50, 0.16). A chosen street or site can show both at once.

**pipes, water and floods** (23 and 24 December 2026)
* In a hundred years of the small region of planet 7, with people living on it, nothing was laid in a
  street: no gasworks was founded, and no council had the coin for a water works. Relief and wages
  take all that the rate brings. (An earlier run of 105 years said nothing at all about it: the country
  had starved, and one person was left by 1765.) Where five gasworks were put down by hand in 1750, the
  firms of three laid mains of their own by 1753, 2.3 km in 17 streets of Greyclearing, and about a
  quarter of the homes before them were joined twelve years later. In a second such run no firm did.
* A works, a shop or a farm buys gas and current wherever its town has any, whatever lies in its street.
  Only homes are held to the net.
* What a flood does to the fields is reckoned from the mean slope of a tract, and the picture and the
  houses go by the ground itself, so the hectares told are not quite those one sees under water.
* A river is judged by the share of its water that falls inside the region; what comes from outside
  never floods.
* The main from a lake in the hills to the water works of its town is on nobody's bill, and the lake makes
  no difference: a water works on a river too small for it lifts all it wants in August as well.
* Farmers begin dams for their fields (two on planet 1 in 1757, one on planet 3 in 1758) and give them up
  within weeks as too dear, before anything is bought. The bill follows the price of clay and stone, and
  that moves by a factor of three to fifty between the plan and the first look at the market: 4,800
  pounds and then 249,000, 54,000 and then 133,000. In eight years such dams were reckoned at anything
  from 2,000 pounds to 1.3 million. The same prices decide on every river wall. No lake stands for fields.
* No power dam has been seen to be built by a company. The rules for it have run only by hand.
* Trams are laid by hand in the smoke test, and carry people. No council has laid one yet: the towns of
  1750 are too small, and hardly anybody lives more than half a mile from the market. Buses have no lines
  of their own; they count where a road leaves the town. A tram whose town has no current goes on running.
* A flood drowns what lies behind a wall that closes round a village on flat land only up to the wall in
  the picture; beyond the houses it stays dry there too. The turning ends of a wall go over side streams.
* What a flooded hectare was worth is read from what its farmer last reckoned to sell from it. Where a
  price has run away floods look dearer than they are, and walls along the fields go up for it.

**what only works together, and what councils and laws do** (23 December 2026)
* A founder thinks of two halves and never of three. A wireless wants a set, a broadcast and
  current, so it waits until a station stands. Nobody has watched that chain to its end.
* A station and an exchange were founded for homes in trials where every founder looks at something
  new (`works::given::CURIOUS=1`; it is one in four otherwise). Neither was built within the year. The
  founders had put 387 and 280 pounds into the building; the station's builders then asked for loans of
  5,000 to 27,000 pounds, the exchange's for 11,000 to 46,000. A bank lent on the exchange every week
  and took nearly all of it back the next morning, when it had read the plan (`banks/papers.rs`): the
  plan keeps what it was to earn on the day it was made, while its bill follows the prices.
* What a founder reckons with is what homes would give *today*. In a town that has just had coin
  given to it by an edit prices run away within weeks, and a plan that paid in February pays no
  more in April. Trials with edits should give little coin and look early.
* What a founder of a gasworks or a power station expects of homes is what they would give for gas or
  current. That they also pay for being joined, and that the mains are his to lay, he learns only when
  the works stands (`works/demand.rs`, `building/nets.rs`).
* A plant of sun or wind sells by the week and needs its battery or its oil engine from the first
  kilowatt hour. A little of it in a large net would need neither. The market has no hours of the day.
* An evening that a park, a church or a library gives shows in how far people have what they want
  (`people.want.met`), and nobody buys less of other pleasure for it. A labourer of 1750 plans a
  fifth of an evening a year and the church gives him ten, so to count them as the same thing would
  end what is sold for pleasure. The want has to say first what of it is bought.
* A telephone exchange takes current, a kilowatt hour a month for each line, and makes nothing where
  none is sold. A founder builds a generator with it; one that the player sets down by hand does
  not have it and stands idle, whatever coin it has. The first ones ran on jars of zinc.
* A works that is set down by hand within a week of the town hearing of the idea gets one pound: what
  its parts cost is not worked out until the town's costs are (`works/edit.rs`, `stand_up`).
* The one station of the trials that could be traced from its founder to its last day, a picture
  house's own, made current on 7 September 1750 and failed on 21 October owing 1,708 pounds.
* `the_crafts` stops the mills where the same good is also made by hand. A lorry without a driver in
  an open pit, and a tractor without one, are helpers of miners and farmhands, and the law on
  driving does not reach them.
* What is stolen goes from merchants only. Works, homes and barns lose nothing.
* `law_accounts` is asked for by firms with ground of their own, a few hours a week in a town, and
  in fifteen months of the small region not one hour was sold: chambers are kept by a `manager`, and
  in 1750 there is none for hire anywhere. For the same reason **the old country's court never
  sits** (`state` asks for six hours a day of a `manager` in vain), so trust in it runs out within
  some years and lenders count on a quarter less of every pledge. Whoever gives the first people
  their trades has to give a few of them this one. Whoever writes the sale of land should have the
  notary paid there as well, and the court should buy its advocates.
* Nobody raises `great_bridge_metre` and `rail_bridge_metre` (`facts/ways.toml` names one bridge for
  each kind of way; `building` should choose by the span), `well_shaft` (a village, or a council before
  it has a waterworks)
  and `car_park` (a council, once there are cars).
* A court makes pledges surer (banks, road companies) and nothing else: no sale, lease or order asks
  whether there is one.
* NO_COURT, STOLEN, WATCH_KEEPS, LAMPS_KEEP, STALLS_SAVE, NO_DESK and the evenings of park, church and
  library are guesses or from memory.

## What a second pair of eyes saw in the first towns at true size (23 December 2026)

True size stays: up to some 5 km it wins clearly. From 20 km outward towns lose against trees and
farms, which are enlarged there and they are not. He would lay a warm grey patch under each town, let
it and its roofs grow to about twice their width at 60 km, and hold trees and farms back round it.

* **spoils it:** A jagged white line of surf runs through open water in front of the market place, far from any beach. Beside it the pale sea meets the blue river along a hard straight edge with a corner in it. It looks like a broken surface, and it lies in the middle of the picture. *Not checked in the code. It looks as if the surf still follows the coast as it was before the river mouth was cut, and as if the river's water is a separate flat piece laid over the sea with no blending at its end.*
* **spoils it:** The city does not read as a city from afar but as red confetti on a lawn. Single houses stand evenly apart on green, with no solid middle, hardly a street to be seen and no towers standing out. The town of 11,000 beside it looks denser and more like a town. *The latest rule, that from afar each house keeps as much more ground as its plot has, thins the houses out evenly. The ground between them is drawn as grass and not as street and yard. I would merge houses into blocks from afar, tint the ground under a town as paved, and keep the middle closed.*
* **spoils it:** The middle of a city of 300,000 in 2040 is a village of 1750 made larger: half-timbered houses of four storeys, tiled gables and chimney pots, with some seven plain slabs dropped among them. There is next to nothing from between 1900 and 2040: no department stores, offices, flats in rows, glass or green roofs. The earlier town-2000.jpg says its year at a glance and this does not. *In part the trial itself, which lays a whole town at once. Still, the share of old houses in the middle is far too high for the worth of that ground, and there are too few kinds of building after 1900. The design wants year, technology and land value to choose.*
* **seen at once:** Public buildings come in identical pairs and rows. There are at least four pairs of the same small town hall with a bell turret, three pairs of the same red market hall on posts, and rows of the same little bank with columns, all within 300 m of the square. The square in eyes2\t2040\street.png shows the same. *One building is placed for each so many people instead of one larger one, and all are put as near to the middle as possible. A city should have one great town hall, and the rest should be spread over its quarters.*
* **seen at once:** The railway comes apart. At bends the bed is made of straight pieces that meet in a sharp corner with an open wedge. At the station a green gap lies across it beside the crossing. At the river it stops short, and a narrower bridge begins at another angle. Trains run over these gaps. *Straight strips are laid end to end without a rounded joint, and crossing, bridge and line each work out their own width and direction. The trains in town-1900.jpg ran on real curves with banks.*
* **seen at once:** A long red-roofed building stands in the river, and several houses beside it hang over the bank. *Houses and halls are enlarged from afar after their ground was tested at true size. The larger outline needs its own test against water, roads and railways, or it should be pushed inland.*
* **seen at once:** The quay is too small for its ships. The large ship's bow almost touches the boat beside it, its sails hang over the quay, a crane and nearly the wall of the works, and the crane stands behind the sails. The market place slopes into the sea with no wall, and its road runs into the water. Houses stand on bare sand. *Berths are spaced by a fixed step and not by the length of the ship, and a ship at the quay keeps its sails set. The quay wall is built only at the berths. Furled sails, a berth as long as its ship, and a wall along the whole town front would cure it.*
* **seen at once:** Smoke looks like grey boulders hanging in the air. There are few balls, hard-edged and opaque, far apart, some at the height of the roofs and as large as a dormer. In the harbour they seem to lie on a thatched roof. *There are too few puffs for the length of the plume, they are opaque, and they are not larger and paler with distance. They drift almost level from short chimneys. The plume in trains.jpg, close together and half clear, is the one to copy.*
* **seen at once:** Every mill has a windowless red block as high as itself or higher, like a brick with no use. On the small works at the left it is as large as the mill. The slabs of 2040 also have whole end walls without a window. *The stair or hoist tower is a plain box of fixed width that does not shrink with the works. It wants a door, small windows, a cornice and perhaps a tank. The design says that no long wall is left bare.*
* **seen at once:** At 60 km the town is lost. It is about 20 points wide in a picture of 1,600, tree crowns are as large as several of its houses, and red farm specks and red-brown fields are scattered all round in the same colour. The name covers the ground just above it. Neither church nor chimney can be seen. *Trees and farms are enlarged with distance but the town's marks are not, and nothing is kept back for the town alone in colour. See what I say on the scale.*
* **seen at once:** The parks are pale, empty, straight-edged squares with one dark dot in the middle, all alike. They look like missing tiles. *Park trees are dropped at this distance while the lawn and bandstand stay. The trees should be the last thing to go: a dark green clump is what a park looks like from above.*
* **seen at once:** Half the land round the town is one endless orchard, with the same small tree at the same spacing up to the horizon. It draws the eye away from the town and reads as a printed pattern. A town of this size could not eat or sell so much fruit. *Either the economy really plants this much, which is worth checking in the figures, or one orchard is drawn for a whole tract. The spacing and tree are the same in every one. 'No pattern that repeats' is a rule of the design.*
* **seen at once:** In a town of 2,000, houses of four storeys stand at the rim beside open pasture, next to cottages half as high. The market hall is squeezed behind houses that stand on the corner of the market place, and stalls crowd against it. *The number of storeys varies by chance more than by the worth of the ground. The market place seems too small for hall and stalls, and houses are let onto its corner.*
* **seen at once:** The city stops dead at a river or a railway. Closed rows stand on one side and bare fields on the other for kilometres, without one house at the bridge. *Water and railways bound the town's ground outright. A city of 300,000 would have crossed both long ago. Some houses on the far side by each bridge and crossing would be enough.*
* **seen at once:** Dull, dark green, sharp-edged areas lie between bright gardens inside the town and in a large bare block beside the railway. They look like a shadow without a cause, or like a hole in the ground cover. *Probably the wet or wild ground of the river mouth showing through where no plot was laid. In town it should become green or yard, and outside it needs reeds or a softer edge.*
* **small:** Many side streets end in a round grey stub in the grass, leading to nothing. *The street is laid to its full length with a round cap even where no house was built along the last part. Cut it at the last door or join it to the next lane.*
* **small:** Goods trains look like ladders lying on the track, because empty wagons show only dark frames. Streets hardly differ from yards under the snow, a few roofs are pink, and the blue vats and the fir are free of snow. *The wagons are open and unloaded, with a floor in the colour of snow. Snow covers steep roofs by halves, which mixes red and white to pink. Trodden streets should be darker, with wheel tracks.*
* **small:** Single tall plank houses in bright yellow, red or teal with a grey metal-like roof stand among brick and plaster and look as if they came from another country. In 1753 two brown shells without roofs also stand among the houses, with no scaffolding to say whether they rise or fall. *The wall and roof are chosen house by house from what is at hand and not by what the town mostly builds with. The shells are either ruins or unfinished houses, and the picture should say which.*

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
* **What falls off beside something** begins cheaper than its users would pay (straw 0.6 hours a
  tonne, bark 0.1), because the cost of a run is shared by worth and the main thing is worth more
  than it costs. Scrap begins at the walk with the barrow, and no dearer than a quarter of what
  iron costs (31 hours a tonne in 1750).

## Wishes for the picture

* The relief hardly shows: the globe is coloured by climate with a faint shade, and trees hide the
  tablelands from afar. A stronger shade of the hills in scene and draw would show what planet now
  makes.
* The crowd in the sounds comes from people() in sound/src/made/towns.rs, one number for a town.
  Nobody has listened yet.
* Solar panels stand square to the street of their field and not to the sun. `Making::vessels` in
  scene would have to turn what is a `PanelRow` to the south, or to the north in the other half.
* A mill made into flats is drawn (`Style::MillFlats`), and nobody makes one yet: that waits for the
  rule by which works become homes.
* A country mill has 310 m2 of ground (`facts/goods/food.toml`), and everything stands on its ground two
  and a half times larger than life. So it is drawn as a tower three metres wide. The mill would have to
  reach over its edge where the field beside it is free, or be given the bank and the pond it has in life.
* A wind farm shows as many turbines as can turn inside its yard, mostly one. In life they stand in the
  fields of others, and `begin` in building asks for no such ground.
* Each small picture is painted when a page first shows it, some three thousandths of a second each.
  A page of forty new ones stumbles for a tenth of a second. If that is felt, paint them on another
  thread and let `ui` show the quiet square until they come.
* Seven settings of a planet have no row of small planets yet: ages, stiff crust, sky squeeze, river
  load, wandering rivers, cold spells, oil. From afar they show too little; a cut or a valley would do.
* A town laid out for 2020 (`view --town`) still has its workhouses, and `view --cut` means two
  things: how much of the region is lived, and that the land is cut open.

## What the player has now, and where it is thin (23 December 2026)

* A ready planet is carried as a number and settings, and made when it is first wanted: a minute or
  two on many cores, perhaps five on a small computer. A coarser net gives another planet, so it
  cannot be shown early. A packed copy can bring them made, at 260 MB each.
* **A first game does not start in seconds, as page 18 wants.** A whole region (240 by 336 km, twenty
  years lived before the first day) stood at 40 in 100 after ten minutes with 16 threads, while four
  others were building on the same computer. The loading page says what one waits for and how one gets
  about. What would help most: a packed copy brings each ready planet with a region already begun, kept
  as a game of 1 January 1750.
* **The usual start leaves nobody alive on the first ready planet.** Averil with twenty years lived
  before the first day has 0 people on 1 January 1750 in the whole region it offers (the program of
  23 December, eight threads, 15 minutes) and nobody in 120 by 160 km of its middle either, with all
  that had been merged by one o'clock on the 24th. With one or two years before the first day 74,000 to 198,000 are there, and three
  in four of them are dead within a year or two. Until families have ground of their own and the first
  day has one plan, a newcomer finds an empty country.
* On the same region with the program of main before the sourced numbers the world stopped on 30
  September 1743: a bank reckoned with something that is no number. Another run of luck lived on. Not
  looked into: `iso-run run --number 21 --days 1`.
* A world gets no quicker beyond eight threads (15 seconds for a year of 120 by 160 km on 8, 16 on 47),
  and takes up to four times as long on 47 when others are at work on the computer. The game still
  takes all but one (`game/src/inside.rs`).
* What happens hangs on what towns are called: `people`, `banks`, `trade` and `fields` draw their luck
  by a key made of a town's name (`key_of(&first.name)`). Another word in the list of names is another
  history. A key made of the place would not be.
* `World::keep_year` is known by the number `FORM`, which somebody has to raise. Where that is
  forgotten a game says "Whole" on the page of kept games and is lived again when it is opened.
* Countries on the map are kinds of ground (moor, woods, vale). Woods are guessed from rain and soil and
  not from the trees that `fields` puts there, so a wood can have a name and few trees.
* Hills, bays and rivers cannot be renamed by the player yet. Only the first page of a game's own words is
  in the language of the reader: names are English in every language.
* The script for macOS and the workflow have never been run. That for Linux was run on Windows with a program
  that was built already, and packed as it should.
* Deaths beyond the usual are told against 35 in a thousand a year at most (`marks.rs`), by memory of
  Wrigley and Schofield.
