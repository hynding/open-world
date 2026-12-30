//! A round somebody goes again and again, which where they are follows from by the time alone.

/// A place on a round, and how long they stay at it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BeatStop {
    /// Where it is, in metres east and north.
    pub at: (f64, f64),
    /// How long they stay, in seconds; 0 to go by.
    pub waits_s: f64,
    /// The compass direction they look meanwhile, in radians; `None` for the way they came.
    pub faces_rad: Option<f64>,
}

impl BeatStop {
    /// A place they go by.
    pub fn passing(at: (f64, f64)) -> Self {
        Self {
            at,
            waits_s: 0.0,
            faces_rad: None,
        }
    }
}

/// Where somebody on a round is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BeatPlace {
    /// Where that is, in metres east and north.
    pub at: (f64, f64),
    /// The compass direction they look, in radians.
    pub heading_rad: f64,
    /// Which of the stops they wait at, if they do.
    pub waits_at: Option<usize>,
}

/// A round of stops, from the last back to the first.
#[derive(Debug, Clone, PartialEq)]
pub struct Beat {
    stops: Vec<BeatStop>,
    /// When each is come to and when each is left, in seconds from the start of the round.
    times: Vec<(f64, f64)>,
    round_s: f64,
}

impl Beat {
    /// A round at a speed in metres per second. `None` when it goes nowhere.
    pub fn new(stops: Vec<BeatStop>, speed_m_s: f64) -> Option<Self> {
        let mut seconds = 0.0;
        let mut times = Vec::with_capacity(stops.len());
        for (stop, next) in stops.iter().zip(stops.iter().cycle().skip(1)) {
            let left = seconds + stop.waits_s.max(0.0);
            times.push((seconds, left));
            seconds = left + apart_m(stop.at, next.at) / speed_m_s;
        }
        let is_round = stops.len() > 1 && seconds > 0.0 && seconds.is_finite();
        is_round.then_some(Self {
            stops,
            times,
            round_s: seconds,
        })
    }

    /// How long a round takes, in seconds.
    pub fn round_s(&self) -> f64 {
        self.round_s
    }

    /// Where somebody is so many seconds after they set out.
    pub fn at(&self, seconds: f64) -> BeatPlace {
        let into_s = seconds.rem_euclid(self.round_s);
        let next = self.times.partition_point(|(comes, _)| *comes <= into_s);
        let number = next.saturating_sub(1);
        let many = self.stops.len();
        let place = |number: usize| self.stops[number % many];
        let (stop, to) = (place(number), place(number + 1));
        let (_, leaves_s) = self.times[number];
        if into_s < leaves_s {
            let came = place(number + many - 1);
            return BeatPlace {
                at: stop.at,
                heading_rad: stop
                    .faces_rad
                    .unwrap_or_else(|| heading_rad(came.at, stop.at)),
                waits_at: Some(number),
            };
        }
        let there_s = self.times.get(number + 1).map_or(self.round_s, |at| at.0);
        let share = (into_s - leaves_s) / (there_s - leaves_s).max(1e-9);
        BeatPlace {
            at: (
                stop.at.0 + (to.at.0 - stop.at.0) * share,
                stop.at.1 + (to.at.1 - stop.at.1) * share,
            ),
            heading_rad: heading_rad(stop.at, to.at),
            waits_at: None,
        }
    }
}

fn apart_m(a: (f64, f64), b: (f64, f64)) -> f64 {
    (b.0 - a.0).hypot(b.1 - a.1)
}

fn heading_rad(from: (f64, f64), to: (f64, f64)) -> f64 {
    (to.0 - from.0).atan2(to.1 - from.1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::{FRAC_PI_2, PI};

    #[test]
    fn a_round_is_gone_at_one_speed_with_its_waits() {
        let stops = vec![
            BeatStop::passing((0.0, 0.0)),
            BeatStop {
                at: (0.0, 10.0),
                waits_s: 5.0,
                faces_rad: Some(FRAC_PI_2),
            },
            BeatStop::passing((10.0, 10.0)),
        ];
        let beat = Beat::new(stops, 2.0).unwrap();
        assert!((beat.round_s() - (5.0 + 5.0 + 5.0 + 200.0_f64.sqrt() / 2.0)).abs() < 1e-9);
        let half_way = beat.at(2.5);
        assert_eq!(half_way.at, (0.0, 5.0));
        assert_eq!((half_way.heading_rad, half_way.waits_at), (0.0, None));
        let waits = beat.at(7.0);
        assert_eq!(waits.at, (0.0, 10.0));
        assert_eq!((waits.heading_rad, waits.waits_at), (FRAC_PI_2, Some(1)));
        let last = beat.at(16.0).heading_rad;
        assert!((last + 0.75 * PI).abs() < 1e-9, "{last}");
        // It goes on where it began, and is never put elsewhere.
        let mut was = beat.at(-0.05).at;
        for step in 0..900 {
            let now = beat.at(f64::from(step) * 0.05).at;
            assert!(apart_m(was, now) < 0.101, "at {step}");
            was = now;
        }
    }

    #[test]
    fn a_round_of_nothing_is_none() {
        assert_eq!(Beat::new(Vec::new(), 1.0), None);
        let still = vec![BeatStop::passing((1.0, 1.0)); 3];
        assert_eq!(Beat::new(still, 1.0), None);
        let there_and_back = [(0.0, 0.0), (5.0, 0.0)].map(BeatStop::passing);
        assert_eq!(Beat::new(there_and_back.to_vec(), 0.0), None);
    }
}
