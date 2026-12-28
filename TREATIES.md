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
| **What is shown of a month** | Every page, map and line of the record tells a price by `WareLine::went_for` (what was paid in the month, and what is asked where nothing was), what people go without by `WareLine::users_lack` and what dealers asked for beside it by itself, and what a thing costs to make by `CostLine::shown`, in which each thing that comes of one run bears its part. `CostLine::cost` is the sum of somebody who means to make it and takes off what the rest brings: whoever decides goes by that one, and nobody shows it. What families pay for the rooms they have stands on `TownLine::on_lease`; the price of a room on the board is what one pays who moves in today |
| **The rent that is everybody's** | Where a law gives the rent of the ground to all by head it is paid as `Why::Dividend`, and `Why::Relief` is only what is given to those who lack something. People count both among the same income, and the hall reckons both as one sum that goes out |
| **How far a sea is** | A game can be begun with an open sea wider than the map has it (`OPEN_SEA`). Whoever pays for a way, sails it or waits for news asks `Link::to_go_m`; whoever draws it or looks for a spot on it goes by `length_m`. At 1 the two are the same number |
| **Ground over the sea** | A land is all to which one can walk (`Land::lands`); an island of less than a twentieth of all ground belongs to the coast nearest to it (`Land::large_lands`). Whoever claims ground on another land than that of his market pays the passage to the carriers of his town, and no farm that hires clears there (`fields/over_sea.rs`). `people` asks for ground as before and need not know where it lies |
| **Which land is the old one** | `Beginning::old_land` names a spot; `towns` makes all of that land old country, from sea to sea, and leaves every other empty, however large either is. Without it the border is looked for as always |
| **The sheet of the day** | What follows from last night's board and is asked by many is worked out once a night and lies on `Board::today`: how old news is between two towns (`news_takes`), the living households and plans, the households and the land of each town (`groups_in`, `tracts_in`), the beds of ore that still hold something (`beds_left`). The world makes it when everybody has posted; nobody else writes there, and it is not kept with a game. While the board is being written these same functions ask the pages. Whoever goes through a whole page for each of his questions lays the answer there |
| **Who is gone leaves a stone** | On the board the line of a household, a works or a firm is a stone and a `Life` (`base/life.rs`). From the second New Year after the end only the stone is left (`board::is_long_gone`), of a household once no field is written on it any more. Whoever asks a stone for coin, rooms or hands reads what nobody has. What is asked of the gone for longer belongs to the stone: what a firm has lost, where a household lived. `GroupLine::heir` names the next heir only; who has its people by now says `Board::heir_of` |
