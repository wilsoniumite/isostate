# Ways: roads, canals, railways, ports

Who lays a line, who pays for it, where it runs (`ways`, `building`).

* **Most roads cross a motorway on the level, at under 45 degrees; a junction is found by the picture alone, so nobody pays for its bridge** | `ways/act.rs`; `scene/things/junctions.rs` | broken | 61 of 78 crossings, planet 5 from 2015 | drawn_rest
* **A country left alone lays no canal and no railway in a hundred years, and no motorway was ever seen being laid** | `building/promote.rs`; `building/company.rs` | broken | `iso-run ways`; Stella's game | ways_laid, great_works; read-features, A4, A5
* **Most railways stand empty: of twenty that opened in a trial eight carry over thirty tonnes a day** | `building/traffic.rs`, `case` | broken | `iso-run ways --trial railway`, planets 5 and 7, four years | great_works
* **A promoter counts all that passes on the quietest stretch between two towns, though most of it turns off before the end** | `building/traffic.rs`, `case` | broken | read in the code | great_works
* **What people along a line would put in is reckoned from one month taken twelve times** | `cost/along.rs`, `along`: `a_month` times 12 | broken | read in the code | great_works
* **A dock or a port saves nothing beyond a quay in any fare; only the council's sum knows it** | `building/parish.rs`, `quay_for`; `trade/legs.rs` | broken | read in the code | great_works; read-features, A8
* **A road through a hill raised by hand lies in a trench as deep as the hill** | `world/edits.rs`:167 | broken | `iso-run edits`, `shape`, 200 m | ways_rest
* **Who looks for a line knows the depth under a bridge and not its width, and may hang a road over miles of sea** | `ways/line/search.rs` | broken | planet 7, region 48,20, 1930: 5.8 of 8.5 km | water_rest
* **A motorway can end in the sea, and another runs along the bed of a stream** | `ways/line/search.rs` | broken | planet 5, `--quick --cut 120,160 --from 2015`, near 46.6,50.7 and 22.1,-5.9 | drawn_rest
* **The landed have no coin and who has coin has little land, so no line is laid for what it saves those along it** | `cost/along.rs`; `people/stakes.rs` | hard ground | 894 pounds of a list of 31,000 | true_bills; read-features, A5
* **A telegram or a call needs an office or a set at both ends and no wire between the towns, so nobody ever lays or pays for one** | `knowing/hearing.rs`; `facts/builds/ways.toml` | not there yet | read in the code, 28 Dec | who_hears, law_and_offices
* **No edit cuts a road, so what lies behind one is seen only when ice does it** | `board/edits.rs`, `EditWhat` | not there yet | read in the code, 28 Dec | who_hears
* **Works gain as much by cheaper coal and carting and are not asked for coin, and what travellers save counts for nobody** | `cost/along.rs`, `along`; `Gains::person` | not there yet | read in the code | true_bills
* **Villages have no stop on a line, so the journeys of 15 to 25 km by which real lines lived are missing** | `ways/reach.rs`, `reaching` | not there yet | read in the code | true_bills
* **That land and law cost more than was thought, or that a line takes in less, is never drawn: only the work grows** | `building/unforeseen.rs` | not there yet | read in the code | true_bills
* **A country left alone lays few branches to its works, two in eleven years, since nobody can pay for rails** | `building/promote.rs`, `End` | not there yet | `iso-run ways --trial railway` | ways_rest; read-features, A4
* **Nobody is bound to pay the next call for a line: whoever signed gives again only if he likes, so a canal can stand half dug for want of coin that was counted on** | `building/company.rs`, `savings`, `ask_again` | not there yet | read in the code, 28 Dec; a promise to pay when called, and shares that are forfeited, would be the whole of it | first_canal
* **No council has laid a tram: nine homes in ten lie within 1.4 km of the market** | `building/trams.rs` | not there yet | 1900 and 1950, planets 5 and 7; laid by hand it carries people | great_works
* **Whoever goes round a toll gate by a lane is not in the sum, so a turnpike's length tells nobody that** | `ways/lib.rs`, `toll` | not there yet | read in the code | ways_laid
* **No container ship and no port for one: no region sends anything overseas, and carriers know only bank and quay** | `building/parish.rs`:161 | not there yet | `iso-run ways --net`, 2010 | late_works; read-features, A8
* **The lining of a railway tunnel has to carry 60 tonnes a metre, which brick in lime cannot; those of 1840 were of it** | `facts/ask/parts.toml`, `arch_tunnel_rail` | guess | from memory, read in the facts | none
* **Where no town ever asked for current, promoters suppose 1.5 times what it costs elsewhere; that figure has no mark** | `building/traffic.rs`, `offered` | guess | read in the code | ways_laid
* **What owners must put in at the least supposes a bank of usual patience, so a stricter one lends less than they count on** | `building/company.rs`, `least_own` | guess | read in the code | money
* **What a square of ground costs hangs on who asks first; asked at its middle it would be one answer, and the search quicker** | `ways/line/mod.rs`, `Case::price` | small | read in the code; mending it changes histories | archive/speed-to-0.17.md
* **Where a parish lane grows over, its metres stay `Use::Way` for good; only a made road gives them back** | `building/ending.rs`, `lay_open_track` | small | read in the code | none
* **Cable under the sea and wireless telegraph have never been seen at work: no region tried had two towns with only sea between** | `knowing/hearing.rs`, `over_sea` | small | 24 Dec | law_and_offices
* **A canal stood at 63 of 100 for three years for want of lime that was sold; four other runs finished it** | `building/project.rs`, `go_on` | small | `iso-run ways --trial canal`, planet 7; not seen again | ways_laid
* **A steep lane costs a cart only its climb: nobody pays for half a load and a second turn** | `ways/line/level.rs`:186; `trade/fares.rs`, `tonne_m_up` | small | 12 of 3,300 km on planet 5 | none
* **A public house nearer to a village than half a lane's width leaves it without a lane: nobody sells such a yard** | `ways/line/mod.rs`, `corners_cut` | small | 3 of 634 villages, planet 7 | quick_again
* **On steep coasts the search lands a boat under a slope of 40 to 80 in 100 and does not see a better spot 1 km on** | `ways/line/search.rs` | small | 49 of 944 villages of planet 5 have no lane | quick_again
* **Houses along a street are looked at by the middle of a new line only, every fifteen metres** | `ways/line/mod.rs`, `price_along`, `CLOSE_M` | small | read in the code | none
* **Paved stretches lie alone and touch nothing: one ends where a village takes half of the load off** | `building/stretch.rs`, `along` | small | read in the code | ways_laid
* **Strangers' loads change from rail to road in a works' yard as if it were a station, and nobody asks its owner** | `building/promote.rs`, `End` | small | trial: 395 tonnes a day, 22 of them its own | great_works
* **A quay for ships costs 130 to 150 pounds a metre: the facts know only a wall nine metres high; boats on canals and rivers have a wharf since 28 December** | `facts/builds/ways.toml`, `quay_metre` | small | a small harbour of 1750 wants four metres of water | great_works, first_canal
* **Bus lines come and go with the month in which their riders are counted, and nobody mourns them** | `building/buses.rs`, `run_buses` | small | read in the code | water_rest
* **Electric railways still wind trains up on ropes where a line comes to a town, 500 to 1,100 m each** | `facts/ways.toml`, `electric_railway`, `rope` | small | openings of 1900 to 1950 | ways_rest
* **A line that crosses a rope slope is not joined to it, and both are drawn at one height** | `ways/act.rs`, `cross` | small | `iso-run lines` | ways_rest
* **A road that sets out along a street may go some metres up it and back again** | `ways/line/bends.rs`, `round` | small | both old ways are followed | ways_laid
* **A way drawn by hand that nobody can lay yet is priced by its hours, and its goods at today's price** | `world/drawn.rs`, `all_known` | small | read in the code | ways_laid
* **A bettered track gets no ground for its few metres before a works' gate** | `building/ground.rs`, `stakes_along` | small | read in the code | ways_laid
* **Few works have a siding: eight in twelve towns of 20,000 in 1900** | `app/alone/a_town.rs`, `sidings` | small | `iso-run view --town`; in a game nobody lays one by a rule of its own | town_look
* **Motors go through the middle of every town, however full its streets are: no promoter draws a line round the houses** | `building/promote.rs`, `where_it_lies` | wish | nobody lays one since `round.rs` went, 28 December; none was built in 104 years by 76 towns | shape_1
* **All loads between two towns take the one cheapest way, and all travellers theirs, so a second line has nothing until it is the cheapest** | `ways/routes.rs`, `every` | small | read in the code, 28 Dec; another way is taken only while ice or low water lasts | none
* **The state stands behind no interest of a line and gives it no land** | `state/roads.rs`; `building/company.rs` | wish | read in the code | great_works
* **No smoke test asks for either great bridge, and no railway of 1930 meets water wide enough for one** | `facts/ways.toml`, `great_bridge` | wish | planet 7, 48,20; region 30,-60 | water_rest
* **Every tonne pays the same toll, so a canal carries either coal or whatever bears a dear one: acts set a penny a mile for coal and lime and twice or three times that for goods** | `building/traffic.rs`, `takings`; `ways/lib.rs`, `toll` | not there yet | old_land 1755: 12,000 to 20,000 pounds of tolls where a free canal would save 33,000 to 73,000 | first_canal
* **A metre of railway tunnel costs some 850 hours and its ring for two tracks, where real ones took 4,600 in the mean and 3,200 for one** | `facts/builds/ways.toml`, `tunnel_metre` | guess | `comparison/reading/ways.md`; the canal tunnel was put right on 28 December | first_canal
* **No canal is pumped: what the streams above its top do not lock through it cannot carry, and Smethwick had an engine for that in 1779** | `building/water.rs`, `feeder` | not there yet | read in the code | first_canal
