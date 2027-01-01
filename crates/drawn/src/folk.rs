//! People, seen only from close by: in the dress of four ages, with their work about them.
//!
//! A person is a dozen shapes: a coat or a skirt, a head, a hat, two arms and what they hold. The
//! hat says the age, the hands say the work. An odd turn is a woman, and the other bits of it
//! choose cloth and skin.

use crate::hand::*;
use crate::old::Rgba;
use crate::old::colour::{hex, shade};
use kit::{Detail, Mesh, PersonState};

pub(crate) fn make(dress: u8, state: PersonState, turn: u8, detail: Detail) -> Option<Mesh> {
    let mut h = Hand::new(turn, detail);
    figure(&mut h, [0.0; 3], 0.0, dress.min(3), state, turn);
    h.taken(crate::taken::Taking { bare: true, ..crate::taken::Taking::front() })
}

/// What one wears and is.
struct Looks { coat: Rgba, below: Rgba, skin: Rgba, hair: Rgba, hat: Rgba, shoe: Rgba, white: Rgba, skirt: bool, tall: f32, child: bool, dress: u8 }

fn looks(dress: u8, turn: u8, child: bool) -> Looks {
    let t = usize::from(turn) + usize::from(dress) * 3;
    let coats: [[u32; 8]; 4] = [
        [0x7a5a3c, 0x4f5f78, 0x8a4a38, 0x6b6a4a, 0x9a7b52, 0x55483c, 0x3f5d50, 0xa06a4a],
        [0x3b3a40, 0x5a4438, 0x7d6d58, 0x44506a, 0x6e3b3a, 0x57604a, 0x8a7a66, 0x34383a],
        [0x5b6470, 0x9a8564, 0x7a3f3c, 0x4a5a4c, 0xb59a6e, 0x3f4a63, 0x8b8478, 0xa35b48],
        [0xc4553f, 0x3f78a6, 0xe0b04a, 0x4d8a62, 0xeae2d2, 0x46506b, 0xd98a5a, 0x7a5a90],
    ];
    let belows: [[u32; 4]; 4] = [[0xb9a888, 0x8f7f66, 0x6b6558, 0xa39074], [0x4a4640, 0x6a6052, 0x3a3f4c, 0x7a6a56], [0x57524a, 0x7c7464, 0x45495a, 0x8a7f6a], [0x3e5273, 0x2f3340, 0x8a8478, 0x5a6b86]];
    let skins = [0xf0c9a8, 0xe2b38c, 0xc58f66, 0xefc4a2, 0x9a6a47, 0xeabf9c, 0x74492f, 0xdca983];
    let hairs = [0x4a3526, 0x7a5434, 0x2b2422, 0xb98a4c, 0x231d1c, 0x8c8378, 0x1f1a19, 0x5d3a24];
    let hats: [[u32; 4]; 4] = [[0x3a2f28, 0xc9ad6c, 0x4a3a30, 0x2f2b2a], [0x2a2829, 0x5a4a3a, 0x3a3532, 0x6b5a48], [0x5a5248, 0x3f4248, 0x7d6a50, 0x6a3c38], [0xc4553f, 0x2f3340, 0xeae2d2, 0x3f78a6]];
    let d = usize::from(dress);
    let woman = turn % 2 == 1;
    Looks {
        coat: hex(coats[d][t % 8]),
        below: hex(if woman && dress < 2 { coats[d][(t + 3) % 8] } else { belows[d][(t / 2) % 4] }),
        skin: hex(skins[(t * 3) % 8]),
        hair: hex(hairs[(t * 5 + 1) % 8]),
        hat: hex(hats[d][(t / 2) % 4]),
        shoe: hex(if dress == 3 && t % 3 == 0 { 0xe6e0d4 } else { 0x2f2724 }),
        white: hex(0xf2ead8),
        skirt: woman && (dress < 3 || t % 3 == 0),
        tall: (if child { 1.16 } else { 1.7 }) * (if woman { 0.955 } else { 1.0 }) * (0.97 + 0.02 * ((t % 4) as f32)),
        child,
        dress,
    }
}

/// Somebody at a place, looking so far round to the left of the front.
pub(crate) fn figure(h: &mut Hand, at: P, yaw: f32, dress: u8, state: PersonState, turn: u8) {
    let l = looks(dress, turn, state == PersonState::Playing);
    h.within(at, yaw, |h| {
        if h.far() {
            let neck = l.tall * if state == PersonState::Sitting { 0.42 } else { 0.84 };
            h.drum([0.0; 3], if l.skirt { 0.3 } else { 0.2 }, 0.16, neck, 4, l.coat, None);
            h.block([0.0, neck, 0.0], [0.2, 0.2, 0.24], l.hat);
            return;
        }
        body(h, &l, Some(state), turn);
    });
}

/// Somebody who sits with the reins in his hands. The bench hides him below the knee.
pub(crate) fn rider(h: &mut Hand, dress: u8, turn: u8) {
    let l = looks(dress, turn, false);
    if h.far() { return figure(h, [0.0; 3], 0.0, dress, PersonState::Walking, turn); }
    body(h, &l, None, turn);
}

fn limb(h: &mut Hand, p: &[P], r: f32, col: Rgba) {
    for w in p.windows(2) { if h.near() { h.tube(w[0], w[1], r, r * 0.88, 5, col, None); } else { h.bar(w[0], w[1], r * 2.0, col); } }
}

fn body(h: &mut Hand, l: &Looks, does: Option<PersonState>, turn: u8) {
    use PersonState::*;
    let state = does.unwrap_or(Selling);
    let t = l.tall;
    let k = t / 1.7;
    // How far one bends over the work.
    let bend = match state { Hoeing => 0.36, Felling => 0.2, Flailing => 0.16, Digging => 0.42, Reaping => 0.26, Barrow => 0.2, Working => 0.3, Sitting => 0.24, _ => 0.02 };
    let hip = if state == Sitting { 0.1 * k } else { t * 0.5 };
    let up = t * 0.33;
    let (s, c) = (f32::sin(bend), f32::cos(bend));
    // A place on the upper part of the body, by how high above the hip and how far before it.
    let on = |x: f32, y: f32, z: f32| [x * k, hip + y * up * c - z * s, y * up * s + z * c];
    let n = h.by(7, 5, 4);

    // ---- below the waist
    let stride = match state { Walking | Passing | Late | Barrow | Playing | Sowing => 0.24, Digging | Reaping | Hoeing | Felling | Flailing => 0.2, Working => 0.14, Carrying | Buying => 0.16, _ => 0.04 } * k * if turn % 4 < 2 { 1.0 } else { -1.0 };
    if does.is_none() {
        for m in [-1.0f32, 1.0] { limb(h, &[[m * 0.08 * k, hip, 0.0], [m * 0.1 * k, hip - 0.02, 0.38 * k]], 0.085 * k, l.below); limb(h, &[[m * 0.1 * k, hip - 0.02, 0.38 * k], [m * 0.1 * k, hip - 0.42 * k, 0.46 * k]], 0.065 * k, l.below); h.block([m * 0.1 * k, hip - 0.5 * k, 0.5 * k], [0.1 * k, 0.25 * k, 0.09 * k], l.shoe); }
    } else if state == Sitting {
        // On the ground, with the knees drawn up, under a skirt or not.
        for m in [-1.0f32, 1.0] {
            let (knee, foot) = ([m * 0.12 * k, 0.42 * k, 0.34 * k], [m * 0.11 * k, 0.05, 0.56 * k]);
            if !l.skirt { limb(h, &[[m * 0.08 * k, hip, 0.0], knee], 0.08 * k, l.below); limb(h, &[knee, foot], 0.062 * k, if l.dress == 0 { l.white } else { l.below }); }
            h.block([foot[0], 0.0, foot[2] + 0.05 * k], [0.1 * k, 0.25 * k, 0.09 * k], l.shoe);
        }
        if l.skirt { h.skin(&[[-1.0f32, 0.0], [-0.45, 0.42], [0.45, 0.42], [1.0, 0.0]].map(|[x, y]| [-0.12f32, 0.36, 0.6].map(|z| [x * 0.3 * k, (y * (1.0 - (z - 0.3).abs())).max(0.02) * k, z * k]).to_vec()), false, |_, _| l.below); }
    } else if l.skirt {
        let (long, wide) = match l.dress { 0 => (0.03, 0.36), 1 => (0.03, 0.3), 2 => (0.36, 0.24), _ => (0.4, 0.23) };
        if long > 0.1 { for (m, z) in [(-1.0f32, stride), (1.0, -stride)] { limb(h, &[[m * 0.08 * k, 0.05, z], [m * 0.07 * k, hip, 0.0]], 0.055 * k, l.skin); h.block([m * 0.08 * k, 0.0, z + 0.05], [0.09, 0.22, 0.07], l.shoe); } }
        h.turned([0.0, long * k, 0.0], &[[wide * k, 0.0], [wide * 0.8 * k, (hip - long * k) * 0.55], [0.15 * k, hip - long * k + 0.03]], n, l.below);
        // An apron, white or as it was.
        if l.dress < 2 && turn % 4 == 1 { let mid = long * k + (hip - long * k) * 0.55; for (y0, y1, z0, z1, w0, w1) in [(0.14, mid, wide * k * 1.0, wide * k * 0.84, 0.17, 0.15), (mid, hip, wide * k * 0.84, 0.18 * k, 0.15, 0.1)] { h.face(&[[-w0 * k, y0, z0], [w0 * k, y0, z0], [w1 * k, y1, z1], [-w1 * k, y1, z1]], l.white, [0.0, 0.1, 1.0]); } }
    } else {
        for (m, z) in [(-1.0f32, stride), (1.0, -stride)] {
            let knee = [m * 0.095 * k, hip * 0.52, z * 0.55 + 0.05 * k];
            // Stockings below the knee, while breeches were worn.
            let shin = if l.dress == 0 { l.white } else { l.below };
            limb(h, &[[m * 0.1 * k, 0.05, z], knee], 0.062 * k, shin);
            limb(h, &[knee, [m * 0.08 * k, hip, 0.0]], 0.08 * k, l.below);
            h.block([m * 0.1 * k, 0.0, z + 0.05 * k], [0.1 * k, 0.25 * k, 0.09 * k], l.shoe);
        }
    }

    // ---- the coat
    let sides: [[f32; 2]; 3] = [[0.17, 0.12], [0.18, 0.125], [0.205, 0.12]];
    let ring = |i: usize, y: f32| -> Vec<P> { let [w, d] = sides[i]; [[-w, -d * 0.7], [-w * 0.6, -d], [w * 0.6, -d], [w, -d * 0.7], [w, d * 0.7], [w * 0.6, d], [-w * 0.6, d], [-w, d * 0.7]].into_iter().map(|q| on(q[0], y, q[1] * k)).collect() };
    let mut ribs = vec![ring(0, 0.0), ring(1, 0.45), ring(2, 0.92)];
    let neck: Vec<P> = ring(2, 1.0).into_iter().map(|p| { let m = on(0.0, 1.03, 0.0); [m[0] + (p[0] - m[0]) * 0.34, m[1], m[2] + (p[2] - m[2]) * 0.5] }).collect();
    ribs.push(neck);
    // Long tails to the knee, and later to the hip.
    let tail = if does.is_none() || state == Sitting { 0.0 } else { match (l.dress, l.skirt) { (_, true) => 0.0, (0, _) => 0.42, (1, _) if turn % 4 == 0 => 0.44, (2, _) if turn % 4 == 0 => 0.34, _ => 0.05 } };
    if tail > 0.0 { let y = hip - tail * k; ribs.insert(0, ring(0, 0.0).into_iter().map(|p| [p[0] * 1.22, y, p[2] * 1.3 - if tail > 0.2 { 0.02 } else { 0.0 }]).collect()); }
    h.skin(&ribs, true, |_, _| l.coat);
    if h.near() {
        // What is seen of a shirt, and in one of the ages a tie.
        if !l.skirt && !l.child { h.face(&[on(-0.05, 0.98, 0.125 * k), on(0.05, 0.98, 0.125 * k), on(0.0, 0.5, 0.135 * k)], l.white, [0.0, 0.0, 1.0]); if l.dress == 2 { h.face(&[on(-0.015, 0.97, 0.131 * k), on(0.015, 0.97, 0.131 * k), on(0.0, 0.52, 0.142 * k)], hex(0x7a2f33), [0.0, 0.0, 1.0]); } }
        if l.skirt && l.dress < 2 { h.face(&[on(-0.2, 0.96, 0.122 * k), on(0.2, 0.96, 0.122 * k), on(0.0, 0.42, 0.14 * k)], shade(l.hat, 1.6), [0.0, 0.0, 1.0]); }
    }

    // ---- head and hat
    let head = on(0.0, 1.32, 0.03 * k);
    let r = 0.115 * k.max(0.82);
    h.b.ball(h.at(head), crate::taken::units(r), crate::taken::units(r * 1.22), h.by(8, 6, 4), h.by(5, 3, 3), l.skin, 0.0);
    // Hair behind and over it.
    let back = [head[0], head[1] + r * 0.28, head[2] - r * 0.28];
    h.b.ball(h.at(back), crate::taken::units(r * 1.06), crate::taken::units(r * 1.1), h.by(8, 6, 4), h.by(4, 3, 3), l.hair, 0.0);
    let crown = head[1] + r * 0.72;
    let (hx, hz) = (head[0], head[2] - 0.01);
    match (l.dress, l.skirt || turn % 2 == 1) {
        // Three corners, or the round felt of a countryman; a white cap.
        (0, false) => if turn % 4 == 0 {
            let q = |a: f32, w: f32| [hx + a.sin() * w, crown + 0.02, hz + a.cos() * w];
            let tri: Vec<P> = [0.0f32, 2.09, 4.19].into_iter().map(|a| q(a, r * 2.1)).collect();
            for i in 0..3 { let (a, b) = (tri[i], tri[(i + 1) % 3]); h.sheet(&[a, b, [(b[0] + hx) * 0.5, crown + r * 0.95, (b[2] + hz) * 0.5], [(a[0] + hx) * 0.5, crown + r * 0.95, (a[2] + hz) * 0.5]], l.hat, [a[0] + b[0] - 2.0 * hx, 0.3, a[2] + b[2] - 2.0 * hz]); }
            h.dome([hx, crown, hz], r * 1.0, r * 0.95, n, l.hat);
        } else { h.drum([hx, crown, hz], r * 2.0, r * 2.0, 0.02, n, l.hat, Some(l.hat)); h.dome([hx, crown + 0.02, hz], r * 1.05, r * 0.9, n, shade(l.hat, 1.1)); },
        (0, true) => h.dome([hx, crown - r * 0.35, hz - 0.02], r * 1.28, r * 1.15, n, l.white),
        // A tall hat for whoever has money, a cap for the rest; a bonnet.
        (1, false) => if turn % 4 == 0 { h.drum([hx, crown, hz], r * 1.75, r * 1.75, 0.02, n, l.hat, Some(l.hat)); h.drum([hx, crown + 0.02, hz], r * 1.02, r * 1.12, r * 2.0, n, l.hat, Some(shade(l.hat, 1.3))); } else { h.drum([hx, crown - 0.02, hz], r * 1.25, r * 1.1, r * 0.6, n, l.hat, Some(shade(l.hat, 1.15))); h.face(&[[hx - r * 0.8, crown, hz + r * 0.9], [hx + r * 0.8, crown, hz + r * 0.9], [hx + r * 0.6, crown - 0.02, hz + r * 1.8], [hx - r * 0.6, crown - 0.02, hz + r * 1.8]], shade(l.hat, 0.8), [0.0, 1.0, 0.0]); },
        (1, true) => { h.drum([hx, crown - r * 0.2, hz + 0.01], r * 1.7, r * 1.35, r * 0.4, n, l.hat, None); h.dome([hx, crown + r * 0.1, hz - 0.02], r * 1.25, r * 0.9, n, shade(l.hat, 1.15)); }
        (2, false) => { h.drum([hx, crown - 0.01, hz], r * 1.65, r * 1.6, 0.025, n, l.hat, Some(l.hat)); h.drum([hx, crown + 0.01, hz], r * 1.08, r * 0.92, r * 0.95, n, l.hat, Some(shade(l.hat, 0.85))); }
        (2, true) => h.dome([hx, crown - r * 0.7, hz - 0.01], r * 1.3, r * 1.6, n, l.hat),
        // Bare heads, and now and then a cap or a helmet at work.
        (_, _) => if matches!(state, Working | Digging) { h.dome([hx, crown - r * 0.3, hz], r * 1.3, r * 1.15, n, *h.pal.vehicles.warning); } else if turn % 2 == 1 { h.drum([hx, head[1] - r * 1.5, hz - r * 0.6], r * 0.75, r * 0.9, r * 1.6, n, l.hair, None); },
    }

    // ---- arms, and what they hold
    let shoulder = |m: f32| on(m * 0.225, 0.9, 0.0);
    let skin_hand = |h: &mut Hand, p: P| if h.near() { h.block([p[0], p[1] - 0.04, p[2]], [0.07 * k, 0.07 * k, 0.09 * k], l.skin) };
    let arm = |h: &mut Hand, m: f32, elbow: P, hand: P| { limb(h, &[shoulder(m), elbow, hand], 0.052 * k, l.coat); skin_hand(h, hand); };
    let wood = *h.pal.timber.boards;
    let iron = *h.pal.iron.steelwork;
    let straw = *h.pal.thatch.farmhouse;
    let sway = stride * 0.9;
    match state {
        Walking | Passing | Late => {
            for m in [-1.0f32, 1.0] { arm(h, m, [m * 0.27 * k, hip + up * 0.42, -m * sway * 0.5], [m * 0.27 * k, hip - 0.03, -m * sway * 1.1 + 0.05]); }
            if turn % 4 == 2 && l.dress < 3 { h.bar([0.28 * k, hip, 0.12], [0.3 * k, 0.0, 0.3], 0.035, wood); }
            if turn % 4 == 3 { let bag = [-0.3 * k, hip - 0.3, sway + 0.05]; h.soft(bag, [0.12, 0.32, 0.26], 0.03, *h.pal.vehicles.horse); }
            if l.dress == 3 && turn % 4 == 0 { h.soft(on(0.0, 0.2, -0.24 * k), [0.3 * k, 0.17 * k, 0.42 * k], 0.06, hex(0x3f78a6)); }
        }
        Waiting => {
            arm(h, -1.0, [-0.28 * k, hip + up * 0.42, 0.02], [-0.27 * k, hip - 0.04, 0.05]);
            if l.dress == 3 { let q = on(0.12, 0.62, 0.27 * k); arm(h, 1.0, [0.28 * k, hip + up * 0.4, 0.08], q); h.block([q[0], q[1], q[2] + 0.02], [0.07, 0.02, 0.13], hex(0x2f3340)); } else if turn % 4 < 2 {
                // Under an umbrella.
                let q = on(0.18, 0.7, 0.16 * k);
                arm(h, 1.0, [0.3 * k, hip + up * 0.45, 0.06], q);
                h.bar(q, [q[0], t + 0.32, q[2]], 0.03, wood);
                h.turned([q[0], t + 0.08, q[2]], &[[0.62, 0.0], [0.4, 0.17], [0.0, 0.27]], h.by(8, 6, 4), hex(0x2f2c30));
            } else { arm(h, 1.0, [0.28 * k, hip + up * 0.42, 0.02], [0.27 * k, hip - 0.04, 0.05]); }
            h.soft([-0.36 * k, 0.0, 0.12], [0.2, 0.5, 0.38], 0.05, [*h.pal.vehicles.horse, *h.pal.timber.door, *h.pal.vehicles.liveries[1], *h.pal.vehicles.carriage][usize::from(turn / 2) % 4]);
            h.bar([-0.36 * k, 0.4, 0.02], [-0.36 * k, 0.4, 0.22], 0.05, l.shoe);
        }
        Sitting => {
            // The arms round the knees, and a bundle at the side.
            for m in [-1.0f32, 1.0] { arm(h, m, on(m * 0.3, 0.42, 0.14 * k), [m * 0.05 * k, 0.32 * k, 0.45 * k]); }
            h.soft([-0.46 * k, 0.0, 0.1], [0.36, 0.42, 0.3], 0.12, [*h.pal.goods.bales, *h.pal.vehicles.horse, shade(l.coat, 0.8), *h.pal.timber.door][usize::from(turn / 2) % 4]);
        }
        Carrying | Buying => match (turn / 2) % 4 {
            // A sack on the shoulder, a basket on the arm, a box before one, a yoke with two pails.
            0 => { let q = on(0.2, 1.28, -0.02); arm(h, 1.0, [0.36 * k, hip + up * 1.05, 0.12], [0.24 * k, hip + up * 1.45, 0.16]); arm(h, -1.0, [-0.28 * k, hip + up * 0.42, 0.04], [-0.27 * k, hip - 0.03, 0.1]); h.within([q[0], q[1] - 0.12, q[2]], 0.15, |h| h.soft([0.02, 0.0, 0.0], [0.36, 0.86, 0.34], 0.14, *h.pal.goods.bales)); }
            1 => { arm(h, -1.0, [-0.3 * k, hip + up * 0.4, 0.05], on(-0.2, 0.42, 0.24 * k)); arm(h, 1.0, [0.28 * k, hip + up * 0.42, -0.03], [0.27 * k, hip - 0.03, -0.06]); let q = [-0.3 * k, hip - 0.08, 0.24]; h.drum(q, 0.15, 0.21, 0.2, n, straw, Some(*h.pal.foliage.vegetables)); h.bars(&[[q[0], q[1] + 0.2, q[2] - 0.2], [q[0], q[1] + 0.4, q[2]], [q[0], q[1] + 0.2, q[2] + 0.2]], 0.03, straw); if h.near() { for a in 0..4 { let b = a as f32 * 1.6; h.dome([q[0] + b.cos() * 0.09, q[1] + 0.18, q[2] + b.sin() * 0.09], 0.07, 0.09, 5, if a % 2 == 0 { *h.pal.walls.lighthouse_red } else { *h.pal.roofs.tile_orange }); } } }
            2 => { for m in [-1.0f32, 1.0] { arm(h, m, [m * 0.29 * k, hip + up * 0.4, 0.1], [m * 0.2 * k, hip + up * 0.3, 0.32]); } h.soft([0.0, hip + up * 0.2, 0.42], [0.5, 0.36, 0.34], 0.03, wood); }
            _ if l.dress < 2 => { h.bar([-0.62, hip + up * 1.04, 0.0], [0.62, hip + up * 1.04, 0.0], 0.07, wood); for m in [-1.0f32, 1.0] { arm(h, m, [m * 0.36 * k, hip + up * 0.6, 0.12], [m * 0.52, hip + up * 0.72, 0.03]); h.bar([m * 0.58, hip + up * 1.04, 0.0], [m * 0.58, 0.56, 0.0], 0.025, l.shoe); h.drum([m * 0.58, 0.22, 0.0], 0.13, 0.17, 0.3, n, *h.pal.timber.planks, Some(l.white)); } }
            _ => { for m in [-1.0f32, 1.0] { arm(h, m, [m * 0.28 * k, hip + up * 0.42, 0.02], [m * 0.27 * k, hip - 0.04, 0.04]); h.soft([m * 0.31 * k, hip - 0.5, 0.05], [0.14, 0.34, 0.4], 0.03, [*h.pal.walls.limewash, *h.pal.vehicles.liveries_late[2]][usize::from(m > 0.0)]); } }
        },
        Working => {
            // A hammer over a block, or a mason with his trowel at a course of bricks.
            let q = on(0.12, 1.42, 0.2 * k);
            arm(h, 1.0, [0.34 * k, hip + up * 1.1, 0.12], q);
            h.bar(q, [q[0] - 0.05, q[1] + 0.32, q[2] - 0.18], 0.04, wood);
            h.block([q[0] - 0.05, q[1] + 0.28, q[2] - 0.2], [0.09, 0.24, 0.1], iron);
            arm(h, -1.0, [-0.3 * k, hip + up * 0.36, 0.2], [-0.12, hip * 0.86, 0.46]);
            let stuff = [*h.pal.stone.limestone, *h.pal.goods.bricks, *h.pal.timber.planks, *h.pal.iron.plate][usize::from(turn / 2) % 4];
            h.block([0.0, 0.0, 0.62], [0.72, 0.4, 0.62], stuff);
            if h.near() { h.block([-0.12, 0.62, 0.6], [0.3, 0.22, 0.09], shade(stuff, 1.12)); }
        }
        Digging => {
            let (a, b) = (on(0.12, 0.62, 0.34 * k), [0.06, hip * 0.62, 0.62]);
            arm(h, 1.0, on(0.3, 0.55, 0.12 * k), a);
            arm(h, -1.0, on(-0.26, 0.42, 0.22 * k), b);
            let tip = [0.02, 0.08, 0.92];
            h.bar([a[0] + 0.02, a[1] + 0.16, a[2] - 0.12], tip, 0.045, wood);
            h.sheet(&[[tip[0] - 0.12, 0.16, 0.84], [tip[0] + 0.12, 0.16, 0.84], [tip[0] + 0.1, -0.02, 1.12], [tip[0] - 0.1, -0.02, 1.12]], iron, [0.0, 1.0, -0.3]);
            let earth = [*h.pal.ground.yard_earth, *h.pal.ground.spoil_coal, *h.pal.ground.spoil_stone, *h.pal.ground.garden_bed][usize::from(turn / 2) % 4];
            h.turned([0.42, 0.0, 1.1], &[[0.52, 0.0], [0.3, 0.2], [0.0, 0.34]], n, earth);
        }
        Barrow => {
            for m in [-1.0f32, 1.0] { arm(h, m, [m * 0.29 * k, hip + up * 0.35, 0.14], [m * 0.27, hip * 0.86, 0.4]); h.bar([m * 0.27, hip * 0.86, 0.32], [m * 0.13, 0.36, 1.75], 0.05, wood); h.bar([m * 0.24, 0.0, 0.88], [m * 0.24, 0.55, 0.92], 0.045, wood); }
            h.within([0.0, 0.22, 1.82], std::f32::consts::FRAC_PI_2, |h| h.wheel([0.0; 3], 0.22, 0.07, l.shoe, wood));
            // The tray leans outward.
            let (lo, hi) = ([[-0.2f32, 0.86f32], [0.2, 0.86], [0.17, 1.42], [-0.17, 1.42]], [[-0.36f32, 0.74f32], [0.36, 0.74], [0.3, 1.66], [-0.3, 1.66]]);
            for i in 0..4 { let j = (i + 1) % 4; let m = [(lo[i][0] + lo[j][0]) * 0.5, (lo[i][1] + lo[j][1]) * 0.5 - 1.14]; h.sheet(&[[lo[i][0], 0.44, lo[i][1]], [lo[j][0], 0.44, lo[j][1]], [hi[j][0], 0.76, hi[j][1]], [hi[i][0], 0.76, hi[i][1]]], wood, [m[0], -0.1, m[1]]); }
            let load = [*h.pal.ground.yard_earth, *h.pal.goods.bricks, *h.pal.goods.coal, *h.pal.ground.spoil_stone][usize::from(turn / 2) % 4];
            h.turned([0.0, 0.62, 1.16], &[[0.36, 0.0], [0.26, 0.2], [0.0, 0.3]], n, load);
        }
        Reaping => {
            if turn % 2 == 0 {
                // The scythe swings low from the right.
                let (a, b) = (on(0.22, 0.5, 0.3 * k), on(-0.1, 0.12, 0.36 * k));
                arm(h, 1.0, on(0.36, 0.5, 0.1 * k), a);
                arm(h, -1.0, on(-0.3, 0.45, 0.2 * k), b);
                h.bar(on(0.34, 0.86, 0.16 * k), [-0.36, 0.1, 1.02], 0.04, wood);
                h.sheet(&[[-0.36, 0.1, 1.02], [-0.2, 0.09, 1.1], [0.55, 0.07, 1.24], [0.62, 0.07, 1.16]], iron, [0.0, 1.0, 0.0]);
            } else {
                // She rakes, and binds what has been cut.
                for m in [-1.0f32, 1.0] { arm(h, m, on(m * 0.3, 0.45, 0.14 * k), [m * 0.06 + 0.02, hip * (0.9 + 0.16 * m), 0.42 - 0.14 * m]); }
                h.bar(on(0.12, 0.9, 0.16 * k), [-0.05, 0.05, 1.35], 0.04, wood);
                h.bar([-0.42, 0.06, 1.35], [0.32, 0.06, 1.35], 0.06, wood);
            }
            h.turned([0.9, 0.0, 0.55], &[[0.17, 0.0], [0.1, 0.3], [0.24, 0.72], [0.0, 0.76]], n, straw);
            h.turned([1.16, 0.0, 0.3], &[[0.17, 0.0], [0.1, 0.3], [0.22, 0.7], [0.0, 0.74]], n, shade(straw, 0.92));
        }
        Sowing => {
            // One arm round the basket, the other flung out with a handful of seed.
            let q = on(-0.12, 0.3, 0.26 * k);
            arm(h, -1.0, [-0.34 * k, hip + up * 0.45, 0.1], on(-0.3, 0.3, 0.3 * k));
            h.drum([q[0], q[1] - 0.1, q[2]], 0.19, 0.26, 0.2, n, straw, Some(shade(straw, 1.15)));
            h.bar(on(-0.2, 0.95, 0.12), [q[0] - 0.12, q[1] + 0.1, q[2]], 0.03, l.shoe);
            arm(h, 1.0, [0.42 * k, hip + up * 0.85, 0.12], [0.62 * k, hip + up * 1.02, 0.34]);
            if h.near() { for i in 0..5 { let a = 0.2 + 0.28 * i as f32; h.block([0.72 * k + a.sin() * 0.5, hip * (1.1 - 0.12 * i as f32), 0.5 + a.cos() * 0.35], [0.03, 0.03, 0.03], straw); } }
        }
        Hoeing => {
            let (a, b) = (on(0.1, 0.72, 0.3 * k), on(-0.04, 0.3, 0.5 * k));
            arm(h, 1.0, on(0.32, 0.6, 0.1 * k), a);
            arm(h, -1.0, on(-0.28, 0.45, 0.2 * k), b);
            let tip = [-0.06, 0.05, 1.28];
            h.bar([a[0] + 0.03, a[1] + 0.12, a[2] - 0.12], tip, 0.04, wood);
            h.block([tip[0], 0.0, tip[2] - 0.05], [0.2, 0.05, 0.17], iron);
        }
        Flailing => {
            // The staff in both hands over the shoulder, and the club that comes down on the sheaves.
            let (a, b) = (on(0.14, 1.15, 0.26 * k), on(-0.06, 0.85, 0.34 * k));
            arm(h, 1.0, on(0.34, 1.0, 0.14 * k), a);
            arm(h, -1.0, on(-0.32, 0.75, 0.2 * k), b);
            let top = [a[0] + 0.05, a[1] + 0.62, a[2] + 0.42];
            h.bar(b, top, 0.045, wood);
            h.bar(top, [top[0] - 0.08, top[1] - 0.22, top[2] + 0.72], 0.075, wood);
            for (x, z) in [(-0.25f32, 1.35f32), (0.2, 1.5), (0.0, 1.15)] { h.soft([x, 0.0, z], [0.95, 0.42, 0.16], 0.05, straw); }
        }
        Herding => {
            // Leaning on a crook, with the dog at his foot.
            let q = [0.34 * k, hip + up * 0.7, 0.3];
            arm(h, 1.0, [0.34 * k, hip + up * 0.5, 0.06], q);
            arm(h, -1.0, [-0.28 * k, hip + up * 0.42, 0.02], [-0.2 * k, hip + up * 0.1, 0.16]);
            h.bar([q[0], 0.0, q[2] + 0.04], [q[0], t + 0.12, q[2]], 0.04, wood);
            h.bar([q[0], t + 0.12, q[2]], [q[0], t + 0.2, q[2] + 0.16], 0.04, wood);
            let c = [shade(l.shoe, 0.8), *h.pal.vehicles.horse][usize::from(turn / 2) % 2];
            h.soft([-0.62, 0.24, 0.3], [0.2, 0.62, 0.24], 0.07, c);
            h.soft([-0.62, 0.42, 0.68], [0.17, 0.26, 0.19], 0.05, l.white);
            for (x, z) in [(-0.7f32, 0.08f32), (-0.54, 0.08), (-0.7, 0.52), (-0.54, 0.52)] { h.bar([x, 0.0, z], [x, 0.28, z], 0.05, c); }
        }
        Felling => {
            let (a, b) = (on(0.3, 0.75, 0.3 * k), on(0.06, 0.6, 0.38 * k));
            arm(h, 1.0, on(0.36, 0.75, 0.08 * k), a);
            arm(h, -1.0, on(-0.24, 0.6, 0.2 * k), b);
            let head = [-0.3, 0.72, 1.02];
            h.bar([a[0] + 0.12, a[1] + 0.06, a[2] - 0.06], head, 0.045, wood);
            h.block([head[0], head[1] - 0.09, head[2]], [0.07, 0.24, 0.18], iron);
            // The trunk it goes into, and the chips.
            h.drum([-0.45, 0.0, 1.2], 0.24, 0.2, 1.0, h.by(9, 7, 5), *h.pal.timber.headframe, Some(*h.pal.timber.planks));
            if h.near() { for i in 0..4 { let a = i as f32 * 1.7; h.block([-0.4 + a.cos() * 0.4, 0.0, 0.95 + a.sin() * 0.2], [0.12, 0.09, 0.03], *h.pal.timber.planks); } }
        }
        Selling if does.is_none() => {
            for m in [-1.0f32, 1.0] { arm(h, m, [m * 0.28 * k, hip + up * 0.42, 0.12], [m * 0.12 * k, hip + up * 0.34, 0.42 * k]); if h.near() { h.bar([m * 0.12 * k, hip + up * 0.34, 0.42 * k], [m * 0.3, hip - 0.25, 1.5], 0.025, l.shoe); } }
        }
        Selling => {
            for m in [-1.0f32, 1.0] { arm(h, m, [m * 0.32 * k, hip + up * 0.42, 0.12], [m * 0.36, hip + up * 0.34, 0.36]); }
            h.block([0.0, hip + up * 0.16, 0.42], [0.72, 0.36, 0.07], wood);
            let c = [*h.pal.walls.lighthouse_red, *h.pal.foliage.vegetables, straw, *h.pal.walls.limewash][usize::from(turn / 2) % 4];
            for i in 0..h.by(6, 3, 0) { let q = [-0.28 + 0.112 * i as f32 * h.by(1.0, 2.0, 1.0), hip + up * 0.27, 0.36 + 0.12 * (i % 2) as f32]; h.dome(q, 0.075, 0.11, 5, c); }
        }
        Playing => {
            for m in [-1.0f32, 1.0] { arm(h, m, [m * 0.32 * k, hip + up * 0.8, 0.06], [m * 0.5 * k, hip + up * if m > 0.0 { 1.35 } else { 0.7 }, 0.14]); }
            match (l.dress, turn % 4) {
                // A hoop and a stick, a skipping rope, a ball.
                (..2, 0 | 1) => h.within([0.42, 0.0, 0.5], std::f32::consts::FRAC_PI_2, |h| { let (r, n) = (0.42, h.by(14, 9, 6)); for i in 0..n { let (a, b) = (std::f32::consts::TAU * i as f32 / n as f32, std::f32::consts::TAU * (i + 1) as f32 / n as f32); h.bar([a.cos() * r, r + a.sin() * r, 0.0], [b.cos() * r, r + b.sin() * r, 0.0], 0.035, wood); } }),
                (_, 1 | 3) => { let n = h.by(8, 6, 4); for i in 0..n { let p = |i: usize| { let a = std::f32::consts::PI * i as f32 / n as f32; [0.5 * k * a.cos(), hip + up * 0.9 + a.sin() * 0.72, 0.18] }; h.bar(p(i), p(i + 1), 0.03, *h.pal.rail.rope); } }
                _ => { let q = h.at([0.3, 0.13, 0.85]); h.b.ball(q, crate::taken::units(0.13), crate::taken::units(0.13), h.by(8, 6, 4), 4, *h.pal.walls.lighthouse_red, 0.0); }
            }
        }
    }
}
