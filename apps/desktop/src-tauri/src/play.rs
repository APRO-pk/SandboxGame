//! Goals and game: the idea bank and the player's own challenges, career
//! mode, the codex and badges, and block programs that fly the rocket.

use sandbox_core::flight::Flight;
use sandbox_core::rocket::Input;
use sandbox_game::blocks::{self, Block, Compare, Runner, Sensor, Sensors};
use sandbox_game::career::{self, Career};
use sandbox_game::codex::{self, Profile};
use sandbox_game::ideas;
use sandbox_sim::Session;

use super::{SharedState, lock};
use crate::classroom::{self, Assignment};
use crate::files::Library;
use crate::ipc::{
    BadgeView, CareerView, ChallengeRow, CodexView, ContractView, GameState, IdeaView, MissionForm,
    NameArg, PageView, ProgramBlock, ProgramView, SaveChallenge, Screen, Unlock,
};

/// Seconds per frame while a program flies (it holds warp at 1).
const PROGRAM_STEP_S: f64 = 1.0 / 60.0;

/// Ids for the player's own missions, so they never clash with a school's.
const OWN_ID: i64 = -1;
const CAREER_ID: i64 = -2;

#[derive(Default)]
pub struct Play {
    pub career: Option<Career>,
    pub profile: Profile,
    /// The last thing the career did, for the panel.
    pub last: Option<String>,
    /// Unlocks not yet shown.
    pub unlocks: Vec<Unlock>,
    pub program: Vec<ProgramBlock>,
    pub runner: Option<Runner>,
    /// "blocks" or "text".
    pub mode: String,
    pub text: String,
    pub script: Option<sandbox_script::lang::Script>,
    pub script_log: Vec<String>,
    pub script_error: Option<String>,
    /// What this flight has already counted.
    pub marks: Marks,
    /// The Vehicles screen's run has been counted.
    pub vehicle_counted: bool,
}

#[derive(Clone, Copy, Default)]
pub struct Marks {
    pub space: bool,
    pub orbit: bool,
    pub max_q: bool,
    pub broke: bool,
    pub staged: bool,
    pub program: bool,
    pub paid: bool,
    peak_q: f64,
}

impl Play {
    /// Loads the career and profile from the library.
    pub fn load(lib: &Library) -> Self {
        let read = |n: &str| {
            lib.dir("game")
                .ok()
                .and_then(|d| std::fs::read(d.join(n)).ok())
        };
        Play {
            career: read("career.json").and_then(|b| serde_json::from_slice(&b).ok()),
            profile: read("profile.json")
                .and_then(|b| serde_json::from_slice(&b).ok())
                .unwrap_or_default(),
            program: blocks::example().iter().map(block_view).collect(),
            mode: "blocks".into(),
            text: sandbox_script::lang::EXAMPLE.into(),
            ..Play::default()
        }
    }

    fn save(&self, lib: Option<&Library>) {
        let Some(lib) = lib else { return };
        let Ok(dir) = lib.dir("game") else { return };
        if let Ok(b) = serde_json::to_vec_pretty(&self.profile) {
            let _ = Library::write_atomic(&dir.join("profile.json"), &b);
        }
        match &self.career {
            Some(c) => {
                if let Ok(b) = serde_json::to_vec_pretty(c) {
                    let _ = Library::write_atomic(&dir.join("career.json"), &b);
                }
            }
            None => {
                let _ = std::fs::remove_file(dir.join("career.json"));
            }
        }
    }

    /// Counts an event, queues what it unlocked, and saves.
    pub fn record(&mut self, event: &str, lib: Option<&Library>) {
        let Ok(u) = self.profile.record(event) else {
            return;
        };
        for id in u.pages {
            if let Some(p) = codex::PAGES.iter().find(|p| p.id == id) {
                self.unlocks.push(Unlock {
                    kind: "page".into(),
                    title: p.title.into(),
                });
            }
        }
        for id in u.badges {
            if let Some(b) = codex::BADGES.iter().find(|b| b.id == id) {
                self.unlocks.push(Unlock {
                    kind: "badge".into(),
                    title: b.title.into(),
                });
            }
        }
        self.save(lib);
    }
}

/// Records an event on the shared state.
pub fn record(s: &mut super::Shared, event: &str) {
    let lib = s.library.as_ref();
    s.play.record(event, lib);
}

/// At launch: counts it, charges the career, and starts a fresh flight's marks.
pub fn on_launch(s: &mut super::Shared, cost: f64, night: bool) -> Result<(), String> {
    if let Some(c) = s.play.career.as_mut()
        && s.class.active.as_ref().is_some_and(|a| a.id == CAREER_ID)
    {
        let e = c.launch(cost)?;
        s.play.last = Some(e.text);
    }
    s.play.marks = Marks::default();
    s.play.marks.paid = true;
    record(s, "launch");
    if night {
        record(s, "night_launch");
    }
    let lib = s.library.as_ref();
    s.play.save(lib);
    Ok(())
}

/// What the program wants this frame, if one is running.
pub fn program_input(play: &mut Play, x: &mut Session) -> Option<Input> {
    if let Some(sc) = play.script.as_mut() {
        if x.warp() != 1 {
            let _ = x.set_warp(1);
        }
        let s = sensors(&x.flight);
        let f = &x.flight;
        let mass: f64 = f
            .vehicle
            .bodies
            .iter()
            .zip(&f.attached)
            .filter(|(_, a)| **a)
            .map(|(b, _)| b.mass_kg())
            .sum();
        let r = sandbox_script::lang::Readings {
            time_s: f.tick.seconds(),
            altitude_m: s.altitude_m,
            speed_m_s: s.speed_m_s,
            vertical_speed_m_s: s.vertical_speed_m_s,
            apoapsis_m: s.apoapsis_m,
            periapsis_m: s.periapsis_m,
            thrust_n: s.thrust_n,
            mass_kg: mass,
        };
        let out = sc.tick(r);
        play.script_log.clone_from(&sc.log);
        return match out {
            Ok(i) => Some(i),
            Err(e) => {
                play.script_error = Some(e.to_string());
                play.script = None;
                Some(Input::default())
            }
        };
    }
    let r = play.runner.as_mut()?;
    if x.warp() != 1 {
        let _ = x.set_warp(1);
    }
    Some(r.step(&sensors(&x.flight)))
}

fn sensors(f: &Flight) -> Sensors {
    let r = &f.readout;
    let (lo, hi) = f.apsides_altitude_m().unwrap_or((0.0, 0.0));
    Sensors {
        altitude_m: r.altitude_m,
        speed_m_s: r.speed_m_s,
        vertical_speed_m_s: r.vertical_speed_m_s,
        apoapsis_m: hi,
        periapsis_m: lo,
        thrust_n: r.thrust_n,
    }
}

/// After a frame: counts what the flight did and pays out a met contract.
pub fn after_frame(s: &mut super::Shared, staged: bool) {
    let Some(x) = s.session.as_ref() else { return };
    let f = &x.flight;
    let q = f.readout.dynamic_pressure_pa;
    let alt = f.readout.altitude_m;
    let phase = crate::game::phase(f, false);
    let broke = matches!(f.status, sandbox_core::flight::Status::BrokeUp);
    let m = &mut s.play.marks;
    m.peak_q = m.peak_q.max(q);
    let mut events: Vec<&str> = Vec::new();
    if !m.max_q && m.peak_q > 5_000.0 && q < 0.8 * m.peak_q {
        m.max_q = true;
        events.push("max_q");
    }
    if !m.space && alt > 100_000.0 {
        m.space = true;
        events.push("space");
    }
    if !m.orbit && phase == crate::ipc::Phase::Orbit {
        m.orbit = true;
        events.push("orbit");
    }
    if !m.broke && broke {
        m.broke = true;
        events.push("broke_up");
    }
    if !m.staged && staged {
        m.staged = true;
        events.push("staged");
    }
    let flying_text = s.play.script.is_some() && alt > 70_000.0;
    if !m.program
        && (s.play.runner.as_ref().is_some_and(Runner::finished) || flying_text)
        && alt > 1_000.0
    {
        m.program = true;
        events.push("program_flew");
    }
    let contract_met = s.class.active.as_ref().is_some_and(|a| a.id == CAREER_ID)
        && s.class.tracker.as_ref().is_some_and(|t| t.met())
        && s.play.career.as_ref().is_some_and(|c| c.active.is_some());
    if contract_met {
        if let Some(c) = s.play.career.as_mut()
            && let Ok(e) = c.complete()
        {
            s.play.last = Some(e.text);
        }
        s.class.active = None;
        events.push("contract_done");
    }
    for e in events {
        record(s, e);
    }
}

fn block_view(b: &Block) -> ProgramBlock {
    let mut v = ProgramBlock {
        kind: String::new(),
        a: 0.0,
        b: 0.0,
        c: 0.0,
        d: 0.0,
        sensor: "altitude_km".into(),
        compare: "above".into(),
    };
    match *b {
        Block::Throttle { percent } => {
            v.kind = "throttle".into();
            v.a = percent;
        }
        Block::Pitch { degrees } => {
            v.kind = "pitch".into();
            v.a = degrees;
        }
        Block::PitchOverHeight {
            from_km,
            to_km,
            from_degrees,
            to_degrees,
        } => {
            v.kind = "pitch_over_height".into();
            (v.a, v.b, v.c, v.d) = (from_km, to_km, from_degrees, to_degrees);
        }
        Block::Stage => v.kind = "stage".into(),
        Block::Wait { seconds } => {
            v.kind = "wait".into();
            v.a = seconds;
        }
        Block::WaitUntil {
            sensor,
            compare,
            value,
        } => {
            v.kind = "wait_until".into();
            v.a = value;
            v.sensor = sensor_name(sensor).into();
            v.compare = if compare == Compare::Above {
                "above"
            } else {
                "below"
            }
            .into();
        }
        Block::End => v.kind = "end".into(),
    }
    v
}

const SENSORS: [(Sensor, &str); 7] = [
    (Sensor::Time, "time"),
    (Sensor::AltitudeKm, "altitude_km"),
    (Sensor::SpeedMS, "speed_m_s"),
    (Sensor::VerticalSpeedMS, "vertical_speed_m_s"),
    (Sensor::ApoapsisKm, "apoapsis_km"),
    (Sensor::PeriapsisKm, "periapsis_km"),
    (Sensor::ThrustKn, "thrust_kn"),
];

fn sensor_name(s: Sensor) -> &'static str {
    SENSORS
        .iter()
        .find(|(x, _)| *x == s)
        .map_or("time", |p| p.1)
}

/// The editor's blocks as a program.
///
/// # Errors
/// An unknown block or sensor, with its number.
pub fn program_of(v: &[ProgramBlock]) -> Result<Vec<Block>, String> {
    let mut out = Vec::new();
    for (i, b) in v.iter().enumerate() {
        let n = i + 1;
        out.push(match b.kind.as_str() {
            "throttle" => Block::Throttle { percent: b.a },
            "pitch" => Block::Pitch { degrees: b.a },
            "pitch_over_height" => Block::PitchOverHeight {
                from_km: b.a,
                to_km: b.b,
                from_degrees: b.c,
                to_degrees: b.d,
            },
            "stage" => Block::Stage,
            "wait" => Block::Wait { seconds: b.a },
            "wait_until" => Block::WaitUntil {
                sensor: SENSORS
                    .iter()
                    .find(|(_, n)| *n == b.sensor)
                    .map(|p| p.0)
                    .ok_or(format!("block {n}: no such reading"))?,
                compare: match b.compare.as_str() {
                    "above" => Compare::Above,
                    "below" => Compare::Below,
                    _ => return Err(format!("block {n}: above or below")),
                },
                value: b.a,
            },
            "end" => Block::End,
            _ => return Err(format!("block {n}: no such block")),
        });
    }
    blocks::check(&out)?;
    Ok(out)
}

fn contract_view(c: &career::Contract) -> ContractView {
    ContractView {
        idea: c.idea.clone(),
        title: c.title.clone(),
        level: c.level,
        brief: c.brief.clone(),
        reward: career::credits(c.reward),
        reputation: c.reputation,
    }
}

fn career_view(p: &Play) -> Option<CareerView> {
    let c = p.career.as_ref()?;
    let active = c.active.as_ref().and_then(|id| {
        c.offers()
            .into_iter()
            .chain(std::iter::once_with(|| contract_for(c, id)).flatten())
            .find(|o| &o.idea == id)
    });
    Some(CareerView {
        agency: c.agency.clone(),
        funds: career::credits(c.funds),
        reputation: c.reputation,
        level: c.level(),
        launches: c.launches,
        completed: u32::try_from(c.completed.len()).unwrap_or(u32::MAX),
        active: active.as_ref().map(contract_view),
        offers: c.offers().iter().map(contract_view).collect(),
        bankrupt: c.bankrupt(career::CHEAPEST_LAUNCH),
        last: p.last.clone(),
    })
}

fn contract_for(c: &Career, id: &str) -> Option<career::Contract> {
    let mut probe = c.clone();
    probe.active = None;
    probe.accept(id).ok()
}

fn codex_view(p: &Profile) -> CodexView {
    CodexView {
        pages: codex::PAGES
            .iter()
            .map(|pg| PageView {
                id: pg.id.into(),
                title: pg.title.into(),
                topic: pg.topic.into(),
                body: if p.has_page(pg) {
                    pg.body.into()
                } else {
                    String::new()
                },
                formula: if p.has_page(pg) {
                    pg.formula.into()
                } else {
                    String::new()
                },
                unlocked: p.has_page(pg),
                how: unlock_words(pg.unlocked_by).into(),
            })
            .collect(),
        badges: codex::BADGES
            .iter()
            .map(|b| BadgeView {
                id: b.id.into(),
                title: b.title.into(),
                description: b.description.into(),
                progress: p.count(b.event).min(b.times),
                times: b.times,
                earned: p.has_badge(b),
            })
            .collect(),
    }
}

/// How a locked page is opened, in words.
fn unlock_words(event: &str) -> &'static str {
    match event {
        "launch" => "Launch a rocket",
        "max_q" => "Fly through the hardest push of the air",
        "space" => "Reach space (100 km)",
        "orbit" => "Reach orbit",
        "broke_up" => "Break a rocket apart",
        "staged" => "Drop a stage in flight",
        "lab_reaction" => "Run an experiment in the lab",
        "lab_propellant" => "Keep a propellant from the workshop",
        "satellite_run" => "Run a satellite",
        "docked" => "Dock in orbit",
        "flew_aircraft" => "Fly an aircraft",
        "rover_arrived" => "Drive a rover to the flag",
        "compared_rules" => "Compare your rules with the real ones",
        "solar_system" => "Open the Solar System",
        "night_launch" => "Launch at night",
        "contract_done" => "Finish a contract",
        "program_flew" => "Fly a block program",
        "own_mission" => "Play your own challenge",
        _ => "Keep playing",
    }
}

fn challenges(lib: Option<&Library>) -> Vec<ChallengeRow> {
    let Some(dir) = lib.and_then(|l| l.dir("challenges").ok()) else {
        return Vec::new();
    };
    let mut out: Vec<ChallengeRow> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let name = e.path().file_stem()?.to_str()?.to_string();
            let form: MissionForm = serde_json::from_slice(&std::fs::read(e.path()).ok()?).ok()?;
            Some(ChallengeRow { name, form })
        })
        .collect();
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

pub fn state(s: &super::Shared) -> GameState {
    let active = s
        .class
        .active
        .as_ref()
        .filter(|a| a.id < 0)
        .map(|a| a.mission.title.clone());
    state_of(&s.play, s.library.as_ref(), active)
}

fn state_of(play: &Play, lib: Option<&Library>, active: Option<String>) -> GameState {
    GameState {
        ideas: ideas::all()
            .iter()
            .map(|i| IdeaView {
                id: i.id.clone(),
                title: i.title.clone(),
                topic: i.topic.clone(),
                level: i.level,
                brief: i.brief.clone(),
                form: classroom::form_of(&i.mission()),
            })
            .collect(),
        challenges: challenges(lib),
        career: career_view(play),
        codex: codex_view(&play.profile),
        program: ProgramView {
            blocks: play.program.clone(),
            mode: play.mode.clone(),
            text: play.text.clone(),
            log: play.script_log.clone(),
            error: play.script_error.clone(),
            running: play.runner.is_some() || play.script.is_some(),
            finished: play.runner.as_ref().is_some_and(Runner::finished),
        },
        active,
    }
}

/// Makes `mission` the one being flown and opens the builder.
fn fly(
    s: &mut super::Shared,
    id: i64,
    mission: sandbox_formats::mission::MissionFile,
    source: &str,
) {
    s.class.replay = None;
    s.session = None;
    s.screen = Screen::Build;
    s.class.active = Some(Assignment {
        id,
        mission,
        start_craft: None,
        source: source.into(),
    });
}

#[tauri::command]
pub fn game_state(state: tauri::State<'_, SharedState>) -> Result<GameState, String> {
    Ok(self::state(&*lock(&state)?))
}

/// Plays a mission made in the goal editor (or an idea, unchanged).
#[tauri::command]
pub fn play_challenge(
    state: tauri::State<'_, SharedState>,
    args: MissionForm,
) -> Result<GameState, String> {
    let m = classroom::mission_of(&args)?;
    let mut s = lock(&state)?;
    fly(&mut s, OWN_ID, m, "own");
    record(&mut s, "own_mission");
    Ok(self::state(&s))
}

#[tauri::command]
pub fn challenge_save(
    state: tauri::State<'_, SharedState>,
    args: SaveChallenge,
) -> Result<GameState, String> {
    classroom::mission_of(&args.form)?;
    let s = lock(&state)?;
    let lib = s.library.as_ref().ok_or("there is nowhere to save")?;
    if !crate::files::valid_name(&args.name) {
        return Err("use letters, numbers, spaces and - _ only".into());
    }
    let b = serde_json::to_vec_pretty(&args.form).map_err(|e| e.to_string())?;
    Library::write_atomic(
        &lib.dir("challenges")
            .map_err(|e| format!("{e:?}"))?
            .join(format!("{}.json", args.name)),
        &b,
    )
    .map_err(|e| format!("{e:?}"))?;
    Ok(self::state(&s))
}

#[tauri::command]
pub fn challenge_delete(
    state: tauri::State<'_, SharedState>,
    args: NameArg,
) -> Result<GameState, String> {
    let s = lock(&state)?;
    if let Some(lib) = s.library.as_ref()
        && crate::files::valid_name(&args.name)
        && let Ok(d) = lib.dir("challenges")
    {
        let _ = std::fs::remove_file(d.join(format!("{}.json", args.name)));
    }
    Ok(self::state(&s))
}

#[tauri::command]
pub fn career_start(
    state: tauri::State<'_, SharedState>,
    args: NameArg,
) -> Result<GameState, String> {
    let mut s = lock(&state)?;
    let name = if args.name.trim().is_empty() {
        "My space agency"
    } else {
        args.name.trim()
    };
    s.play.career = Some(Career::new(name));
    s.play.last = Some(format!(
        "{name} opens with {} credits.",
        career::credits(career::START_FUNDS)
    ));
    let lib = s.library.as_ref();
    s.play.save(lib);
    Ok(self::state(&s))
}

#[tauri::command]
pub fn career_accept(
    state: tauri::State<'_, SharedState>,
    args: NameArg,
) -> Result<GameState, String> {
    let mut s = lock(&state)?;
    let c = s.play.career.as_mut().ok_or("start a career first")?;
    let contract = c.accept(&args.name)?;
    let idea = ideas::find(&contract.idea).ok_or("no such contract")?;
    s.play.last = Some(format!(
        "Accepted: {}. It pays {} when the goal is met.",
        contract.title,
        career::credits(contract.reward)
    ));
    let lib = s.library.as_ref();
    s.play.save(lib);
    fly(&mut s, CAREER_ID, idea.mission(), "career");
    Ok(self::state(&s))
}

#[tauri::command]
pub fn career_abandon(state: tauri::State<'_, SharedState>) -> Result<GameState, String> {
    let mut s = lock(&state)?;
    if let Some(c) = s.play.career.as_mut() {
        c.abandon();
        s.play.last = Some("Contract given up. No money back for launches.".into());
    }
    if s.class.active.as_ref().is_some_and(|a| a.id == CAREER_ID) {
        s.class.active = None;
        s.class.tracker = None;
    }
    let lib = s.library.as_ref();
    s.play.save(lib);
    Ok(self::state(&s))
}

#[tauri::command]
pub fn career_end(state: tauri::State<'_, SharedState>) -> Result<GameState, String> {
    let mut s = lock(&state)?;
    s.play.career = None;
    s.play.last = None;
    if s.class.active.as_ref().is_some_and(|a| a.id == CAREER_ID) {
        s.class.active = None;
        s.class.tracker = None;
    }
    let lib = s.library.as_ref();
    s.play.save(lib);
    Ok(self::state(&s))
}

#[tauri::command]
pub fn program_set(
    state: tauri::State<'_, SharedState>,
    args: ProgramView,
) -> Result<GameState, String> {
    program_of(&args.blocks)?;
    if args.mode == "text" {
        sandbox_script::lang::Script::parse(&args.text, 1).map_err(|e| e.to_string())?;
    }
    let mut s = lock(&state)?;
    s.play.program = args.blocks;
    s.play.mode = if args.mode == "text" {
        "text"
    } else {
        "blocks"
    }
    .into();
    s.play.text = args.text;
    Ok(self::state(&s))
}

/// Runs the program on the flight: launch first, then run.
#[tauri::command]
pub fn program_run(state: tauri::State<'_, SharedState>) -> Result<GameState, String> {
    let mut s = lock(&state)?;
    let p = program_of(&s.play.program)?;
    let script = if s.play.mode == "text" {
        Some(sandbox_script::lang::Script::parse(&s.play.text, 1).map_err(|e| e.to_string())?)
    } else {
        None
    };
    let x = s
        .session
        .as_mut()
        .ok_or("launch first, then run the program")?;
    if !matches!(
        x.flight.status,
        sandbox_core::flight::Status::OnPad | sandbox_core::flight::Status::Flying
    ) {
        return Err("this flight is over: launch again".into());
    }
    x.pilot = sandbox_sim::Pilot::Manual;
    let _ = x.set_warp(1);
    if script.is_some() {
        s.play.runner = None;
    } else {
        s.play.runner = Some(Runner::new(p, PROGRAM_STEP_S)?);
    }
    s.play.script = script;
    s.play.script_log.clear();
    s.play.script_error = None;
    s.play.marks.program = false;
    s.screen = Screen::Flight;
    Ok(self::state(&s))
}

#[tauri::command]
pub fn program_stop(state: tauri::State<'_, SharedState>) -> Result<GameState, String> {
    let mut s = lock(&state)?;
    s.play.runner = None;
    s.play.script = None;
    s.manual.throttle = 0;
    Ok(self::state(&s))
}

/// Unlocks since the last call.
#[tauri::command]
pub fn unlocks(state: tauri::State<'_, SharedState>) -> Result<Vec<Unlock>, String> {
    Ok(std::mem::take(&mut lock(&state)?.play.unlocks))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_example_program_round_trips_through_the_editor() {
        let v: Vec<ProgramBlock> = blocks::example().iter().map(block_view).collect();
        assert_eq!(program_of(&v).expect("valid"), blocks::example());
    }

    #[test]
    fn a_bad_block_is_named() {
        let mut v: Vec<ProgramBlock> = blocks::example().iter().map(block_view).collect();
        v[1].kind = "jump".into();
        assert_eq!(program_of(&v), Err("block 2: no such block".into()));
    }

    #[test]
    fn every_idea_makes_a_valid_form() {
        for i in ideas::all() {
            let f = classroom::form_of(&i.mission());
            classroom::mission_of(&f).unwrap_or_else(|e| panic!("{}: {e}", i.id));
        }
    }

    #[test]
    fn events_unlock_pages_and_queue_a_note() {
        let mut p = Play::default();
        p.record("launch", None);
        assert!(!p.unlocks.is_empty());
        let v = codex_view(&p.profile);
        assert!(v.pages.iter().any(|pg| pg.unlocked));
        assert!(v.pages.iter().any(|pg| !pg.unlocked && pg.body.is_empty()));
    }

    #[test]
    fn the_example_text_program_flies_a_template_to_space() {
        let t = sandbox_chem::Tables::builtin().expect("tables");
        let a =
            sandbox_parts::assemble(&sandbox_parts::kit::kerosene_orbiter(), &t).expect("craft");
        let mut x = Session::new(a.vehicle, 7);
        let mut p = Play {
            script: Some(
                sandbox_script::lang::Script::parse(sandbox_script::lang::EXAMPLE, 1)
                    .expect("parse"),
            ),
            ..Play::default()
        };
        let mut top = 0.0_f64;
        for _ in 0..(60 * 400) {
            let i = program_input(&mut p, &mut x).expect("input");
            x.frame(i);
            top = top.max(x.flight.readout.altitude_m);
            if x.flight.readout.altitude_m > 150_000.0 {
                break;
            }
        }
        assert_eq!(p.script_error, None);
        assert!(
            top > 100_000.0,
            "reached only {top:.0} m; log {:?}",
            p.script_log
        );
        assert!(
            p.script_log.iter().any(|l| l.starts_with("staged at")),
            "{:?}",
            p.script_log
        );
    }

    /// With `UPDATE_FIXTURES=1`, saves a game state for the visual tests.
    #[test]
    fn game_fixture() {
        let mut p = Play {
            career: Some(Career::new("Indus Rocketry")),
            program: blocks::example().iter().map(block_view).collect(),
            mode: "blocks".into(),
            text: sandbox_script::lang::EXAMPLE.into(),
            ..Play::default()
        };
        for e in [
            "launch",
            "launch",
            "space",
            "staged",
            "max_q",
            "lab_reaction",
            "launch",
        ] {
            p.record(e, None);
        }
        p.last = Some("Indus Rocketry opens with 600 000 credits.".into());
        let g = state_of(&p, None, None);
        assert_eq!(g.ideas.len(), ideas::all().len());
        if std::env::var_os("UPDATE_FIXTURES").is_some() {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../ui/tests/visual/fixtures/game.json");
            std::fs::write(path, serde_json::to_vec_pretty(&g).expect("json")).expect("write");
        }
    }

    #[test]
    fn a_career_shows_its_offers_and_active_contract() {
        let mut p = Play {
            career: Some(Career::new("Test")),
            ..Play::default()
        };
        let first = career_view(&p).expect("career").offers[0].idea.clone();
        p.career
            .as_mut()
            .expect("career")
            .accept(&first)
            .expect("accept");
        let v = career_view(&p).expect("career");
        assert_eq!(v.active.expect("active").idea, first);
    }
}
