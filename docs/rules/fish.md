# Fish

Fish are caught from boats within a day's row or sail of a shore or a bank, and the water holds only so many: a water fished too hard gives less the year after. Goods.md, piece 5.

The rule lives in `fish.rs`; the boats are worked as the mines are, in `mines.rs`. It is on in the game wherever the content has a sector whose field is `fish` (the export's `fishery`).

## How it works

1. **What the water holds** (`fish::field`, laid with the land in `landcells::make_world_in`). The open sea and the lakes within `BOAT_REACH` squares of the shore are shared out, square by square outward from the shore, to the land square nearest each (the first in map order winning a tie). A river square holds its own channel, `RIVER_WIDTH_M * sqrt(Q)` metres wide over the square's 2 km, `Q` its mean flow. The sea holds `SEA_T_KM2` tonnes a square kilometre unfished, a lake or a river `RIVER_T_KM2`. `World::fish[c]` is land square c's tonnes against `FULL_T`, a straight shore's.
2. **The boats are a mine.** The `fishery` sector digs, as a mine (its card's `mine`, `digs`): a landing stands on a square with fish, leases the fish squares within `mines.reach`, is opened where its catch would pay the mines' `open_at`, and its hands share themselves among its squares as a working's do ([mines.md](mines.md)). It takes the surface its hands need, not the ground.
3. **The richness its hands meet** on a square is its field times the share of its stock left (`fish::rich`), where a mine's is its deposit worn by what was dug. So a landing's catch falls as its water is fished down.
4. **The year** (`mines::close_books`, before the year's review): each square's catch, from its landing's output by its share, is taken off its stock, and the stock grows back as Schaefer's does: `s + REGROW * s * (1 - s) - caught / unfished`, never below `LEAST_STOCK` nor above 1 (`fish::year`). A water fished to half its stock gives the most it can year on year, `REGROW / 4` of what it holds unfished.
5. **Where it is not.** A region with no water holding fish does not make fish (`mines::makeable`, `prices::priced`).

`State::fish_stock` keeps each square's share left; it is made at 1 with the first year's books.

## Its numbers

The sea's stock, its growth and the hours of the catch are read from sources; the rest are estimates.

| name | value | what it does |
|---|---|---|
| `BOAT_REACH` | 5 squares, 10 km | the sea a shore's boats fish |
| `SEA_T_KM2` | 48 t a km² | fish the sea's shallows hold unfished: the North Sea's catch of 1995, 3.5 Mt over 570,000 km² (Wikipedia, "North Sea"), 6.1 t a km² a year, taken as its most, `REGROW / 4` of the stock |
| `RIVER_T_KM2` | 30 t a km² | fish a lake or a river holds unfished (an estimate) |
| `RIVER_WIDTH_M` | 4 √Q m | a river's width (Leopold and Maddock's form, 1953; the factor by hand) |
| `REGROW` | 0.51 a year | how fast a thin stock grows back (Schaefer's r): FishBase's prior for the Atlantic cod, 0.34 to 0.76 |
| `LEAST_STOCK` | 0.02 | the share no fishing takes (an estimate) |
| hours a kilogram | 0.2 | matter's row, "catch fish from boats off a shore or a bank" (`living.rs`): a Dutch herring buss of about 24 men reckoned at 100 t a summer of four months (Gentleman, 1614, in Wikipedia's "Herring buss") |
| Mcal a load | 12.67 | fresh whole fish, 0.7 Mcal a kg (`choices.toml`, `[food]`) |

## What must stay true

- A water fished at half its stock with `REGROW / 4` of what it holds keeps its stock; fished harder it falls, and left alone it grows back (`fish::tests`).
- The sea within reach is shared out, every square to one shore square: the fields sum to the water's tonnes (`fish::tests`).

## What is wrong with it

- The reach, the rivers' and lakes' stock and the least stock are estimates; the sea's stock rests on a catch of 1995, fished harder than the sea could bear, and the hours on a herring buss's reckoning, not its books.
- A landing is drawn as its boats, a boat for each four hands up to four, sailing a loop off its square (the viewer's `boats.rs`); a landing on a river or a lake with no open water near draws nothing.
- The sea beyond a day's row is never fished: the steam trawler and the drifter that went to the Dogger Bank are not in the game.
- Fish caught in the sea and on a lake count alike, and the river's fish do not swim.
