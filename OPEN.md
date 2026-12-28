# What is still wrong or missing

* **`open/FIRST.md`**: what stands most in the way of Stella's goals, the worst first. Begin there.
* **`open/`**: every fault, gap and wish that is known, one line each, by subject: `land`, `works`, `goods`, `prices`, `trade`, `money`, `people`, `towns-and-houses`, `state-and-schools`, `ways`, `water-and-wires`, `first-day` (1750 and new land), `later-starts`, `picture`, `screens`.
* **The form**: `* **what is wrong** | file, function | kind | how it was seen, with the command | report`. The kind is broken, hard ground, not there yet, guess, small or wish (`TOY.md` says which is which), and each page is sorted in that order. Files are named without `crates/` and `src/`. A line that is mended is taken out by whoever mends it.
* **The last column**: a bare name is a page of `.claude/reports/`; look-, read- and refute- are the findings of the night of 27 December 2026, in `.claude/reports/night-27-dec/`.
* **What was struck** when this page was sorted on 28 December, and why: `archive/open-struck.md`. The stories and tables went to the ends of the reports. The old page whole: `git show b5ba88199:OPEN.md`.

**A new point goes at the end of this page**, in that form and at most 300 bytes long; a longer story goes into its report. From here the lines are sorted into `open/` now and then, and no page there grows beyond 10 KB.

* **Once a market stands on a new shore hardly anybody comes: ground is claimed only where one's own market is the nearest, and few move to a town they have never seen** | `fields/held.rs`, `claim`; `people/moving.rs`, `best` | broken | `iso-run lands --world two_shores --to 1765` | two_shores
* **Until then the new shore is country of a town at home: it buys, sells and hires there over the sea, with hands who paid no passage** | `fields/held.rs`, `sells_here` | broken | the same | two_shores
* **Whoever moves is there the next day, over an ocean too: the hours count in the price and in the news, and nobody spends them** | `people/passing.rs` | not there yet | read in the code | two_shores
* **What a farm of one's own would bring counts free ground over the sea without the passage, so people hold out for more and marry sooner** | `people/frontier.rs`, `Survey::day` | broken | read in the code | two_shores
* **A place on a ship is a quarter of the whole ship: 33 pounds over 4,500 km, where five months' pay, some 7, were asked** | `facts/ways.toml`, `sailing_ship`, `seats = 4` | guess | `iso-run lands --world two_shores_far` | two_shores
* **A full country is not at its limit: a fifth more people after 15 years, on a quarter less ploughland, and nobody goes hungry** | `fields/open.rs`, `sows_the_rest` | broken | `iso-run lands --world old_shore_alone --to 1765` | two_shores; refute-people-land
* **On the window's page for a new game nobody can say which land is the old one, nor how wide the sea is** | `screens/pages/beginning.rs` | wish | read in the code | two_shores
* **A year in the sheet of `iso-run run` is its December** for every mean over the months (hungry, in_use, real_wage); vitals.csv has the year | app/alone/figures.rs, `Column::value` | broken | read beside vitals.csv; wants `Record::by_years` once no older sheet is compared | proof
* **Most commands that live years write no line of counts** (all but run, coin, worth, ventures, opened --live) | app/alone/counted.rs, `Counts` | not there yet | one life with several watchers would do it for all | read-tests, T6
* **A planet made by an older program is taken from the shelf** as long as its settings are the same | app/alone/setup.rs, `planet` | small | `tools/` share proofs/shelf: clear it when planets are made otherwise; `check --all` makes its own | proof
* **Firms that are gone are heard for ever, with all that they ever had**: £103m of dead beside £28m of living ones in 1854, so what happens today is hardly heard | knowing/telling.rs, `houses`; judging/told.rs, `risked`, `began` | broken | counted in laid/state-last | look-speed
* **Villagers who come back to a pit pay the cart and the owner of the day on which they left it**, until their town looks again | works/commons.rs, `places_of` | small | another history when used-up heaps left the list | look-speed
* **Used-up heaps stay on the list of pits** (189,291 of 195,636 rows, 1854). They can go once the line above is mended | works/commons.rs, `places_of` | small | tried on 28 Dec: another history in the first year | look-speed
* **Where a household that is gone still has a field it is ploughed by the hours that it had**, a hundred years on | fields/held.rs, `hands` | small | about 1 of 43,000 hours a day in a town of 1843 | look-speed
* **A menders' yard has some 1,500 orders open, nearly all done but for a pane or some lead** (113,336 in 76 yards, 1854) | building/menders.rs, `closes` | hard ground | building/menders.json of laid/state-last | look-speed
