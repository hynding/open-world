use super::*;
use crate::airliners::AirSort;
use crate::earth::TileInbox;
use crate::{ClientPorts, ModSound, ModsHere};
use ow_geo::Geodetic;
use ow_geo::LocalFrame;
use ow_math::{DQuat, DVec3, Transform, Vec3};
use ow_null::NullAudio;
use ow_port_task::{Job, TaskCapabilities, TaskId, TaskOutput, TaskPort};
use ow_props::Prop;
use ow_session::{
    Appearance, NetId, PlayerStatus, PrimitiveShape, ReplicatedEntity, Snapshot, StandIn,
};
use ow_sound::{Noise, Recipe};
use std::collections::BTreeSet;

mod evenings;
mod music;
mod newest;
mod places;
mod stunts;

const FRAME_S: f64 = 1.0 / 30.0;

/// A world to hear, in still dry air at noon.
struct Listener {
    sound: WorldSound,
    audio: NullAudio,
    snapshot: Snapshot,
    status: PlayerStatus,
    around: Around,
    noises: Vec<Noise>,
    rides: Vec<Ride>,
    fixed: Vec<FixedSound>,
    airliners: Vec<(u64, AirSort, DVec3)>,
    show_planes: Vec<(u64, DVec3)>,
    flocks_up: Vec<DVec3>,
    crabs_off: Vec<DVec3>,
    small_calls: Vec<SmallCall>,
    sun_rad: f64,
    hour: f64,
    seconds: f64,
    mods: Option<ModsHere>,
    played_by_mods: Vec<ModSound>,
    quiet: BTreeSet<u32>,
    film: Option<Filmed>,
}

fn here() -> DVec3 {
    Geodetic::from_degrees(34.0, -118.5, 11.0).to_ecef()
}

/// So many metres to the side of the player and level with them.
fn aside(metres: f64) -> DVec3 {
    here() + here().cross(DVec3::Y).normalize_or(DVec3::X) * metres
}

impl Listener {
    fn new(activity: PlayerActivity) -> Self {
        let mut status = PlayerStatus {
            activity,
            power_on: true,
            ..PlayerStatus::default()
        };
        status.weather.temperature_c = 18.0;
        Self {
            sound: WorldSound::new(Hearing {
                captions: true,
                ..Hearing::default()
            }),
            audio: NullAudio::new(),
            snapshot: Snapshot::default(),
            status,
            around: Around::default(),
            noises: Vec::new(),
            rides: Vec::new(),
            fixed: Vec::new(),
            airliners: Vec::new(),
            show_planes: Vec::new(),
            flocks_up: Vec::new(),
            crabs_off: Vec::new(),
            small_calls: Vec::new(),
            sun_rad: 1.0,
            hour: 12.0,
            seconds: 1_000.0,
            mods: None,
            played_by_mods: Vec::new(),
            quiet: BTreeSet::new(),
            film: None,
        }
    }

    fn put(&mut self, id: u64, kind: StandIn, size: Vec3, at: DVec3) {
        self.snapshot.entities.retain(|entity| entity.id.0 != id);
        self.snapshot.entities.push(ReplicatedEntity {
            id: NetId(id),
            transform: Transform::from_translation(at),
            appearance: Appearance::Figure {
                kind,
                size,
                color: [0.9, 0.9, 0.9, 1.0],
                ground_drop: 0.0,
                dents: ow_session::Dents::NONE,
            },
            guise: None,
        });
    }

    /// Has what was put there hang so, or lie or turn another way.
    fn alter(&mut self, id: u64, alter: impl Fn(&mut ReplicatedEntity)) {
        let mut entities = self.snapshot.entities.iter_mut();
        alter(entities.find(|entity| entity.id.0 == id).unwrap());
    }

    fn frame(&mut self) {
        self.seconds += FRAME_S;
        self.status.tick += 2;
        let scene = SoundScene {
            snapshot: &self.snapshot,
            status: &self.status,
            own: NetId(1),
            ear: Transform::from_translation(here()),
            seconds: self.seconds,
            elapsed_s: FRAME_S,
            noises: &self.noises,
            around: &self.around,
            rides: &self.rides,
            fixed: &self.fixed,
            fireworks_from: Some(Geodetic::from_ecef(aside(500.0))),
            airliners: &self.airliners,
            show_planes: &self.show_planes,
            flocks_up: &self.flocks_up,
            crabs_off: &self.crabs_off,
            small_calls: &self.small_calls,
            sun_rad: self.sun_rad,
            hour: self.hour,
            film: self.film,
            from_mods: self.mods.as_ref().map(|mods| FromMods {
                mods,
                played: &self.played_by_mods,
                quiet: &self.quiet,
            }),
        };
        self.sound.update(&mut self.audio, &scene);
        self.noises.clear();
        self.played_by_mods.clear();
    }

    fn run(&mut self, seconds: f64) {
        for _ in 0..(seconds / FRAME_S) as usize {
            self.frame();
        }
    }

    fn goes_on(&self, recipe: Recipe) -> bool {
        self.sound.mixer.going_on().any(|other| other == recipe)
    }

    fn times(&self, recipe: Recipe) -> usize {
        self.sound
            .mixer
            .played
            .iter()
            .filter(|(other, _)| *other == recipe)
            .count()
    }
}

const CAR: Vec3 = Vec3::new(1.8, 1.4, 4.5);

/// Jobs that are done when they are next asked for, as by another thread.
#[derive(Default)]
struct Beside(Vec<Job>, u64);

impl TaskPort for Beside {
    fn capabilities(&self) -> TaskCapabilities {
        TaskCapabilities {
            adapter_name: "beside".to_owned(),
            parallelism: 2,
            runs_inline: false,
        }
    }

    fn spawn(&mut self, _priority: f32, job: Job) -> TaskId {
        self.0.push(job);
        TaskId(self.1 + self.0.len() as u64)
    }

    fn poll(&mut self) -> Vec<(TaskId, TaskOutput)> {
        let first = self.1 + 1;
        let jobs = std::mem::take(&mut self.0);
        self.1 += jobs.len() as u64;
        let numbered = (first..).map(TaskId).zip(jobs);
        numbered.map(|(id, job)| (id, job())).collect()
    }

    fn pending(&self) -> usize {
        self.0.len()
    }
}

#[test]
fn a_sound_that_is_not_made_yet_is_made_beside_the_frame_and_played_a_moment_later() {
    let mut ports = ClientPorts::null();
    ports.task = Box::new(Beside::default());
    let mut inbox = TileInbox::new();
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    let mut frame = |listener: &mut Listener| {
        inbox.collect(&mut ports, FRAME_S);
        listener.sound.make_beside(&mut ports, &mut inbox);
        listener.frame();
    };
    // Those made ahead are asked for, and come.
    frame(&mut listener);
    frame(&mut listener);
    assert!(listener.sound.mixer.is_ready(Recipe::Door));
    let rare = Recipe::Starter;
    assert!(!listener.sound.mixer.is_ready(rare));
    listener.sound.mixer.exactly_once(Sounding::here(rare));
    frame(&mut listener);
    assert_eq!(listener.sound.mixer.still_made(), 1);
    assert_eq!(listener.times(rare), 1);
    // Asked for in the next frame and there in the one after.
    frame(&mut listener);
    frame(&mut listener);
    assert!(listener.sound.mixer.is_ready(rare));
    assert_eq!(listener.sound.mixer.still_made(), 0);
}

#[test]
fn nothing_is_heard_while_the_world_has_not_come() {
    let mut listener = Listener::new(PlayerActivity::Waiting);
    listener.status.weather.rain_mm_h = 20.0;
    listener.run(1.0);
    assert_eq!(listener.audio.active_voices(), 0);
}

#[test]
fn a_step_sounds_like_what_it_falls_on_and_none_is_made_up() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    listener.status.footsteps = 90;
    listener.run(0.2);
    for (underfoot, wetness, recipe) in [
        (Underfoot::Paving, 0.0, Recipe::StepPaving),
        (Underfoot::Paving, 0.9, Recipe::StepWet),
        (Underfoot::Sand, 0.0, Recipe::StepSand),
        (Underfoot::Boards, 0.9, Recipe::StepBoards),
        (Underfoot::Grass, 0.0, Recipe::StepGrass),
        (Underfoot::Rock, 0.9, Recipe::StepStone),
    ] {
        assert_eq!(listener.times(recipe), 0, "{recipe:?}");
        listener.around.underfoot = underfoot;
        listener.status.weather.wetness = wetness;
        listener.status.footsteps += 1;
        listener.run(0.5);
        assert_eq!(listener.times(recipe), 1, "{recipe:?}");
    }
}

#[test]
fn a_creek_is_heard_near_by_and_splashes_underfoot() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    listener.status.footsteps = 90;
    listener.around.underfoot = Underfoot::Grass;
    listener.run(0.5);
    assert!(!listener.goes_on(Recipe::Brook));
    let creek = |is_in: bool| {
        Some(Creek {
            place: aside(6.0),
            stage: 1,
            is_in,
        })
    };
    for (is_in, splashes) in [(false, 0), (true, 1)] {
        listener.around.creek = creek(is_in);
        listener.status.footsteps += 1;
        listener.run(0.5);
        assert!(listener.goes_on(Recipe::Brook));
        assert_eq!(listener.times(Recipe::StepWet), splashes);
    }
}

#[test]
fn a_fountain_is_heard_while_it_runs() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    listener.around.fountains = vec![aside(8.0)];
    listener.run(0.5);
    assert!(listener.goes_on(Recipe::Brook));
    listener.around.fountains.clear();
    listener.run(0.5);
    assert!(!listener.goes_on(Recipe::Brook));
}

#[test]
fn a_dust_devil_is_heard_while_it_is_near() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    listener.around.whirls = vec![aside(6.0)];
    listener.run(0.5);
    assert!(listener.goes_on(Recipe::Grit) && listener.goes_on(Recipe::Gale));
    listener.around.whirls.clear();
    listener.run(0.5);
    assert!(!listener.goes_on(Recipe::Grit) && !listener.goes_on(Recipe::Gale));
}

#[test]
fn a_waterspout_is_heard_while_it_is_about() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    listener.around.waterspouts = vec![aside(120.0)];
    listener.run(0.5);
    assert!(listener.goes_on(Recipe::GreatFall) && listener.goes_on(Recipe::Gale));
    listener.around.waterspouts.clear();
    listener.run(0.5);
    assert!(!listener.goes_on(Recipe::GreatFall) && !listener.goes_on(Recipe::Gale));
}

#[test]
fn a_car_is_heard_as_it_comes_by_and_a_parked_one_is_not() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    // A parked one drops onto its wheels when it is put there, and is lifted
    // when the ground comes.
    for step in 0..24 {
        let height_m = (0.4 - f64::from(step) * 0.035).max(0.0) + f64::from(step / 12) * 5.0;
        let up = aside(0.0).normalize_or(DVec3::Y) * height_m;
        listener.put(5, StandIn::Car, CAR, aside(8.0) + up);
        listener.frame();
    }
    listener.run(1.0);
    assert!(!listener.goes_on(Recipe::EngineLow));
    for step in 0..60 {
        let along = -15.0 + f64::from(step) * 13.0 * FRAME_S;
        listener.put(6, StandIn::Car, CAR, aside(5.0) + DVec3::Y * along);
        listener.frame();
    }
    assert!(listener.goes_on(Recipe::EngineLow));
    assert!(listener.goes_on(Recipe::Tyres));
    // It ends when the car is gone.
    listener.snapshot.entities.clear();
    listener.run(0.2);
    assert_eq!(listener.sound.mixer.going_on().count(), 0);
}

#[test]
fn a_seaplane_at_its_mooring_is_silent_and_one_that_taxies_is_not() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    let size = Vec3::new(11.0, 3.0, 9.0);
    // The wind pushes it about, and the waves lift it.
    for step in 0..240 {
        let t = f64::from(step) * FRAME_S;
        let up = aside(0.0).normalize_or(DVec3::Y) * (t * 2.0).sin();
        listener.put(
            5,
            StandIn::Seaplane,
            size,
            aside(20.0 + 6.0 * (t * 0.4).sin()) + up,
        );
        listener.frame();
    }
    assert!(!listener.goes_on(Recipe::Propeller));
    for step in 0..60 {
        let along_m = 20.0 + f64::from(step) * 8.0 * FRAME_S;
        listener.put(6, StandIn::Seaplane, size, aside(along_m));
        listener.frame();
    }
    assert!(listener.goes_on(Recipe::Propeller));
}

#[test]
fn the_player_hears_their_own_engine_climb() {
    let mut listener = Listener::new(PlayerActivity::Driving);
    listener.around.shut = Shut::Vehicle;
    listener.status.engine_rpm = 900.0;
    listener.run(0.5);
    assert!(listener.goes_on(Recipe::EngineLow) && !listener.goes_on(Recipe::EngineHigh));
    listener.status.engine_rpm = 5_000.0;
    listener.run(0.5);
    assert!(listener.goes_on(Recipe::EngineHigh) && !listener.goes_on(Recipe::EngineLow));
    // A wreck does not run.
    listener.status.vehicle_damage = 1.0;
    listener.run(0.5);
    assert!(!listener.goes_on(Recipe::EngineHigh));
}

#[test]
fn tyres_slide_when_a_car_brakes_hard_and_not_when_it_coasts() {
    let mut listener = Listener::new(PlayerActivity::Driving);
    for (lost_m_s2, slides) in [(2.0_f32, false), (9.0, true)] {
        listener.status.speed_m_s = 25.0;
        listener.frame();
        for _ in 0..15 {
            listener.status.speed_m_s -= lost_m_s2 * FRAME_S as f32;
            listener.frame();
        }
        assert_eq!(listener.goes_on(Recipe::Skid), slides, "{lost_m_s2}");
    }
}

#[test]
fn a_crash_far_off_comes_as_late_as_sound_is_slow() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    listener.run(0.2);
    listener.noises.push(Noise {
        kind: NoiseKind::Horn,
        at: aside(343.0),
        energy_j: 0.0,
    });
    listener.run(0.9);
    assert_eq!(listener.times(Recipe::Horn), 0);
    listener.run(0.3);
    assert_eq!(listener.times(Recipe::Horn), 1);
}

#[test]
fn a_horn_near_by_is_put_in_words_with_its_side() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    listener.run(0.2);
    listener.noises.push(Noise {
        kind: NoiseKind::Horn,
        at: here() + DVec3::X * 12.0,
        energy_j: 0.0,
    });
    listener.run(0.3);
    let captions = listener.sound.captions();
    assert!(
        captions.iter().any(|line| line.contains("to the right")),
        "{captions:?}"
    );
    listener.run(4.0);
    assert!(listener.sound.captions().is_empty());
}

#[test]
fn the_air_sounds_like_its_weather() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    listener.run(0.3);
    assert!(!listener.goes_on(Recipe::Rain));
    listener.status.weather.rain_mm_h = 6.0;
    listener.status.weather.wind_east_m_s = 9.0;
    listener.run(0.5);
    assert!(listener.goes_on(Recipe::Rain) && listener.goes_on(Recipe::Wind));
    assert!(!listener.goes_on(Recipe::RainOnRoof));
    listener.around.shut = Shut::Vehicle;
    listener.run(0.5);
    assert!(listener.goes_on(Recipe::RainOnRoof));
    // Under water there is no weather.
    listener.status.activity = PlayerActivity::Diving;
    listener.around.shut = Shut::Water;
    listener.run(0.5);
    assert!(listener.goes_on(Recipe::Underwater) && !listener.goes_on(Recipe::Rain));
}

#[test]
fn a_storm_thunders_about_as_often_as_it_strikes() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    listener.status.weather.lightning_per_min = 3.0;
    listener.run(600.0);
    let times = listener.times(Recipe::ThunderNear) + listener.times(Recipe::ThunderFar);
    assert!((15..=45).contains(&times), "{times} in ten minutes");
}

#[test]
fn fireworks_are_heard_while_they_are_let_off() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    listener.run(20.0);
    assert_eq!(listener.times(Recipe::Firework), 0);
    listener.status.has_fireworks = true;
    listener.run(60.0);
    let times = listener.times(Recipe::Firework);
    assert!((30..90).contains(&times), "{times} in a minute");
}

#[test]
fn a_church_strikes_the_hour_by_day_only() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    listener.around.bells = vec![aside(120.0)];
    listener.hour = 14.99;
    listener.run(40.0);
    assert_eq!(listener.times(Recipe::Bell), 0);
    listener.hour = 15.0;
    listener.run(60.0);
    assert_eq!(listener.times(Recipe::Bell), 3);
    // It does not strike when the clock is set, nor at night.
    for (before, after) in [(15.0, 18.0), (22.99, 23.0)] {
        listener.hour = before;
        listener.run(1.0);
        listener.hour = after;
        listener.run(60.0);
        assert_eq!(listener.times(Recipe::Bell), 3, "{after}");
    }
}

#[test]
fn an_airliner_is_heard_as_it_passes_over() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    listener.run(1.0);
    assert!(!listener.goes_on(Recipe::Airliner));
    let up = here().normalize_or(DVec3::Y);
    listener.airliners = vec![(7, AirSort::Airliner, here() + up * 2_500.0)];
    listener.run(2.0);
    assert!(listener.goes_on(Recipe::Airliner));
    listener.airliners.clear();
    listener.run(2.0);
    assert!(!listener.goes_on(Recipe::Airliner));
    listener.show_planes = vec![(2, here() + up * 300.0)];
    listener.run(2.0);
    assert!(listener.goes_on(Recipe::Propeller));
}

#[test]
fn waves_break_on_a_beach_and_not_on_a_still_day() {
    for (wave_height_m, breaks) in [(0.05, false), (1.2, true)] {
        let mut listener = Listener::new(PlayerActivity::OnFoot);
        listener.around.shore = vec![aside(40.0), aside(-60.0)];
        listener.around.sea_m = 40.0;
        listener.status.wave_height_m = wave_height_m;
        listener.run(60.0);
        let times = listener.times(Recipe::Breaker);
        assert_eq!((8..=12).contains(&times), breaks, "{times}");
    }
}

#[test]
fn crickets_sing_at_night_and_birds_by_day() {
    for (sun_rad, crickets) in [(0.2, false), (-0.5, true)] {
        let mut listener = Listener::new(PlayerActivity::OnFoot);
        listener.sun_rad = sun_rad;
        listener.around.trees = (1..12).map(|tree| aside(f64::from(tree) * 4.0)).collect();
        listener.run(60.0);
        assert_eq!(listener.goes_on(Recipe::Crickets), crickets);
        assert_eq!(listener.times(Recipe::Songbird) == 0, crickets);
    }
}

#[test]
fn tree_frogs_call_on_a_wet_night() {
    for (sun_rad, wetness, frogs) in [(-0.5, 0.8, true), (-0.5, 0.0, false), (0.2, 0.8, false)] {
        let mut listener = Listener::new(PlayerActivity::OnFoot);
        listener.sun_rad = sun_rad;
        listener.status.weather.wetness = wetness;
        listener.around.trees = vec![aside(9.0)];
        listener.run(10.0);
        assert_eq!(listener.goes_on(Recipe::Frogs), frogs);
    }
}

#[test]
fn a_ride_climbs_with_a_clatter_and_drops_with_screams() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    let up = here().normalize_or(DVec3::Y);
    let mut height_m = 2.0;
    for _ in 0..90 {
        height_m += 1.5 * FRAME_S;
        listener.rides = vec![Ride::Train(aside(20.0) + up * height_m)];
        listener.frame();
    }
    assert!(listener.goes_on(Recipe::Lift));
    assert_eq!(listener.times(Recipe::Screams), 0);
    for _ in 0..20 {
        height_m -= 9.0 * FRAME_S;
        listener.rides = vec![Ride::Train(aside(20.0) + up * height_m)];
        listener.frame();
    }
    assert!(listener.goes_on(Recipe::Coaster) && !listener.goes_on(Recipe::Lift));
    assert_eq!(listener.times(Recipe::Screams), 1);
}

#[test]
fn an_organ_plays_while_there_is_power() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    listener.fixed = vec![FixedSound {
        recipe: Recipe::Organ,
        at: Geodetic::from_ecef(aside(15.0)),
        hours: (10.0, 22.0),
    }];
    listener.run(0.5);
    assert!(listener.goes_on(Recipe::Organ));
    listener.status.power_on = false;
    listener.run(0.5);
    assert!(!listener.goes_on(Recipe::Organ));
}

#[test]
fn a_crowd_murmurs_and_walks() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    let man = Vec3::new(0.5, 1.8, 0.3);
    for step in 0..90 {
        let along = f64::from(step) * 1.4 * FRAME_S;
        for id in 0..8 {
            let off = 3.0 + id as f64;
            listener.put(10 + id, StandIn::Person, man, aside(off) + DVec3::Y * along);
        }
        listener.frame();
    }
    assert!(listener.goes_on(Recipe::Murmur));
    assert!(listener.times(Recipe::StepPaving) >= 16);
}

#[test]
fn for_one_ear_everything_is_in_the_middle_and_as_loud() {
    let heard = |mono: bool| {
        let mut listener = Listener::new(PlayerActivity::OnFoot);
        listener.sound = WorldSound::new(Hearing {
            mono,
            ..Hearing::default()
        });
        listener.around.shore = Vec::new();
        listener.fixed = vec![FixedSound {
            recipe: Recipe::Organ,
            at: Geodetic::from_ecef(aside(15.0)),
            hours: (0.0, 24.0),
        }];
        listener.run(0.5);
        listener.sound.mixer.held.clone()
    };
    let (both, one) = (heard(false), heard(true));
    assert_eq!(both.len(), 1);
    assert_eq!(both[0].gain, one[0].gain);
    assert!(both[0].position.is_some() && one[0].position.is_none());
}

#[test]
fn a_driver_turns_the_dial_and_hears_what_everyone_else_does() {
    let mut listener = Listener::new(PlayerActivity::Driving);
    listener.around.shut = Shut::Vehicle;
    let mut tuned = Vec::new();
    for _ in 0..6 {
        listener.sound.turn_dial(1);
        listener.run(0.5);
        let shown = listener.sound.captions();
        assert!(shown[0].starts_with("Radio: "), "{shown:?}");
        tuned.extend(listener.sound.mixer.stations());
    }
    // Every station once, and off once.
    tuned.sort_by_key(|(_, station)| *station);
    let stations: Vec<_> = tuned.iter().map(|(_, station)| *station).collect();
    assert_eq!(stations, ow_sound::Station::ALL);
    // It is told by what turns it on the device in use.
    let named = [None, Some("Radio".to_owned())];
    listener.sound.call_dial_keys(Some(named));
    let shown = listener.sound.captions();
    assert!(shown[0].ends_with("(Radio turns the dial)"), "{shown:?}");
    // It goes on with nothing shown, and stops when they get out.
    listener.sound.turn_dial(1);
    listener.run(6.0);
    let shown = listener.sound.captions();
    assert!(shown.iter().all(|line| !line.starts_with("Radio: ")));
    listener.status.activity = PlayerActivity::OnFoot;
    listener.run(0.2);
    assert!(listener.sound.mixer.stations().is_empty());
}

#[test]
fn whoever_plays_on_the_street_is_heard_near_by_and_not_far_off() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    let person = Vec3::new(0.5, 1.8, 0.3);
    let heard = |listener: &Listener| listener.sound.mixer.stations();
    listener.put(4, StandIn::Strumming, person, aside(90.0));
    listener.run(0.3);
    assert!(heard(&listener).is_empty());
    listener.put(4, StandIn::Strumming, person, aside(6.0));
    listener.put(5, StandIn::Strumming, person, aside(30.0));
    listener.run(0.3);
    let stations = heard(&listener);
    assert_eq!(stations.len(), 1, "the nearer of two");
    assert_eq!(stations[0].1, ow_sound::Station::Street);
    listener.put(6, StandIn::Drumming, person, aside(40.0));
    listener.run(0.3);
    let stations = heard(&listener);
    assert_eq!(
        stations[0].1,
        ow_sound::Station::Drums,
        "a parade is louder"
    );
    listener.snapshot.entities.clear();
    listener.run(0.3);
    assert!(heard(&listener).is_empty());
}

#[test]
fn whoever_rides_along_hears_the_car_they_are_in() {
    let sounds = |activity: PlayerActivity| {
        let mut listener = Listener::new(activity);
        for step in 0..30 {
            let along = f64::from(step) * 12.0 * FRAME_S;
            listener.put(1, StandIn::Car, CAR, here() + DVec3::Y * along);
            listener.frame();
        }
        listener.sound.mixer.going_on().count()
    };
    let without = sounds(PlayerActivity::OnTrain);
    assert!(sounds(PlayerActivity::Passenger) > without);
}

#[test]
fn a_radio_goes_by_with_its_car_and_not_with_a_parked_one() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    let mut heard = 0;
    for id in 10..30 {
        listener.snapshot.entities.clear();
        listener.put(id, StandIn::Car, CAR, aside(5.0));
        listener.run(0.3);
        assert!(listener.sound.mixer.stations().is_empty());
        for step in 0..30 {
            let along = f64::from(step) * 12.0 * FRAME_S;
            listener.put(id, StandIn::Car, CAR, aside(5.0) + DVec3::Y * along);
            listener.frame();
        }
        heard += listener.sound.mixer.stations().len();
    }
    assert!((6..20).contains(&heard), "{heard} of 20");
}

#[test]
fn a_garbage_trucks_arm_is_heard_while_it_works() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    let truck = Vec3::new(1.2, 1.6, 4.2);
    listener.put(5, StandIn::GarbageTruck, truck, aside(12.0));
    listener.run(1.0);
    assert!(!listener.goes_on(Recipe::Hydraulics));
    listener.put(5, StandIn::GarbageTruckTipping, truck, aside(12.0));
    listener.run(1.0);
    assert!(listener.goes_on(Recipe::Hydraulics));
    assert!(listener.goes_on(Recipe::Diesel));
}

#[test]
fn a_flock_that_goes_up_claps_its_wings_once() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    listener.run(1.0);
    listener.flocks_up = vec![aside(6.0)];
    listener.frame();
    listener.flocks_up.clear();
    listener.run(1.0);
    assert_eq!(listener.times(Recipe::WingClaps), 1);
}

/// A world with a mod whose organ plays on and on at one place and whose bell
/// rings there every ten seconds, with all its files here.
fn organ_and_bell() -> ModsHere {
    use ow_mods::{FileDigest, Things};
    use ow_session::{FileShown, ModShown};
    let at = Geodetic::from_ecef(aside(10.0));
    let text = format!(
        "file organ.wav an organ\nfile bell.wav a bell\nfile long.wav\n\
         model post\npiece box 0 1 0 1 1 1 1 1 1\nend model\n\
         place fair post {} {} 0\n\
         sound fair organ.wav 40\nsound fair bell.wav 60 every 10\n",
        at.latitude_rad.to_degrees(),
        at.longitude_rad.to_degrees(),
    );
    let files = [Recipe::Tick, Recipe::Door, Recipe::Horn].map(|recipe| recipe.wav());
    let mut mods = ModsHere {
        mods: vec![ModShown {
            things: Things::parse(&text).unwrap(),
            files: (files.iter())
                .map(|bytes| FileShown {
                    bytes: bytes.len() as u32,
                    digest: FileDigest::of(bytes),
                })
                .collect(),
            ..ModShown::default()
        }],
        count: 1,
        feet: [(0, at.height_m)].into(),
        ..ModsHere::default()
    };
    mods.files.turn_to(&mods.mods);
    while mods.files.here() < files.len() {
        for ask in mods.files.asks(0.0) {
            let mut parts = files[ask.file as usize].chunks(ow_session::FILE_PART_BYTES);
            let part = parts.nth(ask.part as usize).unwrap();
            mods.files.take(ask.file, ask.part, part).unwrap();
        }
    }
    mods
}

#[test]
fn what_a_mod_brings_is_heard_at_its_place_and_ends_with_it() {
    use super::brought::Key;
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    listener.mods = Some(organ_and_bell());
    listener.run(0.5);
    let sounding = |listener: &Listener| listener.sound.mixer.brought.sounding();
    let told = |listener: &Listener, words: &str| {
        let captions = listener.sound.captions();
        captions.iter().any(|it| it.starts_with(words))
    };
    // It is told of in the words of the mod.
    assert_eq!(sounding(&listener), [Key::On(0)]);
    assert!(told(&listener, "[an organ") && told(&listener, "[a bell"));

    // The bell comes round again, for whoever is there at the time.
    listener.run(4.0);
    assert!(!told(&listener, "[a bell"));
    listener.seconds = 1_009.9;
    listener.run(0.3);
    assert!(told(&listener, "[a bell"));

    // A place that is broken down is silent, and so is another world.
    listener.quiet.insert(0);
    listener.run(0.2);
    assert!(!sounding(&listener).contains(&Key::On(0)));
    listener.mods = Some(ModsHere {
        count: 2,
        ..ModsHere::default()
    });
    listener.run(0.2);
    assert!(sounding(&listener).is_empty());
    assert_eq!(listener.sound.mixer.brought.decoded(), 0);
}

#[test]
fn a_script_cannot_fill_the_ears_with_sounds() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    listener.mods = Some(organ_and_bell());
    for _ in 0..100 {
        for place in [None, Some(0), Some(7)] {
            listener.played_by_mods.push(ModSound {
                file: 2,
                place,
                within_m: 40.0,
            });
        }
        // One of a file that there is not.
        listener.played_by_mods.push(ModSound {
            file: 99,
            place: None,
            within_m: 40.0,
        });
        listener.frame();
        assert!(listener.sound.mixer.brought.sounding().len() <= 17);
    }
    assert!(!listener.sound.mixer.brought.sounding().is_empty());
}

const MAN: Vec3 = Vec3::new(0.5, 1.8, 0.3);

#[test]
fn a_house_creaks_and_then_comes_down() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    let noise = |kind: NoiseKind, energy_j: f32| Noise {
        kind,
        at: aside(20.0),
        energy_j,
    };
    listener.noises = vec![noise(NoiseKind::Creak, 0.0)];
    listener.run(0.5);
    assert_eq!(listener.times(Recipe::Creak), 1);
    let wood = NoiseKind::Broke(ow_destruction::Material::Wood);
    listener.noises = vec![noise(wood, 3.0e6)];
    listener.run(0.5);
    assert_eq!(listener.times(Recipe::Collapse), 1);
}

#[test]
fn a_house_is_heard_to_fall_in_the_hardest_earthquake() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    listener.status.shaking_m_s = 6.0;
    listener.run(3.0);
    listener.noises = vec![Noise {
        kind: NoiseKind::Broke(ow_destruction::Material::Wood),
        at: aside(25.0),
        energy_j: 6.0e5,
    }];
    listener.run(0.5);
    assert!(listener.goes_on(Recipe::Quake));
    let mut played = listener.sound.mixer.played.iter();
    let fell = played.find(|(recipe, _)| *recipe == Recipe::Collapse);
    assert!(fell.is_some_and(|(_, gain)| *gain > 0.3), "{fell:?}");
}

#[test]
fn a_bumper_scrapes_only_while_the_car_goes() {
    use ow_vehicles::{Held, Parts, car_part};
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    let goes = |listener: &mut Listener, by_m: f64| {
        for step in 0..60 {
            // Up and away: down would be into the sea.
            let along = DVec3::Y * (f64::from(step) * FRAME_S * -by_m);
            listener.put(5, StandIn::Car, CAR, aside(8.0) + along);
            listener.alter(5, |car| {
                if let Appearance::Figure { dents, .. } = &mut car.appearance {
                    let parts = Parts::WHOLE.with(car_part::REAR_BUMPER, Held::Loose);
                    *dents = dents.with_parts(parts);
                }
            });
            listener.frame();
        }
    };
    goes(&mut listener, 9.0);
    assert!(listener.goes_on(Recipe::Scrape));
    assert!(!listener.goes_on(Recipe::Clatter));
    listener.run(1.5);
    assert!(!listener.goes_on(Recipe::Scrape));
}

#[test]
fn a_truck_beeps_backwards_and_a_car_does_not() {
    use ow_math::Quat;
    let truck = [ow_vehicles::CarKind::BoxTruck, ow_vehicles::CarKind::Saloon];
    for (kind, beeps) in truck.into_iter().zip([true, false]) {
        for ahead in [false, true] {
            let mut listener = Listener::new(PlayerActivity::OnFoot);
            let rules = kind.rules(&ow_vehicles::CarRules::default());
            let size = Vec3::new(
                rules.width_m as f32,
                rules.height_m as f32,
                rules.length_m as f32,
            );
            // It faces the way it goes, or the other.
            let facing = Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
            let way = if ahead { 1.0 } else { -1.0 };
            for step in 0..60 {
                let along = DVec3::Y * (f64::from(step) * FRAME_S * 2.0 * way);
                listener.put(5, StandIn::Car, size, aside(8.0) + along);
                listener.alter(5, |car| car.transform.rotation = facing);
                listener.frame();
            }
            assert_eq!(listener.goes_on(Recipe::Backing), beeps && !ahead);
        }
    }
}

#[test]
fn a_car_that_sinks_bubbles_for_a_while_and_is_still() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    listener.status.sea_level_m = 20.0;
    listener.put(5, StandIn::Car, CAR, aside(8.0));
    listener.run(3.0);
    assert!(listener.goes_on(Recipe::Bubbles) && !listener.goes_on(Recipe::EngineLow));
    listener.run(26.0);
    assert!(!listener.goes_on(Recipe::Bubbles));
}

#[test]
fn what_people_do_with_their_bodies_is_heard_as_they_begin() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    for id in [1, 6] {
        listener.put(id, StandIn::Person, MAN, aside(3.0 * (id - 1) as f64));
    }
    listener.run(0.2);
    for (kind, recipe, times) in [
        (StandIn::Striking, Recipe::Whoosh, 2),
        (StandIn::Rolling, Recipe::Rustle, 2),
        (StandIn::Hanging, Recipe::Rustle, 4),
    ] {
        for id in [1, 6] {
            listener.put(id, kind, MAN, aside(3.0 * (id - 1) as f64));
        }
        listener.run(0.4);
        assert_eq!(listener.times(recipe), times, "{kind:?}");
    }
    assert!(!listener.goes_on(Recipe::Scuff));
    listener.status.speed_m_s = 5.0;
    listener.put(1, StandIn::Sliding, MAN, here());
    listener.run(0.4);
    assert!(listener.goes_on(Recipe::Scuff));
}

#[test]
fn low_steps_are_soft() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    let mut gain_of = |kind: StandIn| {
        listener.put(1, kind, MAN, here());
        listener.run(0.2);
        listener.status.footsteps += 1;
        listener.run(0.2);
        listener.sound.mixer.played.last().unwrap().1
    };
    let upright = gain_of(StandIn::Person);
    assert!(gain_of(StandIn::Crouching) < upright * 0.6);
}

#[test]
fn two_who_stand_together_talk_and_one_alone_does_not() {
    let said = |apart_m: f64| {
        let mut listener = Listener::new(PlayerActivity::OnFoot);
        listener.put(5, StandIn::Person, MAN, aside(4.0));
        listener.put(6, StandIn::Person, MAN, aside(4.0 + apart_m));
        listener.run(40.0);
        listener.times(Recipe::Talk) + listener.times(Recipe::Ask)
    };
    let times = said(1.15);
    assert!((6..18).contains(&times), "{times}");
    assert_eq!(said(6.0), 0);
}

#[test]
fn whoever_speaks_to_the_player_has_a_voice_of_their_own() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    listener.put(5, StandIn::Person, MAN, aside(1.5));
    listener.noises = vec![Noise {
        kind: NoiseKind::Asks,
        at: aside(1.5),
        energy_j: 0.0,
    }];
    listener.run(0.4);
    assert_eq!(listener.times(Recipe::Ask), 1);
}

#[test]
fn a_gale_howls_round_houses_and_a_breeze_does_not() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    listener.status.weather.wind_east_m_s = 6.0;
    listener.run(0.5);
    assert!(!listener.goes_on(Recipe::Gale));
    listener.status.weather.wind_east_m_s = 19.0;
    listener.run(0.5);
    assert!(listener.goes_on(Recipe::Gale));
}

#[test]
fn the_edge_of_a_wave_is_heard_while_it_moves() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    for (speed_m_s, heard) in [(1.6, true), (0.0, false), (-0.7, true)] {
        listener.around.run_up = Some((aside(3.0), speed_m_s));
        listener.run(0.5);
        assert_eq!(listener.goes_on(Recipe::Swash), heard, "{speed_m_s}");
    }
}

#[test]
fn a_skateboard_rolls_and_does_not_tick_like_a_bicycle() {
    let mut listener = Listener::new(PlayerActivity::Riding);
    listener.status.speed_m_s = 4.0;
    listener.put(1, StandIn::Bike, Vec3::new(0.2, 0.12, 0.8), here());
    listener.run(0.5);
    assert!(listener.goes_on(Recipe::Rolling) && !listener.goes_on(Recipe::Freewheel));
}

/// Has something go past the player at a speed in metres per second, for so many seconds.
fn goes_by(listener: &mut Listener, (kind, size): (StandIn, Vec3), speed_m_s: f64, seconds: f64) {
    let frames = (seconds / FRAME_S) as u32;
    for frame in 0..frames {
        let along = (f64::from(frame) * FRAME_S - seconds * 0.5) * speed_m_s;
        listener.put(8, kind, size, aside(5.0) + DVec3::Y * along);
        listener.frame();
    }
}

#[test]
fn a_dirt_bike_barks_a_kayak_dips_and_a_trailer_knocks_and_has_no_radio() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    goes_by(
        &mut listener,
        (StandIn::Bike, Vec3::new(0.8, 1.6, 2.1)),
        12.0,
        2.0,
    );
    assert!(listener.goes_on(Recipe::DirtBike) && !listener.goes_on(Recipe::Motorcycle));
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    goes_by(
        &mut listener,
        (StandIn::Kayak, Vec3::new(0.6, 1.0, 3.0)),
        1.5,
        10.0,
    );
    // Fifteen metres, a stroke every two.
    let dips = listener.times(Recipe::Paddle);
    assert!((5..=8).contains(&dips), "{dips} strokes");
    let trailer = ow_vehicles::CarKind::Trailer.size_m(CAR);
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    goes_by(&mut listener, (StandIn::Car, trailer), 12.0, 2.0);
    assert!(listener.goes_on(Recipe::Clatter) && listener.goes_on(Recipe::Tyres));
    assert!(!listener.goes_on(Recipe::EngineLow) && !listener.goes_on(Recipe::EngineHigh));
    assert_eq!(listener.sound.mixer.stations().len(), 0);
}

#[test]
fn whoever_paddles_or_rides_a_dirt_bike_hears_themselves() {
    for (activity, kind, size, recipe) in [
        (
            PlayerActivity::Kayaking,
            StandIn::Kayak,
            Vec3::new(0.6, 1.0, 3.0),
            Recipe::Paddle,
        ),
        (
            PlayerActivity::Paddling,
            StandIn::Paddleboard,
            Vec3::new(0.8, 1.8, 3.2),
            Recipe::Paddle,
        ),
        (
            PlayerActivity::Riding,
            StandIn::Bike,
            Vec3::new(0.8, 1.6, 2.1),
            Recipe::DirtBike,
        ),
    ] {
        let mut listener = Listener::new(activity);
        listener.put(1, kind, size, here());
        listener.run(3.0);
        assert_eq!(listener.times(Recipe::Paddle), 0, "{activity:?} at rest");
        listener.status.speed_m_s = 1.5;
        listener.run(6.0);
        assert!(
            listener.times(recipe) >= 3 || listener.goes_on(recipe),
            "{activity:?}"
        );
    }
}

#[test]
fn mud_is_heard_while_it_spreads_and_not_as_it_lies() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    let mud = |length_m: f32| Vec3::new(8.0, 0.3, length_m);
    listener.put(4, StandIn::Mud, mud(3.0), aside(12.0));
    listener.run(1.0);
    assert!(!listener.goes_on(Recipe::Mudflow));
    for step in 0..30 {
        listener.put(4, StandIn::Mud, mud(3.0 + step as f32 * 0.1), aside(12.0));
        listener.run(0.2);
    }
    assert!(listener.goes_on(Recipe::Mudflow));
    listener.run(3.0);
    assert!(!listener.goes_on(Recipe::Mudflow));
}

#[test]
fn a_swimmer_in_trouble_calls_a_police_car_has_a_radio_and_a_parrot_is_no_owl() {
    for (kind, size, color, by_day, recipe) in [
        (StandIn::Struggling, Vec3::ONE, [0.5; 4], true, Recipe::Help),
        (
            StandIn::PoliceCarThere,
            CAR,
            [0.1, 0.1, 0.1, 1.0],
            true,
            Recipe::PoliceRadio,
        ),
        (
            StandIn::Bird,
            Vec3::new(0.58, 0.2, 0.5),
            [0.7, 0.03, 0.02, 1.0],
            false,
            Recipe::Parrot,
        ),
        (
            StandIn::Bird,
            Vec3::new(0.58, 0.2, 0.5),
            [0.02, 0.2, 0.62, 1.0],
            true,
            Recipe::Parrot,
        ),
    ] {
        let mut listener = Listener::new(PlayerActivity::OnFoot);
        listener.sun_rad = if by_day { 1.0 } else { -0.5 };
        listener.put(11, kind, size, aside(6.0));
        listener.alter(11, |entity| {
            if let Appearance::Figure { color: held, .. } = &mut entity.appearance {
                *held = color;
            }
        });
        listener.run(120.0);
        let calls = listener.times(recipe);
        assert!(
            (2..=40).contains(&calls),
            "{recipe:?}: {calls} in two minutes"
        );
        for other in [Recipe::Hoot, Recipe::Parakeets] {
            assert_eq!(listener.times(other), 0, "{other:?}");
        }
    }
}

#[test]
fn a_crab_scuttles_once_a_picture_clicks_and_rain_runs_along_the_kerbs() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    listener.crabs_off = vec![aside(3.0)];
    listener.frame();
    listener.crabs_off.clear();
    listener.sound.takes_picture();
    listener.run(1.0);
    assert_eq!(listener.times(Recipe::Scuttle), 1);
    assert_eq!(listener.times(Recipe::Shutter), 1);
    listener.status.weather.rain_mm_h = 12.0;
    listener.run(0.5);
    assert!(listener.goes_on(Recipe::Brook));
    listener.around.underfoot = Underfoot::Sand;
    listener.run(0.5);
    assert!(!listener.goes_on(Recipe::Brook));
}

#[test]
fn whoever_is_filmed_is_heard_from_the_camera_as_one_of_the_others() {
    let film = |pace: f32| Some(Filmed { pace, runs: true });
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    listener.film = film(1.0);
    // Their engine runs from the first frame of the shot, though the car stands.
    listener.put(1, StandIn::Car, CAR, aside(6.0));
    listener.run(0.2);
    assert!(listener.goes_on(Recipe::EngineLow));
    // A splash beside the camera is not the player's own.
    listener.noises.push(Noise {
        kind: NoiseKind::Splash,
        at: aside(1.0),
        energy_j: 0.0,
    });
    listener.run(0.2);
    assert_eq!(listener.times(Recipe::Splash), 1);
    // At half the pace all is an octave lower.
    let pitch = |listener: &Listener| {
        let held = listener.sound.mixer.held.iter();
        held.map(|desc| desc.pitch).fold(0.0, f32::max)
    };
    let usual = pitch(&listener);
    listener.film = film(0.5);
    listener.run(0.2);
    assert!((pitch(&listener) - usual * 0.5).abs() < 0.05);
    assert_eq!(listener.sound.mixer.stations().len(), 0);
    // A picture that stands still is silent.
    listener.film = film(0.0);
    listener.run(0.5);
    assert_eq!(listener.audio.active_voices(), 0);
}

#[test]
fn a_film_is_written_with_as_much_sound_as_it_is_long_and_nothing_comes_late() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    listener.run(0.2);
    listener.put(1, StandIn::Car, CAR, aside(6.0));
    let mut film = FilmSound::new(&mut listener.audio, &listener.sound).unwrap();
    let status = listener.status.clone();
    let around = Around::default();
    let mut scene = SoundScene {
        snapshot: &listener.snapshot,
        status: &status,
        own: NetId(1),
        ear: Transform::from_translation(here()),
        seconds: 100.0,
        elapsed_s: 0.0,
        noises: &[],
        around: &around,
        rides: &[],
        fixed: &[],
        fireworks_from: None,
        airliners: &[],
        show_planes: &[],
        flocks_up: &[],
        crabs_off: &[],
        small_calls: &[],
        sun_rad: 1.0,
        hour: 12.0,
        film: Some(Filmed {
            pace: 1.0,
            runs: true,
        }),
        from_mods: None,
    };
    film.get_ready(&[]);
    for frame in 0..24 {
        film.cut();
        let heard = film.frame(&scene, Vec3::ZERO, FILM_SOUND_HZ / 24);
        assert_eq!(heard.len(), 8_000);
        // Every sound of it is there in its first frame.
        assert!(film.goes_on(Recipe::EngineLow), "frame {frame}");
        scene.elapsed_s = 1.0 / 24.0;
        scene.seconds += scene.elapsed_s;
    }
    assert_eq!(
        listener.audio.active_voices(),
        0,
        "nobody hears it meanwhile"
    );
}

/// A cave that goes 24 m off to the side, with somebody `in_m` metres in it.
fn cave(in_m: Option<f64>, has_floor: bool) -> ow_terrain::CaveNear {
    let out_m = in_m.map_or(8.0, |in_m| -in_m);
    ow_terrain::CaveNear {
        mouth: Geodetic::from_ecef(aside(out_m)),
        end: Geodetic::from_ecef(aside(out_m + 24.0)),
        long_m: 24.0,
        mouth_m: [4.0, 3.0],
        in_m,
        is_shut: true,
        has_floor,
    }
}

/// How loud something that goes on was last asked to be.
fn gain_of(listener: &mut Listener, recipe: Recipe) -> f32 {
    listener.run(0.5);
    assert!(listener.goes_on(recipe), "{recipe:?}");
    let levels = listener.sound.mixer.levels();
    let found = levels.into_iter().find(|(other, _)| *other == recipe);
    found.map_or(f32::NEG_INFINITY, |(_, level_db)| level_db)
}

#[test]
fn rain_and_what_is_outside_are_left_behind_in_a_cave() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    listener.status.weather.rain_mm_h = 6.0;
    let open_db = gain_of(&mut listener, Recipe::Rain);
    listener.around.cave = Some(cave(Some(3.0), true));
    let mouth_db = gain_of(&mut listener, Recipe::Rain);
    listener.around.cave = Some(cave(Some(20.0), true));
    let deep_db = gain_of(&mut listener, Recipe::Rain);
    assert!(open_db > mouth_db + 2.0 && mouth_db > deep_db + 10.0);
    // What is in the cave as well is as clear as ever.
    let around = &listener.around;
    assert!(around.rock_takes(aside(2.0)).is_none());
    let outside = around.rock_takes(aside(-60.0)).unwrap();
    assert!(outside.0 > 10.0 && outside.1 < 2_000.0, "{outside:?}");
}

#[test]
fn a_cave_drips_and_moans_and_the_sea_slams_in_one_by_the_shore() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    listener.around.cave = Some(cave(Some(12.0), true));
    listener.run(40.0);
    let dry = listener.times(Recipe::Drip);
    assert!((3..25).contains(&dry), "{dry}");
    assert!(!listener.goes_on(Recipe::Moan));
    assert_eq!(listener.times(Recipe::Surge), 0);
    listener.status.weather.wetness = 1.0;
    listener.status.weather.wind_east_m_s = 9.0;
    listener.run(40.0);
    assert!(listener.times(Recipe::Drip) - dry > dry);
    assert!(listener.goes_on(Recipe::Moan));
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    listener.around.cave = Some(cave(None, false));
    listener.around.sea_m = 10.0;
    listener.status.wave_height_m = 1.0;
    listener.run(45.0);
    let slams = listener.times(Recipe::Surge);
    assert!((3..=5).contains(&slams), "{slams}");
}

#[test]
fn a_front_is_heard_before_it_is_here_and_from_where_it_comes() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    listener.run(0.5);
    assert!(!listener.goes_on(Recipe::Downpour));
    let to = |front_m: f64| {
        ow_weather::Horizon::along(0.0, move |toward_m| {
            (if toward_m > front_m { 20.0 } else { 0.0 }, 0.0)
        })
    };
    listener.status.weather.horizon = to(20_000.0);
    listener.run(0.5);
    assert!(!listener.goes_on(Recipe::Downpour), "it is far off");
    listener.status.weather.horizon = to(1_000.0);
    listener.run(0.5);
    assert!(listener.goes_on(Recipe::Downpour));
    // It rains as hard here now.
    listener.status.weather.horizon = to(-40_000.0);
    listener.status.weather.rain_mm_h = 20.0;
    listener.run(0.5);
    assert!(!listener.goes_on(Recipe::Downpour) && listener.goes_on(Recipe::Rain));
}

#[test]
fn dust_hisses_in_a_dry_gale_and_cicadas_call_on_hot_days_by_trees() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    listener.around.trees = vec![aside(6.0); 12];
    listener.run(0.5);
    assert!(!listener.goes_on(Recipe::Grit) && !listener.goes_on(Recipe::Cicadas));
    listener.status.weather.temperature_c = 33.0;
    listener.run(0.5);
    assert!(listener.goes_on(Recipe::Cicadas));
    listener.sun_rad = -0.3;
    listener.run(0.5);
    assert!(!listener.goes_on(Recipe::Cicadas));
    listener.around.trees.clear();
    listener.status.weather.gust_m_s = 22.0;
    listener.status.weather.humidity = 0.15;
    listener.run(0.5);
    assert!(listener.goes_on(Recipe::Grit));
}

#[test]
fn a_flat_tyre_slaps_and_a_car_that_broke_down_steams_and_does_not_start() {
    let mut listener = Listener::new(PlayerActivity::Driving);
    listener.status.speed_m_s = 8.0;
    listener.run(0.5);
    assert!(!listener.goes_on(Recipe::FlatTyre));
    listener.status.stages = ow_vehicles::with_tyres_flat([0; 3], true);
    listener.run(0.5);
    assert!(listener.goes_on(Recipe::FlatTyre));
    listener.status.speed_m_s = 0.0;
    listener.run(0.5);
    assert!(!listener.goes_on(Recipe::FlatTyre));
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    listener.put(7, StandIn::OpenHood, CAR, aside(6.0));
    listener.run(60.0);
    assert!(listener.goes_on(Recipe::Steam));
    let tries = listener.times(Recipe::Cranking);
    assert!((1..=5).contains(&tries), "{tries}");
}

#[test]
fn machines_hum_while_there_is_power_and_are_not_heard_from_afar() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    listener.around.machines = vec![
        (Prop::DrinksCooler, aside(2.0)),
        (Prop::Bookcase, aside(1.0)),
    ];
    listener.around.placed = vec![(Prop::ArcadeMachine, aside(-3.0))];
    listener.run(0.5);
    assert!(listener.goes_on(Recipe::Compressor) && listener.goes_on(Recipe::Arcade));
    listener.status.power_on = false;
    listener.run(0.5);
    assert!(!listener.goes_on(Recipe::Compressor) && !listener.goes_on(Recipe::Arcade));
    listener.status.power_on = true;
    listener.around.machines = vec![(Prop::DrinksCooler, aside(25.0))];
    listener.run(0.5);
    assert!(!listener.goes_on(Recipe::Compressor));
}

#[test]
fn what_goes_on_at_a_pump_is_played_as_it_was_made_and_what_is_built_is_heard() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    for kind in [NoiseKind::Pump, NoiseKind::Pours, NoiseKind::Charges] {
        listener.noises = vec![Noise {
            kind,
            at: aside(3.0),
            energy_j: 0.0,
        }];
        listener.run(0.2);
    }
    for recipe in [Recipe::FuelPump, Recipe::Pour, Recipe::Charger] {
        assert_eq!(listener.times(recipe), 1, "{recipe:?}");
    }
    listener.sound.builds(true, false);
    listener.sound.builds(false, false);
    listener.run(0.2);
    assert_eq!(listener.times(Recipe::PutDown), 1);
    assert_eq!(listener.times(Recipe::Rustle), 1);
}

/// Has something of a kind go along by the player, at speeds in metres per second that `speed`
/// gives for each frame.
fn rolls_by(
    (listener, gone_m): (&mut Listener, &mut f64),
    kind: StandIn,
    frames: u32,
    speed: impl Fn(u32) -> f64,
) {
    let along = here().normalize_or(DVec3::Y);
    let along = along.cross(aside(1.0) - here()).normalize_or(DVec3::Y);
    for frame in 0..frames {
        listener.put(
            6,
            kind,
            Vec3::new(3.0, 4.0, 18.0),
            aside(6.0) + along * *gone_m,
        );
        listener.frame();
        *gone_m += speed(frame) * FRAME_S;
    }
}

#[test]
fn a_train_squeals_as_it_brakes_and_lets_its_air_go_once_it_stands() {
    for kind in [StandIn::PassengerCar, StandIn::Tram] {
        let (mut listener, mut gone_m) = (Listener::new(PlayerActivity::OnFoot), -4.0);
        // At one speed nothing brakes.
        rolls_by((&mut listener, &mut gone_m), kind, 60, |_| 3.0);
        assert!(listener.goes_on(Recipe::TrainWheels), "{kind:?}");
        assert!(!listener.goes_on(Recipe::BrakeSqueal), "{kind:?}");
        let slows = |frame: u32| (3.0 - f64::from(frame) * FRAME_S).max(0.6);
        rolls_by((&mut listener, &mut gone_m), kind, 60, slows);
        assert!(listener.goes_on(Recipe::BrakeSqueal), "{kind:?}");
        rolls_by((&mut listener, &mut gone_m), kind, 120, |_| 0.0);
        assert!(!listener.goes_on(Recipe::BrakeSqueal), "{kind:?}");
        let hisses = usize::from(kind == StandIn::PassengerCar);
        assert_eq!(listener.times(Recipe::AirBrake), hisses, "{kind:?}");
    }
}

#[test]
fn the_slack_of_a_freight_train_runs_out_once_as_it_sets_off() {
    let (mut listener, mut gone_m) = (Listener::new(PlayerActivity::OnFoot), -4.0);
    rolls_by((&mut listener, &mut gone_m), StandIn::BoxCar, 60, |_| 0.0);
    assert_eq!(listener.times(Recipe::Coupling), 0);
    rolls_by(
        (&mut listener, &mut gone_m),
        StandIn::BoxCar,
        240,
        |frame| f64::from(frame) * FRAME_S * 0.5,
    );
    assert_eq!(listener.times(Recipe::Coupling), 1);
    assert_eq!(listener.times(Recipe::AirBrake), 0);
}

#[test]
fn a_mail_truck_and_the_generator_of_a_food_truck_are_heard() {
    let (mut listener, mut gone_m) = (Listener::new(PlayerActivity::OnFoot), -4.0);
    rolls_by((&mut listener, &mut gone_m), StandIn::MailTruck, 60, |_| {
        6.0
    });
    assert!(listener.goes_on(Recipe::EngineLow));
    let (mut listener, mut gone_m) = (Listener::new(PlayerActivity::OnFoot), -4.0);
    rolls_by((&mut listener, &mut gone_m), StandIn::FoodTruck, 30, |_| {
        0.0
    });
    assert!(listener.goes_on(Recipe::EngineLow));
}

#[test]
fn a_house_has_floors_that_sound_and_take_from_what_is_on_another_storey() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    let frame = LocalFrame::at(Geodetic::from_degrees(34.0, -118.5, 0.0));
    listener.around = Around {
        frame,
        ear: (0.0, 0.0, 11.0),
        blocks: vec![Block {
            corners: vec![(-9.0, -9.0), (9.0, -9.0), (9.0, 9.0), (-9.0, 9.0)],
            height_m: (9.4, 22.0),
            is_a_hall: false,
        }],
        shut: Shut::House,
        underfoot: Underfoot::Floor,
        ..Around::default()
    };
    listener.status.weather.wetness = 0.9;
    listener.run(0.2);
    listener.status.footsteps += 1;
    listener.run(0.5);
    assert_eq!(listener.times(Recipe::StepFloor), 1);
    let up = here().normalize_or(DVec3::Y);
    let mut level_db = |over_m: f64, is_a_hall: bool| {
        listener.around.blocks[0].is_a_hall = is_a_hall;
        listener.around.machines = vec![(Prop::DrinksCooler, aside(4.0) + up * over_m)];
        listener.run(0.2);
        let levels = listener.sound.mixer.levels();
        let found = levels.iter().find(|(it, _)| *it == Recipe::Compressor);
        found.map_or(f32::NEG_INFINITY, |(_, level_db)| *level_db)
    };
    let here_db = level_db(0.0, false);
    assert!(level_db(3.5, false) < here_db - 14.0);
    assert!(level_db(3.5, true) > here_db - 6.0);
}

#[test]
fn a_hearth_burns_without_power_a_washer_works_at_times_and_small_animals_call() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    listener.status.power_on = false;
    listener.around.machines = vec![
        (Prop::Fireplace, aside(2.0)),
        (Prop::WashingMachine, aside(3.0)),
    ];
    listener.run(0.2);
    assert!(listener.goes_on(Recipe::Fire) && !listener.goes_on(Recipe::Washer));
    listener.status.power_on = true;
    let mut washing = 0;
    for _ in 0..60 {
        listener.seconds += 2_700.0;
        listener.frame();
        washing += u32::from(listener.goes_on(Recipe::Washer));
    }
    assert!((5..35).contains(&washing), "{washing}");
    listener.small_calls = vec![SmallCall {
        recipe: Recipe::Ribbit,
        at: aside(4.0),
        pitch: 1.1,
    }];
    listener.frame();
    listener.small_calls.clear();
    listener.run(0.3);
    assert_eq!(listener.times(Recipe::Ribbit), 1);
}

#[test]
fn a_jukebox_plays_one_station_while_there_is_power() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    listener.around.placed = vec![(Prop::Jukebox, aside(5.0))];
    listener.run(0.3);
    let first = listener.sound.mixer.stations();
    assert_eq!(first.len(), 1);
    listener.run(1.0);
    assert_eq!(listener.sound.mixer.stations(), first);
    listener.status.power_on = false;
    listener.run(0.3);
    assert!(listener.sound.mixer.stations().is_empty());
}

#[test]
fn a_building_is_put_down_heavier_than_a_chair() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    listener.sound.builds(true, false);
    listener.run(0.2);
    listener.sound.builds(true, true);
    listener.sound.builds(false, true);
    listener.run(0.2);
    let played = &listener.sound.mixer.played;
    let levels: Vec<f32> = (played.iter().filter(|(it, _)| *it == Recipe::PutDown))
        .map(|(_, level_db)| *level_db)
        .collect();
    assert_eq!(levels.len(), 3);
    assert!(levels[1] > levels[0]);
}

#[test]
fn a_lit_arcade_machine_plays_its_tune_at_times_and_a_dark_one_does_not() {
    for (lit, least) in [(true, 2), (false, 0)] {
        let mut listener = Listener::new(PlayerActivity::OnFoot);
        listener.put(12, StandIn::Bird, Vec3::ONE, aside(4.0));
        listener.alter(12, |entity| {
            entity.appearance = Appearance::Screen {
                size: [0.5, 0.35],
                cells: [u8::from(lit); ow_session::SCREEN_BYTES],
            };
        });
        listener.run(120.0);
        let played = listener.times(Recipe::ArcadeTune);
        assert!((least..=least + 1).contains(&played), "{played}");
    }
}

/// Has something that leans about its own right lie so, in radians, with its front up.
fn lean(listener: &mut Listener, id: u64, prop: Prop, rad: f64) {
    listener.alter(id, |entity| {
        entity.appearance = Appearance::Primitive {
            shape: PrimitiveShape::Prop(prop),
            size: Vec3::ONE,
            color: [0.5, 0.5, 0.5, 1.0],
        };
        let level = LocalFrame::at(Geodetic::from_ecef(here())).orientation();
        entity.transform.rotation = (level * DQuat::from_rotation_x(rad)).as_quat();
    });
}

#[test]
fn a_swing_creaks_as_it_turns_and_a_seesaw_bumps_as_an_end_comes_down() {
    for (most_rad, creaks) in [(0.6, 7..=9), (0.05, 0..=0)] {
        let mut listener = Listener::new(PlayerActivity::OnFoot);
        listener.put(12, StandIn::Bird, Vec3::ONE, aside(4.0));
        // Four times to and fro, each in two and a half seconds.
        for frame in 0..300 {
            let turn = f64::from(frame) * FRAME_S / 2.5 * std::f64::consts::TAU;
            lean(&mut listener, 12, Prop::SwingSeat, most_rad * turn.sin());
            listener.frame();
        }
        let heard = listener.times(Recipe::SwingCreak);
        assert!(creaks.contains(&heard), "{heard} at {most_rad}");
    }
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    listener.put(12, StandIn::Bird, Vec3::ONE, aside(4.0));
    lean(&mut listener, 12, Prop::SeesawPlank, 0.21);
    listener.run(1.0);
    assert_eq!(listener.times(Recipe::Seesaw), 0, "it only lies there");
    for share in [0.5, 0.0, -0.5, -1.0, -1.0, 0.0, 1.0] {
        lean(&mut listener, 12, Prop::SeesawPlank, 0.21 * share);
        listener.run(0.2);
    }
    assert_eq!(listener.times(Recipe::Seesaw), 2);
}

#[test]
fn a_slide_a_tree_and_a_bed_are_heard_by_who_is_on_them() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    listener.run(0.2);
    listener.status.activity = PlayerActivity::OnSlide;
    listener.status.speed_m_s = 3.0;
    listener.run(0.2);
    assert!(listener.goes_on(Recipe::Chute));
    listener.status.activity = PlayerActivity::InTree;
    listener.status.speed_m_s = 0.0;
    listener.run(1.0);
    assert!(!listener.goes_on(Recipe::Chute));
    assert_eq!(listener.times(Recipe::Boughs), 1);
    listener.status.activity = PlayerActivity::Sleeping;
    listener.run(21.0);
    assert_eq!(listener.times(Recipe::Boughs), 2);
    assert!((3..=5).contains(&listener.times(Recipe::Snore)));
}

#[test]
fn somebody_else_climbs_a_tree_goes_down_a_slide_swims_and_sleeps() {
    let size = Vec3::new(0.5, 1.8, 0.3);
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    listener.around.trees = vec![aside(6.0)];
    for kind in [StandIn::Person, StandIn::Climbing] {
        listener.put(12, kind, size, aside(5.0));
        listener.run(0.3);
    }
    assert_eq!(listener.times(Recipe::Boughs), 1);
    for (id, kind, slides, strokes) in [
        (13, StandIn::GoingDown, true, 0),
        (14, StandIn::Swimming, false, 3),
    ] {
        for frame in 0..90 {
            let gone_m = f64::from(frame) * FRAME_S * 1.5;
            listener.put(id, kind, size, aside(4.0 + gone_m));
            listener.frame();
        }
        assert_eq!(listener.goes_on(Recipe::Chute), slides);
        assert_eq!(listener.times(Recipe::Stroke), strokes);
    }
    // One of three snores, and only in a bed under a roof.
    listener.around.shut = Shut::House;
    listener.put(15, StandIn::Person, size, aside(4.0));
    listener.run(10.0);
    assert_eq!(listener.times(Recipe::Snore), 0);
    listener.alter(15, |entity| {
        let level = LocalFrame::at(Geodetic::from_ecef(here())).orientation();
        let back = DQuat::from_rotation_x(std::f64::consts::FRAC_PI_2);
        entity.transform.rotation = (level * back).as_quat();
    });
    listener.run(10.0);
    assert!((2..=3).contains(&listener.times(Recipe::Snore)));
}

#[test]
fn a_festival_has_its_own_music_until_a_band_plays() {
    let festivals = [
        (ow_agents::Festival::Lanterns, Recipe::LanternTune),
        (ow_agents::Festival::Harvest, Recipe::HarvestTune),
    ];
    for (festival, tune) in festivals {
        let mut listener = Listener::new(PlayerActivity::OnFoot);
        listener.status.weather.wind_east_m_s = 4.0;
        let size = crate::garland_mesh::GATE_M;
        listener.put(12, StandIn::FestivalGate, size, aside(20.0));
        listener.put(14, StandIn::Garland, size, aside(5.0));
        listener.alter(12, |entity| {
            if let Appearance::Figure { color, .. } = &mut entity.appearance {
                *color = crate::garland_mesh::color_of(festival);
            }
        });
        listener.run(0.5);
        assert!(listener.goes_on(tune), "{tune:?}");
        assert!(listener.goes_on(Recipe::Paper));
        listener.put(13, StandIn::Stage, Vec3::ONE, aside(60.0));
        listener.run(0.5);
        assert!(!listener.goes_on(tune), "{tune:?}");
        listener.snapshot.entities.retain(|it| it.id.0 != 13);
        for (away_m, gives_way) in [(50.0, false), (10.0, true)] {
            listener.put(13, StandIn::Strumming, Vec3::ONE, aside(away_m));
            listener.run(0.5);
            assert_eq!(!listener.goes_on(tune), gives_way, "{tune:?} {away_m}");
        }
        listener.snapshot.entities.retain(|it| it.id.0 != 13);
        listener.status.power_on = false;
        listener.run(0.5);
        assert!(!listener.goes_on(tune), "{tune:?} without power");
    }
}

#[test]
fn a_shop_that_opens_soon_is_worked_in_by_day_and_a_rip_is_heard() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    listener.around.fitted_out = vec![aside(6.0)];
    let mut worked = 0;
    for _ in 0..10 {
        listener.run(25.0);
        worked += usize::from(listener.goes_on(Recipe::FittingOut));
    }
    assert!((4..=9).contains(&worked), "{worked}");
    listener.hour = 20.0;
    listener.run(1.0);
    assert!(!listener.goes_on(Recipe::FittingOut));
    listener.around.rip = Some((aside(10.0), 1.0));
    listener.run(0.5);
    assert!(listener.goes_on(Recipe::RipCurrent));
}

#[test]
fn an_ambulance_that_backs_beeps() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    let size = Vec3::new(2.1, 2.7, 6.4);
    let level = LocalFrame::at(Geodetic::from_ecef(here())).orientation();
    for frame in 0..60 {
        let back_m = f64::from(frame) * FRAME_S * 1.5;
        let back = (level * DVec3::Z) * back_m;
        listener.put(12, StandIn::Ambulance, size, aside(8.0) + back);
        listener.alter(12, |entity| entity.transform.rotation = level.as_quat());
        listener.frame();
    }
    assert!(listener.goes_on(Recipe::Backing));
}

#[test]
fn each_make_of_aircraft_has_its_own_engine() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    let size = Vec3::new(16.0, 4.9, 15.6);
    listener.put(5, StandIn::Jet, size, aside(30.0));
    listener.put(6, StandIn::HeavyHelicopter, size, aside(50.0));
    listener.run(0.5);
    assert!(!listener.goes_on(Recipe::Turbofan) && !listener.goes_on(Recipe::HeavyRotor));
    listener.put(6, StandIn::HeavyHelicopterRunning, size, aside(50.0));
    for step in 0..60 {
        let along_m = 30.0 + f64::from(step) * 20.0 * FRAME_S;
        listener.put(5, StandIn::Jet, size, aside(along_m));
        listener.frame();
    }
    assert!(listener.goes_on(Recipe::Turbofan) && listener.goes_on(Recipe::HeavyRotor));
}
