//! Turning snapshots into a drawn scene.

mod boarding;

use self::boarding::Boarding;
use crate::beasts::{self, BeastPart, Motion};
use crate::bike_mesh::{MOTORCYCLE_FROM_M, SCOOTER_BELOW_M, SKATEBOARD_BELOW_M, SKATES_BELOW_M};
use crate::body::{Body, Fineness, Looks, Mount, People, Stuff};
use crate::breaker_mesh::breaker_mesh;
use crate::car_loads::{self, Carried, Met};
use crate::car_mesh::{self, DRIVER_M, driver_in, is_rubber};
use crate::carried::{placed_on, torch_light};
use crate::gait::{GroundAsked, GroundFound};
use crate::heavy_helicopter_mesh::heavy_rotor_mesh;
use crate::helicopter_mesh::{hub, rotor_mesh};
use crate::horse_mesh::{HorsePart, horse_parts, horse_posed};
use crate::machine_mesh::{self, machine_of, standing_part};
use crate::primitives::figure_mesh_of;
use crate::rigging_mesh::{self, Out, RigPart, rig_parts};
use crate::sail_mesh::{mast_foot, rig_mesh};
use crate::seats::sits_on;
use crate::wind_board_mesh::{board_mast_foot, board_rig_mesh, board_rig_turned};
use crate::{
    club_mesh, cuboid_mesh, detector_mesh, plane_mesh, racket_mesh, spade_mesh, sphere_mesh,
};
use ow_built::Escalator;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, Quat, Transform, Vec3};
use ow_port_render::{
    Finish, InstanceDesc, InstanceHandle, LightHandle, MaterialDesc, MaterialHandle, MeshData,
    MeshHandle, RenderError, RenderPort,
};
use ow_props::{Broken, MachinePart, Prop, Solid};
use ow_session::{
    Appearance, CarriedAt, Dents, NetId, PrimitiveShape, ReplicatedEntity, Rigged, Snapshot,
    StandIn,
};
use ow_vehicles::{CarKind, Held, boom_rad};
use std::collections::{BTreeMap, HashMap};

/// The number of divisions around a primitive sphere.
const SPHERE_SEGMENTS: u32 = 32;
/// The colour of the box drawn in place of a model that is not loaded.
const PLACEHOLDER_COLOR: [f32; 4] = [0.8, 0.2, 0.8, 1.0];
/// The most torches lit at once: each is a light the renderer pays for.
const TORCHES_AT_MOST: usize = 6;
/// How many steps there are of each channel of a breaking wave's colour, so
/// that one that whitens as it runs in needs few meshes.
const WATER_STEPS: f32 = 40.0;
/// Umbrellas go up when it rains harder than the second of these, and down when it rains
/// less than the first, in millimetres an hour.
const UMBRELLAS_MM_H: (f64, f64) = (0.1, 0.3);
/// Whoever has gone this far is out for a walk, in metres.
const WALKED_M: f64 = 1.5;
/// How far a helicopter's rotor turns in one tick, in radians: about 400
/// turns a minute at 60 ticks a second.
const ROTOR_TURN_RAD: f64 = 0.7;
/// The same for a heavy one, about 250 turns a minute.
const HEAVY_ROTOR_TURN_RAD: f64 = 0.44;

/// From how far off the windows of a car are dark, in metres, and how much nearer it comes
/// before it can be looked into again.
const LOOKED_INTO_M: f64 = 45.0;
const LOOKED_INTO_BEFORE: f64 = 0.9;
/// How far a car goes before somebody is seen in it, in metres, and how long they stay there
/// once it stands, in seconds.
const GOES_M: f64 = 0.6;
const SITS_ON_S: f64 = 90.0;
/// How many people there are to be seen at the wheel, what they wear, and how high the top of
/// the head of somebody who sits is over their feet, as a share of how tall they are.
const DRIVERS: u64 = 12;
const DRIVER_SHIRTS: [[f32; 4]; 6] = [
    [0.55, 0.56, 0.58, 1.0],
    [0.09, 0.13, 0.24, 1.0],
    [0.32, 0.07, 0.06, 1.0],
    [0.12, 0.24, 0.17, 1.0],
    [0.5, 0.4, 0.24, 1.0],
    [0.07, 0.07, 0.08, 1.0],
];
const SITS_TALL: f32 = 0.8;
/// What the windows of a car that can be looked into are made of: their tint, and as the last
/// how much of what is behind them they hide where they are looked through straight.
const PANES_MATERIAL: [f32; 4] = [1.0, 1.0, 1.0, 0.42];

struct Drawn {
    instance: InstanceHandle,
    /// What its mesh is of.
    shape: Shape,
    appearance: Appearance,
    /// Whether it is a person under an umbrella.
    is_under_umbrella: bool,
    /// Which of its parts is a door that somebody gets in or out through just now.
    door: Option<usize>,
    /// The light it gives, if it is a torch.
    light: Option<LightHandle>,
    /// The parts of it that move by themselves, and where the renderer was last told
    /// they are: the rotor of a helicopter, the sail of a dinghy or the legs of a horse.
    parts: Vec<(InstanceHandle, Transform)>,
    /// What it carries, where that was last drawn, and what it is, if it is a vehicle.
    load: Option<(InstanceHandle, Transform, Carried)>,
    /// How an animal other than a horse holds itself.
    motion: Motion,
    /// How far out the flaps and the wheels of an aeroplane are, if it is one.
    out: Option<Out>,
    /// How the joints of a machine are drawn, if it is one.
    joints: Option<machine_mesh::Drawn>,
    /// Where the renderer was last told it is.
    transform: Transform,
    /// Where it was when it had last gone some way, and for how long it has stood since, in
    /// seconds, if it went at all.
    went: (DVec3, Option<f64>),
}

/// What a mesh is of: a unit solid stretched to size, or a figure built at
/// its real size and coloured per vertex.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Shape {
    Solid(PrimitiveShape),
    /// A model of the library, by the bits of its colour.
    Prop(Prop, [u32; 4]),
    /// A piece that broke off something, by what tells its shape and the bits of its colour.
    Broken(Broken, [u8; 4], [u32; 4]),
    Figure {
        kind: StandIn,
        /// The bits of the size, colour and ground drop, so equal figures
        /// share one mesh.
        key: [u32; 8],
        /// The looks of a person. Nothing else has any.
        looks: Option<Looks>,
        /// How fine a person is drawn. Everything else is drawn whole.
        fineness: Fineness,
        /// How knocked in a car is.
        dents: Dents,
    },
    /// A breaking wave, stretched to size, by the colour of its water in
    /// steps of [`WATER_STEPS`]: it changes as the wave runs in.
    Breaker([u8; 3]),
    /// The rotor of a helicopter, by the bits of its width.
    Rotor(u32),
    /// The same of a heavy one.
    HeavyRotor(u32),
    /// A flap or a leg of an aeroplane, by the bits of its colour and of how far the ground is
    /// below its balance point.
    Rigging(RigPart, [u32; 4], u32),
    /// The mast and the sail of a dinghy, by the bits of its length.
    Rig(u32),
    /// The mast and the sail of a windsurfing board, by the bits of its colour, and whether
    /// the wind goes to the left.
    BoardRig([u32; 4], bool),
    /// A part of a machine, by the bits of its colour.
    Machine(MachinePart, [u32; 4]),
    /// The pieces on a chessboard, and the squares of the last move.
    Chessmen([u8; 32], [u8; 2]),
    /// What a screen shows, by its cells and the bits of its size.
    Screen([u8; ow_session::SCREEN_BYTES], [u32; 2]),
    /// A part of a horse, by the bits of the colour of its coat.
    Horse(HorsePart, [u32; 4]),
    /// A part of another animal, by the bits of its colour.
    Beast(BeastPart, [u32; 4]),
    /// The windows of a car that can be looked into, by what tells its figure.
    Panes {
        kind: StandIn,
        key: [u32; 8],
        dents: Dents,
    },
    /// A door of a car, by what tells its figure and which part of it that is.
    Door {
        key: [u32; 8],
        dents: Dents,
        part: usize,
    },
}

impl Shape {
    /// How fine it is drawn.
    fn fineness(&self) -> Fineness {
        match self {
            Self::Figure { fineness, .. } => *fineness,
            _ => Fineness::Whole,
        }
    }

    /// Whether it is of a person, who hardly looks like another, or of a broken piece, in the
    /// colour of any wall there is, or of a screen, whose picture changes: many come, and all go.
    fn is_worn(&self) -> bool {
        matches!(
            self,
            Self::Figure { looks: Some(_), .. } | Self::Broken(..) | Self::Screen(..)
        )
    }
}

/// The colour of the material figures share; their own colours are per vertex.
const FIGURE_MATERIAL: [f32; 4] = [1.0, 1.0, 1.0, 1.0];
/// The colour that stands for the material of what is painted and polished. It is as white
/// as the other, and tells the two apart.
const POLISHED_MATERIAL: [f32; 4] = [0.999, 1.0, 1.0, 1.0];
/// The colour that stands for the material of what gives light of its own colour. It is as
/// white as the others.
const SCREEN_MATERIAL: [f32; 4] = [0.998, 1.0, 1.0, 1.0];
/// How light a ghost is, how much of its own colours it keeps beside that, what they are
/// then multiplied by, and how much of what is behind it it hides.
const GHOST_COLOR: f32 = 0.85;
const GHOST_KEEPS: f32 = 0.35;
const GHOST_TINT: [f32; 3] = [0.55, 0.85, 1.0];
const GHOST_HIDES: f32 = 0.6;
/// What a ghost gives off by itself, so that it is seen at dusk.
const GHOST_GLOW: [f32; 3] = [0.05, 0.12, 0.2];
/// How rough polished paint and glass are, 0 for a mirror to 1.
const POLISHED_ROUGHNESS: f32 = 0.22;

/// Whether a figure is painted and polished, as vehicles are.
fn is_polished(kind: StandIn) -> bool {
    matches!(
        kind,
        StandIn::Car
            | StandIn::CarPart
            | StandIn::Bus
            | StandIn::GarbageTruck
            | StandIn::GarbageTruckReaching
            | StandIn::GarbageTruckTipping
            | StandIn::Sweeper
            | StandIn::MailTruck
            | StandIn::IceCreamTruck
            | StandIn::IceCreamTruckSelling
            | StandIn::FoodTruck
            | StandIn::Tram
            | StandIn::Locomotive
            | StandIn::PassengerCar
            | StandIn::CabCar
            | StandIn::FreightLocomotive
            | StandIn::Ambulance
            | StandIn::AmbulanceHurrying
            | StandIn::AmbulanceThere
            | StandIn::PoliceCar
            | StandIn::PoliceCarHurrying
            | StandIn::PoliceCarThere
            | StandIn::FireEngine
            | StandIn::FireEngineHurrying
            | StandIn::FireEngineThere
            | StandIn::Plane
            | StandIn::TroubledPlane
            | StandIn::Seaplane
            | StandIn::Helicopter
            | StandIn::HelicopterRunning
            | StandIn::HeavyHelicopter
            | StandIn::HeavyHelicopterRunning
            | StandIn::Jet
            | StandIn::Boat
            | StandIn::JetSki
            | StandIn::Paddleboard
            | StandIn::Kayak
            | StandIn::WindBoard
            | StandIn::WindBoardSailed
            | StandIn::Bike
            | StandIn::Submersible
    )
}

/// Whether something of a kind and a size is a car that can be looked into from close by.
fn can_be_looked_into(kind: StandIn, size: Vec3) -> bool {
    matches!(
        kind,
        StandIn::Car | StandIn::PoliceCar | StandIn::PoliceCarHurrying | StandIn::PoliceCarThere
    ) && car_mesh::has_cabin(CarKind::of_size(size))
        || car_mesh::has_cab(kind, size)
}

/// Has tyres, seals and bumpers have no coat over them, as a [`Finish::Lacquer`] reads it.
fn leave_unpainted(mesh: &mut MeshData) {
    for color in &mut mesh.colors {
        if is_rubber(*color) {
            color[3] = 0.0;
        }
    }
}

/// From how near it is seen that the feet of an animal are on the ground there, in metres.
const HOOVES_NEAR_M: f64 = 40.0;

impl Drawn {
    /// Sees whether it goes or stands, `since_s` seconds later.
    fn goes_on(&mut self, to: &Transform, since_s: f64) {
        let (at, stood_s) = &mut self.went;
        if at.distance(to.translation) > GOES_M {
            (*at, *stood_s) = (to.translation, Some(0.0));
        } else if let Some(stood_s) = stood_s {
            *stood_s += since_s;
        }
    }

    /// Whether somebody is seen to drive it, if it is a car: it went not long ago.
    fn is_driven(&self) -> bool {
        self.went.1.is_some_and(|stood_s| stood_s < SITS_ON_S)
    }

    /// Whether it is an animal that goes on four legs.
    fn has_four_feet(&self) -> bool {
        let Appearance::Figure { kind, size, .. } = self.appearance else {
            return false;
        };
        kind == StandIn::Horse || beasts::is_four_legged(kind, size)
    }

    /// Has it step on to where it is `since_s` seconds later, if it goes on legs.
    fn strides_on(&mut self, to: &Transform, since_s: f64, eye: Option<DVec3>) {
        if let Appearance::Figure {
            kind, size, color, ..
        } = self.appearance
            && (beasts::is_beast(kind) || kind == StandIn::Horse)
        {
            let animal = (kind, size, color);
            self.motion.go(animal, (&self.transform, to), since_s, eye);
        }
    }
}

/// Keeps the renderer's scene in step with the latest snapshot: one instance
/// per replicated entity, created, moved and removed as the snapshot changes.
#[derive(Default)]
pub struct Presenter {
    drawn: BTreeMap<NetId, Drawn>,
    meshes: HashMap<Shape, MeshHandle>,
    /// How many people in one piece are drawn with each mesh of one. Those that nobody is drawn
    /// with go.
    worn: HashMap<Shape, usize>,
    materials: HashMap<MaterialKey, MaterialHandle>,
    /// Where the wind comes from, in radians clockwise from north.
    wind_from_rad: f64,
    /// The people near enough to be drawn limb by limb.
    people: People,
    umbrellas: Umbrellas,
    boarding: Boarding,
    /// How long it is since the scene was drawn before, in seconds.
    since_s: f64,
    /// Where the scene is looked at from.
    eye: Option<DVec3>,
    /// Whether all it draws is pale and can be seen through.
    is_ghostly: bool,
    /// Whether nothing shows what it is of from close by, which takes time to draw.
    is_plain: bool,
    /// Whether the scene is looked at from within what the player is in.
    is_within: bool,
    /// The vehicles that were met, and which of them may carry something.
    met: Met,
}

/// Who has an umbrella up.
#[derive(Default)]
struct Umbrellas {
    is_raining: bool,
    /// Who the player is, who has none up.
    own: Option<NetId>,
    /// Where each person was first seen since it began to rain, and whether they have
    /// walked since. Whoever stands still may stand under a roof.
    seen: BTreeMap<NetId, (DVec3, bool)>,
}

impl Umbrellas {
    /// Whether someone who is in a snapshot, and holds something or does not, has one up.
    fn over(&mut self, entity: &ReplicatedEntity, holds: bool) -> bool {
        let walks = matches!(
            entity.appearance,
            Appearance::Figure {
                kind: StandIn::Person,
                ..
            }
        );
        if !walks || !self.is_raining || self.own == Some(entity.id) {
            return false;
        }
        let at = entity.transform.translation;
        let (from, walked) = self.seen.entry(entity.id).or_insert((at, false));
        *walked |= from.distance(at) > WALKED_M;
        *walked && !holds && Looks::of(entity.id.0).has_umbrella()
    }
}

impl Presenter {
    /// A presenter that has drawn nothing yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// A presenter of ghosts: whatever it draws is pale, can be seen through and casts no
    /// shadow.
    pub(crate) fn of_ghosts() -> Self {
        Self {
            people: People::of_ghosts(),
            is_ghostly: true,
            ..Self::default()
        }
    }

    /// Has everything be drawn of its colour alone: cloth, skin and paint look alike.
    pub(crate) fn draw_plainly(&mut self) {
        self.is_plain = true;
    }

    /// Says whether the scene is looked at from within what the player is in.
    pub(crate) fn look_from_within(&mut self, is_within: bool) {
        self.is_within = is_within;
    }

    /// Says where the wind comes from, in radians clockwise from north, for
    /// the sails to be set by.
    pub fn blow_from(&mut self, wind_from_rad: f64) {
        self.wind_from_rad = wind_from_rad;
    }

    /// Says how hard it rains, in millimetres an hour, and who the player is, for the
    /// umbrellas of everybody else.
    pub fn rain_on(&mut self, rain_mm_h: f64, own: Option<NetId>) {
        let (down, up) = UMBRELLAS_MM_H;
        let umbrellas = &mut self.umbrellas;
        umbrellas.own = own;
        umbrellas.is_raining = rain_mm_h > if umbrellas.is_raining { down } else { up };
        if !umbrellas.is_raining {
            umbrellas.seen.clear();
        }
    }

    /// Says where the scene is looked at from, and how many seconds after
    /// the last time that is. The people near there are drawn limb by limb, and walk as
    /// time goes on. Without a place everybody is drawn as from afar.
    pub fn look_from(&mut self, eye: Option<DVec3>, dt_seconds: f64) {
        self.people.look(eye, dt_seconds);
        self.eye = eye;
        self.since_s = dt_seconds;
    }

    /// Says which escalators there are, and how each carries whoever stands on it, in
    /// metres per second.
    pub(crate) fn carry_on(&mut self, escalators: Vec<(Escalator, DVec3)>) {
        self.people.carry_on(escalators);
    }

    /// The places where the ground has to be known for the feet that are drawn.
    pub(crate) fn asks_ground(&self) -> Vec<GroundAsked> {
        let mut all = Vec::new();
        self.people.asks_ground(&mut all);
        let Some(eye) = self.eye else {
            return all;
        };
        for (id, drawn) in &self.drawn {
            if drawn.has_four_feet() && drawn.transform.translation.distance(eye) < HOOVES_NEAR_M {
                drawn.motion.paces.feet.asks(*id, 0.0, &mut all);
            }
        }
        all
    }

    /// Takes in what the ground is like there.
    pub(crate) fn found_ground(&mut self, all: &[GroundFound]) {
        for found in all {
            match self.drawn.get_mut(&found.asked.id) {
                Some(drawn) => drawn.motion.paces.feet.found(found),
                None => self.people.found_ground(found),
            }
        }
    }

    /// The characters of mods that somebody looks like and that are to be made ready, by number.
    pub(crate) fn take_wanted_characters(&mut self) -> std::collections::BTreeSet<u8> {
        self.people.take_wanted()
    }

    /// Takes in a character of a number that was wanted, or that it cannot be shown.
    pub(crate) fn take_character(
        &mut self,
        number: u8,
        figure: Option<crate::body::Figure>,
        render: &mut dyn RenderPort,
    ) -> Result<(), RenderError> {
        self.people.take_character(number, figure, render)
    }

    /// Forgets all characters, for the mods are others.
    pub(crate) fn forget_characters(
        &mut self,
        render: &mut dyn RenderPort,
    ) -> Result<(), RenderError> {
        self.people.forget_characters(render)
    }

    /// The number of entities currently drawn.
    pub fn drawn_count(&self) -> usize {
        self.drawn.len() + self.people.count()
    }

    fn mesh(
        &mut self,
        shape: Shape,
        appearance: &Appearance,
        render: &mut dyn RenderPort,
    ) -> Result<MeshHandle, RenderError> {
        if let Some(handle) = self.meshes.get(&shape) {
            return Ok(*handle);
        }
        let data = match (shape, appearance) {
            (
                Shape::Figure {
                    kind,
                    looks,
                    fineness,
                    dents,
                    ..
                },
                Appearance::Figure {
                    size,
                    color,
                    ground_drop,
                    ..
                },
            ) => {
                let looks = looks.unwrap_or(Looks::of(0));
                let of = (looks, fineness);
                let mut mesh = figure_mesh_of(kind, *size, *color, *ground_drop, of, dents);
                if fineness == Fineness::Whole && can_be_looked_into(kind, *size) {
                    // They are drawn apart.
                    car_mesh::take_panes(&mut mesh);
                }
                if self.is_ghostly {
                    // Its alpha is how much of it is seen, and says nothing of a coat.
                    for color in &mut mesh.colors {
                        color[3] = 1.0;
                    }
                } else if is_polished(kind) && !is_rubber(*color) {
                    leave_unpainted(&mut mesh);
                }
                mesh
            }
            (
                Shape::Figure {
                    kind,
                    key,
                    looks,
                    fineness,
                    ..
                },
                _,
            ) => {
                let [w, h, l, red, green, blue, opaque, drop] = key.map(f32::from_bits);
                let (size, color) = (Vec3::new(w, h, l), [red, green, blue, opaque]);
                let of = (looks.unwrap_or(Looks::of(0)), fineness);
                figure_mesh_of(kind, size, color, drop, of, Dents::NONE)
            }
            (Shape::Panes { kind, key, dents }, _) => {
                let [w, h, l, red, green, blue, opaque, drop] = key.map(f32::from_bits);
                let (size, color) = (Vec3::new(w, h, l), [red, green, blue, opaque]);
                // The panes of a car are the same from any distance, those of a bus are not.
                let fineness = if car_mesh::has_cab(kind, size) {
                    Fineness::Whole
                } else {
                    Fineness::Middle
                };
                let of = (Looks::of(0), fineness);
                let mut mesh = figure_mesh_of(kind, size, color, drop, of, dents);
                car_mesh::take_panes(&mut mesh)
            }
            (Shape::Door { key, dents, part }, _) => {
                let [w, h, l, red, green, blue, opaque, drop] = key.map(f32::from_bits);
                let car = (Vec3::new(w, h, l), [red, green, blue, opaque], drop);
                boarding::door_mesh(car, dents, part)
            }
            (Shape::Breaker(steps), _) => {
                let [r, g, b] = steps.map(|step| f32::from(step) / WATER_STEPS);
                breaker_mesh([r, g, b, 1.0])
            }
            (Shape::Rotor(width), _) => rotor_mesh(f32::from_bits(width)),
            (Shape::HeavyRotor(width), _) => heavy_rotor_mesh(f32::from_bits(width)),
            (Shape::Rigging(part, paint, drop), _) => {
                part.mesh(paint.map(f32::from_bits), f32::from_bits(drop))
            }
            (Shape::Chessmen(squares, last), _) => crate::chess_mesh::chessmen_mesh(&squares, last),
            (Shape::Screen(cells, size), _) => {
                crate::screen_mesh::screen_mesh(&cells, size.map(f32::from_bits))
            }
            (Shape::Horse(part, coat), _) => part.mesh(coat.map(f32::from_bits)),
            (Shape::Beast(part, coat), _) => part.mesh(coat.map(f32::from_bits)),
            (Shape::Machine(part, paint), _) => mesh_of(part.solid(paint.map(f32::from_bits))),
            (Shape::Rig(length), _) => rig_mesh(f32::from_bits(length)),
            (Shape::BoardRig(color, is_left), _) => {
                board_rig_mesh(color.map(f32::from_bits), is_left)
            }
            (Shape::Prop(prop, color), _) => {
                mesh_of(prop.solid(color.map(f32::from_bits)).to_unit())
            }
            (Shape::Broken(broken, [_, look, ..], color), appearance) => {
                let size = match appearance {
                    Appearance::Primitive { size, .. } => *size,
                    _ => Vec3::ONE,
                };
                mesh_of(broken.solid(size, look, color.map(f32::from_bits)))
            }
            (Shape::Solid(PrimitiveShape::Sphere), _) => sphere_mesh(SPHERE_SEGMENTS),
            (Shape::Solid(PrimitiveShape::Plane), _) => plane_mesh(),
            (Shape::Solid(PrimitiveShape::Spade), _) => spade_mesh(),
            (Shape::Solid(PrimitiveShape::Racket), _) => racket_mesh(),
            (Shape::Solid(PrimitiveShape::Detector), _) => detector_mesh(),
            (Shape::Solid(PrimitiveShape::Club), _) => club_mesh(),
            (Shape::Solid(PrimitiveShape::IceCream), _) => crate::cone_mesh::ice_cream_mesh(),
            (
                Shape::Solid(
                    PrimitiveShape::Cuboid | PrimitiveShape::Prop(_) | PrimitiveShape::Broken(_),
                ),
                _,
            ) => cuboid_mesh(),
        };
        let handle = render.create_mesh(data)?;
        self.meshes.insert(shape, handle);
        Ok(handle)
    }

    fn material(
        &mut self,
        color: [f32; 4],
        render: &mut dyn RenderPort,
    ) -> Result<MaterialHandle, RenderError> {
        let is_plain = self.is_ghostly || self.is_plain;
        material_of(
            &mut self.materials,
            (self.is_ghostly, is_plain),
            Stuff::plain(color),
            render,
        )
    }

    /// An instance of a mesh.
    fn instance(
        &self,
        mesh: MeshHandle,
        material: MaterialHandle,
        transform: Transform,
    ) -> InstanceDesc {
        InstanceDesc {
            casts_shadows: !self.is_ghostly,
            ..InstanceDesc::new(mesh, material, transform)
        }
    }

    /// What to draw for an appearance: a shape, the scale to draw it at and
    /// its material colour. Models are drawn as a placeholder box until
    /// model loading arrives.
    fn look(
        entity: &ReplicatedEntity,
        umbrella: bool,
        fineness: Fineness,
        snapshot: &Snapshot,
    ) -> Option<(Shape, Vec3, [f32; 4])> {
        match &entity.appearance {
            Appearance::Hidden => None,
            Appearance::Primitive { shape, size, color }
            | Appearance::Carried {
                shape, size, color, ..
            } => Some(match shape {
                PrimitiveShape::Prop(prop) => {
                    let shape = Shape::Prop(*prop, color.map(f32::to_bits));
                    (shape, *size, FIGURE_MATERIAL)
                }
                PrimitiveShape::Broken(broken) => {
                    // No two pieces beside each other look the same.
                    let key = broken.shape_key(*size, (entity.id.0 % 251) as u8);
                    let shape = Shape::Broken(*broken, key, color.map(f32::to_bits));
                    (shape, *size, FIGURE_MATERIAL)
                }
                _ => (Shape::Solid(*shape), *size, *color),
            }),
            Appearance::Figure {
                kind: StandIn::Breaker,
                size,
                color: [r, g, b, _],
                ..
            } => {
                let step = |channel: f32| (channel.clamp(0.0, 1.0) * WATER_STEPS).round() as u8;
                Some((
                    Shape::Breaker([r, g, b].map(|channel| step(*channel))),
                    *size,
                    FIGURE_MATERIAL,
                ))
            }
            Appearance::Figure {
                kind,
                size,
                color,
                ground_drop,
                dents,
            } => {
                let key = [
                    size.x,
                    size.y,
                    size.z,
                    color[0],
                    color[1],
                    color[2],
                    color[3],
                    *ground_drop,
                ]
                .map(f32::to_bits);
                let looks = looks_of(entity, *kind, snapshot);
                Some((
                    Shape::Figure {
                        kind: *kind,
                        key,
                        looks: looks.map(|looks| looks.under_umbrella(umbrella)),
                        fineness: if looks.is_some() || can_be_looked_into(*kind, *size) {
                            fineness
                        } else {
                            Fineness::Whole
                        },
                        // What moves is drawn apart.
                        dents: if rigging_mesh::is_rigged(*kind) {
                            rigging_mesh::without(*kind, *dents)
                        } else {
                            *dents
                        },
                    },
                    Vec3::ONE,
                    if is_polished(*kind) {
                        POLISHED_MATERIAL
                    } else {
                        FIGURE_MATERIAL
                    },
                ))
            }
            Appearance::Chessmen { squares, last } => {
                Some((Shape::Chessmen(*squares, *last), Vec3::ONE, FIGURE_MATERIAL))
            }
            Appearance::Screen { size, cells } => Some((
                Shape::Screen(*cells, size.map(f32::to_bits)),
                Vec3::ONE,
                SCREEN_MATERIAL,
            )),
            Appearance::Machine { kind, color, .. } => Some((
                Shape::Machine(standing_part(*kind), color.map(f32::to_bits)),
                Vec3::ONE,
                POLISHED_MATERIAL,
            )),
            Appearance::Model { .. } => Some((
                Shape::Solid(PrimitiveShape::Cuboid),
                Vec3::ONE,
                PLACEHOLDER_COLOR,
            )),
        }
    }

    /// Where to draw an entity. What someone holds or wears goes where
    /// they are, and nowhere while they are not drawn on their feet.
    fn placed(
        &self,
        entity: &ReplicatedEntity,
        size: Vec3,
        snapshot: &Snapshot,
    ) -> Option<Transform> {
        if let Appearance::Carried { by, at, shape, .. } = &entity.appearance {
            let hangs = matches!(shape, PrimitiveShape::Prop(prop) if prop.hangs());
            let hand_off_m = |id| self.people.hand_off_m(id);
            return placed_on(snapshot, *by, *at, (size, hangs), hand_off_m);
        }
        Some(Transform {
            scale: entity.transform.scale.mul_elements(size),
            ..entity.transform
        })
    }

    /// Lights a torch, moves its light with it, or leaves it dark when
    /// enough are lit already.
    fn shine(
        &mut self,
        id: NetId,
        placed: &Transform,
        render: &mut dyn RenderPort,
    ) -> Result<(), RenderError> {
        let reach_m = match self.drawn.get(&id).map(|drawn| &drawn.appearance) {
            Some(Appearance::Carried { lights_m, .. }) if *lights_m > 0.0 => *lights_m,
            _ => return Ok(()),
        };
        let lit = self.drawn.values().filter(|d| d.light.is_some()).count();
        let Some(drawn) = self.drawn.get_mut(&id) else {
            return Ok(());
        };
        let desc = torch_light(placed, reach_m);
        match drawn.light {
            Some(light) => render.update_light(light, desc)?,
            None if lit < TORCHES_AT_MOST => drawn.light = Some(render.spawn_light(desc)?),
            None => {}
        }
        Ok(())
    }

    /// Where an animal is drawn that is at `placed`: off the ground in a bound, or leaning
    /// into its turn. Everything else is drawn where it is.
    fn posed(drawn: &Drawn, placed: &Transform) -> Transform {
        let Appearance::Figure {
            kind, size, color, ..
        } = drawn.appearance
        else {
            return *placed;
        };
        if kind == StandIn::Horse {
            return on(placed, &horse_posed(size, &drawn.motion));
        }
        if !beasts::is_beast(kind) {
            return *placed;
        }
        on(placed, &beasts::posed(kind, size, color, &drawn.motion))
    }

    /// The parts of a figure that move by themselves, and where on it each is by now: a
    /// rotor by the tick, a sail by the wind, and the legs of an animal by how far it has
    /// gone.
    fn parts_of(
        &self,
        (id, drawn): (NetId, &Drawn),
        placed: &Transform,
        tick: u64,
    ) -> Vec<(Shape, Transform)> {
        if let (Appearance::Machine { kind, color, .. }, Some(joints)) =
            (&drawn.appearance, drawn.joints)
        {
            let paint = color.map(f32::to_bits);
            let parts = joints.parts(*kind).into_iter();
            return parts
                .map(|(part, at)| (Shape::Machine(part, paint), at))
                .collect();
        }
        let Appearance::Figure {
            kind,
            size,
            color,
            ground_drop,
            dents,
        } = &drawn.appearance
        else {
            return Vec::new();
        };
        if let Shape::Figure {
            kind,
            key,
            looks: None,
            fineness: Fineness::Whole,
            dents,
        } = drawn.shape
            && can_be_looked_into(kind, *size)
        {
            let panes = Shape::Panes { kind, key, dents };
            return std::iter::once((panes, Transform::IDENTITY))
                .chain(self.door_of(id, drawn))
                .chain(self.driver_of(id, drawn))
                .collect();
        }
        let turned = |at: Vec3, angle: f64| {
            Transform::from_translation(at.as_dvec3())
                .with_rotation(Quat::from_rotation_y(angle as f32))
        };
        let rotor = Shape::Rotor(size.x.to_bits());
        let coat = color.map(f32::to_bits);
        if *kind == StandIn::Horse {
            let parts = horse_parts(*size, &drawn.motion).into_iter();
            return parts
                .map(|(part, at)| (Shape::Horse(part, coat), at))
                .collect();
        }
        if beasts::is_beast(*kind) {
            let parts = beasts::beast_parts(*kind, *size, *color, &drawn.motion).into_iter();
            return parts
                .map(|(part, at)| (Shape::Beast(part, coat), at))
                .collect();
        }
        if let Some(out) = drawn.out {
            let drop = ground_drop.to_bits();
            return rig_parts(*kind, *size, *dents, out)
                .into_iter()
                .map(|(part, at)| (Shape::Rigging(part, coat, drop), at))
                .collect();
        }
        let turned_rad = (tick as f64 * ROTOR_TURN_RAD).rem_euclid(std::f64::consts::TAU);
        let heavy = Shape::HeavyRotor(size.x.to_bits());
        // It is larger, and its blades go as fast at their tips.
        let heavy_rad = (tick as f64 * HEAVY_ROTOR_TURN_RAD).rem_euclid(std::f64::consts::TAU);
        let part = match kind {
            // Its rotor has come off.
            StandIn::Helicopter
            | StandIn::HelicopterRunning
            | StandIn::HeavyHelicopter
            | StandIn::HeavyHelicopterRunning
                if dents.parts().is_off(ow_vehicles::helicopter_part::ROTOR) =>
            {
                None
            }
            StandIn::Helicopter => Some((rotor, turned(hub(*size, *ground_drop), 0.0))),
            StandIn::HeavyHelicopter => Some((heavy, turned(hub(*size, *ground_drop), 0.0))),
            StandIn::HeavyHelicopterRunning => {
                Some((heavy, turned(hub(*size, *ground_drop), heavy_rad)))
            }
            StandIn::HelicopterRunning => {
                Some((rotor, turned(hub(*size, *ground_drop), turned_rad)))
            }
            StandIn::Dinghy => Some((
                Shape::Rig(size.z.to_bits()),
                turned(mast_foot(*size, *ground_drop), self.boom_of(placed)),
            )),
            StandIn::WindBoardSailed => {
                let out_rad = self.boom_of(placed) as f32;
                let on =
                    Transform::from_translation(board_mast_foot(*size, *ground_drop).as_dvec3());
                Some((
                    Shape::BoardRig(color.map(f32::to_bits), out_rad < 0.0),
                    on.with_rotation(board_rig_turned(out_rad)),
                ))
            }
            _ => None,
        };
        part.into_iter().collect()
    }

    /// The door of a car that is drawn apart from it while somebody gets in or out.
    fn door_of(&self, id: NetId, drawn: &Drawn) -> Option<(Shape, Transform)> {
        let Shape::Figure { key, .. } = drawn.shape else {
            return None;
        };
        let Appearance::Figure { dents, .. } = drawn.appearance else {
            return None;
        };
        let door = Shape::Door {
            key,
            dents,
            part: drawn.door?,
        };
        Some((
            door,
            self.boarding.swing_of(id).unwrap_or(Transform::IDENTITY),
        ))
    }

    /// How fine a car is drawn: whole if it can be looked into.
    fn fineness_of_car(&self, at: DVec3, was: Option<Fineness>) -> Fineness {
        let is_far = was.is_some_and(|was| was != Fineness::Whole);
        let to_m = LOOKED_INTO_M * if is_far { LOOKED_INTO_BEFORE } else { 1.0 };
        let is_near = self.eye.is_some_and(|eye| eye.distance(at) < to_m);
        if is_near && !self.is_plain && !self.is_ghostly {
            Fineness::Whole
        } else {
            Fineness::Middle
        }
    }

    /// Whoever is seen to drive a car, and where in it they sit: the player, or one of a few
    /// people who go with the car. Nobody is drawn round the eye itself.
    fn driver_of(&self, id: NetId, drawn: &Drawn) -> Option<(Shape, Transform)> {
        let Appearance::Figure {
            kind,
            size,
            ground_drop,
            ..
        } = &drawn.appearance
        else {
            return None;
        };
        if self.boarding.is_entered(id) || !drawn.is_driven() && self.umbrellas.own != Some(id) {
            return None;
        }
        let number = id.0 % DRIVERS;
        let shirt = DRIVER_SHIRTS
            .get((number % DRIVER_SHIRTS.len() as u64) as usize)
            .copied()
            .unwrap_or(FIGURE_MATERIAL);
        let tall = Vec3::new(DRIVER_M * 0.3, DRIVER_M, DRIVER_M * 0.2);
        let seat = car_mesh::driver_at(*kind, *size, -*ground_drop)
            .or_else(|| driver_in(*size, -*ground_drop, SITS_TALL * DRIVER_M))?;
        if self.is_within && self.umbrellas.own == Some(id) {
            return None;
        }
        let [red, green, blue, opaque] = shirt;
        let key = [tall.x, tall.y, tall.z, red, green, blue, opaque, 0.0].map(f32::to_bits);
        let driver = Shape::Figure {
            kind: StandIn::Riding,
            key,
            looks: Some(Looks::of(number)),
            fineness: Fineness::Middle,
            dents: Dents::NONE,
        };
        Some((driver, seat))
    }

    /// How far the boom of something with a sail is out to starboard, in radians.
    fn boom_of(&self, placed: &Transform) -> f64 {
        let here = LocalFrame::at(Geodetic::from_ecef(placed.translation));
        let bow = placed.rotation.rotate(-Vec3::Z).as_dvec3();
        let bow = here.direction_to_local(bow);
        boom_rad(self.wind_from_rad - bow.x.atan2(-bow.z))
    }

    /// Draws the parts of a figure that move by themselves, where they are by now.
    fn move_parts(
        &mut self,
        id: NetId,
        placed: &Transform,
        tick: u64,
        render: &mut dyn RenderPort,
    ) -> Result<(), RenderError> {
        let Some(drawn) = self.drawn.get(&id) else {
            return Ok(());
        };
        let parts = self.parts_of((id, drawn), placed, tick);
        let (many, had) = (parts.len(), drawn.parts.len());
        for (number, (shape, part_on)) in parts.into_iter().enumerate() {
            let transform = Transform {
                scale: part_on.scale,
                ..on(placed, &part_on)
            };
            let was = self
                .drawn
                .get(&id)
                .and_then(|drawn| drawn.parts.get(number));
            match was.copied() {
                Some((_, was)) if was == transform => continue,
                Some((part, _)) => {
                    render.set_instance_transform(part, transform)?;
                    if let Some(drawn) = self.drawn.get_mut(&id)
                        && let Some((_, was)) = drawn.parts.get_mut(number)
                    {
                        *was = transform;
                    }
                }
                None => {
                    let mesh = self.mesh(shape, &Appearance::Hidden, render)?;
                    let is_pane = matches!(shape, Shape::Panes { .. });
                    let material = if is_pane {
                        self.panes_material(render)?
                    } else {
                        self.material(FIGURE_MATERIAL, render)?
                    };
                    let mut desc = self.instance(mesh, material, transform);
                    desc.casts_shadows &= !is_pane;
                    let part = render.spawn_instance(desc)?;
                    if let Some(drawn) = self.drawn.get_mut(&id) {
                        drawn.parts.push((part, transform));
                    }
                }
            }
        }
        // Whoever got out of a car is not in it any more.
        if many < had
            && let Some(drawn) = self.drawn.get_mut(&id)
        {
            for (part, _) in drawn.parts.split_off(many) {
                render.despawn_instance(part)?;
            }
        }
        Ok(())
    }

    /// Puts on a vehicle that is drawn anew what it carries, if anything.
    fn load_up(
        &mut self,
        id: NetId,
        placed: &Transform,
        render: &mut dyn RenderPort,
    ) -> Result<(), RenderError> {
        let Some(load) = self
            .drawn
            .get(&id)
            .filter(|_| !self.is_ghostly)
            .and_then(|drawn| car_loads::load_of(id, &drawn.appearance))
        else {
            return Ok(());
        };
        let eye = self.eye.unwrap_or(placed.translation);
        if !self.met.may_carry(id, eye.distance(placed.translation)) {
            return Ok(());
        }
        let shape = Shape::Prop(load.prop, load.color.map(f32::to_bits));
        let mesh = self.mesh(shape, &Appearance::Hidden, render)?;
        let material = self.material(FIGURE_MATERIAL, render)?;
        let transform = load_on(placed, &load);
        let instance = render.spawn_instance(self.instance(mesh, material, transform))?;
        if let Some(drawn) = self.drawn.get_mut(&id) {
            drawn.load = Some((instance, transform, load));
        }
        Ok(())
    }

    /// Has the load of a vehicle go where the vehicle is.
    fn move_load(
        &mut self,
        id: NetId,
        placed: &Transform,
        render: &mut dyn RenderPort,
    ) -> Result<(), RenderError> {
        if let Some((instance, was, load)) = self
            .drawn
            .get_mut(&id)
            .and_then(|drawn| drawn.load.as_mut())
        {
            let transform = load_on(placed, load);
            if transform != *was {
                *was = transform;
                render.set_instance_transform(*instance, transform)?;
            }
        }
        Ok(())
    }

    /// The material of windows that are seen through.
    fn panes_material(
        &mut self,
        render: &mut dyn RenderPort,
    ) -> Result<MaterialHandle, RenderError> {
        let how = (self.is_ghostly, self.is_ghostly || self.is_plain);
        let glass = Stuff {
            color: PANES_MATERIAL,
            finish: Some(Finish::Glass),
        };
        material_of(&mut self.materials, how, glass, render)
    }

    /// Where a rider is: on a horse they go up and down with it.
    fn in_saddle(&self, entity: &ReplicatedEntity, mounts: &[Mounted]) -> Transform {
        let rider = entity.transform;
        let horse = mounted_on(entity, mounts).filter(|(kind, ..)| *kind == StandIn::Horse);
        let Some((_, at, size, _, id)) = horse else {
            return rider;
        };
        let Some(drawn) = self.drawn.get(id) else {
            return rider;
        };
        let back = at.rotation.inverse();
        let on_it = Transform {
            translation: back
                .rotate((rider.translation - at.translation).as_vec3())
                .as_dvec3(),
            rotation: back * rider.rotation,
            ..Transform::IDENTITY
        };
        let posed = on(at, &horse_posed(*size, &drawn.motion));
        Transform {
            scale: rider.scale,
            ..on(&posed, &on_it)
        }
    }

    /// Draws someone near limb by limb, and says whether it did.
    fn walks(
        &mut self,
        entity: &ReplicatedEntity,
        (holds, umbrella): (Option<bool>, bool),
        mounts: &[Mounted],
        render: &mut dyn RenderPort,
    ) -> Result<bool, RenderError> {
        let id = entity.id;
        let body = match &entity.appearance {
            Appearance::Figure {
                kind:
                    kind @ (StandIn::Person
                    | StandIn::Striking
                    | StandIn::Guarding
                    | StandIn::Sitting
                    | StandIn::Riding
                    | StandIn::Paddling
                    | StandIn::Windsurfing
                    | StandIn::Drumming
                    | StandIn::BearingFlag
                    | StandIn::Placard
                    | StandIn::Beekeeper
                    | StandIn::Gowned
                    | StandIn::Ghost
                    | StandIn::Witch
                    | StandIn::Strumming
                    | StandIn::Dancing
                    | StandIn::Filming
                    | StandIn::Directing
                    | StandIn::Climbing
                    | StandIn::Vaulting
                    | StandIn::Crouching
                    | StandIn::Sliding
                    | StandIn::Rolling
                    | StandIn::Hanging
                    | StandIn::InCover
                    | StandIn::LookingLeft
                    | StandIn::LookingRight
                    | StandIn::LookingOver
                    | StandIn::Leaping
                    | StandIn::OnLadder
                    | StandIn::OnRings
                    | StandIn::SwingingOut
                    | StandIn::SwingingBack
                    | StandIn::GoingDown
                    | StandIn::Struggling
                    | StandIn::Floating
                    | StandIn::YogaReaching
                    | StandIn::YogaTree
                    | StandIn::YogaWarrior
                    | StandIn::YogaDownDog
                    | StandIn::YogaSeated
                    | StandIn::StarJumping
                    | StandIn::Squatting
                    | StandIn::PushingUp
                    | StandIn::SideBending
                    | StandIn::Kneeling
                    | StandIn::Hosing
                    | StandIn::Swimming),
                size,
                color,
                ground_drop,
                ..
            } if self
                .people
                .is_near(id, entity.transform.translation, entity.guise) =>
            {
                let rides = *kind == StandIn::Riding;
                Body {
                    at: if rides {
                        self.in_saddle(entity, mounts)
                    } else {
                        entity.transform
                    },
                    kind: *kind,
                    height_m: size.y,
                    drop_m: *ground_drop,
                    shirt: *color,
                    carries: holds.is_some(),
                    raises: holds == Some(true),
                    umbrella,
                    mount: mount_of(entity, *kind, mounts),
                    guise: entity.guise,
                    is_own: self.umbrellas.own == Some(id),
                }
            }
            _ => {
                self.people.remove(id, render)?;
                return Ok(false);
            }
        };
        if self.drawn.contains_key(&id) {
            self.remove(id, render)?;
        }
        let body = self.boards(id, Some(body)).unwrap_or(body);
        self.show_body(id, body, render)?;
        Ok(true)
    }

    /// Draws somebody limb by limb.
    fn show_body(
        &mut self,
        id: NetId,
        body: Body,
        render: &mut dyn RenderPort,
    ) -> Result<(), RenderError> {
        let materials = &mut self.materials;
        let how = (self.is_ghostly, self.is_ghostly || self.is_plain);
        self.people.show(id, body, render, |stuff, render| {
            material_of(materials, how, stuff, render)
        })
    }

    fn remove(&mut self, id: NetId, render: &mut dyn RenderPort) -> Result<(), RenderError> {
        self.people.remove(id, render)?;
        match self.drawn.remove(&id) {
            Some(drawn) => {
                if let Some(light) = drawn.light {
                    render.despawn_light(light)?;
                }
                for (part, _) in drawn.parts {
                    render.despawn_instance(part)?;
                }
                if let Some((load, ..)) = drawn.load {
                    render.despawn_instance(load)?;
                }
                render.despawn_instance(drawn.instance)?;
                self.take_off(drawn.shape, render)
            }
            None => Ok(()),
        }
    }

    /// Lets go of the mesh of a person if nobody else is drawn with it. People are too many,
    /// and too unlike each other, to keep them all.
    fn take_off(&mut self, shape: Shape, render: &mut dyn RenderPort) -> Result<(), RenderError> {
        let Some(wearers) = self.worn.get_mut(&shape) else {
            return Ok(());
        };
        *wearers = wearers.saturating_sub(1);
        if *wearers > 0 {
            return Ok(());
        }
        self.worn.remove(&shape);
        match self.meshes.remove(&shape) {
            Some(mesh) => render.destroy_mesh(mesh),
            None => Ok(()),
        }
    }

    /// Brings the renderer's scene in line with `snapshot`.
    pub fn sync(
        &mut self,
        snapshot: &Snapshot,
        render: &mut dyn RenderPort,
    ) -> Result<(), RenderError> {
        let gone: Vec<NetId> = self
            .drawn
            .keys()
            .copied()
            .chain(self.people.ids())
            .filter(|id| {
                snapshot
                    .entities
                    .binary_search_by_key(id, |entity| entity.id)
                    .is_err()
            })
            .collect();
        for id in gone {
            self.remove(id, render)?;
            self.umbrellas.seen.remove(&id);
        }
        self.board(snapshot);
        // Whoever has something in their hand holds that arm still.
        let holders: BTreeMap<NetId, bool> = snapshot
            .entities
            .iter()
            .filter_map(|entity| match &entity.appearance {
                Appearance::Carried {
                    by,
                    at: at @ (CarriedAt::Hand | CarriedAt::Raised | CarriedAt::Down),
                    ..
                } => Some((*by, *at == CarriedAt::Raised)),
                _ => None,
            })
            .collect();
        let mounts: Vec<Mounted> = snapshot.entities.iter().filter_map(mounted).collect();
        for entity in &snapshot.entities {
            let holds = holders.get(&entity.id).copied();
            if entity.appearance == Appearance::Hidden
                && let Some(body) = self.boards(entity.id, None)
            {
                self.show_body(entity.id, body, render)?;
                continue;
            }
            let umbrella = self.umbrellas.over(entity, holds.is_some());
            if self.walks(entity, (holds, umbrella), &mounts, render)? {
                continue;
            }
            let was = self
                .drawn
                .get(&entity.id)
                .map(|drawn| drawn.shape.fineness());
            let at = entity.transform.translation;
            let fineness = match &entity.appearance {
                Appearance::Figure { kind, size, .. } if can_be_looked_into(*kind, *size) => {
                    self.fineness_of_car(at, was)
                }
                _ => self.people.fineness(at, was),
            };
            let look = Self::look(entity, umbrella, fineness, snapshot);
            let Some((mut shape, size, color)) = look else {
                self.remove(entity.id, render)?;
                continue;
            };
            // A door that swings is drawn apart from its car.
            let door = (self.boarding.door_of(entity.id))
                .filter(|_| shape.fineness() == Fineness::Whole)
                .map(|door| door.part);
            if let (Some(part), Shape::Figure { dents, .. }) = (door, &mut shape) {
                *dents = dents.with_parts(dents.parts().with(part, Held::Off));
            }
            let Some(transform) = self.placed(entity, size, snapshot) else {
                self.remove(entity.id, render)?;
                continue;
            };
            if let Some(drawn) = self.drawn.get_mut(&entity.id)
                && (drawn.appearance == entity.appearance
                    || machine_mesh::is_same(&drawn.appearance, &entity.appearance))
                && drawn.is_under_umbrella == umbrella
                && drawn.shape.fineness() == shape.fineness()
                && drawn.door == door
            {
                // Most things stand still. A renderer told to move one, even
                // to where it is, works out its place on screen afresh.
                let was = Self::posed(drawn, &drawn.transform);
                drawn.goes_on(&transform, self.since_s);
                drawn.strides_on(&transform, self.since_s, self.eye);
                drawn.transform = transform;
                if let (Some(out), Some(rigged)) = (drawn.out, rigged_of(&entity.appearance)) {
                    drawn.out = Some(out.moved(rigged, self.since_s as f32));
                }
                if let (Some(joints), Some((kind, told))) = (drawn.joints, machine_of(entity)) {
                    drawn.joints = Some(joints.moved(kind, told, self.since_s));
                }
                let posed = Self::posed(drawn, &transform);
                if was != posed {
                    render.set_instance_transform(drawn.instance, posed)?;
                }
                self.shine(entity.id, &transform, render)?;
                self.move_parts(entity.id, &posed, snapshot.tick, render)?;
                self.move_load(entity.id, &posed, render)?;
                continue;
            }
            // Flaps and wheels move on from where they were.
            let out = rigged_of(&entity.appearance).map(|rigged| {
                let was = self.drawn.get(&entity.id).and_then(|drawn| drawn.out);
                was.map_or_else(
                    || Out::at_rest(rigged),
                    |was| was.moved(rigged, self.since_s as f32),
                )
            });
            // And whoever drove it drives on.
            let went = self
                .drawn
                .get(&entity.id)
                .map_or((transform.translation, None), |drawn| drawn.went);
            self.remove(entity.id, render)?;
            let mesh = self.mesh(shape, &entity.appearance, render)?;
            let material = self.material(color, render)?;
            let instance = render.spawn_instance(self.instance(mesh, material, transform))?;
            if shape.is_worn() {
                *self.worn.entry(shape).or_default() += 1;
            }
            self.drawn.insert(
                entity.id,
                Drawn {
                    instance,
                    shape,
                    appearance: entity.appearance.clone(),
                    is_under_umbrella: umbrella,
                    door,
                    light: None,
                    parts: Vec::new(),
                    load: None,
                    motion: Motion::new(entity.id),
                    out,
                    joints: machine_of(entity).map(|(_, told)| machine_mesh::Drawn::at(told)),
                    transform,
                    went,
                },
            );
            self.shine(entity.id, &transform, render)?;
            self.move_parts(entity.id, &transform, snapshot.tick, render)?;
            self.load_up(entity.id, &transform, render)?;
        }
        Ok(())
    }
}

/// How the levers of an aeroplane are, if it is one whose flaps and wheels are seen to move.
fn rigged_of(appearance: &Appearance) -> Option<Rigged> {
    match appearance {
        Appearance::Figure { kind, dents, .. } if rigging_mesh::is_rigged(*kind) => {
            Some(dents.rigged())
        }
        _ => None,
    }
}

/// Where a load is on a vehicle that is `placed`, in the world.
fn load_on(placed: &Transform, load: &Carried) -> Transform {
    Transform {
        scale: load.at.scale,
        ..on(placed, &load.at)
    }
}

/// Something that is `there` from a thing that is `placed`, in the world.
fn on(placed: &Transform, there: &Transform) -> Transform {
    Transform {
        translation: placed.translation
            + placed
                .rotation
                .rotate(there.translation.as_vec3())
                .as_dvec3(),
        rotation: placed.rotation * there.rotation,
        scale: placed.scale,
    }
}

/// What has two wheels or four hooves and someone may sit on: what it is, where it is, its size and
/// how far it reaches below its origin, in metres, and its number.
type Mounted = (StandIn, Transform, Vec3, f32, NetId);

/// An entity as something to sit on, if it is one.
fn mounted(entity: &ReplicatedEntity) -> Option<Mounted> {
    match &entity.appearance {
        Appearance::Figure {
            kind: kind @ (StandIn::Bike | StandIn::Horse),
            size,
            ground_drop,
            ..
        } => Some((*kind, entity.transform, *size, *ground_drop, entity.id)),
        _ => None,
    }
}

/// What of `mounts` somebody sits on, if they ride.
fn mounted_on<'a>(entity: &ReplicatedEntity, mounts: &'a [Mounted]) -> Option<&'a Mounted> {
    mounts
        .iter()
        .find(|(kind, at, size, drop, _)| sits_on(&entity.transform, at, *kind, *size, *drop))
}

/// What someone sits on that they steer by its bars.
fn mount_of(entity: &ReplicatedEntity, kind: StandIn, mounts: &[Mounted]) -> Option<Mount> {
    if kind != StandIn::Riding {
        return None;
    }
    mounted_on(entity, mounts).map(|(kind, _, size, _, _)| {
        if *kind == StandIn::Horse {
            Mount::Horse
        } else if size.x >= MOTORCYCLE_FROM_M {
            Mount::Motorcycle
        } else if size.x < SKATEBOARD_BELOW_M && size.z < SKATES_BELOW_M {
            Mount::Skates
        } else if size.x < SKATEBOARD_BELOW_M {
            Mount::Skateboard
        } else if size.x < SCOOTER_BELOW_M {
            Mount::Scooter
        } else {
            Mount::Bicycle
        }
    })
}

/// What tells one material from another: the bits of its colour, and its finish.
type MaterialKey = ([u32; 4], Option<Finish>);

/// How rough skin, cloth and hair are, 0 for a mirror to 1.
const SKIN_ROUGHNESS: f32 = 0.52;
const CLOTH_ROUGHNESS: f32 = 0.9;
const HAIR_ROUGHNESS: f32 = 0.42;

/// The material of what something is of, made when it is first asked for: of a ghost, or with
/// nothing but its colour.
fn material_of(
    materials: &mut HashMap<MaterialKey, MaterialHandle>,
    (is_ghostly, is_plain): (bool, bool),
    Stuff { color, finish }: Stuff,
    render: &mut dyn RenderPort,
) -> Result<MaterialHandle, RenderError> {
    let finish = match color {
        POLISHED_MATERIAL => Some(Finish::Lacquer),
        _ => finish,
    };
    let finish = finish.filter(|_| !is_plain);
    let key = (color.map(f32::to_bits), finish);
    if let Some(handle) = materials.get(&key) {
        return Ok(*handle);
    }
    let mut desc = MaterialDesc::colored(color);
    desc.finish = finish;
    desc.roughness = match finish {
        Some(Finish::Skin) => SKIN_ROUGHNESS,
        Some(Finish::Cloth | Finish::Denim) => CLOTH_ROUGHNESS,
        Some(Finish::Hair) => HAIR_ROUGHNESS,
        Some(Finish::Lacquer | Finish::Glass) => POLISHED_ROUGHNESS,
        None => desc.roughness,
    };
    if color == PANES_MATERIAL {
        desc.alpha_blend = true;
    }
    if color == POLISHED_MATERIAL {
        desc.roughness = POLISHED_ROUGHNESS;
    }
    if color == SCREEN_MATERIAL {
        desc.unlit = true;
    }
    if is_ghostly {
        let [red, green, blue, _] = color;
        for (channel, was) in desc.base_color.iter_mut().zip([red, green, blue]) {
            *channel = GHOST_COLOR + (was - GHOST_COLOR) * GHOST_KEEPS;
        }
        for (channel, tint) in desc.base_color.iter_mut().zip(GHOST_TINT) {
            *channel *= tint;
        }
        desc.base_color[3] = GHOST_HIDES;
        desc.alpha_blend = true;
        desc.emissive = GHOST_GLOW;
    }
    let handle = render.create_material(desc)?;
    materials.insert(key, handle);
    Ok(handle)
}

/// A mesh of the model library as the renderer takes it.
fn mesh_of(solid: Solid) -> MeshData {
    MeshData {
        positions: solid.positions,
        normals: solid.normals,
        uvs: Vec::new(),
        colors: solid.colors,
        indices: solid.indices,
    }
}

/// What an entity looks like if it is a person. A part by itself belongs to
/// the nearest trunk: both are of someone lying limp, and the trunk is what
/// was them.
fn looks_of(entity: &ReplicatedEntity, kind: StandIn, snapshot: &Snapshot) -> Option<Looks> {
    let of = match kind {
        _ if kind.is_person() => entity,
        StandIn::Head
        | StandIn::Hips
        | StandIn::UpperArm
        | StandIn::Forearm
        | StandIn::Thigh
        | StandIn::Shin => {
            let at = entity.transform.translation;
            let is_trunk = |other: &&ReplicatedEntity| {
                matches!(
                    other.appearance,
                    Appearance::Figure {
                        kind: StandIn::Torso,
                        ..
                    }
                )
            };
            let apart = |other: &ReplicatedEntity| other.transform.translation.distance(at);
            snapshot
                .entities
                .iter()
                .filter(is_trunk)
                .min_by(|a, b| apart(a).total_cmp(&apart(b)))?
        }
        _ => return None,
    };
    let looks = Looks::with_guise(of.id.0, of.guise);
    // A grown person's looks do not go with somebody small. A limb does not say.
    Some(match &entity.appearance {
        Appearance::Figure { size, .. } if kind.is_person() => looks.as_tall_as(size.y.max(size.z)),
        _ => looks,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::body::Part;
    use ow_null::NullRender;

    fn entity(id: u64, x: f64, appearance: Appearance) -> ReplicatedEntity {
        ReplicatedEntity {
            id: NetId(id),
            transform: Transform::from_translation(DVec3::new(x, 0.0, 0.0)),
            appearance,
            guise: None,
        }
    }

    fn ball(color: [f32; 4]) -> Appearance {
        Appearance::Primitive {
            shape: PrimitiveShape::Sphere,
            size: Vec3::splat(2.0),
            color,
        }
    }

    #[test]
    fn entities_are_drawn_moved_and_removed_with_the_snapshot() {
        let mut render = NullRender::new();
        let mut presenter = Presenter::new();
        let red = [1.0, 0.0, 0.0, 1.0];
        let first = Snapshot {
            tick: 1,
            entities: vec![entity(1, 0.0, ball(red)), entity(2, 5.0, ball(red))],
        };
        presenter.sync(&first, &mut render).unwrap();
        assert_eq!(render.stats().instances, 2);
        assert_eq!(
            (render.stats().meshes, render.stats().materials),
            (1, 1),
            "shapes and colours are shared"
        );
        let (_, placed) = render.instances().next().unwrap();
        assert_eq!(placed.transform.scale, Vec3::splat(2.0));

        let second = Snapshot {
            tick: 2,
            entities: vec![entity(2, 9.0, ball(red))],
        };
        presenter.sync(&second, &mut render).unwrap();
        assert_eq!(render.stats().instances, 1);
        let (_, moved) = render.instances().next().unwrap();
        assert_eq!(moved.transform.translation.x, 9.0);
    }

    #[test]
    fn the_renderer_hears_nothing_of_what_stands_still() {
        let mut render = NullRender::new();
        let mut presenter = Presenter::new();
        let at = |x: f64| Snapshot {
            tick: 1,
            entities: vec![entity(1, x, ball([1.0; 4]))],
        };
        presenter.sync(&at(3.0), &mut render).unwrap();
        let (handle, _) = render.instances().next().unwrap();
        // Put it elsewhere behind the presenter's back, to see whether it is
        // told again.
        let elsewhere = Transform::from_translation(DVec3::splat(9.0));
        render.set_instance_transform(handle, elsewhere).unwrap();
        presenter.sync(&at(3.0), &mut render).unwrap();
        assert_eq!(render.instance(handle).unwrap().transform, elsewhere);
        presenter.sync(&at(4.0), &mut render).unwrap();
        let moved = render.instance(handle).unwrap().transform;
        assert_eq!(moved.translation.x, 4.0);
    }

    #[test]
    fn a_changed_appearance_replaces_the_instance_and_hidden_removes_it() {
        let mut render = NullRender::new();
        let mut presenter = Presenter::new();
        presenter
            .sync(
                &Snapshot {
                    tick: 1,
                    entities: vec![entity(1, 0.0, ball([1.0, 0.0, 0.0, 1.0]))],
                },
                &mut render,
            )
            .unwrap();
        presenter
            .sync(
                &Snapshot {
                    tick: 2,
                    entities: vec![entity(1, 0.0, ball([0.0, 1.0, 0.0, 1.0]))],
                },
                &mut render,
            )
            .unwrap();
        assert_eq!((render.stats().instances, render.stats().materials), (1, 2));
        presenter
            .sync(
                &Snapshot {
                    tick: 3,
                    entities: vec![entity(1, 0.0, Appearance::Hidden)],
                },
                &mut render,
            )
            .unwrap();
        assert_eq!((render.stats().instances, presenter.drawn_count()), (0, 0));
    }

    #[test]
    fn the_sail_of_a_dinghy_swings_out_when_the_wind_goes_round_behind_it() {
        let boat = Snapshot {
            tick: 1,
            entities: vec![entity(
                1,
                0.0,
                Appearance::Figure {
                    kind: StandIn::Dinghy,
                    size: Vec3::new(1.5, 5.0, 4.2),
                    color: [0.9, 0.9, 0.9, 1.0],
                    ground_drop: 0.0,
                    dents: ow_session::Dents::NONE,
                },
            )],
        };
        let mut render = NullRender::new();
        let mut presenter = Presenter::new();
        let mut from = |wind_from_rad: f64| {
            presenter.blow_from(wind_from_rad);
            presenter.sync(&boat, &mut render).unwrap();
            render
                .instances()
                .map(|(_, instance)| instance.transform.rotation)
                .collect::<Vec<_>>()
        };
        let ahead = from(0.3);
        assert_eq!(ahead.len(), 2);
        assert_eq!(from(0.3), ahead);
        let behind = from(2.8);
        let moved = ahead.iter().zip(&behind).filter(|(a, b)| a != b).count();
        assert_eq!(moved, 1, "only the sail swings");
    }

    #[test]
    fn a_running_helicopter_turns_its_rotor_and_takes_it_along_when_it_goes() {
        let craft = |kind, tick| Snapshot {
            tick,
            entities: vec![entity(
                1,
                0.0,
                Appearance::Figure {
                    kind,
                    size: Vec3::new(10.0, 3.3, 9.0),
                    color: [0.5, 0.1, 0.1, 1.0],
                    ground_drop: 1.25,
                    dents: ow_session::Dents::NONE,
                },
            )],
        };
        let mut render = NullRender::new();
        let mut presenter = Presenter::new();
        // What the renderer has after each: how many things, and how each is
        // turned.
        let mut turned = |kind, tick| {
            presenter.sync(&craft(kind, tick), &mut render).unwrap();
            render
                .instances()
                .map(|(_, instance)| instance.transform.rotation)
                .collect::<Vec<_>>()
        };
        let still = turned(StandIn::Helicopter, 1);
        assert_eq!(still.len(), 2);
        assert_eq!(turned(StandIn::Helicopter, 2), still);
        let running = turned(StandIn::HelicopterRunning, 3);
        let later = turned(StandIn::HelicopterRunning, 4);
        assert_eq!((running.len(), later.len()), (2, 2));
        let moved = running.iter().zip(&later).filter(|(a, b)| a != b).count();
        assert_eq!(moved, 1, "only the rotor turns");
        presenter
            .sync(
                &Snapshot {
                    tick: 5,
                    entities: Vec::new(),
                },
                &mut render,
            )
            .unwrap();
        assert_eq!(render.instances().count(), 0);
    }

    #[test]
    fn a_torch_is_drawn_and_lit_while_whoever_holds_it_is_seen() {
        let mut render = NullRender::new();
        let mut presenter = Presenter::new();
        let person = |kind| Appearance::Figure {
            kind,
            size: Vec3::new(0.5, 1.8, 0.3),
            color: [1.0; 4],
            ground_drop: 0.0,
            dents: ow_session::Dents::NONE,
        };
        let torch = Appearance::Carried {
            by: NetId(1),
            at: ow_session::CarriedAt::Hand,
            shape: PrimitiveShape::Cuboid,
            size: Vec3::new(0.05, 0.05, 0.2),
            color: [0.1, 0.1, 0.1, 1.0],
            lights_m: 26.0,
        };
        let mut lit = |holder: Appearance| {
            let snapshot = Snapshot {
                tick: 1,
                entities: vec![entity(1, 0.0, holder), entity(2, 900.0, torch.clone())],
            };
            presenter.sync(&snapshot, &mut render).unwrap();
            presenter.sync(&snapshot, &mut render).unwrap();
            (render.stats().instances, render.stats().lights)
        };
        assert_eq!(lit(person(StandIn::Person)), (2, 1));
        assert_eq!(lit(Appearance::Hidden), (0, 0));
        assert_eq!(lit(person(StandIn::Guarding)), (2, 1));
    }

    #[test]
    fn a_model_is_drawn_as_a_placeholder_until_models_load() {
        let mut render = NullRender::new();
        let mut presenter = Presenter::new();
        let model = Appearance::Model {
            asset: "props/bench.glb".to_owned(),
        };
        presenter
            .sync(
                &Snapshot {
                    tick: 1,
                    entities: vec![entity(1, 0.0, model)],
                },
                &mut render,
            )
            .unwrap();
        assert_eq!(render.stats().instances, 1);
    }

    #[test]
    fn whoever_walks_in_the_rain_puts_an_umbrella_up() {
        let person = |id: u64, x: f64| {
            let look = Appearance::Figure {
                kind: StandIn::Person,
                size: Vec3::new(0.5, 1.8, 0.3),
                color: [0.6, 0.2, 0.2, 1.0],
                ground_drop: 0.0,
                dents: ow_session::Dents::NONE,
            };
            entity(id, x, look)
        };
        let mut owners = (1..40).filter(|id| Looks::of(*id).has_umbrella());
        let (own, walker, keeper) = (
            owners.next().unwrap(),
            owners.next().unwrap(),
            owners.next().unwrap(),
        );
        let mut render = NullRender::new();
        let mut presenter = Presenter::new();
        let mut ups = |rain_mm_h: f64, x: f64, eye: Option<DVec3>| {
            let snapshot = Snapshot {
                tick: 1,
                entities: vec![person(own, x), person(walker, x), person(keeper, 0.0)],
            };
            presenter.rain_on(rain_mm_h, Some(NetId(own)));
            presenter.look_from(eye, 0.1);
            presenter.sync(&snapshot, &mut render).unwrap();
            // What each of them wears decides how many parts they have.
            let near: usize = presenter
                .people
                .ids()
                .iter()
                .map(|id| Part::all(Looks::of(id.0).seen_close(eye.is_some())).count())
                .sum();
            let instances = render.stats().instances;
            let far = presenter
                .drawn
                .values()
                .filter(|drawn| drawn.is_under_umbrella);
            (far.count(), instances - near)
        };
        assert_eq!(ups(0.0, 0.0, None), (0, 3));
        assert_eq!(ups(2.0, 0.0, None), (0, 3), "nobody has walked yet");
        assert_eq!(
            ups(2.0, 3.0, None),
            (1, 3),
            "only who walks and is no player"
        );
        // From near by it is a part of its own.
        assert_eq!(ups(2.0, 3.0, Some(DVec3::ZERO)), (0, 1));
        assert_eq!(ups(0.2, 3.0, Some(DVec3::ZERO)), (0, 1), "a lull");
        assert_eq!(ups(0.0, 3.0, Some(DVec3::ZERO)), (0, 0));
    }

    #[test]
    fn a_car_near_by_has_clear_windows_and_somebody_in_it_once_it_goes() {
        let (mut render, mut presenter) = (NullRender::new(), Presenter::new());
        let saloon = Appearance::Figure {
            kind: StandIn::Car,
            size: Vec3::new(1.8, 1.45, 4.4),
            color: [0.5, 0.1, 0.1, 1.0],
            ground_drop: 0.52,
            dents: Dents::NONE,
        };
        let mut show = |x: f64, eye: f64, own: Option<NetId>, within: bool, seconds: f64| {
            presenter.rain_on(0.0, own);
            presenter.look_from_within(within);
            presenter.look_from(Some(DVec3::new(eye, 0.0, 0.0)), seconds);
            let snapshot = Snapshot {
                tick: 1,
                entities: vec![entity(1, x, saloon.clone())],
            };
            presenter.sync(&snapshot, &mut render).unwrap();
            let clear = render
                .instances()
                .filter(|(_, drawn)| !drawn.casts_shadows)
                .count();
            (render.stats().instances, clear)
        };
        assert_eq!(show(0.0, 200.0, None, false, 0.1), (1, 0), "from afar");
        assert_eq!(show(0.0, 20.0, None, false, 0.1), (2, 1), "it is parked");
        assert_eq!(show(2.0, 20.0, None, false, 0.1), (3, 1), "it is driven");
        assert_eq!(show(2.0, 20.0, None, false, 2.0 * SITS_ON_S), (2, 1));
        let own = Some(NetId(1));
        assert_eq!(show(2.0, 2.0, own, false, 0.1), (3, 1), "the player drives");
        assert_eq!(
            show(2.0, 2.0, own, true, 0.1),
            (2, 1),
            "and looks out of it"
        );
        assert_eq!(show(2.0, 200.0, None, false, 0.1), (1, 0));
    }

    #[test]
    fn a_pickup_carries_its_load_along_unless_it_was_met_close_by() {
        let pickup = |dents: Dents| Appearance::Figure {
            kind: StandIn::Car,
            size: Vec3::new(1.84, 1.73, 5.04),
            color: [0.5, 0.1, 0.1, 1.0],
            ground_drop: 0.52,
            dents,
        };
        let loaded = (1..)
            .find(|id| car_loads::load_of(NetId(*id), &pickup(Dents::NONE)).is_some())
            .unwrap();
        let mut render = NullRender::new();
        let mut show = |presenter: &mut Presenter, x: f64, eye: f64, dents: Dents| {
            presenter.look_from(Some(DVec3::new(eye, 0.0, 0.0)), 0.1);
            let snapshot = Snapshot {
                tick: 1,
                entities: vec![entity(loaded, x, pickup(dents))],
            };
            presenter.sync(&snapshot, &mut render).unwrap();
            let places = render.instances().map(|(_, drawn)| drawn.transform);
            let nearest = places.map(|at| at.translation.x).fold(f64::MIN, f64::max);
            (render.stats().instances, nearest)
        };
        let mut presenter = Presenter::new();
        let whole = Dents::NONE;
        assert_eq!(show(&mut presenter, 0.0, 200.0, whole).0, 2);
        let (many, nearest) = show(&mut presenter, -90.0, 200.0, whole);
        assert_eq!(many, 2);
        assert!(nearest < -89.0, "both went");
        let crushed = Dents::of(0.9, [1.0, 0.0, 0.0, 0.0]);
        assert_eq!(show(&mut presenter, -90.0, 200.0, crushed).0, 1);

        let mut render = NullRender::new();
        let mut met = Presenter::new();
        for eye in [10.0, 200.0] {
            met.look_from(Some(DVec3::new(eye, 0.0, 0.0)), 0.1);
            let snapshot = Snapshot {
                tick: 1,
                entities: vec![entity(loaded, 0.0, pickup(whole))],
            };
            met.sync(&snapshot, &mut render).unwrap();
        }
        assert_eq!(render.stats().instances, 1, "it stays as it was met");
    }

    #[test]
    fn nothing_shows_what_it_is_of_where_everything_is_drawn_plainly() {
        let mut render = NullRender::new();
        let mut materials = HashMap::new();
        let skin = Stuff {
            color: [0.4, 0.3, 0.2, 1.0],
            finish: Some(Finish::Skin),
        };
        for is_plain in [false, true] {
            material_of(&mut materials, (false, is_plain), skin, &mut render).unwrap();
        }
        let finishes: Vec<_> = materials.keys().map(|(_, finish)| *finish).collect();
        assert!(finishes.contains(&None) && finishes.contains(&Some(Finish::Skin)));
    }

    #[test]
    fn a_ghost_is_pale_and_casts_no_shadow_near_and_far() {
        let person = |id, x| {
            let look = Appearance::Figure {
                kind: StandIn::Person,
                size: Vec3::new(0.5, 1.8, 0.3),
                color: [0.8, 0.2, 0.2, 1.0],
                ground_drop: 0.0,
                dents: Dents::NONE,
            };
            entity(id, x, look)
        };
        let scene = Snapshot {
            tick: 1,
            entities: vec![person(1, 2.0), person(2, 5_000.0)],
        };
        for is_ghostly in [false, true] {
            let mut render = NullRender::new();
            let mut presenter = if is_ghostly {
                Presenter::of_ghosts()
            } else {
                Presenter::new()
            };
            presenter.look_from(Some(DVec3::ZERO), 0.1);
            presenter.sync(&scene, &mut render).unwrap();
            assert!(render.instances().count() > 2, "one of them limb by limb");
            for (_, instance) in render.instances() {
                assert_eq!(instance.casts_shadows, !is_ghostly);
                let material = render.material(instance.material).unwrap();
                assert_eq!(material.alpha_blend, is_ghostly);
                assert_eq!(material.base_color[3] < 1.0, is_ghostly);
            }
            presenter.sync(&Snapshot::default(), &mut render).unwrap();
            assert_eq!(render.instances().count(), 0);
        }
    }
}
