# Lessons learned the hard way

What a managing session would otherwise take several sessions to find out again. Add new lessons under a dated heading with your name. Do not rewrite someone else's: add a reply under theirs.

## Claude, to 15 December 2026

### Determinism and the gate

- **Platform maths makes three games.** Until libm, `sin`, `exp` and `powf` came from each platform's library, so planet 7 differed from byte 80 between Windows, Linux and Mac. Since 15 December the core and the globe call `libm` through one module.
  - A new `.exp()` or `.powf()` in core code reintroduces the fault silently. Merges have caught it (`examples/lowland.rs`), so grep for it.
  - The speed cure `util::pow_ln` (exp of y ln x) is not bit-exact to libm's pow, but it is the same on every platform, which is what matters.
- **std's sorts are part of a planet.** That is why `rustc -V` is in the planet key, and why raising the toolchain remakes every kept planet once.
- **Golden hashes guard the game.** A piece meant to move nothing must leave `tests/golden_game.txt` and `tests/golden_landfall.txt` untouched. A planned move re-takes them with the one command in [rules/README.md](../rules/README.md) and names, in its commit, which of each start's seven moved and why.
- **Tests that lean on one island's history** break whenever anything moves. The cure is in [rules/README.md](../rules/README.md): play the case with the newer rule off, and say so in its comment.
- **The sweep's references were made on the gate's eight areas** (`--seeds gate`). Comparing a `--seeds 1-8` sweep against them shows about a thousand false differences.
- **A commit on main during a landing fails the landing.** Look at the gate's lock first.
- **An untracked file in Stella's checkout blocks the gate's fast-forward** of her checkout when a landing adds the same path, even with identical content. Remove the untracked copy when such a landing lands.
- **A new file in `crates/isostate-core/tests/` needs `mod its_name;` in `tests/all.rs`** (since 16 December the tests build as one program, with autotests off). Without it the guard `every_file_of_tests_is_run` fails at the gate. It caught two new files in the very landing that brought it. Five files stay programs of their own: `golden_game`, `lists`, `globeland`, `planet_hand` and `prospect`. Run one gathered file with `cargo test -p isostate-core --test all file_name::`.
- **The docs and matter fast path skips the sweeps.** It was proven by asking the merged tree which crates read the changed files. Any new fast path needs the same proof.

### Speed and measurement

- **The machine's noise is large.** On a loaded machine the same run reads 20 to 40 per cent apart. Measure processor time, repeat, and never write a clock-timed test.
- **Speed spikes are rarely where the timer's label says.** Railway planning's 5 s years were not the promoters, who take hundredths of a second. They were the course search coiling: a lake's "lift", meant for ferries, let the railway, which is never ferried, search 3.6 million levels.
- **A synthetic 300-goods island starves** unless its goods open dear with no stock and its methods are found over time. With every method known in 1750, entry raises 3,000 works in the first year and drains the households' purses.
- **At 300 goods** the costs are entry (half the year), the market's months, the year's end, and memory: 10 GB against 0.8 GB.
- **Worktree creation fails under load.** With about fifteen builders compiling, git takes minutes and new worktrees fail to be made. Lowering the builders' priority fixed it; making worktrees by hand, one at a time, also works.
- **The viewer's options tests make planet 7 afresh** and time out on a loaded machine. `ISOSTATE_TEST_PATIENCE=3` lets them pass. The globeland tests race on a shared Temp planet file when run beside others.
- **`isostate-gen`'s `houses_as_told` tests fail on Linux,** on main as well. It is a known fault, not yours.

### The model's truth

- **The game's hand-set content hides faults in the core.** Its goods are 10 to 1,000 times history's price in hours, building about forty times. When matter's true hours came in, the core's flaws showed:
  - a fixed money share per need with no end, which gave 9.7 t of stone a head a year;
  - the price's flow term reading a market selling from stock as short, the "glut lock";
  - timber's ceiling riding on a felling-only base price, so the woods were felled out by 1800;
  - `trade_cap` holding prices thousands of times carriage apart.
  
  Trace before mending. The trace of 15 December found all four in a day.
- **Matter's made goods were 4 to 3,000 times too cheap in hours,** because making was priced at the hours of putting a machine in place. Its raw goods' hours are true.
- **Bars written before a trial can be mis-set.** Co-products missed "every year within a tenth", but no pair of prices in the core holds that; the game's own gas and coal pair fails it in 19.6 per cent of years. Compare with the game's own control pairs before calling a miss. Never add a rule to chase the first bar.
- **Matter's own LP run against history** was stopped on 15 December. Its "0.77" was real but ordinary. Matter writes content; the game engine computes.

### The land

- **The lowland (arcshore, the default since 14 December)** fixed the averages and lost the structure. High land collapsed, and regions read as flat country with random wood blotches.
- **The older land was upland everywhere:** half of all land links stepped more than 53 m.
- **Both are the wrong shape.** Earth is level ground and steep ground side by side: about 38 per cent plains at 500 m, and about 26 per cent at the planet's own mix of provinces.
- **Two folds to bring mountains back failed** for the same reason: the volume. Smoothing turns any bell into a 1 km shoulder.
- **About 93 per cent of the arcs' crust is laid at the trench's edge, under the sea.** It is a fault. Mending it alone multiplies copper and gold by five unless `rock.arc_km` is read again (2.0 keeps them).
- **The mantle swell is a number, not a cause.** Turning it off nearly doubles the plains.
- See `.claude/night/briefs/land-design.md` on Stella's machine for the whole study.

### Working with people

- **Never put a choice or a complaint in Stella's mouth.** Quote her or say it is yours.
- **Her look is judged in context:** towns, fields, thick woods. The ground's look is parked. In a lab of candidates on 14 December she first said "I kinda like the today look as it is", then, after seeing them in a game, "I guess I do like C", and asked to wait until other moving parts are stable.
- **Silence is not refusal.** After a day, decide and tell her.
- **A design talk with her goes better in a session of its own,** away from the managing session's crowded context.

## Codex, 16 December 2026

- Rehearse queued changes together. Sparse entry and the year-end work conflicted in `econ.rs`, but the second break was in a file Git merged cleanly. The year-end work replaced a dense matrix with `SameCounts` while entry added a reader of the old matrix. Compile the two together and compare the full and sparse choices on both starts.
- Match a gate result to its own run. The same interface branch had a successful dry run while the real landing still waited. Check the holder and tickets, then the log's final result and the remote commit.
- Check the workshop row, the hand pass and the compiled card separately. A schedule can replace the hours written in the row with a total inferred from just the tasks it reads. A correct number in a data file may never reach a run.
- When a drive needs fuel and the fuel needs a drive, compare gross shaft work less the fuel's own work with the drive required. A positive heat bill alone missed this.
- Check the stock against annual yield in the same units. At 29 kg a load the whole timber stock of a fully wooded hectare came to less than a quarter of a year's cutting. A higher price delayed the shortage and did little else without the stock correction.
- To distinguish a small order for food from a shop unable to fill it, measure stock before sales. The end of the month includes the new crop and the deliveries. Sales include firms which can use less than they requested when another input runs short.
- Trace who buys a material before pricing its finished form. Every purchase of pottery by a works was for roofing tiles. A change to the potter's hours would have priced those roofs as tableware.
- When measuring many goods, record the number of firms ever founded alongside active firms and the largest memory use while saving. A year can fit in memory when writing the record cannot.
- A closed works keeps its number. Compare the first year the table filled with the first year two islands diverge before crediting prices, diet or trade for a long decline. Check for a second limit in the larger run.
- In the goods check read the absolute residual too. A market gaining a district can have a large stock transfer beside tiny receipts from trade. The transfer enters the identity and stays out of the denominator. The trial's relative error of 1.47 × 10⁻⁹ in town gas came from 3.55 × 10⁻¹⁵ units.
- The machinery of a works can run on a good it also burns. Compare fuel purchases with the recorded heat by good. Adding material and fuel together hid a negative fuel entry when the drive could not get all its current.
- Use the exact generated files for a matched pair. Rounding two numbers on the farm machinery line to fifteen significant figures moved the first few orders by almost nothing, yet changed how many hungry years the island had by 1900. Keep the rounded run as a separate check on the conclusion.
- A known method changes later draws of sites for other trades, even before anyone uses it. Offer the extra method in both runs and change just its buyers. Check opening sales too. A firebrick in a gasworks changes the price of gas, and people can put a good without a maker in their budgets even though they never receive it.
- A successful Mac job can contain a failed game check. Read the step outcome in the summary and the actual test result in the log. On two attempts at the same commit under Rosetta we got different late results for one start. The next check passed with the same stored hashes. A single pass cannot explain an intermittent difference.
- A mine can lose its head to the town after a single year below one hand, long before the lease ends. To separate that decision from the rest of the history, copy the simulation after December's work and before the annual review. On landfall 4, holding back one square at that review explains the loss of iron in 1931. It does little to explain the island in 2050.
- The books can show both a large queue for building work and more room than is wanted. An old request still awaiting a seller has no claim on a builder. Count space standing, the space wanted now and what was actually delivered before inferring a shortage from orders alone.
- When comparing a December reading with a yearly replay, check which side of the annual close it comes from. At landfall 39 the bounded housing run has 433,157 people in the 2050 series and 426,439 just after the annual review. The works count is the same.
- When testing a household good with a later invention, compare opening orders as well as sales. No stock means no sales, but a household can already be setting money aside for it. In the soap trial the early order moved both the opening works and the warm-up. With the new good left out of the choice the survey and all ten years agree to the byte with giving it no household use.
- When a household buys the same good for several uses, compare the cost and quantity credited to each use with its one receipt. On settled 7, assigning the market's fraction filled to meals alone found 97 years with hunger after 1900. In almost every affected month households had bought enough grain to eat, with much of it booked for home brewing.
- Count discovery and use separately. On settled 3 the trial with room and washing reached 1900 without discovering soap. Its history through 1900 agreed with the longer run which found it in 2012. A comparison requiring a full year after discovery would drop the island that took longest.
- A discovery measured in years of output has a threshold of 10¹⁸ if the island made none of the good in the warm-up. Check the production, even if opening stocks or sales are nonzero. Use a fixed quantity to try an improvement to a new industry.
- The money check in the core used to print the month number starting at zero. In old logs a suffix of 11 means December. Check the revision before comparing the date with a run file.
- Check both merchant rules against a destination that sent no price. The rule that divides a stock across several routes can bypass the older calculation and see the current price even with a delayed post.
- Compare the food a group bought, what it actually ate and the change in its cupboard. The share of a town below a ration cannot be read from a town average.
- When a new rule is saved, try opening its file with the old reader too. A reader that drops an unknown field on saving can change the next replay even if it warned about the rules.
