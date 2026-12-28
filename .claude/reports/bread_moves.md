# bread moves

## What the builder said

**branch**

piece/bread-moves

**worktree**

D:/WS/isostate-work/copies/bread-moves

**commits**

21

**blocks everybody**

- Nothing blocks. ready/bread-moves-1 (87004a9d2: the tool iso-run dearth) and ready/bread-moves-2 (33967ab07: the parish passed by whoever had corn in a rick, and families starved beside the flour of their own bench) are in main already.

**done**

- RESULT in short. Hunger beside corn falls on every main I tried. Total hunger falls clearly on the main of the morning (624,000 to 325,000 months on five grounds in four years) and only by a tenth on the main of noon (1,339,000 to 1,191,000 on eight grounds in three years), because more people then lack coin. The noon figures are the ones to judge a merge by.
- TOOL: `iso-run dearth` says month by month who is hungry in which town, what the cheapest food costs there, and what it would cost if somebody brought it from the best town in reach. So hunger beside cheaper bread is told apart from want of coin. It also gives food sent, food that goes to and fro, merchants that gave up, and with --day TOWN one town day by day with what each house says and has.
- (1) THE DEARTH FOLLOWED: Cuthfork, planet 5 luck 2, on c0460b4a, still the worst town there. Corn stood 28 in 100 above what bringing it would cost, on the mean of 19 months (72 in the worst), with 3,300 hungry on the mean and some 11 tonnes of food a day coming in. The merchants of the town knew the price the same day, those of the next towns after four to five days. Some 15 houses had a shelf for groundnuts there, nearly all of them empty. The largest thought a load worth 8 to 10 pounds that cost it 5.4 to 6.3, had some 28,000 pounds of coin, and meant to sell a twentieth of a tonne or so more each week.
- (1) WHO ELSE COULD GO: farmers sell in one market all year. For the hungry a sack on the back costs some ten hours' wage less there and is two days on the road, so it pays nobody who has work, and whoever has none has no coin for it. I reckoned this and built nothing in people/journeys.rs or moving.rs.
- (2) THE RULE THAT HELD HIM BACK (looking.rs, common.rs). He took all that was on the road for more than usual, so in a town that lives by carts others always had enough on the road. Now only what comes beyond a usual month counts. He acts on his whole share each week and not on a quarter of it, puts the coin for it at the desk that buys, and orders no more while he has not half of what he meant to have.
- (2) HE LOOKS AT THE WHOLE STALL (new trade/beside.rs): when one kind of corn grows cheaper people leave the others for it, by `swaps` in the facts, which people's own buying already used. What else is on its way to stand beside it counts too. No given number was changed.
- (2) TWO SLIPS IN sack.rs. A merchant put out about half of what he meant to sell in a week wherever more was on the road. And two desks of one house both wanted to be the barn until the harvest, and sent the same maize to and fro (300 tonnes at a time between Orockthorpe and Lowley). What has to last until the harvest now stays where it was reaped (Shelf::season).
- (3) THE CROWD: each goes by the carts he has heard of (Common::loads, Common::coming): those from his own town at once, others when the news comes. He shares the gap with those he has heard of. The smoke test on the heap of rye checks it: elsewhere they had heard of what was on its way in 37 of 100 cases.
- (4) FEAR: in Cuthfork about half of the lasting food sold in autumn and winter was only to lie somewhere, and 7 to 19 in 100 in the dearest months (May to July). Homes held 52 to 100 days of food. So people lay in while it is cheaper and stop when it is dearest. I changed nothing here. These shares hold merchants' own purchases as well.
- THE PARISH (state/relief.rs, fields, people/using.rs): a thousand cooks out of work in Cuthfork had up to 7.7 million kilocalories in ricks, of which a sixty-fifth is threshed in a day. For that the parish gave them a pound or nothing a week in November 1750, and some 670 of them died of hunger. Now only what is threshed this week counts, and whoever starves eats the flour of his bench. Eight grounds, 1750 and 1751: 358,000 -> 263,000 months of hunger, more alive on all eight.
- (5) RIOTS, A COUNCIL THAT BUYS CORN, A FIXED PRICE FOR BREAD: the law knows none of them and nobody does anything like it (searched in facts, state and design pages; page 12 names riots, no code has them). The parish makes up the loaf, and that is all.
- PAGE OF A GOOD: 'Merchants are bringing more of it, N a month so far' told what they meant to sell (241 t in Badgerholt). It now tells what came (137 t), and the towns add up to the total on the page. Seen in the picture before and after.
- Four treaties without numbers, design pages 10 and 22, OPEN.md under 'A country that feeds itself' (a), and (k) corrected.

**not done**

- Farmers who take a cartload to the dearer market: not built. It belongs to fields and is a piece of its own.
- How many merchants have a shelf in a town is still known everywhere the same day, but the share of a gap no longer goes by it.
- Two mends of the brake on a merchant's purse (House::pinch) were built, tried and taken back. On planet 3, four lucks, one of them left 639,000 months of hunger where the old brake left 435,000.
- Not each change was measured alone with enough runs. What single variants came to on eight grounds lies within chance (some 30,000 to 40,000 months either way). The set as a whole was measured.
- Relief that ends with the landlord was found and not touched, since it is not in my crates.
- The four- and seven-year runs were made before the merge of heard hope. On the newer main I lived three years on eight grounds. The very last merges (first evening, drawn rest) have only the smoke tests behind them.

**measured**

- Asked for, four years, main of the morning (c0460b4a) -> the piece before heard hope was merged, thousand months of hunger (beside cheaper bread + for want of coin), then alive at the end of 1753. Planet 3 luck 6: 182+40 -> 78+50, 376,700 -> 382,700. Planet 5 luck 1: 40+20 -> 20+25, 311,100 -> 312,600. Planet 5 luck 2: 66+35 -> 20+40, 309,900 -> 312,000. Planet 7 luck 2: 9+42 -> 3+11, 199,000 -> 199,800. Cool country luck 2: 74+117 -> 19+59, 400,600 -> 405,200.
- NEWEST MAIN of noon (614582d2a, with heard hope and my mends of relief in it) -> my trade rules on it, eight grounds (planet 3 lucks 1, 2, 3, 6; planet 5 and cool country lucks 1 and 2), three years: beside cheaper bread 967,000 -> 692,000, want of coin 373,000 -> 499,000, together 1,339,000 -> 1,191,000. Alive 2,912,100 -> 2,913,700: more on three grounds, fewer on two (planet 3 luck 6 -3,100; cool country luck 2 -2,700), within 600 on the other three.
- Only the merchants' rules differ, older main, planet 3, lucks 1, 2, 3 and 6, to the end of 1752: hunger beside cheaper bread 699,000 -> 294,000, all hunger 824,000 -> 435,000, 1,500 to 3,200 more alive with each luck. Bread above what bringing it would cost, mean of all people: 19 -> 9 in 100.
- The dear towns, price over landed cost on the mean of the months, two years, older main: Cuthfork 1.23 -> 1.12 (worst month 1.81 -> 1.39), Eelbridge 1.50 -> 1.24 (2.15 -> 1.55), Leofmouth 1.23 -> 1.18. Badgerholt on the newest main 1.45 -> 1.25 (2.26 -> 1.55).
- Your table to the end of 1756 (before heard hope): cool country luck 6 388.4 394.1 400.7 406.3 406.2 373.1 364.5 (main 345.0 at the end); planet 7 luck 2 189.6 192.7 196.2 199.9 203.4 206.2 209.1 (208.4); planet 5 luck 2 296.6 301.1 305.8 311.2 316.0 320.8 325.8 (323.3); planet 3 luck 6 366.4 370.6 376.4 383.4 389.7 394.2 398.7 (389.5), with 20,100 hungry at the end of 1755 instead of 43,000. One run each.
- Food sent from town to town grows by a third to two thirds in most runs. Of it 3 to 11 in 100 goes both ways within a month on planet 5 and 6 to 18 in the cool country; before, one run on each had 10 and 20.
- Merchants that gave up in four years: 70 to 111 before, 141 to 204 now, most of them newcomers who found no partners.
- 1900 to 1901, three runs, before -> after: 470,700 -> 473,200, 476,300 -> 477,600 and 674,300 -> 676,000 alive. 1990, one year: 850,700 -> 851,600 alive, 280 -> 630 hungry.
- Speed, planet 7, one thread, 1751: merchants 1.73 -> 1.95 s; the whole two years 53.5 -> 54.1 s.
- Smoke tests: all 45 passed at 13:13 with the program of the last commit. A treaty text was merged after that and the program built again was the same to the byte.

**still wrong**

- not known: more people lack coin with the piece, by a third on the newest main. On the two grounds that lost people (one luck each, `iso-run hungry` with both programs) landholders earned 4 in 100 more, servants 3 to 7 in 100 less, and 11 and 3 in 100 of the weavers were thin where it had been 2 and 1. My reading is that corn is no longer cheap where it grows and makers in dear towns get rivals. I did not prove it.
- not known: on planet 3 luck 6 on the newest main my rules do worse than main (143,000 -> 238,000 months, 3,100 fewer alive), and on the older main they did much better there. One run each. Hunger is lumpy: one group of 4,600 spinners a hair under the bar counts for more than all others in a town.
- broken: a rich house can sit on its coin for a quarter of a year because of wishes that are gone. M25 of Badgerholt had six thousand pounds and bought no corn at half the price, since its brake goes by a mean of all that it once meant to lay out (tea, camels, dung). Seen with `iso-run follow --thinks house,desk`. Two mends made things worse and were taken back.
- broken: about a quarter of what parish and kin gave one group in 18 weeks of the winter of 1750 to 1751 went to its landlords (24 of 105 pounds). Relief is reckoned in bread, and rent is taken first. Added up from the weekly lines of one group.
- small: bread is still 7 to 10 in 100 dearer on the mean than bringing it would make it, and some 25 in the worst town of planet 3.
- small: small houses mean to sell many times what they have coin for. That belief no longer grows, but it does not shrink. Seen in `dearth --day`.
- not there yet: no merchant sees that a town will run out before its harvest. He sends when the price has risen, and the corn comes weeks later (Oldholt, cool country, September 1751: 11,000 of 19,000 hungry, with an earlier state of the piece).
- not known: the real wage of 1901 reads lower in all three runs (0.45 to 0.65 where it was 0.62 to 0.89). Each run measures it beside its own first year. On planet 7 bread cost 0.38 pounds on the mean where it was 0.29, on planet 5 the same as before.

**other crates**

- board/pages.rs: HoldLine::threshed (in main already)
- fields/held.rs and show.rs: they fill it; state/relief.rs: reads it (in main already)
- people/using.rs: whoever starves eats what lies there for his bench (in main already). Not among the files that own_masters has.
- world/lib.rs: one door, heard_of_loads
- app/alone: dearth.rs (new), one word in gaps.rs, smoke.rs (the test on the heap of rye asks who has heard of the carts)

**pictures**

- D:/WS/isostate-work/scratch/bread-moves/pics/hungry-planet3.png
- D:/WS/isostate-work/scratch/bread-moves/pics/4-groundnuts-why.png
- D:/WS/isostate-work/scratch/bread-moves/pics/3-map.png
- D:/WS/isostate-work/scratch/bread-moves/pics/2-badgerholt.png
- D:/WS/isostate-work/scratch/bread-moves/pics/1-groundnuts.png

**for the manager**

- CHANGES WHAT IS KEPT: Common::loads, Shelf::season and Letter::season in trade (HoldLine::threshed came with ready/bread-moves-2). world::FORM is untouched. Four treaties marked 'new' need numbers after 239.
- Merge or not: I would merge. Bread moves better on every main I tried. But read the figures on the newest main and not only the good ones of the morning: there total hunger falls by a tenth and not by half, two of eight grounds lose people, and want of coin grows. The picture hungry-planet3.png shows the older main.
- A second pair of eyes should first look at planet 3 luck 6 and the cool country luck 2 on the newest main, with more kinds of luck. OPEN.md on main says since this noon that heard hope costs the cool country too, so the two pieces should be told apart there.
- What I would do next: find out why weavers, spinners and servants of a dear town stay without work for a year once carts come. That is most of the hunger that is left. Then relief that does not end with the landlord. Then farmers who take a load to the dearer market.
- Hunger in one run says little: two versions that hardly differ lay 30,000 to 40,000 months apart over eight grounds. The line 'Bread cost ... in 100 more than bringing it would' of `iso-run dearth` is much steadier and is the better yardstick for trade.
- Three commits named 'Trial' and two mends that a later commit takes back are in the history. Merge the branch as a whole. I rewrote the messages of my own unmerged commits once, to add the attribution line; the files are the same.
- Scratch: programs, planets and sheets are deleted. Printouts (out/), pictures and small scripts are kept, 11 MB: dearth.sh and many.sh run grounds side by side, sum.py sets tags beside each other, ratio.py follows one town, worst.py lists the worst months. dearth.sh wants a program and a shelf again.
- Main was merged in shortly after 13:07 and had nothing newer at 13:13. Nothing was pushed.

## What the second pair of eyes said

**verdict**

merge, with what is named left open

**head**

9fa139344533db1faca09f56e3fd67cb524d661d

**smoke**

passed 4.6 s a heap of corn in one town goes to the others, and every merchant says why not: 74 t of rye went from Figstead to other towns in a month; of what was on its way they had heard elsewhere in 40 of 100 cases; 664 gaps, each with its answers | passed 13.9 s a picture of the land and one of a page are made | All of the 47 passed, in 132 s. (Main is merged in up to 19f1ee4df; nothing newer at that moment.)

**refuted**

- 'Total hunger falls only by a tenth because more people then lack coin', and 'want of coin grows by a third': that is the yardstick and not the people. iso-run dearth sorted the hungry by the price alone. So somebody without a penny counted as 'nobody brings it' while bread was dear, and as 'no coin' once the carts had come. Counted group by group, those with less than a week's bread in the purse, even at what bringing it would make it cost, are 977,000 months on the newest main and 884,000 with the piece (19 grounds, 1750 to 1752). That is half of all hunger both times.
- 'The two are told apart here' (tool and report): not so for the same reason. Of the months counted as 'nobody brings it', 46 to 61 in 100 were in towns where the hungry had on the mean less than a week's bread in the purse, even at the lower price.
- The gain of a tenth in all hunger rested on eight grounds. The same comparison on 17 grounds gives a fifth: 2,138,000 -> 1,750,000 months for the piece as handed in, 1,714,000 with my mends. On the main that came in since (masters in their shops, 0.14.0) it is only 6 in 100: 1,906,000 -> 1,791,000 on 19 grounds, less on 13 of them. Two grounds with a dearth of their own (planet 3 luck 3, cool country luck 2) take back more than half of what the others win.
- 'He takes off what is on the road beyond a usual month': not quite as written. He held what he had heard of against the usual for all the days until his own cart would arrive, though news of the last days could not have come yet. So he saw a surplus only when it was large. Mended.
- 'How many merchants have a shelf in a town is still known everywhere the same day' (not_done, and OPEN.md (k)): no longer true. Every use left is in his own town or at a desk of his own. OPEN.md corrected.
- 'The smoke test on the heap of rye checks it': it asked a second copy of the rule and not the one merchants go by. Both ask one function now.
- 'Small: that belief no longer grows': in the builder's own printout, 45 houses in Badgerholt in December 1751 together believed that they sold 4.4 days' food a week where the town bought 1.9. I took this for the reason why bread stays dear, and that did not hold (see held).

**held**

- The figures on the main of noon came out again to the last digit with programs that I built myself: 966,500 + 372,600 -> 692,400 + 498,800 months, alive 2,912,100 -> 2,913,700, the same on each of the eight grounds. The builder's four-year table also adds up from his printouts; I did not live those older mains again.
- Bread moves better. On the newest main it stood 20 in 100 above what bringing it would cost, on the mean of all people, and stands at 11 with the piece. It is lower on every one of the 19 grounds (planet 3 lucks 1 to 8, planet 5 lucks 1 to 4, planet 7 luck 2, cool country lucks 1 to 6). On the main of noon 12 -> 7, 17 grounds. This is the one gain that is sure.
- People alive at the end of 1752, newest main: 6,857,300 -> 6,866,400 on 19 grounds, more on 12. Small, and nowhere a loss of more than 2,700.
- Merchants do lose by sending too much. I doubted it, since nothing showed it: at the end of a year 2 to 19 in 100 of the food on their shelves is worth less than they paid (four grounds). In the dearest town hardly ever (2 of 465 shelves in Badgerholt). The tool now says it each year.
- Is it the inflated belief of what a house sells that keeps bread dear? I told apart what he means to sell and what he sells, asked the price by the second, and lived eight grounds. Bread was 9.5 in 100 too dear for 8.5 without it, hunger 1,131,000 for 1,106,000 months. No better, so taken back. The patch is D:/WS/isostate-work/scratch/bread-moves-eyes/m3.patch.
- No good, town or date in a rule, no coin or goods from nowhere, no words missing, no number changed. The half below which a shelf asks for no more stood bare in a rule; it is declared now.
- Riots, a council that buys corn, a price set for bread: searched again in facts, code and design pages. Only page 12 names riots, and no town has a granary.
- The page of a good: in the picture 126 + 137 + 30 t come to the 293 t sent in a month that stand on the same page.
- Speed: two years of planet 7 on one thread took 76.1 s with main and 76.1 s with the mended piece, side by side.
- No work of others was undone in the merges: relief.rs and using.rs hold the mends of the parish and what the masters brought, and the treaties of main keep their numbers 240 to 248.
- The largest merchant of Cuthfork, his coin, his cost and his price stand in the builder's daily printout as told, and so does Cuthfork's price over landed cost.

**mended**

- 3d72bb80e: loads on the road were put in order in the morning and added at the end during the day. Whoever asked in the evening (page of a good, iso-run gaps and dearth) searched a list out of order and in 1 of 100 cases missed carts. They go in at their place now, and the check of the whole state looks at the order. No history changes (every yearly figure of two years is the same; the mark differs because the list's order is part of it).
- f9976f5a5: of days for which no news can have come yet a merchant expects the usual and not nothing. In the first week he shares with those he has heard of. What more is eaten when one kind of corn grows cheaper weighs the general part by its share in all bread, as people's own buying does. The half in House::hears is declared (HALF_THERE). Treaty and OPEN.md (k) corrected. On eight grounds: hunger 1,191,000 -> 1,106,000, bread too dear by 7.7 -> 8.5 in 100, both within chance; kept because it is right in itself.
- fb50aa61b: how far somebody has heard from a town stood in two places, once for merchants and once for the smoke test. Now one.
- 878acff31: iso-run dearth counts the hungry by their purses too, group by group, with a line at the end of each year.
- 9fa139344: iso-run dearth says how much of the food on merchants' shelves is worth less than it cost. OPEN.md has the figures beside both mains of 25 December instead of the eight grounds, and what the trial came to.
- Merged main three times (masters in their shops, 0.14.0); one conflict in TREATIES.md, both sides kept.

**left**

- A town that runs out altogether: Mirestaithe (planet 3, luck 3, newest main, December 1751) had 30,000 of 48,000 hungry with half a pound a head in the purse. Homes held five days of food, barns less than one, and merchants four weeks, most of what they put out at two to five pounds a Mkcal where 1.55 would have brought it. The same town had 9,300 hungry then without the piece. Nobody sees in September that it will run out. This is the largest hunger that trade could still mend.
- Half as many merchants again give up: 1,404 -> 2,110 in three years on 19 grounds. On planet 3 nearly all give up for living on too little, and some for want of partners. Nobody has looked at what their coin and their customers come to.
- The brake on a merchant's purse (House::pinch) goes by wishes that are gone, as the report says. Not touched.
- What a house means to sell and what it sells stand in one figure (Shelf::sells). The belief is wrong by about two in the dearest town, though mending it alone made nothing better.
- 1990, planet 7, one run each: 849,000 alive on main and 845,800 with the piece, hungry 429 and 221. An older pair gave 849,700 and 848,000, where the report has a small gain. Within chance as far as one can say; more lucks were not run. 1900 lives (472,600 alive), without main beside it.
- Not tried again: the four- and seven-year runs, the two mends of the parish (in main already), the months of fear in Cuthfork, the share of relief that goes to landlords, food sent to and fro.
- Changes what is kept: Common::loads, Shelf::season, Letter::season, and one given number more in trade. world::FORM is untouched. Four treaties marked 'new' need numbers after 248.

**missing**

- Farmers who take a cartload to the dearer market: named in the task, reckoned to be worth it, built by nobody.
- A baker who sends for corn himself: the task asks for him and the report does not speak of him.
- The hungry who walk to cheap bread: reckoned and found not to pay. Nothing was built or tried in people/journeys.rs or moving.rs, so that answer rests on a sum.
- Fear (4): only looked at, no trial of what laying in does to the poorest.
- Why people of a dear town stay without work or coin for a year: half of all hunger, and nobody's piece yet.

**pictures**

- D:/WS/isostate-work/scratch/bread-moves/pics/hungry-planet3.png (looked at: readable; it shows the main of the morning and only the six hungriest towns of each month, as its foot says. Do not read it as the gain on today's main)
- D:/WS/isostate-work/scratch/bread-moves/pics/4-groundnuts-why.png (looked at: the page tells what came, and the towns add up)
- D:/WS/isostate-work/scratch/bread-moves/pics/3-map.png (looked at: price map, Laurelwood cheapest, Badgerholt dearest; in order)
- D:/WS/isostate-work/scratch/bread-moves/pics/2-badgerholt.png (looked at: in order)
- D:/WS/isostate-work/scratch/bread-moves/pics/1-groundnuts.png (looked at: in order)
- My printouts and scripts, no pictures: D:/WS/isostate-work/scratch/bread-moves-eyes/out (main and piece = main of noon and the piece as handed in; m2 = with my mends; newmain and merged = the same on 0.14.0), with sum.py and purse.py

## Moved here from OPEN.md

Word for word what stood there on 28 December 2026 (`git show b5ba88199:OPEN.md`). What of it is still open has a line of its own in `open/`.

  **Hunger beside corn** (`bread_moves`, 25 December). `iso-run dearth` tells two things apart that look alike: who is hungry where bread would cost at least 15 in 100 less if somebody brought it, and who is hungry at a price that no cart would lower, for want of coin.
  *The carts.* A gap stayed open because each merchant took everything on the road for more than usual: a town that lives by carts has so many on the road at any time that nobody ever thought of one more, and all knew of every cart everywhere on the day it left. Now each goes by the loads
  he has heard of, beyond those of a usual month (`Common::coming`), and reckons with people who leave the dear corn for his (`trade/beside.rs`). He acts on it every week and not on a quarter of it, puts out what is to go until the next cart comes and not half of that, and sends no corn
  to another town to lie there until the harvest (two desks of one house sent the same maize to and fro; of all food that was carried 10 in 100 went both ways within a month on planet 5 and 20 in the cool country, and 3 to 11 and 6 to 18 do now). Planet 3, 1750 to 1752, the same program with merchants as they were and as they are:

  | luck | months of hunger beside cheaper bread, thousands | all months of hunger | alive at the end of 1752 | bread above what bringing it would cost, on the mean of all people |
  |---|---|---|---|---|
  | 1 | 165 -> 54 | 191 -> 98 | 382,300 -> 385,000 | 21 -> 9 in 100 |
  | 2 | 128 -> 59 | 149 -> 86 | 375,600 -> 377,100 | 14 -> 9 |
  | 3 | 284 -> 112 | 339 -> 155 | 378,700 -> 381,900 | 25 -> 10 |
  | 6 | 122 -> 69 | 145 -> 96 | 374,300 -> 375,900 | 17 -> 8 |

  On planets 5 and 7 and in the cool country the gaps close as well (from 11 to 7 or 8 in 100, eight runs of two years), but there most hunger is want of coin, and how much of it there is depends on whether one trade of a town has work: a single group of four thousand spinners
  is more than all the others. Of the hungry there no figure for a single run says anything.
  *The parish* passed by whoever had a week's corn in his rick, though a sixty-fifth of a rick is threshed in a day, and families starved beside the flour of their own bench. With both mended there were 263,000 months of hunger on those eight grounds in 1750 and 1751 where there had been 358,000.
  All of it beside the main of that morning, 1750 to 1753, thousand months of hunger and people alive at the end: planet 3 (luck 6) 222 -> 128 and 376,700 -> 382,700; planet 5 (lucks 1 and 2) 59 -> 45 and 311,100 -> 312,600, 101 -> 60 and 309,900 -> 312,000; planet 7 (luck 2) 51 -> 14 and
  199,000 -> 199,800; the cool country (luck 2) 191 -> 78 and 400,600 -> 405,200. Lived on to the end of 1756: 345,000 -> 364,500 in the cool country (luck 6), 389,500 -> 398,700 on planet 3 (luck 6), 323,300 -> 325,800 on planet 5 and 208,400 -> 209,100 on planet 7 (luck 2 each). More newcomers in trade give up (70 to 110 in four years before, 140 to 200 now). From 1900 on, two years, three runs: 1,200 to 2,500 more alive, and bread up to a third dearer on the mean of all, since the towns that
  have it cheap no longer keep it. The real wage reads lower there (0.45 to 0.65 where it was 0.62 to 0.89); see below for what that figure is worth.

  **Beside the mains of 25 December** (both with heard hope and the mends of the parish; the second with masters in their shops), lived by the second reader, 1750 to 1752. Thousand months of hunger by the price, as above; how much dearer bread is than bringing it would make it; and who is alive at the end of 1752:

  | main -> with the piece | beside cheaper bread | where it would not be cheaper | bread too dear by | alive | merchants that gave up |
  |---|---|---|---|---|---|
  | main of one o'clock, 17 grounds | 1,322 -> 870 | 816 -> 844 | 12 -> 7 in 100 | 6,071,700 -> 6,079,600 | 907 -> 1,515 |
  | with masters, 19 grounds | 1,275 -> 920 | 632 -> 871 | 20 -> 11 | 6,857,300 -> 6,866,400 | 1,404 -> 2,110 |
  | of these planet 3, lucks 1 to 8 | 875 -> 623 | 217 -> 305 | 27 -> 15 | 3,040,400 -> 3,047,400 | 590 -> 844 |
  | planet 5, lucks 1 to 4 | 102 -> 80 | 65 -> 79 | 18 -> 12 | 1,228,500 -> 1,227,800 | 272 -> 432 |
  | planet 7, luck 2 | 6 -> 7 | 18 -> 16 | 11 -> 6 | 196,100 -> 196,200 | 56 -> 73 |
  | cool country, lucks 1 to 6 | 291 -> 211 | 332 -> 471 | 13 -> 8 | 2,392,300 -> 2,394,900 | 486 -> 761 |

  What is sure is the price: bread came nearer to what bringing it costs on all nineteen grounds. All hunger together falls by a fifth on the first main and by 6 in 100 on the second, there on thirteen grounds of the nineteen, and two grounds with a dearth of their own (planet 3 luck 3, cool country luck 2) took back more than half of what the others won: one run on one ground says nothing. Half as many merchants again give up.
  *Do more people want coin?* The third column seems to say so, and it is the yardstick. Whoever has nothing in his purse was counted as hungry because nobody brought corn as long as the bread of his town was dear, and as hungry for want of coin as soon as the carts had come. Counted group by group, those who had not
  a week's bread in the purse even at what bringing it would make it cost were half of all the hungry before (977,000 months on the nineteen grounds) and are half of them now (884,000). `iso-run dearth` tells it at the end of each year. That half is no matter of trade.
  *A dearth of a whole town* is what is left beside it: Mirestaithe (planet 3, luck 3) had food for five days in its homes and for less than one in its barns in December 1751, 30,000 of 48,000 hungry, with half a pound a head in their purses, and bread at 1.45 where bringing it would have cost 1.55. Merchants there held four weeks of the least and
  asked two to five pounds for most of what they put out. Nobody had seen in September that the town would run out.
  Too much is sent now and then, as it should be: at the end of a year 2 to 19 in 100 of the food on merchants' shelves is worth less there than they paid for it (four grounds), but in the dearest town hardly ever (Badgerholt, planet 3 luck 6: 2 of 465 shelves in nineteen months).

  *What is left.* (1) Bread is still 11 in 100 dearer than bringing it would make it, and in the worst town 20 to 25. The brake on a merchant's purse (`House::pinch`) goes by the mean of what he wished to lay out: a house of Badgerholt (planet 3, luck 6) wanted dung, tea and camels for thousands of pounds in
  October 1751, got next to none, and until the new year left alone whatever brought less than nine tenths, with six thousand pounds in its purses and four to five thousand hungry in its town. Two other brakes were tried, one by what he really pays and one by the wishes of this week alone. Both left more people hungry
  (639,000 months for 435,000 on planet 3), since a house that keeps its coin for what brings most brings corn to a dear town first. (2) What a house means to sell stands in the same figure as what it sells (`Shelf::sells`), so in Badgerholt in December 1751 45 houses together believed that they sold 4.4 days' food of the town a week where it bought 1.9 of them. The second reader told the two apart (a share of the gap, reckoned anew each week and never added to the sales; the price asked by the sales alone) and lived the eight grounds: 1,131,000 months of hunger for 1,106,000, bread 9.5 in 100 dear for 8.5. No better, so it was taken back: the belief is wrong, and it is not what keeps bread dear. (3) A merchant does not see that a town will run out before its harvest: he sends when the
  price has risen, and the corn comes some weeks later (Oldholt in the cool country in September 1751, with an earlier state of the piece). (4) A quarter of what the parish and kin gave one group in the winter of 1751 went to its landlords: relief is reckoned in bread, and the landlord comes first. (5) More houses ask for partners in vain. (6) Farmers sell in one
  market all year, though the next may pay half as much again: nobody takes a cartload there. On foot it does not pay: a sack on the back costs some ten hours' wage less there and is two days on the road, so whoever has work stays, and whoever has none has no coin for it either.

  *Riots, a council that buys corn, a price for bread set by law:* the law knows none of them, and nobody does anything of the kind. The parish makes up the loaf (page 12), and that is all.

  **The real wage** of 1900 and 1990 reads lower with the piece (1.00 and 1.06 where it was 1.24 and 1.09; 1.18 and 1.10 where it was 1.58 and 2.26; planet 7, lucks 1 and 2). It says nothing of who can buy more: each run measures it beside the mean of its own first year (`people/living.rs`, `First`), and
  corn that no longer falls within that year does not raise it. At the end of 1990 (luck 2) wheat, maize, flour, bread, meat and milk all cost less with the piece.
