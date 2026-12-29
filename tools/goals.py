"""By what a change is judged, for every tool that holds two programs together: Stella's goals for the first century of a game, then guards, then whether the program stays well.

The goals are directions and no targets: nothing is tuned until a figure here comes out. Hunger and deaths are two guards among others."""
import math
from iso import Country, sheet

ENDS, MEAN, SUM = (lambda v: v[-1]), (lambda v: sum(v) / len(v)), sum
of = lambda r, c: float(r[c]) if r.get(c) not in (None, '') else None
def total(*keys):
    def read(r):
        v = [of(r, k) for k in keys]
        return None if any(x is None for x in v) else sum(v)
    return read
def per(what, by):
    def read(r): a, b = of(r, what), of(r, by); return None if a is None or not b else a / b
    return read
key = lambda c: lambda r: of(r, c)

# What it is called, how it is read from a year, how the years become one figure, how it is written, and which way is good (0: neither).
FIGURES = [
    ('LAND TAKEN IN', [
        ('hectares under the plough', key('field_land'), ENDS, '{:,.0f}', 1),
        ('share of the land that is wild', key('wild_land'), ENDS, '{:.1%}', -1),
    ]),
    ('NEW WAYS IN USE', [
        ('ideas that some town knows', key('ideas_anywhere'), ENDS, '{:.0f}', 1),
        ('ideas that somebody works by', key('ideas_used'), ENDS, '{:.0f}', 1),
        ('share of that work done by them', key('ideas_do'), ENDS, '{:.1%}', 1),
        ('hands at water and wind', total('power_water', 'power_wind'), ENDS, '{:,.0f}', 1),
        ('hands at steam, engine and wire', total('power_steam', 'power_engine', 'power_wire'), ENDS, '{:,.0f}', 1),
    ]),
    ('WORKS', [
        ('works at work', key('works_run'), ENDS, '{:,.0f}', 1),
        ('works that stand', key('works_count'), ENDS, '{:,.0f}', 0),
        ('hands in works', key('works_hands'), ENDS, '{:,.0f}', 1),
        ('done of what they could do', key('in_use'), MEAN, '{:.1%}', 1),
        ('invested, of all that is made', key('investment_share'), MEAN, '{:.1%}', 1),
    ]),
    ('OUT OF THE FIELDS', [
        ('people who live off the land', key('off_the_land'), ENDS, '{:.1%}', -1),
        ('work on the land, of all hours', key('land_hours_share'), ENDS, '{:.1%}', -1),
        # Programs from before 28 December 2026 counted heads here, so theirs is not told beside it.
        ('each at work there feeds', lambda r: None if of(r, 'land_hours_share') is None else of(r, 'each_feeds'), ENDS, '{:.2f}', 1),
        ('people in towns', key('in_towns'), ENDS, '{:.1%}', 1),
        ('1000 hours of work make, pounds', lambda r: (lambda v: None if v is None else 1000 * v)(of(r, 'output_hour')), ENDS, '{:.2f}', 1),
        ('have their work in a town', key('work_in_towns'), ENDS, '{:.1%}', 1),
        ('sleep there and work there', key('live_by_work'), ENDS, '{:.1%}', 1),
        ('sleep there and plough', key('town_ploughs'), ENDS, '{:.1%}', -1),
        ('people in the largest town', key('largest_town'), ENDS, '{:,.0f}', 1),
        ('rooms there in masons\' houses', key('rooms_of_masons'), ENDS, '{:,.0f}', 1),
    ]),
    ('GUARDS', [
        ('people', key('all_people'), ENDS, '{:,.0f}', 0),
        ('homes use a head, pounds', key('homes_use'), ENDS, '{:.2f}', 1),
        ('hungry, mean of the years', key('hungry'), MEAN, '{:,.0f}', -1),
        ('deaths in all', key('deaths'), SUM, '{:,.0f}', -1),
        ('price level', key('price_level'), ENDS, '{:.0f}', 0),
        ('a room in the streets, pounds', key('rent_in_streets'), ENDS, '{:.2f}', 0),
        ('a room in the lanes, pounds', key('rent_in_lanes'), ENDS, '{:.2f}', 0),
        ('a new room has to bring', key('rent_to_build'), ENDS, '{:.2f}', 0),
        ('rooms in the streets', key('rooms_in_streets'), ENDS, '{:,.0f}', 0),
        ('rooms in the lanes', key('rooms_in_lanes'), ENDS, '{:,.0f}', 0),
        ('rooms finished in the streets', key('built_in_streets'), ENDS, '{:,.0f}', 0),
        ('rooms finished in the lanes', key('built_in_lanes'), ENDS, '{:,.0f}', 0),
        ('rooms given up in the streets', key('left_in_streets'), ENDS, '{:,.0f}', 0),
        ('rooms given up in the lanes', key('left_in_lanes'), ENDS, '{:,.0f}', 0),
        ('deaths a thousand, in the streets', key('dead_in_streets'), MEAN, '{:.1f}', -1),
        ('deaths a thousand, on the land', key('dead_on_land'), MEAN, '{:.1f}', -1),
        ('dearest good, times its cost', key('dearest'), ENDS, '{:.0f}', -1),
        ('coin that lies still', key('coin_lies'), ENDS, '{:.1%}', -1),
    ]),
    ('HEALTH OF THE PROGRAM', [
        ('thread seconds a day', key('thread_seconds'), ENDS, '{:.4f}', -1),
        ('kept year, MB', key('year_mb'), ENDS, '{:.1f}', -1),
        ('purses, rows for each living', per('purse_rows', 'living'), ENDS, '{:.2f}', -1),
        ('purses that stand', per('purses', 'living'), ENDS, '{:.2f}', -1),
        ('purses of the dead', per('purses_gone', 'living'), ENDS, '{:.2f}', -1),
        ('stores that stand', per('stores', 'living'), ENDS, '{:.2f}', -1),
        ('stores of the dead', per('stores_gone', 'living'), ENDS, '{:.2f}', -1),
        ('promises, rows', per('promise_rows', 'living'), ENDS, '{:.2f}', -1),
        ('promises that stand', per('promises', 'living'), ENDS, '{:.2f}', -1),
        ('promises of the dead', per('promises_gone', 'living'), ENDS, '{:.2f}', -1),
    ]),
]
# So much more is a mark. Not for seconds: also those of the threads alone are twice as many while others are at work on the computer, and two programs are seldom lived at one time.
WORSE = 1.1


def years(folder, country):
    """A life, year by year: its counts, and its sheet for what they do not have. A program older than the counts has only the sheet, and shows a gap where it cannot tell."""
    counts = {r['year']: r for r in sheet(folder, country, '.vitals.csv')}
    return [{**r, **counts.get(r['year'], {}), 'sheet': r, 'counted': r['year'] in counts} for r in sheet(folder, country)]


def told_alike(a, b):
    """Two lives by the same measure. The counts are of a whole year, and a sheet has December where a figure is a mean over the months: so both by their counts, or both by their sheets."""
    if all(r['counted'] for r in a + b): return a, b
    return [{**r, **r['sheet']} for r in a], [{**r, **r['sheet']} for r in b]


def figure(rows, read, fold):
    v = [x for x in map(read, rows) if x is not None]
    return fold(v) if v else None


def written(form, v): return '?' if v is None else form.format(v)


def table(lives, before='before', after='now'):
    """One table: a row for each figure, a column for each country, each as it was and as it is. `lives` is a list of (name, rows before or None, rows now)."""
    cells = {}
    lives = [(name, *told_alike(a, b)) if a else (name, a, b) for name, a, b in lives]
    for name, a, b in lives:
        n = min(len(a), len(b)) if a else len(b)
        for group, figures in FIGURES:
            for what, read, fold, form, good in figures:
                y = figure(b[:n], read, fold); x = figure(a[:n], read, fold) if a else None
                worse = group.startswith('HEALTH') and 'seconds' not in what and x and y and y > WORSE * x
                cells[what, name] = (f'{written(form, x)} > ' if a is not None else '') + written(form, y) + (' !' if worse else '')
    wide = {name: max(len(name), *(len(cells[w, name]) for _, f in FIGURES for w, *_ in f)) for name, *_ in lives}
    print(f'\n{f"{before} > {after}":<34}' + ''.join(f'{name:>{wide[name] + 3}}' for name, *_ in lives))
    print(f'{"years held together":<34}' + ''.join(f'{(min(len(a), len(b)) if a else len(b)):>{wide[name] + 3}}' for name, a, b in lives))
    for group, figures in FIGURES:
        print(group)
        for what, *_ in figures: print(f'  {what:<32}' + ''.join(f'{cells[what, name]:>{wide[name] + 3}}' for name, *_ in lives))
    sick = [f'{what} in {name}' for (what, name), c in cells.items() if c.endswith('!')]
    if sick: print(f'! by more than a tenth worse than before: {", ".join(sick)}')
    return sick


def weigh(pairs, title):
    """Many kinds of luck of one country, each before and now: the mean of both, and whether the difference is more than luck."""
    pairs = [told_alike(*p) for p in pairs if p[0] and p[1]]
    print(f'\n{title}\n  {"":<34}{"before":>12}{"now":>12}{"difference":>12}{"t":>7}   each luck')
    enough = {2: 12.7, 3: 4.3, 4: 3.2, 5: 2.8, 6: 2.6, 7: 2.4, 8: 2.4}.get(len(pairs), 2.3)
    for group, figures in FIGURES:
        print(group)
        for what, read, fold, form, good in figures:
            both = [(figure(a[:min(len(a), len(b))], read, fold), figure(b[:min(len(a), len(b))], read, fold)) for a, b in pairs]
            both = [p for p in both if None not in p]
            if not both: print(f'  {what:<34}{"?":>12}'); continue
            d = [b - a for a, b in both]; m = MEAN(d); s = math.sqrt(sum((x - m) ** 2 for x in d) / max(1, len(d) - 1))
            t = m / (s / math.sqrt(len(d))) if s else 0.0
            sign = lambda x: ('+' if x > 0 else '') + form.format(x)
            says = '' if abs(t) < enough or len(d) < 2 else ('  more than luck' + ('' if not good else ', better' if m * good > 0 else ', WORSE'))
            print(f'  {what:<34}{form.format(MEAN([a for a, _ in both])):>12}{form.format(MEAN([b for _, b in both])):>12}{sign(m):>12}{t:>+7.1f}   {" ".join(sign(x) for x in d)}{says}')
