//! Pixel-art pass for the chemistry bench (pixelcore method).
//!
//! The rules from pixelcore: one art pixel is one grid cell, shown only at
//! whole-number scales; light is computed, never painted; the lit value is
//! snapped to a five-step ramp from the shared colour tokens; motion moves in
//! whole cells on the 1/60 s tick.
//!
//! Each cell carries a material and a glow. The material picks a ramp; the
//! light at the cell picks the step, and a glowing cell (a flame, red-hot
//! steel) is never drawn below its glow step. The pass draws a 320 x 180
//! bench on the GPU and is checked against a CPU reference of the same
//! rules.

use sandbox_tokens::{Rgb, ramp};

/// Art target size in cells.
pub const ART: (u32, u32) = (320, 180);

/// Most materials one palette holds (the shader's palette array).
pub const MAX_MATERIALS: usize = 64;

/// The spike's test materials, each with its own ramp from the tokens.
pub const MATERIALS: [&str; 5] = [
    "space",
    "steel",
    "ceramic_tile",
    "sand_coast",
    "flame_bench",
];
/// Index of the emitting material.
pub const FLAME: u8 = 4;

/// The largest whole-number scale at which an art target of `art` pixels fits
/// inside a window of `window` pixels, or `None` if it does not fit even at 1×.
#[must_use]
pub fn integer_scale(window: (u32, u32), art: (u32, u32)) -> Option<u32> {
    if art.0 == 0 || art.1 == 0 {
        return None;
    }
    let s = (window.0 / art.0).min(window.1 / art.1);
    (s >= 1).then_some(s)
}

/// A point light in cell coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Light {
    pub x: f32,
    pub y: f32,
    pub radius: f32,
    pub intensity: f32,
}

/// The palette of the spike's test materials.
#[must_use]
pub fn palette() -> Vec<Rgb> {
    palette_of(&MATERIALS)
}

/// The palette for `materials`: five colours each, material-major. A name
/// with no ramp in the tokens is drawn in the steel ramp, so a typo shows as
/// grey rather than vanishing.
#[must_use]
pub fn palette_of(materials: &[&str]) -> Vec<Rgb> {
    materials
        .iter()
        .take(MAX_MATERIALS)
        .flat_map(|m| ramp(m).or_else(|| ramp("steel")).unwrap_or_default())
        .collect()
}

/// A grid of plain materials as cells with no glow, except `FLAME`, which
/// glows at full brightness.
#[must_use]
pub fn cells_of(grid: &[u8]) -> Vec<[u8; 2]> {
    grid.iter()
        .map(|&m| [m, if m == FLAME { 4 } else { 0 }])
        .collect()
}

/// The test bench: a steel vessel with a ceramic floor, sand inside and a
/// burner flame under it, on a dark background.
#[must_use]
pub fn test_bench() -> (Vec<u8>, Vec<Light>) {
    let (w, h) = ART;
    let mut grid = vec![0u8; (w * h) as usize];
    let mut set = |x: u32, y: u32, m: u8| grid[(y * w + x) as usize] = m;
    for x in 0..w {
        for y in 160..h {
            set(x, y, 2);
        }
    }
    for y in 60..140 {
        set(110, y, 1);
        set(210, y, 1);
    }
    for x in 110..=210 {
        set(x, 140, 1);
    }
    for x in 111..210 {
        for y in 110..140 {
            set(x, y, 3);
        }
    }
    let mut lights = Vec::new();
    for x in 150..171 {
        for y in 145..160 {
            if (x as i32 - 160).abs() < (y as i32 - 145) / 2 + 2 {
                set(x, y, FLAME);
            }
        }
    }
    lights.push(Light {
        x: 160.5,
        y: 152.0,
        radius: 18.0,
        intensity: 1.6,
    });
    (grid, lights)
}

/// Ambient light everywhere, as a share of full brightness.
pub const AMBIENT: f32 = 0.15;

/// The ramp step a cell gets: the same rule as the shader.
#[must_use]
pub fn lit_step(cell: (u32, u32), lights: &[Light]) -> usize {
    let (cx, cy) = (cell.0 as f32 + 0.5, cell.1 as f32 + 0.5);
    let mut light = AMBIENT;
    for l in lights {
        let (dx, dy) = (cx - l.x, cy - l.y);
        light += l.intensity / (1.0 + (dx * dx + dy * dy) / (l.radius * l.radius));
    }
    (light * 4.0).floor().clamp(0.0, 4.0) as usize
}

/// CPU reference: the colour of every art cell. `cells` holds a material
/// and a glow step for each cell, row by row.
#[must_use]
pub fn reference(cells: &[[u8; 2]], palette: &[Rgb], lights: &[Light]) -> Vec<Rgb> {
    let (w, h) = ART;
    let mut out = Vec::with_capacity((w * h) as usize);
    for y in 0..h {
        for x in 0..w {
            let [m, g] = cells[(y * w + x) as usize];
            let step = lit_step((x, y), lights).max(usize::from(g.min(4)));
            out.push(palette[usize::from(m) * 5 + step]);
        }
    }
    out
}

/// Draws the bench at `scale` on the GPU and returns RGBA8 bytes.
pub fn render(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    cells: &[[u8; 2]],
    palette: &[Rgb],
    lights: &[Light],
    scale: u32,
) -> Vec<u8> {
    let (w, h) = ART;
    let size = (w * scale, h * scale);
    let grid_tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("bench grid"),
        size: wgpu::Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rg8Uint,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture: &grid_tex,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        cells.as_flattened(),
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(w * 2),
            rows_per_image: Some(h),
        },
        wgpu::Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
    );

    let mut params = Vec::with_capacity(32 + 16 * 16);
    for v in [w, h, scale, lights.len().min(16) as u32] {
        params.extend_from_slice(&v.to_le_bytes());
    }
    for v in [AMBIENT, 0.0, 0.0, 0.0] {
        params.extend_from_slice(&v.to_le_bytes());
    }
    for i in 0..16 {
        let l = lights.get(i).copied().unwrap_or(Light {
            x: 0.0,
            y: 0.0,
            radius: 1.0,
            intensity: 0.0,
        });
        for v in [l.x, l.y, l.radius, l.intensity] {
            params.extend_from_slice(&v.to_le_bytes());
        }
    }
    let params_buf = buffer(device, queue, &params, wgpu::BufferUsages::UNIFORM);
    let slots = MAX_MATERIALS * 5;
    let mut pal = Vec::with_capacity(slots * 16);
    for c in palette.iter().take(slots) {
        for v in [c.r, c.g, c.b, 255] {
            pal.extend_from_slice(&(f32::from(v) / 255.0).to_le_bytes());
        }
    }
    pal.resize(slots * 16, 0);
    let pal_buf = buffer(device, queue, &pal, wgpu::BufferUsages::UNIFORM);

    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("pixel"),
        source: wgpu::ShaderSource::Wgsl(include_str!("shaders/pixel.wgsl").into()),
    });
    let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("pixel"),
        layout: None,
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: Some("vs"),
            compilation_options: Default::default(),
            buffers: &[],
        },
        fragment: Some(wgpu::FragmentState {
            module: &shader,
            entry_point: Some("fs"),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::TextureFormat::Rgba8Unorm.into())],
        }),
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: None,
        multisample: wgpu::MultisampleState::default(),
        multiview_mask: None,
        cache: None,
    });
    let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("pixel"),
        layout: &pipeline.get_bind_group_layout(0),
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(
                    &grid_tex.create_view(&Default::default()),
                ),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: params_buf.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: pal_buf.as_entire_binding(),
            },
        ],
    });
    let target = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("bench out"),
        size: wgpu::Extent3d {
            width: size.0,
            height: size.1,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let view = target.create_view(&Default::default());
    let mut enc = device.create_command_encoder(&Default::default());
    {
        let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("pixel"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &view,
                resolve_target: None,
                depth_slice: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
            })],
            ..Default::default()
        });
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &bind, &[]);
        pass.draw(0..3, 0..1);
    }
    queue.submit([enc.finish()]);
    crate::gpu::read_rgba(device, queue, &target, size)
}

fn buffer(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    bytes: &[u8],
    usage: wgpu::BufferUsages,
) -> wgpu::Buffer {
    let b = device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: bytes.len() as u64,
        usage: usage | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    queue.write_buffer(&b, 0, bytes);
    b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whole_number_scales_only() {
        assert_eq!(integer_scale((1920, 1080), (320, 180)), Some(6));
        assert_eq!(integer_scale((1366, 768), (320, 180)), Some(4));
        assert_eq!(integer_scale((1280, 720), (320, 180)), Some(4));
        assert_eq!(integer_scale((300, 200), (320, 180)), None);
    }

    #[test]
    fn palette_has_five_steps_per_material() {
        assert_eq!(palette().len(), MATERIALS.len() * 5);
        assert_eq!(palette_of(&["steel", "no_such_ramp"]).len(), 10);
        assert_eq!(palette_of(&["no_such_ramp"]), palette_of(&["steel"]));
    }

    #[test]
    fn glow_sets_the_lowest_step() {
        let pal = palette();
        let (w, h) = ART;
        let mut cells = vec![[1u8, 0u8]; (w * h) as usize];
        cells[0] = [1, 3];
        let out = reference(&cells, &pal, &[]);
        // No lights: ambient only, step 0, unless the cell glows.
        assert_eq!(out[1], pal[5]);
        assert_eq!(out[0], pal[5 + 3]);
    }

    /// The spike test. Skips with a note on a machine with no GPU adapter.
    #[test]
    fn gpu_pass_obeys_the_pixel_rules_and_matches_the_cpu() {
        let Some((adapter, device, queue)) = crate::gpu::headless() else {
            eprintln!("no GPU adapter: pixel pass not tested on this machine");
            return;
        };
        eprintln!("adapter: {:?}", adapter.get_info());
        let (grid, lights) = test_bench();
        let cells = cells_of(&grid);
        let pal = palette();
        let scale = 4;
        let rgba = render(&device, &queue, &cells, &pal, &lights, scale);
        let (w, h) = (ART.0 * scale, ART.1 * scale);
        assert_eq!(rgba.len(), (w * h * 4) as usize);
        let expected = reference(&cells, &pal, &lights);
        let mut wrong_cells = 0;
        for cy in 0..ART.1 {
            for cx in 0..ART.0 {
                // Every screen pixel of a cell is the same colour (whole-number scale).
                let at = |x: u32, y: u32| {
                    let i = ((y * w + x) * 4) as usize;
                    Rgb {
                        r: rgba[i],
                        g: rgba[i + 1],
                        b: rgba[i + 2],
                    }
                };
                let first = at(cx * scale, cy * scale);
                for dy in 0..scale {
                    for dx in 0..scale {
                        assert_eq!(
                            at(cx * scale + dx, cy * scale + dy),
                            first,
                            "cell {cx},{cy} not one block"
                        );
                    }
                }
                // Every colour is a palette colour.
                assert!(
                    pal.contains(&first),
                    "cell {cx},{cy} off palette: {first:?}"
                );
                if first != expected[(cy * ART.0 + cx) as usize] {
                    wrong_cells += 1;
                }
            }
        }
        // GPU and CPU float rounding may differ right on a step boundary.
        assert!(
            wrong_cells <= 10,
            "{wrong_cells} cells differ from the CPU reference"
        );
        eprintln!("cells differing from the CPU reference: {wrong_cells}");
    }
}
