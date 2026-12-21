//! Data packs on this computer, and the school's public library.
//!
//! A pack is checked again here before it is kept: challenges as missions,
//! planets by the planet editor, scripts by the parser and plug-ins by the
//! WebAssembly loader, which refuses any import. A signed pack whose
//! signature does not match is refused; one signed by a school this
//! computer has joined is marked as from the school. Pack challenges go into
//! the player's own challenges, which are never marked.

use crate::class_cmds::{blocking, net};
use crate::classroom::{self, Client};
use crate::files::Library;
use crate::ipc::{
    CollectionNewArgs, CollectionRow, LibRow, LibraryAct, LibraryShare, LibraryState, MissionForm,
    NameArg, PackContents, PackNamed, PackRow, PathArg, PlanetDesign, PluginTry,
};
use crate::{SharedState, lock};
use ed25519_dalek::{Signature, Verifier, VerifyingKey};
use sandbox_formats::datapack::{DataPack, PackChallenge, PackScript, from_hex, valid_id};
use sandbox_script::lang::{Readings, Script};
use sandbox_script::plugin::Plugin;
use serde_json::json;

/// How far to trust a pack: refuses a signature that does not match.
///
/// # Errors
/// A damaged or mismatched signature.
pub fn trust(p: &DataPack, trusted: &[String]) -> Result<&'static str, String> {
    if p.signature.is_empty() {
        return Ok("unsigned");
    }
    let key: [u8; 32] = from_hex(&p.public_key)
        .and_then(|b| b.try_into().ok())
        .ok_or("the pack's key is damaged")?;
    let key = VerifyingKey::from_bytes(&key).map_err(|_| "the pack's key is damaged")?;
    let sig = from_hex(&p.signature)
        .and_then(|b| Signature::from_slice(&b).ok())
        .ok_or("the pack's signature is damaged")?;
    key.verify(&p.signed_bytes(), &sig)
        .map_err(|_| "the pack was changed after it was signed, so it cannot be used".to_owned())?;
    Ok(if trusted.iter().any(|k| k == &p.public_key) {
        "school"
    } else {
        "signed"
    })
}

/// Checks every item the way the app would use it.
///
/// # Errors
/// The first item that is not usable, named.
pub fn check_contents(p: &DataPack) -> Result<(), String> {
    for c in &p.challenges {
        let f: MissionForm = serde_json::from_value(c.form.clone())
            .map_err(|e| format!("the challenge \"{}\": {e}", c.name))?;
        classroom::mission_of(&f).map_err(|e| format!("the challenge \"{}\": {e}", c.name))?;
    }
    for (i, v) in p.planets.iter().enumerate() {
        let d: PlanetDesign =
            serde_json::from_value(v.clone()).map_err(|e| format!("planet {}: {e}", i + 1))?;
        crate::v2::design_of(&d).map_err(|e| format!("the planet \"{}\": {e}", d.name))?;
    }
    for s in &p.scripts {
        Script::parse(&s.text, 1).map_err(|e| format!("the script \"{}\": {e}", s.name))?;
    }
    for (i, pl) in p.plugins.iter().enumerate() {
        Plugin::load(&p.wasm(i).unwrap_or_default())
            .map_err(|e| format!("the plug-in \"{}\": {e}", pl.name))?;
    }
    Ok(())
}

fn row(p: &DataPack, trust: &str) -> PackRow {
    let n = |x: usize| u32::try_from(x).unwrap_or(u32::MAX);
    PackRow {
        id: p.id.clone(),
        name: p.name.clone(),
        author: p.author.clone(),
        about: p.about.clone(),
        credits: p.credits.clone(),
        trust: trust.into(),
        challenges: n(p.challenges.len()),
        planets: n(p.planets.len()),
        scripts: n(p.scripts.len()),
        plugins: n(p.plugins.len()),
    }
}

fn read(lib: &Library, id: &str) -> Result<DataPack, String> {
    if !valid_id(id) {
        return Err("that is not a pack name".into());
    }
    let dir = lib.dir("packs").map_err(|e| format!("{e:?}"))?;
    let t = std::fs::read_to_string(dir.join(format!("{id}.json")))
        .map_err(|_| "that pack is not installed")?;
    DataPack::parse(&t)
}

/// The installed packs, by name.
#[must_use]
pub fn list(lib: &Library, trusted: &[String]) -> Vec<PackRow> {
    let Ok(dir) = lib.dir("packs") else {
        return Vec::new();
    };
    let mut out: Vec<PackRow> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let p = DataPack::parse(&std::fs::read_to_string(e.path()).ok()?).ok()?;
            let t = trust(&p, trusted).ok()?;
            Some(row(&p, t))
        })
        .collect();
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

/// Checks a pack and keeps it, replacing one with the same id.
///
/// # Errors
/// What is wrong with the pack.
pub fn install(lib: &Library, trusted: &[String], text: &str) -> Result<PackRow, String> {
    let p = DataPack::parse(text)?;
    let t = trust(&p, trusted)?;
    check_contents(&p)?;
    let dir = lib.dir("packs").map_err(|e| format!("{e:?}"))?;
    let b = serde_json::to_vec_pretty(&p).map_err(|e| e.to_string())?;
    Library::write_atomic(&dir.join(format!("{}.json", p.id)), &b).map_err(|e| format!("{e:?}"))?;
    Ok(row(&p, t))
}

/// What a pack holds, for the panel.
///
/// # Errors
/// If the pack is not installed.
pub fn open(lib: &Library, trusted: &[String], id: &str) -> Result<PackContents, String> {
    let p = read(lib, id)?;
    let t = trust(&p, trusted)?;
    Ok(PackContents {
        row: row(&p, t),
        challenges: p
            .challenges
            .iter()
            .map(|c| PackNamed {
                name: c.name.clone(),
                text: serde_json::from_value::<MissionForm>(c.form.clone())
                    .ok()
                    .and_then(|f| classroom::mission_of(&f).ok())
                    .map(|m| classroom::goal_words(&m.goal))
                    .unwrap_or_default(),
            })
            .collect(),
        planets: p
            .planets
            .iter()
            .filter_map(|v| serde_json::from_value(v.clone()).ok())
            .collect(),
        scripts: p
            .scripts
            .iter()
            .map(|s| PackNamed {
                name: s.name.clone(),
                text: s.text.clone(),
            })
            .collect(),
        plugins: p
            .plugins
            .iter()
            .map(|s| PackNamed {
                name: s.name.clone(),
                text: s.about.clone(),
            })
            .collect(),
    })
}

fn file_name(s: &str) -> String {
    let t: String = s
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                ' '
            }
        })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    t.chars().take(40).collect::<String>().trim().to_string()
}

/// Copies a pack's challenges into the player's own challenges.
///
/// # Errors
/// If the pack is not installed or a file cannot be written.
pub fn add_challenges(lib: &Library, id: &str) -> Result<u32, String> {
    let p = read(lib, id)?;
    let dir = lib.dir("challenges").map_err(|e| format!("{e:?}"))?;
    let mut n = 0;
    for c in &p.challenges {
        let name = file_name(&format!("{} - {}", p.name, c.name));
        if !crate::files::valid_name(&name) {
            continue;
        }
        let b = serde_json::to_vec_pretty(&c.form).map_err(|e| e.to_string())?;
        Library::write_atomic(&dir.join(format!("{name}.json")), &b)
            .map_err(|e| format!("{e:?}"))?;
        n += 1;
    }
    Ok(n)
}

/// One reading from a pack's plug-in.
///
/// # Errors
/// If the pack or plug-in is missing, or the plug-in fails or runs too long.
pub fn try_plugin(lib: &Library, a: &PluginTry) -> Result<f64, String> {
    let p = read(lib, &a.pack)?;
    let i = usize::try_from(a.index).unwrap_or(usize::MAX);
    let wasm = p.wasm(i).ok_or("the pack has no such plug-in")?;
    let mut pl = Plugin::load(&wasm)?;
    pl.read(&Readings {
        time_s: a.time_s,
        altitude_m: a.altitude_m,
        speed_m_s: a.speed_m_s,
        vertical_speed_m_s: a.vertical_m_s,
        apoapsis_m: 0.0,
        periapsis_m: 0.0,
        thrust_n: a.thrust_n,
        mass_kg: a.mass_kg,
    })
}

fn here(st: &SharedState) -> Result<(Option<Library>, Vec<String>), String> {
    let s = lock(st)?;
    Ok((s.library.clone(), s.class.settings.trusted_keys.clone()))
}

fn lib_of(l: Option<Library>) -> Result<Library, String> {
    l.ok_or_else(|| "there is nowhere to keep packs on this computer".into())
}

#[tauri::command]
pub fn pack_list(state: tauri::State<'_, SharedState>) -> Result<Vec<PackRow>, String> {
    let (l, t) = here(&state)?;
    Ok(l.map(|l| list(&l, &t)).unwrap_or_default())
}

#[tauri::command]
pub fn pack_install(
    state: tauri::State<'_, SharedState>,
    args: PathArg,
) -> Result<Vec<PackRow>, String> {
    let (l, t) = here(&state)?;
    let l = lib_of(l)?;
    let path = std::path::PathBuf::from(args.path.trim().trim_matches('"'));
    let meta = std::fs::metadata(&path).map_err(|_| "there is no file there")?;
    if meta.len() > sandbox_formats::datapack::MAX_BYTES as u64 {
        return Err("that file is too big to be a data pack".into());
    }
    let text = std::fs::read_to_string(&path).map_err(|_| "that file is not text")?;
    install(&l, &t, &text)?;
    Ok(list(&l, &t))
}

#[tauri::command]
pub fn pack_remove(
    state: tauri::State<'_, SharedState>,
    args: NameArg,
) -> Result<Vec<PackRow>, String> {
    let (l, t) = here(&state)?;
    let l = lib_of(l)?;
    if valid_id(&args.name)
        && let Ok(d) = l.dir("packs")
    {
        let _ = std::fs::remove_file(d.join(format!("{}.json", args.name)));
    }
    Ok(list(&l, &t))
}

#[tauri::command]
pub fn pack_open(
    state: tauri::State<'_, SharedState>,
    args: NameArg,
) -> Result<PackContents, String> {
    let (l, t) = here(&state)?;
    open(&lib_of(l)?, &t, &args.name)
}

#[tauri::command]
pub fn pack_add_challenges(
    state: tauri::State<'_, SharedState>,
    args: NameArg,
) -> Result<u32, String> {
    let (l, _) = here(&state)?;
    add_challenges(&lib_of(l)?, &args.name)
}

#[tauri::command]
pub fn plugin_try(state: tauri::State<'_, SharedState>, args: PluginTry) -> Result<f64, String> {
    let (l, _) = here(&state)?;
    try_plugin(&lib_of(l)?, &args)
}

// ---- The public library ----

/// The server, a key, and whether it is the teacher's.
fn conn(st: &SharedState) -> Result<(String, String, bool), String> {
    {
        let s = lock(st)?;
        if let Some((b, k)) = &s.class.teacher {
            return Ok((b.clone(), k.clone(), true));
        }
    }
    let (b, k) = crate::lessons::student(st)?;
    Ok((b, k, false))
}

fn fetch(c: &Client, teacher: bool) -> Result<LibraryState, String> {
    Ok(LibraryState {
        teacher,
        items: c.get("/api/library").map_err(net)?,
        queue: if teacher {
            c.get("/api/library/queue").map_err(net)?
        } else {
            Vec::new()
        },
        collections: c
            .get::<Vec<CollectionRow>>("/api/collections")
            .map_err(net)?,
    })
}

#[tauri::command]
pub async fn library_state(state: tauri::State<'_, SharedState>) -> Result<LibraryState, String> {
    let (b, k, t) = conn(&state)?;
    blocking(move || fetch(&Client::new(&b, Some(&k)), t)).await
}

/// Downloads a library item and installs it.
#[tauri::command]
pub async fn library_get(
    state: tauri::State<'_, SharedState>,
    args: crate::ipc::ServerId,
) -> Result<Vec<PackRow>, String> {
    let (b, k, _) = conn(&state)?;
    let p: DataPack = blocking(move || {
        Client::new(&b, Some(&k))
            .get(&format!("/api/library/{}/pack", args.id))
            .map_err(net)
    })
    .await?;
    let (l, t) = here(&state)?;
    let l = lib_of(l)?;
    install(
        &l,
        &t,
        &serde_json::to_string(&p).map_err(|e| e.to_string())?,
    )?;
    Ok(list(&l, &t))
}

/// Builds a pack from the player's own work and shares it.
#[tauri::command]
pub async fn library_share(
    state: tauri::State<'_, SharedState>,
    args: LibraryShare,
) -> Result<LibraryState, String> {
    let p = {
        let s = lock(&state)?;
        let lib = s
            .library
            .as_ref()
            .ok_or("there is nowhere to read your work from")?;
        let id = file_name(&args.name);
        let mut p = DataPack::new(
            if id.is_empty() { "pack" } else { &id },
            args.name.trim(),
            "me",
        );
        p.about = args.about.trim().to_string();
        let dir = lib.dir("challenges").map_err(|e| format!("{e:?}"))?;
        for n in &args.challenges {
            if !crate::files::valid_name(n) {
                continue;
            }
            let t = std::fs::read(dir.join(format!("{n}.json")))
                .map_err(|_| format!("there is no challenge called {n}"))?;
            let form: serde_json::Value = serde_json::from_slice(&t).map_err(|e| e.to_string())?;
            p.challenges.push(PackChallenge {
                name: n.clone(),
                form,
            });
        }
        if args.include_program && !s.play.text.trim().is_empty() {
            p.scripts.push(PackScript {
                name: "Program".into(),
                text: s.play.text.clone(),
            });
        }
        if let Some(d) = &args.planet {
            p.planets
                .push(serde_json::to_value(d).map_err(|e| e.to_string())?);
        }
        p.check()?;
        check_contents(&p)?;
        p
    };
    let (b, k, t) = conn(&state)?;
    blocking(move || {
        let c = Client::new(&b, Some(&k));
        let _: LibRow = c
            .post(
                "/api/library",
                &json!({"pack": p, "remix_of": args.remix_of}),
            )
            .map_err(net)?;
        fetch(&c, t)
    })
    .await
}

#[tauri::command]
pub async fn library_act(
    state: tauri::State<'_, SharedState>,
    args: LibraryAct,
) -> Result<LibraryState, String> {
    let (b, k, t) = conn(&state)?;
    blocking(move || {
        let c = Client::new(&b, Some(&k));
        let id = args.id;
        match args.act.as_str() {
            "rate" => {
                let _: LibRow = c
                    .post(
                        &format!("/api/library/{id}/rate"),
                        &json!({"stars": args.stars}),
                    )
                    .map_err(net)?;
            }
            "report" => {
                let _: serde_json::Value = c
                    .post(
                        &format!("/api/library/{id}/report"),
                        &json!({"reason": args.reason}),
                    )
                    .map_err(net)?;
            }
            "approve" | "reject" => {
                let _: LibRow = c
                    .post(
                        &format!("/api/library/{id}/moderate"),
                        &json!({"approve": args.act == "approve", "reason": args.reason}),
                    )
                    .map_err(net)?;
            }
            "collect" => {
                let _: CollectionRow = c
                    .post(
                        &format!("/api/collections/{}/items", args.collection),
                        &json!({"item": id}),
                    )
                    .map_err(net)?;
            }
            _ => return Err("that is not something the library does".into()),
        }
        fetch(&c, t)
    })
    .await
}

#[tauri::command]
pub async fn collection_create(
    state: tauri::State<'_, SharedState>,
    args: CollectionNewArgs,
) -> Result<LibraryState, String> {
    let (b, k, t) = conn(&state)?;
    blocking(move || {
        let c = Client::new(&b, Some(&k));
        let _: CollectionRow = c
            .post(
                "/api/collections",
                &json!({"title": args.title, "about": args.about}),
            )
            .map_err(net)?;
        fetch(&c, t)
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use sandbox_formats::datapack::{PackPlugin, to_hex};

    fn example() -> DataPack {
        let mut p = DataPack::new("Starter pack", "Starter pack", "Sandbox");
        p.about = "A heavy iron world to launch from, a two-stage autopilot script, and a kinetic energy gauge.".into();
        let iron = crate::v2::presets()
            .into_iter()
            .find(|e| e.id == "iron_world")
            .expect("iron world");
        p.planets
            .push(serde_json::to_value(iron.design).expect("planet"));
        p.scripts.push(PackScript {
            name: "Two-stage climb".into(),
            text: sandbox_script::lang::EXAMPLE.into(),
        });
        p.plugins.push(PackPlugin {
            name: "Kinetic energy".into(),
            about: "Half the mass times the speed squared, in megajoules.".into(),
            wasm_hex: to_hex(&wat::parse_str(sandbox_script::plugin::EXAMPLE_WAT).expect("wat")),
        });
        p
    }

    const EXAMPLE_PATH: &str = "../../../assets/packs/starter.datapack.json";

    #[test]
    fn the_example_pack_is_current_and_installs() {
        let text = serde_json::to_string_pretty(&example()).expect("json") + "\n";
        if std::env::var_os("UPDATE_FIXTURES").is_some() {
            std::fs::create_dir_all("../../../assets/packs").expect("dir");
            std::fs::write(EXAMPLE_PATH, &text).expect("write");
        }
        assert_eq!(
            std::fs::read_to_string(EXAMPLE_PATH).expect("example pack"),
            text,
            "run with UPDATE_FIXTURES=1"
        );

        let dir = tempfile::tempdir().expect("tmp");
        let lib = Library::open(dir.path()).expect("lib");
        let r = install(&lib, &[], &text).expect("install");
        assert_eq!(
            (r.trust.as_str(), r.planets, r.scripts, r.plugins),
            ("unsigned", 1, 1, 1)
        );
        assert_eq!(list(&lib, &[]).len(), 1);
        let c = open(&lib, &[], "Starter pack").expect("open");
        assert_eq!(c.planets[0].name, "Iron world");
        let ke = try_plugin(
            &lib,
            &PluginTry {
                pack: "Starter pack".into(),
                index: 0,
                time_s: 0.0,
                altitude_m: 0.0,
                speed_m_s: 1000.0,
                vertical_m_s: 0.0,
                mass_kg: 2000.0,
                thrust_n: 0.0,
            },
        )
        .expect("plug-in");
        assert!((ke - 1000.0).abs() < 1e-9, "{ke}");
    }

    #[test]
    fn signed_packs_are_checked_and_school_packs_marked() {
        use ed25519_dalek::{Signer, SigningKey};
        let key = SigningKey::from_bytes(&[7; 32]);
        let mut p = example();
        p.public_key = to_hex(key.verifying_key().as_bytes());
        p.signature = to_hex(&key.sign(&p.signed_bytes()).to_bytes());
        assert_eq!(trust(&p, &[]), Ok("signed"));
        assert_eq!(trust(&p, std::slice::from_ref(&p.public_key)), Ok("school"));
        p.scripts[0].text.push_str("\nthrottle(0)");
        assert!(
            trust(&p, &[])
                .unwrap_err()
                .contains("changed after it was signed")
        );
    }

    #[test]
    fn bad_contents_are_refused_by_name() {
        let mut p = example();
        p.plugins[0].wasm_hex = to_hex(
            &wat::parse_str(r#"(module (import "wasi" "fd_write" (func)) (func (export "read") (param f64 f64 f64 f64 f64 f64) (result f64) f64.const 0))"#)
                .expect("wat"),
        );
        assert!(check_contents(&p).unwrap_err().contains("wasi.fd_write"));
        let mut p = example();
        p.scripts[0].text = "while true:\n  open(\"/etc/passwd\")".into();
        assert!(check_contents(&p).unwrap_err().contains("the script"));
        let mut p = example();
        p.challenges.push(PackChallenge {
            name: "Broken".into(),
            form: json!({"title": 3}),
        });
        assert!(check_contents(&p).unwrap_err().contains("Broken"));
    }

    #[test]
    fn pack_challenges_become_own_challenges() {
        let dir = tempfile::tempdir().expect("tmp");
        let lib = Library::open(dir.path()).expect("lib");
        let mut p = example();
        let mut form = classroom::blank_form();
        form.title = "Reach 50 km".into();
        form.goal = "reach_altitude".into();
        form.altitude_km = 50.0;
        p.challenges.push(PackChallenge {
            name: "Reach 50 km".into(),
            form: serde_json::to_value(form).expect("form"),
        });
        install(&lib, &[], &serde_json::to_string(&p).expect("json")).expect("install");
        assert_eq!(add_challenges(&lib, "Starter pack"), Ok(1));
        assert!(
            lib.dir("challenges")
                .expect("dir")
                .join("Starter pack - Reach 50 km.json")
                .exists()
        );
    }

    /// With `UPDATE_FIXTURES=1`, saves the panels' data for the gallery.
    #[test]
    fn packs_fixture() {
        if std::env::var_os("UPDATE_FIXTURES").is_none() {
            return;
        }
        let dir = tempfile::tempdir().expect("tmp");
        let lib = Library::open(dir.path()).expect("lib");
        let text = std::fs::read_to_string(EXAMPLE_PATH).expect("example");
        install(&lib, &[], &text).expect("install");
        let item = |id: i64,
                    name: &str,
                    author: &str,
                    status: &str,
                    counts: Vec<u32>,
                    credits: Vec<&str>,
                    stars: f64,
                    ratings: i64,
                    mine: bool| {
            LibRow {
            id,
            name: name.into(),
            author: author.into(),
            about: match id {
                1 => "Launch from a heavy iron world and see why the same rocket barely leaves the pad.".into(),
                2 => "Three orbit challenges that get harder, with a climb script to start from.".into(),
                4 => "Two challenges: keep four people alive on the Moon for 90 days.".into(),
                _ => "A gauge for how hot the nose gets on the way down.".into(),
            },
            status: status.into(),
            reason: if status == "pending" && id == 3 { "reported".into() } else { String::new() },
            counts,
            credits: credits.into_iter().map(String::from).collect(),
            stars,
            ratings,
            reports: if id == 3 { vec!["The numbers look wrong".into(), "Gauge never changes".into(), "check it".into()] } else { Vec::new() },
            mine,
        }
        };
        let shelf = vec![
            item(
                1,
                "Iron world launches",
                "Ayesha",
                "approved",
                vec![0, 1, 1, 0],
                vec![],
                4.5,
                6,
                false,
            ),
            item(
                2,
                "Orbit ladder",
                "Bilal",
                "approved",
                vec![3, 0, 1, 0],
                vec!["Orbit kit by Ayesha"],
                4.0,
                3,
                true,
            ),
        ];
        let lib_state = LibraryState {
            teacher: true,
            items: shelf.clone(),
            queue: vec![
                item(
                    4,
                    "Moon base menu",
                    "Sana",
                    "pending",
                    vec![2, 0, 0, 0],
                    vec![],
                    0.0,
                    0,
                    false,
                ),
                item(
                    3,
                    "Heat gauge",
                    "Hamza",
                    "pending",
                    vec![0, 0, 0, 1],
                    vec![],
                    3.0,
                    2,
                    false,
                ),
            ],
            collections: vec![CollectionRow {
                id: 1,
                title: "Week 3: orbits".into(),
                about: "Start here before the orbit test.".into(),
                items: vec![shelf[1].clone()],
            }],
        };
        let v = json!({
            "packs": list(&lib, &[]),
            "contents": open(&lib, &[], "Starter pack").expect("open"),
            "library": lib_state,
        });
        std::fs::write(
            "../ui/tests/visual/fixtures/packs.json",
            serde_json::to_string_pretty(&v).expect("json") + "\n",
        )
        .expect("write");
    }
}
