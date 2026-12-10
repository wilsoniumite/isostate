# What each way of carrying costs, read from history

The switch is `carting.sourced`, off under the game's rules (it was built
on 10 December 2026 and waits for the decision whether to switch it on). The
code is `transport::Carry` and `Carry::sourced`, `carting::carry`, and the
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
would follow, and it needs a source for its charge.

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
