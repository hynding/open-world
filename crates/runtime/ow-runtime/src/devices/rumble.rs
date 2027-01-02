//! What a gamepad's motors make of what happens to the player.

use ow_port_platform::Rumble;
use ow_session::PlayerStatus;
use ow_terrain::Ground;

/// How often what goes on for a while is sent again, in seconds, and how long each
/// lasts, so that one runs into the next.
const EVERY_S: f64 = 0.1;
const LASTS_S: f32 = 0.13;
/// The ground's speed in an earthquake that shakes the gamepad as hard as it goes, in
/// metres per second.
const SHAKES_FULLY_M_S: f32 = 0.8;
/// How much of a vehicle's damage or of a player's health goes in one blow that is
/// felt as hard as it goes, and the least that is felt at all.
const HARD_BLOW: f32 = 0.25;
const LEAST_BLOW: f32 = 0.004;
/// How strong the lightest blow is, of 1.
const LIGHT_BLOW: f32 = 0.35;
/// How long a blow lasts, light and hard, in seconds.
const BLOW_S: (f32, f32) = (0.12, 0.45);
/// Coming down on one's feet, and into water: strong and weak, of 1, and seconds.
const LANDING: Rumble = Rumble {
    strong: 0.3,
    weak: 0.1,
    seconds: 0.12,
};
const SPLASH: Rumble = Rumble {
    strong: 0.1,
    weak: 0.4,
    seconds: 0.2,
};
/// From what turning of an engine on it is felt, in revolutions per minute, at which it
/// is felt most, and how strong that is, of 1.
const ENGINE_RPM: (f32, f32) = (4_500.0, 8_000.0);
const ENGINE_MOST: f32 = 0.18;
/// A fishing line that is as long as it goes and no longer pulls: how strong, of 1,
/// and by how much the hook is farther off than the line is long, as a share.
const LINE_PULLS: f32 = 0.3;
const TAUT_FROM: f32 = 0.97;

/// How strongly rough ground is felt through a car, of 1, on earth and on sand, and
/// how fast it goes over it when it is felt most, in metres per second.
const EARTH_SHAKES: f32 = 0.3;
const SAND_SHAKES: f32 = 0.14;
const SHAKES_MOST_AT_M_S: f32 = 15.0;

/// What the status said that is compared with the next.
#[derive(Debug, Clone, Copy)]
struct Before {
    health: f32,
    vehicle_damage: f32,
    landings: u32,
    splashes: u32,
}

/// Turns one status after another into rumbles.
#[derive(Debug, Default)]
pub(crate) struct Rumbler {
    before: Option<Before>,
    /// The seconds left until what goes on is sent again.
    wait_s: f64,
}

/// How hard a blow is felt that took so much, from 0 to 1.
fn blow(took: f32) -> Option<Rumble> {
    if took < LEAST_BLOW {
        return None;
    }
    let hard = (took / HARD_BLOW).clamp(0.0, 1.0);
    let strong = LIGHT_BLOW + (1.0 - LIGHT_BLOW) * hard;
    Some(Rumble {
        strong,
        weak: strong * 0.6,
        seconds: BLOW_S.0 + (BLOW_S.1 - BLOW_S.0) * hard,
    })
}

impl Rumbler {
    /// The rumbles for what `status` says happened since the last one, `elapsed_seconds`
    /// ago.
    pub(crate) fn read(&mut self, status: &PlayerStatus, elapsed_seconds: f64) -> Vec<Rumble> {
        let now = Before {
            health: status.health,
            vehicle_damage: status.vehicle_damage,
            landings: status.landings,
            splashes: status.splashes,
        };
        let mut rumbles = Vec::new();
        if let Some(before) = self.before.replace(now) {
            rumbles.extend(blow(now.vehicle_damage - before.vehicle_damage));
            rumbles.extend(blow(before.health - now.health));
            if now.landings != before.landings {
                rumbles.push(LANDING);
            }
            if now.splashes != before.splashes {
                rumbles.push(SPLASH);
            }
        }
        self.wait_s -= elapsed_seconds.max(0.0);
        if self.wait_s <= 0.0 {
            self.wait_s = EVERY_S;
            let shakes = (status.shaking_m_s / SHAKES_FULLY_M_S).clamp(0.0, 1.0);
            let (from, to) = ENGINE_RPM;
            let turns = ((status.engine_rpm - from) / (to - from)).clamp(0.0, 1.0);
            let pulls = status
                .line
                .is_some_and(|line| line.to_hook_m.length() > line.length_m * TAUT_FROM);
            let rough = match status.ground {
                Ground::Paved => 0.0,
                Ground::Earth => EARTH_SHAKES,
                Ground::Sand => SAND_SHAKES,
            } * (status.speed_m_s.abs() / SHAKES_MOST_AT_M_S).min(1.0);
            let strong = shakes.max(rough * 0.5);
            let weak = (turns * ENGINE_MOST)
                .max(shakes * 0.5)
                .max(rough)
                .max(if pulls { LINE_PULLS } else { 0.0 });
            if strong > 0.0 || weak > 0.0 {
                rumbles.push(Rumble {
                    strong,
                    weak,
                    seconds: LASTS_S,
                });
            }
        }
        rumbles
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rough_ground_is_felt_while_a_car_goes_over_it() {
        let over = |ground: Ground, speed_m_s: f32| {
            let status = PlayerStatus {
                ground,
                speed_m_s,
                ..PlayerStatus::default()
            };
            let felt = Rumbler::default().read(&status, 0.016);
            felt.first().map_or(0.0, |rumble| rumble.weak)
        };
        assert_eq!(over(Ground::Paved, 15.0), 0.0);
        assert_eq!(over(Ground::Earth, 0.0), 0.0);
        assert!(over(Ground::Earth, 15.0) > over(Ground::Sand, 15.0));
        assert!(over(Ground::Sand, 15.0) > over(Ground::Sand, 5.0));
    }

    #[test]
    fn a_crash_is_felt_once_and_a_harder_one_more() {
        let mut rumbler = Rumbler::default();
        let whole = PlayerStatus {
            health: 1.0,
            ..PlayerStatus::default()
        };
        // The first status is what things are like, and not something that happened.
        assert!(rumbler.read(&whole, 0.016).is_empty());
        let mut crash = |damage: f32| {
            let hit = PlayerStatus {
                vehicle_damage: damage,
                ..whole.clone()
            };
            let felt = rumbler.read(&hit, 0.016);
            assert!(rumbler.read(&hit, 0.016).is_empty());
            rumbler.read(&whole, 0.016);
            felt
        };
        let (light, hard) = (crash(0.02), crash(0.4));
        assert_eq!((light.len(), hard.len()), (1, 1));
        assert!(hard[0].strong > light[0].strong && hard[0].seconds > light[0].seconds);
        assert!(hard[0].strong <= 1.0);
    }

    #[test]
    fn an_earthquake_shakes_the_gamepad_without_a_gap() {
        let mut rumbler = Rumbler::default();
        let shaking = PlayerStatus {
            shaking_m_s: 0.4,
            ..PlayerStatus::default()
        };
        let mut felt_s = 0.0;
        for _ in 0..60 {
            for rumble in rumbler.read(&shaking, 1.0 / 60.0) {
                assert_eq!(rumble.strong, 0.5);
                felt_s += rumble.seconds;
            }
        }
        assert!((1.0..1.6).contains(&felt_s), "{felt_s}");
        assert!(
            Rumbler::default()
                .read(&PlayerStatus::default(), 1.0)
                .is_empty()
        );
    }
}
