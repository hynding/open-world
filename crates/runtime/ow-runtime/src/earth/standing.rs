//! How high what stands on a street is drawn.
//!
//! Streets are drawn a few centimetres over the ground, or the ground would show through them,
//! and what is on them stands on the ground itself. So that the feet of people and the wheels
//! of cars are not hidden in the street, all that is near is drawn as much higher.
//!
//! Each foot that is drawn by itself stands on what is right under it: on the slope of the land,
//! on a tread of some steps or on a flat top.

use crate::earth::built::BuiltLayer;
use crate::earth::terrain::TerrainLayer;
use crate::gait::{Ground, GroundAsked, GroundFound};
use ow_geo::Geodetic;
use ow_math::{DVec3, Vec3};
use ow_session::{Appearance, NetId, Snapshot};
use std::collections::BTreeMap;

/// How near the eye something is raised, in metres: from further off nobody sees it.
const NEAR_M: f64 = 90.0;
/// How far something goes before it is looked at again what it is on, in metres.
const LOOK_AGAIN_M: f64 = 0.12;
/// How fast it is raised or let down where it comes to an edge, in metres per second.
const RAISED_M_S: f32 = 0.6;

/// How far what is found under somebody may be from where they stand for them to stand on it, in
/// metres: on land or a flat top, and on steps, whose edges they go over little by little.
const STANDS_WITHIN_M: (f64, f64) = (0.12, 0.3);
/// How far over or under somebody what a foot of theirs is put on may be, in metres: as far as
/// steps go up in a long stride.
const FOOT_UP_M: f64 = 0.55;
/// How far aside the land is looked at to tell which way it faces, in metres.
const LEANS_OVER_M: f64 = 0.25;

/// What the ground is like under the feet of whoever is drawn, where it is known: what is in a
/// building, on a bridge or under the earth is not.
pub(super) fn under_feet(
    asked: Vec<GroundAsked>,
    terrain: &TerrainLayer,
    built: &BuiltLayer,
) -> Vec<GroundFound> {
    // Both feet of somebody are asked for one after the other.
    let mut last: Option<(DVec3, bool)> = None;
    let mut all = Vec::with_capacity(asked.len());
    for asked in asked {
        let knows = match last {
            Some((under, knows)) if under == asked.under => knows,
            _ => stands_on_known(asked.under, terrain, built),
        };
        last = Some((asked.under, knows));
        let ground = |at: DVec3| ground_at(at, terrain, built).filter(|_| knows);
        let (at, toes) = (ground(asked.at), asked.toes.and_then(ground));
        all.push(GroundFound { asked, at, toes });
    }
    all
}

/// Whether somebody there stands on something that can be looked up.
fn stands_on_known(at: DVec3, terrain: &TerrainLayer, built: &BuiltLayer) -> bool {
    let place = Geodetic::from_ecef(at);
    let (level_m, tread_m) = STANDS_WITHIN_M;
    heights_at(at, place, terrain, built).is_some_and(|(height_m, is_tread)| {
        (height_m - place.height_m).abs() < if is_tread { tread_m } else { level_m }
    })
}

/// How high what a foot is put on at a place is, in metres above the ellipsoid, and whether that
/// is a tread of some steps.
fn heights_at(
    at: DVec3,
    place: Geodetic,
    terrain: &TerrainLayer,
    built: &BuiltLayer,
) -> Option<(f64, bool)> {
    let most_m = place.height_m + FOOT_UP_M;
    if let Some(tread_m) = built.tread_m(place, most_m) {
        return Some((tread_m, true));
    }
    let (latitude, longitude) = (place.latitude_rad, place.longitude_rad);
    let near = |height_m: &f64| (height_m - place.height_m).abs() < FOOT_UP_M;
    let land_m = terrain.ground_under_m(latitude, longitude, place.height_m);
    let land_m = land_m.map(|land_m| land_m + built.laid_at_m(at));
    let top_m = || built.flat_top_under(latitude, longitude, place.height_m);
    let height_m = land_m.filter(near).or_else(|| top_m().filter(near))?;
    Some((height_m, false))
}

fn ground_at(at: DVec3, terrain: &TerrainLayer, built: &BuiltLayer) -> Option<Ground> {
    let place = Geodetic::from_ecef(at);
    let (height_m, is_tread) = heights_at(at, place, terrain, built)?;
    let up = at.normalize_or(DVec3::Y);
    let mut normal = up.as_vec3();
    let land_m = |at: DVec3| {
        let place = Geodetic::from_ecef(at);
        terrain.ground_under_m(place.latitude_rad, place.longitude_rad, place.height_m)
    };
    let here_m = land_m(at).filter(|here_m| (here_m - height_m).abs() < STANDS_WITHIN_M.1);
    if let Some(here_m) = here_m.filter(|_| !is_tread) {
        // The land itself: it leans.
        let east = DVec3::Y.cross(up).cross(up).normalize_or(DVec3::X);
        let north = up.cross(east);
        let leans = |way: DVec3| {
            let there_m = land_m(at + way * LEANS_OVER_M).unwrap_or(here_m);
            ((there_m - here_m) / LEANS_OVER_M).clamp(-1.0, 1.0) as f32
        };
        let (on_east, on_north) = (leans(east), leans(north));
        let leaning = normal - east.as_vec3() * on_east - north.as_vec3() * on_north;
        normal = leaning.normalize_or(Vec3::Y);
    }
    Some(Ground {
        over_m: (height_m - place.height_m) as f32,
        normal,
    })
}

/// What one thing stands on.
#[derive(Debug, Clone, Copy)]
struct Stands {
    /// Where it was when it was last looked.
    looked_at: DVec3,
    /// How high what is there is drawn, and how high the thing is by now, in metres.
    laid_m: f32,
    raised_m: f32,
}

/// Everything near, and what it stands on.
#[derive(Debug, Default)]
pub(super) struct StandsOn(BTreeMap<NetId, Stands>);

impl StandsOn {
    /// Looks what everything near `eye` stands on, `elapsed_seconds` after the last time, and
    /// gives how much higher to draw it, in metres. `laid_m` says how high over the ground a
    /// street is drawn at a place in Earth-centred metres, 0 where there is none.
    pub(super) fn look(
        &mut self,
        snapshot: &Snapshot,
        eye: DVec3,
        elapsed_seconds: f64,
        laid_m: impl Fn(DVec3) -> f64,
    ) -> BTreeMap<NetId, f32> {
        let step_m = RAISED_M_S * elapsed_seconds.clamp(0.0, 1.0) as f32;
        let mut now = BTreeMap::new();
        for entity in &snapshot.entities {
            // What is carried goes where whoever carries it is.
            let is_by_itself = matches!(
                entity.appearance,
                Appearance::Figure { .. } | Appearance::Primitive { .. }
            );
            let at = entity.transform.translation;
            if !is_by_itself || at.distance(eye) > NEAR_M {
                continue;
            }
            let before = self.0.get(&entity.id).copied();
            let mut stands = before.unwrap_or_else(|| {
                let laid_m = laid_m(at) as f32;
                Stands {
                    looked_at: at,
                    laid_m,
                    raised_m: laid_m,
                }
            });
            if stands.looked_at.distance(at) > LOOK_AGAIN_M {
                stands.looked_at = at;
                stands.laid_m = laid_m(at) as f32;
            }
            let short_m = stands.laid_m - stands.raised_m;
            stands.raised_m += short_m.clamp(-step_m, step_m);
            now.insert(entity.id, stands);
        }
        self.0 = now;
        let raised = self.0.iter().filter(|(_, stands)| stands.raised_m > 0.0);
        raised.map(|(id, stands)| (*id, stands.raised_m)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_math::Transform;
    use ow_session::{PrimitiveShape, ReplicatedEntity};

    #[test]
    fn what_comes_onto_a_street_is_raised_little_by_little_and_only_when_near() {
        let snapshot = |east_m: f64| Snapshot {
            tick: 0,
            entities: vec![ReplicatedEntity {
                id: NetId(7),
                transform: Transform::from_translation(DVec3::new(east_m, 0.0, 0.0)),
                appearance: Appearance::Primitive {
                    shape: PrimitiveShape::Cuboid,
                    size: ow_math::Vec3::ONE,
                    color: [1.0; 4],
                },
                guise: None,
            }],
        };
        // The street begins at 5 m.
        let street = |at: DVec3| if at.x > 5.0 { 0.08 } else { 0.0 };
        let mut stands = StandsOn::default();
        let mut raised = |east_m: f64| {
            let all = stands.look(&snapshot(east_m), DVec3::ZERO, 0.05, street);
            all.get(&NetId(7)).copied()
        };
        assert_eq!(raised(4.0), None);
        let first = raised(5.5).unwrap();
        assert!((first - 0.03).abs() < 1e-6, "{first}");
        raised(5.5);
        assert_eq!(raised(5.5), Some(0.08));
        assert_eq!(raised(200.0), None);
        // It is there at once when it is first seen.
        assert_eq!(raised(20.0), Some(0.08));
    }
}
