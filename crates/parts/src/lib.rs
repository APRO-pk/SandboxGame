//! Parts for the sandbox: materials, the starter kit, the template rockets,
//! and turning a craft file into the bodies the simulation flies.
//!
//! Simulation crate: no UI, file or network I/O, and the same determinism
//! rules as `sandbox-core` (see `clippy.toml`).

pub mod assemble;
pub mod kit;
pub mod lab;
pub mod materials;

pub use assemble::{AssembleError, Assembly, assemble};

#[cfg(test)]
mod tests {
    use super::*;
    use sandbox_chem::Tables;
    use sandbox_core::vehicle::BodyKind;

    fn tables() -> Tables {
        Tables::builtin().expect("tables")
    }

    #[test]
    fn every_template_is_a_valid_craft_that_round_trips() {
        for (id, c) in kit::templates() {
            c.check().unwrap_or_else(|e| panic!("{id}: {e}"));
            let back = sandbox_formats::craft::CraftFile::parse(&c.to_json())
                .unwrap_or_else(|e| panic!("{id}: {e}"));
            assert_eq!(back, c, "{id}");
        }
    }

    #[test]
    fn every_kit_part_assembles() {
        let t = tables();
        for k in kit::starter_kit() {
            let mut c = kit::sounding_rocket();
            c.parts.push(sandbox_formats::craft::Part {
                parent: Some(0),
                attach_m: [0.0, -5.0, 0.0],
                rotation_mdeg: [0; 3],
                material: k.material.into(),
                symmetry: 1,
                kind: k.kind.clone(),
            });
            let a = assemble(&c, &t).unwrap_or_else(|e| panic!("{}: {e}", k.id));
            let b = a.vehicle.bodies.last().expect("body");
            assert!(b.mass_kg() > 0.0, "{}", k.id);
            assert!(b.axial_strength_n > 0.0, "{}", k.id);
        }
        assert_eq!(kit::starter_kit().len(), 12);
    }

    #[test]
    fn symmetry_places_copies_round_the_axis() {
        let a = assemble(&kit::kerosene_orbiter(), &tables()).expect("assembles");
        let fins: Vec<_> = a
            .vehicle
            .bodies
            .iter()
            .filter(|b| b.kind == BodyKind::Fin)
            .collect();
        assert_eq!(fins.len(), 4);
        let sum: [f64; 3] = fins.iter().fold([0.0; 3], |s, b| {
            [s[0] + b.position_m[0], s[1], s[2] + b.position_m[2]]
        });
        assert!(sum[0].abs() < 1e-9 && sum[2].abs() < 1e-9, "{sum:?}");
        let ys: Vec<f64> = fins.iter().map(|b| b.position_m[1]).collect();
        assert!(ys.iter().all(|y| (y - ys[0]).abs() < 1e-9));
        let c = kit::kerosene_orbiter();
        let fin_part = c.parts.len() - 1;
        assert!(matches!(
            c.parts[fin_part].kind,
            sandbox_formats::craft::PartKind::Fin { .. }
        ));
        assert_eq!(a.part_of.iter().filter(|&&p| p == fin_part).count(), 4);
    }

    #[test]
    fn engines_get_their_numbers_from_the_tables() {
        let a = assemble(&kit::kerosene_orbiter(), &tables()).expect("assembles");
        let e = a.vehicle.bodies[0].engine.expect("engine");
        let isp_vac = e.isp_s(0.0);
        let isp_sl = e.isp_s(101_325.0);
        assert!((300.0..345.0).contains(&isp_vac), "vacuum Isp {isp_vac}");
        assert!(isp_sl < isp_vac && isp_sl > 250.0, "sea-level Isp {isp_sl}");
    }

    #[test]
    fn templates_lift_off_and_have_the_delta_v_they_need() {
        let t = tables();
        for (id, c) in kit::templates() {
            let a = assemble(&c, &t).unwrap_or_else(|e| panic!("{id}: {e}"));
            let dv = a.vehicle.stage_delta_v();
            let total: f64 = dv.iter().map(|s| s.vacuum_m_s).sum();
            let bal = a.vehicle.balance(&vec![true; a.vehicle.bodies.len()]);
            eprintln!(
                "{id}: {:.0} kg, cost {:.0}, stability {:.2} cal, stages {:?}, total {total:.0} m/s",
                bal.mass_kg,
                a.cost(),
                bal.stability_calibers(),
                dv.iter()
                    .map(|s| (
                        s.vacuum_m_s.round(),
                        (s.thrust_to_weight_sl * 100.0).round() / 100.0,
                        s.burn_s.round()
                    ))
                    .collect::<Vec<_>>()
            );
            assert!(
                dv[0].thrust_to_weight_sl > 1.2,
                "{id}: lift-off TWR {}",
                dv[0].thrust_to_weight_sl
            );
            if id == "sounding_rocket" {
                // It has fins to keep its nose into the wind. The orbiters,
                // like real ones, lean on their gimbals instead.
                assert!(bal.stability_calibers() > 0.5, "{id} is unstable");
            } else {
                assert!(total > 9_400.0, "{id}: {total} m/s");
            }
        }
    }
}
