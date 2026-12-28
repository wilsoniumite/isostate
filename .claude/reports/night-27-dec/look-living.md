# look: living

## The story

On the first evening (31 December 1749) 58 in 100 pounds of income were to be wages and 37 in 100 people belonged to farm hands' households. By 1755 wages were 21 in 100 of income, by 1800 16, and they stayed at 14 to 16 to the end.

In 1750 and 1751 owners of ground with almost no coin sold 127,000 hectares at 0.30 pounds each, some three years' rent. Between 1755 and 1780 silver came in: families held 28 pounds a head in 1760, against 2 in 1750. Shop work rose to 40 in 100 people in 1760 and business to 12 in 100 in 1770.

From 1770 to 1810 people went onto the land, from 47 to 70 in 100. From about 1810 the picture stood still: 70 in 100 live from ground they hold (mostly rented), 16 to 19 from shop work, 4 to 7 from a business, 1 from property. Their income in 1853 was 56 in 100 from their own field, bench or shop, 15 rent, 14 wages, 11 relief and 4 shares. Nearly all the relief is ground rent shared out by the law Stella set on day 2164.

At the first day's prices a head made 6.2 pounds in 1751 and 3.9 in 1844, and used 4.5 and 3.3. Hours worked a head fell by a fifth and what an hour makes by a fifth. People quadrupled, milk rose by only a third or so and meat hardly at all, and horses died out.

In 1844 a head gave 300 hours to its own ground, 159 to a bench at home, 82 to a farm that hires and 31 to a works.

A usual farming household had 5.0 people, about 3 grown hands and 19 hectares on the first evening, mostly common and pasture. It had 3.8 rooms, 6 pounds in the purse and about 28 pounds a year. In June 1854 it had 5.1 people, 6.2 hectares of which 0.6 were its own, 2.2 rooms and 8 pounds, with some 240 pounds a year at much higher prices. It ate enough, but with 153 kg of milk made a head where it had been 441 in 1755, and 31 kg of meat where it had been 120.

Those without ground went hungry. On 16 June 1854 there were 38,200 hungry people, and 12 of them lived from the land.

## price-level-runs-away: The price level on the screens says living became 42 times dearer from 1750 to 1853, while the goods families bought became 4 to 9 times dearer.
(fault, severity 4, cause proven; known: new. OPEN.md line 17 ('prices still rise tenfold in twenty-five years') is measured with this figure and should be read again; line 1019 knows of the monthly jumps only.)

**Evidence.** price_level: 177 (1750), 3,584 (1780), 7,436 (1853). The same goods chained year by year by the same Fisher formula, without rooms: times 4.3 by 1853; compared directly with 1750: 6.8 to 9.4 (folk_31.py). iso-run worth on 1844: what homes use costs 12.9 times the first day, while price_level stands at 150 times its first month (folk_w1844.log). From 1780 to 1853 the screen shows prices doubling, while goods fell by some two thirds and the deflator falls from 1,616 to 696. In 1829 price_level rises 3.5 times in one year: the mean room rent goes from 2.5 to 39.5 pounds a month because Hollowmoor's (town 17) goes 0.94, 677, 1.74 in 1828, 1829, 1830 and is multiplied by its 29,000 rooms (folk_30.py, folk_32.py). After 1829 and 1830 together the level is 45 in 100 higher for good. In 1829 all rooms were valued at 300 million pounds, six times all the coin families received that year.

**Cause.** crates/record/src/linked.rs. (1) Lines 49 and 50: every room somebody lives in, own farmhouses too, is counted at the last price of a room in its town. That is a very thin market. In 1843 families paid 5.2 million for rented rooms (0.4 million rooms) and the index had 134 million in it. (2) Lines 75 and after: each month's prices are held against last year's prices as families paid them on average, and the year is the mean of the months. That lies about 1 in 100 above the true link in most years and up to 23 in a few (1793, 1798), and it adds up to a factor of 5 to 6 in a century (folk_07.py).

**In main.** The same. linked.rs and list/country.rs are identical in main and in as-many-as-eat (diff: 0 lines).

**Next.** Count rooms at what is really paid under running leases, and an own house at the leases of like rooms in its town. Link year on year with yearly prices in both places and let months only move within the year. Check with a second index that compares directly with 1750, printed by iso-run coin. Then measure the tenfold rise of prices again before looking for its cause.

## everyone-has-ground: This became a country of small farmers: nobody depends on a wage, and works never held more than 4 in 100 of those at work.
(open_question, severity 5, cause read_in_code; known: Partly: OPEN.md 'ground of one's own' and 'Masters in their own shops' (clothiers who put out work are missing). That works stay empty because of it is new.)

**Evidence.** Hands in works beside all at work: 1.0 in 100 (1750), 3.9 (1800), 2.1 (1853: 28,571 of 1.34 million). Wages in income 0.35, 0.16, 0.14 (region: wages_share). At first-day prices what was made in 1844 comes 76 in 100 off the land, 10 from benches at home and 14 from works, and most of the works' part is books and newspapers, which cost 4,451 pounds a tonne on the first day (folk_w1844.log). At the prices of 1853 works add 5 to 6 in 100 (folk_40.py). Hired hours in June 1854 are worth 189,000 full hands, of 1.57 million who could work (folk_21.py, folk_17.py). Of 14,274 works in 1844, 5,729 are idle because they see no buyers, 1,996 because a run does not pay, 905 for want of hands.

**Cause.** Free ground is open to everybody. crates/people/src/learning.rs:506 (onto_the_land) sends whoever has no work or is hungry onto it within weeks, and crates/fields/src/held.rs:706 and 720 (would_hold, drifts) give the great farm's ground to families as long as hands have time over. With 55 in 100 of the region still wild in 1853 that is what one would expect (from memory: New England, much of West Africa). So the missing industry is not a fault of the labour market: coin demand is small, since families got only 13 pounds a head in coin in 1853 of 52 pounds of income, nearly half of it relief.

**In main.** The same rules stand in main (held.rs differs only in what it posts to the board).

**Next.** Do not push people off the land. Add what drew country people into industry while they kept their ground: a clothier who brings yarn and fetches cloth, so that the 300 million bench hours without a buyer become work for a works. And play a full old country beside this one before judging that the simulation cannot industrialise.

## output-hour-falls: What an hour makes fell by about a fifth from 1751 to 1844, because four times as many people live beside the same herds and till with their hands.
(missing, severity 5, cause suspected; known: new as a sum; single parts are in OPEN.md (horses, herds).)

**Evidence.** iso-run worth at first-day prices with the hours really worked, 1751 and 1844: made a head 6.22 and 3.95 pounds; hours worked a head 829 and 652; a thousand hours make 8.6 and 6.9 pounds; on the land 11.9 and 7.9; at benches 2.2 and 2.5; in works 6.6 and 17.2 (books included). The game's own output_hour says 0.0069 (1750), 0.0082 (1755), 0.0058 (1853). Animal goods a head at the values of 1755: 3.30 pounds in 1755, 1.01 in 1853. Plant food: 3.9 and 3.7. Cloth and shoes: 2.8 and 3.0. Services: 2.6 and 0.8 (folk_43.py). Milk in all 313,000 t (1755) and 432,000 t (1853), meat 85,000 and 89,000 t. Pasture a head 2.03 and 0.71 ha, common 1.65 and none, ground under crops 0.71 and 0.44 ha.

**Cause.** Three parts. Of the fall in output a head half is fewer hours (hands a head 0.62 and 0.52, since there are more children, and 6 in 100 fewer hours a hand). A second part is grass: 24,000 km2 in 1755 and 18,600 in 1853, so milk and meat do not follow the people. The third is that no beasts pull (see draught-beasts-gone). It is not worse soil: soil goodness stays at 0.28 and a hectare bears more. Which counts more, grass or teams, was not separated.

**In main.** Not run there. Nothing in the diff of fields touches grass or herds.

**Next.** Ask why nobody turns wild ground into pasture when milk and meat are 13 times dearer than in 1755 and a labourer's hour 2.2 times: what does a family's sum for one more cow leave out? And mend the teams.

## draught-beasts-gone: Horses died out in this game and a horse cost over 1,000 times what it takes to rear one, so the fields are dug by hand beside 30,000 idle ploughs.
(fault, severity 5, cause unknown; known: OPEN.md 'A horse at a mad price' and .claude/reports/mad_prices.md call it mended; here it is not.)

**Evidence.** Horses in all stores: 38,087 (1750), 9,486 (1770), 369 (1800), 147 (1840), 225 (1853). Price 9 pounds (1750), 846 (1770), 169,000 (1800), 71,400 (1853), where the board's cost is 53 (folk_46.py, ware price, stored and cost). On 16 June 1854 the farms own 0.2 horses, 228 oxen and 30,279 ploughs (folk_47.py). worth --now on that day: 90 in 100 of the ploughing is meant for teams and 2 in 100 of that is done by them; ploughing asks 90 hours a head and year, carts are drawn 15 in 100. Merchants hold 11,300 oxen and 27,800 carts for hauling. Oxen cost 47 pounds and 5.6 to rear.

**Cause.** Not found from this side. This version already holds the mend of 'A horse at a mad price' (OPEN.md and mad_prices.md are in the 0.17.0 copy), so it was not enough for a region this large. The stock goes down from the first year: 36,400 horses were made in 1750, 2,469 in 1755 and 363 in 1760, while 17,063, 4,860 and 2,788 were used up. So nobody rears them from 1752 on, long before the price runs away.

**In main.** Not run. Main has no newer mend of it that I saw in OPEN.md.

**Next.** Follow the foals of 1751 to 1756 in the worlds 1749 and 1755: who has mares, what the sum of one more foal says, and what the mares die of. A smoke test: a country that begins with horses still has a third of them after ten years.

## old-owners-keep-all: Rich people who grow old leave the rich and lose their estates, so whoever is last left of an age group has everything.
(fault, severity 4, cause proven; known: new)

**Evidence.** The property owners born in the 1780s were 2,076 grown people at the end of 1843 with 4.26 million pounds a year of rents and shares, and 361 grown people in June 1854 with 5.24 million: 17 in 100 of the people, 123 in 100 of the income (folk_20.py). The same for every ten years of birth over the whole century: income a head beside the mean of all owners is about 0.4 at forty, 1 near seventy, 10 at seventy-five, 20 to 95 past eighty (folk_18.py). In June 1854, 421 people born before 1790 have 6.1 million pounds a year, 28 in 100 of all that owners have, some 14,500 a head. The richest group (207008, Agaterock district, 4 people born in the 1780s) has 107,000 pounds a head. The 58,700 of the same age who 'rest' have 23 pounds a year each from property. The richest 1 in 100 hold 55 in 100 of coin and shares, the poorer half 5.

**Cause.** crates/people/src/learning.rs:547 to 580, rest_at_last. From 54 on a part of every group 'stops working' each year and goes over to those who live on savings, also people who live on property or a business and do not work. The more they own the more of them go (28 in 100 a year at 65, near half at 75). The Pass takes their coin and their own house and leaves out deals and ground, so shares, let houses and leased ground stay with those not yet gone. Only death hands them on (passing.rs:144, hand_down).

**In main.** The same line (learning.rs:590) stands in main and in as-many-as-eat.

**Next.** Whoever lives on what he owns has nothing to rest from: let only those rest who live by work, or let the resting take their part of deals, houses and ground along. Check: income a head by year of birth stays level, and the Gini of wealth is measured again.

## rent-arrears-never-end: Farming families owe their towns' farms 32 million pounds of old rent, more than five times all the coin families have, and sell their own fields because of it.
(fault, severity 4, cause read_in_code; known: Half: land_and_herds.md struck out the farms' own arrears for the same reason. The families' side is new.)

**Evidence.** 16 June 1854, leases of ground from family groups to the farms: rent 8.4 million a year, behind 32.4 million (20.6 at the end of 1843). 257 groups with 360,000 people are more than three years behind and owe 29.7 million (folk_28.py). Group 418392 in Cypresshurst (1,630 people): rent 23,500 a year, behind 1.21 million, on a lease begun in 1848. All families together hold 5.8 million in coin. 847,897 sales of ground are told in the game, 690,397 (81 in 100) with the reason 'behind'. The part of their ground that families own fell from 35 in 100 (1749) to 12 (1843) and 10 (1854) (folk_27.py, folk_34.py).

**Cause.** A landlord strikes out what the town's farms owe him from more than half a year ago (crates/fields/src/owners.rs:193 and 194, WriteOff). For what families owe the farms there is no such rule: held.rs:747 (rents) lowers the rent and takes ground away (line 786), but the debt stays for ever. As long as a payment is missed the family counts as behind, and estates.rs puts its fields up month after month. The largest debts are in newly founded towns (111, 116, 119, 121, 128, 136), whose first leases stand far above what the ground later leaves.

**In main.** The same in both. The only WriteOff in fields is that of the farms' landlords.

**Next.** One rule for both: a landlord strikes out what nobody has. And ask what the first rent in a new town is reckoned from. The 848,000 sales are also a third of all happenings ever told, so it helps speed and the chronicle too.

## first-years-fire-sale: In the first two years landlords sold a sixth of the farmed ground at three years' rent, because the first day gives them a farm hand's purse.
(fault, severity 4, cause read_in_code; known: new. It is a large part of the 'economy adjusting itself' that Stella sees.)

**Evidence.** Sold in 1750 and 1751: 126,900 ha for 38,200 pounds, 0.30 pounds a hectare, of 704,000 ha of fields. The rent then was 0.06 to 0.09. The price was 1.93 in 1755, 15.8 in 1759 and 31 in 1761 (folk_45.py). 59,300 ha of it came from people who live on property because their purse was empty, 67,300 from the farms after 'a bad year'. Property owners begin with 0.76 pounds a head where farm hands have 1.17. Their income is told as 3.6 pounds a head on the first evening and is 41 in the first year. Buyers up to 1755: people of the land 77,800 ha, shop workers 75,200, owners 13,600.

**Cause.** crates/people/src/opening.rs:174 gives each group FIRST_COIN = 1.1 pounds a head (people/src/given.rs:615, a guess) whatever it lives on. crates/fields/src/estates.rs:98 lets a landlord sell when he has less than SELLS_BELOW_MONTHS = 1.5 months of his income in the purse. As soon as his true income shows he falls under that line. The farms' purses are short in the same way. LAND_YEARS begins at 22 and is bid down to about 3.

**In main.** The same (opening.rs, estates.rs and both givens unchanged).

**Next.** Let the first purse follow what a household takes in and what it pays between two quarter days, and tell owners their true rents on the first evening. Check: ground changes hands at 15 to 30 years' rent in 1750 (England, from memory).

## coin-leaves-families: The share of all coin that lies with families fell from 63 in 100 in 1751 to 14 in 1853, while the coin in the country stood still for eighty years.
(open_question, severity 4, cause suspected; known: OPEN.md: dealers hold much coin and are not asked for coin for a works. The long fall is new.)

**Evidence.** Coin with families (living_coin beside money_base): 0.63 (1751), 0.50 (1770), 0.33 (1780), 0.24 (1800), 0.24 (1840), 0.14 (1853) (folk_38.py). A head: 28 pounds in 1760, 13 in 1780, 2.0 in 1853. In June 1854 merchants hold 17.3 million of about 40 million, works 7.3, families 5.8, banks 3.6, councils 2.4. A common labourer's hour fell from 0.124 pounds (1780) to 0.041 (1853), so wages and goods both fell by two thirds.

**Cause.** Suspected: merchants keep coin beyond what their trade needs, and what families lay out for works and goods comes back to them only in part. In June 1854 families put 8.9 million a year into new works, building and houses of trade, and get 5.8 million in shares and 4.8 million when those are wound up. The money side should decide this.

**In main.** Main no longer lets merchants sell to one another, which may change it. Not run.

**Next.** Ask of the 100 largest merchants' purses what the coin is for by their own sum. Falling prices for seventy years are also what empties the works, so look at the two together.

## hunger-without-ground: Who has two hectares never goes hungry, and who has less does, at 3 to 19 in 100.
(open_question, severity 4, cause suspected; known: Hunger is well known (why_they_starve.md); that it follows ground so sharply is new.)

**Evidence.** 16 June 1854, by hectares a household: none 2.7 in 100 hungry, under 0.1 ha 18.7, 0.1 to 0.5 ha 3.9, 0.5 to 2 ha about 3, 2 to 4 ha 0.02, over 4 ha 0.01 (folk_42.py). Of 38,200 hungry people 23,900 live from shop work, 6,900 from a business, 6,300 on savings and 12 from the land. Crosshaven and Torkraal have 14,800 of them. The measure no_bread is 66,500 in 1853, and nobody has been fed by a parish since 1751.

**Cause.** Food is bought by one person in four, out of 1.8 pounds a head in the purse, and food is some 13 times dearer than in 1755 where a labourer's hour is 2.2 times dearer (milk 13.3, meat 13.1, millet 14.7). The law that fed the poor was put to 'nobody' by Stella on day 433 (March 1751), so nothing stands between them and hunger but some 6 pounds a head a year of shared ground rent. Two dates only were looked at: at the end of 1843 it was 6.2 in 100 of shop workers and 1.6 of people on the land.

**In main.** as-many-as-eat works on this. Not compared.

**Next.** Judge hunger in this game knowing that poor relief was off. Live the last year with relief by the parish and count again.

## wage-and-unemployed-told-wrong: The wage on the screens is over twice what is paid, and the 'unemployed' are mostly farmers with time over.
(fault, severity 3, cause proven; known: Partly: the footnote 'like.without_work' in record.toml says idle hours are told as people. The wage is new.)

**Evidence.** wage: 0.107 pounds an hour in 1843 and 0.081 to 0.101 in the months of 1854. Over all running jobs, weighed by hours, it is 0.049 at the end of 1843 and 0.039 in June 1854 (folk_21.py, folk_44.py); iso-run worth says 0.052 for 1844. without_work: 206,000 people, 13 in 100, in 1853. In June 1854 65 in 100 of them live from their own ground, and 35 in 100 of property owners count as unemployed. hours_worked: 1,138 hours a head in 1844 where 652 were worked, and the same excess in 1751 (1,479 and 829), so its course is right and its height is not.

**Cause.** crates/record/src/list/folk.rs:112 weighs the town's price of a trade by all who call themselves of it and do any work, also on their own field: 33,800 seamen where 6,800 full hands are hired, 731 miners with a wage for 22. people/src/telling.rs:104 and 117 turn idle hours into people. record/src/list/country.rs:52 gives everybody who is not idle a full year of work, housework included.

**In main.** The same (folk.rs, country.rs and telling.rs unchanged).

**Next.** Take the wage from running jobs by hours. Tell time over on one's own ground apart from people who stand in the market for hire and find nothing. Take hours from what was worked.

## bench-hours-unsold: Families mean to work twice as many hours at home as they find buyers for.
(missing, severity 3, cause suspected; known: OPEN.md, 'Masters in their own shops', and own_masters.md: putting-out not begun.)

**Evidence.** Seats, 16 June 1854: 715 million hours a year meant for benches, 318 worked; 307 were not sold, 75 were outbid for stuff, 7 lacked coin (folk_11.py). At the end of 1843: 591 meant, 308 worked. 140 of the 318 million hours go into clothes. An hour brings 0.035 pounds at clothes, 0.021 at cotton cloth, 0.020 at yarn, and 0.021 on one's own ground.

**Cause.** Every home makes for its own town and nobody carries work to it. Hours at home between two meals are no ware that a clothier could buy, so spinning and weaving for far markets does not come about.

**In main.** Not there either.

**Next.** Build putting-out: hours at home by trade as a ware, bought by works and merchants who own the stuff. It is the bridge from this country to an industrial one.

## learning-withers: The children of the rich learn no more than anybody's, there have been no students since the 1760s, and the last doctors died about 1840.
(fault, severity 3, cause suspected; known: Students: commits 572c282ea and 22b6bfd2d, schooling.md. Owners' schooling and the end of doctors: new.)

**Evidence.** Years at school of owners: 7.0 (1750), 3.8 (1760), 3.0 (1770), 2.4 (1853); of people on the land 0.8 and 2.1 (folk_36.py). Who can read: 16 in 100 (1750), 69 (1810), 55 (1853). Students in the country: 22 in 1752, 7 in 1760, none in any year looked at after that. Hands counted as doctors: 854 in 1780, 60 in 1810, 1 in 1840; their hour cost 0.35 pounds in 1780 and 3.23 in 1830.

**Cause.** learning.rs, plan_school, weighs school by what a trade will pay, which means nothing to a child who will live on rents, and the habit of the parents fades with each newcomer among the owners. For students main says what was wrong: they bid all their coin into the price of a place and starved (learning.rs, would_give).

**In main.** The students' mend is in 0.17.1; the school of the rich is unchanged.

**Next.** Look in a run of main whether doctors live past 1800. School could also be a want in itself of those who have everything else, by the same worth of a coin as other wants.

## fields-do-well: The fields did well: a hectare and a field hand both bear clearly more than in 1755, with nothing scripted.
(works_well, severity 4, cause suspected; known: new as a figure)

**Evidence.** Plant food in million kilocalories a hectare of field: 1.46 (1750), 1.60 (1755), 2.41 (1790), 2.09 (1853); a field hand: 8.9 (1755), 11.8 (1790), 10.8 (1853); hectares a hand stay near 5; soil goodness 0.27 to 0.28 (folk_43.py). In a hot country people come to live from oil palms (the largest crop of all), millet, groundnuts, bananas and cassava, and little wheat, as one would expect there.

**Cause.** Choice of crops by what the ground bears and what sells, and people who go where ground feeds them.

**In main.** No change to crops seen.

**Next.** Keep. It is the reason why the region feeds four times as many people at all.

## shares-settle: Without any script the country finds a lasting division of income and of ways of living, and wages stay near what an hour is worth at home.
(works_well, severity 4, cause read_in_code; known: new for so long a game)

**Evidence.** Shares of income in 1800, 1820, 1840 and 1853: wages 16, 15, 16, 14; own business 56, 52, 51, 56; rent 16, 15, 15, 15; shares 5, 6, 6, 4; relief 7, 12, 12, 11. People on the land 71, 71, 70, 70 in 100 in 1810, 1820, 1840, 1853. The poorer half's part of income stays at 29 to 33 in 100 from 1770. A farm hand's hour in the middle town of June 1854 is paid 0.024 pounds, an hour more on one's own ground bears 0.019, a servant's is 0.021. Saving and building go together: 8.5 and 7.3 million pounds in 1830, 8.6 and 7.5 in 1840, 4.4 and 5.1 in 1853.

**Cause.** Hours go to whatever brings most, across hire, bench and field (people/src/working.rs, offer and week).

**In main.** working.rs was not touched as far as I saw.

**Next.** Keep this as the base against which later mends are held.

## rent-law-works: The law that shares out ground rent does what it says: every person gets the same, and it is a tenth of what people live on.
(works_well, severity 3, cause read_in_code; known: new)

**Evidence.** Law 7 to 'everybody' on day 2164 (December 1755), by Stella. In 1853 18.1 million pounds of taxes were paid, 8.6 of them by owners out of 16.6 million of income, and 16.6 million came back as relief, 5.2 to 5.8 pounds a head in every way of living. The poorer half's part of income is 29 to 33 in 100 through the century. It began to matter only from about 1770, when rents had risen.

**Cause.** law.rent_to_all, crates/state. Nearly all the government action one sees in this game is this one law; 2,600 people work for the state in 1853.

**In main.** Not looked at.

**Next.** Keep. Compare with the same region without her laws, to know what they did.

- SHE SAID: The first years are the economy adjusting itself, since it does not begin near an equilibrium -> right: In ten years ploughed ground more than halved (field land 704,000 ha in 1750, 307,000 in 1760), wages went from 35 to 24 in 100 of income, and a sixth of the farmed ground was sold off in two years at three years' rent. Part of that comes from how the first day is laid out: owners begin with 0.76 pounds a head, and the first plan has far more crafts than anybody then buys. Pottery made fell from 45 to 14 kg a head by 1755.
- SHE SAID: After 50 to 100 years it settled -> right: From about 1810 the ways of living and the sources of income hardly move. But the level kept sinking: at the first day's prices a head used 4.5 pounds in 1751 and 3.3 in 1844.
- SHE SAID: Some amount of rent bearing -> right: 15 to 16 in 100 of all income from 1800 on. More than half of it goes to 1 in 100 people who live on property, and they pay about half of their income in taxes.
- SHE SAID: Some amount of government action -> partly: 11 to 12 in 100 of income is relief since 1820, but nearly all of it is her own law on ground rent, collected and handed back evenly. The state employs only 2,600 people in 1853, and nobody has been fed by a parish since she put that law to 'nobody' in March 1751.
- SHE SAID: People making things at home still was the major component -> partly: The part of income that is their own business is the largest, 51 to 59 in 100. But most of it is food from their own fields. In 1844 a head gave 300 hours to its own ground and 159 to a bench at home, and benches made 10 in 100 of what was made.
- SHE SAID: There was a big chunk of wages too -> wrong: 14 to 16 in 100 of income since 1800, down from 35 in 1750. Hired hours are worth some 189,000 full hands of 1.57 million who could work in June 1854.
- SHE SAID: It did not feel heavily industrialised -> right: 28,571 hands in works in 1853, 2.1 in 100 of those at work, with no steam at any time. Works add 5 to 6 in 100 of output at the prices of the day.
- SHE SAID: Population was growing -> right: 651,000 in 1750 and 2.84 million in 1853, about 1.4 in 100 a year. That is at the top of what was usual, and growth is slowing: births 105,700 and deaths 75,300 in 1853.
## Oddities
- The first tables held December alone for the years 1846 to 1853; hl.py was mended at five to midnight (it now reads laid2). All my yearly figures were run again after that. The right values for 1853 differ from the first look: hungry 78,000 (not 114,000), output a head at steady prices 6.65 (not 5.9), real wage 0.94, price level 7,436, without work 13.3 in 100.
- A miner's hour is priced at 1.3 to 1.5 pounds from 1760 to 1853, some 30 times a labourer's 0.04, though 10,100 people live in miners' households and jobs for 22 full hands exist. A fitter's stands at 0.66.
- 3,348 job promises by firms with no hours in them are still running, some since 1754 (deals: Job, from Firm).
- Leases of ground from farms to landlords grew to 973,000 running promises in 1854 (735,000 in 1843, 197 on the first evening), about a third of all running promises: every estate is cut into one promise for each part.
- People with over 2,000 pounds a year each (1,162 of them) have the want of warmth met 12 times over what is called enough, single groups of three to six people up to 215 times, in a hot land. That may be the slow mean of a group that has just shrunk.
- Oxbury (town 28) let a room for 155 to 1,700 pounds a month in most years I looked at from 1800 to 1853, while its lanes cost 1 to 42 in most of them. It has some 1,600 to 2,700 rooms.
- larder, weeks of bread in the house, reads 5,699 weeks in 1750 and 89,750 in 1790: a division by next to nothing in some town.
- The state hands back nearly all it takes and still owed 21 million pounds in 1830, though it spent only some 2 million a year more than its taxes then.
- Books and newspapers are 0.42 of the 3.29 pounds a head that homes used in 1844 at first-day prices, because they began at 4,451 pounds a tonne. Leave them out and what homes use fell by over a third since 1751.
- Vegetable oil is 935 of 2,670 kilocalories a head and day used in 1853, and all grain together some 500. That is much oil even for a palm country, and 5 in 100 of all that is made spoils as oil.
- Families' ground is 6.2 hectares a household on the land, 6.3 at the end of 1843; the middle one has 5.2 and a tenth have under 3.1.
- Group 207011-style old names stay for good: places, purses and groups of the dead are kept, 459,781 groups for 5,644 with people in them.