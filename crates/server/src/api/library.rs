//! The school's public library: anyone in the school shares a data pack,
//! the teacher approves it before others see it, and the server signs what
//! it hands out. Teachers also group items into collections.

use super::{Reply, Shared, bad, internal, missing, student, teacher};
use crate::db::library::{Collection, Item};
use crate::stamp;
use axum::extract::{Path, State};
use axum::http::HeaderMap;
use axum::routing::{get, post};
use axum::{Json, Router};
use ed25519_dalek::Signer;
use sandbox_formats::datapack::{DataPack, to_hex};
use serde::{Deserialize, Serialize};

pub fn routes() -> Router<Shared> {
    Router::new()
        .route("/api/library", get(list).post(share))
        .route("/api/library/queue", get(queue))
        .route("/api/library/{id}/pack", get(pack))
        .route("/api/library/{id}/rate", post(rate))
        .route("/api/library/{id}/report", post(report))
        .route("/api/library/{id}/moderate", post(moderate))
        .route("/api/collections", get(collections).post(collection_new))
        .route("/api/collections/{id}/items", post(collection_add))
}

enum Who {
    Teacher,
    Student(crate::db::Student),
}

impl Who {
    fn tag(&self) -> String {
        match self {
            Who::Teacher => "teacher".into(),
            Who::Student(s) => format!("s{}", s.id),
        }
    }
}

fn who(s: &Shared, h: &HeaderMap) -> Result<Who, super::ApiError> {
    if teacher(s, h).is_ok() {
        return Ok(Who::Teacher);
    }
    Ok(Who::Student(student(s, h)?))
}

#[derive(Serialize, Deserialize)]
pub struct Share {
    pub pack: DataPack,
    pub remix_of: Option<i64>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Shelf {
    pub id: i64,
    pub name: String,
    pub author: String,
    pub about: String,
    pub status: String,
    pub reason: String,
    /// Challenges, planets, scripts and plug-ins.
    pub counts: [usize; 4],
    /// The remix chain, oldest first, as "name by author".
    pub credits: Vec<String>,
    pub stars: f64,
    pub ratings: i64,
    pub reports: Vec<String>,
    pub mine: bool,
}

/// Checks what the server can check on its own: shape, scripts and plug-ins.
fn check(p: &DataPack) -> Result<(), String> {
    p.check()?;
    for s in &p.scripts {
        sandbox_script::lang::Script::parse(&s.text, 1)
            .map_err(|e| format!("the script \"{}\": {e}", s.name))?;
    }
    for (i, pl) in p.plugins.iter().enumerate() {
        let b = p.wasm(i).unwrap_or_default();
        sandbox_script::plugin::Plugin::load(&b)
            .map_err(|e| format!("the plug-in \"{}\": {e}", pl.name))?;
    }
    Ok(())
}

fn shelf(s: &Shared, it: Item, me: &Who) -> Shelf {
    let pack =
        s.db.library_pack(it.id)
            .and_then(|t| serde_json::from_str::<DataPack>(&t).ok());
    let counts = pack.as_ref().map_or([0; 4], DataPack::counts);
    let credits = pack.map(|p| p.credits).unwrap_or_default();
    let mine = match me {
        Who::Teacher => it.author_id.is_none(),
        Who::Student(st) => it.author_id == Some(st.id),
    };
    Shelf {
        id: it.id,
        name: it.name,
        author: it.author,
        about: it.about,
        status: it.status,
        reason: it.reason,
        counts,
        credits,
        stars: it.stars,
        ratings: it.ratings,
        reports: if matches!(me, Who::Teacher) {
            it.reports
        } else {
            Vec::new()
        },
        mine,
    }
}

async fn share(State(s): State<Shared>, h: HeaderMap, Json(b): Json<Share>) -> Reply<Shelf> {
    let me = who(&s, &h)?;
    let mut p = b.pack;
    check(&p).map_err(bad)?;
    let author = match &me {
        Who::Teacher => "Teacher".to_string(),
        Who::Student(st) => st.name.clone(),
    };
    p.author.clone_from(&author);
    p.public_key = String::new();
    p.signature = String::new();
    if let Some(r) = b.remix_of {
        let from =
            s.db.library_item(r)
                .filter(|i| i.status == "approved")
                .ok_or_else(|| missing("library item"))?;
        let orig =
            s.db.library_pack(r)
                .and_then(|t| serde_json::from_str::<DataPack>(&t).ok());
        p.credits = orig.map(|o| o.credits).unwrap_or_default();
        p.credits.push(format!("{} by {}", from.name, from.author));
    }
    // Teachers' own shares go straight on the shelf.
    let status = if matches!(me, Who::Teacher) {
        "approved"
    } else {
        "pending"
    };
    let text = serde_json::to_string(&p).map_err(internal)?;
    let id =
        s.db.library_add(
            match &me {
                Who::Teacher => None,
                Who::Student(st) => Some(st.id),
            },
            &author,
            p.name.trim(),
            p.about.trim(),
            &text,
            b.remix_of,
            status,
            &stamp(s.utc_offset_min),
        )
        .map_err(internal)?;
    let it =
        s.db.library_item(id)
            .ok_or_else(|| missing("library item"))?;
    Ok(Json(shelf(&s, it, &me)))
}

/// What everyone sees: approved items, plus the asker's own.
async fn list(State(s): State<Shared>, h: HeaderMap) -> Reply<Vec<Shelf>> {
    let me = who(&s, &h)?;
    let out =
        s.db.library_items("")
            .into_iter()
            .map(|it| shelf(&s, it, &me))
            .filter(|x| x.status == "approved" || x.mine)
            .collect();
    Ok(Json(out))
}

/// The teacher's queue: everything waiting, reported or turned down.
async fn queue(State(s): State<Shared>, h: HeaderMap) -> Reply<Vec<Shelf>> {
    teacher(&s, &h)?;
    let out =
        s.db.library_items("")
            .into_iter()
            .filter(|it| it.status != "approved" || !it.reports.is_empty())
            .map(|it| shelf(&s, it, &Who::Teacher))
            .collect();
    Ok(Json(out))
}

/// The pack, signed by this server. Only approved items, or the asker's own.
async fn pack(State(s): State<Shared>, h: HeaderMap, Path(id): Path<i64>) -> Reply<DataPack> {
    let me = who(&s, &h)?;
    let it =
        s.db.library_item(id)
            .ok_or_else(|| missing("library item"))?;
    let own = match &me {
        Who::Teacher => true,
        Who::Student(st) => it.author_id == Some(st.id),
    };
    if it.status != "approved" && !own {
        return Err(missing("library item"));
    }
    let mut p: DataPack =
        serde_json::from_str(&s.db.library_pack(id).unwrap_or_default()).map_err(internal)?;
    if it.status == "approved" {
        p.public_key = crate::public_key_hex(&s.key);
        p.signature = String::new();
        p.signature = to_hex(&s.key.sign(&p.signed_bytes()).to_bytes());
    }
    Ok(Json(p))
}

#[derive(Serialize, Deserialize)]
pub struct Rate {
    pub stars: i64,
}

async fn rate(
    State(s): State<Shared>,
    h: HeaderMap,
    Path(id): Path<i64>,
    Json(b): Json<Rate>,
) -> Reply<Shelf> {
    let me = who(&s, &h)?;
    if !(1..=5).contains(&b.stars) {
        return Err(bad("give 1 to 5 stars"));
    }
    let it =
        s.db.library_item(id)
            .filter(|i| i.status == "approved")
            .ok_or_else(|| missing("library item"))?;
    s.db.library_rate(it.id, &me.tag(), b.stars)
        .map_err(internal)?;
    let it =
        s.db.library_item(id)
            .ok_or_else(|| missing("library item"))?;
    Ok(Json(shelf(&s, it, &me)))
}

#[derive(Serialize, Deserialize)]
pub struct Report {
    pub reason: String,
}

#[derive(Serialize, Deserialize)]
pub struct Reported {
    pub hidden: bool,
}

async fn report(
    State(s): State<Shared>,
    h: HeaderMap,
    Path(id): Path<i64>,
    Json(b): Json<Report>,
) -> Reply<Reported> {
    let me = who(&s, &h)?;
    let reason = b.reason.trim();
    if reason.is_empty() || reason.chars().count() > 200 {
        return Err(bad("say what is wrong in up to 200 letters"));
    }
    s.db.library_item(id)
        .filter(|i| i.status == "approved")
        .ok_or_else(|| missing("library item"))?;
    let hidden =
        s.db.library_report(id, &me.tag(), reason)
            .map_err(internal)?;
    Ok(Json(Reported { hidden }))
}

#[derive(Serialize, Deserialize)]
pub struct Moderate {
    pub approve: bool,
    pub reason: String,
}

async fn moderate(
    State(s): State<Shared>,
    h: HeaderMap,
    Path(id): Path<i64>,
    Json(b): Json<Moderate>,
) -> Reply<Shelf> {
    teacher(&s, &h)?;
    s.db.library_item(id)
        .ok_or_else(|| missing("library item"))?;
    let reason = b.reason.trim();
    if !b.approve && reason.is_empty() {
        return Err(bad("say why, so the author can fix it"));
    }
    s.db.library_moderate(id, if b.approve { "approved" } else { "rejected" }, reason)
        .map_err(internal)?;
    let it =
        s.db.library_item(id)
            .ok_or_else(|| missing("library item"))?;
    Ok(Json(shelf(&s, it, &Who::Teacher)))
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct CollectionView {
    pub id: i64,
    pub title: String,
    pub about: String,
    pub items: Vec<Shelf>,
}

fn view(s: &Shared, c: Collection, me: &Who) -> CollectionView {
    CollectionView {
        id: c.id,
        title: c.title,
        about: c.about,
        items: c
            .items
            .into_iter()
            .filter_map(|i| s.db.library_item(i))
            .filter(|i| i.status == "approved")
            .map(|i| shelf(s, i, me))
            .collect(),
    }
}

async fn collections(State(s): State<Shared>, h: HeaderMap) -> Reply<Vec<CollectionView>> {
    let me = who(&s, &h)?;
    Ok(Json(
        s.db.collections()
            .into_iter()
            .map(|c| view(&s, c, &me))
            .collect(),
    ))
}

#[derive(Serialize, Deserialize)]
pub struct CollectionNew {
    pub title: String,
    pub about: String,
}

async fn collection_new(
    State(s): State<Shared>,
    h: HeaderMap,
    Json(b): Json<CollectionNew>,
) -> Reply<CollectionView> {
    teacher(&s, &h)?;
    let title = b.title.trim();
    if title.is_empty() || title.chars().count() > 60 || b.about.chars().count() > 400 {
        return Err(bad("a collection needs a title of up to 60 letters"));
    }
    let id =
        s.db.collection_create(title, b.about.trim(), &stamp(s.utc_offset_min))
            .map_err(internal)?;
    let c =
        s.db.collections()
            .into_iter()
            .find(|c| c.id == id)
            .ok_or_else(|| missing("collection"))?;
    Ok(Json(view(&s, c, &Who::Teacher)))
}

#[derive(Serialize, Deserialize)]
pub struct CollectionAdd {
    pub item: i64,
}

async fn collection_add(
    State(s): State<Shared>,
    h: HeaderMap,
    Path(id): Path<i64>,
    Json(b): Json<CollectionAdd>,
) -> Reply<CollectionView> {
    teacher(&s, &h)?;
    let c =
        s.db.collections()
            .into_iter()
            .find(|c| c.id == id)
            .ok_or_else(|| missing("collection"))?;
    s.db.library_item(b.item)
        .filter(|i| i.status == "approved")
        .ok_or_else(|| bad("approve the item first"))?;
    s.db.collection_add(c.id, b.item).map_err(internal)?;
    let c =
        s.db.collections()
            .into_iter()
            .find(|c| c.id == id)
            .ok_or_else(|| missing("collection"))?;
    Ok(Json(view(&s, c, &Who::Teacher)))
}
