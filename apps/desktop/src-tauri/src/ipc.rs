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
    pub propellants: Vec<String>,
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
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct SetScreen {
    pub screen: Screen,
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

/// Every command, its argument (sent as `{ args }`) and its result. The
/// handler list in `lib.rs` must match; a test checks the names.
#[cfg_attr(not(test), allow(dead_code))]
pub const COMMANDS: [(&str, &str, &str); 23] = [
    ("sim_step_seconds", "null", "number"),
    ("set_panels", "SetPanels", "null"),
    ("set_blur", "Toggle", "null"),
    ("set_low_detail", "Toggle", "null"),
    ("set_arrows", "Toggle", "null"),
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
    ("controls", "Controls", "null"),
    ("set_pilot", "Id", "null"),
    ("set_warp", "Level", "number"),
    ("plan_burn", "BurnAt", "PlanInfo"),
    ("circularise", "null", "PlanInfo"),
    ("clear_plan", "null", "null"),
    ("scrub", "Scrub", "null"),
    ("series", "SeriesArgs", "SeriesData"),
];

/// The events the app sends and their payloads.
#[cfg_attr(not(test), allow(dead_code))]
pub const EVENTS: [(&str, &str); 4] = [
    ("frame", "FrameInfo"),
    ("summary", "Summary"),
    ("autosaved", "CraftInfo"),
    ("renderer_error", "string"),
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
            Point::decl(),
            View::decl(),
            CraftName::decl(),
            CraftInfo::decl(),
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
