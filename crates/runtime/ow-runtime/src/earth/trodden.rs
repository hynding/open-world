//! Grass that has been walked, ridden or driven over, and stands up again only slowly.
//!
//! Each patch of the ground ([`PATCH_LEVEL`]) that anybody near the camera has been on keeps
//! how far the grass is pressed down in each of its small squares, and which way. A single
//! pass is gone within the half hour; a way that many have gone stays for an hour and more.
//! It is remembered while the patch is out of sight. Nothing but how the grass is drawn goes by
//! it, so every player's client keeps its own.

use ow_built::GeoPoint;
use ow_geo::{Geodetic, MEAN_RADIUS_M, TileId};
use ow_math::{DVec3, Vec3};
use ow_session::{Appearance, NetId, Snapshot, StandIn};
use std::collections::BTreeMap;

/// The level of the tiles that are patches: about 9.5 m from south to north.
pub(crate) const PATCH_LEVEL: u8 = 21;
/// How many squares a patch has along each side: each about 0.3 m wide.
const SIDE: usize = 32;
/// How many patches are remembered: those nobody has been on for longest are forgotten first.
const MOST_PATCHES: usize = 320;
/// Whoever is farther than this from the eye leaves nothing that is seen, in metres.
const WITHIN_M: f64 = 45.0;
/// How far somebody goes from one print to the next, at least, in metres, and how far they
/// have been put somewhere else and have not gone.
const STEP_M: f64 = 0.2;
const PUT_ELSEWHERE_M: f64 = 8.0;
/// How near the ground the middle of somebody has to be over what half their height is, in
/// metres.
const TOUCHES_WITHIN_M: f64 = 0.7;
/// How often the grass stands up a little, in seconds, by how much in a minute while it is
/// hardly pressed, as a share of all the way, and how much slower where it lies flat.
const RISES_EVERY_S: f64 = 15.0;
const RISES_A_MINUTE: f32 = 0.035;
const SLOWER_WHEN_FLAT: f32 = 0.75;
/// Less than this is nothing.
const LEAST: f32 = 0.04;
/// How far beside the middle of a vehicle its wheels are, and how wide a wheel presses, as
/// shares of its width, and at least, in metres.
const WHEELS_ASIDE: f64 = 0.4;
const WHEEL_SHARE: f64 = 0.1;
const WHEEL_LEAST_M: f64 = 0.16;
/// How much of the way a wheel, a hoof, a foot and a paw press the grass down in one pass.
const WHEEL_PRESSES: f32 = 0.85;
const HOOF_PRESSES: f32 = 0.6;
const FOOT_PRESSES: f32 = 0.5;
const PAW_PRESSES: f32 = 0.22;

/// How the grass stands somewhere.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct Pressed {
    /// How far it lies down, 0 to 1.
    pub(crate) down: f32,
    /// The compass direction it lies in, in radians.
    pub(crate) way_rad: f64,
}

/// What somebody is to the grass they go over.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Tread {
    /// How far to each side of the middle it presses, or 0 for one track in the middle, and how
    /// wide that is from its own middle, in metres.
    aside_m: f64,
    half_m: f64,
    presses: f32,
}

/// One patch.
struct Patch {
    /// How far down the grass is in each square, 0 to 1, and which way it lies.
    squares: Vec<Pressed>,
    newest_s: f64,
    /// How often it has changed.
    version: u32,
}

/// All the grass that has been gone over.
#[derive(Default)]
pub(crate) struct Trodden {
    patches: BTreeMap<TileId, Patch>,
    was: BTreeMap<NetId, DVec3>,
    seconds: f64,
    risen_s: f64,
}

/// What something presses down, by what it is and its size in metres.
fn tread_of(kind: StandIn, size: Vec3) -> Option<Tread> {
    let (wide_m, one) = (f64::from(size.x), |half_m: f64, presses| {
        Some(Tread {
            aside_m: 0.0,
            half_m,
            presses,
        })
    });
    match kind {
        StandIn::Car
        | StandIn::Bus
        | StandIn::Ambulance
        | StandIn::AmbulanceHurrying
        | StandIn::AmbulanceThere
        | StandIn::PoliceCar
        | StandIn::PoliceCarHurrying
        | StandIn::PoliceCarThere
        | StandIn::FireEngine
        | StandIn::FireEngineHurrying
        | StandIn::FireEngineThere
        | StandIn::FoodTruck
        | StandIn::GarbageTruck
        | StandIn::MailTruck
        | StandIn::IceCreamTruck
        | StandIn::IceCreamTruckSelling => Some(Tread {
            aside_m: wide_m * WHEELS_ASIDE,
            half_m: (wide_m * WHEEL_SHARE).max(WHEEL_LEAST_M),
            presses: WHEEL_PRESSES,
        }),
        StandIn::Bike => one(WHEEL_LEAST_M, WHEEL_PRESSES * 0.8),
        StandIn::Horse => one(0.3, HOOF_PRESSES),
        StandIn::Person
        | StandIn::Crouching
        | StandIn::Striking
        | StandIn::Guarding
        | StandIn::Dancing
        | StandIn::Kneeling => one(0.24, FOOT_PRESSES),
        StandIn::Sitting | StandIn::Sliding | StandIn::Rolling => one(0.34, WHEEL_PRESSES),
        StandIn::Deer | StandIn::MountainLion => one(0.2, FOOT_PRESSES * 0.7),
        StandIn::Dog | StandIn::Coyote | StandIn::Bobcat => one(0.17, PAW_PRESSES),
        _ => None,
    }
}

impl Patch {
    fn new() -> Self {
        Self {
            squares: vec![Pressed::default(); SIDE * SIDE],
            newest_s: 0.0,
            version: 0,
        }
    }

    /// Lets it stand up for so many minutes. Returns whether any is still down.
    fn rise(&mut self, minutes: f32) -> bool {
        let mut any = false;
        for square in self.squares.iter_mut().filter(|one| one.down > 0.0) {
            square.down -= RISES_A_MINUTE * minutes * (1.0 - square.down * SLOWER_WHEN_FLAT);
            if square.down < LEAST {
                square.down = 0.0;
            }
            any |= square.down > 0.0;
        }
        self.version += 1;
        any
    }
}

/// Which square of a patch a place is in, as shares from the west and the south.
fn square(u: f64, v: f64) -> usize {
    let along = |share: f64| ((share * SIDE as f64) as usize).min(SIDE - 1);
    along(v) * SIDE + along(u)
}

impl Trodden {
    /// How often the grass of a patch has changed.
    pub(crate) fn version(&self, patch: TileId) -> u32 {
        self.patches.get(&patch).map_or(0, |patch| patch.version)
    }

    /// How the grass stands at a place on a patch.
    pub(crate) fn at(&self, patch: TileId, place: GeoPoint) -> Pressed {
        let Some(known) = self.patches.get(&patch) else {
            return Pressed::default();
        };
        let bounds = patch.bounds();
        let u = (place.longitude_deg.to_radians() - bounds.west_rad) / bounds.width_rad();
        let v = (place.latitude_deg.to_radians() - bounds.south_rad) / bounds.height_rad();
        known.squares.get(square(u, v)).copied().unwrap_or_default()
    }

    /// Presses down what is within `half_m` metres of a place, all the way but for `1 -
    /// presses` of what still stands.
    fn press(&mut self, at: Geodetic, half_m: f64, presses: f32, way_rad: f64) {
        let middle = TileId::containing(PATCH_LEVEL, at.latitude_rad, at.longitude_rad);
        let bounds = middle.bounds();
        let (wide, high) = (
            bounds.width_rad() / SIDE as f64,
            bounds.height_rad() / SIDE as f64,
        );
        let round = at.latitude_rad.cos().max(0.1);
        let reach = |step: f64| (half_m / (step * MEAN_RADIUS_M)).ceil() as i32;
        let (across, along) = (reach(wide * round), reach(high));
        let seconds = self.seconds;
        for (x, y) in (-across..=across).flat_map(|x| (-along..=along).map(move |y| (x, y))) {
            // The middle of the square that is so many squares off.
            let to_middle = |place: f64, step: f64, by: i32| {
                ((place / step).floor() + f64::from(by) + 0.5) * step - place
            };
            let east = to_middle(at.longitude_rad - bounds.west_rad, wide, x);
            let north = to_middle(at.latitude_rad - bounds.south_rad, high, y);
            let away_m = ow_math::hypot(east * round, north) * MEAN_RADIUS_M;
            // A narrow track still presses the square it is in.
            let is_own = x == 0 && y == 0;
            if away_m > half_m && !is_own {
                continue;
            }
            let (latitude, longitude) = (at.latitude_rad + north, at.longitude_rad + east);
            let id = TileId::containing(PATCH_LEVEL, latitude, longitude);
            let of = id.bounds();
            let index = square(
                (longitude - of.west_rad) / of.width_rad(),
                (latitude - of.south_rad) / of.height_rad(),
            );
            let patch = self.patches.entry(id).or_insert_with(Patch::new);
            patch.newest_s = seconds;
            if let Some(square) = patch.squares.get_mut(index) {
                square.down += (1.0 - square.down) * presses;
                square.way_rad = way_rad;
                patch.version += 1;
            }
        }
    }

    /// Goes on for `dt` seconds with whoever is near `eye`, in Earth-centred metres. `ground_m`
    /// gives the height of the ground at a latitude and longitude in radians, in metres.
    pub(crate) fn update(
        &mut self,
        snapshot: &Snapshot,
        eye: DVec3,
        dt: f64,
        ground_m: &dyn Fn(f64, f64) -> Option<f64>,
    ) {
        self.seconds += dt.clamp(0.0, 1.0);
        if self.seconds - self.risen_s >= RISES_EVERY_S {
            let minutes = ((self.seconds - self.risen_s) / 60.0) as f32;
            self.risen_s = self.seconds;
            self.patches.retain(|_, patch| patch.rise(minutes));
        }
        let mut was = std::mem::take(&mut self.was);
        for entity in &snapshot.entities {
            let Appearance::Figure { kind, size, .. } = entity.appearance else {
                continue;
            };
            let now = entity.transform.translation;
            if now.distance(eye) > WITHIN_M {
                continue;
            }
            let Some(tread) = tread_of(kind, size) else {
                continue;
            };
            let from = was.remove(&entity.id).unwrap_or(now);
            let went = now - from;
            let went_m = went.length();
            if went_m < STEP_M {
                // Whoever has just come into view has gone nowhere yet.
                self.was.insert(entity.id, from);
                continue;
            }
            self.was.insert(entity.id, now);
            if went_m > PUT_ELSEWHERE_M {
                continue;
            }
            self.go(
                entity.transform.rotation,
                (from, went),
                size,
                tread,
                ground_m,
            );
        }
        while self.patches.len() > MOST_PATCHES {
            let oldest = self
                .patches
                .iter()
                .min_by(|one, other| one.1.newest_s.total_cmp(&other.1.newest_s))
                .map(|(id, _)| *id);
            if let Some(oldest) = oldest {
                self.patches.remove(&oldest);
            }
        }
    }

    /// Presses down the way somebody has gone: from where, and how far, in metres.
    fn go(
        &mut self,
        faces: ow_math::Quat,
        (from, went): (DVec3, DVec3),
        size: Vec3,
        tread: Tread,
        ground_m: &dyn Fn(f64, f64) -> Option<f64>,
    ) {
        let (start, end) = (Geodetic::from_ecef(from), Geodetic::from_ecef(from + went));
        let way_rad = ((end.longitude_rad - start.longitude_rad) * start.latitude_rad.cos())
            .atan2(end.latitude_rad - start.latitude_rad);
        let right = faces.rotate(Vec3::X).as_dvec3();
        let sides: &[f64] = if tread.aside_m > 0.0 {
            &[-1.0, 1.0]
        } else {
            &[0.0]
        };
        let steps = (went.length() / tread.half_m.max(STEP_M)).ceil().max(1.0) as u32;
        for step in 1..=steps {
            let middle = from + went * (f64::from(step) / f64::from(steps));
            for side in sides {
                let at = Geodetic::from_ecef(middle + right * (tread.aside_m * side));
                let Some(ground) = ground_m(at.latitude_rad, at.longitude_rad) else {
                    continue;
                };
                let over_m = at.height_m - ground;
                if over_m < f64::from(size.y) * 0.5 + TOUCHES_WITHIN_M && over_m > -1.0 {
                    self.press(at, tread.half_m, tread.presses, way_rad);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_math::{Quat, Transform};
    use ow_session::{Dents, ReplicatedEntity};

    fn start() -> Geodetic {
        Geodetic::from_degrees(34.04, -118.51, 30.0)
    }

    fn east_of(at: Geodetic, east_m: f64, north_m: f64) -> Geodetic {
        Geodetic {
            longitude_rad: at.longitude_rad + east_m / MEAN_RADIUS_M / at.latitude_rad.cos(),
            latitude_rad: at.latitude_rad + north_m / MEAN_RADIUS_M,
            ..at
        }
    }

    fn down(trodden: &Trodden, at: Geodetic) -> Pressed {
        let id = TileId::containing(PATCH_LEVEL, at.latitude_rad, at.longitude_rad);
        let place = GeoPoint::new(at.longitude_rad.to_degrees(), at.latitude_rad.to_degrees());
        trodden.at(id, place)
    }

    /// Has somebody go 12 m to the east.
    fn goes(trodden: &mut Trodden, kind: StandIn, size: Vec3, over_m: f64) {
        for step in 0..=120 {
            let mut at = east_of(start(), f64::from(step) * 0.1, 0.0);
            at.height_m += over_m;
            let mut snapshot = Snapshot::default();
            snapshot.entities.push(ReplicatedEntity {
                guise: None,
                id: NetId(7),
                transform: Transform::from_translation(at.to_ecef()).with_rotation(Quat::IDENTITY),
                appearance: Appearance::Figure {
                    kind,
                    size,
                    color: [1.0; 4],
                    ground_drop: 0.0,
                    dents: Dents::NONE,
                },
            });
            trodden.update(&snapshot, start().to_ecef(), 0.05, &|_, _| Some(30.0));
        }
        trodden.update(&Snapshot::default(), start().to_ecef(), 0.05, &|_, _| None);
    }

    const PERSON: Vec3 = Vec3::new(0.5, 1.8, 0.4);

    #[test]
    fn a_way_somebody_went_is_down_and_what_is_beside_it_stands() {
        let mut trodden = Trodden::default();
        goes(&mut trodden, StandIn::Person, PERSON, 0.9);
        for east_m in [1.0, 4.0, 11.0] {
            let on = down(&trodden, east_of(start(), east_m, 0.0));
            assert!(on.down > 0.4, "{on:?} at {east_m}");
            assert!((on.way_rad - std::f64::consts::FRAC_PI_2).abs() < 0.05);
            assert_eq!(down(&trodden, east_of(start(), east_m, 1.0)).down, 0.0);
        }
        // Nobody presses anything from a balcony, or flying over.
        let mut above = Trodden::default();
        goes(&mut above, StandIn::Person, PERSON, 4.0);
        assert!(above.patches.is_empty());
    }

    #[test]
    fn it_stands_up_slowly_and_slower_where_many_have_gone() {
        let wait = |trodden: &mut Trodden, minutes: u32| {
            for _ in 0..minutes * 60 {
                trodden.update(&Snapshot::default(), start().to_ecef(), 1.0, &|_, _| None);
            }
            down(trodden, east_of(start(), 4.0, 0.0)).down
        };
        let (mut once, mut often) = (Trodden::default(), Trodden::default());
        goes(&mut once, StandIn::Person, PERSON, 0.9);
        for _ in 0..6 {
            goes(&mut often, StandIn::Person, PERSON, 0.9);
        }
        assert!(wait(&mut once, 5) > 0.25);
        assert_eq!(wait(&mut once, 35), 0.0);
        assert!(once.patches.is_empty(), "what stands is forgotten");
        assert!(wait(&mut often, 40) > 0.3);
    }

    #[test]
    fn a_car_leaves_two_tracks() {
        let mut trodden = Trodden::default();
        let at = east_of(start(), 5.0, 0.0);
        let tread = tread_of(StandIn::Car, Vec3::new(1.8, 1.4, 4.4)).unwrap();
        assert!(tread.aside_m > 0.6);
        trodden.press(at, tread.half_m, tread.presses, 0.0);
        assert!(down(&trodden, at).down > 0.8);
        assert!(tread_of(StandIn::Bird, PERSON).is_none());
    }
}
