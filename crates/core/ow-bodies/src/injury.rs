//! How a body is hurt, region by region, and mends.

use crate::StrikeRules;

/// A region of a person's body that can be hurt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Region {
    /// The head: enough harm puts them out for a while.
    Head,
    /// The chest and the belly.
    Torso,
    /// The arms: harm weakens the blows they strike.
    Arms,
    /// The legs: harm makes them limp.
    Legs,
}

impl Region {
    /// Every region, in the order their numbers travel in.
    pub const ALL: [Self; 4] = [Self::Head, Self::Torso, Self::Arms, Self::Legs];

    /// The region's name.
    pub fn name(self) -> &'static str {
        match self {
            Self::Head => "head",
            Self::Torso => "chest",
            Self::Arms => "arms",
            Self::Legs => "legs",
        }
    }

    fn index(self) -> usize {
        self as usize
    }
}

/// How hurt each region is: 0 is sound and 1 is as bad as it gets.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Injuries {
    hurt: [f64; 4],
    /// Seconds since the last harm.
    quiet_s: f64,
}

impl Injuries {
    /// How hurt a region is, 0 to 1.
    pub fn of(&self, region: Region) -> f64 {
        self.hurt[region.index()]
    }

    /// True while anything hurts.
    pub fn any(&self) -> bool {
        self.hurt.iter().any(|hurt| *hurt > 0.0)
    }

    /// Hurts a region by a share of all it can take.
    pub fn harm(&mut self, region: Region, share: f64) {
        if share.is_finite() && share > 0.0 {
            let hurt = &mut self.hurt[region.index()];
            *hurt = (*hurt + share).min(1.0);
            self.quiet_s = 0.0;
        }
    }

    /// Takes a share off what hurts everywhere, as first aid does.
    pub fn treat(&mut self, share: f64) {
        if share.is_finite() && share > 0.0 {
            for hurt in &mut self.hurt {
                *hurt = (*hurt - share).max(0.0);
            }
        }
    }

    /// Lets `dt` seconds pass: after a quiet while, what hurts mends.
    pub fn pass(&mut self, dt: f64, rules: &StrikeRules) {
        let dt = dt.max(0.0);
        self.quiet_s += dt;
        if self.quiet_s >= rules.mends_after_s {
            self.treat(dt / rules.mends_in_s.max(1.0));
        }
    }

    /// True when they are too hurt to stay on their feet.
    pub fn floors(&self, rules: &StrikeRules) -> bool {
        self.of(Region::Head) >= rules.floors_at || self.of(Region::Torso) >= rules.floors_at
    }

    /// Brings the head and the chest back from what put them down, so that
    /// someone who has got up can stay up.
    pub fn come_round(&mut self, rules: &StrikeRules) {
        let most = (rules.floors_at - rules.harm).clamp(0.0, 1.0);
        for region in [Region::Head, Region::Torso] {
            let hurt = &mut self.hurt[region.index()];
            *hurt = hurt.min(most);
        }
    }

    /// The share of their usual speed they can move at, 0 to 1.
    pub fn pace(&self, rules: &StrikeRules) -> f64 {
        1.0 - rules.limp.clamp(0.0, 1.0) * self.of(Region::Legs)
    }

    /// The share of their usual strength they strike with, 0 to 1.
    pub fn strength(&self, rules: &StrikeRules) -> f64 {
        1.0 - rules.weaken.clamp(0.0, 1.0) * self.of(Region::Arms)
    }

    /// Each region in the order of [`Region::ALL`], as numbers from 0 for
    /// sound to 255, for sending.
    pub fn to_bytes(&self) -> [u8; 4] {
        self.hurt.map(|hurt| (hurt * 255.0).ceil() as u8)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn harm_adds_up_floors_and_mends() {
        let rules = StrikeRules::default();
        let mut hurt = Injuries::default();
        let mut blows = 0;
        while !hurt.floors(&rules) {
            hurt.harm(Region::Torso, rules.harm);
            blows += 1;
            assert!(blows < 20);
        }
        assert!((2..=6).contains(&blows), "{blows} blows");
        hurt.come_round(&rules);
        assert!(!hurt.floors(&rules) && hurt.any());
        for _ in 0..((rules.mends_after_s + rules.mends_in_s) as u32 + 2) {
            hurt.pass(1.0, &rules);
        }
        assert!(!hurt.any(), "{hurt:?}");
    }

    #[test]
    fn sore_legs_slow_and_sore_arms_weaken() {
        let rules = StrikeRules::default();
        let mut hurt = Injuries::default();
        assert_eq!((hurt.pace(&rules), hurt.strength(&rules)), (1.0, 1.0));
        hurt.harm(Region::Legs, 1.0);
        hurt.harm(Region::Arms, 0.5);
        assert!(hurt.pace(&rules) < 0.8 && hurt.pace(&rules) > 0.2);
        assert!(hurt.strength(&rules) < 1.0);
        assert!(!hurt.floors(&rules), "nobody falls down for a sore leg");
        assert_eq!(hurt.to_bytes(), [0, 0, 128, 255]);
        hurt.treat(1.0);
        assert!(!hurt.any());
        hurt.harm(Region::Head, f64::NAN);
        assert!(!hurt.any());
    }
}
