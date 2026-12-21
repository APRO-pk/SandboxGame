//! The Explore screen: the dream-list tools (n-body, galaxy, radiation,
//! fluids, light, test stand, industry, imaginary lab, design coach) behind
//! one command. Each tool takes a small JSON object and answers with JSON;
//! the panel's own types live in `ui/src/explore/types.ts`.

use crate::ipc::ExploreAsk;
use crate::{SharedState, lock};
use sandbox_chem::substances::Database;
use sandbox_class::coach::{self, Aim};
use sandbox_explore::{fluids, galaxy, imaginary, industry, light, nbody, radiation, teststand};
use serde_json::{Value, json};

fn f(v: &Value, k: &str, d: f64) -> f64 {
    v.get(k)
        .and_then(Value::as_f64)
        .filter(|x| x.is_finite())
        .unwrap_or(d)
}
fn s<'a>(v: &'a Value, k: &str, d: &'a str) -> &'a str {
    v.get(k).and_then(Value::as_str).unwrap_or(d)
}
fn b(v: &Value, k: &str) -> bool {
    v.get(k).and_then(Value::as_bool).unwrap_or(false)
}
fn to<T: serde::Serialize>(t: T) -> Result<Value, String> {
    serde_json::to_value(t).map_err(|e| e.to_string())
}
fn db() -> Result<Database, String> {
    Database::builtin().map_err(|e| e.to_string())
}
fn edits(v: &Value) -> Vec<imaginary::Edit> {
    v.get("edits")
        .cloned()
        .and_then(|e| serde_json::from_value(e).ok())
        .unwrap_or_default()
}

/// Runs one tool. Pure: everything it needs is in `input`.
///
/// # Errors
/// An unknown tool or input the tool refuses.
pub fn run_tool(tool: &str, i: &Value) -> Result<Value, String> {
    match tool {
        "nbody_scenes" => to(nbody::SCENES
            .iter()
            .filter_map(|id| nbody::scene(id, 1.0))
            .map(|sc| json!({ "id": sc.id, "name": sc.name, "about": sc.about }))
            .collect::<Vec<_>>()),
        "nbody" => {
            let sc = nbody::scene(
                s(i, "scene", "earth_moon"),
                f(i, "mass_scale", 1.0).clamp(0.01, 1000.0),
            )
            .ok_or("unknown scene")?;
            let r = nbody::run(&sc, f(i, "days", 60.0).clamp(1.0, 20_000.0), 600);
            to(json!({ "scene": sc, "run": r }))
        }
        "radiation" => {
            let bl = radiation::belts(s(i, "planet", "earth")).ok_or("unknown planet")?;
            let pe = f(i, "perigee_km", 400.0).clamp(100.0, 200_000.0);
            let ap = f(i, "apogee_km", 400.0).clamp(pe, 400_000.0);
            to(radiation::orbit_dose(
                &bl,
                pe,
                ap,
                f(i, "shield_mm", 2.0).clamp(0.0, 50.0),
                f(i, "years", 1.0).clamp(0.01, 30.0),
            ))
        }
        "sky" => to(json!({
            "stars": galaxy::sky(f(i, "years", 0.0).clamp(-2.0e6, 2.0e6)),
            "lines": galaxy::LINES,
        })),
        "fluids_list" => to(json!({ "fluids": fluids::FLUIDS, "shapes": fluids::SHAPES })),
        "pipe" => {
            let fl = fluids::fluid(s(i, "fluid", "water")).ok_or("unknown fluid")?;
            to(fluids::pipe(
                &fl,
                f(i, "diameter_mm", 25.0),
                f(i, "length_m", 10.0),
                f(i, "dp_kpa", 50.0),
            )?)
        }
        "drain" => to(fluids::drain(
            f(i, "tank_m2", 1.0).clamp(0.01, 100.0),
            f(i, "hole_mm", 30.0).clamp(1.0, 500.0),
            f(i, "height_m", 2.0).clamp(0.05, 50.0),
        )),
        "around" => to(fluids::around(
            s(i, "shape", "circle"),
            f(i, "re", 100.0).clamp(5.0, 400.0),
            160,
            64,
            f(i, "steps", 3000.0).clamp(200.0, 6000.0) as u32,
        )?),
        "light_list" => to(json!({
            "elements": light::elements(),
            "media": light::MEDIA,
            "isotopes": light::ISOTOPES,
        })),
        "mystery" => {
            let m = light::mystery(f(i, "seed", 1.0) as u64, b(i, "shift"));
            to(
                json!({ "seed": m.seed, "lines": m.lines, "shift": m.shift, "count": m.answer.len() }),
            )
        }
        "mystery_check" => {
            let m = light::mystery(f(i, "seed", 1.0) as u64, b(i, "shift"));
            let guess: Vec<String> = i
                .get("guess")
                .cloned()
                .and_then(|g| serde_json::from_value(g).ok())
                .unwrap_or_default();
            let (ok, words) = light::check(&m, &guess);
            to(json!({ "ok": ok, "words": words }))
        }
        "refract" => to(light::refract(
            f(i, "n1", 1.0003),
            f(i, "n2", 1.333),
            f(i, "in_deg", 30.0).clamp(0.0, 89.9),
        )),
        "lens" => to(light::lens(f(i, "f_cm", 10.0), f(i, "u_cm", 30.0))),
        "decay" => to(light::decay(
            f(i, "half_life_days", 8.02).max(1e-6),
            f(i, "atoms", 1000.0).clamp(10.0, 20_000.0) as u32,
            f(i, "half_lives", 5.0).clamp(0.5, 10.0),
            f(i, "seed", 1.0) as u64,
        )),
        "stand_list" => {
            to(json!({ "propellants": teststand::PROPELLANTS, "example": teststand::EXAMPLE_CSV }))
        }
        "stand" => {
            let c = teststand::parse(s(i, "csv", ""))?;
            let r = teststand::analyse(
                &c,
                s(i, "propellant", "black_powder"),
                f(i, "prop_g", 12.5),
                f(i, "dry_g", 60.0),
                f(i, "diameter_mm", 24.0),
            )?;
            to(json!({ "curve": c, "report": r }))
        }
        "industry_list" => to(json!({ "plants": industry::PLANTS, "cells": industry::CELLS })),
        "plant" => to(industry::run(
            &db()?,
            s(i, "plant", "haber"),
            f(i, "temp_c", 450.0).clamp(100.0, 1000.0),
            f(i, "pressure_bar", 200.0).clamp(1.0, 1000.0),
            b(i, "catalyst"),
            b(i, "recycle"),
            f(i, "feed_kmol_h", 1000.0).clamp(1.0, 100_000.0),
        )?),
        "electrolysis" => to(industry::electrolysis(
            s(i, "cell", "copper"),
            f(i, "amps", 10.0),
            f(i, "hours", 1.0),
            f(i, "efficiency", 0.95),
        )?),
        "imaginary_list" => {
            let d = db()?;
            to(d.substances
                .iter()
                .map(|x| json!({ "id": x.record.id, "name": x.record.name, "formula": x.record.formula, "dhf": x.record.dhf_kj_mol }))
                .collect::<Vec<_>>())
        }
        "imaginary_engine" => to(imaginary::compare_engine(
            &db()?,
            &edits(i),
            s(i, "fuel", "methane"),
            i.get("oxidiser").and_then(Value::as_str),
            f(i, "of", 3.4),
        )?),
        "imaginary_reaction" => {
            let grams: Vec<f64> = i
                .get("grams")
                .cloned()
                .and_then(|g| serde_json::from_value(g).ok())
                .unwrap_or_default();
            to(imaginary::compare_reaction(
                &db()?,
                &edits(i),
                s(i, "equation", "CH4 + 2O2 -> CO2 + 2H2O"),
                &grams,
            )?)
        }
        _ => Err(format!("unknown tool {tool}")),
    }
}

/// The Explore screen's one command.
#[tauri::command]
pub async fn explore(
    state: tauri::State<'_, SharedState>,
    args: ExploreAsk,
) -> Result<Value, String> {
    if args.tool == "coach" {
        let s = lock(state.inner())?;
        let a = s.design.assembly.as_ref().map_err(Clone::clone)?;
        let aim = match s_aim(&args.input) {
            Some(km) => Aim::Altitude(km),
            None if args.input.get("aim").and_then(Value::as_str) == Some("orbit") => Aim::Orbit,
            None => Aim::Anything,
        };
        let (facts, qs) = coach::coach(a, aim);
        return to(json!({ "facts": facts, "questions": qs }));
    }
    let tool = args.tool.clone();
    let input = args.input.clone();
    let out = crate::class_cmds::blocking(move || run_tool(&tool, &input)).await?;
    if let Ok(mut s) = lock(state.inner()) {
        crate::play::record(&mut s, "explore");
    }
    Ok(out)
}

fn s_aim(v: &Value) -> Option<f64> {
    (v.get("aim").and_then(Value::as_str) == Some("altitude")).then(|| f(v, "km", 10.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_tool_answers() {
        for (t, i) in [
            ("nbody_scenes", json!({})),
            ("nbody", json!({"scene":"sun_jupiter","days":400})),
            ("radiation", json!({"perigee_km":300,"apogee_km":35786})),
            ("sky", json!({"years":50000})),
            ("fluids_list", json!({})),
            ("pipe", json!({"fluid":"water"})),
            ("drain", json!({})),
            ("around", json!({"shape":"wing","steps":200})),
            ("light_list", json!({})),
            ("mystery", json!({"seed":3})),
            ("mystery_check", json!({"seed":3,"guess":["H"]})),
            ("refract", json!({})),
            ("lens", json!({})),
            ("decay", json!({})),
            ("stand_list", json!({})),
            ("stand", json!({"csv": teststand::EXAMPLE_CSV})),
            ("industry_list", json!({})),
            ("plant", json!({"catalyst":true,"recycle":true})),
            ("electrolysis", json!({})),
            ("imaginary_list", json!({})),
            (
                "imaginary_engine",
                json!({"oxidiser":"oxygen","edits":[{"id":"methane","dhf_kj_mol":150.0}]}),
            ),
            ("imaginary_reaction", json!({"grams":[16.0, 64.0]})),
        ] {
            let v = run_tool(t, &i).unwrap_or_else(|e| panic!("{t}: {e}"));
            assert!(!v.is_null(), "{t}");
        }
        let m = run_tool("mystery", &json!({"seed":3})).expect("m");
        assert!(
            m.get("answer").is_none(),
            "the mystery must not give away its answer"
        );
        assert!(run_tool("nope", &json!({})).is_err());
    }

    /// With `UPDATE_FIXTURES=1`, saves answers for the gallery's Explore pages.
    #[test]
    fn explore_fixture() {
        let all = json!({
            "scenes": run_tool("nbody_scenes", &json!({})).expect("s"),
            "nbody": run_tool("nbody", &json!({"scene":"sun_jupiter","days":4333*3})).expect("n"),
            "radiation": run_tool("radiation", &json!({"perigee_km":250,"apogee_km":35786,"shield_mm":2})).expect("r"),
            "sky": run_tool("sky", &json!({"years":0})).expect("k"),
            "fluids": run_tool("fluids_list", &json!({})).expect("f"),
            "pipe": run_tool("pipe", &json!({"fluid":"water","diameter_mm":25,"length_m":10,"dp_kpa":50})).expect("p"),
            "drain": run_tool("drain", &json!({})).expect("d"),
            "around": run_tool("around", &json!({"shape":"circle","re":100,"steps":2500})).expect("a"),
            "light": run_tool("light_list", &json!({})).expect("l"),
            "mystery": run_tool("mystery", &json!({"seed":7})).expect("m"),
            "refract": run_tool("refract", &json!({"n1":1.0003,"n2":1.52,"in_deg":40})).expect("rf"),
            "lens": run_tool("lens", &json!({"f_cm":10,"u_cm":30})).expect("le"),
            "decay": run_tool("decay", &json!({"half_life_days":8.02,"atoms":1000,"half_lives":5,"seed":1})).expect("de"),
            "standList": run_tool("stand_list", &json!({})).expect("sl"),
            "stand": run_tool("stand", &json!({"csv": teststand::EXAMPLE_CSV, "prop_g":12.5, "dry_g":60, "diameter_mm":24})).expect("st"),
            "industry": run_tool("industry_list", &json!({})).expect("il"),
            "plant": run_tool("plant", &json!({"plant":"haber","temp_c":450,"pressure_bar":200,"catalyst":true,"recycle":true})).expect("pl"),
            "electrolysis": run_tool("electrolysis", &json!({"cell":"copper","amps":10,"hours":1,"efficiency":0.95})).expect("el"),
            "substances": run_tool("imaginary_list", &json!({})).expect("il"),
            "imaginary": run_tool("imaginary_engine", &json!({"fuel":"methane","oxidiser":"oxygen","of":3.4,"edits":[{"id":"methane","dhf_kj_mol":150.0}]})).expect("im"),
        });
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../ui/tests/visual/fixtures/explore.json");
        let text = serde_json::to_string(&all).expect("json");
        if std::env::var_os("UPDATE_FIXTURES").is_some() {
            std::fs::write(&p, text).expect("write");
        }
    }
}
