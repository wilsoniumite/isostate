# New lands without money, and banks that swallow it

31 December 2026, evening, by the manager. It began with Stella's question why tools of 1883 are of stone in her new land. Program 0.18.36, world `new_land` (planet 27, 80 by 89 km, begun with some 4,000 people who have just landed), lucks 1 to 3, 1750 to 1880. Beside each life the same with coin a head held as on the first day (`iso-run coin --world new_land --a-head 0 --to 1881`, a trial that makes coin out of nothing and puts it into purses by what lies in them). Everything lies in `D:/WS/isostate-work/scratch/tools-look`: `shelf-now-N` (games), `coin-N` (years.csv, goods.csv, vitals.csv).

## 1. Coin does not grow with a new land

Coin comes in with settlers and out of silver mines, and from nowhere else. Luck 1: 7,100 pounds for 4,200 people in 1750 (1.70 a head), 13,000 for 494,000 in 1870 (some 6d a head, 0.026 pounds), of it 434 in notes. A tonne of tools goes from 15 to 30 pounds down to 0.02. Luck 3 finds silver about 1840, has 175,000 pounds in 1850 and 700,000 in 1880, and is the only one of the three whose prices do not run off to nothing.

Hands in works:

| | 1790 | 1810 | 1830 | 1850 | 1870 | 1880 |
|---|---|---|---|---|---|---|
| luck 1, as it is | 22 | 493 | 5,067 | 6,417 | 6,598 | 9,020 |
| luck 1, coin a head held | 148 | 4,462 | 6,685 | 11,560 | 6,686 | 10,960 |
| luck 2, as it is (no silver) | 22 | 21 | 171 | 805 | 810 | 2,053 |
| luck 2, coin a head held | 1,278 | 3,493 | 9,784 | 10,490 | 16,880 | 18,520 |
| luck 3, as it is (silver about 1840) | 40 | 209 | 3,777 | 16,400 | 17,090 | 18,270 |
| luck 3, coin a head held | 1,012 | 3,202 | 7,088 | 11,640 | 16,020 | 15,160 |

Until 1810 every pair says the same: 7 to 170 times the hands. Ideas in use in 1880: 43, 30, 56 as it is, 53, 61, 59 with the coin. After 1850 only the land that never finds silver is much better off by it.

## 2. From about 1840 the banks have nearly all of it

With coin a head held, in thousand pounds:

| | all coin and notes, 1880 | in the tills of banks | owed on loans |
|---|---|---|---|
| luck 1 | 1,123 | 876 | 46 |
| luck 2 | 1,214 | 1,034 | 50 |
| luck 3 | 1,535 | 1,361 | 51 |

In 1830 the tills held 71 to 201 of 385 to 573, and 47 to 133 were lent. All coin went round 9 to 11 times a year in 1810 and 1 to 2 times in 1880. So prices fall a second time, though there is coin enough, and works stand still at some 15,000 of 410,000 people. That is what the paper side of `day-29-dec/falling-prices-investigators.md` saw in the coal country from 1755 to 1775 (the bank takes coin in and lends less and less of it; silver in the till beside notes and savings 95 to 98 in 100, where English country banks had 11 to 22). No judge has read it.

## 3. A second cause, found the same evening and mended

The least share of a partner (5 pounds), the least loan (5), the least savings book (10), the usual loan (100) and what a good must be worth to count as in use (5 a month) were pounds of 1750 for ever. Where an hour's pay had fallen five hundredfold, five pounds were the pay of some 200 years: hardly anybody could be a partner or borrow. They are so many hours of common work now (`cost::of_today`). Without a pound more of coin the new lands of lucks 1 to 4 have in 1850 some 1,280 works running where they had 101 to 151, and 11,000 to 12,000 hands in works where they had 2,000 to 2,900 (`worth-hard.md`). So a good part of what section 1 lays on the want of coin was laid on it by these five numbers. How much is left was lived the same evening (`hard-as-N` and `hard-enough-N` in the same folder, `iso-run coin` as above, program `a4d49bc73`). Hands in works:

| | 1790 | 1810 | 1830 | 1850 | 1870 | 1880 |
|---|---|---|---|---|---|---|
| luck 1, mended | 117 | 1,835 | 4,064 | 8,740 | 17,110 | 17,610 |
| luck 1, mended, coin a head held as well | 878 | 5,601 | 8,518 | 12,000 | 17,950 | 17,570 |
| luck 2, mended (program of 0.18.37) | 50 | 1,118 | 5,236 | 12,400 | 15,010 | 16,010 |
| luck 3, mended | 115 | 1,421 | 5,254 | 15,300 | 15,780 | 15,920 |
| luck 3, mended, coin a head held as well | 147 | 3,786 | 10,920 | 18,680 | 16,970 | 14,480 |

Luck 1 has twice the hands of section 1 in 1880, and more coin adds nothing there any more. Until 1830 more coin still doubles them. The banks hold 79 and 87 in 100 of all coin in 1880, so the second fault stands. Luck 2, which had 805 hands in 1850 and 2,053 in 1880 and never found silver, now has 12,400 and 16,010, and its coin goes from 17,000 pounds in 1830 to 94,000 in 1850 (silver, by the look of it; not followed). With the program before it came to an end in 1808 with an outline as wide as the planet: a crumb of soap whose record said tonnes had been multiplied every week (`world/weighed.rs`, `Kind::shares`); that is mended too. `money-that-stands.md` has the rest.

## What to be careful with

* The index `price_level` runs off further than prices do: with the coin held it falls from 144 to 8 in luck 1, while what was sold went from 2.3 to 0.52 times its first price and an hour from 5.9 to 1.1 thousandths of a pound.
* 24,000 to 50,000 of some 400,000 people are hungry in 1880 as it is; with the coin 4,000 to 58,000. The land is full by 1850. That is another question.
* The order of the six lands by price level is nearly that of their works, but digging silver is a work itself. The trial is the proof and not the order.

## What I make of it

Nobody in the game feels a lack of money: each finds his price lower and his purse as full as he likes it. In life a land short of coin traded on paper: bills, shop credit, notes of banks and of colonies (from memory). Paper has to come from people who would do more trade than their own coin carries. Coin handed out by the government is no answer, and the second table says why: it would end in the tills.
