# Start here

For whoever manages or builds Isolated State next: Claude, Codex or a person. Read this, then [the road](ROADMAP.md), then [the backlog](BACKLOG.md), then the newest page in [handover](handover/) and [the lessons](handover/lessons.md) beside it. That is all you need before the first piece. Designs and rules are read when a piece needs them.

## The first rule: design now, measure later

Stella set it on 22 December 2026. It stands above every other page, brief, handover and comment in this repository, and only she ends it, by naming the day.

**Until then nothing is built, held back, tuned or landed because of a figure of hunger, prices, wages or stability.**

> "I feel like we're going to have to set up a very, very strict standing rule here to not allow essentially paying too much attention to hunger metrics and price metrics and stability metrics. I think for a while we have to work only on a basis of, do I like this design? Is this design elegant and simple, just from like a review standpoint, and not try and measure it in some rigorous way?"

> "in terms of getting a sort of design up, which is rich enough to support a very interesting emergent gameplay, we can't really be chasing the numbers yet."

**Why.** The core systems are not all in, and each one that comes moves every figure, so what is tuned before it is tuned for nothing. The ground alone can make a world poor: where an ore is missing people may go hungry, and the game is right. And the measuring returns by itself. She has set it aside before, and "they seem to keep coming back". When you want one more history to be sure, that is it coming back.

**What stops**

- Playing histories to see how they turn out, setting a run beside main's, playing a game again with a coin moved, counting hungry months, and moving a number until a figure looks better.
- Waiting for any of these before a landing, or turning a piece back because of them.
- Keeping old saves alive. A save opens as the same game in the build that wrote it, and no later build has to open it: no reader for an old layout, no layout number held for a branch, no old save checked for a version.
- Taking the recorded games (`golden_*.txt`) again on every branch. They are taken once, when a version is cut.

**How a piece is judged instead**

1. **Read it.** Is it simple and elegant? Does it follow from a cause? Does a rule we have already say it? A second reader answers from the page and the code before it lands. A special case that is there to please a figure is a reason to turn it back.
2. **Small tests.** The quick set, and ten years from each of the three starts. They catch what is plainly broken: a crash, or money that does not balance. Nothing else is read from them.
3. **Look at it** in the game.

**Nothing waits for Stella's review,** a design or the look. She weighs in after the fact, and whoever manages leads. A design is built once a reader has passed it. A hard one gets a reader told to argue against it, or is tried by building it. It need not be perfect: "We're just wanting to get all the pieces into the code base in some form" (Stella, 22 December 2026).

Work that is meant to change nothing (speed, memory, threads, code moved about) is still proved by the same game to the last byte: print the hashes of main's build and of your own, and compare them ([rules/README.md](rules/README.md), "Taking the checksum again").

**What it is for.** [The core systems](ROADMAP.md#now-the-core-systems-011): what everything built costs, read from matter; banks; people in groups; government; each of them to 2050, by best effort. Together they are version 0.11. Once all of them are in the code, Stella goes through them with whoever manages, one by one, and decides whether anything is missing. That review comes before 0.11, and steadying and measuring come after it. Until then versions are 0.10.1, 0.10.2 and on.

**Then cut.** After each core system lands, stop and look at the whole: what has it made unnecessary, and what is now said in two places that could be said in one? Take that out before the next one starts. What turns out not to matter is cut later, when we measure again.

## The game in four lines

An economy on a region of a small planet, from 1750 to 2050, shown as a toy diorama. Nothing on the map is placed by hand. A game begins **half settled** (since 20 December 2026), an old country of towns on one half of the region, as full as England was in 1751 (about 45 people a km², close to a million, since 21 December 2026), and empty land on the other, or **settled**, with twelve towns and 270,000 people across it, or at **landfall**, with one harbour town of 5,000; the pages also call the last one the colony or the landing. The region is 336 by 240 km. The player watches, asks why a thing is there, and may change things. It is Stella's game (she/her); Lexi contributes the look, the living things and more on branches of her own ([CONTRIBUTING.md](../CONTRIBUTING.md)).

## The code

| Crate | What it is |
|---|---|
| `isostate-globe` | Makes a planet: plates, climate, wear, rivers, ice, rock |
| `isostate-matter` | What things are made of and how, from the elements up. Writes the game's goods |
| `isostate-core` | The simulation. `sim.rs` runs the months and years, `econ.rs` a month, `state.rs` holds the world, `params.rs` the rules' numbers |
| `isostate-gen` | Draws buildings, trees and trains from numbers |
| `isostate-planet` | The globe's screen |
| `isostate-viewer` | The game's window, in Bevy |

`data/` holds the goods, the tasks and the words. Every rule has a page in [rules/](rules/), which its code names. [RULES.md](RULES.md) lists them all and says which numbers were picked by hand.

## Build, play, look

```bash
cargo run -p isostate-viewer                 # the game
cargo test --workspace --profile work        # every test, for cutting a version
python crates/isostate-core/run_tests.py --profile work --quick                          # the quick set
cargo run -p isostate-core --release -- report --seeds 7 --start all --end-year 1760     # ten years from each start
cargo run --profile work -p isostate-core --example retake -- --open SAVE --end 1910     # ten years on from a save of 1900
python tools/gate.py BRANCH -m "subject"     # take a branch to main
python tools/expedition.py                   # roll something to try that no test would think of
```

A save opens only in a build that keeps a game the same way. A piece that adds to what a save holds, as most core systems will, is tried from the three starts, and is played forward once if it is about a later year.

The viewer plays without a window too, which is how you check a screen: `--view` and `--shots` take pictures, and `--script "settle;tab:markets;shot:a.png"` presses keys and clicks and takes pictures as it goes (`crates/isostate-viewer/src/script.rs` lists the steps). Look at every picture yourself before you call a piece done. When ideas run short, roll an expedition and play it: go somewhere, change something, take pictures, and write down what you saw. `ISOSTATE_SAVES` points a trial's saves at a folder of its own; a run nobody is at that names none keeps everything it writes, and any planet it makes, in the system's folder for temporary files, never in the player's own.

## How a piece goes

1. **Write a brief** of a page: the goal, what to read, what to do, how you will know it is done.
2. **One builder, one branch, one worktree.** Four builders at most. Tell each what the others touch.
3. **The new replaces the old in the same commit.** No switch that is born off.
4. **Look.** Play it, read the goods screen and the map, and ask of anything odd: why is that there?
5. **Land it** through the gate ([GATE.md](GATE.md)) once a second reader has passed its design (the first rule), with a line or two for [the devlog](DEVLOG.md), and for [What's new](WHATS-NEW.md) when a player would notice. Tick the road.
6. **Show Stella:** a fresh build in the one folder she plays from, up to three pictures, three lines.

Once a week take one system and ask of each of its numbers: true, or made up? The count in RULES.md should go down. Once a week, too, take in what is new on `contrib/lexi` ([CONTRIBUTING.md](../CONTRIBUTING.md), "Taking a branch in"), so that Lexi never drifts far from main.

## House rules

- **A cause, never a date,** and never a cap. If a number is picked by hand, RULES.md says so.
- **History is a guide** to what things were made of, what people did and what they knew. Never bend a rule to reach its figures. Under the first rule they are not read beside a run either.
- **The core runs the real thing.** The view may exaggerate by a stated factor. What is shown is what is simulated.
- **Money balances,** and a save opens as the same game in the build that wrote it.
- **The same game on every machine.** No `.exp()`, `.powf()` or `.sin()` of the system's own in the core or the globe (use the `m::` functions), and no unordered map near a result.
- **The view never waits** for the simulation.
- **Words:** a term and a number on a panel, sentences in tooltips ([designs/words.md](designs/words.md)).
- **The look is Stella's:** a toy diorama, one level of detail everywhere, the houses as the standard. Land a change to it and send her pictures taken in a lived-in place; she may ask to go back. On 22 December 2026 she asked that nothing wait for her.
- **The repository is public.** No home folders, names of accounts, e-mail addresses, machine paths, employers or money, in files or in messages.
- **Quote Stella only with her words** and the date. Say which readings are yours.

## Working with Stella

She hands over decisions and wants them made, argued for and shown. She calls herself "just a director that might step in at certain moments", so never hold work for her answer. Say what you did and why in a few lines, with a picture. Push back once more when you think you are right. Ask only what is truly hers: an "absolutely must", anything private, anything that cannot be undone. To have her try something, give her a build or one command. Silence means she is busy. She would like the funny lines of the changelog kept.

## Outside git

On her Windows machine, in the checkout: `.claude/night/` holds briefs, reports, pictures and, in `play/`, the build she plays. Put a new one there by `python tools/release.py --practice` and unpacking the zip; the same run searches the program for anything private. The words the gate looks for are in the repository's own git folder. C: is tight, so builds go to a folder on E: (`CARGO_TARGET_DIR`, and `ISOSTATE_GATE_TARGET` for the gate). The archive of every branch up to 17 December 2026 is on E: too. Never build in her own checkout, and never touch her saved games. Her notes typed in the game are in the saves' `notes` folder: read them at the start of a session.
