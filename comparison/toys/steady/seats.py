import sys; sys.path.insert(0,__import__('os').path.dirname(__file__))
from sheet import *
cols=[]
for a in sys.argv[1:]:
    f,_,w=a.rpartition(':'); x,y=map(int,w.split('-')); Y=load(f); m=mean(Y,[t for t in range(x,y+1) if t in Y]); d={}
    for (g,r,p),h in m['wayh'].items():
        if p=='bench': d[g]=d.get(g,0)+h
    cols.append((w,d,m['hours']['benches']))
G=sorted({g for _,d,_ in cols for g in d},key=lambda g:-max(d.get(g,0) for _,d,_ in cols))
print(f"{'bench hours a head and year':<28}"+''.join(f"{w:>12}" for w,_,_ in cols))
print(f"{'all':<28}"+''.join(f"{h:12.1f}" for _,_,h in cols))
for g in G[:34]: print(f"{g:<28}"+''.join(f"{d.get(g,0):12.2f}" for _,d,_ in cols))
