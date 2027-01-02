//! Shops: what kind each is, what it is called, what it stocks at what
//! price, when it is open, and buying and selling against an inventory;
//! what runs short in all of them, and how they come and go.
//!
//! Shop names are invented from the kind and a seed. No real business is
//! named.

mod cab;
mod delivery;
mod fares;
mod goods;
mod halls;
mod hire;
mod property;
mod rebuild;
mod rounds;
mod shop;
mod supply;
mod tenancy;
mod till;
mod trade;
mod work;

pub use cab::CabRules;
pub use delivery::DeliveryRules;
pub use fares::FareRules;
pub use goods::GoodsRules;
pub use halls::HallRules;
pub use hire::HireRules;
pub use property::PropertyRules;
pub use rebuild::RebuildRules;
pub use rounds::{Came, RoundRules};
pub use shop::{Customer, EconomyRules, Receipt, Shop, ShopKind, Stock, TradeError, shop_name};
pub use supply::{Cause, Good, Lately, Shortage, SupplyRules};
pub use tenancy::TenancyRules;
pub use till::{Mood, Order, Put, TillRules};
pub use trade::{TradeRules, hours_open};
pub use work::WorkRules;
