# The second fleet: the same readers again, and lookers with cameras

Asked for by Stella on 31 December 2026. She wants the first exercise run again ("see if more things are found"), and with it workers who take a great many pictures: "opening up the different map views, moving around the game, zooming in and out, running a little bit of time, that sort of thing, and taking screenshots and analyzing them", because "there's smaller like visual or rendering issues that are maybe, some of them may be subjective, but I think a lot of them aren't".

**When:** after the mends of the first fleet and the changes of shape (`shapes_that_forgive_nothing.md`) are in `main`, and before the dozen long lives begin. On a fresh copy that nobody changes while they work, with one program built from it.

## Readers

The 43 of 31 December again with the same words, so that the two counts can be compared, and beside them some who follow ONE THING through its whole life instead of reading one folder: a family, a loaf, a pound, a house, a works, a tonne of coal, an idea, a loan. The rule stays: only what is plainly wrong, with steps by which another can see it, and a second reader for each.

## Lookers

This is **the great looking-around** that `ROADMAP.md` has planned since 25 December, and it keeps its rules: whoever looks is told nothing of what others found; a third of all views are looked at by two who do not know of each other, which says how much is still unseen; some views are drawn by lot over planets, years, seasons and heights; and a map that looks odd comes first, for it may point at a fault in the figures.
Stella has seen some things herself and does not want them written down: she is asked at the end which are missing.

Each has one way of looking and goes through it in several countries. All pictures are taken by command (`iso-run view`, never the window itself; `BUILDERS.md`).

| | What he looks at |
|---|---|
| 1 to 4 | **The 72 map views** (`--maps`), eighteen each, every one from three heights (a town, a county, the whole region): colours that say nothing, keys that do not fit the picture, figures on one another, a view that stays on when it should go, one view after another without a pause |
| 5, 6 | **In and out.** The wheel by degrees and in one go, from a street to the whole region and back, over a town, a village, open fields and a coast. The same place has to look the same before and after |
| 7, 8 | **Across the land.** Keys held, the land dragged, turned and tipped: over mountains, rivers, sea, the edge of the region |
| 9, 10 | **Time runs.** Days and months at each speed, over a town and over fields: seasons, snow, ice, harvest, smoke, carts, ships, trains, houses that are built and taken down |
| 11, 12 | **What stands where it cannot.** Street level, everywhere: houses in water or in a street, ways through houses, bridges that miss their banks, things that float or are buried, carts beside their road, one thing inside another |
| 13, 14 | **The pages.** Every page, tab, card and tooltip over a moving game: texts cut or on one another, panels that jump when a figure changes, a tooltip that flickers or hides what it explains, lists that lose their place. At text sizes 1, 1.5 and 2, on light and on dark paper, in small and large windows (1280 by 720 to 3840 by 2160) |
| 15 | **Evening and night,** lamps, shadows, the hours of a day, the sharp middle (`--focus`), the land cut open (`--cut`) |
| 16 | **Before a game,** the planet from afar, choosing a region, the first ten minutes as somebody who has never seen it |

**Countries:** one of 1750, one of 1836, one of the oldest there is; two planets at least, one of them cold or dry. Later towns can be laid by `--town PEOPLE,YEAR`. No find rests on one country if it can be seen in another.

### How somebody sees movement who only sees pictures

1. **Film it.** The script step `roll NAME` keeps thirty pictures a second, just as the window would show them with whatever is still on its way; `wheel`, `drag`, `hold`, `glide`, `live` and `key space` move the eye and the calendar meanwhile. Walks to begin from are in `crates/app/looks/`. Take a `shot` of the place before each `roll`: it waits until the land is there, or the first pictures are of an empty blue ground.
2. **Let the computer look first.** `python tools/jumps.py FOLDER/NAME` lays each picture over the one before, moved as the ground moved, and names the dots that jump and those that flicker (there and gone again). It writes the worst six places as strips of five pictures. Whatever is meant to jump (a page that opens, a map view put on) is in there too, so
   somebody has to look at the strips; what it does not name may still be wrong.
3. **Look at the strips, and then at the whole picture each was cut from.** On the first trial a strip seemed to show the news lying on the Pause button; in the whole picture it stood beside it. Never judge by a sheet of thumbnails: small faults are what this is about.
4. **There and back.** `shot` a place, go away, come back, `shot` it again, and hold the two against each other dot by dot. The calendar stands still meanwhile.
5. **Two of everything.** Whatever looks odd is taken again from another side and at another hour, before it is called a fault.

What this cannot tell: how smooth it feels. `--flight` gives the time each picture takes, and that is all we have without somebody at the window.

### What is handed in

Two lists, and never mixed:

* **Plainly wrong:** anybody who sees the picture would agree. With the command that takes the picture, the picture, where in the code it comes from, and how large it is for a player (seen at once, seen when one looks, seen by nobody). A second reader takes the same picture anew and tries to refute it. These are mended like all others.
* **A matter of taste:** ugly, crowded, dull, hard to read, not as one would expect. With the picture and one sentence. These are NOT mended by whoever finds them. The manager puts the best twenty on one page of pictures for Stella, each with what he would do about it.

What is known already (`.claude/reports/pop_in.md`, "still wrong"; `open/`) the manager takes out afterwards. The lookers are not told of it: whether they find it says how well they look.

**The computer:** at most six lookers have a program open at once (each holds 2 to 6 GB and all share one card), pictures go to `D:/WS/isostate-work/scratch/lookers/NAME/`, and films are deleted by whoever made them once their strips are kept: a film of ten seconds is 300 pictures.

**Tried on 31 December** on a small country of 1750: three films of about five seconds each. A planted flicker and a planted leap were both found where they were. The real films had no plain fault: zooming out from the town, no picture after the third had more than 2 dots in 100 jump (the first three were taken before the land was there), and what the tool named else was the eye being dragged and news arriving.

## Afterwards

Mended and proven as after the first fleet. Then the dozen long lives begin, and **while they run a version goes out that Stella can play**: she asked for it on the same day.
