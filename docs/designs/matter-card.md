# Matter's card: timber's wall, and the railway's ten works as a ruler

Matter's card of structures prices a column, a pier, a viaduct, a tower or a tunnel of any material at any height on its grid, at a step's know-how and prices (`crates/isostate-matter/src/templates.rs`). This page is two things that card needed: a wall for timber, and a reading of the card against ten works that were built. Both are built and held by `crates/isostate-matter/tests/card.rs`. The game's railway does not read the card: it prices tunnels and viaducts from its own list of the same ten works ([rules/rail-course.md](../rules/rail-course.md), "The price list").

## Why

The card priced an oak trestle at every height on its grid, ten kilometres included. Brick has a wall, found by the solver where a column's own weight crushes its foot (`tests/principles.rs`, `the_solver_finds_the_walls`). Timber had none: its piers were sized, never refused. And the card had never been set against a work that was built.

## Timber's wall

**Where a wall can come from.** A joint that passes a constant share of a stick's strength only lowers the design strength: a tapered pier's weight grows as an exponential of its height and stays finite at every height, so a share alone gives no wall. A wall needs a limit that does not grow with the member. Timber has one: the stick. A leg taller than the longest stick to be had is spliced, and in tension a splice passes only part of a stick's strength. A leg built of several sticks side by side passes its pull from stick to stick only through bolts, which "lose a great part of their effect" as the timber shrinks (Tredgold, *Elementary Principles of Carpentry*, ed. 1853, Art. 280); so a leg's pull at a splice passes one stick's scarf.

**Where the pull comes from.** The viaduct's own lattice: legs spread a sixth of the height, the design wind on the deck, on a train and on the lattice. The windward leg is pulled by the wind's moment over the spread, less half the deck's load over the span, which holds it down (`templates::lattice_pull`). Past one stick the leg stands only while that pull is within what one splice of the largest stick holds (`Mat::splice_holds`, `Mat::leg_stands`): a share of the stick's design strength in tension, and its iron straps. A viaduct or a tower of timber past that height is not written. The wall is a refusal, not a weight, so no row carries it.

**Below the wall** every timber column, tapered pier, viaduct and tower taller than one stick pays for its splices (`templates::spliced`): the scarfs' overlap, the straps' and bolts' iron as goods, and the hours to work both. The overlap and the iron weigh without carrying, so a member's self-input grows with them. In compression a splice passes the load by bearing (Tredgold, Arts. 288 and 296), so columns and tapered piers get the cost and no wall.

**Its numbers** are in `crates/isostate-matter/data/timber.toml`, read once by `materials::timber`, each with its source on the line above it: the largest oak and pine to be had (Laslett, *Timber and Timber Trees*, 1875), the scarf's length and its straps and bolts (Silloway, *Text-book of Modern Carpentry*, 1868), and the share a scarf passes in tension (Tredgold, Art. 283). Every number the wall reads rests on a source; the lines marked estimated (the bolts' number, the straps' length, their iron) price the splices and do not move the wall.

**The wall moves with gravity, the other way from brick's.** The deck's weight holds the windward leg down, so in a lighter world the wind wins sooner, and a long truss's leg is pulled up at once. When it was built the wall stood near 150 m for oak and 115 m for pine at Earth's gravity, under a 20 m deck. The tallest timber trestle built, the Erie's Portage viaduct of 1852, stood on a gorge its iron successor of 1875 crosses at 73 m (Wikipedia, read 11 December 2026): below both walls, as a ruler should be.

The test `no_timber_stands_above_its_wall` holds that no timber viaduct or tower row stands above its wall and that no viaduct held to timber has a price above it, at every step and at twice Earth's gravity.

## What the card chooses now

Once oak stops at its wall and pays for its splices below it, the card's cheapest viaduct does not turn to brick. It turns to a trestle of tool steel (cementation steel), which matter priced in 1750 at little more than oak; brick costs ten to twenty times the trestles. That is matter's steel price before its rows were read against their sources, not history. What must stay true: the wall takes oak off the tall viaducts, and what replaces it is only as true as matter's steel of 1750. A finder that takes the card's cheapest would build steel trestles from 1750.

## The ten works

The railway's price list turned six tunnels and four viaducts of 1835 to 1875 into hand-months a metre. Each is restated in `crates/isostate-matter/data/works.toml` with its source (Simms, *Practical Tunnelling*, 1844, for Blechingley and Saltwood; Wikipedia, read 11 December 2026, for the rest) and with the working day that turns the card's hours into the list's hand-months, at the two ends the sources give (Simms's shift; Bowley, *Wages in the United Kingdom in the Nineteenth Century*, 1900). It is a ruler for the card, never a source of a rate matter uses. No open source read gave a navvy's hours.

The crate's rocks stand for the works' ground: soft ground dug and not blasted (Blechingley, Saltwood, Kilsby's quicksand) is clay; Woodhead's Millstone Grit and Standedge's gritstone are sandstone; Blea Moor, whose rock no page read names, is sandstone, estimated. No work is in granite, which the card leaves unlined.

Each work is priced at the year its work began, on the menu with inventions at `history::capability`, at its size, and read twice:

- **in its own material:** brick or stone piers on arches of the same (`principles::allowed_only`), a bore lined with brick;
- **at the card's cheapest,** with no restriction.

The test `the_ten_works_have_a_price_in_their_own_material` holds that each has a price in its own material.

**The verdict of 11 December.** The ruler asks for a median of card over list within 0.5 to 2 and none outside 0.33 to 3. In its own material the card met the median at both ends of the day: in history's range for the tunnels in hard rock and the brick viaducts, a third to a fifth of history in soft ground (the quicksand's pumping and timbering are not on the card), and a little dear for Lockwood's dressed stone. At its cheapest it met neither: a tunnel lined with Portland concrete rather than brick, and a viaduct a steel trestle at a hundredth of a brick one. So the reading decides the verdict. The works stand 29 to 37 m tall, far below timber's wall, which does not touch them.

Every ratio rests on matter's rows and on a working day the sources give only at its ends. Read it again after matter's steel and timber prices have been read against their sources ([matter-sources.md](matter-sources.md)).

## What is left

- The card in the core. The railway's tunnels and viaducts are priced from the list, and the core uses nothing of matter's crate. Nothing on the road asks for the card there yet. If it comes, the finder should price a structure in the material its year and region would use, which meets the ruler today; one that takes the cheapest would build trestles.
- The example that printed the card and its readings (`core_card`) is gone; the two tests above are what holds the wall and the ten works now.
