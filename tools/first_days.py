"""first_days.py PROGRAM [YEARS [LUCKS]]: makes the first day of many small countries on planets 5 and 7 that begin in several years, and says where a price of that day is many times what
it is in most of those of the same year, or where the purses hold more coin than people could have earned. One country in some seventy had a tonne of beets at 2.7 million pounds, and died of it
(1840, planet 5, 60 by 80 km, luck 3, in 0.18.38). YEARS as 1800,1840 (those below without it), LUCKS as 1,2,3,4. Two minutes for 72."""
import collections, csv, os, re, statistics, sys
from iso import PROOFS, SHELF, Queue, last_words, name_of, program

if __name__ == '__main__':
    if len(sys.argv) < 2: sys.exit(__doc__)
    exe = program(sys.argv[1]); out = f'{PROOFS}/{name_of(exe)}/first-days'; os.makedirs(out, exist_ok=True)
    years = (sys.argv[2] if len(sys.argv) > 2 else '1800,1820,1840,1860,1880,1900,1930,1960,1990').split(',')
    lucks = (sys.argv[3] if len(sys.argv) > 3 else '1,2,3,4').split(',')
    queue, all = Queue(), [(y, p, l) for y in years for p in '57' for l in lucks]
    for y, p, l in all:
        f = f'{out}/{y}-{p}-{l}'
        queue.run([exe, 'run', '--number', p, '--quick', '--cut', '60,80', '--from', y, '--days', '1', '--before', '0', '--luck', l, '--shelf', SHELF, '--lines', f + '.csv', '--books'], f + '.txt', 2)
    queue.wait()
    prices, coin = collections.defaultdict(dict), {}
    for y, p, l in all:
        f, key = f'{out}/{y}-{p}-{l}', f'{y} planet {p} luck {l}'
        text = open(f + '.txt', encoding='utf8', errors='replace').read()
        people, purses = re.search(r'towns, (\d+) people', text), re.search(r'Coin in all purses ([\d.]+)', text)
        if not people or not purses: print(f'{key} did not get to its first day: {f}.txt'); continue
        coin[key] = float(purses[1]) / int(people[1])
        for r in csv.DictReader(open(f + '.csv', encoding='utf8')):
            if r['long']: prices[r['name']][key] = max(prices[r['name']].get(key, 0.0), float(r['long']))
    print(f'{len(coin)} first days; coin a head {min(coin.values()):.1f} to {max(coin.values()):.1f} pounds, most in {max(coin, key=coin.get)}')
    far = []
    for g, by in prices.items():
        for y in years:
            of = {k: p for k, p in by.items() if k.startswith(y)}
            m = statistics.median(of.values()) if of else 0.0
            if m > 0: far += [(p / m, g, k, p, m) for k, p in of.items() if p > 20 * m]
    for times, g, k, p, m in sorted(far, reverse=True)[:40]: print(f'{times:10.0f} times  {g:20} {k:24} {p:.3g} pounds, mostly {m:.3g}')
