//! Traffic lights that fail at one junction near a player: they flash red, whoever comes stops
//! and goes in turn, and after a while they are mended.

use super::super::PlayServer;
use super::super::occasions::nearest_m;
use super::super::town::festive::way_to;
use super::{Due, Surprise};
use crate::ServerContext;
use crate::play::server::far_rescue::spots::direction_words;
use ow_geo::Geodetic;

/// How far off a player the junction may be, in metres.
const WITHIN_M: f64 = 160.0;
/// How near somebody has to be to see that they work again, in metres.
const NOTICED_M: f64 = 90.0;

/// The lights that fail, if any do.
#[derive(Default)]
pub(super) struct Failing {
    /// Where they are and when they are mended, in seconds of play.
    now: Option<(Geodetic, f64)>,
    due: Due,
}

impl Failing {
    pub(super) fn has_one(&self) -> bool {
        self.now.is_some()
    }
}

impl PlayServer {
    /// Has the lights of a junction fail when that is due, and has them mended.
    pub(super) fn look_for_failing_lights(
        &mut self,
        asked: Option<Surprise>,
        looked_s: f64,
        context: &mut ServerContext<'_>,
    ) {
        let now_s = context.clock.simulated_seconds();
        let rules = self.surprises.rules.signals;
        if let Some((at, mended_at_s)) = self.surprises.failing.now {
            if now_s >= mended_at_s {
                self.surprises.failing.now = None;
                self.traffic.lights_fail_at(None);
                self.surprises.watch.failing_lights = None;
                let said = "The traffic lights work again.";
                if nearest_m(&self.watchers(), at.to_ecef()) < NOTICED_M {
                    self.tell_near(at, said, context);
                }
            }
            return;
        }
        let players = self.watchers();
        let is_asked = asked == Some(Surprise::FailingLights);
        // Water in the boxes is what fails them: where it rains hardest counts.
        let skies = self.skies();
        let rain_mm_h = |at: &ow_math::DVec3| skies.at(*at).rain_mm_h;
        let every_s = rules.every_s(players.iter().map(rain_mm_h).fold(0.0, f64::max));
        let lot = self.surprises.rng.next_f64();
        let can = rules.enabled >= 0.5 && !players.is_empty();
        let is_due = can
            && self
                .surprises
                .failing
                .due
                .step(looked_s, (every_s, rules.not_before_s), lot);
        if !is_asked && !is_due {
            return;
        }
        let Some((junction, at)) = self.traffic.lights_near(&players, WITHIN_M) else {
            return;
        };
        // Those that are dark cannot fail.
        if !self.has_power_at(at) {
            return;
        }
        let next_s = self.surprises.waits_s(every_s);
        self.surprises.failing.due.in_s = Some(next_s);
        self.surprises.failing.now = Some((at, now_s + rules.mended_s.max(0.0)));
        self.traffic.lights_fail_at(Some((junction, rules)));
        self.surprises.watch.failing_lights = Some(at);
        Self::log_occasion("the traffic lights of a junction fail", at, context);
        self.tell_around(at, context, |player| {
            let (away_m, way_rad) = way_to(player.place, at);
            format!(
                "The traffic lights {away_m:.0} m to the {} flash red. Stop there and go in turn.",
                direction_words(way_rad)
            )
        });
    }
}
