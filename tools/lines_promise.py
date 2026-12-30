"""lines_promise.py: in the folder of a game opened with `iso-run opened . --record --out out`: what each line between towns promised in tolls a year, and what it took in each year since"""
import json,struct,collections,datetime,statistics
H=json.load(open('out/happenings.json',encoding='utf-8')); day0=datetime.date(1750,1,1); yr=lambda n:(day0+datetime.timedelta(days=n)).year
L=[];need=set()
for h in H:
    b=h.get('because') or {}
    if h['said']['word']!='building.told.way_opened' or b.get('word') not in('building.line.between','building.line.to_works'): continue
    a=h['said']['args']; link=[x['Link'] for x in h['of'] if 'Link' in x][0]
    L.append((yr(h['day']),[x['WayKind'] for x in a if 'WayKind' in x][0],[x['Number'][0] for x in a if 'Number' in x][0],[x['Coin'] for x in a if 'Coin' in x][0]/1e6,b['args'][-1]['Coin']/1e6,link)); need|=set(range(link,link+4))
D={}
for n in('traffic','toll','way_km'):
    b=open(f'out/figures/{n}.rows','rb').read()
    for i in range(0,len(b)-23,24):
        k,a,c,e,y,v=struct.unpack('<IIIIif',b[i:i+24])
        if k==3 and a in need: D.setdefault((n,a,y&0xffff),[]).append(((y>>16)&0xffff,v))
def g(n,l,y):
    r=D.get((n,l,y))
    if not r: return 0
    w=[v for m,v in r if m==0]; return w[0] if w else sum(v for m,v in r)/len(r)
last=max(y for _,_,y in D); by=collections.defaultdict(list)
for y,k,km,cost,prom,l in L:
    rev=[sum(g('traffic',m,q)*g('toll',m,q)*g('way_km',m,q) for m in range(l,l+4) if m==l or g('way_km',m,y)) for q in range(y+1,min(y+11,last))]
    if len(rev)>=5: by[k].append((y,km,cost,prom,rev))
for k,r in sorted(by.items()):
    first=[sum(x[4][:5])/5/x[3] for x in r]; best=[max(x[4])/x[3] for x in r]; back=[sum(x[4])/x[2] for x in r]
    print(f'kind {k}: {len(r)} lines; promised {sum(x[3] for x in r)/1e3:.0f}k a year for {sum(x[2] for x in r)/1e3:.0f}k of cost; mean of the first five years {sum(sum(x[4][:5])/5 for x in r)/1e3:.0f}k; of what each promised the middle one took {statistics.median(first)*100:.1f}% and in its best year {statistics.median(best)*100:.1f}%; had its cost back in ten years: {sum(b>=1 for b in back)}; took nothing at all: {sum(b==0 for b in best)}')
