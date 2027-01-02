//! What is heard of cars that lose their fuel and burn, and of the tape round them.

use super::mixer::{Mixer, Sounding};
use super::scene::SoundScene;
use ow_math::{DVec3, Vec3};
use ow_port_audio::AudioBus;
use ow_session::{Appearance, StandIn};
use ow_sound::Recipe;
use std::collections::BTreeMap;

/// A fire higher than this has flames and is not only smoke, and one that was at least as high as
/// the second of these and has none any more was put out and did not die down, in metres.
const FLAMES_FROM_M: f32 = 1.0;
const PUT_OUT_FROM_M: f32 = 1.5;
/// The height of the flames that the sound of them was made for, in metres.
const BURNS_AT_M: f32 = 2.5;
/// How far off fuel that runs out is heard, in metres, and how long after the pool was last seen
/// to spread, in seconds: it is shown to in steps.
const FUEL_WITHIN_M: f64 = 20.0;
const RUNS_FOR_S: f64 = 12.0;
/// How far off tape is heard as it is put up or torn, and as it flutters, in metres.
const PULLED_WITHIN_M: f64 = 40.0;
const FLUTTERS_WITHIN_M: f64 = 18.0;
/// Of a whole ring of tape, so many lengths are heard to flutter.
const FLUTTERING: usize = 2;
/// The wind the flutter was made for and the least it is heard in, in metres per second, and how
/// much louder it is for ten times the wind, in decibels.
const FLUTTERS_M_S: (f64, f64) = (6.0, 1.2);
const FLUTTERS_TENFOLD_DB: f64 = 26.0;
/// A length of tape that goes while another is still up this near was torn, in metres. What a crew
/// takes down goes all at once.
const TORN_BESIDE_M: f64 = 14.0;
/// An ear that goes farther than this in one frame was put there, in metres, and for so long
/// after that, in seconds, what is new to it was there before.
const PUT_THERE_M: f64 = 20.0;
const SETTLES_S: f64 = 1.5;

/// A fire, a pool of fuel or a length of tape, as it was last seen.
#[derive(Debug, Clone, Copy)]
struct Seen {
    kind: StandIn,
    at: DVec3,
    size: Vec3,
    /// How long ago it was last seen to grow, in seconds.
    grew_s: f64,
    frame: u64,
}

/// What is remembered of them from frame to frame.
#[derive(Default)]
pub(super) struct Troubles {
    frame: u64,
    known: BTreeMap<u64, Seen>,
    ear: Option<DVec3>,
    /// How long the ear has been about here, in seconds.
    here_s: f64,
}

impl Troubles {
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
        let is_settled = self.here_s > SETTLES_S;
        for entity in &scene.snapshot.entities {
            let Appearance::Figure {
                kind: kind @ (StandIn::CarFire | StandIn::FuelPool | StandIn::Tape),
                size,
                ..
            } = entity.appearance
            else {
                continue;
            };
            let at = entity.transform.translation;
            let before = self.known.get(&entity.id.0).copied();
            let grows = before.map_or(is_settled, |before| size.x > before.size.x);
            let now = Seen {
                kind,
                at,
                size,
                grew_s: if grows {
                    0.0
                } else {
                    before.map_or(f64::INFINITY, |it| it.grew_s + scene.elapsed_s)
                },
                frame: self.frame,
            };
            self.known.insert(entity.id.0, now);
            let id = entity.id.0;
            match kind {
                StandIn::CarFire => burns(id, before.map(|it| it.size.y), now, mixer),
                StandIn::FuelPool => {
                    if now.grew_s < RUNS_FOR_S && at.distance(ear) < FUEL_WITHIN_M {
                        mixer.hold(("fuel", id), Sounding::at(Recipe::FuelRuns, at));
                    }
                }
                _ => {
                    let is_new = before.is_none() && is_settled;
                    if is_new && at.distance(ear) < PULLED_WITHIN_M {
                        mixer.once(Sounding::at(Recipe::TapePulled, at));
                    }
                }
            }
        }
        self.tears(ear, is_settled, mixer);
        self.flutters(scene, mixer);
    }

    /// Forgets what is gone, and sounds the tape of it that was torn.
    fn tears(&mut self, ear: DVec3, is_settled: bool, mixer: &mut Mixer) {
        let frame = self.frame;
        let tapes = |is_there: bool| {
            let all = self.known.values();
            all.filter(move |it| it.kind == StandIn::Tape && (it.frame == frame) == is_there)
        };
        if is_settled {
            for gone in tapes(false).filter(|it| it.at.distance(ear) < PULLED_WITHIN_M) {
                if tapes(true).any(|it| it.at.distance(gone.at) < TORN_BESIDE_M) {
                    mixer.once(Sounding::at(Recipe::TapeTears, gone.at));
                }
            }
        }
        self.known.retain(|_, it| it.frame == frame);
    }

    /// The nearest tape in the wind.
    fn flutters(&self, scene: &SoundScene<'_>, mixer: &mut Mixer) {
        let wind_m_s = scene.status.weather.wind_speed_m_s();
        let (made_for_m_s, least_m_s) = FLUTTERS_M_S;
        if wind_m_s < least_m_s {
            return;
        }
        let more_db = (FLUTTERS_TENFOLD_DB * (wind_m_s / made_for_m_s).log10()) as f32;
        let ear = scene.ear.translation;
        let mut near: Vec<(f64, u64, DVec3)> = (self.known.iter())
            .filter(|(_, it)| it.kind == StandIn::Tape)
            .map(|(id, it)| (it.at.distance(ear), *id, it.at))
            .filter(|(away_m, ..)| *away_m < FLUTTERS_WITHIN_M)
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, id, at) in near.into_iter().take(FLUTTERING) {
            let sounding = Sounding {
                bus: AudioBus::Ambience,
                ..Sounding::at(Recipe::TapeFlutters, at).louder(more_db)
            };
            mixer.hold(("tape", id), sounding);
        }
    }
}

/// A car that smoulders or burns. `was_m` is how high its flames stood the frame before, in
/// metres, if it was there.
fn burns(id: u64, was_m: Option<f32>, now: Seen, mixer: &mut Mixer) {
    let (high_m, at) = (now.size.y, now.at);
    let has_flames = high_m > FLAMES_FROM_M;
    if let Some(was_m) = was_m {
        if has_flames && was_m <= FLAMES_FROM_M {
            mixer.once(Sounding::at(Recipe::FlamesCatch, at));
        }
        if !has_flames && was_m >= PUT_OUT_FROM_M {
            mixer.once(Sounding::at(Recipe::Quenched, at));
        }
    }
    let sounding = if has_flames {
        // What burns is as loud as it is large, and deeper.
        let share = (high_m / BURNS_AT_M).clamp(0.2, 2.0);
        Sounding::at(Recipe::CarBurns, at)
            .louder(20.0 * share.log10())
            .pitched(share.powf(-0.15))
    } else {
        Sounding::at(Recipe::Smoulders, at)
    };
    mixer.hold(("car fire", id), sounding);
}
