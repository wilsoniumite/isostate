# Why towns do not grow: what three investigators found (28 December 2026, before the judge)


## look: work-in-towns


### There is work in the towns, and it grows. What does not follow it is rooms. A town has as many people as it has rooms in its streets, whoever they are: `Choice::in_town` (people/near.rs) offers a street room to anybody who is free as often as there are such rooms, and landlords set most new houses in lanes, since every field is looked at once a year (towns/streets.rs:528, `farm_lane`; towns/lib.rs, where a finished row is set down).

**Evidence.** `iso-run off-land --now --gates --rooms --take-up WORLD`, luck 1, ends of 1752, 1757 and 1763. By the game's own count (`works_at`) people whose work is in a town went from 9.7 to 11.2 to 15.0 in 100 on planet 5 (29,797 to 54,814 people) and from 9.0 to 11.3 to 13.4 on planet 7. People asleep in the streets: 9.9, 10.4, 10.4 and 10.7, 10.7, 10.9. Hands hired in town works with a gate: 1,242, 2,565, 7,073 on planet 5, of whom only 296, 494, 1,271 sleep in the streets. Rooms let to families in the streets stood still from the end of 1751 to the end of 1763: 21,977 to 21,990 on planet 5, 13,663 to 14,369 on planet 7.

**Test.** Three ways. (1) A first day with twice the townspeople and their rooms (`--given IN_TOWNS=0.24`). (2) ROOMS, borrowed from who-would-come: where a street room lets for more than a new one has to bring, new ones stand there from nowhere. This is a side door, good only for asking what lies behind it. (3) WHERE, their trial too: a finished row stands in the street and not in the lane while a room lets for more there. No house comes from nowhere. I ran it on planet 7; the four lucks of planet 5 are their runs.

**Effect.** In 100 of all people, without > with. WHERE, end of 1757: 5:1 10.4 > 21.7, 5:2 9.8 > 20.6, 5:3 9.4 > 21.0, 5:4 8.8 > 22.1, 7:1 10.7 > 21.0 (22,300 > 43,900 people). ROOMS, end of 1757: 5:1 10.4 > 38.9 (end of 1764 10.0 > 42.7), 5:2 9.8 > 30.1, 5:3 9.4 > 30.1, 7:1 10.7 > 29.9. IN_TOWNS 0.24: 7:1 11.2 > 20.7 in 1750 and still 10.6 > 17.0 in 1759, with as many hands in works (5,585 and 5,394); 5:1 10.5 > 20.9 in 1751, but there deaths doubled that year. Hands in works, people, hunger and deaths hardly change with WHERE and ROOMS. Nor does the part living off the land: 40.6 > 40.3 on planet 7.

**What somebody of that time did.** A landlord with coin for a row compares the street with the lane and builds where a room leaves him more after the ground is paid. So whoever is about to build asks both rents, wherever the thought began. A works or a field is a reason to build beside it only if a room there pays better.

**Patch.** D:/WS/isostate-work/scratch/towns-grow-work-in-towns/patches/where.patch (also rooms.patch)


### Whoever has a house of his own never looks for a room where his work is. `look_in` skips every household without tenants (people/rooms.rs:122, `if part <= 0.0 { continue; }`; `tenants`, people/roofs.rs:123), and it cannot buy another house either (roofs.rs:467, `if let_to_them < 1.0 { return; }`). Rooms are short in the first years, people put up or buy cabins in the lanes, and from then on they are fixed there, masters and merchants most of all. So the wish for street rooms dies away, and by about 1763 a new room no longer pays in the largest towns.

**Evidence.** `off-land --now --rooms`. People with work in a town and no room there: 10,581, 16,662, 26,786 on planet 5 at the ends of 1752, 1757, 1763, of them in houses of their own 29, 39, 42 in 100; planet 7 5,274, 10,108, 15,246 and 35, 48, 57. Living in their own house on planet 7, ends of 1751, 1757, 1763: shop workers 14, 25, 30 in 100, business families 45, 90, 96. One group in Greyclearing: 2,108 people, 83 in 100 with work in the town, 993 rooms of their own, a wish for 5,118, 576 pounds a month to spend on rent, and it asks for none. Rent over what a new street room has to bring, mean by rooms: planet 7 2.6, 1.4, 0.9; the largest town of planet 5 0.35 at the end of 1763, with 453 rooms empty while 3,557 people who work there had none.

**Test.** Switches OWNERS and LETS together: a household counts as a tenant in the streets by the part of it whose work is in the town. Once it has a room there, as many of its houses in the lanes are let to others. No room comes from nowhere. My first version also moved landowners who had moved nowhere; I threw it away (t/moves-wrong, do not use).

**Effect.** People in towns in 100, without > with, end of 1757: 5:1 10.4 > 10.6, 5:2 9.8 > 11.7, 5:3 9.4 > 10.8, 5:4 8.8 > 11.0, 7:1 10.7 > 11.9, 7:2 10.8 > 11.9, 7:3 10.5 > 11.4. That is 1.3 points on the mean of seven pairs, t 5.1. End of 1764: 5:1 10.0 > 11.6 (37,200 > 42,900 people), 5:2 9.8 > 11.1, 5:3 10.0 > 12.0, 5:4 8.9 > 11.5, 7:1 11.2 > 12.8. The largest town of planet 5 had 12,200 people instead of 9,624 at the end of 1763, and a room there let for 2.4 times what a new one has to bring instead of 0.35. On top of WHERE, end of 1757: 5:1 21.7 > 23.7, 7:1 21.0 > 20.9. Guards: people and deaths alike. More are hungry in all four lucks of planet 5 from 1758 on (191 > 288, 126 > 179, 41 > 123, 106 > 305 on the mean), few but always more; I have not looked why.

**What somebody of that time did.** A clothier whose cottage is in a village and whose work has come to be in the town takes a room or a house by his work and lets or sells the cottage. So where somebody looks for a room follows from where his work has been for a season (`near`), whatever he owns. When he has moved, the old house goes to the letting or the sale that is there already.

**Patch.** D:/WS/isostate-work/scratch/towns-grow-work-in-towns/patches/moves.patch


**not_a_cause**

- Founders put works into villages: no. Planet 5, 1750 and 1751: of 359 who decided on 20 hands and more, 162 took their own market place, 170 that of another town, 25 the ore, 2 a village. Of 246 weighed to the end in both places the market was better in 243, by 0.15 of the outlay in the middle. Planet 7 in 1758: 52 of 58 at a market. So there was nothing to set right.
- Streams keep works out of town: no. At the end of 1763 67 of 897 town works on planet 5 and 31 of 619 on planet 7 run by water, and towns have a river of their own. An engine sets no works free, so 366 hands at engines cannot be expected to move a town. Read from these counts; I ran no game with engines.
- Too little work in towns: no. Hands hired in the streets, servants left out, went from 5,227 to 11,927 on planet 5 and from 3,434 to 5,488 on planet 7 between the ends of 1752 and 1763.
- Hands work in the town every day from villages 24 to 29 km away, and nobody loses an hour or a penny by it (people/about.rs:39 counts the way to work only for those who live in town). Plainly wrong, but no brake on towns. BEDS lets only those take town work who sleep there or within a walk: 7:1 10.7 > 9.9 in 1757, 5:1 9.8 > 9.5 in 1755, and hands in works fall by a quarter to a third. On top of WHERE it cuts growth: 5:1 21.7 > 15.1, 7:1 21.0 > 15.7. So part of today's growth of works rests on this, and once houses follow, town work does seem to pull. patches/beds.patch
- Those who work in town bid no more for a room than others. FIRST adds the walk saved to what they would give: 7:1 10.7 > 10.9 in 1757, 5:1 9.8 > 9.4 in 1754. patches/first.patch
- Small shops and benches at home have no place of their own. PLACE puts them where their buyers live. On top of ROOMS, 1756: 7:1 30.0 > 28.0, 5:1 36.6 > 38.8. On top of WHERE, 1757: 7:1 21.0 > 20.4. patches/place.patch
- Owners in the streets whose work is on the land should leave too (switch BOTH). About half of the people in owned street houses have their work out there, but moving them out makes towns no larger: 7:1 10.6 > 9.3 in 1753; begun at the end of 1757, 5:1 10.3 > 10.6 in 1761.
- Letting owners rent in town without letting the cottage (OWNERS alone): 7:1 10.6 > 10.9 in 1755.
- Nobody is paid for standing behind a counter. SELL makes homes pay for 31 hours a head and year, one dealing hand to 86 people by comparison/reading/markets.md. It brought 1,059 hands into shops by the end of 1754, and with WHERE and PLACE the towns stayed: 7:1 20.4 > 20.1 in 1757. One luck. patches/sell.patch
- The runaway rent of shop rooms (the manager's question of 09:45). It is there: 7 to 193 pounds a year on planet 7 at the end of 1757 where families pay 0.65 to 1.64. All my rents are those of families, by their leases, so the high street rents of 1752 to 1757 are a true want of rooms. With the mended bid (BIDS) shop rooms cost 1.5 to 3.3 pounds and shops take more of them, but towns do not grow: 7:1 10.7 > 10.1 in 1757, 5:1 10.1 > 9.4 in 1756, hands in works about the same. It changes nothing in my answer. patches/bids.patch


**numbers**

- All figures: luck 1, region cut to 120 by 160 km. A hand is one working day of hours. Every table is in b1/5-1-1753, 5-1-1758, 5-1-1764 and 7-1-... .final.txt in D:/WS/isostate-work/scratch/towns-grow-work-in-towns (the world of 1753 is the evening of 31 December 1752).
- ALL HANDS THAT DO NOT FARM, planet 5, ends of 1752 / 1757 / 1763: 44,668 / 59,248 / 65,612, that is 40 / 50 / 51 in 100 of all. Clothing and textiles at home 9,347 / 11,971 / 16,432; other benches at home 18,491 / 23,902 / 19,271; service in houses 6,987 / 11,862 / 12,973; works with a gate 1,436 / 3,199 / 8,338; building in town 1,892 / 1,633 / 2,527 and on the land 1,856 / 2,188 / 674; carrying 1,598 / 1,759 / 1,856; small shops, hired 1,147 / 867 / 1,484 and masters 1,172 / 862 / 1,232; trade 380 / 423 / 372; council and state 215 / 250 / 216; digging 116 / 321 / 175.
- The same, planet 7: 32,383 / 34,007 / 35,494 (43 / 44 / 42 in 100). Clothing and textiles at home 8,876 / 9,105 / 11,001; other benches 12,334 / 13,496 / 13,109; service 4,982 / 4,465 / 3,372; works with a gate 995 / 3,260 / 4,286; building in town 1,476 / 982 / 754 and on the land 1,064 / 947 / 526; carrying 365 / 233 / 707; small shops 638 / 597 / 652 and masters 757 / 560 / 728; trade 719 / 186 / 118; council and state 114 / 159 / 176.
- WHERE THEY WORK AND SLEEP, end of 1763. Planet 5: 17,887 of 65,612 work in the streets and 8,620 sleep there; 40,871 work in or by a village and 50,488 sleep in one. Planet 7: 9,138 of 35,494 work in the streets and 5,046 sleep there.
- WHO THE 45 IN 100 ARE. Planet 5, end of 1757, neither on the land nor asleep in a street: some 181,000 of 330,000 people. 144,000 live by a trade, 11,000 by a business, 10,000 by property, 10,000 by savings, 6,500 by an office. In 1752 those by a trade had 3.6 pounds a head in wages and 10.8 from their own bench. They sew, spin and weave at home, serve in houses, or walk into the town's works and building sites.
- HANDS WHO WALK IN. Hired in the streets without servants: 5,227 / 6,447 / 11,927 on planet 5, of whom about 31 / 23 / 19 in 100 sleep there; 3,434 / 4,062 / 5,488 on planet 7, about 30 / 21 / 22. Even if everybody of the same group who sleeps in town did the town work first, 2,703 / 4,363 / 8,027 and 1,719 / 2,522 / 3,307 hands must come in from outside each day.
- ROOMS IN THE STREETS, ends of 1751 / 1757 / 1763. Let to families: 21,977 / 22,796 / 21,990 on planet 5, 13,663 / 13,184 / 14,369 on planet 7. Lived in by owners: 9,337 / 14,989 / 18,495 and 6,638 / 11,968 / 15,026. So nearly all new street rooms went to owners. Of rented rooms some 30 to 50 in 100 belong to work in the town, of owned ones 10 to 20. Rooms for each head there, ends of 1752 / 1757 / 1763: 1.08 / 1.10 / 1.09 and 1.03 / 1.15 / 1.23.
- WHAT A MASTER GAINS BY STANDING IN TOWN: the cart to the market, which the founder knows, and nothing else. Prices, wages, menders, lenders, buyers and what is known are the same for the whole market area (works/prospect.rs, `Place`; found.rs, `places`). Ten works in one town are only rivals to one another.
- A TOWN 3.7 TIMES AS LARGE CHANGES NOTHING ELSE. Planet 5, luck 1, mean of 1752 to 1764, without > with ROOMS: people in towns 10.1 > 36.9 in 100; hands in works 6,209 > 6,154; works used 17.0 > 17.2 in 100 of what they could; ideas in use 4.4 > 4.5; invested 4.8 > 4.6 in 100; living off the land 37.2 > 37.8; deaths a year 7,297 > 7,264.
- THE LARGEST TOWN at the end of 1763 is Eelbridge on planet 5, a harbour with 9,624 people. 4,562 hands work in its streets: works 1,459, benches at home 1,052, building 691, service 519, carrying 315, council 114, trade 69, and 328 idle. 3,254 hands sleep there: 1,052 at benches, 751 at farm work, 422 in service, only 288 from its works and 38 from its carriers. It sends out books, jewellery, camels, hemp and tobacco and takes in silver for 9,300 pounds a month. On planet 7 it is Greyclearing with 7,613.
- TO BE TWICE AS LARGE Eelbridge would need some 3,500 hands more with their families. At least 1,805 stand at its gates each morning. The rest is about as many as all its works employ now. At today's 1.3 rooms a head it needs some 12,000 rooms more, or half of that if people lived as close as English townspeople of 1911 (about one to a room).
- BESIDE LIFE: one dealing hand to about 855 people on planet 5 and 1,450 on planet 7 at the end of 1763, against about 100 around 1710 and 72 in 1817 (comparison/reading/markets.md; owners of merchant houses are not in my count). Carriers 1.5 and 0.9 in 100 hands, against 3.6 in 1813-20 for all transport. England's towns 21 in 100 in 1750, 27.5 in 1801, 50 in 1851 (from memory).


**tools**

- `iso-run off-land` (crates/app/src/alone/off_land.rs, crates/works/src/whereabouts.rs, `rooms::thinks` in crates/people), branch look/towns-grow-work-in-towns, commits a79405566, 0bc0d13a9, 6af3b2045, 88feedb10, 2d651843b, 0990f3a1b on 1e6d2783e. For each hand that does not farm: what it does, where, and where it sleeps; rents beside costs; what the largest town lives on. `--now --take-up WORLD` reads a kept world. --gates, --benches N, --trades, --rooms, --founders show more. Nothing in the game reads it.
- All switches together in patches/all-trials.patch, used as TRY=OWNERS,LETS iso-run run ... The single patches with few lines go on with `git apply --unidiff-zero`. Each was compiled by itself but bids.patch, which was only checked to go on.
- tab.py YEARS NAME... in my scratch folder: people in towns and the guards of a trial beside the same without. The sheets of all runs are in b1, g24 and t/. Planets, worlds and programs are deleted, and the build folder of my copy is cleared.


**unsure**

- Whether 20 in 100 by 1757 is what we want. With WHERE or ROOMS the towns fill faster than town work grows (12 to 14 in 100 have work there), partly with farmhands: a quarter of all farm people sleep in the streets with ROOMS, a tenth with WHERE. No more hands leave the fields. The figure 'people in towns' can go from 10 to 40 without any of Stella's goal being met, so I would judge by people who have their work in a town as well.
- The missing gain by nearness is read in the code and shown from the other side (a larger town changes nothing). I did not try a rule that gives it, so I cannot say what it would do to size.
- How much town work pulls once houses follow. WHERE with and without BEDS says strongly (two lucks), SELL says not at all (one luck). BEDS also changes wages and who is hired, so it is no clean measure.
- Why the owners trial does so little for 5:1 by 1757 (0.2 points) and on top of WHERE for 7:1 (nothing), and why a few more go hungry with it on planet 5.
- `Board::out_there` counts every builder as at work in the town (board/pages.rs:336), though a third to a half of them, and a fifth on planet 5 in 1763, build in lanes and on farms. So the game's own count of people with work in a town is somewhat too high. I counted builders by site in the tables of hands, but did not set the rule right and run it.
- In ROOMS, WHERE and the owners trial the price level is counted from the day on which the world was taken up, so it cannot be held against the runs without. I leave it out.
- Two things seen by the way and not followed: 1,250 to 2,500 hands carry letters and 1,100 to 1,650 play theatre at home while some 40 to 55 keep shop; and in the owners trial a room in Longcote (114 rooms) let for 4,608 pounds a year.


## look: houses


### HOUSES IN THE STREETS WAIT FOR GOODS, AND NOBODY BEGINS WHERE HE WOULD HAVE TO WAIT. A row stands still for want of a load worth a few pounds: first doors and window frames, then glass, boards, lime, nails. The next man, whom the row would pay two to four times over, walks on because the joiner cannot say when (crates/towns/src/streets.rs:361 `would_come`; crates/building/src/project.rs:647 `yard_allows`, :531 `nowhere`; bids in crates/building/src/buying.rs:109 `most_for`).

**Evidence.** `iso-run rows` (new).

Planet 5, luck 1, 1752 to 1756, streets of the towns:
- 731 rows with 11,065 rooms on order, 5,333 finished (half within 18 months), 3,773 given up.
- 151,635 room-weeks of work done, 642,471 lost.
- Lost to: doors 35 in 100, glass 10, coin 9, straw 6, timber 5, sawn timber 4, lime 4, hands 4, nails 4. A further 12 only went slowly.
- Rows given up had lost 61 in 100 of their weeks to doors.

Planet 7, luck 1, 1752 to 1754: doors 45 in 100, glass 15, coin 10.

When a street was asked whether anybody builds there: 35 times in 100 (planet 5) and 46 (planet 7) it paid, the man had the coin, and he would have waited too long. For doors the wait he reckoned was 120 to 136 months.

Diaries of 50 rows, 16 on planet 5 and 34 on planet 7, in the best towns (look/diary5.txt, look/diary7.txt). Three of them:
- Lianagrove, a town house of 10 rooms worth 798 pounds to its owner and costing 301: 217 days and then 84 days for 1.1 t of doors at 15 pounds a tonne. He gave 13.0 where they went for 15.6. In the first of those months 0.19 t were sold and 4.45 t asked for in vain. Finished after 38 months.
- Swallowcote, 5 rooms worth 37 pounds: 483 days for 0.4 t of doors.
- Stenwood, 10 rooms worth 192 pounds: 294 and 131 days for one tonne of doors.

Who had them: the joiners' shops themselves stand without glass in most towns (`iso-run wanted --good doors_windows,glass`, 1752).

**Test.** Switch `goods,in_streets`: rows in the streets of towns get all their goods from nowhere at what they cost to make, and builders reckon so. Masons and hands are still hired and time still passes. The coin goes to some family of the town. SIDE DOOR: the goods come from nowhere; I did not add up how much. Lanes on the land get nothing.

**Effect.** People in the streets, share and heads, with the test beside the same without, taken up from the kept world of 1 January 1752.

| planet-luck | end of | with | without | |
|---|---|---|---|---|
| 5-1 | 1756 | 13.43% 43,626 | 10.06% 32,652 | +34% |
| 5-2 | 1756 | 12.30% 39,812 | 9.33% 30,178 | +32% |
| 5-2 | 1764 | 17.07% 62,782 | 9.84% 36,211 | +73% |
| 5-3 | 1756 | 11.99% 38,852 | 9.57% 30,990 | +25% |
| 5-4 | 1755 | 10.99% 34,889 | 8.82% 28,002 | +25% |
| 7-1 | 1756 | 13.77% 28,299 | 10.56% 21,736 | +30% |

Rooms, 5-1, end of 1756: 50,859 against 37,422. Doors and glass alone at cost (`doorsglass`, 5-1, 1756) give +9%, so it is all the goods and not one.

Guards, 5-2 in 1764: people 367,828 against 368,054, hungry 22 and 22, deaths 8,052 against 8,166. Hands in works 6,293 against 7,071, living off the land 34.5% against 36.3%.

Together with the next cause (5-1, 1756): 23.30%, 75,674 people against 32,652.

**What somebody of that time did.** From memory: a master builder had doors and frames made on the site by his own joiners, and hung them last. He did not leave a house worth 800 pounds without a roof for want of 17 pounds' worth of doors. In the facts, doors come before the roof.

The rule that follows: whoever stands still bids at once what each week costs him. Today that is spread thin and grows only with the weeks he has waited. I have NOT tried that bid.

What I did try, a joiner on the site (doors taken off the bill, timber, glass, iron, lead and 480 hours put on it, nothing from nowhere), brought no more people (7-1, end of 1755: 21,476 against 21,454). So the doors are not the bottom of it. Why glass, boards and lime are short belongs to whoever has the making of goods.

**Patch.** D:/WS/isostate-work/scratch/towns-grow-houses/trials.patch, with ISO_TRY=goods,in_streets


### HOW MANY HOUSES GO UP FOLLOWS FROM HOW MANY STREETS THERE ARE, NOT FROM WHAT A ROOM BRINGS. Each street is asked once a year. One person, drawn by his purse, looks at that one street, and what he orders ends where its free plots end (crates/towns/src/lib.rs:246; streets.rs:98 `turn`, :125, :320 `fits`, :333). So a town adds a few rooms in a hundred a year whether a room brings what it costs or many times that. Lanes on the land are asked by the same rule and are nine times as many.

**Evidence.** 48 spans of town and time (planet 5, lucks 1 to 4, 1752-57 and 1757-63, `gains.py`): where a room lets for 1 to 1.5 times what a new one has to bring, rooms mostly grow 0.1 to 3 in 100 a year. At 2 to 3 times it is 1.4 to 9.3. At Hildbank, 18.5 times, 2.5.

Who could have built: nearly everybody with coin.
- Planet 5, 1 January 1757: 217 to 519 groups had the share of a house that a builder pays himself. Together they had 0.35 to 1.4 million pounds, enough for 145,000 to 528,000 rooms at a third of their own. The towns have 37,000.
- Planet 7, 1758: enough for 10,000 rooms, where there are 26,000.
- `he has not his share of it` was the answer 1 to 2 times in 100.

Nobody asks because nobody is asked: planet 5, 1752 to 1756, 2,122 asks in streets and 19,321 in lanes. With goods at cost in the streets (first year) half of the asks lead to a row, and one ask a year is then the limit.

Councils build only where rooms lacking pass 5 in 100 of all, which rents prevent. Works build only by a gate that cannot fill its posts (both read in the code).

**Test.** Three ways, nothing from nowhere:
- `often`: a street of a town is asked every quarter.
- `purse`: the street is not asked at all. Whoever has coin beyond his living goes once a year through all streets of his town and orders where a pound brings most, as many as still pay after those he has ordered, then at most one new street. No new number but that one street.
- `ground`: a street always has plots, at their worth.

**Effect.** People in the streets, `often` beside the same without:

| planet-luck | end of | with | without | |
|---|---|---|---|---|
| 5-1 | 1756 | 12.80% 41,589 | 10.06% 32,652 | +27% |
| 5-2 | 1756 | 12.96% 42,012 | 9.33% 30,178 | +39% |
| 5-2 | 1764 | 13.46% 49,737 | 9.84% 36,211 | +37% |
| 5-3 | 1756 | 11.17% 36,205 | 9.57% 30,990 | +17% |
| 5-4 | 1756 | 10.89% 34,960 | 8.87% 28,508 | +23% |
| 7-1 | 1756 | 13.32% 27,439 | 10.56% 21,736 | +26% |
| 7-1 | 1764 | 15.06% 35,069 | 11.16% 25,953 | +35% |

`purse`, end of 1756: 5-1 +14%, 5-2 +24%, 7-1 +12%. `ground`, 7-1, 1756: +17%. `often` for lanes too, 5-1, 1756: +16%.

Rooms, 5-1, 1756: 45,196 against 37,422.

Guards of `often` in 1764: people within 0.4%, deaths 7,995 against 8,166 (5-2) and 4,877 against 4,954 (7-1), hungry 33 against 22 and 4 against 5. Hands in works 9,113 against 7,071 and 6,512 against 6,320. Living off the land 37.0% against 36.3% and 43.2% against 42.4%.

It levels off where rents reach cost: on planet 7 from 1760 on, at about 15 in 100.

**What somebody of that time did.** From memory: where a room brought several times its cost, masons, carpenters, publicans and landlords put up rows to let, and fields were laid out in streets on building leases.

The rule: the question belongs to the purse and not to the street. Whoever has coin beyond his living asks once a year, as every large decision is taken here, where a pound brings most, and orders until the next house would not pay or his coin or the goods end. Those three limits are in the code already (`rooms_after`, spare coin, `would_come`), so a new number is hardly needed.

Lanes should be asked in the same way, or their count goes on deciding.

**Patch.** D:/WS/isostate-work/scratch/towns-grow-houses/trials.patch, with ISO_TRY=often, purse, or ground


### NOTHING PULLS TOWARDS A TOWN: WHOEVER IS FREE TO CHOOSE GOES WHERE THE ROOMS ARE. For people whose work is neither in the town nor on the land (47 in 100 at the end of 1756, planet 5 luck 1, a neighbour's count) the part who want a room in the streets is rooms in the streets over all rooms, shaded by the difference in rent (crates/people/src/near.rs:129 to 135). Lanes and streets grow at one pace, so the share stands still.

**Evidence.** Rooms in the streets as a part of all rooms but farmhouses, planet 5:
- start of 1752: 13.4, 13.6, 13.3 in 100 (lucks 2, 3, 4)
- start of 1757: 13.6, 13.1, 13.5, 12.1 (lucks 1 to 4)
- start of 1763: 13.2, 12.8, 13.3, 11.9

Who the additional people are (vitals, 1751 to 1764, planet 5, lucks 1 to 4): 62,000 to 70,000 more people, 4,000 to 15,000 FEWER living off the land, and 74,000 to 78,000 more who do not. Only 2,700 to 9,200 of those live in the streets. The rest are in village lanes, where most new rooms were built. Planet 7: 40,000 more people, 14,700 of them on the land, 5,300 in the streets.

**Test.** I set no rule of the choice right; that is the neighbour's part (who would come). Two tests show it at work: `goods` (all rows get goods at cost, lanes too) and `rooms,lanes` (a house that pays stands at once, in streets and lanes alike, from nowhere). In the second the lanes were overbuilt in the first year.

**Effect.** Goods at cost for EVERYBODY make towns SMALLER: 5-1, 1755: 8.51% 27,313 against 9.82% 31,372 (-13%). 7-1, 1756: 9.03% 18,688 against 10.56% 21,736 (-14%). Lanes took the goods.

Rooms at cost in streets AND lanes: 5-1, 1764: 17.95% 67,955 against 10.03% 37,219. 7-1, 1756: 11.74% 24,415 against 10.56% 21,736.

Rooms at cost in the streets ONLY: 25 to 31 in 100 (see numbers).

**What somebody of that time did.** A weaver or a widow did not choose by counting houses. They went where custom, kin and work for the rest of the family were (from memory). What the rule should be I leave to whoever has that part. A builder of cause 1 or 2 has to know that whatever helps all builders alike will not make towns grow.

**Patch.** D:/WS/isostate-work/scratch/towns-grow-houses/trials.patch, with ISO_TRY=goods, or rooms,lanes


**not_a_cause**

- Banks that break up a row which stood still at two yearly looks (crates/banks/src/papers.rs:311). It is the reason named for 2,009 of the 3,773 rooms given up in the streets (planet 5 luck 1, 1752 to 1756). Forbidden (`halt`, 7-1, end of 1756): 21,050 people in the streets against 21,736. No gain.
- Lenders and coin. A rich family of the town lends whatever a row lacks (`coin`, 7-1, end of 1756): 21,326 against 21,736. No gain. Coin takes 9 to 10 in 100 of the lost weeks, mostly at the two ends: an owner with 18,000 pounds waits 28 to 70 days before he begins a row of 24 pounds, and the last pound or two take months (project.rs:506 and :807, a third of the purse once a month). Untidy, and it does not decide how many houses there are.
- A joiner on the site who makes the doors himself (facts-site.patch, from 1750, 7-1): end of 1754 21,941 against 20,101, end of 1755 21,476 against 21,454, and no more rooms (23,661 against 24,763).
- Glass counted twice. The facts ask for panes in the part `windows` and again for 0.12 t in every tonne of doors and frames (facts/goods/house.toml:30, against the head of facts/builds/homes.toml). It looks wrong and should be put right, but taking it out (facts-noglass.patch, 5-1 from 1750) gave at the end of 1756 34,266 people against 32,652 and 39,035 rooms against 37,422: 4 to 5 in 100.
- A builder who does not begin because he would wait 647 months for a windmill or 1,200 for bronze: the wear of hired machines is on his list of goods (crates/towns/src/homes.rs:186 `takes`). A plain slip, 23 of 685 asks on planet 7 (1752 to 1754). Mended (`hired`, 7-1, end of 1755): 21,327 against 21,454. No gain.
- Ground that nobody will sell. Not once was that the reason a row was given up. What there is: `no line was found for a new street`, 10 to 14 in 100 of the asks. It is counted under the second cause (`ground`, +17%).
- Hands: 2 to 5 in 100 of the lost weeks.
- The bids for shop rooms that run away (the manager's note of 09:45). All rents here are those of the ware Home in the streets, which only families bid for; shops and works bid for another ware (works/premises.rs:37). Families pay 1.3 to 2.7 pounds a YEAR on planet 5. So the want of rooms is real, and it is smaller than I was told: 1.2 to 3.2 times what a new room has to bring on the mean of the towns, not three to seven.


**numbers**

- IS HOUSING THE LOCK? For the share of people in towns: yes, for the first step. For drawing people out of the fields and into works: no. In no test did fewer people live off the land in a way that held over the lucks, and hands in works went up or down with the luck. Those who fill the new rooms come out of village lanes.
- UPPER BOUND, switch `rooms`: a house that pays stands the same day, in the streets of towns only, everything from nowhere, each street asked monthly. People in the streets with and without: 5-1 end of 1753 80,020 (25.8%) and 29,385 (9.5%); 5-2 end of 1764 110,236 (30.2%) and 36,211 (9.8%); 5-3 end of 1755 91,309 (28.7%) and 30,397 (9.5%); 5-4 end of 1755 100,218 (31.5%) and 28,002 (8.8%); 7-1 end of 1756 62,700 (30.5%) and 21,736 (10.6%). 5-2 in 1764: hands in works 8,244 against 7,071, off the land 41.3% against 36.3%, hungry 154 against 22, deaths 8,187 against 8,166.
- WHERE HOUSES STOP BEING THE LOCK: on planet 7 left alone rents in the streets fell to 0.73 pounds a year against 0.62 that a new room has to bring by 1764, 44 in 100 of the asks from 1758 to 1764 say `does not pay`, and the towns still hold 11.2 in 100. With `often` they come to 15.1 and stay there. Beyond that something else has to pull.
- ALL ORDERS IN THE STREETS, planet 7 luck 1, 1758 to 1764: 859 rows with 17,603 rooms, 6,832 finished (half within 16 months), 9,382 given up, 9,095 of these as too dear before they were begun. Lost weeks by now: doors 15 in 100, sawn timber 13, coin 12, lime 9, nails 6, roof tiles 6, glass 6, slow work 15.
- ALL ORDERS IN THE STREETS, first year: planet 5 luck 1 226 rows with 3,527 rooms, 8 rows finished; planet 7 luck 1 117 rows with 2,303 rooms, 8 finished.
- ON ORDER AT ONE TIME: 10 to 15 in 100 of all rooms in the streets at the start of 1752, 3 to 5 in 1763/64. England on the days of the counts of 1811 to 1831: 0.9 houses in 100 being built, and 1.6 to 1.9 in 100 more houses a year (comparison/reading/houses.md).
- RENT OF A ROOM IN THE STREETS against what a new one has to bring, pounds a year, mean over towns by rooms, planet 5 lucks 1 to 4: start of 1752 1.67/0.61, 1.32/0.66, 1.45/0.58, 1.96/0.61; start of 1757 2.39/1.09, 1.88/1.25, 1.37/0.97, 2.58/1.15; start of 1763 2.73/1.70, 1.98/1.69, 1.31/1.00, 3.59/1.84. Planet 7: 1752 1.39/0.55, 1758 1.29/0.73, 1764 0.73/0.62.
- PLANET 7 HAS MORE ROOMS AND NOT MORE PEOPLE: rooms in the streets 20,894 to 30,665 from 1752 to 1764, people 20,464 to 24,646. Those who are there take more rooms each.
- THE 50 DIARIES: 32 finished after 4 to 38 months, 13 in the middle; 3 given up (doors, no lender, too dear); 15 still open when the run ended. 33 of the 50 are rows of sod houses. Days by cause: doors 25 to 27 in 100, coin 21, glass 12 to 13.
- A run taken up from a kept world without a switch gives the same people in towns, to the head, as the program of last night (`ctl`, 5-1, 1752 to 1754). The price level begins anew at a take-up and cannot be held against the other.


**tools**

- `iso-run rows`, commit a79dd5a6c on look/towns-grow-houses: every row of houses week by week and what it waited for, weighed by rooms, streets and lanes apart; why rows were given up; what every street answered when it was asked; with --follow the diaries, with --towns who has coin for a house. It only reads.
- `iso-run run --rooms`, commit 8bf35b49e on the same branch: with every year the rooms, people and rents in the streets and in the lanes, what became of the rows, and a line for every town. It only reads. The tree checks clean (cargo check -p app); the smoke tests were not run.
- Not committed, in D:/WS/isostate-work/scratch/towns-grow-houses: trials.patch (all switches, applies on 8bf35b49e), facts-site.patch and facts-noglass.patch (plain diffs of the facts), rtab.py and tab.py (with and without, side by side), diary.py (a diary in short), gains.py (rent over cost against growth). The outputs lie in the folders named like the switches and in look/ and basel/. Programs, planets and the target folder are deleted.


**unsure**

- The goods of the first cause come from nowhere. The figure says what the want of them costs the towns, not that a mend can bring it. The one mend without a side door that I tried (joiner on the site) brought nothing, on one luck of planet 7.
- Not every test has four lucks. `goods,in_streets` and `often` have lucks 1 to 4 on planet 5 and luck 1 on planet 7; to the end of 1764 only 5-2 (both) and 7-1 (`often`). `purse` has three runs. `rooms,lanes`, goods for all and glass-and-doors have one or two. `halt`, `coin`, `hired`, `ground` and the joiner on the site have one run each, planet 7 luck 1; the glass counted once has one, planet 5 luck 1. A gain of less than some 5 in 100 cannot be told from luck there.
- `purse` gives about half of what `often` gives. I think because groups of thousands with one purse decide once a year, and goods hold them up as before. I did not follow it.
- Counts of orders cover planet 5 luck 1 for 1750 to 1756 and planet 7 luck 1 for 1750 to 1764. Planet 5 from 1757 on and the other lucks were not counted.
- Whether the runaway rent of shops spoils the middle of the towns for builders. It goes into the price of ground there (crates/towns/src/round.rs, `shops_add`), and 3 to 15 in 100 of the asks on free plots said `does not pay` up to 1756. Read in the code, not tried. The switch `room_shop` of look/pennies would show it.
- Whether that rent keeps shops and works out of towns (part b of the manager's note): not looked at.
- Beyond 1764. The manager's table shows the growth of the country going onto the land from 1762 on (planet 5 luck 4). In my years it did not: to 1764 the additional people lived from trades, in lanes. What turns it round after that I have not seen.
- How builders worked, and what drew a weaver to a town, is from memory.


## look: who-would-come


### There is no room in the streets, because a new house stands where its builder happens to walk and not where a room lets best. Every street and every lane has one day a year of its own (towns/lib.rs:244-259, streets_day). On that day somebody with coin is drawn for this one row (towns/streets.rs:98 turn, :227 builder) and asks only whether a house pays there (:316 best). Nobody asks whether the same house would bring more in the town. There are nine to twelve lanes for each street, so new houses are shared out by the number of rows, and the towns keep their tenth by construction, however many people would come.

**Evidence.** 'iso-run comes' on countries put away (planet 5, luck 1). January 1752: 344 streets with 7,738 houses and 3,252 lanes with 63,688. January 1763: 601 streets with 14,571 and 5,635 lanes with 120,364. Of all rooms added in those eleven years 13 in 100 stand in a street. 'iso-run housing --to 1753 --towns --kinds': by the end of 1752 14,478 houses were finished in the lanes and 1,139 in the streets. The streets were 0.6 in 100 empty. A family paid 1.85 pounds a year for a room there and a new one had to bring 0.62. Heads to a room in the streets fell from 1.01 (1752) to 0.89 (1757), so rooms went up 15 in 100 and people only 4.

**Test.** TRY=WHERE. When a landlord's house in a lane is finished, the same house, paid by the same purse and made of the same goods and hours, stands in a street of the town instead, as long as a room lets there for more than in the lanes by more than the ways to market. No material comes from nowhere. What is given away: nobody checks whether the street has front left, and most of these are sod houses. Begun from each luck's own country of 1 January 1752; the control is the untouched life of that country.

**Effect.** People in towns, share of all, before > after. End of 1757, planet 5, lucks 1 to 4: 10.4 > 21.7, 9.8 > 20.6, 9.4 > 21.0, 8.8 > 22.1; mean 9.6 > 21.4 (t 21.6); heads 31,500 > 70,200. End of 1759, lucks 2 to 4: 9.2 > 22.9. End of 1764, lucks 2, 3, 4: 9.8 > 24.1, 10.0 > 26.0, 8.9 > 22.0. Planet 7, luck 1, end of 1757: 10.7 > 21.0. Growth is fast for five years and then flattens, because rents in the streets have come down to what a new room must bring. Beside it at the end of 1757: off the land 37.5 > 38.1; hands in works 4,330 > 4,321 (fewer in 1759, 5,560 > 5,113; no clear difference by 1763); people 328,400 > 328,700; hungry 189 > 208; deaths 1752 to 1757 41,137 > 40,752.

**What somebody of that time did.** A master mason, publican or widow with some pounds to lay out built where he could let best within a day's ride. He knew what a room fetched by the market place and what it fetched in a hamlet. Rule: whoever has coin for a house looks at every place he can reach on the day he has it, reckons for each the rent less the cost, and builds in the best one; people differ in taste and in what they know. How many build then follows from coin and rents and not from the number of lanes. A family that puts up its own cabin beside its own field is another matter and stays as it is.

**Patch.** D:/WS/isostate-work/scratch/towns-grow-who-would-come/patches/where.patch


### The same want of rooms from the side of those who would come (my first test, a free room at cost for whoever comes). It is the upper bound of the cause above and not a second cause to add to it. If rooms in the streets let for what a new one has to bring, between a quarter and a third of the country would live there. The choice (people/near.rs:129, Choice::in_town) knows only rent, ways to market and carrier. So people with no work in the town would come as readily as those who have it.

**Evidence.** 'iso-run comes', table 'who would live in the streets', by the families' own rule. Planet 5, luck 1, in 100 people. They do: 10.6, 10.2, 10.7 (January 1752, 1757, 1763). By the rule at the rents of the day: 10.4, 15.8, 11.7. At what a new room has to bring: 39.3, 32.1, 25.6. Pay does not hold them back: people whose work is in the town had 1.38 times as much a head as people on the land in 1752 and 1.37 times in 1757 (mean of four lucks), which is what is known of 1750 to 1800. It was 0.98 times in 1763.

**Test.** TRY=ROOMS. Once a week, where a street room lets for more than a new one has to bring and under 3 in 100 are empty, up to 3 in 100 more rooms stand there. These walls come from nowhere and nobody pays for them. That is the side door, so read this as what demand would do and not as growth that could be had.

**Effect.** End of 1756, planet 5, lucks 1, 2, 3 (the fourth was not run): 10.1 > 36.6, 9.3 > 29.6, 9.6 > 27.6; mean 9.7 > 31.2 (t 8.5); heads 31,300 > 101,600. Off the land 39.3 > 38.3; hands in works 3,823 > 4,273; hungry 69 > 75; deaths 33,643 > 32,713. Who came: of all people, sleepers in the streets with work there rose from 5.7 to 9.9 in 100, those whose work is out in the fields from 2.2 to 11.2, those whose work ties them nowhere from 2.0 to 10.3. Four of five newcomers have no work in the town.

**What somebody of that time did.** A mason, clerk or porter with work in the town comes as soon as a room is to be had. A ploughman does not walk out to his field from the market place every morning because a room is cheaper there, and a weaver weighs a garden, a cow on the common, dirt and sickness against company and custom. Rule: the choice between street and lane counts hours to one's own work, garden and common, and what is told of sickness in the town, beside rent and carriage. Without that, mended building fills the towns with sleepers and the count looks right for the wrong reason.

**Patch.** D:/WS/isostate-work/scratch/towns-grow-who-would-come/patches/rooms.patch


### A small one. A place at work that nobody could walk to costs nothing. Hours are offered to the whole market area without a word of where (people/working.rs:138, offer), and the only lanes from which one gets home at night are 0 to 4 in 100 of all. So people work in the town, live too far out and lose no hour. The town pays nobody more, and those who work there bid little more for a room than anybody else (near.rs:129: at a dearer rent they 'go' to those few near lanes, which are full).

**Evidence.** Four lucks. Have their work in the town: 11.1, 10.1, 9.5, 11.4 in 100 people in January 1752 and 14.2, 11.9, 11.1, 13.7 in January 1763. Of all people, those who have it and no room there: 4.1, 4.6, 4.1, 5.0, then 6.5, 6.1, 5.3, 7.2. So the work did come to town, and more than half of the people in it did not. 'iso-run comes', table 'paid for an hour': the same trade is paid 1.00, 1.01 and 1.00 times the usual in the town in 1752, 1757 and 1763 and 1.00 out on the land; there is one wage for a whole market area.

**Test.** TRY=WALK. Whoever works in the town and lives too far out loses the hours of the way from his working day, counts them at the common wage as a cost of living out there, and counts the near lanes only for the rooms they have. Whose lease runs out looks where his work is.

**Effect.** End of 1757, lucks 1 to 4: 10.4 > 10.6, 9.8 > 10.7, 9.4 > 9.7, 8.8 > 9.8; mean 9.6 > 10.2 (+0.6, t 2.8, just short of what the project counts as more than luck). Off the land 37.5 > 38.0, works 4,330 > 4,126, hungry 189 > 246, deaths 41,137 > 41,251. On top of WHERE it adds nothing: luck 1, end of 1759, 23.4, beside 22.9 at the end of 1758 without it.

**What somebody of that time did.** Somebody with work eight kilometres off walked three or four hours a day, or took a bed in the town for the week and went home on Saturday. Either cost him something, so he asked more for work in the town and gave more for a room near it. Rule: an hour of work is offered at a place, and whoever lives elsewhere counts the way or a bed. It makes no town grow while there are no rooms, but it decides who gets the rooms and lets a wage in towns come about.

**Patch.** D:/WS/isostate-work/scratch/towns-grow-who-would-come/patches/walk.patch


**not_a_cause**

- FAMILIES COMPARE A YEAR'S LIVING AND NOT AN HOUR'S PAY (TRY=YEAR, patches/year.patch: trades and other towns are judged by what homes that live by them really have). People in towns at the end of 1757, four lucks: 9.6 > 9.5 (t -0.4). No cause of towns that do not grow.
- But the same test shows WHY PEOPLE LEAVE THE LAND: off the land at the end of 1757 goes from 37.5 to 46.4 in 100 (each luck +8.2, +10.7, +7.3, +9.1; t 12). Farming is said to bring about half of what it really brings (0.55, 0.65 and 0.52 of it in 1752, 1757 and 1763, four lucks; a farmhand's trade 0.63, 0.51 and 0.38 in luck 1), because people/working.rs:372 on takes only what comes home from the field and multiplies it by the chance of finding free ground. So much of the fall of those who live off the land is wrong news and no gain in farming. In luck 1 farms asked in vain for 304,000 hours of farmhands a day in January 1763, beside 430,000 at work (59,700 in luck 3).
- THE YOUNG GO ALONE: they do already (people/life.rs, leave_home: about nineteen years old, one by one, joining others of their trade and age). They take no lodging, so I tried more than that: two to a room for everybody who works in the town (TRY=CROWD, patches/crowd-lodge.patch). Luck 1 to the end of 1755: 9.8 > 9.9; luck 3 to the end of 1754: 9.7 > 10.3. Two lucks and three to four years only. Single lodgers alone (TRY=LODGE, same patch) were written and not run.
- Pay in towns that is too low: no. A head whose work is in the town has 12.6 pounds beside 9.1 on the land (January 1752), 30.9 beside 22.5 (1757), 34.8 beside 35.5 (1763), mean of four lucks. By hire the same trade is paid the same in both.
- Farmhands who move into houses of their own in the streets (people/rooms.rs:121, into_his_own does not ask where their work is). It is a fault: some 2 in 100 of all people sleep in the streets that way. With it set right (TRY=HOME, patches/home-and-where.patch) people in towns at the end of 1756 were 9.3 instead of 10.1 (luck 1) and 9.5 instead of 9.6 (luck 3), and no more of those who work there had a room.
- The run of shop rents in the manager's note of 09:45: it changes nothing here. All rents I give are those of rooms to live in (wares 'home' and 'lane'), and the figures by the month come from the leases of families alone: 0.136, 0.205 and 0.207 pounds a month in the streets and 0.080, 0.144 and 0.105 in the lanes in January 1752, 1757 and 1763. Shops held 1,124, 1,091 and 165 of 32,000 to 41,000 street rooms. Whether that rent keeps works out of towns I did not look at.
- Goods made for so few that no village could keep a hand busy with them, though their makers are counted as free to live anywhere (near.rs, 'rare' goes by the name of the trade and not by the good): 25, 19 and 22 in 100 of all hours at benches and in small shops (luck 1, 1752, 1757, 1763). Set right by hand (TRY=WARES, patches/wares.patch) for seven months of 1757, luck 1, those with work in the town go from 11.8 to 14.4 in 100 and people in towns from 10.3 to 10.4. Without rooms it moves nobody; with rooms it was not tried.


**numbers**

- Base lives, planet 5, lucks 1 to 4, before.exe (1e6d2783e). People in towns, in 100: end of 1750 10.6, 10.1, 9.9, 10.4; end of 1757 10.4, 9.8, 9.4, 8.8; end of 1764 (luck 1: of 1763) 10.4, 9.8, 10.0, 8.9. Off the land, end of 1750 > 1759: 48 > 35, 50 > 38, 50 > 38, 49 > 33. Hands in works 1750 > 1763: 3,400 > 10,000, 3,500 > 7,200, 3,600 > 8,200, 3,500 > 8,100. Thirteen people in a hundred left the land in nine years and none of that shows in the towns.
- Who sleeps in the streets, in 100 of all people, January 1757, mean of four lucks: with work in the town 5.6, with work out on the land 2.1, with work anywhere 2.0. With WHERE: 8.6, 6.1, 5.8. With ROOMS (three lucks): 9.9, 11.2, 10.3. Only about a quarter of those whom WHERE brings have work in the town, so after the rooms the next limit is work that is only in a town.
- A head has in a year, pounds, mean of four lucks (January 1752, 1757, 1763): on the land 9.1, 22.5, 35.5; by a trade or an office 11.2, 25.9, 28.9 (1.23, 1.15 and 0.81 of the land). Rent takes 7.5, 6.4 and 4.7 in 100 of a tradesman's income. Idle hours: 2, 6, 6 in 100 on the land and 8, 8, 6 in trades.
- Twenty families by hand in January 1752, 1757 and 1763 (what they have, what a street room would cost them more or less, what their own trade is said to bring and really brings in the best other town, the journey, how many go): scratch/towns-grow-who-would-come/twenty.txt. In 1752 seventeen of the twenty would have paid 0.04 to 5.58 pounds a year more in the streets of their own town, and none would have earned a penny more by it.
- What is said of a trade in a town beside what its homes there really have: rank correlation 0.61, 0.57 and 0.42 over 107, 139 and 141 pairs of town and trade (luck 1; 1752, 1757, 1763).
- A room in the streets beside what a new one has to bring, pounds a year, weighed by rooms, luck 1 (asked today, not leases): 1.68 and 0.61 (January 1752), about 2.20 and 1.09 (1757), about 2.81 and 1.70 (1763). In 1763 two of the seven towns, Eelbridge and Highfork, no longer paid for building (0.96 beside 1.27; 2.29 beside 2.21).
- Homes with a house of their own: 45, 65 and 72 in 100 of all people in 1752, 1757 and 1763 (luck 1); of those in trades 23, 42 and 54. Of those who work in the town and have no room there 32, 50 and 60 in 100 own a house somewhere else, and whoever owns one rents nothing beside it (people/rooms.rs).
- Hired hours a day in towns, luck 1, January 1752 > 1757 > 1763: works with a gate 9,500 > 18,600 > 49,900; building 39,300 > 24,000 > 22,400; merchants 16,700 > 16,000 > 20,200; households 12,300 > 11,600 > 15,600; small works 1,600 > 1,300 > 1,900.
- For the manager's question of 11:00, who the additional people are, 1752 to 1763, mean of four lucks: 54,700 more in all; living from a business of their own +36,700 (2,300 > 39,000), trades +20,600, savings +5,700, property +3,000, offices +2,700, land -13,900. Hours of work a day by people in trades and offices stood still: 425,000 > 446,000 > 439,000 at benches and for hire, while people grew by 18 in 100; benches of people on the land doubled (38,700 > 75,600). Rooms do not set that ceiling: with WHERE and ROOMS the number off the land did not change.
- Take-up lives: the price level in vitals.csv begins at 100 again on the day of taking up, so it must not be held against the base. Another investigator's control (towns-grow-houses/ctl, luck 1) shows that taking up without a trial gives the same people in towns as the base in 1752 to 1754.


**tools**

- iso-run comes (crates/app/src/alone/comes.rs, crates/people/src/weighs.rs; branch look/towns-grow-who-would-come, commits 068e63768, 17e2635e2, 0a358eeb2, 9cd087b18, feaeb409b). It lives a region to a day or takes one up, and says by what people live, where they work and sleep, what a home has from what and how many of its hours are asked for; what an hour is paid in the town and on its land; who would live in the streets at the rents of the day and at cost; streets and lanes; goods too rare for a village. --families N shows what N kinds of family weigh, --sheet FILE writes every group for other programs. It decides nothing and asks the rules of moving, learning and near; for that moving::best gives its sum away in a function of its own, meant to be the same sum. No smoke test, and tools/alike.sh was not run: do that before it goes to main.
- Scripts in D:/WS/isostate-work/scratch/towns-grow-who-would-come: whoinside.py (sleepers in the streets by where their work is), twenty.py, said.py, bytown.py and owners.py read those sheets; cmp.py NAME PLANET YEAR holds a trial against the base over the lucks; queue.py lives jobs.txt four at a time. Sheets and vitals of all lives are in base/ and runs/; the countries put away, the planets and the programs are deleted.
- Patches in scratch/towns-grow-who-would-come/patches: where, rooms, walk, year, crowd-lodge, wares, home-and-where. Each was checked with git apply --check against the head of my branch and is switched on by the variable TRY (for example TRY=WHERE). They were built and lived together in one program (all-trials-final.patch) with the others switched off, not each by itself.


**unsure**

- Why the towns level off at 22 to 26 in 100 with WHERE. In the one country I looked at (luck 2, January 1763) rents in five of eight towns had fallen to or under what a new room must bring, and 10.6 of 24.1 sleepers had work there. That work in the town is the next limit is my reading and not proven.
- WHERE puts mostly sod houses into streets and asks neither for front nor for what ground costs there. A real builder in a street pays for the plot and wants doors and glass, so honest growth will be slower than in the test. The investigator of the houses has trials of his own on that.
- The want of rooms was tested on planet 7 with one luck and to the end of 1757 only; all other tests are on planet 5. ROOMS had three lucks, CROWD and HOME two. WHERE to 1764 has lucks 2 to 4; luck 1 was stopped after 1758.
- I did not live beyond 1764, so I cannot say what WHERE does in the years after 1762, when by the manager's figures the growth of the country goes back to the land. In my lives a head on the land has more than one in a trade by January 1763, which fits that turn.
- The mean living of a trade counts everybody in it, the old hands and the masters too. A newcomer may do worse, so 'said is half of what they have' overstates how wrong a young person is. The test YEAR has the same weakness.
- Why 37,000 people live from a business of their own by 1763 (2,300 in 1752) I did not follow. They are most of the growth of the country in my lives, and the silver of these years is a suspicion only.
- Deaths in towns, garden, common and fuel are not in the choice between street and lane. That they would hold people in the villages is what I expect from life; no run tried it. England's 21 in 100 in towns about 1750 and 27 in 1800 are from memory; comparison/ has only the note beside IN_TOWNS in towns/given.rs.
