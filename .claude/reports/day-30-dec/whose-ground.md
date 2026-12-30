# Whose ground? Four faults found in Stella's game on 30 December 2026

She asked why there is a giant pit in the middle of Laurelwood, and why works stand on the railway that she laid in 1874. Both led to the same thing: what the ground book says of a yard was not what stood there. Each was looked for in her game and in a country that has only lived by the newest rules (planet 1, 1836), so none of them is a leftover of an old version.

| What was seen | Why | Mended in |
|---|---|---|
| Works and houses on the railway, older ones and newer ones | A line laid by hand got an empty list of what stands in its way. The walls stayed, a stretch of 1,200 m with one wall in it is refused whole, so 5.8 km through the town were never the line's own | `building/src/begin.rs by_hand`, `ground.rs pay_for_ground, chunks` |
| 900 empty yards, 640 hectares, in 1836; 2,800 and 1,800 hectares in her 1944 | A works remembers one yard. A second one, bought when it grew, was never given back when it died, and passed to the firm and then to the council | `works/src/ending.rs fold` |
| 168 fenced pits, 920 hectares, where no family digs any more; 457 and 3,800 hectares in hers | Nothing ever took such a fence down | `works/src/commons.rs fence_commons` |
| A gasworks of 10,600 tonnes on 30 square metres, 3.5 km away; 317 works with less than a quarter of the ground that they need | A works that could not spread found a plot elsewhere, and its yard was entered as moved there. And old walls were taken for new plants without asking whether there is a yard | `building/src/begin.rs lay_out`, `works/src/hear.rs built`, `works/src/refit.rs` |

The giant pit itself is none of these: families still dig limestone there. They reckoned with the cart and the hours and never with the ground; now they do (`commons.rs ground_for_a_tonne, ground_is_too_dear`), but at today's rents the stone is still worth more than the ground.

How it was looked for: `scratch/probes/pits.patch` (in `D:/WS/isostate-work`), and `probes/pits.py`, `sites.py`, `room.py`.

One thing learnt on the way: a first guess, that a line loses its ground when it is divided, was wrong and cost nothing because the count was made before the mend.
