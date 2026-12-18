# Traffic: what each way carries

What each way between two squares carried each year, by cart, boat, rail and sea, kept for the record, the map and the facts; and which towns trade most with which.

## How it works

1. **The walk.** Each year `sim::update_roads` lays the year's carting on the paths the towns' searches found (each district's goods to its market along its town's tree, `transport::tree_traffic`; the trade between towns from seller to buyer, `transport::pair_traffic`) and wears the roads with it. Right after, `traffic::year` (traffic.rs, called from `sim::yearly`; not in the warm-up) walks the same trees with the same weights once more.
2. **Links.** Each step is added to the link it crosses: a square's way to its neighbour east, south, south-east or south-west (`traffic::SLOTS`; the other four are its neighbours' links). These are the slots the viewer's roads and the crossings' table use. A square cannot say which way through it a load went; a link can.
3. **Modes.** `haulage::step` says how each step went. A stretch by train or by canal is a jump between cells that need not be neighbours, followed square by square along the way's own links (`haulage::Rails::route`, `canals::Water::route`). Otherwise `traffic::step_mode`: rail if the edge is railed, sea if either square is water (a harbour or a landing too), boat if both are navigable river at the river's rate, else cart.
4. **What is kept** (`State::tf`): the weight over each link both ways (`goods`), the mode that carried most of it (`mode`), the weight that left each square (`through`), and a `TrafficYear` of sums for the facts: weight times squares by mode and of the trade alone, weight sent by districts and by trade, squares of each road level, railway and canal, and the haulage bands (weight-squares by a load's whole haul, under 20 km, 20 to 60, over 60; rail stretches by length; weight boarded at a town's own square and elsewhere).
5. **The record.** `traffic::layers` gives two layers a year: `way_goods`, a byte a link on a scale by ratio (`goods_byte`, `byte_goods`), and `way_mode`, two bits a link (`mode_of`: 0 cart, 1 boat, 2 rail, 3 sea). A live game hands over the same bytes (`LiveYear::traffic`).
6. **Routes** (`routes.rs`, `TrafficState::routes`): the walk keeps its steps. For each town, every step of its tree that carried anything in the year, from a square to the square before it toward the town, with the squares it went over: one link to a neighbour, or the railway's or the canal's own squares for a stretch by train or by boat. A year's log holds only the steps that are new or went another way; a step no longer walked stays in the book unwalked, and nothing starts below it. The record keeps the logs (`route_log`, `route_first`), and a live game hands each year's over (`LiveYear::routes`). On them any flow of the year can be laid again: a good's trade from the buyer's square up the seller's tree, a district's goods from their square up their town's. The viewer draws a good's routes so.
7. **Partners.** The trade between towns is not kept here: the books keep every flow ([accounts.md](accounts.md)), and `traffic::pairs` sums a year's flows a pair of towns at a time (worth at the seller's prices, weight, the three goods worth most). `traffic::year_pairs` gives a live game's year.

## Who reads it

The rule changes nothing in the month or the year it runs, but it is not read by nobody: the courses wear their ways by the record's cart weight, and order their search by each link's weight ([courses.md](courses.md)), and the courses price the trunk roads ([highways.md](highways.md)). The haulage bands are facts for [haulage.md](haulage.md). The viewer draws the Traffic view and the carters' rounds from the two layers and a town's card names its five largest partners.

## Its numbers

| name | value | what it does | where it comes from |
|---|---|---|---|
| `traffic.enabled` | on in the game, off by `Default` | keep the record | |
| `BYTE_LO`, `BYTE_HI` | 0, 9 | the byte's scale: one unit of weight to a thousand million, in 254 steps of 8.5 per cent | picked to hold the busiest link with room |
| `HAUL_BANDS` | 10, 30 squares | 20 km and 60 km | picked by hand |

## What must stay true

- **It only watches the month.** With the record on or off, every month and every year is played the same; the courses read it only at the year's end, after it is made. If a rule starts reading `st.tf`, say so here and on that rule's page.
- **One walk.** `through` is the same weight `update_roads` wore each square with; the two walks must see the same trees and the same weights, including the trains' squares between boarding and leaving, which `haulage::wear` lays the same way.
- **The routes are the walk.** The year's districts' goods and the books' trade between towns, laid again on the kept steps, are each link's `goods` to the byte's step (`tests/routes.rs`; the viewer holds the trade alone to the same on a recording, `routes::check`).
- **The byte.** `goods_byte` gives 0 below one unit and keeps a weight within its step; a link is held by one square and found from either end (`traffic.rs`, tests at the foot).
- **Maths.** The byte's scale goes through `isostate_globe::m` (`powf`, `log10`), so two machines write the same record.

## What is wrong with it

- **The test that the record changes nothing is gone**, and with it the only reader of `tf.through`: nothing now holds the rule to "only watches", nor the two walks to one.
- **People's journeys are not counted.** A second layer of townsfolk to the market and back is one more walk of the same trees, and would feed the tram, the car and the car park when they come.
- **A link keeps one mode**, the one that carried most; a road beside a railway that carries a little by cart shows as rail.
- **Partners are at the seller's prices**, so a pair's "both ways" adds two towns' money.

On the road: the map as layers ("Window", [ROADMAP.md](../ROADMAP.md), part 2) is where this view goes.
