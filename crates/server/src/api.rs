//! The HTTP API, JSON in and out. Students send their token and teachers
//! the teacher key, each as `Authorization: Bearer ...`.

use crate::db::{AssignmentInfo, ClassInfo, Db, GalleryEntry, MissionInfo, Student};
use crate::{random_code, random_hex, stamp};
use axum::extract::{DefaultBodyLimit, Path, Query, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use ed25519_dalek::{Signer, SigningKey};
use sandbox_chem::Tables;
use sandbox_class::Outcome;
use sandbox_class::controls::Controls;
use sandbox_class::feasible::{self, Feasibility};
use sandbox_class::results::{self, RunRecord, Summary};
use sandbox_formats::craft::CraftFile;
use sandbox_formats::mission::MissionFile;
use sandbox_formats::pack::{self, PackFile, PackMission};
use sandbox_formats::run::RunFile;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::Semaphore;

/// The largest request body: a run file (2 MB) with room to spare.
pub const MAX_BODY: usize = 3 * 1024 * 1024;
/// The name the server answers `hello` with, so the app knows it found one.
pub const SERVER_NAME: &str = "sandbox-school";

pub mod library;
pub mod v2;

pub struct AppState {
    pub db: Db,
    pub tables: Tables,
    pub key: SigningKey,
    pub teacher_key: String,
    /// Flights flown at once; the rest wait their turn.
    pub flights: Semaphore,
    pub utc_offset_min: i32,
}

type Shared = Arc<AppState>;

/// An error the app shows as it is.
pub struct ApiError(pub StatusCode, pub String);

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.0, Json(serde_json::json!({ "error": self.1 }))).into_response()
    }
}

fn bad(msg: impl Into<String>) -> ApiError {
    ApiError(StatusCode::BAD_REQUEST, msg.into())
}

fn missing(what: &str) -> ApiError {
    ApiError(StatusCode::NOT_FOUND, format!("there is no such {what}"))
}

fn internal(e: impl std::fmt::Display) -> ApiError {
    ApiError(StatusCode::INTERNAL_SERVER_ERROR, e.to_string())
}

type Reply<T> = Result<Json<T>, ApiError>;

fn bearer(h: &HeaderMap) -> Option<&str> {
    h.get(header::AUTHORIZATION)?
        .to_str()
        .ok()?
        .strip_prefix("Bearer ")
}

fn teacher(s: &AppState, h: &HeaderMap) -> Result<(), ApiError> {
    match bearer(h) {
        Some(k) if crate::same(k, &s.teacher_key) => Ok(()),
        _ => Err(ApiError(
            StatusCode::UNAUTHORIZED,
            "this needs the teacher key".into(),
        )),
    }
}

fn student(s: &AppState, h: &HeaderMap) -> Result<Student, ApiError> {
    bearer(h)
        .and_then(|t| s.db.student_by_token(t))
        .ok_or_else(|| {
            ApiError(
                StatusCode::UNAUTHORIZED,
                "join the class again: this computer's sign-in is not known".into(),
            )
        })
}

/// Runs CPU work (flying a run, the feasibility check) off the network
/// threads, a few at a time.
async fn fly<T: Send + 'static>(
    s: &Shared,
    work: impl FnOnce(&AppState) -> T + Send + 'static,
) -> Result<T, ApiError> {
    let _slot = s.flights.acquire().await.map_err(internal)?;
    let state = Arc::clone(s);
    tokio::task::spawn_blocking(move || work(&state))
        .await
        .map_err(internal)
}

pub fn router(state: Shared) -> Router {
    Router::new()
        .route("/api/hello", get(hello))
        .route("/api/join", post(join))
        .route("/api/me/assignments", get(my_assignments))
        .route("/api/me/runs", get(my_runs).post(hand_in))
        .route("/api/classes", get(classes).post(new_class))
        .route("/api/classes/{id}/roster", get(roster))
        .route("/api/classes/{id}/assignments", get(class_assignments))
        .route("/api/classes/{id}/pack", get(class_pack))
        .route("/api/missions", get(missions).post(new_mission))
        .route("/api/missions/check", post(check_mission))
        .route("/api/assignments", post(assign))
        .route("/api/assignments/{id}", get(assignment))
        .route("/api/assignments/{id}/summary", get(summary))
        .route("/api/assignments/{id}/results.csv", get(results_csv))
        .route("/api/runs/{id}", get(run))
        .route("/api/me/controls", get(my_controls))
        .route("/api/me/gallery", get(my_gallery).post(share))
        .route(
            "/api/classes/{id}/controls",
            get(class_controls).post(set_class_controls),
        )
        .route("/api/classes/{id}/gallery", get(class_gallery))
        .route("/api/gallery/{id}/hide", post(hide_entry))
        .merge(v2::routes())
        .merge(library::routes())
        .layer(DefaultBodyLimit::max(MAX_BODY))
        .with_state(state)
}

#[derive(Serialize, Deserialize)]
pub struct Hello {
    pub server: String,
    pub version: String,
    pub public_key: String,
}

async fn hello(State(s): State<Shared>) -> Json<Hello> {
    Json(Hello {
        server: SERVER_NAME.into(),
        version: env!("CARGO_PKG_VERSION").into(),
        public_key: crate::public_key_hex(&s.key),
    })
}

#[derive(Serialize, Deserialize)]
pub struct JoinRequest {
    pub code: String,
    pub name: String,
}

#[derive(Serialize, Deserialize)]
pub struct Joined {
    pub token: String,
    pub student: String,
    pub class_name: String,
    pub class_code: String,
    /// The key the class's mission packs are signed with.
    pub public_key: String,
}

async fn join(State(s): State<Shared>, Json(j): Json<JoinRequest>) -> Reply<Joined> {
    let name = j.name.split_whitespace().collect::<Vec<_>>().join(" ");
    let n = name.chars().count();
    if n == 0 || n > sandbox_formats::run::MAX_NAME_CHARS {
        return Err(bad("type your name: 1 to 60 letters"));
    }
    let code = j.code.trim().to_uppercase();
    let class = s.db.class_by_code(&code).ok_or_else(|| {
        bad(format!(
            "no class has the code {code}: check it with your teacher"
        ))
    })?;
    let token = random_hex(32);
    let st =
        s.db.join(class.id, &name, &token, &stamp(s.utc_offset_min))
            .map_err(internal)?;
    Ok(Json(Joined {
        token,
        student: st.name,
        class_name: class.name,
        class_code: class.code,
        public_key: crate::public_key_hex(&s.key),
    }))
}

async fn my_controls(State(s): State<Shared>, h: HeaderMap) -> Reply<Controls> {
    let me = student(&s, &h)?;
    Ok(Json(s.db.controls(me.class_id)))
}

async fn my_gallery(State(s): State<Shared>, h: HeaderMap) -> Reply<Vec<GalleryEntry>> {
    let me = student(&s, &h)?;
    if !s.db.controls(me.class_id).sharing {
        return Err(bad("your teacher has the class gallery switched off"));
    }
    s.db.gallery(me.class_id, false).map(Json).map_err(internal)
}

#[derive(Serialize, Deserialize)]
pub struct Share {
    pub name: String,
    pub note: String,
    pub craft: CraftFile,
}

/// The most designs one class's gallery keeps.
pub const GALLERY_MAX: usize = 500;

async fn share(State(s): State<Shared>, h: HeaderMap, Json(b): Json<Share>) -> Reply<Created> {
    let me = student(&s, &h)?;
    if !s.db.controls(me.class_id).sharing {
        return Err(bad("your teacher has the class gallery switched off"));
    }
    let name = b.name.trim();
    if name.is_empty() || name.chars().count() > 40 || b.note.chars().count() > 280 {
        return Err(bad("a name is 1 to 40 characters and a note at most 280"));
    }
    if b.craft.parts.is_empty() || b.craft.parts.len() > 500 {
        return Err(bad("a design has 1 to 500 parts"));
    }
    if s.db.gallery(me.class_id, true).map_err(internal)?.len() >= GALLERY_MAX {
        return Err(bad(
            "the class gallery is full: ask your teacher to tidy it",
        ));
    }
    let id =
        s.db.share(&me, name, b.note.trim(), &b.craft, &stamp(s.utc_offset_min))
            .map_err(internal)?;
    Ok(Json(Created { id }))
}

async fn class_controls(
    State(s): State<Shared>,
    h: HeaderMap,
    Path(id): Path<i64>,
) -> Reply<Controls> {
    teacher(&s, &h)?;
    s.db.class(id).ok_or_else(|| missing("class"))?;
    Ok(Json(s.db.controls(id)))
}

async fn set_class_controls(
    State(s): State<Shared>,
    h: HeaderMap,
    Path(id): Path<i64>,
    Json(c): Json<Controls>,
) -> Reply<Controls> {
    teacher(&s, &h)?;
    s.db.class(id).ok_or_else(|| missing("class"))?;
    c.check().map_err(bad)?;
    s.db.set_controls(id, &c).map_err(internal)?;
    Ok(Json(c))
}

async fn class_gallery(
    State(s): State<Shared>,
    h: HeaderMap,
    Path(id): Path<i64>,
) -> Reply<Vec<GalleryEntry>> {
    teacher(&s, &h)?;
    s.db.gallery(id, true).map(Json).map_err(internal)
}

#[derive(Serialize, Deserialize)]
pub struct Hide {
    pub hidden: bool,
}

async fn hide_entry(
    State(s): State<Shared>,
    h: HeaderMap,
    Path(id): Path<i64>,
    Json(b): Json<Hide>,
) -> Reply<Hide> {
    teacher(&s, &h)?;
    if !s.db.hide(id, b.hidden).map_err(internal)? {
        return Err(missing("design"));
    }
    Ok(Json(b))
}

async fn my_assignments(State(s): State<Shared>, h: HeaderMap) -> Reply<Vec<AssignmentInfo>> {
    let me = student(&s, &h)?;
    s.db.assignments(me.class_id).map(Json).map_err(internal)
}

#[derive(Deserialize)]
pub struct ForAssignment {
    pub assignment: i64,
}

async fn my_runs(
    State(s): State<Shared>,
    h: HeaderMap,
    Query(q): Query<ForAssignment>,
) -> Reply<Vec<RunRecord>> {
    let me = student(&s, &h)?;
    s.db.runs(q.assignment, Some(me.id))
        .map(Json)
        .map_err(internal)
}

#[derive(Serialize, Deserialize)]
pub struct HandIn {
    pub assignment: i64,
    pub run: RunFile,
}

#[derive(Serialize, Deserialize)]
pub struct Marked {
    pub id: i64,
    pub outcome: Outcome,
}

async fn hand_in(
    State(s): State<Shared>,
    h: HeaderMap,
    Json(mut r): Json<HandIn>,
) -> Reply<Marked> {
    let me = student(&s, &h)?;
    let a =
        s.db.assignment(r.assignment)
            .filter(|a| a.class_id == me.class_id)
            .ok_or_else(|| missing("assignment in your class"))?;
    // The name on the run is the name the student joined with.
    r.run.student.clone_from(&me.name);
    let run = r.run;
    let (outcome, run) = fly(&s, move |st| {
        (sandbox_class::verify(&a.mission, &run, &st.tables), run)
    })
    .await?;
    let (id, outcome) =
        s.db.add_run(
            r.assignment,
            me.id,
            &stamp(s.utc_offset_min),
            &run,
            &outcome,
        )
        .map_err(internal)?;
    Ok(Json(Marked { id, outcome }))
}

async fn classes(State(s): State<Shared>, h: HeaderMap) -> Reply<Vec<ClassInfo>> {
    teacher(&s, &h)?;
    s.db.classes().map(Json).map_err(internal)
}

#[derive(Serialize, Deserialize)]
pub struct NewClass {
    pub name: String,
}

async fn new_class(
    State(s): State<Shared>,
    h: HeaderMap,
    Json(c): Json<NewClass>,
) -> Reply<ClassInfo> {
    teacher(&s, &h)?;
    let name = c.name.trim();
    if name.is_empty() || name.chars().count() > 40 {
        return Err(bad("a class name is 1 to 40 characters"));
    }
    for _ in 0..8 {
        if let Ok(c) =
            s.db.create_class(name, &random_code(), &stamp(s.utc_offset_min))
        {
            return Ok(Json(c));
        }
    }
    Err(internal("could not make a class code"))
}

async fn roster(State(s): State<Shared>, h: HeaderMap, Path(id): Path<i64>) -> Reply<Vec<String>> {
    teacher(&s, &h)?;
    s.db.roster(id).map(Json).map_err(internal)
}

async fn class_assignments(
    State(s): State<Shared>,
    h: HeaderMap,
    Path(id): Path<i64>,
) -> Reply<Vec<AssignmentInfo>> {
    teacher(&s, &h)?;
    s.db.assignments(id).map(Json).map_err(internal)
}

async fn class_pack(State(s): State<Shared>, h: HeaderMap, Path(id): Path<i64>) -> Reply<PackFile> {
    teacher(&s, &h)?;
    let class = s.db.class(id).ok_or_else(|| missing("class"))?;
    let list = s.db.assignments(id).map_err(internal)?;
    if list.is_empty() {
        return Err(bad("assign a mission to the class first"));
    }
    Ok(Json(sign_pack(&s.key, &class, list)))
}

/// A signed pack of a class's assignments.
#[must_use]
pub fn sign_pack(key: &SigningKey, class: &ClassInfo, list: Vec<AssignmentInfo>) -> PackFile {
    let mut p = PackFile {
        format: pack::FORMAT.into(),
        schema: pack::SCHEMA,
        class_name: class.name.clone(),
        class_code: class.code.clone(),
        missions: list
            .into_iter()
            .map(|a| PackMission {
                id: u64::try_from(a.id).unwrap_or(0),
                mission: a.mission,
                start_craft: a.start_craft,
            })
            .collect(),
        public_key: crate::public_key_hex(key),
        signature: String::new(),
    };
    let sig = key.sign(&p.signed_bytes());
    p.signature = crate::to_hex(&sig.to_bytes());
    p
}

async fn missions(State(s): State<Shared>, h: HeaderMap) -> Reply<Vec<MissionInfo>> {
    teacher(&s, &h)?;
    s.db.missions().map(Json).map_err(internal)
}

#[derive(Serialize, Deserialize)]
pub struct NewMission {
    pub mission: MissionFile,
    #[serde(default)]
    pub start_craft: Option<CraftFile>,
}

#[derive(Serialize, Deserialize)]
pub struct Created {
    pub id: i64,
}

async fn new_mission(
    State(s): State<Shared>,
    h: HeaderMap,
    Json(m): Json<NewMission>,
) -> Reply<Created> {
    teacher(&s, &h)?;
    m.mission.check().map_err(|e| bad(e.to_string()))?;
    if let Some(c) = &m.start_craft {
        c.check()
            .map_err(|e| bad(format!("the start craft: {e}")))?;
    }
    let id =
        s.db.add_mission(&m.mission, m.start_craft.as_ref(), &stamp(s.utc_offset_min))
            .map_err(internal)?;
    Ok(Json(Created { id }))
}

#[derive(Serialize, Deserialize)]
pub struct CheckMission {
    pub mission: MissionFile,
}

async fn check_mission(
    State(s): State<Shared>,
    h: HeaderMap,
    Json(m): Json<CheckMission>,
) -> Reply<Feasibility> {
    teacher(&s, &h)?;
    m.mission.check().map_err(|e| bad(e.to_string()))?;
    fly(&s, move |st| feasible::check(&m.mission, &st.tables))
        .await
        .map(Json)
}

#[derive(Serialize, Deserialize)]
pub struct Assign {
    pub class_id: i64,
    pub mission_id: i64,
}

async fn assign(State(s): State<Shared>, h: HeaderMap, Json(a): Json<Assign>) -> Reply<Created> {
    teacher(&s, &h)?;
    s.db.class(a.class_id).ok_or_else(|| missing("class"))?;
    s.db.mission(a.mission_id)
        .ok_or_else(|| missing("mission"))?;
    let id =
        s.db.assign(a.class_id, a.mission_id, &stamp(s.utc_offset_min))
            .map_err(internal)?;
    Ok(Json(Created { id }))
}

async fn assignment(
    State(s): State<Shared>,
    h: HeaderMap,
    Path(id): Path<i64>,
) -> Reply<AssignmentInfo> {
    teacher(&s, &h)?;
    s.db.assignment(id)
        .map(Json)
        .ok_or_else(|| missing("assignment"))
}

fn summarise(s: &AppState, id: i64) -> Result<(AssignmentInfo, Summary), ApiError> {
    let a = s.db.assignment(id).ok_or_else(|| missing("assignment"))?;
    let roster = s.db.roster(a.class_id).map_err(internal)?;
    let runs = s.db.runs(id, None).map_err(internal)?;
    let sum = results::summarise(&roster, &runs);
    Ok((a, sum))
}

async fn summary(State(s): State<Shared>, h: HeaderMap, Path(id): Path<i64>) -> Reply<Summary> {
    teacher(&s, &h)?;
    summarise(&s, id).map(|(_, sum)| Json(sum))
}

async fn results_csv(
    State(s): State<Shared>,
    h: HeaderMap,
    Path(id): Path<i64>,
) -> Result<Response, ApiError> {
    teacher(&s, &h)?;
    let (a, sum) = summarise(&s, id)?;
    let name: String = a
        .mission
        .title
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect();
    Ok((
        [
            (header::CONTENT_TYPE, "text/csv; charset=utf-8".to_owned()),
            (
                header::CONTENT_DISPOSITION,
                format!("attachment; filename=\"{name}.csv\""),
            ),
        ],
        results::csv(&sum),
    )
        .into_response())
}

#[derive(Serialize, Deserialize)]
pub struct RunView {
    pub assignment: i64,
    pub mission: MissionFile,
    pub record: RunRecord,
    pub run: RunFile,
}

async fn run(State(s): State<Shared>, h: HeaderMap, Path(id): Path<i64>) -> Reply<RunView> {
    teacher(&s, &h)?;
    let (assignment, record, run) = s.db.run(id).ok_or_else(|| missing("run"))?;
    let a =
        s.db.assignment(assignment)
            .ok_or_else(|| missing("assignment"))?;
    Ok(Json(RunView {
        assignment,
        mission: a.mission,
        record,
        run,
    }))
}
