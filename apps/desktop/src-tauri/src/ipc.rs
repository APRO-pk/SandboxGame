//! Everything that crosses between the native app and the panels. The
//! TypeScript side is generated from these types (`ui/src/generated/ipc.ts`),
//! and a test fails when the file is out of date, so the two sides cannot
//! drift apart. Run `UPDATE_TS=1 cargo test -p sandbox-desktop` to refresh it.

use serde::{Deserialize, Serialize};
#[cfg(test)]
use ts_rs::TS;

/// How often the flight summary is sent: often enough for gauges, far less
/// than the frame rate.
pub const SUMMARY_HZ: u32 = 20;

/// Sent every frame: only what has to follow the camera.
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct FrameInfo {
    /// The selected part's centre on screen in CSS pixels.
    pub anchor: Option<[f64; 2]>,
    /// False when another part is in front of the selected one.
    pub anchor_visible: bool,
    pub selected: Option<String>,
    pub frame_ms: f64,
    pub adapter: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    Building,
    Ready,
    Flying,
    /// Flying with a low point above 140 km.
    Orbit,
    Landed,
    Crashed,
    BrokeUp,
    Failed,
}

/// The part that broke and why: the load against its limit.
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct FailureInfo {
    pub part: String,
    pub body: u32,
    /// compression, tension or bending.
    pub kind: String,
    pub load: f64,
    pub limit: f64,
    /// Load over limit, all loads together; above 1 it broke.
    pub share: f64,
    #[cfg_attr(test, ts(type = "number"))]
    pub tick: u64,
}

/// A planned burn and the orbit it leads to.
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct PlanInfo {
    /// Seconds until the burn's middle.
    pub in_s: f64,
    pub prograde_m_s: f64,
    pub radial_m_s: f64,
    pub low_km: Option<f64>,
    pub high_km: Option<f64>,
    pub burn_s: Option<f64>,
}

/// Sent [`SUMMARY_HZ`] times a second while a craft is on the pad or flying.
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct Summary {
    pub phase: Phase,
    #[cfg_attr(test, ts(type = "number"))]
    pub tick: u64,
    /// The latest recorded tick: the scrubber's end.
    #[cfg_attr(test, ts(type = "number"))]
    pub last_tick: u64,
    pub scrubbing: bool,
    pub altitude_m: f64,
    pub speed_m_s: f64,
    pub vertical_speed_m_s: f64,
    pub mach: f64,
    pub dynamic_pressure_pa: f64,
    pub g_load: f64,
    pub throttle: f64,
    pub angle_of_attack_deg: f64,
    /// The most loaded part's share of its limit.
    pub worst_load: f64,
    /// Low and high points of the orbit in km, once there is one.
    pub apsides_km: Option<[f64; 2]>,
    pub warp: u32,
    pub on_rails: bool,
    /// manual, to_orbit or plan.
    pub pilot: String,
    pub stage: u32,
    pub stages_left: u32,
    pub delta_v_left_m_s: f64,
    pub failure: Option<FailureInfo>,
    pub plan: Option<PlanInfo>,
    /// The mission's goal as the flight stands, when flying a mission.
    pub goal: Option<GoalLive>,
    /// True while a teacher watches a handed-in run: the flight is paused
    /// and only the scrubber moves it.
    pub replay: bool,
}

/// The mission goal, live.
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct GoalLive {
    pub met: bool,
    /// The goal in words, such as "orbit at 300 ± 20 km".
    pub text: String,
}

/// A starter-kit part in the builder's list.
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct KitEntry {
    pub id: String,
    pub name: String,
    pub about: String,
    pub height_m: f64,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct TemplateEntry {
    pub id: String,
    pub name: String,
    pub about: String,
}

/// One row of the stack, bottom first.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct StackRow {
    pub id: String,
    /// Filled in by the app; ignored when sent.
    #[serde(default)]
    pub name: String,
    pub material: String,
    pub propellant: Option<String>,
    pub fill: f64,
    pub fins: u8,
    #[serde(default)]
    pub is_tank: bool,
    #[serde(default)]
    pub is_engine: bool,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct StageInfo {
    pub delta_v_m_s: f64,
    pub sea_level_m_s: f64,
    pub thrust_to_weight: f64,
    pub burn_s: f64,
}

/// The builder's live figures.
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct CraftStats {
    pub mass_kg: f64,
    /// Centre of mass and centre of pressure above the bottom, m.
    pub com_m: f64,
    pub cop_m: f64,
    pub height_m: f64,
    /// How far the centre of pressure sits behind the centre of mass, in
    /// body diameters; below 1 the craft may tumble.
    pub stability_calibers: f64,
    pub delta_v_m_s: f64,
    pub stages: Vec<StageInfo>,
    pub cost: f64,
    pub parts: u32,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct BuilderState {
    pub name: String,
    pub kit: Vec<KitEntry>,
    pub templates: Vec<TemplateEntry>,
    pub materials: Vec<String>,
    /// Built-in pairs, then the lab's propellants.
    pub propellants: Vec<String>,
    pub lab_propellants: Vec<LabPropellantInfo>,
    pub stack: Vec<StackRow>,
    pub stats: Option<CraftStats>,
    /// Why the stack does not make a craft.
    pub error: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct SetStack {
    pub name: String,
    pub rows: Vec<StackRow>,
}

#[derive(Clone, Debug, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct Id {
    pub id: String,
}

/// The player's hands on the craft.
#[derive(Clone, Copy, Debug, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct Controls {
    /// 0 to 1.
    pub throttle: f64,
    /// Tilt from straight up towards east, degrees.
    pub pitch_deg: f64,
    /// Fire the next stage once.
    pub stage: bool,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct Level {
    pub level: u32,
}

/// A burn at the next high or low point.
#[derive(Clone, Copy, Debug, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct BurnAt {
    pub at_high: bool,
    pub prograde_m_s: f64,
    pub radial_m_s: f64,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct Scrub {
    /// The tick to show, or null to go back to the live flight.
    #[cfg_attr(test, ts(type = "number | null"))]
    pub tick: Option<u64>,
}

#[derive(Clone, Debug, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct SeriesArgs {
    /// altitude, speed, vertical_speed, dynamic_pressure, angle_of_attack,
    /// g_load, mass, thrust, drag or load.
    pub series: String,
    pub points: u32,
}

/// One graph: (seconds, value) pairs.
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct SeriesData {
    pub series: String,
    pub points: Vec<[f64; 2]>,
}

/// What the main view shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "snake_case")]
pub enum Screen {
    Build,
    Flight,
    Map,
    Lab,
    Vehicles,
    Worlds,
    Game,
    Lessons,
    Explore,
}

/// The laws for free play and the rules workbench.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
#[cfg_attr(test, derive(TS))]
pub struct LawsView {
    pub gravity_scale: f64,
    pub air_density_scale: f64,
    /// Ground wind from the west, m/s (negative from the east).
    pub wind_m_s: f64,
}

/// One flight of a comparison.
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct CompareTrace {
    pub laws: LawsView,
    /// (downrange km, altitude km), once a second.
    pub points: Vec<[f64; 2]>,
    pub phase: Phase,
    pub outcome: String,
    pub seconds: f64,
    pub max_altitude_km: f64,
    pub max_q_kpa: f64,
    pub speed_m_s: f64,
}

/// The same craft flown under real Earth (the ghost) and the chosen laws.
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct CompareResult {
    pub real: CompareTrace,
    pub yours: CompareTrace,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct SolarAsk {
    pub year: i32,
    pub month: u32,
    pub day: u32,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct PlanetView {
    pub id: String,
    pub name: String,
    /// Position in the ecliptic plane, AU.
    pub at_au: [f64; 2],
    pub orbit_au: f64,
    pub eccentricity: f64,
    pub from_sun_au: f64,
    pub from_earth_au: f64,
    pub light_minutes: f64,
    pub radius_km: f64,
    pub gravity_m_s2: f64,
    pub escape_km_s: f64,
    pub year_days: f64,
    pub day_h: f64,
    pub mean_temp_c: f64,
    pub moons: u32,
    /// A Hohmann transfer from Earth: the trip and the two burns together.
    pub transfer_days: f64,
    pub transfer_dv_km_s: f64,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct SolarView {
    pub days_since_j2000: f64,
    pub sun_radius_km: f64,
    pub au_km: f64,
    pub planets: Vec<PlanetView>,
}

/// The time of day and season at the launch site.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
#[cfg_attr(test, derive(TS))]
pub struct SkySettings {
    /// Local solar time, 0 to 24.
    pub hour: f64,
    /// The Sun's declination: +23.4 in June, 0 in March and September,
    /// -23.4 in December.
    pub declination_deg: f64,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct SkyView {
    pub settings: SkySettings,
    pub sun_elevation_deg: f64,
    pub sunrise_h: f64,
    pub sunset_h: f64,
    /// (hour, elevation) across the day.
    pub path: Vec<[f64; 2]>,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct WorldState {
    pub laws: LawsView,
    pub sky: SkyView,
}

/// A saved group of stack rows (a subassembly), bottom first.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct Subassembly {
    pub name: String,
    pub rows: Vec<StackRow>,
}

/// What the flight view colours its parts by.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "lowercase")]
pub enum Overlay {
    #[default]
    Off,
    Stress,
    Heat,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct SetOverlay {
    pub overlay: Overlay,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct SetScreen {
    pub screen: Screen,
}

/// A satellite to work out: its power and heat design and its orbit.
#[derive(Clone, Debug, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct SatAsk {
    pub panel_m2: f64,
    pub cell_efficiency: f64,
    pub battery_wh: f64,
    pub load_w: f64,
    pub radiator_m2: f64,
    pub absorptivity: f64,
    pub emissivity: f64,
    pub mass_kg: f64,
    pub altitude_km: f64,
    /// How far the orbit is tipped out of the Sun's direction.
    pub beta_deg: f64,
    pub orbits: u32,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct SatSample {
    pub t_min: f64,
    pub sunlit: bool,
    pub charge_pct: f64,
    pub temperature_c: f64,
    pub solar_w: f64,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct SatReport {
    pub period_min: f64,
    pub eclipse_pct: f64,
    pub min_charge_pct: f64,
    pub min_temperature_c: f64,
    pub max_temperature_c: f64,
    pub mean_solar_w: f64,
    pub load_w: f64,
    /// The radiator that would hold the satellite near 20 °C.
    pub radiator_suggest_m2: f64,
    pub troubles: Vec<String>,
    pub samples: Vec<SatSample>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "lowercase")]
pub enum VehicleKind {
    #[default]
    Docking,
    Aircraft,
    Rover,
}

/// Starts a live vehicle on the Vehicles screen.
#[derive(Clone, Debug, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct VehicleStart {
    pub kind: VehicleKind,
    /// Docking: behind, below or drifting. Aircraft: runway or cruise.
    pub scenario: String,
    /// Aircraft: trainer or airliner.
    pub design: String,
    /// Rover: earth, moon or mars.
    pub world: String,
    /// Rover: rock, regolith or sand.
    pub surface: String,
    pub slope_deg: f64,
    #[serde(default)]
    #[cfg_attr(test, ts(optional))]
    pub rover_torque_nm: Option<f64>,
    #[serde(default)]
    #[cfg_attr(test, ts(optional))]
    pub rover_com_height_m: Option<f64>,
}

/// The player's controls for the live vehicle.
#[derive(Clone, Copy, Debug, Default, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct VehicleControl {
    pub autopilot: bool,
    /// Steps per frame, 1 to 16.
    pub warp: u32,
    /// Docking thrusters, each -1 to 1: x up, y along the orbit, z sideways.
    pub thrust: [f64; 3],
    pub throttle: f64,
    pub stick: f64,
    pub brake: bool,
    pub drive: f64,
    pub hold_altitude_m: f64,
    pub hold_speed_m_s: f64,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct DockView {
    pub pos: [f64; 3],
    pub vel: [f64; 3],
    pub distance_m: f64,
    pub closing_m_s: f64,
    pub lateral_m_s: f64,
    pub spent_m_s: f64,
    pub soft_closing_m_s: f64,
    pub soft_lateral_m_s: f64,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct AirView {
    pub x_m: f64,
    pub altitude_m: f64,
    pub speed_m_s: f64,
    pub pitch_deg: f64,
    pub alpha_deg: f64,
    pub stall_alpha_deg: f64,
    pub vertical_speed_m_s: f64,
    pub fuel_kg: f64,
    pub fuel_full_kg: f64,
    pub thrust_n: f64,
    pub lift_n: f64,
    pub drag_n: f64,
    pub weight_n: f64,
    pub stall_speed_m_s: f64,
    pub stall_warning: bool,
    pub stalled: bool,
    pub on_ground: bool,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct RoverView {
    pub x_m: f64,
    pub height_m: f64,
    pub speed_m_s: f64,
    pub slope_deg: f64,
    pub tip_slope_deg: f64,
    pub battery_pct: f64,
    pub slipping: bool,
    pub length_m: f64,
    pub world: String,
    pub surface: String,
    pub gravity_m_s2: f64,
    pub friction: f64,
}

/// The live vehicle, sent 20 times a second on the "vehicle" event.
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct VehicleSummary {
    pub kind: VehicleKind,
    pub t_s: f64,
    pub outcome: String,
    pub ended: bool,
    pub failed: bool,
    pub hash: String,
    /// Recent positions: docking (along the orbit, up), aircraft (distance,
    /// height), rover (distance, height).
    pub trail: Vec<[f64; 2]>,
    pub dock: Option<DockView>,
    pub air: Option<AirView>,
    pub rover: Option<RoverView>,
    /// The rover's hill, as (distance, height) points.
    pub profile: Vec<[f64; 2]>,
}

/// An experiment the lab offers.
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct LabExperiment {
    pub id: String,
    pub title: String,
    /// Which level it suits: 1 observe, 2 calculate, 3 model.
    pub level: u8,
    pub question: String,
}

#[derive(Clone, Debug, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct LabOpen {
    pub id: String,
}

/// Changes to the open experiment; anything left out stays as it is.
#[derive(Clone, Debug, Default, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct LabControl {
    #[serde(default)]
    #[cfg_attr(test, ts(optional))]
    pub running: Option<bool>,
    /// 1, 4 or 16 times.
    #[serde(default)]
    #[cfg_attr(test, ts(optional))]
    pub speed: Option<u32>,
    /// The electrodes.
    #[serde(default)]
    #[cfg_attr(test, ts(optional))]
    pub power: Option<bool>,
    /// The gas taps of the burners.
    #[serde(default)]
    #[cfg_attr(test, ts(optional))]
    pub tap: Option<bool>,
    /// Starts the experiment again.
    #[serde(default)]
    #[cfg_attr(test, ts(optional))]
    pub reset: Option<bool>,
}

/// One instrument reading.
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct LabReading {
    pub label: String,
    pub value: f64,
    pub unit: String,
    /// Decimal places to show.
    pub digits: u8,
}

/// A reaction that has happened on the bench.
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct LabReaction {
    pub name: String,
    pub equation: String,
    /// How many times it ran (one packet of its first reactant each).
    #[cfg_attr(test, ts(type = "number"))]
    pub runs: u64,
    pub mol: f64,
    /// Heat for all the runs, kJ (negative: given out).
    pub heat_kj: f64,
}

/// Sent [`SUMMARY_HZ`] times a second while the lab is open.
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct LabSummary {
    pub id: String,
    pub title: String,
    pub question: String,
    pub level: u8,
    pub time_s: f64,
    pub running: bool,
    pub speed: u32,
    /// The electrodes, for experiments that have them.
    pub power: Option<bool>,
    /// The burners' gas, for experiments that have it.
    pub tap: Option<bool>,
    pub readings: Vec<LabReading>,
    pub reactions: Vec<LabReaction>,
    /// The working for each reaction: moles, heat and gas.
    pub working: Vec<String>,
}

/// One substance on a lab shelf.
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct ShelfSubstance {
    pub id: String,
    pub name: String,
    pub formula: String,
    /// `s`, `l` or `g`.
    pub state: String,
    pub dhf_kj_mol: f64,
    pub density_kg_m3: f64,
    pub molar_mass: f64,
    /// From a reference table, not approximate or the player's.
    pub measured: bool,
    /// Added by the player in the substance editor.
    pub own: bool,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct Shelf {
    pub fuels: Vec<ShelfSubstance>,
    pub oxidisers: Vec<ShelfSubstance>,
}

/// A fuel and oxidiser for the test stand; no mixture ratio starts at a
/// usual one.
#[derive(Clone, Debug, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct PropellantAsk {
    pub fuel: String,
    pub oxidiser: String,
    #[serde(default)]
    #[cfg_attr(test, ts(optional))]
    pub mixture_ratio: Option<f64>,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct ExhaustShare {
    pub formula: String,
    /// Fraction of the exhaust's moles.
    pub share: f64,
}

/// What the full tables say for the same mix, where the game has them.
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct StandCompare {
    pub pair: String,
    pub name: String,
    pub flame_k: f64,
    pub isp_vacuum_s: f64,
    pub isp_sea_level_s: f64,
}

/// The test stand's estimate for a mix.
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct PropellantReport {
    pub fuel: String,
    pub oxidiser: String,
    pub stoichiometric_ratio: f64,
    pub mixture_ratio: f64,
    pub min_ratio: f64,
    pub max_ratio: f64,
    pub flame_k: f64,
    /// Mean molar mass of the exhaust, g/mol.
    pub molar_mass: f64,
    pub isp_vacuum_s: f64,
    pub isp_sea_level_s: f64,
    pub exhaust: Vec<ExhaustShare>,
    pub working: Vec<String>,
    pub stand: Option<StandCompare>,
    /// Both substances' numbers come from reference tables.
    pub measured: bool,
}

#[derive(Clone, Debug, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct PropellantSave {
    pub fuel: String,
    pub oxidiser: String,
    pub mixture_ratio: f64,
    pub name: String,
}

/// A substance the player adds in the substance editor.
#[derive(Clone, Debug, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct SubstanceNew {
    pub name: String,
    pub formula: String,
    /// `s`, `l` or `g`.
    pub state: String,
    pub dhf_kj_mol: f64,
    pub density_kg_m3: f64,
    /// `fuel` or `oxidiser`.
    pub role: String,
}

/// A propellant kept from the lab, as the builder lists it.
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct LabPropellantInfo {
    pub id: String,
    pub name: String,
    pub fuel: String,
    pub oxidiser: String,
    pub mixture_ratio: f64,
}

/// An equation to read, and whether to balance it.
#[derive(Clone, Debug, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct BalanceAsk {
    pub equation: String,
    #[serde(default)]
    #[cfg_attr(test, ts(optional))]
    pub fix: Option<bool>,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct BalanceResult {
    pub text: String,
    pub balanced: bool,
    /// Which elements are out, in words.
    pub imbalance: Vec<String>,
    pub reactants: Vec<String>,
    pub products: Vec<String>,
}

/// Masses of each reactant (g), in the equation's order.
#[derive(Clone, Debug, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct AmountsAsk {
    pub equation: String,
    pub grams: Vec<f64>,
    /// Mass of the first product measured, g, for the yield.
    #[serde(default)]
    #[cfg_attr(test, ts(optional))]
    pub actual_g: Option<f64>,
    #[serde(default)]
    #[cfg_attr(test, ts(optional))]
    pub temperature_k: Option<f64>,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct AmountLine {
    pub formula: String,
    pub mol: f64,
    pub grams: f64,
    pub litres: Option<f64>,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct AmountsResult {
    pub equation: String,
    pub limiting: String,
    pub extent_mol: f64,
    pub used: Vec<AmountLine>,
    pub left_over: Vec<AmountLine>,
    pub made: Vec<AmountLine>,
    pub heat_kj: Option<f64>,
    pub yield_fraction: Option<f64>,
    pub working: Vec<String>,
}

/// A gas reaction's starting moles (reactants then products).
#[derive(Clone, Debug, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct EquilibriumAsk {
    pub equation: String,
    pub initial: Vec<f64>,
    pub temperature_k: f64,
    pub pressure_pa: f64,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct EquilibriumResult {
    pub equation: String,
    /// Reactants then products.
    pub names: Vec<String>,
    pub dh_kj: f64,
    pub ds_j_k: f64,
    pub dg_kj: f64,
    pub ln_k: f64,
    pub extent_mol: f64,
    pub moles: Vec<f64>,
    pub mole_fractions: Vec<f64>,
    /// Which way it moves 100 K hotter, in words.
    pub hotter: String,
    pub working: Vec<String>,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct HalfCellInfo {
    pub id: String,
    pub reaction: String,
    pub e0_v: f64,
}

#[derive(Clone, Debug, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct CellAsk {
    pub a: String,
    pub b: String,
    /// The reaction quotient: 1 at standard concentrations.
    pub q: f64,
    pub temperature_k: f64,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct CellResult {
    pub cathode: String,
    pub anode: String,
    pub electrons: u32,
    pub e0_v: f64,
    pub e_v: f64,
    pub dg_kj: f64,
    pub working: Vec<String>,
}

/// The selected part, for the inspector.
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct PartInfo {
    pub index: u32,
    pub name: String,
    pub material: String,
    pub mass_kg: f64,
    pub propellant_kg: f64,
    pub attached: bool,
    /// Strength along the axis, N, and in bending, N·m.
    pub axial_strength_n: f64,
    pub bend_strength_nm: f64,
}

#[derive(Clone, Debug, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct SetPanels {
    /// x, y, width, height in CSS pixels.
    pub rects: Vec<[f32; 4]>,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct Toggle {
    pub on: bool,
}

/// The part of the window no panel covers, where the lab bench is drawn.
#[derive(Clone, Copy, Debug, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct SetRoom {
    /// x, y, width, height in CSS pixels.
    pub rect: [f32; 4],
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

/// The camera orbiting the rocket.
#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct View {
    pub yaw_deg: f64,
    pub pitch_deg: f64,
    pub distance_m: f64,
}

#[derive(Clone, Debug, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct CraftName {
    pub name: String,
}

/// A craft as the library shows it.
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct CraftInfo {
    pub name: String,
    pub parts: u32,
    /// The design hash in hex, to spot identical designs.
    pub hash: String,
}

// ---- Classroom -----------------------------------------------------------

/// Settings a student or teacher can change for comfort and access.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct AccessSettings {
    /// Text size as a multiple of the normal size, 0.8 to 1.6.
    pub text_scale: f64,
    /// Skips the build animation and smooth camera moves.
    pub reduced_motion: bool,
    /// Shows a caption for each sound the game would make.
    pub captions: bool,
    /// Whether the app may look for updates. Off unless a school turns it on.
    pub updates: bool,
}

impl Default for AccessSettings {
    fn default() -> Self {
        AccessSettings {
            text_scale: 1.0,
            reduced_motion: false,
            captions: false,
            updates: false,
        }
    }
}

/// A mission as the student's mission list shows it.
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct MissionCard {
    /// The assignment's id on the school server.
    #[cfg_attr(test, ts(type = "number"))]
    pub id: i64,
    pub title: String,
    pub brief: String,
    /// The goal in words.
    pub goal: String,
    /// How it is marked, in words.
    pub judge: String,
    /// The build rules and laws, one per line, in words.
    pub rules: Vec<String>,
    pub deadline: Option<String>,
    pub hints: Vec<String>,
    pub autopilot: bool,
    /// `server` or `pack` (from a USB stick).
    pub source: String,
    /// Seed for the card's pixel art.
    pub art: u32,
}

/// The student's side of the class.
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct ClassState {
    pub server: Option<String>,
    pub student: Option<String>,
    pub class_name: Option<String>,
    pub missions: Vec<MissionCard>,
    /// Runs waiting to be handed in because the server could not be reached.
    pub queued: u32,
    pub active: Option<MissionCard>,
    /// A flight that was cut off (a crash or power cut) and can be resumed:
    /// its craft's name.
    pub restorable: Option<String>,
    pub settings: AccessSettings,
    pub controls: ClassControls,
}

#[derive(Clone, Debug, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct JoinArgs {
    pub server: String,
    pub code: String,
    pub name: String,
}

/// A file on this computer, such as a mission pack on a USB stick.
#[derive(Clone, Debug, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct PathArg {
    pub path: String,
}

/// An id on the school server: an assignment, a class or a run.
#[derive(Clone, Copy, Debug, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct ServerId {
    #[cfg_attr(test, ts(type = "number"))]
    pub id: i64,
}

/// What handing in did.
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct HandInResult {
    pub passed: bool,
    pub verified: bool,
    pub summary: String,
    pub score: Option<f64>,
    pub score_label: Option<String>,
    /// The school server has it and marked it the same way.
    pub sent: bool,
    /// The server could not be reached: the run waits on this computer and
    /// is sent when it can be.
    pub queued: bool,
}

#[derive(Clone, Debug, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct TeacherConnect {
    pub server: String,
    pub key: String,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct ClassRow {
    #[cfg_attr(test, ts(type = "number"))]
    pub id: i64,
    pub name: String,
    pub code: String,
    pub students: u32,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct MissionRow {
    #[cfg_attr(test, ts(type = "number"))]
    pub id: i64,
    pub title: String,
    pub form: MissionForm,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct TeacherState {
    pub server: String,
    pub classes: Vec<ClassRow>,
    pub missions: Vec<MissionRow>,
}

#[derive(Clone, Debug, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct NameArg {
    pub name: String,
}

/// The mission builder's form: every slot of a mission in the units a
/// teacher thinks in.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct MissionForm {
    pub title: String,
    pub brief: String,
    /// reach_altitude, reach_speed, reach_orbit or carry_payload.
    pub goal: String,
    pub altitude_km: f64,
    pub tolerance_km: f64,
    pub speed_m_s: f64,
    pub payload_kg: f64,
    /// pass_fail, least_mass, fewest_parts or within_time.
    pub judge: String,
    pub seconds: f64,
    /// Starter-kit part ids; empty allows every part.
    pub allowed_parts: Vec<String>,
    /// Propellant pair ids; empty allows every pair.
    pub allowed_propellants: Vec<String>,
    pub mass_limit_t: Option<f64>,
    pub budget: Option<f64>,
    /// Multiples of Earth's real gravity and air.
    pub gravity: f64,
    pub air: f64,
    pub deadline: Option<String>,
    pub hints: Vec<String>,
    pub autopilot: bool,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct CheckResult {
    pub reachable: bool,
    pub note: String,
    /// The build that did it, or came closest, bottom to top.
    pub example: Vec<String>,
    pub tried: u32,
    pub flown: u32,
}

#[derive(Clone, Debug, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct SaveMission {
    pub form: MissionForm,
    /// Assign it to this class straight away.
    #[cfg_attr(test, ts(type = "number | null"))]
    pub class_id: Option<i64>,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct Saved {
    #[cfg_attr(test, ts(type = "number"))]
    pub mission_id: i64,
    #[cfg_attr(test, ts(type = "number | null"))]
    pub assignment_id: Option<i64>,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct AssignArgs {
    #[cfg_attr(test, ts(type = "number"))]
    pub class_id: i64,
    #[cfg_attr(test, ts(type = "number"))]
    pub mission_id: i64,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct AssignmentRow {
    #[cfg_attr(test, ts(type = "number"))]
    pub id: i64,
    pub title: String,
    pub goal: String,
    pub deadline: Option<String>,
}

/// One student's line on the dashboard.
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct DashRow {
    pub student: String,
    pub attempts: u32,
    pub passed: bool,
    pub best: Option<f64>,
    /// The run to open: the best pass, or the latest.
    #[cfg_attr(test, ts(type = "number | null"))]
    pub run: Option<i64>,
    pub unverified: u32,
    pub stuck: bool,
    pub last: String,
    pub summary: String,
    /// The design's hash: rows with the same one built the same rocket.
    pub design: String,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct Count {
    pub name: String,
    pub count: u32,
}

/// The range of designs in the class.
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct SpreadInfo {
    pub designs: u32,
    pub distinct: u32,
    /// Lowest, middle and highest.
    pub mass_t: Option<[f64; 3]>,
    pub parts: Option<[f64; 3]>,
    pub stages: Vec<Count>,
    pub propellants: Vec<Count>,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct Dashboard {
    #[cfg_attr(test, ts(type = "number"))]
    pub assignment: i64,
    pub title: String,
    pub goal: String,
    pub deadline: Option<String>,
    pub students: u32,
    pub passed: u32,
    pub stuck: u32,
    pub rows: Vec<DashRow>,
    pub not_started: Vec<String>,
    pub spread: SpreadInfo,
    pub score_label: Option<String>,
}

/// A design's picture: a PNG as a data URL, keyed by the design's hash.
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct Thumb {
    pub design: String,
    pub png: String,
}

/// A file the app wrote, for the teacher to find or copy to a USB stick.
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct Written {
    pub path: String,
}

/// A run opened for the teacher.
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct ReplayInfo {
    pub student: String,
    pub title: String,
    pub summary: String,
    pub verified: bool,
    pub passed: bool,
}

/// Every command, its argument (sent as `{ args }`) and its result. The
/// handler list in `lib.rs` must match; a test checks the names.
#[cfg_attr(not(test), allow(dead_code))]
/// A codex page or badge just unlocked.
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct Unlock {
    /// page or badge.
    pub kind: String,
    pub title: String,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct IdeaView {
    pub id: String,
    pub title: String,
    pub topic: String,
    pub level: u8,
    pub brief: String,
    /// The idea in the goal editor's form, ready to change.
    pub form: MissionForm,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct ChallengeRow {
    pub name: String,
    pub form: MissionForm,
}

#[derive(Clone, Debug, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct SaveChallenge {
    pub name: String,
    pub form: MissionForm,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct ContractView {
    pub idea: String,
    pub title: String,
    pub level: u8,
    pub brief: String,
    /// The reward, written out in credits.
    pub reward: String,
    pub reputation: u32,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct CareerView {
    pub agency: String,
    /// Funds, written out in credits.
    pub funds: String,
    pub reputation: u32,
    pub level: u8,
    pub launches: u32,
    pub completed: u32,
    pub active: Option<ContractView>,
    pub offers: Vec<ContractView>,
    /// Too little money left to launch anything.
    pub bankrupt: bool,
    /// What the career last did, in words.
    pub last: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct PageView {
    pub id: String,
    pub title: String,
    pub topic: String,
    /// Empty while the page is locked.
    pub body: String,
    pub formula: String,
    pub unlocked: bool,
    /// How to unlock it, in words.
    pub how: String,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct BadgeView {
    pub id: String,
    pub title: String,
    pub description: String,
    pub progress: u32,
    pub times: u32,
    pub earned: bool,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct CodexView {
    pub pages: Vec<PageView>,
    pub badges: Vec<BadgeView>,
}

/// One block in the program editor. `a` to `d` are the block's numbers in
/// order: throttle %, pitch degrees, wait seconds, or for
/// pitch_over_height from km, to km, from degrees, to degrees.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct ProgramBlock {
    /// throttle, pitch, pitch_over_height, stage, wait, wait_until or end.
    pub kind: String,
    pub a: f64,
    pub b: f64,
    pub c: f64,
    pub d: f64,
    /// For wait_until: time, altitude_km, speed_m_s, vertical_speed_m_s,
    /// apoapsis_km, periapsis_km or thrust_kn.
    pub sensor: String,
    /// above or below.
    pub compare: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct ProgramView {
    pub blocks: Vec<ProgramBlock>,
    /// "blocks" or "text": which program runs.
    #[serde(default)]
    pub mode: String,
    /// The text program.
    #[serde(default)]
    pub text: String,
    /// What the text program printed, newest last.
    #[serde(default)]
    pub log: Vec<String>,
    /// Why the text program stopped, with its line.
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default)]
    pub running: bool,
    #[serde(default)]
    pub finished: bool,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct GameState {
    pub ideas: Vec<IdeaView>,
    pub challenges: Vec<ChallengeRow>,
    pub career: Option<CareerView>,
    pub codex: CodexView,
    pub program: ProgramView,
    /// The title of the player's own or career mission being flown.
    pub active: Option<String>,
}

/// What a teacher has switched on or off for the class.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct ClassControls {
    pub lock_laws: bool,
    pub allowed_parts: Vec<String>,
    pub hazards: bool,
    /// lab, vehicles, worlds or game.
    pub hidden: Vec<String>,
    pub sharing: bool,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct LessonView {
    pub id: String,
    /// 6-8, 9-10, 11-12 or pakistan.
    pub band: String,
    pub chapter: String,
    pub title: String,
    pub task: String,
    /// build, lab:<id>, vehicles:<kind> or worlds:<tab>.
    pub opens: String,
    pub hand_in: String,
    pub hints: Vec<String>,
    /// Empty unless a teacher is connected.
    pub notes: String,
    pub answer: String,
    pub worksheet: Vec<String>,
    pub sources: Vec<String>,
    /// Featured this week in the school calendar.
    pub featured: bool,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct ProjectView {
    pub id: String,
    pub title: String,
    pub question: String,
    pub hand_in: String,
    pub band: String,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct LessonsState {
    pub lessons: Vec<LessonView>,
    pub projects: Vec<ProjectView>,
    pub teacher: bool,
    pub controls: ClassControls,
}

/// A project notebook: ask, predict, test, chart, defend, review.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct Notebook {
    pub project: String,
    pub question: String,
    pub prediction: String,
    pub method: String,
    pub results: String,
    pub conclusion: String,
    pub review: String,
}

#[derive(Clone, Debug, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct ReportArgs {
    pub conclusion: String,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct GalleryRow {
    #[cfg_attr(test, ts(type = "number"))]
    pub id: i64,
    pub student: String,
    pub name: String,
    pub note: String,
    pub shared: String,
    pub hidden: bool,
    pub parts: u32,
}

#[derive(Clone, Debug, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct ShareArgs {
    pub name: String,
    pub note: String,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct HideArgs {
    #[cfg_attr(test, ts(type = "number"))]
    pub id: i64,
    #[cfg_attr(test, ts(type = "number"))]
    pub class_id: i64,
    pub hidden: bool,
}

/// The Explore screen's request: which tool, and its input as JSON.
#[derive(Clone, Debug, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct ExploreAsk {
    pub tool: String,
    #[cfg_attr(test, ts(type = "Record<string, unknown>"))]
    pub input: serde_json::Value,
}

#[derive(Clone, Debug, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct SetControls {
    #[cfg_attr(test, ts(type = "number"))]
    pub class_id: i64,
    pub controls: ClassControls,
}

/// One layer of a designed planet, centre outwards.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct PlanetLayer {
    /// iron, rock, water, ice or gas.
    pub material: String,
    pub thickness_km: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct PlanetDesign {
    pub name: String,
    pub layers: Vec<PlanetLayer>,
    pub day_hours: f64,
    pub air_bar: f64,
    /// nitrogen, carbon_dioxide or hydrogen.
    pub air: String,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct PlanetReport {
    pub radius_km: f64,
    pub mass_earths: f64,
    pub density_kg_m3: f64,
    pub gravity_m_s2: f64,
    pub gravity_g: f64,
    pub escape_km_s: f64,
    pub orbit_km_s: f64,
    pub stationary_km: Option<f64>,
    pub air_density_kg_m3: f64,
    pub keeps_air: bool,
    pub gravity_scale: f64,
    pub air_density_scale: f64,
    pub layer_mass_share: Vec<f64>,
    pub notes: Vec<String>,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct PlanetEntry {
    pub id: String,
    pub design: PlanetDesign,
    pub report: PlanetReport,
}

#[derive(Clone, Debug, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct RollAsk {
    /// A seed code; none rolls a fresh one.
    pub code: Option<String>,
    /// Today's code instead.
    #[serde(default)]
    pub daily: bool,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct RollView {
    pub code: String,
    pub daily: bool,
    pub world: Option<String>,
    pub title: String,
    pub brief: String,
    pub form: MissionForm,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct CrewMember {
    pub name: String,
    pub role: String,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct CrewRow {
    #[cfg_attr(test, ts(type = "number"))]
    pub id: i64,
    pub title: String,
    #[cfg_attr(test, ts(type = "number"))]
    pub sealed: u64,
    pub members: Vec<CrewMember>,
}

/// One crew flight as this computer sees it.
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct CrewState {
    #[cfg_attr(test, ts(type = "number"))]
    pub id: i64,
    pub title: String,
    /// pilot, engineer, control or observer; none until joined.
    pub role: Option<String>,
    pub members: Vec<CrewMember>,
    pub delay_s: f64,
    /// Turns the pilot has sealed, and turns this computer has replayed.
    #[cfg_attr(test, ts(type = "number"))]
    pub sealed: u64,
    #[cfg_attr(test, ts(type = "number"))]
    pub applied: u64,
    pub in_step: bool,
    pub drifted: Vec<String>,
    #[cfg_attr(test, ts(type = "number"))]
    pub checked_turn: u64,
    pub hash: String,
    pub time_s: f64,
    pub altitude_km: f64,
    pub speed_m_s: f64,
    pub vertical_m_s: f64,
    pub throttle_pct: f64,
    pub flying: bool,
}

#[derive(Clone, Debug, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct CrewCreate {
    pub title: String,
    /// Mission control's signal delay, seconds.
    pub delay_s: f64,
}

#[derive(Clone, Debug, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct CrewJoinArgs {
    #[cfg_attr(test, ts(type = "number"))]
    pub id: i64,
    pub role: String,
}

#[derive(Clone, Debug, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct CrewStep {
    /// The pilot seals a turn with these controls.
    pub seal: bool,
    pub throttle_pct: f64,
    pub pitch_deg: f64,
}

#[derive(Clone, Debug, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct CrewCommandArgs {
    /// stage or cut_engines.
    pub command: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct AgencyDept {
    pub id: String,
    pub name: String,
    pub card: String,
    pub members: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct SignoffRow {
    pub department: String,
    pub by: String,
    pub ok: bool,
    pub reason: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct AgencyEvidence {
    pub department: String,
    /// (what, value, in a safe range)
    pub items: Vec<(String, String, bool)>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct ReviewRow {
    #[cfg_attr(test, ts(type = "number"))]
    pub id: i64,
    pub title: String,
    pub by: String,
    pub craft_hash: String,
    pub created: String,
    /// waiting, refused or cleared.
    pub status: String,
    /// Departments still to sign.
    pub waiting: Vec<String>,
    pub signoffs: Vec<SignoffRow>,
    pub evidence: Vec<AgencyEvidence>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct AgencyState {
    pub department: Option<String>,
    pub departments: Vec<AgencyDept>,
    pub reviews: Vec<ReviewRow>,
}

#[derive(Clone, Debug, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct ReviewSubmit {
    pub title: String,
}

#[derive(Clone, Debug, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct ReviewSign {
    #[cfg_attr(test, ts(type = "number"))]
    pub id: i64,
    pub ok: bool,
    pub reason: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct BaseDesign {
    /// moon or mars.
    pub site: String,
    pub crew: u32,
    pub solar_kw: f64,
    pub battery_kwh: f64,
    pub reactor_kw: f64,
    pub electrolysis: bool,
    pub recycling: f64,
    pub sabatier: bool,
    pub greenhouse_m2: f64,
    pub o2_kg: f64,
    pub water_kg: f64,
    pub food_kg: f64,
    pub ice_kg_day: f64,
    pub days: u32,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct BaseEntry {
    pub id: String,
    pub name: String,
    pub design: BaseDesign,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct BaseDay {
    pub day: u32,
    pub o2_kg: f64,
    pub water_kg: f64,
    pub food_kg: f64,
    pub battery_kwh: f64,
    pub dark_hours: u32,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct BaseRun {
    pub days: Vec<BaseDay>,
    /// oxygen, water, food or power; none if the base lasted.
    pub ended: Option<String>,
    pub ended_day: Option<u32>,
    pub verdict: String,
    pub power_need_kw: f64,
    pub o2_made_kg_day: f64,
    pub water_back_kg_day: f64,
    pub food_grown_kg_day: f64,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct PackRow {
    pub id: String,
    pub name: String,
    pub author: String,
    pub about: String,
    pub credits: Vec<String>,
    /// school (signed by a school this computer trusts), signed or unsigned.
    pub trust: String,
    pub challenges: u32,
    pub planets: u32,
    pub scripts: u32,
    pub plugins: u32,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct PackNamed {
    pub name: String,
    pub text: String,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct PackContents {
    pub row: PackRow,
    /// Each challenge's name and goal in words.
    pub challenges: Vec<PackNamed>,
    pub planets: Vec<PlanetDesign>,
    pub scripts: Vec<PackNamed>,
    /// Each plug-in's name and what it says it reads.
    pub plugins: Vec<PackNamed>,
}

#[derive(Clone, Debug, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct PluginTry {
    pub pack: String,
    pub index: u32,
    pub time_s: f64,
    pub altitude_m: f64,
    pub speed_m_s: f64,
    pub vertical_m_s: f64,
    pub mass_kg: f64,
    pub thrust_n: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct LibRow {
    #[cfg_attr(test, ts(type = "number"))]
    pub id: i64,
    pub name: String,
    pub author: String,
    pub about: String,
    /// pending, approved or rejected.
    pub status: String,
    pub reason: String,
    pub counts: Vec<u32>,
    pub credits: Vec<String>,
    pub stars: f64,
    #[cfg_attr(test, ts(type = "number"))]
    pub ratings: i64,
    pub reports: Vec<String>,
    pub mine: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct CollectionRow {
    #[cfg_attr(test, ts(type = "number"))]
    pub id: i64,
    pub title: String,
    pub about: String,
    pub items: Vec<LibRow>,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct LibraryState {
    pub teacher: bool,
    pub items: Vec<LibRow>,
    pub queue: Vec<LibRow>,
    pub collections: Vec<CollectionRow>,
}

#[derive(Clone, Debug, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct LibraryShare {
    pub name: String,
    pub about: String,
    /// Names of the player's own challenges to include.
    pub challenges: Vec<String>,
    /// Include the text program from the Program tab.
    pub include_program: bool,
    pub planet: Option<PlanetDesign>,
    #[cfg_attr(test, ts(type = "number | null"))]
    pub remix_of: Option<i64>,
}

#[derive(Clone, Debug, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct LibraryAct {
    #[cfg_attr(test, ts(type = "number"))]
    pub id: i64,
    /// rate, report, approve, reject or collect.
    pub act: String,
    #[cfg_attr(test, ts(type = "number"))]
    pub stars: i64,
    pub reason: String,
    /// The collection, for collect.
    #[cfg_attr(test, ts(type = "number"))]
    pub collection: i64,
}

#[derive(Clone, Debug, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct CollectionNewArgs {
    pub title: String,
    pub about: String,
}

pub const COMMANDS: [(&str, &str, &str); 126] = [
    ("sim_step_seconds", "null", "number"),
    ("set_panels", "SetPanels", "null"),
    ("set_blur", "Toggle", "null"),
    ("set_low_detail", "Toggle", "null"),
    ("set_arrows", "Toggle", "null"),
    ("set_paused", "Toggle", "null"),
    ("set_room", "SetRoom", "null"),
    ("pick", "Point", "PartInfo | null"),
    ("set_view", "View", "View"),
    ("list_crafts", "null", "Array<string>"),
    ("save_craft", "CraftName", "CraftInfo"),
    ("load_craft", "CraftName", "BuilderState"),
    ("builder", "null", "BuilderState"),
    ("set_stack", "SetStack", "BuilderState"),
    ("use_template", "Id", "BuilderState"),
    ("launch", "null", "null"),
    ("set_screen", "SetScreen", "null"),
    ("lab_list", "null", "LabExperiment[]"),
    ("lab_open", "LabOpen", "LabSummary"),
    ("lab_control", "LabControl", "LabSummary"),
    ("shelf", "null", "Shelf"),
    ("propellant_estimate", "PropellantAsk", "PropellantReport"),
    ("propellant_keep", "PropellantSave", "LabPropellantInfo[]"),
    ("substance_add", "SubstanceNew", "Shelf"),
    ("balance_equation", "BalanceAsk", "BalanceResult"),
    ("work_amounts", "AmountsAsk", "AmountsResult"),
    ("work_equilibrium", "EquilibriumAsk", "EquilibriumResult"),
    ("half_cells", "null", "HalfCellInfo[]"),
    ("work_cell", "CellAsk", "CellResult"),
    ("sat_run", "SatAsk", "SatReport"),
    ("vehicle_start", "VehicleStart", "VehicleSummary"),
    ("vehicle_control", "VehicleControl", "VehicleSummary | null"),
    ("vehicle_state", "null", "VehicleSummary | null"),
    ("set_overlay", "SetOverlay", "null"),
    ("subassemblies", "null", "Subassembly[]"),
    ("world_state", "null", "WorldState"),
    ("world_solar", "SolarAsk", "SolarView"),
    ("world_compare", "LawsView", "CompareResult"),
    ("world_laws", "LawsView", "WorldState"),
    ("world_sky", "SkySettings", "WorldState"),
    ("subassembly_save", "Subassembly", "Subassembly[]"),
    ("subassembly_delete", "CraftName", "Subassembly[]"),
    ("controls", "Controls", "null"),
    ("set_pilot", "Id", "null"),
    ("set_warp", "Level", "number"),
    ("plan_burn", "BurnAt", "PlanInfo"),
    ("circularise", "null", "PlanInfo"),
    ("clear_plan", "null", "null"),
    ("scrub", "Scrub", "null"),
    ("series", "SeriesArgs", "SeriesData"),
    ("settings", "null", "AccessSettings"),
    ("set_settings", "AccessSettings", "AccessSettings"),
    ("class_state", "null", "ClassState"),
    ("join_class", "JoinArgs", "ClassState"),
    ("refresh_missions", "null", "ClassState"),
    ("import_pack", "PathArg", "ClassState"),
    ("start_mission", "ServerId", "BuilderState"),
    ("leave_mission", "null", "ClassState"),
    ("hand_in", "null", "HandInResult"),
    ("resume_flight", "null", "null"),
    ("discard_flight", "null", "ClassState"),
    ("teacher_connect", "TeacherConnect", "TeacherState"),
    ("create_class", "NameArg", "TeacherState"),
    ("check_mission", "MissionForm", "CheckResult"),
    ("save_mission", "SaveMission", "Saved"),
    ("assign", "AssignArgs", "number"),
    ("class_assignments", "ServerId", "Array<AssignmentRow>"),
    ("dashboard", "ServerId", "Dashboard"),
    ("thumbnail", "ServerId", "Thumb"),
    ("view_run", "ServerId", "ReplayInfo"),
    ("export_csv", "ServerId", "Written"),
    ("export_pack", "ServerId", "Written"),
    ("game_state", "null", "GameState"),
    ("play_challenge", "MissionForm", "GameState"),
    ("challenge_save", "SaveChallenge", "GameState"),
    ("challenge_delete", "NameArg", "GameState"),
    ("career_start", "NameArg", "GameState"),
    ("career_accept", "NameArg", "GameState"),
    ("career_abandon", "null", "GameState"),
    ("career_end", "null", "GameState"),
    ("program_set", "ProgramView", "GameState"),
    ("program_run", "null", "GameState"),
    ("program_stop", "null", "GameState"),
    ("unlocks", "null", "Unlock[]"),
    ("lessons_state", "null", "LessonsState"),
    ("lesson_play", "Id", "string"),
    ("worksheet_export", "Id", "Written"),
    ("notebook_get", "Id", "Notebook"),
    ("notebook_save", "Notebook", "Notebook"),
    ("notebook_export", "Notebook", "Written"),
    ("report_export", "ReportArgs", "Written"),
    ("gallery_list", "null", "GalleryRow[]"),
    ("gallery_share", "ShareArgs", "GalleryRow[]"),
    ("gallery_load", "ServerId", "BuilderState"),
    ("teacher_controls", "ServerId", "ClassControls"),
    ("teacher_set_controls", "SetControls", "ClassControls"),
    ("teacher_gallery", "ServerId", "GalleryRow[]"),
    ("gallery_hide", "HideArgs", "GalleryRow[]"),
    ("planet_presets", "null", "PlanetEntry[]"),
    ("planet_report", "PlanetDesign", "PlanetReport"),
    ("planet_fly", "PlanetDesign", "WorldState"),
    ("roll_scenario", "RollAsk", "RollView"),
    ("crew_list", "null", "CrewRow[]"),
    ("crew_create", "CrewCreate", "CrewState"),
    ("crew_join", "CrewJoinArgs", "CrewState"),
    ("crew_step", "CrewStep", "CrewState"),
    ("crew_command", "CrewCommandArgs", "number"),
    ("crew_leave", "null", "null"),
    ("agency_state", "null", "AgencyState"),
    ("agency_join", "NameArg", "AgencyState"),
    ("review_submit", "ReviewSubmit", "AgencyState"),
    ("review_sign", "ReviewSign", "AgencyState"),
    ("base_presets", "null", "BaseEntry[]"),
    ("base_run", "BaseDesign", "BaseRun"),
    ("pack_list", "null", "PackRow[]"),
    ("pack_install", "PathArg", "PackRow[]"),
    ("pack_remove", "NameArg", "PackRow[]"),
    ("pack_open", "NameArg", "PackContents"),
    ("pack_add_challenges", "NameArg", "number"),
    ("plugin_try", "PluginTry", "number"),
    ("library_state", "null", "LibraryState"),
    ("library_get", "ServerId", "PackRow[]"),
    ("library_share", "LibraryShare", "LibraryState"),
    ("library_act", "LibraryAct", "LibraryState"),
    ("collection_create", "CollectionNewArgs", "LibraryState"),
    ("explore", "ExploreAsk", "unknown"),
];

/// The events the app sends and their payloads.
#[cfg_attr(not(test), allow(dead_code))]
pub const EVENTS: [(&str, &str); 8] = [
    ("unlocked", "Unlock[]"),
    ("vehicle", "VehicleSummary"),
    ("frame", "FrameInfo"),
    ("summary", "Summary"),
    ("autosaved", "CraftInfo"),
    ("renderer_error", "string"),
    ("class_changed", "ClassState"),
    ("lab", "LabSummary"),
];

#[cfg(test)]
mod tests {
    use super::*;

    fn generated() -> String {
        let decls = [
            FrameInfo::decl(),
            Phase::decl(),
            FailureInfo::decl(),
            PlanInfo::decl(),
            Summary::decl(),
            KitEntry::decl(),
            TemplateEntry::decl(),
            StackRow::decl(),
            StageInfo::decl(),
            CraftStats::decl(),
            BuilderState::decl(),
            SetStack::decl(),
            Id::decl(),
            Controls::decl(),
            Level::decl(),
            BurnAt::decl(),
            Scrub::decl(),
            SeriesArgs::decl(),
            SeriesData::decl(),
            Screen::decl(),
            SetScreen::decl(),
            PartInfo::decl(),
            SetPanels::decl(),
            Toggle::decl(),
            SetRoom::decl(),
            Point::decl(),
            View::decl(),
            CraftName::decl(),
            CraftInfo::decl(),
            GoalLive::decl(),
            AccessSettings::decl(),
            MissionCard::decl(),
            ClassState::decl(),
            JoinArgs::decl(),
            PathArg::decl(),
            ServerId::decl(),
            HandInResult::decl(),
            TeacherConnect::decl(),
            ClassRow::decl(),
            MissionRow::decl(),
            TeacherState::decl(),
            NameArg::decl(),
            MissionForm::decl(),
            CheckResult::decl(),
            SaveMission::decl(),
            Saved::decl(),
            AssignArgs::decl(),
            AssignmentRow::decl(),
            DashRow::decl(),
            Count::decl(),
            SpreadInfo::decl(),
            Dashboard::decl(),
            Thumb::decl(),
            Written::decl(),
            ReplayInfo::decl(),
            LabExperiment::decl(),
            LabOpen::decl(),
            LabControl::decl(),
            LabReading::decl(),
            LabReaction::decl(),
            LabSummary::decl(),
            ShelfSubstance::decl(),
            Shelf::decl(),
            PropellantAsk::decl(),
            ExhaustShare::decl(),
            StandCompare::decl(),
            PropellantReport::decl(),
            PropellantSave::decl(),
            SubstanceNew::decl(),
            LabPropellantInfo::decl(),
            BalanceAsk::decl(),
            BalanceResult::decl(),
            AmountsAsk::decl(),
            AmountLine::decl(),
            AmountsResult::decl(),
            EquilibriumAsk::decl(),
            EquilibriumResult::decl(),
            HalfCellInfo::decl(),
            CellAsk::decl(),
            CellResult::decl(),
            Subassembly::decl(),
            LawsView::decl(),
            CompareTrace::decl(),
            CompareResult::decl(),
            SolarAsk::decl(),
            PlanetView::decl(),
            SolarView::decl(),
            SkySettings::decl(),
            SkyView::decl(),
            WorldState::decl(),
            Overlay::decl(),
            SetOverlay::decl(),
            SatAsk::decl(),
            SatSample::decl(),
            SatReport::decl(),
            VehicleKind::decl(),
            VehicleStart::decl(),
            VehicleControl::decl(),
            DockView::decl(),
            AirView::decl(),
            RoverView::decl(),
            VehicleSummary::decl(),
            Unlock::decl(),
            IdeaView::decl(),
            ChallengeRow::decl(),
            SaveChallenge::decl(),
            ContractView::decl(),
            CareerView::decl(),
            PageView::decl(),
            BadgeView::decl(),
            CodexView::decl(),
            ProgramBlock::decl(),
            ProgramView::decl(),
            GameState::decl(),
            ClassControls::decl(),
            LessonView::decl(),
            ProjectView::decl(),
            LessonsState::decl(),
            Notebook::decl(),
            ReportArgs::decl(),
            GalleryRow::decl(),
            ShareArgs::decl(),
            HideArgs::decl(),
            SetControls::decl(),
            ExploreAsk::decl(),
            PackRow::decl(),
            PackNamed::decl(),
            PackContents::decl(),
            PluginTry::decl(),
            LibRow::decl(),
            CollectionRow::decl(),
            LibraryState::decl(),
            LibraryShare::decl(),
            LibraryAct::decl(),
            CollectionNewArgs::decl(),
            BaseDesign::decl(),
            BaseEntry::decl(),
            BaseDay::decl(),
            BaseRun::decl(),
            CrewMember::decl(),
            CrewRow::decl(),
            CrewState::decl(),
            CrewCreate::decl(),
            CrewJoinArgs::decl(),
            CrewStep::decl(),
            CrewCommandArgs::decl(),
            AgencyDept::decl(),
            SignoffRow::decl(),
            AgencyEvidence::decl(),
            ReviewRow::decl(),
            AgencyState::decl(),
            ReviewSubmit::decl(),
            ReviewSign::decl(),
            PlanetLayer::decl(),
            PlanetDesign::decl(),
            PlanetReport::decl(),
            PlanetEntry::decl(),
            RollAsk::decl(),
            RollView::decl(),
        ];
        let mut out = String::from(
            "// Generated from apps/desktop/src-tauri/src/ipc.rs. Do not edit:\n\
             // run `UPDATE_TS=1 cargo test -p sandbox-desktop` instead.\n\n",
        );
        for d in decls {
            out.push_str("export ");
            out.push_str(&d);
            out.push_str("\n\n");
        }
        out.push_str(&format!("export const SUMMARY_HZ = {SUMMARY_HZ};\n\n"));
        out.push_str("export type Commands = {\n");
        for (name, args, result) in COMMANDS {
            out.push_str(&format!(
                "  {name}: {{ args: {args}; result: {result} }};\n"
            ));
        }
        out.push_str("};\n\nexport type Events = {\n");
        for (name, payload) in EVENTS {
            out.push_str(&format!("  {name}: {payload};\n"));
        }
        out.push_str("};\n");
        out
    }

    #[test]
    fn typescript_types_are_up_to_date() {
        let path =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../ui/src/generated/ipc.ts");
        let want = generated();
        if std::env::var_os("UPDATE_TS").is_some() {
            std::fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
            std::fs::write(&path, &want).expect("write");
        }
        let have = std::fs::read_to_string(&path)
            .unwrap_or_default()
            .replace("\r\n", "\n");
        assert!(
            have == want,
            "ui/src/generated/ipc.ts is out of date: run UPDATE_TS=1 cargo test -p sandbox-desktop"
        );
    }

    #[test]
    fn every_command_is_registered() {
        let src = include_str!("lib.rs");
        let start = src.find("generate_handler![").expect("handler list");
        let list = &src[start..start + src[start..].find(']').expect("end")];
        for (name, _, _) in COMMANDS {
            assert!(list.contains(name), "{name} is not in generate_handler!");
        }
        assert_eq!(list.matches(',').count() + 1, COMMANDS.len(), "{list}");
    }

    #[test]
    fn every_command_is_allowed_and_nothing_else() {
        let cap = include_str!("../capabilities/default.json");
        let json: serde_json::Value = serde_json::from_str(cap).expect("capability json");
        let perms: Vec<&str> = json["permissions"]
            .as_array()
            .expect("permissions")
            .iter()
            .filter_map(|p| p.as_str())
            .collect();
        for (name, _, _) in COMMANDS {
            let p = format!("allow-{}", name.replace('_', "-"));
            assert!(
                perms.contains(&p.as_str()),
                "{p} missing from the capability"
            );
        }
        for p in &perms {
            assert!(
                p.starts_with("allow-") || p.starts_with("core:event:") || *p == "core:default",
                "unexpected permission {p}"
            );
        }
    }
}
