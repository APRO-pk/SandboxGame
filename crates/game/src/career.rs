//! Career mode: a space agency with money and reputation. Contracts come
//! from the idea bank; each launch costs the craft's price; a contract
//! flown to its goal pays its reward and earns reputation, and reputation
//! opens harder, better-paid contracts. All of it is deterministic: the
//! offers depend only on the career so far.

use serde::{Deserialize, Serialize};

use crate::ideas::{self, Idea};

/// Credits a new agency starts with.
pub const START_FUNDS: f64 = 600_000.0;
/// Reputation needed for each level of contract (level 1 is open at once).
pub const LEVEL_REPUTATION: [u32; 3] = [0, 30, 90];
/// How many contracts are on offer at a time.
pub const OFFERS: usize = 3;
/// The least a launch can cost: below this, a career cannot fly.
pub const CHEAPEST_LAUNCH: f64 = 50_000.0;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Contract {
    /// The idea the contract is built on.
    pub idea: String,
    pub title: String,
    pub level: u8,
    pub brief: String,
    /// Paid when the goal is met.
    pub reward: f64,
    pub reputation: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Career {
    pub agency: String,
    pub funds: f64,
    pub reputation: u32,
    pub launches: u32,
    /// Ideas whose contracts were completed, in order.
    pub completed: Vec<String>,
    /// The contract being flown, by idea id.
    pub active: Option<String>,
}

/// What happened, for the player.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Event {
    pub text: String,
    pub funds: f64,
    pub reputation: u32,
}

impl Career {
    #[must_use]
    pub fn new(agency: &str) -> Self {
        Career {
            agency: agency.trim().chars().take(40).collect(),
            funds: START_FUNDS,
            reputation: 0,
            launches: 0,
            completed: Vec::new(),
            active: None,
        }
    }

    /// The highest contract level open.
    #[must_use]
    pub fn level(&self) -> u8 {
        let mut l = 1;
        for (i, r) in LEVEL_REPUTATION.iter().enumerate() {
            if self.reputation >= *r {
                l = u8::try_from(i + 1).unwrap_or(3);
            }
        }
        l
    }

    /// The contracts on offer: ideas not yet completed, up to the level
    /// open, hardest first, rotated by how many have been done.
    #[must_use]
    pub fn offers(&self) -> Vec<Contract> {
        let level = self.level();
        let mut open: Vec<Idea> = ideas::all()
            .into_iter()
            .filter(|i| i.level <= level && !self.completed.contains(&i.id))
            .collect();
        open.sort_by(|a, b| b.level.cmp(&a.level).then_with(|| a.id.cmp(&b.id)));
        if open.is_empty() {
            return Vec::new();
        }
        let start = self.completed.len() % open.len();
        open.rotate_left(start);
        open.truncate(OFFERS);
        open.iter().map(contract_of).collect()
    }

    /// Accepts an offered contract.
    ///
    /// # Errors
    /// The contract is not on offer.
    pub fn accept(&mut self, idea: &str) -> Result<Contract, String> {
        let c = self
            .offers()
            .into_iter()
            .find(|c| c.idea == idea)
            .ok_or("that contract is not on offer")?;
        self.active = Some(c.idea.clone());
        Ok(c)
    }

    /// Pays for a launch.
    ///
    /// # Errors
    /// Not enough funds.
    pub fn launch(&mut self, cost: f64) -> Result<Event, String> {
        if !(cost.is_finite() && cost >= 0.0) {
            return Err("the craft's cost is unknown".into());
        }
        if cost > self.funds {
            return Err(format!(
                "this rocket costs {} credits and the agency has {}",
                credits(cost),
                credits(self.funds)
            ));
        }
        self.funds -= cost;
        self.launches += 1;
        Ok(Event {
            text: format!("Launch paid: {} credits.", credits(cost)),
            funds: -cost,
            reputation: 0,
        })
    }

    /// The active contract's goal was met: pays the reward.
    ///
    /// # Errors
    /// No contract is active.
    pub fn complete(&mut self) -> Result<Event, String> {
        let id = self.active.take().ok_or("no contract is being flown")?;
        let idea = ideas::find(&id).ok_or("the contract's idea is gone")?;
        let c = contract_of(&idea);
        let before = self.level();
        self.funds += c.reward;
        self.reputation += c.reputation;
        self.completed.push(id);
        let mut text = format!(
            "Contract complete: {}. Paid {} credits, reputation +{}.",
            c.title,
            credits(c.reward),
            c.reputation
        );
        if self.level() > before {
            text.push_str(&format!(" Level {} contracts are now open.", self.level()));
        }
        Ok(Event {
            text,
            funds: c.reward,
            reputation: c.reputation,
        })
    }

    /// Gives up the active contract.
    pub fn abandon(&mut self) {
        self.active = None;
    }

    /// Whether the agency can still afford any launch at all.
    #[must_use]
    pub fn bankrupt(&self, cheapest_launch: f64) -> bool {
        self.funds < cheapest_launch
    }
}

fn contract_of(i: &Idea) -> Contract {
    let (reward, reputation) = match i.level {
        1 => (250_000.0, 10),
        2 => (600_000.0, 20),
        _ => (1_500_000.0, 40),
    };
    Contract {
        idea: i.id.clone(),
        title: i.title.clone(),
        level: i.level,
        brief: i.brief.clone(),
        reward,
        reputation,
    }
}

/// Credits with thousands separators.
#[must_use]
pub fn credits(v: f64) -> String {
    #[allow(clippy::cast_possible_truncation)]
    let n = v.round() as i64;
    let s = n.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(' ');
        }
        out.push(c);
    }
    if n < 0 { format!("-{out}") } else { out }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_agency_sees_three_starter_contracts() {
        let c = Career::new("Indus Space");
        assert_eq!(c.level(), 1);
        let o = c.offers();
        assert_eq!(o.len(), OFFERS);
        assert!(o.iter().all(|x| x.level == 1));
        assert_eq!(c.offers(), o, "offers are deterministic");
    }

    #[test]
    fn completing_contracts_pays_and_opens_levels() {
        let mut c = Career::new("Indus Space");
        for _ in 0..3 {
            let id = c.offers()[0].idea.clone();
            c.accept(&id).unwrap_or_else(|e| panic!("{e}"));
            c.launch(50_000.0).unwrap_or_else(|e| panic!("{e}"));
            c.complete().unwrap_or_else(|e| panic!("{e}"));
        }
        assert_eq!(c.reputation, 30);
        assert_eq!(c.level(), 2);
        assert!(c.offers().iter().any(|x| x.level == 2));
        assert_eq!(c.launches, 3);
        assert!((c.funds - (START_FUNDS - 150_000.0 + 750_000.0)).abs() < 1e-6);
        assert!(c.offers().iter().all(|x| !c.completed.contains(&x.idea)));
    }

    #[test]
    fn launches_cost_money_and_contracts_must_be_offered() {
        let mut c = Career::new("A");
        assert!(c.launch(START_FUNDS + 1.0).is_err());
        assert!(
            c.accept("escape_speed").is_err(),
            "a level 3 idea is not offered yet"
        );
        assert!(c.complete().is_err());
        assert_eq!(credits(1_234_567.0), "1 234 567");
        assert_eq!(credits(-500.0), "-500");
    }
}
