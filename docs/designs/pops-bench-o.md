# The ladder on a bench: what a town's pay needs people to be

*The program behind this page (`pops_town` and `pops_hours`) is on the branch `pops-bench-o` and not on main, so the commands below run there.*

Written on 22 December 2026 by Claude (Opus 5.6). The bench for piece 3 of [pops.md](pops.md): one town's people and their work from 1750 to 2050, with a wage for each kind of hour. No rule of the game is touched. Another builder was given the same brief, and I have not looked at their work. The figures of history are [pops-sources.md](pops-sources.md)'s (branch `pops-sources`, 22 December 2026) unless a line says otherwise.

Stella, 22 December 2026, on how to go about it: "do the complex thing first, see if that works and cut it down to the more simple one."

## In short

- **Pay by kind of work can be built, and cheaply.** A town of thirteen kinds, two sexes and ten years of birth to a cell takes 0.3 ms a year and keeps 1,401 numbers. Thirteen wages shake no more than their demand does.
- **Speed, the gate, the one budget and the carrying over between trades can all go.** The budget and the carrying over change nothing. Speed changes one thing worth having: the quick make the deepest work common enough in 1911. The gate, as pops.md has it (fifteen years by doing), is wrong: it leaves that work with 0.38 of the hands it wants by 2001 to 2020, at seven times the mean pay.
- **What must stay:** trades told apart, sex, the household, school apart from learning by doing, and a spread in what people like. Practice that fades is one number, and only the ruler of a year away needs it.
- **One thing pops.md lacks matters most: people must count who is already learning.** Without it, choice by today's pay sends up to four fifths of the simple town into the deepest trade at once, over and over.
- **The craftsman's one and a half is the term served and the rate of interest, and hardly the years a trade takes to learn.** Five years on a learner's keep at 10% give 1.52. Four give 1.36, seven give 2.00, and five at 5% give 1.28.
- **No version gives women's pay, the lowest tenth's growth from 1979, or the full fall of the hand-loom weavers.** Every version keeps few of the 24 rulers: the best in the table keep eight. The bench says which parts matter. It does not say the model is true.

## The two versions, as built

**The town.** Thirteen kinds of hour, in the table under "What is given". Each month every kind's pay is what clears its hours: demand is history's share of the work times pay to the power of minus 0.7. A method stands beside the hands of a kind, does the same work at a cost that falls, and is built while the hands are dearer than it is, so a method is a ceiling on a wage and not a cut in a number. Pay is always over the mean or over a labourer's: the bench has no goods, so it cannot say what a wage buys.

**Choosing.** A person weighs each kind by the pay of a working life at it: school at no pay, years of learning at a learner's keep (a quarter of a labourer's pay), then full pay to 65, all discounted at 10% and the chance of dying. They look once a year, believe the mean pay of about two years, and finish what they begin.

**The complex version** is told person by person (about 20,000 of them), with all of pops.md's parts:

| Part | What it does here |
|---|---|
| speed | drawn at birth, the share at speed x or more x to the minus 3; it shortens learning |
| the gate | work learnt by doing is shut to those whose speed times five years is less than it asks |
| fading | a fifth a year of what is not used; the lost part of a master's time earns a labourer's pay |
| one budget | all held by doing is at most speed times five years, the trade in use first |
| carrying over | part of a trade's years count at those near it |
| school | years taught are apart from years by doing, never fade, and are free up to the school age |
| trades | weaver, fitter, compositor and spinner are kinds of their own |
| sex | strength (0.6 at hauling), doors by law and custom, years broken by children |
| the household | a pooled purse: it can or cannot keep a learner, and a woman stays home where her hour there is worth more than her pay |
| age | strength and pace by age |
| taste | each person likes some kinds better, a spread of about 0.19 in the logarithm of a life's pay |
| looking ahead | *not in pops.md:* a beginner reckons the pay there will be once those already learning are done |

Generations of ten years are in the cells, below, and not here: here each person has a birthday.

There are two ladders. `page` has pops.md's own rungs (one, five, fifteen). Everything else uses the years the sources read, where the weaver takes one and a half and the physician eight at school and seven by doing.

**The simple version** keeps only the kinds with their years, the rate, a wage each and looking ahead. It also needs the spread of taste as a rule for who goes where: with people wholly alike (`simple-alike`) all pick the same kind on the same day and nothing can be read.

**The middle version** is the complex one without speed, the gate, the budget and the carrying over. **Cells** is the middle version as the game would hold it: a table of kind by sex by ten years of birth, no person and no chance, and beside it each kind's learners queued by the year they are in.

## The table

Every ruler against every version. A star stands where the figure, as printed, is in history's range. A dash means the version cannot say. Told by person, each is the mean of eight seeds. `-speed` takes the gate out with it, and `-fade` the budget, since neither can stand alone.

| ruler | history | page | **complex** | -speed | -gate | -fade | -budget | -carry | -taught | -trades | -sex | -house | -body | -ahead | -taste | **middle** | **cells** | **simple** | simple, not ahead |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| craft over labour, 1750-1910 | 1.45 to 1.6 | 1.47* | 1.50* | 1.51* | 1.50* | 1.50* | 1.50* | 1.52* | 1.51* | 1.63 | 1.48* | 1.41 | 1.50* | 1.43 | 1.65 | 1.52* | 1.36 | 1.48* | 2.77 |
| the same, 1920-1950 | 1.2 to 1.35 | 1.42 | 1.44 | 1.45 | 1.44 | 1.44 | 1.44 | 1.44 | 1.44 | 1.67 | 1.43 | 1.46 | 1.48 | 1.39 | 1.56 | 1.45 | 1.36 | 1.71 | 2.02 |
| fitter over labour, 1880-1910 | 1.55 to 1.75 | 1.36 | 1.41 | 1.41 | 1.41 | 1.40 | 1.41 | 1.41 | 1.42 | – | 1.39 | 1.41 | 1.38 | 1.30 | 1.62* | 1.41 | 1.26 | – | – |
| woman's day, unlearnt, 1750s | 0.55 to 0.65 | 0.68 | 0.68 | 0.68 | 0.68 | 0.68 | 0.68 | 0.68 | 0.68 | 0.69 | 1.00 | 0.62* | 0.67 | 0.68 | 0.77 | 0.68 | 0.72 | 1.00 | 1.00 |
| the same, 1840s | 0.35 to 0.45 | 0.69 | 0.69 | 0.69 | 0.69 | 0.69 | 0.69 | 0.69 | 0.70 | 0.67 | 1.00 | 0.63 | 0.68 | 0.69 | 0.76 | 0.69 | 0.75 | 1.00 | 1.00 |
| woman's full week, all work, 1970 | 0.51 to 0.57 | 0.77 | 0.82 | 0.77 | 0.82 | 0.83 | 0.82 | 0.82 | 0.79 | 0.79 | 1.00 | 0.78 | 0.81 | 0.81 | 0.83 | 0.77 | 0.66 | 1.00 | 1.00 |
| the same, 2000 | 0.71 to 0.77 | 0.94 | 0.88 | 0.78 | 0.87 | 0.95 | 0.88 | 0.88 | 0.94 | 0.91 | 1.00 | 0.89 | 0.87 | 0.90 | 0.83 | 0.78 | 0.62 | 1.00 | 1.00 |
| women in paid work, 1851 | 0.4 to 0.46 | 0.45* | 0.45* | 0.45* | 0.45* | 0.45* | 0.45* | 0.45* | 0.45* | 0.44* | 0.99 | 1.00 | 0.45* | 0.45* | 0.47 | 0.45* | 0.48 | 1.00 | 1.00 |
| the same, 1911-1951 | 0.32 to 0.37 | 0.46 | 0.46 | 0.46 | 0.46 | 0.47 | 0.46 | 0.46 | 0.45 | 0.45 | 1.00 | 1.00 | 0.46 | 0.46 | 0.48 | 0.46 | 0.35* | 1.00 | 1.00 |
| judge 15, share over what is wanted, 1911 | 0.85 to 1.15 | 0.70 | 0.89* | 0.49 | 0.90* | 0.90* | 0.89* | 0.88* | 0.68 | 1.16 | 0.98* | 0.88* | 0.93* | 0.89* | 0.95* | 0.49 | 0.53 | 1.04* | 1.39 |
| the same, 2001-2020 | 0.85 to 1.15 | 0.38 | 1.24 | 1.12* | 1.36 | 1.25 | 1.24 | 1.24 | 0.38 | 1.37 | 1.21 | 1.24 | 1.25 | 1.22 | 1.35 | 1.12* | 0.94* | 0.96* | 2.61 |
| judge 15, pay over the mean, 1911 (range from memory) | 2.5 to 4.5 | 2.05 | 1.43 | 4.76 | 1.43 | 1.42 | 1.44 | 1.45 | 2.10 | 1.41 | 1.30 | 1.46 | 1.39 | 1.48 | 1.29 | 4.94 | 4.20* | 2.66* | 1.01 |
| the same, 2001-2020 | 1.5 to 2.5 | 7.03 | 1.52* | 2.11* | 1.38 | 1.48 | 1.52* | 1.52* | 7.00 | 1.55* | 1.50* | 1.48 | 1.52* | 1.59* | 1.36 | 2.11* | 2.60 | 3.92 | 102.46 |
| a year away: operative (1.5 years) | 0 to 0.01 | 0.02 | 0.02 | 0.03 | 0.02 | 0.00* | 0.02 | 0.02 | 0.03 | -0.06 | 0.03 | 0.01* | 0.03 | 0.02 | 0.02 | 0.03 | 0.02 | 0.00* | 0.00* |
| a year away: craft (4) | 0.02 to 0.07 | 0.06* | 0.06* | 0.06* | 0.06* | 0.00 | 0.06* | 0.06* | 0.06* | 0.08 | 0.06* | 0.06* | 0.07* | 0.05* | 0.07* | 0.06* | 0.04* | 0.00 | 0.00 |
| a year away: judge 15 (7 by doing) | 0.02 to 0.07 | 0.12 | 0.05* | 0.11 | 0.05* | 0.00 | 0.05* | 0.05* | 0.12 | 0.05* | 0.06* | 0.06* | 0.06* | 0.06* | 0.05* | 0.11 | 0.13 | 0.00 | 0.00 |
| weaver's pay, 1820 over 1800-06 | 0.35 to 0.5 | 0.54 | 0.72 | 0.71 | 0.72 | 0.71 | 0.72 | 0.72 | 0.72 | – | 0.73 | 0.72 | 0.76 | 0.87 | 0.88 | 0.71 | 0.76 | – | – |
| weaver's pay over a labourer's, 1830s | 0.35 to 0.45 | 0.55 | 0.52 | 0.53 | 0.52 | 0.53 | 0.53 | 0.52 | 0.53 | – | 0.66 | 0.54 | 0.53 | 0.51 | 0.64 | 0.53 | 0.57 | – | – |
| weavers, 1832 over 1820 | 0.85 to 1.05 | 0.70 | 1.15 | 1.14 | 1.15 | 1.12 | 1.15 | 1.15 | 1.15 | – | 0.97* | 0.98* | 1.09 | 1.09 | 0.76 | 1.14 | 0.87* | – | – |
| weavers, 1845 over 1820 | 0.2 to 0.3 | 0.24* | 0.57 | 0.59 | 0.57 | 0.56 | 0.57 | 0.57 | 0.57 | – | 0.45 | 0.68 | 0.56 | 0.52 | 0.09 | 0.59 | 0.28* | – | – |
| weavers' pay down before numbers: years | 10 to 25 | 9.25 | 7.88 | 8.13 | 8.25 | 7.50 | 8.00 | 7.75 | 8.25 | – | 7.38 | 7.88 | 8.13 | -6.25 | -3.75 | 8.13 | 6.00 | – | – |
| shares 1979-99: lowest tenth | 0.05 to 0.25 | -0.64 | -0.67 | -0.64 | -0.67 | -0.67 | -0.67 | -0.67 | -0.54 | -0.35 | -0.71 | -0.67 | -0.68 | -0.69 | -0.71 | -0.64 | -0.51 | -0.50 | -0.25 |
| shares 1979-99: middle six | -0.35 to -0.08 | -0.04 | -0.05 | -0.09* | -0.06 | -0.05 | -0.06 | -0.05 | -0.08* | 0.00 | 0.02 | 0.04 | 0.01 | -0.04 | 0.08 | -0.08* | -0.11* | -0.02 | 0.02 |
| shares 1979-99: top two | 0.3 to 0.75 | 0.49* | 0.45* | 0.56* | 0.46* | 0.45* | 0.45* | 0.45* | 0.47* | 0.01 | 0.44* | 0.19 | 0.45* | 0.45* | 0.16 | 0.53* | 0.59* | 0.43* | 0.08 |
| compositors of 1962 in 1977: own pay over before | - | 0.66 | 0.66 | 0.63 | 0.64 | 0.63 | 0.66 | 0.64 | 0.64 | – | 0.63 | 0.61 | 0.63 | 0.65 | 1.43 | 0.64 | – | – | – |
| models: judge 15's pay over the mean, 2045 over 2022 | - | 0.07 | 0.32 | 0.29 | 0.35 | 0.33 | 0.32 | 0.32 | 0.07 | 0.33 | 0.33 | 0.34 | 0.32 | 0.33 | 0.40 | 0.29 | 0.19 | 0.16 | 0.01 |
| models: judge 15's of 2022 in 2037, own pay over before | - | 0.20 | 0.65 | 0.68 | 0.69 | 0.67 | 0.65 | 0.65 | 0.21 | 0.68 | 0.68 | 0.68 | 0.64 | 0.64 | 0.71 | 0.68 | – | 0.56 | 3.86 |
| **kept, of 24** |  | 5 | 7 | 7 | 6 | 5 | 7 | 7 | 5 | 3 | 7 | 6 | 7 | 6 | 4 | 7 | 8 | 6 | 1 |

**Two of these are not tests.** I chose the term of five years after trying four to seven, with the first ruler in view (five is also what most Glasgow trades served in 1909, and Britain's mean was 5.6 in 1925). I set the worth of an hour at home on women at work in 1851. I also changed several of my own rules after reading early tables: what a learner earns, who can keep one, and that a learner finishes. So read the columns against each other, more than against history. The row of totals is weak: one ruler near an edge moves it. The shares of judge 15 are over what my own path of demand asks, not over the census. The range for its pay in 1911 is from my memory of Routh, unopened; the range for 2001 to 2020 is my guess.

### What each cut costs

| Taken out | Lost | Verdict |
|---|---|---|
| one budget | nothing: hardly a figure moves, since what is not used fades anyway | cut |
| carrying over | nothing | cut |
| the gate | on the sources' ladder, little: hands in judge 15 rise from 1.24 to 1.36 of what is wanted from 2001 on, and its pay slips from 1.5 times the mean to 1.4 | cut |
| speed | judge 15 in 1911 falls from 0.89 of the hands wanted to 0.49, and its pay goes from 1.4 to 4.8 times the mean. Women's pay in 2000 comes nearer (0.88 to 0.78), and judge 15's share in 2001 to 2020 comes into range | cut, with that loss known |
| fading | the year away, all of it | keep, as one number |
| school apart | judge 15 starves behind the gate (0.38); without the gate it has 0.80 of its hands at 4.4 times the mean | keep |
| trades | the weaver and the compositor cannot be asked about; and a loom then holds down every operative's pay for good | keep |
| sex | women's pay is a man's | keep |
| the household | everybody works; the craft premium of the poor century falls to 1.41 | keep |
| age | little: craft pay in 1920 to 1950 moves from 1.44 to 1.48 | keep, since the game counts ages already |
| looking ahead | craft swings and overshoots; in the simple version pay goes wild | keep |
| taste | the weavers are gone by 1845 (0.09 where history has 0.25) and shares lurch | keep |

### Rulers no version reaches

- **A woman's day at unlearnt work in the 1840s** (0.35 to 0.45). The nearest is 0.63. Strength, children and doors take a woman's pay to about 0.68 of a man's and hold it there. History's fell from 0.60 to 0.38, as hand spinning went. Here spinners go home or into service, and nothing pushes the pay of that work down so far.
- **A woman's full week in 1970** (0.54). The middle version gives 0.77. What is left, about three tenths, is less pay for the same hour. That was custom and, until the law, agreement. The bench has no such rule and should not find one by accident: it belongs in the book of laws.
- **The weavers' fall in pay** (to 0.41 of the height by 1820). The middle version gives 0.71. The order is right, pay falling some eight years before numbers, and the low plateau is near (0.53 of a labourer's in the 1830s against 0.37). But told by person the numbers go too slowly (0.59 of 1820's left in 1845, against 0.25). The cells do better there (0.28).
- **The lowest tenth growing from 1979 to 1999.** Here the worst paid in 1979 are copy clerks and minders, which the machines then take. In history they were cleaners, carers and shop hands, whose work no machine took. Everybody has had the clerk's schooling by then, so clerking pays little.

Two more fail in the middle version though others reach them: women at work from 1911 to 1951 (0.46 against 0.35: marriage bars are not in), and a year away from the deepest work (0.11 against at most 0.07).

- **What the richest tenth own** cannot be asked: nobody saves here. Children at work are given and not found.

## Who loses when a method comes

Fifteen years on, in the complex version (one seed). The middle version is within three points except where said. Pay is over the mean of the day.

| Whose | Dead or past work | At home | Still at it | Elsewhere | Own pay, those at work |
|---|---|---|---|---|---|
| Spinners of 1780 | 34% | 39% | 25% | a few | 0.97 |
| Weavers of 1820 | 28% | 42% | 30% | a few | 1.03 |
| Compositors of 1962 | 23% (middle: 41%) | none | 61% | 16% (middle: none) | 0.62 |
| Copy clerks of 1970 | 36% | 23% | 40% | a few | 0.85 |
| Judge 15s of 2022 | 24% | 9% (middle: 5%) | 62% (middle: 73%) | 5% (middle: a few) | 0.66 |

- **A short trade empties by not being entered,** and by women going home. The men who stay are not poorer than they were in 1820, because by 1820 the pay had already fallen.
- **A long trade holds its people.** Compositors stay and lose three to four tenths of their pay, and are still down fifteen years on. That is the loser pops.md looks for.
- **When models come, judge 15 pays 0.29 of what it did over the mean by 2045.** Those trained before lose a third by 2037, and by 2050 two thirds of the town is at work only a person may do. How much and how fast is my guess about what models cost and nothing more. That it falls on those with the most years behind them is the finding.

## The wait

Demand for one kind goes up by half in 1950 and stays, in a town held at 1900. Pay over the same town's without the step:

| Version | Kind | First year | After 5 years | After 10 | Years until four fifths of the rise is gone | Lowest in 60 years |
|---|---|---|---|---|---|---|
| middle | operative (1.5 years) | 1.59 | 1.12 | 0.96 | 6 | 0.96 |
| middle | fitter (4, bound 5) | 1.66 | 1.59 | 1.13 | 11 | 0.92 |
| middle | judge 15 | 1.75 | 1.74 | 1.74 | 18 | 0.88 |
| cells | operative | 1.60 | 1.11 | 0.89 | 5 | 0.88 |
| cells | fitter | 1.67 | 1.55 | 1.10 | 10 | 0.88 |
| cells | judge 15 | 1.75 | 1.73 | 1.72 | 19 | 0.80 |
| middle, not looking ahead | fitter | 1.66 | 1.33 | 0.74 | 6 | 0.47 |
| middle, not looking ahead | judge 15 | 1.74 | 1.37 | 1.28 | 13 | 0.41 |

A shortage lasts as long as the trade takes to learn and a few years more. The overshoot is the choosers' doing: looking ahead makes it a tenth or so, and looking at today's pay a half. The sources call Freeman's overshoot disputed and say students look ahead, which is the calmer of the two.

## The game's three questions

**Do the wages chase each other?** Every kind's demand is shaken by 2.4% a month of its own. (At the bend of 0.3 the game's machines show, that moves one wage 8% a month, as the game's moves now.) A town held at 1880:

| Version | A month's move of pay | Spread over sixty years |
|---|---|---|
| middle | 2.9% | 8% |
| middle, not looking ahead | 3.0% | 28% |
| cells | 2.8% | 10% |
| cells, bend 0.3 | 6.7% | 45% |
| cells, bend 1.4 | 1.4% | 5% |
| cells, pay going 0.15 of the way a month | 0.7% | 12% |
| cells, believing five years' pay and not two | 3.0% | 55% |
| cells, no shocks | 0.3% | 6% |

- **Not from month to month.** Pay moves about as far as its demand, over the bend. Thirteen wages are no worse than one.
- **Over decades they can.** Unshaken cells still swing 6% with a period of about thirty years, a generation of learners. A stiff demand (0.3) or a slow belief (five years) makes that a swing of half.
- **Three things in the table itself made waves until I mended them,** and the game's builder will meet all three. A cell that changes once a year must bring its change in by twelfths. A cell of ten birth years must cross a birthday bit by bit. A household must not turn in a day. The twelfths took the unshaken month's move from 1.4% to 0.5%. The other two took the operatives' swing from 14% to 5%, 1840 to 1910. (Both read as I went; the code before them is not kept.)

**What does it cost?** One thread, a busy machine, so the times are rough:

| Told as | Cells that hold anybody in 1900 | A town's year | Numbers kept |
|---|---|---|---|
| 20 years to a cell | 81 | 0.20 ms | 1,011 |
| 10 years | 135 | 0.29 ms | 1,401 |
| 5 years | 272 | 0.46 ms | 2,181 |
| 1 year | 1,214 | 1.8 ms | 8,421 |
| person by person | 21,495 people | 29 ms | 580,000 |

Sixty towns of ten-year cells would be 17 ms a year. The time goes as the cells times the kinds each weighs, so a town of 28 kinds would cost about four and a half times as much a year (reckoned, not run). Ten years to a cell lose little against one: none of the first four rulers moves by more than 0.03. Stella's ten-year buckets hold.

**What must be kept?** For each cell: people, their mean year of birth, how far they are in practice, the hours they give, and the month's step toward them (and, for women, the part at home, which the count above leaves out: 182 numbers more). For each kind: its learners by sex and year, this month's pay and the pay believed. That is about 12 kB a town, before purses, which this bench does not have.

## What the results hang on

Judge 15's hands over what is wanted, 2001 to 2020, and its pay over the mean:

| Speed's a | pops.md's ladder (fifteen by doing) | the sources' ladder (eight taught, seven by doing) |
|---|---|---|
| 2 | 0.82 at 2.6 | 1.30 at 1.4 |
| 3 | 0.38 at 7.0 | 1.24 at 1.5 |
| 4 | 0.12 at 30 | 1.15 at 1.7 |
| 6 (what the sources lean to) | not run | 0.92 at 2.3 |

- **a** moves nothing but this. Pops.md's gate can live only at a of 2, wider than anything measured.
- **The window.** At three years the complex version keeps one ruler of 24: the gate then shuts the crafts too (their premium goes to 1.90). At eight it is as at five. Without a gate the window sets only what a year away costs. In the middle version the craft loses 10, 6 and 4% at three, five and eight years, and judge 15 loses 18, 11 and 7%. **Eight fits what is measured (2 to 7%) better than five.**
- **The rate.** At 5% the craft premium is 1.28 for 1750 to 1910. With 10% to 1914 and 5% after, it is 1.52 and then 1.18, near history's 1.5 and then 1.2 to 1.35. So the fall after the war can come of the rate alone. A term cut to four does as much (1.30). The bench cannot say which it was.
- **The term** is worth more than anything else: 1.36, 1.52, 2.00 at four, five and seven years.
- **The bend.** At 0.3 the premiums are higher and the swings are large.

## Cells against persons

The cells follow the middle version in most rulers, with two gaps that matter. The craft premium is lower (1.36 against 1.52), since a cell forgets who liked what, and each year draws a few more into a trade than would really go. A term of six brings it to 1.49. And cells follow nobody, so "where did the compositors go" must be asked of the flows between cells as they happen.

## On the game's own hours

My path of demand is stylised, so I played the game as this branch has it (planet 7, half settled, `pops_hours.rs`) to 1950 and read what it asks of each class. Then I gave the bench those totals, keeping my parts inside each class and holding 1950's after that.

| | Haul | Tend, with presence | Clerk | Judge | The wage's mean move in a month, largest town |
|---|---|---|---|---|---|
| the game, 1750 | 38.9% | 41.2% | 4.4% | 15.5% | 1.1% |
| the game, 1850 | 34.1% | 53.7% | 1.8% | 10.4% | 7.1% |
| the game, 1950 | 36.9% | 50.5% | 1.0% | 11.6% | 7.2% |
| my path, 1951 | 14.6% | 59.8% | 12.7% | 12.9% | – |

- **The versions stand in the same order.** The middle version holds: craft at 1.48 to 1910 and 1.22 from 1920 to 1950, judge 15 at 1.03 of the hands wanted in 2001 to 2020. The cells' pay swings 14% over sixty years at a bend of 0.7 and 46% at 0.3, against 10 and 45 on my path.
- **The thinning of the middle is lost.** The two best-paid tenths no longer grow from 1979 to 1999 (-0.06 in the middle version, 0.08 in the cells).
- **The game's work hardly changes over two hundred years.** Hauling is as large in 1950 as in 1750, and clerking shrinks where history's grew about tenfold. So a wage for each kind, put into the game today, would show few of the new kinds of work rising. That is a fault of the hours and no pop will mend it. It is one planet and one start.

## What I would build first

1. **A wage for each kind of hour, and learners in a queue,** in the game's town: cells of kind by sex by ten years of birth, choice at the rate, looking ahead. It is the smallest piece that gives history's premium and the wait, and without the queue and the looking ahead I would not switch on a second wage at all. Begin with few kinds: hauling, unlearnt tending with presence, trades by doing, clerking, judging of five years, judging of fifteen.
2. **A works that can trade one kind of hour for another.** The game's classes go in fixed shares inside a works, and its measured bend is 0.3. At 0.3 a fitters' shortage trebles their pay. This must come with the first piece or straight after it.
3. **The household's choice of hours,** with sex counted, in place of the fixed shares of [hands.md](../rules/hands.md).
4. **The term as a row in the book of laws,** and unequal pay for the same hour as another.
5. **Trades as kinds,** two or three a town at first: those a known method takes.

Practice that fades can wait for 3. Speed, the gate, the budget and the carrying over I would not build. If the deepest work turns out too rare before 1950, I would try speed again, with a of 4 to 6 and no gate.

## What I would change in pops.md

- The deepest rung is eight years taught and seven by doing, not fifteen by doing.
- "What pins pay" is the term and the learner's keep, not the years to learn.
- "A year out loses 25% of a fifteen-year trade" does not follow if a rusty hand can do plain work: 11% at a window of five, 7% at eight.
- Add looking ahead, and the learners' queue, to what a pop needs.
- Speed and the gate go from "hers, settled" to an open question with this table beside it. That is for Stella: the rule is hers.

## What is given

By hand, from history, and mostly from my memory of it: no source gives hours by these kinds. The paths of demand are the weakest thing here. Parts of all hours at equal pay, %, before the named methods take theirs:

| kind | years taught | years by doing | 1750 | 1806 | 1850 | 1911 | 1951 | 2000 | 2050 |
|---|---|---|---|---|---|---|---|---|---|
| haul | 0 | 0 | 46.4 | 41.8 | 36.0 | 24.5 | 14.6 | 6.0 | 3.6 |
| mind | 0 | 0 | 1.9 | 1.9 | 2.7 | 6.4 | 8.7 | 5.0 | 2.7 |
| presence | 0 | 0 | 13.5 | 13.0 | 13.5 | 13.6 | 10.7 | 13.9 | 21.7 |
| spinner | 0 | 0 | 7.7 | 7.4 | 7.2 | 4.5 | 1.9 | 0.5 | 0.5 |
| operative | 0 | 1.5 | 8.7 | 9.3 | 10.8 | 13.6 | 14.6 | 8.9 | 6.3 |
| weaver | 0 | 1.5 | 0.8 | 4.6 | 4.5 | 3.6 | 1.9 | 0.5 | 0.5 |
| craft | 0 | 4 | 13.5 | 12.1 | 11.7 | 10.0 | 9.7 | 7.9 | 6.3 |
| fitter | 0 | 4 | 1.4 | 2.8 | 4.5 | 8.2 | 11.7 | 6.0 | 3.6 |
| compositor | 0 | 6 | 0.2 | 0.3 | 0.4 | 0.5 | 0.7 | 0.7 | 0.6 |
| copy clerk | 1 | 0 | 0.5 | 0.7 | 1.4 | 4.1 | 8.3 | 9.9 | 9.0 |
| bookkeeper | 3 | 1.5 | 0.5 | 0.7 | 1.1 | 2.7 | 4.4 | 7.9 | 8.1 |
| judge 5 | 3 | 3 | 3.9 | 4.2 | 5.0 | 6.4 | 9.7 | 21.8 | 23.5 |
| judge 15 | 8 | 7 | 1.0 | 1.1 | 1.4 | 1.8 | 3.2 | 10.9 | 13.6 |

| method | from | takes | costs at first, over the mean pay | falls a year | reaches | minders |
|---|---|---|---|---|---|---|
| jenny and mule | 1775 | spinner | 0.6 | 5% | 100% | 0.1 |
| power loom | 1808 | weaver | 0.8 | 4% | 100% | 0.18 |
| office machines | 1890 | copy clerk | 0.9 | 2% | 25% | 0.1 |
| Linotype | 1890 | compositor | 0.9 | 2% | 40% | 0 |
| photosetting | 1962 | compositor | 0.8 | 8% | 100% | 0.05 |
| office computing | 1965 | copy clerk | 0.9 | 7% | 95% | 0.05 |
| office computing | 1968 | bookkeeper | 1 | 5% | 80% | 0.05 |
| controlled machines | 1972 | operative | 0.9 | 4% | 60% | 0.1 |
| controlled machines | 1972 | fitter | 1 | 4% | 50% | 0.1 |
| controlled machines | 1972 | mind | 0.8 | 4% | 60% | 0 |
| models | 2023 | bookkeeper | 1 | 12% | 100% | 0.02 |
| models | 2023 | judge 5 | 1 | 10% | 60% | 0.02 |
| models | 2023 | judge 15 | 1.2 | 10% | 80% | 0.02 |

Also given: the school age (10, then 11 in 1893 to 18 in 2013); a labourer's living over bare need (1.3 in 1750, 3 in 1900, 14 in 2000); deaths; children to a woman; the share of girls let into trades, offices and professions; the taste for a kind; the 5% of households that live on property and can keep any learner. They are in `history.rs`, each with its reason or none.

## Doubts

- **Demand is mine.** A share that comes out right in 2001 was put in. Only pay, waits and who goes where are found.
- **No goods, no purse, no other town.** Pay buys nothing, nobody is hungry, no fitter comes from the next valley. A shortage in the game would be shorter for that, or longer where all towns want the same trade.
- **Masters are not needed here to teach.** Pops.md wants a works of the kind in the town and a place in it. Looking ahead does the steadying that places would do. I tried only the one.
- **Judge 15 in 1750** is paid ten times a labourer in the middle version, by a few score people. Small kinds have wild wages, and a small town will have many.
- **The spread of taste** does a great deal and nobody has measured it here. It is where all that is not pay is hidden.
- Pairs of cuts were tried only on the way to the middle.
- 1900 to 2050 leans on dates put in by hand for the methods. The game's own come from causes.

## Commands

`P` is `cargo run --profile work -p isostate-core --example pops_town --`. A version is a name and what is changed of it: `complex:-gate,a=4`, `middle:rate=0.05`, `cells5`. The same command gives the same figures on every run; only the times differ.

```bash
P table --seeds 8 --of "page complex complex:-speed,-gate complex:-gate complex:-fade,-budget complex:-budget complex:-carry complex:-trades complex:-sex complex:-house complex:-taught complex:-body complex:-ahead complex:-taste"
P table --seeds 8 --of "middle cells10 middle:-taught simple simple:-ahead"
P table --seeds 4 --of "page:a=2 page:a=4 complex:a=2 complex:a=4 complex:a=6 complex:window=3 complex:window=8 complex:rate=0.05"
P table --seeds 4 --of "middle:window=3 middle:window=8 middle:rate=0.05 middle:late=0.05 middle:term=4 middle:term=7 middle:bend=0.3 middle:bend=1.4"
P table --seeds 1 --of "cells10:term=6 cells5 cells1"
P follow complex        # who loses; also: follow middle
P years middle          # every tenth year of a version
P wait --of "middle middle:-ahead cells10"
P months --of "middle middle:-ahead cells10 cells10:bend=0.3 cells10:bend=1.4 cells10:moves=0.15 cells10:believe=5"
P months --shock 0 --of "cells10"
P cost                  # times and sizes
P table --seeds 4 --of "middle middle:game=1 cells10 cells10:game=1"
P months --of "cells10:game=1 cells10:game=1,bend=0.3"
P years simple:-ahead   # the herd
P given                 # demand and methods
P check                 # that the books of hours are the people's own
```

The game's own hours, about twenty-five minutes' play: `ISOSTATE_BEHIND=off cargo run --profile work -p isostate-core --example pops_hours -- --seed 7 --start half --to 1950`.

The code is `crates/isostate-core/examples/pops_town/` (`people.rs` the persons, `cells.rs` the cells, `history.rs` what is given, `rulers.rs` the rulers).
