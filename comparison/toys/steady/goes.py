import sys; sys.path.insert(0,__import__('os').path.dirname(__file__))
from fix import *
# where what is made goes: homes, builders, spoiled, the rest lies in stores or was taken from them
ref=sys.argv[1]; W=weights(ref); cols=[]
for a in sys.argv[2:]:
    f,_,w=a.rpartition(':'); x,y=map(int,w.split('-')); Y=load(f); m=mean(Y,[t for t in range(x,y+1) if t in Y]); G=m['good']
    served={g for g,o in G.items() if o['took'][0]<0.3*sum(o['gave']) and o['fam'] in('service','message') and g not in('paper','books_newspapers')}
    made=sum((sum(o['gave'][k]-o['took'][k] for k in (1,2,3,4,6,7)))*W.get(g,0) for g,o in G.items() if g not in SILV)
    homes=sum((sum(o['gave']) if g in served else o['took'][0])*W.get(g,0) for g,o in G.items() if g not in SILV)
    bd=sum((o['took'][5]-o['gave'][5])*W.get(g,0) for g,o in G.items() if g not in SILV)
    sp=sum((0 if g in served else o['spoiled'])*W.get(g,0) for g,o in G.items() if g not in SILV)
    top=sorted(((o['spoiled']*W.get(g,0),g) for g,o in G.items() if g not in SILV and g not in served),reverse=True)[:12]
    st=sorted((((sum(o['gave'])-sum(o['took'])-o['spoiled'])*W.get(g,0),g) for g,o in G.items() if g not in SILV and g not in served),key=lambda t:-abs(t[0]))[:10]
    cols.append((w,made,homes,bd,sp,made-homes-bd-sp,top,st))
for n,k in (('made',1),('homes use',2),('builders',3),('spoiled',4),('into stores',5)): print(f"{n:<12}"+''.join(f"{c[k]:10.3f}" for c in cols))
for c in cols: print(c[0],'spoils:',', '.join(f"{g} {x:.3f}" for x,g in c[6])); print('   into stores:',', '.join(f"{g} {x:+.3f}" for x,g in c[7]))
