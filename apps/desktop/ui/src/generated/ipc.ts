// Generated from apps/desktop/src-tauri/src/ipc.rs. Do not edit:
// run `UPDATE_TS=1 cargo test -p sandbox-desktop` instead.

export type FrameInfo = { 
/**
 * The selected part's centre on screen in CSS pixels.
 */
anchor: [number, number] | null, 
/**
 * False when another part is in front of the selected one.
 */
anchor_visible: boolean, selected: string | null, frame_ms: number, adapter: string, };

export type Phase = "building" | "ready" | "flying" | "orbit" | "landed" | "crashed" | "broke_up" | "failed";

export type FailureInfo = { part: string, body: number, 
/**
 * compression, tension or bending.
 */
kind: string, load: number, limit: number, 
/**
 * Load over limit, all loads together; above 1 it broke.
 */
share: number, tick: number, };

export type PlanInfo = { 
/**
 * Seconds until the burn's middle.
 */
in_s: number, prograde_m_s: number, radial_m_s: number, low_km: number | null, high_km: number | null, burn_s: number | null, };

export type Summary = { phase: Phase, tick: number, 
/**
 * The latest recorded tick: the scrubber's end.
 */
last_tick: number, scrubbing: boolean, altitude_m: number, speed_m_s: number, vertical_speed_m_s: number, mach: number, dynamic_pressure_pa: number, g_load: number, throttle: number, angle_of_attack_deg: number, 
/**
 * The most loaded part's share of its limit.
 */
worst_load: number, 
/**
 * Low and high points of the orbit in km, once there is one.
 */
apsides_km: [number, number] | null, warp: number, on_rails: boolean, 
/**
 * manual, to_orbit or plan.
 */
pilot: string, stage: number, stages_left: number, delta_v_left_m_s: number, failure: FailureInfo | null, plan: PlanInfo | null, 
/**
 * The mission's goal as the flight stands, when flying a mission.
 */
goal: GoalLive | null, 
/**
 * True while a teacher watches a handed-in run: the flight is paused
 * and only the scrubber moves it.
 */
replay: boolean, };

export type KitEntry = { id: string, name: string, about: string, height_m: number, };

export type TemplateEntry = { id: string, name: string, about: string, };

export type StackRow = { id: string, 
/**
 * Filled in by the app; ignored when sent.
 */
name: string, material: string, propellant: string | null, fill: number, fins: number, is_tank: boolean, is_engine: boolean, };

export type StageInfo = { delta_v_m_s: number, sea_level_m_s: number, thrust_to_weight: number, burn_s: number, };

export type CraftStats = { mass_kg: number, 
/**
 * Centre of mass and centre of pressure above the bottom, m.
 */
com_m: number, cop_m: number, height_m: number, 
/**
 * How far the centre of pressure sits behind the centre of mass, in
 * body diameters; below 1 the craft may tumble.
 */
stability_calibers: number, delta_v_m_s: number, stages: Array<StageInfo>, cost: number, parts: number, };

export type BuilderState = { name: string, kit: Array<KitEntry>, templates: Array<TemplateEntry>, materials: Array<string>, 
/**
 * Built-in pairs, then the lab's propellants.
 */
propellants: Array<string>, lab_propellants: Array<LabPropellantInfo>, stack: Array<StackRow>, stats: CraftStats | null, 
/**
 * Why the stack does not make a craft.
 */
error: string | null, };

export type SetStack = { name: string, rows: Array<StackRow>, };

export type Id = { id: string, };

export type Controls = { 
/**
 * 0 to 1.
 */
throttle: number, 
/**
 * Tilt from straight up towards east, degrees.
 */
pitch_deg: number, 
/**
 * Fire the next stage once.
 */
stage: boolean, };

export type Level = { level: number, };

export type BurnAt = { at_high: boolean, prograde_m_s: number, radial_m_s: number, };

export type Scrub = { 
/**
 * The tick to show, or null to go back to the live flight.
 */
tick: number | null, };

export type SeriesArgs = { 
/**
 * altitude, speed, vertical_speed, dynamic_pressure, angle_of_attack,
 * g_load, mass, thrust, drag or load.
 */
series: string, points: number, };

export type SeriesData = { series: string, points: Array<[number, number]>, };

export type Screen = "build" | "flight" | "map" | "lab" | "vehicles" | "worlds" | "game" | "lessons" | "explore";

export type SetScreen = { screen: Screen, };

export type PartInfo = { index: number, name: string, material: string, mass_kg: number, propellant_kg: number, attached: boolean, 
/**
 * Strength along the axis, N, and in bending, N·m.
 */
axial_strength_n: number, bend_strength_nm: number, };

export type SetPanels = { 
/**
 * x, y, width, height in CSS pixels.
 */
rects: Array<[number, number, number, number]>, };

export type Toggle = { on: boolean, };

export type SetRoom = { 
/**
 * x, y, width, height in CSS pixels.
 */
rect: [number, number, number, number], };

export type Point = { x: number, y: number, };

export type View = { yaw_deg: number, pitch_deg: number, distance_m: number, };

export type CraftName = { name: string, };

export type CraftInfo = { name: string, parts: number, 
/**
 * The design hash in hex, to spot identical designs.
 */
hash: string, };

export type GoalLive = { met: boolean, 
/**
 * The goal in words, such as "orbit at 300 ± 20 km".
 */
text: string, };

export type AccessSettings = { 
/**
 * Text size as a multiple of the normal size, 0.8 to 1.6.
 */
text_scale: number, 
/**
 * Skips the build animation and smooth camera moves.
 */
reduced_motion: boolean, 
/**
 * Shows a caption for each sound the game would make.
 */
captions: boolean, 
/**
 * Whether the app may look for updates. Off unless a school turns it on.
 */
updates: boolean, };

export type MissionCard = { 
/**
 * The assignment's id on the school server.
 */
id: number, title: string, brief: string, 
/**
 * The goal in words.
 */
goal: string, 
/**
 * How it is marked, in words.
 */
judge: string, 
/**
 * The build rules and laws, one per line, in words.
 */
rules: Array<string>, deadline: string | null, hints: Array<string>, autopilot: boolean, 
/**
 * `server` or `pack` (from a USB stick).
 */
source: string, 
/**
 * Seed for the card's pixel art.
 */
art: number, };

export type ClassState = { server: string | null, student: string | null, class_name: string | null, missions: Array<MissionCard>, 
/**
 * Runs waiting to be handed in because the server could not be reached.
 */
queued: number, active: MissionCard | null, 
/**
 * A flight that was cut off (a crash or power cut) and can be resumed:
 * its craft's name.
 */
restorable: string | null, settings: AccessSettings, controls: ClassControls, };

export type JoinArgs = { server: string, code: string, name: string, };

export type PathArg = { path: string, };

export type ServerId = { id: number, };

export type HandInResult = { passed: boolean, verified: boolean, summary: string, score: number | null, score_label: string | null, 
/**
 * The school server has it and marked it the same way.
 */
sent: boolean, 
/**
 * The server could not be reached: the run waits on this computer and
 * is sent when it can be.
 */
queued: boolean, };

export type TeacherConnect = { server: string, key: string, };

export type ClassRow = { id: number, name: string, code: string, students: number, };

export type MissionRow = { id: number, title: string, form: MissionForm, };

export type TeacherState = { server: string, classes: Array<ClassRow>, missions: Array<MissionRow>, };

export type NameArg = { name: string, };

export type MissionForm = { title: string, brief: string, 
/**
 * reach_altitude, reach_speed, reach_orbit or carry_payload.
 */
goal: string, altitude_km: number, tolerance_km: number, speed_m_s: number, payload_kg: number, 
/**
 * pass_fail, least_mass, fewest_parts or within_time.
 */
judge: string, seconds: number, 
/**
 * Starter-kit part ids; empty allows every part.
 */
allowed_parts: Array<string>, 
/**
 * Propellant pair ids; empty allows every pair.
 */
allowed_propellants: Array<string>, mass_limit_t: number | null, budget: number | null, 
/**
 * Multiples of Earth's real gravity and air.
 */
gravity: number, air: number, deadline: string | null, hints: Array<string>, autopilot: boolean, };

export type CheckResult = { reachable: boolean, note: string, 
/**
 * The build that did it, or came closest, bottom to top.
 */
example: Array<string>, tried: number, flown: number, };

export type SaveMission = { form: MissionForm, 
/**
 * Assign it to this class straight away.
 */
class_id: number | null, };

export type Saved = { mission_id: number, assignment_id: number | null, };

export type AssignArgs = { class_id: number, mission_id: number, };

export type AssignmentRow = { id: number, title: string, goal: string, deadline: string | null, };

export type DashRow = { student: string, attempts: number, passed: boolean, best: number | null, 
/**
 * The run to open: the best pass, or the latest.
 */
run: number | null, unverified: number, stuck: boolean, last: string, summary: string, 
/**
 * The design's hash: rows with the same one built the same rocket.
 */
design: string, };

export type Count = { name: string, count: number, };

export type SpreadInfo = { designs: number, distinct: number, 
/**
 * Lowest, middle and highest.
 */
mass_t: [number, number, number] | null, parts: [number, number, number] | null, stages: Array<Count>, propellants: Array<Count>, };

export type Dashboard = { assignment: number, title: string, goal: string, deadline: string | null, students: number, passed: number, stuck: number, rows: Array<DashRow>, not_started: Array<string>, spread: SpreadInfo, score_label: string | null, };

export type Thumb = { design: string, png: string, };

export type Written = { path: string, };

export type ReplayInfo = { student: string, title: string, summary: string, verified: boolean, passed: boolean, };

export type LabExperiment = { id: string, title: string, 
/**
 * Which level it suits: 1 observe, 2 calculate, 3 model.
 */
level: number, question: string, };

export type LabOpen = { id: string, };

export type LabControl = { running?: boolean, 
/**
 * 1, 4 or 16 times.
 */
speed?: number, 
/**
 * The electrodes.
 */
power?: boolean, 
/**
 * The gas taps of the burners.
 */
tap?: boolean, 
/**
 * Starts the experiment again.
 */
reset?: boolean, };

export type LabReading = { label: string, value: number, unit: string, 
/**
 * Decimal places to show.
 */
digits: number, };

export type LabReaction = { name: string, equation: string, 
/**
 * How many times it ran (one packet of its first reactant each).
 */
runs: number, mol: number, 
/**
 * Heat for all the runs, kJ (negative: given out).
 */
heat_kj: number, };

export type LabSummary = { id: string, title: string, question: string, level: number, time_s: number, running: boolean, speed: number, 
/**
 * The electrodes, for experiments that have them.
 */
power: boolean | null, 
/**
 * The burners' gas, for experiments that have it.
 */
tap: boolean | null, readings: Array<LabReading>, reactions: Array<LabReaction>, 
/**
 * The working for each reaction: moles, heat and gas.
 */
working: Array<string>, };

export type ShelfSubstance = { id: string, name: string, formula: string, 
/**
 * `s`, `l` or `g`.
 */
state: string, dhf_kj_mol: number, density_kg_m3: number, molar_mass: number, 
/**
 * From a reference table, not approximate or the player's.
 */
measured: boolean, 
/**
 * Added by the player in the substance editor.
 */
own: boolean, };

export type Shelf = { fuels: Array<ShelfSubstance>, oxidisers: Array<ShelfSubstance>, };

export type PropellantAsk = { fuel: string, oxidiser: string, mixture_ratio?: number, };

export type ExhaustShare = { formula: string, 
/**
 * Fraction of the exhaust's moles.
 */
share: number, };

export type StandCompare = { pair: string, name: string, flame_k: number, isp_vacuum_s: number, isp_sea_level_s: number, };

export type PropellantReport = { fuel: string, oxidiser: string, stoichiometric_ratio: number, mixture_ratio: number, min_ratio: number, max_ratio: number, flame_k: number, 
/**
 * Mean molar mass of the exhaust, g/mol.
 */
molar_mass: number, isp_vacuum_s: number, isp_sea_level_s: number, exhaust: Array<ExhaustShare>, working: Array<string>, stand: StandCompare | null, 
/**
 * Both substances' numbers come from reference tables.
 */
measured: boolean, };

export type PropellantSave = { fuel: string, oxidiser: string, mixture_ratio: number, name: string, };

export type SubstanceNew = { name: string, formula: string, 
/**
 * `s`, `l` or `g`.
 */
state: string, dhf_kj_mol: number, density_kg_m3: number, 
/**
 * `fuel` or `oxidiser`.
 */
role: string, };

export type LabPropellantInfo = { id: string, name: string, fuel: string, oxidiser: string, mixture_ratio: number, };

export type BalanceAsk = { equation: string, fix?: boolean, };

export type BalanceResult = { text: string, balanced: boolean, 
/**
 * Which elements are out, in words.
 */
imbalance: Array<string>, reactants: Array<string>, products: Array<string>, };

export type AmountsAsk = { equation: string, grams: Array<number>, 
/**
 * Mass of the first product measured, g, for the yield.
 */
actual_g?: number, temperature_k?: number, };

export type AmountLine = { formula: string, mol: number, grams: number, litres: number | null, };

export type AmountsResult = { equation: string, limiting: string, extent_mol: number, used: Array<AmountLine>, left_over: Array<AmountLine>, made: Array<AmountLine>, heat_kj: number | null, yield_fraction: number | null, working: Array<string>, };

export type EquilibriumAsk = { equation: string, initial: Array<number>, temperature_k: number, pressure_pa: number, };

export type EquilibriumResult = { equation: string, 
/**
 * Reactants then products.
 */
names: Array<string>, dh_kj: number, ds_j_k: number, dg_kj: number, ln_k: number, extent_mol: number, moles: Array<number>, mole_fractions: Array<number>, 
/**
 * Which way it moves 100 K hotter, in words.
 */
hotter: string, working: Array<string>, };

export type HalfCellInfo = { id: string, reaction: string, e0_v: number, };

export type CellAsk = { a: string, b: string, 
/**
 * The reaction quotient: 1 at standard concentrations.
 */
q: number, temperature_k: number, };

export type CellResult = { cathode: string, anode: string, electrons: number, e0_v: number, e_v: number, dg_kj: number, working: Array<string>, };

export type Subassembly = { name: string, rows: Array<StackRow>, };

export type LawsView = { gravity_scale: number, air_density_scale: number, 
/**
 * Ground wind from the west, m/s (negative from the east).
 */
wind_m_s: number, };

export type CompareTrace = { laws: LawsView, 
/**
 * (downrange km, altitude km), once a second.
 */
points: Array<[number, number]>, phase: Phase, outcome: string, seconds: number, max_altitude_km: number, max_q_kpa: number, speed_m_s: number, };

export type CompareResult = { real: CompareTrace, yours: CompareTrace, };

export type SolarAsk = { year: number, month: number, day: number, };

export type PlanetView = { id: string, name: string, 
/**
 * Position in the ecliptic plane, AU.
 */
at_au: [number, number], orbit_au: number, eccentricity: number, from_sun_au: number, from_earth_au: number, light_minutes: number, radius_km: number, gravity_m_s2: number, escape_km_s: number, year_days: number, day_h: number, mean_temp_c: number, moons: number, 
/**
 * A Hohmann transfer from Earth: the trip and the two burns together.
 */
transfer_days: number, transfer_dv_km_s: number, };

export type SolarView = { days_since_j2000: number, sun_radius_km: number, au_km: number, planets: Array<PlanetView>, };

export type SkySettings = { 
/**
 * Local solar time, 0 to 24.
 */
hour: number, 
/**
 * The Sun's declination: +23.4 in June, 0 in March and September,
 * -23.4 in December.
 */
declination_deg: number, };

export type SkyView = { settings: SkySettings, sun_elevation_deg: number, sunrise_h: number, sunset_h: number, 
/**
 * (hour, elevation) across the day.
 */
path: Array<[number, number]>, };

export type WorldState = { laws: LawsView, sky: SkyView, };

export type Overlay = "off" | "stress" | "heat";

export type SetOverlay = { overlay: Overlay, };

export type SatAsk = { panel_m2: number, cell_efficiency: number, battery_wh: number, load_w: number, radiator_m2: number, absorptivity: number, emissivity: number, mass_kg: number, altitude_km: number, 
/**
 * How far the orbit is tipped out of the Sun's direction.
 */
beta_deg: number, orbits: number, };

export type SatSample = { t_min: number, sunlit: boolean, charge_pct: number, temperature_c: number, solar_w: number, };

export type SatReport = { period_min: number, eclipse_pct: number, min_charge_pct: number, min_temperature_c: number, max_temperature_c: number, mean_solar_w: number, load_w: number, 
/**
 * The radiator that would hold the satellite near 20 °C.
 */
radiator_suggest_m2: number, troubles: Array<string>, samples: Array<SatSample>, };

export type VehicleKind = "docking" | "aircraft" | "rover";

export type VehicleStart = { kind: VehicleKind, 
/**
 * Docking: behind, below or drifting. Aircraft: runway or cruise.
 */
scenario: string, 
/**
 * Aircraft: trainer or airliner.
 */
design: string, 
/**
 * Rover: earth, moon or mars.
 */
world: string, 
/**
 * Rover: rock, regolith or sand.
 */
surface: string, slope_deg: number, rover_torque_nm?: number, rover_com_height_m?: number, };

export type VehicleControl = { autopilot: boolean, 
/**
 * Steps per frame, 1 to 16.
 */
warp: number, 
/**
 * Docking thrusters, each -1 to 1: x up, y along the orbit, z sideways.
 */
thrust: [number, number, number], throttle: number, stick: number, brake: boolean, drive: number, hold_altitude_m: number, hold_speed_m_s: number, };

export type DockView = { pos: [number, number, number], vel: [number, number, number], distance_m: number, closing_m_s: number, lateral_m_s: number, spent_m_s: number, soft_closing_m_s: number, soft_lateral_m_s: number, };

export type AirView = { x_m: number, altitude_m: number, speed_m_s: number, pitch_deg: number, alpha_deg: number, stall_alpha_deg: number, vertical_speed_m_s: number, fuel_kg: number, fuel_full_kg: number, thrust_n: number, lift_n: number, drag_n: number, weight_n: number, stall_speed_m_s: number, stall_warning: boolean, stalled: boolean, on_ground: boolean, };

export type RoverView = { x_m: number, height_m: number, speed_m_s: number, slope_deg: number, tip_slope_deg: number, battery_pct: number, slipping: boolean, length_m: number, world: string, surface: string, gravity_m_s2: number, friction: number, };

export type VehicleSummary = { kind: VehicleKind, t_s: number, outcome: string, ended: boolean, failed: boolean, hash: string, 
/**
 * Recent positions: docking (along the orbit, up), aircraft (distance,
 * height), rover (distance, height).
 */
trail: Array<[number, number]>, dock: DockView | null, air: AirView | null, rover: RoverView | null, 
/**
 * The rover's hill, as (distance, height) points.
 */
profile: Array<[number, number]>, };

export type Unlock = { 
/**
 * page or badge.
 */
kind: string, title: string, };

export type IdeaView = { id: string, title: string, topic: string, level: number, brief: string, 
/**
 * The idea in the goal editor's form, ready to change.
 */
form: MissionForm, };

export type ChallengeRow = { name: string, form: MissionForm, };

export type SaveChallenge = { name: string, form: MissionForm, };

export type ContractView = { idea: string, title: string, level: number, brief: string, 
/**
 * The reward, written out in credits.
 */
reward: string, reputation: number, };

export type CareerView = { agency: string, 
/**
 * Funds, written out in credits.
 */
funds: string, reputation: number, level: number, launches: number, completed: number, active: ContractView | null, offers: Array<ContractView>, 
/**
 * Too little money left to launch anything.
 */
bankrupt: boolean, 
/**
 * What the career last did, in words.
 */
last: string | null, };

export type PageView = { id: string, title: string, topic: string, 
/**
 * Empty while the page is locked.
 */
body: string, formula: string, unlocked: boolean, 
/**
 * How to unlock it, in words.
 */
how: string, };

export type BadgeView = { id: string, title: string, description: string, progress: number, times: number, earned: boolean, };

export type CodexView = { pages: Array<PageView>, badges: Array<BadgeView>, };

export type ProgramBlock = { 
/**
 * throttle, pitch, pitch_over_height, stage, wait, wait_until or end.
 */
kind: string, a: number, b: number, c: number, d: number, 
/**
 * For wait_until: time, altitude_km, speed_m_s, vertical_speed_m_s,
 * apoapsis_km, periapsis_km or thrust_kn.
 */
sensor: string, 
/**
 * above or below.
 */
compare: string, };

export type ProgramView = { blocks: Array<ProgramBlock>, 
/**
 * "blocks" or "text": which program runs.
 */
mode: string, 
/**
 * The text program.
 */
text: string, 
/**
 * What the text program printed, newest last.
 */
log: Array<string>, 
/**
 * Why the text program stopped, with its line.
 */
error: string | null, running: boolean, finished: boolean, };

export type GameState = { ideas: Array<IdeaView>, challenges: Array<ChallengeRow>, career: CareerView | null, codex: CodexView, program: ProgramView, 
/**
 * The title of the player's own or career mission being flown.
 */
active: string | null, };

export type ClassControls = { lock_laws: boolean, allowed_parts: Array<string>, hazards: boolean, 
/**
 * lab, vehicles, worlds or game.
 */
hidden: Array<string>, sharing: boolean, };

export type LessonView = { id: string, 
/**
 * 6-8, 9-10, 11-12 or pakistan.
 */
band: string, chapter: string, title: string, task: string, 
/**
 * build, lab:<id>, vehicles:<kind> or worlds:<tab>.
 */
opens: string, hand_in: string, hints: Array<string>, 
/**
 * Empty unless a teacher is connected.
 */
notes: string, answer: string, worksheet: Array<string>, sources: Array<string>, 
/**
 * Featured this week in the school calendar.
 */
featured: boolean, };

export type ProjectView = { id: string, title: string, question: string, hand_in: string, band: string, };

export type LessonsState = { lessons: Array<LessonView>, projects: Array<ProjectView>, teacher: boolean, controls: ClassControls, };

export type Notebook = { project: string, question: string, prediction: string, method: string, results: string, conclusion: string, review: string, };

export type ReportArgs = { conclusion: string, };

export type GalleryRow = { id: number, student: string, name: string, note: string, shared: string, hidden: boolean, parts: number, };

export type ShareArgs = { name: string, note: string, };

export type HideArgs = { id: number, class_id: number, hidden: boolean, };

export type SetControls = { class_id: number, controls: ClassControls, };

export type ExploreAsk = { tool: string, input: Record<string, unknown>, };

export type PackRow = { id: string, name: string, author: string, about: string, credits: Array<string>, 
/**
 * school (signed by a school this computer trusts), signed or unsigned.
 */
trust: string, challenges: number, planets: number, scripts: number, plugins: number, };

export type PackNamed = { name: string, text: string, };

export type PackContents = { row: PackRow, 
/**
 * Each challenge's name and goal in words.
 */
challenges: Array<PackNamed>, planets: Array<PlanetDesign>, scripts: Array<PackNamed>, 
/**
 * Each plug-in's name and what it says it reads.
 */
plugins: Array<PackNamed>, };

export type PluginTry = { pack: string, index: number, time_s: number, altitude_m: number, speed_m_s: number, vertical_m_s: number, mass_kg: number, thrust_n: number, };

export type LibRow = { id: number, name: string, author: string, about: string, 
/**
 * pending, approved or rejected.
 */
status: string, reason: string, counts: Array<number>, credits: Array<string>, stars: number, ratings: number, reports: Array<string>, mine: boolean, };

export type CollectionRow = { id: number, title: string, about: string, items: Array<LibRow>, };

export type LibraryState = { teacher: boolean, items: Array<LibRow>, queue: Array<LibRow>, collections: Array<CollectionRow>, };

export type LibraryShare = { name: string, about: string, 
/**
 * Names of the player's own challenges to include.
 */
challenges: Array<string>, 
/**
 * Include the text program from the Program tab.
 */
include_program: boolean, planet: PlanetDesign | null, remix_of: number | null, };

export type LibraryAct = { id: number, 
/**
 * rate, report, approve, reject or collect.
 */
act: string, stars: number, reason: string, 
/**
 * The collection, for collect.
 */
collection: number, };

export type CollectionNewArgs = { title: string, about: string, };

export type BaseDesign = { 
/**
 * moon or mars.
 */
site: string, crew: number, solar_kw: number, battery_kwh: number, reactor_kw: number, electrolysis: boolean, recycling: number, sabatier: boolean, greenhouse_m2: number, o2_kg: number, water_kg: number, food_kg: number, ice_kg_day: number, days: number, };

export type BaseEntry = { id: string, name: string, design: BaseDesign, };

export type BaseDay = { day: number, o2_kg: number, water_kg: number, food_kg: number, battery_kwh: number, dark_hours: number, };

export type BaseRun = { days: Array<BaseDay>, 
/**
 * oxygen, water, food or power; none if the base lasted.
 */
ended: string | null, ended_day: number | null, verdict: string, power_need_kw: number, o2_made_kg_day: number, water_back_kg_day: number, food_grown_kg_day: number, };

export type CrewMember = { name: string, role: string, };

export type CrewRow = { id: number, title: string, sealed: number, members: Array<CrewMember>, };

export type CrewState = { id: number, title: string, 
/**
 * pilot, engineer, control or observer; none until joined.
 */
role: string | null, members: Array<CrewMember>, delay_s: number, 
/**
 * Turns the pilot has sealed, and turns this computer has replayed.
 */
sealed: number, applied: number, in_step: boolean, drifted: Array<string>, checked_turn: number, hash: string, time_s: number, altitude_km: number, speed_m_s: number, vertical_m_s: number, throttle_pct: number, flying: boolean, };

export type CrewCreate = { title: string, 
/**
 * Mission control's signal delay, seconds.
 */
delay_s: number, };

export type CrewJoinArgs = { id: number, role: string, };

export type CrewStep = { 
/**
 * The pilot seals a turn with these controls.
 */
seal: boolean, throttle_pct: number, pitch_deg: number, };

export type CrewCommandArgs = { 
/**
 * stage or cut_engines.
 */
command: string, };

export type AgencyDept = { id: string, name: string, card: string, members: Array<string>, };

export type SignoffRow = { department: string, by: string, ok: boolean, reason: string, };

export type AgencyEvidence = { department: string, 
/**
 * (what, value, in a safe range)
 */
items: Array<[string, string, boolean]>, };

export type ReviewRow = { id: number, title: string, by: string, craft_hash: string, created: string, 
/**
 * waiting, refused or cleared.
 */
status: string, 
/**
 * Departments still to sign.
 */
waiting: Array<string>, signoffs: Array<SignoffRow>, evidence: Array<AgencyEvidence>, };

export type AgencyState = { department: string | null, departments: Array<AgencyDept>, reviews: Array<ReviewRow>, };

export type ReviewSubmit = { title: string, };

export type ReviewSign = { id: number, ok: boolean, reason: string, };

export type PlanetLayer = { 
/**
 * iron, rock, water, ice or gas.
 */
material: string, thickness_km: number, };

export type PlanetDesign = { name: string, layers: Array<PlanetLayer>, day_hours: number, air_bar: number, 
/**
 * nitrogen, carbon_dioxide or hydrogen.
 */
air: string, };

export type PlanetReport = { radius_km: number, mass_earths: number, density_kg_m3: number, gravity_m_s2: number, gravity_g: number, escape_km_s: number, orbit_km_s: number, stationary_km: number | null, air_density_kg_m3: number, keeps_air: boolean, gravity_scale: number, air_density_scale: number, layer_mass_share: Array<number>, notes: Array<string>, };

export type PlanetEntry = { id: string, design: PlanetDesign, report: PlanetReport, };

export type RollAsk = { 
/**
 * A seed code; none rolls a fresh one.
 */
code: string | null, 
/**
 * Today's code instead.
 */
daily: boolean, };

export type RollView = { code: string, daily: boolean, world: string | null, title: string, brief: string, form: MissionForm, };

export const SUMMARY_HZ = 20;

export type Commands = {
  sim_step_seconds: { args: null; result: number };
  set_panels: { args: SetPanels; result: null };
  set_blur: { args: Toggle; result: null };
  set_low_detail: { args: Toggle; result: null };
  set_arrows: { args: Toggle; result: null };
  set_paused: { args: Toggle; result: null };
  set_room: { args: SetRoom; result: null };
  pick: { args: Point; result: PartInfo | null };
  set_view: { args: View; result: View };
  list_crafts: { args: null; result: Array<string> };
  save_craft: { args: CraftName; result: CraftInfo };
  load_craft: { args: CraftName; result: BuilderState };
  builder: { args: null; result: BuilderState };
  set_stack: { args: SetStack; result: BuilderState };
  use_template: { args: Id; result: BuilderState };
  launch: { args: null; result: null };
  set_screen: { args: SetScreen; result: null };
  lab_list: { args: null; result: LabExperiment[] };
  lab_open: { args: LabOpen; result: LabSummary };
  lab_control: { args: LabControl; result: LabSummary };
  shelf: { args: null; result: Shelf };
  propellant_estimate: { args: PropellantAsk; result: PropellantReport };
  propellant_keep: { args: PropellantSave; result: LabPropellantInfo[] };
  substance_add: { args: SubstanceNew; result: Shelf };
  balance_equation: { args: BalanceAsk; result: BalanceResult };
  work_amounts: { args: AmountsAsk; result: AmountsResult };
  work_equilibrium: { args: EquilibriumAsk; result: EquilibriumResult };
  half_cells: { args: null; result: HalfCellInfo[] };
  work_cell: { args: CellAsk; result: CellResult };
  sat_run: { args: SatAsk; result: SatReport };
  vehicle_start: { args: VehicleStart; result: VehicleSummary };
  vehicle_control: { args: VehicleControl; result: VehicleSummary | null };
  vehicle_state: { args: null; result: VehicleSummary | null };
  set_overlay: { args: SetOverlay; result: null };
  subassemblies: { args: null; result: Subassembly[] };
  world_state: { args: null; result: WorldState };
  world_solar: { args: SolarAsk; result: SolarView };
  world_compare: { args: LawsView; result: CompareResult };
  world_laws: { args: LawsView; result: WorldState };
  world_sky: { args: SkySettings; result: WorldState };
  subassembly_save: { args: Subassembly; result: Subassembly[] };
  subassembly_delete: { args: CraftName; result: Subassembly[] };
  controls: { args: Controls; result: null };
  set_pilot: { args: Id; result: null };
  set_warp: { args: Level; result: number };
  plan_burn: { args: BurnAt; result: PlanInfo };
  circularise: { args: null; result: PlanInfo };
  clear_plan: { args: null; result: null };
  scrub: { args: Scrub; result: null };
  series: { args: SeriesArgs; result: SeriesData };
  settings: { args: null; result: AccessSettings };
  set_settings: { args: AccessSettings; result: AccessSettings };
  class_state: { args: null; result: ClassState };
  join_class: { args: JoinArgs; result: ClassState };
  refresh_missions: { args: null; result: ClassState };
  import_pack: { args: PathArg; result: ClassState };
  start_mission: { args: ServerId; result: BuilderState };
  leave_mission: { args: null; result: ClassState };
  hand_in: { args: null; result: HandInResult };
  resume_flight: { args: null; result: null };
  discard_flight: { args: null; result: ClassState };
  teacher_connect: { args: TeacherConnect; result: TeacherState };
  create_class: { args: NameArg; result: TeacherState };
  check_mission: { args: MissionForm; result: CheckResult };
  save_mission: { args: SaveMission; result: Saved };
  assign: { args: AssignArgs; result: number };
  class_assignments: { args: ServerId; result: Array<AssignmentRow> };
  dashboard: { args: ServerId; result: Dashboard };
  thumbnail: { args: ServerId; result: Thumb };
  view_run: { args: ServerId; result: ReplayInfo };
  export_csv: { args: ServerId; result: Written };
  export_pack: { args: ServerId; result: Written };
  game_state: { args: null; result: GameState };
  play_challenge: { args: MissionForm; result: GameState };
  challenge_save: { args: SaveChallenge; result: GameState };
  challenge_delete: { args: NameArg; result: GameState };
  career_start: { args: NameArg; result: GameState };
  career_accept: { args: NameArg; result: GameState };
  career_abandon: { args: null; result: GameState };
  career_end: { args: null; result: GameState };
  program_set: { args: ProgramView; result: GameState };
  program_run: { args: null; result: GameState };
  program_stop: { args: null; result: GameState };
  unlocks: { args: null; result: Unlock[] };
  lessons_state: { args: null; result: LessonsState };
  lesson_play: { args: Id; result: string };
  worksheet_export: { args: Id; result: Written };
  notebook_get: { args: Id; result: Notebook };
  notebook_save: { args: Notebook; result: Notebook };
  notebook_export: { args: Notebook; result: Written };
  report_export: { args: ReportArgs; result: Written };
  gallery_list: { args: null; result: GalleryRow[] };
  gallery_share: { args: ShareArgs; result: GalleryRow[] };
  gallery_load: { args: ServerId; result: BuilderState };
  teacher_controls: { args: ServerId; result: ClassControls };
  teacher_set_controls: { args: SetControls; result: ClassControls };
  teacher_gallery: { args: ServerId; result: GalleryRow[] };
  gallery_hide: { args: HideArgs; result: GalleryRow[] };
  planet_presets: { args: null; result: PlanetEntry[] };
  planet_report: { args: PlanetDesign; result: PlanetReport };
  planet_fly: { args: PlanetDesign; result: WorldState };
  roll_scenario: { args: RollAsk; result: RollView };
  crew_list: { args: null; result: CrewRow[] };
  crew_create: { args: CrewCreate; result: CrewState };
  crew_join: { args: CrewJoinArgs; result: CrewState };
  crew_step: { args: CrewStep; result: CrewState };
  crew_command: { args: CrewCommandArgs; result: number };
  crew_leave: { args: null; result: null };
  agency_state: { args: null; result: AgencyState };
  agency_join: { args: NameArg; result: AgencyState };
  review_submit: { args: ReviewSubmit; result: AgencyState };
  review_sign: { args: ReviewSign; result: AgencyState };
  base_presets: { args: null; result: BaseEntry[] };
  base_run: { args: BaseDesign; result: BaseRun };
  pack_list: { args: null; result: PackRow[] };
  pack_install: { args: PathArg; result: PackRow[] };
  pack_remove: { args: NameArg; result: PackRow[] };
  pack_open: { args: NameArg; result: PackContents };
  pack_add_challenges: { args: NameArg; result: number };
  plugin_try: { args: PluginTry; result: number };
  library_state: { args: null; result: LibraryState };
  library_get: { args: ServerId; result: PackRow[] };
  library_share: { args: LibraryShare; result: LibraryState };
  library_act: { args: LibraryAct; result: LibraryState };
  collection_create: { args: CollectionNewArgs; result: LibraryState };
  explore: { args: ExploreAsk; result: unknown };
};

export type Events = {
  unlocked: Unlock[];
  vehicle: VehicleSummary;
  frame: FrameInfo;
  summary: Summary;
  autosaved: CraftInfo;
  renderer_error: string;
  class_changed: ClassState;
  lab: LabSummary;
};
