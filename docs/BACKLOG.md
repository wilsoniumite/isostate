# Backlog

The large pieces are on [the road](ROADMAP.md). This page holds what is being done now, what comes next, and the small pieces. It stays under two screens: when a line comes in, one goes out.

The help card in the game (H, Backlog) reads three parts of this page, so their headings keep their names: In flight, The order of work, Waiting on Stella.

## In flight

| Piece | Line | Branch | State |
|---|---|---|---|
| Prices that ration | Economy | `prices-ration` | being built, [design](designs/market.md) |
| Map views, 4 to 6 | Window | `map-views-2` | built, to land, [design](designs/map-views.md) |

## The order of work

The next pieces, in the order they should start. Four builders at most, one for each line of the road.

### 1. Map views

[Design](designs/map-views.md): views as stacks of layers, a graph on the timeline, change since a year, the swipe; nine pieces. Stella's words of 18 December are under Notes. Pieces 1 to 3 are on main: the measures, the stacks, the graph on the timeline. Piece 4, Time, is built on `map-views-2`: change since a year held or 5, 10 or 30 years back, in per cent a year or in the unit, and a span played on paper. Piece 5, every number to the map, is built there too: a Map mark on the figures of a town's page, a square's and a good's card, people per km² and a good's output per km² and per head, and the record without its copy of each town's prices. Piece 6, trade and firms, is built there too: a good's trade as tapered arcs from the books' flows, which add up to each town's sent and received, and a Works row of works and pits as symbols. Pieces 7 to 9 are next. Left from 4 to 6: a works' symbol is not yet a mark a click opens, and the arcs of a far town run off the screen's edge with no sign of where they go. Left from 1 to 3: the graph draws the Contours measure on no scale of its own yet; Market areas, Town growth, Residents, Deposits and Traffic give it no line, having no figure at a town or a square (`graph::follows`); contours through figures that step at squares' edges run straight along them.

### 2. Prices that ration

[Design](designs/market.md), pieces 2 and 3. Works' purses still dip below nothing until it is built.

## Small pieces

Taken up when somebody is in the same files, or between large pieces. A fault is filed here only with its cause or the line of code.

**Mend first**
- While a planet is made, its own title card and the Loading card say nearly the same thing, one at the top left and one at the foot (`loading.rs`). One of them goes.
- Memory over ten rounds of menu and game was measured only in script runs without a window; a windowed run is not measured (`tests/one_window.rs`).
- The colony's slowest year is 2.9 s, just under the 3 s aim, and the landfalls of planets 3 and 7 move more under counting than under a nudge of one part in a million million; the six islands' mean holds (`tests/works_counted.rs`). Counting per town and step would be faster and lose where shops stand.
- A colony saved in 1900 opens in the window in about 30 seconds, where it should take five: the works of every cell are laid out on the map at once, on the window's thread (`scatter::place_new_firms`). Keep their ground in the save, or lay them out beside the window.
- A colony saved in 1900 is 129 MB, where it should be under 100: the books are 46 MB and the record 25 (saves.md, "Built"). Years kept as their change from the year before would do it.
- Works' purses still go below nothing in nearly every month, by up to 2% of the island's money: a works buys its inputs and pays its hands at prices that do not ration, and borrows only against its plant (`econ.rs`, `money::pay`). Goes with market, piece 3, prices that ration.
- Plant a works orders is delivered after the month's other buyers have been served, and at the pace's share, so while bricks or tools are short its plant wears out faster than it arrives and the colony's wage halves in its first twenty years (`econ.rs`, `capacity_orders`; [goods-choices.md](designs/goods-choices.md), the wage).
- A lender counts a merchants' stock up to 8 months of its sales, a number picked by hand at the glut brake's (`money.rs`, `SELLABLE_MONTHS`). What a stock will fetch should say it.
- Quitting while a planet is made leaves its lock, and the next start waits up to ten minutes (`globeland/planet.rs`).
- `globeland::made_anew` is no longer used since one window.
- Gas, electricity, building work and care never leave their town (`traded = false` in `data/content.toml`).
- What's new sits over the news cards at the top right.
- The planet view run by itself keeps its planets in another folder than the game (`isostate-planet`, `saves_folder`).
- A survey proves a deposit only down to 150 m, and pits reach 300 m, so what lies between is never found, nor a well's oil or gas (`market_news.rs`).
- Land rationed by its rent holds in 1750 and not after (DEVLOG, 18 December, "Land rationed by its rent, a first try"): 16 to 20 bushels an acre in 1750, but by 1900 the farms hold 13 to 23 squares at 235 to 370 bushels, and seeds 1 to 3 are hungry 432 to 662 months to 1900. Causes traced: a town plans its land from one month's asking (`land::asks`, `State::requests`), read at a dear price, so a short year plans less land and the price stays dear; and the labour market puts more hands on a square than its row's (`econ.rs`, `labor_adjust_ex`), so the land asked at the row's yield gives far more and is cut again. Tried and worse: sowing every field that pays at the year's prices as well (32,000 to 59,000 people by 1900). Wants: an ask that is the year's and not a month's, and land that answers the rent it earns. The branch's notes: `.claude/night/briefs/road/crops-climate-state.md`.
- With crops from the climate the colonies of planets 1 to 8 are hungry 1,912 months to 1900 where they were 1,576. Traced on planet 2: the first hungry month is May 1757 in Kelport, whose farm holds 170 squares worked by 24 hands, raising 1,500 loads against 4,200 asked; its hands reach 117 by October (`econ.rs`, a land unit's hands moving part of the way a month). The hunger follows any change of the land by more than the change: planet 2's colony ran 102 to 314 months under six readings.
- Cotton, flax and hemp hold no land in 1750 now that nobody asks for them (land rationed by its rent): their buyers ask almost nothing, at a fifth of their base prices. Whether they should be asked for is the goods' question, not the land's.
- The game's regions are warm and wet: wheat holds 4% to 21% of their grain land, maize and sorghum most, where England sowed wheat, barley and oats. Set at 52° north they sow 9% to 49% wheat. Each cereal yields wheat's bushels where its year fits as well, which undervalues barley and oats, whose bushels an acre were more (no source opened gave them; `crop_climate.toml`).
- The fish's Deposits view shows almost nothing along a shore: traced, the record holds the fish (242 of planet 1's 380 shore squares, 144 above half a straight shore's) and the view paints them on the shore square, which the coastline cuts, half under the drawn sea, its wash fading into the sea's blank and the land's paper (`measure.rs`, `paint_deposits`; `fish::field`). Paint the water each landing fishes instead. A landing on a river or a lake with no open water near draws no boats.
- A cheap, heavy ore other than salt is worked only in a town: its works stands there, the ore is carted to it, and its price may rise to 40 times its pit's cost and no further, which cannot carry the carting (`mines.rs`, the prospect's `npr`; `longrun::ceiling`). So nitrate, bauxite and gypsum are never dug on planet 7, and planet 2's colony digs no iron until 1787: it knows 527 squares of iron in its harbour town's market from 1750 (they show at the surface; surveys were never what held it back, traced 18 December 2026 on crops-climate), but no square of it pays, carted to the town, at the price there (`npr` at or below nothing), until a town founded in 1784 stands on the iron and sinks the first mine in 1787. The saltern stands on its ground by its card; the rule, that a works on a cheap, heavy ore stands at the pit as salt was boiled at the spring and iron smelted by its mine, goes with where works stand (works.md).
- A town's monthly survey tests the rock that has yielded any ore, not the ore its buyers ask for (`market_news.rs`, `survey`): on planet 2's colony 9 of 982 tests to 1790 found anything. It holds back no ore traced so far.
- Quicklime is roasted from gypsum, because matter found that its cheapest way (`make_cp_oxide_ca`); lime was burnt from limestone, which the region has.
- One card stands in for every deposit type of a ground: the copper ore is native copper's in basalt wherever the ground is porphyry or sediment (`data/deposits.toml`, `ground`).
- Every method with "mill" in its name is sent to the water, a millwright too (`squares.rs`, `works_want`). Matter knows which methods turn a water wheel, and can write it on their cards. Goes with honest goods.
- Managed woods are found in 1770, because the idea waits for 40 million loads of timber ever cut, whatever the size of the woods (`managed_woodland` in `data/content.toml`). Goes with who knows how.

**Next**
- The region's grounds at the pick: where a start is chosen, each region shows the grounds it holds and the key ones it lacks (iron, coal, copper, salt, clay, limestone), and the planet's default start holds them all. After one window; the pick is in its flow.
- Trade with a world outside the region: parked past 1.0. The region is an isolated state; an outside price would be a number nobody made.

**On the map**
- Roads cross rivers where the simulation has no ford or bridge.
- Canals are dug and drawn only in the Traffic view.
- On a planet's land the drawn shore strays 0.022 of a square from its smooth line (the test allows 0.002), and 95 of 36,830 dry points are cut too deep. Three viewer tests are ignored for this and for the road above, each with its reason (`newland/shore.rs`, `one_ground_tests.rs`, `on_islands.rs`).
- A link is drawn across a river its course in the core never met, so the run holds no crossing for it and the map draws a ford by the river's width (`Crossed::Unbuilt`). Seen on the first-money branch: island 6 of the tests' land in 1800, link 892–939 at 28.32,18.41.
- Fences are drawn twice along some fields, and shallow water looks like a swimming pool (Stella, 12 December).
- Fields and farmsteads stand in marsh.
- A town is drawn as dark squares of roofs, one for each 2 km square it fills.
- A university is one small building with no street. It wants a campus.
- Churches moved by a railway.
- Carts and boats start over at each new year.
- A works that outgrows its plot is laid out afresh, and its buildings jump.
- Woods are a few kilometres across at most.
- Stray bands on walls from the kit's `Side::with`.

**On the screen**
- The note line (N) has no cursor and no undo.
- "Island" where the game means region.
- The game running behind the main menu.
- The start page still offers "Add bends" for rivers. Only true rivers stay.

**In the box**
- The licences of every crate the download carries.
- A graphics card that drops out should not cost the session.
- The Mac and Linux builds, played once at a real desk.

## Waiting on Stella

- **Lexi's looks:** which of the tries on `contrib/lexperimental` to take (stands of trees, fewer animals, flowers in beds), on pictures.
- **Defender and the builds:** a Windows Defender exclusion for the build folders would speed every build. Only she can set it.

## Notes

A note typed in the game (N) or said in a talk goes here first, dated and word for word, and leaves when a piece has taken it in.

- **18 December, said in a talk, of the map:** "I think I'd like a richer map view, but it's up to you. I think I've realized the map view for me, the maps and the graphs and information like that is key to the sandbox really, and I think you could do things like layer map views on top of each other or really want to do more complex stuff. I mean, I remember that it was already quite complex, but I wanted even more when I was thinking about it, just so many different things." For: map views, order of work 4.
- **18 December, said in a talk, of regions missing an ore:** "So I was thinking about that ore thing that you mentioned, and that's one of those areas where we might have to force the richness of ores a bit higher, or even after the planet generation, force ores onto the region that you start on, just to make things more playable, because maybe IRL, you need the whole planet to be able to run the full economy front to back. But because you pick a small region, you could just get an economy that just doesn't quite work, just out of bad luck. [...] I think it's very good that you saw that, the reason it wasn't making the goods is because just the ores weren't there, and that's not a fault per se. [...] one option is just not solve it and warn the player basically that a region is missing an important ore, which is actually how Dwarf Fortress does it, and to be honest, I don't think it's too bad. [...] We could do some very rudimentary timed sim so that that ore is available for trade if you don't have it. [...] it would be kind of nice to be able to have a truly isolated state." For: the region's grounds at the pick (small pieces).
