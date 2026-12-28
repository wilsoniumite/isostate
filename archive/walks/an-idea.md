# An idea: a power loom and a steam shovel

This is the walk through the first draft as it is written. Nothing has been compiled or run, so everything below was read and none of it was seen happening.

**Does the chain of cost close?** On paper, yes: cheaper steel makes a cheaper shovel, and a cheaper shovel lowers the bill the line finder sees. In the builders' yard it does not, because the digging stops until somebody there sells shovels.

## The loom

1. **Its year.** The loom can come from 1822. The spinning mill has to be known somewhere in the region, and some cloth and some iron have to be made or used, for five pounds a month at least. ([facts/ideas/cloth.toml](../../facts/ideas/cloth.toml), [knowing/seen.rs](../../crates/knowing/src/seen.rs))

2. **Chance.** Once a month, on a day of its own, the idea has a draw. For a million people it takes about five years on average. More people and more study shorten that. ([knowing/coming.rs](../../crates/knowing/src/coming.rs))

3. **The town.** Mostly the one with the largest share of the cloth and iron, a little more likely where people study. The News says why it was that town.

4. **Skill.** The town begins with a quarter of what there is to know, and more if it is good at something similar. The works there raise it by working. ([knowing/skill.rs](../../crates/knowing/src/skill.rs))
   **Here it goes wrong:** a machine bought as a helper never asks how well the town knows it, so a loom heard of yesterday works as well as one mastered for thirty years.

5. **The loom as a helper.** Each month a works adds up its costs again. Where an hour of a weaver's work costs less by loom than the wage, the loom takes 88 hours in a hundred. ([cost/hands.rs](../../crates/cost/src/hands.rs), [works/month.rs](../../crates/works/src/month.rs))
   **Here it goes wrong:** the works counts on the loom before it has bought one. Four weeks later it begins to send three weavers in four home, and for half a year it weaves as much as before without a single loom. After that it runs at half speed, and it does not call the weavers back.

6. **Or a founder.** Somebody with savings notices cloth that sells for well over its cost. They try a few recipes, sizes and places, count what others are already building, and plan a weaving shed. ([works/found.rs](../../crates/works/src/found.rs), [works/prospect.rs](../../crates/works/src/prospect.rs))
   **Here it goes wrong:** the coin is taken straight out of other people's purses. Nobody asks them, though the treaty says each group decides for itself.

7. **Its looms.** The builders order them in the town's market. If nobody makes looms, the order stands on the board, and a second founder can see it and open a loom works. ([building/buying.rs](../../crates/building/src/buying.rs))
   **Here it goes wrong:** the same order is counted afresh every week and taken to last for ever. A shed that wants 15 looms once looks like a market for some 770 a year, so the loom works is built far too large.

8. **The price of cloth.** A maker never asks less than a run costs. As that falls, the asking price follows, by about five hundredths a week at most, and soonest when the shelf is full. ([works/market_day.rs](../../crates/works/src/market_day.rs))

9. **The weavers.** Those who lose their place hold out for the usual wage and give way over about twenty weeks, or take labourers' work. Those who weave at home see an hour bring less, and a few times a year they look for something better to make. About once a year some take up another trade, the young sooner. Some move to another town. ([people/working.rs](../../crates/people/src/working.rs), [people/making.rs](../../crates/people/src/making.rs), [people/learning.rs](../../crates/people/src/learning.rs))

10. **Their children.** At fourteen they choose by what each trade will pay once it is learnt, with those already learning it counted in. A weaver's child still leans towards weaving, so the trade shrinks over a generation and not in a year.
    **Here it goes wrong:** nobody tells it. When a works sends most of its weavers home, there is no news of it and no reason given.

11. **From town to town.** The idea travels with goods, with people who settle, and along the road. It goes slowly where the journey is long, and faster where people can read and already weave. ([knowing/spread.rs](../../crates/knowing/src/spread.rs))

12. **Old ways.** An old plant runs as long as a run pays, then stands cold, then is pulled down. Hand looms last in homes for as long as the hour is worth it. An idea nobody uses fades over some decades. When no hand loom has been sold anywhere for a year, the News says that they are gone. ([works/year.rs](../../crates/works/src/year.rs), [world/wares.rs](../../crates/world/src/wares.rs))

## The shovel

13. **It comes** from 1839, after the high-pressure engine, by the same road as the loom.

14. **Its cost.** Once a week each town works out what a shovel would cost there: iron or steel, brass, a boiler and 42,000 hours. Cheaper steel shows within a week or two. ([cost/whole.rs](../../crates/cost/src/whole.rs))

15. **An hour of digging.** Where it is cheaper than the spade, the shovel takes 55 hours in a hundred. ([cost/ground.rs](../../crates/cost/src/ground.rs))
    **Here it goes wrong:** it takes them from all carrying, and not only from digging. Bricks go up a cottage wall by steam shovel.

16. **The line finder.** Before a line is looked for, the price of digging each rock is worked out from that hour. The finder uses it for every metre of cutting, against going round, a bank, a viaduct or a tunnel. The bill for the finished line uses the same hour. So a cheaper shovel does make deeper cuttings and straighter lines pay. ([cost/line.rs](../../crates/cost/src/line.rs), [ways/line/bill.rs](../../crates/ways/src/line/bill.rs))
    **Here it goes wrong:** a promoter first chooses with a pencil which lines are worth walking, and the pencil knows only what earlier lines came to. A line that only the shovel would make pay may not be looked at for years.

17. **The company** gathers coin, borrows the rest, and begins with the earth. ([building/promote.rs](../../crates/building/src/promote.rs), [building/company.rs](../../crates/building/src/company.rs))

18. **The cutting.** The bill now lists a small part of a steam shovel, for its wear, beside the coal and the hours.
    **Here it breaks:** the builders treat that part like bricks and do not dig without it. If nobody in the town sells shovels, the cutting waits. So does every house, school and works begun there, since all of them have something to carry. Drawing up the bill again does not help, because the shovel is cheaper on paper each time. The same rule holds from the first day of the game: a cottage waits for some 130 grams of gearing, the wear of a treadwheel crane. ([building/project.rs](../../crates/building/src/project.rs))

19. **The last grain.**
    **Here it breaks:** when so little of a thing is needed, the last fraction of a gram can be too small to buy. The work then stands at 99 in a hundred, and after six years it is given up. I expect this to catch a good part of all small buildings.

20. **The railway opens,** if it gets that far. Loads go for less, coal and iron arrive cheaper, and the next week's costs pass that on to steel and to the shovel. This last link is sound.

## What I would mend first

Steps 18 and 19, both in one function of `building`. While they stand, hardly anything gets built, with or without an idea. After them step 5, because it decides what the loom does to the weavers.
