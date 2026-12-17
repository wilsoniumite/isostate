# Goods that begin later: a new good that leaves the played century alone

Not a mechanism with a switch: a rule of the content, and of how a sum over the
goods is taken. Since 26 November 2026 a good may say when it begins, a year or the idea it comes
with, and a good that says so moves nothing of a run while nothing of it is made, bought or held (since
10 December 2026 the idea only: a good begins with its cause, and `begins = 1950` is refused; [causes.md](causes.md)). It
is what the car and care wait on: the next goods are goods after 1900, and until then any new good
rewrote the century every golden hash, standing fact and calibration stands on. The code is
`content.rs` (`Begins`, `sum_goods`), `util.rs` (`sum_in_order`) and the
sums named below; the proof is `tests/new_good.rs`.

**Since 3 December 2026: one plain order.** The sums below were mended on 26 November by keeping the
goods of the start in numpy's pairwise order, as the port had always added them, and adding each later
good after them (`G_base`, `M_base`, `pairwise_sum_from`). When the port's rules went (the clean-out's
piece b), that order went with them: every sum over the goods and over the methods is now taken in the
goods' or the methods' own order, one term at a time (`util::sum_in_order`). A term that is nothing
leaves such a sum as it was wherever it stands, so a good added later moves no sum while it is nothing,
with no list of the goods of the start to keep; the families' typical good is still the median of the
goods with no `begins`, as it was. The goods and methods stand in the file's order. The change
moved every golden hash once, on purpose. What follows is the account of 26 November.

**Measured again on 4 December 2026: one good, wherever it is written.** Nobody had looked since the
order changed, and the lorry's plant, the tractor's, the combine's and the car all waited on it. One
test good that nothing makes and nothing needs (`begins = 1750`, so it is listed and priced from the
first month), played against main on islands 1 to 8 to 1900 with six families from both starts, every
fact the sweep takes and every yearly mean of every series compared bit for bit
(`one_good_against_main` in `tests/new_good.rs`):

| where it is written | settled | landfall |
|---|---|---|
| at the end, after care (stage 6) | 0 of 379,752 differ | 0 of 379,784 |
| in the middle of the tree's goods, before beer (stage 1) | 0 | 0 |
| the same, with a method that could make it written in the middle of the methods and never found | 0 | 0 |
| as the car would be: in the middle, beginning with its method's idea, the method never found | 0 | 0 |
| among the sixteen goods of the start, before steel (stage 0) | 10,045 differ, from 1750 | 9,787 |
| the same, after the mend below | 0 | 0 |

The same five cases to 2050 on islands 2 and 7, both starts (the one of the start's goods with the mend):
none differs, of 193,306 numbers a case settled and 193,312 at landfall. So the blocker of 26 November is
gone: a new good of the tree, at the end or in the middle, with or without a method that waits, moves
nothing until it is made. The one place it still moved was among the goods of the start, for another
reason than the sums: the port's two tables of the goods, the rate of decay (`P.decay`) and the opening
stock a head (in `sim::start`), were read by the good's place, and a good of the start has neither in
the content. A good written before steel gave steel the tools' rates, the tools the cloth's, and so on
to services, whose half a month went to rails. Mended: the tables are read by the good's name
(`tree::PORT_GOODS`); with the shipped content that is the same row for every good, and no hash moved.
Since 10 December 2026 the two tables are gone: each of the sixteen goods of the start carries its
`decay` and `stock0` on its card in `data/content.toml`, with the same numbers, so a good of the start
has both in the content as every other good does, and nothing is read by place or by name.
`one_idle_good_leaves_island_2_to_1800_as_it_was_wherever_it_stands` holds all four places on both
starts.

A good with no `begins` still moves the run (4,616 numbers settled, 7,743 at landfall, to 1900), by
the families' typical good, wherever it stands: that is a good of the start, meant to rewrite the
century, as "What worries me" says.

## What was wrong

The lorry's builder found that a good nothing makes and nobody wants (the motor vehicle, before it
became an idea) moved island 2 from 1764, and found it by elimination. Traced here, on islands 1 to 8
under the game's rules with six families, to 1900 on main (78f01c7), with a scratch copy of
`data/game.toml` (then the tree's own file) given by `tree.file`:

| what was added | facts of 1,231 that moved | where it first parted |
|---|---|---|
| one idle good at its anchor price | 565 | the books in 1847 to 1890 (island 2 in 1849) |
| the same good opening at its ceiling | 898 | the books at the end of 1763 (islands 2 and 8), the economy a year later |
| three idle goods | 1,014 | every island in 1750, 172 columns of the series |

The months are told apart bit for bit by `probe` in `tests/new_good.rs`: two islands stepped
together and their state compared each month, goods matched by name. It said "parted at the end of
1763: f_order_K[605], f_cash[605], f_order[605, stone], family_cash[3]": a family had founded another
works.

## The leaks

1. **The families' typical good** (`families::market_depth`). A family judges how scarce a good is by
   its price over its base price against the same ratio for the town's typical good, the median over
   the goods. A new good is in that list, at its anchor (a ratio of 1) or at its ceiling if it opens
   dear, and moves the median's place; from the first year a family judges a market otherwise and
   founds another works, and by 1765 the island is another island. Mended: the median is taken over
   the goods every run has from the start.
2. **Every sum over the goods** (32 places: in `econ.rs` the works' inputs, the households' and
   landlords' spending, the plant on order, the carting between towns and its weight; in `firms.rs`,
   `families.rs`, `works.rs`, `rail.rs` and `ways.rs` the cost of a works' or a line's plant; the
   observer's cost of living, the linked measures, and the Fisher index under the chained cost of
   living, which in `longrun.rs` carries the bounds on every price). They are taken in numpy's
   pairwise order (`pairwise_sum_by`), kept so that the port holds byte for byte. That order keeps
   eight partial sums while there are whole rows of eight terms and adds the rest one by one, so the
   place of a term decides which others it is rounded with. The game has 29 goods, three rows and five
   more; with 32 there are four rows, and the same terms are rounded in other groups, though the three
   added are nothing. One or two goods more leave the rows as they are and move nothing by this road;
   the third moves 1750. Mended: `Content::sum_goods` takes the goods of the start in numpy's order,
   as before, and each later good's term after them, one at a time. With no later good it is the old
   sum to the last bit.
3. **The works' share of hands** (`observer.rs`, `ind_share`), a sum over the methods in the same
   order: six methods more (50 to 56) moved the industry and mine shares in their last digit, though
   not the run. Mended in the same way (`Content::sum_methods_of`): the methods of a later good go
   after the others, as their good does.

Looked for and not found: a draw for each good (`tech::discovery` draws only for an idea with
thresholds, and not before its `found_after`), a share spread evenly over the goods, an order that
sorts the goods. A sum taken one term at a time (`.iter().sum()`, the books, the gauges) is moved by
nothing added after it.

## How to add a good after 1900

A good is listed in `data/content.toml` with `begins`, the name of the method or invention it
comes with, and a method that makes it:

```toml
  { name = "motor_vehicles", label = "Motor vehicles", weight = 1.0, price = 40.0, color = "#7a3b2e", decay = 0.003, stock0 = 0.0, opens_dear = true, begins = "motor_works" },

[[method]]
name = "motor_works"
output = "motor_vehicles"
found_after = 1905
# ... inputs, labor, capital, K0, discover, as for any method of the tree
```

That is all. Since 3 December 2026 the good and its methods may stand anywhere in the file: no sum is
moved by a term that is nothing, and the families' median reads only the goods with no `begins`. Care, which no method of the start makes, is the same with `begins = 1901` or the idea that
brings it. What the good does once it has begun is the builder's to show, as for any rule: its
households' props, its uses, its sweep and its page.

`begins` says when the good is there to be made and listed, not when it may be made: that is the
method's `found_after` and thresholds, as before. A good with no `begins` is a good of the start, and
a run with it is another run from 1750: leave it off only to rewrite the century on purpose.

`Content::good_begun(g, year, tech_year)` says whether a good has begun; the record writes `begins`
into its header for a later good (nothing for the others, so `run.bin` of today's content is as it
was).

### When households can order a new good

`begins` need not keep a good out of household choices. A
world can also put `shop_when_known = true` on a good with
an idea. The households and the landlords then leave that
good out of each need until the island knows the idea. At
the opening the artisans count the same basket. So do the
rural households comparing the price of living here and
in town. If a method is known from the start, there is no
wait. Leave another supplier for each need at the opening
or the content is refused.

Consider [a bar of soap](../designs/matter-compile.md#a-trade-that-starts-with-an-invention)
that stands alongside soap and chemicals. Before the island
knew how to make it, the opening survey across sixteen
islands found orders for 0.153 loads of the bar per head and
no sales. Some of the money that would have gone to the
other wares was already spoken for. With the new rule all
those orders were zero. Across the sixteen islands every
good's opening orders and the records of the ten years of
warm-up agreed to the byte with the comparison in which
the bar had no household use.

Discovery lets the buyer ask. The seller may still have
nothing on the shelf. This is one decision for the whole
island. It does not wait for a particular town to learn
the method or take its first delivery. Purchases for
building and for use in other works are unchanged by this
rule.

## The game's golden hashes

The first era (`1750-1900`) holds when a good of a later year or idea is added: its `out_` column is
nought to 1900 and left out already, and its `price_` column, which is its anchor or its ceiling and a
price nothing is sold at, is left out while the good has not begun by the run's last year
(`blind_series` in `tests/golden_game.rs`, since this page). A good that begins in a year or with an
idea found before 1900 keeps its columns, as it should. So a builder who adds a real good after 1900
takes the hashes again for the second era alone, and says so: "1901-2050 economy, news and run.bin:
motor vehicles, a good of 1905". If the first era moves, the good acted before its time, and that is
a fault to find (the probe finds it), not a hash to take.

## The viewer

The Markets panel lists a good from the month it begins, and the map's price and made views step over
a good that has not begun by the year on the clock (`replay::begun`). A good of a year begins in its
January; one that comes with an idea begins, for the viewer, when any of it is first made, since the
record keeps the ideas' names and not the years they were found. The Making panel shows what a town
makes, which a good nobody makes is not part of.

## Measured

All with `--profile work`, on the shared machine.

- Main's content, the mended code against main's: islands 1 to 8 to 1900 under the game's rules,
  0 of 12,208 facts differ, seed for seed; the port's golden test and the game's hold.
- The whole proof (`cargo test --profile work -p isostate-core --test all -- new_good:: --ignored
  --nocapture --test-threads=1 --skip probe`, 493 seconds on the clock), every fact the sweep takes
  and every yearly mean of every series, bit for bit, the test goods' own aside:
  - eight test goods from 1750 (one opening at its ceiling, one like electricity, not carried and not
    kept), nothing making them, islands 1 to 8 to 2050 under the game's rules: 755,256 numbers,
    every one equal; under the port's: 231,080, every one equal;
  - a test good that comes with the idea of its one method, found from 1950, islands 1 to 8 to 1949
    under the game's rules: 496,336 numbers, every one equal.
- Six methods of a later good (50 methods to 56), islands 1 to 8 to 1949: 0 of 21,136 facts differ
  (33 differed in their last digit, the industry and mine shares, before the methods' sum was
  mended).
- A good of 1950 put in `data/game.toml` for one run of the game's golden test (and not kept): "in
  1750-1900, nothing; in 1901-2050, the economy's monthly series and the run file", the books and the
  news of the second era holding too.
- Speed: a sum over the goods of the start is the sum it was; nothing is slower (eight islands to
  2050 took 91 and 89 seconds with and without the three test goods, beside other work).

## What worries me

- **A good without `begins` still moves the century**, by both leaks. That is meant (a good of the
  start is part of 1750), but a builder who forgets the key gets a run that parts in 1764 and a first
  era that moves; the golden test says so. (Since 3 December only the typical good's leak is left:
  on 4 December island 2 parted at the end of 1849, a works' order for plant.)
- **The typical good never counts a later good**, even once it is made in every town. It is a
  measure of what is dear among the goods of the island the families know; a car will not weigh in
  it. Change it when a good after 1900 is meant to be among them, and take the hashes then.
- **A new method of a good of the start** is a method of the start: added after today's, it can move
  the works' share in its last digit as the methods pass a row of eight (a watched series, not the
  run). Give such a method's good `begins`, or leave it.
- **A sum that is negative nought.** A later term of nothing added to a sum of exactly -0.0 gives
  +0.0. No sum over the goods is ever that; noted for completeness.
