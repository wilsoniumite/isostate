// What all pictures of the region share: where the eye is, how the light falls, the inks,
// shadows and haze. It is put before each of the other files.
//
// Places are measured from the eye: x east, y up with the hills stretched, z south.
// Colours are amounts of light until `finish.wgsl` writes them for the screen.

struct Side {
    // How pale the land is laid, is only its shape left (1), how solid the colours of the
    // tracts are, are there lines of equal value (1).
    land: vec4<f32>,
    // The ink of those lines.
    lines: vec4<f32>,
    // Is anything hatched (1), metres from one hatching line to the next, how far the
    // pattern has slid.
    hatch: vec4<f32>,
}

struct Scene {
    eye: vec4<f32>,          // x, y, z on the region's sheet; w the metres to what is looked at
    fine: vec4<f32>,         // x and z within 1024 m; the window in dots
    ahead: vec4<f32>,        // w: the nearest that is drawn
    right: vec4<f32>,        // as long as half the window at a distance of one; w: seconds of people and goods, which stand still with the calendar
    up: vec4<f32>,
    sun: vec4<f32>,          // whence it shines; w how dark shadows are
    sunlight: vec4<f32>,     // w: 0 by day to 1 at night
    skylight: vec4<f32>,     // w: seconds of water, smoke and rain, begun again every ten minutes
    bounce: vec4<f32>,       // w: how many times too tall the land is
    haze: vec4<f32>,         // w: how thick, for each metre
    air: vec4<f32>,          // rain, snowfall, clouds, metres before haze begins
    wind: vec4<f32>,         // where the clouds are; where the light on the water is
    drift: vec4<f32>,        // the other light on the water; dots a metre takes at a distance of one
    cut: vec4<f32>,          // toward what stays, how far the eye is from the cut, 1 if there is one
    focus: vec4<f32>,        // metres to what is sharp, how narrow; where the window is parted, in dots; places looked at in a dot
    overlay: vec4<f32>,      // what is laid over the land is measured from here; dots to a point
    shade_dot: vec4<f32>,
    shade_slack: vec4<f32>,
    shade_to: array<mat4x4<f32>, 4>,
    figure_at: array<vec4<f32>, 2>,   // where the maps of the figures lie: corner, side, one dot
    above_at: array<vec4<f32>, 2>,    // the same for heights and hatching
    side: array<Side, 2>,
    weather_at: vec4<f32>,   // the map of the weather: its corner, east and south; what goes across it in a metre
    season: vec4<f32>,       // how far what the fields wear next has come, 0 to 1; the month, 0 to 12; nearer to snow with each metre up; 1 in the north, -1 in the south
    dusk: vec4<f32>,         // where the sun sets, east and south; how red it is there, and how strong a rainbow is
}

struct InkRow { now: vec4<f32>, dry: vec4<f32> }
struct Palette { ground: array<InkRow, 64>, pieces: array<InkRow, 56> }

struct Look { to_window: mat4x4<f32>, more: vec4<f32> }

@group(0) @binding(0) var<uniform> scene: Scene;
@group(0) @binding(1) var<uniform> palette: Palette;
@group(0) @binding(2) var weather_map: texture_2d_array<f32>;
@group(0) @binding(3) var evenly: sampler;
@group(0) @binding(4) var order_of_trees: texture_2d<f32>;

@group(1) @binding(0) var shadows: texture_depth_2d_array;
@group(1) @binding(1) var beyond: sampler_comparison;
@group(1) @binding(2) var even: sampler;
@group(1) @binding(3) var figures: texture_2d_array<f32>;
@group(1) @binding(4) var values: texture_2d_array<f32>;
@group(1) @binding(5) var hatching: texture_2d_array<f32>;
@group(1) @binding(6) var heights: texture_2d_array<f32>;

@group(3) @binding(0) var<uniform> look: Look;

// Snow in the sun: a little blue, and not as white as paper, or no shape is left in it.
const SNOW: vec3<f32> = vec3<f32>(0.76, 0.82, 0.91);

// ---------------------------------------------------------------- the weather

// What the time of the year has made of the land at a spot (`season.rs` of `scene` says what stands where). First how near to snow it is, at
// which height, how much there can be, and the drought; then how warm the sea and the lakes are, leaves, and which share of them has
// turned; then the months since the leaves came, and dust.
fn weather_at(rel: vec2<f32>, which: i32) -> vec4<f32> {
    return textureSampleLevel(weather_map, evenly, (rel - scene.weather_at.xy) * scene.weather_at.zw, which, 0.0);
}

// Snow at a height, 0 to 1, in metres as tall as life.
fn snow_at(w: vec4<f32>, high: f32) -> f32 { return clamp(w.x + (high - w.y) * scene.season.z, 0.0, 1.0) * w.z; }

// Is something in flower whose month is this? `season.rs` of `scene` has the same sum.
fn in_flower(month: f32, awake: f32) -> f32 {
    let off = scene.season.y - month + 6.0;
    return 1.0 - smoothstep(0.35, 0.65, abs(min(off - floor(off / 12.0) * 12.0 - 6.0, awake - 0.9)));
}

// ---------------------------------------------------------------- chance and grain

fn hash(i: vec2<f32>) -> f32 {
    var h = (u32(i.x) * 0x9E3779B1u) ^ (u32(i.y) * 0x85EBCA77u);
    h = h ^ (h >> 15u);
    h = h * 0x2C1B3C6Du;
    h = h ^ (h >> 12u);
    h = h * 0x297A2D39u;
    h = h ^ (h >> 15u);
    return f32(h & 0xFFFFu) / 65535.0;
}

fn hash_of(n: u32) -> f32 {
    return hash(vec2<f32>(f32(n & 0xFFFFu), f32(n >> 16u) + 17.0));
}

// Soft swells between 0 and 1 that come round again after so many cells.
fn swell(p: vec2<f32>, round: f32) -> f32 { return swell_by(p, vec2<f32>(round)); }

// The same with so many cells along and across.
fn swell_by(p: vec2<f32>, round: vec2<f32>) -> f32 {
    let cell = floor(p);
    let f = p - cell;
    let k = f * f * (3.0 - 2.0 * f);
    let a = cell - floor(cell / round) * round;
    let b = (cell + 1.0) - floor((cell + 1.0) / round) * round;
    return mix(
        mix(hash(a), hash(vec2<f32>(b.x, a.y)), k.x),
        mix(hash(vec2<f32>(a.x, b.y)), hash(b), k.x),
        k.y);
}

// ---------------------------------------------------------------- patches that come and go

// Which numbers from 0 to 1 a patch has in each cell of it while it changes places with others (`patches.rs`).
@group(2) @binding(4) var<storage, read> cells: array<u32>;
const CELLS: f32 = 8.0;

// `at` is a place in the patch, in cells from its north-west corner.
fn between(slot: u32, at: vec2<f32>) -> vec2<f32> {
    let k = vec2<u32>(clamp(floor(at), vec2<f32>(0.0), vec2<f32>(CELLS - 1.0)));
    let own = cells[slot * 64u + k.y * 8u + k.x];
    return vec2<f32>(f32(own >> 8u), f32(own & 0xFFu)) / 255.0;
}

// A number for each dot, strewn so evenly that neighbours are never alike.
fn strewn(spot: vec2<f32>) -> f32 {
    return fract(52.9829189 * fract(dot(floor(spot), vec2<f32>(0.06711056, 0.00583715))));
}

// In which of the places of a dot such a patch is seen. The numbers of the four are a quarter apart, so
// halfway through each dot is half of the old patch and half of the new one.
fn passing(spot: vec2<f32>, own: vec2<f32>) -> u32 {
    let many = max(u32(scene.focus.w), 1u);
    let first = strewn(spot);
    var out = 0u;
    for (var i: u32 = 0u; i < many; i = i + 1u) {
        let n = (f32(i) + first) / f32(many);
        if (n >= own.x && n < own.y) { out = out | (1u << i); }
    }
    return out;
}

// ---------------------------------------------------------------- light

fn shade_in(i: i32, q: vec3<f32>) -> f32 {
    let size = f32(textureDimensions(shadows).x);
    let uv = vec2<f32>(q.x * 0.5 + 0.5, 0.5 - q.y * 0.5);
    let depth = q.z - scene.shade_slack[i];
    // About a hand and a half of softness from near by, never less than two dots.
    let wide = clamp(0.45 / scene.shade_dot[i], 1.1, 2.0) / size;
    var sum = 0.0;
    var all = 0.0;
    for (var a: i32 = 0; a < 4; a = a + 1) {
        for (var b: i32 = 0; b < 4; b = b + 1) {
            let o = vec2<f32>(f32(a) - 1.5, f32(b) - 1.5);
            let w = (2.2 - abs(o.x)) * (2.2 - abs(o.y));
            sum = sum + w * textureSampleCompareLevel(shadows, beyond, uv + o * wide, i, depth);
            all = all + w;
        }
    }
    return sum / all;
}

// 1 in the sun, 0 in the shadow.
fn in_sun(rel: vec3<f32>, n: vec3<f32>) -> f32 {
    if (scene.sun.w <= 0.0) { return 1.0; }
    for (var i: i32 = 0; i < 4; i = i + 1) {
        let p = rel + n * scene.shade_dot[i] * 1.7;
        let q = (scene.shade_to[i] * vec4<f32>(p, 1.0)).xyz;
        let edge = max(abs(q.x), abs(q.y));
        if (edge < 0.96 && q.z < 1.0) {
            let here = shade_in(i, q);
            let last = smoothstep(0.82, 0.96, edge);
            if (last <= 0.0) { return here; }
            // Toward its edge a map hands over to the next by degrees, so that no line shows. At the eye's
            // feet there may be no next one: the wider ones begin further off.
            var next = 1.0;
            if (i < 3) {
                let r = (scene.shade_to[i + 1] * vec4<f32>(rel + n * scene.shade_dot[i + 1] * 1.7, 1.0)).xyz;
                if (max(abs(r.x), abs(r.y)) < 1.0 && r.z < 1.0) { next = shade_in(i + 1, r); }
            }
            return mix(here, next, last);
        }
    }
    return 1.0;
}

// The shadows of clouds, crossing the land.
fn under_clouds(rel: vec3<f32>) -> f32 {
    // From where one sees a whole region a cloud is a speck, and a sky full of them a stain.
    let cover = scene.air.z * (1.0 - smoothstep(20000.0, 90000.0, scene.eye.w));
    if (cover <= 0.01) { return 1.0; }
    let p = scene.wind.xy + rel.xz / 5200.0;
    // Pushed about by a slower swell, or one would see the squares it is made of.
    let q = p + vec2<f32>(swell(p + 31.7, 64.0), swell(p + 5.1, 64.0)) * 1.3;
    let n = swell(q, 64.0) * 0.58 + swell(q * 2.0 + 11.3, 128.0) * 0.28 + swell(q * 4.0 + 3.9, 256.0) * 0.14;
    let cloud = smoothstep(1.02 - cover, 1.32 - cover, n + 0.12);
    return 1.0 - 0.42 * cloud * scene.sun.w;
}

// By the light of the moon the eye tells light from dark and hardly one colour from the other, red least of all.
fn in_the_dark(ink: vec3<f32>) -> vec3<f32> {
    return mix(ink, vec3<f32>(dot(ink, vec3<f32>(0.16, 0.62, 0.22))) * vec3<f32>(0.92, 0.98, 1.10), 0.72 * scene.sunlight.w);
}

fn lit(ink: vec3<f32>, n: vec3<f32>, rel: vec3<f32>) -> vec3<f32> {
    let facing = dot(n, scene.sun.xyz);
    var sun = 0.0;
    if (facing > 0.0) {
        let open = mix(1.0, in_sun(rel, n), scene.sun.w);
        sun = facing * open * under_clouds(rel);
    }
    let above = mix(scene.bounce.rgb, scene.skylight.rgb, n.y * 0.5 + 0.5);
    return in_the_dark(ink) * (scene.sunlight.rgb * sun + above);
}

// Snow lies on what faces up, and on some things better than on others. What holds more than all of
// it is a fir, whose branches keep it on a slope that would shed it.
fn snow_on(holds: f32, n: vec3<f32>, snow: f32) -> f32 {
    let steep = saturate(holds - 1.0);
    return smoothstep(mix(0.35, 0.05, steep), mix(0.75, 0.5, steep), n.y) * smoothstep(0.04, 0.7, snow) * mix(min(holds, 1.0), 0.5, steep);
}
fn snowed(ink: vec3<f32>, holds: f32, n: vec3<f32>, snow: f32) -> vec3<f32> {
    return mix(ink, SNOW, snow_on(holds, n, snow));
}

// Snow on the ground. It does not thin out like a veil but lies in patches that grow together: it stays longest on slopes turned from
// the sun and in hollows, and is gone first from those that face it. What holds it badly, a yard or a road, has bare tracks.
fn snowed_ground(ink: vec3<f32>, holds: f32, n: vec3<f32>, snow: f32, rel: vec3<f32>, dot_m: f32) -> vec3<f32> {
    if (snow <= 0.0) { return ink; }
    // Measured from the corner of the region and turned, so that no row of them lies along anything, and pushed about, or one sees squares.
    let a = rel.xz - scene.weather_at.xy;
    let b = vec2<f32>(a.x * 0.829 + a.y * 0.559, a.y * 0.829 - a.x * 0.559) + vec2<f32>(3.0e5, 3.0e5);
    let p = b + (vec2<f32>(swell(b / 430.0, 65536.0), swell(b / 430.0 + 91.7, 65536.0)) - 0.5) * 420.0;
    // Each size of patch is there as long as it is more than some dots.
    let seen = 1.0 - smoothstep(vec3<f32>(3.0, 9.0, 26.0), vec3<f32>(9.0, 27.0, 80.0), vec3<f32>(dot_m));
    let drifts = (swell(p / 31.0, 65536.0) - 0.5) * 0.16 * seen.x + (swell(p / 97.0, 65536.0) - 0.5) * 0.24 * seen.y + (swell(p / 310.0, 65536.0) - 0.5) * 0.40 * seen.z;
    let sunny = n.z * scene.season.w * scene.bounce.w * 0.30;
    // All of it is covered when there is as much as there can be, and nothing where there is none.
    let much = snow + (drifts - sunny) * 4.0 * snow * (1.0 - min(snow, 1.0));
    let soft = 0.16;
    let lies = smoothstep(0.42 - soft, 0.42 + soft, much) * smoothstep(0.30, 0.62, n.y);
    let tracks = smoothstep(0.30, 0.70, holds + (swell((scene.fine.xy + rel.xz) / 4.0, 256.0) - 0.5) * 0.9);
    let on = mix(holds, tracks, 1.0 - smoothstep(0.6, 2.4, dot_m));
    return mix(ink, SNOW, lies * select(on, 1.0, holds >= 1.0));
}

// Snow on a slope, lit as if it lay level. A slope turned from the sun is in no shadow but its
// own, and that one does not count here.
fn lit_snow(n: vec3<f32>, rel: vec3<f32>) -> vec3<f32> {
    var open = 1.0;
    if (dot(n, scene.sun.xyz) > 0.02) { open = mix(1.0, in_sun(rel, n), scene.sun.w); }
    return SNOW * (scene.sunlight.rgb * scene.sun.y * open * under_clouds(rel) + scene.skylight.rgb);
}

// The colour of the air far off: where the sun goes down it is on fire.
fn air_toward(rel: vec3<f32>) -> vec3<f32> {
    if (scene.dusk.z <= 0.0) { return scene.haze.rgb; }
    let toward = max(dot(normalize(rel.xz + vec2<f32>(1e-4, 0.0)), scene.dusk.xy), 0.0);
    return mix(scene.haze.rgb, vec3<f32>(1.15, 0.50, 0.20), toward * toward * toward * 0.75 * scene.dusk.z);
}

fn hazy(col: vec3<f32>, rel: vec3<f32>) -> vec3<f32> {
    let gone = max(length(rel) - scene.air.w, 0.0) * scene.haze.w;
    return mix(air_toward(rel), col, exp(-gone));
}

// How far out of focus: below nought nearer, above it further. It travels beside the colour.
fn blur_of(rel: vec3<f32>) -> f32 {
    let deep = dot(rel, scene.ahead.xyz);
    return clamp((deep - scene.focus.x) / max(deep, 0.001) * scene.focus.y, -1.0, 1.0);
}

// The blue of water is daylight sent back from below. At night there is none, and it is the
// darkest thing in the land. For the water of the patches and the open sea beyond them alike.
fn water_at_night() -> f32 { return mix(1.0, 0.3, scene.sunlight.w); }

// ---------------------------------------------------------------- the cut through the land

// Metres behind the line of the cut. What is before it has been taken away.
fn behind_cut(rel: vec3<f32>) -> f32 {
    if (scene.cut.w < 0.5) { return 1.0; }
    return dot(rel.xz, scene.cut.xy) + scene.cut.z;
}
