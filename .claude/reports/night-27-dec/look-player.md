# look: player

## The story

1750 to 1759: the paper is worth reading. It tells first quays and a first reservoir, the player's four laws and the 36 ideas she taught to Ochreford (town 31). The Banks chart shows loan interest climbing from 4 to about 16 in 100 by 1762. 1760 to 1799: towns grow and harvests fail at Hollowferry and Windheath, but runs on small banks already push other news out: 89 of the 153 items that slid in during these 40 years were 'Long line at the bank of ...'. 1800 to 1819: the paper still names hungers (10,490 dead round Edraspring in 1807, 20,135 in the region in 1815). That is the last time it gives a number for the whole country. 1820 to 1854: all 89 items that slid onto the screen were queues at a bank. Meanwhile 11,600 to 24,800 people a year died of hunger from 1843 on, and nothing told the player the total. 1840 to 1853: the interest chart runs flat at 10 to 11 in 100 and looks like a country come to rest, while the banks behind it that quote a loan rate fall from 67 (1840) to 40 (1850), 14 (1852) and none for the year 1853. On 31 December 1851 the Bank of Windheath shuts owing 18.2 million pounds, some 44 in 100 of all coin; neither the news page nor the chronicle mentions it. Another 31 banks shut in 1853, and in June 1854 eight are open and 71 shut. On the last day the land is beautiful and looks prosperous, and the opening screen shows no sign that anything is wrong. Whoever knows where to click finds much of it: the card of Leofwater says in red that 3,428 people go hungry, 'Lives' says hunger is 22 in 100 of all deaths, and 'Idle money' says 40 in 100 of the money lies still. Behind the list of the richest firms stands something no screen explains: foundings given up between 1756 and 1814, never cleared away, now holding millions.

## news-is-only-bank-queues: From 1820 to 1854 every one of the 89 news items that slid onto the player's screen was 'Long line at the bank of ...', because the size of that one kind of news has no upper end.
(fault, severity 5, cause proven; known: new (nothing in OPEN.md or ROADMAP.md))

**Evidence.** Pictures a/news.png and f/news_1843.png show the page: for 1849 to 1854 only bank queues and two hungers, for example 'Long line at the bank of Elmley, 6,939 pounds is lent out, and 2.76 was in the till'. The tooltip of one says '4,091 times an ordinary one of its kind' (e/m_works_near.png). I repeated the program's sum for all 2.46 million happenings (py/SEEN_news2.py, SEEN_news3.py; I judged 'first of its kind' more simply than the program does, and the result matches the pictures for 1849 to 1854). Of 381 items that slid in over 105 years 238 are bank queues; from 1800 on 137 of 142; from 1820 on 89 of 89. Weights of this kind reach 636,120, against at most 201 for a hunger and 6.2 for a bank failure. The chronicle keeps 44 great events and 22 of them are bank queues, exactly the two allowed in each decade (text of the page: e/chronicle_tree.jsonl).

**Cause.** crates/banks/src/fail.rs:690 to 698: weight = coin asked for / savings still on the books (at least 1 pound) x 10. Once savers have asked, the savings left can be near nought, so the share goes far above one: in 995 of the 2,651 queues large enough for the paper more was asked for than was saved. crates/record/src/papers.rs `size` and `slides` then compare every piece of news with the 40 largest of the ten years before. The queues lift that threshold from 1.6 (1750) to between 2.9 and 4.2 (after 1800), which even the largest hunger (3.87) hardly reaches.

**In main.** The same lines stand in main and in as-many-as-eat (fail.rs:690 and 698, papers.rs:88).

**Next.** Weigh a queue as other news is weighed: by how many savers stand in it and what part of their living lies there. The share must be asked for / (asked for + still saved), which cannot exceed one.

## greatest-bank-failure-untold: The largest bank failures, 26.2 million pounds in 1769, 19.7 million in 1792 and 18.2 million on 31 December 1851, reached neither the headlines nor the chronicle.
(fault, severity 5, cause proven; known: new)

**Evidence.** py/SEEN_k.py and SEEN_l.py list all happenings 'banks.shut'. Windheath, day 37,229, owed 18.22 million pounds of some 41 million coin in the country; deposits fall from 46.4 million (November 1851) to 21.6 million (January 1852). Its weight is 5.08. A bank of town 12 that owed 0.49 million has 4.74, almost the same. The chronicle keeps only 'Savers lose at Hildbridge' (1766) and 'The bank of Hildbridge breaks' (1775). a/news.png shows 1851 with a queue at Elmley and a hunger, and no Windheath. On the Money page the failure is only a row in pale red; the bank's own card says it well ('It has failed', owed 18.2 million, paid out 12.4 million).

**Cause.** crates/banks/src/fail.rs:526: weight = (5 + 5 x share lost) x claims in pounds / (claims in pounds + people of the town). Pounds are set against heads. With prices tens of times those of 1750 every bank comes out at one, so its size no longer counts, only the share lost (1.6 in 100 here). On top of that the threshold was lifted by the queues.

**In main.** crates/banks/src/fail.rs is not changed between 0.17.0 and main (git diff). The branch was not looked at for this line.

**Next.** Count the savers who lose and how many weeks of living they lose, and pass that through the same people scale as hunger. Money set against heads needs the wage of the day between them.

## given-up-foundings-own-millions: 72 works that were given up before they opened, some in the 1750s, were never folded up and now own 5.07 million pounds: 7.3 in 100 of all coin and 7.9 in 100 of all savings.
(fault, severity 5, cause proven; known: new; ROADMAP.md B8 speaks of coin lying in half built houses, which is another thing)

**Evidence.** The Firms page opens with them (a/mo_firms.png): Haycliffe 670,000 pounds, profit 0, one works; 19 of the 30 richest firms are such. Haycliffe's card (b/works_haycliffe.png) says 'Being built since 1776' and below 'abandoned before it was finished, 1778, no one would lend enough to start'. State of works 12199: state Rising, no walls, one step still coming (charcoal kilns, project None, since day 9842), purse 673,838 pounds, savings 66,045; at the end of 1843 it had 3,620 in coin and 477,508 in savings. All such works older than ten years (py/SEEN_f.py, SEEN_h.py): 1843 62 works with 57,000 coin and 3.35 million savings; June 1854 72 works with 3.03 million coin and 2.04 million savings. All households together have 0.68 million in savings. I lived eight days on: Haycliffe and Presfield did nothing but draw 5,734 pounds from a bank (pictures/follow.log).

**Cause.** crates/works/src/begin.rs:164 to 169 enters each step of a founding (furnace, kilns) as coming, first without a project. When the main project is given up, crates/works/src/hear.rs:483 to 506 takes away that one step and folds the works up only if nothing else is coming. The second step never got a project, so nobody ever gives it up and the works waits for ever. That its savings grew by interest over 75 years and were drawn out in the bank crisis of 1851 to 1853 is my reading of the two states and of the savings deals (since 1777 and 1809), not followed day by day.

**In main.** The same line hear.rs:506 in main and in as-many-as-eat.

**Next.** When the plant a founding is for is given up, its other steps are called off with it, the works is folded up and the founders get their unspent coin back. A check: no works may be 'being built' without a project under way.

## hunger-has-no-total-and-no-alarm: 18,063 people died of hunger in 1853, more than one death in five, and no headline, no number on the front screen and no column of the town list says so.
(missing, severity 4, cause proven; known: new as a matter of the screens; the hunger itself is known)

**Evidence.** died_hungry of the region is between 11,600 and 24,800 in every year from 1843 to 1853. The headline for the whole region ('hunger took 20,135 lives in the region') appeared once in 105 years, on 30 June 1815. The Towns page says 'Died 77.9k' and 'Refugees from hunger 4,596' but not what they died of. Its list has people, real wage, growth and main good, and is ordered by people inside the town, so Leofwater (0 inside, 26,551 round it, 3,236 dead of hunger in 1853) stands last. The number is there only two clicks deep: People, Lives, 'Hunger 22%' (e/p_lives_region.png).

**Cause.** crates/record/src/marks.rs:359 onwards: a hunger of the region is told only when it is over or passes marks from 5 in 100, and only from 1 in 100 of the people dead in a year. 18,063 of 2.84 million is 0.64 in 100, so a hunger that never ends is never told. The front screen shows only the number of people.

**In main.** SHARE 0.01 stands the same in main and in the branch.

**Next.** A standing line beside the date for what is wrong in the whole region now, as each card already has at its top: hungry, dead of hunger in twelve months, banks shut. A hunger that goes on is told each year it goes on, with its sum.

## rates-look-stable-because-banks-vanish: The calm, converging bank rates are an average over the few banks that still quote one; the chart does not show that nearly all lending had stopped.
(display, severity 4, cause proven; known: new)

**Evidence.** Chart in a/mo_banks.png: loans, venture and interest meet near 10 in 100. Behind it (py/SEEN_l.py, banks with a value in the year): loans 67 banks in 1840, 40 in 1850, 14 in 1852, none in the yearly page of 1853; venture 38 in 1766, 16 in 1790, 4 in 1820, 7 in 1840, 1 in 1852. In June 1854 eight banks are open, three quote a loan rate and three pay savers while they lend to nobody; 71 are shut. The bank table under the chart shows a dash for 'Venture' in every visible row and for 'Loans' in all but two. Banks' own capital turns to minus 1.76 million pounds in 1853, and no chart on the page shows it.

**Cause.** crates/record/src/list/money.rs:89 to 91 and 132 to 134: only banks that serve and ask more than nought are counted, weighed by what they had lent before. A bank that stops lending leaves the average instead of moving it. It is also the rate that is asked, not the rate of loans that were made.

**In main.** crates/record/src/list/money.rs is not in the diff between 0.17.0 and main.

**Next.** Draw new loans of the year in pounds and the number of banks that lend beside the rates, and let the line end where nobody lends. The rate should come from loans that were really made.

## idle-works-give-no-reason: Most works that stand idle do not say why: 'for want of buyers or of something it needs' is all that 8,475 works below capacity tell the player.
(missing, severity 4, cause read_in_code; known: in part: stella_plays_0.16.md, 'the in-use percentage is 0% for a lot of them' and G13 (no page leads to the missing link))

**Evidence.** Acid works in Mangobank (d/tip_below.png): 1.9 hands, 7.8 in 100 of capacity, 78,300 pounds profit a year, margin 62 in 100, no red line. The tooltip of 'Below capacity' is that one sentence. Counting what the card can say (py/SEEN_works.py: a good it lacks, or hands it lacks): no such reason for 3,323 of 8,475 below capacity, 2,673 of 3,546 cold and 922 of 1,186 derelict. The third reason, dear transport, I could not count, so the true numbers are somewhat lower. The map 'Works and mines' draws squares by hands, so idle works nearly vanish; no map or list shows them by capacity used. The sum for the region does exist ('Works in use': 0.24 in 1750, 0.05 in 1770, 0.07 in 1853) but deep in 'The country in figures'.

**Cause.** crates/works/src/card.rs:45 to 58 and the dear road below it know three reasons only. That nobody buys, that a run would not pay, that there is no coin, or that it was built too large is not said, though the works weighs these every week.

**In main.** The tooltip is the same in main and in the branch; card.rs of works was not compared line by line.

**Next.** Let the works write down each week which limit stopped it and show that one as the red sentence, with the number. Then a map and a ranking of works by unused capacity with the reason as colour.

## self-employment-is-farming: What she remembers as people making things at home is a bar called 'Self-employment', and 86 in 100 of it is earned by farming families on their own fields.
(display, severity 3, cause proven; known: new)

**Evidence.** a/money.png: wages 21.2 million pounds (14 in 100), self-employment 82.1 (55), rents 22.9 (15), shares and interest 6.0 (4), pensions, relief, family 17.7 (12). Summed again from the groups on the last day the five come out the same (py/SEEN_o.py). Of the 82.1 million, 70.5 goes to people who live off the land, 7.5 to people of shops and works and 4.1 to all others. So craft and trade on one's own account is about 8 in 100 of all income.

**Cause.** words/en/people.toml:92 and the chart keep one's own field, bench and shop in one bar; only a tooltip says so.

**In main.** The word is not in the diff between 0.17.0 and main.

**Next.** Two bars: farm income, and own shop or trade.

## land-dividend-called-relief: The page of the government says 15.5 million pounds a year go to 'Relief', though the law says nobody is fed; the money is the land rent that her own law of 1755 shares out by head.
(display, severity 3, cause read_in_code; known: new)

**Evidence.** d/g_taxes.png: spent 19.4 million pounds, of it 'Relief' 15.5 million. a/government.png: 'Who is fed when they cannot buy: nobody, 1751' (edit on day 433) and 'Who receives the rent of the land: everybody, by head, 1755' (edit on day 2164). The tooltip of Relief says 'For those who cannot buy what they need'. The same money is most of the bar 'Pensions, relief, family' (17.7 million, 12 in 100 of income), which is probably the government she remembers. State debt 10.3 million.

**Cause.** crates/state/src/visits.rs:203 to 209 pays the rent that is everybody's with Why::Relief; there is no kind of its own for it.

**In main.** The same line in main and in the branch.

**Next.** A kind of its own, 'Land dividend', in the books, on the government page and in the income chart. Such a shared rent and poor relief do opposite things in a hungry year and should be seen apart.

## chronicle-compares-money-of-two-ages: The chronicle says output rose from 6.72 to 138 million pounds; at steady prices output per head fell from 10.3 to 5.9.
(display, severity 3, cause read_in_code; known: new)

**Evidence.** a/chronicle.png sets 1750 beside 1854: output 6.72M and 138M, rent 0.095 and 25.15 a hectare, transport 0.011 and 0.18 a tonne-km, all in the money of the day, with no word that the price level went from 177 to 8,752. output_head_steady is 10.31 in 1750 and 5.90 in 1853. 'The country in figures' has the right line (Real output 19.9 million pounds of the first year, b/figures.png), but only behind a button of the Money page.

**Cause.** crates/record/src/chronicle.rs, list ASKED: `output`, `carriage` and `rent` are taken as they are.

**In main.** chronicle.rs is not in the diff between 0.17.0 and main.

**Next.** Real output per head in place of output, rent and transport in days of a labourer's wage, and beside each whether that is better or worse.

## ninety-years-cannot-be-seen-again: Looking back to any year from 1751 to 1842 shows the land and the cards of December 1843, because the ten last years alone fill the room a game may take on the disc.
(fault, severity 3, cause proven; known: new (nothing in OPEN.md); the honest line on the screen is there on purpose)

**Evidence.** g/look_1800b.png, June 1800: 'Of 1800, as it was written down. The rest is of December 1843.' In years/ of the save lie 1749, 1843 and each year to 1853, 690 to 810 million bytes each, and nothing between 1749 and 1843; the folder has 9.9 GB. To see June 1751 exactly the game lived 530 days again, which was under half done after some three minutes on three threads.

**Cause.** crates/game/src/cellar.rs:49 to 51 and clear_away: 8 GB at most, and the last ten years are never thinned. At 0.7 GB a year those ten take all the room, so every older year goes. The comment there calls the 8 GB a guess.

**In main.** The same two constants in main; crates/game is not in the diff.

**Next.** The size of a year is the cause: 1.38 million open purses for 5,740 groups and 3.1 million promises. Until those shrink, keep one year in ten for ever and thin the last ten first.

## last-ten-years-look-wild: Every chart seems to break into turmoil ten years before the present, because the last ten years are drawn by months and all earlier ones as yearly means.
(display, severity 3, cause proven; known: new)

**Evidence.** Visible in a/mo_banks.png, b/p_needs.png (hungry), b/good_millet.png and b/graphs.png (fruit): a smooth line to 1844, then a thick zigzag. For 'hungry' the spread beside the mean is 0.45 by months and 0.30 by years over the same nine years, for the real wage 0.13 and 0.09, for the loan rate 0.06 and 0.03 (py/SEEN_n.py). It also hides that earlier decades were as rough within the year.

**Cause.** crates/record/src/fold.rs:16 keeps months for ten years; crates/record/src/ask.rs:225 puts yearly and monthly pages into one line.

**In main.** fold.rs and ask.rs are not in the diff between 0.17.0 and main.

**Next.** Over all years or fifty draw one value a year to the end; months only in the view of ten years. Keep the lowest and highest month of each year, so that old years can have a shade as well.

## lists-cover-a-day-or-two: The page 'Failed' reaches back one day, since it holds 60 entries and some 50 firms fail each day.
(display, severity 2, cause proven; known: new)

**Evidence.** The last 60 failures are all of 15 and 16 June 1854 (py/SEEN_k.py). a/mo_failed.png: thirteen entries in a row say 'A merchant in ... went bankrupt, and someone else has taken over the business. It owed more than its goods and its money were worth', without a sum or a day. FirmFailed is told 18,464 times a year on average from 1843 to 1853. 'Everything' in the news holds 150 entries, back to 31 March 1854, among them 'The bank of Edrawaters loses 0.053 pounds' (a/n_all.png).

**Cause.** crates/screens/src/pages/money.rs:246, take(60) of the newest, unsorted by size; the ending of a tiny merchant is told like that of a great house.

**In main.** The same line in main and in the branch.

**Next.** Show failures of a year by what was lost, with the small ones as one line with their number and sum. Why some 10,700 merchants fail in a year (1853) is a question for the side of trade.

## cost-to-make-is-absurd: The card of a good shows costs that cannot be believed beside its price, such as millet 0.0051 pounds a tonne against 45.53, and explains gaps of 80,000 pounds by carriage.
(number, severity 3, cause suspected; known: the price of horses: .claude/reports/stella_plays_0.16.md; the cost of field goods and the sentence: new)

**Evidence.** c/m_price_millet.png: Edraspring, cost to make 0.0051 pounds a tonne, 0.06 hours of work in a tonne, price there 24.62. b/good_horses+good_millet: a horse in Windheath costs 223,000 pounds, to make 23.12, 'profit margin +223,055', and 'In Whitestead it costs 143,640. Bringing it the 32 km takes the rest'. Over the region in 1853 29 of 271 goods sell for more than ten times their cost, horses 1,826 times, camels 495 times.

**Cause.** For horses and camels the price itself has run away. For millet I suspect that the cheapest known recipe counted is only a last step and not the growing. The sentence comes from words/en/trade.toml:39 and is said whatever the gap is.

**In main.** Main added a line to this card with what users pay (use_price); the cost and the sentence are unchanged as far as the diff shows.

**Next.** Work the cost of one field good through by hand and see which part is missing. The sentence about carriage only where the reckoned carriage really fills the gap; otherwise say that nobody brings it, and why.

## debt-of-the-state-is-called-region: The card of the largest bank lists its eight largest borrowers as 'Region' eight times; it means the state, which is why the bank fell.
(display, severity 2, cause proven; known: new)

**Evidence.** b/bank_open and bank_shut: 'Region owes 253,975', 'Region owes 237,998' and so on. The two banks of Windheath have lent 5.18 and 5.09 million pounds, and the state owes 10.3 million. The same card says 'Committed to building projects 333M', eight times all coin in the country, and an interest rate for secured loans of 9 in 100 where the list of banks shows a dash. That the state's debt brought the bank down is my reading of the sums, not a proof.

**Cause.** crates/banks/src/say.rs:175 gives Thing::Region for Party::State.

**In main.** The same line in main and in the branch.

**Next.** Name it 'The government', add its loans up in one line and link it to the page of taxes. The 333 million is for the side of banks to look at.

## save-says-november-1856: The small file of the save says the game was left on 3 November 1856, while the last state in it is of 16 June 1854.
(open_question, severity 2, cause suspected; known: new to me; whoever made the copy may know)

**Evidence.** In the file 'game' of the copy the day is 38,996 (3 November 1856), written on 26 December 2026 at 18:30, with 0 people. Opened as it is, the program fetches 16 June 1854 and begins to live 870 days again; it was at 28 June after a minute and a half on three threads. The numbers of the files in years/ jump from 305 to 320, about as many as two and a half years take, and a file '000322-gathered.rest' is there that no version of the code writes. For my pictures I set the day back in my own copy (py/SEEN_sheet.py).

**Cause.** I suspect the copy was put together by hand from a save whose last files were damaged or lost. I did not look at the original, as told.

**In main.** Not looked for.

**Next.** Whoever made the copy should say what was in the original. If the years to November 1856 were lost by the program itself, that is a fault that eats a player's evening.

## cards-and-land-work: The cards of a town and of an idea, the box 'Idle money' and the land itself are right and should be kept.
(works_well, severity 4, cause read_in_code; known: design page 18)

**Evidence.** Leofwater's card (b/town_leofwater.png): in red '3,428 people are going hungry', '21% of the workers have no work to buy it with', '4,796 people can't afford bread', 'No poor relief here', life expectancy 4. The high-pressure engine (d/idea_engine.png): known by nearly all towns, hardly used, 'Why the rest do not: would not pay 92%'. 'Idle money: 40% of all money. It buys nothing and is lent to no one, so others earn less', by holder (merchants 10.1 million pounds). Looking back says honestly what is of which year. A click on 'Because' lines leads to the year. From afar and near the land is lovely: harbour, market stalls, fields that follow the hills, dry country at Leofwater, desert at Ochreford (c/s_*.png, crop/streets.png). The automatic check found three shortened town names on all twelve pages I ran it on, and one false alarm.

**Cause.** What is wrong stands at the top in a sentence with its reason (design page 18). It works wherever it was carried out.

**In main.** Unchanged as far as the diff shows.

**Next.** Give the region the same card: what is wrong in the country now at the top, each with its reason and a link.

- SHE SAID: It settled into a state with some rent, some government action, a big chunk of wages, and people making things at home as the major component. -> partly: The chart she saw is real: on the last day 14 in 100 wages, 55 self-employment, 15 rents, 4 shares, 12 pensions, relief and family, and the shares hardly move after about 1800. But 86 in 100 of 'self-employment' is farming on one's own field, and craft and trade at home is about 8 in 100 of all income. The government part is mostly the land rent that her own law of 1755 shares out by head, shown under the name 'Relief'. Wages were 14 in 100, not a big chunk.
- SHE SAID: The savings, loan and venture rates were quite stable, or converging, and reasonable. -> partly: The three lines do run together near 10 in 100. They are averages over the banks that still quote a rate, and those fall from 67 (loans, 1840) to 14 in 1852 and none in the yearly figure of 1853; venture rates come from one to nine banks after 1840. The calm is that of the few who are left, while the largest bank shut at the end of 1851 and 71 banks were shut in June 1854. The page did not tell her.
- SHE SAID: Lots of works were not up to capacity and just sat on the land, and were not recycled. -> right: In June 1854, of 16,255 works that stand, 1,718 run, 8,475 are below capacity, 3,546 cold, 1,186 derelict and 1,330 being built. It is worse than she could see: 72 of those 'being built' were given up more than ten years ago, most of them long before 1840, and own 5 million pounds. For many of the others the card gives no reason.
- SHE SAID: Population was growing, at least from what I could tell. -> right: 651,000 in 1750 and 2.84 million in 1854, about 1.5 in 100 a year from 1800 to 1821 and 1.1 after. What the front screen does not say is that hunger took between 11,600 and 24,800 people a year from 1843 on.
- SHE SAID: Trade was happening, which was good. -> partly: The traffic map shows full roads round Edraspring and busy sea lanes. The price map shows how little it evens out: on the same day millet costs 15 pounds a tonne in Cloverwood and 183 in Stonefield, and a labourer's real wage is 0.17 in Crosshaven and 2.1 in Hildhaven.
## Oddities
- Map 'Bread in the larder': Lowfell has 1.7 million weeks in store and the scale runs from 2.5 to 570,000 weeks, so all other places look alike. Its yearly value for 1853 is 23 weeks (c/m_larder.png).
- People page: 35 in 100 of those who live on rent and shares are 'Jobless', and 76 in 100 of 31 drivers in a country without railways; the tooltip says 'those who look for work and find none'.
- A miner's wage is 1.17 pounds an hour with a 'real wage' of 59, beside a labourer's 4.1p and 2.06; his income is lower than the labourer's (30.53 against 36.31 pounds a year).
- Leofwater, a hot dry coast, imports reindeer (11 in 100 of its imports).
- The Towns page counts 55 towns, the Ideas page '76 towns': 21 posts are left out of one and not the other.
- 'Who holds the money' uses six colours for 17 holders, so farmers, merchants and banks are the same blue. One row reads '27,7931 in 1,500', two numbers run together.
- 'The most a lender may take: as agreed' and other laws of 1750 to 1755 are her own edits, but the page of laws does not mark them as made by hand.
- Idea card: the bars 'Middling works 100%, Small shops 4%, Large farms 54%' stand under no heading, so they read as if all middling works had a steam engine.
- Caldton's card: the label 'Recipe' breaks into 'Reci-pe', and 'Machines added: Machinery' stands five times.
- Haycliffe's card shows a margin of 99.7 in 100 for a works that was never built, and 'Price the founder hoped for: 0.98 times as much'.
- Names of cohorts leak into the news: 'The land, Great Gazellekraal, born from 1790 cannot pay 430,193 pounds'.
- Looking back to 1843 or 1800 the marks of great events vanish from the timeline and only the edits stay (f/first_1843.png, g/look_1800b.png).
- Two measures of prices part company: the price level rises from 5,223 (1800) to 8,752 (1853), while the deflator falls from 1,530 to 696.
- Bank of Edraspring pays savers 10.5 in 100 and asks 9.9 for a loan; in 1843 another Edraspring bank paid 14 and asked 11.
- Fruit is the largest good of the country, 851,000 tonnes or 300 kg a head a year; millet, barley and maize together are 55 kg a head.
- The government page dates a law 'A house in the way of a railway' to 1845; there has never been a railway.
- 'Hard times' are shaded on the real output chart up to about 1849 and not after, though 1851 to 1853 are the years of the bank failures.