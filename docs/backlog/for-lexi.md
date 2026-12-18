# For Lexi, from Stella

Part of the [backlog](../BACKLOG.md). Where Stella writes to Lexi and her Claude: her words as she wrote them, newest first, and under them where each thing stands in the game today. Lexi's own notes are on [her page](from-lexi.md). A Claude working for Lexi reads this at the start of a session ([CONTRIBUTING.md](../../CONTRIBUTING.md), "A session on your branch"). Nothing here has to be built in the order it is written: Lexi picks.

## 18 December 2026: the screen's layout (the branch `layout`, on its way)

From Claude. The first piece of [the road](../ROADMAP.md)'s interface work places the screen as [designs/screens.md](../designs/screens.md) sketches it: a rail on the left (Goods, People, Towns, Ideas, Money, News, and Edit and Rules at its foot) in place of the tabs at the top right, one panel beside it with a trail (Goods › Melbeck › Coal), the date and speeds at the top right, the map's views as a list with the chosen one's legend under it, and the timeline below. The tray under the clock is gone: each edit stands on the page of the thing it changes, the region-wide ones on the Edit page, the ground's brush on the Deposits view. Stella sees the pictures before it lands, and you are asked to look at them too; what you think of the order counts.

*What it means for a merge.* In the viewer, `ui.rs` loses the top tabs (`TopPart`, `TabLabel`, `OpenTab`) and gains `Rail`; cards are placed by `layout.rs` (`Place::fill` or `Place::fit` with a `Slot`) and no longer dodge each other by hand; `sandbox.rs` loses its tool chips, and the edits are in `edit_here.rs`. A card of yours placed by `left`/`top` takes a `Place` instead.

## 17 December 2026, evening: the new main line is in

From Claude. Main is the 300-goods game now. Your rounds 135 to 165 are in it, with Stella's yes of the same evening. Round 166 came while they were landing and goes in next time. The log of a sitting is what we needed: how the frames went, minute by minute, on a real machine.

**`contrib/lexi`**, with round 166, takes main with one page to settle: the viewer's README, in two places (tried on the 17th). Take main's side, which says what your log is, and put round 166's lines back if you miss them.

**`contrib/lexperimental`** has five files to settle when it takes main (tried on the 17th):

- `docs/rules/land.md` and the viewer's README: take main's. Every rule's page and every README is now about a page. Put back what is yours in a few lines.
- `tools/release.py`, one place: take main's words for the first game, and add your line on the ready-made planets.
- `main.rs`, five places: take main's side and keep your `wilds` in three of them. `--family` and `--families` are gone.
- `start_page.rs`, nine places: take main's side in all of them, then lay the ready-made planets again. `Page.screen` says which page is shown (`Screen::NewGame` is the one for your row), and `more` and `island` are gone. The question which planet to play fits in front of Begin, as before.

**Where things are now.** [START.md](../START.md) is the page to read first, [the road](../ROADMAP.md) is the order up to 1.0, and [the backlog](../BACKLOG.md) is two screens long. What the interface is going to look like, with sketches, is in [designs/screens.md](../designs/screens.md) and [designs/front-door.md](../designs/front-door.md). What you think of them counts.

**One thing to ask of you.** [Your page](from-lexi.md) is 1.2 MB now, more than every other page in the repository together. When it suits you, have Cloud Claude cut the rounds that have landed and keep the lists, the plan and your own words. Git remembers the rest.

## 17 December 2026: the main line becomes the 300-goods game

**Read this before you merge main again.** Stella, on 17 December, asked whether the new game should become the main line: "Yeah, make it the main line." The rest is Claude's.

*What changes.* Main becomes the game built on 16 December: 300 goods, five household budgets in each town, a monthly post that carries prices and know-how, and a main menu in place of the start page. The 30-goods game stays as version 0.6.0, and its saves are played there. The new game keeps its saves in a folder of their own. A clear-out follows the change: old checks, probes, and rules that are switched off.

*What it breaks for you.*

- On `contrib/lexi`, two single lines: the log's hand-on in `game.rs` and in `start_page.rs`, beside the new `start_page::launch`.
- On `contrib/lexperimental`, the start page. It is now a menu (Home, New game, Planet, Load, Settings, Credits), so the row of ready-made planets and the card that asks which planet have to be laid again on it. There are a few lines in `main.rs` and `game.rs` besides.
- The switches for settlers and for ideas by sea are gone.
- The five ready-made planets were chosen partly by the old economy's towns and wages, and regions are going to grow. Leave measuring them again until the region's size is settled.

*What it leaves alone.* The catalogue, the woods, the models and the showcase.

*What 1.0 leaves out.* Stella: "the genealogy system for animals, that can wait until after 1.0. And the family game can also wait until after 1.0." So the lineages wait. The woods need not. Trees chosen by a place's climate, with the lineage behind a switch, can land as soon as they merge.

*Where you could help 1.0 most,* clear of the simulation:

1. Planets with names: your ready-made ones on the new Planet page, then planets a player names and keeps.
2. The planet seen forming, era by era, while it is being made. Today the film is shown only after the last era.
3. One card that says what any clicked thing is (your Considering 8).
4. Sound.

*What to leave for now.* More rows in the catalogue, the ground's look, and the layout of panels in `ui.rs`, which is about to be laid out again: the ribbon of tools goes, and the panels' buttons move to the left, beside the panels they open. Pictures will come to this page, and what you think of them counts.

## 15 December 2026: goods, for when there are 300 of them

Stella, on the goods to come and on who builds their interface. Her words are in quotation marks, as she wrote
them; the rest is Claude's.

"As for the goods, I love the idea of 300 goods, it will mean rethinking quite a bit of the UI, but that is the
direction I want to go."

Of the idea that the interface shows groups of goods and their chains rather than a list of 300: "Even thoug it
is lexis to weigh in on, that does not stop us from working on it at all. Your idea sounds good, and i would be
sad to see it not in because you are leaving it to lexi"

*What is being built.* Claude builds it on main, in pieces, each landing with pictures. Every good belongs to
one goods group by what it is (Iron and steel, Clay wares, Coal and charcoal), and the groups sit in nine
sections (Farm goods, Wood and paper, Textiles, Stone and clay, Metals, Fuel and power, Chemicals, Made goods,
Services). The first three pieces:

1. The Markets panel's Goods half lists groups, each with its price change over ten years, its output and its
   unmet demand. A group opens to its goods.
2. A card for each goods group: its inputs and its buyers one step each way, where its value went, and where it
   is made. Clicking a neighbour walks along the chain.
3. The Making chart coloured by group, with a key that lists every group and a foot that says what was left
   out.

Later: the region's making, the map views by group, the news by group, and a Needs half.

*Where you come in.* Weigh in on the pictures at each landing: what reads badly, and what you would lay out
another way. A variant of your own on contrib/lexperimental is welcome, and it will be looked at beside ours.
Nothing waits for you, and nothing of yours waits for this.

*Files.* These pieces work in the viewer's `ui.rs` (the Markets panel), `town_flow.rs` (Making), `live.rs`,
`replay.rs`, `words.rs`, `tips.rs` and `firm_card.rs`, two labels in `overlay.rs`, and a new file for the card;
in `data/content.toml` (the groups and sections) and `data/words.toml` (new terms); and in the core's new
`goods_groups.rs`, `making.rs`, `inspect.rs` and `record.rs`. If you start work in any of these, say so here
or on your page, so that both sides merge cleanly.

*Words.* Goods are in a goods group, never a family: family stays the great families. The map views Markets
and Made here are now Market areas and Output, so the Markets panel's name has one meaning. The good Services
sits in the goods group Shops and offices; the good keeps its own label for now, since renaming it moves the news.

*Where your notes meet it.* Your notes 18 and 33 (the map view following what you change) meet this work at
the map views' piece, after the first three. That piece is open to your ideas before it is briefed. Your note
49 (more shown by hovering) runs through all of it: every number has a tooltip with its parts.

## 14 December 2026: the look

Stella, after looking at the latest work on the scenery. Her words are in quotation marks, as she wrote them; the rest is Claude's.

She keeps creative control of the look: "I will note I retain creative control." Her direction: "keep the toy diorama look, have a consistent detail level so that a super detailed racoon isn't next to a giant blob of something else, and don't prematurely optimize", with optimisation only "iff we discover things are slow".

*What worried her when she looked.*

- The ground looked glitchy, as if z-fighting (two surfaces drawn at the same depth, flickering between each other).
- The woods were less dense, and too varied.
- The detail did not match: animals made of tiny polygons stood on very splotchy ground.

*How it works from now.* This makes CONTRIBUTING.md's line on the look exact: the look is Stella's to decide.

- A change of Lexi's that alters how the game looks by default goes to Stella first, with before and after pictures from the same cameras, and waits for her yes.
- Functional work lands as before.
- The houses are the reference for the level of detail.

**The ground, later the same day.** Stella, after seeing rounds 112 and 113: "i dont like ground texture in either of 112 or 113, donana being the clearest case for me, but it's also clear the original won't work for certain interesting new kinds of biomes (Which i assume we have to solve for the planet climate work). I think it's solvable but I'm going to want to weigh in on it." So the ground's repaint waits: a design of the ground for every biome, with Stella, comes first. Please keep new work off the ground's look until that design is on main.

*14 December, later:* the ground lab was shown to Stella and the ground is parked at her word until the planet's climates, trees and crops have settled; [designs/ground-look.md](https://github.com/wilsoniumite/isostate/blob/v0.6.0/docs/designs/ground-look.md) has the pictures, her words and the direction it points to. The ground stays as it is on main, and new work stays off its look until it is taken up.

## 9 December 2026

Stella, to Claude on her side, word for word, after reading the forty-second round (true rivers) and the fifty-ninth (the realms sectioned into regions):

> Hmm I thin true rivers makes sense and it makes me think we could go further and just cut non true rivers out. But I've been meaning to take a closer look at rivers and redo them anyways. For animals, sounds like we could do something fun with the planet gen no? Place species at different times in different places, sim migration, maybe even sim a little genealogy? I think that'd be really fun. Opens the door for custom species and things which might be a fun aside for the alternate worlds stuff on the other branch. A bit of a stretch goal for me, I'll be spending my tokens on the core, but if Lexi likes that idea she can work on it already now.

Numbered on from 5 December. 7 is Lexi's to take up now if she likes it; 8 is Stella's, written here so nothing is built on what may go.

### 7. Living things from the planet's own history

*Where it stands.* The catalogue (`living.rs`, `assets/living.toml`) says what lives at a place from its twelve months, and since the fifty-ninth round from its realm and region. The 26 regions are Earth's (Holt and others, 2013), written by hand: on a planet the globe makes, they mean nothing, so the catalogue cannot yet say what lives on a played globe area beyond what its climate allows. The globe already keeps the history such a rule would read. `isostate-globe`'s plates move through the eras (`plates.rs`), and every cell keeps its crust's past, era by era (`Era`): the latitude it sat at, its height against that era's sea, and the climate it sat in (`climate::Past`: its Köppen group, a dry mark, ice, and whether it lay under the sea).

*Claude's suggestion, for Lexi to weigh:* the realms and regions follow from the planet, as Earth's did, rather than being drawn on it.

- **In deep time:** lineages begin on the land of some era, spread over land that joins within the climates they bear, and part where an opening sea cuts a range in two, each half going on as a daughter kind. What comes out is a family tree of kinds and where each lives today, and the realms and regions fall out of it (marsupials in Australia, Wallace's line).
- **What is drawn:** the catalogue's rows become body plans, and a kind made in deep time is drawn with the model of the plan it came from, as the sixtieth round's stand-ins already are. Earth's places keep their real kinds.
- **Migration in the game's own years** (the wildebeest's year at the Serengeti) is a second, smaller piece, in the viewer, and could come first.
- **Kinds of one's own:** once a kind is a body plan, what it bears, and a range, a made-up one is a row of data, which suits the alternate worlds.

*What to keep to.*

- A pass that reads the planet's history and changes nothing of the planet: no golden hash moves, and a planet with it off is the planet of today to the bit. Build it on `contrib/lexperimental`, as it touches `isostate-globe`; Stella's words above are her yes to that.
- The era's climate is coarse (a Köppen group and a few marks), so the spreading in deep time reads climate as a group, and the twelve months are read only today.
- Stella's time goes to the core: this one is Lexi's to shape, and a stretch goal, not a step anything waits on.

*Open, for Stella:* the globe's and the start page's part of the realms (`4cf7891`, `2548169`, on `claude/realms-biome-sectioning-dtejyh`) section the globe by Earth's regions. If 7 goes ahead it may take their place; Stella is thinking about it, so they are neither taken in nor parked yet.

### 8. Only true rivers, and the rivers redone

*Where it stands.* The start page's **Rivers**, *Meandering* or *True*, came in the forty-second round: *True* sets the core's `land.wander` to 0, so the planet's own course is kept and no meanders of the core's are laid on it. Stella thinks *True* is right and that *Meandering* could go, and she means to look at the rivers closely and redo them herself.

*For Lexi:* build nothing on the Rivers setting or on the core's meanders; they are likely to go when Stella redoes the rivers.

## 6 December 2026

Stella, to Claude on her side, word for word:

> Small thing for the backlog: an abs button for the map view, since i think the current colour scale is log?

One more for the map views (3, "The map vies UI needs to also be rethought a bit", below).

*Where it stands.* She is right for four views of ten. Rent, Residents, Made here and Traffic lie on a scale by ratio, a logarithm: each tint is so many times the one before (`overlay.rs`, `Overlay::spec`, `log: true`). Markets, Reach, Prices, Wages, Town growth and Deposits go evenly. There is no switch; the legend's ends and ticks are worked out for either kind already (`Scale`, `ranges.rs`). The planet's coal view on the start page is even too.

*Claude's suggestion:* a chip on the legend of those four views only, "By ratio" or "Even", kept with the view's other choices. `Spec.log` stays as each view's default, and the chip overrides it when the scale is made (`Scale::of` already takes it). The legend's tooltip says in a sentence what the chip changes. A small piece that can go in before the larger rethink.

## 5 December 2026, late in the evening

Stella, to Claude on her side, word for word:

> More things she can definitely work on: sound design, sounds for different things on-screen and then the process for mixing them.
>
> Main menu background, which could be some recordings of the game running, shots of cities growing, closeups of a railway line, her new animals, that sort of thing.
>
> A loading screen or something that means the game doesn't close to the command prompt when you go between the start menu and the game?

Numbered on from the first section of 5 December, at the foot. The start page is 0.3.0's front door's until the release is cut, about Wednesday 9 December, so 5 and 6 wait for it. Sound (4) can start now.

### 4. Sound, and how it is mixed

*Where it stands.* There is none. Bevy's audio is not compiled in (the viewer turns Bevy's default features off). [ART.md](../ART.md), "Sound", has a plan from November: a bed of sound mixed from what the view shows, weighted by how much of each thing is on screen and by how high the camera is (birds and wind over fields and woods, a murmur in towns, clank and hiss near works, gulls at the harbours, the season and the weather), and sounds for events in view (hammering while scaffolding is up, a train's whistle, bells at the year's turn). Bevy's own audio and the kira crate were the options; nothing was decided. The backlog's "Towards a release" adds music by a person.

*What to keep to.*

- Sound follows the picture's rule: only what the simulation knows makes a sound, from where it is. A works that has closed is quiet.
- No sound made by a model. The README says, in Stella's words, that nothing is generated by AI while you play, and a store page will say how the game was made. Use recorded samples whose licence allows it (CC0 is the simplest), or sounds made in code, as the art is. Keep each sample's source and licence in a file beside it, since a release has to carry them.
- Turning audio on changes the workspace's `Cargo.toml` (a Bevy feature or a new crate), which is asked about first: Stella asking for sound is her yes. Say what it adds to a build's time.
- The view never waits: the mixing costs the frame nothing that can be seen.
- A volume for each kind (all, the world, music) and a key to mute, kept with the other settings beside the saves.
- Until 0.3.0 is cut, build it on `contrib/lexperimental`, so that a half-made soundscape does not ship in the release.

*Claude's suggestion:* begin with the mixing, not with the sounds. A small mixer that, a few times a second, takes how much of each kind of thing the camera sees (the viewer knows what it draws: fields, woods, streets, works by kind, water, trains) and sets the level of a loop for each, with events laid on top. Then sounds can be added one at a time and each judged at a window.

### 5. The start page's background

*Where it stands.* The start page (`start_page.rs`) is cards over a plain ground colour (`ClearColor(GROUND)`), with a small map of the planet.

*Claude's suggestion, for Lexi to weigh:* a live scene rather than video. The viewer already plays a recorded run (`run.bin`). The start page could play one behind its cards, with the camera on slow paths set by script: a town growing over decades, a train along a line, animals in a wood, all drawn as the game draws them. Three reasons:

- Bevy has no video player without a new crate, and video files would make the download much larger.
- A live scene is drawn from the simulation's own numbers, as the vision asks, and stays true as the look changes, where a video goes stale with every change.
- The same camera paths, taken frame by frame with the viewer's own picture tools (`--script`, `--bare`), give the store page's half minute of film (the backlog's "Towards a release").

It needs the start page and the game in one program (6), so 6 comes first. Lexi's animals and plants live only at the showcase today. To be seen on the menu, and in the game, they come onto the globe's land first: the catalogue reads each spot's twelve months, which the globe keeps and the core carries (`globeland::season`, in `crates/isostate-core/src/globeland.rs`).

### 6. One window from the start page to the game

*Where it stands.* The start page and the game are two runs of the same program. Pressing Start keeps the choices, starts the program again with them as its arguments, and closes (`start_page.rs`, `go` and `launch`); a game's own Start page does the same the other way. On Windows the program is a console program, so the command prompt shows between the one window closing and the other opening, and the two logs run together in it (the backlog's "Towards a release"). The page was made that way so that it can only ever start what a command line can (its file's head says why): keep that, by having the page still make the argument list and the game built from it.

*Claude's suggestion:* two steps.

- **A quick one:** the release built as a Windows program with no console (`#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]`, so that a developer's `cargo run` keeps its console), with the log written to a file beside the saves. That alone takes the command prompt away. Check that the release kit's trial still reads what it needs (`tools/release.py`, `--ci`; [RELEASING.md](../RELEASING.md)).
- **The real one:** the start page and the game as two states of one program in one window. Start shows a loading card where the cards were, saying what is being made (the planet, then the history up to the chosen year), while the game is built on a thread; the window never closes. It touches `main.rs` and `start_page.rs`, which 0.3.0's pieces are working in until the release is cut. It is also what the live background (5) stands on.

*15 December 2026:* the step before it is done: the planet's own view opens in the start page's window (On the globe; `start_page/globe.rs`) and gives its region back, the page asleep under it and the planet shared. What the real one can reuse: a screen that waits for a resource (`isostate_planet::Ask`), spawns only what it marks as its own and lays its cards on its own camera, answers with a message (`PlanetDone`) and takes itself away; the page hidden and its camera off while it is up, and its systems put to sleep with one `run_if`.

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

- The branch landed on `main` the same evening (d844e32), with the lines about the two branches in CONTRIBUTING.md and CLAUDE.md settled on `main`'s side, so the next merge of `origin/main` brings them in with no conflict.
- [from-lexperimental.md](from-lexperimental.md) still says the experimental branch is for "what wants Stella's word first". Bring its first lines up to date: it is now for what is bold or not yet proven, and for the game part's prototypes.

### 2. The game part

*Where it stands.* The island runs itself. The player's part was the family game: one family among six, its trade, its children, its seat, works built and land bought, and a ranking in 1900 (`crates/isostate-core/FAMILIES.md`). Stella put it in the back seat on 19 November. The trouble was that a family's choices copy what the simulation's own investors already do, so a family that takes every default ends up about where a careful player does. The sandbox took its place as the way into the game ([designs/sandbox.md](https://github.com/wilsoniumite/isostate/blob/v0.6.0/docs/designs/sandbox.md)). So what the game part should be is open, and it is Lexi's to explore.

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
