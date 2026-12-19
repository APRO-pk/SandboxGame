// Copies the world to the screen. Inside the glass panels' rectangles it
// draws a blurred copy instead, because CSS blur in the webview cannot see
// the native world under it.

struct Panels {
    count: u32,
    radius_px: f32,
    _pad: vec2<f32>,
    rects: array<vec4<f32>, 16>, // x, y, width, height in physical pixels
};
@group(0) @binding(0) var scene: texture_2d<f32>;
@group(0) @binding(1) var samp: sampler;
@group(0) @binding(2) var<uniform> panels: Panels;

@vertex
fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    let x = f32((i << 1u) & 2u);
    let y = f32(i & 2u);
    return vec4<f32>(x * 2.0 - 1.0, 1.0 - y * 2.0, 0.0, 1.0);
}

@fragment
fn fs(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let size = vec2<f32>(textureDimensions(scene));
    let uv = pos.xy / size;
    var inside = false;
    for (var k = 0u; k < panels.count; k = k + 1u) {
        let r = panels.rects[k];
        if (pos.x >= r.x && pos.y >= r.y && pos.x < r.x + r.z && pos.y < r.y + r.w) {
            inside = true;
        }
    }
    if (!inside) {
        return textureSampleLevel(scene, samp, uv, 0.0);
    }
    // 25 taps on a 5 x 5 grid spread over the radius: cheap and soft enough
    // behind a tinted panel.
    var acc = vec4<f32>(0.0);
    let step = panels.radius_px / 2.0 / size;
    for (var y = -2; y <= 2; y = y + 1) {
        for (var x = -2; x <= 2; x = x + 1) {
            acc = acc + textureSampleLevel(scene, samp, uv + vec2<f32>(f32(x), f32(y)) * step, 0.0);
        }
    }
    return acc / 25.0;
}
