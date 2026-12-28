"""number_treaties.py [same]: for whoever merges, and nobody else. Raises world::FORM by one (with `same` it stays: for a merge that changes nothing of what is kept), and says
which treaties stand there twice, since git keeps the lines of both sides of a merge. As long as the treaties are one table in TREATIES.md it gives those the next numbers that
have none; where they lie sorted in treaties/ they are called by their names alone."""
import glob, os, re, sys
os.chdir(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
sys.stdout.reconfigure(encoding='utf-8')
def text(p): return open(p, encoding='utf-8', newline='').read()
def write(p, s): open(p, 'w', encoding='utf-8', newline='').write(s)

pages = ['TREATIES.md'] + sorted(glob.glob('treaties/*.md'))
names = [n for p in pages for n in re.findall(r'^\|[ 0-9|]*\*\*([^*]+)\*\*', text(p), flags=re.M)]
twice = sorted({n for n in names if names.count(n) > 1})
if twice: sys.exit('These treaties stand there twice. Settle it first: ' + '; '.join(twice))
if len(pages) == 1:
    s = text('TREATIES.md'); n = max(int(x) for x in re.findall(r'^\| (\d+) \|', s, flags=re.M))
    def number(m):
        global n
        n += 1
        return f'| {n} | **'
    s, k = re.subn(r'^\| *(?:new|–|-|\([^|)]*\))? *\| \*\*', number, s, flags=re.M); write('TREATIES.md', s)
    print(k, 'treaties numbered, up to', n)
p = 'crates/world/src/kept.rs'; t = text(p)
m = re.search(r'pub const FORM: u32 = (\d+);', t); v = int(m.group(1)) + (0 if 'same' in sys.argv else 1)
write(p, t.replace(m.group(0), f'pub const FORM: u32 = {v};')); print(len(names), 'treaties, none twice; FORM', v)
