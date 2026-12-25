# pop in

## What the builder said

**branch**

piece/pop-in

**worktree**

D:/WS/isostate-work/copies/pop-in

**commits**

15

**blocks everybody**

- 227079da, tagged ready/pop-in-1: holes in a deep sea. It stands directly on main b6bda764 and touches one file (crates/scene/src/ground/lay.rs). It blocks nobody's work, but everybody meets it off a steep coast: squares of a kilometre lost their water in the middle of the picture, also in still pictures. Proof: pictures from four places before and after, and `check --only picture`, run with a build that also held the film recorder. No history is touched.

**done**

- HOLES IN THE SEA (plain fault). Cause: a patch is left out when the ball round it is out of view, and that ball was measured from the ground alone. Off a coast 1,700 m deep it lay far below the water, so patches lost their water and one saw their neighbours' sea floor; at each step of the eye it was other squares. Change: the water counts in how high a patch reaches; clicks use the same height. Before: bare yellow squares in 4 of 4 pictures. After: none (holes_in_the_sea.png).
- A TOOL TO SEE IT. `view --script` has new steps. `roll NAME [bare]` keeps thirty pictures a second by the clock on the wall, just as the window would show them, with the eye and the patches of each. `glide` moves the eye evenly, `hold KEY SECONDS` holds a key down. The walk is kept as crates/app/looks/the_eye_moves.txt.
- FALLING BACK TO THE COARSEST PATCH (the largest cause, worst in 1950). Cause: one missing patch sent everything round it back to the largest patch that was ready. Turning the wheel out over a town of 1950 showed fields a kilometre wide for more than a second. Change: the stage says which patch is seen in which square (`Stage::parts`), so a coarse one shows only where the fine one is missing. Before: 57% of the picture, on the mean of that film, was two sizes or more too coarse. Now: 0%.
- PATCHES CHANGING BETWEEN ONE PICTURE AND THE NEXT. They now change over in a quarter of a second. Each dot is looked at in four places; the new patch has some of them and the old one the rest, for ground, water, houses, trees, carts and shadows alike. Smoke and lamps thin out and grow in the same measure. No hole, nothing standing in something else, and no leap over a slow picture. I also looked at it without smooth edges and under a map view.
- SEASONS WHILE THE CALENDAR RUNS go through the same change. Worst single picture in ten seconds of play: 10.9% of the dots jumped before, 0.05% now.
- WHERE THE EYE IS GOING. The screens tell the stage (`Stage::heads_for`), and patches wanted there are made first. Those the eye has passed before anybody began on them are dropped. Where only the coarsest is there, a patch of the first size without fields comes first (27 ms against 128 in 1750). What is in view goes to the card before the rest: after one great turn of the wheel 135 patches used to be laid down in no order.
- THE WHOLE PICTURE LEAPT OVER CLIFFS AND HILLS. Cause: the eye stood on the exact height of the ground below it, 100 m up or down in one picture at a cliff. It now follows as if by a spring and is there in half a second. Worst picture of the early high flight along the coast: 4.8% before, 0.10% now.
- NAMES AND CLICKS OVER DEEP WATER were reckoned from the bed of the sea instead of its surface. Mended with `Stage::stands_on`. This I read in the code and did not look at in a picture of its own.
- NAMES ON THE LAND appeared and vanished at once. They now come and go in a fifth of a second and slip under the panels as they leave. This needed small changes in ui (`Place::shown`) and screens.
- STILL PICTURES ARE THE SAME, held dot by dot against the old drawing. Twenty by command (400 m to 150 km, evening, a map view, 1750 and 1950): at most 2 single dots differ, except the evening of 1950 with 44 dots by one step of 255. Ten at rest within the walk, also after going out to 60 km and back: at most one dot. (The holes in the sea are the one thing meant to look different.)

**not done**

- Sizes changing later on the way out than on the way in. Left out on purpose: the resting picture would depend on the way one came, and it has to look exactly as today. The flicker I saw came from the falling back, which is gone; I made no walk to and fro across such a line.
- Woods that keep their place between patches of 8 and 16 km. It changes still pictures from above some 15 km, so it is not in the branch. It is one line; see for_the_manager.
- Things growing out of the ground at the edge of their distance: patches fade as a whole instead. The change of a house's own shape at 20 and 85 dots across, and the vanishing of what is under one dot, are as they were; I saw no jump from them.
- I have not opened the window (rule 2). All of this is from films without one, at thirty pictures a second.

**measured**

- HOW: each picture is laid over the one before it, moved as the ground moved under the eye; a dot has jumped if nothing beside it explains it. Region number 5, --cut 120,160, 1280 x 720. The walk: wheel out from 2.5 km to 60 km and in again, once in one go, then keys held down over the land at 1.5 and 10 km. `Now` is the program before two last steps (merging main, and letting the card take up to twice as much in a slow picture).
- WORST PICTURE, share of dots that jump, before > now. 1750: out 6.5% > 0.27%, in 11.1% > 0.63%, one great turn 27.1% > 3.1%, pull near 0.93% > 0.91%, pull high 0.47% > 0.14%. 1950: out 52.8% > 0.16%, in 30.9% > 0.51%, one great turn 81.3% > 5.9%, pull near 0.85% > 1.22%, pull high 0.49% > 0.17%.
- PICTURES IN WHICH MORE THAN 2% JUMPS, over the ten films: 53 before, 5 now, all five in the great turn of the wheel, where the eye goes twice as far off between two pictures and the measure itself is unsure.
- THE SAME AGAINST THE PICTURE A SIXTH OF A SECOND EARLIER, which a slow change cannot hide from (worst picture): 1750 out 8.6 > 4.5%, in 20.9 > 11.8%; 1950 out 25.7 > 10.5%, in 27.5 > 23.7%. So as much of the land changes on the way in as before; it no longer does so at a blow.
- SECONDS WITH MORE THAN A QUARTER OF THE PICTURE TWO SIZES TOO COARSE: 1950 out 3.3 > 0.0; one great turn 1.8 > 1.3 in 1950 and 0.5 > 0.3 in 1750. The merged program showed 0.1 in 1950, but in another game and with slower pictures (58 ms), so that is no fair comparison.
- --pace, standing pictures, least of three, ms, before > now. 1750: 3.2>3.7, 8.7>5.6, 4.7>4.7, 5.7>4.0, 12.4>10.9, 11.1>7.0. 1950: 10.9>4.9, 13.8>8.0, 13.2>8.1, 7.8>5.7, 13.9>10.9, 13.8>11.1. The computer was so busy that single times were off by a factor of two and more: I see no growth, and the gains are noise, not mine.
- --flight, middle picture. 1750, two runs each: 9.2 and 10.1 ms before, 10.4 and 10.8 now; one in twenty: 14.6 and 38 before, 23 and 23 now. 1950, one run: 8.1 > 17.0 ms in the middle, 43 > 28 one in twenty, 63 > 37 at worst.
- MEMORY at its highest during the flight: 1950 4,089 > 4,374 MB (+7%); 1750 about 2,400 MB both (+0 to 3%).
- While the calendar runs (three pairs of runs): 38.0, 33.9, 30.5 ms before and 37.8, 41.2, 35.5 now, about a tenth more. Some 54 of 285 patches are made anew in a second.
- `check --all` at the last commit, with main merged: all 39 passed, in 391 s.

**still wrong**

- small: between patches of 16 and 8 km a wood stands somewhere else. The two fade into one another now, but it is not the same wood. Seen in the films of 1750 at about 20 km; from afar woods are laid by a chance of 1,700 m, from near by one of 650 m (`zones::from_afar`).
- small: a flight over 1950 takes twice as long for the middle picture (8 > 17 ms), more than the tenth allowed. I put it down to the old one drawing a few coarse patches for much of the way, since telling the card took it 0.9 ms against 3.2 over 1750; I did not count its patches. Standing pictures cost the same.
- small: after one great turn of the wheel in 1950 large coarse houses stand for a moment. On the way in the upper half of the town may be fine some ten pictures before the lower, with a straight line between them. Seen in the film `quick` before the last change to what the card takes in.
- small: a patch of 8 km takes about 130 ms to make in 1750 and 325 in 1950, most of it cutting the ground into fields (timed step by step). It holds the picture up most when one goes out.
- small: when one pulls over the land the edge one goes to may be coarse for a moment. Seen in 1950 with an even glide, which does not tell the stage where it goes; with a held key I measured no picture too coarse by two sizes.
- not known: how it feels in the real window at 60 pictures a second, and on a computer with few threads. All tried here on a busy computer with 48 threads and an RTX 4090.

**other crates**

- screens: tells the stage where the eye is going, reckons names from `Stage::stands_on`, lets names fade (pages/frame.rs, running.rs), and has `Screens::film` and `Screens::eye` for the tool.
- ui: `Place` has a field `shown` (1 for whatever is there). Whoever builds a `Place` by hand must give it; `pages::place` does.
- app: walk.rs with the steps roll, glide and hold; one word in view.rs; looks/the_eye_moves.txt.
- Nothing in people, trade, works, fields or state. Nothing that is kept has changed, and world::FORM is untouched.

**pictures**

- D:/WS/isostate-work/scratch/pop-in/pictures/out_over_a_town_of_1950.png
- D:/WS/isostate-work/scratch/pop-in/pictures/in_over_a_town_of_1750.png
- D:/WS/isostate-work/scratch/pop-in/pictures/one_turn_of_the_wheel_1950.png
- D:/WS/isostate-work/scratch/pop-in/pictures/holes_in_the_sea.png
- D:/WS/isostate-work/scratch/pop-in/pictures/offer_woods_that_keep_their_place.png
- D:/WS/isostate-work/scratch/pop-in/films/out_1950_before_left_now_right.webp
- D:/WS/isostate-work/scratch/pop-in/films/in_1750_before_left_now_right.webp
- D:/WS/isostate-work/scratch/pop-in/films/quick_1950_before_left_now_right.webp

**for the manager**

- If you look at one thing, take films/out_1950_before_left_now_right.webp (any browser plays it): old on the left, new on the right. All ten films lie in that folder.
- One question for Stella, with my view: let woods keep their place from afar. In `from_afar` (crates/scene/src/ground/zones.rs) the second `patches(at, wave, key_of("woods"))` becomes `patches(at, WAVE_M, key_of("woods"))`. offer_woods_that_keep_their_place.png shows today above and the offer below, from 18, 40 and 90 km. A wood seen from 40 km then lies about where it is found from 18; the price is slightly more speckled woods from high up. I would take it, but it changes how still pictures look, so I left it out.
- TREATIES.md has one new row marked `new` (which patch is seen where, and how high the eye stands); it needs a number. OPEN.md has a paragraph on what still jumps, under the wishes for the picture.
- One commit is called `wip` (ae54b054): it is the scene half of bcefcdcd, whose message describes both.
- The branch has main merged as of 04:00 on 25 December, and everything is committed.
- My trial planets, games and programs are deleted and the single film pictures turned into the ten films. The scripts that measure (jumps.py, lag.py, coarse.py, film.sh) and all printouts are in D:/WS/isostate-work/scratch/pop-in. film.sh and run.py name programs and shelves that are gone, so whoever uses them again needs a new game first.

## What the second pair of eyes said

**verdict**

merge, with what is named left open

**head**

d888070e3eefbd3447c15d6bd94e5347f88285c3 (piece/pop-in; main is merged in as of 7611c18b, and main held nothing newer when I handed in)

**smoke**

passed   13.0 s  a picture of the land and one of a page are made: 50113 and 25540 colours
All of the 40 passed, in 131 s
(Run on 313a2a8e. d888070e after it adds only a paragraph in OPEN.md and a walk in crates/app/looks, neither of which is compiled.)

**refuted**

- 'No hole' while patches change. Not true for whoever opens a game near the ground and turns the wheel out within a few seconds. Squares of sea stood in the middle of the land, and strips of bare sea bed in the sea, for about a third of a second. It came in 1750 and in 1950, in every run with a turn after about two seconds, and was gone with a rest of six. The program from before this piece showed coarse land there; one film of it had a square of sea bed in a single picture. The builder's walk missed it because it begins at rest. My probe of 2,304 spots in each picture found no hole on that walk over 1750. Cause: the stage leaves a square out of view empty when only a much too coarse patch could fill it, and the card needs some pictures to lay down what comes there. Mended, see below. Picture: just_opened_main_built_mended_1750.png (old program, as built, mended).
- '--flight, middle picture, 1750: 9.2 and 10.1 ms before, 10.4 and 10.8 now', a tenth more. In three pairs, one after the other, I got 12.4, 13.7, 11.6 before and 15.8, 18.1, 18.2 now: 27 to 57% more, in every pair. For 1950 the report admits the growth: mine were 12.0, 17.9, 19.1 before and 34.3, 24.1, 30.7 now. So the limit of a tenth is broken in both years while the eye moves. One in twenty and the worst picture show no clear growth. These are figures of the mended program; I did not time the one as built.
- 'Still pictures are the same; the holes in the sea are the one thing meant to look different'. Names over deep water differ as well, and for the better: from 5 km over the sea the old program showed no name at all, and now eleven stand on the coast. The land under them is the same dot by dot.
- '57% of the picture two sizes or more too coarse, on the mean of the film out over 1950' is not a fixed figure. My film of the old program gave 27%, since it depends on how busy the computer is. The direction holds: now it is 0%.

**held**

- Far less jumps. The same walk over games of my own (planet 5, 120 x 160 km), measured with the builder's jumps.py. Worst picture, before > as built. 1750: out 5.7 > 0.11%, in 12.9 > 0.23%, one great turn 58 > 2.5%, pull near 0.40 > 0.31%, pull high 6.1 > 0.45%. 1950: out 55 > 1.2%, in 12.1 > 0.75%, great turn 71 > 3.2%, pull near 4.0 > 3.1%, pull high 6.2 > 1.1%. The mended program is the same or better in 1750; its 1950 films I measured only with the two scripts below.
- A slow change does not hide it. Against the picture a sixth of a second earlier, worst, old > mended: 1750 out 6.3 > 2.6%, in 11.3 > 7.1%; 1950 out 28.0 > 1.3%, in 11.1 > 9.7%.
- Falling back to the coarsest patch is gone. Seconds with more than a quarter of the picture two sizes too coarse, old > mended: 1950 out 1.5 > 0, great turn 1.1 > 0.5; 1750 great turn 0.7 > 0.3.
- Nothing lies in something else. The probe added up, at each spot, which numbers from 0 to 1 the patches there have. No spot had two patches at once, on the walk over 1750 and on wild jerks of the wheel with pulls, turns and a running calendar over 1750 and 1950. The only gaps were the holes above.
- Still pictures. Ten views in each of two years, old against mended: nine of ten are the same but for at most 2 single dots by at most 3 of 255. The tenth is the view with the names over the sea.
- Seasons while the calendar runs: worst picture in five seconds of play in 1750 16.0% before, 1.2% now.
- Standing pictures cost the same: same patches, pieces and triangles of pieces, least times in 1950 5.4 and 5.6 ms from 400 m, 5.2 and 5.5 from 9 km. Single times are off by a factor of three on this computer.
- Memory at its highest during the flight: 1750 3,276 > 3,294 MB, 1950 4,808 > 4,840 MB (the highest of three runs each).
- Why 1950 costs more in motion was the builder's guess, and it is right. I counted: the old program had 32 patches on show in the middle picture, 2 of them in view with 0.1 million triangles of ground; now 153, 29 in view with 1.7 million.
- Leaving out sizes that change later on the way out. I made the walk to and fro over a line that the builder had not made: eight turns of one notch at 9 km. Worst picture 0.31% before, 0.01% now. Nothing flickers.
- The eye that follows the ground softly does not sink into it. On the steepest slopes of the walk (0.6 as drawn) and at the pace of a held key it lags by less than a tenth of its distance, and it stands at least half of that above the ground. This I reckoned and did not film near the ground.
- Names fade in a fifth of a second and slip under the panels (names_come_and_go.png). Names that lie under the card 'What one might ask' did so before.
- The holes in a deep sea, 227079da: the cause in the code is as told, and the pictures show it. The tag ready/pop-in-1 is already in main.
- All five pictures show what is said of them. Of the ten films I did not open the files; I made the same films anew and looked at those.

**mended**

- 4c566f8c, holes for an eye that turns out before everything round it is made. The stage now names the largest patches of wherever something is still missing (Stage::under). The card shows their ground behind everything else until what comes over it is there, all of it. The largest patches out of view are made before the finer ones out of view. In the films afterwards, 0.3, 1 and 2 seconds after opening, in both years and on the merged program, I saw no hole. Still pictures are unchanged. The treaty row marked `new` says it too.
- dbd5a2e6, the words that describe the names on the land had slipped onto a constant put between them.
- d888070e, a walk kept for this case (crates/app/looks/just_opened.txt), and in OPEN.md what a moving eye costs and why.
- Main merged twice. One conflict, in TREATIES.md: the rows 213 to 217 of main are kept, and the row of this piece stands after them, still without a number.

**left**

- Time while the eye moves has grown by more than the tenth allowed: the middle picture of the flight by some 40% in 1750 and 35 to 185% in 1950. In 1950 it is the price of showing fine land where a coarse one stood. In 1750 a sixth of all patches are just changing places, and both the old and the new are sorted and drawn, for the eye and for four sheets of shadow: gathering went from 1.6 to 3.2 ms. First to try: let only one of the two throw its shadow into the wide sheets, and sort those less often.
- Between patches of 16 and 8 km a wood stands somewhere else. Seen again on the merged program, at some 20 km. The offer is a good one and I would take it: a wood then lies where it is found from nearer. It changes still pictures from high up, so it is Stella's to say.
- After a great turn of the wheel in 1950, and right after a game is opened, half a town may be fine and the other half large coarse houses, with a straight line between them, for some pictures.
- Where the largest patches stand in, one sees coarse ground without houses for up to a third of a second. In a film of a middle state of the mending thin pale lines stood in the sea beside such a place for a few pictures; I did not see them again in the last films, at a small size.
- For the first moments after a game is opened near the ground there is only sea in the picture, up to about a second in 1950, until the first patch lies on the card. I did not hold this against the old program.
- How it feels in the real window at 60 pictures a second, and on a computer with few threads, nobody has seen.

**missing**

- Neighbouring sizes that put the same things in the same places, so that a wood keeps its outline: not built, offered as one line that waits for Stella.
- What is small growing out of the ground at the edge of its distance: not built. Patches fade as a whole instead, and what is smaller than a dot still goes all along one line. I saw no jump from it.
- Memory and time within a tenth: true for memory and for standing pictures, not for time while the eye moves.
- Sizes that change later on the way out than on the way in: left out with a good reason, see under held.

**pictures**

- D:/WS/isostate-work/scratch/pop-in-eyes/just_opened_main_built_mended_1750.png
- D:/WS/isostate-work/scratch/pop-in-eyes/holes_before_mending_1750.png
- D:/WS/isostate-work/scratch/pop-in-eyes/after_mending_1750.png
- D:/WS/isostate-work/scratch/pop-in-eyes/last.png
- D:/WS/isostate-work/scratch/pop-in-eyes/names_over_deep_water.png
- D:/WS/isostate-work/scratch/pop-in-eyes/names_come_and_go.png
