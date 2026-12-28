# When is it my day, and what do I do on it?

One reader, 28 December 2026, in the evening. Read: `D:/WS/isostate-work/merge`, 5981e88ea (merge-1). Paths are under `crates/`. Nothing was built, run or changed. Every line given here I have looked at. What is arithmetic and what is only read in the code is said each time; no effect on a country was measured.

## In short

* **The drawing itself is sound.** `Day::is_turn_of` (base/src/calendar.rs:90) gives each his turn as often as it says, and every round within a round that I found today comes out right. The count of today (asked/p5, asked/p7) says the same. The two slips of `keeping` were the last of that kind.
* **But there are ten machines for it and some 150 places**, and which one a builder takes decides whether the next slip can happen. Nothing in the types stops it.
* **The larger fault lies in who is asked.** The day belongs to a street, a road, a village, a river, a works, a loan, and each takes what it wants from a purse that somebody else has to keep. A council already has one evening a year on which it weighs everything for the town by one measure (`state/src/build.rs:47`, `think`). Roads, bridges, lanes, walls and wells never come to it and take a third of the chest each on days of their own.
* **Four plain faults** follow from it that I had not seen written down: the overseers of the poor have no weekday of their own though their page says so; what a council lays by for a school is spent on wells and walls; a firm that saves for a plan has let most of it go before the plan is asked again; and about every fifth works of 1750 has a twin with the same name, the same temper and the same days.
* **What I would do:** one evening a week for everybody who decides, for life the same weekday; months, quarters and years are asked of that evening and of nothing else; things are visited and decide nothing; and one evening a year on which a family, a firm and a council each lay everything large side by side.

## The ten machines

| | Where | Drawn anew each round? | Remembers? | Used in |
|---|---|---|---|---|
| 1 | `Day::is_turn_of`, `Look::turn`: base/src/calendar.rs:90, board/src/lib.rs:71 | yes | no | 58 + 8 places |
| 2 | `Turns` (the same, for thousands): base/src/chance.rs:44 | yes | no | 7 |
| 3 | `Look::turn_among` (a round of rounds): board/src/lib.rs:76 | yes | no | 4: works/src/month.rs:130, rooms.rs:18, trade/src/purses.rs:105, carrier.rs:1002 |
| 4 | `Ctx::due`: a chance each week, at the latest after twice as long: people/src/town.rs:85 | by luck | the day of the last | 4 |
| 5 | bare chance as a clock, `happens(7.0 / 365.0)`, `1.0 / 13.0`, `1.0 / 8.0`: people, 15 rolls; fields/src/yards.rs:145 | by luck | no | 16 |
| 6 | `next_turn` (the day is written down, and can be brought forward): fields/src/ground.rs:32 | yes | the next day | 3 |
| 7 | `visited` (every 365th row of a list): building/src/prices.rs:75 | the shift is | no | 4 |
| 8 | `Round` (one drawing for all, at the start of the round): state/src/sums.rs:21 | yes | the round | 2 |
| 9 | an own weekday: `key % 7`, `id % 7`, place in the list `% 7`, or a draw of its own | no | no | 37 |
| 10 | so many days since the last: trade/src/lib.rs (`sweep`), banks/src/fail.rs:207, papers.rs:291, works/src/road.rs:69 (`ROAD_DAYS`), people/src/town.rs (`uses`) | no | yes | 5 |

Beside these `kit::comes` (people/src/kit.rs, which week a buyer comes for a good), the fourth week of `cost/src/whole.rs:155` and the thirteen months of a lease (fields/src/owners.rs:257, held.rs:815) each do it once more.

How far two turns lie apart (arithmetic): with 1, the mean is right, but one round in eight is shorter than half and one in eight longer than one and a half; a year can be a day or 729 days. With 4 the mean is 27 days for 30 and 317 for 365. Whoever multiplies by the time since the last (people do) loses nothing. Whoever counts "one year more" at each look (mending of roads and halls, building/src/links.rs:176, parish.rs:284; floods, walls.rs:239) is right on the mean only. **Step 7 of the plan wants "two yearly counts" of a village: with machine 1 these can lie a day apart. It has to go by dates.**

## The table of places

Verdict: **A** shared already, **B** the same said again in other words, **C** differs for a reason, **D** differs by accident, **W** wrong.

### Families (people)

| Who asks | Where | When | | Why |
|---|---|---|---|---|
| A household, for its week | town.rs:622, `holds_week` memory.rs:469 | own weekday, `phase % 7`, a day later if others have just moved in | B | The model for all: everything of the week in one sitting, one purse, taken down as it is promised (`last_coin`) |
| The same: purse, count, look round, think ahead | town.rs:712-731 | `due`: 30, 56, 182, 365 days; a fifth of it when hungry | B | Always asked within the week, so none is lost. "Sooner when hungry" is the one thing `turn` cannot do |
| Whoever would have a mason's house | roofs.rs:283 | chance 7/365 each week | D | One of five days on which the same coin is laid out for good |
| Whoever would buy a house | roofs.rs:467 | chance 7/365 each week | D | As above |
| Whoever puts coin into a venture or land | stakes.rs `week` | whenever a list is cried out, within seven days | C (the hearing), D (how much) | A list comes when it comes. But how much goes into it is a share of what is spare that day |
| Whoever lends to a neighbour | lends.rs:40 | 6 times a year, on the day loans meet | D | As above |
| The founder of a shop or works | works/src/found.rs:82-108 | drawn by the town, by luck and by purse | D | The family is not asked at all on its own evening |
| A master: go on with the shop? | shop.rs:277 | chance 1/13 each week when it went badly for a year | B | |
| At a bench: another one? | making.rs:975, 982 | chance 1/4 and 1/13 each week | B | |
| Other work, leaving a job | working.rs:78, 96 | chance 1/4 and 1/13 each week | B | |
| More rooms | rooms.rs:126 | chance 1/8 on each of two market days a week, in the streets and in the lanes | D | The comment says once in two months. It is once in two months for each kind, so once a month |
| Ground to clear | own.rs:155 | chance 7/182 each week, at once when short of land | C | |
| What a town knows of itself | town.rs:612 | weekday `id % 7` | B | |
| Settlers and those who come home by sea | passing.rs:796 | the whole country on one weekday | D | |

### Works, shops and firms (works)

| Who asks | Where | When | | Why |
|---|---|---|---|---|
| A works: bills, mending, roads, what it puts together | lib.rs:453, 471 | `key % 7` | B | |
| Its masters take home; what it has seen of its purse | lib.rs:538, hear.rs:302 | `key % 7` | B | written a third and a fourth time |
| It sits down with its books | lib.rs:481 | `turn` 30, and every day for a new plant that has not been reckoned | A | |
| Wages talked over | month.rs:130 | `turn_among` 30, 3 | A | mended today. Nobody else who hires talks wages over: halls hire for 365 days (state/src/given.rs:41), banks for 180, carriers for 120, builders for 28 |
| Rooms for its hands | rooms.rs:18 | `turn_among` 30, 3, on another evening than the wages | A | could be one evening |
| Its large decisions | lib.rs:483, year.rs:59 | `turn` 365, each works | D | The coin is the firm's (`own`, year.rs:267). A firm with four works is asked four times, each time for all it has |
| The firm looks about for something new | found.rs:112 | `turn` 365 | D | the same coin on a fifth day |
| The firm pays its owners | lib.rs:573, firm.rs:51 | `turn` 91 | A | see fault 3 |
| Whoever wants to be out of it | firm.rs:134 | `turn` 365 | A | |
| The plan of what is rising, read again | lib.rs:387 | `turn` 365 | D | one of three judges on three days (below) |
| The way to town | road.rs:69 | 60 days since, or when a way was built | C | |
| Where the villages dig; heaps | commons.rs:178 | `turn` 91 and 30, by town | A | about things |

### Land (fields)

| Who asks | Where | When | | Why |
|---|---|---|---|---|
| The farmer of a tract: crops, beasts, trees, ditches, new ground, market | ground.rs:37-52 | `next_turn` 365, sooner when something was finished | C (crops), D (coin) | What a field bears is a matter of that field. Whether the farm has the coin and the hours is decided by who comes first (`breaks.rs` `plan`: "those before him have left") |
| The farms of a town: their week and month | week.rs:52-53 | `key % 7`, every fourth of these | B | |
| Bringing home the harvest | held.rs:448 | `(key % 7) + 3` | B | |
| Standing with corn for sale | lib.rs:372 | `(key >> 8) % 7` | B | |
| Rent talked over | held.rs:815, owners.rs:257 | one of thirteen months, by the lease | B | right, by hand |
| A new kind of machine | tools.rs:447 | one week of 52, each kind its own | B, D | each machine asked by itself |
| A new yard | yards.rs:145 | chance 1/13 in the monthly look, each kind its own | B, D | the same |
| Farmland for sale | estates.rs `month` | the month's look | A | |

### Merchants and carriers (trade)

| Who asks | Where | When | | Why |
|---|---|---|---|---|
| A house reckons | lib.rs (`House::day`), house.rs:360 | `key % 7` | B | |
| It pays its owners | purses.rs:105 | `turn_among` 7, 4 | A | mended today |
| It looks round; it takes stock | lib.rs:333 | `Turns` 28 and 365, on any day | D | on other evenings than the one on which it counts its coin |
| Somebody opens a second shop | rivals.rs:41 | `turn` 91 for each town and kind of goods | D | asked of the town and the good, not of whoever has the coin |
| Fares | carrier.rs:387 | `turn` 14 | A | |
| Routes; nearest markets | lib.rs:257; `sweep` | `turn` 60; 120 days since | A, C | about ways |
| Who is hungry enough to steal | thieves.rs:26 | the whole country, every seventh day | D | a list, decides nothing |

### Banks

| Who asks | Where | When | | Why |
|---|---|---|---|---|
| A bank counts | lib.rs:125 | a weekday drawn for it | B | |
| It closes its month | lib.rs:135 | `turn` 30, on any day | D | on the figures of its last count, up to six days old |
| A borrower who is behind | fail.rs:207 | 28 days since, at the weekly count | B | |
| A plan it lent on, read again | papers.rs:291 | 365 days since, at the weekly count | D | the second of three judges |
| An attorney thinks of a bank; a bank looks for partners | found.rs:152, 229 | `turn` 365 and 30 | A | |
| Purses bring what lies idle | savers.rs:31 | `(id + day) % 7` | B | |

### Builders

| Who asks | Where | When | | Why |
|---|---|---|---|---|
| A project: its week | project.rs:243, 438 | `key % 7`, and the day on which loans meet | B | |
| What it owes; its plan read again | project.rs:204 | `Turns` 28 and 365 | A, D | the third judge |
| The menders | menders.rs:388, 398 | `key % 7`; `turn` 365 | B, A | |
| A road, a bridge | links.rs:136, `better_it`, `bridge_it` | `visited`, the road's day | W | takes PARISH_PUTS of the chest (links.rs:584) |
| Lane, quay | lib.rs:438, parish.rs:18 | `turn` 365, the town's | D | takes QUAY_PUTS (parish.rs:112). Only what it cannot pay today goes on the council's list |
| Tram | trams.rs:104 | `turn` 365, another day of the town | D | the same (trams.rs:142) |
| River wall; lake for the fields | walls.rs:236, water.rs:118 | `turn` 365, the river's | W | WALL_PUTS (walls.rs:288, water.rs:134) |
| Well | wells.rs:41 | `turn` 365, the village's | W | PARISH_PUTS (wells.rs:67) |
| A line between towns | lib.rs:293 | `turn` 365 | A | whoever looks remembers what he found (`judging::Answered`) |
| Pipes and wires | nets.rs:225 | `turn` 30 | A | |
| A company: next piece, owners, more coin, travellers | company.rs:518-521 | `turn` 30, 30, 91, 182 | A | four days of one house |
| A tram's year | trams.rs:113-116 | key is its place in the list | W (small) | when a tram before it goes, its number changes and with it its days |
| New owners; frost and wheels | lib.rs:363, 392 | the whole country on Tuesday and on Wednesday | D | |

### Towns

| Who asks | Where | When | | Why |
|---|---|---|---|---|
| A house to be built | lib.rs:246, streets.rs:98 | `Turns` 365, the street's | W | known: it is asked of the street and not of the purse. purse-builds is at it |
| A lane among the fields | lib.rs:290, ground.rs:206 | `Turns` 365, the field's | W | the same |
| Homes in an old mill | lofts.rs:38 | `turn` 365, the works' | D | the same |
| A market in a village | lib.rs:269 | `turn` 365, the village's | D | step 9 wants it asked again only when something has changed; `Answered` is there for it |
| Is the market worth its keep; a look round | lib.rs:228-229 | `turn` 365 and 91 | A | ends by a date (life.rs:237), so uneven rounds do no harm |
| Landlords who would sell | sale.rs:103, 119 | list each week, but who would sell is drawn by the quarter of the calendar | D | in all towns everybody changes his mind on the same day, every 91 days |
| The mean of all fares | ground.rs:312 | every 30th day, the country | C | bookkeeping |

### State

| Who asks | Where | When | | Why |
|---|---|---|---|---|
| A council meets; thinks of building | council.rs:180-181 | `turn` 30 and 365 | A | the yearly one is the model: one list, one measure |
| The overseers go round | relief.rs:60 | `turn` 7 | W | fault 1 |
| The government | treasury.rs:32-47, 296, hall.rs:316 | eight days of its own: may it stand, is it trusted, taxes, loans to towns, its house, building, paying back, what came in elsewhere | D | one desk. No fault known |
| The tax on people and firms | visits.rs:177, 231 with sums.rs:21 | `Round` 30 and 91 | B | whoever comes to be within a round is not on its list and is asked in the next |
| Counts of means | visits.rs:97, 111 | first day of each round | C | bookkeeping |
| Each law; order | would.rs:26, order.rs:53, 72 | `turn` 30 | A | |

### Knowledge and the world

`knowing` asks only through `turn` (lib.rs:231, coming.rs:66, effects.rs:98, search.rs:43, telling.rs:28, below.rs:245-246) and through a thirtieth a day of its lists. All of it is about things or tellings, and none of it is wrong. The world counts what each town costs on a weekday drawn for the town (world/src/day.rs:309), gives what the dead leave on every seventh day for the whole country (over.rs:46), and holds a court once in 30 days (over.rs:73). `first_day` asks for no days; it was searched and not read through. The market day of a ware has one place (board/src/lib.rs:83), and everybody goes by it: **shared already, and right.**

## This evening or last night?

By the search I found no fault here. Everybody acts on last night's board. The parts post in a fixed order (world/src/parts.rs:142: state, knowing, towns, people, works, fields, trade, building, banks), and only `trade` reads there what others have written this evening (mouths.rs:87-136, ice.rs:83); the costs of a town are reckoned last of all because they read everything (world/src/day.rs, "Last, because it reads what all the others have written"). Two things are worth knowing. A family's line on the board is written only on the day on which it sat down (people/src/telling.rs:35), so its coin there is up to six days old while its purse in the books is of last night; whoever builds a house reads the one and is held to the other (towns/src/streets.rs:235, 271), and that is right. And within one town those who sit down on the same day are served in the order of the list, not by luck: the first takes what he likes of a list for coin (`town.askers`, people/src/stakes.rs), and the first tract takes the hours (`tf.could`, fields/src/breaks.rs). The books shuffle; these two do not.

## Faults

1. **The overseers of the poor.** state/src/relief.rs:4 says that they go round "each town's on a weekday of their own". Line 60 asks `look.turn(l.key, WEEK, ..)`, and that draws another day every week. They bring what is wanting to a week's bread. Arithmetic: in 43 of 100 weeks the next round comes later than seven days, up to thirteen, and of a hungry family's days 16 in 100 lie beyond the bread it was given. Mend: a fixed weekday. One line. Lane C, and all hunger has to be weighed anew after it.
2. **A council's savings.** A council lays coin by for a school or a hall over three years (state/src/council.rs:310). In its own house it never touches that (`Hall::at_hand`, state/src/hall.rs:210). Builders ask `prices::may_spend` (building/src/prices.rs:53), which knows of such coin only for the government, or the bare purse: roads links.rs:584, quays parish.rs:112, trams trams.rs:142, walls walls.rs:288, wells wells.rs:67; and so do those who build houses in its name (towns/src/streets.rs:244). The council's line on the board has no word for what is free (board/src/pages.rs, `CouncilLine`). And when a council pays its own part of any plan (`Why::Founded`, building/src/hearing.rs:72), state/src/lib.rs:312 takes that off what was laid by, as if it had gone into the school. So the children wait and the village has a well. Mend: `CouncilLine::free` beside `coin`, and `may_spend` asked by all of them.
3. **A firm that saves for a plan.** A works that has found something worth building and lacks the coin has its firm keep it back (works/src/year.rs:337, 541, 678, 686). Each quarter the owners are paid, and what is kept back for the plan shrinks by a quarter (`f.saving *= 0.75`, works/src/firm.rs:86). The works asks again after a year. Arithmetic: at the fourth payment 42 in 100 of it is still held back, and half of all beyond that has gone to the owners each time. So it saves for a year with the memory of a quarter. Read, not measured; whether it keeps works small would show in the plans that end with `Step::Save`.
4. **Twins.** On the first day of 1750 a works gets its name from the town, the good and the bed (works/src/open.rs:190), and not from the way of making. Two ways of making one good are laid out as two works (`one_way` puts them together only for later beginnings, open.rs:118), so both get the same key, and so do their firms. They have the same temper, the same weekday, the same day for everything large, and the same luck on it: "nobody goes on with it" closes both on one day. The count of today shows it: 1.18 works and 1.19 firms for each name on planet 5, 1.23 and 1.24 on planet 7. That the names of the first day are the whole reason is what I conclude from the code. Mend: `.and(recipe key)`.
5. **Three judges for one building site**, on three days of the year: building/src/review.rs:24, works/src/lib.rs:387, banks/src/papers.rs:287. `read-same.md` found it last night; it is still so.
6. **Houses by street, lanes by field**: known, purse-builds is at it.
7. Small: trams known by their place in the list (building/src/trams.rs:113-116); rooms looked for twice as often as the comment says (people/src/rooms.rs:126); landlords who all change their minds on one day (towns/src/sale.rs:103).

## One calendar

**Things are visited, people have evenings.** A bed of ore, a road, a river, a street, a field, a law do not decide. Somebody goes and looks, and what he finds he writes down as something that would pay. Whoever has the purse decides on his own evening.

**A family**
* *Every week, on its weekday:* eat, wear, warm, pay; the field, hours for hire, the bench, what is put by; no roof, no bread. It hears who asks for coin, and answers out of what it has set aside for such things.
* *Every fourth week:* what it may spend, what goes to the bank.
* *Every quarter:* another bench or other work, whether the shop is worth it, rooms too many, other towns.
* *One evening a year:* the children's school, the trade, rest, who comes after; and all that a pound could do for good, side by side: a house of one's own, a room more, ground, a shop, a share, a house to let, a loan to a neighbour, the bank. Best first, until what it wants to keep. That is what it sets aside. Today each of these takes its share of what is spare on a day of its own.
* *At once:* hunger, no roof, a death, a lease that ends.
* Births and deaths are no decision and stay as they are.

**A firm** (and in the same way a merchant)
* *Week:* runs, market, hands, bills, mending. *Fourth week:* the books, what goes up, lenders. *Quarter:* wages, rooms for hands, owners.
* *One evening a year, the firm's and not the works':* every plant looked at, mended, let go cold or lit; every plan of every works and what the firm sees elsewhere, in one list against one purse; the best is begun, the next one is what it saves for, and that stands until it is asked again. Then the owners are paid for that quarter.

**A farm** is harder, because the farms of a town share one purse and one evening a year would be one jolt for a whole district.
* *Each field, once a year on a day of its own:* what to sow, how to feed the soil. As today.
* *The farms' evening every fourth week:* what the fields of the last weeks would have built, broken, bought of beasts, teams and yards, in one list against one purse and one count of hours. Today the first comes first.

**A council** sits every fourth week and thinks once a year. That year's list has nearly everything already (`think`, state/src/build.rs:47-146: houses, pipes, lakes, quay and tram by "how many times its cost it brings"). Roads, bridges, lanes, walls and wells come onto it through `Board::town_works`, which now knows two kinds of work (`TownWorkWhat`, board/src/pages.rs:1866).

## The functions

In `base` (calendar.rs) and one door in `board`:

```rust
/// How often something comes round, in weeks of one's own.
#[derive(Clone, Copy)]
pub enum Often { Month, Quarter, Year }          // 4, 13, 52 weeks

/// An evening of somebody's own. Only `Look::evening` makes one.
pub struct Evening { who: Chance, week: i32 }
impl Evening {
    /// Is it also the evening for what he does so seldom? Then the years since the last of them, else None.
    pub fn also(&self, often: Often) -> Option<f64>;
    /// The same for whoever may be called sooner. He keeps the day himself.
    pub fn or_now(&self, often: Often, last: &mut Day, now: bool) -> Option<f64>;
}

impl Look<'_> {
    /// One weekday in seven, the same for life.
    pub fn evening(&self, who: Key) -> Option<Evening>;
    /// Somebody comes by a thing that decides nothing. The years since he last did.
    pub fn visits(&self, what: Key, every: i32, why: &str) -> Option<f64>;
}
```

* Months and quarters are fixed weeks of one's own, and the year is one of the four quarters' evenings, drawn anew each year. So a yearly evening is always one on which the books were just closed, it does not fall into the same season for life, and nobody is always first.
* The years since the last need no memory: what was drawn for the round before can be drawn again. So nobody has to write 1/12 or 30/365, and an uneven round is paid for as long as it was.
* `who` has one evening and no `why`. A second `why` for the same person is what has given one desk eight days.

And two for the evening of the year, in `cost` and on the board, where most of it is:

```rust
/// Everything large beside everything else: what it takes, what it brings, and whose it would be.
pub struct Would { pub what: T, pub coin: f64, pub times: f64 }
/// The best first, as far as the coin goes; and the next one, for which he saves.
pub fn lays_out<T>(would: Vec<Would<T>>, coin: f64) -> (Vec<Would<T>>, Option<Would<T>>);
```

## Who should go on answering for himself

* **The market** (`Look::meets`): a ware's weekday is the town's, not the buyer's.
* **The books**: wages, rents and interest fall due by the day on which they were agreed (books/src/deal.rs).
* **Buyers in the market** (`kit::comes`): asked for every household and every good, so it stays a few turns of a number. It could take its week from the evening.
* **Births, deaths, wear, rivers, growth**: happen, and nobody decides them. They want an even step and the time gone by.
* **Hunger, no roof, a flood, a new town, a way that opened, a list for coin**: calls. No calendar.
* **Fares and routes**: fourteen and sixty days, about ways.
* **Fields for their crops**: a hundred fields that all think on their farm's evening would all sow by one week's price.

## What would make the known faults impossible

1. *A round within a round* (payday once in seven months, wages once in seven years): `Often` can be asked only of an `Evening`, and an evening is a weekday, so all rounds are whole weeks of one's own. There is no way to ask for a day that falls between.
2. *A weekday that is none* (fault 1): there is no turn of seven any more. `visits` for things refuses less than a fortnight, and what a town lists every week it lists on the evening of the town.
3. *A thing that decides*: `visits` gives back time and no purse. With the lint in `clippy.toml` (`disallowed-methods`, which stands there already for `f64::exp`): `Day::of_week`, `Day::is_turn_of` and `Chance::happens` with a 7 in it only in `base` and `board`. The first two can be forbidden by name; for the third a test has to search the text.
4. *Coin that is meant for something else* (fault 2): no part gets a bare purse for a plan. `Plan::own` takes a `Free(Coin)` that only the owner's line gives out (`treasury.free` is that already for the government).
5. *Twins* (fault 4): a check at the end of each month in `World::month`: no two who live and are of one kind have one key.
6. *A standing count*: what `iso-asked` did today by hand, as a smoke test over a year: for everybody and every `Often`, the evenings that came against those that were due; and of all large decisions no weekday and no month may have more than luck allows. The second would have found the whole country on a Tuesday.

## Counts

Today: some 150 places in ten crates by ten machines (88 drawn by turn or its like, 37 own weekdays, 16 bare chances, 5 "so long since", and a handful written out by hand; on ten of them the whole country acts or counts on one day), about 110 lines of machines. Numbers that say only how often somebody looks: RECKONS_DAYS, COUNTS_DAYS, LOOKS_ROUND_DAYS, THINKS_DAYS, LENDS_OFTEN, LOOKS_DAYS, RIVALS_DAYS, FARES_DAYS, ROUTES_DAYS, REACH_DAYS, ROAD_DAYS, and some fifteen constants (WEEK six times, MONTH three times, EVERY three times).

Left: two functions in one crate with a door in a second, some 60 lines; about 95 places in one form (reckoned from the table: some 50 evenings and 45 visits). Of the eleven numbers five stay (count, fares, routes, reach, road). With the council's list go PARISH_PUTS, QUAY_PUTS, WALL_PUTS, COUNCIL_PUTS and, as far as a council is meant, PUBLIC_LEAST, QUAY_LEAST and WALL_LEAST. I would expect 150 to 250 lines fewer in all once the year's evenings are in, but that is a guess.

## In which order

1. **Faults 1, 2 and 4** by themselves, each a commit (lane C). They change histories, so they go in together and are weighed once.
2. **The two functions, with today's draws** (lane A): `evening` gives `key % 7` where that stands today. The own weekdays, `visited`, `Round` and `next_turn` move over and nothing else changes; `alike.sh` can prove it. Then the lint.
3. **The council's list** (lane B). The smallest of the three evenings; the measure and the list are there. Takes in fault 2 for good.
4. **The firm's evening** (lane B), with fault 3 and the three judges of a site: the owner judges, the bank may call its loan, the builder does as he is told.
5. **The family's evening** (lane B), after purse-builds, which gives whoever has coin his day for houses. It is the largest, and shares, land and shops all move with it.

**The case against it.** One evening a year is slower than five. A family that sets coin aside in March has nothing for the canal that is cried out in May if it guessed wrong, and Stella wants to see more investment and not less. So the year decides how much goes where, and the week who gets it; and works founded, lists filled and coin that lies still have to be weighed before and after. If they fall, the evening should come every quarter.

## The plan of twelve steps, as far as it touches this

* Step 1: (a) is done, `judging::Answered`, but only promoters use it (building/src/promote.rs:500, since.rs). (b) is done, `judging::parts_for` and `how_many_fail`. Ring roads are out.
* Step 2: the parish still looks for a lane each year (building/src/parish.rs:57). Still right.
* Step 7: still right, but its "two yearly counts" need dates (above).
* Step 8: a week for the land and rivers: still right, and `visits` is its tool.
* Step 9: costs once in four weeks is not done: the town's page is still reckoned weekly and only "in earnest" every fourth week (cost/src/whole.rs:139-150, world/src/day.rs:309). Villages still ask yearly. Both still right.
* Step 11: the yearly look of a works would become a line of the firm's evening. Do step 4 of the order above first.
* `same_decision.md` said on 24 December that how often somebody looks is "already one mechanism". It is one for 77 places in 150.
* `board-doors`: not touched by this; still right.

## What I did not read

Whole crates: land, ways, matter, planet, record, game, screens, views. Of `market`, `judging`, `cost` and `board` the doors, the pages named here and what the search showed. `first_day` by search alone. In people not: journeys, dying, sickness, cures, near, usual, opening, along, passing (but for the sea), using, news. In fields not: grow, seed, sell, winter, range, forest, places, digs, open, and `choose` only its head. In works not: demand, prospect, mine, stores, refit, folly. In trade not: sack, sending, legs, gaps. In banks: ledger, together, worth, say. In building not: ground, buying (but for one part), stages, traffic, joins, hand. In knowing: gain, spread, hearing, using, past. Of the reports I read read-same.md whole and searched the others for turns and days. Nothing was measured. The entries for saltpetre and explosives I did not open.
