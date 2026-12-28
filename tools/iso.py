"""What the tools of this folder share: where things lie, what a country is called, and living several side by side.

Every path comes from the next line. ISO_WORK is the folder for copies, builds and scratch files; it is large and not drive C."""
import csv, os, re, subprocess, sys, threading, time
WORK = os.environ.get('ISO_WORK', 'D:/WS/isostate-work')

# A program that is proven has a folder of its own under PROOFS: iso-run.exe, the commit it was built from, what every check printed, and the
# sheets of its lives. Two proofs at once never write over each other, and a folder that nobody needs any more goes as a whole.
PROOFS = f'{WORK}/proofs'
SHELF = f'{PROOFS}/shelf'
MAIN = os.path.abspath(os.path.join(os.path.dirname(__file__), '..')).replace('\\', '/')
# Threads that all lives together may take. Set ISO_THREADS to less while others are at work on the computer.
THREADS = int(os.environ.get('ISO_THREADS', os.cpu_count() or 8))

for out in (sys.stdout, sys.stderr): out.reconfigure(encoding='utf-8', errors='replace', line_buffering=True)

COUNTRIES = """
How a country is called: its planet, and behind that in any order what is not as usual
  7         planet 7, coarse, half settled in 1750, 120 by 160 km of the ground on which it is always tried, luck 1, for as long as the tool lives countries
  5:3       with luck 3                 5s        settled (full land)         7n        new land, with settlers who come by sea
  5@1900    begun in 1900               5/60x80   a smaller region            5:1+12    for twelve years
  c         the cool country with poor soil: planet 5 at 48,-20               1w        the usual region as the planet offers it, and not a coarse planet
  h         the hot lands, whole: planet and region of Stella's long game of December 2026, for whatever only a large country shows (eight threads)
"""
HOT = '''spacing_km=0.6805860839784145 land=0.5969230961799622 plates=12 plate_speed=1.512820515036583 hotspots=1.6556776762008667 islands=1.7912088632583618
stiff_crust=0.8000000074505806 coal=4.615384638309479 ore=4.688644707202911 oil=4.4688645005226135'''.split()
HOT_LANDS = '3.0076641931219275,-31.069624223617055,376.22712,289.83726'


class Country:
    def __init__(self, name, years=5):
        if not re.fullmatch(r'(c|h|\d+)([snw]|/\d+x\d+|@\d{4}|:\d+|\+\d+)*', name): sys.exit(f'no such country: {name}\n{COUNTRIES}')
        one = lambda what: (re.findall(what, name) or [None])[-1]
        planet, self.kind, (wide, tall), year, luck, own = one(r'^(?:c|h|\d+)'), one('[sn]') or '', one(r'/(\d+)x(\d+)') or (None, None), one(r'@(\d+)'), one(r':(\d+)'), one(r'\+(\d+)')
        self.name, self.planet = planet, {'c': 5, 'h': 1}.get(planet) or int(planet)
        self.whole = planet == 'h' or 'w' in name
        self.threads = 8 if self.whole else 1
        self.cut = (int(wide or 120), int(tall or 160))
        self.start, self.luck, self.years = int(year or 1750), int(luck or 1), int(own or years)
        self.key = re.sub(r'[+:]\d+', '', name) + f':{self.luck}'
        self.file = re.sub(r'[^\w]', '-', self.key)

    def ground(self):
        """What has to be on the shelf before several programs ask for it at once."""
        return ['--number', str(self.planet)] + ([w for k in HOT for w in ('--set', k)] if self.name == 'h' else [] if self.whole else ['--quick'])

    def args(self):
        a = self.ground() + ['--before', '0', '--from', str(self.start), '--to', str(self.start + self.years), '--luck', str(self.luck), '--shelf', SHELF]
        if self.name == 'h': a += ['--region', HOT_LANDS]
        elif self.name == 'c': a += ['--region', '48,-20,%d,%d' % self.cut]
        elif not self.whole or '/' in self.key: a += ['--cut', '%d,%d' % self.cut]
        return a + {'': [], 's': ['--start', 'settled'], 'n': ['--start', 'new', '--settlers']}[self.kind]


def name_of(exe):
    """What a program is called: the name it was proven under, or that of its file."""
    file = os.path.splitext(os.path.basename(exe))[0]
    return os.path.basename(os.path.dirname(exe)) if file == 'iso-run' else file


def program(which):
    """A program by its file, or by the name under which it was proven."""
    for p in (which, which + '.exe', f'{PROOFS}/{which}/iso-run.exe', f'{PROOFS}/{which}/iso-run'):
        if os.path.isfile(p): return os.path.abspath(p).replace('\\', '/')
    sys.exit(f'there is no program {which}: give its file, or the name of one that lies in {PROOFS}')


def planets(exe, countries):
    """Makes the planets that are not on the shelf, one after another: two programs that make the same one at once take it from under one another."""
    for g in dict.fromkeys(tuple(c.ground()) for c in countries):
        subprocess.run([exe, 'look', *g, '--shelf', SHELF], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)


class Queue:
    """So many threads for all that is begun. Whoever comes first is served first."""
    def __init__(self, threads=THREADS): self.free, self.all, self.turn, self.jobs = threads, threads, threading.Condition(), []

    def run(self, args, printed, threads=1, each=None):
        """Begins a program as soon as so many threads are free. What it prints goes into a file. `each` is for one that calls several copies of itself: the threads of one copy."""
        want = min(threads, self.all)
        job = {'code': None, 'seconds': 0.0}
        def work():
            with self.turn:
                self.turn.wait_for(lambda: self.free >= want); self.free -= want
            begun = time.time()
            try:
                os.makedirs(os.path.dirname(printed), exist_ok=True)
                with open(printed, 'wb') as out: job['code'] = subprocess.run(args, stdout=out, stderr=subprocess.STDOUT, env={**os.environ, 'RAYON_NUM_THREADS': str(each or want), 'ISO_THREADS': str(want)}).returncode
            except OSError as why: job['code'] = str(why)
            job['seconds'] = time.time() - begun
            with self.turn: self.free += want; self.turn.notify_all()
        t = threading.Thread(target=work, daemon=True); t.start(); self.jobs.append(t)
        return job

    def live(self, exe, country, folder, more=()):
        """Lives a country. Its sheet is FOLDER/COUNTRY.csv, beside it what it printed (.txt), its counts (.vitals.csv) and with --marks what was told (.told)."""
        base = f'{folder}/{country.file}'
        for old in ('.csv', '.txt', '.told', '.vitals.csv'):
            if os.path.exists(base + old): os.remove(base + old)
        return self.run([exe, 'run', *country.args(), '--out', base + '.csv', *more], base + '.txt', country.threads)

    def wait(self):
        for t in self.jobs: t.join()
        self.jobs = []


def sheet(folder, country, kind='.csv'):
    """The rows of a sheet, or none."""
    try:
        with open(f'{folder}/{country.file}{kind}', encoding='utf-8') as f: return list(csv.DictReader(f))
    except OSError: return []


def last_words(folder, country, lines=3):
    try:
        with open(f'{folder}/{country.file}.txt', encoding='utf-8', errors='replace') as f: return ' / '.join(l.strip() for l in f.read().strip().splitlines()[-lines:])
    except OSError: return 'it printed nothing'
