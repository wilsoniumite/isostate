# The picture, and the planet under it

What is drawn wrongly, slowly or not at all (`scene`, `draw`, `drawn`, `sound`), and how the planet comes out (`planet`).

* **A built quay is drawn as a paved yard behind the beach: no wall in the water, no crane, no ship** | `scene/things/stations.rs`, `harbour`, `water_side` | broken | pictures of Dunerwood and Eelbridge, 25 December | great_works
* **A straight line runs through a large city where one size of patch meets the next** | `scene/things/afar.rs`, the roofs | broken | 300,000 people in 2040, from 8 and 15 km, without leaves | town_look
* **A picture costs some two fifths more while the eye moves, and one in twenty takes 25 ms** | `draw/patches.rs`; `draw/lists.rs` | hard ground | `iso-run view --flight`, the largest town | drawn_rest
* **A great turn of the wheel in 1950 shows large coarse houses for up to a second** | `scene/stage/tree.rs` | hard ground | `iso-run view --script`, `looks/the_eye_moves.txt`; a patch is 4 MB | pop_in
* **A patch of 8 km takes 130 ms to be made in 1750 and 330 in 1950, five times one of 16 km** | `scene/stage.rs` | hard ground | `iso-run view --flight` | pop_in
* **While the calendar runs, 110 to 220 of 325 patches over a valley are laid anew every day** | `scene/things.rs`, `changed` | hard ground | a still camera; tonnes, shops, hands and herds move a step | field_work
* **The land is too low: 217 m on the mean for the Earth's 376, and 1 in 100 over 2,000 m for 6** | `planet/crust.rs` | hard ground | planets 1 to 16; a guess: the sea floor grows too old, so few arcs add land | sourced_numbers
* **A rope slope shows its engine house, and no rope and no wagon that hangs on one** | `scene/things/bridges.rs`, `helpers` | not there yet | read in the code | ways_rest
* **The wells of an old country are in a list and not on the land, so nobody sees them** | `building/wells.rs`, `have` | not there yet | read in the code | water_rest
* **Buses are not drawn in the streets of a town** | `Board::buses` has no reader in `scene` | not there yet | read in the code | water_rest
* **Nobody is seen shearing, hedging, spreading dung or picking fruit, and milking is one line of cows** | `fields/afield.rs`; `scene/fields/work.rs` | not there yet | read; wool comes in all the year | field_work
* **Nobody is seen ploughing ahead of the sowing, though farms do it for 120 days** | `fields/afield.rs` | not there yet | read; `OPENS_AHEAD` | harvests
* **No farm machine later than horses was seen in a game that came there by itself** | `iso-run view --as-if` | not there yet | only by `--as-if 1965,combine,sprayer` | field_work
* **Nobody drives on a slip road: cars follow the links of the ways and cross in the node** | `scene/things/traffic.rs` | not there yet | read in the code | drawn_rest
* **A glacier lies on its bed like a cloth, and its tongue has no thickness** | `scene/ground/zones.rs`, `iced` | not there yet | seen | drawn_rest
* **A canyon needs a planet at full size, and planet 7 has only pieces of one or two km** | `planet/wear.rs` | not there yet | `iso-run look --counts`; tablelands with one deep river are made by no rule | drawn_rest
* **The belt of flats between towers and terraces is thin, and two guesses say how broad it is** | `TOWN_TRIPS`, `CUSTOM_HOURS` | guess | `iso-run view --town`, 1950: 60 blocks in 300,000 people | town_look
* **The hungry who sit round a market cross are drawn by the mean of twelve months, not by who came this month** | `scene/things/public.rs`, `markets` | small | read in the code | lives
* **Behind a closed wall on flat land the water is drawn only up to the wall, and wall ends go over side streams** | `scene/things/rivers.rs`, `flood`, `wall` | small | read in the code | water_and_wires
* **Lakes and the sea freeze by the weather for boats and by the usual month in the picture** | `fields/ice.rs`; `scene/water.rs`, `frozen` | small | read in the code | water_rest
* **What is chosen is outlined in another orange than the panels have, so a street or a site can show both at once** | `draw/paint.rs`:206 beside `ui/look.rs`:34 | small | read in the code | none
* **Wheel out in the first five seconds of a game and the edges are bare ground for a third of a second** | `scene/stage.rs`, `Stage::under` | small | `looks/just_opened.txt` | pop_in
* **A long pull along the land by a key runs ahead of the fine patches** | `scene/stage.rs`, `heads_for` | small | `iso-run view --script`, `hold` | pop_in
* **A town at the edge of the region has a house and a tree in the water past the cut** | `towns/layout.rs`; `scene/things/places.rs` | small | Windstrand, planet 7, `--cut 120,160` | town_look
* **A great pit of 1750 is a bare sheet from afar, like a missing tile** | `scene/things/mines.rs` | small | Stratcreek and Ulfkopje, planet 7 | town_look
* **Parks are pale squares with sharp edges from 10 km once their trees are bare** | `scene/things/public.rs`, `park` | small | Brandley, planet 7 | town_look
* **A large city has a round and even outline** | `towns/ages.rs` | small | Reedlinn, from 15 km | town_look
* **Snow on roofs and slush in streets were not looked at since the merges of 24 December** | `draw/inks.rs` | small | the region looked at has no frost | town_look
* **A full rick yard does not shrink: it has room for six to eight ricks, and large farms have more corn** | `scene/fields/work.rs`, `stead` | small | a large farm from July to spring | field_work
* **Wagons go straight from field to yard through the hedges** | `scene/fields/work.rs` | small | seen | field_work
* **An orchard or a pasture may change places when a farmer changes his mind, standing corn with it** | `scene/fields/plan.rs`, `hand_out` | small | a square of green corn gone between 11 and 21 May | field_work
* **When the calendar runs fast a team moves on by a band at a time and does not glide** | `scene/fields/work.rs` | small | seen | field_work
* **The boards over a motorway show lines and arrows and no names** | `scene/things/junctions.rs` | small | seen | drawn_rest
* **Coal drops stand on ground that is nobody's in the books, where a station has no yard** | `scene/things/stations.rs` | small | towns of 1900 | drawn_rest
* **From 6 km the crevasses of a glacier look like contour lines** | `scene/ground/zones.rs`, `TORN` | small | seen | drawn_rest
* **Dust and rain go by the usual weather of the month and not by today's** | `scene/lib.rs`, `falls` | small | read in the code | drawn_rest
* **Nobody has listened yet to the crowd of a town** | `sound/made/towns.rs`, `people` | small | read in the code | none
* **Solar panels stand square to their street and not to the sun** | `scene/things/works.rs`, `vessels` | small | read in the code | drawn_pieces
* **A country mill is a tower three metres wide, for all stands two and a half times too large on its ground** | `facts/goods/food.toml`, `watermill`, 310 m2 | small | seen | drawn_pieces
* **A wind farm shows mostly one turbine: it owns a yard, and in life they stand in others' fields** | `scene/things/works.rs`; `building/begin.rs` | small | read in the code | drawn_pieces
* **`iso-run view --town` for 2020 still has workhouses, and `--cut` means two things there** | `app/alone/a_town.rs`; `app/alone/view.rs` | small | read in the code | none
* **A wood can have a name and few trees: it is guessed from rain and soil, not from the trees that `fields` puts there** | `land/name.rs`, `kind_of` | small | read in the code | none
* **Coal lies under 2.4 in 100 of the land, where design page 3 says 4** | `planet/strata.rs` | small | planets 1 to 16, 23 December | sourced_numbers
* **Nobody is seen building a cabin: it stands there on one evening** | `towns/farmsteads.rs`; `scene/things/farms.rs` | wish | read in the code | own_roof
* **The relief of a planet hardly shows on the globe, and trees hide tablelands from afar** | `scene/ball/layers.rs`; `draw/shaders/ball.wgsl` | wish | a stronger shade of the hills would show it | none
* **Where a house stands along its street is written nowhere: the picture works it out from the older ones, so when an old house is pulled down or a road beside it is widened a few younger ones in that street still move** | `scene/things/places.rs` | small | the plots of Averil's largest town month by month, 1 Jan 2027: mostly none of 2,500, at the most some thirty | none
* **Where a road comes to a bridge through a cutting, the meadow lies over the end of the bridge, for nobody takes the ground away above it** | `scene/things/ways.rs`, `lay`, `decked` | small | kept country of 1910, near -42.755,19.888 of the one cut 160,200 | look-crossings
