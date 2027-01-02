//! What the animals are sent to do: to rest on the sand, to feed over a shoal of fish, to come
//! to somebody who eats, to go along with a boat or look at whoever swims, and to go off when
//! their time is over.

use super::{GroupUnit, Haunt, Wildlife};
use crate::play::GroundTiles;
use crate::play::server::PlayServer;
use crate::play::server::craft::Craft;
use crate::play::server::trams::moved;
use ow_character::Mode;
use ow_geo::Geodetic;
use ow_math::{DVec3, SeededRng};
use ow_port_physics::PhysicsPort;
use ow_weather::Weather;
use ow_wildlife::{Errand, Rest, SHOAL_DEPTH_M, Shoal, Species, shoals_near};
use std::f64::consts::TAU;

/// A flock rests and flies by turns so long together, in seconds, and the share of that it
/// rests in fair weather, and while the tide is out and there is something to pick up.
const BOUT_S: f64 = 260.0;
const RESTS_SHARE: f64 = 0.4;
const FEEDS_SHARE: f64 = 0.65;
/// The rain, in millimetres an hour, and the wind, in metres per second, from which on a flock
/// sits it out on the sand.
const SITS_OUT_MM_H: f64 = 0.8;
const SITS_OUT_M_S: f64 = 11.0;
/// How far from its ground a flock comes down, how far from everybody, and how often a place is
/// looked for each time, in metres.
const RESTS_WITHIN_M: f64 = 420.0;
const RESTS_FROM_PEOPLE_M: f64 = 15.0;
const PLACES_TRIED: usize = 9;
/// Between which heights over the sea they rest, and feed, in metres, and how much the ground
/// may rise or fall in so many metres there.
const RESTS_OVER_SEA_M: (f64, f64) = (0.6, 4.2);
const FEEDS_OVER_SEA_M: (f64, f64) = (0.3, 1.0);
const LEVEL_WITHIN_M: (f64, f64) = (0.9, 4.0);
/// How far apart they stand, in metres.
const STANDS_APART_M: f64 = 1.15;
/// How long a flock that was frightened stays up, in seconds.
const STAYS_UP_S: (f64, f64) = (18.0, 40.0);
/// How near those that stand let somebody on foot come, in metres, at a walk and at a run;
/// while there is something to eat; and how fast is a run, in metres per second.
const MINDS_M: (f64, f64) = (5.0, 9.0);
const MINDS_WITH_FOOD_M: (f64, f64) = (1.3, 4.0);
const RUNS_M_S: f64 = 3.0;
/// From how far off they come to somebody who eats, how long they wait for more, in seconds,
/// and between which distances from there they stand, in metres.
const SMELLS_FOOD_M: f64 = 320.0;
const BEGS_S: f64 = 50.0;
const BEGS_M: (f64, f64) = (2.4, 5.2);
/// How far over the ground what they stand on is looked for, in metres.
const DECK_UNDER_M: f64 = 14.0;
/// How far off a shoal is seen from the air and noticed in the water, in metres.
const SEES_SHOAL_M: f64 = 500.0;
const HEARS_SHOAL_M: f64 = 420.0;
/// A shoal that is so much of itself draws them.
const SHOAL_FROM: f64 = 0.25;
/// How near a player a shoal must be for birds to come to it that were nowhere near, in metres,
/// and which of the places of a cell are theirs: none that other animals have.
const COMES_TO_SHOAL_M: f64 = 420.0;
const SHOAL_PLACE: u8 = 60;
/// How near a bow dolphins must be to come to it, at which speeds of the boat, in metres per
/// second, how long they stay with it and how long they have then had enough, in seconds.
const BOW_WITHIN_M: f64 = 150.0;
const BOW_SPEEDS_M_S: (f64, f64) = (3.0, 15.0);
const BOW_S: f64 = 80.0;
const BOW_ENOUGH_S: f64 = 110.0;
/// The same for those that look at whoever swims.
const LOOKS_WITHIN_M: f64 = 55.0;
const LOOKS_S: f64 = 35.0;
const LOOKS_ENOUGH_S: f64 = 70.0;
/// How long after it has set off a group is taken away at the latest, in seconds, and how far
/// from everybody it is before that, in metres: a bird, one on foot and one that has dived.
const GONE_AFTER_S: f64 = 55.0;
const GONE_AT_M: (f64, f64) = (330.0, 130.0);
const DIVES_FOR_S: f64 = 14.0;
/// From how far off a group comes whose time has come, in metres: birds and those on foot. Any
/// farther off it is simply there.
const COMES_FROM_M: (f64, f64) = (230.0, 45.0);
const COMES_BELOW_M: f64 = 260.0;

/// What a group has on its mind.
#[derive(Debug, Clone, Default)]
pub(super) struct Mood {
    /// Until when a flock that was frightened stays up, in seconds.
    up_until_s: f64,
    /// Where it rests, and until when, in seconds.
    rest: Option<(Rest, f64)>,
    /// Since when it has gone along with something or looked at it, in seconds, and until
    /// when it has had enough of that.
    with_since_s: Option<f64>,
    enough_until_s: f64,
    /// Whether it came because of something to eat, which it has less fear for.
    begs: bool,
    /// By when it is taken away, in seconds, once it has set off for good.
    gone_by_s: f64,
}

/// Somebody who may frighten animals or whom they come to.
#[derive(Debug, Clone, Copy)]
pub(super) struct Somebody {
    pub(super) at: DVec3,
    pub(super) on_foot: bool,
    /// How much of the usual distance animals run at, for one who keeps low.
    pub(super) shy: f64,
    /// Whether they have something in their pockets that a cat likes.
    pub(super) treats: bool,
    pub(super) speed_m_s: f64,
    swims: bool,
}

/// A bow to ride at: where it is and how it moves over the ground, in the world.
#[derive(Debug, Clone, Copy)]
pub(super) struct Bow {
    at: DVec3,
    velocity: DVec3,
}

/// How near somebody may come to a flock that stands before it gets up, in metres.
pub(super) fn minds_m(who: &Somebody, begs: bool) -> f64 {
    let (walks_m, runs_m) = if begs { MINDS_WITH_FOOD_M } else { MINDS_M };
    let near_m = if who.speed_m_s >= RUNS_M_S {
        runs_m
    } else {
        walks_m
    };
    near_m * who.shy
}

/// Spots round the middle of a flock, as far out as `from_m` to begin with.
fn spots_round(count: usize, from_m: f64, turned: f64) -> impl Iterator<Item = (f64, f64)> {
    (0..count).map(move |which| {
        // As the seeds of a sunflower lie.
        let turn = turned + which as f64 * 2.399_963;
        let out_m =
            (from_m * from_m + STANDS_APART_M * STANDS_APART_M * (which as f64 + 0.4)).sqrt();
        (turn.sin() * out_m, turn.cos() * out_m)
    })
}

impl GroupUnit {
    /// Something has frightened it: it stays up for a while.
    pub(super) fn stays_up(&mut self, seconds: f64) {
        let own = SeededRng::new(self.cell.0 as u64 ^ seconds.to_bits()).next_f64();
        self.mood.up_until_s = seconds + STAYS_UP_S.0 + (STAYS_UP_S.1 - STAYS_UP_S.0) * own;
        self.mood.rest = None;
        self.mood.begs = false;
        if matches!(self.group.errand(), Errand::Rests(_)) {
            self.group.send(Errand::Roams);
        }
    }

    /// Whether its birds wait for something to eat.
    pub(super) fn begs(&self) -> bool {
        self.mood.begs
    }

    /// Whether it came only for a shoal.
    pub(super) fn is_for_a_shoal(&self) -> bool {
        self.cell.2 >= SHOAL_PLACE
    }

    /// Sends it off for good, away from whoever is nearest. Returns whether it is gone.
    pub(super) fn goes_off(&mut self, players: &[Geodetic], seconds: f64) -> bool {
        let middle = self.frame.to_world(self.group.centre());
        let nearest = players
            .iter()
            .map(|player| player.to_ecef())
            .min_by(|a, b| a.distance(middle).total_cmp(&b.distance(middle)));
        let Some(nearest) = nearest else {
            return true;
        };
        if !self.group.is_going() {
            let away = self.frame.direction_to_local(middle - nearest);
            self.group.send(Errand::Goes(away));
            let for_s = if self.group.species.swims() {
                DIVES_FOR_S
            } else {
                GONE_AFTER_S
            };
            self.mood.gone_by_s = seconds + for_s;
            return false;
        }
        let gone_m = if self.group.species.walks() {
            GONE_AT_M.1
        } else {
            GONE_AT_M.0
        };
        let is_far = self.beasts.iter().all(|beast| {
            let at = beast.place.to_ecef();
            (players.iter()).all(|player| player.to_ecef().distance(at) > gone_m)
        });
        is_far || seconds >= self.mood.gone_by_s
    }

    /// Has it come from afar to its ground, if somebody would see it appear there.
    pub(super) fn comes_from_afar(&mut self, players: &[Geodetic]) {
        let species = self.group.species;
        let home = self.frame.origin;
        let nearest = players
            .iter()
            .map(|player| player.to_ecef())
            .min_by(|a, b| a.distance(home).total_cmp(&b.distance(home)));
        let Some(nearest) = nearest.filter(|at| at.distance(home) < COMES_BELOW_M) else {
            return;
        };
        let from_m = match species {
            _ if species.swims() || species.is_underfoot() => return,
            _ if species.walks() => COMES_FROM_M.1,
            _ => COMES_FROM_M.0,
        };
        let away = self.frame.direction_to_local(home - nearest);
        let away = DVec3::new(away.x, 0.0, away.z).normalize_or(DVec3::X);
        self.group.comes_from(away * from_m);
    }
}

/// The ground of a beach as birds look at it.
struct Sands<'a> {
    ground: &'a GroundTiles,
    physics: &'a dyn PhysicsPort,
    sea_m: f64,
}

impl Sands<'_> {
    /// The height of the ground or of the sea at a place, and how much higher is what can be
    /// stood on there, in metres, if there is anything but water.
    fn stands(&self, place: Geodetic) -> Option<(f64, f64)> {
        let ground_m = self
            .ground
            .height_m(place.latitude_rad, place.longitude_rad)?;
        let surface_m = ground_m.max(self.sea_m);
        let over = Geodetic {
            height_m: surface_m + DECK_UNDER_M,
            ..place
        };
        let down = (ow_geo::LocalFrame::at(place).up * -1.0).as_vec3();
        let hit = self
            .physics
            .raycast(over.to_ecef(), down, DECK_UNDER_M, None);
        let deck_m = hit.map_or(0.0, |hit| DECK_UNDER_M - hit.distance_m);
        // What is a hand's breadth over the ground is the ground itself.
        let deck_m = if deck_m > 0.15 { deck_m } else { 0.0 };
        (deck_m > 0.0 || ground_m > self.sea_m).then_some((surface_m, deck_m))
    }

    /// Whether a flock can stand on the sand at a place so high over the sea.
    fn is_good(&self, place: Geodetic, (low_m, high_m): (f64, f64)) -> bool {
        let Some((surface_m, deck_m)) = self.stands(place) else {
            return false;
        };
        let is_high = (low_m..high_m).contains(&(surface_m - self.sea_m));
        let (rise_m, in_m) = LEVEL_WITHIN_M;
        is_high
            && deck_m <= 0.0
            && (0..4).all(|way| {
                let beside = moved(place, f64::from(way) * TAU / 4.0, in_m, 0.0);
                let height_m = self
                    .ground
                    .height_m(beside.latitude_rad, beside.longitude_rad);
                height_m.is_some_and(|height_m| (height_m - surface_m).abs() < rise_m)
            })
    }
}

/// Whether the weather is such that a flock stays on the sand.
fn is_to_sit_out(weather: &Weather) -> bool {
    weather.rain_mm_h >= SITS_OUT_MM_H || weather.wind_speed_m_s() >= SITS_OUT_M_S
}

/// Whether a flock rests now, and whether it feeds on the wet sand as it does, by its own turns.
fn rests_now(cell: Haunt, seconds: f64, weather: &Weather, is_low_tide: bool) -> Option<bool> {
    if is_to_sit_out(weather) {
        return Some(false);
    }
    let own = SeededRng::new(cell.0 as u64).fork(cell.1 as u64).next_f64();
    let share = if is_low_tide {
        FEEDS_SHARE
    } else {
        RESTS_SHARE
    };
    ((seconds / BOUT_S + own).fract() < share).then_some(is_low_tide)
}

impl Wildlife {
    /// Somebody eats out of doors at a place.
    pub(in crate::play::server) fn smells_food(&mut self, at: DVec3, seconds: f64) {
        self.food.retain(|(_, until_s)| *until_s > seconds);
        self.food.push((at, seconds + BEGS_S));
    }
}

impl PlayServer {
    /// Everybody in the world as the animals see them.
    pub(super) fn somebodies(&self) -> Vec<Somebody> {
        let crouched_share = self.wildlife.rules.crouched_share.clamp(0.0, 1.0);
        let all = self.players.values();
        all.map(|player| Somebody {
            at: player.place.to_ecef(),
            on_foot: player.driving.is_none() && player.riding.is_none(),
            shy: if player.character.is_crouched() {
                crouched_share
            } else {
                1.0
            },
            treats: self.smells_of_treats(player),
            speed_m_s: player.character.velocity.length(),
            swims: player.character.mode == Mode::Swimming,
        })
        .collect()
    }

    /// The bows of the boats that players drive.
    pub(super) fn bows(&self) -> Vec<Bow> {
        let boats = self.crafts.iter().filter(|unit| unit.rider.is_some());
        boats
            .filter_map(|unit| {
                let ahead_m = match &unit.craft {
                    Craft::Boat(_) => 3.6,
                    Craft::Dinghy(_) | Craft::JetSki(_) => 2.4,
                    _ => return None,
                };
                let velocity = unit.craft.velocity();
                let speed_m_s = velocity.x.hypot(velocity.z);
                if !(BOW_SPEEDS_M_S.0..BOW_SPEEDS_M_S.1).contains(&speed_m_s) {
                    return None;
                }
                let heading_rad = velocity.x.atan2(-velocity.z);
                let bow = moved(unit.place, heading_rad, ahead_m, 0.0);
                let frame = ow_geo::LocalFrame::at(unit.place);
                Some(Bow {
                    at: bow.to_ecef(),
                    velocity: frame.direction_to_world(velocity),
                })
            })
            .collect()
    }

    /// The shoals of fish round the players where the sea is deep enough.
    pub(super) fn shoals(&self, players: &[Geodetic], seconds: f64) -> Vec<(Shoal, DVec3)> {
        let sea_m = self.config.ocean.level_m();
        let mut found: Vec<(Shoal, DVec3)> = Vec::new();
        for player in players {
            let here = (player.latitude_rad, player.longitude_rad);
            for shoal in shoals_near(here, SEES_SHOAL_M, seconds) {
                let (latitude, longitude) = shoal.at;
                let is_known = found.iter().any(|(known, _)| known.seed == shoal.seed);
                let ground_m = self.ground.height_m(latitude, longitude);
                let is_deep = ground_m.is_some_and(|ground| ground < sea_m - SHOAL_DEPTH_M);
                if !is_known && is_deep {
                    let at = Geodetic::new(latitude, longitude, sea_m).to_ecef();
                    found.push((shoal, at));
                }
            }
        }
        found
    }

    /// The species that come to a shoal near a player that none of them is at, each with the
    /// cell it is to have and the place it gathers at.
    pub(super) fn called_to_shoals(
        &self,
        shoals: &[(Shoal, DVec3)],
        players: &[Geodetic],
    ) -> Vec<(Species, Haunt, Geodetic)> {
        let mut called = Vec::new();
        for (shoal, at) in shoals {
            let is_near = players
                .iter()
                .any(|player| player.to_ecef().distance(*at) < COMES_TO_SHOAL_M);
            // Late in its life nobody new comes any more.
            if !is_near || shoal.share < SHOAL_FROM || shoal.left_s < 45.0 {
                continue;
            }
            for (index, species) in (0_u8..).zip([Species::Gull, Species::Pelican]) {
                let feeds = self.wildlife.groups.iter().any(|unit| {
                    let is_at_it = matches!(unit.group.errand(), Errand::Feeds(place)
                        if unit.frame.to_world(*place).distance(*at) < SHOAL_DEPTH_M * 12.0);
                    unit.group.species == species && is_at_it
                });
                let cell = (
                    (shoal.seed & 0xffff_ffff) as i64,
                    (shoal.seed >> 32) as i64,
                    SHOAL_PLACE + index,
                );
                if !feeds && !self.wildlife.groups.iter().any(|unit| unit.cell == cell) {
                    let (latitude, longitude) = shoal.at;
                    called.push((species, cell, Geodetic::new(latitude, longitude, 0.0)));
                }
            }
        }
        called
    }

    /// Gives each group something to be about, once a second or so.
    pub(super) fn send_on_errands(
        &mut self,
        seconds: f64,
        shoals: &[(Shoal, DVec3)],
        physics: &dyn PhysicsPort,
    ) {
        let sea_m = self.config.ocean.level_m();
        let is_low_tide = sea_m < self.swell.tide.rules.mean_m;
        let skies = self.skies();
        let people = self.somebodies();
        let sands = Sands {
            ground: &self.ground,
            physics,
            sea_m,
        };
        let food = &self.wildlife.food;
        for unit in &mut self.wildlife.groups {
            let species = unit.group.species;
            if unit.group.is_going() {
                continue;
            }
            let middle = unit.frame.to_world(unit.group.centre());
            let is_busy = unit.mood.with_since_s.is_some();
            let weather = skies.at(unit.frame.origin);
            let sits_out = species.settles() && !unit.is_for_a_shoal() && is_to_sit_out(weather);
            let within_m = if species.swims() {
                HEARS_SHOAL_M
            } else {
                SEES_SHOAL_M
            };
            let shoal = shoals
                .iter()
                .filter(|_| species.follows_shoals() && !is_busy && !sits_out)
                .filter(|(shoal, at)| shoal.share > SHOAL_FROM && at.distance(middle) < within_m)
                .min_by(|a, b| a.1.distance(middle).total_cmp(&b.1.distance(middle)));
            if let Some((_, at)) = shoal {
                let at = unit.frame.to_local(*at);
                unit.mood.rest = None;
                unit.mood.begs = false;
                unit.group.send(Errand::Feeds(DVec3::new(at.x, 0.0, at.z)));
                continue;
            }
            if matches!(unit.group.errand(), Errand::Feeds(_)) {
                unit.group.send(Errand::Roams);
            }
            if !species.settles() {
                continue;
            }
            let meal = food
                .iter()
                .filter(|(at, until_s)| *until_s > seconds && at.distance(middle) < SMELLS_FOOD_M)
                .min_by(|a, b| a.0.distance(middle).total_cmp(&b.0.distance(middle)));
            let count = unit.group.animals.len();
            let frame = unit.frame;
            let home = Geodetic::from_ecef(frame.origin);
            let spots_at = |place: Geodetic, from_m: f64, turned: f64| -> Vec<DVec3> {
                let middle = frame.to_local(place.to_ecef());
                spots_round(count, from_m, turned)
                    .filter_map(|(east, south)| {
                        let at = DVec3::new(middle.x + east, 0.0, middle.z + south);
                        let there = Geodetic::from_ecef(frame.to_world(at));
                        let (_, deck_m) = sands.stands(there)?;
                        Some(DVec3::new(at.x, deck_m, at.z))
                    })
                    .collect()
            };
            if let Some((at, until_s)) = meal.filter(|_| seconds >= unit.mood.up_until_s) {
                if !unit.mood.begs {
                    let place = Geodetic::from_ecef(*at);
                    let turned = (seconds * 0.7).rem_euclid(TAU);
                    let spots = spots_at(place, BEGS_M.0, turned);
                    if spots.len() * 2 >= count {
                        let rest = Rest {
                            spots,
                            facing_rad: 0.0,
                            feeds: true,
                        };
                        unit.mood.rest = Some((rest.clone(), *until_s));
                        unit.mood.begs = true;
                        unit.group.send(Errand::Rests(rest));
                    }
                }
                if unit.mood.begs {
                    continue;
                }
            }
            let wants = rests_now(unit.cell, seconds, weather, is_low_tide)
                .filter(|_| seconds >= unit.mood.up_until_s && !unit.is_for_a_shoal());
            let goes_on = unit
                .mood
                .rest
                .as_ref()
                .is_some_and(|(rest, until_s)| *until_s > seconds && wants == Some(rest.feeds));
            unit.mood.begs = false;
            if goes_on {
                continue;
            }
            unit.mood.rest = None;
            let Some(feeds) = wants else {
                unit.group.send(Errand::Roams);
                continue;
            };
            let over_sea_m = if feeds {
                FEEDS_OVER_SEA_M
            } else {
                RESTS_OVER_SEA_M
            };
            let mut rng = SeededRng::new(unit.cell.1 as u64).fork((seconds / 2.0) as u64);
            let found = (0..PLACES_TRIED).find_map(|_| {
                let around = rng.range(0.0, TAU);
                let place = moved(home, around, rng.range(0.0, RESTS_WITHIN_M), 0.0);
                let at = place.to_ecef();
                let is_quiet = (people.iter()).all(|who| who.at.distance(at) > RESTS_FROM_PEOPLE_M);
                (is_quiet && sands.is_good(place, over_sea_m)).then_some(place)
            });
            let Some(place) = found else {
                // There is no such place, or not just now.
                unit.group.send(Errand::Roams);
                continue;
            };
            let rest = Rest {
                spots: spots_at(place, 0.0, rng.range(0.0, TAU)),
                facing_rad: weather.wind_from_rad(),
                feeds,
            };
            unit.mood.rest = Some((rest.clone(), seconds + BOUT_S));
            unit.group.send(Errand::Rests(rest));
        }
    }
}

impl GroupUnit {
    /// Keeps those that swim beside a bow, or round somebody in the water. Returns what there
    /// is to write to the log when that begins.
    pub(super) fn keeps_company(
        &mut self,
        bows: &[Bow],
        people: &[Somebody],
        seconds: f64,
    ) -> Option<&'static str> {
        let species = self.group.species;
        let (rides, looks) = (species.rides_bows(), species.is_curious());
        if (!rides && !looks) || self.group.is_going() {
            return None;
        }
        let (for_s, enough_s) = if rides {
            (BOW_S, BOW_ENOUGH_S)
        } else {
            (LOOKS_S, LOOKS_ENOUGH_S)
        };
        let count = self.group.animals.len().max(1) as f64;
        let all = self.group.animals.iter();
        let middle = all.fold(DVec3::ZERO, |sum, animal| sum + animal.position) * (1.0 / count);
        let middle = self.frame.to_world(DVec3::new(middle.x, 0.0, middle.z));
        let has_time = seconds >= self.mood.enough_until_s
            && (self.mood.with_since_s).is_none_or(|since_s| seconds - since_s < for_s);
        let errand = if !has_time {
            None
        } else if rides {
            bows.iter()
                .filter(|bow| bow.at.distance(middle) < BOW_WITHIN_M)
                .min_by(|a, b| a.at.distance(middle).total_cmp(&b.at.distance(middle)))
                .map(|bow| {
                    let velocity = self.frame.direction_to_local(bow.velocity);
                    Errand::Along(self.frame.to_local(bow.at), velocity)
                })
        } else {
            people
                .iter()
                .filter(|who| who.swims && who.on_foot)
                .filter(|who| who.at.distance(middle) < LOOKS_WITHIN_M)
                .min_by(|a, b| a.at.distance(middle).total_cmp(&b.at.distance(middle)))
                .map(|who| Errand::Circles(self.frame.to_local(who.at)))
        };
        let Some(errand) = errand else {
            if self.mood.with_since_s.take().is_some() {
                self.mood.enough_until_s = seconds + enough_s;
                self.group.send(Errand::Roams);
            }
            return None;
        };
        self.group.send(errand);
        if self.mood.with_since_s.is_some() {
            return None;
        }
        self.mood.with_since_s = Some(seconds);
        Some(if rides {
            "dolphins ride at the bow of a player's boat"
        } else {
            "a seal or a sea lion comes to look at a player who swims"
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_flock_rests_by_turns_and_sits_out_rain_and_gales() {
        let fair = Weather::fair();
        let share = |weather: &Weather, is_low_tide: bool| {
            let rests = (0..2_600)
                .filter(|second| {
                    rests_now((4, 9, 0), f64::from(*second), weather, is_low_tide).is_some()
                })
                .count();
            rests as f64 / 2_600.0
        };
        assert!((share(&fair, false) - RESTS_SHARE).abs() < 0.02);
        assert!((share(&fair, true) - FEEDS_SHARE).abs() < 0.02);
        let rain = Weather {
            rain_mm_h: 3.0,
            ..fair
        };
        assert_eq!(share(&rain, false), 1.0);
        assert_eq!(rests_now((4, 9, 0), 7.0, &rain, true), Some(false));
        let gale = Weather {
            wind_east_m_s: 13.0,
            ..fair
        };
        assert_eq!(share(&gale, false), 1.0);
    }

    #[test]
    fn those_that_stand_together_have_room() {
        let spots: Vec<(f64, f64)> = spots_round(12, BEGS_M.0, 0.3).collect();
        for (index, a) in spots.iter().enumerate() {
            let out_m = a.0.hypot(a.1);
            assert!((BEGS_M.0..BEGS_M.1).contains(&out_m), "{out_m}");
            for b in &spots[index + 1..] {
                assert!((a.0 - b.0).hypot(a.1 - b.1) > 0.8);
            }
        }
    }
}
