//! Weather.
//!
//! A [`Climate`] is a region's table of monthly averages. A
//! [`WeatherModel`] turns that table, a seed and a moment into the
//! [`Weather`] of that moment: cloud, rain, sight distance, wind,
//! temperature and humidity. The weather is a pure function of the seed
//! and the clock, so skipping time, replaying a recording and every player
//! in a shared world all see the same sky. Nothing here reads a system
//! clock or a system random source.

mod calendar;
mod climate;
mod kind;
mod model;
mod state;

pub use calendar::{CivilDate, civil_date, days_in_month};
pub use climate::{Climate, Month};
pub use kind::WeatherKind;
pub use model::{DayWeather, Site, WeatherModel, WeatherRules};
pub use state::Weather;
