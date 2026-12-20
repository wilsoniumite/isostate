# Frontier: births that answer to free land, and hamlets

Where land is free a son can clear a farm of his own, so people marry younger and have more children, and a few hundred settlers make a town.

The rule is off on the settled start. The half-settled start, the game's own since 20 December 2026, and the landfall start turn it on (`FrontierParams::game()`, all three switches on; [landfall.md](landfall.md)); on the half-settled start the old country's land is counted as taken from the first year. The code is `frontier.rs`.

## How it works

1. **Land taken** (`frontier::claim`, with `claimed` on). Each year, before the shares, every cell remembers the most hands its land has had (`FrontierState::claimed`). While the cell's use is `land::USE_WILD`, that memory halves every `left_half_life` years, never below its hands now.
2. **A cell's free share** (`free_cell`): `clamp(1 - hands / full, 0, 1)`. The hands are `st.cell_labor`, or with `claimed` the larger of that and the memory (`taken`).
3. **A town's free share** (`free_shares`): over the cells of its market area (`st.catch`) that are land, below the mountains (`terrain < 3`) and fertile, each weighed by its fertility times `far::free_weight` ([far-cost.md](far-cost.md)): `(1 + c)^(-1/alpha)`, the farm's hiring factor under the far cost. Far land counts for less.
4. **The lift** (`frontier::year`, called from `peopling::growth` once a year): the free share times `min(1, land hands / all hands / farmers)`, the hands being last year's `st.ag_labor` and `st.ind_labor`. Kept in `st.frontier.free` and `st.frontier.lifted`.
5. **Births** (`ages.rs`, the births of each town): the natural fertility `R0` is multiplied by `1 + births * lifted` ([births.md](births.md)). Schooling's cut of births takes the lifted births down with the rest.
6. **Hamlets** (`district_free`, `founding_needs`, read by `peopling::candidates` and `peopling::found_towns`). A district whose fertile land is half free or more may become a town at `hamlet_people`, taking up to `hamlet_donor` of any one town's people, in place of `found_people` and `donor_max`. Every other test of a founding stands. The share is reckoned on the estimate and again on the real market area.

Off, `frontier::year` returns `None`, the lift is 1 and `founding_needs` hands back the people's own numbers.

## Its numbers

`FrontierParams` in `frontier.rs`. `Default` is off; `game()` turns on `enabled`, `hamlets` and `claimed`.

| name | value | what it does | where it comes from |
|---|---|---|---|
| `births` | 0.4 | births lifted by this much where all land is free: about seven children a woman against five | Franklin, *Observations concerning the Increase of Mankind* (1751); Yasuba (1962); Easterlin (1976); colonial births 45 to 55 a thousand; from memory |
| `full` | 10 | hands on a cell's land (4 km²) at which it counts as taken | picked by hand: about the settled start's farming in 1750 |
| `farmers` | 0.5 | share of a town's hands on the land at which the lift is whole | picked by hand: about the first town's share in its first years; history's colonies were nine in ten farmers |
| `hamlet_people` | 500 | people a free district needs to be a town | a New England township of fifty or sixty families; colonial market towns of a few hundred to two thousand; from memory |
| `hamlet_donor` | 0.5 | most of one town's people a hamlet may take | picked by hand |
| `left_half_life` | 30 years | land gone wild forgets its hands at this half-life | a generation, picked by hand |

Behind `births`: colonies with land to spare grew 2.5 to 3 per cent a year by their own births (French Canada about 10,000 in the 1680s to about 70,000 by 1760, Charbonneau and others), England 0.5 to 1 per cent (Wrigley and Schofield, 1981). Children per woman fell as the land filled (Yasuba; Easterlin).

## What must stay true

- **Off is off.** With the rule off, nothing here runs and the settled start is the same to the bit. `params.json` does not name `frontier` while it is at its default (`tests/landfall.rs`, `the_settled_island_is_the_game_as_it_was`).
- **Shares lie in 0 to 1** (`tests/landfall.rs` checks `free` and `lifted`).
- **Land once taken stays taken** until it goes wild (`tests/landfall.rs`, `land_once_taken_stays_taken_until_it_goes_wild`). Without `claimed`, land counts as free again when machines take the hands off the farms in the twentieth century, and the frontier's births come back a century after the frontier closed. A farm worked by one man and a machine is not land a son can clear.
- **"Left" is read from the land's use, never from its hands.** Most cells that lose their hands become streets, works or farms worked by machines; few go wild.
- **The lift is weighed by the farm families' share.** Without it, births stayed lifted into the twenty-first century in towns of works and shops round thinly farmed country.
- **`tests/births.rs`** writes the lift into its formula as `1 + births * lifted`. Change both together.
- **Kept in a save.** A save is the whole state (`state_file.rs`), the memory of land taken with it.
- **It stays off on the settled start.** That start carries no claims, so about half its land would count as free in 1750.

## What is wrong with it

- Free land is measured by the hands on it. Every cell with a path joins a market from the first year, so land counts as partly free long after it is thinly farmed all over. The measure says more about a market's reach than about settlement.
- `claimed` reads a cell's best year. A cell's hands wander with its market, so the most it ever had is more than it held for long.
- `full` is one number for all land and all centuries, and with `farmers` a judgement. Better farming means a cell holds more people, so later free land is less free than this says.
- The start sets the rule: one start has it and the other does not.

What replaces it on [ROADMAP.md](../ROADMAP.md): **Towns by cause** ([regions.md](../designs/regions.md), "Towns by cause") founds a market wherever the carting it saves pays, with no hamlet's special size. Charted land ([prospecting.md](../designs/prospecting.md), under "The slice") gives free land a meaning: farms and free land stand only on charted ground.
