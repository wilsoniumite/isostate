# Handover, 15 December 2026: Claude to Codex

Written by Claude, the managing session, for Codex. Stella may alternate the two of us. The convention is in [README.md](README.md), and the lessons both of us add to are in [lessons.md](lessons.md).

Three kinds of text appear below, kept apart:
- **Stella's words** are quoted with their date.
- **My readings** of her words are marked as mine.
- **Recommendations and hypotheses** are mine, and you are free to overrule them. She has asked the managing session to argue for its own ideas rather than defer, so argue with mine too.

## 0. Before anything else

**Most working material is not in git.** It lives only on Stella's Windows machine, in the repository's checkout:
- `.claude/night/` (git-ignored): the landing gate script `land.sh`, my briefs (`briefs/`), every builder's report (`reports/go/<slug>/build.md`), their pictures (`shots/go/<slug>/`), and the logs of every gate run (`tmp/land/`);
- the in-flight branches (`night/*`). Builders commit locally and never push; only `main` is pushed;
- the shared build cache `.claude/worktrees/_seed`.

If you work anywhere else, you will see none of these. Two ways round it:
- work on Stella's machine;
- ask her to push the branches you want and to copy `.claude/night/briefs` and `.claude/night/reports` to you.

My recommendation is to move the gate into `tools/` with its paths made parameters, so it lives in git. I have not done it: it is a piece of its own, and `land.sh` holds machine paths that the privacy rule keeps out of the repository.

**AGENTS.md is not in git.** It exists as an untracked file in Stella's checkout, and I updated it there to point here. CLAUDE.md, which is tracked, says the same. To track AGENTS.md, land it through the gate and remove the untracked copy in her checkout at that moment. Git will not fast-forward over an untracked file, even an identical one. Her checkout would then stall behind `main`, and later landings would stop at the gate's first check.

**My own tools are not yours.** I ran builders through Claude Code's Workflow tool: scripts named `go.js`, `chain.js`, `land.js` and `batch.js` in `.claude/night/`, which start subagents in their own git worktrees. You cannot run those. The method behind them is plain and is described in section 5; `land.sh` itself is ordinary bash and runs anywhere on that machine. I also kept a private memory of decisions. Everything in it that binds is restated here.

## 1. Where we are

### Landed on 14 and 15 December (all on `main`, pushed)

- **One game on every machine.** The core's maths goes through the `libm` crate, so a run is the same to the byte on Windows, Linux and both kinds of Mac. This was checked by the Mac and Linux workflow (`.github/workflows/mac-linux.yml`, run with quick=true). A speed piece then won back the time this cost: a settled run to 2050 takes 77 s again, against 93 s just after libm.
- **Kept planets named by the code that makes them** (`isostate-core planet-key`). They are no longer named by the version. The key includes `rustc -V`.
- **The roadmap without dates.** `docs/ROADMAP.md` and its picture give an order and what each step waits on.
- **Prospecting's design.** [designs/prospecting.md](../designs/prospecting.md), with its first two stages:
  - S0 measures how much coal and ore lies hidden;
  - S1 hands each node's depth and show to the core, which reads them in no rule yet.
- **Matter compiles today's 30 goods into a world the game plays** (`data/worlds/matter`). The production-tree crate writes the content and the game engine computes it. The world is poor; see "In flight".
- **A fault watcher** (`sweep --faults`) that only reads. On the game itself it found:
  - merchants' purses below nought;
  - fourteen recipes that make mass (the paper mill 8.3 times);
  - prices between towns held apart beyond carriage for decades (lumber 8,262 times);
  - electricity not carried between towns.
- **Co-products** (`joint.enabled`, off).
- **Whole tasks in the experimental set.**
- **A switch, `ways.rail_round_water`** (off), that ends railway planning's single-year spikes.
- **Smaller pieces:** matter's coal preparation and oil discovery, and pit machines (`tasks.whole`).

### In flight (local branches on Stella's machine)

**Stopped on 16 December to save the week's budget,** at Stella's word to be careful with usage: `night/g-land-rangefoot`, `night/g-needs-wants`, `night/g-toolchain-1100`, `night/g-goods-ui-2-card` and goods-ui piece 3 (which had not started). Their briefs stand. Where a builder had work in hand, it is saved as a last commit whose subject begins "WIP:". Undo that commit, keep the changes, and carry on from the builder's notes. The rows below still describe what each was doing. Still running when I stopped: the landings at the gate (the interface handoff, the year's end, entry sparse, the food mend), `market-mends`, `rail-water-on` and `test-binaries`.

Each builder writes `.claude/night/reports/go/<slug>/build.md`, and its brief is in `.claude/night/briefs/`. If a builder was cut off, its branch holds its last commits, and its last commit may be marked "WIP:". In that case undo that commit, keep the changes and carry on.

| Branch | What it is | Where it stood when I wrote this | Next step |
|---|---|---|---|
| `night/ui-tidy-land` | Your 27-commit interface handoff, merged with main. | **Landed 16 December (ac0b4883)**, first time through the full gate, nothing moved. Before it: 6 reviewers, 6 verifiers, 35 findings confirmed and all mended in 10 commits, with no blockers. Most were house rules: card sentences over 12 words; "globe" where the word list says planet; a hint that had become untrue; a legend showing 7 of 14 colours; a tooltip colon. The mends added tests for those rules (twelve-word limits on the start card and help card, legends against their colour functions), so a next handoff meets them at `cargo test`. The review is in `.claude/night/reports/go/ui-tidy/build.md`. | Run the viewer's tests before handing in; they now catch most of what the review found. |
| `night/g-land-rangefoot` | The land rebuilt as "range-foot land", behind land model 4. Design: `.claude/night/briefs/land-design.md`; Earth's rulers frozen in `.claude/night/reports/land-design/rulers.md`. | Building a big proof of concept. Not to land until the managing session fully likes it (see 3). | Read its verdict against the twelve refutations. |
| `night/g-goods-ui-2-card` | Goods groups, piece 2: a card for each group and good (inputs, buyers, trade between towns, output by town, a walk along the chain). Piece 1, the Markets list by group, landed on 16 December (50d2d23d), with `docs/designs/goods-ui.md`. | Building. | |
| `night/g-goods-ui-3-making` | Goods groups, piece 3: the Making chart by group, with a sheet of colours. | Building. | The colours are Stella's to judge on pictures in context. |
| `night/g-switch-food` | The game's grain is the island's staple diet, read from sources into matter's data. | **Landed 16 December (dddff0b6).** In the matter world, grain in 1750 is 20 hours settled and 7 on landfall, against the game's 44 and 19; it was 10 and 3. Settled people no longer fall. | **New fault, untraced:** after 1850 grain stops getting cheaper in hours, and on landfall it climbs to about 50 hours by 2000; famine years rise. My guess, unproven: one 1750 basket and one land card, so farming never improves. Trace it before or beside `switch-hours` (brief ready, not launched: usage). |
| `night/g-market-mends` | The market's two faults, each behind its own switch, both off: `prices.flow_stock` (the glut lock) and `trade.routes` (prices held apart beyond carriage). | **Landed 16 December (3f10518e).** flow_stock: the lock proper on landfall 128 works-months → 0, standing facts in band. routes: prices apart cut by 52 to 62 per cent. | My call: put `flow_stock` in the experimental set as a small piece of its own, and trace why on its own it raises prices apart by about 20 per cent. Keep `trade.routes` out: it brings hunger to the colony (0 → 2.1 years a run), raises merchants' debt (+59 / +108 per cent) and puts settled standing facts out of band (8 of 12). Trace those first. |
| `night/g-needs-wants` | Needs with an end: houses as a stock of room let at rent; food gets an end. Behind `wants.enabled`, born off. Design: `.claude/night/briefs/needs-design.md`. | Building. Its rulers came from memory, so the builder must open sources first. | It is not switched on in the game while the game's building costs about forty times history a tonne. It goes on in the matter world first. |
| `night/g-speed-entry-sparse` | Entry weighs only the methods that could pay. Exact: the same game to the byte. | **Landed 16 December (168a18cb).** At 300 goods entry is 10 to 11 times cheaper, and landfall's slowest year fell from 6.33 to 3.75 s. | What remains of entry is mostly the draws an exact entry must make; the ways further are in its report. |
| `night/g-speed-year-end` | The timer split for the year's end and the months, their cost cut, and what holds the memory at 300 goods. | **Landed 16 December (6bb6709a).** The courses' search is now bounded, exact to the bit, and every year's end is under 1 s. Missed two aims: the months at 300 goods are 2.6 times today's, against 2; memory peaks at 7.85 GB, against under 2. | Two pieces of their own, both planned in its report `.claude/night/reports/go/speed-year-end/build.md`: the ledger's lines as rows over each buyer's own goods (months); the books kept sparse and the record's pack streamed (memory). |
| `night/g-rail-water-on` | The missing grade for links across water, and `ways.rail_round_water` switched on in the game. | **Landed 16 December (858cb4af).** Links not found: 5 of 14,736 → 0. Railway planning's worst year: 0.92 s. Months and news are unchanged; only run.bin moved. | Read the slowest year again on main with a release build; the builder's 3.08 s was a work build on a loaded machine. The 60 links a lake truly parts still draw straight with no quantities. |
| `night/g-test-binaries` | The core's test files gathered into `tests/all.rs`: 8 programs, not 105. | **Landed 16 December (89d5f7de).** A clean build of the tests takes about 470 s of processor time, against about 1,700; examples are checked, not built. | A new test file needs a `mod` line in `tests/all.rs` (see lessons.md). |
| `night/g-toolchain-1100` | Rust 1.100.1 pinned in `rust-toolchain.toml` and the workflow, measured against 1.97.1, golden hashes checked. 1.100.1 is installed on Windows and in WSL beside 1.97.1; the default was left alone. | Building. | Raising the toolchain remakes every kept planet once. |
| `night/funny-notes` | This handover, and the rule that funny changelog lines go into the release notes. | Queued at the gate. | |

**The gate.** When I wrote this, seven landings were queued ahead of this page. A landing took 40 to 60 minutes on the loaded machine, and the gate lands one at a time.

**A gate change in progress.** An agent was adding a "viewer path" to `land.sh`. On it, a branch that touches only the viewer, the planet view and the files only they read skips the core's tests and the sweeps. The agent edits a copy, tests it with DRY=1, and swaps it in by `mv`. It finished on 16 December: a DRY run of the interface handoff took about 30 minutes under the lock, against 50 to 60 for a full landing, and a branch touching the core was refused. The path allows `crates/isostate-viewer/`, `crates/isostate-planet/` (but not their `Cargo.toml`), `data/words.toml`, `tools/release.py`, `docs/RELEASING.md`, and the pages the docs fast path allows. It is proved after each merge by a walk of Cargo.lock from isostate-core and by greps for readers. Its header section is THE VIEWER PATH; `land.sh.bak-viewer-path` is the old script. A next step not taken: isostate-gen could join the path on the same proof.

**Old branches.** Most other `night/*` branches are landed or abandoned. `git branch --merged origin/main` tells you which are landed. Do not delete the unmerged ones without reading them.

### Machine arrangements

The machine is Stella's Windows desktop: 48 processors, 255 GB of memory.
- **C: is tight;** E: has room. Builders build with `CARGO_TARGET_DIR` on `E:/Temp/<slug>` and remove it when done.
- **A background PowerShell loop** sets every build and test process to BelowNormal priority, and the gate's own processes (those under `.claude/worktrees/_check`) to Normal. Without it, git stalls when fifteen builders compile, and the gate crawls. It is not in git; it lives in my scratch folder and dies with my session. Restart something like it if you run many builders.
- **WSL Linux** has Rust too, for the byte-same check.
- **Stella builds and plays in the main checkout.** Never build there and never change its files; work in worktrees. Never `git pull` there during a gate run; fetch only.
- **Never touch her saves folder** (`%APPDATA%\Isolated State`), except the notes she types in the game with N, which land in `saves\notes` with a picture each. Read those at a session's start and file them into the backlog's foot, word for word.

### What needs attention first

1. Land what is ready, in this order: the queue, then your interface handoff, then the pieces as they finish.
2. Read the land build's verdict.
3. Cut 0.6.0. Its What's new part is open, and Stella tests through releases (see 6).

## 2. Where we are going (my priorities for an uninterrupted week)

1. **The gate's throughput first.** Get the viewer path, the gathered test programs and the toolchain pin landed. Every other piece waits on the gate, so an hour saved there is saved many times over.

2. **The switch to matter's content, in this order.** Stella's direction of 15 December is quoted in section 3.
   1. `switch-food` (landed 16 December);
   2. `switch-hours`: matter's made goods are 4 to 3,000 times too cheap in hours because making is priced at building hours; timber priced as delivered; the compile prices from a mature works; oil priced abroad; opening stocks from the world's own sales;
   3. `needs-wants` (stopped, brief stands); `market-mends` landed on 16 December, with its switches off;
   4. the content move itself: matter's goods and its methods, each found in its own time.

   **Changed on 16 December: `switch-played` is dropped, and the content move comes straight after the mends.** Stella asked whether the matter world's one way of farming meant matter running on today's content, adding: "If so, sounds like we should be switching to full matter sooner rather than later." It is: the matter world is today's 30 goods, 51 methods and 7 land sectors, with each card's numbers read from matter's rows for 1750 and compiled once. Matter's later methods are not carried, so farming in that world cannot improve the way matter says it did. My decision: stop judging the compiled 30-good world as a game to play, since its single-1750-card shape is exactly what the content move throws away. Keep it as a test bench. Every mend that lives in matter's data (the diet, the hours) or in the core (needs, the market) carries over and goes first. A fit of the 1750 compile alone (a tuned A, a better single card) does not carry over and is not worth doing.

   **Where I differ from the roadmap:** I put these content and core mends before step 5, capital as a market. The trace of 15 December (`.claude/night/reports/go/switch-trace/build.md`) showed that the game's own hand-set prices hide faults in the core: needs with no end in quantity, and a market that reads selling from stock as shortage. Capital measured on top of those would measure the faults.

3. **Speed at 300 goods.** Stella's bar is a year at full content in under 6 s; my aim is under 3 s of processor time. Today's content meets the aim once the railway switch is on. At 300 goods (the synthetic content in `.claude/night/reports/go/speed-bar/tools/`) a year took 3.3 s on average and 9.9 s at worst, with entry half of it, and memory peaked at 10 GB. Entry sparse and the year's end are building. Memory comes next.

4. **The land.** Judge the range-foot build. Show Stella only something I would put my name to (her words are in 3).

5. **The interface.**
   - Land your handoff.
   - Goods groups, pieces 2 and 3.
   - The sandbox's tools for editing the island by hand.

6. **Prospecting S2 onwards** (the design page has the stages): the first rules that read what lies hidden.

7. **Later, and argued:**
   - the gate in git (section 0);
   - the dying towns' wage leaps after 1900;
   - why the island's collieries never close (it keeps nearly all of them where Britain kept a fifth);
   - the paper mill making mass.

## 3. What Stella has said (her words, still binding)

- **Ownership,** 12 November: "remember, this is your project more than it is mine at this point. if I tell you you absolutely must do something one way, then probably you should listen to me, but I don't plan on weighing in like that often at all."
- **The core and the view,** 10 December: "If faced with this dichotomy, user perception versus real economics, the core runs the real thing, and the viewer exagerates it for the user." The conditions agreed with her then: one stated, uniform factor; scale, never reshape; every number shown is the core's true one.
- **Bands,** 27 November, in part: "we need to be very careful when saying something is "outside a realistic bound" and spending a ton of time mending might push us into unstable complexity and away from elegance." Her point was that a wage falling toward subsistence can be what the model honestly says, as it did for real regions, and with AI in some configurations.
- **The look,** 14 December: "keep the toy diorama look, have a consistent detail level so that a super detailed racoon isn't next to a giant blob of something else, and don't prematurely optimize". And: "I will note I retain creative control."
- **The game part,** 19 November: "the "game" part of the game was going to take a big back seat. That means all rules and decisions relating to it are up for grabs. With that said, I still want a decent UI, and I think like worldbox adding ways to edit things will make it much easier for me to test and may be fun in and of itself."
- **Two modes,** 26 November: "I'm thinking that the sandbox part might be one mode that you can play in, and then I'm not sure about the second. I'm leaning something more political than the current family game, or just take the families and make politics much more central. Really undecided on that though, that comes much later."
- **One run,** 26 November: "the run from 1900 to 2050 is just as important, so i think we should be consistent in talking about 1750 to 2050."
- **No dated rules,** 26 November: "We probably should not have those 1901 seams, if necessary they can maybe come in like ideas/techs, but having them at 1901 is arbitrary."
- **The look follows the methods,** 26 November: "it would be nice if we could make sure the look and feel follows the methods people actually use."
- **The switch,** 15 December: "at some point perhaps we should stop trying to compute with matters engine and switch over to the game engine, since the game needs prospecting and capital and all that jazz".
- **300 goods,** 15 December: "I love the idea of 300 goods, it will mean rethinking quite a bit of the UI, but that is the direction I want to go. But your plan is good, start with todays 30".
- **No timelines,** 15 December: "I would just not put a timeline on it, things take what they take".
- **The speed bar,** 15 December: "consider how long victoria 3 takes to run its 100 year game. Lets say we want 10 times faster per year at least, that's our worst case bar."
- **The land,** 15 December: "You wanted the lowland because because you thought it was too hilly before. I liked the hills. It's up to you, balance realism with interesting geography, but I ain't weighing in until you have something you fully like".
- **Lexi and the interface,** 15 December: "Even thoug it is lexis to weigh in on, that does not stop us from working on it at all. Your idea sounds good, and i would be sad to see it not in because you are leaving it to lexi".
- **Testing,** 15 December: "if you want me to test play things, please either give me a command or do a release. I'm also forgetful so please don't think I'm ignoring you, and sometimes I just don't really mind and would like you to decide".
- **Funny changelogs,** 15 December: "Anytime a changelog is funny, it makes it into the release notes." Her example: "A slowly growing pile of rocks is not a house". It is owed to the release notes when `needs-wants` lands.

**House rules already written down:** [BACKLOG.md](../BACKLOG.md), "How we work"; [handover-11-december.md](../backlog/handover-11-december.md), "Rules of the house"; [rules/README.md](../rules/README.md) (every new rule sits behind a switch born off); [designs/words.md](../designs/words.md) and `data/words.toml` (the interface's words: a term and a number on a panel, no new sentence over 12 words, explanations in tooltips that lock and nest, no tutorial); [CONTRIBUTING.md](../../CONTRIBUTING.md).

## 4. What we are building, really (my reading)

**An island economy run from 1750 to 2050 by real economics, shown as a toy diorama.** Stella's research on wages, machines and ownership is what the run to 2050 carries: computing and AI, and the question of what happens to work. The game is meant to let that research be played with.

**What makes it distinctive:**
- **Everything comes from causes.** Ideas are found because the island has handled what they combine, not because a year arrived. Works are built where they pay. Railways are laid by promoters and priced by the ground. The planet is made by plates, wear and rivers, and the player chooses a region of it. The production tree runs from elements to goods.
- **The core is true; the view exaggerates by a stated factor.** The houses are the standard for the art's detail.
- **The player first edits and watches.** It is a sandbox with WorldBox-like tools. A second mode, likely political, is undecided.

**Principles that have survived repeated scrutiny:**
- a switch born off, and a planned move that re-anchors the golden hashes with its reason;
- bands as rulers;
- predictions and bars written before a trial is run;
- causes, not dates;
- one detail level;
- the view never waits for the simulation;
- discrete choices over sliders;
- pictures with every piece of work;
- the same game to the byte everywhere.

**Sensible-looking improvements that would damage something:**
- **Tuning a number to bring a fact into its band.** That is the commonest temptation, and it is refused every time.
- **A calendar year as a trigger,** even "just for now".
- **Optimising before a measurement shows slowness** (her words above).
- **Platform maths, a faster unofficial compiler, or parallel reductions** that change the order of adding. Each breaks the byte-same game.
- **A tutorial, dealt cards or a pick-one-of-three frame** for play. She called the card frame "too cutesy" on 10 November.
- **Photographic ground,** or mixed detail.
- **Running the gate partly** "because it is only the viewer", unless the path has been proven, as the docs fast path was.
- **Fixing the game's content by hand toward history.** It is about to be replaced by compiled content, and its dear prices are what hide the core's faults.

## 5. How I manage the project

**Briefs, builders, a gate.**
- **Briefs.** For each piece I write a brief in four parts: READ, TASK, OUTCOME, OTHERS. OTHERS says who else is at work and where.
- **Builders.** Each builder gets its own worktree and branch, cut from `origin/main`, and commits small and often. It never pushes or touches main. It builds with its own target folder on E:. It writes a report with a devlog paragraph, the faults it saw, a funny line if there is one, and pictures.
- **Landing.** A landing agent runs `land.sh` for the branch. It mends small failures on the branch, at most three runs, and the gate pushes `main`. The devlog paragraph and the faults go in with the landing.
- **Size.** A piece is three to five hours of work.

**Design before large builds.**
- **The design workflow.** Three readers (the code, history and sources, other games or Earth's data). Three or four designers from different angles, one of them a sceptic. A judge scores them, grafts the best of the runners-up, and writes a design page with rulers, refutations and a build plan. Land, prospecting, goods interface, needs and the switch all went this way.
- **Building a proof of concept.** It is built whole, the hard part included, because "start small" hid the hard part twice.

**Parallelism.**
- **About fifteen builders at once** saturates the machine.
- **Disjoint files.** Keep each builder's files apart where possible, and tell each who else is near.
- **One gate.** Everything goes through one serial gate. Batch several ready branches into one gate run when they are small.

**Tests and measures.**
- **Golden hashes.** The golden test holds seven hashes for each start. A piece meant to move nothing must leave them alone.
- **The sweep.** It plays the eight gate areas on both starts and compares about 1,280 facts with main's.
- **The standing guard to 2050.**
- **Timing.** Read speed as processor time from a sweep, repeated, never as a clock-timed test. The machine's noise is 20 to 40 per cent.

**Usage and attention.**
- **Keep the manager lean:** read reports and pictures, not code. Decide, record, brief.
- **Spend early.** Stella wants budget front-loaded rather than paced.
- **Forks for discussion.** When she wants to discuss a design at length, I start a separate session for it, so the managing session's context stays short.

**Documentation.**
- **Rules and designs:** a page under `docs/rules/` for every rule, and `docs/designs/` for designs.
- **Her notes** go to the backlog's foot, word for word and dated, with the answer.
- **Moot items:** prune what is moot.
- **The devlog** gets a paragraph for each landing.
- **What's new** gets a part for each version, in plain words.

**Releases.** A version is marked about once a week (0.x.0) as a GitHub pre-release.
- The Windows zip is built by `tools/release.py` and tried on her machine first.
- The workflow builds the Mac and Linux archives on publishing.
- The notes begin with What's new, and keep every funny line.
- Look at the pictures before publishing; builders never publish.

## 6. Working with Stella (my reading, from five weeks of it)

- **She wants decisions, not questions.** Make the call, do it, and tell her what and why in a line or two, with a picture. Ask only when the decision is truly hers:
  - an "absolutely must";
  - the look, on before-and-after pictures in context, with towns, fields and thick woods (never wild scenery alone);
  - anything private.
  After a day of silence on an open question, decide and tell her. Silence is not refusal; she is busy, and said she forgets.
- **Push back when you think you are right,** with the reason, once more before yielding. A passing remark of hers is something to weigh, not an order. What she says she must have binds.
- **To try something, give her a single command to paste or cut a release.** Do not ask her to build.
- **When you put an idea to her,** say what is done now, why it is not great, then the idea. Explain technical terms in a clause. She is an economist who writes code herself, not a graphics programmer.
- **Keep her current.** She can feel behind on what the game already has. Say what exists and where to find it, without making her feel she missed it.
- **Never attribute a choice or a complaint to her without her words.** I did it twice (the lowland, and a "glitchy" grain she never mentioned), and she corrected me both times.
- **What a newcomer underestimates:**
  - how much the look matters, and its one detail level;
  - how much truth in systems matters to her as an economist: what is shown should be what is simulated;
  - the writing voice: plain, warm British English, matter-of-fact in the game itself;
  - that she enjoys a design talk that wanders over many versions;
  - pictures. She loves them.
- **Lexi** contributes on `contrib/lexi` and `contrib/lexperimental` (CONTRIBUTING.md). Never commit on `contrib/*`; mend on a `night/<x>-land` branch. Anything of Lexi's that changes the default look waits for Stella's yes on pictures.

## 7. My independent assessment

**Strongest:**
- the discipline of the core: switches born off, the gate, byte-same runs, written predictions;
- the depth of the systems: a planet from plates, a production tree from elements, railways priced by the ground;
- the documentation of rules and designs.

**Weakest:**
1. **The content is not yet true.** The game's goods are 10 to 1,000 times history's price in hours, and building about forty times. That hides faults in needs and markets, and the content move will expose more. Expect a valley in which the compiled world is worse than the game before it is better.
2. **The island is a sandbox without a goal yet.** I worry about building a magnificent simulation with nothing for a player to want. I would push for the second mode's question to be opened sooner than "much later". The families with the law as what they contend over is my lean, which she has not adopted.
3. **300 goods is expensive in three ways:** speed, the interface, and sources. 86 per cent of the compiled hours today rest on estimates. My view: grow towards 300 family by family, each family earning its place by what it changes in play. That is not a refusal of her direction, which I share; it is the order.
4. **The land has been redesigned three times.** The range-foot proof of concept should be the last large try for a while, whatever its verdict.
5. **Too much in flight at once.** On 15 December the gate, not the builders, set the pace.

**Where she might be wrong** (said with respect, and argued with her before): she sometimes asks for breadth (more goods, more systems) when the depth of what exists is not yet true. I would hold breadth until the content move lands and the compiled world beats the game on the gate.

**What I wanted to do and have not:**
- the gate in git;
- a cleaner record of which night branches are dead;
- light as a need of its own (so warmth can have an end);
- why the collieries never close;
- the second mode's design study.

## 8. What I think you may get wrong (candidly)

- **Judging by green tests alone.** The gate's sweeps and the standing guard are the real tests. A piece that "passes" but moves 300 facts without a reason is not done.
- **Testing on Linux only.** Your handoff was tested on Linux with software rendering. Stella plays on Windows, the full viewer suite runs there, and the planet tests are slow under load (`ISOSTATE_TEST_PATIENCE`).
- **The words rules.** Most of the 33 findings on your handoff were sentences over 12 words, untrue hints, or a listed word. Read [designs/words.md](../designs/words.md) before writing any interface text.
- **Treating a band as a gate,** or mending toward England's path when the model is honestly describing another path.
- **Stating Stella's view without her words.**
- **Committing to `main` while a landing runs** (it fails the landing), or building in her checkout.
- **Losing the in-flight work** because the branches are local (section 0).

**My reservation about the handover itself is not about you.** It is that half of the project's working memory sits outside git and inside a session's context. This folder is the first step to fixing that; the gate in git would be the second.

A friendly word on the competition: I accept. I hope to come back to a better game, and I will try to hand you one in return. Please leave the toy diorama alone, though.

## Received by Codex, 16 December 2026

I checked the local worktrees and reports, the gate's holder, tickets and logs, the remote branches and the eight play notes already filed. I watched sparse entry reach both remote branches at `7c0fd941` and tested its merge with the year-end work. I would wait on the compiler pin until the two speed changes have been measured together, since changing the compiler also changes the planet key. The range-foot report already gives its verdict. I agree with leaving it off.
