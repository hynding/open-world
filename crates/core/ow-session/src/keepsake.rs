//! What there was to see of somebody or something, and the weather it was in, for files that
//! outlive the build that wrote them.
//!
//! Messages number the figures, and the numbers change with a build. What a player keeps goes
//! by their names instead, like the runs of a challenge.

use crate::{Appearance, Guise, StandIn};
use ow_weather::{Horizon, LandWind, LowCloud, Weather, WeatherKind};
use ow_wire::{ByteReader, ByteWriter, WireError};

fn name_of(kind: StandIn) -> String {
    format!("{kind:?}")
}

/// Writes how something looks.
pub fn write_look(w: &mut ByteWriter, look: &Appearance, guise: Option<Guise>) {
    match look {
        Appearance::Figure { kind, .. } => w.string(&name_of(*kind)),
        _ => w.string(""),
    }
    look.write(w);
    Guise::write(guise, w);
}

/// Reads what [`write_look`] wrote. A figure this build does not know is somebody on foot.
pub fn read_look(r: &mut ByteReader<'_>) -> Result<(Appearance, Option<Guise>), WireError> {
    let name = r.string()?;
    let known = StandIn::ALL
        .iter()
        .copied()
        .find(|kind| name_of(*kind) == name);
    let mut look = Appearance::read(r)?;
    if let Appearance::Figure { kind, .. } = &mut look {
        *kind = known.unwrap_or(StandIn::Person);
    }
    let numbers = match &look {
        Appearance::Hidden | Appearance::Model { .. } | Appearance::Chessmen { .. } => true,
        Appearance::Machine { color, .. } => is_real([0.0; 3], color, 0.0),
        Appearance::Screen { size, .. } => size.iter().all(|part| part.is_finite()),
        Appearance::Primitive { size, color, .. } => is_real(size.to_array(), color, 0.0),
        Appearance::Figure {
            size,
            color,
            ground_drop,
            ..
        } => is_real(size.to_array(), color, *ground_drop),
        Appearance::Carried {
            size,
            color,
            lights_m,
            ..
        } => is_real(size.to_array(), color, *lights_m),
    };
    if !numbers {
        return Err(WireError::WrongMagic);
    }
    Ok((look, Guise::read(r)?))
}

fn is_real(size: [f32; 3], color: &[f32; 4], other: f32) -> bool {
    size.iter()
        .chain(color)
        .chain([&other])
        .all(|part| part.is_finite())
}

/// Writes a moment's weather.
pub fn write_weather(w: &mut ByteWriter, weather: &Weather) {
    w.u8(weather.kind.number());
    let low = weather.low_cloud;
    for number in [
        weather.cloud_cover,
        weather.rain_mm_h,
        weather.visibility_m,
        weather.wind_east_m_s,
        weather.wind_north_m_s,
        weather.gust_m_s,
        weather.temperature_c,
        weather.humidity,
        weather.wetness,
        weather.lightning_per_min,
        weather.sea_c,
        low.reach_m,
        low.base_m,
        low.top_m,
    ] {
        w.f32(number as f32);
    }
}

/// Reads what [`write_weather`] wrote.
pub fn read_weather(r: &mut ByteReader<'_>) -> Result<Weather, WireError> {
    let number = r.u8()?;
    let kind = WeatherKind::from_number(number).ok_or(WireError::UnknownTag(number))?;
    let mut next = || match r.f32()? {
        number if number.is_finite() => Ok(f64::from(number)),
        _ => Err(WireError::WrongMagic),
    };
    Ok(Weather {
        kind,
        cloud_cover: next()?,
        rain_mm_h: next()?,
        visibility_m: next()?,
        wind_east_m_s: next()?,
        wind_north_m_s: next()?,
        gust_m_s: next()?,
        temperature_c: next()?,
        humidity: next()?,
        wetness: next()?,
        lightning_per_min: next()?,
        sea_c: next()?,
        low_cloud: LowCloud {
            reach_m: next()?,
            base_m: next()?,
            top_m: next()?,
        },
        land: LandWind::NONE,
        horizon: Horizon::NONE,
        swirl: (0.0, 0.0, 0.0),
    })
}

/// Writes the rain round a place. Where there is none it takes one byte.
pub fn write_horizon(w: &mut ByteWriter, horizon: &Horizon) {
    let bytes = horizon.bytes();
    w.bool(bytes.is_some());
    if let Some(bytes) = bytes {
        w.f32(horizon.from_rad as f32);
        for byte in bytes {
            w.u8(byte);
        }
    }
}

/// Reads what [`write_horizon`] wrote.
pub fn read_horizon(r: &mut ByteReader<'_>) -> Result<Horizon, WireError> {
    if !r.bool()? {
        return Ok(Horizon::NONE);
    }
    let from_rad = r.f32()?;
    if !from_rad.is_finite() {
        return Err(WireError::WrongMagic);
    }
    let mut bytes = [0; Horizon::BYTES];
    for byte in &mut bytes {
        *byte = r.u8()?;
    }
    Ok(Horizon::from_bytes(f64::from(from_rad), &bytes))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Dents;
    use ow_math::Vec3;

    #[test]
    fn looks_go_by_the_names_of_figures() {
        let car = Appearance::Figure {
            kind: StandIn::PoliceCar,
            size: Vec3::new(1.9, 1.5, 4.6),
            color: [0.1, 0.1, 0.1, 1.0],
            ground_drop: 0.5,
            dents: Dents::NONE,
        };
        let guise = Some(Guise::invented(9));
        let mut w = ByteWriter::new();
        write_look(&mut w, &car, guise);
        write_look(&mut w, &Appearance::Hidden, None);
        let bytes = w.into_bytes();
        let mut r = ByteReader::new(&bytes);
        assert_eq!(read_look(&mut r), Ok((car, guise)));
        assert_eq!(read_look(&mut r), Ok((Appearance::Hidden, None)));
        for cut in 0..bytes.len() - 3 {
            assert!(read_look(&mut ByteReader::new(&bytes[..cut])).is_err());
        }
        // A figure of a build to come.
        let other = String::from_utf8_lossy(&bytes[..10]).replace("Police", "Polite");
        let mut bytes = bytes;
        bytes[..10].copy_from_slice(other.as_bytes());
        let (look, _) = read_look(&mut ByteReader::new(&bytes)).unwrap();
        assert!(matches!(
            look,
            Appearance::Figure {
                kind: StandIn::Person,
                ..
            }
        ));
    }

    #[test]
    fn the_rain_all_round_survives_the_trip_and_none_takes_a_byte() {
        let made = Horizon::along(5.0, |toward_m| (toward_m.max(0.0) / 5_000.0, 0.5));
        for (horizon, takes) in [(made, 5 + Horizon::BYTES), (Horizon::NONE, 1)] {
            let mut w = ByteWriter::new();
            write_horizon(&mut w, &horizon);
            let bytes = w.into_bytes();
            assert_eq!(bytes.len(), takes);
            let back = read_horizon(&mut ByteReader::new(&bytes)).unwrap();
            assert_eq!(back.is_dry(), horizon.is_dry());
            let there = |horizon: &Horizon| horizon.rain_mm_h(0.0, 20_000.0);
            assert!((there(&back) - there(&horizon)).abs() < 0.2);
            assert!(read_horizon(&mut ByteReader::new(&bytes[..takes - 1])).is_err());
        }
    }

    #[test]
    fn weather_survives_the_trip() {
        let weather = Weather {
            kind: WeatherKind::Storm,
            rain_mm_h: 12.5,
            ..Weather::fair()
        };
        let mut w = ByteWriter::new();
        write_weather(&mut w, &weather);
        let bytes = w.into_bytes();
        let back = read_weather(&mut ByteReader::new(&bytes)).unwrap();
        assert_eq!((back.kind, back.rain_mm_h), (WeatherKind::Storm, 12.5));
        assert!(read_weather(&mut ByteReader::new(&bytes[..20])).is_err());
    }
}
