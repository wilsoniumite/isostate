# Machines

The land's machines: pumps, wagonways, farm and quarry machinery, bought where they pay, standing for years, and better with every ton of steel poured. The code is `crates/isostate-core/src/machines.rs`; the machines that take tasks from hands are another rule, in [tasks.md](tasks.md).

## How it works

### The land's machines on the content's lines

Each is an `[[improvement]]` line in data/content.toml (`lines_of`): `known_by`, `lift` by sector, `buys` by good (a number or a name in `SETTINGS`), `adds`, `rides` (`"q"`, `"q - 1"`), `priced`. Six: pump and wagonway (mines, `priced = false`), farm machinery, quarry machinery (quarry, clay pit; `q - 1`), nitrogen, breeding. A line whose idea or good the content lacks is left out; a world's own line must resolve or is refused (`world_lines`). A sector's columns in `State::machine_stock` follow the lines' order, at most `SLOTS` 4.

1. **Quality** (`quality`): `(1 + Q / quality_Q0) ^ quality_b`, Q all the steel made by any method (`[land_machines]` `learns_on`), held under `ceiling`.
2. **Uses** (`uses`): a line counts in a town whose know of its idea is above 0.05. A machine's gain on a unit is the output's price (`econ::sector_revenue`, at `pexp`) times `boost / (1 + all boosts)`; an improvement's, `boost / (1 + boost)`. Cost is the line's goods. The share that buys rises from 0 where gain equals cost to 1 at `1 + adopt_span` times cost.
3. **Standing** (`end_month`, at the end of `econ::step_month`): each column moves `1 / life_months` of the way to know × share × the fill of the line's scarcest good. A town not founded holds -1 and starts from what it would keep; a new town copies its old market's shares (`new_towns`).
4. **The land's multiplier** (`econ::sector_tfp` then `machines::sector_tfp`): `tools_mult` × `(1 + Σ boost × standing)` for machines, × `Π (1 + boost × standing)` for improvements. Each farm that keeps a line up buys its goods for its own output (`own` in `sector_buys`). Pumps and wagonways are charged `input` on every unit where known. Other goods than the machines' (`land_goods`) go through `bought_more`.
5. **Inherited skill** (`inherit_skill`, from `firms::update_productivity`): a learned method starts from `inherit` of the skill of an earlier-found learned method of the same good.

### Nitrogen and breeding

Improvements of the ground, laid once the tree brings their ideas and goods. They multiply and ride no quality. Nitrogen: farms, lift 0.6, buys 0.03 fertiliser. Breeding: farms 0.5, pastures 0.4, buys 0.02 chemicals.

### The ceiling's ramp

`MachineParams::game()` sets `ramp` 0.1. `close_year`, at each year's turn, writes `machine_cap_lift = ramp × (next − ramp_from + 1)`, at most `ramp_top − quality_cap`: 4.1 in 1901, 9 from 1950. A stand-in for later generations the content lacks.

### The land's rungs

Under `machines.rungs` (off) the ceiling is the content's ladder in each town (`ladder::ceiling`): `1 + Σ (ceiling_r − ceiling_(r−1)) × know`. The ramp and `quality_cap` are not read. The three rungs are all 4, read from *Historical Statistics of the United States* (1975), series K 445-447, p. 500. A falling ladder is refused.

## Its numbers

All picked by hand except `quality_cap`.

| name | value | what it does |
|---|---|---|
| `adopt_span` | 6 | all buy at 7 times cost |
| `life_months` | 96 | a machine stands 8 years |
| `quality_Q0`, `quality_b` | 1,000,000; 0.6 | the steel curve |
| `quality_cap` | 4 | ceiling; K 445 gives 3.7 from 1800 to 1900 |
| `ramp`, `ramp_top`, `ramp_from` | 0.1; 9; 1901 | the ramp |
| `quarry_reach`, `quarry_input` | 1; 0.001 | quarry machinery |
| `inherit` | 0.5 | the heir's start |
| `pump_boost`, `pump_input` | 2; 0.0004 | pumps |
| `wagon_boost`, `wagon_input` | 0.6; 0.002 | wagonways (rails) |
| `farm_mach_boost`, `farm_mach_input` | 0.485; 0.0004 | farm machinery. The lift is read, the input picked: at the ceiling q = 4 a farm takes a quarter of the hand's hours an acre (K 445, as `quality_cap` reads it), and the same harvest on a quarter of the hours is 4^(1 − 0.2221) times a farm's make (Cobb-Douglas, the farm's land share from matter's rent), so the lift at q = 4 is 1.94, 0.485 a unit of q |
| `tools_boost`, `tools_scale` | 0.5; 0.01 | implements lift all land |

## What must stay true

- **Pumps and wagonways stay `priced = false`.** Priced, the collieries lay no first wagonways at a loss, nobody learns to roll rails, and no island gets a railway.
- **Quality counts all steel.** On the converter's alone, a converter found thirty years late left machines unimproved.
- **A farm buys for its own output.** Buying for the average farm asked for about half what equipped farms need.
- **Improvements multiply.** Added to farm machinery's 3.2 at the cap, nitrogen's 0.6 would lift a farm by a seventh.
- **A smaller `adopt_span` brings the machinery famine back**: a farm machine earns six or seven times its cost at usual prices and the engine works answer slowly.
- **Lines and sums keep their order.** Columns, `land_goods` and the ledger sums follow the content's order; reorder them and the golden hashes move. Facts find nitrogen and breeding by name (`column_named`).
- **A new town takes its old market's shares** before its first bids. Without it a pit was judged on pumps its district never had and opened on a credit thirty times the bar.
- **New towns' expected prices** come from their mother town (`prices::found_town`). Stale 1750 prices once made a town's farms hire thirty-five times its people.

## What is wrong with it

- The ramp is a date; the ladder read from history is flat at 4, so turning `rungs` on stops the farms' and pits' output a hand from 1900 to about 1950. Road: **No dates left in the rules**, and **Who knows how**. The cap itself is an artificial limit on learning.
- Machines are bought as a flow per unit of output, and no farm buys one outright. Road: **W3 and W4: plant at its real size**.
- Pumps and wagonways are bought whatever they cost; tools lift for nothing; every boost but farm machinery's is picked by hand. Farm machinery's lift is read at the ceiling alone: the line `boost × q` between q = 1 and 4 is a shape, not a reading. Improved husbandry lifts nothing (husbandry.md): its gain was fodder and stock, which wait for a farm that grows fodder.
- One good "rails": a steel rail counts as three at the mill, so it cheapens new track too. The converter's cheaper plant and thresholds (`content::machines_content`) are made up. Road: **Honest goods**.
