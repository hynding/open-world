//! How a vehicle that has lost parts is drawn: what hangs loose stands at an angle, what
//! has come off is left out, and a part that lies by itself is drawn alone.
//!
//! What draws a vehicle writes down which vertices each part has as it goes along, in
//! [`Marks`]. Where a part has gone it draws what was behind it.

use ow_math::{Quat, Vec3};
use ow_port_render::MeshData;
use ow_vehicles::{
    Build, Held, Parts, bike_part, boat_part, car_part, helicopter_part, plane_part,
};
use std::ops::Range;

/// Which vertices of a mesh each part of a vehicle has.
#[derive(Debug)]
pub(crate) struct Marks {
    parts: Parts,
    vertices: Vec<(usize, Range<usize>)>,
}

impl Marks {
    /// For a vehicle whose parts are like this.
    pub(crate) fn new(parts: Parts) -> Self {
        Self {
            parts,
            vertices: Vec::new(),
        }
    }

    /// Whether what is behind a part can be seen.
    pub(crate) fn is_open(&self, part: usize) -> bool {
        self.parts.held(part) != Held::Fast
    }

    /// Writes down that all vertices since number `from` are of a part.
    pub(crate) fn mark(&mut self, part: usize, from: usize, mesh: &MeshData) {
        self.add(part, from..mesh.positions.len());
    }

    /// The same for these vertices.
    pub(crate) fn add(&mut self, part: usize, vertices: Range<usize>) {
        self.vertices.push((part, vertices));
    }

    /// Leaves out what has come off, and hangs what is loose from where it still holds.
    pub(crate) fn take_apart(&self, mesh: &mut MeshData, build: Build) {
        for part in self.parts.that_are(Held::Loose) {
            let Some((low, high)) = self.bounds(mesh, part) else {
                continue;
            };
            let (hinge, turned) = hangs(build, part, low, high);
            for (_, vertices) in self.vertices.iter().filter(|(it, _)| *it == part) {
                for index in vertices.clone() {
                    if let Some(at) = mesh.positions.get_mut(index) {
                        *at = (hinge + turned.rotate(Vec3::from_array(*at) - hinge)).to_array();
                    }
                    if let Some(normal) = mesh.normals.get_mut(index) {
                        *normal = turned.rotate(Vec3::from_array(*normal)).to_array();
                    }
                }
            }
        }
        if self.parts.that_are(Held::Off).next().is_some() {
            let sinks = match build {
                Build::Motorcycle => self.onto_its_fork(mesh),
                _ => None,
            };
            self.keep(mesh, &|part| {
                part.is_none_or(|part| !self.parts.is_off(part))
            });
            if let Some((about, turned)) = sinks {
                for at in &mut mesh.positions {
                    *at = (about + turned.rotate(Vec3::from_array(*at) - about)).to_array();
                }
                for normal in &mut mesh.normals {
                    *normal = turned.rotate(Vec3::from_array(*normal)).to_array();
                }
            }
        }
    }

    /// Where a motorcycle without one of its wheels tips about, and how far, until what held
    /// that wheel is on the ground.
    fn onto_its_fork(&self, mesh: &MeshData) -> Option<(Vec3, Quat)> {
        use bike_part::{FRONT_WHEEL, REAR_WHEEL};
        let (gone, stands, down) = match [FRONT_WHEEL, REAR_WHEEL].map(|it| self.parts.is_off(it)) {
            [true, false] => (FRONT_WHEEL, REAR_WHEEL, -1.0),
            [false, true] => (REAR_WHEEL, FRONT_WHEEL, 1.0),
            _ => return None,
        };
        let (low, high) = self.bounds(mesh, gone)?;
        let (from, to) = self.bounds(mesh, stands)?;
        let hub_m = (high.y - low.y) * 0.5;
        let apart_m = ((from.z + to.z) - (low.z + high.z)).abs() * 0.5;
        let foot = Vec3::new(0.0, from.y, (from.z + to.z) * 0.5);
        Some((foot, Quat::from_rotation_x(down * hub_m.atan2(apart_m))))
    }

    /// Leaves one part and nothing else, about its own middle. Gives where that was.
    pub(crate) fn only(&self, mesh: &mut MeshData, part: usize) -> Vec3 {
        self.keep(mesh, &|it| it == Some(part));
        let mut ends: Option<(Vec3, Vec3)> = None;
        for at in &mesh.positions {
            let at = Vec3::from_array(*at);
            ends = Some(ends.map_or((at, at), |(low, high)| (low.min(at), high.max(at))));
        }
        let Some((low, high)) = ends else {
            return Vec3::ZERO;
        };
        let middle = (low + high) * 0.5;
        for at in &mut mesh.positions {
            *at = (Vec3::from_array(*at) - middle).to_array();
        }
        middle
    }

    /// The box round a part.
    fn bounds(&self, mesh: &MeshData, part: usize) -> Option<(Vec3, Vec3)> {
        let of_it = self.vertices.iter().filter(|(it, _)| *it == part);
        of_it
            .flat_map(|(_, vertices)| vertices.clone())
            .filter_map(|index| mesh.positions.get(index).copied().map(Vec3::from_array))
            .fold(None, |ends, at| {
                Some(ends.map_or((at, at), |(low, high): (Vec3, Vec3)| {
                    (low.min(at), high.max(at))
                }))
            })
    }

    /// Keeps the vertices whose part, if they have one, is wanted.
    fn keep(&self, mesh: &mut MeshData, wanted: &dyn Fn(Option<usize>) -> bool) {
        let mut stays = vec![wanted(None); mesh.positions.len()];
        for (part, vertices) in &self.vertices {
            let is_wanted = wanted(Some(*part));
            for index in vertices.clone() {
                if let Some(stay) = stays.get_mut(index) {
                    *stay = is_wanted;
                }
            }
        }
        let mut new_index = Vec::with_capacity(stays.len());
        let mut count = 0_u32;
        for stay in &stays {
            new_index.push(stay.then_some(count));
            count += u32::from(*stay);
        }
        let is_in = |index: &u32| new_index.get(*index as usize).copied().flatten();
        mesh.indices = mesh
            .indices
            .as_chunks::<3>()
            .0
            .iter()
            .filter_map(|[a, b, c]| Some([is_in(a)?, is_in(b)?, is_in(c)?]))
            .flatten()
            .collect();
        retain(&mut mesh.positions, &stays);
        retain(&mut mesh.normals, &stays);
        retain(&mut mesh.colors, &stays);
        retain(&mut mesh.uvs, &stays);
    }
}

/// Keeps those whose place in `stays` says so. An empty list stays empty.
fn retain<T>(from: &mut Vec<T>, stays: &[bool]) {
    let mut stays = stays.iter();
    from.retain(|_| stays.next().copied().unwrap_or(true));
}

/// Where a loose part of a vehicle still holds and how far it has turned about there, for one
/// that reaches from `low` to `high`. The vehicle faces -Z.
fn hangs(build: Build, part: usize, low: Vec3, high: Vec3) -> (Vec3, Quat) {
    let middle = (low + high) * 0.5;
    let (x, y, z) = (
        Quat::from_rotation_x as fn(f32) -> Quat,
        Quat::from_rotation_y as fn(f32) -> Quat,
        Quat::from_rotation_z as fn(f32) -> Quat,
    );
    // -1 for what is on the left and 1 for what is on the right.
    let side = if middle.x < 0.0 { -1.0 } else { 1.0 };
    // The end of it nearest the middle of the vehicle, at its top.
    let inner = Vec3::new(if side < 0.0 { high.x } else { low.x }, high.y, middle.z);
    let front = Vec3::new(middle.x, middle.y, low.z);
    let back = Vec3::new(middle.x, middle.y, high.z);
    let right = Vec3::new(high.x, middle.y, middle.z);
    let foot = Vec3::new(middle.x, low.y, middle.z);
    let top = Vec3::new(middle.x, high.y, middle.z);
    match build {
        Build::Car => match part {
            car_part::HOOD => (Vec3::new(middle.x, high.y, high.z), x(0.36)),
            car_part::TRUNK => {
                let hinge = Vec3::new(middle.x, high.y, low.z);
                (hinge, x(-0.42))
            }
            car_part::FRONT_BUMPER | car_part::REAR_BUMPER => (right, z(0.13)),
            car_part::LEFT_DOOR | car_part::RIGHT_DOOR => (front, y(side * 0.7)),
            car_part::LEFT_MIRROR | car_part::RIGHT_MIRROR => (inner, z(-side * 1.0)),
            _ => (middle, y(side * 0.14) * z(side * 0.2)),
        },
        Build::Motorcycle => match part {
            bike_part::HEADLAMP => (back, x(0.7) * z(0.5)),
            bike_part::MUDGUARD => (front, x(0.25) * z(0.12)),
            bike_part::EXHAUST => (front, x(0.22)),
            bike_part::TAIL => (front, x(0.45)),
            _ => (middle, y(0.12) * z(0.1)),
        },
        Build::Boat => match part {
            boat_part::MOTOR => (Vec3::new(middle.x, middle.y, low.z), x(-0.55)),
            boat_part::WINDSCREEN => (Vec3::new(high.x, low.y, middle.z), z(0.2)),
            boat_part::FOREDECK => (back, x(0.16)),
            _ => (foot, z(side * 0.3)),
        },
        Build::Aeroplane | Build::Seaplane => match part {
            plane_part::LEFT_WING
            | plane_part::RIGHT_WING
            | plane_part::LEFT_TAIL
            | plane_part::RIGHT_TAIL => (inner, z(-side * 0.32)),
            plane_part::FIN => (foot, z(0.4)),
            plane_part::PROPELLER => (middle, z(0.25) * y(0.2)),
            plane_part::NOSE_GEAR => (top, x(-0.35)),
            _ => (inner, z(side * 0.22)),
        },
        Build::Jet => match part {
            plane_part::PROPELLER | plane_part::RIGHT_ENGINE => (front, x(0.14) * z(side * 0.1)),
            plane_part::LEFT_WING
            | plane_part::RIGHT_WING
            | plane_part::LEFT_TAIL
            | plane_part::RIGHT_TAIL => (inner, z(-side * 0.26)),
            plane_part::FIN => (foot, z(0.3)),
            plane_part::NOSE_GEAR => (top, x(-0.35)),
            _ => (top, z(side * 0.25)),
        },
        Build::Helicopter | Build::HeavyHelicopter => match part {
            helicopter_part::ROTOR => (middle, Quat::IDENTITY),
            helicopter_part::TAIL_ROTOR => (middle, z(0.5)),
            helicopter_part::FINS => (front, z(0.35)),
            _ => (inner, z(side * 0.25)),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::body::Looks;
    use crate::primitives::{figure_mesh_of, part_in_place};
    use ow_session::{Dents, StandIn};

    /// A vehicle of each kind: its figure, its size in metres and how far its origin is over
    /// its foot.
    const VEHICLES: [(StandIn, Vec3, f32); 15] = [
        (StandIn::Car, Vec3::new(1.8, 1.45, 4.4), 0.52),
        (StandIn::Car, Vec3::new(1.8, 1.74, 4.58), 0.52),
        (StandIn::Car, Vec3::new(1.8, 1.54, 4.09), 0.52),
        (StandIn::Car, Vec3::new(1.84, 1.73, 4.93), 0.52),
        (StandIn::Car, Vec3::new(1.8, 1.595, 4.4), 0.52),
        (StandIn::Car, Vec3::new(1.89, 1.22, 4.4), 0.46),
        (StandIn::Car, Vec3::new(2.03, 2.49, 5.59), 0.78),
        (StandIn::Car, Vec3::new(2.27, 3.19, 7.04), 1.01),
        (StandIn::Bike, Vec3::new(0.8, 1.2, 2.1), 0.5),
        (StandIn::Boat, Vec3::new(2.2, 1.3, 6.0), 0.4),
        (StandIn::Plane, Vec3::new(11.0, 2.7, 8.3), 1.2),
        (StandIn::Seaplane, Vec3::new(11.0, 3.2, 8.3), 1.7),
        (StandIn::Helicopter, Vec3::new(10.0, 2.9, 9.0), 1.2),
        (StandIn::Jet, Vec3::new(14.0, 4.3, 14.4), 1.5),
        (StandIn::HeavyHelicopter, Vec3::new(16.4, 4.9, 15.6), 2.0),
    ];
    const PAINT: [f32; 4] = [0.5, 0.1, 0.1, 1.0];

    fn drawn(of: (StandIn, Vec3, f32), dents: Dents) -> MeshData {
        let (kind, size, drop) = of;
        let looks = (Looks::of(0), crate::body::Fineness::Whole);
        figure_mesh_of(kind, size, PAINT, drop, looks, dents)
    }

    #[test]
    fn every_part_of_every_vehicle_hangs_loose_comes_off_and_lies_by_itself() {
        for of in VEHICLES {
            let build = of.0.build().unwrap();
            let whole = drawn(of, Dents::NONE);
            for (number, kind) in build.parts().iter().enumerate() {
                let name = kind.name;
                let like = |held: Held| Dents::NONE.with_parts(Parts::WHOLE.with(number, held));
                let (loose, off) = (drawn(of, like(Held::Loose)), drawn(of, like(Held::Off)));
                let alone =
                    part_in_place(build, (of.1, PAINT, of.2), Dents::NONE.of_part(number)).0;
                for mesh in [&loose, &off, &alone] {
                    assert_eq!(mesh.validate(), Ok(()), "{name}");
                }
                assert!(alone.triangle_count() >= 2, "{name} of {:?}", of.0);
                let reach = alone
                    .positions
                    .iter()
                    .flatten()
                    .fold(0.0, |most, at| f32::max(most, at.abs()));
                assert!((0.02..9.0).contains(&reach), "{name}: {reach}");
                // The main rotor is drawn apart from the helicopter.
                let flies = matches!(build, Build::Helicopter | Build::HeavyHelicopter);
                if !flies || number != helicopter_part::ROTOR {
                    assert_ne!(loose, whole, "{name} hangs");
                    assert_ne!(off, loose, "{name} is gone");
                }
            }
        }
    }

    #[test]
    fn a_dented_car_without_a_door_still_draws() {
        let parts = Parts::WHOLE
            .with(car_part::LEFT_DOOR, Held::Off)
            .with(car_part::HOOD, Held::Loose)
            .with(car_part::TRUNK, Held::Loose)
            .with(car_part::WHEELS, Held::Off);
        let dents = Dents::of(0.9, [1.0, 0.6, 0.8, 0.0]).with_parts(parts);
        for of in &VEHICLES[..5] {
            assert_eq!(drawn(*of, dents).validate(), Ok(()));
        }
    }

    #[test]
    fn a_motorcycle_without_a_wheel_rests_on_what_held_it() {
        let (kind, size, drop) = VEHICLES[5];
        let floor = -drop;
        for (gone, end) in [(bike_part::FRONT_WHEEL, -1.0), (bike_part::REAR_WHEEL, 1.0)] {
            let dents = Dents::NONE.with_parts(Parts::WHOLE.with(gone, Held::Off));
            let mesh = drawn((kind, size, drop), dents);
            let lowest = mesh
                .positions
                .iter()
                .filter(|at| at[2] * end > size.z * 0.25)
                .fold(f32::MAX, |least, at| least.min(at[1]));
            assert!((lowest - floor).abs() < 0.08, "{lowest} over {floor}");
        }
    }
}
