//! The work someone has: the orders they take to people's houses, and the shops they own, as
//! a save and a neighbouring server are told of it.

use ow_wire::{ByteReader, ByteWriter, WireError};

/// The most orders one round may be said to have.
const MAX_ORDERS: usize = 16;
/// The most shops one player may be said to own.
const MAX_SHOPS: usize = 64;
/// The least bytes an order takes: two places, a number, a sum and a time.
const LEAST_ORDER_BYTES: usize = 7 * 8 + 1;
/// The least bytes a shop takes: its place, a name, a kind, a sum and two times.
const LEAST_SHOP_BYTES: usize = 5 * 8 + 3;
/// The longest a round may be said to go on, in seconds: a year.
const MAX_TOOK_S: f64 = 366.0 * 86_400.0;

/// An order on its way to a house.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct KeptOrder {
    /// The number of the house, which whoever lives in it is made from.
    pub house: u64,
    /// The latitude of its front door, in radians.
    pub latitude_rad: f64,
    /// The longitude of its front door, in radians.
    pub longitude_rad: f64,
    /// How high it is, in metres above the ellipsoid.
    pub height_m: f64,
    /// The latitude of where its path comes to the street, in radians.
    pub gate_latitude_rad: f64,
    /// The longitude of that, in radians.
    pub gate_longitude_rad: f64,
    /// What it pays when it comes in time, in cents.
    pub pays_cents: i64,
    /// How long after the round began it still comes quickly, in seconds.
    pub quick_s: f64,
}

/// The orders someone takes round for a shop.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct KeptRound {
    /// The name of the shop.
    pub shop: String,
    /// The number of its keeper.
    pub keeper: u64,
    /// The orders that are still to be brought, in the order they are.
    pub orders: Vec<KeptOrder>,
    /// How many there were when the round began.
    pub of: u8,
    /// How long ago it began, in seconds of play.
    pub took_s: f64,
}

/// A shop someone owns.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct KeptShop {
    /// The latitude of its door, in radians.
    pub latitude_rad: f64,
    /// The longitude of its door, in radians.
    pub longitude_rad: f64,
    /// How high its floor is, in metres above the ellipsoid.
    pub height_m: f64,
    /// What it is called.
    pub name: String,
    /// The number of its kind.
    pub kind: u8,
    /// What was paid for it, in cents.
    pub paid_cents: i64,
    /// When its till was last emptied, in seconds since 1970 of the world's time.
    pub since_s: f64,
    /// For how many hours of being open it had goods then.
    pub stocked_h: f64,
}

/// The work someone has.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct KeptWork {
    /// The orders they take round, if they do.
    pub round: Option<KeptRound>,
    /// The shops they own.
    pub shops: Vec<KeptShop>,
}

fn is_a_place(latitude_rad: f64, longitude_rad: f64) -> bool {
    latitude_rad.abs() <= std::f64::consts::FRAC_PI_2 && longitude_rad.abs() <= std::f64::consts::PI
}

impl KeptOrder {
    fn is_sound(&self) -> bool {
        is_a_place(self.latitude_rad, self.longitude_rad)
            && is_a_place(self.gate_latitude_rad, self.gate_longitude_rad)
            && self.height_m.is_finite()
            && self.pays_cents >= 0
            && (0.0..=MAX_TOOK_S).contains(&self.quick_s)
    }
}

impl KeptShop {
    fn is_sound(&self) -> bool {
        is_a_place(self.latitude_rad, self.longitude_rad)
            && self.height_m.is_finite()
            && self.paid_cents >= 0
            && self.since_s.is_finite()
            && (0.0..=1e6).contains(&self.stocked_h)
    }
}

/// Writes the work someone has.
pub(crate) fn write_work(to: &mut ByteWriter, work: &KeptWork) {
    to.bool(work.round.is_some());
    if let Some(round) = &work.round {
        to.string(&round.shop);
        to.u64(round.keeper);
        to.u8(round.of);
        to.f64(round.took_s);
        let orders = &round.orders[..round.orders.len().min(MAX_ORDERS)];
        to.varint(orders.len() as u64);
        for order in orders {
            to.u64(order.house);
            for number in [
                order.latitude_rad,
                order.longitude_rad,
                order.height_m,
                order.gate_latitude_rad,
                order.gate_longitude_rad,
                order.quick_s,
            ] {
                to.f64(number);
            }
            to.signed_varint(order.pays_cents);
        }
    }
    let shops = &work.shops[..work.shops.len().min(MAX_SHOPS)];
    to.varint(shops.len() as u64);
    for shop in shops {
        for number in [
            shop.latitude_rad,
            shop.longitude_rad,
            shop.height_m,
            shop.since_s,
            shop.stocked_h,
        ] {
            to.f64(number);
        }
        to.string(&shop.name);
        to.u8(shop.kind);
        to.signed_varint(shop.paid_cents);
    }
}

/// Reads the work someone has: `None` inside when the bytes read but say something that
/// cannot be.
pub(crate) fn read_work(from: &mut ByteReader<'_>) -> Result<Option<KeptWork>, WireError> {
    let mut work = KeptWork::default();
    if from.bool()? {
        let mut round = KeptRound {
            shop: from.string()?.to_owned(),
            keeper: from.u64()?,
            orders: Vec::new(),
            of: from.u8()?,
            took_s: from.f64()?,
        };
        let count = from.count(LEAST_ORDER_BYTES)?;
        if count > MAX_ORDERS || !(0.0..=MAX_TOOK_S).contains(&round.took_s) {
            return Ok(None);
        }
        for _ in 0..count {
            let order = KeptOrder {
                house: from.u64()?,
                latitude_rad: from.f64()?,
                longitude_rad: from.f64()?,
                height_m: from.f64()?,
                gate_latitude_rad: from.f64()?,
                gate_longitude_rad: from.f64()?,
                quick_s: from.f64()?,
                pays_cents: from.signed_varint()?,
            };
            if !order.is_sound() {
                return Ok(None);
            }
            round.orders.push(order);
        }
        work.round = Some(round);
    }
    let count = from.count(LEAST_SHOP_BYTES)?;
    if count > MAX_SHOPS {
        return Ok(None);
    }
    for _ in 0..count {
        let shop = KeptShop {
            latitude_rad: from.f64()?,
            longitude_rad: from.f64()?,
            height_m: from.f64()?,
            since_s: from.f64()?,
            stocked_h: from.f64()?,
            name: from.string()?.to_owned(),
            kind: from.u8()?,
            paid_cents: from.signed_varint()?,
        };
        if !shop.is_sound() {
            return Ok(None);
        }
        work.shops.push(shop);
    }
    Ok(Some(work))
}

/// Some work, for tests.
#[cfg(test)]
pub(crate) fn example() -> KeptWork {
    let order = KeptOrder {
        house: 77,
        latitude_rad: 0.59,
        longitude_rad: -2.07,
        height_m: 12.0,
        gate_latitude_rad: 0.590_001,
        gate_longitude_rad: -2.07,
        pays_cents: 1_200,
        quick_s: 210.0,
    };
    KeptWork {
        round: Some(KeptRound {
            shop: "Palm Kite Kitchen".to_owned(),
            keeper: 9,
            orders: vec![order, KeptOrder { house: 78, ..order }],
            of: 3,
            took_s: 95.0,
        }),
        shops: vec![KeptShop {
            latitude_rad: 0.59,
            longitude_rad: -2.07,
            height_m: 12.0,
            name: "Blue Gull Coffee".to_owned(),
            kind: 1,
            paid_cents: 278_000,
            since_s: 1_707_100_000.0,
            stocked_h: 24.0,
        }],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn work_that_cannot_be_is_told_from_work_that_can() {
        let sound = example();
        let through = |work: &KeptWork| {
            let mut to = ByteWriter::new();
            write_work(&mut to, work);
            read_work(&mut ByteReader::new(&to.into_bytes()))
        };
        assert_eq!(through(&sound), Ok(Some(sound.clone())));
        assert_eq!(through(&KeptWork::default()), Ok(Some(KeptWork::default())));
        for spoil in [
            |work: &mut KeptWork| work.shops[0].latitude_rad = 2.0,
            |work: &mut KeptWork| work.shops[0].since_s = f64::NAN,
            |work: &mut KeptWork| work.shops[0].stocked_h = -1.0,
            |work: &mut KeptWork| work.shops[0].paid_cents = -1,
            |work: &mut KeptWork| work.round.as_mut().unwrap().took_s = -1.0,
            |work: &mut KeptWork| work.round.as_mut().unwrap().orders[1].pays_cents = -1,
            |work: &mut KeptWork| work.round.as_mut().unwrap().orders[1].gate_latitude_rad = 9.0,
        ] {
            let mut odd = sound.clone();
            spoil(&mut odd);
            assert_eq!(through(&odd), Ok(None), "{odd:?}");
        }
    }
}
