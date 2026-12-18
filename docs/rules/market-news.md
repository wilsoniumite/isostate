# Market news: a monthly post between towns

Towns learn each other's prices, skills and mineral finds a month late, by post, and each town tests one square of its own ground a month for coal or ore.

## How it works

Code: `crates/isostate-core/src/market_news.rs`, its tests in `market_news/tests.rs`. On while `market_news.enabled` (on in the game).

1. **Start.** `sim::start_from` calls `market_news::start` when the warm-up ends. It makes a route for every pair of towns. For each mining sector whose field is a ground (`World::ores`: coal, iron, copper and the rest) it marks which squares are already known: a pit head there, or a seam that shows at the surface. It clears remembered bids (`mine_promise`) on heads not yet opened, and records each square's commonest dry rock.
2. **Each month** `econ::step_month` begins with `exchange`. Last month's post becomes this month's reading (`received`); this month's post (`posted`) takes the prices as the month begins (`st.price`), the skills (`st.know`) and each town's own survey log. A route from j to i delivers if the two towns are active and reachable now (`st.town_cost` finite) and were last month. Its count of meetings goes up by one with each delivery, and starts again each January and whenever contact is lost.
3. **Three readers.**
   - Merchants (`econ::step_month`, the trade): the value of shipping to another town is that town's quoted price (`quote`). With no quote they send it nothing.
   - Ideas (`tech.rs`): contact with town j is j's received skill times meetings / 12 (`skill`).
   - Surveys (`survey`, when there are coal or ore sectors): each active town scores every untested, non-urban land square in its catchment that still hides an unproved mineral: `(1 + hits) / (2 + tests) / (1 + dcatch / 10)`, with the tests and hits on that square's rock summed over its own log and the logs it received. It tests the best; a tie goes to the first square in map order.
4. **The probe.** Only now is the ground looked at. A mineral is proved on the square if its field there is above nothing and a node holds the deposit with its top within 150 m. The square is then public (`proved`, which `mines.rs` reads before a working may be leased), and counts one hit on its rock. A miss counts one test. A square is tested once.
5. **By hand.** Coal or ore laid in the sandbox is public on those squares (`laid`, from `edits.rs`) and adds nothing to any log.

## Its numbers

All picked by hand.

| Name | Value | What it does |
|---|---|---|
| delay | 1 month | every connected pair, whatever the distance |
| meetings / 12 | 0 to 1 | weight of a town's skill in the year's spread of ideas |
| prior | 1 hit in 2 tests | a rock nobody has tested scores one half |
| cartage divisor | 10 | far squares are tested later |
| depth | 150 m | deepest top of a deposit a test proves |
| tests | one a town a month | |

## What must stay true

- Only observations made here go into a town's log, and the newest totals replace the old: a find reported twice is one find.
- No foreknowledge. A new or reopened route waits a month for its first delivery; a December discovery cannot teach a neighbour that December. A town's own price is read at once, and its own log too.
- The choice of square reads only what is public: the surface, the logs, the cartage. Only the probe sees the seam (`survey_choices_see_reports_but_only_the_probe_sees_the_seam`).
- No random number is drawn, no fee is paid, nothing is built.
- The rule is fixed for a game (`AtStart::Whole`, `edits::fixed_by_game`). Off, `st.market_news` is None, merchants read the other town's current price, ideas read its current skill, and every square counts as proved; `market_news` is left out of the parameters' JSON.
- A save keeps the rule and the news with the rest of the state (`state_file.rs`), and a game opened goes on with them (`saved_opening_rule_survives_a_save_and_a_second_save`).

## What is wrong with it

A letter takes a month whether the towns are neighbours or at opposite ends of the land, and carrying news costs no work. A catchment stands in for charted ground, a find is public to all at once, and a well's oil or gas deeper than 150 m is never proved by a test, only where it shows. The meetings / 12 weight on skill is a guess.

**News travels at the speed of the road** comes with **Prices that ration**, piece 4 ([designs/market.md](../designs/market.md)). Surveys go to **Ores from the planet, and every ore dug from its deposit** and the finding of what is hidden in **The slice** ([designs/prospecting.md](../designs/prospecting.md)). Skill goes to **Who knows how: one number for all ideas**.
