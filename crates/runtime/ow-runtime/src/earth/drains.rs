//! The storm drains a player walks through, as the camera, the lamps and the ear find them: the
//! server sends their pieces like everything else that is there, and the ground over them is
//! whole.

use crate::drain_mesh::LAMP_AT_M;
use ow_built::{CHAMBER_HIGH_M, CHAMBER_M, DRAIN_HIGH_M, MANHOLE_M};
use ow_geo::Geodetic;
use ow_math::{DVec3, Transform, Vec3};
use ow_session::{Appearance, ReplicatedEntity, StandIn};
use ow_terrain::CaveNear;

/// How far apart the places are at which it is seen whether there is still room, in metres.
const LOOKS_EVERY_M: f64 = 0.08;
/// The farthest the camera looks for a wall, in metres.
const LOOKS_M: f64 = 12.0;
/// How far the camera keeps from the walls and the ceiling, so that it does not see through
/// them, in metres.
const KEEPS_OFF_M: f32 = 0.24;
/// How fast the camera goes over to the middle of a drain: the share of the way in a second, as
/// the rate of a decay.
const MIDDLE_PER_S: f64 = 6.0;
/// How far a drain reaches into its chambers, so that there is no gap between, in metres.
const INTO_CHAMBER_M: f32 = 0.5;

/// A piece of the drains that is there.
#[derive(Debug, Clone, Copy)]
enum Piece {
    /// A chamber, with how high its cover is over its floor.
    Chamber(Transform, f32),
    /// A drain: how wide and long it is, and how much lower its far end.
    Drain(Transform, f32, f32, f32),
}

impl Piece {
    /// How high the floor is there over the origin and how much room there is over the floor,
    /// for a place of its own, if it is in it.
    fn room_at(&self, at: Vec3) -> Option<(f32, f32)> {
        match *self {
            Self::Chamber(_, high_m) => {
                let out_m = (at.x * at.x + at.z * at.z).sqrt();
                let up_m = if out_m < MANHOLE_M as f32 + 0.05 {
                    high_m
                } else {
                    CHAMBER_HIGH_M as f32
                };
                (out_m < CHAMBER_M as f32).then_some((0.0, up_m))
            }
            Self::Drain(_, wide_m, long_m, falls_m) => {
                let along_m = -at.z;
                let ends = CHAMBER_M as f32 - INTO_CHAMBER_M;
                let share = at.x.abs() / (wide_m * 0.5);
                let is_in = share < 1.0 && (ends..=long_m - ends).contains(&along_m);
                // Under the vault there is less room by the walls.
                let up_m =
                    DRAIN_HIGH_M as f32 * (0.56 + 0.44 * (1.0 - share * share).max(0.0).sqrt());
                is_in.then_some((-falls_m * along_m / long_m.max(0.1), up_m))
            }
        }
    }

    fn placed(&self) -> &Transform {
        match self {
            Self::Chamber(at, _) | Self::Drain(at, ..) => at,
        }
    }

    /// A place as the piece has it.
    fn own(&self, at: DVec3) -> Vec3 {
        let placed = self.placed();
        let off = (at - placed.translation).as_vec3();
        placed.rotation.inverse().rotate(off)
    }

    /// Whether the camera has room at a place in it: farther from the walls than the place
    /// itself need be. On the rungs there is none to keep.
    fn takes_camera(&self, at: DVec3) -> bool {
        let own = self.own(at);
        let Some((floor_m, up_m)) = self.room_at(own) else {
            return false;
        };
        let is_clear = match self {
            Self::Chamber(..) if own.y > CHAMBER_HIGH_M as f32 => true,
            Self::Chamber(..) => {
                let out_m = (own.x * own.x + own.z * own.z).sqrt();
                out_m < CHAMBER_M as f32 - KEEPS_OFF_M
            }
            Self::Drain(_, wide_m, ..) => own.x.abs() < wide_m * 0.5 - KEEPS_OFF_M,
        };
        is_clear && own.y > floor_m + 0.1 && own.y < floor_m + up_m - KEEPS_OFF_M
    }

    /// The way from a place in it to its middle, level.
    fn to_middle(self, at: DVec3) -> DVec3 {
        let own = self.own(at);
        let aside = match self {
            Self::Chamber(..) => Vec3::new(own.x, 0.0, own.z),
            Self::Drain(..) => Vec3::new(own.x, 0.0, 0.0),
        };
        self.placed().rotation.rotate(-aside).as_dvec3()
    }

    fn holds(&self, at: DVec3) -> bool {
        let own = self.own(at);
        self.room_at(own)
            .is_some_and(|(floor_m, up_m)| own.y > floor_m - 0.05 && own.y < floor_m + up_m)
    }
}

/// The drains that are there.
#[derive(Debug, Default)]
pub(crate) struct DrainLayer {
    pieces: Vec<Piece>,
    /// How far from the player's head the camera looks, toward the middle.
    aside_m: DVec3,
}

impl DrainLayer {
    /// Takes the pieces out of what the server says is there.
    pub(crate) fn look(&mut self, entities: &[ReplicatedEntity]) {
        self.pieces.clear();
        self.pieces.extend(entities.iter().filter_map(|entity| {
            let Appearance::Figure {
                kind,
                size,
                ground_drop,
                ..
            } = entity.appearance
            else {
                return None;
            };
            match kind {
                StandIn::DrainChamber | StandIn::SewerChamber => {
                    Some(Piece::Chamber(entity.transform, size.y))
                }
                StandIn::Drain | StandIn::Sewer => {
                    Some(Piece::Drain(entity.transform, size.x, size.z, ground_drop))
                }
                _ => None,
            }
        }));
    }

    /// Whether a place in Earth-centred metres is in one of them.
    pub(crate) fn holds(&self, at: DVec3) -> bool {
        self.pieces.iter().any(|piece| piece.holds(at))
    }

    /// The place the camera follows `dt` seconds later for somebody at a place in them: it goes
    /// over to the middle and back, and does not jump where a drain ends.
    pub(crate) fn followed(&mut self, at: DVec3, dt: f64) -> DVec3 {
        let wanted = self.to_middle(at).unwrap_or(DVec3::ZERO);
        let share = 1.0 - (-dt.max(0.0) * MIDDLE_PER_S).exp();
        self.aside_m += (wanted - self.aside_m) * share;
        at + self.aside_m
    }

    /// The level way from a place in them to the middle of the drain it is in, or of the chamber
    /// where there is none, in Earth-centred metres: the camera follows along there, for by a
    /// wall it has no room.
    fn to_middle(&self, at: DVec3) -> Option<DVec3> {
        let inside = || self.pieces.iter().filter(|piece| piece.holds(at));
        let drain = inside().find(|piece| matches!(piece, Piece::Drain(..)));
        let piece = drain.or_else(|| inside().next())?;
        Some(piece.to_middle(at))
    }

    /// How high the floor is under a place in one of them, in metres above the ellipsoid.
    pub(crate) fn floor_m(&self, at: Geodetic) -> Option<f64> {
        let here = at.to_ecef();
        let floors = self.pieces.iter().filter_map(|piece| {
            let own = piece.own(here);
            let (floor_m, up_m) = piece.room_at(own)?;
            let over_m = own.y - floor_m;
            (over_m > -1.0 && over_m < up_m + 1.0).then(|| at.height_m - f64::from(over_m))
        });
        floors.min_by(f64::total_cmp)
    }

    /// How far from a place in them on the way to another the wall is, in metres, if it is
    /// before the other.
    pub(crate) fn wall_between(&self, from: Geodetic, to: Geodetic) -> Option<f64> {
        if self.pieces.is_empty() {
            return None;
        }
        let (from, to) = (from.to_ecef(), to.to_ecef());
        if !self.holds(from) {
            return None;
        }
        let far_m = from.distance(to).min(LOOKS_M);
        let way = (to - from).normalize_or(DVec3::Y);
        let steps = (far_m / LOOKS_EVERY_M).ceil() as u32;
        (1..=steps)
            .map(|step| (f64::from(step) * LOOKS_EVERY_M).min(far_m))
            .find(|gone_m| {
                let at = from + way * *gone_m;
                !self.pieces.iter().any(|piece| piece.takes_camera(at))
            })
            .map(|gone_m| gone_m - LOOKS_EVERY_M)
    }

    /// The lamps of the chambers no farther from an eye in them than `within_m`, the nearest
    /// first and at most `most`.
    pub(crate) fn lamps_near(&self, eye: DVec3, within_m: f64, most: usize) -> Vec<DVec3> {
        if !self.holds(eye) {
            return Vec::new();
        }
        let lamps = self.pieces.iter().filter_map(|piece| match piece {
            Piece::Chamber(at, _) => Some(at.transform_point(LAMP_AT_M - Vec3::Y * 0.2)),
            Piece::Drain(..) => None,
        });
        let mut lamps: Vec<DVec3> = lamps.filter(|at| at.distance(eye) < within_m).collect();
        lamps.sort_by(|a, b| a.distance(eye).total_cmp(&b.distance(eye)));
        lamps.truncate(most);
        lamps
    }

    /// The drains round a place as the ear finds them: like a cave that is open at both ends,
    /// at the chambers that are nearest.
    pub(crate) fn cave_near(&self, at: Geodetic) -> Option<CaveNear> {
        let here = at.to_ecef() + at.to_ecef().normalize_or(DVec3::Y);
        if !self.holds(here) {
            return None;
        }
        let mut chambers: Vec<DVec3> = (self.pieces.iter())
            .filter(|piece| matches!(piece, Piece::Chamber(..)))
            .map(|piece| piece.placed().translation)
            .collect();
        chambers.sort_by(|a, b| a.distance(here).total_cmp(&b.distance(here)));
        let mouth = *chambers.first()?;
        let end = *chambers.get(1).unwrap_or(&mouth);
        let raised = |at: DVec3| {
            let at = Geodetic::from_ecef(at);
            Geodetic {
                height_m: at.height_m + DRAIN_HIGH_M * 0.5,
                ..at
            }
        };
        Some(CaveNear {
            mouth: raised(mouth),
            end: raised(end),
            long_m: mouth.distance(end).max(7.5),
            mouth_m: [ow_built::DRAIN_WIDE_M, DRAIN_HIGH_M],
            // No street is heard as one would hear it from the mouth of a cave.
            in_m: Some(mouth.distance(here).max(12.0)),
            is_shut: false,
            has_floor: true,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_geo::LocalFrame;
    use ow_session::{Dents, NetId};

    fn entity(kind: StandIn, size: Vec3, at: Transform) -> ReplicatedEntity {
        ReplicatedEntity {
            id: NetId(1),
            transform: at,
            appearance: Appearance::Figure {
                kind,
                size,
                color: [0.0, 0.0, 0.0, 1.0],
                ground_drop: 0.0,
                dents: Dents::NONE,
            },
            guise: None,
        }
    }

    #[test]
    fn the_camera_keeps_to_the_drains_and_their_lamps_burn_only_below() {
        let street = Geodetic::from_degrees(34.02, -118.49, 30.0);
        let frame = LocalFrame::at(Geodetic {
            height_m: 25.8,
            ..street
        });
        let turned = frame.orientation().as_quat();
        let placed = |x: f64, z: f64| {
            let at = frame.to_world(DVec3::new(x, 0.0, z));
            Transform::from_translation(at).with_rotation(turned)
        };
        let wide = (CHAMBER_M * 2.0) as f32;
        let chamber = Vec3::new(wide, 4.2, wide);
        let drain = Vec3::new(1.8, 2.15, 40.0);
        let mut drains = DrainLayer::default();
        drains.look(&[
            entity(StandIn::DrainChamber, chamber, placed(0.0, 0.0)),
            entity(StandIn::Drain, drain, placed(0.0, 0.0)),
            entity(StandIn::DrainChamber, chamber, placed(0.0, -40.0)),
        ]);
        let at = |x: f64, y: f64, z: f64| Geodetic::from_ecef(frame.to_world(DVec3::new(x, y, z)));
        // Along the drain the camera has all the room it wants, and across it little.
        let head = at(0.0, 1.5, -20.0);
        assert_eq!(drains.wall_between(head, at(0.0, 1.7, -16.0)), None);
        let aside_m = drains.wall_between(head, at(4.0, 1.5, -20.0)).unwrap();
        assert!((0.4..0.7).contains(&aside_m), "{aside_m}");
        // By a wall it follows from the middle.
        let to_middle = drains.to_middle(at(0.6, 1.0, -20.0).to_ecef()).unwrap();
        let middle = frame.direction_to_local(to_middle);
        assert!(
            (middle.x + 0.6).abs() < 0.01 && middle.z.abs() < 0.01,
            "{middle:?}"
        );
        let floor_m = drains.floor_m(head).unwrap();
        assert!((floor_m - 25.8).abs() < 0.01, "{floor_m}");
        // On the street over it nothing of this is there.
        let over = at(0.0, 5.9, -20.0);
        assert!(!drains.holds(over.to_ecef()) && drains.floor_m(over).is_none());
        assert!(drains.lamps_near(over.to_ecef(), 60.0, 4).is_empty());
        assert_eq!(drains.lamps_near(head.to_ecef(), 60.0, 4).len(), 2);
        assert!(drains.cave_near(at(0.0, 0.0, -20.0)).is_some());
    }
}
