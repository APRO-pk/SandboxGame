//! Drawing between simulation steps. The sim runs at a fixed 60 Hz on its own
//! thread; the screen may run at any rate. The renderer keeps the last two sim
//! states and draws the blend at the current time, so motion is smooth and the
//! picture never runs ahead of the sim. Rendering only: nothing here feeds
//! back into the simulation.

/// One sim state as the renderer needs it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sample {
    /// The sim tick this state belongs to.
    pub tick: u64,
    /// Position in metres, in the world frame.
    pub position_m: [f64; 3],
}

/// The last two sim states.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Interpolator {
    prev: Option<Sample>,
    cur: Option<Sample>,
}

impl Interpolator {
    /// Records a new sim state. States must arrive in tick order; a repeat or
    /// older tick (after a replay seek) restarts the history.
    pub fn push(&mut self, s: Sample) {
        match self.cur {
            Some(c) if s.tick > c.tick => {
                self.prev = Some(c);
                self.cur = Some(s);
            }
            _ => {
                self.prev = None;
                self.cur = Some(s);
            }
        }
    }

    /// The position to draw at fractional tick `at`. Between the two states it
    /// blends linearly; it never extrapolates past the newest state.
    #[must_use]
    pub fn position_at(&self, at: f64) -> Option<[f64; 3]> {
        let c = self.cur?;
        let Some(p) = self.prev else {
            return Some(c.position_m);
        };
        #[allow(clippy::cast_precision_loss)]
        let (t0, t1) = (p.tick as f64, c.tick as f64);
        let a = ((at - t0) / (t1 - t0)).clamp(0.0, 1.0);
        Some(std::array::from_fn(|i| {
            p.position_m[i] + (c.position_m[i] - p.position_m[i]) * a
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(tick: u64, y: f64) -> Sample {
        Sample {
            tick,
            position_m: [0.0, y, 0.0],
        }
    }

    #[test]
    fn blends_between_the_last_two_states() {
        let mut i = Interpolator::default();
        assert_eq!(i.position_at(0.0), None);
        i.push(s(10, 100.0));
        assert_eq!(i.position_at(10.5), Some([0.0, 100.0, 0.0]));
        i.push(s(11, 110.0));
        assert_eq!(i.position_at(10.5), Some([0.0, 105.0, 0.0]));
        assert_eq!(i.position_at(10.25), Some([0.0, 102.5, 0.0]));
    }

    #[test]
    fn never_runs_ahead_or_behind() {
        let mut i = Interpolator::default();
        i.push(s(10, 100.0));
        i.push(s(11, 110.0));
        assert_eq!(i.position_at(12.0), Some([0.0, 110.0, 0.0]));
        assert_eq!(i.position_at(9.0), Some([0.0, 100.0, 0.0]));
    }

    #[test]
    fn a_seek_backwards_restarts_the_history() {
        let mut i = Interpolator::default();
        i.push(s(10, 100.0));
        i.push(s(11, 110.0));
        i.push(s(3, 30.0));
        assert_eq!(i.position_at(3.5), Some([0.0, 30.0, 0.0]));
    }
}
