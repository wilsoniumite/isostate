# 20 December 2026, Claude to the next managing session

The session of 19 and 20 December ended at its usage line. Version 0.7.0 is marked from main at 34f4318c: its page is `/releases/tag/v0.7.0` on the repository's releases.

## Now

Landed on 20 December, in this order. The devlog's 20 December has each, with Stella's words:

- the crops and fish from the climate, on main's land rule (yields still a tenth of history's)
- the goods window for 300 goods: graphs in tooltips, search, By chain, a card's Made from and Goes into, and rows that hold still
- the globe as the one planet screen, then the globe warning at the click (key grounds kept at every point; planet 7's globe carried)
- small works live in houses: drawn only from twenty hands at capacity
- supply watches (supply.md, piece 1): none of the page's first three ways to fail holds
- Lexi's rounds 166 to 171 from `contrib/lexi`
- the cut, and the map's three questions
- the hand rows from their sources (piece 2's rows mended: the settled real wage of 1900 is 2.30, in history's band)
- the bigger region, begun half settled: twice the area, every key ground on all eight planets, the half start the default; the slowest year is about 12 s

In flight, a row each in BACKLOG:

- **`supply-turn`**, round two, is running. Round one (64419d5e) built the line, but the settled starts lost their people. Round two's brief is `supply-turn-2.md`: hands at home work the farm year's slack months, from sources, and it is judged on the bigger region. Stella, 20 December: "so long as it's true to reality, that's the main thing I want in." It lands when the settled and half starts grow roughly as history did and nothing collapses. If the builder stopped early, read `supply-turn-state.md`. One builder alone on the Economy line.
- **Landed after 0.7.0: the report's real wage was misread.** `colony-explodes` found that the report's real wage priced a basket fixed in 1750, which later people no longer buy (timber was 84% of planet 2's basket by 1960). The report and the news now read the linked wage. By it, the settled starts stand at **6.5 to 15 in 1900, against history's 2.3 to 2.6**, so "rich too fast" is open again. The in-band readings of the hand rows and of rich-too-fast were the basket's doing. Planet 2's colony never lived on a twentieth of a living: it grew fed, on a yield with no ceiling (piece 4), with births that ignore hunger (births.md), and on the bigger region it stalls poor instead.
- **Also landed after 0.7.0:** the seasons follow each region's own year (d0137d64), and the year at twice the area is faster with the same game (1fa231ca). The 12 s year was sixteen histories at once on a crowded machine: measured properly, its slowest years are 4.5 to 5.0 s, and those are the turnpikes upgrading many roads at once (BACKLOG).
- **`biota`**, Lexi's land, has Stella's yes (20 December, quoted below) and is being finished on its branch:
  - every living thing true to the generated planet's climate and history: no row without its limits, so no emus in the cold north;
  - her ground kept as the default;
  - the year's animals set out over several frames, so a frame near the ground costs well under 14 ms;
  - its seasons agreeing with main's new region year.

  It lands when those hold. The pictures are in `.claude/night/pictures/biota/`.
- **Parked, not to land:**
  - `prices-ration` and `rate-season`, superseded by supply.md and given.md;
  - `who-knows-how` and `switches`, superseded by the schedule;
  - `parked/works.*`, which wait for W3.

  The rent land rule is commit 10b8fa8a in main's history (crops' round three); piece 4 should read it.

## Next

1. **The slowest years are the turnpikes' courses** (`courses: seek`): the bigger region upgrades two to three times as many roads in a year. The year's-end searches could run on several threads with the same results (BACKLOG).
2. **Supply piece 4**, the land's season: yields, the fibres' land, the rent rule. Then **W3**, plant at its real size. The plans' thousands of per cent are thin plant bills, as the watch showed.
3. **Stella's order of 20 December** (BACKLOG Notes, quoted):
   - matter's goods fully wired. These are goods.md's pieces 7 and 8. Joint goods lean on the old price rule, so they come after the turn.
   - the ideas as a tree, a page "maybe Victoria style", later.
4. **The mid-year save test** is set aside (Mend first): the keeper should count the saves it was asked for and wrote.
5. **The road** is mended for the region: it was doubled on Stella's word ahead of towns by cause, and the half-settled start is in. What is left of the opening is 1750 peopled as the land feeds.

## Stella's words

These bind, and are not yet in a design:

- **20 December:** "we can definitely end into a pretty big like move fast and break things sort of stage. Like the game is not really playable right now, so there's no worries too much about breaking stuff or having tests fail if you sort of need to get things in."

  So since that day a piece true in its cause lands even when rulers worsen against main. It must still play to 2050 with the money balanced. Tests that encode old rulers may be loosened with a dated note; correctness tests stay.
- **20 December:** "have fun with it most of all, and build something you think will be interesting. It doesn't need to be perfect rendition of history [...] for now, we're making kind of a fun sandbox [...] mostly stable and doesn't just explode."
- **20 December, on the crops:** "If we want crops climate in, which I think we do, I think it should go in now because anything we do to tune stuff is kind of lost on the fact that we don't have the important thing that we want to add later."
- **20 December, after the biota's pictures and the turn's failed rulers:** "You can bring Lexi's land in, just make sure it's following like the real climate and all the real planets and stuff. Like I like the look of her land fine. But so long as it's like, you know, true to the region it's in and from the generation setting and so on. The same then goes for all that stuff. And the market rework, I mean, so long as it's true to reality, that's the main thing I want in."

## Doubts

- **Rulers worse since big-region:** the half start is hungrier than main's settled island, and two landings of eight stall at twice the area (planets 2 and 3: no iron, no rail).
- **Prices:** bar iron sells at 1.04 times pig iron against history's 2 to 3. The settled real wage climbs too soon (1.21 in 1800) since cloth was mended.
- **The supply line** leaves out plant and rent, so "market above the line" overstates the gap.
- **The squares** move a run: canals and rail courses read their house blocks (BACKLOG). Should they be only a record?
- **The gate** under six builds: timing bounds in tests fail. The test land's bound went from 1 s to 3 s.

## Only on this machine

- **Briefs** are in `.claude/night/briefs/road/`. `_playtest-common.md` holds the builders' environment and done-when.
- **Pictures** are in `.claude/night/pictures/<piece>/`.
- **Branches not on origin:** `supply-turn` and `biota`, with their worktrees under `.claude/worktrees/`, and the parked ones.
- **The gate's planets** are in `.git/gate/planets`. Every planet and globe was made again once on 20 December (Lexi's round 171, the globe's format 4).
