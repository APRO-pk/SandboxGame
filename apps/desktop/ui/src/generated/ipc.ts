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
pilot: string, stage: number, stages_left: number, delta_v_left_m_s: number, failure: FailureInfo | null, plan: PlanInfo | null, };

export type KitEntry = { id: string, name: string, about: string, height_m: number, };

export type TemplateEntry = { id: string, name: string, about: string, };

export type StackRow = { id: string, 
/**
 * Filled in by the app; ignored when sent.
 */
name: string, material: string, propellant: string | null, fill: number, fins: number, is_tank: boolean, };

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

export type BuilderState = { name: string, kit: Array<KitEntry>, templates: Array<TemplateEntry>, materials: Array<string>, propellants: Array<string>, stack: Array<StackRow>, stats: CraftStats | null, 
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

export type Screen = "build" | "flight" | "map";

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

export type Point = { x: number, y: number, };

export type View = { yaw_deg: number, pitch_deg: number, distance_m: number, };

export type CraftName = { name: string, };

export type CraftInfo = { name: string, parts: number, 
/**
 * The design hash in hex, to spot identical designs.
 */
hash: string, };

export const SUMMARY_HZ = 20;

export type Commands = {
  sim_step_seconds: { args: null; result: number };
  set_panels: { args: SetPanels; result: null };
  set_blur: { args: Toggle; result: null };
  set_low_detail: { args: Toggle; result: null };
  set_arrows: { args: Toggle; result: null };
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
  controls: { args: Controls; result: null };
  set_pilot: { args: Id; result: null };
  set_warp: { args: Level; result: number };
  plan_burn: { args: BurnAt; result: PlanInfo };
  circularise: { args: null; result: PlanInfo };
  clear_plan: { args: null; result: null };
  scrub: { args: Scrub; result: null };
  series: { args: SeriesArgs; result: SeriesData };
};

export type Events = {
  frame: FrameInfo;
  summary: Summary;
  autosaved: CraftInfo;
  renderer_error: string;
};
