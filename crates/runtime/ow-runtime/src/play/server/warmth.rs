//! How the weather and the water warm and cool the players.

use super::{PlayServer, Player};
use crate::ServerContext;
use ow_character::{AT_EASE_C, Exposure, Feels, Mode, WarmthRules};
use ow_geo::{Geodetic, LocalFrame};
use ow_port_telemetry::Severity;

/// The temperature of the water in pools and ponds, in degrees Celsius.
const POOL_C: f64 = 26.0;
/// Rain harder than this wets people, in millimetres an hour.
const WETTING_MM_H: f64 = 0.2;
/// How far up a roof still keeps the rain off, and how far over the feet to look from,
/// in metres.
const ROOF_REACH_M: f64 = 12.0;
const HEAD_M: f64 = 1.9;
/// What a player is told goes in steps of one over this.
const TOLD_STEPS: f64 = 16.0;

/// What a player is told of how warm they are: -1 where the body is too cold, 1 where it
/// is overheated, and beyond those when it is worse.
pub(super) fn told(player: &Player, rules: &WarmthRules) -> f32 {
    let off_c = player.warmth.body_c - AT_EASE_C;
    let limit_c = if off_c < 0.0 {
        AT_EASE_C - rules.cold_c
    } else {
        rules.overheated_c - AT_EASE_C
    };
    // Rounded towards ease: only who is too cold is told -1.
    let steps = (off_c.abs() / limit_c.max(0.1) * TOLD_STEPS).floor();
    (steps.copysign(off_c) / TOLD_STEPS) as f32
}

impl PlayServer {
    /// One tick of what the weather and the water do to every player.
    pub(super) fn step_warmth(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let rules = self.warmth_rules;
        let physics = context.ports.physics.as_ref();
        let has_roofs = physics.capabilities().collisions;
        let mut said = Vec::new();
        for player in self.players.values_mut() {
            let weather = player.weather;
            let rains = weather.rain_mm_h > WETTING_MM_H;
            let (latitude_rad, longitude_rad) =
                (player.place.latitude_rad, player.place.longitude_rad);
            let around =
                if player.driving.is_some() || player.along.is_some_and(|along| !along.is_shown) {
                    Exposure::Sheltered
                } else if player.character.mode == Mode::Swimming && player.riding.is_none() {
                    let in_pool = self.ground.basin_at(latitude_rad, longitude_rad).is_some();
                    Exposure::Water {
                        water_c: if in_pool { POOL_C } else { weather.sea_c },
                    }
                } else {
                    let head =
                        Geodetic::new(latitude_rad, longitude_rad, player.place.height_m + HEAD_M);
                    let is_covered = || {
                        let up = LocalFrame::at(head).up.as_vec3();
                        physics
                            .raycast(head.to_ecef(), up, ROOF_REACH_M, player.body)
                            .is_some()
                    };
                    Exposure::Air {
                        air_c: weather.temperature_c,
                        in_rain: rains && !(has_roofs && is_covered()),
                        sprints: player.sprinting,
                    }
                };
            let was = player.warmth.feels(&rules);
            player.warmth.step(dt, around, &rules);
            let now = player.warmth.feels(&rules);
            if now != was {
                said.push(match now {
                    Feels::Cold => "a player is too cold to get their breath back well",
                    Feels::Overheated => "a player is overheated",
                    Feels::Well => "a player is warm and well again",
                });
            }
        }
        for words in said {
            context.ports.telemetry.log(Severity::Info, "play", words);
        }
    }
}
