"""right.py FILE..: what a measure costs a new works beside what its founder reckoned (PDEC and PAGE lines), for pits and for all others"""
import collections,sys
def rd(f):
    D=collections.defaultdict(list); A=collections.defaultdict(dict)
    for l in open(f,encoding='utf-8',errors='replace'):
        p=l.rstrip().split(',')
        if p[0]=='PDEC': D[(p[2],p[3],p[1])].append((float(p[4]),p[5],float(p[6])))
        elif p[0]=='PAGE': A[p[1]][int(p[2])]=(p[3],p[4],p[5],float(p[6]),p[7],float(p[10]),float(p[21]))
    return D,A
q=lambda v:[round(sorted(v)[int((len(v)-1)*x)],2) for x in(.1,.25,.5,.75,.9)] if v else []
DIG={'clay','china_clay','quartz_sand','sand_gravel','limestone','building_stone','slate_stone','peat','brown_coal','black_coal','coking_coal','anthracite','galena','sphalerite','hematite','magnetite','rock_salt','gypsum','fireclay','marl','chalk'}
for f in sys.argv[1:]:
    D,A=rd(f); J=[]
    for i,w in A.items():
        T=[a for a in w if 150<=a<460]
        if not T: continue
        r=w[max(T)]; d=[x for x in D.get((r[1],r[2],r[0]),[]) if x[1]==r[4]]
        if d: m=min(d,key=lambda x:abs(x[0]-r[3])); J.append((r[2],r[5]/m[2],r[6]))
    n=sum(len(v) for k,v in D.items() if k[1] in DIG); a=sum(map(len,D.values()))
    print(f,'decisions',a,'for pits',n); 
    for name,S in(('pits',[x for x in J if x[0] in DIG]),('others',[x for x in J if x[0] not in DIG])): print('   ',name,len(S),'real/reckoned',q([x[1] for x in S]),'dearer by 3 tenths',sum(x[1]>1.3 for x in S),'run at a tenth or more of what they could',sum(x[2]>.1 for x in S))
