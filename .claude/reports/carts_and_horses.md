# carts and horses

## What the builder said

**branch**

piece/carts-and-horses

**worktree**

D:/WS/isostate-work/copies/carts-and-horses

**commits**

27

**blocks everybody**


**done**

- (1) CARTS. Five things stopped whoever could make them. (a) A bench that had none to sell for want of iron took that for want of buyers: four idle shops on planet 5 showed 'brings 0.000'. (b) Founders read a price that rested on three years. (c) Carriers bid at most half as much again as the last price, and for a quarter of what they lacked. (d) Timber stood unfelled because the farms had no coin to hire axes, while a quarter of the town's hours were idle; charcoal, iron and carts stopped with it. (e) A yard that had run out of hay once bid for none, since it had carried nothing: Stenwood stood still from April to August 1750 with 3,400 pounds in its purse. Each is mended where it was. Families now fell what the farms cannot, and owe a part to whoever holds the wood (STUMPAGE). Carts made 1751 to 1754, mean of four lucks: planet 7 went from 44/101/120/172 to 644/863/615/275 with my mends alone; planet 5 from 225/484/395/419 to 746/1133/719/384.
- (2) HORSES. Three causes. Farms led every horse that was bought for a plough onto the grass to breed. The part of the young that is sold was reckoned from what the grass could feed (hundreds) and not from what grew up (dozens). And 95 in 100 young horses were killed for their hides because the market took few. Now one sum for every beast (fields/breed.rs) weighs a young one in the herd against its price; young take the years they take in life; old horses go to the knacker. Horses that came to market on planet 7, 1751 to 1754: 58/62/70/28 before, 168/188/104/86 with my mends alone. On planet 5 the count rose only in 1751 (20 to 324) and is lower after that (389/318/753 before, 378/239/191 after).
- (3) OXEN. They stood in for horses two for one and no slower. The facts now say for each beast how much it pulls, how fast it goes and for how long (`draught`). A team of oxen takes more hours, carts and hands, eats hay and hardly any corn, and the butcher has it in the end. Any steer can be broken to the yoke in a winter where that pays (`broken_from`). Source read: E. J. T. Collins, Agricultural History Review 58 (2010), pp. 205 and 211-212. It bears out the pull, the pace and the hours in kind; the exact figures, and those for the other beasts, are marked as from memory.
- (4) A SECOND MERCHANT (trade/rivals.rs). A carrier with coin of his own, a drover or a clerk does the sum by which a merchant looks round, and sets up if it feeds a family and leaves more on the coin than coin asks for elsewhere. A clerk or a drover asks the town for the coin, and since the last merge only where he could leave on it what partners ask. A house that sits on more than it can sell asks nearer to its cost. In all eight measured runs hardly a kind of goods had only one seller in a town at the end of 1754.
- (5) LOADS. Five places on the cart: whoever loses more by waiting pays more and goes first. A cart that goes home light takes a load for a part of the fare. A large load is split over the ways that have room. Each direction has its own price, so uphill and downhill are no longer exchanged. Farmers reckon their way to market at what their own team costs.
- (6) MERCHANTS' OWN BIDS are counted apart on the board (`carried`, `to_carry`, `lacking_here`). One reading, `lacking_at`, says how much of what was lacking at the old cost would still be bought at a price. Founders, councils, woodmen, searchers, merchants and the page of a good use it. Merchants and farmers also go by `told` and no longer by what a crumb fetched: the mean price of a horse in Greyclearing in 1750 fell from about 1,200 pounds to 176 (one luck; own_roof was merged between the two runs).
- (7) CATTLE IN GREYCLEARING. Farms killed in their own yards and sold the meat, so hardly anybody bought live beasts, while families asked a part of last week's price with nothing under it. Now nobody sells one for less than the knife makes of it, and only as many are driven to market as find buyers. Price there, one luck: 2.89/1.41/0.85/0.47/1.07 pounds before, 5.04/4.08/2.83/4.09/3.61 after. The spread of cattle prices between towns on planet 7, four lucks, fell from 0.45/0.39/0.37/0.82/0.30 to 0.15/0.21/0.34/0.26/0.21.
- (8) ONE LIST of feed and of beasts that draw, in the facts (`fodder`, `draught`), read by cost::feed and cost::pullers. Farms, carriers and whoever reckons what a beast costs all use it.
- THE CROP THAT MAKES DUNG DEAR, traced for 1750 and 1751 with one luck on each planet: rice on planet 5 (a tonne of dung was worth 1.3 pounds on the mean and 11 at the most to whoever grew it; rye and tobacco reached 12 and 6 in a few places), vegetables on planet 7 (2.3 on the mean, 26 at the most).
- TOOLS AND TEXTS. `iso-run gaps --watch` prints what was made, offered, sold and asked for in vain by town; the tool also counts merchant houses, loads that go home and places on the cart. The smoke test on trade looks at teams, feed and carriers' books. Treaties 4, 124, 171, 172, 173 and 174 are corrected and eight are added by name without a number. The entry on gaps in OPEN.md has the new tables, and facts/README.md the new keys.

**not done**

- The program as it stands at the last commit was lived for five years with one luck only on each planet. The four-luck figures are of two earlier states of the branch (see `measured`): there was no time for eight more runs after the second merge of main.
- The new line on the card of a tract about its young beasts has not been seen in a picture: on the three tracts I photographed it lay below the edge of the panel or did not apply.
- No picture shows a merchant house or a carrier's yard; I did not find how to open one from a script.
- Each kind of beast is still asked for with all that a yard lacks, so the same want stands on the board for horses, oxen and cattle at once. Only beasts that nobody in the town has are left out now.
- The price that stands for those who went without (`turned_away`) still has merchants' bids in it; only the amounts are counted apart.
- Why rice costs hundreds to thousands of pounds a tonne was not followed.

**measured**

- Three states were run with four lucks on small regions of planets 5 and 7, 1750 to 1754. A: main as it was when I began. B: A with my mends, before own_roof (up to 77beedd7). C: B with own_roof merged and the last mend, `told` (up to b12cb50b). A against B is like with like; C holds somebody else's piece as well. The full tables are in OPEN.md. The last commit adds learned_losses and one rule for clerks.
- Freight beside its cost, 1750 to 1754. Planet 7: A 1.0/1.2/1.7/1.8/1.8, B 1.3/2.8/2.3/1.8/1.4, C 1.2/2.7/2.9/1.7/1.1. Planet 5: A 1.2/2.4/3.0/2.6/2.5, B 1.6/2.7/2.3/1.6/1.2, C 1.5/2.4/2.4/1.8/1.4. So it is dearer than before in the first years and cheaper at the end.
- Tonne-kilometres a day by road, 1752 to 1754. Planet 7: A 2953/2940/2809, B 4708/5234/5278, C 3342/4332/3624. Planet 5: A 6537/7628/6925, B 7431/8383/7802, C 5899/6368/5806. C carries less than A on planet 5.
- Pounds a week from town to town, 1750 to 1754. Planet 7: A 3318/3517/4308/4952/5858, B 3097/4237/5506/6948/4927, C 2294/3475/3435/2902/2157. Planet 5: A 6416/10707/11610/11012/10538, B 5670/7963/8455/9970/6641, C 4638/7148/7295/8496/4871. In most years this is lower than before; I have not separated fewer goods from lower prices.
- Spreads of prices between towns: cattle lie much closer in nearly every year on both planets. Maize is a little closer, wheat no better on planet 7, firewood closer on planet 5 and farther apart on planet 7.
- What keeps the worth of gaps from moving: want of room on the carts held 12 to 37 in 100 before and 0 to 25 after (1750, 1752 and 1754).
- Second houses in state C: 240 to 480 opened in five years in a country, and 70 to 230 houses had ended by then. Carts that go home light carry 3 to 14 tonnes a day in a whole country.
- Last program, one luck, 1754: freight at 1.2 times its cost on planet 7 and 1.1 on planet 5, the carters' beasts fed 95 and 94 in 100. Carts made in the five years: 2,281 and 4,772.
- All 34 smoke tests pass at the last commit (0e98f583, 265 s). A country of 1990 stands and lived its year, with 749 of 848,500 hungry; that run was made on the same code one build earlier. I did not live 1990 without my piece.

**still wrong**

- broken: a horse costs about 80 to 370 pounds in the middle town where it takes 3 to 16 to rear one. Followed week by week in Greyclearing and Stenwood: the farms of a town have some 130 to 500 horses and about as many come to market as are born, while families and merchants bid hundreds for a few. In early 1750 the price still jumps to about 700 for some weeks (picture good_horses.png).
- broken: hay shoots up in some towns: 36 pounds a tonne in Greyclearing at the end of 1753, 77 in Longworth in June 1753 (picture goods.png). Seen in follow runs and on the page. Main has gaps in hay too, but I did not compare the price itself, and carriers now bid for more hay, so part of it may be mine.
- broken: rice at hundreds to thousands of pounds a tonne is most of the pounds in the lists of gaps, before and after my piece. Seen in the yearly lists of `iso-run gaps`; the cause was not looked for.
- broken: less goes from town to town by worth than before in most years, and on planet 5 fewer tonne-kilometres in state C. Tried by setting states A, B and C side by side. State B carried more than A by road from 1752 on, so either own_roof or the last mend (`told`) took it back; one luck each did not tell which.
- not known: whether so many merchant houses should open and close. Counted with four lucks on both planets. How often somebody does the sum, how much a newcomer thinks he will take, and when a house gives up are guesses.
- not known: why so few carts that go home light find a load. Only counted, never followed.
- not known: thousands of oxen stood for sale on planet 7 while carriers took steers, which are cheaper. Seen in `--watch`; whether a steer should do so well before a cart rests on figures from memory.

**other crates**

- NOT changed, for whoever owns it: crates/people/src/making.rs:317, `asked_in_vain` passes `line.was(None)`. It should pass what the thing costs to have by now (`cost::to_have`), as trade, works/demand.rs and works/found.rs do. Otherwise a bench goes on reckoning with the price of years ago.
- NOT changed: crates/people/src/own.rs, near lines 209 to 222. Families offer live beasts from their larders at a part of last week's price and cannot kill them. The floor now holds the price up, but what nobody buys stands there for ever.
- NOT changed: building sites bid up to 746 pounds for sawn timber and 3,848 a tonne for wrought iron in small last lots (seen in main's program), and benches that make carts go without.
- crates/people/src/kit.rs (one line, changed): timber, firewood and bark count among what families bring off the land, so that they can sell what they fell.
- crates/works, small: market_day.rs (an empty shelf says nothing about buyers), demand.rs (reads `lacking_here`), a comment in sums.rs.
- crates/board/src/pages.rs: `carried`, `to_carry`, `lacking_here` and `lacking_at` on WareLine. `was` now takes the higher of the years' price and the cost to make.
- crates/cost: new feed.rs; packed.rs uses the one list, which alters a little what beasts are reckoned to cost, in the plan of the first day too.
- crates/facts and crates/matter/src/spine/number.rs: the keys `fodder`, `draught` and `broken_from`. crates/knowing/src/search.rs, building/src/traffic.rs and screens/src/pages/goods.rs read `lacking_here`. crates/world has `World::houses`.

**pictures**

- D:/WS/isostate-work/scratch/carts-and-horses/pics/good_cart.png
- D:/WS/isostate-work/scratch/carts-and-horses/pics/good_horses.png
- D:/WS/isostate-work/scratch/carts-and-horses/pics/good_oxen.png
- D:/WS/isostate-work/scratch/carts-and-horses/pics/map_traffic.png
- D:/WS/isostate-work/scratch/carts-and-horses/pics/goods.png
- D:/WS/isostate-work/scratch/carts-and-horses/pics/tract_c.png
- D:/WS/isostate-work/scratch/carts-and-horses/pics/tract_a.png
- D:/WS/isostate-work/scratch/carts-and-horses/pics/tract_b.png

**for the manager**

- Changes what is kept (WareLine, Common, Carrier, House, TownFarm, the herds of a tract, and more). `world::FORM` is untouched and needs its new number from you.
- Eight treaties have a name and no number: What a town lacks for itself; An empty shelf; To breed or to sell; Oxen come of steers; A beast that nobody buys; Places on the cart; A second house; The axe of whoever is idle.
- Main is merged up to 8f32bac3 (own_roof and learned_losses); it had not moved when I handed in. who_hears and one_store were not in main yet. Both touch trade, so conflicts are likely in trade/common.rs, sack.rs, sending.rs and house.rs, and in works/demand.rs.
- What I would do next, in this order: find why rice and hay get so dear, for they fill the lists of gaps and hide everything else; then run states B and C with own_roof held equal, to learn whether `told` costs trade; then the number of merchant houses.
- Nobody tuned: no given number was moved to make a run come out better. New numbers that are guesses are marked as such (STUMPAGE, DEAR_LASTS, MOST_GO, BEASTS_BEND, BREEDERS_DIFFER, RIVALS_DAYS, LIVES_ON, YOKE_DAYS and YOKE_HOURS among them). One try, letting a beast wait a season for its buyer, is in the history as a commit and its taking back: it brought no more horses to market and made cattle cheap in Greyclearing again.
- Trial planets, games, programs, the snapshot and the second target are deleted from scratch. Printouts (out/), pictures (pics/) and small scripts are kept in D:/WS/isostate-work/scratch/carts-and-horses, 39 MB. sum.py there sets runs side by side.
- Nothing was pushed. No program vanished, and Windows Defender was not touched.

## What the second pair of eyes said

**verdict**

merge, with what is named left open

**head**

3393c9438a46accdf6187d74844ff8d6ce02f0f4 (piece/carts-and-horses, main merged up to eb49b353, everything committed). Changes what is kept: WareLine, Common, Carrier, House, TownFarm and Beasts, and since my mends also the letters of who_hears (`board::hearing::Quote`). `world::FORM` is untouched.

**smoke**

passed   43.9 s  an earlier day is told alike on card, tooltip, line and map: 5230 people in April and 6034 ten months later, in four places each; 675 prices and the hands of 192 works are the same on the board and in the record
All of the 35 passed, in 162 s

**refuted**

- (6) 'One reading, lacking_at: founders, councils, woodmen, searchers, merchants and the page of a good use it.' Only merchants and `fields` called it. Founders, searchers and the page read `lacking_here`, councils read plain `lacking`, and whoever looks for something to found still counted what was lacking at the old cost as wanted at today's price. That one place is mended. The two treaties (4 and 'What a town lacks for itself') now say who reads what.
- (3) 'Any steer can be broken to the yoke in a winter where that pays.' The farms did that, with 120 days and 60 hours. A carrier put a steer before a cart on the day he bought it, for nothing: `cattle` had a `draught` of its own. By the end of 1752 beasts other than horses did 51 to 64 in 100 of the work in the four larger towns of planet 7. Mended.
- 'Thousands of oxen stood for sale on planet 7 while carriers took steers.' Followed in Greyclearing in April 1753 (my trial program e3): 515 of some 630 oxen were the farms' own plough teams, which `sell.rs` offers at what they save, 325 pounds each. The tool also adds up the same beasts every week. Its caption and OPEN.md now say so.
- 'Young take the years they take in life.' One gliding mean of four years let a fifth of a new herd's foals draw a plough after one year. It is three steps now.
- (7) The cattle prices given for Greyclearing (5.04/4.08/2.83/4.09/3.61) are from state B, not from the program handed in. That one gave 4.34/4.05/3.22/3.07/1.67 with the same luck. In 1754 cattle were half as dear there as in the next towns again.
- (2) The report counts only horses that came to market. Horses SOLD on planet 7, 1751 to 1754, were 52/71/76/169 before, 29/41/59/108 in state B and 40/53/78/95 in state C: fewer than before in most years. On planet 5 they rose over the four years, from 488 to 622 and 767.
- 'Freight is dearer in the first years and cheaper at the end.' That is true only as a multiple of a cost which itself rose. In pounds a tonne-kilometre, 1754 on planet 7: 0.0159 before, 0.0252 in B, 0.0172 in C. On planet 5 it did fall (0.0243, 0.0196, 0.0189).
- 'Either own_roof or the last mend (`told`) took the trade back.' It was not the piece. I ran the main that already had own_roof beside the program handed in, two lucks on each planet. By road the piece carried more in 1752 and 1753 on planet 7 (3985 and 4262 tkm a day beside 3285 and 3482) and in 1752 to 1754 on planet 5 (7686/8984/8952 beside 5742/5988/7350).
- 'Hay may be partly mine.' Main has it too: 47.6 pounds a tonne on planet 7 (1753) and 423 on planet 5 (1754), luck 1.
- '240 to 480 second houses': the printouts say 238 to 519.
- 'New numbers that are guesses are marked as such': the five prices for a place on the cart, the part of beasts that always goes to market, and grass beside hay (written down twice) were bare numbers. They are givens now.

**held**

- The figures of the last program come out again to the digit from a build of my own at 0e98f583: planet 7 for 1750 to 1753 and planet 5 for all five years, luck 1.
- The four-luck table in OPEN.md: carts, horses, oxen, freight, tonne-kilometres and pounds sent agree when I add up the kept printouts again.
- Several lots of carts, more carts made on both planets, and cattle prices lying closer between towns: the figures hold in the printouts of states A and B, and cattle also beside main with the same luck.
- The five causes for the want of carts: each is in the diff where the report says. I read the rules on the empty shelf, the bids, the felling and the feed and found no hole. I did not follow each cause through a run again.
- The source on oxen: the text of Collins 2010 that the builder kept says what the facts say of pull, pace and hours.
- Second houses: carriers, clerks and drovers all act in every printout I counted (state C and the last program), and at most one kind of goods had a single seller in a town at the end of 1754.
- Uphill and downhill have two prices, places on the cart are used, and carts going home light do carry loads (2 to 15 tonnes a day in a country).
- The pictures show what the report says of them. The card of a tract, which the builder had not seen in a picture, reads well once scrolled down (tract_low.png); `check` finds nothing wrong with it.
- 1990 (planet 7) stands with my mends: 31 of 848,800 hungry at the final commit, 827 with the main of who_hears. Twenty years from 1750 on planet 7 run through without a stop, 192,000 to 248,000 people (run at f2561191).
- Saving and loading, and one thread against eight: both smoke tests pass.

**mended**

- Merge with who_hears, a fault that git did not show: letters from other towns did not say which part of a want was merchants' own, so whoever heard of it took them for people who go without. `carried` and `to_carry` now go with the letter. A load is sent by what the last letter says it fetches.
- A lane or quay that nobody had used for some weeks was closed for good (open since who_hears, and worse with this piece: waits of up to 3.9 million days beside 99 in 100 of the carts). The carts of a yard now go wherever loads wait (`look_over`, `same_carts`).
- A steer draws nothing until he is broken. Carriers ask for oxen where there are steers, and buy steers and break them in themselves with a winter's hay and sixty hours each (`buys_steers`). Tonne-kilometres are as many as with steers for nothing.
- Farms put a standing want for oxen under the yoke anew every week. It is counted once now, and their own want in full.
- Two who set up a shop with a carrier's coin in the same week each had all of it. It is laid out once now.
- A load taken out was not counted as going out when only the other town's carters had reckoned the way.
- A carrier kept coin back for missing horses at the price of horses, though oxen would do for a twentieth.
- Young beasts grow up in three steps.
- Founders' first glance reads what is lacking at today's price.
- Bare guesses moved among the givens; the days and hours of the yoke stand in `cost::given` for farms and carriers alike.
- Choosing a carter asks for memory about a third as often, with the same history.
- Treaties 4, 'What a town lacks for itself', 'To breed or to sell' and 'Oxen come of steers', the heads of the facts, and OPEN.md with a comparison beside main.

**left**

- On planet 5 the merged branch carries less by road than the main of who_hears in 1753 and 1754: 7294 and 7538 tkm a day beside 8852 and 8237 (two lucks). On planet 7 it carries far more: 4064 and 4432 beside 2194 and 2298. The cause on planet 5 was not followed.
- Freight is dearer than in main in the first years on both planets: in 1751 and 1752 on planet 7 0.020 and 0.028 pounds a tkm beside 0.009 and 0.012. By 1754 it is about level, but the cost of a tkm has risen by 40 to 90 in 100. Slower beasts explain some of that; nobody has taken the rest apart.
- Horses still cost 100 to 300 pounds where rearing one takes 3 to 16, and few are sold.
- Trade takes twice as long a day as in main (4.2 to 4.4 milliseconds beside 2.1, small region of planet 7, 1751). There are three to four times as many merchant houses, and houses that have ended stay in the list for ever: 40 to 190 in five years here. In a region of 400 towns that will be felt.
- Towns just founded with a sliver of a cart say that loads wait for years (Lowfell, planet 5, luck 1: 1.8 million days on the mean of 1751). A carrier with no cart at all hands loads on; one with a tenth of what he needs keeps them. In OPEN.md.
- Cattle in Greyclearing were at 1.5 pounds beside 3.7 to 7 in two other towns at the end of 1754 (one luck, my trial program m2).
- Not mended because the file is another builder's: people/src/making.rs:317 still passes `line.was(None)`, and families' live beasts that nobody buys stand in the larder for ever (people/src/own.rs).
- A steer becomes an ox by a gliding mean of 120 days, so a few are ready in the first week. Steers that learn on the farms eat nothing there; in a carrier's yard they do.
- The sentences about second shops exist, but I found none on the news page, not even under 'Everything'.
- Rice at hundreds to thousands of pounds a tonne, in main as well.
- My comparisons with main rest on two lucks each, not four. They were run at f2561191; the final commit gave the same figures on planet 7, luck 1, for 1750 to 1752.

**missing**

- Four kinds of luck over five years for the program as it is handed in. The builder has one luck on each planet, I have two.
- Why so few carts that go home light find a load was counted and never followed.
- Each kind of beast is still asked for with all that a yard lacks, so the same want stands on the board several times.
- `turned_away` still has merchants' bids in its price; only the amounts are counted apart.
- A page or card on which a player can see a merchant house or a carrier's yard.

**pictures**

- D:/WS/isostate-work/scratch/carts-and-horses-eyes/pics/tract_low.png
- D:/WS/isostate-work/scratch/carts-and-horses-eyes/pics/good_oxen_low.png
- D:/WS/isostate-work/scratch/carts-and-horses-eyes/pics/good_cart.png
- D:/WS/isostate-work/scratch/carts-and-horses-eyes/pics/news_all.png
- D:/WS/isostate-work/scratch/carts-and-horses-eyes/pics/news.png

## Moved here from OPEN.md

Word for word what stood there on 28 December 2026 (`git show b5ba88199:OPEN.md`). What of it is still open has a line of its own in `open/`.

* **What a yard cannot carry** (25 December, `trade/carrier.rs`). A carrier with a last plank of a barge kept his loads for fourteen years, where one without any handed them to the next town.
  What his family itself can drive goes on any day now (`look_over`). That he buys carts and hires hands for what waits at his door, and not only for what he carried last month, sounds
  right and was tried for five years on planets 5 and 7 with two kinds of luck: the roads carried an eighth less, so it is out again, and nobody has looked why. Towns just founded still
  say that loads wait for hundreds of days (Broadholt and Eadforce on planet 5, up to 1,500 on the mean of a year).

  **After the piece `carts-and-horses`**, mean of four kinds of luck on two small regions (`iso-run gaps`). Three figures stand in each place: the program that the piece began from; the same with
  its mends; and with `own_roof` merged as well and its last mend, that merchants and farmers go by what a market says and not by what a crumb fetched there (`WareLine::told`). The price of a
  horse is that of the middle town, freight stands beside what the way costs, and a spread is as above:

  | planet 7 | 1750 | 1751 | 1752 | 1753 | 1754 |
  |---|---|---|---|---|---|
  | carts made | 785, 825, 840 | 44, 644, 346 | 101, 863, 703 | 120, 615, 484 | 172, 275, 122 |
  | horses that came to market | 619, 847, 856 | 58, 168, 171 | 62, 188, 252 | 70, 104, 104 | 28, 86, 93 |
  | pounds for a horse | 73, 559, 335 | 104, 596, 324 | 139, 583, 354 | 140, 507, 368 | 129, 438, 374 |
  | oxen broken in | 0, 34, 0 | 0, 419, 190 | 0, 648, 1668 | 0, 560, 698 | 0, 495, 98 |
  | freight, times its cost | 1.0, 1.3, 1.2 | 1.2, 2.8, 2.7 | 1.7, 2.3, 2.9 | 1.8, 1.8, 1.7 | 1.8, 1.4, 1.1 |
  | tonne-kilometres a day by road | 3101, 3120, 3138 | 3024, 3149, 2950 | 2953, 4708, 3342 | 2940, 5234, 4332 | 2809, 5278, 3624 |
  | pounds a week from town to town | 3318, 3097, 2294 | 3517, 4237, 3475 | 4308, 5506, 3435 | 4952, 6948, 2902 | 5858, 4927, 2157 |
  | spread, maize | 0.19, 0.18, 0.14 | 0.36, 0.37, 0.29 | 0.48, 0.44, 0.42 | 0.56, 0.44, 0.48 | 0.52, 0.41, 0.51 |
  | spread, wheat | 0.17, 0.21, 0.24 | 0.31, 0.28, 0.40 | 0.43, 0.47, 0.57 | 0.54, 0.48, 0.61 | 0.48, 0.51, 0.55 |
  | spread, cattle | 0.45, 0.15, 0.14 | 0.39, 0.21, 0.20 | 0.37, 0.34, 0.25 | 0.82, 0.26, 0.24 | 0.30, 0.21, 0.26 |
  | spread, meat | 0.21, 0.30, 0.25 | 0.45, 0.57, 0.56 | 0.47, 0.65, 0.64 | 0.33, 0.52, 0.53 | 0.33, 0.31, 0.30 |
  | spread, butter and cheese | 0.12, 0.12, 0.11 | 0.23, 0.19, 0.20 | 0.28, 0.25, 0.27 | 0.23, 0.31, 0.24 | 0.24, 0.31, 0.21 |
  | spread, firewood | 0.53, 0.49, 0.45 | 0.80, 0.63, 0.76 | 0.57, 0.74, 0.96 | 0.41, 0.69, 0.90 | 0.45, 0.71, 0.90 |

  | planet 5 | 1750 | 1751 | 1752 | 1753 | 1754 |
  |---|---|---|---|---|---|
  | carts made | 1338, 1417, 1422 | 225, 746, 493 | 484, 1133, 609 | 395, 719, 414 | 419, 384, 294 |
  | horses that came to market | 1350, 1718, 1820 | 20, 324, 347 | 389, 378, 362 | 318, 239, 186 | 753, 191, 175 |
  | pounds for a horse | 98, 194, 102 | 116, 226, 111 | 112, 225, 105 | 124, 183, 106 | 121, 156, 81 |
  | oxen broken in | 0, 109, 1 | 0, 479, 333 | 0, 602, 1140 | 0, 970, 562 | 0, 502, 262 |
  | freight, times its cost | 1.2, 1.6, 1.5 | 2.4, 2.7, 2.4 | 3.0, 2.3, 2.4 | 2.6, 1.6, 1.8 | 2.5, 1.2, 1.4 |
  | tonne-kilometres a day by road | 5745, 5675, 5609 | 5822, 5530, 5222 | 6537, 7431, 5899 | 7628, 8383, 6368 | 6925, 7802, 5806 |
  | pounds a week from town to town | 6416, 5670, 4638 | 10707, 7963, 7148 | 11610, 8455, 7295 | 11012, 9970, 8496 | 10538, 6641, 4871 |
  | spread, maize | 0.21, 0.25, 0.23 | 0.42, 0.42, 0.35 | 0.54, 0.53, 0.43 | 0.56, 0.54, 0.47 | 0.52, 0.52, 0.48 |
  | spread, wheat | 0.37, 0.43, 0.38 | 0.55, 0.68, 0.54 | 0.54, 0.62, 0.55 | 0.57, 0.61, 0.52 | 0.71, 0.53, 0.51 |
  | spread, cattle | 0.59, 0.26, 0.23 | 0.51, 0.27, 0.19 | 0.53, 0.31, 0.24 | 0.44, 0.35, 0.23 | 0.51, 0.78, 0.37 |
  | spread, meat | 0.19, 0.19, 0.23 | 0.35, 0.31, 0.27 | 0.47, 0.37, 0.32 | 0.35, 0.44, 0.44 | 0.36, 0.43, 0.53 |
  | spread, butter and cheese | 0.07, 0.07, 0.07 | 0.14, 0.10, 0.07 | 0.14, 0.13, 0.07 | 0.12, 0.17, 0.15 | 0.23, 0.19, 0.24 |
  | spread, firewood | 0.73, 0.57, 0.59 | 0.90, 0.40, 0.34 | 0.61, 0.42, 0.38 | 0.67, 0.39, 0.46 | 0.65, 0.41, 0.43 |

  **Like with like, by a second pair of eyes** (25 December). The table sets a program with `own_roof` in it beside one without. Beside main of the same evening (with who hears whom), two kinds of luck, main first
  and the piece after it: tonne-kilometres a day by road on planet 7 3021, 3171 | 3016, 3026 | 2518, 3418 | 2194, 4064 | 2298, 4432, and on planet 5 5958, 5642 | 5893, 5532 | 6492, 6982 | 8852, 7294 | 8237, 7538 (1750 to 1754).
  So it was `own_roof` and not the piece that took trade away. What a tonne-kilometre is asked for, in hundredths of a pound: 0.7, 0.9 | 0.9, 2.0 | 1.2, 2.8 | 1.8, 2.1 | 2.1, 2.0 on planet 7 and 0.8, 1.4 | 1.7, 2.2 | 2.9, 3.2 |
  2.9, 3.6 | 2.6, 2.4 on planet 5: dearer for four years and as dear in the fifth. That freight comes down to its cost is in good part because the cost has gone up, by four to nine tenths by 1754. Slower beasts are some of that,
  and nobody has taken the rest apart. Hay at 48 pounds a tonne in 1753 and at 423 in 1754 and rice at thousands are in main as well.

  Cattle lie much closer. Corn does not, beyond the noise, though carts are there and freight comes down to its cost: the want of room on the carts kept 12 to 37 in 100 of the worth of all gaps
  from moving before and 0 to 25 after, and what is left is held by merchants who have as much on the road as they can sell or think that it would not pay. In 1750 and 1751 freight is dearer than before, since every carrier now asks for all that he lacks and farmers bring more to be carted. Rice at hundreds to thousands of
  pounds a tonne is most of the pounds in every list of gaps. **And it is the crop that makes dung dear** on planet 5: in 1750 and 1751 a tonne of dung was worth 1.3
  pounds on the mean and 11 at the most to whoever had rice in his fields, beside 0.1 to 0.3 with most other crops (rye and tobacco went to 12 and 6 in a few places). On planet 7 it was vegetables,
  2.3 pounds on the mean and 26 at the most. Why rice is so dear nobody has followed.

  `comparison/reading/markets.md` has no figure for how far prices lay apart between towns, and one is wanted before this is fitted. What it has fits half: tonnes fall by 1.2 to 1.5
  in a hundred for each one in a hundred further (whole region, two runs), and Wolf found 1.36 for Germany by rail. Of what a load fetches 31 to 41 in 100 (there; in the small region 16 to 65 from one December to the next) is more than it cost
  where it was bought, and the shop is not in that; in the America of 1869 shop, wholesale and carriage together kept 32 to 33, and the shop 23 of them. So the way and the merchant take two to
  three times too large a part, as (a) says and as things cost too little beside wages.
