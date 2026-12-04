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
| `germ_theory` | glass, THRESHOLD units | the threshold, read once (below) |
| `antibiotics` | chemicals, THRESHOLD units | the threshold, read once (below) |
| `modern_medicine` | electricals, THRESHOLD units | the threshold, read once (below) |
| the strengths | the table above | three a idea, nine in all, moved from code to content |

Why `people.medicine` is on by default, when every new rule is born off: as
`people.school_cut`, it is part of the deaths `people.played` reads and acts
only beneath it, which is off; it is written into a run's parameters only when
off. A reader who turns the people played gets the deaths the verdict
describes.
