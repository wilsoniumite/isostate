"""python tools/whose.py FOLDER/state-YEAR ...: whose the coin of a country is, from the tables of `iso-run coin --state-at` or `iso-run opened --state`.
What lies in purses and what lies at banks, by kind of owner; who has most at the banks; and what each council has, wishes for, lays by and lays out."""
import collections, json, sys

ONE = 1e6
kind = lambda o: o if isinstance(o, str) else list(o)[0]


def go(d):
    purses = json.load(open(d + '/books/purses.json'))['rows']
    deals = json.load(open(d + '/books/deals.json'))['rows']
    purse, bank, most, lent = (collections.Counter() for _ in range(4))
    for r in purses:
        if not r['closed']: purse[kind(r['owner'])] += (r['coin'] + sum(x[1] for x in r['paper'])) / ONE
    for x in deals:
        if x['ended'] is not None: continue
        t = kind(x['terms'])
        if t == 'Savings':
            bank[kind(x['to'])] += x['terms'][t]['owed'] / ONE
            most[str(x['to'])] += x['terms'][t]['owed'] / ONE
        if t == 'Loan': lent[kind(x['from'])] += x['terms'][t]['owed'] / ONE
    say = lambda c: ', '.join(f'{k} {v:.0f}' for k, v in c.most_common())
    print(f'{d}\n  in purses: {say(purse)}\n  at banks:  {say(bank)}\n  owed on loans by: {say(lent)}\n  most at banks: ' + ', '.join(f'{k} {v:.0f}' for k, v in most.most_common(8)))
    for n, r in enumerate(json.load(open(d + '/state/councils.json'))['rows']):
        h = r['hall']
        if not r['stands']: continue
        took = sum(x[1] for x in h['took'] if x[0] == 'Tax')
        w = h['wish']
        wish = f"wishes for {json.dumps(w['what'])} at {w['cost']:.0f} pounds" if w else 'wishes for nothing'
        dear = sorted(((c['cost'], json.dumps(c['what'])) for c in h['chores']), reverse=True)[:3]
        print(f"  council of town {n}: rate {r['rate']:.3f}, took {took:.0f} in rates in a year, lays out {h['need']:.0f} (" + ', '.join(f'{b} {a:.0f}' for a, b in dear) + f"), has laid by {h['laid_by']:.0f}, {wish}")


for d in sys.argv[1:]: go(d)
