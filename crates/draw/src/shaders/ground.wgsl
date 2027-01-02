// The ground, the water, the face of a cut, and the same ground seen from straight above for
// the map views.

struct TractRow { left: vec4<f32>, right: vec4<f32>, lines: vec4<f32> }

@group(2) @binding(0) var<storage, read> slots: array<vec4<f32>>;
@group(2) @binding(3) var<storage, read> tracts: array<TractRow>;

// First for each patch where its own list begins, and then the lists: what each field of it wears now and next, and how
// high these stand.
@group(2) @binding(5) var<storage, read> worn: array<u32>;

struct GroundIn {
    @location(0) at: vec3<f32>,
    @location(1) up: vec4<f32>,       // and which corner of its triangle this is, 4 more if it is lifted by what stands there, and 8 if it says how much wood there is
    // What the three corners of the triangle wear: an ink, or a place in the list of its patch. And two more bytes: of a field which
    // way its rows run and its own shade, of water its depth.
    @location(2) wears: vec4<u32>,
    @location(4) tract: u32,
    @location(5) slot: u32,
}

struct GroundOut {
    @builtin(position) spot: vec4<f32>,
    @location(0) rel: vec3<f32>,
    @location(1) up: vec3<f32>,
    @location(2) share: vec3<f32>,
    @location(3) tone: vec4<f32>,     // and how high it lies, in metres as tall as life, and which share of it is wood
    // The inks of the three corners, one upon the other: now, and next.
    @location(4) @interpolate(flat) inks: vec2<u32>,
}

// The first number from which on what a corner wears goes by the calendar (`GroundMesh::WORN`).
const WORN: u32 = 64u;

fn look_up(wears: u32, slot: u32) -> vec4<u32> {
    if (wears < WORN) { return vec4<u32>(wears, wears, 0u, 0u); }
    let w = worn[worn[slot] + wears - WORN];
    return vec4<u32>(w & 0xFFu, (w >> 8u) & 0xFFu, (w >> 16u) & 0xFFu, w >> 24u);
}

fn corner_of(in: GroundIn) -> u32 { return u32(round(in.up.w * 127.0)); }

// How high a corner lies with what stands on it.
fn lifted(in: GroundIn) -> vec3<f32> {
    let corner = corner_of(in);
    if ((corner & 4u) == 0u) { return in.at; }
    let w = look_up(in.wears[corner & 3u], in.slot);
    return in.at + vec3<f32>(0.0, mix(f32(w.z), f32(w.w), scene.season.x) / 64.0, 0.0);
}

fn place_of(at: vec3<f32>, slot: u32) -> vec3<f32> {
    let s = slots[slot];
    return vec3<f32>(s.x + at.x, at.y * scene.bounce.w + s.y, s.z + at.z);
}

fn corner_share(k: u32) -> vec3<f32> {
    return vec3<f32>(f32(k == 0u), f32(k == 1u), f32(k == 2u));
}

fn stood(in: GroundIn) -> GroundOut {
    var out: GroundOut;
    let at = lifted(in);
    let rel = place_of(at, in.slot);
    out.spot = look.to_window * vec4<f32>(rel, 1.0);
    out.rel = rel;
    // The land is stretched upward, and what leans leans more.
    out.up = normalize(vec3<f32>(in.up.x, in.up.y / scene.bounce.w, in.up.z) + vec3<f32>(0.0, 1e-5, 0.0));
    out.share = corner_share(corner_of(in) & 3u);
    let first = f32(in.wears.w & 0xFFu) / 255.0;
    let wooded = (corner_of(in) & 8u) != 0u;
    out.tone = vec4<f32>(select(first, 0.0, wooded), f32(in.wears.w >> 8u) / 255.0, at.y, select(0.0, first, wooded));
    let a = look_up(in.wears.x, in.slot);
    let b = look_up(in.wears.y, in.slot);
    let c = look_up(in.wears.z, in.slot);
    out.inks = vec2<u32>(a.x | (b.x << 8u) | (c.x << 16u), a.y | (b.y << 8u) | (c.y << 16u));
    return out;
}

@vertex
fn stand(in: GroundIn) -> GroundOut { return stood(in); }

// The coarsest ground of all, for wherever nothing else lies yet. It is seen at the same spots of the window and lies
// so many times as far off: behind all finer ground, however much higher than that it may stand, and before itself as it
// was. Some metres were not enough. In mountains its sides, a kilometre long, came through as slabs of sand, and in
// deep valleys it lay over the river.
const FURTHER: f32 = 1000.0;

@vertex
fn stand_under(in: GroundIn) -> GroundOut {
    var out = stood(in);
    out.spot = look.to_window * vec4<f32>(out.rel * FURTHER, 1.0);
    return out;
}

// The same of a patch that comes or goes or is seen in part, with where in it that is.
struct PassingOut {
    @builtin(position) spot: vec4<f32>,
    @location(0) rel: vec3<f32>,
    @location(1) up: vec3<f32>,
    @location(2) share: vec3<f32>,
    @location(3) tone: vec4<f32>,
    @location(4) @interpolate(flat) inks: vec2<u32>,
    @location(5) at: vec2<f32>,
    @location(6) @interpolate(flat) slot: u32,
}

fn cell_of(in: GroundIn) -> vec2<f32> { return in.at.xz / slots[in.slot].w * CELLS; }

@vertex
fn stand_passing(in: GroundIn) -> PassingOut {
    let g = stood(in);
    return PassingOut(g.spot, g.rel, g.up, g.share, g.tone, g.inks, cell_of(in), in.slot);
}

// ---------------------------------------------------------------- shadows

struct ShadeOut { @builtin(position) spot: vec4<f32>, @location(0) behind: f32 }

@vertex
fn stand_in_sun(in: GroundIn) -> ShadeOut {
    var out: ShadeOut;
    let rel = place_of(lifted(in), in.slot);
    out.spot = look.to_window * vec4<f32>(rel, 1.0);
    out.behind = behind_cut(rel);
    return out;
}

@fragment
fn shade(in: ShadeOut) {
    if (in.behind < 0.0) { discard; }
}

struct ShadePassingOut { @builtin(position) spot: vec4<f32>, @location(0) behind: f32, @location(1) at: vec2<f32>, @location(2) @interpolate(flat) slot: u32 }

@vertex
fn stand_in_sun_passing(in: GroundIn) -> ShadePassingOut {
    var out: ShadePassingOut;
    let rel = place_of(lifted(in), in.slot);
    out.spot = look.to_window * vec4<f32>(rel, 1.0);
    out.behind = behind_cut(rel);
    out.at = cell_of(in);
    out.slot = in.slot;
    return out;
}

// A shadow is looked up in many dots of its map at once, so there each dot sees one patch or the other.
@fragment
fn shade_passing(in: ShadePassingOut) {
    let n = strewn(in.spot.xy);
    let own = between(in.slot, in.at);
    if (in.behind < 0.0 || n < own.x || n >= own.y) { discard; }
}

// ---------------------------------------------------------------- the ground itself

fn ground_ink(k: u32, dry: f32) -> vec4<f32> {
    let row = palette.ground[k];
    return vec4<f32>(mix(row.now.rgb, row.dry.rgb, dry), row.now.w);
}

// Further off than this a square of the land is one field (`tree.rs` and `net.rs` of `scene`). What is seen only where each
// field is laid out for itself is gone by then, or the one would be parted from the other by a straight line.
const FAR_M: vec2<f32> = vec2<f32>(13000.0, 26000.0);

// No ground shows any more between the trees of a wood.
fn ink_so_far(k: u32, dry: f32, far: f32) -> vec4<f32> {
    if (far <= 0.0 || k != 3u) { return ground_ink(k, dry); }
    return mix(ground_ink(3u, dry), ground_ink(49u, dry), far);
}

// Where three inks meet in a triangle each keeps a clean zone of its own, and the line
// between two of them runs smoothly from one triangle to the next.
fn zones(inks: vec3<u32>, share: vec3<f32>, soft: f32, dry: f32, far: f32) -> vec4<f32> {
    let a = ink_so_far(inks.x, dry, far);
    if (inks.x == inks.y && inks.y == inks.z) { return a; }
    let b = ink_so_far(inks.y, dry, far);
    let c = ink_so_far(inks.z, dry, far);
    let k = zone(inks, share, soft);
    return a * k.x + b * k.y + c * k.z;
}

// How much of a dot each of the three has.
fn zone(inks: vec3<u32>, share: vec3<f32>, soft: f32) -> vec3<f32> {
    var w = share;
    if (inks.x == inks.y) { w = vec3<f32>(w.x + w.y, 0.0, w.z); }
    else if (inks.x == inks.z) { w = vec3<f32>(w.x + w.z, w.y, 0.0); }
    else if (inks.y == inks.z) { w = vec3<f32>(w.x, w.y + w.z, 0.0); }
    let most = max(w.x, max(w.y, w.z));
    let k = clamp((w - vec3<f32>(most - soft)) / soft, vec3<f32>(0.0), vec3<f32>(1.0));
    return k / max(k.x + k.y + k.z, 1e-4);
}

fn three(inks: u32) -> vec3<u32> { return vec3<u32>(inks & 0xFFu, (inks >> 8u) & 0xFFu, (inks >> 16u) & 0xFFu); }

// The ink of a dot, evenly from what it is now to what it is next.
fn ink_of(inks: vec2<u32>, share: vec3<f32>, soft: f32, dry: f32, far: f32) -> vec4<f32> {
    if (inks.x == inks.y || scene.season.x >= 1.0) { return zones(three(inks.y), share, soft, dry, far); }
    return mix(zones(three(inks.x), share, soft, dry, far), zones(three(inks.y), share, soft, dry, far), scene.season.x);
}

// What ways are made of: setts, earth, gravel, tar and the bed of a railway.
fn of_a_way(inks: vec3<u32>) -> vec3<f32> { return vec3<f32>(inks >= vec3<u32>(18u)) * vec3<f32>(inks <= vec3<u32>(22u)); }

// One of two maps laid over the land: the near one where it reaches, the wide one beyond.
struct Spread { near: vec2<f32>, wide: vec2<f32>, beyond: f32 }
fn spread(rel: vec3<f32>, first: vec4<f32>, second: vec4<f32>) -> Spread {
    var s: Spread;
    s.near = (rel.xz - first.xy) / first.z;
    s.wide = (rel.xz - second.xy) / second.z;
    let off = abs(s.near - 0.5) * 2.0;
    s.beyond = smoothstep(0.86, 0.98, max(off.x, off.y));
    return s;
}

fn read_spread(map: texture_2d_array<f32>, s: Spread, half: i32) -> vec4<f32> {
    let a = textureSampleLevel(map, even, s.near, half * 2, 0.0);
    let b = textureSampleLevel(map, even, s.wide, half * 2 + 1, 0.0);
    return mix(a, b, s.beyond);
}

// The values are kept more finely than the card can read between two dots, so that is done by hand.
fn value_in(uv: vec2<f32>, layer: i32) -> vec4<f32> {
    let size = vec2<i32>(textureDimensions(values).xy);
    let p = uv * vec2<f32>(size) - 0.5;
    let c = vec2<i32>(floor(p));
    let f = p - floor(p);
    let top = size - vec2<i32>(1, 1);
    let a = textureLoad(values, clamp(c, vec2<i32>(0, 0), top), layer, 0);
    let b = textureLoad(values, clamp(c + vec2<i32>(1, 0), vec2<i32>(0, 0), top), layer, 0);
    let d = textureLoad(values, clamp(c + vec2<i32>(0, 1), vec2<i32>(0, 0), top), layer, 0);
    let e = textureLoad(values, clamp(c + vec2<i32>(1, 1), vec2<i32>(0, 0), top), layer, 0);
    return mix(mix(a, b, f.x), mix(d, e, f.x), f.y);
}

fn read_values(s: Spread, half: i32) -> vec4<f32> {
    return mix(value_in(s.near, half * 2), value_in(s.wide, half * 2 + 1), s.beyond);
}

// From one row of a field to the next. As wide as a plough drawn as large as the houses would
// throw them, and as one can see them from the height at which one looks at a village.
const ROW_M: f32 = 9.0;

struct Painted { @location(0) colour: vec4<f32> }
struct InPart { @location(0) colour: vec4<f32>, @builtin(sample_mask) places: u32 }

@fragment
fn paint(in: GroundOut) -> Painted { return painted(in); }

// Where a patch ends that is seen in part, another begins, and between the two no dot may be left to nobody.
// So it reaches a dot further than its cells do.
fn places_of(spot: vec2<f32>, at: vec2<f32>, slot: u32) -> u32 {
    let by = fwidth(at) * 0.75;
    return passing(spot, between(slot, at - by)) | passing(spot, between(slot, at + by))
        | passing(spot, between(slot, at + vec2<f32>(by.x, -by.y))) | passing(spot, between(slot, at + vec2<f32>(-by.x, by.y)));
}

@fragment
fn paint_passing(in: GroundOut, @location(5) at: vec2<f32>, @location(6) @interpolate(flat) slot: u32) -> InPart {
    let places = places_of(in.spot.xy, at, slot);
    return InPart(painted(in).colour, places);
}

fn painted(in: GroundOut) -> Painted {
    let wide = fwidth(in.share);
    let dot_m = max(length(fwidth(in.rel.xz)), 1e-4);
    // A map view is worked out for every dot, whether or not it is on, because the card can
    // only tell how steeply something changes when all neighbouring dots work it out.
    let half = select(0, 1, in.spot.x > scene.focus.z);
    let side = scene.side[half];
    let on_figures = spread(in.rel, scene.figure_at[0], scene.figure_at[1]);
    // To read these by hand takes the card eight looks, so not where no view colours the land or draws lines on it.
    var value = vec4<f32>(0.0);
    if (max(scene.side[0].land.z, scene.side[0].land.w) + max(scene.side[1].land.z, scene.side[1].land.w) > 0.0) { value = read_values(on_figures, half); }
    let step_at = value.x / max(value.y, 1e-4);
    let step_wide = max(fwidth(step_at), 1e-5);
    let line_across = (scene.eye.x + in.rel.x + scene.eye.z + in.rel.z) * 0.70711;
    let hatch_wide = max(dot_m / max(side.hatch.y, 1e-3), 1e-4);

    if (behind_cut(in.rel) < 0.0) { discard; }

    let n = normalize(in.up);
    let soft = clamp(max(wide.x, max(wide.y, wide.z)) * 1.4, 0.004, 0.5);
    let far = smoothstep(FAR_M.x, FAR_M.y, length(in.rel));
    let air = weather_at(in.rel.xz, 0);
    var ink = ink_of(in.inks, in.share, soft, air.w, far);
    // The foot of a hedge is lost in what lies beside it (`GroundMesh::tone`).
    if (far > 0.0 && in.tone.y <= 0.0 && in.tone.x > 0.0) { ink = mix(ink, ground_ink(u32(round(in.tone.x * 255.0)) - 1u, air.w), far); }
    if (in.tone.w > 0.0) {
        // A wood lies where the land comes earlier in the order of trees than so much of it is wood. What is smaller than a dot evens out.
        let first = textureSampleLevel(order_of_trees, evenly, (in.rel.xz - scene.weather_at.xy) * scene.weather_at.zw, 0.0).x;
        let edge = clamp(dot_m / 900.0, 0.02, 0.35);
        ink = mix(ink, ground_ink(49u, air.w), smoothstep(-edge, edge, in.tone.w - first));
    }
    var col = ink.rgb;

    // A fine, even grain, the same everywhere, gone before it could flicker.
    let near_grain = 1.0 - smoothstep(0.35, 1.1, dot_m);
    let far_grain = 1.0 - smoothstep(4.0, 14.0, dot_m);
    let p = scene.fine.xy + in.rel.xz;
    if (far_grain > 0.0) {
        let g = (swell(p / 2.0, 512.0) - 0.5) * near_grain * 0.045 + (swell(p / 32.0, 32.0) - 0.5) * far_grain * 0.035;
        col = col * (1.0 + g);
    }
    // A field has a shade of its own beside the next, and rows that run its longer way.
    if (in.tone.y > 0.0) {
        let own = in.tone.y - 0.5;
        col = col * vec3<f32>(1.0 + 0.24 * own, 1.0 + 0.07 * own, 1.0 - 0.10 * own);
        let deep = mix(palette.ground[in.inks.x & 0xFFu].dry.w, palette.ground[in.inks.y & 0xFFu].dry.w, scene.season.x);
        let plain = 1.0 - smoothstep(1.2, 3.4, dot_m);
        if (deep > 0.0 && plain > 0.0) {
            let way = in.tone.x * 3.14159265;
            // From east round to north, while z runs south. A whole number of rows to the 1024 m
            // after which `p` begins anew, or they would jump whenever the eye goes so far.
            let across = dot(p, round(vec2<f32>(sin(way), cos(way)) * 1024.0 / ROW_M)) / 1024.0;
            // From close by each of them is three furrows.
            let close = 1.0 - smoothstep(0.22, 0.8, dot_m);
            let wave = mix(sin(across * 6.2831853), sin(across * 18.8495559), close * 0.65);
            col = col * (1.0 + wave * deep * plain * (1.0 + 0.5 * close));
        }
    }
    // Rain darkens the ground.
    col = col * (1.0 - 0.18 * scene.air.x);
    col = snowed_ground(col, ink.w, n, snow_at(air, in.tone.z), in.rel, dot_m);

    // What a map view does to the land. It is done to the ground alone, before the light
    // falls on it, so shade stays shade and the hills can still be seen.
    if (side.land.x > 0.0 || side.land.y > 0.0) {
        let grey = dot(col, vec3<f32>(0.30, 0.52, 0.18));
        let pale = vec3<f32>(0.80, 0.745, 0.62) * (0.90 + 0.16 * smoothstep(0.1, 0.8, grey));
        col = mix(col, pale, side.land.x);
        // On a relief map lie the water and the ways.
        let ways = dot(zone(three(in.inks.y), in.share, soft), of_a_way(three(in.inks.y)));
        col = mix(col, vec3<f32>(0.80, 0.755, 0.65), side.land.y * (1.0 - ways));
    }
    if (side.land.z > 0.0) {
        let f = read_spread(figures, on_figures, half);
        // Along a coast only half of what lies around is land. The share of land is in the
        // other map, so a colour is as strong there as inland.
        let solid = f.a / max(value.z, 1e-3);
        if (f.a > 1e-4) { col = mix(col, f.rgb / f.a, clamp(solid, 0.0, 1.0) * side.land.z); }
    }
    if (side.hatch.x > 0.0) {
        let s = spread(in.rel, scene.above_at[0], scene.above_at[1]);
        let h = read_spread(hatching, s, half);
        if (h.a > 0.02) {
            let across = abs(fract(line_across / side.hatch.y + side.hatch.z) - 0.5) * 2.0;
            let thick = clamp((h.a - 0.2) * 0.85 + 0.12, 0.08, 0.8);
            let line = 1.0 - smoothstep(thick - hatch_wide, thick + hatch_wide, across);
            // Too fine to be told apart: the same ink, evenly thin.
            let drawn = mix(line, thick, smoothstep(0.3, 0.6, hatch_wide));
            col = mix(col, h.rgb / h.a, drawn * smoothstep(0.02, 0.15, h.a) * 0.85);
        }
    }
    if (side.land.w > 0.5) {
        let known = smoothstep(0.35, 0.6, value.y / max(value.z, 1e-3));
        let off = abs(step_at - round(step_at)) / step_wide;
        let line = 1.0 - smoothstep(0.55, 1.45, off / max(scene.overlay.w, 0.5));
        // Where nearly all steps crowd into one dot there is a cliff and no line.
        let open = 1.0 - smoothstep(0.25, 0.5, step_wide);
        col = mix(col, side.lines.rgb, line * known * open * side.lines.a);
    }

    var out: Painted;
    out.colour = vec4<f32>(hazy(lit(col, n, in.rel), in.rel), blur_of(in.rel));
    return out;
}

// ---------------------------------------------------------------- the face of a cut

// How much of a line that is so wide lies in a dot, of lines a length of one apart.
fn ruled(x: f32, wide: f32, soft: f32) -> f32 { return 1.0 - smoothstep(wide - soft, wide + soft, abs(fract(x) - 0.5)); }

// The signs by which geologists tell rocks: crosses for granite, upright cracks for basalt, dashes for shale, slanting leaves for
// slate, courses of blocks for limestone, dots for sandstone. `p` is along the face and up it, in signs; `soft` is a dot of the picture.
fn sign_of(rock: u32, p: vec2<f32>, soft: f32) -> f32 {
    let row = floor(p.y);
    let odd = fract(row * 0.5) * 2.0;
    let cell = vec2<f32>(floor(p.x + odd * 0.5), row);
    let in_cell = vec2<f32>(fract(p.x + odd * 0.5), fract(p.y)) - 0.5;
    switch rock {
        case 23u: {
            let off = in_cell - (vec2<f32>(hash(cell), hash(cell + 31.0)) - 0.5) * 0.45;
            let cross = min(max(abs(off.x) - 0.15, abs(off.y)), max(abs(off.y) - 0.15, abs(off.x)));
            return 1.0 - smoothstep(0.035 - soft, 0.035 + soft, cross);
        }
        case 24u: {
            let own = (hash(cell) - 0.5) * 0.3;
            return (1.0 - smoothstep(0.04 - soft, 0.04 + soft, abs(in_cell.x - own))) * (1.0 - smoothstep(0.36 - soft, 0.36 + soft, abs(in_cell.y)));
        }
        case 25u: {
            return (1.0 - smoothstep(0.045 - soft, 0.045 + soft, abs(in_cell.y))) * (1.0 - smoothstep(0.3 - soft, 0.3 + soft, abs(in_cell.x - (hash(cell) - 0.5) * 0.3)));
        }
        case 26u: { return ruled(p.x * 0.8 + p.y * 1.3, 0.045, soft * 1.5); }
        case 27u: {
            let course = ruled(p.y, 0.035, soft);
            let joint = ruled(p.x * 0.5 + odd * 0.5, 0.0175, soft * 0.5);
            return max(course, joint);
        }
        case 28u: {
            let off = in_cell - (vec2<f32>(hash(cell), hash(cell + 31.0)) - 0.5) * 0.6;
            return 1.0 - smoothstep(0.075 - soft, 0.075 + soft, length(off));
        }
        case 29u: {
            let off = in_cell - vec2<f32>((hash(cell) - 0.5) * 0.6, 0.0);
            let dot_ = 1.0 - smoothstep(0.07 - soft, 0.07 + soft, length(off));
            return max(dot_, ruled(p.y * 0.5, 0.0175, soft * 0.5));
        }
        default: { return 0.0; }
    }
}

// It stands in its own even light, because the sun never shone on it. Every rock has its sign, as large on the picture from near and from far:
// the signs lie still in the rock, and go over into those of twice the size by degrees. What is not known has none, and is darker.
@fragment
fn paint_face(in: GroundOut) -> Painted {
    let wide = fwidth(in.share);
    let soft = clamp(max(wide.x, max(wide.y, wide.z)) * 1.4, 0.004, 0.5);
    let inks = three(in.inks.y);
    var ink = zones(inks, in.share, soft, 0.0, 0.0).rgb;
    let place = scene.eye.xyz + in.rel;
    let along = normalize(vec2<f32>(-scene.cut.y, scene.cut.x));
    let at = vec2<f32>(dot(place.xz, along), place.y);
    let size = log2(scene.eye.w * 0.028);
    let dot_m = max(fwidth(at.x), fwidth(at.y));
    var sign = 0.0;
    for (var i: i32 = 0; i < 2; i = i + 1) {
        let each = exp2(floor(size) + f32(i));
        let much = select(1.0 - fract(size), fract(size), i == 1);
        sign = sign + much * sign_of(inks.x, at / each, clamp(dot_m / each, 0.004, 0.3));
    }
    let pale = dot(ink, vec3<f32>(0.3, 0.6, 0.1));
    ink = mix(ink, ink * select(1.9, 0.52, pale > 0.12), sign * 0.62);
    if (inks.x == 22u) { ink = ink * 0.62; }
    let col = ink * mix(vec3<f32>(0.93, 0.90, 0.86), vec3<f32>(0.30, 0.33, 0.42), scene.sunlight.w);
    var out: Painted;
    out.colour = vec4<f32>(hazy(col, in.rel), blur_of(in.rel));
    return out;
}

// Shafts, galleries and tunnels are air: dark, a little lighter at the lamp's height.
@fragment
fn paint_hollow(in: GroundOut) -> Painted {
    var out: Painted;
    let ink = zones(three(in.inks.y), in.share, 0.02, 0.0, 0.0).rgb;
    out.colour = vec4<f32>(hazy(ink * 0.10 + vec3<f32>(0.018, 0.014, 0.011), in.rel), blur_of(in.rel));
    return out;
}

// ---------------------------------------------------------------- water

// Ice on a lake and on the sea: along the shore sooner than where it is deep, and first in floes. `water.rs` of `scene` has the same
// degrees, for the boats.
fn iced(lake: bool, deep: f32, w: vec4<f32>, rel: vec3<f32>) -> f32 {
    let at = select(mix(-4.0, -10.0, smoothstep(6.0, 22.0, deep)), -3.3, lake);
    let warm = select(w.x, w.y, lake) - at;
    if (warm > 1.2) { return 0.0; }
    let p = scene.fine.xy + rel.xz;
    let floes = (swell(p / 64.0, 16.0) + 0.5 * swell(p / 16.0, 64.0)) / 1.5 - 0.5;
    let far = smoothstep(4000.0, 20000.0, length(rel));
    return 1.0 - smoothstep(mix(-0.12, -1.0, far), mix(0.12, 1.0, far), warm + floes * 2.2 * (1.0 - far));
}

// Pale over the shallows, deep blue beyond, a rim of foam, and light that wanders over it.
@fragment
fn paint_water(in: GroundOut) -> Painted { return watered(in); }

@fragment
fn paint_water_passing(in: GroundOut, @location(5) at: vec2<f32>, @location(6) @interpolate(flat) slot: u32) -> InPart {
    let places = places_of(in.spot.xy, at, slot);
    return InPart(watered(in).colour, places);
}

// A swell that lies along the wind, which comes from the west and a little south: of its cells so many lie in 1024 metres along it and across.
// Half as many across have to be a whole number of times those after which it comes round again, or there would be a seam.
fn along_the_wind(p: vec2<f32>, cells: vec2<f32>) -> f32 {
    return swell_by(vec2<f32>(p.x, p.y + 0.5 * p.x) * cells / 1024.0, vec2<f32>(cells.x, cells.y * 0.5));
}

fn watered(in: GroundOut) -> Painted {
    let dot_m = max(length(fwidth(in.rel.xz)), 1e-4);
    let deep = in.tone.x * in.tone.x * 40.0;
    if (behind_cut(in.rel) < 0.0) { discard; }
    let pale = palette.ground[32].now.rgb;
    let what = three(in.inks.y).x;
    let was = three(in.inks.x).x;
    // Only a river wears ice by itself, for each has a cold of its own. It may be dry as well.
    let river = was == 34u || what == 34u || ((was == 36u || was == 5u) && (what == 36u || what == 5u));
    let water = weather_at(in.rel.xz, 1);
    let ice = select(select(iced(what == 35u, deep, water, in.rel), 0.0, what == 32u), mix(f32(was == 36u), f32(what == 36u), scene.season.x), river);
    let bare = mix(f32(was == 5u), f32(what == 5u), scene.season.x);
    // Toward its mouth a river becomes the sea or the lake that it runs into, by degrees.
    let to_lake = in.tone.y > 0.5;
    let joins = select(0.0, clamp(select(in.tone.y, in.tone.y - 128.0 / 255.0, to_lake) * 2.0, 0.0, 1.0), river);
    let own = mix(palette.ground[select(select(what, 33u, what == 32u), 34u, river)].now.rgb, palette.ground[select(33u, 35u, to_lake)].now.rgb, joins);
    let runs = f32(river) * (1.0 - joins);
    // A river is seen to the bed only along its edge, the sea and a lake as far as one can wade.
    var col = mix(pale, own, mix(smoothstep(0.8, 15.0, deep), smoothstep(-0.5, 0.7, deep), runs));
    // Where a ford goes through a river one looks down on its gravel.
    col = mix(col, palette.ground[20].now.rgb * vec3<f32>(1.16, 1.22, 1.14), (1.0 - smoothstep(0.0, 0.04, deep)) * runs * 0.55);
    col = mix(col, ground_ink(5u, 0.0).rgb, bare);
    col = mix(col, palette.ground[36].now.rgb, ice);
    let n = normalize(in.up);
    let p = scene.fine.xy + in.rel.xz;

    // The sea and a lake are told how far off their shore is. A river runs by its banks and has none.
    let off = in.tone.y * 255.0;
    // Out on open water it is a little darker here and a little paler there, in stretches as long as a town, and that is seen from higher up than all else.
    let wide_water = f32(!river) * smoothstep(60.0, 250.0, off) * (1.0 - ice) * (1.0 - smoothstep(3.0, 9.0, dot_m));
    if (wide_water > 0.0) { col = col * (1.0 + (along_the_wind(p + scene.wind.zw * 2.0, vec2<f32>(4.0, 12.0)) - 0.5) * 0.14 * wide_water); }
    let calm = 1.0 - smoothstep(1.5, 7.0, dot_m);
    if (calm > 0.0) {
        // Two slow swells through one another, long and thin along the wind. Where both are high the sky shows: in streaks out at sea, hardly any by the
        // shore and in a harbour, and a few small ones on a river. A little way up they are gone.
        let near = 1.0 - smoothstep(0.35, 1.9, dot_m);
        if (near > 0.0) {
            let s = along_the_wind(p + scene.wind.zw, vec2<f32>(16.0, 96.0)) * 0.55 + along_the_wind(p + scene.drift.xy, vec2<f32>(40.0, 144.0)) * 0.45;
            let open = select(smoothstep(30.0, 240.0, off), 0.35, river);
            let glint = smoothstep(0.0, 0.035, s - mix(0.86, 0.70, open)) * near;
            col = mix(col, vec3<f32>(0.80, 0.90, 0.92), glint * 0.22 * (1.0 - ice));
            // And small crests between them that come and go.
            let crest = along_the_wind(p * 4.0 + scene.wind.zw * 4.0, vec2<f32>(64.0, 384.0));
            col = mix(col, vec3<f32>(0.86, 0.93, 0.95), smoothstep(0.84, 0.90, crest) * 0.16 * (1.0 - ice) * (1.0 - smoothstep(0.12, 0.5, dot_m)) * open);
        }
        // The rim breathes. It is as many metres wide whether the shore is steep or flat.
        let breath = sin(scene.skylight.w * 0.6283185 + swell(p / 64.0, 16.0) * 9.0);
        let foam = (1.0 - smoothstep(5.5, 9.0, off - breath * 2.0)) * calm * f32(!river);
        col = mix(col, vec3<f32>(0.90, 0.93, 0.90), foam * 0.6 * (1.0 - ice));
    }
    // A river that runs down a slope is white with air, in streaks that run down with it.
    let falls = smoothstep(0.16, 0.55, length(n.xz) / max(n.y, 0.05)) * f32(river) * (1.0 - ice);
    if (falls > 0.0) {
        let down = normalize(n.xz + vec2<f32>(1e-5, 0.0));
        // So fast that they come round again in the ten minutes after which the seconds do.
        let flows = vec2<f32>(dot(p, down) - scene.skylight.w * 6.8266667, dot(p, vec2<f32>(-down.y, down.x)) * 4.0);
        let streak = mix(0.55, swell(flows / 8.0, 128.0), calm);
        col = mix(col, vec3<f32>(0.90, 0.94, 0.95), falls * (0.55 + 0.4 * streak));
    }
    // Seen along the water, it gives back the sky.
    let along = 1.0 - clamp(dot(-normalize(in.rel), n), 0.0, 1.0);
    col = mix(col, scene.haze.rgb, pow(along, 5.0) * 0.55);
    col *= mix(water_at_night(), 1.0, max(ice, bare));
    col = mix(col, snowed_ground(col, 1.0, n, snow_at(weather_at(in.rel.xz, 0), in.tone.z), in.rel, dot_m), max(ice, bare));
    // Shade lies on water more faintly than on land.
    let shade_now = mix(lit(col, n, in.rel), in_the_dark(col) * (scene.sunlight.rgb * scene.sun.y + scene.skylight.rgb), 0.35);
    var out: Painted;
    out.colour = vec4<f32>(hazy(shade_now, in.rel), blur_of(in.rel));
    return out;
}

// ---------------------------------------------------------------- from straight above

struct AboveOut {
    @builtin(position) spot: vec4<f32>,
    @location(0) figure: vec4<f32>,
    @location(1) value: vec4<f32>,
    @location(2) tall: f32,
}

@vertex
fn stand_above(in: GroundIn) -> AboveOut {
    var out: AboveOut;
    let rel = place_of(in.at, in.slot);
    out.spot = look.to_window * vec4<f32>(rel, 1.0);
    out.tall = in.at.y * scene.bounce.w;
    var ink = vec4<f32>(0.0);
    var line = vec2<f32>(0.0);
    if (in.tract < arrayLength(&tracts)) {
        let row = tracts[in.tract];
        ink = select(row.left, row.right, look.more.x > 0.5);
        line = select(row.lines.xy, row.lines.zw, look.more.x > 0.5);
    }
    out.figure = vec4<f32>(ink.rgb * ink.a, ink.a);
    // The third says how much of what lies around is land: water lies in no tract.
    out.value = vec4<f32>(line.x * line.y, line.y, f32(in.tract != 0xffffffffu), 1.0);
    return out;
}

struct Figures { @location(0) figure: vec4<f32>, @location(1) value: vec4<f32> }

@fragment
fn write_figures(in: AboveOut) -> Figures {
    var out: Figures;
    out.figure = in.figure;
    out.value = in.value;
    return out;
}

@fragment
fn write_height(in: AboveOut) -> @location(0) vec4<f32> {
    return vec4<f32>(in.tall, 0.0, 0.0, 1.0);
}
