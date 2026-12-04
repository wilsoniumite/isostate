# Medicine as three ideas

Switches: `people.played` ([played.md](played.md)), off in `default_params()`
and fixed at the start of a run; beneath it `people.medicine`, on, which acts
only while the people are played and may be thrown in a running island. Code:
`ages::medicine` and `ages::hazards` in `src/ages.rs`; the three ideas in
`data/content.toml`, each with its `medicine` line; `tree::content` lays them;
`tech::discovery` and `abroad::sea` seek them. Test: `tests/medicine.rs`. Built
4 December 2026 as piece S3 of step 2 of the order of work toward a stable
core (people kept by town and age).

## What it is for

With the people played, each year of age dies at a hazard that falls with
food and with medicine ([played.md](played.md), "Deaths"). Until this piece
medicine was known by the calendar: three waves (`ages::MEDICINE`), each with
the year half the island knows it, the years it takes to spread and how far
it lowers the hazard of children, the working ages and the old. So from 1900
every island's deaths fell on the same dates, whatever it had made or learned.

Here medicine is three ideas of the tree, found as the tree finds every idea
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
living with nothing known of medicine is `ages::READ_HAZARD`, and food and
medicine lower it:

```
hazard_g = READ_HAZARD_g x exp(-(READ_FOOD_g + sum over ideas of strength_g x know)  x food)
           + crowding's toll_g
```

`know` is how much the town knows of the idea, 0 to 1 (`State::know`, as the
tree spreads it), and `food` is the town's food from nought at a bare living to
one at six times it, as before: a town reaches an idea as far as its food is
full, so a poor town gains less of it. That is the calendar's form with the
year's knowledge put in the town's; the food term is kept as it was.

| idea | children | working ages | the old | source |
|---|---|---|---|---|
| vaccines and the germ theory | 0.42 | 0.225 | 0.025 | the calendar's first wave, 1.25, 0.45 and 0.05, without sanitary reform (below) |
| antibiotics | 1.2 | 0.55 | 0.15 | the calendar's second wave, as it was |
| modern medicine | 0.6 | 0.7 | 0.85 | the calendar's third wave, as it was |

**Sanitary reform is drains.** The calendar's first wave was "sanitary reform
and vaccines", and sanitary reform is already in the game: crowding's toll
falls as drains and clean water come with income (`transition::drains`, read
by `ages::crowd`). Counted in both, it was counted twice. So the first idea
keeps only what vaccines and the germ theory did. The share left is read from
Cutler and Miller (2005, "The role of public health improvements in health
advances: the twentieth-century United States", Demography 42), from memory:
clean water (filtration and chlorination) explains about half of the fall in
deaths in the large American cities from 1900 to 1936, about three quarters of
the fall in infants' deaths and nearly two thirds of the fall in children's.
So children keep a third of the wave's strength (1.25 / 3, the children's
two thirds to water; the infants' three quarters would leave less), and the
working ages and the old keep a half (the half of all deaths). Later work
finds the effect of filtration smaller (Anderson, Charles and Rees, 2022, from
memory); taken from that, the first idea would keep more. The other two waves
had no sanitary part and keep their strengths.

**`R0` is read with nothing known.** The births' rate of reproduction
([births.md](births.md)) is computed from the hazards at a bare living with
nothing known of medicine, and stays so: it is read with no ideas known,
whatever the island knows, or it would fall as medicine spreads and births
with it. The rows made at the start are the stationary people of the same
hazards.

## Laid only while played

The three ideas are written in `data/content.toml` at stage 6, each with its
`medicine` line, and `tree::content` lays an entry with a `medicine` line only
when the people are played. With `people.played` off (the game's rules)
neither the content nor a run's record holds them, so nothing a run makes,
its record (`run.bin`) included, moves.

While the people are played the ideas are in the content, and:

- **they are sought only while `people.medicine` is on**, and each draws its
  numbers afresh from the seed, its name and the year (`rng::idea_stream`), as
  the tending ideas and care's do, so that the tree's own stream, and every
  other idea's find, stand as they were;
- **with it on**, a town's hazards read its knowledge of the three and
  `ages::MEDICINE` is read nowhere;
- **with it off**, they are not sought, come by no sea, and the hazards read
  the calendar's medicine (`ages::MEDICINE`), as before this piece. That is
  the calendar the tables below set against the ideas; when the move makes
  the people played the game's (piece S6) the calendar goes, and off means no
  medicine at all.

**Thrown in a running island.** `people.medicine` is not fixed at the start:
thrown off, the next year's hazards read the calendar; thrown on, the ideas
are sought from that year and the hazards read what the towns know of them.

**At landfall** the colony's ships bring ideas from abroad
([abroad.md](abroad.md)): abroad knows each idea of medicine from the year
`data/abroad.toml` gives, its aim above, and the colony learns it by sea as
it learns every other idea, or finds it first on its own make.

## Its numbers

| name | value | what it is |
|---|---|---|
| `people.medicine` | on | the switch, acting only while played |
| `germ_theory` | glass, 1,000,000 units | the threshold, a date-aim for 1880 |
| `antibiotics` | chemicals, 59,000,000 units | the threshold, a date-aim for 1940 |
| `modern_medicine` | electricals, 15,000,000 units | the threshold, a date-aim for 1970 |
| the strengths | the table above | three an idea, nine in all, moved from code to content |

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

Why `people.medicine` is on by default, when every new rule is born off: as
`people.school_cut`, it is part of the deaths `people.played` reads and acts
only beneath it, which is off; it is written into a run's parameters only when
off. A reader who turns the people played gets the deaths the verdict
describes.

## What sixteen islands show

```bash
isostate-core sweep --seeds 1-8 --rules game --families 6 --start settled,landfall --end-year 2050 \
    --set people.played=true --set people.medicine=true,false --out runs/medicine
```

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
- **The thresholds were read on the calendar's world.** Played under the
  ideas, the median settled island found the germ theory six years before its
  aim (1874 for 1880) and modern medicine three after (1973): inside the
  hazard's spread, and not read again.
- **Sanitary reform is now only drains**, which act on crowding's toll, not
  on the hazards of the fed. Whether drains carry as much as the first wave
  lost is not measured here.
