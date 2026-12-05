# For Lexi, from Stella

Part of the [backlog](../BACKLOG.md). Where Stella writes to Lexi and her Claude: her words as she wrote them, newest first, and under them where each thing stands in the game today. Lexi's own notes are on [her page](from-lexi.md). A Claude working for Lexi reads this at the start of a session ([CONTRIBUTING.md](../../CONTRIBUTING.md), "A session on your branch"). Nothing here has to be built in the order it is written: Lexi picks.

## 5 December 2026, later the same evening

Stella, to Claude on her side, word for word:

> More possible things for her if she wants them, else wise I might pick them up, and if they're not in the backlog already: watch as the globe is created era by era, allow stopping at random eras if you want. Cutaway mapview in game to see the layers below. Higher cost to reach deeper deposits. Open pit mining versus underground mining.

None of the four was in the backlog. Two are new, and two add to work that was planned. Lexi's if she wants them; otherwise Stella may take them up. Not before 0.3.0 is cut, about Wednesday 9 December. Under each, where it stands and Claude's view.

- **Watch the globe made era by era, and stop at an era if you want.**
  - *Where it stands:* the planet's plates already run era by era, and each era's climate is already worked out (`crates/isostate-globe`). While a new planet is made, the start page shows the era's name being made; the first game waits about a minute on a fast desktop.
  - *Already planned:* the globe line's stage 6 (the backlog, under the globe) is the globe screen: the planet turned in the hand, an area picked by clicking, the eras shown forming, so the wait becomes the part worth watching.
  - *New:* stopping at an era. That means a younger world: the plates and the rock as they stood then, with the wear and the water then laid over that land as it stands, so its ranges are higher and sharper and its coasts other than the full history's. Claude's view: make it a knob beside "Deep time" (how much of the planet's history to run), set by clicking an era on the screen as it forms. It belongs with stage 6.
- **A cutaway map view in the game, to see the layers below.**
  - *Where it stands:* every cell of the planet keeps a column of up to 16 layers of 17 rocks, laid era by era: limestone in warm seas, coal in tropical swamps and so on (the globe's stage 3). The globe's own pages draw cross-sections of them. The game gets only the rock at the surface (one of the core's seven rocks) and each cell's riches, so the layers stop at the hand-over.
  - *Claude's view:* build it after the two below, so the cutaway shows the seams the mines are working and how deep they are, not only the rock.
- **Higher cost to reach deeper deposits,** and **open pit mining versus underground mining.**
  - *Where it stands:* the game reads each cell's coal or iron as a share from 0 to 1 (`globeland.rs`, the coal and iron scales). How deep the seam lies is known in the planet's column but not handed over. The mines have a rule E, "it goes deeper" (`mines.rs`): as a cell is dug, the richness the hands meet falls, so a tiring pit stands in for a deepening one. But no working reads how deep its seam lies on the planet, and nothing floods.
  - *Claude's view:* one piece, in the core, and a good one, because depth is the cause history gives for the steam engine. Deep pits flooded. The first steam engines, Newcomen's of 1712, were built to pump water out of mines, decades before any engine drove a mill.
  - *How it could work:* each working reads the depth to its seam and the cover above it. Where a seam comes up to the surface, a drift or a bell pit is cheap. Deeper, a shaft costs by its depth, and below a depth that history gives, the pit floods unless something pumps it. So pumping engines pay first where the coal is deep. Open pits pay where the cover is thin, and at scale only once steam shovels, and later draglines, can move the earth over the seam.
  - *What it needs:* the globe hands the depth to each seam and the cover above it to the core, as fields beside the riches. It touches the core's mines, which CONTRIBUTING.md now opens to Lexi.


## 5 December 2026

Stella, to Claude on her side, word for word:

> I think it's ok for her or anyone else to change isostate core. The main thing is keeping to the vision, and perhaps also not letting a bunch of work happen on top of a core component that might change. To that end it may actually be better that her sessions can change the core. Another thing that she perhaps could start working on is the game part of this game.a bit like how we did the world gen, hopefully it's separate enough that she can do a lot of pocs or a large build in a way that at least comes up with many ideas, even if some don't survive.
>
> Apart from that, some small notes to her and her Claude: I think language still needs more work. Also the UI, I'm feeling like the world box tool ribbon thing is no good. The map vies UI needs to also be rethought a bit, I have ideas for even more functionality there but it's already a bit cluttered down there in the left. Also just, the UI screens in general, I'd like if ideas could have more of a proper view with icons and more clarity. A politics screen for the politics that we will have. Rules UI also needs to be reworked I think. Hovering over numbers should give you a graph in many cases btw, so you can see that number over time.

Claude on Stella's side filed it here the same evening, changed CONTRIBUTING.md to match, and wrote what follows.

### 1. The core is yours to change too

Stella asks two things: keep to the vision, and don't pile work on a part of the core that is about to change. CONTRIBUTING.md now says both, with "What the game is for" at its head and a list of the parts of the core that are moving and the parts held still. On `contrib/lexi` and `contrib/lexperimental` alike, nothing waits on Stella's word any more just because it is in the core. The workspace's `Cargo.toml`, `PLAN.md` and `README.md` are still asked about first.

Two things for the next session on the branch:

- The merge of `origin/main` will conflict in CONTRIBUTING.md and CLAUDE.md, at the lines about the two branches. `main`'s side already holds both branches, brought up to this day: take it for those lines.
- [from-lexperimental.md](from-lexperimental.md) still says the experimental branch is for "what wants Stella's word first". Bring its first lines up to date: it is now for what is bold or not yet proven, and for the game part's prototypes.

### 2. The game part

*Where it stands.* The island runs itself. The player's part was the family game: one family among six, its trade, its children, its seat, works built and land bought, and a ranking in 1900 (`crates/isostate-core/FAMILIES.md`). Stella put it in the back seat on 19 November. The trouble was that a family's choices copy what the simulation's own investors already do, so a family that takes every default ends up about where a careful player does. The sandbox took its place as the way into the game ([designs/sandbox.md](../designs/sandbox.md)). So what the game part should be is open, and it is Lexi's to explore.

*What Stella has said of it*, oldest first:

- 10 November, looking for the heart of the game (Claude's summary of what she said; only the quoted words are hers): the simulation rich and real, with deep trees of technology and production, making things happen that the player answers, enjoys and shapes; the player's own part made of clear choices, balanced, full of flavour and with real effect; turns shorter than a year; the player never does what the simulation already does by itself; politics and technology as the natural layers for the player; and no dealing of hands of cards, which is "too cutesy": the look may be cute, as Anno's is, but the play should be as rich as Anno's or Victoria 3's.
- 26 November: "I'm thinking that the sandbox part might be one mode that you can play in, and then I'm not sure about the second. I'm leaning something more political than the current family game, or just take the families and make politics much more central. Really undecided on that though, that comes much later."
- 5 December: the words above, and "A politics screen for the politics that we will have."

*How to go at it*, the way the globe was done: many small prototypes first, each a few hours of work and each asking one question. For example: is a sitting of the island's parliament fun to play through? What can a family do that the market will not do by itself? What does a player see on the map when machines start taking people's tasks? Then a larger build of whatever survives. Each prototype ends in something Lexi can play at a window and a few lines on her page: the question, what was built, what was fun and what was not, and what it would need from the core. Lexi plays each one, and that is the strength of doing it on her branch: a builder working alone cannot tell what is fun. Many prototypes will not survive, and that is fine. The ideas are the point.

*Where it goes in the code.* On `contrib/lexperimental`, so that none of it reaches version 0.3.0 by accident. The game part's own rules go in a crate of their own (for example `crates/isostate-play`), and its screens in a folder of their own in the viewer, as the globe got a crate of its own. It reads the island through the record and the live year, and acts on it only through orders and edits, the parts of the core held still on purpose (CONTRIBUTING.md). Then a saved game stays a list of what was done, and the core can change underneath it. What the island cannot do yet (a tax it does not have, a law that changes who may own what) can stand in a prototype as a stub, with a line beside it saying what it would need from the core. That list is wanted in itself: it tells the core's step 5, and the run to 2050 after it, what the game part needs.

*What to keep to.* "What the game is for" in CONTRIBUTING.md. Choices from short lists, not sliders and not dealt cards. The player never does what the simulation does by itself. No other game's names, look or content: WorldBox, Anno and Victoria 3 name kinds of play, nothing more. And the second mode is where a player should be able to feel, and argue over, what happens when machines take tasks: the story of the run to 2050.

*One idea of Claude's, among others, which Stella has not taken up:* keep the families and make the law what they contend over. The simulation already runs their businesses, the state's instruments that the run to 2050 is to carry are laws, and every rule the sandbox lets a hand change is what a bill would be.

### 3. The interface and the words

Stella's notes, one at a time, each with where it stands. Two of the release's pieces are working in the viewer until 0.3.0 is cut, about Wednesday 9 December: the front door owns `start_page.rs`, the help card and `data/words.toml`, and the first play's look works in the water, `terrain.wesl`, `terrain.rs` and `world.rs`. So the words and the start page wait until the release is cut. The game part and the other screens need not wait.

- **"I think language still needs more work."** The language pass of 26 November ([designs/words.md](../designs/words.md), the glossary `data/words.toml`, and the backlog's "The language and interface pass"): matter-of-fact words, terms and numbers on a card with plain sentences in its tooltips, and tooltips inside tooltips. It began with the firm's card and a first glossary; the backlog's section lists what comes next, in order.
- **"the world box tool ribbon thing is no good."** The tray of tools under the clock in the sandbox (`sandbox.rs`, `draw_tray`; designs/sandbox.md, decision 6). Claude's suggestion, for Lexi to weigh: no standing tray at all. Clicking a thing opens its card, and the card offers what can be done to it (a town: money, people, a works founded or closed); the rules move to the Rules screen and, later, the politics screen.
- **"The map vies UI needs to also be rethought a bit, I have ideas for even more functionality there but it's already a bit cluttered down there in the left."** The map views (M; `overlay.rs`, with `trend.rs` for the Trend switch) and their chooser at the bottom left. Stella has ideas for more of them: ask her for them first, since her list decides the shape.
- **"I'd like if ideas could have more of a proper view with icons and more clarity."** Today: the island's ideas as a timeline (`ideas_plate.rs`) and a town's ideas on its card (`town_ideas.rs`); the icons are drawn in code (`icons.rs`). How ideas are found changes in step 4 from 10 December (ideas come by sea, and get parents), so build the view on the list of ideas and their dates, not on how they are found. Parents would let the view show where an idea came from.
- **"A politics screen for the politics that we will have."** There is none yet. The state has a purse that pays for schools, pensions and a university ([rules/state.md](../rules/state.md)). This goes with the game part (2).
- **"Rules UI also needs to be reworked I think."** The Rules tab (`rulebook.rs`). Lexi's own notes 12 and 49 ask for the rules' real names and tooltips there.
- **"Hovering over numbers should give you a graph in many cases btw, so you can see that number over time."** Tooltips are in `tips.rs` and line charts in `chart.rs`. Claude's suggestion: one way of doing it for every number, not one per panel. A number on the screen carries the name of its series, and its tooltip draws the line from the record. Where the record keeps no history of a number, add that to the list of what the record should keep.
