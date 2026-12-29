# A country of 1990 or 1900 opens in a state that can go on (late-start)

**This piece stands before the release.** Base: branch `piece/first-corn`, commit f20ba5780 (it has ox-teams, first-canal and first-corn in it, FORM 70; the program is `copies/first-corn/target/release/iso-run.exe`, copy it to a folder of yours before you begin). The three are being proven one after the other and will be main by the morning; look into FROM_THE_MANAGER.txt.

READ FIRST: `.claude/reports/first_corn.md` (what the second reader says of 1990, all of it), `.claude/reports/day-28-dec/root-works-of-1900.md` (whole, with the brief at its end), `.claude/reports/why_they_starve.md` where it speaks of late starts, `open/first-day.md`, the lines on 1900 and 1990 in OPEN.md, `treaties/first-day.md`. The food accounts of 1990: `D:/WS/isostate-work/scratch/first-corn/eyes/` (f7-7-1990-1.txt, mo7-1990.txt, pu-7-1990.txt, w7-1990.txt). Tables and scripts for 1900: `D:/WS/isostate-work/scratch/works-of-1900` (`py/`, `sk/`).

## What is seen

Planet 7, small country of 1.05 million, from 1990, two years. With first-corn: 2,019 hungry on the mean of 1990 and 58,188 in 1991 (luck 1), 1,998 and 96,851 (luck 2); main had 89 and 17, 271 and 24. Main got through on half as much ploughland again, half of it never sown, which was a fault of the old search for the rent. It is no way back. Planet 3 from 1900, luck 1: 548 and 45,868, where main had 5,670 and 150,731, so there the same thing was in main all along.

In the plan of 1990 homes live on sugar, oil, tins and frozen food and eat no bread. In life those works do 60 of 252 (sugar), 11 of 137 (tins), 9 of 135 (frozen food), all in thousand million kilocalories. Then people turn to corn, of which too little was sown, and it goes from 0.2 to 1.4 pounds a million kilocalories.

## What I think it is (the manager; read in the code this night, NOT tried)

1. **The plan pays people for hours that nobody wants.** `first_day/usual/living.rs`, `share_out`: hands for whom there is no work are put into the field or the common trade (`over`), and then everybody in that trade gets `(h.own * (1 - bench) - spins) * wage`, the wage of all the hours he would work, though only `less` of them are wanted. In 1990 that is 43 in 100 of all people. They buy with it, so the plan makes sugar and tins for coin that nobody ever pays out. On the first evening the wages are the real ones, homes buy less, the works stop, more people are without wages, and so on down. The owners' part is put right for this (`at_work` in `usual.rs`, `go_round`), the workers' part is not.
2. **The plan knows no building.** It wants what homes use up, what is worn out and what halls keep. In life 5 to 25 in 100 of all that is made goes into new works, houses, roads and ships, and the hands for it are paid. A country that saves and does not build has too little work for everybody by its own arithmetic. So a part of the 43 in 100 may only look idle.
3. **Nine tenths of all works sell under their own cost on the first morning** (root-works-of-1900, 1): a good is priced by the cheapest way that anybody knows and made by dearer ones. That is the first week's stop.
4. **The plan fells wood that does not stand**, up to thirty times the trees there are in 1900 (the same page, 3).

## What I ask of you

**First show which of these it is, before you mend any.** Trials, each on two lucks of 7@1990 and of 3@1900, two years, side by side: homes in the plan paid only for hours that are wanted; the price mend; works given their stuff; families given the coin that the plan says they have. One figure for each: what works make a head and year against the plan, by quarters; hungry on the mean of each year. If none of them is it, say so and go where it leads.

**Then mend what is shown, causes and no crutch.** No gift on the first day, no floor under the works, no rule for late starts. The standard for the plan stays what first-corn made of it: a state that those who live in it would have chosen, so that it can go on. For hours that means: an hour is paid in the plan if somebody in the plan wants it. If hands are then left over, the question is what they would do in life, and who would pay them for it: work for less, rest, farm more, or build. If building is the answer, the plan has to ask those who build in life by their own sums (`building`, `works`, `towns`: who puts a pound where) and not by a share of all output that somebody picked.

**The wood and the price mend** (brief at the end of root-works-of-1900.md) belong to this piece if they are shown to matter for 1990 or 1900. They were judged as good only together. If they do not matter here, leave them out and say so; they get a piece of their own.

**The first day has grown slow to think out:** 42 to 74 seconds of one thread where main took 20 to 28. Whatever you change, do not make it slower, and if you see where the time goes while you are in there, take it.

## What to measure

- 7@1990 lucks 1 to 3, 5@1990 luck 1, 3@1900 lucks 1 to 4, 7@1900 lucks 1 and 2, two years each, against the base: hungry, deaths, what works make by quarters, hands in works, corn sown and reaped.
- 1750 must not get worse: `python tools/weigh.py` for c and 3, four lucks, five years, against the base. 1850 once.
- Plan against life after one quarter and after a year, good by good, for the twenty that weigh most in pounds: that is the real test of a plan.
- `DOES_NOT_HOLD_FROM = 1890` (the page for a new game says that a start from then on does not hold) goes only if it is true. If 1990 stands and 1900 does not, say so.

## What may go wrong

Paying only for wanted hours lowers what homes buy, which lowers the hours that are wanted: by itself that can run down to nothing instead of coming to rest. It comes to rest if everything that is earned, rent and profit too, is spent or built with, and nobody earns what nobody paid. Check that sum first: pounds paid out in the plan against pounds paid in, by who has them. I would not be surprised if it does not close today.
The country of 1750 has idle hands too, in winter and among those with little land; there it is right that they have little.

Others at work: lives-there (`towns`, `people`: who lives where), want-told (`works`, `board`), plain-slips (`works`, wages). You have `first_day`, and `fields/open.rs` for the plan's side. Keep out of `works/market_day.rs` as long as you can. No more than eight lives at once, one thread each. Hand in by 14:00 on 29 December.
