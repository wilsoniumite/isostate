# Harvest: good years and bad

The weather: each year the land gives a little more or less than anyone planned for, the whole country together and one valley apart from the next.

## How it works

The code is `harvest.rs`, under `P.harvest` (on in the game; off, nothing is drawn, kept, told or written).

1. **The draw** (`harvest::yearly`, from `sim::yearly`). At the end of each year the coming year's weather is drawn from its own stream (`Rngs::harvest`): one normal number `z` for the island and a smooth field for its districts, mean 0 and spread 1 across the land, alike over about `reach` cells (`district_field`). Each land cell's multiplier is log-normal with mean one, `exp(share x shock - share^2 x var / 2)`, `shock = island_sd x z + district_sd x field`, so an average year is what the land bids expect. The warm-up years have no weather.
2. **Who feels it** (`feeling`). Sectors that till (their card's `field`) feel all of it, sectors that graze `pasture` of it, the woods `woods` of it, quarries, pits and mines none.
3. **Half is seen** (`harvest::foreseen`, in `econ::step_month` before hiring). Each land unit's worth of a hand is scaled by its multiplier to the power `foreseen`: a thin crop standing wants fewer reapers, and the wage feels a bad year.
4. **The crop** (`harvest::brought_in`, after the hands are hired and the machines asked for). Each farm and pasture unit's yield is times its multiplier. The landlord, who takes what is left after wages and carting, carries the difference; in a bad year the rent of poor land can go below nothing.
5. **The books** (`harvest::yearly`, next turn). The year's factors move to `harvest_year` and `harvest_town` (each town's mean over its farmland, weighted by share times fertility), which the record (`town_harvest`, `harvest`) and the viewer read, and the news is written (`news`).
6. **Land** is priced on the rent it paid, as the weather left it (`families::land_price`: `years_purchase` times last year's rent, never under the floor).
7. **By hand** (`harvest::by_hand`, the sandbox's edit) scales the rest of the year's multipliers on one town's land or the island's, by `factor` to each sector's share.

The rest follows through the markets: less grain, thinner stocks, a dearer price, a lower real wage, and where shelves empty the kitchens go short ([engel.md](engel.md)).

The news: a poor or bumper harvest past `news_z` island deviations; "Three lean years" when the third year running is `LEAN_Z` deviations short and the one before was not; one district's failure, `news_local_z` district deviations below both the country and an ordinary year, in a year when the country's harvest is not news; a dearth when grain's yearly price stands `dearth_rise` above its trend (the mean of the five years before, carried forward three years at the drift of the last twenty), at most once in `DEARTH_QUIET` years. Each item says why it is news (`chronicle::why`).

## Its numbers

| Name | Value | What it does | From |
|---|---|---|---|
| `island_sd` | 0.05 | spread of the island's part, in logs | picked by hand (the cycles probe asked for about five per cent) |
| `district_sd` | 0.05 | spread of the district part | picked by hand |
| `reach` | 30 cells | how far a district's weather is alike | picked by hand |
| `pasture` | 0.4 | share pastures feel | picked by hand (flocks carry over and move) |
| `woods` | 0 | share woods feel | picked by hand |
| `foreseen` | 0.5 | share seen when hiring; held to 0..1 | picked by hand: about half a farm's year (reaping, threshing, carting) comes after the crop shows |
| `news_z`, `news_local_z` | 1.8, 2.3 | deviations that are news | picked by hand |
| `dearth_rise` | 0.15 | rise over trend that is a dearth | picked by hand: one and a half times grain's usual yearly move |
| `LEAN_Z`, `LEAN_YEARS`, `DEARTH_QUIET` | 0.5, 3, 3 | the lean run and the dearth's quiet | picked by hand |

## What must stay true

- The draws come in the same order whatever the sizes, so a sweep over `island_sd` compares the same weather at other strengths (`tests/harvest.rs`).
- With `foreseen` 0 a month with weather and one without hire the same hands at the same wage to the bit; only the crop differs, by its cell's multiplier.
- No money is made or lost by the weather, seen or unseen (`tests/harvest.rs`, `money.rs`).
- `foreseen` is clamped to 0..1. Above 1 a farm hires for a better crop than the year brings: at 2, with shocks of 0.3, the island's money ran out by 1830.
- `by_hand` writes the weighted mean a second time and never touches `draw`, so the draw cannot change by a bit.
- Do not add back to the rent the crop the weather took. With half the weather foreseen, fewer hands were hired and grain sold dearer, which together make up nearly all of it: adding it back counted the loss twice, and land was priced well above an average year's worth after a bad one. If `foreseen` goes to 0, or grain's price answers a short year more sharply, the rent as paid is off again and the land's price wants looking at.
- A town with no farmland takes the weather at its own door; the country's figure lies among the towns'.

## What is wrong with it

The weather is a random number, not the climate of the planet the land is cut from, and the island has no seasons: a bad year is twelve equally short months, known in part from the first. Its sizes are picked by hand. Grain's price may answer a short year too weakly (historically ten per cent less grain was about thirty per cent dearer); not measured on this game. It is replaced by **Crops from the climate, and fish** ([designs/goods.md](../designs/goods.md), 5) and, for dry years, **Water: irrigation, reservoirs, dams**.
