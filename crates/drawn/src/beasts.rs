//! The animals of the facts that Lexi had not drawn: birds of prey, parrots and penguins, turtles,
//! seals, a rhinoceros and some smaller ones. Few clear shapes, each with the one thing it is known
//! by: the beak, the shell, the tusks, the tail.
//!
//! All stand with their nose to +x and are as large as in life, in metres.

use crate::hand::*;
use crate::old::Rgba;
use crate::old::colour::shade;
use crate::wares::ink;
use base::{Key, key_of};
use glam::Vec3;
use kit::{AnimalState, Detail, Mesh};
use std::f32::consts::TAU;

const UP: P = [0.0, 1.0, 0.0];

/// A bird: how high to the top of its head, how upright it sits (0 to 1), how much of its height is
/// leg and how much neck, how long its tail and its bill are beside its body.
struct Bird { high: f32, sits: f32, leg: f32, neck: f32, tail: f32, bill: f32, hooked: bool, back: &'static str, belly: &'static str, head: &'static str, beak: &'static str, feet: &'static str }

const BIRDS: &[(&str, Bird)] = &[
    ("snowy_owl", Bird { high: 0.62, sits: 0.85, leg: 0.1, neck: 0.0, tail: 0.35, bill: 0.1, hooked: true, back: "#e9e9e6", belly: "#f7f6f2", head: "#f7f6f2", beak: "#2d2b2e", feet: "#d8d6cf" }),
    ("tawny_owl", Bird { high: 0.4, sits: 0.85, leg: 0.1, neck: 0.0, tail: 0.35, bill: 0.1, hooked: true, back: "#7a5233", belly: "#c9a67c", head: "#8f6440", beak: "#d9b34a", feet: "#b59a6a" }),
    ("golden_eagle", Bird { high: 0.85, sits: 0.6, leg: 0.17, neck: 0.1, tail: 0.6, bill: 0.24, hooked: true, back: "#4a3120", belly: "#5d3f28", head: "#a8733a", beak: "#3a3432", feet: "#e2b32e" }),
    ("griffon_vulture", Bird { high: 1.0, sits: 0.5, leg: 0.2, neck: 0.3, tail: 0.4, bill: 0.24, hooked: true, back: "#9a7850", belly: "#b8976c", head: "#efe6d6", beak: "#6d6660", feet: "#8a837a" }),
    ("condor", Bird { high: 1.15, sits: 0.5, leg: 0.2, neck: 0.24, tail: 0.4, bill: 0.22, hooked: true, back: "#26242a", belly: "#312e34", head: "#c98a7c", beak: "#e8dcc0", feet: "#6d6660" }),
    ("roadrunner", Bird { high: 0.42, sits: 0.12, leg: 0.42, neck: 0.22, tail: 1.2, bill: 0.4, hooked: false, back: "#6d5a48", belly: "#e0d2b8", head: "#4a3c34", beak: "#4a4644", feet: "#8d9298" }),
    ("parrot", Bird { high: 0.62, sits: 0.7, leg: 0.1, neck: 0.04, tail: 1.3, bill: 0.24, hooked: true, back: "#2f62b5", belly: "#d3322a", head: "#d3322a", beak: "#efe2c8", feet: "#5b5650" }),
    ("kiwi", Bird { high: 0.42, sits: 0.05, leg: 0.36, neck: 0.12, tail: 0.0, bill: 0.7, hooked: false, back: "#6d4a30", belly: "#8a6444", head: "#7a5639", beak: "#e2d2ac", feet: "#b59a7a" }),
    ("lyrebird", Bird { high: 0.75, sits: 0.2, leg: 0.36, neck: 0.22, tail: 1.6, bill: 0.24, hooked: false, back: "#5f4634", belly: "#8a7462", head: "#54402f", beak: "#3a3634", feet: "#5b5650" }),
    ("gull", Bird { high: 0.5, sits: 0.12, leg: 0.32, neck: 0.18, tail: 0.4, bill: 0.3, hooked: false, back: "#9aa7b2", belly: "#f7f6f2", head: "#f7f6f2", beak: "#e8b22c", feet: "#e2998a" }),
    ("penguin", Bird { high: 0.95, sits: 1.0, leg: 0.05, neck: 0.06, tail: 0.16, bill: 0.24, hooked: false, back: "#26282e", belly: "#f7f4ea", head: "#26282e", beak: "#e08a2e", feet: "#e08a2e" }),
    ("pelican", Bird { high: 1.25, sits: 0.12, leg: 0.24, neck: 0.42, tail: 0.24, bill: 0.95, hooked: false, back: "#f2efe8", belly: "#f7f4ee", head: "#f7f4ee", beak: "#eda23a", feet: "#e6a54a" }),
];

pub(crate) fn make(key: Key, state: AnimalState, turn: u8, detail: Detail) -> Option<Mesh> {
    let mut h = Hand::new(turn, detail);
    let low = state == AnimalState::Grazing;
    if let Some((_, b)) = BIRDS.iter().find(|b| key_of(b.0) == key) {
        bird(&mut h, b, low, key == key_of("lyrebird"));
        return h.gone();
    }
    let is = |name: &str| key == key_of(name);
    match () {
        _ if is("tortoise") => turtle(&mut h, 0.42, false),
        _ if is("sea_turtle") => turtle(&mut h, 1.15, true),
        _ if is("seal") => seal(&mut h, 1.7, false),
        _ if is("walrus") => seal(&mut h, 3.1, true),
        _ if is("rhinoceros") => rhinoceros(&mut h, low),
        _ if is("giant_anteater") => anteater(&mut h),
        _ if is("orangutan") => orangutan(&mut h),
        _ if is("fruit_bat") => bat(&mut h),
        _ if is("platypus") => platypus(&mut h),
        _ if is("red_squirrel") => squirrel(&mut h),
        _ if is("rattlesnake") => snake(&mut h),
        _ => return None,
    }
    h.gone()
}

/// A wing, a fin, a tail: a sheet as thin as such things are, seen from both sides.
fn leaf(h: &mut Hand, p: &[P], col: Rgba, toward: P) {
    let v = |i: usize| Vec3::from_array(p[i]);
    let across = (1..p.len()).map(|i| (v(i) - v(0)).length()).fold(0.0f32, f32::max);
    let mut n = (v(1) - v(0)).cross(v(p.len() - 1) - v(0)).normalize_or_zero();
    if n.dot(Vec3::from_array(toward)) < 0.0 { n = -n; }
    h.face(p, col, toward);
    let under: Vec<P> = p.iter().map(|q| (Vec3::from_array(*q) - n * across * 0.04).to_array()).collect();
    h.face(&under, shade(col, 0.8), toward.map(|v| -v));
}

fn round(h: &Hand) -> usize { h.by(9, 7, 5) }
fn egg(h: &mut Hand, at: P, [long, high, wide]: P, lean: f32, c: Rgba) {
    // Rings along its own axis, which goes from tail to breast.
    let n = round(h);
    let (s, k) = lean.sin_cos();
    let ribs: Vec<Vec<P>> = [(-1.0f32, 0.0f32), (-0.72, 0.62), (0.0, 1.0), (0.66, 0.72), (1.0, 0.0)].iter().map(|(u, r)| (0..n).map(|i| {
        let a = TAU * i as f32 / n as f32;
        let (x, y) = (u * long, a.sin() * high * r.max(0.02));
        [at[0] + x * k - y * s, at[1] + x * s + y * k, at[2] + a.cos() * wide * r.max(0.02)]
    }).collect()).collect();
    h.skin(&ribs, true, |_, _| c);
}
fn eyes(h: &mut Hand, [x, y, z]: P, r: f32) { if !h.far() { for s in [-1.0f32, 1.0] { egg(h, [x, y, s * z], [r, r, r * 0.6], 0.0, ink("#1c1a1c")); } } }

fn bird(h: &mut Hand, b: &Bird, low: bool, lyre: bool) {
    let t = b.high;
    let (back, belly, head) = (ink(b.back), ink(b.belly), ink(b.head));
    let leg = t * b.leg;
    let skull = t * if b.neck < 0.02 { 0.19 } else if b.sits > 0.9 { 0.1 } else { 0.095 };
    // What is left between the legs and the neck is body, lying or upright.
    let lean = b.sits * 1.35;
    let room = t - leg - t * b.neck - skull * 1.5;
    let long = (room * 0.5 / (lean.sin() * 0.95 + (1.0 - lean.sin()) * 0.62)).max(t * 0.16);
    let thick = long * if b.sits > 0.9 { 0.44 } else { 0.56 };
    let y = leg + long * lean.sin() * 0.9 + thick * lean.cos() * 0.9;
    egg(h, [0.0, y, 0.0], [long, thick, thick * 0.92], lean, back);
    let (s, k) = lean.sin_cos();
    let on = |u: f32, v: f32, z: f32| [u * k - v * s, y + u * s + v * k, z];
    let breast = on(long * 0.12, -thick * 0.22, 0.0);
    egg(h, breast, [long * 0.84, thick * 0.86, thick * 0.84], lean, belly);
    if !h.far() {
        // Wings laid to its sides, with their tips over the tail.
        for z in [-1.0f32, 1.0] {
            let w = z * thick * 0.97;
            leaf(h, &[on(long * 0.62, thick * 0.3, w), on(long * 0.1, -thick * 0.34, w * 1.04), on(-long * 1.25, thick * 0.02, w * 0.5), on(-long * 0.3, thick * 0.66, w * 0.9)], shade(back, 0.84), [0.0, 0.2, z]);
        }
    }
    if b.tail > 0.0 {
        let end = -long * (0.8 + b.tail);
        if lyre {
            for z in [-1.0f32, 1.0] { h.bars(&[on(-long * 0.7, 0.0, z * thick * 0.2), on(-long * 1.6, long * 1.1, z * thick * 1.5), on(-long * 1.1, long * 2.1, z * thick * 1.2), on(-long * 1.5, long * 2.5, z * thick * 1.7)], long * 0.14, shade(ink("#a8743f"), 1.0)); }
            for q in -2..=2i32 { h.bar(on(-long * 0.7, 0.0, 0.0), on(-long * 1.3, long * 1.9, q as f32 * thick * 0.45), long * 0.05, ink("#d9cbb5")); }
        } else {
            leaf(h, &[on(-long * 0.62, thick * 0.24, -thick * 0.3), on(-long * 0.62, thick * 0.24, thick * 0.3), on(end, 0.0, thick * 0.42), on(end, 0.0, -thick * 0.42)], shade(back, 0.74), UP);
        }
    }
    // The neck goes up from the breast, or down when it feeds.
    let from = on(long * 0.72, thick * 0.12, 0.0);
    let reach = t * b.neck + skull * 0.9;
    let to = if low && b.neck > 0.08 { [from[0] + reach * 0.8, (from[1] - reach * 0.7).max(skull), 0.0] } else { [from[0] + reach * 0.22, (t - skull).max(from[1]), 0.0] };
    h.tube(from, to, skull * if b.neck > 0.2 { 0.72 } else { 1.05 }, skull * 0.7, round(h), if b.neck > 0.25 { head } else { shade(back, 1.04) }, None);
    egg(h, to, [skull * 1.1, skull, skull], 0.0, head);
    let bill = long * b.bill * 1.5 + skull * 0.4;
    let tip = [to[0] + skull * 0.9 + bill, to[1] - if b.hooked { skull * 0.5 } else { skull * 0.24 }, 0.0];
    let beak = ink(b.beak);
    h.tube([to[0] + skull * 0.8, to[1] - skull * 0.05, 0.0], tip, skull * if b.bill > 0.8 { 0.34 } else { 0.42 }, skull * 0.06, h.by(6, 5, 4), beak, None);
    // The pouch under a pelican's bill.
    if b.bill > 0.9 { h.face(&[[to[0] + skull * 0.7, to[1] - skull * 0.1, 0.0], tip, [to[0] + skull * 1.4, to[1] - skull * 1.7, 0.0]], shade(beak, 1.1), [0.0, 0.0, 1.0]); }
    if b.neck < 0.02 {
        // An owl looks at one: both eyes in a pale face.
        for z in [-1.0f32, 1.0] { let at = [to[0] + skull * 0.94, to[1] + skull * 0.12, z * skull * 0.42]; h.disc(at, skull * 0.46, h.by(9, 7, 5), [1.0, 0.0, z * 0.25], shade(ink(b.belly), 1.06)); if !h.far() { h.disc([at[0] + 0.012, at[1], at[2]], skull * 0.24, 7, [1.0, 0.0, z * 0.25], ink("#e8a52c")); h.disc([at[0] + 0.02, at[1], at[2]], skull * 0.13, 6, [1.0, 0.0, z * 0.25], ink("#1c1a1c")); } }
    } else { eyes(h, [to[0] + skull * 0.45, to[1] + skull * 0.25, skull * 0.86], skull * 0.2); }
    for z in [-1.0f32, 1.0] {
        let top = [0.0, leg + thick * 0.3, z * thick * 0.42];
        let foot = [long * 0.12, 0.0, z * thick * 0.46];
        h.bar(top, [foot[0], 0.01, foot[2]], t * 0.035, ink(b.feet));
        h.face(&[[foot[0] - t * 0.03, 0.012, foot[2]], [foot[0] + t * 0.12, 0.012, foot[2] - t * 0.05], [foot[0] + t * 0.12, 0.012, foot[2] + t * 0.05]], ink(b.feet), UP);
    }
}

fn turtle(h: &mut Hand, long: f32, swims: bool) {
    let (shell, skin) = if swims { (ink("#5f6f45"), ink("#8a9a72")) } else { (ink("#8a6a36"), ink("#a8976a")) };
    let r = long * 0.42;
    let y = if swims { long * 0.05 } else { long * 0.14 };
    let high = if swims { long * 0.2 } else { long * 0.42 };
    let n = h.by(11, 8, 6);
    let ring = |k: f32, up: f32| -> Vec<P> { (0..n).map(|i| { let a = TAU * i as f32 / n as f32; [a.cos() * r * k * 1.14, y + up, a.sin() * r * k * 0.88] }).collect() };
    h.skin(&[ring(0.92, 0.0), ring(1.0, high * 0.18), ring(0.78, high * 0.66), ring(0.36, high * 0.96)], true, |i, j| if (i + j) % 2 == 0 { shell } else { shade(shell, 0.8) });
    h.face(&ring(0.36, high * 0.96), shade(shell, 1.12), UP);
    let head = [long * 0.62, y + high * if swims { 0.36 } else { 0.62 }, 0.0];
    h.tube([r * 0.9, y + high * 0.24, 0.0], head, long * 0.07, long * 0.06, 7, skin, None);
    egg(h, head, [long * 0.1, long * 0.075, long * 0.075], 0.0, skin);
    eyes(h, [head[0] + long * 0.05, head[1] + long * 0.02, long * 0.065], long * 0.014);
    for (x, z) in [(1.0f32, 1.0f32), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
        if swims {
            let long = if x > 0.0 { long * 0.62 } else { long * 0.3 };
            leaf(h, &[[x * r * 0.8, y + 0.05, z * r * 0.5], [x * r * 0.4, y + 0.05, z * r * 0.72], [x * r * 0.5 - long * 0.5, y, z * (r * 0.5 + long)], [x * r * 0.9 - long * 0.2, y, z * (r * 0.5 + long * 0.9)]], skin, UP);
        } else { h.tube([x * r * 0.7, y + high * 0.12, z * r * 0.62], [x * r * 0.86, 0.0, z * r * 0.76], long * 0.065, long * 0.075, 6, skin, None); }
    }
}

fn seal(h: &mut Hand, long: f32, tusks: bool) {
    let coat = if tusks { ink("#9a6a4c") } else { h.one(&[ink("#8d9298"), ink("#a89c88"), ink("#6d7178")], 1) };
    let n = round(h);
    let r = long * if tusks { 0.2 } else { 0.15 };
    // Nose up, breast on the ground, and thinner all the way to the tail.
    let ribs: Vec<Vec<P>> = [(-0.5f32, 0.1f32, 0.12f32), (-0.36, 0.4, 0.32), (-0.05, 0.86, 0.76), (0.2, 1.0, 1.0), (0.36, 0.78, 1.7), (0.46, 0.5, 2.3), (0.52, 0.36, 2.5)].iter().map(|(x, k, y)| (0..n).map(|i| { let a = TAU * i as f32 / n as f32; [x * long, (y * r + a.sin() * r * k).max(0.0), a.cos() * r * k] }).collect()).collect();
    h.skin(&ribs, true, |_, _| coat);
    let head = [long * 0.54, r * 2.52, 0.0];
    egg(h, head, [r * 0.55, r * 0.46, r * 0.46], -0.1, shade(coat, 1.05));
    egg(h, [head[0] + r * 0.45, head[1] - r * 0.12, 0.0], [r * 0.24, r * 0.2, r * 0.26], 0.0, shade(coat, 1.25));
    eyes(h, [head[0] + r * 0.3, head[1] + r * 0.18, r * 0.36], r * 0.08);
    if tusks { for z in [-0.14f32, 0.14] { h.tube([head[0] + r * 0.5, head[1] - r * 0.24, z * r * 1.2], [head[0] + r * 0.36, head[1] - r * 1.3, z * r * 1.5], r * 0.08, r * 0.03, 6, ink("#f2e8d0"), None); } }
    for z in [-1.0f32, 1.0] {
        leaf(h, &[[long * 0.26, r * 0.5, z * r * 0.8], [long * 0.12, r * 0.4, z * r * 0.86], [long * 0.02, 0.02, z * r * 1.9], [long * 0.16, 0.02, z * r * 2.0]], shade(coat, 0.8), UP);
        leaf(h, &[[-long * 0.46, r * 0.2, 0.0], [-long * 0.48, r * 0.1, z * r * 0.1], [-long * 0.62, 0.02, z * r * 0.62], [-long * 0.64, 0.02, z * r * 0.2]], shade(coat, 0.8), UP);
    }
}

fn rhinoceros(h: &mut Hand, low: bool) {
    let hide = ink("#8d8a86");
    egg(h, [-0.1, 1.05, 0.0], [1.35, 0.6, 0.62], 0.04, hide);
    for (x, z) in [(0.62f32, 0.34f32), (0.62, -0.34), (-0.85, 0.34), (-0.85, -0.34)] { h.tube([x, 0.9, z], [x, 0.0, z], 0.24, 0.17, h.by(8, 6, 4), shade(hide, 0.92), None); }
    let y = if low { 0.5 } else { 0.98 };
    h.tube([0.8, 1.16, 0.0], [1.45, y + 0.14, 0.0], 0.44, 0.28, h.by(9, 7, 5), hide, None);
    egg(h, [1.6, y, 0.0], [0.46, 0.26, 0.24], -0.35, shade(hide, 1.04));
    for (x, up, t) in [(1.94f32, 0.02f32, 0.52f32), (1.66, 0.2, 0.26)] { h.tube([x, y + up, 0.0], [x + 0.12, y + up + t, 0.0], 0.1, 0.02, h.by(7, 5, 4), ink("#d9cfb8"), None); }
    for z in [-1.0f32, 1.0] { h.face(&[[1.28, y + 0.36, z * 0.14], [1.2, y + 0.34, z * 0.24], [1.24, y + 0.58, z * 0.22]], shade(hide, 0.8), [1.0, 0.0, 0.0]); }
    eyes(h, [1.62, y + 0.12, 0.22], 0.03);
    h.bar([-1.42, 1.16, 0.0], [-1.56, 0.6, 0.0], 0.06, shade(hide, 0.8));
}

fn anteater(h: &mut Hand) {
    let (coat, dark, pale) = (ink("#6d6058"), ink("#2f2b2c"), ink("#d9cdb8"));
    egg(h, [0.0, 0.5, 0.0], [0.56, 0.23, 0.2], 0.06, coat);
    for (x, z) in [(0.34f32, 0.14f32), (0.34, -0.14), (-0.36, 0.14), (-0.36, -0.14)] { h.tube([x, 0.46, z], [x, 0.0, z], 0.09, 0.07, 6, if x > 0.0 { pale } else { dark }, None); }
    h.tube([0.4, 0.52, 0.0], [0.82, 0.44, 0.0], 0.15, 0.09, 7, coat, None);
    h.tube([0.82, 0.44, 0.0], [1.22, 0.24, 0.0], 0.09, 0.025, 7, shade(coat, 1.15), None);
    for z in [-1.0f32, 1.0] { h.face(&[[0.1, 0.62, z * 0.2], [0.5, 0.38, z * 0.17], [0.44, 0.58, z * 0.17]], dark, [0.0, 0.0, z]); }
    // The tail is a third of it, and falls to the ground like a curtain.
    for z in [-1.0f32, 1.0] { leaf(h, &[[-0.5, 0.62, z * 0.03], [-0.52, 0.36, z * 0.1], [-1.2, 0.04, z * 0.12], [-1.36, 0.3, z * 0.03]], shade(coat, 0.8), [0.0, 0.2, z]); }
    eyes(h, [0.84, 0.48, 0.09], 0.018);
}

fn orangutan(h: &mut Hand) {
    let (coat, face) = (ink("#b5592a"), ink("#6d5048"));
    h.turned([0.0; 3], &[[0.24, 0.0], [0.32, 0.18], [0.28, 0.5], [0.16, 0.72]], round(h), coat);
    egg(h, [0.06, 0.86, 0.0], [0.17, 0.19, 0.17], 0.0, coat);
    h.disc([0.235, 0.84, 0.0], 0.14, h.by(9, 7, 5), [1.0, 0.1, 0.0], face);
    egg(h, [0.22, 0.78, 0.0], [0.08, 0.06, 0.08], 0.0, shade(face, 1.25));
    eyes(h, [0.245, 0.89, 0.05], 0.018);
    for z in [-1.0f32, 1.0] {
        h.bars(&[[0.02, 0.66, z * 0.2], [0.16, 0.36, z * 0.42], [0.34, 0.03, z * 0.36]], 0.12, shade(coat, 0.9));
        h.bars(&[[0.1, 0.16, z * 0.2], [0.42, 0.24, z * 0.22], [0.46, 0.03, z * 0.2]], 0.13, shade(coat, 0.84));
    }
}

fn bat(h: &mut Hand) {
    let (coat, skin) = (ink("#7a4a2c"), ink("#3a3034"));
    egg(h, [0.0, 0.42, 0.0], [0.15, 0.07, 0.07], 0.2, coat);
    egg(h, [0.17, 0.47, 0.0], [0.07, 0.05, 0.05], 0.0, shade(coat, 1.3));
    for z in [-1.0f32, 1.0] {
        h.face(&[[0.16, 0.51, z * 0.02], [0.14, 0.5, z * 0.05], [0.13, 0.57, z * 0.05]], skin, [1.0, 0.0, 0.0]);
        let (arm, wrist, tip) = ([0.09, 0.45, z * 0.06], [0.2, 0.56, z * 0.3], [0.05, 0.5, z * 0.62]);
        leaf(h, &[arm, wrist, [-0.12, 0.44, z * 0.34], [-0.13, 0.4, z * 0.05]], skin, UP);
        leaf(h, &[wrist, tip, [-0.08, 0.45, z * 0.5], [-0.12, 0.44, z * 0.34]], shade(skin, 1.25), UP);
    }
    eyes(h, [0.22, 0.485, 0.035], 0.012);
}

fn platypus(h: &mut Hand) {
    let coat = ink("#5f4632");
    egg(h, [0.0, 0.1, 0.0], [0.21, 0.075, 0.1], 0.0, coat);
    leaf(h, &[[-0.17, 0.11, -0.05], [-0.17, 0.11, 0.05], [-0.36, 0.05, 0.07], [-0.36, 0.05, -0.07]], shade(coat, 0.75), UP);
    egg(h, [0.22, 0.11, 0.0], [0.075, 0.05, 0.06], 0.0, shade(coat, 1.1));
    h.soft([0.33, 0.07, 0.0], [0.14, 0.09, 0.03], 0.01, ink("#4a5058"));
    for (x, z) in [(0.12f32, 1.0f32), (0.12, -1.0), (-0.12, 1.0), (-0.12, -1.0)] { leaf(h, &[[x, 0.06, z * 0.08], [x + 0.05, 0.05, z * 0.08], [x + 0.06, 0.012, z * 0.17], [x - 0.02, 0.012, z * 0.16]], ink("#4a5058"), UP); }
    eyes(h, [0.25, 0.14, 0.045], 0.01);
}

fn squirrel(h: &mut Hand) {
    let (coat, pale) = (ink("#b5572a"), ink("#f0e2cc"));
    egg(h, [0.0, 0.1, 0.0], [0.1, 0.055, 0.055], 0.9, coat);
    egg(h, [0.03, 0.09, 0.0], [0.075, 0.045, 0.045], 0.95, pale);
    egg(h, [0.085, 0.2, 0.0], [0.045, 0.036, 0.034], 0.0, coat);
    for z in [-1.0f32, 1.0] {
        h.face(&[[0.07, 0.225, z * 0.018], [0.06, 0.22, z * 0.034], [0.062, 0.275, z * 0.03]], shade(coat, 0.8), [1.0, 0.0, 0.0]);
        h.bar([0.05, 0.14, z * 0.035], [0.11, 0.13, z * 0.012], 0.02, coat);
        h.block([0.02, 0.0, z * 0.04], [0.1, 0.03, 0.03], coat);
    }
    // As large as the rest of it, and carried like a question mark.
    for (a, b, r0, r1) in [([-0.07, 0.03, 0.0], [-0.13, 0.16, 0.0], 0.03, 0.055), ([-0.13, 0.16, 0.0], [-0.1, 0.27, 0.0], 0.055, 0.05), ([-0.1, 0.27, 0.0], [-0.15, 0.33, 0.0], 0.05, 0.008)] { h.tube(a, b, r0, r1, 7, shade(coat, 1.1), None); }
    eyes(h, [0.105, 0.21, 0.03], 0.008);
}

fn snake(h: &mut Hand) {
    let (skin, dark) = (ink("#b59a6a"), ink("#6d5433"));
    let n = h.by(14, 10, 7);
    let at = |i: usize| { let a = TAU * i as f32 / n as f32 * 1.7; let r = 0.24 - 0.09 * i as f32 / n as f32; [a.cos() * r, 0.045 + 0.055 * i as f32 / n as f32, a.sin() * r] };
    for i in 0..n { h.tube(at(i), at(i + 1), 0.042, 0.042, 6, if i % 2 == 0 { skin } else { dark }, None); }
    let last = at(n);
    h.tube(last, [0.12, 0.26, 0.02], 0.042, 0.032, 6, skin, None);
    egg(h, [0.17, 0.27, 0.02], [0.065, 0.026, 0.038], 0.0, shade(skin, 1.08));
    eyes(h, [0.18, 0.285, 0.04], 0.008);
    // The rattle stands up out of the coil.
    let first = at(0);
    h.bar(first, [first[0] + 0.06, 0.2, first[2] - 0.05], 0.03, ink("#e2cf9f"));
}
