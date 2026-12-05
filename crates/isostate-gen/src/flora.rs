//! The wild plants of other climates: the rainforest's giants, palms, the
//! savanna's flat-topped acacias, cacti and the low grey shrubs of the
//! deserts, the olive and the cypress of the Mediterranean, spruce, larch and
//! birch of the boreal forest, and the dwarf shrubs of the tundra; and the
//! trees of the Swedish High Coast at Örnsköldsvik, the first real place given
//! its own (Lexi, 4 December 2026): the Scots pine, the aspen, the grey alder,
//! the rowan and the juniper, beside the spruce and the birch. The woods' own
//! broadleaf (`trees::tree`) stands for the temperate forest's oak.
//!
//! Which of them grows where is not decided here: the viewer's catalogue of
//! living things (`isostate-viewer/assets/living.toml`, `living.rs`) reads a
//! place's climate and names a form by its `name` (Lexi, 4 December 2026: a
//! head start on the flora and fauna of the globe, made so it slots into it).
//!
//! The sizes are the woods' trees': a form of size 1 is about as tall as the
//! broadleaf of size 1 (0.11 units) where it is a tree, and as low as the
//! heath's bushes where it is a shrub. Like the woods' trees, a form that
//! sheds its leaves builds its crown into `leaves` and its bare limbs into
//! `bare`, so that the viewer turns it with the seasons; the rest are
//! evergreen. Their colours are the look file's `[flora]`.

use glam::Vec3;

use crate::colour::{shade, Rgba};
use crate::palette::Palette;
use crate::site::Site;
use crate::trees::{limbs, tree, Greenery, Species, Tree};

/// A plant's form: what it is built as.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Form {
    /// the woods' broadleaf, as the temperate forest's oak and beech
    Oak,
    /// the woods' conifer, as the pine of the temperate and boreal forests
    Pine,
    /// a rainforest tree that stands over the canopy, its crown in layers
    RainforestGiant,
    /// a palm: a slim leaning stem and a head of fronds
    Palm,
    /// a flat-topped acacia of the savanna
    Acacia,
    /// a column cactus with two arms
    Cactus,
    /// a low grey bush of the deserts (saltbush, creosote)
    DryShrub,
    /// the olive and the holm oak: a short trunk under a round grey-green crown
    Olive,
    /// a cypress: a tall dark column
    Cypress,
    /// the spruce of the boreal forest: narrow, in tiers
    Spruce,
    /// the larch, a conifer that turns gold and sheds its needles
    Larch,
    /// the birch: a white stem and a light crown, bare in winter
    Birch,
    /// the dwarf willow and birch of the tundra, in low mats
    DwarfShrub,
    /// the Scots pine: a tall bare stem, orange above, under a high flat crown
    ScotsPine,
    /// the aspen: a slim pale stem and a narrow crown high on it, bare in winter
    Aspen,
    /// the grey alder of shores and streams: a few grey stems and a dark round crown
    GreyAlder,
    /// the rowan: a small tree with a light crown and bunches of red berries
    Rowan,
    /// the juniper: a dark upright bush of the dry pine heaths and the shore's rocks
    Juniper,
}

impl Form {
    pub const ALL: [Form; 18] = [
        Form::Oak,
        Form::Pine,
        Form::RainforestGiant,
        Form::Palm,
        Form::Acacia,
        Form::Cactus,
        Form::DryShrub,
        Form::Olive,
        Form::Cypress,
        Form::Spruce,
        Form::Larch,
        Form::Birch,
        Form::DwarfShrub,
        Form::ScotsPine,
        Form::Aspen,
        Form::GreyAlder,
        Form::Rowan,
        Form::Juniper,
    ];

    /// The name the catalogue knows it by.
    pub fn name(self) -> &'static str {
        match self {
            Form::Oak => "oak",
            Form::Pine => "pine",
            Form::RainforestGiant => "rainforest giant",
            Form::Palm => "palm",
            Form::Acacia => "acacia",
            Form::Cactus => "cactus",
            Form::DryShrub => "dry shrub",
            Form::Olive => "olive",
            Form::Cypress => "cypress",
            Form::Spruce => "spruce",
            Form::Larch => "larch",
            Form::Birch => "birch",
            Form::DwarfShrub => "dwarf shrub",
            Form::ScotsPine => "scots pine",
            Form::Aspen => "aspen",
            Form::GreyAlder => "grey alder",
            Form::Rowan => "rowan",
            Form::Juniper => "juniper",
        }
    }

    pub fn named(name: &str) -> Option<Form> {
        Form::ALL.into_iter().find(|f| f.name() == name)
    }

    /// Whether it sheds its leaves in winter (its crown in `leaves`, its limbs in `bare`).
    pub fn sheds(self) -> bool {
        matches!(self, Form::Oak | Form::Larch | Form::Birch | Form::Aspen | Form::GreyAlder | Form::Rowan)
    }
}

/// One plant.
#[derive(Clone, Copy, Debug)]
pub struct Plant {
    pub form: Form,
    /// 1 is the size of the woods' trees, about 0.6 to 1.3 as they stand
    pub size: f32,
    /// a number of its own from 0 to 1: which of its greens, how it leans
    pub tint: f32,
    /// how it is turned about the upright, in radians
    pub turn: f32,
}

/// Build a plant standing at the site's origin.
pub fn plant(green: &mut Greenery, site: &Site, pl: &Plant, pal: &Palette) {
    let (p, s, t) = (site.origin, pl.size, pl.turn);
    let f = &pal.flora;
    // a lean of its own, for what leans
    let (sin, cos) = t.sin_cos();
    let lean = Vec3::new(cos, 0.0, sin);
    let var = |c: Rgba, k: f32| shade(c, 0.9 + 0.2 * ((pl.tint * k).fract()));
    match pl.form {
        Form::Oak => tree(green, site, &Tree { species: Species::Broadleaf, size: s, tint: pl.tint, turn: t }, pal),
        Form::Pine => tree(green, site, &Tree { species: Species::Conifer, size: s, tint: pl.tint, turn: t }, pal),
        Form::RainforestGiant => {
            let b = &mut green.evergreen;
            let crown = var(*f.rainforest, 7.3);
            b.frustum(p, 0.011 * s, 0.006 * s, 0.13 * s, 4, *f.rainforest_bark, None);
            // a lower layer off to one side, and the broad top over it
            b.ball(p + Vec3::Y * 0.092 * s + lean * 0.02 * s, 0.05 * s, 0.024 * s, 6, 3, shade(crown, 0.85), t);
            b.ball(p + Vec3::Y * 0.132 * s, 0.072 * s, 0.03 * s, 7, 3, crown, t + 1.1);
        }
        Form::Palm => {
            let b = &mut green.evergreen;
            // the stem bends as it rises: three lengths, each leaning further
            let pts = [p, p + Vec3::Y * 0.04 * s + lean * 0.006 * s, p + Vec3::Y * 0.078 * s + lean * 0.018 * s, p + Vec3::Y * 0.105 * s + lean * 0.034 * s];
            for w in pts.windows(2) {
                b.beam(w[0], w[1], 0.007 * s, *f.palm_stem);
            }
            let top = pts[3];
            let frond = var(*f.palm, 5.1);
            for i in 0..7 {
                let a = t + i as f32 * std::f32::consts::TAU / 7.0;
                let out = Vec3::new(a.cos(), 0.0, a.sin());
                let side = Vec3::new(-a.sin(), 0.0, a.cos()) * 0.009 * s;
                let mid = top + out * 0.028 * s + Vec3::Y * 0.006 * s;
                let tip = top + out * 0.055 * s - Vec3::Y * 0.022 * s;
                let k = shade(frond, 0.9 + 0.1 * (i % 3) as f32);
                two_sided(b, [top - side * 0.4, mid - side, mid + side, top + side * 0.4], k);
                two_sided_tri(b, [mid - side, tip, mid + side], shade(k, 0.92));
            }
        }
        Form::Acacia => {
            let b = &mut green.evergreen;
            let bark = *f.acacia_bark;
            let fork = p + Vec3::Y * 0.035 * s + lean * 0.006 * s;
            b.beam(p, fork, 0.009 * s, bark);
            // three limbs spread up and out to the flat crown
            for i in 0..3 {
                let a = t + i as f32 * 2.1;
                let to = fork + Vec3::new(a.cos() * 0.035 * s, 0.035 * s, a.sin() * 0.035 * s);
                b.beam(fork, to, 0.005 * s, bark);
            }
            b.ball(p + Vec3::Y * 0.075 * s + lean * 0.006 * s, 0.07 * s, 0.011 * s, 8, 2, var(*f.acacia, 3.7), t);
        }
        Form::Cactus => {
            let b = &mut green.evergreen;
            let c = var(*f.cactus, 2.9);
            b.frustum(p, 0.0065 * s, 0.006 * s, 0.062 * s, 6, c, None);
            b.ball(p + Vec3::Y * 0.062 * s, 0.006 * s, 0.005 * s, 6, 2, c, t);
            // an arm each side, out and up, at heights of their own
            for (k, (h, up)) in [(0.022, 0.024), (0.032, 0.018)].into_iter().enumerate() {
                let a = t + k as f32 * std::f32::consts::PI;
                let out = Vec3::new(a.cos(), 0.0, a.sin());
                let elbow = p + Vec3::Y * h * s + out * 0.016 * s;
                b.beam(p + Vec3::Y * h * s, elbow, 0.008 * s, shade(c, 0.95));
                b.frustum(elbow - Vec3::Y * 0.003 * s, 0.0045 * s, 0.004 * s, up * s, 6, c, None);
                b.ball(elbow + Vec3::Y * (up - 0.003) * s, 0.004 * s, 0.0035 * s, 5, 2, c, t);
            }
        }
        Form::DryShrub => {
            let b = &mut green.evergreen;
            let c = var(*f.dry_shrub, 4.3);
            b.ball(p + Vec3::Y * 0.007 * s, 0.02 * s, 0.009 * s, 5, 2, c, t);
            b.ball(p + Vec3::Y * 0.005 * s + lean * 0.016 * s, 0.012 * s, 0.006 * s, 5, 2, shade(c, 1.08), t + 2.0);
        }
        Form::Olive => {
            let b = &mut green.evergreen;
            b.frustum(p, 0.009 * s, 0.006 * s, 0.034 * s, 4, *f.olive_bark, None);
            b.ball(p + Vec3::Y * 0.048 * s + lean * 0.004 * s, 0.042 * s, 0.026 * s, 6, 3, var(*f.olive, 6.1), t);
        }
        Form::Cypress => {
            let b = &mut green.evergreen;
            b.frustum(p, 0.004 * s, 0.003 * s, 0.012 * s, 3, *pal.foliage.trunk, None);
            b.frustum(p + Vec3::Y * 0.008 * s, 0.013 * s, 0.002 * s, 0.12 * s, 6, var(*f.cypress, 3.3), None);
        }
        Form::Spruce => {
            let b = &mut green.evergreen;
            let c = var(*f.spruce, 4.7);
            b.frustum(p, 0.005 * s, 0.003 * s, 0.03 * s, 3, *pal.foliage.trunk, None);
            for (i, (y, r, h)) in [(0.012, 0.034, 0.055), (0.045, 0.026, 0.05), (0.078, 0.017, 0.048)].into_iter().enumerate() {
                b.frustum(p + Vec3::Y * y * s, r * s, 0.0, h * s, 6, shade(c, 1.0 + 0.06 * i as f32), None);
            }
        }
        Form::Larch => {
            green.evergreen.frustum(p, 0.006 * s, 0.0, 0.11 * s, 3, *f.larch_bark, None);
            green.leaves.frustum(p + Vec3::Y * 0.018 * s, 0.036 * s, 0.0, 0.088 * s, 6, var(*f.larch, 5.9), None);
            limbs(&mut green.bare, p, s * 0.85, t, *f.larch_bark);
        }
        Form::Birch => {
            green.evergreen.frustum(p, 0.0055 * s, 0.0, 0.1 * s, 4, *f.birch_bark, None);
            green.leaves.ball(p + Vec3::Y * 0.07 * s, 0.032 * s, 0.04 * s, 5, 3, var(*f.birch, 6.7), t);
            limbs(&mut green.bare, p, s * 0.8, t, *f.birch_bark);
        }
        Form::DwarfShrub => {
            let b = &mut green.evergreen;
            let c = var(*f.dwarf_shrub, 3.1);
            for i in 0..3 {
                let a = t + i as f32 * 2.2;
                let at = p + Vec3::new(a.cos(), 0.0, a.sin()) * 0.009 * s * i as f32;
                b.ball(at + Vec3::Y * 0.003 * s, 0.011 * s, 0.004 * s, 5, 2, shade(c, 0.92 + 0.08 * i as f32), t);
            }
        }
        Form::ScotsPine => {
            let b = &mut green.evergreen;
            // the stem grey-brown low down and orange where the bark thins, bare to the crown
            b.frustum(p, 0.0065 * s, 0.0045 * s, 0.05 * s, 4, *f.scots_pine_bark, None);
            b.frustum(p + Vec3::Y * 0.05 * s, 0.0045 * s, 0.0025 * s, 0.05 * s, 4, shade(*f.scots_pine_bark, 1.25), None);
            // the crown: flat, uneven clumps on the top third, one leaning off to a side
            let c = var(*f.scots_pine, 5.3);
            let side = Vec3::new(-sin, 0.0, cos);
            b.ball(p + Vec3::Y * 0.102 * s + lean * 0.004 * s, 0.021 * s, 0.0075 * s, 6, 2, c, t);
            b.ball(p + Vec3::Y * 0.09 * s + lean * 0.015 * s + side * 0.005 * s, 0.014 * s, 0.006 * s, 6, 2, shade(c, 0.9), t + 1.3);
            b.ball(p + Vec3::Y * 0.082 * s - lean * 0.011 * s - side * 0.007 * s, 0.011 * s, 0.005 * s, 5, 2, shade(c, 0.95), t + 2.1);
        }
        Form::Aspen => {
            green.evergreen.frustum(p, 0.0048 * s, 0.002 * s, 0.105 * s, 4, *f.aspen_bark, None);
            green.leaves.ball(p + Vec3::Y * 0.08 * s + lean * 0.002 * s, 0.017 * s, 0.03 * s, 6, 3, var(*f.aspen, 4.9), t);
            limbs(&mut green.bare, p, s * 0.85, t, *f.aspen_bark);
        }
        Form::GreyAlder => {
            // two or three stems from one root, each leaning a little out
            let bark = *f.alder_bark;
            let stems = 2 + (pl.tint * 7.0) as usize % 2;
            for i in 0..stems {
                let a = t + i as f32 * std::f32::consts::TAU / stems as f32;
                let out = Vec3::new(a.cos(), 0.0, a.sin());
                green.evergreen.beam(p, p + Vec3::Y * 0.05 * s + out * 0.008 * s, 0.006 * s, bark);
            }
            let c = var(*f.alder, 3.9);
            green.leaves.ball(p + Vec3::Y * 0.056 * s, 0.025 * s, 0.026 * s, 6, 3, c, t);
            green.leaves.ball(p + Vec3::Y * 0.066 * s + lean * 0.011 * s, 0.016 * s, 0.016 * s, 5, 2, shade(c, 1.07), t + 1.7);
            limbs(&mut green.bare, p, s * 0.7, t, bark);
        }
        Form::Rowan => {
            green.evergreen.frustum(p, 0.004 * s, 0.0025 * s, 0.036 * s, 4, *f.rowan_bark, None);
            let crown = p + Vec3::Y * 0.052 * s;
            green.leaves.ball(crown, 0.024 * s, 0.02 * s, 6, 3, var(*f.rowan, 6.3), t);
            // bunches of berries on the crown's outside, which go with its leaves
            for i in 0..5 {
                let a = t + i as f32 * 1.26;
                let up = 0.004 * s * (i % 3) as f32;
                let at = crown + Vec3::new(a.cos() * 0.02 * s, up - 0.004 * s, a.sin() * 0.02 * s);
                green.leaves.ball(at, 0.0045 * s, 0.0035 * s, 4, 2, *f.rowan_berries, t + i as f32);
            }
            limbs(&mut green.bare, p, s * 0.6, t, *f.rowan_bark);
        }
        Form::Juniper => {
            let b = &mut green.evergreen;
            let c = var(*f.juniper, 2.7);
            b.frustum(p, 0.0095 * s, 0.0022 * s, 0.042 * s, 5, c, None);
            b.frustum(p + lean * 0.008 * s, 0.0065 * s, 0.0018 * s, 0.028 * s, 5, shade(c, 1.1), None);
        }
    }
}

/// A flat quad seen from both sides (a palm's frond).
fn two_sided(b: &mut crate::mesh::MeshBuf, q: [Vec3; 4], c: Rgba) {
    b.quad(q[0], q[1], q[2], q[3], c);
    b.quad(q[3], q[2], q[1], q[0], shade(c, 0.85));
}

fn two_sided_tri(b: &mut crate::mesh::MeshBuf, t: [Vec3; 3], c: Rgba) {
    b.tri(t[0], t[1], t[2], c);
    b.tri(t[2], t[1], t[0], shade(c, 0.85));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_form_is_built_sound_and_sheds_only_if_it_should() {
        let pal = Palette::standard();
        for form in Form::ALL {
            assert_eq!(Form::named(form.name()), Some(form));
            let mut g = Greenery::default();
            plant(&mut g, &Site::level(Vec3::ZERO, 0.0), &Plant { form, size: 1.0, tint: 0.4, turn: 0.7 }, &pal);
            assert!(g.parts().into_iter().all(|b| b.is_sound()), "{}", form.name());
            assert!(!g.evergreen.is_empty(), "{} has nothing that stays", form.name());
            assert_eq!(!g.leaves.is_empty(), form.sheds(), "{}: leaves", form.name());
            assert_eq!(!g.bare.is_empty(), form.sheds(), "{}: bare limbs", form.name());
            // trees stand about as tall as the woods' broadleaf, shrubs low
            // (a column sinks a little below its base, so the height is read from the ground up)
            let tall = g.parts().into_iter().filter_map(|b| b.bounds()).fold(0.0f32, |a, (_, h)| a.max(h.y));
            match form {
                Form::DryShrub | Form::DwarfShrub => assert!(tall < 0.03, "{} is {tall} tall", form.name()),
                Form::Cactus => assert!((0.04..0.09).contains(&tall), "{} is {tall} tall", form.name()),
                Form::Juniper => assert!((0.025..0.06).contains(&tall), "{} is {tall} tall", form.name()),
                _ => assert!((0.06..0.2).contains(&tall), "{} is {tall} tall", form.name()),
            }
        }
    }
}
