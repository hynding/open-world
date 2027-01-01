//! Turning a car's wheel with keys.
//!
//! A key is down or it is not, and a wheel that went all the way round at once would throw a
//! fast car from one side of its lane to the other. So a key turns the wheel a little at once
//! and further the longer it is held, and the faster the car goes the longer that takes. Let
//! go, the wheel runs back.

/// How far the wheel is round as soon as a key is pressed, as a share of all the way.
const FIRST: f32 = 0.3;
/// How long it takes from the middle all the way round in a car that stands, in seconds, and
/// how much longer for each metre per second it goes.
const ROUND_S: f32 = 0.3;
const ROUND_S_PER_M_S: f32 = 0.04;
/// How long it takes to run back from there, in seconds.
const BACK_S: f32 = 0.15;

/// A wheel that keys turn.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct KeyWheel {
    /// How fast the car it steers goes, in metres per second, or `None` when the player
    /// drives none, and the keys do at once what they say.
    pub(super) speed_m_s: Option<f32>,
    /// How far round it is, -1 to 1.
    at: f32,
}

impl KeyWheel {
    /// How far round the wheel is after `dt` seconds more with the keys held to one side, -1
    /// or 1, or to neither.
    pub(super) fn turned(&mut self, keys: f32, dt: f32) -> f32 {
        let Some(speed_m_s) = self.speed_m_s else {
            self.at = 0.0;
            return keys;
        };
        if keys == 0.0 {
            self.at -= self.at.clamp(-dt / BACK_S, dt / BACK_S);
        } else if self.at * keys < FIRST {
            self.at = FIRST * keys;
        } else {
            let step = dt / (ROUND_S + ROUND_S_PER_M_S * speed_m_s.abs());
            self.at = (self.at + keys * step).clamp(-1.0, 1.0);
        }
        self.at
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME_S: f32 = 1.0 / 60.0;

    fn held(wheel: &mut KeyWheel, keys: f32, seconds: f32) -> f32 {
        (0..(seconds / FRAME_S) as u32).fold(0.0, |_, _| wheel.turned(keys, FRAME_S))
    }

    #[test]
    fn a_tap_turns_the_wheel_a_little_and_a_held_key_all_the_way() {
        let at = |speed_m_s| KeyWheel {
            speed_m_s: Some(speed_m_s),
            at: 0.0,
        };
        let (mut slow, mut fast) = (at(2.0), at(27.0));
        let (slow_tap, fast_tap) = (held(&mut slow, 1.0, 0.2), held(&mut fast, 1.0, 0.2));
        assert!(
            fast_tap < 0.5 && slow_tap > fast_tap,
            "{slow_tap} {fast_tap}"
        );
        assert_eq!(held(&mut fast, 1.0, 2.0), 1.0);
        // To the other side it goes at once, and it runs back by itself.
        assert_eq!(fast.turned(-1.0, FRAME_S), -FIRST);
        assert_eq!(held(&mut fast, 0.0, 0.3), 0.0);
    }

    #[test]
    fn on_foot_keys_do_at_once_what_they_say() {
        let mut wheel = KeyWheel::default();
        assert_eq!(wheel.turned(1.0, FRAME_S), 1.0);
        assert_eq!(wheel.turned(0.0, FRAME_S), 0.0);
    }
}
