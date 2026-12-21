# Politics: the book of laws, and who wants what

Written on 21 December 2026 by Claude. Stella, that day: "Starting to think about the game part of it, like the politics part, if you want to. That's like really fun." The page is Claude's, except where her words are quoted. Pieces 1 to 4 are built, and 5 and 6 in a first cut beside the book (the table of pieces says where).

## Today

- **There is a state, and it has a book.** A treasury takes one tax, a rate on pay, set each year so that it balances. It pays for schools, pensions, the university and trunk roads ([rules/state.md](../rules/state.md)). Its acts are met when a condition holds: schools when the towns hold three tenths of the people, a first pension when one person in eighteen is over 64. No act is met before 1900, because the calendar says so (`book::FROM`).
- **The rent has two possible masters.** The land's rent goes to each town's landlords, or to a common fund that pays it out by head (`rent_regime`, [rules/commons.md](../rules/commons.md)). It is a row on the Rules tab.
- **Nothing holds anybody up.** There is no relief of any kind. A full dearth kills three people in a hundred and sends two abroad ([rules/people.md](../rules/people.md)).
- **Who works is history's of about 1800, for ever.** No law and no choice takes a child out of a mill or shortens a day ([hours.md](hours.md)).
- **Two groups a town:** the hands and the owners, the owners one person in a hundred by rule. One wage a town.
- **Roads are nobody's** until 1901, and trunk roads begin in 1909. Both are dates.
- **A law has no cause.** An act is in force because a threshold picked by hand was passed, or because the player pressed a chip. Nobody wanted it, and nobody fought it.

## Why politics is the game's second half

The game asks "why is that there?" of a mill, a road or a price, and every answer ends in one of five things: the ground, what can be made of it, what people want, what they know, what is built ([the road](../ROADMAP.md)).

Between a wage and a living stand arrangements that are none of the five. Who holds the land. Who is fed when they cannot buy. Who may be set to work, and for how long. Who may combine. What is taxed, and who is paid from it. Those are laws. [given.md](given.md) says that every arrangement between people comes out. Laws are the arrangements it has not yet let out.

Stella's paper with Johan Båge, *Pinning the Wage to Scarcity and Technology*, puts the wage between two things. Above it is what the machine that could do the work costs. Below it is what a person can live on without the work. In Claude's reading of it: what people know moves the first, and nearly everything that moves the second is a law. Access to common land, relief, a pension and rent paid out by head each set what a person can refuse. Who receives the rent and the return on machines is a matter of claims, and laws assign claims. So the paper's instruments are statutes, and a game about that wage has to let the statutes move.

Then the same question can be asked of a law: why is that there? And the answer should be of the same kind as for a mill: because of what somebody lives on.

## The idea

### 1. The book

One list of the questions a region has settled, each with a few plain answers. **Every answer is a cause that the simulation's own rules read.** None is a bonus laid on top, and a question enters the book only when each of its answers is a rule that is built.

| Question | Answers | What reads it |
|---|---|---|
| Who receives the land's rent | the landlords; a part to everybody by head; all of it by head | `rent_regime`, built. The part is new |
| What the state taxes | pay; rent; what is spent; what works return | pay and rent are built (`state.tax`). `purse.rs` names the others as not built |
| Who is fed when they cannot buy | nobody; the parish, in a dearth; the workhouse; everybody, by head | nobody and the parish are built (`state.relief`). The dearth's toll reads what was eaten |
| Common land | open; enclosed | not built. Work on land without rent is what a hand can do other than hire out ([hours.md](hours.md), piece 3) |
| Children's work | any age; none under ten; none under fourteen | `who_works`, as a fixed rate today |
| School | bought; the parish's, to ten; free, to twelve, fourteen, sixteen | the book's school years, built |
| The working day | as agreed; ten hours; eight hours | [hours.md](hours.md), piece 2 |
| The old | their families; a pension at 70; at 65 | the book's pension, built |
| Combining | forbidden; allowed; the closed shop | pay by class is reckoned and not paid ([rules/pay.md](../rules/pay.md)). A closed shop is a wedge on one trade's wage |
| Who has a voice | landowners; ratepayers; householders; every adult | "Voice", below |
| Work kept for people | none; named tasks | [rules/tasks.md](../rules/tasks.md): a task no machine may take |
| Roads | nobody's; turnpike trusts; the county's | made roads kept from 1901 and trunk roads from 1909, both dates today |

The paper says what to expect of some of these, and the game can show it without being told to. A closed shop raises one trade's wage, and so makes that trade the first a machine is worth building for. Work kept for people by a count holds where a wage premium does not. Rent paid out by head lets a household refuse more: where few tasks are open to machines, the wage rises; where most are, hours fall instead. Those are not rules to write. They should come out of the rules that are there.

### 2. Who wants what

The groups are those of [incomes.md](incomes.md), by what they live on. Today that is the hands and the owners. Later: hands on the land, hands in works, clerks and masters, keepers of shops and works, owners of land and shares, the old.

**A group's stand on an answer is reckoned, never written down.** For each answer not in force, the game reads last year's books as if it had been: who would have paid, and who would have been paid, in shillings a head. A group is for what would have left it better off. So the landlords are against rent by head because the books say what it would have cost them, to the shilling, and a player can read that on the screen.

This is a small view, and that is meant. Stella, 19 December 2026, of who sets a price: agents with "a very small view", and none that tries "to simulate the whole economy". People judge a law by who pays and who gets. They do not work out what it does to the wage ten years on. So a trade can win its closed shop and lose its work to a machine, and the game need not arrange it.

The player may see further than the groups do. With What if ([the road](../ROADMAP.md), 3) both histories play on side by side.

### 3. Voice

A law changes when those for the change outweigh those against. A group's weight is its people times its voice, and who has a voice is itself a question in the book.

Those without a voice still weigh. A town that is hungry or held down strikes, riots and leaves, and that costs those who have a voice: works stand still, rents go unpaid, hands sail. They give way when giving way is cheaper (Acemoglu and Robinson 2000, from memory, on why the vote was widened).

So no law needs a date. A first school act comes where towns are large and a child's wage no longer pays a family what school would. A region of scattered farms keeps none.

### 4. The player

- **In the sandbox, for 1.0:** the player sets any answer in any year, as a chip does now, and reads who is for it, who is against, and why.
- **In the game, after 1.0:** the player is not the state. The player has a seat among the groups. Stella, 26 November 2026: "I'm leaning something more political than the current family game, or just take the families and make politics much more central. Really undecided on that though, that comes much later." Claude's lean is a house with a cause: a family whose fortune is real works and land in the simulation, whose voice is what the book gives its kind, and who wants the book to read a certain way. Its interest and its cause can pull apart, and that is the play. What it does in a session: bring a bill, speak for or against one, and trade its weight on another group's bill for theirs on its own. The promises it owes are kept in a ledger the player can read. No dealt cards.
- The player's edge is sight. The groups read last year's books. The player can ask why, and what if.

## What goes

- `book::FROM`, 1900, and the book's thresholds picked by hand (three tenths in towns, one in eighteen over 64, twelve baskets a head).
- Made roads kept from 1901 and trunk roads from 1909, once roads are a question.
- The owners as one person in a hundred, with [incomes.md](incomes.md).

## Pieces

Each ends in something to look at. Pieces 1 to 4 can be built beside the market's rework: they stay out of the month's prices.

| | Piece | Done when |
|---|---|---|
| 1 | **The book on the screen.** The rows of the Rules tab that are laws (who receives the rent, school, the pension, the university) become a Laws tab: each a question, its answers, the year it last changed, and whether the book's own condition or the player changed it. Rent by head gets its part: none, a quarter, a half, all. | A picture of the tab in 1750 and in 1950. The chips work as before. A saved game opens the same |
| 2 | **Who pays and who gets.** For every answer not in force, last year's books read as if it were: shillings a head to each group, as rows in the answer's tooltip, with for or against beside each group. | The rows of each answer add up to nothing. The landlords' row for rent by head equals the year's rent |
| 3 | **Relief.** *Built 21 December 2026: `state.relief`, [rules/relief.md](../rules/relief.md).* The first new cause: a parish that feeds those under the floor in a dearth, from a rate on rent. The dearth's toll reads what was fed. | One dearth year played with and without: the toll, the rate, and what the landlords paid, side by side |
| 4 | **What the state taxes.** *Built 21 December 2026: `state.tax` and coverage, [rules/state.md](../rules/state.md), "The rate on rent", and [rules/gauges.md](../rules/gauges.md), "Coverage".* A rate on rent beside the rate on pay. With rent by head it is the paper's tax on rent and payment to all. The gauge beside it is coverage: the region's rent over a bare living for everybody. | Coverage is drawn from 1750 to 2050 on two planets, beside the paper's own measure for the United States (0.30 in 2025, about 0.05 in the 1950s) |
| 5 | **Laws by cause.** *A first cut built 21 December 2026, beside the book: `state.voice`, [rules/voice.md](../rules/voice.md). The book and its thresholds stay as the other setting until it is decided which is the default.* Each year every group weighs the answers next to the one in force by piece 2's rows and its voice. A change that keeps its majority is made, and the News says who carried it and against whom. The book's thresholds and its 1900 go in the same commit. | No threshold of `book` is left. On eight planets the years of the first school act and the first pension are written down beside England's 1870 and 1908, whatever they are |
| 6 | **Voice.** *A first cut built 21 December 2026: `state.vote`, [rules/voice.md](../rules/voice.md), with leaving and a dearth's deaths as the voiceless's weight; strikes and riots wait on the month's market.* Who has a voice becomes a question. Strikes, riots and leaving are what those without one weigh with. | A reform comes on some planets and not on others, and the News says why |
| 7 | **The questions that wait on a cause:** children's work, the working day, common land, combining, work kept for people, roads. Each when its rule is built ([hours.md](hours.md), 2 and 3; pay by class paid). | For each, one pair of histories that differ only in that answer |
| 8 | **A seat for the player.** After 1.0, with Stella. | |

## Numbers it needs

Each needs its source opened before it is written down.

- How long a change must keep its majority before it is made. Britain's own spans, from first bill to act: ten hours, about 1830 to 1847; the first reform, 1830 to 1832; the pension, 1899 to 1908 (from memory).
- What a strike, a riot and a sailing cost those with a voice. The works' own books give the first. The others want a source.
- What a parish paid in relief: about 2% of England's income around 1800 to 1830 (from memory).

## Rulers

To read beside a run, never to steer by.

- The years of England's acts: children out of the mills, 1833; ten hours, 1847; school, 1870, 1880 and 1891; the pension, 1908; the vote, 1832, 1867, 1884, 1918 and 1928; combining forbidden in 1799 and allowed in 1824.
- Rent's share of income, and coverage, by decade.
- The paper's two ends: the same rent by head played in 1800 and in 2040, and what each does to the wage and to hours.

## What it touches

- **[given.md](given.md):** laws join "what comes out".
- **[hours.md](hours.md):** hours chosen is what makes rent by head, relief and common land move a wage. Until it is built those answers move incomes only, and the tab should say so.
- **[incomes.md](incomes.md):** the groups are its groups. Piece 2 wants its yearly table.
- **The state** ([rules/state.md](../rules/state.md)): the book is its book, widened.
- **The window:** a Laws tab, and "who carried it" in the News.
- **RULES.md:** the book's dates and thresholds leave with piece 5.

## Open, for Stella

- **Who the player is** in the game after 1.0: the state, a house, or a cause. Claude leans to a house with a cause.
- **Whether laws by cause are on in the default sandbox,** or the book stays the player's alone to set. Claude leans to on, with a setting that turns it off: a region whose laws come by themselves is more to watch, and "why is that there?" then has an answer for a law.
- **The word.** "Laws" on the rail, "the book" in the pages. Hers to strike.
