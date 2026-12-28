# What the parts have agreed

The doors say what each part promises. A treaty settles what falls between two of them:
where two builders each thought the other would do a thing, or did it differently. It
decides; where code disagrees with it, the code is wrong. Read `general`, then the file of
your part with what it names at its end, and grep `treaties/` for the names of what you touch.

* `treaties/general.md`: everybody, first: the order of a day, ids, of which day a figure is, facts, matter, saves
* `treaties/prices-and-trust.md`: `market`, `cost`, `judging`
* `treaties/works-and-founders.md`: `works`: founders, runs, pits, small shops
* `treaties/land-and-farms.md`: `fields`, `land`
* `treaties/people-and-homes.md`: `people`
* `treaties/towns-and-houses.md`: `towns`, and houses, building sites and menders in `building`
* `treaties/trade-and-carriers.md`: `trade`
* `treaties/ways-and-water.md`: `ways`, and lines, pipes, wires, walls and dams in `building`
* `treaties/money-and-banks.md`: `banks`, `books`, and whose every purse is
* `treaties/state-and-schools.md`: `state`, `knowing`: halls, laws, schools, ideas, news
* `treaties/first-day.md`: how a country opens, in every part
* `treaties/screens-and-picture.md`: `screens`, `scene`, `draw`, `record` and what goes with them

A treaty is cited by its name. The number behind a name is an old one, by which code and reports
still cite it (find 22 with `grep -n '\*\* (22)' treaties/*.md`); no new ones are given. No treaty
stands twice; to see that, this has to print nothing: `sed -nE 's/^\|[ 0-9|]*(\*\*[^*]+\*\*).*/\1/p' TREATIES.md treaties/*.md | sort | uniq -d`

**A new treaty goes at the end of this page**, with a name and no number. From here it is sorted in
now and then. One that changes is changed where it stands.

| Matter | Settled |
|---|---|
| **What is bid for a hand** | One rule for whoever hires (`cost::hiring`): works, mines, builders, menders, carriers, banks, halls, houses with servants. He begins with what hands come for (`comes_for`: what those ask who stand there without work, else what has been paid in these years, and never last week's price, which may have been his own bid), and ends at what an hour is worth to him, which each part works out and hands in (`Lacks::worth`: what a run bears, what standing still costs, what the loans bring, what lies in the chest). That is never more than the hours cost in which others would do it badly (`others`: a labourer does half of what a fitter or a mason does). Whoever is one of many brings a list up to that; whoever is alone names one price and goes up a step for each week in vain. Where more stand there than he lacks he gives what they ask and a twentieth, whatever he bid before. Farms bring the worth of each further hand from their own fields and have no need of it |
| **What somebody holds out for** | Whoever looks for a place of his trade holds out for its usual wage as far as he can hope to be taken on at it: by the part of all who live by the trade in the town that has a place, beside those who stand there (`people`, `Holds`). Where nobody is hired he comes for what the hour brings him otherwise, at his bench, on his ground or in other work, whatever was paid once. Nobody hires himself out for less than bed and board |
| **What turns the wheels** | A works owns it whole, a mill, a wheel, an engine, as it owns its looms (`RunCost::engines`, `works::machine::engines`): it is in what a founder has to lay out, is ordered at the market, and the works does as much as it can drive. What one is worth to it is what it spares beside the next best, and not all that the run leaves over (`worth_beside`). Until a better one has come it goes on with what stands there, whose price is spent (`RunAsk::has`); and where none is to be had for some weeks, with the next best (`RunAsk::lacks`). The wind blows for a part of the hours (`year_hours` of what it turns, over all hours of a year): sails give that part and something else the rest, or the hands wait and are paid for the calm, whichever is cheaper for the hands that this run has by each kilowatt hour (`cost`, power.rs). Whoever hires for the hour, a builder, pays the first of the two. What only lifts water (`Turns::only_pumps`) serves the part of a recipe that does (`Recipe::pumps_kwh`, worked out by `matter`) and nothing else |
| **How far a sea is** | A game can be begun with an open sea wider than the map has it (`OPEN_SEA`). Whoever pays for a way, sails it or waits for news asks `Link::to_go_m`; whoever draws it or looks for a spot on it goes by `length_m`. At 1 the two are the same number |
| **Ground over the sea** | A land is all to which one can walk (`Land::lands`); an island of less than a twentieth of all ground belongs to the coast nearest to it (`Land::large_lands`). Whoever claims ground on another land than that of his market pays the passage to the carriers of his town, and no farm that hires clears there (`fields/over_sea.rs`). `people` asks for ground as before and need not know where it lies |
| **Which land is the old one** | `Beginning::old_land` names a spot; `towns` makes all of that land old country, from sea to sea, and leaves every other empty, however large either is. Without it the border is looked for as always |
