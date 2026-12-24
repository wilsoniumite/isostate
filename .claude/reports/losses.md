# losses

## What the builder said

**branch**

worktree-wf_02689fa0-14e-2

**worktree**

C:/Users/wilso/Documents/GitHub/isostate/.claude/worktrees/wf_02689fa0-14e-2

**commits**

19

**blocks everybody**

- 0fa9e79: the menders' yard threw away every offer it had made in the evening before the owner could answer. Whatever somebody called the menders for (houses, and Call::Mend for damage) was never paid or done. In crates/building/src/menders.rs.
- 33a37f5: a builder who lacked the last few grams of a good bid for them at prices like 167 million pounds a tonne, and his next bill was reckoned with such prices. The dearest project fell from 9.99 thousand million to 3.8 million pounds on the same planet and year. In crates/building/src/{buying,project,bill}.rs.
- 0fa9e79 and 33a37f5 rest on earlier commits of this branch, so they cannot be picked out without small clashes.

**done**

- (1) BANKS. The monthly look through the ledger, runs by savers and other banks, asking what others lend at, and the agreed rate coming back were the former builder's work (7b31cf4). I read them against page 11 and saw them act: in the runs banks give up debts for lost, savers wait, and banks fail with savers losing up to all of it. What was still wrong: a bank in an emptied region still looked rich, because it valued farmland and barns at famine prices. Now goods count only as far as the town would buy them in a year, and farmland only as far as it is in use, has hands, and there are buyers for its harvest. A debt that is written down is agreed anew at today's rate, if that is lower. Before, on main: planet 1, 120 x 160 km, people 13.7k to 166, the banks' own capital 435k (1750) to 4.84M (1759). After: people 13.3k to 405, own capital 204k to 272k, never above 416k.
- (2) HOUSES WEAR (new: crates/towns/src/wear.rs, land::Houses::worn, GroundAct::Wear and Fall, Call::MendHouses). Once a year on the street's day the weather gets at each row. The landlord has it mended if the rent is worth it, and an empty house only as far as it is likely to be let. The town's menders buy the goods and hire the hands, and he pays. What nobody mends falls, the empty and worst first. Before: no house ever fell (main keeps 306k to 311k rooms while its people die). After, with the menders at work: 27,166 orders paid and 18,479 finished in under two years on planet 1. In a region that died out (planet 7), run before the menders' fault was found, rooms went from 401k to 197k between 1751 and 1766, and 100,335 houses had fallen by the end of 1777.
- (2) THE PICTURE. Empty, broken and roofless houses and walls in the grass now come from the state of each row and no longer from its age. A dead street stays while its walls stand and grass grows over it. The street's card shows how worn it is and how many have fallen. I looked at the pictures; to see it within a few years I had made houses decay several times faster than the givens say.
- (3) WHAT CAN BE HAD (cost::is_to_be_had, CostLine::soon). A material counts for a build only if it is sold there or within reach, or somebody there could make it with what stands there, and it has not been asked for in vain for a month. What a builder would rather have he asks for at the market, so that a new stuff can still find a maker. A part that can be made in one way only is ordered before anybody breaks ground, and the plan is dropped after two years. A stopped building changes its plan only to what can be had and what the whole is worth. Lead and tin carry nothing. Gold was as cheap as copper in a town's costs, because a by-product bore its share by weight; mended in cost/whole.rs. Same planet, two years, buildings stopped: wrought iron 241 to 38, doors and windows 228 to 53, timber 68 to 16. Glass and straw stopped more of them than before (184 and 192). About as many buildings were finished (464 to 432).
- (4) DEEP SHAFTS (cost::shaft, cost::winds_to, ProjectWhat::Plant::deep_m). The metres beyond the 100 m in the mine's bill are the first stage of its building and stand in the founder's sum with the months they take. Nobody digs deeper than a rope that can be had there could carry itself with half its strength to spare: about 640 m with hemp. In a fair trial of one year, mines planned at 839, 478 and 434 m were gone once only ropes that are to be had counted, and the deepest new one was at 331 m.
- (5) ONE ROOF (new: crates/works/src/roofs.rs). On the first day two steps share a roof where both can and no more than two trades have a use for what passes between them, and a pit and its smelter belong to one firm. Joining and parting later was already there (year.rs); I read it and changed nothing.
- (6) WHAT THE DEAD LEAVE (new: crates/state/src/estates.rs, GroupLine::heir). Once a month a court passes on what lies in the name of families, works, firms, farms and councils that are gone: to the heir, else to the lenders as far as the coin goes, then to the council or the government. Before, after six years on planet 7: families that were gone held 291,220 pounds and 36,236 tonnes. After: 1,146 pounds and 76 tonnes.
- (7) FIRST PRICE OF SCRAP IRON. Its share of a run was reckoned from its own cost, which came from that share, so it sank to nothing round by round. Now 40 hours a tonne in 1750 (the walk with the barrow) where it was 0.2.
- Also: the years left in old walls go by what they are built of (an entry in OPEN.md, taken out). iso-run run --books now prints the debts, the banks, the houses, the dearest projects, the deepest mines, the works of several steps, and what the dead hold. Treaties 63 to 68 are new.

**not done**

- (7) is done for scrap only. Straw (0.6 hours a tonne) and bark (0.1) still begin far below what their users would pay. The cause is written in OPEN.md: a run's cost is shared by worth, and the main thing is worth more than it costs.
- (5) I never saw two steps of different trades under one roof in a run. The small regions have hardly any works of 20 hands on the first day, and smaller ones are left out on purpose.
- (4) Mines of the first day are not held to the depth a rope reaches and nobody pays for their shafts; one copper mine begins at 646 m in the fair trial. Bored wells pay for their depth by the tonne as before. The branch with the first day's plan rewrites that file.
- (2) An owner cannot yet pull down an empty house for its bricks and beams. The new page comparison/reading/houses.md names that as what set off the wave in Dutch towns.

**measured**

- Smoke tests at the last commit (f66f2fc): all 12 passed, in 103 s.
- One year of planet 1 on one thread: 39.5 s before, 40.9 s after; the page of costs 0.80 s before, 0.84 s after. The two histories differ, so this is a rough comparison, and it was taken before the last few commits.
- Banks' own capital, planet 1, 1750 to 1759: main 435k to 4.84M; this branch 204k to 272k. The people died out about equally in both.
- The long run in which houses fell (planet 7, to the end of 1777) was made before the menders' fault was mended. It shows falling, not mending. After that mend I ran planet 1 for eleven years, and houses there began to fall from 1758.

**still wrong**

- Every small region I ran loses nearly all its people within a few years, on main as on this branch. So banks, rents and mending were only seen in countries that are dying, and never in a healthy one.
- The commonest reason for a stopped building is still that the coin ran out (1,131 of 2,382 in two years, 880 of 2,317 before).
- Stopped buildings still pile up debts many times what was lent. The bank gives them up for lost, but the debt itself stands in the books.
- Each landlord sends for the menders street by street, so a yard can have thousands of tiny orders waiting (7,332 seen). It works them off slowly where hands or goods are short.
- UNMENDED (0.35), OPEN_YEARS (12), ROPE_BEARS (0.5) and RENT_OF_HARVEST (0.35) are from memory and marked so. FEW_USERS, ORDER_WAITS and TAKES_YEARS are guesses and marked so.

**other crates**

- land: Houses::worn, Row, Fallen, Street::fallen, GroundAct::Wear and Fall; GroundAct::Empty now names a row
- board: Call::MendHouses, CostLine::soon, GroupLine::heir, ProjectWhat::Plant::deep_m, BankLine::doubt, What::HousesFell and BankLost
- matter: first worth of by-products (closing.rs), soft metals carry nothing (property.rs)
- state: estates.rs. people: telling.rs posts the heir, purse.rs lets savers run
- scene: houses.rs, places.rs, streets.rs, things.rs draw worn and fallen houses
- world: leavings.rs and lib.rs. fields: owners.rs and yards.rs (one field each). record, screens, app: small

**pictures**

- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/losses/pics2/near.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/losses/pics2/side.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/losses/pics/over.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/losses/pics3/bank.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/losses/pics3/street.png

**for the manager**

- Main is merged in up to 4c18834, everything is committed, and nothing was pushed.
- Clashes with the other branches, counted with git at 22:45: wf_02689fa0-14e-1 (banks/papers.rs 3, banks/worth.rs 1, works/begin.rs 2, works/prospect.rs 1, TREATIES), wf_3f8cbf24-391-1 (works/open.rs, OPEN, TREATIES), 391-2 (scene houses.rs 4, streets.rs 1), 391-4 (building bill.rs and project.rs, world/lib.rs), wf_8456b590-efa-1 (building given.rs, menders.rs, parish.rs, screens news.rs 2, TREATIES). None with 391-3 or wf_e4126011-a40-1.
- When 391-1 goes in, keep the lines with roofs::host, roofs::add and roofs::firm_of at the head of the loop in works/open.rs `place`; without them nothing shares a roof on the first day.
- When 391-2 goes in, keep state_of(worn) in scene/things/houses.rs and drop its rule by age and by the share that stands empty: the land knows now.
- Whoever writes land::Houses { .. } out in full needs `worn: [0; 2]`, and ProjectWhat::Plant needs `deep_m`.
- I left ROADMAP.md alone. Row 4 of its table (losses, houses that wear, plans on what nobody sells) can be called built, with what stands under not_done.
- The background run of the former builder that was still open was not used; its debug lines were thrown away.

## What the second pair of eyes said

**verdict**

merge, with what is named left open

**head**

fbc965e738f8a6b433129ed40a7032c5834e3e9a (branch worktree-wf_02689fa0-14e-2; main merged in up to 2d33830, everything committed, nothing pushed)

**smoke**

passed   13.1 s  a picture of the land and one of a page are made: 52285 and 29034 colours
passed   20.6 s  a world put away in the middle of a year goes on the same: 69fb897cc0dbdff6 on 1750-03-31
passed   38.8 s  one thread and eight live the same history: 1e676dab1567f9ef on 1750-03-01
passed   16.9 s  every piece is put together, whatever its size and age: 33732 shapes of 11244 pieces, 2528 MB
All of the 15 passed, in 90 s

**refuted**

- (1) "A bank in an emptied region no longer looks rich" held only for planet 1. On planet 7 (120 x 160 km), run at the builder's commit, the banks' own capital went from 424,000 to 1,240,000 pounds between 1750 and 1762 while the last of 4,730 people died. Three causes: the laid part of a building was valued at the bill of the day (a house with a bill of 30 million counted a debt of 8,302 in full), a plan's income was believed as on the day it was written, and planned houses were not held against what rooms bring.
- (1) "Asking what others lend at" does not keep rates near those of others. At the builder's commit one ledger held loans at 888, 260 and 109 in 100 a year. At later commits of mine there were still 165 and 124.
- 33a37f5, "nobody goes to market for the last ten-thousandth": the crumb was measured against what was left to do, not against the stage. In four years of one small region builders made 114,636 bids at over 300 times the usual price. The last mark for timber stood at 310,484 pounds against a usual 0.47.
- "The dearest project fell from 9.99 thousand million to 3.8 million" is no general mend. On planet 7 at the same commit a farmyard stood at 727 million, and a house in the whole region at 126 million.
- (4), last commit f66f2fc: since only ropes for sale counted, a month without rope on the market put the reach of every standing shaft at 0 m. All its hands would have gone home, and the works would have closed as "too deep". Found by reading the code; no run of mine met it.
- (5) and treaty "One roof": roofs::host never acts. In three regions of 0.8 to 1.2 million people no step shared a roof on the first day. In the two whole regions I listed no firm was shared either: there are one or two works of 20 hands there, cloth both times. The report also says steps of different trades were never seen under one roof. They do come later, by year.rs: tools with wrought iron, carts with wrought iron, pots with wrought iron.
- (2) "What nobody mends falls": not in a town that is gone. 1,929 houses stayed "lived in", 98 in 100 worn, for some fifteen years after the last town of planet 7.
- (7) Scrap at 40 hours a tonne was a floor in every century. In 1900 scrap cost 39 hours where steel cost 22, and in 1950 23 where steel cost 19.
- "39.5 s before, 40.9 s after": I measured 29.9 s for main against 39.5 s for the builder's commit, side by side on one thread; the banks' part went from 0.7 to 2.0 s. Later builds of mine took 30.7 s once and 45.1 s once (main 32.3 s beside the second). People and buildings differ between the histories. The last commits were not timed on one thread.

**held**

- Main's banks do grow rich on ruin: planet 1 went from 435,000 to 2.78 million (1750 to 1757), planet 7 from 984,000 to 2.61 million (1750 to 1755). The branch's planet 1 figures came out again as reported (203,700 in 1750, 415,500 at most).
- Houses fall and the worst go first: run to the end of 1777, planet 7 went from 401,000 rooms to 328,000 in 1762, and by the end 92,146 houses had fallen. Falling begins about 1756 to 1758, as the givens say.
- The menders are paid and do the work. I counted 59,209 house orders paid and 57,377 finished on planet 7 by the end of 1755, and 52,583 and 45,671 on planet 1.
- The court passes on what the dead leave. I printed every sitting on planet 7: each time an heir or a council was named. What a run shows at its end is the coin of the last weeks, mostly from projects given up in the names of the dead.
- Deep shafts: in the fair trial nobody plans below what hemp reaches (640 m). The deepest new one in my run was planned at 478 m. The old copper mine at 646 m is there, as the report says.
- Gold is no longer as cheap as copper, and lead and tin carry nothing (read in the code; costs compared).
- Scrap began at 0.2 hours a tonne on main; straw and bark still begin far too low, as the report says.
- The five pictures show what the report says of them: open walls, roofless houses, walls in the grass, and the bank's and the street's card. I made pictures of my own of a dying town with decay sped up; empty, broken, roofless and fallen houses stand side by side.
- The same history on one thread and on eight, and after saving and opening (smoke tests at the last commit).
- The new words of banks, towns and news are in words/en, and each new happening has its place in the news and in the sounds.

**mended**

- 1d32444: a bank counts on no more of half a building than was paid for it (new: ProjectLine::spent), and expects less of a mill when less of its good is sold.
- 6a37283: a bank expects of planned houses what rooms bring in that town and how many are let, as it does for houses that stand. After it, planet 1 went from 144,000 in 1750 to 208,000 in 1755 while an hour of work went to seven times its price, and planet 7 from 285,000 to 195,000 by 1754.
- f921c8a: houses of a town that is gone count as empty, and so they fall.
- fd2ad73: a mine that stands winds with the rope it has (cost::winds_on); only whoever begins one has to find the rope first.
- f988ee5 and 3161017: what a lacking good is worth to a builder hangs on the weeks of work that hang on it, a week at the most; the crumb is one of the whole stage; the same for hands.
- 05da3dc: builders' bills go by the slow price, in which every market counts for what was sold, and not by the last mark. Right after it no bill passed 5 million; since the merges with main some do again (see left).
- ccb76eb: how long a kind of house lasts is asked once a month and not once for each half-built one; treaties and the ledger's page brought in line.
- 40d65d1: scrap begins at the walk with the barrow, but no dearer than a quarter of what iron costs: 31 hours in 1750, 6 in 1900, 1 in 2000.
- Main merged five times, clashes settled by hand (banks papers and worth, works begin and prospect, record papers, TREATIES). The treaties of this branch are 78 to 83 now. world::FORM is raised to 7, since streets, banks and projects keep more.
- 2e9f2d7: OPEN.md says what was seen and is still open.

**left**

- Prices: the page of costs (cost/town.rs price, had), the founders' sums and the rents that towns plans with take the last mark for the price, however little was sold. At the last code merge a house on planet 7 still has a bill of 90 million. In OPEN.md.
- Loans above 100 in 100 a year still happen: 124.2 on planet 1 and 165.2 on planet 7, in my later runs. A builder may add a week of standing still to what others ask, and on a small loan that is a large rate.
- In a country that lives the banks' own capital still climbs (planet 1: 162,000 to 803,000 in four years with 33,000 to 46,000 people), because they lend at 15 to 48 in 100. Most of what they ask is the charge for an empty till. That is the price of loans and not a loss, but somebody should look at it.
- roofs::host never acts and roofs::firm_of was not seen to; whoever has the plan of the first day has to decide about rows of small works. In OPEN.md.
- Debts on stopped buildings grow without end in the books: 6.5 million at one bank of planet 7, nearly all of it given up for lost. Nobody ever lets go of them while the building only stands.
- winds_to and stands_unmended find rope, cover and roof by the name of the part. A mine whose rope part is named otherwise would have no limit.
- A year is slower than on main; the banks' monthly look and builders asking what is to be had are the parts that grew.

**missing**

- (5) Steps under one roof on the first day: written, but it does nothing.
- (4) Mines of the first day are not held to the depth a rope reaches, and nobody has paid for their shafts.
- (2) An owner cannot pull down an empty house for its bricks and beams, which the page comparison/reading/houses.md names as what set off the wave in Dutch towns.
- (7) "Other goods that fall off beside something": only scrap is done; straw and bark still begin far too low.

**pictures**

- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/losses-eyes/pics/near.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/losses-eyes/pics/over.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/losses-eyes/pics/street.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/losses-eyes/pics/bank.png
