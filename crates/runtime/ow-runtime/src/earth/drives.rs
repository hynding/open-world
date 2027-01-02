//! The drives to the garages of houses, the paths to their doors, and car parks.
//!
//! Where they are comes from the built tiles, and how high from the ground that is drawn, for
//! they lie along it. The land near the camera is cut into patches, each one mesh: small ones
//! for the drives and paths, and larger ones that reach farther for car parks. They are drawn
//! only here and are nothing to anybody else.

use crate::ClientPorts;
use crate::earth::built::BuiltLayer;
use crate::earth::terrain::TerrainLayer;
use crate::earth::tiles::TileInbox;
use crate::steps;
use ow_built::{GeoPoint, PavedWay, WayKind};
use ow_geo::{GeoRect, Geodetic, LocalFrame, MEAN_RADIUS_M, TileId};
use ow_math::{DVec3, Transform, hypot};
use ow_port_render::{
    InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshData, MeshHandle, RenderPort,
};
use ow_port_task::TaskId;
use std::collections::{BTreeMap, BTreeSet};

/// One size of patches.
struct Patches {
    /// The level of the tiles that are patches.
    level: u8,
    /// How far from the camera they are drawn, in metres.
    reach_m: f64,
    /// The coarsest ground they are laid on.
    ground_from: u8,
    /// How long the pieces are they are laid in at most, in metres.
    piece_m: f64,
}

/// The patches of drives and paths, of car parks, of runways, which are looked for from the
/// air, of sports grounds, and of the paving before shops and offices. They are 76 m and 153 m
/// across.
const PATCHES: [Patches; 5] = [
    Patches {
        level: 18,
        reach_m: 130.0,
        ground_from: 15,
        piece_m: 1.6,
    },
    Patches {
        level: 17,
        reach_m: 420.0,
        ground_from: 15,
        piece_m: 2.5,
    },
    Patches {
        level: 17,
        reach_m: 2_500.0,
        ground_from: 12,
        piece_m: 5.0,
    },
    Patches {
        level: 17,
        reach_m: 700.0,
        ground_from: 14,
        piece_m: 2.0,
    },
    Patches {
        level: 18,
        reach_m: 260.0,
        ground_from: 15,
        piece_m: 2.0,
    },
];
/// What is laid with each of them.
const KINDS: [WayKind; 5] = [
    WayKind::ToADoor,
    WayKind::CarPark,
    WayKind::Airfield,
    WayKind::Ground,
    WayKind::Frontage,
];
/// How many times farther than it is drawn from a patch is kept.
const KEEPS: f64 = 1.2;
/// How soon a job that finds the ways of a tile is done, among the tiles themselves.
const PRIORITY: f32 = 0.0;
/// How many tiles have their ways found at once: a tile may have hundreds of houses.
const MOST_FOUND_AT_ONCE: usize = 6;
/// How far down their sides go, in metres.
const DEEP_M: f64 = 0.35;

/// A patch that is drawn, how fine the ground was under it and how many ways it has.
struct Patch {
    held: Option<(MeshHandle, InstanceHandle)>,
    /// How fine the ground was, how many ways there were, and how often their tiles had been
    /// made anew.
    made_of: (u8, usize, u32),
}

/// A tile, and which of [`PATCHES`] it is asked about for.
type PatchId = (usize, TileId);

/// What lies on the land of a built tile.
struct Known {
    ways: Vec<PavedWay>,
    /// How many tiles next to it were there, for what depends on their roads.
    beside: usize,
    /// How often the tile had been made anew then.
    renewals: u32,
    /// The patches that have some of it, and how many ways.
    patches: BTreeMap<PatchId, usize>,
}

impl Known {
    fn of(ways: Vec<PavedWay>, (beside, renewals): (usize, u32)) -> Self {
        let mut patches = BTreeMap::new();
        for way in &ways {
            *patches.entry(patch_of(way)).or_insert(0) += 1;
        }
        Self {
            ways,
            beside,
            renewals,
            patches,
        }
    }
}

/// Which of [`PATCHES`] a way is laid with.
fn size_of(way: &PavedWay) -> usize {
    KINDS.iter().position(|kind| *kind == way.kind).unwrap_or(0)
}

/// The patch that a way is in.
fn patch_of(way: &PavedWay) -> PatchId {
    let which = size_of(way);
    let [first, ..] = way.corners;
    let (latitude, longitude) = (
        first.latitude_deg.to_radians(),
        first.longitude_deg.to_radians(),
    );
    let level = PATCHES[which].level;
    (which, TileId::containing(level, latitude, longitude))
}

/// The drives and paths round the camera.
#[derive(Default)]
pub(crate) struct DriveLayer {
    /// Those of each built tile near the camera, by which of [`PATCHES`] they are laid with.
    known: BTreeMap<PatchId, Known>,
    patches: BTreeMap<PatchId, Patch>,
    material: Option<MaterialHandle>,
    waiting: usize,
    /// The jobs that find the ways of tiles: which tile it is, and how many there were next to
    /// it.
    finding: BTreeMap<TaskId, (PatchId, (usize, u32))>,
}

/// The area within some metres of a place.
fn within(at: Geodetic, reach_m: f64) -> GeoRect {
    GeoRect {
        west_rad: at.longitude_rad,
        south_rad: at.latitude_rad,
        east_rad: at.longitude_rad,
        north_rad: at.latitude_rad,
    }
    .expanded(reach_m / MEAN_RADIUS_M / at.latitude_rad.cos().max(0.1))
}

pub(super) fn linear([red, green, blue]: [u8; 3]) -> [f32; 4] {
    let channel = |value: u8| {
        let share = f32::from(value) / 255.0;
        if share <= 0.040_45 {
            share / 12.92
        } else {
            ((share + 0.055) / 1.055).powf(2.4)
        }
    };
    [channel(red), channel(green), channel(blue), 1.0]
}

/// Lays a way along the ground. `ground` gives the height at a place, in metres above the
/// ellipsoid. A way whose ground is not all known is left out.
fn lay(
    mesh: &mut MeshData,
    frame: &LocalFrame,
    way: &PavedWay,
    ground: &dyn Fn(GeoPoint) -> Option<f64>,
) {
    let [a, b, c, d] = way.corners;
    let mix = |from: GeoPoint, to: GeoPoint, share: f64| {
        GeoPoint::new(
            from.longitude_deg + (to.longitude_deg - from.longitude_deg) * share,
            from.latitude_deg + (to.latitude_deg - from.latitude_deg) * share,
        )
    };
    let piece_m = PATCHES[size_of(way)].piece_m;
    let count = |long_m: f64| (long_m / piece_m).ceil().max(1.0) as usize;
    let (pieces, across) = (count(way.long_m), count(way.wide_m));
    // The heights at twice as many places each way as there are corners.
    let place = |on: usize, step: usize| {
        let on = on as f64 / (pieces * 2) as f64;
        let (left, right) = (mix(a, d, on), mix(b, c, on));
        mix(left, right, step as f64 / (across * 2) as f64)
    };
    let known: Option<Vec<Vec<f64>>> = (0..=pieces * 2)
        .map(|on| {
            (0..=across * 2)
                .map(|step| ground(place(on, step)))
                .collect()
        })
        .collect();
    let Some(known) = known else { return };
    let height = |on: Option<usize>, step: Option<usize>| -> Option<f64> {
        known.get(on?)?.get(step?).copied()
    };
    // Where the ground bulges between two corners both are lifted, so that it stays under.
    let lifted_m = |on: usize, step: usize| {
        let here = height(Some(on), Some(step)).unwrap_or(0.0);
        let toward = |by: (isize, isize)| {
            let at = |times: isize| {
                height(
                    on.checked_add_signed(by.0 * times),
                    step.checked_add_signed(by.1 * times),
                )
            };
            Some(at(1)? - (here + at(2)?) * 0.5)
        };
        let ways = (-1..=1).flat_map(|on| (-1..=1).map(move |step| (on, step)));
        here + ways.filter_map(toward).fold(0.0, f64::max)
    };
    // Rows from the house to the road, each from side to side.
    let mut rows: Vec<Vec<DVec3>> = Vec::new();
    for piece in 0..=pieces {
        let row = (0..=across).map(|step| {
            let (on, step) = (piece * 2, step * 2);
            let (at, height_m) = (place(on, step), lifted_m(on, step) + way.over_m);
            let at = Geodetic::from_degrees(at.latitude_deg, at.longitude_deg, height_m);
            frame.to_local(at.to_ecef())
        });
        rows.push(row.collect());
    }
    let color = linear(way.color);
    let mut face = |corners: [DVec3; 4]| {
        let [p, q, r, s] = corners;
        let normal = (r - p).cross(s - q).normalize_or(DVec3::Y).as_vec3();
        let first = mesh.positions.len() as u32;
        for corner in corners {
            mesh.positions.push(corner.as_vec3().to_array());
            mesh.normals.push(normal.to_array());
            mesh.colors.push(color);
        }
        let turns = [0, 1, 2, 0, 2, 3];
        mesh.indices.extend(turns.map(|corner| first + corner));
    };
    let down = DVec3::Y * -DEEP_M;
    for pair in rows.windows(2) {
        let [near, far] = pair else { continue };
        for (house, road) in near.windows(2).zip(far.windows(2)) {
            if let ([p, q], [s, r]) = (house, road) {
                face([*s, *r, *q, *p]);
            }
        }
        if way.kind != WayKind::ToADoor {
            continue;
        }
        if let (Some(p), Some(s)) = (near.first(), far.first()) {
            face([*p + down, *s + down, *s, *p]);
        }
        if let (Some(q), Some(r)) = (near.last(), far.last()) {
            face([*r + down, *q + down, *q, *r]);
        }
    }
}

impl DriveLayer {
    /// Whether every patch in reach is drawn.
    pub(crate) fn is_settled(&self) -> bool {
        self.waiting == 0
    }

    /// Whether what it knows is of the tiles as they are, and none has been made anew since.
    pub(crate) fn is_up_to(&self, built: &BuiltLayer) -> bool {
        let mut known = self.known.iter();
        known.all(|((_, id), known)| known.renewals == built.renewals_of(*id))
    }

    /// The ways of the built tiles near the camera.
    pub(crate) fn ways(&self) -> impl Iterator<Item = &PavedWay> {
        self.known.values().flat_map(|known| &known.ways)
    }

    /// Runs one frame for an eye at `eye`, in Earth-centred metres.
    pub(crate) fn update(
        &mut self,
        ports: &mut ClientPorts,
        inbox: &mut TileInbox,
        eye: DVec3,
        terrain: &TerrainLayer,
        built: &BuiltLayer,
    ) {
        let eye = Geodetic::from_ecef(eye);
        let above_m = terrain
            .ground_height_m(eye.latitude_rad, eye.longitude_rad)
            .map_or(f64::INFINITY, |ground| (eye.height_m - ground).max(0.0));
        // The built tiles in reach of each size of patches.
        let mut shown: Vec<PatchId> = Vec::new();
        for (which, patches) in PATCHES.iter().enumerate() {
            if above_m < patches.reach_m {
                let near = built.shown_in(&within(eye, patches.reach_m * KEEPS));
                shown.extend(near.into_iter().map(|id| (which, id)));
            }
        }
        self.known.retain(|id, _| shown.contains(id));
        if !self.finding.is_empty() {
            inbox.collect_jobs(ports);
        }
        while let Some(((id, as_of), output)) = inbox.take_job(|job| self.finding.remove(&job)) {
            let ways = steps::outcome(output).filter(|_| shown.contains(&id));
            if let Some(ways) = ways {
                self.known.insert(id, Known::of(ways, as_of));
            }
        }
        let beside = |id: &PatchId| {
            if KINDS[id.0] == WayKind::Frontage {
                built.count_beside(id.1)
            } else {
                0
            }
        };
        for id in &shown {
            if self.finding.len() >= MOST_FOUND_AT_ONCE {
                break;
            }
            let (beside, renewals) = (beside(id), built.renewals_of(id.1));
            if self.finding.values().any(|(found, _)| found == id) {
                continue;
            }
            if self
                .known
                .get(id)
                .is_some_and(|known| (known.beside, known.renewals) == (beside, renewals))
            {
                continue;
            }
            if let Some(find) = built.ways_in(id.1, KINDS[id.0]) {
                let job = steps::spawn(ports.task.as_mut(), PRIORITY, find);
                self.finding.insert(job, (*id, (beside, renewals)));
                continue;
            }
            self.known
                .insert(*id, Known::of(Vec::new(), (beside, renewals)));
        }
        let is_known = |id: &&PatchId| {
            let known = self.known.get(*id);
            known.is_some_and(|known| {
                known.beside == beside(id) && known.renewals == built.renewals_of(id.1)
            })
        };
        self.waiting = shown.len() - shown.iter().filter(is_known).count();

        let mut around: BTreeMap<PatchId, (usize, u32)> =
            self.patches.keys().map(|id| (*id, (0, 0))).collect();
        for known in self.known.values() {
            for (id, count) in &known.patches {
                let all = around.entry(*id).or_insert((0, 0));
                *all = (all.0 + count, all.1 + known.renewals);
            }
        }
        let render = ports.render.as_mut();
        let mut kept = BTreeSet::new();
        let mut next: Option<(f64, PatchId, (u8, usize, u32))> = None;
        for (id, (count, renewals)) in around {
            let (which, tile) = id;
            let bounds = tile.bounds();
            let (latitude, longitude) = bounds.clamp(eye.latitude_rad, eye.longitude_rad);
            let east = (longitude - eye.longitude_rad) * eye.latitude_rad.cos();
            let away_m = hypot(latitude - eye.latitude_rad, east) * MEAN_RADIUS_M;
            let patch = self.patches.get(&id);
            let reach_m = PATCHES[which].reach_m * if patch.is_some() { KEEPS } else { 1.0 };
            if hypot(away_m, above_m) >= reach_m {
                continue;
            }
            // The ways of all the tiles that touch it have to be known. Until then it stays.
            let is_known = shown
                .iter()
                .filter(|on| on.0 == which && on.1.bounds().intersects(&bounds))
                .all(|on| self.known.contains_key(on));
            if count > 0 || !is_known {
                kept.insert(id);
            }
            let middle = bounds.center();
            let level = terrain.level_at(middle.latitude_rad, middle.longitude_rad);
            let made_of = (level.unwrap_or(0), count, renewals);
            let is_made = patch.is_some_and(|patch| patch.made_of == made_of);
            if count == 0 || made_of.0 < PATCHES[which].ground_from || is_made {
                continue;
            }
            self.waiting += 1;
            if is_known && next.is_none_or(|(nearest_m, ..)| away_m < nearest_m) {
                next = Some((away_m, id, made_of));
            }
        }
        let gone: Vec<PatchId> = self.patches.keys().copied().collect();
        for id in gone.into_iter().filter(|id| !kept.contains(id)) {
            if let Some(patch) = self.patches.remove(&id) {
                release(render, &patch);
            }
        }
        if let Some((_, id, made_of)) = next {
            self.waiting -= 1;
            let held = self.make(render, id, terrain);
            if let Some(old) = self.patches.insert(id, Patch { held, made_of }) {
                release(render, &old);
            }
        }
    }

    fn make(
        &mut self,
        render: &mut dyn RenderPort,
        id: PatchId,
        terrain: &TerrainLayer,
    ) -> Option<(MeshHandle, InstanceHandle)> {
        let drawn_m = terrain.drawn_height_m();
        let ground =
            |at: GeoPoint| drawn_m(at.latitude_deg.to_radians(), at.longitude_deg.to_radians());
        let middle = id.1.bounds().center();
        let frame = LocalFrame::at(Geodetic::new(
            middle.latitude_rad,
            middle.longitude_rad,
            terrain
                .ground_height_m(middle.latitude_rad, middle.longitude_rad)
                .unwrap_or(0.0),
        ));
        let mut mesh = MeshData::default();
        for way in self.ways().filter(|way| patch_of(way) == id) {
            lay(&mut mesh, &frame, way, &ground);
        }
        if mesh.indices.is_empty() {
            return None;
        }
        if self.material.is_none() {
            let paving = MaterialDesc {
                roughness: 0.95,
                ..MaterialDesc::default()
            };
            self.material = render.create_material(paving).ok();
        }
        let material = self.material?;
        let mesh = render.create_mesh(mesh).ok()?;
        let instance = render.spawn_instance(InstanceDesc {
            mesh,
            material,
            transform: Transform {
                translation: frame.origin,
                rotation: frame.orientation().as_quat(),
                ..Transform::default()
            },
            casts_shadows: false,
            visible: true,
        });
        if instance.is_err() {
            let _ = render.destroy_mesh(mesh);
        }
        Some((mesh, instance.ok()?))
    }
}

fn release(render: &mut dyn RenderPort, patch: &Patch) {
    if let Some((mesh, instance)) = patch.held {
        let _ = render.despawn_instance(instance);
        let _ = render.destroy_mesh(mesh);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_drive_lies_along_the_ground_over_a_bulge() {
        let north = |metres: f64| 34.04 + (metres / MEAN_RADIUS_M).to_degrees();
        let east = |metres: f64| -118.51 + (metres / MEAN_RADIUS_M).to_degrees() * 1.207;
        let way = PavedWay {
            corners: [
                GeoPoint::new(east(3.0), north(0.0)),
                GeoPoint::new(east(0.0), north(0.0)),
                GeoPoint::new(east(0.0), north(12.0)),
                GeoPoint::new(east(3.0), north(12.0)),
            ],
            long_m: 12.0,
            wide_m: 3.0,
            color: [178, 173, 163],
            over_m: 0.05,
            kind: WayKind::ToADoor,
        };
        // A metre higher halfway than at either end.
        let bulge = |at: GeoPoint| {
            let share = (at.latitude_deg - north(0.0)) / (north(12.0) - north(0.0));
            50.0 + (share * std::f64::consts::PI).sin()
        };
        let frame = LocalFrame::at(Geodetic::from_degrees(34.04, -118.51, 50.0));
        let mut mesh = MeshData::default();
        lay(&mut mesh, &frame, &way, &|at| Some(bulge(at)));
        assert_eq!(mesh.validate(), Ok(()));
        // Two pieces wide and eight long, each with two triangles, and as many for each side.
        assert_eq!(mesh.triangle_count(), 8 * (2 + 2) * 2);
        let tops = mesh.normals.iter().zip(&mesh.positions);
        let tops: Vec<_> = tops.filter(|(normal, _)| normal[1].abs() > 0.5).collect();
        assert_eq!(tops.len(), 8 * 2 * 4);
        for (normal, at) in tops {
            assert!(normal[1] > 0.9, "it looks up");
            let share = f64::from(-at[2]) / 12.0;
            let over = f64::from(at[1]) - (share * std::f64::consts::PI).sin();
            assert!((0.03..0.07).contains(&over), "{over} m over the ground");
        }
        let mut unknown = MeshData::default();
        lay(&mut unknown, &frame, &way, &|_| None);
        assert!(unknown.indices.is_empty());
    }
}
