"""parts.py FILE: what a founder reckoned a measure would cost, part by part, and what it costs him later"""
import sys,collections
P='goods fuel wages ground wear waiting carriage'.split()
D=collections.defaultdict(list); A=collections.defaultdict(dict)
for l in open(sys.argv[1],encoding='utf-8',errors='replace'):
    p=l.rstrip().split(',')
    if p[0]=='PDEC': D[(p[2],p[3],p[1])].append(dict(size=float(p[4]),recipe=p[5],each=float(p[6]),now=float(p[7]),left=float(p[8]),makes=float(p[16]),**{k:float(x) for k,x in zip(P,p[9:16])}))
    elif p[0]=='PAGE': A[p[1]][int(p[2])]=dict(on=p[3],town=p[4],good=p[5],size=float(p[6]),recipe=p[7],state=p[8],small=p[9],each=float(p[10]),full=float(p[11]),going=float(p[12]),atpace=float(p[13]),runs=float(p[21]),fed=float(p[22]),able=float(p[23]),**{k:float(x) for k,x in zip(P,p[14:21])})
q=lambda v:[round(sorted(v)[int((len(v)-1)*x)],2) for x in(.1,.25,.5,.75,.9)] if v else []
print('decisions',sum(map(len,D.values())),'works',len(A))
for lo,hi in((0,60),(150,250),(340,460),(600,740)):
    J=[]
    for i,w in A.items():
        T=[a for a in w if lo<=a<hi]
        if not T: continue
        r=w[min(T) if lo==0 else max(T)]; d=[x for x in D.get((r['town'],r['good'],r['on']),[]) if x['recipe']==r['recipe']]
        if d: J.append((min(d,key=lambda x:abs(x['size']-r['size'])),r))
    if not J: continue
    print(f'== {lo}..{hi} days after: joined {len(J)}, small {sum(r["small"]=="true" for d,r in J)}')
    for name,S in(('large',[x for x in J if x[1]['small']!='true']),('small',[x for x in J if x[1]['small']=='true'])):
        S=[x for x in S if x[0]['each']>0]
        if len(S)<8: continue
        print(' ',name,len(S),'cost now/reckoned',q([r['each']/d['each'] for d,r in S]),'| at its own pace/reckoned',q([r['atpace']/d['each'] for d,r in S]),'| price now/price it counted on',q([r['going']/d['left'] for d,r in S if d['left']>0 and r['going']>0]),'| price/cost now',q([r['going']/r['each'] for d,r in S if r['going']>0]))
        print('     by how much of the reckoned cost each part has grown, mean:',' '.join(f"{k} {sum((r[k]-d[k])/d['each'] for d,r in S)/len(S):+.2f}" for k in P),'| middle:',' '.join(f"{k} {q([(r[k]-d[k])/d['each'] for d,r in S])[2]:+.2f}" for k in P))
        print('     parts as reckoned, mean:',' '.join(f"{k} {sum(d[k]/d['each'] for d,r in S)/len(S):.2f}" for k in P))
        W=[(d,r) for d,r in S if r['each']>1.3*d['each']]
        print('     dearer by three tenths or more:',len(W),collections.Counter(max(P,key=lambda k:r[k]-d[k]) for d,r in W).most_common(),collections.Counter(r['good'] for d,r in W).most_common(8))
