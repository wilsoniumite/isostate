# What a new line promises in tolls, and what it takes (30 December 2026)

Asked because 0.18.19 lets countries lay railways again, and one of the first promised 159,000 pounds a year.

**Counted** in Stella's game (1750 to 1944), every line between two towns, or to a works, that somebody opened for its tolls, with at least five years behind it (`python tools/lines_promise.py` in the folder of a game that was opened with `iso-run opened . --record --out out`):

| Kind | Lines | Promised a year | They cost | Taken a year, mean of the first five | Of its promise the middle line took | Had their cost back in ten years |
|---|---|---|---|---|---|---|
| pipelines | 35 | 8.46 million | 2.09 million | 0.44 million | 0.5 % (best year 2.5 %) | 12 |
| all others | 9 | 0.63 million | 1.80 million | 0.004 million | under 1 % | 0 |

It is a lower bound: where a line was divided later (a new gate, a junction) only the part with its old number is counted.

One pipeline of 63 km promised 3.9 million a year in 1908, when all that the country made in a year came to some 20 million.

**Railways** in a copy of the same country, 1919 to 1926 with 0.18.21: lines that had promised some 675,000 pounds a year took about 50,000. They carried what was hoped (535 tonnes a day from Frostwells), but for a quarter of the toll, because lorries on paved roads had made carting ten times cheaper in the same years: 3.36 pounds for a tonne from Weatherworth to Laurelwood in 1919, 28 pence for a like way in 1929. That is no fault.

**Where the mad promises come from**, as far as it was read (`building/src/traffic.rs Loads::between, takings`): what nobody has in a town because it comes by a line alone counts with all that was asked for in vain in a month, times twelve, at what the keenest offered. It is what somebody without any crude oil would give for the first tonne, and it is taken for what thousands of tonnes would fetch year after year. The day the pipe is open the gap closes.

**For the review.** This is the third time that the same thing is found: founders promise themselves their outlay back in a year and take a tenth (`what-founders-promise.md`); a refinery counted on by-products at the price of today (`whose-ground.md`, at the end); and lines count on a gap that they close themselves. All three ask "what would it fetch if I came with so much of it?", each in its own way: works by `Buyers::left`, by-products not at all until today, lines by `Loads::at` with `vain`. One place for that question would be the first of the *shared questions*.
