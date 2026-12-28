# The plan out of the five questions, doubted

The skeptic, 28 December 2026, evening. Read in `D:/WS/isostate-work/merge` (merge-1, 5981e88ea), with `git show`, `git blame` and `git log -S`, and in the open copies `purse-builds`, `farm-door` and `first-canal`. Nothing was built or run and no file in any copy was changed. Paths are below `crates/` and `src/` is left out. Every line cited I opened myself, unless a report is named. What I did not read stands at the end.

## In short

**Do part of it.** The faults that the readers found are mostly real and worth mending now. The large steps are not proven by the nine faults that called for them, three of them are wrong as they are written (8, 15 and 7), and the one shared question that did most of the harm this week is not in the plan at all: **how a bid climbs, and where it ends**.

* Design page 23, line 48, says of it: "for selling mostly shared, for buying not at all". The brief `said_once`, part 2, says "Stella picked this one". `ROADMAP.md` has it third of the next ten things. The plan takes over parts 3 and 4 of `said_once` and does not name part 2, neither among its steps nor among what is not worth it. Two lines of it stand in step 12, item 5, in the last wave.
* The second reader on new towns wrote in his commit 59567975c: "the bid without a limit is what kills". Gypsum at 284,000 pounds a tonne, horses at 30,000, rye at 1,000 (`read-same.md`, one-rule-for-bidding-up), shop rooms at 109 pounds a month and lane rooms at 329 are one family. For hands it is mended (`cost/hiring.rs`, `names`), and that is the pattern to follow.

## Would it have prevented the nine faults?

| Fault | Sharing at all | This plan |
|---|---|---|
| Farms bid against their own bid for beasts | no | **No, though step 3 says so.** The faulty line was `judging::would_pay(l.keenest(), ..)`. `keenest` is `turned_away` (`board/pages.rs:619`), and in step 3 `turned_away`, `use_offer` and `users_offer` all get the one type `Offered`, which `would_pay` takes. So the faulty line compiles as before. It was not an offer where a price was meant. It was the wrong offer: the mend (6f060c09f) put in another one, without those who breed. The echo half of step 1 might have found it, in a country where farms wish for a beast that nobody ever sold |
| Last year's price | no | No. The crumb of step 1 would not have seen it either: `year_ago` is read fifty-two weeks after it is written (`world/wares.rs:472`). What holds it now is one word more in a test that was there (`world/wares.rs:533`) |
| Five rules for a heap | yes | It was in before the plan was written (5981e88ea) |
| A shop room bid for without end | yes | Shop rooms are done (09da3c06d). For the rest of the family the plan has two lines on farms |
| Houses by street | no | No. `purse-builds` does it |
| Wages every seven years | no | No. The plan leaves the calendar alone, and the count of rounds that it would keep as a smoke test is in no step |
| A farm for nothing | no | No. `farm-door` does it |
| Oxen chosen by one sum, bought by another | yes | **It is still open and no step mends it.** `farm-door`'s brief leaves it out ("another piece"), and in the plan the word stands only in the table of the nine. A patch lies in `scratch/land-hour-the-hectare/patches/teambuy.patch` |
| Payday with promised coin | no | No. It was in the ledger (`books/due.rs`), and none of the three new types tells promised from had |

Three of nine were questions answered in several places. One is done, one is half done, and the third has no step. For the other six the plan offers no more than a chance.

## Where the plan is wrong

**Step 15 would take sound works apart.** "A works that in a WHOLE year left less than what taking it apart would bring is taken apart." That holds pounds a year against pounds once. A mill that cost 100, leaves 10 a year and would fetch 30 is folded, though 30 pounds elsewhere bring 3 a year. Old step 11 has the same slip. `said_once` part 4 has it right (what is still to come, at the owner's patience, against what an end would bring), and small shops do it already: `line.fetches * patience` a year (`people/shop.rs:262`). `works/year.rs` compares with `standing * patience` too (the `Step::Fewer` arm).

**Step 8 does not hold on a day on which two ask.** `Over` is a figure of last night. Whoever decides today sees the same figure, and by my reading the coin leaves three days later: the plan is a call, heard the next day; the site asks for a purse; when that is open it books the payment (`building/hearing.rs:72`). `BUILDERS.md` gives a grown country 75 towns and 90,000 tracts, so 1,200 fields to a farm, some three of which think of a ditch each day (`fields/choose.rs:1264`), about ten before the first one is paid for. Today each takes a twentieth, and that is what keeps them from emptying the purse. With all that is over, the first few take it all and the purse goes below what the farm keeps, so the step's own test would fail. `purse-builds` met the same thing and takes off what is spoken for (`towns/purses.rs:56`, `has_to_pay`); it also kept `PUTS_IN` beside `to_spare` ("nobody lays out all they have at once"). What is over has to be claimed, not only told. And where the shares go, who comes first decides, not where a pound does most, which was the question.

**With a council that saves as it does today, step 7 sinks one well in three years.** A council's own wish is begun out of `own_laid` alone (`state/build.rs:173`). That grows each month by a twelfth of (cost x `PUT_UP` / `SAVES_FOR`) (`:168`, `council.rs:311`), so it is there after exactly `SAVES_FOR` = 3 years, for a well as for a harbour, however full the chest is, and the rate goes up for it (`council.rs:258`). The night's reader found 2.45 of 2.60 million pounds in council chests lying idle in 1854 (`look-state.md`, councils_sit_on_coin). The plan warns of one work a year, and says that the council takes the best on the list and pays; it does not say that this rule of saving stands in the way. Pay at once out of `at_hand`, and save only for what that does not reach.

**Step 7 takes away the only one who lays a new common road in 1750.** `payer` gives nobody for a road as long as the law is 'nobody's' (`building/promote.rs:409`), and `roads::law` stays there until a town knows `road.trusts` (`roads.rs:37`). So "promoters think of the rest" (old step 2) is not so then. What stays is the tie of a new town to its one nearest neighbour (`hearing.rs:60`). I do not know how often `lay_a_lane` lays anything; `iso-run ways` can say before it is taken out.

**Step 4 calls six different rules one question.** Who has what nobody owns:

| Where | Who may | By | How many |
|---|---|---|---|
| `works/firm.rs:202` | nearly all, with weights 4, 2, 0.5, 0.2 | heads, luck | three, 500, 300 and 200 parts |
| `trade/purses.rs:428` | whoever lives by business | luck | one |
| `building/company.rs:383` | property and business of several towns | coin, richest first | twelve |
| `banks/till.rs:343` | property, else business | coin | all |
| `fields/owners.rs:345` | business and property, else land | heads | all |
| `banks/fail.rs:380` | four ways of living in order, but the old owners | coin, luck | one |

`of_the_place(look, town, likes, how, luck)` needs a weight, a fallback, a number, luck or not, who is left out, and one town or several. That is a function with six flags. `gives_back` is no better: a firm gives back by who paid and says `Founded` to families and `Moved` to firms on purpose (`works/begin.rs:470`), a company ends only the parts that were bought in this round (`building/company.rs:576`), a bank ends all (`banks/found.rs:183`). What is one is writing a share down and paying by parts.

**The lines will not come.** `share` is written out long in four places (16, 20, 18 and 17 lines); the others take one to six lines already. I count under a hundred lines to gain and not 200 to 250. The example that step 4 names, `cost::roll`, came to +345 and -340 in the economy. Today's other shared answers added lines: keeping +186 -114, group-shares +269 -141 (second part), what_is_over +949 -499. Of the open ones `purse-builds` stands at +1061 -395 and `farm-door` at +775 -118; only `first-corn` shrinks (-221). That is no reason against them. It is one against "600 to 800 fewer".

**Of the eight places that are said to take an offer for a price three do not.** `works/market_day.rs:216` and `people/making.rs:815` use it as the height at which an ask ends, with the reason above them ("up to what they would have given"; "So does every workshop"). `people/working.rs:267` asks what those would pay who want a teacher, "and there is coin for them". `as_if_paid()` there would be a false word in a correct line. And one is missing from the list: `trade/gaps.rs:220`, by which merchants judge a gap between two towns.

**Gypsum was no offer.** `cost/lib.rs:290` says that a builder *gave* 342 pounds a tonne; `mad_prices.md` says that a works' last bid drove its next. `Offered` would have changed nothing; `a_whole_one` did.

**Step 12, item 1: most of the twelve do not think of a year.** `works/firm.rs:33`, `banks/till.rs:569` and `state/deeds.rs:49` make a bid for this week. `fields/feed.rs:50` sets today beside the usual on purpose ("beside what that costs today"; treaty 194 asks for the price of the day at each step), and with `lately()` a farm would fill up in a dearth. `fields/week.rs:518` asks what is bought now. `works/water.rs:107` serves only `iso-run water`.

**"I know of no fault from them since."** The payday fault was mended by taking out what `what_is_over` had added to the payday the same night (aa627144e: `brings`, `brought`) and what stood there before (`fetched`). I cannot say whether it was there earlier. Shared things have a price too: `group-shares` doubled benches until a day had no end (5058896b5, mended by 5ff00f18b).

**Overtaken.** `farm-door` posts `to_spare` in the same form as `purse-builds` since 19:02 (ef52c2303). `first-canal` still guesses six months (`company.rs:228`).

## Places called accidents that are meant

* `people/buying.rs:61` takes the coin in the purse, and twenty lines below what lies at the bank is taken off the drawer (`:79-81`, "is as good as that"). Whoever puts `can_pay` in the first line, as step 5 item 9 says, counts savings twice. Two lines have to move together, and the monthly errand to the bank (`people/purse.rs`, `bank`) was made for the way it is now.
* `works/refit.rs:104`: a mill with homes stays a works because its walls are what one sees of it (treaty 93; `scene/things/works.rs:60`). Struck out with its ground, it goes from the map while people live in it. Hand the ground to whoever bought the walls, and then let the firm go.
* `people/passing.rs:90`: "Rents and shares stay with whoever owns something". The leaving is meant. The fault is only that those who rest and move count them as theirs (`learning.rs:564`, `moving.rs`, `owned`).
* `building/links.rs:577`: "A council that puts a part into each of ten roads and waits for ten lenders has ten plans and no road." Step 7 lets it begin as many as it can.
* `building/links.rs:62`: farmers pay a road whole because nobody lends on their taxes.
* `banks/papers.rs`, `read_again`: the bank gives up what stood still for a year because yard and ground are its pledge. If it is to say nothing of the work, somebody must still sell them for the debt.
* `building/company.rs:358`: `NEVER`, "so it never falls due by the calendar". The books read none of it for a share (`books/deal.rs:85`), so one number will do, as the plan says.
* `INTO_ONE` ("one bad mill should ruin nobody") and `PUTS_IN` are about risk and not about what a purse is for.

## What holds

I looked at these and found them as the plan says: `works/month.rs:134`, `works/begin.rs:255`, `works/year.rs:267`, `works/begin.rs:445` with `refit.rs:156` (loans go along and the full price is paid; the asked price is what stands, `year.rs`, `close`), the twins of `works/open.rs:190`, `people/shop.rs:246` (off twice), `people/journeys.rs:190`, the barn (`fields/owners.rs:388`; every other plan takes its upkeep off), `state/relief.rs:60`, `state/lib.rs:312`, `state/build.rs:235`, the bridge (`building/links.rs:417`), `knowing/search.rs:85`, `knowing/seen.rs:56`, `world/wares.rs:399`, houses that a bank cannot take (`people/roofs.rs:593`, `banks/fail.rs`), and that `LENT` asks no bank (`works/prospect.rs:243`).

**But they are not all lane C.** Wages, the poor's bread, the name of every works, the price of a closed works and all barns change what many people decide. Ten in one weighing says that something moved and not what. The talks over wages alone cost hands in the cool country in this afternoon's report (`keeping.md`, weak).

## What gets slower, and what harder to read

* Slower: next to nothing in 3, 7 and 8. In 10 a founder asks the lender for every plant he weighs, and founders are about a fifth of all work (`read-speed.md`); `lent_to_one` walks through all banks, so it belongs once into his `Eye`.
* Harder: a list of odd places with their lines at the end of a treaty is wrong within a day (`board/pages.rs` has had 270 commits in nine days). A smoke test that reads source text for chains fails for a line break. A smoke test of nudges is a test of prices, which `BUILDERS.md` rule 4 and the head of `smoke.rs` keep out until tuning.
* Easier: `pages.rs` cut by who writes there. That is worth its hour.

## What I would do

1. **The true slips now, in small lots.** Together: `year.rs:267`, `begin.rs:255`, shop, journeys, `state/build.rs:235`, `state/lib.rs:312`, seen, `wares.rs:399`, bridge, barn. Each by itself: wages, relief, closed works with their debts, ore, twins (last). Item 9 with both lines; the mill by handing its ground over. The tram can wait for trams.
2. **One rule for what anybody bids for goods, rooms and stuff**, after `cost::hiring::names`: begins with what it costs to have and never with one's own last bid, goes up while one had the coin and got nothing, ends at what it is worth to him. The bid is made at one door that asks for the worth, some 40 places. Farms (1.35, no end) first, then halls, builders, carriers. Homes may keep their ladder. In the same piece an offer says whose it is: `in_vain(Users | All)`, as the reader on worth had it, and `turned_away` is closed. That is the good half of step 3, and it would have stopped the beasts.
3. **Oxen**: choosing and buying by one sum. The patch exists.
4. **`pages.rs` by writer**, one hour in a quiet moment, with `Board::line` and `knows_all`. No more of step 2 or 3 than that.
5. **What stands first in `open/FIRST.md`**: `true_sums`, `lives-there`, `want-and-make`. None of the sixteen steps touches numbers 1, 2, 3, 5, 8, 10 or 11 there, and 4, 10, 12 and 15 would hold their files (`works/found`, `prospect`, `demand`, `begin`, `year`).
6. **An end for works that nobody needs, and one judge for a site** (step 15's second half), with patience in the sum, after `true_sums`.
7. **What a lender gives** (step 10), commits 1 and 2 for works alone. What neighbours lent of late must not be nought where nobody has founded yet, or nobody ever will.
8. **What is over** for farms and councils, as a claim that is taken off when a plan is made. Then the council's list, paid at once from what is over.
9. **Step 9**: the check in `world/check.rs` now, for it costs an hour and tells whether there is anything to mend. The rest when it has told.
10. `share` and `pays` of step 4 when somebody is in those files anyway.

I would leave: 1 as a smoke test, 11 (a law holds interest at five in a hundred, so by the plan's own word it shows only after a crash), 12 but for its items 3 and 5, 13 but for the bank that cannot take a house, 14 until 8 stands, and 16.

## What it costs

By the times of today's briefs and commits: a move of code 70 minutes (`one-roll`, 08:57 to 10:07), a piece that changes rules seven to eight hours and more (`group-shares` 08:35 to 15:11; `purse-builds` since 11:48 and still open), and then its second reader and the merge. Ten of the sixteen steps change rules, and eight of them wait for one another (7, 8, 10, 11, 14, 13, 12, 16). So I reckon five to seven days round the clock, with `building`, `works` and the board closed to others for much of it. What I would keep is two to three days, and the first three items about one of them. All of this is an estimate.

## Not read

`treaties/` but for `general` and `prices-and-trust` and what a search showed, `matter`, `planet`, `land`, `ways`, `record`, the screens, `first_day`; of the parts only the functions named here. The readers' pages I read in their short form. How often any of these faults happens I do not know. The entries for saltpetre and explosives I left alone.
