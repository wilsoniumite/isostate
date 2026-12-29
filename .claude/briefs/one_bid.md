# How high anybody bids for a thing he cannot get (one-bid)

READ FIRST: `.claude/reports/day-28-dec/five-questions-skeptic.md` (In short, and What I would do, 2), `five-questions-worth.md`, `want-and-make-judge.md`, `.claude/reports/night-27-dec/read-same.md` (one-rule-for-bidding-up), `.claude/reports/mad_prices.md`; `.claude/briefs/said_once.md`, part 2; the head of `crates/cost/src/hiring.rs`, which is the pattern, and in `TREATIES.md` *What is bid for a hand* and *What is bid for a room*. Design page 23, line 48.

THE GOAL IT SERVES. Works and houses are built when their plan's prices can be believed. Every price that ran away in this game (gypsum at 284,000 pounds a tonne, horses at 30,000, rye at 1,000, reindeer until farmland stood at 135,000 pounds a hectare, shop rooms at 109 pounds a month, lanes at 329) was a bid that climbed without an end, or that began at the bidder's own bid of last week. Each was cured by itself. For hands and for shop rooms there is one rule now, and they have been quiet since. This piece does the same for goods.

THE RULE. Whoever cannot get what he needs

* **begins with what it is to be had for**: what was paid here in earnest, or else what it costs to have it brought or made. Never his own last bid, and never the bid of others who want the same thing for the same end.
* **ends at what it is worth to him**: what the run bears, what standing still costs, what it saves, what the next best thing in its place would cost him (`others`: straw for hay, a second labourer for a machine). He works that out himself and hands it in, and nobody gives more.
* **goes up between the two while he goes home without**, and only if the market met, he had the coin and nothing came; **comes down** by the part that he got, and at once when more lies there than he lacks.
* names a list when he is one of many, and one price when he is alone, as with hands: a list of one buyer bids against himself.

Write it once, beside `cost::hiring::names` and `in_vain`, and if the two can be one function for hands, rooms and goods, make them one: the difference is the ware, not the rule. The bid is made at one door that asks for the worth. Whoever has no worth to hand in cannot bid, and that is the point: a hall that does not know what a slate is worth to it has to find out.

THE PLACES. `grep -rn "\.bid(" crates` finds some forty. By what they do today (merge-1 5ba7530ab):

| Who | Where | Climbs by | Ends at |
|---|---|---|---|
| Farms | `fields/week.rs` (1.6 for feed and teams, 1.35 for what does not grow there), `dairy.rs`, `sell.rs` `buys` | a factor on the usual | nowhere |
| Halls, for goods | `state/hall.rs` after the posts | not at all: the usual price, for years, whether anything comes or not | the coin |
| The state | `state/treasury.rs`, `deeds.rs` | | the coin |
| Builders | `building/buying.rs` `most_for`, `project.rs` | a week's loss times the weeks waited | the loss, so nearly right |
| Carriers | `trade/carrier.rs` (`SHORT_OF_HANDS`, `EMPTY_MANGER`, half as much again for feed) | factors | nowhere |
| Works | `works/market_day.rs` `bears`, `holds_up` | at once | what the run bears |
| Homes | `people/shelf.rs` `RUNGS`, `IN_VAIN` | 2, or 8 times | the purse |
| Repairs at home | `people/roofs.rs`, 1.3 times | once | |
| Schools at home and others | `people/patrons.rs`, `servants.rs`, `trust.rs`, `opening.rs` | read them | |

Order: farms, halls and the state, carriers, builders; each in a commit that is weighed by itself. **Works may go on jumping at once to what the run bears**: one screw stops the whole mill, and the end is there. **Homes keep their ladder**: bread in a bad year is worth nearly all somebody has. Say both in the treaty as what they are, a buyer whose worth is that high, and not as exceptions.

IN THE SAME PIECE: AN OFFER SAYS WHOSE IT IS. The board tells what those turned away would have given (`WareLine::turned_away`, `users_offer`, `use_offer`, `in_vain`; read what want-told has made of them, it comes first). Whoever makes a thing may go by all offers of those who use it up; whoever wants to use it himself may never go by the offers of his own kind. That was the reindeer. Let the reader say on which side he stands (`offers(to_sell)` or `offers(to_use)`) and close the raw field, so that the wrong one cannot be had by mistake. Of the places that read it, three read it rightly today (`works/market_day.rs`, `people/making.rs`, `people/working.rs`: see the skeptic, *Of the eight places*).

WHAT IT COULD BREAK. A buyer who climbs more slowly gets the scarce thing later: seed in spring, feed in February, slates in the month before the frost. Time is part of the worth: seed that comes after the sowing is worth nothing, so in the last week before it he gives nearly the whole. If a run shows fields left bare or beasts starved for a bid that climbed too slowly, the worth is wrong, not the step. It must not turn into a cap on any price: a thing may cost a thousand times the usual if it is worth that to somebody who has the coin.

WHAT TO MEASURE. `tools/weigh.py`, planet 3 and the cool country, lucks 1 to 6, to 1755, against the newest night- program, by the four goals first. Beside it: the dearest good as a multiple of its cost, over all goods and months (`tools/goals.py` tells the end of the year only; a run of months tells more); how many goods stand above ten times their cost for more than three months, before and after; how often each kind of buyer goes home without; and 1900 for two years, where builders and works wait for the same timber. One life of sixty years in the coal country, for feed and horses ran away only after twenty.
A smoke test: one buyer alone, a thing that never comes, coin enough: after two years his bid stands at its worth and not above, and when it comes at the usual price he pays the usual price.

NOT IN THIS PIECE: how much is asked for (`true_sums`, `want-told`), what a lender gives, wages.
WAITS FOR: want-told (works, board) and ox-teams (fields/week.rs) to be in main.

---
SEEN SINCE, 29 December 09:25. want-told, ox-teams, first-canal, first-corn and all plain slips are in main (a7d33b6b9, FORM 72). Hold yours against D:/WS/isostate-work/proofs/night-slips/iso-run.exe; lives of c and 3, lucks 1 to 6, to 1755, of 5/80x100, lucks 1 to 3, over 25 years, and of 3@1900, lucks 1 to 4, over two years lie in proofs/night-slips/lives.
- The table above was read on an older main: look again at every place. `fields/teams.rs` has the farm's sum for a team now, and it says itself what a beast is worth: that is the worth to hand in, not a second one.
- `market/vain.rs` parts what was one figure into three: `short` (how much more would be bought at what it costs to make), `unmet` (who needed it this week and found every shelf bare), `bare`; `WareLine::would_pay`, `would_buy`, `lacking_at`, `needed_for_years`. `offers(to_sell)` / `offers(to_use)` of the brief should be built on these and not beside them.
- `world/orders.rs`, `cost::sends_for`: whoever stands still sends to the next town, "for no more than he bids at home". So the bid decides how far somebody sends, too.
- An investigation (falling-prices, copies/falling-prices-*, judge by 14:30) looks for why prices fall for fifteen years in the coal country and works empty. If it says anything about bids, I put it into FROM_THE_MANAGER.txt.
- The talk over wages goes towards what hands come for since plain-slips (c6092d6e1); three lives of 25 years say that this makes the coal country about a quarter dearer and costs works some hands. Do not touch it, but look whether what new hands come for climbs too easily: that is the rule after which this piece is to be modelled (`cost::hiring::names`).
