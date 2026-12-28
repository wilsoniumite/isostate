# no echo

## What the builder said

**branch**

piece/no-echo

**worktree**

D:/WS/isostate-work/copies/no-echo

**commits**

11

**blocks everybody**


**done**

- The echo among merchants. Cause: what a sack fetches elsewhere was the last market's price there, and merchants had made that price. Change: every bid now says whether the thing is to be sold again (market::TO_SELL), sown (TO_SOW) or used. The board tells what users bought, what they paid and what they offered in vain (WareLine to_use, use_usual, use_paid, use_offer). Out of that the new crates/trade/src/mouths.rs writes two figures every evening. `worth` is what users pay in that town, less waiting and rot until what lies there is used. `fetches` is that, or the worth in any other town less the cheapest way there, as far as news has come. `fetches` is never made of itself, so no hope feeds a hope, through any number of hands. Merchants go by no more than it (common::goes_for, sack.rs, looking.rs). No cap on a price, no list of goods, no number of hands. Before (planet 7, small, luck 1): rye in Greyclearing went from 6 pounds a tonne in January 1750 to 1,669 in May. After: month-end rye there stays between 2.6 and 16.4 in the months I printed, 1750 to 1752.
- A second echo that the brief did not have, found by printing who buys. The buyers of rye at 900 to 1,100 pounds a tonne in Greyclearing in May and June 1750 were the farms, 12.5 tonnes a month. The likely reason, read from the code, is seed: fields/seed.rs reckoned what next year's rye would bring by the mean of three years, which the merchants had made. Farmers now reckon seed by what users pay in their town, or by what it fetches where nobody there uses it (WareLine::as_used), and seed no longer counts as use when the users' price is told.
- What farmers sowed for the bubble. Rye reaped on planet 7, luck 1, in tonnes for 1750, 1751, 1752 and 1753: before 291, 694, 1,728, 2,449; after 299, 193, 197, 394.
- A shelf that sold to the shelf across the street took that for custom and laid in more. What merchants buy in a town and do not carry away again no longer counts as sales of the seller (Shelf::passed, mouths::stays_here).
- Two refinements after looking at printing presses and pumps. What is left unsold on the stalls is worth no more to a user than it would have cost him there. And what somebody offers in vain counts only for as much as he would buy: one offer of 585 pounds in Lianagrove had raised what pumps were thought to fetch to about 35 pounds in four other towns, while some 140 lay unsold.
- New tool `iso-run echo`: for each good and year, what was used, what users bought and paid, what merchants bought and paid, how much of it they had of other merchants, and the pounds that went round for nobody. `--good LIST` prints every month and town with who bought at what price.
- Smoke test as an alarm: "no good goes round among merchants for a year beyond what its users pay and use". It lives two years. With the price mend switched off in a trial build it fails (rye: 75,716 pounds for nobody, 40 times what users paid); with it, it passes.
- For the player: a measure "Price paid by users" with its tooltip, read back on earlier days too. The card of a good in a town shows it when the market price is more than a quarter above it. I looked at the picture and mended the missing "/t".
- Treaty "Who uses it in the end" (named, no number) and the OPEN.md entry rewritten with what is left.
- Tags: ready/no-echo-1 to ready/no-echo-4, each including the merge of piece/last-cabbage. Take ready/no-echo-4, which is the head of the branch; it differs from -3 only in OPEN.md.

**not done**

- Other readers of prices (what farmers choose to sow in fields/choose.rs, founders, breeders, people/stores.rs, works) still read the market price. I looked where they read it and left them on purpose: in these runs the market price no longer runs off once merchants and seed are grounded, and rye sown fell back without touching them. I did not try each of them by itself.
- `iso-run worth` (homes use a head) was run with the build before the last two refinements and not repeated.
- Planet 5 was lived with two kinds of luck only; planet 7 with six.

**measured**

- Smoke tests: all 53 passed at commit 9fe57281d; the last commit changes only OPEN.md. An earlier build failed one (an earlier day is told alike), because the new measure was not read back; mended. The unit tests of market (2) and world (1) passed before the last trade changes.
- Worst ten BEFORE, planet 7, 1751, by pounds for nobody (trial build with only the price mend switched off): rye 82,456; tea and coffee 1,516; oats 1,109; soda and potash 820; scrap copper 802; shoes 686; tobacco 543; antimony 174; wine 146; pumps 138. In 1750 rye 75,716.
- Worst ten BEFORE, planet 5, 1750: rye 8,584; cattle 7,890; shoes 1,000; tobacco 955; oilseed 912; clover roots 873; camels 677; coke 488; pumps 367; tallow 325. In 1751 silver leads with 6,161, then rye 2,406.
- AFTER, last code, largest of each year. Planet 7: shoes 651 (1750), pumps 150 (1751), printing presses 184 (1752); rye 196 in 1750 and not among the first five after. Planet 5: shoes 1,051, oilseed 653, clothes 1,243.
- Eight years, planet 7, mean of six kinds of luck, before -> after: people at the end 215,200 -> 215,300; hungry at year ends 134 -> 111 (t -0.8); died of hunger in all 1,948 -> 1,869 (t -1.5); works at the end 1,230 -> 1,265 (t 2.0); real wage 1.32 -> 1.31; coin of merchants 31,300 -> 32,900; wheat 3.12 -> 2.69 pounds; rye 19.7 -> 3.3. The same or a little better; the prices of rye and wheat are the clearest change.
- Eight years, planet 5, two kinds of luck, before -> after: people 335,400 -> 334,900; hungry 791 -> 428; died of hunger 4,459 -> 4,775 (luck 1 is worse, 4,318 -> 5,198; luck 2 better, 4,600 -> 4,352); works 1,914 -> 2,036; wheat 5.7 -> 5.2 (luck 1 dearer by 1.2, luck 2 cheaper by 2.4). Two pairs prove nothing either way.
- Output in pounds of the day is 1 to 33 in 100 lower with the mend in the four runs I compared (planets 5 and 7, lucks 1 and 2). It is counted at current prices, mad ones among them, so it is no measure of goods.
- Homes use a head at first prices (build before the last two refinements), 1750, 1751, then the mean of the years after: planet 7 before 4.22, 3.97, 4.36, after 4.18, 3.98, 4.32. Planet 5 for 1750 and 1751: before 3.91, 3.87, after 3.91, 3.87.
- Gaps left open where both prices were paid, pounds a week, 1750, 1751, 1752: planet 7 before 12,122, 4,893, 11,711, after 2,186, 2,107, 3,428; planet 5 before 9,271, 10,332, 8,294, after 9,645, 6,273, 4,653. So corn still goes from cheap to dear. How far corn prices lie apart is mostly the same or less; on planet 5 in 1751 it is more for wheat (0.34 -> 0.41) and barley (0.34 -> 0.42).
- 1900 on planet 7 lives a year with the last code: 471,674 people (before 471,497), works 1,972 (1,964), hungry on the last evening 230 (96). One run each.
- Speed: trade and the evening take the same time as before on 5 towns (90 days, one thread; build before the last refinements). Not measured with many towns.

**still wrong**

- small: goods of which a handful is used in a year (pumps, printing presses, cotton, antimony) still pass between merchants some two to five times for each one used, below what users pay, for some hundred pounds a year. Seen with iso-run echo on planets 5 and 7 to 1752 with the last code. The build before it had pumps on planet 5 at 11 times and 589 pounds, which would have set off the alarm there.
- small: the alarm lives one place only (the small region of planet 7 that the smoke tests share). Its two limits, five times over and 500 pounds a year, are my own choice.
- not known: seed for spring sowing is still dear for some weeks in towns that kept none: rye at 34.5 pounds a tonne in Swallowcote at the end of February 1751 with bread rye at about 5 elsewhere. Seen in the monthly table. I did not find out why nobody there keeps enough or why carts come late.
- not known: on planet 7, luck 2, homes pay some 94 pounds for an ox in December 1750 while a horse costs about 8. It is no echo: the buyers are homes, and without the mend they paid 79 in June 1750. With the mend oxen were dearer that winter (77 to 95 against about 12), and price_level stands higher all eight years. Seen with iso-run echo --good oxen and iso-run coin; I did not look into what homes want them for.
- not known: whether the deaths of planet 5, luck 1 (880 more in eight years) are luck. Tried with one pair only.

**other crates**

- CHANGES WHAT IS KEPT (world::FORM is left alone): WareLine, Quote and OffLand in board, the price memory of a ware in world/wares.rs, Shelf and Common in trade, Want in fields.
- market: flags TO_SELL and TO_SOW, Bid::is_to_sell and is_to_use, use_in_vain.
- board: seven new fields on WareLine (to_use, use_usual, use_paid, use_offer, worth, fetches) and OffLand::lies, WareLine::as_used, Board::ware_told for towns from which no letters come.
- world: Met, wares.rs, market_day.rs, joined.rs, standing.rs, and a new echo.rs that only the tool and the smoke test read.
- fields: seed.rs (what seed is worth), Want::sows, held.rs (measures lying in a town told beside the weeks).
- record: the measure use_price and its reading back in then.rs. screens: one line on the card of a good. words/en/record.toml: two entries.
- app: alone/echo.rs and one smoke test.

**pictures**

- D:/WS/isostate-work/scratch/no-echo/rye_card.png

**for the manager**

- Merge ready/no-echo-4. main had nothing new at hand-in, everything is committed, and piece/last-cabbage is in the branch.
- The brief's cause was half of it. The merchants' echo is as described, but the largest buyers at mad prices were farms, so a mend in trade alone would have left a price that feeds itself through the seed.
- The eight-year figures compare a build of main with last-cabbage, in which nobody goes by the new figures, with the last code. The "before" tables of the worst ten come from a trial build with the price mend switched off but the mend of the shelf across the street in it.
- In correcting the field list above: WareLine has six new fields, and OffLand::lies is the seventh.
- While measuring I ran more side by side than the four threads of my share, at times about twelve, within the sixteen you allowed.
- Printouts are kept in D:/WS/isostate-work/scratch/no-echo (life-wo-* is before, life-wj-* the last code, life-wi-* a build between; wo-* and wi-* the echo tables; gaps-base-* and gaps-last2-*). Trial planets, games and program copies are deleted.
- Worth a builder: homes that buy oxen at ten times the price of a horse, and seed that nobody has kept.

## What the second pair of eyes said

**eyes**

None

## Moved here from OPEN.md

Word for word what stood there on 28 December 2026 (`git show b5ba88199:OPEN.md`). What of it is still open has a line of its own in `open/`.

* **Prices still rise tenfold in twenty-five years on planet 5** (26 December; small region, lucks 2 to 5, 1750 to 1775, 0.17.0 beside 0.17.1, mean of the last ten years). Without the echo of `no_echo` and the pinches of cabbage the price level is 35 in 100 lower (t -5), bread and wheat a fifth (t -2.6 and -2.1), and it still goes from some 170 to
  between 880 and 1,470 where it went to between 1,300 and 2,700. So the echo was a part of it and not the most. Silver that floods the country is what is suspected for the rest, and nobody has weighed it. People, hunger and works are the same. **Not settled:** what an hour buys (`real_wage`) is lower with the mend in four lives of five on planet 5 (12 in 100 lower over lucks 2 to 5, t -1.5) and on planet 7
  with its one luck: wages fell as much as bread did, and other things did not. That may be luck. The runs lie in `scratch/manager/long` and `long2`.

* **Merchants who sold to one another** (26 December, `no_echo`; mended). Rye on planet 7 (small, luck 1) went from 4 to 1,000 pounds a tonne in 1750. Two echoes fed one another. Merchants went by what the last market in the next town had paid, and
  that was paid by merchants; and the farms, who bought most of it, took it as seed at up to 1,100 pounds a tonne, because they reckoned next year's rye at the mean of those same prices. The market knows now who buys to use a thing, who to sell it again and who to sow it, the
  board tells what users pay and what a load can bring to users here or in any other town less the way (`trade::mouths`, treaty *Who uses it in the end*), and merchants and seed go by that. Merchants laid out some 76,000 pounds a year for nobody on rye alone, and hundreds now.
  Farmers had sown six times the rye for it (1,730 tonnes reaped in 1752, and 200 to 300 without the echo). `iso-run echo` lists what goes round, and a smoke test is the alarm. **What is left:** things of which a handful is used in a year (printing presses, pumps, cotton, antimony) still go through five to twenty hands' purchases for each one used, below what users pay and for some hundred pounds a
  year in all: each merchant takes the last user's price for that of the next. And in January and February seed for spring sowing still costs up to ten times what bread corn does, for a few tonnes, in towns where nobody has kept any.

* **Forty grams of cabbage** (26 December): a price as a power law of what is wanted has a buyer at any price, so the last vegetables of a season went for 80,000 pounds a tonne in grams. Whoever buys something to eat now buys a whole pound of it, out of what he has for that want until his next trip (`Shelf::takes_whole`). They end
  near 1,200 (planet 7, small, luck 1); what homes use is the same with and without, on planets 5 and 7 for three years.
