//! A flock or a pod moving together.

use crate::Species;
use crate::errand::Errand;
use crate::species::Leaps;
use ow_math::{DVec3, SeededRng};

/// How near another animal must be to be kept away from, as a multiple
/// of the animal's own span.
const KEEP_APART_SPANS: f64 = 2.5;
/// How much of a difference in height counts as distance between two of a flock.
const HEIGHT_COUNTS: f64 = 0.25;
/// Where in its line a pelican keeps to, behind the one before it and to its right, as
/// multiples of its span, how hard it steers for that, per second for each metre away, and
/// how quickly it takes up the speed of that one, per second.
const LINE_SPANS: (f64, f64) = (1.7, 0.75);
const LINE_PER_S: f64 = 0.5;
const LINE_ALIGN_PER_S: f64 = 1.6;
/// How long the first of a line takes from skimming the waves to the next time, in seconds,
/// and how hard it steers for the height it wants, per second for each metre.
const SKIMS_EVERY_S: f64 = 70.0;
const SKIMS_PER_S: f64 = 0.4;
/// How near another animal must be to count as a neighbour, in metres.
const NEIGHBOUR_M: f64 = 25.0;
/// How strongly animals steer apart, per second for each metre too close.
const APART_PER_S: f64 = 3.0;
/// How quickly an animal takes up its neighbours' heading, per second.
const ALIGN_PER_S: f64 = 0.8;
/// How strongly an animal is drawn to the middle of its neighbours, per
/// second for each metre away.
const TOGETHER_PER_S: f64 = 0.05;
/// How strongly an animal is drawn to the point the group gathers
/// around, per second for each metre away.
const GATHER_PER_S: f64 = 0.04;
/// How strongly an animal is turned back into its height band, per
/// second for each metre outside it.
const BAND_PER_S: f64 = 1.5;
/// The fastest an animal changes its velocity, as a multiple of its
/// cruising speed per second.
const MOST_TURN: f64 = 1.2;
/// How often the gathering point picks somewhere new to go, in seconds.
const WANDER_EVERY_S: f64 = 14.0;
/// How fast the gathering point travels, as a share of cruising speed.
const WANDER_SHARE: f64 = 0.45;
/// How fast it travels while the group is off to a neighbour's ground.
const STRAYS_SHARE: f64 = 0.8;
/// How strongly a bird that drives another off flies at it, as a multiple of its cruising
/// speed per second.
const DRIVES_TURN: f64 = 1.1;
/// How steeply an animal comes up and goes down at most, in radians.
const STEEPEST_RAD: f64 = 0.5;
/// How long an animal flees from one fright, in seconds.
const FRIGHT_S: f64 = 4.0;
/// Slower than this over the ground an animal stands, in metres per second.
const STANDING_M_S: f64 = 0.02;
/// How steeply a bird goes up when a wall is in its way, as a share of its
/// way along it.
const CLIMBS_SHARE: f64 = 0.6;
/// Where in its rhythm a dolphin is held while it flees: down.
const DIVED_PHASE: f64 = 0.6;

/// How fast things fall, in metres per second squared.
const GRAVITY_M_S2: f64 = 9.81;

/// How often a pelican that fishes sees a fish worth plunging for, in seconds, and how high
/// it must be for that, in metres.
const PLUNGES_EVERY_S: f64 = 28.0;
const PLUNGES_FROM_M: f64 = 5.0;
/// The same for any bird over a shoal of fish, and for a gull, which drops from lower.
const SHOAL_EVERY_S: f64 = 7.0;
const GULL_DIPS_FROM_M: f64 = 2.5;
/// How much harder the birds over a shoal keep to it than to their ground, and the height they
/// keep over it, in metres.
const SHOAL_GATHERS: f64 = 4.0;
const SHOAL_BAND_M: (f64, f64) = (3.0, 11.0);
/// How many times as often dolphins leap beside a bow or at a shoal.
const PLAYS: f64 = 5.0;
/// How long a bird sits on the water after a plunge, in seconds, and how fast it goes on over
/// the water as it falls and when it goes up again, as shares of its cruising speed.
const SITS_S: (f64, f64) = (3.0, 7.0);
const FALLS_ON_SHARE: f64 = 0.35;
const TAKES_OFF_SHARE: f64 = 0.6;

/// What a bird that has seen a fish is at.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Fishing {
    /// It falls with its wings folded, and will sit so long, in seconds.
    Falls(f64),
    /// It sits on the water for so much longer, in seconds.
    Sits(f64),
}

/// A leap out of the water.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Leap {
    /// How long it has gone on, and how long it takes, in seconds.
    been_s: f64,
    takes_s: f64,
    /// How deep it began, in metres above the water: less than nothing.
    from_m: f64,
}

/// One animal of a group.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Animal {
    /// Where it is: metres east, above the ground or sea under the
    /// group, and south of where the group was first seen.
    pub position: DVec3,
    /// How it moves, in the same axes, in metres per second.
    pub velocity: DVec3,
    /// Where it is in its own rhythm of surfacing, or of a pelican of skimming the waves, 0
    /// to 1.
    phase: f64,
    /// How steeply one that swims comes up, in radians.
    tilt_rad: f64,
    /// The leap it is in, if it is.
    leap: Option<Leap>,
    /// Whether it leapt when it last came up.
    leapt: bool,
    /// The plunge for a fish it is in, if it is.
    fishing: Option<Fishing>,
    /// The compass direction it faces while it stands, in radians.
    pub(crate) facing_rad: f64,
    /// How much longer it flees, in seconds, and which way.
    pub(crate) fright_s: f64,
    pub(crate) away: DVec3,
    /// How much longer it stands where it is, in seconds.
    pub(crate) rest_s: f64,
    /// Where it is walking to, if it has made up its mind.
    pub(crate) spot: Option<DVec3>,
    /// Where what it runs after is and how much longer it does, in seconds, and how much
    /// longer it is out of breath from that.
    pub(crate) hunts: Option<(DVec3, f64)>,
    pub(crate) spent_s: f64,
    /// How long it has stared at a rival lately, in seconds, and where the one is that it
    /// flies at and for how much longer it does, in seconds.
    pub(crate) stared_s: f64,
    pub(crate) drives: Option<(DVec3, f64)>,
    /// Whether it stands on the ground, for a bird.
    pub(crate) settled: bool,
}

impl Animal {
    /// The compass direction the animal is headed, in radians clockwise
    /// from north.
    pub fn heading_rad(&self) -> f64 {
        if self.velocity.x.hypot(self.velocity.z) < STANDING_M_S {
            return self.facing_rad;
        }
        self.velocity.x.atan2(-self.velocity.z)
    }

    /// How steeply the animal climbs, in radians; negative when diving.
    pub fn pitch_rad(&self) -> f64 {
        if self.velocity == DVec3::ZERO {
            return 0.0;
        }
        if self.tilt_rad != 0.0 {
            return self.tilt_rad;
        }
        self.velocity
            .y
            .atan2(self.velocity.x.hypot(self.velocity.z).max(1e-6))
    }

    /// True while it is on its way out of the water and back in one leap.
    pub fn is_leaping(&self) -> bool {
        self.leap.is_some()
    }

    /// True while it falls on a fish with its wings folded.
    pub fn is_plunging(&self) -> bool {
        matches!(self.fishing, Some(Fishing::Falls(_)))
    }

    /// True while it flies at a rival to drive it off.
    pub fn is_driving_off(&self) -> bool {
        self.drives.is_some()
    }

    /// True while it is out of breath from a hunt.
    pub fn is_spent(&self) -> bool {
        self.spent_s > 0.0
    }

    /// True while it sits on the water.
    pub fn is_afloat(&self) -> bool {
        matches!(self.fishing, Some(Fishing::Sits(_)))
    }

    /// Goes on with a plunge for `dt` seconds, if it is in one: down, onto the water, and up
    /// from it at `cruise` metres per second.
    fn fishes_on(&mut self, dt: f64, cruise: f64) -> bool {
        let ahead = DVec3::new(self.facing_rad.sin(), 0.0, -self.facing_rad.cos());
        match self.fishing {
            None => return false,
            Some(Fishing::Falls(sits_s)) => {
                self.velocity.y -= GRAVITY_M_S2 * dt;
                let falls_m_s = self.velocity.y;
                self.velocity = ahead * (cruise * FALLS_ON_SHARE) + DVec3::Y * falls_m_s;
                self.position += self.velocity * dt;
                if self.position.y <= 0.0 {
                    self.position.y = 0.0;
                    self.velocity = DVec3::ZERO;
                    self.fishing = Some(Fishing::Sits(sits_s));
                }
            }
            Some(Fishing::Sits(left_s)) => {
                let frightened = self.fright_s > 0.0;
                self.fishing = (left_s > dt && !frightened).then_some(Fishing::Sits(left_s - dt));
                if self.fishing.is_none() {
                    self.velocity = (ahead + DVec3::Y * CLIMBS_SHARE) * (cruise * TAKES_OFF_SHARE);
                }
            }
        }
        true
    }

    /// Goes on with a leap for `dt` seconds.
    fn leaps_on(&mut self, dt: f64, mut leap: Leap, how: &Leaps) {
        leap.been_s += dt;
        let share = (leap.been_s / leap.takes_s).min(1.0);
        // Thrown up, and falling back as anything does.
        let up = 1.0 - (2.0 * share - 1.0).powi(2);
        self.position.y = leap.from_m + (how.peak_m - leap.from_m) * up;
        let turned = share * share * (3.0 - 2.0 * share);
        self.tilt_rad = how.up_rad - (how.up_rad + how.down_rad) * turned;
        self.leap = (share < 1.0).then_some(leap);
    }

    /// Sets it fleeing `away` over the ground, for as long as a fright lasts.
    pub fn flee(&mut self, away: DVec3) {
        self.away = flat(away).normalize_or(DVec3::X);
        self.fright_s = FRIGHT_S;
    }

    /// True while it flees from something.
    pub fn is_fleeing(&self) -> bool {
        self.fright_s > 0.0
    }

    /// Something solid that faces `normal` is in its way: it goes along it
    /// instead, and a bird goes up as well.
    pub fn turn_along(&mut self, normal: DVec3, flies: bool) {
        let speed = self.velocity.length();
        let along = |way: DVec3| {
            let along = way - normal * way.dot(normal).min(0.0);
            if along.length() > way.length() * 0.2 {
                return along;
            }
            // Head on: to one side, always the same one.
            DVec3::new(normal.z, 0.0, -normal.x)
        };
        let mut way = along(self.velocity).normalize_or(DVec3::X);
        if flies {
            way = (way + DVec3::Y * CLIMBS_SHARE).normalize_or(DVec3::Y);
        }
        self.velocity = way * speed;
        if self.fright_s > 0.0 {
            self.away = flat(along(self.away)).normalize_or(DVec3::X);
        }
        if flat(way).length() > 1e-6 && !flies {
            self.facing_rad = way.x.atan2(-way.z);
        }
        self.spot = None;
    }
}

/// A flock or a pod.
#[derive(Debug, Clone, PartialEq)]
pub struct Group {
    /// The kind of animal.
    pub species: Species,
    /// The animals.
    pub animals: Vec<Animal>,
    /// The point the group gathers around, in the animals' axes.
    pub(crate) centre: DVec3,
    /// Where that point is going.
    pub(crate) bound_for: DVec3,
    /// Seconds until it picks somewhere new.
    until_wander_s: f64,
    /// Where it is off to beyond its own ground and for how much longer, in seconds.
    pub(crate) strays: Option<(DVec3, f64)>,
    /// What it is about.
    pub(crate) errand: Errand,
    pub(crate) rng: SeededRng,
}

pub(crate) fn flat(v: DVec3) -> DVec3 {
    DVec3::new(v.x, 0.0, v.z)
}

impl Group {
    /// A group of a species, drawn from a seed, gathered around the
    /// origin of its axes.
    pub fn new(species: Species, seed: u64) -> Self {
        let mut rng = SeededRng::new(seed);
        let (few, many) = species.group_size();
        let count = few + rng.index((many - few + 1) as usize) as u32;
        let (low, high) = species.height_band_m();
        let cruise = species.cruise_m_s();
        let heading = rng.range(0.0, std::f64::consts::TAU);
        let animals = (0..count)
            .map(|_| {
                let position = DVec3::new(
                    rng.range(-12.0, 12.0),
                    rng.range(low, low + (high - low) * 0.5),
                    rng.range(-12.0, 12.0),
                );
                let wobble = heading + rng.range(-0.4, 0.4);
                Animal {
                    position,
                    velocity: DVec3::new(wobble.sin(), 0.0, -wobble.cos()) * cruise,
                    phase: rng.next_f64(),
                    tilt_rad: 0.0,
                    leap: None,
                    leapt: false,
                    fishing: None,
                    facing_rad: wobble,
                    fright_s: 0.0,
                    away: DVec3::ZERO,
                    rest_s: 0.0,
                    spot: None,
                    hunts: None,
                    spent_s: 0.0,
                    stared_s: 0.0,
                    drives: None,
                    settled: false,
                }
            })
            .collect();
        Self {
            species,
            animals,
            centre: DVec3::ZERO,
            bound_for: DVec3::ZERO,
            until_wander_s: 0.0,
            strays: None,
            errand: Errand::Roams,
            rng,
        }
    }

    /// The point the group gathers around: metres east and south of
    /// where it was first seen (the height is always 0).
    pub fn centre(&self) -> DVec3 {
        self.centre
    }

    /// Whether an animal of the group, by its number, that has fish under it now sees one
    /// worth plunging for in the next `dt` seconds. If so it folds its wings and falls on it.
    pub fn sees_a_fish(&mut self, which: usize, dt: f64) -> bool {
        let Some(animal) = self.animals.get_mut(which) else {
            return false;
        };
        let (from_m, every_s) = match (self.species, &self.errand) {
            (Species::Pelican, Errand::Feeds(_)) => (PLUNGES_FROM_M * 0.7, SHOAL_EVERY_S),
            (Species::Pelican, _) => (PLUNGES_FROM_M, PLUNGES_EVERY_S),
            (Species::Gull, Errand::Feeds(_)) => (GULL_DIPS_FROM_M, SHOAL_EVERY_S),
            _ => return false,
        };
        let is_ready = animal.fishing.is_none()
            && !animal.settled
            && animal.fright_s <= 0.0
            && animal.position.y > from_m;
        if !is_ready || !self.rng.chance(dt / every_s) {
            return false;
        }
        animal.facing_rad = animal.heading_rad();
        animal.velocity.y = 0.0;
        animal.fishing = Some(Fishing::Falls(self.rng.range(SITS_S.0, SITS_S.1)));
        true
    }

    /// There is something at `at`, in the animals' axes, that the group makes for by and by.
    pub fn make_for(&mut self, at: DVec3) {
        self.bound_for = flat(at);
        self.until_wander_s = WANDER_EVERY_S;
    }

    /// Whether any of a group that hunts has the breath for it.
    pub fn is_hungry(&self) -> bool {
        self.animals.iter().any(|animal| animal.spent_s <= 0.0)
    }

    /// Something frightening is at `from`, in the animals' axes: those
    /// within `within_m` metres of it flee. Returns how many are fleeing
    /// from it.
    pub fn alarm(&mut self, from: DVec3, within_m: f64) -> usize {
        let mut fled = 0;
        for animal in &mut self.animals {
            let away = animal.position - from;
            if away.length() <= within_m {
                animal.flee(away);
                fled += 1;
            }
        }
        fled
    }

    /// Moves the group for `dt` seconds in air moving with `wind`, given
    /// as metres per second east, up and south. The wind carries birds
    /// along; it does not reach dolphins.
    pub fn step(&mut self, dt: f64, wind: DVec3) {
        let dt = dt.clamp(0.0, 0.25);
        let species = self.species;
        let cruise = species.cruise_m_s();
        let (mut low, mut high) = species.height_band_m();
        let span = species.size_m().0;
        self.stirs(dt);
        let errand = self.errand.clone();
        let mut gathers = GATHER_PER_S;
        let plays = match errand {
            Errand::Feeds(_) => {
                if species.flies() {
                    (low, high) = SHOAL_BAND_M;
                }
                gathers *= SHOAL_GATHERS;
                PLAYS
            }
            Errand::Along(..) => PLAYS,
            _ => 1.0,
        };

        // The gathering point wanders over the group's range.
        self.until_wander_s -= dt;
        if self.until_wander_s <= 0.0 {
            self.until_wander_s = WANDER_EVERY_S * self.rng.range(0.6, 1.4);
            let range = species.range_m();
            let bearing = self.rng.range(0.0, std::f64::consts::TAU);
            let distance = range * self.rng.next_f64().sqrt();
            self.bound_for = DVec3::new(bearing.sin(), 0.0, -bearing.cos()) * distance;
        }
        self.strays = self
            .strays
            .and_then(|(at, left_s)| (left_s > dt).then_some((at, left_s - dt)));
        let mut pace = cruise * WANDER_SHARE * dt;
        if let Some((at, _)) = self.strays {
            self.bound_for = at;
            pace = cruise * STRAYS_SHARE * dt;
        }
        for animal in &mut self.animals {
            animal.calms_down(dt);
        }
        let to_go = self.bound_for - self.centre;
        self.centre += if to_go.length() <= pace {
            to_go
        } else {
            to_go.normalize_or(DVec3::ZERO) * pace
        };
        match &errand {
            Errand::Goes(toward) => self.heads_off(*toward),
            Errand::Feeds(at) | Errand::Along(at, _) | Errand::Circles(at) => {
                self.centre = flat(*at);
            }
            Errand::Roams | Errand::Rests(_) => {}
        }

        if species.walks() {
            self.step_on_foot(dt);
            return;
        }

        let before = self.animals.clone();
        for (index, animal) in self.animals.iter_mut().enumerate() {
            if animal.fishes_on(dt, cruise) {
                continue;
            }
            if let Errand::Rests(rest) = &errand
                && animal.rests_on(dt, index, rest, cruise, &mut self.rng)
            {
                continue;
            }
            if animal.settled {
                // It gets up in its own time.
                animal.velocity = DVec3::ZERO;
                continue;
            }
            let mut steer = DVec3::ZERO;
            let (mut middle, mut heading, mut neighbours) = (DVec3::ZERO, DVec3::ZERO, 0.0);
            for (other_index, other) in before.iter().enumerate() {
                if other_index == index {
                    continue;
                }
                let away = animal.position - other.position;
                // One right over another is as near as one beside it, or a flock would
                // gather into a column.
                let away = DVec3::new(away.x, away.y * HEIGHT_COUNTS, away.z);
                let distance = away.length();
                let too_close = span * KEEP_APART_SPANS - distance;
                if too_close > 0.0 {
                    // Two animals in one place part along a fixed line.
                    steer += flat(away).normalize_or(DVec3::X) * too_close * APART_PER_S;
                }
                if distance < NEIGHBOUR_M {
                    middle += other.position;
                    heading += other.velocity;
                    neighbours += 1.0;
                }
            }
            if neighbours > 0.0 {
                steer += (heading / neighbours - animal.velocity) * ALIGN_PER_S;
                steer += flat(middle / neighbours - animal.position) * TOGETHER_PER_S;
            }
            // Pelicans fly in a line, each behind the next that is on the wing.
            let next = before[..index].iter().rev();
            let next = next
                .filter(|_| species == Species::Pelican && !matches!(errand, Errand::Feeds(_)))
                .find(|next| next.fishing.is_none());
            if let Some(next) = next {
                let ahead = flat(next.velocity).normalize_or(DVec3::X);
                let right = DVec3::new(-ahead.z, 0.0, ahead.x);
                let (behind_m, aside_m) = (LINE_SPANS.0 * span, LINE_SPANS.1 * span);
                let place = next.position - ahead * behind_m + right * aside_m;
                steer = (place - animal.position) * LINE_PER_S
                    + (next.velocity - animal.velocity) * LINE_ALIGN_PER_S;
            } else {
                steer += flat(self.centre - animal.position) * gathers;
            }
            if let Some((at, _)) = animal.drives.filter(|_| animal.fright_s <= 0.0) {
                steer = (at - animal.position).normalize_or(DVec3::X) * (cruise * DRIVES_TURN);
            }
            if animal.fright_s > 0.0 {
                animal.fright_s -= dt;
                steer += animal.away * cruise * MOST_TURN;
                if species.swims() {
                    // Down, under whatever it is.
                    animal.phase = DIVED_PHASE;
                }
            }
            // Keep to the height band.
            if animal.position.y < low {
                steer.y += (low - animal.position.y) * BAND_PER_S;
            } else if animal.position.y > high {
                steer.y -= (animal.position.y - high) * BAND_PER_S;
            } else {
                // Level off inside the band.
                steer.y -= animal.velocity.y * 0.5;
                if species == Species::Pelican && next.is_none() {
                    // The first of the line skims the waves and climbs to look for fish by
                    // turns, and the rest go with it.
                    animal.phase = (animal.phase + dt / SKIMS_EVERY_S).fract();
                    let up = 0.5 - 0.5 * (animal.phase * std::f64::consts::TAU).cos();
                    steer.y += (low + (high - low) * up - animal.position.y) * SKIMS_PER_S;
                }
            }
            let most = cruise * MOST_TURN;
            if steer.length() > most {
                steer = steer.normalize_or(DVec3::ZERO) * most;
            }
            let was_going = animal.velocity;
            let mut velocity = animal.velocity + steer * dt;
            // An animal neither stalls nor sprints: its speed stays near
            // its cruising speed.
            let speed = velocity.length();
            let wanted = speed.clamp(cruise * 0.6, cruise * 1.3);
            velocity = if speed > 1e-9 {
                velocity * (wanted / speed)
            } else {
                DVec3::new(0.0, 0.0, -cruise)
            };
            animal.velocity = velocity;
            match &errand {
                Errand::Along(bow, goes) if animal.fright_s <= 0.0 => {
                    animal.velocity = was_going;
                    animal.rides_along(dt, index, (*bow, *goes));
                    velocity = animal.velocity;
                }
                Errand::Circles(at) if animal.fright_s <= 0.0 => {
                    animal.velocity = was_going;
                    animal.goes_round(dt, index, *at, species);
                    velocity = animal.velocity;
                }
                _ => {}
            }
            let carried = if species.swims() {
                DVec3::ZERO
            } else {
                flat(wind)
            };
            animal.position += (velocity + carried) * dt;
            if species.swims() {
                // They roll up to breathe and back down.
                let (every_s, surfacing_m) = species.surfacing();
                let how = species.leaps();
                if let (Some(leap), Some(how)) = (animal.leap, how) {
                    let level = flat(animal.velocity).normalize_or(DVec3::X);
                    let goes_m_s = flat(velocity).length().max(cruise);
                    animal.position += level * ((how.along_m_s - goes_m_s).max(0.0) * dt);
                    animal.velocity.y = 0.0;
                    animal.leaps_on(dt, leap, &how);
                    continue;
                }
                let depth = animal.position.y.clamp(low, high);
                let was_m = before.get(index).map_or(depth, |was| was.position.y);
                animal.phase += dt / every_s;
                if animal.phase >= 1.0 {
                    animal.phase = animal.phase.fract();
                    // It comes up again, and may do so in a leap.
                    animal.leapt = how.filter(|_| animal.fright_s <= 0.0).is_some_and(|how| {
                        let from_m = was_m.min(high);
                        let rises_m = how.peak_m - from_m;
                        let often = (how.chance * plays).min(how.again);
                        let is_leap =
                            (self.rng).chance(if animal.leapt { how.again } else { often });
                        animal.leap = is_leap.then_some(Leap {
                            been_s: 0.0,
                            takes_s: 2.0 * (2.0 * rises_m / GRAVITY_M_S2).sqrt(),
                            from_m,
                        });
                        is_leap
                    });
                    if animal.leapt {
                        continue;
                    }
                }
                let up = (animal.phase * std::f64::consts::TAU)
                    .sin()
                    .max(0.0)
                    .powi(3);
                animal.position.y = depth + (surfacing_m - depth) * up;
                animal.velocity.y = 0.0;
                if dt > 0.0 {
                    let climbs = (animal.position.y - was_m) / dt;
                    animal.tilt_rad = climbs
                        .atan2(flat(velocity).length().max(cruise))
                        .clamp(-STEEPEST_RAD, STEEPEST_RAD);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fly(species: Species, seed: u64, seconds: f64, wind: DVec3) -> Group {
        let mut group = Group::new(species, seed);
        for _ in 0..(seconds * 60.0) as u32 {
            group.step(1.0 / 60.0, wind);
        }
        group
    }

    #[test]
    fn the_same_seed_gives_the_same_flock() {
        let a = fly(Species::Gull, 5, 30.0, DVec3::ZERO);
        let b = fly(Species::Gull, 5, 30.0, DVec3::ZERO);
        let c = fly(Species::Gull, 6, 30.0, DVec3::ZERO);
        assert_eq!(a, b);
        assert_ne!(a.animals, c.animals);
    }

    #[test]
    fn whales_and_dolphins_leap_now_and_then_and_sharks_never_do() {
        for (species, over_m) in [
            (Species::GrayWhale, Some(2.0)),
            (Species::Dolphin, Some(1.5)),
            (Species::WhiteShark, None),
        ] {
            // Under way: at first each is put somewhere in its rhythm.
            let mut group = fly(species, 3, 1.0, DVec3::ZERO);
            let (mut leaps, mut highest, mut quickest) = (0, f64::MIN, 0.0_f64);
            let mut before = group.animals.clone();
            for _ in 0..(1_800 * 30) {
                group.step(1.0 / 30.0, DVec3::ZERO);
                for (now, was) in group.animals.iter().zip(&before) {
                    leaps += u32::from(now.is_leaping() && !was.is_leaping());
                    highest = highest.max(now.position.y);
                    quickest = quickest.max((now.position.y - was.position.y).abs() * 30.0);
                }
                before.clone_from(&group.animals);
            }
            assert_eq!(
                leaps > 0,
                over_m.is_some(),
                "{species:?} leapt {leaps} times"
            );
            assert!(leaps < 200, "{species:?} leapt {leaps} times");
            if let Some(over_m) = over_m {
                assert!(highest > over_m, "{species:?} came {highest} m up");
            }
            assert!(quickest < 14.0, "{species:?} went up at {quickest} m/s");
        }
    }

    #[test]
    fn a_flock_stays_together_in_its_band_without_colliding() {
        for species in [Species::Gull, Species::Pelican, Species::Crow] {
            let mut group = Group::new(species, 11);
            let (low, high) = species.height_band_m();
            let (few, many) = species.group_size();
            assert!((few..=many).contains(&(group.animals.len() as u32)));
            let mut nearest = f64::MAX;
            for frame in 0..(120 * 60) {
                group.step(1.0 / 60.0, DVec3::ZERO);
                if frame < 5 * 60 {
                    continue;
                }
                for (i, a) in group.animals.iter().enumerate() {
                    assert!(
                        a.position.y > low - 3.0 && a.position.y < high + 3.0,
                        "{species:?} at height {}",
                        a.position.y
                    );
                    let speed = a.velocity.length();
                    assert!(
                        speed > species.cruise_m_s() * 0.55 && speed < species.cruise_m_s() * 1.35
                    );
                    for b in group.animals.iter().skip(i + 1) {
                        nearest = nearest.min(a.position.distance(b.position));
                    }
                }
            }
            let far = group
                .animals
                .iter()
                .map(|a| flat(a.position - group.centre()).length())
                .fold(0.0, f64::max);
            assert!(far < 150.0, "{species:?} strayed {far} m from the group");
            assert!(
                group.centre().length() <= species.range_m() + 1.0,
                "{species:?} left its range"
            );
            if group.animals.len() > 1 {
                assert!(nearest > 0.2, "{species:?} came within {nearest} m");
            }
        }
    }

    #[test]
    fn wind_carries_a_flock_downwind() {
        let still = fly(Species::Gull, 3, 20.0, DVec3::ZERO);
        let blown = fly(Species::Gull, 3, 20.0, DVec3::new(8.0, 0.0, 0.0));
        let east = |group: &Group| {
            group.animals.iter().map(|a| a.position.x).sum::<f64>() / group.animals.len() as f64
        };
        assert!(east(&blown) > east(&still) + 20.0);
    }

    #[test]
    fn dolphins_stay_in_the_water_and_come_up_to_breathe() {
        let mut pod = Group::new(Species::Dolphin, 4);
        let (mut highest, mut lowest) = (f64::MIN, f64::MAX);
        for _ in 0..(60 * 60) {
            pod.step(1.0 / 60.0, DVec3::new(15.0, 0.0, 0.0));
            for animal in &pod.animals {
                if animal.is_leaping() {
                    assert!(animal.position.y < 2.0, "{animal:?}");
                } else {
                    highest = highest.max(animal.position.y);
                }
                lowest = lowest.min(animal.position.y);
            }
        }
        assert!(highest > 0.1 && highest < 0.6, "highest {highest}");
        assert!(lowest > -3.5 && lowest < -0.5, "lowest {lowest}");
        // The wind did not carry them off.
        let far = pod
            .animals
            .iter()
            .map(|a| flat(a.position).length())
            .fold(0.0, f64::max);
        assert!(far < 300.0, "the pod drifted {far} m");
    }

    #[test]
    fn headings_follow_the_velocity() {
        let animal = Animal {
            position: DVec3::ZERO,
            velocity: DVec3::new(5.0, 5.0, 0.0),
            ..Group::new(Species::Gull, 1).animals[0]
        };
        assert!((animal.heading_rad() - std::f64::consts::FRAC_PI_2).abs() < 1e-9);
        assert!((animal.pitch_rad() - std::f64::consts::FRAC_PI_4).abs() < 1e-9);
    }
    #[test]
    fn a_pelican_falls_on_a_fish_sits_on_the_water_and_flies_on() {
        let mut line = fly(Species::Pelican, 3, 5.0, DVec3::ZERO);
        let which = 0;
        line.animals[which].position.y = 9.0;
        let dt = 1.0 / 60.0;
        let sees = (0..100_000).any(|_| line.sees_a_fish(which, dt));
        assert!(sees && line.animals[which].is_plunging());
        let (mut fell_s, mut sat_s, mut fastest) = (0.0, 0.0, 0.0_f64);
        for _ in 0..(20.0 / dt) as u32 {
            line.step(dt, DVec3::ZERO);
            let bird = &line.animals[which];
            assert!(bird.position.y >= 0.0);
            if bird.is_plunging() {
                fell_s += dt;
                fastest = fastest.max(-bird.velocity.y);
                assert!(fell_s < 0.2 || bird.pitch_rad() < -0.3);
            } else if bird.is_afloat() {
                sat_s += dt;
                assert_eq!((bird.velocity, bird.pitch_rad()), (DVec3::ZERO, 0.0));
            }
        }
        assert!((1.2..1.6).contains(&fell_s), "it fell for {fell_s} s");
        assert!(fastest > 11.0 && (2.9..7.1).contains(&sat_s), "{sat_s}");
        assert!(line.animals[which].position.y > 1.0, "it is on the wing");
        // No other bird does that, nor one that is low already.
        let mut gulls = fly(Species::Gull, 3, 5.0, DVec3::ZERO);
        assert!(!(0..50_000).any(|_| gulls.sees_a_fish(0, dt)));
    }
    #[test]
    fn a_flock_does_not_gather_into_a_column_and_pelicans_fly_in_a_line() {
        for (species, seed) in [
            (Species::Gull, 5),
            (Species::Crow, 2),
            (Species::Parakeet, 3),
        ] {
            let flock = fly(species, seed, 240.0, DVec3::ZERO);
            for (index, animal) in flock.animals.iter().enumerate() {
                let others = flock.animals.iter().skip(index + 1);
                let away_m = others
                    .map(|other| flat(animal.position - other.position).length())
                    .fold(f64::MAX, f64::min);
                assert!(away_m > species.size_m().0 * 0.4, "{species:?} {away_m}");
            }
        }
        let span = Species::Pelican.size_m().0;
        let line = fly(Species::Pelican, 3, 60.0, DVec3::ZERO);
        for pair in line.animals.windows(2) {
            let apart_m = flat(pair[0].position - pair[1].position).length();
            assert!((1.0..4.0).contains(&(apart_m / span)), "{apart_m} m");
        }
    }
}
