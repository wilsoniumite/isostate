// Houses, trees, carts and all else that is put together from the kit. Equal pieces are one
// shape, drawn many times: `which` tells the card whose turn it is.

struct Thing {
    at: vec3<f32>,
    turn: f32,
    size: vec3<f32>,
    // Nothing of it is higher than this: a house that is still rising, or falling in.
    top: f32,
    slot: u32,
    // How far it leans up a slope, for whatever drives along a road. Of what stands, how steep its ground is.
    tip: f32,
    // Two bytes nobody uses, chance, marks: grows with the hills (1), somebody is in (2), a tree (16); and over
    // them what the rooms are lit with: candles, oil, gas, electric light. And whether they are at
    // work all night (32), and whether its tip is a slope (64), or that of a fence along its length (128).
    more: u32,
    // Of a plant that is seen to flower one more than its month, 1 for January.
    blooms: u32,
}

@group(2) @binding(0) var<storage, read> slots: array<vec4<f32>>;
@group(2) @binding(1) var<storage, read> things: array<Thing>;

struct PieceIn {
    @location(0) at: vec3<f32>,
    @location(1) face: u32,   // which way it faces, three bytes, and its ink or how it behaves
    @location(2) which: u32,
    // Its own colour, if it has one. Of a plant that stands there with all its year: when this part of it is there (`Mesh::numbers`).
    @location(3) own: vec4<f32>,
}

// From here on the ink of a corner is no ink but says how its own colour behaves.
const OWN: u32 = 128u;
const LEAF: u32 = 129u;
const GLASS: u32 = 130u;
const METAL: u32 = 131u;
const GLOWING: u32 = 132u;
const BARE: u32 = 133u;
const FREEZES: u32 = 134u;
const NEEDLES: u32 = 135u;
// A leaf that falls, by the colour it turns before that.
const FALLS: u32 = 136u;
const FALLS_LAST: u32 = 139u;
const PETAL: u32 = 140u;

struct PieceOut {
    @builtin(position) spot: vec4<f32>,
    @location(0) rel: vec3<f32>,
    @location(1) up: vec3<f32>,
    @location(2) own: vec3<f32>,
    @location(3) weather: vec3<f32>,
    @location(4) @interpolate(flat) ink: u32,
    @location(5) @interpolate(flat) more: u32,
    @location(6) dye: vec3<f32>,
    // How well snow lies on it, and how it takes the light: below nought it glows, above it gleams.
    @location(7) @interpolate(flat) how: vec2<f32>,
}

// Numbers of a part that is always there, of what is there while the plant has leaves, and while it has none.
const ALWAYS: f32 = 254.5;
const IN_LEAF: f32 = 253.5;
const OUT_OF_LEAF: f32 = 252.5;

// Is a part of a plant there in this week? One tree is ahead of the next, and one leaf of the other.
fn is_there(in: PieceIn) -> bool {
    let number = in.own.w * 255.0;
    if (number > ALWAYS) { return true; }
    let t = things[in.which];
    let s = slots[t.slot];
    let rel = vec2<f32>(s.x + t.at.x, s.z + t.at.z);
    let chance = f32((t.more >> 16u) & 0xFFu) / 255.0;
    if ((in.face >> 24u) == PETAL) {
        if (t.blooms == 0u) { return false; }
        // From the one that flowers first to the last it is a fortnight.
        let share = in_flower(f32(t.blooms) - 0.5 + (chance - 0.5) * 0.6, weather_at(rel, 2).x);
        return share * 253.0 > number;
    }
    let w = weather_at(rel, 1);
    if (number > OUT_OF_LEAF) { return (min(w.z, 1.0 - w.w) > chance * 0.98 + 0.01) == (number > IN_LEAF); }
    return w.z > mix(number / 253.0, chance, 0.6) * 0.98 + 0.01;
}

struct Dyed { colour: vec3<f32>, how: vec2<f32> }

// From a colour as it is written on a page to amounts of light.
fn to_light(c: vec3<f32>) -> vec3<f32> {
    return select(pow((c + 0.055) / 1.055, vec3<f32>(2.4)), c / 12.92, c <= vec3<f32>(0.04045));
}

// What a corner looks like in this month, and how it behaves.
// Before it falls a leaf goes over into a colour of its kind, as light as it was.
fn turned_leaf(c: vec3<f32>, kind: u32, share: f32) -> vec3<f32> {
    var toward = vec3<f32>(0.62, 0.36, 0.07);
    if (kind == 1u) { toward = vec3<f32>(0.66, 0.24, 0.06); }
    if (kind == 2u) { toward = vec3<f32>(0.72, 0.50, 0.12); }
    if (kind == 3u) { toward = vec3<f32>(0.50, 0.17, 0.06); }
    let weigh = vec3<f32>(0.2126, 0.7152, 0.0722);
    let t = c * vec3<f32>(1.83, 0.93, 0.77);
    return mix(c, t * 0.4 + toward * (dot(t, weigh) / dot(toward, weigh)) * 0.6, share);
}

fn dyed(ink: u32, own: vec3<f32>, snow: f32, dry: f32, turned: f32) -> Dyed {
    var out: Dyed;
    if (ink < OWN) {
        let row = palette.pieces[ink];
        out.colour = mix(row.now.rgb, row.dry.rgb, dry);
        out.how = vec2<f32>(row.now.w, row.dry.w);
        return out;
    }
    out.colour = to_light(own);
    out.how = vec2<f32>(1.0, 0.0);
    let falls = ink >= FALLS && ink <= FALLS_LAST;
    if (ink == LEAF || falls) {
        // As light as it is of its own, and nearer to the green of the month.
        let turn = palette.pieces[53];
        let weigh = vec3<f32>(0.2126, 0.7152, 0.0722);
        let light = dot(out.colour, weigh);
        out.colour = mix(out.colour, turn.now.rgb * (light / dot(turn.now.rgb, weigh)), turn.now.w);
        out.colour = mix(out.colour, turn.dry.rgb * (light * 1.12 / dot(turn.dry.rgb, weigh)), turn.dry.w * dry);
        out.how.x = 0.6;
        if (falls && turned > 0.0) { out.colour = mix(out.colour, turned_leaf(to_light(own), ink - FALLS, 1.0), turned); }
    }
    if (ink == PETAL) { out.how.x = 0.6; }
    if (ink == GLASS) { out.how = vec2<f32>(0.3, 0.5); }
    if (ink == METAL) { out.how = vec2<f32>(0.8, 0.22); }
    if (ink == GLOWING) { out.how = vec2<f32>(0.0, -1.0); }
    if (ink == BARE) { out.how = vec2<f32>(0.0, 0.0); }
    if (ink == NEEDLES) { out.how = vec2<f32>(2.0, 0.0); }
    if (ink == FREEZES) {
        out.colour = mix(out.colour, vec3<f32>(0.78, 0.86, 0.89), smoothstep(0.1, 0.5, snow));
        out.how = vec2<f32>(0.5, 0.45);
    }
    return out;
}

struct Stood { rel: vec3<f32>, up: vec3<f32>, own: vec3<f32> }

fn turned(p: vec3<f32>, turn: f32, tip: f32) -> vec3<f32> {
    // First its nose up the slope, which looks toward -z; then round.
    let a = cos(tip);
    let b = sin(tip);
    let q = vec3<f32>(p.x, p.y * a - p.z * b, p.z * a + p.y * b);
    let c = cos(turn);
    let s = sin(turn);
    return vec3<f32>(q.x * c + q.z * s, q.y, q.z * c - q.x * s);
}

// From near by every tree stays where it is under a map view, so that one knows where one is.
// From further off it stands for a whole wood, and would hide the colours it stands on.
fn woods_left() -> f32 {
    let mapped = max(max(scene.side[0].land.x, scene.side[0].land.y), max(scene.side[0].land.z, scene.side[0].land.w));
    let other = max(max(scene.side[1].land.x, scene.side[1].land.y), max(scene.side[1].land.z, scene.side[1].land.w));
    return 1.0 - step(0.01, max(mapped, other)) * smoothstep(5000.0, 14000.0, scene.eye.w);
}

fn stand_piece(in: PieceIn) -> Stood {
    let t = things[in.which];
    let s = slots[t.slot];
    var size = t.size;
    if ((t.more & 0x1000000u) != 0u) { size.y = size.y * scene.bounce.w; }
    if ((t.more & 0x10000000u) != 0u) { size = size * woods_left(); }
    var own = in.at * size;
    // What is higher than it has got so far lies on top as a lid, nearly flat: pressed into one plane the roof and
    // its windows fought for every dot.
    own.y = min(own.y, t.top + max(own.y - t.top, 0.0) * 0.03);
    // What climbs is pushed up more and more along its way and not leant over: its masts, piers and posts stay upright.
    // A fence does so toward its right, and a bridge as well; wires toward their front.
    let fence = (t.more & 0x80000000u) != 0u;
    let climbs = (t.more & 0x40000000u) != 0u;
    let up_in_one = t.tip * scene.bounce.w;
    let along = select(vec2<f32>(0.0, 0.0), select(vec2<f32>(0.0, -up_in_one), vec2<f32>(up_in_one, 0.0), fence || (t.more & 0x1000000u) != 0u), fence || climbs);
    let tip = select(t.tip, 0.0, fence || climbs);
    let up = unpack4x8snorm(in.face).xyz / max(size, vec3<f32>(1e-3)) + vec3<f32>(0.0, 1e-6, 0.0);
    var out: Stood;
    out.own = own;
    out.up = turned(normalize(up - vec3<f32>(along.x * up.y, 0.0, along.y * up.y)), t.turn, tip);
    own.y += dot(along, own.xz);
    out.rel = turned(own, t.turn, tip) + vec3<f32>(s.x + t.at.x, s.y + t.at.y * scene.bounce.w, s.z + t.at.z);
    return out;
}

@vertex
fn stand(in: PieceIn) -> PieceOut { return stood(in); }

// The same of a patch that comes or goes or is seen in part, with the numbers it has where this thing stands.
struct PassingOut {
    @builtin(position) spot: vec4<f32>,
    @location(0) rel: vec3<f32>,
    @location(1) up: vec3<f32>,
    @location(2) own: vec3<f32>,
    @location(3) weather: vec3<f32>,
    @location(4) @interpolate(flat) ink: u32,
    @location(5) @interpolate(flat) more: u32,
    @location(6) dye: vec3<f32>,
    @location(7) @interpolate(flat) how: vec2<f32>,
    @location(8) @interpolate(flat) between: vec2<f32>,
}

// By the cell in which it stands, for all of it: no house is cut in two.
fn between_of(which: u32) -> vec2<f32> {
    let t = things[which];
    return between(t.slot, t.at.xz / slots[t.slot].w * CELLS);
}

@vertex
fn stand_passing(in: PieceIn) -> PassingOut {
    let p = stood(in);
    let own = between_of(in.which);
    var spot = p.spot;
    if (own.y <= own.x) { spot = vec4<f32>(0.0, 0.0, -1.0, 1.0); }
    return PassingOut(spot, p.rel, p.up, p.own, p.weather, p.ink, p.more, p.dye, p.how, own);
}

fn stood(in: PieceIn) -> PieceOut {
    let t = things[in.which];
    let p = stand_piece(in);
    var out: PieceOut;
    out.spot = look.to_window * vec4<f32>(p.rel, 1.0);
    out.rel = p.rel;
    out.up = p.up;
    out.own = p.own;
    let air = weather_at(s_of(t), 0);
    let chance = f32((t.more >> 16u) & 0xFFu) / 255.0;
    out.weather = vec3<f32>(snow_at(air, t.at.y), air.w, chance);
    out.ink = in.face >> 24u;
    out.more = t.more;
    var turned = 0.0;
    if (out.ink >= FALLS && out.ink <= FALLS_LAST) {
        let begins = mix(chance, in.own.w, 0.35) * 0.7;
        turned = smoothstep(begins, begins + 0.3, weather_at(s_of(t), 1).w);
    }
    let d = dyed(out.ink, in.own.rgb, out.weather.x, out.weather.y, turned);
    out.dye = d.colour;
    out.how = d.how;
    // A thing before the line of a cut is taken away whole. No house is sliced in two, and a
    // winding tower stays over its own shaft.
    if (behind_cut(vec3<f32>(s_of(t).x, 0.0, s_of(t).y)) < -14.0 || !is_there(in)) { out.spot = vec4<f32>(0.0, 0.0, -1.0, 1.0); }
    return out;
}

fn s_of(t: Thing) -> vec2<f32> {
    let s = slots[t.slot];
    return vec2<f32>(s.x + t.at.x, s.z + t.at.z);
}

fn in_the_sun(in: PieceIn) -> vec4<f32> {
    let t = things[in.which];
    if (behind_cut(vec3<f32>(s_of(t).x, 0.0, s_of(t).y)) < -14.0 || !is_there(in)) { return vec4<f32>(0.0, 0.0, -1.0, 1.0); }
    return look.to_window * vec4<f32>(stand_piece(in).rel, 1.0);
}

@vertex
fn stand_in_sun(in: PieceIn) -> @builtin(position) vec4<f32> { return in_the_sun(in); }

struct ShadePassingOut { @builtin(position) spot: vec4<f32>, @location(0) @interpolate(flat) own: vec2<f32> }

@vertex
fn stand_in_sun_passing(in: PieceIn) -> ShadePassingOut {
    let own = between_of(in.which);
    if (own.y <= own.x) { return ShadePassingOut(vec4<f32>(0.0, 0.0, -1.0, 1.0), own); }
    return ShadePassingOut(in_the_sun(in), own);
}

@fragment
fn shade_passing(in: ShadePassingOut) {
    let n = strewn(in.spot.xy);
    if (n < in.own.x || n >= in.own.y) { discard; }
}

@fragment
fn paint(in: PieceOut) -> @location(0) vec4<f32> { return painted(in); }

struct InPart { @location(0) colour: vec4<f32>, @builtin(sample_mask) places: u32 }

@fragment
fn paint_passing(in: PieceOut, @location(8) @interpolate(flat) own: vec2<f32>) -> InPart {
    return InPart(painted(in), passing(in.spot.xy, own));
}

fn painted(in: PieceOut) -> vec4<f32> {
    let n = normalize(in.up);
    let night = scene.sunlight.w;
    // Which way the wall looks in the piece's own measure.
    let wall = abs(cross(dpdx(in.own), dpdy(in.own)));
    var col = in.dye;
    var light = in.how.y;
    let glass = in.ink == 16u || in.ink == 17u || in.ink == GLASS;
    if (in.ink == 17u) { col = palette.pieces[16].now.rgb; light = palette.pieces[16].dry.w; }
    // No two neighbours are quite the same shade.
    col = col * (0.965 + 0.07 * in.weather.z);
    // Where a thing meets the ground less light comes in. A colour of its own has that in it.
    if (in.ink < OWN) { col = col * mix(0.80, 1.0, smoothstep(0.0, 2.6, in.own.y)); }
    col = col * (1.0 - 0.10 * scene.air.x);

    // It lies on a slope or it has slid off: a roof is white or red and never pink. From one house to
    // the next it goes a little sooner or later, for some are better heated.
    var lies = snow_on(in.how.x, n, in.weather.x);
    if (in.how.x > 0.35 && in.how.x <= 1.0) {
        lies = smoothstep(0.38, 0.48, lies / in.how.x + (in.weather.z - 0.5) * 0.3) * mix(0.8, 1.0, in.how.x);
    }
    var out = lit(mix(col, SNOW, lies), n, in.rel);
    if (lies > 0.0) {
        // Snow throws the light on from grain to grain, so that a slope turned from a low sun is
        // nearly as bright as level ground. Without this such a roof stays dark and does not
        // look white.
        out = mix(out, lit_snow(n, in.rel), lies * 0.75);
    }
    if (light > 0.0) {
        let eye = normalize(in.rel);
        let mirror = reflect(eye, n);
        let sky = pow(1.0 - clamp(-dot(eye, n), 0.0, 1.0), 3.0) * 0.6 + 0.12;
        out = mix(out, scene.haze.rgb, light * sky * (1.0 - lies));
        out = out + scene.sunlight.rgb * pow(max(dot(mirror, scene.sun.xyz), 0.0), 40.0) * light * 0.5 * (1.0 - lies);
    }
    if (light < 0.0) {
        // Fire and lamps shine by themselves, by day as well.
        out = mix(out, in.dye * 1.5, mix(0.75, 1.0, night));
    }
    if (glass && night > 0.0) {
        // Behind some windows somebody is up. Which ones is the window's own chance.
        // It is told from the next along the wall and up it, and by the side of the house. Counting
        // through the wall as well made a pane flicker wherever a wall lay just on a line.
        let along = wall.z > wall.x;
        let out_of = select(in.own.x, in.own.z, along);
        let pane = floor(vec3<f32>(select(in.own.z, in.own.x, along) / 5.5, in.own.y / 6.5, select(1.0, 3.0, along) + step(0.0, out_of)));
        let awake = hash(vec2<f32>(pane.x * 7.0 + pane.z * 3.0 + 400.0, pane.y * 5.0 + floor(in.weather.z * 255.0 + 0.5) + 40.0));
        let home = (in.more & 0x2000000u) != 0u;
        // Where light is dear few sit up by it, and what they have is small and red.
        let by = (in.more >> 26u) & 3u;
        let lamps = palette.pieces[17].now.rgb;
        var share = 0.18;
        var shine = lamps * vec3<f32>(0.42, 0.27, 0.16);
        if (by == 1u) { share = 0.30; shine = lamps * vec3<f32>(0.62, 0.46, 0.30); }
        if (by == 2u) { share = 0.45; shine = lamps * vec3<f32>(0.85, 0.76, 0.58); }
        if (by == 3u) { share = 0.58; shine = lamps; }
        // It gets late, and one after another they go to bed; but not where a furnace is tended.
        share = select(share * scene.drift.w, 0.85, (in.more & 0x20000000u) != 0u);
        if (in.ink == 17u || (home && awake > 1.0 - share)) {
            out = mix(out, shine * mix(0.95, 1.35, awake), night * 0.92);
        }
    }
    return vec4<f32>(hazy(out, in.rel), blur_of(in.rel));
}

// The chosen thing on its own, for the line that is drawn round it.
@fragment
fn mark(in: PieceOut) -> @location(0) vec4<f32> {
    return vec4<f32>(1.0, 0.0, 0.0, 1.0);
}
