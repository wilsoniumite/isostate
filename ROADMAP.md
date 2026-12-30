# Where we are going

## What Stella wants of the first hundred years

A country begun in 1750 is good when these four things happen in it, each because somebody in it chose so. The names in the last column are measures that every run can print (`iso-run run --figure NAME`, as many as one likes; `iso-run figures` lists all).

| Goal | What it means | How it shows |
|---|---|---|
| **People take in the land** | Fields, pasture and orchards grow with the people as long as good ground is free, and whoever has idle hands may break some | `field_land` up, `wild_land` down where the ground bears; a full country says that it is full |
| **Technologies are used as they come** | An idea that would pay is made, sold, bought and at work within a generation, and not only heard of | `idea_does` beside `idea_could` (`idea_use`), `towns_that_know`, `power_water`, `power_wind`, `power_steam` |
| **Works are built, run and invested in** | Coin goes into works, most of what is begun opens, and what opens is busy | `investment_share`; `in_use` and `works_hands`, not `works_count`: standing works hid that nine in ten were idle |
| **People are drawn out of the fields into towns** | Each person on the land feeds more others, so hands are free, and there is work and a room for them in a town | `field_hands` and `on_farms` beside `all_people`; people in the streets; `output_hour` |

**Hunger is one alarm line** (`hungry`, `died_hungry`): worse than before beyond luck, yes or no. It is no goal, and a country is not better because fewer are hungry in it while nothing else moves.
The goals are directions and no targets. No number is fitted to them, and nothing is given a push so that they come.

## What changes on 30 December 2026

Stella had played 0.18.8 from 1750 to 1836, on the middle lands of Planet 1: "the game feels a lot more stable. It doesn't feel like anything blows up. [...] sensible works get mostly built, [...] things industrialize, [...] ideas get used as they come along." Wages, shares, marrying, births and towns all move, and nothing explodes. So the way of working changes. What she said, in short:

- **Chase none of the old figures,** neither hunger nor works nor towns. Think from first principles: look for what is wrong on its face, for what can be made simpler, and for refactors after which the game mostly behaves as before. "If things move a little, that's fine mostly."
- **Speed is worth more than before,** because next come many worlds (climates, grounds, beginnings, laws) and long lives: 200 years, or all 300. The same country behaves very differently by its laws, by what has been discovered, and by how long it has had to settle.
- **A life that grows slow is a reason to stop it** and look at the years that are slow. A run could warn by itself.
- **Later eras** are to be pushed into.
- **A large review of the architecture** after her allowance begins anew (3 January, 22:00), and before it perhaps a review of the plan with her. Then many runs. "Could of course change. I definitely want input on that."
- "Start moving a little bit slower": zooming out, and how complex the code is.

**The manager's answer, for her to turn over.** The runs come first and not last. They take the computer's time and hardly any of the allowance, and the review needs them twice:

1. **To know where it hurts.** What grows slow, what piles up and what never comes alive in 200 years says which parts the review has to turn over. From the code alone one finds what looks ugly.
2. **To know what "mostly the same" means.** A dozen worlds unlike each other, each lived twice with other luck, tell how far apart two honest games lie in every figure of the sheet. A refactor that stays within that is healthy. It is an alarm and no aim: nobody makes a figure better by it. (A version that was chosen for its figures is never the yardstick in the games it was chosen in; on 30 December that error cost an hour.)

So: speed until the allowance is used up, with long lives beside it at night; the review of the plan, short, with her; the review of the architecture with those lives in hand; refactors one at a time, each held against the dozen; and only then her large playtest.

**The first evidence is there:** what an old country waits for, and what grows in it while its people do not (`.claude/reports/day-30-dec/for-the-architecture-review.md`).

**What there is for it.** `iso-run worlds` has the worlds. `iso-run run --stopwatch` names the slowest days, what each waited for, and the longest single piece of every step. `tools/weigh.py` holds two programs together. What is missing: laws as part of a world's words, a list of the dozen, and one command that lives all of them.

## Where we are

| Stage | What it is | State |
|---|---|---|
| 1. First draft | the whole program written from the design pages | done, 22 December 2026 |
| 2. It runs | it compiles, lives, draws; smoke tests | done, 22 December |
| 3. It is all there | every piece of the first release is a full implementation, **and has been seen at work in a long game** | under way |
| 4. It is quick | a year of the small region in 5 to 7 seconds, one of the usual region in about 10 at first, and one of three million people in a few minutes (`SPEED.md`) | under way |
| 5. Long looks | runs to 2050 read by eye; the great looking-around; Stella's big playtest | |
| 6. Tuning | numbers fitted over many histories on three grounds: plenty, sensible and hard (end of `TOY.md`); real tests, golden copies | |

**Is now the moment for tuning? No** (28 December 2026). Nearly all that the design asks for stands as real code and much of it lives. But Stella's game of 104 years showed one connected group that never came alive: engines, deep mines, power looms,
railways, canals and the learned trades. And it showed that founders fill a country with works that sell nothing. Those are causes and no numbers. Of the 245 pieces that were looked at on 25 December, 164 were called full from reading the code; whoever says so of a piece from now on has seen it at work.

**Begun on 27 December,** each on a branch `piece/NAME` (`tools/under_way.sh` says how far it is): `new-ground` (who may break land, old prices, horses), `engines` (what a rare hour costs, wind, coal), `what-is-over` (whoever ends pays and is closed),
`own-country` (people marry by what their own country gives), `late-day` (a late day costs what its people cost), `true-figures` (figures and news tell what happened), `proof` (how a change is proven; `tools/`), `two-shores` (a world with two lands). Take them in first; `own-country` and `what-is-over` before whatever touches `fields`, `people` or `trade`.
`own-country` stands on `piece/as-many-as-eat` and brings all of it along, so that branch is not merged by itself. Two searches run beside them: `look/basket-*` (what can be cut, joined or made one rule; a plan in steps comes of it) and the reckoning (whether people can work out from the matter system what a thing should cost; a first try of it is to come on `piece/reckoning`).
What was planned around all this, hour by hour, is in the manager's note of that night, `D:/WS/isostate-work/scratch/night/STATE.md`.

**Then a quiet window, before any of the ten below is begun** (the manager's plan of 28 December): when all of these are in, nobody has a file open, and everything that moves code is done at once, alone, with the same history: `board/pages.rs` cut by who writes there, a crate of its own for the first day, the lines apart from the building yard, `works/together.rs` to `app`, and what the two searches ask of the shape (`read-design.md`, `read-same.md`). The ten begin from the new shape; only silver may come before, together with `engines`.

## The next ten things

In this order, unless what is begun turns something over. `open/FIRST.md` has the same things by how much each stands in the way; here they stand by what has to come before what, so silver, tenth there, is first here. A brief is a page in `.claude/briefs/`. Pages that begin with look- or read- are the findings of the night of 27 December (`OPEN.md` says where they lie).

| | What | Goal | Brief, or where it is described |
|---|---|---|---|
| 1 | **Silver as an old country has it.** Its rich shallow ore was dug centuries ago, and on the first evening the last mine at work just pays at the mint. Together with `engines` or right behind it: once miners are cheap again, the flood of coin goes on for longer | works | `look-money.md`, silver-fifty-times-too-cheap; brief to come |
| 2 | **Founders who ask how much they will really sell,** who else lives on the same stuff, and what became of the last three | works | `true_sums`, after `engines` |
| 3 | **Works end when nobody buys,** and a bid stops at what the thing is worth | works | `said_once`, parts 4 and 2 |
| 4 | **One employer:** one rule by which a bid for hands goes up when nobody comes and comes down when many offer | people out of the fields | `read-parts.md`, one-employer; `engines` begins it |
| 5 | **Loans that reach whoever builds and makes,** and one sum for what a lender gives, asked by all who build | works | `coin_at_work`; `said_once`, part 3; `read-parts.md`, ask-the-lender |
| 6 | **Houses that get finished.** In the good towns a room lets for three to seven times what a new one has to bring, and still no town grows: a house takes 63 months, and a third of all that were begun were given up. Follow ten building sites: which goods (doors, glass, timber), hands or coin do they wait for, and why does nobody make those? Then the mad rents of small places. After that, markets that are founded for people who do not come | people out of the fields | `refute-towns-state.md` (rooms let for many times their cost), `look-towns.md`, new_markets_starve, markets_flicker; brief to come |
| 7 | **The first railway.** Ground judged by its slope, more than one look for a station, one sum for promoters and those who give, a list that stays open | technologies | `read-features.md`, A4 and A5; brief to come |
| 8 | **Learned trades that renew themselves:** doctors, and the first engineer | technologies | `read-features.md`, A6; brief to come |
| 9 | **The game says what goes wrong,** and `iso-run never` says what never happened in a game and at which gate it stopped | all | `read-features.md`, A3; `open/screens.md` |
| 10 | **A hundred years on every world,** and then the question again: why does an hour make no more in 1799 than in 1750? First the hectare: teams, rotation, dung, and several farmers in a town where one great farm stands | land | `look-land.md`, full_land_no_better_hectare; `read-design.md`, many-farmers |

**Then:** what the state does with the rent it holds for everybody (`look-state.md`, rent_pot_makes_the_debt); the clothier who brings yarn to a cottage and fetches the cloth; works of a later first day (`late_works`); facts that two parts hold (`one_holder`); what sixty reports leave open (`pages_sorted`).

**Order in the code that is left after the quiet window** (a house with owners, `read-design.md`) waits for days when no builder has those files open. Whoever moves files goes first and alone in that crate.

**What closes the list of features.** Stella, 25 December: "you kind of have to be the one to answer that question". It is closed when each of the four goals has been seen to happen on sensible ground in a country left alone for a hundred years, and when an old land and an empty one on two shores can be played.
Large ideas of hers are cheapest before that day, and she should be told so. Then comes **the great looking-around**: views drawn by lot over planets, years, seasons and heights, every map, films of what a camera does; whoever looks is told nothing of what others found, two look at the same views apart from each other, and odd maps, which may point at a fault in the
figures, come first. Stella has seen some things and has said on purpose that they are not to be written down: ask her at the end which are missing. And then: "once you're happy with the features list, I think it's then that we can really do the big play test and start tinkering and fixing those smaller bugs."

## The worlds we try things on

Stella, 25 December: "I'm not even sure what story we should be looking for." A country with free land may well spread out instead of industrialising. So we expect no story, only directions: the same land and the same luck with one thing changed (free land away, coal away, the sea dearer), and which way rents, wages, marrying, towns and machines must then go.
Whoever tries writes down beforehand what he expects. A surprise is a fault only when it is traced to somebody who acts as nobody would.

| World | Its words | What it is for |
|---|---|---|
| Sensible ground | `--quick --number 5 --cut 120,160` | coal, coke, iron, limestone, 17,000 km² of land. Whatever is said about works, ways and machines is tried here |
| The coal country | `--quick --number 5 --cut 80,100`, and `--from 1800` or `--from 1840` for engines at work | 8,000 km², some nine towns, black and coking coal, siderite, limestone; half the time of the ground above. Engines, pits and looms are tried here (`iso-run wheels`) |
| Hard ground | `--quick --number 7 --cut 120,160` | half sea, no coal; quick, and beside planet 5 in every trial |
| What a player meets | `--quick --number N` | the usual region as the planet offers it: some ten towns, half a million people. Whatever only a second town of the same trade shows, or how long a year takes for her. `--sized small` and `--sized large` are the other two |
| Full land | the same with `--start settled` | without this word a country begins half settled. A full country has to know that it is full |
| Poor soil | `--quick --number 5 --region 48,-20,120,160` | the cool country, which shows every small change in what people eat first |
| New land | `--start new --settlers` | a landing, with no market but its own |
| Two shores | `--world two_shores` | Stella's wish: two lands with much water between them (142 km), one full "until the land can support its population" (316,000 people), the other empty (it would feed 249,000). Coal, iron and limestone on both, as the planet's past left them |
| The same, an ocean apart | `--world two_shores_far` | the open sea is forty times as wide, for goods, people and news; nothing else differs |
| The old shore alone | `--world old_shore_alone` | nobody ever gets across. Its first day is that of the other two, so whatever comes otherwise later comes of the empty land |
| That land by itself | `--world old_land`, `old_land_no_coal`, `old_land_half`, `new_land` | full; full without coal; half empty; and the empty shore with some thousands just landed. Quicker, each with a first day of its own |
| Later starts | `--from 1900`, `--from 1990` | before every merge that touches the first day or a purse |
| Her own game | `D:/WS/isostate-work/scratch/hot-lands` | 2.8 million people after 104 years: the only country in which what piles up can be seen. It has no coal, so it is no judge of steam |
| Plenty | still to be made | whatever goes wrong there cannot be the ground's fault |

`--cut` cuts the coarse planets 1 to 12 round the middles that they offered until 28 December 2026, so these grounds stay the same to the last bit however much the offer learns, and `--cut 240,336` is the usual region as it was before that day.

`iso-run worlds` prints the words behind each name. `iso-run lands --world two_shores --to 1775 --out FILE` tells of each land by itself, year by year. Another pair of shores is found with `iso-run shores`; which land is the old one is said with `--old LAT,LON`, how wide the sea is with `--given OPEN_SEA=TIMES`.

**Five years to see whether something broke, decades to see whether something grew.** The large faults so far took decades to show. Long lives run at night and are read in the morning; they hold up no merge, and no figure of them is ever kept as the right one.

## Decisions that bind

* **Causes, never caps.** No cap, no floor, no date, no number picked so that a run comes out well. A given changes only where it is wrong in itself. Nobody tunes before stage 6.
* **Smoke tests only:** whether it starts, runs, adds up and saves. No test of prices, hunger or sizes of towns, and no recorded histories to compare with.
* **Few towns, of true size** (Stella, 23 December): some ten to twenty in the usual region, with villages and posts. That is why it is 170 by 238 km since 28 December, half of what it was; a small one and a large one stand beside it by name, and a country drawn by hand may be as large as one likes. Small ones keep their true size from afar and may nearly vanish; nothing of a town is drawn outside its outline, a church or a chimney may stand out by up to three times, and trees and farms do not hold back for a town's sake. One warm ground and closed rows stay, for they make a large city read well.
* **The region is closed.** No goods come over the sea from outside, and settlers from there are to go too, once it is seen that empty land fills by its own children (page 0 of the design).
* **Matter is neither made nor lost** (Stella, 26 December: "We want to be accounting like our physics"), and every purse belongs to somebody who wants something with it.
* **Old saves need not open.** Whoever changes what is kept says so in his report, and whoever merges raises `world::FORM`.
* **What a small region leaves out is left out** (an airfield), unless a trial shows that it is not the size (`TOY.md`).
* **The screens speak ordinary economics** (page 18 of the design). Our own words stay in the code.
* **A new system gets its line in `00-the-systems.md` before it is built,** and a second system for something that has one is not built.
* **No figures of a branch in this page,** and no rows that say "in": what is done is told by `git log` and `.claude/reports/`. What stood here until 28 December is in `archive/roadmap-to-0.17.md`.
