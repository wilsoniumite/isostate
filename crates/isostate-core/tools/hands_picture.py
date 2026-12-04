"""Land hands on every square, from the record's layer of land hands (`hands` in run.bin), as a picture.

    python crates/isostate-core/tools/hands_picture.py YEAR OUT.svg LABEL=DIR/run.bin [LABEL=DIR/run.bin ...]

One map a record, side by side, of the hands at work on each square's land as the year ends: sea in
blue, land with no hands (under a 1,024th of a hand) pale, and the hands on a log scale from a tenth of
a hand to a hundred, town ground grey. Under each map, the land hands and the share of them on squares
more than 20 path units from their market (the record's `dist` layer is the path to the market, times
four). With two records, a third map: the second's hands over the first's on each square, on a log
scale from a half (red) to twice (blue). The
SVG carries each map as an embedded PNG made here with the standard library, so it needs nothing
installed; open it in a browser, or render it to a PNG with a headless one.
"""
import base64
import json
import math
import struct
import sys
import zlib

USE_URBAN = 10


def load(path):
    blob = open(path, "rb").read()
    (hlen,) = struct.unpack_from("<I", blob, 0)
    head = json.loads(blob[4:4 + hlen])
    base = 4 + hlen
    table = {a["name"]: a for a in head["arrays"]}

    def array(name):
        a = table[name]
        raw = blob[base + a["offset"]: base + a["offset"] + a["nbytes"]]
        if a["dtype"] == "uint8":
            return raw
        code = {"int32": "i", "float32": "f", "uint16": "H", "int16": "h"}[a["dtype"]]
        return struct.unpack(f"<{len(raw) // struct.calcsize(code)}{code}", raw)

    return head, array


def hands_of(b, meta):
    """The hands a `hands` byte stands for (record::hands_of_byte)."""
    if b == 0:
        return 0.0
    return 2 ** ((b - 1) / meta["steps"]) / meta["floor_inverse"]


def colour(h):
    """Pale for none; then from straw to deep green on a log scale, a tenth of a hand to a hundred."""
    if h <= 0:
        return (236, 231, 214)
    x = min(max((math.log10(h) + 1) / 3, 0.0), 1.0)
    lo, mid, hi = (226, 214, 150), (120, 168, 74), (22, 74, 38)
    a, b, t = (lo, mid, x * 2) if x < 0.5 else (mid, hi, x * 2 - 1)
    return tuple(round(a[k] + (b[k] - a[k]) * t) for k in range(3))


def png(rows, scale):
    """A PNG of an RGB image given as rows of (r, g, b), each pixel `scale` times over."""
    raw = bytearray()
    for row in rows:
        line = bytearray([0])
        for px in row:
            line += bytes(px) * scale
        for _ in range(scale):
            raw += line
    h, w = len(rows) * scale, len(rows[0]) * scale

    def chunk(kind, data):
        c = struct.pack(">I", len(data)) + kind + data
        return c + struct.pack(">I", zlib.crc32(kind + data) & 0xFFFFFFFF)

    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 2, 0, 0, 0)) + chunk(b"IDAT", zlib.compress(bytes(raw), 9)) + chunk(b"IEND", b"")


def main():
    year, out = int(sys.argv[1]), sys.argv[2]
    panels = []
    for arg in sys.argv[3:]:
        label, path = arg.split("=", 1)
        head, array = load(path)
        meta = head["meta"]
        W, H, y0 = meta["W"], meta["H"], meta["start_year"]
        k = year - y0
        N = W * H
        hb = array("hands")[k * N:(k + 1) * N]
        use = array("use")[k * N:(k + 1) * N]
        dist = array("dist")[k * N:(k + 1) * N]
        rows, total, far, hs = [], 0.0, 0.0, []
        for r in range(H):
            row = []
            for c in range(W):
                i = r * W + c
                if use[i] == 0:
                    row.append((92, 128, 160))
                    continue
                h = hands_of(hb[i], meta["hands"])
                hs.append((i, h, use[i]))
                total += h
                # the record's `dist` byte is the path to the market times four
                if dist[i] / 4 > 20:
                    far += h
                row.append((150, 146, 140) if use[i] == USE_URBAN else colour(h))
            rows.append(row)
        panels.append((label, base64.b64encode(png(rows, 5)).decode(), W * 5, H * 5, total, far, (W, H, dict((i, (h, u)) for i, h, u in hs))))
    if len(panels) == 2:
        W, H, a = panels[0][6]
        b = panels[1][6][2]
        rows = []
        for r in range(H):
            row = []
            for c in range(W):
                i = r * W + c
                if i not in a:
                    row.append((92, 128, 160))
                    continue
                (h0, u0), (h1, u1) = a[i], b.get(i, (0.0, 0))
                if u0 == USE_URBAN or u1 == USE_URBAN or h0 < 0.01 or h1 < 0.01:
                    row.append((150, 146, 140) if USE_URBAN in (u0, u1) else (236, 231, 214))
                    continue
                x = max(-1.0, min(1.0, math.log2(h1 / h0)))
                far_end = (178, 58, 48) if x < 0 else (44, 96, 168)
                t = abs(x)
                row.append(tuple(round(246 + (far_end[k] - 246) * t) for k in range(3)))
            rows.append(row)
        panels.append((f"{panels[1][0]} over {panels[0][0]}", base64.b64encode(png(rows, 5)).decode(), W * 5, H * 5, None, None, None))
    gap, top, bottom = 24, 40, 70
    width = sum(p[2] for p in panels) + gap * (len(panels) + 1)
    height = top + max(p[3] for p in panels) + bottom
    svg = [f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" font-family="Georgia, serif">',
           f'<rect width="{width}" height="{height}" fill="#f7f4ec"/>',
           f'<text x="{gap}" y="26" font-size="17" fill="#2b2a28">Land hands on every square, {year}</text>']
    x = gap
    for label, data, w, h, total, far, _ in panels:
        svg.append(f'<image x="{x}" y="{top}" width="{w}" height="{h}" href="data:image/png;base64,{data}"/>')
        svg.append(f'<text x="{x}" y="{top + h + 22}" font-size="15" fill="#2b2a28">{label}</text>')
        if total is None:
            svg.append(f'<text x="{x}" y="{top + h + 44}" font-size="13" fill="#52514e">hands on a square: red half as many, blue twice</text>')
        else:
            share = far / total if total > 0 else float("nan")
            svg.append(f'<text x="{x}" y="{top + h + 44}" font-size="13" fill="#52514e">{total:,.0f} land hands; {share:.1%} beyond 20 path units</text>')
        x += w + gap
    # the scale
    sx = width - gap - 330
    for j in range(60):
        hv = 10 ** (-1 + 3 * j / 59)
        r, g, b = colour(hv)
        svg.append(f'<rect x="{sx + j * 5}" y="12" width="5" height="12" fill="rgb({r},{g},{b})"/>')
    svg.append(f'<text x="{sx - 6}" y="22" font-size="11" text-anchor="end" fill="#52514e">0.1 hand</text>')
    svg.append(f'<text x="{sx + 306}" y="22" font-size="11" fill="#52514e">100</text>')
    svg.append("</svg>")
    open(out, "w").write("\n".join(svg))


if __name__ == "__main__":
    main()
