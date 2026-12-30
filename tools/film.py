"""film.py FILM.csv [FROM TO] [MS]: one day of the program as a picture, out of `iso-run run --stopwatch --film N`.

A row for each thread, a column for each so many thousandths of a second (MS, 1 without it). The letter is the innermost step that the thread is in; a dot is a thread that rests. In capitals:
steps that only wait for their parts or work alone. FROM and TO are thousandths of a second of that day. Under it: how many threads were at work on the mean in each phase, and which steps the
day would be shorter without, because hardly anybody else was at work meanwhile."""
import csv, sys, string
from collections import defaultdict

PHASES = ('morning', 'act', 'carrying out', 'markets', 'hear', 'night')


def read(file):
    rows = [(int(r['thread']), float(r['from_us']) / 1000, float(r['to_us']) / 1000, r['step']) for r in csv.DictReader(open(file, encoding='utf-8'))]
    first = min(r[1] for r in rows)
    return [(t, a - first, b - first, s) for t, a, b, s in rows]


def innermost(rows, step):
    """For every thread the innermost step at the middle of every column."""
    end = max(r[2] for r in rows); n = int(end / step) + 1
    seen = defaultdict(lambda: [None] * n)
    # The longest first, so what is inside is written over what it is in.
    for t, a, b, s in sorted(rows, key=lambda r: r[1] - r[2]):
        for i in range(int(a / step + 0.5), min(n, int(b / step + 0.5))): seen[t][i] = s
    return seen, n


if __name__ == '__main__':
    if len(sys.argv) < 2: sys.exit(__doc__)
    rows = read(sys.argv[1]); args = [float(x) for x in sys.argv[2:]]
    step = args.pop() if len(args) in (1, 3) else 1.0
    seen, n = innermost(rows, step)
    parents = {s.rsplit('/', 1)[0] for _, _, _, s in rows}
    lo, hi = (int(args[0] / step), int(args[1] / step)) if len(args) == 2 else (0, n)
    much = defaultdict(int)
    for t in seen: 
        for s in seen[t][lo:hi]: much[s] += s is not None
    letters = {}
    small, large = iter(string.ascii_lowercase + string.digits + '+*=#@%&$!?~^<>'), iter(string.ascii_uppercase + '[]{}()|/;:')
    for s in sorted((s for s in much if s), key=lambda s: -much[s]): letters[s] = next(large, '_') if s in parents else next(small, '_')
    for t in sorted(seen): print(f'{t:3} ' + ''.join('.' if s is None else letters[s] for s in seen[t][lo:hi]))
    print()
    for s in sorted(letters, key=lambda s: -much[s])[:44]: print(f'  {letters[s]} {s}  {much[s] * step:.1f} ms')
    print()
    for p in PHASES:
        for a, b in [(r[1], r[2]) for r in rows if r[3] == p]:
            i, j = int(a / step), int(b / step) + 1
            work = sum(1 for t in seen for s in seen[t][i:j] if s and s not in parents)
            print(f'  {p:14} {a:7.1f} to {b:7.1f}: {b - a:6.1f} ms, {work / max(1, j - i):.1f} threads at work on the mean')
    alone = defaultdict(float)
    for i in range(lo, hi):
        busy = [seen[t][i] for t in seen if seen[t][i] and seen[t][i] not in parents]
        for s in busy: alone[s] += step / len(busy) if len(busy) <= 3 else 0
    print('\n  while no more than three were at work:')
    for s, ms in sorted(alone.items(), key=lambda x: -x[1])[:24]: print(f'  {ms:6.1f} ms  {s}')
