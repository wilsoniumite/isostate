# What do people tell one another of a hunger: what they lived through, or what they expect, with what they were told in it?
# 25 December 2026. Towns in a row, one of them hungry once for half a year; nobody buys or sells. The sums are those of
# crates/judging (Short::expects and keeps), the shares and days those of crates/knowing in 1750 and 2000. See
# isolated-state-design/22-who-hears-whom.md for what was made of it.
#
#   lived:     told is what they lived through. What is heard is weighed against what the old people say (10 years of it), and
#              one's own life against that.
#   expected:  told is what they reckon with. What is heard takes the place of what the old people say.
#   expected+: the same, but a part of the old people's word stays in it for ever (here a fifth: one number more).
import math, sys
import numpy as np
W=52; EVERY,LONG,DEAR=6.,26.,2.; HEARD=10.           # a hunger once in 6 years, half a year of it, at twice the price
FIRST=np.array([1/EVERY,LONG/EVERY,LONG/EVERY*DEAR]) # times, weeks short, and what those cost, all in a year
def expects(first,own):                              # own: years, times, weeks, paid; first: per year
    return (first*HEARD+own[...,1:])/(HEARD+own[...,:1])
def keeps(e,hurt_at=3.0,waits=.10,wastes=.15):       # weeks of corn, for a labourer (dear^3)
    times,weeks,dear=e[...,0],e[...,1]/e[...,0],e[...,2]/e[...,1]
    x=times*(dear**hurt_at-1)/(waits+wastes); return np.where(x>1,weeks*np.log(np.maximum(x,1)),0)
def shares(n,afar,far):                              # of all one hears, so much from other towns, falling off with the way
    d=np.abs(np.arange(n)[:,None]-np.arange(n)[None]); s=np.where(d>0,np.exp(-d/far),0.); s*=afar/s.sum(1,keepdims=True); np.fill_diagonal(s,1-afar); return s,d
def live(rule,afar,far=1.,days=5.,n=15,years=60,at=10,lives=40.,old=40.,where=0,hunger=26,stay=.2):
    s,d=shares(n,afar,far); late=np.minimum((d*days/7).round().astype(int),51)
    own=np.zeros((n,4)); own[:,0]=old; own[:,1:]=old*FIRST[None]*0+0  # those who begin have seen `old` calm years
    if old>0: own[:,0]=lives*(1-math.exp(-old/lives))
    fade=math.exp(-1/W/lives); told=[]; out=[]
    e=np.repeat(FIRST[None],n,0)
    for t in range(years*W):
        own*=fade; own[:,0]+=1/W
        if at*W<=t<at*W+hunger: own[where]+=np.array([0,1. if t==at*W else 0,1,DEAR])
        told.append(own.copy() if rule=="lived" else e.copy())
        k=np.maximum(len(told)-1-late,0); T=np.array(told[-53:]); k=k-(len(told)-len(T))
        k=np.maximum(k,0); h=np.einsum('ij,ijk->ik',s,T[k,np.arange(n)[None].repeat(n,0)])
        if rule=="lived": first=expects(FIRST[None],h)
        elif rule=="expected": first=h
        elif rule=="nothing": first=np.repeat(FIRST[None],n,0)
        else: first=stay*FIRST[None]+(1-stay)*h
        e=expects(first,own); out.append(e.copy())
    return np.array(out)
def show(name,**k):
    print(name)
    for rule in ("nothing","lived","expected","expected+"):
        a=live(rule,**k); calm=live(rule,**{**k,"hunger":0}); w=keeps(a)-keeps(calm)
        risk=(a[...,1]-calm[...,1])                                     # weeks of hunger a year that are feared beyond calm
        at=k.get("at",10)*W; top=risk[:,:6].max(0); when=(risk[:,:6].argmax(0)-at)/W
        third=[next((i for i in range(int(risk[:,j].argmax()),len(risk)) if risk[i,j]<top[j]/3),len(risk)) for j in range(6)]
        print(f"  {rule:10s} calm: fears {calm[at-1,0,1]:.2f} weeks a year, keeps {keeps(calm)[at-1,0]:4.1f} | more weeks feared, by towns away: "+" ".join(f"{x:.4f}" for x in top)+f" | most after {when[0]:.1f} {when[1]:.1f} {when[2]:.1f} y, a third left after {(third[0]-at)/W:.0f} {(third[1]-at)/W:.0f} y | larders + "+" ".join(f"{x:.2f}" for x in w[:,:4].max(0)))
if __name__=="__main__":
    for yr,afar,far,days in (("1750, farmers",.05,1.,5.),("1750, masters",.17,1.,4.),("2000, farmers",.37,8.,.5),("2000, masters",.56,8.,.5)):
        for old,who in ((40.,"old people"),(3.,"young ones, three years on their own")): show(f"{yr}, {who}: {100*afar:.0f} in 100 from afar",afar=afar,far=far,days=days,old=old)
    print("\nAlone in a valley, ten years on, nobody ever hungry and nobody told of it: weeks of hunger a year that they reckon with (it was %.2f at first)"%FIRST[1])
    for rule in ("nothing","lived","expected","expected+"): print(f"  {rule:10s} {live(rule,afar=0.,n=2,years=12,at=99,old=0.)[10*W,0,1]:.3f}")
    print("One week without bread in the first month of a new town, and nothing after: what they reckon with a year later")
    for rule in ("nothing","lived","expected","expected+"): print(f"  {rule:10s} {live(rule,afar=0.,n=2,years=2,at=0,hunger=1,old=0.)[W,0,1]:.2f}   and hungers a year {live(rule,afar=0.,n=2,years=2,at=0,hunger=1,old=0.)[W,0,0]:.2f}")
