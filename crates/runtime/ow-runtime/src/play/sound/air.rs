//! The air, the sea, the town, fire and the ground: what is all around.

use super::mixer::{Mixer, Sounding};
use super::own::with_speed;
use super::scene::{Shut, SoundScene, Underfoot};
use crate::airliners::AirSort;
use crate::fireworks::{Display, Shape};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, SeededRng, Vec3, smoothstep};
use ow_port_audio::AudioBus;
use ow_props::Prop;
use ow_session::{NetId, PlayerActivity};
use ow_sound::Recipe;
use ow_weather::strikes_where;
use std::f64::consts::{PI, TAU};

/// Water runs along the kerbs in more rain than this, in millimetres an hour, and how much
/// quieter it is than a creek at one's feet in the rain below, in decibels.
const KERBS_RUN_FROM_MM_H: f64 = 1.5;
const KERBS_DB: f32 = -12.0;
/// The rain, in millimetres an hour, that the sound of rain was made for.
const RAIN_MM_H: f64 = 4.0;
/// The wind the sounds of it were made for, in metres per second.
const WIND_M_S: f64 = 8.0;
/// The wind that the howl of a gale was made for and the least there is any in, in metres
/// per second. Where nothing stands it has little to howl round, and it is so much quieter,
/// in decibels; indoors it is heard at the windows, and only so much quieter.
const GALE_M_S: f64 = 17.0;
const GALE_FROM_M_S: f64 = 10.0;
const BARE_DB: f32 = -9.0;
const AT_WINDOWS_DB: f32 = -9.0;
/// How much louder the thin sheet of a wave is for ten times its speed, in decibels, how
/// much quieter while it slides back, and the least speed it is heard at, in metres per
/// second.
const SWASH_DB_TENFOLD: f32 = 24.0;
const SLIDES_BACK_DB: f32 = -5.0;
const SWASH_FROM_M_S: f64 = 0.08;
/// How far over the ear the roof of a house is on its highest storey, how high another storey
/// is, in metres, and what each takes from the rain on the roof, in decibels.
const ATTIC_M: f64 = 3.5;
const STOREY_M: f64 = 3.0;
const UNDER_STOREY_DB: f32 = 9.0;
/// How many trees rustle as loud as the sound of leaves.
const TREES: f32 = 8.0;
/// Waves shorter than this lap and do not break, in metres.
const BREAKS_FROM_M: f32 = 0.15;
/// How long one wave comes after another at one place of a beach, in
/// seconds.
const WAVE_EVERY_S: f64 = 11.0;
/// From further off than this single waves are not told apart, in metres.
const TOLD_APART_M: f64 = 160.0;
/// How far off the sound of the sea was made for, in metres.
const SURF_AT_M: f64 = 60.0;
/// How far off thunder is heard, in metres.
const HEARD_WITHIN_M: f64 = 9_000.0;
/// Thunder from nearer than this cracks.
const CRACKS_WITHIN_M: f64 = 1_600.0;
/// Mixed into the time to deal out waves and birds.
const WAVE_SALT: u64 = 0x7761_7665;
const BIRD_SALT: u64 = 0x6269_7264;
/// How often a tree has the chance of a bird that sings, in seconds.
const SINGS_EVERY_S: f64 = 17.0;
/// The sun is this low, in radians, when crickets begin, and they stop when
/// it is colder than this, in degrees Celsius.
const CRICKETS_BELOW_RAD: f64 = -0.05;
const CRICKETS_FROM_C: f64 = 12.0;
/// Tree frogs call by night where there are trees once the ground is so wet, 0 to 1, and
/// the air warmer than this, in degrees Celsius, but not in rain heavier than so many
/// millimetres an hour.
const FROGS_FROM_WET: f64 = 0.35;
const FROGS_FROM_C: f64 = 6.0;
const FROGS_UP_TO_MM_H: f64 = 4.0;
/// How much louder dust is than its recipe where the air is full of it, in decibels: it has to
/// be heard over the wind that carries it.
const DUST_DB: f32 = 7.0;
/// Less dust in the air than this is not heard, 0 to 1.
const DUST_FROM: f64 = 0.04;
/// Cicadas begin to call when the air is as warm as the first and all do at the second, in
/// degrees Celsius, and with the sun this high, in radians. In the middle of a town there are
/// this many of those in the hills, as a share.
const CICADAS_C: (f64, f64) = (25.0, 31.0);
const CICADAS_ABOVE_RAD: f64 = 0.35;
const CICADAS_IN_TOWN: f64 = 0.15;
/// How far off rain is listened for, in metres, how heavy that rain is that the sound of it
/// was made for at the first of them, in millimetres an hour, and how much quieter than that
/// it is not heard at all, in decibels.
const RAIN_ABOUT_M: [f64; 5] = [600.0, 1_200.0, 2_000.0, 3_000.0, 4_500.0];
const HEAVY_MM_H: f64 = 10.0;
const RAIN_ABOUT_FROM_DB: f32 = -22.0;
/// How far from the ear it is given a place, in metres, and how high over it, as a share.
const RAIN_FROM_M: f64 = 60.0;
const RAIN_FROM_UP: f64 = 0.4;
/// Mixed into the time to deal out drops and waves in caves.
const CAVE_SALT: u64 = 0x6361_7665;
/// A cave shorter than this does not moan, in metres, nor in less wind than so many metres a
/// second. The sound was made for one so long and for such a wind.
const MOANS_FROM_M: f64 = 6.0;
const MOANS_FROM_M_S: f64 = 2.5;
const MOANS_LONG_M: f64 = 15.0;
const MOANS_AT_M_S: f64 = 8.0;
/// How much more of it there is at the far end, where the air is pressed together, in
/// decibels.
const MOANS_DEEP_DB: f32 = 14.0;
/// The sea is in a cave without a floor of its own when it is nearer than this, in metres.
const SEA_IN_CAVE_M: f64 = 60.0;
/// How much quieter a wave slams where a cave is open at both ends, in decibels, and how long
/// the cave is that the sound was made for, in metres.
const OPEN_ENDS_DB: f32 = -9.0;
const SURGES_LONG_M: f64 = 15.0;
/// A shelter shorter than this is dry, in metres, and drops are heard from so far before the
/// mouth.
const DRIPS_FROM_M: f64 = 7.0;
const DRIPS_WITHIN_M: f64 = 6.0;
/// At how many places drops fall, how often one may at each, in seconds, and how likely it is
/// when it has not rained for long.
const DRIPS: u64 = 4;
const DRIPS_EVERY_S: f64 = 5.0;
const DRIPS_DRY: f64 = 0.3;
/// The air that is blown through a fish tank, against that of a diver, in decibels.
const TANK_DB: f32 = -24.0;
/// The fire of a hearth, against that of a bush, in decibels.
const HEARTH_DB: f32 = -12.0;
/// How long a washing machine takes, in seconds, and what share of the time one is at work.
const WASHES_FOR_S: f64 = 2_700.0;
const WASHES_SHARE: f64 = 0.3;
/// Mixed into the place of a machine to tell it from others.
const MACHINE_SALT: u64 = 0x6d61_6368;
/// The most machines that are heard one by one, and how far off, in metres.
const MOST_MACHINES: usize = 5;
const MACHINES_WITHIN_M: f64 = 18.0;
/// The ground's speed in an earthquake that the rumble was made for, in
/// metres per second.
const QUAKE_M_S: f32 = 0.3;
/// How much louder than that a harder one is at most, in decibels: what falls
/// down in it is to be heard.
const QUAKE_LOUDER_DB: f32 = 8.0;
/// How far the sparks fly of a firework that its sound was made for, in metres.
const FIREWORK_M: f32 = 62.0;
/// One of so many shells whistles on its way up, and at one of so many people who watch marvel.
const WHISTLES_ONE_IN: u64 = 5;
const MARVELS_ONE_IN: u64 = 7;
/// How long after a shell bursts its sparks crackle, in seconds, and how much quieter those of a
/// willow do, in decibels.
const CRACKLES_AFTER_S: f64 = 0.7;
const WILLOW_DB: f32 = -7.0;
/// Less hail than this is not heard, 0 to 1.
const HAIL_FROM: f64 = 0.04;
/// So many people near by are a crowd.
const CROWD_FROM: usize = 4;
/// The most fires that are heard one by one.
const MOST_FIRES: usize = 4;
/// How much louder a creek is with each stage its water rises by, in decibels.
const CREEK_STAGE_DB: f32 = 5.0;
/// How much louder a fountain is than a creek at its lowest, in decibels.
const FOUNTAIN_DB: f32 = 9.0;
/// How much louder a dust devil rushes than sand that is blown about, and how much quieter it
/// howls than a gale, in decibels.
const WHIRL_GRIT_DB: f32 = 12.0;
const WHIRL_WIND_DB: f32 = 2.0;
/// The same for the roar of a waterspout and the wind round it.
const SPOUT_ROAR_DB: f32 = -14.0;
const SPOUT_WIND_DB: f32 = 34.0;
/// The hours that the bells of churches strike, from the first to the last of a day, and how
/// long after one stroke the next comes, in seconds.
const STRIKES_FROM_TO_H: (f64, f64) = (8.0, 20.0);
const STROKE_EVERY_S: f64 = 2.4;
/// How much later than the others each bell may begin, in seconds: no two clocks agree. And
/// how much higher or lower it is, as a share.
const CLOCKS_APART_S: f64 = 9.0;
const BELLS_APART: f64 = 0.16;
const BELL_SALT: u64 = 0x6265_6c6c;
/// How far off fires and rides are listened for, in metres.
const NEAR_M: f64 = 500.0;

/// How much louder something is for so many times as much, in decibels.
fn times_db(times: f64) -> f32 {
    10.0 * times.max(1e-6).log10() as f32
}

/// What is remembered of the air from frame to frame.
#[derive(Default)]
pub(super) struct Air {
    /// The time everyone shares at the frame before, in seconds.
    before_s: Option<f64>,
    /// The fireworks there are.
    display: Display,
    /// Whether fireworks were let off at the frame before.
    had_fireworks: bool,
    /// The hour of the day at the frame before.
    hour: Option<f64>,
    /// When the bells last began to strike, in seconds of play, and how often each strikes.
    strikes: Option<(f64, u32)>,
}

/// The moment within slot `turn`, `every_s` seconds long, that a dealt-out
/// thing happens at, and the numbers that say more of it.
fn dealt(salt: u64, which: u64, turn: f64, every_s: f64) -> (f64, SeededRng) {
    let mut rng = SeededRng::new(salt).fork(which).fork(turn.max(0.0) as u64);
    ((turn + rng.next_f64() * 0.95) * every_s, rng)
}

impl Air {
    /// Sounds all of it. `standing` are the people who stand or sit near by, and where.
    pub(super) fn sound(
        &mut self,
        scene: &SoundScene<'_>,
        standing: &[(NetId, DVec3)],
        mixer: &mut Mixer,
    ) {
        let before_s = self.before_s.replace(scene.seconds);
        let under = matches!(
            scene.status.activity,
            PlayerActivity::Diving | PlayerActivity::Submerged
        );
        if under {
            let recipe = Recipe::Underwater;
            mixer.hold(("air", 0), Sounding::around(recipe, recipe.level_db()));
        } else {
            weather(scene, mixer);
            rain_about(scene, mixer);
            town(scene, mixer);
            airliners(scene, mixer);
        }
        near_things(scene, mixer);
        for crab in scene.crabs_off {
            mixer.once(Sounding::at(Recipe::Scuttle, *crab));
        }
        for call in scene.small_calls {
            mixer.once(Sounding::at(call.recipe, call.at).pitched(call.pitch));
        }
        for flock in scene.flocks_up {
            mixer.once(Sounding::at(Recipe::WingClaps, *flock));
        }
        if let Some(before_s) = before_s.filter(|before_s| *before_s <= scene.seconds) {
            let since = (before_s, scene.seconds);
            waves(scene, since, mixer);
            thunder(scene, since, mixer);
            if !under {
                cave(scene, since, mixer);
            }
            birds(scene, since, mixer);
        }
        self.fireworks(scene, before_s, standing, mixer);
        self.bells(scene, before_s, mixer);
        if scene.status.shaking_m_s > 0.0 {
            let recipe = Recipe::Quake;
            let more_db = 20.0 * (scene.status.shaking_m_s / QUAKE_M_S).log10();
            let more_db = more_db.min(QUAKE_LOUDER_DB);
            mixer.hold(
                ("quake", 0),
                Sounding::around(recipe, recipe.level_db() + more_db),
            );
        }
    }
}

impl Air {
    /// The bells of the churches about, which strike the hour by day.
    fn bells(&mut self, scene: &SoundScene<'_>, before_s: Option<f64>, mixer: &mut Mixer) {
        let hour = scene.hour.floor();
        let before = self.hour.replace(scene.hour);
        // Not when the clock is set to another hour.
        let has_struck = before.is_some_and(|before| {
            before < hour && scene.hour - before < 0.5 && before.floor() + 1.0 == hour
        });
        if has_struck && (STRIKES_FROM_TO_H.0..=STRIKES_FROM_TO_H.1).contains(&hour) {
            let strokes = (hour as u32 + 11) % 12 + 1;
            self.strikes = Some((scene.seconds, strokes));
        }
        let (Some((from_s, strokes)), Some(before_s)) = (self.strikes, before_s) else {
            return;
        };
        let lasts_s = CLOCKS_APART_S + f64::from(strokes) * STROKE_EVERY_S;
        if scene.seconds - from_s > lasts_s {
            self.strikes = None;
            return;
        }
        for bell in &scene.around.bells {
            // Which bell it is follows from where it hangs.
            let which = bell.x.to_bits() ^ bell.y.to_bits().rotate_left(17);
            let mut rng = SeededRng::new(BELL_SALT).fork(which);
            let first_s = from_s + rng.next_f64() * CLOCKS_APART_S;
            let pitch = 1.0 + rng.range(-BELLS_APART, BELLS_APART);
            let strikes = (0..strokes).any(|stroke| {
                let at_s = first_s + f64::from(stroke) * STROKE_EVERY_S;
                (before_s..scene.seconds).contains(&at_s)
            });
            if strikes {
                mixer.once(Sounding {
                    bus: AudioBus::Ambience,
                    ..Sounding::at(Recipe::Bell, *bell).pitched(pitch as f32)
                });
            }
        }
    }

    /// Shells that burst since the frame before, as late as they are far.
    fn fireworks(
        &mut self,
        scene: &SoundScene<'_>,
        before_s: Option<f64>,
        standing: &[(NetId, DVec3)],
        mixer: &mut Mixer,
    ) {
        let status = scene.status;
        let on = status.has_fireworks.then_some(status.fireworks_of);
        self.display.note(on, scene.seconds);
        let (Some(from), Some(before_s)) = (scene.fireworks_from, before_s) else {
            return;
        };
        let frame = LocalFrame::at(from);
        let outdoors = |recipe: Recipe, at: DVec3| Sounding {
            bus: AudioBus::Ambience,
            ..Sounding::at(recipe, at)
        };
        for shell in self.display.launches(before_s, scene.seconds) {
            let from = frame.to_world(shell.from.as_dvec3());
            mixer.once(outdoors(Recipe::Mortar, from));
            if shell.seed.is_multiple_of(WHISTLES_ONE_IN) {
                let halfway = frame.to_world((shell.from + shell.at).as_dvec3() * 0.5);
                mixer.once(outdoors(Recipe::ShellWhistle, halfway));
            }
        }
        // The sparks crackle as they begin to go out.
        let later = |seconds: f64| seconds - CRACKLES_AFTER_S;
        for shell in self.display.bursts(later(before_s), later(scene.seconds)) {
            let more_db = match shell.shape {
                Shape::Glitter => 0.0,
                Shape::Willow => WILLOW_DB,
                Shape::Ball | Shape::Ring => continue,
            };
            let place = frame.to_world(shell.at.as_dvec3());
            mixer.once(outdoors(Recipe::Crackle, place).louder(more_db));
        }
        let crowd = (standing.len() >= CROWD_FROM).then(|| {
            let sum = (standing.iter()).fold(DVec3::ZERO, |sum, (_, at)| sum + *at);
            sum / standing.len() as f64
        });
        let has_ended = std::mem::replace(&mut self.had_fireworks, status.has_fireworks)
            && !status.has_fireworks;
        if let Some(crowd) = crowd.filter(|_| has_ended) {
            mixer.once(outdoors(Recipe::Cheer, crowd));
        }
        for shell in self.display.bursts(before_s, scene.seconds) {
            let place = frame.to_world(shell.at.as_dvec3());
            if let Some(crowd) = crowd.filter(|_| shell.seed.is_multiple_of(MARVELS_ONE_IN)) {
                mixer.once(outdoors(Recipe::Ooh, crowd));
            }
            // The larger one is, the deeper.
            let pitch = (FIREWORK_M / shell.reach_m).clamp(0.75, 1.3);
            mixer.once(Sounding {
                bus: AudioBus::Ambience,
                pitch,
                ..Sounding::at(Recipe::Firework, place)
            });
        }
    }
}

/// Rain, wind, leaves and the sea as a whole.
fn weather(scene: &SoundScene<'_>, mixer: &mut Mixer) {
    let weather = &scene.status.weather;
    let shut = scene.around.shut;
    // What the weather loses on its way in.
    let inside_db = scene.around.ambience_db(-16.0);
    let mut around = |what: &'static str, recipe: Recipe, more_db: f32| {
        mixer.hold(
            (what, 0),
            Sounding::around(recipe, recipe.level_db() + more_db),
        );
    };
    if weather.rain_mm_h > 0.05 {
        let more_db = times_db(weather.rain_mm_h / RAIN_MM_H);
        around("rain", Recipe::Rain, more_db + inside_db);
        if matches!(shut, Shut::Vehicle | Shut::House) {
            let roof_db = if shut == Shut::Vehicle {
                0.0
            } else {
                // Each storey between takes more of it.
                let storeys = ((scene.around.under_roof_m() - ATTIC_M) / STOREY_M).max(0.0);
                -14.0 - UNDER_STOREY_DB * storeys as f32
            };
            around("roof", Recipe::RainOnRoof, more_db + roof_db);
        }
        let hail = weather.hail(scene.seconds);
        if hail > HAIL_FROM {
            let hail_db = times_db(hail);
            around("hail", Recipe::Hail, hail_db + inside_db);
            // It drums on whatever roof there is over one.
            if matches!(shut, Shut::Vehicle | Shut::House) {
                let under_db = if shut == Shut::Vehicle { 7.0 } else { -6.0 };
                around("hail on the roof", Recipe::RainOnRoof, hail_db + under_db);
            }
        }
        // Along the kerb of every street it runs to the drains.
        let in_street = shut == Shut::Out && scene.around.underfoot == Underfoot::Paving;
        if in_street && weather.rain_mm_h > KERBS_RUN_FROM_MM_H {
            let fuller_db = 0.5 * times_db(weather.rain_mm_h / RAIN_MM_H);
            around("kerbs", Recipe::Brook, KERBS_DB + fuller_db);
        }
    }
    let dust = weather.dust();
    if dust > DUST_FROM {
        around("dust", Recipe::Grit, DUST_DB + times_db(dust) + inside_db);
    }
    let wind_m_s = weather.wind_east_m_s.hypot(weather.wind_north_m_s);
    if wind_m_s > 0.5 {
        // The noise of air grows with the fifth power of its speed.
        let more_db = 5.0 * times_db(wind_m_s / WIND_M_S);
        around("wind", Recipe::Wind, more_db + inside_db);
        if wind_m_s > GALE_FROM_M_S {
            let bare_db = if scene.around.blocks.is_empty() {
                BARE_DB
            } else {
                0.0
            };
            let shut_db = scene.around.ambience_db(AT_WINDOWS_DB);
            let gale_db = 5.0 * times_db(wind_m_s / GALE_M_S);
            around("gale", Recipe::Gale, gale_db + bare_db + shut_db);
        }
        let near = scene
            .around
            .trees
            .iter()
            .filter(|tree| tree.distance(scene.ear.translation) < 40.0)
            .count();
        if near > 0 {
            let trees_db = 10.0 * (near as f32 / TREES).log10().min(0.6);
            around(
                "leaves",
                Recipe::Leaves,
                0.6 * more_db + trees_db + inside_db,
            );
        }
    }
    if scene.around.sea_m < 3_000.0 {
        // A long beach is a line, not a point, so it fades by half as much.
        let away_db = -times_db(scene.around.sea_m.max(SURF_AT_M) / SURF_AT_M);
        let waves_m = scene.status.wave_height_m.max(0.1);
        around(
            "surf",
            Recipe::Surf,
            away_db + 20.0 * waves_m.log10() + inside_db,
        );
    }
    let is_warm = weather.temperature_c > CRICKETS_FROM_C && weather.rain_mm_h < 0.2;
    if scene.sun_rad < CRICKETS_BELOW_RAD && is_warm && scene.around.sea_m > 60.0 {
        let trees = scene.around.trees.len().min(20) as f64;
        if trees > 0.0 {
            around(
                "crickets",
                Recipe::Crickets,
                times_db(trees / 10.0) + inside_db,
            );
        }
    }
    let near = scene.around.trees.len().min(20) as f64;
    let hot = smoothstep(CICADAS_C.0, CICADAS_C.1, weather.temperature_c)
        * smoothstep(0.0, CICADAS_ABOVE_RAD, scene.sun_rad)
        * f64::from(1.0 - scene.around.town).max(CICADAS_IN_TOWN);
    if near > 0.0 && hot > 0.05 && weather.rain_mm_h < 0.05 {
        let many_db = times_db(near / 10.0 * hot);
        around("cicadas", Recipe::Cicadas, many_db + inside_db);
    }
    let is_mild = weather.temperature_c > FROGS_FROM_C && weather.rain_mm_h < FROGS_UP_TO_MM_H;
    if scene.sun_rad < CRICKETS_BELOW_RAD
        && is_mild
        && weather.wetness > FROGS_FROM_WET
        && scene.around.sea_m > 60.0
        && !scene.around.trees.is_empty()
    {
        around("frogs", Recipe::Frogs, inside_db);
    }
}

/// Heavy rain that is not here yet, or has gone by, from where it falls.
fn rain_about(scene: &SoundScene<'_>, mixer: &mut Mixer) {
    let weather = &scene.status.weather;
    let horizon = &weather.horizon;
    if horizon.is_dry() {
        return;
    }
    // Fronts are straight, so that what comes from one of them comes from ahead of it or from
    // behind it.
    let heard = [0.0, PI].into_iter().filter_map(|turned| {
        let (sin, cos) = (horizon.from_rad + turned).sin_cos();
        let loudest = RAIN_ABOUT_M.iter().map(|away_m| {
            let there = horizon.rain_mm_h(sin * away_m, cos * away_m);
            // A wide front is a line, so it fades by half as much as one place does.
            times_db((there - weather.rain_mm_h) / HEAVY_MM_H) - times_db(away_m / RAIN_ABOUT_M[0])
        });
        let more_db = loudest.fold(f32::NEG_INFINITY, f32::max);
        (more_db > RAIN_ABOUT_FROM_DB).then_some(((sin, cos), more_db))
    });
    let around = scene.around;
    for (which, ((sin, cos), more_db)) in heard.enumerate() {
        let (east, north, up) = around.local(scene.ear.translation);
        let away_m = RAIN_FROM_M;
        let local = DVec3::new(
            east + sin * away_m,
            up + away_m * RAIN_FROM_UP,
            -(north + cos * away_m),
        );
        // It is given a place near by for its side, and as loud as it is here all the same.
        let far_db = 20.0 * away_m.hypot(away_m * RAIN_FROM_UP).log10() as f32;
        mixer.hold(
            ("rain about", which as u64),
            Sounding {
                bus: AudioBus::Ambience,
                ..Sounding::at(Recipe::Downpour, around.frame.to_world(local))
                    .louder(more_db + far_db)
            },
        );
    }
}

/// What is heard of a cave: drops that fall in it, the wind over its mouth and the sea in it.
fn cave(scene: &SoundScene<'_>, (before_s, now_s): (f64, f64), mixer: &mut Mixer) {
    let Some(cave) = &scene.around.cave else {
        return;
    };
    let (mouth, end) = (cave.mouth.to_ecef(), cave.end.to_ecef());
    let ear = scene.ear.translation;
    let which = mouth.x.to_bits() ^ mouth.y.to_bits().rotate_left(17);
    let weather = &scene.status.weather;
    let ambient = |sounding: Sounding| Sounding {
        bus: AudioBus::Ambience,
        ..sounding
    };
    let wind_m_s = weather.wind_speed_m_s();
    if cave.is_shut && cave.long_m > MOANS_FROM_M && wind_m_s > MOANS_FROM_M_S {
        // The longer it is, the deeper, as with the pipe of an organ.
        let pitch = (MOANS_LONG_M / cave.long_m).powf(0.5).clamp(0.6, 1.5);
        let more_db = 3.0 * times_db(wind_m_s / MOANS_AT_M_S);
        let deep_db = MOANS_DEEP_DB * scene.around.deep_in_cave();
        let moan = Sounding::at(Recipe::Moan, mouth).louder(more_db + deep_db);
        mixer.hold(("cave", 0), ambient(moan.pitched(pitch as f32)));
    }
    let is_by_sea = !cave.has_floor && scene.around.sea_m < SEA_IN_CAVE_M;
    if is_by_sea && scene.status.wave_height_m > BREAKS_FROM_M {
        let turn = (now_s / WAVE_EVERY_S).floor();
        let (at_s, mut rng) = dealt(CAVE_SALT, which, turn, WAVE_EVERY_S);
        if (before_s..now_s).contains(&at_s) {
            let height_m = scene.status.wave_height_m * rng.range(0.7, 1.2) as f32;
            // Where the sea goes in at one end and out at the other nothing shuts the air in.
            let open_db = if cave.is_shut { 0.0 } else { OPEN_ENDS_DB };
            let surge = Sounding::at(Recipe::Surge, end).louder(20.0 * height_m.log10() + open_db);
            let pitch = (SURGES_LONG_M / cave.long_m).powf(0.25).clamp(0.75, 1.3);
            mixer.once(ambient(surge.pitched(pitch as f32)));
        }
    }
    if cave.long_m < DRIPS_FROM_M || mouth.distance(ear) > cave.long_m + DRIPS_WITHIN_M {
        return;
    }
    // Water that fell on the hill weeks ago comes through, and more of it after rain.
    let chance = DRIPS_DRY + (1.0 - DRIPS_DRY) * weather.wetness.clamp(0.0, 1.0);
    for drip in 0..DRIPS {
        let turn = (now_s / DRIPS_EVERY_S).floor();
        let place = which.rotate_left(7) ^ drip;
        let (at_s, mut rng) = dealt(CAVE_SALT, place, turn, DRIPS_EVERY_S);
        if !(before_s..now_s).contains(&at_s) || rng.next_f64() > chance {
            continue;
        }
        // Each falls at the same place every time, on the floor.
        let mut spot = SeededRng::new(CAVE_SALT).fork(place);
        let share = spot.range(0.15, 1.0);
        let size = spot.range(0.75, 1.3);
        let down = mouth.normalize_or(DVec3::Y) * (cave.mouth_m[1] * -0.5);
        let at = mouth + (end - mouth) * share + down;
        mixer.once(ambient(Sounding::at(Recipe::Drip, at).pitched(size as f32)));
    }
}

/// How fast the engines of an airship turn, of those of a light aeroplane.
const SHIP_PITCH: f32 = 0.62;
/// How much higher and louder the engines of an air show are than that of a small aeroplane.
const SHOW_PITCH: f32 = 1.3;
const SHOW_LOUDER_DB: f32 = 9.0;
/// Airliners high over, and airships lower down.
fn airliners(scene: &SoundScene<'_>, mixer: &mut Mixer) {
    for (id, sort, from) in scene.airliners {
        let sound = match sort {
            AirSort::Airliner => Sounding::at(Recipe::Airliner, *from),
            AirSort::Airship => Sounding::at(Recipe::Propeller, *from).pitched(SHIP_PITCH),
            AirSort::Paraglider => continue,
        };
        mixer.hold(
            ("airliner", *id),
            Sounding {
                bus: AudioBus::Ambience,
                ..sound
            },
        );
    }
    for (id, from) in scene.show_planes {
        // No two engines turn quite as fast.
        let pitch = SHOW_PITCH * (1.0 + 0.012 * *id as f32);
        mixer.hold(
            ("air show", *id),
            Sounding {
                bus: AudioBus::Ambience,
                ..Sounding::at(Recipe::Propeller, *from)
                    .pitched(pitch)
                    .louder(SHOW_LOUDER_DB)
            },
        );
    }
}

/// The town as a whole: more by day than by night.
fn town(scene: &SoundScene<'_>, mixer: &mut Mixer) {
    if scene.around.town <= 0.01 {
        return;
    }
    let awake = 0.5 - 0.5 * ((scene.hour - 3.0) / 24.0 * TAU).cos();
    let share = f64::from(scene.around.town) * (0.12 + 0.88 * awake);
    let recipe = Recipe::City;
    let inside_db = scene.around.ambience_db(-18.0);
    mixer.hold(
        ("town", 0),
        Sounding::around(recipe, recipe.level_db() + times_db(share) + inside_db),
    );
}

/// What is heard of something that runs all day, if anything is: the larger the pump in it,
/// the louder and the deeper.
fn machine(prop: Prop) -> Option<Sounding> {
    let hums = |more_db: f32, pitch: f32| {
        Sounding::here(Recipe::Compressor)
            .louder(more_db)
            .pitched(pitch)
    };
    let ticks = |more_db: f32| Sounding::here(Recipe::Clockwork).louder(more_db);
    Some(match prop {
        Prop::DrinksCooler => hums(0.0, 1.0),
        Prop::FreezerChest => hums(1.0, 0.9),
        Prop::VendingMachine => hums(0.0, 0.95),
        Prop::Refrigerator => hums(-7.0, 1.0),
        Prop::WaterCooler => hums(-9.0, 1.1),
        Prop::UtilityBox => hums(-6.0, 2.0),
        Prop::WallClock => ticks(-4.0),
        Prop::AlarmClock => ticks(-8.0),
        Prop::StreetClock => ticks(8.0),
        Prop::ArcadeMachine => Sounding::here(Recipe::Arcade),
        Prop::FishTank => Sounding::here(Recipe::Bubbles).louder(TANK_DB),
        Prop::WashingMachine => Sounding::here(Recipe::Washer),
        Prop::Fireplace => Sounding::here(Recipe::Fire).louder(HEARTH_DB),
        _ => return None,
    })
}

/// A number for a machine that stands at a place.
fn number_of(at: DVec3) -> u64 {
    at.x.to_bits() ^ at.y.to_bits().rotate_left(17) ^ at.z.to_bits()
}

/// Whether the washing machine at a place is at work at a time that everyone shares, in seconds.
fn washes(at: DVec3, seconds: f64) -> bool {
    let rng = SeededRng::new(MACHINE_SALT).fork(number_of(at));
    let from_s = rng.fork(1).next_f64() * WASHES_FOR_S;
    let turn = ((seconds + from_s) / WASHES_FOR_S).floor();
    rng.fork(2).fork(turn.max(0.0) as u64).next_f64() < WASHES_SHARE
}

/// What hums, ticks and plays in shops, homes and halls.
fn machines(scene: &SoundScene<'_>, mixer: &mut Mixer) {
    let ear = scene.ear.translation;
    let mut near: Vec<(f64, Sounding, DVec3)> = scene
        .around
        .machines
        .iter()
        .chain(&scene.around.placed)
        // A fire needs no power.
        .filter(|(prop, _)| scene.status.power_on || *prop == Prop::Fireplace)
        .filter(|(prop, at)| *prop != Prop::WashingMachine || washes(*at, scene.seconds))
        .filter_map(|(prop, at)| Some((at.distance(ear), machine(*prop)?, *at)))
        .filter(|(away_m, ..)| *away_m < MACHINES_WITHIN_M)
        .collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (_, sounding, at) in near.into_iter().take(MOST_MACHINES) {
        // The place says which it is, so that it goes on as others come nearer. No two run
        // quite alike.
        let which = number_of(at);
        let mut rng = SeededRng::new(MACHINE_SALT).fork(which);
        let pitch = match sounding.recipe {
            Recipe::Clockwork | Recipe::Fire => 1.0,
            _ => rng.range(0.96, 1.04) as f32,
        };
        mixer.hold(
            ("machine", which),
            Sounding {
                bus: AudioBus::Ambience,
                from: Some((at, Vec3::ZERO)),
                ..sounding.pitched(sounding.pitch * pitch)
            },
        );
    }
}

/// Fires, and what plays by itself.
fn near_things(scene: &SoundScene<'_>, mixer: &mut Mixer) {
    let ear = scene.ear.translation;
    let mut fires: Vec<(f64, DVec3)> = scene
        .around
        .fires
        .iter()
        .map(|fire| (fire.distance(ear), *fire))
        .filter(|(away_m, _)| *away_m < NEAR_M)
        .collect();
    fires.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (index, (_, fire)) in fires.into_iter().take(MOST_FIRES).enumerate() {
        mixer.hold(
            ("fire", index as u64),
            Sounding::at(Recipe::Fire, fire).louder(10.0),
        );
    }
    machines(scene, mixer);
    if let Some(creek) = scene.around.creek {
        let fuller_db = creek.stage as f32 * CREEK_STAGE_DB;
        mixer.hold(
            ("creek", 0),
            Sounding {
                bus: AudioBus::Ambience,
                ..Sounding::at(Recipe::Brook, creek.place).louder(fuller_db)
            },
        );
    }
    if let Some((edge, speed_m_s)) = scene.around.run_up
        && speed_m_s.abs() > SWASH_FROM_M_S
    {
        let recipe = Recipe::Swash;
        let (back_db, pitch) = if speed_m_s < 0.0 {
            (SLIDES_BACK_DB, 0.82)
        } else {
            (0.0, 1.0)
        };
        let fast = speed_m_s.abs() as f32;
        mixer.hold(
            ("swash", 0),
            Sounding {
                bus: AudioBus::Ambience,
                ..Sounding::at(recipe, edge)
                    .louder(with_speed(recipe, fast, SWASH_DB_TENFOLD) + back_db)
                    .pitched(pitch)
            },
        );
    }
    for (index, fountain) in scene.around.fountains.iter().enumerate() {
        mixer.hold(
            ("fountain", index as u64),
            Sounding {
                bus: AudioBus::Ambience,
                ..Sounding::at(Recipe::Brook, *fountain).louder(FOUNTAIN_DB)
            },
        );
    }
    for (index, whirl) in scene.around.whirls.iter().enumerate() {
        for (name, recipe, more_db) in [
            ("whirl", Recipe::Grit, WHIRL_GRIT_DB),
            ("whirls", Recipe::Gale, WHIRL_WIND_DB),
        ] {
            mixer.hold(
                (name, index as u64),
                Sounding {
                    bus: AudioBus::Ambience,
                    ..Sounding::at(recipe, *whirl).louder(more_db)
                },
            );
        }
    }
    for (index, foot) in scene.around.waterspouts.iter().enumerate() {
        for (name, recipe, pitch, more_db) in [
            ("spout", Recipe::GreatFall, 0.7, SPOUT_ROAR_DB),
            ("spouts", Recipe::Gale, 0.8, SPOUT_WIND_DB),
        ] {
            mixer.hold(
                (name, index as u64),
                Sounding {
                    bus: AudioBus::Ambience,
                    ..Sounding::at(recipe, *foot).pitched(pitch).louder(more_db)
                },
            );
        }
    }
    for (index, fixed) in scene.fixed.iter().enumerate() {
        let is_open = (fixed.hours.0..fixed.hours.1).contains(&scene.hour);
        let at = fixed.at.to_ecef();
        if scene.status.power_on && is_open && at.distance(ear) < NEAR_M {
            mixer.hold(
                ("plays", index as u64),
                Sounding {
                    bus: AudioBus::Music,
                    ..Sounding::at(fixed.recipe, at)
                },
            );
        }
    }
}

/// Single waves breaking on the beach, one after another at each place.
fn waves(scene: &SoundScene<'_>, (before_s, now_s): (f64, f64), mixer: &mut Mixer) {
    let height_m = scene.status.wave_height_m;
    if height_m < BREAKS_FROM_M {
        return;
    }
    for (index, place) in scene.around.shore.iter().enumerate() {
        if place.distance(scene.ear.translation) > TOLD_APART_M {
            continue;
        }
        let turn = (now_s / WAVE_EVERY_S).floor();
        let (at_s, mut rng) = dealt(WAVE_SALT, index as u64, turn, WAVE_EVERY_S);
        if (before_s..now_s).contains(&at_s) {
            let size = rng.range(0.6, 1.1) as f32;
            let more_db = 20.0 * (height_m * size).log10();
            mixer.once(Sounding {
                bus: AudioBus::Ambience,
                // Great waves are slow.
                pitch: (height_m * size).powf(-0.2).clamp(0.75, 1.3),
                ..Sounding::at(Recipe::Breaker, *place).louder(more_db)
            });
        }
    }
}

/// Thunder, as late as it is far. It is the thunder of the strikes that are
/// seen.
fn thunder(scene: &SoundScene<'_>, (before_s, now_s): (f64, f64), mixer: &mut Mixer) {
    let weather = &scene.status.weather;
    let most = weather.most_lightning_per_min();
    if most <= 0.0 {
        return;
    }
    let ear = Geodetic::from_ecef(scene.ear.translation);
    let here = (ear.latitude_rad, ear.longitude_rad);
    let per_min = |east_m: f64, north_m: f64| weather.lightning_at(east_m, north_m);
    for strike in strikes_where(here, HEARD_WITHIN_M, most, per_min, (before_s, now_s)) {
        let (latitude_rad, longitude_rad) = (strike.latitude_rad, strike.longitude_rad);
        let place = Geodetic::new(latitude_rad, longitude_rad, ear.height_m + 300.0).to_ecef();
        let recipe = if place.distance(scene.ear.translation) < CRACKS_WITHIN_M {
            Recipe::ThunderNear
        } else {
            Recipe::ThunderFar
        };
        mixer.once(Sounding {
            bus: AudioBus::Ambience,
            ..Sounding::at(recipe, place)
        });
    }
}

/// Small birds in the trees: most of them early in the day.
fn birds(scene: &SoundScene<'_>, (before_s, now_s): (f64, f64), mixer: &mut Mixer) {
    if scene.sun_rad < -0.1 || scene.status.weather.rain_mm_h > 1.0 {
        return;
    }
    let chance = if scene.sun_rad < 0.35 { 0.35 } else { 0.1 };
    let turn = (now_s / SINGS_EVERY_S).floor();
    for tree in &scene.around.trees {
        // Which tree it is follows from where it stands.
        let which = tree.x.to_bits() ^ tree.y.to_bits().rotate_left(17);
        let (at_s, mut rng) = dealt(BIRD_SALT, which, turn, SINGS_EVERY_S);
        if (before_s..now_s).contains(&at_s) && rng.next_f64() < chance {
            let up = tree.normalize_or(DVec3::Y) * 5.0;
            mixer.once(
                Sounding::at(Recipe::Songbird, *tree + up).pitched(rng.range(0.85, 1.2) as f32),
            );
        }
    }
}
