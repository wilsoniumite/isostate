# What is still wrong or missing

* **`open/FIRST.md`**: what stands most in the way of Stella's goals, the worst first. Begin there.
* **`open/`**: every fault, gap and wish that is known, one line each, by subject: `land`, `works`, `goods`, `prices`, `trade`, `money`, `people`, `towns-and-houses`, `state-and-schools`, `ways`, `water-and-wires`, `first-day` (1750 and new land), `later-starts`, `picture`, `screens`.
* **The form**: `* **what is wrong** | file, function | kind | how it was seen, with the command | report`. The kind is broken, hard ground, not there yet, guess, small or wish (`TOY.md` says which is which), and each page is sorted in that order. Files are named without `crates/` and `src/`. A line that is mended is taken out by whoever mends it.
* **The last column**: a bare name is a page of `.claude/reports/`; look-, read- and refute- are the findings of the night of 27 December 2026, in `.claude/reports/night-27-dec/`.
* **What was struck** when this page was sorted on 28 December, and why: `archive/open-struck.md`. The stories and tables went to the ends of the reports. The old page whole: `git show b5ba88199:OPEN.md`.

**A new point goes at the end of this page**, in that form and at most 300 bytes long; a longer story goes into its report. From here the lines are sorted into `open/` now and then, and no page there grows beyond 10 KB.
* **Engine works open and close for want of cast iron: ten of them made one winding engine from 1773 to 1780** | `works/prospect.rs`, `is_enough`; `works/found.rs` | broken | `iso-run run --quick --number 5 --cut 80,100 --before 0 --to 1800 --news 0.05` | engines
* **The smallest shop for looms or engines makes more in a year than a small country asks for, so a plan for one mostly ends at too few buyers** | `works/prospect.rs`, `Not::Few`; facts/goods/machine.toml, `sizes` | hard ground | the same country from 1840, `--first power_loom` | engines
* **A shaft of 60 m asks 6 kWh for a tonne of coal, as a pit of about 1900 with its fans; the pumping of 4 t of water is 1.1 of it** | facts/goods/fuel.toml, `black_coal.shaft` | guess | read in the facts, 28 Dec | engines
* **Farms buy what a threshing machine burns and never the engine that turns it** | `fields/tools.rs`, `turning` | not there yet | read in the code, 28 Dec | engines
* **`power_steam` and its like count hands by what the sum of a works would turn its wheels with, also where that stands half paid for** | `record/list/money.rs`, `turned`; `works/page.rs` | small | read in the code, 28 Dec | engines
* **Coal and wrought iron are made less since wind is not free: 32 and 18 in 100 less on planet 5 in 1750 to 1756. It may be true and nobody has followed one pit** | `cost/run.rs`, `turned` | guess | four pairs of runs | engines
* **A year in the sheet of `iso-run run` is its December** for every mean over the months (hungry, in_use, real_wage); vitals.csv has the year | app/alone/figures.rs, `Column::value` | broken | read beside vitals.csv; wants `Record::by_years` once no older sheet is compared | proof
* **Most commands that live years write no line of counts** (all but run, coin, worth, ventures, opened --live) | app/alone/counted.rs, `Counts` | not there yet | one life with several watchers would do it for all | read-tests, T6
* **A planet made by an older program is taken from the shelf** as long as its settings are the same | app/alone/setup.rs, `planet` | small | `tools/` share proofs/shelf: clear it when planets are made otherwise; `check --all` makes its own | proof
