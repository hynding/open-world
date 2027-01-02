//! Balloons and thrusters that the line launcher hangs on things.
//!
//! Besides lines a launcher shoots lift balloons, which carry up what they hang on, and gas
//! thrusters, which push it along. Each player sets how strong theirs are, when the thrusters
//! go off and which way they push, from a list that works from the seat of a car as well. What
//! they hang on stays a body in the physics: here it only gets its forces. How hard those are
//! is in [`ow_character`].

use super::haul::{End, TOLD_FOR_S, stretched};
use super::lines::aim_of;
use super::town::Panel;
use super::{PlayServer, Player};
use crate::{ServerContext, spawn_replicated};
use ow_character::{
    Balloon, Burn, Fires, HOLDS_FAST_KG, Hauled, LIFTER_STEPS, LifterRules, Thruster, next_step,
    strength_of, turns_share,
};
use ow_entity::{Entity, World};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, Quat, Transform, Vec3};
use ow_port_net::PeerId;
use ow_port_physics::BodyId;
use ow_port_telemetry::Severity;
use ow_session::{Appearance, Dents, PlayerInput, PrimitiveShape, StandIn};
use ow_sound::NoiseKind;
use ow_vehicles::CarControls;
use std::collections::BTreeMap;

/// How long the line of a balloon is, in metres, how thick it is drawn and its colour.
const TETHER_M: f64 = 2.6;
const TETHER_THICK_M: f32 = 0.03;
const TETHER_COLOR: [f32; 4] = [0.75, 0.72, 0.62, 1.0];
/// How wide a balloon is at its weakest and at its strongest, in metres, and how high it is
/// against that.
const WIDE_M: (f32, f32) = (1.5, 2.7);
const TALL_SHARE: f32 = 1.28;
/// How large an empty balloon is against a full one.
const EMPTY_SHARE: f64 = 0.16;
/// How soon a balloon swings over to where the wind and its lift take it, in seconds.
const SWINGS_IN_S: f64 = 0.35;
/// How hard the wind pushes a full balloon, in newtons for each metre per second squared and
/// each square metre it shows.
const WIND_N: f64 = 0.3;
/// Balloons that are let go of are seen for so long, in seconds, and rise so fast, in metres
/// per second.
const FLOATS_OFF_S: f64 = 7.0;
const FLOATS_M_S: f64 = 4.5;
/// How large a thruster is, in metres, and how long the gas behind it is at its strongest.
const THRUSTER_M: Vec3 = Vec3::new(0.42, 0.42, 0.85);
const PLUME_M: f32 = 4.2;
const PLUME_COLOR: [f32; 4] = [0.9, 0.95, 1.0, 1.0];
/// The colours of the balloons and the thrusters of one player after another, linear.
const COLORS: [[f32; 4]; 6] = [
    [0.78, 0.16, 0.06, 1.0],
    [0.03, 0.36, 0.42, 1.0],
    [0.82, 0.46, 0.04, 1.0],
    [0.3, 0.1, 0.42, 1.0],
    [0.12, 0.4, 0.1, 1.0],
    [0.62, 0.09, 0.28, 1.0],
];
/// The air and the gravity lifters are made for.
const USUAL_AIR_KG_M3: f64 = 1.225;
const USUAL_GRAVITY_M_S2: f64 = 9.81;

/// What a launcher shoots.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum Head {
    /// The hooks of a line.
    #[default]
    Line,
    Balloon,
    Thruster,
}

impl Head {
    fn next(self) -> Self {
        match self {
            Self::Line => Self::Balloon,
            Self::Balloon => Self::Thruster,
            Self::Thruster => Self::Line,
        }
    }

    fn words(self) -> &'static str {
        match self {
            Self::Line => "lines",
            Self::Balloon => "balloons",
            Self::Thruster => "thrusters",
        }
    }
}

/// How a player has set what their launcher hangs on things.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Kit {
    head: Head,
    balloons_up: bool,
    balloon_step: u8,
    thruster_step: u8,
    fires: Fires,
}

impl Default for Kit {
    fn default() -> Self {
        Self {
            head: Head::Line,
            balloons_up: false,
            balloon_step: 3,
            thruster_step: 3,
            fires: Fires::AtOnce,
        }
    }
}

/// What a lifter is, and how it is drawn.
enum Works {
    Balloon {
        balloon: Balloon,
        line: Entity,
        /// Which way it stands from where it is made fast, a unit direction in the world.
        stands: DVec3,
        /// How high it was let up, in metres.
        from_m: f64,
    },
    Thruster {
        thruster: Thruster,
        /// Which way it pushes, a unit direction in the axes of what it hangs on.
        way: Vec3,
        plume: Option<Entity>,
        /// How fast what it hangs on went at the last tick, in metres per second.
        went: Option<Vec3>,
    },
}

/// One balloon or thruster that hangs on something.
struct Lifter {
    by: PeerId,
    end: End,
    body: BodyId,
    /// Which way the surface it is made fast to looks, in the axes of that.
    out: Vec3,
    color: [f32; 4],
    entity: Entity,
    works: Works,
}

impl Lifter {
    fn head(&self) -> Head {
        match self.works {
            Works::Balloon { .. } => Head::Balloon,
            Works::Thruster { .. } => Head::Thruster,
        }
    }

    /// Whether it moves what it hangs on now.
    fn is_at_work(&self) -> bool {
        match &self.works {
            Works::Balloon { balloon, .. } => balloon.full > 0.2,
            Works::Thruster { thruster, .. } => thruster.burn == Burn::On,
        }
    }

    fn take_away(&self, world: &mut World) {
        world.despawn(self.entity);
        match self.works {
            Works::Balloon { line, .. } => world.despawn(line),
            Works::Thruster { plume, .. } => plume.is_some_and(|plume| world.despawn(plume)),
        };
    }
}

/// What has come of balloons and thrusters in a session, kept as a resource of the server's
/// world for checks and tools to read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct LifterWatch {
    /// How many balloons and how many thrusters have been hung on something.
    pub hung: [u32; 2],
    /// How many balloons and how many thrusters hang on something now.
    pub hanging: [usize; 2],
    /// How many thrusters push now.
    pub firing: usize,
    /// How many balloons were burst.
    pub burst: u32,
    /// Where what each of them hangs on is, in the order they were hung.
    pub places: Vec<Geodetic>,
    /// Where each balloon is.
    pub balloons: Vec<Geodetic>,
}

/// The balloons and thrusters of a session.
pub(super) struct Lifters {
    pub(super) rules: LifterRules,
    kits: BTreeMap<PeerId, Kit>,
    hung: Vec<Lifter>,
    /// Balloons that were let go of, and until when they are seen, in seconds of play.
    loose: Vec<(Entity, f64)>,
    watch: LifterWatch,
}

impl Lifters {
    pub(super) fn new(rules: LifterRules) -> Self {
        Self {
            rules,
            kits: BTreeMap::new(),
            hung: Vec::new(),
            loose: Vec::new(),
            watch: LifterWatch::default(),
        }
    }

    fn kit(&self, peer: PeerId) -> Kit {
        self.kits.get(&peer).copied().unwrap_or_default()
    }

    /// What the launcher of a player shoots.
    pub(super) fn head_of(&self, peer: PeerId) -> Head {
        self.kit(peer).head
    }

    /// How many balloons and how many thrusters of a player hang on something.
    fn out(&self, peer: PeerId) -> [usize; 2] {
        let of = |head| {
            let own = self.hung.iter().filter(|one| one.by == peer);
            own.filter(|one| one.head() == head).count()
        };
        [of(Head::Balloon), of(Head::Thruster)]
    }

    /// Whether any thruster of a player pushes, or is about to.
    fn is_lit(&self, peer: PeerId) -> bool {
        self.hung.iter().any(|one| {
            let Works::Thruster { thruster, .. } = &one.works else {
                return false;
            };
            one.by == peer && thruster.burn != Burn::Off
        })
    }

    /// What the wheel and the brake of each car do that a balloon or a thruster moves while
    /// nobody drives it: nothing, or it would stand on its brakes.
    pub(super) fn moved_cars(&self) -> impl Iterator<Item = (BodyId, CarControls)> + '_ {
        let at_work = self.hung.iter().filter(|one| one.is_at_work());
        at_work.map(|one| (one.body, CarControls::default()))
    }
}

/// How large a balloon is that is set so strong, in metres.
fn balloon_m(step: u8) -> Vec3 {
    let wide = WIDE_M.0 + (WIDE_M.1 - WIDE_M.0) * strength_of(step) as f32;
    Vec3::new(wide, wide * TALL_SHARE, wide)
}

fn figure(kind: StandIn, size: Vec3, color: [f32; 4]) -> Appearance {
    Appearance::Figure {
        kind,
        size,
        color,
        ground_drop: 0.0,
        dents: Dents::NONE,
    }
}

/// The turn that takes the axis `from` to the unit direction `to`.
fn turned_to(from: Vec3, to: Vec3) -> Quat {
    let axis = from.cross(to);
    if axis.length() < 1e-4 {
        return if from.dot(to) > 0.0 {
            Quat::IDENTITY
        } else {
            let aside = from.cross(Vec3::X);
            let axis = if aside.length() < 0.1 { Vec3::Y } else { aside };
            Quat::from_axis_angle(axis.normalize_or(Vec3::Y), std::f32::consts::PI)
        };
    }
    let angle = from.dot(to).clamp(-1.0, 1.0).acos();
    Quat::from_axis_angle(axis.normalize_or(Vec3::Y), angle)
}

fn count_words(count: usize, one: &str, many: &str) -> String {
    format!("{count} {}", if count == 1 { one } else { many })
}

impl PlayServer {
    /// What can be done with a launcher that is set to balloons or thrusters. None for one that
    /// shoots lines.
    pub(super) fn lifter_prompt(&self, peer: PeerId, name: &str) -> Option<String> {
        let kit = self.lifters.kit(peer);
        let [balloons, thrusters] = self.lifters.out(peer);
        Some(match kit.head {
            Head::Line => return None,
            Head::Balloon => {
                let up = match (balloons, kit.balloons_up) {
                    (0, _) => "",
                    (_, false) => ". Press Q to fill them",
                    (_, true) => ". Press Q to let the gas out",
                };
                let out = count_words(balloons, "balloon", "balloons");
                format!("{name}: {out} out. R hangs one{up}. C with Q for more")
            }
            Head::Thruster => {
                let fire = match (thrusters, self.lifters.is_lit(peer)) {
                    (0, _) => "",
                    (_, false) => ". Press Q to fire them",
                    (_, true) => ". Press Q to stop them",
                };
                let out = count_words(thrusters, "thruster", "thrusters");
                format!("{name}: {out} out. R hangs one{fire}. C with Q for more")
            }
        })
    }

    /// What somebody in the seat of a vehicle is told about the lifters they have out.
    pub(super) fn lifter_seat_prompt(&self, peer: PeerId) -> Option<&'static str> {
        let [balloons, thrusters] = self.lifters.out(peer);
        if thrusters > 0 {
            return Some(if self.lifters.is_lit(peer) {
                "Press Q to stop your thrusters. C with Q for more"
            } else {
                "Press Q to fire your thrusters. C with Q for more"
            });
        }
        (balloons > 0).then(|| {
            if self.lifters.kit(peer).balloons_up {
                "Press Q to let the gas out of your balloons. C with Q for more"
            } else {
                "Press Q to fill your balloons. C with Q for more"
            }
        })
    }

    /// Whether a player has a launcher ready, or sits in a car and has something hung out.
    pub(super) fn minds_lifters(&self, peer: PeerId, player: &Player) -> bool {
        let in_seat = player.driving.is_some() || player.along.is_some();
        self.has_launcher(player) || in_seat && self.lifters.out(peer) != [0, 0]
    }

    /// The push control for whoever has a launcher ready, or sits in a car and has something
    /// hung out: fills the balloons or fires the thrusters, or opens the list of both when they
    /// stoop. Returns whether the press was used up.
    pub(super) fn lifters_pressed(
        &mut self,
        peer: PeerId,
        crouches: bool,
        context: &mut ServerContext<'_>,
    ) -> bool {
        let Some(player) = self.players.get(&peer) else {
            return false;
        };
        if self.lifters.rules.enabled < 0.5 {
            return false;
        }
        if !self.minds_lifters(peer, player) {
            return false;
        }
        let ready = self.has_launcher(player);
        let in_seat = !ready;
        let [_, thrusters] = self.lifters.out(peer);
        if crouches {
            let is_open = matches!(player.panel, Panel::Lifters { .. });
            if let Some(player) = self.players.get_mut(&peer) {
                player.panel = if is_open {
                    Panel::Closed
                } else {
                    Panel::Lifters {
                        said: String::new(),
                    }
                };
            }
            return true;
        }
        let said = match self.lifters.head_of(peer) {
            Head::Line if ready => return false,
            _ if in_seat && thrusters > 0 => self.turn_thrusters(peer, context),
            _ if in_seat => self.turn_balloons(peer, context),
            Head::Balloon => self.turn_balloons(peer, context),
            Head::Line | Head::Thruster => self.turn_thrusters(peer, context),
        };
        self.tell_lifters(peer, said, context);
        true
    }

    fn tell_lifters(&mut self, peer: PeerId, said: String, context: &ServerContext<'_>) {
        let until_s = context.clock.simulated_seconds() + TOLD_FOR_S;
        if let Some(player) = self.players.get_mut(&peer)
            && !said.is_empty()
        {
            player.said = Some((said, until_s));
        }
    }

    /// Fills all the balloons of a player, or lets the gas out. Returns what to say about it.
    fn turn_balloons(&mut self, peer: PeerId, context: &mut ServerContext<'_>) -> String {
        let [balloons, _] = self.lifters.out(peer);
        if balloons == 0 {
            return "You have no balloon out. R hangs one where you look.".to_owned();
        }
        let kit = self.lifters.kits.entry(peer).or_default();
        kit.balloons_up = !kit.balloons_up;
        let up = kit.balloons_up;
        let physics = context.ports.physics.as_ref();
        for one in &mut self.lifters.hung {
            let Works::Balloon {
                balloon, from_m, ..
            } = &mut one.works
            else {
                continue;
            };
            if one.by != peer {
                continue;
            }
            balloon.is_up = up;
            if let Some((at, _)) = one.end.state(physics) {
                if up {
                    *from_m = Geodetic::from_ecef(at).height_m;
                    self.noise.make(NoiseKind::GasFills, at, 0.0);
                } else {
                    self.noise.make(NoiseKind::AirBrake, at, 0.0);
                }
            }
        }
        if up {
            "Your balloons fill.".to_owned()
        } else {
            "You let the gas out of your balloons.".to_owned()
        }
    }

    /// Fires all the thrusters of a player as they are set to go off, or stops them. Returns
    /// what to say about it.
    fn turn_thrusters(&mut self, peer: PeerId, context: &mut ServerContext<'_>) -> String {
        let [_, thrusters] = self.lifters.out(peer);
        if thrusters == 0 {
            return "You have no thruster out. R hangs one where you look.".to_owned();
        }
        let was_lit = self.lifters.is_lit(peer);
        let (rules, fires) = (self.lifters.rules, self.lifters.kit(peer).fires);
        let mut lit = 0;
        for one in &mut self.lifters.hung {
            let Works::Thruster { thruster, .. } = &mut one.works else {
                continue;
            };
            if one.by != peer {
                continue;
            }
            if was_lit {
                thruster.burn = Burn::Off;
            } else if thruster.can_light() {
                thruster.light(fires, &rules);
                lit += 1;
                if let Some((at, _)) = one.end.state(context.ports.physics.as_ref()) {
                    self.noise.make(NoiseKind::Ratchet, at, 0.0);
                }
            }
        }
        match (was_lit, lit, fires) {
            (true, ..) => "Your thrusters stop.".to_owned(),
            (_, 0, _) => "Your thrusters are empty. They fill again by themselves.".to_owned(),
            (_, _, Fires::AtOnce) => "Your thrusters fire.".to_owned(),
            (_, _, Fires::Later) => {
                format!("Your thrusters fire in {:.0} seconds.", rules.waits_s)
            }
            (_, _, Fires::Knocked) => {
                "Your thrusters fire as soon as something is knocked.".to_owned()
            }
        }
    }

    /// The lines of the list of what a player's launcher hangs on things.
    pub(super) fn lifter_lines(&self, peer: PeerId, said: &str) -> Vec<String> {
        let kit = self.lifters.kit(peer);
        let [balloons, thrusters] = self.lifters.out(peer);
        let most = LIFTER_STEPS;
        let fires = match kit.fires {
            Fires::AtOnce => "Thrusters fire at once".to_owned(),
            Fires::Later => format!(
                "Thrusters fire after {:.0} seconds",
                self.lifters.rules.waits_s
            ),
            Fires::Knocked => "Thrusters fire when knocked".to_owned(),
        };
        let out = format!(
            "{}, {} out",
            count_words(balloons, "balloon", "balloons"),
            count_words(thrusters, "thruster", "thrusters")
        );
        vec![
            out,
            said.to_owned(),
            if kit.balloons_up {
                "1 Let the gas out of the balloons".to_owned()
            } else {
                "1 Fill the balloons".to_owned()
            },
            if self.lifters.is_lit(peer) {
                "2 Stop the thrusters".to_owned()
            } else {
                "2 Fire the thrusters".to_owned()
            },
            format!("3 Balloon strength: {} of {most}", kit.balloon_step),
            format!("4 Thruster strength: {} of {most}", kit.thruster_step),
            format!("5 {fires}"),
            "6 Point the thrusters where you look".to_owned(),
            format!("7 The launcher shoots {}", kit.head.words()),
            "8 Let them all go".to_owned(),
            "0 Close".to_owned(),
        ]
    }

    /// Acts on a line of that list, counted from 0.
    pub(super) fn choose_lifters(
        &mut self,
        peer: PeerId,
        line: usize,
        input: &PlayerInput,
        context: &mut ServerContext<'_>,
    ) {
        let said = match line {
            0 => self.turn_balloons(peer, context),
            1 => self.turn_thrusters(peer, context),
            2 | 3 => {
                let kit = self.lifters.kits.entry(peer).or_default();
                let head = if line == 2 {
                    kit.balloon_step = next_step(kit.balloon_step);
                    Head::Balloon
                } else {
                    kit.thruster_step = next_step(kit.thruster_step);
                    Head::Thruster
                };
                self.set_strength(peer, head, context.world);
                String::new()
            }
            4 => {
                let kit = self.lifters.kits.entry(peer).or_default();
                kit.fires = kit.fires.next();
                String::new()
            }
            5 => {
                let aim = self.players.get(&peer).map(|player| aim_of(player, input));
                self.point_thrusters(peer, aim, context)
            }
            6 => {
                let kit = self.lifters.kits.entry(peer).or_default();
                kit.head = kit.head.next();
                String::new()
            }
            7 => {
                let first = self.let_lifters_go(peer, Head::Balloon, context);
                let then = self.let_lifters_go(peer, Head::Thruster, context);
                if first + then == 0 {
                    "You have none out.".to_owned()
                } else {
                    "You let them all go.".to_owned()
                }
            }
            _ => return,
        };
        if let Some(player) = self.players.get_mut(&peer) {
            player.panel = Panel::Lifters { said };
        }
    }

    /// Sets all of a player's balloons or thrusters to the strength they have chosen.
    fn set_strength(&mut self, peer: PeerId, head: Head, world: &mut World) {
        let kit = self.lifters.kit(peer);
        let own = self.lifters.hung.iter_mut();
        for one in own.filter(|one| one.by == peer && one.head() == head) {
            match &mut one.works {
                Works::Balloon { balloon, .. } => {
                    balloon.step = kit.balloon_step;
                    if let Some(look) = world.get_mut::<Appearance>(one.entity) {
                        let size = balloon_m(balloon.step);
                        *look = figure(StandIn::LiftBalloon, size, one.color);
                    }
                }
                Works::Thruster { thruster, .. } => thruster.step = kit.thruster_step,
            }
        }
    }

    /// Turns all of a player's thrusters to push along `aim`, a unit direction in the world.
    fn point_thrusters(
        &mut self,
        peer: PeerId,
        aim: Option<DVec3>,
        context: &ServerContext<'_>,
    ) -> String {
        let Some(aim) = aim else {
            return String::new();
        };
        let mut turned = 0;
        for one in self.lifters.hung.iter_mut().filter(|one| one.by == peer) {
            let Works::Thruster { way, .. } = &mut one.works else {
                continue;
            };
            if let Ok(state) = context.ports.physics.body_state(one.body) {
                let own = state.transform.rotation.inverse().rotate(aim.as_vec3());
                *way = own.normalize_or(-one.out);
                turned += 1;
            }
        }
        if turned == 0 {
            "You have no thruster out. R hangs one where you look.".to_owned()
        } else {
            "They push that way now.".to_owned()
        }
    }

    /// Lets go of all the balloons or all the thrusters of a player. Returns how many.
    pub(super) fn let_lifters_go(
        &mut self,
        peer: PeerId,
        head: Head,
        context: &mut ServerContext<'_>,
    ) -> usize {
        let goes = |one: &Lifter| one.by == peer && one.head() == head;
        let (gone, stay): (Vec<_>, Vec<_>) = std::mem::take(&mut self.lifters.hung)
            .into_iter()
            .partition(goes);
        self.lifters.hung = stay;
        for one in &gone {
            self.leave_lifter(one, context);
        }
        if head == Head::Balloon
            && let Some(kit) = self.lifters.kits.get_mut(&peer)
        {
            kit.balloons_up = false;
        }
        gone.len()
    }

    /// Lets go of all the balloons or all the thrusters of a player, and returns what to say
    /// about it.
    pub(super) fn let_go_said(
        &mut self,
        peer: PeerId,
        head: Head,
        context: &mut ServerContext<'_>,
    ) -> String {
        let (words, none) = match head {
            Head::Thruster => ("You let your thrusters go.", "You have no thruster out."),
            _ => ("You let your balloons go.", "You have no balloon out."),
        };
        let gone = self.let_lifters_go(peer, head, context);
        if gone > 0 { words } else { none }.to_owned()
    }

    /// Takes a lifter off what it hung on. A balloon with gas in it floats off.
    fn leave_lifter(&mut self, one: &Lifter, context: &mut ServerContext<'_>) {
        if let Works::Balloon { balloon, line, .. } = &one.works
            && balloon.full > 0.5
        {
            context.world.despawn(*line);
            let until_s = context.clock.simulated_seconds() + FLOATS_OFF_S;
            self.lifters.loose.push((one.entity, until_s));
        } else {
            one.take_away(context.world);
        }
    }

    /// Hangs what a player's launcher is set to on what a hook meets along their aim. Returns
    /// what to say about it.
    pub(super) fn hang_lifter(
        &mut self,
        peer: PeerId,
        input: &PlayerInput,
        context: &mut ServerContext<'_>,
    ) -> String {
        let rules = self.lifters.rules;
        if rules.enabled < 0.5 {
            return "There are no balloons or thrusters in this world.".to_owned();
        }
        let kit = self.lifters.kit(peer);
        let Some(met) = self.hook_along(peer, input, context) else {
            let range_m = self.lines.rules.range_m;
            return format!("Nothing to hook there within {range_m:.0} m.");
        };
        let what = match kit.head {
            Head::Thruster => "thruster",
            _ => "balloon",
        };
        let hold = met
            .body
            .and_then(|body| self.end_on(peer, body, met.at, context));
        let Some((end, law)) = hold.filter(|(end, _)| end.mass_kg < HOLDS_FAST_KG) else {
            return format!("A {what} holds on to cars and loose things only.");
        };
        let physics = context.ports.physics.as_ref();
        let Some((body, state)) = end
            .body()
            .and_then(|body| Some((body, physics.body_state(body).ok()?)))
        else {
            return String::new();
        };
        let out = state.transform.rotation.inverse().rotate(met.normal);
        let out = out.normalize_or(Vec3::Y);
        let order = self.players.keys().position(|other| *other == peer);
        let color = COLORS[order.unwrap_or(0) % COLORS.len()];
        let world = &mut *context.world;
        let at = Transform::from_translation(met.at);
        let (entity, works) = match kit.head {
            Head::Thruster => {
                let look = figure(StandIn::GasThruster, THRUSTER_M, color);
                let works = Works::Thruster {
                    thruster: Thruster {
                        step: kit.thruster_step,
                        burn: Burn::Off,
                        gas: 1.0,
                    },
                    way: -out,
                    plume: None,
                    went: None,
                };
                (spawn_replicated(world, at, look).0, works)
            }
            _ => {
                let look = figure(StandIn::LiftBalloon, balloon_m(kit.balloon_step), color);
                let tether = Appearance::Primitive {
                    shape: PrimitiveShape::Cuboid,
                    size: Vec3::new(TETHER_THICK_M, TETHER_THICK_M, 1.0),
                    color: TETHER_COLOR,
                };
                let up = LocalFrame::at_ecef(met.at).up;
                let works = Works::Balloon {
                    balloon: Balloon {
                        step: kit.balloon_step,
                        is_up: kit.balloons_up,
                        full: 0.0,
                    },
                    line: spawn_replicated(world, stretched(met.at, met.at + up), tether).0,
                    stands: up,
                    from_m: Geodetic::from_ecef(met.at).height_m,
                };
                (spawn_replicated(world, at, look).0, works)
            }
        };
        self.noise.make(NoiseKind::Clank, met.at, 0.0);
        if kit.head == Head::Balloon && kit.balloons_up {
            self.noise.make(NoiseKind::GasFills, met.at, 0.0);
        }
        self.lifters.hung.push(Lifter {
            by: peer,
            end,
            body,
            out,
            color,
            entity,
            works,
        });
        let index = usize::from(kit.head == Head::Thruster);
        self.lifters.watch.hung[index] += 1;
        let line = format!(
            "a player hung a {what} on something of {:.0} kg",
            end.mass_kg
        );
        context.ports.telemetry.log(Severity::Info, "play", &line);
        self.drop_oldest_lifter(peer, kit.head, context);
        match (kit.head, kit.balloons_up) {
            (Head::Thruster, _) => format!("The thruster holds. Q fires it.{law}"),
            (_, true) => format!("The balloon holds and fills.{law}"),
            (_, false) => format!("The balloon holds. Q fills it.{law}"),
        }
    }

    /// Lets go of a player's oldest balloon or thruster when they have more out than anyone may.
    fn drop_oldest_lifter(&mut self, peer: PeerId, head: Head, context: &mut ServerContext<'_>) {
        let most = self.lifters.rules.most.max(1.0) as usize;
        let is_own = |one: &Lifter| one.by == peer && one.head() == head;
        let hung = &mut self.lifters.hung;
        if hung.iter().filter(|one| is_own(one)).count() > most
            && let Some(index) = hung.iter().position(is_own)
        {
            let one = hung.remove(index);
            self.leave_lifter(&one, context);
        }
    }

    /// Bursts the balloons that something flew through on its way between two places in the
    /// world, in Earth-centred metres.
    pub(super) fn burst_balloons(&mut self, ways: &[(DVec3, DVec3)], world: &mut World) {
        if ways.is_empty() || self.lifters.hung.is_empty() {
            return;
        }
        let noise = &mut self.noise;
        let watch = &mut self.lifters.watch;
        self.lifters.hung.retain(|one| {
            let Works::Balloon {
                balloon, stands, ..
            } = &one.works
            else {
                return true;
            };
            let size = balloon_m(balloon.step);
            let Some(neck) = world.get::<Transform>(one.entity) else {
                return true;
            };
            if balloon.full < 0.5 {
                return true;
            }
            let middle = neck.translation + *stands * f64::from(size.y * 0.58);
            let reach_m = f64::from(size.x * 0.5);
            let is_hit = ways.iter().any(|(from, to)| {
                let way = *to - *from;
                let along = (middle - *from).dot(way) / way.dot(way).max(1e-9);
                let nearest = *from + way * along.clamp(0.0, 1.0);
                nearest.distance(middle) <= reach_m
            });
            if is_hit {
                noise.make(NoiseKind::BalloonPop, middle, 0.0);
                watch.burst += 1;
                one.take_away(world);
            }
            !is_hit
        });
    }

    /// One tick of the balloons and the thrusters.
    pub(super) fn step_lifters(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let seconds = context.clock.simulated_seconds();
        let players = &self.players;
        let kits = &mut self.lifters.kits;
        kits.retain(|peer, _| players.contains_key(peer));
        let world = &mut *context.world;
        self.lifters.loose.retain(|(entity, until_s)| {
            let Some(at) = world
                .get_mut::<Transform>(*entity)
                .filter(|_| seconds < *until_s)
            else {
                world.despawn(*entity);
                return false;
            };
            let up = LocalFrame::at_ecef(at.translation).up;
            at.translation += up * (FLOATS_M_S * dt);
            true
        });
        if self.lifters.hung.is_empty() || dt <= 0.0 {
            self.lifters.watch.hanging = [0, 0];
            self.lifters.watch.firing = 0;
            self.lifters.watch.places.clear();
            self.lifters.watch.balloons.clear();
            world.insert_resource(self.lifters.watch.clone());
            return;
        }
        // What lifts or pushes one thing shares its weight.
        let mut sharing: BTreeMap<(BodyId, bool), f64> = BTreeMap::new();
        for one in self.lifters.hung.iter().filter(|one| one.is_at_work()) {
            let is_balloon = one.head() == Head::Balloon;
            *sharing.entry((one.body, is_balloon)).or_default() += 1.0;
        }
        let rules = self.lifters.rules;
        let mut hung = std::mem::take(&mut self.lifters.hung);
        hung.retain_mut(|one| {
            let stays = self.players.contains_key(&one.by);
            let count = sharing.get(&(one.body, one.head() == Head::Balloon));
            let share_kg = one.end.mass_kg / count.copied().unwrap_or(1.0);
            let held = stays.then(|| match one.works {
                Works::Balloon { .. } => self.lift(one, (dt, share_kg), &rules, context),
                Works::Thruster { .. } => push(one, (dt, share_kg), &rules, context),
            });
            if held.flatten().is_none() {
                one.take_away(context.world);
                return false;
            }
            true
        });
        self.lifters.hung = hung;
        self.watch_lifters(context);
    }

    fn watch_lifters(&mut self, context: &mut ServerContext<'_>) {
        let physics = context.ports.physics.as_ref();
        let Lifters { hung, watch, .. } = &mut self.lifters;
        let count = |head| hung.iter().filter(|one| one.head() == head).count();
        watch.hanging = [count(Head::Balloon), count(Head::Thruster)];
        let at_work = hung.iter().filter(|one| one.is_at_work());
        watch.firing = at_work.filter(|one| one.head() == Head::Thruster).count();
        let places = hung.iter().filter_map(|one| one.end.state(physics));
        watch.places = places.map(|(at, _)| Geodetic::from_ecef(at)).collect();
        let balloons = hung.iter().filter(|one| one.head() == Head::Balloon);
        watch.balloons = balloons
            .filter_map(|one| context.world.get::<Transform>(one.entity))
            .map(|at| Geodetic::from_ecef(at.translation))
            .collect();
        context.world.insert_resource(watch.clone());
    }

    /// One tick of a balloon. None when what it hung on is gone.
    fn lift(
        &self,
        one: &mut Lifter,
        (dt, share_kg): (f64, f64),
        rules: &LifterRules,
        context: &mut ServerContext<'_>,
    ) -> Option<()> {
        let physics = context.ports.physics.as_mut();
        let (at, goes) = one.end.state(physics)?;
        let Works::Balloon {
            balloon,
            line,
            stands,
            from_m,
        } = &mut one.works
        else {
            return None;
        };
        let place = Geodetic::from_ecef(at);
        let frame = LocalFrame::at(place);
        let nature = self.nature();
        let gravity_m_s2 = nature.gravity_m_s2;
        let air = nature.air_at_kg_m3(place.height_m) / USUAL_AIR_KG_M3;
        let hauled = Hauled {
            share_kg,
            goes_m_s: goes.dot(frame.up),
        };
        let heavy = air * gravity_m_s2 / USUAL_GRAVITY_M_S2;
        let over_m = place.height_m - *from_m;
        let lift_n = balloon.step(dt, hauled, (over_m, heavy, gravity_m_s2), rules);
        let size = balloon_m(balloon.step);
        // The wind leans on it, and what it hangs on drags it along.
        let wind = frame.direction_to_world(self.wind_by(place));
        let past = wind - goes;
        let past = past - frame.up * past.dot(frame.up);
        let shows_m2 = f64::from(size.x * size.x) * 0.8 * balloon.full;
        let drag = past * (WIND_N * air * shows_m2 * past.length());
        let force = frame.up * lift_n + drag;
        one.end.pull(force.as_vec3(), at, physics);
        // There is gas enough in an empty one to hold itself up.
        let leans = frame.up * (rules.balloon_n.max(1.0) * 0.25) + drag;
        let aim = leans.normalize_or(frame.up);
        let share = 1.0 - (-dt / SWINGS_IN_S).exp();
        *stands = (*stands + (aim - *stands) * share).normalize_or(aim);
        // It stays under what is over it.
        let tall_m = f64::from(size.y) * (EMPTY_SHARE + (1.0 - EMPTY_SHARE) * balloon.full);
        let room = physics.raycast(
            at + *stands * 0.3,
            stands.as_vec3(),
            TETHER_M + tall_m,
            Some(one.body),
        );
        let long_m = room.map_or(TETHER_M, |hit| {
            (hit.distance_m - tall_m).clamp(0.3, TETHER_M)
        });
        let neck = at + *stands * long_m;
        if let Some(transform) = context.world.get_mut::<Transform>(one.entity) {
            let scale = (tall_m / f64::from(size.y)) as f32;
            *transform = Transform {
                translation: neck,
                rotation: turned_to(Vec3::Y, stands.as_vec3()),
                scale: Vec3::new(scale, scale, scale),
            };
        }
        if let Some(transform) = context.world.get_mut::<Transform>(*line) {
            *transform = stretched(at, neck);
        }
        Some(())
    }

    /// The air at a place, as metres per second east, up and south, with what a waterspout
    /// does to it.
    fn wind_by(&self, place: Geodetic) -> DVec3 {
        let above_m = self
            .ground
            .height_m(place.latitude_rad, place.longitude_rad)
            .map_or(10.0, |ground_m| (place.height_m - ground_m).max(1.0));
        let (east, up, north) = self.spout_air_m_s(place);
        self.wind_at(above_m) + DVec3::new(east, up, -north)
    }
}

/// One tick of a thruster. None when what it hung on is gone.
fn push(
    one: &mut Lifter,
    (dt, share_kg): (f64, f64),
    rules: &LifterRules,
    context: &mut ServerContext<'_>,
) -> Option<()> {
    let physics = context.ports.physics.as_mut();
    let (at, goes) = one.end.state(physics)?;
    let state = physics.body_state(one.body).ok()?;
    let Works::Thruster {
        thruster,
        way,
        plume,
        went,
    } = &mut one.works
    else {
        return None;
    };
    let rotation = state.transform.rotation;
    let toward = rotation.rotate(*way).normalize_or(Vec3::Y);
    let changed_m_s = went.map_or(0.0, |went| (state.linear_velocity - went).length());
    *went = Some(state.linear_velocity);
    let hauled = Hauled {
        share_kg,
        goes_m_s: goes.dot(toward.as_dvec3()),
    };
    let push_n = thruster.step(dt, f64::from(changed_m_s), hauled, rules);
    if push_n > 0.0 {
        // What turns fast already is pushed by its middle.
        let center = physics
            .body_mass(one.body)
            .map_or(state.transform.translation, |mass| mass.center_of_mass);
        let turns = turns_share(f64::from(state.angular_velocity.length()));
        let by = center + (at - center) * turns;
        let _ = physics.apply_force_at_point(one.body, toward * push_n as f32, by);
    }
    // It stands off the surface as far as it is thick the way it is turned.
    let out = rotation.rotate(one.out);
    let leans = out.dot(toward).abs();
    let off_m = THRUSTER_M.x * 0.5 + (THRUSTER_M.z - THRUSTER_M.x) * 0.5 * leans;
    let middle = at + (out * off_m).as_dvec3();
    let turned = turned_to(-Vec3::Z, toward);
    let placed = Transform::from_translation(middle).with_rotation(turned);
    if let Some(transform) = context.world.get_mut::<Transform>(one.entity) {
        *transform = placed;
    }
    let is_on = thruster.burn == Burn::On;
    if !is_on {
        if let Some(plume) = plume.take() {
            context.world.despawn(plume);
        }
        return Some(());
    }
    let nozzle = middle - (toward * (THRUSTER_M.z * 0.5)).as_dvec3();
    let long = strength_of(thruster.step) as f32;
    let gas = Transform {
        translation: nozzle,
        rotation: turned,
        scale: Vec3::new(0.6 + 0.4 * long, 0.6 + 0.4 * long, 0.35 + 0.65 * long),
    };
    match plume {
        Some(plume) => {
            if let Some(transform) = context.world.get_mut::<Transform>(*plume) {
                *transform = gas;
            }
        }
        None => {
            let size = Vec3::new(THRUSTER_M.x * 0.6, THRUSTER_M.y * 0.6, PLUME_M);
            let look = figure(StandIn::GasPlume, size, PLUME_COLOR);
            *plume = Some(spawn_replicated(context.world, gas, look).0);
        }
    }
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_turn_takes_one_way_to_another_even_when_they_are_opposite() {
        let ways = [Vec3::X, Vec3::Y, Vec3::Z, -Vec3::X, -Vec3::Y, -Vec3::Z];
        for from in ways {
            for to in ways {
                let came = turned_to(from, to).rotate(from);
                assert!((came - to).length() < 1e-3, "{from:?} to {to:?}: {came:?}");
            }
        }
    }

    #[test]
    fn a_launcher_goes_round_what_it_shoots_and_stronger_balloons_are_larger() {
        assert_eq!(Head::Line.next().next().next(), Head::Line);
        assert!(balloon_m(LIFTER_STEPS).x > balloon_m(1).x + 0.5);
    }
}
