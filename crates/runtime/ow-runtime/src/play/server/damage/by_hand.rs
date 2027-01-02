//! Taking things apart by hand: cutting a length of fence out, unbolting what stands along a
//! street, knocking through a wall and felling a tree. Fences and street things can be put back.

use super::solid::{Bulky, LARGEST_REACH_M};
use super::{Damage, Post, StandingKey, Top, Trunk};
use crate::ServerContext;
use crate::play::server::breach::BuildingKey;
use crate::play::server::heard_of;
use crate::play::server::town::goods::{BLOW_REACH_M, Blow, HAND_J, SLEDGE_J};
use crate::play::server::{PlayServer, Player};
use ow_built::{
    BarrierKind, FittingKind, GeoPoint, TreeKind, WALL_SECTIONS, breach_of, wall_section_near,
};
use ow_destruction::{Condition, Material, ObjectKey, ObjectKind, impact_energy_j};
use ow_geo::{Geodetic, LocalFrame, TileId};
use ow_inventory::{Effect, Item};
use ow_math::{DVec3, Vec3};
use ow_port_net::PeerId;
use ow_port_physics::BodyId;
use ow_port_telemetry::Severity;
use ow_sound::NoiseKind;

/// How far a tool reaches to the foot of a fence, in metres.
const FENCE_REACH_M: f64 = 1.8;
/// Nobody may stand nearer than this to where a fence is put back, in
/// metres.
const CLEAR_M: f64 = 0.7;
/// The speed a cut length falls away at, in metres per second.
const FALLS_AT_M_S: f32 = 1.2;
/// The weight behind the sound of cutting, in kilograms.
const CUT_SOUNDS_KG: f64 = 20.0;

/// How far a wrench reaches to the middle of what stands along a street, in metres.
const BOLT_REACH_M: f64 = 1.9;
/// How far a sledgehammer reaches to a wall, in metres, and how far up its foot may be.
const WALL_REACH_M: f64 = 1.9;
const WALL_FOOT_M: f64 = 1.5;
/// How many seconds of sprinting it takes out of somebody to knock through a wall.
const BLOWS_TAKE_S: f64 = 3.0;

/// How much higher or lower than somebody the foot of a tree may be that they chop at, in metres.
const TREE_FOOT_M: f64 = 1.2;
/// The weight behind the sound of an axe, in kilograms, and how fast it comes down, in metres per
/// second.
const CHOP_SOUNDS_KG: f64 = 2.0;
const CHOPS_AT_M_S: f64 = 9.0;
/// How many times faster than a length of fence a felled tree goes over.
const TREE_FALLS_TIMES: f32 = 2.5;
/// How far from the middle of the stump its lumber lies, in metres.
const LUMBER_BY_M: f64 = 0.9;
/// How high a blow at what stands along a street lands, in metres, and how fast it sends off
/// what it knocks over, in metres per second.
const LANDS_HIGH_M: f64 = 0.8;
const KNOCKED_OFF_M_S: f32 = 2.4;
/// What is thrown does nothing to what it takes less of the hold of than this, as a share, and
/// sends what it knocks over off at so much of its own speed.
const THROWN_LEAST_SHARE: f64 = 0.1;
const THROWN_SENDS_OFF: f64 = 0.15;
/// How long a player is told something, in seconds.
const TOLD_FOR_S: f64 = 5.0;

/// What a wrench takes off its bolts. The pumps of a gas station are the fire brigade's.
fn is_bolted(top: Top) -> Option<FittingKind> {
    match top {
        Top::Fitting(
            FittingKind::Pump
            | FittingKind::TramStop
            | FittingKind::TrainStop
            | FittingKind::CrossingGate
            | FittingKind::Helipad,
            _,
        ) => None,
        Top::Fitting(kind, _) => Some(kind),
        _ => None,
    }
}

/// How far a place is from the nearest side of something large with its foot at `foot`, in metres.
/// None for whatever is not large.
fn from_side(place: DVec3, foot: Geodetic, top: Top) -> Option<f64> {
    let Top::Fitting(kind, heading_rad) = top else {
        return None;
    };
    let bulky = Bulky::of(kind, foot, heading_rad)?;
    Some(bulky.away_m(foot.to_ecef() - place).into())
}

/// How far a place is from what stands along a street, in metres: from its foot, or from the
/// nearest side of it where that is nearer.
fn from_fitting(place: DVec3, foot: Geodetic, top: Top) -> Option<f64> {
    let Top::Fitting(..) = top else {
        return None;
    };
    let foot_m = foot.to_ecef().distance(place);
    Some(from_side(place, foot, top).map_or(foot_m, |side_m| foot_m.min(side_m)))
}

/// How far a place is from the foot of a length of fence, along the ground
/// in metres. None for whatever is no fence.
fn from_fence(place: DVec3, foot: Geodetic, top: Top) -> Option<f64> {
    let Top::Panel(side) = top else {
        return None;
    };
    if side.kind != BarrierKind::Fence {
        return None;
    }
    let at = LocalFrame::at(foot).to_local(place);
    let (east, north) = side.half_m;
    let along =
        ((at.x * east - at.z * north) / (east * east + north * north).max(1e-6)).clamp(-1.0, 1.0);
    Some((at.x - east * along).hypot(-at.z - north * along))
}

impl Damage {
    /// The standing length of fence nearest a place and within a tool's
    /// reach of it.
    fn standing_fence(&self, place: DVec3) -> Option<StandingKey> {
        self.trunks
            .iter()
            .filter_map(|(key, trunk)| Some((*key, from_fence(place, trunk.foot, trunk.top)?)))
            .filter(|(_, far)| *far <= FENCE_REACH_M)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(key, _)| key)
    }

    /// What stands on bolts nearest a place and within reach of a wrench, and what it is.
    fn standing_fitting(&self, place: DVec3) -> Option<(StandingKey, FittingKind)> {
        self.trunks
            .iter()
            .filter_map(|(key, trunk)| {
                let kind = is_bolted(trunk.top)?;
                Some((*key, kind, from_fitting(place, trunk.foot, trunk.top)?))
            })
            .filter(|(.., far)| *far <= BOLT_REACH_M)
            .min_by(|a, b| a.2.total_cmp(&b.2))
            .map(|(key, kind, _)| (key, kind))
    }

    /// What stands out of doors that a blow landing at `at` meets nearest, in Earth-centred
    /// metres, and what it is: within `reach_m` of there by its nearest side, and of what
    /// `yields` says such a blow does anything to.
    fn met_by_blow(
        &self,
        at: DVec3,
        reach_m: f64,
        yields: &dyn Fn(FittingKind) -> bool,
    ) -> Option<(StandingKey, FittingKind)> {
        (self.trunks.iter())
            .filter(|(_, trunk)| {
                !trunk.lies_flat() && trunk.foot_ecef.distance(at) < LARGEST_REACH_M
            })
            .filter_map(|(key, trunk)| {
                let kind = is_bolted(trunk.top).filter(|kind| yields(*kind))?;
                Some((*key, kind, trunk.away_m(at)))
            })
            .filter(|(.., away_m)| *away_m < reach_m)
            .min_by(|a, b| a.2.total_cmp(&b.2))
            .map(|(key, kind, _)| (key, kind))
    }

    /// The length of fence that is down nearest a place and within a tool's
    /// reach of it, and where its foot was.
    fn fallen_fence<'a>(
        &self,
        posts: impl Iterator<Item = (TileId, &'a [Post])>,
        place: DVec3,
    ) -> Option<(StandingKey, Geodetic, Top)> {
        let far = |foot, top| from_fence(place, foot, top).filter(|far| *far <= FENCE_REACH_M);
        self.fallen(posts, &far)
    }

    /// What is down of `posts` that is nearest, as `far` says of a foot and what stood there, in
    /// metres, where it is near enough at all.
    fn fallen<'a>(
        &self,
        posts: impl Iterator<Item = (TileId, &'a [Post])>,
        far: &dyn Fn(Geodetic, Top) -> Option<f64>,
    ) -> Option<(StandingKey, Geodetic, Top)> {
        posts
            .flat_map(|(tile, posts)| posts.iter().map(move |post| (tile, post)))
            .filter_map(|(tile, (object, (point, base_m), _, top))| {
                let foot = Geodetic::from_degrees(
                    point.latitude_deg,
                    point.longitude_deg,
                    (*base_m).into(),
                );
                let far = far(foot, *top)?;
                let is_down = self.book.condition(tile, *object).is_destroyed();
                is_down.then_some(((tile, *object), foot, *top, far))
            })
            .min_by(|a, b| a.3.total_cmp(&b.3))
            .map(|(key, foot, top, _)| (key, foot, top))
    }
}

impl PlayServer {
    /// Unbolts what stands along the street in front of a player, or bolts on again what is
    /// down there. Returns what to say about it.
    pub(in crate::play::server) fn unbolt_by_hand(
        &mut self,
        peer: PeerId,
        item: &Item,
        context: &mut ServerContext<'_>,
    ) -> String {
        let name = &item.name;
        let Some(player) = self.players.get(&peer) else {
            return String::new();
        };
        let here = player.place.to_ecef();
        let nothing = format!("{name}: for a bench, a bin or a sign. Stand by one.");
        if !Self::has_hands_free(player) {
            return nothing;
        }
        if let Some((key, kind)) = self.damage.standing_fitting(here) {
            let mut condition = self.damage.book.condition(key.0, key.1);
            condition.hit(1.0);
            self.damage.book.set(key.0, key.1, condition);
            let physics = context.ports.physics.as_mut();
            if let Some(trunk) = self.damage.drop_trunk(key, physics) {
                self.noise.make(NoiseKind::Ratchet, here, 0.0);
                self.noise.make(
                    NoiseKind::Broke(trunk.top.heard()),
                    trunk.foot_ecef,
                    impact_energy_j(CUT_SOUNDS_KG, f64::from(FALLS_AT_M_S)),
                );
                let away = falls_away(&trunk, here);
                self.damage.fell(key, &trunk, away, context);
            }
            let line = format!("a player took a {} apart", kind.name());
            context.ports.telemetry.log(Severity::Info, "play", &line);
            return format!("{name}: you took the {} apart.", kind.name());
        }
        let far = |foot: Geodetic, top: Top| {
            is_bolted(top)?;
            from_fitting(here, foot, top).filter(|far| *far <= BOLT_REACH_M)
        };
        let afloat = self.ground.posts_afloat();
        let posts = self
            .ground
            .built_worked()
            .map(|(tile, worked)| (tile.id, worked.posts.as_slice()))
            .chain(afloat.iter().map(|(tile, posts)| (*tile, posts.as_slice())));
        let Some((key, foot, top)) = self.damage.fallen(posts, &far) else {
            return nothing;
        };
        let kind = is_bolted(top).map_or("", FittingKind::name);
        let at = foot.to_ecef();
        let mut players = self.players.values();
        let is_in_the_way = |player: &Player| {
            let here = player.place.to_ecef();
            here.distance(at) < CLEAR_M || from_side(here, foot, top).is_some_and(|m| m <= 0.0)
        };
        if players.any(is_in_the_way) {
            return format!("{name}: stand clear of where the {kind} was.");
        }
        self.damage.book.set(key.0, key.1, Condition::AS_BUILT);
        self.damage.sweep(key, context);
        self.noise.make(NoiseKind::Ratchet, here, 0.0);
        let line = format!("a player put a {kind} together again");
        context.ports.telemetry.log(Severity::Info, "play", &line);
        format!("{name}: the {kind} is together again.")
    }

    /// The tree an axe in the hand of a player reaches, if there is one: any beside them, or
    /// with `faces` only one before them.
    fn tree_by(&self, player: &Player, faces: bool) -> Option<StandingKey> {
        let rules = &self.felling;
        if rules.enabled < 0.5 || self.damage.rules.enabled < 0.5 || !Self::has_hands_free(player) {
            return None;
        }
        let frame = LocalFrame::at(player.place);
        let ahead = ow_character::heading_vector(player.character.facing_rad);
        self.damage
            .trunks
            .iter()
            .filter(|(_, trunk)| matches!(trunk.top, Top::Crown(..)))
            .filter_map(|(key, trunk)| {
                let to = frame.to_local(trunk.foot_ecef);
                let far_m = to.x.hypot(to.z) - trunk.radius_m;
                let is_before = !faces || to.x * ahead.x + to.z * ahead.z > 0.0;
                let is_level = to.y.abs() < TREE_FOOT_M;
                (is_before && is_level && far_m <= rules.reach_m).then_some((*key, far_m))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(key, _)| key)
    }

    /// What can be done with an axe in the hand.
    pub(in crate::play::server) fn chop_prompt(
        &self,
        player: &Player,
        name: &str,
    ) -> Option<String> {
        self.windfall_prompt(player, name).or_else(|| {
            self.tree_by(player, false)
                .map(|_| format!("{name}. R chops at the tree"))
        })
    }

    /// A blow with what is in a player's hand, where it is an axe and a tree stands before them:
    /// takes its share of the trunk, and with the last one the tree comes down away from them
    /// and leaves lumber.
    pub(in crate::play::server) fn chop(&mut self, peer: PeerId, context: &mut ServerContext<'_>) {
        let rules = self.felling;
        let Some(player) = self.players.get(&peer) else {
            return;
        };
        let held = player.inventory.held(&self.town.catalogue);
        if !held.is_some_and(|item| item.effect == Effect::Fell) {
            return;
        }
        let here = player.place;
        if self.chops_windfall(peer, context) {
            return;
        }
        let Some(key) = (self.players.get(&peer)).and_then(|it| self.tree_by(it, true)) else {
            return;
        };
        let Some(trunk) = self.damage.trunks.get(&key) else {
            return;
        };
        let (foot, height_m) = (trunk.foot, trunk.height_m);
        let is_palm = matches!(trunk.top, Top::Crown(TreeKind::Palm, _));
        let mut condition = self.damage.book.condition(key.0, key.1);
        let is_down = condition.hit(rules.blow_takes(trunk.radius_m));
        self.damage.book.set(key.0, key.1, condition);
        self.noise.make(
            NoiseKind::Struck(Material::Steel, Material::Wood),
            foot.to_ecef(),
            impact_energy_j(CHOP_SOUNDS_KG, CHOPS_AT_M_S),
        );
        if let Some(player) = self.players.get_mut(&peer) {
            let left_s = player.character.stamina_s - rules.takes_s.max(0.0);
            player.character.stamina_s = left_s.max(0.0);
        }
        if !is_down {
            return;
        }
        let physics = context.ports.physics.as_mut();
        if let Some(trunk) = self.damage.drop_trunk(key, physics) {
            let away = falls_away(&trunk, here.to_ecef());
            self.noise.make(
                NoiseKind::Broke(Material::Wood),
                trunk.foot_ecef,
                impact_energy_j(trunk.breaking_kg(), f64::from(FALLS_AT_M_S)),
            );
            self.damage
                .fell(key, &trunk, away * TREE_FALLS_TIMES, context);
            self.damage.felled_by_hand += 1;
        }
        // The trunk of a palm is all fibres.
        let lumber = if is_palm {
            0
        } else {
            rules.lumber_in(height_m)
        };
        self.leave_lumber(lumber, (foot, here), context);
        // A wild tree is nobody's.
        let law = if super::is_wild(&key) {
            ""
        } else {
            self.offend_if_seen(peer, ow_agents::Offence::Damage, context)
        };
        let now = context.clock.simulated_seconds();
        let said = match lumber {
            0 => format!("The tree is down.{law}"),
            1 => format!("The tree is down, and there is a piece of lumber in it.{law}"),
            _ => format!("The tree is down, and there are {lumber} pieces of lumber in it.{law}"),
        };
        if let Some(player) = self.players.get_mut(&peer) {
            player.said = Some((said, now + TOLD_FOR_S));
        }
        let line = "a player felled a tree with an axe";
        context.ports.telemetry.log(Severity::Info, "play", line);
    }

    /// A player's blow lands on what stands along a street, on a dock or in a yard, if any is
    /// before them. Bare hands and what is held do something to what stands loose and is light;
    /// a sledgehammer, which `is_sledge` says it is whatever they hold, to anything on bolts, the
    /// less the heavier it is. Returns whether it met any, and whether that came down.
    pub(in crate::play::server) fn strike_street(
        &mut self,
        peer: PeerId,
        (heading_rad, is_sledge): (f64, bool),
        context: &mut ServerContext<'_>,
    ) -> Option<bool> {
        let rules = &self.town.goods.rules;
        let player = self.players.get(&peer).filter(|_| rules.enabled >= 0.5)?;
        let held = player.inventory.held(&self.town.catalogue);
        let is_sledge = is_sledge || held.is_some_and(|item| item.effect == Effect::Demolish);
        let swing = player.inventory.swing(&self.town.catalogue);
        let energy_j = if is_sledge {
            SLEDGE_J
        } else {
            HAND_J * swing.harm_times
        };
        let frame = LocalFrame::at(player.place);
        let ahead = frame.direction_to_world(ow_character::heading_vector(heading_rad));
        let reach_m = BLOW_REACH_M + swing.reach_m;
        let lands = frame.origin + frame.up * LANDS_HIGH_M + ahead * (reach_m * 0.5);
        let by_hand_kg = rules.by_hand_kg;
        let yields = |kind: FittingKind| {
            let is_loose = matches!(kind, FittingKind::Outdoor(_));
            is_sledge || (is_loose && kind.mass_kg() <= by_hand_kg)
        };
        let (key, kind) = (self.damage).met_by_blow(lands, reach_m * 0.5, &yields)?;
        let share = rules.topple_share(energy_j, kind.mass_kg());
        let sends_off = ahead.as_vec3() * KNOCKED_OFF_M_S;
        let blow = Blow {
            by: peer,
            energy_j,
            push: sends_off,
        };
        Some(self.thing_is_hit(key, (share, lands), blow, context))
    }

    /// What is thrown by somebody comes against a body at `at`, in Earth-centred metres: if that
    /// is something that stands out of doors and the throw is hard enough for it to matter, it
    /// takes its share, and may go over.
    pub(in crate::play::server) fn thing_is_hit_by(
        &mut self,
        (by, body, at): (PeerId, BodyId, DVec3),
        (mass_kg, velocity): (f64, DVec3),
        context: &mut ServerContext<'_>,
    ) {
        let rules = &self.town.goods.rules;
        let Some((key, kind)) = self.damage.thing_of(body).filter(|_| rules.enabled >= 0.5) else {
            return;
        };
        let Some(top) = self.damage.trunks.get(&key).map(|trunk| trunk.top) else {
            return;
        };
        let energy_j = 0.5 * mass_kg * velocity.length_squared();
        let share = rules.topple_share(energy_j, kind.mass_kg());
        let is_light = kind.mass_kg() <= rules.by_hand_kg;
        if !is_light || share < THROWN_LEAST_SHARE || is_bolted(top).is_none() {
            return;
        }
        let blow = Blow {
            by,
            energy_j,
            push: (velocity * THROWN_SENDS_OFF).as_vec3(),
        };
        self.thing_is_hit(key, (share, at), blow, context);
    }

    /// What stands out of doors takes `share` of what holds it up away at `at`, in Earth-centred
    /// metres, and comes down when none is left. Returns whether it did.
    fn thing_is_hit(
        &mut self,
        key: StandingKey,
        (share, at): (f64, DVec3),
        blow: Blow,
        context: &mut ServerContext<'_>,
    ) -> bool {
        let of = (self.damage.trunks.get(&key)).map_or(Material::Wood, |it| it.top.heard());
        let mut condition = self.damage.book.condition(key.0, key.1);
        let is_down = condition.hit(share);
        self.damage.book.set(key.0, key.1, condition);
        let by_steel = blow.energy_j >= SLEDGE_J;
        let with = if by_steel {
            Material::Steel
        } else {
            Material::Wood
        };
        self.noise
            .make(NoiseKind::Struck(with, of), at, blow.energy_j);
        let over = (self.damage.trunks.get(&key)).and_then(|it| match it.top {
            Top::Fitting(kind, _) => heard_of::goes_over(kind),
            _ => None,
        });
        if by_steel && over == Some(NoiseKind::HollowBoom) {
            // What is empty within answers a hammer without going over.
            self.noise.make(NoiseKind::HollowBoom, at, blow.energy_j);
        }
        if !is_down {
            return false;
        }
        let physics = context.ports.physics.as_mut();
        let Some(trunk) = self.damage.drop_trunk(key, physics) else {
            return false;
        };
        self.damage.fell(key, &trunk, blow.push, context);
        self.damage.felled_by_hand += 1;
        let law = self.offend_if_seen(blow.by, ow_agents::Offence::Damage, context);
        let now = context.clock.simulated_seconds();
        if !law.is_empty()
            && let Some(player) = self.players.get_mut(&blow.by)
        {
            player.said = Some((law.trim_start().to_owned(), now + TOLD_FOR_S));
        }
        let line = "a player knocked over what stood along the street";
        context.ports.telemetry.log(Severity::Info, "play", line);
        true
    }

    /// Lays lumber by the stump at `foot`, on the side of whoever stands at `here`.
    pub(in crate::play::server) fn leave_lumber(
        &mut self,
        count: u32,
        (foot, here): (Geodetic, Geodetic),
        context: &mut ServerContext<'_>,
    ) {
        let mut made = self.town.catalogue.items();
        let lumber = made.find(|item| item.effect == Effect::Build);
        let Some(lumber) = lumber.filter(|_| count > 0).cloned() else {
            return;
        };
        let frame = LocalFrame::at(foot);
        let to = frame.to_local(here.to_ecef());
        let by = DVec3::new(to.x, 0.0, to.z).normalize_or(DVec3::X) * LUMBER_BY_M;
        let mut place = Geodetic::from_ecef(frame.to_world(by));
        place.height_m = self
            .ground
            .surface_m(place.latitude_rad, place.longitude_rad, foot.height_m)
            .unwrap_or(foot.height_m);
        let across_rad = to.x.atan2(-to.z) + std::f64::consts::FRAC_PI_2;
        let now = context.clock.simulated_seconds();
        let lies = (place, (across_rad, 0.0));
        self.equipment.lay(&lumber, count, lies, now, context.world);
    }

    /// Knocks through the wall in front of a player. Returns what to say about it.
    pub(in crate::play::server) fn knock_through_by_hand(
        &mut self,
        peer: PeerId,
        item: &Item,
        context: &mut ServerContext<'_>,
    ) -> String {
        let name = &item.name;
        let Some(player) = self.players.get(&peer) else {
            return String::new();
        };
        let place = player.place;
        let found = Some(player)
            .filter(|player| Self::has_hands_free(player))
            .and_then(|_| self.wall_by(place));
        let Some((key, section)) = found else {
            let facing_rad = player.character.facing_rad;
            let met = self
                .beat_panel(peer, (facing_rad, true), context)
                .or_else(|| self.strike_street(peer, (facing_rad, true), context));
            if let Some(is_broken) = met {
                return if is_broken {
                    format!("{name}: you knocked it to pieces.")
                } else {
                    format!("{name}: it still stands. Strike again.")
                };
            }
            return format!("{name}: for a wall or something that stands outdoors. Stand by one.");
        };
        if player.character.stamina_s < BLOWS_TAKE_S {
            return format!("{name}: you are out of breath. Wait a moment.");
        }
        let Some(building) = self.building(key).cloned() else {
            return String::new();
        };
        if !self.bring_down(context, key, &building, section, true) {
            return format!("{name}: there is no more wall here.");
        }
        if let Some(player) = self.players.get_mut(&peer) {
            player.character.stamina_s -= BLOWS_TAKE_S;
        }
        let _ = self.offend_at_building(peer, key, context);
        let line = "a player knocked through a wall";
        context.ports.telemetry.log(Severity::Info, "play", line);
        format!("{name}: you knocked through the wall.")
    }

    /// The building with a wall that still stands within reach of a place, and which section of
    /// it is nearest.
    fn wall_by(&self, place: Geodetic) -> Option<(BuildingKey, u32)> {
        let at = GeoPoint::new(place.longitude_deg(), place.latitude_deg());
        let here = place.to_ecef();
        let mut nearest: Option<(BuildingKey, u32, f64)> = None;
        for (tile, worked) in self.ground.built_worked() {
            let buildings = (0_u32..).zip(&tile.buildings).zip(&worked.reaches);
            for ((index, building), reach) in buildings {
                let is_near = reach.is_some_and(|(middle, reach_m)| {
                    middle.distance(here) < reach_m + WALL_REACH_M
                });
                let object = ObjectKey::new(ObjectKind::Building, index);
                let condition = self.damage.book.condition(tile.id, object);
                if !is_near || condition.is_destroyed() {
                    continue;
                }
                let Some((faced, away_m)) = wall_section_near(building, at) else {
                    continue;
                };
                // Beside a hole, what still stands at its edge is what there is to hit.
                let edge = |section: &u32| {
                    let hole = breach_of(building, *section)?;
                    let middle = Geodetic::from_degrees(
                        hole.point.latitude_deg,
                        hole.point.longitude_deg,
                        place.height_m,
                    );
                    let far_m = middle.to_ecef().distance(here) - hole.width_m * 0.5;
                    (far_m <= WALL_REACH_M).then_some((*section, far_m))
                };
                let standing = if condition.wall_is_lost(faced) {
                    (0..WALL_SECTIONS)
                        .filter(|section| !condition.wall_is_lost(*section))
                        .filter_map(|section| edge(&section))
                        .min_by(|a, b| a.1.total_cmp(&b.1))
                        .map(|(section, _)| section)
                } else {
                    Some(faced)
                };
                let Some(section) = standing else {
                    continue;
                };
                let is_level = breach_of(building, section).is_some_and(|hole| {
                    (place.height_m - f64::from(hole.base_m)).abs() < WALL_FOOT_M
                });
                if is_level
                    && away_m <= WALL_REACH_M
                    && nearest.is_none_or(|(.., least)| away_m < least)
                {
                    nearest = Some(((tile.id, index), section, away_m));
                }
            }
        }
        nearest.map(|(key, section, _)| (key, section))
    }

    /// Cuts out the length of fence in front of a player. Returns what to
    /// say about it.
    pub(in crate::play::server) fn cut_by_hand(
        &mut self,
        peer: PeerId,
        item: &Item,
        context: &mut ServerContext<'_>,
    ) -> String {
        let name = &item.name;
        let Some(player) = self.players.get(&peer) else {
            return String::new();
        };
        let here = player.place.to_ecef();
        let found = Some(player)
            .filter(|player| Self::has_hands_free(player))
            .and_then(|_| self.damage.standing_fence(here));
        let Some(key) = found else {
            return format!("{name}: for a fence. Stand by one.");
        };
        let mut condition = self.damage.book.condition(key.0, key.1);
        condition.hit(1.0);
        self.damage.book.set(key.0, key.1, condition);
        let physics = context.ports.physics.as_mut();
        if let Some(trunk) = self.damage.drop_trunk(key, physics) {
            let away = falls_away(&trunk, here);
            self.noise.make(
                NoiseKind::Broke(trunk.top.heard()),
                trunk.foot_ecef,
                impact_energy_j(CUT_SOUNDS_KG, f64::from(FALLS_AT_M_S)),
            );
            self.damage.fell(key, &trunk, away, context);
        }
        context
            .ports
            .telemetry
            .log(Severity::Info, "play", "a player cut through a fence");
        format!("{name}: you cut through the fence.")
    }

    /// Puts back the length of fence that is down in front of a player, for
    /// one use of `item`. Returns what to say about it, `None` when no
    /// fence is down there.
    pub(in crate::play::server) fn put_up_by_hand(
        &mut self,
        peer: PeerId,
        item: &Item,
        context: &mut ServerContext<'_>,
    ) -> Option<String> {
        let name = &item.name;
        let player = self
            .players
            .get(&peer)
            .filter(|p| Self::has_hands_free(p))?;
        let posts = self
            .ground
            .built_worked()
            .map(|(tile, worked)| (tile.id, worked.posts.as_slice()));
        let (key, foot, top) = self.damage.fallen_fence(posts, player.place.to_ecef())?;
        let in_the_way = |player: &Player| {
            from_fence(player.place.to_ecef(), foot, top).is_some_and(|far| far < CLEAR_M)
        };
        if self.players.values().any(in_the_way) {
            return Some(format!("{name}: stand clear of where the fence was."));
        }
        self.players
            .get_mut(&peer)?
            .inventory
            .use_item(&item.id, &self.town.catalogue)
            .ok()?;
        self.damage.book.set(key.0, key.1, Condition::AS_BUILT);
        context
            .ports
            .telemetry
            .log(Severity::Info, "play", "a player put a fence back up");
        Some(format!("{name}: used. The fence is up again."))
    }
}

impl Damage {
    /// Takes away what lies about of something that is put together again.
    pub(in crate::play::server) fn sweep(
        &mut self,
        key: StandingKey,
        context: &mut ServerContext<'_>,
    ) {
        let is_of_it = |piece: &super::PieceUnit| piece.of == Some(key);
        for piece in self.pieces.iter().filter(|piece| is_of_it(piece)) {
            if let Some(body) = piece.body {
                let _ = context.ports.physics.remove_body(body);
            }
            context.world.despawn(piece.entity);
        }
        self.pieces.retain(|piece| !is_of_it(piece));
    }
}

/// The way a cut length falls: level, away from whoever stands at `from`.
fn falls_away(trunk: &Trunk, from: DVec3) -> Vec3 {
    let up = LocalFrame::at(trunk.foot).up;
    let away = trunk.foot_ecef - from;
    (away - up * away.dot(up))
        .normalize_or(DVec3::ZERO)
        .as_vec3()
        * FALLS_AT_M_S
}
