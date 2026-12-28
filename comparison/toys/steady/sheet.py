import sys, collections
W=["homes","benches","own","farms","works","builders","carts","others"]
def load(f):
    Y={}
    for l in open(f,encoding='utf-8'):
        p=l.rstrip('\n').split('\t'); y=int(p[0]); d=Y.setdefault(y,dict(good={},hours={},way={},trade={},fig={},home={}))
        k=p[1]
        if k=='figure': d['fig'][p[2]]=float(p[3])
        elif k=='good':
            x=list(map(float,p[4:])); d['good'][p[2]]=dict(fam=p[3],first=x[0],price=x[1],sold=x[2],spoiled=x[3],gave=x[4:12],took=x[12:20])
        elif k=='hours': d['hours'][p[2]]=float(p[3])
        elif k=='home': d['home'][p[2]]=float(p[3])
        elif k=='way': d['way'][(p[2],p[3],p[4])]=(float(p[5]),float(p[6]))
        elif k=='trade': d['trade'][p[2]]=list(map(float,p[3:]))
    return Y
SERVED=None
def mean(Y,ys):
    """mean of several years, a head"""
    out=dict(good={},hours=collections.Counter(),way=collections.Counter(),wayh=collections.Counter(),home=collections.Counter(),heads=0,wage=0)
    n=len(ys)
    for y in ys:
        d=Y[y]; h=d['fig']['heads']; out['heads']+=h/n; out['wage']+=d['fig']['wage']/n
        for g,x in d['good'].items():
            o=out['good'].setdefault(g,dict(fam=x['fam'],first=x['first'],price=0,np=0,sold=0,spoiled=0,gave=[0]*8,took=[0]*8))
            o['price']+=x['price']; o['np']+=1
            o['sold']+=x['sold']/h/n; o['spoiled']+=x['spoiled']/h/n
            for k in range(8): o['gave'][k]+=x['gave'][k]/h/n; o['took'][k]+=x['took'][k]/h/n
        for k,x in d['hours'].items(): out['hours'][k]+=x/h/n
        for k,x in d['home'].items(): out['home'][k]+=x/h/n
        for k,x in d['way'].items(): out['way'][k]+=x[0]/h/n; out['wayh'][k]+=x[1]/h/n
    for o in out['good'].values(): o['price']/=o['np']
    return out
