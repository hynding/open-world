//! What is heard of an evening out and of the morning after: glasses, laughter and feet in a bar
//! that is open, the cooler of a truck whose goods stand beside it, and a quarter that loses its
//! power or has it back.

use super::mixer::{Mixer, Sounding};
use super::scene::{Shut, SoundScene};
use super::talk::voice_of;
use ow_geo::{Geodetic, Quarter};
use ow_math::{DVec3, SeededRng};
use ow_port_audio::AudioBus;
use ow_props::Prop;
use ow_session::{Appearance, NetId, PrimitiveShape, StandIn};
use ow_sound::Recipe;
use ow_vehicles::CarKind;

/// How far off a bar is heard, and how far from its jukebox its guests are, in metres.
const BAR_WITHIN_M: f64 = 45.0;
const GUESTS_WITHIN_M: f64 = 9.0;
/// How many guests there are while the glasses are as loud as they were made, and how many
/// dance while their feet are.
const GLASSES_FOR: f32 = 6.0;
const FEET_FOR: f32 = 4.0;
/// How often guests may laugh, in seconds, how likely each of them makes it, and how likely it
/// is at most.
const LAUGHS_EVERY_S: f64 = 8.0;
const LAUGHS_EACH: f64 = 0.09;
const LAUGHS_MOST: f64 = 0.65;
const LAUGH_SALT: u64 = 0x6c61_7567;
/// How far off the cooler of a truck is heard, and how far its boxes stand from its middle at
/// most, in metres.
const TRUCK_WITHIN_M: f64 = 60.0;
const BOXES_WITHIN_M: f64 = 7.0;
/// How loud a quarter that goes dark or comes back is, in decibels: in a house, among its
/// things, and in the street.
const DARK_DB: (f32, f32) = (56.0, 49.0);

/// What is remembered of it from frame to frame.
#[derive(Default)]
pub(super) struct Evenings {
    /// Whether there was power, and in which quarter.
    power: Option<(Quarter, bool)>,
}

/// How much louder so many are than as many as a sound was made for, in decibels.
fn many_db(many: usize, made_for: f32) -> f32 {
    (10.0 * (many.max(1) as f32 / made_for).log10()).clamp(-8.0, 4.0)
}

/// Where a model stands that the server has put there, in Earth-centred metres.
fn props(scene: &SoundScene<'_>, wanted: Prop) -> impl Iterator<Item = (NetId, DVec3)> {
    let all = scene.snapshot.entities.iter();
    all.filter(move |entity| {
        matches!(
            entity.appearance,
            Appearance::Primitive { shape: PrimitiveShape::Prop(prop), .. } if prop == wanted
        )
    })
    .map(|entity| (entity.id, entity.transform.translation))
}

fn indoors(recipe: Recipe, at: DVec3) -> Sounding {
    Sounding {
        bus: AudioBus::Ambience,
        ..Sounding::at(recipe, at)
    }
}

impl Evenings {
    /// Sounds all of it.
    pub(super) fn sound(&mut self, scene: &SoundScene<'_>, mixer: &mut Mixer) {
        bars(scene, mixer);
        trucks(scene, mixer);
        self.power(scene, mixer);
    }

    /// Everything winds down when the power goes, and up again when it is back. Whoever walks
    /// from a dark quarter into a lit one hears neither.
    fn power(&mut self, scene: &SoundScene<'_>, mixer: &mut Mixer) {
        let quarter = Quarter::at(Geodetic::from_ecef(scene.ear.translation));
        let is_on = scene.status.power_on;
        let was = self.power.replace((quarter, is_on));
        if was != Some((quarter, !is_on)) {
            return;
        }
        let recipe = if is_on {
            Recipe::WindsUp
        } else {
            Recipe::WindsDown
        };
        let (in_house_db, in_street_db) = DARK_DB;
        let level_db = if scene.around.shut == Shut::House {
            in_house_db
        } else {
            in_street_db
        };
        mixer.once(Sounding::around(recipe, level_db));
    }
}

/// The guests of bars. A bar stands its jukebox there while it is open.
fn bars(scene: &SoundScene<'_>, mixer: &mut Mixer) {
    let ear = scene.ear.translation;
    let bars = props(scene, Prop::Jukebox).map(|(_, at)| at);
    let nearest = bars
        .map(|at| (at.distance(ear), at))
        .filter(|(away_m, _)| *away_m < BAR_WITHIN_M)
        .min_by(|a, b| a.0.total_cmp(&b.0));
    let Some((_, bar)) = nearest else {
        return;
    };
    let (mut guests, mut dancers) = (Vec::new(), Vec::new());
    for entity in &scene.snapshot.entities {
        let Appearance::Figure { kind, .. } = entity.appearance else {
            continue;
        };
        let at = entity.transform.translation;
        if entity.id == scene.own || at.distance(bar) > GUESTS_WITHIN_M {
            continue;
        }
        match kind {
            StandIn::Dancing => dancers.push((entity.id, at)),
            StandIn::Person | StandIn::Sitting => guests.push((entity.id, at)),
            _ => {}
        }
    }
    if let Some(feet) = middle_of(&dancers) {
        let many_db = many_db(dancers.len(), FEET_FOR);
        mixer.hold(
            ("dancers", 0),
            indoors(Recipe::DanceFeet, feet).louder(many_db),
        );
    }
    guests.extend(dancers);
    let Some(middle) = middle_of(&guests) else {
        return;
    };
    let many_db = many_db(guests.len(), GLASSES_FOR);
    mixer.hold(
        ("glasses", 0),
        indoors(Recipe::BarGlasses, middle).louder(many_db),
    );
    // Everybody near by hears the same one laugh.
    let turn = (scene.seconds / LAUGHS_EVERY_S).floor().max(0.0);
    let mut rng = SeededRng::new(LAUGH_SALT).fork(turn as u64);
    let at_s = (turn + rng.range(0.0, 0.9)) * LAUGHS_EVERY_S;
    let is_now = (scene.seconds - scene.elapsed_s..scene.seconds).contains(&at_s);
    let chance = (LAUGHS_EACH * guests.len() as f64).min(LAUGHS_MOST);
    guests.sort_by_key(|(id, _)| *id);
    let who = (rng.next_f64() * guests.len() as f64) as usize;
    if is_now
        && rng.chance(chance)
        && let Some((id, at)) = guests.get(who)
    {
        mixer.once(Sounding::at(Recipe::Laughs, *at).pitched(voice_of(*id)));
    }
}

/// The middle of some places, if there are any.
fn middle_of(places: &[(NetId, DVec3)]) -> Option<DVec3> {
    let (_, first) = *places.first()?;
    // From the first of them, so that nothing is lost in the size of the Earth.
    let sum = (places.iter()).fold(DVec3::ZERO, |sum, (_, at)| sum + (*at - first));
    Some(first + sum / places.len() as f64)
}

/// The coolers of trucks that goods are carried into a shop from.
fn trucks(scene: &SoundScene<'_>, mixer: &mut Mixer) {
    let ear = scene.ear.translation;
    let boxes: Vec<DVec3> = props(scene, Prop::Carton)
        .map(|(_, at)| at)
        .filter(|at| at.distance(ear) < TRUCK_WITHIN_M)
        .collect();
    if boxes.is_empty() {
        return;
    }
    for entity in &scene.snapshot.entities {
        let Appearance::Figure {
            kind: StandIn::Car,
            size,
            ..
        } = entity.appearance
        else {
            continue;
        };
        let at = entity.transform.translation;
        let is_unloaded = || boxes.iter().any(|it| it.distance(at) < BOXES_WITHIN_M);
        if CarKind::of_size(size) == CarKind::BoxTruck && is_unloaded() {
            mixer.hold(
                ("cooler", entity.id.0),
                Sounding::at(Recipe::TruckCooler, at),
            );
        }
    }
}
