# The ladders: each machine's generations, with their sources

Written on 10 December 2026, for stage 3 of step 4 of the order of work toward a stable core
(knowledge and the clock; `docs/BACKLOG.md`). Nothing is built from it yet. It is the content
stage 3 reads, written before any code and before any island is played with it, so that no
number on it can have been chosen to make the game's results come out.

**Checked against sources on 10 December 2026.** The same day it was written, the page was checked
by readers who opened its sources on the web, one reader to each section. Of 160 statements of a
year, a figure, a ceiling or a source, **58 were confirmed, 66 corrected** (in 4 of them the work
cited does not say what the page had it say) **and 36 are still unchecked**: the work was behind a
paywall or a library's loan, or no source was found. This version carries the corrections, cites
the source read for every statement confirmed, and marks what is still unchecked as *unchecked*
beside its grade in the last column. Where the unchecked statement is the ceiling, its grade is
lowered to *weak*; where it is a year or a side remark and the ceiling rests on a source read, the
grade is the ceiling's and stands.

**What the check changed most.** Three ceilings moved by half or more: office computing's rung 3
(100 to 50) and rung 4 (300 to 70), read now from the national accounts' price indexes rather
than from a rate carried past its data; and the models' rung 2 (300 to 650), read from the work it
was cited to, whose slow rate belongs to an old level of performance, not to a slowing of the fall.
Three years moved by more than ten: the steam winding engine to 1763 (from 1784), the power loader
to 1934 (from 1952, the Meco-Moore cutter-loader before the shearer) and the heavy articulated
lorry to 1964, the year Britain made it lawful (from 1950). The cutter's ceilings now read every
rung on one base, June 1914, and before the great closures of the pits: its last rung falls from
3.0 to 2.4. The steel answer stands: the game makes about fifty times Britain's steel a head before
the converter.

**Read again on 14 December 2026, for stage 3, before any of its code.** Five things were done, each
in its place below. (1) Of the 36 statements left *unchecked*, 7 were read in a source on the web, and
4 of those moved a year or a number: the face conveyor's year to 1905 and powered supports' to 1958,
the pipeline milker back to 1941, and the eight-wheeler's load to 15.0 tonnes (its ceiling stays 8.0);
the thyristor drive's 1965 and the lorry's loads of 6 and 29 tonnes held. No ceiling moved on reading.
The other 29 are still *unchecked*, listed under "What stage 3 still has to do": most rest on books in
a library, and several sources on the web refused to be read by machine. (2) Every table has a column
`needs`: the ideas, or rungs of other ladders, that each rung was built from, with its source. Of the
31 new rungs, 26 have a parent outside their own ladder or a rung of their own ladder named by a source,
and 5 were built from nothing on this page. (3) The lorry: the game's ways already make a motor's
square cheaper on a trunk road than on a turnpike, so the road's share is in the game, and stage 3
reads the vehicle's share of the speed only; its ladder now ends at 19, not 46. (4) The models: a fall
in a model's price at a fixed score is quality, and hardware's fall is divided out, since office
computing's ceilings already carry the price of computing; the ladder now ends at 30, not 650.
(5) The quality path each use would take was drawn from sixteen runs before any switch is on, with
its cliffs named ("The quality path, drawn before any switch", below). Two ceilings moved for
consistency of their own arithmetic, not on reading: the lorry's rung 6 (46 to 68, the whole of the
speed, since the container's saving does not end in 1983) and its vehicle's share (19).

**Built on 14 December 2026, asleep:** stage 3 reads these ladders behind `tasks.rungs` (docs/rules/tasks.md, "Rungs"): every table's rungs are in `data/tasks.toml`, the 29 new ideas in `data/content.toml` with their parents and years, and a rung the page names no parent for waits on its own machine's idea.

Today each machine for tasks (a *use*, `data/tasks.toml`) gets better by a fixed share a year
(`pace`) from the year it is found, up to a ceiling of its own (`cap`). Stage 3 replaces both with
a ladder of generations. A *rung* is one generation of a use. It lifts that use's ceiling, and a
town's quality moves from one rung's ceiling to the next as the town comes to know the rung:

```
quality(t, u) = 1 + Σ over u's rungs r: (ceiling_r − ceiling_(r−1)) × know(t, r),   ceiling_0 = 1
```

`know(t, r)` is the town's know of the rung's idea, which grows by the take-up every idea has
today. Each use's last rung takes the place of its cap.

This page gives:

1. every use's rungs in order, each with its name, the year it was first used anywhere, the idea
   that carries it, its ceiling and its sources (42 rungs in all);
2. the ladders against today's game, every quarter century from 1925 (no use is found before 1901);
3. the steel question that stage 2 waits on: how much steel a head Britain made before Bessemer's
   converter, in the game's own unit, against the game's.

## What a ceiling is, and how each was read

**A ceiling is what one unit of the use does at its tasks, at the generation's best, over what the
unit the content sized does.** The content sizes each use as a bundle bought for its tasks: plant,
goods to run it and minders' time, priced so that a unit stands for a set share of a hand when
found (`data/tasks.toml`, beside each `[[use]]`). That unit is quality 1. A unit of quality q does
the work of q such units for the same plant, run and minders. So a ceiling is read as the fall in
the cost of the task done by the machine, at fixed prices of its inputs, from the machine the
content sized to the generation's best. "At its best" means just before the next generation comes,
or, for a use's last rung, at the latest year measured. The rise from 1 to the first rung's ceiling
is the first generation's own improvement over its life, which history always shows (pneumatic
tyres on a petrol lorry, a disk drive on a mainframe).

Where a measure of cost per unit of work was not to be had, the page uses the nearest measured
productivity it could find (tonne-km a vehicle-hour, output per man-shift, labour-hours an acre,
quality-adjusted prices) and says which. Where it found none, it says so, and the number is a
reasoned one, marked *weak*.

**Rules kept while reading:**

- A rung is one use's generation. A machine with other plant is another use, as the four tending
  machines are today. So the line, the transfer line, the robot and the line that runs itself stay
  four uses with ladders of their own, and so do the office machines and office computing.
- A generation that was already common when the content sized its use is inside the use's quality 1.
  One first used earlier but still rare then is a rung of its own, with its own year (the face
  conveyor carried little British coal before the late 1920s; few offices had punched cards in 1901).
  So the punched card is the office machines' rung, not office computing's: office computing is
  sized on the stored-program computer of 1960, when cards were everywhere and were its input.
- The year is the year a generation was **first used** in trade anywhere, not patented or shown.
  The idea column gives the year history's table of ideas abroad (`data/abroad_history.toml`, read
  under `tree.causes`) has for the idea; where it differs from the rung's own year, as for the tractor
  and the office machines, both are given. One rung bends this rule on purpose and says why (the
  combine's rung 2).
- The ladder stops where history stops. Rungs first used after about 2025 are a scenario for the
  run to 2050 and are not written here.
- **How sure**, in the last column of each table: *good* where the ceiling is read from a measured
  series of productivity; *fair* where it is read from a measure one step from the task (a price
  index, a lawful load and speed, a series that also counts other machines or the closing of the
  worst works); *weak* where no series was found and the number is reasoned. *Unchecked* beside a
  grade names what was not found in a source read on 10 or 14 December. Works cited but not opened are
  listed apart at the end, and the builder of stage 3 reads each before entering what rests on it.

**Ideas.** Each rung is an idea with a year abroad, as the verdict of step 4 has it.
Where an idea of the tree fits it is named in `code`. Most later generations have no idea in the
content yet, and are marked *new*: stage 3 adds them to the tree as ideas, each with its parents
(`needs`) from history. Since 11 December every use has an idea of its own name in the content
(`data/content.toml`, the lorry's is `motor_vehicle` and the robot's `industrial_robot`), with history's
year in `data/abroad_history.toml`; each use's first rung now rides on it, so office computing's and the
models' first rungs, *new* on 10 December, are ideas of the content too, and 29 rungs are left to add.

**Parents** (`needs`, added 14 December). Each rung names the ideas of the content, or the rungs of
other ladders on this page ("lorry 3" is the lorry's rung 3), that it was built from, and the source
that says so. A rung's own ladder's earlier rung is named only where history says the generation was
built on it, not as a matter of course: the formula needs no order within a ladder (the lorry's rows
are not in the order of their years). No parent is added to delay a rung. "None on the page" means the
generation was built from something the content has no idea for (the thyristor, the pneumatic tyre),
and stage 3 should not invent one. A first rung rides on the use's own idea, whose finding the content
already sets; its parents are written where `data/tasks.toml` gives one (`needs`) and are otherwise
the tree's business, not this page's.

## The ladders

### The hoist (hauls in the works and the pits; a stand-in, played only without the content after 1900)

The content says plainly that the hoist is a stand-in: found from 1901 by design for history's
1850, and replaced by the electric drive and the cutter wherever the content after 1900 is laid,
which is always under the game's rules. It is sized on a steam hoist at the prices of 1900.

| rung | name | first used | idea | needs | ceiling | year from | ceiling from | how sure |
|---|---|---|---|---|---|---|---|---|
| 1 | the steam winding engine and crane | 1763 | `hoist` (history's table: 1763) | the use's own idea; none written | 1.0 | Kanefsky's Early Engine Database, record 408: Oxley's rotary Newcomen engine winding coal at Hartley Colliery, Northumberland, in 1763; Galloway (1882, pp. 112–115). Boulton and Watt's first rotative winder was at a Cornish copper mine in 1784 (record 1009), a pirated one wound at Bradley Colliery in 1783 (record 971), and the first genuine one at a colliery came in 1787 (record 1188) | no measure of the cost of winding a ton by steam after 1900 was found, so 1.0 is reasoned. Steam winders were still built after 1900 and old ones rebuilt with higher pressure and superheat (Astley Green, 3,300 hp, 1912; Elliot, 1904; Wheatley Hill, 1929), and in Crafts's (2003, table 4) Lancashire mill the yearly cost of a steam horsepower halved from 1870 to 1910; how much of that reached winding is not measured | weak; *unchecked*: Kanefsky and Robey (1980) |

One rung, with no lift, and its number is reasoned. Coal a horsepower-hour fell from about 30 lb in
Newcomen's engines to 12.5 in Watt's, about 5 at high pressure in the mid-nineteenth century and
about 2 only in the early twentieth (Crafts 2003, p. 5, after Kanefsky 1979 and Winterbottom
1907), so part of the fall came after 1900; but those are pumping and mill engines, not winders,
which stop and reverse at every wind. Today's `pace` takes the hoist from 1 to its cap of 8 over
seventy years; nothing read measures how far a steam hoist of 1900 gained after 1900, whether near
eightfold or near nothing. In the pits the content gives winding to the cutter, which takes the
hoist's place there (`data/tasks.toml`); in the works the electric drive does. Kanefsky and Robey
(1980) and von Tunzelmann (1978), cited here before, were not opened; the second stops at 1860, so
it could not speak to 1900 in any case.

### The electric drive (hauls in the works)

Sized in 1894 to 1901 on motors turning the line shafts, and on the cranes (`data/tasks.toml`).
That is Devine's (1983, pp. 353–357) first form, electric line-shaft drive, in which a motor took
the engine's place and all the shafting stayed; electricity first drove factory machinery in 1883.
Its tasks are the works' hauling: turning shafts, lifting, carrying within the works. Electricity
is about three tenths of a unit's cost (1.01 a month at a price of 2.59, of 8.75; `data/tasks.toml`),
so a saving of energy moves the cost a task by three tenths of itself.

| rung | name | first used | idea | needs | ceiling | year from | ceiling from | how sure |
|---|---|---|---|---|---|---|---|---|
| 1 | group drive: a motor to each group's short shaft | 1891 | `electric_drive` (history's table: 1891) | the use's own idea; none written | 1.1 | Devine (1983, p. 357 and fig. 3): General Electric's works at Schenectady, probably the first large group drive, reported early in 1892 | Devine (1983, pp. 359–360): group drive used a fifth to a quarter less coal than steam's direct drive, most of it by letting idle groups stop; on electricity's three tenths of a unit's cost that is a fall of 6 to 8 per cent in the cost of a task | weak |
| 2 | unit drive: a motor to each machine | 1891 | *new* | `electrical_works`: the same motors made small enough for one machine each (Devine 1983, pp. 361–362) | 1.2 | Devine (1983, pp. 361–362 and fig. 3): the largest machines had motors of their own from the early 1890s, and a few works ran every machine so before 1900; the common form only in the late 1910s and 1920s (p. 372) | Devine (1983, pp. 360–364): shafting took a third to three quarters of an engine's power under steam's direct drive, much of which group drive had already removed; unit drive needed five to seven times the motor capacity of group drive and saved only a little in cost against it, small beside the fifth to three tenths more output from the same floor, machines and men that it allowed (Crocker 1901, in Devine), which belongs to the works' layout | weak |
| 3 | the fork-lift truck and the pallet | 1920 | *new* | `motor_vehicle`: Clark's Tructractor of 1917 was a petrol truck (Clark's history); Yale's of 1920 ran on batteries, an electric motor the content's `electrical_works` already makes | 3.0 | Hyster-Yale's history: Yale and Towne's lift truck with tilting forks, 1920; Clark's history: the Tructractor of 1917 and a fork truck in 1924 (both the makers' own claims). The pallet as a system came in the late 1930s and the war (Pallet Enterprise 2002) | Bogardus and Burt (1959, table 2), a time study of assembling a ton of produce in a warehouse: with a fork truck and pallets 0.15 man-hours and $0.36 a ton, observed, against 0.58 and $0.88 with a two-wheeled hand truck, 2.4 times; 3.5 times on larger pallets, worked out. Read against the hand truck, as the works of 1900 carried, on the drive's 1.2: 2.9. Against skids on an electric platform truck, an older way of moving unit loads, the gain is only 1.05 to 1.5 | fair; *unchecked*: Levinson (2006) on the spread in the war |
| 4 | the solid-state variable-speed drive | 1965 | *new* | none on the page: built on the thyristor (IEEE Milestone), for which the content has no idea | 3.2 | the thyristor, brought out by General Electric in 1957 (IEEE Milestone); in mill drives "around 1965 ... the era of the thyristor, for reduced power ratings (~100 kW), began" (Techniques de l'Ingénieur, "Control and regulation of rolling mills", D5345, read 14 December in the search engine's text of its open page) | the measured saving of a drive matched to its load, 30 to 50 per cent of the electricity (DOE, Hydraulic Institute and Europump 2004), is for pumps and fans, whose power falls with the cube of their speed; lifting and carrying save less. Even a fifth to a half of electricity's three tenths is a fall of 6 to 15 per cent, 3.2 to 3.5 on the fork-lift's 3.0; the low end is taken | weak |

The electric overhead crane, which rung 2 held before, is inside quality 1: the content puts cranes
in the unit it sized, and Shaw's three-motor cranes were sold from 1888, thirty of them by the end
of 1889 (Hoist magazine 2003). Unit drive's clear headroom spread them through a plant (Devine 1983,
p. 365), a gain the layout of the works shares with this use.

### The tractor (hauls on the farms, the pastures and the woods)

Sized on a petrol or paraffin tractor of about 1915: ploughing, carting the crop, dragging timber.
The measure is field work a driver-hour for the same plant: the width of the implement times the
speed it is drawn at, read against the labour-hours an acre of wheat took, which counts the combine
too and so is an upper bound for the tractor's part. Williams (1987), cited here before for most of
this ladder, exists as cited but was not opened; what the page took from it alone is *unchecked*.

| rung | name | first used | idea | needs | ceiling | year from | ceiling from | how sure |
|---|---|---|---|---|---|---|---|---|
| 1 | the petrol or paraffin tractor | 1892 | `tractor` (history's table: 1889, Charter's petrol engines driving threshers) | the use's own idea; none written | 1.3 | Froelich's petrol tractor threshed for hire for a season in 1892 (Wikipedia, "John Froelich"); Hornsby sold an oil tractor in Britain in 1897; Hart-Parr sold the first of a series in 1902 (White 2008; ASME landmark 190); the Fordson, the first made in mass, from 1917 (Olmstead and Rhode 2001, p. 668) | Olmstead and Rhode (2001, pp. 668–669 and 683): tractors gained in performance as their real price fell through the 1910s and early 1920s (the Fordson cut from $625 to $395 in 1922; the general-purpose Farmall of 1924), but no one has measured the gain in work. The nearest measure is White's quality-adjusted price of tractors, which fell steeply to the mid-1920s and little after (in Manuelli and Seshadri 2014) | weak |
| 2 | pneumatic tyres and the power take-off | 1932 | *new* | lorry 2: the pneumatic tyre came to the tractor from road vehicles fifteen years after the lorry's (Olmstead and Rhode 2001, p. 669; Tyre Press 2007) | 1.8 | Olmstead and Rhode (2001, p. 669): Allis-Chalmers put rubber tyres on new tractors from 1932, and 95 per cent of new American tractors were on rubber six years later; White (2008). The power take-off came about a decade earlier (International Harvester, after 1922), so 1932 is the tyres' year | Williams's quarter more work for the fuel is *unchecked*. The sources read give more: drawbar efficiency up by as much as half in some work (Olmstead and Rhode 2001, p. 669), and 8.18 horsepower-hours a gallon on rubber against 5.62 on steel, 46 per cent more, in Nebraska Test 223 of 1934 (Farm Collector). So 1.8 stands, if anything low | weak; *unchecked*: Williams's quarter |
| 3 | the three-point hitch and hydraulics | 1936 | *new* | tractor 1 only: a linkage and pump on the tractor (Wikipedia, "Ferguson-Brown Company"); the content has no idea of hydraulics | 2.5 | the Ferguson-Brown Model A, built from 1936 to 1939, the first tractor made with Ferguson's hydraulic three-point linkage (Wikipedia, "Ferguson-Brown Company"); the Ford 9N of 1939 | Williams's third less plant a unit of work is *unchecked*; Olmstead and Rhode (2001, p. 669) give only engineers' judgement that the hitch transformed towing. The one measured ruler found covers rungs 1 to 3 together: Manuelli and Seshadri's (2014) index of tractor quality more than doubles from 1920 to 1955 at a roughly flat real price, which 2.5 does not contradict | weak; *unchecked*: Williams's third |
| 4 | the large diesel and four-wheel-drive tractor | 1955 | *new* | lorry 3: the diesel engine, on lorries from 1924, on wheeled tractors from the mid-1930s (White 2008) | 4.5 | Wagner of Portland, Oregon, sold articulated four-wheel-drive farm tractors from 1955 (Tractordata), in the field from 1954 by secondary accounts; Steiger's first, of the winter of 1957 to 1958, was built for the brothers' own farm (Wikipedia, "Steiger Tractor"). Diesel wheeled tractors date from the mid-1930s (White 2008) | the Department of Agriculture's hours an acre of wheat, the series behind *Historical Statistics* table Da1143–1171: 8.8 in 1935–39 and 2.9 in 1960–63, a fall of two thirds (Statistical Bulletin 346, 1964, table 2), tractor, combine and weed-killers together. The fall of three quarters to the late 1970s is *unchecked*, and after 1964 those hours are requirements adjusted by judgement, not measured (Short 1986). The tractor's part, a little under half the fall, is reasoned | weak; *unchecked*: the late 1970s |
| 5 | steering by satellite | 1999 | *new* | office computing 2: a computer on the tractor steering it (NASA Spinoff 2006); the satellites themselves have no idea in the content | 4.6 | AutoFarm's RTK AutoSteer, sold to farmers from 1999 (NASA Spinoff 2006); John Deere's AutoTrac from 2002 (IEEE Spectrum); the satellite system declared whole on 27 April 1995 (GPS World) | the tenth less overlap and idle running given here before has no source read. A measured trial on 15 farms found hand-steered mowers overlapped about 5 per cent of their width, and automatic steering halved that (Digman and Shinners 2011): 2.5 per cent more width worked on 4.5 | weak; *unchecked*: any gain beyond the overlap |

### The cutter (hauls at the quarries, the clay pits and the mines)

*Read again on 15 December 2026, on the face's own output a man-shift on a base of 1938 (1.0, 1.08, 1.52,
2.88), since the whole pit's series below is a ruler: [pit-machines.md](https://github.com/wilsoniumite/isostate/blob/v0.6.0/docs/designs/pit-machines.md), "The face's ladder
read again". The table below is the first reading, kept as it was read; `data/tasks.toml` carries the second.*

Sized on the electric coal-cutter and conveyor of about 1920. The measure is British coal's output
per man-shift, overall, from the Hansard answers. It counts every hour in a colliery, and it rises
when the least productive pits close: collieries fell from 438 to 299 between 1967 and 1970 and
from 170 to 110 between 1984 and 1987 (HL Deb 24 February 1988), and closures ran at 25 to 54 a
year through the 1950s and 1960s (HC Deb 9 April 1970). So it is no understatement of the
machines' own gain, and after 1984 it is mostly the closures: output per man-shift rose 21 per
cent in 1986–87 alone, as 23 pits closed (HC Deb 7 November 1988). That the seams worked got
thinner and deeper is *unchecked*.

**Quality 1 is June 1914**: 20.32 cwt a man-shift, 1.03 tonnes, the only figure before the war;
there is none for the whole of 1913 (HC Deb 9 December 1935). The machines of the late 1920s are
near it, 20.6 to 21.7 cwt in 1927–29. The low years between (14.54 cwt in 1920, 17.6 to 18.0 in
1922–25) are not taken as the base, since the same machines were back at the 1914 level by 1927.
Every rung is read against this one base, at its best just before the next rung carried much coal.

| rung | name | first used | idea | needs | ceiling | year from | ceiling from | how sure |
|---|---|---|---|---|---|---|---|---|
| 1 | the electric coal-cutter | 1887 | `cutter` (history's table: 1887) | the use's own idea; none written | 1.0 | Atkinson and Atkinson (1891): the first machine to cut coal by electricity, a bar cutter, built and tried at T. and R. W. Bowers' collieries in Yorkshire in 1887; chain machines came later in the 1890s, in a year not found. 8.5 per cent of Britain's coal was cut by machine in 1913, 27.9 in 1929 and 59 in 1938 (HC Deb 31 March 1930; HC Deb 11 May 1939) | output per man-shift 20.32 cwt in June 1914 and 20.6 to 21.7 cwt in 1927–29 (HC Deb 9 December 1935): hardly moved | good |
| 2 | the face conveyor | 1905 | *new* | none on the page: a chain or a belt in a trough, driven by an engine (National Coal Mining Museum, "Sutcliffe") | 1.2 | Sutcliffe's belt conveyor, tried and installed at Glasshoughton Colliery, West Yorkshire, in 1905 (National Coal Mining Museum, "Sutcliffe"). The page's 1902 was Blackett's patent of a chain in a fixed trough, by a Colliery Guardian article of 1915 read only in the search engine's text: a patent, not a first use, so the year moved on 14 December. Under a tenth of British coal was conveyed by machine in 1913 (HC Deb 2 March 1953), 17 per cent in 1930, 43 in 1935 and 61 in 1940, so about half in 1938 (HC Deb 5 February 1951) | 1.256 tonnes a man-shift early in 1955, before the power loader carried much coal (HC Deb 25 February 1957): 1.22 times June 1914. In 1938 it was 23.0 cwt, 1.168 tonnes, 1.13 times (HC Deb 20 May 1965) | good |
| 3 | the power loader | 1934 | *new* | cutter 1 and cutter 2: a cutter that loaded what it cut onto the face conveyor (Wikipedia, "Meco-Moore Cutter Loader") | 1.4 | the Meco-Moore cutter-loader, first used in Lancashire in 1934 (Wikipedia, "Meco-Moore Cutter Loader"); the Anderton shearer-loader, put together in 1952 and first at work in 1954 at Ravenhead Colliery, St Helens (National Coal Mining Museum; Wikipedia, "Anderton Shearer Loader"), which cut half of Britain's coal by 1966. Only 1⅓ per cent of output was loaded by machine in 1945 and 9½ per cent in 1955 (HC Deb 6 February 1956) | 28.03 cwt, 1.42 tonnes, in 1960, before powered supports spread (HC Deb 4 July 1967): 1.38 times June 1914. It understates the shearer, since only 69 million tonnes was power-loaded in 1959 (HC Deb 15 February 1960); this series cannot part rungs 3 and 4 | fair |
| 4 | powered roof supports and the heavy-duty retreat face | 1958 | *new* | cutter 3: supports that advanced with the power loader's face (HC Deb 7 July 1958, which calls them the mechanising of setting and advancing supports at the face) | 2.4 | Dowty's Roof-master powered supports were at work by July 1958, "recently introduced" and too new to judge for safety (HC Deb 7 July 1958, read 14 December; the year moved from 1960); a Gullick powered advancing support of about 1960 (Science Museum Group, Y2002.19.25); powered supports on 44 per cent of faces at the end of 1967 and about 80 per cent two years later (HC Deb 9 April 1970). A first installation at Ormonde in 1954 is told in the trade press (Mining Monthly), not opened. Retreat faces from the 1970s, from Ashworth (1986), are *unchecked* | 2.43 tonnes a man-shift in 1983–84 (HL Deb 24 February 1988): 2.36 times June 1914, read before the great closures. It rose to 3.29 in 1986–87, 3.62 in 1987–88 and 6.01 in 1992 (HC Deb 7 November 1988; HC Deb 11 March 1993) as the pits fell from 170 to 110 and on; that rise is mostly the closures, so here the page leaves its rule of reading a last rung at the latest year | fair; *unchecked*: retreat faces |

The coal industry's histories cited here before, Supple (1987) and Ashworth (1986), exist as cited
but were not opened; every figure taken from them that was checked holds against Hansard, which is
cited instead. The quarries and clay pits share the use. Their excavators and dumpers may well have
gained more than the coal face. No series was found, so the pit's ladder stands for them.

### The combine (tends on the farms and the pastures)

Sized on a tractor-drawn combine and the milking machine of about 1935: reaping, threshing, milking.
The measure is labour-hours an acre at harvest, from the Department of Agriculture's series in
*Historical Statistics of the United States* (the 1975 edition's series K 445–452, read; the
Millennial edition's table Da1143–1171 carries it on to 1986, and its values were not reached). The
harvest column is the nearer measure; total hours an acre also count the tractor and the work before
harvest. Both count combines taking the place of binders and threshing rings, so both are an upper
bound for the combine's own generations.

| rung | name | first used | idea | needs | ceiling | year from | ceiling from | how sure |
|---|---|---|---|---|---|---|---|---|
| 1 | the drawn combine and the bucket milker | 1835 | `combine` (history's table: 1835) | the use's own idea; none written | 1.2 | the combine's year: Moore and Hascall's, built in Michigan in 1835 and cutting some 50 acres by 1839 (Wikipedia, "Combine harvester"; The Henry Ford dates its first demonstration to 1834); drawn by tractors from the 1920s. The milker is later: DeLaval sold the first practical one from 1918 (Wikipedia, "DeLaval") | harvest hours an acre of wheat 4.5 in 1935–39 and 3.7 in 1940–44, total hours 8.8 and 7.5 (*Historical Statistics* 1975, K 445–447): 1.17 to 1.22. Quick and Buchele's (1978) two men against a threshing ring's dozen is *unchecked*, and set the combine against the method before it, not against the combine the use is sized on | weak; *unchecked*: Quick and Buchele |
| 2 | the self-propelled combine | 1938 | *new* | tractor 1: an engine of its own on the combine's wheels (The Henry Ford, the Massey-Harris No. 20) | 2.2 | Massey-Harris's No. 20 of 1938, the first self-propelled combine to sell well (The Henry Ford), run by one man with a second hauling grain (Living History Farm). Holt built self-propelled harvesters from 1911, some 300 by 1921, each needing a crew of six (Farm Collector), and Sunshine and Gleaner from 1923 (Wikipedia): bigger machines for a crew, not this generation, so here the rule's year bends on purpose | harvest hours an acre of wheat from 4.5 in 1935–39 to 2.0 in 1950–54, before the corn head (*Historical Statistics* 1975, K 447): 2.25. Total hours fell from 8.8 to 4.6, and 3.8 in 1955–59 | fair; *unchecked*: Olmstead and Rhode (2008) |
| 3 | the corn head and the pipeline milker | 1954 | *new* | combine 2: the corn head is a header for the self-propelled combine (Living History Farm) | 4.1 | John Deere sold the first corn head for a combine in 1954 (Living History Farm; Farm Collector gives 1955). The pipeline milker is older: Westfalia's maker dates its first pipe milking system, milk carried in a closed pipe to a tank, to 1941 (GEA, "GEA Westfalia 100 year anniversary", its own claim, read 14 December), so it does not set the rung's year | harvest hours an acre from 1935–39 to 1965–69: wheat 4.5 to 1.1, maize 10.2 to 2.5, both about 4.1 times (*Historical Statistics* 1975, K 445–452). Total hours fell 3.0 times for wheat (8.8 to 2.9) and 4.8 times for maize (28.1 to 5.8) | fair |
| 4 | the rotary combine | 1975 | *new* | combine 2 only: a new threshing drum in the self-propelled combine (CNH) | 5.0 | Sperry-New Holland's twin-rotor TR70, brought out in 1975 (CNH; Wikipedia, "Combine harvester"); International Harvester's Axial-Flow followed in 1977 | to 1970 wheat's hours an acre were flat (2.9 total, 1.1 at harvest; *Historical Statistics* 1975), so the rise from 4.1 to 5.0 rests on years after 1970, whose values were not reached; that a combine of the 1980s threshed several times the grain an hour of one of 1955 at about three times the cost is *unchecked* | weak; *unchecked* |

Olmstead and Rhode (2008), cited here before for rung 2's crew, is a book on biological innovation
before 1940 and an unlikely source for it. The robot reaches the milking and the field's tending
under `tasks.tending_wide`, with its own ladder; the combine's does not count the milking robot.

### Office machines (the easiest quarter of clerking in the works)

Sized on the typewriter, the adding machine and the telephone exchange of 1901. Only the easy
quarter of clerking is theirs (`reach = 0.25`); the measure is clerks' hours a task, for which no
series was found. The use is found from 1901 on the electrical goods an island has made
(`found_after`, `discover`), not by an idea; `offices` below is the offices' services method in
`data/content.toml`, named as the nearest idea of the tree until stage 3 gives the use one of its own.

| rung | name | first used | idea | needs | ceiling | year from | ceiling from | how sure |
|---|---|---|---|---|---|---|---|---|
| 1 | the typewriter, the adding machine and the telephone | 1874 | `office_machines` (history's table: 1870, the Hansen writing ball) | the use's own idea; none written | 1.0 | Remington put the Sholes and Glidden typewriter on sale on 1 July 1874; Felt's key-driven Comptometer was made from 1887 (Wikipedia, "Sholes and Glidden typewriter", "Comptometer"). Calculating machines were in banks and offices from the 1850s (Wikipedia, "Arithmometer") | 1.0 by construction, not read from a measure. The typewriter went on changing after 1901 (front-strike, visible writing became the rule after the Underwood of 1896; Wikipedia, "Typewriter"), a gain inside the generation that nothing read measures | weak; *unchecked* |
| 2 | punched-card accounting | 1890 | *new* | `electrical_works`: the tabulator read the holes by electrical contact and counted on electric counters (IBM, "The punched card tabulator") | 1.5 | Hollerith's machines, tried on mortality returns in 1886 and used for the American census of 1890 (IBM; Census Bureau 2016); in trade at the Prudential from 1890–91 and on the New York Central railway from 1895, under contract from 1896 (Pugh and Heide, ETHW) | no series of hours. The nearest measure is the Census Office's trial of 1888 on St Louis's returns: Hollerith's cards took 78 hours, two hand systems 156 and 189, so the cards counted 2.0 to 2.4 times as fast (Census Bureau 2016). That is counting against hand tallies, not ledger work against the office of 1901, which already had adding machines; 1.5 is reasoned below it. Cortada's (1993) room of ledger clerks is *unchecked* | weak; *unchecked*: Cortada |
| 3 | the electric typewriter and the electric office | 1925 | *new* | electric drive 2: a small motor to each machine, here a typewriter (Engler 1969) | 1.7 | Remington and Royal sold electric typewriters from 1925 (Engler 1969); the Electromatic from 1929; IBM's Model 01, the first to sell well, in 1935 (Wikipedia, "IBM Electric") | Engler (1969, ch. VI): firms found about a tenth more work from an electric typewriter, which on 1.5 is 1.65. The rest of the electric office is unmeasured | weak; *unchecked*: beyond typing |

The automatic exchange, which rung 3 held before, is left out of it: it was first used in trade at
La Porte, Indiana, in 1892 (Wikipedia, "Strowger switch"), it spread in the 1920s and 1930s (a
third of Bell's exchanges automatic in 1930; Price 2019), and the work it saved was the telephone
companies' operators', not the works' clerks' (Best 1933). John (2010), cited here before for it,
is *unchecked*. Yates (1989), cited before in rung 1, was missing from the list of sources; it is
listed now, and was not opened.

### Office computing (clerking in the works, from the easiest task)

Sized on the stored-program computer of 1960. Its measure is the price of computing equipment and
the programs it runs, with quality held fixed, from the national accounts. Jorgenson (2001, pp.
1–32) reads computers' constant-quality prices falling 17.1 per cent a year from 1959 to 1995 and
32.1 per cent from 1995 to 1999, where his data stop; software fell about 2 per cent a year and
communications equipment about 2 to 3. The Bureau of Economic Analysis's indexes as they stand today
give computers and their peripherals 16.7 per cent a year from 1960 to 1995, 16.9 from 1995 to 2005
and 3.8 from 2005 to 2018, and software 0.9, 2.2 and 1.6 (FRED, B935RG3A086NBEA and B985RG3A086NBEA).
A unit of office computing is part equipment and part everything else; the page takes the bundle
to fall by about a twelfth a year to 1995, which on these indexes means about 45 per cent
equipment, and keeps that weighting after 1995. The weighting is the page's own (*unchecked*).

Three cautions. These are prices in money: deflated by prices in general, as Nordhaus (2007) does,
every rung would be higher. Research indexes fall far faster than the national accounts' after
1995 (Byrne and Corrado 2017), and on them rungs 3 and 4 would be about four and thirty times what
the table gives. And a price of computing is not the number of clerks' tasks it takes: Nordhaus
(2007, pp. 128–159) judges that the fall in the cost of computation was probably matched by a fall
in what it was worth at the margin. Hence *weak* throughout.

| rung | name | first used | idea | needs | ceiling | year from | ceiling from | how sure |
|---|---|---|---|---|---|---|---|---|
| 1 | the computer room: batch and then on-line mainframes | 1951 | `office_computing` (history's table: 1951) | office machines 2: the punched card was its input, as the use's sizing says (above; Wikipedia, "LEO (computer)") | 6 | LEO at J. Lyons took over the bakery valuations in November 1951 (Wikipedia, "LEO (computer)", after Ferry 2003) | the bundle at a twelfth a year from 1960 to 1981, (12/11)^21 = 6.2; the indexes, computers falling 19.1 per cent a year and software flat, give about 7.4 at the page's weights | weak; *unchecked*: the weighting |
| 2 | the desk: the personal computer, the spreadsheet and the office network | 1979 | *new* | office computing 1 only: the same work moved from the computer room to the desk (Computer History Museum, "Software: putting PCs to work") | 20 | VisiCalc on the Apple II from October 1979, which firms bought the machine to run (Wikipedia, "VisiCalc"; Computer History Museum); the IBM PC in 1981; networks of PCs through offices in the 1980s (Computer History Museum, "Local Networks") | the bundle at a twelfth a year from 1960 to 1995, (12/11)^35 = 21; the indexes give about 7 per cent a year from 1981 to 1995, 2.8 times on rung 1 | weak; *unchecked*: the weighting |
| 3 | the web | 1995 | *new* | office computing 2: the web ran on the networked desk computer (Wikipedia, "History of the World Wide Web") | 50 | web sites for the public from 1993–94; the network's commercial limits ended and Amazon and eBay opened in 1995 (Wikipedia, "History of the World Wide Web") | the indexes at the page's weights: the bundle falling about 9 per cent a year from 1995 to 2005, 2.6 times on rung 2. Research prices would give about 200 | weak |
| 4 | everywhere: the phone, and computing rented by the hour | 2006 | *new* | office computing 3: computing rented over the web (AWS 2006; Computer History Museum, "Phones get smart") | 70 | Amazon's EC2 rented computing by the hour from 24 August 2006 (AWS). Phones that computed were sold from 1993–94 (the Simon) and to firms from 2002 (the BlackBerry 5810), and time-sharing firms rented computing from 1964 (Computer History Museum); the iPhone came in 2007 | the indexes at the page's weights: about 2.6 per cent a year from 2005 to 2018, 1.4 times on rung 3. Research prices would give about ten times rung 3 | weak |

The step's verdict asks that routing lorries by computer waits on networked computing: rung 2 here,
which now holds the office network, is the parent of the lorry's rung 6.

### Models (judging, from 2022)

Sized on the rented model of 2022. The measure read is the price of a model's output at a fixed
level of performance on a benchmark. Cottier, Snodin, Owen and Adamczewski (Epoch AI, 2025) found
it fell by between 9 and 900 times a year (the median 50), depending on the milestone, a benchmark
and a threshold on it, over about three years to early 2025; the fastest falls began after January
2024, and reasoning models were left out. It is not the only such measure: Gundlach, Lynch, Mertens
and Thompson (2025) find about 5 to 10 times a year for the frontier's models, and about 3 times a
year once the fall in the price of hardware is divided out, which is nearer this page's ceiling at
fixed prices of the inputs. A fall in the price of a benchmark's score is not judging work done:
those who measured work with a model at hand found 15 per cent more customer-support issues
resolved an hour (Brynjolfsson, Li and Raymond 2025; their working paper of 2023 had 14). So the
ceilings below are what the price measure says, taken at its slowest, and they are *the least sure
numbers on this page*.

**Decided on 14 December 2026.** *A fall in a model's price at a fixed score is quality*, by this page's
own reading of a ceiling: the cost of a task done by one unit, at fixed prices of its inputs. A fixed
score bought for less is the same task done for less, as far as the score stands for the task, and
whether it does is the caution above, not a reason to read the ceiling another way. *Hardware's fall
is divided out*, for two reasons. The page reads every ceiling at fixed prices of the inputs, and a
model's rent is mostly the hire of the machines it runs on. And office computing's ceilings already
carry that fall: they are read from the national accounts' prices of computers and programs held at
fixed quality, to 2018, and their last rung is computing rented by the hour, which is what a model runs
on. Read with the hardware in, the island's judging would gain twice from the same cheaper machines.
The one measure read with the hardware divided out is Gundlach and others' (2025) 3 times a year,
which is on open models and so also leaves out the makers' margins. So the ceilings stage 3 reads are
in bold, at 3 times a year; the list prices' are in brackets. Rungs first used after about 2025 stay a
scenario and are not written.

In the game a model's unit is rented for electricity and electrical goods (`data/tasks.toml`), whose
prices carry nothing of office computing's quality, so after 2022 hardware's fall reaches the models
nowhere. That is not this ladder's to mend: the better form, for the 2050 design, is a model rented on
office computing's units, so that the cheaper machines reach judging once, through computing.

| rung | name | first used | idea | needs | ceiling | year from | ceiling from | how sure |
|---|---|---|---|---|---|---|---|---|
| 1 | the chat model | 2022 | `models` (history's table: 2022) | office computing 4: a model rented by the hour over the network from 2020 (Wikipedia, "GPT-3") | **7.2** (50) | ChatGPT, public from 30 November 2022; models rented through an interface for programs from June 2020 (Wikipedia, "ChatGPT", "GPT-3") | Cottier and others (2025): 9 times a year at the slowest milestone, for the 1.8 years to the next generation, 9^1.8 = 52. These are list prices, which carry the fall in hardware's price and makers' margins too. With both divided out, 3 times a year (Gundlach and others 2025): 3^1.8 = 7.2 | weak |
| 2 | the reasoning model | 2024 | *new* | models 1 (Wikipedia, "OpenAI o1") | **30** (650) | OpenAI's o1-preview, sold from 12 September 2024 (Wikipedia, "OpenAI o1") | Emberson and Roodman (Epoch AI, 2026): the price of a fixed level fell about 47 per cent a quarter on average, fastest just after a level is first reached (75 times a year) and about 4.7 times a year two years on, an old level's rate and not a slowing over time. At the slowest field, puzzles from games, 39 per cent a quarter (7.2 times a year), for the 1.3 years from September 2024 to the end of 2025: 13 times rung 1. At 3 times a year with hardware and margins divided out, 3^1.3 = 4.2 times rung 1's 7.2: 30 | weak |

Today's models grow 8 per cent a year to 2050 (8.6 by 2050; `data/tasks.toml`, which says the rate
has no source in history). On 10 December this page left open whether a model's price at a fixed
score belongs in a use's quality at all, for the 2050 design; it is settled above, and the ladder
stage 3 reads ends at 30, about three and a half times today's 8.6 in 2050.

### The moving line (the easier 0.35 of tending in the works; behind `tasks.tending`, off)

Sized on the conveyor and the timed task, 1913 to 1915 (island 7 in 1915; `data/tasks.toml`).

| rung | name | first used | idea | needs | ceiling | year from | ceiling from | how sure |
|---|---|---|---|---|---|---|---|---|
| 1 | the moving assembly line | 1913 | `moving_line` (history's table: 1913) | `electric_drive`, as `data/tasks.toml` has it; the line's conveyor was driven by motors (The Henry Ford) | 1.8 | Ford built magnetos on a moving line from April 1913 at Highland Park (The Henry Ford); the chassis line cut a chassis's labour from 12.5 hours to 2 hours 38 minutes within 1913 (Eli, Hausman and Rhode 2025) | the runabout Model T cost $390 in 1915, once the line was in, and $260 in 1925 (Wikipedia, "Ford Model T"), while consumer prices rose from 30.4 to 52.7 (Federal Reserve Bank of Minneapolis): a real fall of 2.6 times. The scale of the works and its plant share it with the line; taken in the same proportion as before (2 of a fall of 3, on a log scale), the line's part is 1.8, a judgement | weak; *unchecked*: Hounshell (1984) |
| 2 | the lean line | 1962 | *new* | moving line 1: the moving line run by pull (Toyota, *75 Years of Toyota*) | 2.7 | Ohno's account: kanban ran whole at Toyota's Motomachi plant only in 1962 (Gemba Academy's summary; Toyota's own history says 1963). Pull was first tried between two shops of one plant in 1954 (Toyota's 75-year history); the rung is the whole line run by pull, so it takes the whole plant's year | assembly hours a car in the motor vehicle study's round of 1989: 16.8 in Japan's plants against 24.9 in America's (MacDuffie and Pil 1995; Womack, Jones and Roos 1990 give about 25), 1.5 times; Krafcik's (1988) earlier round gave 19.1 against 26.5, 1.4 times. On rung 1's 1.8, 2.7. It is one cross-section, of effort rather than cost, not adjusted for automation, and its American plants were already moving toward lean | fair |

From 1913 rather than 1915 the money price did about halve ($525 to $260) and the real fall was
3.6 times, since prices rose by three quarters, not two thirds; but 1913 counts the line's own
first year, which quality 1 holds. The span also stops at 1925, long before rung 2. Hounshell (1984)
exists as cited and was not opened.

### The automatic machine (0.7 of tending; behind `tasks.tending`, off)

Sized on the transfer line and the machine tool set by punched tape, 1952 to 1958. Transfer lines
are older and are inside quality 1: in trade at Morris in Coventry in 1924, the first true transfer
machine for engines at Graham-Paige in Detroit in 1929, and common in car plants in the 1930s
(Carlsson 1983, after Bright 1967). Ford's Cleveland engine plant, built in 1951, was the first to
link them into one line (The Henry Ford; Carlsson 1983).

| rung | name | first used | idea | needs | ceiling | year from | ceiling from | how sure |
|---|---|---|---|---|---|---|---|---|
| 1 | the transfer line and numerical control | 1952 | `automatic_machine` (history's table: 1952) | the use's own idea; none written | 1.0 | numerical control's first commercial uses in 1952 (Carlsson 1983), Arma's lathe among them; MIT's mill shown in September 1952 was a demonstration; machines on sale at the Chicago show of 1955 (Wikipedia, "History of numerical control") | 1.0 is set without a measure. The generation improved in its own life (the machining centre that changed its own tools, 1958; transfer machines faster and more accurate from the mid-1950s; Carlsson 1983), so 1.0 understates it, by how much no source read says | weak; *unchecked*: Noble (1984) |
| 2 | computer numerical control | 1972 | *new* | automatic machine 1 and office computing 1: the machine tool set by tape, given a computer of its own (American Machinist) | 2.5 | machines with their own computer on the market from 1972 to 1974: Okuma's OSP2000 in 1972, Siemens's SINUMERIK 580 and General Electric's MC 8500 in 1973, FANUC's 2000C in 1974 (Monoist 2024; American Machinist); Carlsson (1983) dates the change only to the 1970s | no measure found; 2.5 is reasoned. Carlsson's only figure, from Gebhardt and Hatzold (1974), is that one numerically controlled machine did the work of two or three manual ones: the step up to quality 1, not above it | weak |
| 3 | the flexible cell, run between shifts unattended | 1979 | *new* | automatic machine 2 and robot 1: machines set by their own computers, loaded by arms (Darrow 1986, appendix C) | 5.0 | ASEA in Sweden ran a flexible system with one manned and two unmanned shifts from 1979; FANUC and Toshiba Tungaloy ran unmanned night shifts from 1980 (Darrow 1986, appendix C). Flexible systems with men on every shift are older (Sundstrand, 1967) | Jaikumar's (1986) figures are *unchecked*: the accounts of it read give the variety of parts and the time to build, not output a worker (Oerlemans). Darrow's (1986) labour figures set each system against the plant's earlier ways, mostly machines set by hand: FANUC's Fuji plant of 1982 with 60 workers against 300, others 20 against 73, 7 against 75 and 16 against 70 | weak; *unchecked*: Jaikumar |

### The robot (0.9 of tending; behind `tasks.tending`, off)

Sized on the electric arm of about 1982 (the content's idea has 1982; `data/abroad.toml`,
`data/tasks.toml`). A unit is about seven tenths plant, a quarter electricity and a twentieth
minders.

| rung | name | first used | idea | needs | ceiling | year from | ceiling from | how sure |
|---|---|---|---|---|---|---|---|---|
| 1 | the industrial arm | 1961 | `industrial_robot` (history's table: 1961) | `office_computing`, as `data/tasks.toml` has it | 1.0 | the Unimate, tending a die-casting press at General Motors' plant in Trenton from 1961 (The Henry Ford; IEEE Spectrum; IFR); ASEA's IRB 6 of 1974, the first fully electric arm run by a microprocessor (IFR) | nothing read measures the arm from 1982 to 1990, where the price series below begins; 1.0 assumes the arm of 1990 is the arm of 1982 | weak; *unchecked* |
| 2 | the cheaper, faster arm of the 1990s | 1990 | *new* | robot 1 only: the same arm, cheaper (Graetz and Michaels 2018) | 4.0 | the year the measured series begins, not a dated first use: no source read names a generation that began in 1990 | Graetz and Michaels (2018, pp. 753–768), from the International Federation of Robotics (2006): robots' list prices at fixed quality fell to about a fifth of 1990's by 2005, in money, while the price a robot only halved, so its quality rose about 2.5 times. The federation imputed the quality-adjusted values of 1991–98; measured from 1993 the fall is about a half. The index prices the arm, seven tenths of a unit: with the arm's electricity and minders falling with its quality but not its price, the cost a task falls about 3.8 times | fair |
| 3 | the arm that works beside people, and sees | 2008 | *new* | robot 2 only: an arm made safe to work uncaged (Universal Robots) | 8.0 | Universal Robots' first UR5, sold in December 2008 to Linatex in Denmark to tend machine tools with no cage (Universal Robots; IFR). KUKA's LBR 4 of the same year went into industrial use in 2009 (DLR) | no source read gives a cost; the makers' third of a caged cell's cost is *unchecked*. The one measured series read points the other way: in the Bank of Japan's quality-adjusted index, robots' quality grew more slowly after 2010 than in the 2000s (Fujiwara, Kimoto, Shiratsuka and Shirota 2022), and arms that work beside people give up speed and load for safety (IFR 2024; NIST 2021). 8.0 keeps the step of two over rung 2 that 10.0 had over 5.0, reasoned | weak; *unchecked* |

### The line that runs itself (the whole of tending; behind `tasks.tending`, off)

The content places it in 2035, sized on island 7 in 2033 as a line watched and mended by models,
which it needs (`data/abroad.toml`, `data/content.toml`, `data/tasks.toml`). History has a part of
it earlier.

| rung | name | first used | idea | needs | ceiling | year from | ceiling from | how sure |
|---|---|---|---|---|---|---|---|---|
| 1 | machining cells with their lights out | 2002 | `lights_out_line` (history's table: 2002) | `models`, as `data/tasks.toml` has it (the content's line of 2033); history's cells of 2002 needed only automatic machine 3 and robot 1 (FANUC's history) | 1.0 | FANUC's own history: robot cells in practical use in 2002, able to run unattended for up to 720 hours. The trade press says 2001 (Begg 2023; Null and Caulfield 2003, *unchecked*). At FANUC's works at Oshino (its head office since 1984, its robot assembly there since 1986) people and arms that work beside them still assemble heavy parts: what runs unattended for weeks is the machining, not the whole works | no measured cost or output was found, and FANUC publishes none; 1.0 is a reading of the content, whose line of 2033 with models watching it is more than a machining cell of 2002 | weak; *unchecked* |

Its later rungs are the 2050 scenario's. FANUC's Fuji works has machined unattended at night since
1980 (FANUC's history): that is the automatic machine's rung 3, not this.

### The lorry (the carters' hauling)

Sized on a lorry of 1925 carrying 3 tonnes at 20 km/h (`data/tasks.toml`); the law held heavy
lorries to 12 mph, 19 km/h, until 1931 (HC Deb 28 February 1928), and the 3 tonnes is *unchecked*.
The measure is tonne-km a vehicle-hour: the load a lorry might lawfully carry times the speed it
might lawfully go, from Britain's rules on lorries' weights and speeds, over the 60 tonne-km of the
unit sized. A larger lorry costs more, so this is an upper bound on the fall in the cost of a
tonne-km; but the diesel's fuel saving is not in it. **Part of the speed is the road's, and part the
law's**: the Road Traffic Act 1930 gave a heavy lorry on pneumatic tyres 20 mph and one on solid
tyres 16, where both had had 12 (First Schedule), so of that rise only 16 to 20 was the tyre's.

**The vehicle's share, decided on 14 December 2026: stage 3 reads it, not the whole.** The game's ways
already make a lorry's square cheaper on a better road. Every square's cost is cut by its road
(`transport::ROAD_MULT`: none 1.0, a track 0.7, a made road 0.45, a turnpike 0.3); the lorry's own
saving is had in full on a made road or a turnpike, a quarter of it on a track and none on open ground
(`lorry::road_mult`, under `lorry.roads`, on in the game); and a trunk road's square costs 0.2 against a
turnpike's 0.3 on the share of the hauling the lorries do, since "a horse goes no faster on a surfaced
road; a motor does" (`highways::trunk_mult`, `docs/rules/highways.md`). So the road's share of a lorry's
speed is in the game already, and a ceiling read with the whole of the speed would count it twice. The
courses (`courses.rs`) price where a way runs and what it costs to build, not how fast a lorry goes on
it, and the game has no motorway. Each ceiling below is therefore given twice: **the vehicle's share,
which stage 3 reads**, in bold, and the whole, in brackets, as it was read on 10 December.

The vehicle's share of the speed is measured once, by the Act of 1930: the pneumatic tyre's 16 to 20
mph, 1.25 times, so 25 km/h on the unit's 20. The later rises in lawful speed, 20 mph to 1957, 40 mph
for an articulated lorry on ordinary roads about 1960 (Lyness 1992) and the 90 km/h limiter of 1994,
came with roads built for them and laws that followed both road and vehicle; no source read parts them.
So the vehicle's share holds the speed at the tyre's 25 km/h for every later rung: a lower bound on the
vehicle's own part, and the honest one until a source parts the rest. What the game's ways carry of
the rest is a trunk road's 1.5 times a turnpike's speed for a motor, against history's 2.6 (64 km/h
over 25) on ordinary roads about 1960 and 3.6 (90 over 25) on a motorway; the gap of 1.7 to 2.4 times
belongs to the ways (a motorway, and a source for the trunk road's 0.2), not to this ladder.

| rung | name | first used | idea | needs | ceiling | year from | ceiling from | how sure |
|---|---|---|---|---|---|---|---|---|
| 1 | the petrol lorry on solid tyres | 1896 | `motor_vehicle` (history's table: 1886, Benz's car) | the use's own idea; none written | **1.5** (1.5) | Daimler's lorry, built and sold in 1896 to the British Motor Syndicate in London; ten lorries and thirteen beer wagons delivered by 1899 (Wikipedia, "Daimler Motor Lastwagen"). In British trade by about 1905, the content's year, from Barker and Gerhold (1993): *unchecked* | 4 to 5 tonnes at 12 mph: Benz's 5K3 of 1923 was built for 5 tonnes (Daimler Truck), and heavy lorries were held to 12 mph (HC Deb 28 February 1928). Scammell's articulated lorry carried 7.5 tons lawfully at 12 mph from 1920 (Wikipedia, "Scammell") | fair; *unchecked*: the year in Britain |
| 2 | pneumatic tyres | 1917 | *new* | none on the page: the pneumatic tyre, on cars from the 1890s, has no idea in the content (Tyre Press 2007) | **2.5** (3.0) | Goodyear's Wingfoot Express carried freight between Akron and Connecticut on pneumatic tyres from 9 April 1917 (Tyre Press 2007; trans.info); some lorries ran on them in 1916. Their spread through the 1920s, from Barker and Gerhold (1993), is *unchecked* | the Road Traffic Act 1930: 20 mph (32 km/h) on pneumatic tyres; about 6 tonnes a load: the law held a two-axle heavy motor car to 12 tons laden (HC Deb 16 March 1932), and a six-tonner carried "a pay load of 6 tons" in a test of 1934 (Commercial Motor, 16 March 1934, read 14 December in the search engine's text of the archive's page): 6 × 32 / 60 = 3.2. With the tyre's share of the speed alone (16 to 20 mph, the law giving solid tyres 16), 6 × 25 / 60 = 2.5 | fair |
| 3 | the diesel eight-wheeler | 1924 | *new* | none on the page: the diesel engine has no idea in the content (Daimler Truck) | **6.3** (8.0) | Benz's diesel lorry, tried on 10 September 1923 and first sold in 1924, to Bosch (Daimler Truck; Motor Sport 1974). An eight-wheeled rigid lorry was described in *Engineering* in 1930 (Grace's Guide, "Sentinel") | 20 mph, the limit until 1957 (Wikipedia, "Road speed limits in the United Kingdom"); on an eight-wheeler 22 tons laden, 15 tons 3 cwt of it load with a petrol engine and 14 tons 16 cwt with an oil engine, 15.0 tonnes (AEC's eight-wheeler of 1934: Commercial Motor, 16 February 1934, read 14 December in the search engine's text of the archive's page; still 22 tons laden for the ordinary heavy goods vehicle in HC Deb 2 July 1951): 15.0 × 32 / 60 = 8.0, and at the vehicle's 25 km/h 6.3. Barker and Gerhold's 14 to 15 tonnes, *unchecked*, gave 7.7. The diesel used a quarter (Daimler Truck) to a half (Motor Sport 1945, of buses) less fuel than petrol, which this measure leaves out. The rung dates the diesel (1924) and reads the eight-wheeler's load (1930 to 1934): a rung between is missing (below, the quality path) | fair |
| 4 | the heavy articulated lorry | 1964 | *new* | lorry 3: a diesel tractor unit drawing a semi-trailer (Lyness 1992) | **8.3** (20) | Britain's limit for a four-axle articulated lorry rose from 24 to 32 tons in 1964, and such lorries took over in the late 1960s and early 1970s; in the early 1960s most freight went on two-axle rigid lorries (Lyness 1992). Articulated lorries are older (Scammell's of 1920) but were light; heavy ones abroad were not dated. Barker and Gerhold's 1950s is *unchecked*, and Lyness contradicts it | about 20 tonnes a load at 40 mph (64 km/h), the limit for articulated lorries on ordinary roads about 1960 (Lyness 1992): 20 × 64 / 60 = 21; at the vehicle's 25 km/h, 20 × 25 / 60 = 8.3 | fair |
| 5 | the container | 1956 | *new* | none on the page: a trucker's box carried by ship (Rodrigue; Rybczynski 2006); the content has no idea of the container ship | **12.3** (30) | McLean's *Ideal X* sailed from Newark on 26 April 1956 with 58 containers (Rodrigue; Rybczynski 2006). The rung is the container ship's system, whose cost of loading the ceiling reads; containers carried by lorry from railways' goods yards are older (the Great Western Railway brought in 100 in 1930; Wikipedia, "GWR Container") | loose cargo cost $5.83 a ton to load onto a ship in 1956, the *Ideal X* 15.8 cents, about 37 times (Rybczynski 2006, reviewing Levinson 2006; Rodrigue). It is loading a ship at the quay, not a lorry, and leaves out the boxes, cranes and yards; loading is taken as a third of carting's hauling, reasoned: 20 / (2/3 + 1/3 × 1/37) = 29.6, and on the vehicle's share 8.3 / 0.676 = 12.3 | weak |
| 6 | the 44-tonne lorry, routed by computer | 1983 | *new* | lorry 4 and office computing 2: the heavier articulated lorry, routed by networked computers, as the step's verdict asked (above) | **19** (68) | Britain allowed 38 tonnes on five axles from 1983, when most of Western Europe already did, in years not found (Lyness 1992), and 44 tonnes on six axles from 1 February 2001 (Hansard, written answer of that day); the satellite system whole from April 1995 (GPS World) | 29 tonnes a load at 44 tonnes, where a haulier of grain had carried 26 at 41 (Commercial Motor, 1 February 2001, read 14 December in the search engine's text), at 90 km/h, the limiter on lorries since 1994: 29 × 90 / 60 = 43.5. Empty running fell from 33.7 per cent of lorry-km in 1973 to 26.5 in 2002 (McKinnon, Ge and McClelland 2004) but was 30 per cent in 2016 (Department for Transport, table RFS0117), the latest read: 0.70 / 0.663 = 1.06 more loaded running, so 46. The container's saving in loading (rung 5) does not end with this rung, so it is carried on (corrected 14 December, the arithmetic and not a reading): 46 / 0.676 = 68, and at the vehicle's 25 km/h, 29 × 25 / 60 × 1.06 / 0.676 = 19 | fair |

The heavy articulated lorry's year in Britain (1964) now falls after the container's (1956). The
sum in the formula takes each rung's step on its own, so the order of the rows is kept as the order
in which their ceilings were read.

## The ladders against today's game

*Of 10 December, kept as it was read then, with the whole of each ceiling (the lorry's rung 6 carried
to 68 on 14 December). It plays the game as it was before ideas came by history's table, and steps
each rung in twenty years after its first use. The path stage 3 will read, drawn from the record of
sixteen runs under `tree.causes` with the lorry's and the models' ceilings as now decided, is the next
section's.*

Today, a use's quality is `(1 + pace)` to the power of the years since it was found, up to `cap`.
Under its ladder it is the sum above. The tables set the two side by side for a town that knows
each rung fully 20 years after it was first used anywhere, and not at all before. That is a step
where the take-up rule has a curve (which spreads a new idea over 15 to 37 years across an island),
so in any one year the ladder may be a rung behind or ahead of a real town.

"Found" is the median year the game finds the use on islands 1 to 8 under the game's rules, read
from `use_found_year` in the colony's check run to 2050 (`isostate-core sweep --seeds 1-8 --rules game
--families 6 --start settled,landfall --end-year 2050 --standing`, on main of 10 December; 16 runs, none
failed). The four tending machines are never found, since their switch is off; they
are given the content's year plus the sea's lag of 5 years, as the rule would have them. Before a
use is found both numbers are "-". **No use is found before 1901 on either start, so 1800, 1850 and
1900 are "-" throughout** and the tables read every quarter century from 1925 instead. Each cell is
*today / ladder*; ** marks a cell where one is more than one and a half times the other. The ladder
halves were worked again from the corrected rungs on 10 December; the today halves are as they were.

**Landfall**, where the uses come by sea within a few years of history's year (finds of islands 1
to 8 lie within three years of each other):

| use | found | 1925 | 1950 | 1975 | 2000 | 2025 | 2050 |
|---|---|---|---|---|---|---|---|
| hoist | 1906 | 1.8 / 1.0 ** | 3.7 / 1.0 ** | 7.7 / 1.0 ** | 8.0 / 1.0 ** | 8.0 / 1.0 ** | 8.0 / 1.0 ** |
| electric drive | 1902 | 2.0 / 1.2 ** | 4.1 / 3.0 | 8.0 / 3.0 ** | 8.0 / 3.2 ** | 8.0 / 3.2 ** | 8.0 / 3.2 ** |
| tractor | 1920 | 1.2 / 1.3 | 3.2 / 1.3 ** | 6.0 / 4.5 | 6.0 / 4.5 | 6.0 / 4.6 | 6.0 / 4.6 |
| cutter | 1925 | 1.0 / 1.2 | 2.1 / 1.2 ** | 4.4 / 1.4 ** | 6.0 / 2.4 ** | 6.0 / 2.4 ** | 6.0 / 2.4 ** |
| combine | 1940 | - | 1.5 / 1.2 | 3.9 / 4.1 | 6.0 / 5.0 | 6.0 / 5.0 | 6.0 / 5.0 |
| office machines | 1901 | 1.6 / 1.5 | 2.0 / 1.7 | 2.0 / 1.7 | 2.0 / 1.7 | 2.0 / 1.7 | 2.0 / 1.7 |
| office computing | 1960 | - | - | 2.1 / 6.0 ** | 7.0 / 20 ** | 24 / 50 ** | 81 / 70 |
| models | 2022 | - | - | - | - | 1.3 / 1.0 | 8.6 / 650 ** |
| moving line (off) | 1918 | 1.2 / 1.0 | 2.6 / 1.8 | 4.0 / 1.8 ** | 4.0 / 2.7 | 4.0 / 2.7 | 4.0 / 2.7 |
| automatic machine (off) | 1963 | - | - | 1.6 / 1.0 ** | 4.3 / 5.0 | 10 / 5.0 ** | 10 / 5.0 ** |
| robot (off) | 1987 | - | - | - | 1.9 / 1.0 ** | 6.4 / 4.0 ** | 22 / 8.0 ** |
| line that runs itself (off) | 2040 | - | - | - | - | - | 2.2 / 1.0 ** |
| lorry | 1915 | 2.4 / 1.5 ** | 20 / 8.0 ** | 50 / 8.0 ** | 50 / 30 ** | 50 / 68 | 50 / 68 |

**The settled island**, which finds the uses on its own make, later and further apart (the lorry
in 1937 to 1992 and never on two islands of eight; office computing in 1960 to 1982). The tending
machines are as above.

| use | found | 1925 | 1950 | 1975 | 2000 | 2025 | 2050 |
|---|---|---|---|---|---|---|---|
| hoist | 1917 | 1.3 / 1.0 | 2.7 / 1.0 ** | 5.6 / 1.0 ** | 8.0 / 1.0 ** | 8.0 / 1.0 ** | 8.0 / 1.0 ** |
| electric drive | 1922 | 1.1 / 1.2 | 2.3 / 3.0 | 4.8 / 3.0 ** | 8.0 / 3.2 ** | 8.0 / 3.2 ** | 8.0 / 3.2 ** |
| tractor | 1956 | - | - | 2.1 / 4.5 ** | 5.6 / 4.5 | 6.0 / 4.6 | 6.0 / 4.6 |
| cutter | 1950 | - | 1.0 / 1.2 | 2.1 / 1.4 | 4.4 / 2.4 ** | 6.0 / 2.4 ** | 6.0 / 2.4 ** |
| combine | 1970 | - | - | 1.2 / 4.1 ** | 3.2 / 5.0 ** | 6.0 / 5.0 | 6.0 / 5.0 |
| office machines | 1922 | 1.1 / 1.5 | 1.7 / 1.7 | 2.0 / 1.7 | 2.0 / 1.7 | 2.0 / 1.7 | 2.0 / 1.7 |
| office computing | 1974 | - | - | 1.1 / 6.0 ** | 3.6 / 20 ** | 12 / 50 ** | 41 / 70 ** |
| models | 2022 | - | - | - | - | 1.3 / 1.0 | 8.6 / 650 ** |
| lorry | 1962 | - | - | 3.1 / 8.0 ** | 26 / 30 | 50 / 68 | 50 / 68 |

On the settled island the two forms part in a way the landfall table does not show. Today a use
found late starts at 1, as if the island had to live through the machine's whole history again.
Under the ladders a town knows the world's rungs as they come by sea, so a use found late arrives
near the world's ceiling (the combine of 1975 at 4.1, not 1.2). That is nearer what a latecomer got:
the countries that took up the tractor after 1945 bought the tractor of 1945, not the Fordson.

### Where they differ by more than half, and which is nearer history

- **Models** (2050: 8.6 today against 650). The widest gap on the page, and the least sure side of
  it. The ladder reads the measured price of a fixed benchmark score at its slowest; today's 8 per
  cent a year has no source but the run to 2050's design. With the fall in hardware's price divided
  out the measure is about 3 times a year, not 7 (Gundlach and others 2025), and the ladder would be
  far lower, though still above today's. If the price of a score is the quality of a unit of judging,
  the ladder is nearer, by far; if it is not, neither is measured. This is the question the 2050
  design must answer before stage 3 enters the two rungs.
- **The lorry** (1950: 20 against 8; 1975: 50 against 8). The ladder is nearer. Today's 9 per cent
  a year was read from 1925 to 1965 (`data/tasks.toml`), but from a find of 1915 it reaches 50 by
  1960, where Britain's lawful loads and speeds give about 8 until the heavy articulated lorry of
  1964 (20 mph and 14 tonnes, the limit until 1957), 21 with it, and 30 to 46 only from the 1980s.
  The ladder's 8 in 1975 is the twenty-year step's; at history's frontier it is about 20 to 30. On
  the landfall table the lorry is more than twice too good for fifty years.
- **The cutter** (6 against 2.4 from 2000; 2 to 3 times from 1950). The ladder is nearer: British
  coal's output per man-shift was 1.03 tonnes in June 1914, 1.42 in 1960 and 2.43 in 1983–84, before
  the great closures: 2.4 times in seventy years, where today's rule gives six times by 1985.
- **The electric drive** (8 against 3.0 to 3.2 from 1975). The ladder's first two rungs are now read
  from Devine's measures and are small; its fork-lift rung is read from a time study. The gain in the
  works after electrification was large, but David (1990, p. 358) and Devine (1983, pp. 363–364)
  put most of it in the layout of the works and its output, not in the cost of driving machines, so
  the ladder is probably nearer. David counts better handling of materials among the layout's
  gains, and that is this use's task, which the fork-lift's rung carries.
- **Office computing** (1975: 2.1 against 6; 2000: 7 against 20; 2025: 24 against 50). The ladder is
  nearer on the national accounts' prices of computing to 2005: today's 5 per cent a year is far
  below the fall of a twelfth a year that equipment and programs together showed. After 2005 the
  national accounts' prices fell slowly, and by 2050 the two meet on landfall (81 against 70). On
  research prices the ladder would be about four times higher by 2025 and thirty times by 2050.
- **The hoist** (8 against 1 from about 1975). Neither side is measured: steam winders were still
  built and bettered after 1900, by an amount nothing read gives. It is a stand-in the game's
  content never plays, so the gap moves nothing.
- **The tractor** (1950: 3.2 against 1.3). The twenty-year step: rubber tyres were on nearly every
  new tractor by 1940 and the hitch on many by 1950, so at history's frontier the ladder gives about
  2.5 in 1950, near enough today's. From 1975 the two are within a half on landfall. On the settled
  island the ladder is the higher in 1975, from the late find (below).
- **The tending machines** (automatic machine, robot, the line that runs itself, the moving line in
  1975): within a factor of two to three either way, and their switch is off. The robot's middle
  rung, the best measured of the four, now reads 3.8 from the price index once the arm's share of a
  unit is counted, so in 2025 today's 6.4 is above its 4.0. What ran unattended in 2002 was the
  machining cell, not a whole works; the content's 2035 for the whole of tending, watched by models,
  is not shown wrong by history, and its pace is the thing to read again.
- **The office machines and the combine** agree within a half throughout on landfall. On the settled
  island the combine and office computing differ because of the late find (above), where the ladder
  is the nearer.

**The uses whose ladders disagree most with today's `pace`:** models, where the ladder is far
higher; the lorry, the cutter and the electric drive, where the ladders are under half today's for
decades (the lorry a sixth of it in 1975); office computing, two to three times higher from 1975 to
2025 but meeting today's by 2050 on landfall; and the hoist, a stand-in, which today gains eightfold
and by its ladder not at all, with neither side measured. The check of 10 December widened the gaps
of models, the lorry and the cutter, brought the electric drive in among those under half, and
closed office computing's by 2050.

## The quality path, drawn before any switch (14 December 2026)

Drawn offline, as the verdict asked, before `tasks.rungs` is on and before any rung exists in a run.
Sixteen runs to 2050 under the game's rules with six families, on the gate's eight areas of the planet
(`--seeds gate`'s planets 6, 7, 22, 11, 12 with radius 220, 21, 13 and 23), from each start, with
`tree.causes` and `abroad.ideas` on as the move will have them (`isostate-core run --seed S --rules
game --families 6 --end-year 2050 --start ST --params` a file setting both, on main of 14 December).
None failed. For each use, in every town that knows it, two qualities by year:

- **today's**, the record's `use_quality` (the island's one quality, before `tasks.dial` and `scale`);
- **the ladder's**, `1 + Σ (ceiling_r − ceiling_(r−1)) × know(t, r)`, with the ceilings stage 3 reads
  (the lorry's vehicle's share, the models' with hardware divided out).

**This is only a picture.** No rung is an idea yet, so `know(t, r)` is stood in for by the town's
recorded know of the use's own idea (`town_know`), shifted later by the rung's year less the idea's
year in history's table; a first rung is the idea itself. The rule will read each rung's own know,
which comes by sea and spreads as every idea does, so its paths will be of this shape but not these
numbers. The four tending machines have no path: their switch is off, so neither they nor their ideas
are ever found.

The median town, the settled island's, with landfall's in brackets where it differs by more than a
tenth; each cell is *today / ladder*. The towns are those of all eight areas that know the use, 118 to
156 on the settled island and 101 to 109 on landfall.

| use | 1925 | 1950 | 1975 | 2000 | 2050 |
|---|---|---|---|---|---|
| hoist | 8.0 / 1.0 | 8.0 / 1.0 | 8.0 / 1.0 | 8.0 / 1.0 | 8.0 / 1.0 |
| electric drive | 2.4 / 1.2 | 5.1 / 3.0 | 8.0 / 3.0 | 8.0 / 3.2 | 8.0 / 3.2 |
| tractor | 2.9 / 1.3 | 6.0 / 1.4 | 6.0 / 3.3 | 6.0 / 4.5 | 6.0 / 4.6 |
| cutter | 2.4 / 1.1 | 4.9 / 1.2 | 6.0 / 1.5 | 6.0 / 2.4 | 6.0 / 2.4 |
| combine | 6.0 / 1.2 | 6.0 / 1.2 | 6.0 / 3.4 | 6.0 / 4.9 | 6.0 / 5.0 |
| office machines | 2.0 / 1.5 | 2.0 / 1.7 | 2.0 / 1.7 | 2.0 / 1.7 | 2.0 / 1.7 |
| office computing | - | - | 2.4 / 6.0 | 8.2 / 20 (7.0 / 18) | 94 / 70 (81 / 70) |
| models | - | - | - | - | 7.4 / 30 (5.9 / 30) |
| lorry | 13 / 1.5 | 50 / 6.2 | 50 / 7.4 | 50 / 13 | 50 / 19 |
| the four tending machines | - | - | - | - | - |

With the ceilings not read (dashed in the pictures), the lorry's ladder reaches 68 by 2009 and the
models' 650 by about 2040.

**The spread.** On landfall the tenth and the ninetieth town are close: ideas come to every port at
once and spread from there. On the settled island they are far apart: in 1975 the tenth town's
tractor is at 1.3 and the ninetieth's at 4.2, and a tenth of its towns have no more than the
combine's first rung, 1.2, even in 2050, where every town has today's 6. Those are the towns the
ideas reach last, and the ladder shows them as behind where today's rule, one quality for the island,
cannot.

**Where the two part most.** Under `tree.causes` every use is found early, its idea having come by sea
from history's year, and today's `pace` then takes it to its cap within a few decades of its find:
the hoist and the combine are at their caps already in 1900, the lorry at 50 by 1942. The ladder holds each at
its first generation until the next is known. So:

- **the hoist**, 8 against 1 throughout: neither is measured (above), and it is a stand-in;
- **the lorry**, 50 against 6 to 7 from 1950 to 1975, about seven times, and 2.6 times still in 2050;
- **the combine**, 6 against 1.2 in 1925 and 1950, five times;
- **the cutter and the tractor**, four times in 1950, and the cutter 2.5 times from 2000 on;
- **the electric drive**, 2.5 times from 1975 on;
- **office computing**, the other way: the ladder 2.4 to 2.5 times higher from 1975 to 2000, and
  today's above it only by 2050 (94 against 70);
- **the models**, the other way too: 30 against 7.4 in 2050, four times;
- **the office machines** agree within a third throughout.

**The cliffs**, a rise of the median town's quality to more than double within ten years, on both
starts alike:

- **The electric drive, 1926 to 1940** (2.2 times in the ten years from 1928): the fork-lift's step,
  1.2 to 3.0. A rung of history is missing below it: the electric platform truck carrying loads on
  skids, older than the fork-lift, against which the fork-lift gained only 1.05 to 1.5 (Bogardus and
  Burt 1959, above), so that the platform truck carries most of the step. Its year was not read, so
  the rung is named here and not written.
- **Office computing, 1955 to 2018** (4.4 times from 1961): first rung 1's whole lift, 1 to 6, which
  history took from 1960 to 1981 to give, comes as fast as the town learns the idea, because the batch
  and the on-line mainframe are folded into one rung. A rung is missing: the on-line mainframe of the
  mid-1960s, not read. After it the path doubles in a decade because the measure does (a fall of a
  twelfth a year is 2.4 times in ten years): there no rung is missing.
- **The models, 2022 to 2045** (14 times from 2027): the measure itself, 3 times a year. No rung is
  missing; the cliff is what the source says.
- **The lorry, 1932 to 1951** (2.6 times from 1937): the pneumatic tyre (1917) and the diesel
  eight-wheeler (1924) come seven years apart, and rung 3 dates the diesel while reading the
  eight-wheeler's load of 1934. A rung is missing between them: the diesel on a two-axle lorry, at the
  two-axle load. Its numbers were not read; not written.
- Today's paths have cliffs of their own: the lorry from 1900 to 1942 (nine per cent a year doubles
  in eight) and the models from 2024 to 2050 (eight per cent a year, 2.2 times a decade).

No cliff was mended with a number: each missing rung waits to be read.

## The steel question, for stage 2

Stage 2 would read each idea's readiness from what the island has made a head, against one base
a good read from Britain. It waits on one content question: is the game's steel before Bessemer's
converter the size of Britain's? The converter was announced in 1856 and first used in trade at
Sheffield in 1858 (Wikipedia, "Bessemer process"); 1856 is kept below as the line.

**Britain's steel before 1856.** Up to 1850 nearly all of it was blister steel, made by cementing
bar iron with charcoal, the iron mostly Swedish with some from the Basque country and Spain (Evans
2011), and the shear and crucible steel made from it; Huntsman cast crucible steel from the 1740s
(Evans 2011; Barraclough 1981). Puddled steel began to be made in the early 1850s (Barraclough 1981,
vol. 2, pp. 483–484; King 2016). Evans (2011, pp. 285–298) reckons about 1,440 tons a year of
blister steel in the 1730s, from some 20 furnaces at an assumed 6 tons a charge and 12 heats a year
(Parliament heard of 1,000 tons of Swedish iron converted in 1737), and above 2,600 tons by the end
of the 1750s, from the furnaces' sizes and the Swedish travellers' reports; these are long tons,
about 1,460 and 2,640 tonnes. Barraclough (1981, vol. 2, p. 348; the work behind his *Steelmaking
before Bessemer* of 1984) puts Britain's whole steel output in 1850 at "probably not more than 50,000
tons", about 50,800 tonnes, against some two million tons of wrought iron, and about nine tenths of
the steel at Sheffield (p. 482). Britain had about 8.0 million people about 1760 (England and Wales
6.76 million in 1761, after Wrigley and others, in Munro; Scotland 1.27 million in Webster's count
of 1755) and 20.8 million at the census of 1851 (England and Wales 17.93 million; Scotland 2.89
million, National Records of Scotland). So Britain made about **a third of a kilogram of steel a head
a year about 1760 and at most 2.4 kg in 1850**. It made about 108 kg of pig iron a head in 1850
(2.25 million tonnes; Mitchell 1988, *unchecked*: Riden's (1977) averages of 1.73 million tonnes a
year in the 1840s and 3.11 million in the 1850s, read in Munro, bracket it), so its steel was about 2
per cent of its pig iron, and 2.5 per cent of its wrought iron on Barraclough's figures.

**The game's unit of steel.** No good in the game has a physical unit; a unit is what its price
says. At the start, steel's base price is 30 and a hand's wage 2.5 a month (`data/content.toml`;
the start's wage), so a unit of steel at base prices is twelve months of a labourer's wage. In 1750
a labourer earned about 12 to 18 pence a day: in the 1750s a building labourer about 13 pence across
England and a craftsman about 20 (Clark 2005), London's labourers more (Stephenson 2016); Phelps
Brown and Hopkins (1955) and Gilboy (1934), cited here before, are *unchecked*. That is 26 to 39
shillings for a month of 26 days, so twelve months' wage is £16 to £23. Blister steel made from
Swedish iron sold for £27 to £28 a ton at Broadwaters in Worcestershire in 1754 (Evans 2011, note
30, from Angerstein); crucible steel was dearer. So **a unit of the game's steel is about two thirds
of a tonne** (0.55 to 0.85). Iron agrees: its base price, 6, is £3 to £5, which buys about half to
three quarters of a tonne of pig at £6 to £7 (*unchecked*: no price of pig about 1750 was found in a
source read; charcoal pig cost £5 to £6 a ton to make early in the century and coke pig under £5 by
the 1730s, and bar iron sold at about £15 a ton in the 1750s; Munro, after Hyde), and the converter's
recipe (1.15 iron a unit of steel) makes a unit of each about the same weight. Barraclough's prices
of 1850, steel at £50 to £60 a ton and wrought iron at £10 to £15 (vol. 2, p. 348), stand to each
other about as the content's 30 to 6 do. Britain's 2.4 kg a head in 1850 is therefore about
**0.0036 units a head a year** (0.0028 to 0.0044).

**The game's steel before 1856.** From main's sweeps of 10 December, `isostate-core sweep --seeds gate
--rules game --families 6` and the same with `--start landfall` (`out_steel` times 12 over `pop`;
these were not run again in the check, and only their arithmetic was checked):

| year | settled: steel a head a year | landfall | Britain, in game units |
|---|---|---|---|
| 1760 | 0.000 | 0.000 | 0.0005 |
| 1775 | 0.002 | 0.004 | |
| 1800 | 0.115 (0.033 to 0.204) | 0.037 | |
| 1825 | 0.160 | 0.127 | |
| 1850 | 0.189 (0.081 to 0.276) | 0.155 (0.082 to 0.212) | at most 0.0036 |
| 1855 | 0.194 | 0.146 | |

All of it is crucible steel until 1860. So **the game's islands make about 50 times Britain's steel a
head before the converter** (the settled island 0.189 units a head in 1850, about 125 kg; landfall
about 43 times), and they reach Britain's 1850 level within a few years of their first crucible works.
The comparison does not lean on the unit: the game makes 0.62 units of steel for each unit of iron in
1850 (landfall 0.78), against Britain's 0.02, about thirty times. Its iron is nearer history: 0.31 units
a head in 1850, about 1.7 times Britain's pig iron a head. The check of 10 December left this answer
as it stood: its corrections (long tons for tonnes, "nearly all" for "all", the converter's year in
trade) move none of these numbers by more than a few per cent.

Why: the game's steel is the island's edge tool and implement. A unit of it gives 3 of implements
against iron's 0.35 (`data/content.toml`, `[services.props]`), and the content says steel stays at 3
because at 1.6 none was sold and the converter was never found. So, before 1856, the game's steel
stands for what Britain did with wrought iron as well as with steel. **For stage 2, steel cannot carry
a threshold read from Britain's steel before 1856**: the islands pass Britain's steel a head of 1850
between about 1775 and 1790, so any such threshold would be met some seventy years early. Either the converter's readiness is read on iron, or the content's steel is made the size
of Britain's (crucible steel dear and rare, implements made of iron) before steel is used as a ruler.
That is a choice for stage 2 and for the content, not made here.

**The answer at the content's units (11 December 2026).** Since M2 every good has a mass a unit
([units.md](units.md)): a unit of grain is a month's bread for one, 18.1 kg, and a unit of iron or steel
weighs its `weight` times that, 18.1 kg, which the furnaces' and the converter's recipes keep (3.6 t of
ore and 1.8 t of charcoal a tonne of iron). That is about 37 times lighter than the two thirds of a tonne
read above from steel's price, and it changes the answer. On the gate's eight areas, settled start
(`sweep --seeds gate --rules game --families 6`, main at 86c41cbf):

| 1850, kg a head a year | the island (least to greatest) | Britain | the island over Britain |
|---|---|---|---|
| steel | 3.5 (1.8 to 4.7) | at most 2.4 | 1.4 or more |
| iron, against pig | 5.3 (2.0 to 8.4) | about 116 (83 to 150) | 0.05 |
| the two together | 8.8 | about 118 | 0.07 |

So **the game's steel before the converter is about the size of Britain's, and its iron a twentieth of
Britain's**: its whole trade in metal is small, and its steel stands for most of what Britain made of
wrought iron (steel over iron 0.65 against 0.02, which no unit moves). For stage 2 this leaves the
conclusion above standing, with new numbers: Britain's steel of 1850, 0.13 of a unit a head a year, is
passed by the islands' mean in 1800, fifty years early; and Britain's pig iron of 1850, 6.4 units a head,
is not reached by any area before 1900, so iron cannot carry such a threshold either. A threshold read
from Britain's tonnage a head works for neither good as the content stands. Either the converter's
readiness is read on the island's own growth (its iron and steel grew ninefold from 1760 to 1850, Britain's
iron about thirtyfold), or the content's metals are made the size of Britain's first. The sources of
Britain's figures, and the table for coal, cloth and grain too, are on [units.md](units.md).

## What stage 3 still has to do

As of 14 December 2026. Done since 10 December: the parents (every table's `needs`), the lorry's share
of speed (the vehicle's, read), the models' question (quality, with hardware divided out), and the
quality path drawn before any switch (above).

- **Add the new ideas**: 29 of the 42 rungs (13 ride on each use's own idea, which the content has
  since 11 December), each with its year in history's table, its parents as written here and its
  threshold for the island alone.
- **Read the missing rungs the cliffs show** (above): the electric platform truck below the
  fork-lift, the on-line mainframe inside office computing's first rung, and the diesel on two axles
  between the lorry's tyres and its eight-wheeler. Each is written only once its year and its ceiling
  are read.
- **Read what is still unchecked** before `tasks.rungs` is turned on; what rests on each is marked in
  its table. The 29 statements, by the work or the gap:
  - books in a library: Kanefsky and Robey (1980), the hoist; Williams (1987), the tractor's quarter
    and third; Supple (1987) and Ashworth (1986), the seams and retreat faces; Quick and Buchele
    (1978), the combine's crew; Olmstead and Rhode (2008), the self-propelled combine's crew; Cortada
    (1993), the ledger clerks; John (2010), the exchanges; Hounshell (1984), the moving
    line; Noble (1984), numerical control; Barker and Gerhold (1993), the lorry's year in Britain, the
    tyres' spread and the articulated lorry's 1950s; Levinson (2006), the pallet in the war; Mitchell
    (1988), Britain's pig iron; Phelps Brown and Hopkins (1955) and Gilboy (1934), wages about 1750;
  - articles not reached: Jaikumar (1986), flexible systems; Null and Caulfield (2003), the unattended
    works; the hours an acre of wheat after 1970, in the Department of Agriculture's *Changes in Farm
    Production and Efficiency*, which the open copies refused to a reader by machine;
  - gaps no work was found for: the 3 tonnes of the lorry sized; the typewriter's own gain after 1901
    (office machines' rung 1); the electric office beyond typing; the steering's gain beyond the
    overlap; the arm of 1982 against 1990 (the robot's rung 1); a third of a caged cell's cost (the
    robot's rung 3); the combine of the 1980s against 1955 (the rotary combine's ceiling); office
    computing's weighting of equipment and the rest, which is the page's own; the price of pig iron
    about 1750.
- **Every *weak* ceiling again**, before the switch: 28 of the 42 are *weak*, the models' among them.
  A ceiling that moves on reading is changed here, with its reason, before any island is played with
  it.
- **The ways' part of the lorry's speed** is not the ladder's: the game's trunk road gives a motor 1.5
  times a turnpike's speed, history about 2.6 on ordinary roads and 3.6 on a motorway (above, the
  lorry). A motorway, and a source for the trunk road's 0.2, belong to the ways.

## Sources

### Read on 10 December 2026

- American Machinist. "Gaining control over machine tools", and "1970s".
  https://www.americanmachinist.com/features/gaining-control-over-machine-tools
- ASME. Landmark 190, the Hart-Parr tractor. https://www.asme.org
- Atkinson, Ll. and Atkinson, C. W. (1891). "Electric mining-machinery, with special reference to the
  application of electricity to coal-cutting, pumping, and rock-drilling." *Minutes of Proceedings of
  the Institution of Civil Engineers* 104. https://zenodo.org/records/1657108
- AWS (2006). "Announcing Amazon Elastic Compute Cloud (Amazon EC2) – beta", 24 August 2006.
  https://aws.amazon.com/about-aws/whats-new/2006/08/24/announcing-amazon-elastic-compute-cloud-amazon-ec2---beta/
- Barraclough, K. C. (1981). *The development of early steelmaking processes: an essay in the history
  of technology*. PhD thesis, University of Sheffield, vol. 2. https://etheses.whiterose.ac.uk/id/eprint/14433/
- Begg, R. (2023). On FANUC's unattended works. *Machine Design*, 11 July 2023.
  https://machinedesign.com/21269155
- Best, E. L. (1933). *The Change from Manual to Dial Operation in the Telephone Industry*. US
  Women's Bureau, Bulletin 110 (FRASER).
- Bogardus, R. K. and Burt, S. W. (1959). *Loading Out Fruits and Vegetables in Wholesale Warehouses*.
  US Department of Agriculture, Marketing Research Report 282.
  https://archive.org/details/loadingoutfruits282boga
- Brynjolfsson, E., Li, D. and Raymond, L. (2025). "Generative AI at work." *Quarterly Journal of
  Economics* 140(2), 889–942. https://econpapers.repec.org/RePEc:oup:qjecon:v:140:y:2025:i:2:p:889-942.
  Working paper of 2023: https://arxiv.org/abs/2304.11771v1
- Byrne, D. and Corrado, C. (2017). "ICT services and their prices." Finance and Economics
  Discussion Series 2017-015, Federal Reserve Board.
  https://www.federalreserve.gov/econres/feds/files/2017015r1pap.pdf
- Carlsson, B. (1983). "The development and use of machine tools in historical perspective." IUI
  Working Paper 97, the working paper of the article in *Journal of Economic Behavior and
  Organization* 5(1) (1984), 91–114. https://www.ifn.se/media/bsvcjqe0/wp097.pdf
- Census Bureau (2016). "History and the Census: Herman Hollerith and mechanical tabulation."
  https://www.census.gov/about/history/stories/monthly/2016/january-2016.html
- Clark, G. (2005). "The condition of the working-class in England, 1209–2004." Working paper,
  University of California, Davis. https://repec.dss.ucdavis.edu/files/qMVUnneKM138Jijmdz3ciiHF/05-39.pdf
- CLARK Material Handling. Company history. https://www.clarkmheu.com/en/company/history
- CNH. "New Holland celebrates a half century of Twin Rotor combines." https://media.cnh.com
- Computer History Museum. *Revolution*: "Software: putting PCs to work", "Local networks", "Phones
  get smart", "Timesharing as a business". https://www.computerhistory.org/revolution/
- Cottier, B., Snodin, B., Owen, D. and Adamczewski, T. (2025). "LLM inference prices have fallen
  rapidly but unequally across tasks." Epoch AI, 12 March 2025.
  https://epoch.ai/data-insights/llm-inference-price-trends
- Crafts, N. (2003). "Steam as a general purpose technology: a growth accounting perspective." LSE
  Economic History Working Paper 75/03.
  https://www.lse.ac.uk/Economic-History/Assets/Documents/Research/LSTC/wp7503.pdf
- Daimler Truck. "The world's first ever diesel trucks from Benz and Daimler in 1923." Press release.
- Darrow, W. P. (1986). *A Survey of Flexible Manufacturing Systems Implementations*. NBSIR 86-3413,
  National Bureau of Standards. https://nvlpubs.nist.gov/nistpubs/Legacy/IR/nbsir86-3413.pdf
- David, P. A. (1990). "The dynamo and the computer." *American Economic Review* 80(2), 355–361.
  https://www.gwern.net/doc/economics/automation/1990-david.pdf
- Department for Transport. *Domestic Road Freight Statistics, United Kingdom 2016*, table RFS0117.
  https://assets.publishing.service.gov.uk
- Devine, W. D. (1983). "From shafts to wires: historical perspective on electrification." *Journal
  of Economic History* 43(2), 347–372. https://gwern.net/doc/economics/automation/1983-devine.pdf
- Digman, M. and Shinners, K. (2011). "Use automatic steering to avoid mowing the same ground twice."
  University of Wisconsin, Integrated Pest and Crop Management, 26 April 2011.
- DLR. "History of the DLR LWR."
  https://www.dlr.de/en/rm/research/robotic-systems/arms/lwr-iii/history-of-the-dlr-lwr
- Eli, S., Hausman, J. K. and Rhode, P. W. (2025). "The Model T." *Journal of Economic History*
  85(1), 110–151.
- Emberson, L. and Roodman, D. (2026). "The plunging price of thought." Epoch AI, 22 September 2026.
  https://epoch.ai/publications/the-plunging-price-of-thought
- Engler, G. N. (1969). *The Typewriter Industry: The Impact of a Significant Technological
  Innovation*. PhD thesis, University of California, Los Angeles (full text on archive.org).
- Evans, C. (2011). "Steel in Britain before and after Benjamin Huntsman: manufacture and consumption
  in the eighteenth century." In P. Dillmann, L. Hilaire-Pérez and C. Verna (eds), *L'acier en Europe
  avant Bessemer*, 285–298. Toulouse: Presses universitaires du Midi.
  https://books.openedition.org/pumi/37703
- FANUC. Corporate history, and factories. https://www.fanuc.co.jp/en/profile/history/ and
  https://fanuc.co.jp/en/profile/production/factory1.html
- Farm Collector. On Allis-Chalmers' rubber tyres (Nebraska Test 223), the Holt combine, and the
  corn combine's fiftieth year. https://www.farmcollector.com
- Federal Reserve Bank of Minneapolis. Consumer Price Index, 1800–. https://www.minneapolisfed.org
- FRED, Federal Reserve Bank of St Louis. The Bureau of Economic Analysis's price indexes for
  computers and peripheral equipment (B935RG3A086NBEA), software (B985RG3A086NBEA) and GDP
  (A191RD3A086NBEA). https://fred.stlouisfed.org/
- Fujiwara, Kimoto, Shiratsuka and Shirota (2022). VoxEU column of 19 May 2022 on robots'
  quality in Japan, reprinted by RIETI. https://www.rieti.go.jp/en/columns/v01_0183.html
- Galloway, R. L. (1882). *A History of Coal Mining in Great Britain*, 112–115.
  https://geosci.uchicago.edu/~moyer/GEOS24705/Readings/Galloway_fulltext.pdf
- Gemba Academy. A summary of Ohno's account of kanban. https://blog.gembaacademy.com/?p=10936
- GPS World. "The System: celebrating 20 years of GPS." https://www.gpsworld.com
- Grace's Guide. "Sentinel: steam vehicles"; "Mavor and Coulson". https://www.gracesguide.co.uk
- Graetz, G. and Michaels, G. (2018). "Robots at work." *Review of Economics and Statistics* 100(5),
  753–768, doi 10.1162/rest_a_00754; accepted manuscript at
  https://researchonline.lse.ac.uk/id/eprint/87218 ; and IZA Discussion Paper 8938 (2015).
- Gundlach, H., Lynch, J., Mertens, M. and Thompson, N. (2025). "The price of progress: price
  performance and the future of AI." arXiv 2511.23455. https://arxiv.org/abs/2511.23455
- Hansard, at https://api.parliament.uk/historic-hansard/ : HC Deb 28 February 1928 (heavy motor
  vehicles' speed); HC Deb 31 March 1930 (coal-cutting machinery); HC Deb 9 December 1935
  (statistics); HC Deb 11 May 1939; HC Deb 5 February 1951, c159W (mechanical conveyors); HC Deb
  2 March 1953; HC Deb 6 February 1956 (mechanisation); HC Deb 25 February 1957, c123W (output); HC
  Deb 15 February 1960, c75W; HC Deb 20 May 1965, vol. 712, cc291–2W (output per man-shift); HC Deb
  4 July 1967 (output per man-shift); HC Deb 9 April 1970 (Coal Industry Bill); HL Deb 24 February
  1988, vol. 493, col. 1283WA (coal mining statistics); HC Deb 7 November 1988, c19W; HC Deb 11 March
  1993, vol. 220, cc634–5W; and the written answer of 1 February 2001 on lorries of 44 tonnes.
- Hoist magazine (2003). "The history makers", 3 February 2003. https://hoistmagazine.com/?p=5939
- Hyster-Yale. History. https://www.hyster-yale.com/history
- IBM. "The punched card tabulator." https://www.ibm.com/history/punched-card-tabulator
- IEEE Milestone. "SCR/Thyristor, 1957." https://ethw.org/Milestones:SCR/Thyristor,_1957
- IEEE Spectrum. On the Unimate, https://spectrum.ieee.org/unimation-robot ; and on John Deere and
  the birth of precision agriculture.
- International Federation of Robotics. Robot history, https://ifr.org/robot-history ; and its
  position paper on robots that work beside people (2024).
- Jorgenson, D. W. (2001). "Information technology and the U.S. economy." *American Economic Review*
  91(1), 1–32.
- Kanefsky, J. *The Early Engine Database*, continuing Kanefsky and Robey's list; Association for
  Industrial Archaeology. https://industrial-archaeology.org/EarlyEngines/
- King, P. (2016). "The zenith of iron and the transition to mild steel in Great Britain."
  *Historical Metallurgy* 50(2). https://hmsjournal.org/index.php/home/article/download/55/53/53
- Krafcik, J. F. (1988). "Triumph of the lean production system." *Sloan Management Review* 30(1),
  41–52. https://www.lean.org/downloads/MITSloan.pdf
- Living History Farm. "Harvest technology." https://livinghistoryfarm.org/?p=2944
- Lyness, D. J. (1992). "Lorry transport: British experience." In *Heavy Vehicles and Roads:
  Technology, Safety and Policy*. London: Thomas Telford.
- MacDuffie, J. P. and Pil, F. K. (1995). "The International Assembly Plant Study: philosophical and
  methodological issues." In S. Babson (ed.), *Lean Work*. Detroit: Wayne State University Press.
- Manuelli, R. and Seshadri, A. (2014). "Frictionless technology diffusion: the case of tractors."
  *American Economic Review* 104(4).
- McKinnon, A., Ge, Y. and McClelland, D. (2004). *Assessment of the Opportunities for Rationalising
  Road Freight Transport*. Heriot-Watt University.
- Monoist (2024). A history of computer numerical control, part 2.
  https://monoist.itmedia.co.jp/mn/articles/2411/04/news001_4.html
- Motor Sport. "The diesel background" (January 1974); a letter on buses' fuel (July 1945).
- Munro, J. Lecture notes on population and on iron, University of Toronto.
  https://www.economics.utoronto.ca/munro5/09ironrv.pdf
- NASA Spinoff (2006). On AutoFarm's steering. https://spinoff.nasa.gov/node/10472
- National Coal Mining Museum. "BJD Anderton longwall shearer."
  https://www.ncm.org.uk/collections/bjd-anderton-longwall-shearer/
- National Records of Scotland. The 1851 census, a research guide.
  https://www.nrscotland.gov.uk/learning-and-events/research-guides/1851-census
- NIST (2021). Horst, J., Marvel, J. and Messina, E. AMS 100-41.
  https://nvlpubs.nist.gov/nistpubs/ams/NIST.AMS.100-41.pdf
- Nordhaus, W. D. (2007). "Two centuries of productivity growth in computing." *Journal of Economic
  History* 67(1), 128–159.
- Oerlemans, A. *Production Planning for Flexible Manufacturing Systems*. Thesis, UNU-MERIT.
  https://www.unu-merit.nl/training/theses/oerlemans_alwin.pdf
- Olmstead, A. L. and Rhode, P. W. (2001). "Reshaping the landscape: the impact and diffusion of the
  tractor in American agriculture, 1910–1960." *Journal of Economic History* 61(3), 663–698.
- Pallet Enterprise (2002). "Another sneak attack: war heralded pallet in industry."
  https://palletenterprise.com/?p=4374
- Price, D. A. (2019). "Economic history." *Econ Focus*, fourth quarter, Federal Reserve Bank of
  Richmond. https://www.richmondfed.org
- Pugh, E. W. and Heide, L. "Early punched card equipment, 1880–1951." ETHW. https://ethw.org
- Rodrigue, J.-P. *The Geography of Transport Systems*: "Ideal-X, first containership, 1956".
  https://transportgeography.org
- Rybczynski, W. (2006). "Shipping news." *New York Review of Books*, 10 August 2006, a review of
  Levinson (2006).
- Science Museum Group. "Roof support", Y2002.19.25.
  https://collection.sciencemuseumgroup.org.uk/objects/co8412085/roof-support
- Shaw-Taylor, L. (2026). "The fundamental importance of the steam engine to the Industrial
  Revolution." Cambridge Working Papers in Economic and Social History.
- Short, S. D. (1986). "Measuring agricultural labor hours." Economic Research Service, paper for the
  American Agricultural Economics Association.
- Stephenson, J. (2016). LSE Economic History Working Paper 231.
  https://www.lse.ac.uk/asset-library/information/wp231.pdf
- The Henry Ford. Artifacts 156612 (the magneto line), 578512 (the Cleveland engine plant) and
  183434 (the Unimate); "What does a combine combine?"; "Innovation icon: 1938 Massey-Harris
  combine Model 20". https://www.thehenryford.org
- Toyota. *75 Years of Toyota*. https://www.toyota-global.com
- Tractordata. Wagner; Steiger No. 1. https://www.tractordata.com
- trans.info. "History of transport", part 33. Tyre Press (2007), "90th anniversary of Wingfoot
  Express run".
- Universal Robots. "The history behind collaborative robots (cobots)."
  https://www.universal-robots.com/news-and-media/news-center/the-history-behind-collaborative-robots-cobots/
- US Bureau of the Census (1975). *Historical Statistics of the United States, Colonial Times to
  1970*, chapter K, series K 445–485.
  https://www2.census.gov/library/publications/1975/compendia/hist_stats_colonial-1970/hist_stats_colonial-1970p1-chK.pdf
  The Millennial edition's table Da1143–1171, "Labor hours per unit of production and related
  factors, by commodity: 1800–1986" (Carter and others, eds, 2006), was found but its values were
  not reached. https://hsus.cambridge.org/HSUSWeb/toc/treeTablePathIdDa1143-1171.html
- US Department of Agriculture, Economic Research Service (1964). Statistical Bulletin 346, table 2.
- US Department of Energy, Hydraulic Institute and Europump (2004). *Variable Speed Pumping: A Guide
  to Successful Applications, Executive Summary*. DOE/GO-102004-1913.
  https://www.energy.gov/sites/prod/files/2014/05/f16/variable_speed_pumping.pdf
- Wheatley Hill. Pit bulletin 11. https://www.wheatleyhill.com
- White, W. J. (2008). "Economic history of tractors in the United States." EH.Net Encyclopedia.
  https://eh.net
- Wikipedia, read on 10 December 2026: "Anderton Shearer Loader", "Arithmometer", "Astley Green
  Colliery", "Bessemer process", "ChatGPT", "Combine harvester", "Comptometer", "Daimler Motor
  Lastwagen", "DeLaval", "Demographic history of Scotland", "Elliot Colliery Steam Winding Engine",
  "Ferguson-Brown Company", "Ford Model T", "GPT-3", "GWR Container", "History of numerical
  control", "History of the World Wide Web", "IBM Electric", "John Froelich", "LEO (computer)",
  "Meco-Moore Cutter Loader", "OpenAI o1", "Road speed limits in the United Kingdom", "Scammell",
  "Sholes and Glidden typewriter", "Steiger Tractor", "Strowger switch", "Typewriter", "VisiCalc",
  "1851 United Kingdom census". https://en.wikipedia.org
- legislation.gov.uk. Road Traffic Act 1930, as enacted, First Schedule.
  https://www.legislation.gov.uk

### Read on 14 December 2026

Some pages refuse to be read by a machine. Where the figure was taken from the search engine's own
text of such a page, the entry says so.

- Commercial Motor, the archive (https://archive.commercialmotor.com), in the search engine's text:
  "AEC introduces an eight wheeler", 16 February 1934; a test of a Maudslay six-tonner, 16 March 1934;
  "44: worth the weight?", 1 February 2001.
- GEA. "GEA Westfalia 100 year anniversary."
  https://www.gea.com/en/stories/gea-westfalia-100-year-anniversary/
- Hansard, at https://api.parliament.uk/historic-hansard/ : HC Deb 16 March 1932, cc288–90W (motor
  vehicles' weight); HC Deb 2 July 1951, cc173–4W (vehicles' maximum laden weight); HC Deb 7 July
  1958, cc3–4 (coal mines, roof supports).
- National Coal Mining Museum. On Richard Sutcliffe's belt conveyor. https://www.ncm.org.uk/?p=4588
- Techniques de l'Ingénieur. "Control and regulation of rolling mills", D5345, in the search engine's
  text of its open page. https://www.techniques-ingenieur.fr
- The game's own code, for the lorry's share of speed: `transport.rs` (`ROAD_MULT`), `lorry.rs`
  (`road_mult`, `SURFACE`), `highways.rs` (`trunk_mult`, `TRUNK_MULT`), `courses.rs`.

### Cited, and not opened

Each of these exists as cited, by its catalogue record or a review, unless said otherwise; what the
page takes from it alone is marked *unchecked*.

- Ashworth, W. (1986). *The History of the British Coal Industry*, vol. 5: *1946–1982, The
  Nationalized Industry*. Oxford: Clarendon Press.
- Barker, T. C. and Gerhold, D. (1993). *The Rise and Rise of Road Transport, 1700–1990*. London:
  Macmillan. A short survey of 87 pages in its later printing.
- Barraclough, K. C. (1984). *Steelmaking before Bessemer*, 2 vols. London: The Metals Society.
- Bose, B. K. (2009). "Power electronics and motor drives: recent progress and perspective." *IEEE
  Transactions on Industrial Electronics* 56(2), 581–588. Its abstract only.
- Bright, J. R. (1967), Crocker (1901), Gebhardt and Hatzold (1974), Kanefsky (1979) and Winterbottom
  (1907): read only as cited by Carlsson, Devine and Crafts.
- Colliery Guardian (1915), on W. C. Blackett's face conveyor patented in 1902: only in the search
  engine's text of a scan whose host refused the reader.
- Campbell-Kelly, M. and Aspray, W. (1996; second edition 2004). *Computer: A History of the
  Information Machine*. The web came into the second edition.
- Cortada, J. W. (1993). *Before the Computer: IBM, NCR, Burroughs and Remington Rand and the
  Industry They Created, 1865–1956*. Princeton University Press.
- Ferry, G. (2003). *A Computer Called LEO*. London: Fourth Estate.
- Gilboy, E. W. (1934). *Wages in Eighteenth Century England*. Harvard University Press.
- Hounshell, D. A. (1984). *From the American System to Mass Production, 1800–1932*. Johns Hopkins
  University Press.
- International Federation of Robotics (2006). *World Robotics 2006*, chapter III and annex C.
- Jaikumar, R. (1986). "Postindustrial manufacturing." *Harvard Business Review* 64(6), 69–76.
- John, R. R. (2010). *Network Nation: Inventing American Telecommunications*. Harvard University
  Press.
- Kanefsky, J. and Robey, J. (1980). "Steam engines in 18th-century Britain: a quantitative
  assessment." *Technology and Culture* 21(2), 161–186.
- Levinson, M. (2006). *The Box: How the Shipping Container Made the World Smaller and the World
  Economy Bigger*. Princeton University Press. Read through Rybczynski's review.
- Mining Monthly. "Wanted: info on world's first support", on a powered support installed at Ormonde
  colliery in 1954. Refused the reader.
- Mitchell, B. R. (1988). *British Historical Statistics*. Cambridge University Press.
- Noble, D. F. (1984). *Forces of Production: A Social History of Industrial Automation*. New York:
  Knopf.
- Null, C. and Caulfield, B. (2003). "Fade to black." *Business 2.0*, 1 June 2003.
- Ohno, T. (1988). *Toyota Production System: Beyond Large-Scale Production*. Productivity Press.
- Olmstead, A. L. and Rhode, P. W. (2008). *Creating Abundance: Biological Innovation and American
  Agricultural Development*. Cambridge University Press.
- Phelps Brown, E. H. and Hopkins, S. V. (1955). "Seven centuries of building wages." *Economica*
  22(87).
- Quick, G. R. and Buchele, W. F. (1978). *The Grain Harvesters*. St Joseph, Michigan: American
  Society of Agricultural Engineers.
- Riden, P. (1977). "The output of the British iron industry before 1870." *Economic History Review*,
  second series, 30, 442–459. Its averages read in Munro.
- Supple, B. (1987). *The History of the British Coal Industry*, vol. 4: *1913–1946, The Political
  Economy of Decline*. Oxford: Clarendon Press.
- von Tunzelmann, G. N. (1978). *Steam Power and British Industrialization to 1860*. Oxford:
  Clarendon Press.
- Williams, R. C. (1987). *Fordson, Farmall, and Poppin' Johnny: A History of the Farm Tractor and
  Its Impact on America*. University of Illinois Press.
- Womack, J. P., Jones, D. T. and Roos, D. (1990). *The Machine That Changed the World*. New York:
  Rawson Associates.
- Yates, J. (1989). *Control through Communication: The Rise of System in American Management*.
  Baltimore: Johns Hopkins University Press.
