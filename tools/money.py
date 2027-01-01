"""money.py FOLDER ... [--years 1757,1763,1775] [--beside FOLDER ...]: the account of a country's money, out of what `iso-run coin --out FOLDER` wrote (years, goods, paid, vitals).

For each FOLDER (a life; several of one country with other luck are taken together, and the figures are their means):
  who holds the coin, in thousand pounds, and for how many weeks of what they pay out each kind of owner has some
  money + turns = prices + goods sold, in 100 a year between the years asked for
  how often a pound goes round, and how often one that does not lie in the government's chest (on new land that has two fifths to four fifths of all coin after 1840)
  whether the price level tells the fall truly: the record's beside a chain over all years and beside the two ends held against each other straight, by
  what homes use and by all that is sold. A chain drifts down where people buy most of what happens to be cheap in a year
  what a head uses at home, by the prices of the first year, by those of the last, and by the middle of both: a country looks three times as rich by the
  first when sugar was dear then
With --beside the same lives with something changed (as many, in the same order): hands, works' output at one year's prices and the prices, as many times."""
import csv, math, os, statistics as st, sys
from collections import defaultdict

for out in (sys.stdout, sys.stderr): out.reconfigure(encoding='utf-8', errors='replace')
METAL = ('silver', 'gold')
PAID = {'goods', 'wages', 'rent', 'ontrust', 'room', 'tax', 'share', 'freight', 'interest', 'relief', 'ground', 'pension', 'publicpay', 'toll', 'ownshop'}
HOLDS = [('families, in purses', ['coin of farmhands and farmers', 'coin of crafts and offices', 'coin of business', 'coin of property', 'coin of savings']), ('  at banks', ['at a bank: families']),
         ('great farms, in chests', ['coin of farm chests']), ('  at banks', ['at a bank: farms']), ('works and firms', ['coin of works and firms']), ('  at banks', ['at a bank: works']),
         ('merchants', ['coin of merchants']), ('the government, chest and bank', ['chest of the state']), ('banks, in the till', ['coin of banks']), ('all purses', ['coin and notes']), ('  of it notes', ['notes out']), ('owed to savers', ["savers' coin in banks"]),
         ('goods had on trust', ['owed for goods on trust']), ('loans', ['owed on loans'])]
OWNERS = [('great farms, people of the land', ['coin of farm chests', 'coin of farmhands and farmers', 'at a bank: farms'], ['people land']), ('crafts and offices', ['coin of crafts and offices'], ['people shopwork', 'people office']),
          ('business and property', ['coin of business', 'coin of property'], ['people business', 'people property']), ('works and firms', ['coin of works and firms', 'at a bank: works'], ['works']), ('merchants', ['coin of merchants', 'at a bank: merchants'], ['merchants']),
          ('what is being built', ['coin of what is being built', 'at a bank: building'], ['projects']), ('the government', ['chest of the state'], ['state'])]


def rows(folder, name):
    try:
        with open(os.path.join(folder, name + '.csv'), encoding='utf-8') as f: return list(csv.DictReader(f))
    except OSError: return []


class Life:
    def __init__(self, folder):
        self.year = {int(r['year']): {k: float(v) for k, v in r.items() if v not in ('', None)} for r in rows(folder, 'years')}
        self.told = {int(r['year']): r for r in rows(folder, 'vitals')}
        if not self.year: sys.exit(f'{folder} has no years.csv: write it with iso-run coin --out')
        self.price, self.sold, self.home, self.paid, self.made = (defaultdict(dict) for _ in range(5))
        for r in rows(folder, 'goods'):
            y, good, sold, pounds = int(r['year']), r['good'], float(r['sold']), float(r['pounds'])
            if good in METAL: continue
            if sold > 0 and pounds > 0: self.price[y][good], self.sold[y][good] = pounds / sold, sold
            self.home[y][good] = max(float(r['at_home']), 0.0)
        for r in rows(folder, 'paid'):
            if r['why'] in PAID: self.paid[int(r['year'])][r['from']] = self.paid[int(r['year'])].get(r['from'], 0.0) + float(r['pounds'])
        for r in rows(folder, 'ways'):
            if r['who'] in ('works', 'firms') and r['why'] == 'made' and float(r['many']) > 0: self.made[int(r['year'])][r['good']] = self.made[int(r['year'])].get(r['good'], 0.0) + float(r['many'])

    def between(self, a, b, lists):
        """Prices of b beside those of a: by the list of a, by the list of b, by the middle."""
        both = [g for g in self.price[a] if g in self.price[b]]
        one = [sum(lists[y].get(g, 0) * self.price[b][g] for g in both) / sum(lists[y].get(g, 0) * self.price[a][g] for g in both) for y in (a, b)]
        return one + [math.sqrt(one[0] * one[1])]

    def chain(self, a, b, lists): return math.prod(self.between(y, y + 1, lists)[2] for y in range(a, b))
    def sales(self, y): return sum(self.price[y][g] * n for g, n in self.sold[y].items())
    def uses(self, y, at): return sum(self.price[at].get(g, 0) * n for g, n in self.home[y].items()) / self.year[y]['people']


def line(name, values, form='9.1f'): print(f'  {name:42}' + ''.join(format(v, form) for v in values))


def account(lives, years):
    mean = lambda of: [st.mean(of(l, y) for l in lives) for y in years]
    print('\n  ' + 'Thousand pounds'.ljust(42) + ''.join(f'{y:9}' for y in years))
    for name, keys in HOLDS: line(name, mean(lambda l, y: sum(l.year[y][k] for k in keys) / 1000))
    line('paid out for goods, work and rent', mean(lambda l, y: l.year[y]['paid in the year for goods; work; rent'] / 1000))
    line('  so often each pound', mean(lambda l, y: l.year[y]['  times all coin']), '9.2f')
    line('  so often each that is not the government\'s', mean(lambda l, y: l.year[y]['paid in the year for goods; work; rent'] / max(l.year[y]['coin and notes'] - l.year[y]['chest of the state'], 1)), '9.2f')
    if all(l.paid for l in lives):
        print('  Weeks of what they pay out, in the purse and at the bank')
        for name, has, who in OWNERS: line(name, mean(lambda l, y: 52 * sum(l.year[y][k] for k in has) / max(sum(l.paid[y].get(w, 0) for w in who), 1)))
    a_year = lambda l, a, b, x: 100 * math.log(x) / (b - a)
    print('\n  In 100 a year' + ' ' * 9 + 'money    turns   prices    goods   people |  prices, of what homes use: record  chain  straight |  of all sold: chain  straight')
    for a, b in zip(years, years[1:]):
        g = lambda of: st.mean(a_year(l, a, b, of(l)) for l in lives)
        m, v, p, n = (g(lambda l: l.year[b][k] / l.year[a][k]) for k in ('coin and notes', '  times all coin', 'coin and notes', 'people'))
        v, p = g(lambda l: l.sales(b) / l.year[b]['coin and notes'] / (l.sales(a) / l.year[a]['coin and notes'])), g(lambda l: l.chain(a, b, l.sold))
        told = [l for l in lives if a in l.told and b in l.told]
        record = st.mean(a_year(l, a, b, float(l.told[b]['price_level']) / float(l.told[a]['price_level'])) for l in told) if told else float('nan')
        print(f'  {a} to {b}{m:12.1f}{v:9.1f}{p:9.1f}{m + v - p:9.1f}{n:9.1f} |{record:34.1f}{g(lambda l: l.chain(a, b, l.home)):7.1f}{g(lambda l: l.between(a, b, l.home)[2]):10.1f} |{g(lambda l: l.chain(a, b, l.sold)):19.1f}{g(lambda l: l.between(a, b, l.sold)[2]):10.1f}')
    first, last = years[0], years[-1]
    print(f'\n  What a head uses at home, {first} being 1')
    by = {at: mean(lambda l, y: l.uses(y, at) / l.uses(first, at)) for at in (first, last)}
    line(f'at the prices of {first}', by[first], '9.2f'); line(f'at the prices of {last}', by[last], '9.2f')
    line('the middle', [math.sqrt(x * y) for x, y in zip(by[first], by[last])], '9.2f')


def beside(lives, others, years):
    at = years[0]
    print(f'\n  Times as much as without it (works\' output at the prices of {at})'.ljust(46) + ''.join(f'{y:>17}' for y in years))
    def hands(l, y, _): return float(l.told[y]['works_hands'])
    def works(l, y, own): return sum(n * own.price[at].get(g, 0) for g, n in l.made[y].items())
    def list_(l, y, own):
        both = [g for g in own.price[at] if g in l.price[y]]
        return sum(own.sold[at][g] * l.price[y][g] for g in both) / sum(own.sold[at][g] * own.price[at][g] for g in both)
    for name, of in (('hands in works', hands), ('works make', works), ('one list of goods', list_), ('coin and notes', lambda l, y, _: l.year[y]['coin and notes'])):
        cells = [' '.join(f'{of(o, y, l) / of(l, y, l):.2f}' if y in o.year and of(l, y, l) else '   ·' for l, o in zip(lives, others)) for y in years]
        print(f'  {name:42}' + ''.join(f'{c:>17}' for c in cells))


if __name__ == '__main__':
    args, years, also = sys.argv[1:], None, []
    if '--beside' in args: n = args.index('--beside'); args, also = args[:n], args[n + 1:]
    if '--years' in args: n = args.index('--years'); years = [int(y) for y in args[n + 1].split(',')]; del args[n:n + 2]
    if not args: sys.exit(__doc__)
    lives = [Life(f) for f in args]
    there = sorted(set.intersection(*(set(l.year) for l in lives)))
    years = [y for y in years or dict.fromkeys(there[:: max(1, (len(there) - 1) // 6)] + there[-1:]) if y in there]
    print(', '.join(args)); account(lives, years)
    if also: beside(lives, [Life(f) for f in also], years)
