# Medicine as three ideas

Switch: `people.medicine`, on in the game's rules, acting wherever the people
are kept by age (`people.enabled`, [played.md](played.md)); it may be thrown in
a running island. Code:
`ages::medicine` and `ages::hazards` in `src/ages.rs`; the three ideas in
`data/content.toml`, each with its `medicine` line; `tree::content` lays them;
`tech::discovery` and `abroad::sea` seek them. Test: `tests/medicine.rs`. Built
4 December 2026 as piece S3 of step 2 of the order of work toward a stable
core (people kept by town and age).

## What it is for

With the people kept by age, each year of age dies at a hazard that falls
with food and with medicine ([played.md](played.md), "What it does").
Medicine is three ideas of the tree, found as the tree finds every idea
(on what the island has made since 1750, [tree.md](tree.md)) and spread from
town to town as every idea spreads. A town's hazards read what that town
knows. A poorer island, or one slow to make the good an idea is found on,
finds it later; a calendar could not say so.

## The three ideas

| idea | found on | aimed at | the aim's source |
|---|---|---|---|
| `germ_theory`, Vaccines and the germ theory | glass made since 1750 | 1880 | the germ theory was settled in the 1870s and 1880s: Pasteur's work on fermentation and putrefaction (1857 to 1865), Lister's antisepsis (1867), Koch's anthrax (1876) and tuberculosis (1882), Pasteur's rabies vaccine (1885); diphtheria antitoxin followed in 1894 (from memory). The middle of that run is 1880 |
| `antibiotics`, Antibiotics | soap and chemicals made since 1750 | 1940 | Domagk's sulfonamide, Prontosil (1935); penicillin made in quantity from 1943; streptomycin (1944) (from memory). 1940 is the middle of the run |
| `modern_medicine`, Modern medicine | electrical goods made since 1750 | 1970 | deaths from heart disease and stroke in the rich countries began to fall in the late 1960s, after the drugs for high blood pressure (from the late 1950s), the coronary care unit (from 1962), beta blockers (1964) and bypass surgery (1967) (from memory). 1970 is the start of that fall |

**Each is found on one good**, as the verdict decided (one threshold each):

- the germ theory on **glass**: the microscope and the laboratory's glassware
  are what the germ theory was seen through;
- antibiotics on **soap and chemicals**: the sulfonamides came out of the dye
  works' chemistry, and penicillin out of the chemists' deep tanks;
- modern medicine on **electrical goods**: the X-ray, the cardiograph, the
  monitors of the coronary care unit and dialysis.

**The aims are dates in another unit.** A threshold of so many units made is
read once so that the idea comes near its historical year on the median
island, and that is a date-aim of the tree's kind, as every idea of the tree
is until step 4 of the order of work ("Knowledge and the clock") makes the
dates causes. The aims and the goods above were written on this page before
any island's people were read under them; the thresholds below were read once
off a sweep with the people played (S1 and S2 on), never after a table of
people was seen.

## How far each lowers the hazards

The hazard of each broad group (children, the working ages, the old) at a bare
living with nothing known of medicine is the setting `ages.hazard`, and food
and medicine lower it (`ages.food` is how far full food lowers it, both read
from life tables on [played.md](played.md), "The bare living"):

```
hazard_g = hazard_g x exp(-(food_g + sum over ideas of strength_g x know)  x fed)
           + crowding's toll_g
```

`know` is how much the town knows of the idea, 0 to 1 (`State::know`, as the
tree spreads it), and `fed` is the town's food from nought at a bare living to
one at six times it (`ages.food_full`): a town reaches an idea as far as its
food is full, so a poor town gains less of it. The form is the one the
calendar's waves had until this piece, with the town's own knowledge in place
of the year.

### The strengths, read as one chain of life tables

Since piece "the hazards read again" (4 December 2026) the nine strengths are
read from life tables, as `ages.food` is, and not from the calendar. Each idea's
strength in a group is the log of the ratio of that group's hazard in one table
to its hazard in the next, so that a fed town that knows an idea whole dies as
the later table's people did. The tables form one chain, and each idea takes
the fall from where the one before left off:

| link | from | to | life at birth, from and to |
|---|---|---|---|
| the base | | Farr's healthy districts of England and Wales, 1849 to 1853: the fed table already in the game, `ages.food`'s top (Coale and Demeny's West, both sexes, at life 49; [played.md](played.md)) | 49.0 |
| vaccines and the germ theory | the base | England and Wales, 1930 to 1932, the last English table before the sulfonamides (Prontosil, 1935) | 49.0 to 60.3 |
| antibiotics | 1930 to 1932 | England and Wales, 1950 to 1952 | 60.3 to 68.5 |
| modern medicine | 1950 to 1952 | England and Wales, 2017 to 2019, the last three years before 2020 | 68.5 to 81.3 |

**The tables of England and Wales** are the Office for National Statistics'
own: "Past and projected numbers surviving at exact age (lₓ) from the
2022-based England and Wales life tables", period tables by single year of
age, 0 to 125, 1841 to 2072 (published 6 January 2026; history from the
registrations of deaths and births and the mid-year estimates to 2023; Open
Government Licence). A three-year table is the mean of its three years'
probabilities of dying at each age; both sexes the mean of the men's and the
women's, as the West tables of both sexes are read. Not the West family: it
stops at a life of about 77, and it puts the late fall on the wrong ages.

**The reading** is people-1's for `ages.food`. Each table's yearly probability
of dying is taken in the game's seventeen groups (0 to 4, ..., 75 to 79, and 80
and over, the open group at the table's own life at 80), and each broad
group's hazard is read so that the table's deaths in that group, in its own
stationary people, are kept, with `PROFILE`'s shape inside the group:

```
HAZ_g = sum over the group's ages of p_a x L_a  /  sum of PROFILE_a x L_a
strength_g = ln(HAZ_g in the earlier table / HAZ_g in the later)
```

`p_a` is the table's yearly probability of dying in group `a`, `L_a` the years
its stationary people live there. The reader is a short script beside the
piece's notes, people-1's with the ONS's tables added.

| idea | children | working ages | the old | the groups' hazards, from and to |
|---|---|---|---|---|
| vaccines and the germ theory | 0.74 | 0.43 | 0.15 | 0.01611, 0.01251, 0.07924 to 0.00771, 0.00815, 0.06832 |
| antibiotics | 1.04 | 0.34 | 0.08 | to 0.00274, 0.00579, 0.06290 |
| modern medicine | 2.05 | 1.01 | 0.67 | to 0.00035, 0.00210, 0.03227 |

The children's strength of modern medicine is the largest of the nine: their
hazard fell eightfold from 1950 to 2019 (infants' deaths from about 30 a
thousand to about 4). In years of life the old's fall counts for more.

**The steps they give.** At full food, with no crowding, a town that knows
none, one, two or all three of the ideas lives (single years of age, as the
rows are played; the game's settings, as rounded; full food is the same table on either reading of the bare living):

| known | life at birth | the table's | the gap |
|---|---|---|---|
| none | 48.4 | 49.0 | -0.6 |
| the germ theory | 59.3 | 60.3 | -1.0 |
| and antibiotics | 66.8 | 68.5 | -1.7 |
| and modern medicine | 80.2 | 81.3 | -1.1 |

(Until 4 December 2026's move these were 48.3, 59.2, 66.7 and 80.1, on England
about 1681's bare living; the fed table's rounding is all that differs.)

Each step is a year or two under its table, for one reason: `PROFILE` keeps
one shape of deaths within each broad group, and the tables' shapes change.
In 1950 to 1952 the young adults die at a quarter to a third of the reading
and those of 55 to 64 at one and a half to two and a half times it; spread
evenly, the same deaths take more years of life.

**Sanitary reform is drains.** The calendar's first wave was "sanitary reform
and vaccines", and sanitary reform is in the game as crowding's toll, which
falls as drains and clean water come with income (`peopling::drains`, read
by `ages::crowd`). The chain does not take it from the first idea: drains act
on the toll, which only crowded towns pay, and the chain's base is the
uncrowded people's (Farr's healthy districts), whose deaths drains never
reached. So the first idea carries all of the uncrowded people's fall from
1850 to 1931, and drains carry the crowded towns' extra deaths, as they did
beside the whole wave before piece S3.

**What the chain costs, named.**

- **Each idea takes all of a span's fall.** What income, smaller families,
  housing, the health service and every lesser cure did between two tables is
  given to one idea. England's life is then no independent ruler for the
  steps, as it is not for `ages.food`.
- **The overshoot of 1880 to 1910 shows plainly.** The germ theory is found
  from 1858 to 1890 and known whole within a generation, so a fed island lives
  as England did in 1931 some decades before England did. That is step 4's to
  mend, with the staircase ("Knowledge and the clock": an idea taken up
  slowly, a stream of lesser ones); no weaker strength is chosen here to hide
  it. How large it is, is measured below.
- **The tables are of all England and Wales**, towns included, while the base
  is the uncrowded people's. The towns' extra deaths in 1931 and after are
  small (drains are done by then on every island), so the error is small and
  makes the later links a little weak.

The calendar's waves (`ages::MEDICINE`, gone on 4 December 2026), which these
nine replaced, had no source: they came in as a stand-in on 20 November 2026 and were reckoned to fit
the game's runs to 1900 and England's rates after. The first idea's row was
that wave cut by city shares (Cutler and Miller 2005); that reading went with
this piece, since the cut came off deaths drains never reach.

**`R0` is read with nothing known.** The births' rate of reproduction
([births.md](births.md)) is computed from the hazards at a bare living with
nothing known of medicine, and stays so: it is read with no ideas known,
whatever the island knows, or it would fall as medicine spreads and births
with it. The rows made at the start are the stationary people of the same
hazards.

## Laid only while the people are kept by age

The three ideas are written in `data/content.toml` at stage 6, each with its
`medicine` line, and `tree::content` lays an entry with a `medicine` line only
when the people are kept by age. With the game's people off neither the
content nor a run's record holds them.

While the people are kept by age the ideas are in the content, and:

- **they are sought only while `people.medicine` is on**, and each draws its
  numbers afresh from the seed, its name and the year (`rng::idea_stream`), as
  the tending ideas and care's do, so that the tree's own stream, and every
  other idea's find, stand as they were;
- **with it on**, a town's hazards read its knowledge of the three;
- **with it off**, they are not sought and come by no sea, and the hazards
  read no medicine at all (`ages::medicine` gives nothing): the fed table of
  1850 is the best a town does.

**Thrown in a running island.** `people.medicine` is not fixed at the start:
thrown off, the next year's hazards read no medicine; thrown on, the ideas are
sought from that year and the hazards read what the towns know of them.

**At landfall** the colony's ships bring ideas from abroad
([abroad.md](abroad.md)): abroad knows each idea of medicine from the year
`data/abroad.toml` gives, its aim above, and the colony learns it by sea as
it learns every other idea, or finds it first on its own make.

## Its numbers

| name | value | what it is |
|---|---|---|
| `people.medicine` | on | the switch |
| `germ_theory` | glass, 1,000,000 units | the threshold, a date-aim for 1880 |
| `antibiotics` | chemicals, 59,000,000 units | the threshold, a date-aim for 1940 |
| `modern_medicine` | electricals, 15,000,000 units | the threshold, a date-aim for 1970 |
| the strengths | the table above | three an idea, nine in all, in the content; read from the chain of life tables |

**How the thresholds were read.** Once, on 4 December 2026, off the sweep of
the settled islands 1 to 8 with the people played and the calendar's medicine
(the build before this piece):

```bash
isostate-core sweep --seeds 1-8 --rules game --families 6 --start settled,landfall --end-year 2050 \
    --set people.played=true --out runs/played
```

For each idea, its good's output since 1750 on each island, year by year, and
the tree's hazard of finding (`tech::discovery`: 0.18 a year times `p^4 / (1 +
p^4)`, `p` what has been made over the threshold) give each island's expected
year of finding; the threshold is the one at which the median island's is the
aim, to two figures. By the aims the islands had made 0.58 to 2.09 million
units of glass (1880), 47 to 72 million of soap and chemicals (1940) and 4.8 to
15.0 million electrical goods (1970). The expected years of the eight islands
were 1867 to 1888 for the germ theory, 1933 to 1945 for antibiotics and 1967 to
1996 for modern medicine: an island that makes few electrical goods finds it
late.

## What sixteen islands show

*Taken before 4 December 2026's move, when the people kept by age were the
switch `people.played` and medicine off meant a calendar of three waves
(`ages::MEDICINE`, gone with the move: git's history keeps it), the dates every
island's deaths fell on whatever it had made or learned. What the game does now is on [played.md](played.md),
"What eight islands show".*

```bash
isostate-core sweep --seeds 1-8 --rules game --families 6 --start settled,landfall --end-year 2050 \
    --set people.played=true --set people.medicine=true,false --out runs/medicine
```

These tables were taken under S3's strengths (the calendar's waves, the first
cut), before the chain; the chain's own are in "Under the chain" below.

On 4 December 2026, 32 runs, none failed. With `people.medicine` off every
fact of every island, 41,256 values on each start, is the build before this
piece's to the last digit: the three ideas in the content, unsought, move
nothing, and every other idea is found in its year. With the people not
played, the gate's two sweeps are `main`'s (none of 1,261 facts settled and
none of 1,243 at landfall differ), and both golden files hold.

**The year each idea is found**, with it on:

| | island 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | median | from first to last |
|---|---|---|---|---|---|---|---|---|---|---|
| germ theory, settled | 1865 | 1876 | 1871 | 1888 | 1865 | 1858 | 1890 | 1883 | 1874 | 32 years |
| antibiotics, settled | 1957 | 1926 | 1943 | 1948 | 1938 | 1935 | 1909 | 1947 | 1941 | 48 years |
| modern medicine, settled | 1968 | 1956 | 1973 | 1973 | 2018 | 1978 | 1980 | 1969 | 1973 | 62 years |
| germ theory, landfall | 1890 | 1891 | 1889 | 1888 | 1891 | 1885 | 1890 | 1883 | 1890 | 8 years |
| antibiotics, landfall | 1937 | 1926 | 1934 | 1948 | 1938 | 1935 | 1909 | 1945 | 1936 | 39 years |
| modern medicine, landfall | 1968 | 1956 | 1968 | 1973 | 1979 | 1978 | 1980 | 1953 | 1971 | 27 years |

The settled islands find each idea over three to six decades; the colony
finds the germ theory within eight years of the others, since its ships bring
it from abroad (known there from 1880) before its own glass would, and finds
the later two by sea or by its own make, whichever comes first.

**Life at birth** (years, the mean of the nine years round each year, the
mean of islands 1 to 8):

| | 1850 | 1880 | 1900 | 1920 | 1940 | 1950 | 1970 | 1990 | 2000 | 2020 | 2050 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| settled, the calendar | 41.4 | 48.7 | 55.8 | 60.5 | 64.7 | 68.5 | 71.9 | 75.1 | 77.1 | 79.9 | 81.3 |
| settled, the ideas | 40.5 | 48.6 | 53.6 | 55.8 | 58.1 | 61.3 | 67.8 | 76.0 | 77.5 | 77.8 | 79.1 |
| landfall, the calendar | 40.2 | 45.7 | 55.9 | 60.3 | 64.2 | 68.1 | 71.8 | 74.9 | 76.6 | 78.5 | 80.7 |
| landfall, the ideas | 40.1 | 43.9 | 51.8 | 55.8 | 58.5 | 63.1 | 69.6 | 77.3 | 78.9 | 78.4 | 79.1 |

Life is shorter under the ideas from 1890 to 1980, by up to seven years in
1950, for two reasons. The first idea is the calendar's first wave without
sanitary reform, a third of its strength for children and a half for the
rest. And each idea comes when the island finds it and spreads from town to
town in some fifteen to thirty-five years, where the calendar's waves rose
smoothly on every island at once. By 2050 every island knows all three, and
life at birth is 79.1 against 81.3: the difference is the sanitary part taken
out of the first wave, now left to drains.

**Life is a staircase.** A fully fed town that knows an idea whole has the same
hazards as any other, so once the food is full (from about 1900) life at birth
stands on three steps: 55 years with the germ theory, 66 with antibiotics too,
79 with all three, on every island alike. Between the steps it does not move.
On settled island 7, which finds the three in 1890, 1909 and 1980, life at
birth is 50.8 in 1900 (the calendar's 56.2), stands at 66 from about 1925 to
1980 (the calendar's rises from 61 to 74 across those years), and reaches 79
by 1995, past the calendar's 77 in 2000 and below its 81 in 2050.

**People** (thousands, the mean of islands 1 to 8, with the least and most):

| | 1850 | 1900 | 1950 | 2000 | 2050 |
|---|---|---|---|---|---|
| settled, the calendar | 291 | 591 | 1,149 (1,072-1,224) | 1,267 (1,171-1,349) | 1,016 (938-1,079) |
| settled, the ideas | 289 | 575 | 999 (875-1,103) | 1,043 (911-1,222) | 795 (690-912) |
| landfall, the calendar | 200 | 565 | 1,658 | 2,540 | 2,222 |
| landfall, the ideas | 197 | 539 | 1,416 | 2,198 | 1,870 |

Children a woman do not move (settled 3.94 and 3.95 in 1900, 2.06 and 2.07 in
1950, 1.70 from 1970 either way): births read nothing of medicine, and `R0` is
read with nothing known. The people are fewer by the deaths alone: 13 per cent
in 1950, 18 in 2000 and 22 in 2050 on the settled island.

**The peak of people moves.** Under the calendar every settled island peaks
in 1984 or 1985 (1.29 million on the mean island). Under the ideas they peak
from 1971 to 1995 (1.07 million): islands 5, 6 and 7, which find modern
medicine in 2018, 1978 and 1980, peak in 1971 to 1973; the other five, which
find it from 1956 to 1973, peak from 1988 to 1995. By 1970 births have fallen
to 1.70 children a woman everywhere, so the people stop growing once the
deaths of an ageing people pass the births; modern medicine, which is mostly
the old's (its strength is 0.85 for the old, 0.6 for children), holds the
deaths back, and where it comes before the turn the turn comes some twenty
years later. Under the calendar that medicine came on one date everywhere,
and so did the peak. At landfall the colony's peak hardly moves (2002 to 2015
under the ideas, 1998 to 2013 under the calendar): it is still filling its
land when the ideas come.

## Under the chain

*Taken as the section above, before the move.*

On 4 December 2026, after the strengths above and the bare living of
[played.md](played.md) were written and committed, four builds were played
alike, each with its own content built in (`sweep --content` does not reach
the ideas of medicine, which `tree::content` lays from the built-in file):

```bash
isostate-core sweep --seeds 1-8 --rules game --families 6 --start settled,landfall --end-year 2050 \
    --standing --set people.played=true --set people.far_cost=true --out runs/chain
```

- **before**: the build before this piece (the calendar's first wave cut, the
  bare living of the 1740s);
- **the chain**: the strengths above, the 1740s' bare living. It was the
  game's from the move of the same day (S6), which took it over "both"
  after both had been played, until the evening, when the still people's
  reading came into the game with births' newer rule ([played.md](played.md),
  "Why a people that stood still, and why not at first"), so the game's hazards
  are now those of "both";
- **the bare living**: England about 1681, the old strengths;
- **both**: the build of this piece, England about 1681 with the chain: the
  reading the game did not take that day, and has played since the evening,
  under births' newer rule.

64 runs, none failed. With the people not played the gate's two sweeps are
`main`'s (none of 1,261 facts settled and none of 1,243 at landfall differ).

**Life at birth**, settled (years, the mean of the nine years round each year,
the mean of islands 1 to 8), against England and Wales' period tables (the
ONS's, both sexes, from 1841):

| | 1750 | 1800 | 1850 | 1880 | 1900 | 1910 | 1930 | 1950 | 1970 | 2000 | 2020 | 2050 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| before | 35.2 | 40.0 | 40.8 | 48.9 | 54.0 | 54.8 | 56.7 | 61.1 | 67.7 | 77.5 | 77.6 | 79.1 |
| the chain | 35.2 | 40.0 | 40.8 | 50.7 | 58.1 | 59.1 | 61.4 | 63.9 | 68.6 | 78.9 | 79.1 | 80.6 |
| the bare living | 32.6 | 38.0 | 39.2 | 46.9 | 50.9 | 51.5 | 56.2 | 62.5 | 69.7 | 75.0 | 73.9 | 76.0 |
| both | 32.6 | 38.0 | 39.2 | 48.8 | 54.5 | 55.3 | 58.6 | 63.8 | 72.3 | 74.1 | 75.4 | 75.8 |
| England and Wales | | | 40.5 | 43.8 | 45.9 | 52.0 | 59.3 | 67.9 | 71.7 | 77.8 | 80.8 | |

**The plateau at 55 is gone.** Before, seven of the eight settled islands
stood at 55.0 years (the median of 1915 to 1935), within half a year of it for
24 to 50 years each between 1890 and 1960: the germ theory's step, known whole
and fully fed. Under the chain the step is 59 to 63 and no island stands within
half a year of 55 for more than a year. Under both mends the median is 56 to
62, and the islands stand near 55 for 4 to 22 years, because they are poorer
(below) and their food not full.

**The overshoot of 1880 to 1910, measured.** Life at birth less England and
Wales' own, the mean over the years 1880 to 1910:

| | settled, mean [least..most island] | its largest single year | landfall, mean | its largest |
|---|---|---|---|---|
| before | 6.1 [3.8..7.7] | 9.5 | 2.9 | 6.6 |
| the chain | 9.7 [5.6..11.8] | 13.7 | 4.7 | 10.6 |
| the bare living | 3.4 [0.3..4.7] | 6.6 | 2.2 | 6.7 |
| both | 6.7 [2.0..8.2] | 10.3 | 4.7 | 10.7 |

The chain alone makes it some three and a half years worse, as it must: the
germ theory now carries the whole fall from Farr's 49 to the table of 1930-32,
and an island knows it by about 1890. The lower bare living takes most of that
back; both together are half a year past before. England lived 45.9 years in
1900 and the fed island of both lives 54.5. Until the evening of 4 December
2026 the game, on the chain's bare living, kept the chain's larger overshoot
(life at birth 56.9 in 1900, [played.md](played.md)). Since then it plays the
hazards of both under births' newer rule, and lives 55.9 years in 1900
([births.md](births.md)). The overshoot is step 4's (the chain's costs,
above).

**After 1950** the chain lifts the late century: life in 2000 is 78.9 under it
against England's 77.8, and 80.6 in 2050. Under both mends it was lower, 74.1 in
2000 and 75.8 in 2050, because the islands of the lower bare living were poorer
and the ideas act only as far as a town is fed (`strength x know x food`): under
births' older rule, which compared income with a fixed bare living, the still
people's reading ran away to 7.8 times 1750 by 1900 and stayed poor after. Under
births' newer rule, the game's since that evening, it does not run away, and
life in 2000 is 73.9 for another reason: the tree's ideas come later on a
smaller island ([births.md](births.md), "The price, until step 4").

**People**, settled, over 1750 and in 2050 over 1900 (the mean of islands 1 to
8; the bands are [standing.md](standing.md)'s):

| | 1800 | 1850 | 1900 | peak | 2050 over 1900 |
|---|---|---|---|---|---|
| band | 1.35 to 1.60 | 2.5 to 3.1 | 4.5 to 5.5 | | 1.5 to 2.3 |
| before | 1.27 | 2.10 | 4.21 | 1980, 1.05 million | 1.37 |
| the chain | 1.27 | 2.10 | 4.37 | 1992, 1.21 million | 1.57 |
| the bare living | 1.43 | 2.93 | 7.76 | 1990, 2.79 million | 1.87 |
| both | 1.43 | 2.93 | 8.06 | 1988, 3.13 million | 2.01 |

The chain moves nothing before the germ theory, then keeps more people: the
peak comes twelve years later and 2050 over 1900 comes into its band. Children
a woman do not move under it (3.90 and 3.91 in 1900).

## What worries me

- **Three steps, not a slope.** History's life at birth rose steadily through
  the twentieth century, by about two and a half years a decade, as each
  medicine was taken up slowly and many small ones came. Here three ideas,
  each known whole within a generation, make three steps with flat land
  between. The calendar's slow third wave (sixty years to spread) was a
  stand-in for that stream; one idea cannot be. A stream of medicine, or an
  idea's uptake after it is known, is for step 4 or after.
- **An island that makes few electrical goods** finds modern medicine late
  (island 5 in 2018): its old die as in 1960 for half a century. The good is a
  clock of the tree's kind, not a cause.
- **The thresholds were read on the calendar's world**, the older medicine of
  dated waves. Played under the ideas, the median settled island found the
  germ theory six years before its aim (1874 for 1880) and modern medicine
  three after (1973): inside the hazard's spread, and not read again.
- **Sanitary reform is drains**, which act on crowding's toll, not on the
  hazards of the fed; the uncrowded people's fall from 1850 to 1931 is the
  first idea's, whole (the chain, above).
- **The overshoot of 1880 to 1910**, and the staircase after it, are step 4's
  (the chain's costs, above).
- **Medicine reaches a town only as far as it is fed.** Each idea acts as
  `strength x know x food`, so a town whose income falls loses medicine it
  knows. The truth lies between that and medicine kept whatever the income,
  and would need a number; spending on care is a later column.
