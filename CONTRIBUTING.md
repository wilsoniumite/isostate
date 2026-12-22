# Working on Isolated State with Stella

Isolated State is Stella's game. `main` is hers, and nothing reaches it except through [the gate](docs/GATE.md). Anyone else who works on the game, by hand or with Claude, works on a branch of their own, and Stella's side takes it in. There are no pull requests.

## What the game is for

Read this before you build anything. It matters more than any rule below. Where an idea pulls against it, say so on your notes page and don't build round it.

- **One question: why is that there?** Nothing on the map is placed by hand. People, shops, merchants and mine owners act on the prices they see, and the farms, towns, works and railways come out of it. The run goes on to 2050 because the game carries the economics of a paper by Johan Båge and Stella on wages, machines and ownership.
- **A world of its own.** The land is a region of a small planet with a history. Real places are rulers to check against. They are not the source of what grows or stands here.
- **Only what the simulation knows is drawn.** Every building, tree, train and animal is drawn by code from the simulation's numbers, and nothing comes from an image generator ([docs/ART.md](docs/ART.md)).
- **Causes, never dates and caps.** A number from history is there to read beside a run.
- **Stella's taste.** A toy diorama with one level of detail. An interface like paper and ink. A term and a number on a panel, explanations in tooltips ([docs/designs/words.md](docs/designs/words.md)). The view never waits for the simulation.

[The road](docs/ROADMAP.md) says what 1.0 is and what comes after it. Living things and their genealogy, the family game and politics come after.

## Who works on it

Contributors so far:

| Who | Branch | Notes page | Since |
|---|---|---|---|
| Lexi (playtesting; the game's surface: interface, words, look; and from 5 December the game part) | `contrib/lexi` | [docs/backlog/from-lexi.md](docs/backlog/from-lexi.md) | 29 November 2026 |
| Lexi's experiments (what is bold or not yet proven, and the game part's prototypes) | `contrib/lexperimental` | [docs/backlog/from-lexperimental.md](docs/backlog/from-lexperimental.md) | 3 December 2026 |

Adding someone means a row here, a branch `contrib/<name>` made from `main`, and a page `docs/backlog/from-<name>.md` like Lexi's. When Stella has words for a contributor, they are on a page `docs/backlog/for-<name>.md`: Lexi's is [docs/backlog/for-lexi.md](docs/backlog/for-lexi.md).

**Lexi's two branches** (Stella's suggestion, 3 December 2026). `contrib/lexi` holds what Stella can always take. `contrib/lexperimental` holds tries that are bold or not yet proven, and from 5 December the game part's prototypes; they wait there until Stella takes them in or not. The experimental branch was made from `contrib/lexi` and takes it in after every change there, never the other way, so it always holds all of `contrib/lexi`, and Lexi plays it. A session on it merges `origin/contrib/lexi` in after `origin/main` at the start. Lexi's notes are filed on `contrib/lexi`, whichever branch builds them. `python tools/contrib.py --base origin/contrib/lexi` lists only what the experimental branch adds.

## The two directions

- **`main` → your branch.** At the start of every session you merge `origin/main` into your branch, so you always build on Stella's latest work and any conflict shows up while it is still small.
- **Your branch → `main`.** Stella's managing session fetches your branch, reads what is new, and takes it through the landing gate like any other branch. It decides when. You never push to `main` and never merge into it.

The branch is shared history, so it is never rebased, amended once pushed, or force-pushed. If something went wrong, fix it with a new commit.

## A session on your branch

When Claude works for a contributor, this is the routine. Tell the session "work on `contrib/<name>`", since a cloud session otherwise makes a branch of its own.

1. **Start.**
   ```bash
   git fetch origin
   git checkout contrib/<name>
   git merge --no-edit origin/contrib/<name>   # your own branch as pushed, if this clone is behind it
   git merge --no-edit origin/main
   ```
   (Use `git checkout -b contrib/<name> origin/contrib/<name>` in a fresh clone that doesn't have the branch yet.) If the merge from `main` conflicts in a file you have changed, resolve it and keep both sides' intent. If it conflicts in a file you haven't touched, something is odd: stop and ask, and don't pick a side. Then read Stella's page for you, `docs/backlog/for-<name>.md`, if there is one: it is where she writes to you, and it changes.
2. **Work in small commits**, each with a message in the repository's way: what changed, in plain words, for example `Viewer: zoom goes to the point under the pointer`.
3. **Check before pushing** (below).
4. **Push before the session ends**: `git push origin contrib/<name>`. A cloud session's machine is thrown away afterwards, and anything unpushed is lost.
5. **Write down what you did** on your notes page under "Done on the branch" (below), in the same push.

### Lexi's own PC: `C:\Isostate\Isostate.exe`

Lexi keeps her branch in `C:\Isostate` and plays it from `Isostate.exe` in that folder. Since 3 December the folder is on `contrib/lexperimental`, which holds all of `contrib/lexi` (a clone still on `contrib/lexi` changes over once with `git fetch origin` and `git checkout -b contrib/lexperimental origin/contrib/lexperimental`). A session working in that folder keeps the program in step with the branch: **whenever the branch there changes** (`origin/main` or `origin/contrib/lexi` merged in, a pull, a change of your own), before you stop:

1. Ask Lexi to close the game if it is open (Windows will not replace a program that is running).
2. Build it: `cargo build -p isostate-viewer --release`.
3. Copy it over the old one: `Copy-Item target\release\isostate-viewer.exe C:\Isostate\Isostate.exe -Force`.
4. Make the planets it carries beside it (since 16 December 2026; Lexi: "Yeah, have [Local Claude] make them each time"): `cd C:\Isostate; .\Isostate.exe --carry-planets planets`. It makes planet 7 and the start page's five ready-made planets into `C:\Isostate\planets`, where the game looks for them, so that a new game on any of them begins at once. A planet already there and whole is left, so this takes seconds unless the code that makes planets has changed, and then some ten minutes; the planets of older code are removed. It says of each ready planet whether it is still what it is named for: pass a `NO LONGER SO` line on to Lexi.
5. Say which commit it was built from (`git log --oneline -1`).

`Isostate.exe` and `planets\` are in `.gitignore`, so they never go to GitHub. It runs from that folder as it is: the game carries its data inside it and reads only `docs\` beside it, for the backlog and What's new cards. A cloud session cannot reach the folder unless Lexi's PC is connected to it; if it is not, say so and do not claim the program was updated.

## What is yours to change

The code is yours to change, the core included, and so is the data. Stella, 5 December 2026: "I think it's ok for her or anyone else to change isostate core. The main thing is keeping to the vision, and perhaps also not letting a bunch of work happen on top of a core component that might change." So:

- **Look at [the road](docs/ROADMAP.md) and at "In flight" in [the backlog](docs/BACKLOG.md) first.** A piece in flight in the same file costs both sides a day. Until the big play, these move: works and how they are owned, prices, households and their wants, goods and deposits, towns, saves, the start of the program, and the layout of panels in the viewer's `ui.rs`.
- **These hold still:** people by age, the planet's making, the scenery's generators, the living things' catalogue, the showcase.
- **A change that moves the game's history** says so in its commit. Leave the checksum files (`tests/golden_*.txt`) as they are: since 22 December 2026 they are taken again once, when a version is cut.
- **A rule changed has its page changed** under `docs/rules/`, and its line in [docs/RULES.md](docs/RULES.md).
- **The look is Stella's to decide.** The scenery (`crates/isostate-gen`) and the look file are yours to work on, with the houses as the standard of detail. A change to how the game looks by default lands only after she has seen before and after pictures from the same cameras and said yes.

Ask first, on your notes page, about the workspace's `Cargo.toml` and its dependencies, and `README.md`. Leave `docs/BACKLOG.md`, `docs/ROADMAP.md` and `docs/DEVLOG.md` alone. Your notes page is where your words go.

## Checks before pushing

- `cargo test --profile work -p` each crate you changed. For the core, its quick set: `python crates/isostate-core/run_tests.py --profile work --quick`.
- If you changed what the screen shows, look at it, at a window or in a picture (`--shot PATH`, `--page-shot PATH`, `--shots DIR`; `cargo run -p isostate-viewer -- --help` lists them). A picture goes on your notes page, linked from `docs/shots/contrib/<name>/`.

**Pictures from a cloud session** (tried on 29 November 2026). A cloud machine has no screen and no graphics card, but the viewer renders in software under a virtual display. Use rustup so that Cargo picks up the compiler named in `rust-toolchain.toml`. On Ubuntu, install the system libraries with `apt-get install -y libwayland-dev libxkbcommon-dev libudev-dev libasound2-dev mesa-vulkan-drivers xvfb`. The first `cargo build -p isostate-viewer` on a fresh machine takes about 18 minutes. After that, a picture of a new game's opening view takes about two minutes:

```bash
ISOSTATE_SAVES=/tmp/shot-saves xvfb-run -a -s "-screen 0 1600x1000x24" target/debug/isostate-viewer --new --size 1600x1000 --shot out.png --wait 300
```

`ISOSTATE_SAVES` keeps test games out of the real saves folder. `--page-shot out.png` takes the start page instead, in a few seconds. Software rendering is slow, so judge the picture, not the frame rate. Anything about how it feels to play (the camera, timing, dragging) needs a real window, on the contributor's own computer.

A push that breaks the build is mended at once, before anything else.

## Your notes page

`docs/backlog/from-<name>.md` has four parts:

- **The notes, as written.** Playtest notes, word for word, each batch dated, numbered on from the last batch. They are cited as "Lexi 12", so they are never taken for Stella's.
- **Done on the branch.** A line per change: what it does, the commit, which notes it answers, and a picture if it shows on screen.
- **Questions for Stella.**
- **A first sort.** Where each note might go. The managing session ranks the notes in the backlog. Nothing is started because it is listed.

## For the managing session (Stella's side)

- **Seeing what is new.** `python tools/contrib.py` fetches every `contrib/*` branch and lists, for each, the commits not yet on `main` and the files they touch. To see it at the start of every session on Stella's machine, add this to `.claude/settings.local.json` in her checkout (untracked, so it is hers only):
  ```json
  {
    "hooks": {
      "SessionStart": [
        { "hooks": [ { "type": "command", "command": "python tools/contrib.py --quiet" } ] }
      ]
    }
  }
  ```
  With `--quiet` it prints nothing when no branch has anything new, so the builders' sessions are not cluttered.
- **Taking a branch in.** Read the commits and the notes page. Then take the branch through [the gate](docs/GATE.md) like any other, on a landing branch of your own if it needs mending, and bring what its notes page asks for into the backlog. Merging `main` back into a contributor branch is the contributor's job, not yours.
- **Their notes are not hers.** A contributor's note is ranked by the same rule as Stella's but never dressed as hers. Where they disagree, Stella decides.
