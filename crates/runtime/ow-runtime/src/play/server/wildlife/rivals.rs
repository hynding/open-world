//! Animals that drive others of their kind off their ground.

use super::{GroupUnit, Wildlife};
use ow_geo::Geodetic;
use ow_math::{DVec3, SeededRng};
use ow_sound::NoiseKind;
use ow_wildlife::{Species, Stand};

/// How far off a neighbour may live for one to stray onto its ground, in metres.
const NEIGHBOURS_WITHIN_M: f64 = 420.0;
/// How near a player that ground must be, or nobody would see it, in metres.
const SEEN_WITHIN_M: f64 = 220.0;
/// How often it is asked who strays, in seconds.
const ASKS_EVERY_S: f64 = 2.0;
/// How often two that are at each other make themselves heard, in seconds, and how much later the
/// one answers the other, as a share of that.
const CALLS_EVERY_S: f64 = 1.9;
const ANSWERS_AFTER: f64 = 0.45;
/// Mixed into the number of the question for the answer.
const STRAY_SALT: u64 = 0x0073_7472_6179;

/// One animal that is on its feet, or on the wing.
struct One {
    unit: usize,
    index: usize,
    species: Species,
    at: DVec3,
}

/// What came of looking at the rivals.
pub(super) enum Told {
    /// One has set off after another of a kind, at a place.
    SetsOff(Species, Species, Geodetic),
    /// One of a kind makes itself heard at another, at a place in Earth-centred metres.
    Calls(Species, DVec3),
    /// One of a kind has gone off to the ground of a neighbour so far away, in metres.
    Strays(Species, f64),
}

/// What is heard of one of a kind that is at odds with another, if it has a voice.
pub(super) fn voice_of(species: Species) -> Option<NoiseKind> {
    Some(match species {
        Species::Cat => NoiseKind::Yowl,
        Species::Raccoon => NoiseKind::Chitter,
        Species::Coyote | Species::Bobcat | Species::MountainLion => NoiseKind::Growl,
        Species::Crow => NoiseKind::Caw,
        Species::Hawk => NoiseKind::Shriek,
        Species::Owl => NoiseKind::Hoot,
        _ => return None,
    })
}

fn middle_of(unit: &GroupUnit) -> DVec3 {
    unit.frame.to_world(unit.group.centre())
}

fn home_of(unit: &GroupUnit) -> DVec3 {
    unit.frame.to_world(DVec3::ZERO)
}

impl Wildlife {
    /// Has now and then a group stray onto the ground of another near one of the players.
    fn someone_strays(&mut self, players: &[DVec3], seconds: f64) -> Option<Told> {
        let asked = (seconds / ASKS_EVERY_S).max(0.0) as u64;
        if asked == self.asked {
            return None;
        }
        self.asked = asked;
        let mut rng = SeededRng::new(STRAY_SALT).fork(asked);
        if !rng.chance(ASKS_EVERY_S / self.territory.strays_every_s.max(ASKS_EVERY_S)) {
            return None;
        }
        let groups = &self.groups;
        if groups.iter().any(|unit| unit.group.is_straying()) {
            return None;
        }
        let is_seen = |at: DVec3| {
            let mut all = players.iter();
            all.any(|player| player.distance(at) < SEEN_WITHIN_M)
        };
        let mut pairs: Vec<(usize, DVec3, f64)> = Vec::new();
        for holder in groups.iter().filter(|unit| is_seen(home_of(unit))) {
            let home = home_of(holder);
            for (index, stray) in groups.iter().enumerate() {
                let away_m = home_of(stray).distance(home);
                if stray.cell != holder.cell
                    && holder.group.species.drives_off(stray.group.species)
                    && away_m < NEIGHBOURS_WITHIN_M
                {
                    pairs.push((index, home, away_m));
                }
            }
        }
        let &(index, home, away_m) = pairs.get(rng.index(pairs.len().max(1)))?;
        let unit = self.groups.get_mut(index)?;
        unit.group.stray_to(unit.frame.to_local(home));
        Some(Told::Strays(unit.group.species, away_m))
    }

    /// Goes on for `dt` seconds with animals that hold their ground.
    pub(super) fn hold_ground(&mut self, dt: f64, players: &[DVec3], seconds: f64) -> Vec<Told> {
        let mut told = Vec::new();
        if self.territory.enabled < 0.5 {
            return told;
        }
        told.extend(self.someone_strays(players, seconds));
        let is_party =
            |species: Species| species.holds_m().is_some() || Species::Crow.drives_off(species);
        let all: Vec<One> = self
            .groups
            .iter()
            .enumerate()
            .filter(|(_, unit)| is_party(unit.group.species))
            .flat_map(|(number, unit)| {
                let beasts = unit.beasts.iter().enumerate();
                let up = beasts.filter(|(_, beast)| beast.down.is_none());
                up.map(move |(index, beast)| One {
                    unit: number,
                    index,
                    species: unit.group.species,
                    at: beast.place.to_ecef(),
                })
            })
            .collect();
        let mut stared_at: Vec<(usize, usize, DVec3)> = Vec::new();
        let mut driven: Vec<(usize, usize, DVec3)> = Vec::new();
        for one in &all {
            let Some(holds_m) = one.species.holds_m() else {
                continue;
            };
            let Some(unit) = self.groups.get_mut(one.unit) else {
                continue;
            };
            let home = home_of(unit);
            if unit.group.is_straying() {
                // Whoever is off its own ground holds none.
                continue;
            }
            let rival = all
                .iter()
                .filter(|other| other.unit != one.unit && one.species.drives_off(other.species))
                .filter(|other| other.at.distance(home) < holds_m + one.species.minds_rival_m())
                .min_by(|a, b| a.at.distance(one.at).total_cmp(&b.at.distance(one.at)));
            let Some(rival) = rival else {
                continue;
            };
            let at = unit.frame.to_local(rival.at);
            if rival.at.distance(one.at) > one.species.minds_rival_m() {
                // It goes to meet it.
                unit.group.make_for(at);
                continue;
            }
            let Some(animal) = unit.group.animals.get_mut(one.index) else {
                continue;
            };
            let stand = animal.holds_against(at, one.species, &self.territory, dt);
            let meets_a_stray =
                (self.groups.get(rival.unit)).is_some_and(|theirs| theirs.group.is_straying());
            if stand != Stand::LetsBe && meets_a_stray {
                // Each has its own time, and no two pairs the same.
                let apart = SeededRng::new(one.unit as u64).next_f64();
                let turn =
                    |seconds: f64, after: f64| (seconds / CALLS_EVERY_S - apart - after).floor();
                let calls = |after: f64| turn(seconds, after) > turn(seconds - dt, after);
                if calls(0.0) || stand == Stand::SetsOff {
                    told.push(Told::Calls(one.species, one.at));
                }
                if calls(ANSWERS_AFTER) {
                    told.push(Told::Calls(rival.species, rival.at));
                }
            }
            match stand {
                Stand::Stares => stared_at.push((rival.unit, rival.index, one.at)),
                Stand::SetsOff => {
                    driven.push((rival.unit, rival.index, one.at));
                    self.driven_off += 1;
                    let theirs = self.groups.get(rival.unit);
                    if theirs.is_some_and(|theirs| theirs.group.is_straying()) {
                        let place = Geodetic::from_ecef(one.at);
                        told.push(Told::SetsOff(one.species, rival.species, place));
                    }
                }
                Stand::Drives => driven.push((rival.unit, rival.index, one.at)),
                Stand::LetsBe => {}
            }
        }
        for (unit, index, from) in stared_at {
            if let Some(unit) = self.groups.get_mut(unit)
                && let Some(animal) = unit.group.animals.get_mut(index)
            {
                animal.is_stared_at(unit.frame.to_local(from), dt);
            }
        }
        for (unit, index, from) in driven {
            let Some(unit) = self.groups.get_mut(unit) else {
                continue;
            };
            let middle = middle_of(unit);
            unit.group.go_home();
            let Some(beast) = unit.beasts.get(index) else {
                continue;
            };
            let at = beast.place.to_ecef();
            // Away, and rather towards its own ground.
            let home = (home_of(unit) - middle).normalize_or(DVec3::ZERO) * 0.4;
            let away = (at - from).normalize_or(DVec3::X) + home;
            if let Some(animal) = unit.group.animals.get_mut(index) {
                animal.flee(unit.frame.direction_to_local(away));
            }
        }
        told
    }
}
