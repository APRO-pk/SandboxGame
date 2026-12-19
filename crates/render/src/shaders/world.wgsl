// The 3D world pass: sky, then instanced boxes and spheres lit by one sun.
// Positions arrive camera-relative (floating origin), depth is reversed-Z.

struct Frame {
    view_proj: mat4x4<f32>,
    sun_dir: vec4<f32>,      // towards the sun, w unused
    sun_color: vec4<f32>,    // linear, w = ambient strength
    sky_top: vec4<f32>,
    sky_horizon: vec4<f32>,
    inv_view_proj: mat4x4<f32>,
};
@group(0) @binding(0) var<uniform> frame: Frame;

struct VsIn {
    @location(0) pos: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) center: vec3<f32>,
    @location(3) half_size: vec3<f32>,
    @location(4) color: vec4<f32>,
};
struct VsOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) normal: vec3<f32>,
    @location(1) color: vec4<f32>,
};

@vertex
fn vs_mesh(v: VsIn) -> VsOut {
    var o: VsOut;
    let world = v.center + v.pos * v.half_size;
    o.clip = frame.view_proj * vec4<f32>(world, 1.0);
    o.normal = normalize(v.normal / v.half_size);
    o.color = v.color;
    return o;
}

@fragment
fn fs_mesh(i: VsOut) -> @location(0) vec4<f32> {
    let n = normalize(i.normal);
    let diffuse = max(dot(n, frame.sun_dir.xyz), 0.0);
    let ambient = frame.sun_color.w;
    let lit = i.color.rgb * (frame.sun_color.rgb * diffuse + vec3<f32>(ambient));
    return vec4<f32>(lit, 1.0);
}

// Sky: a full-screen triangle at the far plane (depth 0 in reversed-Z).
struct SkyOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) ndc: vec2<f32>,
};

@vertex
fn vs_sky(@builtin(vertex_index) i: u32) -> SkyOut {
    let x = f32((i << 1u) & 2u) * 2.0 - 1.0;
    let y = f32(i & 2u) * 2.0 - 1.0;
    var o: SkyOut;
    o.clip = vec4<f32>(x, y, 0.0, 1.0);
    o.ndc = vec2<f32>(x, y);
    return o;
}

@fragment
fn fs_sky(i: SkyOut) -> @location(0) vec4<f32> {
    let p = frame.inv_view_proj * vec4<f32>(i.ndc, 1.0, 1.0);
    let dir = normalize(p.xyz / p.w);
    let up = clamp(dir.y, 0.0, 1.0);
    let c = mix(frame.sky_horizon.rgb, frame.sky_top.rgb, sqrt(up));
    // A soft sun disc.
    let s = pow(max(dot(dir, frame.sun_dir.xyz), 0.0), 800.0);
    return vec4<f32>(c + frame.sun_color.rgb * s, 1.0);
}
