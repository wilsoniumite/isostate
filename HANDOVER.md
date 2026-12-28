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

**The scripts that carry the work** are in `tools/`, each with a line at its head that says what it does. Everything they write goes under `ISO_WORK` (`D:/WS/isostate-work` if nothing is
said), a folder for each program that is proven: `proofs/NAME/`. The older ones and all their printouts still lie in `D:/WS/isostate-work/scratch/manager/`.

| Script | What for |
|---|---|
| `under_way.sh` | every copy, its branch, how far it is from `main`, when it was last touched: ask it and no page |
| `ready.sh` | commits builders have proven alone and tagged `ready/PIECE-N`; look at every merge and take them within hours |
| `prove.sh NAME BEFORE` | what every merge that changes the country goes through: builds the copy it lies in, all smoke tests, six lives, one table before and after by the goals, then guards, then the health of the program. Ten minutes. `--weigh` for a rule of the economy, `--version` before one goes out, `--alike` for what should change nothing |
| `alike.sh OLD NEW` | for what should change no history: the same to the bit, the same as far as anything is told, or another from which month on. Eight countries, two of them grown old; some five minutes |
| `lives.sh PROGRAM YEARS COUNTRY ...` | lives whatever you like side by side (`5`, `7:2`, `c`, `5s`, `7n`, `7@1900`, `h`); `later.sh` and `newland.sh` are lists of such |
| `beside.py NAME BEFORE`, `weigh.py COUNTRY LUCKS BEFORE NAME` | the same table for any two programs; and several kinds of luck, with whether a difference is more than luck. Hold a change against the program it goes into |
| `night.sh [HOURS]` | when nobody builds at night: seven countries live as long as it allows, and one page of forty lines comes of it, `proofs/night/DATE/night.md`. **Read it first in the morning.** What goes wrong in a long game takes decades, and nothing that a merge passes lives longer than five years. It holds up no merge |
| `keep.py`, `number_treaties.py` | what a workflow handed in, printed or kept in `.claude/reports/`; numbers for new treaties and `world::FORM` |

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

## What is under way

`under_way.sh` says which copies there are and how far each is; the rows at the head of the last look in `ROADMAP.md` say what each is for, and `.claude/workflows/missing-pieces.js` has every brief. Each piece runs as
a workflow of its own: a builder, then a second pair of eyes that tries to refute the report and mends. A finished branch is merged at once: `git merge piece/NAME` in the merge copy, clashes settled (look for markers with `git grep`
before you commit), the report kept, treaties numbered, `tools/prove.sh`, then `git merge --ff-only merge-1` in the main folder and a push. `look/fifty-*` are four investigators of why a head makes no more after fifty years, and a judge:
their branches are not merged, their brief is.

**State of 26 December, afternoon.** 0.17.1 is out: merchants and farmers go by what those pay who use a thing in the end (`no_echo.md`), cabbage by the pound, railways that buy coal, students who eat. Before it 0.17.0 (the screens speak economics, made by Stella and another session, `language_and_screens.md`; whatever you write for the player keeps to the words of design page 18), 0.16.2 (prices that
no longer run away and handcarts, `mad_prices.md`), 0.16.1 (the page of figures) and 0.16.0 (matter that is never lost, menders who are masters, coin that goes to banks), all without a second reader, at Stella's wish. The week's usage stood at 98 in 100, renewed on 31 December; Stella expects some on Sunday, 27 December. **No builder is at work.**
**What waits outside `main`, and is the first thing to take up: `piece/as-many-as-eat`** (e49b84877; own_measure, the main of two in the afternoon and the builder's mends in one branch; `as_many_as_eat.md`, read all of it). People measured by their own country: from 1750 a fifth fewer deaths, less than half the hunger and an eighth more works over fifteen countries. Three things hold it back:
(1) the smoke test on railways fails there (four long lines are finished and hardly used, at tolls dearer than a stone road: begin with `judge_tolls` in `building/links.rs`); (2) planet 3 from 1900 has 112,000 of 1.05 million hungry at the end of its *second* year, where `main` has 4,000 to 23,000: carriers had lost half their engines, ships and carts by then, and freight cost five to twenty times as much (nobody makes them, G3; ask also what farmers sowed that
autumn); (3) planet 7 from 1990 has 14,000 hungry, most likely its students. Its mends for coal, lodes and students are in `main` already as commits of their own; expect small clashes there and take the branch's side. Then: why prices rise tenfold in twenty-five years on planet 5 even without the bubbles (silver? head of `OPEN.md`), works of a later year, of which a quarter goes in five years (G3), what the banks do over decades (ten countries to 1780 lie in `scratch/manager/night`; many banks break on loans to
merchants), a field that is let again every week (`nothing_stuck.md`), towns that hardly grow (G9), a game that says what goes wrong (G13), `true_sums` (G8), row 0g, the worlds to try things on, `pages_sorted` (G7), and the great looking-around (G11) before Stella's big playtest. She plays the newest version herself: write what she says into `.claude/reports/`.

A copy whose branch is not in `main` holds work: look at `git log main..BRANCH` before removing one.

## The order

Stella, 24 December: hunger and merchants "after those are like properly investigated and built and in"; the systems she talked about (judgements, who hears whom, storing, hope and fear, bold founders) "should take priority, really."
All of these are in since 25 December, noon. What comes next is in the table G1 to G8 at the head of the zoom-outs in `ROADMAP.md`. As many at a time as the processors carry and the files allow; usage is no reason to start fewer (Stella, 24
December: "don't pace yourself at all on this. Go full speed", and wind down only from about 90 in 100). Whoever merges gives treaties their numbers and raises `world::FORM` for each branch that changes what is kept.

## Versions

**0.17.1** (tag `v0.17.1`, 26 December, afternoon) is the newest: the rye bubble. Before it 0.17.0 (tag `v0.17.0`, commit `1aa00446`: the screens speak economics), 0.16.2 (tag `v0.16.2`, commit `41544a92`: prices that do not run away), 0.16.1 (tag `v0.16.1`, commit `f3c42e81`: the country in figures), 0.16.0 (tag `v0.16.0`, commit `d86997a8`: matter is never lost) and **0.15.0** (tag `v0.15.0`, commit `535b8bc0`, 25 December, late in the evening): most people get enough to eat, and new land can be played. **0.14.0** (tag `v0.14.0`, commit `a20ead8f`, that afternoon): masters in their own shops, and towns that keep their people. 0.13.0 (tag `v0.13.0`, commit `c036c418`, that morning) was the first in which people really eat, and the first for Mac and Linux as well. No person has played the Mac or the Linux one: say so where they are offered.
Pushing `main` and putting out versions needs no asking (Stella, 24 December: "The general rule for basically everything is that if I don't like something, I'll tell you, but otherwise, I trust you."); no commit that is on GitHub is
rewritten, and nothing there is deleted.

How one is made: notes in `packing/notes-X.md`, the page of what is new (`screens/pages/whats_new.rs`, `words/en/screens.toml`), the version in `Cargo.toml` and `Cargo.lock`, `README.md` ("How it stands", written anew from that day's
runs), a walk through the first minutes (`iso-run view --page start --script crates/app/looks/first_minutes.txt`), `prove.sh`; then `gh release create TAG --draft --prerelease --notes-file ...` and
`gh workflow run pack.yml -f release=TAG`: it builds and tries all three and hangs the archives on the draft only if every test passed; then `gh release edit TAG --draft=false`. Later starts are lived before every version and
before every merge that touches the first day or a purse: 0.12.0 passed every smoke test and starved a country of 1900. The Linux archive is four times the size of the Windows one; look why.

## What has surprised us

- Windows Defender once took a fresh build of ours for a trojan (a false alarm; Stella chose quarantine). Never restore what it put away, add exceptions or change its settings: that is hers. If a build vanishes or a run ends without a
  word, look for its log ids 1116 and 1117 first.
- A figure measured on a branch does not hold for `main`: write figures in `ROADMAP.md` from the merged program, with the commit beside them.
- One run is no proof. A country's hunger swings twofold with the luck: weigh six lucks of both programs (`weigh.py`) before you believe a difference, or call it a fault. The cool country (`c`) shows every small change most.
- Two pieces that are right by themselves can make a fault together. After joining large ones walk through the first minutes (`first_minutes.txt`) and look at the pictures.
