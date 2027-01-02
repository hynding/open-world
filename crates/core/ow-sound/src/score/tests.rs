use super::*;
use crate::Measured;

fn follows(mood: Mood, push: f32) -> Follows {
    Follows {
        mood,
        push,
        is_dark: false,
    }
}

fn second(score: &mut Score) -> Vec<[f32; 2]> {
    let mut out = vec![[0.0; 2]; SCORE_HZ as usize];
    for part in out.chunks_mut(700) {
        score.play(part);
    }
    out
}

fn heard(score: &mut Score, seconds: usize) -> Vec<[f32; 2]> {
    (0..seconds).flat_map(|_| second(score)).collect()
}

fn level_db(out: &[[f32; 2]]) -> f32 {
    let power = out.iter().flatten().map(|one| one * one).sum::<f32>();
    10.0 * (power / (out.len() * 2) as f32).max(1e-12).log10()
}

/// A score that plays a mood from its first bar.
fn playing(mood: Mood, push: f32) -> Score {
    let mut score = Score::new(5);
    score.follow(follows(mood, push));
    while score.is_silent() {
        score.wait(1.0);
    }
    score
}

#[test]
fn nothing_is_played_until_something_happens_and_waiting_is_free() {
    let mut score = Score::new(1);
    assert!(score.is_silent());
    score.follow(follows(Mood::Calm, 0.0));
    assert!(score.is_silent());
    let mut waited_s = 0.0;
    while score.is_silent() {
        score.wait(0.5);
        waited_s += 0.5;
    }
    assert!((FIRST_REST_S.0..FIRST_REST_S.1 + 1.0).contains(&waited_s));
    assert_eq!(score.plays(), Mood::Still);
    assert!(level_db(&heard(&mut score, 20)) > -45.0);
    assert_eq!(score.plays(), Mood::Calm);
}

#[test]
fn what_presses_harder_is_louder_and_nothing_is_too_loud() {
    let of = |mood, push| {
        let out = heard(&mut playing(mood, push), 40);
        let most = out.iter().flatten().fold(0.0, |a: f32, b| a.max(b.abs()));
        let db = level_db(&out);
        assert!(most < 0.97, "{mood:?} is pressed flat: {most}");
        db
    };
    let calm = of(Mood::Calm, 0.0);
    let task = of(Mood::Task, 0.5);
    let wary = of(Mood::Wary, 0.5);
    let soaring = of(Mood::Soaring, 0.6);
    let peril = of(Mood::Peril, 0.8);
    let (near, far) = (of(Mood::Chase, 1.0), of(Mood::Chase, 0.2));
    assert!((-32.0..-22.0).contains(&calm), "{calm}");
    assert!(calm < soaring && task < near && wary < near, "{near}");
    assert!(far + 1.5 < near);
    for db in [task, wary, soaring, peril, near, far] {
        assert!((-31.0..-13.0).contains(&db), "{db}");
    }
}

#[test]
fn a_chase_breaks_in_at_the_next_beat_and_others_wait_for_the_bar() {
    let mut score = playing(Mood::Task, 0.5);
    heard(&mut score, 3);
    score.follow(follows(Mood::Soaring, 0.5));
    assert_eq!(score.plays(), Mood::Task);
    score.follow(follows(Mood::Chase, 0.9));
    assert_eq!(score.mood, Mood::Chase);
    assert!(score.next - score.at <= score_beat(Mood::Task));
    heard(&mut score, 2);
    assert_eq!(score.plays(), Mood::Chase);
    // It is brought to an end before something else begins.
    score.follow(follows(Mood::Soaring, 0.5));
    let mut waited_s = 0;
    while score.plays() != Mood::Soaring {
        let out = second(&mut score);
        assert!(level_db(&out) > -45.0, "a hole after {waited_s} s");
        waited_s += 1;
        assert!(waited_s < 8);
    }
}

fn score_beat(mood: Mood) -> u64 {
    Piece::new(mood, false, 0).beat() as u64 + 1
}

#[test]
fn it_gives_way_at_once_without_a_click_and_is_then_silent() {
    let mut score = playing(Mood::Chase, 1.0);
    heard(&mut score, 4);
    score.follow(Follows::default());
    let out = heard(&mut score, 1);
    assert!(level_db(&out[SCORE_HZ as usize / 2..]) + 12.0 < level_db(&out[..4_000]));
    let sharpest = out
        .windows(2)
        .map(|two| (two[1][0] - two[0][0]).abs())
        .fold(0.0, f32::max);
    assert!(sharpest < 0.35, "{sharpest}");
    heard(&mut score, 4);
    assert!(score.is_silent());
    assert!(level_db(&second(&mut score)) < -60.0);
}

#[test]
fn how_it_turns_out_is_heard_and_what_was_before_comes_back() {
    for turn in [Turn::Won, Turn::Over, Turn::Lost, Turn::Down] {
        let mut score = playing(Mood::Task, 0.5);
        heard(&mut score, 2);
        score.strike(turn);
        assert_eq!(score.plays(), Mood::Still);
        let out = heard(&mut score, 3);
        let db = level_db(&out);
        assert!((-32.0..-12.0).contains(&db), "{turn:?} {db}");
        heard(&mut score, 6);
        assert_eq!(score.plays(), Mood::Task);
        // And is heard also where there was none.
        let mut score = Score::new(3);
        score.strike(turn);
        assert!(!score.is_silent());
        assert!(level_db(&heard(&mut score, 3)) > -32.0);
        heard(&mut score, 9);
        assert!(score.is_silent(), "{turn:?}");
    }
}

#[test]
fn a_long_chase_goes_on_and_calm_rests_most_of_the_time() {
    let mut score = playing(Mood::Chase, 0.6);
    for at in 0..180 {
        let db = level_db(&second(&mut score));
        assert!(db > -34.0, "{at}: {db}");
    }
    let mut score = playing(Mood::Calm, 0.0);
    let (mut played_s, mut all_s) = (0, 0);
    while all_s < 1_500 {
        if score.is_silent() {
            score.wait(1.0);
        } else {
            score.play(&mut vec![[0.0; 2]; SCORE_HZ as usize]);
            played_s += 1;
        }
        all_s += 1;
    }
    let share = f64::from(played_s) / f64::from(all_s);
    assert!((0.2..0.45).contains(&share), "{share}");
}

#[test]
fn it_is_wide_and_much_the_same_on_one_loudspeaker() {
    for mood in [Mood::Calm, Mood::Chase, Mood::Soaring] {
        let out = heard(&mut playing(mood, 0.8), 20);
        let apart: Vec<_> = out.iter().map(|[l, r]| [(l - r) * 0.5; 2]).collect();
        let middle: Vec<_> = out.iter().map(|[l, r]| [(l + r) * 0.5; 2]).collect();
        let by_db = level_db(&middle) - level_db(&apart);
        assert!((2.0..16.0).contains(&by_db), "{mood:?} {by_db}");
    }
}

#[test]
fn it_is_heard_on_small_loudspeakers_too() {
    for mood in Mood::ALL {
        if mood == Mood::Still {
            continue;
        }
        let out = heard(&mut playing(mood, 0.8), 24);
        let mono: Vec<f32> = out.iter().map(|[l, r]| (l + r) * 0.5).collect();
        let small = Measured::of(&mono, SCORE_HZ).on_small_speakers;
        assert!(small > 0.15, "{mood:?} {small}");
    }
}

#[test]
fn other_seeds_are_other_music_and_the_same_one_is_the_same() {
    let of = |seed| {
        let mut score = Score::new(seed);
        score.follow(follows(Mood::Chase, 0.5));
        heard(&mut score, 3)
    };
    assert_eq!(of(7), of(7));
    assert_ne!(of(7), of(8));
}

#[test]
fn it_is_the_same_however_much_is_asked_for_at_once_and_is_pressed_as_tanh_would() {
    let of = |many: usize| {
        let mut score = playing(Mood::Chase, 0.9);
        let mut out = vec![[0.0; 2]; SCORE_HZ as usize * 6];
        for part in out.chunks_mut(many) {
            score.play(part);
        }
        out
    };
    let (frames, other) = (of(400), of(3_001));
    for (a, b) in frames.iter().flatten().zip(other.iter().flatten()) {
        assert!((a - b).abs() < 1e-4, "{a} {b}");
    }
    for step in -400..=400 {
        let loud = step as f32 / 50.0;
        let wrong = (pressed(loud) - loud.tanh()).abs();
        assert!(wrong < if loud.abs() < 1.5 { 1e-5 } else { 2e-3 }, "{loud}");
    }
}
