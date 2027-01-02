//! Ground that animals hold against others of their kind.
//!
//! Some kinds keep a stretch of ground to themselves. Now and then a group strays onto a
//! neighbour's. Whoever holds it goes to meet it: on foot the two stand and stare at one
//! another for a moment, then the stranger is run off. A bird flies straight at it. Crows do
//! the same to birds of prey, whoever's ground it is.

use crate::group::{Animal, Group, flat};
use crate::species::Species;
use ow_math::{DVec3, wrap_angle};
use ow_rules::rule_struct;

rule_struct! {
    /// How animals hold their ground.
    pub struct TerritoryRules under "territory" {
        /// 1 has animals hold their ground against others of their kind; 0 has them share it.
        enabled: 1.0,
        /// How often one of a kind strays onto a neighbour's ground, in seconds, where there is
        /// a neighbour.
        strays_every_s: 90.0,
        /// How long two on foot stare at one another before one is run off, in seconds.
        stares_s: 3.0,
    }
}

/// How long a group is on its way to a neighbour's ground at most, in seconds.
const STRAYS_FOR_S: f64 = 320.0;
/// How quickly one turns to face a rival, in radians per second.
const FACES_RAD_S: f64 = 3.0;
/// How long a stare is remembered once the two are apart, as a share of how long it was for
/// each second.
const FORGETS_PER_S: f64 = 0.2;
/// How long a bird goes on at a rival it no longer sees, in seconds.
const KEEPS_AT_S: f64 = 1.0;

/// What one that holds its ground does about a rival.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stand {
    /// It stands and stares.
    Stares,
    /// It has just set off after it.
    SetsOff,
    /// It is after it.
    Drives,
    /// It has run far enough, and lets it be.
    LetsBe,
}

impl Species {
    /// How far from the middle of its ground a group lets no other of its kind come, in
    /// metres. Nothing for those that share.
    pub fn holds_m(self) -> Option<f64> {
        match self {
            Species::Hawk => Some(150.0),
            Species::Owl => Some(90.0),
            Species::Crow => Some(80.0),
            Species::Coyote => Some(90.0),
            Species::Bobcat => Some(80.0),
            Species::MountainLion => Some(130.0),
            Species::Raccoon => Some(16.0),
            Species::Cat => Some(18.0),
            _ => None,
        }
    }

    /// Whether it drives one of another group off.
    pub fn drives_off(self, other: Species) -> bool {
        (self == other && self.holds_m().is_some())
            || (self == Species::Crow
                && matches!(other, Species::Hawk | Species::Owl | Species::Vulture))
    }

    /// How near a rival must be for it to do something about it, in metres.
    pub fn minds_rival_m(self) -> f64 {
        match self {
            Species::Raccoon | Species::Cat => 9.0,
            _ if self.flies() => 70.0,
            _ => 30.0,
        }
    }
}

impl Animal {
    /// Turns towards `at`, in the group's axes, and stays where it is for now.
    fn stares_at(&mut self, at: DVec3, dt: f64) {
        let way = flat(at - self.position);
        let turn = wrap_angle(way.x.atan2(-way.z) - self.facing_rad);
        self.facing_rad += turn.clamp(-FACES_RAD_S * dt, FACES_RAD_S * dt);
        self.spot = None;
        self.rest_s = self.rest_s.max(dt * 2.0);
        self.stared_s += dt;
    }

    /// Holds its ground against a rival at `at`, in the group's axes, for `dt` seconds.
    pub fn holds_against(
        &mut self,
        at: DVec3,
        species: Species,
        rules: &TerritoryRules,
        dt: f64,
    ) -> Stand {
        if self.fright_s > 0.0 {
            return Stand::LetsBe;
        }
        if species.flies() {
            let was_at_it = self.drives.is_some();
            self.drives = Some((at, KEEPS_AT_S));
            return if was_at_it {
                Stand::Drives
            } else {
                Stand::SetsOff
            };
        }
        if self.stared_s < rules.stares_s {
            self.stares_at(at, dt);
            return Stand::Stares;
        }
        if self.hunt(at) {
            Stand::SetsOff
        } else if self.is_hunting() {
            Stand::Drives
        } else {
            Stand::LetsBe
        }
    }

    /// Stares back at one that holds its ground, at `at` in the group's axes.
    pub fn is_stared_at(&mut self, at: DVec3, dt: f64) {
        if self.fright_s <= 0.0 {
            self.stares_at(at, dt);
        }
    }

    /// Forgets by and by about a rival that is gone.
    pub(crate) fn calms_down(&mut self, dt: f64) {
        self.stared_s = (self.stared_s - FORGETS_PER_S * dt).max(0.0);
        self.drives = self
            .drives
            .and_then(|(at, left_s)| (left_s > dt).then_some((at, left_s - dt)));
    }
}

impl Group {
    /// Sends the group off to somewhere beyond its own ground, in its axes.
    pub fn stray_to(&mut self, at: DVec3) {
        self.strays = Some((flat(at), STRAYS_FOR_S));
    }

    /// True while it is off its own ground, or on its way.
    pub fn is_straying(&self) -> bool {
        self.strays.is_some()
    }

    /// Ends that: it goes home.
    pub fn go_home(&mut self) {
        self.strays = None;
        self.make_for(DVec3::ZERO);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f64 = 1.0 / 30.0;

    /// Has a cat, or whatever it is, meet another 6 m off. Returns how long it stared, how
    /// long it was after it and how far apart they were in the end.
    fn meets(species: Species) -> (f64, f64, f64) {
        let rules = TerritoryRules::default();
        let mut home = Group::new(species, 3);
        let mut stray = Group::new(species, 4);
        home.animals.truncate(1);
        stray.animals.truncate(1);
        let high = home.animals[0].position.y;
        home.animals[0].position = DVec3::new(0.0, high, 0.0);
        stray.animals[0].position = DVec3::new(6.0, high, 0.0);
        let (mut stared_s, mut after_s) = (0.0, 0.0);
        for _ in 0..(14.0 / DT) as usize {
            let at = stray.animals[0].position;
            let from = home.animals[0].position;
            if flat(at - from).length() < species.minds_rival_m() {
                match home.animals[0].holds_against(at, species, &rules, DT) {
                    Stand::Stares => {
                        stared_s += DT;
                        stray.animals[0].is_stared_at(from, DT);
                    }
                    Stand::SetsOff | Stand::Drives => {
                        after_s += DT;
                        stray.animals[0].flee(at - from);
                    }
                    Stand::LetsBe => {}
                }
            }
            home.step(DT, DVec3::ZERO);
            stray.step(DT, DVec3::ZERO);
        }
        let apart = flat(home.animals[0].position - stray.animals[0].position);
        (stared_s, after_s, apart.length())
    }

    #[test]
    fn two_cats_stare_and_one_is_run_off() {
        let (stared_s, after_s, apart_m) = meets(Species::Cat);
        assert!((2.8..4.5).contains(&stared_s), "stared for {stared_s} s");
        assert!(after_s > 0.1, "was after it for {after_s} s");
        assert!(apart_m > 9.0, "{apart_m} m apart");
    }

    #[test]
    fn a_hawk_flies_at_another_at_once() {
        let (stared_s, after_s, apart_m) = meets(Species::Hawk);
        assert_eq!(stared_s, 0.0);
        assert!(after_s > 1.0);
        assert!(apart_m > 20.0, "{apart_m} m apart");
    }

    #[test]
    fn a_group_strays_to_its_neighbours_and_comes_home() {
        for species in [Species::Cat, Species::Coyote, Species::Hawk] {
            let mut group = Group::new(species, 8);
            let there = DVec3::new(180.0, 0.0, 0.0);
            group.stray_to(there);
            let near = |group: &Group, at: DVec3| {
                let first = group.animals[0].position;
                flat(first - at).length() < 60.0
            };
            let mut came_s = None;
            for tick in 0..(300.0 / DT) as usize {
                group.step(DT, DVec3::ZERO);
                if near(&group, there) {
                    came_s = Some(tick as f64 * DT);
                    break;
                }
            }
            assert!(came_s.is_some(), "a {} never came", species.name());
            group.go_home();
            assert!(!group.is_straying());
        }
    }

    #[test]
    fn those_in_herds_share_and_crows_mind_birds_of_prey() {
        assert!(!Species::Deer.drives_off(Species::Deer));
        assert!(!Species::Gull.drives_off(Species::Gull));
        assert!(Species::Crow.drives_off(Species::Hawk));
        assert!(!Species::Hawk.drives_off(Species::Crow));
        assert!(Species::Cat.drives_off(Species::Cat));
    }
}
