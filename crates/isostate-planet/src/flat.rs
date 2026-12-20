//! The flat map: the whole planet laid out by latitude and longitude, in the
//! layer the globe shows, with its rivers, the game's region in white and the
//! region picked in yellow, and the same click (docs/designs/front-door.md, 4).
//! Stella, 17 December 2026: "I don't think there's a flat mode for the
//! planet. I think somehow that got lost when I asked for it"; and on 20
//! December: "planet generator should always be the globe/flat view".
//!
//! Each pixel takes the colour of the globe's nearest point (`Globe::nearest`),
//! so the flat map is the globe's own colours and not a second drawing of
//! them. The ground is shaded by its slope with the light from the north-west,
//! the heights drawn `SHADE` times steeper than they are, as the globe draws
//! them taller (the core true, the view exaggerates). It shows today's land:
//! the plates' film plays on the globe.

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::ui::RelativeCursorPosition;
use isostate_globe::grid::from_lat_lon;
use rayon::prelude::*;

use crate::globe::{self, Globe};
use crate::layers::{self, Layer};
use crate::View;

/// The map's size in pixels: two to one, a pixel about a kilometre at the
/// equator of the game's planet (350 km to its middle).
pub const W: usize = 2048;
pub const H: usize = 1024;
/// How many times steeper the slopes are drawn than they are, for the shading.
pub const SHADE: f32 = 6.0;

/// The flat map's picture on the screen.
#[derive(Component)]
pub(crate) struct FlatMap;

/// The frame the flat map hangs in, the whole window: hidden while the globe is shown.
#[derive(Component)]
pub(crate) struct FlatFrame;

/// The flat map's picture, blank until a planet is drawn on it.
pub(crate) fn blank(images: &mut Assets<Image>) -> Handle<Image> {
    let extent = Extent3d { width: W as u32, height: H as u32, depth_or_array_layers: 1 };
    images.add(Image::new(extent, TextureDimension::D2, vec![0; W * H * 4], TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::default()))
}

/// A pixel's middle, degrees north and east.
pub fn lat_lon_of(px: f64, py: f64) -> (f64, f64) {
    (90.0 - (py + 0.5) / H as f64 * 180.0, -180.0 + (px + 0.5) / W as f64 * 360.0)
}

/// Where a point of the sphere falls on the map, in pixels.
pub fn pixel_of(p: [f64; 3]) -> (f64, f64) {
    let lat = p[2].clamp(-1.0, 1.0).asin().to_degrees();
    let lon = p[1].atan2(p[0]).to_degrees();
    ((lon + 180.0) / 360.0 * W as f64, (90.0 - lat) / 180.0 * H as f64)
}

/// The place a click at `n` lands on, with `n` the pointer's place on the
/// map's picture from its middle (each axis -0.5 to 0.5, as Bevy gives it).
pub fn lat_lon_at(n: Vec2) -> (f64, f64) {
    (90.0 - (n.y as f64 + 0.5).clamp(0.0, 1.0) * 180.0, -180.0 + (n.x as f64 + 0.5).clamp(0.0, 1.0) * 360.0)
}

/// The map of `g` in `layer`, RGBA: the globe's colours, the ground shaded by its slope.
pub fn paint(g: &Globe, layer: Layer) -> Vec<u8> {
    let cols = layers::colours(g, layer);
    // each pixel's point of the globe, read once for its colour and its height
    let at: Vec<usize> = (0..W * H)
        .into_par_iter()
        .map(|i| {
            let (la, lo) = lat_lon_of((i % W) as f64, (i / W) as f64);
            g.nearest(from_lat_lon(la.to_radians(), lo.to_radians()))
        })
        .collect();
    // a pixel's size on the ground, m: east to west it narrows with the latitude
    let ns_m = std::f64::consts::PI * g.radius_km * 1000.0 / H as f64;
    let mut out = vec![0u8; W * H * 4];
    out.par_chunks_mut(W * 4).enumerate().for_each(|(y, row)| {
        let (la, _) = lat_lon_of(0.0, y as f64);
        let ew_m = (ns_m * la.to_radians().cos()).max(ns_m * 0.05);
        let h = |x: usize, y: usize| {
            let v = at[y * W + x];
            if g.water[v] == globe::LAND { g.top_m[v].max(0) as f32 } else { 0.0 }
        };
        for x in 0..W {
            let v = at[y * W + x];
            let c = cols[v];
            let shade = if g.water[v] == globe::LAND {
                let (xw, xe) = ((x + W - 1) % W, (x + 1) % W);
                let (yn, ys) = (y.saturating_sub(1), (y + 1).min(H - 1));
                // the slope towards the light from the north-west: a face that turns to it is lit
                let dx = (h(xe, y) - h(xw, y)) / (2.0 * ew_m as f32);
                let dy = (h(x, ys) - h(x, yn)) / (2.0 * ns_m as f32);
                (1.0 + SHADE * (dx + dy) * -0.5).clamp(0.55, 1.35)
            } else {
                1.0
            };
            let px = &mut row[x * 4..x * 4 + 4];
            for k in 0..3 {
                px[k] = (c[k] as f32 * shade).round().clamp(0.0, 255.0) as u8;
            }
            px[3] = 255;
        }
    });
    out
}

/// A line of `rgb` on the map from `a` to `b`, in pixels, `wide` across; one
/// that would cross the map's edge at the date line is not drawn.
fn line(img: &mut [u8], a: (f64, f64), b: (f64, f64), rgb: [u8; 3], wide: i64) {
    if (a.0 - b.0).abs() > W as f64 / 2.0 {
        return;
    }
    let steps = (a.0 - b.0).abs().max((a.1 - b.1).abs()).ceil().max(1.0) as usize;
    for s in 0..=steps {
        let t = s as f64 / steps as f64;
        let (x, y) = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
        for dy in 0..wide {
            for dx in 0..wide {
                let (px, py) = ((x as i64 + dx - wide / 2).rem_euclid(W as i64) as usize, (y as i64 + dy - wide / 2).clamp(0, H as i64 - 1) as usize);
                let i = (py * W + px) * 4;
                img[i..i + 3].copy_from_slice(&rgb);
            }
        }
    }
}

/// A region's edge on the map.
fn outline(img: &mut [u8], a: &crate::Frame, rgb: [u8; 3]) {
    let pts: Vec<(f64, f64)> = crate::outline(a).into_iter().map(pixel_of).collect();
    for k in 0..pts.len() {
        line(img, pts[k], pts[(k + 1) % pts.len()], rgb, 3);
    }
}

/// What the map was last drawn from: the planet, the layer, the rivers shown,
/// and the region picked.
#[derive(Clone, PartialEq)]
pub(crate) struct Drawn {
    globe: usize,
    layer: Layer,
    rivers: bool,
    picked: Option<(i64, i64)>,
}

/// The flat map shown while it is chosen and the land is today's, and drawn
/// again when what it shows has changed.
#[allow(clippy::type_complexity)]
pub(crate) fn draw(view: Option<Res<View>>, mut images: ResMut<Assets<Image>>, maps: Query<&ImageNode, With<FlatMap>>, mut frames: Query<&mut Node, With<FlatFrame>>, mut drawn: Local<Option<Drawn>>) {
    let Some(view) = view else { return };
    let shown = view.flat && view.at_today();
    for mut n in &mut frames {
        let d = if shown { Display::Flex } else { Display::None };
        if n.display != d {
            n.display = d;
        }
    }
    let Some(g) = view.globe.as_ref().filter(|_| shown) else { return };
    let picked = view.region.as_ref().and_then(|r| r.area.as_ref()).map(|a| ((a.lat.to_degrees() * 1000.0) as i64, (a.lon.to_degrees() * 1000.0) as i64));
    let now = Drawn { globe: std::sync::Arc::as_ptr(g) as usize, layer: view.layer, rivers: view.rivers, picked };
    if drawn.as_ref() == Some(&now) {
        return;
    }
    let mut img = paint(g, view.layer);
    if view.rivers {
        for r in g.rivers.iter().filter(|r| r.q >= crate::RIVER_SHOWN_Q) {
            let t = ((r.q / crate::RIVER_SHOWN_Q).ln() / 5.0).clamp(0.0, 1.0);
            let c = [(120.0 - 90.0 * t) as u8, (170.0 - 90.0 * t) as u8, (225.0 - 40.0 * t) as u8];
            let p = |a: [f32; 3]| pixel_of([a[0] as f64, a[1] as f64, a[2] as f64]);
            line(&mut img, p(r.a), p(r.b), c, 1 + (t > 0.5) as i64);
        }
    }
    if let Some((la, lo)) = g.home {
        outline(&mut img, &crate::region_frame(g, la, lo), [245, 245, 245]);
    }
    if let Some(a) = view.region.as_ref().and_then(|r| r.area.as_ref()) {
        outline(&mut img, a, [255, 200, 40]);
    }
    for node in &maps {
        if let Some(mut image) = images.get_mut(&node.image) {
            image.data = Some(img.clone());
        }
    }
    *drawn = Some(now);
}

/// A click on the flat map picks the region there, as a click on today's globe does.
pub(crate) fn click(view: Option<ResMut<View>>, q: Query<(&Interaction, &RelativeCursorPosition), (Changed<Interaction>, With<FlatMap>)>) {
    let Some(mut view) = view else { return };
    if !view.flat || !view.at_today() {
        return;
    }
    for (i, rel) in &q {
        if *i != Interaction::Pressed {
            continue;
        }
        if let Some(n) = rel.normalized {
            let (la, lo) = lat_lon_at(n);
            crate::pick(&mut view, la, lo);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_place_goes_to_its_pixel_and_back() {
        for (la, lo) in [(0.0, 0.0), (45.0, 90.0), (-30.0, -150.0), (60.0, 179.0)] {
            let (px, py) = pixel_of(from_lat_lon(f64::to_radians(la), f64::to_radians(lo)));
            let (la2, lo2) = lat_lon_of(px - 0.5, py - 0.5);
            assert!((la - la2).abs() < 0.2 && (lo - lo2).abs() < 0.2, "{la},{lo} came back as {la2},{lo2}");
            // the click's own reckoning, from the picture's middle
            let n = Vec2::new((px / W as f64 - 0.5) as f32, (py / H as f64 - 0.5) as f32);
            let (la3, lo3) = lat_lon_at(n);
            assert!((la - la3).abs() < 0.2 && (lo - lo3).abs() < 0.2, "{la},{lo} clicked at {la3},{lo3}");
        }
    }
}
