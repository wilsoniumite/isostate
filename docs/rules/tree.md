# Tree

What can be made, of what, and how an island comes to know it: the goods, methods and ideas the run is played on, laid from files, found by their causes.

## How it works

1. **Stage 0.** `content::default_content` reads stage 0 of `data/content.toml` (`tree::content_of`), adds the machines' changes (`machines_content`) and the classes of task.
2. **The tree's stages.** `tree::content(P, C)` lays every entry of the same file with a stage from 1 to `P.tree.stage` over it (`lay_all`, `lay_raw`). An entry whose name is already there changes only the keys it writes; a table it writes (`inputs`, `capital`, `discover`) replaces the old one whole. A new name goes after the old ones. A good of a later stage does not exist, and an input, a line of plant or a threshold that names it is dropped without complaint.
3. **The Matter world.** With `stage` at `GAME_STAGE` (6), `tree.causes` on and no `world` named, `data/matter/content.toml` is laid last as a world, with Matter's own tables of tasks and its goods' groups, over a `tree.file` and a `leave_out` as over the tree built in. This is the game's content, about 300 goods. A `tree.world` file named is laid there instead, since one world is laid. The world may lay over an idea of the tree as over a method: medicine's three take their parents from it and lose the tree's thresholds ([people.md](people.md)); while the people are not played, or an idea of medicine is left out, the world's word on it is not laid either.
4. **Ideas by their causes** (`tree.causes`, on in the game). Every `found_after` is left unlaid, so no idea has a year before which it cannot be found. The entries marked `causes = true` are laid: each machine for tasks waits on an idea (one of its own name where it names none, `tasks::table_from`), and the canal is an idea. An idea whose parent (`needs`) the content lacks is dropped, and so on down.
5. **Finding** (`tech::discovery`, each year). Progress is the least over an idea's goods of what the island has made since the start over what the idea asks (`made_for`; a head of the people where `per_head`). Under `tree.causes` the chance (`tech::chance`) is nought below 1 and `discovery_rate` at or above it. An idea with parents waits until all are known (`parent_known`); one with parents and no goods counts as progress 1. Each idea draws from its own stream (`rng::idea_stream`), so one find never moves another's draws. The finding town is drawn by what it makes of the idea's goods, and starts knowing it at 0.25.
6. **Goods that begin later.** A good with `begins = "<idea>"` is `Begins::Idea`; it has begun once that idea is known (`Content::good_begun`). `shop_when_known` keeps it out of the households' and landlords' baskets until then (`household_props`, `household_servers`).
7. **Sums over the goods** are taken in the goods' order, one term at a time (`Content::sum_goods`, `sum_goods_of`, `sum_methods_of`, `util::sum_in_order`).
8. **Plant waits** (`econ::step_month`, `tree::plant_waits`, `served_first`). Where a market is short, the day's trade (households, the works' inputs and fuel, the land's machines) is served first; orders for plant and for railway and canal materials share what is left. Only with a stage laid.
9. **What the engine reads off the cards:** `decay` and `stock0` (`tree::decay`, `stock0`), a logit width per need (`theta`, `widths`), `traded = false` for goods made where used (`traded_goods`), `stock_months` (`price_gap`), `seed = true` for the trades open in 1750 (`seed_plan`), and the observer's share groups (`share_groups`, `crossings`).

## Its numbers

| name | value | what it does | from |
|---|---|---|---|
| `tree.stage` | 6 (`GAME_STAGE`) | the highest stage laid; stages 2 to 5 have no entries | picked by hand |
| `tree.causes` | on (params.rs) | ideas by causes, and the Matter world | picked by hand |
| `tree.canal_stone` | 0.35 | share of `canals.discover_stone` the old canal survey waits on with a stage laid | read off the 30-goods island's stone |
| `tree.file`, `world`, `leave_out` | empty | another content's stages; a world's file; entries taken out by name | |
| `discovery_rate` | 0.18 a year | the chance once every threshold is met; a mean wait of 5.6 years | picked by hand |
| starting know | 0.25 | what the finding town knows of a new idea | picked by hand |
| thresholds (`discover`) | per idea | what must be made first | Matter's are first estimates (data/matter/README.md) |

## What must stay true

- **Naming a `tree.world` lays it in place of the Matter world; turning `tree.causes` off drops the Matter world** and plays the thirty goods of `data/content.toml`. The tests play it (`params::test_params`, `tree::test_content`).
- `stage`, `file`, `leave_out`, `world` and `causes` are fixed at the start (`AtStart`). A content that already carries the tree is not laid again, and a `causes` or `rungs` that disagrees with it is refused by name, as is a world with `stage = 0`. A name in `leave_out` that is not in stages 1 and on is refused.
- Anyone who keeps a content beside the run must ask for the laid one (`sim.content`, or `tree::content`). `tree::content` ends with `files`: one output for each method and sector unless `joint` is on, and the world makes every field a sector works.
- `tests/tree.rs` holds that stage 0 lays nothing and that the one file lays as the two it was cut from (`the_one_file_lays_as_the_two_it_was_made_of`): every entry of `data/content.toml` must say its stage.
- **A term of nothing must move no sum.** The old pairwise order rounded in rows of eight, so three goods of nothing that took 29 goods to 32 moved every sum in its last digit and the run from 1750. Never take a sum over goods or methods in numpy's order (`pairwise_sum_by`) again; `a_term_of_nothing_moves_no_sum_wherever_it_stands` holds the case.
- **A site's typical good** (`edits::market_depth`) is the median over the goods with no `begins`. Counted over all goods, one new good moved the median's place (and, while the great families played, made one found another works in 1763).
- **Nothing may be read by a good's place.** Decay and opening stock were once tables by place, and a good written among the first sixteen shifted every row. Each good carries its own on its card now.
- `begins` takes an idea's name only; a year is refused. `shop_when_known` needs `begins`, and each need must keep another supplier at the opening, or the content is refused (`shopping_cannot_wait_for_the_only_way_to_meet_a_need`).
- A good that does not keep (`stock_months = 0`, electricity) loses what is left at the month's end; its price moves on `(asked - made) / max(asked, made)`, since a stock rule would settle only where a quarter is lost. The books count the loss as spoiled (`month_loss`).
- `opens_dear` is read by nothing since 18 December 2026: a good nobody can make has no price ([prices.md](prices.md), "No price without a maker"), so it is no fuel or choice of anybody's, and it opens at its maker's cost the month it can be made.
- Under plant waits the price still answers to everything asked, the waiting orders too. `served_first`'s test holds that nobody gets more than the market has.
- The record writes `begins` for a later good only; the viewer lists a good from the month any of it is first made (`replay::begun`), since the record keeps the idea's name and not its year.
- To find where two runs part, `probe` in `tests/new_good.rs` (ignored, run by name) steps two islands together and names the first month and field that differ.

## What is wrong with it

- The game's content is a world laid over a thirty-goods tree laid over a sixteen-goods port. The stages (0, 1, 6) are the order things were written, not anything in the world, and much of the lower layers is overwritten by Matter. ROADMAP "World": honest goods, one command, real names.
- Each idea has thresholds of its own, set by hand. ROADMAP "World": who knows how, one number for all ideas.
- The calendar is still in the code for the tests' content: `found_after`, `tech::sought_from` and the old chance `p^4 / (1 + p^4)`. `canal_stone`, `canal_clock` and the canal's own survey run only with `tree.causes` off, so never in the game. The tool that fitted the thresholds from a sweep went with the sweep (`crates/isostate-core/tools/tree_fit.py` at the tag v0.6.0). ROADMAP 3: no dates left in the rules.
- `crates/isostate-matter/data/abroad_history.toml` (history's year of first use for each idea) is read only by the Matter crate's `era.rungs`; the core reads no table of years abroad.
