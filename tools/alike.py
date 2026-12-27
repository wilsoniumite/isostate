"""alike.py OLD NEW COUNTRY ...: the work behind alike.sh, which says what it is for."""
import csv, os, sys
from iso import PROOFS, Country, Queue, last_words, planets, program, sheet
old, new = program(sys.argv[1]), program(sys.argv[2])
countries = [Country(c) for c in sys.argv[3:]]
name = lambda exe: os.path.basename(os.path.dirname(exe)) if os.path.basename(exe).startswith('iso-run') else os.path.splitext(os.path.basename(exe))[0]
FOLDER = f'{PROOFS}/alike/{name(old)}-{name(new)}-{os.getpid()}'
queue = Queue(); planets(new, countries)
for c in sorted(countries, key=lambda c: -c.years):
    for who, exe in (('old', old), ('new', new)): queue.live(exe, c, f'{FOLDER}/{who}', ['--marks'])
queue.wait()
MONTHS = 'January February March April May June July August September October November December'.split()


def told(who, c):
    """By month and figure what was said: (of all places, of towns). None from a program that cannot tell."""
    try:
        with open(f'{FOLDER}/{who}/{c.file}.told', encoding='utf-8') as f: return {(r['month'], r['figure']): (r['all'], r['of_towns']) for r in csv.DictReader(f)}
    except OSError: return None


def parts(a, b, which):
    """The first month in which two do not say the same, and the figures in which they do not."""
    both = [k for k in a if k in b]
    apart = [k for k in both if a[k][which] != b[k][which]]
    if not apart: return None
    first = min(k[0] for k in apart)
    return first, [k[1] for k in apart if k[0] == first], sorted({k[1] for k in apart}), len({k[1] for k in both})


def few(list, most=8): return ', '.join(list[:most]) + (f' and {len(list) - most} more' if len(list) > most else '')
def month(m): return f'{MONTHS[int(m[5:]) - 1]} {m[:4]}'


def verdict(c):
    a, b = sheet(f'{FOLDER}/old', c), sheet(f'{FOLDER}/new', c)
    if not a or not b: return 'NOTHING TO COMPARE', f"the {'new' if a else 'old'} program came to nothing: {last_words(FOLDER + ('/new' if a else '/old'), c)}"
    ta, tb = told('old', c), told('new', c)
    same = next((i for i, (x, y) in enumerate(zip(a, b)) if x['fingerprint'] != y['fingerprint']), min(len(a), len(b)))
    if len(a) != len(b) and same == min(len(a), len(b)): return 'ANOTHER HISTORY', f'the same to the bit for {same} years, and then one of them stopped: old {last_words(FOLDER + "/old", c)}; new {last_words(FOLDER + "/new", c)}'
    apart = parts(ta, tb, 0) if ta is not None and tb is not None else None
    if same == len(a):
        return 'THE SAME TO THE BIT', f'{same} years, {a[-1]["fingerprint"]}' + (f'; but the record tells otherwise of it, from {month(apart[0])} on: {few(apart[2])}' if apart else '')
    if ta is None or tb is None: return 'NOT THE SAME BYTES', f'from {a[same]["year"]} on. An older program has no second mark, so nobody can say whether it is only kept otherwise'
    only = {k[1] for k in ta} ^ {k[1] for k in tb}
    besides = f'. Figures that one of them does not have: {few(sorted(only))}' if only else ''
    if not apart: return 'THE SAME AS FAR AS ANYTHING IS TOLD, KEPT OTHERWISE', f'{len(a)} years, {len(ta)} figures and months{besides}'
    coarse = parts(ta, tb, 1)
    if not coarse: return 'THE SAME AS FAR AS ANYTHING IS TOLD, KEPT OTHERWISE', f'{len(a)} years; and numbered otherwise: every town and the region say the same, and single families, works, fields or ways do not, from {month(apart[0])} on: {few(apart[1])}{besides}'
    # A figure that is measured in another way differs from the first month to the last while all others agree.
    return 'ANOTHER HISTORY', f'from {month(coarse[0])} on, first in {len(coarse[1])} of {coarse[3]} figures: {few(coarse[1])}{besides}' + (f'. In all the time in no others than these: were they only measured otherwise?' if len(coarse[2]) < 12 else '')


worst = 0
for c in countries:
    what, more = verdict(c)
    print(f'{what:<20} {c.key:<11} {more}')
    worst = max(worst, 0 if what.startswith('THE SAME') else 1)
print('Not one history has changed.' if not worst else 'They are not the same, or it cannot be told.')
print(f'All sheets lie in {FOLDER}')
sys.exit(worst)
