//! The desktop shell. It opens the window and runs three threads:
//!
//! - the sim thread steps the world at a fixed 60 Hz and sends a flight
//!   summary to the panels 20 times a second;
//! - the render thread draws the wgpu world under the transparent webview,
//!   blending between the last two sim states;
//! - the autosave thread writes the current craft every 5 seconds if it
//!   changed.
//!
//! The panels reach the app only through the commands in [`ipc::COMMANDS`],
//! and the capability file allows exactly those. Files live in one folder.

mod files;
mod ipc;

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use files::{Autosaver, Library};
use ipc::{CraftInfo, CraftName, FlightSummary, FrameInfo, Phase, Point, SetPanels, Toggle, View};
use sandbox_core::rocket::{Status, World, scripted_input};
use sandbox_formats::craft::CraftFile;
use sandbox_render::demo::{self, Backdrop, Orbit};
use sandbox_render::interp::{Interpolator, Sample};
use sandbox_render::world::{Rect, RenderOptions, Scene, WorldRenderer};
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

/// State shared by the threads and the commands.
struct Shared {
    /// Panel rectangles in CSS pixels.
    panels: Vec<Rect>,
    blur: bool,
    low_detail: bool,
    launched_at: Option<Instant>,
    selected: Option<usize>,
    view: Orbit,
    /// The last frame's scene and its size in physical pixels, for picking.
    scene: Option<(Scene, (u32, u32))>,
    scale: f64,
    /// The rocket's last two sim states, for drawing between steps.
    interp: Interpolator,
    /// The craft being worked on, and its name in the library.
    craft: CraftFile,
    craft_name: String,
    library: Option<Library>,
}

type SharedState = Arc<Mutex<Shared>>;

fn lock(state: &SharedState) -> Result<std::sync::MutexGuard<'_, Shared>, String> {
    state
        .lock()
        .map_err(|_| "the app state is unavailable".to_string())
}

fn info(name: &str, craft: &CraftFile) -> CraftInfo {
    CraftInfo {
        name: name.to_string(),
        parts: u32::try_from(craft.parts.len()).unwrap_or(u32::MAX),
        hash: format!("{:016x}", craft.content_hash()),
    }
}

/// Simulation step, exposed so the UI can show it.
#[tauri::command]
fn sim_step_seconds() -> f64 {
    sandbox_core::STEP_SECONDS
}

#[tauri::command]
fn set_panels(state: tauri::State<'_, SharedState>, args: SetPanels) -> Result<(), String> {
    lock(&state)?.panels = args.rects;
    Ok(())
}

#[tauri::command]
fn set_blur(state: tauri::State<'_, SharedState>, args: Toggle) -> Result<(), String> {
    lock(&state)?.blur = args.on;
    Ok(())
}

#[tauri::command]
fn set_low_detail(state: tauri::State<'_, SharedState>, args: Toggle) -> Result<(), String> {
    lock(&state)?.low_detail = args.on;
    Ok(())
}

#[tauri::command]
fn launch(state: tauri::State<'_, SharedState>) -> Result<(), String> {
    let mut s = lock(&state)?;
    if s.launched_at.is_none() {
        s.launched_at = Some(Instant::now());
    }
    Ok(())
}

/// A click on empty space at CSS pixel (x, y). Returns the part's name.
#[tauri::command]
fn pick(state: tauri::State<'_, SharedState>, args: Point) -> Result<Option<String>, String> {
    let mut s = lock(&state)?;
    let scale = s.scale;
    let hit = s
        .scene
        .as_ref()
        .and_then(|(scene, size)| scene.pick(*size, (args.x * scale, args.y * scale)));
    let (_, looks) = demo::rocket();
    let hit = hit.filter(|i| *i < looks.len());
    s.selected = hit;
    Ok(hit.map(|i| looks[i].name.to_string()))
}

/// Moves the camera. Returns the view actually used, kept in range.
#[tauri::command]
fn set_view(state: tauri::State<'_, SharedState>, args: View) -> Result<View, String> {
    let v = Orbit {
        yaw_deg: args.yaw_deg,
        pitch_deg: args.pitch_deg,
        distance_m: args.distance_m,
    }
    .clamped();
    lock(&state)?.view = v;
    Ok(View {
        yaw_deg: v.yaw_deg,
        pitch_deg: v.pitch_deg,
        distance_m: v.distance_m,
    })
}

#[tauri::command]
fn list_crafts(state: tauri::State<'_, SharedState>) -> Result<Vec<String>, String> {
    let s = lock(&state)?;
    let lib = s
        .library
        .as_ref()
        .ok_or("the craft folder is not available")?;
    lib.list_crafts().map_err(|e| e.to_string())
}

#[tauri::command]
fn save_craft(state: tauri::State<'_, SharedState>, args: CraftName) -> Result<CraftInfo, String> {
    let mut s = lock(&state)?;
    let lib = s
        .library
        .as_ref()
        .ok_or("the craft folder is not available")?;
    lib.save_craft(&args.name, &s.craft)
        .map_err(|e| e.to_string())?;
    s.craft_name = args.name;
    Ok(info(&s.craft_name, &s.craft))
}

#[tauri::command]
fn load_craft(state: tauri::State<'_, SharedState>, args: CraftName) -> Result<CraftInfo, String> {
    let mut s = lock(&state)?;
    let lib = s
        .library
        .as_ref()
        .ok_or("the craft folder is not available")?;
    let craft = lib.load_craft(&args.name).map_err(|e| e.to_string())?;
    let out = info(&args.name, &craft);
    s.craft = craft;
    s.craft_name = args.name;
    Ok(out)
}

fn phase(started: Instant, launched: bool, status: Status) -> Phase {
    match status {
        Status::Crashed => Phase::Crashed,
        Status::Failed => Phase::Failed,
        _ if started.elapsed().as_secs_f32() < BUILD_SECONDS => Phase::Building,
        _ if launched => Phase::Flying,
        _ => Phase::Ready,
    }
}

/// Steps the world at a fixed 60 Hz of wall time once launched, and sends the
/// flight summary 20 times a second.
fn sim_loop(app: tauri::AppHandle, state: SharedState, started: Instant) -> Result<(), String> {
    let mut world = World::test_rocket(0x5A4D_B0C5);
    let summary_every = Duration::from_secs(1) / ipc::SUMMARY_HZ;
    let mut next_summary = Instant::now();
    lock(&state)?.interp.push(Sample {
        tick: 0,
        position_m: [0.0, 0.0, 0.0],
    });
    loop {
        let launched_at = lock(&state)?.launched_at;
        if let Some(at) = launched_at {
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            let due = (at.elapsed().as_secs_f64() / sandbox_core::STEP_SECONDS) as u64;
            let mut samples = Vec::new();
            while world.tick.0 < due && matches!(world.status, Status::OnPad | Status::Flying) {
                let i = scripted_input(&world);
                world.step(i);
                samples.push(Sample {
                    tick: world.tick.0,
                    position_m: [0.0, world.altitude_m().max(0.0), 0.0],
                });
            }
            // Only the last two matter for drawing.
            let skip = samples.len().saturating_sub(2);
            let mut s = lock(&state)?;
            for sample in samples.into_iter().skip(skip) {
                s.interp.push(sample);
            }
        }
        if Instant::now() >= next_summary {
            next_summary += summary_every;
            let summary = FlightSummary {
                phase: phase(started, launched_at.is_some(), world.status),
                altitude_m: world.altitude_m(),
                speed_m_s: world.velocity.length(),
                tick: world.tick.0,
                apsides_km: world
                    .apsides_altitude_m()
                    .map(|(lo, hi)| [lo / 1000.0, hi / 1000.0]),
            };
            let _ = app.emit("summary", summary);
        }
        std::thread::sleep(Duration::from_secs_f64(sandbox_core::STEP_SECONDS / 4.0));
    }
}

/// Writes the craft to the autosave slot every 5 seconds if it changed.
fn autosave_loop(app: tauri::AppHandle, state: SharedState) -> Result<(), String> {
    let mut saver = Autosaver::default();
    loop {
        std::thread::sleep(Duration::from_millis(500));
        let (craft, lib) = {
            let s = lock(&state)?;
            (s.craft.clone(), s.library.clone())
        };
        let Some(lib) = lib else { return Ok(()) };
        let now = Instant::now();
        if saver.due(now, &craft) {
            match lib.save_craft(files::AUTOSAVE, &craft) {
                Ok(()) => {
                    saver.saved(now, &craft);
                    let _ = app.emit("autosaved", info(files::AUTOSAVE, &craft));
                }
                Err(e) => eprintln!("autosave failed: {e}"),
            }
        }
    }
}

fn render_loop(
    window: tauri::WebviewWindow,
    state: SharedState,
    started: Instant,
) -> Result<(), String> {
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

        let (panels, options, selected, view, lift) = {
            let mut s = lock(&state)?;
            s.scale = scale;
            #[allow(clippy::cast_possible_truncation)]
            let px: Vec<Rect> = s
                .panels
                .iter()
                .map(|r| r.map(|v| v * scale as f32))
                .collect();
            let options = if s.low_detail {
                RenderOptions {
                    blur: s.blur,
                    ..RenderOptions::low_detail()
                }
            } else {
                RenderOptions {
                    blur: s.blur,
                    ..RenderOptions::full()
                }
            };
            // Draw one tick behind the sim, so there is always a state on
            // each side to blend between.
            let at = s.launched_at.map_or(0.0, |t| {
                t.elapsed().as_secs_f64() / sandbox_core::STEP_SECONDS - 1.0
            });
            let lift = s.interp.position_at(at).map_or(0.0, |p| p[1]);
            (px, options, s.selected, s.view, lift)
        };
        let build_t = started.elapsed().as_secs_f32() / BUILD_SECONDS;
        let backdrop = if lift > sandbox_render::world::SPACE_ALTITUDE_M {
            Backdrop::Space
        } else {
            Backdrop::Pad
        };
        let camera = view.camera(lift);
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
        renderer.render(&device, &queue, &view, size, &scene, &panels, options);
        queue.present(frame);

        let (_, looks) = demo::rocket();
        let anchor = selected.and_then(|i| scene.anchor(size, i));
        let info = FrameInfo {
            anchor: anchor.map(|((x, y), _)| [x / scale, y / scale]),
            anchor_visible: anchor.is_some_and(|(_, v)| v),
            selected: selected.map(|i| looks[i].name.to_string()),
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
    let craft = CraftFile::parse(include_str!("../../../../assets/crafts/test_rocket.json"))
        .expect("the built-in test rocket is valid");
    let state: SharedState = Arc::new(Mutex::new(Shared {
        panels: Vec::new(),
        blur: true,
        low_detail: false,
        launched_at: None,
        selected: None,
        view: Orbit::START,
        scene: None,
        scale: 1.0,
        interp: Interpolator::default(),
        craft,
        craft_name: files::AUTOSAVE.to_string(),
        library: None,
    }));
    let started = Instant::now();
    tauri::Builder::default()
        .manage(state.clone())
        .invoke_handler(tauri::generate_handler![
            sim_step_seconds,
            set_panels,
            set_blur,
            set_low_detail,
            launch,
            pick,
            set_view,
            list_crafts,
            save_craft,
            load_craft
        ])
        .setup(move |app| {
            // The one folder the app writes to: Documents/Sandbox, or the
            // app's own data folder if there is no Documents folder.
            let root = app
                .path()
                .document_dir()
                .map(|d| d.join("Sandbox"))
                .or_else(|_| app.path().app_data_dir())?;
            match Library::open(root) {
                Ok(lib) => lock(&state)?.library = Some(lib),
                Err(e) => eprintln!("the craft folder is not available: {e}"),
            }
            let window = app.get_webview_window("main").ok_or("no main window")?;
            let (s1, s2, s3) = (state.clone(), state.clone(), state);
            let (h1, h2) = (app.handle().clone(), app.handle().clone());
            std::thread::spawn(move || {
                if let Err(e) = sim_loop(h1, s1, started) {
                    eprintln!("simulation stopped: {e}");
                }
            });
            std::thread::spawn(move || {
                if let Err(e) = autosave_loop(h2, s2) {
                    eprintln!("autosave stopped: {e}");
                }
            });
            std::thread::spawn(move || {
                if let Err(e) = render_loop(window.clone(), s3, started) {
                    eprintln!("world renderer stopped: {e}");
                    let _ = window.emit("renderer_error", e);
                }
            });
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running the sandbox");
}
