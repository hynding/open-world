//! Damage to the world.
//!
//! The trees and street lights near the players and their cars are given
//! trunks and posts to run into. A car that reaches one strikes it with the energy it was
//! carrying; the blow takes a share of the tree's strength, and a tree
//! with none left comes down as loose lengths of trunk and a crown, with
//! a stump where it stood; a street light comes down in one piece. What is not as built is written in a
//! [`DamageBook`] by tile and by the thing's place in the tile's list,
//! not in the tile itself, so it is still true when the tile has been
//! dropped and read again, and it is sent to every player and kept in
//! the session's [`SaveGame`].

mod by_hand;
mod by_shot;
mod inspected;
pub(super) mod solid;
pub(super) mod windfall;
pub(super) use by_shot::{Glass, PaneKey};
pub(super) use inspected::{foot_of, frame_of, meets_post, tells_of_post};

use super::PlayServer;
use super::bench::{Bench, BenchWay, by_bench};
use super::heard_of;
use super::ladders::Stem;
use super::noise::LANDS_IN_S;
use super::parts::Shed;
use super::treetops::Crown;
use crate::play::ground::BuiltWork;
use crate::play::near_tiles::NearTiles;
use crate::{ServerContext, spawn_replicated};
use ow_built::{
    BarrierKind, BuiltTile, Fitting, FittingKind, FittingPart, GeoPoint, Nearby, OutdoorKind,
    POST_RADIUS_M, Panel, Perch, Pile, RAIL_DEEP_M, StreetLight, TABLE_SEAT_OUT_M, Tree, TreeKind,
    dock_things, is_on_roof_of, panels, perch_in, pier_piles, room_thing, timber_poles, trunk_of,
};
use ow_destruction::{
    Condition, DamageBook, Debris, DebrisStage, DestructionRules, FireRules, Material, ObjectKey,
    ObjectKind, damage_from, energy_to_break_j, impact_energy_j, lengths,
};
use ow_entity::Entity;
use ow_geo::{GeoRect, Geodetic, LocalFrame, TileId};
use ow_math::{DVec3, Quat, Transform, Vec3};
use ow_port_net::{Delivery, PeerId};
use ow_port_physics::{BodyDesc, BodyId, BodyKind, ColliderDesc, PhysicsPort, Shape};
use ow_port_telemetry::Severity;
use ow_props::Broken;
use ow_session::{Appearance, Dents, NetId, PrimitiveShape};
use ow_sound::NoiseKind;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::iter;
use std::ops::Bound;

/// How far the foot of something may be from where it was for it to stand as it did, in metres.
const SAME_FOOT_M: f64 = 0.05;
/// How often the trees around the players are looked over, in ticks.
const LOOK_EVERY_TICKS: u64 = 10;
/// Trees this near a player or a car are given trunks, in metres.
const TRUNKS_WITHIN_M: f64 = 30.0;
/// Trunks this far from every player and car are taken away, in metres.
const TRUNKS_DROP_BEYOND_M: f64 = 45.0;
/// How near a car's side must come to a trunk to strike it, in metres:
/// a little more than a car covers in one tick at speed, so the blow is
/// counted with the speed the car had before the trunk stopped it.
const STRIKE_MARGIN_M: f64 = 0.45;
/// How far above and below its middle a car reaches, in metres.
const CAR_REACH_UP_DOWN_M: (f32, f32) = (1.0, 0.5);
/// How many lengths a felled trunk comes down in.
const TRUNK_LENGTHS: usize = 3;
/// The share of the car's speed the pieces of a felled tree leave with.
const PIECES_KEEP_SPEED: f32 = 0.5;
/// How fast a felled trunk's lengths are thrown upward, in metres per second.
const PIECES_LIFT_M_S: f32 = 1.5;
/// How fast a felled tree topples, in radians per second.
const TOPPLE_RAD_S: f32 = 1.2;
/// The crown that comes down is this share of the standing crown's radius:
/// the branches fold as they land.
const FALLEN_CROWN_SHARE: f32 = 0.5;
/// How heavy a fallen crown is for its size, in kilograms per cubic metre:
/// leaves and twigs with air between them.
const CROWN_DENSITY_KG_M3: f32 = 8.0;
/// The colour of bark.
const BARK_COLOR: [f32; 4] = [0.106, 0.065, 0.036, 1.0];
/// The colour of leaves.
const LEAF_COLOR: [f32; 4] = [0.05, 0.12, 0.03, 1.0];
/// The mass of a street light's post, in kilograms.
const POST_MASS_KG: f64 = 95.0;
/// The part of a post that has to give way for it to come down, in
/// kilograms: its foot is made to shear off when a car hits it at speed.
const POST_FOOT_KG: f64 = 35.0;
/// How fast something knocked off the pavement goes, as a share of the speed
/// of the car that struck it, how fast it is thrown up, in metres per second,
/// and how far ahead of where it stood it starts, in metres.
const FITTING_KEEP_SPEED: f32 = 1.2;
const FITTING_LIFT_M_S: f32 = 2.5;
const FITTING_AHEAD_M: f32 = 0.4;
/// How fast it goes off to one side, as a share of the same speed. Without
/// that a post stays before the car, which rides up on it.
const FITTING_ASIDE_SHARE: f32 = 0.3;
/// The most pieces it comes apart into.
const FITTING_PARTS: usize = 7;
/// How much faster or slower than the whole a piece of it may go, as a share, and how fast a
/// piece turns, in radians per second.
const FITTING_SCATTER: f64 = 0.25;
const FITTING_SPINS_RAD_S: f64 = 1.6;
/// Something struck slower than this is thrown up less, in metres per second.
const FITTING_LIFTED_FROM_M_S: f32 = 6.0;
/// What is heavier than this goes off the slower the heavier it is, as against a car of this
/// weight, both in kilograms.
const FITTING_LIGHT_KG: f64 = 150.0;
const FITTING_CAR_KG: f64 = 1500.0;
/// The slimmest and the widest that a thing along the street is to run
/// into where it is a post, as a radius in metres.
const FITTING_RADIUS_M: (f64, f64) = (0.06, 0.45);
/// The weight of what breaks when a square metre of fence or of hedge comes
/// down, in kilograms: its nails and thin boards, or its stems.
const FENCE_BREAKS_KG_M2: f64 = 3.0;
const HEDGE_BREAKS_KG_M2: f64 = 8.0;
/// The same for a garden wall, the mortar along its foot and at its ends: a
/// car straight at one goes through from about 12 m/s.
const WALL_BREAKS_KG_M2: f64 = 80.0;
/// The same for a guard rail, its posts and bolts: made to turn a car at an
/// angle aside, it gives way to one straight at it from about 25 m/s.
const RAIL_BREAKS_KG_M2: f64 = 37.0;
/// The most lengths a panel of fence, hedge or guard rail comes down in, and
/// how many a wall does, in how many rows.
const PANEL_LENGTHS: usize = 2;
const WALL_LENGTHS: usize = 4;
const WALL_ROWS: usize = 2;
/// How heavy a rail is for the box it is drawn as, in kilograms per cubic
/// metre: it is a thin sheet, bent into waves.
const RAIL_DENSITY_KG_M3: f32 = 180.0;
/// How finely a panel is looked along for a car against it, in metres.
const PANEL_LOOK_M: f64 = 0.4;
/// The radius of a timber pole, in metres.
const POLE_RADIUS_M: f64 = 0.14;
/// How much of a pile takes the blow, in metres of its length, and in how many
/// lengths one comes down.
const PILE_STRUCK_M: f64 = 2.5;
const PILE_LENGTHS: usize = 3;
/// The colour of a pile, long in the sea.
const PILE_COLOR: [f32; 4] = [0.07, 0.055, 0.042, 1.0];
/// The colour of a fence's boards.
const BOARD_COLOR: [f32; 4] = [0.254, 0.15, 0.077, 1.0];
/// The colour of a garden wall, and of a guard rail.
const WALL_COLOR: [f32; 4] = [0.617, 0.552, 0.445, 1.0];
const RAIL_COLOR: [f32; 4] = [0.305, 0.323, 0.342, 1.0];
/// The colour of a street light's post, and of its lamp.
const POST_COLOR: [f32; 4] = [0.107, 0.122, 0.127, 1.0];
const LAMP_COLOR: [f32; 4] = [0.49, 0.515, 0.503, 1.0];
/// The size of a lamp that has come off, in metres.
const LAMP_SIZE_M: Vec3 = Vec3::new(0.7, 0.12, 0.3);
/// How heavy a lamp is for its size, in kilograms per cubic metre.
const LAMP_DENSITY_KG_M3: f32 = 400.0;
/// Up to this heavy a foot or a trunk gives way to the push of the air as something
/// light does, in kilograms; heavier ones stand it so much better. A push this share of
/// what brings something down does nothing to it.
const BLOWN_KG: f64 = 80.0;
const BLOWN_LEAST: f64 = 0.15;
/// How often the session's save is brought up to date, in ticks.
const SAVE_EVERY_TICKS: u64 = 60;
/// Mixed into a tree's place to seed how its trunk is cut.
const FELLING_SALT: u64 = 0x0066_656c_6c69_6e67;

/// What the damage part of a session holds at the moment, kept as a
/// resource of the server's world for checks and tools to read.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DamageWatch {
    /// How many trees near the players have trunks to run into.
    pub trunks: usize,
    /// How many loose pieces of broken things are in the world.
    pub pieces: usize,
    /// How many trees have come down in this session.
    pub felled: u32,
    /// How many of those players brought down with an axe.
    pub felled_by_hand: u32,
    /// How many street lights have come down in this session.
    pub lights_down: u32,
    /// How many street lamps have been broken by something thrown or fired in
    /// this session.
    pub lamps_broken: u32,
    /// How many windows shots, blasts and earthquakes have broken.
    pub windows_broken: u32,
    /// How many shops have walls that let things through where their windows
    /// are broken.
    pub shops_open: usize,
    /// How many windows of houses and offices have holes in the walls where they were.
    pub panes_open: usize,
    /// How many benches, bins and other things along the streets have been
    /// knocked down in this session.
    pub fittings_down: u32,
    /// How many panels of wall, fence, hedge and guard rail have been knocked down in this
    /// session.
    pub panels_down: u32,
    /// How many timber poles have come down in this session.
    pub poles_down: u32,
    /// How many piles of piers have been broken in this session.
    pub piles_down: u32,
    /// How many holes have been knocked in walls in this session.
    pub breached: u32,
    /// How many things are on fire.
    pub burning: usize,
    /// How many things have burnt out.
    pub burnt_out: usize,
    /// The tiles of buildings and trees the session holds.
    pub tiles_held: Vec<TileId>,
}

/// Something that stands: its tile and what it is there.
pub(super) type StandingKey = (TileId, ObjectKey);

/// Whether it is a wild tree, which is kept under its cell: cells are finer
/// than any tile of the map.
/// Where the limbs of a wild tree begin, as a share of its height, and how far out somebody
/// sits, as a share of its crown and at most, in metres.
const WILD_LIMBS_AT: f64 = 0.36;
const WILD_OUT: (f64, f64) = (0.35, 1.4);
/// The lowest branch of one that is worth climbing to and the slimmest trunk that bears
/// somebody, in metres.
const WILD_LEAST_M: (f64, f64) = (2.0, 0.09);
/// The bark of wild trees.
const WILD_BARK: [f32; 4] = [0.12, 0.09, 0.065, 1.0];

/// Where in a wild tree somebody can sit, by its height, its crown and its trunk in metres.
fn wild_perch(height_m: f64, crown_m: f64, trunk_m: f64) -> Option<Perch> {
    let up_m = height_m * WILD_LIMBS_AT;
    (up_m >= WILD_LEAST_M.0 && trunk_m >= WILD_LEAST_M.1).then(|| Perch {
        up_m,
        out_m: (crown_m * WILD_OUT.0).min(WILD_OUT.1),
        bark: WILD_BARK,
    })
}

fn is_wild(key: &StandingKey) -> bool {
    key.0.level == ow_ecology::CELL_LEVEL
}

/// The things people sit on, given those of a kind: where each is and which way it faces.
fn as_benches<I: Iterator<Item = Bench>>(
    of_kind: impl Fn(FittingKind) -> I,
) -> impl Iterator<Item = Bench> {
    let tables = of_kind(FittingKind::PicnicTable).map(|table| {
        // On the seat on its near side, with the back to the table.
        let foot = by_bench(&table, TABLE_SEAT_OUT_M, 0.0);
        Bench { foot, ..table }
    });
    let cafes = of_kind(FittingKind::CafeTable).map(|table| Bench {
        way: BenchWay::Table,
        ..table
    });
    of_kind(FittingKind::Bench).chain(tables).chain(cafes)
}

/// A trunk as the thing along a street that is wanted, if it is one.
fn fitting_of(key: &StandingKey, trunk: &Trunk, wanted: FittingKind) -> Option<Bench> {
    match trunk.top {
        Top::Fitting(kind, heading_rad) if kind == wanted => Some(Bench {
            key: *key,
            foot: trunk.foot,
            heading_rad,
            way: BenchWay::Bench,
        }),
        _ => None,
    }
}

/// Two corners of a part of the map that are across from each other.
fn corners_of(rect: &GeoRect) -> [GeoPoint; 2] {
    [
        GeoPoint::new(rect.west_rad.to_degrees(), rect.south_rad.to_degrees()),
        GeoPoint::new(rect.east_rad.to_degrees(), rect.north_rad.to_degrees()),
    ]
}

/// What stands on a trunk or a post.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::play) enum Top {
    /// The crown of a tree, with its radius in metres.
    Crown(TreeKind, f64),
    /// The lamp of a street light, at the end of its arm so many metres east
    /// and north of the post.
    Lamp((f64, f64)),
    /// Nothing: it is one of the things that stand along a street, facing a
    /// compass direction in radians.
    Fitting(FittingKind, f64),
    /// Nothing: it is a length of wall, fence or hedge, whose foot is its middle.
    Panel(Side),
    /// The arm of a timber pole.
    Wires,
    /// The deck of a pier: it is a pile, whose sides are turned so far from east
    /// towards north, in radians.
    Deck(f64),
}

/// The shape of a panel of wall, fence, hedge or guard rail.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::play) struct Side {
    kind: BarrierKind,
    /// From its middle to its end on the level, in metres east and north.
    half_m: (f64, f64),
}

impl Side {
    fn half_long_m(self) -> f64 {
        self.half_m.0.hypot(self.half_m.1)
    }

    /// How its long side is turned from lying east, about the vertical.
    fn turned(self) -> Quat {
        Quat::from_rotation_y(self.half_m.1.atan2(self.half_m.0) as f32)
    }

    /// The weight of what must break for a panel so high to come down, in
    /// kilograms.
    fn breaking_kg(self, height_m: f64) -> f64 {
        let per_m2 = match self.kind {
            BarrierKind::Wall | BarrierKind::RetainingWall => WALL_BREAKS_KG_M2,
            BarrierKind::Fence => FENCE_BREAKS_KG_M2,
            BarrierKind::Hedge => HEDGE_BREAKS_KG_M2,
            BarrierKind::GuardRail => RAIL_BREAKS_KG_M2,
        };
        per_m2 * self.half_long_m() * 2.0 * height_m
    }

    /// What it is made of.
    fn material(self) -> Material {
        match self.kind {
            BarrierKind::Wall | BarrierKind::RetainingWall => Material::Masonry,
            BarrierKind::Fence => Material::Wood,
            BarrierKind::Hedge => Material::Plant,
            BarrierKind::GuardRail => Material::Steel,
        }
    }

    /// The word for it in a log line.
    fn words(self) -> &'static str {
        match self.kind {
            BarrierKind::Wall | BarrierKind::RetainingWall => "wall",
            BarrierKind::Fence => "fence",
            BarrierKind::Hedge => "hedge",
            BarrierKind::GuardRail => "guard rail",
        }
    }

    /// The colour of its pieces, how heavy they are for their size in
    /// kilograms per cubic metre, and how many rows and lengths it breaks
    /// into.
    fn pieces(self) -> ([f32; 4], f32, (usize, usize)) {
        let density_kg_m3 = self.material().density_kg_m3() as f32;
        match self.kind {
            BarrierKind::Wall | BarrierKind::RetainingWall => {
                (WALL_COLOR, density_kg_m3, (WALL_ROWS, WALL_LENGTHS))
            }
            BarrierKind::Fence => (BOARD_COLOR, density_kg_m3, (1, PANEL_LENGTHS)),
            BarrierKind::Hedge => (LEAF_COLOR, CROWN_DENSITY_KG_M3, (1, PANEL_LENGTHS)),
            BarrierKind::GuardRail => (RAIL_COLOR, RAIL_DENSITY_KG_M3, (1, PANEL_LENGTHS)),
        }
    }
}

impl Top {
    /// What it stands on is made of.
    fn material(self) -> Material {
        match self {
            Top::Crown(..) => Material::Plant,
            Top::Lamp(_) | Top::Fitting(..) => Material::Aluminium,
            Top::Panel(side) => side.material(),
            Top::Wires | Top::Deck(_) => Material::Wood,
        }
    }

    /// What it sounds like when something knocks against it.
    fn heard(self) -> Material {
        match self {
            Top::Fitting(kind, _) => heard_of::outdoors(kind),
            _ => self.material(),
        }
    }

    /// The word for the whole thing in a log line.
    pub(super) fn words(self) -> &'static str {
        match self {
            Top::Crown(..) => "tree",
            Top::Lamp(_) => "street light",
            Top::Fitting(kind, _) => kind.name(),
            Top::Panel(side) => side.words(),
            Top::Wires => "power pole",
            Top::Deck(_) => "pier pile",
        }
    }
}

/// Something on a post: its key in its tile, where its foot is and how
/// high that is, its radius, bare height and whole height, and what it is.
pub(in crate::play) type Post = (ObjectKey, (GeoPoint, f32), (f64, f64, f64), Top);

/// Those of a tile's street lights and of the other things along its streets.
pub(in crate::play) fn posts_of(lights: &[StreetLight], things: &[Fitting]) -> Vec<Post> {
    let lights = lights.iter().map(|light| {
        let height_m = f64::from(light.height_m);
        (
            ObjectKey::new(ObjectKind::Prop, light.number),
            (light.point, light.base_m),
            (POST_RADIUS_M, height_m, height_m),
            Top::Lamp(light.lamp_from_foot()),
        )
    });
    lights.chain(things.iter().map(fitting_post)).collect()
}

fn fitting_post(thing: &Fitting) -> Post {
    let (long, wide, high) = thing.kind.size_m();
    let radius_m = (long.max(wide) * 0.5).clamp(FITTING_RADIUS_M.0, FITTING_RADIUS_M.1);
    (
        ObjectKey::new(ObjectKind::Prop, thing.number),
        (thing.point, thing.base_m),
        (radius_m, high, high),
        Top::Fitting(thing.kind, thing.heading_rad),
    )
}

/// Something on a floating dock: its foot is as high over the sea as it says, and with it is
/// whether one can run into it.
pub(in crate::play) type Afloat = (Post, bool);

/// What stands in a tile: its trees, what is on a post, and what is on its floating docks.
type Stands<'a> = (TileId, &'a [Tree], &'a [Post], &'a [Afloat]);

/// What stands on a tile's floating docks.
pub(in crate::play) fn posts_afloat(tile: &BuiltTile) -> Vec<Afloat> {
    let things = dock_things(tile);
    let posts = things
        .iter()
        .map(|it| (fitting_post(&it.thing), it.is_solid));
    posts.collect()
}

/// Those of a tile's fences and railings and of the poles that hold its wires.
pub(in crate::play) fn posts_beside(tile: &BuiltTile) -> Vec<Post> {
    let sides = panels(tile).into_iter().map(panel_post);
    let poles = timber_poles(tile).map(|(number, pole)| {
        let height_m = f64::from(pole.height_m);
        (
            ObjectKey::new(ObjectKind::Prop, number),
            (pole.point, pole.base_m),
            (POLE_RADIUS_M, height_m, height_m),
            Top::Wires,
        )
    });
    let piles = pier_piles(tile).into_iter().map(pile_post);
    sides.chain(poles).chain(piles).collect()
}

fn pile_post(pile: Pile) -> Post {
    (
        ObjectKey::new(ObjectKind::Prop, pile.number),
        (pile.point, pile.foot_m),
        (pile.thick_m * 0.5, pile.long_m, pile.long_m),
        Top::Deck(pile.turned_rad),
    )
}

/// A panel as something that stands on its middle.
fn panel_post(panel: Panel) -> Post {
    let (from, to) = panel.ends;
    let place = |end: GeoPoint| Geodetic::from_degrees(end.latitude_deg, end.longitude_deg, 0.0);
    let far = LocalFrame::at(place(from.point)).to_local(place(to.point).to_ecef());
    let side = Side {
        kind: panel.kind,
        half_m: (far.x * 0.5, -far.z * 0.5),
    };
    let middle = GeoPoint::new(
        (from.point.longitude_deg + to.point.longitude_deg) * 0.5,
        (from.point.latitude_deg + to.point.latitude_deg) * 0.5,
    );
    let height_m = f64::from(panel.height_m);
    (
        ObjectKey::new(ObjectKind::Prop, panel.number),
        (middle, (from.height_m + to.height_m) * 0.5),
        (panel.kind.thick_m() * 0.5, height_m, height_m),
        Top::Panel(side),
    )
}

/// A standing tree or street light near enough to be run into.
struct Trunk {
    body: Option<BodyId>,
    /// Its foot.
    foot: Geodetic,
    /// Its foot in Earth-centred metres.
    foot_ecef: DVec3,
    /// The trunk's radius at the foot, in metres.
    radius_m: f64,
    /// The height of bare trunk or post, in metres.
    bare_m: f64,
    /// The whole height, in metres.
    height_m: f64,
    top: Top,
    /// Where somebody can sit in its crown.
    perch: Option<Perch>,
    /// For what stands on a floating dock, whether one can run into it: it goes up and down
    /// with the sea and is as long and as wide as it is drawn.
    afloat: Option<bool>,
}

impl Trunk {
    /// The mass that has to give way for it to come down, in kilograms:
    /// the trunk of a tree, the foot of a post.
    fn breaking_kg(&self) -> f64 {
        match self.top {
            Top::Crown(..) => {
                std::f64::consts::PI
                    * self.radius_m
                    * self.radius_m
                    * self.height_m
                    * self.top.material().density_kg_m3()
            }
            Top::Lamp(_) => POST_FOOT_KG,
            Top::Fitting(kind, _) => kind.breaking_kg(),
            Top::Panel(side) => side.breaking_kg(self.height_m),
            Top::Wires => {
                std::f64::consts::PI
                    * self.radius_m
                    * self.radius_m
                    * self.height_m
                    * Material::Wood.density_kg_m3()
            }
            Top::Deck(_) => {
                let across_m2 = 4.0 * self.radius_m * self.radius_m;
                across_m2 * self.height_m.min(PILE_STRUCK_M) * Material::Wood.density_kg_m3()
            }
        }
    }
}

impl Trunk {
    /// How much of a car's speed goes into it, in metres per second: all of
    /// it for a trunk or a post, and for a panel what is straight at it. A
    /// car that slides along a wall does it no harm.
    /// Something large, which a car comes up against `from` its side, counts as a panel does.
    fn struck_at_m_s(&self, velocity: Vec3, from: Option<Vec3>) -> f64 {
        let speed = f64::from(velocity.length());
        if let Some(into) = from {
            return f64::from(velocity.dot(into)).clamp(0.0, speed);
        }
        let Top::Panel(side) = self.top else {
            return speed;
        };
        let (east, north) = side.half_m;
        let frame = LocalFrame::at(self.foot);
        let across = frame.direction_to_world(DVec3::new(north, 0.0, east));
        let long_m = side.half_long_m().max(1e-6);
        (velocity.as_dvec3().dot(across) / long_m).abs().min(speed)
    }

    /// Whether it comes within a car: a box `half_wide` and `half_long`
    /// metres to each side of `middle`, turned by the inverse of `to_car`.
    fn is_reached(&self, middle: DVec3, to_car: Quat, half_wide: f64, half_long: f64) -> bool {
        if self.lies_flat() {
            return false;
        }
        let way = self.foot_ecef - middle;
        let panel_m = match self.top {
            Top::Panel(side) => side.half_long_m(),
            _ => 0.0,
        };
        if let Some(bulky) = self.bulky() {
            return bulky.is_reached(way, to_car, (half_wide, half_long), Vec3::ZERO);
        }
        let least_m = half_wide
            + half_long
            + (self.radius_m + STRIKE_MARGIN_M) * 2.0
            + self.bare_m
            + f64::from(CAR_REACH_UP_DOWN_M.0 + CAR_REACH_UP_DOWN_M.1)
            + panel_m * 2.0;
        // Nearly all of them are nowhere near, which takes the least to find out.
        if way.length_squared() > least_m * least_m {
            return false;
        }
        let foot = to_car * way.as_vec3();
        if foot.y >= CAR_REACH_UP_DOWN_M.0 || foot.y + self.bare_m as f32 <= -CAR_REACH_UP_DOWN_M.1
        {
            return false;
        }
        let legs = self.legs();
        let reach = if legs.is_some() {
            ow_built::CAR_WASH_LEG_HALF_M.1
        } else {
            self.radius_m
        } + STRIKE_MARGIN_M;
        let is_in = |at: Vec3| {
            f64::from(at.x.abs()) < half_wide + reach && f64::from(at.z.abs()) < half_long + reach
        };
        if let Some(heading_rad) = legs {
            let (sin, cos) = heading_rad.sin_cos();
            let aside = LocalFrame::at(self.foot).direction_to_world(DVec3::new(cos, 0.0, sin));
            let aside = to_car * (aside * ow_built::CAR_WASH_LEG_AT_M).as_vec3();
            return is_in(foot + aside) || is_in(foot - aside);
        }
        let Top::Panel(side) = self.top else {
            return is_in(foot);
        };
        let frame = LocalFrame::at(self.foot);
        let half = DVec3::new(side.half_m.0, 0.0, -side.half_m.1);
        let half = to_car * (frame.to_world(half) - frame.origin).as_vec3();
        let looks = (side.half_long_m() / PANEL_LOOK_M).ceil().max(1.0) as i32;
        (-looks..=looks).any(|look| is_in(foot + half * (look as f32 / looks as f32)))
    }

    /// For what stands on two legs that cars go between, the way it faces, as a compass
    /// direction in radians.
    fn legs(&self) -> Option<f64> {
        match self.top {
            Top::Fitting(FittingKind::Outdoor(OutdoorKind::CarWashArch), heading_rad) => {
                Some(heading_rad)
            }
            _ => None,
        }
    }

    /// How far to the right of its middle each of its solid parts is, in metres.
    fn parts_at_m(&self) -> &'static [f32] {
        const LEGS_M: [f32; 2] = [
            -ow_built::CAR_WASH_LEG_AT_M as f32,
            ow_built::CAR_WASH_LEG_AT_M as f32,
        ];
        match self.legs() {
            Some(_) => &LEGS_M,
            None => &[0.0],
        }
    }

    /// The solid shape of it or of each of its parts, turned as given about its middle.
    fn shape(&self) -> (Shape, Quat) {
        if let Some(heading_rad) = self.legs() {
            let (wide_m, deep_m) = ow_built::CAR_WASH_LEG_HALF_M;
            return (
                Shape::Cuboid {
                    half_extents_m: DVec3::new(wide_m, self.bare_m * 0.5, deep_m).as_vec3(),
                },
                Quat::from_rotation_y(-heading_rad as f32),
            );
        }
        match self.top {
            Top::Panel(side) => (
                Shape::Cuboid {
                    half_extents_m: Vec3::new(
                        side.half_long_m() as f32,
                        (self.bare_m * 0.5) as f32,
                        self.radius_m as f32,
                    ),
                },
                side.turned(),
            ),
            Top::Deck(turned_rad) => (
                Shape::Cuboid {
                    half_extents_m: Vec3::new(
                        self.radius_m as f32,
                        (self.bare_m * 0.5) as f32,
                        self.radius_m as f32,
                    ),
                },
                Quat::from_rotation_y(turned_rad as f32),
            ),
            Top::Fitting(kind, heading_rad) if self.afloat.is_some() => {
                let (long_m, deep_m, high_m) = kind.size_m();
                (
                    Shape::Cuboid {
                        half_extents_m: DVec3::new(long_m, high_m, deep_m).as_vec3() * 0.5,
                    },
                    Quat::from_rotation_y(-heading_rad as f32),
                )
            }
            _ => (
                Shape::Capsule {
                    half_height_m: (self.bare_m * 0.5 - self.radius_m).max(0.05) as f32,
                    radius_m: self.radius_m as f32,
                },
                Quat::IDENTITY,
            ),
        }
    }
}

/// How long a piece goes on moving in the water before it may be cleared away like one
/// that lies still, in seconds.
const AFLOAT_S: f64 = 120.0;

/// What a piece of a material looks like, for those that have a look of their own.
fn broken_of(material: Material) -> Option<Broken> {
    Some(match material {
        Material::Glass => Broken::Glass,
        Material::Concrete => Broken::Concrete,
        Material::Masonry => Broken::Brick,
        Material::Steel | Material::Aluminium => Broken::Metal,
        Material::Wood => Broken::Timber,
        Material::Plastic => Broken::Plastic,
        Material::Plant => Broken::Leaves,
        Material::Fabric | Material::Rope | Material::Soil => return None,
    })
}

/// A loose piece of something broken.
struct PieceUnit {
    /// What it was part of, where that can be put together again.
    of: Option<StandingKey>,
    body: Option<BodyId>,
    material: Material,
    /// What it was a part of sounds like, where that is not what all of its kind do.
    heard: Option<FittingKind>,
    entity: Entity,
    life: Debris,
    /// How it sits in the water, and whether it does.
    loose: Option<ow_nature::Loose>,
    afloat: bool,
    /// Whether nobody walks through it where it has come to rest.
    is_large: bool,
}

/// The damage done in a session and the things it has left lying about.
pub(super) struct Damage {
    pub(super) walls: super::breach::Walls,
    pub(super) rules: DestructionRules,
    pub(super) fire_rules: FireRules,
    pub(super) book: DamageBook,
    /// How many times fire has been stepped.
    pub(super) fire_steps: u64,
    /// How many things were burning and how many had burnt out when the
    /// log was last told.
    pub(super) fire_told: (usize, usize),
    trunks: BTreeMap<StandingKey, Trunk>,
    /// Which of the things along the streets each body is.
    by_body: BTreeMap<BodyId, StandingKey>,
    /// The large things that stand near the players, as they were last looked for.
    large: Vec<solid::Large>,
    /// The kinds of large things whose shape is known.
    shapes: solid::Shapes,
    pieces: VecDeque<PieceUnit>,
    /// The cars that are against a trunk: a car strikes once each time it
    /// arrives, not once a tick.
    against: BTreeSet<(usize, StandingKey)>,
    /// The boats that are against a pile, by their numbers.
    rammed: BTreeSet<(NetId, StandingKey)>,
    /// How fast each car was going a tick ago, in metres per second.
    car_velocity: Vec<Vec3>,
    ticks: u64,
    /// The change of the book each player was last sent.
    told: BTreeMap<PeerId, u64>,
    /// How many trees have come down in this session.
    pub(super) felled: u32,
    /// How many of those players brought down with an axe.
    felled_by_hand: u32,
    /// How many street lights have come down in this session.
    pub(super) lights_down: u32,
    /// How many street lamps something thrown or fired has broken.
    lamps_broken: u32,
    pub(super) windows_broken: u32,
    /// How many windows of houses and offices are broken.
    panes_broken: usize,
    /// The feet of the hydrants that have come off since they were last looked at.
    pub(super) hydrants_off: Vec<Geodetic>,
    pub(super) fittings_down: u32,
    panels_down: u32,
    pub(super) poles_down: u32,
    piles_down: u32,
}

impl Damage {
    pub(super) fn new(rules: DestructionRules, fire_rules: FireRules, book: DamageBook) -> Self {
        let panes_broken = book.windows();
        Self {
            walls: super::breach::Walls::default(),
            rules,
            fire_rules,
            book,
            fire_steps: 0,
            fire_told: (0, 0),
            trunks: BTreeMap::new(),
            by_body: BTreeMap::new(),
            large: Vec::new(),
            shapes: solid::Shapes::default(),
            pieces: VecDeque::new(),
            against: BTreeSet::new(),
            car_velocity: Vec::new(),
            ticks: 0,
            told: BTreeMap::new(),
            felled: 0,
            felled_by_hand: 0,
            lights_down: 0,
            lamps_broken: 0,
            windows_broken: 0,
            panes_broken,
            fittings_down: 0,
            hydrants_off: Vec::new(),
            panels_down: 0,
            poles_down: 0,
            piles_down: 0,
            rammed: BTreeSet::new(),
        }
    }

    pub(super) fn tree_key(index: u32) -> ObjectKey {
        ObjectKey::new(ObjectKind::Tree, index)
    }

    /// Gives trunks to the standing trees and street lights near `places` and takes away
    /// the trunks that are near none of them. Nothing is put where one of
    /// `cars` stands, which it would throw over: each is where its middle is,
    /// the inverse of how it is turned, and half its width and length in
    /// metres. What floats on a dock is where the sea has it, `sea_m` metres above the
    /// ellipsoid.
    fn look(
        &mut self,
        places: &[Geodetic],
        (tiles, sea_m): (&[Stands<'_>], f64),
        cars: &[(DVec3, Quat, (f64, f64))],
        physics: &mut dyn PhysicsPort,
    ) {
        let solid = physics.capabilities().collisions;
        let spots: Vec<DVec3> = places.iter().map(Geodetic::to_ecef).collect();
        let nearest = |at: DVec3| {
            spots
                .iter()
                .map(|spot| spot.distance(at))
                .fold(f64::INFINITY, f64::min)
        };
        // Those of one tile come one after the other, and few of the places are near it.
        let keeps = |place: &Geodetic| NearTiles::new(*place, TRUNKS_DROP_BEYOND_M);
        let keeps: Vec<NearTiles> = places.iter().map(keeps).collect();
        let mut by: (Option<TileId>, Vec<DVec3>) = (None, Vec::new());
        let mut is_by_one = |tile: TileId, at: DVec3| {
            if by.0 != Some(tile) {
                let near = keeps.iter().zip(&spots).filter(|(near, _)| near.has(tile));
                by = (Some(tile), near.map(|(_, spot)| *spot).collect());
            }
            let mut spots = by.1.iter();
            spots.any(|spot| spot.distance(at) <= TRUNKS_DROP_BEYOND_M)
        };
        let far: Vec<StandingKey> = self
            .trunks
            .iter()
            .filter(|(key, trunk)| {
                !is_by_one(key.0, trunk.foot_ecef)
                    // Wild plants can be switched off.
                    || is_wild(key) && !tiles.iter().any(|(tile, ..)| *tile == key.0)
            })
            .map(|(key, _)| *key)
            .collect();
        for key in far {
            self.drop_trunk(key, physics);
        }
        for (tile, trees, posts, afloat) in tiles {
            // A tile none of whose corners or middle is in reach has no
            // tree in reach either; its trees are not looked at one by one.
            let bounds = tile.bounds();
            let reach_rad = (TRUNKS_WITHIN_M + 1.0) / super::EARTH_RADIUS_M;
            let wide = bounds.expanded(reach_rad / bounds.center().latitude_rad.cos().max(0.01));
            if !places
                .iter()
                .any(|place| wide.contains(place.latitude_rad, place.longitude_rad))
            {
                continue;
            }
            let squares = places
                .iter()
                .map(|place| Nearby::new(*place, TRUNKS_WITHIN_M));
            let squares: Vec<Nearby> = squares
                .filter(|near| near.may_meet(&corners_of(&wide)))
                .collect();
            let grown = trees;
            let trees = trees.iter().enumerate().filter_map(|(index, tree)| {
                let (radius_m, bare_m) = trunk_of(tree)?;
                Some((
                    Self::tree_key(index as u32),
                    (tree.point, tree.base_m),
                    (radius_m, bare_m, f64::from(tree.height_m)),
                    Top::Crown(tree.kind(), f64::from(tree.crown_radius_m)),
                ))
            });
            let ashore = trees.chain(posts.iter().copied()).map(|post| (post, None));
            let afloat = afloat
                .iter()
                .map(|(post, is_solid)| (*post, Some(*is_solid)));
            for (post, afloat) in ashore.chain(afloat) {
                let (object, (point, base_m), (radius_m, bare_m, height_m), top) = post;
                if !squares.iter().any(|near| near.has(point)) {
                    continue;
                }
                let key = (*tile, object);
                let under_m = afloat.map_or(0.0, |_| sea_m);
                let foot = Geodetic::from_degrees(
                    point.latitude_deg,
                    point.longitude_deg,
                    under_m + f64::from(base_m),
                );
                let foot_ecef = foot.to_ecef();
                let has_moved = |trunk: &Trunk| trunk.foot_ecef.distance(foot_ecef) > SAME_FOOT_M;
                if afloat.is_some() && self.trunks.get(&key).is_some_and(has_moved) {
                    // The sea has lifted it or let it down.
                    self.drop_trunk(key, physics);
                }
                if nearest(foot_ecef) > TRUNKS_WITHIN_M
                    || self.trunks.contains_key(&key)
                    || self.book.condition(*tile, object).is_destroyed()
                    || matches!(top, Top::Fitting(kind, _) if !self.shapes.has(kind))
                {
                    continue;
                }
                let mut trunk = Trunk {
                    body: None,
                    foot,
                    foot_ecef,
                    radius_m,
                    bare_m,
                    height_m,
                    top,
                    perch: match top {
                        Top::Crown(_, crown_m) if is_wild(&key) => {
                            wild_perch(height_m, crown_m, radius_m)
                        }
                        Top::Crown(..) => (grown.get(object.index as usize)).and_then(perch_in),
                        _ => None,
                    },
                    afloat,
                };
                if cars.iter().any(|(middle, to_car, half_m)| {
                    trunk.is_reached(*middle, *to_car, half_m.0, half_m.1)
                }) || trunk.holds_any(&spots)
                {
                    continue;
                }
                trunk.body = (solid && afloat != Some(false) && !trunk.lies_flat())
                    .then(|| {
                        let frame = LocalFrame::at(Geodetic::new(
                            foot.latitude_rad,
                            foot.longitude_rad,
                            foot.height_m + bare_m * 0.5,
                        ));
                        let (turned, parts) = trunk.solid_parts();
                        let transform = Transform::from_translation(frame.origin)
                            .with_rotation(frame.orientation().as_quat() * turned);
                        let body = physics
                            .create_body(BodyDesc::new(BodyKind::Static, transform))
                            .ok()?;
                        let mut parts = parts.into_iter();
                        let is_solid = parts.all(|part| physics.add_collider(body, part).is_ok());
                        if is_solid {
                            Some(body)
                        } else {
                            let _ = physics.remove_body(body);
                            None
                        }
                    })
                    .flatten();
                if let (Some(body), Top::Fitting(..)) = (trunk.body, trunk.top) {
                    self.by_body.insert(body, key);
                }
                self.trunks.insert(key, trunk);
            }
        }
    }

    /// Takes away a tree's trunk when the tree is no longer something
    /// to run into.
    pub(super) fn forget_trunk(&mut self, key: (TileId, u32), physics: &mut dyn PhysicsPort) {
        let _ = self.drop_trunk((key.0, Self::tree_key(key.1)), physics);
    }

    /// Lets go of what somebody could run into in a tile and that does not stand any more where
    /// it did.
    pub(super) fn keep_standing(
        &mut self,
        tile: &BuiltTile,
        worked: &BuiltWork,
        physics: &mut dyn PhysicsPort,
    ) {
        let trees = (0_u32..).zip(&tile.trees).filter(|(_, it)| !it.is_gone());
        let trees = trees.map(|(index, tree)| (Self::tree_key(index), (tree.point, tree.base_m)));
        let posts = worked.posts.iter().map(|(key, foot, ..)| (*key, *foot));
        let stands: BTreeMap<ObjectKey, (GeoPoint, f32)> = trees.chain(posts).collect();
        let gone: Vec<StandingKey> = (self.trunks.iter())
            .filter(|((of, _), _)| *of == tile.id)
            .filter(|((_, key), trunk)| {
                if trunk.afloat.is_some() {
                    return !worked.afloat.iter().any(|(post, _)| post.0 == *key);
                }
                let foot = stands.get(key).map(|(point, base_m)| {
                    let (north, east) = (point.latitude_deg, point.longitude_deg);
                    Geodetic::from_degrees(north, east, f64::from(*base_m)).to_ecef()
                });
                foot.is_none_or(|foot| foot.distance(trunk.foot_ecef) > SAME_FOOT_M)
            })
            .map(|(key, _)| *key)
            .collect();
        for key in gone {
            self.drop_trunk(key, physics);
        }
    }

    fn drop_trunk(&mut self, key: StandingKey, physics: &mut dyn PhysicsPort) -> Option<Trunk> {
        let trunk = self.trunks.remove(&key)?;
        if let Some(body) = trunk.body {
            self.by_body.remove(&body);
            let _ = physics.remove_body(body);
        }
        self.against.retain(|(_, against)| *against != key);
        Some(trunk)
    }

    /// The map's trees that stand near the players, each with where its foot is, in
    /// Earth-centred metres. Wild trees are not among them.
    pub(super) fn planted(&self) -> impl Iterator<Item = (StandingKey, DVec3)> + '_ {
        self.trunks
            .iter()
            .filter(|(key, trunk)| matches!(trunk.top, Top::Crown(..)) && !is_wild(key))
            .map(|(key, trunk)| (*key, trunk.foot_ecef))
    }

    /// The trunks of the trees that stand near the players.
    pub(super) fn stems(&self) -> impl Iterator<Item = Stem> + '_ {
        self.trunks
            .values()
            .filter(|trunk| matches!(trunk.top, Top::Crown(..)))
            .map(|trunk| Stem {
                foot: trunk.foot_ecef,
                radius_m: trunk.radius_m,
                bare_m: trunk.bare_m,
                crown_m: trunk.perch.map(|perch| perch.up_m),
            })
    }

    /// The trees near the players that somebody can sit in.
    pub(super) fn crowns(&self) -> impl Iterator<Item = Crown> + '_ {
        self.trunks.iter().filter_map(|(key, trunk)| {
            Some(Crown {
                key: *key,
                foot: trunk.foot_ecef,
                radius_m: trunk.radius_m,
                perch: trunk.perch?,
            })
        })
    }

    /// The things of the map near the players that somebody works on or a machine could lift,
    /// each with what it is, its foot in Earth-centred metres and the compass direction it
    /// faces, in radians. What floats on a dock is not among them.
    pub(super) fn outdoors(
        &self,
    ) -> impl Iterator<Item = (StandingKey, OutdoorKind, DVec3, f64)> + '_ {
        self.trunks
            .iter()
            .filter_map(|(key, trunk)| match trunk.top {
                Top::Fitting(FittingKind::Outdoor(kind), heading_rad) if trunk.afloat.is_none() => {
                    Some((*key, kind, trunk.foot_ecef, heading_rad))
                }
                _ => None,
            })
    }

    /// Takes a thing of the map from where it stands, as if it had been broken, and gives what
    /// it was; see [`Self::outdoors`].
    pub(super) fn take_away(
        &mut self,
        key: StandingKey,
        physics: &mut dyn PhysicsPort,
    ) -> Option<(OutdoorKind, DVec3, f64)> {
        let (_, kind, foot, heading_rad) = self.outdoors().find(|(of, ..)| *of == key)?;
        let mut condition = self.book.condition(key.0, key.1);
        condition.hit(1.0);
        self.book.set(key.0, key.1, condition);
        self.drop_trunk(key, physics)?;
        Some((kind, foot, heading_rad))
    }

    /// The benches that stand near the players.
    pub(super) fn benches(&self) -> impl Iterator<Item = Bench> + '_ {
        as_benches(|kind| self.of_kind(kind))
    }

    /// Those of them that may be within so many metres of a place.
    pub(super) fn benches_near(
        &self,
        at: Geodetic,
        within_m: f64,
    ) -> impl Iterator<Item = Bench> + '_ {
        as_benches(move |kind| self.of_kind_near(kind, at, within_m))
    }

    /// The things of one kind along the streets near the players: where each is and which way
    /// it faces.
    pub(super) fn of_kind(&self, wanted: FittingKind) -> impl Iterator<Item = Bench> + '_ {
        let trunks = self.trunks.iter();
        trunks.filter_map(move |(key, trunk)| fitting_of(key, trunk, wanted))
    }

    /// Those of them that may be within so many metres of a place.
    pub(super) fn of_kind_near(
        &self,
        wanted: FittingKind,
        at: Geodetic,
        within_m: f64,
    ) -> impl Iterator<Item = Bench> + '_ {
        let trunks = self.trunks_near(at, within_m);
        trunks.filter_map(move |(key, trunk)| fitting_of(key, trunk, wanted))
    }

    /// The trunks that may be within so many metres of a place, in the order of their keys. Those
    /// of the tiles in between are not looked at.
    fn trunks_near(
        &self,
        at: Geodetic,
        within_m: f64,
    ) -> impl Iterator<Item = (&StandingKey, &Trunk)> {
        let near = NearTiles::new(at, within_m);
        let next = |after: Bound<StandingKey>| {
            let mut rest = self.trunks.range((after, Bound::Unbounded));
            rest.next().map(|((tile, _), _)| *tile)
        };
        let tiles = iter::successors(next(Bound::Unbounded), move |tile| {
            next(Bound::Excluded((*tile, ObjectKey::LAST)))
        });
        tiles.filter(move |tile| near.has(*tile)).flat_map(|tile| {
            self.trunks
                .range((tile, ObjectKey::FIRST)..=(tile, ObjectKey::LAST))
        })
    }

    /// How many of the map's trees and street things near the players can
    /// be run into. Wild trees are not counted.
    pub(super) fn trunk_count(&self) -> usize {
        self.trunks.keys().filter(|key| !is_wild(key)).count()
    }

    /// The solid wild trees: each one's foot and its trunk's radius in
    /// metres.
    pub(super) fn wild_trunks(&self) -> Vec<(Geodetic, f64)> {
        self.trunks
            .iter()
            .filter(|(key, trunk)| is_wild(key) && trunk.body.is_some())
            .map(|(_, trunk)| (trunk.foot, trunk.radius_m))
            .collect()
    }

    /// What each body of what stands or lies loose is made of.
    pub(super) fn bodies(&self) -> impl Iterator<Item = (BodyId, Material)> {
        let trunks = self.trunks.values();
        trunks
            .filter_map(|trunk| Some((trunk.body?, trunk.top.heard())))
            .chain(self.pieces.iter().filter_map(|piece| {
                let heard = piece.heard.map_or(piece.material, heard_of::outdoors);
                Some((piece.body?, heard))
            }))
    }

    /// The bodies of what is large enough to have a sound of its own as it goes over or is run
    /// into, and that sound.
    pub(super) fn large_bodies(&self) -> impl Iterator<Item = (BodyId, NoiseKind)> {
        let standing = self.trunks.values().filter_map(|trunk| match trunk.top {
            Top::Fitting(kind, _) => Some((trunk.body?, kind)),
            _ => None,
        });
        let lying = self.pieces.iter();
        let lying = lying.filter_map(|piece| Some((piece.body?, piece.heard?)));
        standing
            .chain(lying)
            .filter_map(|(body, kind)| Some((body, heard_of::goes_over(kind)?)))
    }

    /// Takes away the loose pieces with these bodies, which something heavy has crushed.
    pub(super) fn crush(&mut self, bodies: &[BodyId], context: &mut ServerContext<'_>) {
        self.pieces.retain(|piece| {
            let is_crushed = piece.body.is_some_and(|body| bodies.contains(&body));
            if is_crushed {
                context.world.despawn(piece.entity);
            }
            !is_crushed
        });
        for body in bodies {
            let _ = context.ports.physics.remove_body(*body);
        }
    }

    /// The bodies of what lies about.
    pub(super) fn loose(&self) -> impl Iterator<Item = BodyId> {
        self.pieces.iter().filter_map(|piece| piece.body)
    }

    /// Brings down what the push of the air is too much for. `push` says how hard it is
    /// at a place in Earth-centred metres, against what brings down something light, and
    /// how fast it throws things there, in metres per second. Returns how many things
    /// came down, and whether a pole with wires was among them.
    pub(super) fn blown_down(
        &mut self,
        push: &dyn Fn(DVec3) -> (f64, Vec3),
        context: &mut ServerContext<'_>,
    ) -> u32 {
        let reached: Vec<(StandingKey, f64, Vec3)> = self
            .trunks
            .iter()
            .filter_map(|(key, trunk)| {
                let (share, velocity) = push(trunk.foot_ecef);
                let share = share * (BLOWN_KG / trunk.breaking_kg().max(BLOWN_KG));
                (share >= BLOWN_LEAST).then_some((*key, share, velocity))
            })
            .collect();
        let mut down = 0;
        for (key, share, velocity) in reached {
            let mut condition: Condition = self.book.condition(key.0, key.1);
            let is_down = condition.hit(share);
            self.book.set(key.0, key.1, condition);
            if is_down && let Some(trunk) = self.drop_trunk(key, context.ports.physics.as_mut()) {
                self.fell(key, &trunk, velocity, context);
                down += 1;
            }
        }
        down
    }

    /// Brings down something that stands in a tile, whether or not anybody is near.
    pub(super) fn let_fall(
        &mut self,
        tile: TileId,
        object: ObjectKey,
        context: &mut ServerContext<'_>,
    ) {
        let mut condition = self.book.condition(tile, object);
        if condition.is_destroyed() {
            return;
        }
        condition.hit(1.0);
        self.book.set(tile, object, condition);
        let key = (tile, object);
        if let Some(trunk) = self.drop_trunk(key, context.ports.physics.as_mut()) {
            self.fell(key, &trunk, Vec3::ZERO, context);
        }
    }

    /// Has a building of a tile, with its windows and what stands on its roof, be as it was
    /// built.
    pub(super) fn rebuild(&mut self, tile: TileId, building: u32) {
        let of_it = |key: &ObjectKey| match key.as_window() {
            Some((of, _)) => of == building,
            None => match key.kind {
                ObjectKind::Building => key.index == building,
                ObjectKind::Prop => {
                    is_on_roof_of(building, key.index)
                        || room_thing(key.index).is_some_and(|(of, _)| of == building)
                }
                _ => false,
            },
        };
        let damage = self.book.tile(tile);
        let keys = damage.map(|damage| damage.iter().map(|(key, _)| key).filter(of_it));
        let keys: Vec<ObjectKey> = keys.map_or_else(Vec::new, Iterator::collect);
        for key in keys {
            let is_pane = key.kind == ObjectKind::Window;
            self.panes_broken -= usize::from(is_pane).min(self.panes_broken);
            self.book.set(tile, key, Condition::AS_BUILT);
        }
    }

    /// What the record says of a building of a tile, or of something in one of its rooms, by its
    /// number: see [`room_thing`].
    pub(super) fn room_record(&self, tile: TileId, number: u32) -> u64 {
        let kind = match room_thing(number) {
            Some(_) => ObjectKind::Prop,
            None => ObjectKind::Building,
        };
        self.book
            .condition(tile, ObjectKey::new(kind, number))
            .record()
    }

    /// Counts the broken windows afresh.
    pub(super) fn count_panes(&mut self) {
        self.panes_broken = self.book.windows();
    }

    /// How many loose pieces are lying about or still falling.
    pub(super) fn piece_count(&self) -> usize {
        self.pieces.len()
    }

    /// Puts one loose piece into the world, made of a material and as heavy
    /// for its size as said, in kilograms per cubic metre.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn throw(
        &mut self,
        context: &mut ServerContext<'_>,
        transform: Transform,
        shape: Shape,
        look: (PrimitiveShape, Vec3, [f32; 4]),
        (material, density_kg_m3): (Material, f32),
        velocity: Vec3,
        spin: Vec3,
    ) {
        let (drawn, size, color) = look;
        let drawn = match (drawn, broken_of(material)) {
            // What is said to be a box is a piece of its material.
            (PrimitiveShape::Cuboid, Some(broken)) => PrimitiveShape::Broken(broken),
            _ => drawn,
        };
        let look = Appearance::Primitive {
            shape: drawn,
            size,
            color,
        };
        let made_of = (material, density_kg_m3);
        self.throw_look(context, transform, shape, look, made_of, velocity, spin);
    }

    /// The same for a piece that looks like anything else.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn throw_look(
        &mut self,
        context: &mut ServerContext<'_>,
        transform: Transform,
        shape: Shape,
        look: Appearance,
        (material, density_kg_m3): (Material, f32),
        velocity: Vec3,
        spin: Vec3,
    ) {
        let mut part = ColliderDesc::new(shape.clone());
        part.density_kg_m3 = density_kg_m3;
        let whole = (vec![part], shape);
        self.throw_parts_of(context, transform, whole, look, material, (velocity, spin));
    }

    /// The same for one that is solid as several parts; in the water it sits as `floats` does.
    fn throw_parts_of(
        &mut self,
        context: &mut ServerContext<'_>,
        transform: Transform,
        (parts, floats): (Vec<ColliderDesc>, Shape),
        look: Appearance,
        material: Material,
        (velocity, spin): (Vec3, Vec3),
    ) {
        let physics = context.ports.physics.as_mut();
        let mut desc = BodyDesc::new(BodyKind::Dynamic, transform);
        desc.linear_velocity = velocity;
        desc.angular_velocity = spin;
        desc.angular_damping = 0.6;
        let is_large = parts.len() > 1;
        let body = physics.create_body(desc).ok().and_then(|body| {
            let is_solid = parts.into_iter().all(|mut part| {
                part.friction = 0.8;
                physics.add_collider(body, part).is_ok()
            });
            if is_solid {
                return Some(body);
            }
            let _ = physics.remove_body(body);
            None
        });
        let loose = body.and_then(|body| super::adrift::sits_as(&floats, body, physics));
        let (entity, _) = spawn_replicated(context.world, transform, look);
        self.pieces.push_back(PieceUnit {
            of: None,
            body,
            material,
            heard: None,
            entity,
            life: Debris::new(),
            loose,
            afloat: false,
            is_large,
        });
    }

    /// Pushes what lies about up with `lift_n` newtons where it is over a place, within
    /// so many metres of its middle and so many metres up.
    pub(super) fn lift_pieces(
        &self,
        frame: LocalFrame,
        (within_m, high_m): (f64, f64),
        lift_n: f64,
        physics: &mut dyn PhysicsPort,
    ) {
        let up = frame.up.as_vec3() * lift_n as f32;
        for body in self.pieces.iter().filter_map(|piece| piece.body) {
            let Ok(state) = physics.body_state(body) else {
                continue;
            };
            let at = frame.to_local(state.transform.translation);
            if at.x.hypot(at.z) < within_m && (0.0..high_m).contains(&at.y) {
                let _ = physics.apply_force(body, up);
            }
        }
    }

    /// Brings a tree or a street light down: the trunk in lengths and the
    /// crown, or the post and the lamp, moving the way the car that felled
    /// it was going.
    fn fell(
        &mut self,
        key: StandingKey,
        trunk: &Trunk,
        struck_at: Vec3,
        context: &mut ServerContext<'_>,
    ) {
        let frame = LocalFrame::at(trunk.foot);
        let rotation = frame.orientation().as_quat();
        let up = frame.up.as_vec3();
        let along = struck_at - up * struck_at.dot(up);
        let way = along.normalize_or(Vec3::ZERO);
        let velocity = along * PIECES_KEEP_SPEED + up * PIECES_LIFT_M_S;
        let spin = up.cross(way) * TOPPLE_RAD_S;
        let seed = FELLING_SALT
            ^ (u64::from(key.0.x) << 32 | u64::from(key.0.y))
            ^ u64::from(key.1.index).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        let across = (trunk.radius_m * 2.0) as f32;
        let whole = Vec3::new(across, trunk.bare_m as f32, across);
        if let Top::Fitting(kind, heading_rad) = trunk.top {
            // Something light goes off ahead of the car that hit it, and to
            // one side, rather than under it.
            let mut rng = ow_math::SeededRng::new(seed);
            let aside = if rng.range(0.0, 1.0) < 0.5 {
                -FITTING_ASIDE_SHARE
            } else {
                FITTING_ASIDE_SHARE
            };
            let lift = FITTING_LIFT_M_S * (along.length() / FITTING_LIFTED_FROM_M_S).min(1.0);
            let slowed = ((FITTING_CAR_KG + FITTING_LIGHT_KG) / (FITTING_CAR_KG + kind.mass_kg()))
                .min(1.0) as f32;
            let velocity =
                (along * FITTING_KEEP_SPEED + up.cross(along) * aside + up * lift) * slowed;
            let spin = spin * slowed;
            let turned = rotation * Quat::from_rotation_y(-heading_rad as f32);
            let already = self.pieces.len();
            let bulks = trunk.bulky().map_or(&[][..], |bulky| bulky.bulks);
            // What stays whole looks as it did where it stood.
            let look = kind.look(key.1.index).filter(|_| kind.holds_together());
            let parts = look.map_or_else(
                || kind.parts(FITTING_PARTS),
                |(_, color)| {
                    vec![FittingPart {
                        color,
                        ..kind.whole()
                    }]
                },
            );
            let model = look.map(|(model, _)| model);
            for part in parts {
                let (long, deep, high) = part.size_m;
                let size = Vec3::new(long as f32, high as f32, deep as f32);
                // None of it starts in the ground it was let into.
                let (ahead, right, up_m) = part.middle_m;
                let middle = Vec3::new(right as f32, up_m.max(high * 0.5) as f32, -ahead as f32);
                let at = frame.origin + (turned * middle + way * FITTING_AHEAD_M).as_dvec3();
                let [red, green, blue] = part.color.map(|value| {
                    let value = f32::from(value) / 255.0;
                    value * value
                });
                let share = rng.range(1.0 - FITTING_SCATTER, 1.0 + FITTING_SCATTER) as f32;
                let turns = rng.range(-FITTING_SPINS_RAD_S, FITTING_SPINS_RAD_S) as f32;
                let material = trunk.top.material();
                if let Some(model) = model.filter(|_| !bulks.is_empty()) {
                    // What is large lies there as solid as it stood.
                    let mut parts = solid::colliders(bulks, size.y * 0.5);
                    let density_kg_m3 = part.mass_kg as f32 / solid::volume_m3(bulks);
                    for solid in &mut parts {
                        solid.density_kg_m3 = density_kg_m3;
                    }
                    let floats = Shape::Cuboid {
                        half_extents_m: size * 0.5,
                    };
                    let look = Appearance::Primitive {
                        shape: PrimitiveShape::Prop(model),
                        size: model.size_m(),
                        color: [red, green, blue, 1.0],
                    };
                    let going = (velocity * share, spin * share + up * (turns * slowed));
                    let lies = Transform::from_translation(at).with_rotation(turned);
                    self.throw_parts_of(context, lies, (parts, floats), look, material, going);
                    continue;
                }
                let look = model.map_or((PrimitiveShape::Cuboid, size), |model| {
                    (PrimitiveShape::Prop(model), model.size_m())
                });
                self.throw(
                    context,
                    Transform::from_translation(at).with_rotation(turned),
                    Shape::Cuboid {
                        half_extents_m: size * 0.5,
                    },
                    (look.0, look.1, [red, green, blue, 1.0]),
                    (
                        trunk.top.material(),
                        (part.mass_kg / (long * deep * high).max(1e-6)) as f32,
                    ),
                    velocity * share,
                    spin * share + up * turns,
                );
            }
            for piece in self.pieces.iter_mut().skip(already) {
                piece.of = Some(key);
                piece.heard = Some(kind);
            }
            self.fittings_down += 1;
            if kind == FittingKind::Hydrant {
                self.hydrants_off.push(trunk.foot);
            }
            return;
        }
        if let Top::Panel(side) = trunk.top {
            self.fell_panel(trunk, side, seed, along, context);
            return;
        }
        if matches!(trunk.top, Top::Lamp(_)) {
            let middle = frame.to_world(DVec3::new(0.0, trunk.bare_m * 0.5, 0.0));
            self.throw(
                context,
                Transform::from_translation(middle).with_rotation(rotation),
                Shape::Cuboid {
                    half_extents_m: whole * 0.5,
                },
                (PrimitiveShape::Cuboid, whole, POST_COLOR),
                (
                    Material::Aluminium,
                    POST_MASS_KG as f32 / (whole.x * whole.y * whole.z).max(1e-3),
                ),
                velocity,
                spin,
            );
            let lamp = frame.to_world(DVec3::new(0.0, trunk.bare_m + 0.2, 0.0));
            self.throw(
                context,
                Transform::from_translation(lamp).with_rotation(rotation),
                Shape::Cuboid {
                    half_extents_m: LAMP_SIZE_M * 0.5,
                },
                (
                    PrimitiveShape::Broken(Broken::Metal),
                    LAMP_SIZE_M,
                    LAMP_COLOR,
                ),
                (Material::Glass, LAMP_DENSITY_KG_M3),
                velocity,
                spin,
            );
            self.lights_down += 1;
            return;
        }
        if let Top::Deck(turned_rad) = trunk.top {
            let turned = Quat::from_rotation_y(turned_rad as f32);
            for log in lengths(whole, seed, PILE_LENGTHS) {
                let up_m = trunk.bare_m * 0.5 + f64::from(log.centre.y);
                self.throw(
                    context,
                    Transform::from_translation(frame.to_world(DVec3::Y * up_m))
                        .with_rotation(rotation * turned),
                    Shape::Cuboid {
                        half_extents_m: log.size * 0.5,
                    },
                    (PrimitiveShape::Broken(Broken::Trunk), log.size, PILE_COLOR),
                    (Material::Wood, Material::Wood.density_kg_m3() as f32),
                    velocity,
                    spin,
                );
            }
            self.piles_down += 1;
            return;
        }
        for log in lengths(whole, seed, TRUNK_LENGTHS) {
            let middle = frame.to_world(DVec3::new(
                f64::from(log.centre.x),
                trunk.bare_m * 0.5 + f64::from(log.centre.y),
                f64::from(log.centre.z),
            ));
            self.throw(
                context,
                Transform::from_translation(middle).with_rotation(rotation),
                Shape::Cuboid {
                    half_extents_m: log.size * 0.5,
                },
                (PrimitiveShape::Broken(Broken::Trunk), log.size, BARK_COLOR),
                (Material::Wood, Material::Plant.density_kg_m3() as f32),
                velocity,
                spin,
            );
        }
        let Top::Crown(kind, crown_m) = trunk.top else {
            self.poles_down += 1;
            return;
        };
        let crown_m = crown_m as f32 * FALLEN_CROWN_SHARE;
        let crown_at = match kind {
            TreeKind::Palm => trunk.height_m * 0.9,
            TreeKind::Broadleaf | TreeKind::Conifer => (trunk.bare_m + trunk.height_m) * 0.5,
        };
        if crown_m > 0.0 {
            self.throw(
                context,
                Transform::from_translation(frame.to_world(DVec3::new(0.0, crown_at, 0.0)))
                    .with_rotation(rotation),
                Shape::Sphere { radius_m: crown_m },
                (
                    PrimitiveShape::Broken(match kind {
                        TreeKind::Palm => Broken::Fronds,
                        TreeKind::Broadleaf | TreeKind::Conifer => Broken::Leaves,
                    }),
                    Vec3::splat(crown_m * 2.0),
                    LEAF_COLOR,
                ),
                (Material::Plant, CROWN_DENSITY_KG_M3),
                velocity,
                Vec3::ZERO,
            );
        }
        self.felled += 1;
    }

    /// Brings a panel down in lengths, ahead of a car that
    /// was going `along` on the level, in metres per second.
    fn fell_panel(
        &mut self,
        trunk: &Trunk,
        side: Side,
        seed: u64,
        along: Vec3,
        context: &mut ServerContext<'_>,
    ) {
        let frame = LocalFrame::at(trunk.foot);
        let turned = side.turned();
        let rotation = frame.orientation().as_quat() * turned;
        let up = frame.up.as_vec3();
        let way = along.normalize_or(Vec3::ZERO);
        let (color, density_kg_m3, (rows, most)) = side.pieces();
        // Only the rail of a guard rail comes off, from the top of its posts.
        let deep_m = match side.kind {
            BarrierKind::GuardRail => RAIL_DEEP_M.min(trunk.bare_m),
            _ => trunk.bare_m,
        };
        let row_m = deep_m / rows as f64;
        let whole = Vec3::new(
            side.half_long_m() as f32 * 2.0,
            row_m as f32,
            trunk.radius_m as f32 * 2.0,
        );
        let pieces = (0..rows).flat_map(|row| {
            let up_m = trunk.bare_m - row_m * (row as f64 + 0.5);
            lengths(whole, seed.wrapping_add(row as u64), most)
                .into_iter()
                .map(move |piece| (piece, up_m))
        });
        for (piece, up_m) in pieces {
            let size = piece.size;
            let centre = turned * piece.centre;
            let middle = frame.to_world(centre.as_dvec3() + DVec3::Y * up_m);
            self.throw(
                context,
                Transform::from_translation(middle + (way * FITTING_AHEAD_M).as_dvec3())
                    .with_rotation(rotation),
                Shape::Cuboid {
                    half_extents_m: size * 0.5,
                },
                (PrimitiveShape::Cuboid, size, color),
                (trunk.top.material(), density_kg_m3),
                along * FITTING_KEEP_SPEED + up * PIECES_LIFT_M_S,
                up.cross(way) * TOPPLE_RAD_S,
            );
        }
        self.panels_down += 1;
    }

    /// Has `push` move each loose piece as the water and the wind do, which says whether it
    /// is in the water, and is told whether it was before. Returns how many are.
    pub(super) fn drift(
        &mut self,
        mut push: impl FnMut(BodyId, &ow_nature::Loose, bool) -> bool,
    ) -> usize {
        let mut in_water = 0;
        for piece in &mut self.pieces {
            if let (Some(body), Some(loose)) = (piece.body, &piece.loose) {
                piece.afloat = push(body, loose, piece.afloat);
                in_water += usize::from(piece.afloat);
            }
        }
        in_water
    }

    /// Moves the loose pieces with their bodies, lets the ones at rest
    /// lie still, and clears away the old.
    fn step_pieces(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let physics = context.ports.physics.as_mut();
        for piece in &mut self.pieces {
            let mut speed = 0.0;
            if let Some(body) = piece.body
                && let Ok(state) = physics.body_state(body)
            {
                speed = f64::from(state.linear_velocity.length());
                if let Some(transform) = context.world.get_mut::<Transform>(piece.entity) {
                    transform.translation = state.transform.translation;
                    transform.rotation = state.transform.rotation;
                }
            }
            // What floats comes to rest when it has been long enough in the water.
            if piece.afloat && piece.life.age_s < AFLOAT_S {
                speed = speed.max(1.0);
            }
            let stage = piece.life.step(dt, speed, &self.rules);
            if stage != DebrisStage::Free
                && !piece.is_large
                && let Some(body) = piece.body.take()
            {
                // At rest: it lies where it is and costs the physics nothing.
                let _ = physics.remove_body(body);
            }
        }
        let most = self.rules.most_pieces.max(0.0) as usize;
        while self.pieces.len() > most
            || self
                .pieces
                .front()
                .is_some_and(|piece| piece.life.stage == DebrisStage::Cleared)
        {
            let Some(piece) = self.pieces.pop_front() else {
                break;
            };
            if let Some(body) = piece.body {
                let _ = physics.remove_body(body);
            }
            context.world.despawn(piece.entity);
        }
        // Pieces are cleared oldest first, but one in the middle may have
        // lain still longer than the one at the front.
        let mut kept = VecDeque::with_capacity(self.pieces.len());
        for piece in self.pieces.drain(..) {
            if piece.life.stage == DebrisStage::Cleared {
                if let Some(body) = piece.body {
                    let _ = physics.remove_body(body);
                }
                context.world.despawn(piece.entity);
            } else {
                kept.push_back(piece);
            }
        }
        self.pieces = kept;
    }
}

/// The share of the speed a crash takes off a car that what comes off it keeps.
const GOES_ON: f32 = 0.7;

/// Adds a blow that took `share` of a car's strength to those on its front, back, left
/// and right, when what it struck lies `towards`, in the car's own axes.
pub(super) fn struck(blows: &mut [f64; 4], towards: Vec3, share: f64) {
    let far = towards.x.abs().max(towards.z.abs());
    if far <= 0.0 {
        return;
    }
    let (x, z) = (f64::from(towards.x / far), f64::from(towards.z / far));
    for (blow, part) in blows.iter_mut().zip([-z, z, -x, x]) {
        *blow += share * part.max(0.0);
    }
}

impl PlayServer {
    /// Blows from boats on the piles of piers, before the boats go on: one that
    /// breaks a pile goes on through, slower.
    pub(super) fn ram_piles(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let mut against = BTreeSet::new();
        let mut shed = Vec::new();
        for index in 0..self.crafts.len() {
            let Some(unit) = self.crafts.get(index) else {
                continue;
            };
            let velocity = unit.craft.velocity();
            let speed_m_s = velocity.length();
            let Some((wide_m, long_m)) = unit.craft.hull_size_m(&self.gear) else {
                continue;
            };
            let mass_kg = unit.craft.hull_mass_kg(&self.gear);
            if speed_m_s < self.damage.rules.least_speed_m_s {
                continue;
            }
            let (frame, boat) = (LocalFrame::at(unit.place), unit.net_id);
            let way = velocity / speed_m_s;
            let (reach_m, aside_m) = (
                long_m * 0.5 + STRIKE_MARGIN_M + speed_m_s * dt,
                wide_m * 0.5,
            );
            // The nearest pile in its way.
            let struck = (self.damage.trunks.iter())
                .filter(|(_, trunk)| matches!(trunk.top, Top::Deck(_)))
                .filter_map(|(key, trunk)| {
                    let foot = frame.to_local(trunk.foot_ecef);
                    let ahead_m = foot.x * way.x + foot.z * way.z;
                    let off_m = (foot.x * way.z - foot.z * way.x).abs();
                    let is_deep = (-trunk.bare_m..0.0).contains(&foot.y);
                    let is_met = (0.0..reach_m + trunk.radius_m).contains(&ahead_m)
                        && off_m < aside_m + trunk.radius_m;
                    (is_deep && is_met).then_some((ahead_m, *key, trunk.breaking_kg()))
                })
                .min_by(|a, b| a.0.total_cmp(&b.0));
            let Some((_, key, breaks_kg)) = struck else {
                continue;
            };
            against.insert((boat, key));
            if self.damage.rammed.contains(&(boat, key)) {
                continue;
            }
            let energy_j = impact_energy_j(mass_kg, speed_m_s);
            let rules = &self.damage.rules;
            let share = damage_from(energy_j, speed_m_s, Material::Wood, breaks_kg, rules);
            let mut condition = self.damage.book.condition(key.0, key.1);
            let had = f64::from(condition.integrity);
            let spent_j = had * energy_to_break_j(Material::Wood, breaks_kg, rules);
            let is_down = condition.hit(share);
            self.damage.book.set(key.0, key.1, condition);
            if is_down {
                let keeps = (1.0 - spent_j / energy_j.max(1e-6)).max(0.0).sqrt();
                if let Some(unit) = self.crafts.get_mut(index) {
                    unit.craft.slow_hull(keeps);
                    let lost_m_s = speed_m_s * (1.0 - keeps);
                    let share = ow_destruction::crash(lost_m_s, dt, &self.damage.rules).0;
                    let mut parts = Vec::new();
                    unit.wear
                        .crashed(-Vec3::Z, share, &self.gear.parts, &mut parts);
                    if !parts.is_empty() {
                        shed.push(Shed {
                            entity: unit.entity,
                            parts,
                            velocity: frame.direction_to_world(velocity * keeps).as_vec3(),
                        });
                    }
                }
                let physics = context.ports.physics.as_mut();
                if let Some(trunk) = self.damage.drop_trunk(key, physics) {
                    let along = frame.direction_to_world(velocity * keeps).as_vec3();
                    self.noise
                        .make(NoiseKind::Broke(Material::Wood), trunk.foot_ecef, spent_j);
                    self.damage.fell(key, &trunk, along, context);
                }
            }
            context.ports.telemetry.log(
                Severity::Info,
                "play",
                &format!(
                    "a boat at {speed_m_s:.0} m/s struck a pier pile, which has {:.0}% of its \
                     strength left",
                    condition.integrity * 100.0
                ),
            );
        }
        self.throw_parts(shed, context);
        self.damage.rammed = against;
    }

    /// Everything in the world that is not as built.
    pub fn damage(&self) -> &DamageBook {
        &self.damage.book
    }

    /// Notes the speed a car was put down with, in metres per second,
    /// so that being put down moving is not taken for a crash.
    pub(super) fn car_put_down_going(&mut self, index: usize, velocity: Vec3) {
        if self.damage.car_velocity.len() <= index {
            self.damage.car_velocity.resize(index + 1, Vec3::ZERO);
        }
        if let Some(slot) = self.damage.car_velocity.get_mut(index) {
            *slot = velocity;
        }
    }

    /// Tells each player what is not as built: all of it when they join, and then what has
    /// changed since they were told.
    fn tell_damage(&mut self, context: &mut ServerContext<'_>) {
        let (book, told) = (&self.damage.book, &mut self.damage.told);
        let now = book.revision();
        told.retain(|peer, _| self.players.contains_key(peer));
        let most_bytes = context.ports.net.capabilities().max_message_bytes / 2;
        // Mostly everybody was told the same the last time.
        let mut messages: BTreeMap<Option<u64>, Vec<Vec<u8>>> = BTreeMap::new();
        for peer in self.players.keys() {
            let before = told.get(peer).copied();
            if before == Some(now) {
                continue;
            }
            let messages = messages.entry(before).or_insert_with(|| {
                let changes = before.and_then(|revision| book.changes_since(revision));
                changes.map_or_else(
                    || book.in_messages(most_bytes),
                    |changes| vec![changes.encode()],
                )
            });
            let net = &mut context.ports.net;
            let mut sent = (messages.iter())
                .map(|message| net.send(*peer, Delivery::ReliableOrdered, message.clone()));
            if sent.all(|sent| sent.is_ok()) {
                told.insert(*peer, now);
            }
        }
    }

    /// One tick of damage: trunks for the trees in reach, blows from the
    /// cars, the loose pieces, and telling the players and the save.
    pub(super) fn step_damage(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        self.damage.ticks += 1;
        self.damage.shapes.work_out_one();
        if self.damage.ticks % LOOK_EVERY_TICKS == 1 {
            self.let_through_broken_windows();
            let mut places: Vec<Geodetic> =
                self.players.values().map(|player| player.place).collect();
            places.extend(self.car_spots());
            places.extend(self.crane_places());
            let wild = self
                .thicket
                .standing()
                .map(|(id, trees)| (id, [].as_slice(), trees, [].as_slice()));
            let built: Vec<Stands<'_>> = self
                .ground
                .built_worked()
                .map(|(tile, worked)| {
                    let (posts, afloat) = (worked.posts.as_slice(), worked.afloat.as_slice());
                    (tile.id, tile.trees.as_slice(), posts, afloat)
                })
                .chain(wild)
                .collect();
            let standing: Vec<(DVec3, Quat, (f64, f64))> = self
                .cars
                .iter()
                .filter(|unit| !unit.gone)
                .filter_map(|unit| {
                    let state = context.ports.physics.body_state(unit.body).ok()?;
                    let turned = state.transform.rotation;
                    let half_m = (unit.made.width_m * 0.5, unit.made.length_m * 0.5);
                    Some((state.transform.translation, turned.inverse(), half_m))
                })
                .collect();
            self.damage.look(
                &places,
                (&built, self.ground.sea_m()),
                &standing,
                context.ports.physics.as_mut(),
            );
            self.damage.find_large();
            let cars: Vec<Geodetic> = self.cars.iter().map(|unit| unit.place).collect();
            let built: Vec<&BuiltTile> = self.ground.built_tiles().collect();
            self.damage.walls.look(&cars, &built);
        }

        // Blows from the cars.
        self.damage.car_velocity.resize(self.cars.len(), Vec3::ZERO);
        // Each car's loss of speed this tick and the speed it had, in
        // metres per second.
        let mut crashes: Vec<(usize, f64, f64)> = Vec::new();
        // Where the car was struck from, in its own axes.
        let mut from: Vec<Vec3> = vec![Vec3::ZERO; self.cars.len()];
        let mut moving: Vec<super::breach::Moving> = Vec::new();
        for (index, unit) in self.cars.iter().enumerate() {
            if unit.gone {
                continue;
            }
            let Ok(state) = context.ports.physics.body_state(unit.body) else {
                continue;
            };
            let (half_wide, half_long) = (unit.made.width_m * 0.5, unit.made.length_m * 0.5);
            let car_mass_kg = unit.made.mass_kg;
            let before = self
                .damage
                .car_velocity
                .get(index)
                .copied()
                .unwrap_or(Vec3::ZERO);
            if let Some(slot) = self.damage.car_velocity.get_mut(index) {
                *slot = state.linear_velocity;
            }
            // A car that lost speed faster than brakes can take it off
            // has hit something: it and whoever is in it are the worse
            // for it. A tree brought down counts further on.
            crashes.push((
                index,
                f64::from((before - state.linear_velocity).length()),
                f64::from(before.length()),
            ));
            // The faster of now and a tick ago: the trunk may already have
            // taken the speed off.
            let mut struck_at = if before.length() > state.linear_velocity.length() {
                before
            } else {
                state.linear_velocity
            };
            if f64::from(struck_at.length()) >= self.damage.rules.least_speed_m_s {
                moving.push(super::breach::Moving {
                    car: index,
                    middle: state.transform.translation,
                    velocity: struck_at,
                });
            }
            let to_car = state.transform.rotation.inverse();
            if let Some(from) = from.get_mut(index) {
                *from = to_car.rotate(before - state.linear_velocity);
            }
            let middle = Geodetic::from_ecef(state.transform.translation);
            // What is as solid as it looks is met by where the car goes, not by how near it
            // passes; anything else is a post.
            let at = state.transform.translation;
            let ahead = struck_at.normalize_or(Vec3::ZERO) * STRIKE_MARGIN_M as f32;
            let half_m = (half_wide, half_long);
            let reached: Vec<(StandingKey, Option<Vec3>)> = self
                .damage
                .trunks_near(middle, half_long + solid::LARGEST_REACH_M)
                .filter_map(|(key, trunk)| {
                    let Some(bulky) = trunk.bulky() else {
                        let is_met = trunk.is_reached(at, to_car, half_wide, half_long);
                        return is_met.then_some((*key, None));
                    };
                    let way = trunk.foot_ecef - at;
                    let is_met = bulky.is_reached(way, to_car, half_m, ahead);
                    is_met.then(|| (*key, Some(bulky.side_from(way, to_car, half_m))))
                })
                .collect();
            self.damage.against.retain(|(car, key)| {
                *car != index || reached.iter().any(|(reached, _)| reached == key)
            });
            let mut felled_before = false;
            for (key, from_side) in reached {
                if !self.damage.against.insert((index, key)) {
                    continue;
                }
                let Some(trunk) = self.damage.trunks.get(&key) else {
                    continue;
                };
                let speed = f64::from(struck_at.length());
                let energy_j = impact_energy_j(car_mass_kg, speed);
                let into_it_m_s = trunk.struck_at_m_s(struck_at, from_side);
                let (top, breaking_kg) = (trunk.top, trunk.breaking_kg());
                let share = damage_from(
                    impact_energy_j(car_mass_kg, into_it_m_s),
                    into_it_m_s,
                    top.material(),
                    breaking_kg,
                    &self.damage.rules,
                );
                if share <= 0.0 {
                    continue;
                }
                let object = key.1;
                let mut condition: Condition = self.damage.book.condition(key.0, object);
                let had = f64::from(condition.integrity);
                let felled = condition.hit(share);
                self.damage.book.set(key.0, object, condition);
                let height_m = trunk.height_m;
                if felled {
                    // What breaking the tree took is gone from the car.
                    let to_fell_j = had
                        * top.material().break_energy_j_kg()
                        * breaking_kg
                        * self.damage.rules.strength_scale.max(1e-6)
                        / self.damage.rules.energy_share.clamp(1e-6, 1.0);
                    let spent = (to_fell_j / energy_j.max(1e-6)).clamp(0.0, 1.0);
                    let keeps = (1.0 - spent).max(0.0).sqrt() as f32;
                    let _ = context.ports.physics.set_body_velocity(
                        unit.body,
                        struck_at * keeps,
                        state.angular_velocity,
                    );
                    if let Some(slot) = self.damage.car_velocity.get_mut(index) {
                        *slot = struck_at * keeps;
                    }
                    // The trunk gave way before it could stop the car, so
                    // this tick's count of the crash is replaced by what
                    // bringing the tree down took off.
                    let lost_m_s = speed * f64::from(1.0 - keeps);
                    // It gave way ahead, and slows the car only from now on.
                    if let Some(from) = from.get_mut(index) {
                        *from = to_car.rotate(struck_at);
                    }
                    match crashes.iter_mut().find(|(car, _, _)| *car == index) {
                        Some(crash) if felled_before => crash.1 += lost_m_s,
                        Some(crash) => crash.1 = lost_m_s,
                        None => crashes.push((index, lost_m_s, speed)),
                    }
                    felled_before = true;
                    // A second tree in the same tick is struck with what
                    // the first left.
                    struck_at *= keeps;
                    if let Some(trunk) = self.damage.drop_trunk(key, context.ports.physics.as_mut())
                    {
                        self.noise
                            .make(NoiseKind::Broke(top.heard()), trunk.foot_ecef, to_fell_j);
                        self.damage.fell(key, &trunk, struck_at, context);
                    }
                    context.ports.telemetry.log(
                        Severity::Info,
                        "play",
                        &format!(
                            "a car at {speed:.0} m/s brought down a {height_m:.0} m {}; \
                             {} down in this session",
                            top.words(),
                            self.damage.felled
                                + self.damage.lights_down
                                + self.damage.fittings_down
                                + self.damage.panels_down
                                + self.damage.poles_down
                                + self.damage.piles_down
                        ),
                    );
                } else {
                    context.ports.telemetry.log(
                        Severity::Info,
                        "play",
                        &format!(
                            "a car at {speed:.0} m/s struck a {height_m:.0} m {}, which has \
                             {:.0}% of its strength left",
                            top.words(),
                            condition.integrity * 100.0
                        ),
                    );
                }
            }
        }

        self.strike_landmarks(&moving, &mut crashes, &mut from, context);
        self.step_walls(dt, &moving, context);
        self.strike_panels(dt, &moving, context);

        let mut shed: Vec<Shed> = Vec::new();
        for (index, lost_m_s, from_m_s) in crashes {
            let (share, harm) = ow_destruction::crash(lost_m_s, dt, &self.damage.rules);
            let Some(unit) = self.cars.get_mut(index) else {
                continue;
            };
            if share <= 0.0 {
                continue;
            }
            // At the start everything drops into its place.
            if context.clock.simulated_seconds() >= LANDS_IN_S {
                self.noise.make(
                    NoiseKind::Broke(Material::Steel),
                    unit.place.to_ecef(),
                    impact_energy_j(unit.made.mass_kg, lost_m_s),
                );
            }
            let was = unit.health;
            unit.health = (unit.health - share).max(0.0);
            unit.mending = false;
            let from = from.get(index).copied().unwrap_or(Vec3::ZERO);
            struck(&mut unit.blows, from, share);
            let which = super::car_fires::Which::Ours(index, unit.net_id);
            self.car_fires.struck(which, from, share, unit.health);
            let parts = unit.fixings.struck(from, share, &self.gear.parts);
            if !parts.is_empty()
                && let Ok(state) = context.ports.physics.body_state(unit.body)
            {
                // What comes off goes on as the car went before.
                let ahead = from.normalize_or(Vec3::ZERO) * lost_m_s as f32;
                shed.push(Shed {
                    entity: unit.entity,
                    parts,
                    velocity: state.linear_velocity
                        + state.transform.rotation.rotate(ahead) * GOES_ON,
                });
            }
            // Whoever rides along is shaken as much as whoever drives.
            let id = unit.net_id;
            for (peer, player) in &mut self.players {
                let is_inside = unit.driver == Some(*peer)
                    || player.along.is_some_and(|along| along.vehicle == id);
                if is_inside {
                    player.character.health = (player.character.health - harm).max(0.0);
                }
            }
            // Scrapes are not worth a line; a real crash is.
            if was - unit.health >= 0.02 {
                context.ports.telemetry.log(
                    Severity::Info,
                    "play",
                    &format!(
                        "a car going {from_m_s:.0} m/s lost {lost_m_s:.0} m/s in a crash and has \
                         {:.0}% of its strength left",
                        unit.health * 100.0
                    ),
                );
            }
        }
        // What hangs loose is dragged along until it comes off.
        for unit in self.cars.iter_mut().filter(|unit| !unit.gone) {
            let gone_m = f64::from(unit.car.speed_m_s.abs()) * dt;
            let parts = unit.fixings.dragged(gone_m, &self.gear.parts);
            if !parts.is_empty()
                && let Ok(state) = context.ports.physics.body_state(unit.body)
            {
                shed.push(Shed {
                    entity: unit.entity,
                    parts,
                    velocity: state.linear_velocity,
                });
            }
            unit.car.parts = unit.fixings.parts();
        }
        self.throw_parts(shed, context);
        // A car being mended gets its strength back while nobody drives it.
        let mend_s = self.damage.rules.repair_seconds.max(1e-3);
        let mut tyres = Vec::new();
        for (index, unit) in self.cars.iter_mut().enumerate() {
            if unit.mending && unit.driver.is_none() {
                unit.health = (unit.health + dt / mend_s).min(1.0);
                if unit.health >= 1.0 {
                    unit.mending = false;
                    unit.fixings.mend();
                    tyres.push(index);
                    context.ports.telemetry.log(
                        Severity::Info,
                        "play",
                        "a car has been mended and is as good as new",
                    );
                }
            }
        }

        for index in tyres {
            self.set_tyres_flat(index, false);
        }
        // Whoever looks at a car sees what became of it.
        for unit in self.cars.iter_mut().filter(|unit| !unit.gone) {
            if unit.health >= 1.0 {
                unit.blows = [0.0; 4];
            }
            let parts = unit.fixings.parts();
            let now = Dents::of(1.0 - unit.health, unit.blows).with_parts(parts);
            if let Some(Appearance::Figure { dents, .. }) =
                context.world.get::<Appearance>(unit.entity)
                && *dents != now
                && let Some(Appearance::Figure { dents, .. }) =
                    context.world.get_mut::<Appearance>(unit.entity)
            {
                *dents = now;
            }
        }

        self.damage.step_pieces(dt, context);
        if self
            .damage
            .ticks
            .is_multiple_of(super::fire::FIRE_EVERY_TICKS)
        {
            self.step_fire(dt * super::fire::FIRE_EVERY_TICKS as f64, context);
        }
        self.tell_damage(context);

        if self.damage.ticks.is_multiple_of(SAVE_EVERY_TICKS) {
            if let Some(save) = self.game_as_kept(context) {
                context.world.insert_resource(save);
            }
            context.world.insert_resource(DamageWatch {
                trunks: self.damage.trunk_count(),
                pieces: self.damage.piece_count(),
                felled: self.damage.felled,
                felled_by_hand: self.damage.felled_by_hand,
                lights_down: self.damage.lights_down,
                lamps_broken: self.damage.lamps_broken,
                windows_broken: self.damage.windows_broken,
                shops_open: self.shops_let_through(),
                panes_open: self.panes_let_through(),
                fittings_down: self.damage.fittings_down,
                panels_down: self.damage.panels_down,
                poles_down: self.damage.poles_down,
                piles_down: self.damage.piles_down,
                breached: self.damage.breached(),
                burning: self.damage.fire_told.0,
                burnt_out: self.damage.fire_told.1,
                tiles_held: self.ground.built_tiles().map(|tile| tile.id).collect(),
            });
        }
    }
}
