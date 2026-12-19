//! Flies a template with the autopilot and prints it every 10 seconds:
//! `cargo run -p sandbox-parts --example fly -- kerosene_orbiter`
use sandbox_core::flight::{AUTOPILOT_TARGET_M, Flight, Status, autopilot};

fn main() {
    let id = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "kerosene_orbiter".into());
    let Some((_, craft)) = sandbox_parts::kit::templates()
        .into_iter()
        .find(|(t, _)| *t == id)
    else {
        eprintln!("no template {id}");
        return;
    };
    let tables = sandbox_chem::Tables::builtin().expect("tables");
    let a = sandbox_parts::assemble(&craft, &tables).expect("assembles");
    let mut f = Flight::new(a.vehicle, 1);
    for t in 0..(60 * 60 * 40) {
        let i = autopilot(&f, AUTOPILOT_TARGET_M);
        f.step(i);
        let r = f.readout;
        if t % 300 == 0
            || matches!(
                f.status,
                Status::Crashed | Status::BrokeUp | Status::Landed | Status::Failed
            )
        {
            let (lo, hi) = f.apsides_altitude_m().unwrap_or((f64::NAN, f64::NAN));
            println!(
                "t {:5.0}s {:?} alt {:7.1}km v {:6.0} pitch {:5.1} pro {:5.1} q {:6.0} aoa {:5.2} thr {:4.2} lo {:7.1} hi {:7.1} m {:7.0} load {:.2} b{} stage {}",
                t as f64 / 60.0,
                f.status,
                r.altitude_m / 1e3,
                r.speed_m_s,
                f64::from(f.input.pitch_mdeg) / 1000.0,
                f.prograde_pitch_deg(),
                r.dynamic_pressure_pa,
                r.angle_of_attack_rad.to_degrees(),
                r.throttle,
                lo / 1e3,
                hi / 1e3,
                r.balance.mass_kg,
                r.worst_load,
                r.worst_body,
                f.next_stage
            );
            if f.status != Status::Flying && f.status != Status::OnPad {
                println!("{:?}", f.failure);
                break;
            }
        }
    }
}
