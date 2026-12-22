# What the default game never makes, and the works that stand idle

Investigation, 21 December 2026 (branch `never-made`). No rule was changed. The numbers come from main at 8ee5e3e0, with the default start (half settled, the old country full) on planet 7, played to 2050, unless they say otherwise. Every year in this page that is not the game's own is history's year, a ruler and not a target. It is from memory unless a source is named.

## What is true

- **Of the 249 goods, planet 7 makes 136.** It never makes 103, and it makes 10 more only in a trace or only early. Of the 103 never made, 79 wait on an input the region never makes, 19 are ores the ground holds none of, 4 have no buyer, and 1 (oil) lies in ground that no survey proves.
- **The ground can make 151 at most**, whatever ideas come (`can_make::region`, below). Two roots hold most of the gap: native sulphur (21 goods hang on it alone, 50 counting the goods it shares with other roots) and natural gas (27 alone, 30 shared). Planet 7 has none of either. The other roots are tungsten, tin, cobalt arsenide, nickel, fluorspar, chromite, cryolite and platinum.
- **Sulphur's root is a hole in the data, not in the ground.** Planet 7 holds massive sulphide on 7 squares, but no way makes sulphur from pyrites, which is how history's regions without native sulphur made their acid from the 1830s. Sulphuric acid, idea 1868 against history's lead chamber of 1746, is never made. Through acid, the chain loses hydrochloric acid, chlorine, aluminium (both its ways) and silicon, and through rubber the bicycle, car, bus, lorry and electric coal cutter. The `survey-deep` builder has this way next.
- **The idle works come from one rule.** `prices::priced` (prices.rs, about line 546) gives a good a price in every town once any town knows a method that makes it. It does not ask whether that method's own inputs can be had. So sulphur has a price because its method is known, though its ore has none. A rubber works can be founded because sulphur has a price (`can_source` reads one link), and the lorry works because rubber has one. Each such good is asked for, never brought, and climbs to its ceiling, about 10,000 times its base (sulphur 64 against 0.0065, rubber 860 against 0.088, tin 1,654 against 0.17). Founders read that price. In 2040, 98 goods that were never made have a price in every one of the 68 towns, and nobody has ever bought any of them in any town.
- **Idle works:** in 1900, 1,533 of 15,157 works had made nothing for ten years (10.1%). In 1950 it was 1,699 of 17,029 (10.0%), and in 2000, 3,528 of 19,737 (17.9%). Each idle group lacks one input that is never made. Its founders reckoned a price 20 to 80 times the good's base, and every one holds no hands. What they hold is cash and plant on order, which keeps a works "building" and so out of the loss years' count. Section "The idle works" has the groups.

## Planet 1 beside it

Planet 1's ground can make 220 goods. By 2050 it makes 162, never makes 78, and makes 9 only in a trace. It has tungsten, tin, nickel and zinc, and makes all four from the 1750s (nickel from 1900). Native sulphur (4 squares) and natural gas (16 squares) lie in its ground, but no survey proves either, so the cause there is the survey, not the ground. Sulphur, acid, rubber, the lorry, the car and aluminium are never made on planet 1 either. Its 160 sulphur works stand on an ore that has no price; 123 of them are idle. That a works is founded at all on an unpriced input is something `can_source` should have refused, and it is not traced. Its idle works are fewer: 589 of 19,157 in 1900 (3.1%), 1,315 of 24,711 in 1950 (5.3%), 2,565 of 37,179 in 2000 (6.9%). The probe stopped on its last table in 2050 (the land units' tables stood at different lengths, since mended in the probe). Its ways were read from the start's pass, so the "proved" counts for planet 1 are the start's.

## The table by cause (planet 7)

**The ground has none** (a region is not given what it lacks: the manager's decision of 18 December 2026, which Stella had left to it, saying "it would be kind of nice to be able to have a truly isolated state"). These are honest. History's regions without these grounds bought them, and here nothing comes from outside.

- Ores: nickel laterite, platinum reef, podiform chromite, gold placer, tin placer, lode tin, tungsten skarn, lead and zinc in limestone, the lead, zinc and silver ore, zinc oxide ore, epithermal gold and silver, cobalt arsenide, rare-metal pegmatite, carbonatite, rare-earth clay, natural gas, fluorspar, native sulphur, cryolite (19).

**An input is never made**, by root (the goods that hang on the root; a good with two roots is counted under each):

- **native sulphur** (50): sulphur, sulphuric and hydrochloric acid, chlorine, aluminium, natural rubber and through it the bicycle, motor car, bus, lorry, coal cutter and factory car; solar and electronic silicon and through them the office computer, assembly robot, chips, radios, televisions, computers and phones; the fridge, vacuum cleaner, air conditioner, heat pump, chainsaw, PVC, indium and the ferrite and neodymium magnets.
- **natural gas** (30): ethane, polyethylene, PVC, synthetic rubber, nylon and nylon cloth, high-speed steel, the vacuum tube, film, and most of the electronics above.
- **cobalt arsenide** (16): cobalt, silver, cemented carbide, hard cutting, the diesel engine, motor ship, combine harvester, lithium battery, solar panel, film.
- **nickel laterite** (16): nickel, stainless steel, the automatic machine, washing and milking machines, vacuum tubes and what hangs on them.
- **fluorspar** (15): hydrogen fluoride and the chips.
- **tungsten skarn** (14): tungsten, soft metal cutting, tungsten wire and the tungsten lamp, high-speed steel, carbide.
- **lode tin** (5): tin, bronze, pewter, tableware, the hand press.
- **chromite** (5), **lead and zinc in limestone** (4), **platinum reef** (3: platinum, the incandescent lamp), **carbonatite** (3), **oil field** (3, ground that nobody proves).

**Made, then not, or no buyer**: induction motor (5.6 units in all; 16 goods hang on it), dynamo (747, and every one of its 12 works idle by 2050), transformer (idea 1900, no works ever founded), gold (its ideas come, no works), electric crane, moving line, telegraph instrument, safety lamp, soft drawing dies. Lithium brine and nitrate caliche lie in proved ground and are never dug: nobody buys them.

**Its idea is never found**: none of the 103 is held back by its idea alone.

**No way written**: no good is missing a way altogether. The holes are ways that are missing beside ways that exist: sulphur from pyrites, and the coal routes listed under "Natural gas" below.

## Every planet the game offers (default start, the ground alone)

What the ground can make, then what the start knows of it (the squares whose deposit shows or is worked). After the semicolon, the grounds it lacks and how many goods each alone would add.

| Planet | Can make | Known at the start | Lacks |
|---|---|---|---|
| 1 | 220 | 177 | cobalt arsenide 14, barite 7, carbonatite 1 |
| 2 | 238 | 188 | platinum 3, gold placer 3, carbonatite 3, rare-earth clay 1 |
| 3 | 201 | 194 | cobalt arsenide 10, nickel 7, antimony 4, barite 3, lead and zinc 2, carbonatite 1 |
| 4 | 232 | 185 | barite 7, lead and zinc 4 |
| 5 | 169 | 168 | gas 47, sulphur 26, tungsten 7, cryolite 7, tin 5 |
| 6 | 157 | 156 | gas 30, sulphur 21, cryolite 6, tungsten 4, cobalt arsenide 3, tin 2, antimony 1, barite 1 |
| 7 | 151 | 150 | gas 27, sulphur 21, cryolite 7, tin 5, tungsten 4, cobalt arsenide 3, nickel 2, platinum 2, gold placer 2, chromite 1 |
| 8 | 203 | 162 | cobalt arsenide 12, fluorspar 9, antimony 4, lead and zinc 1, carbonatite 1 |
| 9 | 176 | 150 | copper and zinc 20, zinc oxide 17, gas 14, cobalt arsenide 8, gold placer 4, antimony 4, gold 3, platinum 1 |
| 10 | 157 | 155 | gas 28, sulphur 22, gypsum 12, cryolite 7, tin 5, cobalt arsenide 3 |
| 11 | 192 | 192 | gas 41, sulphur 19, barite 2 |
| 12 | 207 | 180 | gas 21, barite 3, lead and zinc 1 |
| 17 | 178 | | gas 42, sulphur 24, cobalt arsenide 6, and more |
| 21 | 216 | | gas 30, and more |

Planets 17 and 21 are the other planets kept on this machine; for those two, only the count and the first roots were read. Planet 7, the default, is the poorest of the fourteen. Planet 2 can make the most, 238. Each tin ore (lode and placer) would add the same five goods on its own: the card should name the metal once.

## What a region can make: `can_make`

`crates/isostate-core/src/can_make.rs`, for the new game's card and the globe. It reads the region's ground, not a history:

- `can_make::region(st, C)` and `can_make::region_known(st, C)` take the state a start builds (its ground, or only what its survey knows at the start). Each returns a `Reach`: `count` (151 for planet 7), `can` by good, and `roots`. A root is each good the region lacks that would let it make others: the sectors that would give it (none means no way is written) and the goods it alone would add, the largest first.
- `can_make::reach(C, sector_has)` takes the sectors by hand, for a window that holds the planet's fields but no state.
- The method: it starts from the land sectors that have some field on some square, and from the goods the start holds a stock of. It adds every good of a method whose inputs and plant are all had; a method's own outputs do not count against it, and a method that burns needs one fuel. It repeats until nothing more is added. Every idea is taken as found. The history seed (the goods made in the 1750s) gives the same 151.
- `tests/can_make.rs` holds planet 7's numbers. It takes about 15 s, so it is in the quick set's skips.

The card's line could read: "This region can make 151 of 249 goods. It has no gas, sulphur, tin, tungsten, cryolite, nickel or platinum."

**On the screen since 21 December (region-card).** The new game's card has a row, Can make, under Planet: "145 of 237 goods" since the market's rework (151 of 249 when it was built), the line under it "No gas, sulfur, cryolite, tin and more.", and in its tooltip each ground lacking with its goods, the most first (`start_page/can_make.rs`). The roots are named by the ground of the sector that would give them (`can_make::lacks`; the two tin ores are "tin" once), in the game's own words for its grounds, the Deposits view's. The planets a release carries are said from a table (`CARRIED`) that a test holds to the core's reading; any other region is read on a thread from its kept land (`can_make::of_kept`: the land laid, no start built, 0.9 s for planet 7 against 15 s for a start, and the same reading to the bit), and one not made yet says "Not known yet" until Start game has made it. The ready planets' tooltips carry the count and their three largest roots. The globe's card says the count for a region whose land is made already (the planet's own, carried or kept, or one a game was begun on): its points keep only the six key grounds, and none of planet 7's roots is among them. The Deposits view's Missing reads the same roots, the most first, each tooltip with its count, and a good's card says "Never made: no tin in this region" for a good that waits on a ground the region lacks (`can_make::wanting`).

## Natural gas: the 27 goods and history's coal routes

What each takes from gas on planet 7's ways (`ways.tsv`), with the route history's regions without gas used. The routes are from memory, for a later builder to open the sources:

- **Hydrogen sulphide for sulphur** (`make_el_s_claus`, the only way to sulphur on a planet with no native sulphur), so: sulphur, sulphuric acid, hydrochloric acid, chlorine, aluminium by sodium, natural rubber, and through rubber the bicycle, car, bus, lorry and coal cutter, and through chlorine solar and electronic silicon, the office computer and the assembly robot, and through aluminium the fridge, vacuum cleaner, air conditioner, heat pump, chainsaw and ferrite magnet (21). History: pyrites roasted for acid from the 1830s; the spent oxide of the gasworks' purifiers (coal gas) from about 1850; gypsum by Müller-Kühne from 1916.
- **Ethane** (`make_cpd_c2h6`), then polyethylene. History: ethylene from coke-oven gas, or from alcohol (ICI's polythene of 1933 began from alcohol).
- **Gas and ethane together**: synthetic rubber and PVC. History: Buna from acetylene off calcium carbide (coal and lime), Germany in the 1930s; PVC from acetylene and hydrochloric acid, 1930s.
- **Gas with oil and fertiliser**: nylon and nylon cloth. History: nylon of 1938 from benzene (coal tar) to adipic acid, and ammonia from water-gas or coke-oven hydrogen (Haber-Bosch from 1913).

So 21 of the 27 hang on gas only through sulphur: one way from pyrites gives them back on planet 7. The other six want the acetylene and coal-tar ways.

## The chains (planet 7, the decade first made in more than a trace)

- **Bread and meat**: grain, meat, milk and kept food all from the start. Their make falls after 1950 with the people.
- **Light**: tallow from the start; town gas from the 1810s (idea 1818; history 1812); electricity from 1888 (history 1882). The incandescent lamp is never made: it needs platinum, which the ground lacks; history's lead-in wires were platinum until about 1911, then Dumet wire. The tungsten lamp is never made either (tungsten). So there is no electric light on planet 7. Lamp oil (`oil`) from 1929, from coal, against kerosene in the 1850s.
- **Fuel**: coal, coke from the 1760s, gas, oil from coal from 1929.
- **Iron and steel**: iron and bar iron from the start; steel from 1760, in bulk after 1900 (Bessemer 1856), a peak in the 1950s.
- **Machines and machine tools**: machinery from the 1770s. The screw lathe's idea is 1805 (Maudslay about 1800), but it is first made in the 1910s, because it waits on brass and brass on zinc, which comes in the 1910s. Medium metal cutting, with tool steel, is made throughout. It fell from 720 units in the 1890s to 9.6 in the 1910s, because households bought it as implements and its hands' cost followed the wage (traced, sent to the turn's builder). Soft metal cutting is "cut with tungsten" from 1750, and no works takes it as an input, so its 1,506 idle works in 2000 sell to nobody but households, who can never get any.
- **Cloth**: cloth from the start; the jenny from 1770, the power loom from 1832 (history 1785 to 1820s). Cotton cloth is a trace though 6,001 squares can grow cotton.
- **The cart, the railway, the lorry, the tractor**: the stage coach from the start, rails from 1760; the lorry never (rubber, so sulphur); the tractor a trace from the 1930s (history 1892 to 1917).
- **Steam and electricity**: the high-pressure engine, idea 1800, made from the 1840s, then a trace. The dynamo, idea 1874, is a trace, with all 12 works idle by 2050. The induction motor is a trace; the transformer is never made, and no works is ever founded for it.
- **Acid, soda, fertiliser**: sulphuric acid never; the generic "chemicals" all along; hard soap from 1870. Fertiliser comes from the 1910s, from the nitrogen works, and the farms that keep nitrogen buy it (`buys = { fertiliser = 0.03 }`, the tree's stage 6). So something raises a farm's yield after 1900 and it is made: 490,000 units in the 1950s, 18,500 in the 2000s. Superphosphate (history 1842) is not in the game.
- **Rubber**: never (sulphur).
- **Cement and brick**: bricks from the start; brickwork in cement from 1832 in a trace; concrete from 1835; reinforced concrete from 1913.
- **Paper and print**: paper from the start; the hand press never (tin, its type metal); the penny post from 1840.

## The idle works

The twenty largest groups in each year are in `made_when_sort.py`'s output. The largest:

- **1900** (1,533 idle, 10.1%): soft cutting 340 (tungsten), water frame 156, office machines 150, screw lathe 129, safety lamp 123, slide rule 116, gas cooker 62, rock drill 52, arithmometer 42 (all brass, waiting on zinc until the 1910s), hand press 130 and pewter 54 (tin), brass 94 (zinc).
- **1950** (1,699, 10.0%): soft cutting 699, hand press 221, bicycle 181, bus 103, car 99, lorry 96 (rubber), incandescent lamp 90 (platinum), pewter 57, rubber 25 (sulphur), radio 22 (transformer, valves), stainless 17 (nickel, chromium).
- **2000** (3,528, 17.9%): soft cutting 1,506, hand press 267, bicycle 264, lorry 151, car 151, bus 143, factory car 128, hard cutting 103 (carbide), incandescent lamp 88, chlorine 78, aluminium 75, polyethylene 65, sulphuric acid 52.

The founder's reckoned price, for the group's median works, is 20 to 80 times the good's base: soft cutting 1,400 against 57, the lorry 1,970 against 25, the bicycle 4.7 against 0.37. That is the ceiling of a good priced with no maker. Every idle works holds no hands. They hold cash (from 3 to 87,700 a works, mean by group) and plant on order. A works with plant on order counts as building (`works::building`, works.rs about line 801), so its loss years are never counted (firms.rs about line 737), and it never closes unless the order is wholly unbuilt for `BUILD_YEARS`.

## How to run it again

```bash
CARGO_TARGET_DIR=... cargo build --profile work -p isostate-core --example made_when
made_when --seed 7 --start half --to 2050 --out DIR [--at 1900,1950,2000]   # 35 min on one core
made_when --seed 7 --start half --ground --out DIR                         # the ground's pass, 15 s
python -I crates/isostate-core/examples/made_when_sort.py DIR
```

`goods.tsv` holds one row a good and decade. `works-YEAR.tsv` holds every standing works. `ways.tsv` holds every method and sector; `roots.tsv` holds `can_make`'s roots. The sort script prints the cause of each good and the idle groups. Its causes are a first reading: "no buyer" means every input is made, and this page reads each one by hand.
