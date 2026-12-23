"""The small pictures beside the settings of a planet: one planet with each setting at five
steps from its lowest value to its highest. Run it again when the making of planets changes.

    python tools/strips.py target/release/iso-run.exe SCRATCH_FOLDER [AT_ONCE]

Needs Pillow. Writes assets/strips/strips.png and rows.txt, which the screens carry.
"""
import os, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
from PIL import Image

program, folder = os.path.abspath(sys.argv[1]), os.path.abspath(sys.argv[2])
at_once = int(sys.argv[3]) if len(sys.argv) > 3 else 4
root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
STEPS, WIDE, HIGH = 5, 96, 80
# What a setting does shows best on one of these.
LAYER = {"coal": "black_coal", "ore": "hematite", "oil": "crude_oil", "ice_ages": "ice", "ice_cycles": "ice", "deep_time": "rock", "plates": "plates", "plate_speed": "crust"}

listed = subprocess.run([program, "look", "--settings"], capture_output=True, text=True, encoding="utf-8").stdout
knobs = []
for line in listed.splitlines():
    name, lo, _, hi = line.split()[:4]
    # A finer net would take minutes, and looks the same from so far.
    if name != "spacing_km": knobs.append((name, float(lo), float(hi)))

def one(job):
    name, value, step = job
    file = os.path.join(folder, f"{name}-{step}.png")
    if not os.path.exists(file):
        made = subprocess.run([program, "look", "--quick", "--number", "26", "--set", "spacing_km=2.8", "--set", f"{name}={value}", "--at", "25,-60",
            "--layer", LAYER.get(name, "ground"), "--bare", "--size", "288,240", "--picture", file, "--shelf", os.path.join(folder, "shelf")],
            capture_output=True, text=True, encoding="utf-8", env={**os.environ, "RAYON_NUM_THREADS": "8"})
        if not os.path.exists(file): print(name, step, made.stderr[-300:], flush=True)

os.makedirs(folder, exist_ok=True)
jobs = [(n, lo + (hi - lo) * i / (STEPS - 1), i) for n, lo, hi in knobs for i in range(STEPS)]
with ThreadPoolExecutor(at_once) as pool: list(pool.map(one, jobs))

sheet = Image.new("RGB", (STEPS * WIDE, len(knobs) * HIGH), (8, 10, 18))
for y, (name, lo, hi) in enumerate(knobs):
    for x in range(STEPS):
        file = os.path.join(folder, f"{name}-{x}.png")
        if not os.path.exists(file): continue
        picture = Image.open(file).convert("RGB")
        # Seen from one distance, a smaller planet is smaller.
        size = (lo + (hi - lo) * x / (STEPS - 1)) / hi if name == "radius_km" else 1.0
        picture = picture.resize((int(WIDE * size), int(HIGH * size)), Image.LANCZOS)
        sheet.paste(picture, (x * WIDE + (WIDE - picture.width) // 2, y * HIGH + (HIGH - picture.height) // 2))
to = os.path.join(root, "assets", "strips")
os.makedirs(to, exist_ok=True)
sheet.quantize(200, dither=Image.Dither.NONE).save(os.path.join(to, "strips.png"), optimize=True)
open(os.path.join(to, "rows.txt"), "w", encoding="utf-8", newline="\n").write("".join(n + "\n" for n, _, _ in knobs))
print("written:", to, len(knobs), "settings")
