//! The wild animals (Lexi, 4 December 2026: "Add foxes, moose, and deer"; 7 December: "Add otter
//! and capybara", and with "Add Pittsburgh next" its white-tailed deer and raccoon), for the
//! showcase's real places: the viewer's catalogue of living things
//! (`assets/living.toml`) says where each lives and when, and the showcase walks them about.
//! Each is a handful of blocks, as plain as the
//! game's horses (the viewer's carts), and drawn half again as large as a horse is beside the
//! houses (`LARGER`), to be seen among the trees, which are drawn far larger than life. Their
//! colours are the look file's `[fauna]`.
//!
//! An animal faces along +x before it is turned, its feet on the site's origin; its legs reach a
//! little under it, so that it stands on a slope. Its head is built in a frame of its own (`Head`),
//! so that its ears and antlers go down with it when it grazes; its neck ends inside its head and
//! its legs inside its body, so that no open end shows. Its ears are three-sided points standing
//! out of the head, the inside of the ear to the front (Lexi, 4 December: "another pass when it
//! comes to clipping and especially the ears").

use glam::{Quat, Vec3};

use crate::colour::{shade, Rgba};
use crate::mesh::MeshBuf;
use crate::palette::Palette;
use crate::site::Site;

/// How much larger the animals are drawn than the numbers below, which are at the size of the
/// game's horses.
pub const LARGER: f32 = 1.5;

/// Which animal.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Form {
    /// the moose (Alces alces, Sweden's älg): tall on pale legs, dark, with a hump at the
    /// shoulders, a long drooping muzzle and the bell under the throat; the bulls with broad
    /// palmate antlers from spring to the turn of the year
    Moose,
    /// the roe deer (Capreolus capreolus, rådjur): small and slender, red-brown in summer and
    /// grey-brown in winter, with a pale rump and large ears; the bucks with short antlers from
    /// spring to late autumn
    RoeDeer,
    /// the red fox (Vulpes vulpes, rödräv): low, orange, with dark legs and ears, a white chest
    /// and a long brush tipped white
    Fox,
    /// the Eurasian otter (Lutra lutra, utter): long and low on short legs, dark brown with a
    /// pale throat, its broad flat head held up on a thick neck to watch, and a thick tail tapering
    /// to its point; its ears are too small to draw
    Otter,
    /// the capybara (Hydrochoerus hydrochaeris, capivara): a barrel of a body on short legs, higher
    /// at the rump than the shoulders, with no tail, a deep blunt head and small round ears high on
    /// it, red-brown and coarse-coated, its muzzle darker
    Capybara,
    /// the white-tailed deer (Odocoileus virginianus): larger than the roe, tawny in summer and
    /// grey-brown in winter, white at the throat, under the belly and under its long tail, its ears
    /// large; the bucks' antlers sweep out and forward, the tines rising from them
    WhiteTailedDeer,
    /// the raccoon (Procyon lotor): grizzled grey and hunched, higher at the hips, with a black mask
    /// across a pale face, a pointed snout, round white-edged ears and a bushy tail ringed in black
    Raccoon,
}

impl Form {
    pub const ALL: [Form; 7] = [Form::Moose, Form::RoeDeer, Form::Fox, Form::Otter, Form::Capybara, Form::WhiteTailedDeer, Form::Raccoon];

    pub fn name(self) -> &'static str {
        match self {
            Form::Moose => "moose",
            Form::RoeDeer => "roe deer",
            Form::Fox => "fox",
            Form::Otter => "otter",
            Form::Capybara => "capybara",
            Form::WhiteTailedDeer => "white-tailed deer",
            Form::Raccoon => "raccoon",
        }
    }

    /// Whether its males carry antlers (`Animal::antlers`): the moose's bulls and the deer's bucks.
    pub fn antlered(self) -> bool {
        matches!(self, Form::Moose | Form::RoeDeer | Form::WhiteTailedDeer)
    }

    pub fn named(name: &str) -> Option<Form> {
        Form::ALL.into_iter().find(|f| f.name() == name)
    }

    /// About how long a grown one is, nose to tail, as drawn: how far apart a group stands, and
    /// how far it walks in a step.
    pub fn length(self) -> f32 {
        LARGER
            * match self {
                Form::Moose => 0.042,
                Form::RoeDeer => 0.02,
                Form::Fox => 0.021,
                Form::Otter => 0.02,
                Form::Capybara => 0.021,
                Form::WhiteTailedDeer => 0.027,
                Form::Raccoon => 0.016,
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
    /// its coat: 0 its summer one, 1 its winter one (the otter's and the capybara's are the same
    /// the year round)
    pub coat: f32,
    /// a male in the months he carries antlers (the moose's bull, the roe's buck); nothing for an
    /// animal whose males carry none (`Form::antlered`)
    pub antlers: bool,
    /// a number of its own from 0 to 1: how dark its coat is, a little
    pub tint: f32,
    /// where its legs are in a step, -1 to 1: 0 standing square, ±1 the near fore leg and the far
    /// hind leg at their furthest forward (+1) or back (-1), the other two the other way
    pub stride: f32,
}

impl Animal {
    /// A grown one standing, head up, in its summer coat.
    pub fn standing(form: Form) -> Animal {
        Animal { form, size: 1.0, turn: 0.0, head: 0.0, coat: 0.0, antlers: false, tint: 0.5, stride: 0.0 }
    }
}

/// An animal, into `solid`.
pub fn animal(solid: &mut MeshBuf, site: &Site, a: &Animal, pal: &Palette) {
    let mut b = Body { m: solid, at: site.origin, q: Quat::from_rotation_y(-a.turn), s: a.size * LARGER };
    let f = &pal.fauna;
    let var = |c: Rgba| shade(c, 0.92 + 0.16 * a.tint);
    let mix = |p: Rgba, q: Rgba, t: f32| -> Rgba { std::array::from_fn(|i| p[i] + (q[i] - p[i]) * t) };
    let h = a.head.clamp(0.0, 1.0);
    let step = a.stride.clamp(-1.0, 1.0);
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    match a.form {
        Form::Moose => {
            let coat = var(mix(*f.moose, *f.moose_winter, a.coat));
            b.legs([0.0105, -0.0115], 0.0033, 0.017, -0.0015, 0.0026, 0.0035 * step, *f.moose_legs);
            // the body, deeper at the shoulders, and the hump over them
            b.taper(v(-0.0145, 0.0198, 0.0), v(0.0135, 0.0212, 0.0), [0.0095, 0.0088], [0.0105, 0.0098], coat);
            b.taper(v(0.001, 0.0242, 0.0), v(0.012, 0.0262, 0.0), [0.0062, 0.004], [0.0075, 0.0058], shade(coat, 0.92));
            // the head, watching or down to the low browse, on its short thick neck
            let head = Head::between([v(0.0205, 0.0275, 0.0), v(0.0215, 0.0125, 0.0)], [-0.85, -1.4], 0.0105, h);
            b.limb(v(0.009, 0.023, 0.0), head.at(0.4, 0.0, 0.0), 0.005, 0.006, coat);
            b.taper(head.at(-0.08, 0.0, 0.0), head.at(1.0, -0.0006, 0.0), [0.0056, 0.0066], [0.0046, 0.0058], shade(coat, 1.06));
            // the bell under the throat, hanging between the throat's way and the ground's
            let throat = head.at(0.3, -0.0027, 0.0);
            b.lump(throat, throat + (-head.up - Vec3::Y).normalize() * 0.0045, 0.0022, 0.0022, shade(coat, 0.85));
            // the ears: large, out to the sides and back, under the antlers
            for side in [1.0, -1.0] {
                let out = Vec3::Z * side;
                let root = head.at(0.05, 0.0012, 0.0024 * side);
                let toward = (out * 0.75 + head.up * 0.45 - head.dir * 0.3).normalize();
                let facing = (head.dir * 0.6 + out * 0.8).normalize();
                b.ear(root, facing, toward, [0.0026, 0.0016, 0.0046], shade(coat, 1.3), coat);
            }
            if a.antlers {
                let horn = *f.antler;
                for side in [1.0, -1.0] {
                    // a broad palm out and up from the top of the head, and its tines
                    let out = Vec3::Z * side;
                    let root = head.at(0.15, 0.0031, 0.0016 * side);
                    b.limb(root - head.up * 0.0015, root + out * 0.0015 + head.up * 0.0008, 0.0016, 0.0016, horn);
                    let fore = root + out * 0.0055 + head.up * 0.0055 + head.dir * 0.0025;
                    let tip = root + out * 0.0095 + head.up * 0.003 - head.dir * 0.0025;
                    b.tri(root + out * 0.0008, fore, tip, horn);
                    for k in 0..3 {
                        let edge = fore + (tip - fore) * (k as f32 / 2.0);
                        b.tri(edge, edge - head.dir * 0.0016, edge + head.up * 0.0028 + out * 0.0006 - head.dir * 0.0006, horn);
                    }
                }
            }
        }
        Form::RoeDeer => {
            let coat = var(mix(*f.roe_deer, *f.roe_deer_winter, a.coat));
            b.legs([0.005, -0.0052], 0.0017, 0.009, -0.0012, 0.0014, 0.002 * step, shade(coat, 0.85));
            b.taper(v(-0.0068, 0.01, 0.0), v(0.0058, 0.0104, 0.0), [0.0042, 0.0044], [0.0046, 0.0048], coat);
            // the pale rump
            b.lump(v(-0.0077, 0.0101, 0.0), v(-0.006, 0.0102, 0.0), 0.0036, 0.0036, *f.roe_rump);
            // the head high on its slender neck, or down to graze
            let head = Head::between([v(0.0085, 0.0172, 0.0), v(0.0098, 0.0058, 0.0)], [-0.6, -1.4], 0.0046, h);
            b.limb(v(0.0045, 0.0112, 0.0), head.at(0.4, 0.0, 0.0), 0.0021, 0.0025, coat);
            b.taper(head.at(-0.1, 0.0, 0.0), head.at(1.0, -0.0003, 0.0), [0.0026, 0.003], [0.0019, 0.002], shade(coat, 1.05));
            // its large ears, up and out in a V, pale inside
            for side in [1.0, -1.0] {
                let out = Vec3::Z * side;
                let root = head.at(0.08, 0.0006, 0.0009 * side);
                let toward = (Vec3::Y * 0.7 + head.up * 0.3 + out * 0.55 - head.dir * 0.15).normalize();
                b.ear(root, (head.dir + out * 0.4).normalize(), toward, [0.0019, 0.0012, 0.0032], *f.roe_rump, shade(coat, 0.9));
            }
            if a.antlers {
                let horn = *f.antler;
                for side in [1.0, -1.0] {
                    // short antlers between the ears, each with a tine forward
                    let out = Vec3::Z * side;
                    let root = head.at(0.22, 0.0008, 0.0005 * side);
                    let top = root + head.up * 0.0042 + out * 0.0006 - head.dir * 0.0006;
                    b.spike(root, top, [0.0011, 0.0011], horn);
                    let fork = root + (top - root) * 0.5;
                    b.spike(fork, fork + head.dir * 0.0017 + head.up * 0.0011, [0.001, 0.001], horn);
                }
            }
        }
        Form::Fox => {
            let coat = var(mix(*f.fox, *f.fox_winter, a.coat));
            let dark = *f.fox_dark;
            b.legs([0.0032, -0.0032], 0.0012, 0.0045, -0.001, 0.0013, 0.0016 * step, dark);
            b.taper(v(-0.0045, 0.0054, 0.0), v(0.004, 0.0056, 0.0), [0.0032, 0.0031], [0.0034, 0.0034], coat);
            // the white chest
            b.lump(v(0.003, 0.0046, 0.0), v(0.0046, 0.0058, 0.0), 0.0026, 0.0022, *f.fox_white);
            // the head, watching or nosing the ground, and its pointed muzzle
            let head = Head::between([v(0.0056, 0.008, 0.0), v(0.0068, 0.0042, 0.0)], [-0.26, -1.15], 0.0052, h);
            b.limb(v(0.0032, 0.006, 0.0), head.at(0.3, 0.0, 0.0), 0.0022, 0.0022, coat);
            b.taper(head.at(-0.08, 0.0, 0.0), head.at(0.55, -0.0003, 0.0), [0.003, 0.0026], [0.0024, 0.002], coat);
            b.spike(head.at(0.45, -0.0004, 0.0), head.at(1.0, -0.0006, 0.0), [0.0016, 0.0014], shade(coat, 1.04));
            // the ears, upright and pointed, white inside and black behind
            for side in [1.0, -1.0] {
                let out = Vec3::Z * side;
                let root = head.at(0.15, 0.0007, 0.0008 * side);
                let toward = (Vec3::Y * 0.85 + head.up * 0.2 + out * 0.28).normalize();
                b.ear(root, (head.dir + out * 0.25).normalize(), toward, [0.0016, 0.001, 0.0028], *f.fox_white, dark);
            }
            // the brush, low and long, tipped white, in one line
            let (root, tip) = (v(-0.0036, 0.0055, 0.0), v(-0.0093, 0.0027, 0.0));
            let along = (tip - root).normalize();
            b.taper(root, tip, [0.0026, 0.0026], [0.003, 0.003], coat);
            b.taper(tip, tip + along * 0.0022, [0.003, 0.003], [0.0015, 0.0015], *f.fox_white);
        }
        Form::Otter => {
            let coat = var(*f.otter);
            b.legs([0.0026, -0.004], 0.0009, 0.003, -0.001, 0.0014, 0.0012 * step, shade(coat, 0.8));
            // the long low body, thickest at the hips
            b.taper(v(-0.0056, 0.0036, 0.0), v(0.0036, 0.0035, 0.0), [0.0036, 0.0032], [0.0032, 0.003], coat);
            // the broad flat head on its thick neck, held up to watch or down to the water's edge;
            // the neck dark above and pale below, the throat, which goes down with the head
            let head = Head::between([v(0.0052, 0.0066, 0.0), v(0.0058, 0.003, 0.0)], [-0.12, -0.9], 0.0034, h);
            let (from, to) = (v(0.0026, 0.0037, 0.0), head.at(0.3, 0.0, 0.0));
            let along = (to - from).normalize();
            let over = Vec3::new(-along.y, along.x, 0.0);
            b.limb(from + over * 0.0005, to + over * 0.0005, 0.0026, 0.0016, coat);
            b.limb(from - over * 0.0007, head.at(0.3, -0.0005, 0.0), 0.0022, 0.0013, *f.otter_pale);
            b.taper(head.at(-0.1, 0.0, 0.0), head.at(1.0, -0.0002, 0.0), [0.003, 0.0024], [0.0022, 0.0016], shade(coat, 1.05));
            // the thick tail, low, tapering to its point; its root is in the body
            let (root, end) = (v(-0.0048, 0.0036, 0.0), v(-0.009, 0.0016, 0.0));
            b.block(root, end, [0.0026, 0.0022], [0.0018, 0.0016], coat, false);
            b.spike(end, end + (end - root).normalize() * 0.0026, [0.0018, 0.0016], coat);
        }
        Form::Capybara => {
            let coat = var(*f.capybara);
            b.legs([0.0042, -0.005], 0.0016, 0.0058, -0.0012, 0.0018, 0.0018 * step, shade(coat, 0.8));
            // the barrel of a body, higher at the rump than at the shoulders, rounded down behind
            // where there is no tail
            b.taper(v(-0.0076, 0.0071, 0.0), v(0.0052, 0.0064, 0.0), [0.0056, 0.005], [0.005, 0.0044], coat);
            b.lump(v(-0.0088, 0.0066, 0.0), v(-0.007, 0.0069, 0.0), 0.0044, 0.004, coat);
            // the deep blunt head on its short thick neck, held up or down to graze, its muzzle darker
            let head = Head::between([v(0.0066, 0.01, 0.0), v(0.0074, 0.0062, 0.0)], [-0.5, -1.2], 0.0062, h);
            b.limb(v(0.0036, 0.0072, 0.0), head.at(0.3, -0.0004, 0.0), 0.0042, 0.0044, coat);
            b.taper(head.at(-0.05, 0.0, 0.0), head.at(0.7, -0.0002, 0.0), [0.0036, 0.0042], [0.0031, 0.0036], coat);
            b.taper(head.at(0.65, -0.0002, 0.0), head.at(1.0, -0.0004, 0.0), [0.0031, 0.0036], [0.0028, 0.0032], var(*f.capybara_muzzle));
            // the small round ears high at the back of the head
            for side in [1.0, -1.0] {
                let out = Vec3::Z * side;
                let root = head.at(0.1, 0.0016, 0.0013 * side);
                let toward = (head.up * 0.7 + out * 0.5 - head.dir * 0.3).normalize();
                b.ear(root, (head.dir + out * 0.5).normalize(), toward, [0.0018, 0.0014, 0.0018], shade(coat, 0.75), shade(coat, 0.9));
            }
        }
        Form::WhiteTailedDeer => {
            let coat = var(mix(*f.white_tailed_deer, *f.white_tailed_deer_winter, a.coat));
            let white = *f.white_tail;
            b.legs([0.0066, -0.0068], 0.0022, 0.0118, -0.0012, 0.0018, 0.0026 * step, shade(coat, 0.85));
            b.taper(v(-0.009, 0.0132, 0.0), v(0.0076, 0.0137, 0.0), [0.0054, 0.0057], [0.0058, 0.0062], coat);
            // the white of its belly, under the body
            b.lump(v(-0.0056, 0.0106, 0.0), v(0.0042, 0.0109, 0.0), 0.0046, 0.0018, white);
            // the long tail hanging down behind, and the white under it
            b.lump(v(-0.0096, 0.0128, 0.0), v(-0.0078, 0.013, 0.0), 0.0036, 0.0026, white);
            b.taper(v(-0.0086, 0.015, 0.0), v(-0.0112, 0.0122, 0.0), [0.0025, 0.0018], [0.0022, 0.0018], coat);
            // the head high on its neck, or down to graze, and the white of its throat under it
            let head = Head::between([v(0.011, 0.0225, 0.0), v(0.0128, 0.0076, 0.0)], [-0.6, -1.4], 0.0062, h);
            b.limb(v(0.0058, 0.0146, 0.0), head.at(0.4, 0.0, 0.0), 0.0027, 0.0032, coat);
            b.taper(head.at(-0.1, 0.0, 0.0), head.at(1.0, -0.0004, 0.0), [0.0033, 0.0038], [0.0024, 0.0025], shade(coat, 1.04));
            b.lump(head.at(0.06, -0.0016, 0.0), head.at(0.42, -0.0017, 0.0), 0.0024, 0.002, white);
            // its large ears, out to the sides and up, white inside
            for side in [1.0, -1.0] {
                let out = Vec3::Z * side;
                let root = head.at(0.08, 0.0008, 0.0012 * side);
                let toward = (Vec3::Y * 0.55 + head.up * 0.25 + out * 0.75 - head.dir * 0.15).normalize();
                b.ear(root, (head.dir + out * 0.4).normalize(), toward, [0.0025, 0.0015, 0.0042], white, shade(coat, 0.9));
            }
            if a.antlers {
                let horn = *f.antler;
                for side in [1.0, -1.0] {
                    // each beam out, back and up from the top of the head, and then forward over
                    // the face; its tines rise from it, and a short brow tine low on it
                    let out = Vec3::Z * side;
                    let root = head.at(0.2, 0.001, 0.0007 * side);
                    let bend = root + out * 0.0032 + head.up * 0.0034 - head.dir * 0.0016;
                    let tip = bend + head.dir * 0.0048 + out * 0.0004 + head.up * 0.0012;
                    b.limb(root - head.up * 0.0006, bend, 0.0012, 0.0012, horn);
                    b.spike(bend, tip, [0.0011, 0.0011], horn);
                    for k in [0.3, 0.65] {
                        let at = bend + (tip - bend) * k;
                        b.spike(at, at + head.up * 0.0032 + out * 0.0002 - head.dir * 0.0004, [0.0011, 0.0011], horn);
                    }
                    let brow = root + (bend - root) * 0.35;
                    b.spike(brow, brow + head.up * 0.0022 + head.dir * 0.0006, [0.001, 0.001], horn);
                }
            }
        }
        Form::Raccoon => {
            let coat = var(*f.raccoon);
            let (dark, pale) = (*f.raccoon_mask, *f.raccoon_pale);
            b.legs([0.0024, -0.0026], 0.0011, 0.0038, -0.001, 0.0012, 0.0013 * step, shade(coat, 0.7));
            // the hunched body, higher at the hips than the shoulders, rounded over the hips
            b.taper(v(-0.0034, 0.0052, 0.0), v(0.0024, 0.0042, 0.0), [0.0036, 0.0034], [0.0031, 0.003], coat);
            b.lump(v(-0.003, 0.0056, 0.0), v(-0.0005, 0.0055, 0.0), 0.0034, 0.003, coat);
            // the pale face, the black mask across its eyes, and the pointed snout, watching or
            // nosing the ground
            let head = Head::between([v(0.0036, 0.0058, 0.0), v(0.0044, 0.0034, 0.0)], [-0.3, -1.1], 0.0042, h);
            b.limb(v(0.0018, 0.0045, 0.0), head.at(0.3, 0.0, 0.0), 0.0024, 0.0024, coat);
            b.taper(head.at(-0.08, 0.0, 0.0), head.at(0.5, -0.0002, 0.0), [0.0032, 0.0028], [0.0026, 0.0022], pale);
            b.taper(head.at(0.2, 0.0002, 0.0), head.at(0.52, 0.0, 0.0), [0.0035, 0.0018], [0.0029, 0.0016], dark);
            b.spike(head.at(0.45, -0.0003, 0.0), head.at(1.0, -0.0005, 0.0), [0.0014, 0.0012], pale);
            // the round ears, edged white
            for side in [1.0, -1.0] {
                let out = Vec3::Z * side;
                let root = head.at(0.12, 0.001, 0.001 * side);
                let toward = (Vec3::Y * 0.75 + head.up * 0.2 + out * 0.4).normalize();
                b.ear(root, (head.dir + out * 0.3).normalize(), toward, [0.0016, 0.001, 0.0016], pale, shade(coat, 0.8));
            }
            // the bushy tail, out behind and a little down, ringed in black to its black tip
            let (root, tip) = (v(-0.003, 0.0052, 0.0), v(-0.0084, 0.0032, 0.0));
            for (k, ring) in [coat, dark, coat, dark, dark].into_iter().enumerate() {
                let (from, to) = (root.lerp(tip, k as f32 / 5.0), root.lerp(tip, (k + 1) as f32 / 5.0));
                let w = 0.0029 - 0.00015 * k as f32;
                b.taper(from, to, [w, w], [w - 0.00015, w - 0.00015], ring);
            }
        }
    }
}

/// An animal's head: where it joins the neck at the top (the poll), the way its muzzle points
/// and the way the top of its head faces, both upright across the animal, and how long it is.
struct Head {
    poll: Vec3,
    dir: Vec3,
    up: Vec3,
    len: f32,
}

impl Head {
    /// The head held between its watching pose and its grazing one (`h` 0 to 1): each a poll and
    /// the angle its muzzle points below the level (radians, down negative).
    fn between(poll: [Vec3; 2], angle: [f32; 2], len: f32, h: f32) -> Head {
        let a = angle[0] + (angle[1] - angle[0]) * h;
        Head { poll: poll[0].lerp(poll[1], h), dir: Vec3::new(a.cos(), a.sin(), 0.0), up: Vec3::new(-a.sin(), a.cos(), 0.0), len }
    }

    /// A point of the head: `along` its length (0 the poll, 1 the muzzle's tip), `up` above its
    /// line and `across` to the side.
    fn at(&self, along: f32, up: f32, across: f32) -> Vec3 {
        self.poll + self.dir * (along * self.len) + self.up * up + Vec3::Z * across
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

    /// The four legs, from inside the body (`top`) to a little under the ground (`foot`), fore and
    /// hind at `x`, `track` out to each side; the near fore and the far hind `swing` forward at the
    /// foot, the others as far back.
    #[allow(clippy::too_many_arguments)]
    fn legs(&mut self, x: [f32; 2], track: f32, top: f32, foot: f32, w: f32, swing: f32, col: Rgba) {
        for (lx, z, sign) in [(x[0], track, 1.0), (x[0], -track, -1.0), (x[1], track, -1.0), (x[1], -track, 1.0)] {
            self.limb(Vec3::new(lx, top, z), Vec3::new(lx + swing * sign, foot, z), w, w, col);
        }
    }

    /// A closed block from `from` to `to`, `w` across and `h` deep, its sides upright as far as
    /// its line lets them be.
    fn lump(&mut self, from: Vec3, to: Vec3, w: f32, h: f32, col: Rgba) {
        self.block(from, to, [w, h], [w, h], col, true);
    }

    /// A closed block that narrows or widens from one end to the other: `[across, deep]` at each.
    fn taper(&mut self, from: Vec3, to: Vec3, a: [f32; 2], b: [f32; 2], col: Rgba) {
        self.block(from, to, a, b, col, true);
    }

    /// A block open at its ends, which are in the body or in the ground (a leg, a neck): thin
    /// ends would be finer than the scale's grain, and nothing would see them.
    fn limb(&mut self, from: Vec3, to: Vec3, w: f32, h: f32, col: Rgba) {
        self.block(from, to, [w, h], [w, h], col, false);
    }

    fn block(&mut self, from: Vec3, to: Vec3, a: [f32; 2], b: [f32; 2], col: Rgba, ends: bool) {
        let (across, up) = frame(to - from);
        let ring = |c: Vec3, [w, h]: [f32; 2]| {
            let (x, u) = (across * (w * 0.5), up * (h * 0.5));
            [c + x + u, c - x + u, c - x - u, c + x - u]
        };
        let (r0, r1) = (ring(from, a), ring(to, b));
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

    /// A point on a foot of `[across, deep]` (in the body or the head, unseen) at `from`, to `to`:
    /// an antler's tine, a fox's muzzle.
    fn spike(&mut self, from: Vec3, to: Vec3, [w, h]: [f32; 2], col: Rgba) {
        let (across, up) = frame(to - from);
        let (x, u) = (across * (w * 0.5), up * (h * 0.5));
        let ring = [from + x + u, from - x + u, from - x - u, from + x - u];
        let inside = (from * 3.0 + to) * 0.25;
        for i in 0..4 {
            let p = [ring[i], ring[(i + 1) % 4], to];
            let toward = (p[0] + p[1] + p[2]) / 3.0 - inside;
            let k = 0.86 + 0.14 * (toward.normalize_or_zero().y * 0.5 + 0.5);
            self.tri_toward(p, toward, shade(col, k));
        }
    }

    /// An ear: a three-sided point standing out of the head from `root`, `[wide, deep, long]`: its
    /// foot `wide` across and `deep` front to back, reaching `long` along `toward`. Its front, the
    /// inside of the ear (`inner`), faces `facing`; its back (`back`) is two faces meeting in a
    /// ridge. Its foot is in the head.
    fn ear(&mut self, root: Vec3, facing: Vec3, toward: Vec3, [wide, deep, long]: [f32; 3], inner: Rgba, back: Rgba) {
        let across = toward.cross(facing).normalize_or_zero();
        let (l, r) = (root + across * (wide * 0.5), root - across * (wide * 0.5));
        let behind = root - facing * deep;
        let tip = root + toward * long;
        let inside = (l + r + behind + tip) * 0.25;
        for (p, col) in [([l, r, tip], inner), ([r, behind, tip], back), ([behind, l, tip], shade(back, 0.92))] {
            let toward = (p[0] + p[1] + p[2]) / 3.0 - inside;
            self.tri_toward(p, toward, col);
        }
    }

    fn tri_toward(&mut self, p: [Vec3; 3], toward: Vec3, col: Rgba) {
        let p = p.map(|v| self.put(v));
        self.m.tri_toward(p, [col; 3], self.q * toward);
    }

    /// A flat triangle seen from both sides.
    fn tri(&mut self, a: Vec3, b: Vec3, c: Vec3, col: Rgba) {
        let (a, b, c) = (self.put(a), self.put(b), self.put(c));
        self.m.tri(a, b, c, col);
        self.m.tri(a, c, b, shade(col, 0.85));
    }
}

/// Two ways square to a line: across it, level where the line lets it be, and up from it.
fn frame(line: Vec3) -> (Vec3, Vec3) {
    let dir = line.normalize_or_zero();
    let across = if dir.cross(Vec3::Y).length() < 1e-3 { Vec3::Z } else { Vec3::Y.cross(dir).normalize() };
    (across, dir.cross(across).normalize())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn built(a: Animal) -> MeshBuf {
        let mut m = MeshBuf::default();
        animal(&mut m, &Site::level(Vec3::ZERO, 0.0), &a, &Palette::standard());
        m
    }

    fn span(m: &MeshBuf, axis: usize) -> (f32, f32) {
        (m.pos.iter().map(|p| p[axis]).fold(f32::MAX, f32::min), m.pos.iter().map(|p| p[axis]).fold(f32::MIN, f32::max))
    }

    #[test]
    fn each_animal_stands_on_its_feet_at_its_size_and_turns() {
        for form in Form::ALL {
            assert_eq!(Form::named(form.name()), Some(form));
            let at = |turn: f32, size: f32| built(Animal { size, turn, antlers: true, ..Animal::standing(form) });
            let m = at(0.0, 1.0);
            assert!(!m.is_empty());
            let (lo, hi) = span(&m, 1);
            let (back, front) = span(&m, 0);
            let long = front - back;
            // the feet a little under the ground, and each its own height and length
            assert!(lo < 0.0 && lo > -0.004, "{form:?}: {lo}");
            let (tall, length) = match form {
                Form::Moose => (0.04..0.06, 0.055..0.07),
                Form::RoeDeer => (0.02..0.033, 0.025..0.038),
                Form::Fox => (0.009..0.017, 0.028..0.038),
                Form::Otter => (0.009..0.014, 0.026..0.034),
                Form::Capybara => (0.016..0.022, 0.028..0.037),
                Form::WhiteTailedDeer => (0.036..0.048, 0.038..0.05),
                Form::Raccoon => (0.009..0.015, 0.02..0.028),
            };
            assert!(tall.contains(&hi), "{form:?} stands {hi} high");
            assert!(length.contains(&long), "{form:?} is {long} long");
            assert!((form.length() / long - 1.0).abs() < 0.25, "{form:?}: {} said, {long} drawn", form.length());
            // the larger the taller, and turned a quarter it lies along z
            let hi_big = span(&at(0.0, 1.3), 1).1;
            assert!((hi_big / hi - 1.3).abs() < 0.01);
            let (z0, z1) = span(&at(std::f32::consts::FRAC_PI_2, 1.0), 2);
            assert!((z1 - z0 - long).abs() < 1e-4, "{form:?}: {} against {long}", z1 - z0);
        }
        // the moose is the tallest by far (twice the roe deer at the shoulder, if not at the tips
        // of their ears), then the deer, then the capybara and the fox (the capybara the higher at
        // the back, the fox by its ears), and lowest of all the otter, its head up
        let height = |form| span(&built(Animal::standing(form)), 1).1;
        assert!(height(Form::Moose) > 1.4 * height(Form::RoeDeer) && height(Form::RoeDeer) > 1.5 * height(Form::Fox));
        assert!(height(Form::RoeDeer) > 1.5 * height(Form::Capybara) && height(Form::Capybara) > height(Form::Fox));
        assert!(height(Form::Fox) > 1.3 * height(Form::Otter));
        // the white-tailed deer a good deal taller than the roe and lower than the moose; the
        // raccoon, hunched, lower than the fox
        assert!(height(Form::WhiteTailedDeer) > 1.2 * height(Form::RoeDeer) && height(Form::Moose) > 1.1 * height(Form::WhiteTailedDeer));
        assert!(height(Form::Fox) > 1.2 * height(Form::Raccoon));
        // only the deer carry antlers
        assert_eq!(Form::ALL.into_iter().filter(|f| f.antlered()).collect::<Vec<_>>(), [Form::Moose, Form::RoeDeer, Form::WhiteTailedDeer]);
    }

    #[test]
    fn grazing_brings_the_head_and_its_ears_down_and_a_step_moves_the_feet() {
        for form in Form::ALL {
            let up = built(Animal { antlers: true, ..Animal::standing(form) });
            let down = built(Animal { head: 1.0, antlers: true, ..Animal::standing(form) });
            // as many faces either way: the ears and the antlers go down with the head
            assert_eq!(up.pos.len(), down.pos.len(), "{form:?}");
            // the highest point ahead of the shoulders comes down
            let top = |m: &MeshBuf| m.pos.iter().filter(|p| p[0] > 0.4 * span(m, 0).1).map(|p| p[1]).fold(f32::MIN, f32::max);
            assert!(top(&down) < 0.75 * top(&up), "{form:?}: {} grazing, {} watching", top(&down), top(&up));
            // a step reaches further fore and aft at the feet, and changes nothing above the legs
            let feet = |m: &MeshBuf| {
                let low: Vec<f32> = m.pos.iter().filter(|p| p[1] < 0.0).map(|p| p[0]).collect();
                low.iter().copied().fold(f32::MIN, f32::max) - low.iter().copied().fold(f32::MAX, f32::min)
            };
            let stepping = built(Animal { stride: 1.0, antlers: true, ..Animal::standing(form) });
            assert!(feet(&stepping) > feet(&up) + 0.002, "{form:?}");
            assert_eq!(span(&stepping, 1).1, span(&up, 1).1, "{form:?}");
        }
    }
}
