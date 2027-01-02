//! Checks of how people are drawn who go on foot: their feet stay where they are put, and come
//! down on the ground there is.

use super::*;
use crate::body::Joint;
use crate::body::mesh::ANKLE_M;
use crate::gait::{Ground, GroundFound};
use ow_null::NullRender;
use ow_port_render::MaterialDesc;

const WHO: NetId = NetId(5);
/// How far behind and before the ankle the sole is that somebody rolls over, in metres.
const SOLE: [f32; 2] = [0.05, -0.13];
/// How far over the ground a sole still is on it, in metres.
const ON_IT_M: f64 = 0.008;
/// How far a foot that keeps still moves from one frame to the next at most, in metres.
const STILL_M: f64 = 1e-3;

/// How far the middle of the world is below, in metres: the way from there is up.
const MIDDLE_M: f64 = 6.4e6;

/// Where somebody is after so many seconds, on a level, and which way they face, in radians.
type Goes<'a> = &'a dyn Fn(f64) -> (DVec3, f32);
/// How high the ground is at a place, in metres.
type Lies<'a> = &'a dyn Fn(DVec3) -> f64;

/// What was seen of somebody who went on.
#[derive(Debug)]
struct Seen {
    /// How far either foot slid while it was on the ground, in metres, and how far they went.
    slid_m: f64,
    went_m: f64,
    /// The lowest and the highest that the lower foot was over the ground, in metres.
    lower_foot_m: (f64, f64),
    /// How far over or under the ground a foot was at most that kept still, in metres.
    still_foot_m: f64,
    /// How far the head went up and down against the ground under the body, in metres.
    head_m: f64,
    /// For how many seconds they were drawn in the air.
    flies_s: f64,
}

/// Which way the ground faces at a place: up, where it is a stair.
fn faces(lies: Lies<'_>, at: DVec3) -> Vec3 {
    const NEAR_M: f64 = 1e-3;
    let rises = |way: DVec3| (lies(at + way * NEAR_M) - lies(at)) / NEAR_M;
    let (x, z) = (rises(DVec3::X), rises(DVec3::Z));
    let normal = DVec3::new(-x, 1.0, -z).as_vec3();
    if x.hypot(z) > 2.0 {
        Vec3::Y
    } else {
        normal.normalize_or(Vec3::Y)
    }
}

/// Watches somebody from one time to another, in seconds.
fn watch(goes: Goes<'_>, lies: Lies<'_>, from_to_s: (f64, f64)) -> Seen {
    watch_every(1.0 / 60.0, goes, lies, from_to_s)
}

/// The same with so many seconds from one frame to the next.
fn watch_every(frame_s: f64, goes: Goes<'_>, lies: Lies<'_>, (from_s, to_s): (f64, f64)) -> Seen {
    let mut render = NullRender::new();
    let mut people = People::default();
    let mut seen = Seen {
        slid_m: 0.0,
        went_m: 0.0,
        lower_foot_m: (f64::MAX, f64::MIN),
        still_foot_m: 0.0,
        head_m: 0.0,
        flies_s: 0.0,
    };
    let mut heads = (f64::MAX, f64::MIN);
    let mut was: Option<([[DVec3; 2]; 2], DVec3)> = None;
    for frame in 0..(to_s / frame_s) as u32 {
        let seconds = f64::from(frame) * frame_s;
        let (level, yaw_rad) = goes(seconds);
        let at = level + DVec3::Y * (MIDDLE_M + lies(level));
        people.look(Some(at), frame_s);
        let body = Body {
            at: Transform::from_translation(at).with_rotation(Quat::from_rotation_y(yaw_rad)),
            kind: StandIn::Person,
            height_m: 1.8,
            drop_m: 0.0,
            shirt: [0.7, 0.2, 0.2, 1.0],
            carries: false,
            raises: false,
            umbrella: false,
            mount: None,
            guise: None,
            is_own: false,
        };
        let material = |stuff: Stuff, render: &mut dyn RenderPort| {
            render.create_material(MaterialDesc::colored(stuff.color))
        };
        people.show(WHO, body, &mut render, material).unwrap();
        let mut asked = Vec::new();
        people.asks_ground(&mut asked);
        for asked in asked {
            let ground = |at: DVec3| Ground {
                over_m: (MIDDLE_M + lies(at) - at.y) as f32,
                normal: faces(lies, at),
            };
            let found = GroundFound {
                asked,
                at: Some(ground(asked.at)),
                toes: asked.toes.map(ground),
            };
            people.found_ground(&found);
        }
        if seconds < from_s {
            continue;
        }
        let drawn = &people.drawn[&WHO];
        seen.flies_s += if drawn.steps.flies { frame_s } else { 0.0 };
        let frames = Frames::built(&drawn.pose, (1.0, drawn.wide));
        let (foot, scale) = (stands_at(&body), size_of(&body));
        let placed =
            |on_body: Vec3| foot.translation + foot.rotation.rotate(on_body * scale).as_dvec3();
        let soles = [0, 1].map(|side| {
            let (ankle, turned) = frames.at(Joint::Ankle(side));
            SOLE.map(|z| placed(ankle + turned.rotate(Vec3::new(0.0, -ANKLE_M, z))))
        });
        let over = |sole: DVec3| sole.y - MIDDLE_M - lies(sole);
        let feet = soles.map(|[heel, ball]| over(heel).min(over(ball)));
        let lower = feet[0].min(feet[1]);
        seen.lower_foot_m.0 = seen.lower_foot_m.0.min(lower);
        seen.lower_foot_m.1 = seen.lower_foot_m.1.max(lower);
        let head = placed(frames.at(Joint::Neck).0).y - at.y;
        heads = (heads.0.min(head), heads.1.max(head));
        if let Some((was, stood)) = was {
            seen.went_m += (at - stood).length();
            for (sole, was) in soles.iter().zip(&was) {
                let is_still = sole
                    .iter()
                    .zip(was)
                    .all(|(a, b)| (*a - *b).length() < STILL_M);
                if is_still {
                    // Either end may be past the edge of a stair.
                    let off_m = sole.iter().map(|end| over(*end).abs());
                    seen.still_foot_m = seen.still_foot_m.max(off_m.fold(f64::MAX, f64::min));
                }
                // The end of the foot that is on the ground.
                let end = usize::from(over(sole[1]) < over(sole[0]));
                if over(sole[end]) < ON_IT_M && over(was[end]) < ON_IT_M {
                    let slid = sole[end] - was[end];
                    seen.slid_m += slid.x.hypot(slid.z);
                }
            }
        }
        was = Some((soles, at));
    }
    seen.head_m = heads.1 - heads.0;
    seen
}

const LEVEL: Lies<'static> = &|_| 0.0;
const LONG: (f64, f64) = (2.0, 6.0);

#[test]
fn feet_stay_where_they_are_put_however_somebody_goes() {
    for (name, along, speed_m_s, most) in [
        ("strolls", -DVec3::Z, 0.9, 0.05),
        ("walks", -DVec3::Z, 1.4, 0.05),
        ("hurries", -DVec3::Z, 2.4, 0.05),
        ("runs", -DVec3::Z, 4.0, 0.05),
        ("sprints", -DVec3::Z, 7.0, 0.05),
        ("goes aside", DVec3::X, 1.4, 0.05),
        ("goes back", DVec3::Z, 1.2, 0.05),
    ] {
        let seen = watch(&|s| (along * (speed_m_s * s), 0.0), LEVEL, LONG);
        let slid = seen.slid_m / seen.went_m;
        assert!(slid < most, "{name}: {slid} {seen:?}");
        assert!(seen.lower_foot_m.0 > -0.02, "{name}: {seen:?}");
        assert!(seen.head_m < 0.12, "{name}: {seen:?}");
    }
}

#[test]
fn nobody_slides_who_turns_or_stops() {
    // Somebody who walks round a circle of two metres, and one who turns where they stand.
    let round = |s: f64| {
        let along = 1.3 * s / 2.0;
        let at = DVec3::new(-2.0 * along.cos(), 0.0, -2.0 * along.sin());
        (at, -along as f32)
    };
    let seen = watch(&round, LEVEL, LONG);
    assert!(seen.slid_m < 0.06 * seen.went_m, "{seen:?}");
    let turns = |s: f64| (DVec3::ZERO, (1.5 * (s - 1.0).clamp(0.0, 2.0)) as f32);
    let seen = watch(&turns, LEVEL, (0.5, 4.0));
    assert!(seen.slid_m < 0.1, "{seen:?}");
    // And one who walks, stops all at once, and goes on.
    let stops = |s: f64| {
        let walked_s = s.min(2.0) + (s - 3.5).max(0.0);
        (-DVec3::Z * (1.4 * walked_s), 0.0)
    };
    let seen = watch(&stops, LEVEL, (1.0, 5.0));
    assert!(seen.slid_m < 0.06 * seen.went_m, "{seen:?}");
    assert!(seen.lower_foot_m.1 < 0.03, "{seen:?}");
}

#[test]
fn feet_come_down_on_slopes_and_steps() {
    let slope: Lies<'_> = &|at| -at.z * 0.3;
    let steps: Lies<'_> = &|at| (-at.z / 0.3).floor() * 0.17;
    for (name, lies) in [("slope", slope), ("steps", steps)] {
        for (way, along) in [("up", -DVec3::Z), ("down", DVec3::Z)] {
            let yaw_rad = if along.z > 0.0 {
                std::f32::consts::PI
            } else {
                0.0
            };
            let seen = watch(&|s| (along * (1.1 * s), yaw_rad), lies, LONG);
            assert!(seen.still_foot_m < 0.02, "{name} {way}: {seen:?}");
        }
    }
}

#[test]
fn who_runs_up_steps_is_not_in_the_air_and_who_jumps_is() {
    let steps: Lies<'_> = &|at| (-at.z / 0.3).floor() * 0.17;
    let ramp: Lies<'_> = &|at| -at.z.min(-1.0) * 0.57;
    for (name, lies) in [("steps", steps), ("ramp", ramp)] {
        for frame_s in [1.0 / 60.0, 0.05, 0.1] {
            let goes = |s: f64| (-DVec3::Z * (3.6 * s), 0.0);
            let seen = watch_every(frame_s, &goes, lies, LONG);
            assert!(seen.flies_s < 0.3, "{name}, {frame_s}: {seen:?}");
        }
    }
    let jump = |s: f64| {
        let up_m = (4.0 * (s - 1.0) - 4.9 * (s - 1.0).powi(2)).max(0.0);
        (DVec3::Y * up_m, 0.0)
    };
    let seen = watch(&jump, LEVEL, (0.5, 3.0));
    assert!((0.6..0.95).contains(&seen.flies_s), "{seen:?}");
}
