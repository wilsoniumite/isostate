# Market news: a monthly post between towns

Towns learn each other's prices, skills and mineral finds a month late, by post, and each town tests one square of its own ground a month for coal or ore, as deep as the boring it knows can reach.

## How it works

Code: `crates/isostate-core/src/market_news.rs`, its tests in `market_news/tests.rs`. On while `market_news.enabled` (on in the game).

1. **Start.** `sim::start_from` calls `market_news::start` when the warm-up ends. It makes a route for every pair of towns. For each mining sector whose field is a ground (`World::ores`: coal, iron, copper and the rest) it marks which squares are already known: a pit head there, or a seam that shows at the surface. It clears remembered bids (`mine_promise`) on heads not yet opened, and records each square's commonest dry rock.
2. **Each month** `econ::step_month` begins with `exchange`. Last month's post becomes this month's reading (`received`); this month's post (`posted`) takes the prices as the month begins (`st.price`), the skills (`st.know`) and each town's own survey log. A route from j to i delivers if the two towns are active and reachable now (`st.town_cost` finite) and were last month. Its count of meetings goes up by one with each delivery, and starts again each January and whenever contact is lost.
3. **Three readers.**
   - Merchants (`econ::step_month`, the trade): the value of shipping to another town is that town's quoted price (`quote`). With no quote they send it nothing.
   - Ideas (`tech.rs`): contact with town j is j's received skill times meetings / 12 (`skill`).
   - Surveys (`survey`, when there are coal or ore sectors): each active town scores every untested, non-urban land square in its catchment that still hides an unproved mineral: `(1 + hits) / (2 + tests) / (1 + dcatch / 10)`, with the tests and hits on that square's rock summed over its own log and the logs it received. It tests the best; a tie goes to the first square in map order.
4. **The reach** (`MarketNewsParams::reach`). A town bores as deep as the deepest way of boring it knows: with rods turned by hand (`rods_m`), which every town has, or with each later way it knows past `inspect::KNOWS` (0.02, the know from which a town may build a works of an idea), each at its depth (`bores`, by the idea's name; a name the content lacks is passed over). The ways are ideas of the tree, found on history's schedule as every idea is (docs/designs/schedule.md) and spread between towns: deep boring (history's 1841, waiting on iron made in the region) and the cable tool (history's 1859, waiting on the engine works and iron). No year is read: a town that has not found or heard of a way bores with what it has.
5. **The probe.** Only now is the ground looked at. A mineral is proved on the square if its field there is above nothing and a node holds the deposit with its top within the town's reach. The square is then public (`proved`, which `mines.rs` reads before a working may be leased), and counts one hit on its rock. A miss counts one test. The square keeps the depth it was tested to (`tested`), and is not chosen again until its town can bore deeper than that; then it is chosen as any untested square is.
6. **By hand.** Coal or ore laid in the sandbox is public on those squares (`laid`, from `edits.rs`) and adds nothing to any log.

## Its numbers

Picked by hand:

| Name | Value | What it does |
|---|---|---|
| delay | 1 month | every connected pair, whatever the distance |
| meetings / 12 | 0 to 1 | weight of a town's skill in the year's spread of ideas |
| prior | 1 hit in 2 tests | a rock nobody has tested scores one half |
| cartage divisor | 10 | far squares are tested later |
| tests | one a town a month | |

The depths a test reaches, each history's, with its source (in the parameters, `market_news.rods_m` and `market_news.bores`):

| Way | Depth | Source |
|---|---|---|
| rods by hand (`rods_m`), every town | 183 m | the deepest bores of the north of England in 1765 were 600 feet, by Jars's account of his visit (Galloway, *Annals of Coal Mining and the Coal Trade*, 1898, p. 283, read on archive.org on 21 December 2026). Boring for coal was known on the Tyne by 1618 (the same, p. 153), so every town of 1750 has it |
| deep boring (`deep_boring`) | 548 m | Mulot's bore at Grenelle, Paris, begun 1833, struck water at 548 m on 26 February 1841 (fr.wikipedia, "Puits de Grenelle"; en.wikipedia, "Fontaine du Puits de Grenelle", read 21 December 2026) |
| the cable tool (`cable_tool`) | 2,251 m | the Goff well, West Virginia, completed with cable tools at 7,386 feet in 1918 (`crates/isostate-matter/data/reach.toml`, from the American Oil and Gas Historical Society) |

Each way's depth is the deepest a source names it reaching, not its first well's: Drake's of 1859 was 21 m, Grenelle's first years far less than 548. So a town with a new way proves at once what history's borers proved over decades with it. The world lays no deposit deeper than 2,000 m (`isostate_globe::rock::DRILL_M`), so the rotary drill (Spindletop, 1901), which went deeper, would prove nothing the cable tool does not, and is not an idea here. Not used: the Shenhai well of Zigong, 1,001 m by percussion on bamboo in 1835, an art of Sichuan's that did not reach Europe (as `reach.toml` leaves Asia's wells out).

## What must stay true

- Only observations made here go into a town's log, and the newest totals replace the old: a find reported twice is one find.
- No foreknowledge. A new or reopened route waits a month for its first delivery; a December discovery cannot teach a neighbour that December. A town's own price is read at once, and its own log too.
- The choice of square reads only what is public: the surface, the logs, the cartage. Only the probe sees the seam (`survey_choices_see_reports_but_only_the_probe_sees_the_seam`).
- No random number is drawn, no fee is paid, nothing is built.
- The rule is fixed for a game (`AtStart::Whole`, `edits::fixed_by_game`). Off, `st.market_news` is None, merchants read the other town's current price, ideas read its current skill, and every square counts as proved; `market_news` is left out of the parameters' JSON.
- A save keeps the rule and the news with the rest of the state (`state_file.rs`), and a game opened goes on with them (`saved_opening_rule_survives_a_save_and_a_second_save`).

## What is wrong with it

A letter takes a month whether the towns are neighbours or at opposite ends of the land, and carrying news costs no work. A catchment stands in for charted ground, and a find is public to all at once. A test costs nothing, whatever its depth: a bore of 2,000 m by cable tool took a crew months (`reach.toml`, 16.7 m a day), one by rods years. Sight is not in it: a town picks squares by the hits on their rock, so the salt domes that history found only by torsion balance and seismic survey (Nash and Orchard domes, Texas, 1924) are struck here by chance where a town bores. The meetings / 12 weight on skill is a guess.

**News travels at the speed of the road** comes with **Prices that ration**, piece 4 ([designs/market.md](../designs/market.md)). Surveys go to **Ores from the planet, and every ore dug from its deposit** and the finding of what is hidden in **The slice** ([designs/prospecting.md](../designs/prospecting.md)). Skill goes to **Who knows how: one number for all ideas**.
