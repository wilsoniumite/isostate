//! The plates' film between its pictures, and an era's wear shared out over it.
//!
//! The making hands the view a picture of the land after every step of every
//! era (`isostate_globe::progress::watch`). Shown one after another as they
//! came, they went by at a run and then stood and jumped once an era (Lexi 214:
//! "It hitches at the end of every era and jumps"), for a reason of the
//! making's own. An era's rivers are worn once, in its last step, for all of
//! its 50 million years: on planet 7 the seven steps before took half a second
//! each and moved a place's height by 40 to 200 m, and the last took three and
//! a half and moved it by 220 to 530 m, half the land by more than 300 m.
//!
//! So the film shows an era once the whole of it is known, and as what it was
//! worked out for:
//!
//! - the wear done at an era's end is shared evenly over the era's steps, on
//!   the crust it was done to (`share_wear`). An era's end is as the making has
//!   it, to the metre; what stands between two ends is the land as it would
//!   have been with its wear going on all the while, which the making says it
//!   was and does not work out;
//! - between two pictures a piece of crust is carried from where it was to
//!   where it is, and its height goes evenly from the one to the other
//!   (`Ways::land`). Until now the crust was carried at the height it had and
//!   took the next picture's all at once.

//!
//! What a kept globe holds and `globe.rs` say nothing of this, and must not
//! need to: a globe is kept under a key of that file's code, and the film's
//! look is not worth making every kept planet again.

use isostate_globe::grid::{V3, add, dot, norm, unit};
use isostate_globe::progress::Shot;
use isostate_globe::{Grid, Turn, m};
use rayon::prelude::*;

use std::sync::{Arc, Mutex};

use crate::globe::{Film, Frame};

/// A turn of the ball, as a matrix.
type M3 = [[f64; 3]; 3];

/// A share `f` of a plate's turn `w` (its axis, as long as the angle it turns
/// through), as the plates' own steps turn it (`isostate_globe::Turn`).
fn turned(w: [f32; 3], f: f64) -> M3 {
    let w = [w[0] as f64, w[1] as f64, w[2] as f64];
    let th = norm(w) * f;
    if th == 0.0 {
        return [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    }
    let k = unit(w);
    let (s, c) = m::sin_cos(th);
    let v = 1.0 - c;
    [
        [c + k[0] * k[0] * v, k[0] * k[1] * v - k[2] * s, k[0] * k[2] * v + k[1] * s],
        [k[1] * k[0] * v + k[2] * s, c + k[1] * k[1] * v, k[1] * k[2] * v - k[0] * s],
        [k[2] * k[0] * v - k[1] * s, k[2] * k[1] * v + k[0] * s, c + k[2] * k[2] * v],
    ]
}

fn apply(m: &M3, p: V3) -> V3 {
    [dot(m[0], p), dot(m[1], p), dot(m[2], p)]
}

/// A turn of the ball for the drawing, which wants a cell and not a planet.
type Turned = [[f32; 3]; 3];

fn drawn(m: M3) -> Turned {
    m.map(|r| r.map(|x| x as f32))
}

fn to(m: &Turned, p: [f32; 3]) -> [f32; 3] {
    m.map(|r| r[0] * p[0] + r[1] * p[1] + r[2] * p[2])
}

/// The cell of a grid of `n` cells a side a point lies in, as `Grid::cell_of`
/// has it to a five-hundredth of a cell and in a tenth of the time: its angles
/// by a polynomial (Hastings's, a hundred-thousandth of a radian off at most).
fn cell(n: usize, p: [f32; 3]) -> usize {
    let ax = p.map(f32::abs);
    let k = if ax[0] >= ax[1] && ax[0] >= ax[2] {
        0
    } else if ax[1] >= ax[2] {
        1
    } else {
        2
    };
    let along = |x: f32| {
        let (x, side) = (x / ax[k], n as f32);
        let y = x * x;
        let angle = x * (0.999_866 + y * (-0.330_299_5 + y * (0.180_141 + y * (-0.085_133 + y * 0.020_835_1))));
        // (a number under nought is cut off at 0)
        (((angle * std::f32::consts::FRAC_2_PI + 0.5) * side) as usize).min(n - 1)
    };
    let face = 2 * k + (p[k] < 0.0) as usize;
    (face * n + along(p[(k + 2) % 3])) * n + along(p[(k + 1) % 3])
}

/// A plate that moves between two pictures.
struct Mover {
    /// its number as the next picture has it
    label: u16,
    /// the plates of the picture before whose crust moves as it: itself, and one it came of
    takes: Vec<u16>,
    turn: [f32; 3],
    /// the cap its crust lies in before it moves: the middle, and the least `dot` with it
    cap: (V3, f64),
}

/// The crust on its way from one picture to the next, with all that the
/// frames between the two have in common.
struct Way {
    a: Arc<Frame>,
    b: Arc<Frame>,
    movers: Vec<Mover>,
    /// the movers that become each of the next picture's plates
    of: Vec<Vec<usize>>,
}

impl Way {
    fn of(grid: &Grid, turn: &Turn, a: &Arc<Frame>, b: &Arc<Frame>) -> Way {
        let caps = caps(grid, turn, a);
        let movers: Vec<Mover> = (0..turn.spin.len())
            .filter_map(|i| {
                let k = i as u16;
                let takes = std::iter::once(k).chain(turn.from.iter().filter(|x| x.1 == k).map(|x| x.0)).collect();
                Some(Mover { label: turn.label(k), takes, turn: turn.spin[i]?, cap: caps[i]? })
            })
            .collect();
        let mut of = vec![Vec::new(); b.plate.iter().copied().max().unwrap_or(0) as usize + 1];
        for (i, m) in movers.iter().enumerate() {
            if let Some(l) = of.get_mut(m.label as usize) {
                l.push(i);
            }
        }
        Way { a: a.clone(), b: b.clone(), movers, of }
    }

    /// The land a share `f` (0 to 1) of the way: its heights and its plates.
    /// Which crust stands in a cell is the rule of `Turn::part`, which is a
    /// step of the plates' own: crust a plate's turn brings there; of two that
    /// come to one cell the one the next picture has there, else the higher;
    /// where none comes, the next picture's floor. Its height is that share of
    /// the way from the one it had to the one it will have where the turn takes
    /// it; crust that will be gone under another plate by then keeps its own.
    fn land(&self, middles: &[[f32; 3]], f: f64) -> (Vec<i16>, Vec<u16>) {
        let (a, b) = (&*self.a, &*self.b);
        let n = side(middles.len());
        // each plate's way back to where its crust was, its way on to where it will be, and its cap now
        let now: Vec<(Turned, Turned, [f32; 3], f32)> = self.movers.iter().map(|m| (drawn(turned(m.turn, -f)), drawn(turned(m.turn, 1.0 - f)), apply(&turned(m.turn, f), m.cap.0).map(|x| x as f32), m.cap.1 as f32)).collect();
        middles
            .par_iter()
            .zip(a.plate.par_iter().zip(&b.plate).zip(&b.height_m))
            .with_min_len(4096)
            .map(|(&p, ((_, &kept), &floor))| {
                // the higher of what `of` the movers bring here: which, and the cell it brings it from
                let brought = |of: &mut dyn Iterator<Item = usize>| {
                    let mut best: Option<(usize, usize)> = None;
                    for i in of {
                        let (back, _, mid, least) = &now[i];
                        if p[0] * mid[0] + p[1] * mid[1] + p[2] * mid[2] < *least {
                            continue;
                        }
                        let src = cell(n, to(back, p));
                        if self.movers[i].takes.contains(&a.plate[src]) && best.is_none_or(|(_, other)| a.height_m[src] > a.height_m[other]) {
                            best = Some((i, src));
                        }
                    }
                    best
                };
                // (the plate the next picture has here goes before any other, and mostly it is that one)
                let mine = &self.of[kept as usize];
                let best = brought(&mut mine.iter().copied()).or_else(|| brought(&mut (0..now.len()).filter(|i| !mine.contains(i))));
                let Some((i, src)) = best else { return (floor, kept) };
                let label = self.movers[i].label;
                let was = a.height_m[src] as f32;
                let there = cell(n, to(&now[i].1, p));
                let will = if b.plate[there] == label { b.height_m[there] as f32 } else { was };
                ((was + (will - was) * f as f32).round() as i16, label)
            })
            .unzip()
    }
}

/// The cells a side of a grid of `cells`.
fn side(cells: usize) -> usize {
    ((cells / 6) as f64).sqrt().round() as usize
}

/// The cap of the ball each moving plate's crust lies in, in picture `a`: its
/// middle and the least `dot` a point in it has with it, two cells to spare,
/// so that a cell far from a plate is not looked back from along its turn.
fn caps(grid: &Grid, turn: &Turn, a: &Frame) -> Vec<Option<(V3, f64)>> {
    let ids = turn.spin.len();
    // the plates that cells of plate `q` move as
    let most = a.plate.iter().copied().max().unwrap_or(0) as usize;
    let of: Vec<Vec<usize>> = (0..=most)
        .map(|q| std::iter::once(q).chain(turn.from.iter().filter(|&&(was, _)| was as usize == q).map(|&(_, k)| k as usize)).filter(|&k| turn.spin.get(k).is_some_and(|w| w.is_some())).collect())
        .collect();
    let sums = (0..grid.cells())
        .into_par_iter()
        .fold(|| vec![[0.0; 3]; ids], |mut s, c| {
            for &k in &of[a.plate[c] as usize] {
                s[k] = add(s[k], grid.centre(c));
            }
            s
        })
        .reduce(|| vec![[0.0; 3]; ids], |a, b| a.iter().zip(&b).map(|(&x, &y)| add(x, y)).collect());
    let mid: Vec<Option<V3>> = sums.iter().map(|&s| (norm(s) > 0.0).then(|| unit(s))).collect();
    let least = (0..grid.cells())
        .into_par_iter()
        .fold(|| vec![1.0f64; ids], |mut l, c| {
            for &k in &of[a.plate[c] as usize] {
                if let Some(m) = mid[k] {
                    l[k] = l[k].min(dot(m, grid.centre(c)));
                }
            }
            l
        })
        .reduce(|| vec![1.0; ids], |a, b| a.iter().zip(&b).map(|(&x, &y)| x.min(y)).collect());
    let spare = std::f64::consts::PI / grid.n as f64;
    mid.iter().zip(&least).map(|(m, &l)| m.map(|m| (m, m::cos((m::acos(l.clamp(-1.0, 1.0)) + spare).min(std::f64::consts::PI))))).collect()
}

/// The film's grid, for laying its land: each cell's middle, and the way
/// between the two pictures last asked for, which many frames in a row are
/// laid from. Both the globe and the flat map lay from it.
pub struct Ways {
    pub grid: Grid,
    middles: Vec<[f32; 3]>,
    last: Mutex<Option<Arc<Way>>>,
}

impl Ways {
    pub fn new(n: usize) -> Ways {
        let grid = Grid::new(n, 1.0);
        let middles = (0..grid.cells()).into_par_iter().map(|c| grid.centre(c).map(|x| x as f32)).collect();
        Ways { grid, middles, last: Mutex::default() }
    }

    /// The land a share `f` of the way from the film's picture `k` to the next,
    /// its crust moved as the plates moved it and its heights going from the
    /// one's to the other's with it: its heights and its plates. Picture `k`
    /// where there is no next yet.
    pub fn land(&self, film: &Film, k: usize, f: f32) -> (Vec<i16>, Vec<u16>) {
        let (Some(b), Some(turn)) = (film.frames.get(k + 1).filter(|_| f > 0.0), film.turns.get(k)) else { return film.between(&self.grid, k, 0.0) };
        let a = &film.frames[k];
        let kept = self.last.lock().ok().and_then(|l| l.clone()).filter(|w| Arc::ptr_eq(&w.a, a) && Arc::ptr_eq(&w.b, b));
        let way = kept.unwrap_or_else(|| {
            let way = Arc::new(Way::of(&self.grid, turn, a, b));
            if let Ok(mut l) = self.last.lock() {
                *l = Some(way.clone());
            }
            way
        });
        way.land(&self.middles, f as f64)
    }
}

/// An era's pictures (`era`, one after each of its steps, each with how the
/// crust moved to it), the wear its last step did shared out evenly over all
/// of them: each piece of crust is followed on to the era's end, and the
/// picture after step `j` of `n` is given `j / n` of the change the last step
/// made to it there. The last picture is left as it is. That change is the
/// wear of the whole era and the last step's own growth with it, an eighth of
/// the era's, which the making does not tell apart. Crust gone under another
/// plate before the end was never worn, and is left as it is.
pub fn share_wear(grid: &Grid, era: &mut [Shot]) {
    let n = era.len();
    // the change to come, by the cells of the picture after the one in hand
    let mut change: Vec<f32> = Vec::new();
    for j in (0..n.saturating_sub(1)).rev() {
        let (a, b) = (&era[j].frame, &era[j + 1].frame);
        let Some(turn) = &era[j + 1].turn else { return };
        let on: Vec<Option<M3>> = turn.spin.iter().map(|w| w.map(|w| turned(w, 1.0))).collect();
        let label: Vec<u16> = (0..turn.spin.len()).map(|k| turn.label(k as u16)).collect();
        change = (0..grid.cells())
            .into_par_iter()
            .map(|c| {
                let k = a.plate[c] as usize;
                let Some(m) = on.get(k).and_then(|m| m.as_ref()) else { return 0.0 };
                let to = grid.cell_of(apply(m, grid.centre(c)));
                if b.plate[to] != label[k] {
                    0.0
                } else if j + 2 == n {
                    b.height_m[to] as f32 - a.height_m[c] as f32
                } else {
                    change[to]
                }
            })
            .collect();
        let share = (j + 1) as f32 / n as f32;
        for (h, d) in era[j].frame.height_m.iter_mut().zip(&change) {
            *h = (*h as f32 + share * d).round().clamp(i16::MIN as f32, i16::MAX as f32) as i16;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use isostate_globe::Settings;
    use isostate_globe::progress;
    use std::sync::{Arc, Mutex};

    /// The land's mean change of height from one frame to another, m, where either is land.
    fn change(a: &[i16], b: &[i16]) -> f64 {
        let (sum, n) = a.iter().zip(b).filter(|&(&x, &y)| x > 0 || y > 0).fold((0.0, 0usize), |(s, n), (&x, &y)| (s + (y as f64 - x as f64).abs(), n + 1));
        sum / n.max(1) as f64
    }

    /// Lexi 214: "It hitches at the end of every era and jumps". A small planet's film, a frame
    /// each quarter of a picture: with the pictures as the making gives them, and the crust taking
    /// each one's heights as it comes, the land jumps where an era ends; as the film has it now the
    /// last step is like the others, no picture is a jump, and every era's end is still the
    /// planet's own.
    #[test]
    fn the_land_goes_evenly_through_an_eras_end() {
        let s = Settings { n: 48, eras: 5, steps: 4, ..Settings::default() };
        let got: Arc<Mutex<Vec<Shot>>> = Default::default();
        let g = got.clone();
        progress::watch(move |shot| g.lock().unwrap().push(shot));
        let p = isostate_globe::make(3, &s);
        progress::unwatch();
        let mut shots = got.lock().unwrap();
        let grid = &p.frame_grid;
        let frames = |shots: &[Shot]| -> Vec<Frame> { shots.iter().map(|x| x.frame.clone().into()).collect() };
        let raw = frames(&shots);
        let turns: Vec<Turn> = shots.iter().filter_map(|x| x.turn.clone()).collect();
        shots[1..].chunks_mut(s.steps).for_each(|era| share_wear(grid, era));
        let film = frames(&shots);
        for era in 1..=s.eras {
            assert!(film[era * s.steps] == raw[era * s.steps], "era {era}'s end is not the planet's");
        }
        let of = |frames: &[Frame]| Film { n: grid.n, era_myr: 50.0, per_era: s.steps, total: frames.len(), frames: frames.iter().cloned().map(Arc::new).collect(), turns: turns.clone() };
        let (was, is) = (of(&raw), of(&film));
        let ways = Ways::new(grid.n);
        // how much more the land changes as each picture comes than it does on the way to it:
        // with the crust taking the picture's heights as it comes, and now
        let more = |film: &Film, now: bool| -> Vec<f64> {
            let at = |k: usize, f: f32| if now { ways.land(film, k, f).0 } else { film.between(grid, k, f).0 };
            (0..turns.len()).map(|k| change(&at(k, 0.75), &film.frames[k + 1].height_m) / change(&at(k, 0.25), &at(k, 0.5)).max(1.0)).collect()
        };
        let (was, now) = (more(&was, false), more(&is, true));
        let ends = was.iter().skip(s.steps - 1).step_by(s.steps).sum::<f64>() / s.eras as f64;
        assert!(ends > 1.5, "the test's planet does not jump as it was: {was:.2?}");
        assert!(now.iter().all(|&x| x < 1.2), "the land jumps as a picture comes: {now:.2?}, before {was:.2?}");
        // none of the way is the picture before, and all of it the next
        let k = s.steps + 1;
        assert!(ways.land(&is, k, 0.0).0 == film[k].height_m);
        let share = |a: &[i16], b: &[i16]| a.iter().zip(b).filter(|(a, b)| a == b).count() as f64 / a.len() as f64;
        let (first, whole) = (ways.land(&is, k, 1e-6), ways.land(&is, k, 1.0));
        assert!(share(&first.0, &film[k].height_m) > 0.97 && share(&whole.0, &film[k + 1].height_m) > 0.97);
        // and on the way each cell's crust is the one the plates' own rule puts there
        let (land, rule) = (ways.land(&is, k, 0.5), is.between(grid, k, 0.5));
        let same = land.1.iter().zip(&rule.1).filter(|(a, b)| a == b).count() as f64 / land.1.len() as f64;
        assert!(same > 0.995, "{same:.4} of the crust is where the plates' own rule has it");
    }

    /// The quick reading of a cell is the grid's own, but at a cell's very edge.
    #[test]
    fn a_cell_read_quickly_is_the_grids() {
        let grid = Grid::new(256, 1.0);
        assert!((0..grid.cells()).step_by(7).all(|c| cell(256, grid.centre(c).map(|x| x as f32)) == c));
        let mut off = 0;
        for i in 0..200_000 {
            // (points spread evenly over the ball)
            let z = 1.0 - (2 * i + 1) as f64 / 200_000.0;
            let (r, t) = ((1.0 - z * z).sqrt(), i as f64 * 2.399_963);
            let p = [r * t.cos(), r * t.sin(), z];
            off += (cell(256, p.map(|x| x as f32)) != grid.cell_of(p)) as usize;
        }
        assert!(off < 1_000, "{off} of 200,000 points in another cell");
    }
}
