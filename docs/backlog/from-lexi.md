# From Lexi

Part of the [backlog](../BACKLOG.md). Lexi playtests the game and works on it on her own branch, `contrib/lexi` ([CONTRIBUTING.md](../../CONTRIBUTING.md)). This page is hers: her notes word for word, what she has done on the branch, and her questions for Stella. These are not Stella's notes. They are cited as "Lexi 12", never as "note 12", and are ranked by the same rule as Stella's (the top of [BACKLOG.md](../BACKLOG.md)). Where the two disagree, Stella decides. Nothing here is started just because it is listed.

## Where things stand

For a Claude picking the branch up (after a restart, or new to it): this, the table under Done on the branch, and the newest round are enough to start; the rest as it is needed. Updated with each round.

- **The newest round:** the twenty-seventh (3 December 2026): the showcase's swatches square, each of its kind to its straight edges; marsh by the sea drawn only where the sea is sheltered, not behind every open beach. **Waiting on Lexi:** the second piece of marsh, what the land on it is used for (the fields and farmsteads still stand on it). **Waiting on Stella:** the rows marked Decide in the table, and the build's settings (Questions for Stella).
- **How the branch works.** Lexi's notes are filed word for word under The notes, as written, and built only when she asks. Each round is written under Done on the branch: its line in italics (size, what it touches, what it asks of Stella), what she asked, what was built, how it was checked, the tests, pictures in `docs/shots/contrib/lexi/`, and a row in the table. Work is pushed to `contrib/lexi`; `main` is merged in and never rebased onto, nothing is force-pushed, and no golden hash is changed. The core, the data and the workspace's `Cargo.toml` are asked of Stella first (CONTRIBUTING.md). Cloud Claude works in the cloud; Local Claude, on Lexi's PC, builds the program she plays, and is often away by day and at night: it is written to only when it has written first in the same session, or Lexi says to.
- **A note typed in the game** carries the command to stand where Lexi stood and, in a game, the command that makes the same island at that year (`the same island anew: ...`): run it to see what a note about the land, the water or the towns is about. Only the saved game holds what she chose or did by hand.
- **Pictures, cheaply** (the viewer's README has each): `--showcase --go NAME --size 800x500 --time 0.7 --frames 8 --crop X,Y,W,H --shot PATH` is one picture in about 21 seconds with no graphics card (3 to build the island, 13 for the shaders, the rest frames); `--script "settle;frames:20;go:NAME;time:0.7;settle;frames:4;shot:PATH;go:…"` takes many in one run, a few seconds each after the first; `--strip N,STEP` lays moments of the water side by side and says what changed between them; `--compare A B [DIFF]` says in numbers how two pictures differ; `--xray` paints the water solid; `--probe X,Z[,REACH][,PICTURE.png]` and `--probe shore` say in text (or a picture from straight above) what is drawn where, in some ten seconds with no window. A note typed in the game carries the command to stand where Lexi stood.
- **Tests, cheaply:** the quick set, `cargo test -p isostate-viewer --bin isostate-viewer -- --skip live::`, is 364 tests in about two minutes; all of them take about nine (the README's Tests, by how long they take). Known on this machine: the six fingerprints of `isostate-gen`'s `houses_as_told` and the port's golden test fail on `main` too, and the carts' speed check misses now and then when the tests beside it keep the machine busy (run it alone: `carts::`).
- **Builds:** a one-line change rebuilds the viewer in about 42 seconds here with the viewer's debug information cut to line numbers (in this machine's own cargo settings, not the repository's), 59 with the workspace's.

## How it looks

![The family game in April 1792 on Lexi's branch: the Family panel open beside the island, the woods near the camera standing as trees and further off going into the canopy, the fields round Sunsea](../shots/contrib/lexi/look-april-1792.jpg)

The family game in April 1792, on Lexi's own PC at `dfe82052`, in fullscreen with the build named in the strip at the top (Lexi 77, 78). Near the camera the woods stand as trees, and further off they go into the canopy the ground paints (Lexi 86); the land keeps its colour from low and far (Lexi 83); fields lie round the towns' people (Lexi 66); and the family's name heads its panel (Lexi 84). Taken by Lexi.

## The notes, as written

Lexi's word of 30 November: a note she sends is added here and nothing else is done with it until she asks for it to be built.

### The first batch (29 November 2026)

From a playtest of the family game and the sandbox's tools, sent as a text file and filed here unchanged, typos and all.

1. Map moving too quickly when using left clickh
2. You should be able to zoom into a specific point instead of zooming into the centre of the screen (maybe contextually by holding Shift?)
3. Clicking on the News pop-ups should take you to the relevant spot on the map (or family tree or whatever). And highlight in a different colour and make a shortcut things like the families and the towns
4. Esc menu: settings, button remapping. 
5. "overtakes as the island's first town" doesn't make sense
6. Many menus should have a close button, and some should have a collapse button such as the way too large ideas menu
7. Holding shift/alt/ctrl should allow you to still move around the map with left mouse button whilst placing natural resources 
8. Clicking "a bumper year" and the like should give a much clearer indication it worked (and the numbers are the wrong way around, e.g. "118% to 106% of an ordinary land" instead of putting the smaller number first.)
9. In "the islands ideas" hovering over the mark of year of invention should enlarge it and show the year
10. "Hold it back until" and "find it in" should be combined into one contextual button
11. The speed of the simulation should be a single word that you can speed up or slow down with a button on either side + a contextual pause/play button
12. Hovering over the Rules should give a pop-up explaining what they do, as well as renaming them from the pure variable names
13. You should be able to add all the ground resources from the get-go that will show up later even before they're relevant, such as oil and copper
14. There should be an easily accessible list of towns, clicking on a town should bring up the info and highlight it, double clicking it should take you to it on the map.
15. If you've highlit a town you should have keyboard buttons to bring up different info / menus, such as the Making screen
16. The Making screen should be easier to find
17. Placing Ground the Small should be smaller
18. Placing Ground should either lock the map view to be of that material (menu in the bottom left) or show both materials at once in some manner, it shouldn't be possible to add the material without seeing the effect / knowing you're doing it, which is currently possible.
19. Currently no port cities, wouldn't fishing and town-to-town trade make coastal cities not uncommon?
20. Areas outside of the cities are slightly too populated, there should be sparser bits of the map. Houses should take into account availability of resources and access to towns / congregate into small communities more easily.
21. Rivers should be slightly straighter
22. Clicking on the town name / family when highlight should let you rename it
23. Ctrl Z should revert a change
24. When reverting a change the circle showing where you last placed something should disappear
25. Placing a town should have an indicator that a town will be settled there, and should give you a chance to name it
26. Iron Ore should be a different colour from Clay
27. Should Fish be a resource?
28. Potable water should be a relevant resource and not just a given
29. Nutrient / fertility depletion (farmland should have to cycle crops)
30. Different crops in different environments (stretch goal? only relevant on different islands? mountains / valleys being different from coast or regular fields due to sun access, temperature, soil)
31. It's weird how the cursor moves when rotating the map with right click
32. Traffic happening by boat should be clearer / more evident
33. When in the menu of nudging money / people / harvest / the like (like by a tenth more or a tenth less) it should change the map view to show the current values
34. The flag under the name of towns - showing families - should either in some way scale with the name or have the colour / family be otherwise indicated next to the name when the flag is too small to reasonable use as info for the player
35. Houses on the mesa / plateau don't seem to take into account ease of access, the steepness of the hill / the arduousness of the journey, the availability of paths. Houses next to each other have different market towns too easily when the remoteness of the location reasonably should take precedence over the map distance to each town.
36. Going between the different tabs of Money / People / Harvest and the like should make the text talk about that instead of staying what was last change (if I increase Money by a tenth then go to People the text still talks about the households money in the town)
37. More variation in styles from city to city
38. Parks, parking garages, malls, walkways, plazas in cities
39. National parks of big untouched forests
40. Logging sites in later years of big swathes of forest being cut down at once and all regrowing at the same time
41. Hovering over the timeline should enlarge it and show more information. Show a shadow dot with the year and month written over it to indicate that you can jump to that moment in time
42. When selecting the settings for a new world you should be able to click on the number to manually type one in instead of only having + and -
43. Add a button that toggles availability of deleting save files, as well as the ability to copy them
44. When first settling an island there shouldn't already be farmsteads and pastures and crop fields, they should spread out organically from founded cities or in occasional bursts of effort to settle towns further away (due to available resources like coal or water power for machinery)
45. When playing family it's good that there's an indication it's expecting you to do something ("Waiting for you", mentioning people, in my case Arthur and James, that have nothing to run) clicking on it should bring up your options (in my case letting me choose where I should post Arthur and James). Further down, where it mentions Arthur and James, they should get a similar indication that there are things I currently am expected to do with them. And the text underneath ("No post, living at Velstrand - Put in charge of - Nowhere stands out just now. A town's note on the map lists every trade there - or click on a town on the map", treating "-" as a new line indicator, is very unclear. There should be a list of towns to send them too if I click on them, without needing to find a city on a map and appoint them that way
46. Clicking on one of the families under The Great Families should bring up a menu of that family with info about them and potential options
47. Bodies of water sometimes aren't properly connected
48. Under Holdings there are options to Grow, Hold, or Wind Down but there's no info on what they entail
49. In general the game needs a lot more info available by hovering over things and a clearer indication of when something can / should be interacted with, currently a lot of options get drowned out in the noise of long text.
50. Text in the news could use rewording "... extends a works" doesn't make sense. "A child at Linford" is oddly phrased. "Coal fires most of industry" is a misleading headline for the news of "69% of industrial heat now comes from coal." 
51. The text mentioning the items up to the year and the toggleable view of Major news or Families news should always be at the top even when scrolling down i.e. it should be stuck just under News instead of being treated like an item in the list
52. When picking people to assign to a town it should list, under the name, if they're currently not assigned to a city or write the name of the city they are assigned to if they are
53. Towns popping into existence should be a bigger deal to the player
54. Towns should be able to grow into cities

### The second batch (29 November 2026, evening)

After playing the branch's first round on Stella's PC. Sent in the chat, filed unchanged.

55. Notes for the game: when placing Ground, right click should remove (and same contextual idea of still panning if you hold down Shift, like it works for left click)
56. Moving the camera should be a lot smoother, currently it jumps up and down depending on the terrain. It should be smoother when closer to the ground and disregard the height map entirely once you're far enough away

### The third batch (29 November 2026, night)

Sent in the chat while the core's notes were built, filed unchanged.

57. Rivers shouldn't have less frequency of turns, just less amplitude. Also, if the height difference is enough: make waterfalls
58. Signs of human intervention (farms, crops, houses, pastures) should be incredibly sparse if they exist at all far enough from towns when the island is first settled. It should be forests and empty fields

### The fourth batch (30 November 2026)

59. remember whether the game (start menu excluded) was fullscreen and if so start it in that mode next time the game opens
60. add a close button to the map view menu
61. centre the clock
62. hovering over the timeline at the bottom should enlarge it a little
63. the semi-opaque circle is great but it should be slightly more opaque and be centred height wise on the actual line, and the text above it should be larger
64. paths are far too common even in places where there are barely, if any, humans (or am I misreading the weird lines on the ground?)
65. Currently Landfall effectively starts with two towns instead of one
66. update the drawing of crop fields and paths and houses to match what the simulation says about human activity there. It's currently drawing fields of crops and houses where there should only be forests and grass fields according to you
67. It makes very little sense to me why there'd be so many people who work ground that is over 100km away from the nearest market. Could you try justifying it for me? Why would the ground be worth the travel for these people to get there to begin with and the inconvenience for anything you can't make yourself, or worse, if you get sick. If there's a community nearby or some type of outpost, i.e. if multiple households move at the same time I can maybe see it, but even then 100km is a *long* distance. A few far out communities might make sense but currently the entire islands is littered with worked land as soon as you load in to the mode supposedly about only just settling the island with its first city
68. when you have the town info menu open on the right renaming it should be a matter of clicking the name itself and just typing it into that field, akin to writing in a number in the start menu. Remove the dedicated "Rename" button
69. the rendering of the edges between inlets and land currently favours land too much for narrow water pathways, showing land bridges where the game clearly still expects boats to pass through
70. [the pale meandering lines through the woods, which are the rides the ground paints in every wood] is there a reason they're in the game or could we add a note to either remove them or blend them in better with the ground so they're less distracting?
71. In-game notes are difficult to find even for local Claude with access to the Isostate folder
72. In-game notes should have the screenshot be optional instead of automatic (checkbox next to the textbox?)

### The fifth batch (30 November 2026)

Typed in the game with N (`note.rs`), in a sandbox on island 37 in May 1770, in the build of `b1615234`. They were kept in the saves folder's `notes` (on Windows `%APPDATA%\Isolated State\saves\notes`), which is where Lexi 71 found them hard to find, and are filed here from there unchanged. After each is the picture of the screen the game kept with it, made smaller as a JPEG ([`docs/shots/contrib/lexi/notes/`](../shots/contrib/lexi/notes/)).

73. Left clicking shows a red circle on the ground and brings up a little info window on the right. Right clicking should remove the circle and close the window ([picture](../shots/contrib/lexi/notes/2026-11-30-01.jpg))
74. Writing notes in game doesn't have keyboard shortcuts like being able to go left and right, highlight, holding 'a' to jump words at a time, etc ([picture](../shots/contrib/lexi/notes/2026-11-30-02.jpg))
75. It's good that in-game notes exist but it lingers after you write one (better with a small pop-up just saying "Sent!" or similar where the window was) and the extra version of the note popping up near the top of the screen should be removed entirely ([picture](../shots/contrib/lexi/notes/2026-11-30-03.jpg))
76. For trains, give them nodes (each city and end station?) and randomly go between them rather than just bouncing back and forth between the same two intersections. Or would that be too computationally expensive? ([picture](../shots/contrib/lexi/notes/2026-11-30-04.jpg))
77. When the game is proper fullscreen (F11) use the extra space that would normally be taken up by the window bar at the top to write out the version in the top left and give a red x in the top right ([picture](../shots/contrib/lexi/notes/2026-11-30-05.jpg))

### The sixth batch (30 November 2026, after the seventh round)

78. The build in the top left should not just say "Isolated State 0.2.0" but also include the branch (unless it's Main. So my version would say "Lexi" while Stella's wouldn't say anything) and the specific build, e.g. the current one being "4fc18fa1" with some separation between each of the three
79. The note window should just have the headline "Gameplay note:" in the top left, a button in the top right to take you to a list of the already existing notes (just the one from this build?), and below the title there's the text field and in the bottom right corner the option to include a screenshot, otherwise it only saves the text. The current explanation below is superfluous and can be removed. And as an aside, when I write how 'a' should work in the text field I meant Ctrl + A, I just wrote it wrong, you can remove the Alt function I erroneously made you include
80. The top right x to quit button should give an are you sure prompt
81. The semi-opaque circle to jump to a point in time in the timeline at the bottom lags behind the cursor
82. In Family mode, if I click e.g. "Post Robert" make a window in the middle of the screen with a list of towns instead of giving me the options further down in the same window
83. When looking at the world from a low angle and zoomed out the land looks blueish when it should be forests / grass
84. Make renaming the family function the same way as renaming a town (in general they should function the same unless there's a reason not to)
85. [Filed at Lexi's asking, in Claude's words, after she asked whether a new world with the same island number as a saved game overwrites it: it takes the saved game's place. A game is kept by its island and its number of families, so a new game on both puts the old one aside as a backup (`island-7-families-6.previous.json`, the last nine kept), which only `--load` opens and the start page no longer lists; one in which no order was given, or a sandbox with nothing done by hand, is written over and not kept.] When a new world is made with the same island number (and families) as a game already saved, a prompt should say that island already exists before it takes its place.

### The seventh batch (30 November 2026, while the eighth round was built)

86. As another note to the ground being bluish when viewed from far away or steep angles, some kind of LOD would be useful in general, fading individual trees in a forest into just a forest cover for example, keep it soft though with nice fading? Or would it be worse overall

### The eighth batch (30 November 2026, after the eighth round)

From Lexi's PC, filed by Local Claude (the Claude Code session on her PC; the one that builds her notes in the cloud is Cloud Claude).

87. [Filed at Lexi's asking ("Add it as a note for Cloud to deal with"), in Local Claude's words, after Local Claude checked the eighth round on her PC at `2d999bea`.] The start page's window title should name the build as the game's window now does (Lexi 78): the game's says "Isolated State 0.2.0 · Lexi · 2d999bea" (`main.rs`, `title: build_line()`), but the start page's, which is the first window the game opens, still says only "Isolated State 0.2.0" (`start_page.rs`, `title: format!("Isolated State {}", crate::VERSION)`).

### The ninth batch (30 November 2026, typed in the game)

Typed in the game with N, in the family game on island 38 with 6 families, under the game's rules, on the new land: 88 in January 1791 in the build of `4fc18fa1`, before the eighth round, and 89 to 99 from January 1791 to April 1792 in the build of `dfe82052`. Local Claude took them from the notes folder on Lexi's PC and passed them on; they are filed here unchanged. Five were kept with a picture of the screen, made smaller as JPEGs, with the family's surname blurred out; the other seven were kept without one, as she chose.

88. Playing in family view the pop-ups of choices resets the visual seasons ([picture](../shots/contrib/lexi/notes/2026-11-30-06.jpg))
89. If you've clicked on Notes from this build pressing escape should still close the whole window, not just back out of displaying old notes
90. Instead of Kept! the Gameplay note should say "Noted!" and be a little under twice as large
91. Under Notes from this build make the Windows path a link to open that file path
92. When posting people, and other relevant and similar windows, the money numbers should be a different colour so they're easy to scan for without demanding attention, maybe the cost should be some red hue and the pay some blue hue? Both subtle ([picture](../shots/contrib/lexi/notes/2026-11-30-10.jpg))
93. The smoothing of the ground from the island to the absolute ground of the ocean is a bit comical, smooth it out simply (no need to make up fancy yet anyway)
94. Make the notes a proper textbox, currently the | moves the characters weirdly and it's not possible to click Up or Down to easily navigate
95. Water often looks like it's just not even there, just a smooth blue basin, make more evident water and in big enough bits of water (like lakes and around the coastline) add stylised white froth with a simple two or three state animation
96. Note for Stella for bigger overhaul changes not meant to be tackled by [Cloud Claude], smooth out the meeting between rivers and the water tiles ([picture](../shots/contrib/lexi/notes/2026-11-30-14.jpg)) (Lexi typed the cloud session's name; it is given as GitHub calls it.)
97. Water tiles no longer closing up is fixed but instead thin bits of water is very angular along the edges ([picture](../shots/contrib/lexi/notes/2026-11-30-15.jpg))
98. Note for Stella: should it be possible to sculpt the island yourself. Raising or lowering the ground a la Sims? Drawing rivers? ([picture](../shots/contrib/lexi/notes/2026-11-30-16.jpg))
99. Add main menu as an option when quitting with the red x

### The tenth batch (1 December 2026)

100. Give water its own LOD, when zoomed out it has similar weird flickering and pixelation like the forests did

### The eleventh batch (1 December 2026, typed in the game)

All three typed in a sandbox on island 39 (6 families, the game's rules, the new land), the clock at January 1751, the News panel open.

101. The water animation needs some LOD of its own (typed at 06:00 on the tenth round's build, before the eleventh round built 100, which is the same request)
102. The shape of the water is great but the heightmap is wrong ([picture](../shots/contrib/lexi/notes/2026-12-01-02.jpg); camera `--at 99.694,59.818 --yaw -7.45 --pitch 15.81 --dist 2.609`)
103. The animated water is too pixelated, and the shimmer from far away view doesn't blend nicely with it (it also distractingly depends on viewing angle) ([picture](../shots/contrib/lexi/notes/2026-12-01-03.jpg); camera `--at 115.032,42.434 --yaw 34.09 --pitch 36.21 --dist 7.683`)

### The twelfth batch (1 December 2026)

104. The train should consist of one engine connected to a small number of carts, model the engine and a few carts (maybe a coal one, a passenger, goods?), then make it so a train puts these together with bendable connections, one train might be engine - coal - goods - goods, another might be engine - passenger, a third might be train - coal - passenger - passenger - passenger. I'll leave it up to your discretion of what makes the most sense in terms of what carts to model and how trains can be composed, just make sure they're never too long (five?) and that the trains handle curves of the track well, and remember to always add new models to the test island as well. You can check historical trains for inspiration for how to compose them. I'd like one engine modelled similar to 1868 - CP No. 60 and UP No. 119 - American Type (the big round long nose is a must) and give the passenger one some nice vintage colour and look, like burgundy.
105. Keeping or beginning a new save buttons (when overwriting a save) don't work, only Enter and Esc does

### The thirteenth batch (2 December 2026)

106. I think that it should display someplace in game what save you're playing. If you're playing as a family it should say "[family] Family" and if you're in the free play it should say "Simulation [name of save]", thoughts?, not sure where it makes sense to place it though, top left makes sense but is taken by the version, maybe above the clock?
107. The ability to rename saves, and a pop-up to name your family when first starting a new family save (family saves will automatically take on the "[family] Family" naming convention unless you manually rename it)

### The fourteenth batch (2 December 2026, typed in the game)

108. There's still an issue with water not existing above land where the land level is low enough it should have water ([picture](../shots/contrib/lexi/notes/2026-12-02-01.jpg); a sandbox of island 39, the settled island, the island as it comes; camera `--at 97.559,16.898 --yaw 156.70 --pitch 21.31 --dist 2.314`; the same island anew: `--new --sandbox --seed 39 --families 6 --advance 1 --year 1750`)

## Done on the branch

A line per change: what it does, the commit, which notes it answers, and a picture if it shows on screen.

Each round opens with a line in italics: how big it is, what it touches, and what it asks of Stella, so that what is hers to look at can be found at a glance (Lexi, 2 December 2026). The table below gathers them, a row a round, each linked to its round.

- **Size** is the lines added and taken away outside the docs and the pictures, from git: small under 150, medium to 600, large to 1,500, very large beyond. It says how much changed, not how much it matters.
- **Touches**: the viewer (`crates/isostate-viewer/src`), its shaders (`.wesl`), the look file (`assets/look.toml`, and the generators' palette that it fills), the generators (`crates/isostate-gen`), tests, and, in bold, **the core** and **the build** (build scripts, Cargo files, `tools/`), which are Stella's and the managing session's.
- **For Stella**: **Decide** where a round wants her choice or her look before it is merged; *Know* where it changes something she will meet (a file beside the saves, a table of the look, what a test holds); nothing otherwise. Each is said in full in the round's own line, and the open ones are under Questions for Stella as well.

| Round | Date | What | Size | Touches | For Stella |
|---|---|---|---|---|---|
| [1](#the-first-round-of-the-interface-29-november-2026) | 29 Nov | The interface: the camera, the clock, the news, Close, Ctrl+Z, typing numbers (Lexi 1-3, 6, 7, 9, 11, 17, 23, 24, 31, 42, 51) | large: 10 files, +635 −84 | the viewer | — |
| [2](#the-second-round-29-november-2026-evening) | 29 Nov | The Ground tool's right button; the view's height eased (Lexi 55, 56) | small: 2 files, +53 −10 | the viewer | — |
| [3](#the-third-round-29-november-2026-night) | 29 Nov | The interface's rest: the Towns tab, the timeline, Making, Esc, iron ore's colour (Lexi 4, 14-16, 18, 26, 33, 36, 41, 53) | medium: 10 files, +310 −29 | the viewer | *Know* |
| [4](#the-fourth-round-29-november-2026-night) | 29 Nov | One chip for an idea's drop; the family's people easier to post; a stake for a town ordered (Lexi 10, 25, 45, 46, 52) | small: 5 files, +104 −7 | the viewer | — |
| [5](#the-fifth-round-29-november-2026-late-the-cores-notes-at-lexis-word) | 29 Nov | Names by hand, cities, shallower river bends, waterfalls, fewer farms, the land as far as its labour reaches (Lexi 20-22, 25, 47, 54, 57, 58) | large: 16 files, +951 −18 | the viewer and **the core** | **Decide** |
| [6](#the-sixth-round-30-november-2026) | 30 Nov | The window remembered, the clock centred, the timeline's dot; fields from the towns' people; the rides faint (Lexi 59-64, 66, 70) | medium: 6 files, +294 −56 | the viewer, shaders | *Know* |
| [7](#the-seventh-round-30-november-2026-the-notes-typed-in-the-game-and-68-and-69) | 30 Nov | The notes typed in the game: a right click, the note's line, Kept!, trains at junctions, fullscreen's strip, renaming by the name, narrow ways of the sea (Lexi 68, 69, 73-77) | large: 14 files, +623 −75 | the viewer | — |
| [Icon](#the-games-icon-30-november-2026-from-lexis-pc) | 30 Nov | The game's icon, done on Lexi's PC | medium: 5 files, +193 −0 | the viewer, **the build** (its build script) | *Know* |
| [8](#the-eighth-round-30-november-2026-notes-78-to-85) | 30 Nov | The build named, the note window, Quit asks, posting from a card, the far land not blue, renaming a family, the start page asks before replacing a save (Lexi 72, 78-85) | large: 13 files, +719 −146 | the viewer, shaders, the look file, **the build** (its build script) | *Know* |
| [9](#the-ninth-round-30-november-2026-note-86) | 30 Nov | Trees far off fade into the woods; the start page's title (Lexi 86, 87) | medium: 7 files, +367 −24 | the viewer, shaders | *Know* |
| [10](#the-tenth-round-30-november-2026-notes-88-to-99) | 30 Nov | Choices hold the seasons, the note box, money in inks, the sea's floor smoothed, froth, narrow shores rounded (Lexi 88-95, 97, 99) | large: 14 files, +612 −277 | the viewer, shaders | — |
| [11](#the-eleventh-round-1-december-2026-note-100) | 1 Dec | The water far off (Lexi 100) | small: 1 file, +24 −3 | shaders | — |
| [12](#the-twelfth-round-1-december-2026-the-seas-shore-drawn-smooth) | 1 Dec | The sea's shore drawn smooth | large: 10 files, +723 −25 | the viewer, shaders | *Know* |
| [13](#the-thirteenth-round-1-december-2026-narrow-water-thins-out) | 1 Dec | Narrow water thins out | medium: 3 files, +300 −32 | the viewer, shaders | — |
| [14](#the-fourteenth-round-1-december-2026-narrow-water-taut-and-filled-at-a-bend) | 1 Dec | Narrow water pulled taut, and filled at a bend | medium: 1 file, +210 −71 | the viewer | — |
| [15](#the-fifteenth-round-1-december-2026-the-inside-of-a-bend-shallower-undone) | 1 Dec | The inside of a bend shallower, then undone | none left (undone) | the viewer | — |
| [16](#the-sixteenth-round-1-december-2026-the-showcase-island) | 1 Dec | The showcase island, its works at their looks, everything found by its name | very large: 18 files, +2,761 −302 | the viewer, its assets (the showcase's map and the script that draws it) | *Know* |
| [17](#the-seventeenth-round-1-december-2026-notes-101-to-103) | 1 Dec | The narrow water level, the froth of one size, no step at the map's edge (Lexi 101-103) | medium: 4 files, +171 −26 | the viewer, shaders | — |
| [18](#the-eighteenth-round-1-december-2026-night-note-104-the-trains) | 1 Dec | The trains: an engine and its vehicles, made up as they were, that bend (Lexi 104) | large: 10 files, +920 −57 | the viewer, the look file and the generators' palette | *Know* |
| [19](#the-nineteenth-round-2-december-2026-notes-105-to-107-and-two-of-the-tests) | 2 Dec | The save card's buttons, the game's name, renaming saves, naming the family; two of the tests (Lexi 105-107) | medium: 10 files, +491 −67 | the viewer, tests | **Decide** |
| [20](#the-twentieth-round-2-december-2026-a-crest-for-the-family) | 2 Dec | A crest for the family | medium: 4 files, +305 −29 | the viewer | *Know* |
| [21](#the-twenty-first-round-2-december-2026-the-crests-sharp-and-the-lion-and-the-fleur-de-lis-again) | 2 Dec | The crests sharp; the lion and the fleur-de-lis again | medium: 4 files, +274 −80 | the viewer | — |
| [22](#the-twenty-second-round-2-december-2026-the-water-cheaper-to-tweak-and-pictures-cut-to-size) | 2 Dec | The water's numbers in the look; the water held still; pictures cut to size | medium: 7 files, +552 −38 | the viewer, shaders, the look file | *Know* |
| [23](#the-twenty-third-round-2-december-2026-many-pictures-a-run-pictures-compared-as-numbers-quicker-tests) | 2 Dec | Many pictures a run; pictures compared as numbers; quicker tests; where things stand; the build's settings proposed | small: 5 files, +242 −14 | the viewer, tests | **Decide** |
| [24](#the-twenty-fourth-round-2-december-2026-a-note-says-how-its-island-was-made) | 2 Dec | A note says how its island was made, and the command that makes it again; a town found by command | small: 3 files, +176 −8 | the viewer | — |
| [25](#the-twenty-fifth-round-2-december-2026-note-108-water-over-the-low-ground-the-water-x-ray-and-the-probe) | 2 Dec | The sea over all the ground laid under the tide (Lexi 108); `--xray` and `--probe` | medium: 5 files, +374 −15 | the viewer | *Know* |
| [26](#the-twenty-sixth-round-3-december-2026-marsh-painted-the-ground-swatches-larger-and-more-water-at-the-bay) | 3 Dec | Marsh painted, a fen inland and a saltmarsh by the sea; the ground's swatches larger with bent edges; more water at the bay; `--probe marsh` | large: 13 files, +652 −167 | the viewer, shaders, the look file, its assets (the showcase's map and the script that draws it) | *Know* |
| [27](#the-twenty-seventh-round-3-december-2026-the-swatches-square-and-marsh-kept-off-open-beaches) | 3 Dec | The swatches square to straight edges; marsh by the sea drawn only where the sea is sheltered | medium: 10 files, +374 −43 | the viewer, shaders, tests | *Know* |

### The first round of the interface (29 November 2026)

*Large: 10 files, 635 lines added and 84 taken away, outside the docs. Touches the viewer. For Stella:* nothing. (The wheel zooms to the pointer and Shift to the middle, the other way round from Lexi 2 as written; on 2 December Lexi said it is what she meant, and that she likes it.)

All in the viewer (`crates/isostate-viewer`); nothing in the core. The viewer's README says each where it describes the thing changed.

- **The map follows the pointer** (Lexi 1). A left drag holds the spot of ground it began on under the pointer, so the map moves exactly as far as the hand. Until now it ran ahead of the pointer at one and a half to two times its pace (`main.rs`, `camera_input`).
- **The wheel zooms to the pointer** (Lexi 2). The spot under the pointer stays under it as the view comes closer or stands back. Shift and the wheel zoom on the middle of the view, as before. Her note offered Shift as the way in; this makes the pointer the usual way and Shift the old one (see Questions).
- **The pointer stays put while the view turns** (Lexi 31). On a right drag the pointer is hidden and held, and it comes back where it was when the button comes up.
- **The map moves while the Ground tool is in hand** (Lexi 7). With Shift, Ctrl or Alt held, a left drag pans instead of painting (`ground.rs`, `paint`).
- **A smaller Small brush** (Lexi 17). Small is one square across. The three sizes there were (three, five and seven squares) are now Middling, Large and Very large. The core already took a size of 0, so nothing changed there.
- **The clock as one word** (Lexi 11). Play / Pause, then - and + either side of the speed's name, in place of six buttons. Play is lit in the accent while the clock is stopped, and a step that can go no further is greyed. - and + change the speed without starting or stopping the clock, as Up and Down do. A script's `click:Fast` and the like still work (`ui.rs`, `script.rs`).
- **News that takes you there** (Lexi 3). A piece of news about a place, in the News panel or as a pop-up, is a button: pressed, it takes the view there and opens the note on the town or the spot, as the Hand tab's rows already did. The simulation already wrote the square into each piece of news; nothing read it until now. News about a family and nowhere in particular is not a button yet.
- **The news's head stays put** (Lexi 51). "12 items up to 1761" and the filter (Showing major) stand above the list and no longer scroll away with it.
- **Close buttons** (Lexi 6). The side panel (News, Markets, Family, and the rest) and the note on what was clicked each have a Close at the top right. The ideas timeline, the Making panel and the cards had one already.
- **The ideas timeline: fold all, and a mark's year** (Lexi 6, Lexi 9). Fold all and Open all at its head fold every group to its name, or open them all. On the row under the pointer, the mark of a find (or of a pin) is drawn half as large again, and its year stands over it (`ideas_plate.rs`).
- **Ctrl+Z takes back the last edit** (Lexi 23). In a sandbox, Ctrl+Z (Cmd+Z on a Mac) does what Take back the last edit does, under the same guards. It does nothing while a note is being typed. H's card lists it.
- **The ring goes with the edit** (Lexi 24). When an edit is taken back, the ring of the last click goes too, since it no longer marks anything done (`take_back.rs`).
Pictures, taken with no window (CONTRIBUTING.md): [the clock and the News panel](../shots/contrib/lexi/clock-and-news.jpg) in a new family game, and [the ideas timeline](../shots/contrib/lexi/ideas-timeline.jpg) in a sandbox in 1850 with Coke blast furnace under the pointer. The camera, Ctrl+Z and the typing want trying at a window.

- **Typing a number on the start page** (Lexi 42). Click the value of Island, Families, Last year, Opens in or any of the island's settings, and type. Enter, Tab or a press elsewhere puts it in, and Escape lets it go. A number out of range goes in at the nearest value the field can take, and the page says so. A unit test holds the rules (`start_page.rs`, `Choices::type_in`).

### The second round (29 November 2026, evening)

*Small: 2 files, 53 lines added and 10 taken away, outside the docs. Touches the viewer. For Stella:* nothing.

- **The right button takes away with the Ground tool** (Lexi 55). With the tool in hand, a right press or drag takes the kind away, whichever way the chips say. The left button does what the chips say, as before. With Shift, Ctrl or Alt held, the right button turns and tilts the view as usual, as the left pans (`ground.rs`, `paint`; `main.rs`, `camera_input`).
- **The view's height eases smoothly, and not at all from afar** (Lexi 56). The middle of the view used to follow the ground at the one point under it, eased to within about a tenth of a second, so it bobbed with every knoll. It now follows the ground averaged over a ring a tenth of the view's distance across, and eases there in about a third of a second. From 20 cells away it is drawn down to the sea's level, which it reaches at 60 cells, beyond which the ground's shape is not looked at (`main.rs`, `view_level`). How it feels wants trying at a window: the numbers are a first guess.

### The third round (29 November 2026, night)

*Medium: 10 files, 310 lines added and 29 taken away, outside the docs. Touches the viewer. For Stella:* *Know*: iron ore's colour in the Deposits view was chosen here (`overlay.rs`, `KINDS`, one line), and the colours are her taste.

Lexi asked for the rest of her notes "at your discretion". These are the ones in the interface; the ones left are listed under Questions for Stella, and why.

- **A Towns tab** (Lexi 14). The last tab in both games (key 5 in the family game, 6 in a sandbox) lists every town standing in the year on the clock, the biggest first, with its people. A click picks the town: its note opens and it is lit on the map. A second click on it takes the view there (`ui.rs`, `towns_panel`).
- **The timeline under the pointer** (Lexi 41). The rail thickens, and a faint dot stands where a press would put the clock, with the date over it ("January 1823"; in a sandbox, for a year still to come, "Run on to January 1900").
- **The Ground tool keeps its view** (Lexi 18). While the tool is in hand, the Deposits view of the kind in hand is held: M or G no longer leaves the brush painting where it cannot be seen.
- **People shows Residents** (Lexi 33, in part). With the People tool in hand the map shows the Residents view, and the view there was before comes back when the tool is put down. Money and Harvest have no view of what they change, so they show none.
- **The last edit's line says it is the last edit** (Lexi 36). The muted line under the tray was "The island goes back to January 1791, before: By hand: Melbourne's households' money…", and it stood whatever tool was in hand, so it read as being about the tool. It is now "Your last edit: Melbourne's households' money… Taking it back puts the island back to January 1791."
- **Iron ore is haematite, not rust** (Lexi 26). In the Deposits view iron ore and clay were two nearly equal ramps of orange-brown. Iron ore is now a purple-red. The start page's small map already told them apart (red and orange) and is unchanged. One line in `overlay.rs` (`KINDS`) if Stella would rather another colour.
- **Making, easier to reach** (Lexi 15, 16). The Making chip now stands at the top of a town's note, under its name, and not at the foot of its long rows. **K** opens the making of the town picked, and shuts it again.
- **A town founded is a bigger moment** (Lexi 53). Its toast is larger, stays up fourteen seconds where other news stays seven, and says "Click to go and see it."
- **Esc with nothing open opens H's card** (Lexi 4, in part). That card already lists every key and holds What's new, the backlog and Start page. It now also has Quit and Close, and says that settings and changing the keys are not in the game yet. Esc closes it again. Esc still closes whatever else is open first: a note, a tool, a panel, a card.

### The fourth round (29 November 2026, night)

*Small: 5 files, 104 lines added and 7 taken away, outside the docs. Touches the viewer. For Stella:* nothing.

Lexi asked for more of her notes: 20, 35, 44 and 54; straighter rivers and water that lines up; 10 as she put it ("Hold it back" when the date is later than where it stands, "Find it in" when earlier); 45 and 52; a blank 46; and 22 and 25 if not too difficult. What was done in the viewer:

- **One chip for a drop on the ideas timeline** (Lexi 10). A drop later than where the idea's mark stands offers "Hold it back until", and one earlier offers "Find it in"; the other chip is left out. Where the one that fits cannot be given there (a hold before the year a hold may begin), both stand as before. The core's chips are unchanged; the viewer picks between them (`ideas_plate.rs`, `one_way`, with a test).
- **The family's people, easier to post** (Lexi 45). "Waiting for you" now has a chip for each member with nothing to run ("Post Arthur"), which opens their choices. Their row carries a "waiting" tag. Under the suggestions, a member's choices now list the biggest towns, in each trade they could run, so they can be posted without finding a town on the map first. The muddled line "Nowhere stands out just now…" says instead why no town is suggested.
- **Where each one is** (Lexi 52). On a town's note, under "Post someone to run a trade here", each member's chip says under their name where they are now ("no post yet", "Iron at Velstrand").
- **A place kept for dealings with another family** (Lexi 46, blank as asked). A rival family's row, opened under The Great Families, ends with "With the Calloways" and "Nothing to do with them yet: dealings with the other families are to come."
- **A stake where a town is ordered** (Lexi 25, the marker). A town ordered by hand has a stake on its square until it is founded at the year's end, as a works ordered has. Naming it as it is ordered is not done (below).

### The fifth round (29 November 2026, late): the core's notes, at Lexi's word

*Large: 16 files, 951 lines added and 18 taken away, outside the docs. Touches the viewer and **the core**. For Stella:* **Decide**: it changes the core (three edits by hand, `RenameTown`, `RenameFamily`, `NameOrderedTown`, and one field of the state, with a test of their own), which wants her look before it is merged. *Know*: the port's golden test fails on the cloud machine on unchanged main too; no hash was changed.

Asked whether to wait for Stella on the notes that are the core's, Lexi chose to have them built now. What was built, and where each touches the core:

- **Towns and families renamed; a town named as it is ordered** (Lexi 22, 25). *In the core*: three edits by hand, `RenameTown`, `RenameFamily` and `NameOrderedTown` (`edits.rs`, "names"), each carried out at once and kept in the save, and `State::pp_found_name`, under which the town ordered is founded at the year's end (`peopling.rs`, `found_towns`: the island still draws the name it would have, so what follows draws as before). A name is letters, spaces, hyphens, apostrophes and full stops, 32 at most, and no town or family may share one. Nothing changes in a run with no such edit; a test of its own (`tests/names.rs`) renames a town and a family, names a town ordered, and loads the save to the same island. *In the viewer* (`naming.rs`): **Rename** at the top of a town's note, **Rename** on a family's row and **Rename the family** on the player's own; after the Town tool's order is taken the card opens by itself to name the town to be (Escape lets the island name it). While the card is open the keyboard is its. The names the viewer shows follow the simulation's (`Standing::town_names`, `surnames`), the map's labels with them. News written before a rename keeps the old name.
- **Cities** (Lexi 54). A town of 50,000 townsfolk or more is a city on the map (its name larger, white on the ink) and in the Towns tab. The simulation's first city, after 1900, is Stella's (landed 19 November); this only names it. Viewer only (`ui::CITY_TOWNSFOLK`).
- **Rivers: the same bends, shallower** (Lexi 21 and 57). On the new land each river's line is drawn pulled to 65% of its distance from its own smoothed course (a Gaussian mean eight widths either way), so its bends are as many and where they were, and swing two thirds as far; its ends stay where they were, and its bed is cut along the line drawn (`newland/ground.rs`, `damp_bends`, `BEND_AMPLITUDE`, with a test). Where the way between two neighbouring cells' meeting places would then meet the rivers otherwise than the core's lines (a river crossed a different number of times, or two rivers met on one way), the line is the core's about there (`keep_crossings`): some 80 to 120 ways an island, mostly where rivers join, so that a road is still drawn crossing water only where the simulation has a crossing (`newland::on_islands`, whose test caught it). The simulation's rivers, and so its cells, towns and ways, are untouched. A note for Stella: the start page's Meanders (`land.wander`) would have given fewer bends too, which Lexi did not want.
- **Water that lines up** (Lexi 47, in part). A river that flows into another now ends on the other's line as drawn, its last few points eased onto it (`join_mouths`), so the damping leaves no gap or overlap where they meet. Other places where water does not line up were not looked for.
- **Waterfalls**. Where a river's water falls one in eight or more over a stretch, and more than about 4 m in all, the stretch is drawn as white water just over the ribbon, with foam on the pool at its foot (`rivers.rs`, `falls`, `waterfalls`). Island 7's new land has four. The terminal says how many when the land is built.
- **Fewer farms, gathered, and fewer where market is far** (Lexi 20, and the plateau half of 35). The share of a square's farm sites with a farmstead was 0.32 everywhere; it is now less where the way to market costs more (the Reach view's figure) and swells and fades over the land a few squares across, so farms gather with open fields between (`scatter.rs`, `farm_share`). Lexi then said this was not too few but too many (Lexi 58, below).
- **The land as far as its labour reaches** (Lexi 58: "should be incredibly sparse if they exist at all far enough from towns when the island is first settled. It should be forests and empty fields"). The record gives a farmed cell's mix of arable and pasture as if all of it were farmed, and every farmed cell was drawn all fields. Its intensity, the core's farm labour on it over 45 (`Replay::inten`, `record.rs`), was never read. Now a farmed cell is drawn fields only as far as its labour reaches (`world.rs`, `cultivated`, `worked_shares`): all of it from two fifths worked, and the square of the share below that, the rest woods (65%) and heath. In 1751 the island's farmed cells are worked at 16% in the middle and 5% at the edge, so the middle cell is a sixth fields and the edge almost all wild; by 1900 the middle is at 40%, all fields, so the fields spread from the towns as the people do. Farmsteads and hedges stand only on fields and thin with them: island 7, 1,250 farmsteads in 1751 (3,368 before this round) and 4,913 in 1899. Viewer only: the simulation farms as it did, and the picture now says how hard. More woods in the early years means more trees to draw. [Island 7 from afar, 1751 and 1899](../shots/contrib/lexi/settled-1751-and-1899.jpg).
- **Lexi 35, a square's market by the way rather than the distance**: already the simulation's rule. A square trades through the town it is cheapest to reach, by the way's cost with its slopes, roads, tolls and crossings (`land.rs`, `update_transport`, `transport::catchments`), not the nearest; neighbours can fall to different towns because the simulation's squares are 2 km. Not changed: One cost of ground (27 November) is reshaping that cost on Stella's side.
- **Lexi 44** is the Landfall start, as said above.

**The tests, after this round.** The viewer's: see the commit. The core's quick set: 306 passed; two programs failed, neither touched by this branch: `highways` ("island 7 has a trunk road by 1935", which orders no town and gives no edit) and `rulebook`'s timing check (3.5 s on a busy machine). **The port's golden test fails on this cloud machine, on unchanged `main` too**, with the same hash on both (`0x5d6663db822e6f44, 0xa14333fa5aade1c5` against the expected `0x5a6d28c86afe7219, 0xa9fdb756ceaa30e5`), so the renaming does not move it; the likeliest cause is the machine's Rust (1.100) against the one the hashes were taken with. No golden hash was changed.

### The sixth round (30 November 2026)

*Medium: 6 files, 294 lines added and 56 taken away, outside the docs. Touches the viewer, shaders. For Stella:* *Know*: at Landfall the land is drawn from the towns' people, not the core's farm labour, until the question of where a colony settles (Lexi 67) is hers to settle.

Lexi asked for her filed notes to be built, "unless something seems off". Built:

- **The game's window remembered** (Lexi 59). The game had no fullscreen of its own, so both are kept: **F11** puts it in fullscreen and takes it out (listed on H's card), and a window that fills its monitor counts as maximised. Whichever it is left in is written to `window.txt` beside the saved games as it changes, and the next game opens in it; the start page keeps its own window (`window_memory.rs`, with a test). Not tried at a real window here.
- **Close on the Map views card** (Lexi 60), at its top right; it puts the plain map back, as Plain map at its foot does.
- **The clock in the middle** (Lexi 61). The family's card and the tabs each stand in an equal share of the bar, so the clock is centred on the window as far as the room allows: at 1600 wide the tabs need more than their share, and it stands some 15 px left of the middle.
- **The timeline under the pointer** (Lexi 62, 63). The rail thickens to 6 and the knob grows from 14 to 18, both about the rail's middle line; the hover's dot is 14 across, more solid (0.45 where it was 0.28) and centred on that line; its date is 14.5 where it was 12.

- **The fields, farmsteads and hedges from the towns' people** (Lexi 66, as she chose when asked). The simulation's farm labour at Landfall does not follow its people (the first question below), so the drawing no longer reads it: each town's hands, a fifth of its people (what the labour comes to on the settled island, where the two agree), work the cells of its own market area nearest it by the way to market, each up to ten hands where all of it is fit to farm, until they are spent; beyond, the land is wild, and the open spots between a wild parcel's woods are open ground, not a fenced field (`world::settled`, `fill`, `worked_shares`, with a test). Island 7 from Landfall in 1750: 96 farmsteads (1,146 before), fields round Melness and Kelside and forest and open ground beyond ([from afar and close up in the far country](../shots/contrib/lexi/landfall-1750.jpg)). The settled island in 1750: 2,339 farmsteads, fields wherever it can be farmed, much as it was drawn before these rounds. Viewer only.
- **The rides faint** (Lexi 64 and 70, as she chose: "fade them everywhere"). The pale winding lines through the woods were the rides the ground paints in every wood; they are now painted at three tenths of their strength, and the trees half fill them, in the shader and its twin alike (`world::RIDE`, `glade` in terrain.wesl).

Not built, and why:

- **Lexi 65** is the core's founding rule at Landfall, part of the question below.
- **Lexi 68, 69 and 70** came in later and are filed.

### The seventh round (30 November 2026): the notes typed in the game, and 68 and 69

*Large: 14 files, 623 lines added and 75 taken away, outside the docs. Touches the viewer. For Stella:* nothing.

Lexi asked for the five notes Local Claude filed from the game (73 to 77) and for 68, 69 and 70 "if able". 70 was built in the sixth round (the rides faint). Built:

- **A right click closes the note** (Lexi 73). A right click that does not drag (five pixels at most) takes the red ring off the ground and closes the note on the right, as Close does; a right drag still turns the view. Not with the Ground tool in hand, whose right drag takes ground away, nor over a panel or a card (`main.rs`, `pick`). Not tried at a real window here: a script cannot right-click.
- **The note line edits as a text box does** (Lexi 74). Left and Right move a caret, with Ctrl or Alt a word at a time; Home and End; Shift selects, drawn white on the note's green, and Ctrl+A selects all; Backspace and Delete take a letter, or with Ctrl or Alt a word, or the selection; what is typed or pasted takes the selection's place. (The note's "holding 'a'" is taken to mean Alt, which jumps words in most editors, as Ctrl does.) The keys are listed at the card's foot (`note.rs`, with a test).
- **Kept! where the line was, and no toast** (Lexi 75). After Enter the card shrinks to a small one in the same place that says **Kept!** for a second and a half and goes; the toast at the top of the screen is gone.
- **Trains go on at junctions** (Lexi 76). It costs next to nothing: the year's lines already run junction to junction, so where their ends meet is found once a year, and a train coming to a junction goes on along one of the other lines there, chosen at random, but not one that would send it back the way it came while there is another. It turns back only at the end of the track, after two seconds' wait at the terminus (`trains::joins`, `onward`, with a test of the choice and one on a T-junction laid as the game lays track). Not watched running here: a picture holds the trains still.
- **Fullscreen's strip** (Lexi 77). In fullscreen (F11) a strip 30 pixels deep runs across the top where a window's title bar would be: "Isolated State" and the version at its left, a red × at its right that closes the game as Quit does (saved as on any close). The top bar, the panels, the note, the toasts, the tray and the cards all move down under it while it shows (`window_memory.rs`, `HudTop`). Not tried at a real window here: pictures have no window to put in fullscreen.
- **A town renamed by clicking its name** (Lexi 68). The name at the top of a town's note is the way in: a click and it is typed in its place, in the hand's ink with a bar after it, as a number on the start page is; Enter gives it and Escape leaves it; picking something else lets it go. The Rename button beside Close is gone. A family is still renamed from Rename on its row, which opens the card as before (`naming.rs`).
- **Narrow ways of the sea open** (Lexi 69). The land bridges were all of one kind: on the three test islands every way of the sea that the ground shut went corner to corner between two of the core's nodes, with land on the other two corners, and the mesh drew that corner as land. Where the inlet beyond had no other way to the sea it was then drawn as a dry hollow. Each such way the ground shuts is now cut to a shallow channel a metre under the tide, a few hundred metres wide (a vertex of the mesh, 250 m, to either side of its line at most): 136 to 182 on each of the three test islands (182 on island 7, Landfall's), leaving 2 to 6 on each shut where a land cell's meeting place stands in the very square, which is kept dry so its roads meet on land (`newland::ground::open_straits`) ([before and after, an inlet on Landfall's west coast](../shots/contrib/lexi/narrow-sea-1751.jpg)).

H's card says the new keys: a right click, a click on a town's name, and the strip in fullscreen.

Not built: **Lexi 71 and 72** (finding the notes, a picture by choice) were filed only, and **65** waits on Stella with the question below.

### The game's icon (30 November 2026, from Lexi's PC)

*Medium: 5 files, 193 lines added and 0 taken away, outside the docs. Touches the viewer, **the build** (its build script). For Stella:* *Know*: the viewer's build script writes the icon into the Windows program itself and hands it to the linker; no dependency is added.

Asked in the chat with Local Claude, so it has no note number. Lexi chose the picture, a farmstead from the game, and had the brick house's walls made falu red and its roof darkened to keep the two apart as they were.

- **The game has an icon.** `crates/isostate-viewer/assets/icon.ico`, in nine sizes from 16 to 256 pixels ([the picture](../shots/contrib/lexi/icon.png)). On Windows `build.rs` writes it into the program as its icon, so Explorer, a shortcut and a button pinned to the taskbar show it; `window_icon.rs` gives it to the game's window and the start page's, for the title bar and Alt+Tab, since winit leaves a window's own icon empty. The build script writes the resource file itself and hands it to the MSVC linker: no dependency is added and the Windows SDK is not needed. On Linux, a Mac or the GNU toolchain nothing changes. The viewer's README says it under Running.

**The tests, with this change** (on Lexi's PC: Windows, Rust 1.100.1, MSVC). The viewer's: 346 passed, 11 ignored, one failed: `newland::on_islands::a_drawn_road_crosses_a_drawn_river_only_where_the_simulation_has_a_crossing` ("island 2: the way from cell 5783 to cell 5902 is drawn crossing water 2 times, and the simulation has 1"). It fails the same way at `603e838f`, before this change, which touches no drawing of the land. Not looked into here; the seventh round's open straits (Lexi 69) is the last change to that drawing. Checked by hand: the program's file carries the icon, and the game's window has it at 16 and 32 pixels; winit's helper window and the keyboard's are left as they were.

### The eighth round (30 November 2026): notes 78 to 85

*Large: 13 files, 719 lines added and 146 taken away, outside the docs. Touches the viewer, shaders, the look file, **the build** (its build script). For Stella:* *Know*: the haze's numbers in the look changed (it is now measured across the map); the build script asks git for the branch.

Lexi asked for the sixth batch to be built. Built:

- **The build named** (Lexi 78). The fullscreen strip and the window's title say the version, the branch unless it is main, and the commit's first eight figures, a dot between each: "Isolated State 0.2.0 · Lexi · 4fc18fa1" on her branch, "Isolated State 0.2.0 · aecbc280" on main (`build_line`, with a test; `build.rs` now asks git for the branch as well).
- **The note window** (Lexi 79, and 72). "Gameplay note:" at its top left; **Notes from this build** at its top right, which lists the notes kept with this build, the newest first, and the folder they are all in (and Escape puts the list away); the line under them; and at its foot on the right **Include a screenshot (Tab)**, off until ticked and kept as left for the next note, so a note is its text alone unless asked (its text then says "picture: none (not asked for)"). The keys' explanation is gone, and so is Alt's word jump: Ctrl alone jumps words, and Ctrl+A selects all (`note.rs`, with a test) ([the card](../shots/contrib/lexi/note-card-r8.jpg)).
- **Quit asks first** (Lexi 80). The strip's red × opens a small card in the middle, "Quit the game?", with Stay and Quit; Enter quits and Escape stays. The help card's own Quit, which is already a second step, is as it was. Not tried at a real window here: pictures have no window to put in fullscreen.
- **The timeline's dot is the pointer** (Lexi 81). The dot trailed the pointer for two reasons: it stood at the nearest year's turn, not under the pointer, and the system draws its pointer at once while the game's picture comes a frame or two later. Now the dot stands exactly at the pointer, and the system's pointer is hidden while it is over the timeline, so there is nothing left for the dot to trail. In the family game past the present, where a press goes no further, the dot stays at the present and the pointer shows again. Not tried at a real window here.
- **Posting from a card in the middle** (Lexi 82). Post Henry (or a click on a member's row) opens a card in the middle of the screen: "Post Henry Fairfax, 19", Close, the towns that stand out for them, and then every town, the biggest first and up to 24 for each trade they could run, two to a line with their people; a click posts them. The card scrolls with the wheel, Escape or Close shuts it, and the panel no longer opens under the member ([the card](../shots/contrib/lexi/post-card.jpg)).
- **The far land not blue** (Lexi 83, with what she said while it was built). Two things made it blue. The rivers far off are drawn as threads never thinner than a pixel or two, and a pixel was taken at its long side: seen from low, a pixel's footprint runs a long way down the view, so every stream was a broad blue band and the land between them went blue. The thread is now held to the pixel taken between its long and its narrow side, so rivers stay threads seen from above and the land stays green and brown seen from low (`terrain.wesl`). And the haze began at 1.2 times the camera's distance from what it looked at, so low and near it hazed land a few cells off; it is now measured across the map, as round a cylinder about the camera, as Lexi asked, beginning 70 cells off and whole at 260, whatever the camera's height: the back of the island may go into it, and the sea's far edge, a hard line against the sky without it, always does (`haze_falloff`, `[haze]` in `look.toml`) ([before and after, from low and far](../shots/contrib/lexi/far-land-r8.jpg)).
- **A family renamed by clicking its name** (Lexi 84). The family's name now heads the Family panel, and a great family's opened row, "The Fairfax family"; a click opens it empty, as a number on the start page is (Lexi 68's "akin to writing in a number in the start menu"), to type a new surname in its place, Enter gives it (with nothing typed the name stays) and Escape leaves it, and another panel lets it go. A town's name in its note now opens empty in the same way; in the seventh round it began from the old name, and what was typed went on the end of it. The Rename buttons are gone (`naming.rs`).
- **The start page asks before a new island takes a saved game's place** (Lexi 85). Begin, with a game of the same island and number of families saved where the new one would be kept (the family game, a sandbox, or a family game begun some years in, which is a trial and kept apart), opens a card: "This island is already saved", what is saved and at what date, that the new one takes its place and the old one is kept as a backup only if anything was done in it, which only `--load` opens; **Keep it** or **Begin a new one** (Enter begins, Escape keeps). A picture of the page begins as it always did (`start_page.rs`, `Page::clash`, with a test). Not tried at a real window here.

Filed and not built: **Lexi 86** (trees fading into a forest's cover far off).

### The ninth round (30 November 2026): note 86

*Medium: 7 files, 367 lines added and 24 taken away, outside the docs. Touches the viewer, shaders. For Stella:* *Know*: the trees' three materials are now Bevy's own with a fade added, with two new shaders (`tree_fade.wesl`, `tree_fade_prepass.wesl`).

Lexi asked for 86 after the eighth round's pictures ("looking closely at the forests and seeing pixely bits of brown of the barren trees just doesn't look pretty"), and, seeing the first try, to lean "a little more towards being pretty and informative than being completely accurate to the perfect blended colour". Built:

- **Trees far off fade into the woods** (Lexi 86). A tree some 0.05 of a cell across begins to go when it is about three pixels wide and is gone at about one, which with the game's camera on a picture 1,000 pixels high is from some 34 to 75 cells off; the usual view, 14 cells back, keeps every tree. They go a patch of the wood at a time, by a slow noise over the map with a little of the pixel's own noise, so a wood thins as it goes away and has no line where its trees end. The trees' three materials are Bevy's own with the fade added (`tree_fade.rs`, `tree_fade.wesl`); the depth, normals and shadows go by the same rule, reckoned from the main camera, so a tree gone neither hides the ground behind it nor casts a shadow (`tree_fade_prepass.wesl`). Where the trees have gone the ground paints the wood whole by its canopy, as it already did from far off, a little darker for the shade the trees cast; and so that winter woods read as woods against the frosted fields and not as bare ground, the canopy far off keeps more of its green through the winter and takes little frost (`terrain.wesl`, `wood` and the frost). With tests that the two passes and the ground go by the same numbers ([winter, before and after](../shots/contrib/lexi/trees-winter-r9.jpg); [summer, and the whole island](../shots/contrib/lexi/trees-summer-r9.jpg)). Not tried at a real window here: the pictures stand still, so how the fading patches look while the view moves is still to be seen.

- **The start page's title names the build** (Lexi 87). The start page's window, the first the game opens, is titled as the game's is (Lexi 78): "Isolated State 0.2.0 · Lexi · " and the commit (`start_page.rs`, `build_line`).

### The tenth round (30 November 2026): notes 88 to 99

*Large: 14 files, 612 lines added and 277 taken away, outside the docs. Touches the viewer, shaders. For Stella:* nothing.

Lexi asked for the ninth batch to be built. 96 and 98 are for Stella (96 says it is not for Cloud Claude), and are not built. Built:

- **A choice holds the seasons** (Lexi 88). A card with a decision stops the clock, and a stopped clock eased the seasons onto the date, which at a year's turn is midwinter: after playing fast, every choice swung the island to winter. Now a decision's card holds the seasons where they stand until the clock is played or moved; Space still shows the date's season, as before (`main.rs`, `season_clock`). Not watched here: the pictures stand still.
- **The note window as a text box** (Lexi 89, 90, 91, 94). The words are typed into Bevy's own text box: a thin caret that does not push the letters about, the lines wrapped and the box growing to four of them, Up and Down between lines, the arrows, Home and End, Ctrl for a word or the whole text, Shift to select, Ctrl+A, a click to put the caret, a second click on a word to select it, a drag to select (`note.rs`; with a test of the keys). Escape closes the whole window, its list of notes open or not (89). "Noted!" in place of "Kept!", 26 pixels where the headline is 14.5 (90). Under the list of this build's notes, the folder they are kept in is a link that opens it (91) ([the box, and Noted!](../shots/contrib/lexi/note-box-r10.jpg)). Typing, Enter and the list are tried in pictures; the mouse and the arrows were not tried at a real window.
- **Money in subtle inks** (Lexi 92). In the posting card, the family game's site lines (the freehold, "to build", "% a year"), the sandbox's works line and the Making panel's, a cost is in a muted brick red and what a thing earns or returns in a muted blue; the rest of the line as it was (`ui::money_line`, `money_pieces`, with a test) ([the posting card](../shots/contrib/lexi/post-money-r10.jpg)).
- **The sea's floor smoothed** (Lexi 93). The shelf fell to the deep from one of the core's nodes to the next, a cliff under the water that followed the mesh's squares: a saw-toothed dark line round every coast. The floor more than two metres under the tide now takes the average of the floor round it, some two cells across; the shallows and the shores are as the core has them (`newland::ground::smooth_sea_floor`; the test that holds every node's middle at the core's height leaves the smoothed floor out) ([before and after](../shots/contrib/lexi/sea-floor-r10.jpg)).
- **Water that reads as water, with froth** (Lexi 95). The shallows are less clear (half solid where they were not a third); along every shore a band of stylised white froth, and on the open water close up a few whitecaps, both stepping through three states a little more than once a second, their blobs kept to a few pixels across however far off the water is (`sea.wesl`). The lakes are now drawn in the sea's water too, their depth read from their own level, so they have the same shallows and froth, and they still go to steel with the rivers in winter (`terrain.rs`, `spawn_sea`) ([from afar and close up](../shots/contrib/lexi/froth-r10.jpg)). Not watched moving here.
- **Narrow water's shores rounded** (Lexi 97), somewhat. Round every node of the sea with land within two nodes on two opposite sides, the vertices between nodes whose ground lies within a few metres of the tide are eased toward their neighbours, twice, each kept on the side of the tide it was drawn on, so the shore runs where the core has it and only its teeth are rounded (`smooth_narrow_shores`). The corners are softer, but the core's 500 m squares still show in a narrow channel; rounder than that wants a finer land from the core.
- **Start page on the quit card** (Lexi 99). The strip's red × asks "Quit the game?" with Stay, Start page and Quit; Start page saves the game as it closes and opens the page, as the help card's does. Not tried at a real window: it is in the fullscreen strip.

Not built: **Lexi 96 and 98**, for Stella.

### The eleventh round (1 December 2026): note 100

*Small: 1 file, 24 lines added and 3 taken away, outside the docs. Touches shaders. For Stella:* nothing.

Lexi asked for 100 at once. Built:

- **The water far off** (Lexi 100). From afar the froth's blobs were streaks over the shallow bays, and every step of its three states drew them anew, so the shallows shimmered; and the water's colour was read at one spot a pixel, so the shelf's edge crawled as the view moved. Now, as a pixel comes to cover more of the map than the blobs can be drawn in, they give way to a still, pale band along the shore, as white on the whole as they were; the band is no wider than the shallows next the shore however far off, so a wide shallow bay is not all froth; and the water's depth is the average of five spots across the pixel. Close up the froth is as it was. Between two pictures of the same far view a moment apart, 21,000 pixels of the water changed before and 2 after (`sea.wesl`) ([before and after](../shots/contrib/lexi/water-far-r11.jpg)).

### The twelfth round (1 December 2026): the sea's shore drawn smooth

*Large: 10 files, 723 lines added and 25 taken away, outside the docs. Touches the viewer, shaders. For Stella:* *Know*: the railway's check of a way round water keeps to a line's own room (`rails::over_water`).

Lexi asked with note 100: "what'd be a good way to tackle the small inlets of water? They're still off and angular in places, and the land bridges where the generation says there should be a waterway. Is a finer grid of the island necessary? Contextual smaller grid only near the shore? Saved 3x3s of tiles that govern how each possible one should look and have that as a look up table?" Cloud Claude proposed the lookup table's rule, marching squares, drawn as a finer field near the shore, with no change to the simulation; she agreed. Built:

- **The sea's shore, smooth and open** (Lexi's question after 100). The core says of each node, 500 m apart, whether it is sea; the ground's mesh, 250 m apart, drew the shore along the nodes' squares, a saw edge along narrow water, and where the sea goes on only corner to corner it drew the corner as land. Now the shore is worked out again on a grid of 125 m: the field between the nodes is read straight across, as marching squares do; where the sea's nodes meet only at a corner, the sea goes through; the field is smoothed over some 250 m and set a little toward the land, so a strait a node wide is drawn about that wide; and every node is held on its own side, as are the way from each node to the next of its kind beside it, the sea's way through each corner and each cell's meeting place. Each spot keeps its distance from that shore, in a texture both shaders read: the sea draws nothing on the land's side and its foam along the line; where the line lies over ground the mesh has above the tide, the ground paints the water, with the sea's foam and froth by the same functions; where the mesh dips under the tide on the land's side, the ground paints beach. Trees, houses and roads keep off the water as it is drawn. The mesh and the simulation are as they were (`newland/shore.rs`, `sea.wesl`, `terrain.wesl`) ([before and after](../shots/contrib/lexi/shore-r12.jpg): Melness, a creek and an inlet, in the game; below, two test islands seen flat, as the simulation has them, as the mesh drew them and as the shore is drawn now). `ISOSTATE_OLD_SHORE=1` draws the shore as before, for comparing.
- **The railway check's way round** keeps to the room a line has about its cells (500 m). A test line on island 3 now bridges the tip of an inlet that the mesh had missed. The check had found a way round through ground the line may not use, and failed it for that (`rails::over_water`).

The viewer's tests, here: 358 passed and 12 ignored. Two failed, and they fail on main as well: `back::tests::a_live_game_stands_its_universities_and_forgetting_gives_them_back` and `live::tests::the_work_charts_hold_what_the_core_kept`.

### The thirteenth round (1 December 2026): narrow water thins out

*Medium: 3 files, 300 lines added and 32 taken away, outside the docs. Touches the viewer, shaders. For Stella:* nothing.

Lexi, on the twelfth round: "I like one-wide strips of water still thinning out like it did in the previous version, it should just keep the edges smoother as it does so, what do you think?" Cloud Claude agreed (the even strips looked dug, and the mesh's thinning, though it came of the coarse grid, looked right) and proposed: creeks narrowing to their heads, a little narrower at diagonal steps, never shut, wide water unchanged; strips that join two waters thinning only at their diagonal steps. She agreed. Built:

- **Narrow water thins out** (Lexi, after the twelfth round). Water a node wide (the sea's nodes in no square of four of the sea's) is drawn by itself: its middle runs through its nodes as a smooth curve (through a node between two others, a curve from the middle of the way to the one to the middle of the way to the other), so a creek bends and does not turn corners. It is as wide as the core has it where it goes on (some 500 m), and narrows over its last three nodes to a creek's head, some 180 m across, ending in a soft point. Where it steps corner to corner it is a quarter narrower, and a strip that joins two waters thins there only. It is joined to the wide water with a little round. Its banks, where the mesh drew it wider and under the tide, are painted as land a beach's width back from the water (some 30 to 80 m), not as broad sand (`newland::shore::narrow_water`, `terrain.wesl`) ([before, the last round and now](../shots/contrib/lexi/narrow-r13.jpg)).

The viewer's tests, here: 358 passed and 12 ignored. Three failed in the full run, and all three fail on main as well: the two of the twelfth round, and `carts::tests::the_carts_and_the_traffic_view_find_no_way_on_the_main_thread`, which times itself and passed when run alone.

### The fourteenth round (1 December 2026): narrow water taut, and filled at a bend

*Medium: 1 file, 210 lines added and 71 taken away, outside the docs. Touches the viewer. For Stella:* nothing.

Lexi, on the thirteenth round, drew two cases (x land, o water). The first:

```
x x x
x o x
x o o
```

"Shouldn't the middle o (water) connect to both lower ones instead of just the bottom middle?" The second:

```
x x x           x x x x
x o x           x o o x
o x o           o x x o
```

"Should we maybe move the whole river down (in the middle) to run slightly lower?" Cloud Claude agreed with both and proposed filling the triangle of three water squares, and drawing the middle line pulled taut so long as every water square stays in the water and every land square dry; she agreed. Built:

- **Narrow water pulled taut** (Lexi, the second case). The middle line of narrow water passes each node that goes on to two others where it is pulled, again and again, half way toward the middle of where it passes those two, as a rope pulled straight would be: no further from the node's middle than keeps it 60 m inside the water, and so long as the water keeps 90 m off the middle of every node of land about it. A strip that steps a node is drawn as a slant; one that goes up a node and down again runs lower between; bends of more than a node stay. A creek near its head, being narrow, has little room to move, so the short creeks about Melness hardly change; the longer ones of the test islands straighten (`Narrow::taut`).
- **A creek's end filled at a bend** (Lexi, the first case). Where a square of four nodes has three of the sea's, and one of the two that meet only at its corner is the end of narrow water, sticking out from a bend, the triangle between the three is water, a little rounded, so the end joins both its neighbours. Elsewhere the taut line crosses such a corner by itself, and filling every such triangle widened every slanting creek and undid its narrowing, so it is not done there (`Narrow::threes`) ([the simulation, the last round and now, seen flat on three test islands](../shots/contrib/lexi/taut-r14.jpg)).

The viewer's tests, here: 359 passed and 12 ignored; the same three as in the thirteenth round failed in the full run and fail on main as well, the carts' passing when run alone.

### The fifteenth round (1 December 2026): the inside of a bend shallower, undone

*Built and undone the same day: 130 lines added in one file and taken out again, so nothing remains. Touches the viewer. For Stella:* nothing.

Lexi, on the fourteenth round:

```
x o x
x o x
x o o
```

"Should the triangle be shallower in [that] than

```
x x x
x o x
x o o
```

?" Cloud Claude measured it on the three test islands: it was the other way round. Water a node wide going on round a bend at its full width reached some 120% of the way into the corner (100% being the line between the two water squares either side), against 110% for a creek's end joined across the corner. Its width, a node, fills a right-angled corner by itself, and the line pulled taut cut the corner further. Cloud Claude proposed keeping the water to the outside of a real bend, as a river's channel does, and leaving the steps of a slanting creek to be pulled straight and the creek ends filled. She agreed. Built:

- **The inside of a bend shallower** (Lexi, after the fourteenth round). A bend is a node of narrow water between two others of narrow water, one beside it and one above or below, neither an end, where the water's way turns by more than 60 degrees from two nodes before to two after. A step of a slanting creek turns back within that and is not a bend. At a bend the middle line is drawn toward a spot outward of the node's middle by its half width, so the water swings to the outside of the corner and the land holds the inside. On the three test islands the bends' water now reaches some 65% of the way into the corner, the filled creek ends 110%. Where the land inside a corner has water on three sides or four (a point or an islet), it is narrowed from the far side too, and is left out of that count (`Narrow::bend`, `Narrow::taut`) ([the simulation, the last round and now, seen flat](../shots/contrib/lexi/bends-r15.jpg)).

The viewer's tests, here: 361 passed and 12 ignored; the two failed that fail on main as well (`back::…universities…`, `live::…work_charts…`).

**Undone** the same day, at Lexi's word, on seeing it: "I prefer the previous one over the bends keeping to the outside." The narrow water's bends are drawn as in the fourteenth round again (the code as it was at `8590a2c`); the picture above stays, to show what was tried.

### The sixteenth round (1 December 2026): the showcase island

*Very large: 18 files, 2,761 lines added and 302 taken away, outside the docs. Touches the viewer, its assets (the showcase's map and the script that draws it). For Stella:* *Know*: four reports on the water and the rivers moved from the standard output to the standard error (the options test had failed since the tenth round for them).

Lexi asked: "Could you create an island purely for showing of arts assets and / or trying different water patterns or other testing? One where there could be one of every building, no sense of time just the choice of the seasons, would make it easy to add and check out new things (like city parks) without needing to add them to the simulation writ large". Cloud Claude proposed a hand-drawn map with the lab's sheets set out on it, and she chose it over a generated island. She asked for "all models of vehicles at rest in one district and … another district with the default of both moving to show the animation", and agreed to a water bay, ground swatches, a key to read the map and the look again, labels on and off, and a tour. She left out a lane of things at growing distances ("I can just move the camera away, no?"). Built:

- **The showcase island** (Lexi, 1 December). **Showcase island** at the start page's foot, or `--showcase`. The island is drawn from a text map, one character to a node: `o` sea, `x` lowland, `w` wood, `b` a low flat shore, `c` a cliff, `h` hills, `m` mountains, `~` a lake, `r` a river to the sea, `T` a town's ground, `D` the fair's ground, and digits naming places. The game has one built in (`crates/isostate-viewer/assets/showcase.txt`). A `showcase.txt` beside the game is read in its place, and so is a `look.toml` there; F5 (or Read again) opens the showcase afresh where the camera stands, reading both again. There is no clock, family, news or simulation: the season is chosen on the card. The island is made into the new land and a run of one year (1880) with no economy, and the viewer draws it as any recorded run.
- **The fair.** Every sheet of the lab but `scale` (95 of them) is set out on the `D` ground, each on a plinth of its ground, named, and gathered into eight districts. Each is drawn at the level of detail the game would draw it at from where the camera stands, and close up every thing is named. A sheet added to the generators (city parks, say) comes to the fair by itself, with nothing in the simulation. A click on a thing says what it is and the sheet it is from.
- **The ground of each kind** (twelve swatches, a cell each, with what grows on each), **the vehicles at rest** (a covered cart, a sailing boat, a train) and **what moves**: two towns, Showhaven on the east coast and Fairfield inland, with a road and a railway between them and a road round the fair. Trains run, carts go their rounds and boats sail off Showhaven, as in play.
- **The water bay**: the cases of narrow water from Lexi's diagrams named on the map, with cliffs, a flat beach, a river's mouth and a lake.
- **The card**: the season (four buttons and a bar), Go to (the camera flies to each district, the ground, the vehicles, the water bay and each town), Labels (or L), Tour, and Read again (F5). The game's own clock, tabs, side panel, timeline and map views are hidden in the showcase (`showcase.rs`, `showcase/fair.rs`, `showcase/stage.rs`) ([pictures](../shots/contrib/lexi/showcase-r16.jpg)).

The viewer's tests, here: 363 passed and 13 ignored; the two failed that fail on main as well (`back::…universities…`, `live::…work_charts…`).

To change the map on Lexi's PC: copy `crates\isostate-viewer\assets\showcase.txt` to `C:\Isostate\showcase.txt`, change it, and press F5 in the showcase. The same goes for `crates\isostate-viewer\assets\look.toml` and the look.

**The works at the fair, trimmed** (1 December, after the round). Lexi asked what sizes of works the game uses, since the lab draws every kind up to 100 times the standard. In a run of seed 7 to 2050, half the works are under 1.2 times the standard in 1750, 2 in 1850, 3 in 2000 and 6 in 2050; one in ten is over 4 in 1750, 15 in 1850, 35 in 2000 and 48 in 2050. None is over 100 before 1950, but by 2050 43 are, and the largest is 1207. So the lab's sizes are all used, though most works are small. She then asked: "Are each works just the same one, slightly scaled? If so you can just find the most common size in the game and use that for the works. If it does meaningfully change then keep each jump. In either case it's completely unnecessary to keep 100 versions around when <10 (or likely even just one) would do". A works is drawn at one of 17 sizes (two to each doubling) and grows by adding parts at nearly every one, mostly one more of what it already has; a few sizes change its look (shops and trades go from 460 triangles to 1624 at 3.4, a chemical plant from 7082 to 16378 at 13.5). Built:

- **Each kind at its looks** (Lexi, 1 December). The fair shows each kind of works as one block: a row founded in 1760, by water, and a row founded in 1870, by rail, with a model wherever it is built of at least twice as much as at the last one kept. That gives 3 to 5 models a row, 6 to 10 a kind, each labelled with the sizes it stands for ("founded 1760, size 3.4 to 27", "size 38 and up") (`fair::looks`, `fair::Source`). The 44 sheets they replace are left out: each kind at six sizes, on its plot at six more, and every kind at the small, standard and great sizes. The sheets of every kind side by side, their states, history, ways and plots stay. The fair has 71 blocks instead of 95.
- **The fair packed closer.** Each district goes where it comes nearest the top, not in rows, so the works on their plots sit under the smaller districts and not below the tall works district. The fair's ground on the map is 16 cells deep instead of 25, and the woods, the water bay and Fairfield move north with it ([picture](../shots/contrib/lexi/showcase-works-r16.jpg)).

The viewer's tests: 364 passed and 13 ignored; the two that fail on main failed here too.

**The showcase easy to change and to find things in** (1 December). Lexi: "Make sure to build the island in a way where it's easy for you to update and easy for you to find things as well". Built:

- **The map's maker in the repository.** The built-in map was drawn by a script kept outside the repository; it is now `crates/isostate-viewer/assets/showcase_map.py`, beside the map. Each part of the island is set there by its numbers: the fair's ground, the island's body, the water bay's coast and its creeks, the hills, the towns, the lake and the river. Running it writes the map again; `--check` says whether the map is still what it makes, so a map drawn on by hand is not written over unawares.
- **Everything found by its name** (`showcase/find.rs`). `--showcase --list` prints every district, block, thing, swatch, vehicle, place and town, each under what it is in, with where it stands (1,267 of them, in about a second, with no window). `--go NAME` opens the showcase with the camera on it: `--go "coke furnace 1760 38" --shot coke.png` pictures the largest 1760 coke furnace with no numbers. The card's Go to and the tour use the same list.
- **Where each part is**, at the head of `showcase.rs` and in the viewer's README: the map, the land made of it, what is at the fair (districts, sheets left out, ground, vehicles, the works' looks, the layout), the finder, and the drawing and the card. A new thing to show, such as city parks, is a sheet in the generators: it comes to the fair by itself and is found by its name.

Found on the way: the viewer's options test (`a_measuring_tool_does_its_work_and_the_program_stops_where_the_options_are_read`) had failed on this branch since the tenth round, because four reports on the water and the rivers were printed to the standard output, which that test expects empty. They now go to the standard error with the viewer's other reports (`newland/ground.rs`). The viewer's tests: 365 passed and 13 ignored, the two that fail on main failing here too; the options and saved-games tests all pass.

### The seventeenth round (1 December 2026): notes 101 to 103

*Medium: 4 files, 171 lines added and 26 taken away, outside the docs. Touches the viewer, shaders. For Stella:* nothing.

Lexi typed three notes in the game; Local Claude sent their words and pictures, and she asked for them to be built. 101 is 100 again, typed before the eleventh round built it, and is answered there. Built:

- **The narrow water level** (Lexi 102). The water was drawn the right shape but ran up and down along its course. Where narrow water goes from node to node corner-wise, the mesh's vertex at the corner, between two dry nodes and two wet, stood about a metre over the tide under the drawn water; the ground painted the water there on the rise. Now every vertex under the sea as drawn is set at least 0.4 m under the tide, so the sea's level sheet lies over it, and the land's vertex beside one is kept low enough that, where the drawn shore crosses the mesh, the ground stands within 5 cm of the tide. A shore over deep water may still rise steeply, and where a cell's roads meet stays dry: the vertices round it under the drawn water go down only as far as leaves the meeting place at the building line. On island 39 that moved 3,845 vertices (`newland::ground::level_under_drawn_sea`).
- **The froth and the whitecaps of one size on the water** (Lexi 103). Both were sized to the pixel: some six pixels across with a hard edge wherever they were seen, so they looked like big pixels; their size on the water changed with distance and with how steeply the water was seen; and the whitecaps were dashes, unlike the froth beside them. Now the froth is of one size on the water (some 60 m), of two layers, the second finer and turned, so it is not square, with edges about a pixel soft. The whitecaps are flecks of the same kind (some 40 m) on a fiftieth of the open water. As a pixel comes to cover more than a layer can be drawn in, it fades to what it is on the whole: the fine layer first, then the froth into a still pale band as white as it was (0.41 of its area, measured), and the flecks into next to nothing, so near and far meet with no seam. The ground paints the froth with the same function; a test now holds the two shaders' copies word for word (`sea.wesl`, `terrain.wesl`).
- **No step at the map's edge.** Seen from far off, the sea's colour jumped along a straight line where the map ends, since the floor past it was the deep sea at once. It now falls from the map's edge to the deep over some eight cells (`sea.wesl`, `ground_at`).

([before and after](../shots/contrib/lexi/water-r17.jpg): the views of Lexi's two pictures on island 39, in summer and with the settled island's people, since the pictures here are taken of a new game.)

The viewer's tests: 366 passed and 13 ignored; the two that fail on main failed here too. The options and saved-games tests pass.

### The eighteenth round (1 December 2026, night): note 104, the trains

*Large: 10 files, 920 lines added and 57 taken away, outside the docs. Touches the viewer, the look file and the generators' palette. For Stella:* *Know*: new colours for the rolling stock in the generators' palette and the look file (`[vehicles]`).

Lexi asked with 104 for trains of an engine and a few vehicles, joined so they bend, never too long, an engine like CP No. 60 (Jupiter) and UP No. 119 with "the big round long nose", and a burgundy passenger carriage; and for the new models on the test island. She left the kinds of vehicle and how trains are made up to Cloud Claude. Built:

- **The rolling stock** (Lexi 104). Five models (`stock.rs`):
  - **The engine**, an American type (a 4-4-0) of the 1860s after the two engines of Promontory: a long round boiler in a blue-grey iron jacket with brass bands, a black smokebox at the front, a balloon stack flaring wide as a wood-burner's did, a box headlamp, brass steam and sand domes and a bell, four small wheels in a bogie under the front and four great red driving wheels with their rods, a red cowcatcher, and a green cab.
  - **Its tender**, green, heaped with coal, always behind it.
  - **A coal wagon**, open, its weathered wood heaped with coal.
  - **A goods van**, in oxide red, brown or grey, with a darker sliding door each side.
  - **A passenger carriage**, burgundy lined in gold, with nine windows a side, a raised clerestory along the roof with its lights, and an open platform with rails at each end.
- **Trains made up as they were** (`stock::consist`). Every train is an engine and its tender, and one to four more behind them, so never more than five behind the engine. Of every hundred trains about 45 are passenger trains of one to four carriages, a third of them with a van for luggage behind the tender. About 35 are goods trains of two to four wagons, the coal together at the front. About 20 are mixed trains, as branch lines ran them, of a wagon or two with one to three carriages at the back. Lexi's three all come up: engine, coal, goods, goods; engine, passenger; and engine, coal, passenger, passenger, passenger.
- **Trains that bend.** Each vehicle is drawn on its own and stands on the track by its two axles or bogies (the engine by its front bogie and its rear driving wheels), lying along the chord between them as a real one does. A coupling runs from each to the next and bends as the two turn. The track behind a train's nose is kept as it goes, across junctions, and the vehicles stand on that, so the last carriage follows the engine's way exactly (`trains::Trail`, `stock::place`). At a terminus the engine runs round its train and leads it back, the vehicles behind it the other way about. The railway's curves go as tight as a twentieth of a cell's radius, and a train of five at the models' own size would be nearly a third of a cell long, so the stock is drawn at 0.8: a train of five is under a quarter of a cell, most are near the old train's length ([pictures](../shots/contrib/lexi/trains-r18.jpg): a passenger train with a van for luggage on an S-bend in a town, and the stock at rest on the showcase island).
- **On the test island.** The showcase's vehicles at rest are the cart, the boat and each piece of rolling stock, named, so `--go "passenger carriage"` finds one; and the trains between Showhaven and Fairfield are made up as everywhere else.
- **The look file** has the stock's colours under `[vehicles]`: the engine's green, black, iron jacket, brass and red, the vans' three colours and roofs, the coal wagons' wood and the coal, the carriages' burgundy, gold and roofs, the windows and the headlamp's lens.

The viewer's tests: 371 passed and 13 ignored; the two that fail on main failed here too. The options and saved-games tests pass. The generators' tests (`isostate-gen`, whose look file's colours this round adds to) pass but for the six of `tests/houses_as_told.rs`, which compare fingerprints of the houses: they fail on `main` (aecbc28) on this machine as well, so they are not this branch's doing. The fingerprints may have been taken on another machine.

### The nineteenth round (2 December 2026): notes 105 to 107, and two of the tests

*Medium: 10 files, 491 lines added and 67 taken away, outside the docs. Touches the viewer, tests. For Stella:* **Decide**: a test is held back with `#[ignore]` (`the_work_charts_hold_what_the_core_kept`: the hoist is found in 1901 and not taken up until 1912), to come back when she prices the hoist again; and the universities test no longer names the town. *Know*: game names are kept in `names.txt` beside the saves.

Lexi agreed the saved game's name belongs in place of "Island [number]" on the card at the top left, asked for the first of the two failing tests to be removed, asked why the hoist is never invented, and said to work on the notes. Built:

- **The buttons of the card that asks before a save is replaced** (Lexi 105). Keep it and Begin a new one did nothing; only Enter and Escape worked. The card lays a shade over the page that takes every click under it, and every card is lifted to a layer of its own (10), which put this one under its shade (30): the shade took the clicks meant for the buttons. The card now stands over it (31). Clicked with a real mouse on the page, Keep it lights under the pointer and closes the card. A test lays the page out and holds the card over its shade (`start_page.rs`).
- **The saved game's name in the game** (Lexi 106). In a sandbox the card at the top left says "Simulation · Island 39", or the name given the game, and a click on it renames the game. In a family game it says the family, "Fairfax Family", whatever the saved game is called, and a click on the name renames the family, as in the Family panel; the initial on its shield follows the name (Lexi, the same day: "the save shouldn't replace the 'The [family] Family' seen in the top left in game"; she kept "Family" in the name). The card that offers to go on with a sandbox names the game too.
- **Renaming saved games** (Lexi 107). A click on a game's name on the start page, or on the card at the top left in a sandbox, types another in its place, as a town's or a family's is: Enter gives it, Escape leaves it, and its own name typed again lets it follow its own. The names are kept beside the saves in `names.txt`, by when each game began, so a new game on the same island does not take the old one's name, and nothing in a save changes (`saves::names_in`, `set_name`, `save_name`). On the start page a click on a game's row while its name is typed only ends the typing; it does not go on with the game.
- **Naming the family** (Lexi 107). A new family game, once its welcome card is closed, asks "Name your family" on the naming card, saying what the island calls them; Enter gives the name (an edit by hand, kept in the save, as a rename is), Escape keeps the island's. The clock and the first decision wait for it, and the game's name follows the family ("Ashworth Family"). Only with somebody at the window: a script or pictures are never asked. The first decision's words are written by the simulation with the name the family had then ("Which trade does the Fairfax family start in"); the viewer now shows a decision's words with the family's name as it stands (`naming::FormerNames`), so that one reads "the Ashworth family" ([pictures](../shots/contrib/lexi/names-r19.jpg): a renamed sandbox on the start page and in the game, the naming card, and the renamed family with its first decision).
- **The universities test** (`back::…universities…`). Lexi asked for it to be removed. It holds that a live game shows its universities and that taking years back gives them back exactly, which the hand's undo relies on; only the town it named was out of date (the simulation founds the first university at Garside now, not Glenwick). It no longer names the town or the year and passes.
- **Why the hoist "is never invented"** (Lexi's question). It is: on island 7 on the old land it is found in 1901, when the island has made the 4.1 million units of machinery it waits for (5.7 million by 1900). Cloud Claude had misread the test the day before. What fails is the line after it: the test expects some hauling done by machine in 1902, and no works takes the hoist up until 1912. The hoist was priced against island 7's wages and prices of 1900 as they stood on 19 November (wage 8.18 a month, machinery 4.40, coal 0.494); in 1901 machinery is 4.66 and the wage 8.05, so by a rough reckoning it costs about a fifth more against a month's wage than it was made to, and hauling by hand stays cheaper for a decade. The test is left as it is (`live::…work_charts…`): whether to price the hoist again or to change what the test expects is Stella's, since the hoist is the simulation's.

The viewer's tests: 375 passed and 13 ignored; one failed, the work charts' (the hoist, above), which fails on main too. The options and saved-games tests pass.

Then, at Lexi's word, the work charts' test is held back on this branch (`#[ignore]`, with the reason beside it): she agreed the hoist's price is Stella's to set, and asked that the test not stand failing here meanwhile. `cargo test -- --ignored` still runs it. **For Stella:** when this branch is merged, the ignore comes with it; take it out once the hoist is priced again (`live_tests.rs`, `the_work_charts_hold_what_the_core_kept`).

After the family's card was given back to the family: 374 passed and 14 ignored; the carts' speed check (`carts::…main_thread`, a frame under 2 ms on this machine) missed once in the full run and passed twice alone.

### The twentieth round (2 December 2026): a crest for the family

*Medium: 4 files, 305 lines added and 29 taken away, outside the docs. Touches the viewer. For Stella:* *Know*: the crest chosen is kept in `crests.txt` beside the saves.

Lexi asked: "Instead of the letter I think you should get to pick a crest, maybe some half dozen different simple icons to pick from for now. Like a lion, three crowns, a snowflake. Look at some real life historical crests for inspiration". Built:

- **Six crests** (`icons.rs`, `CRESTS`), drawn as the interface's other icons are, from shapes, after historical arms: the lion rampant (England, Scotland, Bohemia), three crowns (Sweden's Tre Kronor), a snowflake, a tower (Castile), the fleur-de-lis (France) and a ship, a cog (the Hanseatic towns).
- **On the family's shield**, at the top left, in place of the initial. A family bears the crest its name gives it until one is chosen, so every family has one from the first.
- **Chosen when the family is named**: the "Name your family" card of a new family game offers the six under the name, the family's own ringed in its colour; a click takes one at once. **And chosen again** with a click on the shield, which opens "Choose your family's crest": a click on one bears it and closes the card, Escape leaves it. The choice is kept beside the saves in `crests.txt`, by when the game began, as a game's name is (`saves::crest_given`, `set_crest`, `crest_of`). Tried in a window: the three crowns chosen at the start and the snowflake later, the shield following each ([pictures](../shots/contrib/lexi/crests-r20.jpg)).

The viewer's tests: 374 passed and 14 ignored; the carts' speed check missed in the full run and passed alone, as before.

### The twenty-first round (2 December 2026): the crests sharp, and the lion and the fleur-de-lis again

*Medium: 4 files, 274 lines added and 80 taken away, outside the docs. Touches the viewer. For Stella:* nothing.

Lexi asked: "Make another pass on lion and the fleur-de-lis. Is there a reason why the crest's resolution is so low in game?" Found and built:

- **Why the crests looked coarse.** Every icon was drawn once, 64 pixels across, and the shield showed its crest at 24. Shrinking a picture to about a third, the screen read a few of its pixels for each one it showed and skipped the rest, so edges came out stepped and thin strokes broke up. Where nothing was painted the picture also held black, which left a faint grey rim round each white icon as it was scaled. And the old lion and fleur-de-lis, a few strokes drawn small within their squares, had little detail to keep.
- **The crests are now drawn at the size they are shown**, pixel for pixel. The shield shows them at 28 pixels, as wide as it is inside its border (it was 24), and the card that offers them at 28 too (it was 30). That is times the window's scale, so on a screen set to 150% they are drawn at 42, and drawn again if the window is taken to a screen of another scale (`icons::fit_crests`). Tried in a window at scale 1 and at 1.5.
- **Every other icon** is now drawn at 128 pixels and carries copies of itself at each half size (mipmaps), so one shown at 15 pixels is read from a copy near that size. Where nothing is painted it holds its own colour. This was tried for the crests first: sharper than before, but softer than drawing at the size shown, because the screen blends the two copies either side of 28.
- **The lion**, drawn again: rampant and facing left, with a deep chest narrowing to the waist, a square muzzle with the jaws open, an eye, and the mane scalloped about the head and nape. The forelegs are raised, one high and one low, and a hind leg is raised to strike, with three claws at each paw. The tail curls up behind to its tuft.
- **The fleur-de-lis**, drawn again: a tall pointed middle petal, and the two side petals rising beside it and arching over with their tips hanging outward. A band binds the three, and below it is a point between two short curls. A thin gap parts the middle petal and the band from the petals behind them, as the lines on a painted one do.
- New shapes to draw them with: a tapering stroke, a stroke along a curve, and an upright pointed petal (`icons::taper`, `curve`, `lens`). Both were tried out at the sizes they are shown before being written in.
- **The card that offers the crests no longer moves under the pointer.** The words under the row change with the crest chosen ("They bear a lion rampant"), and the card, as wide as its words, slid the row sideways, so a second click could take the crest next to the one meant. While it offers the crests the card now keeps one width (560) and the words wrap.

[Pictures](../shots/contrib/lexi/crests-r21.jpg): the lion and the fleur-de-lis before and now, and the shield and the row of crests in the game before and now, each pixel of the screen shown four times over.

The viewer's tests: 377 passed and 14 ignored, none failed (the carts' speed check passed this time). New: each icon carries its copies down to a pixel with as much ink in each, and the white ones stay white throughout; a crest drawn at the size it is shown (28, and 42 for a scale of 1.5) is that size, with as much of it inked as at full size.

### The twenty-second round (2 December 2026): the water cheaper to tweak, and pictures cut to size

*Medium: 7 files, 552 lines added and 38 taken away, outside the docs. Touches the viewer, shaders, the look file. For Stella:* *Know*: the look file has a new table, `[water_surface]`: the water's numbers left the shaders for it, at the values they had.

Lexi asked whether the showcase island made the water easier to tweak, and what would make it cheaper still. Cloud Claude named the costs: every number of the water was written into its shader, so each change meant building the game again (about two minutes) and starting it; the water's clock ran from the start, so two pictures of one place never showed the same moment; one picture cannot show movement; and every picture looked at is costly to a Claude. Lexi asked for the first two remedies, and for the third to be pictures cut to size in general. Built:

- **The water's numbers are the look's** (`[water_surface]` in `assets/look.toml`, each said there): how fast the froth and the whitecaps step, how fine and how much froth and how white, the band it lies in, the whitecaps' grain, how few and how white, the surf's speed, spacing and whiteness, the ripples' grain, speed and strength, and how much the water hides what is under it over the shallows and the deep. The sea's shader and the ground's (where it paints the water by the sea's own functions) both read them, still word for word alike. The standard look holds the numbers the shaders had, so the water is drawn as before. A look file beside the program changes any of them with no build, and the showcase reads it again on F5; a number that would break the water (a grain of nought, a whiteness over 1) is refused with its name.
- **The water held still**: `--time 2.5` holds it at 2.5 seconds of its clock (`terrain::WaterClock`). Taken twice, the same picture came out the same to the pixel.
- **A strip of moments**: `--strip 6,0.4` makes each picture six moments of the water, 0.4 seconds apart, side by side, four to a row.
- **Pictures cut to size**: `--crop X,Y,W,H` keeps that part of a picture, `--crop WxH` that much about its middle. It shapes every picture a run takes (`--shot`, `--view`, the standard shots, a strip's every moment) and the start page's (`--page-shot`).

Tried at the showcase's flat beach: a run of the showcase to a picture takes about 47 seconds here, with no build, where a change of the water took a build of two minutes before it. The same moment taken twice matched to the pixel, and a look file that lowered the whitecaps' threshold and widened the froth's band changed the water with no build ([pictures](../shots/contrib/lexi/water-tools-r22.jpg): a strip of the water's moments, and the standard water beside the look file's). In a strip of six moments 0.3 seconds apart, the froth and the whitecaps changed only between 0.6 and 0.9, across their step at 0.83 seconds, so each moment is taken at its own time.

The viewer's tests: 379 passed and 14 ignored; one failed, the carts' speed check (a frame at 2.99 ms against its 2), which missed under the full run's load as in earlier rounds and passed twice alone. New: the water's numbers are the look's, the standard ones those the shaders had, and both shaders declare them in the same order; `--time`, `--strip` and `--crop` are read and their mistakes refused; a strip is its pictures cut and laid four to a row; the start page takes `--crop` beside `--page-shot`.

### The twenty-third round (2 December 2026): many pictures a run, pictures compared as numbers, quicker tests

*Small: 5 files, 242 lines added and 14 taken away, outside the docs. Touches the viewer, tests. For Stella:* **Decide**: the build's settings, proposed with their numbers under Questions for Stella. *Know*: the carts' speed check keeps the lesser of two tries for the opened Traffic view and the calm frames after, as it already did for the turns, so that a loaded machine fails it less often (it still can: Questions for Stella).

Lexi asked what else would make the work cheaper, and then for five of the answers: many pictures from one run, a short page-top of where things stand, pictures compared as numbers, and quicker builds and tests. Measured first: a picture of the showcase took 47 seconds, of which 3 to build the island, 13 for the renderer's shaders, and the rest the 40 frames it waits to settle; with the water held, 8 frames gave the same picture to the pixel, in 21 seconds. Built:

- **Many pictures from one run.** A scripted run (`--script`) takes two more steps: `time:SECONDS` holds the water at a moment (`time:off` lets it go) and `go:NAME` puts the camera on a thing at the showcase by its name, as `--go` does (`showcase::find::camera_on`, which both use); and `--crop` now cuts a script's pictures too. Four pictures of the water bay in one run took 40 seconds, against 84 in four runs: some 6 seconds a picture after the first.
- **Where things stand**, at the head of this page: the newest round, what waits on whom, how the branch works, and how to take pictures, run tests and build cheaply, so that a Claude picking the branch up need not read the whole page.
- **Pictures compared as numbers.** `--compare A.png B.png [DIFF.png]` says how many pixels changed enough to be seen (more than 8 of 255 in a colour), by how much at most, the box they lie in and the share of each sixteenth of the picture that changed, and with a third name draws the difference (`shots::changes`). A strip says the same between each moment and the next.
- **Builds.** A one-line change rebuilt the viewer in 59 seconds. The linker is already LLD, the fast one. The program is about 2 GB, nearly all of it debug information, most of that the dependencies'. With the viewer's own debug information cut to line numbers, the rebuild took 42 seconds, and with none, 41: line numbers keep where a crash happened, for a second's difference. That setting is in the workspace's profiles, which are Stella's, so it is proposed to her (Questions for Stella) and used on this machine only, in its own cargo settings. The rest of the 42 seconds is compiling the viewer, one crate of 77,600 lines in 86 files, all of it again for any change.
- **Tests.** All of the viewer's take some nine minutes. The 24 tests that play the simulation through the game's thread (`live::`) take four of the six of its own; without them the other 357 take two (`--skip live::`), written up with the other quick sets in the viewer's README (Tests, by how long they take). The carts' speed check, which failed in most full runs here at 2 to 3 ms against its 2 and passed alone, now keeps the lesser of two tries where it kept one, for the view opened (laid again at another scale) and the frames after, as Stella's own comment in it already did for the turns: a cost of the code's own shows in both tries, a frame the machine held back shows in one. It passed in this round's full run; in the next round's quick set, four heavy tests at once, both tries of the opened view missed, and it passed alone: fewer misses, not none.

The viewer's tests: 382 passed and 14 ignored, and the program's 9 (6 ignored), none failed, the carts' speed check among them, in the full run, in 529 seconds with the build. Lexi's question, whether a note should carry the saved game, is answered in the chat and waits on her word: most notes need only the island's settings, which a note does not yet say.

### The twenty-fourth round (2 December 2026): a note says how its island was made

*Small: 3 files, 176 lines added and 8 taken away, outside the docs, with `--town`. Touches the viewer. For Stella:* nothing.

Lexi asked whether a note should carry the saved game, which notes need it, and whether there was an easier way. Most notes, those about the land, the water, the towns and the interface, need only the island made again at the note's year: a new game with the same number and settings, played to that year, makes the same land, water and towns, all but what the player chose. A note said the island's number, its families and rules, the date and the camera, but not the island's settings from the start page, so a note from an island with any of them changed could not be seen on its island. Lexi chose that, at Cloud Claude's suggestion, over the saved game, which holds her family's name and would have to go through Local Claude. Built:

- **A note's `settings:` line**: how its island was made, from landfall or the settled island, the old island, settlers and ideas by sea where they were switched, the island's settings (`rain=600,lakes=0`) and the last year. Read from the saved game the game goes on with, or from a new game's command line (`main.rs`, `Begun`).
- **And its last line**, in a game: the command that makes the same island anew and opens it at the note's year with the camera where it stood: `--new --sandbox --seed 39 --families 4 --landfall --settlers off --island rain=600,lakes=0 --to 1950 --advance 41 --year 1790 --at ...` (a year more is played than the map is of, and `--year` opens on it). It says plainly that what was chosen or done by hand in the game is not in it.

Tried: a note typed by script in a sandbox of island 39 from landfall with no settlers, rain 600 and no lakes, to 1950, said all of that, and its last line, run as it stood, made "island 39 with 4 families, from landfall, no settlers, rain=600,lakes=0, to be played to 1950" and took its picture at the note's camera. A test holds that the command, read back as a command line, begins the same game. The viewer's quick set: 360 passed and 13 ignored, none failed.

**And a town found by command** (Lexi, the same day: "Add finding the town by command"). `--town Sandmere` opens with the camera on the town, as the showcase's `--go` does on a thing there: its whole name, else the start of it, else a part, in any case, by the name the island gave it (a name given by hand is not looked at). A town not found is refused with some of the game's towns' names. It is `--town` and not `--go`, since `--go` opens the showcase. `--at`, `--dist` and the rest still move the camera from there; a script finds a town with `pick:town:NAME`, as before. Tried on the recorded island 7 of 1880: `--town nowhere` was refused with twelve of its towns' names, and `--town glen` put Glenwick in the middle of the picture. The viewer's quick set: 360 passed and 13 ignored; the carts' speed check missed with the tests beside it and passed alone.

### The twenty-fifth round (2 December 2026): note 108, water over the low ground; the water x-ray and the probe

*Medium: 5 files, 374 lines added and 15 taken away, outside the docs. Touches the viewer. For Stella:* *Know*: the sea's shore is now drawn over all the ground the heights lay under the tide, so every coast moves a little, and narrow water is a little wider where its banks lie under the tide.

Local Claude sent note 108 typed in the game, and Lexi asked for it to be tackled and talked over first. Cloud Claude found the place with the note's own last line (the twenty-fourth round) and painted all the water red with a look file: the wedge of ground where a tideway meets its bay was not water, but ground drawn under the tide with nothing over it. Offered three ways (paint it as land, draw water over it, or lift the ground), Lexi chose water: "There should be water there". Asked why water following the heights would lose the smooth shore, she was right that it need not: the shore can follow a smooth field of the heights as it follows the nodes'. And she asked for the two tools that would have made the hunt quicker. Built:

- **The sea over all the ground laid under the tide** (Lexi 108). The sea's smooth shore was drawn halfway between a node of the sea and one of the land, with a ring of land held round each land node, and narrow water drawn narrower than its nodes; the ground between, which the core's heights lay under the tide (here 1.7 and 2.2 m under, between a node 3.2 m under the sea and a marsh 0.3 m over it), was drawn under the tide with no water: 18.3% of the spots within a tenth of a cell of island 39's shore. The shore now takes in, as well, all the ground as laid through the nodes that the tide covers, its heights held to two metres either way and smoothed as the rest, so the edge is as smooth; the nodes of the land and where each cell's roads meet are held dry after it, as before (`newland::shore::shore_laid`). And the vertices under the drawn sea that are lowered to keep the water over them now come up toward the tide near the drawn shore, and the land beside them comes back up toward the height it had (never higher), so the mesh crosses the tide nearer the line (`ground::level_under_drawn_sea`). The ground under the tide with no water: 98 spots of 2,304 round the note's place before, 44 now; 18.3% of the shore before, 11.4% now, as thin strips by the water, painted as wet sand. Lifting the land over the tide instead was tried and given up: it raised the ground over the simulation's heights and out of the rivers' beds, which two tests hold against.
- **`--xray`**: the water drawn solid, the sea and the lakes red and the rivers blue, laid over the look and any look file: what is water and what is ground painted like it, at a glance (`look::XRAY`).
- **`--probe`**, with no window: `--probe X,Z[,REACH]` prints a map of what is drawn round a spot (`~` the sea over ground under the tide, `^` over ground above it, `r` a river, `l` a lake, `#` ground under the tide with no water, `.` dry land), with the heights, and says of the spot its drawn and laid heights, its distance from the shore and the simulation's nearest node, its metres and whether it is wet; with a picture's name after it, the map from straight above, as Lexi asked for this note's before and after; `--probe shore` counts the whole shore (`probe.rs`). Each answer takes some ten seconds, with no build.

[Pictures](../shots/contrib/lexi/water-r25.jpg): the note's place from straight above before and now (blue water, red ground under the tide with no water, green dry land); her view in the game before and now, as drawn and with `--xray`; and the showcase's narrow water from above, before and now.

The viewer's quick set: 362 passed and 13 ignored; the carts' speed check missed with the tests beside it and passed alone. The shore's tests (each node on its side, every meeting place dry, narrow water taut, every river point's ground at or under its water, the nodes drawn at their heights) pass.

Not done, and worth knowing: marsh is not drawn as marsh. The simulation knows where its marshes are (`NewLand::wet`), and the ground has them (`Laid::marsh`), but nothing paints them yet, so low wet land beside the water reads as plain ground.

Afterwards, from Local Claude's build on Windows: the fix holds there, and `--probe` gives the same counts as here to the spot (11.4% of the shore; 45 at the note's own spot, 97.559,16.898, where the 44 above was at 97.56,16.9), so the drawn shore is the same on both machines. The release build's one new warning, that `shore` was used only by the tests now, is gone (`#[cfg(test)]`), and so is a test's warning from the ninth round (a variable named `P`). Bevy's warning that a mesh "contains no vertices" was there before this round as well, and does no harm.

### The twenty-sixth round (3 December 2026): marsh painted, the ground swatches larger, and more water at the bay

*Large: 13 files, 652 lines added and 167 taken away, outside the docs (125 of each in the showcase's map, which its script writes). Touches the viewer, its shaders, the look file, and its assets (the showcase's map and the script that draws it). For Stella:* *Know*: every island now shows its marshes, which change the colour of the low wet ground by the water and up the rivers (2.4% of island 39's land); the look file has nine colours more, for marsh; and the showcase's map reads `f` for marsh and a capital letter for a named place.

Lexi asked, after the twenty-fifth round's word that marsh is not drawn as marsh: "Why aren't marshes drawn? No marsh texture?" Cloud Claude said the simulation and the ground both know where the marsh is and nothing paints it, and offered it in two pieces: the paint first, and then what the land on it is used for. Lexi: "You can start building marsh land", and with it: "could you make the test island ground types twice as large, with the distortion to avoid looking too grid like the 1x1 squares don't give a great idea of their looks currently", and "the different water layouts are missing some examples". Built:

- **Marsh painted as marsh**, the first piece. The ground's mesh carries how much each vertex lies on the simulation's marsh (`Laid::marsh`, from `NewLand::wet`) to the shader, which paints it over open land (arable, pasture, heath) where it is more than about half marsh (`terrain.wesl`, `marsh_ground`). Inland it is a fen: beds of reed and sedge a few hundred metres across with the reeds' fine grain over them, and, well into the marsh, pools with a fringe of rushes, more of them in winter and in the spring floods and iced over in midwinter; the reeds are straw-coloured from autumn to spring. By the sea, or by narrow water, it is a saltmarsh: a greyer sward, browner in winter, with the sea lavender's haze in late summer, winding creeks of mud, a few larger and many smaller, and pans of bare mud between them; away from the water it grades into fen. A marsh's own strip of beach is mud, not sand. Woods, works and towns on marsh keep their own paint. Its nine colours are the look's, in `look.toml` (`marsh_reed` to `mud`), so a look file beside the program changes them with no build. Far off, the patterns fade to their average, so a marsh reads as one grey-green or khaki patch and does not shimmer.
- **`--probe marsh`**: the island's marshes, the largest first, each with its middle, its size and whether it lies by the sea (saltmarsh) or inland (fen), with no window (`probe.rs`). Island 39 as the twenty-fifth round's note made it: 619 marshes, 565.4 km², 2.4% of the land; the largest a fen of the river at 30.97,52.39.
- **The ground's swatches twice as large, with bent edges.** Each swatch at the top of the fair is two cells a side, its own kind through and through (each parcel takes its kind from where its own point falls, not a blend of the cells round it), and its edges bent by a noise of some 300 m, so that the row reads as patches of ground and not as squares (`fair::SWATCH`, `fair::bend`, `fair::shape_swatches`). The marsh swatch is marsh as far as its bent edges.
- **More cases of water at the bay**, each named, so `--go` finds it: water meeting at a corner (a creek that runs aslant, its nodes touching only at their corners); a creek two nodes wide; a tideway, the sea up a valley, with saltmarsh at its mouth; above it a river through a lake with an island in it; a stream joining the river between the lake and the tideway; fen along the river above the lake; a lagoon behind a beach; an island off the coast; and a rock, an island of one node. For them the showcase's rivers were rewritten: each patch of `r` ends at the sea if it reaches it, else at a lake; one that leaves a lake starts from it, its level the lake's; and what is left of the patch once its main course is laid becomes streams that join it (`showcase.rs`, `lay_river`). The map reads `f` as marsh (fen or saltmarsh, as the paint has it), and a capital letter that the legend has no use for names a place as a digit does, since the digits were used up. The map is 46 cells down where it was 44.

[Pictures](../shots/contrib/lexi/marsh-r26.jpg): fen along the showcase's river in summer and in winter, and the saltmarsh at the tideway's mouth in summer and winter. [The swatches](../shots/contrib/lexi/swatches-r26.jpg): the row before and now, and pasture, heath and moor, an iron mine and town ground close. [The bay](../shots/contrib/lexi/water-bay-r26.jpg) from above with its names, and the lake with its island, the stream joining the river, water meeting at a corner, the creek two nodes wide beside the tideway, the lagoon, and the rock.

Tried: the showcase's every new place drawn in summer, and the marshes in winter as well; island 39's three largest marshes from straight above and from far off, in summer and winter. A river through a fen first ran through a strip of farmland of its own, since the river's nodes were not marsh; the map's river nodes with fen either side are marsh now. The fen's first pools were dark enough to read as holes and showed in half-marsh fields; they are lighter now and only well into the marsh. The viewer's quick set: 362 passed and 13 ignored; the carts' speed check missed with the tests beside it and passed alone. New tests: the swatches found by their middles and their edges bent; a capital letter read as a place, `T` and `D` as ground; `--probe marsh` parsed.

Not done: the second piece, what the land on marsh is used for. The fields are still laid over it and farmsteads still stand on it, since the scatter and the land's classes do not read the marsh; only the paint does.

### The twenty-seventh round (3 December 2026): the swatches square, and marsh kept off open beaches

*Medium: 10 files, 374 lines added and 43 taken away, outside the docs. Touches the viewer, its shaders and tests. For Stella:* *Know*: marsh low by the sea is now drawn only where the sea beside it is sheltered, so the simulation's marsh behind open beaches (two fifths of its marsh by the sea on island 39) is drawn as the land round it; the simulation still counts it as marsh.

Lexi, on the twenty-sixth round: "I'm saying the biome *didn't* look like a grid when it would be better that it did (in this one case)", and "could you try to make it so marsh doesn't show up in cases it shouldn't (like every beach)". The twenty-sixth round had read her "with the distortion to avoid looking too grid like" as a wish for more of it, and bent the swatches' edges; she meant that the game's own twisting, which keeps its ground from a grid, was what made the small swatches hard to read. And the round's answer on marsh had been about the thin strips under the tide, where her question was why the marsh came as slivers along the coast. Built:

- **The swatches square.** The ground reads every spot of a swatch at the swatch's middle: its parcel's kind, and whether wood or heath stands there, in the shader and on the CPU alike (`world::Squares`, `world::place_at`), so neither the parcels' own lines nor the woods' and the heath's lobes cross its edge, and the trees fill a wood's square to its edge. A parcel whose point lies in a swatch near the row's edge is given the ground outside the row, so the row's own edge is straight too (`fair::shape_swatches`). The bend is gone. Elsewhere on the showcase and in every game, nothing changes: there are no squares.
- **Marsh kept off open beaches.** The core marks a node marsh where it is level and within 0.9 m of the water it drains to; by the sea, that is every flat node under 0.9 m, behind an open beach as much as at the head of a sheltered estuary. On island 39, 1,168 of the 1,893 nodes of marsh lie so. Saltmarsh grows only where the sea is quiet; so for each sea beside such marsh the viewer measures its fetch, the way across open water to land in sixteen directions up to 40 km (off the map's edge is open ocean), and draws the marsh beside it only as far as the mean is short: all of it under 0.16, none over 0.3 (`newland::marsh`). A straight open coast's sea comes to about a half, a tideway's or a creek's under a tenth. On island 39 the sea's exposure beside its low marsh falls in two heaps, 594 nodes under a tenth and 384 over three tenths; 716 are drawn. The drawn marshes fall from 619 to 356, those that go being short strips behind beaches (the longest left out is ten nodes), and the beaches beside them are sand again where they were mud. Marsh above the tide's reach, a river's fen or a lake's, is drawn wherever the simulation has it. What the simulation knows is not changed.
- **`--probe marsh` says it**: how much of the simulation's marsh lies low by the sea, how much of that is drawn, the sea's exposure beside it by tenths, and the five longest stretches left out, each a place to put the camera.

[Pictures](../shots/contrib/lexi/swatches-r27.jpg): the row of swatches, then woods, heath and marsh, and a colliery, a works' yard and town ground close. [The coast](../shots/contrib/lexi/marsh-coast-r27.jpg) of island 39 at four of the stretches left out, before (left) and now (right), and at its largest saltmarsh, in a sheltered inlet, which is kept.

Tried: the four longest stretches left out on island 39 and its largest saltmarsh, each before and after, from the same camera; the showcase's tideway, whose saltmarsh is kept. A new test lays a coast with marsh along it and a creek with marsh on both banks: the open sea's exposure is 0.57, the creek's 0.08, and the coast's marsh is left out and the creek's kept. The test that the ground and the sea draw the shore alike holds that the ground's parameters end with the shore's switch, so the squares' two fields go before it. The viewer's quick set: 364 passed and 13 ignored, none failed.

## Questions for Stella

- **Important: where a colony's people settle (Lexi 67).** Lexi's objection, put to Claude on 30 November: on a fresh Landfall the island looks worked from end to end, and nothing makes it sensible for households to farm land 100 km from the only market. She asked Claude to justify it, and it could not.

  *What the simulation says, measured on 30 November.* On island 7 from Landfall the record marks 3,391 of the 5,824 land squares arable in 1750, and 3,379 of them carry farm labour. The labour is not thin: the record's intensity of a farmed square (`cell_labor / 45`, `record::layers`) is 161 of 255 in the middle square, and the 2,644 farmed squares more than 60 km of way from a market average 166. In 1759 the farm labour on the map comes to about 101,800 hands, while the towns hold 9,253 people. On the settled island in 1750 the same measure is consistent with its people (the middle farmed square at 40 of 255). So at Landfall the labour map does not follow the colony's people: it lies almost evenly over the island, far squares worked as hard as near ones. (Claude told Lexi at first that the far land was labelled pasture with nobody on it; the figures above corrected that.) The drawing on this branch follows that labour since b161523 (`world::worked_shares`), so Landfall still looks worked from end to end: the fault is in the map it reads. And a town's farm hands are spread over its whole market area wherever farming pays after carting; at Landfall the first town's market area is the whole island. The frontier rule then makes such a district a town at 500 people where half its land is free (`frontier.hamlets`, docs/rules/frontier.md). On island 7 from Landfall, Kelside is founded in November 1750 with 761 people (her note 65: "Landfall effectively starts with two towns instead of one").

  *Why it does not read as a colony.* The model charges distance only on goods, by the cost of carting them. Nothing charges it on living: being far from a market for what a family cannot make, from a church, a doctor or a smith, from neighbours in a bad winter or an attack. So people go wherever the soil pays, and the frontier has no edge. Real colonies did not settle that way:

  - They grew outward in a contiguous band from the first settlements, a frontier line that moved a few miles a year, with each new farm a day's walk or less from people already there. The free land the frontier rule counts is within 40 km of a town, but nothing keeps the hands themselves near people.
  - They jumped beyond that band in groups, not as lone households: a New England township granted to fifty or sixty families at once (frontier.md cites it), a party sent out together to found an outpost at a river mouth, a ford or a good harbour.
  - A few went far for something valuable, which made the hardship worth it: a mine, a fishery, a trading post, the best bottom land. And a few hermits and squatters lived beyond everyone.

  *What Lexi proposes, and Claude agrees.* Let settlers take land only near people: within some distance of a town or hamlet that already stands (a day's travel, some 20 to 30 km), so that worked land spreads outward from the first town as a band. Let land beyond that be taken only by a group founding a new hamlet together, and let such a founding prefer the sites a colony would choose (a harbour, a river mouth or crossing, rich ground, a mine). A handful of lone households beyond everyone can stay, as hermits. Each of these is a rule of the core's peopling and frontier, and Landfall's pictures and its towns would follow from it: the island empty but for the first town in 1750, a band of farms growing out of it, and outposts founded at good sites as the colony grows. Lexi plays Landfall, and this is the start she expects to see.

- **The build's settings, for quicker builds** (the twenty-third round). A one-line change to the viewer rebuilds in 59 seconds on a cloud machine of four cores; with `[profile.dev.package.isostate-viewer] debug = "line-tables-only"` in the workspace's `Cargo.toml` it took 42 (41 with no debug information at all), and crashes still say the file and line. The program is about 2 GB, mostly the dependencies' debug information: `[profile.dev.package."*"] debug = false` would shrink it and its linking further, but rebuilds every dependency once and was not measured. The deeper cost is that the viewer is one crate of 77,600 lines, compiled again whole for any change; splitting off, say, the scenery (`scatter`, `world`, `newland`) would let a change to a panel leave it alone. None of this is done in the repository; the first is used on Cloud Claude's machine in its own settings.
- **The fifth round changed the core** (above), at Lexi's word: three edits and one field of the state, which do nothing unless used. They want your look before the gate, as anything in the core does.
- **The fourth round's notes that are the core's** (Lexi asked for them on 29 November; not begun, since CONTRIBUTING.md says the core is asked about first, and some are in flight on Stella's side).
  - *Lexi 44, settling from the towns*: the Landfall start (start page, Start) already begins with one town at a harbour and the land filling from it. Lexi has been pointed at it, to say whether it is what she meant.
  - *Lexi 54, towns into cities*: Stella's notes on the first city (23 November) are the same ground; the look's order of work has the first city in it.
  - *Lexi 20 and 35, where the country's houses stand*: how many houses a square of country has is the simulation's; where they stand inside it is the scenery's (`isostate-gen`). Clustering into hamlets near water and roads, and fewer on hard ground, could be begun in the scenery, but the houses are Stella's reference look. Lexi 35's other half, a square choosing its market by the cost of the way rather than the distance, is the core's ground and ways, where One cost of ground (27 November) is in flight.
  - *Rivers straighter*: on the new land a river's course is the core's (`land.wander`). The start page's Island settings have it as **Meanders**, ×1 as usual: ×0.75 or ×0.5 gives straighter rivers, and the page keeps the choice. Making a straighter course the usual one is a change to the core's default and its golden test of landfall.
  - *Water that lines up* (Lexi 47): not looked into on this branch; it wants a picture of where it happens.
  - *Lexi 22 and 25, names*: a town's and a family's names are the simulation's and are kept in saves, so renaming one, or naming a town as it is ordered, needs an edit in the core (an `Edit` that renames, kept in the save like any order), which is a change to the core and the save.
- **What the third round left, and why.**
  - *The simulation*: oil and copper as goods (Lexi 13), port towns and fishing (19, 27), where houses and farms settle and spread (20, 35, 44), drinking water, worn soil and crops by ground (28, 29, 30), towns that grow into cities (54), logging in swathes (40).
  - *The look*: straighter rivers and lakes that join (21, 47, the land's generator), cities' styles, parks and plazas (37, 38), national parks (39), boats more evident (32).
  - *Words written in the core*, where a change may move the golden hashes: "overtakes as the island's first town" and the news's wording (5, 50), and one chip for "Hold it back until" and "Find it in" (10), which also wants a rule for which of the two a single chip means where.
  - *On her own pass already*: the Rules panel's real names and tooltips everywhere (12, 49).
  - *The family game, parked*: 45, 46, 48, 52.
  - *Wanting her decision*: renaming towns and families, and naming a town as it is ordered (22, 25), since the names are the simulation's and are kept in saves; deleting and copying saves (43, below); changing the keys (4).
  - Lexi 34 (the families' flags under a town's name) and the marker for a town ordered (25) were not reached.
- **Lexi 8: a bumper year that lowered the harvest.** Lexi saw "118% to 106%" after choosing a bumper year, and asked for a plainer sign that it worked. The line is the core's (`edits.rs`, `harvest`: the harvest before and after `harvest::by_hand` multiplies the rest of the year's crop by the factor chosen), so a bumper should not lower it. The cause was not looked into on this branch; it wants a look in the core, and the line's wording with it.

- **Two of the viewer's tests fail on `main` too** (29 November, at aecbc28, before any of this branch). `back::tests::a_live_game_stands_its_universities_and_forgetting_gives_them_back` finds the first university at Garside, not Glenwick (`back.rs:430`). `live::tests::the_work_charts_hold_what_the_core_kept` says "the hoist was never found" (`live_tests.rs:1423`). Both are about what the island does, not about the interface, and both fail the same way with this branch's changes. (2 December: on this branch the first no longer names the town and passes, at Lexi's word; the second's hoist is found in 1901 but not taken up until 1912, the nineteenth round says why, and it is left for you; at Lexi's word it is held back with `#[ignore]` on this branch, to come back when the hoist is priced again.) The other 338 pass. A third, `carts::tests::the_carts_and_the_traffic_view_find_no_way_on_the_main_thread`, failed once in the second round's full run and once in three runs alone, at its timing check (`carts.rs:741`, a frame of the open Traffic view under 2 ms), on a cloud machine of four cores: a test of speed on a slow machine, not of the carts, and in code this branch does not touch. (2 December: the twenty-third round has it keep the lesser of two tries for that check too, as it did for the turns; it misses less often, and still now and then when the tests beside it keep all four cores busy. A frame timed by the clock on the wall counts the time the machine gave other work; timed by the thread's own CPU time, which counts only its work, it would be sure on any machine. That needs the `libc` crate in the viewer's dependencies, which are yours to decide.)

- **Lexi 2, which way round.** Lexi suggested zooming to the pointer while Shift is held. It is built the other way: the wheel zooms to the pointer, and Shift zooms to the middle, because most map games behave like that. *Settled on 2 December:* Lexi said it is what she meant (her note was worded the other way round) and that she likes how it works.
- **Lexi 43, deleting and copying saved games: not done.** The saves are built so that a game cannot be lost (`saves.rs`, its head: one autosave an island, earlier years and earlier games kept beside it, a lock). A delete and a copy both need a decision first. Should a delete remove the file, or move it aside where it can be got back? And since the autosave's name is the island and its families, where does a copy go, and under what name, so that it is not mistaken for the island's own game? Found along the way, piece 1, is about the same files.

## A first sort

Made on 29 November by the session that set up the branch. It used a quick search of the code and the backlog, not a check of each note, so it is a guess at where each note belongs, for the managing session to rank.

- **In a piece already building.**
  - The island's ideas as a timeline (`night/g-ideas-plate`, the atlas's third plate): Lexi 6 (in part: "the way too large ideas menu"), 9 and 10. The labels of Lexi 10 are written in the core, `island_ideas.rs` ("Find it in {year}", "Hold it back until {year}").
  - The ground's brush (`night/g-ground-brush`, the fourth plate's hand): Lexi 7, 13, 17, 18 and 25. Lexi 26 is a colour: the goods' colours are in `data/content.toml` (iron ore `#8e4a34`, clay `#c08a5a`), but the map views' inks are not all in one place (found along the way, L115), so first find which colour she saw.
- **The language and interface pass** (Stella's notes of 26 November): Lexi 5 and 50 (the news, written in the core, `chronicle.rs`), 12 (the Rules panel with real names, already on that pass's list) and 49 (tooltips, the pass's main point). Lexi 8 is partly words (the two numbers' order) and partly the sandbox's tray.
- **The sandbox's tray:** Lexi 8, 33 and 36. Lexi 23 and 24: one edit can be taken back since a5ff48d (Take back the last edit), but no Ctrl+Z key was found in the viewer.
- **The family game, parked since 19 November:** Lexi 45, 46, 48 and 52. They wait with it unless Stella says otherwise.
- **The viewer only, in no piece in flight that could be seen. Likely the best first work on the branch** (check "In flight" in the backlog before starting):
  - the camera: Lexi 1, 2 and 31
  - menus and panels: Lexi 4, 6, 11 and 51
  - finding things: Lexi 3, 14, 15, 16, 22, 34 and 53
  - the start page and saved games: Lexi 42 and 43
  - the clock's timeline: Lexi 41
- **The look, which is Stella's taste:** Lexi 21, 32, 37, 38, 39 and 47. Lexi 21 and 47 may be the land's generator in the core rather than the drawing.
- **The island and its economy, which is the core and so Stella's and the managing session's:** Lexi 19 (harbour towns are already noted as open, in found along the way, piece 5), 20, 27, 28, 29, 30, 35, 40, 44 and 54, and the new goods in Lexi 13 (oil, copper).
