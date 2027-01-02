//! Golf on the map's courses: a player tees off, walks after their ball and holes it.
//!
//! Where tees, fairways, greens and bunkers are comes from the built tiles, which also draw
//! them with their flags. How the ball goes is `ow_games::Golf`, which knows only the plane of
//! its hole. This module says how the ground lies there, what is in the way and how the wind
//! blows, shows the ball and the club, and tells the player how they stand.

mod party;

use super::{PlayServer, Player, terrain_at};
use crate::play::GroundTiles;
use crate::{PlayerInputs, ServerContext, spawn_replicated};
use ow_built::{GeoPoint, GolfGround, PavedKind, golf_grounds, golf_pin};
use ow_character::Mode;
use ow_entity::{Entity, World};
use ow_games::{Club, Golf, GolfEvent, GolfPhase, GolfRules, Links, Turf, score_name};
use ow_geo::{Geodetic, LocalFrame, TileId};
use ow_math::polygon::holds_point;
use ow_math::{DVec3, Transform, Vec3};
use ow_port_net::PeerId;
use ow_port_physics::{BodyId, PhysicsPort};
use ow_port_telemetry::Severity;
use ow_session::{Appearance, CarriedAt, PrimitiveShape};
use ow_sound::NoiseKind;
use std::collections::{BTreeMap, BTreeSet};

/// Somebody further than this from the flag has left the hole, in metres.
const LEFT_BEYOND_M: f64 = 1_200.0;
/// How far from the tee the parts of a course are taken to belong to a hole, in metres.
const HOLE_WITHIN_M: f64 = 700.0;
/// How long what is said of a stroke is shown, in seconds.
const TOLD_FOR_S: f64 = 5.0;
/// How far before them somebody who tees off puts the ball down, in metres.
const PUT_DOWN_M: f64 = 0.8;
/// How large the ball is drawn, in metres across: more than it is, so that it can be found.
const BALL_M: f32 = 0.09;
const BALL_COLOR: [f32; 4] = [0.9, 0.9, 0.88, 1.0];
/// How wide the head of a club is, how thick its shaft and how long it is, in metres.
const CLUB_M: [f32; 3] = [0.1, 0.014, 1.05];
/// How long a stroke is seen, in seconds.
const STRIKES_FOR_S: f64 = 0.45;
const CLUB_COLOR: [f32; 4] = [0.35, 0.36, 0.38, 1.0];
/// What lies this near the ground or less is the ground, in metres.
const ON_GROUND_M: f64 = 0.15;
/// Within this of the way to the flag somebody looks straight at it, in radians.
const STRAIGHT_RAD: f64 = 0.035;
/// How many marks the power of a swing is shown with.
const POWER_MARKS: usize = 10;

/// How golf has gone, kept as a resource of the server's world for checks and tools to read.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct GolfWatch {
    /// How many players play a hole now.
    pub playing: usize,
    /// How many strokes players have made, and how many holes they have finished.
    pub strokes: u32,
    /// How many holes players have finished.
    pub holed: u32,
    /// Where the ball of the first player who plays is, and their flag, in Earth-centred metres.
    pub ball: Option<DVec3>,
    /// The flag they play to, in Earth-centred metres.
    pub pin: Option<DVec3>,
    /// Whether that ball lies and waits for them.
    pub lies: bool,
    /// The power their swing has now, 0 to 1.
    pub power: f64,
    /// The power that would send their ball to the flag.
    pub wants: f64,
    /// How many parties of others play, how many strokes they have made and how many balls
    /// they have holed.
    pub parties: usize,
    /// How many strokes others have made.
    pub others: u32,
    /// How many balls others have holed.
    pub others_holed: u32,
}

/// A tee and the hole it leads to, at the height of the ellipsoid.
#[derive(Debug, Clone, PartialEq)]
struct Hole {
    tee: GolfGround,
    pin: Geodetic,
}

/// How a player did on the holes they have finished.
#[derive(Debug, Clone, Copy, Default)]
struct Card {
    holes: u32,
    over_par: i64,
}

/// Somebody who plays a hole.
struct Round {
    pin: Geodetic,
    golf: Golf,
    /// The plane of the hole, with its zero where the player teed off.
    frame: LocalFrame,
    ball: Entity,
    club: Entity,
    pressed: bool,
    /// How long they are still seen to strike, in seconds.
    strikes_s: f64,
    /// Which way they look, in radians from north.
    looks_rad: f64,
    /// What the course has round here, in metres east and north of that, what is on top of
    /// the rest first.
    turfs: Vec<(Turf, Vec<(f64, f64)>)>,
}

/// The golf courses about, and who plays there.
pub(super) struct Courses {
    pub(super) rules: GolfRules,
    /// The parts of courses in each built tile that is held.
    known: BTreeMap<TileId, Vec<GolfGround>>,
    holes: Vec<Hole>,
    rounds: BTreeMap<PeerId, Round>,
    cards: BTreeMap<PeerId, Card>,
    /// The others who play, and which holes some have set out on, by the hour of the day.
    parties: Vec<party::Party>,
    begun: BTreeSet<(u64, u64)>,
    watch: GolfWatch,
}

impl Courses {
    pub(super) fn new(rules: GolfRules) -> Self {
        Self {
            rules,
            known: BTreeMap::new(),
            holes: Vec::new(),
            rounds: BTreeMap::new(),
            cards: BTreeMap::new(),
            parties: Vec::new(),
            begun: BTreeSet::new(),
            watch: GolfWatch::default(),
        }
    }

    /// Whether somebody strikes a ball just now.
    pub(super) fn is_striking(&self, peer: PeerId) -> bool {
        self.rounds
            .get(&peer)
            .is_some_and(|round| round.strikes_s > 0.0)
    }

    /// Where balls are, round which the ground has to be there.
    pub(super) fn awaited(&self) -> impl Iterator<Item = Geodetic> + '_ {
        self.rounds
            .values()
            .map(|round| Geodetic::from_ecef(round.ball_at()))
    }

    /// The hole whose tee is within reach of a place on the ground.
    fn hole_at(&self, place: Geodetic) -> Option<&Hole> {
        if self.rules.enabled < 0.5 {
            return None;
        }
        let here = GeoPoint::new(
            place.longitude_rad.to_degrees(),
            place.latitude_rad.to_degrees(),
        );
        let near = self.holes.iter().filter_map(|hole| {
            let away_m = hole.tee.away_m(here);
            (away_m <= self.rules.join_m).then_some((away_m, hole))
        });
        near.min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, hole)| hole)
    }

    /// The parts of courses round a tee, laid out in its frame.
    fn turfs(&self, frame: &LocalFrame) -> Vec<(Turf, Vec<(f64, f64)>)> {
        let mut found: Vec<(Turf, Vec<(f64, f64)>)> = Vec::new();
        for ground in self.known.values().flatten() {
            let middle = plan(frame, place_of(ground.middle));
            if middle.0.hypot(middle.1) > HOLE_WITHIN_M {
                continue;
            }
            let turf = match ground.kind {
                PavedKind::Bunker => Turf::Sand,
                PavedKind::Green => Turf::Green,
                PavedKind::Tee => Turf::Tee,
                _ => Turf::Fairway,
            };
            let corners = ground.outline.iter();
            let corners = corners.map(|at| plan(frame, place_of(*at))).collect();
            found.push((turf, corners));
        }
        found.sort_by_key(|(turf, _)| match turf {
            Turf::Sand => 0,
            Turf::Green => 1,
            Turf::Tee => 2,
            _ => 3,
        });
        found
    }
}

fn place_of(at: GeoPoint) -> Geodetic {
    Geodetic::from_degrees(at.latitude_deg, at.longitude_deg, 0.0)
}

fn flat(at: Geodetic) -> Geodetic {
    Geodetic::new(at.latitude_rad, at.longitude_rad, 0.0)
}

/// A place in metres east and north in a frame.
fn plan(frame: &LocalFrame, at: Geodetic) -> (f64, f64) {
    let at = frame.to_local(at.to_ecef());
    (at.x, -at.z)
}

impl Round {
    fn world(&self, [east, north, up]: [f64; 3]) -> DVec3 {
        self.frame.to_world(DVec3::new(east, up, -north))
    }

    fn ball_at(&self) -> DVec3 {
        self.world(self.golf.ball())
    }

    /// The way from the ball to the flag, in metres east and north.
    fn to_pin(&self) -> (f64, f64) {
        let (ball, pin) = (self.golf.ball(), plan(&self.frame, self.pin));
        (pin.0 - ball[0], pin.1 - ball[1])
    }
}

/// The power that sends a ball to the flag, in still air on level ground.
fn wants(golf: &Golf) -> f64 {
    let club = golf.club();
    let left_m = golf.left_m();
    if club == Club::Putter {
        return ow_games::putt_power(left_m);
    }
    let reach_m = club.sends().0 * golf.turf().helps();
    (left_m * CARRIES / reach_m.max(1.0)).min(1.0)
}

/// Has a club held in some way.
fn hold(world: &mut World, club: Entity, held: CarriedAt) {
    if let Some(Appearance::Carried { at, .. }) = world.get_mut::<Appearance>(club)
        && *at != held
    {
        *at = held;
    }
}

/// How much of the way to the flag a stroke should go through the air, the rest being rolled.
const CARRIES: f64 = 0.92;

/// The ground of a hole as the world has it.
struct Lay<'a> {
    ground: &'a GroundTiles,
    physics: &'a dyn PhysicsPort,
    frame: LocalFrame,
    turfs: &'a [(Turf, Vec<(f64, f64)>)],
    ignore: Option<BodyId>,
    sea_m: f64,
    wind_m_s: (f64, f64),
}

impl Links for Lay<'_> {
    fn ground(&self, at: (f64, f64)) -> Option<(f64, Turf)> {
        let there = self.frame.to_world(DVec3::new(at.0, 0.0, -at.1));
        let mut place = Geodetic::from_ecef(there);
        place.height_m = self
            .ground
            .height_m(place.latitude_rad, place.longitude_rad)?;
        let is_wet = place.height_m < self.sea_m
            || self
                .ground
                .basin_at(place.latitude_rad, place.longitude_rad)
                .is_some();
        let turf = if is_wet {
            Turf::Water
        } else {
            let mut on = self.turfs.iter();
            on.find(|(_, corners)| holds_point(corners, at))
                .map_or(Turf::Rough, |(turf, _)| *turf)
        };
        Some((self.frame.to_local(place.to_ecef()).y, turf))
    }

    fn meets(&self, from: [f64; 3], to: [f64; 3]) -> Option<(f64, [f64; 3])> {
        if !self.physics.capabilities().collisions {
            return None;
        }
        let local = |[east, north, up]: [f64; 3]| DVec3::new(east, up, -north);
        let (from, way) = (local(from), local(to) - local(from));
        let long_m = way.length();
        let direction = self.frame.direction_to_world(way).as_vec3();
        let start = self.frame.to_world(from);
        let hit = self
            .physics
            .raycast(start, direction, long_m, self.ignore)?;
        let at = from + way * (hit.distance_m / long_m.max(1e-9));
        // The ground itself is known better.
        let (ground_m, _) = self.ground((at.x, -at.z))?;
        if at.y - ground_m < ON_GROUND_M {
            return None;
        }
        let normal = self.frame.direction_to_local(hit.normal.as_dvec3());
        Some((
            hit.distance_m / long_m.max(1e-9),
            [normal.x, -normal.z, normal.y],
        ))
    }

    fn wind_m_s(&self) -> (f64, f64) {
        self.wind_m_s
    }
}

/// Which way something is for somebody who looks `heading_rad` from north, in words.
fn aside(to: (f64, f64), heading_rad: f64) -> String {
    let off = ow_math::wrap_angle(to.0.atan2(to.1) - heading_rad);
    if off.abs() < STRAIGHT_RAD {
        "straight ahead".to_owned()
    } else {
        let side = if off > 0.0 { "right" } else { "left" };
        format!(
            "{:.0}\u{b0} to your {side}",
            off.abs().to_degrees().max(1.0)
        )
    }
}

/// A distance in words.
fn metres(m: f64) -> String {
    if m < 10.0 {
        format!("{m:.1} m")
    } else {
        format!("{m:.0} m")
    }
}

impl PlayServer {
    /// Whether somebody watches the marks of their swing to hit at the right moment.
    pub(super) fn times_a_swing(&self, peer: PeerId) -> bool {
        let round = self.golf.rounds.get(&peer);
        round.is_some_and(|round| matches!(round.golf.phase(), GolfPhase::Swings(_)))
    }

    /// What somebody who plays a hole is told.
    pub(super) fn golf_prompt(&self, player: &Player, peer: PeerId) -> Option<String> {
        let round = self.golf.rounds.get(&peer)?;
        if player.driving.is_some() || player.character.mode != Mode::OnFoot {
            return None;
        }
        let golf = &round.golf;
        let heading = round.looks_rad;
        Some(match golf.phase() {
            GolfPhase::Swings(_) => {
                let on = (golf.power() * POWER_MARKS as f64).round() as usize;
                let marks: String = (0..POWER_MARKS)
                    .map(|mark| if mark < on { '#' } else { '-' })
                    .collect();
                format!("[{marks}]. Press Q to hit the ball")
            }
            GolfPhase::Moves => "The ball is on its way".to_owned(),
            GolfPhase::Lies | GolfPhase::Over => {
                let here = plan(&round.frame, flat(player.place));
                let ball = golf.ball();
                let to_ball = (ball[0] - here.0, ball[1] - here.1);
                let away_m = to_ball.0.hypot(to_ball.1);
                if away_m > self.golf.rules.reach_m {
                    format!(
                        "Your ball: {}, {}. Press E to give up the hole",
                        metres(away_m),
                        aside(to_ball, heading)
                    )
                } else {
                    format!(
                        "Par {}, stroke {}. The flag: {}, {}. {}, {:.0}% power. Press Q to swing",
                        golf.par(),
                        golf.strokes() + 1,
                        metres(golf.left_m()),
                        aside(round.to_pin(), heading),
                        capital(golf.club().name()),
                        wants(&round.golf) * 100.0
                    )
                }
            }
        })
    }

    /// What somebody on a tee is told.
    pub(super) fn golf_offer(&self, player: &Player) -> Option<String> {
        if player.character.mode != Mode::OnFoot {
            return None;
        }
        let hole = self.golf.hole_at(player.place)?;
        let long_m = flat(player.place).to_ecef().distance(hole.pin.to_ecef());
        Some(format!("Press E to tee off: {long_m:.0} m to the flag"))
    }

    /// The use key for somebody who plays a hole, with nothing else to use: they give it up.
    /// Returns whether they played one.
    pub(super) fn leave_golf(&mut self, peer: PeerId, context: &mut ServerContext<'_>) -> bool {
        let Some(round) = self.golf.rounds.remove(&peer) else {
            return false;
        };
        context.world.despawn(round.ball);
        context.world.despawn(round.club);
        true
    }

    /// The use key on a tee. Returns whether they have teed off.
    pub(super) fn join_golf(&mut self, peer: PeerId, context: &mut ServerContext<'_>) -> bool {
        let Some(player) = self.players.get(&peer) else {
            return false;
        };
        if player.character.mode != Mode::OnFoot || !player.character.is_alive() {
            return false;
        }
        let Some(pin) = self.golf.hole_at(player.place).map(|hole| hole.pin) else {
            return false;
        };
        // The ball is put down before them on the way to the flag.
        let frame = LocalFrame::at(flat(player.place));
        let (east, north) = plan(&frame, pin);
        let share = PUT_DOWN_M / east.hypot(north).max(PUT_DOWN_M);
        let tee = (east * share, north * share);
        let turfs = self.golf.turfs(&frame);
        let lay = Lay {
            ground: &self.ground,
            physics: context.ports.physics.as_ref(),
            frame,
            turfs: &turfs,
            ignore: player.body,
            sea_m: self.config.ocean.level_m(),
            wind_m_s: (0.0, 0.0),
        };
        let Some(golf) = Golf::new(self.golf.rules, tee, (east, north), &lay) else {
            return false;
        };
        let stands = Self::person_transform(player.place, 0.0);
        let club = Appearance::Carried {
            by: player.net_id,
            at: CarriedAt::Down,
            shape: PrimitiveShape::Club,
            size: Vec3::from_array(CLUB_M),
            color: CLUB_COLOR,
            lights_m: 0.0,
        };
        let ball = Appearance::Primitive {
            shape: PrimitiveShape::Sphere,
            size: Vec3::ONE * BALL_M,
            color: BALL_COLOR,
        };
        let world = &mut *context.world;
        let round = Round {
            pin,
            frame,
            ball: spawn_replicated(world, stands, ball).0,
            club: spawn_replicated(world, stands, club).0,
            pressed: false,
            strikes_s: 0.0,
            looks_rad: player.character.facing_rad,
            turfs,
            golf,
        };
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!(
                "a player tees off on a hole of {:.0} m, par {}",
                round.golf.long_m(),
                round.golf.par()
            ),
        );
        self.golf.rounds.insert(peer, round);
        true
    }

    /// The push key for somebody by their ball: they swing, or strike. Returns whether they are.
    pub(super) fn swing_club(&mut self, peer: PeerId) -> bool {
        let Some(player) = self.players.get(&peer) else {
            return false;
        };
        let place = flat(player.place);
        let on_foot = player.character.mode == Mode::OnFoot && player.driving.is_none();
        let Some(round) = self.golf.rounds.get_mut(&peer) else {
            return false;
        };
        let (here, ball) = (plan(&round.frame, place), round.golf.ball());
        let away_m = (ball[0] - here.0).hypot(ball[1] - here.1);
        if !on_foot || away_m > self.golf.rules.reach_m {
            return false;
        }
        round.pressed = true;
        true
    }

    /// One tick of golf.
    pub(super) fn step_golf(
        &mut self,
        inputs: &PlayerInputs,
        dt: f64,
        context: &mut ServerContext<'_>,
    ) {
        self.find_holes();
        let mut watch = GolfWatch {
            strokes: self.golf.watch.strokes,
            holed: self.golf.watch.holed,
            others: self.golf.watch.others,
            others_holed: self.golf.watch.others_holed,
            ..GolfWatch::default()
        };
        let seconds = context.clock.simulated_seconds();
        let wind = self.wind_at(10.0);
        let mut rounds = std::mem::take(&mut self.golf.rounds);
        let mut noises: Vec<(NoiseKind, DVec3)> = Vec::new();
        rounds.retain(|peer, round| {
            let plays = self.players.get(peer).is_some_and(|player| {
                player.character.is_alive()
                    && player.place.to_ecef().distance(round.pin.to_ecef()) < LEFT_BEYOND_M
            });
            let stays = plays && round.golf.phase() != GolfPhase::Over;
            if !stays {
                context.world.despawn(round.ball);
                context.world.despawn(round.club);
            }
            stays
        });
        for (peer, round) in &mut rounds {
            let Some(player) = self.players.get(peer) else {
                continue;
            };
            if let Some(input) = inputs.of(*peer) {
                round.looks_rad = f64::from(input.heading_rad);
            }
            let (sin, cos) = round.looks_rad.sin_cos();
            let mut events = Vec::new();
            if std::mem::take(&mut round.pressed) {
                events.extend(round.golf.press((sin, cos)));
            }
            let here = plan(&round.frame, flat(player.place));
            let ball = round.golf.ball();
            if (ball[0] - here.0).hypot(ball[1] - here.1) > self.golf.rules.reach_m * 1.5 {
                round.golf.put_down();
            }
            let lay = Lay {
                ground: &self.ground,
                physics: context.ports.physics.as_ref(),
                frame: round.frame,
                turfs: &round.turfs,
                ignore: player.body,
                sea_m: self.config.ocean.level_m(),
                wind_m_s: (wind.x, -wind.z),
            };
            events.extend(round.golf.step(dt, &lay));
            // The club goes up for a swing and down to the ball.
            round.strikes_s = (round.strikes_s - dt).max(0.0);
            if events.iter().any(|it| matches!(it, GolfEvent::Struck(_))) {
                round.strikes_s = STRIKES_FOR_S;
            }
            let held = match round.golf.phase() {
                GolfPhase::Swings(_) => CarriedAt::Hand,
                _ => CarriedAt::Down,
            };
            hold(context.world, round.club, held);
            let ball_at = round.ball_at();
            let mut said = None;
            for event in events {
                watch.strokes += u32::from(matches!(event, GolfEvent::Struck(_)));
                match event {
                    GolfEvent::Struck(_) | GolfEvent::Knocked | GolfEvent::Landed(_) => {
                        noises.push((NoiseKind::Ball, ball_at));
                    }
                    GolfEvent::Holed => {
                        watch.holed += 1;
                        noises.push((NoiseKind::Cheer, ball_at));
                    }
                    _ => {}
                }
                let card = self.golf.cards.entry(*peer).or_default();
                said = told(event, &round.golf, card).or(said);
            }
            if let Some(said) = said {
                context
                    .ports
                    .telemetry
                    .log(Severity::Info, "play", &format!("golf: {said}"));
                if let Some(player) = self.players.get_mut(peer) {
                    player.said = Some((said, seconds + TOLD_FOR_S));
                }
            }
            if let Some(transform) = context.world.get_mut::<Transform>(round.ball) {
                transform.translation = ball_at;
            }
            if watch.playing == 0 {
                let mut pin = round.pin;
                pin.height_m = terrain_at(&self.ground, pin).map_or(0.0, |(height_m, _)| height_m);
                watch.ball = Some(ball_at);
                watch.pin = Some(pin.to_ecef());
                watch.lies = round.golf.phase() == GolfPhase::Lies;
                watch.power = round.golf.power();
                watch.wants = wants(&round.golf);
            }
            watch.playing += 1;
        }
        for (noise, at) in noises {
            self.noise.make(noise, at, 0.0);
        }
        self.golf.rounds = rounds;
        let players = &self.players;
        self.golf.cards.retain(|peer, _| players.contains_key(peer));
        self.golf.watch = watch;
        self.step_parties(dt, context);
        context.world.insert_resource(self.golf.watch);
    }

    /// Looks through the built tiles that have come for parts of golf courses, and finds which
    /// tee leads where whenever there are other parts than before.
    fn find_holes(&mut self) {
        let mut held = BTreeSet::new();
        let mut has_more = false;
        for tile in self.ground.built_tiles() {
            held.insert(tile.id);
            self.golf.known.entry(tile.id).or_insert_with(|| {
                let grounds = golf_grounds(tile);
                has_more |= !grounds.is_empty();
                grounds
            });
        }
        let mut has_less = false;
        self.golf.known.retain(|id, grounds| {
            let stays = held.contains(id);
            has_less |= !stays && !grounds.is_empty();
            stays
        });
        if !has_more && !has_less {
            return;
        }
        let grounds = self.golf.known.values().flatten();
        let tees = grounds.clone().filter(|one| one.kind == PavedKind::Tee);
        self.golf.holes = tees
            .filter_map(|tee| {
                Some(Hole {
                    pin: place_of(golf_pin(tee, grounds.clone())?),
                    tee: tee.clone(),
                })
            })
            .collect();
        let mut rounds = std::mem::take(&mut self.golf.rounds);
        for round in rounds.values_mut() {
            round.turfs = self.golf.turfs(&round.frame);
        }
        self.golf.rounds = rounds;
    }
}

fn capital(name: &str) -> String {
    let mut letters = name.chars();
    letters
        .next()
        .map(|first| first.to_uppercase().chain(letters).collect())
        .unwrap_or_default()
}

/// What a player is told of something that happened to their ball, with their card brought up
/// to date where the hole is over.
fn told(event: GolfEvent, golf: &Golf, card: &mut Card) -> Option<String> {
    let mut finished = |said: String| {
        card.holes += 1;
        card.over_par += i64::from(golf.strokes()) - i64::from(golf.par());
        let so_far = match card.over_par {
            0 => "level with par".to_owned(),
            over if over > 0 => format!("{over} over par"),
            under => format!("{} under par", -under),
        };
        let holes = if card.holes == 1 { "hole" } else { "holes" };
        format!("{said} After {} {holes}: {so_far}.", card.holes)
    };
    Some(match event {
        GolfEvent::Struck(_) | GolfEvent::Landed(_) => return None,
        GolfEvent::Knocked => "It hit something.".to_owned(),
        GolfEvent::Stopped(turf) => {
            format!(
                "{} {}, {} from the flag.",
                if matches!(turf, Turf::Rough | Turf::Sand) {
                    "In"
                } else {
                    "On"
                },
                turf.name(),
                metres(golf.left_m())
            )
        }
        GolfEvent::Lost => "Lost. It costs a stroke; play again from there.".to_owned(),
        GolfEvent::Holed => {
            let strokes = golf.strokes();
            finished(format!(
                "In the hole in {strokes}: {}.",
                score_name(strokes, golf.par())
            ))
        }
        GolfEvent::GivenUp => finished("That is enough strokes for one hole.".to_owned()),
    })
}
