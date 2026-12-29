"""What an hour and a hectare give on the land, year by year, out of the sheet of `iso-run worth`.

  iso-run worth ... --take-up FILE-1775.world --to 1777 --sheet a.tsv
  python tools/hectare.py a.tsv:1775,1776 b.tsv:1790        a column for each year of each sheet

Values are at the first day's prices. What is counted from day to day begins on the evening on which the world was fetched, so a
year is the difference of two: give the years of a sheet from its first on.
"""
import collections, os, sys, tomllib

def load(f):
    d=collections.defaultdict(dict); good={}
    for line in open(f,encoding='utf8'):
        p=line.rstrip('\n').split('\t')
        y=int(p[0])
        if p[1]=='land': d[y][p[2]]=float(p[3])
        elif p[1]=='hours': d[y]['h.'+p[2]]=float(p[3])
        elif p[1]=='figure': d[y]['f.'+p[2]]=float(p[3])
        elif p[1]=='good': good[(y,p[2])]=[float(x) for x in p[4:]]
    return d,good
JOBS=['plough','sow','weed','water','reap','lift','pick','hay','thresh','beasts','fell','cart','other']
def year(d,y):
    a=d[y]; b=d.get(y-1) or {}
    cum=lambda k: a.get(k,0)-b.get(k,0)
    return a,cum
facts=tomllib.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)),'..','facts','living','crops.toml'),'rb'))
CR={c['key']:c for c in facts['crop']}
CORN=['wheat','barley','oats','rye','maize','rice','millet']
cols=[]
for a in sys.argv[1:]:
    f,ys=a.rsplit(':',1)
    if not ys.replace(',','').isdigit(): sys.exit(__doc__)
    d,g=load(f)
    for y in ys.split(','): cols.append((os.path.basename(f).split('.')[0][-4:]+' '+y,d,g,int(y)))
def row(n,f,fm='%9.1f'):
    v=[]
    for c in cols:
        a,cum=year(c[1],c[3])
        try: v.append(fm%f(a,cum,c[2],c[3]))
        except (ZeroDivisionError,KeyError): v.append('%9s'%'-')
    print('%-46s'%n+''.join(v))
print('%-46s'%''+''.join('%9s'%c[0] for c in cols))
G=lambda a,k:a.get(k,0)
H=lambda a:a['f.heads']
WH=('great','small')
hands=lambda c,j=None,w=None:sum(c('hectare.work.%s.%s.hands'%(jj,ww)) for jj in ([j] if j else JOBS) for ww in ([w] if w else WH))
row('people',lambda a,c,g,y:H(a),'%9.0f')
row('live off the land, of all',lambda a,c,g,y:G(a,'lives.land.heads')/sum(v for k,v in a.items() if k.startswith('lives.') and k.endswith('heads')),'%9.3f')
row('others, heads',lambda a,c,g,y:sum(v for k,v in a.items() if k.startswith('lives.') and k.endswith('heads'))-G(a,'lives.land.heads'),'%9.0f')
row('ploughland, ha a head',lambda a,c,g,y:G(a,'hectare.ground.plough')/H(a),'%9.3f')
row('grass and common, ha a head',lambda a,c,g,y:(G(a,'hectare.ground.meadow')+G(a,'hectare.ground.pasture')+G(a,'hectare.ground.common'))/H(a),'%9.3f')
row('orchard, ha a head',lambda a,c,g,y:G(a,'hectare.ground.orchard')/H(a),'%9.3f')
row('families hold, of fields and grass',lambda a,c,g,y:G(a,'hectare.own.fields')/a['hectare.fields'],'%9.3f')
row('hours worked on land a head of all: great',lambda a,c,g,y:hands(c,None,'great')/H(a))
row('  families',lambda a,c,g,y:hands(c,None,'small')/H(a))
row('  both',lambda a,c,g,y:hands(c)/H(a))
row('  of them for families, share',lambda a,c,g,y:hands(c,None,'small')/hands(c),'%9.3f')
for j in JOBS: row('    '+j,lambda a,c,g,y:hands(c,j)/H(a))
row('hours a grown one who lives off the land',lambda a,c,g,y:hands(c)/G(a,'lives.land.grown'),'%9.0f')
row('benches, works, builders.. hours a head',lambda a,c,g,y:(a['h.benches']+a['h.works']+a['h.builders']+a['h.carts']+a['h.servants']+a['h.others'])/H(a))
row('land hours, share of all hours worked',lambda a,c,g,y:(a['h.own ground']+a['h.farms'])/(a['h.own ground']+a['h.farms']+a['h.benches']+a['h.works']+a['h.builders']+a['h.carts']+a['h.servants']+a['h.others']),'%9.3f')
DUG={'ore','stone'}
def val(a,c,g,y,who=(2,3)):
    return sum((x[4+w]-x[12+w])*x[0] for (yy,k),x in g.items() if yy==y and k not in ('silver','gold','argentite','coking_coal','black_coal','clay','limestone','galena','magnetite') for w in who)
row('what the land gives, pounds a head, first prices',lambda a,c,g,y:val(a,c,g,y)/H(a),'%9.2f')
row('  pounds for 1000 hours, both',lambda a,c,g,y:1e3*val(a,c,g,y)/hands(c),'%9.2f')
row('  great farms',lambda a,c,g,y:1e3*val(a,c,g,y,(3,))/hands(c,None,'great'),'%9.2f')
row('  families',lambda a,c,g,y:1e3*val(a,c,g,y,(2,))/hands(c,None,'small'),'%9.2f')
row('  pounds a hectare farmed',lambda a,c,g,y:val(a,c,g,y)/a['hectare.farmed'],'%9.2f')
cut=lambda c,k:c('hectare.cut.%s.great'%k)+c('hectare.cut.%s.small'%k)
sown=lambda c,k:c('hectare.sown.%s.great'%k)+c('hectare.sown.%s.small'%k)
row('corn sown, ha a head',lambda a,c,g,y:sum(sown(c,k) for k in CORN)/H(a),'%9.3f')
row('corn reaped, t/ha sown',lambda a,c,g,y:sum(cut(c,k) for k in CORN)/sum(sown(c,k) for k in CORN),'%9.2f')
seed=lambda k:list(CR[k].get('seed_t_ha',{'x':0}).values())[0]
row('corn after seed, t/ha sown',lambda a,c,g,y:sum(cut(c,k)-sown(c,k)*seed(k) for k in CORN)/sum(sown(c,k) for k in CORN),'%9.2f')
for k in ['barley','millet','wheat','maize','groundnuts','clover']: row('  %s t/ha'%k,lambda a,c,g,y:cut(c,k)/sown(c,k),'%9.2f')
MAP={'plough':'plough','sow':'sow','weed':'weed','reap':'reap','thresh':'thresh'}
def eff(c,j):
    asked=sum(c('hectare.work.%s.%s.asked'%(j,w))-c('hectare.work.%s.%s.undone'%(j,w)) for w in WH)
    return hands(c,j)/asked
def hrs(a,c,k):
    own=a['hectare.bears.%s.own'%k]/a['hectare.bears.%s.ha'%k]
    more=cut(c,k)/sown(c,k)/CR[k]['yields_t_ha']; t=0
    for j,h in CR[k]['hours'].items():
        by=0.4+0.6*more if j=='reap' else more if j=='thresh' else 1
        done=1.0
        if j=='weed': done=1-(sum(c('hectare.work.weed.%s.undone'%w) for w in WH)/sum(c('hectare.work.weed.%s.asked'%w) for w in WH))
        t+=h*by*eff(c,j if j in JOBS else 'lift')*done
    return t*(1+.5*own)
for k in ['barley','millet','wheat','maize','groundnuts']:
    row('  %s: hours a hectare, without fallow'%k,lambda a,c,g,y:hrs(a,c,k),'%9.0f')
    row('    kg after seed an hour',lambda a,c,g,y:1000*(cut(c,k)/sown(c,k)-seed(k))/hrs(a,c,k),'%9.2f')
row('ploughing done with teams, of what is done',lambda a,c,g,y:sum(c('hectare.work.plough.%s.teams'%w) for w in WH)/sum(c('hectare.work.plough.%s.asked'%w)-c('hectare.work.plough.%s.undone'%w) for w in WH),'%9.3f')
row('hoeing done, of what is asked',lambda a,c,g,y:1-sum(c('hectare.work.weed.%s.undone'%w) for w in WH)/sum(c('hectare.work.weed.%s.asked'%w) for w in WH),'%9.3f')
for s in ['nitrogen','phosphorus','potassium','mould','sweet']: row('soil '+s,lambda a,c,g,y:G(a,'hectare.soil.'+s)/a['hectare.tilled'],'%9.2f')
row('foul',lambda a,c,g,y:G(a,'hectare.soil.foul')/a['hectare.ground.plough'],'%9.3f')
row('resting, of the ploughland',lambda a,c,g,y:1-sum(G(a,'hectare.bears.%s.ha'%k) for k in CR if CR[k]['hours'].get('plough',0)>99 or k=='clover')/a['hectare.ground.plough'],'%9.3f')
row('beasts: grass eaten of what grows',lambda a,c,g,y:G(a,'grass.eaten')/a['grass.grows'],'%9.2f')
for k in ['goats','dairy_cows','beef_cattle','sheep','pigs','oxen','water_buffalo','horses']: row('  %s for 100 people'%k,lambda a,c,g,y:100*G(a,'heads.'+k)/H(a),'%9.2f')
for k in ['stores.horses','stores.oxen','stores.buffaloes','stores.camels']: row(k,lambda a,c,g,y:G(a,k),'%9.0f')
row('wage, pounds in 1000 h',lambda a,c,g,y:1000*a['f.wage'],'%9.2f')
row('family hour beside the farm wage',lambda a,c,g,y:G(a,'hectare.small.hour')/a['hectare.wage'],'%9.2f')
row('clover and turnips: farms, by land',lambda a,c,g,y:G(a,'hectare.took.clover_turnips')/a['hectare.tilled'],'%9.2f')
row('  clover on the ploughland',lambda a,c,g,y:G(a,'hectare.bears.clover.ha')/a['hectare.ground.plough'],'%9.3f')
row('  turnips on the ploughland',lambda a,c,g,y:G(a,'hectare.bears.turnips.ha')/a['hectare.ground.plough'],'%9.3f')
for i in ['selective_breeding']: row(i+': known, by land',lambda a,c,g,y:G(a,'hectare.known.'+i)/a['hectare.tilled'],'%9.2f')
row('sowing by drill, part meant',lambda a,c,g,y:G(a,'hectare.tool.sow.seed_drill')/sum(v for q,v in a.items() if q.startswith('hectare.tool.sow.')),'%9.2f')
