//! The boats out at sea as they are seen: on the swell, those with sails leaning away from the
//! wind with their sails set to it, and with people aboard those that are near. People on boards
//! with a sail or a kite have it to the lee and lean out from it. Ships far out are lit at
//! night.

use crate::ClientPorts;
use crate::body::{Fineness, Looks, Pose, body_mesh};
use crate::sea::{swell_trains, waves};
use crate::ship_mesh::{ship_lights_mesh, ship_mesh};
use crate::surfboard_mesh::push_paddleboard;
use crate::voyages::{SeaRoute, SeaSort, SeaWays, Voyage, deck_m, lies, long_m, wide_m};
use crate::wind_board_mesh::{Trim, kitesurfer_mesh, windsurfer_mesh};
use ow_built::boat_under_way;
use ow_math::{DVec3, Transform, Vec3};
use ow_ocean::{Ocean, SwellTrain};
use ow_port_render::{
    InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshData, MeshHandle, RenderPort,
    SeaDesc,
};
use std::collections::BTreeMap;
use std::f32::consts::TAU;

/// How far off boats are drawn, in metres, and the most of them at once.
const SEEN_WITHIN_M: f64 = 9_000.0;
/// The same for ships, and for people on boards.
const SHIPS_WITHIN_M: f64 = 45_000.0;
const BOARDS_WITHIN_M: f64 = 4_000.0;
/// Between which hours of the day by the sun a ship is not lit, and how bright its lights are,
/// in candelas per square metre.
const UNLIT_HOURS: (f64, f64) = (6.3, 17.7);
const SHIP_LIGHTS_CD_M2: [f32; 3] = [1_100.0, 880.0, 560.0];
const MOST: usize = 60;
/// How near they are whose people are drawn, in metres.
const PEOPLE_WITHIN_M: f64 = 220.0;
/// How far the boom is swung out in radians for each way the wind may come: from ahead, from
/// the side and from behind.
const BOOMS_RAD: [f64; 3] = [0.3, 0.75, 1.3];
/// How far a boat leans in a wind from ahead, from the side and from behind, in radians for
/// each metre per second, and at most.
const LEANS_RAD: [f64; 3] = [0.032, 0.022, 0.004];
const LEANS_MOST_RAD: f64 = 0.34;

/// How far a paddleboard goes in the water, in metres.
const BOARD_IN_M: f32 = 0.07;
/// The colours of the stripes of paddleboards.
const STRIPES: [[f32; 4]; 5] = [
    [0.05, 0.42, 0.5, 1.0],
    [0.6, 0.12, 0.05, 1.0],
    [0.1, 0.35, 0.1, 1.0],
    [0.7, 0.4, 0.03, 1.0],
    [0.08, 0.1, 0.35, 1.0],
];
/// How many pictures of a stroke with a paddle there are, how long one takes, in seconds, and
/// how near whoever is seen to make one is, in metres.
const STROKE_STEPS: u64 = 14;
const STROKE_S: f64 = 1.5;
const STROKES_WITHIN_M: f64 = 120.0;

/// What a boat looks like: its sort, its look, and for one that sails which of the ways its
/// boom is out and whether to the left. For somebody on a paddleboard it is how far through a
/// stroke they are.
type Look = (SeaSort, u64, usize, bool);

struct Out {
    look: Look,
    has_people: bool,
    instance: InstanceHandle,
    /// What is lit of it.
    lights: Option<InstanceHandle>,
}

impl Out {
    fn goes(self, render: &mut dyn RenderPort) {
        for instance in std::iter::once(self.instance).chain(self.lights) {
            let _ = render.despawn_instance(instance);
        }
    }
}

/// The boats there are.
#[derive(Default)]
pub(crate) struct VoyageLayer {
    /// The ways they take, once there are any.
    ways: Option<SeaWays>,
    drawn: BTreeMap<u64, Out>,
    meshes: BTreeMap<(Look, bool), MeshHandle>,
    material: Option<MaterialHandle>,
    /// The lights of ships by their looks, and what they are drawn with.
    lights: BTreeMap<u64, MeshHandle>,
    lit: Option<MaterialHandle>,
    trains: Vec<SwellTrain>,
    /// Where each is, for the foam it leaves: its number, where it is and its size in metres.
    hulls: Vec<(u64, Transform, Vec3)>,
}

/// How a boat has its sails: which of the ways its boom is out, and whether to the left.
fn trimmed(boat: &Voyage, (east_m_s, north_m_s): (f64, f64)) -> (usize, bool) {
    let off_rad = east_m_s.atan2(north_m_s) - boat.heading_rad;
    // The wind blows to the left where the way it blows is to the left of the bow.
    let is_left = off_rad.sin() < 0.0;
    let trim = match off_rad.cos() {
        ahead if ahead > 0.6 => 2,
        ahead if ahead > -0.35 => 1,
        _ => 0,
    };
    (trim, is_left)
}

fn look_of(boat: &Voyage, wind: (f64, f64)) -> Look {
    let has_sail = matches!(
        boat.sort,
        SeaSort::Sails | SeaSort::Windsurfers | SeaSort::Kitesurfers
    );
    let (trim, is_left) = if has_sail {
        trimmed(boat, wind)
    } else {
        (0, false)
    };
    (boat.sort, boat.look, trim, is_left)
}

/// How far off one of a sort is drawn, in metres.
fn seen_within_m(sort: SeaSort) -> f64 {
    match sort {
        SeaSort::Ships => SHIPS_WITHIN_M,
        SeaSort::Paddles | SeaSort::Windsurfers | SeaSort::Kitesurfers => BOARDS_WITHIN_M,
        SeaSort::Sails | SeaSort::Motors => SEEN_WITHIN_M,
    }
}

/// How large a ship of a look is over the water, in metres.
fn ship_size(number: u64) -> Vec3 {
    let sort = SeaSort::Ships;
    let long_m = long_m(sort, number);
    Vec3::new(
        wide_m(sort, long_m) as f32,
        deck_m(sort, long_m) as f32,
        long_m as f32,
    )
}

/// How far through a stroke somebody on a paddleboard is at `seconds`, as the number of its
/// picture. They do not all paddle in time.
fn strokes(boat: &Voyage, seconds: f64) -> usize {
    let own = (boat.id % 97) as f64 / 97.0;
    let through = (seconds / STROKE_S + own).rem_euclid(1.0);
    ((through * STROKE_STEPS as f64) as u64 % STROKE_STEPS) as usize
}

/// Somebody on a paddleboard, `step` pictures through a stroke.
fn paddler_mesh(number: u64, step: usize, is_near: bool) -> MeshData {
    let mut mesh = MeshData::default();
    let sort = SeaSort::Paddles;
    let (long_m, up_m) = (long_m(sort, number), deck_m(sort, 0.0) as f32);
    let size = Vec3::new(
        wide_m(sort, long_m) as f32,
        up_m + BOARD_IN_M,
        long_m as f32,
    );
    let stripe = STRIPES[number as usize % STRIPES.len()];
    push_paddleboard(&mut mesh, size, -BOARD_IN_M, stripe);
    let looks = Looks::of(number * 13 + 2).for_the_beach().with_paddle(true);
    let shirt = SHIRTS[number as usize % SHIRTS.len()];
    let pose = Pose::paddling(step as f32 / STROKE_STEPS as f32 * TAU);
    let fineness = if is_near {
        Fineness::Middle
    } else {
        Fineness::Far
    };
    body_mesh(&mut mesh, 1.74, up_m, (shirt, looks), &pose, fineness);
    mesh.uvs.clear();
    mesh
}

fn mesh_of(look: Look, has_people: bool) -> MeshData {
    let (sort, number, trim, is_left) = look;
    let boom_rad = BOOMS_RAD.get(trim).copied().unwrap_or(0.5);
    let fineness = if has_people {
        Fineness::Middle
    } else {
        Fineness::Far
    };
    let set = Trim {
        out_rad: boom_rad as f32,
        is_left,
    };
    match sort {
        SeaSort::Paddles => return paddler_mesh(number, trim, has_people),
        SeaSort::Windsurfers => return windsurfer_mesh(number, set, fineness),
        SeaSort::Kitesurfers => return kitesurfer_mesh(number, set, fineness),
        SeaSort::Ships => return ship_mesh(number, ship_size(number)),
        SeaSort::Sails | SeaSort::Motors => {}
    }
    let boom_rad = (sort == SeaSort::Sails).then_some(if is_left { boom_rad } else { -boom_rad });
    let long_m = long_m(sort, number);
    let shape = (long_m, wide_m(sort, long_m), deck_m(sort, long_m));
    let boat = boat_under_way(number * 7 + 1, shape, boom_rad);
    let mut mesh = MeshData {
        positions: boat.positions,
        normals: boat.normals,
        uvs: Vec::new(),
        colors: boat.colors,
        indices: boat.indices,
    };
    if has_people {
        let deck_m = deck_m(sort, long_m) as f32;
        // One steers, and one stands on the high side.
        let high = if is_left { 1.0 } else { -1.0 };
        for (who, right_m, back) in [(3_u64, 0.0, 0.4), (4, 0.42 * high, 0.27)] {
            let first = mesh.positions.len();
            let looks = Looks::of(number * 11 + who);
            let shirt = SHIRTS[((number + who) % SHIRTS.len() as u64) as usize];
            let (of, pose) = ((shirt, looks), Pose::standing());
            body_mesh(&mut mesh, 1.74, 0.0, of, &pose, Fineness::Middle);
            let moved = Vec3::new(right_m, deck_m, back * long_m as f32);
            for position in mesh.positions.iter_mut().skip(first) {
                *position = (Vec3::from_array(*position) + moved).to_array();
            }
        }
        mesh.uvs.clear();
    }
    mesh
}

const SHIRTS: [[f32; 4]; 4] = [
    [0.55, 0.05, 0.05, 1.0],
    [0.7, 0.7, 0.66, 1.0],
    [0.04, 0.12, 0.35, 1.0],
    [0.7, 0.45, 0.05, 1.0],
];

impl VoyageLayer {
    /// How many are drawn.
    pub(crate) fn count(&self) -> usize {
        self.drawn.len()
    }

    /// The boats drawn, for the foam they leave.
    pub(crate) fn hulls(&self) -> &[(u64, Transform, Vec3)] {
        &self.hulls
    }

    /// Shows the boats as they are at `seconds` of the time everybody shares and at an hour of
    /// the day by the sun, in a wind in metres per second east and north and in its gusts, on
    /// the sea `sea` says there is, which stands at `level_m`.
    pub(crate) fn update(
        &mut self,
        ports: &mut ClientPorts,
        routes: &[SeaRoute],
        eye: DVec3,
        (seconds, hour, (wind, gusts_m_s)): (f64, f64, ((f64, f64), f64)),
        (sea, level_m): (&SeaDesc, f64),
    ) {
        let render = ports.render.as_mut();
        let blows_m_s = wind.0.hypot(wind.1);
        if self.ways.is_none() && !routes.is_empty() {
            self.ways = Some(SeaWays::of(routes));
        }
        let ways = self.ways.as_ref().filter(|_| !routes.is_empty());
        let out = ways.map(|ways| ways.out((seconds, hour, gusts_m_s), &[eye], seen_within_m));
        let mut near: Vec<(f64, Voyage)> = out
            .unwrap_or_default()
            .into_iter()
            .map(|boat| (boat.at.distance(eye), boat))
            .filter(|(away_m, boat)| *away_m < seen_within_m(boat.sort))
            .collect();
        // Those that are drawn from farther off come first where there are too many.
        let share = |(away_m, boat): &(f64, Voyage)| away_m / seen_within_m(boat.sort);
        near.sort_by(|a, b| share(a).total_cmp(&share(b)));
        near.truncate(MOST);
        let is_near = |id: &u64| near.iter().any(|(_, boat)| boat.id == *id);
        for (_, out) in self.drawn.extract_if(.., |id, _| !is_near(id)) {
            out.goes(render);
        }
        self.hulls.clear();
        if near.is_empty() {
            return;
        }
        if self.trains.is_empty() {
            self.trains = swell_trains();
        }
        let mut ocean = Ocean::calm(level_m);
        ocean.waves = waves(&self.trains, f64::from(sea.swell_m));
        for (away_m, boat) in near {
            let mut look = look_of(&boat, wind);
            if boat.sort == SeaSort::Paddles && away_m < STROKES_WITHIN_M {
                look.2 = strokes(&boat, seconds);
            }
            let place = lies(&boat, leans_rad(look, blows_m_s), &ocean, sea.seconds);
            let long_m = long_m(boat.sort, boat.look);
            let size = Vec3::new(wide_m(boat.sort, long_m) as f32, 1.0, long_m as f32);
            self.hulls.push((boat.id, place, size));
            let has_people = away_m < PEOPLE_WITHIN_M && boat.sort != SeaSort::Ships;
            let is_lit =
                boat.sort == SeaSort::Ships && !(UNLIT_HOURS.0..UNLIT_HOURS.1).contains(&hour);
            let known = self.drawn.get(&boat.id);
            if let Some(out) = known.filter(|out| {
                (out.look, out.has_people, out.lights.is_some()) == (look, has_people, is_lit)
            }) {
                for instance in std::iter::once(out.instance).chain(out.lights) {
                    let _ = render.set_instance_transform(instance, place);
                }
                continue;
            }
            // One that cannot be drawn is left out.
            if let Some(instance) = self.draw(render, look, has_people, place) {
                let out = Out {
                    look,
                    has_people,
                    instance,
                    lights: is_lit
                        .then(|| self.light(render, boat.look, place))
                        .flatten(),
                };
                if let Some(old) = self.drawn.insert(boat.id, out) {
                    old.goes(render);
                }
            }
        }
    }

    /// Lights a ship of a look.
    fn light(
        &mut self,
        render: &mut dyn RenderPort,
        number: u64,
        place: Transform,
    ) -> Option<InstanceHandle> {
        if self.lit.is_none() {
            let lit = MaterialDesc {
                emissive: SHIP_LIGHTS_CD_M2,
                ..MaterialDesc::default()
            };
            self.lit = render.create_material(lit).ok();
        }
        let material = self.lit?;
        let mesh = match self.lights.get(&number) {
            Some(mesh) => *mesh,
            None => {
                let shape = ship_lights_mesh(number, ship_size(number));
                let mesh = render.create_mesh(shape).ok()?;
                self.lights.insert(number, mesh);
                mesh
            }
        };
        render
            .spawn_instance(InstanceDesc::new(mesh, material, place))
            .ok()
    }

    fn draw(
        &mut self,
        render: &mut dyn RenderPort,
        look: Look,
        has_people: bool,
        place: Transform,
    ) -> Option<InstanceHandle> {
        if self.material.is_none() {
            let painted = MaterialDesc {
                roughness: 0.5,
                ..MaterialDesc::default()
            };
            self.material = render.create_material(painted).ok();
        }
        let material = self.material?;
        let mesh = match self.meshes.get(&(look, has_people)) {
            Some(mesh) => *mesh,
            None => {
                let mesh = render.create_mesh(mesh_of(look, has_people)).ok()?;
                self.meshes.insert((look, has_people), mesh);
                mesh
            }
        };
        render
            .spawn_instance(InstanceDesc::new(mesh, material, place))
            .ok()
    }
}

/// How far a boat with its sails set so leans to its left in a wind of so many metres per
/// second, in radians.
fn leans_rad((sort, _, trim, is_left): Look, blows_m_s: f64) -> f64 {
    let leans = LEANS_RAD.get(trim).copied().unwrap_or(0.0) * blows_m_s;
    match (sort == SeaSort::Sails, is_left) {
        (false, _) => 0.0,
        (true, true) => leans.min(LEANS_MOST_RAD),
        (true, false) => -leans.min(LEANS_MOST_RAD),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_geo::{Geodetic, LocalFrame};

    fn boat(heading_rad: f64) -> Voyage {
        Voyage {
            id: 5,
            at: Geodetic::from_degrees(34.0, -118.53, 0.0).to_ecef(),
            heading_rad,
            look: 2,
            sort: SeaSort::Sails,
        }
    }

    #[test]
    fn sails_are_out_to_the_lee_and_the_boat_leans_that_way() {
        // Heading north in a wind that blows east.
        let boat = boat(0.0);
        let look = look_of(&boat, (8.0, 0.0));
        assert_eq!((look.2, look.3), (1, false));
        let place = lies(&boat, leans_rad(look, 8.0), &Ocean::calm(0.0), 0.0);
        let frame = LocalFrame::at(Geodetic::from_ecef(boat.at));
        let mast = frame.direction_to_local(place.rotation.rotate(Vec3::Y).as_dvec3());
        assert!(mast.x > 0.1 && mast.y > 0.9, "{mast:?}");
        let bow = frame.direction_to_local(place.rotation.rotate(-Vec3::Z).as_dvec3());
        assert!(bow.z < -0.95, "{bow:?}");
        // A wind that blows north is from behind, and one that blows south from ahead.
        assert_eq!(look_of(&boat, (0.0, 8.0)).2, 2);
        assert_eq!(look_of(&boat, (0.0, -8.0)).2, 0);
    }

    #[test]
    fn somebody_on_a_board_makes_strokes_with_the_same_few_meshes() {
        let routes = [SeaRoute {
            points: vec![
                (Geodetic::from_degrees(33.99, -118.53, 0.0), 0.0),
                (Geodetic::from_degrees(34.01, -118.53, 0.0), 0.0),
            ],
            speed_m_s: 1.4,
            every_s: 60.0,
            share: 1.0,
            sort: SeaSort::Paddles,
        }];
        let mut ports = ClientPorts::null();
        let mut layer = VoyageLayer::default();
        let eye = Geodetic::from_degrees(34.0, -118.53, 5.0).to_ecef();
        let sea = (&SeaDesc::default(), 0.5);
        let mut steps = std::collections::BTreeSet::new();
        for frame in 0..300 {
            let now = (40_000.0 + f64::from(frame) * 0.1, 11.0, ((2.0, 0.0), 2.0));
            layer.update(&mut ports, &routes, eye, now, sea);
            steps.extend(layer.drawn.values().map(|out| out.look.2));
        }
        assert_eq!(steps.len(), STROKE_STEPS as usize);
        assert_eq!(ports.render.stats().instances, layer.count());
        assert!(layer.meshes.len() <= 5 * (STROKE_STEPS as usize + 1));
        let mesh = mesh_of((SeaSort::Paddles, 1, 3, false), true);
        let top = mesh
            .positions
            .iter()
            .map(|at| at[1])
            .fold(f32::MIN, f32::max);
        assert!((1.6..1.9).contains(&top), "{top}");
    }

    #[test]
    fn those_near_have_people_and_all_go_at_night() {
        let routes = [SeaRoute {
            points: vec![
                (Geodetic::from_degrees(33.98, -118.53, 0.0), 60.0),
                (Geodetic::from_degrees(34.02, -118.53, 0.0), 60.0),
            ],
            speed_m_s: 3.0,
            every_s: 150.0,
            share: 1.0,
            sort: SeaSort::Sails,
        }];
        let mut ports = ClientPorts::null();
        let mut layer = VoyageLayer::default();
        let eye = Geodetic::from_degrees(34.0, -118.53, 5.0).to_ecef();
        let sea = (&SeaDesc::default(), 0.5);
        for frame in 0..60 {
            let now = (40_000.0 + f64::from(frame), 14.0, ((6.0, 1.0), 7.0));
            layer.update(&mut ports, &routes, eye, now, sea);
        }
        assert!(layer.count() > 5, "{}", layer.count());
        assert_eq!(layer.hulls().len(), layer.count());
        assert_eq!(ports.render.stats().instances, layer.count());
        assert!(layer.drawn.values().any(|out| out.has_people));
        layer.update(
            &mut ports,
            &routes,
            eye,
            (40_100.0, 23.0, ((6.0, 1.0), 7.0)),
            sea,
        );
        assert_eq!(ports.render.stats().instances, 0);
    }

    #[test]
    fn ships_are_seen_from_far_off_and_are_lit_at_night() {
        let at = |north, east| (Geodetic::from_degrees(north, east, 0.0), 0.0);
        let routes = [SeaRoute {
            points: vec![at(33.90, -118.45), at(33.91, -118.45)],
            speed_m_s: 0.0,
            every_s: 0.0,
            share: 1.0,
            sort: SeaSort::Ships,
        }];
        let mut ports = ClientPorts::null();
        let mut layer = VoyageLayer::default();
        let eye = Geodetic::from_degrees(34.01, -118.50, 30.0).to_ecef();
        let sea = (&SeaDesc::default(), 0.5);
        for (hour, instances) in [(12.0, 1), (22.0, 2), (3.0, 2), (9.0, 1)] {
            let now = (40_000.0, hour, ((3.0, 0.0), 3.5));
            layer.update(&mut ports, &routes, eye, now, sea);
            assert_eq!(layer.count(), 1);
            assert_eq!(ports.render.stats().instances, instances, "{hour}");
        }
    }
}
