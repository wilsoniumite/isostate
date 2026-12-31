"""weigh.py COUNTRY LUCKS BEFORE NAME [NAME ...]: programs held together over several kinds of luck, by the goals (goals.py), and whether a difference is more than luck. LUCKS as
1,2,3,4,5,6: six are enough to see what is plain, and one run is no proof. A program that was chosen because it did best under some kinds of luck is held against the next one under others, or its luck is counted as its merit. Lives that are missing are lived first. Hold a change against the program it goes into."""
import sys
from iso import PROOFS, Country, Queue, last_words, name_of, planets, program
from goals import weigh, years
from lives import live


def lived(queue, name, countries):
    """The years of each country under a program, living those that it has not lived yet."""
    exe = program(name); folder = f'{PROOFS}/{name_of(exe)}/lives'
    missing = [c for c in countries if len(years(folder, c)) < c.years]
    if missing: live(queue, exe, missing)
    def rows():
        all = [years(folder, c) for c in countries]
        for c, r in zip(countries, all):
            if len(r) < c.years: print(f'{c.key} lived {len(r)} of {c.years} years under {name_of(exe)}: {last_words(folder, c)}')
        return all
    return rows


if __name__ == '__main__':
    if len(sys.argv) < 5: sys.exit(__doc__)
    place, lucks, before, *rest = sys.argv[1:]
    countries = [Country(f'{place}:{l}') for l in lucks.split(',')]
    for n in (before, *rest): planets(program(n), countries)  # each for itself: a newer program may not read the planets of an older one
    queue = Queue()
    was, now = lived(queue, before, countries), [lived(queue, n, countries) for n in rest]; queue.wait()
    for n, rows in zip(rest, now): weigh(list(zip(was(), rows())), f'{place}: {before} before, {n} now, lucks {lucks}, {countries[0].years} years')
