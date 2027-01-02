//! Level crossings: where roads go over the tracks of the trains, when they
//! close, and the gates, lights and bells beside them.

use super::super::traffic::car_transform;
use crate::spawn_replicated;
use ow_built::{BuiltTile, FittingKind, RoadKind};
use ow_entity::{Entity, World};
use ow_geo::{Geodetic, LocalFrame, TileId};
use ow_math::{DVec3, Quat, Transform, Vec3};
use ow_port_physics::{BodyDesc, BodyId, BodyKind, ColliderDesc, PhysicsPort, Shape};
use ow_session::{Appearance, StandIn};
use std::collections::BTreeMap;

/// How much higher than the track a road may be where it goes over it on the
/// level, in metres.
const LEVEL_M: f64 = 2.0;
/// How far from the place a road crosses one track the other tracks of the
/// same crossing are, in metres, and its gates.
const SAME_CROSSING_M: f64 = 32.0;
const GATE_WITHIN_M: f64 = 34.0;
/// How near to a player a gate is put up, and how far from all of them it is
/// taken down again, in metres.
const SHOWN_WITHIN_M: (f64, f64) = (260.0, 330.0);
/// How far aslant a road is at most taken to cross a track: the sine of the
/// angle between them.
const SLANT_LEAST: f64 = 0.4;
/// The post of a gate with its lights: width, height and depth, in metres.
const POST_M: Vec3 = Vec3::new(1.5, 4.0, 0.6);
/// How thick the post itself is, in metres.
const POST_THICK_M: f32 = 0.16;
/// How high the arm turns, how thick it is and how long it may be, in metres.
const ARM_HIGH_M: f64 = 1.05;
const ARM_THICK_M: (f32, f32) = (0.11, 0.05);
const ARM_LONG_M: (f64, f64) = (3.0, 9.0);
/// How far the arm stands off the level when it is up, in radians.
const ARM_UP_RAD: f64 = 1.45;
/// How long an arm takes to come down or go up, in seconds.
const ARM_TAKES_S: f64 = 6.0;
/// How long the lights flash before the arm starts to come down, in seconds.
const WARNS_S: f64 = 3.0;
/// How long each of the two lights is lit, in seconds.
const FLASH_S: f64 = 0.55;
/// Where cars wait: how far from the post into the road, in metres.
const LANE_ASIDE_M: f64 = 2.6;
/// How far apart the places are at which cars see that a crossing is closed,
/// in metres: less than a car is wide with what it keeps clear of.
const LANE_STEP_M: f64 = 2.5;

/// The lights of a crossing: none, the left one or the right one.
const DARK: [f32; 4] = [0.0, 0.0, 0.0, 1.0];
const LEFT: [f32; 4] = [1.0, 0.0, 0.0, 1.0];
const RIGHT: [f32; 4] = [0.0, 1.0, 0.0, 1.0];

/// The gate at one side of a crossing.
struct Gate {
    /// The foot of its post.
    place: Geodetic,
    /// The compass direction of the cars that wait at it, in radians.
    heading_rad: f64,
    arm_m: f64,
    /// How long its crossing has been closed, in seconds, if it is.
    closed_s: Option<f64>,
    /// How far down its arm is, 0 to 1.
    down: f64,
    shown: Option<Shown>,
}

struct Shown {
    post: Entity,
    arm: Entity,
    body: Option<BodyId>,
    color: [f32; 4],
}

/// Where a road goes over a track.
#[derive(Debug, Clone, Copy)]
struct Place {
    /// Where the middle of the road goes over the middle of the track.
    at: DVec3,
    /// Which way the track goes there, with a length of 1.
    along: DVec3,
    /// How far along the track from the middle the road reaches, in metres.
    reach_m: f64,
}

impl Place {
    /// Places on the track from the one side of the road to the other, so that
    /// there is one in every lane.
    fn over_the_road(self) -> impl Iterator<Item = DVec3> {
        let to_each_side = (self.reach_m / LANE_STEP_M).ceil() as i32;
        (-to_each_side..=to_each_side)
            .map(move |step| self.at + self.along * (f64::from(step) * LANE_STEP_M))
    }
}

/// The crossings of a tile.
#[derive(Default)]
struct Laid {
    places: Vec<Place>,
    gates: Vec<Gate>,
}

/// Every level crossing there is.
#[derive(Default)]
pub(super) struct Crossings {
    by_tile: BTreeMap<TileId, Laid>,
    /// The places where a road crosses a track that a train is on or soon
    /// will be, and whether one is there.
    closed: Vec<(Place, bool)>,
    seconds: f64,
}

fn ecef(longitude_deg: f64, latitude_deg: f64, height_m: f32) -> DVec3 {
    Geodetic::from_degrees(latitude_deg, longitude_deg, f64::from(height_m)).to_ecef()
}

/// The ways of the cars of a tile, and whether they pass a gate.
fn is_driven(kind: RoadKind) -> bool {
    matches!(
        kind,
        RoadKind::Major | RoadKind::Minor | RoadKind::Residential | RoadKind::Service
    )
}

/// Where a road, given by two of its points, crosses a track.
fn meets((a, b): (DVec3, DVec3), (c, d): (DVec3, DVec3)) -> Option<DVec3> {
    let up = a.normalize_or(DVec3::Y);
    let (road, track) = (b - a, d - c);
    let turn = road.cross(track).dot(up);
    if turn.abs() < 1e-6 {
        return None;
    }
    let along_road = (c - a).cross(track).dot(up) / turn;
    let along_track = (c - a).cross(road).dot(up) / turn;
    let is_on = |along: f64| (0.0..=1.0).contains(&along);
    let on_track = c + track * along_track;
    let above_m = (a + road * along_road - on_track).dot(up).abs();
    (is_on(along_road) && is_on(along_track) && above_m < LEVEL_M).then_some(on_track)
}

fn pairs(points: &[DVec3]) -> impl Iterator<Item = (DVec3, DVec3)> + '_ {
    points.windows(2).filter_map(|pair| match pair {
        [a, b] => Some((*a, *b)),
        _ => None,
    })
}

impl Laid {
    /// The crossings of a tile whose trains run along `tracks`.
    fn of(tile: &BuiltTile, tracks: &[Vec<DVec3>]) -> Self {
        let around = |points: &[DVec3]| {
            let (low, high) = points.iter().fold(
                (DVec3::splat(f64::MAX), DVec3::splat(f64::MIN)),
                |(low, high), at| (low.min(*at), high.max(*at)),
            );
            ((low + high) * 0.5, low.distance(high) * 0.5)
        };
        let roads: Vec<(Vec<DVec3>, f32)> = tile
            .roads
            .iter()
            .filter(|road| is_driven(road.kind))
            .map(|road| {
                let points = road
                    .points
                    .iter()
                    .map(|p| ecef(p.point.longitude_deg, p.point.latitude_deg, p.height_m));
                (points.collect(), road.width_m)
            })
            .collect();
        let mut places = Vec::new();
        let mut crossing = Vec::new();
        for track in tracks {
            let (middle, reach_m) = around(track);
            for (road, width_m) in &roads {
                let (its_middle, its_reach_m) = around(road);
                if middle.distance(its_middle) > reach_m + its_reach_m {
                    continue;
                }
                for (a, b) in pairs(road) {
                    let met =
                        pairs(track).filter_map(|(c, d)| Some((meets((a, b), (c, d))?, d - c)));
                    for (at, along) in met {
                        let along = along.normalize_or(DVec3::X);
                        // A road that crosses aslant is over the track for longer.
                        let slant = along.cross((b - a).normalize_or(DVec3::X)).length();
                        places.push(Place {
                            at,
                            along,
                            reach_m: f64::from(*width_m) * 0.5 / slant.max(SLANT_LEAST),
                        });
                        crossing.push(((a, b), *width_m, at));
                    }
                }
            }
        }
        let gates = tile
            .standing
            .iter()
            .filter(|thing| thing.kind == FittingKind::CrossingGate)
            .filter_map(|thing| {
                let place = Geodetic::from_degrees(
                    thing.point.latitude_deg,
                    thing.point.longitude_deg,
                    f64::from(thing.base_m),
                );
                let post = place.to_ecef();
                let ((a, b), width_m, at) = crossing.iter().copied().min_by(|one, other| {
                    let off = |((a, b), _, at): &((DVec3, DVec3), f32, DVec3)| {
                        super::off_line(post, *a, *b) + at.distance(post) * 0.1
                    };
                    off(one).total_cmp(&off(other))
                })?;
                if at.distance(post) > GATE_WITHIN_M {
                    return None;
                }
                let way = if (at - post).dot(b - a) >= 0.0 {
                    b - a
                } else {
                    a - b
                };
                let way = LocalFrame::at(place).direction_to_local(way);
                Some(Gate {
                    place,
                    heading_rad: way.x.atan2(-way.z),
                    // To the middle of the road.
                    arm_m: (super::off_line(post, a, b).max(f64::from(width_m) * 0.5))
                        .clamp(ARM_LONG_M.0, ARM_LONG_M.1),
                    closed_s: None,
                    down: 0.0,
                    shown: None,
                })
            })
            .collect();
        Self { places, gates }
    }
}

impl Gate {
    /// Where the arm turns and how it is turned.
    fn arm(&self) -> Transform {
        let up_m = Geodetic {
            height_m: self.place.height_m + ARM_HIGH_M,
            ..self.place
        };
        let mut transform = car_transform(up_m, self.heading_rad, 0.0);
        let turned = -ARM_UP_RAD * (1.0 - self.down);
        transform.rotation = transform.rotation * Quat::from_rotation_z(turned as f32);
        transform
    }

    fn put_up(&mut self, world: &mut World, physics: &mut dyn PhysicsPort) {
        let transform = car_transform(self.place, self.heading_rad, 0.0);
        let figure = |kind, size, color| Appearance::Figure {
            kind,
            size,
            color,
            ground_drop: 0.0,
            dents: ow_session::Dents::NONE,
        };
        let (post, _) = spawn_replicated(
            world,
            transform,
            figure(StandIn::CrossingSignal, POST_M, DARK),
        );
        let arm_m = Vec3::new(self.arm_m as f32, ARM_THICK_M.0, ARM_THICK_M.1);
        let (arm, _) = spawn_replicated(
            world,
            self.arm(),
            figure(StandIn::CrossingArm, arm_m, [0.8, 0.8, 0.8, 1.0]),
        );
        let body = physics
            .capabilities()
            .collisions
            .then(|| physics.create_body(BodyDesc::new(BodyKind::Static, transform)))
            .and_then(Result::ok);
        if let Some(body) = body {
            let half_m = Vec3::new(POST_THICK_M, POST_M.y, POST_THICK_M) * 0.5;
            let mut collider = ColliderDesc::new(Shape::Cuboid {
                half_extents_m: half_m,
            });
            collider.offset_m = Vec3::new(0.0, half_m.y, 0.0);
            let _ = physics.add_collider(body, collider);
        }
        self.shown = Some(Shown {
            post,
            arm,
            body,
            color: DARK,
        });
    }

    fn take_down(&mut self, world: &mut World, physics: &mut dyn PhysicsPort) {
        if let Some(shown) = self.shown.take() {
            world.despawn(shown.post);
            world.despawn(shown.arm);
            if let Some(body) = shown.body {
                let _ = physics.remove_body(body);
            }
        }
    }
}

impl Crossings {
    /// Notes the crossings of a tile that has arrived.
    pub(super) fn lay(&mut self, tile: &BuiltTile, tracks: &[Vec<DVec3>]) {
        self.by_tile.insert(tile.id, Laid::of(tile, tracks));
    }

    /// Forgets those of a tile that has gone.
    pub(super) fn lift(&mut self, tile: TileId, world: &mut World, physics: &mut dyn PhysicsPort) {
        for mut gate in self
            .by_tile
            .remove(&tile)
            .into_iter()
            .flat_map(|laid| laid.gates)
        {
            gate.take_down(world, physics);
        }
    }

    /// Where roads cross the tracks.
    pub(super) fn places(&self) -> impl Iterator<Item = DVec3> + '_ {
        self.by_tile
            .values()
            .flat_map(|laid| laid.places.iter().map(|place| place.at))
    }

    /// Closes the crossings that trains are about to come to: `reached` says
    /// whether one is, and whether a train is there.
    pub(super) fn close(&mut self, reached: impl Fn(DVec3) -> Option<bool>) {
        let all = || self.by_tile.values().flat_map(|laid| &laid.places);
        let nearing: Vec<(DVec3, bool)> = all()
            .filter_map(|place| Some((place.at, reached(place.at)?)))
            .collect();
        // Whoever waits at a crossing waits before all of its tracks.
        self.closed = all()
            .filter_map(|place| {
                let is_taken = nearing
                    .iter()
                    .any(|(there, taken)| *taken && *there == place.at);
                nearing
                    .iter()
                    .any(|(there, _)| there.distance(place.at) < SAME_CROSSING_M)
                    .then_some((*place, is_taken))
            })
            .collect();
    }

    /// Where cars must not go, and whether a train is there.
    pub(super) fn closed(&self) -> impl Iterator<Item = (Geodetic, bool)> + '_ {
        let gates = self
            .by_tile
            .values()
            .flat_map(|laid| &laid.gates)
            .filter(|gate| gate.closed_s.is_some())
            .flat_map(|gate| {
                let lanes = ((gate.arm_m - LANE_ASIDE_M).max(0.0) / LANE_STEP_M) as u32;
                (0..=lanes).map(move |lane| {
                    let aside_m = LANE_ASIDE_M + f64::from(lane) * LANE_STEP_M;
                    let (place, heading_rad) = (gate.place, gate.heading_rad);
                    let into_road = super::super::trams::moved(place, heading_rad, 0.0, -aside_m);
                    (into_road, false)
                })
            });
        let places = self.closed.iter().flat_map(|(place, taken)| {
            place
                .over_the_road()
                .map(|at| (Geodetic::from_ecef(at), *taken))
        });
        places.chain(gates)
    }

    /// How many gates there are and how many of them are closed.
    pub(super) fn count(&self) -> (usize, usize) {
        let gates = || self.by_tile.values().flat_map(|laid| &laid.gates);
        let closed = gates().filter(|gate| gate.closed_s.is_some()).count();
        (gates().count(), closed)
    }

    /// Lowers and raises the arms, flashes the lights, and puts up the gates
    /// that are near a player.
    pub(super) fn step(
        &mut self,
        dt: f64,
        watchers: &[DVec3],
        world: &mut World,
        physics: &mut dyn PhysicsPort,
    ) {
        self.seconds += dt;
        let is_left = (self.seconds / FLASH_S).rem_euclid(2.0) < 1.0;
        let closed = &self.closed;
        for gate in self.by_tile.values_mut().flat_map(|laid| &mut laid.gates) {
            let at = gate.place.to_ecef();
            let is_closed = closed
                .iter()
                .any(|(place, _)| place.at.distance(at) < GATE_WITHIN_M);
            gate.closed_s = is_closed.then(|| gate.closed_s.unwrap_or(0.0) + dt);
            let was = gate.down;
            let lowers = gate.closed_s.is_some_and(|closed_s| closed_s > WARNS_S);
            let step = if lowers { dt } else { -dt } / ARM_TAKES_S;
            if lowers || !is_closed {
                gate.down = (gate.down + step).clamp(0.0, 1.0);
            }
            let away_m = watchers
                .iter()
                .map(|eye| eye.distance(at))
                .fold(f64::MAX, f64::min);
            if gate.shown.is_none() && away_m < SHOWN_WITHIN_M.0 {
                gate.put_up(world, physics);
            } else if away_m > SHOWN_WITHIN_M.1 {
                gate.take_down(world, physics);
            }
            let arm = gate.arm();
            let Some(shown) = &mut gate.shown else {
                continue;
            };
            if gate.down != was
                && let Some(transform) = world.get_mut::<Transform>(shown.arm)
            {
                *transform = arm;
            }
            let color = match (is_closed, is_left) {
                (false, _) => DARK,
                (true, true) => LEFT,
                (true, false) => RIGHT,
            };
            if color != shown.color {
                shown.color = color;
                if let Some(Appearance::Figure { color: shows, .. }) =
                    world.get_mut::<Appearance>(shown.post)
                {
                    *shows = color;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_road_crosses_a_track_only_on_the_level() {
        let high_m = 6_371_000.0;
        let at = |east: f64, up: f64, south: f64| DVec3::new(east, high_m + up, south);
        let track = (at(0.0, 0.0, -50.0), at(0.0, 0.0, 50.0));
        let road = (at(-20.0, 0.3, 10.0), at(20.0, 0.3, 10.0));
        let met = meets(road, track).unwrap();
        assert!(met.distance(at(0.0, 0.0, 10.0)) < 1e-6);
        let bridge = (at(-20.0, 6.0, 10.0), at(20.0, 6.0, 10.0));
        assert!(meets(bridge, track).is_none());
        let beside = (at(5.0, 0.0, 10.0), at(20.0, 0.0, 10.0));
        assert!(meets(beside, track).is_none());
    }
}
