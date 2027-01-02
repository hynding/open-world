//! A player without a screen in a session with a server.

use super::together::table;
use crate::LightPlayer;

#[test]
fn a_light_player_joins_walks_and_talks() {
    let mut table = table(Box::new(ow_null::NullPhysics::new()), |_| {}).unwrap();
    let mut player = LightPlayer::new(Box::new(table.hub.join()), "Ada", 7);
    for _ in 0..600 {
        table.step();
        player.frame(1.0 / 60.0);
    }
    assert!(player.in_world_s().is_some(), "{:?}", player.status());
    player.count_anew();
    player.input_mut().forward = 1.0;
    player.say("Hello.");
    for _ in 0..240 {
        table.step();
        player.frame(1.0 / 60.0);
    }
    let seen = player.measures();
    assert!(seen.went_m > 3.0, "{seen:?}");
    assert!((60..=100).contains(&seen.updates), "{seen:?}");
    assert!(seen.longest_silence_s < 0.2, "{seen:?}");
    assert!(player.said().iter().any(|line| line.text == "Hello."));
    player.leave();
    // What was on its way comes first.
    for _ in 0..30 {
        table.step();
        player.frame(1.0 / 60.0);
    }
    assert!(player.ended().is_some());
}
