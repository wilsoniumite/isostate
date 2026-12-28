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
| **What is over** | Whoever ends says so on the board and does nothing more about his books: `Board::gone_since` knows of everybody, by the lines of families, works, firms, banks, towns and sites, and by `Board::over` for those who have none (houses, carriers, companies, yards, the council of a town that can pay for none any more; each part writes its own with `have_ended`). Once a week the world asks the books what is to be done for each (`Books::winds_up`, `world/over.rs`) until nothing of him is left, and nobody keeps a list of purses to be closed. Either another goes on in his place and has everything (`Board::goes_on`: the family that took them in, the firm of a works, whoever a site was for, the bank that took over another). Or nobody does: what he and another owe each other is set off; his coin pays hands, rent and taxes, lenders, all of one rank by one share; what it does not reach is paid with what others owe him, late or not (`BookAct::Cede`); the rest is his owners', by their parts, and what cannot be parted goes to the one who has most. Where it is not enough he stays in the books for `A_YEAR_AND_A_DAY`, so that a bank can judge him and call on those who owned him; what is owed then is lost, and `Call::NotPaid` tells whom. Nobody takes over somebody who has ended, and it is told once. **A debt is owed by somebody and not by one of his purses:** the purse that a promise names pays first, and the others of the same owner bring what it is short of. **Places are used again:** a purse or a store away from home that has been empty for a year is closed (`Books::tidy`), and the number of a closed one belongs to somebody else after `RESTS_LONG`. Whoever remembers somebody for longer writes down who he is, and not his purse. `iso-run run --books` says how many are still there who are no more; a smoke test fails if it is anybody after a year and some weeks |
| **What is shown of a month** | Every page, map and line of the record tells a price by `WareLine::went_for` (what was paid in the month, and what is asked where nothing was), what people go without by `WareLine::users_lack` and what dealers asked for beside it by itself, and what a thing costs to make by `CostLine::shown`, in which each thing that comes of one run bears its part. `CostLine::cost` is the sum of somebody who means to make it and takes off what the rest brings: whoever decides goes by that one, and nobody shows it. What families pay for the rooms they have stands on `TownLine::on_lease`; the price of a room on the board is what one pays who moves in today |
| **The rent that is everybody's** | Where a law gives the rent of the ground to all by head it is paid as `Why::Dividend`, and `Why::Relief` is only what is given to those who lack something. People count both among the same income, and the hall reckons both as one sum that goes out |
| **How far a sea is** | A game can be begun with an open sea wider than the map has it (`OPEN_SEA`). Whoever pays for a way, sails it or waits for news asks `Link::to_go_m`; whoever draws it or looks for a spot on it goes by `length_m`. At 1 the two are the same number |
| **Ground over the sea** | A land is all to which one can walk (`Land::lands`); an island of less than a twentieth of all ground belongs to the coast nearest to it (`Land::large_lands`). Whoever claims ground on another land than that of his market pays the passage to the carriers of his town, and no farm that hires clears there (`fields/over_sea.rs`). `people` asks for ground as before and need not know where it lies |
| **Which land is the old one** | `Beginning::old_land` names a spot; `towns` makes all of that land old country, from sea to sea, and leaves every other empty, however large either is. Without it the border is looked for as always |
| **The sheet of the day** | What follows from last night's board and is asked by many is worked out once a night and lies on `Board::today`: how old news is between two towns (`news_takes`), the living households and plans, the households and the land of each town (`groups_in`, `tracts_in`), the beds of ore that still hold something (`beds_left`). The world makes it when everybody has posted; nobody else writes there, and it is not kept with a game. While the board is being written these same functions ask the pages. Whoever goes through a whole page for each of his questions lays the answer there |
| **Who is gone leaves a stone** | On the board the line of a household, a works or a firm is a stone and a `Life` (`base/life.rs`). From the second New Year after the end only the stone is left (`board::is_long_gone`), of a household once no field is written on it any more. Whoever asks a stone for coin, rooms or hands reads what nobody has. What is asked of the gone for longer belongs to the stone: what a firm has lost, where a household lived. `GroupLine::heir` names the next heir only; who has its people by now says `Board::heir_of` |
| **What a year takes** | `game::Pace` alone says it, for the page on which one begins and for `iso-run look`. It goes by `day_seconds` in the `vitals.csv` of the games on the shelf, and as long as there is none by a short sum that is parted among threads as a day is. Whoever makes a day much quicker or dearer need change nothing where games have been played; for a first game he measures `pace::A_HEAD` anew |
| **How large a region is** | `planet::Size` has the three sizes that are offered by name. Nobody else writes kilometres of a usual region down, and what is given "for the usual region" says how many people or square kilometres it means |
| **The ground of the trials** | `--cut` cuts the coarse planets 1 to 12 round the middles in `app/alone/worlds.rs`, which they offered until 28 December 2026. They stay as they are, however the offer changes, so that printouts of different days are of the same country |
