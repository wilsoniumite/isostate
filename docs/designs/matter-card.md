# Matter's card: timber's wall, and the railway's ten works as a ruler

Written on 11 December 2026, for the first step of matter's route (`matter-route.md`): the wall for timber
piers that M1, the core's card, waits on (`matter-core.md`, "A migration path"), and the card's first
reading against history. Its numbers, a timber member's limits and the ten works with their working day,
were written with their sources into `crates/isostate-matter/data/timber.toml` and `data/works.toml` and
committed before any run that reads them. It is not a checked page: no one has yet read its sources again.

## Why

Matter's card priced an oak trestle at every height on its grid, ten kilometres included (`matter-core.md`,
"Faults it shows"). Brick has a wall, found by the solver where a prismatic column's own weight crushes its
foot. Timber had none: its piers were sized, never refused. And the card had never been set against a work
that was built.

## The wall

**Where a wall can come from.** A joint that passes a constant share of a stick's strength only lowers the
design strength: a tapered pier's weight grows as an exponential of its height and stays finite at every
height, so a share alone gives no wall. A wall needs a limit that does not grow with the member. Timber has
one: the stick. A leg taller than the longest stick to be had is spliced, and in tension a splice passes only
part of a stick's strength. A leg built of several sticks side by side passes its pull from stick to stick
only through bolts, which "lose a great part of their effect" as the timber shrinks (Tredgold, Art. 280); so a
leg's pull at a splice passes one stick's scarf. That is the mechanism built.

**Where the pull comes from.** The template's own lattice: legs spread a sixth of the height, the design wind
on the deck and a train 7 m deep and on the lattice a quarter solid. The windward leg is pulled by the wind's
moment over the spread, less half the deck's load over the span, which holds it down
(`templates::lattice_pull`). Past one stick, the leg stands only while that pull is within what one splice
of the largest stick holds (`Mat::splice_holds`): half the stick's design strength in tension, and its four
iron straps. A viaduct or a tower of timber past that height is not written: the wall is a refusal, not a
weight, so no row carries it (as the tapered pier's rows past 10¹² kg are not written).

**The sources** (each line of `data/timber.toml` gives its page and archive.org identifier):

| | value | source |
|---|---|---|
| the largest oak | 28 inches square (0.71 m), 40 feet long | Laslett, *Timber and Timber Trees* (1875), p. 103: American white oak, 25 to 40 feet, 12 to 28 inches in siding |
| the largest pine | 26 inches square (0.66 m), 40 feet long | Laslett (1875), p. 277: American yellow pine, 14 to 26 inches square, 18 to 40 feet; Tredgold (1853), p. 277: Weymouth pine "often more than 2 feet square and 30 feet in length" |
| the scarf's length | six depths of the stick | Silloway, *Text-book of Modern Carpentry* (1868), p. 93; within Tredgold's two to twelve (Art. 290) |
| the share a scarf passes in tension | a half | Tredgold, *Elementary Principles of Carpentry* (ed. 1853), Art. 283: a keyed scarf "not quite so great as half the strength of an entire piece" |
| the straps | four, half an inch by three inches | Silloway (1868), p. 93: a fourth to a half inch thick, two to three inches wide, four to a scarf |
| the bolts | four of five-eighths of an inch | Silloway (1868), p. 93 for their size; their number estimated |
| the straps' length, and their iron | as long as the scarf; wrought iron | estimated |

Every number the wall reads (the stick's side, the share, the straps' number and section) rests on a source;
the three estimated lines (the bolts' number, the straps' length, the iron) price the splices and do not move
the wall. Laslett's book is five years past the era asked for; Tredgold's 1853 edition gives no sizes for oak.

**Below the wall** every timber column, tapered pier, viaduct and tower taller than one stick pays for its
splices: the scarfs' overlap (a scarf six depths long wastes that length of a full section), the straps' and
bolts' iron as goods, and the hours to work both at the crate's own rates. The overlap and the iron weigh
without carrying, so a column's self-input grows with them. In compression a splice passes the load by
bearing (Tredgold, Arts. 288 and 296), so columns and tapered piers, which carry a tonne and no wind, get the
cost and no new wall.

**What it gives** (`cargo run --profile work -p isostate-matter --example core_card`):

| | oak, a deck of 20 m | oak, trusses of 200 m | pine, 20 m | pine, 200 m |
|---|---|---|---|---|
| a splice holds | 3.48 MN | | 1.97 MN | |
| the wall at Earth's gravity | 151 m | 178 m | 115 m | 149 m |
| the wall at half (`--set g=4.905`) | 138 m | one stick, 12 m | 97 m | one stick, 12 m |
| the tallest priced on the grid, Earth | 150 m | | 100 m | |
| the tallest priced on the grid, half | 100 m | | 70 m | |

The wall moves with gravity, the other way from brick's: the deck's weight holds the windward leg down, so in
a lighter world the wind wins sooner, and a long truss's leg is pulled up at once. The tallest timber trestle
built, the Erie's Portage viaduct of 1852 (Wikipedia, read 11 December 2026), stood on a gorge that its iron
successor of 1875 crosses at 73 m: below oak's wall and pine's, as a ruler should be.

Brick's and stone's walls are as they were, and `the_solver_finds_the_walls` holds unchanged.
`tests/card.rs` holds that no timber viaduct or tower row stands above its wall, and that no viaduct held to
timber has a price above it, at all six steps and at twice Earth's gravity.

## What the card chooses now

Hand-months of 208 hours a metre of viaduct, the card's cheapest, before the wall and after it (the
cheapest before was oak at every height to 1850):

| step | 20 m | 50 m | 100 m | 300 m | 1,000 m |
|---|---|---|---|---|---|
| 1750 before | 0.22 oak | 0.54 oak | 1.57 oak | 7.6 oak | 83 oak |
| 1750 after | 0.26 oak | 0.69 tool steel | 2.0 tool steel | 8.8 tool steel | 103 tool steel |
| 1850 before | 0.20 oak | 0.50 oak | 1.45 oak | 6.9 oak | 76 oak |
| 1850 after | 0.24 oak | 0.62 tool steel | 1.8 tool steel | 7.9 tool steel | 93 tool steel |
| 1900, both | 0.11 steel | 0.26 steel | 0.72 steel | 3.5 steel | 37 steel |

Once oak stops at its wall, and pays for its splices below it, the card does not turn to brick. It turns to a
trestle of tool steel (cementation steel, 1.2 per cent carbon), which matter prices in 1750 at little more
than oak. Brick costs 4 hand-months a metre at 20 m and 28 at 100 m, ten to twenty times the trestles. That
is matter's steel price before its rows are read against sources, not history, and it is the first thing
M1 should know: the wall takes oak off the tall viaducts, and what replaces it is only as true as matter's
steel of 1750.

The rest of the card moves little. A viaduct still beats a bank from 2 m (1750), 9 m (1850) and 7 m (1900);
a kilometre of tunnel still beats a rock cutting from 8, 7 and 41 m. The railway's courses settled to 1850
cost 2,282 to 4,817 hand-months a km against 2,268 to 4,395 before; those to 1900 and 2050 are unchanged.

Until 11 December the example printed the prices of 50, 100, 200, 700 and 2,000 m under 20, 50, 100, 300 and
1,000 m (it read a table that begins at 10 m by the indices of the whole grid). `matter-core.md`'s table of
the card (0.5, 1.5, 4.9, 31 and 236 in 1850) carries that slip; the true figures before the wall are the
"before" rows above.

## The ten works

The railway's price list (`docs/rules/rail-course.md`, "The price list") turned six tunnels and four viaducts
of 1835 to 1875 into hand-months a metre. Each is restated in `data/works.toml` with its source: Simms,
*Practical Tunnelling* (1844), for Blechingley (1,324 yards, Weald Clay) and Saltwood (954 yards, the Lower
Green Sand become quicksand); Wikipedia, read 11 December 2026, for the rest. The crate's rocks stand for
them so: soft ground dug and not blasted (Blechingley, Saltwood, Kilsby's quicksand) is clay; Woodhead's
Millstone Grit and Standedge's gritstone are sandstone; Blea Moor, whose rock no page read names, is
sandstone, estimated, since it is lined in part and granite is left unlined on the card. No work is in granite.

Each is priced at the year its work began, on the menu with inventions at `history::capability(year)`; at its
size (a viaduct at the height the list divides by, its greatest, or Lockwood's average of 37 m; a tunnel at its
length, a double bore of 60 m², or a single bore of 30 m² counted twice where the list counts it twice); and
read twice:

- **in its own material:** brick or stone piers on 20 m arches of the same (`principles::allowed_only` on the
  viaduct, and the arch held to the same material), a bore lined with brick;
- **at the card's cheapest,** with no restriction.

The card's hours become the list's hand-months by the working day of the hand whose wage the list used, 22
days a month: eight hours (a shift, three to the day, at Saltwood: Simms, p. 13) to ten (a London labourer's
summer day of 1836, sixty hours a week: Bowley, *Wages in the United Kingdom in the Nineteenth Century*, 1900,
p. 85) for the tunnels; 7.8 to 10 hours for the viaducts' builders' labourers (Bowley, p. 85, winter and
summer); 8 to 9.5 for Blea Moor's miners (Simms's shift; Bowley's coal miners of the 1880s, pp. 106-107, the
nearest read, estimated). No open source read gave a navvy's hours.

Card over list, the long day first (`core_card`, after the wall; before it the same to two places):

| work | year | own material | ratio | the cheapest | ratio |
|---|---|---|---|---|---|
| Blechingley tunnel | 1840 | brick lining | 0.26 to 0.33 | Portland concrete | 0.22 to 0.27 |
| Saltwood tunnel | 1842 | brick | 0.15 to 0.19 | concrete | 0.12 to 0.15 |
| Kilsby tunnel | 1835 | brick | 0.16 to 0.20 | concrete | 0.13 to 0.17 |
| Woodhead 1, twice | 1838 | brick | 0.52 to 0.64 | concrete | 0.45 to 0.57 |
| Standedge 1848, twice | 1846 | brick | 0.73 to 0.91 | concrete | 0.64 to 0.80 |
| Blea Moor tunnel (a floor) | 1872 | brick | 0.72 to 0.85 | concrete | 0.57 to 0.67 |
| Stockport viaduct | 1839 | brick | 0.71 to 0.91 | a tool-steel trestle | 0.01 |
| Ouse Valley viaduct | 1839 | brick | 0.84 to 1.07 | tool steel | 0.01 to 0.02 |
| Digswell viaduct | 1848 | brick | 0.45 to 0.56 | tool steel | 0.01 |
| Lockwood viaduct | 1846 | stone | 1.87 to 2.33 | tool steel | 0.01 to 0.02 |
| **the median** | | | **0.61 to 0.75** | | **0.13 to 0.16** |
| the range | | | 0.15 to 2.33 | | 0.01 to 0.80 |

This round's ruler asks for a median within 0.5 to 2 and none outside 0.33 to 3. In its own material the card
meets the median at both ends of the day, with three works outside the wider band at the long day and two at
the short (Saltwood and Kilsby, the quicksand tunnels, and Blechingley at the long day). At its cheapest it
meets neither: seven of ten outside. The viaducts' decks were 20 m arches of their own brick or stone; at the
cheapest, the trestle carries cast-iron arches.

So the reading decides the verdict, as was feared. In each work's own material the card is in history's range
for the tunnels of hard rock and for the brick viaducts, a third to a fifth of history in soft ground, where
the quicksand's pumping and timbering are not on the card, and a little dear for Lockwood's dressed stone. At
the cheapest, a tunnel is lined with Portland concrete rather than the brick the works used, and a viaduct is
a trestle at a hundredth of a brick one (oak before the wall, tool steel after it, at these heights). The wall does not touch these works: they stand 29 to 37 m
tall, far below it.

Every ratio here rests on matter's rows, which no one has yet read against their sources (that is
matter-sources-apply's work), and on a working day the sources give only at its ends.

## What it means for M1

- The wall stands where M1 asked for it: no timber viaduct is priced over 151 m at Earth's gravity; above
  that the card offers brick, stone, iron and steel only.
- The card the finder would read prices a tall viaduct as a steel trestle from 1750. Before M1 reads it, the
  cheapest reading should be read again with matter's steel and timber prices mended (matter-mended re-runs
  this section with every mend on); this page's own-material reading, within the ruler, is the one that says
  the templates' quantities are sound.
- A finder that prices a viaduct by its own material, chosen by year and region as the viewer draws it, would
  meet the ruler today; one that takes the cheapest would build trestles.
