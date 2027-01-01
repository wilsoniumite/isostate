# The plan of the first day prices a thing as it makes it

Written on 1 January 2027 by the manager, for a builder and a second reader. A rule changes (lane B). Every country that begins later than 1750 may come out otherwise; whoever begins in 1750 hardly.

## What is the matter

In about one of six countries that begin in 1860 or 1870, and now and then in other years, the first day sets a price of millions or billions of pounds for a tonne of something. Works are given coin to buy it, the coin runs out into the country, all prices leap, and within two years a seventh of the people are hungry. In 0.18.38, planet 5, 60 by 80 km, 1840, luck 3: 3,697 million pounds in the purses of 139,000 people on the first evening, 17,400 hungry in the second year, 250 of 690 works left in the fourth. It was so in all versions before.

`python tools/first_days.py PROGRAM 1850,1860,1870 5,6,7,8,9,10` shows it in five minutes: rags at 5.4e12 pounds (1860, planet 7, lucks 7 and 8), linen and linen yarn at 4e9 to 9e12, hemp at 4e9, in six of 36.

## Where it comes from, as far as I have followed it

`first_day/src/begin.rs` goes round up to 80 times. In every round what comes off the land or falls off beside something, and of which more is wanted than there is, gets dearer by up to a fifth (`goes`, `fetch`). That ends only if somebody wants less of it when it is dear. Nobody does, because **what is made of it does not get dearer with it**. Two sums answer what a thing costs, and they do not agree:

1. **The price on the board** comes from `first_prices` (`matter::costs_beside`): the cheapest way that is known in ANY town, as if there were as much as one likes of everything it takes, and also by what the land itself gives of it (a hive gives sugar).
2. **The plan** (`OldYear`, `usual.rs`, `usual/making.rs`) makes it in each town by the ways known THERE, in the works that stand there, with what falls off shared out (`fed`, `rationed`).

Three cases that I have seen:
- **Sugar of beets, 1840.** The board had sugar at 4,596 hours a tonne, which is what a hive gives it for. Nobody kept a hive. The plan boiled all of it of beets, at 240,000 hours a tonne in round 29 and far more in round 79 (`to_make` said so). Homes went on asking for sugar at the old price.
- **Paper of hemp, 1860** (planet 5, luck 7). Paper stood at 1.08 to 6.8 pounds, by rags or by wood pulp that one town knows. In towns that do not know wood pulp the plan made it of hemp (`paper.vat_hemp`, `paper.home`), at 13,000 pounds in round 15 and 4.6e9 in round 79. 20,000 measures of hemp were asked for at any price.
- **Linen for the sake of its rags, 1860** (planet 7, luck 8). Paper by hemp costs what nobody pays, so rags are worth as much (`rationed`: as many times their price as brings paper makers to go another way), up to 5e12. Clothes and linen are credited with the rags that they leave in the end, so making them costs nothing, and so more hemp and flax is asked for.

Commit 170539305 mends the first case alone, in `begin.rs` after `fell.extend`: what the land gives none of costs what making takes. That is a patch and should go once the cause is mended.

Read the comments in that loop: a rubber tree at 87 million, wool at 700,000, bran up a hundredfold, honey. Each has a rule of its own that was put there for it. They are this fault, seen before.

## What I want

**One answer to what a thing costs on the first day: what the plan makes it for, by the ways it really goes, in the towns where it really makes it.** From it the homes, the works and the other makers ask. Something like:

- The board's price of every good that is made on purpose follows the plan's own ways in the same round, as `made_at`, `put_made` and `dearer` do already for current and gas, which cannot be sent. Of those ways the dearest that is still needed sets the price where there is only so much for the cheaper ones (of paper by rags and by hemp: hemp, as long as any has to be made so), and where there is as much as one likes of everything, the cheapest does. Whoever lives by the cheaper way has the difference; see where it goes today.
- A thing that travels is made where it can be made for about what it costs in the country, and not in a town that only knows a way a thousand times as dear. That town buys it. `made_of` shares out by what is used there and how many hands there are, and never asks what it costs there.
- What falls off is worth no more than what it saves whoever uses it, by the real price of what he would do otherwise; and what nobody would pay for is not made for the sake of its rags.

With that a shortage ends by itself: paper by hemp makes paper dear, less is read and wrapped, hemp comes down. Take out the rules for single goods that it makes needless, each in a commit of its own, and say of each what came of it: 170539305, what `fell` does for honey, `IN_VAIN`, `killed_for` and so on. Keep those that say something true that the general rule does not. Two sums that do the same should become one.

You may find a better way. Then take it and say why. **No cap on a price, no largest number of pounds, no number picked until it comes out well**: `no_flood_of_coin` in the smoke tests is an alarm and no cure.

## What to hold it against

- `tools/first_days.py` over at least 300 first days, in years from 1800 to 1990 and among them 1855, 1865, 1875 and 1885: no price by which a country lives more than some twenty times that of its year without a reason you can name, and no more than some tens of pounds of coin a head. Say how many were sick before and after. Look at the largest that are left, one by one.
- The search still has to end: how many rounds, how long, and how far off in the end (`opening.past.off`; the smoke test on beginnings prints it). Not slower by more than a tenth.
- A beginning in 1750 should be much the same: if it is not, find out why, for there it has been looked at most.
- Some countries lived on for three years from 1840, 1860, 1900 and 1990 (`tools/weigh.py 5@1860+3 1,2,3,4,5,6 BEFORE NOW`): people, hunger, works at work, prices. Chase no figure.
- New land goes another way through the loop (`LANDED`). It must not get worse.
- All smoke tests. `treaties/first-day.md`, above all 86, 227, 228 and 275, and `open/first-day.md`, `open/later-starts.md` say afterwards what is so.

Traces: in `D:/WS/isostate-work/scratch/break-1840` lie `t-7-8.txt`, `t-7-7.txt`, `t-5-7.txt`, `t-5-8.txt`, every round of linen, hemp, flax, rags, paper, cotton and clothes in four sick countries of 1860, with `need`, `there`, `to_make`, `over` and `fetch`; how they were printed is the uncommitted change in `D:/WS/isostate-work/copies/mend2-works-weeks` (take it, do not work there).
