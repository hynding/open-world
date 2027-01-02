//! Lays what is stuck to a vehicle, such as the hole of a shot, on the vehicle as it is drawn.
//!
//! The server knows a vehicle by the simple shapes that others bump into, and those lie some
//! centimetres inside or outside the painted sheets.

use crate::body::{Fineness, Looks};
use crate::carried::facing_out;
use crate::primitives::figure_mesh_of;
use ow_math::{Transform, Vec3};
use ow_port_render::MeshData;
use ow_session::{Appearance, CarriedAt, Dents, NetId, OnHull, ReplicatedEntity, Snapshot};
use std::collections::BTreeMap;

/// How far out of the place the server names and how far in from it the sheet is looked for, in
/// metres.
const OUT_M: f32 = 0.5;
const IN_M: f32 = 0.9;
/// How far over the sheet something lies, in metres.
const OVER_M: f32 = 0.002;

/// Where things lie on the sheets of vehicles.
#[derive(Debug, Default)]
pub(crate) struct InSkins {
    /// Each thing with the dents its vehicle had when it was laid there, and where that was and
    /// which way is out, along the axes of the vehicle. `None` where there is no sheet.
    lain: BTreeMap<NetId, (Dents, Option<(Vec3, Vec3)>)>,
}

/// Where a line from `from` along the unit direction `way` first meets a mesh within `most_m`,
/// and which way the mesh faces there, towards where the line comes from.
fn met(mesh: &MeshData, from: Vec3, way: Vec3, most_m: f32) -> Option<(Vec3, Vec3)> {
    let corner = |index: u32| {
        let at = mesh.positions.get(index as usize)?;
        Some(Vec3::new(at[0], at[1], at[2]))
    };
    let mut nearest: Option<(f32, Vec3)> = None;
    for triangle in mesh.indices.chunks_exact(3) {
        let &[a, b, c] = triangle else { continue };
        let (Some(a), Some(b), Some(c)) = (corner(a), corner(b), corner(c)) else {
            continue;
        };
        let (ab, ac) = (b - a, c - a);
        let across = way.cross(ac);
        let size = ab.dot(across);
        if size.abs() < 1e-9 {
            continue;
        }
        let to = from - a;
        let u = to.dot(across) / size;
        let over = to.cross(ab);
        let v = way.dot(over) / size;
        let far_m = ac.dot(over) / size;
        let is_within = u >= 0.0 && v >= 0.0 && u + v <= 1.0;
        let is_first = nearest.is_none_or(|(before_m, _)| far_m < before_m);
        if is_within && (0.0..=most_m).contains(&far_m) && is_first {
            nearest = Some((far_m, ab.cross(ac)));
        }
    }
    let (far_m, normal) = nearest?;
    let normal = normal.normalize_or(-way);
    let out = if normal.dot(way) > 0.0 {
        -normal
    } else {
        normal
    };
    Some((from + way * far_m, out))
}

/// The same place on the sheet of a figure.
fn on_sheet(figure: &Appearance, place: OnHull) -> Option<(Vec3, Vec3)> {
    let Appearance::Figure {
        kind,
        size,
        color,
        ground_drop,
        dents,
    } = figure
    else {
        return None;
    };
    let of = (Looks::of(0), Fineness::Whole);
    let mesh = figure_mesh_of(*kind, *size, *color, *ground_drop, of, *dents);
    let out = place.out();
    met(&mesh, place.at_m() + out * OUT_M, -out, OUT_M + IN_M)
}

impl InSkins {
    /// Where to draw something of `size`, in metres, that is on a vehicle. `None` for anything
    /// else, and where the vehicle has no sheet.
    pub(crate) fn placed(
        &mut self,
        thing: &ReplicatedEntity,
        size: Vec3,
        snapshot: &Snapshot,
    ) -> Option<Transform> {
        let Appearance::Carried {
            by,
            at: CarriedAt::Hull(place),
            ..
        } = &thing.appearance
        else {
            return None;
        };
        let entities = &snapshot.entities;
        let index = entities.binary_search_by_key(by, |entity| entity.id).ok()?;
        let holder = entities.get(index)?;
        let Appearance::Figure { dents, .. } = &holder.appearance else {
            return None;
        };
        let was = self.lain.get(&thing.id).filter(|(had, _)| had == dents);
        let lies = match was {
            Some((_, lies)) => *lies,
            None => {
                let lies = on_sheet(&holder.appearance, *place);
                self.lain.insert(thing.id, (*dents, lies));
                lies
            }
        };
        let (at, out) = lies?;
        let at = at + out * (size.y * 0.5 + OVER_M);
        let held = holder.transform;
        Some(Transform {
            translation: held.translation + held.rotation.rotate(at).as_dvec3(),
            rotation: held.rotation * facing_out(out),
            scale: size,
        })
    }

    /// Forgets something that is gone.
    pub(crate) fn forget(&mut self, id: NetId) {
        self.lain.remove(&id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_math::DVec3;
    use ow_props::Prop;
    use ow_session::{PrimitiveShape, StandIn};

    #[test]
    fn a_hole_lies_on_the_sheet_of_a_car_and_not_under_it() {
        let car = Appearance::Figure {
            kind: StandIn::Car,
            size: Vec3::new(1.8, 1.45, 4.5),
            color: [0.6, 0.05, 0.05, 1.0],
            ground_drop: 0.7,
            dents: Dents::NONE,
        };
        let hole = |inside_m: f32, up_m: f32| ReplicatedEntity {
            id: NetId(9),
            transform: Transform::IDENTITY,
            appearance: Appearance::Carried {
                by: NetId(4),
                at: CarriedAt::Hull(OnHull::new(Vec3::new(0.9 - inside_m, up_m, 0.3), Vec3::X)),
                shape: PrimitiveShape::Prop(Prop::ShotHole),
                size: Vec3::new(0.05, 0.004, 0.05),
                color: [0.4, 0.4, 0.4, 1.0],
                lights_m: 0.0,
            },
            guise: None,
        };
        let snapshot = Snapshot {
            tick: 1,
            entities: vec![ReplicatedEntity {
                id: NetId(4),
                transform: Transform::from_translation(DVec3::new(10.0, 0.0, 0.0)),
                appearance: car,
                guise: None,
            }],
        };
        let size = Vec3::new(0.05, 0.004, 0.05);
        let lies = |inside_m: f32, up_m: f32| {
            InSkins::default().placed(&hole(inside_m, up_m), size, &snapshot)
        };
        // The same sheet is found from a little within and a little without.
        let (within, without) = (lies(0.15, -0.1).unwrap(), lies(-0.1, -0.1).unwrap());
        assert!(within.translation.distance(without.translation) < 1e-3);
        assert!((10.6..11.0).contains(&within.translation.x), "{within:?}");
        assert!(lies(0.0, 3.0).is_none(), "there is nothing over the car");
    }
}
