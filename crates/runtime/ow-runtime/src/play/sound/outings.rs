//! What people go out to: playgrounds, trees to sit in, festivals, and the shops that are being
//! fitted out beside them.

use super::mixer::{Mixer, Sounding};
use super::own::with_speed;
use super::scene::{Shut, SoundScene};
use crate::garland_mesh::festival_of;
use ow_agents::Festival;
use ow_games::SEESAW_MOST_RAD;
use ow_math::{DVec3, SeededRng, Vec3};
use ow_port_audio::AudioBus;
use ow_props::Prop;
use ow_session::{Appearance, NetId, PlayerActivity, PrimitiveShape, ReplicatedEntity, StandIn};
use ow_sound::Recipe;
use std::collections::BTreeMap;

/// How far off a swing and a seesaw are heard, in metres.
const PLAY_WITHIN_M: f64 = 60.0;
/// A swing has turned once it has come back by this much from where it was farthest out, in
/// radians, and is quiet when that was less than the first of these. It is as loud as it was
/// made when it goes out as far as the second.
const TURNED_RAD: f32 = 0.03;
const CREAKS_RAD: (f32, f32) = (0.16, 0.7);
/// How much quieter a swing creaks that only just does, in decibels.
const HARDLY_DB: f32 = -10.0;
/// An end of a seesaw that has been up by this share of how far it goes is heard to come down
/// when it has gone the other way by the second of these.
/// How far a diving board is bent when it is heard, in radians.
const BOARD_SOUNDS_RAD: f32 = 0.16;
const SEESAW_SHARES: (f32, f32) = (0.7, 0.95);
/// Somebody who goes down a slide slower than this is not heard, in metres per second, and how
/// much louder they are for ten times the speed, in decibels.
const CHUTE_FROM_M_S: f32 = 0.3;
const CHUTE_DB_TENFOLD: f32 = 24.0;
/// How far off somebody in a tree is heard, in metres, and how far from its crown they may be.
const BOUGHS_WITHIN_M: f64 = 30.0;
const IN_TREE_M: f64 = 7.0;
/// How often somebody asleep breathes in, in seconds, how long they lie before they snore, and
/// how far off they are heard, in metres.
const SNORES_EVERY_S: f64 = 4.4;
const SNORES_AFTER_S: f64 = 3.0;
const SNORES_WITHIN_M: f64 = 10.0;
/// One of so many of them snores.
const SNORES_ONE_IN: u64 = 3;
/// Somebody whose head is less than this over their feet lies, as a share of their height.
const LIES_BELOW: f64 = 0.3;
/// How far off garlands rustle, in metres, how many of them are heard one by one, and the
/// wind they were made for, in metres per second.
const PAPER_WITHIN_M: f64 = 25.0;
const MOST_GARLANDS: usize = 2;
const PAPER_M_S: f64 = 4.0;
/// How far off the music of a festival is heard, in metres, how much nearer another gate has to
/// be for it to come from there, and how high over a gate its loudspeaker is.
const TUNE_WITHIN_M: f64 = 160.0;
const NEARER_M: f64 = 6.0;
const SPEAKER_UP_M: f64 = 4.2;
/// The hours that shops are fitted out in, and how long those who do so work at one thing, in
/// seconds, and the share of the time they are at it.
const WORKS_H: (f64, f64) = (8.0, 17.0);
const WORKS_FOR_S: f64 = 25.0;
const WORKS_SHARE: f64 = 0.7;
const WORKS_SALT: u64 = 0x6669_7474;

/// A swing or a seesaw, as it was last seen.
#[derive(Debug, Clone, Copy)]
struct Leaning {
    /// How far it leaned when it was farthest out since it turned, in radians, and which way it
    /// goes: 1 or -1.
    farthest_rad: f32,
    way: f32,
    /// Whether the other end of a seesaw has been up, so that this one can come down.
    is_up: bool,
    seen: u64,
}

/// What is remembered of it from frame to frame.
#[derive(Default)]
pub(super) struct Outings {
    frame: u64,
    leaning: BTreeMap<u64, Leaning>,
    /// The gate whose loudspeaker is heard.
    gate: Option<NetId>,
    /// What the player did in the frame before.
    was: Option<PlayerActivity>,
    /// When the player fell asleep, in seconds of play.
    asleep_since_s: Option<f64>,
    before_s: Option<f64>,
}

/// How far something leans about its own right, in radians: above 0 with its front up.
pub(super) fn leans_rad(entity: &ReplicatedEntity) -> f32 {
    let up = entity.transform.translation.normalize_or(DVec3::Y);
    let back = entity.transform.rotation.rotate(Vec3::Z).as_dvec3();
    -(back.dot(up).clamp(-1.0, 1.0).asin() as f32)
}

/// Somebody on a slide who goes so fast, in metres per second, for whoever is a metre away.
pub(super) fn chute(speed_m_s: f32) -> Option<Sounding> {
    let recipe = Recipe::Chute;
    (speed_m_s > CHUTE_FROM_M_S).then(|| {
        Sounding::here(recipe)
            .louder(with_speed(recipe, speed_m_s, CHUTE_DB_TENFOLD))
            .pitched((speed_m_s / recipe.made_at()).powf(0.3).clamp(0.6, 1.4))
    })
}

/// Whether somebody lies flat.
fn lies(entity: &ReplicatedEntity) -> bool {
    let up = entity.transform.translation.normalize_or(DVec3::Y);
    let head = entity.transform.rotation.rotate(Vec3::Y).as_dvec3();
    head.dot(up).abs() < LIES_BELOW
}

/// Whether a new breath of somebody asleep begins between two moments.
fn breathes_in(who: u64, before_s: f64, now_s: f64) -> bool {
    // No two breathe together.
    let apart_s = SeededRng::new(who).next_f64() * SNORES_EVERY_S;
    let breath = |seconds: f64| ((seconds + apart_s) / SNORES_EVERY_S).floor();
    breath(now_s) > breath(before_s)
}

/// The music of a festival.
fn tune_of(festival: Festival) -> Recipe {
    match festival {
        Festival::Lanterns => Recipe::LanternTune,
        Festival::Blossom => Recipe::BlossomTune,
        Festival::Seaside => Recipe::SeasideTune,
        Festival::Harvest => Recipe::HarvestTune,
    }
}

impl Outings {
    /// Sounds all of it. `has_music` says whether a band or anybody else makes music near by.
    pub(super) fn sound(&mut self, scene: &SoundScene<'_>, has_music: bool, mixer: &mut Mixer) {
        self.frame += 1;
        let before_s = self.before_s.replace(scene.seconds);
        self.own(scene, before_s, mixer);
        let ear = scene.ear.translation;
        let mut garlands: Vec<(f64, u64, DVec3)> = Vec::new();
        let mut gates: Vec<(f64, NetId, DVec3, Festival)> = Vec::new();
        for entity in &scene.snapshot.entities {
            let at = entity.transform.translation;
            let away_m = at.distance(ear);
            match &entity.appearance {
                Appearance::Primitive {
                    shape:
                        PrimitiveShape::Prop(
                            prop @ (Prop::SwingSeat | Prop::SeesawPlank | Prop::DivingPlank),
                        ),
                    ..
                } if away_m < PLAY_WITHIN_M => self.leans(entity, *prop, mixer),
                Appearance::Figure { kind, color, .. } => match kind {
                    StandIn::Garland if away_m < PAPER_WITHIN_M => {
                        garlands.push((away_m, entity.id.0, at));
                    }
                    StandIn::FestivalGate if away_m < TUNE_WITHIN_M => {
                        gates.push((away_m, entity.id, at, festival_of(*color)));
                    }
                    StandIn::Person if away_m < SNORES_WITHIN_M => {
                        let is_abed = entity.id != scene.own
                            && scene.around.shut == Shut::House
                            && entity.id.0.is_multiple_of(SNORES_ONE_IN)
                            && lies(entity);
                        if is_abed
                            && before_s.is_some_and(|s| breathes_in(entity.id.0, s, scene.seconds))
                        {
                            mixer.once(Sounding::at(Recipe::Snore, at));
                        }
                    }
                    _ => {}
                },
                _ => {}
            }
        }
        let frame = self.frame;
        self.leaning.retain(|_, it| it.seen == frame);
        rustle(scene, garlands, mixer);
        self.music(gates, scene.status.power_on && !has_music, mixer);
        fitting_out(scene, mixer);
        if let Some((at, strong)) = scene.around.rip {
            let recipe = Recipe::RipCurrent;
            let more_db = 10.0 * strong.max(0.05).log10();
            mixer.hold(
                ("rip", 0),
                Sounding {
                    bus: AudioBus::Ambience,
                    ..Sounding::at(recipe, at).louder(more_db)
                },
            );
        }
    }

    /// What the player does themselves.
    fn own(&mut self, scene: &SoundScene<'_>, before_s: Option<f64>, mixer: &mut Mixer) {
        if scene.film.is_some() {
            return;
        }
        let now = scene.status.activity;
        let was = self.was.replace(now);
        let in_tree = |activity: PlayerActivity| activity == PlayerActivity::InTree;
        if was.is_some_and(|was| was != now && (in_tree(was) || in_tree(now))) {
            mixer.once(Sounding::here(Recipe::Boughs));
        }
        if now == PlayerActivity::OnSlide
            && let Some(chute) = chute(scene.status.speed_m_s.abs())
        {
            mixer.hold(("own chute", 0), chute);
        }
        if now != PlayerActivity::Sleeping {
            self.asleep_since_s = None;
            return;
        }
        let since_s = *self.asleep_since_s.get_or_insert(scene.seconds);
        if scene.seconds - since_s > SNORES_AFTER_S
            && before_s.is_some_and(|before_s| breathes_in(scene.own.0, before_s, scene.seconds))
        {
            mixer.once(Sounding::here(Recipe::Snore));
        }
    }

    /// A swing as it turns, or the end of a seesaw that comes down.
    fn leans(&mut self, entity: &ReplicatedEntity, prop: Prop, mixer: &mut Mixer) {
        let (frame, rad) = (self.frame, leans_rad(entity));
        let it = self.leaning.entry(entity.id.0).or_insert(Leaning {
            farthest_rad: rad,
            way: 1.0,
            is_up: false,
            seen: frame,
        });
        it.seen = frame;
        let at = entity.transform.translation;
        if matches!(prop, Prop::SeesawPlank | Prop::DivingPlank) {
            let most_rad = if prop == Prop::SeesawPlank {
                SEESAW_MOST_RAD as f32
            } else {
                BOARD_SOUNDS_RAD
            };
            let share = rad.abs() / most_rad;
            if share < SEESAW_SHARES.0 {
                it.is_up = true;
            } else if share > SEESAW_SHARES.1 && std::mem::take(&mut it.is_up) {
                mixer.once(Sounding::at(Recipe::Seesaw, at));
            }
            return;
        }
        if (rad - it.farthest_rad) * it.way > 0.0 {
            it.farthest_rad = rad;
        } else if (it.farthest_rad - rad) * it.way > TURNED_RAD {
            let out_rad = it.farthest_rad.abs();
            (it.farthest_rad, it.way) = (rad, -it.way);
            let (least, full) = CREAKS_RAD;
            if out_rad > least {
                let far = ((out_rad - least) / (full - least)).min(1.0);
                // It squeaks higher one way than the other.
                let pitch = if it.way > 0.0 { 1.0 } else { 0.86 };
                mixer.once(
                    Sounding::at(Recipe::SwingCreak, at)
                        .louder(HARDLY_DB * (1.0 - far))
                        .pitched(pitch),
                );
            }
        }
    }

    /// The music from the loudspeaker on the nearest of some gates.
    fn music(&mut self, gates: Vec<(f64, NetId, DVec3, Festival)>, is_on: bool, mixer: &mut Mixer) {
        let before = self.gate.take();
        let far = |(away_m, id, ..): &(f64, NetId, DVec3, Festival)| {
            away_m - if before == Some(*id) { NEARER_M } else { 0.0 }
        };
        let nearest = gates
            .into_iter()
            .filter(|_| is_on)
            .min_by(|a, b| far(a).total_cmp(&far(b)));
        let Some((_, id, at, festival)) = nearest else {
            return;
        };
        self.gate = Some(id);
        let up = at.normalize_or(DVec3::Y);
        mixer.hold(
            ("festival", id.0),
            Sounding {
                bus: AudioBus::Music,
                ..Sounding::at(tune_of(festival), at + up * SPEAKER_UP_M)
            },
        );
    }
}

/// The lanterns and flags of the nearest garlands in the wind.
fn rustle(scene: &SoundScene<'_>, mut garlands: Vec<(f64, u64, DVec3)>, mixer: &mut Mixer) {
    let weather = &scene.status.weather;
    let wind_m_s = weather.wind_east_m_s.hypot(weather.wind_north_m_s);
    garlands.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (_, id, at) in garlands.into_iter().take(MOST_GARLANDS) {
        let more_db = 30.0 * (wind_m_s.max(0.3) / PAPER_M_S).log10() as f32;
        mixer.hold(
            ("garland", id),
            Sounding::at(Recipe::Paper, at).louder(more_db.min(9.0)),
        );
    }
}

/// Saws and hammers in the shops that are being fitted out.
fn fitting_out(scene: &SoundScene<'_>, mixer: &mut Mixer) {
    if !(WORKS_H.0..WORKS_H.1).contains(&scene.hour) {
        return;
    }
    for shop in &scene.around.fitted_out {
        let which = shop.x.to_bits() ^ shop.y.to_bits().rotate_left(17);
        let turn = (scene.seconds / WORKS_FOR_S).floor().max(0.0) as u64;
        let mut rng = SeededRng::new(WORKS_SALT).fork(which).fork(turn);
        if rng.chance(WORKS_SHARE) {
            mixer.hold(
                ("fitting out", which),
                Sounding::at(Recipe::FittingOut, *shop),
            );
        }
    }
}

/// Somebody near by who climbs into a tree, or out of one: the crowns about are `trees`.
pub(super) fn in_boughs(trees: &[DVec3], at: DVec3, away_m: f64) -> Option<Sounding> {
    (away_m < BOUGHS_WITHIN_M && trees.iter().any(|tree| tree.distance(at) < IN_TREE_M))
        .then(|| Sounding::at(Recipe::Boughs, at))
}
