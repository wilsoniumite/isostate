import sys; sys.path.insert(0,__import__('os').path.dirname(__file__))
from fix import *
# movers.py REF FILE A-B C-D : what homes use a head at steady prices, good by good, the most changed first
ref,f,a,b=sys.argv[1:5]; W=weights(ref); Y=load(f); M=[]
for w in (a,b):
    x,y=map(int,w.split('-')); M.append(mean(Y,[t for t in range(x,y+1) if t in Y])['good'])
def used(G,g):
    o=G.get(g)
    if not o: return 0
    served=o['took'][0]<0.3*sum(o['gave']) and o['fam'] in('service','message') and g not in('paper','books_newspapers')
    return (sum(o['gave']) if served else o['took'][0])*W.get(g,0)
D=sorted(((used(M[1],g)-used(M[0],g),g) for g in set(M[0])|set(M[1]) if g not in SILV))
show=lambda L:', '.join(f"{g} {used(M[0],g):.3f}>{used(M[1],g):.3f}" for d,g in L)
print(f,a,'>',b,'\n less:',show(D[:16]),'\n more:',show([d for d in D[::-1][:12] if d[0]>0.0005]))
