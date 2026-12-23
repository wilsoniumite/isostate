# What the parts have agreed

The doors say what each part promises. This page settles what falls between two of them:
where two builders each thought the other would do a thing, or did it differently. It
decides; where code disagrees with it, the code is wrong. New entries go at the end.

| # | Matter | Settled |
|---|---|---|
| 1 | **A finished house** | `towns` enters it in its street (`GroundAct::House`) when it hears `Call::Built` with `ProjectWhat::Homes`, and tells `HousesBuilt`. `building` does neither |
| 2 | **Which market a tract sells in** | `fields` decides for every tract that is farmed, felled or grazed and sends `Call::District`. `towns` sends it only for tracts nobody works, and for all tracts of a town that begins or ends |
| 3 | **What owners get** | Whoever pays its owners does it by `BookAct::Settle { deal, coin }` on each `Terms::Owned` deal, never by a plain `Pay`. The books enter it as `Why::Share` |
| 4 | **How short a thing is** | `WareLine::short` (what was lacking at the old cost) and not `unmet`, which is nearly nought once the price has climbed. Founders, merchants, councils and searchers read `short` |
| 5 | **Who paid me, and why** | `Done::received`: coin by purse, payer and reason. `people` tells dividends, relief, pensions and gifts apart by it, and guesses nothing |
| 6 | **Stopping a project** | `Call::Halt { project, how, why }` with `Halt::{Stop, GoOn, GiveUp}`. The words in `why` are for people only |
| 7 | **What was given up** | `Call::GivenUp` carries `what`, like `Built` |
| 8 | **Edits that belong to no part** | `world` carries out `Shape`, `LayOre`, `TakeOre`, `Forbid`, `Recipe`, `Given`, `OneCoin` and `GiveCoin` itself: they change a ledger, the facts or the givens. Every other edit is shown to all parts, and nobody stops at the first who says yes. An edit nobody could make is told as such |
| 9 | **Weather on the ways** | Only `building` sends `WayAct::Weather`, once a week |
| 10 | **Mending ways** | Their owner, through `building`. What belongs to nobody is mended by the council or the county, through `state` |
| 11 | **The order of acts** | Shuffled by asker each day. What one asker puts on the tray is carried out in the order it was put there. All acts come before that day's markets |
| 12 | **A loan** | The amount is pounds, the price the yearly rate. `world` moves the amount from lender to borrower and writes the deal: `from` the borrower, `to` the lender, `lent = owed = amount`, `until` after the bid's days |
| 13 | **A first sale** | A meeting with asks and no bids still posts the cheapest ask as `WareLine::next` |
| 14 | **What goes by wire or pipe** | Towns joined by standing links of a kind that carries it are one market for it. `world` holds that meeting for all of them together and settles it across towns |
| 15 | **The first towns** | `TownId(i)` is `Opening::towns[i]`. The opening trays are carried out and heard, and the board is posted, before the first day |
| 16 | **Two parts with a card for one thing** | `world` joins their blocks, the owner of the thing first |
| 17 | **Houses changing hands** | `GroundAct::HandHouses` for some houses of one street, `GroundAct::StreetTo` when a street comes under another town |
| 18 | **A week of hired work** | Six days |
| 19 | **Figures on the board** | The last thirty days, gliding, except `FirmLine::earned`, `WorksLine::earns` and `GroupLine::income`, which are by the year. `GroupLine::rooms` counts all rooms of the group. `TownLine::people` are those in the town itself. `CouncilLine` shares run from 0 to 1. `LivingLine::schooled` is the share of grown people who can read |
| 20 | **A founder's stake** | Asked for with `Call::Stake` and never taken from a purse. The asker opens a purse first, reads what came in `Done::received` (`Why::Founded`), begins when it has enough by `until`, and otherwise gives it back and ends. `people` decides group by group: savings beyond their cushion, where `earns` is more than their own patience asks, and a little spread over several askers. `works`, `building`, `trade` and `banks` ask this way after the first day; on the first day owners are given their shares |
| 21 | **What goes by wire or pipe** meets on one weekday in all towns, so that joined towns can trade |
| 22 | **A fact that is missing** | The loader stops only for what cannot be read. Where an entry names something nobody has written, the smallest piece that needs it goes: a kind of way loses that crossing and keeps the rest, a part of a build loses that way of making it, a want loses that good. An entry goes whole only when nothing is left that can do its work: a recipe without one of the things it takes, a part with no way left. All of it is listed in the report with what it lacks |
| 23 | **`TractLine::field_ha`** | The size of one field there, in hectares, as its farm's age, machines and slope make it. `fields` posts that, and the tilled hectares can be summed from `crops` |
| 24 | **The page of rules** | `world::all_givens` gathers the lists of every crate that has one: `planet`, `matter`, `land`, `ways`, `market`, `cost`, the nine, `world`, and `scene` |
| 25 | **Rain and snow in the picture** | `screens` puts the month's rain and snowfall at the place looked at into `Sun::rain` and `Sun::snow` |
| 26 | **Sharp letters** | `Painter::dots` says how many dots a point has; `screens` hands it to `Ui::dots` before each picture |
| 27 | **How wide a flow or a disc is** | Written in `KeyCard::sizes`, not in `KeyCard::unit` |
| 28 | **Ids that lead nowhere** | A ledger answers `Refused`. No id from a part may stop the program |
| 29 | **A wage nobody has been paid** | One answer: `cost::wage(look: &Look, town: TownId, trade: TradeId) -> f64`, pounds an hour: the last market here, else the nearest town that has one by the road, else a labourer's here and what the learning is worth. `works`, `trade`, `state`, `building`, `fields`, `towns`, `banks` and `people` ask it and keep no rule of their own |
| 30 | **The working year and the first wage** | Said once, as givens of `cost`: `YEAR_HOURS` and `FIRST_WAGE`. `comparison/numbers/world.csv` has a sourced number for both. Everybody reads those |
| 31 | **What a works offers** | Its gain from a run is shared among all it buys, by their weight in the bill, and offered as a falling list (`market::steps`), never the whole gain for each thing. Between standing still and full work it moves by degrees |
| 32 | **A crumb and a cartload** | The remembered price weighs each market by what was sold there. A meeting that sold next to nothing hardly moves it |
| 33 | **A rival** | Counts for what it has lately been able to make, not for its size. A building counts for what will come within a year. A works that has sold nothing for half a year reckons with nothing |
| 34 | **Lifting** | Raising a load is power and not hauling: so many kilowatt hours by weight, height and gravity, given by hands, a horse, a wheel or an engine, whichever is cheapest there. Carrying along the ground stays hauling |
| 35 | **A new town** | Begins with the prices, wages and remembered prices of the town its land came from, and its people keep their own memory of income |
| 36 | **Whose people** | `TownLine::people` are those in the town, `TownLine::country` those on its land. Councils plan for the first, markets for both. Who counts as which: 45 |
| 37 | **Living better** | For births, schooling and settlers a group compares what it really buys with what it bought as children, by the cost of living linked year to year, not by the price of the cheapest loaf. The childhood of the first people is set from their first true reckoning. The bare living is for hunger alone |
| 38 | **Barns** | The ricks count as stock. What is kept back is offered too, on dearer and dearer steps, so that a hungry month can open the barn. Beasts are fed at a price like anybody |
| 39 | **Wear in a builder's yard** | A small share of a machine is wear and holds up nothing: it is paid for as hire at what it costs, or done by hands where nobody has the machine. An order too small to be sold is rounded up to what can be |
| 40 | **Cheapest to own** | Whoever builds chooses a material by what it costs for each year it lasts at their own patience, not by its price alone. `PartWay` lasts as long as its material does |
| 41 | **Made roads hold their ground** | Every way that is more than a worn track is a site of its own (`SiteUse::Way`). Who builds across one pays for its new course, and the track to a new works goes round yards and houses |
| 42 | **Surveys** | Look in the purse first; tell the finder the most a line may cost (`LineAsk::most`), and it stops there |
| 43 | **Closed by the player** | Stays closed until the player opens it. Nobody buys or reopens it |
| 44 | **What owners were paid** | Read from `Done::received` with `Why::Share` and counted as income |
| 45 | **Who lives in a town** | Whoever rents a room in one of its own streets, counted once a week when rooms are let. Whoever rents in a village is of the country, whatever they live from. `TownLine::built_m2` and `streets_m` are those of the town itself; `rooms` and `rooms_empty` are the whole market's, villages and all |
| 46 | **Who founds a market** | `towns`, by raising a village: once a year each village asks whether the walking and carting saved is worth the hands. The village keeps its name, and has it still when the market is gone. Nobody else founds one, and a street out in the fields belongs to the nearest village or begins one |
| 47 | **A post** | `TownLine::what` is `Market::Post` for a small market where no other is within 60 km by road. It is a row of `towns` like any other for everybody who trades, hires, lends or carts. It has no council (`state`), and whoever lists, counts or ranks towns for the player asks `TownLine::is_town` |
| 48 | **What a market is weighed in** | Hours of common work. What a carter asks is remembered by `towns` as a mean of three years, as the board does with prices, so that a dear year founds no market |
| 49 | **How far a market is** | One measure, in kilometres of road, for the plan of the old country, for whoever would found a market and for one that asks whether it is still needed: over the ground from tract to tract, a river waded or crossed by ferry as `ways::wade_km` says, a strait by boat after the same wait, or by the ways that are there if that is less. A post begins where no market is within `FAR_KM`, and gives way only to a better one, a full market or a post to which more people belong, and only when that is nearer by a tenth than the farthest anybody goes |
| 50 | **Who lives on a piece of land** | `Board::live`, by `towns`, from the rooms people rent: never more than are there. A new market is weighed with them, and `people` moves the same ones when the land changes its market: farm people, and the smiths and weavers of its villages, who keep the rooms they have (`BookAct::TakeOver`). Landlords and masters stay with what is theirs. `TownLine::out` says of each way of living what share is out in the villages |
| 51 | **What a village pays for the way** | Prices are those of the town's market. Whoever lives in a village bids there as much less as it costs to have the thing brought out (`people`, by what it learns of how much of each good comes from town), and pays it to the town's carrier once a week (`Why::Freight`, `Board::carters`), who hires hands and horses for it. What passes between two who are both out in the country (`Board::out_there`) never sees the town and costs nothing. Farmers cart what they sell to the town themselves; what the country eats of theirs stays in its barns. While the carriers are more than a week behind, villagers go with carts of their own |
| 52 | **Lanes, and who goes there** | `building` lays a lane from each village to the next on its way to market: a track that carts have worn, nobody's and unpaid. What the farms cart (`TractLine::carts`), what the carriers bring out (`Board::carters`) and whoever walks to market (`TownLine::journeys`) runs down these lanes to the town whenever `trade` looks over the ways to market (`Ways::reaching`), and passes on them every week until the next time. A lane that nobody goes along grows over |
| 53 | **Villages on the board** | `Board::villages`, by `towns`: name, place, people, the town it sells in, and what a market there would save and take when it was last asked. A village that holds a market is on the list too, with `market` set; whoever means villages asks `villages_alive` |

For menders: `comparison/economy.md`, `people-and-towns.md`, `matter.md`, `ground-and-ways.md` and `walks/*.md` describe most of these at length, with the lines. They also hold numbers to lift and choices for Stella. Leave both alone in this round.

## Still open between the parts

* Routes between all towns, with every link, are most of what a kept year weighs. They cannot
  simply be left out, because a game read back has to go on exactly as it was.
* Two mills on one stretch of river both count its whole fall.
* A town's traffic all takes the one cheapest route.
