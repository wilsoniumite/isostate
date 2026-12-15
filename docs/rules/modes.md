# What each way of carrying costs, read from history

The switch is `carting.sourced`, on under the game's rules since 11 December
2026 (built on the 10th, with its landings and the trace of what it moves;
[Switched on](#switched-on), at the end, says what the game gained and
lost). It is off by its struct's default, so a run's parameters file
written before that day (`--params`), which does not name it, is read back
with it off; a saved game is played again under the game's rules of the
day, and says its rules changed. The code is `transport::Carry` and `Carry::sourced`, `carting::carry`, and the
places that read them: `transport::build_graph_carried` (the river, the sea
and the harbour), `canals::float` and `canals::way` (a step of canal and the
wharf), `haulage::station` (the station's charge, which is the wharf's), and
the two readers that ask whether an edge went by river (`traffic::step_mode`,
`far::journey_paths`).

## Why

Stella, looking at planet 12's canals on 10 December 2026, asked whether it
was not odd that canals were ever dug along the coast, since a boat on the sea
would surely be cheaper. It would have been. Before this switch a step at sea
cost 0.22 in the cost graph's units and a step of canal 0.13, so a canal
carried for about six tenths of what a ship did a kilometre, and the
promoters dug canals beside the shore between two harbour towns. History had
it the other way round: the coasting trade was the cheapest carriage there
was, and the port's numbers for the river, the sea and the harbour had no
source written for them.

## The table

The game's road wagon is a turnpike on lowland, 0.3 a step of 2 km. History's
is the best turnpike road of 1830, 7.5d a ton-mile. Every other way is set
beside it as a ratio, and a charge for a ton (the harbour, the wharf) as the
kilometres of turnpike it would pay for.

| way | the game before (cost a step) | ratio to the turnpike | history's ratio | source | sourced (cost a step) |
|---|---|---|---|---|---|
| open lowland | 1.0 | 3.33 | none found | | 1.0 |
| track | 0.7 | 2.33 | packhorse 1.12 (c.1690) | A, from Gerhold 2005 | 0.7 |
| made road | 0.45 | 1.5 | worst road 1.32 (1830) | A, from Gerhold 1996 and McNeil 1833 | 0.45 |
| turnpike | 0.3 | 1 | 1 (7.5d a ton-mile, 1830) | A, from Gerhold 1996 | 0.3 |
| navigable river | 0.3 | 1.0 | 0.27 (1830; tolls paid); free tideways 0.10 (c.1700), made navigations 0.34 (c.1730) | A, from Allnut 1810; B, from Willan 1964 | 0.08 |
| canal | 0.13 | 0.43 | 0.27 (1830); 0.26 (c.1790), 0.32 (c.1840) | A; B, from Bagwell and Lythe 2002 and Hawke 1970 | 0.08 |
| coastal ship | 0.22 | 0.73 | 0.022 (1830); 0.013 (c.1750), 0.029 (c.1800, in the war) | A, from Bentley in BPP 1836; B, from Harley 1988 | 0.0067 |
| railway | 0.07 | 0.23 | 0.24 (c.1845), 0.16 (c.1865) | B, from Hawke 1970, over A's road of 1830 | 0.07 |

| handling, a ton | before | as km of turnpike | history | as km of turnpike | sourced |
|---|---|---|---|---|---|
| harbour (on to a ship, and again off) | 0.6 | 4.0 | 22.9d a ton at each port (1830) | 4.9 | 0.74 |
| wharf (on to a boat, and again off; the station too) | 0.4 | 2.7 | 13.9d a ton to change between road and water (1830) | 3.0 | 0.45 |
| landing (a load put on a ship, or off, at a shore with no harbour) | 4.0 (the beach) | 27 | 24.1d a ton by keel to a ship lying off (1829) | 5.2 | 0.78 |

So the old numbers had the river and the sea wrong by three and by thirty
times, and the canal by a third; the railway, the harbour and the wharf were
about right. On the old numbers a harbour's charge was worth 5.5 km of sea;
on history's it is worth 220 km of it, which is what made the coasting trade
a trade of long hauls and coal.

**What the figures include.** A's rates are what a shipper paid: the road's
freight, the waterway's freight with its tolls, the collier's freight
(without the coal tax of London, which fell on coal alone, nor insurance or
the time lost to the weather). A's harbour is the loading at a port (Nef for
1680, Bentley for 1830), charged at each port passed; its trans-shipment is
the money for moving a ton between road and water, without the time it
takes. B's coastal figures are the Tyne collier's freight to London over 283
nautical miles, and B says plainly that taxes, insurance and delays are not
in them. B's railway rates are Hawke's average receipts a ton-mile.

**Sources read directly.**

- A: Alvarez-Palau, Bogart, Satchell and Shaw-Taylor, "Transport and urban
  growth in the First Industrial Revolution", working paper of 9 September
  2024, Table 1 and Online Appendix C, Table C1. A network model of England
  and Wales in 1680 and 1830 of the same kind as the game's graph: a rate a
  ton-mile by each way, a fee a ton at each port and at each change of way.
- B: Bogart, "The Transport Revolution in Industrializing Britain: A Survey",
  for the Cambridge Economic History of Modern Britain (web version of July
  2013), Tables 2 and 3.

The figures of Gerhold, Bagwell and Lythe, Hawke, Willan, Allnut, Nef,
Bentley and Harley are theirs as A and B give them: I did not read those
works myself. Armstrong (1987) on the coasting trade in 1910, and Ville
(1986), were not open to me. I found nothing read directly for the years
after 1865.

**The period.** The numbers are A's of 1830, the one whole network in the
sources, in the middle of the canal age and on the eve of the railway. The
ratios moved over the run, and where they did, a cause moved them, not a
date. None of these is built:

- the railway's own learning: from 0.24 of the wagon in 1845 to 0.16 in 1865
  (B, Hawke), as the lines filled and the engines grew;
- the coasting trade's real rates did not fall before 1850 (B, after Harley
  and Hausman); the steam collier and the screw steamer after it are the
  causes to hang a later fall on, when a source for it is read;
- the road's own ladder (open ground, track, made road, turnpike) is the
  roads' business and is left as it was; the lorry has its own rule
  ([lorry.md](lorry.md)).

## What it does

With the switch on, `carting::carry` gives `Carry::sourced()` in place of the
port's river (0.3), sea (0.22) and harbour (0.6) and of the canals'
`canals.cost` (0.13) and `canals.wharf` (0.4), which it no longer reads. The
graph is built through the same function, which lays the five where the old
numbers were and nowhere else: a step by navigable river, a step at sea or on
a lake, a harbour's edge between a town's coastal cell and the sea (and a
tideway's mouth), a link of canal, and the wharf to get on or off a canal's
boat or, from 1901 under `haulage.handling`, a train. Since the same day it
lays two more ([Landings](#landings), below): the landing, at every edge
between the land and the sea or a lake that is not a town's harbour (0.78
for the beach's 4.0), and the bar between a lake and the sea, two landings
(1.55 for 4.0). The railway (0.07) and the roads stay as they were.

Off, everything is as it was to the bit: the carry is the port's with the
canals' own two numbers, and `tests/modes.rs` holds the graph built through
it to the old one edge for edge.

**A journey keeps its time.** The far cost's journeys (`far::journey_paths`:
a household's trip to town for services, a builder's to a square) follow the
carting's paths. History's rates are money a ton, not speed: Smith's ship
took "about the same time" as the waggon and carried fifty times the load. So
with the switch on, a journey's step by river, at sea or by canal is weighed
by the port's cost over the graph's (`carting::port_carry`), and takes the
time it took before; a harbour, a landing and a bar stay as laid. Off, every
ratio is one and nothing moves. Built on 10 December 2026 with [Why the
colony moves](#why-the-colony-moves), below, which says what it changed.

**Left as it was, and why.** A boat on a navigable river is on the ground's
graph, not a layer of its own as a canal is, so it pays no wharf to get on or
off: under history's numbers a load that touches two cells of river rides
them at 0.08 a step and pays nothing for the change. Making the river a layer
is the change that would mend it, and it is larger than this piece. A's lock
fee (1d a ton a lock) is not charged, since the graph's links of canal do not
know their locks.

## What the sweeps showed

Measured on 10 December 2026, the gate's eight areas from both starts, six
families, to 2050, against main of that day (`sweep --seeds gate
--start settled,landfall --end-year 2050 --standing --set
carting.sourced=true --compare` main's sweep; and the probe
`examples/modes_probe.rs`, which runs the eight areas with the switch off
and on and counts the canals along a coast).

**Off** is main to the digit: 0 of 1,274 facts differ on the settled
island and 0 of 1,270 from landfall (`sweep --seeds gate`, each start
against main's), and the game's golden hashes hold.

**Canals along a coast.** A link of canal with a cell beside the sea, of a
canal whose two towns both have harbours; and of those, the links that run
along the shore (both cells beside the sea, neither a town's own: a canal's
last link into a harbour town lies beside the sea without running along it).
Summed over the eight areas:

| | settled, off | settled, on | landfall, off | landfall, on |
|---|---|---|---|---|
| links beside the sea, 1900 | 53 | 41 | 15 | 14 |
| of them along the shore, 1900 | 35 | 25 | 9 | 10 |
| links beside the sea, 2050 | 53 | 47 | 15 | 17 |
| planet 12 alone, beside the sea / along the shore, 1900 | 43 / 30 | 17 / 11 | 0 / 0 | 0 / 0 |

So on planet 12, where the question was asked, the long canal down the
eastern strip is cut by half and the sound carries the trade by sea; but
over the eight areas only a quarter of the canals along a shore go. They
stay because a ship can be loaded only at a town's own harbour (or on a
beach, at 4.0, 27 km of turnpike): a farm halfway between two harbour towns
has no landing of its own, and a canal along the shore carries its produce
for 0.08 a step. History's coasting trade loaded at creeks and staithes as
well as at ports; a landing place in the cost graph is the change that
would follow, and it needs a source for its charge. ([Landings](#landings),
below, is that change.)

**The canals' and the railways' km**, summed over the eight areas:

| | 1800 | 1850 | 1900 | 1950 | 2050 |
|---|---|---|---|---|---|
| canals, settled off / on | 1,026 / 1,126 | 1,960 / 2,128 | 2,392 / 2,234 | 2,442 / 2,288 | 2,498 / 2,322 |
| canals, landfall off / on | 0 / 56 | 890 / 1,732 | 1,082 / 1,932 | 1,354 / 2,136 | 1,368 / 2,270 |
| railways, settled off / on | 0 / 0 | 5,830 / 4,816 | 11,310 / 10,084 | 14,320 / 13,820 | 15,784 / 14,988 |
| railways, landfall off / on | 0 / 0 | 836 / 2,078 | 9,280 / 10,606 | 13,202 / 14,198 | 14,342 / 15,406 |

**Freight by way**, million ton-km a year, the mean of the eight areas
(the sweep's `freight_MODE_Y`), and the coasting trade's share of it:

| | cart | boat (river and canal) | rail | sea | sea's share |
|---|---|---|---|---|---|
| settled 1800, off / on | 136 / 104 | 72 / 103 | 0 / 0 | 59 / 261 | 0.22 / 0.56 |
| settled 1850, off / on | 124 / 100 | 56 / 107 | 558 / 396 | 61 / 409 | 0.08 / 0.40 |
| settled 1900, off / on | 178 / 150 | 11 / 130 | 2,381 / 1,918 | 69 / 814 | 0.03 / 0.27 |
| settled 1950, off / on | 709 / 726 | 127 / 720 | 5,984 / 4,254 | 103 / 1,942 | 0.01 / 0.25 |
| settled 2050, off / on | 2,015 / 1,434 | 97 / 766 | 2,871 / 2,063 | 39 / 1,538 | 0.01 / 0.27 |
| landfall 1850, off / on | 126 / 95 | 41 / 90 | 94 / 224 | 61 / 350 | 0.19 / 0.46 |
| landfall 1900, off / on | 152 / 208 | 8 / 80 | 2,261 / 2,821 | 94 / 1,016 | 0.04 / 0.25 |
| landfall 2050, off / on | 4,311 / 5,039 | 199 / 2,032 | 4,944 / 4,889 | 262 / 3,585 | 0.03 / 0.23 |

Before the switch the coasting trade all but ended once the railways came
(three per cent of the ton-km in 1900); with it, it keeps a quarter of them
to 2050. (That the coaster did about as much work as the railways in ton-
miles around 1900 is Armstrong's finding as a search summary gave it; I did
not read it, so it is not a band here.)

**What else moved.** Of 4,798 facts on the settled island 4,376 differ (a
change to the cost graph moves every price), 1 starred: carters for each
thousand weight-cells in 1800, down 42 per cent, since a load by water
needs fewer carters. From landfall 4,404 of 4,848 differ, 3 starred, the
same fact in 1750, 1760 and 1800. On the settled island: people in 1900
-4.3 per cent, towns in 1900 10.8 for 13.4 (-20 per cent), railway km in
1900 -11 per cent, the real wage and output per head as they were. From
landfall the colony grows faster from the first decades: people +33 per
cent in 1850, +39 per cent in 1900, +27 per cent in 2050, all eight areas;
canals +66 per cent, the first railway nine years earlier; and famine years
0.1 a run for 2.2 (two areas of eight). I think the colony's growth comes
through the frontier's far cost, which a cheap sea brings more land under,
but I have not traced it.

**The standing facts.** The written check is unchanged on both starts (13
of 29 met settled, 14 of 25 from landfall). The standing check, switched on
against main: settled 11 of 12 inside, `towns_1900` outside; landfall 7 of
12, `pop_1800`, `pop_1850` and `pop_1900` moved (every area up), and
`rail_km_1900` (+25 per cent) and `rail_first_year` (-8.6 years) outside.
The colony's check falls from 15 of 24 to 13: the people's growth once the
land is full, 1950 to 2050 (0.05 for -0.03 per cent a year, against 0 to
0.5), and the cost of living's least over three years to 1900 (0.71 for
0.70, against 0.70 or more, on the line).

## Landings

Built on 10 December 2026, inside the same switch: with `carting.sourced`
on, a ship may load or unload at any shore, harbour or none, and a landing
with no harbour costs what history says it did. With the switch off nothing
changes: the beach and the bar stay at the old 4.0 (`transport::CARRY`).

**Why.** Before it, a ship loaded only at a coastal town's own cell (the
harbour, 0.74 under the switch) or on a beach for 4.0, about 27 km of
turnpike, a number with no source that came from the port. So a farm
between two harbour towns had no landing near it, and a canal along the
shore still carried its produce more cheaply than a cart to the harbour.
History's coasting trade loaded at creeks, small quays and open beaches as
well as at harbours: in Sussex a third of the coal of the port of Rye was
landed on the open beach at Hastings (12,000 tons in 1830, 17,600 in
1837), and more on the beaches at Eastbourne, Bexhill, Worthing and Bognor
(Farrant 1976).

**The charge, and its source.** Read directly: the minutes of evidence of
the House of Lords' committee on the state of the coal trade, March 1830
(Journal of the House of Lords, vol. 62). Where a ship could not lie at a
quay, the load went between it and the shore by boat, and the witnesses
priced that work:

| what | as printed | a ton (at 25 cwt 2 qrs 4 lb the London chaldron) |
|---|---|---|
| the Tyne's keels, staith to the colliers at anchor, with the custom house's charges (one cargo of July 1829) | £6 0s 8d for 47 London chaldrons | 24.1d |
| the Pool of London, collier at anchor to a wharf: lighterage 1s 3d, wharfage 6d, the whippers 3s a score, a chaldron | 22.8d a chaldron | 17.9d |
| lighterage alone in London, "according to where they go to" | 1s to 2s a chaldron | 9.4d to 18.8d |
| a gas company's contract: landing, lighterage, a quarter mile's cartage and putting into store | 3s 6d a chaldron | 32.9d (carting in it) |
| a harbour, for comparison (A, 1830, above) | 22.9d a ton at each port | 22.9d |

The weight of the London chaldron is the witnesses' own: "the Average of
Eighty-three Ships Cargoes ... gave the Weight of Twenty-five Cwt. Two
Qrs. and Four Pounds per London Chaldron" (others in the same minutes say
24 to 27 cwt; by the Newcastle chaldron of 53 cwt the Tyne's figure is
24.8d). What is left out: the City's metage and market dues (a tax), the
porters' carrying from the wharf (the road's work, which the graph charges
by the step), and, as in all of A's figures, insurance and the time lost
to tides and weather.

The landing's charge is the Tyne's **24.1d a ton**: it is the loading of
a ship that lies off the shore by boat, which is what the graph's edge is,
and with the keel's river miles in it it is if anything too dear for the
handling alone. In the cost graph's units that is **0.78** (5.2 km of
turnpike), for the harbour's 0.74 (4.9 km) and the old beach's 4.0 (27 km).

**One charge, not two.** The figures read differ from one another and from
a harbour's fee by far less than a factor of two, so the graph keeps one
landing charge. That a landing costs only a twentieth more than a harbour
agrees with A itself, whose 1830 network charges its one port fee at 479
loading places, creeks and harbours alike. What a harbour gave was not a
cheaper ton but room for bigger ships, shelter and saved tides: Sussex's
beach trade moved into the harbours as they were improved ("The Shoreham
improvements ensured the transfer of the bulk of Brighton's beach trade to
the harbour by 1830", Farrant), and ships at the beach ports stayed small
(66 tons on average in 1841, against 100 at the improved harbours).

**The bar** between a lake and the sea is two landings under the switch,
1.55: the load is taken off the boat and put on the ship again, which is
what going round by a cell of land beside both already cost. With it,
`BEACH_COST` is unused while the switch is on; once the switch is on in the
game, it can go.

**Built quays** are built since 15 December 2026, behind their own switch,
`ports.enabled`, off in the game's rules and on in the experimental ones
([ports.md](ports.md)). Under it the town's harbour that nobody built goes:
every shore cell, a town's own included, is a landing unless a work stands
there, and the edge between a cell and the water costs what its berth
charges in the year, the handling with its dues and the ship's time there,
read from `data/ports.toml`. A quay, later a dock and from 1966 a terminal,
is a road works a town's harbour trust puts in hand where its trade pays for
it by the bridges' test. As this page said before, a quay matters by the
ships it lets in and the time it saves: the landing's charge stays 24.1d with
three days of a small ship's time on it, and a built berth's falls as cranes
come and larger ships use it. The sea's ton-mile stays the coasting trade's
of 1830: on this region the ends are most of a voyage's cost (ports.md, "The
voyage table"). With the switch off nothing here changes.

**Sources read directly** for this part: the House of Lords' minutes of
evidence on the coal trade, 1, 6, 13 and 27 March 1830 (on British History
Online, lords-jrnl vol. 62, pp. 1466 to 1492); J. H. Farrant, "The
seaborne trade of Sussex, 1720-1845", Sussex Archaeological Collections
114 (1976), pp. 97 to 120, which gives no charge a ton but the place of the
beach trade; and A again for its port fee and its 479 loading places. Not
open to me: Armstrong and Williams, Ville, Bagwell. No figure from memory
is used.

**What it does.** Measured on 10 December 2026, the gate's eight areas
from both starts to 2050, with the switch on, against the switch on
without landings (main of that day), and the probe
`examples/modes_probe.rs` (`--on-only` for this build's runs). Off, it is
main to the digit: 0 of 1,269 facts differ on the settled island and 0 of
1,268 from landfall.

Canals along a coast, summed over the eight areas (as counted above):

| | off | on, no landings | on, landings |
|---|---|---|---|
| settled, beside the sea / along the shore, 1900 | 96 / 56 | 53 / 29 | 12 / 4 |
| settled, the same, 2050 | 99 / 59 | 70 / 40 | 19 / 8 |
| landfall, the same, 1900 | 39 / 24 | 14 / 10 | 6 / 3 |
| landfall, the same, 2050 | 39 / 24 | 26 / 16 | 10 / 7 |
| planet 12, settled, the same, 1900 | 54 / 28 | 19 / 11 | 2 / 0 |

Canals and railways, km summed over the eight areas, and the coasting
trade's share of the ton-km (the probe's sums):

| | off | on, no landings | on, landings |
|---|---|---|---|
| settled, canal km 1850 / 1900 / 2050 | 2,332 / 2,778 / 2,924 | 2,080 / 2,346 / 2,548 | 1,580 / 1,674 / 1,804 |
| settled, rail km 1850 / 1900 / 2050 | 4,256 / 10,502 / 15,318 | 5,056 / 11,478 / 14,934 | 5,792 / 9,720 / 15,050 |
| settled, sea's share 1800 / 1900 / 2050 | 0.24 / 0.03 / 0.02 | 0.56 / 0.24 / 0.24 | 0.64 / 0.43 / 0.51 |
| landfall, canal km 1850 / 1900 / 2050 | 1,214 / 1,268 / 1,294 | 1,388 / 1,618 / 1,926 | 1,502 / 1,568 / 1,788 |
| landfall, rail km 1850 / 1900 / 2050 | 1,120 / 9,820 / 14,632 | 2,322 / 10,400 / 15,926 | 2,682 / 10,112 / 15,560 |
| landfall, sea's share 1800 / 1900 / 2050 | 0.33 / 0.04 / 0.03 | 0.64 / 0.27 / 0.20 | 0.79 / 0.46 / 0.67 |

So the canals along a shore go: on planet 12's eastern strip, where the
question was first asked, none is left by 1900, and over the eight areas
four in five of those the sourced numbers had left go too. The coasting
trade carries close to half the ton-km in 1900 and, from landfall, two
thirds in 2050, which is more than I would expect of history; I have read
no source for its share after 1830, so it is said here and not judged.

**What remains, and why.** Twelve links beside the sea in 1900 on the
settled island (four along the shore), in four areas (6, 7, 11 and 12).
The one looked at in a picture, area 6's, is the last miles of a canal from
inland that keeps to the water along a firth's shore and up a narrow inlet
to its town. It stays because a load already on a canal's boat pays the
wharf and a landing to go on by ship (1.2 together, fifteen steps of
canal), so the canal keeps it for its last thirty kilometres, as a lighter
kept to inland water rather than face the sea. Planet 12's, which come
back after 1900 (nine beside the sea and four along the shore by 2050),
lie at cells x 66 to 69, y 83 to 86 and were not looked at; nor was any cut that
saves a passage round a cape found or ruled out.

**What else moved** (the sweep's `--compare` against on without landings):
of 4,843 facts on the settled island 4,417 differ, 2 starred, both queues
of the haulage rule; from landfall 4,384 of 4,845, none starred. The
standing check, on with landings against on without: settled 11 of 12
inside, `rail_km_1900` outside (1,431 for 1,213 km, -21 per cent; area 21
has no railway by 1900); landfall 9 of 12, `pop_1850` (+16 per cent),
`pop_1900` (+24 per cent; planet 12 +135) and `towns_1900` (15.5 for 12.6)
outside. The colony grows faster along its shores, as a cheap landing
brings more of the coast within reach. The colony's check falls from 14
of 24 to 13: people in 1900 (498,065 met, 605,907 above the band of
100,000 to 500,000) and years of hunger 1901 to 2050 (0 for 0.2, two areas
a year each) are lost, the cost of living's least over three years to 1900
(0.69 for 0.71, against 0.70 or more) is gained. The written check: 12 of
29 for 14 settled, 14 of 25 for 11 from landfall.

## Why the colony moves

Traced on 10 December 2026, with landings in, so that the decision to switch
it on can rest on causes and not on guesses. Every fact below was measured
on the gate's eight areas, from both starts, to 2050, off and on, and set
area by area: a fact "moves" where the mean of its eight moves is more than
two standard errors from nothing (t, below). The causes were found with the
probe `examples/modes_trace.rs` (people, settlers, the living, the grain's
price and the founding of towns at marks, and every hungry town with what
its grain did), with sweeps in which one part of the sourced carry was set
back to the port's (a build for the probe only, not kept), and with sweeps in
which a rule was switched off in both arms.

| fact | start | off | on | t | on, after the mend | t |
|---|---|---|---|---|---|---|
| people, 1800 | landfall | 44,690 | 61,960 | +4.5 | 61,460 | +4.3 |
| people, 1850 | landfall | 150,470 | 220,650 | +4.8 | 215,980 | +4.4 |
| people, 1900 | landfall | 375,320 | 605,910 | +3.1 | 551,870 | +4.4 |
| people, 2050 | landfall | 1,102,730 | 1,795,000 | +4.3 | 1,662,000 | +3.8 |
| towns, 1900 | settled | 12.75 | 10.38 | -2.9 | 10.38 | -2.7 |
| towns, 1900 | landfall | 18.0 | 12.6 | -3.5 | 13.4 | -3.5 |
| hungry years a run | landfall | 0.5 | 1.75 | +0.8 | 0.125 | -1.0 |
| hungry years a run | settled | 0.375 | 0.625 | +0.5 | 0.75 | +1.4 |
| first railway | landfall | 1850 | 1845 | -2.1 | 1848 | -0.8 |
| first railway | settled | 1857 | 1844 | -1.5 | 1843 | -2.1 |
| railway km, 1900 | landfall | 1,224 | 1,255 | +0.3 | 1,203 | -0.2 |
| railway km, 1900 | settled | 1,309 | 1,213 | -1.0 | 1,281 | -0.3 |
| carters a 1,000 weight-cells, 1800 | landfall | 0.077 | 0.023 | -6.8 | 0.024 | -6.3 |
| carters a 1,000 weight-cells, 1800 | settled | 0.060 | 0.028 | -11.6 | 0.028 | -9.9 |
| the colony's check | landfall | 15 of 24 | 13 of 24 | | 15 of 24 | |

The numbers before landings, in the brief that asked for this work, were
famine years 0.1 for 2.2 and railway km +25 per cent from landfall; with
landings in, neither moves by more than chance.

**The sea's own rate does nearly all of it.** Set back to the port's 0.22 a
step with everything else sourced, it takes back 14,170 of the 17,270 more
people in 1800 from landfall, 52,470 of 70,180 in 1850 and 184,000 of 230,600
in 1900; all of the towns lost from landfall (5.75 of 5.4) and most on the
settled island (2.0 of 2.4); and 0.045 of the 0.054 fewer carters in 1800.
The harbour and landings, and the rivers and canals, each set back alone,
take back less (the parts are not additive).

**The people from landfall: an honest path.** In the order the quantities
move: the coast's farms come near the harbour by cost, and the sea carries
0.80 of the colony's ton-km in 1750 (off 0.47); the grain's price at the
towns falls (0.73 for 0.86 in 1750, 0.23 for 0.35 in 1770, 0.08 for 0.14 in
1800, the mean over the areas weighed by people); so the living a head rises
(2.53 baskets for 2.15 in 1750, 3.08 for 2.74 in 1780); so the settlers'
pull, the living over that abroad less one ([immigration.md](immigration.md)),
rises from about 0.43 to 0.69, and the settlers a year with it (+32 per cent
in 1760, +45 in 1770, +59 in 1800), who come young and have children. With
the settlers switched off in both arms the switch lifts the people only 8 to
12 per cent; with the far cost off it still lifts them 39 to 54 per cent,
and with the frontier's births off 35 to 48: so the far cost was not the
cause, as was guessed when the switch was built, and four fifths of the lift
is the settlers. History has it so: "In our North American colonies, the
plantations have constantly followed either the sea-coast or the banks of
the navigable rivers, and have scarce anywhere extended themselves to any
considerable distance from both" (Adam Smith, *The Wealth of Nations*, 1776,
Book I, chapter III, read directly). How steeply the settlers answer to the
living is the immigration rule's, not this switch's.

**Fewer towns: an honest path.** A market town is founded where the carting
it would save a district is worth 0.08 of the district's wages
([people.md](people.md)). With the water cheap the saving falls: the best
district's saving over its wages, settled, was 0.19 in 1750 and 0.11 in 1870,
and is 0.13 and 0.05 on; the districts that pass were about three in a year
in the 1750s and 1760s and are one or two. The towns lost are mostly inland,
whose districts now reach the old markets by river, canal and the sea (9.5
inland towns in 1900 for 7.6, settled). Tidewater Virginia is the history:
its plantations shipped from wharves of their own on the rivers, "There was
no economic incentive in Virginia to centralize settlement", and for 125
years the capital was its one town of note (Virginia Places, "Colonial
Shipping and Town Development in Tidewater", read directly).

**Fewer carters: an honest path.** The carters are the carting bill over the
wage, and the bill of a ton-cell by sea is a thirty-third of what it was.
Smith again: a broad-wheeled waggon with two men and eight horses takes four
tons from London to Edinburgh and back in about six weeks, and a ship of six
or eight men in about the same time two hundred tons to Leith: a twelfth to
a seventeenth of the hands a ton. The written check's ratio, 1800 over 1750,
moves less (0.47 for 0.40 settled), and the carters' share of hands in 1900
hardly at all (0.062 for 0.054).

**The first railway.** From landfall it came 5.4 years sooner, with the
colony's size (the sea's rate set back returns both); after the mend it
moves 2.1 years, not more than chance. On the settled island it comes 13.5
years sooner after the mend (t -2.1), as the island finds the locomotive
sooner (11.5 years, t -1.4); why the invention comes sooner was not traced.

**The hungry years: a fault, not this switch's.** From landfall the hungry
years were 0.5 a run off (planet 6, Etherside, 1839 to 1842) and 1.75 on
(planet 23, Walhope, twelve years from 1853 to 1866; and a year each on 11
and 12 after 1950): one area each, not more than chance. Walhope is a young
upland town founded in 1848, its wage 0.31 to 0.5 a month when the island's
was 0.60, its households living on 0.77 to 0.96 of a bare living, its people
falling from 542 to 173. Its merchants held two or three months of grain
throughout, the harvest was ordinary (0.93 to 1.19), and grain landed from
the nearest towns cost within a tenth of its own: the grain was there and
carriage could bring more. Its people went short because they could not
afford it. Etherside, with the switch off, is the same. So cheap carriage
does not cause the hunger; it moves which town and area falls into a fault
of the founding and the people's rules: a town founded where its wage cannot
buy a bare living, and kept so for years. It is written up as a fault, not
mended here.

**The mend.** One fault of this switch was found and mended: a journey's
time on the water ([What it does](#what-it-does), above). Under the switch a
journey by sea of 100 km took a third of the time of one 2 km step on foot,
because the far cost read the sea's freight a ton as a journey's time. With
the mend, from landfall, the people are 0.8 per cent fewer in 1800, 2.1 in
1850 (t -3.1) and 8.9 in 1900 (t -1.3); on the settled island nothing moves
by more than chance. Off, 0 of 1,271 facts differ settled and 0 of 1,269 from
landfall.

**What stays outside the standing check with the switch on**, against the
game with it off (`sweep --standing --compare`): settled 10 of 12 inside,
from landfall 7 of 12. Each, with its cause:

- `pop_1800`, `pop_1850`, `pop_1900`, landfall (+44, +48, +49 per cent, every
  area up): cheap coasting brings the coast's grain to the harbour, the
  living rises, and the settlers come faster;
- `towns_1900`, both starts (-16 per cent settled, -25 per cent from
  landfall): a market saves less carting where the water is cheap, so fewer
  are founded;
- `rail_km_1900`, settled (+15 per cent by the areas' shared move, -2 per
  cent by the mean, t -0.3): one area's small railway (planet 23, 0 to 396
  km) carries the shared move; not moved by more than chance;
- `rail_first_year`, landfall (-2.1 years against a tolerance of 1.5, t
  -0.8): not moved by more than chance.

The colony's check is 15 of 24 on, as off: people in 1900 (551,873, above
the band of 100,000 to 500,000) and years of hunger 1901 to 2050 (0.1, one
area a year) are lost; years of hunger 1770 to 1900 (0 for 0.5) and towns in
1900 over the settled island's (1.33 for 1.51, inside 0.5 to 1.5) are
gained. The hunger rows move with which area's history the fault falls in.

## Switched on

On 11 December 2026 `carting.sourced` was switched on under the game's rules
(`CartingParams::game()`); `CartingParams::default()` keeps it off, so the
bare island of the core's table (`params::every_rule_off`) and a run's
parameters file written before that day, which does not name it, still run
on the port's water. The tests' frozen island (`params::test_island`) is the game's
rules on the island maker's land, and so has it on.

**What it moved**, measured on the gate's eight areas from both starts to
2050 against main of that morning (`sweep --seeds gate --start
settled,landfall --end-year 2050 --standing`, run once with main's program
and once with the switch on, set area by area; t as above):

| fact | start | before | on | t |
|---|---|---|---|---|
| people, 1800 | landfall | 44,690 | 61,460 (+38%) | +4.3 |
| people, 1900 | landfall | 375,300 | 551,900 (+47%) | +4.4 |
| people, 2050 | landfall | 1,103,000 | 1,662,000 (+51%) | +3.8 |
| towns, 1900 | settled | 12.75 | 10.38 | -2.7 |
| towns, 1900 | landfall | 18.0 | 13.4 | -3.5 |
| first railway | settled | 1857 | 1843 | -2.1 |
| railway km, 1900 | settled | 1,309 | 1,281 | -0.3 |
| people, 1900 | settled | 398,000 | 391,200 | -0.4 |
| the sea's share of the ton-km, 1900 | settled | 0.03 | 0.40 | |
| the sea's share of the ton-km, 1900 | landfall | 0.04 | 0.43 | |
| canal km, 1900, summed over the eight | settled | 2,778 | 1,978 | |
| canal km, 1900, summed over the eight | landfall | 1,268 | 1,338 | |
| canal links beside the sea / along the shore, 1900, summed | settled | 96 / 56 | 16 / 5 | |
| the same | landfall | 39 / 24 | 0 / 0 | |
| the same, planet 12 | settled | 54 / 28 | 10 / 4 | |

(The shares, the canals and the links are `examples/modes_probe.rs` to
1900, which runs the eight areas with the switch off and on.) These are the
numbers of [Why the colony moves](#why-the-colony-moves) after the mend, to
the digits it gives: nothing moved that the trace had not named. The
written check falls from 14 of 29 to 13 on the settled island and stays at
14 of 25 from landfall; the colony's check stays at 15 of 24; the growth
after 1900 is met on both starts, as before. A run takes the same processor
time (to 2050: settled 110 s for 113, landfall 135 s for 133).

**The standing check** against main: on the settled island `towns_1900`
(-16 per cent, the areas' shared move) and `rail_km_1900` (+15 per cent
shared, -2 per cent by the mean, carried by planet 23's small railway) are
outside; from landfall `pop_1800`, `pop_1850`, `pop_1900` (+44, +48 and +49
per cent, every area up), `towns_1900` (-25 per cent) and
`rail_first_year` (-2.1 years, carried by planet 23's 21 years) are. Each
has its cause above.

**Tests held with it off.** Fourteen cases that lean on one island's
history are played with `carting.sourced` off by name and say so in their
comment: canals.rs, carriage.rs, carting.rs, chronicle.rs, courses.rs
(two), edits.rs, far_cost.rs (the journey before the motor, whose premise
is the carting's path), landfall.rs, lorry.rs, people.rs, power.rs,
sweep.rs and towns.rs.

**What the switch leaves unread.** With it on, the old numbers are read in
one place in the game: `transport::RIVER_COST`, `SEA_COST` and
`canals.cost` are a journey's time on the water (`far::journey_paths`,
through `carting::port_carry`); `RIVER_COST` is also the river a graph
built with no carry says it has (`Graph::new`, on graphs nothing floats
on). `PORT_COST`, `BEACH_COST`, the canal's 0.13 in `transport::CARRY` and
`canals.wharf` are read by nothing in the game. Deleting them and the switch
is a later cleanup: the journey's three times on the water need a name of
their own first; the field must still be read from older runs' parameters
(`deny_unknown_fields`), or such runs refused; and the bare island's
reference moves onto history's water when the switch goes.
