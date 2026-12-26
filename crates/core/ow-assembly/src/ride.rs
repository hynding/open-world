//! What carries riders round and brings them back: a train on its track or
//! a carousel. Either goes by the time alone, so both are run the same way.

use crate::{Bearing, Carousel, Piece, Train};
use ow_math::Vec3;
use ow_rules::rule_struct;

rule_struct! {
    /// How trains and carousels take riders.
    pub struct TrainRules under "train" {
        /// 1 lets people on; 0 has them run empty.
        enabled: 1.0,
        /// How near the place beside a car or a mount where one gets on
        /// someone must be, in metres.
        reach_m: 1.6,
    }
}

/// A machine that sets off, comes back and stands to let people on and off.
///
/// How far it has gone is one number: metres along the track for a train,
/// radians turned for a carousel. It is 0 when it sets off.
#[derive(Debug, Clone, PartialEq)]
pub enum Ride {
    /// A train that runs round a track. Its cars are the train's.
    Train(Train),
    /// A carousel. Its first car is the deck, which has no seats, and the
    /// rest are its mounts.
    Carousel(Carousel),
}

impl Ride {
    /// What each car is made of, by the car's own axes.
    pub fn cars(&self) -> Vec<&[Piece]> {
        match self {
            Self::Train(train) => train.cars.iter().map(Vec::as_slice).collect(),
            Self::Carousel(carousel) => std::iter::once(carousel.shape().deck.as_slice())
                .chain(
                    carousel
                        .shape()
                        .mounts
                        .iter()
                        .map(|it| it.pieces.as_slice()),
                )
                .collect(),
        }
    }

    /// Where a car is when the ride has gone this far.
    pub fn car_at(&self, car: usize, gone: f32) -> Option<Bearing> {
        match self {
            Self::Train(train) => train.cars_at(gone).nth(car),
            Self::Carousel(carousel) => match car.checked_sub(1) {
                None => Some(carousel.deck_at(gone)),
                Some(mount) => {
                    let mount = carousel.shape().mounts.get(mount)?;
                    Some(carousel.mount_at(mount, gone))
                }
            },
        }
    }

    /// Where the feet of each rider of a car are, by the car's own axes, in
    /// metres.
    pub fn seats(&self, car: usize) -> &[Vec3] {
        match self {
            Self::Train(train) if car < train.cars.len() => &train.seats,
            Self::Train(_) => &[],
            Self::Carousel(carousel) => car
                .checked_sub(1)
                .and_then(|mount| carousel.shape().mounts.get(mount))
                .map_or(&[], |mount| &mount.seats),
        }
    }

    /// Whether whoever has a place in a car sits astride it, as on a horse,
    /// and not on a bench.
    pub fn is_astride(&self, car: usize) -> bool {
        match self {
            Self::Train(_) => false,
            // The horses are what rises and falls.
            Self::Carousel(carousel) => car
                .checked_sub(1)
                .and_then(|mount| carousel.shape().mounts.get(mount))
                .is_some_and(|mount| mount.rises_m > 0.0),
        }
    }

    /// Whether it takes anybody.
    pub fn takes_people(&self) -> bool {
        match self {
            Self::Train(train) => !train.seats.is_empty(),
            Self::Carousel(carousel) => carousel
                .shape()
                .mounts
                .iter()
                .any(|it| !it.seats.is_empty()),
        }
    }

    /// Each car that has seats and where on the landmark someone gets on it,
    /// in metres, when the ride has gone this far.
    pub fn doors(&self, gone: f32) -> Vec<(usize, Vec3)> {
        match self {
            Self::Train(train) => train
                .cars_at(gone)
                .map(|car| car.at + car.rotation.rotate(train.door))
                .enumerate()
                .filter(|_| !train.seats.is_empty())
                .collect(),
            Self::Carousel(carousel) => carousel
                .shape()
                .mounts
                .iter()
                .enumerate()
                .filter(|(_, mount)| !mount.seats.is_empty())
                .map(|(index, mount)| (index + 1, carousel.door_at(mount, gone)))
                .collect(),
        }
    }

    /// How far it goes before it stands again.
    pub fn round(&self) -> f32 {
        match self {
            Self::Train(train) => train.track.length_m(),
            Self::Carousel(carousel) => carousel.ride_rad(),
        }
    }

    /// How far it has gone at a time in seconds from any moment at which it
    /// set off. While it stands, having come round, that is [`Self::round`].
    pub fn gone(&self, seconds: f64) -> f32 {
        match self {
            Self::Train(train) => train.track.distance_m(seconds),
            Self::Carousel(carousel) => carousel.turned_rad(seconds),
        }
    }

    /// How long until it stands again, in seconds, and 0 while it does. The
    /// time is as in [`Self::gone`].
    pub fn back_in_s(&self, seconds: f64) -> f64 {
        match self {
            Self::Train(train) => train.track.back_in_s(seconds),
            Self::Carousel(carousel) => carousel.back_in_s(seconds),
        }
    }

    /// How long it takes to go round and be ready to go again, in seconds.
    pub fn lap_s(&self) -> f32 {
        match self {
            Self::Train(train) => train.track.lap_s(),
            Self::Carousel(carousel) => carousel.lap_s(),
        }
    }
}

/// A ride as it runs, which stands while there is no power.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct RideRun {
    waits: bool,
    stands: bool,
}

impl RideRun {
    /// How far the ride has gone at a time, as in [`Ride::gone`]. One that
    /// is out when the power goes comes back by its own weight and a standby
    /// engine, and then stands until it is due out with the power back.
    pub fn step(&mut self, ride: &Ride, seconds: f64, powered: bool) -> f32 {
        let wanted = ride.gone(seconds);
        let due_in = wanted >= ride.round() || wanted < 1e-3;
        if due_in {
            self.waits = !powered;
        }
        self.stands = due_in || self.waits;
        if self.waits { 0.0 } else { wanted }
    }

    /// Whether it stood when it was last stepped.
    pub fn stands(&self) -> bool {
        self.stands
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::track::tests::oval;
    use crate::{CarouselShape, Mount, Track};

    fn train() -> Ride {
        Ride::Train(Train {
            track: Track::new(&oval()).unwrap(),
            cars: vec![Vec::new(); 3],
            spacing_m: 2.5,
            seats: vec![Vec3::ZERO; 2],
            door: Vec3::X * 1.5,
        })
    }

    fn carousel() -> Ride {
        let horse = Mount {
            out_m: 5.0,
            seats: vec![Vec3::Y],
            door: Vec3::X,
            ..Mount::default()
        };
        let plant = Mount {
            seats: Vec::new(),
            ..horse.clone()
        };
        Ride::Carousel(
            Carousel::new(CarouselShape {
                deck_m: (2.0, 7.0),
                mounts: vec![plant, horse],
                turns: 4,
                turn_s: 10.0,
                gathers_s: 5.0,
                stands_s: 20.0,
                ..CarouselShape::default()
            })
            .unwrap(),
        )
    }

    #[test]
    fn a_ride_with_no_power_comes_in_and_stays() {
        for ride in [train(), carousel()] {
            let lap = f64::from(ride.lap_s());
            assert!((ride.back_in_s(4.0) - (lap - 24.0)).abs() < 1e-3);
            assert!(ride.back_in_s(lap - 1.0) < 1e-6);
            let mut run = RideRun::default();
            assert!(run.step(&ride, 4.0, true) > 0.5 && !run.stands());
            assert!(run.step(&ride, 6.0, false) > run.step(&ride, 4.0, false));
            run.step(&ride, lap - 1.0, false);
            assert!(run.stands());
            assert!(run.step(&ride, lap + 8.0, true).abs() < 1e-6 && run.stands());
            run.step(&ride, lap * 2.0 - 1.0, true);
            assert!(run.step(&ride, lap * 2.0 + 8.0, true) > 0.5 && !run.stands());
        }
    }

    #[test]
    fn only_cars_with_seats_have_doors() {
        let (train, carousel) = (train(), carousel());
        assert_eq!((train.cars().len(), train.doors(0.0).len()), (3, 3));
        assert_eq!((train.seats(2).len(), train.seats(3).len()), (2, 0));
        // The deck, a plant tub and a horse.
        assert_eq!(carousel.cars().len(), 3);
        let doors = carousel.doors(0.0);
        assert_eq!(doors.len(), 1);
        assert_eq!(doors[0].0, 2);
        assert!(doors[0].1.distance(Vec3::X * 6.0) < 1e-5);
        assert!(carousel.seats(0).is_empty() && carousel.seats(1).is_empty());
        assert!(carousel.car_at(2, 0.0).is_some() && carousel.car_at(3, 0.0).is_none());
        assert!(train.takes_people() && carousel.takes_people());
    }
}
