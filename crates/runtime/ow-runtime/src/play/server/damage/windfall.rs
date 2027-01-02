//! The trees that a storm can bring down, and taking one from where it stood.

use super::{Damage, StandingKey};
use crate::play::server::occasions::nearest_m;
use ow_built::{BuiltTile, TreeKind, trunk_of};
use ow_geo::Geodetic;
use ow_math::DVec3;
use ow_port_physics::PhysicsPort;

/// A tree that stands, as far as it matters for how it falls.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::play::server) struct Upright {
    key: StandingKey,
    pub(in crate::play::server) foot: Geodetic,
    pub(in crate::play::server) foot_ecef: DVec3,
    /// How thick its trunk is at the foot, from the middle, in metres.
    pub(in crate::play::server) radius_m: f64,
    /// How high it is, in metres.
    pub(in crate::play::server) height_m: f64,
    /// How far its crown reaches from the middle, in metres.
    pub(in crate::play::server) crown_m: f64,
    pub(in crate::play::server) is_palm: bool,
}

impl Upright {
    /// Its tile and its number there.
    pub(in crate::play::server) fn key(&self) -> StandingKey {
        self.key
    }
}

impl Damage {
    /// The map's trees that stand within so many metres of some places, and are at least so
    /// many metres high.
    pub(in crate::play::server) fn upright<'a>(
        &'a self,
        tiles: impl Iterator<Item = &'a BuiltTile> + 'a,
        places: &'a [DVec3],
        (within_m, least_tall_m): (f64, f64),
    ) -> impl Iterator<Item = Upright> + 'a {
        tiles.flat_map(move |built| {
            let trees = built.trees.iter().enumerate();
            trees.filter_map(move |(index, tree)| {
                let height_m = f64::from(tree.height_m);
                if height_m < least_tall_m {
                    return None;
                }
                let key = (built.id, Self::tree_key(index as u32));
                let (latitude, longitude) = (tree.point.latitude_deg, tree.point.longitude_deg);
                let foot = Geodetic::from_degrees(latitude, longitude, tree.base_m.into());
                let foot_ecef = foot.to_ecef();
                let stands = nearest_m(places, foot_ecef) <= within_m
                    && !self.book.condition(key.0, key.1).is_destroyed();
                let (radius_m, _) = trunk_of(tree).filter(|_| stands)?;
                Some(Upright {
                    key,
                    foot,
                    foot_ecef,
                    radius_m,
                    height_m,
                    crown_m: f64::from(tree.crown_radius_m),
                    is_palm: tree.kind() == TreeKind::Palm,
                })
            })
        })
    }

    /// Takes a tree from where it stood, for good.
    pub(in crate::play::server) fn uproot(
        &mut self,
        tree: &Upright,
        physics: &mut dyn PhysicsPort,
    ) {
        let (tile, object) = tree.key;
        self.drop_trunk(tree.key, physics);
        let mut condition = self.book.condition(tile, object);
        let _ = condition.hit(1.0);
        self.book.set(tile, object, condition);
        self.felled += 1;
    }
}
