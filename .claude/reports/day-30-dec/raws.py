import collections
K='day id good town small state raw most flow need lies ask floor going price each full offered sold lacks cover stuff wished'.split()
R={}
for l in open('D:/WS/isostate-work/scratch/raws43.txt'):
    p=l.rstrip().split(',')[1:]
    if len(p)==len(K): R[p[1]]={k:(v if k in('good','small','state','raw','stuff','id','town') else float(v)) for k,v in zip(K,p)}
q=lambda v:[round(sorted(v)[int((len(v)-1)*x)],2) for x in(.1,.25,.5,.75,.9)] if v else []
S=[r for r in R.values() if r['state'] not in('Cold','Derelict')]
print('pits warm',len(S),'of',len(R)); P=[r for r in S if r['going']>1.1*r['each'] and r['flow']+r['need']<.1*r['most']]
print('good price, sell under a tenth:',len(P),collections.Counter(r['good'] for r in P).most_common(10))
def why(r):
    if r['lies']<.1*r['most']: return 'no heap'
    if r['ask']>1.1*r['going']: return 'asks more than it goes for'
    return 'heap lies, asks no more than it goes for'
for k,_ in collections.Counter(map(why,P)).most_common():
    T=[r for r in P if why(r)==k]
    print(len(T),k,'| weeks of full digging that lie',q([r['lies']/r['most'] for r in T]),'| ask/going',q([r['ask']/r['going'] for r in T]),'floor/going',q([r['floor']/r['going'] for r in T]),'| going/cost',q([r['going']/r['each'] for r in T]),'| town offers/buys',q([r['offered']/max(r['sold'],1e-6) for r in T]),'| could dig in a month/town buys',q([r['most']*4.35/max(r['sold'],1e-6) for r in T]),'| lacks/buys',q([r['lacks']/max(r['sold'],1e-6) for r in T]),'wished',q([r['wished'] for r in T]))
    print('     ',collections.Counter(r['good'] for r in T).most_common(8),collections.Counter(r['stuff'] for r in T).most_common(4))
