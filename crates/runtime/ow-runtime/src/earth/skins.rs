//! The models and pictures that mods bring in files, drawn where the models
//! they are part of stand.
//!
//! A file is made ready once it has come from the server, and is then drawn at
//! every place that shows it. Until then, and where a file does not read, the
//! solids under it are drawn instead, plain and grey, so that nobody walks
//! into what cannot be seen. What a model loses when it is broken goes from
//! these as well.

use super::landmarks::{LandmarkLayer, Moment};
use super::skin_files::{PICTURE_GLOW, Ready, Worn, left_of, make_ready};
use super::tiles::TileInbox;
use crate::steps::{self, Step};
use crate::{ClientPorts, ModsHere, PlacedLandmark};
use ow_math::{Transform, Vec3};
use ow_mods::{FileKind, Shows};
use ow_port_render::{
    InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshData, MeshHandle, RenderError,
    RenderPort, TextureHandle,
};
use ow_port_task::TaskId;
use ow_port_telemetry::Severity;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

/// What a place shows is drawn from nearer than this many times its reach,
/// and always from nearer than `SHOWN_LEAST_M` metres.
const SHOWN_WITHIN_REACHES: f64 = 60.0;
const SHOWN_LEAST_M: f64 = 600.0;
/// How far past that it goes before it is no longer drawn, as a share.
const SLACK: f64 = 1.1;
/// The most that the pictures of a world's mods may take where they are drawn,
/// in bytes. What comes after that is not shown.
const MOST_TEXTURE_BYTES: usize = 96 * 1024 * 1024;
/// The most corners that all places together show from files.
const MOST_VERTICES: usize = 2_000_000;
/// Files are made ready after the ground and the buildings.
const PRIORITY: f32 = -1.0;
/// It is dark when the sun is lower than this, in radians, as for the lamps
/// of landmarks.
const LIT_BELOW_RAD: f64 = 0.05;

/// The materials a part of a file is drawn with: by day, and at night while
/// there is power, where that is another one.
#[derive(Debug, Clone, Copy)]
struct Look {
    day: MaterialHandle,
    night: Option<MaterialHandle>,
}

/// A file as the renderer has it.
struct Loaded {
    ready: Arc<Ready>,
    meshes: Vec<MeshHandle>,
    /// How each of its parts looks, and how it does as a lit picture.
    looks: Vec<Look>,
    textures: Vec<TextureHandle>,
    materials: Vec<MaterialHandle>,
}

/// How far a file has come.
enum State {
    /// It is not here, or its turn has not come.
    Awaited,
    Making(TaskId),
    Loaded(Loaded),
    /// It cannot be shown.
    Failed,
}

struct File {
    name: String,
    /// The title of the mod that brings it.
    of: String,
    kind: FileKind,
    /// Whether any place shows it lit.
    is_lit: bool,
    state: State,
}

/// Something from a file at a place.
struct Skin {
    /// The file, by its number among those of the world.
    file: usize,
    worn: Worn,
    is_lit: bool,
    drawn: Option<Vec<Part>>,
}

/// One part of a file as it stands at a place.
struct Part {
    day: InstanceHandle,
    night: Option<InstanceHandle>,
    /// Its own mesh, where some of it is broken off.
    own: Option<MeshHandle>,
}

/// What a place shows from files.
struct Dressed {
    skins: Vec<Skin>,
    /// What of the place is lost, as the skins are drawn.
    lost: BTreeSet<u32>,
    /// The work of leaving that out, and what will be lost once it is done.
    breaking: Option<(TaskId, BTreeSet<u32>)>,
    /// What is seen of it: nothing, or whether it is lit.
    shown: Option<bool>,
    /// Whether it is one too many.
    is_over: bool,
}

/// What mods show from files, drawn.
#[derive(Default)]
pub(crate) struct SkinLayer {
    files: Vec<File>,
    /// One for each place of the mods, in their order.
    places: Vec<Dressed>,
    /// The mods they were taken from, by when they came.
    read: Option<u64>,
    texture_bytes: usize,
    vertices: usize,
}

pub(super) fn shows(skin: &ow_mods::Skin) -> (Worn, bool) {
    let (scale, is_lit) = match skin.shows {
        Shows::Mesh { scale } => (Vec3::splat(scale), false),
        Shows::Picture {
            size_m: [wide, high],
            lit,
        } => (Vec3::new(wide, high, 1.0), lit),
    };
    let worn = Worn {
        at: skin.at,
        rotation: skin.rotation,
        scale,
    };
    (worn, is_lit)
}

impl SkinLayer {
    /// How many files are shown, and how many cannot be.
    pub(crate) fn count(&self) -> (usize, usize) {
        let how_many = |wanted: fn(&State) -> bool| {
            let files = self.files.iter();
            files.filter(|file| wanted(&file.state)).count()
        };
        (
            how_many(|state| matches!(state, State::Loaded(_))),
            how_many(|state| matches!(state, State::Failed)),
        )
    }

    /// Shows what the mods of the server's world bring, at their places among
    /// `landmarks`.
    pub(crate) fn update(
        &mut self,
        ports: &mut ClientPorts,
        inbox: &mut TileInbox,
        here: &ModsHere,
        landmarks: &mut LandmarkLayer,
        moment: &Moment,
    ) {
        if self.read != Some(here.count) {
            self.read = Some(here.count);
            self.turn_to(ports, here);
        }
        if self.files.is_empty() {
            return;
        }
        self.make(ports, inbox, here);
        let mut places = std::mem::take(&mut self.places);
        for (dressed, place) in places.iter_mut().zip(landmarks.of_mods()) {
            let Some((landmark, lost)) = place else {
                continue;
            };
            if let Err(error) = self.show(ports, inbox, dressed, (landmark, lost), moment) {
                let text = format!("{} is not shown as it should: {error}", landmark.name);
                (ports.telemetry).log(Severity::Warning, "earth_viewer", &text);
                dressed.is_over = true;
            }
        }
        landmarks.dress(places.iter().map(|it| it.is_whole()));
        self.places = places;
    }

    /// Lets go of all there is, and begins with what other mods bring.
    fn turn_to(&mut self, ports: &mut ClientPorts, here: &ModsHere) {
        let render = ports.render.as_mut();
        let mut gone = Ok(());
        for skin in self.places.drain(..).flat_map(|it| it.skins) {
            gone = gone.and(take_down(render, skin.drawn));
        }
        for file in self.files.drain(..) {
            if let State::Loaded(loaded) = file.state {
                gone = gone.and(unload(render, loaded));
            }
        }
        if let Err(error) = gone {
            let text = format!("what a mod showed was not taken away: {error}");
            (ports.telemetry).log(Severity::Warning, "earth_viewer", &text);
        }
        (self.texture_bytes, self.vertices) = (0, 0);
        for it in &here.mods {
            let first = self.files.len();
            self.files.extend(it.things.files.iter().map(|note| File {
                name: note.name.clone(),
                of: it.title.clone(),
                kind: note.kind,
                is_lit: false,
                state: State::Awaited,
            }));
            for place in &it.things.places {
                let model = it.things.models.get(&place.model);
                let mut skins = Vec::new();
                for skin in model.iter().flat_map(|model| &model.skins) {
                    let mut notes = it.things.files.iter();
                    let Some(file) = notes.position(|note| note.name == skin.file) else {
                        continue;
                    };
                    let (worn, is_lit) = shows(skin);
                    if let Some(file) = self.files.get_mut(first + file) {
                        file.is_lit |= is_lit;
                    }
                    skins.push(Skin {
                        file: first + file,
                        worn,
                        is_lit,
                        drawn: None,
                    });
                }
                self.places.push(Dressed {
                    skins,
                    lost: BTreeSet::new(),
                    breaking: None,
                    shown: None,
                    is_over: false,
                });
            }
        }
    }

    /// Makes what has come ready, one file at a time, and gives it to the
    /// renderer.
    fn make(&mut self, ports: &mut ClientPorts, inbox: &mut TileInbox, here: &ModsHere) {
        let texture_bytes = &mut self.texture_bytes;
        for file in &mut self.files {
            let State::Making(task) = file.state else {
                continue;
            };
            let Some(((), output)) = inbox.take_job(|id| (id == task).then_some(())) else {
                return;
            };
            let made = steps::outcome::<Result<Ready, String>>(output)
                .unwrap_or_else(|| Err("it could not be read".to_owned()));
            let loaded = made.and_then(|ready| {
                *texture_bytes += ready.texture_bytes();
                if *texture_bytes > MOST_TEXTURE_BYTES {
                    return Err("the pictures of all mods together are too large".to_owned());
                }
                load(ports.render.as_mut(), ready, file.is_lit).map_err(|error| error.to_string())
            });
            file.state = match loaded {
                Ok(loaded) => State::Loaded(loaded),
                Err(why) => {
                    let text = format!("{} of {} is not shown: {why}", file.name, file.of);
                    (ports.telemetry).log(Severity::Warning, "earth_viewer", &text);
                    State::Failed
                }
            };
            return;
        }
        let next = self.files.iter_mut().enumerate().find_map(|(at, file)| {
            let is_drawn = matches!(file.kind, FileKind::Model | FileKind::Picture);
            let is_next = matches!(file.state, State::Awaited) && is_drawn;
            let bytes = is_next.then(|| here.files.get(at as u32)).flatten();
            bytes.map(|bytes| (file, Arc::clone(bytes)))
        });
        if let Some((file, bytes)) = next {
            let (models, codec) = (Arc::clone(&ports.models), Arc::clone(&ports.codec));
            let kind = file.kind;
            let blocks = ports.render.capabilities().block_pictures;
            let make = move || {
                let made = make_ready(models.as_ref(), codec.as_ref(), kind, &bytes, blocks);
                Step::Done(made)
            };
            let task = steps::spawn(ports.task.as_mut(), PRIORITY, Box::new(make));
            file.state = State::Making(task);
        }
    }

    /// Shows one place as it is at a moment.
    fn show(
        &mut self,
        ports: &mut ClientPorts,
        inbox: &mut TileInbox,
        dressed: &mut Dressed,
        (landmark, lost): (&PlacedLandmark, &BTreeSet<u32>),
        moment: &Moment,
    ) -> Result<(), RenderError> {
        if dressed.skins.is_empty() || dressed.is_over {
            return Ok(());
        }
        for skin in &mut dressed.skins {
            let Some(loaded) = loaded(&self.files, skin.file).filter(|_| skin.drawn.is_none())
            else {
                continue;
            };
            self.vertices += loaded.ready.vertices();
            if self.vertices > MOST_VERTICES {
                self.vertices -= loaded.ready.vertices();
                let name = &landmark.name;
                let text = format!("{name} is not all shown: mods show too much already");
                (ports.telemetry).log(Severity::Warning, "earth_viewer", &text);
                dressed.is_over = true;
                break;
            }
            let meshes = loaded.meshes.iter().map(|mesh| Some((*mesh, None)));
            let drawn = put_up(ports.render.as_mut(), landmark, skin, loaded, meshes)?;
            skin.drawn = Some(drawn);
            // It is to be shown, and to lose what the others have lost.
            dressed.shown = None;
            dressed.lost.clear();
        }
        self.break_off(ports, inbox, dressed, (landmark, lost))?;

        let away_m = landmark.foot.to_ecef().distance(moment.eye);
        let reach_m = dressed.skins.iter().filter_map(|skin| {
            let ready = &loaded(&self.files, skin.file)?.ready;
            let scale = skin.worn.scale;
            let largest = scale.x.max(scale.y).max(scale.z);
            Some(skin.worn.at.length() + ready.reach_m() * largest)
        });
        let reach_m = f64::from(reach_m.fold(0.0, f32::max));
        let slack = if dressed.shown.is_some() { SLACK } else { 1.0 };
        let within_m = (reach_m * SHOWN_WITHIN_REACHES).max(SHOWN_LEAST_M) * slack;
        let is_lit = moment.powered && moment.sun_rad < LIT_BELOW_RAD;
        let shown = (away_m < within_m).then_some(is_lit);
        if shown != dressed.shown {
            for part in dressed.skins.iter().flat_map(|it| &it.drawn).flatten() {
                part.show(ports.render.as_mut(), shown)?;
            }
            dressed.shown = shown;
        }
        Ok(())
    }

    /// Leaves out of what is drawn at a place what has been broken off it.
    fn break_off(
        &self,
        ports: &mut ClientPorts,
        inbox: &mut TileInbox,
        dressed: &mut Dressed,
        (landmark, lost): (&PlacedLandmark, &BTreeSet<u32>),
    ) -> Result<(), RenderError> {
        if let Some((task, _)) = dressed.breaking {
            let Some(((), output)) = inbox.take_job(|id| (id == task).then_some(())) else {
                return Ok(());
            };
            let gone = dressed.breaking.take().map(|it| it.1).unwrap_or_default();
            dressed.lost = gone;
            // One for each skin, in their order, that was drawn then.
            let made = steps::outcome::<Vec<Option<Vec<MeshData>>>>(output).unwrap_or_default();
            let render = ports.render.as_mut();
            for (skin, meshes) in dressed.skins.iter_mut().zip(made) {
                let Some((loaded, meshes)) = loaded(&self.files, skin.file).zip(meshes) else {
                    continue;
                };
                take_down(render, skin.drawn.take())?;
                let mut own = Vec::with_capacity(meshes.len());
                for (mesh, whole) in meshes.into_iter().zip(&loaded.ready.parts) {
                    let is_whole = mesh.indices.len() == whole.mesh.indices.len();
                    own.push(match loaded.meshes.get(own.len()) {
                        _ if mesh.indices.is_empty() => None,
                        Some(shared) if is_whole => Some((*shared, None)),
                        _ => {
                            let mesh = render.create_mesh(mesh)?;
                            Some((mesh, Some(mesh)))
                        }
                    });
                }
                skin.drawn = Some(put_up(render, landmark, skin, loaded, own.into_iter())?);
            }
            dressed.shown = None;
        }
        if dressed.lost == *lost || dressed.skins.iter().all(|skin| skin.drawn.is_none()) {
            return Ok(());
        }
        let skins: Vec<Option<(Arc<Ready>, Worn)>> = (dressed.skins.iter())
            .map(|skin| {
                let loaded = loaded(&self.files, skin.file).filter(|_| skin.drawn.is_some())?;
                Some((Arc::clone(&loaded.ready), skin.worn))
            })
            .collect();
        let (pieces, gone) = (landmark.model.pieces(), lost.clone());
        let make = move || {
            let left = |(ready, worn): (Arc<Ready>, Worn)| left_of(&ready, worn, &pieces, &gone);
            let made: Vec<Option<Vec<MeshData>>> =
                skins.into_iter().map(|skin| skin.map(left)).collect();
            Step::Done(made)
        };
        let task = steps::spawn(ports.task.as_mut(), PRIORITY, Box::new(make));
        dressed.breaking = Some((task, lost.clone()));
        Ok(())
    }
}

/// A file, once the renderer has it.
fn loaded(files: &[File], file: usize) -> Option<&Loaded> {
    match &files.get(file)?.state {
        State::Loaded(loaded) => Some(loaded),
        _ => None,
    }
}

impl Dressed {
    /// Whether all it shows is drawn, so that the solids under it need not
    /// be.
    fn is_whole(&self) -> bool {
        !self.is_over
            && !self.skins.is_empty()
            && self.skins.iter().all(|skin| skin.drawn.is_some())
    }
}

impl Part {
    fn show(&self, render: &mut dyn RenderPort, shown: Option<bool>) -> Result<(), RenderError> {
        let is_night = shown == Some(true) && self.night.is_some();
        render.set_instance_visible(self.day, shown.is_some() && !is_night)?;
        if let Some(night) = self.night {
            render.set_instance_visible(night, is_night)?;
        }
        Ok(())
    }
}

/// Gives a file to the renderer.
fn load(render: &mut dyn RenderPort, ready: Ready, is_lit: bool) -> Result<Loaded, RenderError> {
    let mut loaded = Loaded {
        ready: Arc::new(Ready::default()),
        meshes: Vec::new(),
        looks: Vec::new(),
        textures: Vec::new(),
        materials: Vec::new(),
    };
    let done = fill(render, &mut loaded, &ready, is_lit);
    if let Err(error) = done {
        // The first thing that went wrong is the one to tell of.
        let _ = unload(render, loaded);
        return Err(error);
    }
    // The pixels are with the renderer now.
    loaded.ready = Arc::new(Ready {
        textures: Vec::new(),
        ..ready
    });
    Ok(loaded)
}

fn fill(
    render: &mut dyn RenderPort,
    loaded: &mut Loaded,
    ready: &Ready,
    is_lit: bool,
) -> Result<(), RenderError> {
    for texture in &ready.textures {
        loaded
            .textures
            .push(render.create_texture(texture.clone())?);
    }
    let mut made: BTreeMap<usize, Look> = BTreeMap::new();
    for part in &ready.parts {
        loaded.meshes.push(render.create_mesh(part.mesh.clone())?);
        if let Some(look) = made.get(&part.material) {
            loaded.looks.push(*look);
            continue;
        }
        let from = ready.materials.get(part.material).cloned();
        let from = from.unwrap_or_default();
        let texture = |at: Option<usize>| at.and_then(|at| loaded.textures.get(at).copied());
        let night = MaterialDesc {
            base_color_texture: texture(from.base_color_texture),
            roughness_texture: texture(from.roughness_texture),
            emissive_texture: texture(from.emissive_texture),
            ..from.desc
        };
        let night = if is_lit {
            MaterialDesc {
                emissive: PICTURE_GLOW,
                emissive_texture: night.base_color_texture,
                ..night
            }
        } else {
            night
        };
        let day = render.create_material(MaterialDesc {
            emissive: [0.0; 3],
            emissive_texture: None,
            ..night.clone()
        })?;
        loaded.materials.push(day);
        let night = if night.emissive.iter().any(|light| *light > 0.0) {
            let night = render.create_material(night)?;
            loaded.materials.push(night);
            Some(night)
        } else {
            None
        };
        let look = Look { day, night };
        made.insert(part.material, look);
        loaded.looks.push(look);
    }
    Ok(())
}

fn unload(render: &mut dyn RenderPort, loaded: Loaded) -> Result<(), RenderError> {
    for mesh in loaded.meshes {
        render.destroy_mesh(mesh)?;
    }
    for material in loaded.materials {
        render.destroy_material(material)?;
    }
    for texture in loaded.textures {
        render.destroy_texture(texture)?;
    }
    Ok(())
}

/// Puts a file up at a place, hidden: for each of its parts a mesh, and again
/// if it is that place's own, or nothing.
fn put_up(
    render: &mut dyn RenderPort,
    landmark: &PlacedLandmark,
    skin: &Skin,
    loaded: &Loaded,
    meshes: impl Iterator<Item = Option<(MeshHandle, Option<MeshHandle>)>>,
) -> Result<Vec<Part>, RenderError> {
    let Worn {
        at,
        rotation,
        scale,
    } = skin.worn;
    let here: Transform = landmark.place(at, rotation).with_scale(scale);
    let mut parts = Vec::new();
    for (mesh, look) in meshes.zip(&loaded.looks) {
        let Some((mesh, own)) = mesh else { continue };
        let mut put = |material| {
            render.spawn_instance(InstanceDesc {
                visible: false,
                ..InstanceDesc::new(mesh, material, here)
            })
        };
        let day = put(look.day)?;
        // A picture may be lit at one place and not at another.
        let is_night = skin.is_lit || !loaded.ready.is_picture;
        let night = look.night.filter(|_| is_night).map(put).transpose()?;
        parts.push(Part { day, night, own });
    }
    Ok(parts)
}

fn take_down(render: &mut dyn RenderPort, drawn: Option<Vec<Part>>) -> Result<(), RenderError> {
    for part in drawn.into_iter().flatten() {
        render.despawn_instance(part.day)?;
        if let Some(night) = part.night {
            render.despawn_instance(night)?;
        }
        if let Some(own) = part.own {
            render.destroy_mesh(own)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::FilesHere;
    use crate::landmarks::Kept;
    use ow_destruction::{Condition, DamageBook};
    use ow_mods::{FileDigest, Things, Version};
    use ow_port_models::{
        ModelData, ModelError, ModelLimits, ModelMaterial, ModelNode, ModelPort, ModelPrimitive,
    };
    use ow_session::{FILE_PART_BYTES, FileShown, ModShown};

    /// Reads a file as two flat triangles, one a metre and one three metres
    /// up, the higher of which gives off light. One that ends in 0 it refuses.
    struct TwoTriangles;

    impl ModelPort for TwoTriangles {
        fn supported_extensions(&self) -> Vec<String> {
            Vec::new()
        }

        fn decode(&self, bytes: &[u8], _: ModelLimits) -> Result<ModelData, ModelError> {
            if bytes.last() == Some(&0) {
                return Err(ModelError::Malformed("so it is".to_owned()));
            }
            let triangle = |up: f32| ModelPrimitive {
                mesh: MeshData {
                    positions: vec![[0.0, up, 0.0], [1.0, up, 0.0], [0.0, up, 1.0]],
                    indices: vec![0, 1, 2],
                    ..MeshData::default()
                },
                material: (up > 2.0).then_some(0),
                bones: None,
            };
            Ok(ModelData {
                nodes: vec![ModelNode {
                    primitives: vec![triangle(1.0), triangle(3.0)],
                    ..ModelNode::default()
                }],
                materials: vec![ModelMaterial {
                    desc: MaterialDesc {
                        emissive: [1.0; 3],
                        ..MaterialDesc::default()
                    },
                    ..ModelMaterial::default()
                }],
                ..ModelData::default()
            })
        }
    }

    const TEXT: &str = "file good.glb\nfile bad.glb\nmodel post\nmade-of wood\n\
                        solid box 0 1 0 1 1 1\nsolid box 0 3 0 1 1 1\n\
                        mesh good.glb 0 0 0 1\nend model\n\
                        model worse\nsolid box 0 1 0 1 1 1\nmesh good.glb 0 0 0 1\n\
                        mesh bad.glb 0 0 0 1\nend model\n\
                        place a post 34.0001 -118.5 0\nplace b worse 34.0002 -118.5 0\n";

    fn here(count: u64) -> ModsHere {
        let files: [&[u8]; 2] = [b"glTF1", b"glTF\0"];
        let mods = vec![ModShown {
            id: "a".to_owned(),
            title: "A".to_owned(),
            version: Version(1, 0, 0),
            things_text: TEXT.to_owned(),
            things: Things::parse(TEXT).unwrap(),
            files: (files.iter())
                .map(|bytes| FileShown {
                    bytes: bytes.len() as u32,
                    digest: FileDigest::of(bytes),
                })
                .collect(),
        }];
        let mut here = ModsHere {
            count,
            feet: [(0, 4.0), (1, 4.0)].into(),
            files: FilesHere::default(),
            mods,
            ..ModsHere::default()
        };
        here.files.turn_to(&here.mods);
        for (number, bytes) in (0..).zip(files) {
            assert!(bytes.len() < FILE_PART_BYTES);
            assert_eq!(here.files.asks(0.0).len(), 1);
            here.files.take(number, 0, bytes).unwrap();
        }
        here
    }

    struct Scene {
        ports: ClientPorts,
        inbox: TileInbox,
        landmarks: LandmarkLayer,
        skins: SkinLayer,
        moment: Moment,
    }

    impl Scene {
        fn new() -> Self {
            let mut ports = ClientPorts::null();
            ports.models = Arc::new(TwoTriangles);
            let foot = ow_geo::Geodetic::from_degrees(34.0001, -118.5, 10.0);
            Self {
                ports,
                inbox: TileInbox::new(),
                landmarks: LandmarkLayer::new(Vec::new()),
                skins: SkinLayer::default(),
                moment: Moment {
                    eye: foot.to_ecef(),
                    seconds: 0.0,
                    sun_rad: 1.0,
                    powered: true,
                },
            }
        }

        fn frames(&mut self, here: &ModsHere, many: usize) {
            for _ in 0..many {
                self.inbox.collect(&mut self.ports, 0.02);
                let ports = &mut self.ports;
                self.landmarks.take_mods(ports, here);
                let (inbox, landmarks) = (&mut self.inbox, &mut self.landmarks);
                (self.skins).update(ports, inbox, here, landmarks, &self.moment);
                self.landmarks.update(ports, &self.moment);
            }
        }

        fn instances(&self) -> usize {
            self.ports.render.stats().instances
        }

        /// Which parts of a place are drawn, by day and by night.
        fn parts(&self, place: usize) -> Vec<(bool, bool)> {
            let skins = self.skins.places[place].skins.iter();
            let parts = skins.flat_map(|skin| skin.drawn.iter().flatten());
            parts
                .map(|it| (it.night.is_some(), it.own.is_some()))
                .collect()
        }
    }

    #[test]
    fn files_are_drawn_in_place_of_what_is_under_them_and_go_with_their_world() {
        let mut scene = Scene::new();
        let here = here(1);
        scene.frames(&here, 12);
        assert_eq!(scene.skins.count(), (1, 1));
        // The one that gives off light is there for the day and the night.
        assert_eq!(scene.parts(0), [(true, false), (false, false)]);
        assert_eq!(scene.skins.places[0].shown, Some(false));
        let whole: Vec<bool> = scene.skins.places.iter().map(Dressed::is_whole).collect();
        assert_eq!(whole, [true, false]);
        scene.moment.sun_rad = -0.5;
        scene.frames(&here, 1);
        assert_eq!(scene.skins.places[0].shown, Some(true));
        // From far off nothing of it is seen.
        scene.moment.eye = ow_geo::Geodetic::from_degrees(34.1, -118.5, 10.0).to_ecef();
        scene.frames(&here, 1);
        assert_eq!(scene.skins.places[0].shown, None);

        let gone = ModsHere {
            count: 2,
            ..ModsHere::default()
        };
        scene.frames(&gone, 2);
        assert_eq!((scene.instances(), scene.skins.count()), (0, (0, 0)));
    }

    #[test]
    fn what_is_broken_off_is_no_longer_shown() {
        let mut scene = Scene::new();
        let here = here(1);
        scene.frames(&here, 12);
        let placed: Vec<PlacedLandmark> = scene.landmarks.placed().cloned().collect();
        let (tile, key) = Kept::of(&placed)[0].record(1).unwrap();
        let mut damage = DamageBook::new();
        let mut condition = Condition::AS_BUILT;
        condition.hit(1.0);
        damage.set(tile, key, condition);
        scene.landmarks.show_damage((&damage, 1));
        scene.frames(&here, 4);
        // Only the lower of the two is left.
        assert_eq!(scene.parts(0), [(false, false)]);
    }
}
