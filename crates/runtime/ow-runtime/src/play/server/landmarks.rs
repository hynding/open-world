//! The landmarks, made solid.
//!
//! A landmark near a player has a body that does not move, in the shape it
//! is drawn in, so that people, cars and props come up against it. One that
//! nobody is near has none.
//!
//! Where a model says what it is made of, its pieces can be broken. A car that
//! runs into one, or a blast beside it, takes a share of its strength, and one
//! with none left comes down with all that it held up. What is broken is kept
//! with the other damage of the world and mended when nobody has been near for
//! a while.

use super::PlayServer;
use super::breach::Moving;
use super::damage::Damage;
use crate::errands;
use crate::landmarks::Kept;
use crate::mods::Added;
use crate::pieces::pieces_mesh;
use crate::play::{GroundTiles, MakeTiles};
use crate::{LandmarkModel, PlacedLandmark, ServerContext};
use ow_assembly::{Holding, Piece, PieceShape, Solid};
use ow_destruction::{
    Condition, Material, damage_from, energy_to_break_j, impact_energy_j, lengths,
};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, Quat, Transform, Vec3};
use ow_port_physics::{
    BodyDesc, BodyId, BodyKind, ColliderDesc, PhysicsPort, Shape, ShapeMaker, ShapePacker,
};
use ow_port_task::{TaskId, TaskOutput, TaskPort};
use ow_port_telemetry::Severity;
use ow_session::PrimitiveShape;
use ow_sound::NoiseKind;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

/// How near a player must come for a landmark to be made solid, and how
/// far everyone must be for it to be let go again, in metres from its foot.
const SOLID_WITHIN_M: f64 = 500.0;
const LET_GO_BEYOND_M: f64 = 700.0;
/// Someone nearer than this, in metres, may be about to touch it: it is made
/// solid at once and not beside the tick.
const AT_ONCE_WITHIN_M: f64 = 200.0;
/// How soon a landmark's shape is worked out among the jobs that wait, larger
/// first: after the ground, before anything only looked at.
const MAKING_PRIORITY: f32 = 1.0e8;
/// Pieces smaller than this in every direction are drawn and not solid, in
/// metres: letters, lamps, trim.
const SOLID_LEAST_M: f32 = 0.6;
/// How many pieces of a landmark that can break share a body. Only the bodies
/// of those that break are made again.
const PIECES_IN_BODY: usize = 96;

/// A piece that is thicker than this both ways across is too much for a car,
/// in metres. It comes down only when what holds it up does.
const BREAKS_UNDER_M: f32 = 1.6;
/// How much of a long piece takes the blow, in metres of its length.
const STRUCK_LONG_M: f32 = 2.0;
/// How thick the walls of what is made of metal are, in metres: beams and
/// posts are hollow.
const METAL_WALL_M: f64 = 0.005;
/// How much of its box a model of the library is made of, as a share: a desk is mostly air,
/// and what is made of metal still more so.
const LIBRARY_FILLS: f64 = 0.1;
const LIBRARY_METAL_FILLS: f64 = 0.02;
/// How much of such a model has to give way before it goes, as a share of its mass: it stands
/// free, and is pushed over sooner than it breaks.
const LIBRARY_GIVES: f64 = 0.1;
/// How far from its middle a car reaches up and down, in metres, and how near
/// its side must come to a piece to strike it: a little more than a car
/// covers in one tick at speed.
const CAR_REACH_M: (f32, f32) = (1.0, 0.25);
const STRIKE_MARGIN_M: f32 = 0.45;
/// The most loose pieces that one blow leaves, and how long one is at most, in
/// metres. The rest is gone at once.
const MOST_LOOSE: usize = 24;
const LOOSE_LONG_M: f32 = 4.0;
/// Loose pieces are this much smaller than they were, so that they do not
/// push each other apart where they met.
const LOOSE_SHARE: f32 = 0.9;
/// The share of the speed of what struck it that a piece leaves with, and how
/// fast it is thrown up, in metres per second.
const KEEPS_SPEED: f32 = 0.5;
const LIFT_M_S: f32 = 1.5;
/// How fast it topples, in radians per second.
const TOPPLE_RAD_S: f32 = 1.2;
/// Up to this heavy a piece gives way to the push of the air as something
/// light does, in kilograms. A push that takes less than this share of its
/// strength does nothing.
const BLOWN_KG: f64 = 80.0;
const BLOWN_LEAST: f64 = 0.15;
/// Somebody nearer than this to the foot of a broken landmark keeps it from
/// being mended, in metres.
const MENDS_BEYOND_M: f64 = 400.0;

/// What has become of the landmarks in a session, kept as a resource of the
/// server's world for checks and tools to read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LandmarkWatch {
    /// How many pieces blows have broken.
    pub struck_down: u32,
    /// How many came down because what held them up was gone.
    pub fallen: u32,
    /// How many times a landmark has been mended.
    pub mended: u32,
    /// How many landmarks are broken now.
    pub broken: usize,
}

/// The pieces of a landmark that can break.
struct Works {
    pieces: Vec<Piece>,
    solids: Vec<Solid>,
    holding: Holding,
}

impl Works {
    fn new(pieces: Vec<Piece>) -> Self {
        Self {
            solids: pieces.iter().map(Solid::of).collect(),
            holding: Holding::new(&pieces),
            pieces,
        }
    }
}

/// Some pieces of a landmark, by their numbers, and their body.
struct Group {
    pieces: Vec<u32>,
    body: Option<BodyId>,
}

/// What a job works out about a landmark.
struct Made {
    /// The pieces that share a body, and its shape.
    shapes: Vec<(Vec<u32>, Shape)>,
    works: Option<Arc<Works>>,
}

/// A landmark whose shapes helpers of a page make ready, apart from the frames.
struct Shaping {
    /// Each shape is as it was until it is ready. One that is never sent back is made ready
    /// when its body is.
    made: Made,
    /// What is under way, and the place of its shape among them: an errand first, and then the
    /// job that reads what it brought.
    jobs: Vec<(TaskId, usize)>,
}

impl Shaping {
    /// Sends off every shape of a landmark.
    fn begin(made: Made, task: &mut dyn TaskPort) -> Self {
        let inputs = made.shapes.iter().enumerate();
        let inputs =
            inputs.filter_map(|(at, (_, shape))| Some((at, errands::solid_thing_input(shape)?)));
        let jobs = inputs
            .map(|(at, input)| (errands::send_solid(task, errands::SOLID_THING, input), at))
            .collect();
        Self { made, jobs }
    }

    /// Takes what came of a job, if it is one of these. Gives it back if not.
    fn take(
        &mut self,
        (job, output): (TaskId, TaskOutput),
        packer: Option<&ShapePacker>,
        task: &mut dyn TaskPort,
    ) -> Option<(TaskId, TaskOutput)> {
        let Some(place) = self.jobs.iter().position(|(id, _)| *id == job) else {
            return Some((job, output));
        };
        let (_, at) = self.jobs.swap_remove(place);
        match output.downcast::<Vec<u8>>() {
            Ok(brought) => {
                if let Some(packer) = packer.copied() {
                    let read = move || -> TaskOutput { Box::new((packer.unpack)(&brought)) };
                    self.jobs
                        .push((task.spawn(MAKING_PRIORITY, Box::new(read)), at));
                }
            }
            Err(output) => {
                let ready = output.downcast::<Option<Shape>>().ok();
                if let Some(ready) = ready.and_then(|ready| *ready)
                    && let Some((_, shape)) = self.made.shapes.get_mut(at)
                {
                    *shape = ready;
                }
            }
        }
        None
    }
}

/// One landmark and its bodies, while it has them.
struct Standing {
    placed: PlacedLandmark,
    foot: DVec3,
    kept: Kept,
    /// How far over the ground its foot is, in metres.
    raised_m: f64,
    /// The pieces that are gone.
    lost: BTreeSet<u32>,
    groups: Vec<Group>,
    works: Option<Arc<Works>>,
    /// Whether making the bodies was tried since a player came near.
    tried: bool,
    /// The job that is working its shapes out.
    making: Option<TaskId>,
    /// What came of it while helpers are making the shapes ready.
    shaping: Option<Shaping>,
    /// When somebody was last near it while it was broken, in seconds of
    /// play.
    minded_s: Option<f64>,
    /// How far over the ground its foot belongs, in metres, while the ground
    /// there is not known yet.
    awaits_ground: Option<f64>,
    /// For a thing of a place that a player put up, the number of the place and its own
    /// there.
    put: Option<(u32, u32)>,
}

impl Standing {
    fn new(
        placed: PlacedLandmark,
        awaits_ground: Option<f64>,
        kept: Kept,
        put: Option<(u32, u32)>,
    ) -> Self {
        Self {
            awaits_ground,
            foot: placed.foot.to_ecef(),
            placed,
            kept,
            raised_m: awaits_ground.unwrap_or(0.0),
            lost: BTreeSet::new(),
            groups: Vec::new(),
            works: None,
            tried: false,
            making: None,
            shaping: None,
            minded_s: None,
            put,
        }
    }

    /// Puts bodies where a job says there are any.
    fn put_up(&mut self, made: Made, physics: &mut dyn PhysicsPort) {
        self.works = made.works;
        self.groups = made
            .shapes
            .into_iter()
            .map(|(pieces, shape)| Group {
                pieces,
                body: body_of(physics, &self.placed, shape),
            })
            .collect();
        // It was made whole.
        self.make_again(&self.lost.clone(), physics);
    }

    /// Makes the bodies again that these pieces are in.
    fn make_again(&mut self, changed: &BTreeSet<u32>, physics: &mut dyn PhysicsPort) {
        let Some(works) = self.works.clone().filter(|_| !changed.is_empty()) else {
            return;
        };
        let make_ready = physics.shape_maker();
        for group in &mut self.groups {
            if !group.pieces.iter().any(|piece| changed.contains(piece)) {
                continue;
            }
            if let Some(body) = group.body.take() {
                let _ = physics.remove_body(body);
            }
            group.body = shape_of(&works.pieces, &group.pieces, &self.lost, &make_ready)
                .and_then(|shape| body_of(physics, &self.placed, shape));
        }
    }

    fn let_go(&mut self, physics: &mut dyn PhysicsPort) {
        self.tried = false;
        self.making = None;
        self.shaping = None;
        self.works = None;
        for group in self.groups.drain(..) {
            if let Some(body) = group.body {
                // It was made here and is let go once, so this cannot
                // name a body that is not there.
                let _ = physics.remove_body(body);
            }
        }
    }
}

/// The landmarks of a session.
pub(super) struct Landmarks {
    standing: Vec<Standing>,
    /// The pieces the cars are against, by car, landmark and piece: a car
    /// strikes once each time it arrives.
    against: BTreeSet<(usize, usize, u32)>,
    /// The change of the damage that `lost` was last read from.
    read: Option<u64>,
    watch: LandmarkWatch,
    /// Where those that mods added begin in the list.
    added_from: usize,
    /// The feet of those that have become known, by their numbers among the
    /// added, in metres above the ellipsoid, until somebody asks.
    feet: Vec<(u32, f64)>,
    /// The same for those of places that players put up, by the number of the place and
    /// theirs there.
    put_feet: Vec<((u32, u32), f64)>,
}

impl Landmarks {
    /// The landmarks of the world, and after them those that mods `added`.
    pub(super) fn new(landmarks: &[PlacedLandmark], added: Vec<Added>) -> Self {
        let own = landmarks.iter().map(|it| (it.clone(), None));
        let added = added.into_iter().map(|it| (it.placed, Some(it.raised_m)));
        let (all, raised): (Vec<PlacedLandmark>, Vec<Option<f64>>) = own.chain(added).unzip();
        let kept = Kept::of(&all);
        Self {
            added_from: landmarks.len(),
            feet: Vec::new(),
            put_feet: Vec::new(),
            standing: all
                .into_iter()
                .zip(raised)
                .zip(kept)
                .map(|((placed, raised_m), kept)| Standing::new(placed, raised_m, kept, None))
                .collect(),
            against: BTreeSet::new(),
            read: None,
            watch: LandmarkWatch::default(),
        }
    }

    /// The feet of those that mods added which have become known since this
    /// was last asked, by their numbers among them, in metres above the
    /// ellipsoid.
    pub(super) fn take_feet(&mut self) -> Vec<(u32, f64)> {
        std::mem::take(&mut self.feet)
    }

    /// The same for things of places that players put up, by the number of the place and
    /// theirs there.
    pub(super) fn take_put_feet(&mut self) -> Vec<((u32, u32), f64)> {
        std::mem::take(&mut self.put_feet)
    }

    /// Has what a mod `added` stand as the place of a number, instead of what stood as that
    /// before. What is the same as it was stays as it is. Returns the feet of that, as
    /// [`Self::take_put_feet`] would.
    pub(super) fn put_up(
        &mut self,
        number: u32,
        added: Vec<Added>,
        physics: &mut dyn PhysicsPort,
    ) -> BTreeMap<u32, f64> {
        let is_it = |it: &mut Standing| it.put.is_some_and(|(place, _)| place == number);
        let mut before: Vec<Standing> = self.standing.extract_if(.., is_it).collect();
        self.put_feet.retain(|((place, _), _)| *place != number);
        // Cars are against landmarks by their place in the list.
        self.against.clear();
        self.read = None;
        let mut feet = BTreeMap::new();
        for (thing, it) in (0..).zip(added) {
            let level = |it: &PlacedLandmark| (it.foot.latitude_rad, it.foot.longitude_rad);
            let same = before.iter().position(|was| {
                level(&was.placed) == level(&it.placed)
                    && was.placed.facing_rad == it.placed.facing_rad
                    && was.raised_m == it.raised_m
                    && was.placed.model == it.placed.model
            });
            let kept = Kept::of_put_up(it.placed.foot, number, thing);
            let mut standing = match same {
                Some(at) => before.swap_remove(at),
                None => Standing::new(it.placed, Some(it.raised_m), kept, None),
            };
            standing.kept = kept;
            standing.put = Some((number, thing));
            standing.raised_m = it.raised_m;
            if standing.awaits_ground.is_none() {
                feet.insert(thing, standing.placed.foot.height_m);
            }
            self.standing.push(standing);
        }
        for mut gone in before {
            gone.let_go(physics);
        }
        feet
    }

    /// Finds the ground under those near `players` that wait for it.
    fn settle(&mut self, players: &[Geodetic], ground: &GroundTiles) {
        let from = self.added_from;
        for (number, standing) in self.standing.iter_mut().skip(from).enumerate() {
            let Some(raised_m) = standing.awaits_ground else {
                continue;
            };
            if let Some(ground_m) = ground_near(standing.placed.foot, players, ground) {
                let foot_m = ground_m + raised_m;
                standing.awaits_ground = None;
                standing.placed.foot.height_m = foot_m;
                standing.foot = standing.placed.foot.to_ecef();
                match standing.put {
                    Some(put) => self.put_feet.push((put, foot_m)),
                    // Those of mods come before those of places.
                    None => self.feet.push((number as u32, foot_m)),
                }
            }
        }
    }

    /// Whether anything of a landmark is broken, by its place in the list.
    pub(super) fn is_broken(&self, index: usize) -> bool {
        self.standing
            .get(index)
            .is_some_and(|it| !it.lost.is_empty())
    }

    /// Whether anything of a landmark is gone within so many metres of a place on it, given by
    /// its place in the list.
    pub(super) fn has_lost_near(&self, index: usize, at: Vec3, within_m: f32) -> bool {
        let Some(standing) = self.standing.get(index).filter(|it| !it.lost.is_empty()) else {
            return false;
        };
        standing.works.as_ref().is_some_and(|works| {
            standing
                .lost
                .iter()
                .filter_map(|piece| works.pieces.get(*piece as usize))
                .any(|piece| piece.center.distance(at) < within_m)
        })
    }

    /// Reads what is broken from the damage, if that has changed.
    fn read(&mut self, damage: &Damage, physics: &mut dyn PhysicsPort) {
        let change = damage.book.revision();
        if self.read == Some(change) {
            return;
        }
        self.read = Some(change);
        for standing in &mut self.standing {
            if standing.placed.model.made_of.is_none() {
                continue;
            }
            let lost = standing.kept.lost(&damage.book);
            if lost != standing.lost {
                let changed = lost.symmetric_difference(&standing.lost).copied().collect();
                standing.lost = lost;
                standing.make_again(&changed, physics);
            }
        }
        self.watch.broken = (self.standing.iter())
            .filter(|standing| !standing.lost.is_empty())
            .count();
    }
}

/// How high the ground is under a place, in metres above the ellipsoid, once it is known and
/// one of `players` is near.
pub(super) fn ground_near(
    foot: Geodetic,
    players: &[Geodetic],
    ground: &GroundTiles,
) -> Option<f64> {
    let (latitude, longitude) = (foot.latitude_rad, foot.longitude_rad);
    let is_near = players.iter().any(|at| {
        let level = Geodetic::new(latitude, longitude, at.height_m);
        level.to_ecef().distance(at.to_ecef()) < SOLID_WITHIN_M
    });
    if !is_near || !ground.is_ready_at(latitude, longitude) {
        return None;
    }
    ground.surface_m(latitude, longitude, f64::MAX / 4.0)
}

/// How much of a piece there is for each metre of its length, in kilograms,
/// and how long it is in metres.
fn heavy(piece: &Piece, material: Material) -> (f64, f64) {
    let mut sides = piece.size.to_array().map(f64::from);
    sides.sort_by(f64::total_cmp);
    let [thin, wide, long] = sides;
    let is_metal = matches!(material, Material::Steel | Material::Aluminium);
    let across_m2 = match piece.shape {
        PieceShape::Prop(_) if is_metal => thin * wide * LIBRARY_METAL_FILLS,
        PieceShape::Prop(_) => thin * wide * LIBRARY_FILLS,
        _ if is_metal => (2.0 * (thin + wide) * METAL_WALL_M).min(thin * wide),
        _ => thin * wide,
    };
    (across_m2 * material.density_kg_m3(), long)
}

/// The mass that has to give way for a piece to break, in kilograms. `None`
/// for one that is too big.
fn breaking_kg(piece: &Piece, material: Material) -> Option<f64> {
    let mut sides = piece.size.to_array();
    sides.sort_by(f32::total_cmp);
    let (kg_m, long_m) = heavy(piece, material);
    if matches!(piece.shape, PieceShape::Prop(_)) {
        return Some(kg_m * long_m * LIBRARY_GIVES);
    }
    (sides[1] <= BREAKS_UNDER_M).then(|| kg_m * long_m.min(STRUCK_LONG_M.into()))
}

fn is_solid(piece: &Piece) -> bool {
    // People walk over a rug.
    let is_flat = matches!(piece.shape, PieceShape::Prop(prop) if prop.is_flat());
    piece.extent_m() >= SOLID_LEAST_M && !is_flat
}

/// The shape of some pieces of a landmark to collide with, without those that
/// are gone.
fn shape_of(
    pieces: &[Piece],
    which: &[u32],
    lost: &BTreeSet<u32>,
    make_ready: &ShapeMaker,
) -> Option<Shape> {
    let left = which.iter().filter(|piece| !lost.contains(piece));
    let mesh = pieces_mesh(left.filter_map(|piece| pieces.get(*piece as usize)));
    (!mesh.indices.is_empty()).then(|| {
        make_ready(Shape::TriangleMesh {
            vertices: mesh.positions,
            indices: mesh.indices,
        })
    })
}

/// Works out what a landmark is to collide with, on an adapter that can tell,
/// and how it breaks. It takes a while.
fn make(model: &LandmarkModel, make_ready: Option<&ShapeMaker>) -> Made {
    let pieces = model.pieces();
    let mut solid: Vec<u32> = (0..pieces.len() as u32)
        .filter(|piece| pieces.get(*piece as usize).is_some_and(is_solid))
        .collect();
    let breaks = model.made_of.is_some();
    let groups: Vec<Vec<u32>> = if breaks {
        // Those beside each other share a body.
        let along = |piece: &u32| pieces.get(*piece as usize).map_or(0.0, |it| it.center.x);
        solid.sort_by(|a, b| along(a).total_cmp(&along(b)));
        solid.chunks(PIECES_IN_BODY).map(<[u32]>::to_vec).collect()
    } else {
        vec![solid]
    };
    let shapes = groups
        .into_iter()
        .filter_map(|group| {
            let shape = shape_of(&pieces, &group, &BTreeSet::new(), make_ready?)?;
            Some((group, shape))
        })
        .collect();
    Made {
        shapes,
        works: breaks.then(|| Arc::new(Works::new(pieces))),
    }
}

fn body_of(
    physics: &mut dyn PhysicsPort,
    landmark: &PlacedLandmark,
    shape: Shape,
) -> Option<BodyId> {
    let body = physics
        .create_body(BodyDesc::new(
            BodyKind::Static,
            landmark.place(Vec3::ZERO, Quat::IDENTITY),
        ))
        .ok()?;
    if physics
        .add_collider(body, ColliderDesc::new(shape))
        .is_err()
    {
        let _ = physics.remove_body(body);
        return None;
    }
    Some(body)
}

impl PlayServer {
    /// Makes the landmarks near players solid, and lets go of the rest.
    /// `finished` holds the jobs that have ended and are not the ground's.
    pub(super) fn step_landmarks(
        &mut self,
        how: MakeTiles,
        finished: Vec<(TaskId, TaskOutput)>,
        context: &mut ServerContext<'_>,
    ) {
        let now_s = context.clock.simulated_seconds();
        let physics = context.ports.physics.as_mut();
        let task = context.ports.task.as_mut();
        let packer = (physics.shape_packer()).filter(|_| task.runs_errands_apart());
        for done in finished {
            let mut left = Some(done);
            for standing in &mut self.landmarks.standing {
                let Some((job, output)) = left.take() else {
                    break;
                };
                if standing.making == Some(job) {
                    standing.making = None;
                    if let Ok(made) = output.downcast::<Made>() {
                        standing.shaping = Some(if packer.is_some() {
                            Shaping::begin(*made, task)
                        } else {
                            let jobs = Vec::new();
                            Shaping { made: *made, jobs }
                        });
                    }
                } else if let Some(shaping) = &mut standing.shaping {
                    left = shaping.take((job, output), packer.as_ref(), task);
                } else {
                    left = Some((job, output));
                }
                if let Some(shaping) = standing.shaping.take_if(|it| it.jobs.is_empty()) {
                    standing.put_up(shaping.made, physics);
                }
            }
        }
        self.landmarks.read(&self.damage, physics);
        let solid = physics.capabilities().triangle_meshes;
        let beside = how == MakeTiles::AsTheyCome && !context.ports.task.capabilities().runs_inline;
        let mends_s = self.damage.rules.landmark_mends_s;
        let mut to_mend = Vec::new();
        let players: Vec<Geodetic> = self.players.values().map(|player| player.place).collect();
        self.landmarks.settle(&players, &self.ground);
        for (index, standing) in self.landmarks.standing.iter_mut().enumerate() {
            if standing.awaits_ground.is_some() {
                continue;
            }
            let nearest_m = self
                .players
                .values()
                .map(|player| player.place.to_ecef().distance(standing.foot))
                .fold(f64::INFINITY, f64::min);
            if standing.lost.is_empty() || nearest_m < MENDS_BEYOND_M {
                standing.minded_s = None;
            } else if now_s - *standing.minded_s.get_or_insert(now_s) >= mends_s && mends_s >= 0.0 {
                to_mend.push(index);
            }
            if nearest_m < SOLID_WITHIN_M && !standing.tried {
                standing.tried = true;
                let make_ready = solid.then(|| physics.shape_maker());
                if beside && nearest_m > AT_ONCE_WITHIN_M {
                    // Where helpers do that, it is left as it is here.
                    let as_it_is = || Arc::new(|shape| shape) as ShapeMaker;
                    let make_ready = make_ready.map(|make_ready| match packer {
                        Some(_) => as_it_is(),
                        None => make_ready,
                    });
                    let model = Arc::clone(&standing.placed.model);
                    standing.making = Some(context.ports.task.spawn(
                        MAKING_PRIORITY,
                        Box::new(move || Box::new(make(&model, make_ready.as_ref()))),
                    ));
                } else {
                    let made = make(&standing.placed.model, make_ready.as_ref());
                    standing.put_up(made, physics);
                }
            } else if nearest_m > LET_GO_BEYOND_M && standing.tried {
                standing.let_go(physics);
            }
        }
        for index in to_mend {
            self.mend_landmark(index, context);
        }
        context.world.insert_resource(self.landmarks.watch);
    }

    /// Puts all of the place of a number back as it was built.
    pub(super) fn mend_place(&mut self, number: u32, context: &mut ServerContext<'_>) {
        let broken: Vec<usize> = (self.landmarks.standing.iter().enumerate())
            .filter(|(_, it)| it.put.is_some_and(|(place, _)| place == number))
            .filter(|(_, it)| it.kept.recorded(&self.damage.book).next().is_some())
            .map(|(index, _)| index)
            .collect();
        for index in broken {
            self.mend_landmark(index, context);
        }
    }

    /// Puts all of a landmark back as it was built.
    fn mend_landmark(&mut self, index: usize, context: &mut ServerContext<'_>) {
        let Some(standing) = self.landmarks.standing.get(index) else {
            return;
        };
        let kept = standing.kept;
        let recorded: Vec<u32> = kept.recorded(&self.damage.book).map(|it| it.0).collect();
        for (tile, key) in recorded.into_iter().filter_map(|piece| kept.record(piece)) {
            self.damage.book.set(tile, key, Condition::AS_BUILT);
        }
        self.landmarks.watch.mended += 1;
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!("the {} has been mended", standing.placed.name),
        );
    }

    /// Blows from the cars on the landmarks. `crashes` has each car's loss of
    /// speed this tick and the speed it had, in metres per second, and `from`
    /// where each was struck from, in its own axes.
    pub(super) fn strike_landmarks(
        &mut self,
        moving: &[Moving],
        crashes: &mut Vec<(usize, f64, f64)>,
        from: &mut [Vec3],
        context: &mut ServerContext<'_>,
    ) {
        let (up_m, down_m) = CAR_REACH_M;
        let mut touched = BTreeSet::new();
        for one in moving {
            let Some(unit) = self.cars.get(one.car) else {
                continue;
            };
            let mass_kg = unit.made.mass_kg;
            let half = Vec3::new(
                (unit.made.width_m * 0.5) as f32 + STRIKE_MARGIN_M,
                // What it drives under it does not strike.
                (up_m + down_m) * 0.5,
                (unit.made.length_m * 0.5) as f32 + STRIKE_MARGIN_M,
            );
            let body = unit.body;
            let Ok(state) = context.ports.physics.body_state(body) else {
                continue;
            };
            let mut velocity = one.velocity;
            for index in 0..self.landmarks.standing.len() {
                let Some(standing) = self.landmarks.standing.get(index) else {
                    continue;
                };
                let (Some(works), Some(material)) =
                    (standing.works.clone(), standing.placed.model.made_of)
                else {
                    continue;
                };
                // By the landmark's own axes.
                let turn = standing.placed.place(Vec3::ZERO, Quat::IDENTITY).rotation;
                let back = turn.inverse();
                let rotation = back * state.transform.rotation;
                let car = Solid {
                    middle: standing.placed.local(state.transform.translation)
                        + rotation.rotate(Vec3::Y * ((up_m - down_m) * 0.5)),
                    rotation,
                    half,
                };
                let mut reached: Vec<(f32, u32)> = works
                    .solids
                    .iter()
                    .enumerate()
                    .filter(|(_, solid)| car.is_near(solid, 0.0))
                    .map(|(piece, solid)| {
                        let away_m = solid.nearest(car.middle).distance(car.middle);
                        (away_m, piece as u32)
                    })
                    .filter(|(_, piece)| !standing.lost.contains(piece))
                    .filter(|(_, piece)| works.pieces.get(*piece as usize).is_some_and(is_solid))
                    .collect();
                reached.sort_by(|a, b| a.0.total_cmp(&b.0));
                for (_, piece) in reached {
                    let key = (one.car, index, piece);
                    touched.insert(key);
                    if self.landmarks.against.contains(&key) || self.landmarks.is_lost(index, piece)
                    {
                        continue;
                    }
                    let Some((solid, made)) =
                        (works.solids.get(piece as usize)).zip(works.pieces.get(piece as usize))
                    else {
                        continue;
                    };
                    // Only the speed straight at it counts: a car that slides
                    // along it does it no harm.
                    let towards = solid.nearest(car.middle) - car.middle;
                    let towards = Vec3::new(towards.x, 0.0, towards.z).normalize_or(Vec3::ZERO);
                    let into_it_m_s = f64::from((back * velocity).dot(towards));
                    if into_it_m_s < self.damage.rules.least_speed_m_s {
                        continue;
                    }
                    let Some(breaks_kg) = breaking_kg(made, material) else {
                        continue;
                    };
                    let share = damage_from(
                        impact_energy_j(mass_kg, into_it_m_s),
                        into_it_m_s,
                        material,
                        breaks_kg,
                        &self.damage.rules,
                    );
                    let had = self.integrity_of(index, piece);
                    let speed_m_s = f64::from(velocity.length());
                    let (down, fallen) =
                        self.break_pieces(index, &[(piece, share)], velocity, context);
                    if down == 0 {
                        continue;
                    }
                    // What breaking it took is gone from the car, and is all
                    // that this crash took from it.
                    let spent_j = had * energy_to_break_j(material, breaks_kg, &self.damage.rules);
                    let left = 1.0 - spent_j / impact_energy_j(mass_kg, speed_m_s).max(1e-6);
                    let keeps = left.max(0.0).sqrt() as f32;
                    if let Some(from) = from.get_mut(one.car) {
                        *from = state.transform.rotation.inverse().rotate(velocity);
                    }
                    velocity *= keeps;
                    let _ = context.ports.physics.set_body_velocity(
                        body,
                        velocity,
                        state.angular_velocity,
                    );
                    self.car_put_down_going(one.car, velocity);
                    let lost_m_s = f64::from(one.velocity.length() - velocity.length());
                    match crashes.iter_mut().find(|(car, ..)| *car == one.car) {
                        Some(crash) => crash.1 = lost_m_s,
                        None => crashes.push((one.car, lost_m_s, speed_m_s)),
                    }
                    let name = self
                        .landmarks
                        .standing
                        .get(index)
                        .map_or("", |it| &it.placed.name);
                    context.ports.telemetry.log(
                        Severity::Info,
                        "play",
                        &format!(
                            "a car at {speed_m_s:.0} m/s broke a piece of the {name}, and {fallen} \
                             more came down"
                        ),
                    );
                }
            }
        }
        self.landmarks.against = touched;
    }

    /// Breaks the pieces of landmarks that the push of the air is too much
    /// for. `push` is as for `Damage::blown_down`. Returns how many broke.
    pub(super) fn blow_down_landmarks(
        &mut self,
        push: &dyn Fn(DVec3) -> (f64, Vec3),
        middle: DVec3,
        context: &mut ServerContext<'_>,
    ) -> u32 {
        let mut broken = 0;
        for index in 0..self.landmarks.standing.len() {
            let Some(standing) = self.landmarks.standing.get(index) else {
                continue;
            };
            let (Some(works), Some(material)) =
                (standing.works.clone(), standing.placed.model.made_of)
            else {
                continue;
            };
            let at = standing.placed.local(middle);
            let mut velocity = Vec3::ZERO;
            let blows: Vec<(u32, f64)> = works
                .solids
                .iter()
                .zip(&works.pieces)
                .enumerate()
                .filter(|(piece, _)| !standing.lost.contains(&(*piece as u32)))
                .filter_map(|(piece, (solid, made))| {
                    let breaks_kg = breaking_kg(made, material)?;
                    let near = standing.placed.place(solid.nearest(at), Quat::IDENTITY);
                    let (share, thrown) = push(near.translation);
                    let share = share * BLOWN_KG / breaks_kg.max(BLOWN_KG);
                    if thrown.length() > velocity.length() {
                        velocity = thrown;
                    }
                    (share >= BLOWN_LEAST).then_some((piece as u32, share))
                })
                .collect();
            if !blows.is_empty() {
                broken += self.break_pieces(index, &blows, velocity, context).0;
            }
        }
        broken
    }

    /// The share of its strength a piece still has, 0 to 1.
    fn integrity_of(&self, index: usize, piece: u32) -> f64 {
        let standing = self.landmarks.standing.get(index);
        let record = standing.and_then(|it| it.kept.record(piece));
        record.map_or(1.0, |(tile, key)| {
            self.damage.book.condition(tile, key).integrity.into()
        })
    }

    /// Takes shares of the strength of some pieces of a landmark, and brings
    /// down those that have none left with all that they held up. `velocity`
    /// is that of what struck them, in metres per second. Returns how many
    /// broke and how many fell with them.
    fn break_pieces(
        &mut self,
        index: usize,
        blows: &[(u32, f64)],
        velocity: Vec3,
        context: &mut ServerContext<'_>,
    ) -> (u32, u32) {
        let Some(standing) = self.landmarks.standing.get(index) else {
            return (0, 0);
        };
        let (Some(works), Some(material)) = (standing.works.clone(), standing.placed.model.made_of)
        else {
            return (0, 0);
        };
        let (kept, placed) = (standing.kept, standing.placed.clone());
        let mut lost = standing.lost.clone();
        let mut broken = Vec::new();
        for (piece, share) in blows {
            let Some((tile, key)) = kept.record(*piece) else {
                continue;
            };
            let mut condition = self.damage.book.condition(tile, key);
            if condition.hit(*share) {
                broken.push(*piece);
                lost.insert(*piece);
            }
            self.damage.book.set(tile, key, condition);
        }
        if broken.is_empty() {
            return (0, 0);
        }
        let fallen = works.holding.falls(&lost);
        for (tile, key) in fallen.iter().filter_map(|piece| kept.record(*piece)) {
            let mut condition = self.damage.book.condition(tile, key);
            condition.hit(1.0);
            self.damage.book.set(tile, key, condition);
        }
        self.landmarks
            .read(&self.damage, context.ports.physics.as_mut());
        let watch = &mut self.landmarks.watch;
        watch.struck_down += broken.len() as u32;
        watch.fallen += fallen.len() as u32;

        let mut loudest = placed.foot.to_ecef();
        let mut energy_j = 0.0;
        for made in broken
            .iter()
            .filter_map(|it| works.pieces.get(*it as usize))
        {
            loudest = placed.place(made.center, Quat::IDENTITY).translation;
            energy_j += breaking_kg(made, material).map_or(0.0, |kg| {
                energy_to_break_j(material, kg, &self.damage.rules)
            });
        }
        self.noise
            .make(NoiseKind::Broke(material), loudest, energy_j);

        // What was struck goes the way it was struck, and the rest falls.
        let up = LocalFrame::at(placed.foot).up.as_vec3();
        let along = velocity - up * velocity.dot(up);
        let struck = (
            along * KEEPS_SPEED + up * LIFT_M_S,
            up.cross(along.normalize_or(Vec3::ZERO)) * TOPPLE_RAD_S,
        );
        let mut falling: Vec<&Piece> = (fallen.iter())
            .filter_map(|it| works.pieces.get(*it as usize))
            .filter(|piece| is_solid(piece))
            .collect();
        let volume = |piece: &Piece| piece.size.x * piece.size.y * piece.size.z;
        falling.sort_by(|a, b| volume(b).total_cmp(&volume(a)));
        let first = (broken.iter()).filter_map(|it| works.pieces.get(*it as usize));
        let all = first.map(|piece| (piece, struck)).chain(
            falling
                .into_iter()
                .map(|piece| (piece, (Vec3::ZERO, Vec3::ZERO))),
        );
        let mut loose = 0;
        for (number, (piece, (velocity, spin))) in all.enumerate() {
            let long_m = piece.size.x.max(piece.size.y).max(piece.size.z);
            // A chair stays one thing when it is knocked over, and looks as it did.
            let whole = match piece.shape {
                PieceShape::Prop(prop) => Some(PrimitiveShape::Prop(prop)),
                _ => None,
            };
            let count = match whole {
                Some(_) => 1,
                None => (long_m / LOOSE_LONG_M).ceil().max(1.0) as usize,
            };
            if loose + count > MOST_LOOSE {
                break;
            }
            loose += count;
            let (kg_m, whole_m) = heavy(piece, material);
            let density_kg_m3 = kg_m * whole_m / f64::from(volume(piece)).max(1e-6);
            for part in lengths(piece.size, number as u64, count) {
                let at = piece.center + piece.rotation.rotate(part.centre);
                let size = match whole {
                    Some(_) => piece.size,
                    None => part.size * LOOSE_SHARE,
                };
                let place: Transform = placed.place(at, piece.rotation);
                self.damage.throw(
                    context,
                    place,
                    Shape::Cuboid {
                        half_extents_m: size * 0.5,
                    },
                    (whole.unwrap_or(PrimitiveShape::Cuboid), size, piece.color),
                    (material, density_kg_m3 as f32),
                    velocity,
                    spin,
                );
            }
        }
        (broken.len() as u32, fallen.len() as u32)
    }
}

impl Landmarks {
    fn is_lost(&self, index: usize, piece: u32) -> bool {
        self.standing
            .get(index)
            .is_some_and(|it| it.lost.contains(&piece))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_destruction::DestructionRules;
    use ow_props::Prop;

    #[test]
    fn a_slow_car_knocks_a_drum_kit_over_and_stops_at_a_dumpster() {
        let gives_way = |prop: Prop, material: Material, speed_m_s: f64| {
            let piece = Piece::prop(prop, Vec3::ZERO, Quat::IDENTITY, [0.5; 4]);
            let kg = breaking_kg(&piece, material).unwrap();
            let energy_j = impact_energy_j(1_400.0, speed_m_s);
            damage_from(
                energy_j,
                speed_m_s,
                material,
                kg,
                &DestructionRules::default(),
            ) >= 1.0
        };
        assert!(gives_way(Prop::DrumKit, Material::Wood, 4.0));
        assert!(gives_way(Prop::RockingChair, Material::Wood, 3.0));
        assert!(!gives_way(Prop::Dumpster, Material::Steel, 5.0));
        assert!(gives_way(Prop::Dumpster, Material::Steel, 25.0));
        let flat = |prop| is_solid(&Piece::prop(prop, Vec3::ZERO, Quat::IDENTITY, [0.5; 4]));
        assert!(!flat(Prop::Rug) && flat(Prop::Piano));
    }
}
