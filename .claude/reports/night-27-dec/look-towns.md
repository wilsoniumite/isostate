# look: towns

## The story

On the eve of the game 80,997 of 643,878 people (12.6 in 100) lived in the streets of 28 markets, and nearly half of them (37,674) were carters' families. The largest place, Hollowferry, had 12,048 people, 10,675 of them carters' families. By the end of 1750 Hollowferry had 3,626, and all streets together went from 81,000 to 66,700 and then 63,500 in 1752, before they grew again to 96,800 in 1770.
In those first twenty years hardly any town was founded or lost (32 markets in 1770). What leapt was the country round them: farms changed the market they sell in, so a town's 'town and country' rose or fell by thousands while few people had moved. In 1758-59 Stella taught 36 ideas to Ochreford, a lonely post of 3,600 people; after twelve years most of them had gone no further. In 1771 she taught 33 to Windheath, the largest town, and by 1800 most were known in 30 to 41 of 41 markets, and hands in works went from 8,000 (1770) to 24,400 (1790).
From about 1790 to 1812 people streamed to the harbour of Edraspring, up to 21,000 in a year; its market grew from 65,000 to 246,000 people. Its real wage meanwhile fell from 1.18 to 0.41 and some 28,000 people starved there from 1806 to 1808.
From 1790 the land was cut into ever more small markets: 41 in 1800, 63 in 1830, 77 in 1854, and 68 of the 75 that ever ended ended after 1810. A new market takes 30,000 to 60,000 country people, is called a town within half a year though some 240 people live in its streets, loses half its land within five years and is usually given up after eight. Eight places were founded twice or three times. In its second and third year such a market starves two and a half times as badly as the towns it was cut from; the worst, Leofwater (November 1852), had nobody in its streets and over 6,000 dead of hunger in twelve months.
So the region did not settle on this side; the churning of markets grew to the end. The 28 old markets hold 12.6 in 100 of their people in their streets in 1853, more than ever, but the newer ones, with 45 in 100 of all people, hold 2.6, and the whole stands at 8.1. The largest town at the end is Edraspring with 26,838 people; there are 5 places over 10,000 and none over 30,000 among 2.84 million people.

## new_markets_starve: Every market that is founded starves for two years, at two and a half times the rate of the towns it was cut from, and a fifth of all who died of hunger since 1790 died in markets under three years old.
(fault, severity 5, cause suspected; known: ROADMAP.md row B and .claude/reports/few_markets.md say the hunger of founded towns was mended on 24 December (none of 14 foundings hungry in their first weeks). Over years it is not. That report also notes that debts stay with those who stay.)

**Evidence.** 104 markets founded 1790 to 1851. Starved a year of 1,000 people: 13.6 and 14.7 in the first and second year after the founding year, against 5.4 and 5.7 in the same years in the towns their land came from; before the founding those had 4.2 and 5.3; from the fourth year the new ones are lower (4.0, then 3.2). Script towns_parent.py (figures died_hungry, all_people, market by tract). By age of market: 1840-53 20.9 and 19.2 of 1,000 in the second and third year against 5.1 in the old towns (towns_u.py). Sum since 1790: 129,771 of 685,835 dead of hunger in markets under three years old, which hold 8.7 in 100 of all person-years (snippet after towns_hung.py). It is not only want of carts: young markets that fetch much food starve as well (12 of 1,000 where over 30 kg a head came in, 21 where under 3 kg, towns_age2.py).

**Cause.** A founding moves customers and not those who pay them. crates/people/src/along.rs:31 lets only Shopwork and Office come along (COME_ALONG) besides the farmers; landlords, masters and savers stay in the old town, and line 65 sends half of the smiths' custom after the land. Jobs go along only for works on that land (line 261). On the last day the five markets under 2.1 years hold 39,536 people who live from shop work, 10 who live from a business and 19 from property. Those shop workers earn 9.2 pounds a head in wages and 9.4 from their own bench, against 18.4 and 15.0 in the old towns, have 0.84 pounds of coin against 1.89, and 2.6 hungry months against 0.08; the farmers there are not hungry (towns_hung.py). The rule is read; that it is the cause of the deaths was not tried by a run.

**In main.** Same: along.rs, founders.rs, life.rs and villages.rs are identical in main (0.17.1) and in piece/as-many-as-eat (diff).

**Next.** Nobody should change his town because a field sells elsewhere. A smith whose customers now go to another market keeps his master, his room and his bench, and moves when he has heard that he would live better there. Try it on one founding (take up 1843.world or 1755.world) with and without tradesmen coming along.

## markets_flicker: Since 1790 most new markets are founded for people who do not come: they lose half their land within five years and are given up after about eight, and the same places are founded again.
(fault, severity 4, cause read_in_code; known: OPEN.md, 'Markets, and what is left of few_markets' (a) knows that farmers pass the nearest market. That new markets therefore die, the eight years and the repeated foundings are new.)

**Evidence.** 123 markets founded since 1750, 75 ended (happenings PostFounded, TownGone, PostGone; towns_j.py). Life of those that ended: median 8.3 years, half of them between 7.6 and 9.2 (towns_l.py). Endings by decade from 1800: 2, 9, 12, 18, 21, and 8 in 1850-54, so it speeds up. Typical: Tawnywell 1801 with 55,781 people, 24,461 in 1807, ended 1809; Stonywell 1832 with 52,583, 16,483 in 1839, ended 1840; Agaterock 1842 with 45,563, 5,942 after six years. In their first five years markets founded after 1790 lost 52,900 km2 to older markets, 11,200 to younger ones, and won 27,400 (towns_m.py). Founded again: Torkraal 1791, 1832 and 1852, and Weatherstead, Kingfisherwood, Agaterock, Great Brightmoor, New Redmoor, Little Parrotclearing and Ashgorge twice. 177 halls were finished for 123 markets.

**Cause.** Two sums that do not agree. Founding (crates/towns/src/ground.rs:379 draws, villages.rs reckon) counts the walking and carting saved if everybody goes to the nearest market. The farmer (crates/fields/src/choose.rs:221-232) goes where his crops bring most after the road and the errands, and a thin new market pays badly. On the last day 38 in 100 people sell elsewhere than in the market that is cheapest to reach (iso-run towns). Then LAST_YEARS = 5 in life.rs:238 makes the end come on a clock: a year or two until the count is right, and five years of waiting.

**In main.** Same: ground.rs, villages.rs, life.rs and choose.rs are identical in both.

**Next.** Ask the farmers before a market opens: let the founder reckon with what the same sum as in choose.rs says of each tract round about, at the prices a new market would really have. And let a market begin with those who come, not with land that is told where it sells.

## post_called_town: A post is promoted to a full town by tradesmen who still live in the streets of the old town.
(fault, severity 3, cause proven; known: new. It came with the mend of 24 December by which people rent on in the old lane (OPEN.md, entry on roofs, m).)

**Evidence.** 92 of 123 new markets were promoted, in the middle after 168 days. The news then named hands that stand for 1,334 people in the middle case, while 240 lived in the streets at the end of that year; in 87 of 92 cases the claim exceeds the streets by a third or more (towns_l.py). Torkraal, 11 February 1792: '1,232 people live from trade and crafts in the place', 136 people lived there. Leofwater became a town on 21 May 1853 with 804 hands counted, has no room in a street of its own and 0 inhabitants in June 1854. On the last day Fairclearing is a post with 48,212 people round it and Leofwater a town.

**Cause.** in_its_streets (crates/towns/src/founders.rs:57) multiplies each group by GroupLine::inside. That is worked out in crates/people/src/rooms.rs:39-56 from leases in any street that is no lane (near.rs:28 place_of), of whatever town. Since people who come under a new market keep their leases in the old town (along.rs:137 homes_of) those rooms count as the new town's. The towns' own count (villages.rs housed, `elsewhere`) treats them rightly as outside. When the leases run out the hands are gone and the five years to the end begin.

**In main.** Same: founders.rs, rooms.rs, near.rs and along.rs are identical in main and in the branch.

**Next.** Count hands by the town's own table (`out` by way of living, or rooms in streets whose town is this one), and let people's `inside` ask whose street it is.

## streets_do_not_pay: In the streets nearly every room is taken, yet a room lets for about a twelfth of what a new one has to bring, so nobody builds there and towns cannot grow.
(open_question, severity 5, cause unknown; known: Partly: OPEN.md says rents fall within weeks of the first day (FIRST_ROOM_HOURS) and that few build in the streets of towns. That it stays so for a century with full streets is new.)

**Evidence.** Rooms in the streets of the 28 old markets: 72,319 on the first evening, 110,280 in June 1854 (+52 in 100), while people there went from 81,000 to 195,800. Empty: 1.1 in 100, in Edraspring 57 of 11,047. Rent of a street room in 1853, middle of the old towns, 8 in 100 of `edge_room`, the rent at which the program itself says a house would just pay: Windheath 0.62 against 7.76 pounds a year, Edraspring 3.16 against 13.56 (towns_pay.py, private memory of towns). In hours of the mean wage a room costs about 8 hours a year, where the program's own guess for 1750 is 20 hours a month (FIRST_RENT). Houses begun in a year: 34,400 in 1750, 400 to 1,700 from 1760 to 1810, 6,600 in 1853. In streets, lanes and villages together 1.07 people to a room in 1750 and 2.18 in 1853, nobody roofless (towns_houses.py).

**Cause.** Not found. Landlords ask by weeks empty (towns/src/rooms.rs:238, market habit next_ask), tenants bid round the present rent in four steps (people/src/rooms.rs look_in), so either families value a second room at next to nothing or the rent does not climb although nothing is free. 'Asked for in vain' does not settle it, because the lowest of the four bids is always in vain.

**In main.** towns/src/given.rs is the same; I did not compare the letting code line by line.

**Next.** Take up last.world, follow the market day for street rooms in Windheath: who bids what, who asks what, and why the clearing rent stands at 0.62 pounds with 161 rooms free of 10,821. Then decide whether the want or the asking is wrong.

## market_nobody_sees: A new market can lie outside the view of every merchant: in Leofwater millet cost 1,342 pounds a tonne in August 1853 while 1,228 tonnes lay 25 km away at 43 pounds, and nobody brought any.
(fault, severity 4, cause read_in_code; known: new. ROADMAP.md B3 mended carts between known towns; the short list itself is written there as a guess 'of towns 45 km apart', and in 1854 the next market is 22 km away.)

**Evidence.** Leofwater, founded 25 November 1852 with 33,000 people. Millet by month against Windspring, 25 km off: July 174 and 54, August 1,342 and 43, September 418 and 42, October 329 and 61 pounds a tonne; millet that came in: 0 to 7 tonnes a year's pace (towns_w.py 150 millet wheat). On average 19,232 hungry in 1853, 3,236 dead of hunger in 1853 and 6,040 in the twelve months to May 1854. On the last day no other town's merchants have it on their list of towns, and its own seven do not hold Windspring; it has 13 houses with 5,507 pounds of coin between them, where old towns have 26 to 93. In all 11 of 76 markets stand on nobody's list (towns_legs.py). Freight from Windspring is 51 pounds for 39 km, where Windspring to Whitedown costs 7 for 25 km. Thymeley and Torkraal (both 1852) had the same months without corn coming in, at two to five times the price next door.

**Cause.** A house watches the four towns that are cheapest to reach and three large ones (NEAR_TOWNS, FAR_TOWNS in crates/trade/src/given.rs:62-63, chosen in legs.rs:352-357) and compares prices only with those (looking.rs finds, gaps.rs:211). A new market with a bad road is among nobody's four, and the few poor houses in it look the other way. The lists are read from the last day; those of August 1853 were not to be had.

**In main.** given.rs and neighbours() are the same in main; legs.rs and looking.rs differ in other places (merchants ask for users now).

**Next.** Word of dear bread should reach a merchant by who tells whom (the page of who hears whom), not by a list of seven: whoever hears of a town where bread fetches thirty times as much looks at it, near or not. And find why the last kilometres to a new market cost 1.3 pounds a tonne-kilometre.

## two_worlds_of_towns: The part of the people in towns fell only because the land was cut into markets without a town; the old towns themselves gained.
(fault, severity 4, cause read_in_code; known: ROADMAP.md G9 asks why towns hardly grow; OPEN.md says new towns hardly grow in their own streets. The two halves are new.)

**Evidence.** People in streets as part of all: 10.2 in 100 in 1750, 11.1 in 1770, 9.3 in 1800, 8.1 in 1853. In the 28 old markets 10.2, 10.8, 9.8 and 12.6. In all markets founded since: 4.0 in 1800, 1.7 in 1830, 2.6 in 1853, and these hold 45 in 100 of all people by then (towns_misc2.py). In places over 5,000 people live 6.3 in 100.

**Cause.** Follows from markets_flicker and post_called_town: a market is made of land. Its hands live in lanes and in the old town, and nobody has a reason to live in its street.

**In main.** Same rules in both.

**Next.** Judge town growth by the old towns and by places over 5,000, never by the total. Mend the founding first and look again.

## no_city: No city comes about: there is hardly any work that is only in a town, and places are far too alike in size.
(missing, severity 4, cause suspected; known: ROADMAP.md G9 holds it as a question; TOY.md says no region has a London.)

**Evidence.** Edraspring, the largest, has 26,838 of 2.84 million people, under 1 in 100 (London had about a tenth of England around 1750, by the note in towns/given.rs). It is a harbour with 6,600 seamen and 6,500 labourers and it buys far more cloth than it sells. Size against rank over the first twenty has a slope of -0.54 (about -1 is usual in real countries, from memory). Of all hands at work 2.2 in 100 are in works in 1853, 4.1 in 1790. In the old towns 27 in 100 street dwellers live from the land; of those who live from shop work only 24 in 100 live in the streets, on the first evening 28 (towns_p.py, towns_misc.py).

**Cause.** The government and its clerks are small, cloth is made in every village, the works are tiny and lie among the fields, each market keeps its own merchants, and full streets do not get new houses (streets_do_not_pay). So neither court, port, wholesale trade nor factory binds many to one place.

**In main.** Not looked at beyond the towns and people crates.

**Next.** Not a pull for large towns, but the things that made them: rents and taxes spent where owners and clerks live, trade by wholesale from one great port, works that gain by neighbours. Rent of rooms first, or nothing of it can house anybody.

## drawn_to_misery: For twenty years people poured into the town with nearly the lowest wage: 203,000 more came to Edraspring than left, while its real wage fell to a third and tens of thousands starved.
(fault, severity 4, cause suspected; known: Mad prices are ROADMAP.md G0 and today's OPEN.md. That they move people is new.)

**Evidence.** Edraspring took in 12,700 people in 1794, 14,400 in 1800, 21,000 in 1804, 15,500 in 1812. Its mean wage was the 39th of 40 towns in 1795 and 49th of 50 in 1808; its real wage 1.18 in 1790 and 0.41 in 1812; dead of hunger 5,624 in 1806, 11,920 in 1807 and 10,048 in 1808 (towns_edra.py, towns_u.py). Those who live from the land there went from 34,400 in 1792 to 168,500 in 1807. Fruit stood at 5,376 pounds a tonne there in 1801, 52,928 in 1804 and 86,656 in 1810, where the middle town paid 180 to 245. Over all towns net moving goes hardly with the real wage (rank correlation 0.05 to 0.3), on the last day with what a farmhand is believed to earn, 0.47 (towns_faces.py).

**Cause.** Who thinks of moving compares pay by trade and, for anybody, what an hour on ground of his own would bring there (people/src/moving.rs:69-76 earns, face.land; working.rs:366-383). I suspect that this was reckoned at the mad price of fruit and vegetables, at which nobody could sell a harvest. Not proven: no state of those years was at hand.

**In main.** moving.rs and working.rs: moving.rs is the same in both; whether the mended bubbles of 0.17.1 take the pull away nobody has seen.

**Next.** When again/1800.world is done, print the face of Edraspring: land, pay and bare living, and what crop stands behind `free.hour`. A mover should ask how those live who went before him; they write home.

## carters_of_first_day: The first day puts far too many carters into the towns; nearly all are gone within twenty years, and the largest town of the start was a camp of them.
(number, severity 4, cause suspected; known: towns_hold.md and OPEN.md: 'the first day may give them too many' and three in five hours of carters are dropped by April. The size of it, and Hollowferry, are new.)

**Evidence.** State of 31 December 1749: 66,742 people of 643,878 live from carting (10 in 100), 37,674 of them in the streets, 47 in 100 of all townspeople; in Hollowferry 10,675 of 12,048. Hollowferry had 3,626 people at the end of 1750, Hollowmoor went from 3,552 to 1,900, Stenhurst from 1,012 to 639. Carters at work: 29,252 in 1750, 11,444 in 1760, 4,830 in 1770, 1,353 in 1845 (towns_p.py, towns_q.py).

**Cause.** The plan of the first day gives work to carters for hauls that merchants then do not order; and from the 1760s horses grow so dear (9 pounds in 1750, 846 in 1770, 56,706 in 1778) that the handcart takes over. Why the plan has so many hauls, above all at Hollowferry, was not followed.

**In main.** Not looked at.

**Next.** Hold the hauls of the opening year beside what goes between towns in the second and third year, town by town, and let the plan be the later one.

## handcarts_found_markets: Because goods go by handcart instead of by horse, bringing a tonne to market takes three times the work, and that alone makes a market seem worth its keep in three times as many places.
(fault, severity 3, cause read_in_code; known: The handcart is known from mad_prices.md; what it does to the number of markets is new.)

**Evidence.** iso-run towns: 1.36 hours of common work for a tonne and a kilometre on the first day and at the end of 1754, 4.27 in 1843 and 1854. board/rates of 1843 and the last day name handcart_on_earth on dirt roads and a porter on paths where it was cart_on_earth and the pack horse. Next market in the middle: 44.5 km in 1750, 41 in 1800, 26 in 1830, 22 in 1854.

**Cause.** carried_today (towns/src/ground.rs:269) weighs a market by the carrier that asks least today, and note_fares follows it over three years. With horses at 80,000 to 180,000 pounds that is a man with a barrow. More people to the square kilometre (7 to 29) does the rest; the two were not parted.

**In main.** ground.rs and carting.rs are the same in both.

**Next.** Mend the price of horses, not this sum. Then look how many markets are left: this may be the main reason why 28 became 77 when 10 to 20 were wanted.

## leaping_country: The growing and falling of towns that one sees is mostly farmland that changes its market, not people who move.
(display, severity 3, cause proven; known: That farmers change market is known; that it makes the greater part of what a town page shows is new.)

**Evidence.** For the 22 old towns over 1751-1770, changes of 'town and country' added up without sign: births less deaths 206,700, moving 84,000, land that changed its market 601,800; in 1821-1853 605,400, 479,200 and 3,428,100 (towns_s.py). Hollowferry's market went 50,000 (1750), 79,000 (1760), 69,000 (1768), 79,000 (1770); Edraspring's 47,000, 70,000, 54,000, 48,000. People of a town's own streets change by 7 to 8 in 100 in a usual year.

**Cause.** Whoever lives on a tract belongs to the market it sells in, and 3 to 5 in 100 of all land changes its market in a year (fields/choose.rs: MARKET_KEPT_DAYS 700, and only 8 in 100 better is enough).

**In main.** choose.rs is the same in both.

**Next.** Show a town's people as those in its streets, and its market area as something else that has a border; tell 'the farms round X sell in Y now' as news of its own.

## where_an_idea_begins: Ideas taught to a lonely post stayed there; the same ideas taught to the largest town reached nearly the whole region within thirty years.
(works_well, severity 3, cause suspected; known: Page 22 of the design and who_hears.md; this is the first long trial of it.)

**Evidence.** Ochreford (town 31), 36 ideas from July 1758 to September 1759: by 1770 28 were known in one town, itself, and its works had 2 hands in 1770. Windheath (town 1), 33 ideas from April to July 1771: by 1800 most are known in 30 to 41 of 41 markets, but water frame, steam winder and rolling mill, which nobody used, in 3. Hands in works: Windheath 808 in 1770, 3,772 in 1790, 930 in 1853; region 8,000, 24,400 and 30,600 (towns_taught.py). This is Stella's own doing and decides how much industry the region has from 1775 on.

**Cause.** Ideas go with trade and with use, and Ochreford has 3,600 to 4,000 people on 6,000 km2 with little trade. What nobody does is not passed on.

**In main.** Not looked at.

**Next.** Keep it. It is a story worth telling on the page of an idea: where it began, who took it up, where it stuck.

## old_towns_hold: The old towns behave like towns: they stand where a harbour or ore gives a reason, bury more than they bear, and people move at a believable rate.
(works_well, severity 2, cause read_in_code; known: towns_hold.md.)

**Evidence.** Of the 22 old full towns 21 stand after 104 years; only the post Hildmill fell (1766). In the old towns' streets 31.9 are born and 35.7 die of 1,000 in the last year, in the country 37.3 and 21.2. Moving from town to town: 5 to 17 of 1,000 a year, half of it under 53 to 100 km. The harbour in the middle of the coast, Edraspring, passes the inland town Windheath for good in the 1790s and lives by its boats. People grow 1.43 in 100 a year (towns_misc2.py, towns_move.py).

**Cause.** towns/plan.rs with its pull of harbours, ore and mills; people/moving.rs, whose rate is fitted to a source.

**In main.** Same.

**Next.** Keep. Founding should become as sound as the first plan is.

- SHE SAID: For the first few years there is a lot of growing and then falling of towns, since the economy does not start near an equilibrium. -> partly: The streets did fall, from 81,000 people on the first evening to 63,500 in 1752, and Hollowferry from 12,048 to 3,626 within 1750, because the first day has far too many carters. But no town was lost before 1766. Most of the leaping of town figures is farmland that changes its market: 601,800 against 84,000 by moving in 1751 to 1770.
- SHE SAID: After about 50 to 100 years the game did settle into a fairly stable state. -> wrong: Not for towns. From 1790 markets were founded and given up faster every decade: 2 ended in 1800-09, 9, 12, 18 and 21 in the four decades after, 8 in 1850-54. In 1853 the starving was at its worst in markets just founded. The old large towns alone were steady.
- SHE SAID: It didn't feel like it was heavily industrialised. -> right: 2.2 in 100 of all hands at work were in works in 1853, and 4.1 in 100 in 1790, the most of the years I looked at. Every town of any size lives by its harbour, its trade and home work, and a quarter of its people by the land.
- SHE SAID: Population was growing. -> right: 651,000 at the end of 1750 and 2.84 million at the end of 1853, 1.43 in 100 a year. The part of it in towns fell from 10.2 to 8.1 in 100.
- SHE SAID: Trade was happening, which was good. -> partly: Between old towns yes. New markets are often cut off: in Leofwater millet was thirty times as dear as 25 km away and none came. In 1854 11 of 76 markets were on no merchant's list of towns.
## Oddities
- Ground in the middle of Edraspring lets for 569,000 pounds a hectare a year on the last day, while houses there would bear some 9,300; the rest is what shops are thought to pay (shops_add 56 pounds a square metre against 0.93). It hops between 5,136 (1792) and 868,352 (1808). towns/src/round.rs:141-157.
- 177 market halls were finished for 123 markets that opened; on the last day 11 villages wait with a hall, 9 of them finished, some since 1849, with up to 2,019 merchants who mean to come.
- Fruit and vegetables were 88 in 100 of the value of everything made in 1770 by the measure made_value (399 of some 450 million pounds), and fruit 8,313 million in 1800, all by prices at which hardly anything was sold.
- The measure real_wage says 8.33 for Leofwater in 1853, the year in which it starved.
- The larder of Torkraal reads 20,640 weeks in May 1853 and that of Rowangarth 1,924 weeks in April 1851: a division by next to nothing.
- The mean wage is 0.666 pounds an hour in Leofwater in January 1854 and 0.046 two months before.
- Some old towns are as dear to reach as new ones: Reedfell pays 91 pounds a tonne for 42 km, Aldwinbrook 83 for 43 km, where the middle is about 8 for 23 km.
- Hildmill, an old post with 5,400 people, ended in 1766 for 'a better market within reach', and Ashgorge was founded 6 km from there in 1773, ended in 1783 and was founded again in 1849.
- The paper told of one town overtaking another 405 times in 104 years, about four times a year.
- West Stratclearing was founded in 1779 with 43,485 people, a tenth more than any market that stood there took notice of; a founding moves more people in a night than any war of the time.
- Ochreford has 19 in 100 of its people in its streets and Upper Garham 18, more than any old town but Windspring: lonely places on poor land are the most urban.