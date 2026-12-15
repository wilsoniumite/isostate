# Farm size and machines that come whole: the horse, the farm's own steam set and the contractor's

Written on 15 December 2026, one of the mends of matter's route (`matter-route.md`), after work found its place
(`matter-draught.md`). It lands asleep, behind a switch of its own, `p.era.farms`, born off: with the switch off
every number matter prints is what it printed before, to the digit. Nothing in the game moves; the game reads
nothing of matter's yet.

## In short

- **What was wrong.** With work given its place, the steam traction engine took all of matter's draught from
  1860: 105 MJ a head against the horse's 0.05 on the generic endowment, every switch off. History has no such
  sweep: horses used for agriculture in Great Britain rose from 1.27 million in 1870 to 1.55 million in 1910,
  and steam ploughing peaked at a little over 600 pairs of engines. The cause, read in the code: matter bought
  the steam set by the megajoule, as if a farm could own a sliver of one. Its price of £1,600 was spread over a
  working year of 1,200 hours whoever bought it, so a farm of 60 tilled hectares paid a thirteenth to a
  twentieth of the plant it would have paid for a set of its own. And the set's draught served everything: the
  reaper, the drill, the cart and the wagonway, where the real set did one thing, pull a plough by cable.
- **What this piece does.** A farm's tillage, a hectare ploughed once and harrowed once, becomes a good of its
  own for each of six sizes of holding, read from the census of 1851. Each class's tillage is made in three
  ways: by the farm's horses; by the farm's own steam set, whose price is charged over the hectares a holding of
  that size can give it; or by a contractor's set, used its whole year but paying for its moves from farm to
  farm. The crops of the two horse methods give up their tillage and take a hectare of it in the classes'
  shares. The traction engine's general draught is closed, so the set does only the work it did.
- **What emerged** (the generic endowment, `examples/farms.rs`):
  - **The farm's own set is never worth having.** Its factor, the set's 486 hectares a year over a holding's
    tilled hectares, runs from 3.4 on holdings of 700 acres and more to 162 on those under 50 acres, and the
    set costs 44 to 1,080 hours a hectare against the horse's 42. Own sets till 23 to 41 hectares a year in the
    whole region, all on the largest holdings.
  - **The contractor's set takes the field.** It tills a hectare for 28.4 to 29.1 hours, less than the horse's
    42.2, on every size of holding, so it tills 99 per cent of the hectares from 1860 to 1910 with every other
    switch off, 92 to 95 per cent with the route's six on at r 0.06, and 75 to 81 per cent at r 0.12. Hire is
    all of steam's hectares, as the Museum of English Rural Life says it mostly was.
  - **The horse keeps the rest of the field.** With the general traction engine closed, the horse draws the
    reaper, the drill and the cart again. Its share of the field's work (draught in every use, steam's tillage
    at ploughing's draught a hectare, and the tractor's own engine) is 0.94 in 1860 and 0.86 from 1880 to 1910,
    against 0.0005 with the switch off. Matter's working horses come to 0.044 a head in 1860 and 0.020 a head
    from 1880 to 1910, against Great Britain's 0.048 to 0.038 and England and Wales's 0.035 to 0.029.
  - **Missed, with its cause:** steam tills 92 to 99 per cent of matter's hectares where history's 600 sets at
    the peak could have tilled about 7 per cent of Great Britain's. The contractor's set is simply cheaper a
    hectare than the horse, as the reports of 1870 and 1872 said it was; what kept the horse on the field is
    not in this piece (below, "What is left").
  - **The tractor overtakes the horse in 1920**, as on main, in every run.

## What was built

All of it in `crates/isostate-matter`, under `p.era.farms` only, written at build time by `src/farms.rs` (called
by `era::build` after drilling and before plant, so that plant's pass sees the new rows):

- **The goods.** `prod:tillage:<class>`, a hectare tilled on a holding of that class, one for each of the six
  classes. A product, not an energy good, so `history::energy_by_source` never counts it. Its rows have the class
  `tillage`, whose kind (`data/kinds.toml`, neighbour "farm", keyed) copies the crops' fields, since this is the
  crops' own ploughing taken out of their rows.
- **By horses**, one row for each class: tillage's draught (66.45 MJ a hectare, times `draft` as the crop's own
  draught is, so that on a world of other gravity the two move together), the ploughman's 15.76 hours a hectare
  and the fifth of them the crop row carried as plant (his plough and harrow).
- **By the farm's own set**, one row for each class, under the key `traction_engine` (1859): the set's crew of 4
  for its 2.47 hours a hectare; its steam aboard at the set's power, 34.9 MJ an hour (draught.rs's estimate, the
  power at the rope of the 13 nominal horse-power set); the farm's water-cart, a man and a horse for the set's
  hours; the harrowing after it, by horses; and the set's plant through `plant::charge(value, life, r, factor)`
  with its factor the set's hectares a year over the class's tilled hectares a year, at least one. The wear alone
  with `p.era.plant` off, as matter's stated rows are, and the interest too with it on.
- **By a contractor's set**, one row for each class: the same, its factor one, but each visit costs the set the
  hours of moving in and setting up (15 minutes) and of taking up again (8 minutes), and a visit serves one field
  of at most 30 acres, or the holding's year of tillage if less. So hire pays more a hectare on a small holding,
  by a cause, not by a threshold: 29.1 hours on holdings under 50 acres, 28.4 on those of 100 acres and more.
- **The crops.** Each crop row by plough and sickle or by reaper and thresher (`draught::movers` names them) gives
  up, for each hectare it takes, tillage's 66.45 MJ of draught (times `draft`), the ploughman's 15.76 hours and
  their 3.15 of plant, and takes instead each class's share of a hectare of tillage. The shares sum to one. No
  row goes below nought: the lightest keeps 233.6 of its 300 MJ of draught a hectare and 38.7 of its 54.5 hours. The tractor and
  combine is left alone.
- **The traction engine's general draught** is given a key no year grants (`farms::NEVER`), so the row keeps its
  index and its numbers, and no decade allows it. Its road haulage goes with it, until a carriage piece writes a
  road locomotive.
- **The horse's interest.** Under the switch with `p.era.plant` on, the horse in harness and the horse gin pay
  interest at r on their value, $189, Bulletin 560's average for the New York farms whose keep draught.toml
  reads, as that file said they would.

`examples/farms.rs` runs the history twice, the switch off and on, every other switch as `--set` gives it, and
prints the run's checks for each, the field's work by maker, tilled hectares by maker and class, each class's
costs a hectare at 1860, 1880 and 1900, matter's working horses a head beside history's counts, steam's share of
tilled hectares beside the sets history counts, and the tractor's decade. `tests/farms.rs` holds the switch off
to writing nothing, and on to a whole hectare of tillage for every horse crop, no year allowing the general
traction engine, each factor its stated ratio, atoms and books at a step, bit-identical prices at one and four
threads, and a kind for every new row.

## The classes and their sources

Every number is in `data/farms.toml` with its source, the page or table read, and the date it was read, each
committed before the first run that read it. The choices between sources were made before any run.

| class of holding | farms | acres | share of the land | mean, acres | tilled, ha a year | own set's factor |
|---|---:|---:|---:|---:|---:|---:|
| under 50 acres | 97,800 | 2,141,990 | 0.0868 | 21.9 | 2.99 | 162.3 |
| 50 to 100 | 44,558 | 3,206,451 | 0.1299 | 72.0 | 9.83 | 49.4 |
| 100 to 200 | 45,752 | 6,555,600 | 0.2656 | 143.3 | 19.57 | 24.8 |
| 200 to 500 | 30,047 | 8,821,100 | 0.3574 | 293.6 | 40.10 | 12.1 |
| 500 to 700 | 3,076 | 1,802,300 | 0.0730 | 585.9 | 80.04 | 6.07 |
| 700 and upwards | 2,038 | 2,152,050 | 0.0872 | 1,056.0 | 144.24 | 3.37 |

- **The holdings:** the *Census of Great Britain, 1851*, Population Tables II, vol. I, Report, Table 35 and the
  text under it (p. lxxx to lxxxi), England and Wales, 223,271 farms that returned their acreage. The census is
  a different enquiry from the agricultural returns that count the horses, and finer among the large holdings,
  where a set's threshold lies. The census itself put each class's acres at its farms times the class's
  mid-point, so a class's mean is that arithmetic. One distribution is held for every decade: before 1859 only
  the horse tills, so every class's tillage costs the same and the distribution moves no price.
- **The share of a holding tilled each year:** 0.3375, Great Britain's arable less its clover and rotation grass,
  over its land under crops and grass, from the *Agricultural Returns* of 1900 (15,708,000 acres of arable,
  4,759,208 of rotation grass, 32,437,000 under crops and grass). 1900 is the year that volume parts rotation
  grass for all three countries. Arable fell by one acre in seven from 1870 to 1900, so the share is low for the
  decades of steam's rise, which is the cautious side against the set. These are the returns, the enquiry the
  horse rulers come from, by another table.
- **The horse's hours:** H. H. Mowry, *A Normal Day's Work for Various Farm Operations* (USDA Department Bulletin
  3, 1913): a two-horse walking plough, 14 inches at 6 inches deep, 1.80 acres in 9.65 net hours (Table II), and a
  two-horse spike-tooth harrow, 8 feet, on freshly ploughed land, 9.50 acres (Table VI); a hectare tilled is
  ploughed once and harrowed once, Mowry's own example for small grain. Chosen over Stephens' *Book of the Farm*:
  one survey of thousands of reports with its net hours stated, from the place and years of the horse's keep in
  draught.toml (Bulletin 560, 1911 to 1914). Tillage's draught is 66.45 MJ a hectare (ploughing 55.87), smaller
  than the 300 the plough and sickle took in all.
- **The set:** its price, crew, power, days, hours and life are draught.toml's (J. H. Van Alen, *Steam
  Cultivation in England*, 1872). Its ploughing rate is Van Alen's average, an acre an hour of stiff clay,
  ploughing apart from cultivating: 485.6 ha in a working year of 1,200 hours. The set ploughs; the harrowing
  after it stays the horses', since no source opened gives a set's own rate of harrowing. Its water is carted
  by the farm, a man and a horse for the set's day (J. Snowball, "Reports on steam cultivation by machinery let
  by the landlord ... on the Northumberland estate", *Journal of the Royal Agricultural Society of England*, 2nd
  series, 6, 1870: "a man, and one, or perhaps two horses per day", the lower taken).
- **The contractor's moves:** 15 minutes to travel half a mile and take up position, 8 to take up again (Van
  Alen, the pair of 13 horse-power engines at the Wolverhampton trial: a show, so the least a move takes); a
  visit serves one field of at most 30 acres (the Acklington tenants' rule in Snowball's second report). Every
  class may hire: the contract system "alone seems likely to carry steam culture within reach of innumerable
  small farmers" (Van Alen).
- **Rule 5, the overlaps:** the tilled share comes from the same returns as the horse rulers (another table);
  the steam ruler's hectares rest on Van Alen's acre an hour, the rate the set is built from; and the peak of 600
  pairs is read from the Wikipedia page draught.toml read for the steam plough. No other rate shares a source
  with a ruler. Of the hours a hectare the new rows write, the set's life, its power at the rope and the pound
  in dollars are estimated (draught.toml's), the rest sourced.

## What moved, with each command

Every run below is `cargo run --profile work -p isostate-matter --example farms -- [--land FILE] [--set ...]`,
which prints the switch off and on side by side. "The six" is `--set p.era.tasks=1 --set p.era.plant=1 --set
p.era.carting=1 --set p.era.back=1 --set p.era.reach=1 --set p.era.drilling=1`. Area 22 is the played area of
seed 22 (`crust_planets --seeds 22 --lands DIR`).

**The checks.** With the switch on, alone and with the six, on both regions and at r 0.06 and 0.12: atoms on the
menu built 2.8e-14 mole; books 1.0e-13 in every decade; no NaN price; no unmet good. The history run's
`run.csv` is the same to the bit at one thread and at the default, with farms alone and with the six. The
linear programme (`history -- lp --set p.era.farms=1`) is Optimal in every year from 1750 to 2050; at 1900 it
finds 0.9836 of the run's hours, as on main. Decades at the cap of 150 rounds: farms alone changes none on the
generic endowment (1900, main's own); with the six it ends the cap at 1900 and brings it at 2010 and 2020; on
area 22 with the six at r 0.12 it adds 1880, 1920, 1930, 1960 and 1970. The run is no dearer to make: its
processor time lies within the noise of a shared machine (15 to 29 s against main's 16 to 26 s).

**The field, generic endowment, farms alone:**

| year | horse's share of the field's work, off | on | steam's share of tilled ha | working horses a head |
|---|---:|---:|---:|---:|
| 1850 | 1.00 | 1.00 | 0 | 0.042 |
| 1860 | 0.0005 | 0.938 | 0.992 | 0.044 |
| 1870 | 0.0005 | 0.942 | 0.992 | 0.049 |
| 1880 | 0.0005 | 0.863 | 0.992 | 0.019 |
| 1900 | 0.0004 | 0.863 | 0.993 | 0.020 |
| 1910 | 0.0004 | 0.863 | 0.993 | 0.021 |
| 1920 | 2.4e-7 | 0.0002 | 0.993 | 0.000 |

The horse's fall from 1870 to 1880 (105 to 42 MJ a head) is main's own: the traction engine's draught falls from
116 to 48 the same decade with the switch off.

**With the six:** at r 0.06 steam tills 0.92 to 0.95 of the hectares from 1860 to 1910 and the horse's share of
the field's work is 0.95 in 1860 and 0.87 from 1880; at r 0.12, 0.75 to 0.81 and 0.96 then 0.89. The set's
interest at r is a larger share of its cost than the horse's interest is of the horse's, so a higher rate gives
the horse back a quarter of the field. **Area 22** is close to the generic endowment until 1900 (the horse's share 0.936 in 1860, 0.863 from 1880); in
1910 a man's draught appears (13 MJ a head), the horse's share falls to 0.55 and own sets till 1 per cent of the
hectares, all on the largest holdings, most likely as the area's farmland fills and its rent falls on the
horse's fodder (not tabled by class in 1910).

**The card** (`core_card --set p.era.farms=1`, against main's every switch off): the ten works print the same but
for the median of the short day, 0.77 to 0.78; no bank moves at any step, since earth moved by hand is not the
cheapest earth after 1859; at 1900 a rock cutting of 67 m goes from 10.02 to 10.05 hand-months a metre and a km
of tunnel from 4.50 to 4.54; at 1950 a km of tunnel from 2.84 to 2.89, and the depth from which a tunnel beats a
cutting from 32 m to 34 m. With the six, the horse's interest moves the banks of 1750 and 1800 (a bank of 30 m
from 16.07 to 16.71 hand-months a metre).

## The rulers, met and missed

Rulers, never targets. No number was chosen or changed after a run.

- **Working horses a head.** Matter, generic, farms alone: 0.049 in 1870, 0.019 to 0.021 from 1880 to 1910. Great
  Britain's horses used for agricultural purposes (Hansard, written answer of 8 October 1924), over Great
  Britain's people: 0.049 in 1870 to 0.038 in 1910. England and Wales's horses used for agriculture (Vision of
  Britain, the agricultural census), over its people: 0.035 in 1871, 0.030 in 1891, 0.029 in 1901. The second is
  the nearer ruler: it counts the horses at farm work, where the first adds mares kept for breeding and unbroken
  horses, which give no draught. Matter sits at two thirds of it from 1880. Met in its order, missed by a third.
- **The horse keeps the field after 1860.** Met for the reaper, the drill and the cart: the horse gives 86 to 94
  per cent of the field's work until the tractor. Missed for the plough.
- **Steam's share of tilled hectares.** The ruler: a little over 600 pairs at the peak in the First World War
  (Wikipedia, "Steam plough"), at matter's set's 485.6 ha a year over Great Britain's tilled land of 1900, about
  6.6 per cent; and at most 100 serviceable sets in England and Wales in March 1940 (Hansard, written answer of
  13 March 1940), at least 1.1 per cent. This ruler rests on a rate matter's set shares. Matter: 99 per cent
  (farms alone), 75 to 95 per cent with the six. **Missed, by a factor of ten or more.**
- **Hire against own.** "Most steam ploughing and cultivation was undertaken by contractors" (the Museum of
  English Rural Life, "John Fowler"). Matter: hire is 99 to 100 per cent of steam's hectares. Met, by cause: a
  holding's own set carries 3 to 162 times the set's plant a hectare.
- **The tractor** (Olmstead and Rhode 2001: American horses and mules peaked in 1918, tractors about a million by
  1929): matter's tractor overtakes the horse in 1920, as on main.

**Why steam ploughs too much.** The contractor's set tills a hectare for about 28 hours where the horse takes 42,
and 34 even when the horse's draught is priced at its feed and care alone, the standing keep of a team kept
for the harvest left out. Snowball's own sum for Acklington agreed (steam £494 a year against £900 for the
horses' ploughings of 400 acres). The set's advantage is real in the sources; what kept it to a few per cent of
the land is what matter does not hold:

- **The team kept anyway.** A farm kept its horses for the harvest, the drilling and the carting, so their
  ploughing cost it only the extra feed of a working day. Matter's horse carries its whole year over the hours it
  works, in every use. Snowball's tenants kept seven to eleven horses a farm and cut a quarter of them.
- **Field size, slope and soil.** The set worked best "where the land was flat and fields larger, typically in
  the eastern counties" (the Museum of English Rural Life). Matter's field is one flat field of every size.
- **The season.** Ploughing waits on the weather, and a contractor's set is wanted on every farm in the same
  weeks; the Acklington rules ration it by lot. Matter's set works its 1,200 hours wherever they fall.
- **Moving.** The contractor's move here is a show trial's 23 minutes for half a mile; real moves between farms
  were longer and the set's year shorter (Snowball's set ploughed 563 acres in its first year, against matter's
  set's 1,200).

## What is left

- **The tractor and combine** carries no machine but its engine's wear and is chosen as a whole method, so a
  holding's size cannot enter it here; its class shares must enter at the method's level.
- **The reaper**, likewise.
- **The threshing**, which stands where it was.
- **The team kept for the harvest**: the horse's keep charged over its year as if the team could be cut back
  when the plough goes to steam.
- **Field size, slope and soil**, and the season's rationing of a contractor's set.
- **Matter's hay** is written by the same methods as its wheat, so its rows take tillage too, though a meadow
  is not ploughed every year.
- **The road locomotive**: the traction engine's road haulage is closed with its general draught until a
  carriage piece writes one.
- **Area 22's 1910** wants its class table, to say why the man's draught and the own set appear there.

## What it means for the compile

A machine that comes whole is priced by who can use it how much: the set's factor is a fixed fact of the farm,
read from a source, not a feedback on output, so it cannot swing as the least size did (`matter-plant.md`). This
is the first matter-side case of step 5's outline, "flows smooth, stocks lumpy": the plant comes in whole
lumps, and the size of the user sets how much of a lump each unit carries. The compile can carry it as it
stands: a good per size class of user, a row per way of serving it, and the class shares on the rows that take
it.
