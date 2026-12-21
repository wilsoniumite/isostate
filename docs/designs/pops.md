# Pops: a town's people by household, by what they can do and by age

Written on 21 December 2026 by Claude, in the same session as [wheel.md](wheel.md). Nothing here is built. The question is Stella's; the answer and the order of pieces are my reading, for her and the manager to overrule.

Stella, 21 December 2026: 'seeing "town has one wage" made me realise we will need some way to slice that up.' She named what to slice by:

> 1. age cohort
> 2. capabilities (probably this will need to be related to what tasks someone can do, and can come from age, schooling/uni, or years of work in adjacent areas, or leisure/unemployment (people reeducate themselves))
> 3. household (because people may share a home or split an income etc etc)

And asked: "can we set up pops like vickies but bucketed the way we want? Is that even the right way of doing it, and what do we do now?" Vicky is Victoria 3, which keeps its people as pops: groups alike in trade and place, each with a purse of its own. As she says, they are not split by age.

## In short

- Yes to pops, bucketed our way. A pop here is **the households of one kind and one generation in one town**, with a purse of its own.
- Each of her three is a different sort of thing, and only part of each is a bucket. Age needs no bucket to move through: a pop grows old as a body. What people can do is mostly numbers a pop carries; only the kind of work it is paid for is a bucket. The household is what a pop is.
- A fourth belongs on the list: what they own.
- The game holds more of this than it seems, and [incomes.md](incomes.md) already names the groups. This page adds the household and the generation to them.
- The first slice is two wages a town, plain work and schooled, on a bench before the game.

## What the game keeps today

| Slice | Kept | Missing |
|---|---|---|
| Age | Each town's people by single years, 0 to 79 and 80 over (`ages/cohorts.rs`, [people.md](../rules/people.md)). Each age is half men and half women | Nothing this page needs |
| What they can do | Each age's mean years of school and the living it grew up in (`Carried`); the university's students ([state.md](../rules/state.md)). Work in five classes of task by method, and each year's hands by class ([tasks.md](../rules/tasks.md)). What each class would be paid, reckoned and paid to nobody: four classes, and two kinds, plain and schooled ([pay.md](../rules/pay.md)) | Who can do which class. Years at a kind of work. Learning while out of work. Any wage but the town's one |
| Household | Two groups by what they live on, the hands and the owners, a purse each (`wants::GROUPS`, [wants.md](../rules/wants.md)). Women's work by their age, laid on "as if every woman of 25 were married" ([hands.md](../rules/hands.md)). Needs bought by the head | The household: who shares a home, whose pay is pooled, how many mouths to a worker |
| What they own (my addition) | The owners' purse, and who paid into each works ([owners.md](../rules/owners.md)) | Owners counted by what they own. Savings. What passes to children |

## Why these slices

The paper puts the wage between what the machine that could do the work costs and what a person can live on without the work ([politics.md](politics.md)). In my reading the slices are its two ends, and the people who move between them:

- **What a person can do says which machine stands above their wage.** The tasks' rule already keeps, class by class and town by town, the wage at which the next task goes to a machine (`town_next`, the wage card). With one wage a town, every class is paid as if it stood under the same one.
- **The household says what a person can live on without the work:** another earner under the roof, a rent, a pension, the common. The share who cannot refuse ([hours.md](hours.md)) is a count of households.
- **Age moves a person through both:** school, strength, years at a trade, then living on what was saved or on one's children.
- **What they own is who is paid by the machine.** incomes.md calls that the game's own question.

## Three ways to hold a people

1. **A grid.** Every combination of traits is a box and people are counted in boxes. It is exact, and what moves between boxes is a rate. It serves while the boxes are few. The ages are held so.
2. **Halves.** Keep each trait's total and take the traits as unrelated when a rule needs two at once. Sex is held so today (each age half and half), and marriage (every woman of 25), and school (a mean). It is wrong where traits go together: the schooled marry the schooled, and the old own the land.
3. **Pops.** A list of groups, each with its traits, a count and a purse, made when needed, split when a part of it changes and joined when two are alike. Only what exists costs anything, so any number of traits can be kept. Its costs: every joining averages two purses, a small town's pops are few and coarse, and the order they are worked in must be fixed for every machine to play the same game.

Why Victoria 3's pops have no ages, as I read it: a pop keyed by age loses every person every year, and each move averages what they own with strangers'. The answer is old in the models of saving and pensions, which hold a people by generation (from memory: Auerbach and Kotlikoff 1987): **key a pop by when its heads were born, not by how old they are.** Then nobody leaves a pop by growing older, and what a generation saved stays with it.

## When a trait is a bucket

Three questions of any trait:

1. **Is something paid, owned or voted by it?** Then it is part of a pop's key.
2. **Does it only bend a rate?** Then it is a number the pop carries, as an age carries its mean years of school today.
3. **Does it change by itself with time?** Then the pop carries a date and nobody is moved.

Her list by these:

- **Age** is the third. Inside a pop its people keep their single years, as a town's do now.
- **What they can do** is mostly the second: years of school, and years worked at each class of task, both carried. What a person can do at each class is then reckoned from age, school and those years, and never stored. The kind of work a household is paid for is the first, since a wage is paid by it.
- **The household** is what the pop is: what holds the purse, shares the home and chooses.
- **What they own** is the first for its kind (living on pay, or on property) and the second for how much.

## A pop

**The households of one kind and one generation in one town.**

- **Kind:** what the household lives on. Today's two; next plain hands, schooled hands and owners; in time the six of incomes.md.
- **Generation:** the five years its heads were born in (my pick).
- **It carries:** its people by single years of age with what they carry, which is a `Cohorts` row as a whole town has today; its households; its purse and what it owns; its room.
- A town's people are its pops' sum, as they are its rows' sum today.

What moves between pops, each for a cause, each taking its people, what they carry and their part of the purse:

- a child is born into its parents' pop;
- it leaves home for the pop of its own generation when its pay covers a room and a living, and stays where rent is dear (a cause for the bench);
- a household changes kind as pay and what it can do say;
- it moves town, to the same pop there;
- the old who cannot keep a home join a child's, where no pension reaches them;
- at death what is left goes to the children's generation.

**How many.** Thirteen generations of heads and three kinds are about 40 pops a town, 80 at six kinds: 2,500 to 5,000 in a region of sixty towns. Today a town has two purses.

**What it costs**, read from wheel.md's table and not measured. What households want is 0.02 s of a late year's 6.8 for two purses a town, so forty times the purses is under a second, if it goes by the purse. The labour market is 0.37 s for one wage a town; two wages cleared together should be a few times that. Both are by town, so the threads and the wheel take them.

## What a person can do

- **By class of task first.** The classes are the game's own: haul, tend, clerk, judge, and presence. For each, how much of a hand a person is, from age (strength falls, judgment takes years), school, and years at that class or the one beside it.
- **The class worked at is chosen,** once a year on the pop's own date, where pay times what one can do is most, with a spread so that a generation does not jump as one. That replaces pay.md's `follow_years`, the bare number for hands that "do not choose".
- **Learning out of work.** Those without work, and hours kept ([hours.md](hours.md)), add to what a pop carries, at a rate to be sourced.
- **Her "adjacent areas"** are, at first, the class beside one's own. By families of trades (cloth, metal, the land) is a later piece: it needs a record of years by family.

## Pieces

1. **Two wages a town, on a bench.** One town, plain and schooled hands, the tasks' machines above each and a living below, hands choosing between the two by school and age. Its curves go to the manager before anything enters the game, as hours' do. It has a ruler from its first day: `pay.rs` reckons these two from the game's own record.
2. **Two wages in the game.** The town's row split by kind, each kind with its purse. `pay.rs` goes. This finishes incomes.md's piece 1, "groups of hands by class".
3. **Households.** Who heads one, who shares one and the mouths to a worker, from the ages. Hours are chosen by household (hours.md, piece 2).
4. **Generations.** Each kind split by generation when saving lands ([rate.md](rate.md), R2), so that a purse stays with those who filled it, and something is left to children.
5. **Finer capability.** The four classes, years by class, learning out of work, then families of trades.

## Now

- **Build nothing in the game yet.** The hours' bench and supply's piece 4 are in flight and both settle how a wage is found. The bench of piece 1 touches no file of the game and can start when a builder is free.
- **Keep three doors open in what is in flight.** In hours, write a group as one of a list a town holds, not as the two constants (`wants::GROUPS`, `HANDS`, `OWNERS`, `ByGroup`). In the market's rework, let the labour market take a list of kinds of hands, of length one today. And the month cut by town, which the wheel and the threads both want.

## Rulers

From memory; each to be opened before its number is written down.

- Skilled pay over unskilled: a building craftsman over his labourer, about one and a half in England over several centuries (van Zanden 2009).
- The schooled over the plain from 1750 to 1900 (Williamson 1985, disputed by Feinstein 1988).
- People to a household, about 4.75 in England from the sixteenth century to the early twentieth (Laslett 1972).
- The age of leaving home and of marrying, and the share who lived as servants in another's house (Kussmaul 1981).
- The richest tenth's share of what is owned (Lindert 1986; Alvaredo, Atkinson and Morelli 2018).

## What it touches

- **Incomes** ([incomes.md](incomes.md)): its groups are the kinds here.
- **Hours** ([hours.md](hours.md)): chosen by household; rest and learning are both hours kept.
- **Politics** ([politics.md](politics.md)): a pop is who has a stand and a voice. A closed shop is a wedge on one kind's wage, which needs a wage by kind.
- **The wage card:** it draws a mark for each class already. With a wage a class each mark has its own wage to hold.
- **Supply, piece 4:** "one market for an hour's work" becomes one for each kind of hour.
- **The wheel** ([wheel.md](wheel.md)): a pop decides on a date of its own. The town is still the market's smallest part, since its works hire every kind together.
- **Who moves** ([who-moves.md](who-moves.md)): moving town is a household's choice with a cause, where today a cap holds it.
- **Saves and memory:** 5,000 pops of 81 ages and a few numbers each are small beside the books.

## Open, for Stella

- Is what they own the fourth on the list? It is written in above.
- How fine is what people can do, to begin: the two kinds the game reckons already (my pick), the four classes, or families of trades at once?
- Sex. The game halves every age and gives women history's work and pay of about 1800. It lives inside the household here, in who earns and who minds, and is no bucket. Say if it should be one.
- Whether a player sees pops, as a list to click, or only rows on the People screen.

## Doubts

- Five-year generations are a pick. "The children's generation" knows no family, so an inheritance is spread over everybody a generation younger of the same kind and town.
- The richest and the poorest of a pop share one purse. A kind split further by what it owns would hold that spread, at more pops.
- The cost is read from shares of a year, not measured.
- A town of 2,000 in 80 pops has pops of a dozen households. The counts are real numbers, so the sums hold, but an empty pop must cost nothing.
- Two wages cleared together each month is new. If they chase each other the bench will show it first.
