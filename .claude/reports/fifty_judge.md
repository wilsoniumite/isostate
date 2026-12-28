# Why nobody is better off after fifty years: the judge's verdict

25 December 2026. Four investigators (goods, ideas, coin, land) from seven in the morning, and a judge who lived their trials again with other kinds of luck. Everything they handed in is in `archive/reports/fifty_investigation.json`; the trials lie in
`D:/WS/isostate-work/scratch/fifty-judge/patches`. What is left is the piece `own_measure` in `archive/briefs-to-0.17.md`.

## In short

* **People here are held against an England in which they do not live.** Rest, the house and the age of marrying were read of England about 1750 and became numbers at English prices. Here things cost far fewer hours, so an evening is worth more than a day's pay, the house gets twice its hours, and the young marry twice as readily.
* **Housework is charged for every couple and every 1.6 single people,** and not for every hearth.
* With all seven causes set right a head makes a quarter more on planet 7 and a fifth more on planet 5 after seven years (four kinds of luck), and half as much again after fifty (one). Much of it is work that leaves the kitchen.
* **An hour makes no more in 1799 than in 1750, with or without.** That is the next question, and it is open.
* Coin, ideas and the price of a handful of seed are not the reason.

## The causes, ranked

### HOUSEWORK IS CHARGED FOR EVERY COUPLE AND EVERY 1.6 SINGLE PEOPLE, not for every hearth (crates/people/src/hours.rs, hands: g.homes() where g.hearths() is meant).

**proven.** 18 lives on planets 5 and 7, luck 1, 2, 5 and 6, main 614582d2a, seven causes switched on and off together, means of 1756-58, with / without: homes use x1.115 +-0.019, made a head x1.136 +-0.022, hours x1.165 +-0.011, what an hour makes x0.975 +-0.013. Made on planet 5 x1.19 and on planet 7 x1.10 (1755-57).

In 1760 planet 7 had 69,354 'homes' of 3.2 heads and 45,318 hearths of 4.87 (the land investigator's count); England had 4.75 (from memory in the code). The figure of five hours a day was read of whole households. SIDE DOOR: nothing comes from nowhere, but the patch as handed in also cut the hours given to the old by a third, since they are shared out over homes and taken back over hearths. I kept those whole. The gain is work moved out of the kitchen, see 'together'.

### REST AND THE HOUSE ARE WEIGHED IN THE UNIT OF ANOTHER COUNTRY'S PRICES (REST, HOUSE_WEIGHT and with them TOIL; hours.rs, given.rs).

**proven.** Same 18 lives: homes x1.087 +-0.019, made x1.089 +-0.022, hours x1.172 +-0.011, an hour x0.929 +-0.013. Made on planet 7 x1.11 and on planet 5 x1.06 (1755-57). So it is there under luck 5 and 6 as well, but smaller beside the hearths than when it is tried alone (x1.15 to 1.20), since both act on the same housework. Planet 7 opened in 1900: people would like to work 1,899 hours a year as it is and 2,340 with it; 2,650 was read.

On the first evening of planet 7 an hour's pay is worth 0.0080, where the table in wants.toml has 0.036. The same fault explains why later starts work 2,051 hours in 1850 and 1,905 in 1900 (ROADMAP, G2). The patch does more than it says: REST is also the floor under what hands ask for an hour and under what a saved coin is worth, so wages fall and less is put by. Nothing comes from nowhere. 0.0028 is a trial and no number to build in.

### THE YOUNG MARRY TWICE AS READILY AS THE PEOPLE OF WHOM IT WAS READ, for the same reason: a home counts as ordinary at 1.3 bare livings (PLAIN_LIVING, marked 'a guess'), and here a home has about 6.6 of them on the first evening (couples.rs, stands).

**likely.** The usual home taken as the one people have here on the first evening (a trial, 5 times the guess): homes x1.048 +-0.019, made x1.049 +-0.022, hands a head x1.038 +-0.004, people x0.968 +-0.003 (1756-58, the 18 lives). Over fifty years on planet 7, luck 1 only, on top of the other mends: made a head 5.47 instead of 5.08 in 1775-77 and 4.55 instead of 4.03 in 1795-99, with 372,000 people instead of 415,000.

Readiness to marry is 2.06 (planet 7) and 2.03 (planet 5) at the end of 1750, where England about 1700 is 1; at four times the guess it is 1.32 and 1.21. Without mends a woman has 6.2 children in 1775; read were 4.73 about 1750 and 4.97 about 1800. Two investigators called this true to life and left it. I disagree about the rule, not about free land, which has its own term. LIKELY and not proven, because the size rests on one trial number, the long life on one kind of luck, and births go back to 5.9 by 1775 as people live better.

### MISSED BY ALL FOUR: THE PEOPLE OF THE FIRST EVENING ARE TOO OLD. They are laid out as a people that grows by 0.3 in 100 a year (GROWS in crates/people/src/cohorts.rs, no source), and from the next day they bear children like settlers.

**likely.** Under 15 are 28 in 100 on the first evening and 39 in 1775 (planet 7). In 1775 those of 20 to 24 are twice as many as those of 25 to 29 (10.0 and 4.9 in 100), so births doubled at once. Hands a head fall from 0.635 to 0.549, x0.865. My sum with the game's own curve of strength: a people growing 1.5 in 100 a year for ever would have x0.92 of the hands of the first evening.

Without any mend made a head falls to x0.905 from 1751-53 to 1775-77 on planet 7: an hour makes x1.125 and a head works x0.805 as long, of which fewer hands are the larger part. So part of 'a head makes no more' is a beginning with too many hands in it. Read from the ages and reckoned; I lived no country that began with other ages.

### CLEARING STANDS STILL WHILE AN OLD LIST OF WORK LASTS (choose.rs, busy; BACKLOG_DAYS).

**likely.** Families clear in their free hours: made x1.050 +-0.022, what the land gives x1.059 +-0.020, homes x1.026 +-0.019 (1756-58, the 18 lives).

Small, and clear only in what the land gives. The trial makes families clear without pay, also where the field is the great farm's, so work is given away there. The quarter of their hours is the investigator's own number.

### THE SAME FIELD IS LET TWICE AND POOR TOWNS ARE NEVER MEASURED; THE MENDERS' YARD KEEPS ITS COIN AND THEN STOPS (fields/owners.rs, building/menders.rs). Tried as one.

**not decided.** First eight years: homes x1.011 +-0.019, made x1.006 +-0.022, rooms a head x1.059 +-0.020. I did not live it by itself after 1775, where its investigator found about 2 in 100 more made, the farms' chests two to four times as full and houses no longer falling down.

Both are plain faults on reading, and no coin comes from anywhere: what goes back to owners was theirs. No cause of the flat line in the first decade; whether of the last ones is open. Mend them for what they are.

### FARMERS HOLD TODAY'S WAGES AGAINST PRICES REMEMBERED IN OLD POUNDS (fields/choose.rs, judging/ahead.rs).

**likely.** Goods: nothing (homes x1.006 +-0.019, made x1.000 +-0.022). Dead of hunger and thin food per 1,000, added up over 1775-78 on planet 5, taken up from the country without mends: 7.8 and 7.0 with it, 9.7 and 9.3 without (luck 5 and 6).

Likely for the dead, refuted for the flat line. In the first of the four years it went the other way under both lucks (2.5 and 2.7 against 1.1 and 1.2). The patch does only what it says, but only for the choice of crops.

### THE OVERSEERS PASS BY PEOPLE WHO ARE STARVING (state/relief.rs).

**likely.** Goods: nothing (homes x0.984 +-0.019, made x0.980 +-0.022). Dead of hunger and thin food, as above: 8.2 and 7.0 with it, 9.7 and 9.3 without. The land investigator had five times fewer dead in 1760-63 on an older main; I find about a fifth fewer.

A transfer from whoever pays rates, with nothing from nowhere. It decides who dies and not what a head has.

### A HARVEST PRICED BY WHAT SOMEBODY GAVE FOR A HANDFUL OF SEED (fields/prices.rs, seed.rs).

**refuted.** Not isolated by me. On main 614582d2a without the patch no food ran away over fifty years on planet 7 or to 1791 on planet 5 (rye at 38 times its first price in 1751). WITH the patch rye still stood at 130 times on planet 7 in 1751 and took 17 in 100 of all that was paid for goods.

Refuted as a cause on today's main, as two investigators say themselves, and the patch is no cure. The fault can still strike. The held-back mend of farm prices (ready/great-works-1) touches the same lines.

### THE COUNTRY'S COIN DOES NOT GROW WITH ITS PEOPLE.

**refuted.** Not lived again. In my long lives without mends prices stand at about 1.3 times the first day's on planet 7 in 1799 and at 9 to 10 times on planet 5 by 1790, and made a head falls on both (4.06 to 2.99, and 4.46 to 4.00 by 1784-86).

Two countries with opposite money go the same way. Its investigator's gain of 2 to 6 in 100 came with coin out of nothing.

### IDEAS: what nobody has sold is worth nothing to its maker (the jenny); a mill never lowers its price.

**refuted.** Neither was lived again. The first is mended in main. By the investigator's own runs neither moved what a head has; all ideas at once gave 8 and 17 in 100.

True faults of who goes by an idea, and no cause of the flat line. The trial for mills uses three numbers without a source.

## All of it at once

All seven set right at once: hearths, rest and house in the country's own unit, marrying by its own living, relief, prices in today's money, leases with menders' yards, clearing by families.

ON 0.14.0 (main 57279c0b5), means of 1755-57, with / without:
- Planet 7: made a head x1.28, 1.24, 1.28, 1.21 (luck 1, 2, 5, 6), mean 1.25. Homes use x1.25.
- Planet 5: made x1.27, 1.13, 1.12, 1.28, mean 1.20. Homes use x1.19.
- Hours x1.43 and x1.38, what an hour makes x0.88 and x0.87, food in kilocalories x1.09 and x1.10, people x0.98. How long people live does not change.

FIFTY YEARS, planet 7, luck 1, main 614582d2a, made a head at steady prices in 1751-53 / 1775-77 / 1785-89 / 1795-99:
- As it is: 4.06 / 3.67 / 3.28 / 2.99.
- All but marrying (and with the mend for crumbs): 4.85 / 5.08 / 4.78 / 4.03.
- All seven: 4.95 / 5.47 / 5.03 / 4.55.
So at the end a head makes half as much again as without them (homes use x1.48). It rises by a tenth in 25 years and then falls to 8 in 100 under its own beginning.

Planet 5, luck 1, all but marrying (and with the mend for crumbs), 1751-53 / 1775-77 / 1784-86: 5.33 / 5.87 / 5.69 against 4.46 / 4.16 / 4.00. I stopped those two lives in 1787 and 1791 for want of time.

FROM 1900 (0.14.0, luck 1), with / without: homes use x1.23 in 1900 and x1.18 in 1901 on planet 7, x1.15 and x1.32 on planet 5, with as many people. Works fall to about a quarter of their hours in 1901 either way; that is G3 in ROADMAP.

WHAT THE GAIN IS: work moved out of the house. On planet 7 at the beginning of 1775 a head gives 661 hours to work and 719 to housework as it is, and 933 and 414 with the mends: 1,380 and 1,347 together. Clean houses and hot dinners are not counted in what homes use, so the gain is overstated by whatever those are worth.

THE COOL COUNTRY (planet 5 at 48,-20, 1750-54): its dearth of 1754 stays. Alive at the end 393,300 against 405,600 (luck 5) and 402,800 against 394,300 (luck 6), so nothing can be said there.

## What none of it explains

* WHY THE COUNTRY DOES NOT GET BETTER AT WHAT IT DOES. The mends stop most of the fall and lift the line; they do not make an hour bring more. On planet 7 an hour makes 5.25 at the beginning without mends, and in 1795-99 5.18 without and 5.25 with all seven. Benches make 4.2 to 4.5 in 1,000 hours in all fifty years, with or without.
* THE FALL AFTER ABOUT 1777 ON PLANET 7, with everything set right: people grow from 263,000 to 372,000 and an hour on the land goes from 8.4 to 6.9. Meat, milk, hides, tobacco, oil and timber a head shrink, and hired hours on the great farms fall from 264 to 178 a head. That looks like more people on the same ground without anybody getting more out of a hectare. I did not look for the reason.
* Works stay slack and small: 30 of 870 hours a head at the end, with all mends. Founders' sums (true_sums) were nobody's test here.
* How much of Britain's growth a closed region of 200,000 to 400,000 people could have at all. British cotton and iron sold abroad and to millions (from memory); here nothing is sold abroad. A larger region was not tried.
* Prices that run away by the handful in other goods: manure at up to 1,600 times and horses at 30 to 40 times their first price beside all others on planet 5, camels at 500 on planet 7. In 1774 13 in 100 of all that was paid for goods on planet 5 went that way.
* The dearth of the fifth year in the cool country, and the fall of works to a quarter in the second year from 1900. The mends touch neither.
* Which part of the fall comes from the ages of the first evening: no country with other ages was lived.
* Leases and menders' yards after 1775 by themselves, crumbs by itself, coin, the mill that never lowers its price and the coal pit in the sea: not lived again, for want of time.
* What kept houses are worth. Until housework counts for something, every rule that moves hours out of the kitchen looks like pure gain.
* Britain beside it is quoted from the investigators (0.20 in 100 a year in 1760-80 and 0.57 in 1780-1801 a head) and not checked by me. That the English worked longer after 1750 is disputed (comparison/reading/spending.md, point 3).
