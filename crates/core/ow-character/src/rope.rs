//! A grappling line.

use ow_math::DVec3;
use ow_nature::NatureRules;
use ow_rules::rule_struct;

rule_struct! {
    /// A grappling hook and its line.
    pub struct GrappleRules under "grapple" {
        /// The longest line, in metres. Nothing further away can be hooked.
        range_m: 60.0,
        /// How fast the winch takes the line in or lets it out, in metres
        /// per second.
        reel_speed_m_s: 9.0,
        /// The shortest the line reels in to, in metres.
        shortest_m: 1.5,
        /// How strongly the air slows a swing, per second.
        air_drag_per_s: 0.03,
        /// The pull of gravity in metres per second squared.
        gravity_m_s2: 9.806_65,
    }
}

impl GrappleRules {
    /// A line of real length and a winch of real speed.
    pub fn realistic() -> Self {
        Self::default()
    }

    /// The same line in a world like this.
    #[must_use]
    pub fn in_world(&self, nature: &NatureRules) -> Self {
        Self {
            gravity_m_s2: self.gravity_m_s2 * nature.pull_share(),
            air_drag_per_s: self.air_drag_per_s * nature.air_share(),
            ..*self
        }
    }

    /// A longer line and a much faster winch.
    pub fn arcade() -> Self {
        Self {
            range_m: 150.0,
            reel_speed_m_s: 30.0,
            ..Self::default()
        }
    }
}

/// A line from a fixed anchor to something hanging on it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rope {
    /// Where the hook holds, in metres.
    pub anchor: DVec3,
    /// How much line is out, in metres.
    pub length_m: f64,
}

impl Rope {
    /// A line hooked at `anchor`, taut to whatever hangs at `holder`, or
    /// `None` when the anchor is out of range.
    pub fn hook(anchor: DVec3, holder: DVec3, rules: &GrappleRules) -> Option<Self> {
        let length_m = anchor.distance(holder);
        (length_m.is_finite() && length_m <= rules.range_m).then_some(Self {
            anchor,
            length_m: length_m.max(rules.shortest_m),
        })
    }

    /// Swings whatever hangs on the line for `dt_seconds`: it falls freely
    /// while the line is slack and moves on a circle about the anchor when
    /// it is taut. `reel` takes line in (positive) or lets it out, -1 to 1.
    pub fn swing(
        &mut self,
        dt_seconds: f64,
        position: &mut DVec3,
        velocity: &mut DVec3,
        reel: f64,
        rules: &GrappleRules,
    ) {
        if !dt_seconds.is_finite() || dt_seconds <= 0.0 {
            return;
        }
        let reel = if reel.is_finite() {
            reel.clamp(-1.0, 1.0)
        } else {
            0.0
        };
        // Short steps keep the swing on its circle.
        let count = (dt_seconds * 240.0).ceil().clamp(1.0, 480.0);
        let dt = dt_seconds / count;
        for _ in 0..count as u32 {
            let before = self.length_m;
            self.length_m = (self.length_m - reel * rules.reel_speed_m_s * dt)
                .clamp(rules.shortest_m, rules.range_m.max(rules.shortest_m));
            // How fast line is really coming in, in metres per second.
            let taken_in = ((before - self.length_m) / dt).max(0.0);
            velocity.y -= rules.gravity_m_s2 * dt;
            *velocity *= 1.0 - (rules.air_drag_per_s * dt).clamp(0.0, 1.0);
            *position += *velocity * dt;
            let out = *position - self.anchor;
            let distance = out.length();
            if distance > self.length_m && distance > 1e-9 {
                let along = out / distance;
                *position = self.anchor + along * self.length_m;
                // The line takes the part of the motion that would stretch
                // it, and a winch reeling in pulls the holder with it.
                let stretching = velocity.dot(along);
                let pull = -taken_in;
                if stretching > pull {
                    *velocity -= along * (stretching - pull);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_out_of_range_can_be_hooked() {
        let rules = GrappleRules::realistic();
        assert!(Rope::hook(DVec3::new(0.0, 59.0, 0.0), DVec3::ZERO, &rules).is_some());
        assert!(Rope::hook(DVec3::new(0.0, 61.0, 0.0), DVec3::ZERO, &rules).is_none());
        assert!(Rope::hook(DVec3::new(f64::NAN, 0.0, 0.0), DVec3::ZERO, &rules).is_none());
    }

    #[test]
    fn a_small_swing_takes_as_long_as_a_pendulum() {
        let rules = GrappleRules {
            air_drag_per_s: 0.0,
            ..GrappleRules::realistic()
        };
        let length = 20.0_f64;
        let anchor = DVec3::new(0.0, 30.0, 0.0);
        let angle = 0.1_f64;
        let mut position = anchor + DVec3::new(angle.sin(), -angle.cos(), 0.0) * length;
        let mut velocity = DVec3::ZERO;
        let mut rope = Rope::hook(anchor, position, &rules).unwrap();
        // Time from one side to the other: half a period.
        let mut seconds = 0.0;
        let dt = 1.0 / 60.0;
        while seconds < 20.0 {
            rope.swing(dt, &mut position, &mut velocity, 0.0, &rules);
            seconds += dt;
            if position.x < 0.0 && velocity.x >= 0.0 {
                break;
            }
        }
        let expected = std::f64::consts::PI * (length / rules.gravity_m_s2).sqrt();
        assert!(
            (seconds - expected).abs() < 0.1,
            "{seconds} against {expected}"
        );
        assert!((position.distance(anchor) - length).abs() < 1e-6);
    }

    #[test]
    fn a_swing_from_level_is_fastest_at_the_bottom() {
        let rules = GrappleRules {
            air_drag_per_s: 0.0,
            ..GrappleRules::realistic()
        };
        let anchor = DVec3::new(0.0, 40.0, 0.0);
        let mut position = anchor + DVec3::new(15.0, 0.0, 0.0);
        let mut velocity = DVec3::ZERO;
        let mut rope = Rope::hook(anchor, position, &rules).unwrap();
        let mut fastest: f64 = 0.0;
        let mut lowest = position.y;
        for _ in 0..240 {
            rope.swing(1.0 / 60.0, &mut position, &mut velocity, 0.0, &rules);
            fastest = fastest.max(velocity.length());
            lowest = lowest.min(position.y);
        }
        // All the height lost has become speed: v squared is 2 g h.
        let expected = (2.0 * rules.gravity_m_s2 * 15.0).sqrt();
        assert!(
            (fastest - expected).abs() < 0.3,
            "{fastest} against {expected}"
        );
        assert!((lowest - 25.0).abs() < 0.05, "{lowest}");
    }

    #[test]
    fn reeling_in_lifts_the_holder_to_the_anchor() {
        let rules = GrappleRules::realistic();
        let anchor = DVec3::new(0.0, 30.0, 0.0);
        let mut position = DVec3::new(0.0, 0.0, 0.0);
        let mut velocity = DVec3::ZERO;
        let mut rope = Rope::hook(anchor, position, &rules).unwrap();
        // The winch stops dead at the shortest line, so the holder
        // overshoots a little and drops back onto it.
        for _ in 0..(9 * 60) {
            rope.swing(1.0 / 60.0, &mut position, &mut velocity, 1.0, &rules);
        }
        assert!((rope.length_m - rules.shortest_m).abs() < 1e-9);
        assert!(
            (position.y - (30.0 - rules.shortest_m)).abs() < 0.05,
            "{position:?}"
        );
        // Letting line out lowers them again.
        for _ in 0..120 {
            rope.swing(1.0 / 60.0, &mut position, &mut velocity, -1.0, &rules);
        }
        assert!(position.y < 15.0, "{position:?}");
    }

    #[test]
    fn a_slack_line_lets_the_holder_fall_freely() {
        let rules = GrappleRules::realistic();
        let anchor = DVec3::new(0.0, 30.0, 0.0);
        let mut position = DVec3::new(0.0, 25.0, 0.0);
        let mut velocity = DVec3::ZERO;
        let mut rope = Rope {
            anchor,
            length_m: 20.0,
        };
        rope.swing(1.0, &mut position, &mut velocity, 0.0, &rules);
        assert!(
            (velocity.y + rules.gravity_m_s2).abs() < 0.4,
            "{velocity:?}"
        );
        // And catches them at the end of it.
        rope.swing(3.0, &mut position, &mut velocity, 0.0, &rules);
        assert!((position.y - 10.0).abs() < 0.01, "{position:?}");
    }
}
