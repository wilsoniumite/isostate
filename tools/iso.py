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
How a country is called:  PLANET[KIND][/WIDExTALL][@YEAR][:LUCK][+YEARS]
  7         planet 7, half settled in 1750, the region that the planet offers cut to 120 by 160 km, luck 1, for as long as the tool lives countries
  5:3       with luck 3                 5s        settled (full land)         7n        new land, with settlers who come by sea
  5@1900    begun in 1900               5/60x80   a smaller region            5:1+12    for twelve years
  c         the cool country with poor soil: planet 5 at 48,-20 (cs, c:2 and so on)
  21        Averil, whole and at full size, like every planet from 20 on
"""


class Country:
    def __init__(self, name, years=5):
        m = re.fullmatch(r'(c|\d+)([sn]?)(?:/(\d+)x(\d+))?(?:@(\d{4}))?(?::(\d+))?(?:\+(\d+))?', name)
        if not m: sys.exit(f'no such country: {name}\n{COUNTRIES}')
        planet, self.kind, wide, tall, year, luck, self_years = m.groups()
        self.cool, self.planet = planet == 'c', 5 if planet == 'c' else int(planet)
        self.whole = self.planet >= 20 and not wide
        self.cut = (int(wide or 120), int(tall or 160))
        self.start, self.luck, self.years = int(year or 1750), int(luck or 1), int(self_years or years)
        self.key = re.sub(r'\+\d+$', '', name)
        if not luck: self.key += ':1'
        self.file = re.sub(r'[^\w]', '-', self.key)

    def ground(self):
        """What has to be on the shelf before several programs ask for it at once."""
        return ['--number', str(self.planet)] + ([] if self.planet >= 20 else ['--quick'])

    def args(self):
        a = self.ground() + ['--before', '0', '--from', str(self.start), '--to', str(self.start + self.years), '--luck', str(self.luck), '--shelf', SHELF]
        if self.cool: a += ['--region', '48,-20,%d,%d' % self.cut]
        elif not self.whole: a += ['--cut', '%d,%d' % self.cut]
        return a + {'': [], 's': ['--start', 'settled'], 'n': ['--start', 'new', '--settlers']}[self.kind]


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

    def run(self, args, printed, threads=1, then=None):
        """Begins a program as soon as so many threads are free. What it prints goes into a file."""
        want = min(threads, self.all)
        job = {'code': None, 'seconds': 0.0}
        def work():
            with self.turn:
                self.turn.wait_for(lambda: self.free >= want); self.free -= want
            begun = time.time()
            try:
                os.makedirs(os.path.dirname(printed), exist_ok=True)
                with open(printed, 'wb') as out: job['code'] = subprocess.run(args, stdout=out, stderr=subprocess.STDOUT, env={**os.environ, 'RAYON_NUM_THREADS': str(want)}).returncode
            except OSError as why: job['code'] = str(why)
            job['seconds'] = time.time() - begun
            with self.turn: self.free += want; self.turn.notify_all()
            if then: then(job)
        t = threading.Thread(target=work, daemon=True); t.start(); self.jobs.append(t)
        return job

    def live(self, exe, country, folder, more=(), threads=1):
        """Lives a country. Its sheet is FOLDER/COUNTRY.csv, beside it what it printed (.txt), its counts (.vitals.csv) and with --marks what was told (.told)."""
        base = f'{folder}/{country.file}'
        for old in ('.csv', '.txt', '.told', '.vitals.csv'):
            if os.path.exists(base + old): os.remove(base + old)
        return self.run([exe, 'run', *country.args(), '--out', base + '.csv', *more], base + '.txt', threads)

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
