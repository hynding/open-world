//! The cab of a train or a tram: what whoever sits in it does with the
//! throttle, the brakes, the points and the horn, and what they read there.

use super::{Load, Railway, STOPS_APART_M, TRAINS_APART_M};
use ow_port_net::PeerId;
use ow_session::PlayerInput;
use ow_traffic::PointsAhead;

/// How many times as hard as a careful driver a player may pick up speed.
pub(in crate::play::server) const DRIVEN_FASTER: f64 = 2.0;
/// What a train that nobody drives or brakes loses, in metres per second
/// squared.
pub(in crate::play::server) const ROLLS_M_S2: f64 = 0.015;
/// A driver is told to brake for a station this many times as far before it as the brakes take,
/// and so many metres more, to have time to read it.
pub(super) const BRAKES_EARLY: f64 = 1.3;
pub(super) const BRAKES_BEFORE_M: f64 = 15.0;
/// How far ahead a driver is told of points and sets them, in metres.
const POINTS_WITHIN_M: f64 = 600.0;
/// How far a control is pushed before it counts, 0 to 1.
const PUSHED: f32 = 0.5;
/// How long a train stands where a player has left it, in seconds.
const LEFT_STANDING_S: f64 = 30.0;
/// The speeds that a driver is told are rounded to this, in kilometres per
/// hour.
const ROUNDED_KM_H: f64 = 5.0;

/// What a driver does.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(in crate::play::server) struct Controls {
    /// How far the throttle is open, 0 to 1, or how hard the brakes are on,
    /// down to -1.
    pub(in crate::play::server) throttle: f64,
}

/// What of the controls a driver held down when they were last looked at.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(in crate::play::server) struct Hands {
    /// Which side they steered to: -1 for left, 1 for right, 0 for neither.
    pub(in crate::play::server) steers: i8,
    /// Whether they sounded the horn.
    pub(in crate::play::server) hoots: bool,
}

impl Controls {
    pub(in crate::play::server) fn of(input: &PlayerInput) -> Self {
        Self {
            throttle: f64::from(input.forward).clamp(-1.0, 1.0),
        }
    }
}

impl Hands {
    pub(in crate::play::server) fn of(input: &PlayerInput) -> Self {
        Self {
            steers: i8::from(input.right > PUSHED) - i8::from(input.right < -PUSHED),
            hoots: input.jump,
        }
    }
}

/// What a driver reads where the track goes no farther.
pub(in crate::play::server) const TRACK_ENDS: &str = "The track ends here";

/// A speed as a driver reads it.
pub(in crate::play::server) fn limit_words(limit_m_s: f64) -> String {
    let km_h = (limit_m_s * 3.6 / ROUNDED_KM_H).round() * ROUNDED_KM_H;
    format!("Limit {km_h:.0} km/h")
}

/// A way ahead as a driver reads it.
pub(in crate::play::server) fn distance_words(away_m: f64) -> String {
    if away_m < 1_000.0 {
        format!("{:.0} m", (away_m / 10.0).round() * 10.0)
    } else {
        format!("{:.1} km", away_m / 1_000.0)
    }
}

/// Which way points are set.
fn points_words(points: &PointsAhead<ow_geo::TileId>) -> String {
    let set = match (points.set, points.options.len()) {
        (0, _) => "left",
        (at, count) if at + 1 == count => "right",
        _ => "the middle",
    };
    let away = distance_words(points.ahead_m);
    format!("Points in {away} set to {set}, steer to change them")
}

impl Railway {
    /// Has the players who drive be in the cabs of their trains, and the
    /// trains whose drivers have left go on by themselves.
    pub(super) fn sit_in_cabs(&mut self) {
        for train in &mut self.trains {
            let driver = self.controls.get(&train.id).copied();
            match (train.driver, driver) {
                (None, Some(_)) => {
                    let way: Vec<_> = train.consist.way().collect();
                    train.consist.go_by(way, false);
                    train.rests_s = None;
                    train.stood_s = None;
                    train.turns = false;
                    train.waits_s = 0.0;
                }
                (Some(_), None) => {
                    train.rests_s = Some(LEFT_STANDING_S);
                    train.from_stop_m = STOPS_APART_M;
                }
                _ => {}
            }
            train.driver = driver;
        }
    }

    /// The train a player drives.
    fn driven_by(&mut self, peer: PeerId) -> Option<&mut super::Train> {
        self.trains
            .iter_mut()
            .find(|train| train.driver.is_some_and(|(driver, _)| driver == peer))
    }

    /// Moves the points ahead of a driver's train one track to the left or
    /// the right.
    pub(in crate::play::server) fn set_points(&mut self, peer: PeerId, steers: i8) {
        let Some(index) = self
            .trains
            .iter()
            .position(|train| train.driver.is_some_and(|(driver, _)| driver == peer))
        else {
            return;
        };
        let Some(train) = self.trains.get_mut(index) else {
            return;
        };
        let Some(points) = train.consist.points_ahead(&self.rails, POINTS_WITHIN_M) else {
            return;
        };
        let number = points.set.saturating_add_signed(isize::from(steers));
        if number != points.set && number < points.options.len() {
            train.consist.take(&points, number);
            train.note_limits(&self.rails, &self.rules);
        }
    }

    /// Has a driver go to the cab at the other end of a train that stands.
    /// Returns whether they drive one.
    pub(in crate::play::server) fn change_ends(&mut self, peer: PeerId) -> bool {
        let Some(index) = self
            .trains
            .iter()
            .position(|train| train.driver.is_some_and(|(driver, _)| driver == peer))
        else {
            return false;
        };
        if let Some(train) = self.trains.get_mut(index)
            && train.stands()
        {
            train.turn_back(&self.rails);
        }
        true
    }

    /// Sounds the horn of a driver's train.
    pub(in crate::play::server) fn hoot(&mut self, peer: PeerId) {
        let at = self
            .driven_by(peer)
            .and_then(|train| train.cars.first())
            .map(|car| car.transform.translation);
        self.horns.extend(at);
    }

    /// What the driver of a train reads.
    pub(in crate::play::server) fn cab_words(&self, id: u64) -> Option<String> {
        let train = self.trains.iter().find(|train| train.id == id)?;
        let mut words = if train.at_the_end && train.stands() {
            TRACK_ENDS.to_owned()
        } else {
            limit_words(train.allowed_m_s)
        };
        let waits = train
            .held_m
            .is_some_and(|held_m| held_m < TRAINS_APART_M * 2.0);
        if waits && train.load == Load::Freight || waits && train.stands() {
            words = "Wait here, another train has the track ahead".to_owned();
        }
        if let Some(points) = train.consist.points_ahead(&self.rails, POINTS_WITHIN_M) {
            words = format!("{words}. {}", points_words(&points));
        } else if train.stands() {
            words = format!("{words}. Press Q to drive from the other end");
        }
        Some(words)
    }
}
