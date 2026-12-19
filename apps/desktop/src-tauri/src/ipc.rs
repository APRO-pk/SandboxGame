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
#[serde(rename_all = "lowercase")]
pub enum Phase {
    Building,
    Ready,
    Flying,
    Crashed,
    Failed,
}

/// Sent [`SUMMARY_HZ`] times a second by the sim thread.
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(TS))]
pub struct FlightSummary {
    pub phase: Phase,
    pub altitude_m: f64,
    pub speed_m_s: f64,
    #[cfg_attr(test, ts(type = "number"))]
    pub tick: u64,
    /// Low and high points of the orbit in km, once there is one.
    pub apsides_km: Option<[f64; 2]>,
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
pub const COMMANDS: [(&str, &str, &str); 10] = [
    ("sim_step_seconds", "null", "number"),
    ("set_panels", "SetPanels", "null"),
    ("set_blur", "Toggle", "null"),
    ("set_low_detail", "Toggle", "null"),
    ("launch", "null", "null"),
    ("pick", "Point", "string | null"),
    ("set_view", "View", "View"),
    ("list_crafts", "null", "Array<string>"),
    ("save_craft", "CraftName", "CraftInfo"),
    ("load_craft", "CraftName", "CraftInfo"),
];

/// The events the app sends and their payloads.
#[cfg_attr(not(test), allow(dead_code))]
pub const EVENTS: [(&str, &str); 4] = [
    ("frame", "FrameInfo"),
    ("summary", "FlightSummary"),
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
            FlightSummary::decl(),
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
