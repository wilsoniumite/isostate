# How long food keeps is worked out from what it is and what it lies in (keeping-food) — NOT STARTED; takes the place of the third part of fruit.md

STELLA, 28 December 2026, after asking for jam: "I thought the matter system functioned with properties? Inventing canning is just inventing a certain airtight can recipe, but you have non airtight storage methods, and then ofc jam could be combined with any of those no?" She is right. For metals, kilns, walls and fuels the matter system asks for properties (design page 6: any that has what is asked can be used). For food it does not: every good has a given `half_spoiled_days`, and drying, salting and canning are recipes written by hand, each into a good of its own.
THE ONE RULE (from memory, look it up; food science calls them hurdles): how fast a food goes bad follows from
- the water in it that is free for mould and germs to use, which drying takes away and salt and sugar bind;
- how sour it is (vinegar, lactic acid, fruit against meat) and what spirit there is in it;
- how warm it lies (cellar, winter, ice house, cold store, refrigerator);
- whether air comes to it;
- whether what lived in it was killed by heat AND nothing new can get in.
A way of keeping changes the first two (dry, salt, smoke, sugar, vinegar, ferment, boil down), a VESSEL gives the last three (heap, sack, crock with a cloth, barrel, jar under wax or fat, corked bottle, tin) and a place gives the warmth. Jam in a crock keeps for months, the same jam under wax a year, sealed hot for years; fruit in a bottle without sugar keeps only if it was heated closed. So canning is no recipe but a vessel that shuts (bottle and cork, tin and solder) and the discovery that one heats it shut (Appert, about 1809).
WHAT IT MUST NOT DO: make a good of each pair of food and vessel. Matter works everything out ONCE before a game begins, as with ores and kilns: it tries the pairs, keeps for each food the few that are worth it for somebody (cheapest for some months, cheapest for years), and hands the economy a handful of goods with the days they keep, their weight and what goes into them. Few goods more than now, fewer recipes by hand, no slower day.
LOOK AT: crates/matter (property.rs, spine), facts/goods/food.toml, people/putting_by.rs and cures, books/stock.rs (spoil), who chooses where a thing lies; ice houses, cold stores, refrigerated ships and home refrigerators, which would be the same rule with another warmth.
BEGIN with fruit, vegetables and meat; milk, eggs, fish and corn after. Hold the days that come out against the given ones and against sources before anything else changes.

# And what nobody will pay for goes to the beasts

STELLA, a few minutes later: "similarly for pigs, if it's edible and unsellable, maybe it becomes feed?" Yes, and as one rule and not a rule for pigs: whatever a beast can eat goes into the trough as soon as it is worth more there than on the stall, by what a tonne of it feeds. Windfalls, sour milk and whey, old bread, peelings, spent grain, mouldy corn. In a hungry year people outbid the pigs by themselves, and nobody has to forbid anything.
It meets the first rule: a food that is half spoiled is where dinner ends and feed begins, so what rots of it today for nothing (`books/stock.rs`, `spoil`) is what the trough gets, less what is lost.
LOOK FIRST at what counts as feed now (`fields/lay.rs`, the list of corn for beasts; `fields/feed.rs`, `last_of_it`, `without_corn`; `cattle_feed`), who keeps pigs (households with scraps, farms, breweries, dairies) and whether a household's scraps can reach its pig at all. The table should come from the energy and water in each food and not from a new list by hand. Corn for beasts was once priced by the cheapest bran in town and seventy thousand pigs ate wheat beside starving people (`last_of_it` says so): price each kind only as far as there is any.
MEASURE: what rots, by food; pigs and what they cost; meat, lard; hungry in the worst year; dung.
