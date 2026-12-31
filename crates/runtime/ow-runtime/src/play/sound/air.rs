//! The air, the sea, the town, fire and the ground: what is all around.

use super::mixer::{Mixer, Sounding};
use super::own::with_speed;
use super::scene::{Shut, SoundScene, Underfoot};
use crate::airliners::AirSort;
use crate::fireworks::Display;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, SeededRng};
use ow_port_audio::AudioBus;
use ow_session::PlayerActivity;
use ow_sound::Recipe;
use ow_weather::strikes_where;
use std::f64::consts::TAU;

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
/// The ground's speed in an earthquake that the rumble was made for, in
/// metres per second.
const QUAKE_M_S: f32 = 0.3;
/// How much louder than that a harder one is at most, in decibels: what falls
/// down in it is to be heard.
const QUAKE_LOUDER_DB: f32 = 8.0;
/// How far the sparks fly of a firework that its sound was made for, in metres.
const FIREWORK_M: f32 = 62.0;
/// The most fires that are heard one by one.
const MOST_FIRES: usize = 4;
/// How much louder a creek is with each stage its water rises by, in decibels.
const CREEK_STAGE_DB: f32 = 5.0;
/// How much louder a fountain is than a creek at its lowest, in decibels.
const FOUNTAIN_DB: f32 = 9.0;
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
    pub(super) fn sound(&mut self, scene: &SoundScene<'_>, mixer: &mut Mixer) {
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
            town(scene, mixer);
            airliners(scene, mixer);
        }
        near_things(scene, mixer);
        for crab in scene.crabs_off {
            mixer.once(Sounding::at(Recipe::Scuttle, *crab));
        }
        for flock in scene.flocks_up {
            mixer.once(Sounding::at(Recipe::WingClaps, *flock));
        }
        if let Some(before_s) = before_s.filter(|before_s| *before_s <= scene.seconds) {
            let since = (before_s, scene.seconds);
            waves(scene, since, mixer);
            thunder(scene, since, mixer);
            birds(scene, since, mixer);
        }
        self.fireworks(scene, before_s, mixer);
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
    fn fireworks(&mut self, scene: &SoundScene<'_>, before_s: Option<f64>, mixer: &mut Mixer) {
        self.display.note(scene.status.has_fireworks, scene.seconds);
        let (Some(from), Some(before_s)) = (scene.fireworks_from, before_s) else {
            return;
        };
        let frame = LocalFrame::at(from);
        for shell in self.display.bursts(before_s, scene.seconds) {
            let place = frame.to_world(shell.at.as_dvec3());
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
    let inside_db = if shut == Shut::Out { 0.0 } else { -16.0 };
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
            let roof_db = if shut == Shut::Vehicle { 0.0 } else { -14.0 };
            around("roof", Recipe::RainOnRoof, more_db + roof_db);
        }
        // Along the kerb of every street it runs to the drains.
        let in_street = shut == Shut::Out && scene.around.underfoot == Underfoot::Paving;
        if in_street && weather.rain_mm_h > KERBS_RUN_FROM_MM_H {
            let fuller_db = 0.5 * times_db(weather.rain_mm_h / RAIN_MM_H);
            around("kerbs", Recipe::Brook, KERBS_DB + fuller_db);
        }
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
            let shut_db = if shut == Shut::Out {
                0.0
            } else {
                AT_WINDOWS_DB
            };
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

/// How fast the engines of an airship turn, of those of a light aeroplane.
const SHIP_PITCH: f32 = 0.62;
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
}

/// The town as a whole: more by day than by night.
fn town(scene: &SoundScene<'_>, mixer: &mut Mixer) {
    if scene.around.town <= 0.01 {
        return;
    }
    let awake = 0.5 - 0.5 * ((scene.hour - 3.0) / 24.0 * TAU).cos();
    let share = f64::from(scene.around.town) * (0.12 + 0.88 * awake);
    let recipe = Recipe::City;
    let inside_db = if scene.around.shut == Shut::Out {
        0.0
    } else {
        -18.0
    };
    mixer.hold(
        ("town", 0),
        Sounding::around(recipe, recipe.level_db() + times_db(share) + inside_db),
    );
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
