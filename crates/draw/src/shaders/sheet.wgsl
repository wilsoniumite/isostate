// The flat sheet on top: boxes, lines, bands, discs, letters and small pictures, in the
// order they were put down. Every mark has four corners and knows its own shape, so its
// edges are smooth at any size.

struct Sheet { dots: vec4<f32> }   // the window; 1 if the card turns light into numbers itself
@group(0) @binding(0) var<uniform> sheet: Sheet;
@group(0) @binding(1) var letters: texture_2d<f32>;
@group(0) @binding(2) var plain: sampler;

struct MarkIn {
    @location(0) ab: vec4<f32>,      // corners in dots, left above, right above
    @location(1) cd: vec4<f32>,      // right below, left below
    @location(2) clip: vec4<f32>,
    @location(3) fill: vec4<f32>,
    @location(4) edge: vec4<f32>,
    @location(5) shape: vec4<f32>,   // kind, round or half a width, how wide the edge, how soft
    @location(6) more: vec4<f32>,
}
struct Out {
    @builtin(position) spot: vec4<f32>,
    @location(0) at: vec2<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) @interpolate(flat) clip: vec4<f32>,
    @location(3) @interpolate(flat) fill: vec4<f32>,
    @location(4) @interpolate(flat) edge: vec4<f32>,
    @location(5) @interpolate(flat) shape: vec4<f32>,
    @location(6) @interpolate(flat) more: vec4<f32>,
}

@vertex
fn put(@builtin(vertex_index) v: u32, in: MarkIn) -> Out {
    var out: Out;
    let right = v == 1u || v == 2u || v == 4u;
    let below = v == 2u || v == 4u || v == 5u;
    var p = in.ab.xy;
    if (right && !below) { p = in.ab.zw; }
    if (right && below) { p = in.cd.xy; }
    if (!right && below) { p = in.cd.zw; }
    out.spot = vec4<f32>(p.x / sheet.dots.x * 2.0 - 1.0, 1.0 - p.y / sheet.dots.y * 2.0, 0.0, 1.0);
    out.at = p;
    out.uv = vec2<f32>(select(0.0, 1.0, right), select(0.0, 1.0, below));
    out.clip = in.clip;
    out.fill = in.fill;
    out.edge = in.edge;
    out.shape = in.shape;
    out.more = in.more;
    return out;
}

fn box(p: vec2<f32>, half: vec2<f32>, round: f32) -> f32 {
    let q = abs(p) - half + round;
    return length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0) - round;
}

fn over(top: vec4<f32>, under: vec4<f32>) -> vec4<f32> {
    let a = top.a + under.a * (1.0 - top.a);
    return vec4<f32>((top.rgb * top.a + under.rgb * under.a * (1.0 - top.a)) / max(a, 1e-4), a);
}

@fragment
fn paint(in: Out) -> @location(0) vec4<f32> {
    let slope = fwidth(in.uv);
    // Where a letter lies is told in dots, because the sheet of letters may grow.
    let dot = mix(in.more.xy, in.more.zw, in.uv);
    let ink = textureSampleLevel(letters, plain, dot / vec2<f32>(textureDimensions(letters)), 0.0).r;
    if (in.spot.x < in.clip.x || in.spot.y < in.clip.y || in.spot.x > in.clip.z || in.spot.y > in.clip.w) { discard; }
    let kind = u32(in.shape.x);
    var col = in.fill;
    if (kind == 0u) {
        // A box with round corners: its middle and half its size are in `more`.
        let d = box(in.at - in.more.xy, in.more.zw, in.shape.y);
        if (in.shape.w > 0.0) {
            // Its shadow: the same box, out of focus.
            let t = clamp(0.5 - d / (2.0 * in.shape.w), 0.0, 1.0);
            col.a = col.a * t * t * (3.0 - 2.0 * t);
        } else {
            let whole = clamp(0.5 - d, 0.0, 1.0);
            if (in.shape.z > 0.0) {
                let inner = clamp(0.5 - (d + in.shape.z), 0.0, 1.0);
                let rim = vec4<f32>(in.edge.rgb, in.edge.a * (1.0 - inner));
                col = over(rim, vec4<f32>(col.rgb, col.a * inner));
            }
            col.a = col.a * whole;
        }
    } else if (kind == 1u) {
        // A disc, or the slice of one between two angles, from the top with the clock.
        let p = in.at - in.more.xy;
        let r = length(p);
        let whole = clamp(0.5 - (r - in.shape.y), 0.0, 1.0);
        if (in.shape.z > 0.0) {
            let inner = clamp(0.5 - (r - in.shape.y + in.shape.z), 0.0, 1.0);
            let rim = vec4<f32>(in.edge.rgb, in.edge.a * (1.0 - inner));
            col = over(rim, vec4<f32>(col.rgb, col.a * inner));
        }
        let turn = in.more.w - in.more.z;
        if (turn < 6.2831) {
            var t = atan2(p.x, -p.y) - in.more.z;
            t = t - floor(t / 6.2831853) * 6.2831853;
            // Smooth along both straight sides of the slice.
            let mid = turn * 0.5;
            col.a = col.a * clamp(0.5 + (mid - abs(t - mid)) * r, 0.0, 1.0);
        }
        col.a = col.a * whole;
    } else if (kind == 2u) {
        col.a = col.a * ink;
    } else if (kind == 3u) {
        // A stretch of a line: `more` has how far along it begins and ends, and its dashes.
        let across = (in.uv.y - 0.5) * 2.0 * (in.shape.y + 1.0);
        col.a = col.a * clamp(in.shape.y + 0.5 - abs(across), 0.0, 1.0);
        if (in.more.z > 0.0) {
            let along = mix(in.more.x, in.more.y, in.uv.x);
            let off = abs(fract(along / (in.more.z * 2.0)) - 0.5) * in.more.z * 2.0 - in.more.z * 0.5;
            col.a = col.a * clamp(0.5 + off, 0.0, 1.0);
        }
        if (in.shape.y < 0.5) { col.a = col.a * in.shape.y * 2.0; }
    } else if (kind == 5u) {
        // A picture in its own colours: four squares side by side, how red, green, blue and solid.
        let at = vec2<i32>(floor(dot));
        let wide = i32(in.shape.y);
        let red = textureLoad(letters, at, 0).r;
        let green = textureLoad(letters, at + vec2<i32>(wide, 0), 0).r;
        let blue = textureLoad(letters, at + vec2<i32>(wide * 2, 0), 0).r;
        let solid = textureLoad(letters, at + vec2<i32>(wide * 3, 0), 0).r;
        col = vec4<f32>(red, green, blue, solid * col.a);
    } else {
        // Part of a band: smooth above and below, and nothing between it and the next part.
        let d = min(in.uv.y, 1.0 - in.uv.y) / max(slope.y, 1e-5);
        col.a = col.a * clamp(d + 0.5, 0.0, 1.0);
    }
    if (sheet.dots.z > 0.5) {
        let low = col.rgb / 12.92;
        let high = pow((max(col.rgb, vec3<f32>(0.0)) + 0.055) / 1.055, vec3<f32>(2.4));
        col = vec4<f32>(select(high, low, col.rgb < vec3<f32>(0.04045)), col.a);
    }
    return col;
}
