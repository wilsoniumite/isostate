# one_holder: every fact held once

**The goal it serves:** none directly. Of 104 faults sorted on 24 December (`.claude/reports/systems_tried.md`) the largest groups sat where two parts hold one fact, or where what was promised counted as had.
**Yours:** `books`, `trade`, `fields`, `towns`, `land`, and small places everywhere. So nobody else may be at work on those files.
**Must not change:** nothing gets worse over four kinds of luck. Histories may change.
**It worked if** the second list is gone, and with it the look that kept both alike.
**Leave out:** the plan of the first day, and what becomes of a group of households when it is split or joined (`read-parts.md` in `D:/WS/isostate-work/scratch/night/findings`, a piece of its own).

Lane B, one commit each. After `own-country`, `new-ground` and `what-is-over`, which have these files open. Each part can be a run by itself.

1. **A load on the road.** The books have it in the store it goes to from the day it leaves, and trade alone knows that it is still under seal. The world has stopped of it
   twice (2d1febd1, b204dc7f). The books say what is under seal in a store and until when, and nobody can sell, eat or pledge it. What trade subtracts by itself
   (`trade/src/house.rs`) and the check that compares the two (`trade/src/check.rs`) go.
2. **Whose market a tract belongs to.** Fields keeps `town_of` (some 80 uses) and towns keeps `sells`. They are kept alike by a call that is heard a day later, by a look at a
   thirtieth of all tracts each day (`fields/src/ground.rs`, `look_again`) and by one more a year (`towns/src/ground.rs`, `turn`). On one day a farmer and a town can choose differently.
   The ledger of the land holds it, changed by one act that fields puts on the tray for farmed land and towns for the rest; everybody reads it there. Whatever is told by town
   (births of the year, purses, stores, places at work, leases) goes along by one door when it changes. A smoke test: a village that gets a market has the same
   people, corn, coin and children the evening before and after.
3. **Whose a field is** has four answers: the ledger of the ground, one share a town in fields, the leases in the books, and what families hold. Say what each would lose if the
   ledger alone held it, and try it on one town. Stop with a plan if it takes more than a day.
4. **From which year farms know a thing.** `fields/src/taking.rs`, `learn` and `at_first`, goes by the year in the facts and not by the one that the player has moved (`EditWhat::IdeaYear`).
   Small, and a player can see it: it can go first.
5. **Three words for everybody who writes a sum:** meant, promised, had. Only what is had can be eaten, spent or lent. BUILDERS.md has the rule. Go through income, stocks and coin as
   people, works, state and banks count them, and give each figure the word it deserves in its name. Names only: this one is lane A.
6. **A run stops for whatever is scarcest.** `feeds_itself` mended the meal. Look through all callers of `BookAct::Run` that take several things at once which do not need one another
   (menders, building sites, farms and their yards, council halls), and make them runs of their own.
