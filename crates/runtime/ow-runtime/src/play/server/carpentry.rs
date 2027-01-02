//! What players build by hand out of lumber: floors, walls and ramps on open ground.
//!
//! With lumber in the hand the strike control puts a panel up where the player looks, or
//! takes the one there down again, and the push control changes what it goes up as. Cars,
//! blasts and heavy tools break panels, and what nothing holds any longer falls.

use super::PlayServer;
use super::breach::Moving;
use super::town::is_clear_footway;
use crate::{ServerContext, spawn_replicated};
use ow_carpentry::{
    CarpentryRules, Lies, PANEL_KG, Piece, PieceKind, Unfit, aimed_at, fits, standing,
};
use ow_character::heading_vector;
use ow_destruction::{Material, damage_from, fracture, impact_energy_j};
use ow_entity::Entity;
use ow_geo::{Geodetic, LocalFrame};
use ow_inventory::Effect;
use ow_math::{DQuat, DVec3, Transform, Vec3};
use ow_port_net::PeerId;
use ow_port_physics::{BodyDesc, BodyId, BodyKind, ColliderDesc, Shape};
use ow_port_telemetry::Severity;
use ow_props::Prop;
use ow_session::{Appearance, KeptStructure, Planned, PlannedAs, PrimitiveShape};
use ow_sound::NoiseKind;
use std::f64::consts::FRAC_PI_2;

/// How far over the highest ground under it the first panel of a structure lies, in metres.
const OVER_GROUND_M: f64 = 0.04;
/// How far a surface may be from the ground to be the ground, in metres.
const ON_GROUND_M: f64 = 0.15;
/// How long word of a panel is shown, in seconds.
const TOLD_FOR_S: f64 = 3.0;
/// How far round the middle of somebody they take up room, and how high over their feet,
/// in metres. Under the first of the heights they step onto a panel.
const BODY_M: f64 = 0.3;
const BODY_HEIGHTS_M: [f64; 4] = [0.45, 0.8, 1.2, 1.7];
/// How far round a car's middle line it takes up room, in metres.
const CAR_ROUND_M: f64 = 1.0;
/// How far before a car a panel is struck, in metres, and how high over the middle of the
/// car it strikes too, in metres.
const STRUCK_WITHIN_M: f64 = 0.35;
const CAR_TOPS_M: [f64; 2] = [0.0, 0.6];
/// How far from a car panels are looked at, in metres.
const NEAR_CAR_M: f64 = 9.0;
/// A car that has struck a panel does not strike it again for so many ticks.
const STRUCK_ONCE_TICKS: u64 = 40;
/// A blow that takes less than this share of a panel's strength is not counted.
const LEAST_SHARE: f64 = 0.02;
/// The pressure of a blast that breaks a panel, in kilopascals.
const BREAKS_KPA: f64 = 14.0;
/// How fast a blast throws its pieces, in metres per second.
const BLOWN_M_S: f32 = 7.0;
/// What a blow of a sledgehammer takes from a panel, and one of a bare hand, as shares of
/// its strength.
const SLEDGE_SHARE: f64 = 0.5;
const HAND_SHARE: f64 = 0.03;
/// How high over the feet a blow is, and how far it reaches, in metres.
const BLOW_HEIGHTS_M: [f64; 2] = [1.15, 0.5];
const BLOW_REACH_M: f64 = 1.5;
/// How thick the way of a blow is, in metres.
const BLOW_THICK_M: f64 = 0.15;
/// How hard a panel is hammered on, in joules.
const HAMMER_J: f64 = 15.0;
/// Where the places are that stand for a wall or a ramp to people on foot, as shares of its
/// width and height from its middle: 0.8 m from one to the next.
const BOARD_SHARES: [f32; 4] = [-0.5, -0.167, 0.167, 0.5];
/// How many pieces a panel breaks into at most.
const MOST_PIECES: usize = 6;
/// The share of a car's speed that the pieces take with them.
const CARRIED_ALONG: f32 = 0.45;
/// Sawn timber, as linear red, green, blue and alpha.
const TIMBER: [f32; 4] = [0.62, 0.43, 0.24, 1.0];
/// Mixed into the numbers for how panels break.
const CARPENTRY_SALT: u64 = 0x6c75_6d62_6572;

/// What building by hand has come to in a session, kept as a resource of the server's
/// world for checks and tools to read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CarpentryWatch {
    /// How many structures and how many panels stand.
    pub structures: usize,
    /// See `structures`.
    pub panels: usize,
    /// How many panels have been put up.
    pub put_up: u32,
    /// How many have been broken.
    pub broken: u32,
    /// How many have fallen because nothing held them any longer.
    pub fallen: u32,
}

/// One panel that stands.
struct Panel {
    piece: Piece,
    body: Option<BodyId>,
    entity: Entity,
    /// Where its middle is, along the Earth-centred axes, in metres, and how it is turned.
    lies: Transform,
    size_m: Vec3,
    /// The share of its strength it has left.
    health: f64,
    /// Which car struck it last, and in which tick.
    struck: Option<(usize, u64)>,
}

/// The grid that a structure lies on.
#[derive(Clone, Copy)]
struct Grid {
    origin: Geodetic,
    heading_rad: f64,
    frame: LocalFrame,
}

impl Grid {
    fn new(origin: Geodetic, heading_rad: f64) -> Self {
        Self {
            origin,
            heading_rad,
            frame: LocalFrame::at(origin),
        }
    }

    fn turned(&self) -> DQuat {
        DQuat::from_rotation_y(-self.heading_rad)
    }

    /// A place in the world on the grid: metres right, up and back.
    fn on_grid(&self, at: DVec3) -> DVec3 {
        self.turned().inverse() * self.frame.to_local(at)
    }

    fn to_world(self, on_grid: DVec3) -> DVec3 {
        self.frame.to_world(self.turned() * on_grid)
    }

    /// Where something that lies on the grid is in the world.
    fn placed(&self, lies: &Lies) -> Transform {
        let grid = (self.frame.orientation() * self.turned()).as_quat();
        Transform::from_translation(self.to_world(lies.middle_m)).with_rotation(grid * lies.turned)
    }
}

/// Panels that hold one another.
struct Structure {
    grid: Grid,
    panels: Vec<Panel>,
}

impl Structure {
    fn pieces(&self) -> Vec<Piece> {
        self.panels.iter().map(|panel| panel.piece).collect()
    }

    /// How far a place is from its nearest panel, in metres.
    fn away_m(&self, at: DVec3) -> f64 {
        self.panels
            .iter()
            .map(|panel| panel.lies.translation.distance(at))
            .fold(f64::MAX, f64::min)
    }
}

/// Everything that players have built.
pub(super) struct Carpentry {
    pub(super) rules: CarpentryRules,
    structures: Vec<Structure>,
    /// What a save has, until it stands in the world.
    due: Vec<KeptStructure>,
    watch: CarpentryWatch,
}

/// Where a panel would go up, or which one would come down.
struct Plan {
    /// The structure it belongs to; none when it begins one.
    structure: Option<usize>,
    grid: Grid,
    piece: Piece,
    lies: Transform,
    size_m: Vec3,
    /// What is in the way of it. [`Unfit::Taken`] when it stands there already.
    refused: Option<&'static str>,
    is_there: bool,
}

/// How far a place is from a box, in metres, and the nearest place of the box.
pub(super) fn from_box_m(at: DVec3, lies: &Transform, size_m: Vec3) -> (f64, DVec3) {
    let on_box = (lies.rotation.inverse() * (at - lies.translation).as_vec3()).to_array();
    let half = (size_m * 0.5).to_array();
    let mut nearest = on_box;
    for (place, half) in nearest.iter_mut().zip(half) {
        *place = place.clamp(-half, half);
    }
    let [x, y, z] = nearest;
    let nearest = lies.translation + (lies.rotation * Vec3::new(x, y, z)).as_dvec3();
    (nearest.distance(at), nearest)
}

impl Carpentry {
    pub(super) fn new(rules: CarpentryRules, due: Vec<KeptStructure>) -> Self {
        Self {
            rules,
            structures: Vec::new(),
            due,
            watch: CarpentryWatch::default(),
        }
    }

    /// All of it, for a save.
    pub(super) fn kept(&self) -> Vec<KeptStructure> {
        let standing = self.structures.iter().map(|structure| KeptStructure {
            latitude_rad: structure.grid.origin.latitude_rad,
            longitude_rad: structure.grid.origin.longitude_rad,
            height_m: structure.grid.origin.height_m,
            heading_rad: structure.grid.heading_rad,
            panels: structure
                .panels
                .iter()
                .map(|panel| panel.piece.to_bytes())
                .collect(),
        });
        standing.chain(self.due.iter().cloned()).collect()
    }
}

/// Has a panel stand in the world.
fn raise(grid: &Grid, piece: Piece, context: &mut ServerContext<'_>) -> Panel {
    let on_grid = piece.lies();
    let lies = grid.placed(&on_grid);
    let physics = context.ports.physics.as_mut();
    let body = physics
        .create_body(BodyDesc::new(BodyKind::Static, lies))
        .ok()
        .and_then(|body| {
            let shape = Shape::Cuboid {
                half_extents_m: on_grid.size_m * 0.5,
            };
            match physics.add_collider(body, ColliderDesc::new(shape)) {
                Ok(_) => Some(body),
                Err(_) => {
                    let _ = physics.remove_body(body);
                    None
                }
            }
        });
    let look = panel_look(on_grid.size_m);
    let (entity, _) = spawn_replicated(context.world, lies, look);
    Panel {
        piece,
        body,
        entity,
        lies,
        size_m: on_grid.size_m,
        health: 1.0,
        struck: None,
    }
}

fn panel_look(size: Vec3) -> Appearance {
    Appearance::Primitive {
        shape: PrimitiveShape::Prop(Prop::Panel),
        size,
        color: TIMBER,
    }
}

/// Takes a panel out of the world.
fn clear(panel: &Panel, context: &mut ServerContext<'_>) {
    if let Some(body) = panel.body {
        let _ = context.ports.physics.remove_body(body);
    }
    context.world.despawn(panel.entity);
}

impl PlayServer {
    /// How high the ground is on a grid, in metres, so many metres right and ahead.
    fn ground_on(&self, grid: Grid) -> impl Fn(f64, f64) -> Option<f64> + '_ {
        move |right_m, ahead_m| {
            let at = Geodetic::from_ecef(grid.to_world(DVec3::new(right_m, 0.0, -ahead_m)));
            let ground_m = self.ground.height_m(at.latitude_rad, at.longitude_rad)?;
            Some(ground_m - at.height_m)
        }
    }

    /// What somebody's lumber would go up as, who looks along `heading_rad` and up by
    /// `pitch_rad`; `None` when they have none in the hand or cannot build.
    fn plan(&self, peer: PeerId, (heading_rad, pitch_rad): (f64, f64)) -> Option<Plan> {
        let rules = &self.carpentry.rules;
        let player = self.players.get(&peer)?;
        let held = player.inventory.held(&self.town.catalogue)?;
        if rules.enabled < 0.5
            || held.effect != Effect::Build
            || !Self::has_hands_free(player)
            || player.holds.is_some()
        {
            return None;
        }
        let here = player.place.to_ecef();
        let near = self
            .carpentry
            .structures
            .iter()
            .enumerate()
            .map(|(index, structure)| (index, structure.away_m(here)))
            .filter(|(_, away_m)| *away_m < rules.joins_within_m)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(index, _)| index);
        let structure = near.and_then(|index| self.carpentry.structures.get(index));
        let kind = player.builds;
        let grid = match structure {
            Some(structure) => structure.grid,
            None => self.new_grid(player.place, heading_rad, kind)?,
        };
        let feet_m = grid.on_grid(here);
        let looks_rad = heading_rad - grid.heading_rad;
        let piece = aimed_at(kind, feet_m, looks_rad, pitch_rad);
        let on_grid = piece.lies();
        let lies = grid.placed(&on_grid);
        let pieces = structure.map(Structure::pieces).unwrap_or_default();
        let fit = fits(piece, &pieces, &self.ground_on(grid), rules);
        let is_full =
            structure.is_none() && self.carpentry.structures.len() as f64 >= rules.most_structures;
        let refused = match fit {
            Err(why) => Some(why.text()),
            Ok(()) if is_full => Some(Unfit::TooMany.text()),
            Ok(()) if !self.is_open_ground(&grid, piece) => Some("Nobody may build here."),
            Ok(()) if self.is_in_the_way(&lies, on_grid.size_m) => {
                Some("Somebody or something is in the way.")
            }
            Ok(()) => None,
        };
        Some(Plan {
            structure: near,
            grid,
            piece,
            lies,
            size_m: on_grid.size_m,
            refused,
            is_there: fit == Err(Unfit::Taken),
        })
    }

    /// A grid for the first panel of a structure: whoever begins it stands in the middle of
    /// a square and looks ahead, and the panel lies over the ground.
    fn new_grid(&self, feet: Geodetic, heading_rad: f64, kind: PieceKind) -> Option<Grid> {
        let half_m = ow_carpentry::CELL_M * 0.5;
        let back = heading_vector(heading_rad) * -half_m;
        let left = heading_vector(heading_rad - FRAC_PI_2) * half_m;
        let corner = Geodetic::from_ecef(LocalFrame::at(feet).to_world(back + left));
        let level = Grid::new(corner, heading_rad);
        let feet_m = level.on_grid(feet.to_ecef());
        let under = self.ground_on(level);
        let lies = aimed_at(kind, feet_m, 0.0, 0.0).lies();
        let highest_m = [-half_m, 0.0, half_m]
            .into_iter()
            .flat_map(|right| [-half_m, 0.0, half_m].map(|ahead| (right, ahead)))
            .map(|(right, ahead)| {
                // A wall has no more than its own line on the ground.
                let ahead = if kind == PieceKind::Wall { 0.0 } else { ahead };
                under(lies.middle_m.x + right, -lies.middle_m.z + ahead)
            })
            .try_fold(f64::MIN, |highest, ground_m| Some(highest.max(ground_m?)))?;
        let origin = Geodetic::new(
            corner.latitude_rad,
            corner.longitude_rad,
            corner.height_m + highest_m + OVER_GROUND_M,
        );
        Some(Grid::new(origin, heading_rad))
    }

    /// Whether what is under a panel is ground that anybody may build on: no road, no
    /// building, no deck and not under the sea.
    fn is_open_ground(&self, grid: &Grid, piece: Piece) -> bool {
        let lies = piece.lies();
        let half = lies.size_m * 0.5;
        let sea_m = self.tide_level_m();
        [
            (0.0, 0.0),
            (-1.0, -1.0),
            (1.0, -1.0),
            (1.0, 1.0),
            (-1.0, 1.0),
        ]
        .into_iter()
        .all(|(x, z): (f32, f32)| {
            let out = lies.turned * Vec3::new(x * half.x, 0.0, z * half.z);
            let at = Geodetic::from_ecef(grid.to_world(lies.middle_m + out.as_dvec3()));
            let (latitude, longitude) = (at.latitude_rad, at.longitude_rad);
            let Some(ground_m) = self.ground.height_m(latitude, longitude) else {
                return false;
            };
            let foot = Geodetic::new(latitude, longitude, ground_m);
            ground_m > sea_m
                && self
                    .ground
                    .surface_m(latitude, longitude, ground_m)
                    .is_some_and(|surface_m| (surface_m - ground_m).abs() < ON_GROUND_M)
                && is_clear_footway(&self.town, &self.ground, foot)
        })
    }

    /// Whether somebody or a car is where a panel would be.
    fn is_in_the_way(&self, lies: &Transform, size_m: Vec3) -> bool {
        let is_near = |at: DVec3, round_m: f64| from_box_m(at, lies, size_m).0 < round_m;
        let up = LocalFrame::at_ecef(lies.translation).up;
        let people = self
            .players
            .values()
            .map(|player| player.place.to_ecef())
            .chain(self.town.people_at());
        let is_somebody = people
            .filter(|at| at.distance(lies.translation) < NEAR_CAR_M)
            .any(|at| {
                BODY_HEIGHTS_M
                    .iter()
                    .any(|height_m| is_near(at + up * *height_m, BODY_M))
            });
        is_somebody
            || self.cars.iter().filter(|unit| !unit.gone).any(|unit| {
                let frame = LocalFrame::at(unit.place);
                let ahead = frame.direction_to_world(heading_vector(unit.heading_rad));
                let half_m = unit.made.length_m * 0.5 - CAR_ROUND_M;
                let middle = frame.origin + up * CAR_ROUND_M;
                [-half_m, 0.0, half_m]
                    .iter()
                    .any(|along_m| is_near(middle + ahead * *along_m, CAR_ROUND_M))
            })
    }

    /// What a player is told of the panel they are about to put up, who looks along the
    /// first of `looks_rad` and up by the second.
    pub(super) fn planned(&self, peer: PeerId, looks_rad: (f64, f64)) -> Option<Planned> {
        let plan = self.plan(peer, looks_rad)?;
        let feet = self.players.get(&peer)?.place.to_ecef();
        Some(Planned {
            to_middle_m: (plan.lies.translation - feet).as_vec3(),
            turned: plan.lies.rotation,
            size_m: plan.size_m,
            would: match (plan.is_there, plan.refused) {
                (true, _) => PlannedAs::TakenDown,
                (_, Some(_)) => PlannedAs::Refused,
                _ => PlannedAs::PutUp,
            },
        })
    }

    /// The strike control of somebody with lumber in the hand: puts a panel up where they
    /// look, or takes the one there down. Returns false when they have none in the hand.
    pub(super) fn build(
        &mut self,
        peer: PeerId,
        looks_rad: (f64, f64),
        context: &mut ServerContext<'_>,
    ) -> bool {
        let Some(plan) = self.plan(peer, looks_rad) else {
            return false;
        };
        let seconds = context.clock.simulated_seconds();
        let wait_s = self.carpentry.rules.every_s.max(0.0);
        let Some(player) = self.players.get_mut(&peer) else {
            return false;
        };
        if seconds < player.builds_from_s {
            return true;
        }
        player.builds_from_s = seconds + wait_s;
        player.character.facing_rad = looks_rad.0;
        let item = player.inventory.held(&self.town.catalogue);
        let Some(item) = item.map(|item| item.id.clone()) else {
            return false;
        };
        let middle = plan.lies.translation;
        if let (true, Some(index)) = (plan.is_there, plan.structure) {
            let took = player.inventory.add(&item, 1, &self.town.catalogue);
            if took.is_err() {
                let why = "You cannot carry any more.".to_owned();
                player.said = Some((why, seconds + TOLD_FOR_S));
                return true;
            }
            if let Some(structure) = self.carpentry.structures.get_mut(index)
                && let Some(at) = structure
                    .panels
                    .iter()
                    .position(|panel| panel.piece == plan.piece)
            {
                clear(&structure.panels.remove(at), context);
            }
            self.noise
                .make(NoiseKind::Broke(Material::Wood), middle, HAMMER_J);
            self.settle(index, context);
            return true;
        }
        if let Some(why) = plan.refused {
            player.said = Some((why.to_owned(), seconds + TOLD_FOR_S));
            return true;
        }
        if player.inventory.remove(&item, 1).is_err() {
            return true;
        }
        let panel = raise(&plan.grid, plan.piece, context);
        let index = plan.structure.unwrap_or_else(|| {
            self.carpentry.structures.push(Structure {
                grid: plan.grid,
                panels: Vec::new(),
            });
            self.carpentry.structures.len() - 1
        });
        let mut count = 0;
        if let Some(structure) = self.carpentry.structures.get_mut(index) {
            structure.panels.push(panel);
            count = structure.panels.len();
        }
        self.carpentry.watch.put_up += 1;
        self.noise
            .make(NoiseKind::Broke(Material::Wood), middle, HAMMER_J);
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!(
                "a player put up {} at {:.6}, {:.6}: panel {count} of what is built there",
                plan.piece.kind.name(),
                plan.grid.origin.latitude_deg(),
                plan.grid.origin.longitude_deg(),
            ),
        );
        true
    }

    /// The push control of somebody with lumber in the hand: it goes up as something else
    /// from now on. Returns false when they have none in the hand.
    pub(super) fn change_panel(&mut self, peer: PeerId) -> bool {
        if self.carpentry.rules.enabled < 0.5 {
            return false;
        }
        let Some(player) = self.players.get_mut(&peer) else {
            return false;
        };
        let builds = player
            .inventory
            .held(&self.town.catalogue)
            .is_some_and(|item| item.effect == Effect::Build);
        if !builds || !Self::has_hands_free(player) {
            return false;
        }
        player.builds = player.builds.next();
        true
    }

    /// Lets what nothing holds any longer in a structure fall, and forgets the structure
    /// when nothing of it is left.
    fn settle(&mut self, index: usize, context: &mut ServerContext<'_>) {
        let Some(structure) = self.carpentry.structures.get(index) else {
            return;
        };
        let ground = self.ground_on(structure.grid);
        let stands = standing(&structure.pieces(), &ground, self.carpentry.rules.reach);
        drop(ground);
        let Some(structure) = self.carpentry.structures.get_mut(index) else {
            return;
        };
        let (stay, fall): (Vec<_>, Vec<_>) = std::mem::take(&mut structure.panels)
            .into_iter()
            .zip(stands)
            .partition(|(_, stands)| *stands);
        structure.panels = stay.into_iter().map(|(panel, _)| panel).collect();
        if structure.panels.is_empty() {
            self.carpentry.structures.remove(index);
        }
        if fall.is_empty() {
            return;
        }
        self.carpentry.watch.fallen += fall.len() as u32;
        let line = format!("{} panels fell that nothing held any longer", fall.len());
        context.ports.telemetry.log(Severity::Info, "play", &line);
        for (panel, _) in fall {
            clear(&panel, context);
            let size = panel.size_m;
            let density_kg_m3 = PANEL_KG as f32 / (size.x * size.y * size.z).max(1e-3);
            self.damage.throw_look(
                context,
                panel.lies,
                Shape::Cuboid {
                    half_extents_m: size * 0.5,
                },
                panel_look(size),
                (Material::Wood, density_kg_m3),
                Vec3::ZERO,
                Vec3::ZERO,
            );
        }
    }

    /// Breaks the panels of a structure that `hits` names, each with the speed that its
    /// pieces fly off with, in metres per second.
    fn break_panels(
        &mut self,
        index: usize,
        hits: &[(Piece, Vec3)],
        context: &mut ServerContext<'_>,
    ) {
        for (piece, velocity) in hits {
            let Some(structure) = self.carpentry.structures.get_mut(index) else {
                return;
            };
            let Some(at) = structure
                .panels
                .iter()
                .position(|panel| panel.piece == *piece)
            else {
                continue;
            };
            let panel = structure.panels.remove(at);
            clear(&panel, context);
            self.carpentry.watch.broken += 1;
            self.noise.make(
                NoiseKind::Broke(Material::Wood),
                panel.lies.translation,
                PANEL_KG * Material::Wood.break_energy_j_kg(),
            );
            let size = panel.size_m;
            let density_kg_m3 = PANEL_KG as f32 / (size.x * size.y * size.z).max(1e-3);
            let seed = CARPENTRY_SALT ^ u64::from(self.carpentry.watch.broken);
            for bit in fracture(size, Material::Wood, seed, MOST_PIECES) {
                let mut lies = panel.lies;
                lies.translation += (lies.rotation * bit.centre).as_dvec3();
                self.damage.throw(
                    context,
                    lies,
                    Shape::Cuboid {
                        half_extents_m: bit.size * 0.5,
                    },
                    (PrimitiveShape::Cuboid, bit.size, TIMBER),
                    (Material::Wood, density_kg_m3),
                    *velocity,
                    Vec3::ZERO,
                );
            }
        }
        if !hits.is_empty() {
            self.settle(index, context);
        }
    }

    /// Blows from the cars on what has been built. What lies flat or rises is struck only
    /// from below and from its edge: a car drives on it otherwise.
    pub(super) fn strike_panels(
        &mut self,
        dt: f64,
        moving: &[Moving],
        context: &mut ServerContext<'_>,
    ) {
        if self.carpentry.structures.is_empty() {
            return;
        }
        let tick = context.clock.tick().0;
        let strength = self.carpentry.rules.strength.max(1e-3);
        for car in moving {
            let Some(made) = self.cars.get(car.car).map(|unit| unit.made) else {
                continue;
            };
            let velocity = car.velocity.as_dvec3();
            let speed = velocity.length();
            let ahead = velocity / speed.max(1e-3);
            let up = LocalFrame::at_ecef(car.middle).up;
            let aside = ahead.cross(up) * (made.width_m * 0.35);
            let front = car.middle + ahead * (made.length_m * 0.5);
            let mut broken: Vec<(usize, Vec<(Piece, Vec3)>)> = Vec::new();
            for (index, structure) in self.carpentry.structures.iter_mut().enumerate() {
                let mut hits = Vec::new();
                for panel in &mut structure.panels {
                    if panel.lies.translation.distance(car.middle) > NEAR_CAR_M
                        || panel
                            .struck
                            .is_some_and(|(by, at)| by == car.car && tick < at + STRUCK_ONCE_TICKS)
                    {
                        continue;
                    }
                    let is_wall = panel.piece.kind == PieceKind::Wall;
                    let upper = panel.lies.rotation * Vec3::Y;
                    let struck_m_s = CAR_TOPS_M
                        .iter()
                        .flat_map(|top_m| {
                            [-1.0, 0.0, 1.0].map(|side| front + up * *top_m + aside * side)
                        })
                        .filter_map(|at| {
                            let out = (at - panel.lies.translation).as_vec3();
                            // Where it was a tick ago counts too: the nose of a car that
                            // drives up quickly dips into a ramp before the wheels lift it.
                            let was_out = out - car.velocity * dt as f32;
                            if !is_wall && out.dot(upper).max(was_out.dot(upper)) > 0.0 {
                                return None;
                            }
                            let (away_m, nearest) = from_box_m(at, &panel.lies, panel.size_m);
                            if away_m > STRUCK_WITHIN_M + speed * dt {
                                return None;
                            }
                            let toward = (nearest - at).normalize_or(ahead);
                            Some(velocity.dot(toward))
                        })
                        .fold(0.0, f64::max);
                    let share = damage_from(
                        impact_energy_j(made.mass_kg, struck_m_s),
                        struck_m_s,
                        Material::Wood,
                        PANEL_KG,
                        &self.damage.rules,
                    ) / strength;
                    if share < LEAST_SHARE {
                        continue;
                    }
                    panel.struck = Some((car.car, tick));
                    panel.health -= share;
                    if panel.health <= 0.0 {
                        hits.push((panel.piece, car.velocity * CARRIED_ALONG));
                    }
                }
                if !hits.is_empty() {
                    broken.push((index, hits));
                }
            }
            // The last first: a structure that is gone moves those behind it.
            for (index, hits) in broken.into_iter().rev() {
                context.ports.telemetry.log(
                    Severity::Info,
                    "play",
                    &format!(
                        "a car at {speed:.0} m/s broke {} panels that a player had put up",
                        hits.len()
                    ),
                );
                self.break_panels(index, &hits, context);
            }
        }
    }

    /// Breaks the panels where a blast, as the pressure in kilopascals at a place, is too
    /// strong for them. Returns how many.
    pub(super) fn blast_panels(
        &mut self,
        kpa_at: &dyn Fn(DVec3) -> f64,
        outward: &dyn Fn(DVec3) -> Vec3,
        context: &mut ServerContext<'_>,
    ) -> u32 {
        let breaks_kpa = BREAKS_KPA * self.carpentry.rules.strength.max(1e-3);
        let mut count = 0;
        for index in (0..self.carpentry.structures.len()).rev() {
            let Some(structure) = self.carpentry.structures.get(index) else {
                continue;
            };
            let hits: Vec<(Piece, Vec3)> = structure
                .panels
                .iter()
                .filter(|panel| kpa_at(panel.lies.translation) >= breaks_kpa)
                .map(|panel| (panel.piece, outward(panel.lies.translation) * BLOWN_M_S))
                .collect();
            count += hits.len() as u32;
            self.break_panels(index, &hits, context);
        }
        count
    }

    /// A blow of a player at what has been built, along `heading_rad`, with what is in the
    /// hand, or with a sledgehammer when `is_sledge`. Returns whether it met any, and whether that broke.
    pub(super) fn beat_panel(
        &mut self,
        peer: PeerId,
        (heading_rad, is_sledge): (f64, bool),
        context: &mut ServerContext<'_>,
    ) -> Option<bool> {
        let player = self.players.get(&peer)?;
        let catalogue = &self.town.catalogue;
        let held = player.inventory.held(catalogue);
        let share = if is_sledge || held.is_some_and(|item| item.effect == Effect::Demolish) {
            SLEDGE_SHARE
        } else {
            HAND_SHARE * player.inventory.swing(catalogue).harm_times
        };
        let frame = LocalFrame::at(player.place);
        let ahead = frame.direction_to_world(heading_vector(heading_rad));
        // The nearest panel on the way of the blow, at the chest first.
        let met = |along_m: f64, height_m: f64| {
            let at = frame.origin + frame.up * height_m + ahead * along_m;
            self.carpentry
                .structures
                .iter()
                .enumerate()
                .find_map(|(index, structure)| {
                    let panel = structure
                        .panels
                        .iter()
                        .find(|panel| from_box_m(at, &panel.lies, panel.size_m).0 < BLOW_THICK_M)?;
                    Some((index, panel.piece))
                })
        };
        let steps = (BLOW_REACH_M / BLOW_THICK_M) as u32;
        let (index, piece) = BLOW_HEIGHTS_M.iter().find_map(|height_m| {
            (1..=steps).find_map(|step| met(f64::from(step) * BLOW_THICK_M, *height_m))
        })?;
        let share = share / self.carpentry.rules.strength.max(1e-3);
        let structure = self.carpentry.structures.get_mut(index)?;
        let panel = structure
            .panels
            .iter_mut()
            .find(|panel| panel.piece == piece)?;
        panel.health -= share;
        let (left, middle) = (panel.health, panel.lies.translation);
        self.noise
            .make(NoiseKind::Broke(Material::Wood), middle, HAMMER_J);
        if left > 1e-6 {
            return Some(false);
        }
        let off = (ahead.as_vec3() + frame.up.as_vec3() * 0.3) * 2.0;
        self.break_panels(index, &[(piece, off)], context);
        context
            .ports
            .telemetry
            .log(Severity::Info, "play", "a player knocked a panel to pieces");
        Some(true)
    }

    /// Places along every wall and ramp that somebody on foot would walk into, close enough
    /// to one another that nobody fits between.
    pub(super) fn boards(&self) -> Vec<Geodetic> {
        let structures = self.carpentry.structures.iter();
        let upright = structures
            .flat_map(|structure| &structure.panels)
            .filter(|panel| panel.piece.kind != PieceKind::Floor);
        let mut places = Vec::new();
        for panel in upright {
            for across in BOARD_SHARES {
                for along in BOARD_SHARES {
                    let on_panel = Vec3::new(panel.size_m.x * across, 0.0, panel.size_m.z * along);
                    let at =
                        panel.lies.translation + panel.lies.rotation.rotate(on_panel).as_dvec3();
                    places.push(Geodetic::from_ecef(at));
                }
            }
        }
        places
    }

    /// One tick of what is built: puts up what a save has, and tells how much there is.
    pub(super) fn step_carpentry(&mut self, context: &mut ServerContext<'_>) {
        for kept in std::mem::take(&mut self.carpentry.due) {
            let origin = Geodetic::new(kept.latitude_rad, kept.longitude_rad, kept.height_m);
            let grid = Grid::new(origin, kept.heading_rad);
            let most = self.carpentry.rules.most_panels.max(0.0) as usize;
            let mut pieces: Vec<Piece> = kept
                .panels
                .iter()
                .take(most)
                .filter_map(|bytes| Piece::read(*bytes))
                .collect();
            pieces.sort_unstable();
            pieces.dedup();
            let panels: Vec<Panel> = pieces
                .into_iter()
                .map(|piece| raise(&grid, piece, context))
                .collect();
            if !panels.is_empty() {
                self.carpentry.structures.push(Structure { grid, panels });
            }
        }
        let structures = &self.carpentry.structures;
        self.carpentry.watch.structures = structures.len();
        self.carpentry.watch.panels = structures.iter().map(|one| one.panels.len()).sum();
        context.world.insert_resource(self.carpentry.watch);
    }
}
