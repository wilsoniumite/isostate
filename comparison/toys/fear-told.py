# What do people tell one another of a hunger: what they lived through, or what they expect, with what they were told in it?
# 25 December 2026. Towns in a row, one of them hungry once for half a year; nobody buys or sells. The sums are those of
# crates/judging (Short::expects, Heard, keeps), the shares and days those of crates/knowing in 1750 and 2000. What was made of it
# stands in isolated-state-design/22-who-hears-whom.md.
#
#   nobody:    nobody hears anybody (the game until then).
#   twice:     told is what they lived through, one's own town included: the same weeks at the same market count once as one's own
#              and once more as news.
#   lived:     the same, and nobody is told what he was there for himself.
#   expected:  told is what they reckon with, and that takes the place of what the old people say.
#   expected+: the same, but a fifth of what the old people say stays in it for ever: one number more.
import math
import numpy as np
W=52; EVERY,LONG,DEAR=6.,26.,2.; HEARD=10.           # a hunger once in 6 years, half a year of it, at twice the price
SAY=np.array([1/EVERY,LONG/EVERY,LONG/EVERY*DEAR])   # what the old people say: times, weeks short, and what those cost, in a year
RULES=("nobody","twice","lived","expected","expected+")
def expects(first,own): return (first*HEARD+own[...,1:])/(HEARD+own[...,:1])   # own: years, times, weeks, paid
def keeps(e,hurts=2.7,waits=.10,wastes=.15):         # weeks of corn, for a labourer (dear^2.7)
    t=np.maximum(e[...,0],1e-12); weeks,dear=e[...,1]/t,e[...,2]/np.maximum(e[...,1],1e-12)
    x=t*(dear**hurts-1)/(waits+wastes); return np.where(x>1,weeks*np.log(np.maximum(x,1)),0)
def shares(n,afar,far):                              # of all one hears, so much from other towns, falling off with the way
    d=np.abs(np.arange(n)[:,None]-np.arange(n)[None]); s=np.where(d>0,np.exp(-d/far),0.); s*=afar/np.maximum(s.sum(1,keepdims=True),1e-12); np.fill_diagonal(s,1-afar); return s,d
def live(rule,afar,far=1.,days=5.,n=15,years=60,lives=40.,old=40.,hungers=((0,10*W,26),),loud=1.):
    s,d=shares(n,afar,far); late=np.minimum((d*days/7).round().astype(int),51); home=np.eye(n)*s; out=[]; told=[]
    own=np.zeros((n,4)); own[:,0]=lives*(1-math.exp(-old/lives)); fade=math.exp(-1/W/lives); e=np.repeat(SAY[None],n,0); short={}
    for town,at,long in hungers:
        for t in range(at,min(at+long,years*W)): short.setdefault(t,[]).append((town,t==at))
    for t in range(years*W):
        own*=fade; own[:,0]+=1/W
        for town,first in short.get(t,()): own[town]+=np.array([0,first,1,DEAR])
        told.append(own.copy() if rule in("twice","lived") else e.copy()); told=told[-53:]
        k=np.maximum(len(told)-1-late,0); T=np.array(told)[k,np.arange(n)[None].repeat(n,0)]
        if loud!=1.:                                 # a bad week is told so many times as often as a calm one, and attention is one whole
            bad=np.clip(T[...,2]/W/np.maximum(T[...,0],1e-9),0,1); T=T.copy(); T[...,1:]*=(loud/(1+(loud-1)*bad))[...,None]
        h=np.einsum('ij,ijk->ik',s-home if rule=="lived" else s,T)
        first={"nobody":SAY[None].repeat(n,0),"twice":expects(SAY[None],h) if h.shape[1]==4 else None,"lived":expects(SAY[None],h) if h.shape[1]==4 else None,"expected":h,"expected+":.2*SAY[None]+.8*h if h.shape[1]==3 else None}[rule]
        e=expects(first,own); out.append(e.copy())
    return np.array(out)
def show(name,**k):
    print(name)
    for rule in RULES:
        a,calm=live(rule,**k),live(rule,**{**k,"hungers":()}); risk=a[...,1]-calm[...,1]; larder=keeps(a)-keeps(calm); at=10*W
        top=risk[:,:5].max(0); peak=risk[:,:5].argmax(0)
        gone=[next((i for i in range(int(peak[j]),len(risk)) if risk[i,j]<top[j]/3),len(risk)) for j in range(2)]
        print(f"  {rule:10s} before it they fear {calm[at-1,0,1]:.2f} weeks a year and keep {keeps(calm)[at-1,0]:4.1f} | feared beyond that, there and 1 to 4 towns on: "+" ".join(f"{x:.3f}" for x in top)+f" | a third of it left after {(gone[0]-at)/W:.0f} and {(gone[1]-at)/W:.0f} years | larder there and next door + "+" ".join(f"{x:.2f}" for x in larder[:,:2].max(0)))
def alike(x):                                        # do two towns rise and fall together, over all pairs, in changes over a year?
    y=x[W:]-x[:-W]; y=y[20*W:]; c=np.corrcoef(y.T); return c[np.triu_indices(len(c),1)].mean()
if __name__=="__main__":
    for year,afar,far,days in (("1750, farmers",.05,1.,5.),("1750, masters",.17,1.,4.),("2000, masters",.56,8.,.5)):
        for old,who in ((40.,"old people"),(3.,"young ones, three years on their own")): show(f"{year}, {who}: {100*afar:.0f} in 100 of what they hear comes from afar",afar=afar,far=far,days=days,old=old)
    print("\nA valley for itself: ten years, and nobody ever hungry. Weeks of hunger a year that they reckon with, where the old people say %.2f"%SAY[1])
    for rule in RULES: print(f"  {rule:10s} {live(rule,afar=0.,n=2,years=12,old=0.,hungers=())[10*W,0,1]:.3f}")
    print("One week without bread in the first month of a new town, and none after it. What they reckon with a year later")
    for rule in RULES: x=live(rule,afar=0.,n=2,years=2,old=0.,hungers=((0,2,1),))[W,0]; print(f"  {rule:10s} {x[0]:.2f} hungers a year, {x[1]:.2f} weeks (the old people say {SAY[0]:.2f})")
    print("\nIf a week of hunger were told so many times as often as a calm one, and nobody has measured that it is: weeks of hunger a year feared in the next town\nbeyond a calm history, and weeks of corn kept for it, by whoever has long kept house there and whoever has for three years")
    for year,afar,far,days in (("1750, farmers",.05,1.,5.),("1750, masters",.17,1.,4.),("2000, masters",.56,8.,.5)):
        for old,who in ((40.,"old"),(3.,"young")):
            line=[]
            for loud in (1.,3.,10.,30.):
                a,calm=(live("lived",afar=afar,far=far,days=days,old=old,loud=loud,hungers=h) for h in (((0,10*W,26),),()))
                line.append(f"{loud:.0f}: {(a-calm)[:,1,1].max():.3f} and {(keeps(a)-keeps(calm))[:,1].max():.2f}")
            print(f"  {year:14s} {who:6s} "+"   ".join(line))
    print("\nDo the moods of two towns go together? Eight towns, 60 years, a hunger of its own in each every 15 years; then the same if half of the hungers come to all of them. Six draws of luck: with one alone it is anything")
    def moods(joint,afar,far,lives,draw,n=8,years=60):
        r=np.random.default_rng(draw)
        hs=[(town,int(t),20) for town in range(n) for t in np.flatnonzero(r.random(years*W)<(1-joint)/15/W)]+[(town,int(t),20) for t in np.flatnonzero(r.random(years*W)<joint/15/W) for town in range(n)]
        return [alike(live(rule,afar=min(afar,.999),far=far,days=1.,n=n,years=years,lives=lives,old=lives,hungers=hs)[...,1]) for rule in ("nobody","lived")]
    for lives,who in ((40.,"families, who remember for 40 years"),(10.,"firms, for 10")):
        for afar,far,name in ((.05,1.,"5 in 100 from afar, 1750"),(.56,50.,"56 in 100, 2000"),(1.0,50.,"all of it")):
            line=[]
            for joint in (0.,.5):
                x=np.array([moods(joint,afar,far,lives,draw) for draw in range(6)])
                line.append(f"{x[:,1].mean():.2f} ({x[:,1].min():.2f} to {x[:,1].max():.2f}; nobody hears anybody {x[:,0].mean():.2f})")
            print(f"  {who:37s} {name:26s} none in common {line[0]}   half {line[1]}")
