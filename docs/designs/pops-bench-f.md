# The ladder on a bench

*The program behind this page (`pops_bench`) is on the branch `pops-bench-f` and not on main, so the commands below run there.*

Piece 3 of [pops.md](pops.md), built: one town's people and their work from 1750 to 2050, a pay for each kind of work, and what that says about the page. Written 22 December 2026. The bench is the example `pops_bench` of the core. It touches no rule of the game and nothing in the game calls it.

The way of working is the designer's. Stella, 22 December 2026, spoken:

> maybe do the other way around, like do the complex thing first, see if that works and cut it down to the more simple one. [...] Just so long as you know what the simple version is, what the complex version is, and then you're sort of looking between those two to begin with to find some sort of good middle ground.

So the complex version here is pops.md whole, the simple one is a kind of hour with its years and a wage, and each part of the page was cut out alone and read against history. The rulers are the researcher's (`pops-sources.md`, on the branch `pops-sources` when this was written). The rest of this page is my reading unless it says whose it is.

## In short

1. **The page lacks one rule, and nothing stands without it: what people expect a trade to pay on the day they will have learnt it.** By today's pay, or by what a trade has lately paid, a town's wages swing, in the simple version without end. The rule that holds: each person counts who will be in the trade on the day their own learning is done. With it a still town rests where the years and the rate say (1.74 where five years at ten in the hundred give 1.71).
2. **The wages do not chase each other.** Thirteen wages step 0.6% a month, where the game's one wage steps about 8% (the figure this piece was given, not measured here). When the work asked wanders they step three times as far as the work, which is the bend's own arithmetic, and the ladder adds nothing to it. One warning: trades that take a few months to learn are restless here.
3. **A kind of hour with its years and a wage, chosen at the rate, already gives the craftsman's premium:** 1.63 against history's 1.45 to 1.6, from the game's rate and the page's five years, with a learner paid nothing.
4. **Sex and the hours at home earn more than any other part.** They give the day pay of women against men (0.59 in the 1750s and 0.43 in the 1840s, against history's 0.60 and 0.38) and how low the hand-loom weaver fell (0.44 of a labourer, against about 0.4). No other part reaches either. The first leans on numbers picked by hand (under Doubts).
5. **Three parts reach nothing:** the bound on what a person can hold, the one budget, and years that carry between kinds of work. The bound is worse than idle: where it binds, the town breaks, or the deep work's pay goes to 8.5 and 36 times the mean.
6. **Fading is right in kind and three times too fast.** At a fifth a year, a year away costs a craftsman 9% and a professional 17%, where 2 to 7% is measured. At a fifteenth it costs 3% and 6%.
7. **The spread of speed does not show in the craftsman's premium. It shows in who goes deep.** With one speed the deep work is all men's, and a woman's hour falls from 0.67 of a man's to 0.44 over the twentieth century, against history. Three speeds do what ten do, in a third of the cells.
8. **The weaver's good years are not reached.** With the weaver's trade at the year and a half the sources give it, no version pays a weaver a third more than a labourer before 1806, or takes 59% off in fourteen years.
9. **A middle stands:** thirteen trades, sex and the hours at home, years taught and years learnt by doing, three speeds, fading at a fifteenth a year. It reaches what the complex version reaches and the cost of a year away besides, in a third of the cells and a quarter of the time.
10. **Build first** the kinds of hour with a wage each and the count of who is learning what. Then sex and the hours at home. Leave the bound, the budget and carried years out.

## What the bench is

One program in four files, `crates/isostate-core/examples/pops_bench/`. Every command on this page goes after

```
cargo run --profile work -p isostate-core --example pops_bench --
```

and `history --version complex` is a whole run: 450 years by months, of which the first 150 settle the town and are not read. It prints every trade's pay and share at thirteen dates and then each ruler.

**Given to it:**

- **The work asked.** Thirteen trades' shares of all the town's work at equal pay, at history's dates, straight between them. It is a stylised Britain: Routh's classes for 1911 to 1971 and the census of 2021 as the researcher's page gives them, the hand-loom weavers by the share of cloth woven by power, and the rest from my memory of the censuses. A compositor's work goes between 1965 and 1990. After 2021 it is a guess: models take two fifths of the professional's and of the dealer's work by 2050.
- **Who is born and who dies.** A stylised England: about 36 years of life at birth in 1750 and about 82 in 2050; five children to a woman in 1750, 5.7 in 1815, two in 1935, 1.7 in 2050.
- **The game's own numbers:** the rate of interest at 10%, the bend of 0.3 by which the work asked of a kind answers to its pay, and the house's work at 0.435 of a woman's year.

| Trade | Class | Years taught, then by doing | Work asked, hundredths of all: 1750, 1851, 1911, 1971, 2021 |
|---|---|---|---|
| Labourer | haul | none | 38, 25, 19, 9, 3.5 |
| Outworker, at home | tend | none | 11, 4, 2, 0.7, 0.5 |
| Mill hand | tend | none | 0.5, 8, 8, 3, 2 |
| Operative | tend | 0, 1 | 5, 12, 13, 18, 8.9 |
| Hand-loom weaver, at home | tend | 0, 1.5 | 2.5, then 5 in 1806, 0.15 in 1850, none from 1860 |
| Craftsman | tend | 0, 5 | 14, 22, 24, 19, 10 |
| Compositor | tend | 0, 5 | 0.2, 0.4, 0.5, 0.5 till 1965, none from 1990 |
| Servant | presence | 0, 1 | 12, 16, 16, 13, 20.6 |
| Teacher | presence | 5, 0 | 0.4, 1.2, 3.1, 7.8, 12 |
| Copy clerk | clerk | 1, 0 | 0.5, 0.8, 3.3, 9.5, 5.3 |
| Bookkeeper | clerk | 2, 3 | 0.3, 0.4, 1.5, 4.4, 2.5 |
| Dealer | judge | 0, 5 | 12, 8, 10.9, 12.5, 21 |
| Professional | judge | 5, 10 | 1.2, 1.2, 1.0, 3.3, 12 |

The years are pops.md's, with one change: the page has the hand-loom weaver at five years, the sources say the trade was easily learnt, one to two years, and the sources' figure stands here (`--weaver 5` gives the page's). `--dict` puts every trade at the *Dictionary*'s years.

**Found by it:** each trade's pay each month, who learns what, who leaves what, and so who is in each trade by age, sex and speed. The town is large (356 thousand people in 1750) so that small trades hold whole people. Nothing hangs on its size.

**Not in it:** goods, prices, purses, firms, a second town, moving, the rate found. The work asked answers to pay only through the bend. So the bench can say what the ladder does to pay, and nothing of what pay does to the work asked. The game's own hours by class were not used: its five classes carry no years and no trades, and its histories are still moving.

**People are cells,** as pops.md has them: a year of age from 15 to 74, a sex, a speed, a job, and whether learning it or working at it. A cell carries its people, their mean years taught and their mean years held by doing in each of seven kinds of work. Moving is a sum between two cells and nothing is drawn by chance.

**Pay** is found as the game finds a class's pay: the work asked of a job over its part of the work offered, to the power of one over the bend, with the mean hour as one.

**Learning.** Taught years first, then years by doing, each at the learner's speed times the part of the year they have free. Who learns a trade for the first time earns nothing till it is learnt. Who already holds half its years by doing may work in it at once, at less pay by the rate for each year missing, and learns the rest at work.

**Choosing.** A place in a job is worth the pay expected of it over the rest of a life, at the rate, from the day the learning is done. Those of fifteen spread over the jobs by that worth, a twelfth of them a month. Everybody else looks once a year, each birth year in a month of its own, and leaves only for something better: the share that goes is eight times the gain as a part of what they have now, so all go for a gain of an eighth (`--theta`). No flow in one look is larger than would close half the gap between the two places as the count below sees it; without that bound a twelfth of a birth year choosing at once overshoots every small trade.

**Sex and the home.** A woman hauls at 0.6 of a man. From 25 the house's work takes 0.435 of her year, less what machines in the house have taken (nothing before 1900, two fifths by 1960, half by 1980). Each child under five takes 0.29 of a year more, and those hours can be sold, but only in work done at home: outwork and the hand loom. So a wife of 1800 has a sixth of her year to sell outside and two fifths to sell at home.

**Reading a part of the page where it leaves room:**

- *What is not used fades* is read by hours. Who works a trade for a sixth of their year keeps up a sixth of it, and the rest fades. With hours bound at home that is how children break a woman's years.
- *Taught years are general.* A professional's five taught years count as a teacher's five.
- *Being taught takes one's hours,* as learning by doing does. Otherwise a woman with no hours to sell is taught for nothing.
- *The bound* is speed times the window, on what is learnt by doing, as the page has it.
- *How near two kinds of work are* is by hand (a fifth to a half of a year carried): the page leaves it to matter.

**Not built from the page:** households as purses, generations of ten years (the bench keeps single years of age), who may learn a trade (no door is shut to anybody), children at work, a job as a mix of tasks, schools as places, and the three ways of learning told apart beyond taught and by doing.

## The rule the page lacks

pops.md has people "choosing what to learn at the rate". It does not say what they take a trade's pay to be on the day they will have learnt it, five or fifteen years on. The bench could not be made to stand until that was right, and most of the work went on it. Six rules were tried.

1. **Today's pay** (`--look 0`). With work as hard to replace as the bend of 0.3 makes it, pay swings without end. In a town where nothing changes (`steady --version simple --look 0 --years 300`) the five-year kinds rest far under the arithmetic (1.1 to 1.5 where it says 1.71), the fifteen-year kind's pay wanders between two and nine times the mean by fifty-year means, and wages step 2 to 17% a month. Through history the simple version's craftsman stands anywhere from 0.53 to 1.79 times his labourer and the professional's premium is gone (`history --version simple --look 0`).
2. **What the trade has lately paid** (`--memory 15`: the mean of its last fifteen years). Worse. In the still town the five-year kinds' fifty-year means run from 0.6 to 4.4 and the fifteen-year kind's from 0.7 to 11. It fails as badly at five years and at forty, and with people a quarter or an eighth as ready to move (`steady --version simple --memory 15 --theta 2 --years 400`). The cause is the old one of the hog cycle: those who go in today come out in five years, the pay does not fall till then, and everybody who looked in between went in too.
3. **Every learner counted as a hand already.** Steady and wrong: a trade always has learners, so its pay is always expected lower than it turns out, too few go in, and the premium stands far above the arithmetic.
4. **One distance ahead for each trade.** Wrong for those who already hold part of a trade's years. They arrive sooner than the others reckon, and the long trades never settle.
5. **The usual number of learners, or what the trade "needs".** Whole birth years hop between trades.
6. **Count who will be there** (the rule in the bench). A learner who will be through in so many years asks what the trade will pay then. The work asked of it then is taken as today's share, of a town grown as this town's people will have grown. The work offered in it then is counted:
   - its hands of today, less those who will have died, at the hours and the strength of the age they will have, and less those who will have left, as each birth year's hands of that trade and sex have lately left (a mean of ten years);
   - its learners who will be through by then;
   - newcomers still to come who will be through by then because they are quicker or hold part of the years already, as many as those now learning show have been coming.

   The pay that would clear the one against the other is what the learner goes by. A hand goes by today's pay and may look again next year. Ten distances are kept, from one year to fifteen.

   For whoever builds it: who will have left is taken from the year's stocks (a birth year's hands of a trade this year over last, never more than one). Reckoned from the year's flows, in two ways, it blew the town up.

Rules 3 to 5 are earlier states of the bench, in the branch's history and not behind a dial. The complex version stands the two bad rules that can be run better than the simple one does: by today's pay its craftsman is at 1.25 times his labourer, between 1.01 and 1.43 (`history --version complex --look 0`), and by remembered pay at 1.26, between 0.94 and 1.74. People who differ do not all jump at once. It is still wrong.

**The check** is a town where nothing changes, against the arithmetic: the pay at which a man of fifteen gains and loses nothing by learning (`steady --version simple`, 600 years).

| Kind of hour | rests at, over unlearnt tending | the arithmetic |
|---|---|---|
| One year (tend, presence, clerk) | 1.09 to 1.10 | 1.11 |
| Five years (tend, presence, clerk, judge) | 1.74 to 1.75 | 1.71 |
| Fifteen years (judge) | 5.31 | 5.07 |

It is flat for 550 years after the first fifty, with a monthly step of 0.3 to 0.8%. The complex and the middle versions rest as flat (`steady --version complex --years 300`): the craftsman at 1.37 times the labourer, where the arithmetic for the middle learner says 1.38. What is seen ahead is not quite what comes. In the still complex town the crafts and the dealers are seen 2% under what they pay, the bookkeeper 6% under and the operative 5% over; and the fifteen-year trade 13% over at the twelve years a middle learner looks ahead, a distance few of those who go into it look (`market --version complex --freeze 1750 --at 300`).

**What it says for the game.** A town cannot choose trades that take years to learn by this month's wage or by any memory of wages. It must know how many are learning each trade and when they will be through, and people must be let go by it. That is a count the cells already hold. I think this is the bench's most useful finding, and it is not in pops.md.

## The versions as built

| Version | What it is |
|---|---|
| complex | pops.md whole: thirteen trades, a wage each; years taught and years by doing; ten speeds, the share at speed x or more being x to the power minus 3; the bound on what can be held (speed times five years); fading at a fifth a year; one budget; years carried between near kinds; sex; the hours at home |
| no-spread | everybody at speed one, and so no bound |
| no-gate | no bound on what can be held |
| no-fading | what is learnt by doing keeps |
| no-taught | nothing taught apart: every year is learnt by doing and fades (and no bound, which would shut the long trades) |
| no-budget | each kind of work within the bound alone |
| no-carry | a year in one kind of work counts in no other |
| no-trades | pops.md's ten kinds of hour, a wage each, with outwork at home apart: the trades of a kind share a pool |
| no-sex | women as strong as men, and the hours at home halved between the sexes |
| no-home | no hours bound at home; women still haul at 0.6 |
| simple | ten kinds of hour, each a class and its years (haul; tend at none, one and five; presence at one and five; clerk at one and five; judge at five and fifteen); one speed; no sex, no home, nothing fades, nothing taught apart |
| middle | thirteen trades, sex, the hours at home, years taught and by doing, three speeds, fading at a fifteenth a year; no bound, no budget, nothing carried |

Ten speeds stand for the spread in the complex version: 1.06 (three tenths of people), 1.19, 1.33, 1.50, 1.75, 2.21, 2.79, 3.51, 4.74 and 8.40 (four in a thousand). The middle's three are 1.11 (half), 1.50 (three eighths) and 2.67 (an eighth).

## Every ruler against every version

First three versions, for reading. The whole table follows.

| Ruler | History | simple | middle | complex |
|---|---|---|---|---|
| Craftsman over labourer, 1750 to 1910 | 1.45 to 1.6 | 1.63 | 1.38 | 1.41 |
| The same, 1920 to 1950 | 1.2 to 1.35 | 1.50 | 1.31 | 1.35 |
| An hour of work at home over a labourer's, 1750s then 1840s (history: a woman's day over a man's) | 0.55 to 0.65, then 0.35 to 0.45 | no such hours | 0.62, 0.44 | 0.59, 0.43 |
| A year away costs, in pay: routine work, a craft, a profession | 0 to 1%, 2 to 7%, 2 to 7% | nothing | 1%, 3%, 6% | 2%, 9%, 17% |
| The weaver over a labourer, at the lowest | about 0.4 | not told apart | 0.41 | 0.44 |
| The weaver's best years, then the fall while the numbers still rose | about 1.3, then 59% in 14 years | not told apart | 0.81, then 20% in 28 years | 0.66, then 19% in 41 years |
| A woman's hour over a man's, 1970 then 2000 | 0.54, 0.74 (by the full-time week) | 0.99, 1.06 | 0.86, 0.81 | 0.88, 0.84 |
| The professional's pay over the mean, 1911 then 1971 | about 4, then about 2 (my memory of Routh) | 3.7, 7.5 | 1.9, 2.9 | 1.8, 2.9 |
| A wage's step from month to month | the game's one wage: about 8% (as given, not measured here) | 0.46% | 0.81% | 0.59% |
| Cells holding anybody in 1900; milliseconds a town-year | | 1,222; 2.3 | 3,673; 7.8 | 11,368; 34 |

`table` prints the whole of it, with what history says beside each row:

| Ruler | history | complex | no-spread | no-gate | no-fading | no-taught | no-budget | no-carry | no-trades | no-sex | no-home | simple | middle |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| craftsman over labourer, 1750 to 1910 | 1.45 to 1.6 | 1.41 (1.35 to 1.45) | 1.66 (1.50 to 1.95) | 1.41 (1.35 to 1.45) | 1.37 (1.31 to 1.40) | 1.40 (1.35 to 1.45) | 1.41 (1.35 to 1.45) | 1.39 (1.34 to 1.45) | 1.39 (1.35 to 1.43) | 1.50 (1.43 to 1.56) | 1.29 (1.18 to 1.36) | 1.63 (1.51 to 1.76) | 1.38 (1.34 to 1.46) |
| the same, 1920 to 1950 | 1.2 to 1.35 | 1.35 | 1.53 | 1.35 | 1.35 | 1.35 | 1.35 | 1.33 | 1.36 | 1.42 | 1.29 | 1.50 | 1.31 |
| professional work, share of all: 1911, 1951, 1971, 2021 | 4 to 4.5%, 6.5 to 9%, about 11%, 20 to 25% (given to the bench: no test) | 4%, 6%, 9%, 21% | 3%, 5%, 8%, 19% | 4%, 6%, 9%, 21% | 4%, 6%, 9%, 21% | 4%, 6%, 10%, 21% | 4%, 6%, 9%, 21% | 4%, 6%, 9%, 21% | 4%, 6%, 9%, 21% | 4%, 6%, 9%, 21% | 4%, 6%, 10%, 21% | 3%, 5%, 9%, 19% | 4%, 6%, 9%, 21% |
| the professional's pay over the mean: 1911, 1971, 2021 | about 4, then about 2 in 1978 (from memory of Routh, not opened) | 1.8, 2.9, 2.5 | 3.6, 11.8, 4.2 | 1.8, 2.8, 2.3 | 1.7, 2.8, 2.3 | 1.7, 2.6, 2.3 | 1.8, 2.9, 2.5 | 1.8, 2.9, 2.5 | 1.8, 2.9, 2.5 | 1.8, 2.9, 2.4 | 1.6, 2.6, 2.3 | 3.7, 7.5, 4.2 | 1.9, 2.9, 2.2 |
| the weaver's pay over a labourer's: best, then lowest before the numbers fall | about 1.3 (1806, the labourer's pay mine), 0.5 (1820): -59% in 14 years | 0.66 (1782), 0.53 (1823): -19% in 41 years | 0.85 (1802), 0.68 (1811): -21% in 9 years | 0.65 (1781), 0.54 (1823): -18% in 42 years | 0.70 (1792), 0.59 (1822): -16% in 30 years | 0.66 (1781), 0.53 (1823): -19% in 42 years | 0.66 (1782), 0.54 (1823): -18% in 41 years | 0.75 (1784), 0.59 (1823): -21% in 39 years | not told apart: 0.90 in 1806, 0.93 in 1845 | 0.98 (1781), 0.93 (1822): -5% in 41 years | 1.05 (1781), 0.92 (1823): -12% in 42 years | not told apart: 0.98 in 1806, 0.97 in 1845 | 0.81 (1794), 0.65 (1822): -20% in 28 years |
| the weavers most, and a tenth of that left | 1820 to 1831, about 1856 (worked out) | 1815, 1845 (30 years) | 1818, 1845 (27 years) | 1816, 1845 (29 years) | 1815, 1844 (29 years) | 1815, 1845 (30 years) | 1815, 1844 (29 years) | 1819, 1845 (26 years) | not told apart | 1819, 1846 (27 years) | 1819, 1845 (26 years) | not told apart | 1817, 1845 (28 years) |
| the weaver's pay over a labourer's at its lowest | 0.4 (1830) | 0.44 | 0.50 | 0.43 | 0.46 | 0.43 | 0.46 | 0.38 | not told apart | 0.63 | 0.64 | not told apart | 0.41 |
| the compositor's pay over a labourer's: 1964, then lowest | none opened | 1.36, 0.69; a tenth left 1989 | 1.47, 0.90; a tenth left 1988 | 1.35, 0.70; a tenth left 1989 | 1.35, 0.74; a tenth left 1989 | 1.36, 0.92; a tenth left 1988 | 1.35, 0.69; a tenth left 1989 | 1.34, 0.86; a tenth left 1988 | not told apart | 1.41, 0.74; a tenth left 1989 | 1.30, 0.93; a tenth left 1988 | not told apart | 1.32, 0.86; a tenth left 1988 |
| a year away costs: operative, craftsman, professional (years to win back) | 0 to 1%, 2 to 7%, 2 to 7% | 2% (0.2 y), 9% (0.8 y), 17% (1.6 y) | 2% (0.2 y), 9% (1.0 y), 17% (2.0 y) | 2% (0.2 y), 9% (0.8 y), 17% (1.6 y) | 0% (0.0 y), 0% (0.0 y), 0% (0.0 y) | 2% (0.2 y), 9% (0.8 y), 25% (2.4 y) | 2% (0.2 y), 9% (0.8 y), 17% (1.6 y) | 2% (0.2 y), 9% (0.8 y), 17% (1.6 y) | 2% (0.2 y), 9% (0.8 y), 17% (1.6 y) | 2% (0.2 y), 9% (0.8 y), 17% (1.6 y) | 2% (0.2 y), 9% (0.8 y), 17% (1.6 y) | 0% (0.0 y), 0% (0.0 y), 0% (0.0 y) | 1% (0.1 y), 3% (0.3 y), 6% (0.5 y) |
| an hour of work at home over a labourer's: 1750s, 1840s | 0.55 to 0.65, 0.35 to 0.45 (a woman's day over a man's, hired by the day) | 0.59, 0.43 | 0.59, 0.50 | 0.59, 0.43 | 0.63, 0.44 | 0.59, 0.43 | 0.59, 0.43 | 0.58, 0.43 | 0.55, 0.43 | 0.78, 0.77 | no hours at home | no hours at home | 0.62, 0.44 |
| a servant's pay over a labourer's, 1750 to 1850 | 0.65 to 0.86 (a woman's pay over a man's, hired by the year) | 0.92 | 0.93 | 0.92 | 0.91 | 0.92 | 0.92 | 0.92 | 0.92 | 0.98 | 0.90 | 0.99 | 0.93 |
| a mill hand's pay over a labourer's: 1750s, 1840s | none opened | 0.69, 0.83 | 0.68, 0.80 | 0.69, 0.83 | 0.73, 0.85 | 0.69, 0.83 | 0.69, 0.83 | 0.69, 0.82 | 0.69, 0.83 | 0.80, 0.88 | 0.76, 0.86 | 0.89, 0.92 | 0.72, 0.84 |
| the copy clerk's and the bookkeeper's pay over a labourer's: 1911, 1971, 2021 | none opened | 1.01, 0.98, 0.93; 1.60, 1.65, 1.17 | 0.98, 0.99, 0.92; 1.99, 1.96, 1.28 | 1.01, 0.98, 0.93; 1.60, 1.64, 1.18 | 1.01, 0.98, 0.94; 1.59, 1.62, 1.16 | 1.00, 0.97, 0.93; 1.54, 1.58, 1.11 | 1.01, 0.98, 0.93; 1.60, 1.65, 1.17 | 1.01, 0.98, 0.93; 1.60, 1.62, 1.16 | 1.01, 0.98, 0.93; 1.60, 1.63, 1.16 | 1.05, 1.01, 0.96; 1.68, 1.70, 1.22 | 1.01, 0.99, 0.95; 1.52, 1.57, 1.14 | 1.07, 1.01, 0.96; 1.97, 1.89, 1.10 | 1.01, 0.99, 0.93; 1.61, 1.59, 1.16 |
| women among the craftsmen: 1851, 1911, 2000 | none opened | 24%, 27%, 30% | 3%, 3%, 18% | 24%, 27%, 30% | 33%, 31%, 35% | 24%, 28%, 31% | 24%, 27%, 30% | 30%, 30%, 35% | 28%, 25%, 27% | 50%, 50%, 50% | 59%, 55%, 54% | 50%, 49%, 50% | 37%, 34%, 38% |
| women among the professionals: 1911, 1971, 2000 | the higher professions about 6%, 10% (from memory of Routh, not opened) | 2%, 29%, 36% | 0%, 0%, 0% | 2%, 28%, 36% | 20%, 35%, 37% | 1%, 18%, 32% | 2%, 29%, 36% | 2%, 28%, 36% | 2%, 28%, 36% | 50%, 50%, 51% | 50%, 51%, 50% | 52%, 47%, 54% | 0%, 3%, 23% |
| a woman's hour over a man's: 1800, 1911, 1970, 2000 | 0.54 (1970), 0.74 (2000), by the full-time week | 0.74, 0.84, 0.88, 0.84 | 0.67, 0.67, 0.58, 0.44 | 0.74, 0.84, 0.88, 0.84 | 0.82, 0.87, 0.90, 0.87 | 0.73, 0.83, 0.86, 0.81 | 0.74, 0.84, 0.88, 0.84 | 0.76, 0.85, 0.89, 0.84 | 0.76, 0.84, 0.87, 0.84 | 1.00, 1.00, 1.00, 1.00 | 1.05, 1.02, 1.01, 1.00 | 1.00, 1.00, 0.99, 1.06 | 0.83, 0.87, 0.86, 0.81 |
| the share of their year women sell: 1851, 1911, 1951, 2000 | women in paid work, by heads: 43%, 34%, 35%, not read | 53%, 57%, 65%, 72% | 51%, 56%, 65%, 71% | 53%, 57%, 65%, 72% | 54%, 57%, 65%, 72% | 53%, 57%, 65%, 72% | 53%, 57%, 65%, 72% | 54%, 57%, 65%, 72% | 54%, 57%, 65%, 72% | 72%, 75%, 80%, 82% | 94%, 94%, 95%, 94% | 93%, 92%, 92%, 90% | 54%, 57%, 65%, 72% |
| jobs by pay in 1979, share of work to 1999: lowest fifth, middle, top fifth | about +8%, -8 to -35%, +30 to +75% | -24%, -7%, +37% | -24%, -6%, +39% | -24%, -7%, +37% | -24%, -7%, +36% | -24%, -3%, +43% | -24%, -7%, +37% | -25%, -6%, +37% | -24%, -7%, +37% | -24%, -7%, +37% | -24%, -7%, +36% | -23%, -6%, +38% | -25%, -7%, +37% |
| models: the professional's pay over the mean, 2021, then lowest; the dealer's | not yet history | 2.48, 1.36; 1.07, 0.91 | 4.21, 1.69; 0.97, 0.79 | 2.35, 1.36; 1.08, 0.92 | 2.31, 1.36; 1.08, 0.91 | 2.31, 1.16; 1.05, 0.92 | 2.48, 1.36; 1.07, 0.91 | 2.46, 1.37; 1.06, 0.91 | 2.47, 1.36; 1.07, 0.91 | 2.40, 1.38; 1.08, 0.91 | 2.26, 1.33; 1.08, 0.91 | 4.24, 1.39; 1.05, 0.85 | 2.21, 1.34; 1.11, 0.92 |
| a wage's step from month to month: mean of all, the most restless | the game today: one wage, about 8% a month (as given to this piece, not measured here) | 0.59%, 1.37% (outworker) | 1.19%, 3.85% (outworker) | 0.60%, 1.44% (hand-loom weaver) | 0.64%, 1.90% (hand-loom weaver) | 0.62%, 1.59% (hand-loom weaver) | 0.60%, 1.39% (hand-loom weaver) | 0.59%, 1.57% (hand-loom weaver) | 0.53%, 1.51% (tend 0 at home) | 0.45%, 1.54% (hand-loom weaver) | 0.36%, 0.99% (hand-loom weaver) | 0.46%, 0.75% (judge 15) | 0.81%, 1.97% (outworker) |
| months in which a wage turns back on the month before, at most | a coin gives 50% | 49% | 42% | 49% | 51% | 47% | 49% | 52% | 50% | 53% | 52% | 50% | 48% |
| wages; cells holding anybody; numbers kept |  | 13; 10989; 98901 | 13; 1204; 10836 | 13; 11176; 100584 | 13; 10710; 96390 | 13; 11251; 101259 | 13; 10974; 98766 | 13; 10983; 98847 | 11; 10952; 76664 | 13; 11297; 101673 | 13; 11107; 99963 | 10; 1303; 9121 | 13; 3462; 31158 |

How to read it:

- **Given, so no test:** the professional share, the year the weavers' numbers go, and most of the row on jobs by pay. They follow the work asked, which the bench is handed.
- **By the rule's own arithmetic, not by the town:** what a year away costs.
- **True tests:** every ratio of pay, and who is in which trade.
- "Best, then lowest before the numbers fall" is the trade's best pay over a labourer's before 1815, and its lowest while nine tenths of its most people are still in it. "At its lowest" is while a tenth are.
- The figures marked as my memory are not the researcher's and were not opened.

## What each cut loses

**The spread of speed (no-spread).** The craftsman's premium rises from 1.41 to 1.66, so it leaves the band of 1920 to 1950 and stands just over that of 1750 to 1910. The professional's pay is far higher (3.6, 11.8 and 4.2 times the mean for 1.8, 2.9 and 2.5): with one speed nobody can be through sooner than fifteen years. The wages are twice as restless (1.19% a month for 0.59%). And the sexes fall into corners: no woman is a professional in any year, women are 3% of the craftsmen until 1911, and a woman's hour falls from 0.67 of a man's in 1911 to 0.44 in 2000 as the deep work grows. History's rose. With a spread the quick get through before the children come: women are 2% of the professionals in 1911 and 36% in 2000.

That last is the spread's one real gain, and it is weaker than it looks. In the bench every woman has the same house and the same children. A spread in who marries, or how many children, would break the corner as well, and the bench has neither. So the finding is that the people of a cell must differ in something. Speed is one candidate.

**The bound on what can be held (no-gate).** Nothing against a ruler. At pops.md's numbers the bound is slack until about 2000, as that page hoped ("the gate should bind late in a game if at all"), so nothing in history can see it. It is just beginning to bind by 2021 (the professional is paid 2.5 times the mean with it and 2.3 without). Where it binds in earnest it is not gentle (below).

**Fading (no-fading).** A year away costs nothing, where 2 to 7% is measured for work of some depth. And the hours at home no longer wear a woman's years: women are 20% of the professionals in 1911 for 2%, and 31 to 35% of craftsmen for 24 to 30%. So fading is what turns hours bound at home into years lost, which is pops.md's own point about time away.

**Taught told apart from learnt by doing (no-taught).** A professional's year away rises to 25%. When models take the judging, the professional's pay falls to 1.16 times the mean for 1.36. With taught years those who leave go to teaching, which asks the same five (96 in a hundred of them, in the complex version). Without, 18 in a hundred do, and the rest go to dealing and to service. No ruler of history's reads either.

**The one budget (no-budget).** Nothing. No figure moves by more than two hundredths.

**Years carried between kinds of work (no-carry).** Nothing against a ruler. The weaver falls a little lower (0.38) and the compositor less low (0.86 for 0.69), and how near two kinds are was picked by hand.

**Trades told apart (no-trades).** The weaver and the compositor cannot be seen: a trade that is taken shares its pool and its wage with every trade of its years. Little else moves (the hour at home in the 1750s is 0.55 for 0.59). This part is needed for one thing only, and that thing is what the game most asks of it (pops.md: "the households of one trade going short when a method takes their work").

**Sex (no-sex).** The hour at home stands at 0.78 of a labourer's from first to last, where history's fell from 0.60 to 0.38. The weaver falls only to 0.63. A woman's hour is a man's. One figure improves: the craftsman's premium is 1.50, inside history's band. With both sexes in the town it reads lower (1.41), because "craftsman over his labourer" is a men's ruler. From strength alone, hauling becomes men's work and unlearnt tending women's, paid apart: in the still town a labourer's hour is 1.46 times a mill hand's. I read the lower premium so: a labourer is well paid, fewer men leave hauling for a craft, and those who do are the quicker ones, who need less of a premium.

**The hours at home (no-home).** With strength and no home, women are the better paid sex (1.05 of a man's hour in 1800) and are 54 to 59% of the craftsmen, the craftsman's premium falls to 1.29, and the weaver never falls below 0.64. Strength without the home is worse than neither. The two are one part.

**All of it (simple).** What is left is the craftsman's premium at 1.63 and the wait. That is a good deal for so little.

## The weaver, and what holds a hand in a dying trade

pops.md asks "Who loses when a method takes a five-year trade?", and its table of jobs has the hand-loom weaver at five years. The sources say the weaver's was no five-year trade, so the bench has two trades for the question.

**The compositor,** five years learnt by doing, taken between 1965 and 1990 (`series --version complex --trade compositor --from 1960 --to 2000`). Pay falls from 1.35 of a labourer's in 1960 to 0.93 by 1985, and at the lowest to 0.69. Those of 45 and over give 45% of the trade's work in 1965 and 69% in 1980, and its mean age rises from 44 to 58. The young stop coming, the old stay and take the fall, because their years count nowhere else. Those who leave go to operative's work (41 in a hundred), the crafts and bookkeeping (13 each) and service (11). No source was opened for a compositor's pay, so this is the rule's answer without a ruler.

**The weaver,** a year and a half, done at home (`series --version complex --trade "hand-loom weaver" --from 1780 --to 1860`). In the bench the weaver's wage is the price of an hour that cannot leave the house. It is never a good wage (0.65 of a labourer's in 1780), it falls as hand spinning is taken and the spinners' hours come to the loom (0.56 in 1820, with the weavers at their most), and it falls again with the power loom to 0.43 in 1845. Every weaver in the bench is a woman, 34 years old on average, selling hours that minding her children binds at home. Take the home away and the weaver falls only to 0.64: a trade that is easy to enter is easy to leave, unless something holds the hand in it.

So the bench reaches how low the weaver fell (0.41 to 0.44 against about 0.4) and that pay fell while the numbers still rose. It does not reach the good years before (about 1.3 of a labourer's in 1806: Wood's 240 pence a week in the researcher's page against a labourer's 190 of 1820, the nearest it gives) or the size of the fall (59% in fourteen years; the bench has 19%). History's weaver of 1806 was as often a man at the head of a working household, and what held him is not in the bench: the loom at home and the family's hands on it, no other trade in reach, the hope of better years. With pops.md's five years (`history --version complex --weaver 5`) the weaver stands at 1.40 before the fall and loses 36% in 34 years: nearer in figures, by a cause the sources refute.

I take it as the piece of pops.md the bench most misses: a household that works as one.

## The middle

**What it is:** thirteen trades with a wage each; sex and the hours at home; years taught, which keep, and years learnt by doing, which fade at a fifteenth a year by the hours not worked; three speeds; no bound on what can be held, no one budget, nothing carried between kinds.

**Why each part is in:**

- *Trades:* to see a trade taken.
- *Sex and the home:* the two rulers nothing else reaches.
- *Fading, slowly:* what a year away costs, and the years children break.
- *Taught apart:* it keeps a professional's year away inside what is measured (6%, for the 9% the same arithmetic gives with nothing taught apart), and it costs one number a cell.
- *Three speeds:* against the corners. Three do what ten do for the rulers. They are lumpier: where people follow pay very sharply and the work wanders 5% a month, one small trade's wage steps 16% a month in the middle and 7% in the complex version (the table under "Do the wages chase each other?").

**Why each cut is out:** it reaches nothing (above), and the bound can break a town.

**One number is changed, the window:** fifteen years for five. At five the middle gives 2%, 9% and 17% for a year away, and the weaver falls to 0.34 (`history --version middle --window 5`). Little else moves: women are 28 to 36% of the craftsmen for 34 to 38%, and the hour at home in the 1750s is 0.58 for 0.62.

**What it gives up against the complex version:** fewer women among the professionals (none in 1911, 3% in 1971 and 23% in 2000, for 2%, 29% and 36%), since an eighth of people at one high speed is a blunter thing than a tail. My memory of Routh has the higher professions at about 6% women in 1911 and 10% in 1971, so the two versions err on either side.

**If no middle had stood** the page asks what complex version to aim at. One did, so I leave that. If the middle proves too dear in the game, the next step down is one speed with some other difference between a cell's people, and that would need a bench of its own.

## What no version reaches

1. **The weaver's good years and the size of the fall** (above).
2. **The fall of the craftsman's premium after 1910.** History's fell by a fifth or more, from about 1.5 to 1.2 to 1.35. Every version's falls by a tenth or less (1.41 to 1.35, 1.63 to 1.50), and only because the crafts' work stops growing. So the versions with a spread and both sexes sit inside the later band and just under the earlier one, and those with one speed sit just over the earlier and well over the later. At 5% in place of 10% the premium is about 1.2 to 1.3: a rate halved would do it. By the arithmetic so would learners paid half a hand's pay, which the bench cannot tell from fewer years or a lower rate. The premium is one figure and it has three makers.
3. **A woman's pay in 1970.** The bench has 0.86 to 0.88 of a man's hour where a full-time week paid 0.54 (by the hour about 0.63, from my memory). The bench shuts no door and pays the same for the same work, so it gives what the hours at home alone would do. The rest is what pops.md says doors did. By the bench's numbers, which are by hand, that is the larger part.
4. **A woman's pay rising from 1970 to 2000.** In every version with the home it is flat or falls, as the deep work grows and more of it is men's.
5. **The professional's premium falling** from about four times the mean in 1913 to about two in 1978 (my memory of Routh). In the bench it rises (1.8 to 2.9), because the work asked of the profession grows faster than fifteen-year learners can come. Schooling paid for by others than the learner is the likely cause, and the bench has every learner pay.
6. **The lowest fifth of jobs growing, 1979 to 1999.** History's lowest-paid work was personal service, which grew. The bench pays all one-year trades about alike, so which of them is lowest is by a hair, and its lowest fifth is mill and operative's work, which shrank.
7. **Women in paid work flat from 1911 to 1951.** The bench counts the share of their year women sell, which rises from 57% to 65%. It does not count heads in work, so this is not read.

Children at work, the size of households and who owns what are rulers of pops.md that a bench of work and pay does not touch.

## What the results hang on

`hangs` runs the complex version over the spread of speed (a), the window and the rate:

| rate | window | a | can hold the professional's years | craftsman over labourer, 1750 to 1910 | professional's pay over the mean, 1911, 1971, 2021 | a year away: craftsman, professional | weaver's lowest over a labourer's | a woman's hour over a man's, 1800, 2000 |
|---|---|---|---|---|---|---|---|---|
| 10% | 3 | 2 | 9.0% | 1.46 | 1.6, 2.1, 3.1 | 15%, 27% | 0.41 | 0.77, 0.89 |
| 10% | 3 | 3 | 2.7% | 8.56 | 5.0, 7.4, 19.1 | 15%, 27% | 0.44 | 0.77, 0.91 |
| 10% | 3 | 4 | 0.8% | 65.97 | 10.4, 13.5, 13.7 | 15%, 27% | 0.44 | 0.71, 0.92 |
| 10% | 3 | 6 | 0.1% | 142.77 | 21.0, 19.9, 20.5 | 15%, 27% | 0.42 | 0.71, 0.93 |
| 10% | 5 | 2 | 25.0% | 1.31 | 1.5, 2.1, 1.9 | 9%, 17% | 0.41 | 0.77, 0.89 |
| 10% | 5 | 3 | 12.5% | 1.41 | 1.8, 2.9, 2.5 | 9%, 17% | 0.44 | 0.74, 0.84 |
| 10% | 5 | 4 | 6.2% | 1.47 | 2.0, 3.7, 8.5 | 9%, 17% | 0.40 | 0.72, 0.87 |
| 10% | 5 | 6 | 1.6% | 1.53 | 2.3, 17.4, 36.0 | 9%, 17% | 0.38 | 0.70, 0.88 |
| 10% | 8 | 2 | 64.0% | 1.30 | 1.5, 2.1, 1.9 | 6%, 11% | 0.40 | 0.80, 0.90 |
| 10% | 8 | 3 | 51.2% | 1.40 | 1.7, 2.8, 2.3 | 6%, 11% | 0.45 | 0.76, 0.85 |
| 10% | 8 | 4 | 41.0% | 1.46 | 1.9, 3.7, 2.6 | 6%, 11% | 0.44 | 0.74, 0.81 |
| 10% | 8 | 6 | 26.2% | 1.52 | 2.4, 4.8, 3.1 | 6%, 11% | 0.38 | 0.71, 0.72 |
| 10% | 15 | 2 | 100.0% | 1.30 | 1.5, 2.0, 1.9 | 3%, 6% | 0.38 | 0.80, 0.91 |
| 10% | 15 | 3 | 100.0% | 1.40 | 1.7, 2.8, 2.3 | 3%, 6% | 0.39 | 0.79, 0.86 |
| 10% | 15 | 4 | 100.0% | 1.45 | 2.0, 3.6, 2.6 | 3%, 6% | 0.43 | 0.77, 0.82 |
| 10% | 15 | 6 | 100.0% | 1.51 | 2.3, 4.7, 3.0 | 3%, 6% | 0.40 | 0.75, 0.74 |
| 5% | 3 | 2 | 9.0% | 1.28 | 1.5, 1.8, 2.8 | 8%, 15% | 0.50 | 0.81, 0.91 |
| 5% | 3 | 3 | 2.7% | 8.47 | 4.5, 6.6, 19.1 | 8%, 15% | 0.47 | 0.76, 0.94 |
| 5% | 3 | 4 | 0.8% | 65.20 | 9.6, 13.2, 13.9 | 8%, 15% | 0.44 | 0.69, 0.94 |
| 5% | 3 | 6 | 0.1% | 140.40 | 21.0, 20.0, 20.4 | 8%, 15% | 0.45 | 0.75, 0.95 |
| 5% | 5 | 2 | 25.0% | 1.17 | 1.4, 1.8, 1.6 | 5%, 9% | 0.47 | 0.80, 0.92 |
| 5% | 5 | 3 | 12.5% | 1.23 | 1.5, 2.4, 2.0 | 5%, 9% | 0.45 | 0.79, 0.89 |
| 5% | 5 | 4 | 6.2% | 1.26 | 1.6, 3.0, 8.4 | 5%, 9% | 0.53 | 0.76, 0.92 |
| 5% | 5 | 6 | 1.6% | 1.30 | 1.9, 17.1, 36.0 | 5%, 9% | 0.55 | 0.76, 0.92 |
| 5% | 8 | 2 | 64.0% | 1.16 | 1.3, 1.8, 1.6 | 3%, 6% | 0.48 | 0.82, 0.93 |
| 5% | 8 | 3 | 51.2% | 1.23 | 1.5, 2.4, 1.8 | 3%, 6% | 0.46 | 0.80, 0.90 |
| 5% | 8 | 4 | 41.0% | 1.26 | 1.6, 2.8, 2.0 | 3%, 6% | 0.52 | 0.78, 0.87 |
| 5% | 8 | 6 | 26.2% | 1.29 | 1.8, 3.8, 2.3 | 3%, 6% | 0.53 | 0.76, 0.80 |
| 5% | 15 | 2 | 100.0% | 1.15 | 1.3, 1.8, 1.5 | 2%, 3% | 0.47 | 0.83, 0.93 |
| 5% | 15 | 3 | 100.0% | 1.21 | 1.5, 2.3, 1.8 | 2%, 3% | 0.53 | 0.82, 0.90 |
| 5% | 15 | 4 | 100.0% | 1.24 | 1.6, 2.8, 2.0 | 2%, 3% | 0.49 | 0.80, 0.87 |
| 5% | 15 | 6 | 100.0% | 1.28 | 1.8, 3.6, 2.3 | 2%, 3% | 0.50 | 0.79, 0.81 |

- **The spread, a.** The craftsman's premium rises as the spread narrows, towards the 1.66 of one speed: 1.31, 1.41, 1.47 and 1.53 for a of 2, 3, 4 and 6. History's band prefers 4 to 6. So does the one measurement the researcher found, the spread of what people get done in a job (a fifth to a half of the mean, which worked out is a of 3.3 to 6). That is a spread of output and not of how fast people learn. But a narrower spread sends fewer women deep: in the middle version with a of 6 a woman's hour falls to 0.65 of a man's by 2000 and women are 11% of the professionals (`history --version middle --a 6`). The rulers cannot tell 3 from 4, and I leave it at the page's 3.
- **The window, with the bound in.** At three years the bound shuts the five-year trades to most people and the town breaks: the craftsman is paid 9 to 143 times his labourer for a of 3 and more. At five years it shuts the profession for a of 4 and 6, whose pay goes to 8.5 and 36 times the mean by 2021. At eight and fifteen it does not bind and nothing moves but the cost of a year away. So two numbers that nobody has measured decide between a town that works and one that does not, and where it works the bound does nothing. That is the case against it.
- **The window, as the speed of fading.** A year away costs a craftsman 15%, 9%, 6% and 3% at three, five, eight and fifteen years. The measured 2 to 7% asks for ten to fifteen.
- **The rate.** At 5% the craftsman's premium is 1.15 to 1.30 at every spread and window that does not break the town: under history's band for 1750 to 1910 and inside that for 1920 to 1950. The game's 10% is what the old premium asks for.

Run apart from the table:

| Dial | What moves |
|---|---|
| People follow pay more sharply (`history --version complex --theta 20`) | the monthly step, 0.76% for 0.59%; no ruler |
| Work bends more to pay (`--bend 0.5`) | calmer, 0.34% a month; the professional's pay in 1971 at 2.3 for 2.9 |
| The *Dictionary*'s years (`--dict`): a craft three years, the profession seven | the craftsman's premium 1.29 and the professional's pay 1.4 to 1.7, both under history. And the town is restless: 2.7% a month, the servant's wage most of all (a fifth of a year to learn), and one wage turns back on itself in four months of five |
| The weaver at pops.md's five years (`--weaver 5`) | 1.40 of a labourer at best, then 36% off in 34 years |

The *Dictionary*'s years fail twice. Its count leaves general schooling out and is of American work about 1970, so it is short for an English apprenticeship. And learning times of a few months, shorter than the year in which people look again, set up the one true chase the bench shows. I did not find which rule of the short trades does it. pops.md's ladder has nothing between none and a year, and that is calm.

## The wait and the overshoot

`wait` holds the world at 1900, lets the town settle for 200 years, and steps one trade's work up by a quarter.

| version | trade | looks ahead | pay over a labourer's before | at its most (months after) | half the rise gone after | a tenth left after | lowest after, against before |
|---|---|---|---|---|---|---|---|
| complex | craftsman | yes | 1.34 | 2.47 (12) | 2.6 years | 4.8 years | -2.4% |
| complex | craftsman | no | 1.24 | 1.91 (0) | 0.2 years | 2.5 years | -23.2% |
| complex | professional | yes | 1.81 | 3.95 (15) | 2.7 years | 3.6 years | -1.3% |
| complex | professional | no | 1.50 | 3.30 (1) | 1.0 years | 2.1 years | -27.2% |
| simple | craftsman | yes | 1.52 | 2.82 (21) | 4.2 years | 4.8 years | -5.6% |
| simple | craftsman | no | 1.17 | 4.46 (697) | 58.4 years | 58.5 years | -37.3% |
| simple | professional | yes | 4.50 | 12.07 (21) | 8.1 years | 9.5 years | -13.4% |
| simple | professional | no | 22.74 | 56.52 (553) | 46.4 years | 46.8 years | -100.0% |
| middle | craftsman | yes | 1.34 | 2.53 (12) | 2.7 years | 4.8 years | -3.5% |
| middle | craftsman | no | 1.30 | 1.85 (0) | 0.1 years | 0.7 years | -26.1% |
| middle | professional | yes | 1.97 | 5.38 (18) | 3.2 years | 4.3 years | -7.6% |
| middle | professional | no | 1.68 | 2.57 (549) | 46.6 years | 46.8 years | -41.1% |

With the count, pay is at its most a year or two after the step and comes back down as the learners come through. Half the rise is gone in about three years for the crafts (four with one speed) and in three to eight for the profession, and pay settles 1 to 8% under where it began (13% for the simple version's fifteen-year kind). That is the wait pops.md asks for, shorter than the years to learn because the quick, and those who hold part of the years, are through sooner. It is no overshoot. The researcher's page has Freeman's overshoot disputed by Ryoo and Rosen, and the bench stands with them: people who can count the learners do not overshoot.

Without the count (looks ahead "no": today's pay) there is an overshoot of a fifth to two fifths in the versions with a spread, and the simple version does not settle in sixty years.

## The game's three questions

### Do the wages chase each other?

No. `chase` reads each wage's step from month to month through history, with the work asked on its smooth path and with it wandering, and with people following pay at eight and at twenty.

| version | work wanders by | follow pay | wages | a wage's step a month, mean of all | the most restless | the stillest | turns back, at most |
|---|---|---|---|---|---|---|---|
| complex | 0% | 8 | 13 | 0.59% | 1.37% (outworker) | 0.28% (dealer) | 49% |
| complex | 0% | 20 | 13 | 0.76% | 1.81% (hand-loom weaver) | 0.33% (dealer) | 47% |
| complex | 2% | 8 | 13 | 2.19% | 2.53% (bookkeeper) | 1.58% (labourer) | 55% |
| complex | 2% | 20 | 13 | 2.25% | 2.75% (outworker) | 1.66% (labourer) | 54% |
| complex | 5% | 8 | 13 | 4.94% | 6.02% (bookkeeper) | 3.14% (hand-loom weaver) | 56% |
| complex | 5% | 20 | 13 | 5.19% | 6.84% (copy clerk) | 3.43% (labourer) | 59% |
| middle | 0% | 8 | 13 | 0.81% | 1.97% (outworker) | 0.37% (craftsman) | 48% |
| middle | 0% | 20 | 13 | 0.93% | 2.36% (outworker) | 0.43% (dealer) | 49% |
| middle | 2% | 8 | 13 | 2.29% | 2.83% (outworker) | 1.63% (labourer) | 53% |
| middle | 2% | 20 | 13 | 2.51% | 3.98% (outworker) | 1.75% (labourer) | 56% |
| middle | 5% | 8 | 13 | 4.96% | 6.24% (bookkeeper) | 3.39% (hand-loom weaver) | 58% |
| middle | 5% | 20 | 13 | 6.12% | 15.55% (copy clerk) | 3.70% (mill hand) | 59% |
| simple | 0% | 8 | 10 | 0.46% | 0.75% (judge 15) | 0.34% (presence 1) | 50% |
| simple | 0% | 20 | 10 | 0.59% | 0.87% (tend 1) | 0.37% (presence 1) | 51% |
| simple | 2% | 8 | 10 | 2.13% | 2.66% (clerk 5) | 1.38% (haul 0) | 55% |
| simple | 2% | 20 | 10 | 2.22% | 2.71% (clerk 5) | 1.41% (tend 0) | 57% |
| simple | 5% | 8 | 10 | 4.97% | 6.45% (clerk 5) | 3.06% (tend 0) | 58% |
| simple | 5% | 20 | 10 | 5.13% | 6.80% (clerk 1) | 3.15% (tend 0) | 58% |

- On the smooth path a wage steps half to four fifths of a hundredth a month. That is the grain of the bench's own yearly looks, and it is a tenth of the 8% a month this piece was told the game's one wage moves today.
- Wages turn back on the month before about half the time, as a coin would: no saw of two months. In a still town they are flat for centuries, and after a step they come back without a swing (above). So no cycle was found at any length.
- When the work asked wanders (each job's about its path with a spread of 2% or 5%, nine tenths of a month's wandering kept, so a step of about 0.7% or 1.8% a month), the wages step 2.2% and 5.0% a month. That is three times the work's step and a little under what the bend alone gives (one over 0.3). The ladder adds nothing, and the hands that follow take a little off.
- Following pay more sharply changes little, with one exception worth knowing: three speeds, sharp following and work wandering 5% together make one small trade (the copy clerk, one year taught) step 16% a month.
- The one chase the bench shows is with learning times of a few months (the *Dictionary*'s years, above).

What this does not answer: in the game the work asked answers to pay through the works and the shops. The bench hands the work down. Whether thirteen wages chase each other through the goods they buy is for the game's own month to show, and it should be looked at first when this is built.

### What does it cost?

`cost` times 1750 to 2050 for four versions (one thread; the lowest of several readings, and up to twice this with the machine busy).

| version | wages | speeds | cells in the table | cells holding anybody in 1900 | numbers they carry | ms a town-year, 1750 to 2050 | of which the yearly looks | counting and looking ahead | newcomers | learning and deaths | places weighed a year |
|---|---|---|---|---|---|---|---|---|---|---|---|
| simple | 10 | 1 | 2400 | 1222 | 8554 | 2.3 | 0.8 | 0.6 | 0.4 | 0.2 | 12549 |
| no-spread | 13 | 1 | 3120 | 1209 | 10881 | 2.9 | 1.2 | 0.6 | 0.5 | 0.2 | 14560 |
| middle | 13 | 3 | 9360 | 3673 | 33057 | 7.8 | 3.3 | 1.7 | 1.6 | 0.5 | 40064 |
| complex | 13 | 10 | 31200 | 11368 | 102312 | 34.4 | 14.1 | 7.1 | 6.8 | 3.2 | 110762 |

- The cost follows the cells that hold anybody, a little faster than in step: 2 microseconds a cell-year at one speed and 3 at ten.
- Two fifths is the yearly looks, a fifth to a quarter the counting and looking ahead, a fifth the newcomers.
- At the 48 towns pops.md counts in a region of 1900: 0.11 s a year for the simple version, 0.37 s for the middle, 1.65 s for the complex one. pops.md has today's two purses costing the month's line 0.57 s a year, so the middle is two thirds of that and the complex version three times it. Towns do not touch each other in this, so they can go on separate threads.
- Not tried, and the first things to try if it is too dear: hands in bands of five years of age, with only learners kept by the year; looking every second year.

### What must be kept?

- **A cell** (an age, a sex, a speed, a job, learning or working): its people, their mean years taught, and their mean years by doing in each kind of work. Nine numbers with trades told apart, seven without, and one more for a cell of learners (how long they had to wait when they began).
- **A town** in 1900: 1,222 cells holding anybody in the simple version, 3,673 in the middle, 11,368 in the complex one. So 9, 33 and 102 thousand numbers.
- **For the count:** last year's hands by job, sex and age, and the ten-year mean of how they stay. Two tables of 1,560 numbers at thirteen jobs.
- **Besides:** each job's pay, the children by age, and those of fifteen not yet placed.
- **A save** holds all of that: some 36 thousand numbers a town for the middle, so about two million in a region of sixty towns, nine megabytes at four bytes a number (worked out, not measured). pops.md counted on tens of megabytes at most. Everything else the bench holds is reckoned again from these.

Single years of age are the largest factor and the one I would not give up for learners: the wait is made of them. pops.md's generations of ten years were not built, and I think they would blur exactly this.

## What to build into the game first

1. **Kinds of hour with their years, a wage each, and the count.** The simple version: a town's hands by kind of hour (a class and its years) and by year of age, learning or working; each kind's pay found as a class's pay is found today; people choosing at the rate, and counting who will be there. First, because it is the smallest thing that gives a town more than one wage, it uses no number the game has not got (the rate, the bend), it reaches the craftsman's premium, and everything after stands on the count. It costs 2 milliseconds a town-year here. To hold it to: a still town at the arithmetic; the craftsman at 1.45 to 1.6; the monthly step.
2. **Sex and the hours at home,** with some difference between a cell's people (three speeds, or who has children). The part that earns most. To hold it to: a woman's day at 0.60 of a man's in the 1750s and 0.38 in the 1840s; the hand-loom weaver at about 0.4 of a labourer by 1830.
3. **A trade told apart where a town has its works,** with years by doing kept in that kind of work. So that a trade taken can be seen.
4. **Fading at a fifteenth a year by the hours not worked, and taught years that keep.** To hold it to: a year away at 2 to 7%.
5. **Then what the bench could not:** the household that works as one, who may learn a trade, schooling that others pay for. Those are where the rulers it misses point.

**Not to build:** the bound on what a person can hold, the one budget, years carried between kinds. If a late game wants the bound, it wants a ruler of its own first.

## What I would change in pops.md

It is the designer's page and its author's, and I have not touched it. What I would put to them:

1. **Add the rule of what people expect:** they count who will be in the trade on the day they are through. Without it the ladder does not stand.
2. **The weaver is not the five-year trade.** In the table of jobs it is one to two years. "The losers were those whose years were in one kind of work" is the compositor's case. The weaver's is hours that cannot leave the house, and beyond that a household working as one.
3. **Time away.** For "2% ... 9% for a five-year trade and 25% for fifteen" read 1%, 3% and 6%, at a fifteenth a year, with what is taught keeping.
4. **Drop the bound** ("the deepest task of that kind a person can hold is their speed times five"), or mark it as unbuilt and untested. The page's own hope that it binds late if at all is borne out, and that means no ruler can reach it.
5. **The open question on the one budget** has no answer from here: it changes no figure.
6. **"What pins pay"** holds: 1.63 for the speed-one learner (the page: 1.61) and 1.41 with a spread (the page: 1.46 for the middle learner). Add that with both sexes in a town the labourer is not the unlearnt hand, so the craftsman over his labourer reads lower than five years over none.
7. **Being taught takes one's hours,** and what is held by doing fades while one is taught.
8. **Piece 3's second question** has an answer: the old lose, by staying.

## What stays a guess

- **That people count the learners rightly.** It is what makes the bench stand, and I know of no evidence that anybody does it so well. It is 2 to 6% out for most trades in a still town.
- **The spread of speed:** its shape (a power law), its a (3 to 6), that it is fixed at birth and alike for everybody. The researcher found no source for any of it. Its work in the bench could be done by another difference between people.
- **The window:** fifteen years fits one ruler, which is itself read off the rule's arithmetic.
- **Numbers picked by hand:** how sharply people follow pay (8), a woman's hauling (0.6 of a man's, within the half to two thirds the researcher's page gives), a child under five at 0.29 of a year, the machines in the house, half a trade's years being enough to work at it, how near two kinds of work are.
- **The work asked** before 1911 and after 2021, and every trade's years.
- **That a learner is paid nothing.** Apprentices had their keep.
- **What models take.** Two fifths of the judging by 2050 is my guess. With it the professional's pay falls from 2.5 times the mean to 1.4 within fifteen years and the profession grows old.

## Doubts

- **The work asked is given.** Shares of work are then no tests, and nothing here shows what happens when the work answers to pay.
- **One town.** A trade taken in one town would send its hands to another in the game.
- **Every woman has the same house and the same children.** Some of what the spread of speed does here, and some of the bench's missing of women's pay, may come from that alone.
- **The home hour stands for a woman's day wage.** History's figure is for women hired by the day, mostly on farms. I set it against the hour sold at home because that is what such a woman could earn otherwise, and its level leans on two numbers picked by hand and on the share of outwork, which is from memory. Its fall follows the fall of outwork, which is given. What the bench adds is that there is a fall at all: without hours bound at home the outworkers simply leave.
- **The compositor has no ruler,** and its lowest pay differs between versions (0.69 to 0.93) for reasons I did not run down.
- **The monthly step is the bench's grain** (yearly looks, a twelfth a month). The game's wheel will have its own.
- **The timings** were taken with other work on the machine.
- **Three rules that failed are not behind dials,** so their failure cannot be run again from this page.
- **Five speeds were not tried,** nor bands of age, nor a town with doors.

## The commands

After `cargo run --profile work -p isostate-core --example pops_bench --`:

| For | Command |
|---|---|
| The table of rulers | `table` |
| One version whole | `history --version complex` (or `simple`, `middle`, any cut) |
| A still town against the arithmetic | `steady --version simple`; `steady --version complex --years 300`; `steady --version middle --years 300` |
| What is paid and what is seen ahead | `market --version complex --freeze 1750 --at 300` |
| Today's pay as the rule | `steady --version simple --look 0 --years 300`; `history --version simple --look 0` |
| Remembered pay as the rule | `steady --version simple --memory 15 --years 400` (also `--memory 5`, `--memory 40`, and with `--theta 2` or `--theta 1`); `history --version complex --memory 15` |
| The spread, the window and the rate | `hangs` |
| Other dials | `history --version complex --theta 20`; `--bend 0.5`; `--dict`; `--weaver 5`; `history --version middle --window 5`; `--a 4`; `--a 6`; `history --version three-speeds` (the complex version with three speeds and no bound) |
| The wait | `wait` |
| The chase | `chase` |
| Cost and what is kept | `cost` |
| The weaver, the compositor, the professional by years | `series --version complex --trade "hand-loom weaver" --from 1780 --to 1860`; `--trade compositor --from 1960 --to 2000`; `--trade professional --from 2015 --to 2049` |

Nothing is drawn by chance but the wandering of the work in `chase`, which has a seed. The exponentials are the globe's own, and two builds gave the same table to the last digit.
