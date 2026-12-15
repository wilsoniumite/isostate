use glam::Vec3;

use crate::colour::shade;
use crate::kit::Detail;
use crate::mesh::MeshBuf;
use crate::palette::Palette;
use crate::site::Site;

/// A harbour's berth, standing at the waterline and reaching out over the
/// water along the site's front (+z), as the core's ports rule builds them
/// (its docs/rules/ports.md): `kind` 1 is a quay, a stone pier with sheer
/// legs on its end; 2 a dock, a longer pier with a wall along the shore and
/// two iron cranes; 3 a terminal, a long deck with a gantry crane over its
/// side. Bollards along the edge close to; nothing past the pier at a
/// distance but its stone.
pub fn quay(solid: &mut MeshBuf, site: &Site, kind: u8, detail: Detail, pal: &Palette) {
    crate::tally::note("quay", Vec::new);
    let (far, near) = (detail == Detail::Far, detail == Detail::Near);
    let q = site.turn();
    let at = |x: f32, y: f32, z: f32| site.origin + q * Vec3::new(x, y, z);
    let stone = *pal.stone.yard_wall;
    let top = *pal.ground.station_platform;
    let iron = *pal.iron.plate;
    let timber = *pal.timber.headframe;
    // the pier: out over the water, its top a little over the waterline, its foot well under
    let (len, wide) = match kind {
        1 => (0.09, 0.02),
        2 => (0.13, 0.026),
        _ => (0.17, 0.034),
    };
    const H: f32 = 0.008;
    solid.block(at(0.0, 0.0, len * 0.5), wide, len, H, site.yaw, stone, Some(top), 0.03);
    if kind >= 2 {
        // a wall along the shore either side of the pier's root: the dock's quay face
        solid.block(at(0.0, 0.0, 0.004), len * 0.9, 0.008, H, site.yaw, shade(stone, 0.94), Some(top), 0.03);
    }
    if far {
        return;
    }
    match kind {
        1 => {
            // sheer legs on the pier's end
            let foot = len * 0.85;
            let h = 0.026;
            let apex = at(0.0, H + h, foot + 0.006);
            for (dx, dz) in [(-0.006, -0.004), (0.006, -0.004), (0.0, 0.006)] {
                solid.beam(at(dx, H, foot + dz), apex, 0.0016, timber);
            }
            if near {
                solid.beam(apex, apex - Vec3::Y * 0.014, 0.0004, shade(timber, 0.6));
            }
        }
        2 => {
            // two jib cranes along the pier's side
            for f in [0.4, 0.8] {
                let z = len * f;
                let x = wide * 0.3;
                solid.frustum_turned(at(x, H, z), 0.0026, 0.002, 0.024, 6, site.yaw, 0.0, iron, Some(shade(iron, 0.9)));
                solid.beam(at(x, H + 0.022, z), at(x + 0.026, H + 0.03, z), 0.0016, iron);
                if near {
                    solid.beam(at(x + 0.026, H + 0.03, z), at(x + 0.026, H + 0.012, z), 0.0004, shade(iron, 0.6));
                }
            }
        }
        _ => {
            // a gantry over the pier, its boom out over the water at the side
            let z = len * 0.6;
            let (x0, x1, h) = (-wide * 0.4, wide * 0.4, 0.05);
            for x in [x0, x1] {
                for dz in [-0.008, 0.008] {
                    solid.beam(at(x, H, z + dz), at(x, H + h, z + dz), 0.0016, iron);
                }
            }
            solid.beam(at(x0 - 0.004, H + h, z), at(x1 + 0.04, H + h, z), 0.002, iron);
            if near {
                // boxes waiting on the deck
                let boxes = [*pal.goods.coal, shade(iron, 1.2), shade(stone, 0.8)];
                for (i, c) in boxes.iter().enumerate() {
                    solid.block(at(-wide * 0.15, H, len * 0.25 + i as f32 * 0.012), 0.009, 0.004, 0.004, site.yaw + std::f32::consts::FRAC_PI_2, *c, Some(shade(*c, 1.1)), 0.0);
                }
            }
        }
    }
    if near {
        // bollards along the pier's edge
        let n = (len / 0.018) as usize;
        for i in 1..n {
            let z = len * i as f32 / n as f32;
            for x in [-wide * 0.42, wide * 0.42] {
                solid.frustum_turned(at(x, H, z), 0.0011, 0.0011, 0.0022, 5, 0.0, 0.0, shade(iron, 0.7), None);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_kind_is_sound_and_reaches_out_over_the_water() {
        let pal = Palette::standard();
        for kind in 1..=3u8 {
            for detail in [Detail::Far, Detail::Play, Detail::Near] {
                let mut b = MeshBuf::default();
                quay(&mut b, &Site::level(Vec3::ZERO, 0.0), kind, detail, &pal);
                assert!(b.is_sound(), "kind {kind}");
                let (lo, hi) = b.bounds().unwrap();
                assert!(hi.z > 0.06 && lo.z > -0.03, "kind {kind}: {lo} {hi}");
            }
        }
    }
}
