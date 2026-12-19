//! Replays: the seed and the inputs that changed, plus a state hash every few
//! seconds. Re-running a replay with the same core must give the same hashes,
//! on any machine. This is what lets the school server mark a run.

use crate::rocket::{Input, World};

/// Ticks between stored state hashes: every 5 seconds of sim time.
pub const CHECKPOINT_TICKS: u64 = 300;

/// A recorded run, independent of any file format.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recording {
    pub seed: u64,
    /// Hash of the craft and world definition the run started from.
    pub content_hash: u64,
    pub ticks: u64,
    /// (tick, input) for every tick where the input changed.
    pub events: Vec<(u64, Input)>,
    /// (tick, state hash) at every checkpoint and at the end.
    pub checkpoints: Vec<(u64, u64)>,
}

/// Why a replay did not verify.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Mismatch {
    /// The replay was made with a different craft or world definition.
    Content { expected: u64, found: u64 },
    /// The state diverged at this checkpoint.
    Checkpoint {
        tick: u64,
        expected: u64,
        found: u64,
    },
    /// The replay's events are out of order or past its end.
    Malformed,
}

/// Records `ticks` steps of the test rocket driven by `control`.
pub fn record(seed: u64, ticks: u64, mut control: impl FnMut(&World) -> Input) -> Recording {
    let mut world = World::test_rocket(seed);
    let content_hash = world.content_hash();
    let mut events = Vec::new();
    let mut checkpoints = Vec::new();
    let mut last: Option<Input> = None;
    for _ in 0..ticks {
        let input = control(&world);
        if last != Some(input) {
            events.push((world.tick.0, input));
            last = Some(input);
        }
        world.step(input);
        if world.tick.0.is_multiple_of(CHECKPOINT_TICKS) || world.tick.0 == ticks {
            checkpoints.push((world.tick.0, world.state_hash()));
        }
    }
    Recording {
        seed,
        content_hash,
        ticks,
        events,
        checkpoints,
    }
}

/// Re-runs `rec` and checks every checkpoint. Returns the final state hash.
pub fn verify(rec: &Recording) -> Result<u64, Mismatch> {
    let mut world = World::test_rocket(rec.seed);
    let found = world.content_hash();
    if found != rec.content_hash {
        return Err(Mismatch::Content {
            expected: rec.content_hash,
            found,
        });
    }
    if rec.events.windows(2).any(|w| w[0].0 >= w[1].0)
        || rec.events.iter().any(|e| e.0 >= rec.ticks)
    {
        return Err(Mismatch::Malformed);
    }
    let mut next_event = 0;
    let mut next_check = 0;
    let mut input = Input::default();
    for _ in 0..rec.ticks {
        if let Some(&(tick, i)) = rec.events.get(next_event)
            && tick == world.tick.0
        {
            input = i;
            next_event += 1;
        }
        world.step(input);
        if let Some(&(tick, expected)) = rec.checkpoints.get(next_check)
            && tick == world.tick.0
        {
            let found = world.state_hash();
            if found != expected {
                return Err(Mismatch::Checkpoint {
                    tick,
                    expected,
                    found,
                });
            }
            next_check += 1;
        }
    }
    if next_check != rec.checkpoints.len() {
        return Err(Mismatch::Malformed);
    }
    Ok(world.state_hash())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rocket::scripted_input;

    #[test]
    fn a_recording_verifies() {
        let rec = record(3, 4_000, scripted_input);
        // The pitch program changes every tick during the turn; the pad hold and
        // the coast are stored once.
        assert!(
            rec.events.len() < 4_000,
            "only changes are stored: {}",
            rec.events.len()
        );
        assert!(verify(&rec).is_ok());
    }

    #[test]
    fn a_changed_input_is_caught_at_the_next_checkpoint() {
        let mut rec = record(3, 4_000, scripted_input);
        let (tick, mut input) = rec.events[10];
        input.pitch_mdeg += 1; // one thousandth of a degree
        rec.events[10] = (tick, input);
        match verify(&rec) {
            Err(Mismatch::Checkpoint { tick: bad, .. }) => {
                assert!(bad > tick && bad <= tick + CHECKPOINT_TICKS);
            }
            other => panic!("expected a checkpoint mismatch, got {other:?}"),
        }
    }

    #[test]
    fn a_different_seed_is_caught() {
        let mut rec = record(3, 1_000, scripted_input);
        rec.seed = 4;
        assert!(matches!(verify(&rec), Err(Mismatch::Checkpoint { .. })));
    }
}
