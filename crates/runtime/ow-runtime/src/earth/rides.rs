//! The bus or the tram somebody could take to a place instead of walking all the way.

use super::guide::flat_distance_m;
use ow_agents::compass_words;
use ow_built::Crossroads;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, wrap_angle};
use ow_traffic::{BusLine, corner_name};

/// How much longer a walk through the streets is than the straight line, as a share, and how
/// fast somebody walks, in metres per second.
const ROUND_CORNERS: f64 = 1.25;
const WALKS_M_S: f64 = 1.4;
/// The farthest somebody walks to a stop or from one, in metres.
const WALKS_TO_STOP_M: f64 = 900.0;
/// How fast a bus and a tram get on, stops and all, in metres per second, and how long
/// somebody waits for either, in seconds.
const BUS: (f64, f64) = (5.5, 90.0);
const TRAM: (f64, f64) = (11.0, 150.0);
/// A ride is named if the way takes less than this share of the time on foot, and no less than
/// so much is saved, in seconds.
const QUICKER: f64 = 0.8;
const SAVES_S: f64 = 180.0;
/// How far from its line a stop of a bus is at most, and how far to one side of it a stop has
/// to be to belong to the buses of that side only, in metres.
const BY_LINE_M: f64 = 28.0;
const ON_A_SIDE_M: f64 = 3.0;
/// How far from a stop the corner is that it is named after, at most, in metres.
const NAMED_WITHIN_M: f64 = 110.0;
/// Somebody this near to a stop is at it, in metres.
const AT_STOP_M: f64 = 15.0;

/// What is known of buses and trams where a way begins.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Lines {
    /// The bus lines.
    pub buses: Vec<BusLine>,
    /// What the stations of the trams are called, and where they are, in their order along the
    /// line.
    pub trams: Vec<(String, Geodetic)>,
}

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
    /// How long the whole way takes, in seconds.
    pub seconds: f64,
}

/// How long a walk takes somebody, in seconds.
fn walks_s(from: Geodetic, to: Geodetic) -> f64 {
    flat_distance_m(from, to) * ROUND_CORNERS / WALKS_M_S
}

/// A place at height 0, in Earth-centred metres.
fn level(at: Geodetic) -> DVec3 {
    Geodetic::new(at.latitude_rad, at.longitude_rad, 0.0).to_ecef()
}

/// What a stop is called beside a street that runs a compass direction in radians: the corner it
/// is by, as its buses call it. Empty where there is none.
fn named_after(stop: Geodetic, runs_rad: f64, corners: &[&Crossroads]) -> String {
    let here = level(stop);
    let away = |corner: &Crossroads| {
        let at = Geodetic::from_degrees(corner.point.latitude_deg, corner.point.longitude_deg, 0.0);
        at.to_ecef().distance(here)
    };
    let near = corners
        .iter()
        .map(|corner| (away(corner), corner))
        .filter(|(away_m, _)| *away_m <= NAMED_WITHIN_M)
        .min_by(|a, b| a.0.total_cmp(&b.0));
    let Some((_, corner)) = near else {
        return String::new();
    };
    let [one, other] = &corner.names;
    // How nearly a street runs the way the line does, either way along it.
    let off = |way_rad: f64| wrap_angle((way_rad - runs_rad) * 2.0).abs();
    if off(one.1) <= off(other.1) {
        corner_name(&one.0, &other.0)
    } else {
        corner_name(&other.0, &one.0)
    }
}

/// A stop of a bus line: where it is, how far along the line, and how far to the right of it as
/// its buses go onward, in metres.
type OnLine = (Geodetic, f64, f64);

/// How a stop of a line is named that is so far along it, in metres.
fn called(line: &BusLine, along_m: f64) -> Called {
    line.at(along_m).map_or(Called::Unknown, |(at, way)| {
        let way = LocalFrame::at_ecef(at).direction_to_local(way);
        Called::Corner(way.x.atan2(-way.z))
    })
}

fn stops_on(line: &BusLine, stops: &[Geodetic]) -> Vec<OnLine> {
    let of = |stop: &Geodetic| {
        let at = level(*stop);
        let (along_m, off_m) = line.beside(at);
        if off_m > BY_LINE_M {
            return None;
        }
        let (on, way) = line.at(along_m)?;
        let right = way.cross(at.normalize_or(DVec3::ZERO));
        Some((*stop, along_m, (at - on).dot(right)))
    };
    stops.iter().filter_map(of).collect()
}

/// How a stop is to be named.
enum Called {
    /// It has a name.
    So(String),
    /// After the corner it is by, beside a street that runs this compass direction in radians.
    Corner(f64),
    /// Nothing is known of it.
    Unknown,
}

/// A way with a bus or a tram that has been found, before its stops are named.
struct Found {
    takes: Takes,
    towards: String,
    from: (Called, Geodetic),
    to: (Called, Geodetic),
    seconds: f64,
}

impl Lines {
    /// The ways by bus: with each line, either way along it.
    fn by_bus(&self, stops: &[Geodetic], from: Geodetic, target: Geodetic) -> Vec<Found> {
        let mut found = Vec::new();
        for line in &self.buses {
            let on_line = stops_on(line, stops);
            let (there_m, off_m) = line.beside(level(target));
            for onward in [true, false] {
                let side = if onward { 1.0 } else { -1.0 };
                let is_ours = |stop: &&OnLine| stop.2 * side > -ON_A_SIDE_M;
                let on = on_line
                    .iter()
                    .filter(is_ours)
                    .filter(|stop| flat_distance_m(from, stop.0) <= WALKS_TO_STOP_M)
                    .min_by(|a, b| {
                        let to = |stop: &OnLine| {
                            walks_s(from, stop.0)
                                + BusLine::left_m(onward, stop.1, there_m).abs() / BUS.0
                        };
                        to(a).total_cmp(&to(b))
                    });
                let Some(on) = on else { continue };
                let off = on_line
                    .iter()
                    .filter(is_ours)
                    .filter(|stop| BusLine::left_m(onward, on.1, stop.1) > 0.0)
                    .filter(|stop| flat_distance_m(target, stop.0) <= WALKS_TO_STOP_M)
                    .min_by(|a, b| {
                        let to = |stop: &OnLine| walks_s(stop.0, target);
                        to(a).total_cmp(&to(b))
                    });
                // So far off no stop may be known yet. There will be one near where the line
                // comes nearest to the place.
                let (to, to_m, to_called) = match off {
                    Some(stop) => (stop.0, stop.1, called(line, stop.1)),
                    None if off_m <= WALKS_TO_STOP_M * 0.5 => {
                        let Some((at, _)) = line.at(there_m) else {
                            continue;
                        };
                        (Geodetic::from_ecef(at), there_m, Called::Unknown)
                    }
                    None => continue,
                };
                let ride_m = BusLine::left_m(onward, on.1, to_m);
                if ride_m <= 0.0 {
                    continue;
                }
                found.push(Found {
                    takes: Takes::Bus(line.number),
                    towards: line.towards(onward).to_owned(),
                    from: (called(line, on.1), on.0),
                    to: (to_called, to),
                    seconds: walks_s(from, on.0) + BUS.1 + ride_m / BUS.0 + walks_s(to, target),
                });
            }
        }
        found
    }

    /// The way by tram, if there is one.
    fn by_tram(&self, from: Geodetic, target: Geodetic) -> Option<Found> {
        let nearest = |to: Geodetic| {
            let stations = self.trams.iter().enumerate();
            stations
                .map(|(index, (_, at))| (index, flat_distance_m(to, *at)))
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .filter(|(_, away_m)| *away_m <= WALKS_TO_STOP_M)
        };
        let ((on, _), (off, _)) = (nearest(from)?, nearest(target)?);
        let between = on.min(off)..=on.max(off);
        let ride_m: f64 = self
            .trams
            .get(between)?
            .windows(2)
            .map(|pair| flat_distance_m(pair[0].1, pair[1].1))
            .sum();
        if on == off {
            return None;
        }
        let end = if off > on {
            self.trams.last()
        } else {
            self.trams.first()
        };
        let (from_stop, to_stop) = (self.trams.get(on)?, self.trams.get(off)?);
        Some(Found {
            takes: Takes::Tram,
            towards: end?.0.clone(),
            from: (Called::So(from_stop.0.clone()), from_stop.1),
            to: (Called::So(to_stop.0.clone()), to_stop.1),
            seconds: walks_s(from, from_stop.1)
                + TRAM.1
                + ride_m / TRAM.0
                + walks_s(to_stop.1, target),
        })
    }

    /// The bus or the tram that is a good way from one place to another, which takes so many
    /// seconds on foot. `stops` are the stops of buses that are known, and `corners` what they
    /// are named after.
    pub fn ride<'a>(
        &self,
        stops: &[Geodetic],
        corners: impl Iterator<Item = &'a Crossroads>,
        (from, target): (Geodetic, Geodetic),
        on_foot_s: f64,
    ) -> Option<Ride> {
        let most_s = (on_foot_s * QUICKER).min(on_foot_s - SAVES_S);
        if most_s <= 0.0 {
            return None;
        }
        let mut found = self.by_bus(stops, from, target);
        found.extend(self.by_tram(from, target));
        let best = found
            .into_iter()
            .min_by(|a, b| a.seconds.total_cmp(&b.seconds))
            .filter(|found| found.seconds <= most_s)?;
        let corners: Vec<&Crossroads> = corners.collect();
        let name = |(called, at): (Called, Geodetic)| {
            let name = match called {
                Called::So(name) => name,
                Called::Corner(runs_rad) => named_after(at, runs_rad, &corners),
                Called::Unknown => String::new(),
            };
            (name, at)
        };
        Some(Ride {
            takes: best.takes,
            towards: best.towards,
            from: name(best.from),
            to: name(best.to),
            seconds: best.seconds,
        })
    }
}

impl Ride {
    /// What to take, where from and where to get off, for somebody who is at a place on the way
    /// to another.
    pub fn words(&self, here: Geodetic, target: &str) -> String {
        let what = match self.takes {
            Takes::Bus(number) => format!("bus {number}"),
            Takes::Tram => "tram".to_owned(),
        };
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
                format!("Or {what} to {towards} from the stop {far_m:.0} m {way}")
            } else {
                format!("Or {what} to {towards} from {name}, {far_m:.0} m {way}")
            }
        };
        format!("{at}. {}: about {minutes:.0} min", self.gets_off(target))
    }

    /// Where to get off, for somebody on board who goes to a place.
    pub fn gets_off(&self, target: &str) -> String {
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
    use ow_built::GeoPoint;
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
        let lines = Lines {
            buses: vec![BusLine::new(2, ends, way.to_vec()).unwrap()],
            trams: [("West", 0.0), ("Mid", 2_000.0), ("East", 6_000.0)]
                .map(|(name, east)| (name.to_owned(), at(east, 1_500.0)))
                .to_vec(),
        };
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
            words.starts_with("Or bus 2 to Hills from Main & 2nd, 120 m north"),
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
            ride.unwrap().gets_off("The library"),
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
}
