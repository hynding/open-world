//! How many cars are out and how fast a road is driven.

use ow_rules::rule_struct;

rule_struct! {
    /// How traffic behaves.
    pub struct TrafficRules under "traffic" {
        /// The number of cars is multiplied by this; 0 empties the roads.
        density: 1.0,
        /// The share of the places at the kerb of a residential street that
        /// have a car parked in them, 0 to 1.
        parked_share: 0.35,
        /// The share of the drivers coming into a residential street who park at its kerb
        /// if there is a free place, 0 to 1.
        parks_share: 0.2,
        /// How long it is between one person getting into a car parked at the kerb near the
        /// players and driving off and the next, in seconds, about; 0 for nobody.
        sets_off_every_s: 45.0,
        /// The spacing of the places along a lane where a car may appear,
        /// in metres.
        car_every_m: 60.0,
        /// The speed drivers hold on an open road, as a multiple of the
        /// road's usual speed.
        speed_scale: 1.0,
        /// The time a driver keeps between their car and the one ahead,
        /// in seconds.
        headway_s: 1.5,
        /// How much drivers differ in how fast they go, how close they keep and how hard they
        /// set off, as a multiple of the usual; 0 has them all drive alike.
        manners: 1.0,
        /// Drivers turn right at a red light once they have stopped and nobody comes, as they
        /// may in California: 1 for yes, 0 for no.
        right_on_red: 1.0,
        /// Drivers wait before a junction while there is no room beyond it: 1 for yes, 0 for
        /// no.
        keeps_clear: 1.0,
        /// The gap a driver leaves to a stopped car ahead, in metres.
        standstill_gap_m: 2.5,
        /// The hardest a driver speeds up, in metres per second squared.
        acceleration_m_s2: 1.6,
        /// The braking a driver finds comfortable, in metres per second
        /// squared.
        braking_m_s2: 2.5,
        /// The hardest a driver brakes, in metres per second squared.
        hardest_braking_m_s2: 8.0,
        /// The slowest closing speed at which a player's car running
        /// into one in traffic counts as a crash, in metres per second.
        crash_from_m_s: 1.5,
        /// How long a driver whose car has been run into stays stopped
        /// before driving on, in seconds.
        stopped_after_crash_s: 20.0,
        /// A car in traffic with less than this share of its strength
        /// left is a wreck and is not driven on.
        wreck_below: 0.4,
        /// How long a wreck stands in the road before it is towed
        /// away, in seconds.
        wreck_cleared_s: 180.0,
        /// Drivers obey lights and signs and give way: 1 for yes, 0 for
        /// no.
        junctions: 1.0,
        /// The time traffic lights take to come round again, in seconds.
        light_cycle_s: 50.0,
        /// How long a light is yellow, in seconds.
        yellow_s: 3.5,
        /// How long every light at a junction is red between one road's
        /// turn and the other's, in seconds.
        all_red_s: 1.5,
        /// The clear time on the main road a driver who gives way waits
        /// for, in seconds.
        gap_wanted_s: 5.0,
        /// How deep the potholes in the streets are for the wheels that run through them and the
        /// drivers who steer round them, as a multiple of what is seen; 0 for not at all.
        potholes: 1.0,
        /// The fastest a car takes a square corner, in metres per second.
        corner_m_s: 5.0,
        /// How fast its driver goes on with flat tyres at most, in metres per
        /// second.
        flat_tyres_m_s: 4.0,
        /// How many bus stops there are to each bus on the roads.
        stops_per_bus: 3.0,
        /// How long a bus stands at a stop, in seconds.
        bus_stands_s: 12.0,
        /// How long somebody who waits at a stop of a bus line waits for its next bus
        /// at most, but for what holds it up, in seconds.
        bus_comes_within_s: 90.0,
        /// What a ride on a bus costs, in dollars.
        bus_fare: 1.25,
        /// The share of the places along a lane that hold a motorcycle
        /// instead of a car, 0 to 1.
        motorcycle_share: 0.04,
        /// The same for a bicycle, on any road but a motorway.
        bicycle_share: 0.05,
        /// How fast people on bicycles go, in metres per second.
        bicycle_m_s: 5.5,
    }
}

rule_struct! {
    /// How trams run.
    pub struct TramRules under "trams" {
        /// Whether trams run: 1 for yes, 0 for no.
        running: 1.0,
        /// How long there is between one tram and the next, in seconds.
        every_s: 240.0,
        /// How fast they go on an open track, in metres per second.
        speed_m_s: 16.0,
        /// How fast they go from one track to another, in metres per second.
        across_m_s: 7.0,
        /// How they pick up speed, in metres per second squared.
        acceleration_m_s2: 1.0,
        /// How they slow down for a stop, in metres per second squared.
        braking_m_s2: 1.1,
        /// The hardest they brake, in metres per second squared.
        hardest_braking_m_s2: 2.6,
        /// How long they stand at a stop, in seconds.
        stands_s: 20.0,
        /// How long they stand at the end of the line, in seconds.
        turns_round_s: 45.0,
        /// How long before a tram the crossings on its way close, in seconds.
        crossings_close_s: 8.0,
        /// What a ride costs, in dollars.
        fare: 1.75,
    }
}

rule_struct! {
    /// How passenger and freight trains run on the main lines.
    pub struct RailwayRules under "railway" {
        /// Whether trains run: 1 for yes, 0 for no.
        running: 1.0,
        /// How long there is between one train and the next, in seconds.
        every_s: 100.0,
        /// The most trains under way around the players at once.
        most: 4.0,
        /// The share of them that carry freight where both kinds run, 0 to 1.
        freight_share: 0.4,
        /// The most trains that stand in yards around the players.
        in_yards: 2.0,
        /// How long a train stands in a yard before it sets out, in seconds.
        yard_stands_s: 240.0,
        /// How fast passenger trains go on an open track, in metres per second.
        passengers_m_s: 24.0,
        /// How fast freight trains do, in metres per second.
        freight_m_s: 14.0,
        /// How fast any train goes on sidings and over points, in metres per second.
        sidings_m_s: 7.0,
        /// How hard a train may be pressed sideways in a bend, in metres per second squared.
        bends_m_s2: 0.8,
        /// How passenger trains pick up speed, in metres per second squared.
        passengers_faster_m_s2: 0.6,
        /// How freight trains do, in metres per second squared.
        freight_faster_m_s2: 0.3,
        /// How passenger trains slow down, in metres per second squared.
        passengers_slower_m_s2: 0.8,
        /// How freight trains do, in metres per second squared.
        freight_slower_m_s2: 0.45,
        /// The hardest any train brakes, in metres per second squared.
        hardest_braking_m_s2: 1.4,
        /// How long passenger trains stand at a station, in seconds.
        stands_s: 40.0,
        /// How long they stand where the track ends, in seconds.
        turns_round_s: 90.0,
        /// How long before a train the level crossings on its way close, in seconds.
        crossings_close_s: 22.0,
        /// How long a train waits for another that comes towards it before it
        /// goes back, in seconds.
        gives_way_after_s: 40.0,
        /// What a ride costs, in dollars.
        fare: 5.0,
        /// How many cars a passenger train has.
        passenger_cars: 5.0,
        /// The most cars a freight train has.
        freight_cars: 14.0,
    }
}

/// The kinds of road that carry traffic.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RoadClass {
    /// A road for through traffic alone, with no junctions, or a ramp to or
    /// from one.
    Motorway,
    /// A main road through a town.
    Major,
    /// A road that collects traffic from side streets.
    Minor,
    /// A street with houses on it.
    Street,
}

impl RoadClass {
    /// The speed traffic holds on an open, dry road of this kind, in
    /// metres per second: about 100, 55, 45 and 30 kilometres per hour.
    pub fn speed_m_s(self) -> f64 {
        match self {
            RoadClass::Motorway => 27.5,
            RoadClass::Major => 15.5,
            RoadClass::Minor => 12.5,
            RoadClass::Street => 8.5,
        }
    }

    /// How busy this kind of road is next to the busiest kind, 0 to 1.
    pub fn busyness(self) -> f64 {
        match self {
            RoadClass::Motorway | RoadClass::Major => 1.0,
            RoadClass::Minor => 0.6,
            RoadClass::Street => 0.25,
        }
    }
}

/// How high the morning's rush and the traffic of midday stand over the night's, as shares,
/// while there is school and while there is none for weeks.
const SCHOOL_BUMPS: (f64, f64) = (0.75, 0.5);
const HOLIDAY_BUMPS: (f64, f64) = (0.52, 0.6);

/// The share of the cars a road can hold that are on it at an hour of
/// the local day, 0 to 1: a few at night, peaks at the morning and
/// evening rush, and steady traffic between them.
///
/// While schools have holidays there is less of a rush in the morning, and more goes on in the
/// middle of the day.
pub fn share_on_road(hour: f64, is_school_holiday: bool) -> f64 {
    let hour = hour.rem_euclid(24.0);
    let bump = |centre: f64, width: f64, height: f64| {
        // The day wraps, so an evening peak still tails off after midnight.
        let away = (hour - centre).abs();
        let x = away.min(24.0 - away) / width;
        height * (-x * x).exp()
    };
    let (morning, midday) = if is_school_holiday {
        HOLIDAY_BUMPS
    } else {
        SCHOOL_BUMPS
    };
    (0.05 + bump(8.0, 1.3, morning) + bump(13.0, 3.2, midday) + bump(17.5, 1.8, 0.85))
        .clamp(0.0, 1.0)
}

/// The share of grip, 0 to 1, below which drivers are at their slowest
/// for a wet road.
const SLOWEST_WET_SHARE: f64 = 0.8;
/// The share of a braking distance a driver wants to see ahead.
const SIGHT_MARGIN: f64 = 2.0;

/// How much of a road's usual speed drivers hold in the weather, 0 to 1.
/// `wetness` is how wet the road is, 0 to 1; `visibility_m` how far a
/// driver can see, in metres; `usual_m_s` the road's usual speed and
/// `braking_m_s2` the braking a driver finds comfortable. A driver slows
/// on a wet road, and in fog drives no faster than lets them stop within
/// half of what they can see.
pub fn weather_speed_factor(
    wetness: f64,
    visibility_m: f64,
    usual_m_s: f64,
    braking_m_s2: f64,
) -> f64 {
    let wet = 1.0 - (1.0 - SLOWEST_WET_SHARE) * wetness.clamp(0.0, 1.0);
    let sight_m_s = (2.0 * braking_m_s2.max(0.1) * visibility_m.max(0.0) / SIGHT_MARGIN).sqrt();
    let sight = if usual_m_s > 0.0 {
        (sight_m_s / usual_m_s).min(1.0)
    } else {
        1.0
    };
    (wet * sight).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rush_hours_are_busier_than_midday_and_the_night_is_quiet() {
        assert!(share_on_road(8.0, false) > share_on_road(11.0, false));
        assert!(share_on_road(17.5, false) > share_on_road(13.0, false));
        assert!(share_on_road(3.0, false) < 0.1);
        assert!(share_on_road(13.0, false) > 0.4);
        // The day wraps without a jump.
        // Without school the morning is calmer and midday busier.
        assert!(share_on_road(8.0, true) < share_on_road(8.0, false) - 0.1);
        assert!(share_on_road(13.0, true) > share_on_road(13.0, false) + 0.05);
        assert!((share_on_road(23.999, false) - share_on_road(0.0, false)).abs() < 0.01);
    }

    #[test]
    fn drivers_slow_in_rain_and_crawl_in_fog() {
        let dry = weather_speed_factor(0.0, 30_000.0, 15.5, 2.5);
        let wet = weather_speed_factor(1.0, 4_000.0, 15.5, 2.5);
        let fog = weather_speed_factor(0.0, 60.0, 15.5, 2.5);
        assert_eq!(dry, 1.0);
        assert!((wet - 0.8).abs() < 1e-9);
        assert!(fog < 0.85 && fog > 0.5, "{fog}");
    }

    #[test]
    fn main_roads_are_faster_and_busier() {
        assert!(RoadClass::Motorway.speed_m_s() > RoadClass::Major.speed_m_s());
        assert!(RoadClass::Major.speed_m_s() > RoadClass::Street.speed_m_s());
        assert!(RoadClass::Major.busyness() > RoadClass::Street.busyness());
    }
}
