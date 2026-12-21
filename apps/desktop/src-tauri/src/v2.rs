//! Version 2 commands: the planet editor and the scenario roller.

use crate::ipc::{
    BaseDay, BaseDesign, BaseEntry, BaseRun, PlanetDesign, PlanetEntry, PlanetLayer, PlanetReport,
    RollAsk, RollView, WorldState,
};
use crate::{SharedState, classroom, lock};
use sandbox_game::roller;
use sandbox_orbits::planet::{self, Air, Design, Layer, Material};

fn material(s: &str) -> Result<Material, String> {
    Ok(match s {
        "iron" => Material::Iron,
        "rock" => Material::Rock,
        "water" => Material::Water,
        "ice" => Material::Ice,
        "gas" => Material::Gas,
        _ => return Err(format!("{s} is not a planet material")),
    })
}

fn material_id(m: Material) -> &'static str {
    match m {
        Material::Iron => "iron",
        Material::Rock => "rock",
        Material::Water => "water",
        Material::Ice => "ice",
        Material::Gas => "gas",
    }
}

fn air(s: &str) -> Result<Air, String> {
    Ok(match s {
        "nitrogen" => Air::Nitrogen,
        "carbon_dioxide" => Air::CarbonDioxide,
        "hydrogen" => Air::Hydrogen,
        _ => return Err(format!("{s} is not a kind of air")),
    })
}

fn air_id(a: Air) -> &'static str {
    match a {
        Air::Nitrogen => "nitrogen",
        Air::CarbonDioxide => "carbon_dioxide",
        Air::Hydrogen => "hydrogen",
    }
}

pub fn design_of(v: &PlanetDesign) -> Result<Design, String> {
    let name = v.name.trim();
    if name.is_empty() || name.chars().count() > 40 {
        return Err("give the planet a name of up to 40 letters".into());
    }
    Ok(Design {
        name: name.into(),
        layers: v
            .layers
            .iter()
            .map(|l| {
                Ok(Layer {
                    material: material(&l.material)?,
                    thickness_km: l.thickness_km,
                })
            })
            .collect::<Result<_, String>>()?,
        day_hours: v.day_hours,
        air_bar: v.air_bar,
        air: air(&v.air)?,
    })
}

fn view_of(d: &Design) -> PlanetDesign {
    PlanetDesign {
        name: d.name.clone(),
        layers: d
            .layers
            .iter()
            .map(|l| PlanetLayer {
                material: material_id(l.material).into(),
                thickness_km: l.thickness_km,
            })
            .collect(),
        day_hours: d.day_hours,
        air_bar: d.air_bar,
        air: air_id(d.air).into(),
    }
}

fn report_of(d: &Design) -> Result<PlanetReport, String> {
    let r = d.report()?;
    Ok(PlanetReport {
        radius_km: r.radius_km,
        mass_earths: r.mass_earths,
        density_kg_m3: r.density_kg_m3,
        gravity_m_s2: r.gravity_m_s2,
        gravity_g: r.gravity_g,
        escape_km_s: r.escape_km_s,
        orbit_km_s: r.orbit_km_s,
        stationary_km: r.stationary_km,
        air_density_kg_m3: r.air_density_kg_m3,
        keeps_air: r.keeps_air,
        gravity_scale: r.gravity_scale,
        air_density_scale: r.air_density_scale,
        layer_mass_share: r.layer_mass_share,
        notes: r.notes,
    })
}

#[must_use]
pub fn presets() -> Vec<PlanetEntry> {
    planet::presets()
        .into_iter()
        .filter_map(|(id, d)| {
            Some(PlanetEntry {
                id: id.into(),
                design: view_of(&d),
                report: report_of(&d).ok()?,
            })
        })
        .collect()
}

#[tauri::command]
pub fn planet_presets() -> Vec<PlanetEntry> {
    presets()
}

#[tauri::command]
pub fn planet_report(args: PlanetDesign) -> Result<PlanetReport, String> {
    report_of(&design_of(&args)?)
}

/// Flies the next launch under the planet's gravity and air.
#[tauri::command]
pub fn planet_fly(
    state: tauri::State<'_, SharedState>,
    args: PlanetDesign,
) -> Result<WorldState, String> {
    let r = design_of(&args)?.report()?;
    let mut s = lock(&state)?;
    if s.class.settings.controls.lock_laws {
        return Err("your teacher has locked the laws to Earth's for this class".into());
    }
    s.free_laws.gravity_scale = r.gravity_scale;
    s.free_laws.air_density_scale = r.air_density_scale;
    crate::play::record(&mut s, "planet_flown");
    Ok(crate::world_of(&s))
}

/// (year, month, day) of `days` since 1970-01-01.
fn civil(days: i64) -> (i32, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    (
        i32::try_from(y).unwrap_or(2026),
        u32::try_from(m).unwrap_or(1),
        u32::try_from(d).unwrap_or(1),
    )
}

fn now() -> std::time::Duration {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
}

pub fn roll_view(ask: &RollAsk) -> Result<RollView, String> {
    let seed = if ask.daily {
        let (y, m, d) = civil(i64::try_from(now().as_secs() / 86_400).unwrap_or(0));
        roller::daily(y, m, d)
    } else if let Some(c) = ask.code.as_deref().filter(|c| !c.trim().is_empty()) {
        roller::seed_of(c)?
    } else {
        // A fresh roll: the clock is only a source of variety here; the code
        // is what the mission is made from.
        u64::try_from(now().as_nanos() & ((1 << 40) - 1)).unwrap_or(0)
    };
    let r = roller::roll(seed);
    Ok(RollView {
        code: r.code,
        daily: ask.daily,
        world: r.world,
        title: r.mission.title.clone(),
        brief: r.mission.brief.clone(),
        form: classroom::form_of(&r.mission),
    })
}

#[tauri::command]
pub fn roll_scenario(args: RollAsk) -> Result<RollView, String> {
    roll_view(&args)
}

// ---- Survival bases ----

use sandbox_vehicles::base::{self, Shortage, Site};

fn base_view(d: &base::Design, days: u32) -> BaseDesign {
    BaseDesign {
        site: if d.site == Site::Moon { "moon" } else { "mars" }.into(),
        crew: d.crew,
        solar_kw: d.solar_kw,
        battery_kwh: d.battery_kwh,
        reactor_kw: d.reactor_kw,
        electrolysis: d.electrolysis,
        recycling: d.recycling,
        sabatier: d.sabatier,
        greenhouse_m2: d.greenhouse_m2,
        o2_kg: d.o2_kg,
        water_kg: d.water_kg,
        food_kg: d.food_kg,
        ice_kg_day: d.ice_kg_day,
        days,
    }
}

fn base_of(v: &BaseDesign) -> Result<base::Design, String> {
    Ok(base::Design {
        site: match v.site.as_str() {
            "moon" => Site::Moon,
            "mars" => Site::Mars,
            _ => return Err("a base is on the Moon or Mars".into()),
        },
        crew: v.crew,
        solar_kw: v.solar_kw,
        battery_kwh: v.battery_kwh,
        reactor_kw: v.reactor_kw,
        electrolysis: v.electrolysis,
        recycling: v.recycling,
        sabatier: v.sabatier,
        greenhouse_m2: v.greenhouse_m2,
        o2_kg: v.o2_kg,
        water_kg: v.water_kg,
        food_kg: v.food_kg,
        ice_kg_day: v.ice_kg_day,
    })
}

#[tauri::command]
pub fn base_presets() -> Vec<BaseEntry> {
    base::presets()
        .into_iter()
        .map(|(id, name, d)| BaseEntry {
            id: id.into(),
            name: name.into(),
            design: base_view(&d, 180),
        })
        .collect()
}

pub fn base_result(v: &BaseDesign) -> Result<BaseRun, String> {
    if !(1..=1000).contains(&v.days) {
        return Err("run a base for 1 to 1000 days".into());
    }
    let r = base_of(v)?.run(v.days)?;
    let (ended, ended_day, verdict) = match r.ended {
        None => (None, None, format!("The crew lasted all {} days.", v.days)),
        Some((s, day)) => {
            let (id, words) = match s {
                Shortage::Oxygen => ("oxygen", "ran out of oxygen"),
                Shortage::Water => ("water", "ran out of water"),
                Shortage::Food => ("food", "ran out of food"),
                Shortage::Power => ("power", "lost power for heat and air"),
            };
            (
                Some(id.to_string()),
                Some(day),
                format!("On day {day} the base {words}."),
            )
        }
    };
    Ok(BaseRun {
        days: r
            .days
            .iter()
            .map(|d| BaseDay {
                day: d.day,
                o2_kg: d.o2_kg,
                water_kg: d.water_kg,
                food_kg: d.food_kg,
                battery_kwh: d.battery_kwh,
                dark_hours: d.dark_hours,
            })
            .collect(),
        ended,
        ended_day,
        verdict,
        power_need_kw: r.power_need_kw,
        o2_made_kg_day: r.o2_made_kg_day,
        water_back_kg_day: r.water_back_kg_day,
        food_grown_kg_day: r.food_grown_kg_day,
    })
}

#[tauri::command]
pub fn base_run(state: tauri::State<'_, SharedState>, args: BaseDesign) -> Result<BaseRun, String> {
    let r = base_result(&args)?;
    if let Ok(mut s) = lock(&state) {
        crate::play::record(&mut s, "base_run");
    }
    Ok(r)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presets_round_trip_through_the_editor() {
        for e in presets() {
            let d = design_of(&e.design).expect("design");
            assert_eq!(view_of(&d), e.design);
        }
    }

    #[test]
    fn a_rolled_code_gives_a_valid_form() {
        let v = roll_view(&RollAsk {
            code: Some("7K3QX2MD".into()),
            daily: false,
        })
        .expect("roll");
        assert_eq!(v.code, "7K3QX2MD");
        classroom::mission_of(&v.form).expect("valid");
        assert!(
            roll_view(&RollAsk {
                code: Some("nope".into()),
                daily: false
            })
            .is_err()
        );
        let d = roll_view(&RollAsk {
            code: None,
            daily: true,
        })
        .expect("daily");
        assert_eq!(
            d.code,
            roll_view(&RollAsk {
                code: None,
                daily: true
            })
            .expect("again")
            .code
        );
    }

    #[test]
    fn the_calendar_is_right() {
        assert_eq!(civil(0), (1970, 1, 1));
        assert_eq!(civil(20_442), (2025, 12, 20));
        assert_eq!(civil(11_016), (2000, 2, 29));
    }

    /// With `UPDATE_FIXTURES=1`, saves planet presets and a roll for the
    /// visual tests.
    #[test]
    fn v2_fixture() {
        let bases = base_presets();
        let v = serde_json::json!({
            "bases": bases,
            "base_run": base_result(&bases[0].design).expect("run"),
            "planets": presets(),
            "roll": roll_view(&RollAsk { code: Some("7K3QX2MD".into()), daily: false }).expect("roll"),
        });
        if std::env::var_os("UPDATE_FIXTURES").is_some() {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../ui/tests/visual/fixtures/v2.json");
            std::fs::write(path, serde_json::to_vec_pretty(&v).expect("json")).expect("write");
        }
    }
}
