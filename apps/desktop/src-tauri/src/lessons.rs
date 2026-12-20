//! The classroom side of version 1: the lesson library and its worksheets,
//! the project bank and notebooks, flight lab reports, the class gallery,
//! and the controls a teacher sets for a class.

use sandbox_class::controls::Controls;
use sandbox_class::library::{self, Lesson, Opens};
use sandbox_sim::recorder::Series;

use super::{SharedState, lock, set_design};
use crate::class_cmds::{blocking, net, safe_name, teacher};
use crate::classroom::{Assignment, Client, Created};
use crate::files::Library;
use crate::game::{self, Design};
use crate::ipc::{
    BuilderState, ClassControls, GalleryRow, HideArgs, Id, LessonView, LessonsState, Notebook,
    ProjectView, ReportArgs, Screen, ServerId, SetControls, ShareArgs, Written,
};

pub fn controls_view(c: &Controls) -> ClassControls {
    ClassControls {
        lock_laws: c.lock_laws,
        allowed_parts: c.allowed_parts.clone(),
        hazards: c.hazards,
        hidden: c.hidden.clone(),
        sharing: c.sharing,
    }
}

fn controls_of(v: &ClassControls) -> Controls {
    Controls {
        lock_laws: v.lock_laws,
        allowed_parts: v.allowed_parts.clone(),
        hazards: v.hazards,
        hidden: v.hidden.clone(),
        sharing: v.sharing,
    }
}

/// Where a lesson opens, as the panels name it: `build`, `lab:<id>`,
/// `vehicles:<kind>` or `worlds:<tab>`.
fn target(o: &Opens) -> String {
    match o {
        Opens::Flight { .. } => "build".into(),
        Opens::Lab(id) => format!("lab:{id}"),
        Opens::Vehicles(k) => format!("vehicles:{k}"),
        Opens::Worlds(t) => format!("worlds:{t}"),
    }
}

fn view(l: &Lesson, teacher: bool, featured: Option<&str>) -> LessonView {
    LessonView {
        id: l.id.into(),
        band: l.band.into(),
        chapter: l.chapter.into(),
        title: l.title.into(),
        task: l.task.into(),
        opens: target(&l.opens),
        hand_in: l.hand_in.into(),
        hints: l.hints.iter().map(|h| (*h).into()).collect(),
        notes: if teacher {
            l.notes.into()
        } else {
            String::new()
        },
        answer: if teacher {
            l.answer.into()
        } else {
            String::new()
        },
        worksheet: l.worksheet.iter().map(|q| (*q).into()).collect(),
        sources: l.sources.iter().map(|q| (*q).into()).collect(),
        featured: featured == Some(l.id),
    }
}

/// Today's (month, day) from the computer's clock, in UTC.
fn today() -> (u8, u8) {
    let days = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() / 86_400);
    month_day(i64::try_from(days).unwrap_or(0))
}

/// The month and day of `days` since 1970-01-01 (civil calendar).
fn month_day(days: i64) -> (u8, u8) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (u8::try_from(m).unwrap_or(1), u8::try_from(d).unwrap_or(1))
}

pub fn state(s: &super::Shared) -> LessonsState {
    let teacher = s.class.teacher.is_some();
    let (m, d) = today();
    let featured = library::featured(m, d).map(|l| l.id);
    state_of(teacher, &s.class.settings.controls, featured)
}

fn state_of(teacher: bool, controls: &Controls, featured: Option<&str>) -> LessonsState {
    LessonsState {
        lessons: library::LESSONS
            .iter()
            .map(|l| view(l, teacher, featured))
            .collect(),
        projects: library::PROJECTS
            .iter()
            .map(|p| ProjectView {
                id: p.id.into(),
                title: p.title.into(),
                question: p.question.into(),
                hand_in: p.hand_in.into(),
                band: p.band.into(),
            })
            .collect(),
        teacher,
        controls: controls_view(controls),
    }
}

#[tauri::command]
pub fn lessons_state(state: tauri::State<'_, SharedState>) -> Result<LessonsState, String> {
    Ok(self::state(&*lock(&state)?))
}

/// Starts a lesson: a flight lesson becomes the mission being flown;
/// anything else says which screen to open.
#[tauri::command]
pub fn lesson_play(state: tauri::State<'_, SharedState>, args: Id) -> Result<String, String> {
    let l = library::lesson(&args.id).ok_or("there is no such lesson")?;
    let mut s = lock(&state)?;
    if let Some(m) = library::mission(l) {
        s.class.replay = None;
        s.session = None;
        s.screen = Screen::Build;
        s.class.active = Some(Assignment {
            id: -3,
            mission: m,
            start_craft: None,
            source: "lesson".into(),
        });
    }
    Ok(target(&l.opens))
}

fn esc(t: &str) -> String {
    t.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

const PAGE_STYLE: &str = "body{font:15px/1.5 system-ui,sans-serif;max-width:46rem;margin:2rem auto;padding:0 1rem;color:#111}\
h1{font-size:1.5rem;margin:0 0 .25rem}h2{font-size:1.05rem;margin:1.5rem 0 .5rem}\
.meta{color:#555}.box{border:1px solid #999;min-height:4.5rem;margin:.25rem 0 1rem;padding:.5rem}\
table{border-collapse:collapse;font-size:13px}td,th{border:1px solid #bbb;padding:2px 8px;text-align:right}\
@media print{body{margin:0}}";

fn page(title: &str, body: &str) -> String {
    format!(
        "<!doctype html><html lang=\"en\"><meta charset=\"utf-8\"><title>{t}</title><style>{PAGE_STYLE}</style><body>{body}</body></html>",
        t = esc(title)
    )
}

/// The printable worksheet for a lesson.
#[must_use]
pub fn worksheet_html(l: &Lesson) -> String {
    let mut b = format!(
        "<h1>{}</h1><p class=\"meta\">Classes {} · {}</p><p>{}</p><p>Name: ________________  Date: __________</p>",
        esc(l.title),
        esc(l.band),
        esc(l.chapter),
        esc(l.task)
    );
    for (i, q) in l.worksheet.iter().enumerate() {
        b.push_str(&format!(
            "<h2>{}. {}</h2><div class=\"box\"></div>",
            i + 1,
            esc(q)
        ));
    }
    b.push_str(&format!("<h2>Hand in</h2><p>{}</p>", esc(l.hand_in)));
    if !l.sources.is_empty() {
        b.push_str("<h2>Sources</h2><ul>");
        for s in l.sources {
            b.push_str(&format!("<li>{}</li>", esc(s)));
        }
        b.push_str("</ul><p class=\"meta\">A teaching story based on reported facts.</p>");
    }
    page(l.title, &b)
}

fn write(lib: Option<&Library>, dir: &str, name: &str, html: &str) -> Result<Written, String> {
    let lib = lib.ok_or("the app's folder is not available")?;
    let path = lib
        .dir(dir)
        .map_err(|e| format!("{e:?}"))?
        .join(format!("{}.html", safe_name(name)));
    Library::write_atomic(&path, html.as_bytes()).map_err(|e| format!("{e:?}"))?;
    Ok(Written {
        path: path.display().to_string(),
    })
}

#[tauri::command]
pub fn worksheet_export(state: tauri::State<'_, SharedState>, args: Id) -> Result<Written, String> {
    let l = library::lesson(&args.id).ok_or("there is no such lesson")?;
    let s = lock(&state)?;
    write(s.library.as_ref(), "worksheets", l.id, &worksheet_html(l))
}

fn notebook_path(lib: &Library, id: &str) -> Result<std::path::PathBuf, String> {
    if library::PROJECTS.iter().all(|p| p.id != id) {
        return Err("there is no such project".into());
    }
    Ok(lib
        .dir("notebooks")
        .map_err(|e| format!("{e:?}"))?
        .join(format!("{id}.json")))
}

fn blank_notebook(id: &str) -> Notebook {
    let p = library::PROJECTS.iter().find(|p| p.id == id);
    Notebook {
        project: id.into(),
        question: p.map_or(String::new(), |p| p.question.into()),
        prediction: String::new(),
        method: String::new(),
        results: String::new(),
        conclusion: String::new(),
        review: String::new(),
    }
}

#[tauri::command]
pub fn notebook_get(state: tauri::State<'_, SharedState>, args: Id) -> Result<Notebook, String> {
    let s = lock(&state)?;
    let lib = s
        .library
        .as_ref()
        .ok_or("the app's folder is not available")?;
    let path = notebook_path(lib, &args.id)?;
    Ok(std::fs::read(path)
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_else(|| blank_notebook(&args.id)))
}

#[tauri::command]
pub fn notebook_save(
    state: tauri::State<'_, SharedState>,
    args: Notebook,
) -> Result<Notebook, String> {
    let total: usize = [
        &args.question,
        &args.prediction,
        &args.method,
        &args.results,
        &args.conclusion,
        &args.review,
    ]
    .iter()
    .map(|t| t.len())
    .sum();
    if total > 64 * 1024 {
        return Err("a notebook holds up to 64 KB of text".into());
    }
    let s = lock(&state)?;
    let lib = s
        .library
        .as_ref()
        .ok_or("the app's folder is not available")?;
    let path = notebook_path(lib, &args.project)?;
    let b = serde_json::to_vec_pretty(&args).map_err(|e| e.to_string())?;
    Library::write_atomic(&path, &b).map_err(|e| format!("{e:?}"))?;
    Ok(args)
}

#[must_use]
pub fn notebook_html(n: &Notebook) -> String {
    let title = library::PROJECTS
        .iter()
        .find(|p| p.id == n.project)
        .map_or("Project", |p| p.title);
    let mut b = format!("<h1>{}</h1>", esc(title));
    for (h, t) in [
        ("Question", &n.question),
        ("Prediction", &n.prediction),
        ("Method", &n.method),
        ("Results", &n.results),
        ("Conclusion", &n.conclusion),
        ("Review", &n.review),
    ] {
        b.push_str(&format!(
            "<h2>{h}</h2><p>{}</p>",
            esc(t).replace('\n', "<br>")
        ));
    }
    page(title, &b)
}

#[tauri::command]
pub fn notebook_export(
    state: tauri::State<'_, SharedState>,
    args: Notebook,
) -> Result<Written, String> {
    let s = lock(&state)?;
    write(
        s.library.as_ref(),
        "notebooks",
        &format!("{}-notebook", args.project),
        &notebook_html(&args),
    )
}

/// A line graph of `pts` as inline SVG, 640 × 240.
fn svg_graph(pts: &[(f64, f64)], y_label: &str) -> String {
    let (w, h, pad) = (640.0, 240.0, 40.0);
    let tmax = pts.iter().map(|p| p.0).fold(1e-9, f64::max);
    let ymax = pts.iter().map(|p| p.1).fold(1e-9, f64::max);
    let path: String = pts
        .iter()
        .enumerate()
        .map(|(i, (t, y))| {
            format!(
                "{}{:.1},{:.1}",
                if i == 0 { 'M' } else { 'L' },
                pad + t / tmax * (w - 2.0 * pad),
                h - pad - y / ymax * (h - 2.0 * pad)
            )
        })
        .collect();
    format!(
        "<svg viewBox=\"0 0 {w} {h}\" width=\"100%\" role=\"img\" aria-label=\"{y_label} against time\">\
<line x1=\"{pad}\" y1=\"{b}\" x2=\"{r}\" y2=\"{b}\" stroke=\"#333\"/><line x1=\"{pad}\" y1=\"{pad}\" x2=\"{pad}\" y2=\"{b}\" stroke=\"#333\"/>\
<path d=\"{path}\" fill=\"none\" stroke=\"#0b5cad\" stroke-width=\"2\"/>\
<text x=\"{pad}\" y=\"{t}\" font-size=\"12\">{y_label} (max {ymax:.1})</text>\
<text x=\"{r}\" y=\"{tb}\" font-size=\"12\" text-anchor=\"end\">time, s (to {tmax:.0})</text></svg>",
        b = h - pad,
        r = w - pad,
        t = pad - 8.0,
        tb = h - 10.0,
        y_label = esc(y_label)
    )
}

/// The flight's lab report: data table, graphs and the student's conclusion.
#[must_use]
pub fn report_html(title: &str, rec: &sandbox_sim::recorder::Recorder, conclusion: &str) -> String {
    let alt: Vec<(f64, f64)> = rec
        .series(Series::Altitude, 200)
        .into_iter()
        .map(|(t, v)| (t, v / 1000.0))
        .collect();
    let speed = rec.series(Series::Speed, 200);
    let mut b = format!(
        "<h1>Lab report: {}</h1><p class=\"meta\">Data from the flight recorder, one row every 10 s.</p>",
        esc(title)
    );
    b.push_str("<h2>Graphs</h2>");
    b.push_str(&svg_graph(&alt, "height, km"));
    b.push_str(&svg_graph(&speed, "speed, m/s"));
    b.push_str("<h2>Data</h2><table><tr><th>time, s</th><th>height, km</th><th>speed, m/s</th><th>thrust, kN</th><th>mass, t</th><th>air push, kPa</th></tr>");
    let every = 60;
    for s in rec.samples.iter().filter(|s| s.tick % every == 0) {
        #[allow(clippy::cast_precision_loss)]
        let t = s.tick as f64 / 60.0;
        b.push_str(&format!(
            "<tr><td>{t:.0}</td><td>{:.2}</td><td>{:.0}</td><td>{:.1}</td><td>{:.2}</td><td>{:.2}</td></tr>",
            s.altitude_m / 1000.0,
            s.speed_m_s,
            s.thrust_n / 1000.0,
            s.mass_kg / 1000.0,
            s.dynamic_pressure_pa / 1000.0
        ));
    }
    b.push_str("</table><h2>Conclusion</h2>");
    b.push_str(&format!("<p>{}</p>", esc(conclusion).replace('\n', "<br>")));
    page(title, &b)
}

#[tauri::command]
pub fn report_export(
    state: tauri::State<'_, SharedState>,
    args: ReportArgs,
) -> Result<Written, String> {
    let s = lock(&state)?;
    let x = s.session.as_ref().ok_or("launch a flight first")?;
    let title = s
        .class
        .active
        .as_ref()
        .map_or_else(|| s.design.craft.name.clone(), |a| a.mission.title.clone());
    let html = report_html(&title, &x.recorder, &args.conclusion);
    write(
        s.library.as_ref(),
        "reports",
        &format!("{title}-report"),
        &html,
    )
}

/// A design in the gallery, as the server sends it.
#[derive(serde::Deserialize)]
struct Entry {
    id: i64,
    student: String,
    name: String,
    note: String,
    craft: sandbox_formats::craft::CraftFile,
    shared: String,
    hidden: bool,
}

fn row(e: &Entry) -> GalleryRow {
    GalleryRow {
        id: e.id,
        student: e.student.clone(),
        name: e.name.clone(),
        note: e.note.clone(),
        shared: e.shared.clone(),
        hidden: e.hidden,
        parts: u32::try_from(e.craft.parts.len()).unwrap_or(u32::MAX),
    }
}

pub(crate) fn student(st: &SharedState) -> Result<(String, String), String> {
    let s = lock(st)?;
    match (&s.class.settings.server, &s.class.settings.login) {
        (Some(server), Some(l)) => Ok((server.clone(), l.token.clone())),
        _ => Err("join your class first".into()),
    }
}

#[tauri::command]
pub async fn gallery_list(state: tauri::State<'_, SharedState>) -> Result<Vec<GalleryRow>, String> {
    let (base, token) = student(state.inner())?;
    blocking(move || {
        let list: Vec<Entry> = Client::new(&base, Some(&token))
            .get("/api/me/gallery")
            .map_err(net)?;
        Ok(list.iter().map(row).collect())
    })
    .await
}

#[tauri::command]
pub async fn gallery_share(
    state: tauri::State<'_, SharedState>,
    args: ShareArgs,
) -> Result<Vec<GalleryRow>, String> {
    let (base, token) = student(state.inner())?;
    let craft = lock(state.inner())?.design.craft.clone();
    blocking(move || {
        let c = Client::new(&base, Some(&token));
        let _: Created = c
            .post(
                "/api/me/gallery",
                &serde_json::json!({ "name": args.name, "note": args.note, "craft": craft }),
            )
            .map_err(net)?;
        let list: Vec<Entry> = c.get("/api/me/gallery").map_err(net)?;
        Ok(list.iter().map(row).collect())
    })
    .await
}

/// Opens a classmate's design in the builder.
#[tauri::command]
pub async fn gallery_load(
    state: tauri::State<'_, SharedState>,
    args: ServerId,
) -> Result<BuilderState, String> {
    let (base, token) = student(state.inner())?;
    let list: Vec<Entry> = blocking(move || {
        Client::new(&base, Some(&token))
            .get("/api/me/gallery")
            .map_err(net)
    })
    .await?;
    let e = list
        .into_iter()
        .find(|e| e.id == args.id)
        .ok_or("that design is no longer in the gallery")?;
    let mut s = lock(state.inner())?;
    let stack = game::stack_of(&e.craft).unwrap_or_default();
    let d = Design::from_craft(e.craft, stack, &s.tables);
    s.session = None;
    s.screen = Screen::Build;
    Ok(set_design(&mut s, d))
}

#[tauri::command]
pub async fn teacher_controls(
    state: tauri::State<'_, SharedState>,
    args: ServerId,
) -> Result<ClassControls, String> {
    let (base, key) = teacher(state.inner())?;
    blocking(move || {
        let c: Controls = Client::new(&base, Some(&key))
            .get(&format!("/api/classes/{}/controls", args.id))
            .map_err(net)?;
        Ok(controls_view(&c))
    })
    .await
}

#[tauri::command]
pub async fn teacher_set_controls(
    state: tauri::State<'_, SharedState>,
    args: SetControls,
) -> Result<ClassControls, String> {
    let c = controls_of(&args.controls);
    c.check()?;
    let (base, key) = teacher(state.inner())?;
    blocking(move || {
        let c: Controls = Client::new(&base, Some(&key))
            .post(&format!("/api/classes/{}/controls", args.class_id), &c)
            .map_err(net)?;
        Ok(controls_view(&c))
    })
    .await
}

#[tauri::command]
pub async fn teacher_gallery(
    state: tauri::State<'_, SharedState>,
    args: ServerId,
) -> Result<Vec<GalleryRow>, String> {
    let (base, key) = teacher(state.inner())?;
    blocking(move || {
        let list: Vec<Entry> = Client::new(&base, Some(&key))
            .get(&format!("/api/classes/{}/gallery", args.id))
            .map_err(net)?;
        Ok(list.iter().map(row).collect())
    })
    .await
}

#[tauri::command]
pub async fn gallery_hide(
    state: tauri::State<'_, SharedState>,
    args: HideArgs,
) -> Result<Vec<GalleryRow>, String> {
    let (base, key) = teacher(state.inner())?;
    blocking(move || {
        let c = Client::new(&base, Some(&key));
        let _: serde_json::Value = c
            .post(
                &format!("/api/gallery/{}/hide", args.id),
                &serde_json::json!({ "hidden": args.hidden }),
            )
            .map_err(net)?;
        let list: Vec<Entry> = c
            .get(&format!("/api/classes/{}/gallery", args.class_id))
            .map_err(net)?;
        Ok(list.iter().map(row).collect())
    })
    .await
}

/// Whether the design keeps to the class's part list in free play.
///
/// # Errors
/// The first part that is not allowed, by name.
pub fn parts_allowed(s: &super::Shared) -> Result<(), String> {
    let c = &s.class.settings.controls;
    if c.allowed_parts.is_empty() || s.class.active.is_some() {
        return Ok(());
    }
    for p in &s.design.stack {
        if !c.allowed_parts.iter().any(|a| a == &p.id) {
            let name = sandbox_parts::kit::kit_part(&p.id).map_or(p.id.as_str(), |k| k.name);
            return Err(format!(
                "your teacher has not switched on the {name} for this class"
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_calendar_date_is_right() {
        assert_eq!(month_day(0), (1, 1));
        assert_eq!(month_day(19_878), (6, 4));
        assert_eq!(month_day(20_454), (1, 1));
    }

    #[test]
    fn worksheets_escape_text_and_list_questions() {
        let l = library::lesson("rehbar_1").expect("lesson");
        let h = worksheet_html(l);
        assert!(h.contains("Rehbar-I"));
        assert!(h.contains("Sources"));
        assert_eq!(h.matches("class=\"box\"").count(), l.worksheet.len());
        assert_eq!(esc("<a & b>"), "&lt;a &amp; b&gt;");
    }

    #[test]
    fn a_flight_report_has_graphs_a_table_and_the_conclusion() {
        let d = Design::template(
            "sounding_rocket",
            &sandbox_chem::Tables::builtin().expect("t"),
        )
        .expect("template");
        let v = d.assembly.expect("assembly").vehicle;
        let mut x = sandbox_sim::Session::with_laws(v, 1, sandbox_core::flight::Laws::default());
        x.pilot = sandbox_sim::Pilot::ToOrbit;
        for _ in 0..1800 {
            x.frame(sandbox_core::rocket::Input::default());
        }
        let h = report_html("Hop", &x.recorder, "It <worked>.");
        assert_eq!(h.matches("<svg").count(), 2);
        assert!(h.matches("<tr>").count() > 10);
        assert!(h.contains("It &lt;worked&gt;."));
    }

    /// With `UPDATE_FIXTURES=1`, saves the lessons for the visual tests
    /// (as a teacher, with Rehbar-I featured).
    #[test]
    fn lessons_fixture() {
        let st = state_of(true, &Controls::default(), Some("rehbar_1"));
        assert!(st.lessons.iter().any(|l| l.featured));
        if std::env::var_os("UPDATE_FIXTURES").is_some() {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../ui/tests/visual/fixtures/lessons.json");
            std::fs::write(path, serde_json::to_vec_pretty(&st).expect("json")).expect("write");
        }
    }

    #[test]
    fn lessons_hide_answers_from_students() {
        let l = library::lesson("staging_study").expect("lesson");
        assert!(view(l, false, None).answer.is_empty());
        assert!(!view(l, true, None).answer.is_empty());
        assert_eq!(view(l, false, None).opens, "build");
    }
}
