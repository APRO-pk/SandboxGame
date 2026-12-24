//! The desktop shell. It opens the window and runs three threads:
//!
//! - the sim thread advances the flight session one frame every 1/60 s of
//!   wall time (time warp runs more steps per frame, or jumps on rails) and
//!   sends a flight summary to the panels 20 times a second;
//! - the render thread draws the wgpu world under the transparent webview:
//!   the craft assembling on the pad, the flight, or the map;
//! - the autosave thread writes the current craft every 5 seconds if it
//!   changed, and the flight in progress, so a crash or power cut can be
//!   resumed;
//! - the queue thread hands in runs that waited for the school server.
//!
//! The panels reach the app only through the commands in [`ipc::COMMANDS`],
//! and the capability file allows exactly those. Files live in one folder.

mod class_cmds;
mod crew;
mod explore;
pub use class_cmds::dashboard_of;
pub mod calc;
pub mod classroom;
pub mod files;
pub mod game;
pub mod hangar;
pub mod ipc;
pub mod lab;
mod lessons;
mod packs;
mod play;
pub mod propellants;
pub mod thumbs;
mod v2;
pub mod worlds;

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use files::{Autosaver, Library};
use game::Design;
use ipc::{
    BuilderState, BurnAt, Controls, CraftInfo, CraftName, FrameInfo, Id, LabControl, LabExperiment,
    LabOpen, LabPropellantInfo, LabSummary, Level, PartInfo, PlanInfo, Point, PropellantAsk,
    PropellantReport, PropellantSave, Screen, Scrub, SeriesArgs, SeriesData, SetPanels, SetRoom,
    SetScreen, SetStack, Shelf as ShelfState, StackRow, SubstanceNew, Toggle, View,
};
use sandbox_chem::Tables;
use sandbox_core::flight::{Flight, Status};
use sandbox_core::rocket::Input;
use sandbox_parts::kit::StackItem;
use sandbox_render::flight::{self as scenes, FlightView, chase_camera};
use sandbox_render::pixel::{self, PixelRenderer};
use sandbox_render::world::{Rect, RenderOptions, Scene, WorldRenderer};
use sandbox_sim::recorder::Series;
use sandbox_sim::{Pilot, Session};
use tauri::{Emitter, Manager};

/// Seconds the build animation takes (the plan asks for about 2).
const BUILD_SECONDS: f32 = 2.0;

/// The chase camera's range, m.
const MIN_DISTANCE_M: f64 = 8.0;
const MAX_DISTANCE_M: f64 = 3_000.0;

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
    arrows: bool,
    screen: Screen,
    selected: Option<usize>,
    view: View,
    /// The last frame's scene and its size in physical pixels, for picking.
    scene: Option<(Scene, (u32, u32))>,
    scale: f64,
    tables: Arc<Tables>,
    /// The craft in the builder.
    design: Design,
    /// When the design last changed: the build animation runs from here.
    design_at: Instant,
    library: Option<Library>,
    /// The flight, once launched.
    session: Option<Session>,
    /// The player's controls for the next frame.
    manual: Input,
    /// The flight the scrubber went back to, and its tick.
    scrubbed: Option<(u64, Box<Flight>)>,
    class: class_cmds::Class,
    thumbs: thumbs::Thumbs,
    /// The chemistry experiment, once one is opened.
    lab: Option<lab::Lab>,
    /// The lab's shelves and the propellants the player has kept.
    workshop: propellants::Workshop,
    /// The Vehicles screen's live vehicle.
    hangar: hangar::Hangar,
    /// What the flight view colours parts by.
    overlay: ipc::Overlay,
    /// Free play's laws (a mission brings its own).
    free_laws: sandbox_core::flight::Laws,
    sky: ipc::SkySettings,
    /// Career, codex, badges and the block program.
    play: play::Play,
    /// The crew flight this computer is part of.
    crew: Option<crew::Local>,
    /// The player paused the flight: the sim holds it where it is.
    paused: bool,
    /// The free part of the window in CSS pixels, from the panels' layout.
    room: Option<[f32; 4]>,
}

type SharedState = Arc<Mutex<Shared>>;

fn lock(state: &SharedState) -> Result<std::sync::MutexGuard<'_, Shared>, String> {
    state
        .lock()
        .map_err(|_| "the app state is unavailable".to_string())
}

fn info(name: &str, craft: &sandbox_formats::craft::CraftFile) -> CraftInfo {
    CraftInfo {
        name: name.to_string(),
        parts: u32::try_from(craft.parts.len()).unwrap_or(u32::MAX),
        hash: format!("{:016x}", craft.content_hash()),
    }
}

fn clamp_view(v: View) -> View {
    View {
        yaw_deg: v.yaw_deg.rem_euclid(360.0),
        pitch_deg: v.pitch_deg.clamp(-80.0, 85.0),
        distance_m: v.distance_m.clamp(MIN_DISTANCE_M, MAX_DISTANCE_M),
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
fn set_arrows(state: tauri::State<'_, SharedState>, args: Toggle) -> Result<(), String> {
    lock(&state)?.arrows = args.on;
    Ok(())
}

/// The flight on screen: the scrubbed one, the live one, or none.
/// Holds the flight still, or lets it run again.
#[tauri::command]
fn set_paused(state: tauri::State<'_, SharedState>, args: Toggle) -> Result<(), String> {
    let mut s = lock(&state)?;
    if args.on && s.session.is_none() {
        return Err("launch first".into());
    }
    s.paused = args.on;
    Ok(())
}

/// Where the panels leave room for the lab bench.
#[tauri::command]
fn set_room(state: tauri::State<'_, SharedState>, args: SetRoom) -> Result<(), String> {
    let [x, y, w, h] = args.rect;
    if ![x, y, w, h].iter().all(|v| v.is_finite()) || w < 1.0 || h < 1.0 {
        return Err("the room must have a size".into());
    }
    lock(&state)?.room = Some(args.rect);
    Ok(())
}

fn shown(s: &Shared) -> Option<&Flight> {
    s.scrubbed
        .as_ref()
        .map(|(_, f)| f.as_ref())
        .or(s.session.as_ref().map(|x| &x.flight))
}

/// A click on empty space at CSS pixel (x, y). Returns the part clicked.
#[tauri::command]
fn pick(state: tauri::State<'_, SharedState>, args: Point) -> Result<Option<PartInfo>, String> {
    let mut s = lock(&state)?;
    // The lab draws the bench, not the craft: there is no part to pick.
    if s.screen == Screen::Lab {
        return Ok(None);
    }
    let scale = s.scale;
    let n = s.design.parts.len();
    let hit = s
        .scene
        .as_ref()
        .and_then(|(scene, size)| scene.pick(*size, (args.x * scale, args.y * scale)))
        .filter(|i| *i < n);
    s.selected = hit;
    Ok(hit.and_then(|i| part_info(&s, i)))
}

fn part_info(s: &Shared, i: usize) -> Option<PartInfo> {
    let (vehicle, attached) = match shown(s) {
        Some(f) => (&f.vehicle, f.attached.get(i).copied().unwrap_or(false)),
        None => (&s.design.assembly.as_ref().ok()?.vehicle, true),
    };
    let b = vehicle.bodies.get(i)?;
    Some(PartInfo {
        index: u32::try_from(i).ok()?,
        name: b.name.clone(),
        material: game::material_name(&s.design.parts.get(i)?.material),
        mass_kg: b.mass_kg(),
        propellant_kg: b.propellant_kg,
        attached,
        axial_strength_n: b.axial_strength_n,
        bend_strength_nm: b.bend_strength_nm,
    })
}

/// Moves the camera. Returns the view actually used, kept in range.
#[tauri::command]
fn set_view(state: tauri::State<'_, SharedState>, args: View) -> Result<View, String> {
    let v = clamp_view(args);
    lock(&state)?.view = v;
    Ok(v)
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
    if s.design.assembly.is_err() {
        return Err("this stack does not make a craft yet".into());
    }
    let mut craft = s.design.craft.clone();
    craft.name.clone_from(&args.name);
    let lib = s
        .library
        .as_ref()
        .ok_or("the craft folder is not available")?;
    lib.save_craft(&args.name, &craft)
        .map_err(|e| e.to_string())?;
    s.design.name.clone_from(&args.name);
    s.design.craft = craft;
    Ok(info(&args.name, &s.design.craft))
}

/// Puts a design in the builder: the flight ends and the build replays.
fn set_design(s: &mut Shared, d: Design) -> BuilderState {
    s.design = d;
    s.design_at = Instant::now();
    s.session = None;
    s.scrubbed = None;
    s.selected = None;
    s.screen = Screen::Build;
    game::builder_state(&s.design, &s.workshop.propellants)
}

#[tauri::command]
fn load_craft(
    state: tauri::State<'_, SharedState>,
    args: CraftName,
) -> Result<BuilderState, String> {
    let mut s = lock(&state)?;
    let lib = s
        .library
        .as_ref()
        .ok_or("the craft folder is not available")?;
    let craft = lib.load_craft(&args.name).map_err(|e| e.to_string())?;
    let stack = game::stack_of(&craft).ok_or("this craft has parts the builder cannot edit yet")?;
    let d = Design::from_craft(craft, stack, &s.tables);
    Ok(set_design(&mut s, d))
}

#[tauri::command]
fn builder(state: tauri::State<'_, SharedState>) -> Result<BuilderState, String> {
    let s = lock(&state)?;
    Ok(game::builder_state(&s.design, &s.workshop.propellants))
}

fn item(r: &StackRow) -> StackItem {
    StackItem {
        id: r.id.clone(),
        material: r.material.clone(),
        propellant: r.propellant.clone(),
        fill: r.fill.clamp(0.0, 1.0),
        area_ratio: None,
        fins: r.fins,
        fin_height_m: 0.0,
    }
}

#[tauri::command]
fn set_stack(state: tauri::State<'_, SharedState>, args: SetStack) -> Result<BuilderState, String> {
    let mut s = lock(&state)?;
    // Keep what the panel cannot change (a template's nozzle or fin
    // height) for rows that are still the same part.
    let old = s.design.stack.clone();
    let items: Vec<StackItem> = args
        .rows
        .iter()
        .enumerate()
        .map(|(i, r)| {
            let mut it = item(r);
            if let Some(o) = old.get(i).filter(|o| o.id == it.id) {
                it.area_ratio = o.area_ratio;
                it.fin_height_m = o.fin_height_m;
            }
            it
        })
        .collect();
    let chemistry = propellants::available(&s.workshop.propellants, &s.design.craft);
    let d = Design::new(&args.name, items, &chemistry, &s.tables);
    Ok(set_design(&mut s, d))
}

#[tauri::command]
fn use_template(state: tauri::State<'_, SharedState>, args: Id) -> Result<BuilderState, String> {
    let mut s = lock(&state)?;
    let d = Design::template(&args.id, &s.tables).ok_or("there is no such template")?;
    Ok(set_design(&mut s, d))
}

/// Puts the craft on the pad, ready to fly.
#[tauri::command]
fn launch(state: tauri::State<'_, SharedState>) -> Result<(), String> {
    let mut s = lock(&state)?;
    lessons::parts_allowed(&s)?;
    let vehicle = s
        .design
        .assembly
        .as_ref()
        .map_err(Clone::clone)?
        .vehicle
        .clone();
    let seed = s.design.craft.content_hash();
    let cost = s.design.assembly.as_ref().map_or(0.0, |a| a.cost());
    let night = worlds::sun_elevation_deg(s.sky.hour, s.sky.declination_deg, 0.0) < 0.0;
    play::on_launch(&mut s, cost, night)?;
    s.play.runner = None;
    s.class.replay = None;
    let session = class_cmds::mission_session(&mut s, vehicle, seed);
    s.session = Some(session);
    s.manual = Input {
        throttle: 255,
        pitch_mdeg: 0,
        stage: true,
    };
    s.scrubbed = None;
    s.paused = false;
    s.screen = Screen::Flight;
    Ok(())
}

#[tauri::command]
fn set_screen(state: tauri::State<'_, SharedState>, args: SetScreen) -> Result<(), String> {
    let mut s = lock(&state)?;
    let name = match args.screen {
        Screen::Lab => "lab",
        Screen::Vehicles => "vehicles",
        Screen::Worlds => "worlds",
        Screen::Game => "game",
        Screen::Explore => "explore",
        _ => "",
    };
    if s.class.settings.controls.hidden.iter().any(|h| h == name) {
        return Err("your teacher has switched this screen off for the class".into());
    }
    if args.screen == Screen::Lab {
        if s.lab.is_none() {
            return Err("open an experiment first".into());
        }
    } else if args.screen == Screen::Vehicles
        || args.screen == Screen::Worlds
        || args.screen == Screen::Game
        || args.screen == Screen::Lessons
        || args.screen == Screen::Explore
    {
        s.selected = None;
    } else if args.screen == Screen::Build {
        s.session = None;
        s.scrubbed = None;
        s.paused = false;
        s.class.replay = None;
        s.class.tracker = None;
        s.design_at = Instant::now();
    } else if s.session.is_none() {
        return Err("launch first".into());
    }
    s.screen = args.screen;
    Ok(())
}

#[tauri::command]
fn lab_list() -> Vec<LabExperiment> {
    lab::list()
}

#[tauri::command]
fn lab_open(state: tauri::State<'_, SharedState>, args: LabOpen) -> Result<LabSummary, String> {
    let mut s = lock(&state)?;
    let l = lab::Lab::open(&args.id)?;
    let summary = l.summary();
    play::record(&mut s, "lab_reaction");
    s.lab = Some(l);
    s.screen = Screen::Lab;
    s.selected = None;
    Ok(summary)
}

#[tauri::command]
fn lab_control(
    state: tauri::State<'_, SharedState>,
    args: LabControl,
) -> Result<LabSummary, String> {
    let mut s = lock(&state)?;
    let l = s.lab.as_mut().ok_or("open an experiment first")?;
    l.control(&args)?;
    Ok(l.summary())
}

#[tauri::command]
fn shelf(state: tauri::State<'_, SharedState>) -> Result<ShelfState, String> {
    Ok(lock(&state)?.workshop.shelf())
}

#[tauri::command]
fn propellant_estimate(
    state: tauri::State<'_, SharedState>,
    args: PropellantAsk,
) -> Result<PropellantReport, String> {
    let s = lock(&state)?;
    s.workshop.estimate(&args, &s.tables)
}

#[tauri::command]
fn propellant_keep(
    state: tauri::State<'_, SharedState>,
    args: PropellantSave,
) -> Result<Vec<LabPropellantInfo>, String> {
    let mut s = lock(&state)?;
    let tables = Arc::clone(&s.tables);
    s.workshop.keep(&args, &tables)?;
    play::record(&mut s, "lab_propellant");
    Ok(s.workshop
        .propellants
        .iter()
        .map(propellants::info)
        .collect())
}

#[tauri::command]
fn substance_add(
    state: tauri::State<'_, SharedState>,
    args: SubstanceNew,
) -> Result<ShelfState, String> {
    let mut s = lock(&state)?;
    s.workshop.add_substance(&args)?;
    Ok(s.workshop.shelf())
}

#[tauri::command]
fn balance_equation(args: ipc::BalanceAsk) -> Result<ipc::BalanceResult, String> {
    calc::balance(&args)
}

#[tauri::command]
fn work_amounts(
    state: tauri::State<'_, SharedState>,
    args: ipc::AmountsAsk,
) -> Result<ipc::AmountsResult, String> {
    calc::amounts(&lock(&state)?.workshop.db, &args)
}

#[tauri::command]
fn work_equilibrium(
    state: tauri::State<'_, SharedState>,
    args: ipc::EquilibriumAsk,
) -> Result<ipc::EquilibriumResult, String> {
    calc::equilibrium(&lock(&state)?.workshop.db, &args)
}

#[tauri::command]
fn half_cells() -> Vec<ipc::HalfCellInfo> {
    calc::half_cells()
}

#[tauri::command]
fn work_cell(args: ipc::CellAsk) -> Result<ipc::CellResult, String> {
    calc::cell_of(&args)
}

fn world_of(s: &Shared) -> ipc::WorldState {
    let l = s.free_laws;
    ipc::WorldState {
        laws: ipc::LawsView {
            gravity_scale: l.gravity_scale,
            air_density_scale: l.air_density_scale,
            wind_m_s: l.wind_m_s,
        },
        sky: worlds::sky_view(&s.sky),
    }
}

#[tauri::command]
fn world_state(state: tauri::State<'_, SharedState>) -> Result<ipc::WorldState, String> {
    Ok(world_of(&*lock(&state)?))
}

#[tauri::command]
fn world_solar(
    state: tauri::State<'_, SharedState>,
    args: ipc::SolarAsk,
) -> Result<ipc::SolarView, String> {
    play::record(&mut *lock(&state)?, "solar_system");
    worlds::solar_view(&args)
}

#[tauri::command]
async fn world_compare(
    state: tauri::State<'_, SharedState>,
    args: ipc::LawsView,
) -> Result<ipc::CompareResult, String> {
    let laws = worlds::laws_of(&args)?;
    let (vehicle, seed) = {
        let mut s = lock(&state)?;
        play::record(&mut s, "compared_rules");
        let v = s
            .design
            .assembly
            .as_ref()
            .map_err(Clone::clone)?
            .vehicle
            .clone();
        (v, s.design.craft.content_hash())
    };
    tauri::async_runtime::spawn_blocking(move || worlds::compare(&vehicle, seed, laws))
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn world_laws(
    state: tauri::State<'_, SharedState>,
    args: ipc::LawsView,
) -> Result<ipc::WorldState, String> {
    let mut s = lock(&state)?;
    if s.class.settings.controls.lock_laws {
        return Err("your teacher has locked the laws to Earth's for this class".into());
    }
    s.free_laws = worlds::laws_of(&args)?;
    Ok(world_of(&s))
}

#[tauri::command]
fn world_sky(
    state: tauri::State<'_, SharedState>,
    args: ipc::SkySettings,
) -> Result<ipc::WorldState, String> {
    if !(0.0..=24.0).contains(&args.hour) || !(-23.5..=23.5).contains(&args.declination_deg) {
        return Err("pick an hour from 0 to 24 and a season".into());
    }
    let mut s = lock(&state)?;
    s.sky = args;
    Ok(world_of(&s))
}

fn groups(s: &Shared) -> Result<Vec<ipc::Subassembly>, String> {
    s.library
        .as_ref()
        .ok_or("the craft folder is not available")?
        .list_groups()
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn subassemblies(state: tauri::State<'_, SharedState>) -> Result<Vec<ipc::Subassembly>, String> {
    groups(&*lock(&state)?)
}

#[tauri::command]
fn subassembly_save(
    state: tauri::State<'_, SharedState>,
    args: ipc::Subassembly,
) -> Result<Vec<ipc::Subassembly>, String> {
    let s = lock(&state)?;
    s.library
        .as_ref()
        .ok_or("the craft folder is not available")?
        .save_group(&args.name, &args.rows)
        .map_err(|e| e.to_string())?;
    groups(&s)
}

#[tauri::command]
fn subassembly_delete(
    state: tauri::State<'_, SharedState>,
    args: CraftName,
) -> Result<Vec<ipc::Subassembly>, String> {
    let s = lock(&state)?;
    s.library
        .as_ref()
        .ok_or("the craft folder is not available")?
        .delete_group(&args.name)
        .map_err(|e| e.to_string())?;
    groups(&s)
}

#[tauri::command]
fn set_overlay(state: tauri::State<'_, SharedState>, args: ipc::SetOverlay) -> Result<(), String> {
    lock(&state)?.overlay = args.overlay;
    Ok(())
}

#[tauri::command]
fn sat_run(
    state: tauri::State<'_, SharedState>,
    args: ipc::SatAsk,
) -> Result<ipc::SatReport, String> {
    let r = hangar::satellite(&args)?;
    play::record(&mut *lock(&state)?, "satellite_run");
    Ok(r)
}

#[tauri::command]
fn vehicle_start(
    state: tauri::State<'_, SharedState>,
    args: ipc::VehicleStart,
) -> Result<ipc::VehicleSummary, String> {
    let mut s = lock(&state)?;
    s.hangar.start(&args)?;
    s.play.vehicle_counted = false;
    if args.kind == ipc::VehicleKind::Aircraft {
        play::record(&mut s, "flew_aircraft");
    }
    s.screen = Screen::Vehicles;
    s.selected = None;
    s.hangar
        .summary()
        .ok_or_else(|| "the vehicle did not start".into())
}

#[tauri::command]
fn vehicle_control(
    state: tauri::State<'_, SharedState>,
    args: ipc::VehicleControl,
) -> Result<Option<ipc::VehicleSummary>, String> {
    let mut s = lock(&state)?;
    s.hangar.control = ipc::VehicleControl {
        warp: args.warp.clamp(1, hangar::MAX_WARP),
        ..args
    };
    Ok(s.hangar.summary())
}

#[tauri::command]
fn vehicle_state(
    state: tauri::State<'_, SharedState>,
) -> Result<Option<ipc::VehicleSummary>, String> {
    Ok(lock(&state)?.hangar.summary())
}

#[tauri::command]
fn controls(state: tauri::State<'_, SharedState>, args: Controls) -> Result<(), String> {
    let mut s = lock(&state)?;
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let throttle = (args.throttle.clamp(0.0, 1.0) * 255.0).round() as u8;
    #[allow(clippy::cast_possible_truncation)]
    let pitch_mdeg = (args.pitch_deg.clamp(-180.0, 180.0) * 1000.0).round() as i32;
    let stage = s.manual.stage || args.stage;
    s.manual = Input {
        throttle,
        pitch_mdeg,
        stage,
    };
    // Taking the controls hands the craft back to the player.
    if let Some(x) = s.session.as_mut()
        && (args.stage || throttle > 0)
        && x.pilot == Pilot::ToOrbit
    {
        x.pilot = Pilot::Manual;
    }
    Ok(())
}

#[tauri::command]
fn set_pilot(state: tauri::State<'_, SharedState>, args: Id) -> Result<(), String> {
    let mut s = lock(&state)?;
    if s.class.replay.is_some() {
        return Err("this is a replay: it can only be watched".into());
    }
    let by_hand = s
        .class
        .active
        .as_ref()
        .is_some_and(|a| !a.mission.build.allow_autopilot);
    let x = s.session.as_mut().ok_or("launch first")?;
    if by_hand && args.id != "manual" {
        return Err("this mission is flown by hand: the autopilot is off".into());
    }
    x.pilot = match args.id.as_str() {
        "manual" => Pilot::Manual,
        "to_orbit" => Pilot::ToOrbit,
        "plan" if x.plan.is_some() => Pilot::Plan,
        "plan" => return Err("plan a burn first".into()),
        _ => return Err("no such pilot".into()),
    };
    Ok(())
}

#[tauri::command]
fn set_warp(state: tauri::State<'_, SharedState>, args: Level) -> Result<u32, String> {
    let mut s = lock(&state)?;
    let x = s.session.as_mut().ok_or("launch first")?;
    x.set_warp(args.level)
        .map_err(|r| game::refusal(r).to_string())?;
    Ok(x.warp())
}

#[tauri::command]
fn plan_burn(state: tauri::State<'_, SharedState>, args: BurnAt) -> Result<PlanInfo, String> {
    let mut s = lock(&state)?;
    let x = s.session.as_mut().ok_or("launch first")?;
    let p = game::plan_at(&x.flight, args.at_high, args.prograde_m_s, args.radial_m_s)
        .ok_or("there is no orbit to plan on yet")?;
    x.set_plan(Some(p));
    Ok(game::plan_info(&x.flight, &p))
}

#[tauri::command]
fn circularise(state: tauri::State<'_, SharedState>) -> Result<PlanInfo, String> {
    let mut s = lock(&state)?;
    let x = s.session.as_mut().ok_or("launch first")?;
    let dv = game::circularise_m_s(&x.flight).ok_or("there is no orbit to plan on yet")?;
    let p = game::plan_at(&x.flight, true, dv, 0.0).ok_or("there is no high point ahead")?;
    x.set_plan(Some(p));
    x.pilot = Pilot::Plan;
    Ok(game::plan_info(&x.flight, &p))
}

#[tauri::command]
fn clear_plan(state: tauri::State<'_, SharedState>) -> Result<(), String> {
    let mut s = lock(&state)?;
    if let Some(x) = s.session.as_mut() {
        x.set_plan(None);
    }
    Ok(())
}

/// Goes back to a moment of the flight, replayed from the recording, or
/// back to the live flight.
#[tauri::command]
fn scrub(state: tauri::State<'_, SharedState>, args: Scrub) -> Result<(), String> {
    let mut s = lock(&state)?;
    let x = s.session.as_ref().ok_or("launch first")?;
    s.scrubbed = match args.tick {
        None => None,
        Some(t) => {
            let t = t.min(x.recorder.last_tick());
            Some((t, Box::new(x.replay_to(t))))
        }
    };
    Ok(())
}

fn series_of(name: &str) -> Option<Series> {
    Some(match name {
        "altitude" => Series::Altitude,
        "speed" => Series::Speed,
        "vertical_speed" => Series::VerticalSpeed,
        "dynamic_pressure" => Series::DynamicPressure,
        "angle_of_attack" => Series::AngleOfAttack,
        "g_load" => Series::GLoad,
        "mass" => Series::Mass,
        "thrust" => Series::Thrust,
        "drag" => Series::Drag,
        "load" => Series::Load,
        _ => return None,
    })
}

#[tauri::command]
fn series(state: tauri::State<'_, SharedState>, args: SeriesArgs) -> Result<SeriesData, String> {
    let s = lock(&state)?;
    let x = s.session.as_ref().ok_or("launch first")?;
    let which = series_of(&args.series).ok_or("no such graph")?;
    let points = x
        .recorder
        .series(which, args.points.clamp(2, 2000) as usize)
        .into_iter()
        .map(|(t, v)| [t, v])
        .collect();
    Ok(SeriesData {
        series: args.series,
        points,
    })
}

/// Advances the session one frame every 1/60 s of wall time and sends the
/// summary 20 times a second.
fn sim_loop(app: tauri::AppHandle, state: SharedState) -> Result<(), String> {
    let frame = Duration::from_secs_f64(sandbox_core::STEP_SECONDS);
    let summary_every = Duration::from_secs(1) / ipc::SUMMARY_HZ;
    let mut next_frame = Instant::now();
    let mut next_summary = Instant::now();
    loop {
        let now = Instant::now();
        if now >= next_frame {
            // Catch up at most a few frames after a stall.
            let mut due = 0;
            while next_frame <= now && due < 4 {
                next_frame += frame;
                due += 1;
            }
            if next_frame <= now {
                next_frame = now + frame;
            }
            let mut s = lock(&state)?;
            if s.screen == Screen::Lab {
                if let Some(l) = s.lab.as_mut() {
                    l.frames(due);
                }
                continue;
            }
            if s.screen == Screen::Vehicles {
                s.hangar.frames(due);
                continue;
            }
            let paused = s.paused || s.scrubbed.is_some() || s.class.replay.is_some();
            let manual = s.manual;
            let mut stepped = false;
            let mut staged = false;
            let sh = &mut *s;
            if let Some(x) = sh.session.as_mut()
                && !paused
                && matches!(x.flight.status, Status::OnPad | Status::Flying)
            {
                let stage_before = x.flight.next_stage;
                for _ in 0..due {
                    let input = play::program_input(&mut sh.play, x).unwrap_or(manual);
                    x.frame(input);
                    if let Some(t) = sh.class.tracker.as_mut() {
                        t.step(&x.flight);
                    }
                }
                stepped = true;
                staged = x.flight.next_stage != stage_before && x.flight.tick.0 > 120;
            }
            if stepped {
                // Staging is a single press.
                s.manual.stage = false;
                play::after_frame(&mut s, staged);
            }
        }
        if Instant::now() >= next_summary {
            next_summary += summary_every;
            let mut s = lock(&state)?;
            if !s.play.unlocks.is_empty() {
                let u = std::mem::take(&mut s.play.unlocks);
                let _ = app.emit("unlocked", u);
            }
            if s.screen == Screen::Lab {
                if let Some(l) = s.lab.as_ref() {
                    let summary = l.summary();
                    drop(s);
                    let _ = app.emit("lab", summary);
                }
                continue;
            }
            if s.screen == Screen::Vehicles {
                if let Some(v) = s.hangar.summary() {
                    if v.ended && !s.play.vehicle_counted {
                        s.play.vehicle_counted = true;
                        let o = v.outcome.to_lowercase();
                        for (word, event) in [
                            ("docked", "docked"),
                            ("bump", "bumped"),
                            ("arrived", "rover_arrived"),
                            ("tip", "rover_tipped"),
                            ("stall", "stalled"),
                        ] {
                            if o.contains(word) {
                                play::record(&mut s, event);
                            }
                        }
                    }
                    drop(s);
                    let _ = app.emit("vehicle", v);
                }
                continue;
            }
            if let Some(x) = s.session.as_ref() {
                let scrub = s.scrubbed.as_ref().map(|(t, _)| *t);
                let f = shown(&s).unwrap_or(&x.flight);
                let mut summary = game::summary(x, f, scrub);
                summary.replay = s.class.replay.is_some();
                if let (Some(t), Some(a)) = (&s.class.tracker, &s.class.active) {
                    summary.goal = Some(ipc::GoalLive {
                        met: t.met(),
                        text: classroom::goal_words(&a.mission.goal),
                    });
                }
                drop(s);
                let _ = app.emit("summary", summary);
            }
        }
        let wait = next_frame
            .min(next_summary)
            .saturating_duration_since(Instant::now());
        std::thread::sleep(wait.min(Duration::from_millis(4)));
    }
}

/// Writes the craft to the autosave slot every 5 seconds if it changed.
fn autosave_loop(app: tauri::AppHandle, state: SharedState) -> Result<(), String> {
    let mut saver = Autosaver::default();
    let mut flight_saved: Option<(Instant, u64)> = None;
    loop {
        std::thread::sleep(Duration::from_millis(500));
        let (craft, ok, lib, snap) = {
            let s = lock(&state)?;
            let due = flight_saved.is_none_or(|(at, _)| at.elapsed() >= files::AUTOSAVE_EVERY);
            (
                s.design.craft.clone(),
                s.design.assembly.is_ok(),
                s.library.clone(),
                if due {
                    class_cmds::snapshot_of(&s)
                } else {
                    None
                },
            )
        };
        let Some(lib) = lib else { return Ok(()) };
        // The flight in progress, so a crash or power cut can be resumed.
        match snap {
            Some(snap) if flight_saved.is_none_or(|(_, t)| t != snap.end_tick) => {
                let tick = snap.end_tick;
                match classroom::save_snapshot(&lib, &snap) {
                    Ok(()) => flight_saved = Some((Instant::now(), tick)),
                    Err(e) => eprintln!("could not keep the flight: {e}"),
                }
            }
            Some(_) => {}
            None => {
                let s = lock(&state)?;
                let flying = s.session.is_some() && s.class.replay.is_none();
                let waiting = s.class.restorable.is_some();
                drop(s);
                if !flying && !waiting && flight_saved.take().is_some() {
                    classroom::clear_snapshot(&lib);
                }
            }
        }
        if !ok {
            continue;
        }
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

/// Every 30 seconds, hands in runs that waited for the school server, and
/// tells the panels when the queue changed.
fn queue_loop(app: &tauri::AppHandle, state: &SharedState) {
    loop {
        std::thread::sleep(Duration::from_secs(30));
        let Ok(s) = lock(state) else { return };
        let (lib, login, server) = (
            s.library.clone(),
            s.class.settings.login.clone(),
            s.class.settings.server.clone(),
        );
        drop(s);
        let (Some(lib), Some(login), Some(server)) = (lib, login, server) else {
            continue;
        };
        if classroom::queued(&lib).is_empty() {
            continue;
        }
        if classroom::flush(&lib, &login.token, &server) > 0
            && let Ok(s) = lock(state)
        {
            let _ = app.emit("class_changed", class_cmds::state_of(&s));
        }
    }
}

/// The scene for this frame, from the shared state.
fn frame_scene(s: &Shared) -> Scene {
    let altitude = shown(s).map_or(0.0, |f| f.readout.altitude_m);
    let sun = worlds::sun_elevation_deg(s.sky.hour, s.sky.declination_deg, altitude);
    let parts = &s.design.parts;
    let all = vec![true; parts.len()];
    let none = vec![false; parts.len()];
    let Some(f) = shown(s) else {
        // The builder: the craft assembling on the pad.
        let t = if s.class.settings.access.reduced_motion {
            1.0
        } else {
            (s.design_at.elapsed().as_secs_f32() / BUILD_SECONDS).min(1.0)
        };
        let start = s
            .design
            .assembly
            .as_ref()
            .ok()
            .map(|a| Flight::new(a.vehicle.clone(), 0));
        let pose = start.as_ref().map_or(
            scenes::Pose {
                position_m: [0.0, scenes::EARTH_RADIUS_M],
                angle_rad: core::f64::consts::FRAC_PI_2,
                com_y_m: 0.0,
            },
            game::pose,
        );
        let v = FlightView {
            parts,
            attached: &all,
            burning: &none,
            pose,
            throttle: 0.0,
            ambient: 1.0,
            pieces: &[],
            broken: None,
            selected: s.selected,
            arrows: None,
            overlay: None,
            building: (t < 1.0).then_some(t),
        };
        let cam = chase_camera(&pose, s.view.yaw_deg, s.view.pitch_deg, s.view.distance_m);
        return scenes::flight_scene(&v, cam, sun);
    };
    if s.screen == Screen::Map
        && let Some(x) = s.session.as_ref()
    {
        let (lines, marks, reach) = game::map_items(x, f);
        return scenes::map_scene(&lines, &marks, reach, 1.0);
    }
    let pose = game::pose(f);
    let pieces = game::pieces(f);
    let burning: Vec<bool> = f
        .lit
        .iter()
        .zip(&f.attached)
        .map(|(l, a)| *l && *a && f.can_thrust())
        .collect();
    let overlay = match s.overlay {
        ipc::Overlay::Off => None,
        ipc::Overlay::Stress => Some(game::stress(f)),
        ipc::Overlay::Heat => Some(game::heat(f)),
    };
    let v = FlightView {
        parts,
        attached: &f.attached,
        burning: &burning,
        pose,
        throttle: f.readout.throttle,
        ambient: game::ambient(f),
        pieces: &pieces,
        broken: f.failure.map(|x| x.body),
        selected: s.selected,
        arrows: s.arrows.then(|| game::arrows(f)),
        overlay: overlay.as_deref(),
        building: None,
    };
    let cam = chase_camera(&pose, s.view.yaw_deg, s.view.pitch_deg, s.view.distance_m);
    scenes::flight_scene(&v, cam, sun)
}

/// Room the lab's panels take on the left and at the top, CSS pixels.
const LAB_LEFT: f64 = 380.0;
const LAB_TOP: f64 = 96.0;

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
    let bench = PixelRenderer::new(&device, format);
    bench.set_palette(&queue, &pixel::palette_of(&lab::materials()));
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

        // The lab draws its bench instead of the world.
        let (lab_view, room) = {
            let mut s = lock(&state)?;
            s.scale = scale;
            let v = if s.screen == Screen::Lab {
                s.lab.as_ref().map(|l| l.bench.view())
            } else {
                None
            };
            (v, s.room)
        };
        if let Some(v) = lab_view {
            let frame = match surface.get_current_texture() {
                wgpu::CurrentSurfaceTexture::Success(f)
                | wgpu::CurrentSurfaceTexture::Suboptimal(f) => f,
                _ => {
                    surface.configure(&device, config.as_ref().ok_or("no config")?);
                    continue;
                }
            };
            let view = frame.texture.create_view(&Default::default());
            // The bench fills the room right of the panel column and below
            // the toolbar, at a whole-number scale.
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            let px = |css: f64| (css * scale).round() as u32;
            let (at, room) = match room {
                // The panels said where the free room is.
                Some([x, y, w, h]) => (
                    (px(f64::from(x)), px(f64::from(y))),
                    (px(f64::from(w)).min(size.0), px(f64::from(h)).min(size.1)),
                ),
                None => {
                    let at = (px(LAB_LEFT), px(LAB_TOP));
                    let room = (
                        size.0.saturating_sub(at.0 + px(16.0)),
                        size.1.saturating_sub(at.1 + px(16.0)),
                    );
                    (at, room)
                }
            };
            let (k, offset) = pixel::fit(at, room);
            bench.draw(
                &device,
                &queue,
                &view,
                &v.cells,
                &lab::lights(&v),
                k,
                offset,
                sandbox_bench::species::AIR,
            );
            queue.present(frame);
            let info = FrameInfo {
                anchor: None,
                anchor_visible: false,
                selected: None,
                frame_ms: last.elapsed().as_secs_f64() * 1000.0,
                adapter: adapter_name.clone(),
            };
            last = Instant::now();
            let _ = window.emit("frame", info);
            if let Some(rest) = Duration::from_millis(4).checked_sub(frame_start.elapsed()) {
                std::thread::sleep(rest);
            }
            continue;
        }

        let (panels, options, selected, names, scene) = {
            let s = lock(&state)?;
            #[allow(clippy::cast_possible_truncation)]
            let px: Vec<Rect> = s
                .panels
                .iter()
                .map(|r| r.map(|v| v * scale as f32))
                .collect();
            let base = if s.low_detail {
                RenderOptions::low_detail()
            } else {
                RenderOptions::full()
            };
            let options = RenderOptions {
                blur: s.blur,
                ..base
            };
            let names: Vec<String> = s
                .design
                .assembly
                .as_ref()
                .map(|a| a.vehicle.bodies.iter().map(|b| b.name.clone()).collect())
                .unwrap_or_default();
            (px, options, s.selected, names, frame_scene(&s))
        };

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

        let anchor = selected.and_then(|i| scene.anchor(size, i));
        let info = FrameInfo {
            anchor: anchor.map(|((x, y), _)| [x / scale, y / scale]),
            anchor_visible: anchor.is_some_and(|(_, v)| v),
            selected: selected.and_then(|i| names.get(i).cloned()),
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
    let tables = Arc::new(Tables::builtin().expect("the built-in chemistry tables are valid"));
    let design = Design::template("kerosene_orbiter", &tables).expect("the templates assemble");
    let thumbs = thumbs::Thumbs::new(Arc::clone(&tables));
    let state: SharedState = Arc::new(Mutex::new(Shared {
        panels: Vec::new(),
        blur: true,
        low_detail: false,
        arrows: false,
        screen: Screen::Build,
        selected: None,
        view: View {
            yaw_deg: 30.0,
            pitch_deg: 12.0,
            distance_m: 70.0,
        },
        scene: None,
        scale: 1.0,
        tables,
        design,
        design_at: Instant::now(),
        library: None,
        session: None,
        manual: Input::default(),
        scrubbed: None,
        class: class_cmds::Class::default(),
        thumbs,
        lab: None,
        workshop: propellants::Workshop::open(None),
        hangar: hangar::Hangar::default(),
        overlay: ipc::Overlay::Off,
        free_laws: sandbox_core::flight::Laws::default(),
        sky: ipc::SkySettings {
            hour: 10.0,
            declination_deg: 0.0,
        },
        play: play::Play::default(),
        crew: None,
        paused: false,
        room: None,
    }));
    tauri::Builder::default()
        .manage(state.clone())
        .invoke_handler(tauri::generate_handler![
            sim_step_seconds,
            set_panels,
            set_blur,
            set_low_detail,
            set_arrows,
            set_paused,
            set_room,
            pick,
            set_view,
            list_crafts,
            save_craft,
            load_craft,
            builder,
            set_stack,
            use_template,
            launch,
            set_screen,
            lab_list,
            lab_open,
            lab_control,
            shelf,
            propellant_estimate,
            propellant_keep,
            substance_add,
            balance_equation,
            work_amounts,
            work_equilibrium,
            half_cells,
            work_cell,
            sat_run,
            vehicle_start,
            vehicle_control,
            vehicle_state,
            set_overlay,
            subassemblies,
            world_state,
            world_solar,
            world_compare,
            world_laws,
            world_sky,
            play::game_state,
            play::play_challenge,
            play::challenge_save,
            play::challenge_delete,
            play::career_start,
            play::career_accept,
            play::career_abandon,
            play::career_end,
            play::program_set,
            play::program_run,
            play::program_stop,
            play::unlocks,
            lessons::lessons_state,
            lessons::lesson_play,
            lessons::worksheet_export,
            lessons::notebook_get,
            lessons::notebook_save,
            lessons::notebook_export,
            lessons::report_export,
            lessons::gallery_list,
            lessons::gallery_share,
            lessons::gallery_load,
            lessons::teacher_controls,
            lessons::teacher_set_controls,
            lessons::teacher_gallery,
            lessons::gallery_hide,
            explore::explore,
            packs::pack_list,
            packs::pack_install,
            packs::pack_remove,
            packs::pack_open,
            packs::pack_add_challenges,
            packs::plugin_try,
            packs::library_state,
            packs::library_get,
            packs::library_share,
            packs::library_act,
            packs::collection_create,
            v2::base_presets,
            v2::base_run,
            crew::crew_list,
            crew::crew_create,
            crew::crew_join,
            crew::crew_step,
            crew::crew_command,
            crew::crew_leave,
            crew::agency_state,
            crew::agency_join,
            crew::review_submit,
            crew::review_sign,
            v2::planet_presets,
            v2::planet_report,
            v2::planet_fly,
            v2::roll_scenario,
            subassembly_save,
            subassembly_delete,
            controls,
            set_pilot,
            set_warp,
            plan_burn,
            circularise,
            clear_plan,
            scrub,
            series,
            class_cmds::settings,
            class_cmds::set_settings,
            class_cmds::class_state,
            class_cmds::join_class,
            class_cmds::refresh_missions,
            class_cmds::import_pack,
            class_cmds::start_mission,
            class_cmds::leave_mission,
            class_cmds::hand_in,
            class_cmds::resume_flight,
            class_cmds::discard_flight,
            class_cmds::teacher_connect,
            class_cmds::create_class,
            class_cmds::check_mission,
            class_cmds::save_mission,
            class_cmds::assign,
            class_cmds::class_assignments,
            class_cmds::dashboard,
            class_cmds::thumbnail,
            class_cmds::view_run,
            class_cmds::export_csv,
            class_cmds::export_pack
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
                Ok(lib) => {
                    let mut s = lock(&state)?;
                    s.class.settings = classroom::Settings::load(&lib);
                    s.class.restorable = classroom::load_snapshot(&lib);
                    s.workshop = propellants::Workshop::open(lib.dir("lab").ok().as_deref());
                    s.play = play::Play::load(&lib);
                    s.library = Some(lib);
                }
                Err(e) => eprintln!("the craft folder is not available: {e}"),
            }
            let window = app.get_webview_window("main").ok_or("no main window")?;
            let (s1, s2, s3, s4) = (state.clone(), state.clone(), state.clone(), state);
            let (h1, h2, h4) = (
                app.handle().clone(),
                app.handle().clone(),
                app.handle().clone(),
            );
            std::thread::spawn(move || queue_loop(&h4, &s4));
            std::thread::spawn(move || {
                if let Err(e) = sim_loop(h1, s1) {
                    eprintln!("simulation stopped: {e}");
                }
            });
            std::thread::spawn(move || {
                if let Err(e) = autosave_loop(h2, s2) {
                    eprintln!("autosave stopped: {e}");
                }
            });
            std::thread::spawn(move || {
                if let Err(e) = render_loop(window.clone(), s3) {
                    eprintln!("world renderer stopped: {e}");
                    let _ = window.emit("renderer_error", e);
                }
            });
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running the sandbox");
}
