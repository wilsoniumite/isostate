// Smoke and steam. A plume is a few round lumps that rise, swell, drift with the wind and
// are gone: solid and plain like everything else, so nothing has to be sorted and they
// throw shadows.

struct Plume {
    at: vec3<f32>,      // the mouth of the chimney, measured from the eye
    much: f32,
    ink: vec3<f32>,
    chance: f32,
}

@group(2) @binding(2) var<storage, read> plumes: array<Plume>;

const LUMPS: u32 = 8u;

struct LumpIn {
    @location(0) at: vec3<f32>,
    @location(1) face: vec3<f32>,
    @builtin(instance_index) which: u32,
}
struct LumpOut {
    @builtin(position) spot: vec4<f32>,
    @location(0) rel: vec3<f32>,
    @location(1) up: vec3<f32>,
    @location(2) ink: vec3<f32>,
}

fn lump(in: LumpIn) -> vec3<f32> {
    let p = plumes[in.which / LUMPS];
    let k = f32(in.which % LUMPS);
    // Each plume goes through a whole number of breaths in the ten minutes after which the
    // seconds begin again, so nothing leaps then.
    let breaths = floor(70.0 + p.chance * 30.0);
    let age = fract(scene.skylight.w / 600.0 * breaths + k / f32(LUMPS) + p.chance);
    let much = clamp(p.much, 0.0, 2.5);
    // Chimneys are drawn larger than life, and their smoke with them.
    let more = 1.0 + 1.4 * much;
    // Few lumps for a little smoke.
    let there = select(0.0, 1.0, k < 3.0 + 5.0 * min(much, 1.0));
    let size = there * more * (1.1 + 3.6 * age) * smoothstep(0.0, 0.07, age) * (1.0 - smoothstep(0.62, 1.0, age));
    let high = more * 24.0 * (1.0 - (1.0 - age) * (1.0 - age));
    let sway = vec2<f32>(sin(age * 5.0 + p.chance * 40.0 + k), cos(age * 4.0 + p.chance * 23.0 + k * 2.1)) * age * 1.8 * more;
    // One wind for the whole picture: from the west and a little south.
    let away = vec2<f32>(0.86, -0.51) * age * age * 20.0 * more + sway;
    return in.at * size + p.at + vec3<f32>(away.x, high, away.y);
}

@vertex
fn stand(in: LumpIn) -> LumpOut {
    var out: LumpOut;
    let rel = lump(in);
    out.spot = look.to_window * vec4<f32>(rel, 1.0);
    if (behind_cut(rel) < -14.0) { out.spot = vec4<f32>(0.0, 0.0, -1.0, 1.0); }
    out.rel = rel;
    out.up = in.face;
    out.ink = plumes[in.which / LUMPS].ink;
    return out;
}

@vertex
fn stand_in_sun(in: LumpIn) -> @builtin(position) vec4<f32> {
    return look.to_window * vec4<f32>(lump(in), 1.0);
}

@fragment
fn paint(in: LumpOut) -> @location(0) vec4<f32> {
    let n = normalize(in.up);
    // Light goes through smoke, so its dark side is not dark.
    let sun = max(dot(n, scene.sun.xyz) * 0.6 + 0.4, 0.0);
    let col = in.ink * (scene.sunlight.rgb * sun + mix(scene.bounce.rgb, scene.skylight.rgb, n.y * 0.5 + 0.5));
    return vec4<f32>(hazy(col, in.rel), blur_of(in.rel));
}
