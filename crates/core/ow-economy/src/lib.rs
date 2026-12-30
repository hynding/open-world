//! Shops: what kind each is, what it is called, what it stocks at what
//! price, when it is open, and buying and selling against an inventory.
//!
//! Shop names are invented from the kind and a seed. No real business is
//! named.

mod cab;
mod fares;
mod halls;
mod hire;
mod property;
mod shop;
mod work;

pub use cab::CabRules;
pub use fares::FareRules;
pub use halls::HallRules;
pub use hire::HireRules;
pub use property::PropertyRules;
pub use shop::{EconomyRules, Receipt, Shop, ShopKind, Stock, TradeError, shop_name};
pub use work::WorkRules;
