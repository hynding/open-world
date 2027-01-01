//! Water mains that burst under the road: now and then for no reason anyone knows, in
//! a strong earthquake, or because a script or a tool asks for it. The water comes up
//! through the edge of the road as it does out of a broken hydrant, drivers go round
//! it, and it stops when somebody has turned it off.

use super::PlayServer;
use super::hydrants::{IRON, Jet};
use crate::{ServerContext, spawn_replicated};
use ow_destruction::MainRules;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DQuat, DVec3, SeededRng, Transform, Vec3};
use ow_port_telemetry::Severity;
use ow_session::{Appearance, PrimitiveShape, StandIn};

/// How far off a player one likes best to burst, and at most, in metres.
const LIKES_M: f64 = 25.0;
const WITHIN_M: f64 = 90.0;
/// How far from a player it stays, in metres.
const CLEAR_OF_PLAYERS_M: f64 = 9.0;
/// How far across the broken road is, and how long and thick the wet patch about it,
/// in metres.
const HOLE_M: f32 = 1.3;
const WET_M: Vec3 = Vec3::new(2.4, 0.04, 9.0);
/// How far the wet patch stands out of the road, in metres.
const WET_UP_M: f64 = 0.01;
/// The colour of wet asphalt.
const WET: [f32; 4] = [0.012, 0.013, 0.016, 1.0];
/// How long word of it is shown, in seconds.
const TOLD_FOR_S: f64 = 6.0;
/// Mixed into the session's number for when one bursts by itself.
const MAINS_SALT: u64 = 0x006d_6169_6e73;

/// A request for a water main to burst near the first player, put in the server's
/// world as a resource by a tool or a check. It is taken on the next tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BurstMain;

/// When water mains burst in a session.
#[derive(Default)]
pub(super) struct WaterMains {
    pub(super) rules: MainRules,
    /// When the next one that is asked for bursts, in seconds of play.
    due_s: Option<f64>,
    /// The last hour of the world that was drawn for.
    hour: Option<i64>,
}

impl WaterMains {
    pub(super) fn new(rules: MainRules) -> Self {
        Self {
            rules,
            ..Self::default()
        }
    }

    /// Asks for one to burst at a moment, in seconds of play. Returns false when one
    /// is about to or the rules allow none.
    pub(super) fn ask(&mut self, at_s: f64) -> bool {
        let may = self.rules.enabled >= 0.5 && self.due_s.is_none();
        if may {
            self.due_s = Some(at_s);
        }
        may
    }
}

impl PlayServer {
    /// One tick of the water mains.
    pub(super) fn step_water_mains(&mut self, context: &mut ServerContext<'_>) {
        let now_s = context.clock.simulated_seconds();
        if context.world.remove_resource::<BurstMain>().is_some() {
            self.water_mains.ask(now_s);
        }
        let hour = (self.world_time(now_s).julian_day() * 24.0).floor() as i64;
        if self
            .water_mains
            .hour
            .replace(hour)
            .is_some_and(|last| last != hour)
        {
            let mut rng =
                SeededRng::new(self.config.weather_seed ^ MAINS_SALT).fork(hour.unsigned_abs());
            if !self.scenario_brings_its_own()
                && rng.chance((self.water_mains.rules.a_day / 24.0).clamp(0.0, 1.0))
            {
                self.water_mains.ask(now_s);
            }
        }
        if self.water_mains.due_s.is_none_or(|due_s| due_s > now_s) {
            return;
        }
        self.water_mains.due_s = None;
        let players = self.watchers();
        let Some((place, heading_rad)) =
            self.traffic
                .kerb_near(&players, (LIKES_M, WITHIN_M), CLEAR_OF_PLAYERS_M)
        else {
            return;
        };
        let rules = self.water_mains.rules;
        let frame = LocalFrame::at(place);
        let turned = frame.orientation() * DQuat::from_rotation_y(-heading_rad);
        let lies = |up_m: f64| {
            Transform::from_translation(frame.origin + frame.up * up_m)
                .with_rotation(turned.as_quat())
        };
        let (hole, _) = spawn_replicated(
            context.world,
            lies(0.0),
            Appearance::Figure {
                kind: StandIn::BrokenHydrant,
                size: Vec3::new(HOLE_M, rules.jet_m.max(0.5) as f32, HOLE_M),
                color: IRON,
                ground_drop: 0.0,
                dents: ow_session::Dents::NONE,
            },
        );
        let (wet, _) = spawn_replicated(
            context.world,
            lies(WET_UP_M - f64::from(WET_M.y) * 0.5),
            Appearance::Primitive {
                shape: PrimitiveShape::Cuboid,
                size: WET_M,
                color: WET,
            },
        );
        self.hydrants
            .run(Jet::new(vec![hole, wet], place, rules.jet_m, rules.runs_s).in_the_road());
        self.bursts_supply(place, rules.runs_s, context);
        self.is_washed_out(place, now_s);
        self.tell_everyone("A water main has burst under the road.", now_s + TOLD_FOR_S);
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!(
                "a water main burst {:.0} m from a player, at {:.6}, {:.6}",
                nearest_m(&players, place),
                place.latitude_deg(),
                place.longitude_deg()
            ),
        );
    }
}

/// How far the nearest of some places in Earth-centred metres is, in metres.
fn nearest_m(players: &[DVec3], place: Geodetic) -> f64 {
    let at = place.to_ecef();
    players
        .iter()
        .map(|player| player.distance(at))
        .fold(f64::INFINITY, f64::min)
}
