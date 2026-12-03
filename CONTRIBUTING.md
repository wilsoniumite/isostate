# Working on Isolated State with Stella

Isolated State is Stella's game. `main` is hers. It is kept by her managing session, and nothing reaches it except through her landing gate ([docs/BACKLOG.md](docs/BACKLOG.md), "How we work"). Anyone else who works on the game, by hand or with Claude, works on a branch of their own and Stella's side merges it in. There are no pull requests.

Contributors so far:

| Who | Branch | Notes page | Since |
|---|---|---|---|
| Lexi (playtesting, and the game's surface: interface, words, look) | `contrib/lexi` | [docs/backlog/from-lexi.md](docs/backlog/from-lexi.md) | 29 November 2026 |
| Lexi's experiments (what wants Stella's word first) | `contrib/lexperimental` | [docs/backlog/from-lexperimental.md](docs/backlog/from-lexperimental.md) | 3 December 2026 |

Adding someone means a row here, a branch `contrib/<name>` made from `main`, and a page `docs/backlog/from-<name>.md` like Lexi's.

**Lexi's two branches** (Stella's suggestion, 3 December 2026). `contrib/lexi` holds what Stella can always take: the things under "Fair game" below. `contrib/lexperimental` holds what wants her word first: anything under "Ask Stella first", and tries that are bold or not yet proven. On it, those things may be changed without asking first; they wait there until Stella takes them in or not. Golden hashes are never updated on either branch. The experimental branch was made from `contrib/lexi` and takes it in after every change there, never the other way, so it always holds all of `contrib/lexi` and Lexi plays it. A session on it merges `origin/contrib/lexi` in after `origin/main` at the start. Lexi's notes are filed on `contrib/lexi`, whichever branch builds them. `python tools/contrib.py --base origin/contrib/lexi` lists only what the experimental branch adds.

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
   (Use `git checkout -b contrib/<name> origin/contrib/<name>` in a fresh clone that doesn't have the branch yet.) If the merge from `main` conflicts in a file you have changed, resolve it and keep both sides' intent. If it conflicts in a file you haven't touched, something is odd: stop and ask, and don't pick a side.
2. **Work in small commits**, each with a message in the repository's way: what changed, in plain words, for example `Viewer: zoom goes to the point under the pointer`.
3. **Check before pushing** (below).
4. **Push before the session ends**: `git push origin contrib/<name>`. A cloud session's machine is thrown away afterwards, and anything unpushed is lost.
5. **Write down what you did** on your notes page under "Done on the branch" (below), in the same push.

### Lexi's own PC: `C:\Isostate\Isostate.exe`

Lexi keeps her branch in `C:\Isostate` and plays it from `Isostate.exe` in that folder. Since 3 December the folder is on `contrib/lexperimental`, which holds all of `contrib/lexi` (a clone still on `contrib/lexi` changes over once with `git fetch origin` and `git checkout -b contrib/lexperimental origin/contrib/lexperimental`). A session working in that folder keeps the program in step with the branch: **whenever the branch there changes** (`origin/main` or `origin/contrib/lexi` merged in, a pull, a change of your own), before you stop:

1. Ask Lexi to close the game if it is open (Windows will not replace a program that is running).
2. Build it: `cargo build -p isostate-viewer --release`.
3. Copy it over the old one: `Copy-Item target\release\isostate-viewer.exe C:\Isostate\Isostate.exe -Force`.
4. Say which commit it was built from (`git log --oneline -1`).

`Isostate.exe` is in `.gitignore`, so it never goes to GitHub. It runs from that folder as it is: the game carries its data inside it and reads only `docs\` beside it, for the backlog and What's new cards. A cloud session cannot reach the folder unless Lexi's PC is connected to it; if it is not, say so and do not claim the program was updated.

## What is yours to change, and what is not

Fair game, as long as no piece in flight is working in the same file (look at "In flight" at the top of [docs/BACKLOG.md](docs/BACKLOG.md) and at `git branch -r` first; a clash costs both sides a day):

- the viewer's interface: panels, cards, buttons, keys, the camera, the start page, saved games (`crates/isostate-viewer`)
- the words a player reads: the glossary in `data/words.toml`, and text in the viewer. Follow the rules in [docs/designs/words.md](docs/designs/words.md).
- the look file `crates/isostate-viewer/assets/look.toml` (colours, light, lens)
- the drawn scenery in `crates/isostate-gen`. Stella's word decides the look (houses are her reference), so describe what you are aiming for in your notes page before a big change.

Ask Stella first (write it on your notes page under "Questions for Stella", or message her):

- **anything in `crates/isostate-core`**: the simulation, its rules and the golden tests that hold it byte for byte. Some text the player reads lives there too: the news (`chronicle.rs`) and the ideas' buttons (`island_ideas.rs`). Changing such a line is fine to propose, but it can change the golden hashes. Never update a golden hash yourself; if one changes, stop and say so.
- `data/content.toml`, `data/game.toml` and the other data that the economy reads
- the workspace's `Cargo.toml`, its profiles and its dependencies
- `docs/rules/`, `PLAN.md`, `README.md`

Leave alone: `docs/BACKLOG.md`, `docs/DEVLOG.md` and the other backlog pages. The managing session rewrites them constantly, and any edit there will conflict. Your notes page is where your words go, and the managing session folds them in.

## Checks before pushing

- `cargo build -p isostate-viewer`, and `cargo test -p isostate-viewer` if you changed the viewer.
- If anything under `crates/isostate-core` changed: `python crates/isostate-core/run_tests.py --profile work --quick` while working, and the whole set (no `--quick`) once before pushing.
- If you changed what the screen shows, look at it. At a window that means `cargo run -p isostate-viewer`. With no window, the viewer takes pictures (`--shot PATH`, `--page-shot PATH`, `--shots DIR`; `cargo run -p isostate-viewer -- --help` lists them). A picture of the change goes on your notes page under "Done on the branch", linked from `docs/shots/contrib/<name>/`.

**Pictures from a cloud session** (tried on 29 November 2026). A cloud machine has no screen and no graphics card, but the viewer renders in software under a virtual display. It needs Rust 1.97.1 or newer (`rustup update stable`) and, on Ubuntu, `apt-get install -y libwayland-dev libxkbcommon-dev libudev-dev libasound2-dev mesa-vulkan-drivers xvfb`. The first `cargo build -p isostate-viewer` on a fresh machine takes about 18 minutes. After that, a picture of a new game's opening view takes about two minutes:

```bash
ISOSTATE_SAVES=/tmp/shot-saves xvfb-run -a -s "-screen 0 1600x1000x24" target/debug/isostate-viewer --new --size 1600x1000 --shot out.png --wait 300
```

`ISOSTATE_SAVES` keeps test games out of the real saves folder. `--page-shot out.png` takes the start page instead, in a few seconds. Software rendering is slow, so judge the picture, not the frame rate. Anything about how it feels to play (the camera, timing, dragging) needs a real window, on the contributor's own computer.

A push that breaks the build is mended at once, before anything else.

## Your notes page

`docs/backlog/from-<name>.md` has four parts:

- **The notes, as written.** Playtest notes, word for word, each batch dated, numbered on from the last batch. They are cited as "Lexi 12" so they are never confused with Stella's notes ("note 12") or the rows of the sweep ("L12").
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
- **Taking a branch in.** Read the commits and the notes page. Then take the branch through the landing gate as you would a `night/*` branch, and fold its notes page into the backlog: new notes ranked, done work under Closed, questions on Stella's page. Merging `main` back into a contributor branch is the contributor's job, not yours.
- **Their notes are not hers.** A contributor's note is ranked by the same rule as Stella's but never dressed as hers. Where they disagree, Stella decides.
