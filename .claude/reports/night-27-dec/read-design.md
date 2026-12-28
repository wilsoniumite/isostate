# read: design

## Verdict

The code has the shape that the design describes, and that is rare after six days. None of the nine parts depends on another in its Cargo.toml, all of them talk through the board and the trays, and of the 1,065 commits that touched any of them, 790 touched exactly one. That must be kept.

What is not good lies where the design has a line and the code has no single place for it. Three such things cost the most today: how somebody ends, whose a field is, and what follows from the board for one day.

Nobody owns "the end of somebody". It is written in some ten files, and in Stella's game £9.0 million of £41.5 million coin lay locked with merchants' houses that had folded. 212,000 dead households still had open purses. I counted this in the tables that the autopsy had already taken out of her save.

The board is still a board in its rules, because hardly any page has more than one writer. It has also become the graveyard: 98.8 in 100 of its household lines belong to people who are gone.

Of the large parts only building has a real seam, between building sites and the companies that lay ways. People, works and fields are large because their subject is, and the history of changes shows no cut in them.

The first day is a small economy of its own, about 9,000 lines across ten crates by my rough count. Its main plan sits in works for no reason but history.

I ran and built nothing. What I say of cause is read from the code. What I say of size is counted from the save of 1854, the stopwatch of tonight and the git log.

## Strengths
- The nine parts are really apart. None names another in its Cargo.toml, and of 1,065 commits that touched any of them 790 touched one, 172 two and 103 three or more. This is what let many sessions work side by side.
- Look, act, hear and post (board/src/lib.rs, trait Part) is one short contract that every part keeps. The order of a day stands in one readable file (world/src/day.rs, 334 lines).
- All coin, goods and promises go through one door (books/src/act.rs). That is why a stranger could find a fault of nine million pounds in an evening by counting rows.
- A market is one small file for goods, hours, rooms, ground and loans (market/src/meet.rs). It has needed few changes: 21 commits touched the crate, against 332 for people.
- The judgements asked for on 24 December are really shared now: judging holds nothing, is 1,067 lines long, and the household's temper stands on its line on the board, so a landlord no longer has two patiences.
- The first day asks each part for its own rule (trait Households, YearAsks) and does not copy the rule. That was the right answer to the 18 faults that once sat there.
- The heads of the files say what a file knows and why. I could find my way through 110,000 lines of economy by them.
## PROPOSAL one-end: Give the end of somebody one place: one act in the books that winds up a household, a house, a firm, a works or a site.
(worth 5, a day, correctness, history changes)

**Why.** The design says that ownership settles what falls due, but how somebody ends is written separately in trade/founding.rs and purses.rs, people/passing.rs, works/ending.rs, building/ending.rs, ruins.rs and lib.rs, banks/found.rs and fail.rs, state/estates.rs, fields/lib.rs and world/purses.rs. Each has its own days of waiting and its own idea of what to do when the books refuse. In Stella's save of 1854, 39,339 of the 42,565 houses in trade's list had ended and could not be struck off. They held £9.0 million of the £41.5 million coin in the country (it was £4.8 million in 1843, carriers included), £3.9 million more in savings, and 436,000 open purses. 211,865 dead households had 737,883 open purses with £108 in them. 431,000 promises on trust had been missed twelve times or more. The parts would have forgotten these people long ago if the books had let them go (trade/lib.rs, forget_ended).

**How.** 1. First the check, an hour: in world/src/check.rs nobody who is gone may have an open purse, coin or a standing promise two months later. It would have found this in the first year. 2. Add BookAct::WindUp { who, heirs, home } in books/src/act.rs. It puts all purses and savings into one pot, pays all debts from that pot by Rank whatever purse they name, and shares alike within a rank. It writes off the rest and names the losers, passes claims and what is left to the heirs, and always closes. 3. A closed purse and store say who has them now, so coin or a load that comes late goes on by itself. Then the waiting days, People::closing and world::purses::of_the_dead can go. 4. Move the callers over one part at a time: trade, people, works, building, state. Banks keep their own slow winding up, and what owners answer for by law stays before the act. A neighbour is trying single mends in copies/hot-lands-health tonight; those can go in first.

**Risk.** Much coin comes back into use, so prices will move. Weigh it over several lucks. A merchant's goods on the road must reach the heir before the store closes.

## PROPOSAL whose-field: Write down once whose each hectare of farmland is, and let rents and leases follow from that list.
(worth 4, several days, correctness, history changes)

**Why.** Today there are three answers. The book of the ground gives all fields to the farms of the town. TownFarm::let_share says by one number which part belongs to landlords. Families' own ground stands in fields/held.rs. The leases in the books are a fourth, fitted to the share once a year, and nothing compares them. In the save of 1854 the standing leases let 7.15 million hectares where 3.29 million are farmed, and one town lets 493,000 of its 44,000. There are 973,000 leases for some 25,000 pairs of tenant and landlord. That is a third of all promises, and hearing of hired land took 5 in 100 of a day. OPEN.md:1008 names the fault and not its cause. Whose a wood is, is drawn by luck from the same share (fields/choose.rs:264). Fencing the commons, ground rent and who profits from them all rest on this.

**How.** 1. In land keep for each town a list of (owner, square metres), families and landlords alike, changed only by a GroundAct: sold, inherited, fenced, won, taken for debt. It must add up to what is farmed, and check.rs asks that each month. 2. One lease for each owner and town. Letting afresh alters its rent and its end and never writes a second one (owners.rs, let_afresh and Notary). 3. let_share and small.owned become questions to that list; eight files of fields read them, in some fifty places. 4. Later the list can go down to the tract, which the map and the card would like.

**Risk.** held.rs (1,184 lines) and estates.rs lean on the shares. The first day has to fill the list so that rents still fit the plan.

## PROPOSAL gone-off-the-board: Take those who are gone off the board and leave a small stone with their name, their end and their heir.
(worth 4, a day, speed, history stays the same)

**Why.** Rows are added and never removed. In 1854 the board has 459,781 household lines for 5,730 living ones, 70,492 works for 15,000, 119,451 firms for 19,200 and 241,432 projects of which 4,550 are not over. By weight the dead are 98 in 100 of the household page and 83 in 100 of the works page. The board without its routes is 270 MB of every kept year, and all of it is copied for the picture each month. Works, firms and projects have no list of the living in Look, so 24 places in the economy walk through every row there ever was. The record exists to be the memory; the board should not be.

**How.** 1. In base add a table beside Table that holds living rows close together, a place for each number, and stones for the gone: key, name, town, gone, heir, and for projects whose and how it ended. 2. Use it for groups, works, firms and projects on the board. Looking up by number stays the same call; about 210 places do that. A few really ask about the gone: state/estates.rs:65, fields/places.rs:63, towns/founders.rs:181, world/purses.rs, and the cards. 3. Cards of the dead read the record. 4. Then do the same in what works, people and building remember for themselves. Leave the numbers of purses alone at first: giving those out again would change the order of things and so the history.

**Risk.** Somebody may judge by the line of one who is gone without saying so. alike.sh over six countries shows it at once. FORM goes up by one.

## PROPOSAL sheet-of-the-day: Let Look carry one sheet of what follows from the board today, and stop everybody from working it out for himself.
(worth 3, a day, speed, history stays the same)

**Why.** What can be derived from last night's board is kept in five ways today. cost has a hidden global list of pages that recognises its world by the day, a memory address, two weak pointers and three watched prices (cost/src/page.rs). The board has weekdays and standing. Works has by_town, trade has Common, and towns has Today. Where nobody made such a list everyone searches: 27 walks over all living households, 13 of them for one town only. In tonight's profile five of the dearest functions were such searches: news_takes and oldest on the board, lodes_of in works, Lease::of in fields, Ruin::there in building. The speed session is mending them one at a time, each in a new place.

**How.** 1. A struct Today in board, made by the world each night after posting and never kept with a game: living households, works, firms and villages by town, works by site, beds by town, and how long news takes between two towns. 2. Put it into Look as look.today. 3. Give it one empty place in which cost can lay its page, so the global list and its guessing go. 4. Move the walks over as somebody touches them. Take in what lies in copies/hot-lands-speed as the first entries.

**Risk.** Small if every list keeps the order of the numbers. The gain beyond tonight's cuts is modest; the larger part is that the next such search is not written.

## PROPOSAL pages-by-writer: Cut pages.rs into one file for each part that writes there.
(worth 3, an hour, quicker work, history stays the same)

**Why.** It is the code file most often changed (224 commits with merges) and the one that most often had to be joined by hand: 118 of 495 merges. Every builder who adds a figure writes into the same 1,805 lines, though the pages already belong to different parts.

**How.** Make crates/board/src/pages/ with people.rs, works.rs, fields.rs, building.rs, trade.rs, towns.rs, banks.rs, state.rs, knowing.rs and world.rs, and let mod.rs hold the struct Board and give all names on, so no other file changes. Put the methods of Board beside the page they read. Group the fields of Board by writer with a line between, since several stand out of place now. Do it when no builder is at work.

**Risk.** None but clashes with branches that are open that hour. It does not make builds quicker, since the crate stays one.

## PROPOSAL first-day-crate: Give the first day a crate of its own and take its plan out of works.
(worth 3, half a day, clarity, history stays the same)

**Why.** Page 0 of the design has a row for the first day, and most faults of the week to 24 December sat there (18 of 104). In the code it is about 9,000 lines by my rough count, in ten crates. The plan itself is works/src/usual.rs: 1,366 lines, the longest file of works, with 60 commits. It plans households, fields, carters and landlords, and is no business of an owner of works. Of the 72 commits to the opening files of works only 12 also touched founding and 13 the running of works. World, which is to know only the order of a day, carries another 1,300 lines of it (begin, standing, laid, between, old_debts).

**How.** Make a crate first_day above the nine and below world. Move works/usual.rs there, and world's begin, standing, laid, between and old_debts. What the plan needs of works (sums, water, mine, taking, prospect) becomes a short public list, as Households already is for people. Each part keeps its own open(). Only moving, no rule touched.

**Risk.** Low. Some inner functions of works must be opened, and world's own parts are private today and need a door.

## PROPOSAL ways-apart: Part the companies that lay and run ways from the yard that builds whatever it is asked for.
(worth 3, a day, easier to change, history stays the same)

**Why.** Page 0 lists builders and companies that lay ways as two. In the code they are one part whose memory has 45 fields: sites, companies, menders, nets, trams, buses, walls, dams, wells, tolls and traffic. The ways are some 5,400 lines and the sites some 4,900. 97 commits touched the first, 90 the second, and only 29 both. They meet at few points: some ten calls of begin() and as many looks at what is rising. Railways are what Stella misses most, so the next months of work will fall here. Works and councils ask for a building by Call::Build, and the companies go in by a back door.

**How.** 1. Move company, promote, links, joins, roads, round, stretch, traffic, trams, buses, since, old, hand and parish into a crate ways_made that building uses. Behind a small trait it asks for a project and for what is rising. This changes nothing in a game. 2. Only if that has proved good, make it a tenth part that asks by Call::Build like everybody else; its answers then come a day later. Walls, dams, wells and nets stay with building.

**Risk.** The first step is safe. The second changes histories and the numbers of projects, and should wait for a reason.

## PROPOSAL many-farmers: Try farms as several businesses in a town, each with its own purse, where one great farm stands today.
(worth 3, several days, player, history changes)

**Why.** Farmers are among those who decide on page 0, and in the code there are none. All hired land of a town is one farm with one purse, one barn and one lot of hands (fields/town.rs, TownFarm). It cannot fail, cannot be outdone by a better neighbour, and is the only one who hires. Works, firms and merchants are there by the thousand. ROADMAP.md named one purse for every field as a fault; families' own ground mended half of it. In Stella's game the part of the people who live from the land rose from 56 to 70 in 100, and families' share of the tilled land from 61 to 78, which is the way her goals do not point. I do not know that this is the cause.

**How.** First a trial of a day in one small region: split TownFarm into five to twenty farms by whole tracts, each with purse, barn, hands and its own readiness for what is new, as firms have. Watch who takes up machines and how many hands each hectare needs. Only if it moves something, do it properly, after the list of who owns which field, on which it depends.

**Risk.** Large. More sellers at every stall make the step called who trusts whom dearer, which grows with buyers times sellers. It may show that wages or work in towns are the cause and not the farm.

## PROPOSAL page-tells-true: Make ARCHITECTURE.md true again, so that the next builder is not misled by it.
(worth 2, an hour, clarity, history stays the same)

**Why.** It opens by saying that the code was written without being compiled or run. It speaks of three ledgers, while matter is a fourth (world/src/weighed.rs, 1,005 lines), and says that world knows nothing of economics, while world keeps the memory of prices, scrap, the heaps and the purses of the dead. A builder is told to read it first.

**How.** Name the fourth ledger and say what world holds beside the order of a day. Say who ends whom, where the first day is, and which pages of the board are for the picture alone. Move weighed.rs and leavings.rs to a crate of their own when somebody next works on matter.

**Risk.** None.

- FAULT crates/trade/src/purses.rs:324: A merchant's house that ends can never pay its debts. clear() first moves all its coin into the first purse and then ends each debt, but the books pay a debt out of the purse that is named in it, which has just been emptied. The owners get nothing either, since what is owed is taken off first, and the house is asked again every month for ever. In the save of 1854, 15,086 of the 15,221 ended houses with more than ten pounds hold it beside debts named on another purse: £8.9 million, a fifth of all coin. A neighbour has a trial mend in copies/hot-lands-health (Pay from the first purse to the named one before End). (Certain: read in the code (books/src/act.rs:582 and 647) and counted in the save.)
- FAULT crates/people/src/passing.rs:567: The purse of a dead household is closed once, and if the books refuse on that day nobody asks again. 211,865 dead households had open purses in 1854, and all but nine of them had no promise left that could still stand in the way. (The effect is counted. That a single refusal is the cause I read from the code and did not see happen.)
- FAULT crates/fields/src/owners.rs:336: When ground is let afresh only one old lease of the landlord is made smaller, however much was let. So the books let more land each time: 7.15 million hectares in 973,000 leases, where 3.29 million are farmed. Known in OPEN.md:1008 with the cause not found. (The sums are counted in the save. The cause is very likely, by reading; a neighbour is trying the same mend.)
- FAULT crates/world/src/purses.rs:41: The weekly count of whose the coin is treats a house that has ended as a merchant in business. It showed £10.1 million of merchants' coin that had not moved for a year, and nothing says that it belongs to houses that are gone. of_the_dead leaves them out for the same reason. (Certain.)
- FAULT crates/books/src/trust.rs:195: Everything the books remember of who trusts whom is kept as long as a house is not closed. Because the houses above never close, that memory is the largest thing in the books: 1.0 of 2.3 GB in the tables taken out of the save. (The size is measured. That most of it is about those who are gone I conclude and did not count.)
## Leave alone
- What is built stands in five parts with five measures of wear. It looks like the worst mismatch with page 0, but no fault is known that came of it. One register would touch land, ways, works, building and state at once.
- Which market a tract sells in is held twice, by fields and by towns, and it once stopped the world. After 104 years I compared all 90,461 tracts: not one stands in two different towns, and the 2,915 that differ are land that nobody farms, as the rule says. One line in the monthly check is enough.
- Fields as the living land and the farmers, cut in two. It is the cut the design suggests, but 45 of the 61 commits that touched weather, soil and growth also touched the farmers' files. It would be a border that everybody has to cross.
- People cut in two or three. Buying, the bench, learning, the roof and dying all work on one struct, Group, and are changed together. 18,000 lines in 50 files with good heads can be lived with.
- A bench, a shop and a works in two parts. ARCHITECTURE.md gives the reason, the rule is one, and the figures of both meet on one line of the board.
- Judgements in judging and in cost. judging stands under the board so that nobody can judge by what he was not told; that is worth more than one tidy list.
- The three kinds of skill, theft that sits in trade, laws that come by their year, and search for ore inside knowing. Each was looked into on 24 December and has a reason, and nothing has gone wrong since.
- Making the fields of Board into nested structs, one for each writer, so that the compiler guards who writes. It would touch well over a thousand places for a rule that is already kept.
- Last night's board, whole numbers in the books and tracts as the smallest piece. Nothing that I saw costs anything because of these three.