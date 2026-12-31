"""dozen.py PROGRAM LUCK HOURS [WORLD ...]: twelve worlds unlike each other live from 1750 to 2050, side by side, or as far as they come in so many hours.

What it is for: to see what a long life comes to and where it breaks, and how far apart honest games lie, so that a refactor can be held against them. It is an alarm and no aim: nobody makes a
figure better by it. PROGRAM is a file, or the name under which it was proven. It works at a low priority and leaves threads free, so that the computer can be used beside it.
Everything lies in proofs/dozen/DATE-luckN: the sheet, the counts and the words of each world, and the world itself as it stood in 1800, 1850, 1900, 1950 and 2000 (--take-up)."""
import ctypes, datetime, os, shutil, subprocess, sys
from iso import MAIN, PROOFS, SHELF, Country, Queue, last_words, program

LAWS = f'{MAIN}/tools/dozen'
ground = lambda name: Country(name, 300).args()
world = lambda name: ['--world', name, '--before', '0', '--shelf', SHELF]
# What each is for stands in ROADMAP.md, "The worlds we try things on".
WORLDS = {
    'ordinary': (3, ground('5')),
    'hard': (3, ground('7')),
    'poor_soil': (3, ground('c')),
    'warm': (3, ground('11')),
    'full': (3, ground('5s')),
    'owners': (3, ground('5') + ['--edits', f'{LAWS}/owners.toml']),
    'carers': (3, ground('5') + ['--edits', f'{LAWS}/carers.toml']),
    'player': (6, ground('1w')),
    'new_land': (3, world('new_land')),
    'two_shores': (3, world('two_shores')),
    'old_land': (3, world('old_land')),
    'old_land_no_coal': (3, world('old_land_no_coal')),
}
FREE = 8  # threads that are left to whoever sits at the computer


class Life:
    def __init__(self, name): self.file = name


def without(args, *names):
    """The words of a run without these and what stands behind each of them."""
    args = list(args)
    for n in names:
        if n in args: i = args.index(n); del args[i:i + 2]
    return args


if __name__ == '__main__':
    if len(sys.argv) < 4: sys.exit(__doc__ + '\n' + ' '.join(WORLDS))
    built, luck, hours, names = program(sys.argv[1]), sys.argv[2], sys.argv[3], sys.argv[4:] or list(WORLDS)
    folder = f'{PROOFS}/dozen/{datetime.date.today()}-luck{luck}'
    if any(os.path.exists(f'{folder}/{n}.txt') for n in names): sys.exit(f'some of these have been lived already in {folder}')
    os.makedirs(folder, exist_ok=True)
    exe = f'{folder}/iso-run.exe'
    if not os.path.exists(exe): shutil.copy2(built, exe)
    if os.name == 'nt':  # what it begins has the same low priority
        k = ctypes.windll.kernel32; k.GetCurrentProcess.restype = ctypes.c_void_p; k.SetPriorityClass.argtypes = [ctypes.c_void_p, ctypes.c_uint32]
        if not k.SetPriorityClass(k.GetCurrentProcess(), 0x4000): sys.exit('the priority could not be lowered')
    # Two programs that make the same planet at once take it from under one another.
    for n in names:
        words = without(WORLDS[n][1], '--from', '--to', '--luck', '--before', '--edits', '--start')
        words = [w for w in words if w != '--settlers']
        subprocess.run([exe, 'look', *words], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    queue, jobs = Queue(max(8, (os.cpu_count() or 16) - FREE)), {}
    for n in sorted(names, key=lambda n: -WORLDS[n][0]):
        threads, words = WORLDS[n]
        args = [exe, 'run', *without(words, '--to', '--luck'), '--to', '2051', '--luck', luck, '--hours', hours, '--keep-at', '1800,1850,1900,1950,2000', '--also', 'price_level', '--out', f'{folder}/{n}.csv']
        jobs[n] = queue.run(args, f'{folder}/{n}.txt', threads)
    print(f'begun, in {folder}'); queue.wait()
    for n, job in jobs.items(): print(f'{n}: ended with {job["code"]} after {job["seconds"] / 3600:.1f} h: {last_words(folder, Life(n), 2)[:300]}')
