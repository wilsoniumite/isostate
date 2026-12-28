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
| **By whose measure** | Rest, a clean house and the age of marrying were read of England and America and became numbers at their prices. A country holds them against its own ordinary life: `Board::measure`. Its `hour` is what an hour's pay of common work is worth to those who live by their work, by the plan of the first day, beside the table at the head of `facts/people/wants.toml` for the year of the opening (`people::an_hour_was_worth`); `REST` and `HOUSE_WEIGHT` are asked by `Ctx::taste` and nowhere else, and plan and measure are looked for together until they agree. Its `home` is what the middle couple has in the first year; who has as much marries as readily as the English of 1700 did, before hope and free land. Both are found once and nothing moves them afterwards. Whoever brings in another taste that was read in units of worth asks it by `Ctx::taste` too |
| **A house and a couple** | What a house has once goes by `Group::hearths`: the fire, the floor to sweep, the stove, the pipe and the wire, water from the brook, whoever goes to market, servants, a clock, the old who are looked after. What two people have goes by `Group::homes`: a purse, savings, what can be spared for a school, what is gained by moving, a shop, whether to marry. Whoever divides by one of them says in a word which he means |
| **How old the first people are** | Nobody writes down ages. `people::Cohorts` lays them out as the children of the marriages and dangers that the country has on its first day: the plan says what a life there risks (`Basket::dangers`, by the rule by which people die later), and by that and by how readily they marry the people have grown by so much in every year (`world`, `between::Peopled`). In a later year the years between go by the same rule, and `Peopled::with` says both how old the people are and how many: of what medicine and ideas could have taken off the dangers by the first day a part has reached the people of the country, and in every year before that part of what there was by then |
| **As many as eat** | How many people a country has at a later start follows from what its land feeds at `cost::EATS` for each, beer, horses and loss counted (`towns::fed`, `world/between.rs`). The farms of its first day are held to the same measure: what mills, presses and tables ask of them in the plan is not enough where it comes to less than that for everybody, and then they sow so much more corn, of each kind as it is wanted (`OldYear::sow_more`, `barns`; `TownYear::land` has it in it). A plan whose fields bear less has not closed (`World::think_out`). The number of people is not cut |
| **Current and gas cost what they cost there** | On the first day what comes by wire or pipe alone fetches in each town what it costs the works that make it there, on the mean of what comes by each way (`OldYear::made_at`). The cheapest way in the whole country (`matter::costs_at_rents`) is only where the search begins; from there the plan goes a part of the way in each round until prices and costs agree (`World::made_dearer`, `put_made`). A dam does not count, since there is only so much of it. Everything else keeps the price of the country, though many works make it for more. Prices by what each thing costs on the mean were tried for all that is made: corn rose by half beside the oil of palms and olives, the plan fed the 2.3 million people of the whole of planet 1 on oil, and 60,000 of them died in the first year. For all that is not worth sending it was tried as well: what is worth sending hangs on the price, so lime and coal rose to seven times theirs and stayed there |
| **One lease for each landlord** | What a landlord has let to the farms of a town is one lease (`books/acres.rs`): what he buys, inherits or lets anew is put to it, with the rent in it and its last day at the mean by the fields, and what he sells comes off it. Beside it there is at the most the one that runs out: the market for farmland renews it piece by piece (`BookAct::LetAnew`), and what is let anew leaves the old one in the same stroke, so no field is let twice. Sales and measuring are written as so much more or less (`BookAct::Fields`), never as new terms of a lease, since two may write on one morning. Of a lease the dead leave their part, and of all other promises now and then a whole one. What a family rents of the farms is one lease in the same way |
| **Rent that nobody has** | Of the rent of rooms, sites and fields nobody can be behind with more than half a year's (`books::RENT_STANDS`): what is older is lost to the landlord on the day on which it falls due again, whoever the tenant is. The books do it, and no part has a rule of its own. Rent that is behind keeps no firm alive that has nothing left. Whether a tenant has to go is decided by whoever let to him: a family leaves its rooms after three payments missed in a row, and after as many the farms take a quarter of its fields back each month; whoever has a site stays |
| **Nobody goes on a line** | The owner of a line between two towns on which hardly anything goes asks less, also where his would be the best way: then it is his toll that keeps at home what is cheap in the one town and dear in the other. He reckons with those goods as he did when he drew the line (`building/links.rs`, `asks_anew`). In its first quarter a line is only new |
