# The ladders: each machine's generations, with their sources

A machine for tasks (a *use*: the tractor, the lorry, office computing) gets better as its later
generations become known. A *rung* is one generation. It carries an idea, a ceiling and the source the
ceiling was read from. A town's quality of a use moves from one rung's ceiling to the next as the town
comes to know the rung's idea:

```
quality(t, u) = 1 + Σ over u's rungs r: (ceiling_r − ceiling_(r−1)) × know(t, r),   ceiling_0 = 1
```

The last rung's ceiling is the use's ceiling. Each rung's ceiling and year were read from history before
any code used them and before any game was played with them, so that no number could be chosen to make
a result come out.

## What is built, and where the figures live

- **The sum**: `crates/isostate-core/src/ladder.rs`. `RawRung` is a rung as the file writes it, `resolve`
  turns rungs into `Rung`s against the content's ideas and refuses a ceiling below the one before it,
  `ceiling` is the sum above, `known` and `rung_know` say which rungs a town knows. A rung with no idea is
  known everywhere (`Known::Always`); one whose idea the content lacks is known nowhere (`Known::Never`).
- **The machines for tasks**: each `[[use]]`'s `rungs` (`Use::rungs` in `crates/isostate-core/src/tasks.rs`),
  read under the switch `tasks.rungs`. The game's rules turn it on (`params::default_params`, `TasksParams {
  rungs: true, .. }`); the tests' small content plays with it off (`params::small`), and then each use's old
  `pace` and `cap` are read instead.
- **The land machines**: `[land_machines]` in `data/content.toml`, under `machines.rungs`, which the game
  leaves off (docs/rules/machines.md, "The land's rungs").

The figures are in data files:

- each rung's idea, ceiling and a short source: `data/matter/tasks.toml`, which the game reads, and
  `data/tasks.toml`, the small content's, with the same rungs;
- each later rung's idea with its parents (`needs`): `data/content.toml`, laid only under `tasks.rungs`;
- each rung's year, with its source: `data/abroad_history.toml`.

This page keeps what the files lack: how a ceiling was read, the decisions that bind, each rung's name,
first year and how sure it is, what is still to read, and the full reference of every source.

## What a ceiling is, and how each was read

**A ceiling is what one unit of the use does at its tasks, at the generation's best, over what the unit
the content sized does.** The content sizes each use as a bundle bought for its tasks: plant, goods to
run it and minders' time, priced so that a unit stands for a set share of a hand when found (beside each
`[[use]]` in the tasks file). That unit is quality 1. A unit of quality q does the work of q such units
for the same plant, run and minders. So a ceiling is read as the fall in the cost of the task, at fixed
prices of its inputs, from the machine the content sized to the generation's best: just before the next
generation comes, or, for a last rung, at the latest year measured. The rise from 1 to the first rung's
ceiling is the first generation's own improvement over its life.

Where no measure of cost per unit of work was found, the nearest measured productivity was used
(tonne-km a vehicle-hour, output per man-shift, labour-hours an acre, quality-adjusted prices), and the
page says which. Where none was found, the number is reasoned and marked *weak*.

Rules kept while reading:

- A rung is one use's generation. A machine with other plant is another use. So the moving line, the
  automatic machine, the robot and the line that runs itself are four uses, and so are office machines
  and office computing.
- A generation already common when the content sized its use is inside quality 1. One first used
  earlier but still rare then is a rung of its own (the face conveyor carried little British coal
  before the late 1920s).
- The year is the year a generation was **first used in trade anywhere**, not patented or shown.
- The ladder stops where history stops. Rungs first used after about 2025 are the run to 2050's
  scenario and are not written.
- **How sure**: *good* where the ceiling is read from a measured series of productivity; *fair* where
  read from a measure one step from the task (a price index, a lawful load and speed, a series that also
  counts other machines or the closing of the worst works); *weak* where no series was found. 28 of the
  42 rungs are *weak*.
- **Parents.** Each later rung names the ideas, or the rungs of other ladders, it was built from, with
  the source that says so. No parent is added to delay a rung. Where a generation was built on something
  the content has no idea for (the thyristor, the pneumatic tyre, the diesel engine, the container ship),
  no idea is invented; the rung waits on its own machine's idea. The sum needs no order within a ladder.

## The ladders

Each table gives the rungs in the order their ceilings were read. The idea is the content's name.

### The hoist (hauls in the works and the pits; a stand-in)

Sized on a steam hoist at the prices of 1900. Where the content after 1900 is laid, which it always is in
the game, the electric drive takes its place in the works and the cutter in the pits.

| rung | name | first used | idea | how sure |
|---|---|---|---|---|
| 1 | the steam winding engine and crane | 1763 | `hoist` | weak |

The hoist, rung 1: 1.0 is reasoned. No measure of the cost of winding a ton by steam after 1900 was
found. Steam winders were still built and bettered after 1900, and a mill's yearly cost of a steam
horsepower halved from 1870 to 1910 (Crafts 2003, table 4), but how much of that reached winding is not
measured. The year is Oxley's rotary Newcomen engine winding coal at Hartley Colliery (Kanefsky's Early
Engine Database, record 408; Galloway 1882).

### The electric drive (hauls in the works)

Sized in 1894 to 1901 on motors turning the line shafts, and on the cranes. Electricity is about three
tenths of a unit's cost, so a saving of energy moves the cost of a task by three tenths of itself.

| rung | name | first used | idea | how sure |
|---|---|---|---|---|
| 1 | group drive: a motor to each group's short shaft | 1891 | `electric_drive` | weak |
| 2 | unit drive: a motor to each machine | 1891 | `unit_drive` | weak |
| 3 | the fork-lift truck and the pallet | 1920 | `fork_lift` | fair |
| 4 | the solid-state variable-speed drive | 1965 | `thyristor_drive` | weak |

Rungs 1 and 2 are read from Devine (1983): most of electrification's gain went into the layout of the
works and its output, which is not this use's. The fork-lift is read from a time study (Bogardus and
Burt 1959) against the hand truck; against skids on an electric platform truck, an older way, it gained
only 1.05 to 1.5 times. The electric overhead crane is inside quality 1.

### The tractor (hauls on the farms, the pastures and the woods)

Sized on a petrol or paraffin tractor of about 1915. Measured by field work a driver-hour, read against
the labour-hours an acre of wheat took, which counts the combine too and so is an upper bound.

| rung | name | first used | idea | how sure |
|---|---|---|---|---|
| 1 | the petrol or paraffin tractor | 1892 | `tractor` | weak |
| 2 | pneumatic tyres and the power take-off | 1932 | `tractor_tyres` | weak |
| 3 | the three-point hitch and hydraulics | 1936 | `three_point_hitch` | weak |
| 4 | the large diesel and four-wheel-drive tractor | 1955 | `four_wheel_drive` | weak |
| 5 | steering by satellite | 1999 | `satellite_steering` | weak |

The one measured ruler over rungs 1 to 3 is Manuelli and Seshadri's (2014) index of tractor quality,
which more than doubles from 1920 to 1955. After 1964 the Department of Agriculture's hours an acre are
requirements adjusted by judgement, not measured (Short 1986). Rung 4's share of the fall is reasoned.

### The cutter (hauls at the quarries, the clay pits and the mines)

Sized on the electric coal-cutter and conveyor of about 1920. The ceilings in the tasks file were read
again on 15 December 2026 on the face's own output a man-shift, on a base of 1938, from Hansard (the
sources are in the file; [pit-machines.md](https://github.com/wilsoniumite/isostate/blob/v0.6.0/docs/designs/pit-machines.md),
"The face's ladder read again"). The first reading, on the whole pit's output a man-shift from June 1914,
is now a ruler: it rises when the least productive pits close, and after 1984 it is mostly the closures.

| rung | name | first used | idea | how sure (first reading) |
|---|---|---|---|---|
| 1 | the electric coal-cutter | 1887 | `cutter` | good |
| 2 | the face conveyor | 1905 | `face_conveyor` | good |
| 3 | the power loader | 1934 | `power_loader` | fair |
| 4 | powered roof supports and the heavy-duty retreat face | 1958 | `powered_supports` | fair |

The quarries and clay pits share the use. Their excavators and dumpers may well have gained more than
the coal face; no series was found.

### The combine (tends on the farms and the pastures)

Sized on a tractor-drawn combine and the milking machine of about 1935. Measured by harvest hours an
acre (*Historical Statistics* 1975, series K 445–452), an upper bound, since it counts combines taking
the place of binders and threshing rings.

| rung | name | first used | idea | how sure |
|---|---|---|---|---|
| 1 | the drawn combine and the bucket milker | 1835 | `combine` | weak |
| 2 | the self-propelled combine | 1938 | `self_propelled_combine` | fair |
| 3 | the corn head and the pipeline milker | 1954 | `corn_head` | fair |
| 4 | the rotary combine | 1975 | `rotary_combine` | weak |

Rung 2 bends the year rule on purpose: Holt built self-propelled harvesters from 1911, but they needed a
crew of six; the rung is the one-man machine of Massey-Harris (1938). Rung 4 rests on years after 1970
whose values were not reached.

### Office machines (the easiest quarter of clerking in the works)

Sized on the typewriter, the adding machine and the telephone exchange of 1901 (`reach = 0.25`). No
series of clerks' hours a task was found.

| rung | name | first used | idea | how sure |
|---|---|---|---|---|
| 1 | the typewriter, the adding machine and the telephone | 1874 | `office_machines` | weak |
| 2 | punched-card accounting | 1890 | `punched_cards` | weak |
| 3 | the electric typewriter and the electric office | 1925 | `electric_typewriter` | weak |

Office machines, rung 1: 1.0 by construction, not read from a measure. The punched card is this use's
rung, since office computing is sized on the stored-program computer of 1960, whose input cards were.
The automatic exchange is left out: the work it saved was the telephone companies' operators', not the
works' clerks' (Best 1933).

### Office computing (clerking in the works, from the easiest task)

Sized on the stored-program computer of 1960. Measured by the national accounts' prices of computers and
programs at fixed quality (FRED, B935RG3A086NBEA and B985RG3A086NBEA; Jorgenson 2001). The page takes the
bundle to fall about a twelfth a year to 1995, which means about 45 per cent equipment; that weighting is
the page's own. *Weak* throughout, for three reasons: these are money prices (deflated, as Nordhaus 2007
does, every rung would be higher); research indexes fall far faster after 1995 (Byrne and Corrado 2017);
and a price of computing is not the number of clerks' tasks it takes (Nordhaus 2007).

| rung | name | first used | idea | how sure |
|---|---|---|---|---|
| 1 | the computer room: batch and then on-line mainframes | 1951 | `office_computing` | weak |
| 2 | the desk: the personal computer, the spreadsheet and the office network | 1979 | `desk_computer` | weak |
| 3 | the web | 1995 | `web` | weak |
| 4 | everywhere: the phone, and computing rented by the hour | 2006 | `rented_computing` | weak |

Rung 2, the networked desk, is the parent of the lorry's rung 6: routing lorries by computer waits on it.

### Models (judging, from 2022)

Sized on the rented model of 2022. Measured by the price of a model's output at a fixed score on a
benchmark. These are the least sure numbers on the page: a fall in a benchmark score's price is not
judging work done, and those who measured work with a model at hand found 15 per cent more issues
resolved an hour (Brynjolfsson, Li and Raymond 2025).

**Decided on 14 December 2026.** A fall in a model's price at a fixed score is quality, by this page's
reading of a ceiling: the same task done for less. Hardware's fall is divided out, since every ceiling is
read at fixed prices of the inputs and office computing's ceilings already carry the fall in computing's
price; read with the hardware in, judging would gain twice from the same cheaper machines. The one
measure with hardware divided out is Gundlach and others' (2025) 3 times a year, on open models, which
also leaves out the makers' margins. The list prices' rate (Cottier and others 2025; Emberson and Roodman
2026) would give 50 and 650.

| rung | name | first used | idea | how sure |
|---|---|---|---|---|
| 1 | the chat model | 2022 | `models` | weak |
| 2 | the reasoning model | 2024 | `reasoning_models` | weak |

A model's unit is rented for electricity and electrical goods, whose prices carry nothing of office
computing's quality, so hardware's fall after 2022 reaches the models nowhere. The better form, for the
run to 2050, is a model rented on office computing's units.

### The moving line (the easier 0.35 of tending in the works; behind `tasks.tending`, off)

Sized on the conveyor and the timed task, 1913 to 1915.

| rung | name | first used | idea | how sure |
|---|---|---|---|---|
| 1 | the moving assembly line | 1913 | `moving_line` | weak |
| 2 | the lean line | 1962 | `lean_line` | fair |

Rung 1 is a judgement of the line's share of the Model T's real fall in price, 1915 to 1925. Rung 2 is
one cross-section of assembly hours (MacDuffie and Pil 1995), of effort rather than cost.

### The automatic machine (0.7 of tending; behind `tasks.tending`, off)

Sized on the transfer line and the machine tool set by punched tape, 1952 to 1958. Transfer lines are
older (Morris, 1924; Graham-Paige, 1929) and inside quality 1.

| rung | name | first used | idea | how sure |
|---|---|---|---|---|
| 1 | the transfer line and numerical control | 1952 | `automatic_machine` | weak |
| 2 | computer numerical control | 1972 | `cnc` | weak |
| 3 | the flexible cell, run between shifts unattended | 1979 | `flexible_cell` | weak |

The automatic machine, rung 1: 1.0 is set without a measure, and understates the generation's own gain.
Rung 2 is reasoned. Rung 3 reads Darrow's (1986) labour figures, which set each system against the
plant's earlier ways.

### The robot (0.9 of tending; behind `tasks.tending`, off)

Sized on the electric arm of about 1982. A unit is about seven tenths plant, a quarter electricity and a
twentieth minders.

| rung | name | first used | idea | how sure |
|---|---|---|---|---|
| 1 | the industrial arm | 1961 | `industrial_robot` | weak |
| 2 | the cheaper, faster arm of the 1990s | 1990 | `cheaper_robot` | fair |
| 3 | the arm that works beside people, and sees | 2008 | `cobot` | weak |

Rung 2's year is where the price series begins (Graetz and Michaels 2018, from the IFR), not a dated
first use. Rung 3 keeps the step of two over rung 2, reasoned; the one measured series read points the
other way (Fujiwara and others 2022).

### The line that runs itself (the whole of tending; behind `tasks.tending`, off)

The content sizes it on a line of 2033 watched and mended by models, which it needs.

| rung | name | first used | idea | how sure |
|---|---|---|---|---|
| 1 | machining cells with their lights out | 2002 | `lights_out_line` | weak |

The line that runs itself, rung 1: no measured cost or output was found, and FANUC publishes none.
What ran unattended for weeks in 2002 was the machining, not the whole works. Later rungs are the run to
2050's.

### The lorry (the carters' hauling)

Sized on a lorry of 1925 carrying 3 tonnes at 20 km/h. Measured by tonne-km a vehicle-hour: the load a
lorry might lawfully carry times the speed it might lawfully go, from Britain's rules, over the unit's
60 tonne-km an hour. A larger lorry costs more, so this is an upper bound on the fall in cost; the
diesel's fuel saving is not in it.

**Decided on 14 December 2026: the ladder carries the vehicle's share of the speed, not the whole.** The
game's ways already make a lorry's square cheaper on a better road (`transport::ROAD_MULT`;
`lorry::road_mult`, which gives the lorry's saving in full on a made road or turnpike and a quarter of it
on a track; `highways::trunk_mult`, a trunk road cheaper for motors). A ceiling with the whole speed
would count the road twice. The vehicle's share is measured once, by the Road Traffic Act 1930: a heavy
lorry on pneumatic tyres 20 mph and on solid tyres 16, so 25 km/h on the unit's 20. Every later rung is
held at that speed, a lower bound on the vehicle's own part until a source parts the rest. The whole
would give 68 at rung 6 against the ladder's 19.

| rung | name | first used | idea | how sure |
|---|---|---|---|---|
| 1 | the petrol lorry on solid tyres | 1896 | `motor_vehicle` | fair |
| 2 | pneumatic tyres | 1917 | `pneumatic_tyre` | fair |
| 3 | the diesel eight-wheeler | 1924 | `diesel_lorry` | fair |
| 4 | the heavy articulated lorry | 1964 | `articulated_lorry` | fair |
| 5 | the container | 1956 | `container` | weak |
| 6 | the 44-tonne lorry, routed by computer | 1983 | `routed_lorry` | fair |

Rung 5 reads the cost of loading a ship at the quay (Rybczynski 2006, reviewing Levinson 2006) and takes
loading as a third of carting's hauling, reasoned. Its saving carries on into rung 6. Rung 3 dates the
diesel (1924) and reads the eight-wheeler's load (1934).

## What is left

- **Three rungs missing**, each shown as a cliff (the median town's quality more than doubling within
  ten years) when the ladders were drawn against runs before the switch: the electric platform truck
  below the fork-lift; the on-line mainframe inside office computing's rung 1; the diesel on a two-axle
  lorry between the lorry's tyres and its eight-wheeler. Each is written only once its year and ceiling
  are read. No cliff is to be mended with a number.
- **What was not read**, and what rests on it:
  - books in a library: Kanefsky and Robey (1980), the hoist; Williams (1987), the tractor's rungs 2
    and 3; Supple (1987) and Ashworth (1986), the seams and retreat faces; Quick and Buchele (1978) and
    Olmstead and Rhode (2008), the combine's crews; Cortada (1993), the ledger clerks; John (2010), the
    exchanges; Hounshell (1984), the moving line; Noble (1984), numerical control; Barker and Gerhold
    (1993), the lorry's year in Britain, the tyres' spread and the articulated lorry; Levinson (2006),
    the pallet in the war;
  - articles not reached: Jaikumar (1986), flexible systems; Null and Caulfield (2003), the unattended
    works; the hours an acre of wheat after 1970;
  - gaps no work was found for: the 3 tonnes of the lorry sized; the typewriter's own gain after 1901;
    the electric office beyond typing; steering's gain beyond the overlap; the arm of 1982 against 1990;
    a cobot cell's cost; the combine of the 1980s against 1955; office computing's weighting.
- **Every *weak* ceiling again.** A ceiling that moves on reading is changed in the tasks file and here,
  with its reason.
- **The ways' part of the lorry's speed** belongs to the ways: history gives a motor about 2.6 times a
  turnpike's speed on ordinary roads about 1960 and 3.6 on a motorway, against the trunk road's 1.5 in
  the game. A motorway, and a source for the trunk road's figure, are the ways' to add.
- **How the rungs' ideas are found** is the tree's, like any idea's. [goods.md](goods.md), piece 6, "Who
  knows how", changes that for every idea at once; it moves no ceiling here.

## Britain's steel before the converter

Kept because [units.md](units.md) cites it. Bessemer's converter was first used in trade at Sheffield
in 1858, announced in 1856 (Wikipedia, "Bessemer process"). Before it, Britain's steel was nearly all
blister steel cemented from bar iron, mostly Swedish, and the shear and crucible steel made from it
(Evans 2011; Barraclough 1981); puddled steel began in the early 1850s (Barraclough 1981, vol. 2,
pp. 483–484; King 2016).

- About 1,440 long tons a year of blister steel in the 1730s, and above 2,600 by the end of the 1750s
  (Evans 2011, pp. 285–298).
- "Probably not more than 50,000 tons" in 1850, against some two million tons of wrought iron, about
  nine tenths of the steel at Sheffield (Barraclough 1981, vol. 2, pp. 348 and 482).
- Britain's people: about 8.0 million about 1760 (England and Wales 6.76 million in 1761, after Wrigley
  and others, in Munro; Scotland 1.27 million in Webster's count of 1755) and 20.8 million in 1851
  (National Records of Scotland for Scotland's 2.89 million).
- So about a third of a kilogram of steel a head a year about 1760, and at most 2.4 kg in 1850, about 2
  per cent of its pig iron (2.25 million tonnes in 1850, Mitchell 1988, *unchecked*; Riden's 1977
  averages of 1.73 million tonnes a year in the 1840s and 3.11 million in the 1850s, read in Munro,
  bracket it).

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
- Short, S. D. (1986). "Measuring agricultural labor hours." Economic Research Service, paper for the
  American Agricultural Economics Association.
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

### Cited, and not opened

Each exists as cited, by its catalogue record or a review, unless said otherwise. What rests on it alone
is listed under "What is left".

- Ashworth, W. (1986). *The History of the British Coal Industry*, vol. 5: *1946–1982, The
  Nationalized Industry*. Oxford: Clarendon Press.
- Barker, T. C. and Gerhold, D. (1993). *The Rise and Rise of Road Transport, 1700–1990*. London:
  Macmillan. A short survey of 87 pages in its later printing.
- Barraclough, K. C. (1984). *Steelmaking before Bessemer*, 2 vols. London: The Metals Society.
- Bright, J. R. (1967), Crocker (1901), Gebhardt and Hatzold (1974), Kanefsky (1979) and Winterbottom
  (1907): read only as cited by Carlsson, Devine and Crafts.
- Colliery Guardian (1915), on W. C. Blackett's face conveyor patented in 1902: only in the search
  engine's text of a scan whose host refused the reader.
- Cortada, J. W. (1993). *Before the Computer: IBM, NCR, Burroughs and Remington Rand and the
  Industry They Created, 1865–1956*. Princeton University Press.
- Ferry, G. (2003). *A Computer Called LEO*. London: Fourth Estate.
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
