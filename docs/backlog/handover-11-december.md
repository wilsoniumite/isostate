# Hand-over, 11 December 2026

Written by the managing session on Stella's machine for the session that carries the core on `main` from 12 December, on another machine. Everything that session needs is in git: this page, [the backlog](../BACKLOG.md) (How we work, In flight, and the notes at its foot), the devlog, and the pages under `docs/rules/` and `docs/designs/`.

## Where things stand

- **0.4.0, 0.4.1 and 0.4.2 are published** as pre-releases. The Windows zip of each was built and tried on Stella's machine (`tools/release.py`, [RELEASING.md](../RELEASING.md)). The Mac and Linux builds of 0.4.2 were made by the workflow but nobody has looked at their trial pictures yet, so look at those first.
- **The experimental rules** (start page, Rules: Game or Experimental; `--experimental`) are the `SET` in `crates/isostate-viewer/src/experimental.rs`, described on [designs/experimental.md](../designs/experimental.md). Six systems are in it: the lowland (arcshore), ideas by sea on the settled start, ideas found by their causes, history's book of acts, monthly reviews, and Curves (`ways.rail_radius`). Stella's rule since 11 December: a switch that is finished but has not passed its bars goes into `SET` first, so she plays it before it becomes the game's.

## Work on branches, not yet landed

Four branches of matter's wave 1b are on GitHub. Each was cut from the hooks commit `fd7d276d` and touches only `crates/isostate-matter` and its pages. They were stopped on 11 December to save the week's budget, not because anything was wrong with them.

- `night/g-matter-plant-bills`, `night/g-matter-plant` and `night/g-matter-carting` have written their pages and merged `main`, so they may be nearly done.
- `night/g-matter-depth` ends in a commit whose subject begins "WIP:". Undo that commit, keep its changes, and finish the piece.

Land them one at a time: merge `main` in, then run `cargo test --profile work -p isostate-matter`. If docs changed, also run `cargo test -p isostate-core --test lists` and `cargo test -p isostate-viewer --bin isostate-viewer -- whats_new:: backlog_seen::`.

## The order for the week, and why

1. **The planet the same on every platform, together with arcshore as the default.** These two go in one planned move, so the planets change only once.
   - *Same planet everywhere:* 0.4.0's carried planet 7 differs from byte 80 on Windows, Linux and Mac, so one planet number makes three slightly different worlds. The likely cause is that `isostate-globe` takes sin, cos, exp and powf from each platform's own maths library. The cure is a portable one (the pure-Rust `libm` crate) everywhere the globe uses them.
   - *Arcshore:* Stella said yes on 11 December. The settings are `arc_yield_km` 0.8, `arc_bump_m` 0, `rock.arc_km` 0.4, and `wear.delta`, `ice.river_fill` and `ice.sawtooth` on. Leave `deep.delta` off and keep the noises. It is the experimental set's planet today (`land.globe.arcshore`).
   - Re-anchor the standing facts with the reason, and make the gate's planets and the carried planet again.
   - Then a piece to restore high mountains: land over 2 km falls from about 6 to 2.5 per cent under arcshore, against Earth's 6.
2. **The railway's grades priced, with a tunnel's cost at its two ends, then `ways.rail_radius` switched on.** The radius (264 m, the median of three sourced mountain lines: [rules/rail-course.md](../rules/rail-course.md)) clears 97 to 98 per cent of the coils. It stays off because 4 to 6 more links in 100 take the straight course, against a bar of 1. That straight course, priced with its tunnels and viaducts, beats every curve round the hill: once knots are refused, nothing charges for the grade. Two prices are needed, each read from the engineers' books of 1835 to 1875 already used for `TUNNEL_HM`:
   - one for steep grades;
   - one for a tunnel's ends (portals, approach cuttings), since each sample chooses its own structure (`finder.rs`, `e.min(w * (self.tunnel + self.cover * d))`) and short shallow tunnels appear where engineers cut through.

   Tunnels are 18.5 per cent of the line against Britain's 2.1. Stella's question on this, with the answer, is at the foot of the backlog.
3. **Matter:** land wave 1b (above). Then `matter-dedup` (widen the menu's key so that nature's horse, water wheel and windmill are not dropped) and `matter-draught` (work that moves becomes its own good, so a water wheel cannot plough), then labour, then cover. The source check of matter's tables stopped at 30 of 32 groups. Finish it before applying its corrections.
4. **The joint-products probe's verdict** (its page under `docs/designs/`). Its hand cases settle, and no real case meets the bar yet. The managing session's first reading is that these are mends of known size, the biggest being the price of rows with no hours. Judge that before interface 2 is built.
5. **Ports as built works,** Stella's note of 11 December at the foot of the backlog: a quay or a dock paid for where traffic pays for it, and ship size by year. Every number comes from sources, and nothing is tuned so that ports win.
6. **Husbandry bought where it pays** has no sourced lift yet (Allen 1988 and 1992 are the leads).
7. **Later:** the planet creator (stage 6 with the planet's own viewer, Stella's note of 11 December at the foot of the backlog), and the question of 1.0, which is still open.

## Checks before anything is pushed to `main`

On Stella's machine every piece reached `main` through one gate script. It is not in git, so here is what it runs, in its order. A failure stops the push.

1. **Privacy.** No added line may hold a home folder, a user name, an email address or a machine's own paths. The repository is public.
2. **Core tests.** `cargo test -p isostate-core --release --no-fail-fast`. Builders used the `work` profile while working ([How we work](../BACKLOG.md#how-we-work-since-19-november), "The working build").
3. **Beside them:**
   - `cargo build -p isostate-viewer`, `cargo test -p isostate-viewer` and `cargo test -p isostate-gen`;
   - `cargo test -p isostate-globe` when the branch touches the globe, `Cargo.toml`, `Cargo.lock` or the toolchain;
   - `cargo test --profile work -p isostate-matter` always.
4. **Sweeps** on the globe's eight gate areas, both starts, against a sweep of `main` made first as the reference:
   - `isostate-core sweep --seeds gate --rules game --families 6 --out <dir> --compare <main's sweep>`;
   - the same with `--start landfall`.

   A switch born off must move 0 facts. A planned move re-anchors the golden files and the standing facts and gives the reason in its commit.
5. **The standing guard to 2050.** `isostate-core sweep --seeds gate --rules game --families 6 --end-year 2050 --standing --growth --compare <main's sweep>`.
6. **The viewer starts** and takes its picture.

Set `ISOSTATE_GLOBE_CACHE` to a folder of its own so the eight planets are made once and then read. A piece that changes only matter's crate and the design pages may skip 2, 4, 5 and 6.

## Rules of the house

These hold for anyone working as Stella on the core:

- **Bands from history are rulers, never gates.** No number is tuned to meet a band, nor a rule added to hit one. Numbers are written with their source before their results are seen. What the model honestly says is reported, even when it is far from history.
- **The core runs the real thing; the viewer exaggerates it** by a stated factor (hills drawn taller).
- **A new switch is born off.** It moves nothing until a planned move switches it on.
- **A cause, not a date.** No rule switches on at a calendar year.
- **Her notes go to the foot of the backlog** first, word for word, dated, with the answer.
- **Commit means push** on `main`. No pull requests.
