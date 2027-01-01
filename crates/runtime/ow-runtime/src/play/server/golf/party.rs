//! People who play golf in twos: they walk to their balls, strike them in turn and go on to the
//! next tee.
//!
//! Each of them has a ball of their own that goes by the same rules as a player's. Whoever is
//! further from the flag plays first.

use super::{
    BALL_COLOR, BALL_M, CLUB_COLOR, CLUB_M, Courses, Hole, Lay, PUT_DOWN_M, STRIKES_FOR_S, flat,
    place_of, plan, wants,
};
use crate::play::server::PlayServer;
use crate::play::server::volley::{HOURS, RAINED_OFF_MM_H, dressed};
use crate::{ServerContext, spawn_replicated};
use ow_entity::{Entity, World};
use ow_games::{Club, Golf, GolfEvent, GolfPhase, Turf};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DQuat, DVec3, SeededRng, Transform, Vec3};
use ow_session::{Appearance, CarriedAt, PrimitiveShape};
use ow_sound::NoiseKind;

/// How many play together.
const TOGETHER: usize = 2;
/// People play a hole when a player is this near its tee, in metres, and are gone when the last
/// player is so far from them.
const OUT_WITHIN_M: f64 = 280.0;
const GONE_BEYOND_M: f64 = 520.0;
/// The most parties near one another.
const MOST_PARTIES: usize = 2;
/// How far the next tee may be for them to go on there, in metres.
const NEXT_WITHIN_M: f64 = 320.0;
/// How fast they walk, in metres per second.
const WALKS_M_S: f64 = 1.5;
/// How near where they mean to stand is near enough, in metres.
const THERE_M: f64 = 0.12;
/// How far apart they stand on a tee, in metres.
const APART_M: f64 = 2.6;
/// How far those who wait stand off their ball, in metres.
const WAITS_OFF_M: f64 = 1.6;
/// How long somebody looks at the flag before they swing, and until they strike, in seconds.
const LOOKS_FOR_S: f64 = 2.0;
const SWINGS_FOR_S: f64 = 0.9;
/// How far off a stroke goes at most: its power as a share and its way in radians, and the same
/// for a putt.
const ERRS: (f64, f64) = (0.09, 0.06);
const PUTT_ERRS: (f64, f64) = (0.1, 0.02);
/// Mixed into the session's seed so that who plays differs from other chance.
const PARTY_SALT: u64 = 0x601F_0B33_7E11_52D9;
const SHIRTS: [[f32; 4]; 6] = [
    [0.8, 0.8, 0.78, 1.0],
    [0.62, 0.2, 0.22, 1.0],
    [0.2, 0.42, 0.62, 1.0],
    [0.78, 0.68, 0.3, 1.0],
    [0.15, 0.32, 0.2, 1.0],
    [0.7, 0.45, 0.6, 1.0],
];

/// Somebody who plays.
struct Golfer {
    /// Where they are, at the height of the ellipsoid, and which way they face, in radians from
    /// north.
    place: Geodetic,
    facing_rad: f64,
    /// Their ball on this hole, once they are on its tee.
    golf: Option<Golf>,
    /// How long they have stood by their ball, and how long they are still seen to strike, in
    /// seconds.
    stood_s: f64,
    strikes_s: f64,
    look: Appearance,
    body: Entity,
    club: Entity,
    ball: Entity,
}

/// People who play a hole together.
pub(super) struct Party {
    hole: Hole,
    /// The plane of the hole, with its zero in the middle of its tee.
    frame: LocalFrame,
    turfs: Vec<(Turf, Vec<(f64, f64)>)>,
    golfers: Vec<Golfer>,
    chance: SeededRng,
}

fn number_of(hole: &Hole) -> u64 {
    let units = |degrees: f64| (degrees * 1e6).round() as i64 as u64;
    units(hole.tee.middle.latitude_deg).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ units(hole.tee.middle.longitude_deg).rotate_left(29)
}

fn far(from: (f64, f64), to: (f64, f64)) -> f64 {
    (to.0 - from.0).hypot(to.1 - from.1)
}

impl Hole {
    /// The plane of the hole, with its zero in the middle of its tee.
    fn frame(&self) -> LocalFrame {
        LocalFrame::at(place_of(self.tee.middle))
    }
}

impl Party {
    fn clear(&self, world: &mut World) {
        for golfer in &self.golfers {
            for entity in [golfer.body, golfer.club, golfer.ball] {
                world.despawn(entity);
            }
        }
    }

    /// Where each of them puts their ball on the tee, in metres east and north.
    fn tee_of(&self, number: usize) -> (f64, f64) {
        let pin = plan(&self.frame, self.hole.pin);
        let long_m = pin.0.hypot(pin.1).max(1.0);
        let aside_m = (number as f64 - (TOGETHER as f64 - 1.0) * 0.5) * APART_M;
        (pin.1 / long_m * aside_m, -pin.0 / long_m * aside_m)
    }

    /// Whose turn it is: whoever is further from the flag, once every ball lies.
    fn turn(&self) -> Option<usize> {
        let mut turn: Option<(f64, usize)> = None;
        for (number, golfer) in self.golfers.iter().enumerate() {
            let golf = golfer.golf.as_ref()?;
            match golf.phase() {
                GolfPhase::Moves => return None,
                GolfPhase::Over => continue,
                GolfPhase::Lies | GolfPhase::Swings(_) => {}
            }
            // On the tee they play one after the other.
            let first = golf.left_m() + if golf.strokes() == 0 { 1e4 } else { 0.0 };
            if turn.is_none_or(|(most, _)| first > most + 0.5) {
                turn = Some((first, number));
            }
        }
        turn.map(|(_, number)| number)
    }

    /// Whether everybody is done with the hole.
    fn is_done(&self) -> bool {
        self.golfers.iter().all(|golfer| {
            golfer
                .golf
                .as_ref()
                .is_some_and(|golf| golf.phase() == GolfPhase::Over)
        })
    }
}

impl Courses {
    /// The hole that is played after one: its tee is the nearest to that hole's flag.
    fn next_hole(&self, after: &Hole) -> Option<Hole> {
        let from = after.pin.to_ecef();
        let others = self.holes.iter().filter(|hole| hole.pin != after.pin);
        let near = others.map(|hole| (place_of(hole.tee.middle).to_ecef().distance(from), hole));
        near.filter(|(away_m, _)| *away_m < NEXT_WITHIN_M)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, hole)| hole.clone())
    }
}

impl PlayServer {
    /// One tick of the people who play golf.
    pub(super) fn step_parties(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        self.parties_come_and_go(context);
        let wind = self.wind_at(10.0);
        let mut parties = std::mem::take(&mut self.golf.parties);
        for party in &mut parties {
            self.play_together(party, (wind.x, -wind.z), dt, context);
        }
        self.golf.watch.parties = parties.len();
        self.golf.parties = parties;
    }

    fn parties_come_and_go(&mut self, context: &mut ServerContext<'_>) {
        let hour = self.hour(context.clock.simulated_seconds());
        let is_open = (HOURS.0..HOURS.1).contains(&hour) && self.golf.rules.enabled >= 0.5;
        let skies = self.skies();
        let is_dry = |hole: &Hole| {
            let tee = place_of(hole.tee.middle).to_ecef();
            skies.at(tee).rain_mm_h < RAINED_OFF_MM_H
        };
        let players: Vec<DVec3> = self
            .players
            .values()
            .map(|player| flat(player.place).to_ecef())
            .collect();
        let nearest_m = |at: DVec3| {
            let away = players.iter().map(|player| player.distance(at));
            away.fold(f64::INFINITY, f64::min)
        };
        self.golf.parties.retain(|party| {
            let stays = is_open
                && is_dry(&party.hole)
                && party
                    .golfers
                    .iter()
                    .any(|golfer| nearest_m(golfer.place.to_ecef()) < GONE_BEYOND_M);
            if !stays {
                party.clear(context.world);
            }
            stays
        });
        if !is_open || self.golf.parties.len() >= MOST_PARTIES || self.golf.holes.is_empty() {
            return;
        }
        // Another few holes are played every hour.
        let turn = hour.floor() as u64;
        let seed = self.config.weather_seed ^ PARTY_SALT ^ (turn << 11);
        let share = self.golf.rules.in_use_share;
        let is_free = |hole: &Hole| {
            let mut parties = self.golf.parties.iter();
            !parties.any(|party| party.hole.pin == hole.pin)
                && !self.golf.begun.contains(&(turn, number_of(hole)))
        };
        let next = self
            .golf
            .holes
            .iter()
            .filter(|hole| is_free(hole) && is_dry(hole))
            .map(|hole| (nearest_m(place_of(hole.tee.middle).to_ecef()), hole))
            .filter(|(away_m, hole)| {
                *away_m < OUT_WITHIN_M && SeededRng::new(seed ^ number_of(hole)).next_f64() < share
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, hole)| hole.clone());
        let Some(hole) = next else { return };
        self.golf.begun.retain(|(then, _)| *then == turn);
        self.golf.begun.insert((turn, number_of(&hole)));
        let party = self.set_out(hole, seed, context);
        self.golf.parties.push(party);
    }

    /// Puts a party on the tee of a hole.
    fn set_out(&self, hole: Hole, seed: u64, context: &mut ServerContext<'_>) -> Party {
        let frame = hole.frame();
        let mut chance = SeededRng::new(seed ^ number_of(&hole).rotate_left(7));
        let mut party = Party {
            turfs: self.golf.turfs(&frame),
            frame,
            golfers: Vec::new(),
            chance: chance.fork(1),
            hole,
        };
        let person = self.person_appearance();
        let shirt = chance.index(SHIRTS.len());
        for number in 0..TOGETHER {
            let (east, north) = party.tee_of(number);
            let place = flat(Geodetic::from_ecef(
                frame.to_world(DVec3::new(east, 0.0, -north)),
            ));
            let look = dressed(&person, SHIRTS[(shirt + number * 2 + 1) % SHIRTS.len()]);
            let start = Transform::from_translation(place.to_ecef());
            let world = &mut *context.world;
            let (body, by) = spawn_replicated(world, start, look.clone());
            let club = Appearance::Carried {
                by,
                at: CarriedAt::Down,
                shape: PrimitiveShape::Club,
                size: Vec3::from_array(CLUB_M),
                color: CLUB_COLOR,
                lights_m: 0.0,
            };
            party.golfers.push(Golfer {
                place,
                facing_rad: 0.0,
                golf: None,
                stood_s: 0.0,
                strikes_s: 0.0,
                look,
                body,
                club: spawn_replicated(world, start, club).0,
                ball: spawn_replicated(world, start, Appearance::Hidden).0,
            });
        }
        party
    }

    fn play_together(
        &mut self,
        party: &mut Party,
        wind_m_s: (f64, f64),
        dt: f64,
        context: &mut ServerContext<'_>,
    ) {
        if party.is_done() {
            // Where no other tee is near they walk back and play it again.
            let next = self.golf.next_hole(&party.hole);
            let next = next.unwrap_or_else(|| party.hole.clone());
            party.frame = next.frame();
            party.turfs = self.golf.turfs(&party.frame);
            party.hole = next;
            for golfer in &mut party.golfers {
                golfer.golf = None;
            }
        }
        let turn = party.turn();
        let pin = plan(&party.frame, party.hole.pin);
        let mut noises: Vec<(NoiseKind, DVec3)> = Vec::new();
        let lay = Lay {
            ground: &self.ground,
            physics: context.ports.physics.as_ref(),
            frame: party.frame,
            turfs: &party.turfs,
            ignore: None,
            sea_m: self.config.ocean.level_m(),
            wind_m_s,
        };
        for number in 0..party.golfers.len() {
            let tee = party.tee_of(number);
            let golfer = &mut party.golfers[number];
            let here = plan(&party.frame, golfer.place);
            let ball = golfer
                .golf
                .as_ref()
                .map_or(tee, |golf| (golf.ball()[0], golf.ball()[1]));
            let to_pin = (pin.0 - ball.0, pin.1 - ball.1);
            let long_m = to_pin.0.hypot(to_pin.1).max(1e-6);
            let ahead = (to_pin.0 / long_m, to_pin.1 / long_m);
            let phase = golfer.golf.as_ref().map(Golf::phase);
            let is_next = turn == Some(number);
            // Behind the ball on their turn, or a little aside of it.
            let aside_m = if is_next || phase.is_none() {
                0.0
            } else {
                WAITS_OFF_M
            };
            let to = match phase {
                Some(GolfPhase::Moves) => here,
                _ => (
                    ball.0 - ahead.0 * PUT_DOWN_M - ahead.1 * aside_m,
                    ball.1 - ahead.1 * PUT_DOWN_M + ahead.0 * aside_m,
                ),
            };
            let left_m = far(here, to);
            let is_there = left_m <= THERE_M;
            let mut now = here;
            if is_there {
                golfer.facing_rad = ahead.0.atan2(ahead.1);
            } else if phase != Some(GolfPhase::Moves) {
                let share = (WALKS_M_S * dt / left_m).min(1.0);
                now = (
                    here.0 + (to.0 - here.0) * share,
                    here.1 + (to.1 - here.1) * share,
                );
                golfer.facing_rad = (to.0 - here.0).atan2(to.1 - here.1);
            }
            golfer.place = flat(Geodetic::from_ecef(
                party.frame.to_world(DVec3::new(now.0, 0.0, -now.1)),
            ));
            if is_there && golfer.golf.is_none() {
                golfer.golf = Golf::new(self.golf.rules, tee, pin, &lay);
            }
            golfer.stood_s = if is_there && is_next {
                golfer.stood_s + dt
            } else {
                0.0
            };
            golfer.strikes_s = (golfer.strikes_s - dt).max(0.0);
            let Some(golf) = &mut golfer.golf else {
                continue;
            };
            let mut events = Vec::new();
            if golfer.stood_s > LOOKS_FOR_S + SWINGS_FOR_S {
                let errs = if golf.club() == Club::Putter {
                    PUTT_ERRS
                } else {
                    ERRS
                };
                let power = wants(golf) * (1.0 + party.chance.range(-errs.0, errs.0));
                let off = party.chance.range(-errs.1, errs.1);
                let (sin, cos) = (golfer.facing_rad + off).sin_cos();
                events.extend(golf.play(power, (sin, cos)));
                golfer.stood_s = 0.0;
                golfer.strikes_s = STRIKES_FOR_S;
            }
            events.extend(golf.step(dt, &lay));
            let [east, north, up] = golf.ball();
            let ball_at = party.frame.to_world(DVec3::new(east, up, -north));
            for event in events {
                self.golf.watch.others += u32::from(matches!(event, GolfEvent::Struck(_)));
                self.golf.watch.others_holed += u32::from(event == GolfEvent::Holed);
                if matches!(event, GolfEvent::Struck(_)) {
                    noises.push((NoiseKind::Ball, ball_at));
                }
            }
        }
        for (noise, at) in noises {
            self.noise.make(noise, at, 0.0);
        }
        for golfer in &party.golfers {
            self.show_golfer(golfer, &party.frame, context.world);
        }
    }

    fn show_golfer(&self, golfer: &Golfer, hole: &LocalFrame, world: &mut World) {
        let mut stands = golfer.place;
        let ground = self
            .ground
            .height_m(stands.latitude_rad, stands.longitude_rad);
        let Some(ground_m) = ground else { return };
        stands.height_m = ground_m;
        let frame = LocalFrame::at(stands);
        let turned = frame.orientation() * DQuat::from_rotation_y(-golfer.facing_rad);
        let placed = Transform::from_translation(frame.origin).with_rotation(turned.as_quat());
        for entity in [golfer.body, golfer.club] {
            if let Some(transform) = world.get_mut::<Transform>(entity) {
                *transform = placed;
            }
        }
        let strikes = golfer.strikes_s > 0.0;
        let mut look = golfer.look.clone();
        if let Appearance::Figure { kind, .. } = &mut look
            && strikes
        {
            *kind = ow_session::StandIn::Striking;
        }
        show_as(world, golfer.body, &look);
        let held = if golfer.stood_s > LOOKS_FOR_S {
            CarriedAt::Hand
        } else {
            CarriedAt::Down
        };
        super::hold(world, golfer.club, held);
        let golf = golfer.golf.as_ref();
        let in_play = golf.filter(|golf| golf.phase() != GolfPhase::Over);
        let ball = if in_play.is_some() {
            Appearance::Primitive {
                shape: PrimitiveShape::Sphere,
                size: Vec3::ONE * BALL_M,
                color: BALL_COLOR,
            }
        } else {
            Appearance::Hidden
        };
        show_as(world, golfer.ball, &ball);
        if let Some(golf) = in_play
            && let Some(transform) = world.get_mut::<Transform>(golfer.ball)
        {
            let [east, north, up] = golf.ball();
            transform.translation = hole.to_world(DVec3::new(east, up, -north));
        }
    }
}

fn show_as(world: &mut World, entity: Entity, wanted: &Appearance) {
    if let Some(look) = world.get_mut::<Appearance>(entity)
        && look != wanted
    {
        look.clone_from(wanted);
    }
}
