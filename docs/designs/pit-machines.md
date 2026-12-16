# The pit's machines: the colliery's work by task, each task's machines from 1750 to 2050, and the face's ladder read again

Written on 15 December 2026, from sources opened that day, before any code and before any island is
played with what it says, so that no number on it can have been chosen to make the game's results come
out. It is a checked page in the form of [ladders.md](ladders.md): every statement of a year, a share, a
ceiling or a sizing names the source it was read in, and is graded *good* (read from a measured series of
the thing itself), *fair* (read from a measure one step from it) or *weak* (reasoned, or estimated);
*unchecked* marks what no source opened here gives. Works cited and not opened are listed apart at the end,
and nothing on the page rests on them. What its last table, "For the build", gives was built on the same
day, asleep under `tasks.rungs` in the core and under `p.era.rungs` in matter: see "Built" and "Measured" at
the end.

Every source here was read on the web, by page, with nothing downloaded. Most of the British figures come
from Parliament's own record of its debates and written answers (historic Hansard, under the Open
Parliament Licence), which gives each answer's date, volume and column; they are cited as "HC Deb 5 March
1951, c14W". Where a figure was taken only from a search engine's text of a page that would not open to a
reader by machine, the line says so, and such a figure is *unchecked*.

The boundary between work bought as energy (lifting, pumping, hauling by an engine) and tasks taken by
machines through the tasks rule is the matter session's decision of 11 December, which the designer may
overrule.

## In short

- **The colliery's work by task is readable at its groups, not inside them.** Britain's wage-earners at
  the mines stood about four tenths at the face, a little under four tenths elsewhere below ground and a
  fifth on the surface, from October 1924 to December 1949 (Hansard). Put into the core's classes by
  `data/tasks.toml`'s own words, that is a colliery of about **0.72 haul, 0.19 tend, 0.03 clerk, 0.04 judge
  and 0.02 presence**, against the line the pits share with the woods today (0.60, 0.30, 0, 0.10, 0). The
  haul is *fair* (it rests on the groups); the split of the rest is *weak* (estimated inside the groups).
- **The deputies' statutory examinations are presence.** The law asks that they be made by a competent
  person the manager appoints (Mines and Quarries Act 1954, s. 12), and that a winder carrying men be
  driven by one (s. 42). That is about 0.02 of the colliery's hours that no machine of the rule may take.
- **The face's ladder, read on the face's own output a man-shift, is 1.0, 1.08, 1.52 and 2.88**, where it
  was 1.0, 1.2, 1.4 and 2.4 read on the whole pit's. Each rung rests on output a man-shift at the face
  (*fair*), on a base of 1938, the first year any open answer gives for the face; the overall series, a
  ruler, comes from some of the same answers. The ceilings are lower bounds (below).
- **Two new uses, chosen by the counting rule:** the pit's haulage below ground (haul: locomotives,
  belts in the roads, bunkers; from 0, reach 0.33 of haul) and the pit's minding (tend: automatic winding
  and the remote control and watching of conveyors, pumps and fans; from 0, reach 0.55 of tend). The
  continuous miner is not made a use: its gain over the conventional mechanised face, 1.24 in America in
  1959, lies inside the face's ladder.
- **Steam winding is carried nowhere in the game.** The hoist, the one use that winds, is replaced at the
  pits by the cutter wherever the content after 1900 is laid, which is always under the game's rules; the
  land machines' first rung carries pumps and wagonways, not winding.
- **The check, before any run: the rule's form cannot carry the pit's history with the face's ladder
  alone.** At history's real wage from 1914, the rule's formulas give a colliery 0.78 (the shares as
  written) or 0.72 (as read) of its 1914 hands a unit in 1984 with the face's ladder as read; Britain's
  output a man-shift says 0.42 by 1983–84. With nothing for tend and judge the shares as written can never
  fall below 0.45 of 1914's hands, whatever the ladder; as read the face would need a quality of 24. With
  the minding machine at its whole reach, 0.59 and 0.60, and a face of about 10 (as read) to 13 (as written) would reach 0.42.
  The logarithmic schedule is the rest of the gap (below, "The ceiling-to-hands check").
- **Coal a colliery hand, traced (added the same day, after the build).** On main with nothing set it does not
  halve: it stands near 1.2 of 1900's on the settled island and falls to 0.81 by 1990 at landfall. It halves (0.48
  and 0.45 by 1990) where the land's rungs are on, because they stop the land machines' lift, which the game's ramp
  raises 2.5 times after 1900; the deposit's wear and the crowding of leases, true costs, then go unopposed but for
  the cutter. No fault; a missing rule, written down and not built.
- **The slump about 1970 under `tasks.rungs`, mended.** Its cause was not the plant's life: when a town's target
  for the collieries' haul fell below what they held, the slice above went to the dearest use, the haulage, which
  held nothing and cost twenty times the cutter a unit, and the collieries ordered its plant. That slice now goes to
  the dearest use holding a part; only found uses set a plant's life. None of the sixteen runs slumps.
- **Letting a whole task go to machines**: three forms weighed by hand; the one to build is a use that takes, with
  its own tasks, the tasks of another class that served them, priced and read from a source.
- **The pit after 1950, read (added the same day, before any code).** From 1950 to 1973 the face's hands a unit of
  coal fell 0.56, the rest below ground's 0.23 and the surface's 0.48 (Hansard, without the ruler). Form A's `θ` is
  read from them: **tend 0.81, judge 0.51** (upper bounds: the pits' growth is in them), clerk and presence 0. Of the
  late machines only the face's three have a quality, and they are the ladder already. The hand check from 1950 to
  1983: with everything as read, 0.63 of 1950's hands a unit, against the rulers' 0.49 to 0.59. The form would need
  a face of 3.5 to 6 where 2.88 is read: a fifth rung for the heavy-duty retreat face, which no open source gives.
- **Form A, built and played (added the same day; "Form A, built and played", below).** Behind `tasks.whole`, off, for every place the tasks rule
  covers, with the collieries' `theta` as read. In the game it takes the tasks rule's own part of a colliery's hands
  an hour from 0.85 to 0.77 of 1950's by 1983 (the hand check by hand: 0.70), but coal a hand still stands at 0.86 to
  0.92 of 1950's on the settled island and 0.73 to 0.78 at landfall, against Britain's 1.69 to 2.04: the deposit's
  wear and the crowding of leases outweigh it, and the island closes almost no pits. No late rung is added: none
  has a measure.

## The colliery's work by task

### The groups, as the sources give them

No open source gives Britain's colliery hours by task for 1913 or June 1914, the cutter's base. The
Secretary for Mines said in 1925 that there were no statistics for 1913 that would give the face workers'
number (HC Deb 3 March 1925, c243). What the answers do give, by group:

| when | at the face | elsewhere below ground | on the surface | source |
|---|---|---|---|---|
| 1913 | 80.7 below ground, all told | | 19.3 (clerks and salaried persons included) | HC Deb 21 April 1931, c769: 890,800 below ground, 213,600 on the surface |
| February 1919 | 79.7 below ground | | 20.3 | HC Deb 5 March 1919, c381: 848,100 and 216,600 |
| October 1924 | 40.8 | 38.8 | 20.4 | HC Deb 16 November 1927, c1064W: for each 100 at the face, 95 others below ground and 50 on the surface, prepared for the Coal Industry Commission |
| 1927 | 81.0 below ground | | 19.0 | HC Deb 20 February 1940, c1159: wage-earners, 814,078 underground, 190,928 surface |
| 1938 | 34.6 | 44.7 | 20.7 | HC Deb 9 December 1941, c1377: 189 other wage-earners for each 100 face workers; the surface's share from HC Deb 20 February 1940 (160,595 of 775,073) |
| December 1949 | 41.2: coal-getters 19.0, other face workers 20.8, haulage hands at the face 1.4 | 36.3: haulage elsewhere below ground 16.7, all other below ground 19.6 | 22.5 | HC Deb 5 March 1951, c14W, the Board's effective wage-earners at 10 December 1949 |
| 1966–67 | about 31 (130,000 face workers, October 1967, of 419,400) | | | HC Deb 5 December 1967, cc256–8W; manpower from HC Deb 5 March 1973, c1W |

Two readings of "the face" part the 1938 row from the others: the 1941 answer's face workers are
narrower than the 1949 answer's, which count the fillers, the timberers and the conveyor-movers. The
1924 and 1949 rows, which read alike, are taken as the colliery at the base; the face's two fifths and the
surface's fifth held from 1913 to 1949 on every reading.

The answer of 5 December 1967 gives some trades by name, of a colliery manpower of 455,700 in the year to
March 1967: winding enginemen 2,661, mechanics and electricians 38,139, supplies transporters below ground
8,559, deputies 18,189, overmen 5,029, shotfirers 5,026, under-managers 846 and managers 491, with 18,509
clerical officers besides. Officials of the three statutory kinds (deputies, overmen, shotfirers) were 6.2
per cent of the manpower then.

A check, reported and not used: dividing the overall output a man-shift by the face's gives the share of
shifts worked at the face, 0.39 in 1938, 0.38 in 1952, 0.29 in 1975, 0.26 in 1978 and 0.22 to 0.23 in 1985–86
(the answers of "The face's ladder read again", below). It is not used for any share, since the overall
series is a ruler. It says the face's share fell as the face was mechanised, which is what the rule would
have the face's machines do. America's mechanised mines went further: in Illinois "direct production"
workers were 66 per cent of all in 1923, 23 per cent in 1947 and 17 per cent in 1956 (Bureau of Labor
Statistics, Bulletin 1305, 1961, table 25B, from the state's coal reports).

### Into the core's classes

`data/tasks.toml` defines haul as "lifting, carrying, turning a shaft, hewing, ploughing", tend as
"feeding and minding a process, fitting, driving, milking, reaping", clerk as "records, reckoning, routine
dealing", judge as "design, selling, managing, knowing when to sow", and presence as "work that only a
person may do, by its nature or by law". Read by those words, the December 1949 groups go so, in per cent of
the wage-earners, with the staff outside them added:

| group (share) | haul | tend | clerk | judge | presence | how the group is split |
|---|---|---|---|---|---|---|
| at the face (41.2) | 41.2 | | | | | read: hewing, cutting, filling, timbering, packing, ripping and moving conveyors are hewing, lifting and carrying |
| haulage elsewhere below ground (16.7) | 13.4 | 3.3 | | | | estimated, because no source parts the putters, pony-drivers and rope-riders (carrying) from the haulage enginemen and attendants (minding): a fifth is taken as minding |
| all other below ground (19.6) | 8.6 | 6.0 | | 2.5 | 2.5 | estimated, because the group is not parted in any answer: repairers, rippers, roadmen and trackmen are haul; onsetters, pumpmen, fan and door attendants and the fitters and electricians below ground tend; the officials, 5.0 (the 6.2 per cent of 1966–67 taken lower for 1949, when shotfiring by officials was rarer), split half and half between their statutory examinations and the rest of their charge |
| on the surface (22.5) | 11.5 | 11.0 | | | | estimated, because the answer gives the surface as one: banksmen, winding enginemen (0.6 per cent in 1966), the screens and washery, and the workshops tend; the wagons, the stockyard and the labourers haul |
| staff, beyond the wage-earners | | | 3.0 | 1.5 | | estimated, because the 1949 answer counts wage-earners only: the clerical officers were 4.1 per cent of the manpower in 1966–67, some of them in the Board's offices beyond the pits; managers, under-managers, surveyors and engineers 1.5 |
| **all, 104.5** | **74.7** | **20.3** | **3.0** | **4.0** | **2.5** | |
| **as shares** | **0.72** | **0.19** | **0.03** | **0.04** | **0.02** | |

**Driving.** `data/tasks.toml` puts driving in tend, and a pony-driver drives. The carters' own line
(0.70 haul) counts hauling with horses as haul, so the pony-drivers are put in haul with the putters, as
the carters are; read the other way, about a tenth of the colliery's haul would move to tend.

**Presence.** The statutory examinations by deputies are presence: the Mines and Quarries Act 1954
(s. 12, as enacted) has the inspections made by "competent persons appointed for the purpose by the manager
of the mine", and its s. 42 has winding and rope-haulage apparatus that carries men worked by a competent
man of twenty-two or more. Gas detectors and automatic winders came, but the law kept the person; a machine
of the rule may not take that hour. The Coal Mines Act 1911 made the same kind of rule (it is named in HC
Deb 5 December 1912) and is *unchecked* here. The automatic winding of coal, where no man rides, is s. 43's
case, whose exceptions were not read: *unchecked*.

### The same groups as matter's boundary puts them

Matter buys lifting and pumping as energy, and haulage by engines and animals as work and draught; the
people who mind the engines are tend, and only hewing and putting by hand are haul (its own words, in
`crates/isostate-matter/data/kinds.toml`, "underground mines"; `matter-tasks.md`). Its underground row is
the pit below ground and the shaft, not the surface's screens and shops. Read so, the same groups give that
row:

| | haul | tend | clerk | judge | presence |
|---|---|---|---|---|---|
| at the face | 41.2 | | | | |
| haulage elsewhere below ground | 13.4 (the putters; the ponies' work is draught, bought) | 3.3 | | | |
| all other below ground | 8.6 | 6.0 | | 2.5 | 2.5 |
| the shaft: winding enginemen, banksmen, onsetters at the top | | 2.5 (the lift itself is energy, bought) | | | |
| staff for the pit below ground | | | 1.0 | 1.5 | |
| **as shares of 82.5** | **0.77** | **0.14** | **0.01** | **0.05** | **0.03** |

**Where the two differ.** In hours they differ only by the surface, which matter's row leaves to other
rows. In what a machine takes they differ more: in the core a locomotive or a rope haulage takes haul
tasks and leaves its minders; in matter the same engine's work is bought as a good by price, and only its
minders' hours stay in the row. The winding engine is minded in both (tend); its lift is a haul task in the
core's hoist and an energy good in matter. Pony-drivers are haul in the core's reading above and draught's
drivers in matter's: in hours alike, in what takes them not. Matter's fallback for the underground mines
today is 0.8 haul, 0.1 tend, 0.03 clerk, 0.07 judge, estimated.

## The colliery's own shares, beside the shared line

| line | haul | tend | clerk | judge | presence | the floor with nothing for tend and judge |
|---|---|---|---|---|---|---|
| shared with the woods, the quarries, the clay pits and the iron mines (`data/tasks.toml`) | 0.60 | 0.30 | 0 | 0.10 | 0 | 0.40 |
| the colliery, as read here | 0.72 | 0.19 | 0.03 | 0.04 | 0.02 | 0.28 |
| matter's underground row, as read here | 0.77 | 0.14 | 0.01 | 0.05 | 0.03 | 0.23 |

The floor is the hands an hour of a pit worked by hand that stay however high the haul's ladder climbs,
plus the minders: `1 − haul`. As written, a pit can never come below 0.40 of its hands by hand; as read,
0.28, of which 0.02 is presence and no machine may ever take it. The line as read is *fair* in its haul and
*weak* in its split of the rest: its haul cannot be below 0.55 (the face and the haulage alone) nor much above
0.75, and the shared line's 0.30 of tend and 0.10 of judge are above anything the groups allow.

## Each task's generations, from 1750 to 2050

In ladders.md's form, by task. "Carried in" says where the game already holds each generation, or where
the build should put it, so that each gain is counted once: in the land machines' first rung (the steam
age's pumps and rails, ceiling 4.0, read as 3.7 from wheat's hours an acre: `docs/rules/machines.md`, "The
land's rungs"), in a use's quality 1 (a generation already common when the use was sized), in a rung or a new
use of the build, in matter's work rows, draught or machines, or nowhere. Where a column has no figure, no
source opened gave one.

### Winding

| name | first used | idea | needs | ceiling | year from | ceiling from | how sure | carried in |
|---|---|---|---|---|---|---|---|---|
| the horse gin and the water-balance | before 1750 | none | | | Galloway (1882): the windlass the only machine in shafts in the 1600s; Menzies' water-balance at Chatershaugh in 1753 | not read | | nowhere; before the game's start in part |
| the steam winding engine | 1763 | `hoist` (history's table: 1763) | | 1.0 (ladders.md, the hoist) | Galloway (1882): Oxley's engine at Hartley, 1763, improved 1765; Watt's double-acting engine on the drum shaft superseded water-wheel winding after his crank patent expired in 1794; the last water-wheels drawing coal in the north were given up in 1800 and 1808 | not read | weak | **nowhere in the game**: the hoist is replaced at the pits by the cutter wherever the content after 1900 is laid; matter's engines (work, bought) |
| cages, guides and iron-wire ropes | 1834–1844 | none | the steam winding engine | not read | Galloway (1882): Hall's cages at South Hetton in December 1834, with which the Glebe pit drew twice as much coal; iron-wire ropes from Clausthal, in Prussian collieries in 1836, settled at the Wingate trial in July 1844 | Galloway's twice is a shaft's capacity, not its cost a ton | weak | nowhere, as the engine |
| the electric winder | by 1927 | none | `electrical_works` | not read | HC Deb 22 March 1927, c188: about 240 collieries wound by electricity and 2,440 by steam | not read | | the cutter's quality 1 in the core (its comment names winding); matter's electricity |
| friction (Koepe) winding, the tower winder and skips | 1877 abroad; spreading in Britain from about 1946 | none | the electric winder | not read | 1877 at Zeche Hannover (the German patent office's poster and a museum page, in a search engine's text only); skips spreading in Britain about 1946 by a 1956 newsreel's synopsis (search engine's text only) | | *unchecked* | the minding use's quality 1 (below): what it saved was the onsetters' and banksmen's minding |
| automatic winding | by 1956 | the minding use | | | a 1956 newsreel's synopsis (search engine's text only); an automatic control fitted at Markham in 1949 still had an engineman at the lever (an accident report, in a search engine's text only) | | *unchecked* | the minding use |

### Pumping

| name | first used | idea | needs | ceiling | year from | ceiling from | how sure | carried in |
|---|---|---|---|---|---|---|---|---|
| the chain pump on a water-wheel or a horse gin | about 1600 | none | | | Galloway (1882): at Culross about 1600 by three horses; on water-wheels at Heaton, Jesmond, Ravensworth and Lumley in the late 1600s | | | before the game's start |
| the Newcomen engine, and Watt's | 1712 | `steam_pumping` (the content's) | | 4.0, read as 3.7 | Galloway (1882): first at a colliery near Wolverhampton in 1712, in the north by 1713–14 | the land machines' first rung, read from wheat | fair | **the land machines' first rung** (the pump, `data/content.toml`) |
| the electric pump | not read | none | `electrical_works` | 4.0 (no rise) | | the land machines' electrical rung, *unchecked* in the pits | weak | the land machines' ladder (one ladder for all land); its minding in the minding use |

### Haulage below ground

| name | first used | idea | needs | ceiling | year from | ceiling from | how sure | carried in |
|---|---|---|---|---|---|---|---|---|
| carrying and putting by hand, sledges and corves | before 1750 | none | | | Galloway (1882): hazel corves in the early 1700s, and horses not yet below ground then | | | the work by hand that the rule's classes count |
| rails below ground and the pony | 1776 | `wagonway` (the content's) | | 4.0, read as 3.7 | Galloway (1882): Curr's cast-iron rails below ground and on the surface at the Duke of Norfolk's Sheffield collieries in 1776; horses hauling trams on the main roads, undated. 73,024 ponies worked in Britain's mines in 1913 and 37,751 in 1934 (HC Deb 30 May 1935, c1302), over 20,000 in 1947 and 4,067 in June 1965 (HC Deb 21 June 1966, c29W) | the land machines' first rung | fair | **the land machines' first rung** (the wagonway); in matter, draught |
| haulage by fixed engine and rope: main-and-tail, endless rope, compressed air | about 1805 | none | the steam engine | not read | Galloway (1882): Curr's fixed engine hauling waggons in 1805, and fixed engines hauling from dip workings below ground "about the same time"; compressed-air haulage at Govan in 1849; tail ropes and endless ropes, undated; by 1882 horses "largely superseded" by ropes and chains worked by steam engines | not read | weak | the land machines' first rung, as the steam age's engines (*unchecked* that the rung was read to hold it: it was read from wheat); in matter, work |
| the mines locomotive and the belt in the roads | by 1912 abroad; in Britain from 1939 | the haulage use (new) | `face_conveyor` (the belt), `motor_vehicle` (the engine) | 1.0 | HC Deb 5 December 1912, c2488: internal combustion engines already below ground in many gaseous mines in Belgium and elsewhere on the Continent, and Parliament against them in Britain; a maker's history: the first certificate for a flameproof diesel in British mines in 1939 (Ruston and Hornsby's history pages); 43 diesel and 10 battery locomotives below ground in April 1946 (HC Deb 16 April 1946, c393W), 313 of up to 12 tons at the end of 1950 (HC Deb 15 November 1951, c72W). In America the conveyors in underground mines quadrupled in number and length from 1945 to 1959, the mines with them raising 8.6 and then 44.7 per cent of the underground coal (Bulletin 1305, table 5B) | not read: no measure of haulage's cost a ton-mile below ground by generation was found | weak | **the haulage use** (new, below) |
| trunk conveyors, bunkers and conveyors controlled from the surface | by 1976 | the minding use | the haulage use | | HC Deb 6 April 1976, c109W: "at one colliery control of the conveyor system from the surface is in operation" | | | the minding use (the minding is what it saved); the conveyors themselves in the haulage use's quality |

### Ventilation

| name | first used | idea | needs | ceiling | year from | ceiling from | how sure | carried in |
|---|---|---|---|---|---|---|---|---|
| the furnace | 1732 | none | | | Galloway (1882): fire-lamps at Cheadle before 1686; furnaces first used in the north at Fatfield in 1732; the surface chimney at North Biddick in 1756 | | | nowhere: the furnacemen are a small part of tend |
| the mechanical fan | 1862 (the Guibal) | none | the steam engine | | Galloway (1882): Struve's and Brunton's machines in South Wales in 1849; the Guibal fan patented in 1862, at Elswick about 1864, and about 200 at work within ten or twelve years | | | nowhere; its minding in the minding use; in matter, work |

### The face

The face's generations are the cutter's ladder. Their years and parents are ladders.md's and
`data/abroad_history.toml`'s, and each was opened again here (the sources in the table). Their ceilings are
read again below, in "The face's ladder read again".

| rung | name | first used | idea | needs | ceiling (as read here) | year from | how sure | carried in |
|---|---|---|---|---|---|---|---|---|
| 0 | the pick, and Firth's pick machine | before 1750; 1861 | none | | | Galloway (1882): Donisthorpe, Firth and Ridley's compressed-air picks patented in 1861, first at West Ardsley; Firth's at Hetton in 1863 | | the work by hand; matter's machines (Firth's, `data/machines.toml`) |
| 1 | the electric coal-cutter | 1887 | `cutter` (history's table: 1887) | | 1.0 | ladders.md (Atkinson and Atkinson 1891); 8½ per cent of Britain's coal cut by machine in 1913 (HC Deb 2 March 1953, c10W) | fair | the cutter's quality 1 |
| 2 | the face conveyor | 1905 | `face_conveyor` | `cutter` | 1.08 | the National Coal Mining Museum's page on Sutcliffe (Glasshoughton, 1905, read again here); under a tenth conveyed in 1913, 87 per cent in 1951 (HC Deb 2 March 1953) | fair | a rung |
| 3 | the power loader and the shearer | 1934 | `power_loader` | `cutter`, `face_conveyor` | 1.52 | Wikipedia, "Meco-Moore Cutter Loader" (1934, Lancashire, 120 hp); "Anderton Shearer Loader" (patented 1953, first at work at Ravenhead in 1954; half of Britain's coal by 1966, 80 per cent by 1977) | fair | a rung |
| 4 | powered supports and the heavy-duty face | 1958 | `powered_supports` | `power_loader` | 2.88 | HC Deb 7 July 1958, cc3–4 (the Roof-master supports, too new to judge); about 44 per cent of faces at the end of 1967 and 80 per cent two years later (the debate of 9 April 1970, in a search engine's text only; ladders.md read it in full) | fair; *unchecked*: retreat faces | a rung |
| | the continuous miner | 1948 | not a use (below) | | | Time, 8 November 1948: the Colmol, 26 tons, one operator, "up to 1,000 tons a shift" claimed; Joy's 3JCM of 1948 (search engine's text only); in America 0.8 per cent of the underground coal in 1950 and 31.7 per cent in 1960 (Bulletin 1305, table 6A) | | the face's ladder (below) |

### The minding

| name | first used | idea | needs | ceiling | year from | ceiling from | how sure | carried in |
|---|---|---|---|---|---|---|---|---|
| remote control and watching of the conveyors, pumps and fans, and automatic winding | by 1976 (automatic winding of coal by 1956, *unchecked*) | the minding use (new) | `office_computing`; the haulage use | 1.0 | HC Deb 6 April 1976, c109W: one colliery's conveyors controlled from the surface, and twelve collieries with remote monitoring of some underground operations hoped for by the end of 1977. Experiments in remote control at four collieries in 1964 (HC Deb 16 July 1964, c1411) were of the face. The Board's MINOS, a minicomputer for each function, controlling underground transport, coal preparation and fixed plant such as pumps, was described in a paper of 1979 and shown in an American mine in 1986 (both in a search engine's text only) | not read | weak; *unchecked*: MINOS | **the minding use** (new, below) |

**What one machine did and what it took.** Where a source gave it:

| machine | mass | power | crew | life | the hands of its class it did the work of | source |
|---|---|---|---|---|---|---|
| a flameproof diesel locomotive below ground | 15 tons (Hunslet's "Brand", six-wheeled, supplied to the National Coal Board) | 100 hp; about 300 tons on the level in first gear (a 1940s film's synopsis, search engine's text only) | not read | not read | not read | Wikipedia, "List of Hunslet narrow-gauge locomotive designs" (last edited 14 October 2025) |
| the Meco-Moore cutter-loader | not read ("a heavy machine") | 120 hp | not read | not read | not read | Wikipedia, "Meco-Moore Cutter Loader" (last edited 12 November 2026) |
| the continuous miner (the Colmol) | 26 tons | not read | one operator | not read | "up to 1,000 tons a shift", against about 5 tons a man-day in America then (a claim, not a measure) | Time, 8 November 1948 |
| a continuous miner, about 1959 | | | | | cost "approximately $70,000" | Bulletin 1305, p. 16 |
| a winding engine and its men | | | a winding engineman at each wind; 2,661 in Britain in April 1966, about six to a colliery of 438 | | | HC Deb 5 December 1967; HL Deb 24 February 1988, c1283WA (438 collieries in March 1967) |

## The counting rule

Each gain is counted once, in one place. A generation before the cutter's base that the land machines or a
quality 1 already hold is written above and not built: the Newcomen and Watt engines' pumping and Curr's
rails and the pony are the land machines' first rung; the electric winder and the electric pump of before
1914 are the cutter's quality 1 and the land machines' electrical rung; steam winding, cages and wire ropes,
rope haulage by fixed engines, the furnace and the fan are held nowhere, and are left so, since each
saved its gain in a shaft's capacity or a pit's depth rather than in hours (below).

**The north-east coalfield's hours a tonne, set beside the land machines' first rung.** Matter's rulers,
from Clark and Jacks's figures (`crates/isostate-matter/data/rulers.toml`, read in matter's labour page),
give coal's hours a tonne at the pit in the north-east of 4.18 in 1745, 4.55 in 1805 and 3.84 in 1855:
flat, for a century in which the steam pump, the steam winder, rails below ground and rope haulage all
came. The land machines' first rung gives the pits a lift of 4.0 on output where pumps and wagonways stand,
read as 3.7 from wheat's hours an acre from 1800 to 1900. What it means: the steam age's machines in the
pits did not make an hour of a pit's work go further at the seam; they let the pits go deeper and larger
while holding the hours a tonne. A lift of four on a pit's output is therefore not what the pit's own
history shows of its hours, and is nearer what it shows of its depth and its size. That belongs to the
land machines and to how deep the island's pits are dug, not to this page: nothing is built from it.

## The face's ladder read again

**What a ceiling is.** As ladders.md defines it: the fall in the cost of the task done by the machine, at
fixed prices of its inputs, from the machine the content sized to the generation's best. The measure looked
for first, tonnes a machine-shift over a machine's cost a shift at the base year's prices, with
plant at `hurdle` (0.12) over its life, its power, and its crew at a hand's shift, could not be had: no open
source opened gives a British face machine's price, its tonnes a shift and its crew together at one year.
The one price read is American (a continuous miner about $70,000 in 1959), with no tonnes a shift beside it.

So each rung rests on the next measure: **the output a man-shift at the face**, with the plant of each
generation named. It is *fair*: it counts every face worker's shift, the machines' own minders among them,
and does not count the machines' plant, which rose with each generation (a face of powered supports cost
far more than one of props), so on its own it overstates the fall in the cost of the task. The overall
output a man-shift, a ruler from now on, comes from several of the same answers: each such answer is marked
below.

**The base.** No open answer gives the face's output a man-shift before 1938: the first for Britain is
2.96 tons in 1938 (HC Deb 3 December 1942, c1321W, which gives the face alone; 2.98 in 1939, 2.95 in 1940,
2.94 in 1941). A face figure for June 1914 could be estimated only through the overall series of that
month (a ruler) and the face's share of hands, so it is not made. The ladder is therefore read on 1938's
face, which already had 59 per cent of its coal cut by machine and about half conveyed: rung 1 is 1.0 by
that choice, and every ceiling above it is **a lower bound**, short by whatever the face gained from the
content's machine of about 1920 to 1938, which the face's own series cannot see. Had the base been estimated
through the ruler (about 2.25 tons in June 1914), the ceilings would have been 1.42, 2.0 and 3.79.

| rung | plant of the generation | before (whole pit's output a man-shift, June 1914 base) | read again (the face's output a man-shift, 1938 base) | the face's figure, and the answer | measure |
|---|---|---|---|---|---|
| 1, the electric coal-cutter | cutter, hand-filling, props | 1.0 | 1.0 | 2.96 tons in 1938 (HC Deb 3 December 1942, face only) | the base |
| 2, the face conveyor | cutter and conveyor, hand-filling, props | 1.2 | 1.08 | 3.19 tons for face workers in a week of 1952 and 3.23 a year before (HC Deb 30 July 1952, cc148–9W, in a search engine's text only; the same answer gives all workers' 1.20 tons, a ruler): 3.21 / 2.96. In 1951, 87 per cent conveyed (HC Deb 2 March 1953); 8 million tons power-loaded in 1950 (HC Deb 15 February 1960), about 4 per cent of the 212 million raised in 1951 | the face's output a man-shift; *fair*; *unchecked*: the answer's page |
| 3, the power loader and the shearer | shearer and armoured conveyor, props or bars | 1.4 | 1.52 | 89.8 cwt, 4.49 tons, in the first half of 1962, and 82.4 in 1961 (HC Deb 23 July 1962, c101W, face only): 4.49 / 2.96. Power-loaded 37½ per cent in 1960 and over 70 per cent in the first half of 1964 (HC Deb 16 July 1964, c1411); powered supports few before 1965 | the face's output a man-shift; *fair* |
| 4, powered supports and the heavy-duty face | shearer, armoured conveyor, powered supports | 2.4 | 2.88 | 8.53 tonnes in 1978 and 7.77 in 1977 (HC Deb 5 February 1979, c36W, which gives the overall too, a ruler); 155.8 cwt, 7.79 tonnes, in 1975 (HC Deb 6 April 1976, c109W, the overall beside it): 8.53 / 2.96. Supports on about 80 per cent of faces from 1969; the shearer cut 80 per cent of the coal by 1977 | the face's output a man-shift; *fair*; *unchecked*: retreat faces |

Read at its best before the closures, as ladders.md read the last rung: the face's output rose on to 9.64
to 13.35 tonnes a month by month from April 1985 to March 1986 (HC Deb 17 March 1986, c29W, which gives the
overall beside it), as the pits fell from 170 to 110; that rise is the closures and the end of the strike,
and is not read.

**Read whatever it gave.** The face's measure gives a little less than the old reading at rung 2 and more
at rungs 3 and 4, and the ladder's top rises from 2.4 to 2.88: by 1.2 times, where the whole pit's series
rose 2.36 times from June 1914 to 1983–84 and the face's 2.88 times from 1938 to 1978. It was read again
because it rested on a ruler and on the wrong measure, and for no share or hand count: the numbers are what
the face's answers say on the base they allow.

**Split or not.** The face's series cannot part the Meco-Moore of 1934 from the shearer of 1954 (power
loading was 1⅓ per cent of output in 1945 and 9½ in 1955, ladders.md: the shearer's era is the rung), nor
powered supports from the heavy-duty retreat face of the 1970s (the face's figure of 1975 and 1978 holds
both). So the four rungs stay four.

**The continuous miner, against the face.** In America in 1959, mines working with continuous miners alone
raised 13.97 tons a man-day, the conventional mechanised mines 11.26 and those still loading by hand 5.73
(Bulletin 1305, table 6B, from *Coal Age*, February 1961; the bulletin's other tables are the Bureau of
Mines', the bureau whose table is the American ruler `nma-bituminous`): the continuous miner was 1.24 times
the conventional mechanised face. That gain lies inside the face's ladder from rung 3 to rung 4.

## The new uses

Chosen by the counting rule from what the sources show: two, each a family of machines with its own plant.

### The pit's haulage below ground

- **What it is.** Locomotives and belts in the roads, with bunkers: the machines that carry the coal, men
  and supplies from the face to the shaft. Its plant is not the face's, so it is another use.
- **`class`** haul. **`from`** 0, **`reach`** 0.33 of haul: the haulage elsewhere below ground left to hands
  (13.4) and the surface's carrying (11.5), of the colliery's haul as read (74.7); *weak*, since both rest on
  the estimated splits above. Under the shared line as written its part would be the same share of haul.
- **`on`** the collieries. The iron mines are left out: no source opened shows the machine there. Never
  the quarries and the clay pits, whose machines belong to the open pits.
- **`needs`** none.
- **Its first idea:** the mines locomotive and the belt in the roads, in use below ground on the Continent
  by 1912 (HC Deb 5 December 1912), a bound, not a first year; *unchecked*. Parents: `face_conveyor` (the
  belt, Sutcliffe's of 1905, which the roads' belts were) and `motor_vehicle` (the internal combustion
  engine the 1912 answer names). It can be found by the island alone, once both are known.
- **Its ladder:** one rung, its own idea, at 1.0 (*weak*): no measure of haulage's cost by generation was
  found, so trunk conveyors and bunkers are not made a rung.

### The pit's minding

- **What it is.** Automatic winding, and the remote control and watching of conveyors, pumps and fans
  from one room: the machines that do the minding of the winders, haulage engines, conveyors, pumps and
  fans that a third of the shared line's hours stand for and a fifth of the read line's.
- **`class`** tend. **`from`** 0, **`reach`** 0.55 of tend: the haulage engines' and conveyors' attendants
  (3.3), half the minding below ground (onsetters, pumpmen and fan attendants, 3.0), the winding
  enginemen and banksmen (2.5) and half the washery's minding (2.5, since MINOS's design took in coal
  preparation), of the colliery's tend (20.3). The workshops' fitting and the rest of the washery are
  left to hands. *Weak*: every part rests on the estimated splits.
- **`on`** the collieries, and no more, as the haulage use.
- **`needs`** the haulage use: what it controls from the surface is the conveyor system (HC Deb 6 April
  1976).
- **Its first idea:** the colliery's conveyors controlled from the surface, by 1976 (HC Deb 6 April 1976,
  c109W), with automatic winding of coal perhaps twenty years before it (*unchecked*). Parent:
  `office_computing`, since MINOS ran each function on a minicomputer (a 1979 paper, in a search engine's
  text only: *unchecked*). Found by the island alone once office computing and the haulage use are known.
- **Its ladder:** one rung at 1.0 (*weak*): MINOS of 1979 would be the second, and no measure was found.

**Beside the robot and the line that runs itself.** The minding use sits outside `tasks.tending`: it is
the pits' own, laid under `tasks.rungs` alone, and plays while `tasks.tending` and `tasks.tending_wide` are
both off, as in the game. Under `tasks.tending_wide` the robot (0.9 of tending) and the line that runs itself
(the whole of it) reach the pits' tending as well; all three then nest from 0 in the one schedule of tend,
cheapest first, and none holds a part another holds. The minding use stays the cheaper only while its unit
costs less, so on an island where the robot is cheaper it takes nothing, which is the rule as written.

**Nesting, and what the rule gives each.** Both new uses nest from 0, as the tending machines do. Under
`work_out_parts` the cheapest use in a town holds from its `from` to its share, and each dearer one only
what lies above the top so far, up to its own share. The cutter reaches the whole of haul from 0. So:

- where the haulage use is the cheaper, it holds the easiest third of haul and the cutter what lies above;
- where the cutter is the cheaper and its share is above 0.33, the haulage use's part lies wholly below the
  cutter's top and it holds nothing.

It is chosen so: the haulage use competes with the cutter for
the easiest third of haul, which is history's order (the roads were mechanised before the face was
fully). No other form of `from` was shown by `work_out_parts` to hold its part better: a `from` of 0.67, say,
would put the haulage use above the face, which is the wrong end of the schedule.

**The continuous miner is not a use.** It is a second machine of the face with other plant, and the
counting rule asks whether its gain is held elsewhere. It is: the face's ladder reaches 2.88 from Britain's
longwall faces, and the American continuous miner's gain over the conventional mechanised face was 1.24 in
1959. A use of its own on the one colliery sector would hold the same face tasks twice over, by two ladders.
If the island ever has room-and-pillar pits apart from longwall ones, it is a use there.

## The ceiling-to-hands check, before any run

Worked by hand with the rule's own formulas, in a short script kept outside the repository, not run in the
game or in matter. Its sums:

- **A unit's cost**, as `end_month` works it out: `c = ((hurdle + 1/life)/12 × plant + run + minders × w) / q`.
  For the cutter when found (1923, `docs/rules/tasks.md`) a unit costs 1.04 of a month's wage: 0.624 return
  and wear, 0.312 electricity, 0.104 minders. At a wage `g` times the base in goods, `c / w = (0.936 / g + 0.104) / q`.
- **The target**, `share_at`: the haul held is `ln((w/c) / 0.3) / ln(100 / 0.3)`, clamped to the use's 0 to 1.
- **The machines**, `hold`: `sh_haul × units(0, x) / q` units an hour, each with 0.104 minders.
- **The hands an hour**, as `mix_of` sums them: `Σ sh_k × (1 − held_k) + machines × minders`.
- **Two wages:** the base's wage over cost, held (`g = 1`); and history's real wage from 1913, by the
  British Living Standards project's rates of growth of real earnings, 1.47 per cent a year from 1913 to
  1951, 2.72 to 1973 and 1.58 after (in a search engine's text of its table; *unchecked*): `g` is 1.44 in
  1938, 1.95 in 1955, 2.56 in 1965 and 3.78 in 1984. Real earnings deflate by consumer prices, not by the
  price of a cutter and its electricity.
- **The face's quality** at each year is the rung known by then, in full, at history's year: the
  frontier, ahead of any island.

Hands a unit of a colliery's work, and as a share of its 1914 hands; each cell is *at the base's wage /
at history's wage*:

| year | shares as written, ladder before | as written, ladder read again | as read, ladder before | as read, ladder read again |
|---|---|---|---|---|
| 1914 | 0.887 (1.00) / 0.886 (1.00) | 0.887 / 0.886 | 0.864 / 0.863 | 0.864 / 0.863 |
| 1938 | 0.887 (1.00) / 0.857 (0.97) | the same | 0.864 (1.00) / 0.829 (0.96) | the same |
| 1955 | 0.869 (0.98) / 0.817 (0.92) | 0.879 (0.99) / 0.828 (0.93) | 0.842 (0.97) / 0.780 (0.91) | 0.855 (0.99) / 0.793 (0.92) |
| 1965 | 0.853 (0.96) / 0.783 (0.88) | 0.845 (0.95) / 0.775 (0.87) | 0.824 (0.95) / 0.740 (0.86) | 0.814 (0.94) / 0.730 (0.85) |
| 1984 | 0.798 (0.90) / 0.706 (0.80) | 0.780 (0.88) / 0.688 (0.78) | 0.758 (0.88) / 0.648 (0.75) | 0.736 (0.85) / 0.625 (0.72) |

At history's wage in 1984 the cutter holds 0.54 of haul with the ladder before and 0.57 read again.

**With the minding use at its whole reach** (0.55 of tend held, its own minders not counted, so a bound),
history's wage, the ladder read again: 0.59 of 1914's hands in 1984 as written and 0.60 as read (0.69 and
0.73 in 1965).

**Set beside the rulers:**

| | the ruler | the rule's form, ladder read again, history's wage | with the minding use at its reach |
|---|---|---|---|
| Britain, hands a unit, June 1914 to 1983–84 (overall output a man-shift, 1.03 to 2.43 tonnes) | 0.42 | 0.78 as written, 0.72 as read | 0.59, 0.60 |
| Britain, the same by the man-year, 1913 to 1983–84 (260 long tons, 264 tonnes, to about 497 tonnes) | 0.53, at most | the same | the same |
| America's deep mines east of the Mississippi, 1949 to 2000 (1.62 to 0.266 hours a tonne) | 0.16 | 0.81 as written, 0.76 as read (1950 to 2000, at Britain's wage path) | 0.61, 0.63 |

**What it says.** The rule's form cannot carry the pit's history with the face's ladder alone. Under the
shared line it can never reach Britain's 0.42 at all: the floor, 0.40 of an hour by hand, is 0.45 of 1914's
hands, since the cutter already holds a fifth of haul when found. Under the line as read, the face would
need a quality of 24 in 1984 to reach 0.42, eight times the 2.88 read. With the minding use at its whole
reach the form comes about half way, and the face would need about 10 (as read) to 13 (as written). Two
things hold it back, both the form's and not any one number's:

- **the floor**, which the minding use lowers: tend and judge with nothing to take them;
- **the logarithmic schedule**: a ceiling of 2.88 adds `ln 2.88 / ln 333 = 0.18` of haul held, about an
  eighth of a colliery's hands, and the real wage's fourfold rise adds about as much again. Machines of
  quality q holding tasks whose worth in hands spans 0.3 to 100 units cannot take most of a pit's hauling
  unless q or the wage runs to the hundreds.

America's deep mines fell six times from 1949 to 2000, with continuous miners and longwalls, against no
more than 1.6 times in the form at any reading here. That is an honest finding: the form as it stands will
keep the island's pits well above history's hands a tonne after 1950, by a cause one can name. It tunes
nothing; the build reads the same ladder and shares, and a run will say how far the towns' paths lag this
frontier.

## The rulers

Each read before any run, and none read for a rung, a share or a sizing.

- **Britain's coal a person.** DESNZ's series is a spreadsheet and nothing was downloaded, so the British
  ruler is Hansard's overall output, by the man-shift and the man-year (`hansard-oms-overall`):
  - by the man-shift: 20.32 cwt, 1.03 tonnes, in June 1914 (HC Deb 7 August 1925, cc1738–9W; there is none
    for 1913); 23.0 cwt in 1938 (HC Deb 20 May 1965, c291W); 21.5 cwt in 1947 to 43.8 in 1976 year by year
    (HC Deb 22 February 1977, c567W); 2.43 tonnes in 1983–84 (HC Deb 15 July 1985, c29W; HL Deb 24 February
    1988, c1283WA): **2.36 times June 1914**;
  - by the man-year: 287,329,000 tons raised by 1,104,400 persons in 1913 (HC Deb 7 August 1925), 260 long
    tons or 264 tonnes a person; 287 tons a person in 1938 (HC Deb 11 May 1939, c712W); 90.1 million
    tonnes deep-mined in 1983–84 with 181,100 men on the books at its end (HL Deb 24 February 1988), about
    497 tonnes: **1.88 times 1913**, an upper bound, since the men at the year's end were fewer than its mean.
- **America's hours a tonne**, as matter's rulers have them (`crates/isostate-matter/data/rulers.toml`,
  read there on 11 December; the two tables would not open as text here, so they were not read again):
  the bituminous mines' 2.96 hours a tonne in 1900 and 1.37 in 1949 (`nma-bituminous`), and the deep mines
  east of the Mississippi 1.62 in 1949 and 0.266 in 2000 (`eia-acr-es2`), the fair ruler for a deep pit.
- **The share of hands in mining.**
  - Britain about 1911: 884,530 coal and shale miners of 11,453,665 occupied men in England and Wales, 7.7
    per cent of the men (the 1911 census tables, in a search engine's text only; *unchecked*); 1,104,400
    persons at Britain's coal mines in 1913 (HC Deb 24 July 1936, c966W). No denominator for all of Britain
    was opened.
  - Britain in 1951: 855,700 employees in mining and quarrying (HL Deb 18 November 1991, cc56–8WA), and an
    average colliery manpower of 692,600 (HC Deb 5 March 1973); the denominator was not opened.
  - America in 1950: mining and logging 924,000 of 45,287,000 employees off the farms, 2.0 per cent (the
    Bureau of Labor Statistics' monthly series, CEU1000000001 and CEU0000000001, the year's mean of the
    months).
  - America in 2000: mining, quarrying and oil and gas 520,000 of 132,011,000, **0.39 per cent**; oil and
    gas 125,000 of it, so 0.30 per cent without; coal 72,000, **0.055 per cent** (CEU1021000001,
    CEU1021100001 and CEU1021210001, the same way).
- **The machines' take-up** (`hansard-takeup`), each a ruler of its own machine's take-up:
  - coal cut by machine: 8½ per cent in 1913, 74 in 1946, 81 in 1951 (HC Deb 2 March 1953, c10W); 27.9 in
    1929 and 59 in 1938 (ladders.md); 176 million tons in 1950 and 210 in 1958 (HC Deb 15 February 1960, c75W);
  - coal conveyed by machine: under 10 per cent in 1913, 73 in 1946, 87 in 1951 (HC Deb 2 March 1953); 17.4
    in 1930 and 43.0 in 1935 (HC Deb 5 February 1951, in a search engine's text; ladders.md has 61 in 1940);
  - coal power-loaded: 21 power loaders at the end of 1942 and about 260 at the end of 1945 (HC Deb 16 April
    1946, c393W); 1⅓ per cent in 1945 and 9½ in 1955 (ladders.md); 8 million tons in 1950 and 69 in 1959
    (HC Deb 15 February 1960); 37½ per cent in 1960 and over 70 in the first half of 1964 (HC Deb 16 July
    1964); the shearer half of the coal by 1966 and 80 per cent by 1977 (Wikipedia);
  - faces with powered supports: about 44 per cent at the end of 1967 and 80 per cent at the end of 1969
    (the debate of 9 April 1970);
  - the ponies (above) and the locomotives below ground: 53 in April 1946 and 313 at the end of 1950.

## The sources both ways

No rung, share or sizing is read from a source that gives a ruler it is set against.

| source id | what this page reads from it | the ruler it gives | the overlap |
|---|---|---|---|
| `hansard-manpower` (the answers on wage-earners by group and trade) | the colliery's groups and trades | none | none |
| `hansard-oms-face` (HC Deb 3 December 1942; 30 July 1952; 23 July 1962; 6 April 1976; 5 February 1979; 17 March 1986) | the face's rungs 2 to 4 and the base | none in itself; four of the six answers (1952, 1976, 1979, 1986) give the overall figure beside the face's | the same answers as `hansard-oms-overall`, never the same figure; the base's answer (1942) and rung 3's (1962) give the face alone |
| `hansard-oms-overall` (the overall output a man-shift and a man-year) | nothing; the share of shifts at the face it allows is reported and not used | Britain's coal a person | none read |
| `hansard-takeup` (coal cut, conveyed, power-loaded; supports; ponies; locomotives) | the year at which each rung is read at its best | each machine's take-up | the year of reading is chosen by the take-up ruler; the number is not |
| `galloway-1882` (*A History of Coal Mining in Great Britain*) | the steam age's years | none (Galloway's *Annals* of 1898, `galloway-1898`, is the ruler and rate already listed in matter's mended page, and nothing was read from it) | none |
| `bls-1305` (Bureau of Labor Statistics Bulletin 1305, 1961) | the continuous miner against the mechanised face (table 6B, from *Coal Age*); Illinois's occupations, as a check | none | its tables of output a man-day (8A) and of take-up (5A, 5B, 6A) are the Bureau of Mines', the bureau whose table is `nma-bituminous`; only table 6B, from *Coal Age*, is used for a statement, and for no number of the build |
| `mqa-1954` (the Mines and Quarries Act 1954, as enacted) | presence | none | none |
| `bls-ces` (the Bureau of Labor Statistics' employment series) | nothing for the build | the share of hands in mining | none |
| `eia-acr-es2`, `nma-bituminous` | nothing | America's hours a tonne | none |
| `clark-jacks-2006` (through matter's rulers) | nothing for the build: the north-east's flat hours are set beside the land machines' rung and nothing is built | the 1740s coal | none |

## What it leaves

- **Open pits**: the stripping shovel, the dragline, the bucket wheel and the haul truck, which hold most
  of America's fall after 1970; a later piece's.
- **The quarries' and the clay pits' own machines**: the cutter's ladder still stands for them, and the
  new uses do not reach them.
- **Pumping's and haulage's generations after 1900 on the land machines' ladder.** That is one ladder for
  all land. The sources here showed no rise for the electric pump that the ladder's electrical rung (4.0,
  no rise) would miss, and an electric winder at a tenth of the collieries in 1927; haulage after 1900 is the
  new haulage use's. No ladder by sector is proposed.
- **The pit's judging beyond the models.**
- **Energy after coal.**
- **The level of hands a unit at the base**: what a pit's hour of work is in coal, which this page does
  not touch.

## For the build

Every number the build writes, each with its source or "estimated, because". The build writes no share,
rung or sizing that is not here.

| what | value | source, or "estimated, because" |
|---|---|---|
| the face, rung 1 | idea `cutter`, ceiling 1.0, 1887, parents none | the base, the face's 2.96 tons of 1938 (HC Deb 3 December 1942, c1321W) |
| the face, rung 2 | idea `face_conveyor`, ceiling 1.08, 1905, parents `cutter` | 3.21 / 2.96: face workers 3.19 and 3.23 tons (HC Deb 30 July 1952, cc148–9W; search engine's text) |
| the face, rung 3 | idea `power_loader`, ceiling 1.52, 1934, parents `cutter`, `face_conveyor` | 4.49 / 2.96: 89.8 cwt in the first half of 1962 (HC Deb 23 July 1962, c101W) |
| the face, rung 4 | idea `powered_supports`, ceiling 2.88, 1958, parents `power_loader` | 8.53 / 2.96: 8.53 tonnes in 1978 (HC Deb 5 February 1979, c36W) |
| the haulage use | name `pit_haulage`, class haul, on `coalmine`, from 0.0, reach 0.33, needs none | reach: estimated, because the 1949 groups (HC Deb 5 March 1951) are split inside by estimate: (13.4 + 11.5) / 74.7 |
| its first idea | `pit_haulage`, 1912, parents `face_conveyor`, `motor_vehicle` | HC Deb 5 December 1912, c2488: in use below ground abroad by then (a bound) |
| its ladder | one rung, `pit_haulage`, ceiling 1.0 | estimated, because no measure of haulage's cost by generation was found |
| its machine | a flameproof diesel locomotive: 15 tonnes, of machinery and steel as the tractor's goods are split; 75 kW; oil a month at a third of the time, 75 kW × 0.33 × 208 h × 3.6 = 18,500 MJ of work; crew 1; life 20 years; 10 hands of haul | mass: Wikipedia, "List of Hunslet narrow-gauge locomotive designs" ("Brand", 15 tons); power: 100 hp, a 1940s film's synopsis (search engine's text, *unchecked*). Estimated, because no source opened gives them: the split of its goods, the time it runs (a third), its crew (a driver), its life (20 years, as the hoist's), and its hands (ten: the putters and pony-drivers of one main road, with nothing read to count them) |
| the minding use | name `pit_minding`, class tend, on `coalmine`, from 0.0, reach 0.55, needs `pit_haulage` | reach: estimated, because the splits are: (3.3 + 3.0 + 2.5 + 2.5) / 20.3; needs: HC Deb 6 April 1976 (the conveyor system controlled) |
| its first idea | `pit_minding`, 1976, parents `office_computing` | year: HC Deb 6 April 1976, c109W; parent: MINOS on minicomputers (a 1979 paper, search engine's text, *unchecked*) |
| its ladder | one rung, `pit_minding`, ceiling 1.0 | estimated, because no measure was found |
| its machine | the controls of one shaft's automatic winding and its conveyors: 2 tonnes of electrical goods; 10 kW, all the time, 10 × 730 h × 3.6 = 26,300 MJ of electricity a month; crew 0.33 (a control-room man shared by three such); life 20 years; 3 hands of tend | hands: about six winding enginemen a colliery (2,661 at 438 collieries, HC Deb 5 December 1967 and HL Deb 24 February 1988), two shafts, one man a shift on each: three a shaft. Estimated, because no source opened gives them: its mass, its power, its crew and its life |
| the colliery's line | haul 0.72, tend 0.19, clerk 0.03, judge 0.04, presence 0.02, on `coalmine` only, read under `tasks.rungs` | the groups of HC Deb 5 March 1951 and HC Deb 16 November 1927; the splits inside them estimated, as the table "Into the core's classes" says; presence from the Mines and Quarries Act 1954, s. 12 and s. 42 |
| matter's underground mines | haul 0.77, tend 0.14, clerk 0.01, judge 0.05, presence 0.03 (the fallback's four, with presence beside them) | the same groups, by matter's boundary (the table "The same groups as matter's boundary puts them") |

## Built

Built on 15 December 2026 from the table "For the build" above, asleep under `tasks.rungs` in the core and
under `p.era.rungs` in matter. Every number the build wrote is the table's, or is a number a machine's bill
needed that the table does not give, each marked where it stands.

- **The face's ladder**, `data/tasks.toml`'s cutter: 1.0, 1.08, 1.52 and 2.88, each rung's source the answer
  the table names. Read only under the switch, so with it off nothing moves.
- **The colliery's own line**, haul 0.72, tend 0.19, clerk 0.03, judge 0.04, presence 0.02, a `[[sector]]` line
  marked `rungs = true`: read only under the switch, and then in place of the shared line for the collieries
  alone, wherever it stands in the file. It is written before the shared line, since matter's
  `examples/tasks.rs` reads the lines into a map in which a later line wins.
- **Two new uses**, `pit_haulage` (haul, from 0 to 0.33) and `pit_minding` (tend, from 0 to 0.55, needing the
  haulage), on the collieries alone, each waiting on a rung idea of its own name in `data/content.toml`
  (`rungs = true`, stage 6, history's years 1912 and 1976 in `data/abroad_history.toml`, the parents the table
  gives), so that with the switch off neither is laid. Neither carries `pace`, `cap`, `found_after`,
  `discover` or a `switch`; `pace` and `cap` are now optional in a `[[use]]`, and a use laid with the switch off
  that lacks either is refused. The minding sits outside `tasks.tending`.
- **Sized against the cutter**, never absolutely, each use's arithmetic in its comment in `data/tasks.toml` and
  held by `tests/pit_rungs.rs`:

| | plant | run a month | minders | life | scale |
|---|---|---|---|---|---|
| the cutter (the game's calibration) | 87.7 machinery, 11.0 electrical goods: 2,011.6 kg at units.md's units | 1.10 electricity (matter's twin: 9,734 MJ) | 0.104 (two men) | 15 | 1.0 (18 hands of haul) |
| the pit's haulage | 15,000 / 1,067 of that mass, split as the tractor's plant by mass: 791.6 machinery, 609.0 steel | 18,500 MJ of work: 2.30 coal at the station, 2.58 oil | 0.052 (one man) | 20 | 1.8 (ten hands of haul) |
| the pit's minding | 2,000 / 1,067 of that mass in electrical goods: 415.7 | 26,300 MJ: 2.97 electricity | 0.0172 (a third of a man) | 20 | 1.8 (three hands of tend) |

  Two numbers the table does not give were needed: the split of the locomotive's mass, taken as the tractor's
  (the table says so), and how its oil becomes work. The work is turned into coal at the station, as units.md
  defines electricity (1.1 units of coal), and the coal into oil by the heat of a unit at the standard tonne of
  coal equivalent (29.3 GJ) and of oil equivalent (41.868 GJ): *estimated, because* the page gives the work and
  not the fuel, which takes the engine to turn oil into work as the station turns coal into electricity.
- **Both uses outlive the cutter**: a land sector's plant wears at the longest life of the uses that reach it
  (`tasks::land_life`), so under the switch the collieries' plant, the cutter's included, wears at 20 years, not
  15, from the first year, whether or not the new machines are found. (Since 15 December only the uses found
  set it: "The slump about 1970".)
- **Matter's copies**: `data/task_rule.toml` gains the two uses without `pace` and `cap`, and every use's ladder
  with each rung's year, held by the copy test to `data/tasks.toml` and to `data/abroad_history.toml`, both read
  at test time. `labour::GAME_USES` gains the two uses.
- **Matter's switch, `p.era.rungs`**: off by default; it turns `tasks` and `hand` on. Under it
  `labour::quality` reads every use's ladder, each rung whole from its idea's year, the world's frontier, and
  the two new uses are offered; off, a use without `pace` and `cap` is never offered.
- **Matter's machines**, in `data/machines.toml`: a flameproof diesel locomotive of 15 tonnes (found 1939, the
  first certified for Britain's mines; the use's idea is 1912, abroad), and the controls of a shaft's automatic
  winding and its conveyors (found 1976). Haulage by fixed engine and rope is not written as a machine: matter
  buys an engine's work, so it would be counted twice. No machine of the face is added for the later rungs.
- **Matter's underground mines** (`data/kinds.toml`) take presence 0.03 and the fallback 0.794 haul, 0.144 tend,
  0.010 clerk, 0.052 judge: the page's four over their sum, to three places.
- **Built otherwise than the page says:** nothing, but for one choice of form: the locomotive is found in matter
  in 1939, where the page gives its use's first idea as 1912, since the machine whose numbers are used is a
  flameproof diesel of Britain's mines.

## Measured

Measured on 15 December 2026, after the build and before any change to it.

**With the switch off, nothing moves.** The gate's sweep at 1900 against main (`--seeds 1-8 --rules game
--families 6`, settled and landfall): 1,255 and 1,274 facts both have, none differs. The eight islands to 2050
with nothing set, 4,856 facts, none differs; the colony's check 15 of 24 in both. The game's golden hashes
hold. In matter, with `p.era.rungs` off, the labour example prints main's to the digit at r 0.06 and 0.12 but
for the menu's counts (2,598 goods and 22,460 rows become 2,600 and 22,462: the two machines' products and
rows). The underground mines' fallback, committed alone after that check, moves coal's own row with the hand
pass on from 6.774 to 7.177 hours a tonne and with tasks on from 4.129 to 4.532 in 2000, and nothing with every
switch off.

**The core**, the gate's eight areas, both starts, to 2050, with `tree.causes`, ideas by sea and the land's
rungs on in every arm: (a) main with `tasks.rungs` off, (b) main with it on, (c) this build with the two new
uses left out (`tree.leave_out`), (d) this build whole; 16 runs an arm, and the eight areas run again town by
town for (b), (c) and (d). None failed.

```bash
isostate-core sweep --seeds gate --rules game --families 6 --start settled,landfall --end-year 2050 --standing --quiet --params BASE.toml --set tasks.rungs=false,true --out DIR
```

where `BASE.toml` sets `tree.causes`, `abroad.ideas` and `machines.rungs`; (c) and (d) add `tasks.rungs`, and
(c) `tree.leave_out = ["pit_haulage", "pit_minding"]`.

| | (a) | (b) | (c) | (d) |
|---|---|---|---|---|
| the diggings' share of all hands, 1950, settled | 0.149 | 0.156 | 0.149 | 0.154 |
| the same, 2000 | 0.153 | 0.150 | 0.147 | 0.129 |
| the same, 2050 | 0.153 | 0.147 | 0.149 | 0.137 |
| the same, 2050, landfall | 0.162 | 0.176 | 0.180 | 0.162 |
| the collieries' hands, 2050, settled | 0.097 | 0.097 | 0.099 | 0.084 |
| the same, landfall | 0.109 | 0.117 | 0.112 | 0.102 |
| coal a head, 2050, settled | 0.66 | 0.68 | 0.66 | 0.69 |
| the collieries' hands a unit of coal, 2050, settled | 0.089 | 0.088 | 0.085 | 0.074 |
| the cutter's part of haul at the collieries, median town, 2050 (settled, landfall) | | 0.39, 0.40 | 0.43, 0.43 | 0.43, 0.44 |
| the pits' hauling held, 2050, settled | 0.55 | 0.38 | 0.42 | 0.40 |
| the chained real wage over 1750, 2050, settled | 16.9 | 16.6 | 17.4 | 16.3 |
| the same, 1970 | 13.8 | 13.2 | 13.2 | 10.3 |
| the same, 2050, landfall | 8.9 | 8.9 | 9.1 | 10.0 |
| processor time over (b), settled, landfall | 1.04, 1.12 | 1, 1 | 0.98, 1.04 | 1.03, 1.15 |

- **Neither new use holds anything**, in any town of any area on either start in any year. The haulage is found
  in 1913 to 1920 and the minding in 1977 to 1984, one to eight years after history's years. In area 7 in
  1914 a unit of the haulage costs 63 months' wages, 49 of them its oil, where it holds ten hands; the minding,
  in 1979, 7.3 months' wages where it holds three. Sized absolutely (the locomotive's 15 tonnes at units.md's
  units, its work in oil at a third of the oil's heat, *estimated*, one man; the controls' 2 tonnes, their
  current at a station's third of coal's heat, *estimated*, a third of a man) the haulage would cost 288 months'
  wages and the minding 7.3: neither would hold anything either.
- **The face's ladder read again** takes more of the collieries' haul late (0.43 against 0.39 from about 1990)
  and a little less early (settled, 0.17 in 1930 against 0.19). Against Britain's coal cut by machine (8½ per
  cent in 1913, 59 in 1938, 81 in 1951) the cutter's part is near in 1913 and under a third of it by 1951 in
  every arm.
- **The colliery's own line** puts fewer hands at the pits in 2050 (0.084 of all hands against 0.097, settled),
  through fewer hands a unit of coal (0.074 against 0.088) and not less coal.
- **Coal a colliery hand falls** in every arm, main's with the switch off among them: about half its value in
  the cutter's decade by 2000, where Britain's output a man-shift rose 2.36 times from June 1914 to 1983–84 and
  America's deep mines' 6.1 times from 1949 to 2000. The pit's machines do not turn it; its cause lies outside
  them. (Traced below, in "Coal a colliery hand, traced": every arm had the land's rungs on, which stop the land
  machines' lift; on main with nothing set it does not halve.)
- **A slump under the switch.** In four runs of sixteen in (d), and in none of (b) or (c), the island slumps about
  1970: in settled area 22 machinery's price rises from 9.7 in 1966 to 121 in 1970, coal raised halves, and the
  chained real wage falls from 13.4 in 1960 to 2.4 and is back at 13.5 in 1980. It is not a machine bought: the
  collieries' plant wears at the longest life of the uses that reach them (`tasks::land_life`), the new uses' 20
  years against the cutter's 15, from the first year, whether or not either is found. With the two uses' life set
  to 15 in a copy of `data/tasks.toml`, or without the two uses, the same area runs smooth to 1980. Left as it is:
  a life is the machine's, and the mend belongs to how a sector's plant takes its life. (Found otherwise and
  mended below, in "The slump about 1970": with the life at 15 four runs still slump; the cause was the part
  above a falling top, given to the haulage.)
- **Without ideas by sea** (`abroad.ideas` off, the rest as (d)) the island finds the cutter between 1947 and 2040
  on the settled start, so the pit's two uses mostly never come.
- The standing check, (b) against (a), is 12 of 12 inside on both starts. The written check meets 13 of 29
  settled and 12 of 25 at landfall in (a), (b) and (d), 14 of 29 in (c); the colony's check 10 of 24 in all four.
  Processor time misses its bound at landfall: landfall area 21 runs half again as long in (d) (259 seconds
  against 174; 243 against 175 run again), the other seven 1.08 times.

**Matter**, the generic endowment, the labour example at r 0.06 and 0.12, with the fallback, `p.era.rungs` off
and on (`--set p.era.r=0.06 --set p.era.rungs=1`):

| coal's own row, hours a tonne | 1900 | 1950 | 2000 | 2050 |
|---|---|---|---|---|
| the hand pass | 7.18 | 7.18 | 7.18 | 7.18 |
| tasks, `pace` and `cap` | 5.45 | 4.88 | 4.53 | 4.23 |
| tasks, `p.era.rungs` | 6.37 | 5.69 | 4.99 | 4.66 |
| history: America's deep mines east (1949, 2000); bituminous (1900) | 2.96 | 1.62 | 0.266 | |

- Under the rungs the cutter's ladder ends at 2.88 where its cap was 6, so coal costs more hours: 3.5 times the
  deep mines' in 1949 and 18.8 times in 2000. The minding is at work from 2000 (40 machines, 90 in 2050) and
  holds 0.30 of the pit's tend in 2000; the locomotive never works. The machines hold 0.56 of the pit's haul in
  2000 against 0.69 with pace and cap. At r 0.12 coal's row moves by under 0.02 hours.
- The mended list with `--rungs` against without: in 1900 coal's hours a unit, 0.178, are no longer nearer
  history's 0.086 than every switch off's 0.045 (0.152 without the rungs); one new turn-off fault (back off: oil's
  share in 1910, 0.071 to 0.165 and back); the balance's shortfall of 1980 is gone and three small ones in uranium
  ores from 2030 come; atoms and books hold.
- Processor time of the labour example at r 0.06: 125 seconds without the rungs, 114 with.

## Coal a colliery hand, traced

Traced on 15 December 2026, after "Measured" above found coal a colliery hand halving from 1900 in every arm.
Those arms all had `tree.causes`, ideas by sea and the land's rungs on (`BASE.toml` above), so the trace was
made twice: on main with nothing set, the game as it is played, and with those three switches on. A probe
(`cargo run --profile work -p isostate-core --example coal_hand -- AREA OUT.csv [--start landfall]
[--params FILE]`) reads every colliery's coal and hands each month, and takes coal a hand apart by the
colliery's own sum, `Y = A × f × (h / (hands an hour × (1 + c)))^0.7`, where `A` is the content's 28 times the
town's tools and the land machines' lift, `f` the deposit a working leases, worn by what has been raised from
it, `h` its hands, and 0.3 the deposit's share:

```
coal a hand = A × (deposit a hand)^0.3 × (hands an hour of work × (1 + c))^-0.7
```

The deposit a hand is split in two: the wear (`f` over the same lease unworn) and the hands on each unit of
unworn deposit. Each factor is a mean over the collieries weighted by their coal, then over the gate's eight
areas; the probe's coal equals the sweep's `out_coal` to the digit, and the sweep's own measure (`out_coal_per_head`
× people over `hands_coalmine` × people in work) agrees with the probe's count of hands to 0.07 in every decade.
So the measure holds: there is no fault of a unit or a count.

**On main, coal a hand does not halve.** Over its 1900 value, the mean of the eight areas:

| | 1910 | 1930 | 1950 | 1970 | 1990 | 2000 | 2050 |
|---|---|---|---|---|---|---|---|
| main, settled | 1.11 | 1.26 | 1.28 | 1.19 | 1.22 | 1.24 | 1.23 |
| main, landfall | 1.15 | 1.14 | 1.15 | 1.05 | 0.81 | 0.74 | 0.61 |
| `tree.causes`, ideas by sea, the land's rungs: settled | 0.93 | 0.73 | 0.62 | 0.53 | 0.48 | 0.48 | 0.46 |
| the same, landfall | 0.90 | 0.65 | 0.59 | 0.52 | 0.45 | 0.42 | 0.41 |
| the same with `machines.rungs` off again (the ramp back): settled | 1.14 | 1.23 | 1.22 | 0.98 | 0.83 | 0.78 | 0.70 |
| the same, landfall | 1.08 | 1.08 | 1.08 | 0.88 | 0.69 | 0.63 | 0.60 |
| history: Britain's output a man-shift, over June 1914 | | 1.13 (1938) | 1.06 (1947) | 2.16 (1976) | 2.36 (1983–84) | | |

**Taken apart, 1990 over 1900** (geometric means of the eight areas):

| | the land machines' lift | the deposit's wear | more hands on each lease | the cutter | far from town | spread among pits | coal a hand |
|---|---|---|---|---|---|---|---|
| main, settled | 2.49 | 0.58 | 0.70 | 1.19 | 0.91 | 1.01 | 1.13 |
| main, landfall | 2.45 | 0.44 | 0.66 | 1.32 | 0.96 | 0.89 | 0.78 |
| switched, settled | 1.03 | 0.60 | 0.68 | 1.27 | 0.96 | 0.93 | 0.46 |
| switched, landfall | 1.04 | 0.55 | 0.66 | 1.29 | 0.97 | 0.91 | 0.45 |

(The last column is the product's; the arithmetic mean of the areas' own ratios, in the table above, differs by a
few hundredths.)

**The cause, named.** Four things, all of them rules doing what they say:

1. **The land machines' lift stops.** In the game's rules the pits' pumps and wagonways ride the land machines'
   quality, whose ceiling the ramp raises from 1901 (`machines.ramp`, "a stand-in ... for the generations of farm
   and pit machinery the content does not have", [machines.md](../rules/machines.md)): the lift goes from 9.9 in
   1900 to 24.3 in 1990, 2.5 times. Under `machines.rungs` the ceiling is the ladder read from wheat's hours an
   acre, 4, 4 and 4, and the lift stands at 11.2 to 11.4 from 1900 on. machines.md saw it already: under the rungs
   "the collieries' stands still or falls, where the ramp lifted both".
2. **The deposit wears** (mines.md, E): by 1990 the collieries meet 0.55 to 0.60 of the richness they met in 1900,
   on either start and in either world. This is the pits going deeper into thinner, poorer ground: a true cost,
   which the model means.
3. **More hands crowd each lease.** The workings stay about as many (55 to 57 on the settled island, 56 to 66 at
   landfall) while the hands on each rise 2.6 and 3.1 times; a lease's reach is fixed, so the hands on each unit of
   unworn deposit rise 3.6 to 4 times, and at the deposit's share of 0.3 that takes a third off coal a hand. Also a
   true cost of the rule as written: diminishing returns on a fixed deposit.
4. **Against them, the cutter alone.** It holds 0.52 to 0.59 of haul by 1990 at quality 5.7 to 6 (its cap), which
   brings an hour's hands to 0.70 to 0.78 and lifts coal a hand by 1.19 to 1.32: the logarithmic schedule of "The
   ceiling-to-hands check", above.

On main, (1) offsets (2) and (3) on the settled island, and coal a hand stays near 1.2. At landfall the colony's
coal grows 3.2 times from 1900 to 1990 (the settled island's 2.0), so the wear and the crowding outrun the lift
and it falls to 0.81, then 0.61 by 2050. With the three switches on nothing carries the pits after 1900 but the
cutter, and coal a hand halves on both starts. Coal's price over the wage says the same from the other side (a
colliery hires until an hour of work costs `(1 − 0.3)` of what it raises, so coal a hand moves with the wage over
coal's net price): on the settled island it goes from 0.078 in 1900 to 0.154 in 1990 under the switches and from
0.083 to 0.062 on main.

**Played to check it.** With the three switches on and `machines.rungs` turned off again, so that the ramp is back,
the lift rises 2.2 times by 1950 and coal a hand with it: 1.22 in 1950 on the settled island and 1.08 at landfall,
as on main. After 1950 the ramp is at its top, and the wear and the crowding take it down at about 1 per cent a
year, to 0.83 and 0.69 in 1990 (faster than on main, since with ideas by sea the cutter comes in 1897 and the island
raises more coal sooner: the deposit is worn to 0.50 and 0.43 of 1900's by 1990). So the land's ladder is the
cause of the halving from 1900 to 1950, and the wear and the crowding, unopposed once any lift stops, the cause of
the fall after it, on every reading.

**No fault is mended.** The measure is sound, and each factor is a rule's own. What is missing is a rule, and
none is added here.

**What history shows, and what the rule would need.** Britain's pits went deeper and their seams thinner through
the whole period (the wear the model has), and their output a man-shift still rose 2.36 times from June 1914 to
1983–84, while the pits themselves fell from about 1,100,000 hands to 181,000 (the sources above). Three things the
island's collieries do not have carried it:

- **the machines beyond the face**: the haulage, winding and minding this page reads (the face's share of shifts
  fell from 0.39 in 1938 to 0.22 in 1985–86, so the rest of the pit was mechanised as fast as the face). In the
  game's rules the ramp stood in for them; under the rungs nothing does, since the pit's haulage and minding
  never hold anything ("Measured");
- **larger leases**: the pits that survived were far larger, each working a take that rope haulage, then belts and
  locomotives, let it reach. The rule would need a working's reach to grow with the haulage it has (`mines.reach`
  is 2 cells, fixed), so that a pit grows by taking more deposit and not only by crowding more hands onto the same;
- **the face beyond the logarithmic schedule**: see "Letting a whole task go to machines", below.

A rule for the first would be the land machines' ladder read for the pits on their own series (output a
man-shift elsewhere than the face, which the page's sources give from 1938), not wheat's; for the second, a lease's
reach that rises with the haulage use's part, read from the sizes of collieries by decade (not opened here). Both
are the core's and neither is built.

## The slump about 1970

"Measured" put the slump of four runs in sixteen under `tasks.rungs` down to the collieries' plant wearing at the
new uses' 20 years. Played again over all sixteen, that is not its cause:

| arm (d), the sixteen runs, to 2050 | runs that slump |
|---|---|
| main | 4: settled 7, 22, 23; landfall 23 |
| only the uses found set the plant's life (`tasks::land_life`) | 4: settled 7, 13, 23; landfall 23 |
| the life weighted by the plant each use holds | 6 |
| the two uses' life set to 15 in a copy of `data/tasks.toml`, main's code | 3: settled 7, 23; landfall 23 |
| (c), the two uses left out, with the weighted life | 0 |
| both mends below | **0**; machinery's price at most 1.9 times its 1960 value in any run to 1985 |

(A run slumps where its chained real wage falls in some year from 1962 to 1985 below two thirds of its 1960 value.)
The haulage is found between 1913 and 1920, so from then it sets the life whether or not it holds anything; and
with the life at 15 the slumps stay. What needs the two uses is something else.

**The cause.** Each quarter of settled area 22 from 1960, the collieries' share of haul held, their town's target
for it, and the plant meant for that share: in 1964 the town's target dips below what the collieries hold (0.311
against 0.310, and down to 0.12 by 1967), while what they hold falls no faster than the plant wears. The rule gives
the part held above the town's top to the dearest use (`tasks::above_top`), and the dearest is the haulage, which
holds nothing in the town (its part has no width: a unit costs ten wages, the cutter's half of one) but reaches a
third of haul. So the collieries meant to hold that slice with locomotives: the plant meant for an hour of their work
went from about 3,000 steel and 280,000 machinery to 1.7 million steel and 2.3 million machinery in a year, and they
ordered a quarter of what they lacked every month. Machinery's price went from 6.5 to 82 by 1968, and coal,
electricity and steel fell with it. The rule's own comment names the same fault for office machines, and mends it
there by reach alone.

**The mend.** What a sector or a works holds above its town's top goes to the dearest use that holds a part in the
town; a use listed with a part of no width holds nothing there, and is not given it. Kept beside it, the managing
session's mend: only the uses found set the plant's life (until now the farms' plant wore at the combine's 12 years
before the combine was found, where the tractor's is 10, and the collieries' at the pit's 20 years from 1750). The
life weighted by each use's plant was tried and left out: it moved more of the game and no slump.

**What it moves.** Under `tasks.rungs` (arm (d), the same sixteen runs) no run slumps, and the sweep took 139
seconds against 169 to 210 for the arms above (time on the clock, on a shared machine: read loosely). Under the game's rules the mends act only
after 1900: on the eight areas to 2050 not one of the 429 facts of 1850 and 1900 differs from main's, and the
standing check is 12 of 12 inside. The real wage grows 1.53 per cent a year from 1900 to 1970 (1.19 to 1.77 by
area), as on main, and 2050 over 1970 is 1.46 (1.25 to 1.97) against main's 1.46 (1.27 to 1.97). The colony's check
meets 12 of 24 at landfall against main's 13: two islands of eight (1 and 8) have one year with hunger after 1900,
where main has none at landfall; over the sixteen colony runs and the eight areas together the years with hunger
after 1900 fall from 8 to 5, all single years or short runs on one island. The game's golden hashes moved from 1901
on, on both starts: at landfall by the plant's life alone, on the settled island by `above_top` (where office
machines, once office computing is cheaper, were the same case). One test reading one history moved with them:
the plain-against-quick courses test is played on island 7 to 1966, island 6 laying no trunk link at the prices
either side by 2000.

## Letting a whole task go to machines

"The ceiling-to-hands check" found that the tasks rule's form cannot carry the pit's history: with the shares as
written, tend and judge hold a colliery at 0.45 or more of 1914's hands a unit whatever the face's quality, where
Britain's output a man-shift came to 0.42 by 1983–84 and America's deep mines far lower. Three ways the form could
let a whole task go to machines, each worked by hand in the check's own frame (history's wage from 1914, the face's
ladder read again, 1984; the sums kept outside the repository with the check's), and none built:

| hands a unit in 1984, over 1914 | as written (0.60 / 0.30 / 0 / 0.10 / 0) | as read (0.72 / 0.19 / 0.03 / 0.04 / 0.02) | the face's quality it needs for 0.42 (written, read) |
|---|---|---|---|
| the form as it is | 0.78 | 0.72 | none; 24 |
| A. a share that falls as a machine for it is found (all the tend and judge that served the hauling held) | 0.57 | 0.61 | 5.9; 7.4 |
| A, half of it | 0.68 | 0.67 | |
| B. tasks merged: haul and tend one class, on haul's schedule (0.3 to 100) | 0.64 | 0.64 | 9.6; 9.2 |
| B, on a schedule from haul's foot to tend's top (0.3 to 1,000) | 0.76 | 0.76 | |
| C. a task's hands a unit falling with the plant's scale (tend, clerk and judge as size^-0.5), at the island's own sizes: main's settled collieries raise 1.97 times as much a working in 1990 as in 1900 | 0.65 | 0.64 | 20; 13 |
| C, at the switched island's sizes (0.93: its workings raise less each) | 0.79 | 0.74 | |

Britain's ruler is 0.42; America's deep mines, 0.16.

**A. A share that falls as a machine for it is found.** A use would carry, besides its own class, the part of
another class that exists only to serve the tasks it takes: the face's machines would take with them some of the
minding and overseeing of hand-filling (the putters' and pony-drivers' tending, the deputies' watch over a face of
hand-getters). The sector's share of that class falls as the use's part of its own rises, `sh_tend × (1 − θ ×
held_haul)`, with `θ` read for the use. *What it would move:* the floor goes, and the face's ladder could reach
history's 0.42 at a quality of 6 to 7, within reach of the face's ladder had it a fifth rung. *What it risks:* an
hour of work that shrinks is a productivity gain made outside the schedule's prices, so the tasks taken must be
charged to the use's units, or the use is cheaper than it is and taken up too fast; `θ` has no source yet (the
nearest, the share of Illinois's workers in direct production, 66 per cent in 1923 and 17 in 1956, mixes it with
the face's own gain), and it counts the face's gain twice if the face's ladder already holds it (the face's output a
man-shift counts every face worker's shift, the minders among them).

**B. Tasks merged.** The colliery's haul and tend would be one class, so that one machine's schedule runs across
both. *What it would move:* on haul's schedule it gives 0.64; on a schedule wide enough to hold tend's hardest tasks
it gives nothing (0.76), since the logarithmic schedule then spreads the same quality over more tasks. *What it
risks:* the classes are the rule's vocabulary everywhere (the words, matter's copy, the pay by class, the hands'
schooling), and merging them for one sector would put a cutter on tasks no cutter did; every use on the sector would
need sizing again. It is the bluntest of the three, and on any honest schedule it helps least.

**C. A task's hands a unit falling with the plant's scale.** Some of a pit's minding and overseeing is fixed by the
pit, not by its tons: a shaft wants its winding engineman, a district its deputy, whatever it raises (the 2,661
winding enginemen of 1966 were about six a colliery, "What one machine did"). The sector's tend, clerk and judge an
hour of output would fall as the working grows, `size^-e`. *What it would move:* this is the truest of the three to
history, which closed small pits and kept large ones (from 1,104,400 persons in 1913 to 181,100 men at 170 pits in
1983–84); with Britain's own rise in coal a pit it would go far. On the island it moves little: main's settled
collieries raise twice as much a working by 1990 (0.64 to 0.65), and under the switches their workings raise less
each than in 1900, so it moves nothing (0.74 to 0.79). *What it risks:* economies of scale inside a rule of constant
returns to work on a fixed deposit (the deposit's share, 0.3), which can make the largest working take everything;
it ties the tasks rule to the mines rule's sizes; and it needs `e`, which no source opened gives.

**Which I would choose, and why: A, built behind a switch, priced, and only once its `θ` is read.** It is the one
change that acts on the floor itself, in the rule's own terms (a use and the tasks it takes), for any sector, and it
reaches history's 0.42 with a face of 6 to 7, about twice the 2.88 read (the face's own figure was 4.5 times 1938's
by March 1986, a rise of the closures that the page did not read as a rung). B helps less and breaks more. C is
the most faithful to how the pits' hands fell, but on the island it waits for workings that grow, which they do not
until a working's reach grows with its haulage ("Coal a colliery hand, traced"): it belongs after that rule, and A
does not wait for it. A's `θ` should be read as the face's and the pit's own sources allow, from the split of the
1949 groups between work that served the hand-getters and work that did not, and the tasks it takes must be charged
to the use's units at their own class's worth, so that nothing is free.

Two things hold whichever is chosen. The logarithmic schedule stays the deeper limit: even with the floor gone the
face's 2.88 holds 0.57 of haul at history's wage in 1984. And none of the three touches the island's own halving
under the switches, which comes from the land machines' lift stopping, the deposit's wear and the crowding of
leases, not from the tasks rule's floor.

## The pit after 1950, read

Read on 15 December 2026, after "Coal a colliery hand, traced" and before any code: form A's `θ` had no source,
and the face's ladder stopped at 1978. This part reads the colliery's hands by group from 1913 to 1980, puts a
`θ` on each of the pit's tasks, dates and sizes the late machines, and works the check by hand again from 1950 to
1983. The same rules hold as above: every figure names its answer, Hansard's answers by date and column, and what
came only from a search engine's text is *unchecked*. Nothing was downloaded. The sums are two short scripts kept
outside the repository, as the check's were.

### The colliery's hands by group, 1913 to 1980

No open source counts the colliery's hands by task after 1949. What the answers give are the three groups, the
face's share of the shifts below ground (from the face's own output a man-shift and the underground's, neither of
them the ruler), the men on the books above and below ground, and some trades by name.

| when | the face's share of the hands or shifts below ground | surface hands for each hand below ground | source |
|---|---|---|---|
| 1913 | | 0.24 | HC Deb 21 April 1931, c769: 890,800 below ground, 213,600 on the surface |
| February 1919 | | 0.26 | HC Deb 5 March 1919, c381 |
| October 1924 | 0.51 | 0.26 | HC Deb 16 November 1927, c1064W |
| 1927 | | 0.23 | HC Deb 20 February 1940, c1159: 814,078 and 190,928 wage-earners |
| 1938 | 0.44 (the narrower "face workers" of 1941) | 0.26 | HC Deb 9 December 1941, c1377; HC Deb 20 February 1940 |
| December 1949 | 0.53 | 0.29 | HC Deb 5 March 1951, c14W |
| October 1967 | about 0.39 (130,000 face workers of 419,400, about four fifths of them below ground) | | HC Deb 5 December 1967, c258W; HC Deb 29 October 1981, c400W (manpower) |
| 1968 | 0.42 (53.8 cwt a man-shift below ground over 128.2 at the face) | | HC Deb 26 February 1975, c179W (underground, the year); HC Deb 25 October 1973, cc707–8W (face, September) |
| 1970 | 0.41 (57.4 over 139.2) | | the same two answers |
| 1972 | 0.39 (55.8 over 144.3) | | the same |
| 1973 | 0.39 (58.1 over 148.2) | | the same |
| end of 1979–80 | | 0.26 (185,759 below ground, 47,704 on the surface) | HL Deb 7 July 1980, c1010WA (*unchecked*: a search engine's text) |

Two things stand out. **The surface kept its fifth of the pit's hands** from 1913 to 1980 (0.23 to 0.29 of a hand
for each below ground), through the screens' and washeries' machines, the electric winder and the closing of
small pits. **The face lost a quarter of its share below ground**, from about half in 1924 and 1949 to four
tenths from 1968, as its machines came: the work elsewhere below ground fell more slowly than the face's.
(Eurostat's underground output a man-shift for Britain in 1975, 68.8 cwt in HC Deb 6 April 1976, cc108–9W, would
give 0.44 against the face's 155.8, but it is on another basis than the Board's own 55 to 58 cwt of 1972–74, so
it is not used.)

The trades named in 1966–67 (HC Deb 5 December 1967, cc256–8W) show what the machines brought and what was fixed
by the pit. Mechanics and electricians at the collieries and central workshops were 38,139 in August 1967, about
nine per cent of the manpower; the officials (deputies, overmen, shotfirers) 6.2 per cent; the clerical grades
4.1. The hands that a pit needs whatever it raises, by shaft or by law (winding enginemen 2,661, managers 491,
under-managers 846, and the ventilation, safety and dust officers 921), came to about 4,900, **1.2 per cent of
the manpower**. The ponies below ground went from 73,024 in 1913 to over 20,000 in 1947 and 4,067 in June 1965
(HC Deb 30 May 1935; HC Deb 21 June 1966).

America's split (Bureau of Labor Statistics, Bulletin 1305, 1961, table 25B, from Illinois's coal reports) shows
the same thing more starkly: the "direct production" workers were 66 per cent of all in 1923, 23 in 1947 and 17
in 1956, so the other hands for each direct one rose from 0.51 to 4.73 as mechanical loading and the continuous
miner came. Illinois's tonnage was not opened beside it, so no share a ton is read from it. No national split by
occupation in the Minerals Yearbook was opened (below).

### Hands a unit by group, 1950 and 1973

Put together without the overall output a man-shift (the ruler): the face's hands a unit from the face's own
output a man-shift (3.23 tons in 1951, HC Deb 30 July 1952, *unchecked*; 148.2 cwt in September 1973), the other
hands below ground from the face's share of the shifts below ground (December 1949's groups; 1973's two series),
and the surface from its hands for each one below ground (December 1949; the books of 1979–80). Of each group's
hands a unit of coal, the share that went from about 1950 to 1973:

| group | share of the 1949 wage-earners | share of its hands a unit that went, 1950 to 1973 (to 1970) |
|---|---|---|
| at the face | 41.2 | **0.56** (0.54) |
| elsewhere below ground | 36.3 | **0.23** (0.25) |
| on the surface | 22.5 | **0.48** (0.47) |
| the whole pit, as their sum | | 0.42 (0.42) |

As a check, and nothing read from it: the sum implies an overall output a man-shift of 26.6 cwt about 1950 and
46.2 in 1973, where the ruler gives 24.0 (1949 and 1951) and 44.3 (September 1973). The base is a tenth high (the
face's figure of 1951 against the groups of December 1949, and men against shifts), the end four per cent.

Into the core's classes by December 1949's split of each group ("Into the core's classes", above), the share of
each class's hands a unit that went from 1950 to 1973: **haul 0.45, tend 0.37, judge 0.23, presence 0.23**.

### `θ` for each of the pit's tasks

Form A writes a class's share as `sh × (1 − θ × held_haul)`. Read here as the brief asks, "the share that went when
its machine came": a class's share of its hands a unit that went from 1950 to 1973, over haul's own share that
went in the same years (0.453), so that `θ` is what went of the class for each part of haul the machines took.

| the pit's task | its class in the core | its machine | went, 1950 to 1973 | `θ` | how sure | source |
|---|---|---|---|---|---|---|
| the face: hewing, filling, timbering, moving the conveyor | haul | the cutter's ladder | 0.56 (0.65 from 1938 to 1978, the ladder's own) | none: haul held goes one for one in the rule | fair | the face's output a man-shift, above |
| haulage below ground | haul (the putters, the pony-drivers, the rope-riders), with some tend | the pit's haulage (locomotives, belts in the roads) | 0.23 for the whole group it sits in | none for its haul; the group shows the haulage machines took far less than the face's (0.23 against 0.56) | weak: the group is not parted | the groups, above |
| winding | tend (winding enginemen, banksmen, onsetters), presence where men ride | automatic and remote winding | not read: one count only (2,661 in April 1966, about six a colliery) | not read; under one per cent of the hands, and a winder carrying men is a person's by law (Mines and Quarries Act 1954, s. 42) | *unchecked* | HC Deb 5 December 1967 |
| draining | tend (pumpmen) | the electric pump, then remote control of fixed plant | not read: no count opened | not read; inside the 6.0 of tend below ground, by the estimate above | *unchecked* | none |
| minding and fitting | tend | the machines of every task, and the pit's minding | 0.37 | **0.81** | fair in its groups, weak in the split inside them | the groups, above |
| officials and staff's judging | judge | none of the rule's | 0.23 | **0.51** | weak | the groups; the officials 6.2 per cent of the manpower in 1966–67 against an estimated 5.0 in 1949 |
| the deputies' examinations | presence | none may take it (s. 12) | 0.23 | **0** | by law | the Act |
| the clerks | clerk | office machines | not read: the clerical grades were 4.1 per cent in 1966–67, some in the Board's offices, against an estimated 3.0 | 0 | *unchecked* | HC Deb 5 December 1967 |

**What these `θ` hold besides machines.** Read so, `θ` is an upper bound on the machines' part. Between 1950 and
1983 the pits fell from about 900 (not read here) to 438 in March 1967 and 170 in 1983–84 (HL Deb 24 February
1988, c1283WA), and the average colliery's output rose 12 per cent in two years from 1967 (HC Deb 9 April 1970,
c762). The presence and the judging went as far as the haulage below ground did (0.23), and no machine may take
an examination: what went there is the districts' and the pits' growth, which is form C's cause and not form A's.
The trades fixed by the pit were too few (1.2 per cent) for the closures to act through them; they acted through
the districts and their officials. So `θ` of judge may be half of 0.51 or less, and of tend somewhat under 0.81.

### The late machines

Each with the task it takes, its first regular use, its spread, and its quality against what it replaced. The
quality is read on the face's own output a man-shift where the machine is a rung of the face's ladder; elsewhere
no measure was found.

| machine | the task it takes, and how much of it | first regular use | spread by decade | quality against what it replaced | how sure | source |
|---|---|---|---|---|---|---|
| the face conveyor, then the armoured face conveyor | the face's carrying, and with the shearer the moving of the face | 1905 (Sutcliffe, Glasshoughton) | conveyed under 10 per cent of coal in 1913, 17.4 in 1930, 43.0 in 1935, 61 in 1940, 73 in 1946, 87 in 1951 | 1.08 (rung 2: the face's 3.21 tons of 1951–52 over 2.96 of 1938) | fair | HC Deb 2 March 1953, c10W; ladders.md; above |
| the shearer-loader (Anderton) | the face's cutting and filling: the fillers were the coal-getters' 19.0 of the face's 41.2 in 1949 | patented 1953, first at work at Groves Ravenhead in 1954 (the brief's 1952 is in no source opened) | power-loaded: 1⅓ per cent in 1945, 8 million tons (about 4 per cent) in 1950, 9½ per cent in 1955, 69 million tons (about a third) in 1959, 37½ per cent in 1960, over 70 in the first half of 1964; "nearly all deep-mined coal" by mechanised methods in 1970; the shearer half the coal by 1966 and 80 per cent by 1977 | 1.41 (rung 3 over rung 2: 4.49 tons in the first half of 1962 over 3.21) | fair | HC Deb 15 February 1960; HC Deb 16 July 1964; HC Deb 9 April 1970, c762 (Mr Benn); Wikipedia, "Anderton Shearer Loader" (last edited 11 March 2026) |
| the plough (Löbbe's, Westfalia Lünen) | the face's cutting and filling, in soft seams | Germany, the 1940s; in Britain trials from 1959 (Blackwell) and 1965 (Lofthouse) | not read: no count of plough faces found | not read | *unchecked* | catalogue entries of the National Archives and Museum Wales, in a search engine's text only |
| the continuous miner | cutting and loading in room-and-pillar working, America's | 1948 (Joy's 3JCM; the Colmol) | America's underground coal: 0.8 per cent in 1950, 2 in 1952, 23 in 1959, 31.7 in 1960, 56 about 1974; not regular in Britain (no source shows it) | 1.24 against the conventional mechanised mines and 2.44 against hand-loading, whole mines, 1959 | fair | Bulletin 1305, tables 6A and 6B; Bulletin 1799 (the wage chronology, 1933–74), p. 1 |
| powered roof supports | setting and drawing the props, packing, and advancing the conveyor: most of the "other face workers", 20.8 of the face's 41.2 in 1949 | 1958 (the Roof-master, too new to judge) | on 44 per cent of faces at the end of 1967 and about 80 per cent at the end of 1969 | 1.89 (rung 4 over rung 3: 8.53 tonnes in 1978 over 4.49 in 1962; it holds the heavy-duty face of the 1970s too) | fair | HC Deb 7 July 1958; HC Deb 9 April 1970, c762 (read in full here); HC Deb 5 February 1979 |
| the remotely operated face (ROLF) | the face machines' minding | Newstead and Ormonde, 1963 | trials at four collieries in 1964; two faces "making partial use of these techniques" in October 1966, raising 2,200 and 4,500 tons a week; control from the surface "still some way off" in April 1976. It did not spread | not read | fair for the years; no measure | HC Deb 28 November 1963; HC Deb 16 July 1964; HC Deb 25 October 1966, c148W; HC Deb 6 April 1976, c109W |
| automatic and remote winding | the winding enginemen's minding of coal winding; not men's | the electric winder at about 240 of 2,680 collieries in 1927; automatic coal winding by 1956 | not read | not read | *unchecked* | HC Deb 22 March 1927; a 1956 newsreel's synopsis (search engine's text) |
| electric, then computer, monitoring and control (MINOS) | the attendants of conveyors, pumps and fans | one colliery's conveyors controlled from the surface by April 1976 | twelve collieries with remote monitoring hoped for by the end of 1977; MINOS on minicomputers, described in 1979; tried in an American mine in the later 1980s, where belt delays fell | not read | fair to 1977; *unchecked* after | HC Deb 6 April 1976, c109W; the MINOS papers in a search engine's text |
| retreat longwall and the heavy-duty face | every face task, and the roads driven before the face | the 1970s and 1980s, by search text | not read for Britain: asked in 1979 and left to the Board (HC Deb 7 February 1979, c187W). America's longwall mines raised 26.7 per cent of underground coal in 1983, 31.3 in 1993 and 46.3 in 1997 (*unchecked*) | not read on its own: the face's 13.35 tonnes of March 1986, 1.57 times 1978's, is the closures' and the strike's end | *unchecked* | HC Deb 17 March 1986; an EIA analysis paper's table, search text |

So of the late machines only the face's three have a quality, and they are the face's ladder already (1.08, 1.52,
2.88). The haulage, winding and minding machines have years and spreads, some of them, and no measure; the
retreat face has neither in an open British source.

### The hand check again, 1950 to 1983

The check's own formulas ("The ceiling-to-hands check", above), with form A added: each class's share times
`1 − θ × held_haul`, where `held_haul` is the cutter's part of haul at history's wage and the face's quality.
The colliery's line as read; history's real wage, `g` 1.72 in 1950 and 3.72 in 1983; the face's rungs known in
full from the years they were read at their best (1.08 from 1950, 1.52 from 1962, 2.88 from 1978); the minding use
at its whole reach of tend from 1976, its minders not counted (a bound). The frame reproduces the page's form A
of 1984 over 1914 (0.57 as written, 0.61 as read, `θ` 1 on tend and judge).

**The rulers, 1950 to 1983.** Britain's output a man-shift went from 1.20 tonnes in 1949 to 2.43 in 1983–84 (HC Deb
20 December 1979; HC Deb 15 July 1985): hands a unit 0.49 of 1950's. By the man-year, from 295 tons in 1950 (HC Deb
1 February 1960, cc623–4) to about 497 tonnes in 1983–84 at most (HL Deb 24 February 1988): 0.59. The band is
**0.49 to 0.59**. On the way, the man-shift's hands a unit were 0.84 of 1949's in 1960 and **0.54 in 1970**
(28.03 and 44.10 cwt, HC Deb 24 January 1972), and stood there to 1978 (2.25 tonnes).

| hands a unit, over 1950, the line as read | 1970 | 1983 |
|---|---|---|
| the form as it is | 0.90 | 0.78 |
| the same, with the minding use from 1976 | 0.90 | 0.65 |
| **form A, `θ` as read (tend 0.81, judge 0.51)** | 0.86 | **0.70** |
| **form A, `θ` as read, with the minding use** | 0.86 | **0.63** |
| the same with a fifth face rung of 4.51 (March 1986's face, not admissible: the closures) | 0.86 | 0.54 |
| form A, `θ` 1 on tend and judge, with the minding use | 0.85 | 0.61 |
| form A, `θ` as read, the rungs dated by their take-up (1.52 from 1964, 2.88 from 1969) | 0.73 | 0.70 |
| Britain, the rulers | 0.54 | 0.49 to 0.59 |

The face's quality the form would need in 1983, with form A and `θ` as read: 5.0 for the band's top (0.59) and 8.2
for the man-shift (0.49); with the minding use as well, **3.5 and 6.0**. The form as it is would need 9.9 and 19.0.

**What it says.** With every number as read, form A and the late rungs do not carry coal a hand from 1950 to 1983
into the rulers' band: they come to 0.63 against a band whose top is 0.59. `θ` takes 0.08 off (0.78 to 0.70); the
minding use, were it to hold its whole reach, another 0.07. What is missing, in the order it matters:

- **A face beyond 2.88.** A quality of about 3.5 would reach the band's top, and 6 the man-shift. The heavy-duty
  retreat face of the late 1970s and 1980s is the generation that would hold it, and no open source here gives its
  output against the advancing faces' in one year: March 1986's 4.51 times 1938's is the closures' and the
  strike's end, and is shown only as a bound. A fifth rung needs a source of its own (Tomaney's thesis and the
  Board's reports, below, are where it would be).
- **The timing.** History's fall came by 1970 (0.54) and then stood for a decade; the form's comes at 1978 (0.86 in
  1970), and with the rungs dated by their take-up still only 0.73. The logarithmic schedule gives a quality of 2.88
  less than a fifth of haul more; the wage does as much again, slowly.
- **The minding use holding its part.** In every run it holds nothing ("Measured": a unit at 7.3 months' wages).
  Its third of the gap is there only if its price allows it.
- **Presence and judge by the pit's size.** They went 0.23 from 1950 to 1973 with no machine to take them. That is
  form C's, after a working's reach grows with its haulage ("Coal a colliery hand, traced").

America's deep mines, six times from 1949 to 2000, stay far beyond any reading here, as before.

**For a build of form A**, should one be made: `θ` of tend 0.81, of judge 0.51 (or half of it, for the pits' size),
of clerk 0 and of presence 0, all read from the groups of December 1949 and the face's and underground's output
a man-shift of 1951 and 1973 as above; *fair* in their groups and *weak* in the split inside them. The tasks taken
must be charged to the use's units at their own class's worth, as "Letting a whole task go to machines" says.

## Form A, built and played

Built on 15 December 2026 behind `tasks.whole`, off by default and under the game's rules
([tasks.md](../rules/tasks.md), "Whole tasks", has the form, the price and every number). Three choices the
page above did not settle:

- **General, read for the pit.** The form sits where the works, the land's sectors and the carters all hold
  their machines, and a `[[whole]]` line of `data/tasks.toml` gives a place its `theta`; only the collieries
  have one (tend 0.81, judge 0.51), and every other place's is 0, not read. It is carried whichever share line
  the collieries read.
- **The price.** "At their own class's worth" was taken as the worth of the hauling task each freed hand served,
  not the class's mean: tending's mean over its schedule is 145 machine units a hand and judging's 3,746, which
  would make the face's machines a hundred times dearer than the work they do. So the hauling machines an hour
  takes grow by the hands they free, `1 + Σ θ × share / share of haul`, the cost a hand freed is the schedule's,
  and the town's target does not move.
- **No late rung.** "The late machines" reads a quality for the face's three only, which are the ladder already;
  the plough, the remotely operated face, automatic winding, MINOS and the retreat face have years at most, and a
  rung needs a measure. Nothing is added to the ladders, here or in matter.

**Played**, the gate's eight areas, both starts, to 2050, off and on and with judging's `theta` halved, under the
game's rules and the experimental ones (none of 192 runs failed). Coal a colliery hand in 1983 over 1950: 0.86
off and 0.92 on (settled), 0.73 and 0.78 (landfall), under the game's rules; 0.84 and 0.82, 0.71 and 0.73 under
the experimental ones; Britain's 1.69 to 2.04. The tasks rule's own part, the hands an hour of a colliery's work,
falls to 0.77 and 0.73 of 1950's with it on under the game's rules (0.85 and 0.84 off), near the hand check's 0.70;
under the experimental rules, whose colliery line has less to free, 0.86 and 0.82 (0.89 and 0.86 off).

**How much the island's closures carry: none.** Britain's pits went from about 900 to 170 between 1950 and
1983-84 and the survivors grew. The island's collieries working stand at 0.88 to 1.02 of 1950's in 1983 in every
arm, and each raises a little less coal than in 1950, not more; the hands on each stay as many or rise. What
`theta`, read as an upper bound, holds of the closures has no counterpart on the island, and what keeps coal a hand
down is what "Coal a colliery hand, traced" named: the deposit's wear and the crowding of leases of fixed reach,
with coal's demand falling after 1950. Form A does what it is for, on the hands an hour; the pit's history after
1950 waits on form C and on leases that grow with their haulage.

## Works cited, and not opened

Nothing on the page rests on these alone; what is taken from a search engine's text of them is marked
*unchecked* where it stands.

- *Coal Mining: Report of the Technical Advisory Committee* (the Reid Report), Cmd. 6610, Ministry of Fuel
  and Power, 1945: no open text was found.
- The Energy Information Administration's *Annual Coal Report*, Table ES2, and the National Mining
  Association's table of the bituminous industry from 1900 to 1971: both would not open as text here; their
  values are matter's, read on 11 December.
- DESNZ's historical coal data (`uk-coal-1853`): a spreadsheet, not downloaded.
- The Bureau of Mines' *Minerals Yearbook*, coal chapters (the University of Wisconsin's collections):
  seen only in a search engine's text.
- Zeisel, *Technology, Productivity and Labor in the Bituminous Coal Industry, 1950–79* (BLS Bulletin
  2072): not reached.
- Hughes, *A Text-book of Coal-mining* (1892), and Galloway's *Annals of Coal Mining*, second series
  (1904): not reached in the sitting.
- Thompson (1979), on MINOS, and the National Institute for Occupational Safety and Health's report of 1986
  on MINOS at Barnes and Tucker's No. 20 mine: both refused the reader.
- The British Living Standards project's table of the growth of real earnings, 1873–2001 (University of
  Sussex): read only in a search engine's text.
- Newsreels of 1948 and 1956 on diesel locomotives and skip winding (Learning on Screen): no longer
  online; read only in a search engine's text.
- Historic England's page on Murton Colliery's tower winder of 1923: refused the reader.
- The debate on the Coal Industry Bill, 9 April 1970, and HC Deb 30 July 1952 and 5 February 1951: read only
  in a search engine's text here (ladders.md read the first in full).
- The 1911 census of England and Wales, occupation tables (A Vision of Britain): seen only in a search
  engine's text.
- Supple (1987) and Ashworth (1986), the histories of the British coal industry: never opened, as before; Church
  (1986), its third volume, too. Ashworth's volume is on the Internet Archive for borrowing only.
- For "The pit after 1950, read": the Ministry of Fuel and Power's and the Ministry of Power's *Statistical Digest*
  (table 16 of 1963 holds the output a man-shift from 1947, by HC Deb 20 May 1965) and the Board's annual reports,
  which would give the face workers, the craftsmen and the officials year by year: not reached. Tomaney (1991), a
  Newcastle doctoral thesis on technical change in British Coal, with the share of the North East's output from
  retreat faces from 1981–82: a PDF, not opened. The Bureau of Mines' *Minerals Yearbook* coal chapters: the
  library's pages would not show their text. The National Mining Association's table of underground coal by mining
  method: a PDF, which the reading tool saved by itself when asked for the page; not opened. The Energy Information
  Administration's paper on technological change in coal, whose table of longwall mines' share is cited above from
  a search engine's text. Bhatt (1994), the Bureau of Mines' circular on longwall and room-and-pillar productivity:
  its abstract only, which says the figures by method were not then published.

## Sources read on 15 December 2026

- Hansard, at https://api.parliament.uk/historic-hansard/ : HC Deb 5 December 1912, c2488 (internal
  combustion engines in coal mines); HC Deb 5 March 1919, c381; HC Deb 3 March 1925, c243; HC Deb 7 August
  1925, cc1738–9W; HC Deb 16 November 1927, c1064W; HC Deb 22 March 1927, c188 (winding engines); HC Deb 21
  April 1931, c769; HC Deb 30 May 1935, c1302 (ponies); HC Deb 24 July 1936, c966W; HC Deb 11 May 1939,
  cc712–3W; HC Deb 20 February 1940, cc1159–60; HC Deb 9 December 1941, c1377; HC Deb 3 December 1942,
  c1321W; HC Deb 16 April 1946, cc393–4W; HC Deb 5 March 1951, c14W; HC Deb 15 November 1951, c72W; HC Deb
  17 November 1952, c108W (roadway conveyors); HC Deb 2 March 1953, cc10–11W; HC Deb 7 July 1958, cc3–4; HC
  Deb 15 February 1960, c75W; HC Deb 23 July 1962, c101W; HC Deb 28 November 1963, cc95–6W; HC Deb 16 July
  1964, cc1410–2; HC Deb 21 December 1964, cc199–200W; HC Deb 20 May 1965, cc291–2W; HC Deb 21 June 1966,
  cc29–30W; HC Deb 5 December 1967, cc256–8W; HC Deb 5 March 1973, cc1–2W; HC Deb 6 April 1976, c109W; HC
  Deb 22 February 1977, c567W; HC Deb 5 February 1979, cc35–6W; HC Deb 20 December 1979, cc293–4W; HC Deb 4
  July 1983, c19W; HC Deb 15 July 1985, c29W; HC Deb 17 March 1986, c29W; HL Deb 24 February 1988,
  c1283WA; HL Deb 18 November 1991, cc56–8WA.
- Galloway, R. L. (1882). *A History of Coal Mining in Great Britain*. London: Macmillan. The plain text of
  the University of California's copy in the HathiTrust collection, at https://distantreader.org
- Bureau of Labor Statistics (1961). *Technological Change and Productivity in the Bituminous Coal Industry,
  1920–60*. Bulletin 1305. The full text on FRASER, https://fraser.stlouisfed.org
- Bureau of Labor Statistics. Current Employment Statistics, series CEU0000000001, CEU1000000001,
  CEU1021000001, CEU1021100001 and CEU1021210001, at https://data.bls.gov/timeseries/
- legislation.gov.uk. Mines and Quarries Act 1954, as enacted, ss. 12, 42 and 43.
- National Coal Mining Museum for England. On Richard Sutcliffe's belt conveyor. https://www.ncm.org.uk/?p=4588
- Ruston and Hornsby's locomotives below ground, a history kept by a preservation society.
  https://ruston.avlr.org.uk/underground.htm
- Time (8 November 1948). "Mining: coal mole." https://time.com/archive/6790856/mining-coal-mole/
- Wikipedia: "Anderton Shearer Loader" (last edited 11 March 2026), "Meco-Moore Cutter Loader" (last edited
  12 November 2026), "List of Hunslet narrow-gauge locomotive designs" (last edited 14 October 2025),
  "Winding engine" (last edited 19 October 2026; it gave no year used here). https://en.wikipedia.org
- For "The pit after 1950, read", Hansard again: HC Deb 1 February 1960, cc623–4; HC Deb 8 February 1960, cc9–10;
  HC Deb 25 October 1966, c148W; HC Deb 5 December 1967, cc256–8W (in full); HC Deb 9 April 1970, cc762–800 (the
  Coal Industry Bill, its first part); HC Deb 24 January 1972, cc325–6W; HC Deb 25 October 1973, cc707–8W; HC Deb 2
  April 1974, c329W; HC Deb 26 February 1975, c179W; HC Deb 22 March 1976, c6W; HC Deb 6 April 1976, cc108–9W (in
  full); HC Deb 20 March 1978, cc419–20W; HC Deb 20 December 1979, cc293–4W; HC Deb 29 October 1981, c400W.
- Bureau of Labor Statistics (1974). *Wage Chronology: Bituminous Coal Mine Operators and United Mine Workers of
  America, October 1933–November 1974*. Bulletin 1799. The full text on FRASER, https://fraser.stlouisfed.org
- Ellerman, A. D., Stoker, T. M. and Berndt, E. R. (1998). On coal productivity by kind of mine, 1972–95. *E-Lab*,
  MIT Energy Laboratory, July–September 1998. https://web.mit.edu/energylab/
- Wikipedia: "Anderton Shearer Loader" read again; "Longwall mining" (last edited 10 December 2026; no year used).
