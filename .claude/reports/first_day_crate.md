# first day crate

## What the builder said

**commits**

- a8f7c05c4: `Board::key_of` and the macro `board::look!` move from world down to board, because the first day needs both below world.
- 947b17032, tagged ready/first-day-crate-1 (its parent a8f7c05c4 comes with it): the move. Six whole files go into crates/first_day: usual.rs from works, and begin, between, standing, laid and old_debts from world. It adds `works::plan` (the public list), the traits `Evening` and `Remembers`, the struct `Eve`, and world/src/eve.rs.
- 5f7eb6037: usual.rs (1,442 lines) is cut by what it plans. The ring stays there (653 lines); usual/making.rs, digging.rs, living.rs, loads.rs and harvests.rs hold the rest.
- eaf4f6b3f: merge of merge-2 (d2cabb73c, with the mend abc6419e8).
- 726a8905c: the door (lib.rs), and the new file names in treaties/, open/, OPEN.md, TREATIES.md, BUILDERS.md, ARCHITECTURE.md, README.md and in comments of other crates.
- dd7cdcce7: the comments on `round` and `quiet_round` say more exactly what each does.
- 0eff156d5: the page of rules calls the new group 'The first day'.
- ef1e1ac65: one new line at the end of OPEN.md.
- 2a3695177: `SPREADS` and `FED_REALLY` have a sentence each. One comment stood over both, so the page showed 'Fed really'.
- 881a3d7ed: merge of main at 3a37b6005 (never_and_without). Only the end of OPEN.md clashed, and both sides stay.

**done**

- The plan has a crate of its own. Before, the plan of the first day stood in works/usual.rs, and world held the search for its prices, the years before it, its evening, its lines and its old debts. Now all six files are in crates/first_day, above the nine parts and below world. `git diff -M` against merge-2 shows begin.rs moved at 86 percent likeness, between.rs at 100, standing.rs at 81, old_debts.rs at 93 and laid.rs at 51. usual.rs counts as moved only in the tagged commit, since it was cut afterwards (43 percent in the whole diff).
- World lends and first_day asks. `Eve` is everything a world holds, lent out piece by piece. `Evening` is what only a world can do: open all parts, engage, house, and carry out and hear one round. The three places that each wrote out such a round are one function now (`round` in world/src/eve.rs). The years a region may live unseen are ordinary days and stay with world.
- What the plan asks of works is a short public list, `works::plan`, with 21 names. Works no longer knows the plan.
- usual.rs is cut by what it plans. I compared every line of the old file with the new ones: 23 lines are not there word for word. They are imports, one comment, and the edges of four pieces that became functions with a name (`all_livings`, `ways_of_the_country`, `rationed`, `sent`).
- The door tells on one page how a first day comes about: the six steps from empty ground to the evening, who is asked for what, when the search for prices stands still, the five rounds of the evening, what is promised and what is not, and where things are.
- Seven givens that only the first day uses went along: `SENT_FOR` and `MASTERS_LIVE` from works; `NOT_PAID_YET`, `OPEN_SEA`, `SPREADS`, `FED_REALLY` and `LIVE_FROM_LAND` from world. I photographed the page of rules, which led to the mend of the 'Fed really' label.

**not done**

- weighed.rs stays in world. The brief lists it among what world carries, but it is the ledger of matter, asked every day, and not part of the first day. read-design.md proposes to move it with leavings.rs when somebody next works on matter.
- fields/src/open.rs was left where it is, as asked. begin.rs was not cut any further, because piece/first-corn has it open.
- The full set of smoke tests was not run; in lane A that is due once at the merge.
- The picture of the rules page was taken before the last mend of the two sentences and not taken again.
- The late country of the long game was not tried: this piece changes nothing after the first evening, so a try/ branch would have shown nothing.

**measured**

- tools/alike.sh proofs/night-lists/iso-run.exe against the program after the cut (built at 726a8905c), its usual eight countries: all the same to the last bit. Planet 7 lucks 1 and 2 and planet 5 lucks 1 and 2, one year each; planet 7 at 60 by 80 km from 1900 and from 1990, one year each; planet 5 at 60 by 80 km luck 1, 8 years; planet 7 at 40 by 60 km luck 2, 14 years.
- tools/alike.sh proofs/night-noon/iso-run.exe (main at d2cabb73c) against the final state 881a3d7ed, four other countries: all the same to the last bit. Planet 7 luck 3, one year; planet 5 at 60 by 80 km luck 4, 3 years; planet 7 at 60 by 80 km luck 2 from 1950 and from 1900, one year each.
- The tagged commit 947b17032 against night-lists, four countries at 60 by 80 km (planet 7 luck 1, planet 5 luck 2, planet 7 from 1900 and from 1990), one year each: all the same to the last bit.
- `iso-run run --marks` against night-lists for openings that alike.sh leaves out: new land in 1750 (40 days), new land in 1900 (40 days), a settled country with luck 3 (40 days), one year lived unseen (20 days). Fingerprints and .told files are equal. The program was built at 2a3695177, before the last merge of main.
- Smoke tests on the tagged commit, all passed: the four 'region begins' tests (half settled, settled, new land, 1900), debts between trades, who lives in the streets, one thread against eight, the old harbour's quay.
- Smoke tests on 2a3695177, all passed: the same four 'region begins' tests, putting away and going on, ditches and wells, ground of their own, small shops and masters, roofs on new land, matter, news.
- Builds of iso-run with 6 jobs while others were at work: 9 min 27 s for everything in a new copy, 1 min 24 s after the cut and the merge of merge-2.

**goals**

Nothing changes for any of the four goals: no rule was touched and every history held against the old program came out the same to the last bit.

**same history**

True

**changes what is kept**

False

**weak**

- 1. Merging piece/first-corn. Git does not see works/usual.rs as moved if the whole piece is merged at once. First-corn should merge ready/first-day-crate-1 (947b17032) by itself first and then main. I tried that order with first-corn at 8ab958017 in a throwaway worktree: five clashes in begin.rs in the first step, none in the second. Three of the five come only from names I changed (`works::OldYear` is `OldYear`, `World::put_made` is `Eve::put_made`): take first-corn's side with the new name. One is where first-corn removed the lines about `sow_more`: take its side. The last is silver's rule on what the mint pays, in `put_worth`, and has to be kept by hand.
- 2. `quiet_round` in world/src/eve.rs together with `quiet_evening` in first_day/src/laid.rs. What was one function is split between the two crates: carrying out, writing the dates, then hearing, and the dates of all news are set at the end. Countries from 1900, 1950 and 1990 came out the same, but this is the one place where the order of steps now rests on two files.
- 3. The beginning of a region in world/src/eve.rs: the bar on the screen, letting go of a region while it is made, and the years lived unseen. Letting go was not tried at all, and unseen years only with one year before the first day and 20 days after it.
- What is kept has the same form, so FORM need not be raised. But a given is kept under its name, and seven have new ones: a saved game in which a player had changed one of them forgets that change without a word.
- The door says that the search for prices moves the rents and stands still within a twentieth. First-corn changes how that search goes, so whoever merges it should read those lines of first_day/src/lib.rs again.
- 36 lines in open/, treaties/, OPEN.md and TREATIES.md only got new file names. A branch that strikes one of these lines will clash there.

**elsewhere**

- first_day/src/begin.rs, `think_out`, `TRIED`: when the search for the first prices does not stand still within 40 turns, the last turn is taken and nobody is told, nor does `base::limit::hold` count it. Read in the code; I put a line into OPEN.md.
- The release build gives 23 warnings of unused imports, variables and fields: people 7, app 4, screens 4, building 3, views 2, cost 1, record 1, world 1. Examples: people/src/purse.rs:21 and 25, people/src/along.rs:16, building/src/project.rs:365 and 377, cost/src/packed.rs:105, world/src/counts.rs:51. I left them, because others have some of these crates open.
- `iso-run view --shelf proofs/shelf` keeps a trial game on the shelf that everybody shares. Mine went there and I removed it. Whoever takes pictures should give a shelf of his own.
- `git rerere` is on in the shared repository, so the resolution of a trial merge in any copy is reused silently by the next real merge with the same clash. I removed the one my trial left behind, because it dropped the mint's rule. For trials use `git -c rerere.enabled=false merge`.

**ready**

True

**pictures**

- D:/WS/isostate-work/scratch/first-day-crate/pictures/rules/rules.png
