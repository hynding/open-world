//! What stands at docks, beaches and squares and where houses are built, and is heard by itself:
//! fountains, carts, masts, bells, saws. The same of what stands in yards and on roofs: fans,
//! pumps, vanes, hens, a grill somebody cooks on.

use super::mixer::{Mixer, Sounding};
use super::scene::{HouseWork, SoundScene};
use crate::garland_mesh::color_of;
use ow_agents::Festival;
use ow_built::HouseStage;
use ow_math::{DVec3, SeededRng, Vec3};
use ow_port_audio::AudioBus;
use ow_props::Prop;
use ow_session::{Appearance, StandIn};
use ow_sound::Recipe;

/// The most things of one kind that are heard at once.
const MOST_THINGS: usize = 4;
const MOST_MASTS: usize = 3;
const MOST_FLOATS: usize = 2;
const MOST_STALLS: usize = 2;
const MOST_WORKS: usize = 2;
/// How far off each of them is heard, in metres.
const THINGS_WITHIN_M: f64 = 50.0;
const MASTS_WITHIN_M: f64 = 70.0;
const FLOATS_WITHIN_M: f64 = 25.0;
const STALLS_WITHIN_M: f64 = 25.0;
/// The wind that what it moves was made for, in metres per second, how much louder that is in
/// ten times as much, in decibels, and the least wind that moves anything.
const WIND_M_S: f64 = 6.0;
const WIND_DB_TENFOLD: f32 = 28.0;
const WIND_FROM_M_S: f64 = 1.5;
/// How much louder than that at most, in decibels.
const WIND_MOST_DB: f32 = 9.0;
/// Houses are cooled when it is warmer outside than this, in degrees Celsius.
const COOLS_ABOVE_C: f64 = 23.0;
/// How far off what lies on a grill is heard, in metres, how many are, and how much louder it is
/// than at a cart, in decibels.
const GRILLS_WITHIN_M: f64 = 25.0;
const MOST_GRILLS: usize = 2;
const GRILL_DB: f32 = 1.0;
/// The hours that food is sold from carts in.
const CARTS_H: (f64, f64) = (9.0, 20.5);
/// How often the wind may ring a small bell, in seconds, and how likely it is to for each metre
/// per second.
const RINGS_EVERY_S: f64 = 7.0;
const RINGS_EACH_M_S: f64 = 0.1;
const BELL_SALT: u64 = 0x6272_6173;
/// How much louder docks are for each metre of the waves outside, in decibels, and how much at
/// most.
const SWELL_DB_A_METRE: f32 = 4.0;
const SWELL_MOST_DB: f32 = 8.0;
/// Somebody this near a place to work at, level with it, is at work there, in metres, and how
/// much higher or lower they may be.
const AT_POST_M: f64 = 1.6;
const POST_UP_M: f64 = 3.0;
/// How long those who build a house go on with one thing, in seconds, and the share of the time
/// they are at it.
const WORKS_FOR_S: f64 = 25.0;
const WORKS_SHARE: f64 = 0.8;
const WORKS_SALT: u64 = 0x6275_696c;

/// What a thing outdoors does that is heard.
#[derive(Debug, Clone, Copy)]
enum Does {
    /// It runs by itself, on power.
    Runs,
    /// Somebody cooks at it while it is open.
    Cooks,
    /// The wind moves it.
    Sways,
    /// The wind rings it now and then.
    Rings,
    /// It cools a house when it is warm outside, on power.
    Cools,
    /// It makes power while there is none.
    StandsIn,
    /// Animals live in it, and are about by day.
    Houses,
}

/// What is heard of a thing outdoors, if anything is, and when.
fn heard_of(prop: Prop) -> Option<(Does, Sounding)> {
    let of = |recipe: Recipe, more_db: f32, pitch: f32| {
        Sounding::here(recipe).louder(more_db).pitched(pitch)
    };
    Some(match prop {
        Prop::DolphinFountain => (Does::Runs, of(Recipe::Jets, 0.0, 1.0)),
        Prop::GroundJets => (Does::Runs, of(Recipe::Jets, 1.0, 1.12)),
        Prop::BallFountain => (Does::Runs, of(Recipe::Brook, 6.0, 1.2)),
        Prop::WallFountain => (Does::Runs, of(Recipe::Jets, -2.0, 0.9)),
        Prop::MemorialWall => (Does::Runs, of(Recipe::Jets, -5.0, 0.82)),
        Prop::StoneFountain => (Does::Runs, of(Recipe::Brook, 5.0, 1.0)),
        Prop::MistArch => (Does::Runs, of(Recipe::HullWash, -16.0, 2.0)),
        Prop::BaitTank => (Does::Runs, of(Recipe::Bubbles, -12.0, 1.1)),
        Prop::FuelDockPump => (Does::Runs, of(Recipe::Compressor, 0.0, 1.3)),
        Prop::TacoStand => (Does::Cooks, of(Recipe::Sizzle, 0.0, 1.0)),
        Prop::CornCart => (Does::Cooks, of(Recipe::Sizzle, -3.0, 0.9)),
        Prop::PretzelCart => (Does::Cooks, of(Recipe::Steam, -14.0, 1.0)),
        Prop::CoffeeCart => (Does::Cooks, of(Recipe::Steam, -10.0, 1.2)),
        Prop::SignalMast => (Does::Sways, of(Recipe::Halyards, 0.0, 0.9)),
        Prop::SailingDinghy => (Does::Sways, of(Recipe::Halyards, -5.0, 1.25)),
        Prop::BannerPost => (Does::Sways, of(Recipe::Flutter, -24.0, 0.7)),
        Prop::WarningFlags => (Does::Sways, of(Recipe::Flutter, -20.0, 0.9)),
        Prop::WindSpinner => (Does::Sways, of(Recipe::Flutter, -24.0, 1.3)),
        Prop::BounceCastle => (Does::Runs, of(Recipe::Blower, 2.0, 1.0)),
        Prop::RoofFanBox => (Does::Runs, of(Recipe::Blower, -4.0, 0.75)),
        Prop::SpunSugarCart => (Does::Cooks, of(Recipe::Blower, -10.0, 1.5)),
        Prop::BarrelSmoker => (Does::Cooks, of(Recipe::Sizzle, -6.0, 0.8)),
        Prop::CoolingUnit => (Does::Cools, of(Recipe::Blower, -8.0, 0.8)),
        Prop::WindowCooler => (Does::Cools, of(Recipe::Compressor, 4.0, 1.2)),
        Prop::PoolPump => (Does::Runs, of(Recipe::Compressor, 8.0, 1.5)),
        Prop::GroundTransformer => (Does::Runs, of(Recipe::Hum, 2.0, 1.0)),
        Prop::NeonOpenSign => (Does::Runs, of(Recipe::Hum, -2.0, 2.0)),
        Prop::StandbyGenerator => (Does::StandsIn, of(Recipe::Generator, 0.0, 1.0)),
        Prop::SubstationTransformer => (Does::Runs, of(Recipe::Hum, 14.0, 1.0)),
        Prop::SwitchCabinets => (Does::Runs, of(Recipe::Hum, 5.0, 1.0)),
        Prop::PumpHouse => (Does::Runs, of(Recipe::WaterPumps, 0.0, 1.0)),
        Prop::KoiPond => (Does::Runs, of(Recipe::Brook, -2.0, 1.25)),
        Prop::BubblingCauldron => (Does::Runs, of(Recipe::Bubbles, -12.0, 0.8)),
        Prop::RaisedHenHouse => (Does::Houses, of(Recipe::Clucks, 0.0, 1.0)),
        Prop::FarmWindmill => (Does::Sways, of(Recipe::VaneSqueak, 6.0, 0.6)),
        Prop::WeatherVane => (Does::Sways, of(Recipe::VaneSqueak, -4.0, 1.2)),
        Prop::RoofVent => (Does::Sways, of(Recipe::VaneSqueak, -10.0, 1.5)),
        Prop::HangingShopSign => (Does::Sways, of(Recipe::VaneSqueak, -12.0, 0.8)),
        Prop::FlagBunting => (Does::Sways, of(Recipe::Paper, 2.0, 1.15)),
        Prop::PaperLanternString => (Does::Sways, of(Recipe::Paper, 0.0, 1.0)),
        Prop::WallFlag => (Does::Sways, of(Recipe::Flutter, -24.0, 1.0)),
        Prop::StripedAwning => (Does::Sways, of(Recipe::Flutter, -26.0, 0.6)),
        Prop::HarborBell => (Does::Rings, of(Recipe::ShipBell, 0.0, 1.0)),
        _ => return None,
    })
}

/// Whether something that stands outdoors is heard by itself.
pub(crate) fn is_heard(prop: Prop) -> bool {
    heard_of(prop).is_some()
}

/// The nearest `most` of some places within so many metres of the ear, with how far each is.
fn nearest<T: Copy>(
    ear: DVec3,
    within_m: f64,
    most: usize,
    all: impl Iterator<Item = (T, DVec3)>,
) -> Vec<(T, DVec3)> {
    let mut near: Vec<(f64, T, DVec3)> = all
        .map(|(what, at)| (at.distance(ear), what, at))
        .filter(|(away_m, ..)| *away_m < within_m)
        .collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    near.truncate(most);
    near.into_iter().map(|(_, what, at)| (what, at)).collect()
}

/// A number for what stands at a place. What goes up and down with the tide keeps its own.
fn number_of(at: DVec3) -> u64 {
    let up = at.normalize_or(DVec3::Y);
    let way = |part: f64| (part * 1e7).round() as i64 as u64;
    way(up.x) ^ way(up.y).rotate_left(21) ^ way(up.z).rotate_left(42)
}

/// How much louder what the wind moves is than it was made, in decibels, if it moves it.
fn by_wind_db(wind_m_s: f64) -> Option<f32> {
    let more_db = WIND_DB_TENFOLD * (wind_m_s.max(0.1) / WIND_M_S).log10() as f32;
    (wind_m_s > WIND_FROM_M_S).then(|| more_db.min(WIND_MOST_DB))
}

fn standing(sounding: Sounding, at: DVec3) -> Sounding {
    Sounding {
        bus: AudioBus::Ambience,
        from: Some((at, Vec3::ZERO)),
        ..sounding
    }
}

/// Sounds all of it.
pub(super) fn sound(scene: &SoundScene<'_>, mixer: &mut Mixer) {
    things(scene, mixer);
    docks(scene, mixer);
    stalls(scene, mixer);
    grills(scene, mixer);
    works(scene, mixer);
}

/// Fountains, carts, flags and bells.
fn things(scene: &SoundScene<'_>, mixer: &mut Mixer) {
    let around = scene.around;
    let wind_db = by_wind_db(scene.status.weather.wind_speed_m_s());
    let is_warm = scene.status.weather.temperature_c > COOLS_ABOVE_C;
    let is_open = (CARTS_H.0..CARTS_H.1).contains(&scene.hour);
    let all = (around.things.iter())
        .chain(&around.harbor.things)
        .chain(&around.placed)
        .filter_map(|(prop, at)| Some((heard_of(*prop)?, *at)))
        .filter_map(|((does, sounding), at)| {
            let more_db = match does {
                Does::Runs => scene.status.power_on.then_some(0.0),
                Does::Cools => (scene.status.power_on && is_warm).then_some(0.0),
                Does::StandsIn => (!scene.status.power_on).then_some(0.0),
                Does::Houses => (scene.sun_rad > 0.0).then_some(0.0),
                Does::Cooks => is_open.then_some(0.0),
                Does::Sways | Does::Rings => wind_db,
            };
            Some(((does, sounding, more_db?), at))
        });
    let ear = scene.ear.translation;
    for ((does, sounding, more_db), at) in nearest(ear, THINGS_WITHIN_M, MOST_THINGS, all) {
        let which = number_of(at);
        let sounding = standing(sounding.louder(more_db), at);
        if matches!(does, Does::Rings) {
            if rings(scene, which) {
                mixer.once(sounding);
            }
            continue;
        }
        mixer.hold(("outdoors", which), sounding);
    }
}

/// Whether the wind rings a bell in this frame: everybody near by hears the same stroke.
fn rings(scene: &SoundScene<'_>, which: u64) -> bool {
    let turn = (scene.seconds / RINGS_EVERY_S).floor().max(0.0);
    let mut rng = SeededRng::new(BELL_SALT).fork(which).fork(turn as u64);
    let at_s = (turn + rng.range(0.0, 0.95)) * RINGS_EVERY_S;
    let chance = RINGS_EACH_M_S * scene.status.weather.wind_speed_m_s();
    (scene.seconds - scene.elapsed_s..scene.seconds).contains(&at_s) && rng.next_f64() < chance
}

/// Floating docks, and the lines on the masts of what is moored there.
fn docks(scene: &SoundScene<'_>, mixer: &mut Mixer) {
    let (harbor, ear) = (&scene.around.harbor, scene.ear.translation);
    let swell_db = (SWELL_DB_A_METRE * scene.status.wave_height_m).min(SWELL_MOST_DB);
    let floats = harbor.floats.iter().map(|at| ((), *at));
    for ((), at) in nearest(ear, FLOATS_WITHIN_M, MOST_FLOATS, floats) {
        let which = number_of(at);
        let pitch = 0.9 + 0.2 * (which % 11) as f32 / 10.0;
        let dock = Sounding::here(Recipe::Dock).louder(swell_db).pitched(pitch);
        mixer.hold(("dock", which), standing(dock, at));
    }
    let Some(wind_db) = by_wind_db(scene.status.weather.wind_speed_m_s()) else {
        return;
    };
    let masts = harbor.masts.iter().map(|at| ((), *at));
    for ((), at) in nearest(ear, MASTS_WITHIN_M, MOST_MASTS, masts) {
        let which = number_of(at);
        // No two masts are as long.
        let pitch = 0.8 + 0.4 * (which % 13) as f32 / 12.0;
        let lines = Sounding::here(Recipe::Halyards)
            .louder(wind_db)
            .pitched(pitch);
        mixer.hold(("mast", which), standing(lines, at));
    }
}

/// What is fried and steamed at the stalls of a festival.
fn stalls(scene: &SoundScene<'_>, mixer: &mut Mixer) {
    let stalls = scene.snapshot.entities.iter().filter_map(|entity| {
        let Appearance::Figure {
            kind: StandIn::Stall,
            color,
            ..
        } = entity.appearance
        else {
            return None;
        };
        // Those that sell its food have the colour of the festival.
        let festival = Festival::ALL
            .into_iter()
            .find(|festival| color_of(*festival) == color)?;
        Some(((festival, entity.id.0), entity.transform.translation))
    });
    let ear = scene.ear.translation;
    for ((festival, id), at) in nearest(ear, STALLS_WITHIN_M, MOST_STALLS, stalls) {
        let cooks = match festival {
            Festival::Lanterns | Festival::Seaside => Sounding::here(Recipe::Sizzle),
            // Dumplings and cider are kept hot.
            Festival::Blossom | Festival::Harvest => {
                Sounding::here(Recipe::Steam).louder(-10.0).pitched(0.9)
            }
        };
        let up = at.normalize_or(DVec3::Y);
        mixer.hold(("stall", id), standing(cooks, at + up));
    }
}

/// What is cooked in gardens.
fn grills(scene: &SoundScene<'_>, mixer: &mut Mixer) {
    let grills = scene.around.grills.iter().map(|at| ((), *at));
    for ((), at) in nearest(scene.ear.translation, GRILLS_WITHIN_M, MOST_GRILLS, grills) {
        let fries = Sounding::here(Recipe::Sizzle).louder(GRILL_DB);
        mixer.hold(("grill", number_of(at)), standing(fries, at));
    }
}

/// What those who take a house down or build it do, as it goes with it.
fn work_at(stage: HouseStage) -> Option<Recipe> {
    match stage {
        HouseStage::Standing => None,
        HouseStage::ComingDown => Some(Recipe::TearingDown),
        // The floor is being poured.
        HouseStage::Cleared => Some(Recipe::CementMixer),
        HouseStage::Floored | HouseStage::Framed => Some(Recipe::Framing),
        HouseStage::Finishing => Some(Recipe::FittingOut),
    }
}

/// Whether anybody is at work on a house.
fn has_crew(scene: &SoundScene<'_>, work: &HouseWork) -> bool {
    scene.snapshot.entities.iter().any(|entity| {
        let is_somebody = matches!(
            entity.appearance,
            Appearance::Figure {
                kind: StandIn::Person | StandIn::Striking,
                ..
            }
        );
        let at = entity.transform.translation;
        is_somebody
            && entity.id != scene.own
            && work.posts.iter().any(|post| {
                let (off, up) = (at - *post, post.normalize_or(DVec3::Y));
                let over_m = off.dot(up);
                over_m.abs() < POST_UP_M && (off - up * over_m).length() < AT_POST_M
            })
    })
}

/// Saws, hammers and a mixer where houses are taken down and built, while somebody is there.
fn works(scene: &SoundScene<'_>, mixer: &mut Mixer) {
    let works = scene.around.works.iter();
    let places = works.filter_map(|work| Some((work, *work.posts.first()?)));
    let ear = scene.ear.translation;
    for (work, at) in nearest(ear, f64::INFINITY, MOST_WORKS, places) {
        let which = number_of(at);
        let turn = (scene.seconds / WORKS_FOR_S).floor().max(0.0) as u64;
        let mut rng = SeededRng::new(WORKS_SALT).fork(which).fork(turn);
        let Some(recipe) = work_at(work.stage).filter(|_| rng.chance(WORKS_SHARE)) else {
            continue;
        };
        if has_crew(scene, work) {
            mixer.hold(("house", which), Sounding::at(recipe, at));
        }
    }
}
