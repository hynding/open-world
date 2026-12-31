//! A phone or a tablet that steers by being tilted.
//!
//! The platform says which way is up, as the screen sees it. Held like a steering wheel, its
//! lean to a side is measured from the level of the world, so straight ahead is always the
//! same. How far back it lies is up to whoever holds it, so that is measured from how it lay
//! as the steering began.

use super::{Moment, Steering, Way};
use crate::settings::{Tilting, TouchProfile};
use ow_port_platform::Key;
use ow_session::PlayerActivity;
use std::f32::consts::{PI, TAU};

/// How far it may lean and still be level, in degrees. No hand is steadier.
const REST_DEG: f32 = 2.0;
/// How long the steering takes to follow most of the way, in seconds: hands and sensors
/// tremble faster than that.
const FOLLOWS_S: f64 = 0.06;
/// How far of all the way it is tilted to or fro before an aeroplane's nose follows, of 1.
const PULLED_FROM: f32 = 0.4;

/// How the device lies.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Lie {
    /// How far its right side is below its left, in radians.
    lean_rad: f32,
    /// How far it lies back from standing upright, in radians.
    back_rad: f32,
}

/// The tilt of the screen that is played on.
#[derive(Debug, Default)]
pub(super) struct Tilt {
    /// Which way is up, as last told: along the screen to the right, up it, and out of it.
    told: Option<[f32; 3]>,
    /// The same with the trembling taken out.
    up: Option<[f32; 3]>,
    /// How far back it lay as the steering began, in radians, while it goes on.
    began_rad: Option<f32>,
}

impl Tilt {
    /// Takes in which way is up.
    pub(super) fn turned(&mut self, up: [f32; 3]) {
        let long = up.iter().map(|part| part * part).sum::<f32>().sqrt();
        if long.is_finite() && long > 0.1 {
            self.told = Some(up.map(|part| part / long));
        }
    }

    /// Forgets how it lay: nothing more is told of it.
    pub(super) fn forget(&mut self) {
        *self = Self::default();
    }

    /// Follows what was told, for a frame of so many seconds.
    pub(super) fn follow(&mut self, seconds: f64) {
        let (Some(told), Some(up)) = (self.told, self.up) else {
            self.up = self.told;
            return;
        };
        let share = (1.0 - (-seconds / FOLLOWS_S).exp()) as f32;
        let mut next = up;
        for (part, to) in next.iter_mut().zip(told) {
            *part += (to - *part) * share;
        }
        self.up = Some(next);
    }

    fn lie(&self) -> Option<Lie> {
        let [right, up, out] = self.up?;
        Some(Lie {
            lean_rad: (-right).atan2(up.hypot(out)),
            back_rad: out.atan2(up),
        })
    }

    /// How far its right side is below its left, in degrees.
    pub(super) fn lean_deg(&self) -> Option<f32> {
        self.lie().map(|lie| lie.lean_rad.to_degrees())
    }

    /// Adds what tilting asks for. `steers` is whether nothing else does.
    pub(super) fn steer(
        &mut self,
        moment: &Moment<'_>,
        touch: &TouchProfile,
        steers: bool,
        keys: &mut Vec<Key>,
        steering: &mut Steering,
    ) {
        let how = moment.activity.filter(|_| moment.panel.is_empty());
        let how = how.and_then(|activity| How::of(activity, touch.tilting));
        let (Some(how), Some(lie)) = (how, self.lie()) else {
            self.began_rad = None;
            return;
        };
        let began_rad = *self.began_rad.get_or_insert(lie.back_rad);
        if !steers {
            return;
        }
        let full = touch.tilt_full_deg.max(1) as f32;
        let share = |rad: f32| {
            let deg = rad.to_degrees();
            let past = (deg.abs() - REST_DEG).max(0.0) / (full - REST_DEG).max(1.0);
            touch.tilt_curve.of(past.min(1.0).copysign(deg))
        };
        steering.right += share(lie.lean_rad);
        // Its upper side comes toward whoever holds it, as a stick does that is pulled.
        let pulled = share((began_rad - lie.back_rad + PI).rem_euclid(TAU) - PI);
        match how {
            How::Wheel => {}
            How::Plane if pulled > PULLED_FROM => keys.push(Key::Space),
            How::Plane if pulled < -PULLED_FROM => keys.push(Key::C),
            How::Plane => {}
            How::Body => steering.forward -= pulled,
        }
    }
}

/// What is steered by tilting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum How {
    /// Only to the sides.
    Wheel,
    /// The nose goes up and down as well, which the controls have keys for.
    Plane,
    /// The player's own body, that leans ahead and back.
    Body,
}

impl How {
    fn of(activity: PlayerActivity, tilting: Tilting) -> Option<Self> {
        let how = match activity {
            PlayerActivity::Freefall | PlayerActivity::Wingsuit | PlayerActivity::Parachute => {
                Self::Body
            }
            // The rails steer it. A lean would only change the points by accident.
            PlayerActivity::DrivingTrain => return None,
            _ => match Way::of(activity) {
                Way::Wheels => Self::Wheel,
                Way::Plane => Self::Plane,
                _ => return None,
            },
        };
        match tilting {
            Tilting::Off => None,
            Tilting::Ground => (how == Self::Wheel).then_some(how),
            Tilting::Everywhere => Some(how),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::Aside;
    use super::*;
    use crate::settings::Curve;
    use ow_port_platform::Viewport;
    use ow_session::PlayerStatus;

    /// Which way is up on a screen that lies so far back, with its right side down so far.
    fn held(back_deg: f32, lean_deg: f32) -> [f32; 3] {
        let (back, lean) = (back_deg.to_radians(), lean_deg.to_radians());
        [
            -lean.sin(),
            lean.cos() * back.cos(),
            lean.cos() * back.sin(),
        ]
    }

    fn steer(
        tilt: &mut Tilt,
        touch: &TouchProfile,
        activity: PlayerActivity,
        up: [f32; 3],
    ) -> (Vec<Key>, f32, f32) {
        let status = PlayerStatus {
            activity,
            ..PlayerStatus::default()
        };
        let aside = Aside::default();
        let moment = Moment::of(Some(&status), Viewport::default(), &aside);
        let (mut keys, mut steering) = (Vec::new(), Steering::default());
        tilt.turned(up);
        tilt.follow(1.0);
        tilt.steer(&moment, touch, true, &mut keys, &mut steering);
        (keys, steering.right, steering.forward)
    }

    fn all() -> TouchProfile {
        TouchProfile {
            tilting: Tilting::Everywhere,
            ..TouchProfile::default()
        }
    }

    #[test]
    fn a_phone_is_a_steering_wheel_however_far_back_it_lies() {
        let mut tilt = Tilt::default();
        for back in [0.0, 45.0, 85.0, 120.0] {
            for (lean, wants) in [(0.0, 0.0), (1.5, 0.0), (16.0, 0.5), (-40.0, -1.0)] {
                let (keys, right, forward) =
                    steer(&mut tilt, &all(), PlayerActivity::Driving, held(back, lean));
                assert!((right - wants).abs() < 1e-3, "{back} {lean}: {right}");
                assert_eq!((keys.len(), forward), (0, 0.0));
            }
        }
        let finer = TouchProfile {
            tilt_curve: Curve::Finer,
            ..all()
        };
        let (_, right, _) = steer(&mut tilt, &finer, PlayerActivity::Boating, held(45.0, 16.0));
        assert!((right - 0.25).abs() < 1e-3);
    }

    #[test]
    fn an_aeroplanes_nose_goes_by_how_the_phone_lay_at_first() {
        let mut tilt = Tilt::default();
        let mut fly = |back| steer(&mut tilt, &all(), PlayerActivity::Flying, held(back, 0.0)).0;
        assert!(fly(60.0).is_empty());
        assert_eq!(fly(40.0), [Key::Space]);
        assert_eq!(fly(80.0), [Key::C]);
        // Having landed and got in again, it is level as it lies now.
        steer(&mut tilt, &all(), PlayerActivity::OnFoot, held(80.0, 0.0));
        let (keys, ..) = steer(&mut tilt, &all(), PlayerActivity::Flying, held(80.0, 0.0));
        assert!(keys.is_empty());
        steer(&mut tilt, &all(), PlayerActivity::OnFoot, held(45.0, 0.0));
        steer(&mut tilt, &all(), PlayerActivity::Wingsuit, held(45.0, 0.0));
        let (_, _, ahead) = steer(&mut tilt, &all(), PlayerActivity::Wingsuit, held(90.0, 0.0));
        assert_eq!(ahead, 1.0);
    }

    #[test]
    fn it_steers_only_where_the_player_wants_it() {
        let leant = held(45.0, 30.0);
        let ground = TouchProfile {
            tilting: Tilting::Ground,
            ..TouchProfile::default()
        };
        for (touch, activity, steers) in [
            (TouchProfile::default(), PlayerActivity::Driving, false),
            (ground, PlayerActivity::Driving, true),
            (ground, PlayerActivity::Flying, false),
            (all(), PlayerActivity::Flying, true),
            (all(), PlayerActivity::OnFoot, false),
            (all(), PlayerActivity::Passenger, false),
            (all(), PlayerActivity::DrivingTrain, false),
            (all(), PlayerActivity::Helicopter, false),
        ] {
            let (_, right, _) = steer(&mut Tilt::default(), &touch, activity, leant);
            assert_eq!(right != 0.0, steers, "{touch:?} {activity:?}");
        }
        let mut tilt = Tilt::default();
        tilt.turned([f32::NAN, 0.0, 0.0]);
        tilt.turned([0.0; 3]);
        tilt.follow(1.0);
        assert_eq!(tilt.lean_deg(), None);
    }

    #[test]
    fn a_tremble_is_not_followed_at_once() {
        let mut tilt = Tilt::default();
        tilt.turned(held(45.0, 0.0));
        tilt.follow(0.016);
        tilt.turned(held(45.0, 10.0));
        tilt.follow(0.016);
        assert!(tilt.lean_deg().unwrap() < 4.0);
        (0..20).for_each(|_| tilt.follow(0.016));
        assert!((tilt.lean_deg().unwrap() - 10.0).abs() < 0.2);
        tilt.forget();
        assert_eq!(tilt.lean_deg(), None);
    }
}
