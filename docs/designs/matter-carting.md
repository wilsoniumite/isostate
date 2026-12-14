# Matter's carting: from the pit to the works or to water, the pipelines, and the journey back

Written on 11 December 2026, one of the mends of matter's route (`matter-route.md`, the end of "The task
margin"; the hooks' contract is `matter-era.md`). Everything here is asleep behind two switches of matter's
own, `p.era.carting` and `p.era.back`, both off; with both off matter prints what it printed before, to the
digit. Nothing in the game moves.

## Why

Until now matter priced every mined good at the face. No row carried coal from the pit to the staithes, ore
from the dressing floor to the smelter or the quay, or stone from the quarry to the town; no cart, wagon or
ship came home; gas flowed free from its wells, and no pipeline existed. So the bridge to the game's content
read the game's raw goods at a sliver of the game's hours (matter's hours a unit over the game's, 1750: stone
0.008, clay 0.010, iron ore 0.06, coal 0.05). Some of that gap is carting, and some is the journey back. This
piece adds both as causes, written from sources, never as markups.

## What was built

**The lead** (`src/carting.rs`, under `p.era.carting`). A mined good is carted as tonne-km of a lead product,
each with one row of class `carriage` for each mode it may go by, taking a tonne-km of matter's own
`prod:carriage:road` or `prod:carriage:rail` (and, for oil, a pipe). So price chooses the mode in each year,
and the horse and cart, the wagonway, steam, the lorry and the pipe arrive through carriage's own rows, keyed
by their years: the era needs no factor. There are three lead products:

| product | what it carries | its modes | its journey back |
|---|---|---|---|
| `prod:lead:bulk` | coal, ironstone, stone, clay and peat, sold as mined | road, rail | empty, as mineral traffic ran |
| `prod:lead:ore` | a dressed ore's concentrate | road, rail | as general traffic: the Cornish wagons came back with coal |
| `prod:lead:oil` | oil from the field | road, rail, pipe | empty |

Gas takes the pipe alone (`prod:carriage:gas_pipe`), on its gas plant's rows: matter writes no cart or wagon
that carries gas at a well's pressure, and does not invent one.

One product for each lead, rather than a variant of every mine row for each mode, was chosen because it keeps
the mine rows as many as they were, so every side table keyed by row holds, and it leaves the dedup key's
question to the few rows carting writes itself.

**Where the mass travels.** A good history sold as mined takes the whole lead on its mine row, so its raw mass
goes, and its washing or crushing is done where it arrives: its dressing rows take no lead. An ore dressed at
the mine takes the lead on its dressing rows, for the concentrate. The ore's way from the face to its own
dressing floor is inside the works, matter-haul's lead, and is not carted here. So **no ore is carried
twice**. The price of that rule is a gap: a rich ore of a dressed kind that is smelted crushed, without
dressing, takes no lead at all (listed among the faults).

The rows are changed in place, after `add_row` filed them under their key. Only stage 1's `generate` writes
mine and dressing rows, before `principles::extend`, so no later row can be merged into a changed one by its
old key; the test `no_row_twice` checks that the menu holds no two rows alike. The lead is a product, with
no atoms, so a mine row stays nature's and the atoms' books are untouched; `add_row`'s scaling is not run
again and would not move, since a lead of a few kilometres is a few thousandths of a tonne-km a kilogram.

**Pipelines** (under `p.era.carting`). A line of matter's one pipe, the water main 0.3 m across
(`prod:pipe:water_main`, machines.rs), stands in for a line's own: a stated stand-in. Its pumping work is
friction in the pipe (Darcy and Weisbach, Blasius's friction factor below a Reynolds number of 100,000 and
Haaland's smooth pipe above), from the fluid's density and viscosity; its pipe is the line's metres over the
tonnes it carries in its life; its staff are a pumping station's. It is known with the oil industry
(`refinery`, 1859). A cost that cannot be computed writes no row: no price, never a free good.

| line | fluid | velocity | Reynolds number | work, MJ a t-km | tonnes a year | pipe, m a t-km | staff, h a t-km |
|---|---|---|---|---|---|---|---|
| oil | 840 kg/m3, 4.21 mPa s | 1.8 m/s | 108,000 | 0.135 | 2.31 million | 1.08e-5 | 1.41e-4 |
| gas | 10.5 kg/m3 at 1.57 MPa, 11.1 micro-Pa s | 10 m/s | 2.8 million | 2.33 | 0.16 million | 1.56e-4 | 2.03e-3 |

**The journey back** (under `p.era.back`) is written where the vehicles are, in `src/carriage.rs`, so that each
figure sits beside its reason; `carting::build` does nothing for it. Every road, rail and sea row adds its
travel again for each empty kilometre its mode runs for a loaded one, `empty / (1 - empty)`:

- on land, the crew's and the plant's hours and the wagon's wear by distance in full; the work of rolling for
  the tare alone (the load's share stays behind); and the way's wear at the tare's weight, since a rail and a
  road wear by the gross tonnes that pass (my decision, stated here);
- at sea, the crew's hours and the hull's wear in full, and 0.63 of the fuel: a ship in ballast displaces about
  half its laden displacement, and its resistance goes with its wetted surface, as displacement to the
  two-thirds;
- in the air, nothing: no source gives an aeroplane's empty running.

Loading is not added: these rows are travel alone, and a mass's handling at each end is matter-haul's. Where a
mode's mineral traffic ran emptier than its general traffic, a lead of mined goods takes the difference as more
tonne-km of the same carriage: 0.55 more on the road and 0.41 more on the rail for the bulk and oil leads.

The lines that matter-tend and matter-machines cite in `carriage.rs` (the horse and cart's tonne, the lorry)
keep their numbers; each vehicle's stated numbers and lives are where they were.

**Haulage between sites** (`src/haul.rs`): nothing added. Its figure is the core's: the port's freight, 0.015
coins over the 1750 wage (`crates/isostate-core/src/carriage.rs`), and the core's sourced rates are "what a
shipper paid" (`docs/rules/modes.md`, "What the figures include"). A freight charged for a load carried pays the
carrier's way home, whether he came back loaded or empty. So `Haulage::price` already pays the way back; a test
pins seven of its prices. Had it not, a method beside `price` taking the back-loads would have doubled the
travel share of the level term, and `sites_solve.rs` (:457-459, the haul columns' `Haulage::best` and its
price) would have called it.

**The spatial programme never sees the lead.** Its menu is stage 1's (`generate::top_down`), written without
`principles::extend`, so it has no carriage goods and `era::build` never runs on it; its own haul columns carry
goods between sites. The two cannot overlap today. If the compile ever joins them, it must give a site's mined
goods their lead only up to the site's own works or quay, and leave the rest to the haul columns, or a good
would pay for the same kilometres twice.

## The sources

Every number is in `crates/isostate-matter/data/carting.toml` with its source or its reason, committed before
the first run that read it. No source that gives one of matter's history rulers was read for a number here.

**The leads**, one for each group, written at build time. The lead written is the one history gives before the
railway: a lead that grew because carriage cheapened is location's answer, which the spatial programme gives,
not a table to fit.

| group | lead | from |
|---|---|---|
| coal to the staithes or the navigation | 4.8 km | the Lake Lock Rail Road of 1798, coal to the Aire and Calder (Wikipedia, "Wagonway") |
| ironstone of the coal measures | 4.8 km | estimated: got from the same measures as the coal |
| stone and clay to the town | 3 km | estimated: quarries and brickfields stood at a town's edge |
| peat | 3 km | estimated |
| dressed ore to water | 14 km | the Redruth and Chasewater Railway, 1825-26, the Gwennap mines' copper ore down to the ships at Devoran (Wikipedia) |
| oil from the field | 9 km | the Pithole pipe of October 1865 to the railroad at Miller Farm (Earth magazine, "Benchmarks") |
| gas from the field | 10 km | estimated: gas was little used before long pipelines (Wikipedia, "Natural gas") |
| brines and the sea | none | worked where they lie |

How the sources' leads spread across the eras (read by nothing): coal went 4.8 km by the wagonway of 1798, 40
km by the Stockton and Darlington Railway of 1825 (Dunn, 1844, "25 miles from Stockton to Witton Park"), and 172
km by lorry in Britain in 2025 (the Department for Transport's table RFS0103, though today's coal goes from
ports to power stations, not from pits). Mining and quarrying's goods go 64 km by lorry today, the non-metallic
mineral products 72 km. The leads grew tenfold and more as carriage cheapened.

**The journey back**, the share of a mode's kilometres run empty:

| mode | general traffic | mineral traffic |
|---|---|---|
| road | 0.31: Britain's lorries in 2025 (RFS0126) | 0.5: Gillespie's road-making (1853), pp. 129-130, after Morris (1841): the cart carting earth goes the lead and back empty |
| rail | 0.37: 63.4 per cent of American freight car-miles loaded, January 1929 (the NBER's series from the ICC) | 0.5: wagonways ran full to the water and brought the empties back (Wikipedia, "Wagonway") |
| sea | 0.37: estimated, as the railways' | 0.5: colliers came back from London in ballast (Wikipedia, "Collier (ship)") |

Today's lorries of mining and quarrying run 32 per cent empty and construction's 37 (RFS0126): hardly more than
the general 31. The cart's era's mineral traffic was emptier, and the leads written are that era's.

**Travel and loading.** Morris's formula (in Gillespie) gives the share of a cart's hours that is travel: 0.45
at a lead of 100 m, 0.89 at a kilometre, 0.98 at 4.8 km. Matter's carriage rows are travel alone, so the share
is read by nothing; it says that at the leads written, the rows' hours are nearly all of history's. No open
source for a wagon's, a boat's or a train's standing time was opened.

**The pipe.** The 1865 line's 81 barrels an hour through 5 cm gives 1.8 m/s; a light crude's density is 840
kg/m3 (37 degrees API, Wikipedia, "Light crude oil"); methane's viscosity is 11.13 micro-Pa s (Wikipedia, "List of
viscosities"). Estimated, each with its reason in the file: the crude's viscosity (heptadecane's 4.21 mPa s
stands in), the gas's velocity (10 m/s) and pressure (the stand-in main's rating), the line's life (40 years), its
hours of flow (6,000 a year), its staff and its pumps' efficiency (0.7).

## What was measured

Commands: `cargo run --profile work -p isostate-matter --example carting -- --out DIR` (the generic endowment)
and the same with `--land land-22.bin` (played area 22), each running every switch off, carting alone, back
alone and both. The bridge: `cargo run --profile work -p isostate-matter --example core_bridge` with
`--set p.era.carting=1`, `--set p.era.back=1`, both, and neither. matter-rulers' command was not on main when
this piece merged it, so the rulers were not run; the bridge's ratios are the measure against history here.

All numbers are hours of matter's own (labour and plant), a kilogram of matter standing for the game's tonne.
Region: the generic endowment unless played area 22 is named. Every ratio rests on rows nobody has yet read
against a source (matter-sources-apply has not landed).

**The raw goods at the works or the water** (the history run, its 1750 decade; "off" is at the face):

| good | off | carting | back | both | carting / off | both / off |
|---|---|---|---|---|---|---|
| stone (limestone) | 1.331e-4 | 4.722e-4 | 1.331e-4 | 8.893e-4 | 3.55 | 6.68 |
| clay (fireclay) | 1.266e-4 | 4.650e-4 | 1.266e-4 | 8.814e-4 | 3.67 | 6.96 |
| iron ore (ironstone of the coal measures) | 1.603e-3 | 2.148e-3 | 1.603e-3 | 2.819e-3 | 1.34 | 1.76 |
| coal (bituminous) | 1.603e-3 | 2.148e-3 | 1.603e-3 | 2.819e-3 | 1.34 | 1.76 |

(Ironstone and coal cost the same with every switch off: one method at one depth.) Played area 22 gives nearly
the same: stone 1.342e-4, 4.747e-4 and 8.934e-4; coal 1.607e-3, 2.155e-3 and 2.830e-3. From 1800 the lead
costs little: stone at the works is 1.061 of the face with carting and 1.115 with both, coal 1.008 and 1.015;
by 1900, 1.025 and 1.048 for stone, 1.003 and 1.006 for coal. The picture `carting-ratio.png` shows the fall.

**What carries the lead.** Price chooses rail from the first decade: horses on a wagonway of oak in 1750 and
1790, steam on 10 t axles from 1800, electric traction from 1870; oil goes by rail until 1860 and by pipe from
1870. Steam on rails in 1800 is the stand-in step's (it knows high pressure in 1800); history's first steam
railway to a staithe came in 1825, so the decades 1800 to 1820 understate carting.

**The bridge to the game's content** (`core_bridge`, matter's hours a unit over the game's, at M2's units,
1750; the brief's older figures were at the old units):

| good | off | carting | back | both |
|---|---|---|---|---|
| stone | 0.0001 | 0.0005 | 0.0001 | 0.0009 |
| clay | 0.0002 | 0.0007 | 0.0002 | 0.0013 |
| iron ore | 0.0011 | 0.0015 | 0.0011 | 0.0020 |
| coal | 0.0009 | 0.0012 | 0.0009 | 0.0016 |
| iron | 0.0014 | 0.0015 | 0.0014 | 0.0016 |
| bricks | 0.0055 | 0.0058 | 0.0055 | 0.0062 |
| rails | 0.0029 | 0.0030 | 0.0029 | 0.0031 |

At 1900 no ratio moves by more than half a per cent. With carting on, the bridge's stone, clay, iron ore and
coal are priced at the works or the water; with it off, at the face.

**Carriage itself.** The journey back raises the needs basket's carriage by a third and more in every era
(hours a head a year, off and back): 8.98 and 12.73 in 1750, 23.93 and 34.56 in 1850, 3.65 and 5.01 in 1900,
15.14 and 20.38 in 2000. Carting alone adds 1.4 per cent in 1750 and nothing to speak of after.

**Oil and gas.** At the 1900 step crude oil costs 0.7 per cent more delivered than at the well, and methane 15
per cent more (its pipe is dear: gas is light). Oil's and gas's share of energy in 1870: 0.792 with every switch
off, 0.783 with carting, 0.784 with back and 0.776 with both on the generic endowment; 0.236, 0.237, 0.235 and
0.236 on played area 22 (which has no gas field). The generic endowment's 0.79 in 1870 is matter's own, far from
history, and matter-depth's to read.

**The run's time** (the history example's own line, wall time on a shared machine, three runs each): main 12.6,
9.3 and 9.1 s; both switches on 10.1, 9.9 and 10.1 s: about a tenth more.

**On estimates.** Of the hours the year's leads take, the share resting on an estimated lead (the pipelines
counted as estimated, since most of their numbers are): 0.2 per cent in 1750, 0.6 in 1800 and 3 in 1850, when
coal's lead (read) carries nearly all; 94 per cent in 1900 and about 60 per cent from 1950, when the leads cost
little and oil's and gas's pipes are most of what is left (played area 22: 19, 26 and 18 per cent in 1900,
1950 and 2000). Of carriage's own hours, the share at sea, whose back-load is estimated: under half a per cent
before 1900, 26 per cent in 1900, 7 in 1950 and 1 in 2000.

**Off is main.** With both switches off, after merging main (47b83a4d), the menu, the principles' menu, the
bridge and the history run print main's outputs line for line but for their times. Before the merge the same
held against the hooks commit, and for `crust_sites` too.

## What emerged

- **Carting matters before the railway, and hardly after.** In 1750 it more than triples the price of stone
  and clay at the works and adds a third to coal's; with the journey back, sevenfold and three quarters. From
  the first decade with a steam railway the lead of a few kilometres costs a few per cent. That is the
  wagonway's and the railway's story, told by price.
- **Carting is not the bridge's gap.** The raw goods sit three to four orders of magnitude below the game's hours at the
  bridge (M2's units), and carting with the journey back closes a factor of 6 to 7 of it for stone and clay (0.005 to 0.035 hours a unit) and
  under 2 for coal and ore. The rest has another cause; this piece rules carting out as the main one.
- **The journey back is the larger mend.** It adds a third and more to carriage in every era, where carting's
  lead moves things only before 1800.
- **The core's figure already paid the way back.** It is a charged freight; `Haulage` is unchanged.
- **The leads grew tenfold and more as carriage cheapened** (coal 4.8 km in 1798, 40 km in 1825, 172 km by
  lorry today; quarried goods 64 to 72 km by lorry today). One lead a kind, written at build time, is a
  stand-in for what location decides.
- **No ore is carried twice.** A rich ore of a dressed kind that is smelted crushed, without dressing, is not
  carried at all: a gap, listed.

## What it means for the compile

- **Where the lead ends.** The game carts goods between towns at its own freight (`docs/rules/carting.md`,
  `docs/rules/modes.md`). Matter's lead must end where the game's carriage begins (the works' gate or the
  town's wharf), or a kilometre is paid twice. In the spatial programme the same holds between the lead and the
  haul columns: a site's mined goods take their lead only to the site's own works or quay.
- **The lead from location.** When the compile places deposits and works on the played land, each deposit's lead
  can be its own distance to its works or water, read from the land, and the table's one lead a kind falls away.
- **The journey back in the content.** The core's freight is a price paid and includes the way home; matter's
  carriage rows are travel, physics. With `p.era.back` on, matter's carriage is set on the same footing as the
  core's figure, so the two can be compared row by row.
- **Gas by pipe alone** needs the oil industry's key: a world without it has gas it cannot carry.

**The boundary this rests on.** Carriage's rows come in hand and machine variants, so its kind is flagged
`keyed` in `data/kinds.toml` and the tasks rule leaves it alone: that rests on the boundary between work bought
as energy and tasks taken by machines, decided on 11 December 2026 for this round and not by the designer, who
may overrule it.
