// The 3D world pass: instanced boxes, spheres and turned shapes, each with
// its own rotation, lit by one sun with a
// shadow map, then the sky. Positions arrive camera-relative (floating
// origin), depth is reversed-Z.

struct Frame {
    view_proj: mat4x4<f32>,
    sun_dir: vec4<f32>,      // towards the sun, w unused
    sun_color: vec4<f32>,    // linear, w = ambient strength
    sky_top: vec4<f32>,
    sky_horizon: vec4<f32>,
    inv_view_proj: mat4x4<f32>,
    light_view_proj: mat4x4<f32>,
    shadow: vec4<f32>,       // x = on, y = texel size, z = depth bias
};
@group(0) @binding(0) var<uniform> frame: Frame;
@group(0) @binding(1) var shadow_map: texture_depth_2d;
@group(0) @binding(2) var shadow_sampler: sampler_comparison;

struct VsIn {
    @location(0) pos: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) center: vec3<f32>,
    @location(3) half_size: vec3<f32>,
    @location(4) color: vec4<f32>,   // linear rgb, a = shine
    @location(5) right: vec3<f32>,   // the object's own x axis
    @location(6) up: vec3<f32>,      // the object's own y axis
};

// From the object's own frame to the world's (directions only).
fn to_world(v: VsIn, p: vec3<f32>) -> vec3<f32> {
    let fwd = cross(v.right, v.up);
    return v.right * p.x + v.up * p.y + fwd * p.z;
}
struct VsOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) normal: vec3<f32>,
    @location(1) color: vec4<f32>,
    @location(2) rel: vec3<f32>,
};

@vertex
fn vs_mesh(v: VsIn) -> VsOut {
    var o: VsOut;
    let world = v.center + to_world(v, v.pos * v.half_size);
    o.clip = frame.view_proj * vec4<f32>(world, 1.0);
    o.normal = normalize(to_world(v, v.normal / v.half_size));
    o.color = v.color;
    o.rel = world;
    return o;
}

fn lit_fraction(rel: vec3<f32>, n: vec3<f32>) -> f32 {
    if (frame.shadow.x < 0.5) {
        return 1.0;
    }
    // Normal offset keeps surfaces from shadowing themselves.
    let p = frame.light_view_proj * vec4<f32>(rel + n * 0.05, 1.0);
    let uv = vec2<f32>(p.x * 0.5 + 0.5, 0.5 - p.y * 0.5);
    if (uv.x < 0.0 || uv.x > 1.0 || uv.y < 0.0 || uv.y > 1.0 || p.z > 1.0) {
        return 1.0;
    }
    let d = p.z - frame.shadow.z;
    var sum = 0.0;
    for (var y = -1; y <= 1; y = y + 1) {
        for (var x = -1; x <= 1; x = x + 1) {
            sum = sum + textureSampleCompareLevel(shadow_map, shadow_sampler, uv + vec2<f32>(f32(x), f32(y)) * frame.shadow.y, d);
        }
    }
    return sum / 9.0;
}

@fragment
fn fs_mesh(i: VsOut) -> @location(0) vec4<f32> {
    if (i.color.a < 0.0) {
        // Glowing: flames and markers ignore the light.
        return vec4<f32>(i.color.rgb, 1.0);
    }
    let n = normalize(i.normal);
    let l = frame.sun_dir.xyz;
    let diffuse = max(dot(n, l), 0.0) * lit_fraction(i.rel, n);
    let ambient = frame.sun_color.w;
    // Stylised highlight for metals: shine 0 is matte paint, 1 is bare metal.
    let view = normalize(-i.rel);
    let h = normalize(l + view);
    let spec = i.color.a * pow(max(dot(n, h), 0.0), 40.0) * diffuse;
    let lit = i.color.rgb * (frame.sun_color.rgb * diffuse + vec3<f32>(ambient)) + frame.sun_color.rgb * spec * 0.5;
    return vec4<f32>(lit, 1.0);
}

// Shadow pass: depth only, from the sun.
@vertex
fn vs_shadow(v: VsIn) -> @builtin(position) vec4<f32> {
    let world = v.center + to_world(v, v.pos * v.half_size);
    return frame.light_view_proj * vec4<f32>(world, 1.0);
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
    let s = pow(max(dot(dir, frame.sun_dir.xyz), 0.0), 800.0);
    return vec4<f32>(c + frame.sun_color.rgb * s, 1.0);
}
