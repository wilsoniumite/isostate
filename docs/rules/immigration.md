# Settlers from abroad

People who come to the island by ship, drawn by how much better a port lives than the country they leave.

## How it works

The code is `immigration.rs`. The switch is `immigration.enabled`: off by default, on with the landfall start ([landfall.md](landfall.md)), which uses `ImmigrationParams::game()` (on, with `shun_hungry`). It is a switch of the Rules tab (`Rule::SWITCH`). Once a year `peopling::growth` calls `immigration::year`, after those who took ship in a hungry year and before the rows make the year's births and deaths ([people.md](people.md)).

1. **The ports.** Every active town on the coast with people.
2. **Hungry ports.** With `shun_hungry`, a town whose worst month's food (`food_min_acc`) fell under `people::FAMINE_LINE`, 0.82, is marked hungry this year. A port is passed by this year and the `shun_years − 1` after (`immigration::shunned`). Only famine counts: a port short of food but above the line still draws settlers.
3. **The living abroad.** `immigration::abroad(P, year)` is `abroad` until `abroad_from`, then grows `abroad_growth` a year.
4. **The pull.** `clamp(here / abroad − 1, 0, 1)`: nothing where a port lives no better than abroad, full where it lives twice as well. `here` is the port's baskets a head `y`, read like for like (below).
5. **The settlers.** `pull × (ships × port's people / all ports' people + rate × port's people)`, at most `max_share` of the port's people. They are added to the port's growth rate `g`.
6. **Their ages.** `ages::came` hands them to the rows at the ages of `AGES`, with the schooling a living abroad buys. The women among them count in that year's births.
7. **What is kept.** `State::immigration`: this year's settlers by town, settlers by year, the total, the last hungry year of each town, and the ports passed by each year.
8. **The news.** The first ship, and any year whose settlers are one in a hundred of the island, with a reason from `chronicle::why`.

They bring no money. Every purse is the island's, and the monthly check of the money is untouched.

### Like for like

`abroad`'s 1.5 means a living a head in a country where about one in two works (it was set so; since 18 December 2026 a hand is a man's year of work, and an old country counts about 0.4 hands a head, [hands.md](hands.md)). A young colony has fewer hands a head, being full of children, so its income a head is low while a hand there earns well. A family deciding whether to sail does not take on the colony's children. So the pull reads the port's baskets a hand times an old country's hands a head: `y × old × people / hands`, where `old` is `who_works::old_country`, the stationary people at a bare living counted by the rule of who works, with the school a bare living buys and no university or pension. It is computed, so `abroad` keeps the meaning it was set with.

## Its numbers

| name | value | what it does | where it comes from |
|---|---|---|---|
| `abroad` | 1.5 baskets a head | the living abroad until 1820 | what the settled island lives on in 1750: the settlers' old country is the island's own |
| `abroad_from` | 1820 | the year the living abroad starts to grow | western Europe's income a head grew about 0.15% a year before 1820, taken as standing still (Maddison's tables, from memory) |
| `abroad_growth` | 0.01 a year | its growth after | the same tables after 1820, a doubling in about seventy years (from memory) |
| `ships` | 400 a year | settlers at full pull, whatever the colony's size | a ship or two a year of some two hundred souls; picked by hand |
| `rate` | 0.015 of a port's people | settlers at full pull who follow kin | the United States in its heaviest decades, the 1850s and 1900s, about one in seventy-five a year (from memory) |
| `max_share` | 0.05 of a port's people | the most a port takes in a year | what a town can house; picked by hand |
| `shun_years` | 5, the hungry year counted | how long ships stay away | how long word of a hungry colony was believed at home; a guess |
| `AGES` | two in three 15 to 34, a fifth under 15 | the settlers' ages by five-year group | those who landed in America in the nineteenth century (from memory) |
| news line | 1% of the island | a year's settlers worth telling | picked by hand |

## What must stay true

- Off, nothing runs and `State::immigration` stays empty: no settlers, no years, no news (`tests/landfall.rs`, `with_immigration_off_nobody_comes`).
- The settlers enter the rows of ages, so the rows add up to the towns' people every year (`a_landfall_run_settles_its_people_and_its_settlers_by_age`).
- A port hungry in 1761 takes nobody in 1761 to 1765 and takes settlers again in 1766; food at 0.9 is not hungry; with `shun_hungry` off a hungry port still draws them (`no_settlers_to_a_hungry_port`).
- The living abroad stands still to `abroad_from` and doubles in about seventy years after; `AGES` sums to one (`the_living_abroad_stands_still_and_then_grows`).
- The hungry towns are marked before the ports are read, so a port's own famine of this year counts this year.
- Read a head instead of like for like, a colony full of children draws too few settlers in its first decades for what a hand there earns.

## What is wrong with it

- **The old country is held at a bare living's shape for the whole run.** Late in the run the colony's hands a head fall with school, pensions and age, as a rich old country's would, but `old` does not. So after 1950 the pull reads the colony better off than a head-for-head reading would, and more settlers come.
- **The living abroad is a dated line.** It should be abroad's own people and income, a cause and not a year. That is "No dates left in the rules" ([ROADMAP.md](../ROADMAP.md), section 3), and in full "trade with other regions", after 1.0.
- **Nobody leaves for a richer abroad.** People go only after a hungry year. A door abroad that people pass both ways by the gap in living is to replace this pull.
- **Settlers stop at the port.** A colony's settlers went straight to the land; here they reach it only by the island's migration and the districts the towns take.
- **`y` is baskets of the island's own goods.** After 1900 the island's basket is not the basket of 1750, so a living here and abroad are not comparable in any careful sense.
