//! The bus or the tram somebody could take to a place instead of walking all the way, and what
//! to change to on the way.

mod lines;

pub use lines::Lines;

use super::guide::flat_distance_m;
use ow_agents::compass_words;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::DVec3;

/// Somebody this near to a stop is at it, in metres.
const AT_STOP_M: f64 = 15.0;

/// What is taken.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Takes {
    /// A bus with this number.
    Bus(u8),
    /// A tram.
    Tram,
}

/// Part of a way by bus or tram.
#[derive(Debug, Clone, PartialEq)]
pub struct Ride {
    /// What is taken.
    pub takes: Takes,
    /// The end it goes to.
    pub towards: String,
    /// What the stop is called to get on at, and where it is.
    pub from: (String, Geodetic),
    /// The same of the stop to get off at. Its name is empty where no stop is known so far off.
    pub to: (String, Geodetic),
    /// How long the whole way takes, in seconds, with what is changed to.
    pub seconds: f64,
    /// What is changed to there, if that is not near the place yet.
    pub then: Option<Box<Ride>>,
}

/// A place at height 0, in Earth-centred metres.
fn level(at: Geodetic) -> DVec3 {
    Geodetic::new(at.latitude_rad, at.longitude_rad, 0.0).to_ecef()
}

impl Takes {
    /// What it is called, as in "bus 4".
    fn words(self) -> String {
        match self {
            Self::Bus(number) => format!("bus {number}"),
            Self::Tram => "tram".to_owned(),
        }
    }
}

impl Ride {
    /// What to take, where from and where to get off, for somebody who is at a place on the way
    /// to another.
    pub fn words(&self, here: Geodetic, target: &str) -> String {
        let what = self.takes.words();
        let minutes = (self.seconds / 60.0).ceil().max(1.0);
        let far_m = flat_distance_m(here, self.from.1);
        let (name, towards) = (&self.from.0, &self.towards);
        let at = if far_m < AT_STOP_M {
            format!("Or {what} to {towards} from here")
        } else {
            let way = LocalFrame::at(here).to_local(level(self.from.1));
            let way = compass_words(way.x.atan2(-way.z));
            let far_m = (far_m / 10.0).round() * 10.0;
            if name.is_empty() {
                format!("Or {what} to {towards}\nFrom the stop {far_m:.0} m {way}")
            } else {
                format!("Or {what} to {towards}\nFrom {name}, {far_m:.0} m {way}")
            }
        };
        let (change, last) = match &self.then {
            Some(then) => (format!("\n{}", self.changes(then)), then.as_ref()),
            None => (String::new(), self),
        };
        let off = last.gets_off(target);
        format!("{at}{change}\n{off}: about {minutes:.0} min")
    }

    /// Where to change, and to what.
    fn changes(&self, then: &Self) -> String {
        let (what, towards) = (then.takes.words(), &then.towards);
        if self.to.0.is_empty() {
            format!("Change to {what} to {towards}")
        } else {
            format!("Change at {} to {what} to {towards}", self.to.0)
        }
    }

    /// What to do next, for somebody on board who goes to a place.
    pub fn on_board(&self, target: &str) -> String {
        match &self.then {
            Some(then) => self.changes(then),
            None => self.gets_off(target),
        }
    }

    /// Where to get off for a place.
    fn gets_off(&self, target: &str) -> String {
        if self.to.0.is_empty() {
            format!("Get off near {target}")
        } else {
            format!("Get off at {}", self.to.0)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_built::{Crossroads, GeoPoint};
    use ow_traffic::BusLine;
    use std::f64::consts::FRAC_PI_2;

    fn at(east_m: f64, north_m: f64) -> Geodetic {
        let frame = LocalFrame::at(Geodetic::from_degrees(34.01, -118.49, 0.0));
        let place = Geodetic::from_ecef(frame.to_world(DVec3::new(east_m, 0.0, -north_m)));
        Geodetic::new(place.latitude_rad, place.longitude_rad, 0.0)
    }

    fn corner(name: &str, east_m: f64) -> Crossroads {
        let at = at(east_m, 0.0);
        Crossroads {
            point: GeoPoint::new(at.longitude_rad.to_degrees(), at.latitude_rad.to_degrees()),
            height_m: 0.0,
            names: [
                (name.to_owned(), 0.0),
                ("Main Street".to_owned(), -FRAC_PI_2),
            ],
        }
    }

    /// A line 4 km to the east along one street, with stops on either side of it.
    fn town() -> (Lines, Vec<Geodetic>, Vec<Crossroads>) {
        let way = [at(0.0, 0.0), at(4_000.0, 0.0)].map(|place| place.to_ecef());
        let ends = ["Shore".to_owned(), "Hills".to_owned()];
        let trams = [("West", 0.0), ("Mid", 2_000.0), ("East", 6_000.0)]
            .map(|(name, east)| (name.to_owned(), at(east, 1_500.0)));
        let bus = BusLine::new(2, ends, way.to_vec()).unwrap();
        let lines = Lines::new(vec![bus], trams.to_vec());
        // Who goes east has the stops to the south of the street on their right.
        let stops = [200.0, 1_500.0, 3_400.0]
            .into_iter()
            .flat_map(|east| [at(east, -8.0), at(east + 30.0, 8.0)]);
        let corners = vec![corner("2nd Street", 220.0), corner("30th Street", 3_420.0)];
        (lines, stops.collect(), corners)
    }

    #[test]
    fn a_bus_is_named_with_its_stops_on_the_right_side_of_the_street() {
        let (lines, stops, corners) = town();
        let (from, target) = (at(150.0, -120.0), at(3_450.0, 150.0));
        let ride = lines.ride(&stops, corners.iter(), (from, target), 3_000.0);
        let ride = ride.unwrap();
        assert_eq!((ride.takes, &*ride.towards), (Takes::Bus(2), "Hills"));
        assert_eq!(ride.from.0, "Main & 2nd");
        assert_eq!(ride.to.0, "Main & 30th");
        assert!(flat_distance_m(ride.from.1, at(200.0, -8.0)) < 1.0);
        let words = ride.words(from, "The library");
        assert!(
            words.starts_with("Or bus 2 to Hills\nFrom Main & 2nd, 120 m north"),
            "{words}"
        );
        assert!(words.contains("Get off at Main & 30th: about 1"), "{words}");
        assert!(ride.words(ride.from.1, "x").contains("Hills from here"));
        // And back again from the other side.
        let back = lines.ride(&stops, corners.iter(), (target, from), 3_000.0);
        let back = back.unwrap();
        assert_eq!(back.towards, "Shore");
        assert!(flat_distance_m(back.from.1, at(3_430.0, 8.0)) < 1.0);
    }

    #[test]
    fn nobody_is_sent_to_a_bus_for_a_short_way_or_one_that_goes_elsewhere() {
        let (lines, stops, corners) = town();
        let near = (at(150.0, -20.0), at(500.0, 20.0));
        assert_eq!(lines.ride(&stops, corners.iter(), near, 320.0), None);
        let off = (at(150.0, -20.0), at(200.0, -3_000.0));
        assert_eq!(lines.ride(&stops, corners.iter(), off, 2_700.0), None);
        let none = Lines::default();
        let far = (at(150.0, -20.0), at(3_400.0, 20.0));
        assert_eq!(none.ride(&stops, corners.iter(), far, 3_000.0), None);
    }

    #[test]
    fn a_bus_is_named_to_where_no_stop_is_known_yet() {
        let (lines, stops, corners) = town();
        let (from, target) = (at(150.0, -20.0), at(3_450.0, 150.0));
        let ride = lines.ride(&stops[..2], corners.iter(), (from, target), 3_000.0);
        assert_eq!(
            ride.unwrap().on_board("The library"),
            "Get off near The library"
        );
    }

    #[test]
    fn a_tram_is_named_where_it_is_quicker() {
        let (lines, stops, corners) = town();
        let way = (at(100.0, 1_600.0), at(6_100.0, 1_400.0));
        let ride = lines.ride(&stops, corners.iter(), way, 5_300.0).unwrap();
        assert_eq!((ride.takes, &*ride.towards), (Takes::Tram, "East"));
        assert_eq!((&*ride.from.0, &*ride.to.0), ("West", "East"));
        let back = lines.ride(&stops, corners.iter(), (way.1, way.0), 5_300.0);
        assert_eq!(back.unwrap().towards, "West");
    }

    /// The line of [`town`], and one that crosses it after 3 km and goes 5 km to the north, with
    /// a stop on either side of the crossing street for each way.
    fn crossing() -> (Lines, Vec<Geodetic>, Vec<Crossroads>) {
        let (_, mut stops, mut corners) = town();
        let line = |number, ends: [&str; 2], way: [Geodetic; 2]| {
            let way = way.map(|place| place.to_ecef()).to_vec();
            BusLine::new(number, ends.map(str::to_owned), way).unwrap()
        };
        let buses = vec![
            line(2, ["Shore", "Hills"], [at(0.0, 0.0), at(4_000.0, 0.0)]),
            line(
                7,
                ["Docks", "Canyon"],
                [at(3_000.0, -1_000.0), at(3_000.0, 5_000.0)],
            ),
        ];
        // Who goes north has the stops to the east of the street on their right.
        for north in [60.0, 2_500.0, 4_800.0] {
            stops.extend([at(3_008.0, north), at(2_992.0, north + 30.0)]);
        }
        stops.extend([at(2_960.0, -8.0), at(2_970.0, 8.0)]);
        corners.push(corner("20th Street", 2_990.0));
        (Lines::new(buses, Vec::new()), stops, corners)
    }

    #[test]
    fn a_change_is_told_where_no_line_goes_all_the_way() {
        let (lines, stops, corners) = crossing();
        let (from, target) = (at(190.0, -100.0), at(3_100.0, 4_750.0));
        let on_foot_s = 7_700.0 / 1.4;
        let ride = lines.ride(&stops, corners.iter(), (from, target), on_foot_s);
        let ride = ride.unwrap();
        assert_eq!((ride.takes, &*ride.towards), (Takes::Bus(2), "Hills"));
        let then = ride.then.as_deref().unwrap();
        assert_eq!((then.takes, &*then.towards), (Takes::Bus(7), "Canyon"));
        assert!(flat_distance_m(ride.to.1, at(2_960.0, -8.0)) < 1.0);
        assert!(flat_distance_m(then.from.1, at(3_008.0, 60.0)) < 1.0);
        assert!(flat_distance_m(then.to.1, at(3_008.0, 4_800.0)) < 1.0);
        let words = ride.words(from, "The library");
        assert!(
            words.contains(
                "\nChange at Main & 20th to bus 7 to Canyon\nGet off near The library: about "
            ),
            "{words}"
        );
        assert_eq!(
            ride.on_board("The library"),
            "Change at Main & 20th to bus 7 to Canyon"
        );
        assert!(ride.seconds < on_foot_s * 0.8 && ride.seconds > 1_200.0);
        // And from where one changes, only the second is left.
        let way = (ride.to.1, target);
        let rest = lines.ride(&stops, corners.iter(), way, 4_900.0 / 1.4);
        let rest = rest.unwrap();
        assert_eq!((rest.takes, rest.then.is_none()), (Takes::Bus(7), true));
    }

    #[test]
    fn a_change_is_told_before_its_stops_are_known_and_named_on_the_way() {
        let (lines, stops, corners) = crossing();
        let (from, target) = (at(190.0, -100.0), at(3_100.0, 4_750.0));
        let ride = lines.ride(&stops[..2], corners[..1].iter(), (from, target), 5_500.0);
        let mut ride = ride.unwrap();
        assert_eq!(ride.on_board("x"), "Change to bus 7 to Canyon");
        lines.name_again(&mut ride, &stops, corners.iter());
        assert_eq!(
            ride.on_board("x"),
            "Change at Main & 20th to bus 7 to Canyon"
        );
    }

    #[test]
    fn nobody_changes_who_would_save_little_by_it() {
        let (lines, stops, corners) = crossing();
        // Two stops along the second line: quicker on foot than to wait again.
        let way = (at(190.0, -100.0), at(3_050.0, 300.0));
        let ride = lines.ride(&stops, corners.iter(), way, 3_000.0).unwrap();
        assert!(ride.then.is_none());
    }

    #[test]
    fn a_tram_is_changed_to_from_a_bus() {
        let (town, stops, corners) = town();
        drop(town);
        let way = [at(2_000.0, -3_000.0), at(2_000.0, 1_600.0)].map(|place| place.to_ecef());
        let ends = ["Docks".to_owned(), "Mid".to_owned()];
        let bus = BusLine::new(4, ends, way.to_vec()).unwrap();
        let trams = [("West", 0.0), ("Mid", 2_000.0), ("East", 9_000.0)]
            .map(|(name, east)| (name.to_owned(), at(east, 1_500.0)));
        let lines = Lines::new(vec![bus], trams.to_vec());
        let mut stops = stops;
        stops.extend([at(2_008.0, -2_900.0), at(2_008.0, 1_480.0)]);
        let way = (at(2_050.0, -2_950.0), at(9_050.0, 1_550.0));
        let ride = lines.ride(&stops, corners.iter(), way, 10_000.0).unwrap();
        assert_eq!(ride.takes, Takes::Bus(4));
        let words = ride.words(way.0, "x");
        assert!(
            words.contains("\nChange to tram to East\nGet off at East: about"),
            "{words}"
        );
    }
}
