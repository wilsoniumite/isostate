# player things

## What the builder said

**branch**

worktree-wf_02689fa0-14e-3

**worktree**

C:/Users/wilso/Documents/GitHub/isostate/.claude/worktrees/wf_02689fa0-14e-3

**commits**

25

**blocks everybody**


**done**

- (1) Names of the land. Before: 'River near X' and nothing on the map. New file crates/land/src/name.rs names rivers (one name from mouth to source along the stronger arm), lakes, bays and gulfs, headlands, islands, summits, ranges, hills, woods, moors, fens, deserts, plains, vales and the region itself, with the word lists the towns use (moved out of towns/src/name.rs). The names hang only on what never changes, so they are not kept and the save format is unchanged. They are written on the map by size and distance, without paper under them. They are also in the find box, on cards with tooltips, in the reasons of towns ('The River Taron and another river meet') and so in stories, in towns' own names (Taronmeet by the River Taron), and at the head of the paper. Seen on three regions.
- (2) Ten ready planets on the first page beside Surprise me: Averil, Merrow, Skarn, Meander, Holm, Narrows, Fathom, Amber, Tumble, Rime. Each has a picture and two sentences read off the card of its own region. Chosen from 14 made in full, after 70 on a coarse net: the same number gives a different planet on another net, so only full ones could be chosen from. Only number and settings are carried. A click makes the planet before the player's eyes, keeps it on the shelf under its name with a picture, and offers a region. A click in the first seconds, before the physics are worked out, is carried out later. Seen working for Skarn and Averil.
- (3) and (10) Night, hour of the day and narrow focus as switches came from the former builder. I looked again and mended two faults. In 1905 a town laid for a picture had no lamps, because the picture tool looked for gas in the wrong place. And gas and electric lamps were drawn as oil lamps in every town, because scene asked what the good uses and not what it is. Now 1800 shows oil, 1905 gas and 1985 current.
- (4) The first ten minutes, walked with view --script and mended where a newcomer would be lost: the loading page says how one gets about, with the player's own keys, and what one waits for; a card of six questions about this very region stands where the panel would be in somebody's first game ('Why is Taronmeet there?' and so on); clicking through led from a question to a town's card, its story, its graph and the reasons under it. The walk is kept as crates/app/looks/first_minutes.txt.
- (5) Settings (language file, size of text, light and dark pages, inks for red and green, speed, sound, keys) came from the former builder. I looked at both themes at 100% and at larger letters on the first page and the kept games. All of them are fields of settings.toml; I read the code that keeps them and did not close and reopen the game to test it.
- (6) Packing: packing/windows.ps1, macos.sh, linux.sh, licences.py, READ-ME.txt and .github/workflows/pack.yml, which runs only by hand. The Windows script was run and made a zip of 21 MB with the program, how to start it, the credits, and the licences of 178 libraries. The new command iso-run ready makes the ten planets for a copy that brings them along, and the shelf finds planets packed beside the program.
- (7) The duplicate twins.rs and the shade between histories came from the former builder. New: a chosen town's outline goes round its streets instead of a circle, and it is there in the same picture as the click. The four lines are struck from OPEN.md.
- (8) News: deaths of a hunger or fever beyond a usual year are told while it lasts and when it is over, for each town and for the region. Marks passed downward are told (fewer than 10,000 people, half lost, three quarters lost). Stopped building work weighs 0.15 instead of 0.5. A town's story tells its hard years and its emptying even with less than two years of record. Before, the news of a region that lost 195,000 people said 'Fever took 171 lives'; now it says 'In twelve months hunger took 137,863 lives in the region, 72% of all'. News that slides in no longer lies over the item below it.
- (9) Strips: five small pictures for 25 settings of a planet, each clickable, made by tools/strips.py and carried on one sheet. The setting for detail has none.
- (11) Kept games show picture, name, planet, date, people, how they began, number of changes, histories and notes, and how old they are; they can be renamed. A save of an older form says so and can be lived again in a new game. One of another version, or one that cannot be read, is listed and left alone. Before, such a save vanished from the list, and years written by another version were deleted when the game was opened; now they are left alone or put aside in the game's folder. Tried with a program that expected a newer form. The last game's picture stands over Continue.
- Mines are called after their hill or village about as often as after their owner (works). It compiles and the smoke tests pass, but I did not see a mine named that way: those of 1750 were too small to have a name.

**not done**

- A first game does not start in seconds, as page 18 wants. A ready planet takes minutes to make the first time, and a whole region (240 by 336 km, twenty years lived before the first day) stood at 40% after about ten minutes, when I stopped it. So the way from Begin into a full-size region was never seen to its end. The questions and everything after were seen on smaller regions.
- The scripts for macOS and Linux and the workflow file have not been run. The two shell scripts were only checked for syntax; the workflow could not be parsed here because no YAML reader is installed.
- Windows packing with -Planets was not run. The command behind it was run for one planet.
- The player cannot rename rivers, hills and bays, and those names are English in every language.

**measured**

- Smoke tests on the last commit (3c-level build of the final code, copied as run18.exe): all 12 passed, in 122 s.
- One full planet made on a click: about 3 minutes (Skarn, 14 threads) and about 4 minutes (Averil, 32 threads), both on a computer at full load. The first try for Averil ran into the walk's limit of five minutes while my own smoke tests ran beside it.
- One ready planet weighs 255 to 283 MB, so ten add roughly 2.6 GB (reckoned, not packed).
- Whole region of Averil, 16 threads, others at work: 22% after 1 minute, 28% after 5, 40% after 10.
- Windows zip 21.4 MB, folder 51 MB; 178 libraries with 105 different licence texts.
- Rebuilding the program after a change: 45 s to 2 minutes.

**still wrong**

- The regions I used for news and stories starved almost at once: 204,000 people fell to 9,355 by September 1752. They were begun with one year lived beforehand instead of twenty, to save time. I did not look into it, and it says nothing sure about a usual start.
- world::FORM was not raised when villages came into what a year keeps. A game from before says it is whole on the page of kept games and only says that it is lived again once it is opened.
- The strips show one planet on a coarse net. For settings that move the continents the five pictures differ by chance as much as by the setting.
- Woods are guessed from rain and soil and not from the trees that stand there, so a wood can have a name and few trees.
- Deaths are compared with at most 35 in a thousand a year. That number and the figure of 26 in a thousand behind it are from memory of Wrigley and Schofield and need looking up.
- Names on the land are somewhat faint over dense woods.
- Tooltips and phrases may still treat plural goods as one ('oats costs'); I reworded the three phrases I met.

**other crates**

- land: new name.rs, Land::names; the names are worked out when a land is cut or fetched
- towns: names and reasons use the land's names, so towns by a named river may be called after it. Names of towns in new runs differ from before
- works: name_mine and names::of_mine
- record: papers, marks, story
- scene: labels (names of the land), the outline of a town, and which kind of lamp is drawn (index.rs)
- draw and ui: coloured pictures on pages, dark pages and inks (former builder), letters with a dark edge for names on the land
- world: FORM is public now
- board, books and the market: untouched
- Two treaties added: what the land is called, and a save of another form

**pictures**

- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/player-things/shots/b0.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/player-things/shots/k2.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/player-things/s.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/player-things/shots/q1.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/player-things/shots/b1.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/player-things/nt.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/player-things/shots/m2.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/player-things/shots/m1.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/player-things/shots/t3.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/player-things/shots/p4.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/player-things/names.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/player-things/shots/v1.png

**for the manager**

- What I would do next for the player: let a packed copy bring each ready planet with a region already begun, kept as a game of 1 January 1750, so that the first game opens in seconds. The shelf already finds planets beside the program; games would need the same and a match on region and beginning.
- Whoever changes what World::keep_year writes should raise world::FORM. The page of kept games depends on it.
- If the making of planets changes, the ten ready planets become other planets. Their pictures and sentences then have to be looked at again (README, 'Handing it to somebody').
- My scratch folder C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/player-things holds over 13 GB of planets and trial games and can go. A deletion I tried early on (old text files and planet folders of mine in there) was refused by the safety check, so I deleted nothing and leave it to you or Stella.
- target/packed in the worktree holds the trial zip from an earlier commit of tonight. The script refuses to write over it.
- The workflow file runs only when somebody presses its button on GitHub. Nothing was pushed.

## What the second pair of eyes said

**verdict**

merge, with what is named left open

**head**

ed70646dc5645bf1c7a964197216f0c83c51b699

**smoke**

passed 17.9 s  a game saved, closed and opened goes on the same: left on 1750-02-10, the same on 1750-03-17
passed 9.2 s  a world put away in the middle of a year goes on the same: 8228b0280e44ed94 on 1750-03-31
passed 13.2 s  a picture of the land and one of a page are made: 52244 and 28668 colours
passed 14.9 s  every piece is put together, whatever its size and age: 33732 shapes of 11244 pieces, 2528 MB
passed 35.1 s  one thread and eight live the same history: 1b47df8859b2502a on 1750-03-01
All of the 14 passed, in 52 s

**refuted**

- (11) 'A save of an older form says so and is not lost' did not hold for a real one. A game kept half an hour earlier, before main gave recipes and ores new fields, stood on the page as whole. 'Go on' said only 'That game cannot be opened', and Continue led nowhere. The first page stayed an empty brown sheet, because the game behind it never came. Only the number FORM was looked at, not the facts of the game. Mended.
- (4) and 'the starving says nothing sure about a usual start': the usual start is worse. Averil with the default twenty years lived beforehand has 0 people and 0 towns on 1 January 1750 in the whole region it offers. I saw that both with `iso-run run` (15 minutes, 8 threads) and through the game's own screens. In 120 by 160 km of its middle 8 people were left, later 6, and none with all that main held at one o'clock. A newcomer finds an empty country with three questions on it. The hunger is main's economy and not this branch's doing.
- (1) 'A river has its name only where it is drawn': River Bera and River Veley stood where no river was to be seen, because the width was guessed from the distance. Mended.
- 'Names on the land' were not free. Every picture looked each river's places up on the ground again, 0.2 ms from afar and 5 to 7 ms near by, half of what a picture has at 60 a second. Mended.
- (6) 'the licences of 178 libraries': 6 of the 178 (29 of 195 on a Mac) name a licence and ship no text of it. The file said it gave every one as its authors ship it. The credits pointed to folders that a packed copy does not have. Mended.
- (8) 'In twelve months hunger took ...' was told in April of a game begun in January. It says how many months now. Mended.
- (8) The report names m1.png for news that no longer overlaps, but that picture shows the overlap: it is four minutes older than the mend. The claim itself is true: three items with bodies stand clear of one another in my own pictures.
- 'I reworded the three phrases I met' (plural goods): the new first question itself asked 'What does shoes cost from place to place?'. Mended, with two more.
- (9) The strips did not show what a setting does. For most settings the five pictures are five planets that differ by chance; some are identical. In the last merge I kept the drawn row of the other builder instead.
- 'board, books and the market untouched, names differ' is true of the code, but the history differs as well: people, banks, trade and fields draw their luck by a key made of a town's name. The same region had 106,000 people at the end of 1750 with main and 85,000 with this branch. Both are the same run after run.
- '16 threads' for the whole region at 40% after ten minutes: the game took 47 whatever RAYON_NUM_THREADS said. On a full computer 120 by 160 km took 52 s a year on 47 threads and 12 s on 8.

**held**

- Names of the land come out the same every time, and one thread and eight live the same history (smoke test). 790 names for a whole region take 0.2 to 0.4 s. I read the lists of two regions and looked at pictures from 12 to 230 km.
- Ready planets: I held the sentences of all ten against the cards printed for their regions (peaks, coals, crops, goods that cannot be made). All are borne out. A planet made on a click has the same region card as one from `iso-run ready`.
- A copy with planets beside the program finds and opens Averil without making it, and offers no way to throw it away. Tried with my own folder.
- Street lamps: oil in 1800, gas in 1905, current in 1985, in their pictures; in mine of 1905 the lamps are lit. The hour of the day works at 5, 17:30, 19 and 23:30.
- Windows packing with all ten planets would not run into a limit: ten files of 270 MB zipped to 2.7 GB in 159 s and came back whole. The planets themselves were not made for this.
- The Linux script packs as it should and refuses to write over a folder. Run under Git Bash with a program already built.
- The workflow file parses, with the PyYAML in WSL.
- Years of another form are put aside and not deleted, and the history is lived again. Tried with a program that expected form 5.
- Settings: every field goes through settings.toml and comes back, new ones at their usual value. Read in the code. Both themes and 200% text looked at.
- No good, town or date is named in a rule, and every new key has its words in words/en (checked by script).
- Main and branch take about the same time for a year (19.1 and 21.3 s for 1750, with different histories).

**mended**

- A game whose goods and recipes cannot be read says so on the page of kept games, and its region can be begun again from the first day, without the edits, whose numbers may be another good's now. A game that cannot be opened leaves the first page to the planet. Seen with a real save.
- world::FORM raised to 5, because main's works, carriers and councils keep more since the merge.
- One damaged year no longer puts all kept years aside.
- Names on the land take a tenth of a millisecond a picture, and a river's name asks the rule that draws it. Works and villages too far away are dropped before their height is looked up.
- A game takes no more threads than RAYON_NUM_THREADS allows. Without the setting nothing changes.
- Water and the open sea are dark at night. The river was the brightest thing in a sleeping town.
- Licences and credits of a packed copy.
- Words: months of a hunger, plural goods, a town's fall told without 'now', a question that fits its button.
- Cards of kept games are as high as their words. A single game used to fill the whole page.
- Three merges of main. The last one met another builder's coloured pictures in draw, ui and screens. Both kinds lie on one coloured sheet now, letters have theirs to themselves, and the drawn planets beside a setting stay and can be clicked. assets/strips and tools/strips.py are gone. Treaties 63 and 64 of this branch are 68 and 69.
- OPEN.md says what is written under left.

**left**

- A first game on the ready planet begins with nobody alive (see refuted). With one or two years before the first day 74,000 to 198,000 are there, and most of them are dead within one or two years. It waits for ground of their own and one plan for the first day. Until then the ready planets should perhaps begin with fewer years beforehand.
- On the same region the program of main from before the sourced numbers stopped on 30 September 1743: 'bank 5 reckons with something that is no number'. Another run of luck lived on. Not looked into: `iso-run run --number 21 --days 1`.
- A whole region takes about 15 minutes to begin on 8 threads on a full computer, and 29 through the game. A year of a small region gets no quicker beyond 8 threads. The game still takes all but one where nothing else is said.
- What happens hangs on what towns are called (key_of(&first.name) in people, banks and trade, and in fields where a town has no key yet).
- Whether kept years can be read still hangs on a number somebody has to raise. Where that is forgotten a game says it is whole and is lived again on opening.
- The macOS script and the workflow have never run, and Linux was not built.
- Seven settings of a planet have no small pictures.
- The number 35 in a thousand for a usual year of deaths is still from memory.
- Headlines about deaths have 13 words where page 18 wants eight.

**missing**

- A first game that starts in seconds (page 18).
- A walk through a newcomer's first ten minutes from the first page to a cause. The kept script ends on the loading page, because a region takes longer than a script waits.
- Renaming rivers, hills and bays.
- Saves of one planet are not told apart by region: a card shows the planet, but not where on it.

**pictures**

- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/player-things-eyes/shotsB/b1.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/player-things-eyes/shotsJ/j3.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/player-things-eyes/shotsR/r1.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/player-things-eyes/nm3/e.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/player-things-eyes/shotsF/all.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/player-things-eyes/shotsS/f4.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/player-things-eyes/shotsP/all.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/player-things-eyes/shotsU/u2.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/player-things-eyes/shotsU/two.png
