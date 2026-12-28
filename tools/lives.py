"""lives.py PROGRAM YEARS COUNTRY ...: lives countries side by side, one thread each (whole regions eight), and says what they came to by the goals (goals.py). PROGRAM is a file, or the name under
which it was proven. The sheets stay in proofs/NAME/lives, where beside.py and weigh.py find them."""
import sys, time
from iso import COUNTRIES, PROOFS, THREADS, Country, Queue, last_words, name_of, planets, program
from goals import table, years
# What an older program, which writes no counts, can say of the goals all the same.
ALSO = 'field_land wild_land ideas_anywhere power_water power_wind power_steam power_engine power_wire works_count works_hands in_use investment_share all_people hungry deaths price_level'.split()


def live(queue, exe, countries, name=None):
    """Hands every country to the queue. Whoever calls it waits."""
    folder = f'{PROOFS}/{name or name_of(exe)}/lives'
    more = [w for a in ALSO for w in ('--figure', a)] + ['--also', 'births']
    return folder, [queue.live(exe, c, folder, more) for c in countries]


if __name__ == '__main__':
    if len(sys.argv) < 4: sys.exit(__doc__ + '\n' + COUNTRIES)
    exe, countries = program(sys.argv[1]), [Country(c, int(sys.argv[2])) for c in sys.argv[3:]]
    planets(exe, countries); queue, at = Queue(), time.time()
    folder, _ = live(queue, exe, countries); queue.wait()
    lives = [(c.key, None, years(folder, c)) for c in countries]
    table([x for x in lives if x[2]], '', name_of(exe))
    for (n, _, rows), c in zip(lives, countries):
        if len(rows) < c.years: print(f'{n} lived {len(rows)} of {c.years} years: {last_words(folder, c)}')
    print(f'{time.time() - at:.0f} s; the sheets lie in {folder}')
    sys.exit(any(len(x[2]) < c.years for x, c in zip(lives, countries)))
