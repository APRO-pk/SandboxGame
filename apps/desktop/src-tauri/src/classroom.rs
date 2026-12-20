//! The classroom on the app's side: the settings file, the school server
//! client, the hand-in queue, the flight kept on disk for a restore after a
//! crash or power cut, signed mission packs, and the mission builder's form.
//!
//! Everything is written inside the app's one folder: `settings.json`,
//! `queue/` (runs waiting for the server), `flight.json` (the flight in
//! progress), and `exports/` (CSV files and mission packs for a USB stick).

use crate::files::{FileError, Library};
use crate::ipc::{AccessSettings, MissionCard, MissionForm};
use ed25519_dalek::{Signature, Verifier, VerifyingKey};
use sandbox_class::Outcome;
use sandbox_class::results::{RunRecord, Summary};
use sandbox_class::rules::pretty;
use sandbox_formats::craft::CraftFile;
use sandbox_formats::mission::{
    self, Build, Goal, Judge, Laws, MissionFile, Place, Share, Vehicle,
};
use sandbox_formats::pack::PackFile;
use sandbox_formats::run::RunFile;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// The port the school server listens on unless told otherwise.
pub const DEFAULT_PORT: u16 = 7878;
/// How long the app waits for the school server.
const TIMEOUT: Duration = Duration::from_secs(20);

/// A student's sign-in on this computer.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Login {
    pub token: String,
    pub name: String,
    pub class_name: String,
    pub class_code: String,
}

/// A mission the student can fly: from the server or a pack.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Assignment {
    pub id: i64,
    pub mission: MissionFile,
    #[serde(default)]
    pub start_craft: Option<CraftFile>,
    pub source: String,
}

/// Everything the app remembers between runs.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Settings {
    pub server: Option<String>,
    pub login: Option<Login>,
    pub teacher_key: Option<String>,
    /// Public keys of school servers this computer has joined: mission
    /// packs signed with one of them are accepted.
    #[serde(default)]
    pub trusted_keys: Vec<String>,
    #[serde(default)]
    pub access: AccessSettings,
    /// The last missions seen, so they can be flown with no network.
    #[serde(default)]
    pub missions: Vec<Assignment>,
    /// The class's controls, as last fetched.
    #[serde(default)]
    pub controls: sandbox_class::controls::Controls,
}

fn io(e: impl std::fmt::Display) -> String {
    e.to_string()
}

impl Settings {
    fn path(lib: &Library) -> PathBuf {
        lib.root().join("settings.json")
    }

    #[must_use]
    pub fn load(lib: &Library) -> Settings {
        std::fs::read_to_string(Self::path(lib))
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default()
    }

    /// # Errors
    /// If the file cannot be written.
    pub fn save(&self, lib: &Library) -> Result<(), String> {
        let text = serde_json::to_vec_pretty(self).map_err(io)?;
        Library::write_atomic(&Self::path(lib), &text).map_err(|e: FileError| e.to_string())
    }

    pub fn trust(&mut self, key: &str) {
        if !self.trusted_keys.iter().any(|k| k == key) {
            self.trusted_keys.push(key.to_owned());
        }
    }
}

/// A typed server address as a base URL: `192.168.1.10` becomes
/// `http://192.168.1.10:7878`.
///
/// # Errors
/// If it is empty or has spaces.
pub fn base_url(typed: &str) -> Result<String, String> {
    let t = typed.trim().trim_end_matches('/');
    if t.is_empty() || t.contains(char::is_whitespace) {
        return Err("type the school server's address, such as 192.168.1.10".into());
    }
    let with_scheme = if t.starts_with("http://") || t.starts_with("https://") {
        t.to_owned()
    } else {
        format!("http://{t}")
    };
    let host_part = with_scheme.split("://").nth(1).unwrap_or_default();
    Ok(if host_part.contains(':') {
        with_scheme
    } else {
        format!("{with_scheme}:{DEFAULT_PORT}")
    })
}

// ---- The school server client ---------------------------------------------

/// How a call to the server went wrong.
#[derive(Debug, PartialEq, Eq)]
pub enum NetError {
    /// The server could not be reached: try again later.
    Offline(String),
    /// The server answered with a refusal, in its own words.
    Refused(u16, String),
}

impl core::fmt::Display for NetError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            NetError::Offline(e) => write!(f, "the school server cannot be reached ({e})"),
            NetError::Refused(_, e) => f.write_str(e),
        }
    }
}

/// One school server.
pub struct Client {
    base: String,
    key: Option<String>,
    agent: ureq::Agent,
}

#[derive(Deserialize)]
struct ErrorBody {
    error: String,
}

impl Client {
    #[must_use]
    pub fn new(base: &str, key: Option<&str>) -> Self {
        let agent = ureq::Agent::config_builder()
            .timeout_global(Some(TIMEOUT))
            .http_status_as_error(false)
            .build()
            .into();
        Client {
            base: base.to_owned(),
            key: key.map(str::to_owned),
            agent,
        }
    }

    fn finish<T: for<'de> Deserialize<'de>>(
        r: Result<ureq::http::Response<ureq::Body>, ureq::Error>,
    ) -> Result<T, NetError> {
        let mut r = r.map_err(|e| NetError::Offline(e.to_string()))?;
        let status = r.status().as_u16();
        let text = r
            .body_mut()
            .with_config()
            .limit(16 * 1024 * 1024)
            .read_to_string()
            .map_err(|e| NetError::Offline(e.to_string()))?;
        if status != 200 {
            let msg = serde_json::from_str::<ErrorBody>(&text).map_or(text, |b| b.error);
            return Err(NetError::Refused(status, msg));
        }
        serde_json::from_str(&text).map_err(|e| {
            NetError::Refused(
                status,
                format!("the server's answer was not understood: {e}"),
            )
        })
    }

    fn auth(&self) -> String {
        format!("Bearer {}", self.key.as_deref().unwrap_or(""))
    }

    /// # Errors
    /// If the server cannot be reached or refuses.
    pub fn get<T: for<'de> Deserialize<'de>>(&self, path: &str) -> Result<T, NetError> {
        Self::finish(
            self.agent
                .get(&format!("{}{path}", self.base))
                .header("Authorization", &self.auth())
                .call(),
        )
    }

    /// # Errors
    /// If the server cannot be reached or refuses.
    pub fn text(&self, path: &str) -> Result<String, NetError> {
        let mut r = self
            .agent
            .get(&format!("{}{path}", self.base))
            .header("Authorization", &self.auth())
            .call()
            .map_err(|e| NetError::Offline(e.to_string()))?;
        let status = r.status().as_u16();
        let text = r
            .body_mut()
            .read_to_string()
            .map_err(|e| NetError::Offline(e.to_string()))?;
        if status == 200 {
            Ok(text)
        } else {
            Err(NetError::Refused(
                status,
                serde_json::from_str::<ErrorBody>(&text).map_or(text, |b| b.error),
            ))
        }
    }

    /// # Errors
    /// If the server cannot be reached or refuses.
    pub fn post<B: Serialize, T: for<'de> Deserialize<'de>>(
        &self,
        path: &str,
        body: &B,
    ) -> Result<T, NetError> {
        Self::finish(
            self.agent
                .post(&format!("{}{path}", self.base))
                .header("Authorization", &self.auth())
                .send_json(body),
        )
    }
}

/// The server's greeting.
#[derive(Clone, Debug, Deserialize)]
pub struct Hello {
    pub server: String,
    pub public_key: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Joined {
    pub token: String,
    pub student: String,
    pub class_name: String,
    pub class_code: String,
    pub public_key: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct RemoteAssignment {
    pub id: i64,
    pub mission: MissionFile,
    pub start_craft: Option<CraftFile>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Marked {
    pub id: i64,
    pub outcome: Outcome,
}

#[derive(Clone, Debug, Deserialize)]
pub struct RemoteClass {
    pub id: i64,
    pub name: String,
    pub code: String,
    pub students: u32,
}

#[derive(Clone, Debug, Deserialize)]
pub struct RemoteMission {
    pub id: i64,
    pub title: String,
    pub mission: MissionFile,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Created {
    pub id: i64,
}

#[derive(Clone, Debug, Deserialize)]
pub struct RunView {
    pub mission: MissionFile,
    pub record: RunRecord,
    pub run: RunFile,
}

/// The summary and the runs behind it, as the dashboard needs.
pub type RemoteSummary = Summary;

// ---- The hand-in queue -----------------------------------------------------

/// A run waiting for the server.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Queued {
    pub server: String,
    pub assignment: i64,
    pub run: RunFile,
}

fn queue_dir(lib: &Library) -> Result<PathBuf, String> {
    lib.dir("queue").map_err(|e| e.to_string())
}

/// Puts a run in the queue.
///
/// # Errors
/// If it cannot be written.
pub fn enqueue(lib: &Library, q: &Queued) -> Result<(), String> {
    let name = format!("{}-{}-{}.json", q.assignment, q.run.seed, q.run.end_tick);
    let text = serde_json::to_vec(q).map_err(io)?;
    Library::write_atomic(&queue_dir(lib)?.join(name), &text).map_err(|e| e.to_string())
}

/// The runs waiting, oldest first.
#[must_use]
pub fn queued(lib: &Library) -> Vec<(PathBuf, Queued)> {
    let Ok(dir) = queue_dir(lib) else {
        return Vec::new();
    };
    let mut out: Vec<(PathBuf, Queued)> = std::fs::read_dir(dir)
        .map(|d| {
            d.filter_map(Result::ok)
                .map(|e| e.path())
                .filter(|p| p.extension().is_some_and(|x| x == "json"))
                .filter_map(|p| {
                    let q = serde_json::from_str(&std::fs::read_to_string(&p).ok()?).ok()?;
                    Some((p, q))
                })
                .collect()
        })
        .unwrap_or_default();
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

/// Sends what the queue holds. Runs the server refuses (a class or
/// assignment that no longer exists) move to `queue/refused` for the
/// teacher; runs that cannot be sent yet stay. A run queued before the
/// student joined a class goes to `default_server`. Returns how many were
/// sent.
pub fn flush(lib: &Library, token: &str, default_server: &str) -> usize {
    let mut sent = 0;
    for (path, q) in queued(lib) {
        let server = if q.server.is_empty() {
            default_server
        } else {
            &q.server
        };
        let c = Client::new(server, Some(token));
        match c.post::<_, Marked>(
            "/api/me/runs",
            &serde_json::json!({ "assignment": q.assignment, "run": q.run }),
        ) {
            Ok(_) => {
                let _ = std::fs::remove_file(&path);
                sent += 1;
            }
            Err(NetError::Offline(_)) => break,
            Err(NetError::Refused(401, _)) => break,
            Err(NetError::Refused(..)) => {
                if let (Ok(dir), Some(name)) = (lib.dir("queue/refused"), path.file_name()) {
                    let _ = std::fs::rename(&path, dir.join(name));
                }
            }
        }
    }
    sent
}

// ---- The flight on disk -----------------------------------------------------

/// The flight in progress, written every few seconds, so a crash or power
/// cut loses at most that much: the craft, the mission and every input.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Snapshot {
    pub craft: CraftFile,
    pub mission: Option<Assignment>,
    pub gravity_scale: f64,
    pub air_density_scale: f64,
    pub seed: u64,
    pub inputs: Vec<(u64, u8, i32, u8)>,
    pub rails: Vec<(u64, u64)>,
    pub end_tick: u64,
    pub autopilot_ticks: u64,
}

fn snapshot_path(lib: &Library) -> PathBuf {
    lib.root().join("flight.json")
}

/// # Errors
/// If it cannot be written.
pub fn save_snapshot(lib: &Library, s: &Snapshot) -> Result<(), String> {
    let text = serde_json::to_vec(s).map_err(io)?;
    Library::write_atomic(&snapshot_path(lib), &text).map_err(|e| e.to_string())
}

#[must_use]
pub fn load_snapshot(lib: &Library) -> Option<Snapshot> {
    let p = snapshot_path(lib);
    if std::fs::metadata(&p).ok()?.len() > sandbox_formats::run::MAX_BYTES as u64 {
        return None;
    }
    serde_json::from_str(&std::fs::read_to_string(p).ok()?).ok()
}

pub fn clear_snapshot(lib: &Library) {
    let _ = std::fs::remove_file(snapshot_path(lib));
}

// ---- Mission packs -----------------------------------------------------------

/// Bytes from hex.
#[must_use]
pub fn from_hex(s: &str) -> Option<Vec<u8>> {
    if !s.len().is_multiple_of(2) {
        return None;
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(s.get(i..i + 2)?, 16).ok())
        .collect()
}

/// Reads a mission pack and checks its signature against the servers this
/// computer has joined.
///
/// # Errors
/// What is wrong with the file, in words for the student.
pub fn read_pack(path: &Path, trusted: &[String]) -> Result<PackFile, String> {
    let len = std::fs::metadata(path)
        .map_err(|e| format!("cannot open the file: {e}"))?
        .len();
    if len > sandbox_formats::pack::MAX_BYTES as u64 {
        return Err("that file is too big to be a mission pack".into());
    }
    let text = std::fs::read_to_string(path).map_err(|e| format!("cannot read the file: {e}"))?;
    let pack = PackFile::parse(&text).map_err(|e| e.to_string())?;
    if !trusted.contains(&pack.public_key) {
        return Err("this pack is from a school server this computer has not joined: join the class first, or ask your teacher".into());
    }
    let key: [u8; 32] = from_hex(&pack.public_key)
        .and_then(|b| b.try_into().ok())
        .ok_or("the pack's key is damaged")?;
    let key = VerifyingKey::from_bytes(&key).map_err(|_| "the pack's key is damaged")?;
    let sig = from_hex(&pack.signature)
        .and_then(|b| Signature::from_slice(&b).ok())
        .ok_or("the pack's signature is damaged")?;
    key.verify(&pack.signed_bytes(), &sig).map_err(|_| {
        "the pack was changed after the teacher made it, so it cannot be used".to_owned()
    })?;
    Ok(pack)
}

// ---- Missions in words ----------------------------------------------------------

#[must_use]
pub fn goal_words(g: &Goal) -> String {
    match *g {
        Goal::ReachAltitude { altitude_m } => format!("Reach {:.0} km up", altitude_m / 1000.0),
        Goal::ReachSpeed { speed_m_s } => format!("Reach {speed_m_s:.0} m/s"),
        Goal::ReachOrbit {
            altitude_m,
            tolerance_m,
        } => format!(
            "Orbit at {:.0} km, give or take {:.0} km",
            altitude_m / 1000.0,
            tolerance_m / 1000.0
        ),
        Goal::CarryPayload {
            payload_kg,
            altitude_m,
            tolerance_m,
        } => format!(
            "Carry {payload_kg:.0} kg to an orbit at {:.0} km, give or take {:.0} km",
            altitude_m / 1000.0,
            tolerance_m / 1000.0
        ),
    }
}

#[must_use]
pub fn judge_words(j: &Judge) -> String {
    match *j {
        Judge::PassFail => "Pass or fail".into(),
        Judge::LeastMass => "Lightest rocket that does it wins".into(),
        Judge::FewestParts => "Fewest parts that do it wins".into(),
        Judge::WithinTime { seconds } => format!("Do it within {seconds:.0} seconds of launch"),
    }
}

#[must_use]
pub fn rule_words(m: &MissionFile) -> Vec<String> {
    let mut out = Vec::new();
    let b = &m.build;
    if !b.allowed_parts.is_empty() {
        let names: Vec<String> = b
            .allowed_parts
            .iter()
            .map(|id| {
                sandbox_parts::kit::kit_part(id).map_or_else(|| id.clone(), |k| k.name.to_owned())
            })
            .collect();
        out.push(format!("Parts: {}", names.join(", ")));
    }
    if !b.allowed_propellants.is_empty() {
        let names: Vec<String> = b.allowed_propellants.iter().map(|p| pretty(p)).collect();
        out.push(format!("Propellants: {}", names.join("; ")));
    }
    if let Some(t) = b.mass_limit_kg {
        out.push(format!("At most {:.0} t at launch", t / 1000.0));
    }
    if let Some(c) = b.budget {
        out.push(format!("Budget {c:.0}"));
    }
    if (m.laws.gravity_scale - 1.0).abs() > 1e-9 {
        out.push(format!("Gravity {:.2} × Earth's", m.laws.gravity_scale));
    }
    if (m.laws.air_density_scale - 1.0).abs() > 1e-9 {
        out.push(format!("Air {:.2} × Earth's", m.laws.air_density_scale));
    }
    if !b.allow_autopilot {
        out.push("No autopilot: fly it yourself".into());
    }
    out
}

#[must_use]
pub fn card(a: &Assignment) -> MissionCard {
    let m = &a.mission;
    MissionCard {
        id: a.id,
        title: m.title.clone(),
        brief: m.brief.clone(),
        goal: goal_words(&m.goal),
        judge: judge_words(&m.judge),
        rules: rule_words(m),
        deadline: m.deadline.clone(),
        hints: m.hints.clone(),
        autopilot: m.build.allow_autopilot,
        source: a.source.clone(),
        art: u32::try_from(m.content_hash() & 0xffff_ffff).unwrap_or(0),
    }
}

// ---- The mission builder's form --------------------------------------------------

/// A blank form: the first-orbit mission with no limits.
#[must_use]
pub fn blank_form() -> MissionForm {
    MissionForm {
        title: String::new(),
        brief: String::new(),
        goal: "reach_orbit".into(),
        altitude_km: 300.0,
        tolerance_km: 20.0,
        speed_m_s: 2_000.0,
        payload_kg: 500.0,
        judge: "pass_fail".into(),
        seconds: 600.0,
        allowed_parts: Vec::new(),
        allowed_propellants: Vec::new(),
        mass_limit_t: None,
        budget: None,
        gravity: 1.0,
        air: 1.0,
        deadline: None,
        hints: Vec::new(),
        autopilot: true,
    }
}

/// The form as a mission file, checked.
///
/// # Errors
/// What to fix, in the mission file's words.
pub fn mission_of(f: &MissionForm) -> Result<MissionFile, String> {
    let goal = match f.goal.as_str() {
        "reach_altitude" => Goal::ReachAltitude {
            altitude_m: f.altitude_km * 1000.0,
        },
        "reach_speed" => Goal::ReachSpeed {
            speed_m_s: f.speed_m_s,
        },
        "reach_orbit" => Goal::ReachOrbit {
            altitude_m: f.altitude_km * 1000.0,
            tolerance_m: f.tolerance_km * 1000.0,
        },
        "carry_payload" => Goal::CarryPayload {
            payload_kg: f.payload_kg,
            altitude_m: f.altitude_km * 1000.0,
            tolerance_m: f.tolerance_km * 1000.0,
        },
        other => return Err(format!("there is no goal {other}")),
    };
    let judge = match f.judge.as_str() {
        "pass_fail" => Judge::PassFail,
        "least_mass" => Judge::LeastMass,
        "fewest_parts" => Judge::FewestParts,
        "within_time" => Judge::WithinTime { seconds: f.seconds },
        other => return Err(format!("there is no judge {other}")),
    };
    let hints: Vec<String> = f
        .hints
        .iter()
        .map(|h| h.trim().to_owned())
        .filter(|h| !h.is_empty())
        .collect();
    let m = MissionFile {
        format: mission::FORMAT.into(),
        schema: mission::SCHEMA,
        title: f.title.trim().into(),
        brief: f.brief.trim().into(),
        build: Build {
            vehicle: Vehicle::Rocket,
            allowed_parts: f.allowed_parts.clone(),
            allowed_propellants: f.allowed_propellants.clone(),
            mass_limit_kg: f.mass_limit_t.map(|t| t * 1000.0),
            budget: f.budget,
            start_craft: None,
            allow_autopilot: f.autopilot,
        },
        place: Place {
            world: "compact".into(),
            body: "Earth".into(),
            site: "equator_pad".into(),
        },
        laws: Laws {
            gravity_scale: f.gravity,
            air_density_scale: f.air,
        },
        goal,
        judge,
        share: Share::Replay,
        hints,
        deadline: f
            .deadline
            .as_ref()
            .map(|d| d.trim().to_owned())
            .filter(|d| !d.is_empty()),
    };
    m.check().map_err(|e| e.to_string())?;
    Ok(m)
}

/// A mission back as the form, for editing a copy.
#[must_use]
pub fn form_of(m: &MissionFile) -> MissionForm {
    let mut f = blank_form();
    f.title.clone_from(&m.title);
    f.brief.clone_from(&m.brief);
    match m.goal {
        Goal::ReachAltitude { altitude_m } => {
            f.goal = "reach_altitude".into();
            f.altitude_km = altitude_m / 1000.0;
        }
        Goal::ReachSpeed { speed_m_s } => {
            f.goal = "reach_speed".into();
            f.speed_m_s = speed_m_s;
        }
        Goal::ReachOrbit {
            altitude_m,
            tolerance_m,
        } => {
            f.goal = "reach_orbit".into();
            f.altitude_km = altitude_m / 1000.0;
            f.tolerance_km = tolerance_m / 1000.0;
        }
        Goal::CarryPayload {
            payload_kg,
            altitude_m,
            tolerance_m,
        } => {
            f.goal = "carry_payload".into();
            f.payload_kg = payload_kg;
            f.altitude_km = altitude_m / 1000.0;
            f.tolerance_km = tolerance_m / 1000.0;
        }
    }
    f.judge = match m.judge {
        Judge::PassFail => "pass_fail",
        Judge::LeastMass => "least_mass",
        Judge::FewestParts => "fewest_parts",
        Judge::WithinTime { seconds } => {
            f.seconds = seconds;
            "within_time"
        }
    }
    .into();
    f.allowed_parts.clone_from(&m.build.allowed_parts);
    f.allowed_propellants
        .clone_from(&m.build.allowed_propellants);
    f.mass_limit_t = m.build.mass_limit_kg.map(|k| k / 1000.0);
    f.budget = m.build.budget;
    f.gravity = m.laws.gravity_scale;
    f.air = m.laws.air_density_scale;
    f.deadline.clone_from(&m.deadline);
    f.hints.clone_from(&m.hints);
    f.autopilot = m.build.allow_autopilot;
    f
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIRST_ORBIT: &str = include_str!("../../../../assets/missions/first_orbit.json");

    #[test]
    fn addresses_become_urls() {
        assert_eq!(
            base_url("192.168.1.10").unwrap(),
            "http://192.168.1.10:7878"
        );
        assert_eq!(base_url(" lab-pc:9000/ ").unwrap(), "http://lab-pc:9000");
        assert_eq!(
            base_url("https://school.example").unwrap(),
            "https://school.example:7878"
        );
        assert!(base_url("").is_err());
    }

    #[test]
    fn the_form_round_trips_a_mission() {
        let mut m = MissionFile::parse(FIRST_ORBIT).unwrap();
        // The form leaves the starting craft out: a teacher's mission starts
        // from an empty builder, and a pack carries its own craft.
        m.build.start_craft = None;
        let back = mission_of(&form_of(&m)).unwrap();
        assert_eq!(back.content_hash(), m.content_hash());
        let mut f = form_of(&m);
        f.title = " ".into();
        assert!(mission_of(&f).is_err());
        f = blank_form();
        f.title = "Hop".into();
        f.goal = "reach_altitude".into();
        f.altitude_km = 50.0;
        f.deadline = Some("2027-02-30".into());
        assert!(mission_of(&f).is_ok());
    }

    #[test]
    fn cards_say_the_rules_in_words() {
        let a = Assignment {
            id: 4,
            mission: MissionFile::parse(FIRST_ORBIT).unwrap(),
            start_craft: None,
            source: "server".into(),
        };
        let c = card(&a);
        assert_eq!(c.goal, "Orbit at 300 km, give or take 20 km");
        assert_eq!(
            c.rules,
            vec!["Propellants: oxygen and kerosene", "At most 80 t at launch"]
        );
    }

    #[test]
    fn the_queue_and_the_snapshot_survive_a_restart() {
        let dir = tempfile::tempdir().unwrap();
        let lib = Library::open(dir.path()).unwrap();
        let mut s = Settings::load(&lib);
        s.trust("ab");
        s.save(&lib).unwrap();
        assert_eq!(Settings::load(&lib).trusted_keys, vec!["ab".to_owned()]);
        assert!(queued(&lib).is_empty());
        let craft = sandbox_parts::kit::sounding_rocket();
        let snap = Snapshot {
            craft: craft.clone(),
            mission: None,
            gravity_scale: 1.0,
            air_density_scale: 1.0,
            seed: 5,
            inputs: vec![(0, 255, 0, 1)],
            rails: Vec::new(),
            end_tick: 600,
            autopilot_ticks: 0,
        };
        save_snapshot(&lib, &snap).unwrap();
        assert_eq!(load_snapshot(&lib).unwrap().end_tick, 600);
        clear_snapshot(&lib);
        assert!(load_snapshot(&lib).is_none());
        // Nothing listens on port 9: the run stays queued.
        let run = RunFile {
            format: sandbox_formats::run::FORMAT.into(),
            schema: 1,
            game_version: "t".into(),
            mission_hash: "1".into(),
            tables_hash: "2".into(),
            student: "A".into(),
            craft,
            seed: "5".into(),
            inputs: Vec::new(),
            rails: Vec::new(),
            end_tick: 600,
            end_hash: "3".into(),
            claimed_pass: false,
            autopilot_s: 0.0,
        };
        enqueue(
            &lib,
            &Queued {
                server: "http://127.0.0.1:9".into(),
                assignment: 1,
                run,
            },
        )
        .unwrap();
        assert_eq!(flush(&lib, "t", ""), 0);
        assert_eq!(queued(&lib).len(), 1);
    }

    #[test]
    fn packs_from_unknown_servers_are_refused() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("pack.json");
        std::fs::write(&p, "{}").unwrap();
        assert!(read_pack(&p, &[]).is_err());
    }
}
