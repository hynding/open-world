//! What can be run into near the players, by its key and by where it is.
//!
//! Every player is asked about in every step: is there a bench, a fountain, a machine, a tree
//! with fruit in reach? Thousands of things stand near many players, so what stands near one
//! place is looked up by the cube of the world it is in.

use super::{StandingKey, Trunk};
use ow_math::DVec3;
use std::collections::{BTreeMap, HashMap};
use std::ops::Deref;

/// The edge of the cubes, in metres: most of what is asked about is nearer than this.
const CUBE_M: f64 = 16.0;

type Cube = [i64; 3];

fn cube(at: DVec3) -> Cube {
    [at.x, at.y, at.z].map(|along| (along / CUBE_M).floor() as i64)
}

/// The trunks that stand, in the order of their keys.
#[derive(Default)]
pub(super) struct Trunks {
    all: BTreeMap<StandingKey, Trunk>,
    /// The keys of those with their foot in each cube. Only looked up, never gone through.
    cubes: HashMap<Cube, Vec<StandingKey>>,
    /// How far from its middle the bark of the widest goes there has been, in metres.
    widest_m: f64,
    /// How often one has come or gone.
    changes: u64,
}

impl Deref for Trunks {
    type Target = BTreeMap<StandingKey, Trunk>;

    fn deref(&self) -> &Self::Target {
        &self.all
    }
}

impl Trunks {
    /// None is wider than this from its middle to its bark, in metres.
    pub(super) fn widest_m(&self) -> f64 {
        self.widest_m
    }

    /// How often one has come or gone, and one more.
    pub(super) fn changes(&self) -> u64 {
        self.changes + 1
    }

    pub(super) fn insert(&mut self, key: StandingKey, trunk: Trunk) {
        self.remove(&key);
        let there = self.cubes.entry(cube(trunk.foot_ecef)).or_default();
        there.push(key);
        self.widest_m = self.widest_m.max(trunk.radius_m);
        self.all.insert(key, trunk);
        self.changes += 1;
    }

    pub(super) fn remove(&mut self, key: &StandingKey) -> Option<Trunk> {
        let trunk = self.all.remove(key)?;
        self.changes += 1;
        let of = cube(trunk.foot_ecef);
        if let Some(there) = self.cubes.get_mut(&of) {
            there.retain(|other| other != key);
            if there.is_empty() {
                self.cubes.remove(&of);
            }
        }
        Some(trunk)
    }

    /// Those whose foot is within so many metres of a place, which is in Earth-centred metres,
    /// in the order of their keys.
    pub(super) fn by(
        &self,
        place: DVec3,
        within_m: f64,
    ) -> impl Iterator<Item = (&StandingKey, &Trunk)> + use<'_> {
        let reach = DVec3::ONE * within_m.max(0.0);
        let (least, most) = (cube(place - reach), cube(place + reach));
        let mut found = Vec::new();
        for x in least[0]..=most[0] {
            for y in least[1]..=most[1] {
                for z in least[2]..=most[2] {
                    for key in self.cubes.get(&[x, y, z]).into_iter().flatten() {
                        let held = self.all.get_key_value(key);
                        found.extend(
                            held.filter(|(_, it)| it.foot_ecef.distance(place) <= within_m),
                        );
                    }
                }
            }
        }
        found.sort_unstable_by_key(|(key, _)| **key);
        found.into_iter()
    }
}

#[cfg(test)]
mod tests {
    use super::super::Top;
    use super::*;
    use ow_built::TreeKind;
    use ow_destruction::{ObjectKey, ObjectKind};
    use ow_geo::{Geodetic, TileId};
    use ow_math::SeededRng;

    #[test]
    fn what_stands_by_a_place_is_what_looking_through_all_finds() {
        let mut rng = SeededRng::new(5);
        let middle = Geodetic::from_degrees(34.0, -118.5, 10.0).to_ecef();
        let place = |rng: &mut SeededRng| {
            middle + DVec3::new(rng.next_f64(), rng.next_f64(), rng.next_f64()) * 90.0
        };
        let key = |index: u32| {
            let tile = TileId {
                level: 15,
                x: index % 7,
                y: 0,
            };
            (tile, ObjectKey::new(ObjectKind::Prop, index))
        };
        let mut trunks = Trunks::default();
        for index in 0..900 {
            let foot_ecef = place(&mut rng);
            let trunk = Trunk {
                body: None,
                foot: Geodetic::from_ecef(foot_ecef),
                foot_ecef,
                radius_m: 0.2,
                bare_m: 2.0,
                height_m: 5.0,
                top: Top::Crown(TreeKind::Broadleaf, 2.0),
                perch: None,
                afloat: None,
            };
            trunks.insert(key(index), trunk);
            if index % 3 == 2 {
                assert!(trunks.remove(&key(index - 1)).is_some());
            }
        }
        assert_eq!(trunks.len(), 600);
        let mut found = 0;
        for round in 0..300 {
            let (at, within_m) = (place(&mut rng), f64::from(round % 30));
            let by: Vec<StandingKey> = trunks.by(at, within_m).map(|(key, _)| *key).collect();
            let all = trunks.iter();
            let near = all.filter(|(_, trunk)| trunk.foot_ecef.distance(at) <= within_m);
            assert_eq!(by, near.map(|(key, _)| *key).collect::<Vec<_>>());
            found += by.len();
        }
        assert!(found > 1_000, "{found}");
    }
}
