# Pops: a town's people by household, by what they can do, by sex and by age

**22 December 2026.** Pops are one of [the core systems](../ROADMAP.md#now-the-core-systems-011). The bench this page asks for was built twice, by two builders who did not see each other's work ([pops-bench-o.md](pops-bench-o.md), [pops-bench-f.md](pops-bench-f.md)). They agree on what to cut: the one budget, and years carried from one trade to another. They agree on what to build first: a wage for each kind of hour, and a count of who is learning what. They differ on whether people learn at different speeds. The first step into the game changes nothing in it: the groups as a list and a wage for each kind of work, all equal.

Written on 21 December 2026 by Claude, in the same session as [wheel.md](wheel.md), and written again that evening after Stella's reply and after the turn landed (fce0873). Nothing here is built. The questions, and the decisions marked as hers, are Stella's. The rest is my reading, for her and the manager to overrule. The talk about what people can do is not finished.

Stella, 21 December 2026: 'seeing "town has one wage" made me realise we will need some way to slice that up.' She named what to slice by:

> 1. age cohort
> 2. capabilities (probably this will need to be related to what tasks someone can do, and can come from age, schooling/uni, or years of work in adjacent areas, or leisure/unemployment (people reeducate themselves))
> 3. household (because people may share a home or split an income etc etc)

And asked: "can we set up pops like vickies but bucketed the way we want? Is that even the right way of doing it, and what do we do now?" Vicky is Victoria 3, which keeps its people as pops: groups alike in trade and place, each with a purse of its own.

Her reply to the first writing of this page, the same day:

- **Age:** "do birth year sure, but maybe 10 year buckets that fill up."
- **The cost:** "I know one of vickies biggest computational challenges is pops." Of the code that splits and joins them: "Perhaps they just did a bad job and we can be smarter, but I wouldn't take the challenge for granted."
- **What they own:** "agreed".
- **Sex:** "lets split by sex, that's an important historic dimension."
- **What people can do:** "Too coarse will be bad, as will too fine, and being coarse about where you can get experience may also be a problem. my feeling is five classes of task and two ways to get capability is too few on both fronts." Her sketch is under "What a person can do", with her warning: "please don't take this as gospel, lets talk about it".

Her second reply, the same evening:

- **On adaptive as what is taught against what is learnt by doing:** "Yes I suppose so. The book teaches you black scholes, but then you use quantlib and never write black scholes anyways."
- **On innate, a spread or a gate:** "Perhaps both? I hate to say it but i feel like there are some things some people never learn, so it could compress years: say everyone can keep 5 years of learning at a time, but someone three times faster is the only one who can maintain a 15 year level difficulty adaptive task, compressing those 15 years to five or fewer. a 15 year non adaptive task takes 15 years for the first person and 5 for the second, but only the second can do the 15 year adaptive task."
- **On the trades kept in a table beside the pops:** "I'm not sure how your idea would work really, but perhaps otherwise pops will be computationally impossible?"

Her third reply, the same evening:

- **On the window, one length or by how fast a kind of work changes:** "yeah I guess it should be fixed because if learning rate is variable across people, then like, scale that and capacity up at the same time?"
- **On speed drawn alike for every sex, town and kind of household:** "yeah".

## Where it stands

- **Hers, settled:** what they own is the fourth slice. People are split by sex. A generation is kept by its years of birth. Adaptive is what is learnt by doing, against what is taught. Innate is both a spread and a gate, from one speed of learning ("Speed, and what must be kept up"). The window is one length for everybody and for all work learnt by doing, and a person's speed scales how fast they learn and how much they hold together. Speed is drawn alike for every sex, town and kind of household.
- **Hers, leaning:** ten years to a generation.
- **Changed by her doubt:** the trade a head has learnt is part of the pop's key, and no table beside it.
- **Open between us:** how wide the spread of speed is, which is one number. Whether the five years are one budget for all a person has learnt by doing. How many classes and years. Whether a player sees pops.

## In short

- A pop is **the households of one kind and one ten years of birth in one town**, with a purse of its own. A hand's kind is how long the work took to learn and, where the years are in one kind of work, the trade. Its people are counted by sex, by single years of age and by their own trade inside it.
- A pop is a cell of a table whose shape is fixed when a game opens. It is never a thing that is made, split or joined. That is my answer to the cost, and it has a price: every move averages what it carries.
- Measured on the turn's game: as the month is written, one more purse a town costs 0.29 s a year by 1900, because the market reads every purse about 1,100 times a town-month. Forty pops a town would cost nearly twice what the whole year does now. On a bench the cure holds: with the shop's part reckoned once, 300 purses are read at 1.4 µs where they cost 134, to the same digits; in sixteen classes by money a head the cost does not grow with the pops at all. So pops are not too dear, and the trade can go in the key.
- What people can do: the game's five classes say what kind of doer a task needs. Stella's ladder of years says how long a person takes to learn it. A task needs both, and the ladder is what the game lacks.
- People differ in one thing, how fast they learn, drawn alike for everybody. What is taught keeps. What is learnt by doing is held only as far as a person's speed times five years, which gates the deepest work and nothing else.

## What the game keeps today

| Slice | Kept | Missing |
|---|---|---|
| Age | Each town's people by single years, 0 to 79 and 80 over (`ages/cohorts.rs`, [people.md](../rules/people.md)) | Nothing this page needs |
| Sex | Each age is taken as half men and half women. Women work and are paid at history's rates of about 1800: half a man's pay, a day a week while the children are young ([hands.md](../rules/hands.md)) | Sex as a count. Its work and pay as outcomes |
| What they can do | Each age's mean years of school and the living it grew up in (`Carried`); the university's students ([state.md](../rules/state.md)). Work in five classes of task, and each year's hands by class ([tasks.md](../rules/tasks.md)). What each class would be paid, reckoned and paid to nobody ([pay.md](../rules/pay.md)) | How long a task takes to learn. Who has learnt it, and where. Any wage but the town's one |
| Household | Two groups by what they live on, the hands and the owners, a purse each ([wants.md](../rules/wants.md)). Since the turn, the hours at home of women, children and the old: a pool apart from the hired hands, with a price of its own (`who_works::home`, `Line::home_price`) | The household: who shares a home, whose pay is pooled, how many mouths to a worker, who stays home |
| What they own | The owners' purse, and who paid into each works ([owners.md](../rules/owners.md)) | Owners counted by what they own. Savings. What passes to children |

Two things in that table are worth a second look. A town already has two prices for an hour, the wage and a month at home's, and the wall between them is drawn by sex and age: on planet 7 a month at home is priced at about twice the wage in the middle town, and in [supply.md](supply.md)'s words, "Nobody leaves a works for four times the pay at home". And the two groups are written as two: `wants::GROUPS`, and in the turn's line `Town { heads: [f64; 2], .. }` and `for k in 0..2`.

## Why these slices

The paper puts the wage between what the machine that could do the work costs and what a person can live on without the work ([politics.md](politics.md)). In my reading the slices are its two ends, and the people who move between them:

- **What a person can do says which machine stands above their wage.** The tasks' rule keeps, class by class and town by town, the wage at which the next task goes to a machine (`town_next`, the wage card). With one wage a town, every class is paid as if it stood under the same one.
- **The household says what a person can live on without the work:** another earner under the roof, a rent, a pension, the common.
- **Age and sex move a person through both:** school, strength, years at a trade, children to mind, then living on what was saved or on one's children.
- **What they own is who is paid by the machine,** which [incomes.md](incomes.md) calls the game's own question.

## Three ways to hold a people

1. **A grid.** Every combination of traits is a box and people are counted in boxes. It is exact, and what moves between boxes is a rate. It serves while the boxes are few. The ages are held so.
2. **Halves.** Keep each trait's total and take the traits as unrelated when a rule needs two at once. Sex is held so today, and marriage ("as if every woman of 25 were married"), and school (a mean). It is wrong where traits go together: the schooled marry the schooled, and the old own the land.
3. **Things.** A list of groups, each with its traits, a count and a purse, made when a new mix of traits appears, split when a part changes and joined when two are alike. Any number of traits can be kept. Victoria 3's pops are these.

## A pop is a cell, never a thing

Stella's warning is the cost of the third way, as I understand it (from memory, not opened). A pop there is keyed by trade, culture, faith and place. Every move, conversion and change of trade makes or feeds another pop, the keys multiply with no end, and the count grows through a game. Its game is a hundred years, 1836 to 1936; ours is three hundred.

Here a pop is a cell of a grid: town, kind, ten years of birth. The grid's shape is fixed when the game opens.

- Moving house, changing kind and dying are sums between two cells. Nothing is made, sought or joined, the order is the table's own on every machine, and the count cannot grow.
- **The price is averaging.** Whatever arrives in a cell is averaged with what is there. So the key must hold whatever must not blur, and that is the whole use of "when a trait is a bucket" below.
- **A trait enters the key only where something is paid by it,** and then only with the values a town has. The trade a hand has learnt is such a trait: pay goes by it, and of matter's sixty kinds of work a town holds those it has works for. In the first writing of this page it was kept in a table beside the pops, for the cost. Stella doubted it. The cost turned out to lie elsewhere (below), and a table beside the pops cannot show what the game most asks: the households of one trade going short when a method takes their work. They would share a purse with every other trade of their years, and the weaver's hunger would be lost in the fitter's plenty. So a pop's key is its head's kind and trade, and everybody else under the roof is counted by their own trade inside it, as they are by sex and age.

**What a purse costs, measured** on the turn's game (planet 7, half settled; a probe not kept, with a counter in `line.rs`). Timed in the largest town at 1800, 1850 and 1900, and counted over 1891 to 1900, when the region has 48 towns:

| | a call | calls for one purse, a town-month |
|---|---|---|
| a household's choice (`wants::choose_lam`) | 3 µs | 1 |
| the town's clearing, each buyer more (`wants::clear_town`) | 5 µs | 1 |
| one good's demand along its price (`wants::one_good`) | 0.35 to 0.45 µs | about 1,100 |

So a purse is about half a millisecond a town-month, nearly all of it the last row: the line reads the households' demand at every price it tries, and each reading asks every purse. Over 48 towns that is 0.29 s a year for each purse a town holds. The two of today are 0.58 s, half of what the month's line costs (1.14 s). Forty would be 11.7 s, beside a year that took 6.4 s on that machine in the 1890s.

The cure is in the shape of `one_good`. Most of it is the shop's row at the price tried (the cheapest good of each need, and the mix about it), which is the same for every purse. A purse adds a few numbers of its own: what it holds, its floors met, the worth of its next shilling. Reckon the row once at each price and a purse costs a few multiplications; or sum the purses into one curve for each good as the month opens, and the market never asks a purse again. **Both, on a bench** (`examples/purse_sum.rs`: planet 7's largest town in 1900, the 81 goods its households buy, fourteen prices tried of each; microseconds a reading of all the purses):

| purses | as now | the shop's row once | in sixteen classes by money a head |
|---|---|---|---|
| 2 | 0.90 | 0.45 | 0.45 |
| 16 | 7.1 | 0.52 | 0.51 |
| 50 | 22 | 0.62 | 0.51 |
| 300 | 134 | 1.43 | 0.53 |

- **The row once** gives what `one_good` gives, to the last digit (they differ by 4 parts in ten thousand million million at most, the order of a product). Each purse past the first costs about 3 nanoseconds. It would halve the reading for today's two purses as well.
- **In classes** the purses are put into sixteen by their money a head and each class is read as one purse. The cost does not grow with the pops. It is off by 0.02% of all that is bought, and by 0.7% at the worst single reading.

By the year, at 1900's 48 towns and 1,100 readings a town-month: today's two purses cost the line 0.57 s. Three hundred pops a town read exactly would cost it 0.9 s, and their own monthly choices and clearing 1.4 s more at today's cost of each. In sixteen classes, choosing and clearing by class too, it is about 0.4 s for any number of pops. **So the market's cost need not follow the pops,** and what a town's pops cost is their bookkeeping. This is a bench in one town. The month itself still reads two purses, written as two, and what classes do to the count of the hungry is not looked at.

The rest is small. A year's moves between a few hundred pops in sixty towns are sums over a table, and a few hundred pops of 160 counts and a dozen carried numbers each are tens of megabytes in a save at most.

## When a trait is a bucket

Three questions of any trait:

1. **Is something paid, owned or voted by it?** Then it is part of a key.
2. **Does it only bend a rate?** Then it is a number a pop carries, as an age carries its mean years of school today.
3. **Does it change by itself with time?** Then the pop carries a date and nobody is moved.

By these:

- **Age** is the third: a pop is kept by its years of birth and grows old as a body. Nobody leaves it by growing older, so what a generation saved stays with it. The models of saving and pensions hold a people so (from memory: Auerbach and Kotlikoff 1987).
- **Sex** is the first, for people: work, pay, school and rights went by it. The purse stays the household's. So it is two rows inside every pop, and no pop of its own.
- **What they can do** is the first for the kind of work a household is paid for, and the second for the years behind it.
- **The household** is what the pop is.
- **What they own** is the first for its kind (living on pay, or on property) and the second for how much.

## A pop

**The households of one kind and one ten years of birth in one town.**

- **Kind:** what the household's head lives on. Today's two; in time the six of incomes.md, with the hands told apart by how long their work took to learn and, where the years are in one kind of work, by trade.
- **Generation:** the ten years its heads were born in. The youngest fills for ten years as its people set up house, then the next opens. Inside, heads are counted by single years, since births, school and deaths read them and they cost a few numbers.
- **It carries:** its people by sex and single year of age; what each sex and age carries (years of school, and years at each kind of work they have done); its households; its purse and what it owns; its room.
- A town's people are its pops' sum, as they are its rows' sum today.

What moves between pops, each for a cause, each taking its people, what they carry and their part of the purse:

- a child is born into its parents' pop;
- it leaves home for the pop of its own generation when its pay covers a room and a living, and stays where rent is dear;
- a household changes kind as its pay and what it can do say;
- it moves town, to the same pop there;
- the old who cannot keep a home join a child's, where no pension reaches them;
- at death what is left goes to the children's generation.

**How many.** Eight generations of heads and five to seven kinds are 40 to 56 pops a town before trades are told apart. With them, about two more kinds for every trade a town holds: some 300 pops in a town of fifteen trades, most of them small. An empty one costs nothing.

## Sex

Stella's decision. What it is for, in the game's own terms:

- **The body.** Hauling goes by strength, and strength by sex, age and food. Tending, clerking and judging do not. So a machine that takes the hauling out of a trade changes who can be hired for it, and the mills' hiring of women and children comes from a cause (from memory: Goldin and Sokoloff 1982; Burnette 2008).
- **Years at work.** Children to mind break the years a woman has at a trade, and years are what the ladder below pays for (from memory: Mincer and Polachek 1974).
- **The law.** Who may be bound apprentice, who may own what she earns, who has a voice. Each is a row for the book of laws ([politics.md](politics.md)).
- **What goes.** `who_works.women_pay`, the women's shares of a year by their age, and the wall round the hours at home are history's figures of about 1800, held to 2050. With sex counted and hours chosen ([hours.md](hours.md)) they become outcomes, to be read against those same figures.

## What a person can do

**Today.** Every hour of work is of one of five classes: haul (lifting, carrying, hewing, ploughing), tend (minding a process, fitting, driving, reaping), clerk (records, reckoning, routine dealing), judge (design, selling, managing) and presence (work only a person may do). Within a class the tasks run from the easiest for a machine to the hardest. Eleven machines take them: six haul, two tend on the land and in the pits and none in a works, two clerk, and models judge. A power loom is not among them: it is a method of its own, and the hand loom's weaver and the mill's minder are both "tend". Nothing says how long a task takes a person to learn, and every hand is alike.

**Stella's sketch**, 21 December 2026, "off the top of my head":

> 1. physical - anyone can do it with minimal training, you can't improve at it
> 2. learned, simple - a year of training or schooling or applied leisure time
> 3. learned, average - 5 years of training or schooling or applied leisure time
> 4. learned, hard - 15 years of training or schooling or applied leisure time
> 5. adaptive - requires constant cognitive labor, can't be done by computers but can be done by llms
> 6. Presence
> 7. innate - something that some people just can do and some can't? like, for high level jobs

'And then a "job" can be some combination of the above tasks, so only a pop (or machine!) that has learned - hard and adaptive can do a certain job.' The learning, she said, breaks down by professions "into some hierarchy", so that some of it carries over. And: "learned - hard but not adaptive, that's the case where you can make software for it but well, it takes 15 years to encode all the domain knowledge into the software."

**My reading of it.** The seven answer two different questions, and a task has an answer to each.

- *What kind of doer does it need?* A body (her 1), a mind that meets each case fresh (5), a person there (6), or neither: work by a rule. That is the game's five classes, near enough: haul is the body, clerk is the rule in the head, judge is her adaptive, presence is presence, and tend is the hand, running from rule to adaptive along its tasks.
- *How long does it take to learn?* Next to nothing, a year, five, fifteen (1 to 4), and for the longest, not everybody (7).

So I would keep the five classes as the machine's question and add her ladder as the person's. A task is then a class and a number of years, and a job is a mix of tasks, as she says. Neither list does alone. The classes cannot tell the weaver from the minder. Her seven cannot tell the weaver from the bookkeeper, five years each, whose machines came a hundred and fifty years apart.

**Why the ladder is the right thing to add.** One number, the years, does three things, and none of them is picked by hand.

- **The premium.** Years of learning are years of low pay, and pay after must make them good at the rate. At the game's 10% that is about 1.6 times for five years and several times for fifteen, before the short life of 1750 is counted. A craftsman was paid about half as much again as his labourer for centuries: that figure, and its tie to the rate of interest, are from memory of van Zanden (2009). His abstract, read on 21 December 2026, gives no figure. It says the premium in western Europe had fallen sharply by the late Middle Ages and stayed far below most of the world's, and it names factor proportions, institutions and demand.
- **The wait.** No more fitters come than began five years ago. A shortage of a hard trade lasts as long as it takes to learn, and can overshoot (from memory: Freeman 1976, on engineers).
- **Her software rule.** A rule that takes a person fifteen years to learn takes long to write down too. A machine learns it once, in its making, where each person learns it again. So how far a machine reaches into rule work should grow with the years put into writing it. Today that reach is a fixed number in the data (office machines a quarter of clerking, office computing all of it).

**Adaptive is how a thing is learnt.** What can be taught from a book can be written into a program. What can only be learnt by doing cannot, and only a machine that itself learns from cases can take it, where the cases are on record: writing first, which is why models reach judging, and the work of hands last. So "taught, or learnt by doing" is the same line as her "software, or llms", seen from the person's side, and it gives the three ways of learning their places:

| Way | What it gives | What it needs |
|---|---|---|
| School and university | what is taught: general, good in any town and trade | a school, and years not earning |
| The trade itself | what is learnt by doing: good in that kind of work | a works of that kind in the town, and a place in it |
| Hours kept ([hours.md](hours.md)) | what is taught, slowly | to read, and hours to spare |

Stella's example, the same evening: "The book teaches you black scholes, but then you use quantlib and never write black scholes anyways." So the taught part of a job does not only go to a machine. It leaves the job. The years a job asks are the years of the tasks a person still does, and they fall as tools take the taught ones. With the years kept on tasks, that needs no rule of its own.

**Where experience comes from** is her third worry, and the class answers part of it. Clerking is the same in any office. Tending is not: a puddler's years are no use at a loom. So years at tending are kept by kind of work, and matter already sorts every process into sixty kinds by what is done, not by what is made ("firing", "roasting and smelting", "forming ware", "cloth", "tools and dies": `kinds.toml`). Kinds near each other share part of their years; how near is for matter to say, as [goods.md](goods.md)'s "who knows how" already asks of ideas (work on "the steps that use the same materials and heat"). A town then breeds a trade only where it has the works, and a new town must draw its skilled hands from an old one.

**Speed, and what must be kept up.** Stella's rule, in her words at the head of this page. As it stands after her third reply:

- **Every person has a speed:** how many years of a standard learner's progress they make in a year. It is drawn at birth, alike for every sex, town and kind of household. So where the deep work goes is all doors and purses, and the game says nothing of who is quick.
- **What is taught keeps.** A task of fifteen taught years takes a person of speed one fifteen years and a person of speed three five, and either gets there.
- **What is learnt by doing must be kept up.** A person holds of it only what they can renew in a window of their own years. The window is one length, for everybody and for all such work: five years in her sketch. Speed scales how fast a person learns and how much they can hold together. So the deepest task of that kind a person can hold is their speed times five: five years' depth at speed one, fifteen at speed three.

So it is both, as she says, from one trait: a spread in how soon, and for the deepest work learnt by doing a gate on who. And it is the line between taught and learnt by doing once more. What is taught can be kept outside the head, in the book and then in the tool. What is learnt by doing is kept only in the person, so it fades unless it is used.

Three readings of mine that her words leave room for:

- **One budget.** "Everyone can keep 5 years of learning at a time": I take the five years as all a person holds of what is learnt by doing, over every kind of work. A second trade then crowds the first, and trades near each other, which share part of their years, are cheaper to hold together.
- **Fading.** What is not used goes at a fifth of what is held a year, so the window is also how fast a skill is lost. At a person's limit a year away then takes a year to win back, at any speed.
- **Everybody holds five.** Speed runs from one upward, and one number says how the quick thin out: the share of people at speed x or more is x to the power minus a.

| a | the middle person's speed | can hold ten years by doing | can hold fifteen |
|---|---|---|---|
| 2 | 1.41 | 25% | 11% |
| 3 | 1.26 | 12.5% | 3.7% |
| 4 | 1.19 | 6.2% | 1.2% |

What follows from the rule, with no further one:

- **What pins pay.** Work by rule is open to anyone with the years, so its pay settles where the years and the rate say: at 10%, five years repay a learner of speed one at 1.61 times the unlearnt and the middle learner of a = 3 at 1.46. The deepest work learnt by doing is closed to most. Nothing pins its pay from below but how few can do it, and from above only the machine that could: the paper's ceiling. When models come, that is the pay they take.
- **Time away.** A year out of the work loses a fifth of it. With pay by the years at 10% that is 2% of pay for work of a year's learning, 9% for a five-year trade and 25% for fifteen. It is the cost of years spent minding children, and of a long spell without work, from the same number.
- **Waste.** A fast learner in a household that cannot spare the years, or a girl a trade is shut to, is lost to the deepest work. What opening a school or a trade gains is then a thing the game can count. Hsieh, Hurst, Jones and Klenow (2019) put between a fifth and two fifths of the growth in output a person in the United States from 1960 to 2010 down to it (their working paper's abstract, as a search returned it on 21 December 2026).

What I would hold it to:

- **How tight the gate is** has a ruler. In the census of 2021, 20.2% of those at work in England and Wales were in professional occupations, the largest of the nine groups, and 13.2% in associate professional and technical ones (ONS, "Industry and occupation, England and Wales: Census 2021", read 21 December 2026). In 1911 professional work was a few per cent (from memory of Routh's tables, which are in a book and were not opened). Most of what kept people out was a shut door and no slow head. So a must leave room for today's share of the deepest work, which is some part of that fifth, and the gate should bind late in a game if at all.
- **The window against what is measured.** In the first writing of this section I set five years against studies of time out of work and called it too short. That was wrong: I had set a window against a loss of pay. By the rule the loss goes by depth, 2% a year for work of a year's learning, and the married women of the study I had in mind (Mincer and Ofek 1982) were, I think, mostly in such work. Its figures could not be opened: the paper's copy refused the request on 21 December 2026. What a search returned of it agrees in shape: pay is lower on coming back, lower the longer away, and recovers fast. The size is still to be read against it.
- **It is no bucket.** Speed acts when a generation chooses its work: the share above each depth is read off the spread, and after that a pop carries the bounds of who went where.

**Physical is the body.** Not quite "anyone": it goes by age, sex and food, and that is where those slices earn their keep.

**How many.** Haul at next to nothing; tend at next to nothing, one and five years; clerk at one and five; judge at five and fifteen; presence at whatever stands beside it. Nine or ten kinds of hour, where today there is one.

**A test before any of it is fixed:** sort twenty jobs of 1750 to 2050 by the two questions and see what falls together. My first pass, from memory, to be done again with sources:

| Job | Class, mostly | Years | Learnt | What took it |
|---|---|---|---|---|
| Farm labourer | haul | weeks | doing | the tractor |
| Hewer | haul | 1 to 2 | doing | the cutter |
| Hand spinner | tend | under 1 | doing, at home | the mule, a method |
| Hand-loom weaver | tend | 5 | doing | the power loom, a method |
| Power-loom minder | tend | under 1 | doing | the automatic loom |
| Puddler | haul, tend, judge | 5 | doing | Bessemer, a method |
| Fitter | tend | 5 to 7 | doing | nothing in the game |
| Engine driver | tend | 5 | doing | nothing in the game |
| Copy clerk | clerk | 1 | taught | office machines |
| Bookkeeper | clerk | 5 | taught, then doing | office computing |
| Shop assistant | presence, clerk | 1 | doing | nothing |
| Nurse | presence | 1 to 3 | both | nothing |
| Teacher | presence, judge | 5 | taught | nothing |
| Physician | judge, presence | 15 | both | models, the judging |
| Engineer | judge | 15 | both | models |
| Merchant, manager | judge | 5 to 15 | doing | models |

What it shows: most of the old trades were taken by a new method, not by a machine for a task, so the years belong on each method's hours; and the losers were those whose years were in one kind of work.

**Where the numbers would come from.** The American *Dictionary of Occupational Titles* rates every occupation by the time it takes to learn (specific vocational preparation), in nine steps: a short demonstration only; up to a month; one to three months; three to six; six months to a year; one to two years; two to four; four to ten; over ten years. It counts vocational schooling, apprenticeship, training in the plant and on the job, and experience in other jobs that lead to this one, and it keeps general schooling on a scale of its own (the fourth edition's Appendix C on the Department of Labor's site, read 21 December 2026). Stella's ladder sits on it: next to nothing is steps 1 to 3, a year steps 4 to 6, five years steps 7 and 8, fifteen step 9. From memory, to be opened: HISCLASS sorts historical occupations into unskilled, lower, medium and higher skilled from the same (van Leeuwen and Maas 2011), and Autor, Levy and Murnane (2003) score work by rule against work that meets each case fresh.

**A job as a mix** needs one more thing, later. A small shop's one man does every task and must have learnt the hardest; a large works gives each task to whoever is cheapest for it (Babbage 1832). So the data should hold tasks, and a works makes its jobs by its size.

## Pieces

1. **The sum of the purses.** Its bench is `examples/purse_sum.rs`, and it holds (above). Left to do: the same inside the month (`line::Households` and the town's clearing), and what reading in classes does to the count of the hungry.
2. **The kinds of work, on paper.** The sources opened, twenty jobs sorted, and the classes and years fixed with Stella.
3. **The ladder on a bench.** One town, hours by class and years, people choosing what to learn at the rate, each at their speed and within what they can hold. Does the premium settle near what the years and the rate say? Who loses when a method takes a five-year trade?
4. **In the game:** the town's row split by kind and sex, a purse to each kind, a wage to each kind of hour. `pay.rs` goes. This finishes incomes.md's piece 1.
5. **Households:** who heads one, who shares one, who stays home, from the ages and the sexes. Hours chosen by household.
6. **Generations,** when saving lands ([rate.md](rate.md), R2).
7. **Trades in the key:** years by kind of work; skilled hands who move town; a works' size and its jobs.

## Now

- **Build nothing in the game yet.** Supply's piece 4 is settling how an hour is priced, and hours' bench how it is chosen. Pieces 1 to 3 touch no rule and can start when a builder is free.
- **Two doors to keep open** in what is in flight: a group as one of a list a town holds, not the two written into `wants.rs` and `line.rs`; and "one market for an hour's work" as one for each kind of hour, of which there is one today.

## Rulers

From memory unless it says read; each to be opened before its number is written down.

- A craftsman's pay over his labourer's, about one and a half for centuries (van Zanden 2009, whose abstract gives no figure); the schooled over the plain, 1750 to 1900 (Williamson 1985, disputed by Feinstein 1988).
- The share of those at work in professional occupations: 20.2% in England and Wales in 2021 (ONS, read); a few per cent in 1911 (Routh).
- What a year out of work costs in pay, by how long the work took to learn (Mincer and Ofek 1982, not opened).
- A woman's pay over a man's, and the share of women in paid work, 1750 to 2000 (Humphries and Weisdorf 2016; Goldin 1990).
- Children at work by age, 1750 to 1900 (Horrell and Humphries; the census of 1851).
- People to a household, about 4.75 in England from the sixteenth century to the early twentieth (Laslett 1972); the age of leaving home, and the share living as servants in another's house (Kussmaul 1981).
- The middle of the pay table thinning as work by rule goes to machines (Goos and Manning 2007).
- The richest tenth's share of what is owned (Lindert 1986; Alvaredo, Atkinson and Morelli 2018).

## What it touches

- **Incomes** ([incomes.md](incomes.md)): its groups are the kinds here.
- **Hours** ([hours.md](hours.md)): chosen by household; rest and learning are both hours kept; who stays home is its choice.
- **Politics** ([politics.md](politics.md)): a pop is who has a stand and a voice. A closed shop is a wedge on one kind of hour. The book gains rows on who may learn a trade and who owns her pay.
- **The wage card:** it draws a mark for each class already. With a wage to each kind of hour, each mark has a wage of its own to hold.
- **Supply, piece 4:** "one market for an hour's work" becomes one for each kind of hour, and the hours at home are a household's own choice.
- **Who knows how** ([goods.md](goods.md)): the hand-years that make an idea likely and the years that make a hand skilled are the same years. One count of them, by town and kind of work, could serve both.
- **The wheel** ([wheel.md](wheel.md)): a pop decides on a date of its own.
- **Who moves** ([who-moves.md](who-moves.md)): moving town is a household's choice with a cause, where today a cap holds it.

## Open, for Stella

- The five years as one budget for everything a person has learnt by doing, so that a second trade crowds the first: is that what "at a time" means?
- Whether a player sees pops, as a list to click, or only rows on the People screen.

## Doubts

- The cost above is of the month as it is written, by a probe that was not kept. The cure is on a bench in one town and not in the month.
- Some 300 pops a town is a count from fifteen trades, which is a guess: nobody has counted the kinds of work a town holds.
- Ten-year generations blur a decade's schooling into one mean. "The children's generation" knows no family, so an inheritance is spread over everybody a generation younger of the same kind and town.
- The richest and the poorest of a pop share one purse.
- Nine or ten wages a town, each found every month, is new. If they chase each other the bench will show it first.
- The years to learn are measured for occupations of about 1970 in one country. What a hand-loom weaver's years were is a historian's reading.
- Three sources were opened on 21 December 2026: the Dictionary's appendix, the census of 2021 and van Zanden's abstract, which does not carry the figure this page leans on. Mincer and Ofek's paper refused the request, and Routh's tables are in a book. The rest is from memory.
- The number a is not set. Three is where the table's middle row stands and nothing more.
