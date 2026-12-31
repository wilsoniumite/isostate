*A reader's report of 31 December 2026: read from the code, nothing was run. What came of it stands in the commits that follow.*

# What could be cut or merged in the economy: code as of de1558a2b, 31 December

I changed, built and ran nothing. **Read** means I saw it in today's code. **Suspect** means I conclude it and nobody has measured it. Line savings are my estimates. Paths are under `crates/`, with `src/` left out.

**How much I read.** Large parts of works, trade, cost, judging and the bidding code. Selected functions of building, banks, people, fields and towns. The day-to-day of fields (`choose`, `grow`, `lay`), `people/telling` and `passing`, and `towns/ages` and `layout` I know only by their heads or not at all, so there may be more to cut there.

## In short

- **Start with 1.** It is a merge that also mends a real fault from 30 December: a cold works that is lit again stays "cold" and for sale, and can be turned into flats while it runs.
- **2 and 3 remove the most rules** (what ends a works, who judges a building site).
- **4 and 12 can be tried tonight** with `iso-run without`. No code is needed.
- 5, 6 and 8 belong inside the roadmap's third thing (how people reckon).

## The candidates, best first

### 1. Two rules light a cold works again, and they contradict each other
- **Where:** `works/year.rs:582` (`light`, decided once a year in `look`) and `works/ending.rs:241-290` (`could_begin_again`, `ask_for_more`, `begins_again`, asked every 91 days).
- **Why it came:** the first is from the first draft. The second is 165701c12 (30 Dec 17:15), for sound works without a penny.
- **Read, the contradiction:**
  - The yearly rule refuses if the market is already full (`for_nobody`, `year.rs:257`). The quarterly rule never asks that.
  - `HARDLY_TURNS` and `STANDS_STILL` (29 Dec) shut works that hardly sell. The quarterly rule may light the same works within three months, if the price looks good and its purse is empty.
- **Read, a plain fault:** `begins_again` calls only `year::warm`. It never sets the state to Running or clears `for_sale`, as `light` does. I found no later step that puts this right, except a new plant being built or the works being sold. Until then:
  - founders can buy the running works (`found.rs:247`);
  - landlords can turn it into flats (`towns/lofts.rs`, then `refit.rs:108`, which clears out the plant);
  - its firm books it as lost (`firm.rs:103`);
  - it teaches its town no skill (`knowing/skill.rs:98`).
- **Merge into:** one `light()`, with one test (pays, somebody would buy, coin is there or is asked for), used by both.
- **Might get worse:** some of the gain measured for 0.18.23 may have come from lighting works nobody needed.
- **Lines:** 30 to 40 fewer. **Sure:** very, of the fault. How often the loop shut–lit–shut happens is a suspicion.
- **Experiment:** in one country from 1839, count works with a warm line whose state is Cold or Derelict, and works lit twice within three years.

### 2. Some ten separate rules say when a works ends
- **Where:** `works/year.rs:70-160`, with `POOR_WEEKS`, `STANDS_STILL`, `NO_RUN`, `HARDLY_TURNS`, `GIVEN_TIME`, `RUIN_YEARS`, `CLEARED_YEARS`, `SMALL_CLEARED`, `ASKED_FALLS`, and `broken_up` (`:205`) and `ground_too_dear`. Nearly all of these numbers are marked as guesses. Others who end by their own rule: merchants (`trade/founding.rs`, `LIVES_ON`, `TRIED_YEARS`), trams (`building/trams.rs`, `LEAN_YEARS`).
- **Why it came:** one at a time. `STANDS_STILL` on 29 Dec 21:05, `HARDLY_TURNS` nine minutes later, `broken_up` on 30 Dec 04:54.
- **Why it can go:** two good general rules already exist. A small shop compares what it brought in a year with what the same hours and coin would bring elsewhere (`people/shop.rs`, `weigh`, `whether_to_go_on`). A building site compares what is still to come with what is still to be paid and what selling brings (`building/review.rs`). A works needs that one question: is going on worth more to its owner than ending?
- **Might get worse:** many works closing in one season; harvest trades closed in winter. The comparison must run over a whole year, and pounds a year must not be set against pounds once (the skeptic's point).
- **Lines:** 80 to 120, and six to eight numbers. **Sure:** fairly, that it can be one rule; not of the result.
- **Experiment:** compute the new answer beside the old for ten years without acting on it, and list where they differ.

### 3. Three parties judge the same building site
- **Where:** the builder (`building/review.rs`, gives up after `HOPES` 6 years), the works that ordered it (`works/lib.rs`, `read_again`, `HALF_BUILT` 3 years), its bank (`banks/papers.rs:287`, gives up at the second yearly look that finds it stopped).
- **Read:** each does its own sum of what the plan is worth and each can stop it. The shortest patience wins, so the builder's six years should seldom count for anything with a loan. The builder uses the yearly income written into the plan, and the works reckons it anew from today's market.
- **Merge into:** the owner alone judges worth. The bank only calls its loan, and somebody must still sell yard and ground for the debt (also the skeptic's point).
- **Might get worse:** more half-built plants standing longer, and banks waiting longer.
- **Lines:** about 80. **Sure:** of the overlap, yes. The old count (24,335 of 39,797 ended by the bank) is from Stella's 1854 game and not from today's code.
- **Experiment:** switch off the bank's `GiveUp`, three lucks, ten years. Compare plants finished with plants given up.

### 4. The one founder in fifty who "sees far"
- **Where:** `works/found.rs:447-536` (`gaps`, `gap_of`, `in_earnest`; `saves` stays), the `eye.far` and `counts_on` branches in `prospect.rs:371-494, 600, 691`, the same exception in `works/lib.rs` `read_again`, and `works/folly.rs`. `folly.rs` only makes a news item and must keep or lose the "against the sums" half with it.
- **Why it came:** 41dd59922, 24 December, so that coal and iron could begin together.
- **Why it may go:** other ways past that lock exist now: founders making dear inputs themselves, `ON_THEIR_WORD` (30-31 Dec), and errors of hope.
- **Its own report** (`bold_founders.md`): in the made-up country at 25 in 100 short, far sight alone never brought the three together; own errors did in 35 years. In the last four pairs 13 of 40 such works stood after ten years.
- **Against it:** all three rules together took 6 years there, and I did not see a run of "all but far sight". It is also a thing Stella may like for itself. **Ask her.**
- **Lines:** 150 to 200. **Sure:** middling.
- **Experiment:** `iso-run without SEES_FAR` over 50 years on planet 5, where coal and coke are.
- **Do not cut `MAKES_ITSELF` with it.** The trials of 30 December disagree about that one.

### 5. "What would it fetch if I came with so much of it?" is still written more than once
- **Where:** `cost/more.rs:110-150` (`Market`, 30 Dec) and `works/demand.rs:158-200` (`Buyers::room`, `left`). Both use `BENDS` and `OTHERS_BEND` and the same halving search. A merchant has a third (`trade/looking.rs:51`, `closes`, with `BEND` 0.5). A promoter has a fourth for whatever goes by cart (`building/traffic.rs`, `TRADE_BENDS`, `WOULD_COME`).
- **Read:** 079dee36f shared the wants and the curves, not the sum itself.
- **Merge into:** `Buyers` as several `Market`s with a way between them. The merchant next. The promoter's last, since trade between towns may really bend otherwise.
- **Might get worse:** founders' choices shift everywhere. `Buyers` knows each rival's cost and `Market` does not, and that must be kept.
- **Lines:** 60 to 100. **Sure:** of the duplication, very.
- **Experiment:** ask both sums the same 1,000 questions from one saved country and compare.

### 6. How a maker answers his shelf: three guesses in one line, and one rule in three copies
- **Where:** `works/market_day.rs:159-160` takes the largest of three guesses at what he could have sold: his part of what was missed, a flat fifth more (`HOPE_MORE`), and `could_sell_more` (30 Dec). "With too much lying there, come down towards cost" stands at `market_day.rs:205` (goods), `:210` (pits, 30 Dec) and `trade/sack.rs:294` (merchants).
- **Why it can go:** `could_sell_more` was written because the other two were wrong, and it already counts those who went without. The price rule belongs once in `market::Habit`.
- **Might get worse:** `could_sell_more` gives nothing where the works already sells all it can make or the market looks full. There the flat fifth may still matter.
- **Lines:** 20 to 30, and one number. **Sure:** fairly.
- **Experiment:** `iso-run without HOPE_MORE`.

### 7. Rules for small shops from before they had masters
- **Where:** `works/year.rs:111-128` (`IDLE_MANY`, `IDLE_FEW`, `IDLE_GO`, `GIVES_UP`), `works/firm.rs:125-175` (`hand_on`, `bought_in`, `sold_out_of_it`, `HANDS_ON`).
- **Why it came:** the first draft and e7f38db74 (24 Dec). On 25 December (12ee5b55f) families took over keeping, handing on and shutting their shops.
- **Read:** these rules now run only for small works in which nobody sits: small pits of a firm, and rows without a master.
- **Merge into:** such a works follows the rule for large ones.
- **Might get worse:** small pits would close whole and not by parts.
- **Lines:** 80 to 110, and five numbers. **Sure:** that they are leftovers, yes. How many works still fall under them I do not know.
- **Experiment:** none needed at first. `iso-run run --works` already prints how many are "without anybody who sits there". If it is a handful, cut.

### 8. "What does it cost here?" is answered in some thirty different orders
- **Where:** about 65 places in the economy pick among `price`, `going`, `told`, `slow`, `next` by hand. Examples: `price.or(slow)` (`banks/till.rs:572`), `going.or(slow).or(price)` (`cost/along.rs:44`), `slow.or(price).or(next)` (`trade/carrier.rs:772`), `going.or(price).or(slow).or(turned_away)` (`banks/found.rs:121`).
- **Merge into:** three or four named questions on `WareLine`: today, these weeks, usually, and what it could be had for. `went_for` and `seen` are there already.
- **Might get worse:** some orders are meant (the skeptic names several), so each place has to be read.
- **Lines:** hardly any. The gain is fewer wrong prices. **Sure:** of the count, by search; of which are wrong, not at all.
- **Experiment:** name them first with the same history (`alike.sh`), then change one kind at a time.

### 9. Public works: one weighing, written out seven or eight times
- **Where:** `building/parish.rs:115` (quay), `trams.rs:142`, `walls.rs:288`, `water.rs:134`, `wells.rs:67`, `nets.rs:339`, `links.rs:64, 423, 584`. The shares are eight guesses: `PARISH_PUTS`, `COUNTY_PUTS`, `QUAY_PUTS`, `WALL_PUTS`, `NET_PUTS` and the matching `_LEAST` ones.
- **Read, still open:** a bridge is weighed without its upkeep (`links.rs:423`), while quays, trams and walls take it off. Only quays and trams get on the list a council saves for.
- **Merge into:** `weighs()` and `pays()`, with "seldom" and "often" in place of eight shares.
- **Might get worse:** little in the first step, which can keep the same history.
- **Lines:** 60 to 100. **Sure:** fairly.
- **Experiment:** step one under `alike.sh`; then the bridge alone.

### 10. People differ by six different spreads
- **Where:** `judging` `UNLIKE` 0.3; `trade` `DIFFER` 0.25; `building` `PATIENCE_SPREAD` 0.2; `fields` `PATIENCE_SPREAD` 0.25 and `HABIT_SPREAD` 0.3; `works` `HABIT_SPREAD` 0.3. A promoter's hope is a separate draw (`building/promote.rs:473-479`, `HOPEFUL`) and not his temper.
- **Merge into:** `judging::Temper` for everybody. This is the "one clean place" for noise that Stella asked for, so do it before adding any noise.
- **Might get worse:** every merchant, farm and promoter is drawn anew, so nothing compares with older games.
- **Lines:** 30 to 40, and five numbers. **Sure:** very, that it can be one.
- **Experiment:** the same dozen before and after, judged only by whether it lies within luck.

### 11. Bids with a factor beside a worth
- **Where:** `DEARLY` 1.6 (`fields/teams.rs:49, 386`, `week.rs:627, 679, 698`), 1.35 (`week.rs:726`, `dairy.rs:116`), `EMPTY_MANGER` (`trade/carrier.rs:663`), and `HAGGLES`, which is 0.05 in works ("as in building") and 0.1 in building.
- **Read:** the table in the `one_bid` brief is out of date. Farms and carriers mostly end at what the thing is worth to them now. So 1.6 times the usual price is today a second cap beside the true end, and "causes, never caps" speaks against it.
- **Might get worse:** farms jump to the full worth at once and horses or feed run away again. The bid must still begin at cost and climb only while nothing comes.
- **Lines:** 15 to 25. **Sure:** middling.
- **Experiment:** one life of 60 years in the coal country, watching the dearest good against its cost.
- The branch `piece/one-bid` is no cut: +745 and -286 lines.

### 12. Guesses that were already switched off and not missed
- **Where:** `fields/rivers.rs:239, 272, 312` (`PUSHED_ON`, `BEASTS_DROWN`, `SILT_KG`, `BARNS_LOW`), `building/promote.rs:479` (`HOPEFUL`).
- **Evidence:** `never_and_without.md`: with these and two others off, 0 of 22 figures differed beyond luck after 20 years, on two planets.
- **Limits:** that was main of 27 December, the seven were tried only as one bundle, and floods are rare. `PUSHED_ON` is a cause on design page 4, so keep it. I would also keep `KNACKS` and `TRIES_FIRST`: they make works differ, which Stella wants.
- **Lines:** about 30. **Sure:** fairly.
- **Experiment:** `iso-run without BEASTS_DROWN,SILT_KG,BARNS_LOW,HOPEFUL` for 50 years on river land.

## What surprised me

1. **The fault under 1.** It is on main and in the released versions since 0.18.23. I would mend it before the next long lives, since the dozen now running have it too.
2. **There is almost no dead code.** Searching these crates for names used only once gave three unused constants: `SIZE_HA`, `CAME_HOME`, `WEDDINGS` in `board/pages.rs`. The weight is in rules that run.
3. **The growth is mostly not in the economy.** Since the start of 28 December all crates grew by about 16,000 lines net. The nine you named grew by some 3,700 (fields +1,480, people +1,100, cost +930, towns +780), and works shrank by 890. The command line tools (`app`) grew by 4,900. `first_day` is +3,150, partly moved out of works and world.
4. **Mended since the reports, so do not brief again:** winding up the dead has one place now (`world/over.rs`), and hands are hired by one rule (`cost/hiring.rs`).
5. **Still open from them:** a founder counts on half of plant and ground being lent without asking any bank (`LENT`, `works/prospect.rs:257`).
6. **The pattern of 29 to 30 December:** five mends to works in about 24 hours, each measured alone. Two of them (shut what hardly turns, light what has no coin) pull against each other, and I found no report that looks at them together.
7. **About 560 lines in the given numbers say "guess"**, 169 of them in people.
