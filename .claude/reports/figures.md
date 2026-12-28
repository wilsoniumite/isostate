# figures

## What the builder said

**branch**

piece/figures

**worktree**

D:/WS/isostate-work/copies/figures

**commits**

10

**blocks everybody**


**done**

- Tags: ready/figures-1 and ready/figures-2 both stand on the last commit, b5950475a. They cannot be taken separately, because the lines were mended while the page was being made. Main (cc163ad47) is merged in. All 51 smoke tests passed on that commit in 439 s.
- THE LINES (record/list/country.rs, record/linked.rs). New for the country, and for towns where it has a meaning: price level, price of output (deflator), output and output a head in steady prices, output for an hour, hours worked, wages in income, works in use, houses begun, unequal incomes and wealth (Gini, by heads over the groups). For the country only: M0, M1 and M2 (M2 equals M1, and its tip says why), how often money turns by output and by all payments, all payments, money that lies still for a year, all debts, all debts and the state's debt beside output, what families get, saving (its rate, and beside output), building and building beside output. Loans beside deposits is there for country and town. By good: how much families buy, and what making it adds to output.
- PRICE LEVELS. My first way linked by last year's prices alone, and the two levels ran apart (deflator 45 against price level 248 in 1752), because goods out of season had odd prices. Now each year is held against the year before by the middle of two lists (Fisher). What families buy goes month by month against the same month's list; what is made goes over twelve months. After that the price level moved with the game's own cost of a living (wage divided by real wage): 1.73 against 1.66 in 1752, 2.10 against 1.76 in 1755, 1.92 against 1.92 in 1756, each beside 1750. That was with a first year chained month by month; the first year now goes against its first month, and I did not repeat the comparison.
- WORKS IN USE took three tries. Weighed by hands, a master sitting in an idle shop made it nearly nought; weighed by worth, a few dear idle plants pulled it to 7 to 17 in 100. Now each plant counts for the hands it has when all of it runs: 36, 34 and 23 in 100 for 1750 to 1752, where the older `busy`, which leaves idle plants out, says 60, 54 and 47.
- THE REFERENCE. One table, record/src/like.rs, with 43 of our lines and 44 series numbers. I looked every number up on fred.stlouisfed.org and compared its title. Tooltips of a country's or a town's figure end with, for example, 'Like GDP at FRED; ours leaves out rents, trade, carriage and what the state does.' Lines with only a cousin there (real wage, unequal wealth, births) have none.
- THE PAGE, The country in figures. Reached from Money, from the graphs page, from the graph over the timeline, from the country's story, and by 'Look it up' in the tooltip of any number that stands on it. Shelves on the left with a search that finds a line by our name, by a good, by what economists call it (unemployment, velocity) or by the FRED number. On the right one graph with title, unit, whose books, last value and change on a year; spans; as it is, change on a year, 100 in a year; by ratio; up to three lines with scales of their own; one line divided by another; country or one town.
- ADDED beyond the task: a switch 'Over twelve months', on by itself for lines with output in them, because the harvest spike hid everything else.
- HARD TIMES are grey by this rule: a whole year in which the country made less, in steady prices, than in either of the two years before. Whole years because each has one harvest, two of them because a usual year after a rich harvest is no misfortune. With one year to compare with, 5 of 14 years were grey; now 2 are (1756 and 1763 in the pictures). The tip says all this.
- WRITE AS A SHEET puts date and values with commas between into the folder `figures` beside the kept games and shows the path. I read the files it wrote.
- Large letters: at 1280 by 720 with text twice as large the page ran over the edge of the window (20 things in the check). It now scrolls, and the check finds nothing.

**not done**

- No history was compared by fingerprint, since the fingerprint also covers the new field for debts and so differs. Instead the 14 usual figures of planet 5, 1750 to 1752, are the same to the last digit, old program against new.
- I did not add map views for the new lines, so their tooltips have no 'On the map'.
- ROADMAP row G15 and the page What is new are left to whoever merges.
- Saving is tied to no term anywhere in the game, so M2 is M1 by another name. Nothing was invented for it.

**measured**

- Planet 5 (--quick --cut 120,160 --before 0), old program against new, 1750 to 1752: all 14 usual figures equal, only seconds and fingerprint differ.
- All smoke tests on the last commit: 51 passed, 439 s. The same on the commit before it: 51 passed, 440 s.
- Output as the board tells it, planet 5: 11.5 million pounds a year at the end of January 1750, 9.2 in February, 4.6 in March, 5.9 in April, 2.3 in May, 2.1 in July.
- What making horses adds: 1.80 million a year at the end of January 1750, 55,000 on day 200. Jewellery 1.13 million against 5,900.
- Kept game of planet 5 in June 1765: money turns 2.2 times a year by output (over twelve months); 60 in 100 of all coin and notes have not been paid with for a year, tills and drawers among them; M1 is 1.03 times M0.
- Planet 7 (hard ground), end of 1752: money turns 3.7 times by output and 5.7 by payments, debts are 5 in 100 of output, Gini 0.27 for incomes and 0.53 for wealth.
- Taking the pages down: 0.36 s a year with the first form of the new lines against 0.40 s before, on a busy computer, so no difference to be seen.

**still wrong**

- broken (not mine, not mended): what the board says was made in the first months is the plan of the first day (world/wares.rs, stands_good), with some thirty times as many horses, clocks, lamps and jewels as are made later. Every line with output in it stands nearly twice too high in 1750 and seems to crash in 1751. Hard times are therefore reckoned from the second year on. Found by running 31 and 200 days and by a sheet of the first year; written into OPEN.md.
- small: in so small a country the price level jumps by a tenth from month to month, and a town's by far more, because it goes by the prices of single market days. Seen in the pictures; the switch over twelve months smooths it.
- small: the first month is 100 for the price level, and prices rose sharply in the months after it, so the mean of 1750 is already 162 in the kept game.
- not there yet: `output` leaves out rents, trade, carriage and the state's own work, which GDP has. The tooltip says so; I did not change the older line.
- not there yet: unequal wealth goes by coin, savings and shares of firms. Ground and houses have no price on the board.
- small: building beside output has mending in it, because building sites and menders pay out of one kind of purse in the books.
- not known: in a country begun in 1990 (planet 7) the price of output stands at 509 at the end of 1991, the price level goes from 93 to 374 and the real wage halves. I ran it once with the earlier way of weighing works, and did not look for the cause.
- not known: the page beside a second history (dashed lines), a month long gone that is lived again on this page, a game of more than fifteen years, a country of hundreds of towns, and inks for eyes that see red and green alike were not tried. The page was looked at in one kept game only, in pictures and never in the window.
- not known: how our lines differ from the FRED ones is written from what I know of those series. I checked their numbers and titles, and not their notes.

**other crates**

- board/pages.rs: one field more, Lies.owes, what each kind of owner owes on loans and for goods on trust. It CHANGES WHAT IS KEPT, and so do the new lines in the record's pages; world::FORM is left alone.
- world/purses.rs: the weekly count of coin, which goes through all promises anyway, adds up what is owed. No rule reads it.
- ui (graph.rs, plot.rs): graphs can have scales at the right and grey stretches of time. Graphs that use neither are drawn as before.
- app (view.rs, walk.rs, looks/every_page.txt): `open figures`, and the page is in the walk through every page.
- record outside the list: ask.rs (a figure can be held against one that is known for the country alone), fold.rs, then.rs, money.rs (output and what each good adds now come from one function).

**pictures**

- D:/WS/isostate-work/scratch/figures/last/three.png
- D:/WS/isostate-work/scratch/figures/look4/over.png
- D:/WS/isostate-work/scratch/figures/look8/still.png
- D:/WS/isostate-work/scratch/figures/look8/tipm.png
- D:/WS/isostate-work/scratch/figures/look5/s1.png
- D:/WS/isostate-work/scratch/figures/look6/town.png
- D:/WS/isostate-work/scratch/figures/look6/s2.png
- D:/WS/isostate-work/scratch/figures/look9/yr.png
- D:/WS/isostate-work/scratch/figures/last/then.png

**for the manager**

- Raise world::FORM at the merge: games kept before this cannot be read rightly.
- I would mend the plan of the first day next (stands_good and whatever hands it thirty times too many horses, clocks and jewels). It is the first thing anybody will see on this page: output falls by more than a third in 1751, and nothing happened.
- The game takes no name, colour or mark of FRED and opens nothing there. The page says once, small, that it has nothing to do with the bank.
- Some pictures are older than the last mends: in look8/inuse.png the works in use are still weighed by worth, and look8/un.png shows two lines of one name, which are told apart since.
- The walk through every page also reports things that are not from this piece: '+3,399%' cut short on Goods, and 'None' on Government and on Notes.
- My trial games, planets and programs are deleted; pictures, sheets of figures and scripts are left in D:/WS/isostate-work/scratch/figures. Windows Defender did not interfere as far as I saw.

## What the second pair of eyes said

**eyes**

None

## Moved here from OPEN.md

Word for word what stood there on 28 December 2026 (`git show b5ba88199:OPEN.md`). What of it is still open has a line of its own in `open/`.

* **The country in figures (26 December 2026).** (1) What the board says was made in the first months is the plan of the first day and not what anybody made (`world/wares.rs`, `stands_good`): on planet 5
  (`--quick --cut 120,160 --before 0`) output stands at 11.5 million pounds a year at the end of January 1750 and at 2.4 in June, for the plan has thirty times as many horses, clocks, lamps, stoves and jewels made as are
  made afterwards (horses 1.8 million a year in January, 55,000 in July). So the mean of 1750 is nearly twice too high, on every line that has output in it, and hard times are reckoned from the second year on.
  (2) `output` leaves out rents, trade, carriage and the state's own work; an economist would have them in. (3) How unequal wealth is goes by coin, savings and shares: nobody names a price for the ground and the houses of a
  family. (4) Prices of a single market day make the price level jump by a tenth from month to month in so small a country; "Over twelve months" on the page smooths it.
