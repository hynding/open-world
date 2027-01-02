//! The camera of whoever is in or on a vehicle: it goes round behind it when they get in and
//! keeps behind it as it turns, and it leaves whoever looks about to themselves. It also goes
//! behind whoever hangs from an edge, whom the roof would hide otherwise.

use ow_character::{CameraKind, CameraRig};
use ow_math::wrap_angle;
use ow_session::PlayerActivity;

/// How long after the player last turned the view it goes back behind the vehicle, in seconds.
const LEFT_ALONE_S: f64 = 2.0;
/// Slower than this, in metres per second, a vehicle stands, and its driver may look at it from
/// wherever they like.
const STANDS_M_S: f64 = 1.5;
/// How much of what it is off by the view makes good, per second.
const TURNS_PER_S: f64 = 2.6;
/// The fastest it turns, in radians per second.
const MOST_RAD_S: f64 = 3.2;
/// Once this near behind a vehicle the view has come round, in radians.
const THERE_RAD: f64 = 0.05;
/// Whoever has been climbing for longer than this hangs from an edge, in seconds.
const HANGS_S: f64 = 1.5;
/// How far down the view looks behind a vehicle, in radians.
const PITCH_RAD: f64 = -0.22;
/// How much of the way its nose points up or down the view tilts with it: on the road, where a
/// hill would hide what comes, and in the air, where the way ahead is all there is to see.
const TILTS_ON_ROAD: f64 = 0.7;
const TILTS_IN_AIR: f64 = 0.6;
/// The most it tilts so, in radians: in a dive the craft itself stays in the picture.
const TILTS_MOST_RAD: f64 = 0.3;

/// How a vehicle goes, as the view behind it sees it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Course {
    /// The compass heading it faces, in radians.
    pub(crate) heading_rad: f64,
    /// Its speed, in metres per second.
    pub(crate) speed_m_s: f64,
    /// How far its nose points up, in radians: less than 0 downhill and in a dive.
    pub(crate) nose_up_rad: f64,
}

/// How far up or down from usual the view looks behind what goes so, in radians. Waves toss a
/// boat about, and a helicopter dips its nose to go ahead, so neither tilts it.
fn tilt_rad(activity: PlayerActivity, course: &Course) -> f64 {
    let share = match activity {
        PlayerActivity::Driving | PlayerActivity::Riding => TILTS_ON_ROAD,
        PlayerActivity::Flying => TILTS_IN_AIR,
        _ => return 0.0,
    };
    (course.nose_up_rad * share).clamp(-TILTS_MOST_RAD, TILTS_MOST_RAD)
}

/// Whether the player steers what they are in, or looks out of something that others steer.
fn is_followed(activity: PlayerActivity) -> bool {
    matches!(
        activity,
        PlayerActivity::Driving
            | PlayerActivity::Riding
            | PlayerActivity::Flying
            | PlayerActivity::Helicopter
            | PlayerActivity::Boating
            | PlayerActivity::JetSkiing
            | PlayerActivity::Sailing
            | PlayerActivity::Windsurfing
            | PlayerActivity::Paddling
            | PlayerActivity::Kayaking
            | PlayerActivity::Submerged
            | PlayerActivity::Passenger
            | PlayerActivity::OnBus
            | PlayerActivity::DrivingTrain
    )
}

/// Whether the player sits on something that turns the view with it, and has only to be shown
/// the way ahead once they sit down, or hangs from an edge, with the wall ahead.
fn is_taken_round(activity: PlayerActivity) -> bool {
    matches!(
        activity,
        PlayerActivity::OnTrain | PlayerActivity::OnCarousel | PlayerActivity::Climbing
    )
}

/// For how long the player is there before the view comes round, in seconds. Going up an edge or
/// over a wall takes less, and is no reason to turn the view.
fn settles_s(activity: PlayerActivity) -> f64 {
    if activity == PlayerActivity::Climbing {
        HANGS_S
    } else {
        0.0
    }
}

/// Keeps the view behind a vehicle.
#[derive(Debug, Clone, PartialEq, Default)]
pub(super) struct Chase {
    /// The heading of the vehicle when last told, in radians. `None` on foot.
    was_rad: Option<f64>,
    /// How long ago the player last turned the view, in seconds.
    alone_s: f64,
    /// Whether they have just got in, and the view is yet to come round.
    comes_round: bool,
    /// How long the player has been there, in seconds.
    there_s: f64,
}

impl Chase {
    /// Says that the player turned the view themselves.
    pub(super) fn looked(&mut self) {
        self.alone_s = 0.0;
        self.comes_round = false;
    }

    /// Turns the view with a vehicle on its course, `elapsed_s` after the last time.
    pub(super) fn follow(
        &mut self,
        rig: &mut CameraRig,
        activity: PlayerActivity,
        course: Course,
        elapsed_s: f64,
    ) {
        let Course {
            heading_rad,
            speed_m_s,
            ..
        } = course;
        let is_taken_round = is_taken_round(activity);
        if !is_followed(activity) && !is_taken_round {
            *self = Self::default();
            return;
        }
        if !heading_rad.is_finite() {
            return;
        }
        let elapsed_s = elapsed_s.max(0.0);
        self.alone_s += elapsed_s;
        self.there_s += elapsed_s;
        if self.there_s < settles_s(activity) {
            return;
        }
        let was_rad = self.was_rad.replace(heading_rad);
        self.comes_round |= was_rad.is_none();
        let off_rad = wrap_angle(heading_rad - rig.heading_rad);
        if rig.kind == CameraKind::FirstPerson && !is_taken_round {
            // Their head turns with the seat, and they look ahead once they sit down.
            let turned_rad = was_rad.map_or(off_rad, |was_rad| wrap_angle(heading_rad - was_rad));
            rig.look(turned_rad, 0.0);
            self.comes_round = false;
            return;
        }
        let is_left_alone =
            !is_taken_round && self.alone_s >= LEFT_ALONE_S && speed_m_s.abs() >= STANDS_M_S;
        if !self.comes_round && !is_left_alone {
            return;
        }
        let share = 1.0 - (-TURNS_PER_S * elapsed_s).exp();
        let most_rad = MOST_RAD_S * elapsed_s;
        rig.look(
            (off_rad * share).clamp(-most_rad, most_rad),
            (PITCH_RAD + tilt_rad(activity, &course) - rig.pitch_rad) * share,
        );
        self.comes_round &= off_rad.abs() > THERE_RAD;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME_S: f64 = 1.0 / 60.0;

    /// On the level.
    fn along(heading_rad: f64, speed_m_s: f64) -> Course {
        Course {
            heading_rad,
            speed_m_s,
            nose_up_rad: 0.0,
        }
    }

    #[test]
    fn it_looks_up_a_hill_and_down_a_descent_but_not_with_every_wave() {
        let pitch_rad = |activity, nose_up_rad| {
            let (mut chase, mut rig) = (Chase::default(), CameraRig::new(0.0));
            let course = Course {
                nose_up_rad,
                ..along(0.0, 20.0)
            };
            for _ in 0..240 {
                chase.follow(&mut rig, activity, course, FRAME_S);
            }
            rig.pitch_rad
        };
        let level = pitch_rad(PlayerActivity::Driving, 0.0);
        assert!((level - PITCH_RAD).abs() < 0.01);
        assert!(pitch_rad(PlayerActivity::Driving, 0.15) > level + 0.08);
        assert!(pitch_rad(PlayerActivity::Flying, -0.2) < level - 0.1);
        let dives = pitch_rad(PlayerActivity::Flying, -1.4);
        assert!(dives > level - TILTS_MOST_RAD - 0.01, "{dives}");
        assert!((pitch_rad(PlayerActivity::Boating, 0.2) - level).abs() < 0.01);
    }

    /// How far the view is off from a vehicle's heading after so many seconds behind it.
    fn off_after(
        chase: &mut Chase,
        rig: &mut CameraRig,
        (heading_rad, speed_m_s): (f64, f64),
        seconds: f64,
    ) -> f64 {
        for _ in 0..(seconds / FRAME_S) as u32 {
            let vehicle = along(heading_rad, speed_m_s);
            chase.follow(rig, PlayerActivity::Driving, vehicle, FRAME_S);
        }
        wrap_angle(heading_rad - rig.heading_rad).abs()
    }

    #[test]
    fn the_view_comes_round_behind_a_car_that_somebody_gets_into() {
        let (mut chase, mut rig) = (Chase::default(), CameraRig::new(3.0));
        assert!(
            off_after(&mut chase, &mut rig, (0.0, 0.0), 0.2) > 1.5,
            "not at once"
        );
        assert!(off_after(&mut chase, &mut rig, (0.0, 0.0), 3.0) < 0.06);
        // It stands, and may be looked at from any side.
        rig.look(1.0, 0.0);
        assert!(off_after(&mut chase, &mut rig, (0.0, 0.0), 5.0) > 0.9);
    }

    #[test]
    fn it_keeps_behind_a_car_that_turns_but_not_while_the_player_looks_about() {
        let (mut chase, mut rig) = (Chase::default(), CameraRig::new(0.0));
        off_after(&mut chase, &mut rig, (0.0, 9.0), 3.0);
        assert!(off_after(&mut chase, &mut rig, (1.5, 9.0), 2.0) < 0.05);
        rig.look(-1.0, 0.0);
        chase.looked();
        assert!(off_after(&mut chase, &mut rig, (1.5, 9.0), 1.5) > 0.9);
        assert!(off_after(&mut chase, &mut rig, (1.5, 9.0), 3.0) < 0.05);
    }

    #[test]
    fn the_view_goes_behind_whoever_hangs_from_an_edge_but_not_over_a_wall() {
        let (mut chase, mut rig) = (Chase::default(), CameraRig::new(3.0));
        let mut climbs = |rig: &mut CameraRig, seconds: f64| {
            for _ in 0..(seconds / FRAME_S) as u32 {
                chase.follow(rig, PlayerActivity::Climbing, along(0.0, 0.0), FRAME_S);
            }
        };
        climbs(&mut rig, 1.2);
        assert_eq!(rig.heading_rad, 3.0);
        climbs(&mut rig, 3.0);
        assert!(wrap_angle(rig.heading_rad).abs() < 0.06);
        // From there on they look where they like.
        rig.look(1.0, 0.0);
        climbs(&mut rig, 3.0);
        assert!((wrap_angle(rig.heading_rad) - 1.0).abs() < 0.06);
    }

    #[test]
    fn whoever_sits_down_on_a_ride_is_shown_the_way_ahead_once() {
        let (mut chase, mut rig) = (Chase::default(), CameraRig::new(3.0));
        let mut rides = |rig: &mut CameraRig, heading_rad| {
            for _ in 0..180 {
                chase.follow(
                    rig,
                    PlayerActivity::OnTrain,
                    along(heading_rad, 9.0),
                    FRAME_S,
                );
            }
        };
        rides(&mut rig, 0.0);
        assert!(wrap_angle(rig.heading_rad).abs() < 0.06);
        // The ride itself turns the view from there on.
        rides(&mut rig, 1.0);
        assert!(wrap_angle(rig.heading_rad).abs() < 0.06);
    }

    #[test]
    fn whoever_looks_from_the_seat_turns_with_it_and_keeps_looking_aside() {
        let (mut chase, mut rig) = (Chase::default(), CameraRig::new(2.0));
        rig.toggle(true);
        assert!(off_after(&mut chase, &mut rig, (0.5, 0.0), FRAME_S * 1.5) < 1e-9);
        rig.look(0.7, 0.0);
        chase.looked();
        assert!((off_after(&mut chase, &mut rig, (1.5, 9.0), 4.0) - 0.7).abs() < 1e-9);
    }

    #[test]
    fn on_foot_the_view_is_the_players_own() {
        let (mut chase, mut rig) = (Chase::default(), CameraRig::new(2.0));
        chase.follow(&mut rig, PlayerActivity::OnFoot, along(0.0, 5.0), 1.0);
        assert_eq!(rig.heading_rad, 2.0);
    }
}
