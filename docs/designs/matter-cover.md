# A tunnel's cost at its cover: the rock's heat and weight, and shafts only as deep as the era can sink them

Written on 14 December 2026, one of the pieces of matter's route (`matter-route.md`), added once the railway's
course was turned on in the game. It is on M1's path: M1 will bring matter's card of structures into the core in
place of the price list, and the card had no term for the depth of rock over a tunnel. It serves the round's
first question (is matter true where labour lives, by era: here the tunnel miner's) and its fourth (what the core
must gain to take matter's content: a card with cover).

**Not asleep.** Like matter-draught, the piece has no switch: it moves matter's numbers with every switch off,
as the route allows. The game reads nothing of matter's yet, so nothing in the game moves.

The two ways machines come are the matter session's decision of 11 December, which the designer may overrule.
Under them, cooling is bought as work, from fans or refrigerating plant, by price, and the miner's hours at a hot
face are a person's time.

## In short

- **What was missing.** Matter's tunnels hoisted their spoil up shafts "from 200 m below the ridge" whatever
  the ridge, so a tunnel under 2.8 km of rock cost what one under 200 m did. The game's price list at least has
  Simms's working shafts: 20.9 hand-months a metre and 0.0111 more for each metre of cover
  (`docs/rules/rail-course.md`, "The price list"). The railway's course drives tunnels under 1,709 m of rock on a
  line settled in 1850, 2,415 to 2,843 m in 1900 and 2050, and 4,203 to 5,408 m before its bank.
- **What is new.** `tunnel:<rock>:<bore>:<len>:<cover>`, at covers of 50, 200, 500, 700, 1,000, 2,000, 3,000
  and 5,000 m, beside the tunnels that were there, which stand for shafts from 200 m and are kept as written.
  Each is driven **by shafts** sunk to the cover, one at each kilometre, or **from the portals**, two faces only.
  Each pays for the rock's **heat** (cooled by air and water, by refrigerating plant from the key
  `refrigeration`, or paid in a hot face's slower hours) and the rock's **weight** (a ring thick enough to carry
  what the rock cannot). Shaft rows need a shaft as deep as the cover, so under `p.era.reach` the era decides.
- **What it says** (a metre of tunnel 60 m2 and 5 km long, every switch off, `examples/cover.rs`):
  - **Heat is a small part of the price.** Matter's work is cheap: a steam engine's megajoule costs a few
    thousandths of an hour. Cooling a granite heading under 3,000 m of rock, where the rock is at 90 C, is 16 per
    cent of its price in 1900 and 5 per cent in 1850. The heat would cost much more if it slowed the work, and it
    does not here: cooling is always cheaper than the slower hours where both are possible (see below).
  - **Weight is the wall.** A ring must hold the rock where its weight passes half its strength (Tresca's rule
    for a round bore). Granite, whose strength is above 200 MPa, needs no ring to 3,900 m and no ring can hold it
    by 5,000 m. Sandstone at a round 50 MPa needs a ring from about 1,000 m and no ring of masonry or concrete can
    carry it at 2,000 m. Clay needs its ring at once and has no way past 200 m. **So at the game's deepest covers
    only granite has a price.**
  - **Shafts lose to the portals from a few hundred metres**, by price alone: in sandstone from 200 m in 1850 and
    from 500 m in 1900. The interest on the years of building moves that line deeper (below).

## Where the spoil's haul draws its work, and what that moved

The spoil hauled along the heading moves, so it now takes the mover of its way, as matter-draught placed earth
moved. Each way's mover is a line of `data/cover.toml`, with its source:

- dug by hand, dug in a shield and blasted: **draught**. Prelini (*Tunneling*, 1912): "animal power is
  generally employed in short tunnels and in the advance headings"; in East Boston the spoil under the shield
  was carried away by hand in small cars. Long tunnels used small steam, compressed-air and electric locomotives,
  which one mover for each way leaves out; the haul is a small part of a tunnel's price either way.
- bored by machine: **work**, power at a shaft. A tunnelling machine's spoil goes back on conveyors (Wikipedia,
  "Tunnel boring machine"), a belt whose motor stands, as the lift onto a bank does.

The hoisting up the shafts and the air blown in stand, and keep `work`. With every switch off this moved the
tunnels' prices and nothing else (every good's price at every step compared, `--dump`; the menu's 2,265 goods
and 21,542 rows unchanged). A metre of sandstone tunnel 60 m2 and 5 km long went from 9.47 to 9.54 hand-months
in 1750, 8.09 to 8.15 in 1850, 4.49 to 4.52 in 1900, 2.83 to 2.85 in 1950, and stayed at 2.55 in 2000 (the
machine's conveyor). The railway's courses on the card (`examples/core_card.rs`) moved from 2,243 to 2,259
hand-months a kilometre at the low end in 1850.

## How a tunnel's cost grows with its cover

The physics is in `src/cover.rs`, each function short with its form and source; the figures are
`data/cover.toml`'s, each with its source or marked as an estimate.

- **The rock's heat.** The rock warms by the **geothermal gradient**, a new field of the world
  (`World.geothermal_k_km`, 25 K a km on Earth, the low end of Wikipedia's 25 to 30), from the world's surface
  temperature (15 C). So it is 40 C under 1,000 m and 90 C under 3,000 m. A mountain's colder top is left out,
  so under high mountains this is warmer than the rock is: the Simplon's rock, under 2,150 m, was measured at up
  to 56 C, and the card says 69.
- **How hot a man can work.** The heading's air is taken as saturated. Above 35 C wet bulb the body gains heat
  from the air and no one can work at all (Sherwood and Huber 2010): a wall, as the column's crushed foot is.
  Heavy work goes at full pace to 27.5 C (Vecellio et al. 2022 found the limit 5 to 10 C below the wall). In
  between, the share of an hour worked falls in a straight line (an estimate), so the face's hours rise.
- **The heat to take away.** A metre of heading open for some years gives up the heat of a ring of rock as deep
  as a cooled slab's, 2 sqrt(alpha t / pi), cooled from the rock's temperature to the workable one; each metre
  stands open half the years of driving. Under 3,000 m of granite in 1900, with 3.6 years of driving, that is
  about 76 gigajoules a metre.
- **Cooling by air and water.** Air from the surface takes up heat as it warms to the workable limit, and the
  fan pushes it along pipes against their friction (Darcy's rule, with a stated pipe and speed). Both terms read
  the world's air density. Air sent down a shaft warms by g / c_p, 9.8 K a km, as it is squeezed: from about
  1,300 m down, air from a shaft arrives too warm to cool anything, and only the portals' air can. Gravity
  enters here.
- **Cooling by refrigerating plant**, from the key `refrigeration` (matter's 1873, the 1900 step on): the work is
  the heat over a coefficient of 7.0, three tenths of the ideal between water chilled 10 K below the workable
  limit and a condenser 15 K above the surface's air (an estimate, as is the share).
- **The hours' rise**, where no cooling is bought: the face's hours (the row's own, and the drilling's or the
  digging's) over the share of the hour worked. On Earth's grid only 700 m lies between the workable limit and
  the wall: there the cooled row beats the hot one in every rock and year (sandstone in 1850 8.5 against 10.3
  hand-months; granite in 1900 0.69 against 1.4). From 1,000 m the rock is past the wall, so a heading is cooled
  or not driven.
- **The weight.** The rock presses with rho g times the cover: 25.5 MPa under 1,000 m, 76.5 under 3,000 m. A
  round bore stays whole while the vertical stress is within half the rock's unconfined strength; above that a
  ring gives the rest, and Lame's thick ring, at the lining's design strength in compression, gives its thickness.
  Where the design strength is no more than twice the pressure, no ring can: no row. In clay and sandstone the
  ring is never thinner than the old tunnels' half metre. Rock bolts and rings that yield, which let real tunnels
  through squeezing ground at far less, are left out: this overstates the wall in sandstone and clay.
- **Shafts.** One at each kilometre, 20 m2, sunk to the cover in the rock's own way at a third of the heading's
  pace (an estimate); their spoil hoisted from half their depth, and the heading's from the cover. Under the
  era's reach a shaft row needs a shaft that deep.

## The table, 1850 and 1900, sandstone and granite

A metre of tunnel 60 m2 and 5 km long, hand-months, every switch off; the price list's term beside it. "None"
where no ring can hold the rock.

| cover | sandstone 1850 | sandstone 1900 | granite 1850 | granite 1900 | granite 2000 | the list |
|---|---|---|---|---|---|---|
| 200 m | 8.46 | 4.74 | 6.58 | 0.68 | 0.24 | 23.1 |
| 1,000 m | 8.53 | 4.78 | 6.65 | 0.71 | 0.25 | 32.0 |
| 2,000 m | none | none | 6.80 | 0.76 | 0.26 | 43.1 |
| 3,000 m | none | none | 6.94 | 0.81 | 0.27 | 54.2 |
| 5,000 m | none | none | none | none | none | 76.4 |

The cheapest way: in 1850 blasted with hand drills, from the portals from 200 m, cooled by air and water from
700 m; in 1900 blasted with machine drills from the portals and cooled by refrigerating plant from 700 m; in
2000 bored by machine from the portals. The whole table, the clay, 1950, the shares and the years are in
`examples/cover.rs`'s output.

The card stays far below the list at every cover, as matter's tunnels were before this piece (the list's
granite and sandstone are Victorian tunnels priced from their accounts; matter's granite is unlined, and its
work is cheap). The cover term is not where the two part.

**With the era's reach on** the table is the same to the digit: where shafts are cheapest (200 m and shallower)
every era can sink them, and below that the portals win anyway.

## The years of building and the interest

A row's years of building are kept in a side table read back from its name (`cover::rows`; `Row` is left alone)
and reported, not charged: interest on plant is matter-plant's pass, and wiring a work's time into it comes later.
The interest is on half the cost laid out on average over those years, compounded.

- From the portals a 5 km heading driven with hand drills at Prelini's Mont Cenis pace (0.66 m a day at a face)
  takes **10.4 years**: interest **35 per cent** of the cost at 6 per cent, 80 at 12. With machine drills (1.89
  m a day) 3.6 years, 11 and 23 per cent. By machine bore (20 m a day, an estimate) 0.3 years.
- By shafts the heading's faces are many, so the years are mostly the sinking: 2.7 years under 50 m and 4.6
  under 200 m with hand drills, 8 and 14 per cent at 6.
- **The interest changes which way is cheapest.** With the interest at 6 per cent added, shafts beat the portals
  in sandstone to 500 m in 1850 (11.3 against 11.4 hand-months) and in 1900 (5.2 against 5.3), where by price
  alone the portals won from 200 m and 500 m. In granite in 1850 shafts win with interest to 200 m. Once the
  interest is charged, the card should carry it: a deep tunnel's shafts are dear, and its portals are slow.

## The game's deepest covers, and what this means for M1 and the railway's search

| | clay | sandstone | granite | the list |
|---|---|---|---|---|
| 1,709 m, a line settled in 1850 | none | none | 6.8 | 39.9 |
| 2,843 m in 1900 | none | none | 0.8 | 52.5 |
| 2,843 m in 2050 (the card's 2000) | none | none | 0.3 | 52.5 |

- **M1 must read the rock.** The card's default tunnel (`core_card.rs` reads sandstone) has no price under the
  game's deepest covers. Rock under 1.7 km of mountain is in practice hard crystalline rock, so a tunnel's rock
  should come from the ground the way crosses, not one default; until the ground says, granite is the honest
  reading for covers past about 1,000 m. Under granite the card's cover term is small: from 0.68 hand-months a
  metre under 200 m to 0.81 under 3,000 m in 1900, about a fifth more, against the list's 23.1 to 54.2, more
  than double.
- **The railway's search.** On matter's card a deep tunnel is little dearer than a shallow one until the rock's
  weight stops it, so a search that prices working the bank will push more of a line into tunnel, and the card
  will not push back on cover the way the list does until a wall. The years of building, once charged, will.
- **Gravity.** At half Earth's gravity granite has a price under 5,000 m (0.9 hand-months in 1900) and sandstone
  under 2,000 m; at double, granite needs a thick ring under 2,000 m (12.7) and has no way under 3,000 m.

## Rulers

History's deep tunnels, from their Wikipedia pages, set beside the card; none gave a figure to `cover.toml`.

- **The Simplon** (1898 to 1905, 19.8 km, 2,150 m of cover, rock measured to 56 C): the card in 1900, 20 km of
  granite, 1.1 hand-months a metre, the rock at 69 C, 14.5 years from the portals with machine drills, against
  its 7.5. The card's drills are Mont Cenis's of the 1860s; the Simplon's were faster. Missed for a cause one can
  name.
- **The first Gotthard** (1872 to 1880 to the breakthrough, 15 km; its page gives no cover, so the card is read
  at 1,000 m as a stand-in): 8 years against the card's 5.1, by shafts. The real tunnel was driven from its two
  portals, which at the card's machine-drill pace would take 10.9 years for its 15 km; the ruler sits between.
- **The Gotthard base tunnel** (1999 to 2011, 57 km, 2,450 m of cover, 46 C inside the mountain unventilated):
  the card in 2000, at its longest, 20 km, 0.3 hand-months a metre and 1.4 years by machine bore, against its 11.4
  years. The card's machine pace (a fifth of a best week) is far faster than an average through mixed Alpine rock.

## Deep mines

Deep mines feel the same heat and weight, and are matter-depth's; nothing there is touched. The same functions
would give a mine's level under 3,000 m rock at 90 C, air from its shaft arriving at 44 C, too warm to cool,
so refrigerating plant or no work; and in granite no ring needed to about 3,900 m. That a mine can work below
about 1,300 m only with refrigerating plant (or air from elsewhere) is the physics the mines' reach rests on.

## What rests on estimates and unread rows

- **Estimates** (`data/cover.toml`, marked `estimated` with why): sandstone's strength (50 MPa, inside Alomari
  et al.'s 2 to 243), clay's (twice the crate's own cohesion), the straight line of the hours' rise, the pipe's
  friction, size and speed and the fan's efficiency, the plant's share of the ideal and its temperatures, the
  machine bore's pace, the shafts' sinking pace, the specific heat of sandstone and the conductivity of clay,
  and the least ring of half a metre (the crate's own). Of the 28 figures, 15 rest on estimates; the four
  hauls are each read from a source. The weight's wall in sandstone, which decides that sandstone has no
  price at the game's covers, rests on the 50 MPa estimate and on leaving out bolts and yielding rings.
- **Unread rows** (`data/materials.toml`'s `read` marks) that the rings use: ashlar, brickwork in cement and
  reinforced concrete are marked unchecked for their crushing strength, which sets how thick a ring is and where
  no ring can. Concrete and brickwork in lime were read and confirmed.
- **Not opened:** the first refrigerating plant in a mine (Morro Velho, 1919) came up in a search and was not
  opened, so the key's year is matter's own (1873); Drinker's *Tunneling* (1878) was not reached.
