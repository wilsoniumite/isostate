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
| **How far a sea is** | A game can be begun with an open sea wider than the map has it (`OPEN_SEA`). Whoever pays for a way, sails it or waits for news asks `Link::to_go_m`; whoever draws it or looks for a spot on it goes by `length_m`. At 1 the two are the same number |
| **Ground over the sea** | A land is all to which one can walk (`Land::lands`); an island of less than a twentieth of all ground belongs to the coast nearest to it (`Land::large_lands`). Whoever claims ground on another land than that of his market pays the passage to the carriers of his town, and no farm that hires clears there (`fields/over_sea.rs`). `people` asks for ground as before and need not know where it lies |
| **Which land is the old one** | `Beginning::old_land` names a spot; `towns` makes all of that land old country, from sea to sea, and leaves every other empty, however large either is. Without it the border is looked for as always |
| **A price remembered is told in today's money** | What a thing has cost for as long as people remember (`WareLine::long`) is kept beside what everything else cost at the time, and told with what everything costs now: all prices together, each week as far as what each good cost its users on the mean of a year has risen, by its part of all that users spent (`world/wares.rs`, `OfTown::level`). So whoever reads `judging::Ahead`, `long` or both holds pounds of today against wages of today, and nobody brings an old price up to date himself. The level is of goods and not of wages: where wages fall and bread does not, a farmer is to see that corn pays better than it did. `slow` and `year_ago` are pounds of their time: they are three years old at the most and one |
| **Who breaks new ground** | Whoever will have it, with his own hours: families with those that they have over, the farm that hires with hands that it can pay (`fields/breaks.rs`). Until then the ground is in the land's book what it was, and bears what it bore: `GroundAct::Turn` is asked for when the hours have been worked, once in some weeks for each tract. `HoldLine::stakes` are hectares that a family has staked out and not broken. They are its own for whoever asks where it lives and whether it has a farm (`HoldLine::all_ha`), and no field for whoever asks what it eats. The last row of `HoldLine::work` is the work on them and on what families break beside their fields |
| **Whoever keeps a beast feeds it** | as long as its feed costs less than he would lose with it. For a beast on grass that is one sum, `fields::feed::without_corn`: what dies, is not born and is not given in a year without corn, beside what the corn costs. It says what part of its corn each kind gets (`TownFarm::feeds`), what a farm bids for feed, what a mare or a cow costs whoever thinks of keeping one (`choose::beast`, `breed`), on the great farm and with families alike. Families put corn by for their beasts at the threshing out of what is over when the house has its bread, as much as those need until there is new, for horses and cows first. What is lacking for these comes out of the great farm's barn, or from the market through it, and they owe for it as for the days of the teams (`Small::lacks`). Nobody whose own bread will not last until the harvest buys corn for a beast, and for a pig nobody does at all: families' pigs and hens live on what is over and at the door. And what a beast eats is taken out of a barn, each thing by itself (`town::use_up`) |
