# Screens, wishes, and how the work was run

For Stella. Old game against new draft, read on 22 December 2026. I read code and pages and ran nothing. "Old" and "new" before a file name say which folder it is in.

**In short.** As written, the new screens are the better design, and I would not carry the old ones over. They hold most of what you asked for since November. What the old game has and the new one lacks is mostly tools: a way to test the screens with nobody there, notes a builder can read, and a camera that stays out of the hills. The old project also counted what its tests were worth, and that count backs your wish for smoke tests only.

## Do these first

1. **Put the new folder under git today.** It has no version history at all, while several agents are mending it. A bad mend cannot be undone, and there is no second copy that I can see. Your rule of 11 November was that whatever is committed is also pushed (old `docs/DEVLOG.md` at v0.6.0, line 913).

2. **Widen the smoke test a little.** The new `iso-run check` makes a small planet and lives five years in one start. It never saves, never opens a game and never draws a page. The review of 22 December found that saving in mid-year and playing on is worth adding (figures below). I would add that, the other two starts, and one picture with a page open.

3. **Let a command press the buttons.** In the old game, `--script "settle;tab:markets;shot:a.png"` clicked, typed and took pictures with nobody at the window (old `script.rs`). Testers found many false figures on the screens this way. The new `iso-run view` photographs the land without any page. The new screens already take their input as a plain list of presses and clicks, so this is a small job there. Write it anew and keep the list of steps short.

4. **Keep your notes as plain text files.** The old N key wrote a small text file: your words, the camera, the open page and map, the build. The manager read that folder. The new one keeps day, place and words inside the packed game file, which only the same version of the program can open. Your notes would be shut away at the next version. The old clock also stopped while you typed; the new one runs on.

5. **Bring over two camera rules.** You named the camera as something not to lose. The new one is written to glide, but its height follows the ground straight under the middle of the view, so it should bob over hills, and I found nothing that keeps it out of a slope. The old game had both faults and cured them (old `main.rs` 2927 and 3533 to 3574).

6. **One figure, one source.** Your page 20 says this, and the draft breaks it twice. The People page and the card of a good each work out a cost by themselves (new `people.rs` 289, `good_card.rs` 256), leaving out things the economy counts, such as waiting. The economy already knows the wage at which the next machine takes over (`gives_way_at` in `cost`), but nobody reads it. In the old game one playtest wrote down 34 faults, many of them figures that were not so.

## What else the old one has

| Old | New | My advice |
|---|---|---|
| The rounded typeface Fredoka, with its free licence | Looks for a font in a folder `fonts`, which is not there | Copy both files over |
| Six planets carried ready made | Page 18 asks for them; there are only ready *settings*, and the planet must still be made | Add when the first build is packed |
| Tooltips link to each other by themselves: any known term in a sentence becomes a link; 44 of 69 terms lead to Wikipedia | The parts of a number open further tooltips, and goods and ideas lead to Wikipedia. No sentence leads to a related term, and wage or rent has no Wikipedia page | Take the method and the list of page titles |
| A wage card: the wage on one scale, and on it the wage at which each kind of work goes to a machine | A list of machines beside the wage | Take the picture; it is your paper on one card |
| An area drawn on the map counts as a place; arrows with names where a line leaves the window; years replayed at 2, 5 or 10 a second | Your page 19 asks for all three. The first two are missing, the third has one fixed pace | Later, small |
| A recorder of slow frames, and a log that says what held each one up | A log without this | Before the speed work |
| `expedition.py` rolls something odd to try, which you asked for on 21 December | Nothing | Take the idea when the game runs |

## Where the new one is better

- **57 map views against 25,** each one line in a list, with hours from a town, full ways, lending, taxes, weather, and what is new or gone.
- **33 graphs,** with spreads, dots and von Thünen's rings. The old one had lines, the ages, and the flows of a town.
- **Changing the world.** Any single edit can be switched off, an edit can wait for a later day, and two histories run side by side with the shade of chance. The old game could take back only the last edit.
- **Finding things.** One box finds everything. The old one had a search for goods and one for maps.
- **Ideas as a tree,** the story of a town, *Surprise me* (built in the old game, never landed), sound, larger text, and keys you can change.

None of this has been seen on a screen yet.

## Your wishes that are not in the new pages, or clash with them

| Wish | Said | Now |
|---|---|---|
| A build to try "every week maybe", without being at home | 26 Nov, old backlog at v0.6.0, line 1526 | On no page. The old `release.py` packed one and searched it for private words |
| "Can I see the backlog somewhere?" | 19 Nov, same, line 1359 | Old: a card in the game. New: nothing |
| The language is a bit "claudish"; collect the turns of phrase and find what is wrong | 26 Nov, same backlog, 1429; again 5 Dec | Page 18 has the tone but no list. By the old list of words to avoid, the new texts have "of it" 66 times and "stands" 43 times in about 8,000 phrases |
| A town's detail took 30 seconds, going back to 1805 took 30 to 45 | 21 Dec, `docs/BACKLOG.md` 324, 328 | Going back is promised "at once". Nothing is said about a town's detail. I would write down five seconds |
| Laws may have dates until politics comes | Your own edit on page 2 | Page 12 still says "No law has a date". The code follows you; the page should too |

Two smoke tests are on record from 22 December: ten years from several starts (`docs/BACKLOG.md` 360), and five years "and that's it" (page 21). I took the shorter.

## How the work was run

A review made for you on 22 December counted six weeks of it. It lies in the old project's private working folder, not in git, so it is worth saving. A second reader agreed with it on 99 of 130 cases.

**What helped**
- **A second reader before anything goes in.** 26 of 28 readings found something, half of them within four minutes.
- **Checks inside the game,** above all the monthly check of the money. The new draft has this, purse by purse and good by good.
- **Comparing two runs byte for byte,** but only for work meant to change nothing, such as speed. The new `--marks` does this.
- **Your short playtest lists,** and strangers playing odd games. All 19 expeditions in the index came back with a finding.
- **One picture at every landing,** as proof that the game starts.

**What cost more than it gave**
- **Tests of the game's history.** One test run in 50 found a real fault. About a fifth of all usage went by between a failing test and the next clean run.
- **Landing.** By mid-December, pieces had waited 120 hours in the queue. On 22 December the tests alone took 83 minutes for one landing.
- **Many builders in one place.** Of 42 branches, 26 would not merge at the end, many of them because they met in the same four files. The new division into parts should help here.
- **Rules born switched off:** 66 of 72, and 28 never ran in any game.
- **Our own pages.** The backlog was cut to 695 words and was back at 24,000 in five days.

**What smoke tests give up.** Of 24 real faults the old tests found, your list alone would have caught 4. With a save in mid-year and checks inside the game it is 10, and with byte-for-byte comparison 13. The rest need a reader or your eye. That is a good bargain, as long as the reader is kept.

## For the speed work later

- **Frames waited for a free processor.** At top speed in 1750 a frame had 12 to 15 thousandths of a second of work and took 300 to 500. The cure was to let the picture's threads go first (old `threads.rs` 141). The new draft leaves one processor free but starts more threads than there are processors, and gives none of them priority.
- **The slow town was one loop.** Every road was compared with every canal: 22 seconds, then 0.03 once each looked only at its neighbours.
- **Memory** stood at 4.9 GB at the first frame and peaked above 9 GB by 1920. Part of it was tables laid out for all 300 years at the start.

## What I could not see

The new game running, any picture of its pages, and how its camera feels. I read the largest old files (`ui.rs`, `overlay.rs`, `start_page.rs`) by their parts and not line by line. Lexi's long pages I only searched for your words.
