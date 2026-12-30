"""wish.py FILE: which term makes the wish of a works small that would earn by it"""
import sys,collections
K='day id good line most flow need lies ripe cover roofed pays cheaper may lode dam bg'.split()
L={}
for l in open(sys.argv[1]):
    p=l.rstrip().split(',')[1:]
    if len(p)==len(K): L[(p[1],p[3])]=dict(zip(K,p))
C=collections.defaultdict(list)
for r in L.values():
    f={k:float(r[k]) for k in('most','flow','need','lies','ripe','cover','roofed','pays','cheaper','dam','bg')}
    if r['may']=='false': k='law or air'
    elif f['roofed']<.1: k='no roof'
    elif f['cheaper']>.5*f['most']: k='a cheaper bench of its own makes it'
    elif f['lies']>.5*f['cover']*max(f['flow']+f['need'],.1*f['most']) and f['lies']>.3*f['most']: k='much lies on the shelf'
    elif f['pays']<.1: k='price'
    elif f['flow']+f['need']<.1*f['most']: k='sold nothing of late, shelf nearly empty'
    else: k='else'
    C[k].append((r['good'],f))
q=lambda v:[round(sorted(v)[int((len(v)-1)*x)],2) for x in(.25,.5,.75)]
for k,T in sorted(C.items(),key=lambda x:-len(x[1])):
    print(f'{len(T):4} {k:42} weeks of full making that lie',q([f['lies']/max(f['most'],1e-9) for g,f in T]),'flow/most',q([f['flow']/max(f['most'],1e-9) for g,f in T]),'brings/cost',q([f['bg'] for g,f in T])); print('        ',collections.Counter(g for g,f in T).most_common(10))
