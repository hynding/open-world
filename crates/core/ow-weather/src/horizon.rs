//! What weather is on its way over the land, and what has just gone by.

/// How many places it is known at, half of them on either side of whoever looks.
const PLACES: usize = 15;
/// How far apart they are, in metres.
const APART_M: f64 = 5_000.0;
/// Rain weaker than this is none, in millimetres per hour.
const LEAST_MM_H: f64 = 0.05;
/// What one step of the bytes it travels in stands for: rain goes by its root, so that weak
/// rain is told as finely as strong, and lightning as it is.
const RAIN_ROOT_STEP: f64 = 0.04;
const LIGHTNING_STEP: f64 = 0.02;

/// The rain and the lightning along the way fronts take over the land, at one moment.
///
/// Fronts are straight and reach from one side of a region to the other, so what there is
/// along the one line tells what there is anywhere: whoever sees far sees the rain that will
/// be there in half an hour, and that which has passed.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Horizon {
    /// The compass bearing the fronts come from, in radians.
    pub from_rad: f64,
    /// Rain in millimetres per hour, the first where the weather has gone to and the last
    /// where it comes from.
    rain_mm_h: [f64; PLACES],
    /// Strikes of lightning within sight in a minute, at the same places.
    lightning_per_min: [f64; PLACES],
}

impl Horizon {
    /// The same weather all around.
    pub const NONE: Self = Self {
        from_rad: 0.0,
        rain_mm_h: [0.0; PLACES],
        lightning_per_min: [0.0; PLACES],
    };
    /// How far it reaches to either side, in metres.
    pub const REACHES_M: f64 = APART_M * (PLACES / 2) as f64;
    /// How many bytes it takes, where there is any rain in it.
    pub const BYTES: usize = PLACES * 2;

    /// The rain in millimetres per hour and the lightning in strikes per minute that `at` gives
    /// for so many metres toward where the fronts come from.
    pub fn along(from_rad: f64, at: impl Fn(f64) -> (f64, f64)) -> Self {
        let mut horizon = Self {
            from_rad,
            ..Self::NONE
        };
        let places = horizon
            .rain_mm_h
            .iter_mut()
            .zip(&mut horizon.lightning_per_min);
        for (index, (rain, lightning)) in places.enumerate() {
            let (rain_mm_h, per_min) = at(index as f64 * APART_M - Self::REACHES_M);
            if rain_mm_h >= LEAST_MM_H {
                (*rain, *lightning) = (rain_mm_h, per_min.max(0.0));
            }
        }
        if horizon.is_dry() {
            Self::NONE
        } else {
            horizon
        }
    }

    /// Whether it rains nowhere within it.
    pub fn is_dry(&self) -> bool {
        self.rain_mm_h.iter().all(|rain| *rain <= 0.0)
    }

    /// The most lightning there is anywhere within it, in strikes a minute.
    pub fn most_lightning_per_min(&self) -> f64 {
        self.lightning_per_min.iter().copied().fold(0.0, f64::max)
    }

    /// How far a place so many metres east and north lies toward where the fronts come from,
    /// in metres.
    pub fn toward_m(&self, east_m: f64, north_m: f64) -> f64 {
        east_m * self.from_rad.sin() + north_m * self.from_rad.cos()
    }

    /// The rain at a place so many metres east and north, in millimetres per hour.
    pub fn rain_mm_h(&self, east_m: f64, north_m: f64) -> f64 {
        between(&self.rain_mm_h, self.toward_m(east_m, north_m))
    }

    /// The lightning at such a place, in strikes within sight of it in a minute.
    pub fn lightning_per_min(&self, east_m: f64, north_m: f64) -> f64 {
        between(&self.lightning_per_min, self.toward_m(east_m, north_m))
    }

    /// Its rain and its lightning as bytes, for a message; none of it where it is dry.
    pub fn bytes(&self) -> Option<[u8; Self::BYTES]> {
        if self.is_dry() {
            return None;
        }
        let mut bytes = [0; Self::BYTES];
        let step = |value: f64| value.round().clamp(0.0, 255.0) as u8;
        let rain = self.rain_mm_h.iter().map(|rain| {
            // What there is of it stays there.
            step((rain.sqrt() / RAIN_ROOT_STEP).max(if *rain > 0.0 { 1.0 } else { 0.0 }))
        });
        let lightning = self
            .lightning_per_min
            .iter()
            .map(|per_min| step(per_min / LIGHTNING_STEP));
        for (byte, value) in bytes.iter_mut().zip(rain.chain(lightning)) {
            *byte = value;
        }
        Some(bytes)
    }

    /// What [`Self::bytes`] stand for, with the bearing the fronts come from, in radians.
    pub fn from_bytes(from_rad: f64, bytes: &[u8; Self::BYTES]) -> Self {
        let mut horizon = Self {
            from_rad,
            ..Self::NONE
        };
        for (index, byte) in bytes.iter().enumerate() {
            let value = f64::from(*byte);
            if let Some(rain) = horizon.rain_mm_h.get_mut(index) {
                *rain = (value * RAIN_ROOT_STEP).powi(2);
            } else if let Some(lightning) = horizon.lightning_per_min.get_mut(index - PLACES) {
                *lightning = value * LIGHTNING_STEP;
            }
        }
        horizon
    }
}

/// The value so far along the line, in metres from its middle, and that of its end beyond it.
fn between(values: &[f64; PLACES], toward_m: f64) -> f64 {
    let place = ((toward_m + Horizon::REACHES_M) / APART_M).clamp(0.0, (PLACES - 1) as f64);
    let at = |index: f64| values.get(index as usize).copied().unwrap_or(0.0);
    let (low, high) = (at(place.floor()), at(place.ceil()));
    low + (high - low) * place.fract()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Rain that begins 10 km to the west.
    fn from_the_west() -> Horizon {
        Horizon::along(1.5 * std::f64::consts::PI, |toward_m| {
            if toward_m >= 10_000.0 {
                (9.0, 1.5)
            } else {
                (0.0, 0.7)
            }
        })
    }

    #[test]
    fn rain_is_seen_where_it_comes_from_and_nowhere_else() {
        let horizon = from_the_west();
        assert!(!horizon.is_dry());
        assert_eq!(horizon.rain_mm_h(-20_000.0, 0.0), 9.0);
        assert_eq!(horizon.rain_mm_h(-90_000.0, 0.0), 9.0);
        assert_eq!(horizon.rain_mm_h(20_000.0, 0.0), 0.0);
        assert!(horizon.rain_mm_h(0.0, 30_000.0) < 1e-6);
        assert!((horizon.rain_mm_h(-7_500.0, 0.0) - 4.5).abs() < 1e-6);
        // Lightning needs its rain.
        assert_eq!(horizon.lightning_per_min(0.0, 0.0), 0.0);
        assert_eq!(horizon.most_lightning_per_min(), 1.5);
        assert_eq!(Horizon::along(1.0, |_| (0.0, 0.0)), Horizon::NONE);
    }

    #[test]
    fn it_survives_the_trip_nearly_whole() {
        let horizon = from_the_west();
        let bytes = horizon.bytes().unwrap();
        let back = Horizon::from_bytes(horizon.from_rad, &bytes);
        assert!((back.rain_mm_h(-20_000.0, 0.0) - 9.0).abs() < 0.2);
        assert_eq!(back.lightning_per_min(-20_000.0, 0.0), 1.5);
        assert_eq!(
            Horizon::from_bytes(back.from_rad, &back.bytes().unwrap()),
            back
        );
        assert_eq!(Horizon::NONE.bytes(), None);
        let drizzle = Horizon::along(0.0, |_| (LEAST_MM_H, 0.0));
        assert!(!Horizon::from_bytes(0.0, &drizzle.bytes().unwrap()).is_dry());
    }
}
