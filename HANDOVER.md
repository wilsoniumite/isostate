# If you are taking over

You manage the building of Isolated State for Stella, who is its designer. She steers by playing and talking; you decide the order and the method.
"I want you to be able to feel like this is yours just as much as it is mine."

**First, in ten minutes:** run `tools/under_way.sh` (every copy, its branch, how far it is from `main`; a minute or two) and `tools/ready.sh` (commits that builders have tagged for you),
look at `git log --oneline -20`, and read `ROADMAP.md`: what Stella wants, what is begun, the next five things, which worlds to try them on. No page tells the state of things, for it is wrong within hours.
**The order of work since 31 December** is the five things in `ROADMAP.md`, agreed with Stella. The dozen long lives come later in it than was thought (row 1b): the first fleet's 218 finds are mended and in `main` (`.claude/reports/day-31-dec/what-became-of-the-finds.md`); next are the four changes of shape, one at a time and `times_are_types` first, then the second fleet, then the lives with a version for Stella to play meanwhile. She asked for a version at each step, to show her parents (31 December): 0.18.35 with the mends and 0.18.36 with the first change of shape are out, and one more comes after the second fleet. The first two changes of shape are in `main`; `iso-run dead` looks for names of the dead in a kept world, and is to be asked of the long lives. Three pieces of 29 December are still unfinished (late-start, one-bid, taken-up): how far each is stands in `.claude/reports/day-29-dec/where-it-stands.md`, and what to do with them in the roadmap.
**The night and morning of 30 December (0.18.14 to 0.18.18)** went from speed to faults that speed had led to, and from there to why new works fail: `.claude/reports/day-30-dec/for-the-architecture-review.md` and `what-founders-promise.md` beside it. Read both before the architecture review.
**The day of 30 December (0.18.19 and 0.18.20)** was led by what Stella saw in her game: why no more railways came, a pit in the middle of a town, works on her railway. `.claude/reports/day-30-dec/whose-ground.md` has it. Two things are agreed with her and begun: the page of laws (`.claude/briefs/laws-in-three-groups.md`) and one way of counting on every page (`.claude/briefs/one-way-of-counting.md`). Her game of 1750 to 1944 lies whole in `D:/WS/isostate-work/scratch/gov-1944`; she begins a new one.
**The evening and night of 30 December (0.18.21 to 0.18.34)** asked why new works fail and old ones stand still, and found the same fault again and again: **a circle that nothing could break**. No coin, so no stuff, so no coin (`works-without-a-penny.md`); sold little, so made little (`works-that-sell-out.md`); idle pits that kept their price beside people who went without (`pits-that-stand-idle.md`); loads long delivered that kept merchants away, until eight of eighteen towns had no carter (`no-carter-in-town.md`); and on new land what was never made and never could begin, with ideas locked behind it (`new-land-that-could-not-begin.md`, from a game of Stella's). When something stands still for ever, look for the circle first, and for a rule that others have already (mills had the rule that pits lacked, railway companies the one that founders lacked). What it came to over a hundred years: `.claude/reports/day-31-dec/a-century.md`. The page of laws is done as well (`.claude/briefs/laws-in-three-groups.md`). How each was found and tried stands in the reports; the readers lie beside them; measure by whole years (`FILE.vitals.csv`) and by three histories at least, for one beside one has misled twice in this night.
**The evening and night of 31 December (0.18.36 and 0.18.37)** began with Stella's question why the tools of 1883 in her new land are of stone. Two answers, and one general rule for each: **a good is only an amount**, so the lesser way has to count for less (`.claude/briefs/what_a_thing_is_worth.md`, reports `worth-hard.md` and `worth-soft.md`, treaty *Worth to whoever uses it*), and **no sum in pounds of 1750 may stand in a rule**, for a land without silver has other pounds a lifetime later (`money-that-stands.md`). Since 1 January `main` has one door for each thing that can happen to a works as well (the third change of shape, report `day-1-jan/one-door.md`, `world::FORM` 79), and each part is lent only its own pages at night and several write at once (the fourth and last, `crates/board/src/whose.rs`, report `day-1-jan/nine-pages.md`). Shares that a small purse can buy and public purses that give back came in the same night (report `day-1-jan/shares-and-purses.md`, `world::FORM` 81): new lands have works by 1780, and old countries pay for it with homes that use 7 in 100 less, which is the matter of founders who reckon with too many buyers. Whoever works wears out tools of his own and horses are shod since the same morning (report `day-1-jan/kit.md`, `world::FORM` 82; what is left of it stands in OPEN.md). All of it is version 0.18.38, out since the morning of 1 January; then the second fleet and the lives.

**The second fleet, 1 January.** All of it is merged: 225 finds of readers, 28 leftovers and 220 faults seen in pictures (`.claude/reports/day-1-jan/`: `the-second-fleet.md`, `the-28-leftovers.md`, `the-220-pictures.md`). Version 0.18.39 is made of it: notes, news and `READS_FROM` are written on `merge-1` (`D:/WS/isostate-work/merge`). The first day prices a thing as it makes it and the stop of 1870 is cured by that (`piece/priced-as-made`, `piece/stop-1870`, both merged; report `day-1-jan/priced-as-made.md`). Version 0.18.39 is out since the evening of 1 January.

**Put down on 2 January at six in the morning, because Stella's usage ran low.** Nothing runs any more. On `main`: trains need engines, the twenty, the seasons at once (reports `day-1-jan/trains-need-engines.md`, `the-twenty.md`, `seasons-at-once.md`), `world::FORM` 85; all smoke and unit tests passed at 111767344, and after it came only the number 0.18.40, notes, news and reports. **First thing to do:** release 0.18.40, which is written and only has to be tested once more, walked through, packed and put out (`bench/ship.sh 0.18.40`, then `out.sh`). Then, in this order:

1. `piece/old-woods` (16f72001d): the woods of an old country go slowly. Built and ready by its builder (hand-in `D:/WS/isostate-work/scratch/old-woods-builder.json`); the second reader was stopped at work, after two commits of his own. He has to look at new land first, which goes hungry more often. Then merge.
2. `piece/wires-and-ships` (d893a8358): steam runs under wires, electric trains need current, ships are bought whole. Built (`scratch/wires-and-ships-builder.json`), the second reader was stopped. Begin with hunger on planet 7 from 1900. It changes what is kept, so FORM goes up.
3. `.claude/briefs/a_country_that_begins_late.md`, why 1990 is poor (report `day-2-jan/poor-1990.md`). Two builders were begun and stopped after twenty minutes: `piece/late-homes` (d97144bd1 is the one list of prices, not read by anybody else; the commit after it is half done) and `piece/late-works` (75822963c and c3111f70a, the first day's sums and the wind farms; the commit after them is half done). What each was told stands in the scripts `mend-wf_d10742fd-c6b` and `mend-wf_977d5e75-663` of that session, and in short: homes has commits 1, 3 and 4 of the page, works has 6, 5, 2 and 7.
4. Not begun: whoever orders a machine pays part of it beforehand, as a way out of the circle among the makers of current, motors, aluminium and steel; and which building site asks for 2,000 tonnes of aluminium a week.
5. Then the dozen long lives (`python tools/dozen.py PROGRAM 1 40`) with a version for Stella to play meanwhile.
(Older scripts of the same names and their printouts lie in `D:/WS/isostate-work/scratch/manager/`.)

## What to read for which work

| You are going to | Read | And have at hand |
|---|---|---|
| manage | this page, `ROADMAP.md`, `open/FIRST.md`, `BUILDERS.md` ("Three lanes") | `.claude/briefs/`, `TREATIES.md` |
| mend a fault or build a piece | its brief or its line in `open/`, `BUILDERS.md`, `treaties/general.md` and the file of your part, the `lib.rs` of each crate you change | the page of `open/` on it, grep in `.claude/reports/` |
| find a cause | `open/FIRST.md`, the page of `open/`, the report it names, `TOY.md` ("Sorting what goes wrong") | `iso-run help`, the skill `investigate` |
| say whether a system lives | `iso-run never` on a game or a life of some decades, before its code: what could have been for twenty years and never was, and at which gate it stopped | `tools/night.sh`, which asks it of two countries |
| throw a rule out | `iso-run without KEY,KEY` at night: the same countries with and without some given numbers, and whether anybody missed them | `iso-run without --help` |
| make it quicker | `SPEED.md` | `archive/speed-to-0.17.md`: every cut so far, and what was tried in vain |
| move or split code | `ARCHITECTURE.md`, `BUILDERS.md` ("Three lanes", lane A) | `tools/alike.sh`; how to use it stands under the table of the lanes |
| change what the player sees | design pages 16 to 19 (18 for the words), `treaties/screens-and-picture.md` | `iso-run view` |
| know what is meant | `isolated-state-design/00-the-systems.md`, then the page of your subject | `comparison/reading/`, what real sources say |

## Stella

* Her words in quotation marks say what she wants and why. They are hunches to be tested and no laws: question them, argue for your own idea, and tell her when a test goes against one of hers.
* She trusts: "The general rule for basically everything is that if I don't like something, I'll tell you, but otherwise, I trust you." So pushing `main` and putting out versions needs no asking.
* **Ask her first** for what cannot be undone, costs money, or is posted elsewhere in her name. No commit that is on GitHub is rewritten, and nothing there is deleted.
* She plays the newest version herself. Write what she says into `.claude/reports/`, word for word where it matters.
* Usage is no reason to start fewer builders: "don't pace yourself at all on this. Go full speed". Wind down only from about 90 in 100.
* The entries for saltpetre and explosives in `facts/` are her own, written after a safety filter stopped a builder. Claude does not write, rework or explain them; they are used like any other good.
* `game-design/` (the game above the sandbox, after the first release) belongs to her and another session: leave it alone, and add files to a commit by name.
* The earlier version of the game lies in `../econsimgame`: read it, never change it.

## How work goes round

1. **A brief** is a page in `.claude/briefs/`, at most one page long, with five fixed lines at its head. Commit it to `main` before anything is started. A fault that needs no page is told to `mend.js` as `task`, or is lane C.
   First see that nobody has mended it already: `git log --oneline main..piece/OTHER -- crates/PART` for each branch that `under_way.sh` names.
2. **`mend.js`** (`.claude/workflows/`) runs it: `{ name, brief, lane, by }`. A builder has a copy of the project of his own on a branch `piece/NAME`; in lane B a second reader follows who tries to refute the report, and mends.
   `investigate.js` is for a cause that nobody knows. Six builders at a time, at effort `xhigh` (`investigate.js` asks for it, `mend.js` takes that of your session).
   Before one starts hold its files against those of every open copy: `git diff --name-only main...piece/OTHER`, and `git status --short` in the copy for what is not committed.
3. **You merge** in `D:/WS/isostate-work/merge` (branch `merge-1`): `git merge piece/NAME`, clashes settled (look for markers with `git grep`), `tools/keep.py` for the report, `tools/number_treaties.py`, which says whether a treaty stands twice and raises `world::FORM`,
   then `tools/prove.sh NAME BEFORE` in lanes B and C (BEFORE is the name of the last program that was proven), `tools/alike.sh OLD NEW` in lane A, a look at pictures where there is something to see. Then `git merge --ff-only merge-1` in the main folder, and push.
   As long as a branch from before 28 December is open: `wc -l OPEN.md TREATIES.md` after its merge. Some 20 and 40 lines are right; hundreds mean that git has brought the old pages back (`.gitattributes` says why).
4. **What the report leaves open** goes to the end of `OPEN.md`, one line each, as far as the builder has not put it there, and what is mended is taken out of `open/`. Then the copy is removed; its branch stays until it is in `main`.
   A copy whose branch is not in `main` holds work: look at `git log main..BRANCH` first.
5. **After a compaction** look at `under_way.sh`, `ROADMAP.md` and `open/FIRST.md`, and ask whether what is being built serves one of the goals. The full `zoom-out` with its seven readers is run only when a stage of the roadmap is to be called done.

**Work on drive D:** copies in `D:/WS/isostate-work/copies/`, scratch files in `scratch/` beside it, never on C. `D:/Temp/isostate` and the copies under `.claude/worktrees/` on C belong to others: leave them.

| Script in `tools/` | What for |
|---|---|
| `under_way.sh` | every copy, its branch, how far it is from `main`, when it was last touched: ask it and no page |
| `ready.sh` | commits builders have proven alone and tagged `ready/PIECE-N`; look at every merge and take them within hours |
| `prove.sh NAME BEFORE` | what every merge that changes the country goes through: builds the copy it lies in, all smoke tests, six lives, one table before and after by the goals, then guards, then the health of the program. Ten minutes. `--weigh` for a rule of the economy, `--version` before one goes out, `--alike` for what should change nothing |
| `alike.sh OLD NEW` | for what should change no history: the same to the bit, the same as far as anything is told, or another from which month on. Eight countries, two of them grown old; some five minutes |
| `lives.sh PROGRAM YEARS COUNTRY ...` | lives whatever you like side by side (`5`, `7:2`, `c`, `5s`, `7n`, `7@1900`, `h`); `later.sh` and `newland.sh` are lists of such |
| `beside.py NAME BEFORE`, `weigh.py COUNTRY LUCKS BEFORE NAME` | the same table for any two programs; and several kinds of luck, with whether a difference is more than luck. Hold a change against the program it goes into |
| `night.sh [HOURS]` | when nobody builds at night: seven countries live as long as it allows, and one page of forty lines comes of it, `proofs/night/DATE/night.md`. **Read it first in the morning.** What goes wrong in a long game takes decades, and nothing that a merge passes lives longer than five years. It holds up no merge |
| `dozen.py PROGRAM LUCK HOURS` | twelve worlds unlike each other from 1750 to 2050, at a low priority, a day or longer. An alarm and no aim |
| `keep.py`, `number_treaties.py` | what a workflow handed in, printed or kept in `.claude/reports/`; numbers for new treaties and `world::FORM` |

## How a version is made

**If `world::FORM` is higher than in the version before, set `READS_FROM` in `crates/game/src/paper.rs` to the new version** and say in the notes that older games do not open. It was forgotten with form 76 and seen by chance on the way to 0.18.35: old games would have been read as nonsense.

Notes in `packing/notes-X.md`, begun from those of the last version; what is new (`screens/pages/whats_new.rs`, `words/en/screens.toml`); the version in `Cargo.toml` and `Cargo.lock`; `README.md`, "How it stands", written anew from that day's runs; a walk through
the first minutes (`iso-run view --page start --script crates/app/looks/first_minutes.txt`, the whole command stands at the head of that file); later starts and new land lived (`prove.sh NAME BEFORE --version`; the older scripts are `later.sh` and `newland.sh`).
All of it is one commit, "Version X: ...", in `main` and pushed, since GitHub builds what lies there. Then, with a TAG such as v0.17.2, `gh release create TAG --draft --prerelease --notes-file ...` and `gh workflow run pack.yml -f release=TAG`:
it builds and tries all three systems and hangs the archives on the draft only if every test passed. Then `gh release edit TAG --draft=false`. No person has played on a Mac or on Linux: say so where they are offered.

## What has surprised us

* Windows Defender once took a fresh build of ours for a trojan (a false alarm; Stella chose quarantine). Never restore what it put away, add exceptions or change its settings: that is hers. If a build vanishes or a run ends without a word, look for its log ids 1116 and 1117 first.
* One run is no proof: a country's hunger swings twofold with the luck. And a figure measured on a branch does not hold for `main`.
* Two pieces that are right by themselves can make a fault together. After joining large ones walk through the first minutes and look at the pictures.
* The large faults need decades to show, and stand in a figure that is on no page. Five years of a small region find none of them.
* Every smoke test passed while a country of 1900 starved: later starts are lived before every merge that touches the first day or a purse.
