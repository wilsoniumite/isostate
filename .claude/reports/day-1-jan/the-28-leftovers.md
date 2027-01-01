# What became of the 28 leftovers of the second fleet, 1 January 2027

Four menders, each with a second reader. Merged as `piece/mend3-*`, FORM 84. Everything below is in the words of the second readers, whose reading is the later one.


## fields

- **300, mended** (77c22f28d): Real, and the mend holds after reading it through to the market. Boats and harvest make one bid, hands already hired are not asked for twice, and whoever is hired goes to the boats first. Farms in harbour towns ask for many more labourers in July and August, so harvest wages there may rise a little.
- **301, mended** (0fb834518): Real. I held it against the herds of daily life: milk, meat, veal, old beasts and the killing are now counted alike in both. Later starts begin with fewer beasts. The mender's worry that it brings hunger in 1990 is not borne out by three more kinds of luck (see left_open).
- **302, mended** (c60bcd139): Real for makers and works; one function counts the years for them and for farm machines. The place left alone in fields/src/taking.rs is no fault, since no crop in the facts takes two ideas. Only starts later than 1750 change.
- **303, mended** (85b9d4b2b): Real. I checked price, number, feed and the winter's work by the head, and they agree. Nothing changes until better breeding is known. It rests on reading; no carrier was watched breaking in steers.
- **304, mended** (4cfcbfe55): Real. The kept number fades at the same pace as what the books have as used, in every town that is alive, so nothing piles up. Oil seed is covered as well, because beasts eat it. Seed that no beast eats (cane, cotton, dyes, vegetables) is still counted twice. Corn and oil seed are reckoned a little less scarce.
- **305, mended** (54e083833): The first mend (575e2a363) cured the huge pond, but still counted larders that fill up once as a custom of every month. It also sized a pond by what was sold at the dear price, so the catch stood still at 3.5 tonnes a year while fish cost some ten times its making. Farms now ask cost::more, as founders do, and what others bring to market is counted as theirs (8d7fd9f85). In that country the catch is 19 tonnes in the fourth year and 24,000 to 55,000 pounds of plans stand waiting, where 422,000 had stood.
- **306, mended** (5125a6e69): First half real and mended, but the mend had a slip: where a field was sown before its weeks were over, hands were asked at once to plough all of it again, for some ten days each autumn and spring. That is put right in 62110aff8 with a unit test. Second half (a harvest made by hand, on meadows and orchards) is left for the manager, since it needs a new kept field.

### Left open

WHAT I CHANGED (three commits of my own, nothing taken back)
- 62110aff8, for 306: no ploughing is asked for again just after sowing. When ground is opened ahead is said in one place (Slot::opening), for the day's work and for the hands asked for.
- 54e083833 and 8d7fd9f85, for 305: the farms' ponds, boats, greenhouses and ice houses are sized by cost::more. Market::room there has a twin, room_of, for somebody who already sells a part; for founders the sum is unchanged.

TO DECIDE
1. Commit 36d3c28dd was not on the list. The slip is real: a name was hidden by another, so an hour on a family's own field seemed to bear about twice what it does. I kept it. New land with and without it, six kinds of luck, seven years: 1,027 and 996 deaths, 5,591 and 5,661 people, which is within the luck. It can be taken out by itself.
2. The second half of 306 needs a field of its own on Slot, which changes the save.

HUNGER IN 1990: NO REASON TO HOLD THE BRANCH BACK
- Planet 7, 60 by 80 km, one year, lucks 1, 2 and 3: 343, 41 and 25,300 hungry before all mends; 226, 0 and 984 now.
- With the mender's two runs (0 and 0 before, 37 and 713 after) luck decides far more than the mend does. Later starts stay shaky, as open/FIRST.md says.

LINES IN FILES OF OTHER SHARES
- works: src/taking.rs, src/edit.rs, src/given.rs.
- trade: src/carrier.rs, src/manger.rs.
- cost: src/taking.rs, feed.rs, acres.rs, given.rs, lib.rs, and now more.rs.
- treaties/land-and-farms.md, entry 222.
A clash is most likely in works/src/given.rs, trade/src/carrier.rs and cost/src/more.rs.

WHAT STILL WORRIES ME
- Ponds often stand without hands. In planet 5 with luck 2 a pond had none in most of the weeks I looked at, though fish brought some fifty times what a run costs: farm hands mind it only when the fields leave them time. That is older than this branch and could be the next circle.
- In the same luck the catch rose to 30 tonnes and fell to 1 the year after. The program before all mends does the same (44, then 0). I did not find the cause.
- Ground for winter corn in the south is not yet partly open on the first day, though it would be in life. The farms catch up within weeks, so I left it.
- works/src/taking.rs, in_mind, asks only for the newest idea of a way. I did not look into it; it is the mender's find.

NOT TRIED
- No long lives.
- No greenhouse or ice house was seen being built: in the one life of 1990 whose yards I followed the farms had none.

### What was tried

UNIT TESTS: fields (9, two of them new on this branch), cost (3), trade (3) and works (10) pass. cargo check of the whole workspace is clean.

SMOKE TESTS: the mender's 25 words with --only, 26 tests, all passed on the last commit. I did not run check --all.

THE SHORT LIFE (planet 5, 60 by 80 km, lucks 1 and 2, to the end of 1753), before all mends and now:
- People 74,300 and 74,400; 81,900 and 82,000.
- Deaths in 1753: 1,530 and 1,537; 1,662 and 1,626.
- Nobody hungry in the yearly line of any of these runs.
- Plans waiting at the end of 1752 with luck 1: 422,000 pounds before, 50,000 now.

NEW LAND (planet 7 with settlers, 120 by 160 km, seven years, means of lucks 1 to 6), before all mends and now: deaths 974 and 911, people at the end 5,685 and 5,726, yearly hungry added up 1,558 and 836, catch of fish 208 and 179. All of it is within the luck.

1990 (planet 7, 60 by 80 km, one year, lucks 1 to 3): hungry 343, 41 and 25,300 before; 226, 0 and 984 now.

COAST (planet 7, 80 by 100 km, three years, luck 1), on the commit before the last: 113,800 people and a catch of 3,800, against 113,600 and 3,466 before all mends; nobody hungry.


## people

- **310, mended** (b4ab2d1e5, f8d567efb, 164689d1a (and a62d6c1db, which adds the count to iso-run housing)): Real, and the first mend held only for some months. It counted the leases of those who own houses in the street, but a house goes to an heir or a buyer without its tenants, who pay the old owner until their agreement runs out. On planet 5 (120 by 160 km) 79 rooms in 17 streets were let twice again between August and December 1750. I mended that in 164689d1a: the books now list the leases by street. In the same year 4 rooms are let twice and none at the end, of 183,500. Rents mostly come out somewhat lower: a fifth in the streets in the one life I held against the old program in 1990.
- **311, mended** (36f19bb28, 15ac24934): Real, and I found the mend right on the paths I read: the first evening, groups cut in two or joined, benches that close or change their way, and services. I added one thing: a family that buys stuff for its bench from itself is paid nothing, yet the price came off its income. That is under a hundredth of what benches buy (4,470 of 653,000 pounds in a year). Homes may make a little less, since benches no longer work up the family's stuff for nothing.
- **312, mended** (e29391a28): Real, and the mend does what it says. I traced a year of six towns: all 6,431 such purchases found a road and a carrier, 2,012 tonnes in all, and the families paid 607 pounds of freight for them. Nothing is carried twice, because only works and building sites send the other kind of order. Carriers of the larger towns earn this freight now, and pay the tolls.
- **313, mended** (d949db845): Agreed: only the figure changes, not the country. A plan on paper is no longer counted as going up, which is what the tooltip says. The figure for hands at building sites goes through the same function. I did not look again at the prices that leap in the first year; the mender found no single wrong cause.
- **314, left for the manager** (ec6698c20 (a line in OPEN.md only)): I agree that it needs a design and changed nothing. Nearly all of it is trains that run without an engine, and hardly any of it is horses. I did not measure it again.

### Left open

WHAT I CHANGED, two commits:
- 164689d1a: rooms that are let are counted by street, whoever gets the rent. Also, nobody moves into a house he sold the same day; two families cannot buy the last empty house of a street on one day; and a buyer first gives up the rooms he rents from the seller.
- 15ac24934: stuff that a bench buys from its own family is no expense.
I took no commit back.

WHAT STILL WORRIES ME
1. The real wage of the second year from 1950 reads lower: 0.84, 0.75 and 0.77 with three lucks, against 0.92, 1.05 and 1.11 in the old program. It is as low with the rooms mend alone (0.66, 0.80, 0.87).
   - With lucks 2 and 3 the wage month by month is much the same, prices are 3 to 5 in 100 lower, and "good_life" is higher at the end (0.99 against 0.90, 0.98 against 0.92).
   - So I think it is the linked cost of living (people/living.rs) that moves, and not that people fare worse. I did not find which want does it. From 1750 the wage swings too much with luck to say anything.
2. A family that buys an empty house on the morning of a letting market can still have a tenant in it: 4 rooms in a year. I left it, because forbidding it would keep the same seventh of families from ever buying an empty house.
3. When a river or a new way takes a house whose tenants still pay a former owner, that lease goes on (cost/beds.rs, tenants_go). This is older than this branch. Books::let_in would make it easy to mend.

TO DECIDE, fault 314: a yard without an engine hands its loads to "the next town's", and nobody books them; and a yard chooses the newest engine although only the old one stands there. The mender would first let a yard drive what it has, and then hand the load to the nearest yard that has an engine. That sounds right to me.

FILES OF OTHER SHARES
- Mine: books/src/index.rs and lib.rs (a list and a function, let_in), cost/src/beds.rs.
- The mender's: market/src/lib.rs; board/src/lib.rs and pages.rs; world/src/market_day.rs, joined.rs and orders.rs; first_day/src/standing.rs; trade/src/lib.rs; towns/src/first.rs, lib.rs and sale.rs; cost/src/lib.rs; record/src/list/money.rs; app/src/alone/housing.rs; two treaties; OPEN.md.

CLASHES TO EXPECT
- The banks share has also changed OPEN.md (near its end) and world/src/market_day.rs.
- Whoever builds a board::TradeDone must fill to_work_up.

THE TEST THAT FAILS HERE, "whoever has his coin at the bank buys his bread and his yarn with it", is the old form of it. With the form that main has since 909c7fb16 this branch passes, so it should be gone after the merge.

### What was tried

UNIT TESTS: all of people (3), cost (3) and books (4) pass. The one in cost on leases now also has a lease paid to somebody who has sold his house in the street.

SMOKE TESTS with the final program, one by one with --only: 25 run, all passed.
- Saving and sameness: put away in the middle of a year; saved, closed and opened; one thread and eight.
- People and homes: a group cut in two and joined; a new market; a roof on new land; houses are begun; who has work in the town; ground of their own; couples; whoever has gone hungry; corn in a cheap year.
- Goods and coin: goods on trust; a heap of corn; every bite of food; matter; every purse; whoever is over pays.
- Beginnings and the record: half settled, settled, new land, 1900, two shores; an earlier day told alike; whoever is no more stands in nobody's list.
One more, on coin at the bank, fails in the form it has on this branch and passes in the form that main has now.

LIVES
- The short life (planet 5, 60 by 80, 1750 to 1753) ran through: 73,400 people and nobody hungry at the end of any year.
- From 1950, two years, old and new with three lucks: all ran through; see left_open for the real wage.
- 1990 on planet 7 (120 by 160), one luck: 6,989 hungry at the end of the year, against 8,883 in the old program.
- A year of planet 5 (120 by 160) with every room that is let twice traced, and once more with every purchase in another town traced.

NOT RUN: check --all, the picture tests, alike.sh, long lives, the shipped profile.


## works-years

- **320, mended** (8507e1edb, d6ef48801): Real, and the mender's one function is right wherever I followed it, but it took the share off on ground that is nobody's too, where no landlord was ever paid. That was 309 of 2,488 monthly reckonings of pits in a country of 1750 to 1755, and would be most pits on new land. Whose the ground is is now asked in one place (commons::owner) for the sums, the payment and families who dig. A works is no landlord any more, and the least price of a pit takes the share off the crew's part as well. Ore gets a little dearer where somebody holds the ground.
- **321, mended** (93499c515): Real. Coin is asked about before stuff, and stuff looked for in vain by somebody who could have paid still comes first. I read all its paths and changed nothing; only what is told and counted changes.
- **322, mended** (4ef8c8dea, 8ed554c77): Real. The three recipes are those of tin stone scaled to the leaner gravel, and I recalculated their figures. They had no names in words/en, so a page would have shown the key; I added those.
- **323, left for the manager** (no commit): Left as the mender left it, with a line in OPEN.md: it needs a word in the facts on which furnace has a flue strong enough for an acid chamber. I did not check his reading of fold.rs again.
- **324, mended** (48843e5a7): Real. I looked at every reader of a company's bill and spent in banks, state, towns and record, and found none that decides by them once the line is running, so history should not change. I did not prove that with alike.sh.
- **325, mended** (f297002f5, 35ff01c04): Real for the cold firm. In five small countries I had every failed firm printed: those broken up had been handed on cold, and their runs did not pay or found no room in the market. It contradicted treaty 50, by which a mine with ore in it keeps its hole for good, so treaty 50 now names the exception. About two or three firms in five years of a small country go this way, and many of them are small pits.

### Left open

WHAT I CHANGED (three commits, none taken back)
- d6ef48801: a pit on nobody's ground reckons with no landlord (320).
- 8ed554c77: names for the three new ways of winning tungsten ore (322).
- 35ff01c04: treaty 50 names the exception that 325 makes.

CLASHES WITH THE OTHER SHARES (tried with git merge-tree against their branches as they stood around noon)
- OPEN.md clashes with mend3-banks and with mend3-people. Keep the lines of both sides. Of the line on an old mill made into flats, take the wording of mend3-banks.
- crates/works/src/taking.rs is changed by mend3-fields too, and merges by itself.

THE HUNGER OF 1990 THAT THE MENDER ASKED ABOUT
I think it is luck, but I cannot rule out a small effect.
- Hungry after 120 days (planet 5, 60 by 80 km, luck 1 to 6): 0, 38, 0, 0, 0, 0 with the old program and 24, 0, 0, 0, 4551, 0 with the final one. The mender's 647 and 403 became 24 and 0 by my small change alone.
- I lived luck 5 for the whole year with both. The old program has the same wave a month later: 4,977 hungry at the end of May against 5,480, and 3,036 at the end of June against 2,802. Deaths in the year are 2,324 and 2,308. The 120 days end just before the old one's wave.
- Added up over the month ends of that year, the hungry are 8,438 with the old and 12,297 with the new.
- Real wage after 120 days is lower with the new in five of six pairs, once by a hair. Pits sell for less than 1 in 400 of all output there, so I see no way in which 320 could do it.
- That wave in the spring of 1990 is in the old program too and deserves a look of its own. The works' coin falls to about a fifth by April.

TO DECIDE
1. The board's costs, and so the first prices of a country, leave out the landlord's share (cost::run, cost::whole). I agree with the mender that it belongs there next. Families add it by themselves in people/making.rs, so it would count twice unless that goes. OPEN.md has the line.
2. Acid beside smelters (323), as the mender wrote.
3. A bankrupt mine with ore in it that was handed on cold and fails again is taken down. I kept that. If you would sooner have larger mines stand for a better pump, is_dead in works/ending.rs is the place, but then such a firm is handed on every 91 days again.
4. A works over a pit that makes iron or coke under the same roof pays the landlord his share of those sales too. Since 320 the share is also taken off the ore that it uses itself, so its own digging looks worse than it is. I found no such works in one country of 1750 to 1755 nor in six short lives of 1990, so I left it.

SMALL THINGS SEEN AND LEFT
- A failed firm that has flats in an old mill as well as a dead works is still handed on.

FILES OUTSIDE crates/works
building/src/company.rs and hearing.rs, matter/src/spine/lodes.rs (a test), facts/goods/metal.toml, words/en/fire.toml, OPEN.md, treaties/works-and-founders.md (rows 50, 248 and 274).

### What was tried

UNIT TESTS: works, matter, building and banks all pass (41).

SMOKE TESTS, all 16 passed with the final program:
- how each works stands
- every purse is somebody's
- whoever is no more stands in nobody's list
- a region begins in 1900
- a region begins on new land
- small shops have masters
- matter is neither made nor lost
- coal, ore and a furnace
- an ironworks that did better
- a world put away
- every way of making
- one thread and eight
- what a country does not have
- goods on trust
- a game saved and opened
- a company and its railway
The other smoke tests were not run.

LIVES (some with the final code plus lines that only print)
- The short life (planet 5, 60 by 80 km) with four kinds of luck from 1750 to the end of 1754, held against the mender's old runs: hunger 46 heads at most, deaths and people alike.
- 120 days of 1990 with six kinds of luck, and the whole of 1990 with one of them in both programs. Figures are in left_open.
- New land for four years, with the mender's program only: no pit paid a landlord there in that time.

NOT TRIED
- 1990 on planet 7.
- alike.sh for 321 and 324.
- A bed of tungsten gravel actually being dug.
- A look at the card or the news on the screen.
- Anything longer than six years.


## banks

- **330, mended** (375dbecee, 60ce52bc5): Really a fault, and the mend is right: what is promised to builders in another town is fetched as silver, and a bank's own coin in that town always comes home before another bank is asked. One path was missing and is mended by me: on a day on which a bank also closed its month or went to a market of loans, it still counted what had gone to the builders that morning, and lent it, sent it to another bank or paid it to its owners. Plans paid from another town should wait less, and a little more silver travels between banks.
- **331, mended** (0b22a6d23, 2f5121497): Really a fault, mended in the right place: of two halls that borrow on one day the first keeps its loan. The treaty on papers (107) still said the opposite, and I corrected it. The first hall can now be promised all that the taxes bear while the second keeps its part as well, as already happened when they borrowed in different weeks (see left_open).
- **332, mended** (5bf3e37b6, 558c91b93): Really a fault. The mend held each hall against the whole till of the local bank, so two halls in one town both counted on the same coin and no other bank heard of them; what the first will take is now off before the next is looked at. Less coin of other banks lies idle beside a hall that the local bank can pay for. No unit test.
- **333, mended** (1b959a53a, 6aed16174): Really a fault, but the card was only half mended: its heading still said "Failed", and that the bank owed more than it had, also of one that was closed. It now says that the bank has closed its doors. A bank that is wound up and has paid everybody no longer stands among the failures of the year. Only words and a list; no country changes.
- **334, mended** (909d440c7): Really a fault, and I found nothing wrong: the sum goes by what the ford costs people as they choose their way, the toll is asked on the bridge alone, and the ford is closed when the bridge opens. Fewer fords on toll roads get a bridge. Neither of us watched such a bridge being built.
- **335, mended** (a164f2eb7): Really a fault, and right on the paths I read: a council cannot find the court again on the day before it passes over, a court that has fallen is forgotten, and a kept game is put right within a month. It matters only where a court was put down by hand before there was a government.
- **336, mended** (a48f0c0a4): Really a fault, and right: what one house may have of another is shared among the towns where they meet that day, and in all of them together it is no more than before in one. Merchants who meet the same house twice on a day get a little less on trust.
- **337, mended** (13a1c8d2d, 90c35d51c): Mended only in part, as the mender says: nobody can buy the ground, and a plan already under way asks again and looks elsewhere. Such a works stands for ever, even when its flats are empty or fallen, so its ground is now barred for good; I wrote that into open/towns-and-houses.md. Lines go round a few old mills. Where a lake takes one, the flats still go on in the street.
- **338, mended** (de2bd385d, 5bf628651): Both halves are right as read: trams and trains go by one number, and the page of figures shows months until a year is over. Half as many trams again are drawn. Neither was looked at in a picture.
- **339, mended** (4bbc54624): I read table I of the article on its page myself, and every figure taken from it is right (438 miles, 59,500 kilowatts, 364 miles of power line, 17,579 dollars a mile). Masts, houses and hours are from memory and marked so. Railways of a later first day still get no wires, because the sum is not right yet. The facts have one build more, and that alone makes another country of the same luck (see left_open).

### Left open

WHAT I CHANGED: six commits on top of the mender's, nothing taken back. Three change code (558c91b93, 6aed16174, 60ce52bc5); three are a treaty line, a line in open/towns-and-houses.md and two lines at the end of OPEN.md. Outside the banks share I touched crates/screens/src/pages/money.rs (two lines) and words/en/banks.toml.

TO KNOW BEFORE THE MERGE
1. After this branch the same luck gives another country. What builders and founders think of a kind of house is drawn by the number of the build in the list and not by its key (towns/premises.rs `best`, towns/purses.rs `Kind::of`), so the new build in the facts gives everybody after it another taste. I found this by reading and did not try it alone. Hold old against new only over several kinds of luck. The mend is two words, but it changes every history once more, so it is your decision. It is in OPEN.md.

2. In countries that begin in 1990 what is laid out on building was higher than before the branch in 4 of 5 pairs, mostly two to three times, and so was what is lent. It appears only with the last mend (339). The price of the wires is not the reason: with the cheap ones the numbers stayed the same. In the one country I looked into, building stone had gone to some hundred times its price for three roads. In four more pairs, with and without the last mend, it was higher in three and lower in one, and one country reached 115,000 pounds without it. I hold it for luck, but that is not proven; please look at it in the lives at the merge.

3. Hunger in 1990 shows no trend. On the last evening, before and after: planet 7 (60 by 80 km) 119 and 131, 91 and none, 2,107 and 200; planet 5 34 and none, 3 and 16. The mender's larger country (planet 7, 120 by 160 km) I did not repeat.

LEFT AS IT IS
4. What a bank has promised a hall on taxes and not paid out yet is not off what the next hall may borrow on them, so two together can come to more than the taxes bear. That was so before; since 331 it also holds for two on the same day. A mend would stop half-built halls, so I left it. It is in OPEN.md.

5. From the mender, still open: trains by current look too good beside steam, so wires pay over nearly every line; what a ford costs stands twice in the facts; flats in old mills need a kept link.

6. The mender's slip: target/release in the main folder C:/Users/wilso/Documents/GitHub/isostate came from his command and can be removed. I did not touch it.

CLASHES: the mender's list of files outside the share still holds; add crates/screens/src/pages/money.rs and open/towns-and-houses.md.

### What was tried

Unit tests of banks, building, state, world, views, facts, market, scene, screens and record pass on the finished branch; those of cost and ways passed too, and nothing in them changed after that. I added none: one that I wrote could not tell right from wrong, and I took it out again together with the change it was for.

Smoke tests by name, not the full run; all passed. With the finished code: notes of three banks, goods on trust, every purse (two tests), a bank that is robbed, buying with coin at the bank. With the program before my last small change in till.rs: promises for goods, every way of making, new land, a country of 1900, a company pays for a railway, one way of each kind by hand, a law nobody upholds, a picture, an earlier day, one thread and eight, how each works stands, a world put away in the middle of a year, a dam.

The short life (planet 5, 60 by 80 km, 1750 to 1753) ran through with the finished program, nobody hungry, 9.8 s a year on a loaded computer.

Countries of 1990, one year each: five pairs of the program before the branch against the branch, four pairs with and without the last mend, and single runs at earlier commits to find where a difference began. For 'before the branch' I used a copy of the program in look-keys, which stands on the same economy; of its changed files I saw only record, screens and views, and that list was cut at five.

Not tried: long lives, the full smoke run, the speed of the market day, whether 330 shortens the wait in a real country, and pictures of the trams, the figures page and the bank card.


## Added at the merge

- What builders and founders think of a kind of house is drawn by its key (4e4b18574), in `premises.rs`, `purses.rs` and `ages.rs`.
- Fault 314, trains that run without an engine, is a piece of its own: `piece/trains-need-engines`.
- All 63 smoke tests and all unit tests passed on the merged program.
