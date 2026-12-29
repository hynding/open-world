//! On a working day two people clean the windows of a tall building from a platform, storey by
//! storey. At the weekend nobody does.

use super::strike::resource;
use super::{Coast, Session};
use crate::play::WindowCleanerWatch;
use ow_session::{Appearance, PlayerActivity, StandIn};

fn session(days: f64) -> Session {
    let mut coast = Coast::new().unwrap();
    coast.offices_north_m = Some(60.0);
    let mut session = Session::start(Box::new(ow_null::NullPhysics::new()), coast, |config| {
        for (rule, value) in [
            ("street.cleaners_days_a_week", days),
            ("street.cleaners_share", 1.0),
            ("street.cleaners_storey_s", 2.0),
            ("street.cleaners_moves_s", 3.0),
            ("time.fixed_hour", 11.0),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })
    .unwrap();
    session
        .until("standing on the ground", 20.0, |moment| {
            moment.activity == PlayerActivity::OnFoot
        })
        .unwrap();
    session.run("the building arriving", 1.5).unwrap();
    session
}

#[test]
fn a_tall_building_has_its_windows_cleaned() {
    let mut session = session(7.0);
    let mut heights = Vec::new();
    for _ in 0..40 {
        session.run("the platform moving", 0.5).unwrap();
        let watch = resource::<WindowCleanerWatch>(&session);
        assert_eq!(watch.platforms.len(), 1);
        heights.push(watch.platforms[0].height_m);
    }
    let moved: Vec<f64> = heights.windows(2).map(|two| two[1] - two[0]).collect();
    assert!(moved.iter().any(|by| by.abs() < 1e-6), "never stands");
    assert!(moved.iter().any(|by| by.abs() > 0.3), "never moves");
    // No faster than a storey takes, but for the end of a tick.
    assert!(moved.iter().all(|by| by.abs() < 0.7), "{moved:?}");
    let server = session.simulation.server().unwrap();
    let count = |wanted: StandIn| {
        let looks = server.world().iter::<Appearance>();
        looks
            .filter(|(_, look)| matches!(look, Appearance::Figure { kind, .. } if *kind == wanted))
            .count()
    };
    assert_eq!(count(StandIn::CleaningPlatform), 1);
    assert_eq!(count(StandIn::CleaningRopes), 1);
}

#[test]
fn nobody_cleans_windows_on_a_day_off() {
    let session = session(0.0);
    let watch = resource::<WindowCleanerWatch>(&session);
    assert!(watch.platforms.is_empty(), "{watch:?}");
}
