//! The volleyball courts on the beach, the people playing on them and the
//! players who join in.
//!
//! The match itself is `ow_games::Volleyball`, which knows only its own
//! court. This module lays each court on the sand, shows the net, the
//! lines, the ball and the locals, and passes on what a player who has
//! taken a place asks of the ball. The courts are in use by day and while
//! it is dry, and only near a player.

use super::{PlayServer, Player};
use crate::{PlayerInputs, ServerContext, spawn_replicated};
use ow_character::Mode;
use ow_entity::{Entity, World};
use ow_games::{Event, Fault, Hand, Hit, PLAYERS, Phase, Side, Volleyball, VolleyballRules};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DQuat, DVec3, Transform, Vec3};
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_props::Prop;
use ow_session::{Appearance, PlayerInput, PrimitiveShape};
use ow_sound::NoiseKind;

/// A court is set up when a player comes this near, in metres, and cleared
/// away when the last has gone half as far again.
const OUT_WITHIN_M: f64 = 160.0;
/// The hours of the day people play between.
pub(super) const HOURS: (f64, f64) = (7.0, 20.0);
/// Rain that sends everyone home, in millimetres an hour.
pub(super) const RAINED_OFF_MM_H: f64 = 0.5;
/// How long a player is told of a point or a set, in seconds.
pub(super) const TOLD_FOR_S: f64 = 2.5;
/// Someone who has joined and strays this many times the distance they may
/// join from has left.
const STRAYS_BEYOND: f64 = 1.5;
/// How much of the way a player looks to one side their shot is sent.
const LOOK_AIMS: f64 = 1.6;
/// How deep a player's shot is aimed, from the net at -1 to the end line at
/// 1.
const AIMED_BACK: f64 = 0.45;
/// How many of a side's three touches are passes unless the player jumps.
const PASSES: u8 = 2;
/// The height of the net's own mesh, in metres.
const MESH_M: f32 = 1.0;
/// How thick the net is drawn, in metres.
const MESH_THICK_M: f32 = 0.03;
/// The width of a post, in metres.
const POST_M: f32 = 0.1;
/// How far outside the sideline a post stands, in metres.
const POST_ASIDE_M: f64 = 0.7;
/// The width of a line, and how high it lies over the sand, in metres.
const LINE_M: f32 = 0.06;
const MESH_COLOR: [f32; 4] = [0.12, 0.13, 0.15, 1.0];
const TAPE_COLOR: [f32; 4] = [0.93, 0.91, 0.82, 1.0];
const POST_COLOR: [f32; 4] = [0.75, 0.62, 0.2, 1.0];
const LINE_COLOR: [f32; 4] = [0.1, 0.25, 0.6, 1.0];
pub(super) const BALL_COLOR: [f32; 4] = [0.95, 0.85, 0.3, 1.0];
/// What the locals wear, one side and the other.
const SHIRTS: [[f32; 4]; PLAYERS] = [
    [0.86, 0.36, 0.2, 1.0],
    [0.92, 0.55, 0.25, 1.0],
    [0.15, 0.5, 0.55, 1.0],
    [0.2, 0.62, 0.45, 1.0],
];
/// Mixed into the session's seed so that matches differ from the weather.
const VOLLEY_SALT: u64 = 0x5EA5_1DE0_BA11_0004;

/// What comes of a tick on the courts.
struct News {
    /// What players are told of the points they played.
    told: Vec<(PeerId, String)>,
    watch: VolleyWatch,
}

/// How far round the middle of a court on the sand nobody else settles down and nothing wild
/// grows, in metres.
pub const COURT_KEPT_CLEAR_M: f64 = 14.0;

/// A volleyball court and where it lies.
#[derive(Debug, Clone, PartialEq)]
pub struct PlacedCourt {
    /// What it is called.
    pub name: String,
    /// The sand under the middle of the net. Its height is taken from the
    /// ground there.
    pub middle: Geodetic,
    /// The compass direction from one end to the other, in radians.
    pub facing_rad: f64,
}

/// How the courts have gone, kept as a resource of the server's world for
/// checks and tools to read.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct VolleyWatch {
    /// How many courts have people on them now.
    pub in_use: usize,
    /// How many players have a place on one now.
    pub joined: usize,
    /// How many times the ball has been touched, serves left out.
    pub touches: u32,
    /// How many of those touches were a player's, and how many times a
    /// player has served.
    pub by_players: u32,
    /// How many points have been won.
    pub points: u32,
    /// Where the ball will next come down on the first court in use, or is
    /// held: along and across the court in metres, near side first.
    pub ball_comes_to: (f64, f64),
    /// How high that ball is now, in metres.
    pub ball_up_m: f64,
    /// Whether a player who has joined that court may play the ball now.
    pub player_may_touch: bool,
}

/// How a court lies: where its middle is and which way its own axes point.
#[derive(Debug, Clone, Copy)]
pub(super) struct Lie {
    pub(super) middle: DVec3,
    /// Along the court, across it to the right, and up from the sand.
    pub(super) along: DVec3,
    pub(super) across: DVec3,
    up: DVec3,
}

impl Lie {
    pub(super) fn place(&self, x: f64, y: f64, z: f64) -> DVec3 {
        self.middle + self.along * x + self.across * y + self.up * z
    }

    /// Where a place in the world is along and across the court.
    pub(super) fn of(&self, at: DVec3) -> (f64, f64) {
        let from = at - self.middle;
        (from.dot(self.along), from.dot(self.across))
    }

    /// The rotation of something whose own axes are X across to the right,
    /// Y up and -Z along the court.
    fn rotation(&self) -> ow_math::Quat {
        DQuat::from_basis(self.across, self.up, self.along * -1.0).as_quat()
    }
}

/// What a court in use shows.
struct Shown {
    lie: Lie,
    ball: Entity,
    locals: [Entity; PLAYERS],
    /// The net, its tape, the posts and the lines.
    fixed: Vec<Entity>,
}

struct Court {
    placed: PlacedCourt,
    /// Whether it is one of the map's, whose net and lines are part of the town.
    is_mapped: bool,
    game: Volleyball,
    shown: Option<Shown>,
    /// Who has taken which place.
    taken: [Option<PeerId>; PLAYERS],
    /// Who has pressed for the ball since the last tick.
    asked: [bool; PLAYERS],
}

/// The volleyball courts of a session.
pub(super) struct Courts {
    pub(super) rules: VolleyballRules,
    courts: Vec<Court>,
    watch: VolleyWatch,
}

impl Courts {
    pub(super) fn new(rules: VolleyballRules, placed: &[PlacedCourt], seed: u64) -> Self {
        Self {
            rules,
            courts: placed
                .iter()
                .enumerate()
                .map(|(number, placed)| Court {
                    placed: placed.clone(),
                    is_mapped: false,
                    game: Volleyball::new(rules, seed ^ VOLLEY_SALT ^ number as u64),
                    shown: None,
                    taken: [None; PLAYERS],
                    asked: [false; PLAYERS],
                })
                .collect(),
            watch: VolleyWatch::default(),
        }
    }

    /// Lets people play on a court of the map, which has its net already.
    pub(super) fn open_mapped(&mut self, middle: Geodetic, facing_rad: f64, seed: u64) {
        self.courts.push(Court {
            placed: PlacedCourt {
                name: String::new(),
                middle,
                facing_rad,
            },
            is_mapped: true,
            game: Volleyball::new(self.rules, seed),
            shown: None,
            taken: [None; PLAYERS],
            asked: [false; PLAYERS],
        });
    }

    /// How many courts of the map people play on.
    pub(super) fn mapped(&self) -> usize {
        self.courts.iter().filter(|court| court.is_mapped).count()
    }

    /// Where the sand is raked for the courts, each with how far round it in metres.
    pub(super) fn raked(&self) -> Vec<(Geodetic, f64)> {
        self.courts
            .iter()
            .map(|court| (court.placed.middle, COURT_KEPT_CLEAR_M))
            .collect()
    }

    /// Whether people play on the court with this middle.
    pub(super) fn has(&self, middle: Geodetic) -> bool {
        self.courts
            .iter()
            .any(|court| court.placed.middle == middle)
    }

    /// Whether a place is on a court or within `margin_m` metres of its lines.
    pub(super) fn is_on_one(&self, at: Geodetic, margin_m: f64) -> bool {
        self.courts.iter().any(|court| {
            let middle = court.placed.middle;
            let level = Geodetic::new(middle.latitude_rad, middle.longitude_rad, 0.0);
            let here = Geodetic::new(at.latitude_rad, at.longitude_rad, 0.0);
            let local = LocalFrame::at(level).to_local(here.to_ecef());
            let (sin, cos) = court.placed.facing_rad.sin_cos();
            let along_m = local.x * sin - local.z * cos;
            let across_m = local.x * cos + local.z * sin;
            along_m.abs() < self.rules.long_m * 0.5 + margin_m
                && across_m.abs() < self.rules.wide_m * 0.5 + margin_m
        })
    }

    /// The court a player has a place on, and which place.
    fn of(&self, peer: PeerId) -> Option<(usize, usize)> {
        self.courts.iter().enumerate().find_map(|(index, court)| {
            let place = court.taken.iter().position(|who| *who == Some(peer))?;
            Some((index, place))
        })
    }

    /// The court in use whose middle is near enough to a place to join.
    fn in_reach(&self, here: DVec3) -> Option<usize> {
        self.courts.iter().position(|court| {
            court
                .shown
                .as_ref()
                .is_some_and(|shown| shown.lie.middle.distance(here) <= self.rules.join_m)
        })
    }
}

/// What a player's keys ask of the ball: a pass while their side has
/// touches left, and over the net on the last, on a serve, or whenever they
/// jump for it.
fn asked(
    game: &Volleyball,
    place: usize,
    input: &PlayerInput,
    lie: &Lie,
    frame: &LocalFrame,
) -> Hit {
    let side = Side::of(place);
    let serving = matches!(game.phase(), Phase::Serving { .. });
    // While the ball is still coming from the other side, the touches
    // counted are theirs.
    let ours = game.ball().at.0 * side.sign() > 0.0;
    let had = if ours { game.touches() } else { 0 };
    if !serving && !input.jump && had < PASSES {
        return Hit::Pass;
    }
    let (sin, cos) = f64::from(input.heading_rad).sin_cos();
    let looks = frame.direction_to_world(DVec3::new(sin, 0.0, -cos));
    Hit::Over {
        to: game.aim(side, AIMED_BACK, looks.dot(lie.across) * LOOK_AIMS),
        hard: input.jump,
    }
}

fn why(fault: Fault) -> &'static str {
    match fault {
        Fault::In => "in",
        Fault::Out => "out",
        Fault::Net => "in the net",
        Fault::FourTouches => "four touches",
        Fault::Twice => "touched twice",
    }
}

/// A person in a shirt of another colour.
pub(super) fn dressed(person: &Appearance, shirt: [f32; 4]) -> Appearance {
    let mut look = person.clone();
    if let Appearance::Figure { color, .. } = &mut look {
        *color = shirt;
    }
    look
}

/// Puts up what stands and lies still on a court, and everything that moves
/// where it starts.
/// `stands` is whether its net, its posts and its lines have to be put up.
fn set_up(
    world: &mut World,
    lie: Lie,
    rules: &VolleyballRules,
    person: &Appearance,
    stands: bool,
) -> Shown {
    let turned = lie.rotation();
    let mut fixed = Vec::new();
    let mut block = |at: (f64, f64, f64), size: Vec3, color: [f32; 4]| {
        let transform =
            Transform::from_translation(lie.place(at.0, at.1, at.2)).with_rotation(turned);
        let look = Appearance::Primitive {
            shape: PrimitiveShape::Cuboid,
            size,
            color,
        };
        if stands {
            fixed.push(spawn_replicated(world, transform, look).0);
        }
    };
    let (long, wide) = (rules.long_m, rules.wide_m);
    let mesh = f64::from(MESH_M);
    let across = (wide + 2.0 * POST_ASIDE_M) as f32;
    // The net hangs as two tapes with thin mesh between, open enough to see
    // the other side through.
    for (up_m, thick) in [(rules.net_m, 0.07_f32), (rules.net_m - mesh, 0.05)] {
        block(
            (0.0, 0.0, up_m - f64::from(thick) * 0.5),
            Vec3::new(across, thick, MESH_THICK_M),
            TAPE_COLOR,
        );
    }
    for row in 1..5 {
        block(
            (0.0, 0.0, rules.net_m - mesh * f64::from(row) / 5.0),
            Vec3::new(across, 0.012, 0.012),
            MESH_COLOR,
        );
    }
    for side in [-1.0, 1.0] {
        block(
            (0.0, side * (wide * 0.5 + POST_ASIDE_M), rules.net_m * 0.5),
            Vec3::new(POST_M, rules.net_m as f32 + 0.1, POST_M),
            POST_COLOR,
        );
        block(
            (0.0, side * wide * 0.5, 0.02),
            Vec3::new(LINE_M, LINE_M, long as f32),
            LINE_COLOR,
        );
        block(
            (side * long * 0.5, 0.0, 0.02),
            Vec3::new(wide as f32, LINE_M, LINE_M),
            LINE_COLOR,
        );
    }
    let start = Transform::from_translation(lie.middle);
    let size = Vec3::ONE * (rules.ball_m * 2.0) as f32;
    let ball = Appearance::Primitive {
        shape: PrimitiveShape::Prop(Prop::Volleyball),
        size,
        color: BALL_COLOR,
    };
    let locals = SHIRTS.map(|shirt| spawn_replicated(world, start, dressed(person, shirt)).0);
    Shown {
        lie,
        ball: spawn_replicated(world, start, ball).0,
        locals,
        fixed,
    }
}

impl PlayServer {
    /// How a court lies on the ground, once that is known there. `reach_m` is how far along it
    /// and across it from its middle the ground is looked at, in metres.
    pub(super) fn lie_at(
        &self,
        middle: Geodetic,
        facing_rad: f64,
        reach_m: (f64, f64),
    ) -> Option<Lie> {
        let frame = LocalFrame::at(Geodetic::new(
            middle.latitude_rad,
            middle.longitude_rad,
            0.0,
        ));
        let (sin, cos) = facing_rad.sin_cos();
        let on_sand = |x: f64, y: f64| {
            let local = DVec3::new(sin * x + cos * y, 0.0, -cos * x + sin * y);
            let mut at = Geodetic::from_ecef(frame.to_world(local));
            at.height_m = self.ground.height_m(at.latitude_rad, at.longitude_rad)?;
            Some(at.to_ecef())
        };
        // Level with the sand as a whole, not with one dip in it.
        let (long, wide) = reach_m;
        let (far, near) = (on_sand(long, 0.0)?, on_sand(-long, 0.0)?);
        let (right, left) = (on_sand(0.0, wide)?, on_sand(0.0, -wide)?);
        let along = (far - near).normalize_or(DVec3::X);
        let up = (right - left).cross(far - near).normalize_or(frame.up);
        Some(Lie {
            middle: (far + near + right + left) * 0.25,
            along,
            across: along.cross(up).normalize_or(DVec3::Z),
            up,
        })
    }

    /// What a player in a game is told.
    pub(super) fn game_prompt(&self, peer: PeerId) -> Option<String> {
        let (index, place) = self.courts.of(peer)?;
        let game = &self.courts.courts.get(index)?.game;
        let [near, far] = game.score();
        let (own, their) = match Side::of(place) {
            Side::Near => (near, far),
            Side::Far => (far, near),
        };
        let doing = match game.phase() {
            Phase::Serving { by, .. } if by == place => "Q serves",
            _ if game.may_touch(place) => "Q passes, Space and Q strikes it over",
            _ => "E leaves the game",
        };
        Some(format!("You {own}, them {their}. {doing}"))
    }

    /// What a player beside a court with a place free is told.
    pub(super) fn court_prompt(&self, player: &Player) -> Option<String> {
        if player.character.mode != Mode::OnFoot {
            return None;
        }
        let court = self.courts.in_reach(player.place.to_ecef())?;
        let court = self.courts.courts.get(court)?;
        court
            .taken
            .iter()
            .any(Option::is_none)
            .then(|| match court.placed.name.as_str() {
                "" => "Press E to play volleyball".to_owned(),
                name => format!("Press E to play volleyball at {name}"),
            })
    }

    /// The use key for someone in a game: they leave it. Returns whether
    /// they were in one.
    pub(super) fn leave_court(&mut self, peer: PeerId, context: &mut ServerContext<'_>) -> bool {
        let Some((index, place)) = self.courts.of(peer) else {
            return false;
        };
        if let Some(court) = self.courts.courts.get_mut(index) {
            court.taken[place] = None;
        }
        context
            .ports
            .telemetry
            .log(Severity::Info, "play", "a player left a volleyball game");
        true
    }

    /// The use key beside a court. Returns whether they have joined.
    pub(super) fn join_court(&mut self, peer: PeerId, context: &mut ServerContext<'_>) -> bool {
        let Some(player) = self.players.get(&peer) else {
            return false;
        };
        if player.character.mode != Mode::OnFoot || !player.character.is_alive() {
            return false;
        }
        let here = player.place.to_ecef();
        let Some(court) = self
            .courts
            .in_reach(here)
            .and_then(|index| self.courts.courts.get_mut(index))
        else {
            return false;
        };
        let Some(lie) = court.shown.as_ref().map(|shown| shown.lie) else {
            return false;
        };
        // The free place nearest to where they stand.
        let at = lie.of(here);
        let nearest = (0..PLAYERS)
            .filter(|place| court.taken[*place].is_none())
            .min_by(|a, b| {
                let away = |place: usize| {
                    let home = court.game.home(place);
                    (home.0 - at.0).hypot(home.1 - at.1)
                };
                away(*a).total_cmp(&away(*b))
            });
        let Some(place) = nearest else {
            return false;
        };
        court.taken[place] = Some(peer);
        let name = court.placed.name.clone();
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &if name.is_empty() {
                "a player joined a volleyball game".to_owned()
            } else {
                format!("a player joined a volleyball game at {name}")
            },
        );
        true
    }

    /// The push key for someone in a game: they play the ball. Returns
    /// whether they are in one.
    pub(super) fn hit_ball(&mut self, peer: PeerId) -> bool {
        let Some((index, place)) = self.courts.of(peer) else {
            return false;
        };
        if let Some(court) = self.courts.courts.get_mut(index) {
            court.asked[place] = true;
        }
        true
    }

    /// One tick of the courts: sets them up and clears them away, plays the
    /// matches and shows them.
    pub(super) fn step_courts(
        &mut self,
        inputs: &PlayerInputs,
        dt: f64,
        context: &mut ServerContext<'_>,
    ) {
        let seconds = context.clock.simulated_seconds();
        let hour = self.hour(seconds);
        let open = self.courts.rules.enabled >= 0.5 && (HOURS.0..HOURS.1).contains(&hour);
        let skies = self.skies();
        let person = self.person_appearance();
        let mut news = News {
            told: Vec::new(),
            watch: VolleyWatch {
                in_use: 0,
                joined: 0,
                ..self.courts.watch
            },
        };
        for index in 0..self.courts.courts.len() {
            let middle = (self.courts.courts.get(index)).map(|court| court.placed.middle.to_ecef());
            let open = open && middle.is_some_and(|at| skies.at(at).rain_mm_h < RAINED_OFF_MM_H);
            self.show_or_clear(index, open, &person, context);
            self.play_court(index, inputs, dt, &person, context, &mut news);
        }
        // The map's go again once everybody has.
        self.courts
            .courts
            .retain(|court| !court.is_mapped || court.shown.is_some());
        for (peer, said) in news.told {
            if let Some(player) = self.players.get_mut(&peer) {
                player.said = Some((said, seconds + TOLD_FOR_S));
            }
        }
        self.courts.watch = news.watch;
        context.world.insert_resource(news.watch);
    }

    /// Sets a court up when someone is near and it is open, and clears it
    /// away when not.
    fn show_or_clear(
        &mut self,
        index: usize,
        open: bool,
        person: &Appearance,
        context: &mut ServerContext<'_>,
    ) {
        let Some(court) = self.courts.courts.get(index) else {
            return;
        };
        let middle = court.placed.middle.to_ecef();
        let nearest_m = self
            .players
            .values()
            .map(|player| player.place.to_ecef().distance(middle))
            .fold(f64::INFINITY, f64::min);
        let lie = match &court.shown {
            None if open && nearest_m < OUT_WITHIN_M => {
                let reach_m = (
                    self.courts.rules.long_m * 0.4,
                    self.courts.rules.wide_m * 0.4,
                );
                self.lie_at(court.placed.middle, court.placed.facing_rad, reach_m)
            }
            _ => None,
        };
        let rules = self.courts.rules;
        let Some(court) = self.courts.courts.get_mut(index) else {
            return;
        };
        if let Some(lie) = lie {
            let stands = !court.is_mapped;
            court.shown = Some(set_up(context.world, lie, &rules, person, stands));
        } else if (!open || nearest_m > OUT_WITHIN_M * 1.5)
            && let Some(shown) = court.shown.take()
        {
            for entity in shown.fixed.iter().chain(&shown.locals).chain([&shown.ball]) {
                context.world.despawn(*entity);
            }
            court.taken = [None; PLAYERS];
        }
    }

    /// Plays one court for a tick and shows it.
    fn play_court(
        &mut self,
        index: usize,
        inputs: &PlayerInputs,
        dt: f64,
        person: &Appearance,
        context: &mut ServerContext<'_>,
        news: &mut News,
    ) {
        let News { told, watch } = news;
        let join_m = self.courts.rules.join_m;
        let players = &self.players;
        let Some(court) = self.courts.courts.get_mut(index) else {
            return;
        };
        let Some(shown) = &court.shown else {
            return;
        };
        let lie = shown.lie;
        let pressed = std::mem::take(&mut court.asked);
        let mut hands = [None; PLAYERS];
        for (place, hand) in hands.iter_mut().enumerate() {
            let Some(peer) = court.taken[place] else {
                continue;
            };
            // Whoever has gone, or gone off to do something else, is
            // replaced by the local whose place it was.
            let playing = players.get(&peer).filter(|player| {
                player.character.is_alive()
                    && player.character.mode != Mode::Swimming
                    && player.driving.is_none()
                    && player.riding.is_none()
                    && player.air.is_none()
                    && player.place.to_ecef().distance(lie.middle) <= join_m * STRAYS_BEYOND
            });
            let Some(player) = playing else {
                court.taken[place] = None;
                continue;
            };
            let at = player.place.to_ecef();
            let hit = pressed[place].then(|| {
                let input = inputs.of(peer).copied().unwrap_or_default();
                asked(&court.game, place, &input, &lie, &LocalFrame::at_ecef(at))
            });
            *hand = Some(Hand {
                at: lie.of(at),
                hit,
            });
        }

        let say = |told: &mut Vec<(PeerId, String)>, side: Side, own: String, their: String| {
            for (place, who) in court.taken.iter().enumerate() {
                if let Some(peer) = who {
                    let said = if Side::of(place) == side {
                        &own
                    } else {
                        &their
                    };
                    told.push((*peer, said.clone()));
                }
            }
        };
        let events = court.game.step(dt, &hands);
        let ball = court.game.ball();
        let ball_at = lie.place(ball.at.0, ball.at.1, ball.at.2);
        for event in events {
            match event {
                Event::Served { by } => {
                    watch.by_players += u32::from(hands[by].is_some());
                    self.noise.make(NoiseKind::Ball, ball_at, 0.0);
                }
                Event::Touched { by, .. } => {
                    watch.touches += 1;
                    watch.by_players += u32::from(hands[by].is_some());
                    self.noise.make(NoiseKind::Ball, ball_at, 0.0);
                }
                Event::Point { to, fault } => {
                    watch.points += 1;
                    self.noise.make(NoiseKind::Whistle, ball_at, 0.0);
                    let why = why(fault);
                    say(
                        told,
                        to,
                        format!("Your point: {why}."),
                        format!("Their point: {why}."),
                    );
                }
                Event::Won { side, score } => {
                    self.noise.make(NoiseKind::Cheer, ball_at, 0.0);
                    let (own, their) = (score[0].max(score[1]), score[0].min(score[1]));
                    say(
                        told,
                        side,
                        format!("You won the set, {own} to {their}."),
                        format!("You lost the set, {their} to {own}."),
                    );
                    context.ports.telemetry.log(
                        Severity::Info,
                        "play",
                        &format!("a set of volleyball ended {own} to {their}"),
                    );
                }
            }
        }

        // Shown as they are now.
        if let Some(transform) = context.world.get_mut::<Transform>(shown.ball) {
            transform.translation = ball_at;
        }
        for (place, player) in court.game.players().iter().enumerate() {
            let entity = shown.locals[place];
            let at = lie.place(player.at.0, player.at.1, player.up_m);
            let frame = LocalFrame::at_ecef(at);
            let ahead = frame
                .direction_to_local(lie.along * player.facing.0 + lie.across * player.facing.1);
            let heading_rad = ahead.x.atan2(-ahead.z);
            if let Some(transform) = context.world.get_mut::<Transform>(entity) {
                *transform = Transform::from_translation(at).with_rotation(
                    (frame.orientation() * DQuat::from_rotation_y(-heading_rad)).as_quat(),
                );
            }
            // The local whose place a player has taken sits out.
            let wanted = if hands[place].is_none() {
                dressed(person, SHIRTS[place])
            } else {
                Appearance::Hidden
            };
            if let Some(look) = context.world.get_mut::<Appearance>(entity)
                && *look != wanted
            {
                *look = wanted;
            }
        }
        if watch.in_use == 0 {
            watch.ball_comes_to = ball
                .down_at(1.0)
                .map_or((ball.at.0, ball.at.1), |(_, at)| at);
            watch.ball_up_m = ball.at.2;
            watch.player_may_touch = hands
                .iter()
                .enumerate()
                .any(|(place, hand)| hand.is_some() && court.game.may_touch(place));
        }
        watch.in_use += 1;
        watch.joined += hands.iter().flatten().count();
    }
}
