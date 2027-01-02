//! The boats out at sea are solid by day for a player they come near, and gone at night.

use super::strike::resource;
use super::{Coast, Session};
use crate::play::VoyageWatch;
use crate::{SeaRoute, SeaSort};

/// How many boats are solid at an hour for a player on a shore that boats pass 80 m off.
fn solid_at(hour: f64) -> usize {
    let coast = Coast::new().unwrap();
    let route = SeaRoute {
        points: vec![
            (coast.place(-600.0, -120.0), 10.0),
            (coast.place(600.0, -120.0), 10.0),
        ],
        speed_m_s: 4.0,
        every_s: 20.0,
        share: 1.0,
        sort: SeaSort::Motors,
    };
    let mut session = Session::start(Box::new(ow_null::NullPhysics::new()), coast, |config| {
        config.sea_routes = vec![route];
        let _ = config.rules.set("time.fixed_hour", hour);
    })
    .unwrap();
    session.run("watching the boats", 5.0).unwrap();
    resource::<VoyageWatch>(&session).solid
}

#[test]
fn boats_are_solid_by_day_near_a_player() {
    let solid = solid_at(13.0);
    assert!((3..9).contains(&solid), "{solid}");
    assert_eq!(solid_at(23.0), 0);
}
