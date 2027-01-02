//! Where what someone holds, wears or is wrapped in goes on their figure.
//!
//! The server says who has a thing and where on them it is. The client puts
//! it there, on the figure as it is drawn at that moment, so that it moves
//! with the arm and never trails behind.

use crate::body::{hand_of, raised_hand_of, sits_lower_m};
use ow_math::{DVec3, Quat, Transform, Vec3};
use ow_port_render::{LightDesc, LightKind};
use ow_session::{Appearance, CarriedAt, NetId, ReplicatedEntity, Snapshot, StandIn};
use std::f32::consts::FRAC_PI_2;

/// Something longer than this is held with its far end up, in metres.
const LONG_M: f32 = 0.6;
/// How far up the far end of something long is held, in radians.
const HELD_UP_RAD: f32 = 0.6;
/// How far out to the side the far end of something long is held, in radians, so that it shows
/// beside whoever holds it from behind them too.
const HELD_OUT_RAD: f32 = 0.45;
/// How much of something held is behind the hand, in metres at most.
const BEHIND_HAND_M: f32 = 0.1;
/// How far up from its lower end something upright is held, as a share of its height.
const HELD_AT: f32 = 0.3;
/// How far below its top the handle of something that hangs from the hand is, as a share of its
/// height.
const HANDLE_AT: f32 = 0.04;
/// How bright a torch is, in lumens.
const TORCH_LUMENS: f32 = 3_000.0;
/// The half-angle of a torch's cone, in radians.
const TORCH_CONE_RAD: f32 = 0.42;
/// A torch's colour, as linear red, green and blue.
const TORCH_COLOR: [f32; 3] = [1.0, 0.93, 0.8];

/// Where on a figure of `size` (width, height and depth, in metres) a thing
/// of `thing` (width, height and length), which hangs by its handle or not, goes, from the ground between the
/// figure's feet, and how it is turned. The shares of the height follow the
/// figure's own build. `None` when a figure of this kind shows no such thing.
fn on_figure(
    kind: StandIn,
    size: Vec3,
    at: CarriedAt,
    (thing, hangs): (Vec3, bool),
) -> Option<(Vec3, Quat)> {
    let h = size.y;
    let hat = |top_m: f32| Vec3::new(0.0, top_m - h * 0.011 + 0.05 - thing.y * 0.5, 0.0);
    if !matches!(
        kind,
        StandIn::Person | StandIn::Striking | StandIn::Guarding
    ) {
        // Whoever sits still has their hat on, but nothing in hand.
        let lower_m = match kind {
            StandIn::Sitting | StandIn::Riding | StandIn::Kayaking => sits_lower_m(h),
            StandIn::Paddling | StandIn::Windsurfing => 0.0,
            _ => return None,
        };
        return (at == CarriedAt::Head).then(|| (hat(h - lower_m), Quat::IDENTITY));
    }
    Some(match at {
        CarriedAt::Hand if hangs && kind != StandIn::Guarding => {
            let handle_m = thing.y * (0.5 - HANDLE_AT);
            (hand_of(kind, h) - Vec3::Y * handle_m, Quat::IDENTITY)
        }
        CarriedAt::Hand => {
            let hand = hand_of(kind, h);
            let (up_rad, out_rad) = match kind {
                StandIn::Striking => (0.0, 0.0),
                StandIn::Guarding => (FRAC_PI_2, 0.0),
                _ if thing.z > LONG_M => (HELD_UP_RAD, HELD_OUT_RAD),
                _ => (0.0, 0.0),
            };
            let turned = Quat::from_rotation_y(-out_rad) * Quat::from_rotation_x(up_rad);
            let ahead = thing.z * 0.5 - (thing.z * 0.5).min(BEHIND_HAND_M);
            (hand + turned.rotate(Vec3::new(0.0, 0.0, -ahead)), turned)
        }
        CarriedAt::Down => {
            let hand = hand_of(kind, h);
            // Its far end comes down to the ground.
            let beyond_m = (thing.z - BEHIND_HAND_M).max(0.01);
            let turned = Quat::from_rotation_x(-(hand.y / beyond_m).clamp(0.0, 1.0).asin());
            let ahead = thing.z * 0.5 - BEHIND_HAND_M;
            (hand + turned.rotate(Vec3::new(0.0, 0.0, -ahead)), turned)
        }
        CarriedAt::Raised if kind == StandIn::Person => {
            let over_hand = Vec3::Y * (thing.y * (0.5 - HELD_AT));
            (raised_hand_of(h) + over_hand, Quat::IDENTITY)
        }
        CarriedAt::Raised => return None,
        CarriedAt::Head => (hat(h), Quat::IDENTITY),
        CarriedAt::Legs => (Vec3::new(0.0, h * 0.26, 0.0), Quat::IDENTITY),
        CarriedAt::Around => (Vec3::new(0.0, h * 0.5, 0.0), Quat::IDENTITY),
        CarriedAt::Hull(_) => return None,
    })
}

/// The turn that takes up to `out`, a unit direction.
pub(crate) fn facing_out(out: Vec3) -> Quat {
    let axis = Vec3::Y.cross(out);
    if axis.length() < 1e-4 {
        // Straight up or straight down: a mark looks the same either way.
        return Quat::IDENTITY;
    }
    Quat::from_axis_angle(
        axis.normalize_or(Vec3::X),
        Vec3::Y.dot(out).clamp(-1.0, 1.0).acos(),
    )
}

/// Where to draw a thing that `by` has, at its real size: on their figure as
/// the snapshot has it. `None` while they are not drawn on their feet.
pub(crate) fn placed_on(
    snapshot: &Snapshot,
    by: NetId,
    at: CarriedAt,
    (thing, hangs): (Vec3, bool),
) -> Option<Transform> {
    let index = snapshot
        .entities
        .binary_search_by_key(&by, |entity| entity.id)
        .ok()?;
    let holder: &ReplicatedEntity = snapshot.entities.get(index)?;
    let Appearance::Figure {
        kind,
        size,
        ground_drop,
        ..
    } = &holder.appearance
    else {
        return None;
    };
    if let CarriedAt::Hull(place) = at {
        let held = holder.transform;
        return Some(Transform {
            translation: held.translation + held.rotation.rotate(place.at_m()).as_dvec3(),
            rotation: held.rotation * facing_out(place.out()),
            scale: thing,
        });
    }
    let (offset, turned) = on_figure(*kind, *size, at, (thing, hangs))?;
    let offset = offset - Vec3::new(0.0, *ground_drop, 0.0);
    let rotation = holder.transform.rotation;
    Some(Transform {
        translation: holder.transform.translation + rotation.rotate(offset).as_dvec3(),
        rotation: rotation * turned,
        scale: thing,
    })
}

/// The light of a torch that is drawn at `placed` and lights `reach_m`
/// metres ahead of whoever holds it.
pub(crate) fn torch_light(placed: &Transform, reach_m: f32) -> LightDesc {
    let front: DVec3 = placed
        .rotation
        .rotate(Vec3::new(0.0, 0.0, -placed.scale.z * 0.5 - 0.02))
        .as_dvec3();
    LightDesc {
        kind: LightKind::Spot {
            power_lumens: TORCH_LUMENS,
            range_m: reach_m,
            outer_angle_rad: TORCH_CONE_RAD,
        },
        color: TORCH_COLOR,
        transform: Transform {
            translation: placed.translation + front,
            rotation: placed.rotation,
            scale: Vec3::ONE,
        },
        shadows_to_m: 0.0,
        mask: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BUILD: Vec3 = Vec3::new(0.54, 1.8, 0.29);
    const BAT: Vec3 = Vec3::new(0.06, 0.06, 0.8);

    #[test]
    fn a_bat_goes_with_the_arm() {
        let of = |kind| on_figure(kind, BUILD, CarriedAt::Hand, (BAT, false)).unwrap();
        let (carried, held) = of(StandIn::Person);
        // Its far end shows beside the shoulder, for whoever looks from behind.
        let far_end = carried + held.rotate(Vec3::Z * (-BAT.z * 0.5));
        assert!(far_end.x > BUILD.x * 0.5 + 0.1, "{far_end:?}");
        let (struck, along) = of(StandIn::Striking);
        let (guarding, _) = of(StandIn::Guarding);
        // Ahead of the fist in a blow, and above the forearm in a guard.
        assert!(struck.z < carried.z - 0.5 && struck.y > carried.y);
        assert_eq!(along, Quat::IDENTITY);
        assert!(guarding.y > BUILD.y && guarding.z > struck.z);
        assert!(on_figure(StandIn::Car, BUILD, CarriedAt::Hand, (BAT, false)).is_none());
    }

    #[test]
    fn a_bag_hangs_from_the_hand() {
        let bag = Vec3::new(0.13, 0.46, 0.28);
        let of = |hangs| on_figure(StandIn::Person, BUILD, CarriedAt::Hand, (bag, hangs)).unwrap();
        let ((hung, turned), (held, _)) = (of(true), of(false));
        assert!(hung.y < held.y - 0.15 && hung.y > bag.y * 0.5, "{hung:?}");
        assert_eq!(turned, Quat::IDENTITY);
    }

    #[test]
    fn a_golf_club_reaches_down_to_the_ground() {
        let club = Vec3::new(0.1, 0.014, 1.05);
        let (middle, turned) =
            on_figure(StandIn::Person, BUILD, CarriedAt::Down, (club, false)).unwrap();
        let head = middle + turned.rotate(Vec3::Z * (-club.z * 0.5));
        assert!(head.y.abs() < 0.02 && head.z < -0.2, "{head:?}");
    }

    #[test]
    fn an_ice_cream_is_held_up_before_the_shoulder() {
        let cone = Vec3::new(0.08, 0.2, 0.08);
        let at = |kind| on_figure(kind, BUILD, CarriedAt::Raised, (cone, false));
        let (middle, turned) = at(StandIn::Person).unwrap();
        assert!(
            (1.1..1.6).contains(&middle.y) && middle.z < -0.1,
            "{middle:?}"
        );
        assert_eq!(turned, Quat::IDENTITY);
        assert!(at(StandIn::Guarding).is_none());
    }

    #[test]
    fn what_someone_has_is_drawn_only_where_they_are_drawn() {
        let holder = |appearance| Snapshot {
            tick: 1,
            entities: vec![ReplicatedEntity {
                id: NetId(4),
                transform: Transform::from_translation(DVec3::new(10.0, 0.0, 0.0)),
                appearance,
                guise: None,
            }],
        };
        let figure = holder(Appearance::Figure {
            kind: StandIn::Person,
            size: BUILD,
            color: [1.0; 4],
            ground_drop: 0.0,
            dents: ow_session::Dents::NONE,
        });
        let hat = Vec3::new(0.34, 0.1, 0.34);
        let placed = placed_on(&figure, NetId(4), CarriedAt::Head, (hat, false)).unwrap();
        assert!((placed.translation.x - 10.0).abs() < 1e-6 && placed.translation.y > 1.7);
        assert_eq!(placed.scale, hat);
        assert!(placed_on(&figure, NetId(5), CarriedAt::Head, (hat, false)).is_none());
        let hidden = holder(Appearance::Hidden);
        assert!(placed_on(&hidden, NetId(4), CarriedAt::Head, (hat, false)).is_none());
    }
}
