//! The wild animals (Lexi, 4 December 2026: "Add foxes, moose, and deer"), for the showcase's real
//! places: the viewer's catalogue of living things (`assets/living.toml`) says where each lives
//! and when. Each is a handful of blocks, as plain as the game's horses (the viewer's carts), and
//! a little larger than life beside the trees, as the horses are beside the houses, so that it
//! can be seen among them. Their colours are the look file's `[fauna]`.
//!
//! An animal faces along +x before it is turned, its feet on the site's origin; its legs reach a
//! little under it, so that it stands on a slope.

use glam::{Quat, Vec3};

use crate::colour::{shade, Rgba};
use crate::mesh::MeshBuf;
use crate::palette::Palette;
use crate::site::Site;

/// Which animal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    /// the moose (Alces alces, Sweden's älg): tall on pale legs, dark, with a hump at the
    /// shoulders, a long drooping muzzle and the bell under the throat; the bulls with broad
    /// palmate antlers from spring to the turn of the year
    Moose,
    /// the roe deer (Capreolus capreolus, rådjur): small and slender, red-brown in summer and
    /// grey-brown in winter, with a pale rump; the bucks with short three-tined antlers from
    /// spring to late autumn
    RoeDeer,
    /// the red fox (Vulpes vulpes, rödräv): low, orange, with dark legs, a white chest and a
    /// long brush tipped white
    Fox,
}

impl Form {
    pub const ALL: [Form; 3] = [Form::Moose, Form::RoeDeer, Form::Fox];

    pub fn name(self) -> &'static str {
        match self {
            Form::Moose => "moose",
            Form::RoeDeer => "roe deer",
            Form::Fox => "fox",
        }
    }

    pub fn named(name: &str) -> Option<Form> {
        Form::ALL.into_iter().find(|f| f.name() == name)
    }

    /// About how long a grown one is, nose to tail, at size 1: how far apart a group stands.
    pub fn length(self) -> f32 {
        match self {
            Form::Moose => 0.04,
            Form::RoeDeer => 0.02,
            Form::Fox => 0.018,
        }
    }
}

/// One animal.
#[derive(Clone, Copy, Debug)]
pub struct Animal {
    pub form: Form,
    /// 1 is a grown one; a moose calf is about 0.65
    pub size: f32,
    /// how it is turned about the upright, in radians
    pub turn: f32,
    /// how it holds its head: 0 up and watching, 1 down to graze
    pub head: f32,
    /// its coat: 0 its summer one, 1 its winter one
    pub coat: f32,
    /// a male in the months he carries antlers (the moose's bull, the roe's buck)
    pub antlers: bool,
    /// a number of its own from 0 to 1: how dark its coat is, a little
    pub tint: f32,
}

/// An animal, into `solid`.
pub fn animal(solid: &mut MeshBuf, site: &Site, a: &Animal, pal: &Palette) {
    let mut b = Body { m: solid, at: site.origin, q: Quat::from_rotation_y(-a.turn), s: a.size };
    let f = &pal.fauna;
    let var = |c: Rgba| shade(c, 0.92 + 0.16 * a.tint);
    let mix = |p: Rgba, q: Rgba, t: f32| -> Rgba { std::array::from_fn(|i| p[i] + (q[i] - p[i]) * t) };
    let h = a.head.clamp(0.0, 1.0);
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    match a.form {
        Form::Moose => {
            let coat = var(mix(*f.moose, *f.moose_winter, a.coat));
            let legs = *f.moose_legs;
            for (x, z) in [(0.0105, 0.0035), (0.0105, -0.0035), (-0.0115, 0.0035), (-0.0115, -0.0035)] {
                b.limb(v(x, 0.016, z), v(x, -0.002, z), 0.0026, 0.0026, legs);
            }
            // the body, deeper at the shoulders, and the hump over them
            b.lump(v(-0.0145, 0.0195, 0.0), v(0.0135, 0.021, 0.0), 0.0105, 0.0095, coat);
            b.lump(v(0.004, 0.0245, 0.0), v(0.0135, 0.0262, 0.0), 0.0075, 0.0055, shade(coat, 0.9));
            // the neck and the head, held up or down to the ground
            let neck = v(0.019, 0.0255 - 0.012 * h, 0.0);
            b.limb(v(0.012, 0.0225, 0.0), neck, 0.0052, 0.0062, coat);
            let muzzle = neck + v(0.007, -0.0045 - 0.005 * h, 0.0);
            b.lump(neck - v(0.001, 0.0, 0.0), muzzle, 0.0046, 0.0058, shade(coat, 1.08));
            // the bell under the throat
            b.limb(neck + v(0.0005, -0.002, 0.0), neck + v(0.001, -0.0058, 0.0), 0.0022, 0.0022, shade(coat, 0.85));
            // the ears
            for z in [0.0022, -0.0022] {
                b.tri(neck + v(-0.001, 0.0025, z), neck + v(0.0015, 0.0025, z * 1.2), neck + v(-0.0005, 0.0065, z * 1.9), coat);
            }
            if a.antlers {
                let horn = *f.antler;
                for side in [1.0, -1.0] {
                    // a broad palm out and back from the top of the head, and its tines
                    let root = neck + v(0.0, 0.0028, 0.0022 * side);
                    let tip = root + v(-0.004, 0.0035, 0.0085 * side);
                    let fore = root + v(0.003, 0.0045, 0.0065 * side);
                    b.tri(root, fore, tip, horn);
                    for k in 0..3 {
                        let t = k as f32 / 2.0;
                        let edge = fore + (tip - fore) * t;
                        b.tri(edge, edge + v(-0.0016, 0.0, 0.0), edge + v(-0.0006, 0.0028, 0.0006 * side), horn);
                    }
                }
            }
        }
        Form::RoeDeer => {
            let coat = var(mix(*f.roe_deer, *f.roe_deer_winter, a.coat));
            for (x, z) in [(0.005, 0.0018), (0.005, -0.0018), (-0.0052, 0.0018), (-0.0052, -0.0018)] {
                b.limb(v(x, 0.0085, z), v(x, -0.0015, z), 0.0014, 0.0014, shade(coat, 0.85));
            }
            b.lump(v(-0.0068, 0.0098, 0.0), v(0.0058, 0.0104, 0.0), 0.0046, 0.0046, coat);
            // the pale rump
            b.lump(v(-0.0076, 0.0098, 0.0), v(-0.006, 0.0099, 0.0), 0.0038, 0.0036, *f.roe_rump);
            let neck = v(0.0088, 0.0162 - 0.0098 * h, 0.0);
            b.limb(v(0.0052, 0.0112, 0.0), neck, 0.0022, 0.0026, coat);
            let muzzle = neck + v(0.0038, -0.0016 - 0.0025 * h, 0.0);
            b.lump(neck - v(0.0006, 0.0, 0.0), muzzle, 0.0022, 0.0024, shade(coat, 1.05));
            for z in [0.0012, -0.0012] {
                b.tri(neck + v(-0.0008, 0.001, z), neck + v(0.0006, 0.001, z * 1.3), neck + v(-0.0012, 0.0036, z * 2.4), shade(coat, 0.9));
            }
            if a.antlers {
                let horn = *f.antler;
                for side in [1.0, -1.0] {
                    let root = neck + v(0.0, 0.0012, 0.0009 * side);
                    let top = root + v(-0.0004, 0.0038, 0.0006 * side);
                    b.limb(root, top, 0.0014, 0.0014, horn);
                    b.limb(root + v(0.0, 0.0018, 0.0), root + v(0.0018, 0.0034, 0.0), 0.0014, 0.0014, horn);
                }
            }
        }
        Form::Fox => {
            let coat = var(mix(*f.fox, *f.fox_winter, a.coat));
            let dark = *f.fox_dark;
            for (x, z) in [(0.0032, 0.0013), (0.0032, -0.0013), (-0.0032, 0.0013), (-0.0032, -0.0013)] {
                b.limb(v(x, 0.0042, z), v(x, -0.0012, z), 0.0013, 0.0013, dark);
            }
            b.lump(v(-0.0042, 0.0052, 0.0), v(0.0042, 0.0055, 0.0), 0.0034, 0.0033, coat);
            // the white chest, and the head, with its pointed muzzle
            b.lump(v(0.0034, 0.0044, 0.0), v(0.0048, 0.006, 0.0), 0.0024, 0.002, *f.fox_white);
            let head = v(0.0058, 0.0072 - 0.004 * h, 0.0);
            b.limb(v(0.0036, 0.006, 0.0), head, 0.0028, 0.0026, coat);
            let nose = head + v(0.0032, -0.0008 - 0.0012 * h, 0.0);
            b.lump(head - v(0.0004, 0.0, 0.0), nose, 0.0018, 0.0017, shade(coat, 1.04));
            for z in [0.0009, -0.0009] {
                b.tri(head + v(-0.0012, 0.0011, z), head + v(0.0005, 0.0011, z * 1.4), head + v(-0.0006, 0.0033, z * 1.8), dark);
            }
            // the brush, low and long, tipped white
            let tip = v(-0.0098, 0.0022, 0.0);
            b.limb(v(-0.0038, 0.0053, 0.0), tip, 0.0027, 0.0027, coat);
            b.lump(tip, tip + v(-0.0016, -0.0006, 0.0), 0.002, 0.002, *f.fox_white);
        }
    }
}

/// An animal's body, built in its own frame (+x ahead, +y up) and set on its site.
struct Body<'a> {
    m: &'a mut MeshBuf,
    at: Vec3,
    q: Quat,
    s: f32,
}

impl Body<'_> {
    fn put(&self, p: Vec3) -> Vec3 {
        self.at + self.q * (p * self.s)
    }

    /// A closed block from `from` to `to`, `w` across and `h` deep, its sides upright as far as
    /// its line lets them be.
    fn lump(&mut self, from: Vec3, to: Vec3, w: f32, h: f32, col: Rgba) {
        self.block(from, to, w, h, col, true);
    }

    /// A block open at its ends, which are in the body or in the ground (a leg, a neck): thin
    /// ends would be finer than the scale's grain, and nothing would see them.
    fn limb(&mut self, from: Vec3, to: Vec3, w: f32, h: f32, col: Rgba) {
        self.block(from, to, w, h, col, false);
    }

    fn block(&mut self, from: Vec3, to: Vec3, w: f32, h: f32, col: Rgba, ends: bool) {
        let dir = (to - from).normalize_or_zero();
        let across = if dir.cross(Vec3::Y).length() < 1e-3 { Vec3::Z } else { Vec3::Y.cross(dir).normalize() };
        let up = dir.cross(across).normalize();
        let (a, u) = (across * (w * 0.5), up * (h * 0.5));
        let ring = |c: Vec3| [c + a + u, c - a + u, c - a - u, c + a - u];
        let (r0, r1) = (ring(from), ring(to));
        let mid = (from + to) * 0.5;
        let (at, q, s) = (self.at, self.q, self.s);
        let mut face = |p: [Vec3; 4], toward: Vec3, k: f32| {
            let c = shade(col, k);
            self.m.quad_toward(p.map(|v| at + q * (v * s)), [c; 4], q * toward);
        };
        for i in 0..4 {
            let j = (i + 1) % 4;
            let side = [r0[i], r0[j], r1[j], r1[i]];
            let toward = (side[0] + side[1] + side[2] + side[3]) * 0.25 - mid;
            // lighter on top, darker underneath
            face(side, toward, 0.84 + 0.16 * (toward.normalize_or_zero().y * 0.5 + 0.5));
        }
        if ends {
            face(r0, from - to, 0.9);
            face(r1, to - from, 0.95);
        }
    }

    /// A flat triangle seen from both sides.
    fn tri(&mut self, a: Vec3, b: Vec3, c: Vec3, col: Rgba) {
        let (a, b, c) = (self.put(a), self.put(b), self.put(c));
        self.m.tri(a, b, c, col);
        self.m.tri(a, c, b, shade(col, 0.85));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_animal_stands_on_its_feet_at_its_size_and_turns() {
        let pal = Palette::standard();
        for form in Form::ALL {
            assert_eq!(Form::named(form.name()), Some(form));
            let built = |turn: f32, size: f32| {
                let mut m = MeshBuf::default();
                animal(&mut m, &Site::level(Vec3::ZERO, 0.0), &Animal { form, size, turn, head: 0.0, coat: 0.0, antlers: true, tint: 0.5 }, &pal);
                m
            };
            let m = built(0.0, 1.0);
            assert!(!m.is_empty());
            let lo = m.pos.iter().map(|p| p[1]).fold(f32::MAX, f32::min);
            let hi = m.pos.iter().map(|p| p[1]).fold(f32::MIN, f32::max);
            let long = m.pos.iter().map(|p| p[0]).fold(f32::MIN, f32::max) - m.pos.iter().map(|p| p[0]).fold(f32::MAX, f32::min);
            // the feet a little under the ground, and each its own height and length
            assert!(lo < 0.0 && lo > -0.003, "{form:?}: {lo}");
            let (tall, length) = match form {
                Form::Moose => (0.025..0.04, 0.035..0.05),
                Form::RoeDeer => (0.012..0.022, 0.016..0.025),
                Form::Fox => (0.006..0.011, 0.014..0.022),
            };
            assert!(tall.contains(&hi), "{form:?} stands {hi} high");
            assert!(length.contains(&long), "{form:?} is {long} long");
            // the larger the taller, and turned a quarter it lies along z
            let big = built(0.0, 1.3);
            let hi_big = big.pos.iter().map(|p| p[1]).fold(f32::MIN, f32::max);
            assert!((hi_big / hi - 1.3).abs() < 0.01);
            let turned = built(std::f32::consts::FRAC_PI_2, 1.0);
            let along_z = turned.pos.iter().map(|p| p[2]).fold(f32::MIN, f32::max) - turned.pos.iter().map(|p| p[2]).fold(f32::MAX, f32::min);
            assert!((along_z - long).abs() < 1e-4, "{form:?}: {along_z} against {long}");
        }
        // the moose is the tallest by far, then the deer, then the fox
        let height = |form| {
            let mut m = MeshBuf::default();
            animal(&mut m, &Site::level(Vec3::ZERO, 0.0), &Animal { form, size: 1.0, turn: 0.0, head: 0.0, coat: 0.0, antlers: false, tint: 0.5 }, &pal);
            m.pos.iter().map(|p| p[1]).fold(f32::MIN, f32::max)
        };
        assert!(height(Form::Moose) > 1.6 * height(Form::RoeDeer) && height(Form::RoeDeer) > 1.5 * height(Form::Fox));
    }
}
