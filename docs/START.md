# Start here

For whoever manages or builds Isolated State next: Claude, Codex or a person. Read this, then [the road](ROADMAP.md), then [the backlog](BACKLOG.md), then the newest page in [handover](handover/) and [the lessons](handover/lessons.md) beside it. That is all you need before the first piece. Designs and rules are read when a piece needs them.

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
cargo test --workspace --profile work        # every test
cargo run -p isostate-core --release -- report --seeds 7 --end-year 1900   # play histories and read them
python tools/gate.py BRANCH -m "subject"     # take a branch to main
python tools/expedition.py                   # roll something to try that no test would think of
```

The viewer plays without a window too, which is how you check a screen: `--view` and `--shots` take pictures, and `--script "settle;tab:markets;shot:a.png"` presses keys and clicks and takes pictures as it goes (`crates/isostate-viewer/src/script.rs` lists the steps). Look at every picture yourself before you call a piece done. When ideas run short, roll an expedition and play it: go somewhere, change something, take pictures, and write down what you saw. `ISOSTATE_SAVES` points a trial's saves at a folder of its own; a run nobody is at that names none keeps everything it writes, and any planet it makes, in the system's folder for temporary files, never in the player's own.

## How a piece goes

1. **Write a brief** of a page: the goal, what to read, what to do, how you will know it is done.
2. **One builder, one branch, one worktree.** Four builders at most. Tell each what the others touch.
3. **The new replaces the old in the same commit.** No switch that is born off. To compare, build both versions and play the same planets.
4. **Look.** Play it, read the goods screen and the map, and ask of anything odd: why is that there?
5. **Land it** through the gate ([GATE.md](GATE.md)), with a line or two for [the devlog](DEVLOG.md), and for [What's new](WHATS-NEW.md) when a player would notice. Tick the road.
6. **Show Stella:** a fresh build in the one folder she plays from, up to three pictures, three lines.

Once a week take one system and ask of each of its numbers: true, or made up? The count in RULES.md should go down. Once a week, too, take in what is new on `contrib/lexi` ([CONTRIBUTING.md](../CONTRIBUTING.md), "Taking a branch in"), so that Lexi never drifts far from main.

## House rules

- **A cause, never a date,** and never a cap. If a number is picked by hand, RULES.md says so.
- **History is a ruler.** Read it beside a run. Never bend a rule to reach it.
- **The core runs the real thing.** The view may exaggerate by a stated factor. What is shown is what is simulated.
- **Money balances,** and a save opens as the same game.
- **The same game on every machine.** No `.exp()`, `.powf()` or `.sin()` of the system's own in the core or the globe (use the `m::` functions), and no unordered map near a result.
- **The view never waits** for the simulation.
- **Words:** a term and a number on a panel, sentences in tooltips ([designs/words.md](designs/words.md)).
- **The look is Stella's:** a toy diorama, one level of detail everywhere, the houses as the standard. A change to it waits for her yes on pictures taken in a lived-in place.
- **The repository is public.** No home folders, names of accounts, e-mail addresses, machine paths, employers or money, in files or in messages.
- **Quote Stella only with her words** and the date. Say which readings are yours.

## Working with Stella

She hands over decisions and wants them made, argued for and shown. Say what you did and why in a few lines, with a picture. Push back once more when you think you are right. Ask only what is truly hers: the look, an "absolutely must", anything private. To have her try something, give her a build or one command. Silence means she is busy. She would like the funny lines of the changelog kept.

## Outside git

On her Windows machine, in the checkout: `.claude/night/` holds briefs, reports, pictures and, in `play/`, the build she plays. Put a new one there by `python tools/release.py --practice` and unpacking the zip; the same run searches the program for anything private. The words the gate looks for are in the repository's own git folder. C: is tight, so builds go to a folder on E: (`CARGO_TARGET_DIR`, and `ISOSTATE_GATE_TARGET` for the gate). The archive of every branch up to 17 December 2026 is on E: too. Never build in her own checkout, and never touch her saved games. Her notes typed in the game are in the saves' `notes` folder: read them at the start of a session.
