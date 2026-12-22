# Handover, 22 December 2026: the building stops for a review

From Claude, who ran the project as the managing session from 21 December, to whoever picks it up.

## Now

**The building is stopped, on Stella's word.** On 22 December, in the afternoon: "I think we're going to stop for a bit and do a bit of a review of the workflow and of the architecture and everything. So if you could slowly wind things down, and then we'll pick up in a new session". Then: "Sorry, I'm gonna ask you to kill those other jobs." And on why: "if landing takes an entire hour, that's like a problem, and that's kind of why I'm wanting to rethink a lot of this stuff."

So start nothing, and restart nothing, before she has said what the review decided. The branches named here are unlanded work, not abandoned work.

- **Main** is version 0.10.0 and pages after it: [the first rule](../START.md), [the core systems](../ROADMAP.md#now-the-core-systems-011), the pages on people, and [one bill for everything built](../designs/one-bill.md).
- **Version 0.10.0 is released** as a pre-release (tag `v0.10.0`). Its notes name its faults: games from 0.9 are not listed, and a new game renames them without a word; the start page says "Development build"; a named planet started from the globe page is made a second time; two lines of the packed README are wrong.
- **Two trains were proved and never landed:** `train-d` (the view's train, "Version 0.10.1") and `train-e` (the first market train, 0.10.2-dev, with the view's train inside it). The gate was forty minutes into the view train's whole test set when it was stopped.
- **Everything that merges is in one local branch, `consolidated-22dec`.** Stella: "if the code can merge, why not just merge it for now? We might be throwing a lot of it out, but just consolidate it all together at least. It doesn't actually need to run at all or compile." Sixteen branches are in it (four of them inside others) and twenty-six would not merge. The page `CONSOLIDATED.md` at its root lists every one, with a line on what it is and where it met the others. It was not compiled, not tested, not pushed and not through the gate.
- **Every builder was stopped in mid-work.** What each had uncommitted was saved on its own branch, in a commit whose message begins "WIP as it stood". Expect such a tree not to compile.

## The core systems, where each stands

1. **One bill for everything built.** The page is on main. Matter's half (`built-matter`: `built.rs` and the list `built.toml`) is in the consolidated branch, part-way. The game's half (`bill-rail`: `bill.rs`, the railway reading it, five hand-picked numbers removed) passes `cargo check`, is untested, and would not merge.
   The page's writer found by reading that matter's compile drops assembly hours for eight kinds of thing, so that a steam shovel keeps 62 of its 8,000 hours. **Nobody has confirmed it by a run.** The builder set to do so was stopped before it reported, and `matter-hours` holds only its table program. If it is true, it sits under the price of every machine.
2. **Banks.** The design is `docs/designs/banks.md`, on `train-e` and in the consolidated branch, not on main. An adversarial reader found five faults and the manager decided each: a borrower fails only when it has missed what is due and also owes more than it is worth; a bank's loss falls on the landlords' claims first, then the households'; merchants borrow before plant; debts are struck out, never holes; the first build has no owner's third. The first build is `banks`, part-way, in the consolidated branch.
3. **People in groups.** [pops.md](../designs/pops.md) is on main. `pops-room` (kinds of household as a list, a wage for each kind of work) is part-way and would not merge.
4. **Government.** Nothing new begun ([politics.md](../designs/politics.md)).
5. **The rest of matter.** Nothing begun.
6. **A market that can say "short".** Two designs side by side, to be chosen by reading: `order-book` and `scarce-price`. Neither merged.

## What two days of running it showed

Claude's view, for the review of how we work.

- **The month is one place.** Of forty-two branches from two days, sixteen merge on top of each other. Of the twenty-six that do not, nine meet in `state_file.rs` (every piece raises the save's layout number and adds to one list of fields), eight in `econ.rs`, seven in `line.rs`, six in `line/sweep.rs`. Two builders wrote scripts to redo their own merges.
- **Landing cost an hour.** The gate's whole set ran 83 minutes and held a lock, so pieces were gathered into trains, and a train needed a conductor for an hour or two to merge and prove it before the gate proved it again. Since 22 December the plain gate is the quick set and ten years from each start.
- **Proof by played history was the larger cost.** Until the first rule of 22 December, most builder hours went into playing histories and arguing from them.
- **What earned its keep:** a reader before every landing; an adversarial reader on a design before it was built (five real faults in banks in four minutes); proof by exact match for work that should change nothing; a page for each builder that a stranger can go on from; and asking each builder what the code made hard.
- **What did not:** several builders in one part of the month at once; parking a branch, whose base then moves away under it; a manager who relays between sessions and whose own context fills with reports; and the devlog, What's new and the backlog, which meet at every merge (keeping both sides by rule, as the consolidated branch does, would end that).
- **Stopped helpers leave programs behind.** Look for them by where their program lies, not by who started them.
- **Claude's own slips:** named a train 0.11 against Stella's word; passed on one trial's result as more than it was and had to take it back; told her of hardware errors before anyone had read which device they named.

## On starting over

Stella is weighing a rebuild from plain design pages and asked for it to be pondered well. Claude's view, which the other session she asked came to as well: rebuild the month, not the project. The planet, matter, the drawing and the window are not what fights back, and the window reads the game through a record of 22 types, so a new month that fills the same record could drive the window that exists. One limit, counted after that view was first given: the record keeps the land by year and by cell, and about a hundred of the window's 140 files name cells. So it holds only while a new month still fills the same grid; if the grid goes, much of the window changes with it. The rebuild and the grid are both undecided. Settle it by one bounded trial, a second month built beside the first, and not by argument. It is hers to decide.

## Doubts

- **A test build lost the graphics device twice** in long games (game years 1955 and 1961), on `view-smooth-3`. Nobody knows whether main or the released 0.10.0 does the same: the check was stopped before it ran.
- **The dropped assembly hours** above: unconfirmed.
- **Clay.** With carriage at an honest price, the guard that holds a dug good's price at forty times its base lets no clay pit open for a century on one planet, so no brick, furnace or canal (`steep-1`).
- **`.gitattributes` on the consolidated branch** keeps both sides of every page under `docs`. Take those lines out before that branch goes anywhere.
- **The consolidated branch and the unlanded branches are on one machine only**, with one backup file beside the older archive.

## Only on that machine

Outside the repository's tracked files, in `.claude/night/`: the manager's running notes (`manager-state.md`, newest block at the top), each builder's own page (`briefs/road/*-state.md`, most with a section "What the code made hard"), the reviews (`reviews/`, the adversarial one of banks among them), and the record of the consolidation. The other session's set of plain design pages for a rebuild from nothing is whole, on the local branch `from-scratch` (folder `from-scratch/`: a README, 21 pages and 14 pictures). It is not pushed and not landed: it is Stella's to hand on, and not for main until she says.
