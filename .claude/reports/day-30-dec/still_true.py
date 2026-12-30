"""still_true.py FILE..: works whose price would pay a run and that stand still, without those that work up what is reaped once a year"""
import sys,collections,re,glob
K='day id good town state small going each wished runs able coin firm free owes run week works sales home lacks sold'.split()
HARVEST={'fruit','vegetables','sugar_beet','grapes','hops','olives'}
# goods of which every way of making takes something of the harvest that does not keep, or that the facts give a campaign
t='\n'.join(open(f,encoding='utf-8').read() for f in glob.glob('D:/WS/isostate-work/merge/facts/goods/*.toml'))
ways=collections.defaultdict(list)
for b in re.split(r'\n\[\[recipe\]\]\n',t)[1:]:
    b=b.split('\n[[')[0]; m=re.search(r'^makes = \{ (\w+)',b,re.M); k=re.search(r'^takes = \{(.*)\}',b,re.M)
    if m: ways[m[1]].append(bool(k and any(re.search(r'\b'+h+r' =',k[1]) for h in HARVEST)) or 'campaign_months' in b)
season={'jam','dried_fruit','pickled_vegetables','bottled_fruit','canned_food','wine','sugar','frozen_food'}
print('of the season:',sorted(season))
for f in sys.argv[1:]:
    R=[]
    for l in open(f,encoding='utf-8',errors='replace'):
        p=l.rstrip().split(',')
        if len(p)==len(K)+1:
            r=dict(zip(K,p[1:])); [r.__setitem__(k,float(r[k])) for k in K if k not in('good','town','state','small','lacks')]; R.append(r)
    L=[r for r in R if r['small']=='false']; P=[r for r in L if r['going']>r['each']*1.1]; S=[r for r in P if r['runs']<.05]
    p=[r for r in P if r['good'] not in season]; s=[r for r in S if r['good'] not in season]
    poor=[r for r in s if r['coin']<.1*r['week']]
    print(f"{f}: larger works {len(L)}; a run would pay {len(P)}, still {len(S)} | without the season: would pay {len(p)}, still {len(s)}, of these an empty purse {len(poor)}, of these without debts {sum(r['owes']<=0 for r in poor)}, firm has none either {sum(r['coin']+r['free']<.1*r['week'] for r in s)}")
    print('    lacks',collections.Counter(r['lacks'] for r in s).most_common(8)); print('    goods',collections.Counter(r['good'] for r in s).most_common(12))
