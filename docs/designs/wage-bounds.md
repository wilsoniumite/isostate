# The wage between its bounds, read in the game

Written on 22 December 2026 by Claude. Nothing here is built. It asks one question of played histories: does a town's wage sit where Stella's paper with Johan Båge, *Pinning the Wage to Scarcity and Technology*, says a wage sits?

**It does not. Neither bound holds it, and from 1900 on they stand the wrong way round:** what a machine would do a hand's next task for is under the wage, and what a month of making at home fetches is over it.

- **The ceiling.** Machines are *meant* to do 30% to 45% of all hauling in 2000. They do 0% to 2%. Two hands in five are paid over what the machine would do their next task for, hauling's by 12 to 48 times in the middle.
- **The floor.** A month of making at home is priced at two to six times a man's month for hire in the middle town, and nobody leaves the hire for it.
- **The wage card says otherwise.** Its "at the wage" is read at the share machines are meant to do ("What the card says", below).

## The two bounds, in words

The paper's claims as I read them, in my words:

- **From above.** Where people and machines both do tasks of a kind, the wage equals what the machine costs for the next task a person still does. Tasks no machine can do have no such ceiling.
- **From below.** Nobody works for less than makes the work worth more to them than their best way of living without it. A cheaper living, or a firmer support, moves that.
- **What the wage buys** has a floor of its own. A good cannot cost more than making it by hand costs, so a month's wage buys at least what a month of a hand makes.

The brief for this page used the third as the floor of the wage. They are two things, and they meet in one rule ("The floor's rule", below).

## The two bounds, in the game

| Bound | What answers to it | Where | Does it act? |
|---|---|---|---|
| Ceiling, works | the wage at which the next task goes to a machine | `tasks::next_task`, `TasksYear::town_next` | a reading; nothing in the month reads it |
| Ceiling, land and carting | the same targets, and no mark | `Tasks::land_target`, `cart_target` | not read anywhere; the example works it out |
| Ceiling, as it acts | machines in place take tasks, and fewer hands are wanted | `tasks::held_by_plant`, then the month's demand for hands | yes, and only for machines that have come |
| Floor, making at home | a month at home's price | `Line::home_price`, moved in `line/sweep.rs` | prices what is made by hand; never read against the wage |
| Floor, a living | the cost of a head's floors of need | `State::subcost` | never read against the wage |
| Floor, a guard | 0.02 of the price level | `longrun::WAGE_LO` | a numeric guard |

What sets the wage is neither. One wage a town clears a fixed count of hands (`who_works::supply`: people by age and sex) against what the land and the works would hire (`econ::month_ledger`). The hours at home are a pool apart, and no hand moves between the two.

`next_task` returns the wage itself wherever a machine found reaches past the target, because the target is the task at which wage and machine cost the same. That is the paper's own equality, so it would be right if the machines stood there. They do not.

## The ceiling, measured

Three histories of the half-settled start: planets 7, 1 and 8, saved at 1800 to 2050. They were played on the branch `supply-buyers`, and read here by main's code. "Paid over" is over by more than 5%.

**All hauling** (works, land and carting): the share machines do, the share they are meant to do, and how far the middle hand so paid stands over the machine.

| December | planet 7: do, meant; over | planet 1 | planet 8 |
|---|---|---|---|
| 1800 | 0.2%, 0.3%; 1.3 times | 0.1%, 0.3%; 3.2 | 0.0%, 1.2%; 2.4 |
| 1850 | 2.4%, 0.7%; 1.8 | 1.1%, 0.6%; 1.3 | 2.8%, 1.9%; 1.3 |
| 1900 | 0.9%, 8.4%; 3.1 | 0.6%, 5.2%; 2.7 | 0.6%, 7.3%; 4.4 |
| 1950 | 1.8%, 13.8%; 2.6 | 0.2%, 23.4%; 24 | 0.2%, 30.9%; 21 |
| 2000 | 2.0%, 44.8%; 12 | 0.0%, 30.3%; 24 | 0.0%, 40.0%; 48 |
| 2050 | 1.7%, 44.2%; 15 | 0.0%, 33.6%; 18 | 0.0%, 36.2%; 15 |

**Hands of every class paid over what the machine would do their next task for**, of all hands read:

| December | planet 7 | planet 1 | planet 8 |
|---|---|---|---|
| 1800 | 1% | 1% | 2% |
| 1850 | 12% | 17% | 15% |
| 1900 | 27% | 25% | 25% |
| 1950 | 32% | 32% | 40% |
| 2000 | 46% | 40% | 42% |
| 2050 | 49% | 49% | 51% |

**These two tables are the ruler for a mend.** When the plant comes, *do* rises to *meant* and the paid-over share falls to nought. To run them on another history: `read`, under "Commands".

By class, planet 7:

- **Tending** is meant to be 29% by machine in 2000 and is 0.4%. In the works no machine tends at all (`data/matter/tasks.toml` gives none): there the machine is another method, a power loom for a hand loom, and this reading does not see it.
- **Clerking** is meant to be 45% by machine and is 13%. It is under 1% of the hands.
- **Judging** has no machine until the models (2025 on planet 7). In 2050 they are meant to do 35% and do 2%.
- About a fifth to two fifths of the hands from 1900 on are in work the file names no class for (flax, hemp, cotton and their cloth, mostly). They have no reading.

**When a machine arrives, nothing happens to the wage or the hands.** On planet 7 the tractor is found for 1893 and the electric drive for 1915. The land's hauling is 3% by machine in 1873 and 2% in 1943. Hauling is 38% of all hands in 1900 and 36% in 1975.

**Why: the plant is ordered and does not come.** In Goldwick (planet 7, 2000) a tractor costs a tenth of the wage a month, by the prices quoted. In the month before the save, the region got 16% of the machinery it asked for, 13% of the steel and 0.4% of the electrical goods. The price of machinery does not say so, so a machine looks cheap that cannot be had. This is [supply.md](supply.md)'s "a scarce good's price", met from the side of the wage. The asks count standing orders asked again each month.

**What if the machines did come?** A wage a tenth higher would move the target by only 0.3% to 0.6% of the hands. The schedules are steep: hauling runs from 0.3 to 100. So even a true ceiling will slide with the wage rather than stop it, until machines get cheaper. That is the paper's case of a steep schedule, and here the steepness is picked by hand.

## The floor, measured

**A month at home's price over a man's month for hire** (median town by people; the highest):

| December | planet 7 | planet 1 | planet 8 |
|---|---|---|---|
| 1800 | 2.1; 2.8 | 2.3; 4.0 | 1.6; 3.0 |
| 1850 | 2.6; 26 | 2.2; 3.3 | 1.9; 3.9 |
| 1900 | 5.9; 11 | 4.5; 11 | 4.2; 16 |
| 1950 | 4.8; 220 | 3.6; 13 | 3.9; 30 |
| 2000 | 4.2; 8.6 | 3.5; 12 | 3.2; 233 |
| 2050 | 2.5; 17 | 3.3; 37 | 3.2; 19 |

It is over the wage in every town of every save but three: Velcombe (planet 7, 2050), Goldborough (planet 1, 2000) and Calwater (planet 1, 2050). Most of the home's months are women's, paid half a man's for hire, so against their own pay the gap is about twice as wide.

**Where it is worst:**

| Town | Planet, year | People | A month at home over the wage |
|---|---|---|---|
| Halham | 8, 2000 | 23,000 | 233 |
| Elmdelf | 7, 1950 | 125,000 | 220 |
| Stratmoor | 1, 2050 | 98,000 | 37 |
| Grancombe | 7, 1950 | 100,000 | 34 |
| Blackford | 8, 1950 | 241,000 | 30 |
| Mallowside | 7, 1850 | 90,000 | 26 |

The largest towns are not spared: Sandmere (planet 7, 1900, 437,000 people) stands at 7.4, and Oldmouth (planet 1, 2050, 1.4 million) at 4.1.

**Through every year of the books**, some 12,000 town-years a planet. Each household buys goods that a hand could make for more than the wage. By the middle town-year that making would take a tenth of the hands' time, would pay 3.0 to 3.4 times the wage, and is worth 19% to 25% of a year's wages. Nobody does it: hands a head are within 2.5% of the year's middle town whether making pays least or most. Nor does the wage answer: five years on, it stands within 2% of where it stood against the region's.

**The basket whole, by hand,** is a different question. Taken together, the hand-made goods a household buys would repay a month of making by 0.85 (planet 7), 1.17 (planet 1) and 1.05 (planet 8) of the wage: works make cloth far under a hand's cost, and that pulls the mean down. By that stricter test the wage buys less than a person could make in 40%, 66% and 55% of people-years, and less than half of it in 2% to 5%. Among the longest stretches at under half: Ryemere 1993 to 2003 and Stanwater 2039 to 2047 (planet 1), Blackford 1980 to 1992 (planet 8), Fenley 1962 to 1982 (planet 7).

**A bare living** is almost never the bound. A household's wage falls under it in 1, 15 and 14 town-years: Goldwick 1980 (planet 7), Quenhope 1874, and Norhope in the 2030s (planet 1), Cragness 1966 (planet 8) among them. But the game's floors of need are about a third of a bare-bones basket (`docs/rules/hours.md` on the branch `hours`). The middle household lives at 6.9, 3.1 and 3.8 of them over the whole history, and at 2.7 and 2.4 on planets 1 and 8 after 2000. On a true basket this floor may bind there.

## Is it only the scarcity?

The manager's question: the home's month is priced at prices that scarcity has swollen. What would it pay with each good at what it costs the works that make it?

**For most of the making the question has no answer, because no works makes the good.** What the hands at home made in the year, by the months it took:

| December | planet 7: at goods some works makes | planet 1 | planet 8 |
|---|---|---|---|
| 1800 | 8% | 9% | 9% |
| 1850 | 17% | 8% | 8% |
| 1900 | 16% | 12% | 16% |
| 1950 | 34% | 14% | 35% |
| 2000 | 10% | 13% | 17% |
| 2050 | 12% | 12% | 15% |

Lumber is 64% to 71% of the months and tools 17% to 21%, on every planet at every date. Tools are made of lumber. Their price is the home's hour and little else, so it says how short that hour is and not how short a good is.

For the rest, at the works' cost:

- **Bar iron pays next to nothing.** It is up to 10% of the months. At a finery's cost its iron and fuel cost about as much as it fetches. There the gap was scarcity.
- **5% to 7% of all the months still pay over the wage,** by 4 to 14 times (23% in 1950 on planets 7 and 8, where a works made tools). They are the parts of houses, clothing and pottery, whose rows take little work for a load.

**So what holds the home's month over the wage is a wall and a queue, not dear goods.** The wall: the hours at home are a pool nobody can join. The queue: 59% to 67% of the months go to goods bought as materials by works and by the hands themselves, whose asks read no price (the builder of `buyers-made-f` traced it). Households buy 18% to 28% of them.

**My reading, not measured:** with asks that read a price, the hours at home would mostly be slack, their price would fall to what they are paid for hire, and the floor would drop back under the wage. It would then bind where a floor should: in a town whose works shed their hands.

## The floor's rule

**An hour goes where it pays most.** A town's hands and its people at home are one supply of hours, each at their pay over a man's. The month's one wage is where the hours asked for hire, and the hours asked to make things by hand, take that supply.

- It is the paper's lower bound in the game's quantities: **the wage is never under what a month of the hand's making brings, its price less its materials.** Machines may shed hands, and the wage then falls only until making by hand takes them up.
- It gives the third bound with it. A hand-made good costs its hours at the wage, so a month's wage buys at least what a month of a hand makes.
- It adds no number. It takes some away: `HOME_STEP`, `HOME_REACH`, the pool's own price.

This is supply.md's piece 4, step 1, "One market for an hour of work", already decided. That page says it is "not the wage's floor". I would put it otherwise: it is the half that is work, and the larger half in this game. The other half is what a person does with an hour they do not work.

**It must not come first.** Three things have to be true before it, or it carries a fault into the wage:

1. **Asks for materials and plant read their price.** Otherwise the queue above is served from the hired hands. The making is already 0.28 to 0.33 of the hands for hire until 1950, and the works would lose hands to lumber.
2. **The hand's row for lumber buys its timber.** It takes three quarters of an hour a load and no wood (`data/matter/by_hand.toml`). Two thirds of the floor would stand on wood that costs nothing. Tools follow from it.
3. **Then the wall comes down.**

So the game's hand rows cannot carry the floor today. The form of the rule is true; nine tenths of the making it would stand on is two rows, and one of them is wrong.

**The test:** in every town and month, for each good a hand makes there, price less materials over the hours is no more than the wage. And in the table above, 1.0 where it now reads 2 to 6.

### Is it what `hours` builds?

[hours.md](hours.md)'s pieces 1 and 2 are built on that branch: a household picks how many hours to sell. **That is another thing, and by itself it is no floor.** On its own bench, with no money coming without work, hours *rise* as the wage falls: a household with 0.40 hands a head sells 2,328 hours at a wage of 8 floors, 3,913 at 2, and every hour it has at 1.25 or less. A falling wage brings out more hours, which pushes it down further.

It is a part of the floor for those who have something else to live on. With 4 floors a head coming anyway, the same household sells 199 hours at a wage of 8. There the wage at which hours reach nothing is the paper's own lower bound. So hours chosen makes the floor answer to laws (a rent by head, a pension), and has nothing to answer with while those are small.

| Way out of the hire | Rule | State | What it floors |
|---|---|---|---|
| Making for oneself or for sale | one market for an hour (supply.md, piece 4, step 1) | designed | every town that has materials to buy |
| Rest, on money that comes anyway | hours chosen (hours.md, pieces 1 and 2) | built on `hours` | those with a rent, a pension, a dividend |
| Land without rent | work on free land (hours.md, piece 3) | designed | a frontier; a town with a common |

The first is the smallest that gives a floor. Its hours at home then become a choice too, which `hours` leaves fixed.

### With pops

The page on pops (`docs/designs/pops.md`, on a branch of its own) puts a town's people in groups, with a wage to each kind of hour.

- **The ceiling becomes one for each kind.** Today all hands of a town share a wage, so a machine for hauling cannot lower haulers' pay without lowering clerks'. With a wage a kind, each stands under its own machine's cost. A kind no machine can do has no ceiling, and its wage is set by who else can learn the work.
- **The floor becomes one for each household.** It is the best of making at home, the next trade down that a person can already do, and living on what the household has. So a skilled hand's floor is the plain hand's wage, and the lowest floor is the making and the living.
- **The floor stops being a line and becomes a count.** Groups with different purses leave the hire at different wages. The share who would leave is what the paper's lower bound is in a town of many. A pop short of a living has no floor at all, and the game can count it.
- **The wall round the hours at home goes.** It is a pop by another name today: women, children and the old, with a price of their own.

## The screen

### What the card says today

`wage_card.rs` marks a class "at the wage", and its tooltip says: "Machines take this class's tasks now, up to where a worker and a machine cost the same. The wage cannot climb past it without their taking more." In Goldwick in 2000 that stands over hauling in the works, of which machines do 1%. **It says a thing that is not so.** The mark must be read at the share machines do. The share meant is a plan, and the gap between the two is worth a line of its own.

### A band through time

One chart in the card, with the year on its foot and money a month on a log scale:

- **Wage**, the one heavy line.
- **By machine**, a line a class: what a machine would do the next task for, at the share machines do now. Drawn only for classes with a machine found.
- **Made at home**, one line.
- **Bare living**, one line, thin.

Where the wage lies between, the band is plain. Where the wage is over a class's machine, or under what is made at home, the gap is shaded. The shading is the news.

Sandmere, planet 7, as the card would read it (the machine is the farms': combine in 1850, tractor after):

| | 1850 | 1900 | 2000 |
|---|---|---|---|
| Wage | 5.14 | 2.90 | 4.95 |
| By machine | 3.52 | 1.42 | 0.14 |
| Done by machine | 1% | 0% | 0% |
| Meant | 6% | 12% | 57% |
| Made at home | 11.25 | 21.57 | 17.19 |
| Bare living | 0.49 | 0.26 | 0.24 |

Tooltips, a sentence or two each:

- **By machine:** "What a machine would do the next task for. Over it, a worker is paid more than the machine costs, and firms are waiting for machines."
- **Meant:** "The share firms would give to machines at today's prices, if they could get them."
- **Made at home:** "What a month of making things by hand brings, after materials. Below it, a worker would earn more at home."
- **Bare living:** "What one person's least needs cost for a month."

## Faults found

1. **The card's mark is read at the share meant** (`tasks::next_task` starts from `target`). For the screens.
2. **The land and the carting have no mark,** and hold nearly all the hauling a machine could take (`next_task` takes `on_works` alone).
3. **A machine is priced at a price nobody can buy at** (`tasks::end_month`, `plant`). For supply's scarce good's price.
4. **The hours at home are priced two to six times the wage beside them, and no hand may cross** (`who_works::home`, `line/sweep.rs`). For supply's piece 4, step 1, after the third.
5. **Lumber by hand takes no timber,** and is two thirds of what the hands at home do.
6. **A fifth to two fifths of the hands stand in no class of task from 1900 on** (`data/matter/tasks.toml`).

## Main's own game

Planet 7, half settled, on main as of `fce0873ad`, saved at the turns into 1800, 1850, 1900 and 1950. **It says the same.** The run was stopped there: main after 1950 is not read.

| At the turn into | Hauling by machine: do, meant | Hands paid over the machine | A month at home over the wage, middle town |
|---|---|---|---|
| 1800 | 0.2%, 0.4% | 1% | 1.7 |
| 1850 | 1.9%, 1.0% | 9% | 2.1 |
| 1900 | 1.2%, 8.1% | 21% | 3.4 |
| 1950 | 1.9%, 14.6% | 35% | 3.8 |

## Doubts

- **The three long histories are not main's.** They are the buyers' branch, with its prices for the land's foods. Main agrees where it was read, to 1950 on one planet.
- **"Paid over" leans on the quoted price of plant,** which fault 3 says is not a true price. At the price that would clear, the machine is dearer and the ratio smaller. The gap between *do* and *meant* leans on the same price, since it sets what is meant.
- **The land's hands are split among classes by me:** the game keeps that split for the region only. The minders are spread over the classes.
- **What the hands at home made is a remainder:** what a town made less what its works made, by the year's books. The works' cost has no plant's wear or return in it, so a good "at the works' cost" is priced a little low.
- **A good's buyers are read in the town that made it.** What was sent away is spread as if it went to the same.
- **The reading that the floor would fall under the wage once asks read a price** is an argument from who buys, not a run.

## Commands

`examples/wage_bounds.rs` opens saves and changes none. SAVES is a folder of saves `pN-half-YEAR.isosave`.

```bash
cargo build --profile work -p isostate-core --example wage_bounds --example speed

# the tables of the ceiling and the floor, a planet at a time (7, 1, 8); --towns adds a row a town
wage_bounds read SAVES/p7-half-1800.isosave SAVES/p7-half-1850.isosave SAVES/p7-half-1900.isosave \
                 SAVES/p7-half-1950.isosave SAVES/p7-half-2000.isosave SAVES/p7-half-2050.isosave --towns
# every town and year of the books, and the longest stretches
wage_bounds floors SAVES/p7-half-2050.isosave
# the region year by year, and each machine's coming
wage_bounds years SAVES/p7-half-2050.isosave --every 25
wage_bounds arrival SAVES/p7-half-2050.isosave
# one town taken apart: Goldwick (the largest), and Sandmere
wage_bounds town SAVES/p7-half-2000.isosave
wage_bounds town SAVES/p7-half-1900.isosave --town 2

# main's own history
speed save --seed 7 --start half --at 1760,1800,1850,1900,1950 --end 2050 --dir MAIN
wage_bounds read MAIN/p7-half-1800.isosave MAIN/p7-half-1850.isosave MAIN/p7-half-1900.isosave MAIN/p7-half-1950.isosave
```
