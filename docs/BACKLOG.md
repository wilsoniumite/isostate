# Backlog

The large pieces are on [the road](ROADMAP.md). This page holds what is being done now, what comes next, and the small pieces. It stays under two screens: when a line comes in, one goes out.

The help card in the game (H, Backlog) reads three parts of this page, so their headings keep their names: In flight, The order of work, Waiting on Stella.

## In flight

| Piece | Line | Branch | State |
|---|---|---|---|
| No switch born off | World | `switches` | parked: the ring of ideas is on main; without the calendar a settled island never finds the motor, because it shrinks after 1950 (Mend first). Sums of output scaled per head were tried and made both starts worse: larger peoples find more, not fewer |
| Why the living grows too fast; meat's price | World | `growth` | being built: the living a head runs to 16 by 1900 against Britain's 11, so schooling runs ahead and births fall; meat sells 13 to 20 times its cost |
| The map's small faults | Viewer | `map-small` | being built: fences twice, shallow water, fields in marsh, roads over rivers, canals in every view |
| Plans read the price's path | Economy | `plans-path` | built, for the gate: the year's room gone, every makeable good reckoned, a plan reads the market faded to the reckoned price at the region's measured speed. Growth reckons 8% to 18% from the 1830s; new works still 190% to 450% (thin plant bills, W3). `expect_rate` waits for the land's season (reckoning.md, piece 2) |
| The rate, R1 | Economy | `rate-season` | parked: built, but the rate sits at the floor (1.75%) in every town, and taken from the plans' own returns (100% to 9,000%) it drowned the merchants. Comes back with R2 once plans read the reckoning (`rate-season-state.md`) |
| Crops from the climate; land by its rent | World | `crops-climate` | parked: waits for the land's season; its A at the rows' own hands a square came to main with the farm ([goods.md](designs/goods.md), "Crops, parked") |
| Who knows how | World | `who-knows-how` | parked: who earns has landed; comes back by order of work 3 ([goods.md](designs/goods.md), "Who knows how, parked") |
| Prices that ration | Economy | `prices-ration` | parked: waits for the land's season and the reckoning ([market.md](designs/market.md), "What it needs first") |

## The order of work

The next pieces, in the order they should start. Four builders at most, one for each line of the road.

### 1. The farm and the opening

The farm's two faults are mended on main (the devlog, 19 December): A at the row's own hands a square, and 1750's hours a tonne. The wage in grain is in history's band now. The floors were priced against Allen's bare-bones basket on `floors` (the devlog, 19 December): they are not cheap for a head, so they stay, and the living is now read Allen's way beside the per-head reading. What keeps a labourer's 1750 below history is dear meat and milk (Mend first), traced on `growth` to tools and the opening's empty plant loop. The living's growth is in history's band at England's density by 1900 since the same piece (husbandry's lift gone, farm machinery's read). Then opening.md piece 2, 1750 peopled as the land feeds.

### 2. Plans read the reckoning, then the rate (R1 with R2), then the land's season

R1 alone was built and parked on `rate-season` (19 December): with nothing to say what a loan is worth the rate stands at the floor, and the plans that could say it reckon 100% to 9,000%. So first the plans read the reckoned price (reckoning.md piece 2: the plans' path, on `plans-path`, built; a works' growth now reckons 8% to 18%, a new works' plan still 190% to 450%, so the plans' margin is not yet a rate either); then R1 comes back with R2, saving with a reason, as one piece, as rate.md's warning foresaw; then market.md piece 5, the harvest at harvest. Then prices that ration comes back from its branch.

### 3. Who knows how comes back

When who earns lands: merge it into `who-knows-how`, re-export, replay the report and `fit-ideas --rounds 2`. Map views are all on main; what is left of them is in [map-views.md](designs/map-views.md).

## Small pieces

Taken up when somebody is in the same files, or between large pieces. A fault is filed here only with its cause or the line of code.

**Mend first**
- Meat and milk sell at about 10 to 16 and 3 to 4 loads of grain a load from 1750 to 1800, 7 to 14 times their cost, because their works are always building and their plant holds tools, which sell at about twenty times their cost to 1800. Three causes of the empty plant loop are mended (the plant loop, 19 December; DEVLOG.md): the opening's trades follow the content's recipes, a works short of an input keeps asking, and no ceiling stands under a good's reckoned cost. What is left: 80 to 92 per cent of the tools owed on plant orders are owed by matter's two machining rows, whose placeholder bill gives "its hands' tools, a month of their wages" (2,461 tools a unit of medium machining's capacity, 465,000 owed in 1800 on planet 1 settled, against smithies making a few hundred a month); a bill for those rows from a source, or a reading of what a turner's kit was worth, is matter's piece. The opening stocks are a month of sales measured on a game whose loop was empty: wrought iron 0.0002 loads a head against England's 0.029 a month of use (King 2003; `data/choices.toml`, [opening]); measuring them again with `opening_sales` moves every good. The year's room went with the plans' path (19 December). Not traced: wrought iron is dearer over its cost in 1850 than on main (5.1 against 4.2, before canals that climb were merged), and planet 3's settled real wage in 1900 is 1.71 and 1.70 a nudge apart against main's 2.67 and 3.34 (prices together, 19 December).
- The year's end's courses can take 26 s of processor in one year: planet 1's settled 1860 on `plans-path`, with more roads worn at once in a richer history (`turn_times`, "end: courses"). The search of the roads worn in a year has no bound on how many it takes; spreading them over years, or bounding them, is the courses' piece.
- A new works' plan reckons 190% to 450% at the median with plans on the path: a unit's plant is 0.15 of a year's sales at the reckoned price (history's capital stood at a year or more of output), and a firm's stocks and credit, half its capital in the 1850s (Hudson, as Allen 2009 gives it), are in no plan. W3 and the works' own stocks.
- With the year's room gone a landing grows the trades it has before it founds new ones: its first iron ore comes 14 to 22 years later on planets 2 and 3, none by 1800 on planet 7's. A works' growth is reviewed before the town's entry and draws the owners' pool first; entry first was tried and did not help planet 7. Not traced further.
- One budget: only food and drink have ends, so a richer household spends on warmth, clothes and room without end; the old richer set sent that money to comfort. Ends for warmth, clothes and room need matter's measures of them mapped first (the game's unit of warmth and of shelter against heat a year and floor a head), and then a source that calls a level an end. Allen's baskets give floors and a respectable level, not ends.
- A settled island still shrinks after 1950, by a third to a half by 2050 (planets 1 to 3; at England's density planet 1 from 4.9 million to 2.3 million), so it never makes the million loads of electricity oil from coal waits on (planet 1 makes 739,000 by 2050) and finds no motor once the calendar is off (`switches-state.md`). The shrink piece (19 December) traced it: schooling and the ramp are near England's own; life is not. Medicine now waits on the ideas it waited on in history (the medicine piece, 19 December): every island finds the germ theory, 1832 to 1881; but antibiotics and modern medicine wait on the central station, which waits on 630 loads of electrical goods, a total in the thirty goods' units that two of six settled histories met, so most settled islands live about 59 years to 2050. Lay the central station on its causes (the dynamo, the lamp, the engine), and the alkali works on its own (sulphuric acid, salt): planet 1's settled start never finds the alkali works, on 470,000 loads of chemicals, so its soda costs 25 times as much in 1925 as in 1850 and it makes no glass after 1915 (people.md). Schooled births now count the children who live (`births::low`), which keeps 0.82 of replacement from about 1950, where England grew on until 1975 through the baby boom; the boom needs a living that grows, and the island's stalls after 1930. The settled island takes no incomers.
- `tasks::tests::a_bid_can_hire_the_towns_hands_once_and_pays_for_the_machine_too` fails on `who-knows-how` from its first round, likely through what is known at the start. Not traced; it comes back with the branch.
- Memory over ten rounds of menu and game was measured only in script runs without a window; a windowed run is not measured (`tests/one_window.rs`).
- The colony's slowest year is 2.9 s, just under the 3 s aim, and the landfalls of planets 3 and 7 move more under counting than under a nudge of one part in a million million; the six islands' mean holds (`tests/works_counted.rs`). Counting per town and step would be faster and lose where shops stand.
- A colony saved in 1900 is 129 MB, where it should be under 100: the books are 46 MB and the record 25 (saves.md, "Built"). Years kept as their change from the year before would do it.
- Works' purses still go below nothing in nearly every month, by up to 2% of the island's money: a works buys its inputs and pays its hands at prices that do not ration, and borrows only against its plant (`econ.rs`, `money::pay`). Goes with market, piece 3, prices that ration.
- A shortage at the ceiling rations nothing, and a works short of an input keeps its ask where the shortage left it. On planet 1's landing stone stood at its ceiling in Ulmouth, Oakwick and Coldstrand from 1879 to 1895, the ceiling 7 to 13 per cent over the reckoned cost; the works that use stone asked three to four times what the quarries made (Ulmouth 363,000 a month against 98,000), grossed up by their own fill (works.md, M), the day's trade took every load, and plant got none; stone carted between towns costs thirty times its price at the quarry, so none came in (the ways-lock piece, 19 December; DEVLOG.md). Lines now buy along the way and no longer lock on it, but a works' plant still waits there. Prices that ration (designs/market.md) is the cure; until then, ask whether M's grossed-up ask should fall back when the fill does not rise.
- Canals now get their materials and are built: canal km by 1900 rose by a half to ten times on planets 1 to 3 (the ways-lock piece). Read the network beside history before the next canal piece.
- A line's stone from its own cuttings: the course knows the earth it moves but not the rock, and the economy reads no course. Matter's card of structures, which is to charge a line by its course, is where it belongs.
- Plant a works orders is delivered after the month's other buyers have been served, and at the pace's share, so while bricks or tools are short its plant wears out faster than it arrives and the colony's wage halves in its first twenty years (`econ.rs`, `capacity_orders`; [goods-choices.md](designs/goods-choices.md), the wage).
- A lender counts a merchants' stock up to 8 months of its sales, a number picked by hand at the glut brake's (`money.rs`, `SELLABLE_MONTHS`). What a stock will fetch should say it.
- Quitting while a planet is made leaves its lock, and the next start waits up to ten minutes (`globeland/planet.rs`, `Turn`). The mend is written and tested (window-small, reverted in its own commit: the system's lock on the file, `File::try_lock`, which goes with the program), but `planet.rs`'s code is the key of every kept planet (`maker.rs`), so it makes every planet again. Take it with the next change that does.
- `globeland::made_anew` is no longer used since one window.
- Gas, electricity, building work and care never leave their town (`traded = false` in `data/content.toml`).
- A survey proves a deposit only down to 150 m, and pits reach 300 m, so what lies between is never found, nor a well's oil or gas (`market_news.rs`).
- Planet 2's colony, with its ores from the planet, is hungry 82 months to 1900 where main's was 18, its real wage is 0.48 against 0.93, and it lays no rail. Its region holds no copper, and it first digs iron ore in 1788 while it finds tin, tungsten and antimony in the 1750s: a survey's hit now counts any of the region's grounds, so its towns test the rock that yields many ores and not the iron they want (`market_news.rs`, `survey`). Not proved: a survey that counts its finds ore by ore would show it.
- A cheap, heavy ore other than salt is worked only in a town: its works stands there, the ore is carted to it, and its price may rise to 40 times its pit's cost and no further, which cannot carry the carting (`mines.rs`, the prospect's `npr`; `longrun::ceiling`). So nitrate, bauxite and gypsum are never dug on planet 7. The saltern stands on its ground by its card; the rule, that a works on a cheap, heavy ore stands at the pit as salt was boiled at the spring and iron smelted by its mine, goes with where works stand (works.md).
- Quicklime is roasted from gypsum, because matter found that its cheapest way (`make_cp_oxide_ca`); lime was burnt from limestone, which the region has.
- One card stands in for every deposit type of a ground: the copper ore is native copper's in basalt wherever the ground is porphyry or sediment (`data/deposits.toml`, `ground`).
- Every method with "mill" in its name is sent to the water, a millwright too (`squares.rs`, `works_want`). Matter knows which methods turn a water wheel, and can write it on their cards. Goes with honest goods.

- Managed woods are found in 1770, because the idea waits for 40 million loads of timber ever cut, whatever the size of the woods (`managed_woodland` in `data/content.toml`). Goes with who knows how.

**Next**
- Trade with a world outside the region: parked past 1.0. The region is an isolated state; an outside price would be a number nobody made.

**On the map**
- On a planet's land the drawn shore strays 0.022 of a square from its smooth line (the test allows 0.002), and 95 of 36,830 dry points are cut too deep. Three viewer tests are ignored for this and for a straight way of the tests' land drawn over water the table does not hold (a run that keeps no courses), each with its reason (`newland/shore.rs`, `one_ground_tests.rs`, `on_islands.rs`).
- A town is drawn as dark squares of roofs, one for each 2 km square it fills.
- Woods are a few kilometres across at most.
- In a town's cell built up whole a canal's point lies in a street, off the blocks but among them (`canals::canal_point`). The viewer draws it where the core puts it; the core would put it at the built ground's edge, a basin by the town's last street, and bill a cut through the town as the houses it takes.
- A railway is bent round a churchyard by at most 160 m and not near its ends; past that it still runs through the churchyard, counted in ISOSTATE_TIMING (`rails::round_yards`).
- A university stands in the square the core gives it, the nearest not yet built on (`university::site`), and the viewer puts it on that square's side nearest the town; that can still be a field or a river from the town's last street. A quad's hall shows slivers of the range's windows at its ends.
- Canals still climb some 3 to 6 locks a km by 1900 on planets 1–3 and 7, where England's network has about half a lock a km ([canals.md](rules/canals.md), "What is wrong with it"). Their links climb: nine tenths of the water's rise and fall is net from point to point, on hilly ground. Not counted: the boats' time in the locks beyond the half a lock a km that history's 2d a ton-mile already holds, and the summit's water. Tried and left out: the whole of a lock's time, ten minutes or half a mile of level water, on the boats' way cut planet 7's canals from 1,585 to 563 km by 1850 and its locks a km only from 3.1 to 2.4.
- An aqueduct is drawn where a canal crosses a river, but the core bills only its banks, as earth, and not its arch; no river is too wide for one (`network::canal_aqueduct`).

**In the box**
- The licences of every crate the download carries.
- A graphics card that drops out should not cost the session.
- The Mac and Linux builds, played once at a real desk.

## Waiting on Stella

- **Lexi's looks:** which of the tries on `contrib/lexperimental` to take (stands of trees, fewer animals, flowers in beds), on pictures.
- **Defender and the builds:** a Windows Defender exclusion for the build folders would speed every build. Only she can set it.

## Notes

A note typed in the game (N) or said in a talk goes here first, dated and word for word, and leaves when a piece has taken it in.

- **18 December, of two cuts another session proposed (the great families out of the core, and the switches born off):** "yeah, send those two to the managing session". For: order of work 2, and No switch born off in flight.
- **18 December, said in a talk, of the map:** "I think I'd like a richer map view, but it's up to you. I think I've realized the map view for me, the maps and the graphs and information like that is key to the sandbox really, and I think you could do things like layer map views on top of each other or really want to do more complex stuff. I mean, I remember that it was already quite complex, but I wanted even more when I was thinking about it, just so many different things." For: map views, order of work 4.
- **18 December, said in a talk, of regions missing an ore:** "So I was thinking about that ore thing that you mentioned, and that's one of those areas where we might have to force the richness of ores a bit higher, or even after the planet generation, force ores onto the region that you start on, just to make things more playable, because maybe IRL, you need the whole planet to be able to run the full economy front to back. But because you pick a small region, you could just get an economy that just doesn't quite work, just out of bad luck. [...] I think it's very good that you saw that, the reason it wasn't making the goods is because just the ores weren't there, and that's not a fault per se. [...] one option is just not solve it and warn the player basically that a region is missing an important ore, which is actually how Dwarf Fortress does it, and to be honest, I don't think it's too bad. [...] We could do some very rudimentary timed sim so that that ore is available for trade if you don't have it. [...] it would be kind of nice to be able to have a truly isolated state." For: the region's grounds at the pick (small pieces).
- **18 December, said in a talk, of the start:** "we should have um, 50% settled regions, especially if we're increasing the region size [...] Get a big set of cities that are already set up, and they can bounce some ideas, and they can represent England, and then the colony represents spreading, and then having both of them at the same time, like a start where it's 50% settled in the region and 50% new land, um, allows us to both test both cases at the same time, whilst also actually maybe giving a more realistic case for the colony. Because in real life, around 1750, there were no colonies that I guess were completely unsupported by outside world, right? [...] Up to you. I've no idea really." For: the opening ([opening.md](designs/opening.md)).
