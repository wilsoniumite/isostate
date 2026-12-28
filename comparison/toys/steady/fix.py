"""What a head makes and uses in several histories, all at one set of prices.

The sheets come from `iso-run worth ... --sheet FILE.tsv`. The prices are those of the first sheet: of each good the
median over its years of what it cost beside everything else in that year. First-day prices mislead (a tonne of books
stood at 1,841 pounds then and at 250 later), and so do the prices of any one year.

  python fix.py BASE.tsv A.tsv:1775-1779:without B.tsv:1775-1779:with      a table, the first column being 1
  python goes.py BASE.tsv A.tsv:1775-1779                                  where it goes: homes, builders, spoiled, stores
  python movers.py BASE.tsv A.tsv 1751-1754 1775-1779                      which goods homes use less of and more of
  python seats.py A.tsv:1775-1779                                          what the hours at benches go to
"""
import sys,statistics as st; sys.path.insert(0,__import__('os').path.dirname(__file__))
from sheet import *
# fix.py REF FILE:FROM-TO[:label] ... : everything at one set of prices: of each good the median over the years of REF of its price beside the price of a basket of first-day goods
SILV={'silver','gold'}
SERVED=None
def weights(ref):
    Y=load(ref); lev={}
    for y,d in Y.items():
        r=sorted(x['price']/x['first'] for g,x in d['good'].items() if x['first']>0 and x['took'][0]*x['first']>0)
        lev[y]=st.median(r)
    W={}
    for g in {g for d in Y.values() for g in d['good']}:
        v=[d['good'][g]['price']/lev[y] for y,d in Y.items() if g in d['good'] and d['good'][g]['sold']>0]
        W[g]=st.median(v) if v else 0
    # What was sold by the gram at mad prices is weighed as its neighbours are.
    for g in ('rice','rye'): 
        if g in W and 'wheat' in W: W[g]=min(W[g],W['wheat'])
    if 'manure' in W: W['manure']=0.02
    return W
H=["own ground","farms","benches","works","builders","carts","servants","others"]
def measure(f,ys,W,food=None):
    Y=load(f); ys=[y for y in ys if y in Y]; m=mean(Y,ys); G=m['good']
    served={g for g,x in G.items() if x['took'][0]<0.3*sum(x['gave']) and x['fam'] in('service','message') and g not in('paper','books_newspapers')}
    u=lambda fam=None,no=(): sum((sum(x['gave']) if g in served else x['took'][0])*W.get(g,0) for g,x in G.items() if g not in SILV and g not in no and (fam is None or x['fam'] in fam))
    n=lambda ks: sum(sum(x['gave'][k]-x['took'][k] for k in ks)*W.get(g,0) for g,x in G.items() if g not in SILV)
    r=dict(people=m['heads'],homes=u(),nobooks=u(no=('books_newspapers',)),food=u(['food']),cloth=u(['cloth']),fuel=u(['fuel']),things=u(['house','wood','stone','metal','machine','chemical','vehicle']),serv=u(['service','message']),
      land=n((2,3)),benches=n((1,)),works=n((4,)),made=n((1,2,3,4,6,7)),build=-n((5,)),hours=sum(m['hours'][h] for h in H),hland=m['hours']['own ground']+m['hours']['farms'],hbench=m['hours']['benches'],hworks=m['hours']['works'],wage=1e3*m['wage'])
    dv=lambda a,b: 1e3*a/b if b else 0
    r['an_hour']=dv(r['made'],r['hours']); r['land_hour']=dv(r['land'],r['hland']); r['bench_hour']=dv(r['benches'],r['hbench']); r['works_hour']=dv(r['works'],r['hworks'])
    # How it stands at home: hours of housework a head and year, and for a hearth and day beside children and the old; how well the house is kept; the year of work by custom; ready to marry, children to a woman, years a newborn would live
    h=m['home']
    if h: r.update(housework=365*(h['house']+h['small']+h['old']),a_hearth=h['house']/max(h['hearths'],1e-9),kept=h['kept'],all_work=r['hours']+365*(h['house']+h['small']+h['old']),year=h['year'],ready=h['ready'],children=h['born'],lives=h['lives'])
    return r
if __name__=='__main__':
    W=weights(sys.argv[1]); cols=[]
    for a in sys.argv[2:]:
        p=a.split(':'); drv=''
        if len(p[0])==1: p=[p[0]+':'+p[1]]+p[2:]
        x,y=(p[1].split('-')+[None])[:2]; cols.append((p[2] if len(p)>2 else p[0].split('/')[-1][:10]+' '+p[1][2:4],measure(p[0],range(int(x),int(y or x)+1),W)))
    b=cols[0][1]
    print(f"{'':<12}"+''.join(f"{n[-15:]:>16}" for n,_ in cols))
    for k in b: print(f"{k:<12}"+''.join(f"{m[k]:>9.4g}{(m[k]/b[k] if b[k] else 0):>7.3f}" for _,m in cols))
