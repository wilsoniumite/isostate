# Where we are

**The question at every zoom-out, answered yes or no: is now the moment we commit to tuning?**
While a big piece of the economy is missing or only a stand-in, the answer is no, and nobody
works to make a run come out well. A plain fault (a unit, a slip, an order of steps) is mended
at any time.

| Stage | What it is | State |
|---|---|---|
| 1. First draft | the whole program written from the design pages | done, 22 December 2026 |
| 2. It runs | it compiles, lives, draws; plain faults mended; smoke tests | under way |
| 3. It is all there | every piece of the first release is a full implementation; the drawn assets and sourced numbers brought over | under way |
| 4. It is quick | the slowest year in under three seconds on eight cores | begun with a stopwatch |
| 5. Long looks | runs to 2050 read by eye; another review of the architecture; big changes if any | |
| 6. Tuning | numbers fitted over many histories, on three grounds: plenty, sensible and hard (end of `TOY.md`); real tests, golden copies | |

A zoom-out happens after every compaction of the managing session's memory and before a stage
is called done: `Workflow` with the name `zoom-out`. What it found and what was decided goes
below, newest first.

## Which worlds we try things on

Stella, 25 December 2026, late: "I'm not even sure what story we should be looking for." A country with free land may well spread out instead of industrialising, and a simulation true to its principles should have "maybe lots of environments that just behave like the Middle Ages".
She wants a good mix of worlds that we always run on, above all one with two rich lands and much water between them, the one filled "until the land can support its population", the other empty.

**What was true until now, and nobody had noticed:** every weighing of 25 December was lived on half settled land, because that is what `--start` gives when nothing is said. The same two planets fully settled (`--start settled`), three years, two kinds of luck, 0.15.0: the towns' share is as flat there
(planet 5 10.9 to 10.1 in 100, planet 7 11.4 to 11.0), and **the people grow as fast on full land as beside free land** (planet 5 4.7 and 4.4 in 100 in three years, planet 7 4.3 and 4.9). Three years say nothing about industry. But a full country that does not marry later does not know that it is full; `own_measure` changes just that, so ask again after it.

**How we shall know what to expect.** Never a story, but directions: the same land and the same luck with one thing changed (free land away, coal away, the sea dearer), and which way rents, wages, marrying, towns and machines must then go. Stella and Claude each write down beforehand what they expect. A surprise is a fault only
when it is traced to somebody who acts as nobody would.

**The worlds** (a proposal, to be built after `own_measure`): (1) an old land, full, with coal; (2) the same without coal; (3) the same half empty; (4) new land alone; (5) the full land and an empty one with a cheap sea between; (6) the same with a dear sea, by the freight and not by another map; and the cool country as poor soil.
**Not before the list of features is closed** (Stella, 25 December: big tests "will end up being slow", and every large feature throws their numbers over). Until then as now: smoke tests, and many times and places for a few years. After it the long lives run by themselves while nobody needs the computer; they are read, and hold up nothing: no figure of them is ever kept as the right one. At no cost, and at once: of the grounds of a weighing some are fully settled and not all half empty. Missing for (5) and (6): a start in which one shore is full and the other empty. To be kept in mind: ideas do not come before their year here, so our worlds can show why one takes them up and another does not, and not why nobody thought of them sooner;
and a region of some hundred thousand people may be too small a market for some machines whatever else is right.

## Zoom-outs

### 4. 25 December 2026, ten in the morning

**Tuning? No.** Matter with the planet and what the player has could be fitted; people, works, land and the later centuries not yet. 245 pieces were looked at: **164 are full implementations** (126 of 225 the last time), 46 thin,
25 broken, 4 missing, 6 belong after the first release. All of it, piece by piece with the lines of code, is in `.claude/reports/zoomout4.json`. An old country of 1750 is real and lives; what is broken now lies in the later centuries,
on new land, and wherever something large should be built.

What is new on the list, the first first. Each has its brief in `.claude/workflows/missing-pieces.js`:

| | Gap | Brief | State |
|---|---|---|---|
| **G1** | The spinning jenny and the hand loom have one recipe each, for a kitchen, so no works can ever have one: at the end of 1799 105 spinning works of planet 5 wait for a jenny and 88 stand idle for it, though it pays 27 times over. Nobody sells machines or lends for them | the recipes are in (`hand_loom.joiner`, `spinning_jenny.joiner`); taught to all of planets 5 and 7 in 1750, a shop for jennies pays in one town of eight after three years, for a town asks for less than one a month: who sells beyond the own town and who lends for a machine is the rest, with what the judge of the fifty years says (0f) | half |
| **G8** | Founders' sums are a dream: see (i) in row 0f. Next to nobody grows rich by a works, so hope that is heard has nothing good to tell | `true_sums`, after `own_masters`, joined with what the judge says | to come after the judge of the fifty years; in a trial in which nobody founds anything from 1770 a head has as much as with founders, so it is a fault and hardly the reason why nobody is better off |
| **G2** | The people of the first day are not those who live there afterwards | `first_people` | in (25 Dec, `first_people.md`): new land holds for thirty years, the plan of a later year farms with the machines of its year, has people at rest, and barns hold what a country eats. Left: hands that no longer plough stand idle in the towns of 1950 and 1990 (some 3 to 4 in 100 of their hours are wanted), 1950 ends with fewer people by fewer births, new land plants coffee for a market that is not there, `held::sows_the_rest` |
| **G3** | The later centuries open well and stop within two years | `late_works` | first part in (25 Dec, `late_works.md`): no works waits for a clerk's program or for a fuel nobody sells, the first day has prices that close, the state owes what was paid, fewer die from 1900 on. **Still broken:** within a quarter half to two thirds of the small shops and two thirds and more of the large works of a later year stand idle: orders fall evenly from the first week, long before anything is lacking (begin with `EITHER_WAY` in `works/week.rs` and the flow of orders on the shelf). Silver floods planet 5 in every later year. Debts, power lines and railways in the plan of the first day |
| **G4** | Nothing large is built in a live year | `great_works` | in (25 Dec, `great_works.md`): railways are founded, paid for and opened in a country that is given what it lacks, quays stand where the boats land, water works give water, dams are turned by their river. Left: most of those railways run nearly empty, and a country left alone still builds none, for a head has next to nothing to put into one (0f, 0g); no tram, no ring road, no dam seen built in a live year |
| **G5** | What a player reads first says what is not so (houses 'lost' that got wet), the chronicle tells of vegetables and not of smallpox, snow falls in June without a word | `first_evening`, for 0.13.1 | in (25 Dec, 0.14.0): `.claude/reports/first_evening.md` |
| **G6** | Nine small things nobody has drawn, cars that vanish from the streets, a dearer picture while the eye moves | `drawn_rest` | in (25 Dec, `drawn_rest.md`). Left: the picture while the eye moves is as dear as before; a motorway may end in the sea or run along the bed of a stream, which is how `ways` lays it; three roads in four cross a motorway on the level; plateaus that keep their flat top |
| **G7** | Our own pages have grown past what anybody can read | `pages_sorted`, when no other builder is at work | |
| **G11** | **The great looking-around, before the big playtest and not sooner** (Stella, 25 December). We look where we have built and at still pictures; she looks round and sees many things we never do. So: views drawn by lot and not chosen, over planets, years, seasons and heights, from the whole region down to a street; every map view as well; and films of what a player's camera does. Everything odd goes into one catalogue in two kinds: what may point at a fault in the data itself (map views are good at showing that, so each odd map is held against the figures behind it, and these come first), and what only looks wrong | to come. Whoever looks is fresh and is told nothing of what others found. Two look at the same views apart from each other: how much their lists overlap says roughly how many faults neither has seen. Stella has seen some herself and has said on purpose that they are not to be written down: the question is whether we find them. Ask her at the end which are missing | |
| **G12** | **The menders' yards swallow a country's coin** (Stella's own game, `.claude/reports/stella_plays_0.15.md`): £8.3 of 10.2 million lay in them by 1815, wages were gone and the houses fell to ruins. First of all things after `own_measure` | half in `own_measure`; the rest: a yard asks only for what can be had, is paid for what it has done, and gives back what is over | |
| **G13** | **The game does not say what goes wrong.** Wages fell from three tenths of all income to 3 in 100 over forty years and no page or paper said so or why; Stella: "I can't quite trace a single issue". And a graph that loses its spikes when months are folded into years | to come: slow changes of the whole country are news, each with its largest cause; the lines of *Where the coin is* say whose it is | |
| **G9** | **A question and not yet a fault** (Stella, 25 December: with free land about, moving out may be "the more rational decision"; see *Which worlds we try things on*). **In 0.15.0 the towns hardly grow at all** (three years, one luck each: planet 5 34,200 to 31,900 in the streets while the country goes from 294,600 to 308,100; planet 7 23,200 to 21,100; in 0.14.0 they had grown with the country, 30,800 to 34,800 on planet 5). Not looked into: weigh it with more lucks, then see whether it came with the first day's people, the great works or the later centuries. What stood here for 0.14.0: Towns grow as fast as the country and no faster (planet 5, five years, 0.14.0: 30,600 to 34,200 in the streets, one in nine all the time), and a house takes a year and a half to finish, in the streets as in the lanes. With masters in their shops much more is finished than before: 2,113 houses in the streets where it had been some hundreds, and hardly a room stands empty. What is still short at the end of 1752: of the hours of work asked for at glass two thirds are asked for in vain, and at doors a half | `town_houses`, a brief to come: what makes work gather in a town, and who makes glass | |
| **G10** | The cool country (planet 5, 48,-20) had its dearth after five years | with `first_people` | much better (25 Dec): 7,300 hungry in the worst year where it was 24,600, and 9,800 more of 400,900 alive, over six kinds of luck (t 3.4) |

**What closes the list.** Stella, 25 December, late: "you kind of have to be the one to answer that question". Not yet. What is still a missing piece and no number: (1) `own_measure`, being built; (2) the works of a later year, which stand idle within a quarter (G3); (3) founders who ask whether there is any yarn (G8); (4) why an hour makes no more in 1799 than in 1750 (0g), the least
known, for it may show a piece that nobody has thought of; (5) the clothier who brings yarn to a cottage and fetches cloth, by which much of the cloth of 1750 was made; (6) an old land and an empty one on two shores, the first "abroad" we would have; (7) doors, glass and houses in town (G9). Then the great looking-around (G11), our own pages (G7), and the list is closed. Large ideas
of Stella's are cheapest before that day, and she should be told so.

**When this list is done.** Stella, 25 December: "once we've gotten through all the big features list, once you're happy with the features list, I think it's then that we can really do the big play test and start tinkering and fixing those smaller bugs."

**What the afternoon taught.** Two pieces, each proven by itself, made a fault together that neither had (the towns counted their people a round too early). The smoke tests did not see it and a walk through the first minutes did: whoever joins two large pieces walks once.

**How the work goes** (one reader looked at that alone). A piece takes four to seven hours, second reader included. To do otherwise: figures in this file come from the merged program and never from a branch; an investigation is given
one commit and stays on it, and the tool that all its sides need is built once before they begin (four of them each built the same one in half an hour); before a piece starts its files are held against those of every running branch.


### A short look, 25 December 2026, seven in the morning

By the manager alone. Twelve pieces came in since the last one: everybody eats what he pays for, one rule for stores, who hears whom, what others fear, bold founders, carts and second shops, laws that need
somebody, builds and a year in a third less time, nothing pops in, and the game lives on a Mac.

**Tuning? No,** but the question has changed. Until yesterday it was why the country dies. Now one has lived fifty years for the first time (`.claude/reports/fifty_years.md`): 189,600 people in 1750, 340,700 in 1799. It does
not get better at anything, though: a head makes no more than at the beginning, ideas come and hardly anybody goes by them, prices halve for want of coin, and the old woods are gone. That is a gap in the rules
until somebody shows that it is only a number. Row 0f; four investigators and a judge are at it.

**How the work goes.** Commits that stand alone are tagged and taken in within hours, and that has worked from the first night. Every second reader found something wrong again; one built a program that checks every short cut
against the long way round. Two slips of the manager's own: a proof that compared the old program with itself because the new one had not been built, and a sum in pounds of the day read as goods.
The whole round of readers goes when `corn_over`, `first_bread`, `at_the_bench` and `houses_finished` are in.

### A short look, 24 December 2026, six in the evening

By the manager alone, after a compaction; the readers go round again when the wave under way is in, since it changes five of
the things they would judge.

**Tuning? No.** People in `main` still eat partly for nothing, and once they pay for it a tenth to a quarter die on every ground
that was tried. Judgements, stores and who hears whom are being built, and founders who are wrong now and then come after them.

**How the work goes.** Of the list below six rows are being built (the hunger, B3b, B4, B5, B7, B9), seven wait their turn (B2, B6, B8, B10, B11, 16, 18), and the rest is in. A piece takes four to six hours with
its second reader, and every second reader has found something that the builder had told wrongly: with `gaps_close` that the want of
carts looked cured and was only named otherwise. So the second look stays, however long it takes. Two things to do otherwise: figures come from planet 5 and
planet 7 and never from one alone, and a brief says which files it may not touch while others have them open.

### 3. 24 December 2026, four in the morning

**Tuning? No.** 225 pieces were looked at, more finely than before: 126 are full implementations, 58
thin, 12 broken, 20 missing, 3 stand-ins, 6 belong after the first release. Two parts are ready to be
fitted: matter with the planet (but for water by the season) and what the player has. The economy is not. It
stands on what nine builders are changing at this moment, and on faults that no list had, the first
three below. All of it, piece by piece with the lines of code, is in `.claude/reports/zoomout3.json`.

All twelve rows of the last gap table are in, and the country no longer starves: it loses about one
in a hundred a year (small region, 192,700 people to 154,800 in twenty years). Since money, true bills, the first morning and
lives came in that same day it grows, and with the harvests in to between 197,300 and 202,800 after five years (four kinds of luck). What is new on the list,
the first first. Each has its brief in `.claude/workflows/missing-pieces.js`:

| | Gap | Brief | State |
|---|---|---|---|
| 0 | Most of what is meant to be sown is not: three hectares in ten of the spring crops in 1750, half in the years after (seen by drawing it). It was the families' ploughing, which all fell into the weeks of sowing; ground is opened ahead now (`harvests`), and round the town that was followed 6 to 11 hectares in 100 are left when the weeks of sowing are over, where it was 8 to 24. The families still mean to sow more than they can | the rest in `OPEN.md`, with how families price their own hours | half |
| **0c** | **People eat what nobody took out of a larder.** A family's food, fuel and wear of a week are one run in the books, and a run does as much as its scarcest thing allows: when the milk is drunk nothing else is taken, and all are full. Measured in 0.12.1: people mean to eat 1.1 to 1.2 million kilocalories a year and 0.35 to 0.55 leave a larder. Every figure of hunger, corn and wages, in every report before this line, was read in such a country. With it mended (`db4ba326`) a tenth die in the first year and a sixth of the rest in the second | `feeds_itself` | in (25 Dec) with `feeds_itself`: people really eat and are paid for, and the country grows. After four years with all of this wave: planet 7 187,700 to 198,300 and 196,400, planet 5 294,500 to 310,100 and 308,400, planet 3 362,600 to 373,600; a cool country without groundnuts 385,100 to 380,100 after two years and 361,500 after four. **Open:** a dearth in the third to seventh year (row 0d) and the second year of 1900 (row 0e) |
| **0d** | Nobody keeps corn over from cheap years and each farmer goes by the price of this spring: great farms leave corn for woods and pigs, and a dearth comes in the third to seventh year. A rule of the first morning alone (`held::sows_the_rest`) carries the first two | `corn_over` | in (25 Dec) with `corn_over`: whoever has corn asks what it will fetch later, a farmer sows by the years he remembers, families dry, press and smoke what would rot, and towns burn grown trees. The cool country keeps 378,000, 384,000 and 377,000 of 385,000 after seven years where it was 319,000, 343,000 and 337,000 (three kinds of luck). **Open:** it still has a dearth, later and smaller, and takes less from its ground than it eats; and in the first two years a town goes hungry beside dear corn while the next one has it cheap: `bread_moves` |
| **0e** | The plan of 1900 has hardly any bread in it, and in 1901 farms wait for tractors that nobody sells while hands stand idle: planet 7 474,400 to 463,700 and 480,100 to 452,700 in two years, a tenth hungry; the whole of planet 1 loses 90,600 of 1,686,400 in one | `first_bread` | in (25 Dec) with `first_bread`: coin no longer lies on building sites, power stations do not wait for their own current, nobody lives by a wheel that is out of use, and a sugar house is as large as its season asks. Of a thousand people 109 and 135 a year died of hunger from 1900 on planet 5, and 4 and 5 do now. **Open:** the whole region of planet 1 from 1900 still starves, for there is no corn from summer on; what the plan means to eat is sugar and tins, and people live on corn beside it |
| **0f** | After fifty years a head makes no more than at the beginning. **Judged on 25 December** (`fifty_judge.md`): people are held against an England in which they do not live (rest, housework and marrying at English prices, housework for every grown son); set right, a head makes a fifth to a quarter more after seven years and half as much again after fifty. Coin, ideas and slack works are not the reason | `own_measure` | being built since 25 Dec, four in the afternoon |
| **0g** | **An hour makes no more in 1799 than in 1750,** with everything of 0f set right: 5.25 and 5.25 on planet 7. Benches make the same for fifty years, works do 30 of 870 hours a head, and on the land an hour falls from 8.4 to 6.9 while people grow by four tenths and nobody gets more out of a hectare. Why does the country not get better at what it does? | an investigation of its own when `own_measure` is in: the hectare (rotation, clover, dung, seed, breeds), the bench, the works | |
| 0b | The country leaves the plan of its first day within a quarter. Some twenty places where the rules of the days and those of the plan parted are mended: 46 to 50 in 100 of what the plan uses is used at the end of March in the small region, where it is 18 to 49 without them, and 39 in the whole one, where it is 24. What is still apart stands in OPEN.md with its sums (hands on the land, the rent of rooms, loads, benches without stuff, landlords who burn a tonne of lamp oil a head). And about half of all food is eaten without anybody having bought it: the mend is ready on `piece/leaves-its-plan-dinner`, and with it people starve, so the next piece is a country that feeds itself | `leaves_its_plan` | first half in, 24 Dec |
| A | School dies in the first weeks of every game and can never begin again: no teacher, clerk, engineer, doctor or student | `schooling` | in (24 Dec): lessons go on being sold, though they may thin out after some fifteen years, when purses run empty; clerks, teachers and managers last; an act builds schools, slowly, and finds their teachers; and a hall no longer bids against itself for clerks. Open: benches that change hands every few months, stuff to build schools of, doctors, nurses and engineers, tutors for the high school, clerks beyond need, a university that comes about by itself (OPEN.md, **School**) |
| B | Every town that is founded goes hungry within weeks, which outweighs everything else in a run. And markets run off: 18 on the first day, 49 four years later, since a market saves hours of a fallen wage and nobody has to keep it | `few_markets` | in (24 Dec): whoever comes under a new market keeps larder, bench, ground and work, and of 14 foundings none went hungry where 10 did. A market needs founders with coin, a hall and dealers; the whole region goes from 20 towns and 4 posts to 20 and 5 in five years. Open: a row of cottages for a works is ordered and never finished, large towns have no pull of their own yet, new land hardly gets a post |
| B3 | The same corn, milk or meat costs up to ten times as much in one of two towns 45 km apart, for years, and no merchant sends a cart. The game is about goods that go where they are wanted | `gaps_close` | in (24 Dec): four of the five carriers' yards had been ruined by dear oats within sixteen months, and a merchant never asked again whether more would sell. Both mended; four to six times as much goes from town to town in 1752 to 1754. `iso-run gaps` says of every gap why it stands, and so does the page of a good. Still in the way: too few carts are made, nobody breeds horses for sale, one house a town for each kind of goods, so nobody undercuts it |
| B3b | Freight costs up to three times what the way does and the yards carry less every year: a few dozen to a few hundred carts are made where thousands are asked for, farms keep every foal, and one house a town holds each kind of goods with nobody to undercut it | `carts_and_horses` | in (25 Dec): five causes for the want of carts, oxen beside horses, places on the cart, second shops by clerks, carriers and drovers; with the store rule and people eating the roads carry a third more than before. **Open:** horses still cost 100 to 300 pounds where rearing takes 3 to 16; new towns' loads still wait |
| B4 | Settlers have no roof: every room is let by somebody who builds to let, and nobody does so in new country. A post of 1753 has 113 rooms for some thousands on its land. And nobody owns the house he lives in | `own_roof` | in (24 Dec): a family with ground puts up a cabin with its own hours, whoever has no roof is counted every night and can freeze, houses in streets are bought, owed for, lost and handed on, and nobody lies where there is no room. On the whole of planet 1 nobody was without a roof in four years. Still in the way: no farmhouse from a mason is ever finished, for want of doors, windows and sawn timber; on new land hardly anybody lives by his field in the first year; nobody builds on a plot of his own in a street |
| B5 | Seven guesses say how much anybody keeps, and nobody remembers a hunger. One rule for all who keep anything, learnt from the shortages each has lived through (Stella, 24 Dec) | `one_store` | in (25 Dec): one sum for homes, benches, works, farms, merchants and carriers, by the shortages each remembers. With it and with people eating works no longer die out: from the first year to the fourth 515 to 593 and 544 to 590 on planet 5, 317 to 298 and 260 to 270 on planet 7, 736 to 656 on planet 3. That it steadies the price of corn is not sure. **Open:** a works thinks of each thing as if it alone could fail; fear that is heard is `fear_and_hope` |
| B6 | What pays only together is founded by nobody: founders look at the prices of today, and a good that does not pay is never looked at. Founders who are wrong now and then, and are sorted by what comes of it (Stella, 24 Dec) | `bold_founders` | in (25 Dec): a founder may make for himself what costs him most, one look in fifty reckons with what does not stand yet, and everybody hopes a little more or less than the sums say. In a made-up country where pit, mine and furnace pay only together nobody ever begins them without it, and they stand after six years with it. In the region it costs coin so far: more is founded and more fails, and not more stands after ten years. Over fifty years half as many works again are at work with it, and ten follies were told that others live on (`fifty_years.md`, one kind of luck). **Open:** failure sorts hardly anybody; 1990 has a fifth more births and an hour that buys a sixth less |
| B12 | Things are wanted at several times their cost and nobody makes them, while a fifth of all hands are idle: carts, doors, sawn timber, books, machines. And a third of the works of the first morning were gone after three years (no longer, since B5), on sensible ground too (537 to 351 on planet 5) | a brief to come | in (25 Dec) but for the houses: half of it went with carts and the store rule, the rest with `at_the_bench`: what a thing will fetch is one judgement, a first lot is as large as it is sure to sell, hours without yarn are lent to other work, and what only wears no longer stops the loom. A third more is made and a tenth more used at home, under every kind of luck on two planets, and a tenth of all hands have no work where it was a seventh. Houses are begun where doors can be had (`houses_finished`): 15,700 in three years on planet 5 where it was 96,900, and as many finished; the coin in them went from a fifth of all to a hundredth. **Open:** doors and glass are still too few, so towns hardly grow, and nearly all that landlords finish is of turf |
| B7 | Everybody hears of everything his own way: ideas by trade and road, founders all prices at once, the telegraph only as smaller stores. One system for who hears what from whom, and how old it is: page 22 of the design (Stella, 24 Dec) | `who_hears` | in (24 Dec): one page of the board says whom each town and way of living hears, how much and how late; ideas, prices, finds, movers, hungry people on the road and bad payers go by it, and the rules for telegraph, post and press are gone. A price from the next town is 4 to 5 days old in 1750 and 13 for half of all pairs, a day in 1900. **Open:** farmers and makers still know what a thing costs elsewhere today; a wire is not built or paid for between towns; what others fear is told and heard since 25 Dec (`fear_and_hope`): it changes next to nothing from town to town, since the market frightens a neighbour before anybody tells him; that the towns of 2000 share a mood about coin was withdrawn on 25 December: it came of telling one lender's loss as everybody's. Hope is heard too since 25 Dec (`heard_hope`), and what is heard is disappointment: 5 to 7 in 100 less after five years, for next to nobody grows rich by a works; how many found, are ruined or live does not differ from luck. A bank that kept its coin with one that broke falls with it within days; nobody lends to it, and no fright alone breaks a sound one |
| B8 | Coin lies still: a third to a half of it in half built houses, since nobody can promise a loan, and only households save at a bank | `coin_at_work` | after `own_roof` |
| B9 | Banks learn from losses, neighbours who lend and buyers of shares never do. Interest as patience, which is given, and fear, which is learnt; and an experiment whether one inborn fear can stand behind both patience and stores (Stella, 24 Dec) | `learned_losses`, which also builds the one home for judgements, temper and memories (page 23) | in (24 Dec): everybody who lends, buys a share or founds remembers what he lost and asks for it, one temper to a person, `crates/judging`. One inborn fear in place of patience was built, lived with for ten years, and taken out again: page 11 says why. It moves interest little; more firms fail with it than without, and nobody knows why (`bold_founders` looks) |
| B11 | A fact held by two, or what is promised counted as had: 26 of 104 faults sorted on 24 Dec. Loads under seal, whose market a tract is, whose a field is | `one_holder` | after the hunger, on a day when nobody else is at work on those files |
| B10 | The same decision written many times: how a bid climbs, how much of one's own goes into something new, when to give up, how patient somebody is (`.claude/reports/same_decision.md`) | `said_once` | after `gaps_close` and `own_roof` |
| B2 | Small works die out. Goods on trust are in (24 Dec) and hold hunger down, but do not keep small shops alive: a shop hires every hand by the week like a mill, and nobody is master in his own | `own_masters` | after `leaves_its_plan`, which has the same files |
| C | A family sells its corn at 0.6 of the last price each market day with no floor, so maize falls to a millionth and with it every bare living that is measured by it | with `harvests`, which already sets the work of threshing and carting under it (`Board::least`); what it is worth if it is kept: OPEN.md | in with `harvests` (24 Dec): nobody sells off the land for less than the work, or than it is worth at home |
| D | An earlier day is not told truly: card, tooltip and line give three figures for one town on one day. Thin cards, news by weight, areas, renaming | `told_truly` | in (24 Dec): a month that is looked back on is lived again and shown whole. Open: the paper tells the largest town anew each time two of them swap places |
| E | One ore ends a region's light: bones, vessels without stainless steel, ovens without fireclay, chains whose ores lie under two towns, machines that need never exist, chips and panels by generations | `every_need` | in (24 Dec): bones for matches and glue, vessels with linings, clay for fireclay; without chromite and platinum 5 goods are lacking where it was 57; a founder's firm opens the pit under another town; every way says where its numbers come from. Open: limestone, clay and building stone have no second way; smoke is never washed, so no gypsum comes of it; shops and offices stop with the current |
| F | Ice and dry months, old ditches, pumped land, won ground, bridges by their span, wells, buses, fish | `water_rest` | in (24 Dec) but for won ground: no town weighs walling land in or cutting off a loop of its river (OPEN.md) |
| G | Roads round a town, sidings, inclines, dry holes, dead lines | `ways_rest` | in (24 Dec): roads round towns, branches into a yard, wagons on a rope, dry holes remembered, dead lines that become paths, lines of the years before that ask tolls and are given up. Open: roads round towns soon lie empty, no airfield is worth having on ground of this size, a rope is not drawn, and nobody has watched a motorway being laid in a live year |
| H | Laws without anybody to uphold them, who pays and who gets, offices and courts that nobody buys from, a family that borrows | `law_and_offices` | in (25 Dec): a law holds as far as people count on clerks, constables and judges, town by town; new land has no law and no government until it can feed one; each answer says who pays and who gets; the government lends to towns; large plans are carried by several banks; doctors, teachers and clerks go on being learnt. **Open:** a country begun in 1960 goes hungrier for want of clerks to pay relief; toll companies, shares and cables have never been seen at work; nobody insures anything |

Rows 17 to 19 of the table below stay open, and `start_later`, `first_morning` and `quick` with them.

**The way of working.** Finished pieces go in at once, and the second readers earn their time: every one
of twelve found something that was claimed and not so. What goes badly, and what was changed:

* *The computer was far overloaded* (100% of 48 threads, up to 163 waiting), and the briefs asked for it. Now
  six builders at a time, 4 threads and 6 jobs each, one long run a builder.
* *Two briefs on the same files* (`first_morning` and `start_later` on every opening; `lives` and `households` on
  `people`). A brief names the files that are its own. Order of merging: `money`, `true_bills`, `first_morning`,
  `lives`, `households`, `harvests`, `field_work`, `start_later`, `quick`.
* *Numbers taken twice* (`world::FORM`, treaties). Whoever merges gives them.
* *Speed was begun beside nine others.* It hands in what it has; the measuring is done when the computer is quiet.
* *What reports leave open got lost.* Whoever merges puts each line under `left` and `missing` into a brief or
  into `OPEN.md`. That page is sorted by crate and cleared once the second wave is in.


### 2. 23 December 2026, five in the morning

**Tuning? No.** 199 pieces were looked at: 123 are full implementations (of 158 last time it was
90), 33 thin, 14 broken, 15 missing, 9 stand-ins, 5 belong after the first release. One part is
ready to be fitted, matter and the planet. The other five are not: numbers fitted to a country of
idle hands would be thrown away as soon as families have ground of their own.

Since the last one: few towns with posts and villages, rock and hills, digging by hand, the drawn
houses, sounds, towns at true size, joint products. What is still missing, and who is at it:

| | Gap | Where | State |
|---|---|---|---|
| 1 | One plan for the first day: trades, benches, learned people | works, people, world | in (24 Dec): the plan closes and everybody opens from it (treaties 86 and 112): hands are at work, families live in their houses, halls have a rate, a purse and people, merchants their custom, menders their orders. `iso-run morning --plan` holds the first quarter against it. Open: two fifths of what the plan uses is used at the end of March; what gives the idle work in the first weeks is clearing wild ground, of which the plan knows nothing; no debts stand; soldiers, surveyors and hunters are in no plan (OPEN.md, the first day) |
| 2 | Nobody lives from ground of their own; one purse a town owns every field. "The missing floor under a living" | people, fields | in (24 Dec). The first years no longer empty the country: of 192,700 people in the small region 173,000 to 181,000 live after four years, where 45,000 lived after two. With the plan of the first day it is 184,000 to 189,000 after three years. On the small region 18 to 20 in 100 hands have no work after a month, where 35 to 40 have none without the first evening, and 26 to 39 at the ends of 1750 to 1752, where 45 to 51 have none: see row 1 |
| 3 | Nothing beyond a dirt track is ever built; travellers are not on the roads; the player's own ways never appear | building, cost, ways | in (24 Dec); each kind can be watched with `iso-run ways --trial KIND` |
| 4 | Losses never reach the banks; houses never wear out or fall; plans count on what nobody sells | banks, building, towns | in (24 Dec); prices that follow the last sale however small are with `money` |
| 5 | What only works together never begins: telephone and line, lamp and station; laws and councils that change nothing | works, people, state, facts | in (24 Dec). No manager is for hire in 1750, so courts do not sit: with the first day |
| 6 | The picture after 1900; stations, ships, bridges, public buildings, people, icons | scene, towns, kit, drawn | in (24 Dec) |
| 7 | Water: floods, river walls, dams, ice that stops boats, gas and current by street, trams | building, towns, fields, ways | floods act by themselves (24 Dec). River walls, mains street by street, dams with their lakes and trams stand when a hand helps: councils have no coin, nobody founds a gasworks, and a farmers' dam is given up when the price of clay jumps. Ice and low water by the month, old ditches, mills and pumps, canals to far fields, bridges by their span, wells, a town's lake and buses are in (24 Dec). Not there: ground that is won from a river |
| 8 | University, medicine that needs its good, mills made into flats, services by wire | state, people, works | in (24 Dec): cures that work through their good, four sicknesses, students, three levels of school, works in old walls, work by wire. Not one student with the real learning times yet: row 18 |
| 9 | Cattle; land bought, sold and mortgaged; hunters, herders, cabins; woods whose owner can wait; boats that never go out to fish | fields, towns, banks | in (24 Dec): herds, winter, dairies, woods with a keeper, land bought and sold, hunters and herders. The grass is stocked now (`harvests`): 2 to 2.4 t of it are eaten on a hectare after four years, where it was 0.8 |
| 10 | Names of rivers and hills, planets ready made, night as a switch, pictures of saves, packing for three systems | screens, app, game | in (24 Dec). A first game still takes minutes to begin: row 15 |
| 11 | Work in the fields to be seen: plough teams, reapers, hands at harvest | scene | in (24 Dec): what is drawn is what the farms' books say, week by week |
| 12 | Sourced numbers from `comparison/numbers`, those of 1750 to 1800 first; thirty real things beside what the game says they cost | facts, app | in (24 Dec): 32 real things within three times. In a running region prices swing too far to say whether goods weigh too little against wages: OPEN.md |
| 13 | A year takes 5 to 7 seconds in a small region of 1750 and 14 to 19 in a whole one, undisturbed; the aim is three | SPEED.md | `quick_again`, `quick_year` and `quick_shops` are in (25 Dec): a year of the small region of planet 7 takes two thirds to three quarters of what it did the evening before, and no single place in it more than 3 in 100. Merchant houses settle at about 150 to 200 there and 400 on planet 5, since one that earns too little by its own books gives up. **Open:** three seconds are far off; on planet 5 who trusts whom still grows with the square of the sellers |
| 14 | A game that opens later than 1750 (1800, 1850, 1900 ...), the only way to look at late things before a run lives so long | world, all openings | in (24 Dec): any year from 1750 to 2020, on the page where a game is begun and with `iso-run run --from 1900`. Open: no debts stand and banks open as in 1750; after a quarter of a year three quarters of the works of 1900 and nine tenths of those of 1950 and 1990 hardly work; new land opens with every works that the plan of one town asks for (OPEN.md) |
| 15 | Whoever begins a game waits while twenty years are lived unseen, some minutes. With one plan for the first day they may not be needed | world, game | in (24 Dec): none are lived any more unless `--before` asks for them |
| 16 | Things jump between levels of detail while one zooms. Stella noticed it, but it "almost felt natural" and she has nothing much against it (23 Dec) | scene, draw | in (25 Dec): patches change over in a quarter of a second, a coarse one shows only where the fine one is missing, holes in a deep sea are shut, and a wood lies from afar where it is found from near. **Open:** a picture takes two fifths longer while the eye moves in 1750 |
| 17 | Rules that ask the wrong question, found by twelve readers in real sources: no good years, no marriage, knowing is using, the poor eat no better with a further shilling, banks without notes, promoters who know the true cost | `comparison/reading/README.md` has the list and the brief for each | `taking_up`, `money`, `true_bills`, `lives`, `harvests` and `households` in (24 Dec) |
| 18 | Late things followed from idea to works to buyer to effect (containers, motorways, robots, AI models, antibiotics, the school laws); a dead line that becomes a path; who goes to a university | all | `late_works`, after `leaves_its_plan`: a later year opens and lives, and most of its works stand still within a quarter |
| 19 | Taking up, where it stops short: carriers, machines on building sites, kinds of houses and schools still use all their town knows from the first day; hands at a bench are never asked whether a machine pays; no credit for a machine; nobody ever founds a maker of machines, so no loom and no threshing machine has been at work in any run | works, people, trade, building, banks | after `money` and `households` |

**Whoever builds or checks ground of their own, losses or the sourced numbers** reads the rows of
`comparison/reading/README.md` that name the piece, and the page behind them, before handing in.

**Decided on 23 December 2026, in the evening, and binding for whoever works on the picture:** small
towns keep their true size from afar. `Reach::grows` in `scene/src/things/afar.rs`, which spreads a
small town to more than twice its breadth, goes; nothing of a town is drawn outside its real outline;
a church or chimney may stand out by up to about three times, not ten; trees and farms do not hold
back for a town's sake. One warm ground and closed rows stay, for they are what makes a large city read
well. Stella had played it and does not mind that the towns of 1750 nearly vanish from far out.

Left out on purpose: work given out to homes by a merchant. The market between benches and
merchants does most of it already.

**The way of working.** Finished branches go in and copies go away; builders keep out of each
other's files better than last time. Changed: whoever runs longer than an hour merges `main` every
hour (the villages branch did not, for three and a half hours, and clashes in 17 files); the smoke
tests run side by side; pages that say what is no longer true were cut. Next time the common runs
are made once before the readers start, because seven of them filled all 48 threads for forty
minutes.

### 1. 22 December 2026, late evening

**Tuning? No.** 158 pieces of the first release were looked at: 90 are full implementations, 26
thin, 16 broken, 14 missing, 8 stand-ins, 4 belong after the first release. No part is ready to
be fitted. Works, firms, markets, merchants, banks, pops, laws, ideas, the planet's history, the
screens, the maps, editing and histories are real and stay as they are built.

**The way of working.** Builders in copies of their own do not get in each other's way (nine files
in common, five of which merge by themselves). To change: merge each builder as soon as they are
done, commit at least every twenty minutes, a scratch folder for each, a plain fault that blocks
others goes to main at once, no second round on hunger or on pictures of towns before the towns
are few.

