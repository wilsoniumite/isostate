# The starts: half settled, settled, and landfall

Three starts. **Half settled**, the game's own since 20 December 2026: an old country of towns and farms on one half of the land, and empty land beside it that its people spread into. **Settled**: towns and farms across the whole region. **Landfall**: a colony of 5,000 settlers at one harbour near a corner of the land, and nobody else on it. The pages also call landfall the colony or the landing.

## Half settled

Asked for on 18 December 2026, in Stella's words: "Get a big set of cities that are already set up, and they can bounce some ideas, and they can represent England, and then the colony represents spreading, and then having both of them at the same time, like a start where it's 50% settled in the region and 50% new land". On 20 December she asked again for "a 50 percent settled game (and arguably this should be the default)". The reading is mine: one region, no outside world, the new land peopled from the old.

1. **The word.** `--start half`, and the game's parameters as they come (`params::default_params` has `start.half` on and the frontier's rules at `FrontierParams::game()`). `landfall::half(P)` sets both; `landfall::settled(P)` takes both off again.
2. **The old country** (`landfall::halve`, after the island is made). The land inside the frontier's ring is grown into from its northern or its southern row, whichever is nearer the makers' first town's site (the best of `pick_sites`), through land, each step to one of eight neighbours at its length, nearest first, until half that land is taken. Land the growth cannot reach (another island, a peninsula cut off by a lake) is taken up from its row nearest that end. The map is 168 cells north to south and 120 across, so the cut runs across the region. Nothing is drawn: the island is the settled island to the bit.
3. **Its towns.** The settled island's towns (`n_towns`, twelve on the region of 120 by 168 cells) are picked as ever; those on the old country's land are kept, the others are not founded. On planets 1 to 3 that is 6, 9 and 8 of the twelve towns: the old country is the end with the best town's site, and the makers' towns stand thickest where the land is best. The woods of 1750 are thinned round the kept towns alone.
4. **Its people** (since 21 December 2026, `landfall::half_people`): as full as England was in 1751, `start.density` people a km² of the old country's open land, 4 km² a square (`SQUARE_KM2`). England's figure is 5.92 million people (Wrigley and others 1997, p. 614, as [opening.md](../designs/opening.md) reads them) on 130,310 km², England's land without its inland water (the Office for National Statistics' Standard Area Measurements of December 2023, as the article "Geography of England" quotes them): 45.4 a km² (`ENGLAND_1751`). On planet 1 that is 909,000 people on 20,028 km². They are shared among the kept towns as the settled island shares its people, by the corn land round each (`sim::town_weights`). The island's setting `density` takes it from a fifth of that to all of it (`--island density=22.7`). Until then the start's people were `pop0` times the kept towns' share of the corn land weights, each kept town with the people it has on the settled island: 148,000, 221,000 and 200,000 on planets 1 to 3, about 9 a km², a fifth of England's (dense-1750, 21 December 2026). A game saved before then names no density (0), and a start made from its parameters keeps that rule; a game opened from its save has the people it was saved with either way.

   Why England's density and not the density that gives England's wage in grain from the region's own land: fitted on three densities, that wage would want 56 to 59 a km² on planets 1 and 3 and 141 to 184 on planets 2 and 7, beyond what was played, and it would make history's ruler a setting fitted to each planet. England's density is a number for the land, not the outcome; a fertile planet then opens richer, as its land says. Why not the rules' resting state, births equal to deaths: under today's births rule that is a living of 1.3 a head (`people.y_still`), and the living a head falls with the density only as its power −0.17, so it would want thousands of times England's people. England in 1751 did not rest either: it grew.
5. **Land taken.** The old country's land is taken from the first year: every cell of it is remembered as holding `frontier.full` hands (`FrontierState::claimed`), so its towns' births are not lifted by land that is free only because nobody's hands were counted on it yet. The new half starts free.
6. **The spreading.** The frontier's rules ([frontier.md](frontier.md)): births that answer to free land, hamlets founded at 500 people where a district's land is half free, and land that stays taken. No settlers come by sea (`immigration` stays off) and freight is in coins until 1900, as on the settled island.

### Why the old country is half the land and an end of it

Half because she asked for half. An end of the region and not a ring round the best town, so that the new land lies beyond the old as a colony beyond its country, with a frontier line between them that moves; a ring round the best town would leave a thin new land on every side, which reads as a border, not a colony. Reached by land and not by a straight line, so that a bay or a range does not put a stretch of the far coast in the old country.

## Landfall

## How it works

The code is `landfall.rs`; the rules that come with the start are [frontier.md](frontier.md) and [immigration.md](immigration.md).

1. **The word.** `landfall::set_start(P, word)` takes `"half"` (the game's parameters as they are), `"settled"` (the whole island settled, the frontier's rules off) or `"landfall"`; any other word is refused. `--start landfall`, the viewer's `--landfall` and `save::Game::landfall_to` come here. A new game is begun by its start's word (`save::Game::begin_with`), so the viewer begins each of the three: with no word the game's own, half settled; `--settled` the whole island settled; `--landfall` landfall. The start page offers the three as Half settled, Settled and Landfall. A save's head names its start by `landfall::word`; a save of before 20 December 2026 that says "settled" opens as the settled island it was.
2. **The rules.** `landfall::landfall(P)` sets `start.landfall`, puts `frontier` and `immigration` at their `game()` values and sets `longrun.freight_from` to `FREIGHT_FROM`, 1750. `start.landfall` alone, by `--set`, is the one town with none of these.
3. **The site.** `landfall::site(world)` takes the land's least box. A harbour is near a corner within 12 cells of the harbour nearest that corner. Of those below the mountains and off the map's edge it takes the best score: fertile land in an 11-cell square, plus 0.35 for navigable water, 0.25 for a river, 0.4 times the landform's site score. Nothing is drawn.
4. **The island.** `landfall::settle(world)`, after the island is made, puts that site in place of the makers' and thins the woods of 1750 round it alone: `forest_pot × (1 − 0.85 e^(−d/9))`, `d` in cells.
5. **The people.** `landfall::people(P)`: `start.people` here, `pop0` on the settled island (270,000 on the region of 120 by 168 cells: 135,000 to the 84 by 120 cells it was set on, `globeland::AREA_OVER_OLD`). The half-settled start's are its old country's density (`landfall::half_people`, above).
6. **The quay.** The harbour keeps an inherited quay (`ports.rs`).

### Their ages

The 5,000 are laid at the settled island's shape, the stationary people at a bare living (`ages::bare_shape`, in `ages::make`). The one difference: those of fifteen and over carry the schooling that the living abroad buys (`immigration::abroad`), since they came from abroad. A ship's passengers' ages (`immigration::AGES`) are for later ships. Founders laid at those ages bore more births a thousand than any people on record, with no ships at all, and with nobody over 64 no life at birth could be read for years.

### The start's switches

The start is fixed when the island is made (`AtStart::Whole`). A game can no longer begin with settlers or ideas by sea set apart from its start: `save::Switches::for_start` refuses such a save and the viewer its `--settlers` and `--ideas-by-sea`. In a running game `immigration.enabled` is still a switch of the Rules tab like any other.

## Its numbers

| name | value | what it does | where it comes from |
|---|---|---|---|
| `start.density` | 45.4 a km² (`ENGLAND_1751`) | the half start's old country's people a km² of its open land | given: England's 5.92 million of 1751 (Wrigley and others 1997, p. 614) on its 130,310 km² of land (ONS Standard Area Measurements, December 2023) |
| `start.people` | 5,000 | the settlers the town begins with | a colony some years on, as Pennsylvania about 1685 or South Australia about 1838 (from memory); enough for a market and a founding district of 40 cells |
| near a corner, edge | 12 cells (24 km), 3 cells | where the site may be | picked by hand |
| site score | fertile 11×11, water 0.35, river 0.25, landform 0.4 | ranks the harbours near a corner | the makers' rule for a town, without its noise |
| `FREIGHT_FROM` | 1750 | the first year freight follows the price level | picked by hand, a stopgap (below) |

## What must stay true

- The island is the same island on both starts, to the bit: land, heights, soils and coast. Only the sites and the woods of 1750 differ (`tests/landfall.rs`, `landfall_is_one_harbour_in_a_corner_of_the_same_island`). `site` and `settle` draw nothing.
- `set_start(P, "half")` changes nothing of the game's parameters; on the settled island `frontier` and `immigration` are at their defaults.
- The half-settled start's island is the settled island's, to the bit: only its towns, its people and the woods of 1750 differ, and the old country's land is taken.
- The ages' rows add up to the towns' people every year, settlers included.
- The golden test plays the game's start, half settled (`golden_game.txt`), and landfall (`golden_landfall.txt`).
- Where the land reaches every edge of the map, the harbour nearest a corner is a bay's, well inland. That is the rule working; the test uses islands 2, 4 and 7 for it.

### The trap

A trial that held the land beyond 20 km empty through the warm-up and let it go in 1751 saw the colony's wage rise twenty to thirty times in a year. Three rules meet:

1. Carters are the carting bill over the wage ([carting.md](carting.md)), so when the wage falls the same bill takes more hands (up to `carting.max_share` of the town's); a market reaching the whole island carts 100 km and more.
2. The land's hands move only part of the way a month (`labor_adjust_ex`), so demand stays near last month's hands whatever the wage.
3. A town short of hands at the month's highest wage is held there ([hands.md](hands.md)), and that highest wage is twice last month's.

Land let go at once makes all three bite in one month, and the wage doubles each month the town stays short. Carriage on prices from 1750 (below) and pits at the size of their market took the push away. Nothing else guards against it: a change that lets a colony's carting jump will find it again.

## What is wrong with it

- **One market for the whole island.** In 1750 the town's land hands spread up to 100 km. A market whose reach grows with charting is the mend: the slice's "finding what is hidden" in [ROADMAP.md](../ROADMAP.md), section 3 ([prospecting.md](../designs/prospecting.md)).
- **The site is a score picked by hand.** "Towns by cause" (ROADMAP, World) replaces `site`.

### Carriage that follows prices

The two starts differ in this one rule. Until `longrun.freight_from` a cart-load costs fixed coins ([longrun.md](longrun.md)). The colony's people outgrow its money ([money.md](money.md)), its prices fall, and at a freight fixed in coins a quarter of its hands would cart for 150 years. So landfall rides freight on the price level from 1750; the settled island keeps 1900, because when tried there (in the 30-goods game) it cut the towns founded in its first century. `tests/landfall.rs` holds that by 1770 the colony's freight is under 0.7 of 1750's and it carts with fewer hands than from 1900. It is a stopgap: a ton-kilometre then takes fewer hands every decade whatever the roads. The truer rule is carriage paid as hands at the wage on both starts, `carriage.in_hands` ([carting.md](carting.md#carriage-in-hands-off)), which goes with "No dates left in the rules" (ROADMAP, section 3).
