# People, farms and towns, old and new

For Stella. I read both programs and ran neither. Figures of the old game come from its own pages, written from played histories. I checked the main rules and numbers in its code. What I say the new game will do is reasoning from its code, and I say so where I worked a sum by hand.

## In short

- **The new design is better here, by a long way.** Groups with a trade and a purse, land that goes piece by piece to its best use, houses that are let, towns that end. The old game had none of these on its main line.
- **It walks into four holes the old one already fell into.** Each is a small mend. I would do them before anybody judges a run.
- **Its numbers about people are nearly all from memory.** The old game had many of the same numbers with a source that somebody opened. Lift those.
- **Two benches are the best thing to carry over.** They were small models of one town, built last week by two builders who did not see each other's work. Both say design page 9 is right: people must count who is already learning a trade.

## Four old holes, and the mend for each

**1. A new town begins knowing nothing.** Its page on the board (what everybody can see) is blank. Until hands have been hired there, its people, works and merchants reckon with the wage of 1750, whatever the year ([people/working](../crates/people/src/working.rs), [works/sums](../crates/works/src/sums.rs), [trade/common](../crates/trade/src/common.rs)). Its farms ask the nearest town and its builders the usual one, so one question has several answers. Families who come along bring coin but no memory of their income, and live for some months as if they had none ([people/passing](../crates/people/src/passing.rs), `join`).
*Seen before:* a new town's wage was nothing, ground was priced at a thousand million, and works were founded there with unpaid hands. "That accident once started the island's industry" (old `rules/towns.md`).
*Mend:* copy prices, wages and each family's income from the town the land came from. The old `rules/towns-founded.md` lists what must go along.

**2. A cheap loaf is read as riches.** How well a group lives is its spending over the cheapest bare living ([people/purse](../crates/people/src/purse.rs), `reckon`), and three quarters of that is food. If bread halves, people seem to live half as well again. Births and settlers by sea both follow that number.
*Seen before:* the price of grain alone decided whether a planet had a rich country's births or a poor one's. Planet 7 fell from 4.41 million people in 2000 to 3.02 million in 2050. There the cheap loaf lowered births, through schooling. Here it would raise them.
*Mend:* to ask "do we live better than as children", use the cost of living that is linked week by week. The new code already reckons it for the wage graph. Keep the bare living for hunger.

**3. The first people had a poor childhood.** Everybody alive in 1750 is given a childhood of 1.5 bare livings ([people/group](../crates/people/src/group.rs)). If they really live on three, births start about 40% too high and sink as their children grow up.
*Seen before:* births fell from 40 to 31 a thousand between 1750 and 1800, where England's rose. The likely cause was a first generation brought up on other terms than the next.
*Mend:* set the childhood from each group's first real reckoning.

**4. Whose people are a town's?** The treaties say a town's count is the people in the town itself. `towns` posts everybody who sells there, farms and all. So the council plans water, drains and parks for the ploughmen too ([state/council](../crates/state/src/council.rs), `inside`).
*Seen before:* the "town of 123,000" that was 88% countryside.
*Mend:* two numbers on the board, in the town and on its land. Do not only correct the one: other parts add it up to get the region's people.

## Two more to look at

**Rest is worth the same for the first hour and the last.** A group asks one price for all its free hours, and that price rises with its savings. As I read it, a well-off group with more than some five months' income put by asks more than the going wage for every hour at once, so it stops working altogether. The old branch `hours` has a better rule, built and played: the more somebody rests, the less one more hour is worth. On planet 7 a year's work fell gently, from 2,169 hours in 1750 to 1,520 in 2049.

**Nobody will plant a slow wood.** At ten in the hundred, by my sum, a standing cubic metre of spruce must be worth 390 hours of work before planting it pays, and of oak 70,000. At five it is 10 and 170, at three 2 and 14. Only poplar, blue gum and their like pay now. In the old game, before it had forestry, the woods ran short from about 1950, and timber went from a fifth of a month's wage to six. *My proposal:* let those who think in generations plant, such as councils, the state and old estates, at a rate of their own.

## Numbers to lift

Old places are under `crates/isostate-core/src/` unless named.

| What | Old, and where | New |
|---|---|---|
| A man's working year, 1760 | 2,576 hours (Voth 2001, read): `hours.rs:54`, branch `hours` | 3,150 in `people`, 3,130 in `state`, 3,000 in `trade`, 2,800 in `fields`, 2,500 in `towns`. One fact, five answers |
| Housework, about 1750 | 1,086 hours a woman a year (Sheng 2023, read): `who_works.rs:112` | fifty hours a week for a home, from memory |
| A wife's work for pay | a sixth of a year while children are small, a third later (Horrell and others 2020, read): `who_works.rs:105` | comes out, which is better. By my sum a tenth or less, so probably too little |
| Children of 10 to 14 at work | 42% of boys, 24% of girls (census of 1851, read): `who_works.rs` | a curve by age, from memory |
| Death by age, and what medicine did | life tables, with lives of 32, 49, 60, 68.5 and 81 years: `ages.rs:150`, `rules/people.md` | from memory, but 1750 comes to about 37 years by my sum, which is truer than the old 32. Keep it, and check later centuries by the tables |
| People on settled land, 1751 | 45.4 a km² (Wrigley; the statistics office): `landfall.rs:85` | comes out of the soil, which is better. Check it by this |
| How often a ready idea comes | 0.18 a year, held against a study of 31 technologies: `params.rs:742` | 0.2, a guess. The same rule, reached twice |
| Pay, trades, schooling, wealth | twelve yardsticks with ranges, and what each source really says: `docs/designs/pops-sources.md` | the trades file says nobody has looked its times up. **Start here** |

That last page also corrects things we believed. Weaving by hand took one to two years to learn, not five. A craftsman earned one and a half times his labourer in every decade from 1750 to 1910, and 1.2 to 1.35 times from 1920 to 1950.

## What the benches found

- **If people choose a trade by today's pay, wages never settle.** If they count who will be there when they are done, thirteen wages stand still. The new game counts in a simple way, one look ahead for each trade. The second bench did about the same and it held. The first needed several distances for the longest trades. Start with what is there.
- **A learner's keep and the years served make the craftsman's wage.** At ten in the hundred, five years on a quarter of a labourer's pay gives 1.52 times the labourer. Four years give 1.36, seven give 2.00. The new game adds a wall round closed trades, so its craftsmen may come out too dear.
- **Sex, and hours tied to the house, explain most:** women's low pay, and how far the weavers fell. The new game has both.
- **Leave out** a limit on how much one person can hold, one budget for all skills, and skills carried between trades. The new game has none of them.
- **Ten years of birth to a group is fine,** as long as learners are kept by the year. They are.
- **For speed, later:** the market can read groups in sixteen classes of wealth. On the old game's own bench 300 purses then cost about what two do, and the sum was off by 0.02%.

## Where the new one is better, so keep it

| | Old | New |
|---|---|---|
| **Moving house** | At most 5% of a town left in a year, and three towns in four stood at that limit. Nobody asked for a roof | Pay, a place in the trade, rents, empty rooms, kin and the fare |
| **A town's land** | New canals could hand 152,000 people to another market in one year | Each piece of land decides on its own day, and not for a trifle |
| **How many towns** | 6 to 9 in the settled half on the first day, one more a year at most | As many as pay their keep. By my sum one or two hundred in the settled half. Truer, and a large new load on speed |
| **The end of a town** | Never | When it has not been worth its keep for five years |
| **Houses** | Room was free before 1900, then a rule by date | Let by the room, built where that pays |
| **Farms** | Every use kept a sliver of every square, so an acre of thin land gave 2 to 3 bushels and of full land 9, where England had 21 | The best use takes the ground, a quarter of the fields a year |
| **Woods** | A year's growth on one day made wages jump 13% each January. Growing by the month left 2 to 3% | They grow daily |
| **Births in a hungry year** | As many as ever | Few |
| **What a town knows** | Only grew | Learnt by doing, and forgotten |

One warning on farms. The old game also tried giving ground to whoever pays most. Yields came right and hunger got much worse, because farms followed one month's dear price and the hands did not follow the land. The new one mixes in three years of prices and moves slowly, so I expect better.

## Missing, or yours to choose

- **Laws that come by themselves.** A first version ran in the old game: each group weighs last year's books, and a change that keeps its support for four years becomes law (`voice.rs`). The new state already works out who would gain, for six kinds of people where the old had two. So it is a small step whenever you want it. Until then even a colony gets Britain's laws in Britain's years.
- **Common land as another way to live.** A bench found that a common anybody may join lifts wages by about a sixth, and one with fixed shares does nothing. The new game has open or fenced, and as far as I can see an open one gives a labourer no other choice.
- **Leaving for a better country.** In both games only the hungry sail.
- **Poor relief** works out a bare living of its own, from the single cheapest thing on sale, however little there is of it ([state/sums](../crates/state/src/sums.rs), `bare_living`). It should use the figure `people` has.

## What I could not see

Whether any of this happens in a run. Of the unmerged branches, `matter-hours` holds only a program that prints a table, `month-less-work-3` is about speed, and `pops-room` turns kinds of household into a list, which the new game has already gone beyond.
