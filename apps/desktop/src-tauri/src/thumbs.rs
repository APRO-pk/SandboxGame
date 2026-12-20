//! Design thumbnails for the teacher's dashboard: each craft standing on
//! the pad, fully built (never mid-animation), rendered offscreen with the
//! same world renderer and turned into a PNG. A worker thread owns its own
//! headless GPU device, so the window's renderer is never interrupted.

use crate::game::{self, Design};
use sandbox_chem::Tables;
use sandbox_core::flight::Flight;
use sandbox_formats::craft::CraftFile;
use sandbox_render::flight::{self as scenes, FlightView, chase_camera};
use sandbox_render::{gpu, world};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};

/// Thumbnail size in pixels: drawn at twice the size the panel shows it.
pub const SIZE: (u32, u32) = (160, 240);

type Job = (CraftFile, mpsc::Sender<Result<Vec<u8>, String>>);

/// The thumbnail worker.
#[derive(Clone)]
pub struct Thumbs {
    jobs: Arc<Mutex<Option<mpsc::Sender<Job>>>>,
    tables: Arc<Tables>,
}

impl Thumbs {
    #[must_use]
    pub fn new(tables: Arc<Tables>) -> Self {
        Thumbs {
            jobs: Arc::new(Mutex::new(None)),
            tables,
        }
    }

    /// A PNG of `craft` on the pad. Starts the worker on first use.
    ///
    /// # Errors
    /// If there is no GPU or the craft cannot be built.
    pub fn render(&self, craft: CraftFile) -> Result<Vec<u8>, String> {
        let tx = {
            let mut jobs = self.jobs.lock().map_err(|_| "thumbnails are unavailable")?;
            if jobs.is_none() {
                let (tx, rx) = mpsc::channel::<Job>();
                let tables = Arc::clone(&self.tables);
                std::thread::spawn(move || worker(&rx, &tables));
                *jobs = Some(tx);
            }
            jobs.clone().ok_or("thumbnails are unavailable")?
        };
        let (reply, back) = mpsc::channel();
        tx.send((craft, reply))
            .map_err(|_| "thumbnails are unavailable")?;
        back.recv()
            .map_err(|_| "thumbnails are unavailable".to_string())?
    }
}

fn worker(rx: &mpsc::Receiver<Job>, tables: &Tables) {
    let gpu = gpu::headless();
    let mut renderer = gpu
        .as_ref()
        .map(|(_, d, _)| world::WorldRenderer::new(d, wgpu::TextureFormat::Rgba8UnormSrgb));
    while let Ok((craft, reply)) = rx.recv() {
        let out = match (&gpu, renderer.as_mut()) {
            (Some((_, device, queue)), Some(r)) => draw(r, device, queue, craft, tables),
            _ => Err("this computer has no GPU for thumbnails".into()),
        };
        let _ = reply.send(out);
    }
}

fn draw(
    r: &mut world::WorldRenderer,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    craft: CraftFile,
    tables: &Tables,
) -> Result<Vec<u8>, String> {
    let d = Design::from_craft(craft, Vec::new(), tables);
    let vehicle = d.assembly.as_ref().map_err(Clone::clone)?.vehicle.clone();
    let b = vehicle.balance(&vec![true; vehicle.bodies.len()]);
    let height = b.top_y_m - b.bottom_y_m;
    // Aim at the middle of the craft, not its centre of mass, from a
    // distance that fits all of it in the portrait frame with a margin.
    let lift = (b.top_y_m + b.bottom_y_m) * 0.5 - b.com_y_m;
    let pad = Flight::new(vehicle, 0);
    let all = vec![true; d.parts.len()];
    let none = vec![false; d.parts.len()];
    let v = FlightView {
        parts: &d.parts,
        attached: &all,
        burning: &none,
        pose: game::pose(&pad),
        throttle: 0.0,
        ambient: 1.0,
        pieces: &[],
        broken: None,
        selected: None,
        arrows: None,
        overlay: None,
        building: None,
    };
    let mut cam = chase_camera(&v.pose, THUMB_YAW_DEG, 4.0, height * 1.45 + 8.0);
    let up = cam.up;
    cam.position = add3(cam.position, up, lift);
    cam.look_at = add3(cam.look_at, up, lift);
    let scene = scenes::flight_scene(&v, cam, 55.0);
    let target = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("thumbnail"),
        size: wgpu::Extent3d {
            width: SIZE.0,
            height: SIZE.1,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8UnormSrgb,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let tv = target.create_view(&wgpu::TextureViewDescriptor::default());
    r.render(
        device,
        queue,
        &tv,
        SIZE,
        &scene,
        &[],
        world::RenderOptions::full(),
    );
    let rgba = gpu::read_rgba(device, queue, &target, SIZE);
    png_bytes(&rgba, SIZE)
}

/// Which side the thumbnail sees the craft from: the tower stays at the
/// frame's edge.
const THUMB_YAW_DEG: f64 = 210.0;

fn add3(a: [f64; 3], dir: [f64; 3], by: f64) -> [f64; 3] {
    [a[0] + dir[0] * by, a[1] + dir[1] * by, a[2] + dir[2] * by]
}

/// RGBA pixels as a PNG file's bytes.
///
/// # Errors
/// If encoding fails.
pub fn png_bytes(rgba: &[u8], size: (u32, u32)) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut out, size.0, size.1);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        let mut w = enc.write_header().map_err(|e| e.to_string())?;
        w.write_image_data(rgba).map_err(|e| e.to_string())?;
    }
    Ok(out)
}

/// Bytes as a `data:image/png;base64,...` URL.
#[must_use]
pub fn data_url(png: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::from("data:image/png;base64,");
    for c in png.chunks(3) {
        let b = [c[0], *c.get(1).unwrap_or(&0), *c.get(2).unwrap_or(&0)];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        for (i, shift) in [18, 12, 6, 0].into_iter().enumerate() {
            if i <= c.len() {
                s.push(A[((n >> shift) & 63) as usize] as char);
            } else {
                s.push('=');
            }
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_matches_known_values() {
        let p = "data:image/png;base64,";
        assert_eq!(data_url(b""), p);
        assert_eq!(data_url(b"f"), format!("{p}Zg=="));
        assert_eq!(data_url(b"fo"), format!("{p}Zm8="));
        assert_eq!(data_url(b"foo"), format!("{p}Zm9v"));
        assert_eq!(data_url(b"foobar"), format!("{p}Zm9vYmFy"));
    }

    /// Skips on machines with no GPU adapter.
    #[test]
    fn a_template_renders() {
        if gpu::headless().is_none() {
            return;
        }
        let t = Thumbs::new(Arc::new(Tables::builtin().unwrap()));
        let png = t.render(sandbox_parts::kit::kerosene_orbiter()).unwrap();
        assert_eq!(&png[1..4], b"PNG");
    }
}
