# The rate: what waiting costs, and the bank that keeps the book

Written on 18 December 2026 by Claude, with [hours.md](hours.md), as the two answers to Stella's question of that day (quoted there). She said yes to both designs. This page takes over W4 of [works.md](works.md), "Savings and interest", and makes it a piece of its own, built earlier. Nothing here is built.

**22 December 2026:** the bank (R3, below) is a core system again and comes before 0.11 ([the road](../ROADMAP.md#now-the-core-systems-011)). Stella: "I'm very confident I want banks." The rate stays given.

**19 December 2026:** the rate is given, 10% a year in goods ([given.md](given.md)). R1 to R5 and the bank are for after 1.0, and this page stands as their design. R1 was built that day on the branch `rate-season` and parked: the rate stood at its floor in every town.

## Today

Waiting is priced in several places, each with a number picked by hand:

- A new works, and a machine that takes a task, must earn 12% (`hurdle`). The 12% is tripled once a town has "too many" works of a method.
- Savers offer 8% of households' cash and 25% of landlords' for new works, whatever a works would earn. A railway is subscribed with 35% and 8%.
- A year's building is held to 15% of a month's trade.
- Households spend 0.9 of last month's income and 0.035 of their cash. Works keep four months of costs and pay out 40% of the rest; merchants two months and 15%.
- A loan costs nothing (`money.rs`). New money is issued at 1.75% a year.
- The prices branch needs interest to decide whether a sack is kept, and takes the 1.75% for it, having no other rate.
- Land has a rent and no price. Every plant wears at 4% a year. The treasury may not borrow.

What that does, as far as it was looked at:

- However much a works would earn, a year's building in its trade is held to 15% of a month's trade, and savers offer the same share of their cash. What a works would earn does not call more saving forth.
- On planet 7, on this day's `main`, all the works together are worth about one year of the region's income from 1750 to 2050, on both starts (the gauge "Works in years of income": never above three, and under a half for decades). Claude's reading, not traced: with so little plant there is little for owners to earn, and work's share of income stays near 0.79 on the settled start from 1950. Corrected later that day: the machines that would take clerking and judging are never made in that run ([opening.md](opening.md)), so work's share holding there says nothing yet about them.
- A works that fails takes its debt with it, and a purse goes below nothing.
- Two games of one region that differ by a nudge that means nothing end 1900 a third apart, and planet 3's colony has a real wage of 0.35 one way and 1.38 the other ([works.md](works.md), "Measured"). Claude's reading: nothing pulls plant toward hands, so an accident early in a history is never made good.

## The idea

**Waiting has one price.** The rate is what is paid for the use of a shilling for a year. It is found where what people will lend meets what others will borrow.

**Who lends, and why.** The rule of [incomes.md](incomes.md) reaches over time: a household spends its next shilling where and when it does most good. It keeps one for next year when it will do more good there:
- for old age, since people are kept by single years of age and the old earn less;
- for a bad harvest;
- because this year's needs are met, which is how the well-off come to save most.

A kept shilling is weighed by the rate, and by the chance of living to spend it, which the game's own life table gives. No number for impatience is picked by hand.

**Who borrows, and why.**
- A works builds plant while what the plant will earn is more than the rate and its risk.
- A merchant holds a stock while the price expected, less what spoils and the room it takes, is more than the rate. [market.md](market.md) already asks this.
- Builders of houses, and the promoters of a railway, canal or port, the same.
- The treasury, when politics comes.

**Risk.** What a kind of borrower pays over the rate is what lenders lost on that kind of loan in the years before, read from the book. A new kind of works has no record: it is lent to only against a pledge, and its founder's own money takes the first loss.

## The bank

Stella, 18 December 2026: "Although I have a feeling we might need banks, I'm not sure".

Claude had first set banks down for after 1.0, with politics. On thinking it through, the rate needs somewhere to live, and a bank is that place. Four reasons:

1. **Savings must travel.** Today a works borrows only of its own town's landlords and households. A mill town cannot be built with a farm district's savings, as England's were through the country banks and the bill market (from memory).
2. **A loss must land on somebody.** When a borrower fails, the bank takes the pledged plant or stock and sells it. What is still short comes out of the bank's own capital, and past that out of its depositors'.
3. **Idle money goes to work.** Today 1.75% of new money is issued each year, a rate kept because the game was tuned on it (`money.rs`). When money that lies idle in one town is lent in another, what replaces that issue can be settled (Open, below).
4. **Its margin is a trade.** The gap between what a bank pays and what it charges pays its clerks, who are hands of the clerking and judging classes, and its losses. What is left is its owners'.

So a bank here is **a book for each town**: accounts that hold what today's purses hold, loans against pledges, the rate it pays and the rate it charges. A town's bank lends at home first and lends what it has over to other towns' banks.

What stays out until politics, after 1.0: a central bank and its rate, a panic as a rule of its own, insured deposits, the state's debt. A bank that has lost more than it owns fails by the book, and its depositors bear the rest. That much of a crash follows from the accounts, and no more is modelled.

## Ground has a price

A piece of ground is worth its rent over the rate. That gives a measure for the map, a pledge to borrow on, and the wealth of those who own land ([incomes.md](incomes.md)).

## What goes

The 12% and its tripling; the 8%, the 25%, the 35% and the 8% again; the year's room and its shares; the buffers and the shares paid out; 0.9 and 0.035, and the landlords' 0.75 and 0.04; loans at no interest; the 1.75%, once its successor is settled. The 4% of wear goes with W3, where each plant has its own life.

## Pieces

Each ends in something to look at, and deletes what it makes pointless in the same commit.

| | Piece | Done when |
|---|---|---|
| R1 | **One rate on the loans there are.** Lenders and borrowers as today, town by town. Lenders offer the money they will not spend in the month; borrowers want less as the rate rises; the rate is where the two meet, and interest is paid. Entry, the machines and the prices rule read the rate and a risk. | The 12%, its tripling, the year's room and the borrowed 1.75% are deleted; no loan is free |
| R2 | **Saving with a reason.** Households keep or spend by the one rule, over time. Built with incomes.md, piece 4, on the same bench. | 0.9, 0.035, 0.75, 0.04, the 8% and the 25% are deleted |
| R3 | **The bank.** A book for each town; purses become accounts; lending between towns; a loss lands. | A mill town is built with a farm district's savings and the book shows it; no purse is below nothing |
| R4 | **The issue's successor.** The 1.75% is deleted, by whichever way is chosen under Open. | The money check holds every month with no issue |
| R5 | **Ground has a price.** | The map shows it; a farm can be pledged |

R1 can start now, beside prices that ration, which reads it. R2 goes with incomes. R3 to R5 are one line of work for one builder after another. W3, plant at its real size, is paid for as it rises and pays interest while it rises, so it comes after R1.

Added later on 18 December, with [reckoning.md](reckoning.md): wealth is held as plant, ground or coin, so the rate, saving and the price of ground are one sum. Claude's view is that R5 is built with R1 and R2, on one bench, and not after the bank.

A warning about R1 by itself. Until R2 gives lenders a reason, they offer whatever money lies idle, and where much does the rate will stand near nothing. R2 gives the rate its level. If R1 alone plays worse than the 12% did, build the two as one piece and say so.

## Open, for Stella

**What a shilling is worth.** Today the 1.75% decides it: on planet 7's settled start prices rise 155-fold between 1750 and 2050. Without the issue something else holds prices in place. Three ways:
1. The coin of 1750 is all the money there is, and banks lend only what is left with them. Prices then fall slowly as trade grows, as they did for much of the nineteenth century. This is today's money with the issue taken out.
2. The shilling is a weight of silver. New coin comes from silver dug in the region when digging it pays, and the planet may give none. It gives money a cause in the ground, and uses the ores the planet now gives.
3. The shilling is an hour of common work, by decree. Prices are then hours, and nothing that happens to money is in the game.

Claude leans to the first for a first build, since it changes least, and would argue the second afterwards. Banks that make money by lending, on a reserve of coin, belong with either and can wait for politics.

**One rate, or a rate a town.** R1 finds one in each town because lending is in each town today. With banks the towns' rates draw together, held apart by what it costs to know a borrower far away. Whether that cost is the post's time or a number is to be settled with "news travels at the speed of the road" ([market.md](market.md)).

## Rulers

To read beside a run, never to steer by. Each source is to be opened before its number is written down.

- The rate on safe loans, 1750 to 1950 (Homer and Sylla; from memory).
- The share of income put into new plant and buildings (Feinstein for Britain; from memory).
- All plant and buildings in years of income, beside the gauge above.
- How far apart two towns' rates stood before and after a bank joined them.

## What it touches

- **Works:** W4 is this page. W3 reads the rate. An owner's share ([rules/owners.md](../rules/owners.md)) is what is left after interest.
- **Prices that ration** reads the rate where it reads the money's growth today.
- **Incomes:** saving is its piece 4; those who live on property hold the banks' shares and the ground.
- **Hours:** old age is saved for; school is waiting.
- **Tasks:** a machine costs the rate, its risk and its wear, in place of 12%.
- **Ways:** a railway borrows of the bank against its tolls.
- **The window:** the rate on the timeline's graph; the price of ground and where a town's money was lent as measures for the map.
