"""What jumps or flickers in a film of the game, and where.

A film is what the script step `roll NAME` of `iso-run view` keeps: thirty pictures a second, just as the window
would show them, and NAME.txt with the eye of each. Every picture is laid over the one before it, once moved as the
ground moved under the eye and once as it was (pages and names stand still while the land goes by). A dot that neither
explains has JUMPED. If the picture after it is again as the picture before it, it FLICKERED: there and gone, or gone
and back. No eye is needed for that, but one is needed to say whether it is a fault: a page that opens jumps too.

    python tools/jumps.py FOLDER/NAME [FOLDER/NAME ...] [--worst 6] [--workers 6]

prints a line for each film and its worst places, and writes beside each film
    NAME.jumps.csv         picture, share of dots that jumped, share that flickered, and where most of it was
    NAME.worst-K.png       five pictures in a row round one place, two before and two after, side by side

The worst places are from different moments (a third of a second apart at least), flicker first.
"""
import argparse
import os
from concurrent.futures import ProcessPoolExecutor

import numpy as np
from PIL import Image, ImageDraw

BOX = 2            # dots looked at together, after the picture was halved
LIMIT = 14 / 255   # so much another colour is another colour
TILE = 20          # boxes on a side of the squares in which jumps are counted: 80 dots of the picture
SHIFTS = (-1.5, -.5, 0, .5, 1.5)


def views(path):
    out = {}
    for line in open(path + '.txt', encoding='utf8'):
        n, stands, level, m, _ = line.rstrip('\n').split('|')
        out[int(n)] = (np.array([float(v) for v in stands.split(' ')]), float(level),
                       np.array([float(v) for v in m.split(' ')]).reshape(4, 4).T)
    return out


def name_of(path, n): return f'{path}-{n:04}.png'


def load(path, n):
    a = np.asarray(Image.open(name_of(path, n)).convert('RGB'), dtype=np.float32) / 255
    h, w = a.shape[0] // 2 * 2, a.shape[1] // 2 * 2
    return a[:h, :w].reshape(h // 2, 2, w // 2, 2, 3).mean((1, 3))


def ground(view, w, h):
    """East and south of the ground under each dot, and whether there is any."""
    s, level, m = view
    k = np.linalg.inv(np.stack([m[0, :3], m[1, :3], m[3, :3]]))
    x, y = np.meshgrid((np.arange(w) + .5) / w * 2 - 1, 1 - (np.arange(h) + .5) / h * 2)
    d = np.stack([x, y, np.ones_like(x)], -1) @ k.T
    t = np.where(d[..., 1] < -1e-6, (level - s[1]) / np.minimum(d[..., 1], -1e-6), 1e9)
    ok = t < 1e8
    t = np.minimum(t, 1e7)
    return s[0] + d[..., 0] * t, s[2] + d[..., 2] * t, ok


def moved(a, va, vb):
    """Picture `a`, seen with the eye of picture b."""
    h, w, _ = a.shape
    east, south, ok = ground(vb, w, h)
    s, level, m = va
    c = np.stack([east - s[0], np.full_like(east, level - s[1]), south - s[2], np.ones_like(east)], -1) @ m.T
    deep = np.maximum(c[..., 3], 1e-3)
    u = (c[..., 0] / deep + 1) / 2 * w - .5
    v = (1 - c[..., 1] / deep) / 2 * h - .5
    seen = (u > -1) & (u < w) & (v > -1) & (v < h) & ok & (c[..., 3] > 0)
    u, v = np.clip(u, 0, w - 1.001), np.clip(v, 0, h - 1.001)
    i, j = u.astype(int), v.astype(int)
    p, q = (u - i)[..., None].astype(np.float32), (v - j)[..., None].astype(np.float32)
    return (a[j, i] * (1 - p) + a[j, i + 1] * p) * (1 - q) + (a[j + 1, i] * (1 - p) + a[j + 1, i + 1] * p) * q, seen


def box(a):
    h, w = a.shape[0] // BOX * BOX, a.shape[1] // BOX * BOX
    return a[:h, :w].reshape(h // BOX, BOX, w // BOX, BOX, -1).mean((1, 3))


def slid(a, dy, dx):
    for d, axis in ((dy, 0), (dx, 1)):
        low = int(np.floor(d))
        part = d - low
        b = np.roll(a, low, axis) if low else a
        a = b if part == 0 else b * (1 - part) + np.roll(a, low + 1, axis) * part
    return a


def differ(a, b, va, vb):
    """How far each box of b is from anything that a has there, moved with the ground or not."""
    there = box(b)
    still = np.abs(box(a) - there).max(-1)
    # Nothing moved and nothing changed: most of a film of the pages.
    if np.array_equal(va[0], vb[0]) and np.array_equal(va[2], vb[2]):
        if still.max() <= LIMIT: return still
        warped, seen = a, np.ones(a.shape[:2], bool)
    else:
        warped, seen = moved(a, va, vb)
    least = np.full(still.shape, np.inf, np.float32)
    for dy in SHIFTS:
        for dx in SHIFTS:
            least = np.minimum(least, np.abs(box(slid(warped, dy, dx)) - there).max(-1))
    # What came in at the edge has nothing to be held against.
    least = np.where(box(seen[..., None].astype(np.float32))[..., 0] > .99, least, 0)
    return np.minimum(still, least)


def tiles(mask):
    h, w = mask.shape
    high, wide = -(-h // TILE), -(-w // TILE)
    full = np.zeros((high * TILE, wide * TILE), bool)
    full[:h, :w] = mask
    return full.reshape(high, TILE, wide, TILE).mean((1, 3))


def one(job):
    path, n, va, vb, vc = job
    a, b = load(path, n - 1), load(path, n)
    if a.shape != b.shape: return n, 0., 0., 0, 0, 0.
    jumped = differ(a, b, va, vb) > LIMIT
    flickered = np.zeros_like(jumped)
    if vc is not None and jumped.any():
        c = load(path, n + 1)
        if c.shape == b.shape: flickered = jumped & (differ(b, c, vb, vc) > LIMIT) & (differ(a, c, va, vc) <= LIMIT)
    # Flicker counts ten times when the place is chosen: a page that opens is large and mostly meant.
    weight = tiles(jumped) + 10 * tiles(flickered)
    y, x = np.unravel_index(weight.argmax(), weight.shape)
    side = TILE * BOX * 2
    return n, jumped.mean(), flickered.mean(), int((x + .5) * side), int((y + .5) * side), float(weight.max())


def strip(path, n, x, y, out, wide=360, high=300):
    """Two pictures before, the picture, and two after, cut out round one place."""
    first = Image.open(name_of(path, n))
    left = min(max(x - wide // 2, 0), max(first.width - wide, 0))
    top = min(max(y - high // 2, 0), max(first.height - high, 0))
    sheet = Image.new('RGB', (5 * (wide + 6), high + 16), 'white')
    pen = ImageDraw.Draw(sheet)
    for k in range(-2, 3):
        at = (k + 2) * (wide + 6)
        pen.text((at + 4, 2), f'{n + k}' + ('  <- here' if k == 0 else ''), fill='black')
        if os.path.exists(name_of(path, n + k)):
            sheet.paste(Image.open(name_of(path, n + k)).convert('RGB').crop((left, top, left + wide, top + high)), (at, 16))
    sheet.save(out)


def look(path, workers, worst):
    seen = views(path)
    there = [n for n in sorted(seen) if n - 1 in seen and os.path.exists(name_of(path, n)) and os.path.exists(name_of(path, n - 1))]
    jobs = [(path, n, seen[n - 1], seen[n], seen.get(n + 1) if os.path.exists(name_of(path, n + 1)) else None) for n in there]
    with ProcessPoolExecutor(workers) as pool: rows = list(pool.map(one, jobs, chunksize=4))
    if not rows:
        print(f'{path}: no two pictures in a row')
        return
    with open(path + '.jumps.csv', 'w', encoding='utf8') as out:
        out.write('picture,jumped,flickered,x,y,weight\n')
        for r in rows: out.write('{},{:.5f},{:.5f},{},{},{:.3f}\n'.format(*r))
    jumped, flickered = np.array([r[1] for r in rows]) * 100, np.array([r[2] for r in rows]) * 100
    print(f'{os.path.basename(path)}: {len(rows)} pictures; dots that jump: mean {jumped.mean():.3f}%, worst {jumped.max():.2f}% (picture {rows[jumped.argmax()][0]}), '
          f'over 2% in {(jumped > 2).sum()}; dots that flicker: mean {flickered.mean():.3f}%, worst {flickered.max():.2f}% (picture {rows[flickered.argmax()][0]})')
    chosen = []
    for r in sorted(rows, key=lambda r: -r[5]):
        if len(chosen) == worst or r[5] <= 0: break
        if all(abs(r[0] - c[0]) > 10 for c in chosen): chosen.append(r)
    for k, (n, j, f, x, y, _) in enumerate(chosen, 1):
        out = f'{path}.worst-{k}.png'
        strip(path, n, x, y, out)
        print(f'   {k}. picture {n} at {x},{y}: {j * 100:.2f}% jumped, {f * 100:.2f}% flickered: {out}')


if __name__ == '__main__':
    ask = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ask.add_argument('films', nargs='+')
    ask.add_argument('--worst', type=int, default=6)
    ask.add_argument('--workers', type=int, default=6)
    said = ask.parse_args()
    for film in said.films: look(film, said.workers, said.worst)
