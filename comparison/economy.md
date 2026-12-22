# The heart of the economy, old and new

For Stella. I read both programs and ran neither. The old figures come from its own pages, written from played histories; I checked the rules behind most of them in its code. What I say about the new game is reasoning.

## In short

- **Take over no price code.** The new market does in one small file what the old one was still trying to do on several unfinished branches: a price that says "there is not enough".
- **Take over what the old game learned by going wrong.** Most of its great faults cannot happen in the new design. Six could come back, and I can point to the lines.
- **The worst of the six:** works that can make nothing hardly ever close, and every founder counts them as full rivals. In the old game that kept trades like iron from growing.

## What went wrong before, and what the new one would do

| Seen in the old game | Its cause, as far as it was found | The new one |
|---|---|---|
| Nobody founds the works a town lacks | Founders counted every works at full size, and every order as if it had come | **Walks in** (1) |
| Works that make nothing for ten years: 1,100 of 14,994 in 1925 | An input nobody could make, a good priced all the same, orders that never lapsed | **Half.** Founders check that inputs can be had. If one later cannot, the works still stands (1) |
| The price of coke up threefold and down again, month about | A buyer of two short goods offered all his gain for each of them | **Walks in** (2) |
| Prices that drift far from cost for decades | A price that remembered itself and was pushed a little each month by the shelf | **Half.** Merchants think afresh each week. Works and kitchens do not (3) |
| Prices of hundreds of times the usual | The last crumbs on a bare shelf, sold for whatever a purse held | **Walks in**, and is then remembered for three years (4) |
| Making things at home paid two to six times what hire did, and nobody went home | Two pools of hours with a wall between them | **Half** (5) |
| Hunger beside full shelves, and shops that lose their custom to telephones nobody makes | Things quoted cheap where there were none, and money set aside for them | **Avoided.** Nothing has a price unless it can be bought. One doubt about barns (6) |
| Works that multiply while people starve | No least size; newcomers a little cheaper took the trade | **Mostly avoided.** A newcomer must earn back a whole plant from what its cheaper running saves |
| A ruined merchant starves his town | Works spent money they lacked, and the loss fell on the town's one house | **Mostly avoided.** No purse goes below nothing, there are several houses, and farms sell for themselves |
| Goods made where they are dear, not where they are cheap | A founder read only his own town | **Avoided.** He looks at ten towns, and the maker is paid what the far town gives, less the road |

Two more are gone altogether. Prices cannot run away without end, because every buyer brings a list and a purse. And January is a month like any other, because everybody decides on a day of their own.

## The six to mend

**1. Dead works count as living rivals.** A founder adds up what the works around could make "for as long as the price still pays them a run" ([works/demand](../crates/works/src/demand.rs), `makers`). It never asks whether they get their iron, their current or their hands. A building that has stood still for years also counts as finished.

Such a works does not close either. It goes cold only after forty weeks in which a run would not have paid, and that is reckoned from the usual price, or from its own cost if nobody buys the good at all ([works/sums](../crates/works/src/sums.rs), `brings`). So a works that sells nothing always seems to pay, until its parts wear out.

In the old game, bar iron in the largest town of planet 7 was wanted at 57,100 a month and made at 23,900. Hands at home made the rest at 26 times a works' cost. A founder still read that one more works would earn him 5%, because he counted plant that had no hands and orders that had not come.
*Mend:* count a rival at what it has lately been able to make, and a building at what will come within a year. The old branch `scarce-price` has the rule (`comes_in_a_year`). Let a works that has sold nothing for half a year reckon with nothing.

**2. The same gain is offered twice.** A works bids for each input, and for each kind of hand, up to its whole gain from a run ([works/market_day](../crates/works/src/market_day.rs), `bears` and `hands`). With two short inputs it buys both too dear, finds that the run loses, and stops buying. Then it starts again.
*Mend:* share the gain among all it buys, by their weight in the bill. The old branch did this in one line (`part_of`).

**3. Asks that remember.** A works moves its ask each week from last week's ask, by how full its shelf is. The same is true of kitchens. Your own design page 10 warns of just this. An empty shelf raises the ask by about 24% a month. The old rule could move 12% at most, and its one real example, Yorkshire coal in 1871 to 1873, moved about 5.5%. The market already makes a short good dear at once, so this comes on top.
*Mend:* do as the new merchants do. Start each week from what the good is worth, and let the shelf shade that.

**4. A crumb makes the news.** The "usual price" is the plain mean of three years of markets ([world/wares](../crates/world/src/wares.rs)). A market that sold one loaf at a mad price counts as much as one that sold ten thousand. Works, farms, merchants, founders and banks all read it. A builder who lacks a handful of nails may even offer a whole week's delay for them, divided by the handful ([building/buying](../crates/building/src/buying.rs)).
*Mend:* weigh each market by what was sold.

**5. The door between hire and home opens one way.** An idle hand asks at least what the bench at home would bring. That is right, and new. But somebody who has a job never compares it with the bench ([people/working](../crates/people/src/working.rs)). That wall is one reason why the old game's wage never bought more.
*Mend:* let them walk home a few at a time, more of them the wider the gap. The old bench tried both ways. When people switched all at once, the wage sawed every month. When they walked, it did not saw at all.

**6. Barns that do not answer the price.** Farms bring to market the share that makes the barn last until harvest, and no more at any price ([fields/sell](../crates/fields/src/sell.rs)). In a hungry month the rest is not for sale.
*Mend:* offer the rest too, on dearer and dearer steps, as works already do. (The walk of the loaf found that the same sum forgets the ricks. Mend both together.)

Two smaller ones. The board has a figure for how much is lacking, and the treaties say that founders and merchants read it. When I looked, none of them did. And nobody asks a founder for more coin when bricks turn out dearer. When the old game stopped works from spending what they lacked, 605 of planet 7's 4,764 stood part built in 1820.

## How each of them works

| | Old | New |
|---|---|---|
| **A price** | Once a month, all towns together: the cost of the last source needed. For ores, coal and timber still the drifting rule | Once a week in each town, by the same idea, for goods, hours, rooms, ground and loans alike |
| **When there is not enough** | The cost of a works nobody has built, so the price did not say so | It climbs until somebody goes without |
| **Founding** | Each town once a year, 32 places, its own market only | A few people on any day, a few goods, ten towns, and the whole bill for the building |
| **Closing** | Three years in which nobody needed it | Forty weeks of runs that do not pay, or worn-out parts |
| **Stocks** | One shelf a town, owned by "the merchants" | Everybody's own store |
| **Debts** | Merchants and works owe the town's rich, without interest. Banks half built on a branch | Every debt has a lender, a thing it stands on, and interest |
| **Order** | All at once, once a month | Pay what is due, decide, carry out, meet, hear |

The new one began with two things the old one came to late, though its builders never saw the old code. A market is played once, with no search for a perfect answer. (The old search never ended: after thirty rounds a third of the prices still moved.) And a borrower has failed only when he has missed a payment *and* owes more than he has.

## What I would take over

1. **The list of what held the old game up** (`docs/designs/caps.md`): 71 rules that were limits, each with the cause that could stand there. Go through it once against the new code.
2. **Its best questions, as figures on the screen and not as tests:** works that made nothing for a year, and why; orders open for a year; goods asked for that nobody makes; two towns' prices further apart than the road; hungry people in a town with food in store.
3. **The trials of its price bench,** for the small market trial that the new program already has: a harvest a tenth short makes grain three tenths dearer; a shock dies away; after harvest the price climbs by what keeping costs. Add two: two short inputs, and a crumb.
4. **What it learned about chance:** move a billionth of a pound in 1800, and by 1900 three works in four stand somewhere else. It takes about nine histories a side to see a change of a tenth in the wage.

Leave behind the month's code, the forty-fold ceiling, the glut rules and every speed picked by hand.

One trap is already avoided. In the old game boards sawn at home took 140 times less work than a shop's, so no saw pit ever ran. In the new facts I compared 97 goods, chemicals left out. Home is quicker for 24, and 19 of those are ores or clay picked up from the surface.

## One question for you

**May the coin of 1750 be nearly all there ever is?** New coin comes only from silver and from settlers. If goods grow fifty-fold, prices fall for three hundred years. The old game added 1.75% a year. When that was stopped, one planet had 250,000 people in 1950 and not 950,000. The cause was a single cost written in coin, the carter's. With that cost counted in hours, the difference was gone.

So falling prices need not hurt, if no rule holds a pound. Several new ones do: nobody borrows or founds with less than one pound. That is 150 hours of work in 1750, and could be most of a year's by 2000. I would keep the coin as designed, and write those limits in hours.

## What I cannot tell

Whether the new market is steady. Its reasoning is good, and so was the old one's. I also do not know how fast it is, and I did not read how farmers choose their crops.
