"""beside.py NAME BEFORE [COUNTRY ...]: the lives of one proven program beside those of another, one table by the goals (goals.py): all countries that both have lived."""
import os, sys
from iso import PROOFS, Country
from goals import table, years


def pairs(name, before, wanted=()):
    """Every country that both have lived: (its name, the years before, the years now)."""
    has = lambda n: {f[:-4] for f in os.listdir(f'{PROOFS}/{n}/lives') if f.endswith('.csv') and not f.endswith('.vitals.csv')} if os.path.isdir(f'{PROOFS}/{n}/lives') else set()
    keys = [Country(w) for w in wanted] or [Named(f) for f in sorted(has(name) & has(before))]
    out = [(c.key, years(f'{PROOFS}/{before}/lives', c), years(f'{PROOFS}/{name}/lives', c)) for c in keys]
    return [p for p in out if p[1] and p[2]]


class Named:
    """A country by the name of its files."""
    def __init__(self, file): self.file = self.key = file


if __name__ == '__main__':
    if len(sys.argv) < 3: sys.exit(__doc__)
    both = pairs(sys.argv[1], sys.argv[2], sys.argv[3:])
    if not both: sys.exit(f'{sys.argv[1]} and {sys.argv[2]} have lived no country both; lives.sh does it')
    table(both, sys.argv[2], sys.argv[1])
