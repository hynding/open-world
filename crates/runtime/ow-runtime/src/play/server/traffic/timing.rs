//! What the lights of a junction show those who come to one of its stops, at a moment.

use super::junctions::{Dark, Stop};
use ow_geo::{LocalFrame, TileId};
use ow_math::DVec3;
use ow_traffic::{Control, Lamp, SignalPlan, SignalSite, Signals, TrafficRules};

/// The level of the tiles from whose middle it is measured how far along its street a junction
/// is: all those that are in step have the same one.
const IN_STEP_LEVEL: u8 = 12;
/// How closely the way a main street runs is taken for that, in radians, so that every junction
/// along it has the same.
const IN_STEP_RAD: f64 = std::f64::consts::PI / 12.0;

/// How the lights are run at a moment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::play::server) struct LightsNow {
    pub(in crate::play::server) rules: TrafficRules,
    pub(in crate::play::server) signals: Signals,
    /// The time, in seconds of play.
    pub(in crate::play::server) seconds: f64,
}

impl LightsNow {
    /// The same so many seconds later.
    #[cfg(test)]
    pub(in crate::play::server) fn later(mut self, by_s: f64) -> Self {
        self.seconds += by_s;
        self
    }

    /// The longest it takes until lights that are red are green again, in seconds.
    pub(in crate::play::server) fn round_s(&self) -> f64 {
        self.signals.round_s(&self.rules)
    }
}

/// How far along a street that runs in this compass direction a place on it is, in metres, from
/// somewhere that is the same for all the places near.
pub(super) fn along_street_m(tile: TileId, at: DVec3, heading_rad: f64) -> f64 {
    let around = tile.ancestor_at(IN_STEP_LEVEL).unwrap_or(tile);
    let local = LocalFrame::at(around.bounds().center()).to_local(at);
    // A street has no beginning: the same whichever way it is looked along.
    let heading_rad =
        ((heading_rad / IN_STEP_RAD).round() * IN_STEP_RAD).rem_euclid(std::f64::consts::PI);
    let heading_rad = if heading_rad > std::f64::consts::PI - IN_STEP_RAD * 0.5 {
        0.0
    } else {
        heading_rad
    };
    local.x * heading_rad.sin() - local.z * heading_rad.cos()
}

/// How a stop is run by the lights of its junction, if it is.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Lit {
    /// What the junction is like.
    pub(super) site: SignalSite,
    /// Whether those who turn left here have an arrow.
    pub(super) has_arrow: bool,
    /// Whether nobody who turns left by an arrow crosses those who come from here.
    pub(super) goes_with_lefts: bool,
}

impl Stop {
    /// The street of the junction that this is of, and what that is like, if it has lights.
    fn group(&self, rules: &TrafficRules) -> Option<(u8, SignalSite)> {
        let Control::Lights(group) = self.control else {
            return None;
        };
        let mut site = self.lit.site;
        if rules.left_lanes <= 0.5 {
            site.lefts = [false; 2];
        }
        Some((group, site))
    }

    /// The number of the street of the junction that this is of, if it has lights.
    pub(super) fn street(&self) -> Option<usize> {
        match self.control {
            Control::Lights(group) => Some(usize::from(group)),
            _ => None,
        }
    }

    /// The street whose turn for an arrow it is at the junction, whether it gets one or not.
    pub(super) fn arrow_turn(&self, now: &LightsNow) -> Option<u8> {
        let (_, site) = self.group(&now.rules)?;
        now.signals.arrow_turn(&now.rules, &site, now.seconds)
    }

    /// What the light shows the cars that come to this stop, if there is one.
    pub(in crate::play::server) fn lamp(&self, now: &LightsNow) -> Option<Lamp> {
        let (group, site) = self.group(&now.rules)?;
        let who = (group, self.lit.goes_with_lefts);
        Some(now.signals.lamp(&now.rules, &site, who, now.seconds))
    }

    /// What the arrow shows those who turn left here, if they have one.
    pub(super) fn arrow(&self, now: &LightsNow) -> Option<Lamp> {
        let (group, site) = self.group(&now.rules)?;
        (self.lit.has_arrow && site.lefts.get(usize::from(group)) == Some(&true))
            .then(|| now.signals.arrow(&now.rules, &site, group, now.seconds))
    }

    /// Whether those of this street who turn left have a green arrow or had one until now.
    pub(super) fn lefts_go(&self, now: &LightsNow) -> bool {
        self.group(&now.rules).is_some_and(|(group, site)| {
            now.signals.arrow(&now.rules, &site, group, now.seconds) != Lamp::Red
        })
    }

    /// What counts for those who turn left from a lane of their own, or for the others.
    pub(super) fn lamp_for(&self, from_left_lane: bool, now: &LightsNow) -> Option<Lamp> {
        let lamp = self.lamp(now)?;
        let arrow = self.arrow(now).filter(|_| from_left_lane);
        Some(arrow.map_or(lamp, |arrow| arrow.max(lamp)))
    }

    /// How long the cars that come to this stop still have red, in seconds, if there are lights.
    pub(in crate::play::server) fn red_left_s(&self, now: &LightsNow) -> Option<f64> {
        let (group, site) = self.group(&now.rules)?;
        let who = (group, self.lit.goes_with_lefts);
        Some((now.signals).red_left_s(&now.rules, &site, who, now.seconds))
    }

    /// How long people have to walk across the road that ends here, in seconds, if there are
    /// lights.
    pub(in crate::play::server) fn walk_left_s(&self, now: &LightsNow) -> Option<f64> {
        let (group, site) = self.group(&now.rules)?;
        Some((now.signals).walk_left_s(&now.rules, &site, group, now.seconds))
    }

    /// The same for the road across.
    pub(super) fn walk_beside_s(&self, now: &LightsNow) -> Option<f64> {
        let (group, site) = self.group(&now.rules)?;
        Some((now.signals).walk_left_s(&now.rules, &site, 1 - group.min(1), now.seconds))
    }
}

impl super::Traffic {
    /// The rules traffic keeps, how its lights are run now and which are out.
    pub(in crate::play::server) fn lights_now(&self, seconds: f64) -> (LightsNow, Dark) {
        (self.lights_at(seconds), self.dark.clone())
    }

    /// How the lights are run at a time in seconds.
    pub(super) fn lights_at(&self, seconds: f64) -> LightsNow {
        LightsNow {
            rules: self.rules,
            signals: self.signals,
            seconds,
        }
    }

    /// Has the lights run by the plan for an hour at which `share` of the cars a road can hold
    /// are on it.
    pub(super) fn plan_lights(&mut self, share: f64, seconds: f64) {
        let plan = SignalPlan::when(share);
        self.signals.go_over_to(plan, seconds, &self.rules);
    }
}
