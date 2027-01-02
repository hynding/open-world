//! Radios in cars: the player's own, and the nearest that goes by. Whoever
//! plays the guitar on the street or in a band on a stage is heard as a radio
//! is, and so is a jukebox.
//!
//! Which station a car is tuned to follows from the car alone, and what a
//! station plays from the time everyone shares, so nothing about radios is
//! sent. What a driver tunes to is known to them alone.

use super::mixer::Mixer;
use super::scene::SoundScene;
use ow_math::{DVec3, SeededRng, Vec3};
use ow_port_audio::{AudioPort, PlayDesc, VoiceHandle};
use ow_props::Prop;
use ow_session::{Appearance, NetId, PlayerActivity, PrimitiveShape, StandIn};
use ow_sound::{OnAir, RADIO_HZ, Radio, Station};
use std::collections::BTreeMap;

/// How loud a radio is to whoever sits by it, in decibels, how much more it
/// is turned up for each metre a second the car goes, and the most.
const IN_CAR_DB: f32 = 73.0;
const TURNED_UP_DB: f32 = 0.6;
const TURNED_UP_MOST_DB: f32 = 12.0;
/// How loud a radio is a metre from a car with its windows up and with them
/// down, in decibels, and the pitch little is left above, in hertz.
const WINDOWS_UP: (f32, f32) = (57.0, 350.0);
const WINDOWS_DOWN: (f32, f32) = (71.0, 5_000.0);
/// The share of cars with a radio on, and of those the share with their
/// windows down.
const WITH_RADIO: f64 = 0.6;
const WITH_WINDOWS_DOWN: f64 = 0.2;
/// A car's radio is listened for within this, in metres. Another has to be
/// this much nearer to be heard in its place.
const WITHIN_M: f64 = 60.0;
const NEARER_M: f64 = 4.0;
/// How loud a guitar is a metre away, in decibels, how far off it is listened
/// for, in metres, and how far apart in their songs two who play can be, in
/// seconds.
const GUITAR_DB: f32 = 74.0;
const GUITAR_WITHIN_M: f64 = 70.0;
const GUITARS_APART_S: f64 = 3_600.0;
/// Whoever plays one nearer than this is listened to alone, in metres.
const GUITAR_ALONE_M: f64 = 20.0;
/// The same for a band on a stage, and how far above the ground its
/// loudspeakers are, in metres.
const BAND_DB: f32 = 92.0;
const BAND_WITHIN_M: f64 = 220.0;
const SPEAKERS_UP_M: f64 = 2.2;
/// The same for the drums of a parade, which all play one march.
const DRUMS_DB: f32 = 88.0;
const DRUMS_WITHIN_M: f64 = 160.0;
/// The same for a jukebox.
const JUKEBOX_DB: f32 = 78.0;
const JUKEBOX_WITHIN_M: f64 = 30.0;
/// The same for that of a bar, which is turned up for the room and heard out in the street.
const BAR_DB: f32 = 90.0;
const BAR_WITHIN_M: f64 = 60.0;
/// A car that has lost this share of its strength has no power.
const DEAD_FROM: f32 = 0.995;
/// How long the station is shown after it is tuned to, in seconds.
const SHOWN_S: f64 = 5.0;
/// What the keys that turn the dial are called unless the player's device calls them otherwise.
const USUAL_KEYS: &str = ", and . turn the dial";
/// How far ahead of what is played the radio is made, in seconds, and the
/// most that is made in one frame.
const AHEAD_S: f64 = 0.12;
const MOST_IN_FRAME_S: f64 = 0.6;
/// A receiver this far from the time everyone shares tunes in again, in
/// seconds.
const ASTRAY_S: f64 = 1.0;
/// How long a radio takes to go quiet when it is turned off, in seconds.
const ENDS_S: f32 = 0.08;
/// Roads wetter than this are spoken of, 0 to 1.
const WET_FROM: f64 = 0.55;

/// Which radio it is: the player's own, that of a car, or a jukebox that stands at a place.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Set {
    Own,
    Of(NetId),
    At(u64),
}

/// A radio that plays in this frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Playing {
    pub(super) set: Set,
    pub(super) station: Station,
    /// How loud it is a metre away, or to the player if it has no place, in
    /// decibels.
    pub(super) level_db: f32,
    /// What it comes through leaves nothing above this, in hertz.
    pub(super) clear_below_hz: f32,
    /// Where it is, in Earth-centred metres, and how it moves, in metres
    /// per second.
    pub(super) from: Option<(DVec3, Vec3)>,
    /// The time everyone shares, in seconds, and what there is to say.
    pub(super) seconds: f64,
    pub(super) air: OnAir,
}

struct Receiver {
    radio: Radio,
    stream: VoiceHandle,
}

/// Makes what the radios play and feeds it to the audio port.
#[derive(Default)]
pub(super) struct Receivers {
    /// Those that play in this frame.
    pub(super) wanted: Vec<Playing>,
    held: BTreeMap<Set, Receiver>,
    samples: Vec<f32>,
}

impl Receivers {
    pub(super) fn said(&self) -> Option<&str> {
        self.held.get(&Set::Own)?.radio.said()
    }

    /// Plays those that are heard, and ends the rest.
    pub(super) fn play(
        &mut self,
        audio: &mut dyn AudioPort,
        heard: &[(Playing, PlayDesc)],
        elapsed_s: f64,
    ) {
        let mut before = std::mem::take(&mut self.held);
        for (playing, desc) in heard {
            let kept = before.remove(&playing.set).filter(|receiver| {
                receiver.radio.station() == playing.station
                    && audio.update_voice(receiver.stream, *desc).is_ok()
            });
            // A station that is left goes at once, for the next to come.
            let opened = || {
                Some(Receiver {
                    radio: Radio::tuned(playing.station, playing.seconds, &playing.air),
                    stream: audio.open_stream(RADIO_HZ, *desc).ok()?,
                })
            };
            let Some(mut receiver) = kept.or_else(opened) else {
                continue;
            };
            let waits_s = audio
                .stream_waiting_seconds(receiver.stream)
                .unwrap_or(0.0)
                .max(0.0);
            if (receiver.radio.at_s() - waits_s - playing.seconds).abs() > ASTRAY_S {
                receiver.radio = Radio::tuned(playing.station, playing.seconds, &playing.air);
            }
            let short_s = (AHEAD_S + elapsed_s * 1.5 - waits_s).clamp(0.0, MOST_IN_FRAME_S);
            self.samples.clear();
            self.samples
                .resize((short_s * f64::from(RADIO_HZ)) as usize, 0.0);
            if !self.samples.is_empty() {
                receiver.radio.play(&playing.air, &mut self.samples);
                let _ = audio.feed_stream(receiver.stream, &self.samples);
            }
            self.held.insert(playing.set, receiver);
        }
        for receiver in before.into_values() {
            let _ = audio.stop(receiver.stream, ENDS_S);
        }
    }

    /// Ends them all.
    pub(super) fn end(&mut self, audio: &mut dyn AudioPort) {
        self.play(audio, &[], 0.0);
    }

    /// The stations that are played now.
    #[cfg(test)]
    pub(super) fn stations(&self) -> Vec<(Set, Station)> {
        self.held
            .iter()
            .map(|(set, receiver)| (*set, receiver.radio.station()))
            .collect()
    }
}

/// The station a car is tuned to, and whether its windows are down.
fn tuned_in(car: NetId) -> (Option<Station>, bool) {
    let mut rng = SeededRng::new(0x0072_6164_696f).fork(car.0);
    let is_on = rng.next_f64() < WITH_RADIO;
    let index = (rng.next_f64() * Station::ALL.len() as f64) as usize;
    let station = Station::ALL.get(index).copied().filter(|_| is_on);
    (station, rng.next_f64() < WITH_WINDOWS_DOWN)
}

/// The next place on a dial that has every station and then nothing.
fn turned(from: Option<Station>, by: i32) -> Option<Station> {
    let many = Station::ALL.len() as i32;
    let at = from
        .and_then(|from| Station::ALL.iter().position(|station| *station == from))
        .map_or(many, |at| at as i32);
    let to = (at + by).rem_euclid(many + 1);
    Station::ALL.get(to as usize).copied()
}

/// A car that goes by, whose radio may be heard.
#[derive(Debug, Clone, Copy)]
pub(super) struct Passing {
    pub(super) car: NetId,
    pub(super) at: DVec3,
    pub(super) velocity: Vec3,
    pub(super) away_m: f64,
}

/// The nearest jukebox, if one stands near by and there is power: how far off it is, where, and
/// how loud a metre away. The server stands those of bars there while they are open.
fn nearest_jukebox(scene: &SoundScene<'_>) -> Option<(f64, DVec3, f32)> {
    let ear = scene.ear.translation;
    let around = scene.around;
    let of_places = (around.machines.iter().chain(&around.placed))
        .filter(|(prop, _)| *prop == Prop::Jukebox)
        .map(|(_, at)| (at.distance(ear), *at, JUKEBOX_DB))
        .filter(|(away_m, ..)| *away_m < JUKEBOX_WITHIN_M);
    let of_bars = (scene.snapshot.entities.iter())
        .filter(|entity| {
            matches!(
                entity.appearance,
                Appearance::Primitive {
                    shape: PrimitiveShape::Prop(Prop::Jukebox),
                    ..
                }
            )
        })
        .map(|entity| entity.transform.translation)
        .map(|at| (at.distance(ear), at, BAR_DB))
        .filter(|(away_m, ..)| *away_m < BAR_WITHIN_M);
    of_places
        .chain(of_bars)
        .filter(|_| scene.status.power_on)
        .min_by(|a, b| a.0.total_cmp(&b.0))
}

/// Has a jukebox play. Each has the records of one station and goes from one to the next.
fn jukebox(scene: &SoundScene<'_>, air: OnAir, mixer: &mut Mixer) -> bool {
    let Some((_, at, level_db)) = nearest_jukebox(scene) else {
        return false;
    };
    let which = at.x.to_bits() ^ at.y.to_bits().rotate_left(17) ^ at.z.to_bits();
    let mut rng = SeededRng::new(0x6a75_6b65).fork(which);
    let index = (rng.next_f64() * Station::ALL.len() as f64) as usize;
    let Some(station) = Station::ALL.get(index).copied() else {
        return false;
    };
    mixer.on_air(Playing {
        set: Set::At(which),
        station,
        level_db,
        clear_below_hz: f32::INFINITY,
        from: Some((at, Vec3::ZERO)),
        seconds: scene.seconds,
        air,
    });
    true
}

/// What is remembered of radios from frame to frame.
#[derive(Default)]
pub(super) struct Radios {
    /// What the player last tuned to, if they have touched the dial.
    chosen: Option<Option<Station>>,
    /// How far the dial is to be turned.
    pub(super) turn: i32,
    /// The car the player was in and what its radio played.
    own: Option<(NetId, Option<Station>)>,
    /// How long the station is still shown, in seconds.
    shown_s: f64,
    /// The car whose radio is heard from outside.
    passing: Option<NetId>,
    /// Whoever is heard to play on the street.
    playing: Option<NetId>,
    /// Whether other music on the street gives way to what plays.
    has_the_street: bool,
    /// What is said of what turns the dial, where that is not the usual keys.
    turned_by: Option<String>,
}

impl Radios {
    pub(super) fn sound(&mut self, scene: &SoundScene<'_>, passing: &[Passing], mixer: &mut Mixer) {
        let air = OnAir {
            hour: scene.hour,
            is_wet: scene.status.weather.wetness > WET_FROM,
        };
        let turn = std::mem::take(&mut self.turn);
        self.shown_s = (self.shown_s - scene.elapsed_s).max(0.0);
        let status = scene.status;
        let has_power = status.vehicle_damage < DEAD_FROM;
        if status.activity != PlayerActivity::Driving || !has_power {
            self.own = None;
        } else {
            let mut station = self.chosen.unwrap_or_else(|| tuned_in(scene.own).0);
            if turn != 0 {
                station = turned(station, turn);
                self.chosen = Some(station);
            }
            if self.own != Some((scene.own, station)) {
                self.own = Some((scene.own, station));
                self.shown_s = SHOWN_S;
            }
            if let Some(station) = station {
                let up_db = (status.speed_m_s.abs() * TURNED_UP_DB).min(TURNED_UP_MOST_DB);
                mixer.on_air(Playing {
                    set: Set::Own,
                    station,
                    level_db: IN_CAR_DB + up_db,
                    clear_below_hz: f32::INFINITY,
                    from: None,
                    seconds: scene.seconds,
                    air,
                });
                // One radio at a time is enough.
                self.has_the_street = true;
                self.passing = None;
                return;
            }
        }
        // A tune on the street is not mixed with another from a car.
        if !self.on_the_street(scene, air, mixer) && !jukebox(scene, air, mixer) {
            self.goes_by(scene, passing, air, mixer);
        }
    }

    /// Whether music is made near by that other music on the street gives way to.
    pub(super) fn has_the_street(&self) -> bool {
        self.has_the_street
    }

    /// Whoever plays nearest by, if anybody does: a band on a stage before the drums of a
    /// parade, and those before somebody with a guitar.
    fn on_the_street(&mut self, scene: &SoundScene<'_>, air: OnAir, mixer: &mut Mixer) -> bool {
        let before = self.playing.take();
        self.has_the_street = false;
        let nearest = |wanted: StandIn, within_m: f64| {
            scene
                .snapshot
                .entities
                .iter()
                .filter(|entity| {
                    matches!(entity.appearance, Appearance::Figure { kind, .. } if kind == wanted)
                })
                .map(|entity| {
                    let at = entity.transform.translation;
                    let away_m = at.distance(scene.ear.translation);
                    let is_kept = before == Some(entity.id);
                    let kept_m = if is_kept { NEARER_M } else { 0.0 };
                    (entity.id, at, away_m - kept_m)
                })
                .filter(|(.., away_m)| *away_m < within_m)
                .min_by(|a, b| a.2.total_cmp(&b.2))
        };
        let band = nearest(StandIn::Stage, BAND_WITHIN_M).map(|(id, at, _)| {
            let up = at.normalize_or(DVec3::Y);
            (id, at + up * SPEAKERS_UP_M, Station::Stage, BAND_DB)
        });
        let drums = || {
            nearest(StandIn::Drumming, DRUMS_WITHIN_M)
                .map(|(id, at, _)| (id, at, Station::Drums, DRUMS_DB))
        };
        let found = band.or_else(drums).or_else(|| {
            // Who plays farther off than a jukebox is not heard over it.
            let within_m = nearest_jukebox(scene).map_or(GUITAR_WITHIN_M, |(away_m, ..)| away_m);
            nearest(StandIn::Strumming, within_m.min(GUITAR_WITHIN_M))
                .map(|(id, at, _)| (id, at, Station::Street, GUITAR_DB))
        });
        let Some((id, at, station, level_db)) = found else {
            return false;
        };
        self.playing = Some(id);
        self.passing = None;
        let away_m = at.distance(scene.ear.translation);
        self.has_the_street = station != Station::Street || away_m < GUITAR_ALONE_M;
        // Everyone who listens hears the same song, and each who plays has
        // their own.
        let player = if station == Station::Drums { 0 } else { id.0 };
        let mut rng = SeededRng::new(0x6775_6974).fork(player);
        mixer.on_air(Playing {
            set: Set::Of(id),
            station,
            level_db,
            clear_below_hz: f32::INFINITY,
            from: Some((at, Vec3::ZERO)),
            seconds: scene.seconds + rng.range(0.0, GUITARS_APART_S),
            air,
        });
        true
    }

    fn goes_by(
        &mut self,
        scene: &SoundScene<'_>,
        passing: &[Passing],
        air: OnAir,
        mixer: &mut Mixer,
    ) {
        let before = self.passing.take();
        let nearest = passing
            .iter()
            .filter(|car| car.away_m < WITHIN_M)
            .filter_map(|car| {
                let (station, is_open) = tuned_in(car.car);
                Some((car, station?, is_open))
            })
            .min_by(|(a, ..), (b, ..)| {
                let far = |car: &Passing| {
                    let kept_m = if before == Some(car.car) {
                        NEARER_M
                    } else {
                        0.0
                    };
                    car.away_m - kept_m
                };
                far(a).total_cmp(&far(b))
            });
        let Some((car, station, is_open)) = nearest else {
            return;
        };
        self.passing = Some(car.car);
        let (level_db, clear_below_hz) = if is_open { WINDOWS_DOWN } else { WINDOWS_UP };
        mixer.on_air(Playing {
            set: Set::Of(car.car),
            station,
            level_db,
            clear_below_hz,
            from: Some((car.at, car.velocity)),
            seconds: scene.seconds,
            air,
        });
    }

    /// What the dial shows, for a while after it is turned or a car is got
    /// into.
    pub(super) fn dial(&self) -> Option<String> {
        let (_, station) = self.own.filter(|_| self.shown_s > 0.0)?;
        let shows = station.map_or("off".to_owned(), |station| {
            format!("{}, {}", station.name(), station.plays())
        });
        let turns = match &self.turned_by {
            Some(turned_by) => turned_by.as_str(),
            None => USUAL_KEYS,
        };
        if turns.is_empty() {
            return Some(format!("Radio: {shows}"));
        }
        Some(format!("Radio: {shows}   ({turns})"))
    }

    /// Calls what turns the dial down and up by the names it has on the player's device.
    pub(super) fn call_keys(&mut self, names: Option<[Option<String>; 2]>) {
        self.turned_by = names.map(|names| match names {
            [Some(down), Some(up)] => format!("{down} and {up} turn the dial"),
            [Some(one), None] | [None, Some(one)] => format!("{one} turns the dial"),
            [None, None] => String::new(),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_dial_goes_round_by_way_of_off() {
        let mut station = None;
        let mut heard = Vec::new();
        for _ in 0..=Station::ALL.len() {
            station = turned(station, 1);
            heard.extend(station);
        }
        assert_eq!(heard, Station::ALL);
        assert_eq!(station, None);
        assert_eq!(turned(None, -1), Station::ALL.last().copied());
    }

    #[test]
    fn some_cars_have_a_radio_on_and_each_keeps_its_station() {
        let many = 2_000;
        let with = (0..many)
            .filter(|car| tuned_in(NetId(*car)).0.is_some())
            .count() as f64;
        assert!((with / many as f64 - WITH_RADIO).abs() < 0.05, "{with}");
        for station in Station::ALL {
            assert!((0..many).any(|car| tuned_in(NetId(car)).0 == Some(station)));
        }
        assert_eq!(tuned_in(NetId(5)), tuned_in(NetId(5)));
    }
}
