# The floor under the wage: a door that opens one way

Written on 22 December 2026 by Claude (Opus 5.6). A design with a bench. No rule of the game is changed, and every reading here is mine. It follows the measurement of the same night, `wage-bounds.md` (branch `wage-bounds`), which found that a month of making things at home is priced at two to six times a man's month for hire in the middle town, and that nobody leaves hire for it.

**The view: let the hired go home, and do not let the hours tied to the house go to the hirer.** Each group for hire walks home while a month there pays over its own pay, the least paid first. A month at home's price then falls until nobody else would go. The wage's floor is what is left.

## Today

- A town has two pools of hours with a wall between them. **For hire:** a count by age and sex, about 0.40 hands a head, one wage. **At home:** the hours the market does not take, less the house's own work, about a seventh of the people the year through ([rules/hands.md](../rules/hands.md)).
- A month at home has a price of its own (`Line::home_price`). It moves by `HOME_STEP` toward where the hours asked fit the hours there are, and has no ceiling short of `HOME_REACH`, a thousand times what those hours are paid for hire.
- What the hours are paid for hire is that price's **lower** bound (`home_floor`). Nothing is its upper one. **A bound is missing on the side where people could move.** Nobody would saw at home for less than they could hire out for, where they can hire out. And nobody would stay for hire at a third of what sawing pays.
- No hour's pay is ever compared with another's.

## The idea

**Two kinds of hour stand at the door, and it opens for one of them.**

- An hour **for hire** can be worked at home instead. A person needs a few tools, which cost about a month's wages (`tools` in `data/matter/by_hand.toml`), and weeks to learn (a plain weaver, three to six weeks: the Cambridge paper under Rulers, p. 9).
- An hour **tied to the house** cannot be hired out. It comes in pieces, between children, water and meals, and no farm or mill takes it. That is why it was at home to begin with.

So the making at home can draw hands from the hire, and the hire cannot draw the tied hours.

**Who goes first comes out by itself.** By the game's own rows a month of making gives the same load whoever makes it, and a woman's month for hire is paid half a man's. So women go when a month at home passes half the wage, and men only when it passes the whole of it. That is one cause for spinning being women's work, and nobody wrote it in.

### What the floor is, and which one the game should hold

There are two floors, and the paper has both. In my words:

- **What a person can live on without the work.** The wage must be worth the hour, given what one has without it. That is support, land and rest. In the game it belongs to hours chosen ([hours.md](hours.md)) and the laws.
- **What a hand can make.** No good costs more than making it by hand does. That bounds what a wage *buys*, not the wage.

The second has a form in money and a form in goods, and a machine parts them. When the power loom comes, what a month at a hand loom *fetches* falls with cloth's price. What a month at it *makes* does not.

**The game should hold the statement good by good: price less materials, over the hours, is never more than the pay of whoever would make it.** The money floor for cloth then falls away when a mill makes cloth, as it did. The floor in goods needs no rule of its own. If every good in a basket is at or under what it costs by hand, so is the basket.

| In 1750's baskets, the wage of 1760-1800 = 1 | 1760-1800 | 1800-1850 | 1850-1900 | 1900-1950 | 1950-2000 | 2000-2050 |
|---|---|---|---|---|---|---|
| What a month's wage buys | 1.00 | 1.16 | 1.77 | 2.67 | 3.89 | 4.76 |
| A month of making it all oneself, ground rented | 0.73 | 0.67 | 0.63 | 0.60 | 0.60 | 0.60 |
| The same, on empty land | 0.93 | 0.93 | 0.93 | 0.93 | 0.93 | 0.92 |
| *A month at the hand loom, over a man's month for hire* | 0.36 | 0.41 | 0.15 | 0.10 | 0.09 | 0.09 |

The floor in goods stands still for three centuries, and sinks only where ground is rented. The wage climbs away from it. The loom's money floor is gone by 1900.

## The rule

For a town in a month. `W` is the wage. `Z` is the months tied to the house (`who_works::home`). `A` is the months the line asked of the hands at home, at last month's price `H` of a month there. For each group `g` for hire (men, women, children): its pay over a man's `r_g`, its months for hire `N_g`, and **`G_g`, those of them now at home, the one new thing kept.**

1. **Pull.** `pull_g = ln(H / (r_g W))`, held between 0 and 1.
2. **No work there.** `spare = max(Z + sum of G - A, 0)`. It is taken from the groups at home, the best paid for hire first: `back_g`.
3. **They walk.** `G_g += k (pull_g (N_g - G_g) - back_g)`, with `k` the land's own step (`labor_adjust_ex`, 0.15 a month). Many hands are hired by the year or the season, and tools and learning cost a month's pay.
4. **The hire has what is left.** The hands for hire are the count as today, less the sum of `r_g G_g`. The wage is found as today.
5. **The home has what came.** The months at home are `Z + sum of G`. `H` moves by `HOME_STEP` toward where `A` fits them, never under what the tied hours are paid for hire, as today.

At rest, `H` is at most the pay of the last group that went. **Every hand-made good then costs at most its hours at that pay, and its materials.**

**Why it is the smallest true one.**

- It adds one number a group a town, and none picked by hand. `HOME_REACH` becomes a guard that is never met.
- It keeps the month played once. Nothing is sought twice.
- Take away the walking and it saws. Take away the groups and women's hours are priced as men's. Take away the one way and tied hours are hired out by a mill that could not have used them.

**Where it parts from [supply.md](supply.md), piece 4, step 1.** That step puts both pools in one, at one price. It holds the paper's statement too. But it hires out the hours of mothers of small children, and it prices what they make at a man's pay: a month at home stands at 1.00 of the wage when nobody is short of anything. On the bench a wage buys 12% to 25% less under one pool than behind the door, once orders are mended. I would replace the step with this one.

**The lower bound stays, for now.** A tied hour nobody asks for is idle at half a man's pay. It ought to be kept as rest at some lower price. That price is hours chosen's to give, and I add no stand-in for it.

## The bench

`tools/bench/hours_floor.py`: Python's standard library, one town by the month, 1750 to 2050. It has farms, hired work, cloth by hand or mill, and wares and building materials by hand. All its tables take about 80 seconds, and two runs gave the same file.

```bash
python tools/bench/hours_floor.py                 # every table here
python tools/bench/hours_floor.py swing           # one of: floor swing once land weaver orders queue moves laws dials check
python tools/bench/hours_floor.py years today     # every tenth year of a version: today wall switch slow pool door machines
```

**What was fitted.** Three numbers were set together so that the wall reads near the game: how many months of unfilled orders are asked again (1.5), the households' share for wares, and the share laid out on plant. It reads 1.5 to 3.2, where the game's middle towns read 1.6 to 5.9. The later half-centuries are too low. All versions run on the same numbers. People, yields, mills' hours and machines' costs are drawn by hand in the shape of Britain's, and are not sources.

### 1. The versions, with today's orders

Orders blind to the price, and lumber that pays for no wood. "The door" finds its crossing inside the month. "As the game could" is the rule above.

**A month at home over a man's month for hire** (a woman's is 0.50):

| Version | 1760-1800 | 1800-1850 | 1850-1900 | 1900-1950 | 1950-2000 | 2000-2050 |
|---|---|---|---|---|---|---|
| The wall (today) | 1.46 | 1.74 | 2.40 | 3.20 | 2.65 | 2.46 |
| Hard switch, all at once | 0.47 | 0.57 | 0.67 | 0.71 | 0.74 | 0.74 |
| Hard switch, a twelfth a month | 0.48 | 0.49 | 0.50 | 0.51 | 0.51 | 0.52 |
| Hired by the year, tools and learning paid | 0.51 | 0.52 | 0.53 | 0.53 | 0.53 | 0.52 |
| One pool | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 |
| The door | 0.50 | 0.50 | 0.50 | 0.50 | 0.50 | 0.50 |
| **The door, as the game could** | 0.53 | 0.53 | 0.52 | 0.52 | 0.52 | 0.52 |

**Months at home, of all months at home or for hire:**

| Version | 1760-1800 | 1800-1850 | 1850-1900 | 1900-1950 | 1950-2000 | 2000-2050 |
|---|---|---|---|---|---|---|
| The wall (today) | 23% | 23% | 23% | 23% | 23% | 23% |
| One pool | 29% | 30% | 34% | 36% | 37% | 37% |
| **The door, as the game could** | 32% | 33% | 37% | 41% | 43% | 43% |
| *of the hands for hire, gone home* | 6% | 8% | 10% | 13% | 14% | 15% |

Those who go are all women: 31% of the women for hire at first, 74% at the end. No man's pay is reached.

**The month-to-month move of the wage, and the saw** (a month that turns back a move of over 2% with another):

| Version | Mean move | Months that turn back |
|---|---|---|
| The wall (today) | 0.2% | 0% (a month at home's own price: 11.6%, 41%) |
| Hard switch, all at once | 69% | 100% |
| Hard switch, a quarter a month | 13% | 62% |
| Hard switch, a twelfth a month | 3.5% | 50% |
| Hired by the year, tools and learning paid | 0.2% | 0% |
| One pool, found in the month | 2.1% | 17% |
| The door, found in the month | 0.8% | 0% |
| **The door played once, the making asked at last month's wage** | **62%** | **96%** |
| **The door, as the game could: played once, walking** | **0.2%** | **0%** |

**This is the finding for whoever builds it.** The game plays its month once, on last month's prices. A rule that is steady when the crossing is found inside the month is a saw when it is played that way. What cures it is that people walk. The hard switch at a twelfth a month still saws, because its pull is all or nothing. The pull must shrink with the gap.

### 2. With orders and wood mended

| A month at home over a man's month for hire | 1760-1800 | 1800-1850 | 1850-1900 | 1900-1950 | 1950-2000 | 2000-2050 |
|---|---|---|---|---|---|---|
| The wall, orders blind, wood free (today) | 1.46 | 1.74 | 2.40 | 3.20 | 2.65 | 2.46 |
| The wall, orders blind, wood paid | 1.04 | 1.17 | 1.68 | 2.47 | 1.92 | 1.72 |
| The wall, orders read, wood free | 0.63 | 0.67 | 0.75 | 0.87 | 0.93 | 0.96 |
| The wall, both mended | 0.50 | 0.50 | 0.50 | 0.50 | 0.50 | 0.50 |

**The wage builder's reading holds on this bench.** Orders that read their price put the home's month back under a man's wage, with the wall still up. Wood that is paid for puts it at a woman's, with hours idle. Neither is a floor: 0.96 with the wall is luck, and any rise in what is asked goes over it.

With both mended the door is mostly shut. A month at home, free to fall to its worth as rest, stands at 0.36 to 0.48 of the wage, and nobody goes. **Then no wage rests on it: it is a floor, and not a price.**

**What orders do behind the door** (the rule as the game could play it, no saw works):

| Orders | Wood | A month at home over the wage, 1900-1950 | Hands gone home, 1800-1850, 1900-1950 |
|---|---|---|---|
| Blind | free | 0.52 | 8%, 13% |
| Blind | paid | 0.51 | 3%, 5% |
| Blind, a queue of three months | free | 0.68 | 14%, 18% |
| Blind, a queue of three months | paid | 0.56 | 11%, 14% |
| Read | free | 0.51 | 5%, 10% |
| Read | paid | 0.50 | 0%, 0% |

With the same queue of three months the wall's price runs to its last bound (over 600 times). Behind the door it stays under the wage, and the queue costs hands instead. **A longer queue costs more hands** (blind, wood free):

| Months of orders asked at once | A month at home over the wage, and hands gone home: 1800-1850 | 1900-1950 | The wage's mean move; months that turn back |
|---|---|---|---|
| 1.5 (as fitted) | 0.53; 8% | 0.52; 13% | 0.2%; 0% |
| 3 | 0.58; 14% | 0.68; 18% | 0.3%; 0% |
| 4.5 | 0.88; 19% | 1.02; 24% | 0.6%; 1% |
| 6 | 1.02; 26% | 1.03; 32% | 1.1%; 5% |
| 9 | 1.04; 38% | 1.05; 45% | 1.7%; 12% |

So blind orders carry their fault through the door, as hands taken from the farms and works, and past six months' queue as the beginning of a saw. From 4.5 months on men go too, and a man's wage rests on the making.

### 3. When the wage comes to the floor, and leaves it

- **Today's orders:** women's pay rests on it in every half-century.
- **Both mended:** never. With half as many tied hours, or half again as much bought from the hand, 3% to 40% of the women for hire are at home, more of them later.
- **It leaves when works make the hand's goods.** With saw works and smithies from 1800 on hardly anybody has gone home after 1900 (at most 1%), whatever the orders. A month at home free to fall is then worth 0.2 to 0.3 of the wage.
- **It is met when machines take the hauling.** The wage falls from 1.58 of a head's income to 1.10 in 2000-2050, and 4% of the hands go home. With the wall it falls to 1.05. **The floor gives a twentieth back. It does not stop the fall.** Where saw works came too it gives nothing: the hand has no good left that a machine does not make. Under machines the floor must come from land, or a law.

### 4. What a person can reach

| Land | Wage in food over the enclosed parish's, 1760-1800, 1800-1850, 1850-1900 | Hands on it |
|---|---|---|
| Enclosed: none without rent | 1.00, 1.00, 1.00 | 0% |
| A stint: a cow each, no more | 1.00, 1.00, 1.00 | 0% |
| The same, its worth letting hours be kept | 1.01, 1.01, 1.01 | 0% |
| An open common, an eighth of the ground | 1.18, 1.17, 1.16 | 21%, 18%, 14% |
| Empty land for the asking | 1.34, 1.29, 1.10 | 30%, 25%, 9% |

- **Land is the strong floor.** It is the only one here that lifts a man's wage.
- **A common with a stint is an income and no floor.** Everybody has the cow whether they hire out or not, so it changes nobody's next hour. A common anybody may join is a floor: people go until the *mean* month there pays the wage. The law of common land must say which of the two it is.
- **Empty land is firm while there is any,** and holds food's price down with it. How high it stands is one number I set (a month there gives 1.25 times what the last hired hand's gives in 1750). The game has the real one, square by square.
- **Tools** hardly raise the bar. At 10% a year a month's wages in tools is under 1% of pay. They slow the walk, and do not move the floor.
- **A market to sell in** I did not run. A hand can always make for its own house at what the good costs to buy. To sell it must leave the merchant his part. In a far town the floor in money is lower by that part and by the carriage, and the line's prices have both already.

### 5. The weaver

| | 1770-1790 | 1790-1805 | 1805-1820 | 1820-1835 | 1835-1850 | 1850-1870 |
|---|---|---|---|---|---|---|
| Behind the door: a month at the loom over the wage | 0.35 | 0.38 | 0.42 | 0.44 | 0.40 | 0.32 |
| Weavers a hundred people | 4.7 | 4.8 | 4.8 | 4.5 | 3.0 | 0.2 |
| As a trade 6% leave a year: pay over the wage | 0.71 | 0.69 | 0.70 | 0.60 | 0.27 | 0.14 |
| Weavers a hundred people | 2.1 | 2.3 | 2.1 | 1.3 | 0.5 | 0.1 |

Behind the door nobody is ruined by a machine. The cloth goes to the mill and the hours go elsewhere at the same pay. History's weavers stayed, at a third of the pay or less. That needs a trade people leave slowly, which is a pop's own number and no part of this rule. The leaving's pace sets how many are left and hardly their pay: at 3% to 30% a year they earn 0.26 to 0.29 in 1835-1850, because the mill's price sets it.

### 6. Laws

Machines and saw works coming; the wage over the same town without the law:

| Law | 1760-1800 | 1850-1900 | 1950-2000 | 2000-2050 | Idle, 2000-2050 |
|---|---|---|---|---|---|
| Rent by head, a tenth of all income | 1.03 | 1.03 | 1.04 | 1.04 | 0% |
| Rent by head, a fifth | 1.06 | 1.06 | 1.07 | 1.09 | 0% |
| Paid to those out of work, 0.7 of 1750's wage | 1.00 | 1.00 | 1.00 | 1.00 | 0% |
| The same, 0.9 | 1.00 | 1.00 | 1.05 | 1.20 | 17% |
| The same, 1.1 | 1.02 | 1.03 | 1.28 | 1.47 | 32% |

Money by head lifts the wage a little, everywhere. Pay for those out of work does nothing until the wage falls to it, and is then the wage. The strength of the first is hours chosen's curve of rest, put in by its formula and not found here.

### 7. Its made-up numbers turned

With both mended, a month at home over the wage in 1760-1800 and 2000-2050 reads 0.36 and 0.48. Tied hours halved: 0.50, 0.50. Half again: 0.25, 0.30. Wares halved: 0.27, 0.23. Half again: 0.47, 0.50. Orders that bend by 0.7 or by 3 for 1.5: 0.41, 0.50 and 0.32, 0.43. **The level moves by half. The statement does not:** behind the door it is never over the pay of the last group to go. Five runs of luck give the same to 0.01 for the door, and 3.2 to 4.6 for the wall in 1900-1950.

## Rulers

| Ruler | History | Bench |
|---|---|---|
| **The hand-loom weaver's pay over a building labourer's** | About 0.7 in 1768; like a labourer's by the late 1780s; for 1793-1817, 93% over what the 0.7 would have given; a third to a quarter by the middle of the century (Allen 2017, "The Hand-Loom Weaver and the Power Loom", NYU Abu Dhabi working paper 4, pp. 6, 7 and 13; read) | As a trade: 0.7 (put in), 0.7, **0.27**, 0.14. The fall is there, and goes too far. **The golden age is not.** Behind the door: no fall |
| **Their number** | 37,000 in 1780, 240,000 at the peak in 1820 (the same, p. 1 for the first and the peak), about 1.7 a hundred of Britain's people (its people from memory). England and Wales, about 1815: some 130,000 (Cambridge working paper in economic and social history 36, p. 11; read) | 2.1 a hundred to 1820, 0.1 after 1850 |
| **Wages where land was free** | American common labour's real wage over Britain's: about 50% early in the 1800s (Habakkuk 1962), 58% or more late before the Civil War (James and Skinner 1985). Both by report, in a search's extract: the papers would not open | 34%, 29%, 10%. The size is one number I set; that it fades as land fills is not |
| **A cow on the common** | Worth 2.48 pounds a year, 14% of a labourer's income; writers of the time said up to half (Tan 2002, Oxford discussion paper 46, pp. 4 and 18; read) | Put in at a seventh. It moves the wage by 1% |
| **Relief and wages** | In 81 of 261 rural parishes in 1832-33 relief for a family with three children was at or over the wage outside harvest. No fall in the supply of labour was found that would have raised wages where relief was cut after 1834 (Clark and Page 2008, "Welfare Reform, 1834", draft, pp. 3 and 5; read) | Relief under the wage does nothing. Topping up the hired is not on the bench |
| **By-employments** | Inventories overstate men's by about two; women's work fell steeply with the machines for spinning from 1760 (Cambridge Group, overview of 2019, items 7 and 8; read). No share of households was found that I trust | Home months stay at a fifth of all to 2050. **The bench fails this one** |

## What it touches

- **Hours chosen** ([hours.md](hours.md), built on `hours`). One line joins them: *a household's next hour goes to the best of three: hire at `r_g W`, home at `H`, rest at what it is worth.* Hours chosen sets how many hours a person works in a year, reading the better of the two pays. The door sets where they are worked, by the month. A tied hour has two ways out, home and rest, and gets its lower bound from rest.
- **Pops and a wage a kind.** `r_g W` becomes the pay of that person's kind of work, and `G` a pop's own. The rule does not change. The weaver comes here, with a trade that is left slowly.
- **The ceiling.** Lumber, tools and bar iron by hand are part of what plant is made of. Hands who go home make more of it. Whether that fills the plant orders that never come is not on the bench, and is the first thing I would look for in the game.
- **The laws** ([politics.md](politics.md)): **common land** (open, a stint, enclosed) moves the strong floor and needs piece 5. **Rent by head and pensions** act through hours chosen. **Relief** moves the floor only if paid to those *out of work*. The parish as built tops up the hungry, hired or not, and moves no floor. **School and children's work** change who is at the door.
- **The farm's winter.** With a third of the farms' hands coming and going by the season, the wage moves 5% a month. Winter makers take the edge off only where the hand's goods are wanted: 4.3% against 5.1% under today's orders, nothing once mended. It waits for the land's season.

**What shows in the game when it works:**

- The wage card: **Made at home** falls from two to six times the wage to about half of it, and has a second line, **Women's pay**. Where the two touch, the card says so.
- The People screen, Who works: **Gone home**, the share of those for hire who make at home, by sex.
- The goods screen: hand-made goods cheaper, by what the month at home falls.
- A gauge for the builder: the worst town's price less materials over hours, by the pay of whoever makes it. At most 1 at rest.

## Pieces

| # | Piece | Done when |
|---|---|---|
| 1 | **Orders read their price** ([supply.md](supply.md), piece 4, step 2, the other half) | The asks standing over a month fall. The home's month, wall still up, comes down toward the wage |
| 2 | **The door.** Steps 1 to 5 of the rule: `who_works` gives the months for hire by pay; `G` is kept and saved; the supply and the hours at home read it. The gauge | At rest no hand-made good is over its hours at the pay of whoever makes it, and its materials. The wage's month-to-month move is no more than before. Money balances. Hands lost to the home are written down, by decade |
| 3 | **The hand held to its card:** lumber pays its wood, tools are the smithy's (branch `supply-turn-hands`) | The hand's cost of lumber and tools stands beside a source. Hands gone home stay under a tenth |
| 4 | **The card and the People row** | Pictures of a town in 1800 and 1950 |
| 5 | **Work on free land** ([hours.md](hours.md), piece 3): a square with no rent, and an open common, are a third place to go, at the month's pay there, by the same walk | A colony's wage stands over the old country's while land is empty, and the gap closes as it fills |
| 6 | **Rest under the tied hour,** once hours chosen lands: the lower bound of `H` is what the hour is worth kept | Idle hours at home are gone; they are rest, or work |

**I change the order the measurement proposed,** which was orders, lumber, then the door. The mend for the hand's rows was built without a door, and a month at home climbed to 36 times the wage ([rules/hands.md](../rules/hands.md), "What is wrong with it"): it asks three times the hours of a pool nobody can join. On the bench, today's asking trebled (4.5 months of it) leaves the wall's price at its last bound, and the door's at the wage, for a fifth to a quarter of the hands. So the door makes piece 3 safe for prices, and piece 1 must have made it cheap in hands.

Orders still come first, for the hands more than for the price. If piece 1 is late, I would play piece 2 without it on one planet and look, and not land it.

## Doubts

**Known, on the bench:** played once on last month's wage, the door saws when many are at it, and walking cures it. The statement holds whatever the numbers. Land is a stronger floor than making, and making does not hold a wage up against machines.

**Guessed:**

- **That the game will walk as smoothly.** The bench has three hand-made goods and no chains. The game has 84, some made of others, and towns that trade.
- **That blind orders are as I drew them.** In the game a queue may hold far more than the 1.5 months I fitted, and at nine the door gives up two hands in five.
- **That a woman makes in a month at home what a man does.** It is the game's convention, and right for spinning. For sawing and smithing it is doubtful. With strength in it, men would saw and the floor would stand higher.
- **That none of the tied hours can be hired out.** Some could: a harvest, a neighbour's wash. The truth is between the door and one pool, nearer the door until mills and buses.
- **The home does not empty.** On the bench a fifth of all months are still at home in 2050, in the game a set count is. History's went to hire and to rest. That is hours chosen's to mend, and this rule will not.

**Not looked at:** what the money does when a queue is filled; towns apart; children as a group of their own.

## Open, for Stella

Nothing here waits for an answer. Two choices I have made that she may want to overrule:

- **The ruined weaver comes with pops, and not now.** Until then a machine takes a trade's goods and nobody is poorer for having had the trade.
- **An open common and a stinted one are two answers of the law,** since only the first holds a wage up.
