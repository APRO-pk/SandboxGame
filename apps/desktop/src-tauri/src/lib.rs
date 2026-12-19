//! The desktop shell. It opens the window, draws the wgpu world into it on a
//! render thread, and puts the transparent webview with the glass panels on
//! top. The panels talk to the world through four commands and one event.
//!
//! - `set_panels`: the panels' rectangles, so the world blurs under them.
//! - `pick`: a click on empty space, ray-cast against the rocket's parts.
//! - `launch`, `set_blur`: spike controls.
//! - `frame` event, every frame: the selected part's screen anchor, the
//!   flight readout and the frame time.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use sandbox_core::rocket::{Status, World, scripted_input};
use sandbox_render::demo::{self, Backdrop};
use sandbox_render::world::{Camera, Rect, RenderOptions, Scene, WorldRenderer};
use serde::Serialize;
use tauri::{Emitter, Manager};

/// Seconds the build animation takes.
const BUILD_SECONDS: f32 = 4.0;

/// The window as wgpu sees it: its own window handle, and one display handle
/// read once. wgpu requires the instance and the surface to name the same
/// display; on Linux Tauri opens a new X display connection on every request.
mod surface_target {
    use raw_window_handle::{
        DisplayHandle, HandleError, HasDisplayHandle, HasWindowHandle, WindowHandle,
    };

    #[derive(Clone)]
    pub struct Target {
        window: tauri::Window,
        #[cfg(target_os = "linux")]
        xlib: Option<(usize, i32)>,
    }

    impl Target {
        pub fn new(window: tauri::Window) -> Result<Self, String> {
            #[cfg(target_os = "linux")]
            let xlib = match window.display_handle().map_err(|e| e.to_string())?.as_raw() {
                raw_window_handle::RawDisplayHandle::Xlib(h) => {
                    h.display.map(|d| (d.as_ptr() as usize, h.screen))
                }
                _ => None,
            };
            Ok(Target {
                window,
                #[cfg(target_os = "linux")]
                xlib,
            })
        }
    }

    impl core::fmt::Debug for Target {
        fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
            f.write_str("Target")
        }
    }

    impl HasWindowHandle for Target {
        fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
            self.window.window_handle()
        }
    }

    impl HasDisplayHandle for Target {
        fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
            #[cfg(target_os = "linux")]
            if let Some((ptr, screen)) = self.xlib {
                let display = core::ptr::NonNull::new(ptr as *mut core::ffi::c_void);
                let raw = raw_window_handle::RawDisplayHandle::Xlib(
                    raw_window_handle::XlibDisplayHandle::new(display, screen),
                );
                // SAFETY: tao opens this X display with XOpenDisplay and never
                // closes it, so the pointer stays valid for the whole process.
                #[allow(unsafe_code)]
                return Ok(unsafe { DisplayHandle::borrow_raw(raw) });
            }
            self.window.display_handle()
        }
    }
}

/// State shared by the render thread and the commands.
#[derive(Default)]
struct Shared {
    /// Panel rectangles in CSS pixels.
    panels: Vec<Rect>,
    blur: bool,
    launch: bool,
    selected: Option<usize>,
    /// The last frame's scene and its size in physical pixels, for picking.
    scene: Option<(Scene, (u32, u32))>,
    scale: f64,
}

type SharedState = Arc<Mutex<Shared>>;

/// Simulation step, exposed so the UI can show it.
#[tauri::command]
fn sim_step_seconds() -> f64 {
    sandbox_core::STEP_SECONDS
}

#[tauri::command]
fn set_panels(state: tauri::State<'_, SharedState>, rects: Vec<Rect>) {
    if let Ok(mut s) = state.lock() {
        s.panels = rects;
    }
}

#[tauri::command]
fn set_blur(state: tauri::State<'_, SharedState>, on: bool) {
    if let Ok(mut s) = state.lock() {
        s.blur = on;
    }
}

#[tauri::command]
fn launch(state: tauri::State<'_, SharedState>) {
    if let Ok(mut s) = state.lock() {
        s.launch = true;
    }
}

/// A click on empty space at CSS pixel (x, y). Returns the part's name.
#[tauri::command]
fn pick(state: tauri::State<'_, SharedState>, x: f64, y: f64) -> Option<String> {
    let mut s = state.lock().ok()?;
    let scale = s.scale;
    let hit = s
        .scene
        .as_ref()
        .and_then(|(scene, size)| scene.pick(*size, (x * scale, y * scale)));
    let (_, looks) = demo::rocket();
    let hit = hit.filter(|i| *i < looks.len());
    s.selected = hit;
    hit.map(|i| looks[i].name.to_string())
}

#[derive(Clone, Serialize)]
struct FrameInfo {
    /// The selected part's centre on screen in CSS pixels.
    anchor: Option<(f64, f64)>,
    selected: Option<String>,
    phase: &'static str,
    altitude_m: f64,
    speed_m_s: f64,
    tick: u64,
    frame_ms: f64,
    adapter: String,
}

fn render_loop(window: tauri::WebviewWindow, state: SharedState) -> Result<(), String> {
    let target = surface_target::Target::new(window.as_ref().window())?;
    let mut desc = wgpu::InstanceDescriptor::new_with_display_handle(Box::new(target.clone()));
    desc.backends = wgpu::Backends::all();
    let instance = wgpu::Instance::new(desc);
    let surface = instance.create_surface(target).map_err(|e| e.to_string())?;
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::LowPower,
        force_fallback_adapter: false,
        compatible_surface: Some(&surface),
        apply_limit_buckets: false,
    }))
    .map_err(|e| e.to_string())?;
    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        label: Some("window"),
        required_limits:
            wgpu::Limits::downlevel_webgl2_defaults().using_resolution(adapter.limits()),
        ..Default::default()
    }))
    .map_err(|e| e.to_string())?;
    let caps = surface.get_capabilities(&adapter);
    let format = caps
        .formats
        .iter()
        .copied()
        .find(|f| f.remove_srgb_suffix() != *f)
        .unwrap_or(caps.formats[0]);
    let adapter_name = format!(
        "{} ({:?})",
        adapter.get_info().name,
        adapter.get_info().backend
    );
    let mut renderer = WorldRenderer::new(&device, format);
    let mut config: Option<wgpu::SurfaceConfiguration> = None;

    let mut world = World::test_rocket(0x5A4D_B0C5);
    let started = Instant::now();
    let mut launched_at: Option<Instant> = None;
    let mut last = Instant::now();
    loop {
        let frame_start = Instant::now();
        let size = window.inner_size().map_err(|e| e.to_string())?;
        let size = (size.width.max(1), size.height.max(1));
        let scale = window.scale_factor().unwrap_or(1.0);
        if config.as_ref().is_none_or(|c| (c.width, c.height) != size) {
            let c = wgpu::SurfaceConfiguration {
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                format,
                width: size.0,
                height: size.1,
                present_mode: wgpu::PresentMode::AutoVsync,
                desired_maximum_frame_latency: 2,
                alpha_mode: caps.alpha_modes[0],
                view_formats: vec![],
                color_space: wgpu::SurfaceColorSpace::Auto,
            };
            surface.configure(&device, &c);
            config = Some(c);
        }

        let (panels, blur, launch, selected) = {
            let mut s = state.lock().map_err(|e| e.to_string())?;
            s.scale = scale;
            let px: Vec<Rect> = s
                .panels
                .iter()
                .map(|r| r.map(|v| v * scale as f32))
                .collect();
            (px, s.blur, s.launch, s.selected)
        };

        // The sim runs at a fixed 60 steps a second of wall time once launched.
        let build_t = started.elapsed().as_secs_f32() / BUILD_SECONDS;
        let phase = if build_t < 1.0 {
            "building"
        } else if launch {
            let at = *launched_at.get_or_insert_with(Instant::now);
            let due = (at.elapsed().as_secs_f64() / sandbox_core::STEP_SECONDS) as u64;
            while world.tick.0 < due && matches!(world.status, Status::OnPad | Status::Flying) {
                let i = scripted_input(&world);
                world.step(i);
            }
            "flying"
        } else {
            "ready"
        };

        let lift = world.altitude_m().max(0.0);
        let backdrop = if lift > 100_000.0 {
            Backdrop::Space
        } else {
            Backdrop::Pad
        };
        let camera = Camera {
            position: [42.0, 9.0 + lift, 55.0],
            look_at: [0.0, 12.0 + lift, 0.0],
            fov_deg: 50.0,
        };
        let scene = demo::scene(backdrop, camera, 70.0, build_t, lift);

        let frame = match surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(f)
            | wgpu::CurrentSurfaceTexture::Suboptimal(f) => f,
            _ => {
                surface.configure(&device, config.as_ref().ok_or("no config")?);
                continue;
            }
        };
        let view = frame.texture.create_view(&Default::default());
        renderer.render(
            &device,
            &queue,
            &view,
            size,
            &scene,
            &panels,
            RenderOptions {
                blur,
                ..RenderOptions::full()
            },
        );
        queue.present(frame);

        let (_, looks) = demo::rocket();
        let anchor = selected
            .and_then(|i| scene.objects.get(i))
            .and_then(|o| camera.project(size, o.center))
            .map(|(x, y)| (x / scale, y / scale));
        let info = FrameInfo {
            anchor,
            selected: selected.map(|i| looks[i].name.to_string()),
            phase,
            altitude_m: lift,
            speed_m_s: world.velocity.length(),
            tick: world.tick.0,
            frame_ms: last.elapsed().as_secs_f64() * 1000.0,
            adapter: adapter_name.clone(),
        };
        last = Instant::now();
        if let Ok(mut s) = state.lock() {
            s.scene = Some((scene, size));
        }
        let _ = window.emit("frame", info);
        // Present already waits for vsync; this only caps runaway loops.
        if let Some(rest) = Duration::from_millis(4).checked_sub(frame_start.elapsed()) {
            std::thread::sleep(rest);
        }
    }
}

/// Start the app.
///
/// # Panics
/// If Tauri cannot start, which leaves nothing to fall back to.
pub fn run() {
    let state: SharedState = Arc::new(Mutex::new(Shared {
        blur: true,
        scale: 1.0,
        ..Default::default()
    }));
    tauri::Builder::default()
        .manage(state.clone())
        .invoke_handler(tauri::generate_handler![
            sim_step_seconds,
            set_panels,
            set_blur,
            launch,
            pick
        ])
        .setup(move |app| {
            let window = app.get_webview_window("main").ok_or("no main window")?;
            std::thread::spawn(move || {
                if let Err(e) = render_loop(window.clone(), state) {
                    eprintln!("world renderer stopped: {e}");
                    let _ = window.emit("renderer_error", e);
                }
            });
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running the sandbox");
}
