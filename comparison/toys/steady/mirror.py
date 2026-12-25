"""Seven causes weighed at once: which rule set right moves what, and by how much more than luck does.

One cause against nothing needs two lives for each kind of luck, and two histories part by some 5 in 100 after a few years
whatever is changed. So all are tried together: each life has some of the rules set right and some not, in an order in
which every cause is on in half of the lives and off in the other half, whatever else is on (L8 of Plackett and Burman).
Planet 5 lives the mirror image of planet 7: what two causes do only together, which one planet by itself would put down
to a third, then falls out of the sum. Sixteen lives say as much of each of seven causes as sixteen would of one.

  python mirror.py lives A B C D E F G                 the lives to live: planet, luck, name, which causes are set right
  python mirror.py tells OUT BASE7.tsv BASE5.tsv 1756-1758 A B C D E F G
                                                       with / without for each, +- one standard error, from OUT/NAME.tsv
                                                       (`iso-run worth ... --every 1 --sheet OUT/NAME.tsv`); lives that
                                                       are named all-pP-lL and none-pP-lL count as well

Put what hardly matters third: there stands what the first two do only together, on one planet by itself.
"""
import sys, os, math, glob, re, itertools
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

LUCK = [2, 5, 6, 1, 2, 5, 6, 1]

def lives():
    for planet, sign in ((7, 1), (5, -1)):
        for n, (a, b, c) in enumerate(itertools.product((-1, 1), repeat=3)):
            on = [x * sign for x in (a, b, a * b, c, a * c, b * c, a * b * c)]
            yield planet, LUCK[n], on, ''.join('1' if x > 0 else '0' for x in on) + f'-p{planet}-l{LUCK[n]}'

def tells(out, base, years, causes):
    import numpy as np
    from fix import weights, measure, load
    w, (a, b) = {p: weights(f) for p, f in base.items()}, map(int, years.split('-'))
    had = [(p, on, name) for p, l, on, name in lives()]
    for f in glob.glob(os.path.join(out, '*.tsv')):
        m = re.fullmatch(r'(all|none)-p(\d)-l\d+', os.path.basename(f)[:-4])
        if m: had.append((int(m[2]), [1 if m[1] == 'all' else -1] * 7, m[0]))
    rows = []
    for p, on, name in had:
        f = os.path.join(out, name + '.tsv')
        if os.path.exists(f) and max(load(f)) >= b: rows.append((p, on, measure(f, range(a, b + 1), w[p])))
    x = np.array([[float(r[0] == 7), float(r[0] == 5)] + [o / 2 for o in r[1]] for r in rows])
    if np.linalg.matrix_rank(x) < 9: sys.exit(f'{len(rows)} lives are not enough')
    c = np.linalg.inv(x.T @ x)
    print(f'{len(rows)} lives, {years}\n{"":<11}' + ''.join(f'{k[:14]:>16}' for k in causes) + f'{"all of them":>14}')
    for k in rows[0][2]:
        y = np.array([math.log(max(r[2][k], 1e-9)) for r in rows]); by = c @ x.T @ y; e = y - x @ by
        se = np.sqrt(e @ e / max(len(rows) - 9, 1) * np.diag(c))
        print(f'{k:<11}' + ''.join(f'{math.exp(m):>9.3f}+-{s:.3f}' for m, s in zip(by[2:], se[2:])) + f'{math.exp(sum(by[2:])):>14.3f}')

if __name__ == '__main__':
    if len(sys.argv) == 9 and sys.argv[1] == 'lives':
        for planet, luck, on, name in lives(): print(f'planet {planet} luck {luck}  {name}  ' + (', '.join(k for k, o in zip(sys.argv[2:], on) if o > 0) or 'nothing'))
    elif len(sys.argv) == 13 and sys.argv[1] == 'tells': tells(sys.argv[2], {7: sys.argv[3], 5: sys.argv[4]}, sys.argv[5], sys.argv[6:])
    else: print(__doc__)
