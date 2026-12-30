"""room_parts.py FILE LASTDAY: what each founder counted on selling, by its parts, and what his works makes some years later"""
import sys,collections,statistics as st
D=[];E=[]
for l in open(sys.argv[1],encoding='utf-8',errors='replace'):
    p=l.rstrip().split(',')
    if p[0]=='DEC' and len(p)==20: D.append(dict(day=int(p[1]),town=p[2],good=p[3],size=p[4],makes=float(p[5]),now=float(p[6]),left=float(p[7]),each=float(p[8]),own=float(p[9]),sake=p[10]=='true',used=float(p[11]),miss=float(p[12]),cheaper=float(p[13]),rivals=float(p[14]),others=float(p[15]),wish=float(p[16]),mk=float(p[17]),oth=float(p[18]),ore=p[19]=='true'))
    if p[0]=='END': E.append(dict(town=p[2],good=p[3],on=int(p[4]),state=p[5],founded=int(p[6]),makes=float(p[7]),sales=float(p[8]),small=p[9]=='true',price=float(p[10]),sold=float(p[11]),sizes=p[12].split('/')))
last=int(sys.argv[2]); by=collections.defaultdict(list)
for e in E: by[(e['town'],e['good'])].append(e)
M=[]
for d in D:
    c=[e for e in by[(d['town'],d['good'])] if d['size'] in e['sizes'] and 0<=e['on']-d['day']<400]
    if c: M.append((d,min(c,key=lambda e:e['on']-d['day'])))
print(len(D),'decisions',len(E),'works,',len(M),'matched')
R=[(d,e) for d,e in M if last-d['day']>=2*365 and d['makes']>0]
val=lambda d: d['makes']*12*d['left']
def show(name,S):
    if not S: return
    w=sum(val(d) for d,e in S); got=sum(e['makes']*12*d['left'] for d,e in S if e['state'] in('Running','Slack'))
    op=[e for d,e in S if e['state'] in('Running','Slack')]
    print(f"{name:46} {len(S):5} plans {w/1e3:7.0f}k a year; open {100*len(op)/len(S):3.0f}%; made of what was planned: all {got/max(w,1)*100:4.0f}%, the middle one {st.median([e['makes']/d['makes'] if e['state'] in('Running','Slack') else 0 for d,e in S])*100:4.0f}%")
show('all, two years and more later',R)
def share(d,k): 
    pos={x:max(d[x],0) for x in('miss','cheaper','rivals','others','wish')}; s=sum(pos.values()); return pos[k]/s if s>0 else 0
for k,n in(('miss','counts mostly on what is missing today'),('cheaper','... on people buying more when cheaper'),('rivals','... on rivals that would stop'),('others','... on kitchens and carters that would stop'),('wish','... on those who go without')): show(n,[x for x in R if share(x[0],k)>.5])
for a,b in((0,.05),(.05,.2),(.2,.5),(.5,1),(1,2),(2,5),(5,1e9)): show(f'plans {a}-{b} of all that is used in reach',[x for x in R if x[0]['used']>0 and a<=x[0]['makes']/x[0]['used']<b])
show('nothing used yet in reach',[x for x in R if x[0]['used']<=0])
for a,b in((0,.3),(.3,.6),(.6,.9),(.9,2)): show(f'reckons with a price of {a}-{b} of today',[x for x in R if x[0]['now']>0 and a<=x[0]['left']/x[0]['now']<b])
C=collections.defaultdict(lambda:[0,0,0]); 
for d,e in R: c=C[d['good']]; c[0]+=val(d); c[1]+=(e['makes']*12*d['left'] if e['state'] in('Running','Slack') else 0); c[2]+=1
print('goods with the largest plans:'); [print(f'   {g:22} {c[2]:4} plans {c[0]/1e3:6.0f}k, made {c[1]/max(c[0],1)*100:4.0f}%') for g,c in sorted(C.items(),key=lambda x:-x[1][0])[:22]]
print()
q=lambda v:[round(st.quantiles(v,n=10)[i],2) for i in(0,2,4,6,8)] if len(v)>9 else v
for name,S in(('open',[x for x in R if x[1]['state'] in('Running','Slack')]),('shut',[x for x in R if x[1]['state'] not in('Running','Slack')])):
    S=[x for x in S if x[1]['price']>0 and x[0]['now']>0]
    print(name,len(S),'| price at last / price when it was decided',q([e['price']/d['now'] for d,e in S]),'| / price it reckoned with',q([e['price']/d['left'] for d,e in S]),'| / its own cost for one',q([e['price']/d['each'] for d,e in S if d['each']>0]))
    print('    states',collections.Counter(e['state'] for d,e in S).most_common(6),'small',sum(e['small'] for d,e in S),'| sales a year / planned',q([e['sales']/val(d) for d,e in S]))
    print('    sold in its town at last, measures a month / used in reach when decided',q([e['sold']/d['used'] for d,e in S if d['used']>0]))
print('days from decision to opening list (founded-day)',q([e['founded']-d['day'] for d,e in R]))
B=[(d,e) for d,e in R if e['price']>e and False] if False else [x for x in R if x[1]['price']>=x[0]['each']*1.1 and x[0]['each']>0]
print('price at last at least a tenth above its cost:',len(B),'of',len(R),'; of these make nothing',sum(e['makes']<=0.01*d['makes'] for d,e in B),collections.Counter(e['state'] for d,e in B).most_common(5))
for d,e in sorted(B,key=lambda x:-val(x[0]))[:14]: print(f"   {d['good']:18} T{d['town']} planned {d['makes']:.1f} at {d['left']:.3f}, cost {d['each']:.3f}; now {e['state']} makes {e['makes']:.2f}, price {e['price']:.3f}, sold here {e['sold']:.1f}, used then {d['used']:.1f}")
