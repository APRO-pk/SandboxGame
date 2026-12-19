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

export type Phase = "building" | "ready" | "flying" | "crashed" | "failed";

export type FlightSummary = { phase: Phase, altitude_m: number, speed_m_s: number, tick: number, 
/**
 * Low and high points of the orbit in km, once there is one.
 */
apsides_km: [number, number] | null, };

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
  launch: { args: null; result: null };
  pick: { args: Point; result: string | null };
  set_view: { args: View; result: View };
  list_crafts: { args: null; result: Array<string> };
  save_craft: { args: CraftName; result: CraftInfo };
  load_craft: { args: CraftName; result: CraftInfo };
};

export type Events = {
  frame: FrameInfo;
  summary: FlightSummary;
  autosaved: CraftInfo;
  renderer_error: string;
};
