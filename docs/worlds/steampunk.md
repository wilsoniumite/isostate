# A steam world

Begun 8 December 2026 (README.md here says what a world is). Coal and steam
are never displaced: there is no electricity, no electrical goods, no oil and
no fertiliser, and machines of brass and steam come early in their place. It is
our history of ideas rewritten, and it asks whether another history of ideas
can be written as data.

## The files

`data/worlds/steampunk/`:

- `params.toml`: leaves out electricity, electrical goods, oil and fertiliser
  (`tree.leave_out`), and with them the coal power station, the electrical
  works, oil from coal and the nitrogen works; lays `tree.toml` over the tree;
  reads `tasks.toml` for the machines; and switches the tending machines on,
  which are off under the game's rules.
- `tree.toml`: the world's differences. The motor vehicle becomes the steam
  wagon (about 1875), the moving line the line shaft (1880), the automatic
  machine clockwork automata (1890); two ideas of its own, the difference engine
  (1850) and the analytical engine (1890); modern medicine waits on the chemists
  alone.
- `tasks.toml`: the game's file down to its machines, then eight machines all
  run on coal: the steam hoist from 1830 (the game's stand-in found in its own
  time, not in 1901), the traction engine and the steam harvester on the land,
  the difference and analytical engines in the counting houses, the line shaft
  and the automata in the works, and the steam wagon on the roads.

The thresholds are machinery made since 1750, read off the game's eight gate
regions: the mean region has made about 60 thousand units by 1830, 290 thousand
by 1860, 780 thousand by 1880 and 1.3 million by 1890. Each machine's plant,
minders, life and `scale` are those of the game's machine it stands in for;
only what it runs on is changed. Nothing has been fitted.

There are no airships. A way (a canal, a railway, a road) is code, not data
(`canals.rs`, `railways.rs`, `highways.rs` and others), so a way that ignores
the ground needs the core to learn ways as data first: step 3 of the order
toward a stable core (BACKLOG.md, "Ways as data").

## What was run

The gate's eight regions under the game's rules with six families, 1750 to
2050, each set beside a sweep of the game on the same regions (8 December,
1,283 s on four threads while the machine was also building; the sweeps
themselves were not kept).

### Probe 1: the tree as it was in 1900, played to 2050

`--set tree.stage=1`. No content after 1900 at all: no electricity and no oil,
but no medicine, care, offices or steel frame either. 213 s.

The people die out. They are 522 thousand in 1950, then 152 thousand in 2050
against the game's 527 thousand, lower on all eight. Schooling rises to 12.4
years and children a woman fall to 1.76, as in the game; life at birth stays at
48 against 73.5. Deaths are 27.8 a thousand and births 11.4. The first half of
the demographic transition comes by the calendar (the schools acts from 1900,
`state.book_from`) and the second by ideas this tree does not have, so a world
without the ideas gets only the half that lowers births.

*The cause, tried:* the same with the acts held back past the run's end
(`--set state.book_from=2100`), set beside probe 1. Schooling stays at about 6
years (12.4 with the acts), children a woman at 2.9 (1.76), births 20.8 a
thousand against deaths 21.7 in 2050, and the people hold at some 600 thousand
(630 thousand in 2000, 596 thousand in 2050) where probe 1 has 152 thousand,
more on all eight. With life at birth near 47, that is a still, pre-modern
people: what the agrarian world wants for its base.

### Probe 2: steam forever, the leaving out alone

The game's tree with electricity, electrical goods, oil and fertiliser left
out, and their four works with them (made as a file by hand before
`tree.leave_out` existed; the same content). Medicine stays but for its last
idea, which waited on electrical goods. 287 s.

It runs whole and comes to a stationary state. To 1950 it is the game: people
684 thousand against 687, the wage, the towns and the railway within a few per
cent. After that it stops growing. The chained real wage is 16.4 times 1750's in
2000 and 16.3 in 2050, where the game's goes on from 19.0 to 22.6, lower on all
eight; there are 485 works in 2050 against 715, fewer on all eight; and the
people are 425 thousand against 527, with life at birth 65 against 73.5. No
machine takes a clerk's or a judge's work, since the office machines and
computing were made of electrical goods.

### Probe 3: the steam world

`--params data/worlds/steampunk/params.toml`, on the worlds' build of 8 December. 299 s.

**It runs whole, and nothing binds.** The books balance to the same ten places
as the game's (goods 1.8e-10, incomes 5.7e-15). No price spends a month at its
bound but care's (0.02 of months, as in the game), where the game's electricity
sits at its ceiling a quarter of its months and electrical goods over a third.
The price swings of grain, iron, rails, cloth and timber are the game's to the
second place.

**It is richer than ours.** To 1900 it is the game in people (397 thousand
against 394) and in the share in towns, with more works (863 against 729, more
on all eight). Then the chained real wage is 18.2 times 1750's in 1950 against
12.1, higher on all eight; 25.6 against 19.0 in 2000, higher on all eight; and
25.9 against 22.6 in 2050. The people are 579 thousand against 527, living 77
years against 73.5. The railway is the game's (1,950 km in 2050 against
1,973), as it would be with no airships.

*Measured again on Windows when the worlds landed* (10 December, regions 7
and 22 to 1950, beside the game on the same two): the chained real wage 20.0
times 1750's in 1950 against 16.2, higher on both; 887 thousand people
against 846; 1,774 works against 1,356; machines do 67 per cent of the works'
clerking against 22. The books balance (goods 1.6e-12, incomes 4.7e-15).

**Where the wealth comes from.** The machines are found about when they were
aimed, each over decades from one region to another, as the game's own are
(its electric drive from 1901 to 2038):

| machine | found, mean [least .. greatest] | share of its work when found | the game's machine, when found |
|---|---|---|---|
| steam hoist | 1835 [1819 .. 1869] | 0.000 | 1923, - |
| difference engine | 1865 [1838 .. 1926] | 0.018 | office machines 1939, 0.075 |
| traction engine | 1875 [1851 .. 1931] | 0.002 | tractor 1956, 0.324 |
| steam harvester | 1889 [1864 .. 1950] | 0.004 | combine 1969, 0.264 |
| steam wagon | 1892 [1868 .. 1956] | 0.006 | lorry 1958, 0.221 |
| line shaft | 1896 [1876 .. 1942] | 0.099 | never |
| clockwork automata | 1906 [1888 .. 1967] | 0.195 | never |
| analytical engine | 1906 [1875 .. 1975] | 0.245 | computing 1977, 0.279 |

The machines of the land and the road take almost nothing: at the wages of
the 1870s and 1880s a machine that burns coal does not pay against a
labourer. The engines in the counting houses and the automata in the works take
a fifth to a quarter of their work at once, as the game's fitted machines do,
and by 1950 machines do 55 per cent of the clerks' work. So the steam world's
wealth is its counting houses and its works, seventy years early, and not its
fields. None of the machines has been fitted (their `scale` is the game's), so
this says what these machines at these costs do, not what a steam world must.

**And it comes to rest.** As in probe 2, the wage stops growing once the
world's last idea is in: 25.6 in 2000 and 25.9 in 2050.
