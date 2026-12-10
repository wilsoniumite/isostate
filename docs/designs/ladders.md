# The ladders: each machine's generations, with their sources

Written on 10 December 2026, for stage 3 of step 4 of the order of work toward a stable core
(knowledge and the clock; `docs/BACKLOG.md`). Nothing is built from it yet. It is the content
stage 3 reads, written before any code and before any island is played with it, so that no
number on it can have been chosen to make the game's results come out.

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
  Where the content's tree already gives an idea a year that differs from history's, both are given.
- The ladder stops where history stops. Rungs after about 2025 are a scenario for the run to 2050
  and are not written here, with one exception named under models.
- **How sure**, in the last column of each table: *good* where the ceiling is read from a measured
  series of productivity; *fair* where it is read from a measure one step from the task (a price
  index, a lawful load and speed, a series that also counts other machines); *weak* where no series
  was found and the number is reasoned. Every source below was read from memory unless marked
  *checked*; page numbers were not taken, and the builder of stage 3 reads each before entering it.

**Ideas.** Each rung is an idea with a year in `data/abroad.toml`, as the verdict of step 4 has it.
Where an idea of the tree fits it is named in `code`. Most later generations have no idea in the
content yet, and are marked *new*: stage 3 adds them to the tree as ideas, each with its parents
(`needs`) from history.

## The ladders

### The hoist (hauls in the works and the pits; a stand-in, played only without the content after 1900)

The content says plainly that the hoist is a stand-in: found from 1901 by design for history's
1850, and replaced by the electric drive and the cutter wherever the content after 1900 is laid,
which is always under the game's rules. It is sized on a steam hoist at the prices of 1900.

| rung | name | first used | idea | ceiling | year from | ceiling from | how sure |
|---|---|---|---|---|---|---|---|
| 1 | the steam winding engine and crane | 1784 | `engine_works` | 1.0 | Kanefsky and Robey (1980): Boulton and Watt's rotative engines winding at collieries from the 1780s | von Tunzelmann (1978): the steam engine's great gains in coal a horsepower-hour (from about 30 lb to 2 to 3) came before 1900, so they are in the hoist as sized; steam winding after 1900 was replaced, not bettered (the electric winder, a use of its own here) | fair |

One rung, with no lift. Today's `pace` takes the hoist from 1 to its cap of 8 over seventy years;
history gives a steam hoist of 1900 nothing like that after 1900.

### The electric drive (hauls in the works)

Sized in 1894 to 1901 on motors turning the line shafts. Its tasks are the works' hauling: turning
shafts, lifting, carrying within the works.

| rung | name | first used | idea | ceiling | year from | ceiling from | how sure |
|---|---|---|---|---|---|---|---|
| 1 | group drive: a motor to a line shaft | 1890 | `electrical_works` | 1.2 | Devine (1983), the first electric drives in American mills in the late 1880s and 1890s | Devine (1983): a motor to each group of shafts cut the friction of long shafting, one of the largest losses of the steam-driven mill | weak |
| 2 | unit drive: a motor to each machine, and the electric overhead crane | 1900 | *new* | 1.5 | Devine (1983): unit drive from about 1900, the common form by the 1920s | Devine (1983) and David (1990): the gain in hauling itself is in power lost to shafting, a third to a half; the far larger gain in layout belongs to the works, not to this use | weak |
| 3 | the fork-lift truck and the pallet | 1920 | *new* | 3.0 | trade histories of the lift truck (the industrial tractor of 1917, forks by the early 1920s); Levinson (2006) on the pallet and fork-lift's spread in the war | Levinson (2006): handling by unit loads on pallets in place of piece by piece; no series of hours a ton moved within a works was found | weak |
| 4 | the solid-state variable-speed drive | 1965 | *new* | 4.0 | Bose (2009): the thyristor (1957) in industrial drives from the 1960s | Bose (2009): drives that match speed to load save a fifth to a half of the electricity of fans, pumps and conveyors; electricity is about three tenths of a unit's cost here | weak |

### The tractor (hauls on the farms, the pastures and the woods)

Sized on a petrol or paraffin tractor of about 1915: ploughing, carting the crop, dragging timber.
The measure is field work a driver-hour for the same plant: the width of the implement times the
speed it is drawn at, read against the labour-hours an acre of wheat took, which counts the combine
too and so is an upper bound for the tractor's part.

| rung | name | first used | idea | ceiling | year from | ceiling from | how sure |
|---|---|---|---|---|---|---|---|
| 1 | the petrol or paraffin tractor | 1902 | `motor_vehicle` | 1.3 | Williams (1987): Hart-Parr's tractors sold from 1902; the Fordson from 1917 | Olmstead and Rhode (2001): the tractors of the 1920s did more work for less money than those of 1915 to 1920 (the Fordson's price, the general-purpose row-crop tractor of 1924) | fair |
| 2 | pneumatic tyres and the power take-off | 1932 | *new* | 1.8 | Williams (1987): rubber tyres on tractors from 1932, the power take-off from 1918 to 1922 | Williams (1987): rubber tyres gave a quarter more work for the fuel and a road speed for carting | fair |
| 3 | the three-point hitch and hydraulics | 1936 | *new* | 2.5 | Williams (1987): Ferguson's linkage on the Ferguson-Brown of 1936 and the Ford 9N of 1939 | Williams (1987): a light tractor drew what a heavy one had, so plant a unit of work fell by about a third | fair |
| 4 | the large diesel and four-wheel-drive tractor | 1957 | *new* | 4.5 | Williams (1987): four-wheel-drive tractors built through the 1950s, Steiger's first in 1957 | *Historical Statistics of the United States*, table Da1143–1171: labour-hours an acre of wheat fell by about three quarters from the late 1930s to the late 1970s, tractor and combine together; the tractor's part is taken as a little under half that fall in hours, and plant a unit of work fell with size | fair |
| 5 | steering by satellite | 2002 | *new* | 5.0 | the first steering systems sold in 2002, after the satellite system was whole in 1995 | trials of auto-steer: a tenth less overlap and idle running | weak |

### The cutter (hauls at the quarries, the clay pits and the mines)

Sized on the electric coal-cutter and conveyor of about 1920. The measure is British coal's output
per man-shift, overall, from the Hansard answers and the coal industry's histories. It counts every
hour in a colliery, and the seams worked got thinner and deeper, so it is if anything an
understatement of the machines' own gain.

| rung | name | first used | idea | ceiling | year from | ceiling from | how sure |
|---|---|---|---|---|---|---|---|
| 1 | the electric chain coal-cutter | 1890 | `electrical_works` | 1.0 | Supple (1987): electric cutters in British pits from the 1890s; 8 per cent of coal cut by machine in 1913 | Supple (1987): output per man-shift hardly moved from 1913 to the 1920s | good |
| 2 | the face conveyor | 1902 | *new* | 1.2 | Supple (1987): face conveyors from the 1900s, carrying about half the coal by 1938 | output per man-shift 23.0 cwt in 1938 (Hansard, HC Deb 20 May 1965; *checked*), about 1.17 tonnes, against about 1.0 before 1914 (Supple 1987) | good |
| 3 | the power loader (the shearer-loader) | 1952 | *new* | 2.0 | Ashworth (1986): the Anderton shearer-loader of 1952 | output per man-shift 1.86 t in 1966–67 and 2.21 t in 1969–70 (Hansard, HL Deb 24 February 1988; *checked*): 1.9 times 1938 | good |
| 4 | powered roof supports and the heavy-duty retreat face | 1960 | *new* | 3.0 | Ashworth (1986): self-advancing supports from the late 1950s, retreat faces from the 1970s | output per man-shift 2.43 t in 1983–84 and 3.29 t in 1986–87 (Hansard 1988; *checked*): 2.8 times 1938. It rose further to the early 1990s; that is not read here | good |

The quarries and clay pits share the use. Their excavators and dumpers may well have gained more
than the coal face. No series was found, so the pit's ladder stands for them.

### The combine (tends on the farms and the pastures)

Sized on a tractor-drawn combine and the milking machine of about 1935: reaping, threshing, milking.
The measure is grain harvested a machine-hour for the same cost, and labour-hours an acre.

| rung | name | first used | idea | ceiling | year from | ceiling from | how sure |
|---|---|---|---|---|---|---|---|
| 1 | the drawn combine and the bucket milker | 1835 | `motor_vehicle` | 1.3 | Quick and Buchele (1978): Moore and Hascall's combine in Michigan, 1835; drawn by tractors from the 1920s | Quick and Buchele (1978): the small combine of the 1930s on rubber tyres, worked by two where the threshing ring took a dozen | fair |
| 2 | the self-propelled combine | 1938 | *new* | 2.2 | Quick and Buchele (1978): Massey-Harris's self-propelled machine of 1938 | Olmstead and Rhode (2008); *Historical Statistics*, Da1143–1171: one man where two or three had worked; labour-hours an acre of wheat about halved from the late 1930s to the mid 1950s | fair |
| 3 | the corn head and the pipeline milker | 1954 | *new* | 3.2 | Quick and Buchele (1978): the corn head in the 1950s; the pipeline milker and bulk tank of the same decade | *Historical Statistics*, Da1143–1171: labour an acre of wheat and of maize fell by about a third more to the late 1960s | fair |
| 4 | the rotary combine | 1977 | *new* | 5.0 | Quick and Buchele (1978) and the makers: International Harvester's axial-flow machine of 1977 | *Historical Statistics*, Da1143–1171, to 1986; a combine of the 1980s threshed several times the grain an hour of one of 1955, at about three times the cost | fair |

The robot reaches the milking and the field's tending under `tasks.tending_wide`, with its own
ladder; the combine's does not count the milking robot.

### Office machines (the easiest quarter of clerking in the works)

Sized on the typewriter, the adding machine and the telephone exchange of 1901. Only the easy
quarter of clerking is theirs (`reach = 0.25`); the measure is clerks' hours a task, for which no
series was found.

| rung | name | first used | idea | ceiling | year from | ceiling from | how sure |
|---|---|---|---|---|---|---|---|
| 1 | the typewriter, the adding machine and the telephone | 1874 | `offices` | 1.0 | Yates (1989); Cortada (1993): Remington's typewriter of 1874, the key-driven adding machine of 1887 | already in the machine as sized | fair |
| 2 | punched-card accounting | 1890 | *new* | 1.5 | Campbell-Kelly and Aspray (1996): Hollerith's machines at the American census of 1890, in railway and insurance offices from the 1900s | Cortada (1993): firms bought card machines where they did the work of a room of ledger clerks; no series of hours | weak |
| 3 | the automatic exchange and the electric office | 1935 | *new* | 2.0 | John (2010): automatic exchanges common from the 1920s; Cortada (1993): IBM's electric typewriter of 1935 | Cortada (1993); John (2010): calls switched with no operator; typing a little faster and longer with less effort | weak |

### Office computing (clerking in the works, from the easiest task)

Sized on the stored-program computer of 1960. Its measure is the price of computing equipment and
the programs it runs, with its quality held fixed, from the national accounts: Jorgenson (2001)
reads computers' constant-quality prices falling about 15 per cent a year to 1995 and about twice
that after; software and communications fell far less. A unit of office computing is part
equipment and part everything else, so the bundle is taken to fall by about a twelfth a year to
1995 and a sixth for a decade after. That is a measure of what a unit of computing costs, not of
how many clerks' tasks it takes, and Nordhaus (2007) shows how far apart the two can lie; hence
*fair* at best.

| rung | name | first used | idea | ceiling | year from | ceiling from | how sure |
|---|---|---|---|---|---|---|---|
| 1 | the computer room: batch and then on-line mainframes | 1951 | *new* | 6 | Ferry (2003): LEO at J. Lyons, 1951; Campbell-Kelly and Aspray (1996) | the bundle at a twelfth a year from 1960 to 1981 | fair |
| 2 | the desk: the personal computer and the spreadsheet | 1981 | *new* | 20 | Campbell-Kelly and Aspray (1996): VisiCalc 1979, the IBM PC 1981 | the bundle at a twelfth a year to 1995 | fair |
| 3 | the network: machines joined, and the web | 1995 | *new* | 100 | Campbell-Kelly and Aspray (1996): the web in trade from about 1995 | Jorgenson (2001): computers' prices falling twice as fast after 1995; the bundle at a sixth a year to 2005 | fair |
| 4 | everywhere: the phone, and computing rented by the hour | 2007 | *new* | 300 | the iPhone (2007); computing rented by the hour from 2006 | the bundle at about a tenth a year to the late 2010s | weak |

The step's verdict asks that routing lorries by computer waits on networked computing: rung 3 here
is the parent of the lorry's rung 6.

### Models (judging, from 2022)

Sized on the rented model of 2022. The only measure there is: the price of a model's output at a
fixed level of performance on a benchmark, read by Epoch AI (2025, *checked*). It fell by between
9 and 900 times a year, depending on the benchmark, from 2023. A fall in the price of a benchmark's
score is not judging work done, and the people who measured work with a model by their side found
gains of 14 per cent in tasks done an hour (Brynjolfsson, Li and Raymond, 2025). So the ceilings
below are what the price measure says, taken at its slowest, and they are *the least sure numbers
on this page*.

| rung | name | first used | idea | ceiling | year from | ceiling from | how sure |
|---|---|---|---|---|---|---|---|
| 1 | the chat model | 2022 | *new* | 50 | public use from November 2022 | Epoch AI (2025): at the slowest benchmark, 9 times a year for the 1.8 years to the next generation | weak |
| 2 | the reasoning model | 2024 | *new* | 300 | September 2024 | Epoch AI's later reading (2025): the fall slowing to about 4.7 times a year, so about six times again by the end of 2025 | weak |

Today's models grow 8 per cent a year to 2050. The question these numbers raise is not which is
right, but whether a model's price at a fixed score belongs in a use's quality at all; that is the
run to 2050's question, and the 2050 design's, before stage 3 enters these two rungs.

### The moving line (the easier 0.35 of tending in the works; behind `tasks.tending`, off)

Sized on the conveyor and the timed task, 1913 to 1915.

| rung | name | first used | idea | ceiling | year from | ceiling from | how sure |
|---|---|---|---|---|---|---|---|
| 1 | the moving assembly line | 1913 | `moving_line` | 2.0 | Hounshell (1984): Highland Park, 1913 | Hounshell (1984): the Model T's price about halved in money from 1913 to 1925 while prices in general rose by about two thirds, a real fall of about three times; the scale of the works and its plant share it with the line, whose part is taken as 2 | fair |
| 2 | the lean line | 1962 | *new* | 3.0 | Ohno (1988): Toyota's system through its plants by the early 1960s | Krafcik (1988); Womack, Jones and Roos (1990): 16.8 assembly hours a car in Japan's plants against 25.1 in America's, about 1.5 times | good |

### The automatic machine (0.7 of tending; behind `tasks.tending`, off)

Sized on the transfer line and the machine tool set by punched tape, 1952 to 1958.

| rung | name | first used | idea | ceiling | year from | ceiling from | how sure |
|---|---|---|---|---|---|---|---|
| 1 | the transfer line and numerical control | 1952 | `automatic_machine` | 1.0 | Noble (1984): the numerically controlled mill shown in 1952; Ford's Cleveland engine plant of 1951 | already in the machine as sized | fair |
| 2 | computer numerical control | 1970 | *new* | 2.5 | Carlsson (1984): machines with their own computer from about 1970 | Carlsson (1984): a computer-controlled tool cuts metal two to four times the hours a shift of a manual one | weak |
| 3 | the flexible cell, run between shifts unattended | 1980 | *new* | 5.0 | Jaikumar (1986): flexible manufacturing systems in Japan and America in the early 1980s | Jaikumar (1986): Japan's cells ran a night shift with nobody on the floor; parts a worker a year twice and more those of the cells before them | weak |

### The robot (0.9 of tending; behind `tasks.tending`, off)

Sized on the electric arm of about 1982.

| rung | name | first used | idea | ceiling | year from | ceiling from | how sure |
|---|---|---|---|---|---|---|---|
| 1 | the industrial arm | 1961 | `industrial_robot` | 1.0 | the Unimate at General Motors in 1961; ASEA's electric arm of 1974. The content's idea has 1982 | already in the machine as sized | fair |
| 2 | the cheaper, faster arm of the 1990s | 1990 | *new* | 5.0 | Graetz and Michaels (2018) | Graetz and Michaels (2018; *checked*): robots' prices, held at fixed quality, fell to about a fifth of their 1990 level by 2005 | good |
| 3 | the arm that works beside people, and sees | 2008 | *new* | 10.0 | the first collaborative arm sold in 2008 | makers' prices: an arm with no cage around it, at about a third of a caged cell's cost; no measured series | weak |

### The line that runs itself (the whole of tending; behind `tasks.tending`, off)

The content places it in 2035. History has it earlier.

| rung | name | first used | idea | ceiling | year from | ceiling from | how sure |
|---|---|---|---|---|---|---|---|
| 1 | the works with its lights out | 2001 | `lights_out_line` | 1.0 | FANUC's works at Oshino, where robots have built robots unattended for weeks at a time since about 2001, as reported in the trade press | already in the machine as sized | weak |

Its later rungs are the 2050 scenario's.

### The lorry (the carters' hauling)

Sized on a lorry of 1925 carrying 3 tonnes at 20 km/h (`data/tasks.toml`). The measure is tonne-km
a vehicle-hour: the load a lorry might lawfully carry times the speed it might lawfully go, from
Britain's rules on lorries' weights and speeds. A larger lorry costs more, so this is an upper
bound on the fall in the cost of a tonne-km; but the diesel's fuel saving is not in it. **Part of
the speed is the road's**, and the game's roads have their own speed: stage 3 should take only the
vehicle's share of the speed, which this page does not measure, and the ceilings below are given with
the whole of it, so that the choice is made in the open.

| rung | name | first used | idea | ceiling | year from | ceiling from | how sure |
|---|---|---|---|---|---|---|---|
| 1 | the petrol lorry on solid tyres | 1896 | `motor_vehicle` | 1.5 | Daimler's lorry of 1896; in British trade by about 1905, the content's year (Barker and Gerhold 1993) | Barker and Gerhold (1993): loads of 4 to 5 tonnes on solid tyres by the early 1920s, still held to about 20 km/h | fair |
| 2 | pneumatic tyres | 1917 | *new* | 3.0 | Barker and Gerhold (1993): pneumatic tyres on heavy lorries through the 1920s, after American trials of 1917 | the Road Traffic Act 1930: 20 mph (32 km/h) for heavy lorries; about 6 tonnes a load | fair |
| 3 | the diesel eight-wheeler | 1924 | *new* | 8.0 | the first diesel lorries, 1923 to 1924 in Germany; British eight-wheelers from the early 1930s | Barker and Gerhold (1993): 14 to 15 tonnes on an eight-wheeler at 20 mph, the diesel about half the fuel a tonne-km of the petrol engine | fair |
| 4 | the heavy articulated lorry | 1950 | *new* | 20 | Barker and Gerhold (1993): the articulated lorry the main heavy lorry in Britain from the 1950s; a weight of 32 tonnes from 1964 | about 20 tonnes at 70 km/h in the mid 1960s, as `data/tasks.toml` reckons the lorry already | fair |
| 5 | the container | 1956 | *new* | 30 | Levinson (2006): McLean's Ideal X, 1956 | Levinson (2006): loading loose cargo about 36 times the cost a ton of loading a box; loading is a part, not the whole, of carting's hauling, taken here as a third | fair |
| 6 | the 44-tonne lorry, routed by computer | 1983 | *new* | 50 | the Department for Transport's weights: 38 tonnes from 1983, 44 from 2001; satellite navigation whole from 1995 | 29 tonnes a load against 20, at about 90 km/h, and less empty running (the Department for Transport's survey of road goods: about a third of lorry-km empty in the 1970s, about a quarter by the 2000s); parent: office computing's rung 3 | fair |

## The ladders against today's game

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
*today / ladder*; ** marks a cell where one is more than one and a half times the other.

**Landfall**, where the uses come by sea within a few years of history's year (finds of islands 1
to 8 lie within three years of each other):

| use | found | 1925 | 1950 | 1975 | 2000 | 2025 | 2050 |
|---|---|---|---|---|---|---|---|
| hoist | 1906 | 1.8 / 1.0 ** | 3.7 / 1.0 ** | 7.7 / 1.0 ** | 8.0 / 1.0 ** | 8.0 / 1.0 ** | 8.0 / 1.0 ** |
| electric drive | 1902 | 2.0 / 1.5 | 4.1 / 3.0 | 8.0 / 3.0 ** | 8.0 / 4.0 ** | 8.0 / 4.0 ** | 8.0 / 4.0 ** |
| tractor | 1920 | 1.2 / 1.3 | 3.2 / 1.3 ** | 6.0 / 2.5 ** | 6.0 / 4.5 | 6.0 / 5.0 | 6.0 / 5.0 |
| cutter | 1925 | 1.0 / 1.2 | 2.1 / 1.2 ** | 4.4 / 2.0 ** | 6.0 / 3.0 ** | 6.0 / 3.0 ** | 6.0 / 3.0 ** |
| combine | 1940 | - | 1.5 / 1.3 | 3.9 / 3.2 | 6.0 / 5.0 | 6.0 / 5.0 | 6.0 / 5.0 |
| office machines | 1901 | 1.6 / 1.5 | 2.0 / 1.5 | 2.0 / 2.0 | 2.0 / 2.0 | 2.0 / 2.0 | 2.0 / 2.0 |
| office computing | 1960 | - | - | 2.1 / 6.0 ** | 7.0 / 6.0 | 24 / 100 ** | 81 / 300 ** |
| models | 2022 | - | - | - | - | 1.3 / 1.0 | 8.6 / 300 ** |
| moving line (off) | 1918 | 1.2 / 1.0 | 2.6 / 2.0 | 4.0 / 2.0 ** | 4.0 / 3.0 | 4.0 / 3.0 | 4.0 / 3.0 |
| automatic machine (off) | 1963 | - | - | 1.6 / 1.0 ** | 4.3 / 5.0 | 10 / 5.0 ** | 10 / 5.0 ** |
| robot (off) | 1987 | - | - | - | 1.9 / 1.0 ** | 6.4 / 5.0 | 22 / 10 ** |
| line that runs itself (off) | 2040 | - | - | - | - | - | 2.2 / 1.0 ** |
| lorry | 1915 | 2.4 / 1.5 ** | 20 / 8.0 ** | 50 / 20 ** | 50 / 30 ** | 50 / 50 | 50 / 50 |

**The settled island**, which finds the uses on its own make, later and further apart (the lorry
in 1937 to 1992 and never on two islands of eight; office computing in 1960 to 1982). The tending
machines are as above.

| use | found | 1925 | 1950 | 1975 | 2000 | 2025 | 2050 |
|---|---|---|---|---|---|---|---|
| hoist | 1917 | 1.3 / 1.0 | 2.7 / 1.0 ** | 5.6 / 1.0 ** | 8.0 / 1.0 ** | 8.0 / 1.0 ** | 8.0 / 1.0 ** |
| electric drive | 1922 | 1.1 / 1.5 | 2.3 / 3.0 | 4.8 / 3.0 ** | 8.0 / 4.0 ** | 8.0 / 4.0 ** | 8.0 / 4.0 ** |
| tractor | 1956 | - | - | 2.1 / 2.5 | 5.6 / 4.5 | 6.0 / 5.0 | 6.0 / 5.0 |
| cutter | 1950 | - | 1.0 / 1.2 | 2.1 / 2.0 | 4.4 / 3.0 | 6.0 / 3.0 ** | 6.0 / 3.0 ** |
| combine | 1970 | - | - | 1.2 / 3.2 ** | 3.2 / 5.0 ** | 6.0 / 5.0 | 6.0 / 5.0 |
| office machines | 1922 | 1.1 / 1.5 | 1.7 / 1.5 | 2.0 / 2.0 | 2.0 / 2.0 | 2.0 / 2.0 | 2.0 / 2.0 |
| office computing | 1974 | - | - | 1.1 / 6.0 ** | 3.6 / 6.0 ** | 12 / 100 ** | 41 / 300 ** |
| models | 2022 | - | - | - | - | 1.3 / 1.0 | 8.6 / 300 ** |
| lorry | 1962 | - | - | 3.1 / 20 ** | 26 / 30 | 50 / 50 | 50 / 50 |

On the settled island the two forms part in a way the landfall table does not show. Today a use
found late starts at 1, as if the island had to live through the machine's whole history again.
Under the ladders a town knows the world's rungs as they come by sea, so a use found late arrives
near the world's ceiling (the combine of 1975 at 3.2, not 1.2). That is nearer what a latecomer got:
the countries that took up the tractor after 1945 bought the tractor of 1945, not the Fordson.

### Where they differ by more than half, and which is nearer history

- **Models** (2050: 8.6 today against 300). The widest gap on the page, and the least sure side of
  it. The ladder reads Epoch AI's measured price of a fixed benchmark score; today's 8 per cent a
  year has no source but the run to 2050's design. If the price of a score is the quality of a unit
  of judging, the ladder is nearer, by far; if it is not, neither is measured. This is the question
  the 2050 design must answer before stage 3 enters the two rungs.
- **The hoist** (8 against 1 from about 1975). The ladder is nearer: steam winding and lifting were
  replaced after 1900, not bettered eightfold. It is a stand-in the game's content never plays, so
  the gap moves nothing.
- **Office computing** (1975: 2.1 against 6; 2025: 24 against 100). The ladder is nearer, on the
  national accounts' prices of computing: today's 5 per cent a year is far below the fall of a
  twelfth to a sixth a year that equipment and programs together showed. It is the use whose ladder
  most raises quality.
- **The lorry** (1950: 20 against 8; 1975: 50 against 20). The ladder is nearer. Today's 9 per cent
  a year was read from 1925 to 1965 (`data/tasks.toml`), but from a find of 1915 it reaches 50 by
  1960, where Britain's lawful loads and speeds give about 8 in 1950 (20 mph and 14 tonnes, the limit
  until 1957) and 30 to 50 only from the 1980s. On the landfall table the lorry is more than twice
  too good for fifty years.
- **The cutter** (6 against 3 from 2000; 2 times from 1950). The ladder is nearer: British coal's
  output per man-shift was 1.17 tonnes in 1938 and 3.29 in 1986–87, under three times in fifty
  years, where today's rule gives six times by 1985.
- **The electric drive** (8 against 3 to 4 from 1975). Neither side is measured: the ladder's ceilings
  are reasoned (*weak*), today's cap has no source. The gain in the works after electrification was
  large, but David (1990) and Devine (1983) put most of it in the layout of the works, not in the
  hauling, so the ladder is probably nearer; its rungs should be read again before they are entered.
- **The tractor** (1950: 3.2 against 1.3; 1975: 6 against 2.5). Mostly the twenty-year step: rubber
  tyres were on nearly every new tractor by 1940 and the hitch on many by 1950, so at history's
  frontier the ladder gives about 2.5 in 1950 and 4.5 in 1975, near enough today's. Neither is
  clearly nearer; the gap is the take-up's, which the rule's curve will give, not the step.
- **The tending machines** (automatic machine, robot, the line that runs itself, the moving line in
  1975): within a factor of two to three either way, and their switch is off. The robot's middle
  rung is one of the best measured on the page (a fifth of the price at fixed quality, 1990 to 2005),
  and in 2025 the two are within a half of each other (6.4 against 5). The line that runs itself
  was first used in 2001, not 2035; the content's year is the thing to mend, not its pace.
- **The office machines and the combine** agree within a half throughout on landfall. On the settled
  island the combine and office computing differ because of the late find (above), where the ladder
  is the nearer.

**The uses whose ladders disagree most with today's `pace`:** models and office computing, where the
ladders are far higher; the lorry and the cutter, where they are about half today's for decades; and
the hoist, a stand-in, which today gains eightfold and by its ladder not at all.

## The steel question, for stage 2

Stage 2 would read each idea's readiness from what the island has made a head, against one base
a good read from Britain. It waits on one content question: is the game's steel before Bessemer's
converter (1856) the size of Britain's?

**Britain's steel before 1856.** All of it was blister steel, made by cementing Swedish bar iron
with charcoal, and the crucible steel Huntsman cast from it from the 1740s. Evans (2011, *checked*)
reads about 1,440 tonnes a year of blister steel in the 1730s and above 2,600 by the end of the
1750s, from the furnaces' sizes and the Swedish travellers' reports. Barraclough (1981, *checked*;
the work behind his *Steelmaking before Bessemer* of 1984) puts Britain's whole steel output in
1850 at "probably not more than 50,000 tons", nine tenths of it at Sheffield. Britain had about 8
million people in 1760 and 20.8 million at the census of 1851 (Mitchell 1988). So Britain made
about **a third of a kilogram of steel a head a year about 1760 and at most 2.4 kg in 1850**. It made about
108 kg of pig iron a head in 1850 (2.25 million tonnes; Mitchell 1988, Riden 1977), so its steel
was about 2 per cent of its iron.

**The game's unit of steel.** No good in the game has a physical unit; a unit is what its price
says. At the start, steel's base price is 30 and a hand's wage 2.5 a month (`data/content.toml`;
the start's wage), so a unit of steel at base prices is twelve months of a labourer's wage. In 1750
a labourer earned about 12 to 18 pence a day (Phelps Brown and Hopkins 1955; Gilboy 1934), 26 to 39
shillings for a month of 26 days, so twelve months' wage is £16 to £23. Steel from Swedish iron sold
for £27 to £28 a ton in 1754 (Evans 2011, from Angerstein). So **a unit of the game's steel is about
two thirds of a tonne** (0.55 to 0.85). Iron agrees: its base price, 6, is £3 to £5, which buys
about half to three quarters of a tonne of pig at £6 to £7, and the converter's recipe (1.15 iron a
unit of steel) makes a unit of each about the same weight. Britain's 2.4 kg a head in 1850 is
therefore about **0.0036 units a head a year** (0.0028 to 0.0044).

**The game's steel before 1856.** From main's sweeps of 10 December, `isostate-core sweep --seeds gate
--rules game --families 6` and the same with `--start landfall` (`out_steel` times 12 over `pop`):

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
a head in 1850, about 1.7 times Britain's pig iron a head.

Why: the game's steel is the island's edge tool and implement. A unit of it gives 3 of implements
against iron's 0.35 (`data/content.toml`, `[services.props]`), and the content says steel stays at 3
because at 1.6 none was sold and the converter was never found. So, before 1856, the game's steel
stands for what Britain did with wrought iron as well as with steel. **For stage 2, steel cannot carry
a threshold read from Britain's steel before 1856**: the islands pass Britain's steel a head of 1850
between about 1775 and 1790, so any such threshold would be met some seventy years early. Either the converter's readiness is read on iron, or the content's steel is made the size
of Britain's (crucible steel dear and rare, implements made of iron) before steel is used as a ruler.
That is a choice for stage 2 and for the content, not made here.

## What stage 3 still has to do

- **Add the new ideas**: 31 of the 42 rungs are *new* (11 ride on ideas the tree has), each with its
  year in the world's table, its parents and its threshold for the island alone.
- **Choose the lorry's share of speed** (above): the road's part of a lorry's speed is the ways'.
- **Decide the models' ladder with the 2050 design**: whether a fall in a model's price at a fixed
  score is quality.
- **Read the sources** for every number marked from memory, and every *weak* ceiling again, before
  the switch `tasks.rungs` is turned on. A ceiling that moves on reading is changed here, with its
  reason, before any island is played with it.
- **Measure first, as the verdict asks**: from the record and these ladders, the quality each use
  would take in each town, against today's, before stage 3 is turned on. A thin ladder shows there as
  a cliff, and its mend is a rung read from history, never a faster rule.

## Sources

- Ashworth, W. (1986). *The History of the British Coal Industry*, vol. 5: *1946–1982, The
  Nationalized Industry*. Oxford: Clarendon Press.
- Barker, T. C. and Gerhold, D. (1993). *The Rise and Rise of Road Transport, 1700–1990*. London:
  Macmillan.
- Barraclough, K. C. (1981). *The development of early steelmaking processes: an essay in the history
  of technology*. PhD thesis, University of Sheffield. And (1984) *Steelmaking before Bessemer*, 2
  vols. London: The Metals Society.
- Bose, B. K. (2009). "Power electronics and motor drives: recent progress and perspective." *IEEE
  Transactions on Industrial Electronics* 56(2).
- Brynjolfsson, E., Li, D. and Raymond, L. (2025). "Generative AI at work." *Quarterly Journal of
  Economics* 140(2).
- Campbell-Kelly, M. and Aspray, W. (1996). *Computer: A History of the Information Machine*. New
  York: Basic Books.
- Carlsson, B. (1984). "The development and use of machine tools in historical perspective."
  *Journal of Economic Behavior and Organization* 5(1).
- Carter, S. B. et al., eds. (2006). *Historical Statistics of the United States, Millennial
  Edition*, table Da1143–1171, labour-hours a unit of production, by crop, 1800–1986. Cambridge
  University Press.
- Cortada, J. W. (1993). *Before the Computer: IBM, NCR, Burroughs and Remington Rand and the
  Industry They Created, 1865–1956*. Princeton University Press.
- David, P. A. (1990). "The dynamo and the computer." *American Economic Review* 80(2).
- Department for Transport. *Road Freight Statistics* (formerly the Continuing Survey of Road Goods
  Transport): empty running and lorries' lawful weights.
- Devine, W. D. (1983). "From shafts to wires: historical perspective on electrification." *Journal
  of Economic History* 43(2).
- Epoch AI (2025). "LLM inference price trends" (March 2025), and "The plunging price of thought"
  (later in 2025). Published on its site.
- Evans, C. (2011). "Steel in Britain before and after Benjamin Huntsman: manufacture and consumption
  in the eighteenth century." In *L'acier en Europe avant Bessemer*. Toulouse: Presses
  universitaires du Midi.
- Ferry, G. (2003). *A Computer Called LEO*. London: Fourth Estate.
- Gilboy, E. W. (1934). *Wages in Eighteenth Century England*. Harvard University Press.
- Graetz, G. and Michaels, G. (2018). "Robots at work." *Review of Economics and Statistics* 100(5).
- Hansard: HC Deb 20 May 1965, vol. 712, written answers, output per man-shift; HL Deb 24 February
  1988, vol. 493, col. 1283WA, coal mining statistics.
- Hounshell, D. A. (1984). *From the American System to Mass Production, 1800–1932*. Johns Hopkins
  University Press.
- Jaikumar, R. (1986). "Postindustrial manufacturing." *Harvard Business Review* 64(6).
- John, R. R. (2010). *Network Nation: Inventing American Telecommunications*. Harvard University
  Press.
- Jorgenson, D. W. (2001). "Information technology and the U.S. economy." *American Economic Review*
  91(1).
- Kanefsky, J. and Robey, J. (1980). "Steam engines in 18th-century Britain: a quantitative
  assessment." *Technology and Culture* 21(2).
- Krafcik, J. F. (1988). "Triumph of the lean production system." *Sloan Management Review* 30(1).
- Levinson, M. (2006). *The Box: How the Shipping Container Made the World Smaller and the World
  Economy Bigger*. Princeton University Press.
- Mitchell, B. R. (1988). *British Historical Statistics*. Cambridge University Press.
- Noble, D. F. (1984). *Forces of Production: A Social History of Industrial Automation*. New York:
  Knopf.
- Nordhaus, W. D. (2007). "Two centuries of productivity growth in computing." *Journal of Economic
  History* 67(1).
- Ohno, T. (1988). *Toyota Production System: Beyond Large-Scale Production*. Productivity Press.
- Olmstead, A. L. and Rhode, P. W. (2001). "Reshaping the landscape: the impact and diffusion of the
  tractor in American agriculture, 1910–1960." *Journal of Economic History* 61(3).
- Olmstead, A. L. and Rhode, P. W. (2008). *Creating Abundance: Biological Innovation and American
  Agricultural Development*. Cambridge University Press.
- Phelps Brown, E. H. and Hopkins, S. V. (1955). "Seven centuries of building wages." *Economica*
  22(87).
- Quick, G. R. and Buchele, W. F. (1978). *The Grain Harvesters*. St Joseph, Michigan: American
  Society of Agricultural Engineers.
- Riden, P. (1977). "The output of the British iron industry before 1870." *Economic History Review*
  30(3).
- Supple, B. (1987). *The History of the British Coal Industry*, vol. 4: *1913–1946, The Political
  Economy of Decline*. Oxford: Clarendon Press.
- von Tunzelmann, G. N. (1978). *Steam Power and British Industrialization to 1860*. Oxford:
  Clarendon Press.
- Williams, R. C. (1987). *Fordson, Farmall, and Poppin' Johnny: A History of the Farm Tractor and
  Its Impact on America*. University of Illinois Press.
- Womack, J. P., Jones, D. T. and Roos, D. (1990). *The Machine That Changed the World*. New York:
  Rawson Associates.
