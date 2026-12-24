# A toy, not the game: numbers are made up, only the order of the outcomes is worth anything. 24 December 2026.
# Households that eat, store and remember, in 64 towns with a market each. Does learnt fear, and fear one hears of, save people or starve them?
# A month: farmers sell; everybody bids; one price in a town. Yields differ by town and year. Units: one month's full meals.
import numpy as np, sys, time
T,M,Y=64,30,120; side=8
xy=np.array([(i,j) for i in range(side) for j in range(side)]); d=np.abs(xy[:,None]-xy[None]); d=np.minimum(d,side-d).sum(2)
near=(d==1)*1.0; near/=near.sum(1,keepdims=True)
def live(rule,a=0.0,when=True,kind=False,born=0.0,weight=5.0,trade=0.0,fixed=0.0,seed=1,fade_years=10,carry=0.0,mean=1.06,local=.18,region=.10,full=False):
    r=np.random.default_rng(seed)
    b=np.exp(r.normal(0,.45,(T,M))); b/=b.mean(1,keepdims=True); b.sort(1)         # purses, uneven
    s=np.full((T,M),.5); usual=np.full(T,.7); barn=np.zeros(T)
    often=np.full((T,M),.02); f=.5**(1/(12*fade_years)); hungry=dead=poor=0.; low=b<np.quantile(b,.25); ps=[]; st=[]; meals=0.; rot=0.
    for y in range(Y):
        Q=mean*12*np.exp(r.normal(0,local,T)+r.normal(0,region)); barn=barn+Q*M
        for m in range(12):
            offer=barn/(12-m); 
            if kind:
                k5=often.reshape(T,5,M//5).mean(2); heard=np.repeat(near@k5,M//5,1)       # those who live as one does, in the towns next door
            else: heard=np.repeat((near@often.mean(1))[:,None],M,1)
            felt=(1-a)*often+a*heard
            if born>0: felt=(weight*3.0/born+fade_years*felt)/(weight+fade_years)     # what one is born expecting, once in so many years for three months, weighed against what one has lived
            if rule=="fixed": want=np.full((T,M),fixed)
            else: want=np.maximum(0,3.0*np.log(np.maximum(felt*9/.30,1e-9)))   # months; shortages last 3 months on the mean, a month without bread hurts ten times its price
            gap=np.maximum(want-s,0)
            lo,hi=np.full(T,.02),np.full(T,60.)
            def ask(p):
                P=p[:,None]; eat=np.minimum(1,.7*b/P)
                # fear sets how much, the price sets when
                w=(1/(1+np.exp(np.clip((p/usual-1.0)*8,-50,50))))[:,None] if when else 1.
                lay=np.minimum(gap/3,.3*b/P)*w
                return eat,lay
            for _ in range(18):
                mid=np.sqrt(lo*hi); e,l=ask(mid); over=(e+l).sum(1)>offer
                lo=np.where(over,mid,lo); hi=np.where(over,hi,mid)
            p=np.sqrt(lo*hi); e,l=ask(p); got=np.minimum(1,offer/np.maximum((e+l).sum(1),1e-9))[:,None]; e,l=e*got,l*got
            barn=np.maximum(barn-(e+l).sum(1),0)
            usual*=(p/usual)**.03
            if trade>0:                                                      # carts go where it is dearer by more than a third
                lp=np.log(p); go=np.clip(lp[None]-lp[:,None]-.3,0,2)*(near>0)*trade; go*=np.minimum(1,.5/np.maximum(go.sum(1,keepdims=True),1e-9)); f_=barn[:,None]*go; barn=barn-f_.sum(1)+f_.sum(0)
            short=e<.75                                                     # what the market alone would have given
            take=np.minimum(s,np.maximum(1-e,0)*np.where(short,1,.0)); ate=e+take; s=(s-take+l)*(1-.012)
            often=often*f+(1-f)*12*short                                     # months short in a year, fading
            if y>=30: hungry+=(ate<.7).mean(); dead+=np.maximum(.7-ate,0).mean(); poor+=(ate<.7)[low].mean(); ps.append(np.log(p)); st.append(s.mean()); meals+=1
        barn*=carry
    return dict(poor=100*poor/meals,hungry=100*hungry/meals,lack=100*dead/meals,store=np.mean(st),swing=np.array(ps).std())
def job(a): n,k,q=a; return n,live(seed=q,**k)
if __name__=="__main__":
    from concurrent.futures import ProcessPoolExecutor
    t=time.time(); C=[]
    for c,tr in ((0.0,0.0),(0.0,.25),(.6,.25)):
        w=f"farmers keep {c:.1f}, carts {'go' if tr else 'none'} | "
        C+=[(w+"nobody keeps anything",dict(rule="fixed",fixed=0,carry=c,trade=tr)),(w+"all keep 4 months",dict(rule="fixed",fixed=4,carry=c,trade=tr)),(w+"learnt from own shortages, born without fear",dict(rule="own",carry=c,trade=tr))]
        for n in (10,20,50,100): C+=[(w+f"born expecting one in {n} years",dict(rule="own",born=n,carry=c,trade=tr))]
        C+=[(w+"born expecting one in 20 years, counts for 20 years",dict(rule="own",born=20,weight=20.,carry=c,trade=tr))]
    jobs=[(n,k,q) for n,k in C for q in range(1,9)]; out={}
    with ProcessPoolExecutor(10) as ex:
        for n,r in ex.map(job,jobs): out.setdefault(n,[]).append(r)
    assert len(set(n for n,_ in C))==len(C)
    for n,_ in C:
        x=out[n]; g=lambda k: np.mean([i[k] for i in x])
        print(f"{n:74s} hungry {g('hungry'):5.2f}% ({min(i['hungry'] for i in x):.2f}-{max(i['hungry'] for i in x):.2f})  poorest quarter {g('poor'):5.2f}%  lack {g('lack'):.3f}  store {g('store'):4.1f} mo  swing {g('swing'):.2f}")
    print(round(time.time()-t),"s")
