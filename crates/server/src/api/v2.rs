//! Crew flights and the classroom space agency.

use super::{Reply, Shared, bad, internal, missing, student, teacher};
use crate::db::Student;
use crate::stamp;
use axum::extract::{Path, Query, State};
use axum::http::HeaderMap;
use axum::routing::{get, post};
use axum::{Json, Router};
use sandbox_class::agency::{self, Department, Evidence, Signoff, Status};
use sandbox_class::crew::{self, Agreement, Command, Controls, Role, Turn};
use sandbox_formats::craft::CraftFile;
use serde::{Deserialize, Serialize};

/// Turns sent in one fetch.
const TURN_PAGE: u64 = 1_200;

pub fn routes() -> Router<Shared> {
    Router::new()
        .route("/api/crew", post(crew_new))
        .route("/api/me/crews", get(my_crews))
        .route("/api/crew/{id}", get(crew_get))
        .route("/api/crew/{id}/join", post(crew_join))
        .route("/api/crew/{id}/turn", post(crew_turn))
        .route("/api/crew/{id}/command", post(crew_command))
        .route("/api/crew/{id}/hash", post(crew_hash))
        .route("/api/me/agency", get(my_agency).post(agency_join))
        .route("/api/me/reviews", post(review_new))
        .route("/api/reviews/{id}/sign", post(review_sign))
        .route("/api/classes/{id}/agency", get(class_agency))
}

#[derive(Serialize, Deserialize)]
pub struct CrewNew {
    pub title: String,
    pub craft: CraftFile,
    pub seed: Option<u64>,
    pub gravity: f64,
    pub air: f64,
    pub delay_turns: u64,
}

#[derive(Serialize, Deserialize)]
pub struct CrewSummary {
    pub id: i64,
    pub title: String,
    pub sealed: u64,
    pub members: Vec<(String, String)>,
}

#[derive(Serialize, Deserialize)]
pub struct CrewView {
    pub id: i64,
    pub title: String,
    pub craft: CraftFile,
    pub seed: u64,
    pub gravity: f64,
    pub air: f64,
    pub delay_turns: u64,
    pub sealed: u64,
    pub members: Vec<(String, String)>,
    pub my_role: Option<Role>,
    /// The turns after `since`.
    pub since: u64,
    pub turns: Vec<Turn>,
    pub agreement: Agreement,
}

#[derive(Deserialize)]
pub struct Since {
    #[serde(default)]
    pub since: u64,
}

#[derive(Serialize, Deserialize)]
pub struct JoinCrew {
    pub role: Role,
}

#[derive(Serialize, Deserialize)]
pub struct Sealed {
    pub turn: u64,
    pub input: Turn,
}

#[derive(Serialize, Deserialize)]
pub struct SendCommand {
    pub command: Command,
}

#[derive(Serialize, Deserialize)]
pub struct Queued {
    pub due_turn: u64,
}

#[derive(Serialize, Deserialize)]
pub struct HashReport {
    pub turn: u64,
    /// 16 hex digits.
    pub hash: String,
}

fn crew_of(s: &Shared, id: i64, me: &Student) -> Result<crate::db::CrewInfo, super::ApiError> {
    s.db.crew(id)
        .filter(|c| c.class_id == me.class_id)
        .ok_or_else(|| missing("crew flight"))
}

async fn crew_new(
    State(s): State<Shared>,
    h: HeaderMap,
    Json(b): Json<CrewNew>,
) -> Reply<CrewView> {
    let me = student(&s, &h)?;
    let title = b.title.trim();
    if title.is_empty() || title.chars().count() > 60 {
        return Err(bad("a crew flight needs a title of up to 60 letters"));
    }
    if b.craft.parts.is_empty() || b.craft.parts.len() > 500 {
        return Err(bad("a design has 1 to 500 parts"));
    }
    if !(0.05..=5.0).contains(&b.gravity) || !(0.0..=100.0).contains(&b.air) {
        return Err(bad(
            "gravity is from 0.05 to 5 and air from 0 to 100 times Earth's",
        ));
    }
    if b.delay_turns > crew::MAX_DELAY_TURNS {
        return Err(bad("the signal delay is at most 60 seconds"));
    }
    sandbox_parts::assemble(&b.craft, &s.tables).map_err(|e| bad(e.to_string()))?;
    let seed = b
        .seed
        .unwrap_or_else(|| u64::from_str_radix(&crate::random_hex(8), 16).unwrap_or(7));
    let craft = serde_json::to_string(&b.craft).map_err(internal)?;
    let id =
        s.db.crew_create(
            &me,
            title,
            &craft,
            seed,
            b.gravity,
            b.air,
            b.delay_turns,
            &stamp(s.utc_offset_min),
        )
        .map_err(internal)?;
    view(&s, id, &me, 0)
}

async fn my_crews(State(s): State<Shared>, h: HeaderMap) -> Reply<Vec<CrewSummary>> {
    let me = student(&s, &h)?;
    Ok(Json(
        s.db.crews(me.class_id)
            .map_err(internal)?
            .into_iter()
            .map(|c| CrewSummary {
                id: c.id,
                title: c.title,
                sealed: c.sealed,
                members: c.members,
            })
            .collect(),
    ))
}

fn view(s: &Shared, id: i64, me: &Student, since: u64) -> Reply<CrewView> {
    let c = crew_of(s, id, me)?;
    let turns = s.db.crew_turns(id, since, TURN_PAGE).map_err(internal)?;
    let agreement = crew::agreement(&s.db.crew_reports(id).map_err(internal)?);
    Ok(Json(CrewView {
        id: c.id,
        title: c.title,
        craft: serde_json::from_str(&c.craft).map_err(internal)?,
        seed: c.seed,
        gravity: c.gravity,
        air: c.air,
        delay_turns: c.delay_turns,
        sealed: c.sealed,
        members: c.members,
        my_role: s.db.crew_role(id, me.id),
        since,
        turns,
        agreement,
    }))
}

async fn crew_get(
    State(s): State<Shared>,
    h: HeaderMap,
    Path(id): Path<i64>,
    Query(q): Query<Since>,
) -> Reply<CrewView> {
    let me = student(&s, &h)?;
    view(&s, id, &me, q.since)
}

async fn crew_join(
    State(s): State<Shared>,
    h: HeaderMap,
    Path(id): Path<i64>,
    Json(b): Json<JoinCrew>,
) -> Reply<CrewView> {
    let me = student(&s, &h)?;
    crew_of(&s, id, &me)?;
    s.db.crew_join(id, &me, b.role).map_err(bad)?;
    view(&s, id, &me, 0)
}

async fn crew_turn(
    State(s): State<Shared>,
    h: HeaderMap,
    Path(id): Path<i64>,
    Json(b): Json<Controls>,
) -> Reply<Sealed> {
    let me = student(&s, &h)?;
    let c = crew_of(&s, id, &me)?;
    if s.db.crew_role(id, me.id) != Some(Role::Pilot) {
        return Err(bad("only the pilot seals turns"));
    }
    if c.sealed >= crew::MAX_TURNS {
        return Err(bad("this crew flight has reached its 30 minutes"));
    }
    let (turn, input) = s.db.crew_seal(id, b).map_err(internal)?;
    Ok(Json(Sealed { turn, input }))
}

async fn crew_command(
    State(s): State<Shared>,
    h: HeaderMap,
    Path(id): Path<i64>,
    Json(b): Json<SendCommand>,
) -> Reply<Queued> {
    let me = student(&s, &h)?;
    let c = crew_of(&s, id, &me)?;
    let role =
        s.db.crew_role(id, me.id)
            .ok_or_else(|| bad("join the crew first"))?;
    if role == Role::Observer {
        return Err(bad("observers watch: they cannot send commands"));
    }
    let due = crew::due_turn(role, c.sealed, c.delay_turns);
    s.db.crew_command(id, due, b.command, role)
        .map_err(internal)?;
    Ok(Json(Queued { due_turn: due }))
}

async fn crew_hash(
    State(s): State<Shared>,
    h: HeaderMap,
    Path(id): Path<i64>,
    Json(b): Json<HashReport>,
) -> Reply<Agreement> {
    let me = student(&s, &h)?;
    let c = crew_of(&s, id, &me)?;
    let hash = u64::from_str_radix(&b.hash, 16).map_err(|_| bad("a hash is 16 hex digits"))?;
    if b.turn > c.sealed {
        return Err(bad("that turn has not been sealed yet"));
    }
    s.db.crew_report(id, &me, b.turn, hash).map_err(internal)?;
    Ok(Json(crew::agreement(
        &s.db.crew_reports(id).map_err(internal)?,
    )))
}

// ---- The space agency ----

#[derive(Serialize, Deserialize)]
pub struct DepartmentView {
    pub department: Department,
    pub name: String,
    pub card: String,
    pub members: Vec<String>,
}

#[derive(Serialize, Deserialize)]
pub struct ReviewView {
    pub id: i64,
    pub title: String,
    pub by: String,
    pub craft: CraftFile,
    pub craft_hash: String,
    pub created: String,
    pub signoffs: Vec<Signoff>,
    pub status: Status,
    /// What each department checks, worked out from the craft.
    pub evidence: Vec<(Department, Vec<Evidence>)>,
}

#[derive(Serialize, Deserialize)]
pub struct AgencyView {
    pub department: Option<Department>,
    pub departments: Vec<DepartmentView>,
    pub reviews: Vec<ReviewView>,
}

#[derive(Serialize, Deserialize)]
pub struct JoinDepartment {
    pub department: Department,
}

#[derive(Serialize, Deserialize)]
pub struct NewReview {
    pub title: String,
    pub craft: CraftFile,
}

#[derive(Serialize, Deserialize)]
pub struct Sign {
    pub ok: bool,
    pub reason: String,
}

fn agency_view(s: &Shared, class_id: i64, mine: Option<Department>) -> Reply<AgencyView> {
    let staff = s.db.agency_staff(class_id).map_err(internal)?;
    let staffed: Vec<Department> = staff
        .iter()
        .filter(|(_, m)| !m.is_empty())
        .map(|(d, _)| *d)
        .collect();
    let mut reviews = Vec::new();
    for r in s.db.reviews(class_id).map_err(internal)? {
        let Ok(craft) = serde_json::from_str::<CraftFile>(&r.craft) else {
            continue;
        };
        let evidence = match sandbox_parts::assemble(&craft, &s.tables) {
            Ok(a) => Department::ALL
                .into_iter()
                .map(|d| (d, agency::evidence(d, &a, None)))
                .collect(),
            Err(_) => Vec::new(),
        };
        reviews.push(ReviewView {
            id: r.id,
            title: r.title,
            by: r.by,
            craft,
            craft_hash: r.craft_hash,
            created: r.created,
            status: agency::status(&staffed, &r.signoffs),
            signoffs: r.signoffs,
            evidence,
        });
    }
    Ok(Json(AgencyView {
        department: mine,
        departments: staff
            .into_iter()
            .map(|(d, members)| DepartmentView {
                department: d,
                name: d.name().into(),
                card: d.card().into(),
                members,
            })
            .collect(),
        reviews,
    }))
}

async fn my_agency(State(s): State<Shared>, h: HeaderMap) -> Reply<AgencyView> {
    let me = student(&s, &h)?;
    agency_view(&s, me.class_id, s.db.agency_department(me.id))
}

async fn agency_join(
    State(s): State<Shared>,
    h: HeaderMap,
    Json(b): Json<JoinDepartment>,
) -> Reply<AgencyView> {
    let me = student(&s, &h)?;
    s.db.agency_join(&me, b.department).map_err(internal)?;
    agency_view(&s, me.class_id, Some(b.department))
}

async fn review_new(
    State(s): State<Shared>,
    h: HeaderMap,
    Json(b): Json<NewReview>,
) -> Reply<super::Created> {
    let me = student(&s, &h)?;
    let title = b.title.trim();
    if title.is_empty() || title.chars().count() > 60 {
        return Err(bad("a review needs a title of up to 60 letters"));
    }
    sandbox_parts::assemble(&b.craft, &s.tables).map_err(|e| bad(e.to_string()))?;
    let json = b.craft.to_json();
    let id =
        s.db.review_add(
            &me,
            title,
            &serde_json::to_string(&b.craft).map_err(internal)?,
            &agency::craft_hash(&json),
            &stamp(s.utc_offset_min),
        )
        .map_err(internal)?;
    Ok(Json(super::Created { id }))
}

async fn review_sign(
    State(s): State<Shared>,
    h: HeaderMap,
    Path(id): Path<i64>,
    Json(b): Json<Sign>,
) -> Reply<AgencyView> {
    let me = student(&s, &h)?;
    if s.db.review_class(id) != Some(me.class_id) {
        return Err(missing("review"));
    }
    let d =
        s.db.agency_department(me.id)
            .ok_or_else(|| bad("join a department before you sign"))?;
    agency::check_signoff(b.ok, &b.reason).map_err(bad)?;
    s.db.review_sign(id, &me, d, b.ok, b.reason.trim(), &stamp(s.utc_offset_min))
        .map_err(internal)?;
    agency_view(&s, me.class_id, Some(d))
}

async fn class_agency(
    State(s): State<Shared>,
    h: HeaderMap,
    Path(id): Path<i64>,
) -> Reply<AgencyView> {
    teacher(&s, &h)?;
    if s.db.class(id).is_none() {
        return Err(missing("class"));
    }
    agency_view(&s, id, None)
}
