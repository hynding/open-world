//! What is heard of what cars carry: ladders, tools and bicycles that knock at each joint in
//! the street, and straps that hum in the wind.

use super::mixer::{Mixer, Sounding};
use super::scene::SoundScene;
use crate::car_loads::load_of;
use ow_math::{DVec3, Vec3};
use ow_props::Prop;
use ow_session::{NetId, PlayerActivity};
use ow_sound::Recipe;

/// How far off a load is heard, in metres.
const WITHIN_M: f64 = 60.0;
/// What goes slower than this does not knock, and no strap hums in less wind than this, in
/// metres per second.
const KNOCKS_FROM_M_S: f32 = 2.5;
const HUMS_FROM_M_S: f32 = 9.0;
/// The speeds both were made to sound at, in metres per second, and how much louder each is at
/// ten times that, in decibels.
const KNOCKS_AT: (f32, f32) = (9.0, 18.0);
const HUMS_AT: (f32, f32) = (18.0, 45.0);
/// How much faster and higher the knocks and the hum come with speed.
const KNOCKS_FASTER: f32 = 0.25;
const HUMS_HIGHER: f32 = 0.5;
/// How much is left of it for whoever sits under it, in decibels.
const UNDER_ROOF_DB: f32 = -9.0;

/// Something that carries a load: which, where, and how fast it goes.
pub(super) type Carrier = (NetId, DVec3, Vec3);

/// Whether a load is hard and has something to knock against.
fn knocks(load: Prop) -> bool {
    use Prop as P;
    matches!(
        load,
        P::BicyclesOnARoof
            | P::BicyclesBehindACar
            | P::TrayBehindACar
            | P::MowerAndGardenTools
            | P::ToolChestAndCones
            | P::LumberInABed
            | P::MovingHouseInABed
            | P::DirtBikeInABed
            | P::FruitInABed
            | P::LaddersOnARack
            | P::PipesOnARack
            | P::LampsAndASpareWheel
    )
}

/// Whether straps hold it where the wind gets at them.
fn is_strapped(load: Prop) -> bool {
    use Prop as P;
    matches!(
        load,
        P::SurfboardsOnARack
            | P::LongboardOnARoof
            | P::MattressOnARoof
            | P::KayakOnARoof
            | P::CanoeOnARoof
            | P::BasketOfLuggage
            | P::CarpetsOnARoof
            | P::LaddersOnARack
            | P::PipesOnARack
            | P::HayInABed
            | P::MovingHouseInABed
    )
}

/// What is heard of a load at a speed in metres per second.
fn heard(load: Prop, speed_m_s: f32) -> impl Iterator<Item = (&'static str, Sounding)> {
    let of = |recipe: Recipe, (made_at, tenfold_db): (f32, f32), faster: f32| {
        let share = speed_m_s.max(0.1) / made_at;
        Sounding::here(recipe)
            .louder(tenfold_db * share.log10())
            .pitched(share.powf(faster).clamp(0.6, 1.6))
    };
    let rattles = knocks(load) && speed_m_s > KNOCKS_FROM_M_S;
    let hums = is_strapped(load) && speed_m_s > HUMS_FROM_M_S;
    let rattles = rattles.then(|| of(Recipe::LoadRattles, KNOCKS_AT, KNOCKS_FASTER));
    let hums = hums.then(|| of(Recipe::StrapsHum, HUMS_AT, HUMS_HIGHER));
    let rattles = rattles.map(|sounding| ("rattles", sounding));
    let hums = hums.map(|sounding| ("straps", sounding));
    [rattles, hums].into_iter().flatten()
}

/// Sounds the loads of all that go by, and of the car the player drives.
pub(super) fn sound(scene: &SoundScene<'_>, carriers: &[Carrier], mixer: &mut Mixer) {
    let load = |id: NetId| {
        let entity = scene.snapshot.entities.iter().find(|it| it.id == id)?;
        Some(load_of(id, &entity.appearance)?.prop)
    };
    for (id, at, velocity) in carriers {
        if at.distance(scene.ear.translation) > WITHIN_M {
            continue;
        }
        let Some(load) = load(*id) else {
            continue;
        };
        for (what, sounding) in heard(load, velocity.length()) {
            let from = Some((*at, *velocity));
            mixer.hold((what, id.0), Sounding { from, ..sounding });
        }
    }
    if scene.status.activity == PlayerActivity::Driving
        && scene.film.is_none()
        && let Some(load) = load(scene.own)
    {
        for (what, sounding) in heard(load, scene.status.speed_m_s.abs()) {
            mixer.hold((what, scene.own.0), sounding.louder(UNDER_ROOF_DB));
        }
    }
}
