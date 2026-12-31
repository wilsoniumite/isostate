*A reader's report of 31 December 2026: read from the code, nothing was run. What came of it stands in the commits that follow.*

# How people reckon before they begin something (read 31 December 2026, main at de1558a2b)

Nothing was run or changed. "Read" means I saw it in the code. "Suspect" is marked. The numbers in the examples are made up; the rules applied to them are the code's.

Paths: `works/found:210` means `C:/Users/wilso/Documents/GitHub/isostate/crates/works/src/found.rs`, line 210. The other parts follow the same pattern.

## In short

1. There is one full founder's sum (`works/prospect`), and about a dozen others that each leave out something different.
2. **Failure is learnt in three places only.**
   - Works learn what sums came to (`works/came:158` is the only place that writes it down).
   - Whoever owns shares or lends learns from losses.
   - Whoever builds lines, mines and large works learns from overrun bills.
   - Merchants, house builders, farmers and councils learn nothing from what became of others. Promoters learn about bills, not about takings.
3. Error enters in about ten places with six different spreads. In three places it leans one way by its form: line growth, repeated yearly draws, and best-of-several.
4. A founder's error is handed on as fact to his partners and his bank.

## The table

| Who | What he will sell or gain | Counts others who begin now | His own coming moves the price | His inputs | How long it lasts | Discounts waiting | Risk, and what became of others | Chance or temper | When it goes wrong |
|---|---|---|---|---|---|---|---|---|---|
| **Founder of a works** | Room in 7 towns at a lower price, less rivals; sizes 1, 0.6 and 0.35 of it. works/demand:158, prospect:377-393 | Yes, all that rises: demand:540-557. Same good, town and day: only the first, begin:104. Elsewhere only what he has heard: demand:517. Not others who want the same stuff: prospect:634-647 | Yes, demand:181 | Today's price, dearer by his own buying, never above cost: prospect:634-647. New hands slower: prospect:75 | 30 years or the ore, prospect:555. Building time: prospect:435-438 | Own patience plus fear, on the whole outlay: found:210, prospect:272 | Fear of losing shares: found:70. Bills overrun: prospect:596. What came of sums: came:164, judging/told:200 | Hope on price, 0.15 by ratio, middle 1, half for all things and half by kind: judging/temper:49-60. Then draws of what he looks at, see (b) | Cold after 40 poor weeks: year:133. Hardly turning after 2 years: year:99. Asks less, then folds: year:180-184 |
| **Master who opens a shop** | Same sum, in rooms he hires: found:275-280, prospect:556 | As above. In a closed trade he waits until the shops there are busy: found:158-168 | Yes, demand:181 | As above, own hours at a wage: prospect:517 | 30 years, prospect:555 | As above, found:210 | As above, found:70. Only his own coin: found:148 | As above, found:221 | After a year, if the hours bring more elsewhere; by luck once in 13 weeks: people/shop:271-283 |
| **Works that grows or makes its own stuff** | More of the same: the founder's sum, year:319-324. Better way or own stuff: what it saves on its own use, year:336-357 | For more of the same yes, year:320. For own stuff **does not ask**: demand:719 | Same places | prospect:534 | 30 years, prospect:555 | Patience plus fear, firm:126 | firm:126. Coin counted double as if lent: year:297 | Hope only for what is sold (year:320). None for own stuff (year:340, 349) | As the founder, year:99-184 |
| **Family that sets up a bench** | Pounds an hour, times the part of the hours wanted: people/making:113-118 | Those seated up to last week, making:565-568. Not those of this week | Hours stand idle, the price stays: making:117 | Bought or made, whichever is cheaper; weeks without stuff counted: making:525-560 | **Does not ask**; looks again about every 13 weeks, making:1026 | **Does not ask** (little is laid out). It must pay 15 in 100 more: making:1104, 1150 | Trusts what the bench really brought: making:1074. Others' failures: **does not ask** | Tries something new 6 in 100: making:1092. Picks by hours lacking, 1120, or by the cube of pay, 1152 | Hopes fade over 8 weeks, 371-382. Seats leave, 1161-1165 |
| **Merchant, a good on a shelf** | The gap in prices times the amount that closes it, halved, shared: trade/looking:135-163 | Carts he has heard of and their senders: common:282-311 | In the amount yes, looking:51-57. In the gain no, the whole gap: looking:162 | Price told, way, keeping, counter: looking:138-146 | **Does not ask** (weeks) | Patience for the time it lies, looking:144-146 | Margin of 8 in 100, looking:147. Others' failures: **does not ask** | One look in four he tries something at random: looking:244-265. Habit 0.25: founding:97 | Aims lower as sales fall: sack:179-189. Shelf goes after half a year: looking:279 |
| **Second trading house** | The best nine gaps of today, half of each, for 52 weeks: rivals:52-58 | One new house at a time: rivals:49 | Halved, rivals:58 | As a shelf, looking:138 | **Does not ask**; today's gap is a yearly income, rivals:58 | Must beat patience on the coin, rivals:64 | Only through what partners ask: rivals:68 | A new habit drawn for each thought: rivals:42, 50 | After 2 years, if it does not feed half a labourer: founding:510-547 |
| **Farmer who breaks land** | What a hectare leaves at long-run prices, times what the town takes: fields/choose:434-436, 955-960 | What stands in neighbours' fields: week:453-480. Not what they are breaking. Idle hours are shared: breaks:104-121 | **Does not ask** (only worse ground: choose:960) | Hours at wage or own worth, stumps later: choose:933-949, 1066 | For ever, as interest: choose:1066-1068 | Own patience, prices:34 | **Does not ask**. Dear years are taken to pass: choose:434 | Patience 0.25, habit 0.3: prices:34-35. Which wild ground: held:1122 | Lets it lie, choose:986, 1054. Unbroken plans forgotten: breaks:106 |
| **Farmer who buys beasts** | What their work would cost otherwise: teams:149-169. In the herd: breed:67-74 | Price falls as herds grow: breed:63-67 | Asked of a small part of the teams: teams:145-159 | Price, hay, corn, hours: breed:47-62 | Their working life: teams:229, breed:69 | Own patience: teams:169, breed:70. Families: takes:139-144 | Young that die: breed:59. Others' failures: **does not ask** | Smooth spread of 0.4 round "worth it", even both ways: breed:75-76 | Sells or kills: breed:76 |
| **Who builds a house to let** | Rent once all that rises is let: towns/streets:273-279 | Rising and ordered today: streets:276, purses:173 | Yes, streets:278 | Today's bill, purses:177-183. Own orders move the wait, not the price: streets:307 | Life of the house, streets:288. Real building time: purses:143 | A third own patience, two thirds loan rate: purses:55 | 5 in 100 empty, streets:286. Others' losses: **does not ask** | Bill 0.15 by ratio, for life, by kind of house: purses:142. The best kind wins: purses:210 | Half built: goes on, sells or stops, building/review:39-48. Finished: I found nothing |
| **Who founds a market** | **Does not ask**: income is written as none, towns/founders:173. Others' savings are reckoned: villages:62-73 | One site in reach at a time: founders:122-124 | **Does not ask** (founders:173) | Today's bill, founders:151 | **Does not ask** (founders:173) | **Does not ask** (founders:173) | No more than half his coin: founders:154 | Landlords first, then drawn by coin: founders:157-161 | Plan dropped after 5 years: founders:206 |
| **Promoter: road, canal, rail, pipe** | Best toll on today's loads and those that would come: building/traffic:197-226. Plus what neighbours gain: promote:294 | Same line under way: promote:535-545 | Pipes and wires yes, traffic:261-270. Others: more goes at a lower price, traffic:201-203 | Today's prices; earth as learnt on the last lines: promote:445-455 | 40 years, promote:480 | 45 in 100 own, the rest at the loan rate, never above his own: promote:473-485 | Overrun of the last lines: promote:412. Takings of others: **does not ask** | Growth 0 to 2 in 100, patience 0.2, new each time: promote:473-479 | Asks owners again, company:643. Reckons anew yearly, 683. Stops, review:49 |
| **Pipes in the streets** | 30 in 100 of the homes join, later as many as did: nets:346-353 | **Does not ask** (nets:324) | Dearer, fewer join: nets:210 | Today's metre, nets:518 | Life of the pipe, nets:508 | Usual 10 in 100, nets:511 | 30 in 100 of the purse: nets:339 | None | Lost after 25 years unmended: nets:471 |
| **Banker who lends** | Takes the borrower's own figure, less only if custom falls: banks/worth:187-204 | Other loans on the same pledge, lend:143. Other plans for the same good: **does not ask** | Each further pound dearer: lend:208-238 | Savers' ask, lend:214 | Life of the plant, papers:39 | Usual 10 in 100, lend:121 | Share at risk, haste, own losses: lend:128, 227; till:276-279 | None in the loan. Patience once: found:50 | Stops offering, lend:304-307 |
| **Attorney who opens a bank** | All loans neighbours have made, and all asked for in vain: banks/found:112-127 | **Does not ask** (found:112) | **Does not ask** | Savers and one clerk, found:133-134 | **Does not ask** | Own patience, found:155 | Losses on such loans, found:126 | Day of the year, found:153 | Too few join: gives back, found:149 |
| **Council** | A fixed share of all incomes, in even parts: state/services:128, build:127 | One thing at a time: build:55 | **Does not ask** (build:127) | Today's bill, crew, pipes: build:122-126 | 30 years, build:31 | 5 in 100, build:31 | Overruns and others' failures: **does not ask**. Saves on if dearer: build:266 | None (only which plot: build:336) | Halves it, build:198. Drops the wish after 6 years: build:50 |
| **Family that pays for school** | Pay for a working life: people/learning:160-187, 398-430 | Learners and those who will leave: working:345-384 | **Does not ask** | Fees and lost wage of today: learning:404-410 | To retirement: learning:161 | Own patience, learning:399 | Part of the trade without a place, working:374. Failing: **does not ask** | Soft choice between trades: learning:256, 321 | Changes trade: learning:450 |
| **Family that moves** | Couple's pay there: moving:147 | Arrivals up to the last news; not those setting out now: moving:10-15 | **Does not ask** | Its own basket there, journey, 10 weeks: moving:88-97, 153 | 8 years, moving:154 | Own patience, moving:154 | Fever, hunger, kin, empty rooms: moving:107, 157-166 | Even error of 10 in 100, best of up to 5 towns: moving:143-168 | Some go home: moving:210 |

Two more that begin things:
- **Partners** (`people/stakes:137-183`) decide whether a founder's plan happens at all.
- **Who bores for ore** (`knowing/search:184-288`) has the best treatment of not knowing in the program. He sees a sign that is right more often than wrong, knows how often it is wrong, multiplies by his own likelihood, and divides by the others already boring.

## (a) Which differences have a reason

**A reason in the world**
- Benches and shelves need no life span: little is sunk.
- Councils wait at 5 in 100 because they pledge taxes.
- Ground asks no end of its years, a pit does.
- Merchants and founders know other towns only by news.
- Schooling counts those who are learning, because the wait is years.
- The law builds without asking whether it pays.

**Accidents, as far as I can see**
- **Discounting.** The works founder puts his full patience on the whole outlay and never asks the loan rate. The house builder and the promoter blend in the loan rate. The founder's fear is in his patience, but once the builders have the plan a new patience is drawn without it (`building/begin:351`).
- **One person, several tempers.** Design page 23 wants one for life. Farmers draw patience from the tract or town (`prices:34`), a second trading house draws a new habit for each thought, a promoter on each day. Spreads for the same thing: 0.3, 0.25 and 0.2.
- **Bills that overrun** are learnt for works, mines and lines, and not used by councils, house builders or the ditches of farms.
- **Own demand for stuff.** Only the works founder lets his own buying make it dearer.
- **An old works or old walls** taken up skips some of the founder's checks. An old works gets no dearer stuff and no overrun (`prospect:840-917`, `wary: 1.0`). Old walls skip who must build machines first and how slowly new buyers come (`refit:59-93`).
- **A works that makes its own stuff** plans for about 18 in 100 more than it uses. Its need is divided by 0.85 (`year:340`, `349`), and that already stands in the size (`prospect:379`, `516`).
- **The market founder** pays the whole hall for no reckoned gain. The comment names one, dearer fields nearby. No sum uses it.

## (b) Every place where chance or temper changes a decision to begin

**In the size of a sum**

| Where | On what | Form | Lean |
|---|---|---|---|
| `judging/temper:49-60` | founder's price | 0.15 by ratio, middle 1 | Mean about 1 in 100 high. The best of four kinds is about 12 in 100 high (my simulation, below) |
| `judging/told:200` | the same, by what came of others | ten years of belief that sums are right | Weak: the 30 December report says 2 to 6 in 100 were believed where 35 to 40 would have been true |
| `people/stakes:149, 159` | partner's view of the plan | his own hope again | Added on top of the founder's |
| `people/stakes:167` | how much a partner likes it | 0 to 2, even | Fair in the mean |
| `building/company:201` | promoter's guess of partners | their hopes | Used as fact |
| `building/promote:473` | promoter's patience | 0.2 by ratio | Fair, but drawn anew |
| `building/promote:479` | growth of traffic | 0 to 2 in 100 | **One-sided, always upward** |
| `building/begin:351` | patience of whoever has the works or house built | 0.2 | Drawn anew, not his own |
| `towns/purses:142` | bill of a house, by kind | 0.15, for life | He takes the best kind, so bills come out too low |
| `people/moving:147` | pay elsewhere | 10 in 100 each way, even | Best of up to 5: about 7 in 100 high when all are alike |
| `fields/prices:34-35`, `trade/founding:97`, `rivals:50` | patience, and which prices count | 0.25 to 0.3 | Fair by ratio. This is already larger where prices disagree |
| `fields/breed:75`, `held:822` | breeding, holding land | smooth spread | Even both ways. A good form |

**In what is looked at at all**
- Who looks: `works/found:87-101`, by the root of coin times a factor of up to 3.
- Which goods, weighted by hoped gain: `found:340-360`. Which town: `330`. Places, villages and ways: `374-407`, `426`.
- Something never made: `found:254`, `552-555`. Sees far, 2 in 100: `219`, `504`.
- What a works looks at: `works/year:441-460`. New machines: `works/taking:147-158`.
- Benches: `making:1022-1153`. Merchants: `looking:244-265`.
- Houses: which streets he knows, `towns/purses:335`. Who thinks that week: `311`.
- Which wild ground: `held:1122`. Trades: `learning:321`, `341`, `485`. Where the poor walk: `moving:297`.

These are part of life, not error. But a draw weighted by hoped gain (`found:345`) lets hope in twice.

**What the plan should know**
- **The error should not be handed on.** Partners are told the hoped return (`works/begin:244`), and the bank the hoped income (`begin:448`, taken as said in `banks/worth:187-196`). One guess is believed three times.
- **It should be drawn once for a person and a thing, not once a day.** Whoever asks again each year with a fresh draw will some day draw a lucky one. For lines this is built in: `promote:549-556` sends somebody out again as soon as this year's promoter would pay.
- **A fair error is not a fair crowd.** Those who begin are the ones who erred upward, and the best of several errs upward even if each draw is fair. That may be wanted, since waste keeps growth going. Then its size should be set on purpose.
- **Today it does not depend on how much is known.** Coal sold daily and a thing never sold have the same 0.15.
- **Hope on a price also moves the amount.** The founder's comment says that he sees what others make "as it is" (`demand:118`). But the price against which kitchens and fields give way is scaled too (`121`, `166`). With 100 measures a month, all from kitchens, somebody who hopes a tenth more sees room for 35 at today's price. The plain sum sees none.

## (c) One shared function

Most of it exists: `cost::more::Market` for prices, `cost::Hope` for years, `cost::comes_to` for bills. What is missing is one place that joins them.

**It would take**
- a market for what he sells (`Market`, or the founder's richer `Buyers`) and one for each thing he buys much of
- what others have begun and not finished, including today's claims
- the bill, and how many times over such bills came out
- the time to build, and **how many years until he sells what he plans** (today only for things nobody has had, `demand:278`)
- upkeep, life, value at the end
- what he asks a year (patience and fear), and his own share with the loan rate, by one rule for all
- how likely it is to end early

**It would give**
- the best size, the price at that size, income by year
- worth and yearly return, by the plain sum
- **the price at which it just pays**
- **how unsure it is**, from: how much of it is sold here now, how old the news is, how large he is beside the market, how long until it opens, and how far sums for such things have missed

**Then the one place for error.** Somebody's own error, drawn once for person and thing, as wide as that unsureness, with mean 1. I would put it on the price at which it sells, since that is where most is unknown. Only his own go or no-go uses it. Partners and the bank get the plain sum, and each has his own error or none.

**Rows that could use it:** founder, master, growing works, old works and walls, second trading house, house builder, promoter, street pipes, bank founder. Also the ditches, drains, landings and ponds of farms (`fields/choose:1204-1281`, `yards:275`), and dams, trams and river walls. The market founder could use it too, once his gain is a number. The banker should read with the same function: his own patience, his own share of loss, and the borrower's plain figure.

**Rows that should stay outside**
- Bench and shelf: decided in weeks, little sunk. They can share `Market`.
- What a tract is used for: many uses share one piece of ground, a different kind of sum. Breaking wild ground can share the way of discounting.
- School and moving: a life, not a business. They can share discounting and the way error is drawn.
- What the law orders of a council.

## (d) The three worst sums

**1. One guess counted three times (founder, partners, bank).** *Read.*

A works: outlay £1,000, 1,000 measures a year at £1.00, a run costs £0.90, upkeep £20, one year to build, 30 years.

| | Plain | Hoping 1.10 |
|---|---|---|
| Left in a year | £80 | £180 |
| Return | 6 in 100 | 15 in 100 |
| A partner who asks 12 in 100 (patience and fear) | puts in nothing | 22 in 100 of what he would at most; 29 if he hopes 1.10 too |
| Bank's worth of the plan, at 10 in 100 | £690 | £1,540, so it stops at the bill |

A tenth on the price more than doubles what is left, because little is left. The thinner the margin, the more one error decides. Among those who weigh four kinds of thing and take the best, the middle hope is about 1.12 and not 1.0.

*What it does not explain:* the 30 December report found that how much custom founders counted on hardly mattered for whether a works ran afterwards. So this explains too many plans, not why a standing works does not run.

**2. The promoter's line.** *Read; the odds are my simulation.*

A line costs £10,000, leaves £800 a year after upkeep, and takes two and a half years. Bank at 5 in 100.
- At 10 in 100 without growth it is worth £6,200. Nobody should build it.
- With 55 in 100 at the bank's rate: £8,700.
- With growth of 1 in 100, the mean of the draw: £9,800. With 2 in 100: £11,100.

So a promoter begins in 43 of 100 years. Over ten yearly draws somebody begins almost surely. If the last lines came to 1.25 times their bills it is 4 in 100 a year and about a third in ten years. So the learnt overrun is a real brake. It learns only bills, never empty lines, and the report on lines says that is where they fail. Fear of loss is not in his sum either; only his partners have it.

**3. The second trading house.** *The sum is read. How fast the gap closes is my reckoning.*

Cloth fetches £1.50 there and lands for £1.00; with the 8 in 100 margin he asks £1.08. The gap is £0.42. By `looking:51-57` 8.4 a week would close it. Halved, and shared with one other dealer, that is 2.1 a week, or £0.88 a week.
- He takes nine such gaps, halves the gain, and counts 52 weeks: **£207 a year** on about £95 of stock.
- But the dealer already there meets the same gap every market day (`sack:195`, `looking:89`) and sends his part again. If that closes a quarter of what is left each week, the gap is worth about four weeks: **some £16**, about a labourer's year.

*Against it:* new gaps open all the time, so the truth lies between. And his usual margin on trade that goes on is not in the sum. The nine are also the best nine he could find, so the largest errors are among them.

**Close behind**
- **The founder who assumes others give way at once.** With 100 measures a month from kitchens at £1.00 and his cost at £0.60, his first size takes 101 a month. He expects the price to fall to £0.72, use to rise to 139 and kitchens to drop to 37, all on the day he opens. A bench thinks again only every 13 weeks, and then at most a quarter leaves (`making:1026-1033`). The three smaller sizes he also tries soften this.
- **The attorney,** who counts on every loan his neighbours have ever made to one another.

## What I did not check

- How often any of this happens: that needs runs.
- `banks/fail`, `towns/ages` and the plans of the first day.
- Carriers buying horses and carts, and factory machines in detail.
- Families who build for themselves. I read enough to say they have a sum of their own (`people/roofs:253-275`, `472-495`), but did not make a row.
