//! Coarser copies of a mesh, for what is too far off for its small parts to be seen.

use super::hand::Hand;
use super::{Looks, Part};
use crate::errands::SOUNDS_PRIORITY;
use ow_math::{DVec3, Vec3};
use ow_port_render::MeshData;
use ow_port_task::{SteppedJob, TaskPort};
use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

/// How wide the cells are in which the details of somebody seen from some way off are drawn as
/// one, and of somebody far off, in metres. Each is about a point of a large screen there.
const MIDDLE_CELL_M: f32 = 0.03;
const FAR_CELL_M: f32 = 0.06;
/// How much narrower they are for a head and what is on it.
const ON_HEAD: f32 = 0.6;
/// From how far off somebody is drawn as from some way off and as from far off, in metres, and
/// how much nearer they come before they are drawn finer again.
const MIDDLE_FROM_M: f64 = 18.0;
const FAR_FROM_M: f64 = 50.0;
const FINER_BEFORE: f64 = 0.9;
/// Of how many people the parts are made before anybody is seen, and how urgent that is: as
/// the sounds, for the first people are seen with the first street.
const MADE_BESIDE: u64 = 200;
const BESIDE_PRIORITY: f32 = SOUNDS_PRIORITY;
/// The same where one thread does everything: before the ground, which those people stand on.
const AT_ONCE_PRIORITY: f32 = 2.0e9;

/// How fine somebody is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) enum Fineness {
    /// With fingers and eyes.
    Whole,
    /// Without what is a few centimetres small.
    Middle,
    /// With a head, a trunk and limbs.
    Far,
}

/// The mesh of a part drawn so fine.
type Made = ((Part, Fineness), Arc<MeshData>);

impl Fineness {
    /// How fine somebody at a place is drawn who is looked at from `eye` and was drawn as fine
    /// as `was`. As from afar if nobody looks.
    pub(crate) fn seen(eye: Option<DVec3>, at: DVec3, was: Option<Self>) -> Self {
        let Some(eye) = eye else {
            return Self::Far;
        };
        let far_m = eye.distance(at);
        let from = |fineness: Self, from_m: f64| {
            let is_already = was.is_some_and(|was| was >= fineness);
            far_m > from_m * if is_already { FINER_BEFORE } else { 1.0 }
        };
        if from(Self::Far, FAR_FROM_M) {
            Self::Far
        } else if from(Self::Middle, MIDDLE_FROM_M) {
            Self::Middle
        } else {
            Self::Whole
        }
    }

    /// Whether cloth, skin and hair can be told apart on somebody drawn this fine.
    pub(crate) fn shows_finish(self) -> bool {
        self != Self::Far
    }

    /// The mesh of a part of somebody drawn this fine. What is on a head lies close over what
    /// is under it, and is drawn a little finer to stay there.
    ///
    /// Each is made once: there are a few dozen, and a street full of people comes into sight
    /// at a time.
    pub(crate) fn of(self, part: Part) -> Arc<MeshData> {
        static MADE: Mutex<Vec<Made>> = Mutex::new(Vec::new());
        let part = self.plainer(part);
        let known = |own: &mut Vec<Made>, fineness: Self| {
            let made = own.iter().find(|(of, _)| *of == (part, fineness));
            made.map(|(_, mesh)| Arc::clone(mesh))
        };
        // What was held by one that stopped half way is whole all the same. Nothing is made
        // while it is held, so that whoever draws a frame does not wait for one made beside it.
        let held = || MADE.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(mesh) = known(&mut held(), self) {
            return mesh;
        }
        let keep = |fineness: Self, mesh: MeshData| {
            let mut made = held();
            known(&mut made, fineness).unwrap_or_else(|| {
                let mesh = Arc::new(mesh);
                made.push(((part, fineness), Arc::clone(&mesh)));
                mesh
            })
        };
        // The coarser ones are made out of the whole one, which whoever comes nearer needs.
        let whole = known(&mut held(), Self::Whole);
        let whole = whole.unwrap_or_else(|| keep(Self::Whole, part.mesh()));
        let by = if part.is_on_head() { ON_HEAD } else { 1.0 };
        let cell_m = match self {
            Self::Whole => return whole,
            Self::Middle => MIDDLE_CELL_M,
            Self::Far => FAR_CELL_M,
        };
        keep(self, coarser(&whole, cell_m * by))
    }

    /// Has what most people are made of made beside the frames, or a part at a time where
    /// there is no other thread, before the first of them come into sight. Asking again does
    /// nothing.
    pub(crate) fn make_beside(task: &mut dyn TaskPort) {
        let able = task.capabilities();
        if able.runs_inline {
            return;
        }
        static ASKED: AtomicBool = AtomicBool::new(false);
        if ASKED.swap(true, Ordering::Relaxed) {
            return;
        }
        let priority = if able.parallelism < 2 {
            AT_ONCE_PRIORITY
        } else {
            BESIDE_PRIORITY
        };
        task.spawn_stepped(priority, Self::in_steps());
    }

    /// Makes what most people are made of, a part in a step.
    fn in_steps() -> SteppedJob {
        let mut parts = [Self::Far, Self::Middle].into_iter().flat_map(|fineness| {
            let all = (0..MADE_BESIDE).flat_map(|id| Part::all(Looks::of(id)));
            all.map(move |(part, _)| (fineness, part))
        });
        Box::new(move || {
            // Many have the same parts, which takes no time.
            let Some((fineness, part)) = parts.next() else {
                return Some(Box::new(()));
            };
            let _ = fineness.of(part);
            None
        })
    }

    /// A part without what nobody can make out on somebody who is drawn this fine, so that as
    /// few as can be are made when a street full of people comes into sight.
    pub(crate) fn plainer(self, part: Part) -> Part {
        match (self, part) {
            (Self::Middle | Self::Far, Part::Head(face)) => Part::Head(face.of_anybody()),
            (Self::Middle | Self::Far, Part::Forearm(_)) => Part::Forearm(Hand::STRAIGHT),
            (Self::Middle | Self::Far, Part::Hand(_)) => Part::Hand(Hand::STRAIGHT),
            (Self::Far, Part::Chest(worn)) => Part::Chest(worn.seen_afar()),
            _ => part,
        }
    }
}

/// The cell of a grid that a place is in, and in which direction its surface looks there, roughly.
type Spot = ([i32; 3], u8);

/// What comes together in one vertex.
#[derive(Default, Clone, Copy)]
struct Sum {
    normal: Vec3,
    color: [f32; 4],
    of: f32,
}

/// The mesh with everything within a cell of a grid `cell_m` metres wide drawn as one point.
///
/// What is thinner than a cell becomes flat, and small parts go. The colours of what comes
/// together are mixed: a mesh of something with another thing over it is better made of the two
/// done one by one. It has no places of a texture but one.
fn coarser(mesh: &MeshData, cell_m: f32) -> MeshData {
    let mut spots: Vec<Spot> = Vec::with_capacity(mesh.positions.len());
    for (index, position) in mesh.positions.iter().enumerate() {
        let cell = position.map(|at| (at / cell_m).floor() as i32);
        let normal = mesh.normals.get(index).copied().unwrap_or_default();
        let looks = normal
            .iter()
            .fold(0, |bits, along| bits << 1 | u8::from(*along < 0.0));
        spots.push((cell, looks));
    }
    // The spots get numbers in their order, and so do the cells, which hold a few each.
    let mut order: Vec<u32> = (0..spots.len() as u32).collect();
    order.sort_unstable_by_key(|index| spots[*index as usize]);
    let mut numbered = vec![(0, 0); spots.len()];
    let (mut spot_count, mut cell_count) = (0, 0);
    let mut last: Option<Spot> = None;
    for index in order {
        let spot = spots[index as usize];
        spot_count += usize::from(last != Some(spot));
        cell_count += usize::from(last.is_none_or(|last| last.0 != spot.0));
        last = Some(spot);
        numbered[index as usize] = (spot_count - 1, cell_count - 1);
    }
    let mut places = vec![(Vec3::ZERO, 0.0); cell_count];
    let mut sums = vec![Sum::default(); spot_count];
    for (index, (spot, cell)) in numbered.iter().enumerate() {
        let position = Vec3::from_array(mesh.positions[index]);
        let place: &mut (Vec3, f32) = &mut places[*cell];
        *place = (place.0 + position, place.1 + 1.0);
        let sum = &mut sums[*spot];
        sum.normal += Vec3::from_array(mesh.normals.get(index).copied().unwrap_or_default());
        let color = mesh.colors.get(index).copied().unwrap_or([1.0; 4]);
        for (into, own) in sum.color.iter_mut().zip(color) {
            *into += own;
        }
        sum.of += 1.0;
    }
    let middle_of = |cell: usize| {
        let (sum, of) = places[cell];
        sum * (1.0 / of)
    };
    let mut out = MeshData::default();
    let mut numbers: Vec<Option<u32>> = vec![None; spot_count];
    let mut known: BTreeSet<[u32; 3]> = BTreeSet::new();
    for corners in mesh.indices.as_chunks::<3>().0 {
        let [Some(a), Some(b), Some(c)] =
            corners.map(|corner| numbered.get(corner as usize).copied())
        else {
            continue;
        };
        if a.1 == b.1 || b.1 == c.1 || c.1 == a.1 {
            continue;
        }
        let three = [a, b, c];
        // One that was folded over by that looks into the body, and others cover it.
        let at = three.map(|(_, cell)| middle_of(cell));
        let faces = (at[1] - at[0]).cross(at[2] - at[0]);
        let is_folded = three
            .iter()
            .any(|(spot, _)| faces.dot(sums[*spot].normal) <= 0.0);
        if is_folded {
            continue;
        }
        let triangle = three.map(|(spot, cell)| {
            *numbers[spot].get_or_insert_with(|| {
                let sum = sums[spot];
                out.positions.push(middle_of(cell).to_array());
                let normal = sum.normal.normalize_or(Vec3::Y);
                out.normals.push(normal.to_array());
                out.colors.push(sum.color.map(|own| own / sum.of));
                out.positions.len() as u32 - 1
            })
        });
        // The same one from another corner is the same one.
        let first = (0..3).min_by_key(|first| triangle[*first]).unwrap_or(0);
        if known.insert([0, 1, 2].map(|next| triangle[(first + next) % 3])) {
            out.indices.extend(triangle);
        }
    }
    if !mesh.uvs.is_empty() {
        out.uvs = vec![[0.0, 0.0]; out.positions.len()];
    }
    out
}

#[cfg(test)]
mod tests {
    use super::super::{Looks, Pose, body_mesh};
    use super::*;

    fn somebody(fineness: Fineness) -> MeshData {
        let mut mesh = MeshData::default();
        let of = ([0.7, 0.2, 0.2, 1.0], Looks::of(3));
        body_mesh(&mut mesh, 1.8, 0.0, of, &Pose::standing(), fineness);
        mesh
    }

    fn reach(mesh: &MeshData, axis: usize) -> (f32, f32) {
        let along = mesh.positions.iter().map(|at| at[axis]);
        along.fold((f32::MAX, f32::MIN), |(low, high), at| {
            (low.min(at), high.max(at))
        })
    }

    #[test]
    fn whoever_is_far_off_is_as_large_and_much_plainer() {
        let whole = somebody(Fineness::Whole);
        let middle = somebody(Fineness::Middle);
        let far = somebody(Fineness::Far);
        let count = whole.triangle_count();
        assert!(
            middle.triangle_count() * 5 < count * 2,
            "{}",
            middle.triangle_count()
        );
        assert!(far.triangle_count() * 8 < count, "{}", far.triangle_count());
        for (mesh, cell_m) in [(&middle, MIDDLE_CELL_M), (&far, FAR_CELL_M)] {
            mesh.validate().unwrap();
            for axis in 0..3 {
                let (was, is) = (reach(&whole, axis), reach(mesh, axis));
                assert!((was.0 - is.0).abs() < cell_m && (was.1 - is.1).abs() < cell_m);
            }
        }
    }

    #[test]
    fn a_step_to_and_fro_changes_nothing() {
        let at =
            |far_m: f64, was| Fineness::seen(Some(DVec3::ZERO), DVec3::new(far_m, 0.0, 0.0), was);
        assert_eq!(at(17.0, None), Fineness::Whole);
        assert_eq!(at(19.0, None), Fineness::Middle);
        assert_eq!(at(17.0, Some(Fineness::Middle)), Fineness::Middle);
        assert_eq!(at(15.0, Some(Fineness::Middle)), Fineness::Whole);
        assert_eq!(at(48.0, Some(Fineness::Far)), Fineness::Far);
        assert_eq!(at(48.0, Some(Fineness::Middle)), Fineness::Middle);
        assert_eq!(Fineness::seen(None, DVec3::ZERO, None), Fineness::Far);
    }
}
