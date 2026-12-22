// What a map view draws over the land as lines, discs and squares: flows with marks that
// move, borders, arcs from town to town, totals.
//
// Lines are as wide on the window as they are told to be, however far off the land is, and
// lie on the hills as they are drawn.

struct Stretch {
    before: vec4<f32>,  // x, z of the point before; how high above the ground it is; -
    a: vec4<f32>,       // x, z, height above the ground, points wide
    b: vec4<f32>,
    after: vec4<f32>,
    colour: vec4<f32>,
    run: vec4<f32>,     // metres along the line at a and at b; the whole line; 1 marks move, 2 an arc, 4 a border
    ends: vec4<f32>,    // of an arc: where it leaves the ground and where it comes down
}
struct Round {
    at: vec4<f32>,      // x, z, points across, 1 a square, 2 a ring
    colour: vec4<f32>,
}

@group(2) @binding(0) var<storage, read> stretches: array<Stretch>;
@group(2) @binding(1) var<storage, read> rounds: array<Round>;

fn height_in(uv: vec2<f32>, layer: i32) -> f32 {
    let size = vec2<i32>(textureDimensions(heights).xy);
    let p = uv * vec2<f32>(size) - 0.5;
    let c = vec2<i32>(floor(p));
    let f = p - floor(p);
    let top = size - vec2<i32>(1, 1);
    let a = textureLoad(heights, clamp(c, vec2<i32>(0, 0), top), layer, 0).x;
    let b = textureLoad(heights, clamp(c + vec2<i32>(1, 0), vec2<i32>(0, 0), top), layer, 0).x;
    let d = textureLoad(heights, clamp(c + vec2<i32>(0, 1), vec2<i32>(0, 0), top), layer, 0).x;
    let e = textureLoad(heights, clamp(c + vec2<i32>(1, 1), vec2<i32>(0, 0), top), layer, 0).x;
    return mix(mix(a, b, f.x), mix(d, e, f.x), f.y);
}

// How high the land is drawn at a place measured from the eye.
fn height_at(xz: vec2<f32>) -> f32 {
    let near = (xz - scene.above_at[0].xy) / scene.above_at[0].z;
    let off = abs(near - 0.5) * 2.0;
    if (max(off.x, off.y) < 0.98) { return height_in(near, 0); }
    return height_in((xz - scene.above_at[1].xy) / scene.above_at[1].z, 1);
}

struct LineOut {
    @builtin(position) spot: vec4<f32>,
    @location(0) across: f32,                    // dots from the middle of the line
    @location(1) half: f32,                      // dots from its middle to its edge
    @location(2) along: f32,                     // metres
    @location(3) rel: vec3<f32>,
    @location(4) @interpolate(flat) colour: vec4<f32>,
    @location(5) @interpolate(flat) kind: vec2<f32>,  // the marks: which kind of line, its length
}

fn on_land(p: vec4<f32>, s: Stretch) -> vec3<f32> {
    let xz = p.xy + scene.overlay.xy;
    var ground = 0.0;
    if (u32(s.run.w) / 2u % 2u == 1u) {
        // An arc swings from one end's height to the other's, whatever hills it passes over.
        let from_a = height_at(s.ends.xy + scene.overlay.xy);
        let from_b = height_at(s.ends.zw + scene.overlay.xy);
        let way = s.ends.zw - s.ends.xy;
        ground = mix(from_a, from_b, clamp(dot(p.xy - s.ends.xy, way) / max(dot(way, way), 1.0), 0.0, 1.0));
    } else {
        ground = height_at(xz);
    }
    return vec3<f32>(xz.x, max(ground, 0.0) + p.z - scene.eye.y, xz.y);
}

fn dots(spot: vec4<f32>) -> vec2<f32> {
    return spot.xy / max(spot.w, 1e-3) * scene.fine.zw * 0.5;
}

@vertex
fn draw_line(@builtin(vertex_index) v: u32, @builtin(instance_index) k: u32) -> LineOut {
    var out: LineOut;
    let s = stretches[k];
    let rel_a = on_land(s.a, s);
    let rel_b = on_land(s.b, s);
    var a = look.to_window * vec4<f32>(rel_a, 1.0);
    var b = look.to_window * vec4<f32>(rel_b, 1.0);
    let near = scene.ahead.w;
    let at_b = v == 1u || v == 2u || v == 4u;
    let right = v == 2u || v == 4u || v == 5u;
    if (a.w < near && b.w < near) {
        out.spot = vec4<f32>(0.0, 0.0, -1.0, 1.0);
        return out;
    }
    // What runs on behind the eye is cut off just before it.
    var ta = 0.0;
    var tb = 1.0;
    if (a.w < near) { ta = (near - a.w) / (b.w - a.w); }
    if (b.w < near) { tb = (near - a.w) / (b.w - a.w); }
    let whole_a = a;
    a = mix(whole_a, b, ta);
    b = mix(whole_a, b, tb);

    let da = dots(a);
    let db = dots(b);
    var way = db - da;
    let long = max(length(way), 1e-3);
    way = way / long;
    let side = vec2<f32>(way.y, -way.x);

    // Where two stretches meet, both end on the line that halves the bend, so nothing is
    // drawn twice and no gap opens.
    var corner = side;
    if (at_b && tb >= 1.0) {
        let next = look.to_window * vec4<f32>(on_land(s.after, s), 1.0);
        let on = dots(next) - db;
        if (next.w > near && length(on) > 0.5) { corner = bend(way, normalize(on)); }
    }
    if (!at_b && ta <= 0.0) {
        let last = look.to_window * vec4<f32>(on_land(s.before, s), 1.0);
        let on = da - dots(last);
        if (last.w > near && length(on) > 0.5) { corner = bend(normalize(on), way); }
    }
    let share = select(ta, tb, at_b);
    let half = max(mix(s.a.w, s.b.w, share) * scene.overlay.z, 1.0) * 0.5;
    let reach = half + 1.5;
    let hand = select(-1.0, 1.0, right);
    var spot = select(a, b, at_b);
    let moved = (select(da, db, at_b) + corner * reach * hand) / (scene.fine.zw * 0.5);
    // Toward the eye by a little, so that small rises between two points do not cover it.
    out.spot = vec4<f32>(moved * spot.w, spot.z * 1.03, spot.w);
    out.across = reach * hand;
    out.half = half;
    out.along = mix(s.run.x, s.run.y, share);
    out.rel = mix(rel_a, rel_b, share);
    out.colour = s.colour;
    out.kind = vec2<f32>(s.run.w, s.run.z);
    return out;
}

fn bend(a: vec2<f32>, b: vec2<f32>) -> vec2<f32> {
    let na = vec2<f32>(a.y, -a.x);
    let nb = vec2<f32>(b.y, -b.x);
    let sum = na + nb;
    let l = length(sum);
    if (l < 0.35) { return na; }
    let m = sum / l;
    return m / max(dot(m, na), 0.45);
}

@fragment
fn paint_line(in: LineOut) -> @location(0) vec4<f32> {
    let dot_m = max(fwidth(in.along), 1e-3);
    if (behind_cut(in.rel) < 0.0) { discard; }
    let off = abs(in.across);
    let solid = 1.0 - smoothstep(in.half - 0.6, in.half + 0.6, off);
    var col = in.colour.rgb;
    var a = in.colour.a * solid;
    let kind = u32(in.kind.x);
    if (kind % 2u == 1u && in.half > 0.9) {
        // Marks that travel the way the load goes. They stand so many dots apart; as the
        // player zooms, every second one fades and the rest take over.
        let apart = log2(dot_m * 64.0 * max(scene.overlay.z, 1.0));
        let step_m = exp2(floor(apart));
        let fade = fract(apart);
        let moved = in.along - scene.skylight.w * step_m * 0.4;
        // Arrow heads: the middle of the line runs ahead of its edges.
        let lean = off * dot_m * 0.9;
        let at = (moved + lean) / step_m;
        let mark = 1.0 - smoothstep(0.10, 0.10 + 2.0 * dot_m / step_m, abs(fract(at) - 0.5));
        let odd = abs(floor(at) - 2.0 * floor(floor(at) * 0.5));
        let there = mark * mix(1.0, 1.0 - fade, odd);
        col = mix(col, vec3<f32>(1.0, 0.97, 0.88), there * 0.75 * smoothstep(0.9, 2.2, in.half));
    }
    if (kind / 4u % 2u == 0u) {
        // A thin dark rim, so that a pale line can be read on pale land.
        col = mix(col, col * 0.62, smoothstep(in.half - 1.6, in.half - 0.4, off) * smoothstep(1.4, 2.4, in.half));
    }
    return vec4<f32>(hazy(col, in.rel * 0.35), a);
}

// ---------------------------------------------------------------- discs, squares, rings

struct RoundOut {
    @builtin(position) spot: vec4<f32>,
    @location(0) at: vec2<f32>,
    @location(1) @interpolate(flat) half: f32,
    @location(2) @interpolate(flat) kind: f32,
    @location(3) @interpolate(flat) colour: vec4<f32>,
}

@vertex
fn draw_round(@builtin(vertex_index) v: u32, @builtin(instance_index) k: u32) -> RoundOut {
    var out: RoundOut;
    let r = rounds[k];
    let xz = r.at.xy + scene.overlay.xy;
    let rel = vec3<f32>(xz.x, max(height_at(xz), 0.0) - scene.eye.y, xz.y);
    var spot = look.to_window * vec4<f32>(rel, 1.0);
    if (spot.w < scene.ahead.w || behind_cut(rel) < 0.0) {
        out.spot = vec4<f32>(0.0, 0.0, -1.0, 1.0);
        return out;
    }
    let corner = vec2<f32>(f32(v == 1u || v == 2u || v == 4u), f32(v == 2u || v == 4u || v == 5u)) * 2.0 - 1.0;
    let half = max(r.at.z * scene.overlay.z * 0.5, 1.5);
    let reach = half + 3.0;
    let moved = dots(spot) + corner * reach;
    out.spot = vec4<f32>(moved / (scene.fine.zw * 0.5) * spot.w, spot.z, spot.w);
    out.at = corner * reach;
    out.half = half;
    out.kind = r.at.w;
    out.colour = r.colour;
    return out;
}

@fragment
fn paint_round(in: RoundOut) -> @location(0) vec4<f32> {
    let kind = u32(in.kind);
    var off = length(in.at) - in.half;
    if (kind % 2u == 1u) {
        let q = abs(in.at) - vec2<f32>(in.half * 0.886 - 1.5);
        off = length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0) - 1.5;
    }
    let edge = 2.0 * max(scene.overlay.z, 1.0);
    let inside = 1.0 - smoothstep(-0.7, 0.7, off);
    let rim = inside * smoothstep(-edge - 0.7, -edge + 0.7, off);
    var fill = in.colour.a;
    if (kind / 2u % 2u == 1u) { fill = 0.0; }
    let a = max(rim * max(in.colour.a, 0.9), inside * fill);
    // The rim is the same ink, darker, so that discs that overlap can be counted.
    let col = mix(in.colour.rgb, in.colour.rgb * 0.45, rim * select(1.0, 0.25, kind / 2u % 2u == 1u));
    return vec4<f32>(col, a);
}

// ---------------------------------------------------------------- hatching, from above

struct HatchIn { @location(0) at: vec2<f32>, @location(1) colour: vec4<f32> }
struct HatchOut { @builtin(position) spot: vec4<f32>, @location(0) @interpolate(flat) colour: vec4<f32> }

@vertex
fn lay_hatch(in: HatchIn) -> HatchOut {
    var out: HatchOut;
    let xz = in.at + scene.overlay.xy;
    out.spot = look.to_window * vec4<f32>(xz.x, -scene.eye.y, xz.y, 1.0);
    // How close the lines are travels as how solid the ink is, a fifth at the least.
    out.colour = vec4<f32>(in.colour.rgb, 0.2 + 0.8 * clamp(in.colour.a, 0.0, 1.0));
    return out;
}

@fragment
fn write_hatch(in: HatchOut) -> @location(0) vec4<f32> {
    return vec4<f32>(in.colour.rgb * in.colour.a, in.colour.a);
}
