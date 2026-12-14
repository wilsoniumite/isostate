//! Pictures of the planet, with no picture crate: an RGB image, a PNG writer
//! (stored blocks, as the core's island sheet writes them), a map of the whole
//! planet in latitude and longitude, the globe as a ball, and a small font for
//! the labels on the sheets.

use rayon::prelude::*;

use crate::m;
use crate::grid::{Grid, V3, cross, dot, from_lat_lon, unit};
use crate::climate::Climate;
use crate::plates::{Boundary, Kind, Planet};

#[derive(Clone)]
pub struct Image {
    pub w: usize,
    pub h: usize,
    pub rgb: Vec<u8>,
}

impl Image {
    pub fn new(w: usize, h: usize, fill: [u8; 3]) -> Image {
        let mut rgb = Vec::with_capacity(w * h * 3);
        for _ in 0..w * h {
            rgb.extend_from_slice(&fill);
        }
        Image { w, h, rgb }
    }

    pub fn set(&mut self, x: usize, y: usize, c: [u8; 3]) {
        if x < self.w && y < self.h {
            let i = (y * self.w + x) * 3;
            self.rgb[i..i + 3].copy_from_slice(&c);
        }
    }

    pub fn get(&self, x: usize, y: usize) -> [u8; 3] {
        let i = (y * self.w + x) * 3;
        [self.rgb[i], self.rgb[i + 1], self.rgb[i + 2]]
    }

    /// Another image laid onto this one with its corner at (x, y).
    pub fn blit(&mut self, other: &Image, x: usize, y: usize) {
        for yy in 0..other.h {
            for xx in 0..other.w {
                self.set(x + xx, y + yy, other.get(xx, yy));
            }
        }
    }

    /// The image made smaller by a whole factor, each pixel the mean of its block.
    pub fn shrink(&self, f: usize) -> Image {
        let (w, h) = (self.w / f, self.h / f);
        let mut out = Image::new(w, h, [0, 0, 0]);
        for y in 0..h {
            for x in 0..w {
                let mut s = [0u32; 3];
                for dy in 0..f {
                    for dx in 0..f {
                        let c = self.get(x * f + dx, y * f + dy);
                        for k in 0..3 {
                            s[k] += c[k] as u32;
                        }
                    }
                }
                let d = (f * f) as u32;
                out.set(x, y, [(s[0] / d) as u8, (s[1] / d) as u8, (s[2] / d) as u8]);
            }
        }
        out
    }

    /// Text in the small font, `size` pixels to a font dot.
    pub fn text(&mut self, x: usize, y: usize, s: &str, size: usize, c: [u8; 3]) {
        let mut cx = x;
        for ch in s.chars() {
            let g = glyph(ch.to_ascii_uppercase());
            for (row, bits) in g.iter().enumerate() {
                for col in 0..3 {
                    if bits & (4 >> col) != 0 {
                        for dy in 0..size {
                            for dx in 0..size {
                                self.set(cx + col * size + dx, y + row * size + dy, c);
                            }
                        }
                    }
                }
            }
            cx += 4 * size;
        }
    }

    pub fn png(&self) -> Vec<u8> {
        png(self.w, self.h, &self.rgb)
    }

    pub fn save(&self, path: &std::path::Path) -> std::io::Result<()> {
        std::fs::write(path, self.png())
    }
}

/// A 3 by 5 font: each row three bits, the left one highest.
fn glyph(c: char) -> [u8; 5] {
    match c {
        '0' => [7, 5, 5, 5, 7],
        '1' => [2, 6, 2, 2, 7],
        '2' => [7, 1, 7, 4, 7],
        '3' => [7, 1, 7, 1, 7],
        '4' => [5, 5, 7, 1, 1],
        '5' => [7, 4, 7, 1, 7],
        '6' => [7, 4, 7, 5, 7],
        '7' => [7, 1, 1, 1, 1],
        '8' => [7, 5, 7, 5, 7],
        '9' => [7, 5, 7, 1, 7],
        'A' => [2, 5, 7, 5, 5],
        'B' => [6, 5, 6, 5, 6],
        'C' => [7, 4, 4, 4, 7],
        'D' => [6, 5, 5, 5, 6],
        'E' => [7, 4, 6, 4, 7],
        'F' => [7, 4, 6, 4, 4],
        'G' => [7, 4, 5, 5, 7],
        'H' => [5, 5, 7, 5, 5],
        'I' => [7, 2, 2, 2, 7],
        'J' => [1, 1, 1, 5, 7],
        'K' => [5, 5, 6, 5, 5],
        'L' => [4, 4, 4, 4, 7],
        'M' => [5, 7, 7, 5, 5],
        'N' => [6, 5, 5, 5, 5],
        'O' => [7, 5, 5, 5, 7],
        'P' => [7, 5, 7, 4, 4],
        'Q' => [7, 5, 5, 7, 1],
        'R' => [6, 5, 6, 5, 5],
        'S' => [7, 4, 7, 1, 7],
        'T' => [7, 2, 2, 2, 2],
        'U' => [5, 5, 5, 5, 7],
        'V' => [5, 5, 5, 5, 2],
        'W' => [5, 5, 7, 7, 5],
        'X' => [5, 5, 2, 5, 5],
        'Y' => [5, 5, 2, 2, 2],
        'Z' => [7, 1, 2, 4, 7],
        '-' => [0, 0, 7, 0, 0],
        '.' => [0, 0, 0, 0, 2],
        ',' => [0, 0, 0, 2, 4],
        ':' => [0, 2, 0, 2, 0],
        '/' => [1, 1, 2, 4, 4],
        '%' => [5, 1, 2, 4, 5],
        '+' => [0, 2, 7, 2, 0],
        _ => [0, 0, 0, 0, 0],
    }
}

fn crc32(data: &[u8]) -> u32 {
    let mut c = 0xFFFF_FFFFu32;
    for &b in data {
        c ^= b as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 };
        }
    }
    !c
}

/// An 8-bit RGB picture as a PNG file, in stored (uncompressed) blocks.
pub fn png(w: usize, h: usize, rgb: &[u8]) -> Vec<u8> {
    let mut raw = Vec::with_capacity((w * 3 + 1) * h);
    for y in 0..h {
        raw.push(0);
        raw.extend_from_slice(&rgb[y * w * 3..(y + 1) * w * 3]);
    }
    let mut z = vec![0x78, 0x01];
    let (mut a, mut b) = (1u32, 0u32);
    for &v in &raw {
        a = (a + v as u32) % 65521;
        b = (b + a) % 65521;
    }
    let mut chunks = raw.chunks(65535).peekable();
    while let Some(ch) = chunks.next() {
        z.push(chunks.peek().is_none() as u8);
        z.extend_from_slice(&(ch.len() as u16).to_le_bytes());
        z.extend_from_slice(&(!(ch.len() as u16)).to_le_bytes());
        z.extend_from_slice(ch);
    }
    z.extend_from_slice(&((b << 16) | a).to_be_bytes());
    let mut out = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
    let mut chunk = |kind: &[u8; 4], data: &[u8]| {
        out.extend_from_slice(&(data.len() as u32).to_be_bytes());
        let mut body = kind.to_vec();
        body.extend_from_slice(data);
        out.extend_from_slice(&body);
        out.extend_from_slice(&crc32(&body).to_be_bytes());
    };
    let mut ihdr = Vec::new();
    ihdr.extend_from_slice(&(w as u32).to_be_bytes());
    ihdr.extend_from_slice(&(h as u32).to_be_bytes());
    ihdr.extend_from_slice(&[8, 2, 0, 0, 0]);
    chunk(b"IHDR", &ihdr);
    chunk(b"IDAT", &z);
    chunk(b"IEND", &[]);
    out
}

fn lerp3(a: [f64; 3], b: [f64; 3], t: f64) -> [f64; 3] {
    let t = t.clamp(0.0, 1.0);
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

fn ramp(stops: &[(f64, [f64; 3])], v: f64) -> [f64; 3] {
    if v <= stops[0].0 {
        return stops[0].1;
    }
    for w in stops.windows(2) {
        if v <= w[1].0 {
            return lerp3(w[0].1, w[1].1, (v - w[0].0) / (w[1].0 - w[0].0));
        }
    }
    stops[stops.len() - 1].1
}

/// The colour of a height against the sea, metres: blues by depth, then
/// greens, ochres, browns, greys and snow.
pub fn height_colour(h: f64) -> [f64; 3] {
    if h < 0.0 {
        ramp(&[(-6500.0, [16.0, 34.0, 78.0]), (-4000.0, [30.0, 62.0, 118.0]), (-1500.0, [52.0, 104.0, 160.0]), (-300.0, [104.0, 164.0, 200.0]), (0.0, [150.0, 200.0, 214.0])], h)
    } else {
        ramp(
            &[(0.0, [92.0, 140.0, 78.0]), (300.0, [128.0, 160.0, 90.0]), (800.0, [184.0, 176.0, 112.0]), (1600.0, [164.0, 128.0, 86.0]), (2800.0, [128.0, 108.0, 96.0]), (4000.0, [190.0, 186.0, 182.0]), (5000.0, [250.0, 250.0, 250.0])],
            h,
        )
    }
}

fn to_u8(c: [f64; 3]) -> [u8; 3] {
    [c[0].clamp(0.0, 255.0) as u8, c[1].clamp(0.0, 255.0) as u8, c[2].clamp(0.0, 255.0) as u8]
}

/// The point of the sphere under a pixel of a map `w` by `h` in latitude and
/// longitude (longitude -180 at the left, the north pole at the top).
pub fn map_point(x: usize, y: usize, w: usize, h: usize) -> V3 {
    let lon = (x as f64 + 0.5) / w as f64 * std::f64::consts::TAU - std::f64::consts::PI;
    let lat = std::f64::consts::FRAC_PI_2 - (y as f64 + 0.5) / h as f64 * std::f64::consts::PI;
    from_lat_lon(lat, lon)
}

/// A height field drawn as a map with the sea and shaded relief, light from the
/// north-west. `exag` stretches the relief for the shading only.
pub fn relief_map(grid: &Grid, height: &[f32], w: usize, h: usize, exag: f64) -> Image {
    let hs: Vec<f32> = (0..w * h).into_par_iter().map(|i| grid.sample(height, map_point(i % w, i / w, w, h))).collect();
    let km_y = std::f64::consts::PI * grid.radius_km / h as f64 * 1000.0;
    let rgb: Vec<[u8; 3]> = (0..w * h)
        .into_par_iter()
        .map(|i| {
            let (x, y) = (i % w, i / w);
            let v = hs[i] as f64;
            let lat = std::f64::consts::FRAC_PI_2 - (y as f64 + 0.5) / h as f64 * std::f64::consts::PI;
            let km_x = (km_y * m::cos(lat)).max(km_y * 0.05);
            let at = |xx: isize, yy: isize| -> f64 {
                let xx = xx.rem_euclid(w as isize) as usize;
                let yy = yy.clamp(0, h as isize - 1) as usize;
                (hs[yy * w + xx] as f64).max(0.0)
            };
            let (xi, yi) = (x as isize, y as isize);
            let dzdx = (at(xi + 1, yi) - at(xi - 1, yi)) / (2.0 * km_x) * exag;
            let dzdy = (at(xi, yi + 1) - at(xi, yi - 1)) / (2.0 * km_y) * exag;
            // light from the north-west, 45 degrees up
            let nrm = unit([-dzdx, dzdy, 1.0]);
            let light = unit([-1.0, 1.0, 1.4]);
            let shade = (dot(nrm, light) / dot([0.0, 0.0, 1.0], light)).clamp(0.3, 1.5);
            let c = height_colour(v);
            let k = if v > 0.0 { shade } else { 1.0 };
            to_u8([c[0] * k, c[1] * k, c[2] * k])
        })
        .collect();
    let mut img = Image::new(w, h, [0, 0, 0]);
    for (i, c) in rgb.iter().enumerate() {
        img.set(i % w, i / w, *c);
    }
    img
}

/// A colour for a plate, by its number.
pub fn plate_colour(k: u16) -> [f64; 3] {
    const P: [[f64; 3]; 12] = [
        [222.0, 196.0, 150.0],
        [168.0, 200.0, 160.0],
        [176.0, 190.0, 222.0],
        [224.0, 176.0, 176.0],
        [210.0, 210.0, 150.0],
        [190.0, 170.0, 214.0],
        [150.0, 206.0, 206.0],
        [230.0, 200.0, 120.0],
        [180.0, 214.0, 130.0],
        [214.0, 160.0, 200.0],
        [160.0, 180.0, 180.0],
        [236.0, 186.0, 140.0],
    ];
    P[k as usize % P.len()]
}

pub fn boundary_colour(b: Boundary) -> Option<[u8; 3]> {
    match b {
        Boundary::None => None,
        Boundary::Ridge => Some([220, 40, 40]),
        Boundary::Rift => Some([240, 130, 20]),
        Boundary::Subduction => Some([30, 60, 200]),
        Boundary::Collision => Some([120, 20, 140]),
        Boundary::Transform => Some([30, 150, 60]),
    }
}

/// The plates today, each its own colour, the continents darker, the
/// boundaries coloured by kind (ridge red, rift orange, subduction blue,
/// collision purple, transform green) and the hotspots as black rings.
pub fn plates_map(p: &Planet, w: usize, h: usize) -> Image {
    let g = &p.grid;
    let cells: Vec<usize> = (0..w * h).into_par_iter().map(|i| g.cell_of(map_point(i % w, i / w, w, h))).collect();
    let mut img = Image::new(w, h, [0, 0, 0]);
    for i in 0..w * h {
        let c = cells[i];
        let base = plate_colour(p.plate[c]);
        let k = if p.kind[c].floats() { 0.72 } else { 1.0 };
        let mut col = to_u8([base[0] * k, base[1] * k, base[2] * k]);
        if p.height_m[c] > 0.0 && p.kind[c].floats() {
            col = to_u8([base[0] * 0.6, base[1] * 0.6, base[2] * 0.6]);
        }
        img.set(i % w, i / w, col);
    }
    // boundaries, two pixels wide
    for y in 0..h {
        for x in 0..w {
            let c = cells[y * w + x];
            if let Some(bc) = boundary_colour(p.boundary[c]) {
                img.set(x, y, bc);
                img.set((x + 1) % w, y, bc);
                if y + 1 < h {
                    img.set(x, y + 1, bc);
                }
            }
        }
    }
    for &hs in &p.hotspots {
        let lat = m::asin(hs[2].clamp(-1.0, 1.0));
        let lon = m::atan2(hs[1], hs[0]);
        let cx = ((lon + std::f64::consts::PI) / std::f64::consts::TAU * w as f64) as isize;
        let cy = ((std::f64::consts::FRAC_PI_2 - lat) / std::f64::consts::PI * h as f64) as isize;
        for a in 0..64 {
            let t = a as f64 / 64.0 * std::f64::consts::TAU;
            for r in [7.0, 8.0] {
                let x = (cx + (r * m::cos(t)) as isize).rem_euclid(w as isize) as usize;
                let y = (cy + (r * m::sin(t)) as isize).clamp(0, h as isize - 1) as usize;
                img.set(x, y, [0, 0, 0]);
            }
        }
    }
    img
}

/// The crust's age: ocean floor from red (new) through yellow and green to
/// blue (500 Myr), continents in greys and browns from young (pale) to old
/// (dark), arc crust orange.
pub fn age_map(p: &Planet, w: usize, h: usize) -> Image {
    let g = &p.grid;
    let rgb: Vec<[u8; 3]> = (0..w * h)
        .into_par_iter()
        .map(|i| {
            let c = g.cell_of(map_point(i % w, i / w, w, h));
            let a = p.age_myr[c] as f64;
            let col = match p.kind[c] {
                Kind::Ocean => ramp(&[(0.0, [200.0, 40.0, 40.0]), (60.0, [230.0, 170.0, 50.0]), (150.0, [120.0, 190.0, 90.0]), (300.0, [60.0, 140.0, 190.0]), (500.0, [40.0, 60.0, 140.0])], a),
                Kind::Arc => ramp(&[(0.0, [250.0, 150.0, 40.0]), (500.0, [190.0, 120.0, 60.0])], a),
                Kind::Continent => ramp(&[(500.0, [220.0, 210.0, 190.0]), (1200.0, [160.0, 140.0, 120.0]), (2500.0, [80.0, 64.0, 56.0])], a),
            };
            let shade = if p.height_m[c] > 0.0 { 1.0 } else { 0.85 };
            to_u8([col[0] * shade, col[1] * shade, col[2] * shade])
        })
        .collect();
    let mut img = Image::new(w, h, [0, 0, 0]);
    for (i, c) in rgb.iter().enumerate() {
        img.set(i % w, i / w, *c);
    }
    img
}

/// The planet as a ball `size` pixels across, seen from the direction `from`
/// (a unit vector from the planet's middle toward the eye), the north kept up,
/// lit from the upper left, on a dark ground.
pub fn ball(grid: &Grid, height: &[f32], from: V3, size: usize) -> Image {
    let view = unit(from);
    let north = [0.0, 0.0, 1.0];
    let mut right = cross(north, view);
    if dot(right, right) < 1e-9 {
        right = [1.0, 0.0, 0.0];
    }
    let right = unit(right);
    let up = cross(view, right);
    let light = unit([-0.5, 0.6, 0.8]);
    let rgb: Vec<[u8; 3]> = (0..size * size)
        .into_par_iter()
        .map(|i| {
            let (x, y) = (i % size, i / size);
            let u = (x as f64 + 0.5) / size as f64 * 2.0 - 1.0;
            let v = 1.0 - (y as f64 + 0.5) / size as f64 * 2.0;
            let r2 = u * u + v * v;
            if r2 > 1.0 {
                return [22, 24, 30];
            }
            let z = (1.0 - r2).sqrt();
            let p = [right[0] * u + up[0] * v + view[0] * z, right[1] * u + up[1] * v + view[1] * z, right[2] * u + up[2] * v + view[2] * z];
            let hgt = grid.sample(height, p) as f64;
            let c = height_colour(hgt);
            let lit = 0.35 + 0.75 * (u * light[0] + v * light[1] + z * light[2]).max(0.0);
            to_u8([c[0] * lit, c[1] * lit, c[2] * lit])
        })
        .collect();
    let mut img = Image::new(size, size, [0, 0, 0]);
    for (i, c) in rgb.iter().enumerate() {
        img.set(i % size, i / size, *c);
    }
    img
}

impl Image {
    /// A filled rectangle, clipped to the image.
    pub fn rect(&mut self, x: isize, y: isize, w: usize, h: usize, c: [u8; 3]) {
        for yy in 0..h as isize {
            for xx in 0..w as isize {
                if x + xx >= 0 && y + yy >= 0 {
                    self.set((x + xx) as usize, (y + yy) as usize, c);
                }
            }
        }
    }

    /// A straight line `width` pixels thick.
    pub fn line(&mut self, x0: f64, y0: f64, x1: f64, y1: f64, width: usize, c: [u8; 3]) {
        let steps = ((x1 - x0).abs().max((y1 - y0).abs()).ceil() as usize).max(1);
        let r = width as isize / 2;
        for k in 0..=steps {
            let t = k as f64 / steps as f64;
            let (x, y) = ((x0 + (x1 - x0) * t).round() as isize, (y0 + (y1 - y0) * t).round() as isize);
            for dy in -r..=(width as isize - 1 - r) {
                for dx in -r..=(width as isize - 1 - r) {
                    if x + dx >= 0 && y + dy >= 0 {
                        self.set((x + dx) as usize, (y + dy) as usize, c);
                    }
                }
            }
        }
    }

    /// Text on a pale box, for labels on a map.
    pub fn label(&mut self, x: usize, y: usize, s: &str, size: usize) {
        let w = s.len() * 4 * size + 2 * size;
        self.rect(x as isize, y as isize, w, 7 * size, [250, 248, 240]);
        self.text(x + size, y + size, s, size, [30, 30, 30]);
    }
}

/// The shading of relief at each pixel of a map, about 1 on the flat, from a
/// height field (the sea flat), light from the north-west.
pub fn shading(grid: &Grid, height: &[f32], w: usize, h: usize, exag: f64) -> Vec<f32> {
    let hs: Vec<f32> = (0..w * h).into_par_iter().map(|i| grid.sample(height, map_point(i % w, i / w, w, h)).max(0.0)).collect();
    let km_y = std::f64::consts::PI * grid.radius_km / h as f64 * 1000.0;
    (0..w * h)
        .into_par_iter()
        .map(|i| {
            let (x, y) = (i % w, i / w);
            let lat = std::f64::consts::FRAC_PI_2 - (y as f64 + 0.5) / h as f64 * std::f64::consts::PI;
            let km_x = (km_y * m::cos(lat)).max(km_y * 0.05);
            let at = |xx: isize, yy: isize| -> f64 {
                let xx = xx.rem_euclid(w as isize) as usize;
                let yy = yy.clamp(0, h as isize - 1) as usize;
                hs[yy * w + xx] as f64
            };
            let (xi, yi) = (x as isize, y as isize);
            let dzdx = (at(xi + 1, yi) - at(xi - 1, yi)) / (2.0 * km_x) * exag;
            let dzdy = (at(xi, yi + 1) - at(xi, yi - 1)) / (2.0 * km_y) * exag;
            let nrm = unit([-dzdx, dzdy, 1.0]);
            let light = unit([-1.0, 1.0, 1.4]);
            (dot(nrm, light) / dot([0.0, 0.0, 1.0], light)).clamp(0.3, 1.5) as f32
        })
        .collect()
}

/// A map of the whole planet coloured cell by cell by `colour` on `grid`
/// (None draws the sea, pale blue by depth from `height`), shaded by the
/// relief of `height` on `hgrid`.
pub fn cell_map(grid: &Grid, colour: &(dyn Fn(usize) -> Option<[u8; 3]> + Sync), hgrid: &Grid, height: &[f32], w: usize, h: usize) -> Image {
    let shade = shading(hgrid, height, w, h, 3.0);
    let rgb: Vec<[u8; 3]> = (0..w * h)
        .into_par_iter()
        .map(|i| {
            let p = map_point(i % w, i / w, w, h);
            match colour(grid.cell_of(p)) {
                Some(c) => {
                    let k = shade[i] as f64;
                    to_u8([c[0] as f64 * k, c[1] as f64 * k, c[2] as f64 * k])
                }
                None => {
                    let d = hgrid.sample(height, p) as f64;
                    to_u8(ramp(&[(-6000.0, [150.0, 170.0, 196.0]), (-200.0, [196.0, 214.0, 228.0]), (0.0, [214.0, 228.0, 236.0])], d))
                }
            }
        })
        .collect();
    let mut img = Image::new(w, h, [0, 0, 0]);
    for (i, c) in rgb.iter().enumerate() {
        img.set(i % w, i / w, *c);
    }
    img
}

/// A field read smoothly onto a map, coloured by `stops` (value, colour), the
/// land shaded by its relief and the sea paler.
pub fn field_map(grid: &Grid, field: &[f32], land: &[bool], stops: &[(f64, [f64; 3])], hgrid: &Grid, height: &[f32], w: usize, h: usize) -> Image {
    let shade = shading(hgrid, height, w, h, 3.0);
    let rgb: Vec<[u8; 3]> = (0..w * h)
        .into_par_iter()
        .map(|i| {
            let p = map_point(i % w, i / w, w, h);
            let c = ramp(stops, grid.sample(field, p) as f64);
            if land[grid.cell_of(p)] {
                let k = shade[i] as f64;
                to_u8([c[0] * k, c[1] * k, c[2] * k])
            } else {
                to_u8([c[0] * 0.55 + 255.0 * 0.45, c[1] * 0.55 + 255.0 * 0.45, c[2] * 0.55 + 255.0 * 0.45])
            }
        })
        .collect();
    let mut img = Image::new(w, h, [0, 0, 0]);
    for (i, c) in rgb.iter().enumerate() {
        img.set(i % w, i / w, *c);
    }
    img
}

/// A colour ramp's stops, for temperatures in °C.
pub const TEMP_STOPS: [(f64, [f64; 3]); 9] = [
    (-40.0, [90.0, 30.0, 120.0]),
    (-25.0, [60.0, 70.0, 180.0]),
    (-10.0, [80.0, 150.0, 220.0]),
    (0.0, [200.0, 230.0, 240.0]),
    (8.0, [150.0, 210.0, 140.0]),
    (16.0, [240.0, 230.0, 110.0]),
    (24.0, [245.0, 160.0, 60.0]),
    (32.0, [210.0, 50.0, 40.0]),
    (40.0, [120.0, 10.0, 30.0]),
];

/// For rain in mm a year.
pub const RAIN_STOPS: [(f64, [f64; 3]); 7] = [
    (0.0, [180.0, 120.0, 60.0]),
    (150.0, [225.0, 190.0, 120.0]),
    (400.0, [240.0, 235.0, 170.0]),
    (800.0, [150.0, 210.0, 130.0]),
    (1500.0, [60.0, 160.0, 120.0]),
    (2500.0, [40.0, 110.0, 170.0]),
    (4000.0, [40.0, 40.0, 130.0]),
];

/// Köppen's classes on a map of the planet, each pixel classed from the
/// months read smoothly and brought to the ground's own height there.
pub fn koppen_map(p: &Planet, c: &Climate, w: usize, h: usize) -> Image {
    let lapse = p.settings.climate.lapse_c_km;
    let shade = shading(&p.grid, &p.height_m, w, h, 3.0);
    let rgb: Vec<[u8; 3]> = (0..w * h)
        .into_par_iter()
        .map(|i| {
            let q = map_point(i % w, i / w, w, h);
            let hh = p.height_at(q);
            if hh <= 0.0 {
                let d = hh as f64;
                let t = (d / -6000.0).clamp(0.0, 1.0);
                return [(214.0 - 64.0 * t) as u8, (228.0 - 58.0 * t) as u8, (236.0 - 40.0 * t) as u8];
            }
            let col = crate::area::months_here(c, q, hh, lapse).2.colour();
            let k = shade[i] as f64;
            [(col[0] as f64 * k).min(255.0) as u8, (col[1] as f64 * k).min(255.0) as u8, (col[2] as f64 * k).min(255.0) as u8]
        })
        .collect();
    let mut img = Image::new(w, h, [0, 0, 0]);
    for (i, c) in rgb.iter().enumerate() {
        img.set(i % w, i / w, *c);
    }
    img
}

/// Earth's colours for its geological periods (the International Commission
/// on Stratigraphy's, the Lower Cretaceous darkened so that two eras of 50 Myr
/// in it differ), by the age the rock was laid, Myr ago.
pub fn age_colour(myr: f64) -> [u8; 3] {
    const T: [(f64, [u8; 3]); 14] = [
        (2.6, [249, 249, 127]),
        (23.0, [255, 230, 25]),
        (66.0, [253, 154, 82]),
        (100.5, [166, 216, 74]),
        (145.0, [100, 180, 90]),
        (201.0, [52, 178, 201]),
        (252.0, [129, 43, 146]),
        (299.0, [240, 64, 40]),
        (359.0, [103, 165, 153]),
        (419.0, [203, 140, 55]),
        (444.0, [179, 225, 182]),
        (485.0, [0, 146, 112]),
        (539.0, [127, 160, 86]),
        (f64::INFINITY, [247, 53, 99]),
    ];
    T.iter().find(|v| myr < v.0).map_or([247, 53, 99], |v| v.1)
}

/// A layer's colour on a geological map: sediment by the age it was laid, in
/// Earth's colours for the same age (an era of the record ending today is
/// the same number of Myr ago as on Earth), a little darker for coal
/// measures, paler for evaporite, greyer for tillite, bluer for limestone and
/// chalk; igneous and metamorphic rock by kind.
pub fn geology_colour(l: &crate::rock::Layer, eras: usize, era_myr: f64) -> [u8; 3] {
    use crate::rock::Rock::*;
    let mix = |a: [u8; 3], b: [f64; 3], t: f64| -> [u8; 3] { to_u8([a[0] as f64 * (1.0 - t) + b[0] * t, a[1] as f64 * (1.0 - t) + b[1] * t, a[2] as f64 * (1.0 - t) + b[2] * t]) };
    let age = if l.era == 0 { 1.0e9 } else { (eras as f64 - l.era as f64 + 0.5) * era_myr };
    let base = age_colour(age);
    match l.rock {
        Gneiss => [214, 128, 150],
        Granite => [232, 64, 78],
        Basalt => [150, 84, 70],
        Andesite => [160, 100, 40],
        Slate => [140, 140, 172],
        Schist => [168, 112, 182],
        Marble => [208, 196, 228],
        Quartzite => [196, 176, 150],
        Alluvium => [252, 250, 190],
        Till => [200, 204, 168],
        Moraine => [168, 150, 118],
        Outwash => [250, 210, 140],
        Loess => [232, 196, 96],
        CoalMeasures => mix(base, [30.0, 30.0, 30.0], 0.35),
        Evaporite => mix(base, [255.0, 255.0, 255.0], 0.55),
        Tillite => mix(base, [128.0, 128.0, 128.0], 0.5),
        Limestone | Chalk => mix(base, [150.0, 200.0, 240.0], 0.3),
        Sandstone | Shale | RedBeds => base,
    }
}

/// A rich's colour on the map of riches.
pub fn riches_colour(r: crate::rock::Rich) -> [u8; 3] {
    use crate::rock::Rich::*;
    match r {
        None => [214, 210, 196],
        Coal => [28, 28, 28],
        Iron => [190, 70, 30],
        Copper => [30, 170, 160],
        Gold => [230, 190, 30],
        LeadZinc => [90, 110, 150],
        Tin => [150, 150, 165],
        Salt => [240, 120, 210],
        Oil | Gas => [110, 40, 170],
    }
}

/// The riches the maps show, in the order they are drawn and told.
pub const SHOWN: [crate::rock::Rich; 5] = [crate::rock::Rich::Coal, crate::rock::Rich::Iron, crate::rock::Rich::Copper, crate::rock::Rich::Salt, crate::rock::Rich::Oil];

/// A geological map of today's land after the rough stripping
/// (`geology_colour`), lightly shaded by the relief; the sea pale by depth.
pub fn geology_map(p: &Planet, w: usize, h: usize) -> Image {
    let e = p.eras();
    let shade = shading(&p.grid, &p.height_m, w, h, 3.0);
    let rgb: Vec<[u8; 3]> = (0..w * h)
        .into_par_iter()
        .map(|i| {
            let q = map_point(i % w, i / w, w, h);
            let hh = p.height_at(q);
            let c = p.grid.cell_of(q);
            if hh <= 0.0 || !p.is_land(c) {
                let t = (hh as f64 / -6000.0).clamp(0.0, 1.0);
                return [(222.0 - 50.0 * t) as u8, (232.0 - 40.0 * t) as u8, (238.0 - 26.0 * t) as u8];
            }
            let col = p.rock.surface(c).map_or([0, 0, 0], |l| geology_colour(l, e, p.settings.era_myr));
            let k = 0.75 + 0.25 * shade[i] as f64;
            to_u8([col[0] as f64 * k, col[1] as f64 * k, col[2] as f64 * k])
        })
        .collect();
    let mut img = Image::new(w, h, [0, 0, 0]);
    for (i, c) in rgb.iter().enumerate() {
        img.set(i % w, i / w, *c);
    }
    img
}

/// The riches near enough to be won (`Columns::near`): the land pale, each
/// rich of `SHOWN` its own colour, and where several lie together they take
/// turns in stripes.
pub fn riches_map(p: &Planet, w: usize, h: usize) -> Image {
    let shade = shading(&p.grid, &p.height_m, w, h, 3.0);
    let rgb: Vec<[u8; 3]> = (0..w * h)
        .into_par_iter()
        .map(|i| {
            let (x, y) = (i % w, i / w);
            let q = map_point(x, y, w, h);
            let c = p.grid.cell_of(q);
            if p.height_at(q) <= 0.0 || !p.is_land(c) {
                return [226, 234, 240];
            }
            let here: Vec<crate::rock::Rich> = SHOWN.iter().copied().filter(|&r| p.rock.near(c, r)).collect();
            let k = shade[i] as f64;
            let col = if here.is_empty() { [214, 210, 196] } else { riches_colour(here[((x + y) / 4) % here.len()]) };
            to_u8([col[0] as f64 * k, col[1] as f64 * k, col[2] as f64 * k])
        })
        .collect();
    let mut img = Image::new(w, h, [0, 0, 0]);
    for (i, c) in rgb.iter().enumerate() {
        img.set(i % w, i / w, *c);
    }
    img
}
