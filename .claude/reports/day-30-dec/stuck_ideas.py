"""stuck_ideas.py FOLDER: an opened game (`iso-run opened --facts --state last`): which ideas have not come though their year has, what each waits for, and how many others hang on it"""
import json,sys,glob,re,collections,tomllib
D=sys.argv[1]
R=json.load(open(f'{D}/facts/ideas.json'))['rows']; GR=json.load(open(f'{D}/facts/goods.json'))['rows']
G=[g['name'] for g in GR]; keys=[i['name'] for i in R]
I={i['name']:dict(i,key=i['name'],after=[keys[a] for a in i['after']],in_use=[[G[g] for g in l] for l in i['in_use']]) for i in R}
rows=json.load(open(f'{D}/state-last/knowing/ideas.json'))['rows']; assert len(rows)==len(keys),(len(rows),len(keys))
seen=json.load(open(f'{D}/state-last/knowing/seen.json')); last=seen['last']['rows'] if isinstance(seen['last'],dict) else seen['last']
assert len(last)==len(G),(len(last),len(G))
today=max(x for x in last if x is not None); use={g:(d is not None and today-d<1095) for g,d in zip(G,last)}
yr=lambda d:1750+(d or 0)/365
bad=[k for k,r in zip(keys,rows) if r['year']!=I[k]['year']]; print('order right:',not bad,bad[:4],'today',round(yr(today),1))
known={k:r for k,r in zip(keys,rows) if r['towns']>0}
year=int(yr(today))
due=[k for k in keys if k not in known and I[k]['year']<=year]
print('known',len(known),'of',len(keys),'| year has come and not known',len(due))
def waits(k):
    i=I[k]; w=[('idea',a) for a in i.get('after',[]) if a not in known]
    for some in i.get('in_use',[]):
        some=[g for g in some if g in use]
        if some and not any(use[g] for g in some): w.append(('goods','/'.join(some)))
    return w
kids=collections.defaultdict(set)
for k,i in I.items():
    for a in i.get('after',[]): kids[a].add(k)
def below(k,s=None):
    s=set() if s is None else s
    for c in kids[k]:
        if c not in s and c in due: s.add(c); below(c,s)
    return s
free=[k for k in due if not waits(k)]; goods=[k for k in due if any(w[0]=='goods' for w in waits(k)) and not any(w[0]=='idea' for w in waits(k))]
print('\nnothing is lacking, only luck:',len(free)); print('  ',', '.join(f"{k} ({I[k]['year']}, {len(below(k))} behind it)" for k in sorted(free,key=lambda k:-len(below(k)))[:30]))
print('\nonly goods are lacking:',len(goods))
for k in sorted(goods,key=lambda k:-len(below(k)))[:25]: print(f"   {k} ({I[k]['year']}), {len(below(k))} behind it: needs {[w[1] for w in waits(k)]}")
print('\nwait for other ideas:',len(due)-len(free)-len(goods))
C=collections.Counter(w[1] for k in due for w in waits(k) if w[0]=='goods'); print('goods lacking, by how many ideas ask:',C.most_common(20))
print('\nhow late what is known came (years after its year):')
L=sorted((yr(r['first'][0] if isinstance(r['first'],list) else r['first'] if isinstance(r['first'],(int,float)) else 0)-I[k]['year'],k) for k,r in known.items()) if any(known.values()) else []
print(json.dumps(next(iter(known.values())))[:200]); print([ (k,round(l)) for l,k in L][-25:])
