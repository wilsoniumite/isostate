# Why new towns starve beside full barns

Investigation of 28 December 2026, branch `look/new-towns` (copy `D:/WS/isostate-work/copies/look-new-towns`), standing on `merge-1` (1e6d2783e). Nothing of it is merged.

## The answer

**A new market is given its people by one count and their houses by another.** When a village is raised to a market, the program asks how many people live on each piece of land round it. It does not count them. It takes all country people of the old town, weavers, masters and landlords among them, and spreads them over the land by the hands that the fields ask for: about ten heads to each hand (`towns/today.rs`, `who_lives_where`, posted as `Board::live`). Their houses stand in the lanes of the villages, and those were laid on the first day by soil and slope (`towns/first.rs`, `Old::villages`). Far from the old market the two do not agree. Willowmere (planet 7, luck 2) was founded on 2 October 1751 on land where 1,043 people were counted in the lanes and on the farms. It was given 11,459 people and 702 rooms.

Those people keep their rooms in the lanes of the old town until their leases run out. After that they bid for the few rooms that there are. A family gives up to half of its income for a room (`RENT_AT_MOST` = 0.5), and a room in a lane went for 37 pounds a month where the older towns paid 0.10. The landlords stayed in the old town, so all of that coin leaves. It drains the families first and then the farms, which sell to them. Without coin the farms hire hardly anybody (in Willowmere less than a fifth of their work got done at the end of 1754), and people go hungry while bread costs less than bringing it would and corn is carted out.

**Proof.** I let only this one thing be otherwise: a market is founded for the people who have a room on its land, and just those come along. Over five countries (cool country lucks 1 to 3, planet 5 luck 4, planet 7 luck 2) hunger in the new towns from 1752 to 1756 fell from 197,000 to 17,100 months, from 62 to 11 of 1,000 people, and it was smaller in each of the five. In the older towns it stayed about as it was (126,000 and 135,700 months), so all hunger together was halved (323,000 to 152,800).

**Two smaller causes make up most of the rest in the new towns.** Whoever owns houses and fields stays behind when his village gets a market (`people/along.rs`, `COME_ALONG`). And the farms buy beasts and barns with the coin that the harvest wages need (`fields/sell.rs`, `buys`). With all three mended the hunger in the new towns of the same five countries fell to 5,900 months, 6 of 1,000 people.

**Two warnings, both in full below.** Fewer markets are founded that way by the end of 1756 (3 where there are 9 now, over the five countries). And with the two smaller mends added, the old towns of the cool country had more hunger in all three lucks, so much that all hunger together was no smaller. I do not know whether that is luck.

## How much of all hunger it is

A town counts as young if it was founded in the game and is under five years old. Months of hunger from January 1752 to December 1760, in thousands (`iso-run months`, one line for each town and month, added up by `young.py`).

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
| cool country (5 at 48,-20) | 1 | 177.0 | 91.6 | 52 % | Brandbury and Windfell, 1752 |
| | 2 | 109.5 | 19.3 | 18 % | Stonyheath, 1753 |
| | 3 | 204.5 | 56.2 | 27 % | Beronwood, 1754 |
| | 4 | 836.4 | 115.2 | 14 % | Iceridge, 1753 |

* Planet 5: 35 in 100 of all hunger, in towns that have 6 in 100 of the people.
* Planet 7: 63 in 100, in towns that have 3 in 100 of the people.
* Cool country: 21 in 100, in towns that have 3 in 100 of the people. Of 1,000 people in young towns 47 are hungry in a month, of 1,000 others 6. Most of the hunger there is in old towns and has other causes.
* Luck 3 of planet 7 cannot be lived: the program stops (see *Also seen*). Luck 5 stands in for it.

It is not every new town. Of the 18 that could be followed for two years all had less coin a head than the older towns after one year (the median is a third). Those that fell to 0.21 pounds a head or less all starved: Willowmere, Beronwood, Windfell, Iceridge, Brandbury.

## One town from the day it is founded: Willowmere

Planet 7, luck 2. Commands: `iso-run months --quick --number 7 --cut 120,160 --before 0 --luck 2 --to 1761 --out FILE --flows FILE`.

1. **Who founds it.** A landlord of the old town whose purse bears a hall. Merchants of the old town are told and follow: 95 of their purses lie in Willowmere at the end of the first month and 180 in May 1752. None of them lives there. Nobody moves house on that day. Land, villages, fields, larders, jobs, coin and the coin of the farms are shared out, with care and by part.
2. **Who comes.** The fields ask for 1,375 hands. The board has 9,181 heads there. In the lanes 725 were counted, on the farms 318. 5,424 farm people and 6,035 smiths and weavers came, and not one landlord, master or pensioner.
3. **What they bring.** 1.9 pounds a head, as much as in the older towns (2.1). The farms get 5,745 pounds from the old ones.
4. **Rooms.** 0.06 for each head, 0.85 in the older towns. The median price of a lane room from October 1752 to September 1753 was 36.6 pounds a month, 0.095 in the older towns. In October 1753 it was 137.
5. **Rent leaves.** Paid to owners in other towns, pounds a month: 1,109 in 1752, 2,750 in 1753, 2,587 in 1754. What the town earned by selling more to merchants than it bought from them was 206 less than nothing in 1752, 983 in 1753 and 1,300 in 1754. So it exported only to pay its rents.
6. **Coin.** People and farms had 1.93 pounds a head in October 1751, 1.27 after a year, 0.19 after two and 0.05 after three. The purse of the farms went from 4,476 pounds in November 1751 to 18 in October 1753.
7. **Work.** The farms hired 10,516 hours a day in April 1753 and 38 in October. The part of their fields' work that got done fell from 0.98 to 0.16 (November 1754).
8. **Hunger.** From February 1754 to August 1755, at most 3,003 of 10,900 people (September 1754). Bread cost 0.44 pounds a million kilocalories in that month, and 0.98 if somebody had brought it. No merchant can help there. From September to December 1753 merchants carried 8 to 9 days' food of the whole town out each month.
9. **Why nobody walks away.** Whoever takes to the road looks for a town where a day's pay buys more bread than at home (`people/moving.rs`, `where_bread_is`). Where bread is cheap because nobody has coin, no other town looks better. About 240 of 11,000 left in 1754.

Windfell (cool country, luck 1) came with 0.04 rooms a head, Cuthfield and Amberfell (planet 5, luck 4, in two of my trials) with 0.02 and 0.01. The towns of the second reader, with 16,000 to 30,000 people after three years, fit this too, but I did not count their rooms.

## The other town: Brandbury

Cool country, luck 1, founded on 30 April 1752 with 11,828 people. It had rooms: 8,398 people were counted there, and a room cost 0.06 pounds a month. Its farms starved it.

* They got 7,553 pounds from the old farms in May 1752. By the end of the year they had bought beasts for 13,700 pounds (4,900 in coin, 8,800 on trust, of which 5,100 was paid off by then) and put 3,400 into building sites. All wages of those eight months were 18,700.
* The purse held 90 pounds at the end of July 1752, 194 in August, 255 in September and nothing in October.
* Between a fifth and a third of the ploughland was left bare from May to October (15 to 21 in 100 in Orockthorpe, a poor old town of the same country), and only 27 in 100 of it bore a crop (49 there). The families' own fields gave 0.42 million kilocalories for each of the farm people, where 1.24 came in at Orockthorpe and a body needs some 0.6.
* 8,401 people were hungry in April 1753.

Nothing keeps wage money from being spent on beasts: each purchase may take 12 in 100 of the purse every week (`SPEND_SHARE`). For new hedges there is such a rule already, with the reason written beside it (`fields/week.rs`, `hire`: "a farm that spends its purse on new hedges in spring stands before ripe corn in August").

## What I tried

All are switches on the branch, off by default (`--given NAME=1`). Months of hunger in thousands from 1752 to the end of 1756 unless it says otherwise, and hungry of 1,000 people in new towns. "As it is" is the same countries without the switch.

| Trial | Countries | New towns: as it is | with it | of 1,000 |
|---|---|---|---|---|
| **One count for founding, keeping and who comes along** (`TRIAL_LIVES=2`, `TRIAL_COUNT=2`) | c-1, c-2, c-3, 5-4, 7-2 | 197.0 | **17.1** | 62 to 11 |
| Farms buy beasts and machines only with what the coming wages leave (`TRIAL_STOCK=1`) | c-1, 5-4, 7-2 | 143.3 | 84.1 | 60 to 35 |
| The same, and owners along with what lies there (`TRIAL_ALONG=2`) | c-1, 5-4, 7-2 | 143.3 | 97.6 | 60 to 38 |
| Owners along with a part of all they own (`TRIAL_ALONG=1`) | c-1 to 1755, 7-2 | 114.7 | 77.0 | 85 to 55 |
| One count everywhere, but farm people still by the hands of the fields (`TRIAL_LIVES=1`) | c-1 to 1755, 7-2 | 114.7 | 41.0 | 85 to 141 |
| **All three mends** (`LIVES=2 COUNT=2 ALONG=2 STOCK=1`) | the first five | 197.0 | **5.9** | 62 to 6 |
| The three, with `LIVES=1` and without `COUNT` | the first five | 197.0 | 21.0 | 62 to 11 |
| The three, and villages of the first day by the plan's count (`LANES=1`) | c-1, c-2, 5-4 | 129.4 | 10.7 | |

c is the cool country, 5-4 is planet 5 with luck 4. Over the five countries, as it is and with the one count alone, from 1750 to 1756: deaths 263,600 and 258,500, people alive at the end +0.5 in 100, ploughland +2, people in the streets of towns -1. Months of people with less than 0.8 of what a body needs, in all towns from 1752: 102,100 and 11,200.

Planet 5 luck 4 and planet 7 luck 2 were chosen because their new towns starve, and another history of such a country would look better by itself. The cool country's lucks 1 to 3 were not chosen: there the count alone brought 145,300 months down to 16,700. And the trials of the other mends began from the same five histories and did much less.

`LIVES=1` alone shows that half of the mend is none: Coldgarth had its houses, but farm people were still sent by the hands of the fields, all rents went abroad, and it starved.

## What I ruled out

* **How coin, stores, ground and jobs are shared out on the day.** Each goes by the part of the land or the people, and a new town has as much coin a head in its first month as the old ones (median 0.8 of theirs).
* **The harvest going to somebody else.** The families' share of what is reaped reaches their larders. In Brandbury there was little to reap.
* **Merchants who do not bring bread.** In Willowmere bread was cheaper than bringing it. In Windfell, where it was dear, each house that dealt in rye answered on 31 May 1753 that it would not pay: 4.74 pounds a measure at Crosswath, 4.04 for the way, 6.93 at Windfell (`iso-run dearth --day Windfell`).
* **Rent of fields.** The farms of Willowmere paid 90 to 175 pounds a month to landlords elsewhere, a fifteenth of what families paid for rooms.
* **Lack of coin a head as such.** It falls in every new town, also in those that do well. It kills where it goes on to nothing.

## Brief for a builder

**Lane B.** One rule: *whoever has his room on a piece of land lives there, and when that land gets a market of its own he goes along, whatever he lives from, with what he has there.* It does away with the spreading by hands, with the list of who may come along, and with the exception for owners.

1. **One count.** `towns/today.rs`, `who_lives_where`: put people where `towns` has counted them (`Village::people`, `on_farms`, `roofless`), and drop `each`. Read by `ground.rs` (`draws`), `founders.rs` (`hands_near`, `hands_for`), `villages.rs` (`raise`), `life.rs` (`worth_its_keep`), `round.rs` (`way`).
   * Whoever means the work and not the beds asks `TractLine::hands`: `streets.rs` (`farm_lane`), and in my trial also `fields/choose.rs` (`errands`) and `trade/legs.rs`. When these two went by rooms as well, borders between old towns moved much further.
2. **Everybody goes by it.** `people/along.rs`, `districts`: at a founding one share for all ways of living, farm people too: those counted there of all country people of the old town. `COME_ALONG` goes. Trial: `TRIAL_COUNT=2`.
3. **What lies there is theirs.** The houses, the leases of rooms and the leases of fields on that land pass to those of their owners who have come along. Trial: `settle_owners`. `books/act.rs`, `bequeath`, has to allow leases.
4. **Wages first.** `fields/sell.rs`, `buys`: a beast to breed from, a team or a machine is paid for out of what the hands of the coming weeks leave, and not on trust. `hire` in `week.rs` has that sum already. I would give barns (`owners.rs`, `barns`) and hedges the same line, so that there is one rule for all that stays on the farm. My trial leaves barns out.

Do 1 and 2 together, and only them at first. They are the cause, and alone they halved all hunger. 3 and 4 stand alone and come after them, each weighed by itself, because of the old towns below.

**Measure before and after**

* `iso-run months` on this branch, `young.py`, `founded.py`, `rooms.py`, `olds.py`, `pairs.py` in `D:/WS/isostate-work/scratch/new-towns` (`months.sh` lives them side by side).
* Hungry of 1,000 people in young towns, and not only months of hunger: smaller towns flatter the sum.
* Rooms a head in a new town in its first month beside the town it came from: 0.00 to 0.65 now. With the count it was 0.28 to 0.59 (0.8 in the old towns). A smoke test could hold it to half of the old town's.
* The number of markets founded by 1760, over at least four lucks.
* Hunger in the old towns of the cool country, over eight lucks or more.

**What it could break**

* **Fewer and later markets.** By the end of 1756 the one count had 3 new towns where there are 9 now (cool country 2 for 7, planet 5 luck 4 one for one, planet 7 luck 2 none for one), with 44,000 people for 99,800. All three mends had 4. Those that did not come had been founded for people who were not there. The way to more towns is more people living far out, and not a lower bar: villages near the fields that ask for hands. Sizing the villages of the first day by the plan's own count gave only one more in three countries. So this has to be looked at with Stella's goal in mind before it is merged.
* **Old towns of the cool country, with mends 3 and 4.** With all three mends their hunger from 1752 to 1756 rose in each of the three lucks: 28.7 to 70, 75.5 to 152 and 15.9 to 383 thousand months. With the count alone it rose in two and fell in one (28.7 to 57, 15.9 to 35, 75.5 to 38). On planets 5 and 7 it hardly changed. As the program is, four lucks give 16, 29, 75 and 524, so three lives prove nothing either way. But I would not merge 3 and 4 before it is known. 359 of the 383 were in one town, Streetshaw, whose people and farms lost some 90,000 pounds between March and September 1754 while more came in than went out by the payments. A bank that shut would look like that; I did not follow it.
* New towns begin short of hands for their fields, since only those come who live there.
* `People` and `Board` change what is kept if the builder adds a field.

## Also seen

* **Merge-1 stops on planet 7 with luck 3**, on 31 January 1753: "The books do not balance: A purse holds less than nothing, Project(1022): by -1 millionths", and four more. `iso-run run --quick --number 7 --cut 120,160 --before 0 --luck 3 --to 1754`, with the program of `proofs/night-own`.
* **A room has no highest price.** Where there are none, families together bid half of their income for those few, at 40 to 200 pounds a month, though a turf house of one room takes 382 hours (`facts/builds/homes.toml`), some two pounds at the wage there. That is a fault of its own (`people/rooms.rs`, `look_in`), and it will hurt any town that grows fast. The general rule would be the one that founders go by: nobody gives more for a thing than it would take him to make it.
* Merchants who follow a new market bring shelves for what they sell there and none for what they could buy there (`trade/stalls.rs`, `follow`). In 1752 Willowmere bought 723 pounds a month of merchants and sold them 517. I did not try to mend it.
* `iso-run dearth --day TOWN` could not follow a town that is founded on the way. On this branch it can.

## Not done

* Torhaven in 1990 was not followed.
* No smoke tests were run, and the trials were not held against the goals of works, ideas and investment: `months` does not count those.
* The count alone and all three mends were lived to the end of 1756 in five countries. Planet 5 with lucks 1 to 3 and planet 7 with lucks 1, 4 and 5, where new towns do not starve today, were not lived with the mends, but for planet 5 with luck 2 to the end of 1754.
