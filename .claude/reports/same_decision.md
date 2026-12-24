# The same decision, written many ways

Read in the code at commit 20802d67 on 24 December 2026 by a reader who ran nothing, for Stella's question where a
hodgepodge of special rules for different agents could be one general system. The effects are read and not measured.
The session that sent the reader opened itself: how founders, homes and works read `turned_away` (3), that a hall's bid has
no upper end (4), who does not learn from losses (5), how patience differs (2), and most shares of a purse (1).

**How to use it.** Stella, the same day: "just saying the words preferences and agents should be shared" makes no good
design. So this is no plan for one system of agents. Each family is a decision by itself, to be made one rule by itself, or left.

All paths are under C:/Users/wilso/Documents/GitHub/isostate/.claude/worktrees/game-economy-stabilization-ebe6f9/crates/, read at commit 20802d67. I opened every line cited. Nothing was run, so all effects on behaviour are read from the code and not measured. Constants marked "Chosen" in given.rs are the project's own guesses.

Both families you asked about hold. They are 3 and 4.

# Seven families, most gained first

## 1. How much of his own coin somebody puts into something new
Two guesses are made each time: which part of the purse goes in, and the least part of the bill that must be his own.

| Who | Part of purse | Least own part | Rule |
|---|---|---|---|
| Founder of a works | – | 1 − LENT 0.5 | works/src/prospect.rs:174 |
| Line company, new | – | OWNERS_PUT 0.45, LENT_AT_MOST 0.5 | building/src/company.rs:141-146, 407 |
| Line company, bettering | LINE_PUTS 0.6 | OWNERS_PUT 0.45 | building/src/links.rs:476-477 |
| County, great road | COUNTY_ROAD 0.2 | COUNTY_LEAST 0.3 | building/src/lib.rs:258-259 |
| County / parish, common road | 0.1 / 0.33 | PUBLIC_LEAST 0.4, farms 1.0 | building/src/links.rs:51-54 |
| Quay | QUAY_PUTS 0.4 | QUAY_LEAST 0.3 | building/src/parish.rs:150-151 |
| Tram | the quay's two | the quay's two | building/src/trams.rs:160-161 |
| River wall | WALL_PUTS 0.4 | WALL_LEAST 0.3 | building/src/walls.rs:283-284 |
| Dam for fields | the wall's two | the wall's two | building/src/water.rs:134-135 |
| Well | PARISH_PUTS 0.33 | all of it | building/src/wells.rs:67-68 |
| Pipes and wires | NET_PUTS 0.3 | NET_LEAST 0.4 | building/src/nets.rs:338-339 |
| Council, public house | what the next weeks do not need | PUT_UP 0.3 | state/src/build.rs:177-180, 200 |
| Builder of homes | PUTS_IN 0.5 | OWN_LEAST 0.33 | towns/src/streets.rs:252, 308 |
| Farm, new sty | literal 0.1 | none | fields/src/yards.rs:275 |
| Merchant | – | OWN_PART 0.5, borrows LEND_ON 0.6 | trade/src/purses.rs:72, 97 |
| Works on its stock | – | borrows ON_STOCK 0.6 | works/src/market_day.rs:461 |

**Real reason or accident?** Mostly accident. The lender already has his own answer, partly from sources, and no borrower asks him:
- banks/src/worth.rs:98-105 (plans), :92-95 (plants), :48-61 (goods), :382 (court).
- With a working court he lends about 40% on a way (HASTE_WAY 0.6), 70% on homes, and 47 to 62% on a plant. The line company plans on 50%.
- On taxes he lends up to four years of them, with no own part at all (banks/src/worth.rs:362-378, 396). So the public 0.3 and 0.4 follow from nothing.
- Farms must have all of a road (links.rs:53) but only 30% of a wall or dam (walls.rs:273, 284; water.rs:121, 135).

**One rule.** Move the lender's side into `cost` as `cost::lends_on(look, town, what, who)`. Own part = 1 − that. Part of the purse = everything beyond the known reserve, less for each further plan. About 20 numbers go.

**Lost.** "A quay is seldom built twice, roads often" is a real difference. Keep it as one word (once, or often), not as eight shares.

## 2. What a household has to spare, how patient it is, and how much goes into one venture

| Who reckons | Kept back | Into one thing | Rule |
|---|---|---|---|
| **The household itself** | CUSHION_YEARS 0.5 | INTO_ONE 0.3 × (1 − asks/earns) | people/src/stakes.rs:70, 87 |
| Household lending to a neighbour | the same | INTO_ONE 0.3 | people/src/lends.rs:44-45 |
| Works founder's guess of it | KEEPS_MONTHS 6 | VENTURE 0.3 × (1 − asks/earns) | works/src/found.rs:103-108, 123, 130 |
| Line promoter's guess of it | KEEPS_BACK 6 | WOULD_JOIN 0.25, flat above 10% | building/src/company.rs:189, 200, 229 |
| Household building homes | KEEPS_MONTHS 3 | PUTS_IN 0.5 | towns/src/streets.rs:223, 308 |
| Household founding a market hall | nothing | PUTS_IN 0.5 | towns/src/founders.rs:133 |
| Household buying a hungry neighbour's field | nothing | INTO_GROUND 0.2 | fields/src/held.rs:745 |
| Merchant, for a road | nothing | FOR_ONE_ROAD 0.1 | trade/src/purses.rs:402-405 |
| Owner called on for a bank's debts | LEFT_TO_LIVE 3 | – | banks/src/fail.rs:121 |

**How far patience differs** is guessed eight times, five of them citing the same sentence of Stella's:
- works/src/given.rs:15 (0.3), trade/src/given.rs:13 (0.25), banks/src/given.rs:10 (0.25), building/src/given.rs:75 (0.2)
- people/src/given.rs:15 (0.3), fields/src/given.rs:360 (0.25), towns/src/given.rs:175 (0.3), literal 0.3 at knowing/src/search.rs:162
- One household gets two unrelated patiences: one as an investor (people/src/group.rs:376), another as a landlord (towns/src/today.rs:268).

**How long a list lies open** differs without effect:
- People forget a call after 7 days (stakes.rs:53, 60).
- Works: 10 days (works/src/begin.rs:209). Banks and merchants: 60 days but one call, so 53 days are dead (banks/src/found.rs:149-151; trade/src/purses.rs:366-368).
- Lines are cried again each fortnight (company.rs:532), up to four times. What was given earlier is deducted only for the road's own gain (stakes.rs:90-92), not for shares (:87).
- My sum for a return of 12%: a mill gets about 5% of the same household's spare coin, a line about 18%.

**One rule.** `cost::spares(group)` and `cost::puts_into(spare, asks, earns)`, used by households and by everybody who guesses about them. One `cost::patience(who)` with one spread. A household gives once per list.

**Lost.** Nothing I can see. Landlords putting more into houses than into mills could stay as a lower return asked, as GROUND_ASKS does for land.

## 3. What a thing is worth that is not to be had today (your first)
`WareLine::turned_away` is the price at which only a **tenth** of those who went without would still buy (market/src/meet.rs:197-219; treaty 56). It is read in at least eight ways:

| Who | Price | How many of them buy | Rule |
|---|---|---|---|
| Hands at home | middle by ratio of `turned_away` and the last or slow price | 55%; 10% if never sold | people/src/making.rs:322-333, used at 404-432 |
| Called into a trade | `turned_away` first, then price | – | people/src/working.rs:237 |
| Works founder, the sum | `turned_away` | **all of them** | works/src/demand.rs:217-222, 241, 249 |
| Works founder, first glance | going, price, then `turned_away` | sold + all lacking | works/src/found.rs:233-234 |
| Works, this week | price, then `turned_away` | – | works/src/sums.rs:35-38 |
| Pipe or wire promoter | higher of `turned_away` and 1.5 × the price elsewhere | all lacking, plus half the use elsewhere per head | building/src/traffic.rs:203, 228-229, 234 |
| Merchant | going, price, then `turned_away` | – | trade/src/looking.rs:74; trade/src/sack.rs:185-191 |
| Farm | higher of own expectation and `turned_away`; then what others pay for the same want; then own work | – | fields/src/prices.rs:105-111, `like` at 54-76 |
| Landlord | usual rent, `turned_away`, then cost × 1.1 | – | towns/src/streets.rs:181-186 |
| Would-be banker | going, price, slow, `turned_away` | all lacking | banks/src/found.rs:115-116 |
| Ore seeker | highest `turned_away` of any town, **before** any price | all lacking | knowing/src/search.rs:74-81 |

**What exactly differs.** Where nobody sold at the last market, the founder takes all who went without as buyers at the price only a tenth would pay. With BENDS 1 he even expects 1/0.9 of them at nine tenths of that price (demand.rs:72-75; found.rs:322). That is up to ten times too many. Hands at home, reading the same line, count 55% at a lower price. This contradicts treaties 56 and 142 and looks like an accident. Where there is a price, the founder does it right (demand.rs:241).

The other question, what I must reckon to **pay**, has a shared answer: `cost::to_have` (cost/src/lib.rs:233). These go round it:
- state/src/hall.rs:155-159: last market, slow, own cost; never another town
- building/src/prices.rs:21-24: the three-year price before `to_have`
- trade/src/carrier.rs:436: price, next, slow, `to_have`

**One rule.** A method beside `WareLine::lacking()` giving a falling curve: a tenth at `turned_away`, all at the old price. Where it was never sold: `Board::wishes`, then the farms' `like`, then what it would go into, then cost. Start with demand.rs:217-249.

**Lost.** Nothing if `like` and `by_its_use` (knowing) move in as steps. Expect fewer foundings at first.

## 4. How somebody's own price moves while he does not sell or cannot buy (your second)

**Selling**

| Who | Rule | Where |
|---|---|---|
| Maker | from his **own last price**, at most STEP 5% a week; beyond the neighbours' price only in the measure people go without | works/src/market_day.rs:156, 184, 204-205; market/src/habit.rs:86-109 |
| Home bench | every week afresh from what it is worth; from its own last price only while the shelf is short | people/src/making.rs:598-617 |
| Merchant | every week afresh, never from his own last price; jumps straight to `turned_away` | trade/src/sack.rs:187, 255-263; cost written down 5% a week at 160-162 |
| Landlord | own last price if under 60 days old | towns/src/rooms.rs:210-213 |
| Farm | expectation ÷ root of the overhang | fields/src/prices.rs:116-118 |
| Hands | down by half over HOLDS_WEEKS 20, further where hardly anybody is hired | people/src/working.rs:203-214 |
| Farmland | ±12% a month by the part sold | fields/src/estates.rs:119-125 |
| Closed works | × 0.6 a year | works/src/year.rs:157 |
| Toll | ±7% a year, turning when it brings less | building/src/links.rs:156-168 |

**Buying: no shared rule exists**

| Who | Rule | Upper end | Where |
|---|---|---|---|
| Hall | KEENER +4% of the usual wage per week in vain; halved, less a point, at **each single** hire | **none** but coin | state/src/hall.rs:308, 325, 369 |
| Builder, goods and hands | loss of a week's standstill × **weeks waited** | none but coin; resets on any progress | building/src/project.rs:686-689, 708; building/src/buying.rs:109-112, 132 |
| Works, goods and hands | what the run bears, at once; **no waiting** | what the run bears | works/src/market_day.rs:239-240, 345-356 |
| Carrier, hands | +20% × part missing, +10% per week loads wait | none | trade/src/carrier.rs:158, 386 |
| Carrier, feed | +50% × part missing | what it saves | trade/src/carrier.rs:441-442 |
| Farm, feed and teams | literal × 1.6; × 1.35 for what does not grow here | what the beast is worth or saves; none for the 1.35 | fields/src/week.rs:559, 642, 662, 669 |
| Bank, clerks | no climbing | what an hour brings | banks/src/till.rs:484-493 |
| Home, needed goods | up to 8 × the price when most go without, else 1.97 × | what it can spare | people/src/shelf.rs:51, 59, 729-730 |

Works do count weeks in vain (works/src/hear.rs:278, 285). They use the count only for the closing reason (year.rs:187-189) and for substitute hands (market_day.rs:336).

**Real reasons to keep.** A hall names one price and not a falling list, because it is often the only buyer (treaty 146). A toll owner cannot see unsold goods, so he has to feel his way.

**One rule.** Selling already has `market::Habit`: let merchants and benches start from their own last price as makers do. For buying add its mirror: usual price × (1 + step) per week in vain, **up to what the thing is worth to the buyer**. A week counts only if the market met and he had the coin. Forget by the part that was filled, not per hire. Halls then need an upper end; `is_worth` (state/src/build.rs:69) is there to give one. KEENER, SHORT_OF_HANDS, EMPTY_MANGER, 1.6, 1.35, the 8× ladder and two different HAGGLES (works 0.05, building 0.1) could go.

**Lost.** Works would bid up more slowly for the one missing thing. Decide on purpose whether `holds_up` (market_day.rs:305) keeps its jump.

## 5. How somebody learns from losses

| Who | Remembers | Begins with | Rule |
|---|---|---|---|
| Bank | LEARNS_YEARS 10 | 0.4% / 1% a year | banks/src/till.rs:223-236 |
| Seller on trust | weighed by sales, LEARNT_IN 1 year | BAD_DEBTS 2% | cost/src/trust.rs:122-126 |
| Builders and founders, on bills | TALKED_OF 8 years | the bill is believed | building/src/unforeseen.rs:98-107; works/src/prospect.rs:379 |
| Towns, on floods | FLOOD_YEARS 15 | nothing | building/src/walls.rs:152-156, 230-236 |
| Neighbours who lend | **never learn** | the same 0.4% / 1% | people/src/lends.rs:34-37 |
| Households buying shares | **never learn**; they believe the promised return | – | people/src/stakes.rs:79-87 |
| Founders, on works that closed | I found no such memory in found.rs or prospect.rs | – | – |

The first three are nearly one sum: (what one believed × its weight + what was lost) ÷ (weight + what was risked). The missing ones look like gaps, not choices. `Board::came_to` is one figure for the whole region, known to all at once.

**One rule.** One small record (risked, lost, day) with one sum in `cost`, fading over about ten years as isolated-state-design/22-who-hears-whom.md says for firms, and mixed with what neighbours lost once that system stands. This is where calm years would really lead to foolish ventures and bad ones to caution. It needs who-hears-whom for the hearing part only; own losses can come first.

**Lost.** Floods may rightly be remembered longer: keep the years as an argument.

## 6. How long something may lose money before it ends

| What | Rule | Where |
|---|---|---|
| Plant | 40 poor weeks (+1 a poor week, −4 a good one) | works/src/week.rs:288; works/src/year.rs:110 |
| Row of small shops | 20 poor weeks, then half go | works/src/year.rs:90-91 |
| Toll line | 5 years running, after 1.5; one good year wipes it out | building/src/links.rs:152, 160, 169 |
| Tram | 5 years, after a literal 2.0 | building/src/trams.rs:232-238 |
| Market town | 5 years | towns/src/life.rs:232-233 |
| Merchant's shelf | 182 days without movement, whatever it lost | trade/src/looking.rs:187-200 |
| Merchant house | worth nothing **and** no shelves **and** older than a literal 2 years | trade/src/founding.rs:489-492 |
| Building work | stopped when the rest costs more than it is worth; given up after 6 years | building/src/review.rs:29-52 |
| Bank | asks for new coin when half its own is lost | banks/src/found.rs:217 |
| Carrier | never, only with its town | trade/src/founding.rs:381 |
| Pipes and wires | I found no rule by income, only 25 years unmended | building/src/nets.rs:461-474 |

**Real reasons.** A carrier has to stay, or a town has no cart. The rest is mostly accident: nobody but the builder weighs going on against ending.

**One rule.** What building/src/review.rs:29-49 does: go on while what is still to come, at the owner's patience, is worth more than what ending brings. End also when losses since the last good time have eaten a set part of what the owners have in it (LOST_MUCH 0.5 exists). How long that takes then comes out.

**Lost.** The simple "forty poor weeks" on the card. Closings would come in less even waves.

## 7. How fast homes take up something
The shared rule is `cost::takes_to_it` (cost/src/taking.rs:95). Works, farms, `knowing` and homes buying **new things** use it (people/src/taking.rs:36-42). Beside it:

| What | Rule | Where |
|---|---|---|
| Ordinary things | COMES_ROUND_YEARS 2 | people/src/buying.rs:39; people/src/journeys.rs:186 |
| Cures, even new ones | the same 2 | people/src/cures.rs:140 |
| Pipes and wires | JOINS_YEARS 8; leaving 3 | people/src/using.rs:297-300; people/src/usual.rs:261 |
| What a founder expects of them | FILLS 5 | works/src/demand.rs:251; works/src/begin.rs:355 |
| What a pipe owner expects | NET_JOIN 0.3, real figure after 3 years | building/src/nets.rs:202, 345-352 |
| Family planning | an S of its own, 0.12 a year | people/src/couples.rs:243 |

**A plain mismatch.** The founder sets coin aside for 5 years. By then only about 46% have joined at the homes' own pace. The comment at people/src/taking.rs:33-35 says that whoever laid it reckoned with that.

**One rule.** Homes join by `takes_to_it`, and founder and pipe owner ask `cost::share_after`. Quick repair: one number for FILLS and JOINS_YEARS. Family planning has a real reason to differ (it spreads by who wants no more children).

# Dropped as weaker
- **Hiring and letting go.** Different bands: works 4% / 6% after 4 weeks (market_day.rs:342, 364-368), carriers 5% / 25% (carrier.rs:383, 395), halls 10% (hall.rs:352), builders by the month. Mostly explained by the kind of work.
- **Softened choices.** Cube, e^6, power 7 twice under two names (works/src/usual.rs:876; fields/src/open.rs:402), power 4 (open.rs:554). One helper would do; little behaviour in it.
- **How often somebody looks.** Already one mechanism (`look.turn`), mostly yearly.

# Already general: leave alone
- `market::meet`, `posted`, `chosen`, `steps`; `market::Habit` (works, trade, building, towns, fields, people)
- `cost::Hope` (works, building, banks, towns, fields). Only the years put in differ: 30 (works/src/given.rs:168), 40 (building/src/given.rs:145), literal 40 (fields/src/choose.rs:1157), literal 20 (fields/src/yards.rs:272), 60 (towns/src/lofts.rs:68)
- `cost::wage`, `to_have`, `is_to_be_had`, `year`, `travel_hour`, `lends_at`
- `cost::pace`, `takes_to_it`, `share_after`, `has_thought_of`
- `cost::along`, `would_put_in`; `Call::Stake` as the one door for other people's coin
- `cost::stand` and `buyer` (goods on trust), `cost::lays_in`, `cost::comes_to`
- `Chance` by name and `look.turn`

# Not read
- **Read whole:** given.rs of works, trade, banks, building, fields, state, towns, knowing, cost and base; market's constants; ARCHITECTURE.md. TREATIES.md in long parts. The end of people/src/given.rs (after line 569) was cut off.
- **Only the passages cited:** all other files. Least seen: fields/src/choose.rs, works/src/sums.rs, banks/src/lend.rs, towns/src/ages.rs, building/src/promote.rs.
- **Not judged:** inheritance and ownership passing on (only the treaties), and how news weighs (only design page 22).
- **Not opened:** `land`, `matter`, most of `world`, the tests, and the numbers in facts/*.toml.
