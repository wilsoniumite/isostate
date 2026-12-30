"""how_long.py FILE: works whose price would pay a run and that stand still: week by week, the same ones or others?"""
import sys,collections
K='day id good town state small going each wished runs able coin firm free owes run week works sales home lacks sold'.split()
SEASON={'jam','dried_fruit','pickled_vegetables','bottled_fruit','canned_food','wine','sugar','frozen_food'}
W=collections.defaultdict(dict); idle=collections.Counter()
for l in open(sys.argv[1],encoding='utf-8',errors='replace'):
    if l.startswith('IDLE'): idle[l.split()[1]]+=1; continue
    p=l.rstrip().split(',')
    if len(p)==len(K)+1:
        r=dict(zip(K,p[1:])); [r.__setitem__(k,float(r[k])) for k in K if k not in('good','town','state','small','lacks','id')]
        if r['small']=='false' and r['good'] not in SEASON: W[r['id']][int(r['day'])]=r
days=sorted({d for w in W.values() for d in w}); n=len(days)
still=lambda r:r['going']>r['each']*1.1 and r['runs']<.05
pays=lambda r:r['going']>r['each']*1.1
C=collections.Counter(sum(still(r) for r in w.values()) for w in W.values() if len(w)==n)
print('weeks of',n,'in which it stood still though a run would pay: works',sorted(C.items()))
A=[w for w in W.values() if len(w)==n and sum(still(r) for r in w.values())==n]
print('all weeks:',len(A)); q=lambda v:[round(sorted(v)[int((len(v)-1)*x)],3) for x in(.1,.25,.5,.75,.9)] if v else []
def why(w):
    r=w[days[-1]]; cold=r['state'] in('Cold','Derelict'); L=collections.Counter(x['lacks'] for x in w.values()).most_common(1)[0][0]
    if r['coin']+r['free']<.1*r['week']: return ('cold' if cold else 'warm')+', no coin'
    if L!='-': return ('cold' if cold else 'warm')+', stuff lacks'
    return ('cold' if cold else 'warm')+', coin, '+('wishes little' if r['wished']<.1 else 'wishes to')
D=collections.defaultdict(list)
for w in A: D[why(w)].append(w)
for k,T in sorted(D.items(),key=lambda x:-len(x[1])):
    e=[w[days[-1]] for w in T]
    print(f'{len(T):4} {k:28} price/cost',q([r['going']/max(r['each'],1e-9) for r in e]),'month at full pace / town buys',q([r['week']/max(r['each'],1e-9)*4.35/max(r['sold'],1e-3) for r in e]),'wished',q([r['wished'] for r in e]),'able',q([r['able'] for r in e]))
    print('        ',collections.Counter(r['good'] for r in e).most_common(8),collections.Counter(r['lacks'] for r in e if r['lacks']!='-').most_common(4))
print('willing idle ones, weeks each:',sorted(collections.Counter(idle.values()).items()))
if len(sys.argv)>2:
    T=D['warm, coin, wishes little']
    for w in sorted(T,key=lambda w:-w[days[-1]]['week'])[:45]:
        r=w[days[-1]]; print(f"W{r['id']} {r['good']:18} T{r['town']} {r['state']:8} week £{r['week']:.2f} price {r['going']:.4g} cost {r['each']:.4g} wished {r['wished']:.3f} able {r['able']:.2f} coin {r['coin']:.1f} firm {r['firm']:.0f} works {r['works']:.0f} sales {r['sales']:.2f} home {r['home']:.4g} town buys £{r['sold']*r['going']:.1f}")
