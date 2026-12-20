//! The 3D world pass, surface-agnostic: it draws into any texture view, so
//! the same code renders the window and the offscreen test frames.
//!
//! - Floating origin: positions are made camera-relative in f64 on the CPU and
//!   sent to the GPU as f32, so a craft 300 km up is as precise as one on the pad.
//! - Reversed-Z depth with an infinite far plane.
//! - One sun with a shadow map, a sky that fades from the day or dusk ramp to
//!   the space ramp with altitude, boxes and spheres with a stylised shine.
//! - A composite pass that blurs the world under the glass panels' rectangles.
//! - [`RenderOptions::low_detail`] turns off shadows, blur and the sky fade,
//!   for slow lab PCs.

use sandbox_tokens::{Rgb, ramp};

/// What a mesh instance is drawn with. Round shapes have their axis along
/// the object's `up`, spanning -1 to +1 in its half size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Box,
    Sphere,
    /// A closed cylinder.
    Cylinder,
    /// A cone with its point at +1 (a nose cone).
    Cone,
    /// A rocket nozzle: narrow throat at +1, wide open bell at -1.
    Bell,
    /// A finely divided sphere for a planet seen from low orbit.
    Planet,
}

impl Shape {
    const ALL: [Shape; 6] = [
        Shape::Box,
        Shape::Sphere,
        Shape::Cylinder,
        Shape::Cone,
        Shape::Bell,
        Shape::Planet,
    ];

    fn index(self) -> usize {
        match self {
            Shape::Box => 0,
            Shape::Sphere => 1,
            Shape::Cylinder => 2,
            Shape::Cone => 3,
            Shape::Bell => 4,
            Shape::Planet => 5,
        }
    }
}

/// The world's x axis: the default `right` of an object.
pub const AXIS_X: [f64; 3] = [1.0, 0.0, 0.0];
/// The world's y axis: the default `up` of an object.
pub const AXIS_Y: [f64; 3] = [0.0, 1.0, 0.0];

/// One object in the world, positioned in metres from the pad centre.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Object {
    pub shape: Shape,
    pub center: [f64; 3],
    pub half_size: [f64; 3],
    /// sRGB colour from the tokens.
    pub color: Rgb,
    /// Whether clicks can select it.
    pub pickable: bool,
    /// 0 for matte paint up to 1 for bare metal. Negative means it glows:
    /// drawn at its own colour whatever the light (flames, markers).
    pub shine: f32,
    /// Whether it is drawn into the shadow map.
    pub casts_shadow: bool,
    /// The object's own x and y axes in the world (unit, at right angles):
    /// its rotation. Upright is `AXIS_X` and `AXIS_Y`.
    pub right: [f64; 3],
    pub up: [f64; 3],
}

impl Object {
    /// The object's third axis.
    #[must_use]
    pub fn forward(&self) -> [f64; 3] {
        cross(self.right, self.up)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    pub position: [f64; 3],
    pub look_at: [f64; 3],
    pub fov_deg: f64,
    /// Which way is up on screen: the world's y on the pad, the local
    /// vertical far downrange, so the horizon stays level.
    pub up: [f64; 3],
}

/// Everything one frame draws.
#[derive(Clone, Debug, PartialEq)]
pub struct Scene {
    pub camera: Camera,
    pub sun_elevation_deg: f64,
    pub objects: Vec<Object>,
    /// Camera height above the surface, m: the sky fades to space with it.
    pub altitude_m: f64,
    /// Where the shadow map is centred, in world metres, and how far it
    /// reaches. Shadows matter near the craft, not across the whole planet.
    pub shadow_focus: [f64; 3],
    pub shadow_radius_m: f64,
}

/// Which costly effects a frame uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RenderOptions {
    /// Blur the world under the glass panels.
    pub blur: bool,
    pub shadows: bool,
    /// The sky fades with altitude; off, it switches at the edge of space.
    pub atmosphere: bool,
}

impl RenderOptions {
    /// Every effect on.
    #[must_use]
    pub fn full() -> Self {
        RenderOptions {
            blur: true,
            shadows: true,
            atmosphere: true,
        }
    }

    /// The low-detail mode: no shadows, no blur, no sky fade.
    #[must_use]
    pub fn low_detail() -> Self {
        RenderOptions {
            blur: false,
            shadows: false,
            atmosphere: false,
        }
    }
}

/// Height at which the sky has become space, m. The Kármán line.
pub const SPACE_ALTITUDE_M: f64 = 100_000.0;

/// Shadow map size, texels a side.
pub const SHADOW_MAP_SIZE: u32 = 2048;

/// A glass panel's rectangle in physical pixels: x, y, width, height.
pub type Rect = [f32; 4];

type Mat4 = [[f64; 4]; 4];

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn norm(a: [f64; 3]) -> [f64; 3] {
    let l = dot(a, a).sqrt();
    [a[0] / l, a[1] / l, a[2] / l]
}

/// Near plane distance, m. The far plane is at infinity.
const NEAR: f64 = 0.1;

impl Camera {
    fn basis(&self) -> ([f64; 3], [f64; 3], [f64; 3]) {
        let f = norm(sub(self.look_at, self.position));
        let up = norm(self.up);
        let world_up = if dot(f, up).abs() > 0.99 {
            // Looking straight along `up`: pick any side as up.
            if up[2].abs() < 0.9 {
                [0.0, 0.0, 1.0]
            } else {
                [1.0, 0.0, 0.0]
            }
        } else {
            up
        };
        let r = norm(cross(f, world_up));
        let u = cross(r, f);
        (r, u, f)
    }

    /// View-projection for camera-relative positions (the camera at the origin).
    #[must_use]
    pub fn view_proj(&self, aspect: f64) -> Mat4 {
        let (r, u, f) = self.basis();
        let t = 1.0 / (self.fov_deg.to_radians() * 0.5).tan();
        // Rows: clip = P * V * p, reversed-Z infinite: z_clip = NEAR, w = view depth.
        [
            [r[0] * t / aspect, r[1] * t / aspect, r[2] * t / aspect, 0.0],
            [u[0] * t, u[1] * t, u[2] * t, 0.0],
            [0.0, 0.0, 0.0, NEAR],
            [f[0], f[1], f[2], 0.0],
        ]
    }

    /// Screen position in pixels (y down) of a world point, or `None` behind the camera.
    #[must_use]
    pub fn project(&self, size: (u32, u32), p: [f64; 3]) -> Option<(f64, f64)> {
        let m = self.view_proj(f64::from(size.0) / f64::from(size.1));
        let rel = sub(p, self.position);
        let x = dot([m[0][0], m[0][1], m[0][2]], rel);
        let y = dot([m[1][0], m[1][1], m[1][2]], rel);
        let w = dot([m[3][0], m[3][1], m[3][2]], rel);
        if w <= NEAR {
            return None;
        }
        Some((
            (x / w * 0.5 + 0.5) * f64::from(size.0),
            (0.5 - y / w * 0.5) * f64::from(size.1),
        ))
    }

    /// The ray through a pixel: origin and unit direction.
    #[must_use]
    pub fn ray(&self, size: (u32, u32), px: (f64, f64)) -> ([f64; 3], [f64; 3]) {
        let (r, u, f) = self.basis();
        let t = (self.fov_deg.to_radians() * 0.5).tan();
        let aspect = f64::from(size.0) / f64::from(size.1);
        let nx = (px.0 / f64::from(size.0) * 2.0 - 1.0) * t * aspect;
        let ny = (1.0 - px.1 / f64::from(size.1) * 2.0) * t;
        let d = norm([
            f[0] + r[0] * nx + u[0] * ny,
            f[1] + r[1] * nx + u[1] * ny,
            f[2] + r[2] * nx + u[2] * ny,
        ]);
        (self.position, d)
    }
}

impl Scene {
    /// Where the inspector for object `index` points: the object's centre on
    /// screen, and whether the object is the first thing seen there (false
    /// when another part is in front of it). None when it is off screen.
    #[must_use]
    pub fn anchor(&self, size: (u32, u32), index: usize) -> Option<((f64, f64), bool)> {
        let px = self.camera.project(size, self.objects.get(index)?.center)?;
        Some((px, self.pick(size, px) == Some(index)))
    }

    /// Index of the nearest pickable object under a pixel.
    #[must_use]
    pub fn pick(&self, size: (u32, u32), px: (f64, f64)) -> Option<usize> {
        let (o, d) = self.camera.ray(size, px);
        let mut best: Option<(f64, usize)> = None;
        for (i, obj) in self.objects.iter().enumerate() {
            if !obj.pickable {
                continue;
            }
            // Slab test against the object's box, in its own frame.
            let rel = sub(o, obj.center);
            let axes = [obj.right, obj.up, obj.forward()];
            let lo_o = axes.map(|a| dot(rel, a));
            let lo_d = axes.map(|a| dot(d, a));
            let (mut t0, mut t1) = (0.0f64, f64::INFINITY);
            let mut hit = true;
            for k in 0..3 {
                let (lo, hi) = (-obj.half_size[k], obj.half_size[k]);
                if lo_d[k].abs() < 1e-12 {
                    if lo_o[k] < lo || lo_o[k] > hi {
                        hit = false;
                        break;
                    }
                } else {
                    let (a, b) = ((lo - lo_o[k]) / lo_d[k], (hi - lo_o[k]) / lo_d[k]);
                    t0 = t0.max(a.min(b));
                    t1 = t1.min(a.max(b));
                }
            }
            if hit && t0 <= t1 && best.is_none_or(|(bt, _)| t0 < bt) {
                best = Some((t0, i));
            }
        }
        best.map(|(_, i)| i)
    }
}

fn mesh_cube() -> (Vec<f32>, Vec<u16>) {
    let mut v = Vec::new();
    let mut idx = Vec::new();
    let faces: [([f32; 3], [f32; 3], [f32; 3]); 6] = [
        ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]),
        ([-1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0]),
        ([0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]),
        ([0.0, -1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
        ([0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
        ([0.0, 0.0, -1.0], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0]),
    ];
    for (n, a, b) in faces {
        let base = (v.len() / 6) as u16;
        for (sa, sb) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            for k in 0..3 {
                v.push(n[k] + a[k] * sa + b[k] * sb);
            }
            v.extend_from_slice(&n);
        }
        idx.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }
    (v, idx)
}

fn mesh_sphere() -> (Vec<f32>, Vec<u16>) {
    mesh_sphere_of(48, 96)
}

/// 180 by 360: one-degree facets, as fine as 16-bit indices allow. The
/// surface sags at most 240 m between vertices on an Earth-sized sphere.
fn mesh_planet() -> (Vec<f32>, Vec<u16>) {
    mesh_sphere_of(180, 360)
}

fn mesh_sphere_of(rings: u16, segs: u16) -> (Vec<f32>, Vec<u16>) {
    let mut v = Vec::new();
    for r in 0..=rings {
        let phi = f32::from(r) / f32::from(rings) * core::f32::consts::PI;
        for s in 0..=segs {
            let th = f32::from(s) / f32::from(segs) * core::f32::consts::TAU;
            let p = [phi.sin() * th.cos(), phi.cos(), phi.sin() * th.sin()];
            v.extend_from_slice(&p);
            v.extend_from_slice(&p);
        }
    }
    let mut idx = Vec::new();
    for r in 0..rings {
        for s in 0..segs {
            let a = r * (segs + 1) + s;
            let b = a + segs + 1;
            idx.extend_from_slice(&[a, a + 1, b, a + 1, b + 1, b]);
        }
    }
    (v, idx)
}

/// A shape turned round the y axis from a profile of (radius, y) points,
/// top to bottom, with flat caps where the profile starts or ends off the axis.
fn mesh_lathe(profile: &[(f32, f32)], cap_top: bool, cap_bottom: bool) -> (Vec<f32>, Vec<u16>) {
    let segs = 40u16;
    let mut v = Vec::new();
    let mut idx = Vec::new();
    let ring = |v: &mut Vec<f32>, r: f32, y: f32, n: (f32, f32)| {
        for s in 0..=segs {
            let th = f32::from(s) / f32::from(segs) * core::f32::consts::TAU;
            let (c, sn) = (th.cos(), th.sin());
            v.extend_from_slice(&[r * c, y, r * sn, n.0 * c, n.1, n.0 * sn]);
        }
    };
    // Side: each profile edge gets its own two rings, so creases stay sharp.
    for w in profile.windows(2) {
        let ((r0, y0), (r1, y1)) = (w[0], w[1]);
        let (dr, dy) = (r1 - r0, y1 - y0);
        let len = (dr * dr + dy * dy).sqrt().max(1e-6);
        // Outward normal of an edge going down the profile.
        let n = (-dy / len, dr / len);
        let base = (v.len() / 6) as u16;
        ring(&mut v, r0, y0, n);
        ring(&mut v, r1, y1, n);
        for s in 0..segs {
            let a = base + s;
            let b = a + segs + 1;
            idx.extend_from_slice(&[a, a + 1, b, a + 1, b + 1, b]);
        }
    }
    let mut cap = |r: f32, y: f32, ny: f32| {
        let centre = (v.len() / 6) as u16;
        v.extend_from_slice(&[0.0, y, 0.0, 0.0, ny, 0.0]);
        let base = (v.len() / 6) as u16;
        ring(&mut v, r, y, (0.0, ny));
        for s in 0..segs {
            idx.extend_from_slice(&[centre, base + s, base + s + 1]);
        }
    };
    if let (true, Some(&(r, y))) = (cap_top, profile.first()) {
        cap(r, y, 1.0);
    }
    if let (true, Some(&(r, y))) = (cap_bottom, profile.last()) {
        cap(r, y, -1.0);
    }
    (v, idx)
}

fn mesh_cylinder() -> (Vec<f32>, Vec<u16>) {
    mesh_lathe(&[(1.0, 1.0), (1.0, -1.0)], true, true)
}

fn mesh_cone() -> (Vec<f32>, Vec<u16>) {
    // An ogive-ish nose: a few segments bulging out from a straight cone.
    let pts: Vec<(f32, f32)> = (0..=8)
        .map(|i| {
            let u = i as f32 / 8.0;
            let r = (u * (2.0 - u)).sqrt();
            (r, 1.0 - 2.0 * u)
        })
        .collect();
    mesh_lathe(&pts, false, true)
}

fn mesh_bell() -> (Vec<f32>, Vec<u16>) {
    // Throat at the top, a bell that flares toward the open exit.
    let pts: Vec<(f32, f32)> = (0..=8)
        .map(|i| {
            let u = i as f32 / 8.0;
            (0.3 + 0.7 * u.powf(1.6), 1.0 - 2.0 * u)
        })
        .collect();
    mesh_lathe(&pts, true, false)
}

fn f32s(v: &[f32]) -> Vec<u8> {
    v.iter().flat_map(|x| x.to_le_bytes()).collect()
}

struct Mesh {
    vertices: wgpu::Buffer,
    indices: wgpu::Buffer,
    count: u32,
}

/// The world renderer. Create once per device and output format.
pub struct WorldRenderer {
    frame_buf: wgpu::Buffer,
    frame_bind: wgpu::BindGroup,
    shadow_bind: wgpu::BindGroup,
    shadow_view: wgpu::TextureView,
    shadow_pipeline: wgpu::RenderPipeline,
    mesh_pipeline: wgpu::RenderPipeline,
    sky_pipeline: wgpu::RenderPipeline,
    composite: wgpu::RenderPipeline,
    panels_buf: wgpu::Buffer,
    sampler: wgpu::Sampler,
    /// One mesh per `Shape`, in `Shape::ALL` order.
    meshes: Vec<Mesh>,
    targets: Option<(
        (u32, u32),
        wgpu::Texture,
        wgpu::TextureView,
        wgpu::TextureView,
    )>,
}

/// Floats per instance: centre, half size, colour and shine, right, up.
const INSTANCE_FLOATS: usize = 16;

const SCENE_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;
const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
const SHADOW_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
/// Bytes in the frame uniform: three matrices of 64 and five vec4s of 16.
const FRAME_BYTES: u64 = 64 * 3 + 16 * 5;

impl WorldRenderer {
    #[must_use]
    pub fn new(device: &wgpu::Device, output: wgpu::TextureFormat) -> Self {
        let frame_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("frame"),
            size: FRAME_BYTES,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let world = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("world"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/world.wgsl").into()),
        });
        let uniform_entry = wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        };
        let frame_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("frame"),
            entries: &[
                uniform_entry,
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Depth,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Comparison),
                    count: None,
                },
            ],
        });
        // The shadow pass writes the map, so it binds only the uniform.
        let shadow_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("shadow"),
            entries: &[uniform_entry],
        });
        let shadow_tex = device.create_texture(&target_desc(
            (SHADOW_MAP_SIZE, SHADOW_MAP_SIZE),
            SHADOW_FORMAT,
            true,
        ));
        let shadow_view = shadow_tex.create_view(&Default::default());
        let shadow_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("shadow"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            compare: Some(wgpu::CompareFunction::LessEqual),
            ..Default::default()
        });
        let frame_bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("frame"),
            layout: &frame_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: frame_buf.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&shadow_view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&shadow_sampler),
                },
            ],
        });
        let shadow_bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("shadow"),
            layout: &shadow_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: frame_buf.as_entire_binding(),
            }],
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("world"),
            bind_group_layouts: &[Some(&frame_layout)],
            immediate_size: 0,
        });
        let depth = |write: bool| wgpu::DepthStencilState {
            format: DEPTH_FORMAT,
            depth_write_enabled: Some(write),
            depth_compare: Some(wgpu::CompareFunction::GreaterEqual),
            stencil: wgpu::StencilState::default(),
            bias: wgpu::DepthBiasState::default(),
        };
        let vertex_attrs = wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3];
        let instance_attrs = wgpu::vertex_attr_array![
            2 => Float32x3, 3 => Float32x3, 4 => Float32x4, 5 => Float32x3, 6 => Float32x3
        ];
        let mesh_buffers = [
            Some(wgpu::VertexBufferLayout {
                array_stride: 24,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &vertex_attrs,
            }),
            Some(wgpu::VertexBufferLayout {
                array_stride: INSTANCE_FLOATS as u64 * 4,
                step_mode: wgpu::VertexStepMode::Instance,
                attributes: &instance_attrs,
            }),
        ];
        let shadow_pipeline_layout =
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("shadow"),
                bind_group_layouts: &[Some(&shadow_layout)],
                immediate_size: 0,
            });
        let shadow_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("shadow"),
            layout: Some(&shadow_pipeline_layout),
            vertex: wgpu::VertexState {
                module: &world,
                entry_point: Some("vs_shadow"),
                compilation_options: Default::default(),
                buffers: &mesh_buffers,
            },
            fragment: None,
            primitive: wgpu::PrimitiveState {
                cull_mode: None,
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: SHADOW_FORMAT,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::LessEqual),
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState {
                    constant: 2,
                    slope_scale: 2.0,
                    clamp: 0.0,
                },
            }),
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });
        let mesh_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("mesh"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &world,
                entry_point: Some("vs_mesh"),
                compilation_options: Default::default(),
                buffers: &mesh_buffers,
            },
            fragment: Some(wgpu::FragmentState {
                module: &world,
                entry_point: Some("fs_mesh"),
                compilation_options: Default::default(),
                targets: &[Some(SCENE_FORMAT.into())],
            }),
            primitive: wgpu::PrimitiveState {
                cull_mode: None,
                ..Default::default()
            },
            depth_stencil: Some(depth(true)),
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });
        let sky_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("sky"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &world,
                entry_point: Some("vs_sky"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            fragment: Some(wgpu::FragmentState {
                module: &world,
                entry_point: Some("fs_sky"),
                compilation_options: Default::default(),
                targets: &[Some(SCENE_FORMAT.into())],
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: Some(depth(false)),
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });
        let comp = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("composite"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/composite.wgsl").into()),
        });
        let composite = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("composite"),
            layout: None,
            vertex: wgpu::VertexState {
                module: &comp,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            fragment: Some(wgpu::FragmentState {
                module: &comp,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(output.into())],
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });
        let panels_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("panels"),
            size: 16 + 16 * 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            ..Default::default()
        });
        let make = |(v, i): (Vec<f32>, Vec<u16>)| Mesh {
            vertices: init(device, &f32s(&v), wgpu::BufferUsages::VERTEX),
            indices: init(
                device,
                &i.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>(),
                wgpu::BufferUsages::INDEX,
            ),
            count: i.len() as u32,
        };
        WorldRenderer {
            frame_buf,
            frame_bind,
            shadow_bind,
            shadow_view,
            shadow_pipeline,
            mesh_pipeline,
            sky_pipeline,
            composite,
            panels_buf,
            sampler,
            meshes: vec![
                make(mesh_cube()),
                make(mesh_sphere()),
                make(mesh_cylinder()),
                make(mesh_cone()),
                make(mesh_bell()),
                make(mesh_planet()),
            ],
            targets: None,
        }
    }

    /// Draws `scene` into `output` (any view of the output format), with the
    /// effects `options` turns on. `panels` are the glass rectangles to blur
    /// under, in the output's pixels.
    #[allow(clippy::too_many_arguments)]
    pub fn render(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        output: &wgpu::TextureView,
        size: (u32, u32),
        scene: &Scene,
        panels: &[Rect],
        options: RenderOptions,
    ) {
        let blur = options.blur;
        if self.targets.as_ref().is_none_or(|t| t.0 != size) {
            let color = device.create_texture(&target_desc(size, SCENE_FORMAT, true));
            let depth = device.create_texture(&target_desc(size, DEPTH_FORMAT, false));
            let cv = color.create_view(&Default::default());
            let dv = depth.create_view(&Default::default());
            self.targets = Some((size, color, cv, dv));
        }
        let Some((_, _, color_view, depth_view)) = &self.targets else {
            return;
        };

        queue.write_buffer(&self.frame_buf, 0, &frame_uniform(scene, size, options));
        let mut panel_bytes = Vec::with_capacity(16 + 256);
        let count = if blur { panels.len().min(16) as u32 } else { 0 };
        panel_bytes.extend_from_slice(&count.to_le_bytes());
        panel_bytes.extend_from_slice(&16.0f32.to_le_bytes());
        panel_bytes.extend_from_slice(&[0; 8]);
        for i in 0..16 {
            for v in panels.get(i).copied().unwrap_or([0.0; 4]) {
                panel_bytes.extend_from_slice(&v.to_le_bytes());
            }
        }
        queue.write_buffer(&self.panels_buf, 0, &panel_bytes);

        // Instances, camera-relative (the floating origin).
        let cam = scene.camera.position;
        let mut rows: Vec<Vec<f32>> = vec![Vec::new(); Shape::ALL.len()];
        let mut casters: Vec<Vec<f32>> = vec![Vec::new(); Shape::ALL.len()];
        for o in &scene.objects {
            let rel = sub(o.center, cam);
            let lin = o.color.to_linear();
            let row: [f32; INSTANCE_FLOATS] = [
                rel[0] as f32,
                rel[1] as f32,
                rel[2] as f32,
                o.half_size[0] as f32,
                o.half_size[1] as f32,
                o.half_size[2] as f32,
                lin[0],
                lin[1],
                lin[2],
                o.shine,
                o.right[0] as f32,
                o.right[1] as f32,
                o.right[2] as f32,
                o.up[0] as f32,
                o.up[1] as f32,
                o.up[2] as f32,
            ];
            rows[o.shape.index()].extend_from_slice(&row);
            if o.casts_shadow && options.shadows {
                casters[o.shape.index()].extend_from_slice(&row);
            }
        }
        let upload = |rows: &Vec<Vec<f32>>| -> Vec<Option<(wgpu::Buffer, u32)>> {
            rows.iter()
                .map(|r| {
                    (!r.is_empty()).then(|| {
                        (
                            init(device, &f32s(r), wgpu::BufferUsages::VERTEX),
                            (r.len() / INSTANCE_FLOATS) as u32,
                        )
                    })
                })
                .collect()
        };
        let draw_bufs = upload(&rows);
        let caster_bufs = upload(&casters);

        let mut enc = device.create_command_encoder(&Default::default());
        {
            // The shadow map is always cleared, so turning shadows off leaves
            // nothing behind; it is only drawn into when shadows are on.
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("shadow"),
                color_attachments: &[],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.shadow_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            pass.set_pipeline(&self.shadow_pipeline);
            pass.set_bind_group(0, &self.shadow_bind, &[]);
            for (mesh, buf) in self.meshes.iter().zip(&caster_bufs) {
                if let Some((buf, n)) = buf {
                    pass.set_vertex_buffer(0, mesh.vertices.slice(..));
                    pass.set_vertex_buffer(1, buf.slice(..));
                    pass.set_index_buffer(mesh.indices.slice(..), wgpu::IndexFormat::Uint16);
                    pass.draw_indexed(0..mesh.count, 0, 0..*n);
                }
            }
        }
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("world"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: color_view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(0.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            pass.set_bind_group(0, &self.frame_bind, &[]);
            pass.set_pipeline(&self.mesh_pipeline);
            for (mesh, buf) in self.meshes.iter().zip(&draw_bufs) {
                if let Some((b, n)) = buf {
                    pass.set_vertex_buffer(0, mesh.vertices.slice(..));
                    pass.set_vertex_buffer(1, b.slice(..));
                    pass.set_index_buffer(mesh.indices.slice(..), wgpu::IndexFormat::Uint16);
                    pass.draw_indexed(0..mesh.count, 0, 0..*n);
                }
            }
            pass.set_pipeline(&self.sky_pipeline);
            pass.draw(0..3, 0..1);
        }
        let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("composite"),
            layout: &self.composite.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(color_view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: self.panels_buf.as_entire_binding(),
                },
            ],
        });
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("composite"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: output,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            pass.set_pipeline(&self.composite);
            pass.set_bind_group(0, &bind, &[]);
            pass.draw(0..3, 0..1);
        }
        queue.submit([enc.finish()]);
    }
}

fn target_desc(
    size: (u32, u32),
    format: wgpu::TextureFormat,
    sampled: bool,
) -> wgpu::TextureDescriptor<'static> {
    wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d {
            width: size.0.max(1),
            height: size.1.max(1),
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: if sampled {
            wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING
        } else {
            wgpu::TextureUsages::RENDER_ATTACHMENT
        },
        view_formats: &[],
        texture_binding_view_dimension: None,
    }
}

fn init(device: &wgpu::Device, bytes: &[u8], usage: wgpu::BufferUsages) -> wgpu::Buffer {
    let b = device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: (bytes.len() as u64).div_ceil(4) * 4,
        usage,
        mapped_at_creation: true,
    });
    let mut padded = bytes.to_vec();
    padded.resize(padded.len().div_ceil(4) * 4, 0);
    if let Ok(mut m) = b.slice(..).get_mapped_range_mut() {
        m.copy_from_slice(&padded);
    }
    b.unmap();
    b
}

/// Inverse of a 4x4 matrix (rows), by cofactors.
fn invert(m: &Mat4) -> Mat4 {
    let a: Vec<f64> = m.iter().flatten().copied().collect();
    let mut inv = [0.0f64; 16];
    inv[0] = a[5] * a[10] * a[15] - a[5] * a[11] * a[14] - a[9] * a[6] * a[15]
        + a[9] * a[7] * a[14]
        + a[13] * a[6] * a[11]
        - a[13] * a[7] * a[10];
    inv[4] = -a[4] * a[10] * a[15] + a[4] * a[11] * a[14] + a[8] * a[6] * a[15]
        - a[8] * a[7] * a[14]
        - a[12] * a[6] * a[11]
        + a[12] * a[7] * a[10];
    inv[8] = a[4] * a[9] * a[15] - a[4] * a[11] * a[13] - a[8] * a[5] * a[15]
        + a[8] * a[7] * a[13]
        + a[12] * a[5] * a[11]
        - a[12] * a[7] * a[9];
    inv[12] = -a[4] * a[9] * a[14] + a[4] * a[10] * a[13] + a[8] * a[5] * a[14]
        - a[8] * a[6] * a[13]
        - a[12] * a[5] * a[10]
        + a[12] * a[6] * a[9];
    inv[1] = -a[1] * a[10] * a[15] + a[1] * a[11] * a[14] + a[9] * a[2] * a[15]
        - a[9] * a[3] * a[14]
        - a[13] * a[2] * a[11]
        + a[13] * a[3] * a[10];
    inv[5] = a[0] * a[10] * a[15] - a[0] * a[11] * a[14] - a[8] * a[2] * a[15]
        + a[8] * a[3] * a[14]
        + a[12] * a[2] * a[11]
        - a[12] * a[3] * a[10];
    inv[9] = -a[0] * a[9] * a[15] + a[0] * a[11] * a[13] + a[8] * a[1] * a[15]
        - a[8] * a[3] * a[13]
        - a[12] * a[1] * a[11]
        + a[12] * a[3] * a[9];
    inv[13] = a[0] * a[9] * a[14] - a[0] * a[10] * a[13] - a[8] * a[1] * a[14]
        + a[8] * a[2] * a[13]
        + a[12] * a[1] * a[10]
        - a[12] * a[2] * a[9];
    inv[2] = a[1] * a[6] * a[15] - a[1] * a[7] * a[14] - a[5] * a[2] * a[15]
        + a[5] * a[3] * a[14]
        + a[13] * a[2] * a[7]
        - a[13] * a[3] * a[6];
    inv[6] = -a[0] * a[6] * a[15] + a[0] * a[7] * a[14] + a[4] * a[2] * a[15]
        - a[4] * a[3] * a[14]
        - a[12] * a[2] * a[7]
        + a[12] * a[3] * a[6];
    inv[10] = a[0] * a[5] * a[15] - a[0] * a[7] * a[13] - a[4] * a[1] * a[15]
        + a[4] * a[3] * a[13]
        + a[12] * a[1] * a[7]
        - a[12] * a[3] * a[5];
    inv[14] = -a[0] * a[5] * a[14] + a[0] * a[6] * a[13] + a[4] * a[1] * a[14]
        - a[4] * a[2] * a[13]
        - a[12] * a[1] * a[6]
        + a[12] * a[2] * a[5];
    inv[3] = -a[1] * a[6] * a[11] + a[1] * a[7] * a[10] + a[5] * a[2] * a[11]
        - a[5] * a[3] * a[10]
        - a[9] * a[2] * a[7]
        + a[9] * a[3] * a[6];
    inv[7] = a[0] * a[6] * a[11] - a[0] * a[7] * a[10] - a[4] * a[2] * a[11]
        + a[4] * a[3] * a[10]
        + a[8] * a[2] * a[7]
        - a[8] * a[3] * a[6];
    inv[11] = -a[0] * a[5] * a[11] + a[0] * a[7] * a[9] + a[4] * a[1] * a[11]
        - a[4] * a[3] * a[9]
        - a[8] * a[1] * a[7]
        + a[8] * a[3] * a[5];
    inv[15] = a[0] * a[5] * a[10] - a[0] * a[6] * a[9] - a[4] * a[1] * a[10]
        + a[4] * a[2] * a[9]
        + a[8] * a[1] * a[6]
        - a[8] * a[2] * a[5];
    let det = a[0] * inv[0] + a[1] * inv[4] + a[2] * inv[8] + a[3] * inv[12];
    let mut out = [[0.0; 4]; 4];
    for (i, v) in inv.iter().enumerate() {
        out[i / 4][i % 4] = v / det;
    }
    out
}

/// Matrix rows to WGSL's column-major f32 layout.
fn columns(m: &Mat4) -> Vec<u8> {
    let mut out = Vec::with_capacity(64);
    for c in 0..4 {
        for row in m {
            out.extend_from_slice(&(row[c] as f32).to_le_bytes());
        }
    }
    out
}

/// Sky colours for a camera height and sun elevation: the day or dusk ramp
/// near the ground, fading to the space ramp by 100 km. Without the
/// atmosphere effect the sky switches at 100 km instead of fading.
#[must_use]
pub fn sky_colors(
    altitude_m: f64,
    sun_elevation_deg: f64,
    atmosphere: bool,
) -> ([f32; 3], [f32; 3]) {
    let pick = |name: &str, i: usize| {
        ramp(name)
            .and_then(|r| r.get(i).copied())
            .unwrap_or(Rgb { r: 0, g: 0, b: 0 })
            .to_linear()
    };
    let dusk = sun_elevation_deg < 15.0;
    let (space_top, space_horizon) = (pick("space", 0), pick("space", 1));
    let (top, horizon) = if dusk {
        let (t, h) = (pick("sky_dusk", 1), pick("sky_dusk", 4));
        // Below the horizon the dusk fades to the night sky by -12 degrees
        // (nautical twilight's end).
        let n = (-sun_elevation_deg / 12.0).clamp(0.0, 1.0) as f32;
        let to = |a: [f32; 3], b: [f32; 3]| {
            [
                a[0] + (b[0] - a[0]) * n,
                a[1] + (b[1] - a[1]) * n,
                a[2] + (b[2] - a[2]) * n,
            ]
        };
        (to(t, space_top), to(h, space_horizon))
    } else {
        (pick("sky_day", 2), pick("sky_day", 4))
    };
    let u = if atmosphere {
        let x = (altitude_m / SPACE_ALTITUDE_M).clamp(0.0, 1.0) as f32;
        // The sky darkens fast at first: half the air is below 5.5 km.
        1.0 - (1.0 - x) * (1.0 - x)
    } else if altitude_m >= SPACE_ALTITUDE_M {
        1.0
    } else {
        0.0
    };
    let mix = |a: [f32; 3], b: [f32; 3]| {
        [
            a[0] + (b[0] - a[0]) * u,
            a[1] + (b[1] - a[1]) * u,
            a[2] + (b[2] - a[2]) * u,
        ]
    };
    (mix(top, space_top), mix(horizon, space_horizon))
}

/// Unit vector towards the sun for an elevation in degrees.
#[must_use]
pub fn sun_direction(sun_elevation_deg: f64) -> [f64; 3] {
    let el = sun_elevation_deg.to_radians();
    norm([0.35 * el.cos(), el.sin(), -0.94 * el.cos()])
}

/// The sun's orthographic view-projection around the shadow focus, for
/// camera-relative positions. Depth runs 0 (towards the sun) to 1.
#[must_use]
pub fn light_view_proj(scene: &Scene) -> Mat4 {
    let d = sun_direction(scene.sun_elevation_deg);
    let up = if d[1].abs() > 0.99 {
        [0.0, 0.0, 1.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let r = norm(cross(up, d));
    let u = cross(d, r);
    let radius = scene.shadow_radius_m.max(1.0);
    let focus = sub(scene.shadow_focus, scene.camera.position);
    let eye = [
        focus[0] + d[0] * 2.0 * radius,
        focus[1] + d[1] * 2.0 * radius,
        focus[2] + d[2] * 2.0 * radius,
    ];
    // x = r.(p - focus) / R, y = u.(p - focus) / R, z = d.(eye - p) / 4R.
    let depth = 1.0 / (4.0 * radius);
    [
        [
            r[0] / radius,
            r[1] / radius,
            r[2] / radius,
            -dot(r, focus) / radius,
        ],
        [
            u[0] / radius,
            u[1] / radius,
            u[2] / radius,
            -dot(u, focus) / radius,
        ],
        [
            -d[0] * depth,
            -d[1] * depth,
            -d[2] * depth,
            dot(d, eye) * depth,
        ],
        [0.0, 0.0, 0.0, 1.0],
    ]
}

fn frame_uniform(scene: &Scene, size: (u32, u32), options: RenderOptions) -> Vec<u8> {
    let vp = scene
        .camera
        .view_proj(f64::from(size.0) / f64::from(size.1.max(1)));
    let night = scene.sun_elevation_deg < -6.0;
    // At night the light is the Moon's: from high up, dim and blue.
    let sun = sun_direction(if night { 50.0 } else { scene.sun_elevation_deg });
    let dusk = scene.sun_elevation_deg < 15.0;
    let (top, horizon) = sky_colors(
        scene.altitude_m,
        scene.sun_elevation_deg,
        options.atmosphere,
    );
    let (sun_rgb, ambient) = if night {
        ([0.22f32, 0.26, 0.36], 0.09f32)
    } else if dusk {
        ([1.0f32, 0.62, 0.38], 0.18f32)
    } else {
        ([1.0f32, 0.98, 0.92], 0.28f32)
    };
    let mut out = columns(&vp);
    for v in [sun[0] as f32, sun[1] as f32, sun[2] as f32, 0.0] {
        out.extend_from_slice(&v.to_le_bytes());
    }
    for v in [
        sun_rgb[0], sun_rgb[1], sun_rgb[2], ambient, top[0], top[1], top[2], 1.0, horizon[0],
        horizon[1], horizon[2], 1.0,
    ] {
        out.extend_from_slice(&v.to_le_bytes());
    }
    out.extend_from_slice(&columns(&invert(&vp)));
    out.extend_from_slice(&columns(&light_view_proj(scene)));
    let shadows = if options.shadows { 1.0f32 } else { 0.0 };
    for v in [shadows, 1.0 / SHADOW_MAP_SIZE as f32, 0.0005, 0.0] {
        out.extend_from_slice(&v.to_le_bytes());
    }
    out
}

#[cfg(test)]
mod tests {

    #[test]
    fn the_sky_turns_to_night_after_dusk() {
        let night = sky_colors(0.0, -20.0, true);
        let space = sky_colors(200_000.0, 50.0, true);
        let close = |a: [f32; 3], b: [f32; 3]| a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-6);
        assert!(
            close(night.0, space.0) && close(night.1, space.1),
            "night is the space ramp"
        );
        let dusk = sky_colors(0.0, 5.0, true);
        let twilight = sky_colors(0.0, -6.0, true);
        assert!(twilight.0[2] < dusk.0[2] && twilight.0[2] > night.0[2]);
    }

    use super::*;

    fn cam() -> Camera {
        Camera {
            position: [42.0, 9.0, 55.0],
            look_at: [0.0, 12.0, 0.0],
            fov_deg: 50.0,
            up: [0.0, 1.0, 0.0],
        }
    }

    #[test]
    fn the_look_at_point_projects_to_the_centre() {
        let (x, y) = cam().project((1280, 720), [0.0, 12.0, 0.0]).unwrap();
        assert!(
            (x - 640.0).abs() < 1e-6 && (y - 360.0).abs() < 1e-6,
            "{x},{y}"
        );
    }

    #[test]
    fn a_point_behind_the_camera_does_not_project() {
        assert!(cam().project((1280, 720), [84.0, 6.0, 110.0]).is_none());
    }

    #[test]
    fn picking_hits_the_object_under_its_projected_centre() {
        let obj = |c: [f64; 3]| Object {
            shape: Shape::Box,
            center: c,
            half_size: [1.0; 3],
            color: Rgb { r: 1, g: 2, b: 3 },
            pickable: true,
            shine: 0.0,
            casts_shadow: true,
            right: AXIS_X,
            up: AXIS_Y,
        };
        let scene = Scene {
            camera: cam(),
            sun_elevation_deg: 70.0,
            objects: vec![obj([0.0, 12.0, 0.0]), obj([5.0, 2.0, 0.0])],
            altitude_m: 0.0,
            shadow_focus: [0.0; 3],
            shadow_radius_m: 50.0,
        };
        for (i, o) in scene.objects.iter().enumerate() {
            let px = scene.camera.project((1280, 720), o.center).unwrap();
            assert_eq!(scene.pick((1280, 720), px), Some(i));
        }
        assert_eq!(scene.pick((1280, 720), (5.0, 5.0)), None);
    }

    #[test]
    fn inverse_is_an_inverse() {
        let m = cam().view_proj(16.0 / 9.0);
        let i = invert(&m);
        for (r, row) in m.iter().enumerate() {
            for c in 0..4 {
                let v: f64 = row.iter().zip(&i).map(|(a, b)| a * b[c]).sum();
                assert!((v - if r == c { 1.0 } else { 0.0 }).abs() < 1e-9);
            }
        }
    }
}
