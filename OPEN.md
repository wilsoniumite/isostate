# What is still wrong or missing

* **`open/FIRST.md`**: what stands most in the way of Stella's goals, the worst first. Begin there.
* **`open/`**: every fault, gap and wish that is known, one line each, by subject: `land`, `works`, `goods`, `prices`, `trade`, `money`, `people`, `towns-and-houses`, `state-and-schools`, `ways`, `water-and-wires`, `first-day` (1750 and new land), `later-starts`, `picture`, `screens`.
* **The form**: `* **what is wrong** | file, function | kind | how it was seen, with the command | report`. The kind is broken, hard ground, not there yet, guess, small or wish (`TOY.md` says which is which), and each page is sorted in that order. Files are named without `crates/` and `src/`. A line that is mended is taken out by whoever mends it.
* **The last column**: a bare name is a page of `.claude/reports/`; look-, read- and refute- are the findings of the night of 27 December 2026, in `.claude/reports/night-27-dec/`.
* **What was struck** when this page was sorted on 28 December, and why: `archive/open-struck.md`. The stories and tables went to the ends of the reports. The old page whole: `git show b5ba88199:OPEN.md`.

**A new point goes at the end of this page**, in that form and at most 300 bytes long; a longer story goes into its report. From here the lines are sorted into `open/` now and then, and no page there grows beyond 10 KB.
* **What corn, milk or meat costs to make is a fifth to a tenth of its price: no seed, no fallow, no way to the field in it** | `cost/acres.rs` | broken | the long game, June 1854: wheat 3 beside 75 pounds. Founders reckon with it | refute-living-player, cost-to-make-is-absurd
* **Deposits count what banks keep with one another, and their capital what they put into each other** | `record/list/money.rs`, `country.rs` | small | 27 of 59 million pounds at the end of 1843. Shut banks have a line of their own | refute-money-banks, figures-of-banks-count-twice
* **"Bringing it takes the rest" is said of a gap in prices also where waiting and risk are most of it** | `trade/gaps.rs`, `what_keeps` | small | read in the code; beasts at 80,000 pounds | true-figures
* **The bar "Self-employment" is mostly farming on one's own ground** | `screens/pages/people.rs` | small | 78 in 100 of it in 1853 | refute-living-player, self-employment-is-farming

* **A year in the sheet of `iso-run run` is its December** for every mean over the months (hungry, in_use, real_wage); vitals.csv has the year | app/alone/figures.rs, `Column::value` | broken | read beside vitals.csv; wants `Record::by_years` once no older sheet is compared | proof
* **Most commands that live years write no line of counts** (all but run, coin, worth, ventures, opened --live) | app/alone/counted.rs, `Counts` | not there yet | one life with several watchers would do it for all | read-tests, T6
* **A planet made by an older program is taken from the shelf** as long as its settings are the same | app/alone/setup.rs, `planet` | small | `tools/` share proofs/shelf: clear it when planets are made otherwise; `check --all` makes its own | proof
