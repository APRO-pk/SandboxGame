//! Survival bases: a crew on the Moon or Mars, and the machines that keep
//! them alive. The base runs an hour at a time: sunlight charges the
//! batteries, the machines turn water into oxygen and back, and the crew
//! use oxygen, water and food. The run stops at the first thing to run out.
//!
//! Figures per person per day follow NASA's life-support baseline: 0.84 kg
//! oxygen, 1.0 kg carbon dioxide breathed out, about 3.5 kg water (drink,
//! food and washing) and 1.8 kg food.

/// Per person per day.
pub const O2_KG: f64 = 0.84;
pub const CO2_KG: f64 = 1.0;
pub const WATER_KG: f64 = 3.5;
pub const FOOD_KG: f64 = 1.8;
/// Power for lights, air, heat and computers, kW per person.
pub const LIVING_KW: f64 = 1.0;
/// Electrolysis energy per kg of oxygen made (with losses), kWh.
pub const ELECTROLYSIS_KWH_PER_KG: f64 = 5.5;
/// Water split per kg of oxygen (2 H₂O → 2 H₂ + O₂).
pub const WATER_PER_O2: f64 = 36.03 / 32.0;
/// Hydrogen freed per kg of oxygen made.
pub const H2_PER_O2: f64 = 4.03 / 32.0;
/// Sabatier: CO₂ + 4 H₂ → CH₄ + 2 H₂O. Water per kg of CO₂, and H₂ needed.
pub const SABATIER_WATER_PER_CO2: f64 = 36.03 / 44.01;
pub const SABATIER_H2_PER_CO2: f64 = 8.06 / 44.01;
/// Greenhouse: food per m² per day under lights, and lamp power per m².
pub const GREENHOUSE_FOOD_KG_M2: f64 = 0.03;
pub const GREENHOUSE_KW_M2: f64 = 0.04;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Site {
    /// Moon's equator: about 354 hours of sun, then 354 of night.
    Moon,
    /// Mars: a 24.6-hour day, weaker and dusty sunlight.
    Mars,
}

impl Site {
    /// Hours in one day-night cycle and hours of sun in it.
    #[must_use]
    pub fn day(self) -> (u32, u32) {
        match self {
            Site::Moon => (709, 354),
            Site::Mars => (25, 12),
        }
    }

    /// Panel output as a share of what it gives in sunlight near Earth.
    #[must_use]
    pub fn sun_share(self) -> f64 {
        match self {
            Site::Moon => 1.0,
            // 43 % as bright, and dust takes a fifth of that.
            Site::Mars => 0.43 * 0.8,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Design {
    pub site: Site,
    pub crew: u32,
    /// Panels, kW in full sunlight near Earth.
    pub solar_kw: f64,
    pub battery_kwh: f64,
    /// A steady power source (a small fission reactor), kW.
    pub reactor_kw: f64,
    pub electrolysis: bool,
    /// Share of used water recovered, 0 to 0.98.
    pub recycling: f64,
    pub sabatier: bool,
    pub greenhouse_m2: f64,
    /// Stores brought from Earth, kg.
    pub o2_kg: f64,
    pub water_kg: f64,
    pub food_kg: f64,
    /// Ice mined each day, kg of water (Moon's poles, Mars's ground).
    pub ice_kg_day: f64,
}

/// The state at the end of a day.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Day {
    pub day: u32,
    pub o2_kg: f64,
    pub water_kg: f64,
    pub food_kg: f64,
    pub battery_kwh: f64,
    /// Hours that day the machines had to stop for lack of power.
    pub dark_hours: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shortage {
    Oxygen,
    Water,
    Food,
    /// Living power ran out: no heat or air movement.
    Power,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Run {
    pub days: Vec<Day>,
    /// What ran out first, and on which day; none if the base lasted.
    pub ended: Option<(Shortage, u32)>,
    /// Daily figures, for the panel.
    pub power_need_kw: f64,
    pub o2_made_kg_day: f64,
    pub water_back_kg_day: f64,
    pub food_grown_kg_day: f64,
}

impl Design {
    /// # Errors
    /// Names the first number out of range.
    pub fn check(&self) -> Result<(), String> {
        let within = |x: f64, lo: f64, hi: f64| x.is_finite() && (lo..=hi).contains(&x);
        if !(1..=12).contains(&self.crew) {
            return Err("a crew is 1 to 12 people".into());
        }
        for (x, hi, what) in [
            (self.solar_kw, 500.0, "solar panels"),
            (self.battery_kwh, 20_000.0, "batteries"),
            (self.reactor_kw, 100.0, "the reactor"),
            (self.greenhouse_m2, 2_000.0, "the greenhouse"),
            (self.o2_kg, 50_000.0, "oxygen stores"),
            (self.water_kg, 100_000.0, "water stores"),
            (self.food_kg, 50_000.0, "food stores"),
            (self.ice_kg_day, 500.0, "ice mining"),
        ] {
            if !within(x, 0.0, hi) {
                return Err(format!("{what} must be from 0 to {hi}"));
            }
        }
        if !within(self.recycling, 0.0, 0.98) {
            return Err("recycling recovers from 0 to 98 % of used water".into());
        }
        Ok(())
    }

    /// Runs the base for up to `days` days.
    ///
    /// # Errors
    /// The design fails [`Design::check`].
    #[allow(clippy::too_many_lines)]
    pub fn run(&self, days: u32) -> Result<Run, String> {
        self.check()?;
        let n = f64::from(self.crew);
        let h = 1.0 / 24.0;
        let (cycle, sunlit) = self.site.day();
        let living_kw = LIVING_KW * n;
        let greenhouse_kw = GREENHOUSE_KW_M2 * self.greenhouse_m2;
        // Oxygen the crew need beyond what the greenhouse plants give back
        // (about 1 kg O₂ per kg of food grown, dry-weight aside).
        let grown_day = GREENHOUSE_FOOD_KG_M2 * self.greenhouse_m2;
        let plant_o2_day = grown_day * 1.0;
        let need_o2_day = (O2_KG * n - plant_o2_day).max(0.0);
        let electro_kw = if self.electrolysis {
            need_o2_day * ELECTROLYSIS_KWH_PER_KG / 24.0
        } else {
            0.0
        };
        let recycle_kw = 0.012 * WATER_KG * n * self.recycling;
        let power_need_kw = living_kw
            + greenhouse_kw
            + electro_kw
            + recycle_kw
            + if self.sabatier { 0.1 * n } else { 0.0 };

        let (mut o2, mut water, mut food) = (self.o2_kg, self.water_kg, self.food_kg);
        let mut battery = self.battery_kwh;
        let mut h2 = 0.0_f64;
        let mut out = Vec::new();
        let mut ended = None;
        let mut water_back_total = 0.0;
        let mut o2_made_total = 0.0;
        let mut grown_total = 0.0;
        'days: for day in 1..=days {
            let mut dark = 0;
            for hour in 0..24u32 {
                let t = (day - 1) * 24 + hour;
                let sun = t % cycle < sunlit;
                let mut supply = self.reactor_kw
                    + if sun {
                        self.solar_kw * self.site.sun_share()
                    } else {
                        0.0
                    };
                // Living power first, then the machines, from panels and batteries.
                let mut machines = true;
                let need = power_need_kw;
                if supply >= need {
                    battery = (battery + (supply - need)).min(self.battery_kwh);
                } else {
                    let short = need - supply;
                    if battery >= short {
                        battery -= short;
                    } else {
                        // Not enough: the machines stop and living power
                        // takes what is left.
                        supply += battery;
                        battery = 0.0;
                        machines = false;
                        dark += 1;
                        if supply < living_kw {
                            ended = Some((Shortage::Power, day));
                            break 'days;
                        }
                    }
                }
                // The crew.
                o2 -= O2_KG * n * h;
                water -= WATER_KG * n * h;
                food -= FOOD_KG * n * h;
                water += self.ice_kg_day * h;
                if machines {
                    let back = WATER_KG * n * h * self.recycling;
                    water += back;
                    water_back_total += back;
                    if self.greenhouse_m2 > 0.0 {
                        food += grown_day * h;
                        o2 += plant_o2_day * h;
                        grown_total += grown_day * h;
                    }
                    if self.electrolysis {
                        let make = (need_o2_day * h).min((water * 0.5 / WATER_PER_O2).max(0.0));
                        water -= make * WATER_PER_O2;
                        o2 += make;
                        h2 += make * H2_PER_O2;
                        o2_made_total += make;
                    }
                    if self.sabatier {
                        let co2 = CO2_KG * n * h;
                        let use_co2 = co2.min(h2 / SABATIER_H2_PER_CO2);
                        h2 -= use_co2 * SABATIER_H2_PER_CO2;
                        water += use_co2 * SABATIER_WATER_PER_CO2;
                        water_back_total += use_co2 * SABATIER_WATER_PER_CO2;
                    }
                }
                for (x, s) in [
                    (o2, Shortage::Oxygen),
                    (water, Shortage::Water),
                    (food, Shortage::Food),
                ] {
                    if x <= 0.0 {
                        ended = Some((s, day));
                        out.push(Day {
                            day,
                            o2_kg: o2.max(0.0),
                            water_kg: water.max(0.0),
                            food_kg: food.max(0.0),
                            battery_kwh: battery,
                            dark_hours: dark,
                        });
                        break 'days;
                    }
                }
            }
            out.push(Day {
                day,
                o2_kg: o2,
                water_kg: water,
                food_kg: food,
                battery_kwh: battery,
                dark_hours: dark,
            });
        }
        let lasted = f64::from(u32::try_from(out.len()).unwrap_or(1).max(1));
        Ok(Run {
            days: out,
            ended,
            power_need_kw,
            o2_made_kg_day: o2_made_total / lasted,
            water_back_kg_day: water_back_total / lasted,
            food_grown_kg_day: grown_total / lasted,
        })
    }
}

/// Starting points.
#[must_use]
pub fn presets() -> Vec<(&'static str, &'static str, Design)> {
    let moon = Design {
        site: Site::Moon,
        crew: 4,
        solar_kw: 40.0,
        battery_kwh: 600.0,
        reactor_kw: 10.0,
        electrolysis: true,
        recycling: 0.9,
        sabatier: false,
        greenhouse_m2: 0.0,
        o2_kg: 200.0,
        water_kg: 1_500.0,
        food_kg: 1_000.0,
        ice_kg_day: 0.0,
    };
    let mars = Design {
        site: Site::Mars,
        crew: 4,
        solar_kw: 60.0,
        battery_kwh: 200.0,
        reactor_kw: 0.0,
        sabatier: true,
        greenhouse_m2: 80.0,
        ice_kg_day: 5.0,
        ..moon
    };
    let tent = Design {
        electrolysis: false,
        recycling: 0.0,
        reactor_kw: 0.0,
        battery_kwh: 100.0,
        ..moon
    };
    vec![
        ("moon_outpost", "Moon outpost", moon),
        ("mars_base", "Mars base", mars),
        ("moon_tent", "Moon tent: stores only", tent),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn preset(id: &str) -> Design {
        presets().into_iter().find(|p| p.0 == id).expect("preset").2
    }

    #[test]
    fn stores_alone_last_as_long_as_the_sums_say() {
        let mut d = preset("moon_tent");
        d.solar_kw = 0.0;
        d.reactor_kw = 10.0;
        let r = d.run(400).expect("run");
        // 200 kg of oxygen for four people at 0.84 kg a day: about 59.5 days.
        assert_eq!(r.ended.map(|e| e.0), Some(Shortage::Oxygen));
        let day = r.ended.expect("ended").1;
        assert!((59..=60).contains(&day), "{day}");
    }

    #[test]
    fn the_moon_outpost_lasts_its_mission() {
        let r = preset("moon_outpost").run(120).expect("run");
        assert_eq!(r.ended, None, "{:?}", r.ended);
        assert!(r.o2_made_kg_day > 3.0);
        assert!(r.water_back_kg_day > 10.0);
    }

    #[test]
    fn the_lunar_night_needs_storage_or_a_reactor() {
        let mut d = preset("moon_outpost");
        d.reactor_kw = 0.0;
        d.battery_kwh = 50.0;
        let r = d.run(40).expect("run");
        assert_eq!(r.ended.map(|e| e.0), Some(Shortage::Power));
        // It fails in the first night, after about 15 days of sun.
        let day = r.ended.expect("ended").1;
        assert!((15..=16).contains(&day), "{day}");
    }

    #[test]
    fn sabatier_turns_breath_back_into_water() {
        let with = preset("mars_base").run(200).expect("run");
        let mut d = preset("mars_base");
        d.sabatier = false;
        let without = d.run(200).expect("run");
        assert!(with.water_back_kg_day > without.water_back_kg_day + 0.3);
        let last = |r: &Run| r.days.last().map_or(0.0, |x| x.water_kg);
        assert!(last(&with) > last(&without));
    }

    #[test]
    fn bad_designs_are_named() {
        let mut d = preset("moon_outpost");
        d.crew = 0;
        assert!(d.check().is_err());
        d.crew = 4;
        d.recycling = 1.0;
        assert!(d.check().is_err());
    }
}
