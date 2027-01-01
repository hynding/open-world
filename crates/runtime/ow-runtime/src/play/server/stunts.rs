//! The stunts of players: what they do is watched, told when it was large enough, and the best
//! of each kind is kept with them.

use super::craft::Air;
use super::{PlayServer, Player};
use crate::ServerContext;
use ow_character::Mode;
use ow_games::{Doing, Moved, Stunt, StuntBests, StuntKind, StuntTally};
use ow_geo::LocalFrame;
use ow_math::Vec3;
use ow_port_telemetry::Severity;
use std::collections::VecDeque;

/// How long a stunt is told of, in seconds.
const TOLD_FOR_S: f64 = 5.0;
/// A car whose middle is farther than this above the ground with no wheel on it is in the air
/// and not on its roof, in metres.
const ALOFT_FROM_M: f64 = 1.1;

/// What a server counts of stunts, for whoever watches it.
#[derive(Debug, Clone, Default)]
pub struct StuntWatch {
    /// The best of whoever did the last stunt.
    pub bests: StuntBests,
    /// What they were told of it.
    pub told: String,
}

/// What somebody does and did of stunts.
#[derive(Debug, Clone, Default)]
pub(super) struct Stunts {
    /// The best of each kind.
    pub(super) bests: StuntBests,
    tally: StuntTally,
    /// Those a scenario has not heard of yet.
    done: VecDeque<(StuntKind, f64)>,
    /// How far what they ride had turned over, in radians.
    turned_rad: f64,
}

impl Stunts {
    /// Somebody who did this much before.
    pub(super) fn new(bests: StuntBests) -> Self {
        let bests = if bests.is_sound() {
            bests
        } else {
            StuntBests::default()
        };
        Self {
            bests,
            ..Self::default()
        }
    }

    /// The next stunt that a scenario has not heard of.
    pub(super) fn next_done(&mut self) -> Option<(StuntKind, f64)> {
        self.done.pop_front()
    }

    /// The lines of the phone's page of what they did best.
    pub(super) fn lines(&self) -> Vec<String> {
        let lines: Vec<String> = StuntKind::ALL
            .into_iter()
            .filter_map(|kind| {
                let best = self.bests.of(kind)?;
                Some(match kind {
                    StuntKind::Wheelie => format!("On the back wheel: {best:.0} m"),
                    StuntKind::Stoppie => format!("On the front wheel: {best:.0} m"),
                    StuntKind::Jump => format!("Longest jump: {best:.0} m"),
                    StuntKind::Flips => format!("Turned over in one jump: {best:.0} times"),
                    StuntKind::Drift => format!("Longest drift: {best:.0} m"),
                    StuntKind::BaseJump => format!("Deepest jump with a parachute: {best:.0} m"),
                    StuntKind::Skim => format!("Close to the ground in a wingsuit: {best:.0} m"),
                })
            })
            .collect();
        if lines.is_empty() {
            return vec![
                "None yet. Ride on one wheel, jump off a hump, drift,".to_owned(),
                "or leap off a high roof with a parachute.".to_owned(),
            ];
        }
        lines
    }
}

/// What a player is told of stunts that ended together.
fn told(stunts: &[Stunt], is_best: bool) -> Option<String> {
    let first = stunts.first()?;
    let (amount, seconds) = (first.amount, first.seconds);
    let flips = stunts.iter().find(|stunt| stunt.kind == StuntKind::Flips);
    let line = match first.kind {
        StuntKind::Wheelie => format!("Wheelie: {amount:.0} m."),
        StuntKind::Stoppie => format!("On the front wheel: {amount:.0} m."),
        StuntKind::Jump => match flips.map(|flips| flips.amount) {
            Some(turns) if turns >= 2.0 => {
                format!("Jump: {amount:.0} m, turned over {turns:.0} times.")
            }
            Some(_) => format!("Jump: {amount:.0} m, turned right over."),
            None => format!("Jump: {amount:.0} m, {seconds:.1} seconds in the air."),
        },
        StuntKind::Flips => return None,
        StuntKind::Drift => format!("Drift: {amount:.0} m."),
        StuntKind::BaseJump => {
            let opened_m = first.opened_m.unwrap_or(0.0);
            format!("You jumped {amount:.0} m deep and opened {opened_m:.0} m up.")
        }
        StuntKind::Skim => format!("Close to the ground for {amount:.0} m."),
    };
    Some(if is_best {
        format!("{line} Your best yet.")
    } else {
        line
    })
}

impl PlayServer {
    /// How somebody moves now, how fast over the ground in metres per second, and how far what
    /// they ride has turned over by now, in radians.
    fn doing_of(&self, player: &Player, dt: f64, context: &ServerContext<'_>) -> (Doing, f64, f64) {
        if let Some(unit) = player.riding.and_then(|index| self.crafts.get(index)) {
            let velocity = unit.craft.velocity();
            let speed_m_s = velocity.x.hypot(velocity.z);
            return match unit.craft.flight() {
                Some(flight) if flight.is_up => {
                    let turned_rad = flight.turned_rad - player.stunts.turned_rad;
                    (Doing::Aloft { turned_rad }, speed_m_s, flight.turned_rad)
                }
                Some(flight) => {
                    let (back, front) = (flight.is_on_back(), flight.is_on_front());
                    (Doing::OnWheels { back, front }, speed_m_s, 0.0)
                }
                None => (Doing::Driving { aside_rad: 0.0 }, speed_m_s, 0.0),
            };
        }
        if let Some(unit) = player.driving.and_then(|index| self.cars.get(index)) {
            let Ok(state) = context.ports.physics.body_state(unit.body) else {
                return (Doing::Nothing, 0.0, 0.0);
            };
            let turned = state.transform.rotation;
            let velocity = state.linear_velocity;
            let level = LocalFrame::at(unit.place).direction_to_local(velocity.as_dvec3());
            let speed_m_s = level.x.hypot(level.z);
            if unit.car.grounded.iter().any(|is_down| *is_down) {
                let ahead = f64::from(velocity.dot(turned.rotate(-Vec3::Z)));
                let aside = f64::from(velocity.dot(turned.rotate(Vec3::X)));
                // Backwards it is no drift.
                let aside_rad = if ahead > 0.0 { aside.atan2(ahead) } else { 0.0 };
                return (Doing::Driving { aside_rad }, speed_m_s, 0.0);
            }
            let place = ow_geo::Geodetic::from_ecef(state.transform.translation);
            let ground_m = self
                .ground
                .height_m(place.latitude_rad, place.longitude_rad);
            let is_aloft = ground_m.is_none_or(|ground_m| place.height_m - ground_m > ALOFT_FROM_M);
            if !is_aloft {
                return (Doing::Nothing, speed_m_s, 0.0);
            }
            // Over its nose or over its side, whichever is more.
            let spin = state.angular_velocity;
            let over = f64::from(spin.dot(turned.rotate(Vec3::X)));
            let round = f64::from(spin.dot(turned.rotate(Vec3::Z)));
            let turned_rad = if over.abs() > round.abs() {
                over
            } else {
                round
            } * dt;
            return (Doing::Aloft { turned_rad }, speed_m_s, 0.0);
        }
        let doing = match (&player.air, player.character.mode) {
            (Some(Air::Freefall(_)), _) => Doing::Falling,
            (Some(Air::Wingsuit(_)), _) => Doing::Gliding,
            (Some(Air::Parachute(_)), _) => Doing::UnderCanopy,
            (Some(_), _) | (None, Mode::Falling | Mode::Climbing) => Doing::Nothing,
            (None, Mode::OnFoot | Mode::Swimming) => {
                if player.along.is_some() {
                    Doing::Driving { aside_rad: 0.0 }
                } else {
                    Doing::Standing
                }
            }
        };
        (doing, f64::from(player.speed_m_s), 0.0)
    }

    /// Watches everyone for stunts for one tick.
    pub(super) fn step_stunts(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let rules = self.stunt_counts;
        if rules.enabled < 0.5 {
            return;
        }
        let seconds = context.clock.simulated_seconds();
        let doing: Vec<_> = self
            .players
            .iter()
            .map(|(peer, player)| (*peer, self.doing_of(player, dt, context)))
            .collect();
        for (peer, (doing, speed_m_s, turned_rad)) in doing {
            let Some(player) = self.players.get_mut(&peer) else {
                continue;
            };
            player.stunts.turned_rad = turned_rad;
            let moved = Moved {
                dt_s: dt,
                doing,
                moved_m: speed_m_s * dt,
                speed_m_s,
                height_m: player.place.height_m,
                above_m: f64::from(player.above_m),
                is_well: player.character.is_alive(),
            };
            let over = player.stunts.tally.step(&moved, &rules);
            let over: Vec<Stunt> = over.into_iter().flatten().collect();
            if over.is_empty() {
                continue;
            }
            let mut is_best = false;
            for stunt in &over {
                is_best |= player.stunts.bests.take(stunt);
                player.stunts.done.push_back((stunt.kind, stunt.amount));
            }
            if let Some(line) = told(&over, is_best) {
                context.ports.telemetry.log(
                    Severity::Info,
                    "play",
                    &format!("a player did a stunt: {line}"),
                );
                player.said = Some((line.clone(), seconds + TOLD_FOR_S));
                let bests = player.stunts.bests;
                let watch = StuntWatch { bests, told: line };
                context.world.insert_resource(watch);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_jump_is_told_with_its_turns_and_as_the_best() {
        let jump = Stunt {
            kind: StuntKind::Jump,
            amount: 31.4,
            seconds: 1.52,
            opened_m: None,
        };
        let flips = |amount| Stunt {
            kind: StuntKind::Flips,
            amount,
            ..jump
        };
        assert_eq!(
            told(&[jump], false).as_deref(),
            Some("Jump: 31 m, 1.5 seconds in the air.")
        );
        assert_eq!(
            told(&[jump, flips(2.0)], true).as_deref(),
            Some("Jump: 31 m, turned over 2 times. Your best yet.")
        );
        assert_eq!(told(&[], true), None);
    }
}
