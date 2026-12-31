//! What roundabouts are drawn as: the road round, the kerb of the island in it, and the kerb and
//! the pavement round it between the streets that lead to it.
//!
//! Everything else along a street is laid beside its line. The line of a small ring bends too
//! much for that, so a ring is laid by how far a place is from its middle instead.

use crate::mesh::{BuiltMesh, ROAD_LIFT_M, linear, road_color};
use crate::paint::{InTheWay, KERB_COLOR, KERB_M, Laid, PAVED_FROM_U, PAVEMENT_COLOR, Plan};
use crate::tile::{BuiltTile, Road};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::DVec3;
use std::f64::consts::{PI, TAU};

/// How far it is from one place to the next along the edge of what is laid, in metres.
const STEP_M: f64 = 0.8;
/// How wide the pavement round a ring is, with its kerb, in metres.
const WIDE_M: f64 = 3.4;
/// How far under the surface of the road the pavement is, in metres, so that it is hidden where
/// those of the streets are.
const DROP_M: f64 = 0.045;
/// How far from the edge of the road it is asked whether a place is on another, in metres.
const BESIDE_M: f64 = 0.05;
/// How many times what is left is halved to find where a street begins.
const HALVINGS: u32 = 7;

/// A place on one, by its angle against the clock from east.
#[derive(Debug, Clone, Copy)]
struct Spoke {
    /// How far round from the first it is, in metres along the edge of the road.
    along_m: f64,
    way: Plan,
    /// How high the middle of the road is there, and what it rises by inwards for each metre.
    height_m: f64,
    lean: f64,
    crown: f64,
}

/// One stretch of a ring.
struct Stretch {
    middle: Plan,
    radius_m: f64,
    half_m: f64,
    spokes: Vec<Spoke>,
}

impl Stretch {
    fn of(road: &Road, laid: &Laid, frame: &LocalFrame) -> Option<Self> {
        let round = road.round?;
        let center = round.center;
        let place = Geodetic::from_degrees(center.latitude_deg, center.longitude_deg, 0.0);
        let local = frame.to_local(place.to_ecef());
        let middle = (local.x, -local.z);
        let radius_m = f64::from(round.radius_m);
        let half_m = f64::from(road.width_m) * 0.5;
        // The angles of its points, each on from the one before.
        let mut turned: Vec<(f64, f64)> = Vec::new();
        for point in &laid.points {
            let angle = (point.at.1 - middle.1).atan2(point.at.0 - middle.0);
            let last = turned.last().map_or(angle, |(last, _)| *last);
            let on = (angle - last + PI).rem_euclid(TAU) - PI;
            turned.push((last + on, point.along_m));
        }
        let ((first, _), (last, _)) = (*turned.first()?, *turned.last()?);
        let long_m = (last - first).max(0.0) * (radius_m + half_m);
        let steps = (long_m / STEP_M).ceil().max(1.0) as u32;
        let spokes = (0..=steps).filter_map(|step| {
            let angle = first + (last - first) * f64::from(step) / f64::from(steps);
            let along_m = turned
                .windows(2)
                .find_map(|pair| match pair {
                    [a, b] if angle <= b.0 && b.0 > a.0 => {
                        Some(a.1 + (b.1 - a.1) * ((angle - a.0) / (b.0 - a.0)).max(0.0))
                    }
                    _ => None,
                })
                .unwrap_or_else(|| laid.length_m());
            let point = laid.at(along_m)?;
            let (sin, cos) = angle.sin_cos();
            Some(Spoke {
                along_m: angle.rem_euclid(TAU) * (radius_m + half_m),
                way: (cos, sin),
                height_m: point.height_m,
                lean: point.lean,
                crown: point.crown,
            })
        });
        Some(Self {
            middle,
            radius_m,
            half_m,
            spokes: spokes.collect(),
        })
    }

    /// The place on a spoke so many metres from the middle, and how high the road is there.
    fn at(&self, spoke: &Spoke, away_m: f64) -> (Plan, f64) {
        let in_m = (self.radius_m - away_m).clamp(-self.half_m, self.half_m);
        let crown_m = spoke.crown * (self.half_m - in_m.abs());
        (
            (
                self.middle.0 + spoke.way.0 * away_m,
                self.middle.1 + spoke.way.1 * away_m,
            ),
            spoke.height_m + spoke.lean * in_m + crown_m,
        )
    }

    /// From where to where the pavement goes on a spoke, in metres from the middle: past the
    /// edge of a street that begins there, or up to one.
    fn paved(&self, spoke: &Spoke, own: usize, way: &InTheWay) -> Option<(f64, f64)> {
        let edge_m = self.radius_m + self.half_m;
        let clear = |away_m: f64| way.clear(self.at(spoke, away_m), own, 0.0);
        let (inner_m, outer_m) = (edge_m + BESIDE_M, edge_m + WIDE_M);
        let ends = |mut on_m: f64, mut off_m: f64| {
            for _ in 0..HALVINGS {
                let between_m = (on_m + off_m) * 0.5;
                if clear(between_m) {
                    on_m = between_m;
                } else {
                    off_m = between_m;
                }
            }
            on_m
        };
        match (clear(inner_m), clear(outer_m)) {
            (true, true) => Some((edge_m, outer_m)),
            (true, false) => Some((edge_m, ends(inner_m, outer_m))),
            (false, true) => Some((ends(outer_m, inner_m), outer_m)),
            (false, false) => None,
        }
    }
}

/// Adds the road, the kerbs and the pavement of every roundabout of a tile.
pub(crate) fn add_rings(
    mesh: &mut BuiltMesh,
    world: &dyn Fn(Plan, f64) -> DVec3,
    up: DVec3,
    (tile, frame): (&BuiltTile, &LocalFrame),
    (way, roads): (&InTheWay, &[Option<Laid>]),
) {
    for (own, (road, laid)) in tile.roads.iter().zip(roads).enumerate() {
        let Some(ring) = laid
            .as_ref()
            .and_then(|laid| Stretch::of(road, laid, frame))
        else {
            continue;
        };
        let (inner_m, edge_m) = (ring.radius_m - ring.half_m, ring.radius_m + ring.half_m);
        // A band from spoke to spoke, from one distance from the middle to another.
        let mut band = |ends: &dyn Fn(&Spoke) -> Option<(f64, f64)>, look: ([u8; 3], f64, bool)| {
            let (color, drop_m, slabs) = look;
            let color = linear(color, 1.0);
            let mut before: Option<[Option<u32>; 2]> = None;
            for spoke in &ring.spokes {
                let Some((from_m, to_m)) = ends(spoke).filter(|(from_m, to_m)| from_m < to_m)
                else {
                    before = None;
                    continue;
                };
                let now = [from_m, to_m].map(|away_m| {
                    let (at, height_m) = ring.at(spoke, away_m);
                    let vertex =
                        mesh.vertex(world(at, height_m + ROAD_LIFT_M - drop_m), up, color)?;
                    if slabs {
                        mesh.uvs.resize(vertex as usize, [0.0; 2]);
                        let along = f64::from(PAVED_FROM_U) + spoke.along_m;
                        mesh.uvs
                            .push([along as f32, (away_m - edge_m).max(0.0) as f32]);
                    }
                    Some(vertex)
                });
                if let Some([inner, outer]) = before {
                    mesh.join([inner, outer, now[1]]);
                    mesh.join([inner, now[1], now[0]]);
                }
                before = Some(now);
            }
        };
        let surface = (road_color(road.kind), 0.0, false);
        band(&|_| Some((inner_m, ring.radius_m)), surface);
        band(&|_| Some((ring.radius_m, edge_m)), surface);
        let kerb = (KERB_COLOR, 0.0, false);
        band(&|_| Some((inner_m - KERB_M, inner_m)), kerb);
        let paved = |spoke: &Spoke| ring.paved(spoke, own, way);
        band(&paved, (PAVEMENT_COLOR, DROP_M, true));
        let kerbed = |spoke: &Spoke| {
            let (from_m, to_m) = paved(spoke)?;
            Some((from_m, (from_m + KERB_M).min(to_m)))
        };
        band(&kerbed, kerb);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paint::streets_of;
    use crate::tile::{GeoPoint, RoadKind, RoadPoint, Round};
    use ow_geo::TileId;

    const RADIUS_M: f64 = 7.0;
    const WIDTH_M: f32 = 5.0;

    /// A tile with a ring of three stretches and a street that leads to it from the east, with
    /// the middle of the ring as the frame.
    fn tile() -> (BuiltTile, LocalFrame) {
        let id = TileId::containing(15, 34.01_f64.to_radians(), (-118.49_f64).to_radians());
        let frame = LocalFrame::at(id.bounds().center());
        let place = |at: Plan| {
            let on = Geodetic::from_ecef(frame.to_world(DVec3::new(at.0, 0.0, -at.1)));
            GeoPoint::new(on.longitude_rad.to_degrees(), on.latitude_rad.to_degrees())
        };
        let point = |at: Plan| RoadPoint {
            point: place(at),
            height_m: 10.0,
        };
        let mut tile = BuiltTile::empty(id);
        for third in 0..3 {
            let points = (0..=8).map(|step| {
                let angle = (f64::from(third) + f64::from(step) / 8.0) * TAU / 3.0;
                point((angle.cos() * RADIUS_M, angle.sin() * RADIUS_M))
            });
            tile.roads.push(Road {
                points: points.collect(),
                width_m: WIDTH_M,
                kind: RoadKind::Minor,
                one_way: true,
                round: Some(Round {
                    center: place((0.0, 0.0)),
                    radius_m: RADIUS_M as f32,
                }),
                ..Road::default()
            });
        }
        tile.roads.push(Road {
            points: vec![point((RADIUS_M, 0.0)), point((60.0, 0.0))],
            width_m: 8.0,
            kind: RoadKind::Minor,
            ..Road::default()
        });
        (tile, frame)
    }

    #[test]
    fn a_ring_is_whole_and_has_a_pavement_up_to_the_street_that_leads_to_it() {
        let (tile, frame) = tile();
        let (way, roads, corners) = streets_of(&tile, &frame);
        assert!(corners.round.is_empty());
        let world = |at: Plan, height_m: f64| DVec3::new(at.0, height_m, -at.1);
        let mut mesh = BuiltMesh::around(DVec3::ZERO);
        add_rings(&mut mesh, &world, DVec3::Y, (&tile, &frame), (&way, &roads));
        // How much of a color there is, in square metres, and the least distance of any of it
        // from the middle of the street, to the east of the ring.
        let look = |color: [u8; 3]| {
            let color = linear(color, 1.0);
            let (mut area_m2, mut beside_m) = (0.0, f64::MAX);
            for three in mesh.indices.as_chunks::<3>().0 {
                if three.iter().any(|at| mesh.colors[*at as usize] != color) {
                    continue;
                }
                let [a, b, c] = [0, 1, 2].map(|at| {
                    let [x, _, z] = mesh.positions[three[at] as usize].map(f64::from);
                    (x, -z)
                });
                let twice = (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0);
                assert!(twice > -1e-3, "it faces up");
                area_m2 += twice * 0.5;
                for at in [a, b, c].iter().filter(|at| at.0 > RADIUS_M) {
                    beside_m = beside_m.min(at.1.abs());
                }
            }
            (area_m2, beside_m)
        };
        let (road_m2, _) = look(road_color(RoadKind::Minor));
        let whole_m2 = TAU * RADIUS_M * f64::from(WIDTH_M);
        assert!((road_m2 / whole_m2 - 1.0).abs() < 0.01, "{road_m2}");
        let (paved_m2, beside_m) = look(PAVEMENT_COLOR);
        assert!((100.0..220.0).contains(&paved_m2), "{paved_m2}");
        assert!((beside_m - 4.0).abs() < 0.3, "{beside_m}");
    }
}
