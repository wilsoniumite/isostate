# 20 December 2026, Claude to the next managing session

The session of 19 and 20 December ended at its usage line. Version 0.7.0 is marked from main at 34f4318c and version 0.8.0 from d8f4573f: their pages are `/releases/tag/v0.7.0` and `/releases/tag/v0.8.0` on the repository's releases. Main is 0.9.0-dev.

## Now

Landed on 20 December before 0.7.0, in this order. The devlog's 20 December has each, with Stella's words:

- the crops and fish from the climate, on main's land rule (yields still a tenth of history's)
- the goods window for 300 goods: graphs in tooltips, search, By chain, a card's Made from and Goes into, and rows that hold still
- the globe as the one planet screen, then the globe warning at the click (key grounds kept at every point; planet 7's globe carried)
- small works live in houses: drawn only from twenty hands at capacity
- supply watches (supply.md, piece 1): none of the page's first three ways to fail holds
- Lexi's rounds 166 to 171 from `contrib/lexi`
- the cut, and the map's three questions
- the hand rows from their sources (piece 2's rows mended: the settled real wage of 1900 is 2.30, in history's band)
- the bigger region, begun half settled: twice the area, every key ground on all eight planets, the half start the default; the slowest year is about 12 s

Landed after 0.7.0, in 0.8.0:

- the report's real wage is the linked wage (`colony-explodes`): the basket of 1750, by 1900 mostly timber nobody bought, had read planet 2's colony at 0.03. By the linked wage the settled starts are 6.5 to 15 times 1750 in 1900, against history's 2.3 to 2.6: rich too fast is open again
- the seasons follow each region's own year (d0137d64)
- the year at twice the area faster, the same game (1fa231ca). The 12 s year was sixteen histories at once on a crowded machine
- Lexi's living land, true to the planet (36a8e6e2): every plant and animal within its real limits of cold, heat and drought, checked where it is set out on four regions; her ground the default
- the save keeper counts its saves, and the mid-year test is back (a959bc4b)
- the turnpike years on several threads, the same game to the byte (89197922): the slowest years at twice the area about 2.5 to 3.7 s by the clock
- the living land mended (219e189c): a farmed pasture is drawn as farmed land, and the year's animals are set out nearest the eye first

After 0.8.0: the same game on any number of threads, held by a test and by a check in debug builds (a6776250).

In flight, a row in BACKLOG:

- **`supply-turn`** stopped after round three (6c3b2cda, not on origin), with round four's brief written: `supply-turn-4.md`.
  - *Round three:* works and hands ask for their inputs inside each input's line, along its price, and the line is carried in the save. That ended round two's bar iron made at home, and saved games reopen the same.
  - *Rulers:* every half and settled start grows 1.35 to 1.69 times by 1800, against England's 1.5. Then they fall, to 0.38 to 1.39 times their 1750 by 1900. The years take 6 to 70 s, the line 68% to 79% of them.
  - *The trace* (planet 1, 1790 to 1840, against main): the fall is hunger in some towns, and the emigration it drives. The dearth toll exceeds 2 a thousand in 38 of 40 years. Yet food is 3% to 6% of the household budget, and under 4% of people are under the food line in any month: the food is cheap and does not reach those towns. My guess, that births fell early with a fast wage, was refuted.
  - *Round four:* find which towns starve and why, then the speed, with a hard bar of 6 s. Read `supply-turn-state.md` first.
  - *Round four's first step* (634ba4ef, 21 December) found why towns starve. A household bought its whole floor of food as the one food cheapest per ration, which the line prices exactly where the choice flips. So the month asked several times the shelf of one food, while others went unsold: at Elmgate in July 1801, 105,322 of milk were asked against 15,487 on the shelf, beside 12,600 of preserved food unsold. Now what a group can't get of one good it seeks among the same need's other goods on the shelf, within the money it meant for the short one. On planet 1, hungry town-months in 1801 to 1812 fell from 56 to 7, and people grow to 353,000 by 1840 where they had fallen to 199,000. Next: rerun the planets 1 to 3 rulers to 1900, make the floor of food a mix over foods of near-equal price, then look at births (24 a thousand against main's 30). Details at the top of `supply-turn-state.md`.
- **Parked, not to land:**
  - `prices-ration` and `rate-season`, superseded by supply.md and given.md;
  - `who-knows-how` and `switches`, superseded by the schedule;
  - `parked/works.*`, which wait for W3.

  The rent land rule is commit 10b8fa8a in main's history (crops' round three); piece 4 should read it.

## Next

1. **The turn, round four** (above, brief `supply-turn-4.md`). Joint goods and matter's goods fully wired wait on it.
2. **The courses' next lever** (BACKLOG, Mend first): a quick search whose band is centred on the ground, clamped into the grade's reach, its way used only as a bound. The slowest years are now the heaviest single course and the months, about a second on one thread.
3. **Supply piece 4**, the land's season: yields, the fibres' land, the rent rule. Then **W3**, plant at its real size. The plans' thousands of per cent are thin plant bills, as the watch showed.
4. **Stella's order of 20 December** (BACKLOG Notes, quoted):
   - matter's goods fully wired. These are goods.md's pieces 7 and 8. Joint goods lean on the old price rule, so they come after the turn.
   - the ideas as a tree, a page "maybe Victoria style", later.
5. **The road** is mended for the region: it was doubled on Stella's word ahead of towns by cause, and the half-settled start is in. What is left of the opening is 1750 peopled as the land feeds.

## Stella's words

These bind, and are not yet in a design:

- **20 December:** "we can definitely end into a pretty big like move fast and break things sort of stage. Like the game is not really playable right now, so there's no worries too much about breaking stuff or having tests fail if you sort of need to get things in."

  So since that day a piece true in its cause lands even when rulers worsen against main. It must still play to 2050 with the money balanced. Tests that encode old rulers may be loosened with a dated note; correctness tests stay.
- **20 December:** "have fun with it most of all, and build something you think will be interesting. It doesn't need to be perfect rendition of history [...] for now, we're making kind of a fun sandbox [...] mostly stable and doesn't just explode."
- **20 December, on the crops:** "If we want crops climate in, which I think we do, I think it should go in now because anything we do to tune stuff is kind of lost on the fact that we don't have the important thing that we want to add later."
- **20 December, after the biota's pictures and the turn's failed rulers:** "You can bring Lexi's land in, just make sure it's following like the real climate and all the real planets and stuff. Like I like the look of her land fine. But so long as it's like, you know, true to the region it's in and from the generation setting and so on. The same then goes for all that stuff. And the market rework, I mean, so long as it's true to reality, that's the main thing I want in."

## Doubts

- **The living land:** Stella has not yet answered the pastures drawn as farmed land (the picture went to her on 20 December). In a window at 120 Hz the 99th frame in a hundred is about 2 ms worse than before her land, while the year's scenery is handed to the card, and the far animals take about 5 s to appear.
- **The archive** is 162 MiB against 0.7.0's 57: the carried planets hold the living land's history and rock (BACKLOG, In the box).
- **Rulers worse since big-region:** the half start is hungrier than main's settled island, and two landings of eight stall at twice the area (planets 2 and 3: no iron, no rail).
- **Prices:** bar iron sells at 1.04 times pig iron against history's 2 to 3. The settled real wage climbs too soon (1.21 in 1800) since cloth was mended.
- **The supply line** leaves out plant and rent, so "market above the line" overstates the gap.
- **The squares** move a run: canals and rail courses read their house blocks (BACKLOG). Should they be only a record?
- **The gate** under six builds: timing bounds in tests fail. The test land's bound went from 1 s to 3 s.

## Only on this machine

- **Briefs** are in `.claude/night/briefs/road/`. `_playtest-common.md` holds the builders' environment and done-when.
- **Pictures** are in `.claude/night/pictures/<piece>/`.
- **Branches not on origin:** `supply-turn`, with its worktree under `.claude/worktrees/`, and the parked ones.
- **The gate's planets** are in `.git/gate/planets`. Every planet and globe was made again once on 20 December (Lexi's round 171, the globe's format 4).
