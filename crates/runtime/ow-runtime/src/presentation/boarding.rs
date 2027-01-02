//! Getting into a car and out of it.
//!
//! The server takes whoever gets into a closed car out of sight at once, and puts whoever gets
//! out beside it. Here they are seen to sit down in it and to come out of it.

use super::{DRIVER_M, Drawn, Presenter, SITS_TALL, on};
use crate::body::Body;
use crate::car_mesh::{self, driver_in};
use crate::primitives::part_in_place;
use ow_math::{DVec3, Quat, Transform, Vec3};
use ow_port_render::MeshData;
use ow_session::{Appearance, Dents, NetId, Snapshot, StandIn};
use ow_vehicles::{Build, Held, car_part};
use std::collections::{BTreeMap, BTreeSet};

/// How long after the door of a car begins to open somebody begins to get in or out, and after
/// how long they are in, in seconds.
const OPENS_FIRST_S: f64 = 0.2;
const IS_IN_S: f64 = 0.82;
/// From when to when the door opens, and from when to when it shuts, in seconds.
const OPENS_S: (f64, f64) = (0.0, 0.28);
const SHUTS_S: (f64, f64) = (0.78, 1.02);
/// How far a door stands open, in radians.
const OPEN_RAD: f32 = 1.05;
/// How far from the seat somebody is at most who gets in or out, in metres: no nearer than the
/// server lets them get in from.
const REACHES_M: f64 = 3.6;
/// How far beside the car somebody stands who gets in, and how far behind the seat, out of the
/// way of the door, in metres.
const BESIDE_M: f32 = 0.45;
const BEHIND_M: f32 = 0.3;
/// How fast somebody hurries to the door, in metres per second, and from how far away they do.
const HURRIES_M_S: f64 = 4.5;
const HURRIES_FROM_M: f64 = 0.6;

/// How far over the seat somebody is drawn, in metres, so that their feet do not show under
/// the car.
const OVER_SEAT_M: f32 = 0.06;

/// Somebody who gets into a car or out of it.
#[derive(Debug, Clone, Copy)]
struct Boards {
    car: NetId,
    /// Whether it is the right seat, and whether nobody drove the car before.
    on_right: bool,
    drives: bool,
    /// Whether they get out.
    gets_out: bool,
    /// How they were when they began to get in.
    body: Body,
    door: Option<Door>,
    /// How long they go to the door first, in seconds.
    hurries_s: f64,
    /// How long ago the door began to open, in seconds: less than nothing before it does.
    since_s: f64,
}

/// A door that swings open and shut.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Door {
    /// Which part of the car it is.
    pub(super) part: usize,
    /// Where its hinges are, from where the car is said to be.
    hinge: Vec3,
}

/// Who gets into cars and out of them, and who was out of sight when the scene was drawn last.
#[derive(Debug, Default)]
pub(super) struct Boarding {
    under_way: BTreeMap<NetId, Boards>,
    hidden: BTreeSet<NetId>,
    /// Who has come into sight again and is not drawn yet.
    comes_out: BTreeSet<NetId>,
}

impl Boarding {
    /// Whether the driver of a car is still on their way into it.
    pub(super) fn is_entered(&self, car: NetId) -> bool {
        (self.under_way.values())
            .any(|it| it.car == car && it.drives && !it.gets_out && it.since_s < IS_IN_S)
    }

    /// The door of a car that swings, once somebody is there to open it.
    pub(super) fn door_of(&self, car: NetId) -> Option<Door> {
        (self.under_way.values())
            .find(|it| it.car == car && it.since_s >= 0.0)
            .and_then(|it| it.door)
    }

    /// Where the door of a car that swings is by now, from where it is when it is shut.
    pub(super) fn swing_of(&self, car: NetId) -> Option<Transform> {
        let it = self.under_way.values().find(|it| it.car == car)?;
        let door = it.door?;
        let share = |(from, to): (f64, f64)| {
            let along = ((it.since_s - from) / (to - from)).clamp(0.0, 1.0) as f32;
            along * along * (3.0 - 2.0 * along)
        };
        let open = share(OPENS_S) - share(SHUTS_S);
        let side = if door.part == car_part::LEFT_DOOR {
            -1.0
        } else {
            1.0
        };
        let turned = Quat::from_rotation_y(side * open * OPEN_RAD);
        let at = door.hinge - turned.rotate(door.hinge);
        Some(Transform::from_translation(at.as_dvec3()).with_rotation(turned))
    }
}

/// The door of a car on one side, if it still has it and it does not hang loose, and where it
/// is hinged: at its front.
fn door_on(car: &Drawn, on_right: bool) -> Option<Door> {
    let Appearance::Figure {
        kind,
        size,
        ground_drop,
        dents,
        ..
    } = &car.appearance
    else {
        return None;
    };
    let part = if on_right {
        car_part::RIGHT_DOOR
    } else {
        car_part::LEFT_DOOR
    };
    if kind.build() != Some(Build::Car) || dents.parts().held(part) != Held::Fast {
        return None;
    }
    let mesh = door_mesh((*size, [1.0; 4], *ground_drop), *dents, part);
    let hinge = (mesh.positions.iter())
        .map(|at| Vec3::from_array(*at))
        .min_by(|a, b| a.z.total_cmp(&b.z))?;
    Some(Door { part, hinge })
}

/// The mesh of a door of a car, where it is when it is shut. The size, the colour and how far
/// the ground is below where the car is said to be are the car's.
pub(super) fn door_mesh(car: (Vec3, [f32; 4], f32), dents: Dents, part: usize) -> MeshData {
    let (mut mesh, middle) = part_in_place(Build::Car, car, dents.of_part(part));
    for at in &mut mesh.positions {
        *at = (Vec3::from_array(*at) + middle).to_array();
    }
    mesh
}

/// Where whoever sits in a front seat of a car is, from where the car is said to be.
fn front_seat(car: &Drawn, on_right: bool) -> Option<Transform> {
    let Appearance::Figure {
        kind,
        size,
        ground_drop,
        ..
    } = &car.appearance
    else {
        return None;
    };
    let mut seat = car_mesh::driver_at(*kind, *size, -*ground_drop)
        .or_else(|| driver_in(*size, -*ground_drop, SITS_TALL * DRIVER_M))?;
    if (seat.translation.x > 0.0) != on_right {
        seat.translation.x = -seat.translation.x;
    }
    Some(seat)
}

/// Where somebody stands who is about to get in by a front door, as high above the road as they
/// stand now.
fn beside_door(car: &Drawn, on_right: bool, now: DVec3) -> Option<DVec3> {
    let Appearance::Figure { size, .. } = &car.appearance else {
        return None;
    };
    let seat = front_seat(car, on_right)?.translation.as_vec3();
    let placed = &car.transform;
    let from_car = (now - placed.translation).as_vec3();
    let height_m = placed.rotation.inverse().rotate(from_car).y;
    let aside_m = (size.x / 2.0 + BESIDE_M).copysign(seat.x);
    Some(placed.transform_point(Vec3::new(aside_m, height_m, seat.z + BEHIND_M)))
}

impl Presenter {
    /// The front seat of a car that is near enough to a place to get in or out of there: the
    /// car, and whether that is the right seat.
    fn seat_near(&self, at: DVec3) -> Option<(NetId, bool)> {
        let seats = self.drawn.iter().flat_map(|(id, car)| {
            let is_near = car.transform.translation.distance(at) < REACHES_M * 3.0;
            [false, true].into_iter().filter_map(move |on_right| {
                let seat = front_seat(car, on_right).filter(|_| is_near)?;
                let away_m = on(&car.transform, &seat).translation.distance(at);
                Some((away_m, (*id, on_right)))
            })
        });
        seats
            .filter(|(away_m, _)| *away_m < REACHES_M)
            .min_by(|(a, _), (b, _)| a.total_cmp(b))
            .map(|(_, seat)| seat)
    }

    /// Somebody begins to get into the car whose seat they stand beside, or out of it.
    fn begins(&mut self, id: NetId, body: Body, gets_out: bool) {
        if body.kind != StandIn::Person || self.is_within {
            return;
        }
        let Some((car, on_right)) = self.seat_near(body.at.translation) else {
            return;
        };
        let Some(seen) = self.drawn.get(&car) else {
            return;
        };
        let door = door_on(seen, on_right);
        // Whoever gets into a car that nobody drives drives it, by whichever door they came.
        let drives = !seen.is_driven();
        let away_m = beside_door(seen, on_right, body.at.translation)
            .map(|there| there.distance(body.at.translation))
            .filter(|away_m| !gets_out && *away_m > HURRIES_FROM_M);
        let hurries_s = away_m.unwrap_or(0.0) / HURRIES_M_S;
        let boards = Boards {
            car,
            on_right,
            drives,
            gets_out,
            body,
            door,
            hurries_s,
            since_s: -hurries_s,
        };
        self.boarding.under_way.insert(id, boards);
    }

    /// Sees who begins to get into a car or out of it, and how far everybody is who does.
    pub(super) fn board(&mut self, snapshot: &Snapshot) {
        let (since_s, drawn) = (self.since_s, &self.drawn);
        self.boarding.under_way.retain(|_, it| {
            it.since_s += since_s;
            it.since_s < SHUTS_S.1 && drawn.contains_key(&it.car)
        });
        for entity in &snapshot.entities {
            let id = entity.id;
            let is_hidden = entity.appearance == Appearance::Hidden;
            let was_hidden = self.boarding.hidden.contains(&id);
            if is_hidden && !was_hidden {
                self.boarding.hidden.insert(id);
                if let Some(body) = self.people.body_of(id) {
                    self.begins(id, body, false);
                }
            } else if was_hidden && !is_hidden {
                self.boarding.hidden.remove(&id);
                self.boarding.comes_out.insert(id);
            }
        }
    }

    /// Where somebody is while they get into a car or begin to get out of it, if they do.
    pub(super) fn boards(&mut self, id: NetId, now: Option<Body>) -> Option<Body> {
        if let Some(body) = now
            && self.boarding.comes_out.remove(&id)
        {
            self.begins(id, body, true);
        }
        let it = self.boarding.under_way.get(&id)?;
        let is_first = it.since_s < OPENS_FIRST_S;
        let body = match now {
            // Who gets out sits until the door is open.
            Some(body) if it.gets_out && is_first => body,
            None if !it.gets_out && is_first => {
                return Some(hurrying(it, self.drawn.get(&it.car)?));
            }
            None if !it.gets_out && it.since_s < IS_IN_S => it.body,
            _ => return None,
        };
        let car = self.drawn.get(&it.car)?;
        let seat = front_seat(car, it.on_right)?;
        Some(sitting(body, on(&car.transform, &seat)))
    }
}

/// Somebody on their way to the door of a car, or who waits beside it until it is open.
fn hurrying(it: &Boards, car: &Drawn) -> Body {
    let from = it.body.at.translation;
    let there = beside_door(car, it.on_right, from).filter(|_| it.hurries_s > 0.0);
    let Some(there) = there else {
        return it.body;
    };
    let along = (1.0 + it.since_s / it.hurries_s).clamp(0.0, 1.0);
    // They end up facing as the car does, as they will sit in it.
    let turned = it
        .body
        .at
        .rotation
        .slerp(car.transform.rotation, along as f32);
    Body {
        at: Transform {
            translation: from.lerp(there, along),
            rotation: turned,
            ..it.body.at
        },
        ..it.body
    }
}

/// Somebody on a seat whose feet are as far under it as those of whoever drives.
fn sitting(body: Body, seat: Transform) -> Body {
    let up = seat.rotation.rotate(Vec3::Y * OVER_SEAT_M);
    Body {
        at: Transform {
            translation: seat.translation + up.as_dvec3(),
            scale: body.at.scale,
            ..seat
        },
        kind: StandIn::Riding,
        drop_m: 0.0,
        ..body
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullRender;
    use ow_session::ReplicatedEntity;

    const PERSON: NetId = NetId(1);
    const CAR: NetId = NetId(2);

    fn seen(beside_m: f64, look: Appearance) -> Snapshot {
        let size = Vec3::new(1.8, 1.45, 4.4);
        let entity = |id, at: DVec3, appearance| ReplicatedEntity {
            id,
            transform: Transform::from_translation(at),
            appearance,
            guise: None,
        };
        let car = Appearance::Figure {
            kind: StandIn::Car,
            size,
            color: [0.5, 0.1, 0.1, 1.0],
            ground_drop: 0.5,
            dents: Dents::NONE,
        };
        Snapshot {
            tick: 0,
            entities: vec![
                entity(PERSON, DVec3::new(beside_m, 0.4, 0.0), look),
                entity(CAR, DVec3::ZERO, car),
            ],
        }
    }

    fn person() -> Appearance {
        Appearance::figure(
            StandIn::Person,
            Vec3::new(0.5, 1.8, 0.4),
            [0.2, 0.3, 0.6, 1.0],
        )
    }

    /// How far to the side somebody is drawn in each of some frames of a tenth of a second.
    fn beside_m(
        (drawn, render): (&mut Presenter, &mut NullRender),
        seen: &Snapshot,
        frames: usize,
    ) -> Vec<Option<f64>> {
        (0..frames)
            .map(|_| {
                drawn.look_from(Some(DVec3::new(0.0, 2.0, 6.0)), 0.1);
                drawn.sync(seen, render).unwrap();
                let id = PERSON;
                (drawn.people.body_of(id)).map(|_| drawn.people.seen_at(id).unwrap().translation.x)
            })
            .collect()
    }

    #[test]
    fn a_driver_is_seen_to_get_in_and_out_of_a_car() {
        let (mut drawn, mut render) = (Presenter::default(), NullRender::default());
        let (stands, gone) = (seen(-1.6, person()), seen(-1.6, Appearance::Hidden));
        assert_eq!(
            beside_m((&mut drawn, &mut render), &stands, 2),
            [Some(-1.6); 2]
        );
        let goes: Vec<f64> = (beside_m((&mut drawn, &mut render), &gone, 12).into_iter())
            .map_while(|at| at)
            .collect();
        // They wait for the door, and then go further in each time, and not all at once.
        assert!((7..11).contains(&goes.len()), "{goes:?}");
        assert!(goes.is_sorted(), "{goes:?}");
        assert!(goes[0] == -1.6 && goes[goes.len() - 1] > -0.6, "{goes:?}");
        // And out again, until they stand beside it.
        let comes = beside_m((&mut drawn, &mut render), &stands, 14);
        assert!(comes[0].unwrap() > -0.6, "{comes:?}");
        assert_eq!(comes[13], Some(-1.6));
        // Who gets in from farther away goes to the door first.
        beside_m((&mut drawn, &mut render), &seen(-2.9, person()), 2);
        let gone = seen(-2.9, Appearance::Hidden);
        let goes: Vec<f64> = (beside_m((&mut drawn, &mut render), &gone, 16).into_iter())
            .map_while(|at| at)
            .collect();
        assert!((10..15).contains(&goes.len()), "{goes:?}");
        assert!(goes.is_sorted() && goes[0] < -2.0, "{goes:?}");
        // Who goes out of sight far from any car is gone at once.
        let (stands, gone) = (seen(-6.0, person()), seen(-6.0, Appearance::Hidden));
        beside_m((&mut drawn, &mut render), &stands, 2);
        assert_eq!(beside_m((&mut drawn, &mut render), &gone, 1), [None]);
    }

    #[test]
    fn the_door_on_their_side_opens_wide_and_shuts() {
        let (mut drawn, mut render) = (Presenter::default(), NullRender::default());
        beside_m((&mut drawn, &mut render), &seen(-1.6, person()), 2);
        let gone = seen(-1.6, Appearance::Hidden);
        let open_rad: Vec<Option<f32>> = (0..13)
            .map(|_| {
                beside_m((&mut drawn, &mut render), &gone, 1);
                let (_, door) = drawn.door_of(CAR, &drawn.drawn[&CAR])?;
                Some(door.rotation.y.asin() * -2.0)
            })
            .collect();
        // Its outer edge goes out to the left, and not into the car.
        let most = open_rad
            .iter()
            .flatten()
            .fold(0.0, |most, at| f32::max(most, *at));
        assert!((most - OPEN_RAD).abs() < 0.02, "{open_rad:?}");
        assert!(
            open_rad.iter().flatten().all(|at| *at > -0.01),
            "{open_rad:?}"
        );
        // Then the car is whole again.
        assert_eq!(open_rad[12], None);
        let door = drawn.boarding.door_of(CAR);
        assert_eq!(door, None);
    }
}
