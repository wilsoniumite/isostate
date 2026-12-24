# later life

## What the builder said

**branch**

worktree-wf_0f7d393b-c64-1

**worktree**

C:\Users\wilso\Documents\GitHub\isostate\.claude\worktrees\wf_0f7d393b-c64-1

**commits**

15

**blocks everybody**


**done**

- MEDICINE. Cause: every idea of the health branch lowered deaths from the day a town heard of it, and vaccines, medicines and nurses all counted as the same 'care'. Change: an effect names the good it works through (`of` in facts/ideas/health.toml) and counts only as far as a group has had that good. New field `cure` on goods (dose, who gives it, how long it holds), new file people/src/cures.rs. Hospitals sell a good of their own, `ward_care`, which surgery, X-rays, scanners and modern medicine need; an infirmary recipe for 1750 was missing and is there. Clean water and drains each take their own part of crowd sickness, and unfiltered mains do less. SEEN: it compiles and runs. NOT SEEN: no run shows a cure lowering deaths, see still_wrong.
- SICKNESSES. One nameless fever became four in facts/people/sicknesses.toml (smallpox, bowel fever, throat fever, influenza), each with whom it takes, whether it goes by water, what keeps it off and what cures it. They travel by the hours of the route between towns, as the old fever did. SEEN: smallpox, bowel fever and influenza broke out and were told by name; an outbreak was told every week, now once. NOT SEEN: one passing from town to town.
- UNIVERSITY. Cause: it was a house with teachers and an abstract number of students; nobody went. Change: students are a group of people (LivesOn::Study), live in the university's town, rent and eat, buy their place (good `study`) with what the family sends each week, get a grant by law, and are to leave with a trade for the town where a place pays best. Where no university can be reached or paid, the trade is learnt beside a master in twice the time. People with a studied trade are three times as ready to found works. SEEN, only in a doctored trial (see measured): 109 students, 95 of them from other towns, when the law pays for all places, against 3 when it pays for none. NOT SEEN: a single student finishing.
- SCHOOLS. Three levels: first letters, high school from twelve (new good and new public build `high_school`, built by councils when the law sends children past twelve), university. Each costs teachers and the child's hands. Mended on the way: a council's school or hospital stood still if any one trade was missing, even a sweeper; study could not run at all without books; first letters asked for a trained teacher, so a land without schools could never begin one. SEEN: teaching letters at home was then sold in the trials. NOT SEEN: a high school being built, or what each step of the school law changes.
- OLD WALLS, WORKS. Cause: an empty works could only be bought to make the same thing again. Change: whoever founds something also looks at empty works for sale in that town, buys one, sells the machines for scrap and builds only what goes inside (works/src/refit.rs). Which parts are walls, floors and roof follows from the facts; `building` takes them off the bill; the scene draws the old building. SEEN in several runs: offices became a brewery, a theatre and workshops, clothes works became a smelter and a brewery. The drawing was not looked at.
- OLD WALLS, HOMES. towns/src/lofts.rs: once a year somebody with coin reckons flats in each empty works in a town (new build `flats_in_old_walls`). SEEN: the sum runs with sensible figures (1,800 m2, room for 20 flats) and said no each time, because waiting cost 28 to 46 in a hundred a year in those trials. NO FLAT WAS EVER MADE in a run, so everything after a 'yes' is untested.
- WORK BY WIRE. New goods `clerking_by_wire`, `advice_by_wire`, `doctor_by_wire`: made at home, sold in one market for the whole region, bought by offices as helpers in place of their own hands. SEEN, in facts where I had removed the line, the screen and the ideas it waits for: two towns began to sell it, 5,064 hours in 1752. NOT SEEN: who bought it, or people moving because of it.
- CARDS, FIGURES, TREATIES. A town's card is to say what keeps its people alive, what goes about and who studies; a works' card names its old walls; new figures `students` and `away`; coin for `people` in iso-run edits; treaties 63 to 66. The new parts of the cards were not seen on a picture.

**not done**

- Foul ground and cleaning it: not begun.
- A dead railway line made into a path: not begun; it touches building and ways, where others are at work.
- (5) Following each late thing from idea to works to buyer to effect: only asked of the facts, not followed in a living region. `iso-run matter` says every recipe has somebody who could run it, nothing is stuck and no good is lacking. Buyers and effects of robots, AI models, containers, motorways and lorries were not looked at.
- The start in a later year was left out as told.
- What each law on schooling changes was measured for one law only (university places), not for the school acts or children's work.
- Pictures of refitted works and of the new card blocks: the view lived too slowly to reach a refit in time.

**measured**

- Smoke tests: all 12 passed at 64db9f6. The last commit after it merges only documents from main and was not built again.
- All trials were on the small coarse planet (--number 7 --quick --cut 120,160). There main starves by itself, before any change of mine: 49,000 people at the start, 18,200 at the end of 1750, 3,390 in 1752. So nearly everything below was run with food and coin handed out every month by edits, and most of it with the least needs in facts/people/wants.toml cut to a small part. These runs show whether a link works, not what a game would do.
- Students (planet 7, to the end of 1753): law pays all places 17, 50, 89, 109 students, 95 of the last from elsewhere; law pays none 0, 3, 3, 3. This trial also had the first day's branch (wf_3f8cbf24-391-1) merged in, a university for certain (UNIVERSITY_FOR 190,000), learned trades shortened to 3 years of school and 1 of study, teachers who need no school, and people who hardly mind what a trade pays (CHOOSES 0.5 instead of 6). Without those last changes nobody went.
- Time: the step `people` took 1.35 s a year before and 1.35 s with medicine and students in. Not measured again for refits, flats and work by wire.
- Deaths before and after medicine: no usable comparison. My first one was void because I had copied the old program twice.

**still wrong**

- No student has been seen to finish, though study took one year in the trial and it ran for three and more. Study counts only as fast as places are really had, and the university had teachers for few. Look here first: people/src/studies.rs `study`, and `asked` in state/src/chores.rs, which begins at a twentieth of what a house could do.
- That vaccines, antibiotics, water and drains lower the deaths they should is read from the code and not shown by any run.
- The news says of every sickness that does not go by water that it came along the road, also when it began in the town itself. The words were there before; now more sicknesses use them.
- Nobody asks whether old walls suit what goes in: a copper smelter moved into a clock works.
- Founders (works/demand.rs) still reckon the demand for medicines and vaccines by `serves`, while homes now buy only what they need; they may count on far too much. The neighbour's `wishes` will skip cures, because these serve no want on the shelf any more.
- A works that was made into flats never ends, even if the flats fall. Flats also count as front in `Street::built_m`.
- `cure.by` names who gives a cure, but any hours of care count, whoever gives them.
- The rooms a student has (0.6) stand twice: a given in people, a constant in state/src/sums.rs.

**other crates**

- facts and matter: `cure`, `sickness`, `study_years`, `within`, `BuildPart::shell`, `Travels::Signal`
- board: LivesOn::Study and LIVINGS (lists by way of living are now seven long), WorksLine::walls, Call::TakeWalls, What::Graduates, LivingLine::students and away
- building: walls that stand come off the bill of what goes inside (begin.rs)
- cost, trade, ways, world: a good that travels as a signal, copied line for line from wf_02689fa0-14e-1 so that the two should merge
- record, views, screens, scene, app: the seventh way of living, old walls, high schools, the two figures, coin to people in edits

**pictures**

- C:\Users\wilso\AppData\Local\Temp\claude\s\788085012346\scratchpad\later-life\pics\town.png

**for the manager**

- Merging with wf_3f8cbf24-391-1 (first day): I tried it, it builds, and three files clash. people/src/life.rs: keep both lists of imports. words/en/record.toml: keep both. people/src/learning.rs `draws`: a child may begin if the school before university is behind it OR somebody here lives by the trade, and no university takes one who cannot read. Two places then need a hand: towns/src/lib.rs `out: [0.0; 6]` becomes `[0.0; board::LIVINGS.len()]`, and people/src/usual.rs `kit.schooling` becomes `kit.schools[crate::kit::FIRST]`. Git recorded my answers for the three files and may offer them by itself.
- Treaty numbers clash: mine are 63 to 66, the first day has a 63 and wf_02689fa0-14e-1 has 63 to 67. Renumber mine.
- The branch wf_02689fa0-14e-1 was not merged with mine as a trial. Its shelf.rs and demand.rs touch what cures change.
- Before this is called finished, one run in a region that feeds itself should be read for four things: does a student finish, does a cure lower deaths, does anybody make flats, who buys work by wire. I would do that as soon as the first day is in main, before anything new is built on it.
- The picture shows a town's card, but the blocks I added are not in the part that is visible.
- The trial planets, trial facts and copied programs are deleted; run outputs are still in the scratch folder later-life.

## What the second pair of eyes said

**verdict**

merge, with what is named left open

**head**

85a8232f77a4b9a3cec4259619726cf3dc455c97

**smoke**

passed   30.3 s  one thread and eight live the same history: 617561fc0155d8c5 on 1750-03-01
All of the 16 passed, in 66 s
(commit 85a8232, main at d02424c merged in, nothing uncommitted; C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/later-life-eyes/zz-check.txt)

**refuted**

- 'No student finishes because the university had teachers for few.' Three other causes, all in the code. The students of a town are one group that came to market once a month, so three weeks of lectures in four went unsold. What they bought was shared out evenly, so ten students with places for five all learnt half as fast and were sent home. And a place that the law pays for whole costs less than the smallest coin, so a few students could not bid for it at all.
- '109 students when the law pays for all, 3 when it pays for none' does not come again with few students. At a price of nought my first trial had one student at a time and none of them ever had a place (had 0.00 for four years), while those who paid did get places. It holds only where so many come that their bids add up to a coin.
- 'Vaccines and antibiotics are bought as far as anybody needs them.' True only once somebody sells them. With cures off the shelf the homes no longer said on Board::wishes that they want any, and founders read nothing else for a good that is new. After the merge with main nobody would ever have made the first. The report says 'the neighbour's wishes will skip cures' and does not see what follows.
- 'A town's card is to say what keeps its people alive.' It said it wrongly. The share of people who had each cure was drawn as a bar of parts of one whole, so a town where one in a hundred had seen a doctor and two had been cared for would have shown a third and two thirds.
- 'The rooms a student has (0.6) stand twice' was half of it. The whole living of a student stood twice, 1.3 bare livings in people and again in state as GRANT.
- 'Smoke tests: all 12 passed at 64db9f6': true then, not true once main was merged. Eight new goods and builds had no small picture and the test failed. Mended.
- The region in the report (49,000 people, 18,200 after a year) did not come again with the settings it gives. Main at that commit had 191,700 people and 54,400 on the mean of 1751. The conclusion, that main starved by itself, held. With today's main it no longer does: 189,000 people in 1750, 178,500 in 1755.

**held**

- A cure lowers deaths only where it is known, had and given, and no others. Shown in runs for the first time. Taught but not to be had: reach 0.000 and the danger of dying unchanged. Sold but not known: no effect. Known, cheap and with many hours of care: in Osricwood in 1751 antibiotics reached 0.87 of the people and the danger for the young stood at 1.20, beside 1.62 in the same region, the same luck and the same goods without the knowledge. The cures were made at a bench in trial facts.
- A sickness goes from town to town along the ways. In plain facts throat fever began in Stenwood on 31 May 1754 and came to Hollowshaw on 28 June and Amberholt on 16 September.
- Work by wire: who buys it was named as not seen, and I saw it. In facts without the line, the screen and the ideas, works, merchants and banks bid for clerks' hours in three towns, works got them, and the price was the same in all three.
- Old walls: refits happen in plain facts in almost every run of five years or more. The card of such a works says 'In old walls: Workshop of 1752'. In eleven works of one region the sum for flats was right to say no, since 45 to 95 rooms in a hundred stood empty.
- What follows a yes to flats, which was untested, holds together. I forced it in a trial build: the walls were paid for, ten flats were built in Brightkraal, and the books balanced to the end of 1760. Another lot, in Stonygarth, was never heard of again.
- The same comes out twice. Seven years with the same marks on 8, 8 and 3 threads, and a world put away and taken up every 40 days for 1,500 days, and every 25 days for 900 days with students in it, was the same to the last number.
- An outbreak is told once, bowel fever alone goes by water, and clean water and drains each take their own part: read in the code. No run had mains or drains, so what those two do to deaths is still only read.

**mended**

- BLOCKED EVERYBODY, in main as well, in a commit of its own (state: 'A council goes on hiring'). A council took every purse opened for it as its own, also one in another town where it had come to own something. From then on no stall of its town could reach its coin, and it never hired a clerk, teacher or road mender again, within two months of the first day. With this mended the first school that a law asked for opened (Amberholt, August 1756).
- Students finish. They come to market every week, whoever came first has a place whole, nobody sets out where others wait, whoever has had no place for a year goes home, and a place that costs less than a coin can be had. In the last trial (trades of 3 years of school and 1 of study, 194,000 people) students finished from September 1751 on, and one of them settled in another town.
- Homes say what they would give for a cure that nobody sells (cures::wish). In plain facts with the vaccine taught, the first vaccines were made and sold in Amberholt in February 1751.
- The card of a town gives each cure a line of its own. The two town cards, this one and that of the builder of own ground, are one card.
- What a student lives on is said once, in cost, for the family and for the law.
- A fever that began in a town is no longer said to have come along the road. The news of one student finishing reads right. The dead number IMMUNE_YEARS is gone. A group that takes in another keeps what both have had of every cure.
- Main merged three times: own ground, the plan of the first day, losses, ways laid, land and herds. Treaties are now 91 to 94, World::FORM is 12, the new goods and builds have small pictures. A child of a learned trade is not taught its university years twice beside a master. OPEN.md says what is weak.

**left**

- With the real learning times nobody studies. A learned trade asks for six or seven years of school before university, hardly anybody has them in 1750, and in no run with plain facts did one student set out. Every run with students has shortened trades and mostly a university by a changed number.
- A works made into flats never ends, even where the flats were given up or have fallen. If a founder and somebody who lets rooms want the same walls on one day, the second pays and does not get them.
- Nobody asks whether old walls suit what goes in: a charcoal furnace moved into a coach works.
- The post of a university teacher was not filled again after a year or two in several trials, and students then waited in vain. Whether that is the council, the wage or the made-up facts I did not find out. One trial after the council was mended still showed it.
- school laws: I ran none, to twelve and to fourteen. Before the council was mended nothing was built in seven years; after it one school in seven years. That such a law costs hands at home and changes who does office work later has not been seen, and no high school was ever built.
- The state sets its taxes for student grants without the rent of their rooms, and pays them with it: a small sum short.
- A cure can be given by any hours of care, whoever's they are; `by` in the facts names the service and the code does not look at it.
- `iso-run view --edits` does not live the same history twice (150,000 to 163,000 people on the same day from the same line). Without edits it does. Older than this branch, in app or game.
- Not measured: what refits, flats and work by wire cost in time. In a year of 13.5 s, with other builders at work, people took 2.6 s and works 1.0 s.
- office_work, banking_insurance and law_accounts are made and no fact names a buyer for them, so offices of the first day die and are refitted. Another builder's piece.

**missing**

- Foul ground and its cleaning.
- A dead line that becomes a path. A dead works falling down is as it was before.
- Part (5), following each late thing from idea to works to buyer to effect: not done. From the facts alone every late good I asked for has a buyer (lorry, processor, server, network gear, AI work, laptop, battery). Whether containers, motorways, robots and AI models ever begin in a living region nobody has looked at.
- The start in a later year, for looking at late things: left out, as the report says it was told. Until it is there no hospital with a cure of its own, no work by wire and no antibiotic can be seen without made-up facts.
- Care homes with their staff: nothing was changed or looked at.
- What work by wire does to where people live: not seen.
- What each law on schooling really changes: see under left.

**pictures**

- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/later-life/pics/town.png (the one the report names: a town's card in February 1750; the new blocks are not on it, as it says)
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/later-life-eyes/pics/stenwood_card.png (the card's new block as it was: a bar of parts, wrong)
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/later-life-eyes/pics/card_b_cut.png (the same block after the mending)
- No picture of a refitted works from outside. Two tries, walls_262.png and walls_485.png in the same folder, show other works that are gone. Its card was read as text only, so that the scene draws the old building is read from the code.
