# The caps: what holds the game where no cause stands

Written on 22 December 2026 by Claude (Opus 5.6). No rule is changed by this page. It lists the bounds in the core's rules, says of each what kind it is, and counts which of them the game leans on in play.

**The view.** Most of the bounds hardly act. A few act nearly all the time, and those few do the work a cause should do. The five that matter most:

- **A works' plant is reckoned at a year of its running cost** in nine judgings of ten, because its own bill is a sixth of that in the middle case.
- **At most 5% of a town leaves in a year,** and three towns in four stand at that bound.
- **A made good that nobody can make more of is priced at the cost of a works not yet built.** That is one good in twelve, town by town, and about half of the money asked for made goods and the farm's.
- **A dug or felled good stops at its price ceiling** in a third of its town-months. Eight times as much is asked there as is sold.
- **A works may borrow no more than its plant's bill,** and more than half of all requests for a loan are cut.

The first and the last are one fault seen twice. The founder counts a plant at a year's running cost, and the lender counts the same plant at its bill.

## What is done now

About 1,280 lines of `crates/isostate-core/src` hold a `min`, a `max` or a `clamp`. Most only keep a sum in order. What is left is four kinds:

| Kind | What it is | Entries | Counted in play |
|---|---|---|---|
| A fact | true of the world or of the sum: a share lies between nothing and one | about 40, grouped below | no |
| A safeguard | keeps the arithmetic from breaking, and should never act | 21 | 16 |
| A rule that is a cap | acts by design, where a cause could stand | 71 | 54 |
| A pace | how fast a thing may move | 35 | 23 |

**The facts, by family.** Shares, know-how, use and what came of an order lie between nothing and one. A shelf, a purse and a wood hold no less than nothing. A square's uses add up to no more than the square, and the land's water and slope take from it. A loan is no more than the lender has. A wood holds no more than its ground can feed. A dearth is between none and complete. Nobody eats less than nothing. These stay.

## How it was counted

`examples/caps.rs` opens a saved game, plays one year, and tallies each bound as the rule passes it (`src/caps.rs`): how often it was passed, how often it changed the quantity, and how far off the unbounded value stood.

- **Nine saves:** planets 7, 1 and 8 on the half-settled start, at the ends of 1850, 1900 and 1950. The year played is the one after. They were written by a build of the same rules (main as of 22 December, with the farm's goods on the month's line).
- **It costs nothing in the game.** The tally stands behind a cargo feature, `caps-count`, and without it every counting line is compiled away. A table switched on by the example would leave a test in places passed over a million times a year.
- **It changes nothing.** The golden games' months are the same with every counting line compiled in as without (`tests/golden_game.rs`, both ways).

```
cargo run --profile work -p isostate-core --features caps-count --example caps -- --out DIR SAVE [SAVE ...]
```

**How to read the tables.** Under each planet are three figures, for 1850, 1900 and 1950: of a hundred times the bound was passed, how many times it changed the quantity (a dash: never passed that year). *Over a tenth* is the share in which it moved the quantity by more than a tenth, over the nine years, weighed by the people, the hands or the money each passing stood for where the site has them. The tables are ranked by it. *How far* is the unbounded value over the bounded one: the middle of the nine medians, then the largest seen. The largest often divides by almost nothing, so I stop at a thousand. Where a bound is only met or not, the table says yes or no, and *over a tenth* is the share in which it was met (so too for the price ceiling).

One year from each save is a snapshot. It says what binds, not what would follow.

## The rules that are caps

Where a rule weighs a choice (a founder's squares, a plant's worth, a loan), it is the choices that are counted, not the towns or the works.

| What it holds | Where | Planet 7 | Planet 1 | Planet 8 | Over a tenth | How far: middle; most | What cause could stand there | Who has it |
|---|---|---|---|---|---|---|---|---|
| A founder looks at 32 squares of a town's | `entry.rs:260` | 100 · 100 · 100 | 100 · 100 · 100 | 100 · 100 · 100 | 100 | 6.7; 39 | a reason to look there: water, coal, a quay | nobody |
| A town learns from all its neighbours together as much as from one next door | `tech.rs:346` | 100 · 100 · 100 | 100 · 100 · 100 | 100 · 100 · 100 | 100 | 36; 47 | who trades with whom, and who moves | `who-knows-how`, parked |
| A plant is reckoned at a year of what its works costs to run, where its own bill is less | `firms.rs:452` | 90 · 90 · 91 | 91 · 92 · 93 | 91 · 91 · 92 | 91 | 6.5; over 1,000 | the whole bill: buildings, hours and all | [matter-plant-bills.md](matter-plant-bills.md), waits |
| No idea is found before history's year | `tech.rs:75` | 92 · 83 · 61 | 96 · 91 · 62 | 100 · 94 · 65 | 83 | 9 years; 64 | what the idea needs, in use: already asked, and met in these cases | decided: [schedule.md](schedule.md) keeps history's year as a floor |
| At most 5% of a town leaves in a year | `people.rs:128` | 94 · 77 · 77 | 59 · 89 · 64 | 85 · 74 · 62 | 73 | 4.4; 53 | what the road costs a family, kin gone before, and a roof at the other end | [who-moves.md](who-moves.md), for arrivals; leaving is not named there |
| A works borrows up to its plant's bill, merchants up to 8 months' sales in stock | `money.rs:224` | 57 · 59 · 54 | 58 · 51 · 53 | 55 · 56 · 52 | 69 | 98; over 1,000 | what the loan will earn, at the rate | on trial, `buyers-made-f` (plant counted at cost); [rate.md](rate.md) |
| A town gives at most a fifth of its people to a founding, and then rests 8 years | `peopling.rs:575` | 67 · 100 · 50 | 100 · 80 · 60 | 0 · 100 · 100 | 65 | 2.0; 12 | a market that pays for itself | nobody |
| No pit is sunk where the shelves hold four months | `mines.rs:593` | 31 · 41 · 76 | 52 · 74 · 78 | 45 · 32 · 89 | 57 | yes or no | a price that falls as the shelf fills | [supply.md](supply.md), piece 4 |
| New pits in a year add 0.15 of a month's market, though one may always open | `mines.rs:585` | 87 · 92 · 87 | 93 · 79 · 94 | 89 · 91 · 39 | 57 | 1.3; 2.5 | the next pit reckoned at the price the last one leaves | BACKLOG, Small pieces (`mines.year_room`) |
| A town sends out at most 0.3 of its stock of a dug good a month | `agents.rs:83` | 62 · 59 · 47 | 60 · 58 · 47 | 57 · 63 · 55 | 55 | 7.5; over 1,000 | the carts and hands there are, and the price the last load leaves behind | [supply.md](supply.md), piece 4 |
| A new works is cut down to its square or the town's purse | `firms.rs:874` | 56 · 48 · 49 | 54 · 52 · 45 | 63 · 61 · 58 | 54 | 7.9; over 1,000 | shares, and ground bought from a neighbour | [works.md](works.md), in part |
| A town takes in a month's asking and its usual stock, and no more | `agents.rs:104` | 52 · 42 · 35 | 70 · 63 · 58 | 64 · 51 · 52 | 54 | 4.3; over 1,000 | the price the next load would fetch there | [supply.md](supply.md), piece 4 |
| A made good whose every way is full is priced at the cost of a works not yet built; the rest go short | `line.rs:1223` | 7 · 8 · 10 | 7 · 8 · 10 | 5 · 7 · 10 | 51 | 17; over 1,000 | what the buyers who read the price would pay | on trial, `buyers-made-f` |
| The price of what is dug, felled or fished: at most 40 times its card, or its reckoned cost if more (how far: asked over sold) | `longrun.rs:127` | 34 · 41 · 47 | 39 · 32 · 30 | 26 · 31 · 32 | 48 | 8.5; over 1,000 | what the last buyer served would pay, on the line the farm's goods have used since 21 December | on trial, `buyers-made-f`; [supply.md](supply.md), piece 4 |
| Making at home, cut to the hours nobody hired | `line.rs:856` | 63 · 30 · 49 | 71 · 41 · 48 | 68 · 40 · 53 | 31 | 1.1; 15 | people walking home from hire while home pays more | a design with a bench, `hours-floor` |
| A quay costs no more than the harbour's dues repay | `ports.rs:624` | 100 · – · – | – · 0 · 0 | – · 50 · 0 | 30 | 16; 16 | true as it is: a plan that must pay | nobody |
| A pit raises what the merchants will take | `mines.rs:814` | 22 · 13 · 16 | 15 · 21 · 13 | 19 · 18 · 13 | 16 | 2.6; over 1,000 | a price that falls until somebody does | [supply.md](supply.md), piece 4 |
| A machine takes no task past its reach | `tasks.rs:1835` | 0 · 25 · 15 | 0 · 16 · 5 | 0 · 19 · 7 | 9 | 1.4; 1.6 | a fact as much as a cap: the next machine has the next reach | [matter-labour.md](matter-labour.md) |
| A town takes in at most a tenth of its people a year | `peopling.rs:252` | 9 · 41 · 12 | 19 · 27 · 9 | 15 · 19 · 8 | 8 | 2.2; 24 | houses, work and news of them | [who-moves.md](who-moves.md), a design that waits |
| A trade's skill stops at 4 times its first | `firms.rs:29` | 8 · 7 · 8 | 7 · 5 · 4 | 7 · 7 · 5 | 6 | 2.9; 139 | the machine the skill is with: a better one, or nothing left to learn | nobody |
| A town's price after squares change market, within floor and ceiling (made goods too) | `peopling.rs:910` | 8 · 6 · 8 | 12 · 10 · 8 | 10 · 3 · 5 | 6 | 1.3; 31 | the mean of the two markets as it stands | [supply.md](supply.md), piece 4 |
| A town's founders put up a quarter of its owners' cash | `firms.rs:832` | 7 · 6 · 5 | 6 · 5 · 6 | 8 · 8 · 6 | 6 | 2.2; over 1,000 | a lender in another town | [rate.md](rate.md), the bank (after 1.0) |
| A short shelf's price is charged to the kitchens and not to the works | `line.rs:1234` | 8 · 7 · 10 | 5 · 8 · 8 | 6 · 9 · 11 | 4 | 1.1; 218 | one price for all who buy that month | [supply.md](supply.md), piece 4, in part |
| What a hand makes at home: no more than last month's inputs came to | `line/sweep.rs:198` | 2 · 3 · 4 | 3 · 6 · 7 | 2 · 3 · 6 | 4 | yes or no | what is on the shelf this month | BACKLOG, Small pieces ("The kitchens' staple") |
| A square's floors stop at 1.5, or 3 once there are frames | `ground.rs:367` | – · 7 · 5 | – · <1 · <1 | – · 1 · 3 | 3 | 1.2; 4.4 | the cost of the next floor against the ground it saves | nobody |
| Carters are at most half the hands | `carting.rs:88` | 9 · 2 · 1 | 3 · 4 · 5 | 5 · 5 · 5 | 3 | 1.2; 3.4 | the price of carriage, which should turn loads away first | nobody |
| A new town's district has 3,000 people | `peopling.rs:461` | 0 · 0 · 0 | 0 · 0 · 20 | 0 · 0 · 0 | 2 | 1.6; 1.6 | a market that pays for itself | nobody |
| An hour at home is worth no less than the wage it could earn | `line/sweep.rs:368` | 3 · 1 · 1 | 1 · 1 · <1 | 3 · 3 · 1 | 2 | 1.5; 4.0 | true as it is, once hours can move | a design with a bench, `hours-floor` |
| House rent takes at most half a household's budget | `ground.rs:304` | – · 0 · 6 | – · 0 · 0 | – · 0 · <1 | 2 | 3.3; 3.3 | families crowding in, or leaving | nobody |
| A works grows only if it holds half the cost | `firms.rs:1125` | 13 · 15 · 15 | 4 · 18 · 8 | 5 · 20 · 7 | 2 | 2.0; 6.2 | a loan at the rate | [rate.md](rate.md) (after 1.0) |
| The merchants bring in what they can pay for | `econ.rs:2118` | 11 · 2 · 4 | 2 · 0 · <1 | 5 · 0 · 0 | 2 | 2.4; 16 | a loan on what is in the cart | nobody |
| The merchants pay makers what they have, and no more | `econ.rs:1679` | 12 · 1 · 4 | <1 · 0 · 0 | 5 · 0 · 0 | 1 | 1.1; 5.8 | credit from the makers, which is a debt | nobody |
| Townsfolk are 6% to 95% of a market area | `towns.rs:297` | 3 · 0 · 4 | 6 · 2 · 2 | 7 · 0 · 0 | 1 | 1.4; 1.5 | who works at what, counted | nobody |
| A works that is not a block of shops takes at most 0.8 of its square | `works.rs:546` | 1 · <1 · 0 | 0 · 0 · <1 | <1 · 0 · <1 | 1 | 1.06; 1.2 | the next square's price | [works.md](works.md) |
| A good costs a works at least a quarter of its town's price, however near its pit | `econ.rs:589` | <1 · <1 · <1 | <1 · <1 · <1 | 2 · <1 · <1 | <1 | 1.6; over 1,000 | the price at the pit head | nobody |
| Pit heads take at most half a square | `mines.rs:655` | 1 · <1 · 1 | 0 · <1 · <1 | 0 · 1 · <1 | <1 | 1.2; 3.1 | what the ground is worth to others | nobody |
| The farm's price climbs no faster in a month than a kept load is worth | `line/land.rs:432` | 11 · 9 · 7 | 8 · 7 · 8 | 10 · 9 · 8 | <1 | 1.00; 29 | a hired hand's pay on the next square | [supply.md](supply.md), piece 4 |
| The land's hands go short where the landlord cannot pay | `econ.rs:1752` | 2 · <1 · 2 | 0 · 0 · 0 | 0 · <1 · 0 | <1 | 1.5; 21 | fewer hands hired the month after | nobody |
| A line orders what its cash pays for | `ways.rs:1324` | 2 · <1 · 0 | <1 · 2 · 2 | 2 · 1 · 0 | <1 | 1.01; 2.1 | true as it is | nobody |
| A good with no maker stands at its ceiling, for those who read the price all the same | `prices.rs:628` | <1 · 0 · <1 | <1 · 0 · 0 | <1 · <1 · 0 | <1 | yes or no | no price, and no order for what cannot be had | BACKLOG, Small pieces |
| The wage at most doubles in a month; past that hands are shared out | `econ.rs:942` | 0 · 2 · <1 | 0 · <1 · <1 | 0 · 1 · <1 | <1 | 1.02; 59 | none is needed: it hardly acts | nobody |
| The wage at most halves in a month | `econ.rs:942` | 0 · 0 · <1 | 0 · 0 · <1 | 0 · 0 · 0 | <1 | 1.2; 1.2 | a floor people would refuse | `hours-floor` |
| The same goods' price: at least a twentieth of its card | `longrun.rs:136` | 0 · 1 · 4 | 1 · 1 · 2 | 0 · <1 · 2 | 0 | 1.1; 1.2 | the digger's own hours, under which nobody digs | [supply.md](supply.md), piece 4 |

**Passed and never reached in the nine years:** a good's first price in a town, within floor and ceiling (`prices.rs:656`); navvies are at most a fifth of the hands (`canals.rs:140`); road menders are at most a tenth of the hands (`crossings.rs:261`); a line raises 35% of its landlords' cash and 8% of its households' (`ways.rs:889`); a line short of cash calls a tenth of its landlords' a month (`ways.rs:1364`); the state takes at most half of pay (`purse.rs:1081`); care takes at most half of what a household spends on comforts (`care.rs:148`); new works draw movers as if they had at most half again the hands (`city.rs:118`); a fished water keeps a fiftieth of its fish (`fish.rs:147`).

**Never passed at all:** teachers are at most a quarter of the hands (`purse.rs:201`); a university's staff is at most a quarter of the hands (`university.rs:90`); the state's roads cost at most 1% of last year's pay (`highways.rs:107`). No schools act had been voted in these games, and no trunk road was planned.

**Read and not counted,** each a cap with a cause to find:

- A railway's upkeep takes at most a fifth of a town's hands and is free past that (on the branch `rail-true`, `railways.rs:120`). The cause: a line that cannot be kept falls out of use. Nobody has it.
- Settlers by ship are at most a twentieth of a port's people a year (`immigration.rs:168`), and what draws them stops at twice the living at home (`immigration.rs:167`). The half-settled start has no settlers by ship.
- In a dearth at most 2% of a town takes ship (`peopling.rs:184`).
- A new town's district has at least 40 squares (`peopling.rs:461`) and stands 8 squares from any other (`peopling.rs:389`), and one town is founded a year.
- No works stands on a square nine tenths built over (`firms.rs`, `can_stand`).
- A works opens a sister with at most four fifths of its cash (`works.rs:721`), and only if six tenths of the cost is found (`works.rs:724`).
- A line that raises less than half its cost is dropped (`ways.rs:907`).
- Canals weigh six districts a year (`canals.rs:150`), and trunk roads join at most ten towns (`highways.rs:111`).
- The land's machines get no better than a set quality, which rises by the year from 1901 (`machines.rs:117`, `machines.rs:164`).
- Births fall no lower than 1.7 a woman in the new way of living (`ages/births.rs:57`).
- Some rules begin at a year: trunk roads (`highways.rs:71`), and people following jobs and house room from 1900 (`city.rs:70`, `ground.rs:98`).

## The paces

A pace always acts, so the figures here are of another kind: of a hundred passings, how many left the quantity a tenth or more short of where it was going.

| What it holds | Where | Planet 7 | Planet 1 | Planet 8 | Over a tenth | How far: middle; most | What the time stands for | The number |
|---|---|---|---|---|---|---|---|---|
| The land's machines move 1/96 of the way a month | `machines.rs:744` | 95 · 93 · 94 | 94 · 90 · 89 | 90 · 93 · 92 | 92 | 3.5; over 1,000 | the old tool worn out before the new is bought | a tool's life of 8 years, picked by hand |
| Machines for tasks go no faster than they wear out | `tasks.rs:2161` | 92 · 97 · 75 | 97 · 93 · 88 | 87 · 93 · 80 | 89 | 1.8; over 1,000 | a machine paid for is used till it breaks | the machine's life, from its card |
| Machines for tasks come in at 1/96 of the way a month, if they are to be had | `tasks.rs:2161` | 92 · 81 · 70 | 80 · 82 · 83 | 76 · 83 · 82 | 81 | 1.6; over 1,000 | the old tool worn out before the new is bought | 8 years, picked by hand |
| A prospect is believed 0.3 of the way a year | `mines.rs:570` | 68 · 85 · 68 | 84 · 97 · 89 | 68 · 85 · 81 | 81 | 1.4; over 1,000 | how long a rise must last before a pit is sunk on it | picked by hand |
| Navvies move a quarter of the way a month | `canals.rs:145` | 80 · 73 · – | 82 · 98 · 89 | 84 · 90 · 64 | 78 | 1.5; over 1,000 | a gang gathering | picked by hand |
| A works nobody needs shuts in its third year of it | `firms.rs:443` | 75 · 73 · 79 | 81 · 68 · 72 | 73 · 73 · 75 | 77 | yes or no | hope, and the owner's savings | picked by hand |
| Road menders move a quarter of the way a month | `crossings.rs:262` | 85 · 72 · 80 | 97 · 100 · 64 | 69 · 80 · 92 | 76 | 1.5; over 1,000 | a gang gathering | picked by hand |
| The land's hands move 0.15 of the way a month | `econ.rs:1201` | 75 · 70 · 74 | 65 · 69 · 71 | 73 · 76 · 79 | 72 | 1.2; over 1,000 | hiring by the season and the year | picked by hand |
| An hour at home's price moves 0.15 of the way a month | `line/sweep.rs:37` | 54 · 62 · 53 | 38 · 55 · 60 | 53 · 62 · 65 | 56 | 1.1; 13 | a household changing its work | picked by hand |
| House rent moves a third of the way a month | `ground.rs:297` | – · 53 · 33 | – · 52 · 47 | – · 56 · 53 | 48 | 1.1; 818 | leases ending | picked by hand, and quick for a lease |
| The share of an input a works counts on getting moves 0.3 of the way a month | `line.rs:412` | 38 · 47 · 52 | 38 · 50 · 54 | 36 · 49 · 58 | 47 | 1.08; over 1,000 | trust in a supplier | picked by hand |
| Carters move a quarter of the way a month | `carting.rs:105` | 49 · 54 · 63 | 40 · 48 · 46 | 38 · 52 · 59 | 46 | 1.09; 4.0 | buying a horse | picked by hand |
| A dug good's price moves at most 12% a month | `prices.rs:158` | 48 · 43 · 48 | 44 · 40 · 32 | 39 · 39 · 39 | 44 | 1.2; 4.3 | what a trader will believe in a month | picked by hand |
| A works' hands move 0.35 of the way a month | `econ.rs:1201` | 79 · 75 · 75 | 68 · 83 · 86 | 68 · 80 · 85 | 42 | 1.8; over 1,000 | finding and teaching hands | picked by hand |
| A square's use moves 0.2 of the way a year | `land.rs:362` | 37 · 40 · 35 | 35 · 43 · 43 | 44 · 48 · 48 | 30 | 1.07; 24 | clearing, draining, a herd bred up | picked by hand |
| The price a works reckons its inputs at moves a third of the way a month | `line/sweep.rs:49` | 29 · 28 · 34 | 19 · 33 · 33 | 21 · 32 · 33 | 29 | 1.05; 115 | stock bought at older prices | picked by hand: about a quarter's stock |
| What a works offers this month is what its hands can make | `line.rs:403` | 60 · 71 · 75 | 64 · 82 · 83 | 54 · 79 · 83 | 28 | 2.4; 2.9 | hiring | the works' 0.35 below |
| A square's building moves 2% a year | `ground.rs:367` | – · 22 · 32 | – · 27 · 32 | – · 13 · 26 | 28 | 1.1; 2.9 | building and pulling down | picked by hand |
| A works grows a fifth a year at the rate's return, and at most a half | `firms.rs:1104` | 38 · 37 · 40 | 32 · 25 · 17 | 31 · 36 · 37 | 27 | 1.2; 35 | building, and finding a manager | picked by hand |
| The price the land hires by moves 0.3 of the way a month | `econ.rs:2296` | 4 · 2 · 4 | 2 · 4 · 5 | 2 · 3 · 4 | 14 | 1.03; 4.8 | a farmer's memory of prices | picked by hand |
| A works under a quarter used sheds 15% a year | `firms.rs:1096` | 12 · 20 · 21 | 10 · 21 · 25 | 5 · 23 · 30 | <1 | 32; over 1,000 | plant sold off or left to rust | picked by hand |

**Never a tenth short:** a dug good's own price level moves at most 12% a month (`prices.rs:37`). **Never passed:** schools rise by 0.15 of the law a year (`purse.rs:1009`).

**Read and not counted:** owners draw 0.4 of a works' spare cash a month and 0.15 of a merchant's (`econ.rs:2325`, `econ.rs:2338`); a wood grows back at 0.12 a year (`woods.rs:88`); know-how spreads at 0.3 a year (`tech.rs:368`); the merchants' memory of sales is 0.8 old and 0.2 new (`econ.rs:2250`), a works' of its inputs 0.7 and 0.3 (`econ.rs:1579`), of its use 0.9 and 0.1 (`econ.rs:1580`); a town's people in town are half last year's count (`towns.rs:92`); an order for plant is spread over its months of building, a quarter a month before (`pace.rs:70`); a works not built in six years is given up (`works.rs:754`); a pit idle for ten years is closed (`mines.rs:125`); the price level follows five years (`longrun.rs:54`). All were picked by hand, as far as the code says.

**The one to look at first is hiring.** Over the year seven in ten of the land's hands stand on squares that want a tenth more or fewer than they have (60% to 85% by save), and it is no better in 1951 than in 1851. The wage is found among hands who cannot move, so part of what looks like a scarce hand is the pace.

## What the caps hide

For the five: what I expect if the bound went, and the cheapest trial that would tell. **Every expectation here is a guess.** None of the trials has been run by me.

**1. A plant at a year's running cost** (`firms.rs:452`).

- *Today.* The note beside it says why: matter's bills for plant are fragments, with no building hours. So the floor is the rule and the bill is the exception. Founders do not see that one plant costs more than another, only that one works runs dearer than another.
- *My guess.* With the floor gone and the bills as they are, every plan returns several times the rate, and founding is held by the town's purse instead. With whole bills, heavy works (furnaces, power stations) would be founded later and larger, and light ones sooner.
- *The trial.* `PLANT_YEARS` at 0, 0.5 and 2, planet 7 from the save of 1850 to 1860. Read the founders' returns and which trades are founded. One constant, three short runs.

**2. At most 5% of a town leaves** (`people.rs:128`).

- *Today.* Each town adds up how much better every other town is, less for distance. Where the sum passes one, a twentieth of the town goes, whatever the sum. The sum is 4.4 in the middle, and it grows with the number of towns, so the bound will be met more as the region fills. A slightly poor town and a starving one lose the same share.
- *My guess.* People would leave the poorest towns several times as fast, and the bound on arrivals, a tenth of a town a year, would then hold most of the growing towns. Wages between towns would draw closer. The cap on arrivals is the one [who-moves.md](who-moves.md) names. This is its other half, and that page does not have it.
- *The trial.* `migration_rate` at 0.10 and 0.20, planet 7 from 1850 to 1870, no code. Read how many towns stand at each of the two bounds, and the spread of wages.

**3. A made good at the cost of a works not yet built** (`line.rs:1223`).

- *Today.* Every way of making it is full, and buyers ask 17 times what the ways give in the middle case. The price does not say so. Machinery is there in nearly every town and month, with soap, beer, building work, slide rules, iron and bricks. Orders for plant are asked again each month, so a part of that is one want counted many times. The share of the money asked runs from 29% to 61%, and planet 1 in 1951 stands at 99%.
- *My guess.* The price of machinery would rise until most of the orders fell away, and its makers would earn enough to grow. Fewer works would be begun, and more finished.
- *The trial.* It is under way: the branch `buyers-made-f` has a switch for the price and one for orders that read it.

**4. The ceiling on what is dug and felled** (`longrun.rs:127`).

- *Today.* Coal is at it in seven tenths of its town-months and up to 97 in a hundred, then timber, stone, clay and copper ore. It is a small part of all that is asked in the region by value, 0% to 4% in December, but what stands there is what the rest is made with. At the ceiling the good goes to whoever asks for most, not to whoever needs it most.
- *My guess.* The price would not run away. Had nothing answered it, a year of the shortages counted here would have put it 1.4 to 1.9 times over the ceiling in the middle case, and 6.6 at most. Some buyers would stop asking and more pits would pay. The next thing to hold would be the two bounds on new pits (0.15 of a market a year, and none in a glut).
- *The trial.* Also on `buyers-made-f` (its switch for what is dug). Without that branch: `price_ceiling` at 400, planet 1 from 1850 to 1860, no code.

**5. A works borrows up to its plant's bill** (`money.rs:224`).

- *Today.* The works that ask are short of cash for the month. The middle one that is cut asks for a hundred times what it may have, which is close to a refusal. The lender reads the same fragment of a bill as in the first of the five.
- *My guess.* Fewer works would shut for want of a month's cash, and hands would be paid on time. Some that ought to shut would stand in debt for years.
- *The trial.* `buyers-made-f` has it too (a lender counts plant at cost). Cheaper still: let the lender use `plant_worth`, as the founder does, for ten years on planet 7.

**Four stand higher in the table and are not among the five.**

- *A founder's 32 squares* and *a town learning from all its neighbours as from one* are reached every time. A bound always reached is a constant. The second is worth a thought all the same: a remote town learns as fast as a central one.
- *No idea before history's year* was decided ([schedule.md](schedule.md)). It holds 61 to 100 of a hundred ideas whose causes are met, for nine years in the middle case and 64 at most. So it is the year that times the ideas today, and not the causes.
- *The rests after a founding* are counted on one to five sites a year, too few to say.

## The safeguards that acted

A safeguard that acts is a rule nobody chose. Nine of the sixteen did.

| What it holds | Where | Planet 7 | Planet 1 | Planet 8 | Over a tenth | How far: middle; most | What it protects |
|---|---|---|---|---|---|---|---|
| A site's rent is bid at 0.01 a month or more | `firms.rs:397` | 9 · 6 · 5 | 11 · 8 · 6 | 1 · 1 · <1 | 5 | 3.8; over 1,000 | a founder from free ground |
| A small shop's waste stops growing at a hundredth of the usual size | `econ.rs:232` | 1 · 4 · 6 | 4 · 9 · 9 | <1 · 5 · 9 | 5 | 2.1; over 1,000 | a power of nearly nothing |
| A wood's felling is spread over at least a twentieth of its square | `econ.rs:1994` | 3 · 2 · 3 | 1 · 1 · 1 | 3 · 1 · <1 | 1 | 1.2; 4.9 | a division by the wood's share |
| At most 40 railways and 12 canals are building | `ways.rs:1137` | 3 · 0 · 0 | 2 · 4 · 0 | 1 · 0 · 0 | 1 | yes or no | the planner's time |
| A use under a hundredth of a square is none | `land.rs:363` | 9 · 8 · 9 | 8 · 6 · 6 | 10 · 7 · 6 | 1 | 2.2; 5.0 | the count of land units |
| Under a hundredth of a unit the price stands still | `prices.rs:580` | <1 · <1 · <1 | <1 · 1 · 2 | <1 · <1 · 1 | <1 | yes or no | a ratio of two crumbs |
| A works pays at most one and a half times the hands its make took | `econ.rs:1575` | 2 · 1 · <1 | 1 · 1 · 1 | 2 · 2 · 1 | <1 | over 1,000; over 1,000 | it says nothing of what (below) |
| A works counts on a twentieth of its inputs though less came | `econ.rs:1226` | 23 · 15 · 8 | 19 · 8 · 11 | 21 · 8 · 10 | <1 | 36; over 1,000 | a division by what came |
| An hour at home is worth at most 1,000 times what it could earn | `line.rs:117` | 0 · 0 · <1 | 0 · 0 · 0 | 0 · 0 · 0 | <1 | yes or no | the search for the price at home from running away |

**Never reached:** the wage stays within 0.02 and 500 of 1750's (`longrun.rs:40`); sinkers are at most a tenth of the hands (`mines.rs:884`); the budget reckons on pay growing between -5% and 10% (`purse.rs:1044`); at most nine in ten of an age die in a year (`ages.rs:376`); the year's reckoning stops at 200 passes (`reckoning.rs:56`); the wage's search gives up at 100 steps, and halves instead (`econ.rs:357`); the search for the price that keeps the land's hands stops at 60 (`line/land.rs:369`).

**Read and not counted:** the places kept for towns (`params.rs:667`; 53 towns stood of 96 in 1951), the distance given to a square no road reaches (`land.rs:167`), the floor of a price made together with another (`joint.rs:79`), the ends of the logit's curve (`econ.rs:54`), and the 24 steps a glut's ladder is cut into (`line/land.rs:125`).

What each finding says:

- **Forty railways at once** is no guard. The planner stopped at forty in 1851 on all three planets and in 1901 on planet 1, at the least (where it starts the year at forty it stops before the count). For those years a number in the code decided how many lines were begun. What should stop it is money and hands, and a railway takes no hands to build on main. The branch `rail-true` gives it navvies.
- **A twentieth of its inputs.** One works in five in 1850, and one in ten in 1950, could reckon on less than a twentieth of an input it needs. They hold about 1% of the works' hands at most, so they are founded or kept and nearly empty: potteries, brickworks, machine shops, dairies, power stations. That is a fault in who is founded where, and the guard hides nothing, but it is where to look.
- **One and a half times the hands its make took.** It acts on 1% to 2% of works-months, where the make fell to almost nothing while the hands were there: meat, milk, quartz. Those hands are sent home unpaid. It is under 1% of the works' hands. It is a rule about pay, and nobody wrote it as one.
- **A site's rent at 0.01 a month.** One founder's square in ten in 1850, on planets 7 and 1, has ground worth nearly nothing. True for empty land. It is harmless while small.
- **A small shop at a hundredth of the size.** Up to 9% of the shops weighed by 1950: gas cookers, offices, power stations. The founder weighs a shop a hundredth of the usual size and is told it wastes no more than that. The least size of a works ([works.md](works.md)) should refuse it first.
- **A use under a hundredth of a square is none.** This one meets a pace, and the two together make a rule nobody wrote. A square moves a fifth of the way a year, so a crop that should have less than a twentieth of a square starts at under a hundredth, is struck out, and starts again the next year. **It can never begin.** That is one in eight to two in five of the squares cotton, hemp and flax want. It covers about 1% of the land. The rule that shares the land gives them such slivers everywhere (BACKLOG.md has that fault), so this may be hiding it.
- **A wood under a twentieth of its square,** in up to 3% of its months. Its felling is spread over more wood than there is, so the cover falls more slowly than it was cut.
- **A thousand times at home** was reached once, in one town in one month of 1951. The missing door between hire and home (`hours-floor`) is what lets the price climb so far.

## What I would do

1. **Give the founder and the lender the same plant.** One number read in two places, until matter writes whole bills. It is a small change, and it takes the contradiction out of the fourth line of the table.
2. **Take the two bounds on moving together,** leaving and arriving, on [who-moves.md](who-moves.md)'s causes. Taking either away alone hands the work to the other.
3. **Let `buyers-made-f` finish.** It holds the third, the fourth and the fifth. Then run this probe again on its saves: the ceiling, the shipping of 0.3 of a stock, the pits' room and the glut should all be gone from the table.
4. **Run the probe once a week of work on the rules.** A new cap that binds shows itself in a few minutes, once built.

## Doubts

- One year from each of nine saves, one start, three planets. The rarer rows (foundings, quays) stand on a handful of passings.
- What stands beyond a bound is what the rule asked for that month, with every other rule in place. Taken away, the bound would change what is asked.
- The share by weight uses what each site knows. For made goods it is the money asked, and that is large just where the good is short.
- The sorting is mine, and some rows could stand under another kind. A machine's reach is near a fact, and so is a plan that must pay.
