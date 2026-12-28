//! The boats out at sea as they are seen: on the swell, those with sails leaning away from the
//! wind with their sails set to it, and with people aboard those that are near.

use crate::ClientPorts;
use crate::body::{Fineness, Looks, Pose, body_mesh};
use crate::sea::{swell_trains, waves};
use crate::voyages::{SeaRoute, Voyage, deck_m, lies, long_m, voyages, wide_m};
use ow_built::boat_under_way;
use ow_math::{DVec3, Transform, Vec3};
use ow_ocean::{Ocean, SwellTrain};
use ow_port_render::{
    InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshData, MeshHandle, RenderPort,
    SeaDesc,
};
use std::collections::BTreeMap;

/// How far off boats are drawn, in metres, and the most of them at once.
const SEEN_WITHIN_M: f64 = 9_000.0;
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

/// What a boat looks like: its sort, its look, and for one that sails which of the ways its
/// boom is out and whether to the left.
type Look = (bool, u64, usize, bool);

struct Out {
    look: Look,
    has_people: bool,
    instance: InstanceHandle,
}

/// The boats there are.
#[derive(Default)]
pub(crate) struct VoyageLayer {
    drawn: BTreeMap<u64, Out>,
    meshes: BTreeMap<(Look, bool), MeshHandle>,
    material: Option<MaterialHandle>,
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
    let (trim, is_left) = if boat.sails {
        trimmed(boat, wind)
    } else {
        (0, false)
    };
    (boat.sails, boat.look, trim, is_left)
}

fn mesh_of(look: Look, has_people: bool) -> MeshData {
    let (sails, number, trim, is_left) = look;
    let boom_rad = BOOMS_RAD.get(trim).copied().unwrap_or(0.5);
    let boom_rad = sails.then_some(if is_left { boom_rad } else { -boom_rad });
    let long_m = long_m(sails, number);
    let shape = (long_m, wide_m(long_m), deck_m(sails, long_m));
    let boat = boat_under_way(number * 7 + 1, shape, boom_rad);
    let mut mesh = MeshData {
        positions: boat.positions,
        normals: boat.normals,
        uvs: Vec::new(),
        colors: boat.colors,
        indices: boat.indices,
    };
    if has_people {
        let deck_m = deck_m(sails, long_m) as f32;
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
    /// the day by the sun, in a wind in metres per second east and north, on the sea `sea`
    /// says there is, which stands at `level_m`.
    pub(crate) fn update(
        &mut self,
        ports: &mut ClientPorts,
        routes: &[SeaRoute],
        eye: DVec3,
        (seconds, hour, wind): (f64, f64, (f64, f64)),
        (sea, level_m): (&SeaDesc, f64),
    ) {
        let render = ports.render.as_mut();
        let blows_m_s = wind.0.hypot(wind.1);
        let mut near: Vec<(f64, Voyage)> = voyages(routes, seconds, hour, blows_m_s)
            .into_iter()
            .map(|boat| (boat.at.distance(eye), boat))
            .filter(|(away_m, _)| *away_m < SEEN_WITHIN_M)
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        near.truncate(MOST);
        self.drawn.retain(|id, out| {
            let stays = near.iter().any(|(_, boat)| boat.id == *id);
            if !stays {
                let _ = render.despawn_instance(out.instance);
            }
            stays
        });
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
            let look = look_of(&boat, wind);
            let place = lies(&boat, leans_rad(look, blows_m_s), &ocean, sea.seconds);
            let long_m = long_m(boat.sails, boat.look);
            let size = Vec3::new(wide_m(long_m) as f32, 1.0, long_m as f32);
            self.hulls.push((boat.id, place, size));
            let has_people = away_m < PEOPLE_WITHIN_M;
            let known = self.drawn.get(&boat.id);
            if let Some(out) = known.filter(|out| out.look == look && out.has_people == has_people)
            {
                let _ = render.set_instance_transform(out.instance, place);
                continue;
            }
            // One that cannot be drawn is left out.
            if let Some(instance) = self.draw(render, look, has_people, place) {
                let out = Out {
                    look,
                    has_people,
                    instance,
                };
                if let Some(old) = self.drawn.insert(boat.id, out) {
                    let _ = render.despawn_instance(old.instance);
                }
            }
        }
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
fn leans_rad((sails, _, trim, is_left): Look, blows_m_s: f64) -> f64 {
    let leans = LEANS_RAD.get(trim).copied().unwrap_or(0.0) * blows_m_s;
    match (sails, is_left) {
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
            sails: true,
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
    fn those_near_have_people_and_all_go_at_night() {
        let routes = [SeaRoute {
            points: vec![
                (Geodetic::from_degrees(33.98, -118.53, 0.0), 60.0),
                (Geodetic::from_degrees(34.02, -118.53, 0.0), 60.0),
            ],
            speed_m_s: 3.0,
            every_s: 150.0,
            share: 1.0,
            sails: true,
        }];
        let mut ports = ClientPorts::null();
        let mut layer = VoyageLayer::default();
        let eye = Geodetic::from_degrees(34.0, -118.53, 5.0).to_ecef();
        let sea = (&SeaDesc::default(), 0.5);
        for frame in 0..60 {
            let now = (40_000.0 + f64::from(frame), 14.0, (6.0, 1.0));
            layer.update(&mut ports, &routes, eye, now, sea);
        }
        assert!(layer.count() > 5, "{}", layer.count());
        assert_eq!(layer.hulls().len(), layer.count());
        assert_eq!(ports.render.stats().instances, layer.count());
        assert!(layer.drawn.values().any(|out| out.has_people));
        layer.update(&mut ports, &routes, eye, (40_100.0, 23.0, (6.0, 1.0)), sea);
        assert_eq!(ports.render.stats().instances, 0);
    }
}
