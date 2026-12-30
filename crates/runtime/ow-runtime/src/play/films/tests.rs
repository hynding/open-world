use super::album::Album;
use super::keeper::{KEPT_S, Keeper, Standing};
use super::shot::{Angle, Blur, Operator, Pace, Shot, large_thing_between};
use super::take::Take;
use crate::play::CameraRoom;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DQuat, DVec3, Transform, Vec3};
use ow_null::MemoryStorage;
use ow_port_storage::StoragePort;
use ow_session::{Appearance, Dents, NetId, PlayerActivity, ReplicatedEntity, StandIn};
use ow_sound::{Noise, NoiseKind};
use ow_weather::Weather;

fn frame() -> LocalFrame {
    LocalFrame::at(Geodetic::from_degrees(34.01, -118.49, 31.0))
}

fn figure(id: u64, kind: StandIn, local: DVec3, turned_rad: f32) -> ReplicatedEntity {
    let frame = frame();
    ReplicatedEntity {
        id: NetId(id),
        transform: Transform {
            translation: frame.to_world(local),
            rotation: (frame.orientation() * DQuat::from_rotation_y(f64::from(turned_rad)))
                .as_quat(),
            scale: Vec3::ONE,
        },
        appearance: Appearance::Figure {
            kind,
            size: Vec3::new(1.9, 1.5, 4.6),
            color: [0.3, 0.1, 0.1, 1.0],
            ground_drop: 0.5,
            dents: Dents::NONE,
        },
        guise: None,
    }
}

/// Somebody who drives round in a circle, and somebody else who is there for a while.
fn world(at_s: f64) -> Vec<ReplicatedEntity> {
    let turned = at_s * 0.4;
    let at = DVec3::new(20.0 * turned.cos(), 0.0, -20.0 * turned.sin());
    let mut all = vec![figure(7, StandIn::Car, at, turned as f32)];
    if (30.0..70.0).contains(&at_s) {
        all.push(figure(9, StandIn::Person, DVec3::new(3.0, 0.0, at_s), 0.0));
    }
    all
}

fn frame_place(at_s: f64) -> DVec3 {
    frame().to_world(DVec3::new(5.0, 0.0, at_s))
}

fn played(seconds: f64) -> Keeper {
    let mut keeper = Keeper::default();
    let step_s = 1.0 / 60.0;
    for frame in 0..(seconds / step_s) as u32 {
        let at_s = f64::from(frame) * step_s;
        let standing = Standing {
            own: NetId(7),
            activity: PlayerActivity::Driving,
            world_s: 1_000_000.0 + at_s,
            sea_s: at_s,
            weather: Weather::fair(),
        };
        let elapsed_s = if frame == 0 { 0.0 } else { step_s };
        // Something is knocked over every ten seconds, and a horn sounds with it.
        if frame % 600 == 300 {
            let knock = |kind| Noise {
                kind,
                at: frame_place(at_s),
                energy_j: 40.0,
            };
            let horn = knock(NoiseKind::Horn);
            keeper.hear(elapsed_s, &[knock(NoiseKind::Punch), horn]);
        }
        keeper.note(elapsed_s, &standing, &world(at_s));
    }
    keeper
}

#[test]
fn the_last_minute_is_kept_as_it_was_seen_and_survives_being_written() {
    let take = played(100.0).keep().unwrap();
    assert!((take.seconds - KEPT_S).abs() < 0.01);
    let bytes = take.encode();
    assert!(bytes.len() < 20_000, "{} bytes", bytes.len());
    let read = Take::decode(&bytes).unwrap();
    // The last frame began a little before the end.
    let began_s = 100.0 - 1.0 / 60.0 - take.seconds;
    for step in 0..=590 {
        let into_s = f64::from(step) * 0.1;
        let was = world(began_s + into_s);
        for (take, near_m) in [(&take, 0.05), (&read, 0.06)] {
            let seen = take.at(into_s).unwrap();
            assert_eq!(seen.own, NetId(7));
            let own = seen.followed().unwrap();
            let off_m = own
                .transform
                .translation
                .distance(was[0].transform.translation);
            assert!(off_m < near_m, "{off_m} m off after {into_s} s");
            let off_rad = own
                .transform
                .rotation
                .angle_between(was[0].transform.rotation);
            assert!(off_rad < 0.03, "{off_rad} rad off");
            assert!((seen.world_s - 1_000_000.0 - began_s - into_s).abs() < 0.05);
        }
        // The other was there from the 30th second to the 70th.
        let at_s = began_s + into_s;
        if (at_s - 70.0).abs() > 0.2 {
            let there = take.at(into_s).unwrap().entities.len();
            assert_eq!(there, was.len(), "after {at_s} s");
        }
    }
    for cut in 0..bytes.len() {
        assert!(Take::decode(&bytes[..cut]).is_err());
    }
}

#[test]
fn what_was_heard_is_kept_with_a_moment_and_one_from_before_that_is_read_still() {
    let take = played(100.0).keep().unwrap();
    let mut bytes = take.encode();
    let read = Take::decode(&bytes).unwrap();
    let began_s = 100.0 - 1.0 / 60.0 - take.seconds;
    for take in [&take, &read] {
        let heard: Vec<Noise> = take.noises(-1.0, 100.0).collect();
        assert_eq!(heard.len(), 12, "{heard:?}");
        // The first in it is the one of the 45th second.
        let first: Vec<Noise> = take.noises(44.9 - began_s, 45.1 - began_s).collect();
        let kinds: Vec<NoiseKind> = first.iter().map(|noise| noise.kind).collect();
        assert_eq!(kinds, [NoiseKind::Punch, NoiseKind::Horn]);
        assert!(first[0].at.distance(frame_place(45.0)) < 0.01);
        // Each is given once, however finely it is asked for.
        let times: Vec<f64> = (0..=6_000).map(|step| f64::from(step) * 0.01).collect();
        let steps = times.windows(2);
        let told: usize = steps.map(|it| take.noises(it[0], it[1]).count()).sum();
        assert_eq!(told, 12);
    }
    // One without any ends with the word that there are none, which the first version has not.
    let silent = Take {
        noises: Vec::new(),
        ..take
    };
    bytes = silent.encode();
    assert_eq!((bytes.pop(), bytes[4]), (Some(0), 2));
    bytes[4] = 1;
    let old = Take::decode(&bytes).unwrap();
    assert_eq!(old.tracks.len(), silent.tracks.len());
    assert!(old.noises.is_empty());
}

#[test]
fn little_is_noted_of_what_stands_still_and_nothing_kept_of_a_blink() {
    let mut keeper = Keeper::default();
    assert!(keeper.keep().is_none());
    let standing = Standing {
        own: NetId(1),
        activity: PlayerActivity::OnFoot,
        world_s: 0.0,
        sea_s: 0.0,
        weather: Weather::fair(),
    };
    let still: Vec<_> = (1..=100)
        .map(|id| figure(id, StandIn::Person, DVec3::new(id as f64, 0.0, 0.0), 0.0))
        .collect();
    for _ in 0..600 {
        keeper.note(0.1, &standing, &still);
    }
    let take = keeper.keep().unwrap();
    let bytes = take.encode().len();
    assert!(bytes < 13_000, "{bytes} bytes");
    assert_eq!(take.at(30.0).unwrap().entities.len(), 100);
}

fn open<'a>(elapsed_s: f64) -> CameraRoom<'a> {
    CameraRoom {
        ground_m: &|_, _| Some(31.0),
        wall_m: &|_, _| None,
        elapsed_s,
        looks_past: false,
        low_m: 0.0,
        towed_m: 0.0,
        leans: 0.0,
    }
}

#[test]
fn every_camera_sees_whoever_is_filmed() {
    let take = played(20.0).keep().unwrap();
    for angle in Angle::ALL {
        let mut shot = Shot::whole(1, take.seconds);
        shot.angle = *angle;
        shot.stand = Some(frame().to_world(DVec3::new(0.0, 3.0, 0.0)));
        let mut operator = Operator::default();
        let mut places = Vec::new();
        for step in 0..480 {
            let into_s = f64::from(step) / 24.0;
            let seen = take.at(shot.moment_s(into_s)).unwrap();
            let sight = operator
                .sight(&shot, &seen, 1.0 / 24.0, &open(1.0 / 24.0))
                .unwrap();
            let car = seen.followed().unwrap().transform.translation;
            let to = LocalFrame::at(sight.at).to_local(car);
            let off = to.x.atan2(-to.z) - sight.heading_rad;
            if *angle != Angle::Eyes {
                assert!(ow_math::wrap_angle(off).abs() < 0.35, "{angle:?}: {off}");
                assert!((sight.focus_m - to.length()).abs() < 2.0);
            }
            places.push(sight.at.to_ecef());
        }
        let went_m = (places.iter()).fold(0.0, |far: f64, at| far.max(at.distance(places[0])));
        assert_eq!(went_m < 0.01, *angle == Angle::Stands, "{angle:?}");
    }
}

#[test]
fn a_slow_shot_is_longer_in_the_film() {
    let mut shot = Shot::whole(1, 10.0);
    (shot.from_s, shot.until_s, shot.pace) = (2.0, 6.0, Pace::Quarter);
    assert_eq!(shot.seconds(), 16.0);
    assert_eq!(shot.moment_s(8.0), 4.0);
    assert_eq!(shot.moment_s(99.0), 6.0);
}

/// Goes on until the store has nothing more to answer.
fn settle(album: &mut Album) {
    for _ in 0..4 {
        album.step();
    }
}

/// A store that outlives the album that is kept in it.
#[derive(Clone, Default)]
struct Shared(std::sync::Arc<std::sync::Mutex<MemoryStorage>>);

impl StoragePort for Shared {
    fn capabilities(&self) -> ow_port_storage::StorageCapabilities {
        self.0.lock().unwrap().capabilities()
    }
    fn read(&mut self, path: &str) -> ow_port_storage::StorageRequestId {
        self.0.lock().unwrap().read(path)
    }
    fn read_range(
        &mut self,
        path: &str,
        from: u64,
        long: u64,
    ) -> ow_port_storage::StorageRequestId {
        self.0.lock().unwrap().read_range(path, from, long)
    }
    fn write(&mut self, path: &str, bytes: Vec<u8>) -> ow_port_storage::StorageRequestId {
        self.0.lock().unwrap().write(path, bytes)
    }
    fn cancel(&mut self, id: ow_port_storage::StorageRequestId) {
        self.0.lock().unwrap().cancel(id);
    }
    fn poll(&mut self) -> Vec<ow_port_storage::StorageResponse> {
        self.0.lock().unwrap().poll()
    }
}

#[test]
fn an_album_is_there_again_the_next_time_with_its_film() {
    let store = Shared::default();
    let mut album = Album::new(Some(Box::new(store.clone())));
    // Before the list has been read, which takes a while.
    assert_eq!(
        album.keep_picture("At the pier\n", "pier", vec![1, 2, 3]),
        None
    );
    settle(&mut album);
    let picture = album.pictures()[0].clone();
    assert_eq!(picture.words, "At the pier");
    let moment = album
        .keep_moment("A drive", played(20.0).keep().unwrap())
        .unwrap();
    let mut shot = Shot::whole(moment, 20.0);
    shot.angle = Angle::Stands;
    shot.blur = Blur::Strong;
    shot.turn_rad = -1.25;
    shot.stand = Some(DVec3::new(-2.0, 3.5, 7.25));
    album.cut(|shots| shots.push(shot.clone()));
    settle(&mut album);
    assert_eq!(album.take_problem(), None);

    let mut again = Album::new(Some(Box::new(store.clone())));
    settle(&mut again);
    assert_eq!(again.shots(), &[shot]);
    assert!((again.film_s() - 20.0).abs() < 1e-9);
    assert!(again.file(picture.number).is_none(), "it has to be read");
    assert!(again.take(moment).is_none());
    settle(&mut again);
    assert_eq!(*again.file(picture.number).unwrap(), vec![1, 2, 3]);
    assert!((again.take(moment).unwrap().seconds - 20.0).abs() < 0.05);
    // What is thrown away is gone, and its number is not used again.
    again.drop_moment(moment);
    assert!(again.shots().is_empty() && again.moments().is_empty());
    let next = again.keep_picture("Another", "other", vec![4]).unwrap();
    assert!(next > moment);
    settle(&mut again);
    assert!(
        store
            .0
            .lock()
            .unwrap()
            .blob("studio/moment-2.take")
            .unwrap()
            .is_empty()
    );
}

#[test]
fn an_album_of_another_version_is_left_alone() {
    let mut store = Shared::default();
    store.write("studio/index", b"open-world album 9\n".to_vec());
    let mut album = Album::new(Some(Box::new(store.clone())));
    settle(&mut album);
    assert!(album.take_problem().is_some());
    assert!(album.keep_picture("New", "new", vec![1]).is_some());
    let mut store = store.0.lock().unwrap();
    store.poll();
    assert_eq!(store.blob("studio/index").unwrap(), b"open-world album 9\n");
}

#[test]
fn what_is_near_blurs_all_behind_it_and_a_street_only_what_is_right_before_one() {
    assert_eq!(Blur::None.focus(3.0), None);
    let blurs = |blur: Blur, sharp_m: f64, at_m: f32| {
        let focus = blur.focus(sharp_m).unwrap();
        focus.spot * (at_m - focus.at_m).abs() / at_m
    };
    assert!(blurs(Blur::Strong, 2.0, 60.0) > 0.03);
    assert!(blurs(Blur::Strong, 300.0, 30.0) < 0.006);
    assert!(blurs(Blur::Strong, 300.0, 3.0) > 0.03);
    assert!(blurs(Blur::Soft, 2.0, 60.0) < blurs(Blur::Strong, 2.0, 60.0));
}

#[test]
fn a_parked_car_hides_who_is_filmed_and_what_is_small_does_not() {
    let take = played(5.0).keep().unwrap();
    let mut seen = take.at(1.0).unwrap();
    let mut other = seen.followed().unwrap().clone();
    other.id = NetId(77);
    let far = |x: f64| Geodetic::from_ecef(frame().to_world(DVec3::new(x, 1.0, 40.0)));
    other.transform.translation = far(0.0).to_ecef();
    seen.entities.push(other);
    let away_m = large_thing_between(&seen, far(-10.0), far(10.0)).unwrap();
    assert!((5.0..10.0).contains(&away_m), "{away_m}");
    assert_eq!(large_thing_between(&seen, far(-10.0), far(-5.0)), None);
    if let Some(Appearance::Figure { size, .. }) =
        seen.entities.last_mut().map(|thing| &mut thing.appearance)
    {
        *size = Vec3::splat(1.0);
    }
    assert_eq!(large_thing_between(&seen, far(-10.0), far(10.0)), None);
}
