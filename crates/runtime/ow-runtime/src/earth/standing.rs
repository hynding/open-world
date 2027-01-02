//! How high what stands on a street is drawn.
//!
//! Streets are drawn a few centimetres over the ground, or the ground would show through them,
//! and what is on them stands on the ground itself. So that the feet of people and the wheels
//! of cars are not hidden in the street, all that is near is drawn as much higher.

use ow_math::DVec3;
use ow_session::{Appearance, NetId, Snapshot};
use std::collections::BTreeMap;

/// How near the eye something is raised, in metres: from further off nobody sees it.
const NEAR_M: f64 = 90.0;
/// How far something goes before it is looked at again what it is on, in metres.
const LOOK_AGAIN_M: f64 = 0.12;
/// How fast it is raised or let down where it comes to an edge, in metres per second.
const RAISED_M_S: f32 = 0.6;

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
