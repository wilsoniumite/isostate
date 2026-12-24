# The list of systems, tried

Four readers tried on 24 December 2026 to break the draft of `isolated-state-design/00-the-systems.md` (as it stood at 06ecd384). They read and ran nothing. What the manager makes of it stands in the answer to the session that wrote the draft, and in the page itself once it is in.

## The 225 pieces sorted to the lines

**Where it breaks**

- HOMELESS: the state of the country on the first day. Seven pieces have no line: old ditches (28), who is there (59), jobs, servants and leases that stand (60), the three starts (61), the works of the first day (70), the old country laid out by one sum (112), and the paper that calls every cart the first (180). The brief late_works lands here in part as well. The design's own principles name this among the things that go in, and the draft dropped it. It is known before the first day, so by the draft's own test it is Given. Yet the program works it out by a plan of its own, spread over seven parts, which is just the kind of unlisted system Stella fears.
  *Where:* isolated-state-design/02-principles.md:28 ('The state of the region on the first day | Everything after it'); draft 00-the-systems.md:21-25 has only planet, matter, human nature. Code: crates/board/src/opening.rs (head), towns/src/{plan,first}.rs, people/src/opening.rs, works/src/open.rs, fields/src/open.rs, world/src/{standing,between}.rs
  *Change:* One more row under Given: 'The first day: who lives where, what stands, who owes and works for whom, what is known. Worked out once, from the planet and the start that was chosen. Page 15.'
- HOMELESS: adding up what a thing costs. Five pieces: chains whose ores lie under two towns (67), what a deep shaft costs (74), a cost taken back to ground and hours (95), one bill for everything built (125), one reckoning of ground (126). The founder's and the builder's sums all rest on it. It fits the draft's definition of a judgement exactly (holds nothing, answers one question) and it is on neither the draft's list nor page 23's. It is the first row of 'What has to be one thing', and a whole part of the program.
  *Where:* isolated-state-design/21-what-it-must-carry.md:47 (what a thing costs) and :49 (what something is worth: what it will earn against building it again); isolated-state-design/08-building.md:31 (one reckoning of ground); crates/cost/src/lib.rs, head ('It has no memory; the same look gives the same answer'); draft :49
  *Change:* Put two questions at the head of the judgements, here and on page 23: 'What does it cost, by the cheapest way known here?' and 'What will it earn, against what it costs?'
- A road, a railway, a pipe and a wire have TWO holders. 'What is built' holds every bridge and wire, how far it has risen, what it is made of and how worn it is. 'Ways' holds what it takes to get along, for a current too. Torn: tracks worn by carts, mended and grown over (127), wagons on a rope (134), gas, current, water and drains (137). In the code Ways holds the whole thing: owner, toll, pieces with their material, soundness, traffic. Read literally, the draft would move that to 'What is built' or leave the same fact in two places, against its own rule at line 14.
  *Where:* draft :14, :32, :33; crates/ways/src/lib.rs:123-145 (kind, pieces, owner, toll, sound, tonnes) and :224-232 (what each piece is made of)
  *Change:* Row What is built: 'every house, works, hall and dam, and whatever is only half risen'. Row Ways: 'every path, road, railway, canal, pipe and wire with its bridges: whose line it is, how worn, and what it takes to get along it'. What goes on by itself there: 'ice, mud, crowding, wearing in and growing over'.
- The draft says ores and rivers are Given and 'the game does not change it', but both are changed in play. A mine takes ore out of a bed and what is left is a stock that shrinks: 'Mines that follow the ore down, spend it, and remember' (73, 122). Dams make lakes, and page 4 has towns straighten a river (30, 141). So what is left in the ground, how the ground was cut and filled, and where the water now stands have no holder. 'Rivers and lakes' (23) is torn, since rivers stand under Planet and water under The living land.
  *Where:* draft :13, :23, :31; crates/land/src/act.rs:54-61 (Dig takes from lode.left), :69 (Flood), land/src/lib.rs:248 (the level it was dug and filled to); isolated-state-design/04-climate-and-water.md:82
  *Change:* Rename the first system 'The land' and let it hold 'the ground as it is today: what is left of each ore, what was cut and filled, rivers, lakes and weather, soils, crops, herds, woods, fish, and what has been fouled'. Under Given say 'the planet as it was made'.
- HOMELESS: the market place. 'Market' in the draft is only today's offers and bids, and 'Towns' is a result that nobody builds. But which market towns there are, which land and people belong to each, who founded the hall, and when a market ends are facts with rules that somebody has built. Pieces: market areas (111), towns that stay few (113), somebody who keeps a market (114). Line 55 ('whoever writes a rule for one of these has missed its cause') is too strong. Size, wealth and trade of a town are results. That a market is held here is a founding, as with a works.
  *Where:* crates/towns/src/founders.rs, head (founders with coin, dealers, a post, 'it ends when they leave'); isolated-state-design/14-towns-and-land.md:21; isolated-state-design/21-what-it-must-carry.md:53 ('What belongs to a town ... all of it goes along'); draft :36, :53-55, :93
  *Change:* Row The market: 'where a market is held and which land and people belong to it; and who offers and who asks there today'. In line 55 leave 'a town' as the name people give to it. Then open point 7 is mostly answered.
- Who does it when it is a birth, a trade learnt or a child leaving home? The draft says people 'are born, eat, learn' by themselves (People), while families decide. By page 9 births follow opportunity, free land, rooms and school, so somebody weighs them. Births (34) is torn. Eating, learning a trade (45) and leaving home (35) went to Families only by the rule in my task and against the draft's wording.
  *Where:* draft :34 against :43; isolated-state-design/09-people.md:74
  *Change:* Row People, last column: 'they grow up, forget, sicken and die'. Marrying, having children, learning and moving go to Families.
- TORN: ideas as such. That there is a penny post, what it waits for and what it gives is known before the first day and is not matter. The draft gives its year to The world outside, its spread to Knowledge and its recipe to Matter, and the thing itself to nobody. Torn: the list of 227 ideas (162), ideas that open and change nothing (163). The year is Given by page 2 and by the draft's own test at line 13 and does not 'go its own way', so it does not belong in a system. That an idea is FOUND, by chance and in one town (164), is missing from what goes on in Knowledge.
  *Where:* isolated-state-design/02-principles.md:27 (earliest year among what is given); draft :13, :37, :39, :66
  *Change:* A row under Given: 'What can be thought of: ideas and laws, what each waits for, and the first year it was had anywhere'. The world outside keeps only the land the settlers leave, and later trade. Knowledge: 'something is found, news travels, and it is forgotten'.
- A judgement that is already built and shared is missing: 'When do I take up something new?' Works, farms and homes all ask one sum. said_once wants builders and founders to ask it too (its item 2, how fast homes join a pipe). It is missing from page 23 as well. Likewise 'who gains by a law' is listed as something for later, though the sum exists and piece 148 is of the first release.
  *Where:* crates/cost/src/taking.rs:40, :95, :99, asked from people/src/taking.rs, works/src/taking.rs, fields/src/taking.rs (heads); isolated-state-design/13-ideas.md:55-59; crates/state/src/would.rs, head; draft :49 and :78
  *Change:* Add to the judgements 'When to take up something new' and 'Who gains by a law'. In the table of later things leave only 'law, and one more who decides'.
- TORN: Law. The draft says nothing goes on there by itself and it 'binds the others'. A law that nobody is paid to uphold stops working (149), and a court makes pledges surer (156), so it binds only as far as there are constables and judges. Both pieces fall between Law and Councils. Theft, which the draft leaves open, is already built, inside trade.
  *Where:* isolated-state-design/12-government.md:71; draft :38, :90; crates/trade/src/thieves.rs, head (constables and lamps lower it, the hungry take more)
  *Change:* Law holds 'what is allowed, owed and taxed, and how far it is upheld in each place'. Close open point 4: theft is done by those who are hungry, watching is hired by councils, and what is upheld is Law.
- HOMELESS: whose is the water of a stream. Mills share a stretch, the oldest first, and ditches above take from it (26, and again 143). That is exactly 'what nobody can settle alone', and Ownership counts coin, loads, ground, shares and debts but no water.
  *Where:* crates/works/src/water.rs, head ('Whoever came first has his water first, as the law on millstreams mostly had it'); crates/board/src/pages.rs:836; draft :35
  *Change:* Row Ownership: add 'and the water of a stream'.
- TORN: when a loan or a bank fails (87, 88). Ownership ('what is due falls due'), Law (who is paid first, what owners answer with) and Banks (who calls it failed and names the next owner) have equal right. A bank is both one who decides and the judge of its own borrower.
  *Where:* crates/banks/src/fail.rs, head; isolated-state-design/12-government.md, table 'What owners answer with when a firm fails'; draft :35, :38, :43, :65
  *Change:* Row Ownership, what goes on by itself: 'what is due falls due, and whoever cannot pay is wound up in the order the law gives'. The bank only decides whether to give time.
- The list of those who decide is short of some who act and does not say who builds a house. Fishers have no line (106; the code lets farms sail the boats, page 5 speaks of fishers). Houses are torn between Builders and Landlords (118); page 8 gives them to landowners. A founder is not yet an owner of works. Families on their own ground are torn between Families and Farmers (39, 40, 108), as is own_masters between Families and Owners. The sentence about one purse mends that for the person but not for the list.
  *Where:* draft :43-45; isolated-state-design/05-the-living-land.md:90; crates/fields/src/yards.rs, head; isolated-state-design/08-building.md:14 and its table (a landowner: houses to let); isolated-state-design/10-work-and-prices.md:54 ('Founder, owner')
  *Change:* Head the list 'Parts that people play': families; whoever works land, woods or water; founders and owners of works; merchants and carriers; landlords, who also build houses to let; companies that lay ways; banks and attorneys; councils and the government. Say that a family may play several.
- TORN: skill (46, 47), as the draft itself says; and the university (44, 159), where the young go by their own choice and a council or the state keeps it. Skill is really two facts: what a person has learnt, and how good a town has become at a way of making something.
  *Where:* draft :88; crates/knowing/src/skill.rs, head (skill of a town in an idea, fades where nobody does it); isolated-state-design/09-people.md, 'Learning a trade'
  *Change:* Answer open point 2: a person's trade belongs to People, a town's practice in an idea to Knowledge. For the university none: going is Families, keeping is Councils.
- Line 89 is out of date: what is fouled is said to be 'hardly there'. Smoke over a town and foul water are both reckoned and kill people. They are held by People and not by the living land. Only spoilt ground and poisoned rivers are missing. Ditches and terraces (138) are torn in the same way: built by a project, then a property of the field.
  *Where:* crates/people/src/town.rs:415 (smoke), people/src/dying.rs:66-68 and :92-100; OPEN.md:735 (foul ground does not exist); draft :31, :89
  *Change:* Reword open point 3: 'Smoke and foul water are reckoned today by People, where they kill. They belong to the land.' Say of ditches that they are part of the field once dug.
- HOMELESS, small: names. Names of towns, works, rivers and hills are facts that last after the thing has gone (116, 219), and no line holds them. The draft also says that only screens, saving and drawing stand outside, which leaves out sound, the tools, the player's edits and the memory of what has happened, though the last two are on page 21's list of things that must be one thing.
  *Where:* isolated-state-design/14-towns-and-land.md:23; crates/land/src/name.rs:67; isolated-state-design/21-what-it-must-carry.md:57 (what has happened) and the row above it; draft :3
  *Change:* Line 3: 'Screens, sound, saving, drawing, names, the player's edits and the record of what has happened are not on it.'
- Of the twelve newest briefs only four find one line cleanly (who_hears, one_store, learned_losses, gaps_close). feeds has no brief at all in the file: it is only a row of the roadmap. law_and_offices is ten things under one name (law, councils, ideas, banks, families, foul ground). late_works is a time and not a system. own_masters, own_roof, coin_at_work and bold_founders lie across two or three lines, and said_once across five judgements on purpose.
  *Where:* .claude/workflows/missing-pieces.js:62, :65-74; ROADMAP.md:39 (feeds_itself)
  *Change:* None to the list. To the briefs: each begins with the line or lines it changes; law_and_offices is split by line; feeds_itself is written down.

**What held**

- All 225 pieces were placed, each once, and counted by a script. 123 find one line without a quarrel: 25 under Given, 42 under systems, 51 under those who decide, 2 under judgements, 3 under results. 51 stand outside, 10 are stories through several lines, 20 are homeless, 21 are torn. The list carries most of the game.
- The five kinds hold. I found no piece that needs a sixth kind. Every homeless piece is a missing row, or a row drawn too narrowly, and not a missing kind.
- Matter is the best line of all: 18 pieces, and nothing else claims one of them.
- Merchants and carriers hold: sending, keeping and freight go nowhere else, and gaps_close lands there whole.
- The market as one meeting for goods, hours, rooms, ground and loans holds for wages (49) and prices (77). Only the market place is missing.
- Knowledge as one line for ideas, finds and who hears whom holds. who_hears fits it exactly.
- How much to keep and How likely a loss is hold as judgements: one_store and learned_losses fit them without a remainder, apart from the experiment on inborn fear, which would belong to human nature.
- The world outside holds for settlers (53). 'Later what they buy and sell' does not contradict page 1, which closes the region for the first release and puts trade with other regions after it (01-the-game.md:13 and 'What comes after it').
- Sickness does not need a line of its own: People holds who is ill, Ways carries it.
- The table of later things holds for kinds that descend from one another (146), other physics (19) and laws that groups carry (150).
- I tried 'insurance is one more promise in ownership' on work given out to homes, shares and grain contracts (98), and it holds: each is a promise.

**All of it**

- HOW COUNTED: numbers are the order of the pieces in zoomout3.json, 1 to 225. A piece with two halves went to its first or larger half. The file lists some things twice, once in each of two groups (2 and 93, 21 and 102, 26 and 143, 44 and 159, 41 and 157 among them), so 225 pieces are fewer than 225 things.
- GIVEN, The planet: 6. Ten ages (13), ores where history put them (14), a usual region (15), rock (16), settings (17), climate (20)
- GIVEN, Matter: 18. Nature and metals (1, 92), by property (2, 93), by hand (3, 94), by-products (4), bones (5), second way round chromium (6), ash and warm water (7), fire and stove (8), digging by depth (9), machines by kind of work (10), the designer's own entries (11), other physics (19), ovens without fireclay (68), a metal by its facts (97), machines by generations (167)
- GIVEN, Human nature: 1. The small liking for new things (37)
- SYSTEM, The living land: 10. Weather (21, 102), snow (22), floods (25, 140), soil (100), herds (103), woods (105), what grows wild and game (107), kinds that descend (146)
- SYSTEM, What is built: 8. Dams and lakes (27, 139), builds nobody raises (31), houses that wear (119), projects month by month (123), half-built houses (124), bridges and wells (133), upkeep and ruin (144)
- SYSTEM, Ways: 2. Ice and low water (24, 142)
- SYSTEM, People: 4. Groups (32), ages and dying (33), office work and professions as ways to live (43), sicknesses (58)
- SYSTEM, Ownership: 5. Inheritance (54), books that add up (84), homework, shares and contracts (98), land owned, let and taken for debt (109), what stands there already and buying out (145)
- SYSTEM, The market: 2. A wage for each work (49), how a price comes about (77)
- SYSTEM, Knowledge: 4. Finding ores (121), study that is paid for (160), how an idea comes (164), spread and forgetting (165)
- SYSTEM, Law: 5. A works without a rival (82), commons (110), the book of laws (147), laws that groups carry (150), work kept for people (151)
- SYSTEM, The world outside: 2. Settlers (53), what may be known after today (168)
- DECIDES, Families: 14. Children and leaving home (35), budgets (36), making at home (38), school they buy (41), first lessons at a table (157), choosing a trade (45), hours offered (48), the old (50), nursing at home (51), moving (52), savings and ventures (55), borrowing (56), each further hour, later (65), going to a larger town to shop (115)
- DECIDES, Farmers: 3. Pumped drainage (29), crops that pay (101), the farm's year and machines (104)
- DECIDES, Owners of works: 12. Founding (69), growing (71), closing (72), mines (73, 122), one roof or several (75), firms and shares (76), hands when the current fails (83), lawyers and accountants (91), houses for workers (120), a siding (130), machines that need never be there (169)
- DECIDES, Merchants and carriers: 2. Stocks and seasons (80), carriers and freight (81)
- DECIDES, Builders and companies that lay ways: 3. Made roads (128), railways and canals (129), roads round a town (131)
- DECIDES, Landlords: 1. Mills turned into flats (179)
- DECIDES, Banks and attorneys: 2. Banks (85), paying for what takes years (86)
- DECIDES, Councils and the government: 14. School by law (42, 158), straightening a river (30, 141), mint and silver (89), motorways and airfields (132, 173), quays and docks (135), trams (136), treasury (152), lending to towns (153), relief and pensions (154), councils (155), hospitals (161)
- JUDGEMENTS: 2. Nobody plans on a price at which nothing is to be had (78), ten in a hundred in what coin buys (90)
- RESULTS: 3. Hunger and famine (57), the six households (62), rent arranges the town (117)
- STORIES through several lines, needing no line of their own: 10. How a new good begins (79), electricity (170), telephone to smartphone (171), lorries (172), containers (174), antibiotics (175), chips (176), robots (177), trams and suburbs (178), the 300 years as one run (181)
- OUTSIDE (screens, saving, drawing, sound, record, edits, tools): 51. Marks of numbers (12, 96), naming and picking a planet (18), town page (63), following a trade (64), the count of recipes (66), tracts as a means of reckoning (99), moving the years (166), and 182 to 218 and 220 to 225
- HOMELESS: 20. First day: old ditches (28), who is there (59), jobs that stand (60), three starts (61), its works (70), its towns (112), its paper (180). Cost: ores under two towns (67), a deep shaft (74), back to ground and hours (95), one bill (125), reckoning of ground (126). Market place: areas (111), few towns (113), who keeps it (114). Names (116, 219). Water of a stream (26, 143). Fishers (106)
- TORN: 21. Planet or living land: rivers and lakes (23). Ways or what is built: tracks (127), rope inclines (134), mains and wires (137). What is built or living land: ditches and terraces (138). People or Families: births (34). Families or Farmers: own ground (39), the corn a family sells (40), the frontier (108). People, Knowledge or human nature: skill (46, 47). Families or Councils: the university (44, 159). Law or Councils: laws upheld (149), the court (156). Law or a judgement: who pays and who gets (148). Ownership, Law or Banks: failures (87, 88). Builders or Landlords: houses (118). Matter, Knowledge or the world outside: the list of ideas (162), ideas that open nothing (163)
- BRIEF who_hears: Knowledge, whole
- BRIEF one_store: judgement, how much to keep; the memory it needs belongs to each who decides
- BRIEF learned_losses: judgement, how likely a loss; its experiment would belong to human nature
- BRIEF gaps_close: Merchants and carriers; its tool stands outside
- BRIEF bold_founders: torn between Owners of works (or whoever founds, who has no line) and the judgements how much to risk and what a missing thing is worth
- BRIEF coin_at_work: torn between Ownership (a promise drawn on as walls rise) and Banks; every purse that puts coin out is touched
- BRIEF said_once: five judgements on purpose: patience (human nature, one temper a person), taking up (homeless), moving one's price, how much to risk, when to give up
- BRIEF own_masters: torn between Families and Owners of works, with one purse for both
- BRIEF own_roof: torn between Families who build for themselves, What is built and Ownership; Landlords lose their sole claim to rooms
- BRIEF law_and_offices: a bundle of ten: Law (1, 2), Councils (3, 10), ideas (4), offices and nursing (5), a judgement (6), Banks (7), Families (8), living land (9)
- BRIEF late_works: homeless as a whole, since it is a time: a later first day (3, 4), Owners of works and what a missing thing is worth (0, 1, 2), stories (5)
- BRIEF feeds: no such brief in missing-pieces.js. Row 0c of ROADMAP.md (feeds_itself, line 39): People, who eat, and Ownership, whose books let a week's meal count as eaten when one thing ran out

**Not read**

- The full 'seen' and 'needs' texts of most pieces: I read all 225 names, the first 170 to 420 characters of 'seen' for each, and 'needs' for 18 of them
- Design pages 3, 6, 7, 15 to 20 whole (only single lines by search); pages 4, 5, 8 to 11, 13, 14 and 21 with long paragraphs cut short
- The reports in .claude/reports other than zoomout3.json
- OPEN.md, HANDOVER.md, TREATIES.md and BUILDERS.md, but for single lines found by search; ROADMAP.md beyond its first gap table
- The code beyond the heads of about 25 files and the lines cited; claims about what code does rest on those heads and lines and not on a run
- The older briefs in missing-pieces.js, but for their titles
- Whether other parts read smoke, ore left or stream shares from a second place: I did not search for every reader

## Who holds which fact in the code

**Where it breaks**

- 'What is built' is the worst line. It says one system holds every house, works, bridge and wire, how far it has risen and how worn it is. In the code no part holds that. It is spread over five, with four different measures of wear, and nothing compares them.
  *Where:* Houses and their wear in thousandths: land/src/lib.rs:328-339. Works and the wear of each part: works/src/memory.rs:127-139. A way's soundness: ways/src/lib.rs:142, and beside it 'years without repair' for links, sites, nets and walls: building/src/lib.rs:172. Pipes, wires and walls stand only in building/src/lib.rs:138 and 147. Size and kind of a public house: state/src/hall.rs:52-65. For a hall of the old country building does not ask state but works size out from the plot: building/src/parish.rs:173 and 207-220
  *Change:* Either write under the line 'today five parts hold it: land, ways, works, building, state', or make one register of built things a piece of work. Do not leave the line as if it described the code.
- Ownership does not hold 'every load, piece of ground'. For farmland three parts have an answer and none can say whose a given field is. The ledger of the ground has all worked land as the farms' of the town. The landlords' part is one share a town in fields, and the leases in the books are measured again from that share once a year. What families own is a third list in fields.
  *Where:* Ledger: land/src/lib.rs:209-214 with Party::Farms (fields/src/ground.rs:449-453). Share: fields/src/town.rs:205. Leases made and re-measured from it: fields/src/owners.rs:246-275, all written on one 'home tract' (line 266). Families: fields/src/held.rs:110-113. The check looks only for odd numbers and owned > held (held.rs:1062-1068); nothing sets the three beside one another
  *Change:* Keep the list and put farmland under Open as a known difference in the code. This is where the list is right and the code should follow it.
- Goods outside the books. Corn in the ear, seed in the lofts, hay, feed corn, beasts and what waits at the farm gate belong to somebody and are in no store of the books, so 'every load' is not in Ownership.
  *Where:* fields/src/held.rs:69-90 ('so the books do not know of it', line 82); fields/src/town.rs:151-155, 162-170; herds in fields/src/plot.rs:148-161
  *Change:* In the line of the living land say: 'and what stands or lies on the farm until it is threshed or sold'. Or name it as a difference.
- The draft gives 'where they live' to People and, by its own words, also to Ownership, since a lease of rooms is a promise. The code has three answers: the group's market (people), the street (a lease in the books) and the tract (reckoned daily by towns from the hands that the fields ask for).
  *Where:* people/src/group.rs:19-20; books/src/lib.rs:206, 228; towns/src/today.rs:209-243, posted as Board::live (towns/src/lib.rs:468). people cuts its groups in two by that estimate: people/src/along.rs:36-66 and people/src/lib.rs:552-559
  *Change:* People: 'which market they belong to'. Ownership: add 'every promise: of work, of a room, of a loan'. Say that the place of a villager is an estimate.
- 'The world outside' as a system goes against page 2, which is above all pages. Page 2 lists the earliest year of an idea among the given things. The draft moves it into a system that 'goes its own way'. In the code that world does nothing by itself either: a list of dates, and one curve of how well people live.
  *Where:* isolated-state-design/02-principles.md:27, 30, 32. Curve: people/src/passing.rs:209-211. Dates of laws read straight from the facts: state/src/laws.rs:134-151. The draft also says 'later what they buy and sell', while 01-the-game.md:13 says that no good comes in or goes out
  *Change:* Move it to Given: 'The world outside: the earliest years of ideas and laws, and how people live over the sea'. It becomes a system on the day it trades or answers back.
- Missing among the given things: the state of the region on the first day. Page 2 has it in both of its lists, and the code spends a whole plan on it.
  *Where:* 02-principles.md:28 and its fifth thing that goes in ('What is already built, and how many people there are'); TREATIES.md:94 (treaty 86); board/src/opening.rs
  *Change:* Add a line to Given: 'The first day'.
- Missing among the systems: what things have cost. The draft's market holds only who offers and asks 'today', and prices are a result. But the last, slow and going price is a fact that nearly everybody reads, and it has no line. In the code it is held in world, not in market. Reading it in many ways has already caused a fault.
  *Where:* world/src/wares.rs:75-106; the rest is private guesses (see table). Commit 76b58902: founders took all who went without at a price that a tenth would pay. .claude/reports/same_decision.md, family 3, counts at least eight readings
  *Change:* Market: 'who offers and who asks, and what was paid here before'.
- Which market a tract sells in is held twice, by fields and by towns, and is posted twice from the two copies. It has caused at least one stop of the world. The list does not say who holds it.
  *Where:* fields/src/lib.rs:129 (posted as TractLine.market, fields/src/show.rs:59-76); towns/src/lib.rs:111-112 (posted as VillageLine.town, 472-476). Kept alike by Call::District and by one look a year (towns/src/ground.rs:196-202). fields sends a tract on to another town when the one named has ended (fields/src/lib.rs:286-293), towns then ignores the call (towns/src/lib.rs:442-444); from reading, the two can differ until that yearly look. No check compares them. Fault: commit 6d8f0b8f
  *Change:* List: none, or 'whose market a piece of land belongs to' under The market. Code: one owner, the other reads the board; or at least one line in the monthly check.
- 'One purse, one temper and one memory' for one person is not so. A family has one patience when it lends or buys shares and another when it lets or builds houses, both drawn 'for life' from different luck.
  *Where:* people/src/group.rs:376 draws under 'habit' then 'patience' (market/src/habit.rs:58); towns/src/today.rs:266-269 draws under 'patience' from the same key; used in towns/src/rooms.rs:202 and streets.rs:256. A third for the owner of ground over an ore: knowing/src/search.rs:162
  *Change:* Keep the sentence, since it is the right rule. Mend the code: post the group's patience on its line and let towns read it.
- Law 'does nothing by itself' and 'councils and the government decide' are both untrue today: answers come into force by themselves in their year, and no council chooses them.
  *Where:* state/src/laws.rs:4-6 and 144-151. Page 2 allows it until politics comes (02-principles.md:43)
  *Change:* Law, third column: 'until politics comes, each answer comes in its year'.
- Order and theft are cut in two and nobody owns them. trade decides how much is stolen and who has it, state pays the constables, and only merchants are ever robbed. A family that is hungry does not decide to steal.
  *Where:* trade/src/thieves.rs:18-22 and 39-66; state/src/chores.rs:254-255; watch reaches trade over the board (state/src/council.rs:83)
  *Change:* No new system. Law holds what is forbidden, the council pays the watch, and stealing is something families do: add it to what they can do.
- Among those who decide, whoever looks for ore is missing. The draft's story of the gold rush needs them, and knowing decides for them today.
  *Where:* knowing/src/search.rs:1-11, 49 and 208 (sends the plan of a borehole)
  *Change:* Add 'Those who look for ore' to the deciders, or write 'landowners, who may bore for ore'.

**What held**

- Coin, stores, debts, shares and leases have one holder, the books. Copies elsewhere (Firm.owners, Job, Let) hang on a deal's number. Those I opened are re-read from the books or dropped when the deal ends: works/src/firm.rs:54-64, trade/src/carrier.rs:586-589, building/src/project.rs:65-68, state/src/hall.rs:234-240, towns/src/rooms.rs:91-95.
- How many people there are: people alone holds it. towns adds it up daily from the board (towns/src/lib.rs:182-193), and state and knowing count in rounds. These are late readings, not second counts that go on by themselves. people also checks that no group stands in two towns (people/src/telling.rs:780-788).
- Health and sickness: only people (body, fevers). I found no second holder.
- Which law is in force and since when: only state (state/src/laws.rs:15-23). Others read the board. people keeps a copy that is read anew each week (people/src/town.rs:647-648).
- Ore left in the ground: only land. knowing keeps what is known of it as a share, and measures against land (knowing/src/below.rs:50, 77). That is the right cut between a thing and the knowledge of it.
- The four skills are not one fact kept four times. See the table: they answer different questions, so I could not break the code here, only the word.
- Results nobody builds: I found no rule that sets how large a town is. A market begins and ends by a sum of hours saved (towns/src/ground.rs draws, towns/src/life.rs). The row for a town is a record, not a cause.
- Judgements hold nothing: cost says of itself that it has no memory (cost/src/taking.rs, head; ARCHITECTURE.md:87), and I found no struct there that is kept with a game. I searched it, I did not read it whole.

**All of it**

- HOW TO READ: fact | first holder | second holder | what keeps them alike | fault that came of it. All from reading the code; nothing was run.
- Skill | people: how well a group knows its trade (people/src/group.rs:225) | works: how well a plant goes by its way, and a gift for life (works/src/memory.rs:71, 144); knowing: how well a town can do an idea (board/src/pages.rs:456-458) | works and knowing pull at each other in a ring: a plant learns only a little beyond its town (works/src/week.rs:369-370), the town learns from its better plants (knowing/src/skill.rs:117-123). people's figure is tied to neither | no fault of the facts. The sum that turns skill into hours of a machine stands three times (cost/src/town.rs:148-149, works/src/machine.rs:46-47, fields/src/tools.rs:190-194) and works had it wrong once (OPEN.md, first list)
- Who goes by an idea | works, farms and homes each for themselves (works/src/taking.rs:33, fields/src/tools.rs:106, people/src/taking.rs) | knowing's own share for ideas nobody decides on, and also grown for the others (knowing/src/lib.rs:63, using.rs:38-41) | farms' own word is preferred (using.rs:20-23) | none known
- Who lives where | people: market | books: street, by lease; towns: tract, reckoned from field hands; fields: who works which holding | District and Along calls; daily reckoning | yes. New towns went hungry because people came without larder, bench and fields: ten of fourteen foundings (commit bbf964fa). Screens once had a fourth answer of their own that was wrong (e6294dbc)
- What a town is, and whether it stands | towns (towns/src/memory.rs:14-22) | a row with its own 'gone' in people (town.rs:350), fields (town.rs:41 alive), state (council.rs:25) | Call::TownGone | yes: farmed for a town that was not there (6d8f0b8f), houses of a dead town 'lived in' for fifteen years (f921c8a8). By their titles also 4808baf2 and 53187f6c
- Whose market a tract belongs to | fields/src/lib.rs:129 | towns/src/lib.rs:112 | District, and a look once a year | yes, 6d8f0b8f
- Rent of a room | books: what each lease pays | towns: last ask of a street (memory.rs:180); people: shelf rent and a gliding yearly rent (group.rs:265, purse.rs:266) | looked up again on market days | none known
- Rent of land | fields: per tract, per town, and a slow one (plot.rs:234, town.rs:114, 208) | books: leases; state: a quarterly count (state/src/visits.rs) | leases re-measured yearly | none of its own that I know; OPEN.md notes the farms are taxed by what their ground should leave
- Rooms | land: houses and how many stand empty | towns: rooms and let rooms by street; books: leases; people: rooms by group, read from its leases weekly (rooms.rs:25-47) | towns writes the empties back into land (rooms.rs:187-193) | yes, houses of a dead town (f921c8a8)
- What somebody ate | people: body and wants had (group.rs:91, 320) | fields: what a hectare feeds, seed eaten (held.rs:75-79, 104); books: stores | goods pass through the books except seed, ricks and hay | none known
- What a price is | world: last, slow, going (wares.rs) | own guesses: fields prices (town.rs:54), trade worth (house.rs:102), works usual (memory.rs:271), people offer (shelf.rs:66), knowing last price anywhere (seen.rs:26) | each is meant to be a private belief. That is right and not a double | yes, but from reading 'asked in vain' in many ways (76b58902)
- Smoke | people alone, by town (people/src/town.rs:412-415) | none | - | not a double but the wrong home. Coal from a firm's own pit and power stations smoke over nobody (OPEN.md:112)
- Foul water | state: share of a town with mains and drains, from building's nets | people reads it weekly (town.rs:656) | read anew | none. No river is ever fouled: I found no such figure
- Patience and temper | one draw for each role: people, works (found.rs:41-46; firm.patience and mind.patience from the same draw at founding), trade, banks, fields, building | towns draws again for the same group | nothing | the double patience of landlords. No visible fault traced to it
- Memories of loss | books: who paid whom late, and what a seller lost by kind of buyer (trust.rs:29-66) | banks: who hurt whom (memory.rs:176) and what loans lose (65-67); building: bills that ran over, and floods (lib.rs:149, 188) | nothing, they are different losses. Only 'hurt' and the books' names overlap in part | gap, not double: neighbours who lend and buyers of shares never learn (same_decision.md, family 5)
- Years of ideas | facts | knowing's own copy, which the player can move (knowing/src/lib.rs:76, 119, 287-291) | nothing | possible: farms still go by the year in the facts (fields/src/taking.rs:31, 44), so an idea moved earlier by hand may not be thought of by farms before its old year. Read, not tried
- What is known where | knowing | towns people have heard of (people town.rs:405), kin (402-403), where newcomers came from (people, and knowing/src/lib.rs:67) | nothing | none yet. Page 22 wants one reckoning, and these are what it has to replace
- Stocks under seal | books: a load lies in the store it goes to from the day it leaves | trade alone knows that part of it is still on the road (house.rs:110-113, 289-293) | trade subtracts it; monthly check (trade/src/check.rs:25-35) | yes, twice the world stopped: 2d1febd1 and b204dc7f. Best case for moving a fact: the books should say what is under way
- PLACE 1, the world outside in people, knowing and state | change the LIST (to Given). The dates already lie in facts; people keeps only ties, namely who came, who sailed and what news went over (people/src/lib.rs:129-138). Lost: nothing, until it trades. Code: only farms' use of the date needs a look
- PLACE 2, skill thrice | change the LIST, not the code. People: skill in a trade. A works: how well it has run in. Knowledge: how well a town can do it. Folding them into one would lose the good master, the hands who keep their trade when the mill shuts, and the town that forgets when all its mills shut. One small change in code: a single function for what a machine does with a given skill
- PLACE 3, what is fouled | change the CODE, but only when rivers or soil are to be fouled. Smoke alone can stay in people: moving it now gains nothing for deaths and costs a page on the board. The list's place is right for later. Until then the living land's line promises something that is not there
- PLACE 4, knowing among those who decide | change ARCHITECTURE.md, not the program. knowing is a system, and its one decision (boring) belongs to landowners. Moving search.rs out would lose its sight of hidden beds and gain little
- PLACE 5, towns among those who decide | nothing in the code. The crate speaks for landlords, founders of a market and those who lay streets, and keeps the register of places. In ARCHITECTURE.md say so in a line. Splitting it would put rents, building and mending in one part and streets in another, though each needs the other daily
- PLACE 6, theft in trade, constables in state | change the CODE later and a little: move who steals to families, so that hunger decides and farms and works can be robbed too. Keep the watch in state. What would be lost now: a cheap rule that gives constables a reason. Not urgent
- ORDER I WOULD MEND: 1. loads under way in the books; 2. one holder for the market of a tract; 3. a family's one patience (a few lines); 4. whose a field is; 5. a register of what is built. The first two have stopped the world before.

**Not read**

- Nothing was built or run. Where I say two copies can differ, I read it and did not see it happen, except where a commit says so.
- I went through the kept structs of people, works, fields, trade, building, towns, banks, state, knowing and land by a script that listed them. Cut off by length: the end of people/src/studies.rs, trade's last lines, land's later structs (Street, Lode, Pond, seen in part), the end of books and all of ways (I saw only half of Link), and market after Ask. The board's pages I saw only where cited.
- Function bodies: only the passages cited. Hardly opened: fields/src/choose.rs, open.rs and grow.rs; building/src/promote.rs, project.rs and company.rs; trade/src/carrier.rs; banks/src/lend.rs and papers.rs; world's day and acts.
- The crates planet, matter, record, game, views, screens, scene, drawn, sound and app were not read, though record and screens keep figures of their own.
- Design pages read whole: 0 and 23 as drafted. In good part: 2, 12, 14 and 22. The others only by search.
- Reports: same_decision.md nearly whole. OPEN.md to about its middle, TREATIES.md in parts, the other reports only by search. Commits 53187f6c and 4808baf2 have no message beyond their titles, and I did not open their changes.

## Where 104 faults of this week sat

**Where it breaks**

- THE FIRST DAY HAS NO LINE. More faults sat there than on any single line of the draft: 18 of the 104 I sorted. An old country is laid out by a plan that has to know something of every system. Where it guessed instead of asking, the country opened wrong: 1900 without a field, farms with more than half of all coin, half the clerks the laws want, nothing begun in the tan pits. The draft's 'Given' is only what the game does not change, so nobody would look for the opening there.
  *Where:* Page 2 already calls it given: isolated-state-design/02-principles.md:28 ('The state of the region on the first day | Everything after it'); page 15 describes it at 15-three-hundred-years.md:88-90. The draft names it nowhere. Code: works/src/usual.rs (994 lines), people/src/usual.rs, state/src/usual.rs, fields/src/open.rs; TREATIES.md:94 (treaty 86). Commits 651ee46d, 698f73c4, b5fe5280, 8868a6e2, 0994e829, 3c971d0a, abe9ad22, 951f71a1 and ten more in the table.
  *Change:* One row under Given: 'The first day | how a country stands when the game opens: people, fields, houses, stocks, coin, debts | page 15', with one sentence: 'It has no rules of its own. Each line of this list answers for itself.' Three mends did just that: 8868a6e2 (clerks counted by the hall's own function), 5659000c (ground laid by the farmer's own weighing), 113b655b (fallow by the farmer's rule).
- 'TOWNS: NOBODY BUILDS THESE' HIDES A FACT THAT SOMEBODY HOLDS: which market a field and its people belong to. When that fact changes, everything told by town has to go along. It did not, 12 times: larders, work places and fields stayed behind; landlords lost their land for nothing; the year's births and deaths stayed with the old town; people stood on two towns' lines; a council's coin lay in another town's purse. The draft's market holds only 'who offers and who asks today', and its people only 'where they live'. Nobody moves house when a market is founded, so neither line covers it.
  *Where:* Draft lines 36, 34 and 53. The fact stands in many places: tract (board/src/pages.rs, TractLine::market), household group (people/src/group.rs, Kind::town), store (books/src/lib.rs, Store::town), street (land/src/lib.rs, Street::town). TREATIES.md:10 (who decides it) and TREATIES.md:144 (what has to go along). Commits bbf964fa, 8d3d3eec, 6550cf27, 00e5512b, 36844a7c, 07419c39, 6d8f0b8f. .claude/reports/few_markets.md:19-26: 10 of 14 foundings hungry before, 0 of 14 after.
  *Change:* In the market's 'What it holds': 'who offers and who asks today, and which market each field and household belongs to'. Under Results: 'Towns, as places people talk about'. Add the story 'A village gets a market' to 'Does it hold?': today it finds no line for the change itself.
- MAKING AND USING UP HAVE NO LINE. Matter says what can be made, owners decide to make it, ownership holds the loads, people 'eat'. Nobody holds the step in which goods go in and others come out. That step has one rule, 'a run does as much as its scarcest thing allows', and it was wrong or misused in 10 faults: the dinner that ended when the milk was drunk, linen waiting for sour milk, a cart for 0.00002 of a horse, boats for a spare sail, shoemakers for 1.4 kg of thread, iron for a hundredth of a tonne of fireclay.
  *Where:* books/src/act.rs:350 ('The scarcest thing decides') and people/src/using.rs:210-213. The tree I read (1e4d0033) books eaten, burnt and worn as three runs, but all food is still one, so the dinner is not mended (OPEN.md:541-549, commit 9254df93: about half of all food is free). Also 952a15a2, f0905e07, 0ff3f1e3, 7f2d34cc, 4b0ca092, fd2ad737, a647d350; .claude/reports/start_later.md:64. The draft's own story 'A loaf' (line 63) has no mill, no oven and no baker, so its test did not notice.
  *Change:* Smallest: in ownership's 'What goes on there by itself': 'what is due falls due; goods are made into others, eaten and worn out'. Mend the loaf: 'living land, ways, matter, owners of works, market, ownership, people'.
- 'EVERY FACT IS HELD BY ONE OF THEM AND BY NO OTHER' IS TOO WEAK for ownership. In 14 faults what was only meant, promised or held for somebody else was counted as had: corn wages promised and never paid, the government's coin for schools counted as idle, one trust given ten times over, a farm's second buyer handing the first one's field back, waited-for machines counted as in use, a maker's sales counted as income before the yarn was paid. Each fact had one holder; its state was missing.
  *Where:* 4a9475d1, 6145f7b5, 98c6aed2, 20c26be2, 604516c4, 69c5e866, ca6d6cc8, 1838adfb, 898b5137, dc2e08ee, 97e95229, b204dc7f, a190622a, 94470693. Draft lines 14 and 35.
  *Change:* One sentence under the systems table: 'What is meant, what is promised and what is had are three things. Only what is had can be eaten, spent or lent.' In ownership's row: 'every coin, load, piece of ground, share, debt and promise'.
- TWO LINES HOLD THE SAME THING BY THE DRAFT'S OWN WORDS. People hold 'where they live', but the lease of rooms is a debt with a street and a rent, and so ownership's. The screens once invented tenants because the two were not told apart. Who holds a field is in the draft ownership's alone; in the code it stands in three places.
  *Where:* Draft lines 34 and 35. e6294dbc: 'every lease of rooms names its tenant, the street and the rent'. Ground: the land's book has Party::Farms, the families' part is TractLine::own, who holds how much is Board::holdings by `fields`, leases are in the books (TREATIES.md:76, fields/src/held.rs:1-9).
  *Change:* People: strike 'and where they live', or write 'and in which town or village'. Ownership: add 'and who lives and farms there by which lease'.
- PRICES ARE CALLED A RESULT THAT NOBODY BUILDS, BUT THE MEMORY OF PRICES IS HELD, and reading the wrong memory was the most common fault of judgement: 8 times somebody decided by the last mark, the last month or his own last bid where years were meant. Halls and banks bid against themselves, a farm bought its own seed at 27,770 pounds, a builder's bill took nails at 394,994,257 pounds a tonne.
  *Where:* board/src/pages.rs:367-398 keeps seven prices for one good: price, going, told, slow, year_ago, next, turned_away. Commits def9de47, cc9f38b9, 7e7deb75, 05da3dc7, f988ee54, 61da1993, 5e22555c, 196aa95a. Draft lines 36 and 53.
  *Change:* Market row: 'who offers and who asks today, and what was paid before'. Page 23, first tool: say which memory answers which question (a bill: the month; ground and ways: years; the next market: the last).
- PAGE 23 SAYS 'WHAT PRICE DO I RECKON WITH' IS 'THERE, AND SHARED'. It is not. Three go round the shared answer, and for buying there is no shared rule at all: a hall's bid has no upper end but its coin. The draft leans on this row.
  *Where:* 23-how-people-judge.md:40 at 06ecd384, against .claude/reports/same_decision.md:97-100 and 122-133. The shared answer is cost::to_have (cost/src/lib.rs, 'Pounds for one measure of a good brought into a town').
  *Change:* Write 'there, and three go round it' and move 'how high do I bid' to the row on moving one's price.
- NOTHING SAYS HOW OFTEN A THING IS LOOKED AT. Seven faults sat between two clocks: milk soured daily while its market met weekly, families asked their field fortnightly in harvest, farms' day for a machine fell between two weekly looks, students came monthly, trust in the court moved once a year in steps meant for a month.
  *Where:* 601a8bf5, ce33a918, 50d3b303, c12a2de1, 8386ccd9, 26d83a3d, 927ec409.
  *Change:* None in the list. It belongs in ARCHITECTURE.md or the treaties; a clock on every line would make the page longer than it is useful.
- TRUST HAS NO LINE. How somebody pays and how far a court is believed were both held and both went wrong. Theft too: the hungry thief was never listed, so what was stolen left the world. The draft's open question 4 is therefore a real gap, with a fault behind it.
  *Where:* 8386ccd9 (trust in the court), 20c26be2 and eee64664 (what is known of how somebody pays), c1d0e2a2 (thieves); draft, Open 4.
  *Change:* Knowledge: 'what is known where, how old it is there, who hears whom, and how somebody pays'. Theft: a load that changes hands without a price, so ownership, with law saying what follows.

**What held**

- The split into 'holds something', 'decides' and 'judges' holds. I could place all 104 faults with it, once the lines above were added, and none needed a sixth kind.
- The living land, what is built, ways and matter hold as separate lines. Hardly any fault sat between two of them; the few (a road on two outlines, e400b3f5; the reach of a wall, 30fb06c1) were inside one.
- Leaving screens, saving and drawing off the list holds. Seven faults were of showing only (works that vanished when one looked back, invented tenants, a coach drawn as a motor car), and each was a screen or record that worked out for itself what a line holds. The rule 'every fact is held by one' covers them.
- The world outside as a line of its own: I found no fault that speaks against it.
- 'It is one purse, one temper and one memory' is not contradicted by the faults. The code still draws two patiences for one household (same_decision.md:63-66), so the sentence is needed.
- I expected judgements written several times to be the main trouble. They are not: 8 of 104. The latest mend of that kind changed nothing measurable (76b58902: 'neither foundings nor closings change beyond chance, so it is not why works die'). Sharing tools is good order, and no cure for hunger or dying works.

**All of it**

- HOW COUNTED: 104 faults with a cause named in a report or a commit message of the last four days. Each is put in one place only. The sorting is mine and some borders could be argued; the sample is of faults whose cause somebody wrote down. I checked the code only for the lines cited under breaks.
- RESULT: no line at all 28 (first day 18, making and using up 10) | between two that hold the same thing or its state 26 (which market 12, meant or promised counted as had 14) | a judgement 23 (written in several places 8, asked wrongly in one place 15) | inside one line or one decider 13 | between two clocks 7 | only in what is shown 7.
- ANSWER: the trouble is mostly NOT inside a line. The largest shares are where the draft has no line and where a thing changes hands or state. 'One who decides against the system that settles' is mainly the 10 of making and using up and the 7 of clocks: 17.
- BORDERS TO DRAW MOST SHARPLY, in this order: (1) the first day against every system; (2) which market somebody belongs to, and what goes along when it changes; (3) had, promised, meant; (4) who carries out a making or a meal, and what a missing trifle does; (5) which memory of a price answers which question.
- WOULD THE LIST HAVE PREVENTED THEM? As drafted, about ten at best (my estimate): the 8 sums written twice, the last month of sugar cane written twice (f81eb221), and the invented tenants (e6294dbc). It would have prevented none of the four large hungers: the dinner, the founded towns, 1900, and bacon beside the hungry. For founded towns it would even have misled, since it calls a town a result. With the changes above some 40 more would at least have met a question before they were built. A list does not find a slip such as an inn's bed that counts as a home; only a check that asks 'do the fields feed the people' does, and 651ee46d added that one.
- A. FIRST DAY, no line (18): 651ee46d a country of 1900 without a field: an inn's bed taken for a home, and no field counted as enough | 698f73c4 farms open with 6.96 of 8.02 million pounds | b5fe5280 a pound a hectare was more than half of all coin | 0994e829 no hides in the pits, no beer in the cellar | 340cc647 every bench stood still, no week lay before it | 8868a6e2 half the clerks that the laws want | 3c971d0a half the townspeople housed in villages | dd9f5284 nobody had a roof
- A, continued: 75fb1618 carriers without a cart | b8e715a7 bridges thrown away | fee5a6f0 wineries and not one vine or fruit tree | 951f71a1 every crop cut by half beside bare ploughland | 5659000c ploughed far more ground than was sown | 70a8d160 1,634 teachers of 3,410 planned | abe9ad22 a pit reckoned for an ore that is not there: 37 thousand million pounds | 2f4c3a37 a railway of 1840 weighed against lorries of 1950 | f7f64828 a state with pensions to pay and an empty chest | f81eb221 a last month written twice, with sugar cane sold where none grows
- B. MAKING AND USING UP, no line (10): 419d4d0f people eat what nobody took out of a larder (taken back in 862e1594, still open) | 952a15a2 linen waits for sour milk | f0905e07 a cart waits for 0.00002 of a horse | 0ff3f1e3 boats that never went out: a manager's few hours, a spare sail | 7f2d34cc 31 shoemakers idle for 1.4 kg of thread | fd2ad737 a mine closes because no rope is for sale this month | 4b0ca092 no iron for want of a little fireclay | e8995062 clerks without paper, doctors without physic | a647d350 all carts stand still for one barge | start_later.md:64 post offices of 1950 idle for a little current
- C. WHICH MARKET, between people, ownership, living land and market (12): bbf964fa a new town whose people left their larders behind | 8d3d3eec its land fell to one group for nothing | 07419c39 a farm takes its village to a market 187 km away | 6550cf27 births and deaths of the year stay with the old town | 00e5512b nine in ten 'new to town' who never moved, and people on two lines | lives.md:33 a town given up still counted its people
- C, continued: 07aca26d and 1551d0ef a town founded today stops the program | 36844a7c a council takes a purse in another town for its own and never pays again | 4eda69dd a finished hall that opened nothing for five years | 006f9113 dealers counted who were gone | f921c8a8 houses of a dead town 'lived in' for fifteen years | 6d8f0b8f and 25387ef0 fields farmed for a town that has ended
- D. MEANT OR PROMISED COUNTED AS HAD, inside ownership or between it and whoever decides (14): ca6d6cc8 and c3ab5fae a maker's sales taken for income | 4a9475d1 half of the corn wages never came | 6145f7b5 a corn wage counted twice | 98c6aed2 coin for the law's schools lent, spent and promised again | 94470693 a repealed law still paid for | 604516c4 the second buyer gives the first one's field back | 20c26be2 trusted ten times over in a day
- D, continued: b204dc7f a merchant sells what he gave to a daughter house | a190622a coin put in and lost still counts as put in | 69c5e866 one drill makes users of all who meant to have one | 1838adfb a crop's seed 'is to be had' since it stands in a plan | 97e95229 bread left for bacon that did not come | 898b5137 what homes planned to buy counted as spent | dc2e08ee corn drawn on ground that was only meant for it
- E1. A JUDGEMENT WRITTEN IN SEVERAL PLACES (8): 76b58902 what is asked for in vain, homes and founders | 4a5fb3fa what counts as large, building and cost | 2b0cb7db one power loom, two speeds | 231f35ef and 78a9659a the line finder's cost and the builder's bill | 883147ed the bill of a purse | 0fd24972 a bank's own length of a year | 954deb9e a drainage mill without its miller | 31bed2a5 carting: one sum on the first day, another later (1.6 to 15 hours)
- E2. A JUDGEMENT ASKED WRONGLY (15), first the wrong memory of a price (8): def9de47 a hall bids against itself | cc9f38b9 a bank bids up its own clerks, which killed the banks | 7e7deb75 a farm buys its own seed | 05da3dc7 and f65ba2bc bills at the last mark | f988ee54 a week's standstill laid on a few grams | 61da1993 a way judged by last month | 5e22555c ground broken by the month's prices | 196aa95a wheels held against a wage of 1750
- E2, the others (7): 6a372838 a bank believes what the builder hopes | 074e59c7 a lender forgets who is paid before him | b25c0e2e yarn reckoned though nobody sells it | e536bfe9 what nobody offers costs nothing | 5ce5b64e an offer without a buyer is no price | fe1040cf one of several lamps counted as all | ee1887d6 waiting for a wage at which nobody is hired
- F. TWO CLOCKS (7): 601a8bf5 and 6b11db09 milk sours daily, its market meets weekly | ce33a918 a family looks at ripe corn once a fortnight | 50d3b303 a machine thought of once in seven years | c12a2de1 students come once a month | 8386ccd9 trust in the court takes 36 years | 26d83a3d winter's detours stay after the thaw | 927ec409 a bus road pays twice a week or never
- G. INSIDE ONE (13). People: 1a8da82c hungry beside bacon meant for Sundays | 5181f261 a child not taught at six is never taught | cd6c4ab2 nobody to the high school by the mean of the year | ac21ebba the hungry charged for their own walk | d07ca450 all leave a bench together | 1611bc62 ploughing before threshing. Farmers: 8f66d9fe a great farm keeps fallow while settlers starve | 7a3374ee goats milked for their wool
- G, continued. Owners of works: ffe0591d shops pay hands who have nothing to sew | 899f9486 a cellar that failed fourteen times. Merchants: 9b919d29 every share rounded down to none. Banks: 5e1edd54 a run on the wrong bank. Order: c1d0e2a2 what was stolen left the world
- H. ONLY SHOWN (7): 1472f79e no works stood in April 1750 | e6294dbc invented tenants | a95a1a11 a drawn area stops the game | b211db94 the month before under this month's date | 5094df93 a hungry child 'for want of a teacher' | 06a33afa roofs turn blue with the price of slate | 20825a26 a motor car in 1750

**Not read**

- Commit messages: of 1,041 without merges I read the subjects of the newest 330 or so in full. Of the bodies I read about two thirds, cut at 420 to 900 characters; a stretch from 23 December and the oldest part I did not read. The bodies of merge commits not at all.
- Reports read whole: few_markets, leaves_its_plan, money, true_bills, own_ground, told_truly, schooling, water_rest, start_later, same_decision. Of begins_together, first_morning, households, harvests, on_credit, field_work, lives and losses only lines found by a search.
- Not opened: drawn_pieces, first_day, land_and_herds, later_life, player_things, quick, sourced_numbers, taking_up, town_look, water_and_wires, ways_laid, and all .json reports (zoomout1 to 3, compare, builders, posts, townstrue).
- Code: only the passages cited. That the mends do what their messages say I took from the messages, except the dinner, which I checked and found unmended in the tree at 1e4d0033.
- OPEN.md, TREATIES.md and ARCHITECTURE.md in parts. Design pages 2, 15 and 20 in passages, the other old pages not. Pages 0 and 23 whole, at 06ecd384.
- Nothing was run, so no figure here is measured by me.

## Twenty-four stories, and shorter or longer

**Where it breaks**

- Ownership does not name standing agreements: jobs, leases, apprenticeships, pensions, patents. Seven of my 24 stories turn on one (strike, apprentice, patent, pension, tenant put out, woman's own wage, marriage). A builder reading 'coin, load, ground, share and debt' would hold a lease or a job somewhere of his own. The program already does it right and the draft says less than the program. A patent has no place at all: Knowledge holds what is known WHERE, not who alone may use it.
  *Where:* 00:35. crates/books/src/lib.rs:200-225 has Job, Lease, Loan, Savings, Supply, Trust, Owned, Dues under one form; ARCHITECTURE.md:85 says 'every coin, load and promise'. A recipe only one works knows: page 10:121.
  *Change:* 00:35: 'every coin, load and piece of ground, and every promise (share, debt, job, lease, pension, sole right), and whose it is'.
- The world outside is on the wrong list. By the draft's own test it is Given: known before the first day, not changed by the game. The years of ideas already stand in page 2's table of given things. The wish to see how people live over the sea is a setting, and 'what they buy and sell' contradicts the closed region of the first release. A later second region is a second world, not this line grown larger. The one fact that does change, what settlers have heard of the region, is Knowledge.
  *Where:* 00:13 against 00:39. 02-principles.md:27 lists the earliest year as given. 01-the-game.md:13 closes the region to goods. ARCHITECTURE.md:135: a second `World`. The settlers' news sits in crates/people/src/lib.rs:129-138 (`Sea.news`).
  *Change:* Move it from the systems to Given: 'History and the far shore: the earliest year of every idea (for now of laws too), and how people live over the sea'. Nine systems become eight.
- Given lacks the beginning: who lives where on the first day, what stands, who owns it, what is known, old or new land. No line can say where a region's start comes from. Page 2 names it twice, and pages 14 and 15 are cited by no line of the draft although 00:3 says every page belongs to one.
  *Where:* 02-principles.md:11 (fifth thing that goes in) and :28 ('The state of the region on the first day'). 15-three-hundred-years.md:67-92. In code it is a thing of its own: `Opening`, crates/towns/src/lib.rs:570.
  *Change:* One more line under Given: 'The beginning | who lives where on the first day, what stands, whose it is and what is known | 15, 14'.
- Nothing holds the ground once people have worked on it. The planet does not change by definition, and the living land lists only weather, water, soils, life and fouling. Ore left in a bed, a cutting, a drained marsh and a new lake have no holder. This hits two of the draft's own nine stories (tunnel, gold rush) and three of mine (dam, canal, rubbish heap).
  *Where:* 00:13 and 00:23 ('rivers, ores') against 14-towns-and-land.md:71 (a mine is worked out), 08-building.md:36 ('Earth moved stays moved'), 04-climate-and-water.md:80 (a reservoir is a new lake) and :82 (a river straightened). In code: crates/land/src/lib.rs:98 lakes, :100 beds, :102 shaped, :392 `left`.
  *Change:* 00:31: rename to 'The land' and add 'what has been dug out of it, moved and dammed'. No new line needed.
- Law is said to do nothing by itself. Page 12 says the opposite: when those in favour have outweighed the others for some years, the law moves a step. No decider on the list changes a law either. So the largest thing about law has no home, and three accounts stand side by side: moves by weight (page 12), moves by date (page 2 and the code), does nothing (page 0).
  *Where:* 00:38 against 12-government.md:55 and :57. Dates allowed until after 1.0: 02-principles.md:43. Code: crates/state/src/laws.rs:106-109 takes the last answer whose year has come; who has a voice waits (`FOR_LATER`, :54-56).
  *Change:* 00:38, what goes on by itself: 'for now a law comes in its year; later it moves when those with a voice have wanted it long enough'.
- The same fact belongs to two lines in several places. (a) What a pensioner is owed: Law 'what is owed to whom' and Ownership 'every debt'. (b) Every road, bridge and wire: What is built and Ways. (c) Ice: weather and water are the land's, but 'ice' goes on by itself in Ways. (d) Who lives in a room: People 'where they live' and a lease. The code already doubles (c) and scatters wear over three holders.
  *Where:* (a) 00:38 / 00:35. (b) 00:32 / 00:33. (c) 00:31 / 00:33; frost by link in crates/fields/src/lib.rs:154-155 and open or shut water in crates/ways/src/lib.rs:195-197. Wear: ways/src/lib.rs:142 `sound`, land/src/lib.rs:339 `worn`, works/src/memory.rs:138 `worn`. (d) land/src/lib.rs:334 `empty` beside books/src/lib.rs:228 `Leased::Rooms`.
  *Change:* Law: 'the rule for what must be paid and to whom'; the sum due on a day is Ownership's. What is built holds the thing and its wear; Ways holds what joins what, and how full it is. Strike 'ice, mud' from Ways and write 'crowding; it asks the land about ice and mud'.
- The rule 'every fact is held by one system and by no other' is broken by the next row, since whoever decides remembers. Temper, memories, plans and what somebody would ask are facts, and no system holds them.
  *Where:* 00:14 against 00:15 and 00:43; page 23:29-32 (temper, what they have been through). In code `mind`, crates/works/src/memory.rs:56.
  *Change:* 00:14: 'Every fact is held by one of them and by no other, except what somebody wants, remembers or intends: that he holds himself.'
- A price is on the list as a system's work and as a result nobody builds. Page 10 describes how a price comes about step by step, so somebody did build a rule for it, and page 0 calls that having missed the cause. A price on a door is a third thing: one person's decision.
  *Where:* 00:36 ('a price comes about') against 00:53 and 00:55. 10-work-and-prices.md:86 and :152; the written price in crates/works/src/memory.rs:249-253 (`ask`, `tag`).
  *Change:* 00:53: 'How high prices, wages, rents and interest stand'. For open question 6: what a seller asks is his own until he brings it to market; from then on the offer is the market's.
- A market town is not clean. That towns grow and empty is a result. That a market is held at one place, and which land and people sell there, is a fact that others read, and no line holds it. Nor is a founding a result: somebody pays for a hall and dealers say they will come.
  *Where:* 00:53-55. 21-what-it-must-carry.md:53 lists 'what belongs to a town' among the things that must be one thing. 14-towns-and-land.md:21 and :27. crates/towns/src/lib.rs:112 (`sells`, 'The land keeps no such list') and crates/towns/src/founders.rs:1-24.
  *Change:* 00:36, what the market holds: add 'where markets are held, and who sells and buys at which'. This answers open question 7: nobody decides for a town; landowners and dealers found a market.
- Those who decide leaves out people who act together: unions, guilds, and the player. A strike needs somebody who calls it, and a guild decides whom to admit. The player of the first release changes laws, closes pits and founds towns, long before he heads a family.
  *Where:* 00:43. 12-government.md:33-34 (unions; a trade learnt by 'whom its members admit'). 01-the-game.md:29 (the player can add or remove almost anything). Code: a union is only a surcharge, crates/people/src/given.rs:134-135; the player is `Party::Hand`, crates/base/src/ids.rs:108.
  *Change:* 00:43: add 'Unions and guilds' and 'The player's hand, which stands outside the rules and is entered in the books by name'.
- Page 0 claims to stand above all pages, and page 2 says it wins against every page. By the README the lower number is right, so page 0 now silently overrules the principles. They do differ: page 2 lets five things in and takes out any rule that is neither one of them nor follows from them.
  *Where:* 00:3 ('the canonical list'); 02-principles.md:3 and :13; README.md:9 and :11 (unchanged in 06ecd384 but for one row).
  *Change:* Add to 00:3: 'It says where a thing belongs. How things must behave is said by page 2, which wins.'
- The practice of a works has no holder. It is learnt by all the works has made and goes with it when it is sold, so it belongs neither to the owner nor to the people. This is half of open question 2.
  *Where:* 00:88. 13-ideas.md:49 (works get better with all they make); 09-people.md:41 (a trade is learnt by people). In code three numbers: works/src/memory.rs:71 and :144, knowing/src/lib.rs:55, people/src/group.rs:78.
  *Change:* 00:32: add 'what is made in it, and how practised it is'. A trade stays with People; that a town knows of a thing stays with Knowledge.
- How well a law is kept is nowhere, though smuggling, theft and a government that fails all depend on it. Theft itself needs no line: it is what a hungry family does. It is built already, outside any line of the draft.
  *Where:* Open question 4 (00:90). 12-government.md:71 ('a law nobody is paid to uphold stops working'). crates/trade/src/thieves.rs:1-24; crates/state/src/lib.rs:96 `court`; crates/state/src/council.rs:55 `watch`.
  *Change:* 00:38: 'what is allowed, what must be paid, and how well it is kept'. Close open question 4 with that.
- What has happened has no line, and 00:3 does not say that it is left out on purpose. Page 21 lists it, and what the player has changed, among the things that must be one thing.
  *Where:* 00:3 leaves out 'screens, saving and drawing'. 21-what-it-must-carry.md:56-57; crates/record/src/lib.rs:1-8. I found no `record` among the Cargo files of the nine deciding parts I searched, so nobody in the region seems to read it.
  *Change:* 00:3: 'Screens, saving, drawing and the record of what has happened are not on it: nobody in the region reads them.'

**What held**

- The planet, matter and human nature are cleanly given. No story needed a fourth physical thing.
- The market as a line of its own. I tried to fold it into Ownership: the one says who would, the other who has. Page 21:76 expects the way of finding prices to be replaced again, so they must come apart.
- People (how many, how old, how skilled) beside families who decide. They sound alike, but an orphan, a sickness and an apprentice need the first with no decision made.
- Knowledge as one line for ideas, prices, finds and fear. Newspaper, patent, canal prices and riot all went through it without a second holder, except the sole right to an idea.
- A bank is cleanly somebody who decides. Its till, notes and loans are Ownership's, and sharing out a failed one is Ownership and Law.
- A council is cleanly somebody who decides. Only the code puts it in one part with the law (crates/state).
- The judgements hold nothing. I found no story that needed a fact kept there.
- The engine that ruins a trade, the computer that does a clerk's work, the bus line, the church tower and the felled forest pass with no new line. The list is as good for 2020 as for 1750.
- Fashion as a result holds, if it means that people take up what they see. Wants themselves are given and do not drift (page 9:62).
- Leaving insurance as a kind of promise in Ownership (00:82) is right and agrees with ARCHITECTURE.md:132.

**All of it**

- STORIES. Lines passed; then what turned up. LL = the living land, B = what is built, W = ways, P = people, O = ownership, M = market, K = knowledge, L = law, Out = the world outside.
- 1. A strike: L, P, O (the job), M, K. Missing: the union that calls it; O does not name jobs.
- 2. An apprentice inherits the shop: P (skill, kin), O, L (guild), B. Missing: his indenture; the practice of the shop itself.
- 3. A patent: Out (year), K, L, O. Missing: the sole right. The rule is law, the single patent is something owned. Page 12 has no question on it.
- 4. A canal freezes: LL, W, M, K, P. Two lines at once: ice.
- 5. A power cut: B (worn wire) or LL (storm), W, M. Two lines at once: the wire. What current does when it fails is told on page 10:25.
- 6. A monopoly broken up: L, council, O, M. Lines suffice, but the law has no answer 'broken up' (page 12:41 has left alone, price set, bought).
- 7. Two farms marry: P (kin), O, L (a wife's property). No missing line. In the game farms are one purse a town, so it cannot be seen (crates/base/src/ids.rs, `Farms`).
- 8. A pension: L, council, O, P (age). Two lines at once: 'what is owed to whom' and 'every debt'.
- 9. A bread riot: LL, M, P, K (fear), L (who has a voice). Missing: that law gives way (page 12:57). A crowd needs no line of its own; it is families who act.
- 10. Smuggling: L, W, merchants, K. Missing: how well the law is kept. From abroad it is impossible, as the region is closed; only untaxed trade within.
- 11. A newspaper: K, matter (paper), M, O. Passes. Whether people can hear what is not so is open on page 22:75.
- 12. A rubbish heap poisons a well: B, LL, P (sickness), K (germs), council. Passes on paper. In code smoke sits with people (crates/people/src/town.rs:415) and tips with works (memory.rs:346).
- 13. A felled forest that does not grow back: LL, O, M, K. Passes; soils and woods are there.
- 14. An engine makes a trade useless: Out, K, matter, M, B, P. Passes.
- 15. A tenant put out: O, L, B, P. Leases unnamed. Two lines at once: who lives in the room.
- 16. Money loses its worth: planet and land (silver), O (coin, notes), M. Passes; 'what a pound is worth' could stand among the results.
- 17. A church tower: B, council, O, P (Sunday). Passes. That anybody wants it belongs to human nature.
- 18. A language dies: P, K. Missing today, and rightly (page 22:74). If it comes, people carry it and K reads it. Custom is there already as something a town's people hold (crates/people/src/town.rs:356). That would close open question 5.
- 19. A woman earns her own wage: L, P, M, O. Passes once O names jobs.
- 20. A fashion: human nature, K, M. Passes.
- 21. A bus line: W, B (roads), M, P, a carrier as decider. Passes. 'Companies that lay ways' lay nothing here.
- 22. A computer model does a clerk's work: Out, matter, K, M, B, P. Passes.
- 23. A dam floods a village: planet, LL, B, O, L (forced sale), P. Missing: who holds the new lake. Page 8:110 leaves open where the people go.
- 24. An orphan: P, O (what was left), L (relief), council. Passes; groups with one purse hide the orphan.
- THE FIVE KINDS
- Law: system. Clean, except that nobody on the list changes it.
- Council and government: deciders. Clean.
- Bank: decider. Clean.
- Union, guild, company: deciders. The first two are missing.
- Price: a result (its height), a system's work (the day's) and a decision (on the door). Not clean.
- Market town: a result (its growth) and a fact (where the market is, who sells there). Not clean.
- The world outside: Given by the test, listed as a system. Not clean.
- The planet: Given, yet its ores and rivers are used up and moved. Not clean until the land holds what is left.
- A works: a building and its owner. Its practice belongs to neither. Not clean.
- FOR A SHORTER LIST
- World outside into Given: loses nothing a builder needs.
- Ways into What is built: the best case after that. Both name wires, and code keeps a road's wear with ways. It fails because rivers, sea and open ground are ways nobody built, and five kinds of people ask one question of them (page 21:51).
- Market into Ownership, Law into Council, People into Families: each loses a distinction shown above.
- FOR ONE LINE MORE
- Strongest as a system: 'who stands together' (parish, union, guild, voters), for strike, riot, guild and vote. It fails: membership is a promise, a voice is law, a weight is a count of people, and the union is one who decides.
- The worked ground: real, but widening the land covers it.
- The beginning, under Given: wins. Page 2 has it, nothing else can hold it, and it is a thing of its own in code.
- VERDICT
- Among the systems the shorter list wins, nine to eight. The one line more is no system: it is the beginning, under Given. Given goes from three to five, so the whole goes from twelve lines to thirteen. Everything else is mended by words inside a line.
- PARTS OF THE PROGRAM AGAINST THE LIST
- books = O. market = M. ways = W and part of B. land = LL (ground), O (who holds it) and B (houses). knowing = K. cost = judgements.
- people = P and families. fields = LL and farmers. works = owners and B. trade = merchants. building = builders and B. banks = banks. state = L and councils.
- towns = landlords, B, and the market places that no line holds. record, board, game = no line.
- So 'What is built' is the line least like the code: its facts lie in land, ways, works and building. That is the very trouble Stella fears, and the list should say so.

**Not read**

- Pages 3, 6, 7, 16, 17, 18 and 19: only searched for single words, or not opened. Page 4 above its line 23 only in a preview.
- OPEN.md (headings only), ROADMAP.md, HANDOVER.md, BUILDERS.md, TREATIES.md, TOY.md, OWNGROUND.md, SPEED.md, game-design/, comparison/.
- All reports in .claude/reports except the first four families of same_decision.md.
- Code: the lib.rs of land, ways, books, market, works, people, fields, state, towns, trade, building, knowing, record, world and board in part, and single files where cited. Not opened: banks beyond its list of names, matter, planet, cost, and everything that draws.
- Pages were read as they stand at 1e4d0033. The draft and page 23 were read at 06ecd384. A comparison of thirteen other pages between the two showed no difference.
- Nothing was run. What the code does is read, not seen.
