//! Weather.
//!
//! A [`Climate`] is a region's table of monthly averages. A
//! [`WeatherModel`] turns that table, a seed and a moment into the
//! [`Weather`] of that moment: cloud, rain, sight distance, wind,
//! temperature and humidity. The weather is a pure function of the seed
//! and the clock, so skipping time, replaying a recording and every player
//! in a shared world all see the same sky. How it differs from place to
//! place follows from where the coast is: changes cross the region like
//! fronts, whose rain is seen from afar ([`Horizon`]), and [`LowCloud`] off the sea reaches only so far and so high. Nothing here reads a system
//! clock or a system random source.

mod air;
mod calendar;
mod climate;
mod coast;
mod hail;
mod high_cloud;
mod horizon;
mod kind;
mod lightning;
mod low_cloud;
mod model;
mod relief;
mod spout;
mod state;
mod tower;
mod warning;
mod whirl;

pub use air::{AirGrade, AirRules};
pub use calendar::{CivilDate, civil_date, days_in_month};
pub use climate::{Climate, Month};
pub use coast::Coast;
pub use high_cloud::high_cloud;
pub use horizon::Horizon;
pub use kind::WeatherKind;
pub use lightning::{Strike, strikes, strikes_where};
pub use low_cloud::LowCloud;
pub use model::{DayWeather, Site, WeatherModel, WeatherRules};
pub use relief::LandWind;
pub use spout::{MOST_SPOUTS, Spout, SpoutRules, Swirl, spouts_air_m_s};
pub use state::Weather;
pub use tower::{Heaping, Tower, towers_near};
pub use warning::{Danger, Warning, WarningRules};
pub use whirl::{Whirl, whirl_in, whirls_near};
