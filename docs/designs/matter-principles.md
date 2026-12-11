# Matter, stage 2: principles

The second stage of the matter proof of concept (`crates/isostate-matter`, used by nothing in the
game). Her words and the design are on `matter.md`. Stage 1 grew the elements, ores and chemistry
from the world; this stage lays on that menu the middle layer she asked for: materials with
properties, and templates, functions that write a row for every material and configuration that
qualifies, their quantities from physics, so that a world's constants (gravity, the air's density, an
element's abundance) move them. One solver prices everything, as before.

Run it: `cargo run --profile work -p isostate-matter --example principles -- all --out DIR` (or one
of `menu`, `steps`, `viaduct`, `gravity`, `storeys`, `substitution`, `mithril`, `checks`), with any
of stage 1's world settings (`--set g=4.9`, `--world FILE`) and this stage's (`--set p.town_rent_h_m2=300`).
The run takes about a minute and a half, most of it rebuilding the menu for the gravity, scarcity
and mithril worlds.

## What this stage built

**Materials** (`data/materials.toml`, `src/materials.rs`): 98, each a good with atoms and properties
(density, strength in crushing, tension and bending, stiffness, resistivity, conductivity, highest
service temperature, corrosion, hardness, workability, safety factors by family; a fibre's strength, a
magnet's energy, a semiconductor's purity), each property with its source's type. Steels are a model
of carbon (0.10 to 1.20 per cent: strength, hardness and workability as lines in carbon), made by
cementation, the crucible, the converter, the open hearth, oxygen or the arc; cast and wrought iron;
bronze, brass, pewter, solder, stainless, duralumin, a titanium alloy; brick, fired clay, porcelain,
two glasses, glass wool, five refractories and a natural firestone; lime, hydraulic lime, Portland
cement, brickwork in lime and in cement, ashlar, lime concrete, concrete and reinforced concrete;
softwood and hardwood grown on forest land, wool, flax, hemp, cotton, silk, leather, paper, latex,
gutta-percha, natural and synthetic rubber; Bakelite, PVC, polyethylene, nylon; silicon at three
purities; four magnets. Every material's making rows conserve atoms; a world file may add materials
(mithril's do).

**What grows** (`src/living.rs`): a hectare-year of farmland carrying the soil's own nitrogen,
phosphorus and potassium; nitrogen from clover in the rotation, saltpetre (from a nitre bed), Chile
nitrate, ammonia and ammonium nitrate; phosphorus from ground rock and superphosphate; potassium
from potash and wood ash; wheat at yields from 0.75 to 8 t a hectare (above 1.5 t wanting the
science of nutrients, above 3.5 the short-strawed wheats), hay, flax, hemp and cotton by sickle,
reaper or tractor; sheep and cattle (a joint row, and rows split by stated value shares); timber;
whale oil, beeswax, tallow; food kept by salt, tin, ice and the refrigerator; cloth spun and woven by
hand, mule, power loom and electric frame.

**Templates** (`src/templates.rs`, `src/machines.rs`, `src/carriage.rs`, `src/needs.rs`): members
(columns and tapered piers to 10 km, ties, suspension cables, beams of four depths, arches of three
rises), bridges (beam, arch, truss, suspension, 30 m to 5 km), viaducts (piers that carry their load
and stand in the wind), towers, buildings of 1 to 150 storeys with stairs or lifts on town land, an
outer wall, warmth (walls, insulation and a fire), explosives and rock blasting, earth moved by hand,
steam shovel or excavator, embankments and cuttings whose slopes come from the soil's cohesion and
weight, tunnels in three rocks, canal locks and the water a passage spends; furnaces and their
linings, drawing dies, wire, power lines (copper, aluminium, iron, brass; overhead, buried, indoor,
under the sea), boilers by pressure, water mains, pressure vessels, edges, implements, machining,
steam engines (six kinds), internal combustion engines, dynamos and motors (by wire, field and
insulation), water wheels and turbines, windmills and wind turbines, light (eleven ways), track by
axle load, five road surfaces, a canal's cut, carriage by rail, road, sea and air (ships of six
lengths, aeroplanes of three engines); and the needs' basket a head by era.

**The card** (`templates::card`): a way's physical quantities (length, climb, earth moved, structures
by kind, height and span) priced from the solved menu, its building and the work of carrying a tonne
over it, the seam the way-finder would call.

Stated choices are in each function's comment, with their reasons: a metal or timber member is a
lattice of slenderness 60, masonry and concrete solid of slenderness 40, so buckling is a ceiling on
the stress; a suspension cable sags a tenth of its span; anchorages hold by friction on rock; a
structure is built for a century and timber renewed in it (softwood every forty years, hardwood
eighty); steel from cementation and the crucible comes in pieces too small for a girder, a rail, a
plate or a hull, which wait for the converter; a conductor must resist corrosion (magnesium and zinc
do not).

## What was measured

**Size and time.** Stage 1's menu is 1,596 goods and 5,167 rows; with this stage's it is 2,243 goods
and 21,553 rows (98 materials, 539 products, 16,386 rows of templates, half of them buildings). It
builds in 0.1 s and the recursion prices six steps in 0.01 s. Nothing fails to be written; the worst
row is out by 2.8e-14 mol of an element. The tests (`tests/principles.rs`) hold atoms, determinism,
every template writing rows, the walls, storeys rising with rent, and the linear programme's books
on the whole menu.

**Against real figures** (`checks`): 28 of 30 within a factor of three. Within: a suspension cable
(0.56 of the Golden Gate's, at the design's pull), brick walls (0.39 of the building acts' 2 1/2 bricks
for five storeys, 1.33 of the Monadnock's 1.83 m), aluminium in a 400 kV line (0.41), copper in house
wiring (2.25), a locomotive's barrel (0.94) and a Lancashire boiler's shell (0.82), a cast-iron main
(0.71), the Empire State's steel a square metre (0.57), concrete in a ten-storey frame (0.47), rails
(1.03 for 1830, 0.60 and 0.45 for 1900 and 2000), a blast furnace's fuel (0.88 in 1750, 0.85 in
1900), limestone in cement (0.75), electricity in silicon (1.04), tallow for light (1.58), light's
price in 2000 (1.57), a hemp rope (0.54), Newcomen's, Watt's and a compound engine's efficiency
(1.38, 1.26, 1.33), hulls (0.35 wood, 0.65 steel), an aeroplane's power (0.42), wheat in 1750 and 2000
(1.5, 1.0). Missed: the Eiffel tower (0.06: the tower template sizes members by strength alone, and a
real tower's are sized by stiffness, connections and least sizes) and light's price in 1800 (0.12:
see below). The bias is plain: where a number is a quantity of material, the model is low, typically
by half, because a template designs to strength and the real thing carries least sizes, joints,
bracing and margins the template does not have.

**Each template's material at each step** (`steps`, picture `matter-2-steps.png`). Read against
history as a ruler: wrought-iron beams and girders until steel in 1900; cast-iron columns and arches
until steel; timber trestles for viaducts until 1850, then steel; brick tunnel linings, then
concrete; lime concrete for locks from 1800; copper house wiring, then iron (1850) and aluminium
(1900); brass, then aluminium, on grid lines; wrought-iron boilers until steel; carbon tool steel,
high-speed steel (1900), carbide (1950) on the lathe; cast-iron engines, stainless after 1950; a
steel field magnet in 1900, alnico in 1950, neodymium in 2000; wooden hulls until steel in 1900; wool
then cotton then nylon; pewter at table until stainless. Where it parts from history: timber is
chosen for walls and floors at every date (it does not burn here), aeroplanes are titanium rather
than duralumin, aluminium wins wire in 1900 (fifty years early), and the axe's edge stays carbon
tool steel throughout.

**The viaduct test** (`viaduct`). At Earth's gravity a prismatic pier stands to its wall, the
height at which its own weight crushes its foot, and the solver finds it: rows above it have no
price. Brickwork in lime 72 m (half its strength on itself at 36 m), in cement 170 m, ashlar 212 m,
concrete 434 m, reinforced concrete 416 m, wrought iron 1,506 m, steel 2,216 m, softwood 2,379 m, cast
iron 2,588 m. **A 1,204 m brick viaduct does not stand** on prismatic piers. Tapered to carry only
what is above, a pier has no wall, only an exponential: e^(1204/72) - 1, about twenty million tonnes
of brick for each tonne carried, a km of viaduct at 1e13 hours, against 1.6e7 hours for a km on
steel piers in 2000. Tall brick viaducts that stand (78 m and so) are within a tapered pier's reach
(two tonnes of brick a tonne carried). A km of viaduct on piers of 20, 50, 100, 300 and 1,000 m, by
pier material and step, is in the table the example prints; at every step timber and iron trestles
are cheaper than masonry by five to ten times, as they were in North America.

**A valley's crossing** (the card, building and fifty years of a million tonnes a year): an
embankment wins to 10 m of depth in 1850 and 1900 and to 20 m in 2000 (the excavator makes earth cheap),
a viaduct above; on a ridge a cutting wins to 100 m and a tunnel at 200 m (from 100 m in 1900, when tunnels are
blasted with dynamite but excavators are not yet known); going down and up at 1 in 100 never wins over a valley at this traffic. In 1750 the viaduct
wins from 5 m (earth moved by hand is dear).

**Gravity** (`gravity`, pictures `matter-2-gravity-walls.png`, `matter-2-gravity-prices.png`): every
wall goes as 1/g (brick's from 286 m at a quarter of Earth's to 24 m at three times); the longest beam
in steel from 2,000 m to 100 m, the arch from 2,000 m to 500 m; a steel suspension cable carries
nothing but itself at 57 km of span at a quarter g and 4.7 km at three; a brick building's tallest from
150 storeys to 12. The price of a column climbs without bound as it nears the wall (the closed form
c / (1 - a)), and the row past it has no price: the wall is the solver's, not a rule. Storeys chosen at
20 h a square metre of town land: six at a quarter g, three at Earth's, two at twice in 1850 (stairs
are dearer to climb), seven or eight with lifts in 2000. A locomotive's steepest grade (grip against
weight, both in g) stays 1 in 48 whatever g; its power on 1 in 100 goes from 486 kW at a quarter g to
5,827 kW at three times; a horse walking a tonne climbs 1 in 22 at Earth's g and cannot pull it at
three. The needs' full-chain hours a head barely move (109 to 114 hours a year for 1850's basket, 116
to 136 for 2000's): what gravity changes most is what is built, not what is eaten.

**Storeys come out of land's rent** (`storeys`, `matter-2-storeys-g0.5.png`, `-g1.png`, `-g2.png`).
At Earth's g in 2000 a steel building goes from one storey at 1 h a square metre of land to 10 at 30,
30 at 300, 88 at 3,000, 148 at 10,000 and the template's 150 at 30,000; brick in lime tops out at 19 to 20 storeys;
reinforced concrete at 102; at twice g brick stops at 10 and concrete at 56. Before lifts (1850)
stairs hold buildings lower at every rent.

**Substitution** (`substitution`, `matter-2-substitution.png`): each of ten elements ten times scarcer
in every deposit worked for it. Copper's price rises 1.7 times, tin's 4.8, iron's 1.7, coal's 3.4,
sulfur's 8.5, phosphorus's 2.0, tungsten's 9.0, lithium's 3.4. Within a template the substitution is
nil (a row is fixed proportions) until a material is overtaken, then whole: the measured elasticity is 0
for most products and jumps (to 3 to 20) for the few that switch, as a linear programme's should.
The needs feel it little except where one material holds a need: tin ten times scarcer raises
1850's table by 233 per cent (pewter), coal raises 1850's light by 223 per cent (gas) and warmth by
35, nitrogen 1850's food by 14 per cent. Lithium is used by nothing yet.

**Mithril** (`mithril`, `matter-2-mithril.png`): scarce (a thousandth of iron's abundance, copper's
porphyry grades) costs 0.28 h a kilogram in 2000, plentiful (iron's abundance and beds) 0.11; steel
costs 0.024. Scarce or plentiful, mithril is chosen for columns, piers, viaducts, cables, buildings,
towers, boilers, hulls and aeroplanes in 2000: its strength for its weight outruns its price eightfold.
Plentiful, it takes beams and jet engines too, and a km of 1,204 m viaduct falls from 1.2e7 to 4.4e6
hours. That scarce mithril wins nearly as much as plentiful is stage 1's open finding showing again:
abundance changes a deposit's tonnage, not the hours a kilogram, which a richer grade lowers only
two- or threefold.

## What emerged

The materials of each age, without a date on any material: the keys of a step (what is known) and
prices decide them, and they come out near history's order. Storeys from land's rent, and lifts as
the thing that lets them rise. Earthworks against viaducts by depth, and the excavator moving the
crossover. Gravity reaching into buildings through the stairs (a climber's power over m g), into
haulage through power and not grip, and into nothing at table. A pier's wall as a price going to
infinity.

## What exploded

- **Hours are low where capital is.** Stage 1's prices count the hours of making and leave out the
  capital and the rent of mines, so goods made in heavy plant are cheap: cast iron 38 h a tonne in
  1750 where history's price says some hundreds, carting a tonne-kilometre 0.18 h where it says
  several, light in 1800 an eighth of history's. Brick (labour in a clamp) comes out at history's 18 h
  a tonne. Ratios between goods made alike hold; ratios across that line do not. This is the core's
  open capital step, felt here first.
- **Strength alone designs too light.** Templates design to strength and the walls are right, but
  quantities are low by about half (by sixteen times for a tower): least sizes, joints and stiffness
  are missing. A factor for them would be a fudge; a member's least size from its handling and
  joints is the principled fix, left open.
- **Products have no atoms.** A product (a column, a metre of track) holds none; its materials go to
  waste as "built in". Atoms are conserved, but a built thing cannot be scrapped back into its
  materials.
- **Joint products need a rule.** Wool priced as the whole sheep came out at 84 h a kilogram; split by
  stated value shares it is sane. The core must choose.
- **Gaps in the crust stop whole chains.** There is no shallow native sulfur (the volcanic kind), so
  black powder cannot be made before the Claus process; fire-setting stands in for blasting until
  dynamite. Pure iron from stage 1's smelting was cheaper than wrought iron and took beams until it
  was given pure iron's softness.
- **Fixed proportions.** Substitution is all-or-nothing within a template; smooth substitution needs
  either finer grids or rows that mix.
- **Grids.** Spans, heights and storeys are grids; the card interpolates and the wall is found to
  the grid's step (the analytic wall is printed beside it).

## What it means for the core

The menu stays small (twenty thousand rows) and fast (a step in milliseconds by the recursion); what
grows is rows a template writes per configuration, mostly buildings by storeys and members by
height. The recursion's closed form for self-input finds every wall the physics has without a rule.
The way-finder's card can price a way from physical quantities in a call. The open questions for the
core are capital (the largest error here), joint products, least sizes, and whether products should
carry the atoms they are built of.

## Pictures

Written by the example to `--out`: `matter-2-steps.png` (materials by step), `matter-2-gravity-prices.png`
(a column's price going to infinity at its wall, three gravities), `matter-2-gravity-walls.png` (walls
against g), `matter-2-storeys-g0.5.png`, `-g1.png`, `-g2.png` (storeys against rent),
`matter-2-substitution.png` (elasticities, each element scarcer), `matter-2-mithril.png` (mithril's
worlds against ours).
