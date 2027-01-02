//! What a group is about besides going over its own ground.
//!
//! Gulls come down together and stand on the sand with their heads to the wind, and get up
//! again one after another; birds gather over a shoal of fish; dolphins ride along at the bow
//! of a boat and sea lions go round whoever swims; and a group whose time is over goes off,
//! as it came, over the land or through the water and not from one moment to the next.

use crate::Species;
use crate::group::{Animal, Group, flat};
use ow_math::{DVec3, SeededRng, wrap_angle};

/// What a group is about.
#[derive(Debug, Clone, PartialEq, Default)]
pub enum Errand {
    /// It goes over its ground as it likes.
    #[default]
    Roams,
    /// Its birds stand on the ground.
    Rests(Rest),
    /// It feeds at a place in the group's axes.
    Feeds(DVec3),
    /// It goes off for good, in this direction over the ground.
    Goes(DVec3),
    /// Those that swim go along with something at a place that moves so fast, in the group's
    /// axes, in metres and metres per second: at the bow of a boat.
    Along(DVec3, DVec3),
    /// Those that swim go round something at a place in the group's axes, to look at it.
    Circles(DVec3),
}

/// Where the birds of a group stand.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Rest {
    /// A spot for each, in the group's axes: how high it is over the ground is how much higher
    /// than that they stand, on a deck or a roof.
    pub spots: Vec<DVec3>,
    /// The compass direction they face, in radians: into the wind.
    pub facing_rad: f64,
    /// Whether they walk about and pick at the ground.
    pub feeds: bool,
}

/// How a bird that comes down slows with the way it has to go, per second, and the slowest it
/// does, in metres per second.
const SLOWS_PER_S: f64 = 0.55;
const SLOWEST_M_S: f64 = 1.3;
/// How high over its spot it is for each metre it has to go, and how quickly it goes up and
/// down for that, per second and at most in metres per second.
const GLIDES: f64 = 0.28;
const SINKS_PER_S: f64 = 1.4;
const SINKS_MOST_M_S: f64 = 3.0;
/// How hard it steers for that, as a multiple of its cruising speed per second.
const LANDS_TURN: f64 = 1.5;
/// How near its spot and how near the ground it is when it stands, in metres.
const DOWN_WITHIN_M: (f64, f64) = (0.45, 0.16);
/// How long the birds of a flock take to get up by themselves, one after another, in seconds.
const GETS_UP_S: f64 = 1.6;
/// How fast one that walks about goes, in metres per second, how far at a time, in metres, and
/// how long it stays where it is, in seconds.
const WALKS_M_S: f64 = 0.45;
const WALKS_M: f64 = 1.6;
const STAYS_S: (f64, f64) = (2.0, 9.0);
/// How quickly it turns on its feet, in radians per second, and how far off the wind each
/// stands at most.
const TURNS_RAD_S: f64 = 2.5;
const OFF_WIND_RAD: f64 = 0.45;
/// How fast a bird goes up off the ground, as a share of its cruising speed.
const UP_SHARE: f64 = 0.4;
/// How far a fright spreads from one to the next that stands, in metres, how quickly, per
/// second, and how much of it is left each time, so that it dies away.
const SPREADS_M: f64 = 13.0;
const SPREADS_PER_S: f64 = 5.0;
const SPREADS_LEAVES: f64 = 0.85;
const SPREADS_FROM_S: f64 = 2.0;
/// Beside a bow: how far aside and how far back each pair is from the one before it, in
/// metres, how quickly they make for their places, per second, the fastest they go, in metres
/// per second, and how hard they push for it, in metres per second squared.
const BOW_ASIDE_M: f64 = 2.4;
const BOW_BACK_M: f64 = 2.6;
const BOW_PER_S: f64 = 0.7;
const BOW_FASTEST_M_S: f64 = 12.5;
const BOW_PUSH_M_S2: f64 = 6.0;
/// How much farther off than it lets people come one that looks at somebody goes round them, in
/// metres, and how fast, as a share
/// of its cruising speed.
const CIRCLES_M: f64 = 2.5;
const CIRCLES_SHARE: f64 = 1.1;

/// The compass direction of a way over the ground, in radians.
fn bearing(way: DVec3) -> f64 {
    way.x.atan2(-way.z)
}

impl Animal {
    /// True while it stands on the ground, for a bird.
    pub fn is_settled(&self) -> bool {
        self.settled
    }

    /// Goes on for `dt` seconds with coming down on a spot, or with standing there. Returns
    /// false for one that is too frightened to.
    pub(crate) fn rests_on(
        &mut self,
        dt: f64,
        which: usize,
        rest: &Rest,
        cruise: f64,
        rng: &mut SeededRng,
    ) -> bool {
        let count = rest.spots.len().max(1);
        let Some(mut spot) = rest.spots.get(which % count).copied() else {
            return false;
        };
        if self.fright_s > 0.0 {
            return false;
        }
        if let Some(walked_to) = self.spot.filter(|_| self.settled) {
            spot = walked_to;
        }
        let to_go = flat(spot - self.position);
        if !self.settled {
            let far_m = to_go.length();
            let wanted = to_go.normalize_or(DVec3::ZERO)
                * (far_m * SLOWS_PER_S)
                    .clamp(SLOWEST_M_S, cruise * 1.1)
                    .min(far_m / dt.max(1e-3));
            let over_m = spot.y + (far_m * GLIDES).min(self.position.y.max(spot.y + 8.0));
            let climbs =
                ((over_m - self.position.y) * SINKS_PER_S).clamp(-SINKS_MOST_M_S, SINKS_MOST_M_S);
            let steer = wanted + DVec3::Y * climbs - self.velocity;
            let most = cruise * LANDS_TURN * dt;
            self.velocity += steer.normalize_or(DVec3::ZERO) * steer.length().min(most);
            self.position += self.velocity * dt;
            self.position.y = self.position.y.max(spot.y);
            if far_m < DOWN_WITHIN_M.0 && self.position.y - spot.y < DOWN_WITHIN_M.1 {
                self.facing_rad = self.heading_rad();
                self.settled = true;
                self.spot = None;
                self.rest_s = rng.range(STAYS_S.0, STAYS_S.1);
                self.velocity = DVec3::ZERO;
                self.position.y = spot.y;
            }
            return true;
        }
        self.position.y = spot.y;
        let (mut faces, mut speed) = (None, 0.0);
        if self.spot.is_some() && to_go.length() > WALKS_M_S * dt * 2.0 {
            faces = Some(bearing(to_go));
            speed = WALKS_M_S;
        } else if self.rest_s > 0.0 {
            self.spot = None;
            self.rest_s -= dt;
            // Each a little otherwise than the next, and always the same way.
            let off = ((which as f64 * 2.399).sin()) * OFF_WIND_RAD;
            faces = Some(rest.facing_rad + off).filter(|_| !rest.feeds);
        } else {
            self.rest_s = rng.range(STAYS_S.0, STAYS_S.1);
            if rest.feeds {
                let home = rest.spots.get(which % count).copied().unwrap_or(spot);
                let around = rng.range(0.0, std::f64::consts::TAU);
                let way = DVec3::new(around.sin(), 0.0, -around.cos());
                self.spot = Some(home + way * (WALKS_M * rng.next_f64()));
            }
        }
        if let Some(faces) = faces {
            let turn = wrap_angle(faces - self.facing_rad);
            self.facing_rad += turn.clamp(-TURNS_RAD_S * dt, TURNS_RAD_S * dt);
        }
        self.velocity = DVec3::new(self.facing_rad.sin(), 0.0, -self.facing_rad.cos()) * speed;
        self.position += self.velocity * dt;
        true
    }

    /// One that stands gets up into the air, going at first the way it faces or flees.
    fn gets_up(&mut self, cruise: f64) {
        self.settled = false;
        self.spot = None;
        let ahead = if self.fright_s > 0.0 {
            self.away
        } else {
            DVec3::new(self.facing_rad.sin(), 0.0, -self.facing_rad.cos())
        };
        self.velocity = ahead * (cruise * 0.6) + DVec3::Y * (cruise * UP_SHARE);
    }

    /// Goes along beside the bow of a boat for `dt` seconds.
    pub(crate) fn rides_along(&mut self, dt: f64, which: usize, (bow, goes): (DVec3, DVec3)) {
        let ahead = flat(goes).normalize_or(DVec3::X);
        let right = DVec3::new(-ahead.z, 0.0, ahead.x);
        let side = if which.is_multiple_of(2) { 1.0 } else { -1.0 };
        let pair = (which / 2) as f64;
        let place = bow + right * (side * BOW_ASIDE_M * (1.0 + 0.35 * pair))
            - ahead * (BOW_BACK_M * pair + 0.8 * side);
        self.swims_to(dt, place, goes, BOW_FASTEST_M_S);
    }

    /// Goes round a place for `dt` seconds.
    pub(crate) fn goes_round(&mut self, dt: f64, which: usize, at: DVec3, species: Species) {
        let cruise = species.cruise_m_s();
        let out = flat(self.position - at);
        let away = out.normalize_or(DVec3::X);
        // All the same way round, and not in one another's wake.
        let round = DVec3::new(-away.z, 0.0, away.x) * (cruise * CIRCLES_SHARE);
        let place = flat(at) + away * (species.shy_m() + CIRCLES_M + 1.3 * (which % 3) as f64);
        self.swims_to(dt, place, round, cruise * 1.8);
    }

    /// Steers for a place that moves with `goes`, at no more than `fastest` metres per second.
    fn swims_to(&mut self, dt: f64, place: DVec3, goes: DVec3, fastest: f64) {
        let wanted = flat(goes) + flat(place - self.position) * BOW_PER_S;
        let wanted = wanted.normalize_or(DVec3::X) * wanted.length().min(fastest);
        let steer = wanted - flat(self.velocity);
        let most = BOW_PUSH_M_S2 * dt;
        let pushed = steer.normalize_or(DVec3::ZERO) * steer.length().min(most);
        self.velocity = flat(self.velocity) + pushed;
    }
}

impl Group {
    /// What the group is about.
    pub fn errand(&self) -> &Errand {
        &self.errand
    }

    /// Sends the group on an errand. One that has gone off for good goes on with that.
    pub fn send(&mut self, errand: Errand) {
        if !self.is_going() {
            self.errand = errand;
        }
    }

    /// Whether it goes off for good.
    pub fn is_going(&self) -> bool {
        matches!(self.errand, Errand::Goes(_))
    }

    /// How many of its birds stand on the ground.
    pub fn settled(&self) -> usize {
        self.animals.iter().filter(|animal| animal.settled).count()
    }

    /// Puts all of it so far off, in metres east and south, from where it will come.
    pub fn comes_from(&mut self, aside: DVec3) {
        let way = flat(aside) * -1.0;
        let cruise = self.species.cruise_m_s();
        for animal in &mut self.animals {
            animal.position += flat(aside);
            animal.facing_rad = bearing(way);
            if !self.species.walks() {
                animal.velocity = way.normalize_or(DVec3::X) * cruise;
            }
        }
        if self.species.walks() {
            self.centre += flat(aside);
            self.bound_for = DVec3::ZERO;
        }
    }

    /// A fright goes from one to the next of those that stand or go on foot near by, and dies
    /// away; and those that stood get up, in a fright or because they have rested.
    pub(crate) fn stirs(&mut self, dt: f64) {
        let species = self.species;
        if species.swims() {
            return;
        }
        let fled: Vec<(DVec3, DVec3, f64)> = self
            .animals
            .iter()
            .filter(|animal| animal.fright_s > SPREADS_FROM_S)
            .map(|animal| (animal.position, animal.away, animal.fright_s))
            .collect();
        let cruise = species.cruise_m_s();
        let rests = matches!(self.errand, Errand::Rests(_));
        for animal in &mut self.animals {
            let minds = animal.settled || species.walks();
            if minds && animal.fright_s <= 0.0 {
                let near = fled
                    .iter()
                    .filter(|(at, ..)| at.distance(animal.position) < SPREADS_M)
                    .max_by(|a, b| a.2.total_cmp(&b.2));
                if let Some((_, away, fright_s)) = near
                    && self.rng.chance(SPREADS_PER_S * dt)
                {
                    animal.away = *away;
                    animal.fright_s = fright_s * SPREADS_LEAVES;
                }
            }
            if animal.settled
                && (animal.fright_s > 0.0 || (!rests && self.rng.chance(dt / GETS_UP_S)))
            {
                animal.gets_up(cruise);
            }
        }
    }

    /// Keeps the middle of a group that goes off for good ahead of it.
    pub(crate) fn heads_off(&mut self, toward: DVec3) {
        let count = self.animals.len().max(1) as f64;
        let sum = self.animals.iter().map(|animal| flat(animal.position));
        let middle = sum.fold(DVec3::ZERO, |sum, at| sum + at) * (1.0 / count);
        let ahead_m = if self.species.walks() { 30.0 } else { 180.0 };
        self.centre = middle + flat(toward).normalize_or(DVec3::X) * ahead_m;
        self.bound_for = self.centre;
    }
}

impl Species {
    /// Whether flocks of it come down together to stand on the ground.
    pub fn settles(self) -> bool {
        self == Species::Gull
    }

    /// Whether it makes for a shoal of fish at the top of the water.
    pub fn follows_shoals(self) -> bool {
        matches!(
            self,
            Species::Gull | Species::Pelican | Species::Dolphin | Species::SeaLion
        )
    }

    /// Whether it rides at the bow of a boat.
    pub fn rides_bows(self) -> bool {
        self == Species::Dolphin
    }

    /// Whether it comes to look at whoever swims.
    pub fn is_curious(self) -> bool {
        matches!(self, Species::SeaLion | Species::HarbourSeal)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ring(count: usize, at: DVec3) -> Vec<DVec3> {
        (0..count)
            .map(|which| {
                let turn = which as f64 * 2.399;
                let out_m = 1.1 * (which as f64 + 0.5).sqrt();
                at + DVec3::new(turn.sin() * out_m, 0.0, turn.cos() * out_m)
            })
            .collect()
    }

    fn run(group: &mut Group, seconds: f64) {
        for _ in 0..(seconds * 60.0) as u32 {
            group.step(1.0 / 60.0, DVec3::ZERO);
        }
    }

    /// A flock that has come down 60 m off and stands.
    fn resting(feeds: bool) -> Group {
        let mut flock = Group::new(Species::Gull, 7);
        let spots = ring(flock.animals.len(), DVec3::new(60.0, 0.0, 10.0));
        flock.send(Errand::Rests(Rest {
            spots,
            facing_rad: 1.0,
            feeds,
        }));
        run(&mut flock, 45.0);
        flock
    }

    #[test]
    fn a_flock_comes_down_and_stands_with_its_heads_to_the_wind() {
        let mut flock = resting(false);
        assert_eq!(flock.settled(), flock.animals.len());
        run(&mut flock, 12.0);
        for animal in &flock.animals {
            assert_eq!(animal.position.y, 0.0);
            assert!(wrap_angle(animal.heading_rad() - 1.0).abs() < OFF_WIND_RAD + 0.01);
            assert!(animal.position.distance(DVec3::new(60.0, 0.0, 10.0)) < 6.0);
        }
        // It has rested, and gets up one after another.
        flock.send(Errand::Roams);
        run(&mut flock, 0.5);
        let up = flock.animals.len() - flock.settled();
        assert!(up < flock.animals.len());
        run(&mut flock, 20.0);
        assert_eq!(flock.settled(), 0);
        assert!(flock.animals.iter().all(|animal| animal.position.y > 3.0));
    }

    #[test]
    fn they_come_down_gently() {
        let mut flock = Group::new(Species::Gull, 9);
        let spots = ring(flock.animals.len(), DVec3::new(-80.0, 2.0, 0.0));
        let rest = Rest {
            spots,
            ..Rest::default()
        };
        run(&mut flock, 10.0);
        flock.send(Errand::Rests(rest));
        let mut before = flock.animals.clone();
        for _ in 0..(60 * 60) {
            flock.step(1.0 / 60.0, DVec3::ZERO);
            for (now, was) in flock.animals.iter().zip(&before) {
                let went_m = now.position.distance(was.position);
                assert!(went_m < 15.0 / 60.0, "{went_m} m in a tick");
            }
            before.clone_from(&flock.animals);
        }
        assert_eq!(flock.settled(), flock.animals.len());
        assert!(flock.animals.iter().all(|animal| animal.position.y == 2.0));
    }

    #[test]
    fn those_that_feed_walk_about_and_stay_near() {
        let mut flock = resting(true);
        let was = flock.animals.clone();
        run(&mut flock, 30.0);
        assert_eq!(flock.settled(), flock.animals.len());
        let walked = flock.animals.iter().zip(&was);
        let walked = walked.filter(|(now, was)| now.position != was.position);
        assert!(walked.count() > flock.animals.len() / 2);
        for animal in &flock.animals {
            assert!(animal.position.distance(DVec3::new(60.0, 0.0, 10.0)) < 8.0);
        }
    }

    #[test]
    fn one_that_is_frightened_takes_the_rest_up_with_it() {
        let mut flock = resting(false);
        let first = flock.animals[0].position;
        flock.alarm(first + DVec3::new(0.5, 0.0, 0.0), 0.8);
        assert!(flock.animals.iter().filter(|one| one.is_fleeing()).count() <= 2);
        run(&mut flock, 0.1);
        assert!(flock.settled() > 0, "all at the same moment");
        run(&mut flock, 2.5);
        assert_eq!(flock.settled(), 0);
        // It does not go round among them for ever.
        flock.send(Errand::Roams);
        run(&mut flock, 12.0);
        assert!(!flock.animals.iter().any(Animal::is_fleeing));
    }

    #[test]
    fn a_herd_bolts_together() {
        let mut herd = Group::new(Species::Deer, 3);
        run(&mut herd, 5.0);
        assert!(herd.animals.len() > 1);
        let at = herd.animals[0].position;
        herd.alarm(at + DVec3::new(0.3, 0.0, 0.0), 0.5);
        run(&mut herd, 1.2);
        assert!(herd.animals.iter().all(Animal::is_fleeing));
        run(&mut herd, 15.0);
        assert!(!herd.animals.iter().any(Animal::is_fleeing));
    }

    #[test]
    fn a_group_whose_time_is_over_goes_far_off() {
        for species in [Species::Gull, Species::Deer, Species::Crow] {
            let mut group = Group::new(species, 5);
            group.send(Errand::Goes(DVec3::new(1.0, 0.0, 0.0)));
            run(&mut group, 30.0);
            let nearest = group.animals.iter().map(|animal| animal.position.x);
            let nearest = nearest.fold(f64::MAX, f64::min);
            let least = if species.walks() { 60.0 } else { 150.0 };
            assert!(nearest > least, "{species:?} is {nearest} m off");
            // Nothing else is for it any more.
            group.send(Errand::Roams);
            assert!(group.is_going());
        }
    }

    #[test]
    fn a_group_comes_from_afar_to_its_ground() {
        for species in [Species::Gull, Species::Deer] {
            let mut group = Group::new(species, 5);
            let aside = if species.walks() { 40.0 } else { 220.0 };
            group.comes_from(DVec3::new(aside, 0.0, 0.0));
            assert!(
                group
                    .animals
                    .iter()
                    .all(|one| one.position.x > aside - 15.0)
            );
            run(&mut group, 90.0);
            let near = species.range_m() + 60.0;
            assert!(group.animals.iter().all(|one| one.position.length() < near));
        }
    }

    #[test]
    fn dolphins_keep_up_beside_a_bow_and_seals_go_round_a_swimmer() {
        let mut pod = Group::new(Species::Dolphin, 4);
        let goes = DVec3::new(0.0, 0.0, -8.5);
        let mut bow = DVec3::new(20.0, 0.0, -30.0);
        for _ in 0..(40 * 60) {
            bow += goes * (1.0 / 60.0);
            pod.send(Errand::Along(bow, goes));
            pod.step(1.0 / 60.0, DVec3::ZERO);
        }
        for animal in &pod.animals {
            let away = flat(animal.position - bow);
            assert!(away.x.abs() > 1.2 && away.length() < 14.0, "{away:?}");
        }
        let mut seals = Group::new(Species::SeaLion, 4);
        let swimmer = DVec3::new(25.0, 0.0, 0.0);
        seals.send(Errand::Circles(swimmer));
        run(&mut seals, 30.0);
        for animal in &seals.animals {
            let away_m = flat(animal.position - swimmer).length();
            assert!((5.0..14.0).contains(&away_m), "{away_m}");
            assert!(animal.velocity.length() > 0.8);
        }
    }
}
