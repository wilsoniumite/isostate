# mad prices

## What the builder said

**branch**

piece/mad-prices

**worktree**

D:/WS/isostate-work/copies/mad-prices

**commits**

12

**blocks everybody**

- Take the whole branch if you can: HEAD 3b4259b5c, tag ready/mad-prices-5. It is what stops a country in long lives, it stands on main 12121197d, and all 52 smoke tests pass on it.
- The tags are cumulative steps on that main. ready/mad-prices-1 (f78b8b3aa) passed all 51 tests of then. ready/mad-prices-2 (f913f763c), -3 (56d207d5d, the handcart) and -4 (f8e25c418, bids for worn parts) each passed all 52.

**done**

- WHO SELLS, farms (fields/sell.rs, week.rs, tools.rs). Cause: a farm that looked for one more horse offered none of its own at any price, so a town sold a hundredth of a horse in a week for 3,000 to 30,000 pounds. Feed, and teams that were to go, were held at 1.7 times the price of the day, which ratchets. Change: they sell a beast from the plough for a hair more than it is worth to them, and feed for what the beasts bear or what it is worth to keep.
- WHO SELLS, foals (fields/prices.rs). Cause: 95 in 100 of the young horses that were for sale were killed at home for the hide while a horse fetched 90 pounds, because every team that could be had out of a yard counted as unsold stock. Change: a farmer looks at what stands unsold in the farmers' own yards. The part driven to market on foot went from 0.05 to 1.00 in all towns I printed.
- WHO SELLS, first day (fields/open.rs). Cause: the plan took every grown foal to be for sale and none for the place of the old mares, so there were a third too few mares. Change: the old ones are replaced first. Both small countries lost horses every year from the first day; on planet 7 there are now 6,536 at the end of 1750 and 6,159 at the end of 1754.
- WHO BIDS, farms (fields/tools.rs, learn). Cause: drills and hoes could be drawn by horses alone, so there a horse was worth all that the spade would have cost, beside thousands of oxen at 6 pounds. Change: every tool that goes behind a horse can go behind any beast that draws, derived from each beast's draught as the carts already did. This was the largest single step: a horse on planet 5 went for 18 to 34 pounds in 1750-52 where it had gone for 94 to 120 in the same three years just before it.
- WHO BIDS, families (people/shelf.rs, bears). Cause: a coach's horse was worth what getting about costs, which is mostly what coaches with such horses cost. Change: it is worth another way that does not run on the same thing, and no more than the family gives for a unit of that want.
- WHO BIDS, carriers (trade/carrier.rs). A yard sells its horses for more than they save it there. It weighs horses against oxen for as many as it could have, where before it did so only if there were enough for all it lacked. It bids from what a beast costs in earnest.
- WHO BIDS, works (works/market_day.rs, year.rs, memory.rs). Cause: a plant with a worn part bid so many times the price of the day, so its own last bid drove the next one: gypsum up to 284,000 pounds a tonne, and 100 to 300 times its cost for years on planet 5. Change: the prices of the reckoning are kept with the order (Mend::at).
- WHAT IS A PRICE (cost::a_whole_one, world/wares.rs, cost/town.rs). Where less than one horse, one cart, a sack, or a cartload of what is dug, felled or mown was sold in a month, going, told, slow and long move only in the measure in which it was sold. Whoever reckons a cost takes what it costs to send for if that is less. The region's fares are a mean by ratio (trade/fares.rs).
- HANDCART (from FROM_THE_MANAGER.txt; facts/ways.toml, words, trade/carrier.rs). A man with a two-wheeled cart is one more carrier on earth, gravel, stone and paved roads. A carrier who is short of horses asks no more for a road than such men or a porter would, so his bid for a horse ends there too.
- HOW TO SEE IT: iso-run coin says for each year (on stderr while it lives) the five dearest goods beside their cost, a horse, an ox, hay and a cart, what a tonne to the next town costs, works that run and their hands. At the end it names what stood for a year in a town at over 100 times its cost with hardly any of it sold (crates/app/src/alone/dear.rs).
- ALARM: a smoke test 'nothing stands for a year at a hundred times what it costs ...' (two years on the small region, some 45 s), and a cargo test for crumbs in world/wares.rs.
- Written down: a treaty without a number, 'What a price says, and who sells', and an entry at the head of OPEN.md.

**not done**

- Size of works: left out, it is no small step. Founders do ask how much would be bought (works/prospect.rs, weigh, takes the size from buyers.room). Why three soap works were as large as a town I did not find out.
- The manager's tiny check (some towns, few horses, who has them in the end and at what price) was not made. A yard still does not do a part of its loads by hand while its horses do the rest: the handcart takes over a kind of way altogether where it is cheaper, and else only holds fare and bid down.
- Stella's region was lived from 1750 to the end of 1788 and not to 1826, and with the program of 67542ddd7 (handcart), so without the last two mends (bids for worn parts, cartloads). Her planet file of 0.16.0 cannot be read by 0.16.1; I made planet 1 anew and took the region it offers, which I take to be the same but did not compare.
- The sessions of planets 5 and 7 did not all reach 1790: planet 7 to the end of 1789 with the handcart program; planet 5 to 1774; with the last program planet 7 to 1775 (lucks 1 and 2) and planet 5 to 1764.

**measured**

- Stella's region (planet 1, whole), main 0.16.1 against this branch at 67542ddd7, one luck. What homes use a head at first prices: 1755 3.89 / 4.19; 1759 3.67 / 4.22; 1764 2.40 / 3.87; 1767 2.14 / 3.75; 1771 2.03 / 3.92.
- The same, people: 1767 904,000 / 993,000; 1771 907,000 / 1,045,000. Prices beside the first day's: 1767 6.6 / 2.5; 1771 11.2 / 2.6.
- On main a horse was sold for up to 38,760 pounds in 1754 and 1,033,237 in 1771 there. On the branch the mean was 78 in 1771 and 114 in 1788 (226 in the dearest town); some 10,000 horses stand in 1788, and 14,000 to 15,000 stood in 1750-53.
- The same region at the end of 1788, branch only: 1.38 million people, 9,560 of 10,981 works run with 34,519 hands, a tonne to the next town 3.85 pounds (7 in the dearest).
- Four pairs to the end of 1756 (lucks 2 and 5; planets 5 and 7), main / branch at 67542ddd7. Homes use: 3.92 / 4.18, 4.08 / 4.22, 4.05 / 4.33, 3.91 / 4.11. Made a head: 4.92 / 5.20, 5.12 / 5.32, 5.34 / 5.41, 4.88 / 4.95. People are the same within 1 in 100.
- Planet 7 to the end of 1789, luck 1, main / branch at 67542ddd7: homes use 3.82 / 3.69, made 4.52 / 4.46, people 361,000 / 366,000. So after forty years there is no gain there.
- Planet 5, luck 1: mean price of horses in markets above 100 pounds rose on main from 173 (1750) to 649 (1758). Last program: 117 pounds in 1764 with all prices at 3.9 times the first day's.
- Beginning in 1900 and 1950 for a year, planet 7, last program: 784 and 1 hungry; main 743 and 209; steps between had 276 to 628 and 2 to 175. One luck each, so no more than 'they live'.
- Speed: eight runs side by side, main / branch, 389 / 428, 224 / 221, 426 / 372, 214 / 232 seconds for seven years: no difference to be seen.
- Smoke tests at the last commit's program: all 52 passed in 203 s.

**still wrong**

- broken: the alarm at the end of iso-run coin still finds one with the last program: rock salt in Eelbridge (planet 5, luck 1) for 18 months at 454 times its cost. China clay went for 536 to 602 times its cost in three years on planet 7 with luck 2. Not traced. My guess is works/market_day.rs, holds_up: a works that lacks one small thing gives all that the run leaves over, and that is told as the price.
- not known: the new smoke test is a weak alarm. I ran it with main's fields, people, trade and world under it and it PASSED, since the old fault took years to run away. It would catch something much worse. The long lives with iso-run coin and the unit test for crumbs are what really show it.
- not known: horses still get fewer over decades, planet 5 from 7,400 to about 3,600 in 14 years, planet 7 from 6,500 to 3,200 in 40, and stand at 5 to 12 times what the sums say one costs to rear. Seen in the yearly lines of iso-run coin; oxen do more of the work by then, but I did not show that this is the reason.
- small: farmers keep about half of the young mares to breed from whatever the price is, since a mare's worth follows the price of her foals (fields/breed.rs), so a shortage lasts years longer than it should. Seen by printing every town's herd for 1750-54 on planet 5.
- not known: carts get fewer (planet 7 1,450 to about 1,000 in eleven years) and go for two to four times what they cost to make. Not looked into.
- hard ground: salt stood at 177 times its cost in Stella's region in 1767 and is sold by some sixty tonnes a month, so it is a real want and no crumb; 23 times by 1775. Whether anybody could make more there was not tried.
- small: load and pace of a handcart (250 kg out, 15 to 20 km a day) are from memory, partly the manager's note, and marked so in facts/ways.toml. By them a tonne by hand costs only about twice what it costs by horse and cart, which seems little.
- small: camels go for 15 to 25 times what the sums say one costs to rear, a few a month; the sums seem to leave out most of the keep of the mother.

**other crates**

- Changed: fields, trade, people, cost, world, works, app; board only in a comment (WareLine::going). Facts: facts/ways.toml (four carriers). Words: words/en/machines.toml (four names).
- Changes what is kept: works::Mend has a new field `at`. The added tools in fields (Lay::helpers) and the handcarts in facts/ways.toml shift places in lists that worlds refer to. world::FORM is left alone.
- New at the door of cost: cost::a_whole_one(facts, givens, good), with the given SACK_T. cost::to_have now takes what it costs to send for where less than a whole one was sold in the month.
- Entries for saltpetre and explosives were not touched.

**pictures**


**for the manager**

- The guess in the report was half right: there was a ring in what people bid, but it could only run because hardly any horse was ever for sale. Farms with hundreds of horses offered none, foals were killed for the hide, and there were too few mares from the first evening.
- I stopped with usage near its end: the strongest next step is Stella's region with the last program to 1826, and a look at rock salt and china clay with the bids printed.
- Give the treaty its number (it stands as 'new' under the last row of the table in TREATIES.md) and raise world::FORM.
- No pictures: nothing on the screen was changed but the name Handcart, and I did not look at a page that shows it.
- Printouts are in D:/WS/isostate-work/scratch/mad-prices: her/base.trace and her/b2.err (Stella's region before and after), b2-*, b3-*, b4-* .err and .txt, check1 to check5.txt. Trial planets and most programs are deleted; b4.exe is the last program (it was built before the last commit, which added only text to OPEN.md).

## What the second pair of eyes said

**eyes**

None

## Moved here from OPEN.md

Word for word what stood there on 28 December 2026 (`git show b5ba88199:OPEN.md`). What of it is still open has a line of its own in `open/`.

* **A horse at a mad price** (26 December, `mad_prices`; a horse cost 618,791 pounds in Stella's country of 1826). Six causes, each by itself no small thing: farms that looked for one more horse offered none of
  theirs at any price; nineteen of twenty foals were killed for the hide, because all teams that could be had out of a yard counted as unsold; the old country had a third too few mares; feed and teams were
  held at 1.7 times the price of the day; a coach's horse was worth what coaches cost, which is their horses; and drills and hoes could be drawn by horses alone, so a horse was worth the spade beside ten thousand
  oxen at six pounds. A seventh of the same kind for all that works mend with: they bid so many times the price of the day. Her region lived again from 1750 (planet 1, whole, some 800,000 people), before and
  after: a head used 2.40 and 3.87 in 1764 and 2.14 and 3.75 in 1767, at the first day's prices; prices stood at 6.6 and 2.5 times those; 904,000 and 993,000 people. Small regions of planets 5 and 7 to the end of
  1756 under lucks 2 and 5: homes used 3.92, 4.08, 4.05 and 3.91 before, 4.18, 4.22, 4.33 and 4.11 after. `iso-run coin` prints for each year what stands dearest beside its cost, a horse, an ox, hay, a cart, a tonne to the next town and the works that run. Weak or left:

  - The alarm of `iso-run coin` still finds one: rock salt stood in Eelbridge (planet 5, luck 1) for 18 months at 454 times its cost, and china clay goes for 500 to 600 times its cost in single years on planet 7 with luck 2. A works that has
    all but one small thing for a run gives what the whole run leaves over for that thing (`works/market_day.rs`, `holds_up`), which is true for one week and is told to the country as the price. Nobody asked yet why no one digs them.
  - Salt stands at 100 to 180 times its cost in Stella's region from the sixties on, and is sold by the sixty tonnes a month: nobody makes enough of it. That is a want and no crumb, and was not looked into.

  - The alarm of `iso-run check` lives two years, and the old program passes it: it took a dozen years to run away. In long lives `iso-run coin` says at the end what stood so for a year. The memory of prices has a test of its own (`world/wares.rs`).
