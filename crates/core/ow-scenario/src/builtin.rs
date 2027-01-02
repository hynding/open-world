//! The scenarios that come with the framework.

use crate::Scenario;

/// Free play: no goals.
const FREE_PLAY: &str = "\
scenario free-play
title Free play
";

/// The first things a new player needs on foot.
const TUTORIAL_ON_FOOT: &str = "\
scenario tutorial-on-foot
title Controls: on foot
step look 180 | Move the mouse to look around.
step travel 15 | Walk with W, A, S and D.
step sprint 3 | Hold Shift while moving to sprint. Watch your stamina.
step jump 2 | Press Space to jump.
step wait 2 | Press V to switch between the camera behind you and the view from your eyes.
";

/// Getting into the water and out again.
const TUTORIAL_SWIMMING: &str = "\
scenario tutorial-swimming
title Controls: swimming
step swim 5 | Walk into the sea until you float, then swim with W, A, S and D.
step swim 20 | Hold Shift to swim faster.
step travel 5 | Swim back to the shore and walk out.
";

/// Driving the car.
const TUTORIAL_DRIVING: &str = "\
scenario tutorial-driving
title Controls: driving
step enter | Walk up to the car and press E to get in.
step drive 30 | Hold W to accelerate. Steer with A and D.
step speed 50 | Reach 50 km/h.
step drive 100 | S brakes, and reverses once you have stopped. Space is the handbrake.
step exit | Stop and press E to get out.
";

/// The text of every built-in scenario.
pub const BUILT_IN: [&str; 4] = [
    FREE_PLAY,
    TUTORIAL_ON_FOOT,
    TUTORIAL_SWIMMING,
    TUTORIAL_DRIVING,
];

/// The built-in scenario with the given id.
pub fn built_in(id: &str) -> Option<Scenario> {
    BUILT_IN
        .iter()
        .filter_map(|text| Scenario::parse(text).ok())
        .find(|scenario| scenario.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_built_in_scenario_reads() {
        for text in BUILT_IN {
            let scenario = Scenario::parse(text).unwrap();
            assert!(!scenario.title.is_empty());
        }
        assert!(built_in("free-play").unwrap().steps.is_empty());
        assert_eq!(built_in("tutorial-driving").unwrap().steps.len(), 5);
        assert!(built_in("nope").is_none());
    }
}
