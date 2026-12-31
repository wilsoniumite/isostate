*A reader's report of 31 December 2026: read from the code, nothing was run. What came of it stands in the commits that follow.*

# Does the country tell its story? A reading of the code, 31 December 2026

Nothing was built, run or changed. All of this is read from the code, so no screen was seen. Where I only infer something, I say so. Your list has `isolated-state-design/open/screens.md`; the page is `open/screens.md` at the root.

**Short answer.** Three parts already answer "why" well:
- why a price is dear in a town
- who uses an idea, and what keeps the rest from it
- the story page of a town

Everything about works and railways that does NOT happen is reckoned and then dropped, or printed only by `iso-run`. The newspaper forgets most of the middle of a long absence. The pattern to copy exists: `trade/src/gaps.rs:339` (`why_dear`) turns the merchants' own reasons (`Says`, `:19`) into one sentence on the page of a good (`screens/pages/good_card.rs:140-150`).

## The ten moments

**1. A works stands idle.**
- The card gives "Capacity used" (`screens/pages/card_places.rs:279`). It adds a red line only for four things: closed by you, a missing good, missing labour, dear transport (`pages/cards.rs:83`).
- If nobody buys, no line appears. The word is "Below capacity", and its tooltip says "for want of buyers or of something it needs" (`words/en/screens.toml:1071`). That is exactly the question Stella could not answer.
- The paper's "Short time at…" has a reason only for a missing good or a law (`works/src/month.rs:78-81`).
- The season can be seen but is never said. Capacity is recorded for each works by the month (`record/src/list/money.rs:31`), so the curve is in that number's tooltip.

**2. Built, and closed after two years.**
- This is one of the better trails. The card shows when it closed and why (`card_places.rs:259-264`), the founder's sum beside the next best place, and planned against actual profit (`works/src/card.rs:178-196`).
- **Fault:** when a derelict works is cleared away, that is told as a second `WorksClosed` with no reason (`works/src/ending.rs:62-71`). The head of the card takes the newest one (`card_places.rs:261`), so it then shows the day of clearing and no reason. The true reason survives only further down, in the list of happenings.
- **Dead end:** a failed firm says only "Payments missed, and more owed than everything was worth" (`ending.rs:163`).
- Small shops close with no news at all. They are only counted (`year.rs:556-563`, `:728`).

**3. A town stops growing, or empties.**
- Best covered of the ten. The story page finds the bends in its people and names up to four changes: what it sold, which buyer turned away, carriage, works, hunger, land, wage, where people went (`record/src/causes.rs:105-157`). Otherwise it says "The record does not show why".
- The trail ends at "Most who left went to X". Why X drew them is reckoned and dropped (list below).
- The end of a town has thin reasons, such as "The market was no longer worth its keep" (`words/en/towns.toml:55`).

**4. Bread gets dear in one town.**
- The page of bread with that town chosen answers very well: "In X it costs…; carriers ask 3 times what it costs them", and some fifteen other sentences (`trade/src/gaps.rs:362-424`). The price is also taken apart into its costs (`good_card.rs`, `taken_apart`).
- The news of it does not lead there in words. It says only how much was lacking (`world/src/wares.rs:501-508`), and the comment there says "Why it was lacking is for others to tell".
- With the paper narrowed to that town, this item disappears (moment 10).

**5. A railway is or is not built.**
- One that is built is told fully: by whom, the cost, what it saves against the way without it (`pages/card_way.rs`).
- One that is not built is told nowhere. The card of a kind of way has its length, its loads and what a tonne-kilometre is made of (`card_things.rs`, `way_kind`; `trade/src/card.rs`).
- Every town works out once a year why not, with 17 possible answers (`building/src/promote.rs:163`). The reason for each line that was walked is even kept (`building/src/lib.rs:355`). Only `iso-run ways` and `never` read it.
- The one way for a player to learn it is to draw the line himself with the edit tool, which is what Stella does not enjoy.

**6. An idea is known and nobody uses it.**
- Good. The card of the idea shows towns that know it against work done by it, users by size, and a bar "Why the rest do not" with six reasons (`pages/uptake.rs:63-74`). Each works lists its own (`works/src/card.rs:104-122`).
- The trail ends at "Would not pay", with no figure, though how many times over it pays is stored (`works/src/taking.rs`, `Took.pays`).
- "Within reach" for an idea nobody has yet is fair, and the card adds the mean wait (`knowing/src/cards.rs`).

**7. One town is rich and the next one poor.**
- The numbers are there: maps of wage, income and output, the list of towns, and any number on the map with one click.
- Nothing sets two towns side by side or says what makes the difference. `compare.rs` compares two histories, not two towns.
- The town's story uses its wage beside the region's only as a cause of growth (`causes.rs:148-153`). The watcher has to put it together from four maps.

**8. Wages rise over thirty years.**
- The line is easy to find. The paper tells when a day's work buys 2, 4 or 8 times the first year's, always with no reason (`record/src/marks.rs:459-472`). It never tells of a fall.
- The region's story follows the number of people, never the wage (`record/src/story.rs:38`), so no page answers why.
- `open/screens.md` is partly out of date here. The upper limit on a wage, the nearest machine, IS shown on the card of a trade and on a tab of People (`pages/people.rs:392`, `card_things.rs`, `trade`). The lower limit is not.

**9. People go hungry.**
- Red at the top of the town's card, with since when and why (`card_places.rs:96-100`, `:171`). The reason is one of five: empty stores, a dear staple, no work, no money, no food for sale (`people/src/sickness.rs:226-247`). Who feeds them stands beneath.
- That reason is taken once, on the day hunger begins, and does not change if the hunger lasts three years for another cause.
- The town's card does not say who starves. One finds them group by group. "No work" and "no money" do not lead on to the works that closed.

**10. Forty years unattended.**
- Slides stay 14 seconds, three at a time (`screens/pages.rs:469`, `running.rs:418`).
- The page of news then shows only the great items, at most four a decade (`record/src/papers.rs:18`), plus slides of the last five years. "Everything" reaches back only ten (`pages/news.rs:48`, `:63-65`). So most of what slid in 10 to 35 years ago is on no page of the paper, although the tooltip of the close mark promises "It stays in the news".
- Narrowed to a town, the paper keeps only items whose link is the town itself (`news.rs:65`; `leads_to`, `papers.rs:252`). Works that opened or closed there, dear bread and new ideas there all vanish.
- The chronicle is the nearest thing to an answer. It can be opened at any time from the page of towns, but it compares only the first year with today. A map of what is new and gone exists as well (`views/src/change.rs:155`). Nothing says "since you last looked".

## Reasons the simulation knows and does not show

**Works**
1. **Which of seven things holds a plant back:** cold, no stuff, no coin, no hands, a run does not pay, does not want to make more, works. `works/src/unmade.rs:116-122`. The file says of itself "nothing in the game reads it".
2. **Able, but not asked.** `Line.able` and `fed` tell want of buyers from want of stuff (`works/src/memory.rs`, from `:187`). `wished`, `poor` and `still` sit beside them. Only `iso-run follow` shows them (`card.rs:352-402`).
3. **Why one plant of a works was put out.** Six reasons are worked out (`year.rs:100-137`) and dropped on carrying out (`year.rs:546`). They survive only if the whole works closes. The card says "Plant standing cold", and its tooltip always blames the price, even when the plant was worn out or had no stuff.
4. **What shops and works end of,** by year and reason. `year.rs:728`, printed at `works/src/lib.rs:316`.
5. **What a failed firm owed, to whom, and what its works lacked.** `works/src/ventures.rs`, only `iso-run ventures`.

**Founders**

6. **Why a founder said no:** nobody wants it, costs more than it fetches, others make enough, no stuff, no ground, no coin. `works/src/found.rs:241, 288, 309, 436, 441`. Written down only after `unmade::listen()`, which only `iso-run wanted` calls.
7. **"Given up for want of coin".** `works/src/begin.rs:530`. I found no news of it.
8. **What stops each way of making a good in a town.** `unmade.rs:106`, `world/src/lib.rs:273`. The card of a good has a cousin of this, only for goods nobody sells, and only for three of the largest towns (`card.rs:218-278`).

**Ways**

9. **Every line thought of, with its sum and what spoke against it.** `building/src/lib.rs:263`, `world/src/lib.rs:343`.
10. **Every line that was walked, the day, and what came of it.** `building/src/lib.rs:274`, `world/src/lib.rs:351`.
11. **A company whose list did not fill.** `building/src/company.rs:605` and `:786`. I found nothing told in that file.

**People**

12. **Why a family chose a town:** pay there against here, journey, kin, rooms, fever and hunger. `people/src/moving.rs:147-166`. Only the head count by broad kind is kept.
13. **Why people changed their living,** with the figures they went by. `people/src/learning.rs:503`, only `iso-run livings`.

**Markets**

14. **Where a chain of waiting ends** ("no nails, because no iron, because no coin"). `app/src/alone/stuck.rs:69` and `:141`.
15. **Whether the hungry lack a merchant or lack coin.** `iso-run dearth`. The five reasons of moment 9 cover part of it.

`never.rs` itself is mostly 6, 9 and 10 joined with "which one price makes most of the cost" (`paid_for`, `most_of`). That last thought would make a fine sentence on any card that says "too dear".

## The five changes I would make first

Sizes are my guess from the code, not tried.

1. **One sentence at the top of a works that says why it is idle.** Move the ladder of `unmade.rs:116-122` into a function that the card, the "Short time" news and `iso-run` all call. Add "works N months of the year" from the monthly record. Add "nobody buys more: it could make 40 a week and sells 6". The first part is small: one function, one more entry in `ALERTS`, some seven phrases. The season is small to middling, because the card of `works` does not see the record, so the screen has to join the two. No history should change. This is Stella's own complaint (`OPEN.md:158`).
2. **Never lose a reason that was found.** Keep the `why` of `Step::Cold` on the plant and show it. Let the head of the card skip `works.cleared`. Tell on the paper what a failed firm owed and lacked. Small. One field more in a kept game, so the form number goes up.
3. **"Why is there no railway here?"** A block on the card of a kind of way, and of a town: the best line thought of, what it would bring and cost, and which of the 17 ends stopped it. The functions exist. It needs about 17 phrases and has to be asked off the main thread, as `card_way.rs` already does for savings, because it does a town's whole yearly sum again. Middling.
4. **A paper that holds a long absence.** Let the middle tier reach as far back as one likes. Let the town filter use everything an item names and not only its link. Then a page "Since 1840": the chronicle with a first year one can choose, opened by itself after a long run. The two filters are small. The page is middling, since `Chronicle` already has nearly all of it.
5. **A story for the wage, and for two towns side by side.** `causes.rs` asks its questions of a bend in any line, so a set for wages could be added: output an hour, price of food, share of people in works, unemployment, the nearest machine. The same questions asked of two towns instead of two dates would answer "why is this one poor". Middling to large, and the only one of the five that needs real thought about what counts as a cause.

After these I would keep a founder's refusals for some years, added up by town and good. It is the richest unused store of reasons. It costs memory and has to be weighed, because `THOUGHTS` today is one global list behind a lock.

## Would three hours of watching be good?

The first hour, I think, yes. Nearly everything can be clicked, numbers open into their parts, the price sentences are better than in any game of this kind I know of, and a town's past reads like a small history. After that I expect it to thin out, for one reason: the game explains what happened and is almost silent on what did not. A works that stands still, a line nobody laid and a shop nobody opened are most of what an attentive watcher wonders about, and there the trail stops at a number, or at a tooltip offering two causes. The second lack is a thread over time. Slides pass in 14 seconds and the paper forgets the middle years, so whoever looks away comes back to a changed map and a short list of great events. What is missing is mostly not simulation. It is some dozen sentences that are already worked out every week and thrown away. I have not watched it, so how it paces, how often slides come and whether the map draws the eye are for a real sitting to say.

## What I read, and what I only suspect

**Read whole or nearly so:**
- Design pages 1, 2 and 18, `open/screens.md`, `open/FIRST.md`, the Stella lines of `OPEN.md`, both of her play reports.
- In `works`: `card`, `unmade`, `week`, `year`, `ending`, `found`, `month`, `stores`, `ventures`.
- In `record`: `story`, `causes`, `papers`, `marks`, `chronicle`, `known`.
- The screens for places, things, ways, news, story, ideas, uptake, timeline and towns; `trade/gaps`; `people/moving`; the cards of `towns`, `knowing` and `building`.

**Read in part:** design pages 16 and 19, `promote.rs`, `never.rs`, `scale.rs`, `good_card.rs`, `people/telling.rs`, `views`, `words/en`. **Not read:** government, banks, fields, sound, how the map is drawn.

**Suspected, not proven:**
- `w.lacks` is cleared for each plant in turn (`week.rs:306`), so in a works with two plants the second may wipe out what the first lacked.
- A works that has gone cold may go on saying "Runs short of…" from its last week, because a cold plant returns before that line is reached (`week.rs:255`).
- The cleared-works fault in moment 2 follows plainly from the code, but I have not seen it on a screen.
