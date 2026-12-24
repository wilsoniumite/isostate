# Can one inborn expectation, "something goes badly wrong once in N years", stand behind both what people ask for
# waiting and the least they keep in the larder? 24 December 2026. Sums on paper, no households: see
# stores-and-fear.py for those, and isolated-state-design/11-money-and-banks.md for what was made of it.
#
# Interest. A loan nobody has ever lost on. What was believed at first weighs as much as having had all one owns out
# for as long as one remembers (crates/judging). In calm years nothing is lost, and what is out weighs against it:
# with a share s of all one owns always out the rate comes down from 1/N to (1/N)/(1+s), and no further.
#
# The larder. One more month's bread is kept if (how often it is wanted) x (what a month without bread hurts, in
# prices of that bread) > (what keeping it a year costs: rot and room, and the waiting, which is 1/N too).
# A shortage lasts L months on the mean and longer ones are rarer, so the k-th month is wanted e^(-k/L)/N times a year.
import math
L=3
def least(n): return 1/n/2, 1/n                     # all out for ever, and nothing out yet
def months(n,hurts,rots):
    x=hurts/n/(rots+1/n)
    return max(0.,L*math.log(x))
print("read: consols 3.5 in 100 a year in the 18th century, 1.3 in the 21st, never defaulted on (Schmelzing 2020); of a harvest")
print("next to nothing carried over in Kent and nothing in Cornwall, 1600 to 1750 (Brunt and Cannon 2026, abstract); keeping corn")
print("cost 14 in 100 a year in England and 15 to 35 in Saxony (comparison/reading/weather.md); homes here bid up to 8 times the price\n")
print(f"{'once in':>9} {'asks a year, 100':>18}   months kept by whoever never went short, where a month without bread hurts")
print(f"{'':>9} {'calm':>8} {'at first':>9}   "+"".join(f"{f'{h}x, rot {round(100*r)}':>14}" for h in (3,5,8) for r in (.10,.14,.25)))
for n in (10,14,20,29,50,100,200):
    lo,hi=least(n)
    print(f"{n:>6} yrs {100*lo:>8.1f} {100*hi:>9.1f}   "+"".join(f"{months(n,h,r):>14.1f}" for h in (3,5,8) for r in (.10,.14,.25)))
print("\nthe rarest fear at which nobody keeps a month, and the interest that goes with it at the most:")
for h in (3,5,8):
    for r in (.10,.14,.25): print(f"  hurts {h:>2}x, rot and room {round(100*r):>2} in 100: once in {(h-1)/r:>4.0f} years, {100*r/(h-1):.1f} in 100")
