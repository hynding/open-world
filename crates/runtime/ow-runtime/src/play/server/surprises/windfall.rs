//! A tree that a storm blows down across a road. It cracks, goes over and lies over the lane
//! beside it. Drivers stop before it and go round it where there is room. A fire engine is
//! called, whose crew saws it up; somebody with an axe can do it before them.

use super::super::occasions::nearest_m;
use super::super::town::festive::way_to;
use super::super::{PlayServer, Player};
use super::{Due, Surprise};
use crate::play::server::damage::windfall::Upright;
use crate::play::server::far_rescue::spots::{aside, direction_words};
use crate::{ServerContext, spawn_replicated};
use ow_destruction::{Material, fallen_share, impact_energy_j, lies_over};
use ow_entity::Entity;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, Quat, Transform, Vec3};
use ow_port_net::PeerId;
use ow_port_physics::{BodyDesc, BodyId, BodyKind, ColliderDesc, Shape};
use ow_props::Broken;
use ow_session::{Appearance, PrimitiveShape};
use ow_sound::NoiseKind;

/// How far off a player it likes best to be, and at most, and how far from players and from
/// cars one stays that falls, in metres.
const LIKES_M: f64 = 45.0;
const WITHIN_M: f64 = 120.0;
const CLEAR_OF_PLAYERS_M: f64 = 20.0;
const CLEAR_OF_CARS_M: f64 = 9.0;
const CLEAR_OF_PARKED_M: f64 = 4.0;
/// How far from the edge of a lane a tree may stand that falls over it, in metres.
const BESIDE_LANE_M: f64 = 6.0;
/// How far over its lane it lies, as a share of how wide that is: whoever comes the other way
/// has room.
const OVER_LANE_SHARE: f64 = 0.85;
/// How thick the thickest trunk is that falls, from the middle, in metres.
const MOST_RADIUS_M: f64 = 0.4;
/// Where along it the upper trunk begins and ends, and where its crown is, each as a share of
/// its length, and how thick the upper trunk is against the lower.
const UPPER_FROM: f64 = 0.52;
const UPPER_TO: f64 = 0.92;
const UPPER_THICK: f64 = 0.55;
const CROWNS_AT: [f64; 3] = [0.62, 0.8, 0.95];
/// How large each part of the crown is against the whole crown as it stood, and at the most, in
/// metres from the middle.
const CROWN_SHARE: f64 = 0.55;
const MOST_CROWN_M: f64 = 2.3;
/// How flat the crown is pressed.
const CROWN_FLAT: f32 = 0.7;
const BARK: [f32; 4] = [0.106, 0.065, 0.036, 1.0];
const LEAVES: [f32; 4] = [0.05, 0.12, 0.03, 1.0];
/// How far apart the places are that drivers keep out of, in metres.
const KEPT_EVERY_M: f64 = 1.4;
/// How far somebody with an axe reaches to it, in metres.
const AXE_REACHES_M: f64 = 1.9;
/// How near anybody keeps it from being taken away without a crew, in metres.
const NEAR_M: f64 = 130.0;
/// How long the crown is heard to rush through the air before the trunk meets the road, in
/// seconds.
const RUSHES_FOR_S: f64 = 0.4;
/// How much lumber somebody gets out of it.
const LUMBER: u32 = 2;

/// A part of the tree: how far up the trunk and how far aside of it its middle is, in metres.
struct Piece {
    entity: Entity,
    up_m: f64,
    aside: DVec3,
}

struct Tree {
    /// The foot, and the ground under the far end.
    foot: Geodetic,
    tip: Geodetic,
    long_m: f64,
    radius_m: f64,
    /// The way from the foot to the tip.
    lies: DVec3,
    pieces: Vec<Piece>,
    body: Option<BodyId>,
    since_s: f64,
    is_down: bool,
    /// The share of it that is sawn or cut up, and of how many parts it was.
    cut: f64,
    parts: usize,
    minded_s: f64,
}

impl Tree {
    /// The middle of what lies on the road.
    fn middle(&self) -> Geodetic {
        self.along(0.6)
    }

    /// The place so far along it, as a share of its length.
    fn along(&self, share: f64) -> Geodetic {
        let (foot, tip) = (self.foot, self.tip);
        let at = |from: f64, to: f64| from + (to - from) * share;
        Geodetic::new(
            at(foot.latitude_rad, tip.latitude_rad),
            at(foot.longitude_rad, tip.longitude_rad),
            at(foot.height_m, tip.height_m),
        )
    }
}

/// The tree that lies, if any.
#[derive(Default)]
pub(super) struct Windfalls {
    now: Option<Tree>,
    due: Due,
}

impl Windfalls {
    pub(super) fn has_one(&self) -> bool {
        self.now.is_some()
    }
}

impl PlayServer {
    /// What drivers keep out of for the tree that lies over a road.
    pub(in crate::play::server) fn lies_over_roads(&self) -> Vec<Geodetic> {
        let Some(tree) = &self.surprises.windfalls.now else {
            return Vec::new();
        };
        let steps = (tree.long_m / KEPT_EVERY_M).ceil().max(1.0);
        (1..=steps as u32)
            .map(|step| tree.along(f64::from(step) / steps))
            .collect()
    }

    /// Where a tree lies that a crew is wanted at.
    pub(in crate::play::server) fn tree_to_saw(&self) -> Option<Geodetic> {
        let tree = self.surprises.windfalls.now.as_ref()?;
        tree.is_down.then(|| tree.middle())
    }

    /// A crew saws at it for `dt` seconds. Returns whether the road is free.
    pub(in crate::play::server) fn saws_tree(
        &mut self,
        dt: f64,
        context: &mut ServerContext<'_>,
    ) -> bool {
        let share = dt / self.surprises.rules.windfall.sawn_s.max(1.0);
        self.cuts_tree(share, context)
    }

    /// Cuts a share of it up. Returns whether that was the last of it.
    fn cuts_tree(&mut self, share: f64, context: &mut ServerContext<'_>) -> bool {
        let Some(tree) = &mut self.surprises.windfalls.now else {
            return true;
        };
        tree.cut += share;
        let many = tree.parts as f64;
        // It goes from the top, a piece at a time.
        let left = (many * (1.0 - tree.cut)).ceil().max(0.0) as usize;
        for piece in tree.pieces.drain(left.min(tree.pieces.len())..) {
            context.world.despawn(piece.entity);
        }
        if tree.cut < 1.0 {
            return false;
        }
        self.takes_tree_away(context);
        self.surprises.watch.trees_cleared += 1;
        true
    }

    fn takes_tree_away(&mut self, context: &mut ServerContext<'_>) {
        let Some(tree) = self.surprises.windfalls.now.take() else {
            return;
        };
        for piece in tree.pieces {
            context.world.despawn(piece.entity);
        }
        if let Some(body) = tree.body {
            let _ = context.ports.physics.remove_body(body);
        }
    }

    /// Whether somebody stands beside the tree that lies.
    fn is_by_tree(&self, player: &Player) -> bool {
        let Some(tree) = (self.surprises.windfalls.now.as_ref()).filter(|tree| tree.is_down) else {
            return false;
        };
        let frame = LocalFrame::at(player.place);
        let [from, to] = [tree.foot, tree.tip].map(|at| frame.to_local(at.to_ecef()));
        let way = to - from;
        let share = (-from.dot(way) / way.length_squared().max(1e-6)).clamp(0.0, 1.0);
        let near = from + way * share;
        near.x.hypot(near.z) < AXE_REACHES_M && near.y.abs() < 2.0
    }

    /// What somebody with an axe in the hand can do about the tree that lies.
    pub(in crate::play::server) fn windfall_prompt(
        &self,
        player: &Player,
        name: &str,
    ) -> Option<String> {
        self.is_by_tree(player)
            .then(|| format!("{name}. R chops at the fallen tree"))
    }

    /// What somebody beside the tree that lies is told who has no axe in the hand.
    pub(in crate::play::server) fn fallen_tree_words(&self, player: &Player) -> Option<String> {
        self.is_by_tree(player)
            .then(|| "An axe clears the fallen tree, or wait for the crew".to_owned())
    }

    /// A blow with an axe at the tree that lies. Returns whether there is one in reach.
    pub(in crate::play::server) fn chops_windfall(
        &mut self,
        peer: PeerId,
        context: &mut ServerContext<'_>,
    ) -> bool {
        let Some(player) = self.players.get(&peer).filter(|it| self.is_by_tree(it)) else {
            return false;
        };
        let here = player.place;
        self.noise.make(
            NoiseKind::Struck(Material::Steel, Material::Wood),
            here.to_ecef(),
            impact_energy_j(2.0, 9.0),
        );
        let blows = self.surprises.rules.windfall.blows.max(1.0);
        if self.cuts_tree(1.0 / blows, context) {
            self.leave_lumber(LUMBER, (here, here), context);
            let line = "a player cleared a fallen tree off a road";
            context
                .ports
                .telemetry
                .log(ow_port_telemetry::Severity::Info, "play", line);
            let said = "The road is free again. Drivers thank you.".to_owned();
            self.tell_of_occasion(peer, said, context);
        }
        true
    }

    /// Has a tree blown down when it is due, and takes away what nobody is near.
    pub(super) fn look_for_windfalls(
        &mut self,
        asked: Option<Surprise>,
        looked_s: f64,
        context: &mut ServerContext<'_>,
    ) {
        let rules = self.surprises.rules.windfall;
        let now_s = context.clock.simulated_seconds();
        let skies = self.skies();
        let players = self.watchers();
        if let Some(tree) = &mut self.surprises.windfalls.now {
            if nearest_m(&players, tree.foot.to_ecef()) < NEAR_M {
                tree.minded_s = now_s;
            } else if now_s - tree.minded_s > rules.gone_after_s.max(0.0) {
                self.takes_tree_away(context);
            }
            return;
        }
        let is_asked = asked == Some(Surprise::Windfall);
        // A gust fells a tree where it blows.
        let blows_at = |at: &DVec3| skies.at(*at).gust_m_s >= rules.gusts_from_m_s;
        let blown: Vec<DVec3> = players.iter().copied().filter(blows_at).collect();
        let can = rules.enabled >= 0.5 && !blown.is_empty();
        let lot = self.surprises.rng.next_f64();
        let is_due = can
            && self
                .surprises
                .windfalls
                .due
                .step(looked_s, (rules.every_s, 0.0), lot);
        if !is_asked && !is_due {
            return;
        }
        let round = if is_asked { &players } else { &blown };
        if self.blows_one_down(round, now_s, context) && is_due {
            let next_s = self.surprises.waits_s(rules.every_s);
            self.surprises.windfalls.due.in_s = Some(next_s);
        }
    }

    /// Picks a tree by a road and begins to bring it down. Returns whether there is one.
    fn blows_one_down(
        &mut self,
        players: &[DVec3],
        now_s: f64,
        context: &mut ServerContext<'_>,
    ) -> bool {
        let rules = self.surprises.rules.windfall;
        let lanes = self.traffic.edges_near(players, WITHIN_M);
        let taken: Vec<DVec3> = (self.traffic.drivers().map(|at| at.to_ecef()))
            .chain(self.cars.iter().map(|unit| unit.place.to_ecef()))
            .collect();
        let parked: Vec<DVec3> = (self.kerb.standing())
            .map(|(.., at, _)| at.to_ecef())
            .collect();
        let mut best: Option<(f64, Upright, Geodetic, f64)> = None;
        let reach = (WITHIN_M, rules.least_tall_m);
        for tree in (self.damage).upright(self.ground.built_tiles(), players, reach) {
            if tree.radius_m > MOST_RADIUS_M {
                continue;
            }
            let off_m = nearest_m(players, tree.foot_ecef);
            let ill_m = (off_m - LIKES_M).abs();
            if !(CLEAR_OF_PLAYERS_M..WITHIN_M).contains(&off_m)
                || best.as_ref().is_some_and(|(least_m, ..)| *least_m <= ill_m)
            {
                continue;
            }
            let nearest = lanes.iter().min_by(|a, b| {
                let away_m = |lane: &&crate::play::server::traffic::LaneEdge| {
                    lane.at.to_ecef().distance(tree.foot_ecef)
                };
                away_m(a).total_cmp(&away_m(b))
            });
            let Some(lane) = nearest else {
                return false;
            };
            let to = LocalFrame::at(lane.at).to_local(tree.foot_ecef);
            let (sin, cos) = lane.heading_rad.sin_cos();
            // To the right of who drives there, and ahead of them, in metres.
            let right_m = to.x * cos + to.z * sin;
            let ahead_m = to.x * sin - to.z * cos;
            let from_edge_m = right_m - lane.half_wide_m;
            if !(0.0..BESIDE_LANE_M).contains(&from_edge_m) || ahead_m.abs() > 6.0 {
                continue;
            }
            let across_m = from_edge_m + lane.half_wide_m * 2.0 * OVER_LANE_SHARE;
            let Some((across_m, along_m)) = lies_over(tree.height_m * 0.95, across_m) else {
                continue;
            };
            // With the traffic, so that the crown points the way they go.
            let east_m = -cos * across_m + sin * along_m;
            let north_m = sin * across_m + cos * along_m;
            let tip = aside(tree.foot, east_m, north_m);
            let over = aside(tree.foot, east_m * 0.6, north_m * 0.6).to_ecef();
            let is_free = |others: &[DVec3], clear_m: f64| {
                let long_m = across_m.hypot(along_m) * 0.5;
                others.iter().all(|at| at.distance(over) > clear_m + long_m)
            };
            if !is_free(&taken, CLEAR_OF_CARS_M)
                || !is_free(&parked, CLEAR_OF_PARKED_M)
                || !is_free(players, CLEAR_OF_PLAYERS_M * 0.5)
            {
                continue;
            }
            let Some(height_m) = self.ground.height_m(tip.latitude_rad, tip.longitude_rad) else {
                continue;
            };
            best = Some((
                ill_m,
                tree,
                Geodetic { height_m, ..tip },
                across_m.hypot(along_m),
            ));
        }
        let Some((_, upright, tip, long_m)) = best else {
            return false;
        };
        (self.damage).uproot(&upright, context.ports.physics.as_mut());
        self.begins_to_fall(&upright, (tip, long_m), now_s, context);
        true
    }

    fn begins_to_fall(
        &mut self,
        upright: &Upright,
        (tip, long_m): (Geodetic, f64),
        now_s: f64,
        context: &mut ServerContext<'_>,
    ) {
        let radius_m = upright.radius_m;
        let foot = Geodetic {
            height_m: upright.foot.height_m + radius_m,
            ..upright.foot
        };
        let tip = Geodetic {
            height_m: tip.height_m + radius_m * UPPER_THICK,
            ..tip
        };
        let lies = (tip.to_ecef() - foot.to_ecef()).normalize_or(DVec3::X);
        let up = LocalFrame::at(foot).up;
        let side = up.cross(lies).normalize_or(DVec3::X);
        let crown_m = (upright.crown_m * CROWN_SHARE).min(MOST_CROWN_M);
        let mut pieces = Vec::new();
        let mut add = |shape: Broken, size: Vec3, color, up_m: f64, aside: DVec3| {
            let look = Appearance::Primitive {
                shape: PrimitiveShape::Broken(shape),
                size,
                color,
            };
            let (entity, _) = spawn_replicated(
                context.world,
                Transform::from_translation(foot.to_ecef()),
                look,
            );
            pieces.push(Piece {
                entity,
                up_m,
                aside,
            });
        };
        let trunk = |from: f64, to: f64, thick: f64| {
            let across = (radius_m * 2.0 * thick) as f32;
            Vec3::new(across, ((to - from) * long_m) as f32, across)
        };
        // The thick end is the last to be sawn.
        let lower = trunk(0.0, UPPER_FROM, 1.0);
        add(
            Broken::Trunk,
            lower,
            BARK,
            long_m * UPPER_FROM * 0.5,
            DVec3::ZERO,
        );
        let upper = trunk(UPPER_FROM, UPPER_TO, UPPER_THICK);
        let upper_m = long_m * (UPPER_FROM + UPPER_TO) * 0.5;
        add(Broken::Trunk, upper, BARK, upper_m, DVec3::ZERO);
        let leaves = if upright.is_palm {
            &CROWNS_AT[2..]
        } else {
            &CROWNS_AT[..]
        };
        for (number, share) in leaves.iter().enumerate() {
            let size = (crown_m * 2.0) as f32;
            let shape = if upright.is_palm {
                Broken::Fronds
            } else {
                Broken::Leaves
            };
            let to_side = if number % 2 == 0 { 0.35 } else { -0.35 };
            add(
                shape,
                Vec3::new(size, size, size * CROWN_FLAT),
                LEAVES,
                long_m * share,
                side * (crown_m * to_side),
            );
        }
        self.noise.make(NoiseKind::TreeCreaks, foot.to_ecef(), 0.0);
        self.surprises.windfalls.now = Some(Tree {
            foot,
            tip,
            long_m,
            radius_m,
            lies,
            parts: pieces.len(),
            pieces,
            body: None,
            since_s: 0.0,
            is_down: false,
            cut: 0.0,
            minded_s: now_s,
        });
        self.surprises.watch.trees_down += 1;
        Self::log_occasion("the wind brings a tree down over a road", foot, context);
    }

    pub(super) fn windfall_goes_on(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let falls_s = self.surprises.rules.windfall.falls_s;
        let Some(tree) = &mut self.surprises.windfalls.now else {
            self.surprises.watch.fallen_tree = None;
            return;
        };
        self.surprises.watch.fallen_tree = Some((tree.middle(), tree.is_down));
        if tree.is_down {
            return;
        }
        let lands_s = (falls_s - RUSHES_FOR_S).max(0.0);
        let was_s = tree.since_s;
        tree.since_s += dt;
        if was_s <= lands_s && lands_s < tree.since_s {
            let at = tree.middle().to_ecef();
            self.noise.make(NoiseKind::TreeLands, at, 0.0);
        }
        let share = fallen_share(tree.since_s, falls_s);
        let frame = LocalFrame::at(tree.foot);
        let upright = frame.orientation().as_quat();
        let axis = frame.up.cross(tree.lies).normalize_or(DVec3::X).as_vec3();
        let over_rad = frame.up.dot(tree.lies).clamp(-1.0, 1.0).acos() * share;
        let turned = Quat::from_axis_angle(axis, over_rad as f32) * upright;
        let trunk = turned.rotate(Vec3::Y).as_dvec3();
        for piece in &tree.pieces {
            if let Some(at) = context.world.get_mut::<Transform>(piece.entity) {
                at.translation = frame.origin + trunk * piece.up_m + piece.aside * share;
                at.rotation = turned;
            }
        }
        if share < 1.0 {
            return;
        }
        tree.is_down = true;
        let half_m = Vec3::new(
            tree.radius_m as f32,
            (tree.long_m * UPPER_TO * 0.5) as f32,
            tree.radius_m as f32,
        );
        let middle = frame.origin + trunk * (tree.long_m * UPPER_TO * 0.5);
        let physics = context.ports.physics.as_mut();
        if physics.capabilities().collisions {
            let place = Transform::from_translation(middle).with_rotation(turned);
            let body = physics.create_body(BodyDesc::new(BodyKind::Static, place));
            tree.body = body.ok().filter(|body| {
                let shape = Shape::Cuboid {
                    half_extents_m: half_m,
                };
                physics
                    .add_collider(*body, ColliderDesc::new(shape))
                    .is_ok()
            });
        }
        let at = tree.middle();
        self.surprises.watch.fallen_tree = Some((at, true));
        self.tell_around(at, context, |player| {
            let (away_m, way_rad) = way_to(player.place, at);
            format!(
                "The wind has blown a tree down over the road, {away_m:.0} m to the {}.",
                direction_words(way_rad)
            )
        });
    }
}
