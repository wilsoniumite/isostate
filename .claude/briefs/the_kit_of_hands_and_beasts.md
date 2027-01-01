# The kit of hands and beasts

31 December 2026, in `main` since 1 January. A rule changes, so lane B. After piece A of `what_a_thing_is_worth.md`, never before it: as long as a tool of stone is as good as one of steel, all that is asked for here would be made of sticks and stones.

**What is wrong.** For machines, plants and houses the game asks who replaces what wears out. For hands and beasts it does not. A farm has no line for a spade or a scythe; a settler clears a forest with bare hands; a builder and a navvy wear nothing; no horse is ever shod. So homes buy nearly all tools, as things for the house, and the village smith has nobody to work for. The third report in `.claude/reports/day-31-dec/the-same-thing-by-two-ways.md` has it with file and line, and with what it ought to be.

**What is wanted.**

1. **One number for each trade,** in `facts/people/trades.toml`: grams of `tools` used up in an hour of its work. The report has first numbers (farmhand 1, labourer 3, carpenter 1.5, mason 3, smith and fitter 5, miner 6, clerks and nurses none), from memory: look for sources, and say how sure each is.
2. **Read at three doors, each once.** Recipes: filled in when the facts are loaded, where a recipe names no tools itself, so that all who read `wears` agree. Building and upkeep: where the hands of a bill are settled. Farms: what the hours by hand use up, breaking new land among them, and a bid at the week's market for what is missing.
3. **Horses and oxen are shod** by the same thought: iron by the hour of work.
4. What is asked for twice goes: the 0.25 t of hand tools in the farmyard, and homes that buy tools at 300 a tonne as things for the house come down to what a home needs. In the same step, or the trade of the smith falls before it rises.
5. Mines by hand use some ten times too much an hour (`BLUNT` in `lodes.rs`, the pits in `stone.toml` and `fuel.toml`).

**What must not happen,** each seen by the reader in the code: a steam shovel that stands still for want of a spade (`building/project.rs`, `lacks`); a town without a price for tools in which no way of making has a cost any more (`cost/run.rs`, `cost/whole.rs`); a tool famine that halves every works in the country at once (`BLUNT` in `works/week.rs`); a settler who can dig nothing on his first day. Missing kit makes work slower, a little, and never stops it. The first tool of all needs no tool.

**How it is held.** Smoke tests. Who buys tools; how much of them is of iron; smiths for a thousand people; hours for a hectare and hunger beside before, six lucks in each of three countries. Seconds a day: one more good in several hundred ways is felt if it is done badly.
