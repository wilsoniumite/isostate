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
