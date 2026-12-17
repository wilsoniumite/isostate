# Landfall: one town in a corner

The second start: a colony of 5,000 settlers at one harbour near a corner of the land, and nobody else on it.

## How it works

The code is `landfall.rs`; the rules that come with the start are [frontier.md](frontier.md) and [immigration.md](immigration.md).

1. **The word.** `landfall::set_start(P, word)` takes `"settled"` (changes nothing) or `"landfall"`; any other word is refused. `--start landfall`, the viewer's `--landfall` and `save::Game::landfall_to` come here.
2. **The rules.** `landfall::landfall(P)` sets `start.landfall`, puts `frontier` and `immigration` at their `game()` values and sets `longrun.freight_from` to `FREIGHT_FROM`, 1750. `start.landfall` alone, by `--set`, is the one town with none of these.
3. **The site.** `landfall::site(world)` takes the land's least box. A harbour is near a corner within 12 cells of the harbour nearest that corner. Of those below the mountains and off the map's edge it takes the best score: fertile land in an 11-cell square, plus 0.35 for navigable water, 0.25 for a river, 0.4 times the landform's site score. Nothing is drawn.
4. **The island.** `landfall::settle(world)`, after the island is made, puts that site in place of the makers' and thins the woods of 1750 round it alone: `forest_pot × (1 − 0.85 e^(−d/9))`, `d` in cells.
5. **The people.** `landfall::people(P)`: `start.people` here, `pop0` (135,000) on the settled island.
6. **The quay.** The harbour keeps an inherited quay (`ports.rs`).

### Their ages

The 5,000 are laid at the settled island's shape, the stationary people at a bare living (`ages::bare_shape`, in `ages::make`). The one difference: those of fifteen and over carry the schooling that the living abroad buys (`immigration::abroad`), since they came from abroad. A ship's passengers' ages (`immigration::AGES`) are for later ships. Founders laid at those ages bore more births a thousand than any people on record, with no ships at all, and with nobody over 64 no life at birth could be read for years.

### The start's switches

The start is fixed when the island is made (`AtStart::Whole`). A game can no longer begin with settlers or ideas by sea set apart from its start: `save::Switches::for_start` refuses such a save and the viewer its `--settlers` and `--ideas-by-sea`. In a running game `immigration.enabled` is still a switch of the Rules tab like any other.

## Its numbers

| name | value | what it does | where it comes from |
|---|---|---|---|
| `start.people` | 5,000 | the settlers the town begins with | a colony some years on, as Pennsylvania about 1685 or South Australia about 1838 (from memory); enough for a market and a founding district of 40 cells |
| near a corner, edge | 12 cells (24 km), 3 cells | where the site may be | picked by hand |
| site score | fertile 11×11, water 0.35, river 0.25, landform 0.4 | ranks the harbours near a corner | the makers' rule for a town, without its noise |
| `FREIGHT_FROM` | 1750 | the first year freight follows the price level | picked by hand, a stopgap (below) |

## What must stay true

- The island is the same island on both starts, to the bit: land, heights, soils and coast. Only the sites and the woods of 1750 differ (`tests/landfall.rs`, `landfall_is_one_harbour_in_a_corner_of_the_same_island`). `site` and `settle` draw nothing.
- On the settled island `start`, `frontier` and `immigration` stay out of `params.json`; `set_start(P, "settled")` changes nothing.
- The ages' rows add up to the towns' people every year, settlers included.
- The golden test plays both starts (`golden_landfall.txt`).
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
