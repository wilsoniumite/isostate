// Smoke and steam. A plume is a row of round puffs that rise, swell, drift with the wind and
// thin out: close together and half clear, so that they run into one another. Where it leaves
// the chimney it is thick, and further on one sees the hills through it. Each puff fades toward
// its own rim, so nothing has a hard edge and nothing has to be sorted. What is as thin as that
// throws no shadow.

struct Plume {
    at: vec3<f32>,      // the mouth of the chimney, measured from the eye
    much: f32,
    ink: vec3<f32>,
    chance: f32,
    larger: f32,        // from afar one chimney stands for several, and its smoke with it
    thinner: f32,       // by so much while its patch comes or goes
    trail: vec2<f32>,   // how far a puff stays behind what goes on, from its first moment to its last
    low: f32,           // dust: it hardly rises, and is gone so many times sooner. Nought for smoke
}

@group(2) @binding(2) var<storage, read> plumes: array<Plume>;

const LUMPS: u32 = 18u;

struct LumpIn {
    @location(0) at: vec3<f32>,
    @builtin(instance_index) which: u32,
}
struct LumpOut {
    @builtin(position) spot: vec4<f32>,
    @location(0) rel: vec3<f32>,
    @location(1) up: vec3<f32>,
    @location(2) ink: vec3<f32>,
    @location(3) @interpolate(flat) thick: f32,
}

struct Lump { rel: vec3<f32>, thick: f32, age: f32 }

fn lump(in: LumpIn) -> Lump {
    let p = plumes[in.which / LUMPS];
    let k = f32(in.which % LUMPS);
    // Each plume goes through a whole number of breaths in the ten minutes after which the
    // seconds begin again, so nothing leaps then.
    let breaths = floor(34.0 + p.chance * 16.0) * max(p.low, 1.0);
    let age = fract(scene.skylight.w / 600.0 * breaths + k / f32(LUMPS) + p.chance);
    let much = clamp(p.much, 0.0, 2.5);
    // Chimneys are drawn larger than life, and their smoke with them.
    let more = (1.05 + 1.3 * much) * max(p.larger, 1.0);
    let own = 0.85 + 0.3 * fract(k * 0.618 + p.chance * 7.0);
    let dust = p.low > 0.0;
    let size = more * own * select(1.0 + 6.5 * pow(age, 0.8), 1.0 + 3.2 * pow(age, 0.7), dust) * smoothstep(0.0, 0.05, age);
    let high = more * select(27.0 * (1.0 - (1.0 - age) * (1.0 - age)), 0.7 + 3.4 * age, dust);
    let sway = vec2<f32>(sin(age * 5.0 + p.chance * 40.0 + k), cos(age * 4.0 + p.chance * 23.0 + k * 2.1)) * age * 1.5 * more;
    // One wind for the whole picture: from the west and a little south.
    let away = vec2<f32>(0.86, -0.51) * age * (0.35 + 0.65 * age) * select(40.0, 4.0, dust) * more + sway + p.trail * age;
    var out: Lump;
    out.rel = in.at * size + p.at + vec3<f32>(away.x, high, away.y);
    // A little smoke is thin from the first.
    out.thick = (select(0.42, 0.24, dust) + 0.42 * min(much, 1.0)) * smoothstep(0.0, 0.04, age) * pow(1.0 - age, 1.3) * (1.0 - p.thinner);
    out.age = age;
    return out;
}

@vertex
fn stand(in: LumpIn) -> LumpOut {
    var out: LumpOut;
    let l = lump(in);
    let p = plumes[in.which / LUMPS];
    out.spot = look.to_window * vec4<f32>(l.rel, 1.0);
    if (behind_cut(l.rel) < -14.0) { out.spot = vec4<f32>(0.0, 0.0, -1.0, 1.0); }
    out.rel = l.rel;
    out.up = in.at;
    // It grows paler as it mixes with the air.
    out.ink = mix(p.ink, vec3<f32>(0.80, 0.80, 0.79), 0.45 * l.age);
    out.thick = l.thick;
    return out;
}

@fragment
fn paint(in: LumpOut) -> @location(0) vec4<f32> {
    let n = normalize(in.up);
    // Light goes through smoke, so its dark side is not dark.
    let sun = max(dot(n, scene.sun.xyz) * 0.45 + 0.55, 0.0);
    let col = in.ink * (scene.sunlight.rgb * sun + mix(scene.bounce.rgb, scene.skylight.rgb, n.y * 0.5 + 0.5));
    // One looks through more of it in the middle of a puff than at its rim.
    let through = clamp(-dot(n, normalize(in.rel)), 0.0, 1.0);
    return vec4<f32>(hazy(col, in.rel), in.thick * smoothstep(0.05, 0.85, through));
}
