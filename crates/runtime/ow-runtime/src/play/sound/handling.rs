//! What is heard of how vehicles are handled: tyres that turn on the floor of a garage, the
//! joints between its slabs, and hulls that come down on the next wave.

use super::mixer::{Mixer, Sounding};
use super::scene::SoundScene;
use ow_geo::Geodetic;
use ow_math::{DVec3, Vec3};
use ow_session::{Appearance, PlayerActivity, StandIn};
use ow_sound::Recipe;
use std::collections::BTreeMap;

/// How quickly the rate that a car turns at and the speed that a hull rises at follow what is
/// seen, in seconds.
const STEADIES_S: f64 = 0.12;
/// Tyres squeal on a smooth floor while a car is pushed aside harder than this, in metres per
/// second squared, and are as loud as they were made at the second.
const SQUEALS_M_S2: (f64, f64) = (0.9, 2.6);
/// How much less of it is heard in the car, in decibels.
const IN_CAR_DB: f32 = -10.0;
/// How far apart the joints between the slabs of a garage are, in metres, and the slowest a car
/// goes that is heard to go over them, in metres per second.
const JOINTS_M: f64 = 8.0;
const JOINTS_FROM_M_S: f32 = 1.5;
/// How far off a hull is heard to slap the water, in metres.
const HULLS_WITHIN_M: f64 = 160.0;
/// A hull slaps that fell faster than this, in metres per second, before it is lifted again, as it
/// goes faster than the second. It is as loud as it was made if it fell at the third.
const FELL_M_S: (f64, f64, f64) = (0.45, 4.0, 1.6);
/// How much louder one that fell ten times as fast is, in decibels, and how soon the same hull
/// slaps again at the earliest, in seconds.
const SLAPS_TENFOLD_DB: f64 = 24.0;
const SLAPS_EVERY_S: f64 = 0.45;
/// What goes up or down faster than this was put there, in metres per second.
const TOO_FAST_M_S: f64 = 15.0;

/// A hull, as it was last seen.
#[derive(Debug, Clone, Copy)]
struct Hull {
    at: DVec3,
    height_m: f64,
    /// How fast it rises, and how fast it fell at the most since it last rose, in metres per
    /// second.
    rises_m_s: f64,
    fell_m_s: f64,
    since_slap_s: f64,
    frame: u64,
}

/// What is remembered of it from frame to frame.
#[derive(Default)]
pub(super) struct Handling {
    frame: u64,
    /// Which way the car of the player faced, and how fast it turns, in radians per second.
    faced: Option<DVec3>,
    turns_rad_s: f64,
    /// How far it has gone since the last joint, in metres.
    gone_m: f64,
    hulls: BTreeMap<u64, Hull>,
}

impl Handling {
    /// Sounds all of it.
    pub(super) fn sound(&mut self, scene: &SoundScene<'_>, mixer: &mut Mixer) {
        self.frame += 1;
        let drives = scene.status.activity == PlayerActivity::Driving && scene.film.is_none();
        if drives && scene.around.in_garage {
            self.in_garage(scene, mixer);
        } else {
            self.faced = None;
            self.gone_m = 0.0;
        }
        self.hulls(scene, mixer);
    }

    /// The player's own car on the floors of a garage.
    fn in_garage(&mut self, scene: &SoundScene<'_>, mixer: &mut Mixer) {
        let own = scene.snapshot.entities.iter().find(|it| it.id == scene.own);
        let Some(own) = own.filter(|_| scene.elapsed_s > 1e-6) else {
            return;
        };
        let speed_m_s = scene.status.speed_m_s.abs();
        let faces = own.transform.rotation.rotate(-Vec3::Z).as_dvec3();
        // Only round the upright: that the nose comes up at the foot of a ramp is no turn.
        let up = own.transform.translation.normalize_or(DVec3::Y);
        let turned_rad = self.faced.replace(faces).map_or(0.0, |was| {
            was.cross(faces).dot(up).abs().clamp(0.0, 1.0).asin()
        });
        let share = 1.0 - (-scene.elapsed_s / STEADIES_S).exp();
        self.turns_rad_s += (turned_rad / scene.elapsed_s - self.turns_rad_s) * share;
        let aside_m_s2 = self.turns_rad_s * f64::from(speed_m_s);
        let (from, usual) = SQUEALS_M_S2;
        if aside_m_s2 > from {
            let hard = (aside_m_s2 / usual).min(1.5);
            let squeal = Sounding::here(Recipe::TyreSqueal)
                .louder(IN_CAR_DB + 20.0 * hard.log10() as f32)
                .pitched(0.92 + 0.12 * hard as f32);
            mixer.hold(("garage floor", 0), squeal);
        }
        if speed_m_s > JOINTS_FROM_M_S {
            self.gone_m += f64::from(speed_m_s) * scene.elapsed_s;
        }
        if self.gone_m > JOINTS_M {
            self.gone_m = 0.0;
            let fast = (speed_m_s / 6.0).clamp(0.4, 2.0);
            let joint = Sounding::here(Recipe::DeckJoint).louder(IN_CAR_DB + 14.0 * fast.log10());
            mixer.once(joint);
        }
    }

    /// Boats over waves, the player's own among them.
    fn hulls(&mut self, scene: &SoundScene<'_>, mixer: &mut Mixer) {
        let (least, fast, usual) = FELL_M_S;
        for entity in &scene.snapshot.entities {
            let Appearance::Figure {
                kind: StandIn::Boat | StandIn::JetSki,
                ..
            } = entity.appearance
            else {
                continue;
            };
            let at = entity.transform.translation;
            if at.distance(scene.ear.translation) > HULLS_WITHIN_M {
                continue;
            }
            let height_m = Geodetic::from_ecef(at).height_m;
            let frame = self.frame;
            let hull = self.hulls.entry(entity.id.0).or_insert(Hull {
                at,
                height_m,
                rises_m_s: 0.0,
                fell_m_s: 0.0,
                since_slap_s: 0.0,
                frame,
            });
            hull.frame = frame;
            if scene.elapsed_s < 1e-6 {
                continue;
            }
            let went_m_s = hull.at.distance(at) / scene.elapsed_s;
            let up_m_s = (height_m - hull.height_m) / scene.elapsed_s;
            (hull.at, hull.height_m) = (at, height_m);
            hull.since_slap_s += scene.elapsed_s;
            if up_m_s.abs() > TOO_FAST_M_S {
                (hull.rises_m_s, hull.fell_m_s) = (0.0, 0.0);
                continue;
            }
            let share = 1.0 - (-scene.elapsed_s / STEADIES_S).exp();
            hull.rises_m_s += (up_m_s - hull.rises_m_s) * share;
            if hull.rises_m_s < 0.0 {
                hull.fell_m_s = hull.fell_m_s.max(-hull.rises_m_s);
                continue;
            }
            let fell_m_s = std::mem::take(&mut hull.fell_m_s);
            if fell_m_s < least || went_m_s < fast || hull.since_slap_s < SLAPS_EVERY_S {
                continue;
            }
            hull.since_slap_s = 0.0;
            let more_db = (SLAPS_TENFOLD_DB * (fell_m_s / usual).log10()).min(6.0) as f32;
            let slap = if entity.id == scene.own && scene.film.is_none() {
                Sounding::here(Recipe::HullSlap)
            } else {
                Sounding::at(Recipe::HullSlap, at)
            };
            mixer.once(slap.louder(more_db));
        }
        let frame = self.frame;
        self.hulls.retain(|_, hull| hull.frame == frame);
    }
}
