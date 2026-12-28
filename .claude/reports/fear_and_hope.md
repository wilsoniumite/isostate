# fear and hope

## What the builder said

**branch**

piece/fear-and-hope

**worktree**

D:/WS/isostate-work/copies/fear-and-hope

**commits**

28

**blocks everybody**


**done**

- IN SHORT: fear is told and heard everywhere it was asked for, without one new guess. From town to town it changes next to nothing. I raised no weight; page 22 and OPEN.md say so and why. Hope is left as a door.
- WHAT IS TOLD (judging/src/told.rs, knowing/src/telling.rs, board::Telling). Once a week each town says, by way of living, what ran short at home and what was lost of coin that was out (loans, ventures, shares, goods on trust). Banks, firms and shops are told by those who live on business. What the market lacked, good by good, and how often works had no coin is told by all in trade. It is kept with board::Stood, so others hear it as it was when the news left.
- HOW IT COMES IN: as you proposed, it takes the place of the first belief and is written into nobody's memory. The old constants are what the old people say; those who are heard weigh beside them by the same sum, and one's own life beside both. Asked by families, benches, works, merchants, carriers, farms, banks (new ones too), founders, buyers of shares and whoever sells on trust (Board::first_short, first_lost, reckons_in_trade).
- WHAT I CHANGED IN THE PROPOSAL: at home most talk is of weeks one lived through oneself. Counted as news they would weigh twice: in the toy, families three years on their own came to fear 0.97 weeks of hunger a year instead of 2.05. So of weeks somebody has seen, only that they went otherwise for others is news. With that, whoever has a full larder among the hungry absorbs half of their extra fear after ten years of his own, and less later. That is Stella's sentence, without a number.
- DOES IT DIE OUT (comparison/toys/fear-told.py): I kept 'told is what was lived through'. When people tell what they expect, every word comes back and is counted again: an isolated valley's fear falls from 4.3 to 0.3 weeks a year in one calm year, and after one bad week in a new town people reckon with seven times the hungers the old people speak of. Stopping that costs one more guess. Neither way can ring or grow, since everybody has a mean.
- THE SECOND LOOP (e), looked at first. A third to a half of all that was wanted in vain was only to lie in a store. Bids for the store are marked now (market::TO_KEEP, on a slip of their own; WareLine::kept, to_keep) and no longer count as run short. Four years, two planets, four kinds of luck: no difference I can tell (planet 7: 14,800 deaths of hunger with it, 15,300 without). It was a loop, and a weak one.
- WHY THE FIRST FORM DID NOTHING: a farmer of 1750 has 6 words in 100 from other towns, those words include the calm years, and at home everybody stood at the same dear stall already, so the market had frightened him before he heard anything.
- TO BE SEEN: map views 'Fear of hunger', 'A fright on its way' (arcs from the hungry town as the news arrives), 'Bread in the larder' and 'Fear of losing coin', each also a figure on the timeline. Cards say whose fear it is, e.g. 'for 25 weeks, since word came that it ran short in Swallowton in 1750', or 'since others here ran short of it'. A bank's card says what others lose. In the weekly pictures the hunger of Lianagrove reaches Eelbridge by 1 December 1750 and the other four towns by the 8th.
- iso-run fears: a sheet by town and week, --talk nobody or home for a history to lay beside it, --whose, --moods. One smoke test more. Two treaties without numbers, rows in README and ARCHITECTURE, pages 22 and 23, OPEN.md.

**not done**

- Hope. bold_founders was not in main when I last looked (04:20). The door is described at the head of judging/src/lib.rs: one more figure of Risked, told and heard by what is there, moving Temper::hopes_of. On that branch hopes_of already says where it would be multiplied in.
- Whoever is cut off by ice or a range stays calm: not tried by itself. What does not reach somebody is not in the sum, and that is all I can say.
- No sentence in the News for a fright, since none was large enough to tell.
- Savers whose bank failed, merchants' losses on the road, and bills that came out dearer are told to nobody (the last are known everywhere at once, as before).
- The histories on harvests, moods and banks were not run again with the last form. After them came changes meant for speed, a small correction on goods on trust, and four merges of main.

**measured**

- Small regions (--quick --cut 120,160 --before 0). Planet 5 unless said.
- SIGN 1, larders next door: NOT SEEN. Harvest of the largest town at a tenth in 1750 and 1751, four kinds of luck, three years. Its people reckon with 4.1 to 5.6 weeks of hunger a year at the worst, 4.0 before. In 21 other towns the heard part rises by 0.0 to 0.9 days a year (one: 2.5), worth at most 1.7 days of corn.
- The same with nobody hearing anybody: 301,800 alive against 302,500 (three kinds of luck; the fourth history was lost to a fault in my own command, mended since).
- SIGN 2, a bank breaks: NOT SEEN. From 1850, six years, four kinds of luck, ten banks shut, all in two of them. From 4 weeks before to 13 weeks after, what is said of safe loans moved by -0.03 points of 100 there and -0.01 elsewhere; other banks asked 0.16 less. The bank's losses had been told before it shut (+0.04 in the 17 weeks before).
- Said to be lost on shares in 1850: from nothing to 0.4 to 0.7 in 100 a year in the mean town after six years. Three kinds of luck with nobody hearing: families fear 0.20 on shares against 0.28, banks ask 10.7 for ventures against 10.3, as many people live.
- SIGN 4, moods: NOT SEEN. How far frights go together in two towns, beyond what calm years would leave: 1750 0.12 to 0.45, 1950 0.06 to 0.08, 2000 0.14 to 0.15. With nobody hearing anybody: 0.21 to 0.47, 0.10 to 0.16, 0.10 to 0.17. Two kinds of luck for 1950 and 2000, ten towns.
- Why who_hears found 0.00: the made-up fright gives each town hungers of its own, and a mean of many such towns is calm however far one hears. In the toy, hungers half in common give 0.5 to 0.7 in 1750 as in 2000, whatever is heard.
- THE WORST (5): in 0.3 to 0.7 of 100 town weeks the houses take in much corn while it is a third dearer than usual. Half of the towns at once: one week in some twenty years. Eight weeks later corn stood at 0.77 to 0.83 of that price. At twice the usual price nobody lays in, by the rule of one_store.
- Works that hear reckon after three years that what they lack is lacking 9.7 weeks, 7.7 without; they keep 2.5 and 2.9 weeks.
- LATER STARTS, a full year, main then mine (one luck each). 1900: planet 7 469,800 and 469,600 people, planet 5 635,100 and 636,400. 1990: planet 7 839,300 and 837,300, planet 5 1.19 and 1.20 million. Lived again with the last merge: the same figures.
- SPEED, one thread: 34.8 and 35.8 seconds for a year of the small region, 25.1 and 25.8 for 60 days of all of planet 7 (24 towns). Nearly all of the 3 in 100 is the second slips for stores; telling and hearing add under a thousandth of a second a day. A kept year of the whole region: 82.1 and 84.9 MB.
- Smoke tests: all 40 passed at the last commit, in 310 s.

**still wrong**

- not there yet: hope, and what savers lose with a bank.
- small: the regions tried have 6 towns in 1750 and 10 in 2000. Moods were not looked at in the whole region; the toy with 25 towns says the same.
- hard ground: planet 5 in 1900 starves with and without the piece (134,800 and 167,000 hungry, some 54,000 deaths). Not looked into.
- not known: whether the other three in 100 of time can be had back. One slip with two amounts instead of two slips would do it, but it touches some 35 places that make a bid.
- not known: how much the piece owes to HEARD_FOR (ten years) and OWN_KIND, both guesses. No other values were tried.
- small: a family's card shows bread first now, but farm hands mostly keep less than a week of it, so I saw no card with a hunger heard from another town, only with stuff.

**other crates**

- CHANGES WHAT IS KEPT: LivingLine (lived, larder), WorksLine::broke, FirmLine and BankLine (lived, had / put_in), WareLine (kept, to_keep), GroupLine::loses has four figures, Hearing (told, heard, talk), Group (believes, lacks of each want), Knowing (lacked), Lived has a fourth row (On::Trust). world::FORM is untouched.
- market: TO_KEEP, Bid::is_to_keep and Bid::pays, Meeting::to_keep. Whoever reads Bid::days of a good now asks pays().
- world (wares, market_day, joined, standing, ear: World::talk for the control histories only), books (let_have), cost (part_had, let_have, trust::risk), banks (till, found, say), works (stores, memory, page, market_day), trade (stores, sack, purses, carrier), fields (feed), people (stores, placed, buying, making, shelf, town, group), record (list, then), views, words, drawn/pictures.toml, app.
- In people/stores.rs, shared with corn_over: lacks, tell, larder, mostly, and the card. In trade/sack.rs one line.
- Merges of main brought conflicts in cost/trust.rs (with the courts of law_and_offices), cost/lib.rs, world/market_day.rs, banks.toml and TREATIES.md; both sides are kept.

**pictures**

- D:/WS/isostate-work/scratch/fear-and-hope/pics/weekly-sheet.png
- D:/WS/isostate-work/scratch/fear-and-hope/pics/weekly-1750-12-08.png
- D:/WS/isostate-work/scratch/fear-and-hope/pics/card-works-Eelbridge-1.png
- D:/WS/isostate-work/scratch/fear-and-hope/pics/g102.png
- D:/WS/isostate-work/scratch/fear-and-hope/pics/fears.png
- D:/WS/isostate-work/scratch/fear-and-hope/pics/sheet.png

**for the manager**

- For Stella, plainly: her sentence is in the game and needs no number, but it was mostly true already, because the market frightens the neighbour before anybody tells him. Page 22's two larger hopes, a frightened next valley in 1750 and a region of one mood in 2000, do not come of hearing. Moods go together where what frightens people does.
- If the next valley is to be frightened, the honest question is whether people tell a hunger more than calm years. That would be a new rule with a source to look for, not a larger weight. I did not add it.
- The number of guesses stayed the same: none came and none went. The old ones count for less, since a region's own years outweigh them.
- Two treaties marked `new` wait for numbers: 'What one believes before one has lived through it' and 'What is bought to lie somewhere'.
- No tag ready/: the marks on store bids stand on main alone, but they mend nothing anybody would notice.
- After bold_founders is in: hope needs what a works brought beside what its founder promised. Workplace::told holds the promise and accounts.earns() the outcome. I would guess an hour of work, and the same finding is likely.
- piece/one-store-hears (a5537e21) can be dropped.
- While the smoke tests ran beside my last runs I was over four threads for some minutes. I copied the program from D:/WS/isostate-work/merge once, as main to compare with (it held main and two commits more), and changed nothing there.
- Trial planets, games and programs are deleted; printouts, sheets, scripts and pictures (75 MB) are in D:/WS/isostate-work/scratch/fear-and-hope.

## What the second pair of eyes said

**verdict**

merge, with what is named left open

**head**

eee9b61f27f79e1415cf1698636a9af98d459251 (piece/fear-and-hope; main 7611c18b with the bold founders is merged in, the tree is clean). CHANGES WHAT IS KEPT: world::FORM stands at 39 as in main and has to be raised. Two treaties marked `new`, after 217, want numbers.

**smoke**

passed   12.0 s  a picture of the land and one of a page are made: 50128 and 25543 colours
passed   13.5 s  every piece is put together, whatever its size and age: 34038 shapes of 11346 pieces, 1785 MB
All of the 41 passed, in 108 s
exit 0
(whole printout: D:/WS/isostate-work/scratch/fear-and-hope-eyes/out/check-all.txt)

**refuted**

- 'SIGN 4, moods: NOT SEEN', and page 22's 'Frights do not go together more in 2000 than in 1750'. The sign is there and it comes of hearing; the builder looked for it only in the fear of hunger, which hardly anybody has in 2000. His own printouts already held it for coin. What people reckon to lose on a pound lent on something new, with the straight line of the first years taken out, goes together between towns by 0.55 in 2000 (four kinds of luck, 0.47 to 0.63), and by 0.19 with nobody hearing anybody (0.05 to 0.33). In 1750 it is 0.11 and 0.20, in 1850 0.16 and 0.16, in 1950 0.28 and 0.22 (two kinds of luck). Lucks 3 and 4 of 2000 I lived afresh. The swings are only a hundredth or two of a point in a hundred, so no rate of interest shows them.
- 'In the toy, hungers half in common give 0.5 to 0.7 in 1750 as in 2000, whatever is heard.' That was one draw of luck, and one of its own rows said 0.11. Over six draws hearing does add something: families 0.51 in 1750 and 0.59 in 2000, firms 0.52 and 0.66. With no hunger in common it is 0.03 in 1750, and 0.10 (families) or 0.16 (firms) in 2000.
- 'Marked bids: no difference I can tell (planet 7: 14,800 deaths of hunger with it, 15,300 without).' He named planet 7 alone. His own printouts for planet 5 say 23,400 with the marks and 19,800 without, worse in three of four. I held the whole piece against main there under eight kinds of luck for three years: 3,640 and 3,500 deaths of hunger in the mean (more in five, fewer in three), 305,400 and 305,700 alive. So 'no difference' stands, but it had not been shown.
- The figures of sign 1 were from an earlier form. With the form handed in, four kinds of luck heard and four unheard: in 21 other towns the heard part of the fear rises by 0.0 to 3.8 days a year (16 of them under one day), worth up to 6 days of corn. The report said 0.9, once 2.5, and 1.7 days of corn. The verdict 'hardly seen' stands. 300,400 people live at the end, 300,500 where nobody hears.
- 'A third to a half of all that was wanted in vain was only to lie in a store': by worth it is 0.46 to 0.56 in eight histories, so about half.
- 'Nobody goes by the old constants alone any more' (treaty): whoever is in no trade himself and is offered a bill, such as a bank, still took BAD_DEBTS as it stands. Mended.
- 'A kept bid is marked for goods' was not what the code did: on hours, rooms and loans the same number means days, so a job of 30 days or a loan of a year read as 'only to be kept' on the board. Nobody read it there. Mended.

**held**

- No new guess: I read every line of the diff and found no new given. The only bare numbers are thresholds for what is worth telling (a month, a week), of which the month was there before.
- How it comes in: worked through by hand. Whoever has a full larder among the hungry absorbs half of their extra fear after ten years and less later; what he ends with always lies between his own life and theirs; his own losses are taken out of what the town tells. The smoke test says the same.
- It cannot ring or grow. In the toy, run again, 'told is what one expects' takes an isolated valley from 4.3 to 0.31 weeks a year in one calm year, and gives 7.4 times the hungers of the old people after one bad week. 2.05 against 0.97 weeks for young families also came out again.
- Hearing changes how many live by nothing: 300,400 and 300,500, four kinds of luck, three years with two spoiled harvests.
- Works that hear reckon with longer shortages: 10.1 weeks against 8.2, four kinds of luck; they keep 3.1 and 2.4 weeks.
- Sign 2 (a bank breaks) is not seen: I looked again in 1850 (8 closings) and 2000 (8 closings), from half a year before to half a year after. What is said of loans moves by less than a tenth of a point there and elsewhere. The rates themselves cannot be read, since each region has only one to three banks.
- Panic: 0.6 of 100 town weeks with hearing and 0.3 without, never in half of the towns at once in my eleven years. The builder's 'one week in some twenty years' becomes one in 32 with mine added. Eight weeks later corn stood at 0.71 of the price.
- Later starts do not empty: a second kind of luck, and once more with the bold founders on both sides, 1900 and 1990 on planets 5 and 7, eight pairs, never more than 2,000 people apart from main.
- Speed: eight year-long pairs side by side with main took the same time within the noise (for example 157 and 158 s, 98 and 98 s, 127 and 127 s).
- No town, good or date is named in a rule; no coin or goods come from nowhere; work split over threads is collected in the order of the towns; every key has its English; merchants' and works' memories read the market of their own town and never a heard line, which does not carry the marks.
- The pictures show what the report says of them: on 1 December 1750 one arc from Lianagrove to Eelbridge, on the 8th five.

**mended**

- 6b19a7e8: only goods are marked as bought to lie somewhere.
- f173fa11: a bank that takes a bill goes by what is said of such debts where the payer lives.
- 784f5cfd: the toy asks for moods over six draws of luck, for families and for firms.
- b956eb9b: the tip of the map 'A fright on its way' says which hunger it shows (bread that ran short or dear). The News told that Eelbridge went hungry for want of work while the map had no ring there.
- 8b24aea0: `iso-run fears --moods` also prints how far a figure goes together without the straight line on which it climbs everywhere from the first day.
- d8698b50, 486c8053, eee9b61f: page 22 and OPEN.md with the figures of the last form: moods about coin, the harvests, planet 5, the later starts, and that whoever hears less of a hungry town is calmer.
- Main merged three times, the last with the bold founders (conflicts in TREATIES.md, alone.rs, board/pages.rs, people/telling.rs; both sides kept). The door for hope in judging/src/lib.rs now names what is there.

**left**

- What an hour buys at the end of 1990 was a quarter to a third less than in main in three of six pairs (1.25, 1.60 and 1.61 where main has 1.91, 2.26 and 2.14) and alike in the other three. It is the price of one day and may be chance. Nobody has looked why.
- The effect stays tiny: page 22's frightened next valley does not come, and the common mood of 2000 is too small to move a rate. I raised no weight. The builder's question stands: do people tell a hunger more than calm years? That needs a source.
- cost::part_had: where nearly everybody bought for the store and one buyer for the week went without, the market counts as having had nothing at all that week. In thin markets for stuff this may be part of the long shortages that works reckon with. Seen by reading, not measured.
- The map 'Fear of losing coin' paints a difference of a tenth of a point from pale to dark while every label says 1.0%. All maps stretch their scale so; here it misleads.
- One lender's loss is told as that of all who lent: if one family in a town has coin out and loses it, the whole town begins with that. It is written so on purpose (`judging::Told`), and nobody has tried it the other way.
- With 400 towns what each tells is kept for as many weeks as the oldest news takes. I would guess some tens of megabytes; tried only with 24 towns, by the builder.
- For a few minutes I had five runs going and not four.

**missing**

- Hope, half of the piece's name. The bold founders came into main while I was reading, so the door can be used now: what a works brought beside the sum in works::Origin, told and heard as losses are, moving Temper::hopes_of. I did not begin it: it has to be tried over ten years and several kinds of luck, since it can feed a boom. Then Temper::takes_after (treaty 216), a first bit of the same, should go.
- What savers lose with a bank is remembered and told by nobody. It is the loudest part of such a day, and without it sign 2 cannot come. It wants a row of its own in judging::On; in OPEN.md with the reason.
- Whoever is cut off by ice or a range stays calm: no town was cut off altogether in these histories. By degrees it holds in the one history I looked at: the town that heard most of the hungry one took 3.8 days of fear from it, the one that heard least 0.7.
- Losses of merchants on the road, and bills that came out dearer, are told to nobody.
- No sentence in the News for a fright, and no family card seen with a hunger heard from another town.

**pictures**

- D:/WS/isostate-work/scratch/fear-and-hope-eyes/pics/fright-hover.png
- D:/WS/isostate-work/scratch/fear-and-hope-eyes/pics/works-3.png
- D:/WS/isostate-work/scratch/fear-and-hope/pics/weekly-sheet.png
- D:/WS/isostate-work/scratch/fear-and-hope/pics/weekly-1750-12-08.png
- D:/WS/isostate-work/scratch/fear-and-hope/pics/card-works-Eelbridge-1.png
- D:/WS/isostate-work/scratch/fear-and-hope/pics/fears.png
- D:/WS/isostate-work/scratch/fear-and-hope/pics/loss.png

## Moved here from OPEN.md

Word for word what stood there on 28 December 2026 (`git show b5ba88199:OPEN.md`). What of it is still open has a line of its own in `open/`.

* **What others have been through** (25 December; `iso-run fears`, treaties **What one believes before one has lived through it** and **What is bought to lie somewhere**, design
  page 22; planet 5 is `--quick --number 5 --cut 120,160 --before 0`, six towns, ten in 1950 and 2000). (a) **From town to town it changes next to nothing,** and the page says so. The harvest of the
  largest town spoiled in 1750 and 1751, three years, four kinds of luck with hearing and four without, by the second reader on the last form: at the worst its people reckon with 4.2 to 6.3 weeks of hunger a year where it was 4.2,
  and in 21 other towns the part that is only heard rises by 0.0 to 3.8 days (16 of them under one), for which they would have up to 6 days of corn more. 300,400 people live at the end, and 300,500 where nobody hears anybody. In the last year 18.9 weeks of corn lay in the larders of the other towns, and 17.3 with nobody
  hearing anybody: more in three kinds of luck, less in the fourth, so nothing to go by. Page 22 wanted the next valley's larders fuller. To get that the share of talk would have to go up threefold or more, or a hunger would have to be told more than calm years are, and neither was done.
  (b) **Works do go by it:** after three years they reckon that what they lack is lacking for 10.1 weeks where it is 8.2 with nobody telling them (four kinds of luck), since a new shelf begins with what the market has lacked and not with three weeks. That is nearer to the truth, and what
  they keep hardly changes (3.1 and 2.4 weeks). (c) **Moods of towns** go together in 2000 where it is about coin, and that comes of hearing. What people reckon to lose of a pound
  lent on something new, without the straight line on which it climbs everywhere from the first day on (`--moods loses_venture`), goes together by 0.11 in 1750 (six histories), 0.16 in 1850 (four), 0.28 in 1950 (two) and 0.55 in 2000 (four, 0.47 to 0.63). With nobody hearing anybody it is 0.20, 0.16, 0.22 and 0.19 (0.05 to 0.33). It sways by a hundredth or two of
  a point in a hundred, which no rate of interest shows. The fear of hunger does not: beyond what calm years would leave it goes together by 0.12 to 0.45 in 1750, 0.06 to 0.08 in
  1950 and 0.14 to 0.15 in 2000 (0.21 to 0.47, 0.10 to 0.16 and 0.10 to 0.17 with nobody hearing anybody), since there is next to no hunger in those years to be told of. The 0.00 of `iso-run hears --moods` was for the most part the made-up fright, a hunger for each town by itself: then a mean of eight towns is nearly calm however far one hears
  (`comparison/toys/fear-told.py`, six draws: 0.10 in 2000 for families and 0.16 for firms, 0.03 in 1750). With half of the hungers in common it is 0.59 and 0.66, and 0.51 in 1750. (d) **Stores that took themselves for a shortage:** about half of all that was wanted in vain in the first two years was only to lie somewhere (0.46 to 0.56 of its worth in eight histories). It no longer counts
  as run short. Four years on two planets under four kinds of luck came out alike with it and without on planet 7 (14,800 and 15,300 deaths of hunger) and with more deaths on planet 5 (23,400 and 19,800, more in three of four). So the whole piece was held against main there under eight kinds of luck, three years: 3,640 and 3,500 deaths of hunger in the mean, more in five and fewer in three, and 305,400 and 305,700 alive. That is nothing, so this was a loop, and a weak one. Banks: planet 5 from 1850, six years, four kinds of luck, ten banks shut in two of them. From four weeks before to thirteen after, what is said of safe loans went down
  by 0.03 points of 100 there and by 0.01 elsewhere, and other banks asked 0.16 less. In the seventeen weeks before it had gone up by 0.04. Under a law on interest it could not have shown in the rate anyhow. What is said of shares goes from nothing to 0.4 to 0.7 in the mean town (1.5 at the most), of safe loans
  from 0.40 to 0.44 to 0.56, of ventures from 1.00 to 1.02 to 1.10, of goods on trust from 2.00 to 1.95. With nobody telling anybody (three kinds
  of luck) families reckon to lose 0.20 on shares where it is 0.28, banks ask 10.7 for ventures where it is 10.3, and as many people live. (e) Nobody is told, and nobody remembers: what merchants lost on the road, and what bills came to beyond the plan (`Board::came_to` is known everywhere at once). (f) How far somebody goes by others falls with the years he has seen, by `HEARD_FOR`, a guess of ten years. `OWN_KIND` and the shares of
  `knowing::hearing` weigh in it as well. Whoever hears less of a hungry town is calmer: with the second kind of luck Crosshaven heard most of hungry Cuthfork
  (25 words in 100 for its masters) and took 3.8 days a year of fear from it, Halstaithe (21) 1.9, Eadforce (24) and Blackford (11) 1.1, and Stillhaven (8) 0.7. No town was cut off altogether by ice or a range in these histories. **What savers lost with a bank** is the first thing to add: when a bank breaks theirs is the loss of which a whole town speaks, and as it is nobody hears a word of it, so page 22's sign (loans dearer in the next town) cannot come. It wants a row of its own in `judging::On`, since years of coin that lay safely in a bank would else make people think that no loan on a farm is ever lost. (g) A year of 1900 and one of 1990 on both planets came out as in main (469,600 and 469,800 people on planet 7 in 1900, 636,400 and 635,100 on planet 5; in 1990 837,300 and 839,300, and 1.20 and 1.19 million). With a second kind of luck, and once more with the bold founders on both sides, it was the same: never more than 2,000 people apart. But what an hour buys at the end of 1990 was a quarter to a third less than in main in three of those six pairs (1.25 to 1.61 where main had 1.91 to 2.26) and alike in the other three. Nobody has looked why. It costs 3 in 100 of a year,
  nearly all of it the second slips for what is to lie somewhere; telling and hearing take under a thousandth of a second a day with 24 towns. (h) Hope, what savers lose with a bank, and whether bad news is told more than good are in since the noon of that day: *What works brought and what banks took*, below. Until then one lender's loss was told as if all of the town had lent and lost. Now he has as much of the talk as he is of the people, and **with that (c) no longer stands**: the fear for ventures goes together in 2000 by 0.53 and 0.35 where people hear (two kinds of luck, three years) and by 0.53 and 0.32 where nobody does, and in 1750 by 0.35 and 0.20 (eight histories each, from -0.08 to 0.62). What went together was how loudly a single loss was told.
