//! What is heard under the streets, in and round tents, and of hands on bars: covers that are
//! dragged, steps and water in the storm drains, cloth and zips.

use super::mixer::{Mixer, Sounding};
use super::own::RUNS_FROM_M_S;
use super::scene::SoundScene;
use ow_math::{DVec3, Vec3};
use ow_port_audio::AudioBus;
use ow_session::{Appearance, PlayerActivity, StandIn};
use ow_sound::Recipe;
use std::collections::BTreeMap;

/// How far off a cover that is dragged and a tent that is pitched are heard, in metres.
const COVER_WITHIN_M: f64 = 45.0;
const PITCHED_WITHIN_M: f64 = 25.0;
/// An ear that goes farther than this in one frame was put there, in metres, and then what is
/// new to it was there before. How long it takes until all that is there has been sent, in
/// seconds.
const PUT_THERE_M: f64 = 20.0;
const SETTLES_S: f64 = 1.5;
/// How far apart the rungs of a shaft are, in metres, and how far the hands that go along bars
/// and up a dome reach each time.
const RUNG_M: f64 = 0.33;
/// How far somebody climbs on the ladder of a fire engine from one step that is heard to the next,
/// in metres. They go fast, and only one foot is heard.
const ENGINE_RUNG_M: f64 = 0.6;
const BAR_M: f64 = 0.36;
/// Somebody who hangs and goes faster than this swings on rings and does not go hand over hand,
/// in metres per second.
const HANDS_UP_TO_M_S: f64 = 1.3;
/// How quickly that speed follows where they are seen, in seconds.
const STEADIES_S: f64 = 0.25;
/// How far off rungs and hands on bars are heard, in metres.
const HANDS_WITHIN_M: f64 = 25.0;
/// How near a chamber of the drains somebody on a ladder is on its rungs, in metres.
const SHAFT_M: f64 = 9.0;
/// The same for a section of a ladder on a fire engine, in metres.
const ON_LADDER_M: f64 = 8.0;
/// How far somebody goes with each step in a drain as they walk and as they run, in metres, and
/// the slowest they step, in metres per second.
const DRAIN_STRIDES_M: (f32, f32) = (0.74, 1.2);
const STEPS_FROM_M_S: f32 = 0.3;
/// How much louder somebody steps who runs, in decibels.
const RUNNING_DB: f32 = 6.0;
/// The floor of a drain is wet from so much rain on, in millimetres an hour, or so wet a ground
/// above it, 0 to 1.
const WET_FROM_MM_H: f64 = 0.2;
const WET_FROM: f64 = 0.35;
/// How much louder than a creek at its lowest the water on the floor of a drain is when it has
/// not rained for long, and when the ground over it is wet, in decibels.
const TRICKLE_DB: (f32, f32) = (-9.0, 4.0);
/// How much higher it sounds than a creek.
const TRICKLE_PITCH: f32 = 1.15;
/// The rain that fills a drain, in millimetres an hour: the roar of it was made for that. In
/// less than the second it does not roar.
const ROARS_MM_H: (f64, f64) = (9.0, 0.8);
/// A tent this near somebody who sleeps is the one they sleep in, in metres.
const IN_TENT_M: f64 = 3.0;
/// How far off the cloth of a tent is heard in the rain and in the wind, in metres.
const CLOTH_WITHIN_M: f64 = 20.0;
/// The rain that the sound of it on cloth was made for, in millimetres an hour, and the least it
/// is heard from.
const DRUMS_MM_H: (f64, f64) = (4.0, 0.1);
/// How much quieter that is from outside, in decibels.
const OUTSIDE_DB: f32 = -7.0;
/// The cloth of a tent against that of a parachute: how much quieter in the wind of the second
/// of these, in metres per second, how much for ten times the wind, and how much lower.
const FLAPS: (f32, f64, f32) = (-20.0, 8.0, 30.0);
const FLAPS_PITCH: f32 = 0.62;
/// There is no flapping in less wind than this, in metres per second.
const FLAPS_FROM_M_S: f64 = 2.0;
/// How much faster a tent is taken down than it is put up.
const PACKED_PITCH: f32 = 1.18;

/// Somebody who goes along by their hands or up and down a shaft.
#[derive(Debug, Clone, Copy)]
struct Hand {
    at: DVec3,
    /// How far they have gone since they last took hold, in metres.
    gone_m: f64,
    /// How fast they go, evened out over the last frames, in metres per second.
    speed_m_s: f64,
    seen: u64,
}

/// What is remembered of it from frame to frame.
#[derive(Default)]
pub(super) struct Camps {
    frame: u64,
    /// The open manholes and the tents that are there, by their numbers.
    known: BTreeMap<u64, (StandIn, DVec3, u64)>,
    hands: BTreeMap<u64, Hand>,
    ear: Option<DVec3>,
    /// How long the ear has been about here, in seconds.
    here_s: f64,
    /// How far the player has gone since their last step in a drain, in metres.
    stride_m: f32,
    /// Whether the player sleeps in a tent.
    in_tent: bool,
}

/// How much wind there is over how much, in decibels, `tenfold_db` of them for ten times.
fn by_wind_db(wind_m_s: f64, made_for_m_s: f64, tenfold_db: f32) -> f32 {
    tenfold_db * (wind_m_s.max(0.1) / made_for_m_s).log10() as f32
}

impl Camps {
    /// Sounds all of it.
    pub(super) fn sound(&mut self, scene: &SoundScene<'_>, mixer: &mut Mixer) {
        self.frame += 1;
        let ear = scene.ear.translation;
        let was = self.ear.replace(ear);
        if was.is_none_or(|was| was.distance(ear) > PUT_THERE_M) {
            self.here_s = 0.0;
        } else {
            self.here_s += scene.elapsed_s;
        }
        self.comes_and_goes(scene, mixer);
        self.hands(scene, mixer);
        if scene.status.activity.is_under_street() {
            self.in_drain(scene, mixer);
        }
        self.tents(scene, mixer);
    }

    /// Covers laid aside or back, and tents pitched or packed up.
    fn comes_and_goes(&mut self, scene: &SoundScene<'_>, mixer: &mut Mixer) {
        let ear = scene.ear.translation;
        let is_settled = self.here_s > SETTLES_S;
        let mut heard = |kind: StandIn, at: DVec3, is_up: bool| {
            let (recipe, within_m, pitch) = match kind {
                StandIn::Tent if is_up => (Recipe::TentUp, PITCHED_WITHIN_M, 1.0),
                StandIn::Tent => (Recipe::TentUp, PITCHED_WITHIN_M, PACKED_PITCH),
                _ => (Recipe::ManholeLid, COVER_WITHIN_M, 1.0),
            };
            if is_settled && at.distance(ear) < within_m {
                mixer.once(Sounding::at(recipe, at).pitched(pitch));
            }
        };
        for entity in &scene.snapshot.entities {
            let Appearance::Figure {
                kind: kind @ (StandIn::OpenManhole | StandIn::Tent),
                ..
            } = entity.appearance
            else {
                continue;
            };
            let at = entity.transform.translation;
            let now = (kind, at, self.frame);
            if self.known.insert(entity.id.0, now).is_none() {
                heard(kind, at, true);
            }
        }
        let frame = self.frame;
        self.known.retain(|_, (kind, at, seen)| {
            let is_there = *seen == frame;
            if !is_there {
                heard(*kind, *at, false);
            }
            is_there
        });
    }

    /// Hands and feet on rungs, bars and domes.
    fn hands(&mut self, scene: &SoundScene<'_>, mixer: &mut Mixer) {
        let ear = scene.ear.translation;
        let figures = || {
            let all = scene.snapshot.entities.iter();
            all.filter_map(|entity| match entity.appearance {
                Appearance::Figure { kind, .. } => Some((entity, kind)),
                _ => None,
            })
        };
        let by_shaft = |at: DVec3| {
            figures().any(|(entity, kind)| {
                matches!(
                    kind,
                    StandIn::DrainChamber | StandIn::SewerChamber | StandIn::OpenManhole
                ) && entity.transform.translation.distance(at) < SHAFT_M
            })
        };
        // The ladder of a fire engine is of alloy, and nobody is near a shaft on it.
        let by_engine = |at: DVec3| {
            figures().any(|(entity, kind)| {
                kind == StandIn::RaisedLadder
                    && entity.transform.translation.distance(at) < ON_LADDER_M
            })
        };
        for (entity, kind) in figures() {
            let at = entity.transform.translation;
            let is_own = entity.id == scene.own && scene.film.is_none();
            let climbs_dome = is_own
                && scene.status.activity == PlayerActivity::OnDome
                && kind == StandIn::Climbing;
            let (recipe, every_m) = match kind {
                StandIn::OnLadder if by_engine(at) => (Recipe::LadderRung, ENGINE_RUNG_M),
                StandIn::OnLadder => (Recipe::Rung, RUNG_M),
                StandIn::OnRings => (Recipe::Grip, BAR_M),
                StandIn::Climbing if climbs_dome => (Recipe::Grip, BAR_M),
                _ => continue,
            };
            if at.distance(ear) > HANDS_WITHIN_M {
                continue;
            }
            let frame = self.frame;
            let hand = self.hands.entry(entity.id.0).or_insert(Hand {
                at,
                gone_m: 0.0,
                speed_m_s: 0.0,
                seen: frame,
            });
            hand.seen = frame;
            let went_m = hand.at.distance(at);
            hand.at = at;
            // What the server sends does not come evenly.
            let share = 1.0 - (-scene.elapsed_s / STEADIES_S).exp();
            let now_m_s = went_m / scene.elapsed_s.max(1e-6);
            hand.speed_m_s += (now_m_s - hand.speed_m_s) * share;
            let is_at_play = matches!(
                scene.status.activity,
                PlayerActivity::OnBars | PlayerActivity::OnDome
            );
            let goes_by_hand = is_own && is_at_play;
            let swings = !goes_by_hand && hand.speed_m_s > HANDS_UP_TO_M_S;
            if kind != StandIn::OnLadder && swings || went_m > every_m {
                hand.gone_m = 0.0;
                continue;
            }
            hand.gone_m += went_m;
            if hand.gone_m < every_m {
                continue;
            }
            hand.gone_m -= every_m;
            let recipe = match kind {
                StandIn::OnLadder if recipe == Recipe::Rung && !by_shaft(at) => continue,
                _ => recipe,
            };
            mixer.once(if is_own {
                Sounding::here(recipe)
            } else {
                Sounding::at(recipe, at)
            });
        }
        let frame = self.frame;
        self.hands.retain(|_, hand| hand.seen == frame);
    }

    /// The player's steps in a storm drain and the water in it.
    fn in_drain(&mut self, scene: &SoundScene<'_>, mixer: &mut Mixer) {
        let weather = &scene.status.weather;
        let speed_m_s = scene.status.speed_m_s.abs();
        let runs = speed_m_s > RUNS_FROM_M_S;
        if speed_m_s > STEPS_FROM_M_S {
            self.stride_m += speed_m_s * scene.elapsed_s as f32;
        }
        let (walks_m, runs_m) = DRAIN_STRIDES_M;
        if self.stride_m > if runs { runs_m } else { walks_m } {
            self.stride_m = 0.0;
            let is_wet = weather.rain_mm_h > WET_FROM_MM_H || weather.wetness > WET_FROM;
            let recipe = if is_wet {
                Recipe::StepWet
            } else {
                Recipe::StepStone
            };
            let run_db = if runs { RUNNING_DB } else { 0.0 };
            mixer.once(Sounding::here(recipe).louder(run_db));
        }
        let (dry_db, wet_db) = TRICKLE_DB;
        let trickle_db = dry_db + (wet_db - dry_db) * weather.wetness.clamp(0.0, 1.0) as f32;
        // A sewer runs whether it has rained or not.
        let (recipe, louder_db, pitch) = if scene.status.activity == PlayerActivity::InSewer {
            (Recipe::SewerFlow, 0.0, 1.0)
        } else {
            (Recipe::Brook, trickle_db, TRICKLE_PITCH)
        };
        let runs = Sounding::around(recipe, recipe.level_db() + louder_db);
        mixer.hold(("trickle", 0), runs.pitched(pitch));
        let (full_mm_h, from_mm_h) = ROARS_MM_H;
        if weather.rain_mm_h > from_mm_h {
            let recipe = Recipe::Culvert;
            let share = (weather.rain_mm_h / full_mm_h).min(2.0);
            let more_db = 20.0 * share.log10() as f32;
            mixer.hold(
                ("culvert", 0),
                Sounding::around(recipe, recipe.level_db() + more_db),
            );
        }
    }

    /// Tents in the wind and the rain, and the zip of the one the player sleeps in.
    fn tents(&mut self, scene: &SoundScene<'_>, mixer: &mut Mixer) {
        let ear = scene.ear.translation;
        let tents = self.known.iter();
        let mut near: Vec<(f64, u64, DVec3)> = tents
            .filter(|(_, (kind, ..))| *kind == StandIn::Tent)
            .map(|(id, (_, at, _))| (at.distance(ear), *id, *at))
            .filter(|(away_m, ..)| *away_m < CLOTH_WITHIN_M)
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        let sleeps = scene.status.activity == PlayerActivity::Sleeping;
        let in_tent = sleeps && near.first().is_some_and(|(away_m, ..)| *away_m < IN_TENT_M);
        if std::mem::replace(&mut self.in_tent, in_tent) != in_tent && scene.film.is_none() {
            mixer.once(Sounding::here(Recipe::Zip));
        }
        let weather = &scene.status.weather;
        let (drums_mm_h, drums_from) = DRUMS_MM_H;
        let wind_m_s = weather.wind_speed_m_s();
        for (index, (_, id, at)) in near.into_iter().take(2).enumerate() {
            let is_within = in_tent && index == 0;
            let out_db = if is_within { 0.0 } else { OUTSIDE_DB };
            let from = (!is_within).then_some((at, Vec3::ZERO));
            let ambient = |sounding: Sounding| Sounding {
                bus: AudioBus::Ambience,
                from,
                ..sounding
            };
            if weather.rain_mm_h > drums_from {
                let more_db = 10.0 * (weather.rain_mm_h / drums_mm_h).log10() as f32;
                let drums = Sounding::here(Recipe::RainOnTent).louder(more_db + out_db);
                mixer.hold(("tent rain", id), ambient(drums));
            }
            if wind_m_s > FLAPS_FROM_M_S {
                let (quieter_db, made_for, tenfold_db) = FLAPS;
                let more_db = quieter_db + by_wind_db(wind_m_s, made_for, tenfold_db);
                let flaps = Sounding::here(Recipe::Flutter).louder(more_db);
                mixer.hold(("tent", id), ambient(flaps.pitched(FLAPS_PITCH)));
            }
        }
    }
}
