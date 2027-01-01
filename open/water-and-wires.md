# Water, gas and current

Floods, walls, wells, dams, mains and wires (`building`, `state`, `works`).

* **Water works that pump by current get little of it, and people still fetch half their water by the pail** | `state/chores.rs`, `asked`, `could` | broken | `iso-run water`, 1900, planets 5 and 7 | great_works
* **A flood does nothing to a farmhouse, and no net of gas or current reaches one** | `building/walls.rs`; `building/nets.rs`, `fronts` | not there yet | read in the code | own_roof
* **Works, shops and farms buy gas and current wherever their town has any; only homes are held to the net** | `building/nets.rs`; `people/town.rs`, `joined` | not there yet | read in the code | water_and_wires
* **No company has been seen to build a power dam; where one would pay the town has a third to half of the coin** | `works/water.rs`, `valley`, `fall_for` | not there yet | `iso-run water --current`, 1950, three grounds | great_works
* **No water works has a wheel in the river: its sum has `river_kw` at nought** | `state/chores.rs`, `run_without` | not there yet | read in the code | great_works
* **Floods are remembered by a sum of their own and not by `judging`** | `building/walls.rs`, `Remembered` | small | read in the code | learned_losses
* **A tram or an electric train whose town has no current goes on running: what does not keep is asked for at the market, and nobody looks whether it came** | `trade/carrier.rs`, `used_up` | small | read in the code | water_and_wires
* **Each stretch of river asks for its own wall, so two may close round one village** | `building/walls.rs`, `Place` | small | read in the code | water_and_wires
* **Fields count as flooded by the mean slope of a tract; houses and picture go by the ground itself** | `fields/rivers.rs`, `drown_fields` | small | read in the code | water_and_wires
* **What a flooded hectare was worth is what its farmer last hoped for, so a price that ran away raises walls** | `fields/rivers.rs`, `drown_fields` | small | read in the code | water_and_wires
* **A village well never runs dry, and how many houses draw from it is asked once** | `building/wells.rs`, `mind_wells` | small | read in the code | water_rest
* **Springs give a town the same everywhere, in a desert as on chalk** | `cost/given.rs`, `WELLS_M3_S` | small | read in the code | water_rest
* **A town's lake lets down the same all through the dry months and is never found empty** | `cost/drinks.rs`:44 | small | read in the code | water_rest
* **Homes join a pipe or a wire over 8 years and founders reckon with 5, and neither follows the S of other new things** | `people/using.rs`, `JOINS_YEARS`; `works/demand.rs`, `FILLS` | small | read in the code | read-parts
