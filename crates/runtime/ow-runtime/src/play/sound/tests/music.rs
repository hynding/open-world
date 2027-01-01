//! Music that follows what happens.

use super::*;
use ow_session::Police;
use ow_sound::Mood;

/// Plays on until the music is of some mood, or for so long at most.
fn until_plays(listener: &mut Listener, mood: Mood, most_s: f64) -> bool {
    let frames = (most_s / FRAME_S) as u32;
    (0..frames).any(|_| {
        listener.frame();
        listener.sound.music.plays() == mood
    })
}

#[test]
fn music_follows_what_happens_to_the_player() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    listener.status.health = 1.0;
    listener.status.air = 1.0;
    listener.run(2.0);
    assert!(!listener.sound.music.is_open());
    assert!(until_plays(&mut listener, Mood::Calm, 90.0));
    assert!(
        listener
            .sound
            .captions()
            .contains(&"[quiet music]".to_owned())
    );
    let sought = |is_seen| Police::Sought { wanted: 2, is_seen };
    listener.status.police = sought(true);
    assert!(until_plays(&mut listener, Mood::Chase, 2.0));
    // They lose sight of the player, and give up at last.
    listener.status.police = sought(false);
    assert!(!until_plays(&mut listener, Mood::Wary, 4.0));
    assert!(until_plays(&mut listener, Mood::Wary, 10.0));
    listener.status.police = Police::Calm;
    assert!(!until_plays(&mut listener, Mood::Calm, 30.0));
    assert!(!listener.sound.music.is_open());
    // An aeroplane that stands on the ground is no music, one in the air is.
    listener.status.activity = PlayerActivity::Flying;
    assert!(!until_plays(&mut listener, Mood::Soaring, 3.0));
    listener.status.above_m = 200.0;
    listener.status.speed_m_s = 50.0;
    assert!(until_plays(&mut listener, Mood::Soaring, 1.0));
    listener.status.shaking_m_s = 0.3;
    assert!(until_plays(&mut listener, Mood::Peril, 2.0));
}

#[test]
fn music_gives_way_to_what_plays_near_by_and_is_lower_under_speech() {
    let mut listener = Listener::new(PlayerActivity::OnFoot);
    listener.status.police = Police::Sought {
        wanted: 3,
        is_seen: true,
    };
    assert!(until_plays(&mut listener, Mood::Chase, 2.0));
    listener.noises = vec![Noise {
        kind: NoiseKind::Says,
        at: aside(2.0),
        energy_j: 0.0,
    }];
    listener.run(1.0);
    assert!(listener.sound.music.ducked() > 0.9);
    listener.noises.clear();
    listener.run(4.0);
    assert!(listener.sound.music.ducked() < 0.1);
    listener.put(7, StandIn::Stage, Vec3::ONE, aside(30.0));
    listener.run(5.0);
    assert_eq!(listener.sound.music.plays(), Mood::Still);
    assert!(!listener.sound.music.is_open());
    listener.snapshot.entities.clear();
    assert!(until_plays(&mut listener, Mood::Chase, 2.0));
    // Nor is there any once it is turned off.
    let silent = Hearing {
        score: false,
        ..Hearing::default()
    };
    listener.sound.hear_as(&mut listener.audio, silent);
    listener.run(0.1);
    assert!(!listener.sound.music.is_open());
}
