"""night.py HOURS COUNTRY ...: the work behind night.sh, which says what it is for."""
import datetime, glob, math, os, re, shutil, subprocess, sys
from iso import MAIN, PROOFS, Country, Queue, last_words, name_of, planets, program
from goals import FIGURES, figure, written, years
COUNTRIES = ['5:1+100', '7:1+100', '5s:1+100', 'c:1+100', '7n:1+100', '5@1850:1+50', 'h:1+100']
# Of these it is asked what they never had: one with coal and one without.
NEVER = ['5:1', '7:1']
# What stands on the page. The decades have the rest.
PAGE = ['hectares under the plough', 'share of the land that is wild', 'ideas that somebody works by', 'share of that work done by them', 'hands at water and wind', 'hands at steam, engine and wire',
        'works at work', 'done of what they could do', 'invested, of all that is made', 'people who live off the land', 'each of them feeds', 'people in towns',
        'people', 'hungry, mean of the years', 'price level', 'dearest good, times its cost', 'coin that lies still', 'thread seconds a day', 'purses that stand', 'promises that stand']
# A red line that is known carries the name of the piece that is to mend it. A page that is red every morning is not read.
KNOWN = {'purses_gone': 'what-is-over', 'purses_gone_empty': 'what-is-over', 'stores_gone': 'what-is-over', 'stores_gone_empty': 'what-is-over', 'promises_gone': 'what-is-over', 'price_level': 'new-ground'}
NIGHTS = f'{PROOFS}/night'

hours, countries = float(sys.argv[1]), [Country(c, 100) for c in sys.argv[2:] or COUNTRIES]
today = datetime.datetime.now().strftime('%Y-%m-%d')
folder = f'{NIGHTS}/{today}'
for n in range(2, 99):
    if not os.path.exists(folder): break
    folder = f'{NIGHTS}/{today}-{n}'
before = max((os.path.dirname(p) for p in glob.glob(f'{NIGHTS}/*/night.md')), key=os.path.getmtime, default=None)
os.makedirs(f'{folder}/lives')

# ---------------------------------------------------------------- the night
if os.environ.get('ISO_PROGRAM'): built = program(os.environ['ISO_PROGRAM'])
else:
    if subprocess.run(['cargo', 'build', '--release', '-p', 'app', '--bin', 'iso-run'], cwd=MAIN).returncode: sys.exit('it does not build')
    built = f'{MAIN}/target/release/iso-run' + ('.exe' if os.name == 'nt' else '')
exe = f'{folder}/{os.path.basename(built) if "iso-run" in built else "iso-run.exe"}'; shutil.copy2(built, exe)
commit = f'the program {name_of(built)}' if os.environ.get('ISO_PROGRAM') else subprocess.run(['git', 'log', '-1', '--format=%h %s'], cwd=MAIN, capture_output=True, text=True, encoding='utf-8').stdout.strip()
planets(exe, countries); queue = Queue()
for c in sorted(countries, key=lambda c: -c.threads): queue.live(exe, c, f'{folder}/lives', ['--hours', str(hours), '--keep-at', '1775,1800,1825'])
queue.wait()
away = {c.key: w[-1] for c in countries if c.key in NEVER and (w := sorted(glob.glob(f'{folder}/lives/{c.file}-*.world')))}
for c in countries:
    # As it stood when it was put away last: with --to it would go on living.
    if c.key in away: a = c.args(); i = a.index('--to'); queue.run([exe, 'never', *a[:i], *a[i + 2:], '--take-up', away[c.key], '--out', f'{folder}/never-{c.file}.csv'], f'{folder}/never-{c.file}.txt', 4)
queue.wait()

# ---------------------------------------------------------------- the page
lived = {c.key: years(f'{folder}/lives', c) for c in countries}
was = {c.key: years(f'{before}/lives', c) for c in countries} if before else {}
rows = [(what, read, fold, form) for _, figures in FIGURES for what, read, fold, form, _ in figures]
page, red = [], []
for c in countries:
    text = open(f'{folder}/lives/{c.file}.txt', encoding='utf-8', errors='replace').read()
    stopped = re.search(r'^It stopped on .*(?:\n .*)?', text, flags=re.M)
    if stopped or not lived[c.key]: red.append(f'{c.key} STOPPED: {(stopped[0] if stopped else last_words(folder + "/lives", c)).strip()}')
    # The program itself marks what grew by more than half for each head within ten years (game::vitals).
    grew = re.findall(r'^  ! (\w+)\s+(\S+) times, .*?(\d{4}) to (\d{4})$', text, flags=re.M)
    if grew: red.append(f'{c.key}: ' + ', '.join(f'{k} {t} times {a} to {b}' + (f' ({KNOWN[k]})' if k in KNOWN else '') for k, t, a, b in grew))


def gates(c, most=5):
    """What a country could have had for twenty years and never had, by the gates on which most of it hangs."""
    text = open(f'{folder}/never-{c.file}.txt', encoding='utf-8', errors='replace').read().partition('\nThe gates')[2]
    return '; '.join(f'{n} {gate}' for n, gate in re.findall(r'^ +(\d+)  (.+?)(?:  +|$)', text, flags=re.M)[:most]) or f'it came to nothing: {folder}/never-{c.file}.txt'


def moved():
    """The figures that lie furthest from where they lay the night before in the same year of the same country."""
    out = []
    for key, now in lived.items():
        then = was.get(key) or []; n = min(len(now), len(then))
        for what, read, fold, form in rows if n else []:
            a, b = figure(then[:n], read, fold), figure(now[:n], read, fold)
            if a and b and a > 0 and b > 0: out.append((abs(math.log(b / a)), f'{what} in {key}, {now[n - 1]["year"]}: {written(form, a)} the night before, {written(form, b)} now'))
    return [t for d, t in sorted(out, reverse=True)[:3] if d > 0]


page += [f'# The night to {today}: {commit}', '', 'What grew by more than half for each head within ten years, by country (in brackets the piece that is to mend it):', '']
page += [f'- {r}' for r in red] or ['- nothing']
page += ['', f'What moved most since {os.path.basename(before)}:' if before else 'There is no night before to hold it against.', ''] + [f'- {m}' for m in (moved() if before else [])]
if away: page += ['', 'What could have been for twenty years and never was, by what stands in its way (never-*.txt beside this page has the list):', ''] + [f'- {c.key} in {away[c.key][-10:-6]}: {gates(c)}' for c in countries if c.key in away]
# The first year, and the last or the mean of the last ten.
ends = lambda rows, read, fold, form: f'{written(form, figure(rows[:1], read, fold))} > {written(form, figure(rows[-10:], read, fold))}' if rows else '-'
wide = {k: max([len(k), 11] + [len(ends(r, *f[1:])) for f in rows if f[0] in PAGE]) for k, r in lived.items()}
page += ['', '```', f'{"the first year > the last":<34}' + ''.join(f'{k:>{wide[k] + 2}}' for k in lived)]
page += [f'{"":<34}' + ''.join(f'{(r[0]["year"] + " > " + r[-1]["year"] if r else "-"):>{wide[k] + 2}}' for k, r in lived.items())]
page += [f'{f[0]:<34}' + ''.join(f'{ends(r, *f[1:]):>{wide[k] + 2}}' for k, r in lived.items()) for f in rows if f[0] in PAGE] + ['```']
open(f'{folder}/night.md', 'w', encoding='utf-8', newline='\n').write('\n'.join(page) + '\n')

# ---------------------------------------------------------------- the decades, for whoever wants more
more = [f'# The decades of {today}', '']
for key, all in lived.items():
    at = [r for i, r in enumerate(all) if int(r['year']) % 10 == 9 or i in (0, len(all) - 1)]
    more += [f'## {key}', '', '```', f'{"":<34}' + ''.join(f'{r["year"]:>10}' for r in at)]
    more += [f'{what:<34}' + ''.join(f'{written(form, read(r)):>10}' for r in at) for what, read, _, form in rows] + ['```', '']
open(f'{folder}/decades.md', 'w', encoding='utf-8', newline='\n').write('\n'.join(more))

# Countries that were put away are large: those of the last two nights are enough.
for old in sorted(glob.glob(f'{NIGHTS}/*/'), key=os.path.getmtime)[:-2]:
    for w in glob.glob(f'{old}/lives/*.world*') + glob.glob(f'{old}/lives/*.record'): os.remove(w)
print('\n'.join(page)); print(f'\n{folder}/night.md, and decades.md beside it')
