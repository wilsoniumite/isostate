# Plant bills: the works behind matter's processes, in goods, with a life and a least size

Written on 11 December 2026, for the route's mend "plant as a bill of goods with a life and a least size"
(`matter-route.md`, "Also mended in the crate"). It is data and a reader, asleep: nothing reads a bill until
`p.era.plant` is on, and with every switch off matter prints what it printed before. The bills were written
into `crates/isostate-matter/data/plant.toml`, each number with its source or the reason it is estimated, and
committed before any run printed a charge, so that no number in them can have been chosen to make a result
come out.

**What is in it.** Eighteen bills over eleven of matter's 51 kinds of process. **Five are sourced**: the
charcoal blast furnace, the coke blast furnace and the same with its hot-blast stoves, the brickworks and the
vitriol works' lead chamber. **Thirteen are estimated**: six from works their sources describe but do not
weigh in full (coke ovens, the colliery, the puddling furnace and forge, the copper works, the cotton mill, the
stamps), one adding a part to an estimated bill (the charcoal furnace with stoves), and six copied from the
nearest sourced bill by a rule written before it was applied (lime, the other ceramics, salt, alkali, the other
heavy chemicals, steelmaking). Ten books were opened, all on archive.org and all out of copyright; three more
were opened and not used. A bill counts as sourced only where its make is read and the line that carries most of
its mass is read whole: so the colliery, whose walling is Pamely's to the inch but whose depth is ours, is
estimated.

## What a bill is, and what the plant piece takes from it

A bill is one works, as a source describes it: its goods (kilograms of stone, brick, iron, lead, timber and
machinery), the hours to build it, its life in years, the part of it that lasts less than the whole (a winding
rope, a stove's pipes, a mill's machinery), its make a year and the least such works at work in its time.
`src/plant_bills.rs` divides goods and hours by the make, so that `Bill` is for each unit of the row's own good
made a year, as the hooks' stub says (`docs/designs/matter-era.md`, the units paragraph): one unit of
`prod:plant:<key>` is the plant of a works able to make one unit of its good a year, and the plant piece
converts nothing. A part that lasts less than the works is provided the works' life over its own life times
(a rope of two years in a colliery of fifty: 25 times), after the pattern of `Mat::renewals`, so that each part
wears at its own rate under one life.

`bill_for(m, d, pr, r)` finds a row's kind (`kinds.rs`) and, among the bills of that kind, the most narrowly
refined one whose refinement holds for the row: a template, a material made, a class, a piece of the name or a
key needed. The stub's `Bill` is unchanged. Beside it the module gives the file as read (`file()`, `data_of`),
a bill worked out from any file (`compute`, which the tests use with test bills), a row's bill's key
(`key_for`), how a bill's good is found in a menu (`good_of`), and the check that every line carries a source
(`unsourced`).

**The refined keys**, which the batch must see, since the plant piece names one product `prod:plant:<key>`
for each: `ironworks:blast furnace:charcoal`, `ironworks:blast furnace:charcoal, hot blast`,
`ironworks:blast furnace:coke`, `ironworks:blast furnace:coke, hot blast` (by the template and the row's name),
`ironworks:wrought_iron` (by the material), `charcoal and coke:coke` (by the name), `ceramics and glass:brick`
(by the material), `heavy chemicals:the lead chamber` (by the name), `heavy chemicals:soda` (by the class) and
`cloth:mill` (by the key `mule`). The other bills are keyed by their kind's name alone. The ironworks kind
holds four bills of the blast furnace and one of wrought iron; its cupola rows have none.

**Machinery.** The colliery's winding gear, the brickworks' clay mill and the cotton mill's frames and gearing
are `prod:machinery:<kind>`, matter-machines' kilograms of finished machinery, whose fitting hours are in the
product already. That piece is not on this branch's base: on a menu without it, `good_of` prices machinery as
cast iron, kilogram for kilogram, and says it has done so, so that a bill is never left without a price. The
test of goods' names checks the names against matter-machines' five kinds as first written; the batch runs it
again after merging main, when the menu has them.

## Nothing counted twice

Each bill leaves out what its rows already take as goods: a furnace's refractory lining above 1000 C (the good
`prod:furnace:<band>`, machines.rs), the engines, wheels and horses whose work the rows buy (blowing a furnace,
winding and pumping a pit, lifting the stamps, driving a mill), the carts and wagons that bring ore and coal
(matter-carting's), and a well's boring (matter-depth's). The coke oven's fire-brick is on its bill, because
the coke row works at 1000 C and takes no lining good. The winding drum, headgear and ropes stay on the
colliery's bill; the stamps' frame and heads stay on theirs. Which tasks are bought as work and which a works'
own plant carries rests on the matter session's decision of 11 December 2026 on two ways machines come, made in
planning and not by the designer, who may overrule it.

## Conversions, wages and lives

A long ton is 1,016.05 kg, a short ton 907.18 kg, a perch as Overman counts it 25 cubic feet. A mass from a
volume takes the density of matter's own material (ashlar 2,400 kg/m3, brickwork 1,900, cast iron 7,200 and
so on). Where a source gives the cost of building in money, only the part it gives as labour becomes hours,
by a day wage of the same place and decade: Overman's stack was laid for 664.75 dollars of labour, and
Trautwine gives common labour in the eastern states at a dollar a day of ten hours from 1825 to 1845, so 6,648
hours. Where no source gives the hours, they are matter's own building rates for the material
(`materials.rs`: masonry 12 hours a tonne, metal 25, timber 30, over the material's workability) and the line
says so. Dobson's kiln cost 30 to 60 pounds, "the value of the materials being almost nominal", so labour; but
no wage of Nottingham in 1850 was opened, so its hours are matter's rate, estimated. A life read as a yearly
rate of depreciation is one over the rate: Matheson's 5 per cent on capital value for blast furnaces is 20
years, his 3 per cent for factory buildings 33, 4 per cent for buildings of rough usage 25, 7.5 per cent for
machinery 13.3.

## Each works

**The charcoal blast furnace** (Overman 1851, pp. 154-165). A stone stack 35 ft high, 30 ft square at the base,
on a foundation of 200 perches, its rough wall nearly 600 perches, bound by twenty wrought-iron binders of 3 by
3/4 in and eight bars, a cast top plate and a trunnel-head chimney of brick: 1,359 t of stone, 35 t of
brickwork, 2.9 t of wrought and 2.4 t of cast iron. It makes 16 to 18 long tons a week; we take 40 weeks in
blast, an estimate. Life 20 years (Matheson). Least: the stack itself, the smallest he describes. Left out: the
in-wall, hearth and boshes (the lining), the blowing engine.

**The coke blast furnace** (Truran 1863, pp. 28-39, 95). A 50 ft furnace of 275 cubic yards inside has about
1,250 cubic yards of masonry in its stack: 2,294 t. Dowlais's makes 90 tons a week; the anthracite furnace of
112 yards, 50 tons, is the least. Laying is Trautwine's rubble rate, 1.2 day's wages a cubic yard. Binders and
mantles are estimated. **With hot blast**, the Dowlais stoves (Truran, pp. 46-47): three to a furnace, each of
two cast mains 14 in bore and 26 vertical pipes giving 1,001 square feet of heating surface, walled in brick:
68 t of cast iron (the pipes' metal estimated, renewed every five years, since a burnt-out pipe is "a matter of
very frequent occurrence") and 180 t of brickwork (estimated). The charcoal furnace with stoves takes the same
stoves a unit of iron, estimated.

**The puddling furnace and forge** (Truran, pp. 262, 266; Overman, p. 341), estimated. A boiling furnace makes
18 tons a week on average, Staffordshire's 10 (the least). A double squeezer's castings weigh 21 tons 18 cwt,
and a squeezer will squeeze 100 tons a week: a share of 18 in 100, renewed every 8 years (Matheson's 10 to 15
per cent for rolling-mill machinery). The furnace's own ironwork and brickwork and the forge's roof are
estimated. Bloomery and finery rows take the same bill.

**Coke ovens** (Overman, pp. 125-128), estimated. The Northumberland and Lemington oven: a hearth of 10 by 12
ft, 3 ft to the arch, rough walls of common brick 2 ft thick, four in a line, lined with fire-brick, charged
with 2 to 3 tons, burnt 10 to 12 hours and cooled 8 to 10; 100 lb of coal give 53 lb of coke. The crown, floor
and lining are worked from the drawing's sizes. Life 25 years (Matheson's rough usage, taken for an oven).

**The colliery** (Pamely 1904, pp. 25-26, 48-49; Matheson, p. 107), estimated. Two shafts finished 15 ft
across, dug 17 ft 6 in, walled with 13 in of brick; headgear of pitch pine 12 to 16 in square, uprights 30 to 70
ft. Matheson's colliery gets 5,000 tons a week for fifty weeks on a term of fifty years. The depth (300 m), the
second shaft, the winding gear's weight and the ropes are estimated, and so are the hours of sinking: 13,407 m3
of rock at the dearer end of Trautwine's quarrying rate, 4 day's wages a cubic yard, 701,453 hours, the
largest single number of hours in the file. Every underground mine takes this bill, metal mines too.

**The brickworks** (Dobson 1850, pp. 79-89). Six moulders at 1,300 a day make 46,800 bricks a week, burnt in
two kilns of 36,000, each fired twice every three weeks; a kiln of 25,000 "will require rather more than that
number of bricks for its erection"; a burnt brick weighs about 7 lb 15 oz. The yard has 120 yards of hovel 6
yards wide, 1,200 square yards of floor and a clay mill. The season (26 weeks), the hovel's build and the floor
are estimated. Least: one moulder's season.

**The lead chamber** (Lunge 1879, pp. 270, 292, 295). A chamber of 100 by 20 by 20 ft has 8,800 square feet of
lead, of 6 lb to the foot (7 for the ends, top and first chamber), "sufficient for a chamber to last ten years".
Schwarzenberg's 22.8 to 32 cubic feet of chamber for each pound of sulphur burnt a day gives, at 27, 2.1 t of
acid a day by the formula's 3.06 lb of acid a pound of sulphur; 350 days are ours. The timber frame is
estimated. Left out: the burners, the Glover and Gay-Lussac towers, the boiler.

**The copper works** (Percy 1861, p. 501), estimated. A works of 1775 to smelt 4,732 tons of ore a year for
473 tons of fine copper needed 11 calciners, 21 smelting furnaces, 2 refineries and a spare calciner. Percy
gives no furnace's ironwork or brickwork: each is taken as the puddling furnace's estimate. Every roasting and
smelting row takes it, a kilogram of its good for a kilogram of copper.

**The cotton mill** (Montgomery 1840, pp. 184, 191, 202), estimated. Two granite mills of three stories, 118 by
44 and 90 by 40 ft, with about 4,000 spindles and 170 looms; a mill of 5,000 spindles makes a ton of goods a
day, 300 tons a year; the Shetucket factory of 1,650 spindles uses 14,000 lb of cotton a month (the least).
The walls' thickness, the floors and the machinery's weight are estimated. Every row spun on the mule takes it,
by the square metre at matter's 0.15 kg of cotton cloth a square metre. Hand rows have no bill.

**Stamps** (Richards 1909, pp. 86, 484), estimated. At the Homestake stamps weigh 900 lb new and crush 4 tons
each in 24 hours; recent mills set the mortars on concrete. The mortar, cams, frame and block are estimated.
The crushing rows take it.

**Copied by the rule.** Written in `data/plant.toml` before it was applied: a kind with no works opened takes
the nearest sourced bill a unit of throughput, the mass its works handle; where the nearest bill's good is its
own throughput a unit stands for a unit, and where it is not the source's own ratio of good to charge scales it
(Percy's 473 tons of copper from 4,732 of ore: alkali's reverberatories take a tenth of the copper works a
kilogram). So lime, the other ceramics and salt take the brickworks', alkali a tenth of the copper works',
the other heavy chemicals the lead chamber's, steelmaking the forge's. The first print found two faults in the
rule as first written, and they were mended before any number was read for this page (git log shows the
order): the dressing floor copied from the stamps charged a kilogram of concentrate as a kilogram of ore, and
refining by fire copied from the copper works charged copper's works twice. Both kinds now have no bill.

**Kinds with no bill keep their plant hours**: 40 of 51, among them the open pits, wells, the dressing floor
(picking, gravity and washing, magnets and flotation), refining by fire, leaching, electrolysis, the special
steels, food, the services and every kind whose rows carry their own durable goods (engines, carriage, vessels,
structures, buildings, tools). The plant piece reports the mixed state this leaves.

**Opened and not used**: Johnson, *Blast-furnace Construction in America* (1917), for a furnace of 1900 with
its stoves: no weights were found in the time; Ure's *Dictionary* (1840), which gives Schonebeck's 22 salt
pans of 400 to 1,250 square feet and not their make; and the Bureau of Labor Statistics' history of wages,
which archive.org lends only and could not be read. Nothing was taken from a ruler's source.

## The charges against today's plant hours

`cargo run --profile work -p isostate-matter --example plant_bills` (Earth, the generic endowment, every era
switch off; the history run's own prices, at work in each decade; r = 0.06 from `p.era.r`, 0.12 beside it).
A bill's value is its goods at their prices and its building hours, a unit of good a year of capacity; its
yearly charge is (r + 1/life) times the value. Hours a unit of the row's good:

| bill | sourced | life | charge at 1750 | at 1900 | at 1900, r = 0.12 | today's plant hours (median of its rows) | ratio at 1900 |
|---|---|---|---|---|---|---|---|
| blast furnace, charcoal | yes | 20 | 2.02e-3 | 1.98e-3 | 3.05e-3 | 2.00e-3 | 0.99 |
| blast furnace, charcoal, hot blast | no | 20 | 2.49e-3 | 2.37e-3 | 3.67e-3 | 2.00e-3 | 1.19 |
| blast furnace, coke | yes | 20 | 5.72e-4 | 5.60e-4 | 8.65e-4 | 2.00e-3 | 0.28 |
| blast furnace, coke, hot blast | yes | 20 | 1.04e-3 | 9.56e-4 | 1.48e-3 | 2.00e-3 | 0.48 |
| wrought iron (puddling and forge) | no | 20 | 5.88e-4 | 5.20e-4 | 8.04e-4 | 5.39e-3 | 0.10 |
| coke ovens | no | 25 | 9.30e-4 | 8.72e-4 | 1.40e-3 | 1.41e-3 | 0.62 |
| underground mines | no | 50 | 3.05e-4 | 2.88e-4 | 5.05e-4 | 5.00e-4 | 0.58 |
| brick | yes | 25 | 3.93e-4 | 3.73e-4 | 5.98e-4 | 2.15e-3 | 0.17 |
| the lead chamber | yes | 10 | 6.84e-4 | 5.90e-4 | 8.11e-4 | 3.08e-3 | 0.19 |
| roasting and smelting | no | 20 | 1.64e-2 | 1.53e-2 | 2.37e-2 | 4.85e-3 | 3.16 |
| cloth spun on the mule (a m2) | no | 33.3 | 9.80e-3 | 9.46e-3 | 1.58e-2 | 6.26e-2 | 0.15 |
| crushing | no | 13.3 | no price | 2.68e-5 | 3.87e-5 | 2.50e-4 | 0.11 |
| lime and cement | no | 25 | 3.93e-4 | 3.73e-4 | 5.98e-4 | 2.44e-3 | 0.15 |
| ceramics and glass | no | 25 | 3.93e-4 | 3.73e-4 | 5.98e-4 | 3.03e-3 | 0.12 |
| salt works | no | 25 | 3.93e-4 | 3.73e-4 | 5.98e-4 | 2.55e-4 | 1.46 |
| alkali (soda) | no | 20 | 1.64e-3 | 1.53e-3 | 2.37e-3 | 2.27e-3 | 0.67 |
| heavy chemicals | no | 10 | 6.84e-4 | 5.90e-4 | 8.11e-4 | 2.60e-3 | 0.23 |
| steelmaking | no | 20 | 5.88e-4 | 5.20e-4 | 8.04e-4 | 2.77e-3 | 0.19 |

The picture, `charges.png`, sets the three columns side by side on a log scale, a row a bill.

**Coverage.** 1,400 of the menu's 21,768 rows have a bill. Of the rows at work in the history run, 357 of 961
have a bill at 1750, 427 of 1,215 at 1850 and 676 of 3,571 at 1900. They carry little of the plant hours at
work: 2.3 per cent at 1750, 7.5 at 1850 and 2.6 at 1900 (plant hours are 12.6, 8.3 and 8.4 per cent of all the
run's hours). The rest sit on the kinds with no bill. Of the
yearly charge on those rows, 100, 99.0 and 99.2 per cent rests on estimated bills, almost all of it on the
copper works' estimate, which 238 rows at work take at 1900. At 1750 the crushing rows at work, 128 of them,
have no price: their bill is a mill of 1905, of concrete and steel, which 1750 cannot make.

## What emerged

- **The sourced bills charge less than today's plant hours, mostly by a factor of two to six.** The coke
  furnace's stack is 0.28 of its stated plant hours (0.48 with its stoves), the brickworks 0.17, the lead
  chamber 0.19. Matter's plant hours, the same again as labour in the chemical rules, are generous for works
  whose plant is stone and brick laid at a dollar a day. The charcoal furnace comes out at 0.99: a coincidence
  of a small stack and a short life, not a confirmation.
- **Interest at 0.12 instead of 0.06 adds about half** to every charge (a bill of 20 years: 0.17 against 0.11
  of its value a year).
- **The prices of 1750 and 1900 differ little** for these goods (stone, brick, iron, lead and timber change
  their price by a few per cent across the run), so the charge a unit is near the same at both dates. The era
  enters through which works a row is, not through the price of the works.
- **The copper works' estimate dominates the charge** wherever it is used: 35 furnaces for 473 tons of copper
  put 2.9 kg of brickwork and 0.58 kg of cast iron behind each kilogram of copper. Percy's count of furnaces is
  read; what a furnace weighs is not. It is the first bill to read against a source.
- **The bills' goods are mostly stone and brick.** Two kilograms of masonry stand behind each kilogram of
  charcoal iron and half a kilogram behind coke iron, but less than a hundredth of a kilogram of iron (six
  hundredths with the stoves of hot blast). Iron and steel built into works will move the iron ruler less
  than the bills' mass suggests: the carry builds masonry.

## What it means for the compile

The compile will write each kind's plant as a bill of goods with a life (`docs/designs/matter-core.md`, step
5's plants). This file is the first of those bills, and it shows where they are weak: the sources give a works'
dimensions and make far more often than its weight or its hours, so a bill is a source's drawing worked into
kilograms by matter's own densities, and its hours are matter's own rates. A works of 1900 (a coke furnace with
Cowper stoves, a steel works, a chemical works of contact acid and ammonia) is missing: every sourced bill here
is of 1850 to 1880, and the later rows take them as they are. The next bills to read are the copper works'
furnaces, a works of 1900 for iron, and the dressing floor, whose unit is the ore it handles and not the
concentrate it gives; the last asks the plant piece for a bill whose unit is a row's input, which its product
`prod:plant:<key>` a unit of good cannot carry. The cost recursion that prices the bills is Leontief's and
Sraffa's.
