//! The chemistry lab screen: one bench, its instruments, and what has
//! reacted, as the panels show it. The bench steps on the sim thread at 60
//! ticks a second (times the speed); the window draws its view.

use crate::ipc::{LabControl, LabExperiment, LabReaction, LabReading, LabSummary};
use sandbox_bench::experiments::{EXPERIMENTS, Experiment, Instruments, setup};
use sandbox_bench::species::{PACKET_MOL, Phase, SPECIES, get};
use sandbox_bench::{Bench, view};
use sandbox_render::pixel;

/// Litres a mole of gas fills at 25 °C and 1 atm, as the bench's syringes
/// count it.
const MOLAR_VOLUME_L: f64 = 24.465;
/// Ticks a second.
const TICKS_PER_S: f64 = 60.0;
/// Speeds the lab can run at.
pub const SPEEDS: [u32; 3] = [1, 4, 16];

/// The open experiment.
pub struct Lab {
    pub experiment: Experiment,
    pub bench: Bench,
    pub inst: Instruments,
    pub running: bool,
    pub speed: u32,
    seed: u64,
}

/// `name` with its first letter in capitals, as panel labels show it.
fn capitalised(name: &str) -> String {
    let mut c = name.chars();
    c.next()
        .map(|f| f.to_uppercase().chain(c).collect())
        .unwrap_or_default()
}

/// The experiments the lab offers.
#[must_use]
pub fn list() -> Vec<LabExperiment> {
    EXPERIMENTS
        .iter()
        .map(|e| LabExperiment {
            id: e.id.into(),
            title: e.title.into(),
            level: e.level,
            question: e.question.into(),
        })
        .collect()
}

/// The colour ramp of each material the bench view uses, in order.
#[must_use]
pub fn materials() -> Vec<&'static str> {
    let mut m: Vec<&str> = SPECIES.iter().map(|s| s.ramp).collect();
    m.push("flame_bench");
    debug_assert_eq!(m.len(), view::MATERIALS);
    m
}

/// The bench's lights for the pixel pass.
#[must_use]
pub fn lights(v: &view::View) -> Vec<pixel::Light> {
    v.lights
        .iter()
        .map(|l| pixel::Light {
            x: l.x,
            y: l.y,
            radius: l.radius,
            intensity: l.intensity,
        })
        .collect()
}

impl Lab {
    /// Opens an experiment by id, set up fresh.
    pub fn open(id: &str) -> Result<Lab, String> {
        let experiment = *EXPERIMENTS
            .iter()
            .find(|e| e.id == id)
            .ok_or_else(|| format!("there is no experiment {id}"))?;
        let seed = 1;
        let (bench, inst) =
            setup(id, seed).ok_or_else(|| format!("there is no experiment {id}"))?;
        Ok(Lab {
            experiment,
            bench,
            inst,
            running: true,
            speed: 1,
            seed,
        })
    }

    /// Runs `frames` frames of 1/60 s at the lab's speed, if running.
    pub fn frames(&mut self, frames: u32) {
        if !self.running {
            return;
        }
        for _ in 0..frames * self.speed {
            self.bench.step();
        }
    }

    /// Applies the panel's controls.
    pub fn control(&mut self, c: &LabControl) -> Result<(), String> {
        if c.reset == Some(true) {
            let (bench, inst) =
                setup(self.experiment.id, self.seed).ok_or("the experiment is gone")?;
            self.bench = bench;
            self.inst = inst;
        }
        if let Some(r) = c.running {
            self.running = r;
        }
        if let Some(s) = c.speed {
            if !SPEEDS.contains(&s) {
                return Err(format!("the lab runs at 1, 4 or 16 times, not {s}"));
            }
            self.speed = s;
        }
        if let Some(p) = c.power {
            self.bench.power = p;
        }
        if let Some(t) = c.tap {
            for s in &mut self.bench.sources {
                s.on = t;
            }
        }
        Ok(())
    }

    /// What the panels show.
    #[must_use]
    pub fn summary(&self) -> LabSummary {
        let b = &self.bench;
        let mut readings = Vec::new();
        if let Some(r) = self.inst.balance {
            readings.push(reading("Balance", b.mass_g(r), "g", 3));
        }
        for (name, r) in &self.inst.gas {
            readings.push(reading(name, b.gas_ml(*r), "mL", 1));
        }
        for (name, x, y) in &self.inst.thermometers {
            readings.push(reading(
                &capitalised(name),
                b.temperature_k(*x, *y) - 273.15,
                "°C",
                1,
            ));
        }
        if let Some(r) = self.inst.ph
            && let Some(ph) = b.ph(r)
        {
            readings.push(reading("pH", ph, "", 2));
        }

        let runs = b.reactions_run();
        let mut reactions = Vec::new();
        let mut working = Vec::new();
        for r in b.reactions() {
            let n = runs.get(r.name).copied().unwrap_or(0);
            if n == 0 {
                continue;
            }
            #[allow(clippy::cast_precision_loss)]
            let mol = n as f64 * PACKET_MOL;
            let heat_kj = mol * r.dh_kj;
            let first = get(r.a).name;
            working.push(format!("{}: {}", r.name.replace('_', " "), r.equation));
            working.push(format!(
                "  {n} times × {PACKET_MOL} mol = {} mol of {}",
                sig(mol),
                first.to_lowercase()
            ));
            if r.dh_kj.abs() > 1e-9 {
                working.push(format!(
                    "  heat = {} mol × {} kJ/mol = {} kJ ({})",
                    sig(mol),
                    sig(r.dh_kj),
                    sig(heat_kj),
                    if heat_kj < 0.0 {
                        "given out"
                    } else {
                        "taken in"
                    }
                ));
            }
            let gases = r
                .products
                .iter()
                .filter(|p| get(**p).phase == Phase::Gas)
                .count();
            if gases > 0 {
                #[allow(clippy::cast_precision_loss)]
                let ml = mol * gases as f64 * MOLAR_VOLUME_L * 1000.0;
                working.push(format!(
                    "  gas made = {} mol × {gases} × {MOLAR_VOLUME_L} L/mol = {} mL at 25 °C",
                    sig(mol),
                    sig(ml)
                ));
            }
            reactions.push(LabReaction {
                name: r.name.replace('_', " "),
                equation: r.equation.into(),
                runs: n,
                mol,
                heat_kj,
            });
        }
        #[allow(clippy::cast_precision_loss)]
        let time_s = b.tick() as f64 / TICKS_PER_S;
        LabSummary {
            id: self.experiment.id.into(),
            title: self.experiment.title.into(),
            question: self.experiment.question.into(),
            level: self.experiment.level,
            time_s,
            running: self.running,
            speed: self.speed,
            power: (self.experiment.id == "electrolysis").then_some(b.power),
            tap: b.sources.first().map(|s| s.on),
            readings,
            reactions,
            working,
        }
    }
}

fn reading(label: &str, value: f64, unit: &str, digits: u8) -> LabReading {
    LabReading {
        label: label.into(),
        value,
        unit: unit.into(),
        digits,
    }
}

/// Three significant figures, as the working shows numbers.
fn sig(x: f64) -> String {
    if x == 0.0 || !x.is_finite() {
        return "0".into();
    }
    let digits = 3 - 1 - x.abs().log10().floor() as i32;
    let d = digits.clamp(0, 8) as usize;
    let s = format!("{x:.d$}");
    if s.contains('.') {
        s.trim_end_matches('0').trim_end_matches('.').into()
    } else {
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_experiment_opens_and_runs() {
        for e in list() {
            let mut lab = Lab::open(&e.id).expect("opens");
            lab.frames(30);
            let s = lab.summary();
            assert_eq!(s.id, e.id);
            assert!((s.time_s - 0.5).abs() < 1e-9, "{}: {}", e.id, s.time_s);
            assert!(!s.readings.is_empty(), "{} has no readings", e.id);
        }
        assert!(Lab::open("no_such").is_err());
    }

    #[test]
    fn the_fizz_shows_its_equation_and_working() {
        let mut lab = Lab::open("gas_volume").expect("opens");
        lab.frames(600);
        let s = lab.summary();
        let fizz = s
            .reactions
            .iter()
            .find(|r| r.name == "baking soda vinegar")
            .expect("it fizzed");
        assert!(fizz.runs > 0 && fizz.equation.contains("CO2"));
        assert!(s.working.iter().any(|l| l.contains("gas made")));
        assert!(s.readings.iter().any(|r| r.unit == "mL" && r.value > 0.0));
    }

    #[test]
    fn controls_pause_speed_up_and_reset() {
        let mut lab = Lab::open("electrolysis").expect("opens");
        let off = LabControl {
            running: Some(false),
            ..LabControl::default()
        };
        lab.control(&off).expect("pause");
        lab.frames(10);
        assert_eq!(lab.bench.tick(), 0);
        lab.control(&LabControl {
            running: Some(true),
            speed: Some(4),
            ..LabControl::default()
        })
        .expect("speed");
        lab.frames(10);
        assert_eq!(lab.bench.tick(), 40);
        assert!(
            lab.control(&LabControl {
                speed: Some(3),
                ..LabControl::default()
            })
            .is_err()
        );
        lab.control(&LabControl {
            power: Some(false),
            ..LabControl::default()
        })
        .expect("power");
        assert_eq!(lab.summary().power, Some(false));
        lab.control(&LabControl {
            reset: Some(true),
            ..LabControl::default()
        })
        .expect("reset");
        assert_eq!(lab.bench.tick(), 0);
    }

    #[test]
    fn numbers_keep_three_significant_figures() {
        assert_eq!(sig(0.000_123_45), "0.000123");
        assert_eq!(sig(2.4465), "2.45");
        assert_eq!(sig(-285.83), "-286");
        assert_eq!(sig(12_345.0), "12345");
    }

    /// With `UPDATE_FIXTURES=1`, saves the burning-fuel experiment after 5 s
    /// (the experiment list, the panels' summary and the bench drawn by the
    /// CPU reference) for the lab panel's screenshot test.
    #[test]
    fn lab_fixture() {
        let mut lab = Lab::open("fuel_heat").expect("opens");
        lab.frames(300);
        let s = lab.summary();
        assert!(!s.reactions.is_empty(), "the fuel burned");
        if std::env::var("UPDATE_FIXTURES").is_err() {
            return;
        }
        let v = lab.bench.view();
        let cells: Vec<[u8; 2]> = v.cells.clone();
        let colours = pixel::reference(&cells, &pixel::palette_of(&materials()), &lights(&v));
        let rgba: Vec<u8> = colours.iter().flat_map(|c| [c.r, c.g, c.b, 255]).collect();
        let png = crate::thumbs::png_bytes(&rgba, pixel::ART).expect("png");
        let out = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../ui/tests/visual/fixtures/lab.json");
        let text = serde_json::to_string_pretty(&serde_json::json!({
            "experiments": list(),
            "summary": s,
            "bench": crate::thumbs::data_url(&png),
        }))
        .expect("json");
        std::fs::write(&out, text + "\n").expect("write");
    }

    #[test]
    fn materials_match_the_view() {
        assert_eq!(materials().len(), view::MATERIALS);
        assert_eq!(pixel::palette_of(&materials()).len(), view::MATERIALS * 5);
    }
}
