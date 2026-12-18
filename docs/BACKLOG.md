# Backlog

The large pieces are on [the road](ROADMAP.md). This page holds what is being done now, what comes next, and the small pieces. It stays under two screens: when a line comes in, one goes out.

The help card in the game (H, Backlog) reads three parts of this page, so their headings keep their names: In flight, The order of work, Waiting on Stella.

## In flight

| Piece | Line | Branch | State |
|---|---|---|---|
| Who earns | Economy | `earners` | being built: each purse gets what its group earned or owns; earners by age and sex, the 0.70 goes ([opening.md](designs/opening.md), "Piece 1, measured") |
| The reckoning watches | World | `reckoning-1` | being built, [design](designs/reckoning.md) piece 1 |
| No switch born off | World | `switches` | being built: the six switches RULES.md lists as off, each turned on or taken off main; `machines.rungs` and `lorry.from_motor` first, the causes that replace 1901 and 1909 |
| Crops from the climate; land by its rent | World | `crops-climate` | parked: waits for who earns and the land's season ([goods.md](designs/goods.md), "Crops, parked") |
| Who knows how | World | `who-knows-how` | parked: waits for who earns ([goods.md](designs/goods.md), "Who knows how, parked") |
| Prices that ration | Economy | `prices-ration` | parked: waits for the land's season and the reckoning ([market.md](designs/market.md), "What it needs first") |

## The order of work

The next pieces, in the order they should start. Four builders at most, one for each line of the road.

### 1. Who earns

The living of 1750 was measured (opening.md, "Piece 1, measured"): at England's density a worker earns 4.1 bare livings a head, against history's 1 to 2.5, and the farm is not the cause. Two causes are left. The hands' purse takes the owners' leavings, the merchants' dividends and the new money by head, so their budget is 1.4 times their wages. And `who_works.rs` puts 0.70 of those aged 15 to 64 on a full wage, where history's families had one main earner in three to four mouths and women at half a man's pay. Fixing both should bring it to about 1.6 to 1.8. Finishes [incomes.md](designs/incomes.md) piece 1 and most of [hours.md](designs/hours.md) piece 4.

### 2. The great families leave the core

No game the viewer begins has any, and the family game is after 1.0 and will be designed again. `families.rs` is 2,219 lines, named 105 times in 17 other files, the month among them (`econ.rs`: the landlords' budgets, the works' inputs). [incomes.md](designs/incomes.md) piece 1 says it leaves; `save.rs` says it stays "for the tests until incomes and ownership are rebuilt", which who earns does. So the piece is mostly tests: `tests/families.rs` and whatever plays with families on. Map views' great families' land goes with it. Starts when who earns lands, in the same files.

### 3. The farm and the opening

The farm's A was fitted at the empty start's density, and its hours a tonne are 1850's in 1750: two faults that nearly cancel, mended together with crops' land by its rent. Then opening.md piece 2, 1750 peopled as the land feeds, once who earns holds.

### 4. The land plans on its season, and the rate (R1)

market.md piece 5 (the harvest at harvest) and [rate.md](designs/rate.md) R1, with the reckoning's piece 2. Then prices that ration comes back from its branch.

### 5. Who knows how comes back

When who earns lands: merge it into `who-knows-how`, re-export, replay the report and `fit-ideas --rounds 2`. Map views are all on main; what is left of them is in [map-views.md](designs/map-views.md).

## Small pieces

Taken up when somebody is in the same files, or between large pieces. A fault is filed here only with its cause or the line of code.

**Mend first**
- The welfare ratio: a labourer's family in the game lives on about six bare livings a head (the report's living, 1750 to 1800), where history has about one to one and a half (Allen's bare-bones basket; Humphries and Weisdorf 2016). Traced on planet 1 settled, 1750 (`.claude/night/briefs/road/one-budget-state.md`): a month's wage buys 12 rations of the cheapest food (the report's wage/grain, 11.4 in 1750 on main, is above its remembered 8 to 10); workers are 0.49 a head, where a family of one earner and three to four mouths has about 0.3; and the hands' budget is 1.4 times their wages. Those multiply to the six. The first is the farms: a farm hand makes about 20 rations a month and the farms are 13% of the work, where one hand on the land fed four or five (the report's own ag_share ruler). So food is cheap against the wage because the land yields too much a hand. The wage rule is not the cause: a farm hand is paid about 0.6 of what he makes. The next piece; hours.md answers the second part.
- One budget: only food and drink have ends, so a richer household spends on warmth, clothes and room without end; the old richer set sent that money to comfort. Ends for warmth, clothes and room need matter's measures of them mapped first (the game's unit of warmth and of shelter against heat a year and floor a head), and then a source that calls a level an end. Allen's baskets give floors and a respectable level, not ends.
- Families have 1.8 children by 1900 against England's about 3.5, because schooling reaches ten years (the births rule; main's own report shows it). Who knows how found it: when the germ theory comes on time rather than decades early, people in 1900 fall by a third.
- `tasks::tests::a_bid_can_hire_the_towns_hands_once_and_pays_for_the_machine_too` fails on `who-knows-how` from its first round, likely through what is known at the start. Not traced; it comes back with the branch.
- Memory over ten rounds of menu and game was measured only in script runs without a window; a windowed run is not measured (`tests/one_window.rs`).
- The colony's slowest year is 2.9 s, just under the 3 s aim, and the landfalls of planets 3 and 7 move more under counting than under a nudge of one part in a million million; the six islands' mean holds (`tests/works_counted.rs`). Counting per town and step would be faster and lose where shops stand.
- A colony saved in 1900 is 129 MB, where it should be under 100: the books are 46 MB and the record 25 (saves.md, "Built"). Years kept as their change from the year before would do it.
- Works' purses still go below nothing in nearly every month, by up to 2% of the island's money: a works buys its inputs and pays its hands at prices that do not ration, and borrows only against its plant (`econ.rs`, `money::pay`). Goes with market, piece 3, prices that ration.
- Plant a works orders is delivered after the month's other buyers have been served, and at the pace's share, so while bricks or tools are short its plant wears out faster than it arrives and the colony's wage halves in its first twenty years (`econ.rs`, `capacity_orders`; [goods-choices.md](designs/goods-choices.md), the wage).
- A lender counts a merchants' stock up to 8 months of its sales, a number picked by hand at the glut brake's (`money.rs`, `SELLABLE_MONTHS`). What a stock will fetch should say it.
- Quitting while a planet is made leaves its lock, and the next start waits up to ten minutes (`globeland/planet.rs`, `Turn`). The mend is written and tested (window-small, reverted in its own commit: the system's lock on the file, `File::try_lock`, which goes with the program), but `planet.rs`'s code is the key of every kept planet (`maker.rs`), so it makes every planet again. Take it with the next change that does.
- `globeland::made_anew` is no longer used since one window.
- Gas, electricity, building work and care never leave their town (`traded = false` in `data/content.toml`).
- What's new's chip never shows in a game, nor its count: the devlog's reading never arrives (`whats_new::begin` puts in `Reading` at the program's start, and `arrive` finds no answer in it; 600 frames on the page and in a game begun from it, and in a game opened by `--load`). Seen on window-small, 18 December, after the layout put the chip at the map's top left, clear of the news.
- The planet view run by itself keeps its planets in another folder than the game (`isostate-planet`, `saves_folder`).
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

- **18 December, of two cuts another session proposed (the great families out of the core, and the switches born off):** "yeah, send those two to the managing session". For: order of work 2, and No switch born off in flight.
- **18 December, said in a talk, of the map:** "I think I'd like a richer map view, but it's up to you. I think I've realized the map view for me, the maps and the graphs and information like that is key to the sandbox really, and I think you could do things like layer map views on top of each other or really want to do more complex stuff. I mean, I remember that it was already quite complex, but I wanted even more when I was thinking about it, just so many different things." For: map views, order of work 4.
- **18 December, said in a talk, of regions missing an ore:** "So I was thinking about that ore thing that you mentioned, and that's one of those areas where we might have to force the richness of ores a bit higher, or even after the planet generation, force ores onto the region that you start on, just to make things more playable, because maybe IRL, you need the whole planet to be able to run the full economy front to back. But because you pick a small region, you could just get an economy that just doesn't quite work, just out of bad luck. [...] I think it's very good that you saw that, the reason it wasn't making the goods is because just the ores weren't there, and that's not a fault per se. [...] one option is just not solve it and warn the player basically that a region is missing an important ore, which is actually how Dwarf Fortress does it, and to be honest, I don't think it's too bad. [...] We could do some very rudimentary timed sim so that that ore is available for trade if you don't have it. [...] it would be kind of nice to be able to have a truly isolated state." For: the region's grounds at the pick (small pieces).
- **18 December, said in a talk, of the start:** "we should have um, 50% settled regions, especially if we're increasing the region size [...] Get a big set of cities that are already set up, and they can bounce some ideas, and they can represent England, and then the colony represents spreading, and then having both of them at the same time, like a start where it's 50% settled in the region and 50% new land, um, allows us to both test both cases at the same time, whilst also actually maybe giving a more realistic case for the colony. Because in real life, around 1750, there were no colonies that I guess were completely unsupported by outside world, right? [...] Up to you. I've no idea really." For: the opening ([opening.md](designs/opening.md)).
