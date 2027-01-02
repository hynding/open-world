//! Finding a place by its name, and the way there: along the roads, or straight over the
//! ground and the water for whoever flies or is in a boat.

use ow_agents::compass_words;
use ow_built::{Label, Road, RoadKind};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::DVec3;
use ow_port_render::MeshData;
use ow_routes::{RoadGraph, Travel, WayClass, search};
use ow_session::{Appearance, PlayerActivity, StandIn};

/// How far beyond the straight line between the two ends roads are taken
/// into the search for a way, in metres.
const ROADS_BEYOND_M: f64 = 1_200.0;
/// The speed a walker is taken to keep where there is no road, in metres
/// per second.
const WALKING_M_S: f64 = 1.4;
/// The width of the line drawn along the way, in metres, and for whoever flies over it as a
/// share of how high they are, to this much at the most.
const RIBBON_WIDTH_M: f64 = 1.1;
const FLOWN_WIDE: f64 = 0.02;
const FLOWN_WIDE_MOST_M: f64 = 9.0;
/// How much of a flown way is drawn, in metres.
const FLOWN_DRAWN_M: f64 = 4_000.0;
/// How far above the ground the line is drawn, in metres: clear of the
/// road surface.
const RIBBON_LIFT_M: f64 = 0.7;
/// How far from where the way was asked for the line starts, in metres, so that it does not lie
/// over the legs of whoever asked.
const RIBBON_FROM_M: f64 = 3.0;
/// The longest stretch of the line between two heights taken from the
/// ground, in metres, so that it follows a slope.
const RIBBON_STEP_M: f64 = 8.0;
/// The speeds cars are taken to keep on each kind of road, in metres per
/// second: motorway, major, minor, residential and service.
const DRIVING_M_S: [f64; 5] = [29.0, 18.0, 13.0, 11.0, 6.0];

/// What stands so much higher or lower than a place, in metres, is on another level: on the deck
/// of a pier or on the sand under it.
const OTHER_LEVEL_M: f64 = 2.5;

/// How far the ground has to be over the roadway for that to be in a tunnel, in metres.
const IN_TUNNEL_FROM_M: f64 = 0.5;

/// The height of the ground at a latitude and a longitude in radians, for what is so many
/// metres high.
pub type GroundUnder<'a> = &'a dyn Fn(f64, f64, f64) -> Option<f64>;

/// A shop's name over its door.
#[derive(Debug, Clone, PartialEq)]
pub struct ShopSign {
    /// The shop's name.
    pub name: String,
    /// The top of its doorway.
    pub at: Geodetic,
}

/// What somebody goes to a place by.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum By {
    /// Their feet, or what goes where those do.
    Foot,
    /// Something that keeps to the roads.
    Road,
    /// An aircraft, at so many metres per second.
    Air(f64),
    /// A boat, at so many metres per second.
    Water(f64),
}

/// How fast an aeroplane, a helicopter and a boat are taken to go, in metres per second, unless
/// they go much faster or slower.
const USUAL_M_S: [f64; 3] = [55.0, 40.0, 9.0];

impl By {
    /// What a player goes by, from what they do and how fast, in metres per second.
    pub fn of(activity: PlayerActivity, speed_m_s: f64) -> Self {
        // Nobody is told of hours while they wait to take off.
        let usual = |number: usize| {
            let usual_m_s = USUAL_M_S[number];
            if speed_m_s > usual_m_s * 0.5 {
                speed_m_s
            } else {
                usual_m_s
            }
        };
        match activity {
            PlayerActivity::Flying => Self::Air(usual(0)),
            PlayerActivity::Helicopter => Self::Air(usual(1)),
            PlayerActivity::Boating
            | PlayerActivity::Sailing
            | PlayerActivity::JetSkiing
            | PlayerActivity::Paddling
            | PlayerActivity::Windsurfing
            | PlayerActivity::Kayaking
            | PlayerActivity::Submerged => Self::Water(if speed_m_s > 1.0 {
                speed_m_s
            } else {
                USUAL_M_S[2]
            }),
            activity if activity.in_vehicle() => Self::Road,
            _ => Self::Foot,
        }
    }

    /// The same for somebody who may ride along with a friend: then it is what `followed` looks
    /// like that says how they go, which is what the camera follows.
    pub fn with(activity: PlayerActivity, followed: &Appearance, speed_m_s: f64) -> Self {
        let Appearance::Figure { kind, .. } = followed else {
            return Self::of(activity, speed_m_s);
        };
        let steers = match kind {
            _ if activity != PlayerActivity::Passenger => activity,
            StandIn::Plane | StandIn::Seaplane | StandIn::Jet => PlayerActivity::Flying,
            StandIn::Helicopter
            | StandIn::HelicopterRunning
            | StandIn::HeavyHelicopter
            | StandIn::HeavyHelicopterRunning => PlayerActivity::Helicopter,
            StandIn::Boat | StandIn::JetSki => PlayerActivity::Boating,
            StandIn::Submersible => PlayerActivity::Submerged,
            _ => activity,
        };
        Self::of(steers, speed_m_s)
    }
}

/// The way to a place the player asked for.
#[derive(Debug, Clone, PartialEq)]
pub struct Guide {
    /// What the place is called; nothing where the player's task is, which is told already.
    pub name: String,
    /// Where it is.
    pub target: Geodetic,
    /// The line to follow, from the player to the place, at the height of
    /// the road where it is on one.
    pub line: Vec<Geodetic>,
    /// The length of the line, in metres.
    pub length_m: f64,
    /// The time it takes, in seconds.
    pub seconds: f64,
    /// What it was worked out for.
    pub by: By,
}

/// Takes the first stretch of a line away, unless that is most of it. `road_m` goes with its
/// places.
fn start_later(path: &mut Vec<(f64, f64)>, road_m: &mut Vec<f64>) {
    let apart = |a: (f64, f64), b: (f64, f64)| (b.0 - a.0).hypot(b.1 - a.1);
    let long_m: f64 = path.windows(2).map(|pair| apart(pair[0], pair[1])).sum();
    if long_m < RIBBON_FROM_M * 2.0 {
        return;
    }
    let mut left_m = RIBBON_FROM_M;
    while let [first, second, ..] = path[..] {
        let length = apart(first, second);
        if length > left_m {
            let share = left_m / length;
            path[0] = (
                first.0 + (second.0 - first.0) * share,
                first.1 + (second.1 - first.1) * share,
            );
            return;
        }
        left_m -= length;
        path.remove(0);
        if !road_m.is_empty() {
            road_m.remove(0);
        }
    }
}

/// How far apart two places are over the ground, in metres.
pub fn flat_distance_m(from: Geodetic, to: Geodetic) -> f64 {
    let level = Geodetic::new(to.latitude_rad, to.longitude_rad, from.height_m);
    from.to_ecef().distance(level.to_ecef())
}

/// The place whose name best matches what was typed: the nearest of the
/// best matches among the place names and the shops.
pub fn find<'a>(
    query: &str,
    labels: impl Iterator<Item = &'a Label>,
    signs: impl Iterator<Item = &'a ShopSign>,
    from: Geodetic,
) -> Option<(String, Geodetic)> {
    let mut places: Vec<(&str, Geodetic, f64)> = labels
        .map(|label| {
            (
                label.text.as_str(),
                Geodetic::from_degrees(
                    label.point.latitude_deg,
                    label.point.longitude_deg,
                    f64::from(label.height_m),
                ),
            )
        })
        .chain(signs.map(|sign| (sign.name.as_str(), sign.at)))
        .map(|(name, at)| (name, at, flat_distance_m(from, at)))
        .collect();
    places.sort_by(|a, b| a.2.total_cmp(&b.2));
    let best = search(places.iter().map(|place| place.0), query, 1);
    best.first()
        .and_then(|index| places.get(*index))
        .map(|(name, at, _)| ((*name).to_owned(), *at))
}

/// The places along the way for a car from one place to another: every corner of it, or nothing
/// where no street leads any nearer.
pub(crate) fn streets_to<'a>(
    roads: impl Iterator<Item = &'a Road>,
    from: Geodetic,
    target: Geodetic,
) -> Vec<Geodetic> {
    let mut line = plan("", roads, from, target, By::Road).line;
    // The first is where they are, and the last is the target itself. Between just these two no
    // street leads.
    if line.len() < 4 {
        return Vec::new();
    }
    line.remove(0);
    line.pop();
    line
}

fn class_of(kind: RoadKind) -> Option<WayClass> {
    Some(match kind {
        RoadKind::Motorway => WayClass::cars_only(DRIVING_M_S[0]),
        RoadKind::Major => WayClass::street(DRIVING_M_S[1]),
        RoadKind::Minor => WayClass::street(DRIVING_M_S[2]),
        RoadKind::Residential => WayClass::street(DRIVING_M_S[3]),
        RoadKind::Service => WayClass::street(DRIVING_M_S[4]),
        RoadKind::Path => WayClass::path(),
        RoadKind::Rail | RoadKind::Runway => return None,
    })
}

/// Works out the way from one place to another along `roads`, or as the crow flies for whoever
/// is in the air or in a boat. Where no
/// road joins the two, the way is the straight line between them. A place whose height is zero
/// is one whose height is not known.
pub fn plan<'a>(
    name: &str,
    roads: impl Iterator<Item = &'a Road>,
    from: Geodetic,
    target: Geodetic,
    by: By,
) -> Guide {
    if let By::Air(m_s) | By::Water(m_s) = by {
        let length_m = flat_distance_m(from, target);
        let level = |at: Geodetic| Geodetic::new(at.latitude_rad, at.longitude_rad, 0.0);
        return Guide {
            name: name.to_owned(),
            target,
            line: vec![level(from), level(target)],
            length_m,
            seconds: length_m / m_s.max(1.0),
            by,
        };
    }
    let frame = LocalFrame::at(Geodetic::new(from.latitude_rad, from.longitude_rad, 0.0));
    let local = |latitude_deg: f64, longitude_deg: f64| {
        let at = frame.to_local(Geodetic::from_degrees(latitude_deg, longitude_deg, 0.0).to_ecef());
        (at.x, -at.z)
    };
    let end = {
        let at =
            frame.to_local(Geodetic::new(target.latitude_rad, target.longitude_rad, 0.0).to_ecef());
        (at.x, -at.z)
    };
    let middle = (end.0 * 0.5, end.1 * 0.5);
    let reach = end.0.hypot(end.1) * 0.5 + ROADS_BEYOND_M;
    let mut graph = RoadGraph::new();
    for road in roads.filter(|road| !ow_built::is_paving_beside(road)) {
        let Some(class) = class_of(road.kind) else {
            continue;
        };
        let points: Vec<(f64, f64)> = road
            .points
            .iter()
            .map(|point| local(point.point.latitude_deg, point.point.longitude_deg))
            .collect();
        if points
            .iter()
            .any(|point| (point.0 - middle.0).hypot(point.1 - middle.1) <= reach)
        {
            let heights: Vec<f64> = road
                .points
                .iter()
                .map(|point| f64::from(point.height_m))
                .collect();
            let class = if road.goes_one_way() {
                class.one_way()
            } else {
                class
            };
            graph.add_way_at(&points, &heights, class);
        }
    }
    let travel = if by == By::Road {
        Travel::Drive
    } else {
        Travel::Walk
    };
    let raised = |point: (f64, f64), height_m: f64| {
        let at = Geodetic::from_ecef(frame.to_world(DVec3::new(point.0, 0.0, -point.1)));
        Geodetic::new(at.latitude_rad, at.longitude_rad, height_m)
    };
    let back = |point: (f64, f64)| raised(point, 0.0);
    let straight = end.0.hypot(end.1);
    let known = |height_m: f64| Some(height_m).filter(|height_m| *height_m != 0.0);
    let ends = (
        ((0.0, 0.0), known(from.height_m)),
        (end, known(target.height_m)),
    );
    let found = graph.route_towards(ends.0, ends.1, travel).filter(|route| {
        // A way that starts further off than the place itself is no help.
        route
            .points
            .first()
            .is_some_and(|first| first.0.hypot(first.1) < straight.max(30.0))
    });
    match found {
        Some(route) => {
            let (first, last) = (
                route.points.first().copied().unwrap_or((0.0, 0.0)),
                route.points.last().copied().unwrap_or(end),
            );
            let off_road = first.0.hypot(first.1) + (end.0 - last.0).hypot(end.1 - last.1);
            // The two ends are as high as the way next to them where they are on its level.
            let level = |known_m: Option<f64>, way_m: Option<&f64>| {
                let way_m = way_m.copied().unwrap_or(0.0);
                let is_level = known_m.is_some_and(|it| (it - way_m).abs() < OTHER_LEVEL_M);
                if is_level { way_m } else { 0.0 }
            };
            let first_m = level(ends.0.1, route.heights.first());
            let last_m = level(ends.1.1, route.heights.last());
            let mut line = vec![raised((0.0, 0.0), first_m)];
            let along = route.points.iter().zip(&route.heights);
            line.extend(along.map(|(point, height_m)| raised(*point, *height_m)));
            line.push(raised(end, last_m));
            Guide {
                name: name.to_owned(),
                target,
                line,
                length_m: route.length_m + off_road,
                seconds: route.seconds + off_road / WALKING_M_S,
                by,
            }
        }
        None => Guide {
            name: name.to_owned(),
            target,
            line: vec![back((0.0, 0.0)), back(end)],
            length_m: straight,
            seconds: straight / WALKING_M_S,
            by,
        },
    }
}

impl Guide {
    /// Whether somebody has come to the place: near it over the ground, and on its level where
    /// the way there leads to one. Nobody has before the way was worked out.
    pub fn is_reached(&self, here: Geodetic, within_m: f64) -> bool {
        let Some(end) = self.line.last() else {
            return false;
        };
        let is_level =
            end.height_m == 0.0 || (here.height_m - end.height_m).abs() < OTHER_LEVEL_M * 1.5;
        is_level && flat_distance_m(here, self.target) <= within_m
    }

    /// Whether it leads to where the player's task is.
    pub fn is_to_task(&self) -> bool {
        self.name.is_empty()
    }

    /// What to tell the player: the name, how far and how long, and which way where there is no
    /// road to keep to. Nothing of a task, which says so itself.
    pub fn words(&self) -> String {
        if self.is_to_task() {
            return String::new();
        }
        let far = if self.length_m < 950.0 {
            format!("{:.0} m", (self.length_m / 10.0).round() * 10.0)
        } else {
            format!("{:.1} km", self.length_m / 1_000.0)
        };
        let minutes = (self.seconds / 60.0).ceil().max(1.0);
        let how = match self.by {
            By::Foot => "on foot",
            By::Road => "by car",
            By::Air(_) => "by air",
            By::Water(_) => "by boat",
        };
        if matches!(self.by, By::Foot | By::Road) {
            return format!("{}: {far}, about {minutes:.0} min {how}", self.name);
        }
        let bearing_rad = self.line.first().map_or(0.0, |from| {
            let way = LocalFrame::at(*from).to_local(self.target.to_ecef());
            way.x.atan2(-way.z)
        });
        let way = compass_words(bearing_rad);
        format!(
            "{}: {far} to the {way}, about {minutes:.0} min {how}",
            self.name
        )
    }

    /// The line as a flat strip to draw: where its first point is in the
    /// world, and the strip around that point, for whoever is `from_m` metres
    /// high. `ground_m` gives the height of the ground at a latitude and
    /// longitude in radians, which in a tunnel is its roadway for what is no
    /// higher than its last number.
    /// `None` when the line is too short to draw, or leads over the water.
    pub fn ribbon(&self, from_m: f64, ground_m: GroundUnder<'_>) -> Option<(DVec3, MeshData)> {
        if matches!(self.by, By::Water(_)) {
            return None;
        }
        let wide_m = match self.by {
            By::Air(_) => (from_m * FLOWN_WIDE).clamp(RIBBON_WIDTH_M, FLOWN_WIDE_MOST_M),
            _ => RIBBON_WIDTH_M,
        };
        let first = *self.line.first()?;
        let frame = LocalFrame::at(Geodetic::new(first.latitude_rad, first.longitude_rad, 0.0));
        let flat: Vec<(f64, f64)> = self
            .line
            .iter()
            .map(|point| {
                let at = frame.to_local(point.to_ecef());
                (at.x, -at.z)
            })
            .collect();
        // Points close enough together to follow the ground.
        let mut path: Vec<(f64, f64)> = Vec::new();
        // How high the road is there, where the line follows one: a bridge
        // is above the ground.
        let mut road_m: Vec<f64> = Vec::new();
        for (pair, ends) in flat.windows(2).zip(self.line.windows(2)) {
            let length = (pair[1].0 - pair[0].0).hypot(pair[1].1 - pair[0].1);
            let pieces = (length / RIBBON_STEP_M).ceil().max(1.0) as usize;
            for piece in 0..pieces {
                let along = piece as f64 / pieces as f64;
                path.push((
                    pair[0].0 + (pair[1].0 - pair[0].0) * along,
                    pair[0].1 + (pair[1].1 - pair[0].1) * along,
                ));
                let (from_m, to_m) = (ends[0].height_m, ends[1].height_m);
                road_m.push(if from_m == 0.0 || to_m == 0.0 {
                    f64::MIN
                } else {
                    from_m + (to_m - from_m) * along
                });
            }
        }
        path.push(*flat.last()?);
        if path.len() < 2 {
            return None;
        }
        start_later(&mut path, &mut road_m);
        if matches!(self.by, By::Air(_)) {
            path.truncate((FLOWN_DRAWN_M / RIBBON_STEP_M) as usize);
        }
        let mut mesh = MeshData::default();
        let mut height = None;
        for (index, point) in path.iter().enumerate() {
            let before = path[index.saturating_sub(1)];
            let after = path[(index + 1).min(path.len() - 1)];
            let (east, north) = (after.0 - before.0, after.1 - before.1);
            let length = east.hypot(north);
            if length <= f64::EPSILON {
                continue;
            }
            // To the right of the way, seen from above.
            let side = (north / length, -east / length);
            let at = Geodetic::from_ecef(frame.to_world(DVec3::new(point.0, 0.0, -point.1)));
            // The line goes on from the height it has come to: into a tunnel from its mouth,
            // and over one from the hill.
            let near_m = height.unwrap_or(from_m);
            let ground = |near_m: f64| ground_m(at.latitude_rad, at.longitude_rad, near_m);
            let (under, top) = (ground(near_m), ground(f64::INFINITY));
            let in_tunnel = under
                .zip(top)
                .is_some_and(|(under, top)| top - under > IN_TUNNEL_FROM_M);
            let road_m = road_m
                .get(index)
                .copied()
                .filter(|_| !in_tunnel)
                .unwrap_or(f64::MIN);
            height = under.or(height).map(|ground| ground.max(road_m));
            let up = height? + RIBBON_LIFT_M;
            for sign in [-0.5, 0.5] {
                let corner = Geodetic::from_ecef(frame.to_world(DVec3::new(
                    point.0 + side.0 * sign * wide_m,
                    0.0,
                    -(point.1 + side.1 * sign * wide_m),
                )));
                let world = Geodetic::new(corner.latitude_rad, corner.longitude_rad, up).to_ecef();
                let local = world - frame.origin;
                mesh.positions
                    .push([local.x as f32, local.y as f32, local.z as f32]);
                let normal = frame.up.as_vec3();
                mesh.normals.push([normal.x, normal.y, normal.z]);
            }
        }
        let rows = mesh.positions.len() as u32 / 2;
        if rows < 2 {
            return None;
        }
        for row in 0..rows - 1 {
            let (a, b, c, d) = (row * 2, row * 2 + 1, row * 2 + 2, row * 2 + 3);
            // Left then right at each row; anticlockwise seen from above.
            mesh.indices.extend([a, b, c, b, d, c]);
        }
        Some((frame.origin, mesh))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_built::{GeoPoint, LabelKind, RoadPoint};
    use ow_session::Dents;

    fn here() -> Geodetic {
        Geodetic::from_degrees(34.01, -118.49, 0.0)
    }

    fn at(east_m: f64, north_m: f64) -> Geodetic {
        let frame = LocalFrame::at(here());
        let place = Geodetic::from_ecef(frame.to_world(DVec3::new(east_m, 0.0, -north_m)));
        Geodetic::new(place.latitude_rad, place.longitude_rad, 0.0)
    }

    fn road(kind: RoadKind, points: &[(f64, f64)]) -> Road {
        Road {
            points: points
                .iter()
                .map(|(east, north)| {
                    let place = at(*east, *north);
                    RoadPoint {
                        point: GeoPoint::new(
                            place.longitude_rad.to_degrees(),
                            place.latitude_rad.to_degrees(),
                        ),
                        height_m: 0.0,
                    }
                })
                .collect(),
            width_m: 7.0,
            kind,
            ..Road::default()
        }
    }

    #[test]
    fn the_nearest_of_the_best_matches_is_found() {
        let label = |text: &str, east: f64| {
            let place = at(east, 0.0);
            Label {
                point: GeoPoint::new(
                    place.longitude_rad.to_degrees(),
                    place.latitude_rad.to_degrees(),
                ),
                height_m: 0.0,
                text: text.to_owned(),
                kind: LabelKind::Landmark,
                rank: 2,
            }
        };
        let labels = [label("Ocean Park", 900.0), label("Ocean Avenue", 200.0)];
        let signs = [ShopSign {
            name: "Blue Wave Cafe".to_owned(),
            at: at(50.0, 20.0),
        }];
        let (name, place) = find("ocean", labels.iter(), signs.iter(), here()).unwrap();
        assert_eq!(name, "Ocean Avenue");
        assert!((flat_distance_m(here(), place) - 200.0).abs() < 0.5);
        let (name, _) = find("wave", labels.iter(), signs.iter(), here()).unwrap();
        assert_eq!(name, "Blue Wave Cafe");
        assert!(find("zebra", labels.iter(), signs.iter(), here()).is_none());
    }

    #[test]
    fn a_place_on_a_deck_is_not_reached_from_the_sand_under_it() {
        let raised = |kind, points: &[(f64, f64)], heights: &[f32]| {
            let mut road = road(kind, points);
            for (point, height_m) in road.points.iter_mut().zip(heights) {
                point.height_m = *height_m;
            }
            road
        };
        let sand = raised(RoadKind::Path, &[(0.0, 0.0), (200.0, 0.0)], &[3.0, 3.0]);
        let deck = raised(RoadKind::Path, &[(60.0, 1.0), (200.0, 1.0)], &[7.5, 7.5]);
        let steps = raised(
            RoadKind::Path,
            &[(60.0, 1.0), (60.0, 9.0), (50.0, 0.0)],
            &[7.5, 7.5, 3.0],
        );
        let roads = [sand, deck, steps];
        let up =
            |at: Geodetic, height_m| Geodetic::new(at.latitude_rad, at.longitude_rad, height_m);
        let target = up(at(150.0, 1.0), 7.5);
        let guide = plan("Games", roads.iter(), up(here(), 3.0), target, By::Foot);
        assert!(guide.line.iter().any(|at| at.height_m > 7.0));
        assert!(!guide.is_reached(up(target, 3.0), 12.0));
        assert!(guide.is_reached(up(target, 7.2), 12.0));
        assert!(!guide.is_reached(up(here(), 7.2), 12.0));
        // Where nothing is known of the level, being near is enough.
        let ground = plan("Bench", roads.iter(), here(), at(150.0, 1.0), By::Foot);
        assert!(ground.is_reached(up(target, 3.0), 12.0));
    }

    #[test]
    fn the_way_follows_the_roads_and_falls_back_to_a_straight_line() {
        // Two streets that meet at a corner: east 300 m, then north 400 m.
        let roads = [
            road(RoadKind::Residential, &[(0.0, 0.0), (300.0, 0.0)]),
            road(RoadKind::Residential, &[(300.0, 0.0), (300.0, 400.0)]),
        ];
        let target = at(300.0, 400.0);
        let guide = plan("Corner Shop", roads.iter(), here(), target, By::Foot);
        assert!((guide.length_m - 700.0).abs() < 2.0, "{}", guide.length_m);
        assert_eq!(guide.words(), "Corner Shop: 700 m, about 9 min on foot");
        let task = plan("", roads.iter(), here(), target, By::Road);
        assert!(task.is_to_task() && task.words().is_empty());
        let driven = plan("Corner Shop", roads.iter(), here(), target, By::Road);
        assert!(driven.seconds < guide.seconds / 3.0);
        assert!(driven.words().ends_with("by car"));

        let none: [Road; 0] = [];
        let straight = plan("Corner Shop", none.iter(), here(), target, By::Foot);
        assert!((straight.length_m - 500.0).abs() < 1.0);
        assert_eq!(straight.line.len(), 2);
    }

    #[test]
    fn whoever_flies_or_is_in_a_boat_is_led_straight_there() {
        let roads = [road(RoadKind::Residential, &[(0.0, 0.0), (300.0, 0.0)])];
        let high = Geodetic {
            height_m: 300.0,
            ..here()
        };
        let target = at(-3_000.0, 3_000.0);
        let by = By::of(PlayerActivity::Helicopter, 5.0);
        let flown = plan("The pier", roads.iter(), high, target, by);
        assert_eq!(
            flown.words(),
            "The pier: 4.2 km to the north-west, about 2 min by air"
        );
        assert!(flown.is_reached(
            Geodetic {
                height_m: 200.0,
                ..target
            },
            100.0
        ));
        let level = |_: f64, _: f64, _: f64| Some(0.0);
        let (_, strip) = flown.ribbon(high.height_m, &level).unwrap();
        let wide_m = (0..3)
            .map(|axis| strip.positions[0][axis] - strip.positions[1][axis])
            .map(|apart| apart * apart)
            .sum::<f32>()
            .sqrt();
        assert!(wide_m > RIBBON_WIDTH_M as f32 * 2.0, "{wide_m}");
        let by = By::of(PlayerActivity::Boating, 12.0);
        let boated = plan("The pier", roads.iter(), here(), target, by);
        assert!(boated.words().ends_with("about 6 min by boat"));
        assert!(boated.ribbon(1.0, &level).is_none());
        assert_eq!(By::of(PlayerActivity::Driving, 20.0), By::Road);
        assert_eq!(By::of(PlayerActivity::OnFoot, 1.0), By::Foot);
    }

    #[test]
    fn who_rides_along_goes_as_their_friend_does() {
        let looks = |kind| Appearance::Figure {
            kind,
            size: ow_math::Vec3::ONE,
            ground_drop: 0.0,
            color: [1.0; 4],
            dents: Dents::default(),
        };
        let along = |kind| By::with(PlayerActivity::Passenger, &looks(kind), 0.0);
        assert!(matches!(along(StandIn::HelicopterRunning), By::Air(_)));
        assert!(matches!(along(StandIn::Jet), By::Air(_)));
        assert!(matches!(along(StandIn::Boat), By::Water(_)));
        assert_eq!(along(StandIn::Car), By::Road);
        let stands = By::with(PlayerActivity::OnFoot, &looks(StandIn::Boat), 0.0);
        assert_eq!(stands, By::Foot);
    }

    #[test]
    fn the_line_is_drawn_as_a_strip_over_the_ground() {
        let roads = [road(RoadKind::Residential, &[(0.0, 0.0), (100.0, 0.0)])];
        let guide = plan("There", roads.iter(), here(), at(100.0, 0.0), By::Foot);
        let (origin, mesh) = guide.ribbon(12.0, &|_, _, _| Some(12.0)).unwrap();
        assert!(origin.distance(here().to_ecef()) < 0.01);
        assert!(mesh.positions.len() >= 4 && mesh.positions.len() % 2 == 0);
        assert_eq!(mesh.indices.len(), (mesh.positions.len() - 2) * 3);
        // Every corner is lifted clear of the ground.
        let frame = LocalFrame::at(here());
        for position in &mesh.positions {
            let world = origin
                + DVec3::new(
                    f64::from(position[0]),
                    f64::from(position[1]),
                    f64::from(position[2]),
                );
            let height = Geodetic::from_ecef(world).height_m;
            assert!((height - 12.7).abs() < 0.05, "{height}");
            assert!(frame.to_local(world).x > -1.0);
        }
        // With no ground known there is nothing to draw on.
        assert!(guide.ribbon(12.0, &|_, _, _| None).is_none());
    }

    #[test]
    fn the_line_goes_through_a_tunnel_from_its_mouth_and_over_it_from_the_hill() {
        let roads = [road(RoadKind::Major, &[(0.0, 0.0), (200.0, 0.0)])];
        let guide = plan("There", roads.iter(), here(), at(200.0, 0.0), By::Road);
        // A hill 20 m high from 60 m to 140 m on, with a roadway at 12 m through it, whose
        // ceiling is at 17 m.
        let frame = LocalFrame::at(here());
        let ground = |latitude: f64, longitude: f64, near_m: f64| {
            let on = frame
                .to_local(Geodetic::new(latitude, longitude, 0.0).to_ecef())
                .x;
            let is_hill = (60.0..140.0).contains(&on);
            Some(if is_hill && near_m > 17.0 { 32.0 } else { 12.0 })
        };
        let heights = |guide: &Guide, from_m: f64, ground: GroundUnder<'_>| -> (f64, f64) {
            let (origin, mesh) = guide.ribbon(from_m, ground).unwrap();
            let heights = mesh.positions.iter().map(|at| {
                let at = DVec3::new(f64::from(at[0]), f64::from(at[1]), f64::from(at[2]));
                Geodetic::from_ecef(origin + at).height_m
            });
            heights.fold((f64::MAX, f64::MIN), |(low, high), at| {
                (low.min(at), high.max(at))
            })
        };
        let (low, high) = heights(&guide, 12.0, &ground);
        assert!(
            (low - 12.7).abs() < 0.05 && (high - 12.7).abs() < 0.05,
            "{low} to {high}"
        );
        // Someone on the hill whose way leads along it.
        let mut over = guide;
        for point in &mut over.line {
            point.height_m = 0.0;
        }
        let hill = |_: f64, _: f64, near_m: f64| Some(if near_m > 17.0 { 32.0 } else { 12.0 });
        let (low, high) = heights(&over, 32.0, &hill);
        assert!(
            (low - 32.7).abs() < 0.05 && (high - 32.7).abs() < 0.05,
            "{low} to {high}"
        );
    }
}
