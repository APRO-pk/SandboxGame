// Pixel pass for the chemistry bench (pixelcore method).
// One art pixel = one grid cell, drawn as a block of scale x scale screen
// pixels. Light is computed from emitters, never painted, and the lit value
// picks one of the five steps of the cell's material ramp: a palette snap.

struct Params {
    art_size: vec2<u32>,
    scale: u32,
    light_count: u32,
    ambient: f32,
    _pad0: f32,
    _pad1: f32,
    _pad2: f32,
    // x, y in cells, radius in cells, intensity
    lights: array<vec4<f32>, 16>,
};

@group(0) @binding(0) var grid: texture_2d<u32>;
@group(0) @binding(1) var<uniform> params: Params;
// Five colours per material, material-major.
@group(0) @binding(2) var<uniform> palette: array<vec4<f32>, 40>;

@vertex
fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    let x = f32((i << 1u) & 2u);
    let y = f32(i & 2u);
    return vec4<f32>(x * 2.0 - 1.0, 1.0 - y * 2.0, 0.0, 1.0);
}

@fragment
fn fs(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let cell = vec2<u32>(u32(pos.x) / params.scale, u32(pos.y) / params.scale);
    let material = textureLoad(grid, vec2<i32>(cell), 0).r;
    // Emitters are drawn at full brightness.
    if (material == 4u) {
        return palette[material * 5u + 4u];
    }
    var light = params.ambient;
    let c = vec2<f32>(cell) + vec2<f32>(0.5, 0.5);
    for (var k = 0u; k < params.light_count; k = k + 1u) {
        let l = params.lights[k];
        let d = c - l.xy;
        light = light + l.w / (1.0 + dot(d, d) / (l.z * l.z));
    }
    let step = u32(clamp(floor(light * 4.0), 0.0, 4.0));
    return palette[material * 5u + step];
}
