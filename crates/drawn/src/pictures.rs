//! The small pictures of the pages (design page 17, group 13): "Each shows the thing itself,
//! small, in the shapes and colours of the map."
//!
//! `pictures.toml` says for every key what stands on its picture: a piece of the map, a ware out of
//! `wares`, or the picture of something else. Here that line becomes a mesh, and the mesh a square
//! of dots, painted without the graphics card: from half above and a little from the side, in the
//! light of the map, with a dark line round it so that it stands clear of any ground.
//!
//! A line reads: what, its colours or its measures, and after `@` from where it is seen.
//!
//! ```text
//! "good.beer" = "mug"
//! "good.tin" = "ingots tin"
//! "build.station" = "way Station size=2 decade=188 @-40"
//! "idea.lorry" = "= good.lorry"
//! ```

use crate::{Drawn, globes, wares};
use base::key_of as named;
use kit::{AnimalState, Behaves, Detail, Dye, Ink, Kit, Mesh, Piece, PieceWhat, TreeState};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::sync::OnceLock;
use toml::{Table, Value};

const TABLE: &str = include_str!("../pictures.toml");
/// The small planets beside the settings are counted from here on.
const PLANETS: u32 = 500_000;

/// How far round to the right one stands, and how far above, in degrees; and how much of the
/// picture the thing fills.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Seen { round: f32, above: f32, fills: f32 }

struct Known { keys: Vec<String>, planets: Vec<String>, by_key: BTreeMap<String, u32>, lines: Vec<String>, colours: BTreeMap<String, String> }

fn known() -> &'static Known {
    static KNOWN: OnceLock<Known> = OnceLock::new();
    KNOWN.get_or_init(|| {
        let table: Table = TABLE.parse().unwrap_or_default();
        let part = |name: &str| table.get(name).and_then(Value::as_table).cloned().unwrap_or_default();
        let colours = part("colour").into_iter().filter_map(|(k, v)| Some((k, v.as_str()?.to_string()))).collect();
        let mut all = Known { keys: Vec::new(), planets: globes::names().map(|n| format!("planet.strip.{n}")).collect(), by_key: BTreeMap::new(), lines: Vec::new(), colours };
        for (keys, line) in part("picture") {
            let Some(line) = line.as_str() else { continue };
            let n = all.lines.len() as u32;
            all.lines.push(line.to_string());
            all.keys.push(keys.split(' ').next().unwrap_or_default().to_string());
            for k in keys.split(' ') { all.by_key.insert(k.to_string(), n); }
        }
        // A line that points at another is that other.
        let points = |n: u32| all.lines[n as usize].strip_prefix('=').and_then(|to| all.by_key.get(to.trim()).copied());
        let mut led = all.by_key.clone();
        for n in led.values_mut() { for _ in 0..4 { match points(*n) { Some(next) => *n = next, None => break } } }
        all.by_key = led;
        all
    })
}

/// The number of the picture for a key: `good.wheat`, `idea.lorry`. None if nobody drew one.
pub fn find(key: &str) -> Option<u32> {
    if let Some(rest) = key.strip_prefix("planet.strip.") { return globes::find(rest).map(|n| PLANETS + n); }
    let all = known();
    all.by_key.get(key).copied().filter(|n| !all.lines[*n as usize].starts_with('='))
}
/// Every key there is a picture for, for the sheet on which they are judged.
pub fn keys() -> Vec<&'static str> { let all = known(); all.by_key.keys().chain(&all.planets).map(String::as_str).collect() }
/// The key of a number, for whoever has to say which picture came out empty.
pub fn key_of(number: u32) -> &'static str { known().keys.get(number as usize).map_or("", String::as_str) }

fn one<T: for<'a> Deserialize<'a>>(word: &str) -> Option<T> { T::deserialize(Value::String(word.to_string())).ok() }
fn value(text: &str) -> Value {
    if let Ok(n) = text.parse::<i64>() { return Value::Integer(n); }
    match text { "true" => Value::Boolean(true), "false" => Value::Boolean(false), t => Value::String(t.to_string()) }
}

/// `Station size=2 decade=188` as the kit's own list of pieces reads it. A house, a part of a works
/// and a vehicle have many measures, and those the line leaves out are the usual ones.
fn piece(family: &str, words: &[&str]) -> Option<PieceWhat> {
    let (given, rest): (Vec<&str>, Vec<&str>) = words.iter().partition(|w| w.contains('='));
    let mut told: Table = given.iter().filter_map(|w| w.split_once('=')).map(|(k, v)| (k.to_string(), value(v))).collect();
    let name = rest.first().copied().unwrap_or_default();
    let mut usual = |rows: &[(&str, Value)]| for (k, v) in rows { told.entry(*k).or_insert(v.clone()); };
    let (n, w) = (|v: i64| Value::Integer(v), |v: &str| Value::String(v.to_string()));
    let family = match family {
        "house" => { usual(&[("style", w(name)), ("decade", n(182)), ("wide", n(0)), ("deep", n(0)), ("storeys", n(2)), ("wall", w("RedBrick")), ("roof", w("Slate")), ("joined", Value::Array(vec![Value::Boolean(false); 2])), ("shop", Value::Boolean(false)), ("state", w("InUse"))]); "House" }
        "plant" => { usual(&[("what", w(name)), ("decade", n(188)), ("wide", n(0)), ("deep", n(0)), ("tall", n(0)), ("wall", w("RedBrick")), ("state", w("InUse"))]); "Plant" }
        "vehicle" => { usual(&[("what", w(name)), ("decade", n(188)), ("load", w("Empty"))]); "Vehicle" }
        "person" => { usual(&[("dress", n(0)), ("state", w(name))]); "Person" }
        "heap" => { usual(&[("ink", w(name)), ("wide", n(60))]); "Heap" }
        "crane" => { usual(&[("tall", n(200)), ("kind", n(0))]); "Crane" }
        "scaffold" => { usual(&[("wide", n(80)), ("deep", n(80)), ("tall", n(70)), ("steel", Value::Boolean(false))]); "Scaffold" }
        "beast" => return Some(PieceWhat::Animal { key: named(name), male: false, state: rest.get(1).and_then(|s| one::<AnimalState>(s)).unwrap_or(AnimalState::Standing) }),
        "growing" => {
            let shape = one(rest.get(1)?)?;
            let tall = told.get("tall").and_then(Value::as_integer).unwrap_or(100) as u16;
            return Some(PieceWhat::Tree { key: named(name), shape, tall, hard: true, state: rest.get(2).and_then(|s| one::<TreeState>(s)).unwrap_or(TreeState::Leaf) });
        }
        // The other families are lists: a name alone, or a name with what it is told.
        "way" => "Way", "public" => "Public", "mine" => "Mine", "farm" => "Farm", "field" => "Field",
        _ => return None,
    };
    let inner = match family {
        "Way" | "Public" | "Mine" | "Farm" | "Field" if told.is_empty() => Value::String(name.to_string()),
        "Way" | "Public" | "Mine" | "Farm" | "Field" => Value::Table(Table::from_iter([(name.to_string(), Value::Table(told))])),
        _ => Value::Table(told),
    };
    PieceWhat::deserialize(Value::Table(Table::from_iter([(family.to_string(), inner)]))).ok()
}

fn read(line: &str) -> Option<(Mesh, Seen)> {
    let (what, from) = line.split_once('@').unwrap_or((line, ""));
    let mut words = what.split_whitespace();
    let name = words.next()?;
    let words: Vec<&str> = words.collect();
    let mut numbers = from.split(',').map(|n| n.trim().parse::<f32>().ok());
    let mut told = |usual: f32| numbers.next().flatten().unwrap_or(usual);
    let colours = &known().colours;
    if let Some(what) = piece(name, &words) {
        // Whatever goes is known from its side, a building from its front and one corner.
        let goes = matches!(what, PieceWhat::Vehicle(_) | PieceWhat::Animal { .. });
        let seen = Seen { round: told(if goes { -62.0 } else { -32.0 }), above: told(if goes { 18.0 } else { 26.0 }), fills: told(0.98) };
        let turn = words.iter().find_map(|w| w.strip_prefix("turn:")).and_then(|t| t.parse().ok()).unwrap_or(1);
        return Some((Drawn.make(&Piece { what, turn }, Detail::Usual), seen));
    }
    let inks: Vec<_> = words.iter().map(|w| wares::ink(colours.get(*w).map_or(*w, String::as_str))).collect();
    let mesh = wares::make(name, &inks, 1)?;
    Some((mesh, Seen { round: told(24.0), above: told(26.0), fills: told(0.98) }))
}

/// Can this picture be painted at all? A line with a slip in it cannot.
pub fn is_whole(number: u32) -> bool {
    if number >= PLANETS { return number < PLANETS + globes::MANY; }
    known().lines.get(number as usize).and_then(|l| read(l)).is_some_and(|(m, _)| m.corners.len() >= 3)
}

/// So many dots wide and high, row by row from the top: red, green, blue and how solid, as they are
/// written on a page. Nothing but clear dots for a number nobody gave.
pub fn paint(number: u32, dots: u32) -> Vec<u8> {
    if (PLANETS..PLANETS + globes::MANY).contains(&number) { return globes::paint(number - PLANETS, dots); }
    let empty = || vec![0; (dots * dots * 4) as usize];
    let Some((mesh, seen)) = known().lines.get(number as usize).and_then(|l| read(l)) else { return empty() };
    painted(&mesh, seen, dots as usize).unwrap_or_else(empty)
}

/// Each dot is looked at so many times across and down.
const FINE: usize = 5;
/// The line round a thing: the brown of the letters.
const LINE: [f32; 3] = [58.0, 42.0, 32.0];
/// The cream of the pages.
const RIM: [f32; 3] = [246.0, 239.0, 223.0];

fn painted(mesh: &Mesh, seen: Seen, dots: usize) -> Option<Vec<u8>> {
    let (s, c) = seen.round.to_radians().sin_cos();
    let (t, e) = seen.above.to_radians().sin_cos();
    // The front of a piece looks to -z, and the eye stands before it: right on the picture is -x.
    let turned = |p: &[f32; 3]| {
        let (x, z) = (-p[0] * c + p[2] * s, -p[2] * c - p[0] * s);
        [x, p[1] * e - z * t, z * e + p[1] * t]
    };
    let points: Vec<[f32; 3]> = mesh.points.iter().map(turned).collect();
    let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]);
    for p in &points { for k in 0..2 { lo[k] = lo[k].min(p[k]); hi[k] = hi[k].max(p[k]); } }
    let across = (hi[0] - lo[0]).max(hi[1] - lo[1]);
    if !across.is_finite() || across <= 0.0 { return None; }
    // Room for the line round it, and for its rim.
    let line = (dots as f32 / 26.0).max(0.8);
    let n = dots * FINE;
    let room = (dots as f32 - 2.0 * (line * 1.5 + 0.3)) * FINE as f32 * seen.fills;
    let by = room / across;
    let mid = [(lo[0] + hi[0]) * 0.5, (lo[1] + hi[1]) * 0.5];
    let on = |p: &[f32; 3]| [n as f32 * 0.5 + (p[0] - mid[0]) * by, n as f32 * 0.5 - (p[1] - mid[1]) * by, p[2]];
    let placed: Vec<[f32; 3]> = points.iter().map(on).collect();
    let sun = { let v = [-0.46f32, 0.74, 0.5]; let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt(); v.map(|k| k / l) };

    let mut deep = vec![f32::MIN; n * n];
    let mut inked = vec![[0.0f32; 3]; n * n];
    for corner in mesh.corners.chunks_exact(3) {
        let i = [corner[0] as usize, corner[1] as usize, corner[2] as usize];
        let p = i.map(|k| placed[k]);
        let area = (p[1][0] - p[0][0]) * (p[2][1] - p[0][1]) - (p[1][1] - p[0][1]) * (p[2][0] - p[0][0]);
        if area.abs() < 1e-6 { continue; }
        // Which way the face looks, seen from the eye. One that looks away is seen from behind.
        let face = mesh.faces[i[0]];
        let mut look = { let q = turned(&face); let l = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2]).sqrt().max(1e-6); q.map(|v| v / l) };
        if look[2] < 0.0 { look = look.map(|v| -v); }
        let light = 0.75 + 0.41 * (look[0] * sun[0] + look[1] * sun[1] + look[2] * sun[2]).max(0.0);
        let cols = i.map(|k| colour(mesh.dyes[k], light));
        let range = |k: usize| {
            let (a, b) = (p[0][k].min(p[1][k]).min(p[2][k]), p[0][k].max(p[1][k]).max(p[2][k]));
            (a.floor().max(0.0) as usize, (b.ceil().max(0.0) as usize).min(n))
        };
        let ((x0, x1), (y0, y1)) = (range(0), range(1));
        for y in y0..y1 {
            for x in x0..x1 {
                let q = [x as f32 + 0.5, y as f32 + 0.5];
                let w = |a: usize, b: usize| ((p[b][0] - p[a][0]) * (q[1] - p[a][1]) - (p[b][1] - p[a][1]) * (q[0] - p[a][0])) / area;
                let k = [w(1, 2), w(2, 0), w(0, 1)];
                if k.iter().any(|v| *v < -1e-4) { continue; }
                let z = p[0][2] * k[0] + p[1][2] * k[1] + p[2][2] * k[2];
                let at = y * n + x;
                if z > deep[at] {
                    deep[at] = z;
                    inked[at] = std::array::from_fn(|j| cols[0][j] * k[0] + cols[1][j] * k[1] + cols[2][j] * k[2]);
                }
            }
        }
    }

    // Where one thing stands well before another, a fainter line parts them.
    let step = (across * 0.09).max(1e-4);
    let half = ((line * FINE as f32 * 0.34).round() as usize).max(1);
    let mut parted = vec![false; n * n];
    for y in half..n - half {
        for x in half..n - half {
            let at = y * n + x;
            if deep[at] == f32::MIN { continue; }
            parted[at] = [at - half, at + half, at - half * n, at + half * n].iter().any(|o| deep[*o] != f32::MIN && deep[*o] - deep[at] > step);
        }
    }
    let reach = (line * FINE as f32).round() as i32;
    let round: Vec<(i32, i32)> = (-reach..=reach).flat_map(|y| (-reach..=reach).map(move |x| (x, y))).filter(|(x, y)| x * x + y * y <= reach * reach).collect();
    let solid = |x: i32, y: i32| x >= 0 && y >= 0 && (x as usize) < n && (y as usize) < n && deep[y as usize * n + x as usize] != f32::MIN;
    // Beyond the line lies a breath of the paper's own colour. Nobody sees it on paper; on a dark
    // ground it is what the line round the thing stands out against.
    let beyond = reach + (line * FINE as f32 * 0.5).round() as i32;
    let rim: Vec<(i32, i32)> = (-beyond..=beyond).flat_map(|y| (-beyond..=beyond).map(move |x| (x, y))).filter(|(x, y)| x * x + y * y <= beyond * beyond).collect();
    let mut pale = vec![false; n * n];
    let mut near = vec![false; n * n];
    for y in 0..n as i32 {
        for x in 0..n as i32 {
            // Only from its edge does a thing reach further than itself.
            if !solid(x, y) || (solid(x - 1, y) && solid(x + 1, y) && solid(x, y - 1) && solid(x, y + 1)) { continue; }
            for (reached, marked) in [(&round, &mut near), (&rim, &mut pale)] {
                for (a, b) in reached { let (u, v) = (x + a, y + b); if u >= 0 && v >= 0 && (u as usize) < n && (v as usize) < n { marked[v as usize * n + u as usize] = true; } }
            }
        }
    }

    let mut out = Vec::with_capacity(dots * dots * 4);
    let whole = (FINE * FINE) as f32;
    // In a small picture such a line is as wide as what it parts, so it is only hinted at.
    let between = if dots < 28 { 0.22 } else { 0.5 };
    for y in 0..dots {
        for x in 0..dots {
            let (mut sum, mut cover) = ([0.0f32; 3], 0.0f32);
            for v in 0..FINE {
                for u in 0..FINE {
                    let at = (y * FINE + v) * n + x * FINE + u;
                    if deep[at] != f32::MIN {
                        let dark = if parted[at] { between } else { 0.0 };
                        for k in 0..3 { sum[k] += inked[at][k] * (1.0 - dark) + LINE[k] * dark; }
                        cover += 1.0;
                    } else if near[at] {
                        for k in 0..3 { sum[k] += LINE[k] * 0.88; }
                        cover += 0.88;
                    } else if pale[at] {
                        for k in 0..3 { sum[k] += RIM[k] * 0.42; }
                        cover += 0.42;
                    }
                }
            }
            for v in sum { out.push(if cover > 0.0 { (v / cover).round().clamp(0.0, 255.0) as u8 } else { 0 }); }
            out.push((cover / whole * 255.0).round() as u8);
        }
    }
    Some(out)
}

/// A colour in the light that falls on it. A lamp or a fire has its own.
fn colour(dye: Dye, light: f32) -> [f32; 3] {
    let (c, how) = match dye {
        Dye::Own(c, how) => (c, how),
        // What nobody has drawn keeps the ink of its stand-in.
        Dye::Ink(ink) => (match ink {
            Ink::Leaf | Ink::PaleLeaf => [126, 164, 78],
            Ink::DarkLeaf | Ink::Needle => [72, 108, 62],
            Ink::Blossom => [226, 160, 184],
            Ink::Grass | Ink::DryGrass => [158, 166, 92],
            Ink::Straw | Ink::Grain | Ink::Amber => [220, 185, 94],
            Ink::Water => [93, 159, 196],
            Ink::Bark | Ink::DarkHide | Ink::Mud => [110, 82, 58],
            Ink::Hide | Ink::Russet => [160, 106, 60],
            Ink::WhiteHide | Ink::Snow | Ink::Steam => [240, 236, 226],
            _ => [150, 140, 125],
        }, Behaves::Plain),
    };
    let c = c.map(f32::from);
    match how {
        Behaves::Glowing => c,
        // By day a window shows the sky.
        Behaves::Glass => [c[0] * 0.62 + 66.0, c[1] * 0.62 + 82.0, c[2] * 0.62 + 92.0].map(|v| v * light),
        _ => c.map(|v| v * light),
    }
}
