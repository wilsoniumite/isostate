# What real sources say

Twelve subjects, read on 23 December 2026 and each checked by a second reader who opened the sources
again: some 620 figures, each marked with what was seen and what was not. Nearly all of it is England's
or north-west Europe's. Pages written by Claude; figures marked "not checked" are to be opened before
anybody rests on them.

[Holdings](holdings.md) · [moving](moving.md) · [children](children.md) · [weather](weather.md) ·
[markets](markets.md) · [deaths](deaths.md) · [ideas](ideas.md) · [banks](banks.md) · [herds](herds.md) ·
[ways](ways.md) · [houses](houses.md) · [spending](spending.md) · [goods on trust](trust.md) · [settlers](settlers.md) (25 December, not checked) · [dress](dress.md) (28 December, checked in part)

## Two lists, and they are not for the same day

**Numbers wait for tuning.** Where a page gives a better number for a rule that stands, it is put in
when that rule is worked on, with its source, or at tuning. Nobody goes through the pages to turn knobs.

**Rules that ask the wrong question are mended now.** They are missing pieces and not figures. The
table says which, and who takes them up (names of briefs; those that are done are in `archive/briefs-to-0.17.md`).

| Rule today | What the sources say | Brief |
|---|---|---|
| The profit of a town's farms goes to all who live on the land, by heads | About three in four on the land in south-east England had no part of a farm. Profit to those who hold, wages to those who work | `own_ground` |
| An open common is crowded by everybody's beasts | Rights by cottage and holding, with a fixed number of beasts; only the waste, 4 in 100 of the land, was open to all | `own_ground` |
| Clearing asks the same hours for forest and grass, and has two prices in two crates | Twentyfold apart; forest in two parts, the stumps seven to twelve years later; grass asks for a team and a fence. A family needs food for a year | `own_ground` |
| Weather can only take away: there are no good years; districts are too unlike one another; every crop fears the same weather | Good years as well as bad; whole regions fail together; each crop has its own months and its own side | `harvests`, in: `iso-run harvests` holds it against the page |
| Seed is a share of the last harvest | A fixed amount for each hectare. A family can eat its seed, and then one failure breeds the next | `harvests`, in |
| All nitrogen of dung is there at once; every dairy calf is reared; better breeds give more of everything alike | A slow store that builds up over decades; most calves are killed young; milk, wool and meat were bred apart. Boats catch a third of what the game lets them | `harvests` and land and herds, in: `iso-run harvests --dung` |
| No marriage: one wish moves all women's births at once | Before 1880 births moved by who married and when; after it by how many children couples wanted | `lives` |
| Hunger and fever do not know each other | Most who die in a famine die of fever, the small and the old first | `lives` |
| The hungry are asked for no passage money, sail or stay, and nobody ever goes home | The passage cost half a year's pay, so the poorest could not go; many took to the roads towards towns; two in five came back | `lives` |
| Smoking never raises deaths, coal smoke is nowhere, clean water and drains are averaged | Smoke took a third of the towns' extra dead in the 1850s; water and drains work together or hardly at all | `lives` |
| Beyond the bare least a poor household spends nothing more on food | Poor families put about half of each further shilling into better food | `households`, in |
| The working year is one number, cut only by laws on the day | It changed by days: Mondays and holy days, then holidays and the short week | `households`, in |
| Hours that pipes and machines give back are free hours | They went into cleaner homes and better meals first, and so into health | `households`, in |
| Once a town knows an idea, everybody uses it | Knowing and using are decades apart; the gain and the size of the user decide; much stops short of everybody | `taking_up`, built (TREATIES 100, 101) |
| Owners of a bank lose only what they put in; a failed bank is settled in a day; banks lend coin only; no cap on interest | Owners answered with all they had until a law said otherwise; winding up took years; country banks lent their own notes; 5 in 100 was the most the law allowed | `money`, built (TREATIES 105 to 110) |
| Every ask creeps a little each market day, by one set of weights | Raw goods do. Shops and works post a price and hold it until it is a tenth off | `money`, built (TREATIES 103, 104) |
| A promoter knows the true cost of a line; companies count tolls only | Lines cost 1.4 to 2 times what was thought; whoever lived along a road paid for it to be cheaper to cart | `true_bills`, in on 24 December |
| Getting about is a want for kilometres | It is a want for hours out of the house; faster carriers turn it into distance | `true_bills`, in on 24 December |
| Houses last a stated number of years | A kept house has no such year. Each year: is it worth mending? In shrinking towns they stand half empty for generations and then go in a wave | `losses` |
| Goods weigh too little against wages: a tonne of rails 28 hours, of bricks 15 | About 230 in 1902, and about 28 | `sourced_numbers` |

The four rows of `lives` are in since 24 December 2026: `crates/people/src/couples.rs` (who marries and when, and how
many children come), `dying.rs` and `sickness.rs` (each cause of death with its own remedy, and hunger that breeds
fever), `moving.rs` and `season.rs` (leaving home, going home, the passage, the road, the harvest elsewhere). The numbers
they use stand in `given.rs` and `facts/ideas/health.toml`, each with the row of these pages it is from. Two things
the pages ask for were left: small children and babies still answer the town by one curve, and what a mother
loses follows where she works and not her trade.
