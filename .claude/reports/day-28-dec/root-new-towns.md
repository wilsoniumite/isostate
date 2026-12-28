# Why new towns starve beside full barns

28 December 2026. Written by one reader and corrected by a second, who tried to refute it. What he overturned stands under "What the first page had wrong". State looked at: `merge-1` as it was in the night (1e6d2783e), and at the end `main` of the afternoon (213d45692). Branch `look/new-towns` (switches, off by default) and `look/new-towns-on-main` (the same on main), copy `D:/WS/isostate-work/copies/look-new-towns`. Nothing of it is merged. Scripts and lives of the second reader: `D:/WS/isostate-work/scratch/new-towns/sk`; those of the first one folder up.

A country is written planet-luck: 5-4 is planet 5 with luck 4, c-1 is the cool country (planet 5 at 48,-20) with luck 1. All lives are `--quick --cut 120,160 --before 0` (the cool country `--region 48,-20,120,160`). Hunger is counted in months: one hungry person for one month.

## The answer

**Three things stand one behind the other, and two of them can be mended.**

1. **A new market is given people who do not live there.** When a village gets a market, `people/along.rs` (`districts`) cuts every group of the old town in two by the hands that the fields of that land ask for (`Board::live`, which `towns/today.rs`, `who_lives_where`, spreads in the same way). It does not look where anybody has his room. Far from the old market hardly anybody lives beside those fields: in 11 of the 15 foundings below only 7 to 39 in 100 of those people were counted in the lanes and on the farms there. Swallowheath (5-5) was given 18,298 people on land with 2,106 people and 1,548 rooms.
2. **A bid for a room has no worth of its own.** Those people keep their rooms in the lanes of the old town until the leases run out, and then all of them look for a room in the lanes of the new one. `people/rooms.rs`, `look_in`, bids up to 1.97 times what the last room went for, for as much as half of a family's income, and never asks what a room of one's own would cost, though a turf house of one room takes 382 hours. So the price climbs from market day to market day. In Swallowheath a room went for 0.2 to 1.5 pounds a month in 1752 and for 329 in September 1754, where the older towns pay 0.07.
3. **The landlords live in the old town, so that coin is gone.** From November 1754 to September 1755 the families of Swallowheath paid 5,600 to 8,000 pounds a month to landlords elsewhere and had 2,500 to 4,800 in wages. When the families have no coin the farms sell nothing, hire nobody and leave the fields undone, and people go hungry while bread costs half of what it would cost to bring it and is carted out.

**The proof is the same founding lived again with one thing changed.** The worlds were put away before the founding and taken up again.

* **People go along by the count of those who live there** (`TRIAL_COUNT=2`): the same markets are founded, nearly all on the same day. Hunger in new towns from 1752 to 1756 fell from 656,000 to 129,000 months over nine countries and was smaller in each of the nine. In the ten crowded towns it fell from 481,000 to 13,000.
* **Nobody bids more for a room in a lane than one of his own would cost him** (`TRIAL_RENT=1`), and nothing else: on planets 5 and 7 hunger in new towns fell from 131,600 months to 60, with all those people still there. In the cool country it fell from 525,000 to 363,000: much smaller in c-2 and c-5, about a third smaller in c-1 and c-6, and no smaller in c-3 and c-4.

**So the count is the first cause, and the bid is what kills on planets 5 and 7.** In the cool country corn is scarce for everybody (0.44 to 0.50 million kilocalories reaped a head and year, about 0.2 from beasts, where a body needs some 0.6 and seed and waste come off), and there a crowd without fields of its own starves by dear bread too.

**I would build the bid first.** It undoes what the count does on planets 5 and 7 and leaves the towns whole: at the end of 1756 the three that starved there have 45,300 people instead of 33,200. With the count they have 11,700, and next to no rooms in streets of their own (2 to 25, against 99 to 701 with the bid). Stella wants towns that grow and new ones that come up. The count comes second, for the cool country.

**A second kind of starving new town is not explained.** Brandbury (c-1) and Hildholt (c-6) had their people and their rooms (87 and 82 in 100 counted there) and starve with the count as without it. See below.

## Every founding that was followed

As it is, with the count, with the bid. Hungry of 1,000 people from the founding to the end of 1756, and people at that end (`python each.py`).

| Country, town | founded | the board has there | counted there | people who came | as it is | with the count | with the bid |
|---|---|---|---|---|---|---|---|
| 5-4 Figcroft | Apr 1752 | 13,931 | 928 (7 %) | 16,587 | 32 / 13,296 | 1 / 4,035 | 0 / 16,106 |
| 5-5 Swallowheath | Aug 1752 | 14,836 | 2,106 (14 %) | 18,298 | 90 / 10,458 | 0 / 3,859 | 0 / 18,885 |
| 7-2 Willowmere | Oct 1751 | 9,181 | 1,043 (11 %) | 11,459 | 38 / 9,456 | 0 / 3,781 | 0 / 10,301 |
| 7-6 Stenmoor | Jan 1752 | 4,323 | 319 (7 %) | 5,400 | 0 / 8,277 | not lived | 0 / 8,221 |
| c-1 Windfell | Mar 1752 | 5,993 | 619 (10 %) | 7,190 | 95 / 4,633 | 20 / 2,356 | 146 / 5,079 |
| c-2 Stonyheath | Jun 1753 | 5,408 | 1,420 (26 %) | 6,621 | 38 / 3,512 | 1 / 826 | 2 / 6,909 |
| c-3 Beronwood | Jan 1754 | 4,085 | 527 (13 %) | 5,085 | 273 / 2,813 | 46 / 1,609 | 232 / 5,784 |
| c-4 Iceridge | Sep 1753 | 17,004 | 6,607 (39 %) | 20,933 | 135 / 17,614 | 16 / 10,098 | 148 / 17,392 |
| c-5 Greyham | Mar 1754 | 2,763 | 278 (10 %) | 3,284 | 144 / 3,644 | 0 / 1,793 | 10 / 4,834 |
| c-5 Pinelinn | Oct 1754 | 9,026 | 1,051 (12 %) | 11,067 | 310 / 6,411 | 0 / 3,097 | 49 / 13,414 |
| c-6 Stonyfell | Mar 1753 | 6,343 | 562 (9 %) | 7,624 | 196 / 4,481 | 2 / 3,191 | 99 / 9,187 |
| *c-1 Brandbury* | Apr 1752 | 9,598 | 8,398 (87 %) | 11,828 | 106 / 9,879 | 51 / 10,505 | 35 / 12,194 |
| *c-6 Hildholt* | Nov 1752 | 10,726 | 8,782 (82 %) | 13,002 | 188 / 7,921 | 203 / 7,855 | not founded |
| c-5 Fairmoor | Jul 1752 | 49,698 | 36,734 (74 %) | 57,637 | 10 / 49,440 | 1 / 40,408 | 0 / 50,697 |
| c-4 Halmere | May 1756 | 7,622 (Aug) | 5,592 (73 %) | 8,646 | 1 / 9,321 | 8 / 7,331 | 6 / 9,130 |

* **Crowding goes with hunger, and not by itself.** Ten of the eleven crowded ones starved. Stenmoor did not, with 150 rooms for 5,400 people, and neither did Stillfield (5-3, 1751; 10,008 people, 0.09 rooms a head).
* Greyham, Pinelinn and Halmere began some months earlier or later in the lives with the count, and with the bid nearly all began some weeks apart, since the bid works from the first day of the kept world.
* More came than the board has there: beside those sent by the hands of the fields, half of the smiths, bakers and carters whose customers go move after them (`FOLLOWS_CUSTOM`, 0.5). The count takes that part by the board's figure still.
* **How much of this is luck.** The same founding with one coin moved in the first days: Beronwood 43,600 and 55,500 months, Iceridge 107,900 and 111,600, Brandbury to the end of 1754 63,000 and 51,700. So a quarter more or less says nothing. The older towns of c-3 had 13,900 and 27,500, those of c-4 523,600 and 597,900.

## How much of all hunger it is

A town counts as young if it was founded in the game and is under five years old. Months of hunger from January 1752 to December 1760, in thousands (`iso-run months`, added up by `young.py base`).

| Country | luck | all | in young towns | share | worst young town |
|---|---|---|---|---|---|
| planet 5 | 1 | 20.9 | 0.6 | 3 % | Longcote |
| | 2 | 17.0 | 0.6 | 4 % | Wulfbury |
| | 3 | 4.5 | 0.1 | 1 % | Stillfield |
| | 4 | 39.5 | 27.6 | 70 % | Figcroft, 1752 |
| planet 7 | 1 | 2.2 | 0.3 | 13 % | Garholt |
| | 2 | 27.9 | 24.1 | 86 % | Willowmere, 1751 |
| | 4 | 5.7 | 0.0 | 0 % | |
| | 5 | 3.1 | 0.0 | 0 % | none was founded |
| cool country | 1 | 177.0 | 91.6 | 52 % | Brandbury and Windfell, 1752 |
| | 2 | 109.5 | 19.3 | 18 % | Stonyheath, 1753 |
| | 3 | 204.5 | 56.2 | 27 % | Beronwood, 1754 |
| | 4 | 836.4 | 115.2 | 14 % | Iceridge, 1753 |

* Planet 5: 35 in 100 of all hunger, in towns that have 6 in 100 of the people. Planet 7: 63 in 100, with 3 in 100 of the people. Cool country: 21 in 100, with 3 in 100 of the people. Most of the hunger there is in old towns and has other causes.
* Three lucks more, only to the end of 1756: 5-5 has 88,100 months, 79,800 of them in Swallowheath; c-5 has 141,800 and 130,900 in young towns; c-6 has 498,200 and 140,600.
* Luck 3 of planet 7 cannot be lived: the program stops (see *Also seen*). Luck 5 stands in for it.

## One town from its founding: Swallowheath

5-5, the town that the second reader of `own_country` had seen. `python chain.py base 5-5 Swallowheath` (in `sk`), from `iso-run months --flows`.

| | lane room, pounds a month | rents paid to other towns, pounds in the month | wages had | coin of all families | purse of the farms | hours hired a day | hungry | bread here / if brought, pounds a million kcal |
|---|---|---|---|---|---|---|---|---|
| Aug 1752 | 1.43 | 968 | 1,820 | 33,955 | 7,496 | 4,721 | 0 | 0.27 / 1.18 |
| Aug 1753 | 0.90 | 1,677 | 5,163 | 17,557 | 4,192 | 2,302 | 0 | 0.65 / 1.40 |
| Jul 1754 | 73.74 | 2,396 | 7,146 | 12,766 | 1,700 | 0 | 0 | 0.90 / 1.71 |
| Sep 1754 | 329.01 | 6,524 | 6,894 | 8,218 | 181 | 1,491 | 0 | 1.16 / 1.29 |
| Nov 1754 | 53.35 | 7,984 | 4,806 | 2,300 | 489 | 6,747 | 1,046 | 0.96 / 2.11 |
| Mar 1755 | 20.90 | 6,340 | 2,753 | 408 | 27 | 1,832 | 2,811 | 1.00 / 1.97 |
| Jul 1755 | 13.57 | 7,284 | 3,479 | 1,499 | 516 | 2,541 | 5,913 | 1.16 / 2.44 |
| Sep 1755 | 21.28 | 6,547 | 2,793 | 1,322 | 260 | 0 | 4,716 | 0.78 / 2.17 |

1. **The founding.** 8 August 1752. The fields ask for 2,312 hands, the board has 14,836 heads there, 1,312 were counted in the lanes and 794 on the farms. 18,298 came. They brought 1.86 pounds a head, where the older towns had 2.45 that month with their landlords and 2.28 without.
2. **Two quiet years.** They live on in the lanes of the old towns, on leases at the old rents.
3. **The leases run out.** From the summer of 1754 some 80 to 470 rooms are let each month to a crowd that has no other. The bid goes from the last price upward, so it reaches 329 pounds.
4. **Rents pass wages** from October 1754 on, and stay above them for two years. The landlords are in the old towns.
5. **The purse of the farms goes with it.** They sell to those families. The part of the field work that got done fell from 0.84 (September 1754) to 0.25 (May 1755).
6. **5,913 of 16,253 are hungry** in July 1755, beside bread at half of what bringing it would cost. No merchant can earn anything by coming: they carry 1 to 8 days' food of the town out each month. The land had borne enough, 0.66 million kilocalories reaped and 0.47 from beasts for each head from September 1754 to September 1755.
7. **Hardly anybody leaves:** 59 in July 1755, 73 in September, of 16,000. Whoever takes to the road looks for a town where an hour's pay buys more bread than at home (`people/moving.rs`, `where_bread_is`). It asks what an hour is paid and not whether anybody hires, so a town with cheap bread and no work looks as good as any. This was read in the code and not tried.

**With the bid bounded, the same town** paid 370 to 1,370 pounds a month to landlords elsewhere, had a lane room at 0.06 to 0.55 pounds, next to nobody hungry in any year, 18,885 people at the end of 1756, and 5,800 rooms in its streets, lanes and farmhouses together (3,000 as it is).

Willowmere (7-2) and Figcroft (5-4) went the same way. In Willowmere 1,800 to 4,500 pounds a month left in rents from August 1753 to September 1754, and 1,000 to 2,750 came in as wages. On `main` of the afternoon Cypresscote (5-4) goes the same way too.

## The cool country

On planets 5 and 7 bread was cheaper than bringing it would have made it in 9 of 10 hungry months of new towns. In the cool country that is so in 44 in 100, and in 33 in 100 bread cost more than one and a half times as much as if it were brought. Merchants do bring there, some 14 days' food a month where people are hungry. So coin is only half of the matter, and what helps is fewer mouths to the land: Iceridge had 3.8 hectares a head as it is and 7.2 with the count, Beronwood 4.7 and 14.3. In Beronwood bread cost 5.6 to 12.5 pounds from March to August 1755 where bringing it would have made it 4.1 to 5.3, and 1.5 to 9.5 days' food a month came. Why no more came I did not follow.

## The second kind: Brandbury and Hildholt

They had their rooms, a lane room cost 0.01 to 0.08 pounds, and few were sent there wrongly. The farms of Brandbury had 3,976 pounds at the end of the first month and 90 two months later, those of Hildholt 14,312 and 83 after six months. From then on they hired a fraction of what they needed.

* Brandbury bought beasts for 13,700 pounds (4,900 in coin) beside 18,700 of wages in its first eight months. Hildholt paid 5,400 for the first quarter's rent of its fields, 5,400 for goods and 13,800 in wages from December to March, and sold for 9,600.
* **No single one of these is the cause.** In Brandbury itself, founded on the same day: beasts and machines only out of what the wages leave (`TRIAL_STOCK=1`) 63,300 to 76,400 months. No rent for the fields at all (`TRIAL_LORDS=1`) 46,500. The count and the beasts together 37,800, the count alone 30,000, and the bid alone 24,500 (founded seven weeks earlier there). One coin moved makes a sixth of difference, so the beasts did not help, no rent for the fields helped a little, and the count and the bid halve it and do not cure it.
* What they have in common is that wages, rent and beasts of the first months come to far more than the farms sell (30,500 pounds against some 24,000 in Brandbury in eight months), on a purse that is a share of the old farms' purse by land. Why old farms do not run dry in the same way is the next question.

## What was tried

From the same kept world, so the same markets begin (`python sk.py NAME`). Thousand months of hunger from 1752, or from the first day of the world, to the end of 1756.

| Trial | Countries | New towns | of 1,000 | New towns at the end, people in them | Old towns | People counted in the streets of all towns |
|---|---|---|---|---|---|---|
| **The count at a founding** (`TRIAL_COUNT=2`) | 5-4 5-5 7-2 c-1 to c-6 | 656 to **129** | 73 to 24 | 17 to 16, 209,000 to 147,000 | 959 to 1,006 | +1 % |
| Each group by its own rooms (`TRIAL_COUNT=3`) | 5-5 c-1 c-4 | 279 to 49 | 105 to 46 | 5 to 5, 52,000 to 28,000 | 561 to 831 | -1 % |
| **The bid** (`TRIAL_RENT=1`) | the nine and 7-6 | 656 to **363** | 69 to 37 | 18 to 17, 217,000 to 199,000 | 960 to 1,028 | +14 %, see below |
| of these, planets 5 and 7 | 5-4 5-5 7-2 7-6 | 131.6 to **0.06** | 46 to 0 | 4 to 4, 41,000 to 54,000 | 15 to 20 | +18 % |
| Both | c-1 c-3 c-4 | 243 to 50 | 125 to 36 | 6 to 5, 49,000 to 34,000 | 566 to 783 | +11 % |
| No rent for the fields of a new town (`TRIAL_LORDS=1`, only to see) | c-1 to c-4 | 253 to 210 | 100 to 76 | 9 to 7 | 576 to 695 | 0 % |
| Beasts out of what wages leave (`TRIAL_STOCK=1`) | c-1 | 92 to 122 | 102 to 145 | 2 to 2 | 29 to 29 | -2 % |

**The goals beside it** (`goals_sk.py`, mean of the last two years that both have, eight countries for the count and nine for the bid):

* The count: ploughland the same, ideas the same, hands in works -1 in 100, investment +5, living off the land the same, deaths -9.
* The bid: ploughland the same, ideas the same, hands in works +3 in 100, living off the land 43.4 to 43.1, deaths -5. Investment falls from 5.3 to 4.6 in 100 of what is made, most likely because lanes let for less.
* **The 14 in 100 more people in the streets are no growth.** The streets have as many rooms as before (-1 to +2 in 100 in four countries, +8 in 7-2, end of 1756), and in 7-2 most of the gain was there within the first year. Who lives in a street is reckoned from the part of a group's rooms that are there, and with the bid people rent fewer rooms in lanes. Nobody should count it as a gain for Stella's towns.
* **The bid as I tried it also lowers rents in old lanes**, from 0.07 or 0.08 pounds a month to 0.044 to 0.048, and 2 to 3 in 100 fewer lane rooms stand at the end of 1756. That was not meant.

## What the first page had wrong

* **"Fewer markets, and I found no change that keeps them."** That came from a second switch (`TRIAL_LIVES=2`), by which markets are also *founded* by the count: 3 new towns for 9. In two of its five countries nothing was founded at all, so part of its proof was that a town that does not exist does not starve. The count at the founding alone keeps every one of them and cures as well.
* **"Rents have no upper bound: a fault of its own, beside the question."** It is the link that kills on planets 5 and 7, and mended alone it is enough there.
* **"The second cause is that farms spend the harvest wages on beasts, and that is what starved Brandbury."** The very town starves as much or more without it. The gain that the first page saw came from other foundings.
* **"Rent of fields is not it"** was right, though the first page had looked at one town only. In Beronwood, Windfell and Stonyheath that rent took 38 to 50 in 100 of what the farms sold in their first year, and in Beronwood the first quarter (5,491 pounds) emptied the purse on one day. But without any such rent three of the four countries starved as before.
* **"Older towns of the cool country had more hunger with all three mends."** One coin moved does half of that by itself.
* **Families give up to half of their income for a room**: or a twelfth of all their coin in a month, if that is more (`rooms.rs`, `month`). So savings go as well.

## On `main` of the afternoon

The files of both mends are the same there but for a few lines; engines, new ground and silver came in between. The matter is still there, and so is what helps. Months of hunger in new towns from January 1752 to December 1755, in thousands (`python sk.py mcnt mrent --to 1755 --towns`, program `sk2.exe`).

| Country | town: the board has, counted there | as it is | with the count | with the bid |
|---|---|---|---|---|
| 5-4 | Cypresscote, June 1751: 20,769 and 2,777 | 62.3 | 0.0 | 0.1 |
| 5-5 | Larkbury, 1751: not counted | 0.1 | not lived | not lived |
| 7-2 | Hollowholt, April 1752: 9,087 and 822 | 0.4 | not lived | 0.1 |
| c-1 | Fairham, November 1751: 8,284 and 661; Wolfworth, August 1752 | 131.2 | 17.9 | 97.8 |
| c-6 | Redworth, June 1753: 5,451 and 357; Oldlinn, 1754 | 45.5 | 0.8 | not lived |

* Cypresscote is Swallowheath once more (`python chain.py mbase 5-4 Cypresscote`): lane rooms at 12 to 98 pounds from March 1753 on, 3,000 to 6,600 pounds a month in rents to other towns beside 700 to 2,400 in wages, 6,813 of 17,568 people hungry in September 1754 with bread at 0.43 pounds, where bringing it would have made it 0.99. At the end of 1755 it has 14,770 people as it is, 20,464 with the bid and 4,456 with the count.
* In Larkbury and Hollowholt nobody starves on `main`. The crowd is there (822 of 9,087), and so are single dear rooms (118 pounds in July 1754), but rents passed wages in one month only.
* The goals hold there too: hands in works +3 in 100 with either, ideas the same, ploughland -2 in 100 with either (three lives each, one luck to a country, so no proof of anything small).

## Brief for a builder

**What you mend.** People who are told on paper that they live near a new market bid against one another for the few rooms there until neither they nor the farms have a coin. Read first: `people/rooms.rs` (`look_in`), `people/roofs.rs` (`a_room`, `week`), `people/along.rs` (whole), the treaties `towns-and-houses.md` 58 and 259 and `people-and-homes.md` 136 and 240. All of it is as it was in the night on `main` of 28 December.

**Piece 1, the bid. Lane B, some ten lines. Do it first and by itself.**

* The rule: *nobody gives more for a room than one of his own would cost him.* Founders and farmers judge what they buy in the same way.
* `look_in` works out four steps from `rents[place] * rung`, and `rents` is the last price. Take the lesser of that and what a room costs him a year that he puts up himself: `a_room` over `Board::cabins` of his town, a twelfth of it, with `CABINS_ARE_WORSE` on top, since a rented room is the better one. That is `own_room` and `most` on the branch (`--given TRIAL_RENT=1`).
* Whoever gets no room at that price builds. `roofs.rs`, `week` does that already for whoever lacks one.
* **Look at one thing in it:** `a_room` counts his hours at `g.own.hour`, what an hour is worth to him today. For somebody without work that is next to nothing, and I take that to be why rents in old lanes fall by 30 to 40 in 100. The hours of a room that somebody else built are paid at the wage. Try the common wage of the town in its place: the bid at Swallowheath has to come down from 300 pounds to one, and not from 0.08 to 0.05.
* Rooms in the streets are left alone in the trial. A room in a street of Longcote let for 4,608 pounds a year in another reader's runs, and shop rooms run away for the same reason (`root-pennies.md`, a bid that begins from the last bid). If one rule can serve all three, better.

**Piece 2, the count. Lane B, after piece 1 is in, and weighed against it.**

* The rule: *whoever has his room on a piece of land lives there, and goes along when it gets a market.* `along.rs`, `districts`: at a founding the part that goes is the people counted there (`VillageLine::everybody` of the villages on those tracts) of all country people of the old town, for farm people as for smiths. The shares by hands (`farms`, `others`) go. On the branch: `--given TRIAL_COUNT=2`.
* The exact form is `TRIAL_COUNT=3`: each group goes by the rooms that it has there itself, by its leases, its houses and its part of the farmhouses. It needs no count of villages and could carry landlords and masters too. Three lives only, as good against hunger, and towns still smaller.
* Leave alone how markets are *founded* (`who_lives_where` as read by `ground.rs`, `draws`). To found by the same count cuts them to a third and cures nothing more.
* **Weigh it against Stella's goal.** New towns then begin with a third of the people, their fields go short of hands (0.44 of the work done in Figcroft instead of 0.77), and hardly a room stands in their streets. It is worth that only where the bid does not cure. So decide it by the cool country, eight lucks.

**Do not build:** beasts out of what wages leave (`fields/sell.rs`), owners who come along, or founding by the count. None of them has been shown to cure a town.

**How to measure.** Take up a world that was put away before the founding, or you compare towns that are not the same:

* `iso-run run ... --to 1752 --keep-at 1752 --out F.csv`, then `iso-run months ... --take-up F-1752.world --given SWITCH --to 1757 --out G.csv --flows G.flows`. `months` is on the branch, and writes the counts of the goals beside it. With `--luck 2` one coin is moved, which shows what is luck.
* `sk.py`, `each.py`, `chain.py`, `goals_sk.py` in `D:/WS/isostate-work/scratch/new-towns/sk`. Kept worlds lie in `sk/worlds` (state of the night) and `sk/worldsm` (main of the afternoon).
* What should come out: on planets 5 and 7 no hunger in new towns, the median lane room there under one pound, as many foundings as before, and as many people in the new towns. Judge the size of a town by rooms in its streets and not by `streets` or `in_towns`, which move with how many rooms people rent elsewhere.

**What it could break.** Piece 1: landlords of lanes earn less, so fewer lanes are built, and investment fell from 5.3 to 4.6 in 100. In c-4 the older towns had 701,000 and 702,000 months in the two lives with the bid, against 524,000 and 598,000 without: that is no proof, but look there. Piece 2: see above.

## Not known

* Brandbury and Hildholt.
* Why merchants bring no more to Beronwood, where bread cost up to nearly three times as much as if it were brought.
* What either mend does after 1756, but for one life with the bid: 7-2 to the end of 1760. No new town starved in it, 92,800 hectares lay under the plough where there were 89,200, and people were as many (`sk/lives/rentL`).
* Torhaven in 1990 was not followed.
* No smoke tests were run.

## Also seen

* **The program of the night stops twice for a purse that holds less than nothing.** 7-3 on 31 January 1753 (`Project(1022)`, by one millionth of a pound), `iso-run run --quick --number 7 --cut 120,160 --before 0 --luck 3 --to 1754`. And c-1 on 30 September 1755 when taken up from 1752 with one coin moved (`Merchant(734)`, by 0.008 pounds; `sk/lives/base/c-1.2.txt`).
* **What the farms hope a field will leave goes to thousands of pounds a hectare in c-3** (Beronwood 25,777, Darkworth up to 1.2 million, Longstead 12.5 million; column `rent` of `iso-run months`), while it is 1 to 2 elsewhere. A tenant whose purse is empty is let off down to that figure (`fields/owners.rs`, `leaves_m2`), so there nobody is ever let off. Some price has run away; I did not look which.
* `where_bread_is` asks what an hour is paid and not whether there is an hour to be had.
* Merchants who follow a new market bring shelves for what they sell there and none for what they could buy there (`trade/stalls.rs`, `follow`).
