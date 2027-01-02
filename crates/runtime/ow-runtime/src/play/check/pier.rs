//! Somebody plays at a stall and at machines, wins, changes tickets for a prize, and has
//! somebody of the town make room for them.

use super::strike::resource;
use super::{Coast, Session, coast_height_m};
use crate::landmarks::{LandmarkModel, PlacedLandmark};
use crate::play::PierWatch;
use crate::{GameSpot, GameStand};
use ow_games::PierGameKind;
use ow_math::Vec3;
use ow_session::PlayerActivity;
use std::sync::Arc;

/// The rules of games nobody else plays, on a hand that does not shake.
const ALONE: [(&str, f64); 2] = [("pier.others_share", 0.0), ("pier.hand_off_rad", 0.0)];

/// Stands `back_m` south of where one plays at a stand to the north, at an hour of the day.
fn session(stand: GameStand, back_m: f64, hour: f64, rules: &[(&str, f64)]) -> Session {
    let coast = Coast::new().unwrap();
    let north_m = back_m + ow_games::PIER_STANDS_M;
    let mut foot = coast.place(0.0, north_m);
    foot.height_m = coast_height_m(north_m);
    let model = LandmarkModel {
        games: vec![GameSpot {
            stand,
            at: Vec3::ZERO,
            turned_rad: 0.0,
        }],
        ..LandmarkModel::default()
    };
    let mut session = Session::start(Box::new(ow_null::NullPhysics::new()), coast, |config| {
        config.landmarks = vec![PlacedLandmark {
            name: "Test Arcade".to_owned(),
            foot,
            facing_rad: 0.0,
            model: Arc::new(model),
            cleared: Vec::new(),
        }];
        config.heading_rad = 0.0;
        for (name, value) in rules {
            assert!(config.rules.set(name, *value).is_ok(), "{name}");
        }
        let _ = config.rules.set("time.fixed_hour", hour);
    })
    .unwrap();
    session
        .until("standing on the ground", 20.0, |moment| {
            moment.activity == PlayerActivity::OnFoot
        })
        .unwrap();
    session.run("the games being set up", 1.5).unwrap();
    session
}

fn use_it(session: &mut Session) {
    session.set(|input| input.use_presses += 1);
    session.run("pressing E", 0.2).unwrap();
}

fn watch(session: &Session) -> PierWatch {
    resource(session)
}

#[test]
fn a_ball_well_thrown_wins_a_prize_that_is_carried_off() {
    let stand = GameStand::Game(PierGameKind::Bottles);
    let mut session = session(stand, 0.0, 13.0, &ALONE);
    let prompt = session.status().prompt;
    assert!(prompt.ends_with("Press E to play for $5.00"), "{prompt}");
    let money = session.status().money_cents;
    use_it(&mut session);
    let status = session.status();
    assert_eq!(status.activity, PlayerActivity::AtGame);
    assert_eq!(status.money_cents, money - 500);
    let near = status.close_up.unwrap();
    assert!(near.aims && near.heading_rad.abs() < 0.01, "{near:?}");
    // Their eyes are over them, and nearer to the stall.
    assert!((near.to_eye_m.length() - 1.6).abs() < 0.3, "{near:?}");
    session.set(|input| {
        input.heading_rad = near.heading_rad;
        input.pitch_rad = near.pitch_rad;
    });
    for _ in 0..12 {
        if watch(&session).finished > 0 {
            break;
        }
        session.set(|input| input.push_presses += 1);
        session.run("the power rising", 0.1).unwrap();
        let mut waited = 0;
        // Lets go once the marks have come to the line.
        while !session.status().prompt.contains("#|") && waited < 200 {
            session.run("the power rising", 1.0 / 60.0).unwrap();
            waited += 1;
        }
        session.set(|input| input.push_presses += 1);
        session.run("the ball flying", 2.0).unwrap();
    }
    let seen = watch(&session);
    assert_eq!((seen.finished, seen.playing), (1, 1), "{seen:?}");
    assert!(seen.score.0 >= 3, "{seen:?}");
    // They stay where they are until they leave.
    session.set(|input| input.forward = 1.0);
    let before = session.run("pushing at the stall", 0.5).unwrap();
    assert!(before.north_m.abs() < 0.1, "{before:?}");
    session.set(|input| input.forward = 0.0);
    use_it(&mut session);
    assert_eq!(session.status().activity, PlayerActivity::OnFoot);
    assert!(session.status().close_up.is_none());
}

#[test]
fn tickets_from_a_machine_are_changed_for_a_prize() {
    let rules = [ALONE[0], ALONE[1], ("pier.tickets_times", 100.0)];
    let stand = GameStand::Game(PierGameKind::Gophers);
    let mut session = session(stand, 0.0, 13.0, &rules);
    use_it(&mut session);
    let near = session.status().close_up.unwrap();
    assert!(!near.aims && near.pitch_rad < -0.3, "{near:?}");
    // Strikes one hole after another until the time is up.
    for turn in 0..400_u32 {
        if watch(&session).finished > 0 {
            break;
        }
        session.set(|input| {
            input.choice = (turn % 9) as u8 + 1;
            input.choice_presses += 1;
        });
        session.run("striking", 0.25).unwrap();
    }
    let seen = watch(&session);
    assert_eq!(seen.finished, 1, "{seen:?}");
    assert!(seen.score.0 > 0 && seen.tickets >= 25, "{seen:?}");
    let prompt = session.status().prompt;
    assert!(prompt.contains("tickets"), "{prompt}");
}

#[test]
fn the_counter_gives_nothing_for_nothing() {
    let mut session = session(GameStand::Prizes, 0.0, 13.0, &ALONE);
    assert_eq!(
        session.status().prompt,
        "Press E to change tickets for prizes"
    );
    use_it(&mut session);
    let panel = session.status().panel;
    assert_eq!(panel[0], "Prizes. You have 0 tickets");
    assert_eq!(panel.len(), 11, "{panel:?}");
    session.set(|input| {
        input.choice = 1;
        input.choice_presses += 1;
    });
    session.run("asking for the first", 0.2).unwrap();
    let panel = session.status().panel;
    assert!(panel[0].contains("you need 25 tickets"), "{panel:?}");
    assert_eq!(watch(&session).prizes, 0);
}

#[test]
fn one_of_the_town_plays_and_makes_room() {
    let rules = [("pier.others_share", 1.0)];
    let stand = GameStand::Game(PierGameKind::Rings);
    let mut away = session(stand, 12.0, 13.0, &rules);
    assert_eq!(watch(&away).games, [(PierGameKind::Rings, true)]);
    for _ in 0..90 {
        away.run("looking on", 1.0).unwrap();
        if watch(&away).finished_by_others > 0 {
            break;
        }
    }
    assert!(watch(&away).finished_by_others > 0);
    let mut near = session(stand, 0.0, 13.0, &rules);
    near.run("their making room", 6.0).unwrap();
    assert_eq!(watch(&near).games, [(PierGameKind::Rings, false)]);
    use_it(&mut near);
    assert_eq!(near.status().activity, PlayerActivity::AtGame);
}

#[test]
fn nothing_is_played_at_night() {
    let stand = GameStand::Game(PierGameKind::Claw);
    let mut session = session(stand, 0.0, 3.0, &[("pier.others_share", 1.0)]);
    let prompt = session.status().prompt;
    assert!(prompt.ends_with("It opens at 10 o'clock"), "{prompt}");
    use_it(&mut session);
    assert_eq!(session.status().activity, PlayerActivity::OnFoot);
    assert_eq!(watch(&session).games, [(PierGameKind::Claw, false)]);
}

#[test]
fn the_claw_goes_where_it_is_steered() {
    let stand = GameStand::Game(PierGameKind::Claw);
    let mut session = session(stand, 0.0, 13.0, &ALONE);
    use_it(&mut session);
    session.run("looking at it", 1.0).unwrap();
    let left = |session: &Session| session.status().prompt;
    assert!(
        left(&session).starts_with("Time left: 19 s"),
        "{}",
        left(&session)
    );
    session.set(|input| (input.forward, input.right) = (1.0, 1.0));
    session.run("steering", 1.0).unwrap();
    session.set(|input| (input.forward, input.right) = (0.0, 0.0));
    assert!(
        left(&session).starts_with("Time left: 18 s"),
        "{}",
        left(&session)
    );
}

#[test]
fn whoever_guesses_right_at_a_festival_is_given_a_prize() {
    for festival in ow_agents::Festival::ALL {
        let mut session = session(GameStand::Guess(festival), 0.0, 20.0, &ALONE);
        assert_eq!(session.status().prompt, "Press E to guess for a prize");
        use_it(&mut session);
        let before = session.status();
        assert_eq!(before.panel.len(), 7, "{:?}", before.panel);
        assert_eq!(before.panel[0], "One try costs $2.00");
        let mut said = Vec::new();
        for _ in 0..12 {
            let after = super::town::choose(&mut session, 1).unwrap();
            said.push(after.panel[0].clone());
        }
        let paid_cents = before.money_cents - session.status().money_cents;
        assert_eq!(paid_cents, 12 * 200);
        let right = said.iter().filter(|it| it.starts_with("That is right!"));
        let right = right.count();
        assert!((1..12).contains(&right), "{said:?}");
        assert_eq!(watch(&session).prizes as usize, right);
        assert_eq!(watch(&session).finished, 12);
    }
}
