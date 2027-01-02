//! Somebody sits down at a chess table where one of the town waits, plays, is answered, and
//! gets up again; and two of the town play a game to its end.

use super::strike::resource;
use super::{Coast, Session};
use crate::play::{ChessWatch, PlacedChessTable};
use ow_session::PlayerActivity;

/// Stands beside the stool of white, or thirty metres from the table.
fn session(rules: &[(&str, f64)], is_near: bool) -> Session {
    let coast = Coast::new().unwrap();
    let table = coast.place(if is_near { 0.8 } else { 30.0 }, 1.0);
    let mut session = Session::start(Box::new(ow_null::NullPhysics::new()), coast, |config| {
        config.chess_tables = vec![PlacedChessTable {
            at: table,
            faces_rad: 0.0,
        }];
        config.heading_rad = 0.0;
        for (name, value) in rules {
            assert!(config.rules.set(name, *value).is_ok(), "{name}");
        }
        let _ = config.rules.set("time.fixed_hour", 13.0);
    })
    .unwrap();
    session
        .until("standing on the ground", 20.0, |moment| {
            moment.activity == PlayerActivity::OnFoot
        })
        .unwrap();
    session.run("the table being set up", 1.0).unwrap();
    session
}

/// Picks a square: a column and a row, 1 to 8 each.
fn pick(session: &mut Session, choices: [u8; 2]) {
    for choice in choices {
        session.set(|input| {
            input.choice = choice;
            input.choice_presses += 1;
        });
        session.run("picking a square", 0.2).unwrap();
    }
}

fn moves(session: &Session) -> u32 {
    resource::<ChessWatch>(session).tables[0].2
}

#[test]
fn somebody_at_the_table_answers_a_move() {
    let rules = [
        ("chess.play_share", 0.0),
        ("chess.waits_share", 1.0),
        ("chess.thinks_least_s", 1.0),
        ("chess.thinks_most_s", 2.0),
    ];
    let mut session = session(&rules, true);
    let prompt = session.status().prompt.clone();
    assert!(
        prompt.starts_with("Press E to play chess with "),
        "{prompt}"
    );
    session.set(|input| input.use_presses += 1);
    session.run("sitting down", 0.5).unwrap();
    let sat = session.status();
    assert_eq!(sat.panel.len(), ow_session::MAX_PANEL_LINES);
    assert!(sat.panel[0].ends_with("You have the white pieces"));
    assert_eq!(sat.panel[9], "  R N B Q K B N R  1");
    assert_eq!(resource::<ChessWatch>(&session).tables[0].1, 2);
    // None of theirs is on e4, a pawn may not go from e2 to e5, and it may go to e4.
    pick(&mut session, [5, 4]);
    assert_eq!(session.status().panel[1], "None of your pieces is on e4");
    pick(&mut session, [5, 2]);
    pick(&mut session, [5, 5]);
    assert!(session.status().panel[1].starts_with("That piece may not go"));
    assert_eq!(moves(&session), 0);
    pick(&mut session, [5, 2]);
    pick(&mut session, [5, 4]);
    assert_eq!(moves(&session), 1);
    assert_eq!(session.status().panel[11], "It is the other's move");
    session.run("the other thinking", 2.5).unwrap();
    assert_eq!(moves(&session), 2);
    assert!(session.status().panel[11].starts_with("Your move"));
    // A step gets up, and the pieces are set up again.
    session.set(|input| input.forward = 1.0);
    session.run("getting up", 0.3).unwrap();
    session.set(|input| input.forward = 0.0);
    assert!(session.status().panel.is_empty());
    let watch: ChessWatch = resource(&session);
    assert_eq!((watch.tables[0].1, watch.tables[0].2), (1, 0));
}

#[test]
fn two_of_the_town_play_to_the_end() {
    let rules = [
        ("chess.play_share", 1.0),
        ("chess.waits_share", 0.0),
        ("chess.thinks_least_s", 0.0),
        ("chess.thinks_most_s", 0.0),
        ("chess.best_sees", 1.0),
        ("chess.most_positions", 60.0),
        ("chess.looks_back_s", 1.0),
    ];
    let mut session = session(&rules, false);
    assert_eq!(resource::<ChessWatch>(&session).tables[0].1, 2);
    for _ in 0..60 {
        session.run("playing", 1.0).unwrap();
        if resource::<ChessWatch>(&session).ended > 0 {
            break;
        }
    }
    let watch: ChessWatch = resource(&session);
    assert!(watch.ended > 0, "{watch:?}");
    assert_eq!(watch.won_by_players, 0);
}

#[test]
fn nobody_sits_there_at_night() {
    let rules = [("chess.play_share", 1.0), ("chess.until_hour", 12.0)];
    let session = session(&rules, true);
    assert_eq!(resource::<ChessWatch>(&session).tables[0].1, 0);
    assert_eq!(
        session.status().prompt,
        "Press E to sit down at the chess table"
    );
}
