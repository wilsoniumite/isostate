"""posts.py FILE: of the works that wish to run and stand idle, which trade they lack most"""
import re,sys,collections
W={}
for l in open(sys.argv[1],encoding='utf-8',errors='replace'):
    m=re.match(r'IDLE (W\d+) (\w+) T(\d+) wished ([\d.]+) runs ([\d.]+) able ([\d.]+) fed ([\d.]+) coin ([-\d.]+) week ([\d.]+) .*?\| (.*)',l)
    if not m: continue
    P=[]
    for p in m[10].split('; '):
        q=re.match(r'(\w+) want ([\d.]+) have ([\d.]+) market (\S+) stood idle ([\d.]+) lacked ([\d.]+)',p)
        if q: P.append((q[1],float(q[2]),float(q[3]),None if q[4]=='None' else float(q[4][5:-1]),float(q[5]),float(q[6])))
    W[m[1]]=(m[2],float(m[4]),float(m[5]),float(m[6]),float(m[7]),float(m[8]),float(m[9]),P)
n=len(W); print('works',n)
worst=collections.Counter(); alone=collections.Counter(); price=collections.Counter()
for g,wi,ru,ab,fe,co,we,P in W.values():
    L=[(p[2]/p[1],p) for p in P if p[1]>0.05]
    if not L: worst['wants nobody']+=1; continue
    lo=min(L,key=lambda x:x[0])
    if lo[0]<.3:
        worst[lo[1][0]]+=1; price[(lo[1][0],'no price' if lo[1][3] is None else 'price')]+=1
        if all(x[0]>.7 for x in L if x is not lo and x[1][0]!=lo[1][0]): alone[lo[1][0]]+=1
    else: worst['has all its hands']+=1
print('trade it lacks most (has less than 3 in 10 of it):',worst.most_common()); print('lacks that one trade and has all others:',alone.most_common()); print(price.most_common(8))
q=lambda v:[round(sorted(v)[int((len(v)-1)*x)],2) for x in(.1,.25,.5,.75,.9)] if v else []
full=[w for w in W.values() if w[7] and all(p[2]>=.7*p[1] for p in w[7] if p[1]>.05)]
print('with all hands:',len(full),'able',q([w[3] for w in full]),'fed',q([w[4] for w in full]),'runs/wished',q([w[2]/w[1] for w in full]))
