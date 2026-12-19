//! The saved frames the glass HUD is tested against: three scenes, each at
//! noon and at dusk (`assets/test-scenes/hud_backgrounds.json`).

use serde::Deserialize;

const SOURCE: &str = include_str!("../../../assets/test-scenes/hud_backgrounds.json");

#[derive(Clone, Debug, Deserialize)]
pub struct Camera {
    pub position_m: [f64; 3],
    pub look_at_m: [f64; 3],
    pub fov_deg: f64,
}

#[derive(Clone, Debug, Deserialize)]
pub struct HudFrame {
    pub id: String,
    pub scene: String,
    pub sun_elevation_deg: f64,
    pub camera: Camera,
    pub tests: String,
}

#[derive(Debug, Deserialize)]
struct File {
    version: u32,
    frames: Vec<HudFrame>,
}

/// All saved HUD test frames.
///
/// # Panics
/// Only if the JSON file is malformed, which the tests below prevent.
#[must_use]
pub fn hud_frames() -> Vec<HudFrame> {
    let f: File = serde_json::from_str(SOURCE).expect("hud_backgrounds.json is valid");
    assert_eq!(f.version, 1, "unknown hud_backgrounds.json version");
    f.frames
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn three_scenes_each_at_noon_and_dusk() {
        let frames = hud_frames();
        assert_eq!(frames.len(), 6);
        let scenes: BTreeSet<_> = frames.iter().map(|f| f.scene.as_str()).collect();
        assert_eq!(scenes.len(), 3);
        for s in &scenes {
            let elevations: Vec<f64> = frames
                .iter()
                .filter(|f| f.scene == *s)
                .map(|f| f.sun_elevation_deg)
                .collect();
            assert!(
                elevations.iter().any(|e| *e > 45.0),
                "{s} has no noon frame"
            );
            assert!(
                elevations.iter().any(|e| *e < 10.0),
                "{s} has no dusk frame"
            );
        }
        let ids: BTreeSet<_> = frames.iter().map(|f| f.id.as_str()).collect();
        assert_eq!(ids.len(), frames.len(), "frame ids must be unique");
    }

    #[test]
    fn cameras_are_usable() {
        for f in hud_frames() {
            assert!((20.0..=90.0).contains(&f.camera.fov_deg), "{}: fov", f.id);
            assert_ne!(
                f.camera.position_m, f.camera.look_at_m,
                "{}: camera looks at itself",
                f.id
            );
        }
    }
}
