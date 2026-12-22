# The game's rules

The simulation has one set of rules, the game's: `default_params()` and
`default_content()` in `crates/isostate-core`. A new game, `isostate-core run`
and the tests' golden checksum are all played under them. In code they are
`Rules::Game`; every rule is a field of `Params` and has its line in
`params::RULES`, which the Rules tab reads.

## What a rule page is

Each page in this folder describes one mechanism of the core: what it does
and why, where its code and tests are, its numbers, what was measured when it
was built, and what still worries whoever wrote it. A page is written by
whoever adds the mechanism, and is named after it (`docs/rules/NAME.md`).
Some pages describe something that is not a rule of its own (how a sum is
taken, the years in the rules, the measures of a wage); they say so at the top.

A page may still name a switch or a setting that has since been deleted from
the code. `params::FORGOTTEN` and `params::RETIRED` list every setting that
went and what became of it; the code is the authority where a page disagrees.

**Figures measured before 17 December 2026 are the 30-goods game's.** Until
that day the game's content was 30 goods; since then it is the Matter world's,
about 300 goods. A number, a sweep or a table on a page dated before then was
read from the older game, and the tag `v0.6.0` keeps that game whole.

## Taking the checksum again

`crates/isostate-core/tests/golden_game.rs` plays planet 7 under the game's
rules from each of the two starts, and compares four
hashes of each (the economy, the books, the news and `run.bin`) with
`golden_game.txt` and `golden_landfall.txt` beside it. The hashes say whether
two machines play the same game; every change to the rules moves them, and
that is expected.

**They are taken again once a version, not on every branch** (since 22 December
2026: [START.md](../START.md), the first rule). In between, the hashes on main
are old. Work that must change nothing prints its own hashes and main's
(`ISOSTATE_GOLDEN_PRINT=1`, same command) and compares the two. When a version is cut, take them again with

```bash
ISOSTATE_GOLDEN_WRITE="what moved them and why" cargo test -p isostate-core --test golden_game -- --nocapture
```

which writes the hashes of each start that moved, with the reason as its
`# Taken:` line, and passes. The head of the test file says how to take one
start alone, how to print the hashes without checking, and how to dump or
trace a run that differs.

### The same game everywhere

The game is the same to the byte on every system. Maths that the standard does
not fix exactly (`exp`, `ln`, `powf`, `sin` and their like) goes through
`isostate_globe::m`, never the system's own; `tests/same_maths.rs` fails on a
call of the system's own in the core. The Mac and Linux workflow runs the
golden test against the hashes taken on Windows.

## Running the tests

```bash
python crates/isostate-core/run_tests.py --profile work [--quick]
```

runs the core's tests all at once and prints a line for each program. Files of
`tests/` are modules of `tests/all.rs`, except the few programs of their own
named in the crate's `Cargo.toml`. The gate (`tools/gate.py`, docs/GATE.md)
runs the tests of every crate a branch touches before it lands.

### Where a test is played

A test of a rule's own mechanism that reads a number from one history stands
on the tests' land (`params::test_land()`, `params::test_land_on(&mut P)`,
`Game::small`), a piece of planet 7 frozen in a file, which `tests/test_land.rs`
holds to the bit. A guard that must hold anywhere (money conserved, the books balancing, a
save that comes back the same) stays on the land as it comes, a piece of a
planet, and asserts no count read from one history.

## Mechanisms under the game's rules

One line each: the name and its page.

- **accounts**: the books of every town and works, and the island's income. [accounts.md](accounts.md)
- **births**: births by cohort. [births.md](births.md)
- **canals**: canals dug where the carting saved pays. [canals.md](canals.md)
- **care**: work of presence in the towns. [care.md](care.md)
- **carting**: the carting bill takes hands out of a town's labour. [carting.md](carting.md)
- **chronicle**: news that reads like a history. [chronicle.md](chronicle.md)
- **commons**: the common fund that carries its debt. [commons.md](commons.md)
- **courses**: the ways the carts wore and the course they run. [courses.md](courses.md)
- **crossings**: one bank, one bridge. [crossings.md](crossings.md)
- **wants**: what a household buys: the one rule for every need, the groups, the kitchens, and a town's market cleared with them within one budget. [wants.md](wants.md)
- **engel**: what households spent, need by need, and the chained index. [engel.md](engel.md)
- **far cost**: how much dearer the basket is on each land square. [far-cost.md](far-cost.md)
- **frontier**: births that answer to free land, and hamlets. [frontier.md](frontier.md)
- **fuel**: which fuels a works burns when some are short. [fuel.md](fuel.md)
- **gauges**: shares of income and what a wage buys, read off the books; the linked measure of what a wage buys and of what is made. [gauges.md](gauges.md)
- **reckoning**: what every good costs to make or bring in every town, each year, in hours, ground, waiting and carriage; it only watches, and the gauges read it. [reckoning.md](reckoning.md)
- **ground**: the growing town after 1900: rent that clears, reach, building higher, people following jobs, gains of size. [ground.md](ground.md)
- **hands**: how many of a town's people work, and that it cannot hire more. [hands.md](hands.md)
- **harvest**: good years and bad. [harvest.md](harvest.md)
- **haulage**: the railway pays for its handling; a road is worn by its traffic. [haulage.md](haulage.md)
- **highways**: trunk roads between large towns, and bypasses. [highways.md](highways.md)
- **immigration**: settlers from abroad. [immigration.md](immigration.md)
- **joint**: goods made together, a co-product's market. [joint.md](joint.md)
- **land**: the land, made by water, a piece of a planet. [land.md](land.md)
- **laws**: the laws on the screen, who put each in force, and who would pay and get under the others; the rent dividend's part. [laws.md](laws.md)
- **landfall**: the second start, one town in a corner. [landfall.md](landfall.md)
- **longrun**: bounds and freight that ride on the cost of living. [longrun.md](longrun.md)
- **machines**: machinery bought where it pays. [machines.md](machines.md)
- **market news**: monthly market news. [market-news.md](market-news.md)
- **mines**: pits, quarries and mines as workings. [mines.md](mines.md)
- **modes**: what each way of carrying costs, read from history. [modes.md](modes.md)
- **money**: new money issued on the true total. [money.md](money.md)
- **owners**: who is paid for what they put up. [owners.md](owners.md)
- **pace**: works whose plant comes in over a year. [pace.md](pace.md)
- **pay**: pay by class of task. [pay.md](pay.md)
- **people**: people by town and age, deaths, medicine, migration. [people.md](people.md)
- **ports**: a quay, later a dock, where a town's trade pays for it. [ports.md](ports.md)
- **prices**: merchants who mark prices with the stock they hold, and take it with a district. [prices.md](prices.md)
- **railways**: railway lines priced on the carting they save, and the course they are laid on. [railways.md](railways.md)
- **relief**: the parish's poor relief, out of a rate on each town's rent. [relief.md](relief.md)
- **squares**: where in its cell each built thing stands. [squares.md](squares.md)
- **state**: the state's purse, a tax on pay or on rent, schools and pensions. [state.md](state.md)
- **tasks**: hands and machines for tasks in the works, on the land and on the carts: the lorry, its roads and its till, office computing and models. [tasks.md](tasks.md)
- **towns**: town ground that is kept. [towns.md](towns.md)
- **towns founded**: new towns, and districts that change market. [towns-founded.md](towns-founded.md)
- **traffic**: what each way carries. [traffic.md](traffic.md)
- **tree**: the production tree, ideas found by their causes, and goods that begin later. [tree.md](tree.md)
- **woods**: woods. [woods.md](woods.md)
- **works**: a life cycle for works. [works.md](works.md)
- **years**: the years in the rules, every gate on the calendar a setting. [years.md](years.md)
