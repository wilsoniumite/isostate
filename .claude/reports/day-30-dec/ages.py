"""ages.py FILE: each new works against what its founder reckoned: what a measure really costs, how much it means to make, and what holds it up"""
import sys,collections,statistics as st
D={};A=collections.defaultdict(list)
K='id age good town size state going price each full tag wished runs able fed poor lacks coin depth grade hours lies'.split()
for l in open(sys.argv[1],encoding='utf-8',errors='replace'):
    p=l.rstrip().split(',')
    if p[0]=='DEC' and len(p)==20: D[(p[2],p[3],p[4])]=dict(makes=float(p[5]),now=float(p[6]),left=float(p[7]),each=float(p[8]),own=float(p[9]),ore=p[19]=='true')
    if p[0]=='AGE' and len(p)==23:
        r=dict(zip(K,p[1:])); [r.__setitem__(k,float(r[k])) for k in K if k not in('id','good','town','size','state','lacks')]; A[r['id']].append(r)
q=lambda v,n=2:[round(sorted(v)[int((len(v)-1)*x)],n) for x in(.1,.25,.5,.75,.9)] if v else []
S=[(D.get((a[0]['town'],a[0]['good'],a[0]['size'])),a) for a in A.values()]; S=[(d,a) for d,a in S if d]
print(len(A),'new works,',len(S),'with their sum')
def at(a,lo,hi): return [r for r in a if lo<=r['age']<hi]
for lo,hi in((0,120),(120,365),(365,730),(730,1100)):
    T=[(d,at(a,lo,hi)) for d,a in S]; T=[(d,r[-1]) for d,r in T if r]
    if not T: continue
    print(f'\n{lo}-{hi} days old: {len(T)}; states',dict(collections.Counter(r['state'] for d,r in T)))
    print('   a measure really costs / reckoned',q([r['each']/d['each'] for d,r in T if d['each']>0]),' ore',q([r['each']/d['each'] for d,r in T if d['each']>0 and d['ore']]))
    print('   price now / real cost',q([r['going']/r['each'] for d,r in T if r['each']>0 and r['going']>0]),' asks / price',q([r['tag']/r['going'] for d,r in T if r['going']>0 and r['tag']>0]))
    print('   means to make, of all it could',q([r['wished'] for d,r in T]),' makes',q([r['runs'] for d,r in T]),' able',q([r['able'] for d,r in T]),' fed',q([r['fed'] for d,r in T]))
    def why(d,r):
        if r['state'] in('Cold','Derelict'): return 'shut'
        if r['runs']>.2: return 'runs'
        if r['wished']<.1: return 'means to make little: '+('no price' if r['going']<=0 else 'price below a run' if r['going']<r['each'] else 'shelf full' if r['lies']>0 and r['tag']>r['going']*1.05 else 'price would pay')
        return 'wants to: '+('stuff lacks ' if r['fed']<.5 else 'hands or coin lack' if r['able']<.5 else 'does part')
    C=collections.Counter(why(d,r) for d,r in T); W=collections.Counter()
    for d,r in T: W[why(d,r)]+=d['makes']*12*d['left']
    for k,n in C.most_common(): print(f'      {n:4} {W[k]/1e3:7.0f}k  {k}', collections.Counter(r['lacks'] for d,r in T if why(d,r)==k).most_common(4) if 'stuff' in k else '')
print()
big=sorted(S,key=lambda x:-x[0]['makes']*x[0]['left'])[:int(sys.argv[2]) if len(sys.argv)>2 else 14]
for d,a in big:
    print(f"{a[0]['good']} T{a[0]['town']} W{a[0]['id']}: reckoned {d['makes']:.0f} a month at {d['left']:.3f}, cost {d['each']:.3f}")
    for r in a[::max(1,len(a)//5)]: print(f"     {r['age']:5.0f}d {r['state']:8} price {r['going']:.3f} costs {r['each']:.3f} full {r['full']:.3f} asks {r['tag']:.3f} wished {r['wished']:.3f} runs {r['runs']:.3f} able {r['able']:.2f} fed {r['fed']:.2f} poor {r['poor']:.0f} lacks {r['lacks']} coin {r['coin']:.0f} depth {r['depth']:.0f} grade {r['grade']:.2f} hours {r['hours']:.0f} lies {r['lies']:.1f}")
