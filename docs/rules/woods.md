# Woods

The woods are a stock on every cell that the woodmen cut, clearing takes, and nature grows back, faster where the forester's craft is known.

The stock lives in `land.rs` and `econ.rs`; the craft and the records in `woods.rs`. `woods.enabled` is on in the game.

## How it works

1. **The stock.** `State::cover[c]` is what stands on cell c, from 0 to `World::forest_pot[c]` (0 to 1, what the ground could carry). A run starts from `World::forest0`, the potential less 0.85 of it on land the start has cleared (`sim.rs`).
2. **The woodmen read it.** The forestry sector's field is the cover, not a fixed field of the world (`land::sector_fields`, `econ.rs`).
3. **The month's cut** (`econ.rs`, "forests are depleted by harvesting"): each forestry plot takes `Y / (forest_capacity * max(lam, 0.05))` off its cell's cover, `Y` its output and `lam` its share of the cell.
4. **The year's growth** (`land::update_land_use`, after the land's shares are set): on a cell with woods or wild land, the cover grows by `regrow * cv * (1 - cv / pot) + 0.01 * (pot - cv)`, capped at `pot`. `regrow` is `woods::regrow`: `forest_regrow`, times `1 + (woods.regrow - 1) * know` where the cell's market town knows managed woodland by `know` (0 to 1).
5. **Clearing** (the same step): when the woods' and wild share of a cell falls, the cover on the land lost is cleared. It yields `clearing_timber` timber a unit into the market town's stock, booked as made (`accounts::note_cleared`). No timber comes from cells outside any market.
6. **Woods that go.** Where woods and wild hold 0.02 of a cell or less, the cover halves each year, or goes to nothing on a cell taken (a town's, a works', derelict, or outside any market).
7. **The craft.** `managed_woodland` is an idea of stage 6 of the tree (`data/content.toml`). It is found as every idea is (`tech::discovery`): in the game once the island has cut 530 years of its timber of 1750, what the woods of planets 1 to 3's settled starts held (crates/isostate-matter/data/choices.toml, `[[idea]]`; the tests' thirty goods keep the tree's 40 million loads), at `discovery_rate` (0.18) a year, with numbers of its own (`rng::idea_stream`). A town drawn by how much timber it handles knows it at 0.25, and it spreads along the roads (`tech::diffusion`). Off, it is never sought (`woods::sought`).
8. **Records.** Every month the observer keeps `woods_cover` (`woods::cover`: what stands on woodland and wild land over what it could carry, each cell weighed by that share) and `timber_in_wages` (timber's price in months of the average wage), in `woods::record_month`. A square's card in the inspector shows its cover and how far its town knows the craft (`woods::known_at`).
9. **By hand.** The brush (`edits::Ground::Timber`) sets the cover between months, making no timber.

The cover is read too by `highways::cell_cost` (thick woods with no road cost a quarter more to cross), `far::yields` and the record's woods (`record.rs`).

## Its numbers

| name | value | what it does | where it comes from |
|---|---|---|---|
| `forest_capacity` | 1,635,448.27586 | loads of timber a full stand on a whole cell holds | loads of 18.1 kg, the Matter timber card |
| `forest_regrow` | 0.12 a year | the logistic growth rate of what stands | picked by hand |
| drift | 0.01 a year | `0.01 * (pot - cv)`, so a cleared wood comes back | picked by hand, in `land.rs` |
| `clearing_timber` | 3000 | timber a unit of cover cleared yields, once | picked by hand |
| `woods.regrow` | 3 | times as fast where the whole town knows the craft | planted woods yield several times what wild woods do; tried by hand |
| `uses`, in the game | timber, history's year 1600 | found once timber is cut in the region, its year long past (designs/schedule.md); the woods' 530 years of 1750's cutting went on 19 December 2026 | read: managed coppice and sown woods long before 1750 (`abroad_history.toml`, managed_woodland; choices.toml, `[[idea]]`) |
| `discover`, the tests' thirty goods | timber 40,000,000 | timber made since the start | picked by hand |
| `found_after` | 1895 | not laid: `tree.causes` drops every floor | |

`forest_capacity` has twelve figures because `params.json` keeps twelve and the rules must read back as written.

## What must stay true

- **Off is off.** With `woods.enabled` false the craft is never sought and the woods grow at `forest_regrow`. `params.json` does not name `woods` while it is at its default (`tests/woods.rs`).
- **The craft draws its own numbers.** Under `tree.causes` every idea has its own stream, so finding managed woodland moves no other idea's year.
- **`run.bin` lists every idea in the content.** Managed woodland is in stage 6 whether its rule is on or off, so the record moves with the content even when the economy does not.
- **`woods::regrow` is `forest_regrow * (1 + 2 * know)`** at the game's numbers, cell by cell (`tests/woods.rs`). Both series are kept every month, cover in (0, 1] and timber's price positive and finite.
- **Clearing is booked.** Timber from cleared land enters a town's stock without a woodman, so `accounts::note_cleared` must book it as made, or the accounts' goods do not tie.
- **Without the craft the woods run out.** With regrowth fixed they were cut faster than they grew from about 1950, timber rose from a fifth of a month's wage to six, and every works with timber in its plant grew dear.

## What is wrong with it

- **The craft is found on a clock of timber made, never on dear timber.** The tree cannot see a price, nor the woods: the 530 years are the median settled start's woods, so a colony, whose woods hold thousands of years of its first cutting, learns the craft before its woods run short (1816 to 1846 on planets 1 to 3), and the settled starts from 1942 to 1975.
- **A craft, not an industry.** Nobody plants a wood because timber pays. The craft only makes woods grow faster, and the woodmen cut what the price bids, not what grows back.
- **Knowledge acts at once.** A town that knows the craft has every wood of its market area managed from that year, as if replanted overnight.
- **Timber is still in the plant** of later works, so the cut outgrows the woods even with the craft.
- **The woodmen count as hands on the land**, so managed woods hold the land's share of hands up.

What replaces it on [ROADMAP.md](../ROADMAP.md): **Who knows how: one number for all ideas** ([goods.md](../designs/goods.md), 6) finds the craft by work done near it, with no threshold of its own. **Prices that ration** and **W3 and W4** (plant at its real size, savings and one rate of interest; [works.md](../designs/works.md)) let a forester plant when timber pays, and put the right amount of timber in a works' plant.
