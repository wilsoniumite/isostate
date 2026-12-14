# Roadmap

*10 December 2026. This page says what 1.0 is, the order of the road to it, and what comes after. Every piece is described in [BACKLOG.md](BACKLOG.md). The page is rewritten when a milestone lands.*

*A draft, committed on 11 December. Stella has not yet answered its first question: whether 1.0 is the sandbox on our own history, with the political mode the first thing after it. Until she does, this page is the managing session's proposal, not an agreed plan. The week of 10 December was cut short to save the week's budget; the order from 12 December is on [backlog/handover-11-december.md](backlog/handover-11-december.md).*

![The road to 1.0, by week: ten milestones from December 2026 to May 2027](roadmap.svg)

## Where it stands

- **Version 0.3.1** (6 December). A game is a region of a made planet, played from 1750 to 2050 from one of two starts, settled or a landing. You watch it and change it by hand in the sandbox.
- **The order toward a stable core** ([BACKLOG.md](BACKLOG.md), "The order of work toward a stable core"):
  1. one set of rules: done;
  2. people by town and age: done;
  3. ways as data: roads to stage 4b; railways and canals next;
  4. knowledge and the clock: planned in 28 pieces, building from this week;
  5. capital as a market, built of plants: outlined on 6 December, not yet studied.
- **Still tied to our calendar and our world:** about 14 rules turn on at a calendar year, 39 places in the core name a good in code, and the core knows exactly seven sectors.
- **Not true yet:**
  - canals are dug (about 900 km by 1900) but not drawn;
  - carts cross standing water at dry land's price;
  - every region is farmed as if it were England, though planet 7's is two thirds dry;
  - in 2050 the pits keep 8 to 11 per cent of hands, against about half a per cent in history;
  - late in the game a works district is about 150 like works of about 80 hands each.
- **Landing this week:**
  - Lexi's rounds 41 to 70: 14 real places, the catalogue's rules, true rivers as a setting, the map views by ratio or even;
  - other worlds as data: a world is a folder of data, with every hash of our own world kept.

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

Week 1 is 10 to 16 December. A piece is three to five hours of a builder's work, and about 15 land in a week; the holidays cost about a week. Milestones overlap where they touch different files. A version still comes about once a week; the numbers run on past 0.9 to 0.10, and 1.0 is named when M9 is done.

**M0. Clear the ground.** Week 1, about 10 pieces.
- *Carries:* both landings; a rule declared in one place; sectors read from the content; the way-finder in its own module; the record's new fields for step 4; the backlog made current.
- *Done when:* a world runs from a folder at the gate; a new switch touches one place; the record no longer stops on a sector it does not know.

**M1. Knowledge and the clock (step 4).** Weeks 1 to 5, 28 pieces.
- *Carries:* the stages in the agreed order ([BACKLOG.md](BACKLOG.md), step 4), then the move.
  - Parents for ideas, and the canal as an idea, come forward into the first stage.
  - The acts become a file a world can replace.
  - Readiness a head does not hold the move: it lands alone in weeks 6 to 7, once the game's steel before 1856 is settled.
- *Done when:*
  - no idea has a year before which it cannot be found;
  - the thirteen yearly gains and the land's ramp are gone;
  - ideas come by sea on both starts, and the island alone is a choice on the start page.
- *Waits on:* M0.

**M2. Ways whole (step 3).** Weeks 1 to 9, about 30 pieces, beside M1.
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

**M3. The first century from causes.** Weeks 5 to 9, about 15 pieces.
- *Carries:* carriage in hands woken; the city, the ground and what households spend on food, all from 1750; towns that grow denser by what is built, not by the year; the small squares' stages 9 to 13.
- *Done when:* no rule turns on at a date, and there is no seam in the towns at 1900.
- *Waits on:* M1's move.

**M4. The land reads its climate.** Weeks 5 to 10, about 15 pieces.
- *Carries:* crops as data, heating and irrigation; the catalogue of living things read from the region's climate; oil and gas handed over from the rock; deeper seams and open pits.
- *Done when:* a dry region and a wet region of one planet play different centuries, and the motor vehicle runs on oil from the ground.
- *Waits on:* M1's husbandry stage, so that farming is rewritten once.

**M5. One history on every machine.** Weeks 7 to 8, 3 to 4 pieces.
- *Carries:* portable mathematics; a frozen piece of a planet for the tests; the old island maker retired.
- *Done when:* one seed gives the same people on Windows, Mac and Linux, and the tests pass on all three. It stops if a year plays more than 5 per cent slower.
- *Waits on:* M1's move and the ground's stage 2, so every hash moves once.

**M6. Capital as a market, built of plants (step 5).** A study in weeks 7 to 8, then the build in weeks 9 to 13, 20 to 27 pieces.
- *Carries:* plants built at their generation's size and kept for life; the market setting how many there are; big works as projects that take years; saving, and a rate of interest that clears; the works' yards drawn.
- *Done when:*
  - the fixed hurdles, the shares invested, the year's room, sister works and the cell's cap are gone;
  - a late district's 150 or so like works of one kind become a handful;
  - a power station takes years to build, and the chronicle names it.
- *Waits on:* M1's move, M2's plots of ground and M3's squares.

**M7. To 2050.** Weeks 13 to 18, about 35 pieces.
- *Carries:* the labour core (the tasks machines take, and who owns them); machines that tend, switched on; later machines in the fields and pits; energy after coal; the car and people's journeys; pay by class, women's work, pensions and hours.
- *Done when:* the tasks' five fixed classes are gone; computing and AI are rungs in data; the pits' share of hands in 2050 is of history's order.
- *Waits on:* M6, and M4 for oil.

**M8. The sandbox whole.** Weeks 2 to 18, about 40 pieces, beside the core. Lexi leads the interface.
- *Carries:* the language pass's other panels; the interface notes of 5 December; one window and the live start page; settings, keys and text a Steam Deck can read; a graph on hover; a session kept as state and opened without replaying (no promise across versions yet); a recipe by hand; the look of 2050, drawn as M6 and M7 make it true.
- *Done when:* a stranger plays the first ten minutes at a window without the README.
- *Waits on:* nothing to begin. The look of 2050 waits on M6 and M7.

**M9. Release candidate, then 1.0.** Weeks 18 to 22, about 25 pieces.
- *Carries:* the save's format frozen; a lost graphics device keeps the session; credits and licences; sound; three rounds of faults; Mac and Linux played at a real desk; the store's film, made from the start page's own camera paths.
- *Done when:* a save from the candidate opens in 1.0, and no test is held back or timed by the clock.
- *Waits on:* M5, M7 and M8.

In all, about 230 pieces. The long chain is M1, M3, M6, M7 and M9, so **1.0 comes in spring 2027, most likely May.** The core has no slack; the look and the words do. The date is read again after step 5's study in week 8.

## This week (10 to 16 December)

- Land Lexi's rounds 41 to 70, and other worlds as data with its two worlds (a steam world and a still one) as the tests' fixtures.
- Generalise what no later step rewrites: a rule declared in one place; sectors read from the content; the last goods tables of the old port moved into the content.
- Start step 4: the record's new fields, each works reviewed in its own month, then the first stage.
- Split the way-finder out of courses.rs, look at the roads in pictures, and begin ferries.
- Draw the canals.
- Find out whether a planet just made plays differently from the same planet read back.
- Bring the backlog up to date.
- Version 0.4.0 on Wednesday 16 December.

## After 1.0

1. **The political mode.** The main line of 1.x, grown from Lexi's prototypes of the game part. One idea among others: keep the families and make the law what they contend over, so the sandbox's levers become bills.
2. **Other worlds on the start page.** A choice of the worlds' folders, each with its own abroad and its own acts; living things made up from the planet's own history.
3. **Abroad played, not read.** Other regions of the same planet trade and send ideas, and history's table becomes one world's stand-in.
4. **Longer runs.** Past 2050, and before 1750 for an agrarian world.
5. **The ground, deeper.** Deep time, a cutaway map, rivers hemmed in by towns, foundations, land bettered by work, and owners who refuse.
6. **Reach.** Translations, the Steam Deck verified, and a signed Mac build.

## Left out on purpose

- **A date in data dressed as a cause.** Each date goes by its own cause, or stays a sourced series of history.
- **A floor under births** to hold the people up after 2050. It would be a rule added to reach a number; the fall is what the model says.
- **Realms of living things by hand rules.** They should come from the planet's own history.
- **2050's look ahead of its simulation.** No data halls before computing is simulated.
- **Deleting rules found idle.** They are switched off and kept, with their pages.
- **A promise on saves before the release candidate.** Step 5 changes what a works is.
- **A big round of faults now.** Faults in code that steps 4 and 5 rewrite would be mended twice.
- **A tutorial, sound made by a model, and scripting.**
