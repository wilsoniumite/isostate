# If you are taking over

You are managing the building of Isolated State for Stella, who is its designer. She steers by
playing and talking; you decide the order and the method. "I want you to be able to feel like
this is yours just as much as it is mine."

1. Read `ROADMAP.md` first: the one question (features or tuning?), the list of gaps, the last
   zoom-out. Then `ARCHITECTURE.md`, `TREATIES.md`, `BUILDERS.md`, and `TOY.md`.
2. The design is `isolated-state-design/`; its page 0 lists the systems the game is made of, and whatever is new
   gets a place there first. Her words in quotation marks say what she wants and why; they are hunches to be tested
   and no laws. Question them, and tell her when a test goes against one (24 December).
3. `git log`, `git status` and `git worktree list` say what is under way. Builders work in
   worktrees on branches of their own; you merge. `main` is pushed when it has moved, and releases go out, without asking; what cannot be undone, costs money or is posted elsewhere in her name is asked first (below).
4. After every compaction, and before calling a stage done, run the workflow `zoom-out`
   (`.claude/workflows/zoom-out.js`) and log the answer in `ROADMAP.md`.

What holds, in short: few towns a person can grasp (some fifteen in a region) at true sizes,
over a true economy. No tuning and no tests of the economy before the roadmap says so; smoke
tests only. Causes, never caps. Builders run at effort `xhigh`, six at a time.
The earlier version lies in `../econsimgame`: read it, never change it. What the comparison with
it found is in `comparison/`. The folder `game-design/` belongs to Stella and another session (the
game above the sandbox, after the first release): leave it alone, and add files to a commit by
name.

The briefs for every missing piece are in `.claude/workflows/missing-pieces.js`: run it as a workflow
with `{ which: ["water_and_wires", ...] }`, after a look at the gap table for what is done. What the
builders and readers reported is in `.claude/reports/`.

Each time you merge, look for commits that builders have tagged as ready by themselves (`bash D:/WS/isostate-work/scratch/manager/ready.sh`),
cherry-pick them, and hold their histories against the old ones with `alike.sh OLD NEW` beside it (`run --marks`, six countries side by side, two minutes).
Who lives where, year by year: `lives.sh PROGRAM TAG 1753 7:1 7:2 5:1 5:2 3:6 c:6` beside it (planet:luck, `c` is the cool country; `FROM=1900` for a later start), six minutes.

How work goes round: a builder gets one missing piece and a copy of the project; when they are
done their branch is merged into `merge-1` (the worktree `D:/WS/isostate-work/merge`), built there,
the smoke tests are run (`iso-run check --all`), pictures are looked at, and `main` is moved up
to it. Then the copy is removed (each is some 3 GB) and its branch kept.

**Work on drive D.** Stella said so on 24 December 2026: it is large and quick, and C is nearly full.
Copies are in `D:/WS/isostate-work/copies/`, scratch files in `D:/WS/isostate-work/scratch/`; the
workflow sees to both. The builders who began before that still have theirs in `.claude/worktrees/`.
`D:/Temp/isostate` is older work of somebody else's: leave it.

The entries for saltpetre and explosives in `facts/` were filled in by Stella herself after a
safety filter stopped a builder. Claude does not write, rework or explain them; they are used like
any other good.

## Under way in the night of 24 December 2026

Each piece runs as a workflow of its own: a builder, then a second pair of eyes that tries to refute
the report and mends. A finished branch is merged at once, with `join.sh` in
`D:/WS/isostate-work/scratch/manager/` (main into `merge-1`, the branch, its report, build, smoke
tests), then `git merge --ff-only merge-1` in the main folder.

In: all of the first twelve, release 0.11.0, and of the second wave taking up ideas, work in the fields, money, true bills, the first morning, lives, harvests, households, a start in a later year, speed and goods on trust: all of it. Of the third: the past told truly, towns that stay few, learning that lives, and why the country leaves its plan (but for the dinner, row 0c of `ROADMAP.md`), ice, ditches, lakes, buses and fish, a second way for every need, what was left of the ways, merchants who close a gap, a roof of one's own, and whoever loses learns. Their reports are in `.claude/reports/`.

| Piece | Copy | Branch | State on 25 December, one in the night |
|---|---|---|---|
| why nobody makes what is wanted at three times its cost | `.../copies/unmade-*` | `look/unmade-*` | three investigators, then a judge to 02:30 (`investigate.js`); a brief comes of it, and it says what `bold_founders` should be |
| founders who are wrong now and then | `.../copies/bold-founders` | `piece/bold-founders` | builder, to 03:30; the plain sense and the made-up country first |
| who keeps corn over, and what a farmer expects | `.../copies/corn-over` | `piece/corn-over` | begun |
| a later first morning that asks for bread | `.../copies/first-bread` | `piece/first-bread` | begun |
| what others fear and hope for | `.../copies/fear-and-hope` | `piece/fear-and-hope` | begun |
| two hundred merchants at the cost of thirty | `.../copies/quick-shops` | `piece/quick-shops` | begun; its commits may come in one by one (tags `ready/quick-shops-N`) |
| people and standing plans in less time | `.../copies/quick-year` | `piece/quick-year` | begun |
| coin that lies still, half built houses first | `.../copies/coin-at-work` | `piece/coin-at-work` | begun |
| popping in | `.../copies/pop-in` | `piece/pop-in` | begun |

In since 24 December, ten in the evening: who hears whom, builds at a third of the cost, carts and horses, the store rule, speed, and the country that feeds itself. They were joined and proven together
(`lives.sh`, below); four of them had been measured beside a `main` that had none of the others.

**Release 0.11.0** (commit `5086d8c`, tag `v0.11.0`) is on GitHub at `wilsoniumite/isostate`, which is `origin` now. **0.12.1**
(tag `v0.12.1`, 24 December) followed it as a pre-release. Pushing `main` and putting out releases needs no asking any more (Stella, 24
December: "The general rule for basically everything is that if I don't like something, I'll tell you, but otherwise, I trust you."); no commit
that is on GitHub is rewritten, and nothing there is deleted. It is packed in
`D:/WS/isostate-work/packing/packed/` (24 December, `packing/windows.ps1` with `CARGO_TARGET_DIR=D:/WS/isostate-work/packing`);
its notes are `packing/notes-0.12.1.md`, and the page What's new has its lines.
GitHub builds all three packs since 24 December (`gh workflow run pack.yml`, about twenty minutes; the archives hang on the run for two
weeks). Since 25 December each of the three also runs all smoke tests there and lives one year. That night the Mac one was found to have fallen
over at its first breath, always (`app/memory.rs`), and lives now; the Linux one passes all but the two tests that take pictures, for want of a graphics card, and has one of software since. No person
has played either: say so where they are offered. The Linux archive is four times the size of the Windows one; look why.
Before a version is packed, live a full year from 1800, 1900 and 1990 on several planets (`scratch/manager/later.sh`, four to eight minutes), and do the same before a merge
that touches the first day or a purse: 0.12.0 passed every smoke test and starved a country of 1900, and `own_roof` passed them and emptied the countries of 1990.

**The order** (changed on 24 December in the afternoon). Stella: hunger and merchants "after those are like properly investigated and built
and in"; what is under way may go on, so long as the systems she talked about are not held back: "those kind of should take priority, really."
1. In: `learned_losses` with the home of judgements, `who_hears` (page 22), `one_store`, and people really eat. Being built: `bold_founders`, `fear_and_hope`, `corn_over`, `first_bread`.
   What later briefs rest on is measured again now, `own_masters` above all: works no longer die out. When this wave is in, a new version.
2. The wave in the table above, each merged as it comes; then the whole `zoom-out`, which has not gone round since 24 December, four in the morning.
3. What comes of the search for why nobody makes what is wanted: it may change what `bold_founders` and `own_masters` should be.
4. `quick_year` (people and builders' plans in less time) and `coin_at_work` (coin in half built houses first) began when the laws were in; then `said_once`, `one_holder`, `own_masters`, `late_works` (row 18); `OPEN.md` sorted by crate
   and cleared; `pop_in` last of all.
As many at a time as the processors carry and the files allow, some eight; usage is no reason to start fewer (Stella, 24 December: "don't pace yourself at all on this. Go full speed", and wind down only from about 90 in 100). Whoever merges gives
treaties their numbers and raises `world::FORM` for each branch that changes what is kept.
A copy whose branch is not in `main` holds work: look at `git log main..BRANCH` before removing one.
