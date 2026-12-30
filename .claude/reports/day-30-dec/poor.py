"""poor.py FILE: works whose price would pay a run and which stand still: is there coin with them, with their firm, or debts?"""
import sys,collections
K='day id good town state small going each wished runs able coin firm free owes run week works sales home lacks sold'.split()
R=[]
for l in open(sys.argv[1],encoding='utf-8',errors='replace'):
    p=l.rstrip().split(',')
    if p[0]!='POOR' or len(p)!=len(K)+1: continue
    r=dict(zip(K,p[1:])); [r.__setitem__(k,float(r[k])) for k in K if k not in('good','town','state','small','lacks')]; R.append(r)
d=max(r['day'] for r in R); R=[r for r in R if r['day']==d]
q=lambda v:[round(sorted(v)[int((len(v)-1)*x)],1) for x in(.1,.25,.5,.75,.9)] if v else []
for name,S in(('large',[r for r in R if r['small']=='false']),('small rows',[r for r in R if r['small']=='true'])):
    pays=[r for r in S if r['going']>r['each']*1.1]; still=[r for r in pays if r['runs']<.05]
    print(f"{name}: {len(S)} works; price would pay {len(pays)}; of these stand still {len(still)}")
    for n,T in(('stand still',still),('run',[r for r in pays if r['runs']>=.05])):
        if not T: continue
        print('   ',n,dict(collections.Counter(r['state'] for r in T)),'| its coin / a week at full pace',q([r['coin']/max(r['week'],1e-9) for r in T]),'| coin for less than one run',sum(r['coin']<r['run'] for r in T),'| coin for less than a tenth of a week',sum(r['coin']<.1*r['week'] for r in T))
        poor=[r for r in T if r['coin']<.1*r['week']]
        if poor: print('        of the poor: the firm has a week for it',sum(r['free']>r['week'] for r in poor),' a tenth of a week',sum(r['free']>.1*r['week'] for r in poor),' | owes more than its year sold',sum(r['owes']>r['sales'] for r in poor),' owes nothing',sum(r['owes']<=0 for r in poor),' | wishes to run',sum(r['wished']>.1 for r in poor),' | profit a week it misses, all together',round(sum((r['going']/r['each']-1)*r['week'] for r in poor)),' | week they would need',round(sum(r['week'] for r in poor)))
        print('        goods',collections.Counter(r['good'] for r in T).most_common(10))
