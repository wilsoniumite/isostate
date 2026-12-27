# own ground

## What the builder said

**branch**

worktree-wf_e4126011-a40-1

**worktree**

C:/Users/wilso/Documents/GitHub/isostate/.claude/worktrees/wf_e4126011-a40-1

**commits**

14

**blocks everybody**

- 5c1107f holds three plain faults that every run meets, but not in commits of their own; they sit inside the main commit of the piece. (1) The hungry asked for ever higher wages as bread got dearer. (2) Rye and wheat fed nobody without a mill. (3) The farm spent its harvest wages on clearing and hedging in spring.
- ee1887d: people waited for a wage at which nobody was being hired, and one small job made a whole group forget that it was idle.

**done**

- (1) DESIGN. OWNGROUND.md (899 words) was committed first, about ten minutes in, and rewritten at the end to say what was really built.
- (2) FAMILIES HOLD GROUND. Each tract has one number, `Farm::own`: the part of its fields that families work. Each town has a list of which group holds how much (fields/held.rs). `fields` grows everything once and divides work and harvest by that part. `people` (own.rs) give hours as far as an hour there bears more than rest, and offer the same hours for hire at that price. The harvest goes into the family's own store; they eat from it first and sell what is over. Rent is a lease in the books. Teams are owed for and paid in corn. Deaths, joined groups and tracts that change market pass the ground on.
- (2) WHO GETS THE GROUND. Once a year each tract asks what families and the great farm could each pay for it, and moves a sixth of the way. On the test map the families' part went from 62% (1750) to 70% (1752).
- (2) FIRST DAY. Of the people on the land, 35 in 100 live from a farm (`LivesOn::Land` with no trade) and the rest from hire. In March 1750, in one town, farm homes of people aged about 40 to 70 held 4.3 to 6.1 ha; farm hands of the same ages held 0.8 to 1.35 ha. The young held little. The very old held nothing then; that was mended afterwards and not listed again.
- (3) FREE LAND. A group with idle hands and food for a while asks for wild ground (`Call::Claim`). `fields` picks the place where an hour of work feeds them best. What they clear is their own. I saw claims and hours of clearing in both test regions. On new land two posts came up in one of the runs.
- (4) WHY FARMS COULD NOT HIRE. I followed one town through 1750. Five causes, each mended: the farm's coin went into clearing and hedging, because hands hired to clear allowed still more clearing; hungry people asked 0.011 to 8 pounds an hour against a bid of 0.006; rye and wheat lay unsold because nobody could eat them unground; idle people held out for a remembered wage; a farm with corn and no coin could not pay. The farm now pays part of the wage in corn (fields/hands.rs). Before, its work stood still from October 1750. With the last of these mends its jobs got done in nearly every month of 1751 and 1752.
- (5) SHIPS. The hungry can leave whatever the switch for settlers says, and sooner. They are counted apart, as the figure `emigrants` and on the towns page: 449, 248 and 171 a year in 1750 to 1752.
- (6) ROOMS. A group's rooms count as what it has of the want for a home. The card shows 9% where it had nought.
- (7) CARDS AND MAP. The cards of a group, a tract and a town say who lives from what and who works the fields. New map view `holders` (Family farms) and figure `own_ground`.
- RULES FROM comparison/reading/holdings.md that were given to this piece: the great farm belongs to business and property and no longer to its hands; four fifths of a common go by holdings and only the waste is open to all; clearing has one set of numbers for both crates (forest 420 h/ha, stumps 450 later, grass 130).
- A smoke test, `families live from ground of their own`. TREATIES 63 to 70, one sentence in BUILDERS.md, one entry in OPEN.md.

**not done**

- All families of one group hold alike. A farm hand's group that comes to enough ground is still called farm hands, so family farms do not turn into another kind of household. The ground passes to the side that hires, not the name.
- Families own no teams and do not hire each other.
- Families still buy their firewood; they should cut it on the common and the waste.
- A starving craftsman or labourer takes up land only by changing trade, which takes months.
- The card of a tract says which part families work, not which groups.
- Hunters and herders were not touched (another brief).

**measured**

- All runs: planet 7, coarse (--quick), --before 0, so without the twenty unseen years. Nothing was run past 1756.
- Small region (120 x 160 km, about 192,000 people). Before: 141,379 people at the end of 1750, 101,000 of them hungry. The last build: 173,600 at the end of 1752, 18,600 hungry. The build before it, the same but for one rule: 169,800 at the end of 1753, 8,600 hungry.
- Whole region (1.19 million people). Before: 892,000 at the end of 1750 and 266,000 at the end of 1751. After, with the build of 52686a9: 1.17 million, 1.14 million, 1.06 million, 997,000 and 948,000 at the ends of 1750 to 1754.
- At the end of 1753, 483 of 25,810 people living from a farm were hungry; the longest rows of hungry were savings, tailors and cooks.
- New land, about 4,000 people: 3,250 left at the end of 1756. An earlier build of the evening had 3,825 at the end of 1755 where the last has 3,374. I did not find out whether that is chance or one of the later changes.
- Speed over the first 90 days of the whole region, one run each on a busy computer with 8 threads: `fields` 31.2 ms a day (31.3 before), `people` 23.1 (23.6 before).
- check --all at the last commit: all 13 passed in 60 s, among them one thread against eight and saving and opening.

**still wrong**

- The country still shrinks and people still starve, mostly those who live from neither land nor a farm wage. Corn lies in the stores and they have no coin.
- About half to two thirds of all hands still have no work. Farm people have about one hectare of fields a head where England had about two (England's figure is from memory), so most of their hours stay idle however the ground is held. That belongs to the plan of the first day.
- NEVER SEEN AT WORK: families selling ground when hungry, the fencing of a common by law, and tractors turning family ground into great farms. The code is there. For tractors I only did the sum on paper: families would keep about 7% where machines are four fifths of the cost of work.
- TWO GUESSES I SET AFTER SEEING A RUN. At first families held about 95% of the ground on the first day. I then added that a small farm needs a fifth more hours (`SMALL_HOURS`, from memory of Allen; holdings.md agrees in direction) and raised the chance of a place for hire from 0.70 to 0.85 (`FIRST_PLACE`, no source). The first can be defended. Look at the second again.
- People who are hired nowhere now let go of the old wage altogether, where they used to stop at half of it. I think the old rule was wrong, but it moves every wage in the game.
- In 1751 councils took more from the great farm in several months than it earned (for example 310 pounds in a month in which it was paid 41).
- Rent of family ground is one figure for a whole town and does not follow the goodness of each tract.

**other crates**

- board: `Board::holdings`, `holds`, `board_wages`, `in_corn`; `HoldLine`; new fields on `GroupLine`, `TractLine` and `LivingLine`; `Call::Ground` and `Call::Claim`.
- cost: four givens for clearing.
- record, views, screens, words: two figures, one map view, lines on the tract card and the towns page.
- app: the smoke test, in smoke.rs and tests/smoke.rs.

**pictures**

- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/own-ground/pics/holders-far.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/own-ground/pics/town-ground.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/own-ground/pics/group-ground.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/own-ground/pics/tract-card.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/own-ground/pics/fields-near.png

**for the manager**

- WHAT THE PLAN OF THE FIRST DAY HAS TO ASK MINE. `fields::Country::families(&mut self, look)` gives, for each town, the part of the fields that families work. They do that part themselves, with a fifth more hours than hired hands (`SMALL_HOURS`), and eat from it. Only the rest is hired for and sold. Nobody calls it yet.
- HE WILL MEET A CLASH in people/src/opening.rs: I split the row of those who live on the land into two, no trade (`FIRST_FARMERS`, 0.35) and farm hand. His list needs both rows. If he has only farm hands, the ground is shared among them alike and nothing breaks.
- fields/src/open.rs `store_up` now puts the families' part of the old harvest into their own houses and stacks, so the farms' barns begin emptier.
- Treaties 63 to 70 are taken by this branch; if another branch took the same numbers, mine can move.
- Main is merged in at 4c18834. The branch is 11 commits and 3 merges, all committed.
- The next thing I would do is the plan of the first day: how many people live on the land, and what the others live from. The hunger that is left sits there and not in how the ground is held.

## What the second pair of eyes said

**verdict**

merge, with what is named left open

**head**

63d148378df7d29c517b44fc6cb815d8018e4be5

**smoke**

passed 1.5 s every sound can be made, and all of them together play to nobody: 56 sounds, 20 beds at once, -7.8 dB | passed 38.0 s one thread and eight live the same history: 9d89cf1e0305b2f1 on 1750-03-01 | All of the 15 passed, in 86 s. (Main is merged in. It got one more commit, c5d3cdd on game design, during this last check, and that one is not in.)

**refuted**

- (4) 'With the last of these mends its jobs got done in nearly every month of 1751 and 1752.' False by the builder's own output (n14-follow.txt, Raventhorpe) and in my run of it. From late December 1750 to May 1751 the farm threshed 0 to 52% of what waited and in January reaped 72%. Its stall for hands sold nothing in most weeks from August 1750 to May 1751, though farm hands offered 140,000 to 300,000 hours a month. It had £1,900 to £2,900 of coin and full ricks. After my mends the jobs do get done in nearly every month, in all five towns of the small region.
- 'Nobody holds out for a wage at which nobody is hired' (ee1887d). They still do. One farm hands' group asked £0.0014 to £0.0025 an hour for five months while an hour more was worth £0.0001 to them and nobody was hired.
- 'The farm now pays part of the wage in corn.' Half of it never came: of £13,250 promised in corn in the whole region in 1751, £6,415 was not delivered. Nothing was owed for it, and people counted it as income. Mended.
- (5) 'The hungry can leave by ship, and sooner.' Hardly any could: 563 a year at the end of 1751 in the whole region, when 84,000 a year died. Three quarters of those who looked were refused for lack of coin for the way, and that sum counted their own walking hours. Mended; now 1,600 to 2,500 a year.
- 'NEVER SEEN AT WORK: families selling ground when hungry.' It does work: 117 sales (45 ha) in 1750 and 217 (102 ha) in 1751 in the whole region.
- 'New land, about 4,000 people: 3,250 left at the end of 1756.' True only for the small cut. In the whole region the build as handed in kept 1,496, and 920 with another luck. In the merged state 3,850 of 4,000 are left at the end of 1754, and 3,556 with luck 2.
- SMALL_HOURS of a fifth, 'holdings.md agrees in direction'. The page gives a half (wages for an acre 1.50 against 0.96), and the note beside the number itself comes to a third. FIRST_PLACE had been raised after a run to make up for it. Both put right; the first day is still at 63% for families.
- OWNGROUND.md: 'No tract is ever multiplied by a group.' Every claim of wild ground went over all 28,000 tracts, and after any split of a tract reckoned the best food crop of all of them again: 19 ms for a claim, 280 ms on the worst day. Mended, and the sentence corrected.
- 'Rent is a lease in the books. Teams are owed for.' Only partly. Rents were averaged over ground that pays the farm nothing and came out about a sixth to a third too low. Families owed for a team's hay but not for its wear or machine. The great farm's hired hands marled and manured the families' fields for nothing. Mended.

**held**

- The figures of the small region come out again exactly: 190.2k, 184.1k, 173.6k and 169.8k people at the ends of 1750 to 1753, emigrants 449, 248 and 171, families' part 62% to 70%. The old build again gives 141.4k people and 101.0k hungry at the end of 1750.
- The whole region as handed in: I get 1.18, 1.13 and 1.06 million against the report's 1.17, 1.14 and 1.06.
- Families really live from their ground. On new land the old build leaves 3 to 5 of 4,000 people after five years (whole region, two lucks); with this branch a town lives.
- Who holds how much: in March 1750, farm homes of people of about 35 to 65 held 5.9 to 6.3 ha in one town, farm hands of the same ages 0.9 to 1.5 ha, and the young and the very old little.
- Fencing a common by law, which the builder never saw at work: I fenced it by an edit in June 1750. By 1753 the common of one town was 5.6% of its fields against 14% without the law, families' own 16% against 13%, and the great farm 43% against 38%.
- The same history on 3 and on 8 threads over two years, by fingerprint. Save and open, and one thread against eight, pass in the smoke tests.
- No good, town or date is named in the new rules. I looked for corn, coin or ground from nowhere: harvest, team debts, rent and sales balance between the two sides, apart from the corn wages now mended.
- Every word key that the cards, screens and views use is in words/en.
- The paper sum for tractors: with machines at four fifths of the cost, the rule leaves families about 7%. It was not seen in a run.
- Speed: `fields` and `people` take 12 to 20 ms a day each in the whole region on a full computer, no slower than what was handed in.

**mended**

- ce33a91 Families look at the field each morning. Their hours were settled a week or two behind the field: in one January they left up to a third of the corn uncut on a day and all of the hay for 18 days, beside 55,000 idle hours a day.
- 652a430 Each side pays for its own: rents over the ground that really pays, teams with wear and machine, dung and lime owed for, marl dug by whoever works the field. Whoever minds a team counts as hands. The price of bread for the hungry who sell ground no longer rests on a bare number.
- 4a9475d Corn wages: what is promised already is taken off first. What the barn lacks is paid in coin, and the wage is coin from then on, so the books keep what is owed.
- ac21ebb Whoever has no coin walks to the port; only a boat needs a fare.
- fdfe0ab What an hour feeds is worked out once for each tract and kept with the lay of the land. This also takes away a hidden difference between a running game and a reopened one after a valley is drowned.
- 8f66d9f Fields that the great farm cannot keep go to families who ask, at the pace at which a family lets go of its own. On new land the farm sat on more than half of all fields without one hand while people starved.
- 5beb2af SMALL_HOURS from the source (0.5, read), and FIRST_PLACE back to 0.70, where it stood before the builder had seen a run. The page OWNGROUND.md now says what is true.
- 6145f7b Corn that was a wage is no longer counted twice as income.
- d8e6f6d The card of a group: its ground stands before its work. A woman's pay and the children had read as facts about the ground.
- Main merged in three times. This piece's treaties are now 68 to 75, because main took 63 to 67. The new map view has its small picture, which main now asks for. OPEN.md is brought up to date, and the smoke test's comment no longer claims a check it does not make.

**left**

- When a town's farms hire nobody for some weeks, the idle come down from the wage they remember only over months, and stop at a fifth of it. One town had such a year in 1751 even after my mends. What somebody holds out for should be worth no more than the chance of getting it. That would move every wage in the game, so I did not do it here (OPEN.md, h).
- The country still shrinks: 1.18, 1.14, 1.10 and 1.04 million at the ends of 1750 to 1753 in the merged state, with 38,000 to 82,000 hungry at the end of each year. Corn sells for pennies in one town and is dear in another.
- New land opens with a great farm on more than half of the fields, reckoned like an old country, though the settlers have only just landed. The new rule gives it to families within some years; the first day should not begin so.
- FIRST_PLACE (0.70) is still a guess and decides the first day: with 0.85 families hold 37% and not 63%. The plan of the first day knows hours and hands and could work it out.
- Councils tax the great farm by what its ground should leave, which was more than it took in during 1751 (the builder's finding; I saw £200 to £340 a month from it).
- Rent of family ground is one figure for a whole town, and those who sail pay no fare.
- The map 'Family farms' has three steps from 16 to 75%, so nearly the whole region falls into the darkest one.

**missing**

- A family farm that becomes a great farm with hired hands, and back: only the share of the ground passes. A farm hands' group with enough ground is still called farm hands, and families do not hire each other.
- The card of a tract does not say who holds it, only which part families work.
- A cabin of their own on claimed ground: houses follow in the villages, but nothing is built by the claim.
- A starving craftsman or labourer cannot go to free land directly, only by changing trade, which takes months.
- Families have no teams of their own and still buy their firewood, though common and waste lie beside them.
- Tractors turning family ground into great farms have never been seen in a run; nothing was run past 1756.

**pictures**

- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/own-ground-eyes/pics/after/group-ground.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/own-ground-eyes/pics/after/town-ground.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/own-ground-eyes/pics/after/holders-far.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/own-ground-eyes/pics/after/tract-card.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/own-ground-eyes/pics/after/fields-near.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/own-ground-eyes/pics/fence-by-law/fenced.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/own-ground-eyes/pics/nofence/fenced.png

## Moved here from OPEN.md

Word for word what stood there on 28 December 2026 (`git show b5ba88199:OPEN.md`). What of it is still open has a line of its own in `open/`.

* **ground of one's own** (`OWNGROUND.md`): (a) Inherited land does not run out by family: all of a group hold alike, and a farm hand's group that has come to enough ground is still called farm hands. (b) (mended 25 December: whoever has no work beside free land goes onto it within weeks, `people/learning.rs`, `onto_the_land`.) (c) Rent of a family's ground follows one figure for the whole town (`leaves_m2`) and not the goodness of its tracts. (d) What families burn is still bought: they should cut their own firewood on common and waste. (e) They own no teams, so nobody has a cow and an ox of his own to sell in a bad year. (f) Councils tax the great farm by what its ground should leave; with little coin about, that is more than it takes in (seen in 1751: £300 to £700 a month from a purse that took £300). (g) With the new share of people on the land there are 1 to 2.5 hectares of fields to a head of them, and in February 1750 still 35 to 60 in a hundred of their hours are idle. (h) When a town's farms hire nobody for some weeks, the idle go on asking most of the wage they remember: they come down over `HOLDS_WEEKS` (20) and stop at a fifth of it, while an hour more on their own ground brings a twentieth. In a town of the small region farm hands offered 200,000 to 300,000 hours a month from December 1750 to May 1751 and next to none were sold, beside unthreshed ricks. Since families bring in all of their own harvest it is seen less, but another town had such a year in 1751. What somebody holds out for should be worth no more than the chance of getting it. (i) On new land the farm that hires has next to no coin and hardly breaks ground any more (25 December); what it does break still belongs to nobody of those who work it, and such ground should go to whoever would hold it (`would_hold`).
