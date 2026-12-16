# Roadmap

*10 December 2026. This page says what 1.0 is, the order of the road to it, and what comes after. Every piece is described in [BACKLOG.md](BACKLOG.md). The page is rewritten when a milestone lands.*

*Committed as a draft on 11 December. Its first question is settled on 15 December: 1.0 is the sandbox on our own history, and the political mode is the first thing after it. Stella left that choice to the managing session, and it is hers to turn. The work begun on 10 December was cut short to save the account's budget; the order from 12 December is on [backlog/handover-11-december.md](backlog/handover-11-december.md).*

*Rewritten on 15 December without a calendar, as Stella asked that day: the road is an order, and each milestone says what it waits on and its size in pieces, and 1.0 has no date. The same day matter's route changed ([designs/matter-route.md](designs/matter-route.md), "When"): matter writes and the game computes, and the content move became a milestone of its own (M6), before capital. Prospecting became one too (M7). The milestones from capital on were numbered again (M8 to M11).*

![The road to 1.0 in order: twelve milestones, each with what it waits on and its size in pieces](roadmap.svg)

The picture is made by `python tools/roadmap.py docs/roadmap.svg` from a table at the head of that file, which is changed by hand when the road below changes.

## Where it stands

- **Version 0.5.0** (15 December). A game is a region of a made planet, played from 1750 to 2050 from one of two starts, settled or a landing. You watch it and change it by hand in the sandbox.
- **The order toward a stable core** ([BACKLOG.md](BACKLOG.md), "The order of work toward a stable core"):
  1. one set of rules: done;
  2. people by town and age: done;
  3. ways as data: roads to stage 4b; railways and canals next;
  4. knowledge and the clock: planned in 28 pieces, building, its first pieces landed with their switches off;
  5. capital as a market, built of plants: outlined on 6 December, not yet studied; since 15 December it waits on the content move (M6).
- **Still tied to our calendar and our world:** about 14 rules turn on at a calendar year, 39 places in the core name a good in code, and the core knows exactly seven sectors.
- **Not true yet:**
  - canals are dug (about 900 km by 1900) but not drawn;
  - carts cross standing water at dry land's price;
  - every region is farmed as if it were England, though planet 7's is two thirds dry;
  - in 2050 the pits keep 8 to 11 per cent of hands, against about half a per cent in history;
  - late in the game a works district is about 150 like works of about 80 hands each.
- **Landed since 10 December:**
  - Lexi's rounds 41 to 134: 14 real places, the catalogue's rules, true rivers as a setting, the map views by ratio or even, the catalogue's missing living things drawn, following a train on a click;
  - other worlds as data: a world is a folder of data, with every hash of our own world kept.
- **Matter, since 15 December:** matter writes and the game computes. Matter's own run is no longer read against history; its content (the dated ways, the hours by class, the yields, the deposits, the plant bills) goes on being mended, and is compiled into a world of today's 30 goods for the game to play.

## What 1.0 is

1.0 is the first version in which the core has stopped being rebuilt, shown in one finished mode. It passes three tests.

1. **It is true.**
   - 1750 to 2050 is one run, and no rule turns on at a date.
   - History's own series are tables in data, each with its source, and a world may bring its own: the year abroad first used each idea, the acts, the universities' foundings.
   - Every number chosen by hand has a written source.
   - History's bands are read on many seeds, as rulers, never as targets.
   - What is drawn is what is simulated.
2. **A stranger can play it.**
   - One window, with no console, no README and no tutorial.
   - The start page has the game running behind it. The player picks a planet, a region and a start.
   - In the first ten minutes the player sees a road laid, a works opened and an idea arrive by sea, changes something, and reads what followed.
   - A whole run, watched, fits an evening.
3. **It lasts.**
   - A save made by 1.0 opens in every 1.x. It is kept as the game's state, not played again.
   - One seed plays the same history on Windows, Mac and Linux.

**What a player gets: the sandbox.**

- A planet, a region and two starts. Ideas come by sea, or the island is alone.
- Tools for the land, water, towns, works, ways by hand, and digging and terraforming.
- The rules: every switch, a recipe's numbers, and the levers of the run to 2050.
- Cards, map views and the chronicle; a graph when you hover over a number; two runs side by side.
- Settings for the interface's size and the keys, and text a Steam Deck can read.
- Sound made from the simulation's own numbers, and music by a person. Nothing is made by a model.
- Credits, and the licences of everything the build carries.

**What the simulation holds:**

- steps 3 to 5 done;
- the first century from causes;
- the economy reading the region's climate;
- the game's content compiled from matter: today's 30 goods, their methods' hours by class of task from sources;
- prospecting: the island comes to know its ground by charting, working, cutting and boring, a search the economy chooses;
- to 2050: machines that take tasks (computing and AI as rungs in data), energy after coal, oil from the rock, the car, women's work, pensions and hours.

**Not in 1.0:**

- the political mode: the first big line after it;
- other worlds on the start page: they live in the repository and its tests and run from the command line;
- years past 2050;
- translations: the words are in data, so they can follow;
- several regions of one planet played at once;
- scripting or plug-ins: a world is data only;
- the family game: off the start page, its code kept asleep until the political mode is designed.

## The road to 1.0

An order, not a calendar. A piece is three to five hours of a builder's work. Each milestone says what it waits on; milestones overlap where they touch different files, and a milestone that waits on nothing runs beside the others. Versions go on being marked as the work lands; the numbers run on past 0.9 to 0.10, and 1.0 is named when M11 is done.

**M0. Clear the ground.** About 10 pieces.
- *Carries:* both landings; a rule declared in one place; sectors read from the content; the way-finder in its own module; the record's new fields for step 4; the backlog made current.
- *Done when:* a world runs from a folder at the gate; a new switch touches one place; the record no longer stops on a sector it does not know.

**M1. Knowledge and the clock (step 4).** 28 pieces.
- *Carries:* the stages in the agreed order ([BACKLOG.md](BACKLOG.md), step 4), then the move.
  - Parents for ideas, and the canal as an idea, come forward into the first stage.
  - The acts become a file a world can replace.
  - Readiness a head does not hold the move: it lands alone after the move, read on the compiled content (M6), since the game's steel before 1856, which it waits on, moves with that content.
- *Done when:*
  - no idea has a year before which it cannot be found;
  - the thirteen yearly gains and the land's ramp are gone;
  - ideas come by sea on both starts, and the island alone is a choice on the start page.
- *Waits on:* M0.

**M2. Ways whole (step 3).** About 30 pieces, beside M1.
- *Carries:*
  - ferries and long bridges;
  - railways and canals on the one finder, measured first and then charged;
  - the ground's stages 2, 3 and 5;
  - the look of the roads;
  - digging as a task, with terraforming as the same work with the bill off;
  - the rivers redone.
- *Done when:*
  - the viewer's own railway finder is deleted, so the line drawn is the core's;
  - carts stop crossing water at land's price;
  - a cutting shows its bill.
- *Waits on:* M1's first stage for the canal, and its third for digging.

**M3. The first century from causes.** About 15 pieces.
- *Carries:* carriage in hands woken; the city, the ground and what households spend on food, all from 1750; towns that grow denser by what is built, not by the year; the small squares' stages 9 to 13.
- *Done when:* no rule turns on at a date, and there is no seam in the towns at 1900.
- *Waits on:* M1's move.

**M4. The land reads its climate.** About 15 pieces.
- *Carries:* crops as data, heating and irrigation; the catalogue of living things read from the region's climate; oil and gas handed over from the rock; deeper seams and open pits.
- *Done when:* a dry region and a wet region of one planet play different centuries, and the motor vehicle runs on oil from the ground.
- *Waits on:* M1's husbandry stage, so that farming is rewritten once.

**M5. One history on every machine.** 3 to 4 pieces.
- *Carries:* portable mathematics; a frozen piece of a planet for the tests; the old island maker retired.
- *Done when:* one seed gives the same people on Windows, Mac and Linux, and the tests pass on all three. It stops if a year plays more than 5 per cent slower.
- *Waits on:* M1's move and the ground's stage 2, so every hash moves once.

**M6. The compiled content: matter's 30 goods.** About 20 pieces, most of them beside M1 to M3; the move itself about two.
- *Carries* ([designs/matter-route.md](designs/matter-route.md), "When"):
  - the compile: today's 30 goods, 7 sectors and 51 methods written from matter where it can and kept where it cannot, as a world folder, with matter's hand hours by class of task; base prices from a cost recursion over the compiled cards, and no programme of matter's solved;
  - the rules for goods made together, in the core behind a switch, tried on the gasworks' coke and a pasture's mutton;
  - the move's faults checked by code, and a labour report;
  - the compiled world played beside the game on sixteen seeds and both starts, judged on a page, and mended: food first, then the hours by class the game's methods use, plant bills and machines' bills; the viewer plays a world folder; the growth guard declarable;
  - the content move: the compiled content becomes the game's, the hand-written tree stays as a world and as a ruler, and every golden hash and standing fact is taken again once.
- *Done when:* the game's content is the compiled world, after a prediction written first, the labour report and the faults beside main, and Stella's yes after playing it.
- *Waits on:* nothing to begin; the move waits on M1's move, so that it is measured on the rules the game keeps.
- *If it is not ready:* when M1's move lands with no candidate world, M8's study goes ahead on today's content and the content move rides M8's move.

**M7. Prospecting, the game's own.** 5 to 8 pieces, beside the road.
- *Carries* ([designs/prospecting.md](designs/prospecting.md), which lands with its first stage): its stages S0 to S4 on today's four digging fields, each landing switched off and switched on in its own move: two layers, what the world holds and what the island has seen; the settled island charted and landfall's charting spreading with its people; a search the economy chooses, slowed by its causes (a reason to look, reach, sight and being there), not by chance.
- *Done when:* the island no longer knows every deposit from 1750, on both starts.
- *Waits on:* its design, and nothing of the compile. Deposits as fields from matter's content come at its later stages, after 1.0.

**M8. Capital as a market, built of plants (step 5).** A study, then the build; 20 to 27 pieces.
- *Carries:* plants built at their generation's size and kept for life, their bills from matter's plant bills; the market setting how many there are; the full site's auction in place of the rules of room; big works as projects that take years; saving, and a rate of interest that clears; the works' yards drawn.
- *Done when:*
  - the fixed hurdles, the shares invested, the year's room, sister works and the cell's cap are gone;
  - a late district's 150 or so like works of one kind become a handful;
  - a power station takes years to build, and the chronicle names it.
- *Waits on:* M1's move, M2's plots of ground, M3's squares, and the content move (M6), or, if that is not ready, carries it.

**M9. To 2050.** About 35 pieces.
- *Carries:* the labour core (the tasks machines take, and who owns them); machines that tend, switched on; later machines in the fields and pits; energy after coal; the car and people's journeys; pay by class, women's work, pensions and hours.
- *Done when:* the tasks' five fixed classes are gone; computing and AI are rungs in data; the pits' share of hands in 2050 is of history's order.
- *Waits on:* M8, and M4 for oil.

**M10. The sandbox whole.** About 40 pieces, beside the core. Lexi leads the interface.
- *Carries:* the language pass's other panels; the interface notes of 5 December; one window and the live start page; settings, keys and text a Steam Deck can read; a graph on hover; a session kept as state and opened without replaying (no promise across versions yet); a recipe by hand; the look of 2050, drawn as M8 and M9 make it true; lists of goods, cards and map views made for many goods, since the goods go on toward about 300 after 1.0.
- *Done when:* a stranger plays the first ten minutes at a window without the README.
- *Waits on:* nothing to begin. The look of 2050 waits on M8 and M9.

**M11. Release candidate, then 1.0.** About 25 pieces.
- *Carries:* the save's format frozen; a lost graphics device keeps the session; credits and licences; sound; three rounds of faults; Mac and Linux played at a real desk; the store's film, made from the start page's own camera paths.
- *Done when:* a save from the candidate opens in 1.0, and no test is held back or timed by the clock.
- *Waits on:* M5, M7, M9 and M10.

In all, about 250 pieces. The long chain is M1, M3, M8, M9 and M11: the core has no slack; the look and the words do. The content move (M6) sits beside M3 and joins the chain only if it is late. No date is given for 1.0: it comes when M11 is done.

## Now

- The stop: matter writes and the game computes, said in the route and on this page.
- Three pieces of M6 at once: the compile and its world, the rules for goods made together, and the move's faults with the labour report.
- Prospecting's first stage, a measurement that lands its design.
- M1's stages, in the agreed order.
- The sandbox's interface, with Lexi.

## After 1.0

1. **The political mode.** The main line of 1.x, grown from Lexi's prototypes of the game part. One idea among others: keep the families and make the law what they contend over, so the sandbox's levers become bills.
2. **Toward about 300 goods.** Matter's new families of goods come one at a time, each behind its key: copper with its sulphur first, then tin, lead and zinc, salt, soda and the acids, oil's fractions, cement, aluminium, rubber and plastics. By then the core has matter's shape and saves carry their world, so a 1.x game does not change under its player.
3. **Other worlds on the start page.** A choice of the worlds' folders, each with its own abroad and its own acts; living things made up from the planet's own history.
4. **Abroad played, not read.** Other regions of the same planet trade and send ideas, and history's table becomes one world's stand-in.
5. **Longer runs.** Past 2050, and before 1750 for an agrarian world.
6. **The ground, deeper.** Deep time, a cutaway map, rivers hemmed in by towns, foundations, land bettered by work, and owners who refuse.
7. **Reach.** Translations, the Steam Deck verified, and a signed Mac build.

## Left out on purpose

- **A date in data dressed as a cause.** Each date goes by its own cause, or stays a sourced series of history.
- **A floor under births** to hold the people up after 2050. It would be a rule added to reach a number; the fall is what the model says.
- **Realms of living things by hand rules.** They should come from the planet's own history.
- **2050's look ahead of its simulation.** No data halls before computing is simulated.
- **Deleting rules found idle.** They are switched off and kept, with their pages.
- **A promise on saves before the release candidate.** Step 5 changes what a works is.
- **A big round of faults now.** Faults in code that steps 4 and 5 rewrite would be mended twice.
- **A tutorial, sound made by a model, and scripting.**
