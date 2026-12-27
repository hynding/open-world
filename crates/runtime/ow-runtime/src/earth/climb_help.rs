//! Climbing without the jump key, for whoever wants it.
//!
//! Somebody who walks and gets nowhere has something in front of them. The jump control
//! is pressed for them then, which climbs or vaults what can be climbed.

use ow_session::PlayerInput;

/// How far the player pushes forward at least, 0 to 1.
const PUSHES_FROM: f32 = 0.3;
/// Slower than this they get nowhere, in metres per second.
const STUCK_M_S: f32 = 0.25;
/// For how long they get nowhere before they are helped, in seconds.
const STUCK_S: f64 = 0.35;
/// How long the control is held, in seconds.
const HOLDS_S: f64 = 0.25;
/// How long it is before it is tried again, in seconds.
const AGAIN_S: f64 = 1.5;

/// What climbs for somebody.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct ClimbHelp {
    /// How long they have got nowhere, in seconds.
    stuck_s: f64,
    /// How long ago the control was pressed for them, in seconds.
    pressed_s: Option<f64>,
}

impl ClimbHelp {
    /// Presses the jump control for somebody on foot who goes at `speed_m_s`, or for
    /// nobody when they are not `on_foot`.
    pub fn climb(
        &mut self,
        input: &mut PlayerInput,
        on_foot: bool,
        speed_m_s: f32,
        elapsed_s: f64,
    ) {
        let elapsed_s = elapsed_s.max(0.0);
        self.pressed_s = self
            .pressed_s
            .map(|ago_s| ago_s + elapsed_s)
            .filter(|ago_s| *ago_s < AGAIN_S);
        if let Some(ago_s) = self.pressed_s {
            input.jump |= ago_s < HOLDS_S;
            self.stuck_s = 0.0;
            return;
        }
        let is_stuck = on_foot && input.forward > PUSHES_FROM && speed_m_s < STUCK_M_S;
        self.stuck_s = if is_stuck {
            self.stuck_s + elapsed_s
        } else {
            0.0
        };
        if self.stuck_s >= STUCK_S {
            self.pressed_s = Some(0.0);
            input.jump = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whoever_walks_against_a_wall_jumps_once_in_a_while_and_nobody_else_does() {
        let presses = |speed_m_s: f32, forward: f32, on_foot: bool| {
            let mut help = ClimbHelp::default();
            let (mut presses, mut held) = (0, false);
            for _ in 0..180 {
                let mut input = PlayerInput {
                    forward,
                    ..PlayerInput::default()
                };
                help.climb(&mut input, on_foot, speed_m_s, 1.0 / 60.0);
                presses += u32::from(input.jump && !held);
                held = input.jump;
            }
            presses
        };
        assert_eq!(presses(0.0, 1.0, true), 2);
        assert_eq!(presses(3.0, 1.0, true), 0);
        assert_eq!(presses(0.0, 0.0, true), 0);
        assert_eq!(presses(0.0, 1.0, false), 0);
    }
}
