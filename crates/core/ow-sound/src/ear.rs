//! From how loud things really are to how loud they are played.

use ow_rules::rule_struct;

rule_struct! {
    /// How an ear is set.
    pub struct EarRules under "sound" {
        /// The loudness that is played at full level when nothing louder is
        /// about, in decibels: speech close by.
        quiet_top_db: 72.0,
        /// How much of a difference in true loudness is played, 0 to 1. The
        /// world spans 140 dB and a room at home leaves perhaps 50.
        range: 0.7,
        /// How far below the loudest a sound is still played, in decibels of
        /// true loudness. Anything quieter is drowned.
        drowned_below_db: 55.0,
        /// How fast the ear closes to something loud, in decibels a second.
        closes_db_s: 400.0,
        /// How fast it opens again after it, in decibels a second.
        opens_db_s: 14.0,
    }
}

impl EarRules {
    /// For playing late at night: loud things are held down and quiet ones
    /// brought up.
    pub fn night() -> Self {
        Self {
            range: 0.4,
            ..Self::default()
        }
    }
}

/// An ear, or the microphone that stands for one: how loud the loudest thing
/// about is to it now.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ear {
    rules: EarRules,
    top_db: f32,
}

impl Ear {
    /// An ear in a quiet place.
    pub fn new(rules: EarRules) -> Self {
        Self {
            rules,
            top_db: rules.quiet_top_db as f32,
        }
    }

    /// The loudness that is played at full level now, in decibels.
    pub fn top_db(&self) -> f32 {
        self.top_db
    }

    /// Gets used to what is heard for some seconds, given how loud the
    /// loudest of it is where the ear is, in decibels.
    pub fn hear(&mut self, loudest_db: f32, elapsed_s: f32) {
        let quiet = self.rules.quiet_top_db as f32;
        let wanted = if loudest_db.is_finite() {
            loudest_db.max(quiet)
        } else {
            quiet
        };
        let elapsed_s = elapsed_s.clamp(0.0, 1.0);
        let step = if wanted > self.top_db {
            (self.rules.closes_db_s as f32 * elapsed_s).min(wanted - self.top_db)
        } else {
            -(self.rules.opens_db_s as f32 * elapsed_s).min(self.top_db - wanted)
        };
        self.top_db += step;
    }

    /// The gain to play something at that is this loud where the ear is, in
    /// decibels: 1 at the top, and `None` for what is drowned or too quiet to
    /// be heard at all.
    pub fn gain(&self, level_db: f32) -> Option<f32> {
        let under_db = self.top_db - level_db;
        let drowned_db = self.rules.drowned_below_db as f32;
        if !level_db.is_finite() || level_db <= 0.0 || under_db >= drowned_db {
            return None;
        }
        // Fades out over the last of it, so that nothing cuts in or out.
        let left = ((drowned_db - under_db) / 10.0).min(1.0);
        Some(10.0_f32.powf(-under_db.max(0.0) * self.rules.range as f32 / 20.0) * left)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_ear_closes_to_what_is_loud_and_opens_again() {
        let mut ear = Ear::new(EarRules::default());
        let steps = ear.gain(50.0).unwrap();
        assert!((0.1..0.4).contains(&steps), "{steps}");
        assert_eq!(ear.gain(72.0), Some(1.0));
        // Beside a jet of 110 dB the steps are drowned.
        for _ in 0..30 {
            ear.hear(110.0, 1.0 / 60.0);
        }
        assert_eq!(ear.top_db(), 110.0);
        assert_eq!(ear.gain(50.0), None);
        assert_eq!(ear.gain(110.0), Some(1.0));
        // They come back a few seconds after it has gone.
        for _ in 0..60 {
            ear.hear(f32::NEG_INFINITY, 1.0 / 60.0);
        }
        assert!(ear.top_db() > 90.0);
        for _ in 0..240 {
            ear.hear(30.0, 1.0 / 60.0);
        }
        assert_eq!(ear.gain(50.0), Some(steps));
        assert_eq!(ear.gain(-3.0), None);
        assert_eq!(ear.gain(f32::NAN), None);
    }

    #[test]
    fn at_night_the_quiet_is_nearer_to_the_loud() {
        let day = Ear::new(EarRules::default()).gain(40.0).unwrap();
        let night = Ear::new(EarRules::night()).gain(40.0).unwrap();
        assert!(night > day * 2.0, "{night} {day}");
    }
}
