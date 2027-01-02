//! Everyone and everything else that moves: traffic, craft, animals,
//! people, rides.

use super::loads::Carrier;
use super::machines::Machines;
use super::mixer::{Mixer, Sounding};
use super::outings::{chute, in_boughs, leans_rad};
use super::own::{RACES_BY, RACES_DB, races, tyres, wash, with_speed};
use super::radio::Passing;
use super::scene::{Around, Ride, SoundScene, Underfoot};
use super::steps::{step, worn_by};
use super::talk::voice_of;
use super::worn::worn;
use crate::bike_mesh::{DIRT_BIKE_FROM_M, MOTORCYCLE_FROM_M, SKATEBOARD_BELOW_M, SKATES_BELOW_M};
use crate::body::{KAYAKS_M, PADDLES_M};
use crate::horse_mesh::horse_stride_m;
use ow_geo::Geodetic;
use ow_math::{DVec3, SeededRng, Vec3};
use ow_port_audio::AudioBus;
use ow_props::{Prop, is_fire_alarm};
use ow_session::{Appearance, NetId, PlayerActivity, PrimitiveShape, ReplicatedEntity, StandIn};
use ow_sound::Recipe;
use ow_terrain::Ground;
use ow_vehicles::CarKind;
use std::collections::BTreeMap;

/// How far off anything that moves is listened for, in metres. Loud craft are
/// heard from further.
const NEAR_M: f64 = 350.0;
const FAR_M: f64 = 2_500.0;
/// How quickly a speed that is worked out from places follows them, in
/// seconds.
const STEADIES_S: f64 = 0.15;
/// The same for how fast it loses speed, in seconds.
const SLOWS_STEADIES_S: f64 = 0.6;
/// Something that is suddenly this much faster was put there, not driven, in
/// metres per second.
const TOO_FAST_M_S: f64 = 150.0;
/// How long a car's engine runs on after it has stopped, in seconds. A
/// parked one, which has not moved, is silent.
const RUNS_ON_S: f64 = 60.0;
/// What has not gone this far over the ground from where it was first seen is
/// parked, in metres. Less than that is settling on its wheels.
const SET_OFF_M: f64 = 3.0;
/// A seaplane whose engine runs goes faster over the water than this, in metres per second:
/// the wind and the waves push one that is moored about more slowly.
const TAXIES_M_S: f64 = 4.0;
/// A boat drifts and rocks at its mooring by up to this, in metres per second.
const ROCKS_M_S: f64 = 1.5;
/// What goes faster than this in a film is not only settling, in metres per second.
const MOVES_FROM_M_S: f64 = 1.0;
/// Those who run and cars that carry something are listened for as near as this, in metres, and
/// somebody runs who goes faster than this, in metres per second.
const LISTENED_TO_M: f64 = 70.0;
const RUNS_FROM_M_S: f64 = 2.0;
/// A driver changes up at these speeds, in metres per second.
const GEARS_M_S: [f32; 6] = [0.0, 5.0, 10.0, 16.0, 23.0, 40.0];
/// How fast an engine turns at rest, just after a change up and just before
/// one, in turns a minute.
const TURNS: (f32, f32, f32) = (800.0, 1_500.0, 2_900.0);
/// A bus's diesel turns this much slower.
const DIESEL_SHARE: f32 = 0.55;
/// How much faster the siren of a police car goes up and down than that of an
/// ambulance.
const YELP: f32 = 1.35;
/// How much slower that of a fire engine does.
const WAIL: f32 = 0.78;
/// How much higher water sounds in a jet than along a hull.
const HISS: f32 = 1.6;
/// The same for gas that leaks, and for gas that burns.
const GAS_HISS: f32 = 2.4;
const ROARS: f32 = 0.7;
/// Water that rises less than this wells up and is no jet, in metres.
const WELLS_BELOW_M: f32 = 0.6;
/// A rat that runs faster than this squeaks, in metres per second.
const RAT_RUNS_M_S: f64 = 0.6;
/// The speeds, in turns a minute, between which a car's low sound gives way
/// to its high one.
const GIVES_WAY_RPM: (f32, f32) = (1_800.0, 3_400.0);
/// The same for a sports car, whose own sound comes in lower down, and how much louder it is
/// than another car, in decibels.
const SPORTS_GIVE_WAY_RPM: (f32, f32) = (1_100.0, 2_100.0);
const SPORTS_DB: f32 = 5.0;
/// The tyres of a car that loses speed faster than this screech, in metres per second squared,
/// while it goes faster than this, in metres per second.
const SCREECHES_FROM_M_S2: f64 = 3.7;
const SCREECHES_ABOVE_M_S: f32 = 2.0;
/// A truck that goes backwards faster than this beeps, in metres per second.
const BACKS_FROM_M_S: f32 = 0.35;
/// Someone slower than this stands, in metres per second.
const STANDS_BELOW_M_S: f64 = 0.15;
/// How long air comes out of a car after it went under, in seconds, and how far under the
/// sea its foot has to be, in metres.
const BUBBLES_FOR_S: f64 = 25.0;
const UNDER_M: f64 = 1.0;
/// How far off the hooves of a horse are heard, in metres.
const HOOVES_WITHIN_M: f64 = 60.0;
/// How much louder somebody's clothes are as they roll than as they climb, in decibels, and
/// the speed that sliding was made to sound at, in metres per second.
const ROLLS_DB: f32 = 7.0;
const SLIDES_AT_M_S: f32 = 5.0;
/// A kayak that goes slower than this is not paddled, in metres per second.
const PADDLED_FROM_M_S: f64 = 0.7;
/// How far somebody swims with each stroke, in metres, and how slow they can be without taking
/// any, in metres per second.
const STROKE_M: f64 = 1.3;
const SWIMS_FROM_M_S: f64 = 0.35;
/// How far off what people do is heard, in metres.
const MOVES_WITHIN_M: f64 = 40.0;
/// The speeds a horse goes over from a walk to a trot at, and from a trot to a gallop, in
/// metres per second.
const TROTS_FROM_M_S: f32 = 2.4;
const GALLOPS_FROM_M_S: f32 = 5.7;
/// How far someone goes with each step, in metres, and how far off steps are
/// heard at all.
const STRIDE_M: f64 = 0.76;
const STEPS_WITHIN_M: f64 = 25.0;
/// How far off a generator that stands about is heard, in metres, and how straight it stands
/// that runs: the cosine of how far it leans.
const SET_WITHIN_M: f64 = 90.0;
const UPRIGHT_FROM: f64 = 0.995;
/// A balloon is taut from this share of its full height on.
const TAUT_FROM: f32 = 0.85;
/// How far off running water and the alarm of a building are heard, in metres.
const WATER_WITHIN_M: f64 = 25.0;
const ALARM_WITHIN_M: f64 = 500.0;
/// How near people have to be to be heard talking, in metres, and how many
/// of them it takes.
const TALK_WITHIN_M: f64 = 30.0;
const TALK_FROM: usize = 3;
/// How many people the murmur was made of.
const MURMURING: f32 = 12.0;
/// How steeply a train has to go up to be on the lift, and down to be over
/// the top, as the upward part of its way, and how fast the lift can be, in
/// metres per second.
const CLIMBS_FROM: f64 = 0.12;
const DROPS_FROM: f64 = -0.35;
const LIFT_UP_TO_M_S: f64 = 5.0;
/// How long after one drop the next is screamed at, in seconds.
const SCREAMS_EVERY_S: f64 = 6.0;
/// A gull and a hawk have about these wing spans, in metres; a pelican's is
/// wider than any and a crow's narrower.
const PELICAN_FROM_M: f32 = 1.8;
const CROW_UP_TO_M: f32 = 1.1;
/// The widest a parakeet spreads its wings and the highest a house cat stands, in metres, and
/// how green the back of a vulture is at most.
const PARAKEET_UP_TO_M: f32 = 0.6;
const CAT_UP_TO_M: f32 = 0.42;
const VULTURE_UP_TO: f32 = 0.05;
/// A bird that goes up faster than this has just got up off the ground, in metres per second.
const GETS_UP_M_S: f64 = 2.2;
/// A gull is lighter in colour than this and a hawk darker, 0 to 1.
const GULL_FROM: f32 = 0.6;
/// An owl is darker than this and a gull lighter, 0 to 1.
const OWL_UP_TO: f32 = 0.4;

/// The colours of the parrots that people keep are strong ones: at least this much more of
/// one part than of another. Nothing wild that flies here is as bright.
const PARROT_FROM: f32 = 0.35;
/// One that sits on a shoulder holds its nose up higher than this, as a share of its length,
/// and is quieter by so many decibels.
const PERCHES_FROM: f32 = 0.3;
const PERCHED_DB: f32 = -14.0;
/// Mud is heard for this long after it was last seen to spread, in seconds: it does so in
/// steps.
const SPREADS_FOR_S: f64 = 1.5;
/// How often the driver of a car that has broken down may try its engine, in seconds, and how
/// likely it is that they do.
const CRANKS_EVERY_S: f64 = 14.0;
const CRANKS_CHANCE: f64 = 0.6;
/// How much less a trailer that goes at ten metres a second knocks than a car with loose
/// doors does, in decibels.
const TRAILER_DB: f32 = -10.0;

/// A sound and how much of the whole it is.
type Share = (Sounding, f32);

/// The engine of a kind of car at some turns a minute, at a place or as one's own: its
/// low and its high sound, whichever of them are heard.
pub(super) fn engine(
    kind: CarKind,
    rpm: f32,
    from: Option<(DVec3, Vec3)>,
) -> impl Iterator<Item = Share> {
    let is_sports = kind == CarKind::Sports;
    let ((low, high), high_sound, more_db) = if is_sports {
        (SPORTS_GIVE_WAY_RPM, Recipe::Sporty, SPORTS_DB)
    } else {
        (GIVES_WAY_RPM, Recipe::EngineHigh, 0.0)
    };
    let share = ((rpm - low) / (high - low)).clamp(0.0, 1.0);
    [(Recipe::EngineLow, 1.0 - share), (high_sound, share)]
        .into_iter()
        .filter(|(_, share)| *share > 0.01)
        .map(move |(recipe, share)| {
            // Between the two, both are as loud as the engine is there: it grows
            // with its speed as the two recipes say.
            let (slow, fast) = (Recipe::EngineLow, Recipe::EngineHigh);
            let along = (rpm / slow.made_at()).log2() / (fast.made_at() / slow.made_at()).log2();
            let level_db = slow.level_db() + (fast.level_db() - slow.level_db()) * along;
            let sounding = Sounding {
                level_db: level_db + more_db + 10.0 * share.log10(),
                pitch: rpm / recipe.made_at(),
                from,
                ..Sounding::here(recipe)
            };
            (sounding, share)
        })
}

/// The motor of an electric car at a speed in metres per second: it whines
/// higher the faster it goes.
pub(super) fn motor(speed_m_s: f32) -> Sounding {
    let recipe = Recipe::ElectricMotor;
    Sounding::here(recipe).pitched((0.6 + 0.4 * speed_m_s / recipe.made_at()).min(2.0))
}

/// The sound of a truck's engine a metre away that turns so fast, in turns a minute.
pub(super) fn diesel(rpm: f32) -> Sounding {
    let recipe = Recipe::Diesel;
    Sounding::here(recipe).pitched(rpm / recipe.made_at())
}

/// How fast the engine of something in traffic turns at a speed in metres
/// per second, in turns a minute.
fn turns_at(speed_m_s: f32) -> f32 {
    let (idle, after, before) = TURNS;
    if speed_m_s < 0.5 {
        return idle;
    }
    let gear = GEARS_M_S
        .windows(2)
        .find(|gear| speed_m_s < gear[1])
        .map_or((23.0, 40.0), |gear| (gear[0], gear[1]));
    let along = ((speed_m_s - gear.0) / (gear.1 - gear.0)).clamp(0.0, 1.0);
    let from = if gear.0 == 0.0 { idle } else { after };
    from + (before - from) * along
}

/// Something that moves, as it was last seen.
#[derive(Debug, Clone, Copy)]
struct Mover {
    at: DVec3,
    /// Where it was first seen.
    first: DVec3,
    velocity: DVec3,
    /// How long ago it last moved, in seconds, if it has been seen to set
    /// off.
    still_s: Option<f64>,
    /// How far it has gone since its last step, in metres.
    stride_m: f64,
    /// How long since it was last screamed on, in seconds.
    quiet_s: f64,
    /// What it was last drawn as.
    kind: Option<StandIn>,
    /// How long it has been under the sea, in seconds.
    under_s: f64,
    /// How long it was when it was last seen to grow, in metres, and how long ago that was,
    /// in seconds. What is first seen as it lies has not grown.
    grew: (f32, f64),
    /// How fast it loses speed, in metres per second squared.
    slows_m_s2: f64,
    /// How long it has stood on its rails, in seconds.
    stood_s: f64,
    /// How far it has gone since it last stood, in metres. `None` for what has not been seen to
    /// stand, or has been heard to set off since.
    from_rest_m: Option<f64>,
    /// Whether the wheels of an aeroplane were folded away when it was last seen.
    wheels_up: Option<bool>,
    /// The frame it was last seen in.
    seen: u64,
}

impl Mover {
    /// Whether its engine runs.
    fn runs(&self) -> bool {
        self.still_s.is_some_and(|still_s| still_s < RUNS_ON_S)
    }

    /// The brakes of something on rails that goes so fast, in metres per second, if they squeal.
    fn squeals(&self, speed_m_s: f32) -> Option<Sounding> {
        let (below, loudest) = SQUEALS_M_S;
        let brakes = self.slows_m_s2 > SQUEALS_FROM_M_S2;
        (brakes && (ROLLS_FROM_M_S..below).contains(&speed_m_s)).then(|| {
            let off = ((speed_m_s - loudest) / (below - loudest)).clamp(0.0, 1.0);
            Sounding::here(Recipe::BrakeSqueal)
                .louder(SQUEAL_BEGINS_DB * off)
                .pitched(0.9 + 0.12 * off)
        })
    }
}

/// What is remembered of what moves.
#[derive(Default)]
pub(super) struct Others {
    movers: BTreeMap<(bool, u64), Mover>,
    frame: u64,
    /// The people who stand or sit, and where.
    standing: Vec<(NetId, DVec3)>,
    /// Where those are who run, in Earth-centred metres, and the cars that go.
    running: Vec<DVec3>,
    cars: Vec<Carrier>,
    /// The time everyone shares at the frame before, in seconds.
    before_s: Option<f64>,
    machines: Machines,
}

/// How often an animal calls and how likely it is to at each chance.
struct Calls {
    recipe: Recipe,
    every_s: f64,
    chance: f64,
}

fn calls(recipe: Recipe, every_s: f64, chance: f64) -> Option<Calls> {
    Some(Calls {
        recipe,
        every_s,
        chance,
    })
}

/// Whether an animal calls between two moments of the time everyone shares.
/// It follows from who it is and the time alone, so that everyone near by
/// hears the same call.
fn calls_between(id: NetId, before_s: f64, now_s: f64, calls: &Calls) -> bool {
    let turn = (now_s / calls.every_s).floor();
    let mut rng = SeededRng::new(id.0).fork(turn as u64);
    let at_s = (turn + rng.range(0.0, 0.95)) * calls.every_s;
    rng.next_f64() < calls.chance && (before_s..now_s).contains(&at_s)
}

/// Whether the driver of a car whose engine has given up tries it once more between two
/// moments of the time everyone shares.
fn cranks(id: NetId, before_s: f64, now_s: f64) -> bool {
    let tries = Calls {
        recipe: Recipe::Cranking,
        every_s: CRANKS_EVERY_S,
        chance: CRANKS_CHANCE,
    };
    calls_between(id, before_s, now_s, &tries)
}

/// What is heard of somebody who does something new: an arm that swings, or clothes as they
/// roll or pull themselves up.
pub(super) fn begins(was: StandIn, now: StandIn) -> Option<Sounding> {
    if was == now {
        return None;
    }
    match now {
        StandIn::Striking => Some(Sounding::here(Recipe::Whoosh)),
        StandIn::Rolling => Some(Sounding::here(Recipe::Rustle).louder(ROLLS_DB)),
        // Not as they come back in from looking out.
        StandIn::InCover if was.looks_out() => None,
        StandIn::Hanging
        | StandIn::Climbing
        | StandIn::Vaulting
        | StandIn::Leaping
        | StandIn::InCover => Some(Sounding::here(Recipe::Rustle)),
        _ => None,
    }
}

/// Somebody who slides along the ground, for whoever is a metre away.
pub(super) fn slide(underfoot: Underfoot, speed_m_s: f32) -> Sounding {
    let (pitch, soft_db) = match underfoot {
        Underfoot::Paving => (1.0, 0.0),
        Underfoot::Boards => (0.85, 0.0),
        Underfoot::Sand => (0.8, -5.0),
        Underfoot::Grass => (0.7, -4.0),
        Underfoot::Rock => (1.1, 1.0),
        Underfoot::Floor => (0.95, -1.0),
    };
    let fast = (speed_m_s / SLIDES_AT_M_S).clamp(0.2, 2.0);
    Sounding::here(Recipe::Scuff)
        .louder(soft_db + 20.0 * fast.log10())
        .pitched(pitch * fast.powf(0.2))
}

impl Others {
    /// Where those are who ran near by in the last frame, in Earth-centred metres.
    pub(super) fn running(&self) -> &[DVec3] {
        &self.running
    }

    /// The cars that go by, in the last frame.
    pub(super) fn cars(&self) -> &[Carrier] {
        &self.cars
    }

    /// The people who stood or sat somewhere near in the last frame.
    pub(super) fn standing(&self) -> &[(NetId, DVec3)] {
        &self.standing
    }

    fn follow(&mut self, key: (bool, u64), at: DVec3, elapsed_s: f64) -> Mover {
        let frame = self.frame;
        let mover = self.movers.entry(key).or_insert(Mover {
            at,
            first: at,
            velocity: DVec3::ZERO,
            still_s: None,
            stride_m: 0.0,
            quiet_s: SCREAMS_EVERY_S,
            kind: None,
            under_s: 0.0,
            grew: (f32::INFINITY, f64::INFINITY),
            slows_m_s2: 0.0,
            stood_s: 0.0,
            from_rest_m: None,
            wheels_up: None,
            seen: frame,
        });
        mover.seen = frame;
        mover.quiet_s += elapsed_s;
        if elapsed_s > 1e-6 {
            let went = (at - mover.at) / elapsed_s;
            if went.length() < TOO_FAST_M_S {
                let share = 1.0 - (-elapsed_s / STEADIES_S).exp();
                let before_m_s = mover.velocity.length();
                mover.velocity += (went - mover.velocity) * share;
                let slows_m_s2 = (before_m_s - mover.velocity.length()) / elapsed_s;
                let share = 1.0 - (-elapsed_s / SLOWS_STEADIES_S).exp();
                mover.slows_m_s2 += (slows_m_s2 - mover.slows_m_s2) * share;
            }
            mover.at = at;
        }
        let speed = mover.velocity.length();
        mover.stride_m += speed * elapsed_s;
        // The ground under what is parked may come later than it does, and lift
        // it by more than that.
        let went = at - mover.first;
        let up = at.normalize_or(DVec3::Y);
        let over_ground = (went - up * went.dot(up)).length();
        let has_set_off = mover.still_s.is_some() || over_ground > SET_OFF_M;
        // What lies at its mooring goes up and down all day with its engine off.
        let along = mover.velocity - up * mover.velocity.dot(up);
        let moves_from_m_s = match mover.kind {
            Some(StandIn::Seaplane) => TAXIES_M_S,
            Some(StandIn::Boat) => ROCKS_M_S,
            _ => 0.5,
        };
        if along.length() > moves_from_m_s && has_set_off {
            mover.still_s = Some(0.0);
        } else if let Some(still_s) = &mut mover.still_s {
            *still_s += elapsed_s;
        }
        *mover
    }

    /// Sounds all of it, and says which cars go by.
    pub(super) fn sound(&mut self, scene: &SoundScene<'_>, mixer: &mut Mixer) -> Vec<Passing> {
        let mut passing = Vec::new();
        self.frame += 1;
        let before_s = self.before_s.replace(scene.seconds);
        let ear = scene.ear.translation;
        let mut talking: Vec<DVec3> = Vec::new();
        self.standing.clear();
        self.running.clear();
        self.cars.clear();
        for entity in &scene.snapshot.entities {
            let Appearance::Figure {
                kind,
                size,
                color,
                dents,
                ..
            } = &entity.appearance
            else {
                if let Appearance::Screen { cells, .. } = &entity.appearance {
                    let is_lit = cells.iter().any(|cell| *cell != 0);
                    if is_lit && calls_people(scene, before_s, entity.id) {
                        let at = entity.transform.translation;
                        let pitch = 0.8 + 0.05 * (entity.id.0 % 9) as f32;
                        mixer.once(Sounding::at(Recipe::ArcadeTune, at).pitched(pitch));
                    }
                    continue;
                }
                fitting(entity, scene.around, ear, mixer);
                continue;
            };
            let at = entity.transform.translation;
            let away_m = at.distance(ear);
            let is_loud = matches!(
                kind,
                StandIn::Plane
                    | StandIn::Seaplane
                    | StandIn::Jetpacker
                    | StandIn::HelicopterRunning
                    | StandIn::HeavyHelicopterRunning
                    | StandIn::Jet
                    | StandIn::Locomotive
                    | StandIn::FreightLocomotive
            );
            // Whoever rides along has no part in what it does, and hears it as others do.
            let is_along = scene.status.activity == PlayerActivity::Passenger;
            // In a film they are one of those who are heard.
            let is_own = entity.id == scene.own && scene.film.is_none();
            if is_own && !is_along || away_m > if is_loud { FAR_M } else { NEAR_M } {
                continue;
            }
            if *kind == StandIn::CrossingSignal {
                if crate::primitives::crossing_light(*color).is_some() {
                    mixer.hold(
                        ("bell", entity.id.0),
                        Sounding::at(Recipe::CrossingBell, at),
                    );
                }
                continue;
            }
            let mut mover = self.follow((false, entity.id.0), at, scene.elapsed_s);
            if let Some(film) = scene.film {
                // A shot begins in the middle of things: what moves has set off before it.
                let is_going = mover.velocity.length() > MOVES_FROM_M_S;
                if is_going || film.runs && entity.id == scene.own {
                    mover.still_s = Some(0.0);
                    if let Some(held) = self.movers.get_mut(&(false, entity.id.0)) {
                        held.still_s = Some(0.0);
                    }
                }
            }
            if let Some(held) = self.movers.get_mut(&(false, entity.id.0)) {
                held.kind = Some(*kind);
                if *kind == StandIn::Jet {
                    let is_up = dents.rigged().wheels_up;
                    let was_up = held.wheels_up.replace(is_up);
                    if was_up.is_some_and(|was| was != is_up) {
                        mixer.once(Sounding::at(Recipe::WheelsLock, at));
                    }
                }
                let is_under = *kind == StandIn::Car
                    && Geodetic::from_ecef(at).height_m + UNDER_M
                        < f64::from(scene.status.sea_level_m);
                held.under_s = if is_under {
                    held.under_s + scene.elapsed_s
                } else {
                    0.0
                };
                if *kind == StandIn::Mud {
                    let (length_m, since_s) = held.grew;
                    held.grew = if size.z > length_m + 1e-3 {
                        (size.z, 0.0)
                    } else {
                        (size.z, since_s + scene.elapsed_s)
                    };
                    if held.grew.1 < SPREADS_FOR_S {
                        mixer.hold(("mud", entity.id.0), Sounding::at(Recipe::Mudflow, at));
                    }
                }
            }
            if away_m < MOVES_WITHIN_M {
                if let Some(begins) = mover.kind.and_then(|was| begins(was, *kind)) {
                    mixer.once(Sounding {
                        from: Some((at, Vec3::ZERO)),
                        ..begins
                    });
                }
                let climbs = |kind: StandIn| kind == StandIn::Climbing;
                if mover.kind.is_some_and(|was| climbs(was) != climbs(*kind))
                    && let Some(boughs) = in_boughs(&scene.around.trees, at, away_m)
                {
                    mixer.once(boughs);
                }
                if *kind == StandIn::GoingDown
                    && let Some(chute) = chute(mover.velocity.length() as f32)
                {
                    let from = Some((at, mover.velocity.as_vec3()));
                    mixer.hold(("chute", entity.id.0), Sounding { from, ..chute });
                }
                if *kind == StandIn::Swimming
                    && mover.velocity.length() > SWIMS_FROM_M_S
                    && mover.stride_m > STROKE_M
                {
                    if let Some(held) = self.movers.get_mut(&(false, entity.id.0)) {
                        held.stride_m = 0.0;
                    }
                    mixer.once(Sounding::at(Recipe::Stroke, at));
                }
                if *kind == StandIn::Sliding {
                    let velocity = mover.velocity.as_vec3();
                    mixer.hold(
                        ("slide", entity.id.0),
                        Sounding {
                            from: Some((at, velocity)),
                            ..slide(scene.around.underfoot, velocity.length())
                        },
                    );
                }
                if matches!(kind, StandIn::Person | StandIn::Sitting)
                    && mover.velocity.length() < STANDS_BELOW_M_S
                {
                    self.standing.push((entity.id, at));
                }
            }
            if away_m < LISTENED_TO_M {
                let speed_m_s = mover.velocity.length();
                match kind {
                    StandIn::Person if speed_m_s > RUNS_FROM_M_S => self.running.push(at),
                    StandIn::Car if speed_m_s > MOVES_FROM_M_S => {
                        self.cars.push((entity.id, at, mover.velocity.as_vec3()));
                    }
                    _ => {}
                }
            }
            // A trailer has no radio.
            let has_radio = *kind == StandIn::Car && CarKind::of_size(*size).is_driven();
            if has_radio && mover.runs() && !is_own {
                passing.push(Passing {
                    car: entity.id,
                    at,
                    velocity: mover.velocity.as_vec3(),
                    away_m,
                });
            }
            match kind {
                StandIn::Person if away_m < TALK_WITHIN_M => {
                    talking.push(at);
                    if away_m < STEPS_WITHIN_M {
                        self.steps(entity, &mover, scene, mixer);
                    }
                }
                StandIn::Horse if away_m < HOOVES_WITHIN_M => {
                    self.steps(entity, &mover, scene, mixer);
                }
                StandIn::Kayak | StandIn::Paddleboard => {
                    // One that lies at its mooring only sways.
                    let is_paddled = mover.velocity.length() > PADDLED_FROM_M_S;
                    if is_paddled && mover.stride_m > f64::from(dips_every_m(*kind)) {
                        if let Some(held) = self.movers.get_mut(&(false, entity.id.0)) {
                            held.stride_m = 0.0;
                        }
                        let velocity = mover.velocity.as_vec3();
                        mixer.once(Sounding::at(Recipe::Paddle, at).moving(velocity));
                    }
                    vehicle(entity, *kind, *size, &mover, scene, mixer);
                }
                _ => vehicle(entity, *kind, *size, &mover, scene, mixer),
            }
            if kind.is_of_train() {
                self.on_a_train(entity.id, *kind, &mover, scene.elapsed_s, mixer);
            }
            if *kind == StandIn::OpenHood
                && let Some(before_s) = before_s
                && cranks(entity.id, before_s, scene.seconds)
            {
                mixer.once(Sounding::at(Recipe::Cranking, at));
            }
            if let Some(calls) = calls_of(*kind, *size, *color, &mover, scene)
                && let Some(before_s) = before_s
                && calls_between(entity.id, before_s, scene.seconds, &calls)
            {
                let is_perched = calls.recipe == Recipe::Parrot && {
                    let nose = entity.transform.rotation.rotate(-Vec3::Z).as_dvec3();
                    nose.dot(at.normalize_or(DVec3::Y)) > f64::from(PERCHES_FROM)
                };
                let louder_db = if is_perched { PERCHED_DB } else { 0.0 };
                let pitch = match calls.recipe {
                    Recipe::Help => voice_of(entity.id),
                    _ => 1.0,
                };
                let call = Sounding::at(calls.recipe, at);
                mixer.once(call.louder(louder_db).pitched(pitch));
            }
        }
        if talking.len() >= TALK_FROM {
            let middle = talking.iter().fold(DVec3::ZERO, |sum, at| sum + *at);
            let middle = middle / talking.len() as f64;
            let many_db = 10.0 * (talking.len() as f32 / MURMURING).log10();
            mixer.hold(
                ("talk", 0),
                Sounding {
                    bus: AudioBus::Ambience,
                    ..Sounding::at(Recipe::Murmur, middle).louder(many_db)
                },
            );
        }
        self.machines.sound(scene, mixer);
        self.rides(scene, mixer);
        let frame = self.frame;
        self.movers.retain(|_, mover| mover.seen == frame);
        passing
    }

    fn steps(
        &mut self,
        entity: &ReplicatedEntity,
        mover: &Mover,
        scene: &SoundScene<'_>,
        mixer: &mut Mixer,
    ) {
        let speed_m_s = mover.velocity.length();
        let is_horse = matches!(
            entity.appearance,
            Appearance::Figure {
                kind: StandIn::Horse,
                ..
            }
        );
        let stride_m = if is_horse {
            f64::from(hoof_beat_m(speed_m_s as f32))
        } else {
            STRIDE_M
        };
        if mover.stride_m < stride_m || speed_m_s < 0.4 {
            return;
        }
        if let Some(held) = self.movers.get_mut(&(false, entity.id.0)) {
            held.stride_m = 0.0;
        }
        // What is under the player is mostly under those around them.
        let underfoot = scene.around.underfoot;
        let from = Some((mover.at, mover.velocity.as_vec3()));
        if is_horse {
            let beat = hoof_beat(underfoot, speed_m_s as f32);
            mixer.once(Sounding { from, ..beat });
            return;
        }
        // How far along its way it is differs from one step to the next.
        let nth = (mover.at.x + mover.at.y + mover.at.z).to_bits() as u32;
        for part in step(worn_by(entity), (underfoot, 0.0, false), nth) {
            mixer.once(Sounding { from, ..part });
        }
    }

    /// A car of a train that comes to a stand or sets off.
    fn on_a_train(
        &mut self,
        id: NetId,
        kind: StandIn,
        mover: &Mover,
        elapsed_s: f64,
        mixer: &mut Mixer,
    ) {
        let Some(held) = self.movers.get_mut(&(false, id.0)) else {
            return;
        };
        let speed_m_s = mover.velocity.length();
        if speed_m_s < STANDS_ON_RAILS_M_S {
            let stood_s = held.stood_s;
            held.stood_s += elapsed_s;
            if stood_s < STOOD_S && held.stood_s >= STOOD_S {
                held.from_rest_m = Some(0.0);
                // The brakes let their air go once it has come to a stand.
                if !is_freight_car(kind) && mover.still_s.is_some() {
                    mixer.once(Sounding::at(Recipe::AirBrake, mover.at));
                }
            }
            return;
        }
        held.stood_s = 0.0;
        let Some(was_m) = held.from_rest_m else {
            return;
        };
        let gone_m = was_m + speed_m_s * elapsed_s;
        let (first_m, each_m) = SLACK_M;
        // The cars of a train have numbers that follow one another.
        let slack_m = first_m + each_m * (id.0 % SLACK_CARS) as f64;
        let pulls = gone_m >= slack_m;
        held.from_rest_m = (!pulls).then_some(gone_m);
        if pulls && is_freight_car(kind) {
            mixer.once(Sounding::at(Recipe::Coupling, mover.at));
        }
    }

    /// The rides near by.
    fn rides(&mut self, scene: &SoundScene<'_>, mixer: &mut Mixer) {
        for (index, ride) in scene.rides.iter().enumerate() {
            let source = ("ride", index as u64);
            match ride {
                Ride::Wheel(hub, rate_rad_s) => {
                    if rate_rad_s.abs() > 2e-3 {
                        mixer.hold(source, Sounding::at(Recipe::BigWheel, *hub));
                    }
                }
                Ride::Train(at) => {
                    let mover = self.follow((true, index as u64), *at, scene.elapsed_s);
                    let speed = mover.velocity.length();
                    if speed < 0.3 {
                        continue;
                    }
                    let climb = mover.velocity.dot(at.normalize_or(DVec3::Y)) / speed;
                    let velocity = mover.velocity.as_vec3();
                    if climb > CLIMBS_FROM && speed < LIFT_UP_TO_M_S {
                        mixer.hold(source, Sounding::at(Recipe::Lift, *at).moving(velocity));
                        continue;
                    }
                    let recipe = Recipe::Coaster;
                    let fast = speed as f32;
                    mixer.hold(
                        source,
                        Sounding::at(recipe, *at)
                            .moving(velocity)
                            .louder(with_speed(recipe, fast, 30.0))
                            .pitched((fast / recipe.made_at()).powf(0.5).clamp(0.4, 1.6)),
                    );
                    if climb < DROPS_FROM && mover.quiet_s > SCREAMS_EVERY_S {
                        mixer.once(Sounding::at(Recipe::Screams, *at).moving(velocity));
                        if let Some(held) = self.movers.get_mut(&(true, index as u64)) {
                            held.quiet_s = 0.0;
                        }
                    }
                }
            }
        }
    }
}

/// The wheels of a car of a train that goes so fast, in metres per second.
fn on_rails(speed_m_s: f32) -> Option<Sounding> {
    let recipe = Recipe::TrainWheels;
    (speed_m_s > ROLLS_FROM_M_S).then(|| {
        Sounding::here(recipe)
            .louder(with_speed(recipe, speed_m_s, 30.0))
            .pitched((speed_m_s / recipe.made_at()).powf(0.6).clamp(0.4, 1.5))
    })
}

/// Whether something is a car of a freight train, which hangs on the one before it with some
/// slack.
fn is_freight_car(kind: StandIn) -> bool {
    matches!(
        kind,
        StandIn::BoxCar | StandIn::TankCar | StandIn::HopperCar | StandIn::ContainerCar
    )
}

/// How much quieter the wheels and brakes of a tram are than those of a train, in decibels.
const TRAM_DB: f32 = -4.0;
/// Brakes on rails squeal below the first of these speeds, in metres per second, loudest at the
/// second, as the car loses speed faster than this, in metres per second squared.
const SQUEALS_M_S: (f32, f32) = (5.0, 1.2);
const SQUEALS_FROM_M_S2: f64 = 0.2;
/// How much quieter they are at the first of those speeds, in decibels.
const SQUEAL_BEGINS_DB: f32 = -18.0;
/// Of this many cars of a freight train, one squeals.
const SQUEALS_ONE_IN: u64 = 4;
/// A car on rails that goes slower than this stands, in metres per second.
const STANDS_ON_RAILS_M_S: f64 = 0.1;
/// How long it has to, in seconds: one that has only just come into sight has not come to a stand.
const STOOD_S: f64 = 0.8;
/// How far a freight train has gone when the slack to its first car runs out, how much further
/// for each after it, in metres, and after how many of them it begins anew.
const SLACK_M: (f64, f64) = (0.05, 0.12);
const SLACK_CARS: u64 = 16;
/// How fast the generator of a food truck turns, in turns a minute, and how much quieter it is
/// than the engine of a car, in decibels.
const GENERATOR_RPM: f32 = 1_800.0;
const GENERATOR_DB: f32 = -4.0;
/// The wheels of roller skates against those of a skateboard: how much louder, in decibels, and
/// how much faster the sound is played.
const SKATES: (f32, f32) = (-5.0, 1.3);

/// The slowest a car of a train is heard to roll, in metres per second.
const ROLLS_FROM_M_S: f32 = 0.4;

/// How often an arcade machine plays its tune, in seconds.
const TUNE_EVERY_S: f64 = 45.0;

/// Whether an arcade machine calls people over in this frame. Each has its own turn, by its
/// number, so that a hall of them does not play as one.
fn calls_people(scene: &SoundScene<'_>, before_s: Option<f64>, id: NetId) -> bool {
    let turn = |seconds: f64| (seconds / TUNE_EVERY_S + (id.0 as f64 * GOLDEN).fract()).floor();
    before_s.is_some_and(|before_s| turn(scene.seconds) > turn(before_s))
}

/// Multiples of it are spread evenly over what lies between whole numbers.
const GOLDEN: f64 = 0.618_033_988_75;

/// Whether something stands straight up where it is.
fn stands_upright(entity: &ReplicatedEntity) -> bool {
    let up = entity.transform.rotation.rotate(Vec3::Y).as_dvec3();
    up.dot(entity.transform.translation.normalize_or(DVec3::Y)) > UPRIGHT_FROM
}

/// The water that runs in a house, the alarm of a building that rings, and a generator.
fn fitting(entity: &ReplicatedEntity, around: &Around, ear: DVec3, mixer: &mut Mixer) {
    let Appearance::Primitive {
        shape: PrimitiveShape::Prop(prop),
        color,
        ..
    } = entity.appearance
    else {
        return;
    };
    let (recipe, within_m) = match prop {
        Prop::RunningWater => (Recipe::RunningTap, WATER_WITHIN_M),
        Prop::AlarmBox if is_fire_alarm(color) => (Recipe::FireHorn, ALARM_WITHIN_M),
        Prop::AlarmBox => (Recipe::AlarmBell, ALARM_WITHIN_M),
        // That of a mission leans over while it is broken.
        Prop::StandbyGenerator if stands_upright(entity) => (Recipe::Generator, SET_WITHIN_M),
        _ => return,
    };
    let at = entity.transform.translation;
    if at.distance(ear) < within_m {
        let at = if prop == Prop::AlarmBox {
            around.sounds_in(at)
        } else {
            at
        };
        mixer.hold(("fitting", entity.id.0), Sounding::at(recipe, at));
    }
}

/// How far a kayak or a paddleboard goes from one stroke of the paddle to the next, in
/// metres: a kayaker dips once on either side for each round of the arms.
pub(super) fn dips_every_m(kind: StandIn) -> f32 {
    if kind == StandIn::Kayak {
        KAYAKS_M * 0.5
    } else {
        PADDLES_M
    }
}

/// The engine of a motorcycle or a dirt bike of a size in metres that goes so fast, in metres
/// per second, as it is ridden in traffic or by the player.
pub(super) fn motorcycle(size: Vec3, speed_m_s: f32, is_own: bool) -> Sounding {
    let is_dirt_bike = size.y >= DIRT_BIKE_FROM_M;
    let (recipe, faster) = if is_dirt_bike {
        (Recipe::DirtBike, 1.6)
    } else {
        (Recipe::Motorcycle, 1.3)
    };
    let rpm = if is_own {
        faster * (1_000.0 + speed_m_s * 130.0)
    } else {
        faster * turns_at(speed_m_s)
    };
    Sounding::here(recipe).pitched(rpm / recipe.made_at())
}

/// How far a horse goes from one beat of its hooves to the next, in metres: four to a
/// stride at a walk, two at a trot, and three at a gallop.
pub(super) fn hoof_beat_m(speed_m_s: f32) -> f32 {
    let beats = if speed_m_s < TROTS_FROM_M_S {
        4.0
    } else if speed_m_s < GALLOPS_FROM_M_S {
        2.0
    } else {
        3.0
    };
    horse_stride_m(speed_m_s) / beats
}

/// The beat of a hoof: heavier than a foot, and a clop on what is hard.
pub(super) fn hoof_beat(underfoot: Underfoot, speed_m_s: f32) -> Sounding {
    let (recipe, pitch) = match underfoot {
        Underfoot::Boards => (Recipe::StepBoards, 0.8),
        Underfoot::Paving | Underfoot::Rock | Underfoot::Floor => (Recipe::StepBoards, 1.9),
        Underfoot::Sand => (Recipe::StepSand, 0.6),
        Underfoot::Grass => (Recipe::StepGrass, 0.55),
    };
    let fast_db = 8.0 * (speed_m_s / GALLOPS_FROM_M_S).min(1.0);
    Sounding::here(recipe).louder(4.0 + fast_db).pitched(pitch)
}

/// The engines of a jet that run so hard, 0 to 1.
pub(super) fn turbofan(runs: f32) -> Sounding {
    let runs = runs.clamp(0.0, 1.0);
    Sounding::here(Recipe::Turbofan)
        .louder(-14.0 * (1.0 - runs))
        .pitched(0.55 + 0.45 * runs)
}

/// The wheels of a skateboard or a pair of roller skates of a size in metres that goes so fast,
/// in metres per second.
pub(super) fn board(size: Vec3, speed_m_s: f32) -> Option<Sounding> {
    let recipe = Recipe::Rolling;
    // Skates have small hard wheels and no board that sounds along.
    let (more_db, pitch) = if size.z < SKATES_BELOW_M {
        SKATES
    } else {
        (0.0, 1.0)
    };
    let sounding = Sounding::here(recipe)
        .louder(with_speed(recipe, speed_m_s, 24.0) + more_db)
        .pitched(pitch * (speed_m_s / recipe.made_at()).powf(0.6).clamp(0.4, 1.8));
    (speed_m_s > 0.4).then_some(sounding)
}

/// Whether the engines of an aeroplane are seen to run.
fn engines_run(entity: &ReplicatedEntity) -> bool {
    matches!(&entity.appearance, Appearance::Figure { dents, .. } if dents.rigged().runs)
}

/// Whether a kind of car has a diesel engine.
pub(super) fn has_a_diesel(kind: CarKind) -> bool {
    matches!(
        kind,
        CarKind::BoxTruck | CarKind::TowTruck | CarKind::CarCarrier
    )
}

/// Whether something beeps as it goes backwards.
pub(super) fn beeps(kind: StandIn, size: Vec3) -> bool {
    match kind {
        StandIn::Car => matches!(
            CarKind::of_size(size),
            CarKind::BoxTruck | CarKind::TowTruck | CarKind::CarCarrier | CarKind::Van
        ),
        StandIn::GarbageTruck
        | StandIn::GarbageTruckReaching
        | StandIn::GarbageTruckTipping
        | StandIn::Sweeper
        | StandIn::FireEngine
        | StandIn::FireEngineHurrying
        | StandIn::Ambulance
        | StandIn::AmbulanceHurrying
        | StandIn::Bus => true,
        _ => false,
    }
}

/// What goes on sounding of something that is driven or flown.
fn vehicle(
    entity: &ReplicatedEntity,
    kind: StandIn,
    size: Vec3,
    mover: &Mover,
    scene: &SoundScene<'_>,
    mixer: &mut Mixer,
) {
    let id = entity.id.0;
    let velocity = mover.velocity.as_vec3();
    let speed = velocity.length();
    let from = Some((entity.transform.translation, velocity));
    let wetness = scene.status.weather.wetness;
    let runs = mover.runs();
    let works = matches!(
        kind,
        StandIn::GarbageTruckReaching | StandIn::GarbageTruckTipping
    );
    let mut hold = |what: &'static str, sounding: Sounding| {
        mixer.hold((what, id), Sounding { from, ..sounding });
    };
    if mover.under_s > 0.0 {
        if mover.under_s < BUBBLES_FOR_S {
            hold("air", Sounding::here(Recipe::Bubbles).louder(8.0));
        }
        return;
    }
    let is_backing = velocity.dot(entity.transform.rotation.rotate(-Vec3::Z)) < -BACKS_FROM_M_S;
    if is_backing && beeps(kind, size) {
        hold("backs", Sounding::here(Recipe::Backing));
    }
    for (what, sounding) in worn(entity, speed) {
        hold(what, sounding);
    }
    match kind {
        StandIn::Car if runs => {
            let kind = CarKind::of_size(size);
            if !kind.is_driven() {
                // A trailer rolls, and its bed and its hitch knock.
                if speed > 1.0 {
                    let recipe = Recipe::Clatter;
                    let fast_db = 20.0 * (speed / 10.0).log10().min(0.3);
                    let knocks = Sounding::here(recipe).louder(TRAILER_DB + fast_db);
                    hold("bed", knocks.pitched(0.8));
                }
            } else if kind.is_electric() {
                hold("engine", motor(speed));
            } else if has_a_diesel(kind) {
                hold("engine", diesel(turns_at(speed) * DIESEL_SHARE));
            } else {
                for (sounding, _) in engine(kind, turns_at(speed), from) {
                    hold("engine", sounding);
                }
            }
            if let Some(tyres) = tyres(speed, wetness, Ground::Paved) {
                hold("tyres", tyres);
            }
            if mover.slows_m_s2 > SCREECHES_FROM_M_S2 && speed > SCREECHES_ABOVE_M_S {
                let fast = (speed / 20.0).min(1.0);
                let skid = Sounding::here(Recipe::Skid).louder(-6.0 * (1.0 - fast));
                hold("skid", skid.pitched(0.85 + 0.25 * fast));
            }
        }
        StandIn::Bus
        | StandIn::GarbageTruck
        | StandIn::GarbageTruckReaching
        | StandIn::GarbageTruckTipping
        | StandIn::Sweeper
            if runs || works =>
        {
            let recipe = Recipe::Diesel;
            let pitch = turns_at(speed * 1.4) * DIESEL_SHARE / recipe.made_at();
            let work_db = if speed > 0.5 { 0.0 } else { -8.0 };
            hold(
                "engine",
                Sounding::here(recipe).louder(work_db).pitched(pitch),
            );
            if let Some(tyres) = tyres(speed, wetness, Ground::Paved) {
                hold("tyres", tyres.louder(3.0));
            }
            if kind == StandIn::Sweeper {
                hold("brushes", Sounding::here(Recipe::Sweeping));
            }
            if works {
                hold("arm", Sounding::here(Recipe::Hydraulics));
            }
        }
        // Its kitchen runs on a generator wherever it stands.
        StandIn::FoodTruck => {
            let recipe = Recipe::EngineLow;
            let turns = GENERATOR_RPM / recipe.made_at();
            hold(
                "generator",
                Sounding::here(recipe).louder(GENERATOR_DB).pitched(turns),
            );
            if speed > 0.5 {
                for (sounding, _) in engine(CarKind::Saloon, turns_at(speed * 1.6), from) {
                    hold("engine", sounding);
                }
            }
            if let Some(tyres) = tyres(speed, wetness, Ground::Paved) {
                hold("tyres", tyres);
            }
        }
        // It strains once it is full, and is drawn small until then.
        StandIn::LiftBalloon if entity.transform.scale.y > TAUT_FROM => {
            hold("skin", Sounding::here(Recipe::SkinStrains))
        }
        StandIn::MailTruck if runs => {
            for (sounding, _) in engine(CarKind::Saloon, turns_at(speed * 1.3), from) {
                hold("engine", sounding);
            }
            if let Some(tyres) = tyres(speed, wetness, Ground::Paved) {
                hold("tyres", tyres);
            }
        }
        StandIn::IceCreamTruck | StandIn::IceCreamTruckSelling => {
            if kind == StandIn::IceCreamTruck {
                hold("tune", Sounding::here(Recipe::Chimes));
            }
            for (sounding, _) in engine(CarKind::Saloon, turns_at(speed * 1.6), from) {
                hold("engine", sounding);
            }
            if let Some(tyres) = tyres(speed, wetness, Ground::Paved) {
                hold("tyres", tyres);
            }
        }
        StandIn::PoliceCar | StandIn::PoliceCarHurrying | StandIn::PoliceCarThere
            if runs || kind != StandIn::PoliceCar =>
        {
            for (sounding, _) in engine(CarKind::Saloon, turns_at(speed), from) {
                hold("engine", sounding);
            }
            if let Some(tyres) = tyres(speed, wetness, Ground::Paved) {
                hold("tyres", tyres);
            }
            if kind == StandIn::PoliceCarHurrying {
                hold("siren", Sounding::here(Recipe::Siren).pitched(YELP));
            }
        }
        StandIn::FireEngine | StandIn::FireEngineHurrying | StandIn::FireEngineThere
            if runs || kind != StandIn::FireEngine =>
        {
            let pitch = turns_at(speed) * DIESEL_SHARE / Recipe::Diesel.made_at();
            hold("engine", Sounding::here(Recipe::Diesel).pitched(pitch));
            if let Some(tyres) = tyres(speed, wetness, Ground::Paved) {
                hold("tyres", tyres.louder(3.0));
            }
            if kind == StandIn::FireEngineHurrying {
                hold(
                    "siren",
                    Sounding::here(Recipe::Siren).louder(2.0).pitched(WAIL),
                );
            }
        }
        // What is under it has boiled over.
        StandIn::OpenHood => hold("steam", Sounding::here(Recipe::Steam)),
        StandIn::SnakeRattling => hold("rattle", Sounding::here(Recipe::Rattle)),
        // What comes up through a cover hardly rises over it.
        StandIn::BrokenHydrant if size.y < WELLS_BELOW_M => {
            hold("hydrant", Sounding::here(Recipe::WellsUp));
        }
        StandIn::BrokenHydrant => hold(
            "hydrant",
            Sounding::here(Recipe::HullWash).pitched(HISS).louder(6.0),
        ),
        StandIn::GasLeak => hold(
            "gas",
            Sounding::here(Recipe::HullWash)
                .pitched(GAS_HISS)
                .louder(-3.0),
        ),
        StandIn::GasFlame => hold(
            "gas",
            Sounding::here(Recipe::HullWash).pitched(ROARS).louder(4.0),
        ),
        StandIn::Hosing => hold("hose", Sounding::here(Recipe::HullWash).pitched(HISS)),
        StandIn::Ambulance | StandIn::AmbulanceHurrying | StandIn::AmbulanceThere
            if runs || kind != StandIn::Ambulance =>
        {
            let pitch = turns_at(speed * 1.2) * DIESEL_SHARE / Recipe::Diesel.made_at();
            hold(
                "engine",
                Sounding::here(Recipe::Diesel).louder(-4.0).pitched(pitch),
            );
            if let Some(tyres) = tyres(speed, wetness, Ground::Paved) {
                hold("tyres", tyres);
            }
            if kind == StandIn::AmbulanceHurrying {
                hold("siren", Sounding::here(Recipe::Siren));
            }
        }
        // The engine turns over where it stands and works hard to pick up speed.
        StandIn::Locomotive | StandIn::FreightLocomotive => {
            let turns = 0.42 + 0.3 * (speed / 20.0).min(1.0);
            hold(
                "engine",
                Sounding::here(Recipe::Diesel).louder(9.0).pitched(turns),
            );
            if let Some(wheels) = on_rails(speed) {
                hold("tyres", wheels);
            }
            if let Some(squeal) = mover.squeals(speed) {
                hold("brakes", squeal);
            }
        }
        kind if kind.is_of_train() => {
            if let Some(wheels) = on_rails(speed) {
                hold("tyres", wheels);
            }
            // Of a long train not every car squeals.
            let squeals = !is_freight_car(kind) || id.is_multiple_of(SQUEALS_ONE_IN);
            if let Some(squeal) = mover.squeals(speed).filter(|_| squeals) {
                hold("brakes", squeal);
            }
        }
        // The hum of its motors, and its wheels on the rails.
        StandIn::Tram if runs => {
            let pitch = 0.6 + 0.8 * (speed / 16.0).min(1.0);
            hold(
                "engine",
                Sounding::here(Recipe::Thrusters).louder(4.0).pitched(pitch),
            );
            if let Some(wheels) = on_rails(speed) {
                hold("tyres", wheels.louder(TRAM_DB));
            }
            if let Some(squeal) = mover.squeals(speed) {
                hold("brakes", squeal.louder(2.0 * TRAM_DB));
            }
        }
        StandIn::Bike if runs && size.x >= MOTORCYCLE_FROM_M => {
            let raced = races(0.0, leans_rad(entity));
            let turns = motorcycle(size, speed, false);
            hold(
                "engine",
                turns
                    .louder(RACES_DB * raced)
                    .pitched(turns.pitch * (1.0 + RACES_BY * raced)),
            );
        }
        StandIn::Bike if size.x < SKATEBOARD_BELOW_M => {
            if let Some(wheels) = board(size, speed) {
                hold("engine", wheels);
            }
        }
        StandIn::Bike if speed > 0.8 => {
            let recipe = Recipe::Freewheel;
            hold(
                "engine",
                Sounding::here(recipe).pitched((speed / recipe.made_at()).clamp(0.3, 2.0)),
            );
        }
        StandIn::Plane | StandIn::Seaplane if runs => {
            let pitch = 0.75 + 0.35 * (speed / 50.0).min(1.0);
            hold("engine", Sounding::here(Recipe::Propeller).pitched(pitch));
        }
        // It is towed or parked with its engines off, and pushed by them otherwise.
        StandIn::Jet if runs || engines_run(entity) => {
            hold("engine", turbofan((speed / 120.0).min(1.0)));
        }
        StandIn::HelicopterRunning => hold("engine", Sounding::here(Recipe::Rotor)),
        StandIn::HeavyHelicopterRunning => {
            hold("engine", Sounding::here(Recipe::HeavyRotor));
        }
        StandIn::Bees => hold("bees", Sounding::here(Recipe::Bees)),
        StandIn::BeesRestless => hold(
            "bees",
            Sounding::here(Recipe::Bees).louder(6.0).pitched(1.08),
        ),
        StandIn::BeesRoused => hold(
            "bees",
            Sounding::here(Recipe::Bees).louder(11.0).pitched(1.2),
        ),
        // Its engine is still, and only the air is heard about it.
        StandIn::TroubledPlane if speed > 6.0 => {
            hold("air", Sounding::here(Recipe::Flutter).louder(14.0));
        }
        StandIn::Boat if runs => {
            let pitch = 0.45 + 0.75 * (speed / 14.0).min(1.0);
            hold("engine", Sounding::here(Recipe::Outboard).pitched(pitch));
            hold("wash", wash(speed));
        }
        StandIn::JetSki if runs => {
            let pitch = 0.6 + 1.0 * (speed / 25.0).min(1.0);
            hold("engine", Sounding::here(Recipe::Outboard).pitched(pitch));
            hold("wash", wash(speed));
        }
        StandIn::GasPlume => hold("engine", Sounding::here(Recipe::Jet).louder(2.0)),
        StandIn::Jetpacker => hold("engine", Sounding::here(Recipe::Jet)),
        StandIn::Submersible if runs => hold("engine", Sounding::here(Recipe::Thrusters)),
        StandIn::Flier | StandIn::Wingsuit => {
            hold("cloth", Sounding::here(Recipe::Flutter).louder(6.0))
        }
        StandIn::Parachutist => hold("cloth", Sounding::here(Recipe::Flutter).louder(-8.0)),
        StandIn::Surfer
        | StandIn::Dinghy
        | StandIn::Paddleboard
        | StandIn::Kayak
        | StandIn::WindBoardSailed => hold("wash", wash(speed)),
        _ => {}
    }
}

/// Whether a whale of a size in metres whose underside is at `at` has its back
/// out of the sea.
fn whale_is_up(at: DVec3, size: Vec3) -> bool {
    Geodetic::from_ecef(at).height_m + f64::from(size.y) > 0.0
}

/// How fast something goes up, in metres per second.
fn climbs_m_s(mover: &Mover) -> f64 {
    mover.velocity.dot(mover.at.normalize_or(DVec3::Y))
}

/// The voice of an animal, if it is one that has any now.
fn calls_of(
    kind: StandIn,
    size: Vec3,
    color: [f32; 4],
    mover: &Mover,
    scene: &SoundScene<'_>,
) -> Option<Calls> {
    let by_day = scene.sun_rad > 0.0;
    let strong = color[0].max(color[2]) - color[0].min(color[2]);
    match kind {
        // One that somebody keeps talks by day and by lamplight.
        StandIn::Bird if size.x < PARAKEET_UP_TO_M && strong > PARROT_FROM => {
            calls(Recipe::Parrot, 17.0, 0.4)
        }
        StandIn::Struggling => calls(Recipe::Help, 4.5, 0.6),
        StandIn::PoliceCarThere => calls(Recipe::PoliceRadio, 9.0, 0.55),
        // A quail does not fly, and stands higher than any bird on the wing is thick.
        StandIn::Bird if size.y > size.x && by_day => calls(Recipe::Quail, 16.0, 0.3),
        StandIn::Bird if size.x < PARAKEET_UP_TO_M && by_day => calls(Recipe::Parakeets, 7.0, 0.45),
        // A vulture has no voice.
        StandIn::Bird if size.x > CROW_UP_TO_M && color[1] < VULTURE_UP_TO => None,
        // Pelicans hardly ever make a sound once they are grown.
        // What flies over the hills at night is an owl.
        StandIn::Bird if !by_day && color[1] < OWL_UP_TO => calls(Recipe::Hoot, 22.0, 0.5),
        StandIn::Bird if size.x > PELICAN_FROM_M || !by_day => None,
        // One that gets up off the ground beats the air with its wings.
        StandIn::Bird if climbs_m_s(mover) > GETS_UP_M_S => calls(Recipe::WingClaps, 1.4, 0.8),
        StandIn::Bird if size.x < CROW_UP_TO_M => calls(Recipe::Crow, 11.0, 0.25),
        StandIn::Bird if color[1] > GULL_FROM => calls(Recipe::Gull, 8.0, 0.5),
        StandIn::Bird => calls(Recipe::Hawk, 28.0, 0.5),
        StandIn::Dog => calls(Recipe::Bark, 14.0, 0.35),
        StandIn::Bobcat if size.y < CAT_UP_TO_M => calls(Recipe::Mew, 40.0, 0.3),
        StandIn::Coyote if !by_day => calls(Recipe::Howl, 40.0, 0.5),
        // A deer snorts when it runs from something.
        StandIn::Deer if mover.velocity.length() > 5.0 => calls(Recipe::Snort, 3.0, 0.5),
        StandIn::Dolphin if scene.status.activity == PlayerActivity::Diving => {
            calls(Recipe::DolphinWhistle, 5.0, 0.6)
        }
        StandIn::Dolphin => calls(Recipe::DolphinBlow, 12.0, 0.6),
        // It is heard breathing only while its back is out of the water.
        StandIn::Whale if whale_is_up(mover.at, size) => calls(Recipe::WhaleBlow, 7.0, 0.2),
        StandIn::Rat if mover.velocity.length() > RAT_RUNS_M_S => {
            calls(Recipe::RatSqueaks, 2.5, 0.5)
        }
        StandIn::SeaLion => calls(Recipe::SeaLionBark, 14.0, 0.5),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_engine_climbs_through_each_gear_and_drops_at_the_change() {
        assert_eq!(turns_at(0.0), TURNS.0);
        assert!(turns_at(4.9) > 2_800.0);
        assert!((1_500.0..1_600.0).contains(&turns_at(5.1)));
        assert!(turns_at(60.0) <= TURNS.2);
    }

    #[test]
    fn an_engine_is_as_loud_between_its_two_sounds_as_on_either_side() {
        let level_db = |rpm: f32| {
            engine(CarKind::Saloon, rpm, None)
                .map(|(sounding, _)| sounding.level_db)
                .fold(f32::NEG_INFINITY, ow_sound::louder_together_db)
        };
        let mut last = level_db(800.0);
        for step in 9..60 {
            let next = level_db(step as f32 * 100.0);
            assert!(next > last && next < last + 2.0, "{step}: {last} to {next}");
            last = next;
        }
        for (sounding, _) in engine(CarKind::Saloon, 2_600.0, None) {
            assert!((0.5..2.0).contains(&sounding.pitch), "{sounding:?}");
        }
        // A sports car has a voice of its own, and more of it.
        let sports: Vec<Share> = engine(CarKind::Sports, 2_600.0, None).collect();
        assert_eq!(sports.len(), 1);
        assert_eq!(sports[0].0.recipe, Recipe::Sporty);
        assert!(sports[0].0.level_db > level_db(2_600.0) + 3.0);
    }

    #[test]
    fn an_animal_calls_now_and_then_at_the_same_moments_for_everyone() {
        let calls = calls(Recipe::Gull, 8.0, 0.5).unwrap();
        let heard = |step_s: f64| {
            let steps = (800.0 / step_s) as u32;
            (1..=steps)
                .filter(|step| {
                    let now = f64::from(*step) * step_s;
                    calls_between(NetId(7), now - step_s, now, &calls)
                })
                .count()
        };
        let times = heard(1.0 / 60.0);
        assert!((25..75).contains(&times), "{times}");
        // A client that draws half as often hears no fewer, but for one that
        // falls between two turns.
        assert!(times.abs_diff(heard(1.0 / 30.0)) <= 2);
    }
}
