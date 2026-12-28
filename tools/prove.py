"""prove.py NAME BEFORE [...]: the work behind prove.sh, which says what it is for. Run it in the copy that is to be proven: it builds the one it lies in."""
import os, re, shutil, subprocess, sys, time
from iso import MAIN, PROOFS, THREADS, Country, Queue, name_of, planets, program
from beside import pairs
from goals import table, weigh, years
from lives import live
from weigh import lived
# Coal and iron on free land; half sea without coal; full land; poor soil; new land with settlers; a later century.
SIX = ['5:1', '7:1', '5s:1', 'c:1', '7n:1', '3@1900:1+1']
LATER = ['7@1800+1', '5@1960+1', '7@1960+1', '5@1990+1', '2@1990+1', '7@1990+1', '1@1900+1']
NEW = ['5n:1+3', '5n:2+3', '7n:5+3', '7n:12+3', '21wn:1+3']
# A whole region is another thing than a small one: her long game's, for its first year. Eight threads.
WHOLE = ['h:1+1']
LUCKS = range(1, 7)

flags, words = [a for a in sys.argv[1:] if a.startswith('--')], [a for a in sys.argv[1:] if not a.startswith('--')]
if len(words) < 2 or set(flags) - {'--alike', '--weigh', '--version'}: sys.exit(__doc__ + '\n' + ''.join(open(os.path.join(os.path.dirname(__file__), 'prove.sh'), encoding='utf-8').readlines()[1:9]))
old, begun, faults = program(words[1]), time.time(), []
name, before = words[0], name_of(old)
if words[2:]: SIX = words[2:]
if name == before: sys.exit('it cannot be held against itself')
folder = f'{PROOFS}/{name}'; os.makedirs(folder, exist_ok=True)


def git(*a): return subprocess.run(['git', *a], cwd=MAIN, capture_output=True, text=True, encoding='utf-8').stdout.strip()
def say(what): print(f'{time.time() - begun:5.0f} s  {what}')


# ---------------------------------------------------------------- what is built
if git('diff', '--name-only', '--diff-filter=U') or git('grep', '-lE', '^(<<<<<<<|>>>>>>>) '): sys.exit('clashes of a merge are left: ' + git('grep', '-lE', '^(<<<<<<<|>>>>>>>) '))
with open(f'{folder}/build.txt', 'wb') as out: code = subprocess.run(['cargo', 'build', '--release', '-p', 'app'], cwd=MAIN, stdout=out, stderr=subprocess.STDOUT).returncode
if code:
    text = open(f'{folder}/build.txt', encoding='utf-8', errors='replace').read()
    sys.exit('it does not build\n' + '\n'.join(re.findall(r'^error.*(?:\n.+)*', text, flags=re.M)[:6]))
exe = f'{folder}/iso-run' + ('.exe' if os.name == 'nt' else '')
shutil.copy2(f'{MAIN}/target/release/{os.path.basename(exe)}', exe)
changed = git('status', '--short', '--untracked-files=no')
open(f'{folder}/commit.txt', 'w', encoding='utf-8').write(git('log', '-1', '--format=%H %cd %s') + ('\nand not committed:\n' + changed if changed else '') + f'\nheld against {before}\n')
say(f'built {git("log", "-1", "--format=%h %s")}' + (', with changes that are not committed' if changed else ''))

# ---------------------------------------------------------------- what is run, all side by side
six = [Country(c) for c in ([] if '--alike' in flags else SIX) + (LATER + NEW + WHOLE if '--version' in flags else [])]
lucks = {p: [Country(f'{p}:{l}+5') for l in LUCKS] for p in (['c', '3'] if '--weigh' in flags else [])}
every = {c.key: c for c in six + [c for l in lucks.values() for c in l]}
planets(exe, every.values()); queue = Queue()
# Which of them take long, the last program knows; whoever has the times of the last run waits for none at the end.
for t in (f'{os.path.dirname(old)}/smoke-times.txt', f'{MAIN}/target/release/smoke-times.txt'):
    if os.path.exists(t): shutil.copy2(t, f'{folder}/smoke-times.txt'); break
smoke = queue.run([exe, 'check', '--all'], f'{folder}/check.txt', min(8, THREADS), 2)
if '--alike' in flags: alike = queue.run([sys.executable, f'{MAIN}/tools/alike.py', old, exe], f'{folder}/alike.txt', max(1, THREADS - 8))
live(queue, exe, sorted(every.values(), key=lambda c: -c.threads), name)
lived(queue, old, list(every.values()))
queue.wait()

# ---------------------------------------------------------------- what came of it
check = open(f'{folder}/check.txt', encoding='utf-8', errors='replace').read().splitlines()
say('smoke tests: ' + (check[-1] if check else 'they said nothing'))
if smoke['code'] != 0:
    faults.append('smoke tests')
    for i, l in enumerate(check):
        if l.startswith('FAILED'): print('\n'.join(check[i:i + 4]))
if '--alike' in flags:
    print(open(f'{folder}/alike.txt', encoding='utf-8', errors='replace').read())
    if alike['code'] != 0: faults.append('not the same history')
for c in every.values():
    n = len(years(f'{folder}/lives', c))
    if n < c.years: faults.append(f'{c.key} lived {n} of {c.years} years')
if six: table(pairs(name, before, [c.key for c in six]), before, name)
for p, l in lucks.items(): weigh([(years(f'{PROOFS}/{before}/lives', c), years(f'{folder}/lives', c)) for c in l], f'{p}, six kinds of luck: {before} before, {name} now')
print(); say(f'NOT FIT: {"; ".join(faults)}' if faults else 'nothing failed; what it did to the country the table says')
print(f'everything lies in {folder}')
sys.exit(bool(faults))
