//! Whether a player on foot is in a fight, so that whoever plays on a touch screen, where there
//! is no room for every button at all times, gets one to guard with.

use ow_port_platform::{InputEvent, Key};
use ow_session::{PlayerActivity, PlayerStatus};

/// How long a fight is taken to go on after the last blow, in seconds.
const LASTS_S: f64 = 10.0;
/// How much health a blow takes at the least, as a share of all of it. Cold and hunger take it
/// by far smaller steps.
const BLOW: f32 = 0.01;

/// What is known of the fight a player is in.
#[derive(Debug, Default)]
pub(crate) struct Brawl {
    left_s: f64,
    health: Option<f32>,
}

impl Brawl {
    /// Takes in how the player is, `seconds` after the last time. Returns whether they are in a
    /// fight.
    pub(crate) fn follow(&mut self, status: Option<&PlayerStatus>, seconds: f64) -> bool {
        self.left_s = (self.left_s - seconds.max(0.0)).max(0.0);
        let on_foot = status.filter(|status| status.activity == PlayerActivity::OnFoot);
        let health = on_foot.map(|status| status.health);
        if let (Some(was), Some(now)) = (self.health, health)
            && was - now >= BLOW
        {
            self.left_s = LASTS_S;
        }
        self.health = health;
        if on_foot.is_none() {
            self.left_s = 0.0;
        }
        self.left_s > 0.0
    }

    /// Takes in what the player pressed: whoever strikes with nothing in the hand to throw or
    /// fire means to fight.
    pub(crate) fn strikes(&mut self, input: &[InputEvent], status: Option<&PlayerStatus>) {
        let struck = input.contains(&InputEvent::Key {
            key: Key::R,
            pressed: true,
        });
        let may = status.is_some_and(|status| {
            status.activity == PlayerActivity::OnFoot
                && status.throws.is_none()
                && status.panel.is_empty()
        });
        if struck && may {
            self.left_s = LASTS_S;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with(health: f32) -> PlayerStatus {
        PlayerStatus {
            health,
            activity: PlayerActivity::OnFoot,
            ..PlayerStatus::default()
        }
    }

    #[test]
    fn a_blow_begins_a_fight_that_ends_after_a_while() {
        let mut brawl = Brawl::default();
        assert!(!brawl.follow(Some(&with(1.0)), 0.1));
        // Cold takes a little at a time.
        assert!(!brawl.follow(Some(&with(0.999)), 0.1));
        assert!(brawl.follow(Some(&with(0.9)), 0.1));
        assert!(brawl.follow(Some(&with(0.9)), 5.0));
        assert!(!brawl.follow(Some(&with(0.9)), 5.0));
    }

    #[test]
    fn whoever_strikes_is_in_a_fight_until_they_are_off_their_feet() {
        let strike = [InputEvent::Key {
            key: Key::R,
            pressed: true,
        }];
        let mut brawl = Brawl::default();
        brawl.strikes(&strike, Some(&with(1.0)));
        assert!(brawl.follow(Some(&with(1.0)), 0.1));
        let driving = PlayerStatus {
            activity: PlayerActivity::Driving,
            ..with(1.0)
        };
        assert!(!brawl.follow(Some(&driving), 0.1));
        brawl.strikes(&strike, Some(&driving));
        assert!(!brawl.follow(Some(&with(1.0)), 0.1));
    }
}
