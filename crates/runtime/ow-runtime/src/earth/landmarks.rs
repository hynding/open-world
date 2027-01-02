//! Landmarks, drawn.
//!
//! Each is drawn whole from near by, and without its small pieces from
//! further off. Its lamps and windows are lit after dark while there is
//! power, and its rides run by the clock everyone shares, with townspeople on
//! them. The rooms people can walk into are lit whenever there is power. What
//! is broken of it is left out, and its rides stand still then.

use super::clear_view::enters;
use crate::landmarks::Kept;
use crate::mods::added_by;
use crate::pieces::{pieces_mesh, shining_mesh};
use crate::play::STREET_COLORS;
use crate::{ClientPorts, LandmarkModel, ModsHere, PlacedLandmark, RoomLight};
use ow_assembly::{Piece, PieceShape, Ride, RideRun, Solid, TownspersonAt};
use ow_destruction::DamageBook;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DQuat, DVec3, Quat, Transform, Vec3};
use ow_port_render::{
    InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshHandle, RenderError, RenderPort,
};
use ow_port_telemetry::Severity;
use ow_props::Prop;
use ow_session::{Appearance, Dents, NetId, ReplicatedEntity, StandIn, SupplyNews};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

/// How far away a landmark is drawn from, in metres.
const SHOWN_WITHIN_M: f64 = 12_000.0;
/// How far from its foot a lamp of what a mod puts up is looked for, in metres.
const MODEL_REACH_M: f64 = 40.0;
/// How many models that have not been drawn yet are made in one frame.
const MODELS_IN_FRAME: usize = 1;
/// A landmark is drawn whole from nearer than this many times its own
/// reach, and always from nearer than `WHOLE_LEAST_M` metres.
const WHOLE_WITHIN_REACHES: f64 = 14.0;
const WHOLE_LEAST_M: f64 = 350.0;
/// How far past that it goes before it is drawn plainer, as a share, so
/// that it does not flicker between the two.
const WHOLE_SLACK: f64 = 1.1;
/// Of a model of the library alone it is so many times its reach that it is drawn whole from,
/// between these, in metres, and so many times its reach that it is drawn from at all: many
/// small ones are put down together.
const LIBRARY_WHOLE_WITHIN_REACHES: f64 = 150.0;
const LIBRARY_WHOLE_M: (f64, f64) = (60.0, WHOLE_LEAST_M);
const LIBRARY_SHOWN_WITHIN_REACHES: f64 = 1_500.0;
/// From further off, pieces smaller than this share of its reach are left
/// out.
const PLAIN_LEAST_SHARE: f32 = 0.05;
/// How far away trains are seen to run, in metres, and carousels, which are
/// indoors.
const RUNS_WITHIN_M: f64 = 3_000.0;
const TURNS_WITHIN_M: f64 = 250.0;
/// How far away the townspeople on rides and on their way there are seen from,
/// in metres.
const RIDERS_WITHIN_M: f64 = 260.0;
/// The size of one of them, across, up and through, in metres.
const RIDER_SIZE_M: Vec3 = Vec3::new(0.51, 1.8, 0.27);
/// The numbers they are drawn under start here, past all that a server gives
/// out, and each ride has so many.
const FIRST_RIDER: u64 = 1 << 62;
const RIDERS_A_RIDE: u64 = 1 << 40;
/// Mixed into a ride's place to say who rides it.
const RIDERS_SALT: u64 = 0x0072_6964_6572_7321;
/// The lamps are lit when the sun is lower than this, in radians.
const LAMPS_BELOW_RAD: f64 = 0.05;
/// A piece whose second longest side is at least this long, in metres, hides somebody behind it.
const HIDES_FROM_M: f32 = 0.9;
/// A drum fills its box well enough to be taken for one from this width of its top on, as a
/// share of its bottom.
const FILLS_FROM: f32 = 0.7;
/// How rough painted wood, plaster and steel are, 0 to 1.
const ROUGHNESS: f32 = 0.7;

/// Pieces that move or stand together: a mesh of what is never lit, if
/// there is any, and one for each light the rest gives, with the material
/// that gives it.
#[derive(Clone)]
struct Dressed {
    paint: Option<MeshHandle>,
    lamps: Vec<(MeshHandle, MaterialHandle)>,
}

/// The meshes of a model, shared by every landmark made to it.
struct Meshes {
    model: Arc<LandmarkModel>,
    reach_m: f64,
    /// From how near it is drawn whole, and from how near at all, in metres.
    whole_m: f64,
    shown_m: f64,
    /// All of it that stands still.
    whole: Dressed,
    /// Everything but the small pieces, for further off.
    plain: Option<MeshHandle>,
    /// The cars of each ride.
    cars: Vec<Vec<Dressed>>,
    /// The boxes round the pieces the camera does not look through, each with its number.
    blocks: Vec<(u32, Solid)>,
}

/// The pieces of a model that hide whoever is behind them, each with its number: walls, floors
/// and ramps, and not posts, rails and glass.
fn blocks_of(pieces: &[Piece]) -> Vec<(u32, Solid)> {
    pieces
        .iter()
        .zip(0..)
        .filter(|(piece, _)| {
            let mut sides = piece.size.to_array();
            sides.sort_by(f32::total_cmp);
            let [_, _, _, opaque] = piece.color;
            // A cone or a roof leaves much of its box open.
            let fills = match piece.shape {
                PieceShape::Box => true,
                PieceShape::Drum { top } | PieceShape::Prism { top, .. } => top > FILLS_FROM,
                // Nor does a model of the library: one sees past a bed or under a parasol.
                PieceShape::Gable { .. } | PieceShape::Dome | PieceShape::Prop(_) => false,
            };
            fills && opaque >= 1.0 && sides[1] >= HIDES_FROM_M
        })
        .map(|(piece, number)| (number, Solid::of(piece)))
        .collect()
}

/// How a landmark is drawn at the moment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Look {
    Hidden,
    Plain,
    /// Whole, and whether its lamps are lit.
    Whole(bool),
}

/// [`Dressed`] pieces as they stand in the world.
struct Stood {
    paint: Option<InstanceHandle>,
    /// The lamps, dark and lit.
    lamps: Vec<[InstanceHandle; 2]>,
}

impl Stood {
    /// Shows it with its lamps lit or not, or hides it, for `None`.
    fn show(&self, render: &mut dyn RenderPort, lit: Option<bool>) -> Result<(), RenderError> {
        if let Some(paint) = self.paint {
            render.set_instance_visible(paint, lit.is_some())?;
        }
        for [dark, bright] in &self.lamps {
            render.set_instance_visible(*dark, lit == Some(false))?;
            render.set_instance_visible(*bright, lit == Some(true))?;
        }
        Ok(())
    }

    fn all(&self) -> impl Iterator<Item = InstanceHandle> {
        self.paint
            .into_iter()
            .chain(self.lamps.iter().flatten().copied())
    }
}

/// A ride as drawn.
struct Running {
    cars: Vec<Stood>,
    /// How far it had gone when it was last drawn, as `Ride::gone` has it.
    gone: Option<f32>,
    /// Whether its lamps are lit, or `None` while it is hidden.
    lit: Option<bool>,
    run: RideRun,
}

/// One landmark as drawn.
struct Drawn {
    /// Which of the meshes it is made of.
    meshes: usize,
    whole: Stood,
    plain: Option<InstanceHandle>,
    rides: Vec<Running>,
    look: Look,
    /// Whether what is broken of it has changed since it was drawn.
    is_old: bool,
    /// What is left of it, while anything of it is broken, in place of the
    /// meshes it shares.
    left: Option<Left>,
}

/// The meshes of what is left of a broken landmark.
struct Left {
    whole: Dressed,
    plain: Option<MeshHandle>,
}

impl Left {
    fn destroy(self, render: &mut dyn RenderPort) -> Result<(), RenderError> {
        for mesh in (self.whole.paint.into_iter())
            .chain(self.whole.lamps.iter().map(|lamp| lamp.0))
            .chain(self.plain)
        {
            render.destroy_mesh(mesh)?;
        }
        for (_, glow) in self.whole.lamps {
            render.destroy_material(glow)?;
        }
        Ok(())
    }
}

/// The landmarks of the world, drawn.
pub struct LandmarkLayer {
    landmarks: Vec<PlacedLandmark>,
    /// Each landmark once it has been made.
    drawn: Vec<Option<Drawn>>,
    meshes: Vec<Meshes>,
    paint: Option<MaterialHandle>,
    failed: bool,
    /// Where what is broken of each is in the damage of the world, and which
    /// pieces that is.
    kept: Vec<Kept>,
    lost: Vec<BTreeSet<u32>>,
    /// Where there is power.
    supply: SupplyNews,
    /// The change of the damage that `lost` was last read from.
    read: Option<u64>,
    /// Where those that mods put up begin, and how far over the ground each
    /// of them belongs, in metres, while its foot is not known.
    mods_from: usize,
    waits: Vec<bool>,
    /// Whether each of them is dressed in what its files show, so that its
    /// unseen pieces are left out.
    dressed: Vec<bool>,
    /// Those of them that are mostly gone, by number.
    ruined: BTreeSet<u32>,
    /// The mods they were last taken from, by [`ModsHere::count`], and how
    /// many feet were known then.
    mods_read: (u64, usize),
    /// Where the things of places that players put up begin, after those of
    /// mods, and which each is: the number of the place, and what
    /// [`ModsHere::up_count`] was when it was told of.
    up_from: usize,
    up: Vec<(u32, u64)>,
    up_read: u64,
}

/// A thing of a place that a player put up, taken out of the lists for them
/// to be made anew.
struct Lifted {
    placed: PlacedLandmark,
    drawn: Option<Drawn>,
    lost: BTreeSet<u32>,
    waits: bool,
}

/// Takes what a mod or a place put up out of the scene.
fn take_away(drawn: Drawn, ports: &mut ClientPorts) {
    if let Err(error) = drawn.take_away(ports.render.as_mut()) {
        ports.telemetry.log(
            Severity::Warning,
            "earth_viewer",
            &format!("a model of a mod was not taken away: {error}"),
        );
    }
}

/// What a landmark is shown by.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Moment {
    /// Where the eye is, in Earth-centred metres.
    pub eye: DVec3,
    /// The time everyone shares, in seconds.
    pub seconds: f64,
    /// How high the sun is above the horizon, in radians.
    pub sun_rad: f64,
    /// Whether there is power.
    pub powered: bool,
}

/// At which share of the way from one place in a box to another outside it the box is left.
fn leaves(from: Vec3, to: Vec3, [low, high]: [Vec3; 2]) -> Option<f64> {
    let axes = [
        (from.x, to.x, low.x, high.x),
        (from.y, to.y, low.y, high.y),
        (from.z, to.z, low.z, high.z),
    ];
    if axes
        .iter()
        .any(|(from, _, low, high)| from < low || from > high)
    {
        return None;
    }
    axes.iter()
        .filter_map(|&(from, to, low, high)| {
            let side = if to > high {
                high
            } else if to < low {
                low
            } else {
                return None;
            };
            Some(f64::from((side - from) / (to - from)))
        })
        .min_by(f64::total_cmp)
}

impl LandmarkLayer {
    /// Draws these landmarks.
    pub fn new(landmarks: Vec<PlacedLandmark>) -> Self {
        Self {
            drawn: landmarks.iter().map(|_| None).collect(),
            kept: Kept::of(&landmarks),
            lost: vec![BTreeSet::new(); landmarks.len()],
            read: None,
            mods_from: landmarks.len(),
            waits: Vec::new(),
            dressed: Vec::new(),
            ruined: BTreeSet::new(),
            mods_read: (0, 0),
            supply: SupplyNews::default(),
            up_from: landmarks.len(),
            up: Vec::new(),
            up_read: 0,
            landmarks,
            meshes: Vec::new(),
            paint: None,
            failed: false,
        }
    }

    /// Puts up what the mods of the server's world have, each once its foot
    /// is known, and takes away what those of another world had.
    pub(crate) fn take_mods(&mut self, ports: &mut ClientPorts, here: &ModsHere) {
        self.take_those_of_mods(ports, here);
        if self.up_read != here.up_count {
            self.up_read = here.up_count;
            self.take_those_put_up(ports, here);
        }
    }

    fn take_those_of_mods(&mut self, ports: &mut ClientPorts, here: &ModsHere) {
        if self.mods_read == (here.count, here.feet.len()) {
            return;
        }
        if self.mods_read.0 != here.count {
            // Those of places come after them, and are put up again.
            self.up.clear();
            self.up_read = 0;
            let from = self.mods_from;
            for drawn in self.drawn.drain(from..).flatten() {
                take_away(drawn, ports);
            }
            self.landmarks.truncate(from);
            self.landmarks.extend(
                here.mods
                    .iter()
                    .flat_map(|it| added_by(&it.title, &it.things))
                    .map(|added| added.placed),
            );
            self.drawn.resize_with(self.landmarks.len(), || None);
            self.kept = Kept::of(&self.landmarks);
            self.lost = vec![BTreeSet::new(); self.landmarks.len()];
            self.read = None;
            self.waits = vec![true; self.landmarks.len() - from];
            self.dressed = vec![false; self.waits.len()];
            self.up_from = self.landmarks.len();
        }
        for (number, height_m) in &here.feet {
            let number = *number as usize;
            let landmark = self.landmarks.get_mut(self.mods_from + number);
            if let Some((landmark, waits)) = landmark.zip(self.waits.get_mut(number))
                && *waits
            {
                landmark.foot.height_m = *height_m;
                *waits = false;
            }
        }
        self.mods_read = (here.count, here.feet.len());
    }

    /// Puts up what the places of players have, and takes away what is not in
    /// them any more. What is as it was stays, so that nobody sees a place
    /// blink while somebody builds in it.
    fn take_those_put_up(&mut self, ports: &mut ClientPorts, here: &ModsHere) {
        let from = self.up_from;
        let mut before: BTreeMap<u32, (u64, Vec<Lifted>)> = BTreeMap::new();
        let waits = self.waits.split_off(from - self.mods_from);
        let lifted = (self.landmarks.drain(from..))
            .zip(self.drawn.drain(from..))
            .zip(self.lost.drain(from..).zip(waits));
        for ((number, since), ((placed, drawn), (lost, waits))) in self.up.drain(..).zip(lifted) {
            let place = before.entry(number).or_insert((since, Vec::new()));
            place.1.push(Lifted {
                placed,
                drawn,
                lost,
                waits,
            });
        }
        self.kept.truncate(from);
        for (number, up) in &here.up {
            let (since, mut was) = before.remove(number).unwrap_or_default();
            let shown = &up.put.shown;
            let is_same = since == up.since;
            let things: Vec<PlacedLandmark> = if is_same {
                Vec::new()
            } else {
                let added = added_by(&shown.title, &shown.things);
                added.into_iter().map(|it| it.placed).collect()
            };
            let now: Vec<Lifted> = if is_same {
                std::mem::take(&mut was)
            } else {
                let level = |it: &PlacedLandmark| (it.foot.latitude_rad, it.foot.longitude_rad);
                things
                    .into_iter()
                    .map(|mut placed| {
                        let same = was.iter().position(|it| {
                            level(&it.placed) == level(&placed)
                                && it.placed.facing_rad == placed.facing_rad
                                && it.placed.model == placed.model
                        });
                        if let Some(at) = same {
                            let mut it = was.swap_remove(at);
                            // How far over the ground it is may be another.
                            it.waits = true;
                            return it;
                        }
                        let alike = self.meshes.iter().find(|it| it.model == placed.model);
                        if let Some(alike) = alike {
                            placed.model = Arc::clone(&alike.model);
                        }
                        Lifted {
                            placed,
                            drawn: None,
                            lost: BTreeSet::new(),
                            waits: true,
                        }
                    })
                    .collect()
            };
            for gone in was.into_iter().filter_map(|it| it.drawn) {
                take_away(gone, ports);
            }
            for (thing, mut it) in (0..).zip(now) {
                if let Some(height_m) = up.feet.get(&thing) {
                    if it.placed.foot.height_m != *height_m
                        && let Some(drawn) = it.drawn.take()
                    {
                        take_away(drawn, ports);
                    }
                    it.placed.foot.height_m = *height_m;
                    it.waits = false;
                }
                self.kept
                    .push(Kept::of_put_up(it.placed.foot, *number, thing));
                self.landmarks.push(it.placed);
                self.drawn.push(it.drawn);
                self.lost.push(it.lost);
                self.waits.push(it.waits);
                self.up.push((*number, up.since));
            }
        }
        for (_, was) in before.into_values() {
            for gone in was.into_iter().filter_map(|it| it.drawn) {
                take_away(gone, ports);
            }
        }
        self.dressed.resize(self.waits.len(), false);
        self.read = None;
    }

    /// Whether where a landmark stands is not known yet.
    fn waits(&self, index: usize) -> bool {
        index
            .checked_sub(self.mods_from)
            .and_then(|number| self.waits.get(number))
            .is_some_and(|waits| *waits)
    }

    /// What mods put up, in the order of their places, with the pieces that
    /// are lost of each. `None` for one whose ground is not known yet.
    pub(crate) fn of_mods(
        &self,
    ) -> impl Iterator<Item = Option<(&PlacedLandmark, &BTreeSet<u32>)>> {
        let there = self.landmarks.iter().zip(&self.lost);
        let there = there.take(self.up_from).skip(self.mods_from);
        there
            .zip(&self.waits)
            .map(|(it, waits)| (!waits).then_some(it))
    }

    /// Those that mods put up of which most is gone, by number.
    pub(crate) fn ruined(&self) -> &BTreeSet<u32> {
        &self.ruined
    }

    /// Takes over which of them are dressed in all that their files show.
    pub(crate) fn dress(&mut self, dressed: impl Iterator<Item = bool>) {
        let drawn = self.drawn.iter_mut().skip(self.mods_from);
        for ((now, was), drawn) in dressed.zip(&mut self.dressed).zip(drawn) {
            if *was != now {
                *was = now;
                if let Some(drawn) = drawn {
                    drawn.is_old = true;
                }
            }
        }
    }

    /// The landmarks there are.
    pub(crate) fn placed(&self) -> impl Iterator<Item = &PlacedLandmark> {
        self.landmarks.iter()
    }

    /// Whether a place in Earth-centred metres is over the foot of a drop tower, where its
    /// seats go up and down.
    pub(crate) fn at_drop(&self, at: DVec3) -> bool {
        self.landmarks.iter().any(|landmark| {
            let here = landmark.local(at);
            let mut towers = landmark.model.rides.iter().filter_map(|ride| match ride {
                Ride::Drop(tower) => Some(tower.shape()),
                _ => None,
            });
            towers.any(|tower| {
                let off = here - tower.middle;
                off.x.hypot(off.z) < tower.door.x.hypot(tower.door.z)
            })
        })
    }

    /// Where the middle of each train and each side of a drop tower that runs
    /// was last drawn, in Earth-centred metres.
    pub(crate) fn trains(&self) -> impl Iterator<Item = DVec3> {
        self.landmarks
            .iter()
            .zip(&self.drawn)
            .filter_map(|(landmark, drawn)| Some((landmark, drawn.as_ref()?)))
            .flat_map(|(landmark, drawn)| {
                landmark
                    .model
                    .rides
                    .iter()
                    .zip(&drawn.rides)
                    .filter_map(move |(ride, running)| {
                        let middle = match ride {
                            Ride::Train(train) => train.cars.len() / 2,
                            Ride::Drop(_) => 0,
                            Ride::Carousel(_) => return None,
                        };
                        let at = ride.car_at(middle, running.gone?)?.at;
                        Some(landmark.place(at, Quat::IDENTITY).translation)
                    })
            })
    }

    /// How far from one place towards another the first piece of a landmark is that the camera
    /// does not look through, in metres.
    pub(crate) fn met_m(&self, from: Geodetic, to: Geodetic) -> Option<f64> {
        let (start, end) = (from.to_ecef(), to.to_ecef());
        let long_m = start.distance(end);
        let landmarks = self.landmarks.iter().zip(&self.drawn).zip(&self.lost);
        landmarks
            .filter_map(|((landmark, drawn), lost)| {
                let meshes = self.meshes.get(drawn.as_ref()?.meshes)?;
                let away_m = landmark.foot.to_ecef().distance(start);
                if away_m > meshes.reach_m + long_m {
                    return None;
                }
                let (from, to) = (landmark.local(start), landmark.local(end));
                let blocks = meshes.blocks.iter();
                // From within a room it does not go out through a doorway either.
                let rooms = landmark.model.rooms.iter();
                let out = rooms.filter_map(|room| leaves(from, to, [room.low, room.high]));
                blocks
                    .filter(|(number, solid)| {
                        solid.middle.distance(from) <= solid.half.length() + long_m as f32
                            && !lost.contains(number)
                    })
                    .filter_map(|(_, solid)| {
                        let back = solid.rotation.inverse();
                        let own = |at: Vec3| back.rotate(at - solid.middle).as_dvec3();
                        enters(own(from), own(to), DVec3::ZERO, solid.half.as_dvec3())
                    })
                    .chain(out)
                    .min_by(f64::total_cmp)
            })
            .min_by(f64::total_cmp)
            .map(|share| share * long_m)
    }

    /// Whether a place in Earth-centred metres is in a room of a landmark.
    pub(crate) fn indoors(&self, at: DVec3) -> bool {
        self.landmarks
            .iter()
            .filter(|landmark| landmark.foot.to_ecef().distance(at) < SHOWN_WITHIN_M)
            .any(|landmark| landmark.has_indoors(at))
    }

    /// The lights in rooms nearest `eye`, at most `most` of them and none
    /// farther than `within_m` metres, nearest first, with where each is in
    /// Earth-centred metres.
    pub(crate) fn room_lights_near(
        &self,
        eye: DVec3,
        within_m: f64,
        most: usize,
    ) -> Vec<(DVec3, RoomLight)> {
        let mut near: Vec<(f64, DVec3, RoomLight)> = self
            .landmarks
            .iter()
            .filter(|landmark| landmark.foot.to_ecef().distance(eye) < SHOWN_WITHIN_M)
            .flat_map(|landmark| {
                let rooms = landmark.model.rooms.iter();
                rooms.flat_map(|room| &room.lights).map(|light| {
                    let at = landmark.place(light.at, Quat::IDENTITY).translation;
                    (at.distance(eye), at, *light)
                })
            })
            .filter(|(away_m, ..)| *away_m < within_m)
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        near.truncate(most);
        near.into_iter().map(|(_, at, light)| (at, light)).collect()
    }

    /// The lamps on models of the library nearest `eye`, at most `most` of them and none
    /// farther than `within_m` metres, nearest first, in Earth-centred metres. A broken one
    /// is dark.
    pub(crate) fn library_lamps_near(&self, eye: DVec3, within_m: f64, most: usize) -> Vec<DVec3> {
        let near = |index: &usize| {
            let there = self.landmarks.get(*index);
            there.is_some_and(|it| it.foot.to_ecef().distance(eye) < within_m + MODEL_REACH_M)
                && !self.waits(*index)
        };
        let mut lamps: Vec<(f64, DVec3)> = Vec::new();
        // Only mods and players put such models down, and stalls to play at are of them.
        let has_them = |index: &usize| {
            *index >= self.mods_from
                || self
                    .landmarks
                    .get(*index)
                    .is_some_and(|it| !it.model.games.is_empty() && it.model.rooms.is_empty())
        };
        for index in (0..self.landmarks.len()).filter(has_them).filter(near) {
            let (landmark, lost) = (&self.landmarks[index], &self.lost[index]);
            for (number, piece) in (0..).zip(landmark.model.pieces()) {
                if let Some(at) = piece.lamp().filter(|_| !lost.contains(&number)) {
                    let at = landmark.place(at, Quat::IDENTITY).translation;
                    lamps.push((at.distance(eye), at));
                }
            }
        }
        lamps.retain(|(away_m, _)| *away_m < within_m);
        lamps.sort_by(|a, b| a.0.total_cmp(&b.0));
        lamps.into_iter().take(most).map(|(_, at)| at).collect()
    }

    /// The models of the library within so many metres of a place in Earth-centred metres that
    /// mods and players have put down and that are whole: what each is and its middle, in
    /// Earth-centred metres.
    pub(crate) fn library_models_near(&self, ear: DVec3, within_m: f64) -> Vec<(Prop, DVec3)> {
        let mut found = Vec::new();
        for index in self.mods_from..self.landmarks.len() {
            let (landmark, lost) = (&self.landmarks[index], &self.lost[index]);
            let away_m = landmark.foot.to_ecef().distance(ear);
            if away_m > within_m + MODEL_REACH_M || self.waits(index) {
                continue;
            }
            for (number, piece) in (0..).zip(landmark.model.pieces()) {
                let PieceShape::Prop(prop) = piece.shape else {
                    continue;
                };
                let at = landmark.place(piece.center, Quat::IDENTITY).translation;
                if !lost.contains(&number) && at.distance(ear) < within_m {
                    found.push((prop, at));
                }
            }
        }
        found
    }

    /// Takes over which quarters have power.
    pub(crate) fn show_supply(&mut self, supply: &SupplyNews) {
        if self.supply != *supply {
            self.supply.clone_from(supply);
        }
    }

    /// Takes over what is broken of them. `change` counts the changes of the
    /// damage.
    pub(crate) fn show_damage(&mut self, (damage, change): (&DamageBook, u64)) {
        if self.read == Some(change) {
            return;
        }
        self.read = Some(change);
        let models = self.landmarks.iter().map(|it| &it.model);
        for ((model, kept), (lost, drawn)) in models
            .zip(&self.kept)
            .zip(self.lost.iter_mut().zip(&mut self.drawn))
        {
            let now = match model.made_of {
                Some(_) => kept.lost(damage),
                None => BTreeSet::new(),
            };
            if *lost != now {
                *lost = now;
                if let Some(drawn) = drawn {
                    drawn.is_old = true;
                }
            }
        }
        let of_mods = self.landmarks.iter().zip(&self.lost);
        let of_mods = of_mods.take(self.up_from).skip(self.mods_from);
        self.ruined = (0..)
            .zip(of_mods)
            .filter(|(_, (landmark, lost))| lost.len() * 2 > landmark.model.pieces().len())
            .map(|(number, _)| number)
            .collect();
    }

    /// The townspeople on the rides near `moment.eye` and on foot there, with
    /// so large a share of their seats taken, 0 to 1.
    pub(crate) fn riders(&self, moment: &Moment, share: f32) -> Vec<ReplicatedEntity> {
        let mut riders = Vec::new();
        let drawn = self.landmarks.iter().zip(&self.lost).zip(&self.drawn);
        let rides = drawn.flat_map(|((landmark, lost), drawn)| {
            let running = drawn.iter().flat_map(|drawn| &drawn.rides);
            let rides = landmark.model.rides.iter().zip(running);
            let powered = self.supply.has_power_at(landmark.foot) && moment.powered;
            let powered = powered && lost.is_empty();
            rides.map(move |(ride, running)| (landmark, ride, running, powered))
        });
        for (number, (landmark, ride, running, powered)) in rides.enumerate() {
            let away_m = landmark.foot.to_ecef().distance(moment.eye);
            if away_m > RIDERS_WITHIN_M || running.gone.is_none() {
                continue;
            }
            let first = FIRST_RIDER + number as u64 * RIDERS_A_RIDE;
            let salt = RIDERS_SALT ^ number as u64;
            let mut run = running.run;
            let gone = run.step(ride, moment.seconds, powered);
            for person in ride.townspeople(&run, moment.seconds, powered, share, salt) {
                let (kind, transform) = match person.at {
                    TownspersonAt::Seat { car, seat } => {
                        let feet = ride.seats(car).get(seat);
                        let Some((bearing, feet)) = ride.car_at(car, gone).zip(feet) else {
                            continue;
                        };
                        let kind = if ride.is_astride(car) {
                            StandIn::Riding
                        } else {
                            StandIn::Sitting
                        };
                        let at = bearing.at + bearing.rotation.rotate(*feet);
                        (kind, landmark.place(at, bearing.rotation))
                    }
                    TownspersonAt::Foot { at, ahead } => {
                        (StandIn::Person, standing(landmark, at, ahead))
                    }
                };
                let color = STREET_COLORS[person.who as usize % STREET_COLORS.len()];
                riders.push(ReplicatedEntity {
                    id: NetId(first + person.who % RIDERS_A_RIDE),
                    transform,
                    appearance: Appearance::Figure {
                        kind,
                        size: RIDER_SIZE_M,
                        color,
                        ground_drop: 0.0,
                        dents: Dents::NONE,
                    },
                    guise: None,
                });
            }
        }
        riders.sort_by_key(|rider| rider.id);
        riders.dedup_by_key(|rider| rider.id);
        riders
    }

    /// Shows the landmarks as they are at a moment.
    pub fn update(&mut self, ports: &mut ClientPorts, moment: &Moment) {
        if self.failed {
            return;
        }
        // All the models at once would hold up the first frame.
        let most = self.meshes.len() + MODELS_IN_FRAME;
        for index in 0..self.landmarks.len() {
            if self.waits(index) {
                continue;
            }
            if let Err(error) = self.show(ports.render.as_mut(), index, most, moment) {
                self.failed = true;
                let name = self.landmarks.get(index).map_or("", |it| it.name.as_str());
                ports.telemetry.log(
                    Severity::Error,
                    "earth_viewer",
                    &format!("{name} not drawn: {error}"),
                );
                return;
            }
        }
    }

    fn show(
        &mut self,
        render: &mut dyn RenderPort,
        index: usize,
        most: usize,
        moment: &Moment,
    ) -> Result<(), RenderError> {
        let Some((landmark, held)) = self.landmarks.get(index).zip(self.drawn.get_mut(index))
        else {
            return Ok(());
        };
        let away = landmark.foot.to_ecef().distance(moment.eye);
        let drawn = match held {
            Some(drawn) => drawn,
            None if away < SHOWN_WITHIN_M => {
                let paint = match self.paint {
                    Some(paint) => paint,
                    None => *self.paint.insert(render.create_material(MaterialDesc {
                        roughness: ROUGHNESS,
                        ..MaterialDesc::default()
                    })?),
                };
                let known = self
                    .meshes
                    .iter()
                    .position(|meshes| Arc::ptr_eq(&meshes.model, &landmark.model));
                let meshes = match known {
                    Some(meshes) => meshes,
                    // Its turn comes in a later frame.
                    None if self.meshes.len() >= most => return Ok(()),
                    None => {
                        self.meshes.push(make_meshes(render, &landmark.model)?);
                        self.meshes.len() - 1
                    }
                };
                held.insert(stand(
                    render,
                    landmark,
                    meshes,
                    &self.meshes[meshes],
                    paint,
                )?)
            }
            None => return Ok(()),
        };
        let Some(meshes) = self.meshes.get(drawn.meshes) else {
            return Ok(());
        };
        let nothing = BTreeSet::new();
        let lost = self.lost.get(index).unwrap_or(&nothing);
        if drawn.is_old
            && let Some(paint) = self.paint
        {
            let is_dressed = (index.checked_sub(self.mods_from))
                .and_then(|number| self.dressed.get(number))
                .is_some_and(|it| *it);
            let gone = if is_dressed {
                lost.union(&landmark.model.unseen).copied().collect()
            } else {
                lost.clone()
            };
            drawn.make_again(render, landmark, meshes, &gone, paint)?;
        }
        let has_power = moment.powered && self.supply.has_power_at(landmark.foot);
        let slack = if matches!(drawn.look, Look::Whole(_)) {
            WHOLE_SLACK
        } else {
            1.0
        };
        let whole_m = meshes.whole_m * slack;
        let look = if away >= meshes.shown_m {
            Look::Hidden
        } else if away >= whole_m {
            Look::Plain
        } else {
            Look::Whole(has_power && moment.sun_rad < LAMPS_BELOW_RAD)
        };
        if look != drawn.look {
            let lit = match look {
                Look::Whole(lit) => Some(lit),
                Look::Plain | Look::Hidden => None,
            };
            drawn.whole.show(render, lit)?;
            if let Some(plain) = drawn.plain {
                render.set_instance_visible(plain, look == Look::Plain)?;
            }
            drawn.look = look;
        }
        for (ride, running) in landmark.model.rides.iter().zip(&mut drawn.rides) {
            // Trains and towers are lit as the landmark is. A carousel is
            // indoors, and its lamps are on whenever there is power.
            let (within_m, lit) = match ride {
                Ride::Train(_) | Ride::Drop(_) => (RUNS_WITHIN_M, look == Look::Whole(true)),
                Ride::Carousel(_) => (TURNS_WITHIN_M, has_power),
            };
            let indoors = matches!(ride, Ride::Carousel(_));
            let hidden = look == Look::Hidden || (indoors && away > TURNS_WITHIN_M * slack);
            let lit = (!hidden).then_some(lit);
            if lit != running.lit {
                for car in &running.cars {
                    car.show(render, lit)?;
                }
                running.lit = lit;
            }
            if hidden || (running.gone.is_some() && away > within_m * slack) {
                continue;
            }
            let gone = {
                let powered = has_power && lost.is_empty();
                running.run.step(ride, moment.seconds, powered)
            };
            if running.gone == Some(gone) {
                continue;
            }
            for (index, car) in running.cars.iter().enumerate() {
                let Some(bearing) = ride.car_at(index, gone) else {
                    continue;
                };
                let place = landmark.place(bearing.at, bearing.rotation);
                for part in car.all() {
                    render.set_instance_transform(part, place)?;
                }
            }
            running.gone = Some(gone);
        }
        Ok(())
    }
}

/// The pieces of a model that are drawn from further off: all but the small
/// ones.
fn plain_pieces(pieces: &[Piece], reach_m: f32) -> impl Iterator<Item = &Piece> {
    let least_m = reach_m * PLAIN_LEAST_SHARE;
    pieces
        .iter()
        .filter(move |piece| piece.extent_m() >= least_m)
}

/// The same piece as it is drawn from further off: a model of the library as the box it fills.
fn plainer(piece: &Piece) -> Piece {
    match piece.shape {
        PieceShape::Prop(_) => Piece {
            shape: PieceShape::Box,
            ..*piece
        },
        _ => *piece,
    }
}

/// From how near a model that reaches so far from its foot is drawn whole, and from how near
/// at all, in metres.
fn seen_from_m(pieces: &[Piece], reach_m: f64) -> (f64, f64) {
    let is_library = |piece: &Piece| matches!(piece.shape, PieceShape::Prop(_));
    if !pieces.is_empty() && pieces.iter().all(is_library) {
        let (least_m, most_m) = LIBRARY_WHOLE_M;
        let whole_m = (reach_m * LIBRARY_WHOLE_WITHIN_REACHES).clamp(least_m, most_m);
        let shown_m = (reach_m * LIBRARY_SHOWN_WITHIN_REACHES).max(whole_m);
        return (whole_m, shown_m.min(SHOWN_WITHIN_M));
    }
    let whole_m = (reach_m * WHOLE_WITHIN_REACHES).max(WHOLE_LEAST_M);
    (whole_m, SHOWN_WITHIN_M)
}

/// The mesh of those, if there are any.
fn plain_mesh(
    render: &mut dyn RenderPort,
    pieces: &[Piece],
    reach_m: f32,
) -> Result<Option<MeshHandle>, RenderError> {
    let plain: Vec<Piece> = plain_pieces(pieces, reach_m).map(plainer).collect();
    let mesh = pieces_mesh(&plain);
    if mesh.positions.is_empty() {
        return Ok(None);
    }
    render.create_mesh(mesh).map(Some)
}

fn make_meshes(
    render: &mut dyn RenderPort,
    model: &Arc<LandmarkModel>,
) -> Result<Meshes, RenderError> {
    let pieces = model.pieces();
    let reach_m = model.reach_m();
    let whole = dress(render, &pieces)?;
    let plain = plain_mesh(render, &pieces, reach_m)?;
    let mut cars = Vec::new();
    for ride in &model.rides {
        // Horses that are alike share their meshes.
        let mut made: Vec<(&[Piece], Dressed)> = Vec::new();
        let mut dressed = Vec::new();
        for car in ride.cars() {
            let known = made.iter().find(|(pieces, _)| *pieces == car);
            let one = match known {
                Some((_, one)) => one.clone(),
                None => {
                    let one = dress(render, car)?;
                    made.push((car, one.clone()));
                    one
                }
            };
            dressed.push(one);
        }
        cars.push(dressed);
    }
    let (whole_m, shown_m) = seen_from_m(&pieces, reach_m.into());
    Ok(Meshes {
        model: Arc::clone(model),
        reach_m: f64::from(reach_m),
        whole_m,
        shown_m,
        whole,
        plain,
        cars,
        blocks: blocks_of(&pieces),
    })
}

/// Makes the meshes of pieces that keep together.
fn dress(render: &mut dyn RenderPort, pieces: &[Piece]) -> Result<Dressed, RenderError> {
    let mut lights: Vec<[f32; 3]> = Vec::new();
    for light in pieces.iter().filter_map(|piece| piece.light) {
        if !lights.contains(&light) {
            lights.push(light);
        }
    }
    let unlit = shining_mesh(pieces, false);
    let paint = (!unlit.positions.is_empty())
        .then(|| render.create_mesh(unlit))
        .transpose()?;
    let mut lamps = Vec::new();
    for light in lights {
        let of_it = pieces.iter().filter(|piece| piece.light == Some(light));
        let mesh = shining_mesh(of_it, true);
        if mesh.positions.is_empty() {
            continue;
        }
        lamps.push((
            render.create_mesh(mesh)?,
            render.create_material(MaterialDesc {
                roughness: ROUGHNESS,
                emissive: light,
                ..MaterialDesc::default()
            })?,
        ));
    }
    Ok(Dressed { paint, lamps })
}

/// How someone stands at a place on a landmark, looking `ahead`: upright where
/// they are, as other people do.
fn standing(landmark: &PlacedLandmark, at: Vec3, ahead: Vec3) -> Transform {
    let placed = landmark.place(at, Quat::IDENTITY);
    let frame = LocalFrame::at(Geodetic::from_ecef(placed.translation));
    let ahead = frame.direction_to_local(placed.rotation.rotate(ahead).as_dvec3());
    let turn = DQuat::from_rotation_y(-ahead.x.atan2(-ahead.z));
    Transform::from_translation(placed.translation)
        .with_rotation((frame.orientation() * turn).as_quat())
}

/// Puts one mesh of a landmark up, hidden.
fn put(
    render: &mut dyn RenderPort,
    landmark: &PlacedLandmark,
    (mesh, material): (MeshHandle, MaterialHandle),
    casts_shadows: bool,
) -> Result<InstanceHandle, RenderError> {
    let here = landmark.place(Vec3::ZERO, Quat::IDENTITY);
    render.spawn_instance(InstanceDesc {
        visible: false,
        casts_shadows,
        ..InstanceDesc::new(mesh, material, here)
    })
}

/// Puts pieces that keep together up, hidden.
fn stood(
    render: &mut dyn RenderPort,
    landmark: &PlacedLandmark,
    pieces: &Dressed,
    paint: MaterialHandle,
) -> Result<Stood, RenderError> {
    let painted = pieces
        .paint
        .map(|mesh| put(render, landmark, (mesh, paint), true))
        .transpose()?;
    let mut lamps = Vec::new();
    for (mesh, glow) in &pieces.lamps {
        lamps.push([
            put(render, landmark, (*mesh, paint), false)?,
            put(render, landmark, (*mesh, *glow), false)?,
        ]);
    }
    Ok(Stood {
        paint: painted,
        lamps,
    })
}

impl Drawn {
    /// Takes it out of the scene. The meshes it shares stay, for others or
    /// for when it is put up again.
    fn take_away(self, render: &mut dyn RenderPort) -> Result<(), RenderError> {
        let cars = self.rides.iter().flat_map(|ride| &ride.cars);
        for instance in cars
            .chain([&self.whole])
            .flat_map(Stood::all)
            .chain(self.plain)
        {
            render.despawn_instance(instance)?;
        }
        self.left.map_or(Ok(()), |left| left.destroy(render))
    }

    /// Draws what stands still again, hidden, without the pieces in `lost`.
    fn make_again(
        &mut self,
        render: &mut dyn RenderPort,
        landmark: &PlacedLandmark,
        meshes: &Meshes,
        lost: &BTreeSet<u32>,
        paint: MaterialHandle,
    ) -> Result<(), RenderError> {
        self.is_old = false;
        if lost.is_empty() && self.left.is_none() {
            return Ok(());
        }
        for instance in self.whole.all().chain(self.plain) {
            render.despawn_instance(instance)?;
        }
        if let Some(old) = self.left.take() {
            old.destroy(render)?;
        }
        let (whole, plain) = if lost.is_empty() {
            (&meshes.whole, meshes.plain)
        } else {
            let pieces = (0..).zip(landmark.model.pieces());
            let pieces: Vec<Piece> = pieces
                .filter(|(number, _)| !lost.contains(number))
                .map(|(_, piece)| piece)
                .collect();
            let whole = dress(render, &pieces)?;
            let plain = plain_mesh(render, &pieces, meshes.reach_m as f32)?;
            let left = self.left.insert(Left { whole, plain });
            (&left.whole, left.plain)
        };
        self.whole = stood(render, landmark, whole, paint)?;
        self.plain = plain
            .map(|mesh| put(render, landmark, (mesh, paint), true))
            .transpose()?;
        self.look = Look::Hidden;
        Ok(())
    }
}

/// Puts a landmark up, hidden.
fn stand(
    render: &mut dyn RenderPort,
    landmark: &PlacedLandmark,
    index: usize,
    meshes: &Meshes,
    paint: MaterialHandle,
) -> Result<Drawn, RenderError> {
    let mut stood = |pieces: &Dressed| stood(render, landmark, pieces, paint);
    let whole = stood(&meshes.whole)?;
    let mut rides = Vec::new();
    for cars in &meshes.cars {
        let cars: Result<Vec<Stood>, RenderError> = cars.iter().map(&mut stood).collect();
        rides.push(Running {
            cars: cars?,
            gone: None,
            lit: None,
            run: RideRun::default(),
        });
    }
    let plain = (meshes.plain)
        .map(|mesh| put(render, landmark, (mesh, paint), true))
        .transpose()?;
    Ok(Drawn {
        meshes: index,
        whole,
        plain,
        rides,
        look: Look::Hidden,
        // It may have been broken before it was first seen.
        is_old: true,
        left: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::earth::lamps::{Overhead, StreetLamps};
    use ow_assembly::{
        Assembly, Carousel, CarouselShape, Connection, Mount, Part, Track, TrackShape, Train,
    };
    use ow_geo::Geodetic;

    fn model() -> Arc<LandmarkModel> {
        let track = Track::new(&TrackShape {
            through: vec![
                Vec3::new(0.0, 1.0, 0.0),
                Vec3::new(20.0, 6.0, 0.0),
                Vec3::new(20.0, 2.0, 20.0),
                Vec3::new(0.0, 1.0, 20.0),
            ],
            lift: (0, 1),
            lift_speed_m_s: 2.0,
            drag: 0.02,
            brake_m_s2: 4.0,
            stands_s: 10.0,
            bank_most_rad: 0.8,
        })
        .unwrap();
        let block = |size: f32| Piece::block(Vec3::Y, Vec3::splat(size), [0.5, 0.5, 0.5, 1.0]);
        Arc::new(LandmarkModel {
            assembly: Assembly::new(vec![Part {
                name: "walls".to_owned(),
                on: None,
                at: Vec3::ZERO,
                connection: Connection::Fixed,
                pieces: vec![block(10.0), block(0.1), block(0.2).lit()],
            }])
            .unwrap(),
            rides: vec![Ride::Train(Train {
                track,
                cars: vec![vec![block(1.0)]; 2],
                spacing_m: 2.0,
                seats: vec![Vec3::Y; 4],
                door: Vec3::X,
                way: vec![Vec3::new(9.0, 0.0, -6.0)],
            })],
            rooms: Vec::new(),
            flags: Vec::new(),
            made_of: Some(ow_destruction::Material::Steel),
            unseen: BTreeSet::new(),
            games: Vec::new(),
        })
    }

    fn placed(model: &Arc<LandmarkModel>, latitude_deg: f64) -> PlacedLandmark {
        PlacedLandmark {
            name: "Test".to_owned(),
            foot: Geodetic::from_degrees(latitude_deg, -118.5, 0.0),
            facing_rad: 0.0,
            model: Arc::clone(model),
            cleared: Vec::new(),
        }
    }

    fn moment(from: &PlacedLandmark, away_m: f32, seconds: f64) -> Moment {
        Moment {
            eye: from.place(Vec3::Y * away_m, Quat::IDENTITY).translation,
            seconds,
            sun_rad: 1.0,
            powered: true,
        }
    }

    #[test]
    fn landmarks_alike_share_their_meshes() {
        let model = model();
        let list = vec![placed(&model, 34.0), placed(&model, 34.001)];
        let near = moment(&list[0], 20.0, 0.0);
        let mut layer = LandmarkLayer::new(list);
        layer.update(&mut ClientPorts::null(), &near);
        assert!(!layer.failed);
        assert_eq!(layer.meshes.len(), 1);
        assert_eq!(layer.drawn.iter().flatten().count(), 2);
    }

    #[test]
    fn what_mods_bring_waits_for_its_ground_and_goes_with_its_world() {
        let place = placed(&model(), 34.0);
        let near = moment(&place, 20.0, 0.0);
        let mut layer = LandmarkLayer::new(vec![place]);
        let mut ports = ClientPorts::null();
        let text = "model post\npiece box 0 1 0 1 2 1 1 0 0\nend model\n\
                    place a post 34.0001 -118.5 0\nplace b post 34.0002 -118.5 0\n";
        let mut here = ModsHere {
            mods: vec![ow_session::ModShown {
                id: "a".to_owned(),
                title: "A".to_owned(),
                version: ow_mods::Version(1, 0, 0),
                things_text: text.to_owned(),
                things: ow_mods::Things::parse(text).unwrap(),
                files: Vec::new(),
            }],
            count: 1,
            ..ModsHere::default()
        };
        let mut drawn = |here: &ModsHere| {
            layer.take_mods(&mut ports, here);
            layer.update(&mut ports, &near);
            assert!(!layer.failed);
            let there: Vec<bool> = layer.drawn.iter().map(Option::is_some).collect();
            there
        };
        assert_eq!(drawn(&here), [true, false, false]);
        here.feet.insert(1, 4.0);
        assert_eq!(drawn(&here), [true, false, true]);
        // One from a server that does not know its own places.
        here.feet.insert(9, 4.0);
        assert_eq!(drawn(&here), [true, false, true]);
        let gone = ModsHere {
            count: 2,
            ..ModsHere::default()
        };
        assert_eq!(drawn(&gone), [true]);
    }

    #[test]
    fn lamps_put_down_light_what_is_round_them_until_they_break() {
        let lamp = Piece::prop(
            ow_props::Prop::TableLamp,
            Vec3::Y,
            Quat::IDENTITY,
            [0.2, 0.3, 0.5, 1.0],
        );
        let with = |lamp: Piece| {
            let assembly = Assembly::new(vec![Part {
                name: "lamp".to_owned(),
                on: None,
                at: Vec3::ZERO,
                connection: Connection::Fixed,
                pieces: vec![lamp],
            }]);
            Arc::new(LandmarkModel {
                assembly: assembly.unwrap(),
                rides: Vec::new(),
                rooms: Vec::new(),
                flags: Vec::new(),
                made_of: Some(ow_destruction::Material::Glass),
                unseen: BTreeSet::new(),
                games: Vec::new(),
            })
        };
        let place = placed(&with(lamp.lit()), 34.0);
        let eye = place.place(Vec3::Y, Quat::IDENTITY).translation;
        let mut layer = LandmarkLayer::new(vec![place]);
        layer.mods_from = 0;
        let lit = layer.library_lamps_near(eye, 10.0, 4);
        assert_eq!(lit.len(), 1);
        let high_m = lit[0].length() - eye.length();
        assert!(high_m > 0.1 && high_m < 0.6, "{high_m}");
        layer.lost[0].insert(0);
        assert!(layer.library_lamps_near(eye, 10.0, 4).is_empty());
        let mut dark = LandmarkLayer::new(vec![placed(&with(lamp), 34.0)]);
        dark.mods_from = 0;
        assert!(dark.library_lamps_near(eye, 10.0, 4).is_empty());
    }

    #[test]
    fn it_is_whole_near_by_plain_further_off_and_then_gone() {
        let list = vec![placed(&model(), 34.0)];
        let place = list[0].clone();
        let mut layer = LandmarkLayer::new(list);
        let mut ports = ClientPorts::null();
        let mut look = |away_m: f32, sun_rad: f64, powered: bool| {
            layer.update(
                &mut ports,
                &Moment {
                    sun_rad,
                    powered,
                    ..moment(&place, away_m, 0.0)
                },
            );
            layer.drawn[0].as_ref().map(|drawn| drawn.look)
        };
        assert_eq!(look(20_000.0, 1.0, true), None);
        assert_eq!(look(5_000.0, 1.0, true), Some(Look::Plain));
        assert_eq!(look(50.0, 1.0, true), Some(Look::Whole(false)));
        assert_eq!(look(50.0, -0.2, true), Some(Look::Whole(true)));
        assert_eq!(look(50.0, -0.2, false), Some(Look::Whole(false)));
        assert_eq!(look(20_000.0, 1.0, true), Some(Look::Hidden));
    }

    #[test]
    fn a_wall_hides_somebody_and_a_rail_or_a_pane_does_not() {
        let paint = [0.5, 0.5, 0.5, 1.0];
        let wall = Piece::block(Vec3::Y, Vec3::new(4.0, 2.0, 0.3), paint);
        let rail = Piece::block(Vec3::Y, Vec3::new(4.0, 0.1, 0.1), paint);
        let pane = Piece::block(Vec3::Y, Vec3::new(4.0, 2.0, 0.02), [0.5, 0.5, 0.5, 0.3]);
        let tent = Piece::new(
            PieceShape::Prism { sides: 4, top: 0.0 },
            Vec3::Y,
            Vec3::splat(4.0),
            paint,
        );
        let blocks = blocks_of(&[rail, pane, wall, tent]);
        let numbers: Vec<u32> = blocks.iter().map(|(number, _)| *number).collect();
        assert_eq!(numbers, vec![2]);
    }

    #[test]
    fn the_camera_meets_a_wall_that_has_not_come_down() {
        let paint = [0.5, 0.5, 0.5, 1.0];
        let wall = Piece::block(Vec3::Y, Vec3::new(4.0, 2.0, 0.4), paint);
        let mut walls = LandmarkModel::clone(&model());
        walls.assembly = Assembly::new(vec![Part {
            name: "wall".to_owned(),
            on: None,
            at: Vec3::ZERO,
            connection: Connection::Fixed,
            pieces: vec![wall],
        }])
        .unwrap();
        let place = placed(&Arc::new(walls), 34.0);
        let mut layer = LandmarkLayer::new(vec![place.clone()]);
        let at = |x: f32, z: f32| {
            Geodetic::from_ecef(
                place
                    .place(Vec3::new(x, 1.0, z), Quat::IDENTITY)
                    .translation,
            )
        };
        let met_m = |layer: &LandmarkLayer, x: f32| layer.met_m(at(x, 3.0), at(x, -3.0));
        assert_eq!(met_m(&layer, 0.0), None, "it has not been drawn yet");
        layer.update(&mut ClientPorts::null(), &moment(&place, 20.0, 0.0));
        assert!((met_m(&layer, 0.0).unwrap() - 2.8).abs() < 0.01);
        assert_eq!(met_m(&layer, 3.0), None, "past its end");
        layer.lost[0].insert(0);
        assert_eq!(met_m(&layer, 0.0), None);
    }

    #[test]
    fn small_pieces_are_left_out_from_further_off() {
        let model = model();
        let pieces = model.pieces();
        assert_eq!(plain_pieces(&pieces, model.reach_m()).count(), 1);
    }

    #[test]
    fn a_train_waits_in_the_station_for_the_power() {
        let model = model();
        let ride = model.rides[0].clone();
        let place = placed(&model, 34.0);
        let mut layer = LandmarkLayer::new(vec![place.clone()]);
        let mut ports = ClientPorts::null();
        let mut at_m = |seconds: f64, powered: bool| {
            layer.update(
                &mut ports,
                &Moment {
                    powered,
                    ..moment(&place, 20.0, seconds)
                },
            );
            layer.drawn[0].as_ref().unwrap().rides[0].gone.unwrap()
        };
        let lap = f64::from(ride.lap_s());
        // The power goes while it is out: it comes in and stays.
        assert!(at_m(4.0, true) > 1.0);
        assert!(at_m(5.0, false) > at_m(4.0, false));
        at_m(lap - 2.0, false);
        assert_eq!(at_m(lap + 5.0, false), 0.0);
        // It does not set off in the middle of a round.
        assert_eq!(at_m(lap + 6.0, true), 0.0);
        at_m(lap * 2.0 - 2.0, true);
        assert!(at_m(lap * 2.0 + 5.0, true) > 1.0);
    }

    #[test]
    fn what_is_broken_is_left_out_and_nobody_rides() {
        let model = model();
        let place = placed(&model, 34.0);
        let mut layer = LandmarkLayer::new(vec![place.clone()]);
        let mut ports = ClientPorts::null();
        let near = moment(&place, 20.0, 5.0);
        layer.update(&mut ports, &near);
        let sit = |layer: &LandmarkLayer, now: &Moment| {
            let riders = layer.riders(now, 1.0);
            let kinds = riders.iter().map(|rider| match rider.appearance {
                Appearance::Figure { kind, .. } => kind,
                _ => StandIn::Person,
            });
            kinds.filter(|kind| *kind == StandIn::Sitting).count()
        };
        assert_eq!(sit(&layer, &near), 4);
        let far = moment(&place, 900.0, 5.0);
        assert!(layer.riders(&far, 1.0).is_empty());

        let mut book = DamageBook::new();
        let mut condition = ow_destruction::Condition::AS_BUILT;
        condition.hit(1.0);
        let (tile, key) = layer.kept[0].record(1).unwrap();
        book.set(tile, key, condition);
        layer.show_damage((&book, 1));
        layer.update(&mut ports, &near);
        let drawn = layer.drawn[0].as_ref().unwrap();
        assert!(drawn.left.is_some() && !drawn.is_old && drawn.look == Look::Whole(false));
        // The next train stays in.
        let lap = f64::from(model.rides[0].lap_s());
        for into_s in [-0.5, 5.0] {
            let now = moment(&place, 20.0, lap + into_s);
            layer.update(&mut ports, &now);
            assert_eq!(sit(&layer, &now), 0, "{into_s}");
        }
        layer.show_damage((&DamageBook::new(), 2));
        layer.update(&mut ports, &near);
        assert!(layer.drawn[0].as_ref().unwrap().left.is_none() && !layer.failed);
    }

    #[test]
    fn horses_alike_share_a_mesh_and_the_room_is_lit() {
        let horse = Mount {
            pieces: vec![Piece::block(Vec3::Y, Vec3::ONE, [0.5, 0.5, 0.5, 1.0])],
            out_m: 5.0,
            seats: vec![Vec3::Y],
            ..Mount::default()
        };
        let carousel = Carousel::new(CarouselShape {
            deck: vec![Piece::block(Vec3::ZERO, Vec3::ONE, [1.0; 4]).lit()],
            deck_m: (2.0, 7.0),
            mounts: vec![horse; 6],
            turns: 3,
            turn_s: 10.0,
            gathers_s: 5.0,
            stands_s: 20.0,
            ..CarouselShape::default()
        })
        .unwrap();
        let light = RoomLight {
            at: Vec3::Y * 4.0,
            lumens: 4_000.0,
            reach_m: 12.0,
        };
        let model = Arc::new(LandmarkModel {
            rides: vec![Ride::Carousel(carousel)],
            rooms: vec![crate::Room {
                low: Vec3::new(-8.0, 0.0, -8.0),
                high: Vec3::new(8.0, 6.0, 8.0),
                lights: vec![light],
            }],
            ..(*model()).clone()
        });
        let place = placed(&model, 34.0);
        let mut layer = LandmarkLayer::new(vec![place.clone()]);
        let mut ports = ClientPorts::null();
        layer.update(&mut ports, &moment(&place, 20.0, 12.0));
        // The deck and the horses, of one mesh.
        let cars = &layer.meshes[0].cars[0];
        assert_eq!(cars.len(), 7);
        assert!(cars[0].paint.is_none() && cars[0].lamps.len() == 1);
        assert!(cars[1..].iter().all(|car| car.paint == cars[1].paint));
        let running = |layer: &LandmarkLayer| {
            let ride = &layer.drawn[0].as_ref().unwrap().rides[0];
            (ride.lit, ride.gone.unwrap())
        };
        assert_eq!(running(&layer).0, Some(true));
        assert!(running(&layer).1 > 1.0);
        layer.update(&mut ports, &moment(&place, 1_000.0, 12.0));
        assert_eq!(running(&layer).0, None);
        let eye = place.place(Vec3::Y, Quat::IDENTITY).translation;
        assert_eq!(layer.room_lights_near(eye, 10.0, 4).len(), 1);
        assert!(layer.room_lights_near(eye, 2.0, 4).is_empty());
        let outside = place.place(Vec3::new(0.0, 1.0, 9.0), Quat::IDENTITY);
        assert!(layer.indoors(eye) && !layer.indoors(outside.translation));

        // By day an eye that comes in from the street opens by degrees. At
        // night it has nothing to get used to.
        let sky = |ambient_lux: f32| ow_sky::SkyLight {
            ambient_lux,
            ..ow_sky::sky_light(ow_sky::WorldTime::from_utc(2024, 6, 20, 20, 0, 0.0), eye)
        };
        let (day, night) = (sky(20_000.0), sky(1.0));
        let mut lamps = StreetLamps::default();
        assert_eq!(lamps.eye_opens(Overhead::Sky, (&day, 1.0), 0.1), 0.0);
        let first = lamps.eye_opens(Overhead::Room, (&day, 1.0), 0.1);
        let later = lamps.eye_opens(Overhead::Room, (&day, 1.0), 5.0);
        assert!(0.0 < first && first < 1.0 && later > 2.0, "{first} {later}");
        assert!(lamps.eye_opens(Overhead::Room, (&night, 1.0), 60.0) < 0.01);
        // In the shade of a building it opens less, and under cloud, which casts
        // no shadows, not at all.
        let shade = lamps.eye_opens(Overhead::Shade, (&day, 1.0), 60.0);
        assert!(0.8 < shade && shade < later, "{shade}");
        let dull = ow_sky::SkyLight {
            sun_lux: 0.0,
            ..day
        };
        assert!(lamps.eye_opens(Overhead::Shade, (&dull, 1.0), 60.0) < 0.01);
        assert!(lamps.eye_opens(Overhead::Shade, (&day, 0.0), 60.0) < 0.01);
    }

    #[test]
    fn the_camera_stays_in_the_room_the_player_is_in() {
        let room = [Vec3::new(-4.0, 0.0, -2.0), Vec3::new(4.0, 3.0, 2.0)];
        let head = Vec3::new(1.0, 1.7, 0.0);
        let out = leaves(head, Vec3::new(1.0, 2.0, -4.0), room);
        assert!((out.unwrap() - 0.5).abs() < 1e-6);
        assert_eq!(leaves(head, Vec3::new(3.0, 2.0, 1.0), room), None);
        assert_eq!(leaves(Vec3::new(9.0, 1.0, 0.0), head, room), None);
    }
}
