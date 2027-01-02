//! The sounds of the player: their steps, what they drive, the air past
//! their ears, and the lists they open.

use super::mixer::{Mixer, Sounding};
use super::others::{
    beeps, begins, board, diesel, dips_every_m, engine, has_a_diesel, hoof_beat, hoof_beat_m,
    motor, motorcycle, slide, turbofan,
};
use super::outings::leans_rad;
use super::scene::SoundScene;
use super::steps::{SPLASHES_FROM, step, worn_by};
use super::worn::worn;
use crate::bike_mesh::{MOTORCYCLE_FROM_M, SKATEBOARD_BELOW_M};
use ow_math::{DVec3, Vec3};
use ow_port_audio::AudioBus;
use ow_session::{
    Appearance, AttemptStatus, FlownRigging, Footwear, PlayerActivity, PlayerStatus,
    ReplicatedEntity, StandIn,
};
use ow_sound::Recipe;
use ow_terrain::Ground;
use ow_vehicles::{CarKind, has_flat_tyres};

/// How much quieter an engine is to whoever sits behind it with the windows
/// up, in decibels, and how much louder than a metre away to whoever sits on
/// it.
const IN_CAR_DB: f32 = -8.0;
const IN_PLANE_DB: f32 = -18.0;
/// The same in a jet, whose engines are far behind.
const IN_JET_DB: f32 = -22.0;
/// The same for the pump that moves its wheels.
const GEAR_DB: f32 = -8.0;
/// The same for the hook that holds its wheels, and for the motor of the flaps, which is under
/// the floor.
const LOCKS_DB: f32 = -5.0;
const FLAPS_DB: f32 = 7.0;
/// What the server says does not come with every frame: flaps move on for so long after they were
/// last seen to, in seconds.
const FLAPS_MOVE_ON_S: f64 = 0.12;
/// Wheels that are this far in or out are at the end of their way, as a share of it.
const WHEELS_AT_END: f32 = 0.01;
/// The engine of a bike races by this share and is so much louder, in decibels, once its front is
/// up as far as the second of these, in radians, or its wheels are so far off the ground, in
/// metres; and how long it takes to, in seconds.
pub(super) const RACES_BY: f32 = 0.32;
pub(super) const RACES_DB: f32 = 3.0;
const ON_BACK_WHEEL_RAD: (f32, f32) = (0.3, 0.65);
const IN_AIR_M: f32 = 0.12;
const RACES_IN_S: f64 = 0.16;
/// The same of the beeps of a truck that backs, which come from its far end.
const BEHIND_CAB_DB: f32 = -20.0;
/// The slowest a car's engine turns, in turns a minute, and the share of its
/// strength a car has lost when it does not turn any more.
const IDLES_AT_RPM: f32 = 700.0;
const WRECKED_FROM: f32 = 0.995;
/// How much of a jetpack is left behind a helmet, in decibels.
const HELMET_DB: f32 = -22.0;
/// Someone who goes faster than this on foot runs, in metres per second, and
/// their steps are louder by so many decibels.
pub(super) const RUNS_FROM_M_S: f32 = 3.5;
const RUNNING_DB: f32 = 7.0;
/// How much softer the steps of someone who keeps low are, in decibels.
const LOW_DB: f32 = -9.0;
/// How often a diver breathes out, and for how long, in seconds.
const BREATHES_EVERY_S: f64 = 4.6;
const BREATHES_FOR_S: f64 = 1.3;
/// A car that loses speed faster than this slides, in metres per second
/// squared, if it goes at least so fast, in metres per second.
const SLIDES_FROM_M_S2: f64 = 6.5;
const SLIDES_ABOVE_M_S: f32 = 4.0;
/// One that goes sideways faster than this does too, in metres per second.
const SLIPS_FROM_M_S: f64 = 2.5;
/// How long tyres are heard after they stop sliding, in seconds.
const SLIDES_ON_S: f64 = 0.15;
/// The air past one's ears is this much louder for ten times the speed, in
/// decibels: the noise of rough air grows with the fifth power or so.
const AIR_DB_TENFOLD: f32 = 52.0;
/// Below this speed nothing is heard of it, in metres per second.
const AIR_FROM_M_S: f32 = 5.0;
/// How long a swimmer takes over a stroke, in seconds, and how slow they can
/// be without taking any, in metres per second.
const STROKE_EVERY_S: f64 = 1.3;
const STROKES_FROM_M_S: f32 = 0.4;
/// How much of flat tyres comes up through the floor of a car, in decibels.
const FLAT_DB: f32 = -10.0;
/// Two tyres on loose ground, against four, in decibels.
const TWO_WHEELS_DB: f32 = -5.0;

/// What of the player is remembered from frame to frame.
#[derive(Default)]
pub(super) struct Own {
    before: Option<PlayerStatus>,
    /// What the player was last drawn as.
    was: Option<StandIn>,
    /// How long tyres go on sliding, in seconds.
    sliding_s: f64,
    /// The tick its car was last seen at and where it was, in Earth-centred metres.
    was_at: Option<(u64, DVec3)>,
    since_stroke_s: f64,
    /// How far the horse under the player has gone since a hoof was last heard, in
    /// metres.
    since_hoof_m: f32,
    /// The same since a paddle last went into the water.
    since_dip_m: f32,
    /// How long the flaps still count as moving, in seconds.
    flaps_s: f64,
    /// How much its engine races, 0 to 1.
    raced: f32,
}

/// How much the engine of a bike races, 0 to 1, that is so far off the ground, in metres, or
/// has its front up so far, in radians: with its wheel in the air nothing holds it back, and on
/// one wheel it is the engine that keeps it there.
pub(super) fn races(above_m: f32, nose_rad: f32) -> f32 {
    let (from, full) = ON_BACK_WHEEL_RAD;
    let on_back = ((nose_rad - from) / (full - from)).clamp(0.0, 1.0);
    if above_m > IN_AIR_M { 1.0 } else { on_back }
}

/// How much louder something is that grows with speed: at `tenfold_db`
/// decibels for each ten times the speed it was made at.
pub(super) fn with_speed(recipe: Recipe, speed_m_s: f32, tenfold_db: f32) -> f32 {
    (speed_m_s.max(0.1) / recipe.made_at()).log10() * tenfold_db
}

/// The sound of the ground under tyres for whoever is a metre away, given how
/// wet it is, 0 to 1.
pub(super) fn tyres(speed_m_s: f32, wetness: f64, ground: Ground) -> Option<Sounding> {
    if speed_m_s < 1.0 {
        return None;
    }
    let recipe = if ground != Ground::Paved {
        Recipe::TyresLoose
    } else if wetness > SPLASHES_FROM {
        Recipe::TyresWet
    } else {
        Recipe::Tyres
    };
    // Tyres are 9 dB louder for twice the speed.
    let louder_db = with_speed(recipe, speed_m_s, 30.0);
    let pitch = (speed_m_s / recipe.made_at()).powf(0.25).clamp(0.6, 1.5);
    Some(Sounding::here(recipe).louder(louder_db).pitched(pitch))
}

pub(super) fn interface(recipe: Recipe) -> Sounding {
    Sounding {
        bus: AudioBus::Interface,
        ..Sounding::here(recipe)
    }
}

/// A clock that is set back by more than this has begun anew, in seconds.
const BEGINS_ANEW_S: f32 = 1.0;

/// What is heard as a timed try ends: with a medal, without one, or because the time is up and
/// it begins anew.
fn ends(was: Option<&AttemptStatus>, now: Option<&AttemptStatus>) -> Option<Recipe> {
    let (was, now) = (was?, now?);
    if was.id != now.id || was.finish.is_some() {
        return None;
    }
    match now.finish {
        Some(finish) if finish.medal.is_some() => Some(Recipe::MedalWon),
        Some(_) => Some(Recipe::TryIsOver),
        None => (now.clock_s + BEGINS_ANEW_S < was.clock_s).then_some(Recipe::TryIsOver),
    }
}

impl Own {
    pub(super) fn sound(&mut self, scene: &SoundScene<'_>, mixer: &mut Mixer) {
        let status = scene.status;
        // The first status only sets the counts, so joining a session late
        // does not play every footstep there has been.
        let was_rigged = self.before.as_ref().and_then(|before| before.rigging);
        if let Some(before) = self.before.take() {
            self.what_changed(&before, scene, mixer);
            self.slides(&before, scene, mixer);
        }
        self.moves(scene, mixer);
        self.hooves(scene, mixer);
        self.goes_on(scene, was_rigged, mixer);
        self.before = Some(status.clone());
    }

    /// What the player does with their body, and what is loose on what they drive.
    fn moves(&mut self, scene: &SoundScene<'_>, mixer: &mut Mixer) {
        let Some((entity, kind, size)) = own_figure(scene) else {
            self.was = None;
            return;
        };
        let was = self.was.replace(kind);
        if let Some(begins) = was.and_then(|was| begins(was, kind)) {
            mixer.once(begins);
        }
        let status = scene.status;
        let speed = status.speed_m_s.abs();
        if kind == StandIn::Sliding {
            mixer.hold(("own slide", 0), slide(scene.around.underfoot, speed));
        }
        for (what, sounding) in worn(entity, speed) {
            let sounding = match status.activity {
                PlayerActivity::Driving => sounding.louder(IN_CAR_DB),
                _ => sounding,
            };
            mixer.hold((what, scene.own.0), sounding);
        }
        if status.activity == PlayerActivity::Driving
            && status.gear < 0
            && speed > 0.2
            && beeps(kind, size)
        {
            let backs = Sounding::here(Recipe::Backing).louder(BEHIND_CAB_DB);
            mixer.hold(("own backs", 0), backs);
        }
    }

    /// The hooves of the horse under the player.
    fn hooves(&mut self, scene: &SoundScene<'_>, mixer: &mut Mixer) {
        let speed_m_s = scene.status.speed_m_s;
        if !rides_a(scene, |kind, _| kind == StandIn::Horse) {
            return;
        }
        self.since_hoof_m += speed_m_s * scene.elapsed_s as f32;
        if self.since_hoof_m > hoof_beat_m(speed_m_s) {
            self.since_hoof_m = 0.0;
            mixer.once(hoof_beat(scene.around.underfoot, speed_m_s));
        }
    }

    fn what_changed(&self, before: &PlayerStatus, scene: &SoundScene<'_>, mixer: &mut Mixer) {
        let status = scene.status;
        if status.footsteps != before.footsteps {
            let run_db = if status.speed_m_s > RUNS_FROM_M_S {
                RUNNING_DB
            } else {
                0.0
            };
            let is_low = self
                .was
                .is_some_and(|was| matches!(was, StandIn::Crouching | StandIn::InCover));
            let low_db = if is_low { LOW_DB } else { 0.0 };
            let footwear = own_figure(scene).map_or(Footwear::Trainers, |own| worn_by(own.0));
            let is_in_creek = scene.around.creek.is_some_and(|creek| creek.is_in);
            let on = (scene.around.underfoot, status.weather.wetness, is_in_creek);
            for part in step(footwear, on, status.footsteps) {
                mixer.once(part.louder(run_db + low_db));
            }
        }
        if status.landings != before.landings {
            mixer.once(Sounding::here(Recipe::Land));
        }
        if status.splashes != before.splashes {
            mixer.once(Sounding::here(Recipe::Splash));
        }
        if let (Some(now), Some(was)) = (status.rigging, before.rigging) {
            let at_end = |out: f32| !(WHEELS_AT_END..=1.0 - WHEELS_AT_END).contains(&out);
            if at_end(now.wheels_out) && !at_end(was.wheels_out) {
                mixer.once(Sounding::here(Recipe::WheelsLock).louder(LOCKS_DB));
            }
        }
        if status.money_cents != before.money_cents {
            mixer.once(interface(Recipe::Coins));
        }
        if status.panel.is_empty() != before.panel.is_empty() {
            let recipe = if before.panel.is_empty() {
                Recipe::Open
            } else {
                Recipe::Tick
            };
            mixer.exactly_once(interface(recipe));
        } else if status.panel != before.panel {
            mixer.exactly_once(interface(Recipe::Tick));
        }
        if status.scenario_step != before.scenario_step && status.scenario_step.0 > 1 {
            mixer.exactly_once(interface(Recipe::Notice));
        }
        if let Some(ends) = ends(before.attempt.as_ref(), status.attempt.as_ref()) {
            mixer.exactly_once(interface(ends));
        }
    }

    /// Tyres that slide under braking.
    fn slides(&mut self, before: &PlayerStatus, scene: &SoundScene<'_>, mixer: &mut Mixer) {
        let status = scene.status;
        let drives = |status: &PlayerStatus| status.activity == PlayerActivity::Driving;
        // The status comes with the server's ticks, not with every frame.
        if status.tick != before.tick {
            let ticks = status.tick.saturating_sub(before.tick) as f64;
            let lost_m_s2 = f64::from(before.speed_m_s - status.speed_m_s) * 60.0 / ticks.max(1.0);
            if drives(status)
                && drives(before)
                && before.speed_m_s > SLIDES_ABOVE_M_S
                && lost_m_s2 > SLIDES_FROM_M_S2
            {
                self.sliding_s = SLIDES_ON_S;
            }
            let own = scene.snapshot.entities.iter().find(|it| it.id == scene.own);
            let now = own.map(|own| own.transform).filter(|_| drives(status));
            if let (Some(now), Some((tick, was))) = (now, self.was_at) {
                let took_s = status.tick.saturating_sub(tick).max(1) as f64 / 60.0;
                let right = now.rotation.rotate(Vec3::X).as_dvec3();
                let aside_m_s = (now.translation - was).dot(right).abs() / took_s;
                if aside_m_s > SLIPS_FROM_M_S && status.speed_m_s.abs() > 1.0 {
                    self.sliding_s = SLIDES_ON_S;
                }
            }
            self.was_at = now.map(|now| (status.tick, now.translation));
        }
        self.sliding_s = (self.sliding_s - scene.elapsed_s).max(0.0);
        // Tyres only howl on something hard.
        if self.sliding_s > 0.0 && drives(status) && status.ground == Ground::Paved {
            let fast = (status.speed_m_s / 20.0).clamp(0.0, 1.0);
            mixer.hold(
                ("skid", 0),
                Sounding::here(Recipe::Skid)
                    .louder(IN_CAR_DB - 6.0 * (1.0 - fast))
                    .pitched(0.85 + 0.25 * fast),
            );
        }
    }

    fn goes_on(
        &mut self,
        scene: &SoundScene<'_>,
        was_rigged: Option<FlownRigging>,
        mixer: &mut Mixer,
    ) {
        let status = scene.status;
        let speed = status.speed_m_s.abs();
        let through_air = speed.hypot(status.climb_m_s);
        let mut hold = |what: &'static str, sounding: Sounding| mixer.hold((what, 0), sounding);
        let mut air_db = None;
        match status.activity {
            PlayerActivity::Driving => {
                let runs = status.vehicle_damage < WRECKED_FROM;
                if status.engine_rpm <= 0.0 {
                    if runs {
                        hold("own engine", motor(speed).louder(IN_CAR_DB));
                    }
                } else if rides_a(scene, |_, size| has_a_diesel(CarKind::of_size(size))) {
                    if runs {
                        let turns = diesel(status.engine_rpm.max(IDLES_AT_RPM));
                        hold("own engine", turns.louder(IN_CAR_DB));
                    }
                } else {
                    let kind = own_figure(scene)
                        .map_or(CarKind::Saloon, |(_, _, size)| CarKind::of_size(size));
                    let rpm = status.engine_rpm.max(IDLES_AT_RPM);
                    for (sounding, _) in engine(kind, rpm, None).filter(|_| runs) {
                        hold("own engine", sounding.louder(IN_CAR_DB));
                    }
                }
                if let Some(tyres) = tyres(speed, status.weather.wetness, status.ground) {
                    hold("own tyres", tyres.louder(IN_CAR_DB - 6.0));
                }
                if has_flat_tyres(status.stages) && speed > 0.5 {
                    let recipe = Recipe::FlatTyre;
                    let fast_db = with_speed(recipe, speed, 18.0).min(6.0);
                    let slaps = Sounding::here(recipe).louder(FLAT_DB + fast_db);
                    hold(
                        "own flat",
                        slaps.pitched((speed / recipe.made_at()).clamp(0.3, 2.0)),
                    );
                }
                air_db = Some(-16.0);
            }
            PlayerActivity::Riding => {
                let motor = own_figure(scene).filter(|(.., size)| size.x >= MOTORCYCLE_FROM_M);
                if let Some((entity, _, size)) = motor {
                    let turns = motorcycle(size, speed, true);
                    let eased = races(status.above_m, leans_rad(entity));
                    self.raced +=
                        (eased - self.raced) * (1.0 - (-scene.elapsed_s / RACES_IN_S).exp()) as f32;
                    let faster = 1.0 + RACES_BY * self.raced;
                    hold(
                        "own engine",
                        turns
                            .louder((speed / 30.0).min(1.0) * 4.0 - 4.0 + RACES_DB * self.raced)
                            .pitched(turns.pitch * faster),
                    );
                } else if rides_a(scene, |kind, size| {
                    kind == StandIn::Bike && size.x < SKATEBOARD_BELOW_M
                }) {
                    let size = own_figure(scene).map_or(Vec3::ZERO, |(.., size)| size);
                    if let Some(wheels) = board(size, speed) {
                        hold("own engine", wheels);
                    }
                } else if speed > 0.8 && rides_a(scene, |kind, _| kind == StandIn::Bike) {
                    let recipe = Recipe::Freewheel;
                    hold(
                        "own engine",
                        Sounding::here(recipe)
                            .louder(with_speed(recipe, speed, 20.0))
                            .pitched((speed / recipe.made_at()).clamp(0.3, 2.0)),
                    );
                }
                if status.ground != Ground::Paved
                    && rides_a(scene, |kind, _| kind == StandIn::Bike)
                    && let Some(tyres) = tyres(speed, status.weather.wetness, status.ground)
                {
                    hold("own tyres", tyres.louder(TWO_WHEELS_DB));
                }
                air_db = Some(-4.0);
            }
            PlayerActivity::Flying if rides_a(scene, |kind, _| kind == StandIn::Jet) => {
                let rigging = status.rigging;
                let runs = rigging.map_or(1.0, |rigging| rigging.runs);
                hold("own engine", turbofan(runs).louder(IN_JET_DB));
                if let (Some(now), Some(was)) = (rigging, was_rigged)
                    && now.flaps_out != was.flaps_out
                {
                    self.flaps_s = FLAPS_MOVE_ON_S;
                }
                self.flaps_s = (self.flaps_s - scene.elapsed_s).max(0.0);
                if self.flaps_s > 0.0 {
                    hold(
                        "own flaps",
                        Sounding::here(Recipe::FlapMotor).louder(FLAPS_DB),
                    );
                }
                // The pump that folds the wheels away or lets them down.
                if rigging.is_some_and(|it| (0.01..0.99).contains(&it.wheels_out)) {
                    hold(
                        "own gear",
                        Sounding::here(Recipe::Hydraulics).louder(GEAR_DB),
                    );
                }
                // Wheels and flaps that hang out stand in the wind.
                let out = rigging.map_or(0.0, |it| it.wheels_out.max(it.flaps_out * 0.6));
                air_db = Some(-14.0 + 6.0 * out);
            }
            PlayerActivity::Flying => {
                let recipe = Recipe::Propeller;
                let pitch = 0.75 + 0.35 * (through_air / 50.0).min(1.0);
                hold(
                    "own engine",
                    Sounding::here(recipe).louder(IN_PLANE_DB).pitched(pitch),
                );
                air_db = Some(-12.0);
            }
            PlayerActivity::Helicopter => {
                let recipe = if rides_a(scene, is_heavy_helicopter) {
                    Recipe::HeavyRotor
                } else {
                    Recipe::Rotor
                };
                hold("own engine", Sounding::here(recipe).louder(IN_PLANE_DB));
                air_db = Some(-12.0);
            }
            PlayerActivity::Boating => {
                let recipe = Recipe::Outboard;
                hold(
                    "own engine",
                    Sounding::here(recipe)
                        .louder(-6.0 + (speed / 12.0).min(1.0) * 6.0)
                        .pitched(0.45 + 0.75 * (speed / 14.0).min(1.0)),
                );
                hold("own wash", wash(speed));
                air_db = Some(-4.0);
            }
            PlayerActivity::JetSkiing => {
                let recipe = Recipe::Outboard;
                hold(
                    "own engine",
                    Sounding::here(recipe)
                        .louder(-5.0 + (speed / 15.0).min(1.0) * 6.0)
                        .pitched(0.6 + 1.0 * (speed / 25.0).min(1.0)),
                );
                hold("own wash", wash(speed));
                air_db = Some(-2.0);
            }
            PlayerActivity::Sailing
            | PlayerActivity::Paddling
            | PlayerActivity::Kayaking
            | PlayerActivity::Windsurfing => {
                hold("own wash", wash(speed));
                let dips_m = match status.activity {
                    PlayerActivity::Kayaking => dips_every_m(StandIn::Kayak),
                    PlayerActivity::Paddling => dips_every_m(StandIn::Paddleboard),
                    _ => f32::INFINITY,
                };
                self.since_dip_m += speed * scene.elapsed_s as f32;
                if self.since_dip_m > dips_m {
                    self.since_dip_m = 0.0;
                    mixer.once(Sounding::here(Recipe::Paddle));
                }
            }
            // A machine is heard as others hear it: see `machines`.
            PlayerActivity::Operating => {}
            PlayerActivity::Jetpack => {
                let recipe = Recipe::Jet;
                hold("own engine", Sounding::here(recipe).louder(HELMET_DB));
                air_db = Some(-10.0);
            }
            PlayerActivity::Submerged => {
                let pitch = 0.7 + 0.5 * (speed / 5.0).min(1.0);
                hold(
                    "own engine",
                    Sounding::here(Recipe::Thrusters).pitched(pitch),
                );
            }
            PlayerActivity::Surfing => {
                hold("own wash", wash(speed).louder(4.0));
                air_db = Some(-4.0);
            }
            PlayerActivity::Wingsuit | PlayerActivity::Parachute => {
                let share = if status.activity == PlayerActivity::Wingsuit {
                    0.0
                } else {
                    -14.0
                };
                hold("own cloth", Sounding::here(Recipe::Flutter).louder(share));
                air_db = Some(0.0);
            }
            PlayerActivity::Freefall
            | PlayerActivity::Falling
            | PlayerActivity::Swinging
            | PlayerActivity::OnTrain
            | PlayerActivity::Down => air_db = Some(0.0),
            PlayerActivity::Swimming => {
                hold("own wash", wash(speed).louder(-14.0));
                self.since_stroke_s += scene.elapsed_s;
                if speed > STROKES_FROM_M_S && self.since_stroke_s > STROKE_EVERY_S {
                    self.since_stroke_s = 0.0;
                    mixer.once(Sounding::here(Recipe::Stroke));
                }
            }
            PlayerActivity::Diving => {
                if scene.seconds.rem_euclid(BREATHES_EVERY_S) < BREATHES_FOR_S {
                    hold("own breath", Sounding::here(Recipe::Bubbles));
                }
            }
            PlayerActivity::OnFoot
            | PlayerActivity::Climbing
            | PlayerActivity::Waiting
            | PlayerActivity::OnWheel
            | PlayerActivity::OnRings
            | PlayerActivity::OnSwing
            | PlayerActivity::OnSlide
            | PlayerActivity::OnSeesaw
            | PlayerActivity::InTree
            | PlayerActivity::InDrain
            | PlayerActivity::InSewer
            | PlayerActivity::Exercising
            | PlayerActivity::OnBars
            | PlayerActivity::OnDome
            | PlayerActivity::OnBoard
            | PlayerActivity::Sleeping
            | PlayerActivity::AtGame
            | PlayerActivity::OnCarousel
            | PlayerActivity::OnLift
            | PlayerActivity::Passenger
            | PlayerActivity::Rescued
            | PlayerActivity::DrivingTrain
            | PlayerActivity::OnBus => {}
        }
        if let Some(share_db) = air_db
            && through_air > AIR_FROM_M_S
        {
            let recipe = Recipe::AirRush;
            mixer.hold(
                ("own air", 0),
                Sounding::here(recipe)
                    .louder(with_speed(recipe, through_air, AIR_DB_TENFOLD) + share_db)
                    .pitched((through_air / recipe.made_at()).powf(0.35).clamp(0.5, 1.8)),
            );
        }
    }
}

/// Water along something that goes through it.
pub(super) fn wash(speed_m_s: f32) -> Sounding {
    let recipe = Recipe::HullWash;
    Sounding::here(recipe)
        .louder(with_speed(recipe, speed_m_s.max(0.6), 34.0))
        .pitched((speed_m_s / recipe.made_at()).powf(0.2).clamp(0.6, 1.4))
}

/// What the player is drawn as, which is what they ride: the thing, its kind and its size.
fn own_figure<'a>(scene: &SoundScene<'a>) -> Option<(&'a ReplicatedEntity, StandIn, Vec3)> {
    let mut entities = scene.snapshot.entities.iter();
    let entity = entities.find(|entity| entity.id == scene.own)?;
    match &entity.appearance {
        Appearance::Figure { kind, size, .. } => Some((entity, *kind, *size)),
        _ => None,
    }
}

/// Whether that is a heavy helicopter.
fn is_heavy_helicopter(kind: StandIn, _: Vec3) -> bool {
    matches!(
        kind,
        StandIn::HeavyHelicopter | StandIn::HeavyHelicopterRunning
    )
}

/// Whether what the player is drawn as, which is what they ride, is of a kind and a size
/// that `is` says yes to.
fn rides_a(scene: &SoundScene<'_>, is: impl Fn(StandIn, Vec3) -> bool) -> bool {
    own_figure(scene).is_some_and(|(_, kind, size)| is(kind, size))
}
