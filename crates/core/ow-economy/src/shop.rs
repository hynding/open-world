//! One shop.

use crate::{Shortage, SupplyRules};
use ow_inventory::{Catalogue, Inventory, InventoryError};
use ow_math::SeededRng;
use ow_rules::rule_struct;
use std::fmt;

/// What a shop sells.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ShopKind {
    /// Restaurants and takeaways.
    Food,
    /// Cafes and bakeries.
    Cafe,
    /// Groceries and convenience stores.
    Grocery,
    /// Clothes and accessories.
    Clothing,
    /// Sports, surf and outdoor gear.
    Sport,
    /// Tools and hardware.
    Hardware,
    /// Fuel stations.
    Fuel,
    /// Anything else that sells things.
    General,
    /// Tables on the grass before a house, with what its people no longer want.
    YardSale,
    /// Bars and clubs, which open when the other shops shut.
    Bar,
}

impl ShopKind {
    /// Every kind of shop.
    pub const ALL: [Self; 10] = [
        Self::Food,
        Self::Cafe,
        Self::Grocery,
        Self::Clothing,
        Self::Sport,
        Self::Hardware,
        Self::Fuel,
        Self::General,
        Self::YardSale,
        Self::Bar,
    ];

    /// The word for this kind in an item's `sold-by` line.
    pub fn word(self) -> &'static str {
        match self {
            Self::Food => "food",
            Self::Cafe => "cafe",
            Self::Grocery => "grocery",
            Self::Clothing => "clothing",
            Self::Sport => "sport",
            Self::Hardware => "hardware",
            Self::Fuel => "fuel",
            Self::General => "general",
            Self::YardSale => "yard-sale",
            Self::Bar => "bar",
        }
    }

    /// What the player is told the shop is.
    pub fn title(self) -> &'static str {
        match self {
            Self::Food => "restaurant",
            Self::Cafe => "cafe",
            Self::Grocery => "grocery",
            Self::Clothing => "clothes shop",
            Self::Sport => "sports and outdoor shop",
            Self::Hardware => "hardware shop",
            Self::Fuel => "fuel station",
            Self::General => "general store",
            Self::YardSale => "yard sale",
            Self::Bar => "bar",
        }
    }

    /// The kind with this number, as tiles store it.
    pub fn from_index(index: u8) -> Option<Self> {
        Self::ALL.get(usize::from(index)).copied()
    }

    /// The number tiles store for this kind.
    pub fn index(self) -> u8 {
        Self::ALL.iter().position(|kind| *kind == self).unwrap_or(0) as u8
    }

    /// The kind of shop for a place category from map data, such as
    /// `coffee_shop` or `surf_shop`. `None` when the place sells nothing a
    /// player can buy, such as an office or a school.
    pub fn from_category(category: &str) -> Option<Self> {
        let category = category.to_ascii_lowercase();
        let has = |words: &[&str]| words.iter().any(|word| category.contains(word));
        if has(&["gas_station", "fuel", "petrol"]) {
            Some(Self::Fuel)
        } else if has(&[
            "coffee",
            "cafe",
            "bakery",
            "tea_room",
            "juice",
            "donut",
            "ice_cream",
        ]) {
            Some(Self::Cafe)
        } else if has(&[
            "restaurant",
            "pizza",
            "burger",
            "sandwich",
            "fast_food",
            "diner",
            "taco",
            "sushi",
            "food_truck",
            "deli",
            "bar_and_grill",
        ]) {
            Some(Self::Food)
        } else if is_bar(&category) {
            Some(Self::Bar)
        } else if has(&[
            "grocery",
            "supermarket",
            "convenience",
            "liquor",
            "market",
            "pharmacy",
        ]) {
            Some(Self::Grocery)
        } else if has(&[
            "clothing", "fashion", "shoe", "boutique", "apparel", "jewelry",
        ]) {
            Some(Self::Clothing)
        } else if has(&[
            "surf",
            "sport",
            "outdoor",
            "bicycle",
            "bike",
            "dive",
            "skate",
            "fitness_equipment",
        ]) {
            Some(Self::Sport)
        } else if has(&[
            "hardware",
            "tool",
            "home_improvement",
            "building_supply",
            "auto_parts",
        ]) {
            Some(Self::Hardware)
        } else if has(&["store", "shop", "retail", "gift", "souvenir", "department"]) {
            Some(Self::General)
        } else {
            None
        }
    }

    /// The hours of the day the shop is open, from and until. One that shuts after midnight is
    /// open until more than 24.
    pub fn opening_hours(self) -> (f64, f64) {
        match self {
            Self::Cafe => (6.0, 18.0),
            Self::Food => (11.0, 23.0),
            Self::Grocery => (7.0, 22.0),
            Self::Fuel => (0.0, 24.0),
            Self::Clothing | Self::Sport | Self::General => (10.0, 20.0),
            Self::Hardware => (8.0, 18.0),
            // It is only there while it sells.
            Self::YardSale => (0.0, 24.0),
            Self::Bar => (17.0, 26.0),
        }
    }

    /// True when the shop is open at this hour of the local day, 0 to 24.
    pub fn is_open(self, hour: f64) -> bool {
        let (from, until) = self.opening_hours();
        // What opened the evening before may still be open.
        (from..until).contains(&hour) || (from..until).contains(&(hour + 24.0))
    }
}

/// Whether a place category from map data is somewhere people go in the evening to drink, hear
/// music or dance. Whole words count: a barber is none, and a shop that sells bottles is a shop.
fn is_bar(category: &str) -> bool {
    const ARE: [&str; 9] = [
        "bar",
        "pub",
        "brewery",
        "lounge",
        "nightclub",
        "speakeasy",
        "karaoke",
        "jazz",
        "taproom",
    ];
    const NAMED: [&str; 3] = ["night_club", "dance_club", "beer_garden"];
    const NOT: [&str; 8] = [
        "dry",
        "oxygen",
        "crawl",
        "airport",
        "store",
        "shop",
        "supply",
        "equipment",
    ];
    let has = |words: &[&str]| category.split('_').any(|part| words.contains(&part));
    (has(&ARE) || NAMED.iter().any(|name| category.contains(name))) && !has(&NOT)
}

const FIRST_WORDS: [&str; 16] = [
    "Blue", "Golden", "Little", "Pacific", "Sunny", "Old", "Bright", "Salt", "Palm", "Seven",
    "Canyon", "Harbor", "Coral", "Lucky", "Quiet", "Copper",
];
const SECOND_WORDS: [&str; 16] = [
    "Wave", "Gull", "Lantern", "Anchor", "Poppy", "Pelican", "Dune", "Sparrow", "Tide", "Orchard",
    "Compass", "Heron", "Pebble", "Marigold", "Kite", "Juniper",
];

/// What is written on the sign of a yard sale.
const YARD_SALE_NAMES: [&str; 6] = [
    "Front Lawn Finds",
    "Attic and Garage",
    "Odds and Ends",
    "Nearly New",
    "Moving Out",
    "Everything Must Go",
];
/// How many things a yard sale has at least and at most.
const YARD_SALE_THINGS: (usize, usize) = (5, 9);
/// What they are sold for there, as a share of what they cost new.
const SECOND_HAND: (f64, f64) = (0.2, 0.5);

/// An invented name for a shop of this kind. The same seed always gives
/// the same name.
pub fn shop_name(kind: ShopKind, seed: u64) -> String {
    let mut rng = SeededRng::new(seed);
    if kind == ShopKind::YardSale {
        return YARD_SALE_NAMES[rng.index(YARD_SALE_NAMES.len())].to_owned();
    }
    let first = FIRST_WORDS[rng.index(FIRST_WORDS.len())];
    let second = SECOND_WORDS[rng.index(SECOND_WORDS.len())];
    let endings: &[&str] = match kind {
        ShopKind::Food => &["Kitchen", "Grill", "Table"],
        ShopKind::Cafe => &["Coffee", "Bakery", "Cafe"],
        ShopKind::Grocery => &["Market", "Grocery", "Pantry"],
        ShopKind::Clothing => &["Outfitters", "Threads", "Clothing"],
        ShopKind::Sport => &["Surf and Sport", "Outdoors", "Board Shop"],
        ShopKind::Hardware => &["Hardware", "Tool and Supply", "Mercantile"],
        ShopKind::Fuel => &["Fuel", "Gas and Go", "Service Station"],
        ShopKind::Bar => &["Taproom", "Bar", "Lounge"],
        ShopKind::YardSale | ShopKind::General => &["General Store", "Trading Post", "Goods"],
    };
    let ending = endings[rng.index(endings.len())];
    format!("{first} {second} {ending}")
}

rule_struct! {
    /// How money and shops behave.
    pub struct EconomyRules under "economy" {
        /// The money a player starts with, in dollars.
        starting_money: 250.0,
        /// The most a person can carry, in kilograms.
        carry_kg: 90.0,
        /// A shop's price as a multiple of an item's usual price.
        markup: 1.0,
        /// How far a shop's prices stray from the usual, as a share: 0.1
        /// is ten percent either way.
        price_spread: 0.1,
        /// What a shop pays for an item, as a share of its own price.
        buy_back: 0.4,
        /// How many of each item a shop holds when stocked.
        stock_count: 12.0,
        /// How much dearer an item gets with each pack sold, as a share of
        /// its price, and how much cheaper with each the shop buys. 0 keeps
        /// prices as they are.
        price_moves: 0.05,
        /// The farthest a price moves, as a multiple of what it was: 1.5 is
        /// half as much again, or a third less.
        price_moves_most: 1.5,
        /// The time in which a price goes half way back to what it was, in
        /// minutes of play.
        price_settles_minutes: 10.0,
        /// How often a shop puts another pack of what it is short of on the
        /// shelf, in minutes of play. 0 never does.
        restock_minutes: 3.0,
        /// 1 when shops close outside their hours, 0 when always open.
        keep_hours: 1.0,
        /// 1 when a player starts with a parachute, a wingsuit, a jetpack
        /// and a grappling line, 0 when each has to be bought.
        starter_gear: 1.0,
        /// How much less a shop asks for its offer of the day, as a share of
        /// its price. 0 has no offers.
        offer_share: 0.3,
        /// How much less it asks of somebody its keeper knows well.
        regular_share: 0.1,
        /// What a coin telescope takes, in dollars.
        telescope_price: 1.0,
        /// How long a telescope stays open for that, in seconds.
        telescope_open_s: 150.0,
    }
}

/// One line of a shop's stock.
#[derive(Debug, Clone, PartialEq)]
pub struct Stock {
    /// The item's identifier.
    pub item: String,
    /// The shop's price for a pack, in cents.
    pub price_cents: i64,
    /// What the shop asks for a pack when nobody has bought or sold any
    /// for a while, in cents.
    pub usual_cents: i64,
    /// How many more packs were sold than bought of late: what moves the
    /// price.
    pub wanted: f64,
    /// How far along the next pack for the shelf is, 0 to 1.
    pub on_its_way: f64,
    /// How many are in a pack: 1 for most things.
    pub pack: u32,
    /// How many packs are left.
    pub count: u32,
    /// How short it is in all the shops, from 0 for not at all to 1.
    pub short: f64,
    /// How many times its price it costs for that.
    pub dearer: f64,
    /// How many packs the shop has at most as long as it is short; `None` for a full shelf.
    pub at_most: Option<u32>,
}

impl Stock {
    /// A line that nobody has bought or sold any of.
    fn new(item: String, usual_cents: i64, (pack, count): (u32, u32)) -> Self {
        Self {
            item,
            price_cents: usual_cents,
            usual_cents,
            wanted: 0.0,
            on_its_way: 0.0,
            pack,
            count,
            short: 0.0,
            dearer: 1.0,
            at_most: None,
        }
    }

    /// Notes `packs` more sold than bought, fewer when negative, and moves
    /// the price.
    fn moves(&mut self, packs: f64, rules: &EconomyRules) {
        let step = 1.0 + rules.price_moves.max(0.0);
        let most = rules.price_moves_most.max(1.0);
        // More than moves the price as far as it goes counts for no more,
        // or it would take long to settle.
        let most_packs = if step > 1.0 {
            most.ln() / step.ln()
        } else {
            0.0
        };
        self.wanted = (self.wanted + packs).clamp(-most_packs, most_packs);
        let factor = step.powf(self.wanted) * self.dearer;
        self.price_cents = ((self.usual_cents as f64 * factor).round() as i64).max(1);
    }
}

/// Why a trade did not happen.
#[derive(Debug, Clone, PartialEq)]
pub enum TradeError {
    /// The shop has no such line of stock.
    NoSuchLine(usize),
    /// The shop has none left.
    SoldOut(String),
    /// The shop does not deal in this item.
    NotWanted(String),
    /// The buyer's inventory refused: no money, or too heavy.
    Inventory(InventoryError),
}

impl fmt::Display for TradeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoSuchLine(line) => write!(f, "the shop has no line {line}"),
            Self::SoldOut(item) => write!(f, "{item} is sold out"),
            Self::NotWanted(item) => write!(f, "the shop does not buy {item}"),
            Self::Inventory(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for TradeError {}

impl From<InventoryError> for TradeError {
    fn from(error: InventoryError) -> Self {
        Self::Inventory(error)
    }
}

/// What changed hands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Receipt {
    /// The item's identifier.
    pub item: String,
    /// The money paid by the customer, in cents; negative when the shop
    /// paid the customer.
    pub paid_cents: i64,
}

/// A shop.
#[derive(Debug, Clone, PartialEq)]
pub struct Shop {
    /// What it sells.
    pub kind: ShopKind,
    /// Its invented name.
    pub name: String,
    /// What it has, in order of item identifier.
    pub stock: Vec<Stock>,
    /// The line of its stock that is the offer of the day, if there is one.
    pub offer: Option<usize>,
    /// How much less it asks for everything, as a share of its prices: in the sales, when it
    /// closes down and when it has just opened.
    pub all_off: f64,
}

/// Who asks for something at a counter.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Customer {
    /// Anybody.
    #[default]
    Anybody,
    /// Somebody the keeper knows well.
    Regular,
    /// The owner, who pays this share of the price.
    Owner(f64),
}

impl Shop {
    /// A shop of this kind, named and stocked from the catalogue. The same
    /// seed always gives the same shop.
    pub fn stocked(kind: ShopKind, seed: u64, catalogue: &Catalogue, rules: &EconomyRules) -> Self {
        Self::stocked_with(kind, kind.word(), seed, catalogue, rules)
    }

    /// A shop of a kind that sells what the catalogue has for another word, such as the stall
    /// at a festival. The same seed always gives the same shop.
    pub fn stocked_with(
        kind: ShopKind,
        word: &str,
        seed: u64,
        catalogue: &Catalogue,
        rules: &EconomyRules,
    ) -> Self {
        let mut rng = SeededRng::new(seed).fork(1);
        let spread = rules.price_spread.clamp(0.0, 0.9);
        let stock = catalogue
            .sold_by(word)
            .map(|item| {
                let factor = rules.markup.max(0.0) * (1.0 + rng.range(-spread, spread));
                let pack_cents = item.price_cents as f64 * f64::from(item.pack);
                // Whole cents, and never free.
                let usual_cents = ((pack_cents * factor).round() as i64).max(1);
                let count = rules.stock_count.max(0.0) as u32;
                Stock::new(item.id.clone(), usual_cents, (item.pack, count))
            })
            .collect();
        Self {
            kind,
            name: shop_name(kind, seed),
            stock,
            offer: None,
            all_off: 0.0,
        }
    }

    /// A yard sale: a few things from the catalogue, one of each, for far less than they cost
    /// new. The same seed always gives the same one.
    pub fn yard_sale(seed: u64, catalogue: &Catalogue, rules: &EconomyRules) -> Self {
        let kind = ShopKind::YardSale;
        let mut rng = SeededRng::new(seed).fork(2);
        let mut things: Vec<_> = catalogue
            .sold_by(kind.word())
            .map(|item| (rng.next_u64(), item))
            .collect();
        things.sort_by_key(|(drawn, _)| *drawn);
        let (least, most) = YARD_SALE_THINGS;
        things.truncate(least + rng.index(most - least + 1));
        things.sort_by(|a, b| a.1.id.cmp(&b.1.id));
        let stock = things
            .into_iter()
            .map(|(_, item)| {
                let share = rng.range(SECOND_HAND.0, SECOND_HAND.1) * rules.markup.max(0.0);
                // Nobody there has small change: whole dollars.
                let dollars = (item.price_cents as f64 / 100.0 * share).round().max(1.0);
                let usual_cents = dollars as i64 * 100;
                Stock::new(item.id.clone(), usual_cents, (1, 1))
            })
            .collect();
        Self {
            kind,
            name: shop_name(kind, seed),
            stock,
            offer: None,
            all_off: 0.0,
        }
    }

    /// True when the shop is open at this hour of the local day.
    pub fn is_open(&self, hour: f64, rules: &EconomyRules) -> bool {
        rules.keep_hours < 0.5 || self.kind.is_open(hour)
    }

    /// Puts up the offer of a day, by the day's number and that of the shop: always the same
    /// for the same two. A yard sale has none.
    pub fn put_up_offer(&mut self, seed: u64, day: i64, rules: &EconomyRules) {
        let has_one = rules.offer_share > 0.0 && self.kind != ShopKind::YardSale;
        self.offer = (has_one && !self.stock.is_empty()).then(|| {
            SeededRng::new(seed)
                .fork(day as u64 ^ 0x006f_6666_6572)
                .index(self.stock.len())
        });
    }

    /// What the shop asks somebody for a pack of the stock line `line`, in cents: the least
    /// of what the offer of the day and who they are make of its price.
    pub fn asks_cents(&self, line: usize, of: Customer, rules: &EconomyRules) -> Option<i64> {
        let stock = self.stock.get(line)?;
        let offer = if self.offer == Some(line) {
            1.0 - rules.offer_share
        } else {
            1.0
        };
        let theirs = match of {
            Customer::Anybody => 1.0,
            Customer::Regular => 1.0 - rules.regular_share,
            Customer::Owner(share) => share,
        };
        // Never less than what the shop itself gives for it, or it could be sold back at once
        // for more.
        let least = rules.buy_back.clamp(0.0, 1.0);
        let share = offer.min(theirs).min(1.0 - self.all_off).clamp(least, 1.0);
        Some(((stock.price_cents as f64 * share).round() as i64).max(1))
    }

    /// What the shop asks somebody for a thing off its shelves that is on no line of its stock
    /// and usually costs so many cents.
    pub fn asks_off_the_shelf(&self, price_cents: i64, of: Customer, rules: &EconomyRules) -> i64 {
        let theirs = match of {
            Customer::Anybody => 1.0,
            Customer::Regular => 1.0 - rules.regular_share,
            Customer::Owner(share) => share,
        };
        let least = rules.buy_back.clamp(0.0, 1.0);
        let share = theirs.min(1.0 - self.all_off).clamp(least, 1.0);
        ((price_cents as f64 * share).round() as i64).max(1)
    }

    /// Sells a pack of the stock line `line`, counted from 0, to `customer`.
    /// Nothing changes unless the whole trade can happen. The next pack is
    /// dearer.
    pub fn sell_to(
        &mut self,
        line: usize,
        customer: &mut Inventory,
        catalogue: &Catalogue,
        rules: &EconomyRules,
    ) -> Result<Receipt, TradeError> {
        self.sell_as_to((line, Customer::Anybody), customer, catalogue, rules)
    }

    /// The same for what the shop asks of whoever the customer is to it.
    pub fn sell_as_to(
        &mut self,
        (line, of): (usize, Customer),
        customer: &mut Inventory,
        catalogue: &Catalogue,
        rules: &EconomyRules,
    ) -> Result<Receipt, TradeError> {
        let asks = self.asks_cents(line, of, rules);
        let price_cents = asks.ok_or(TradeError::NoSuchLine(line))?;
        let stock = self.stock.get(line).ok_or(TradeError::NoSuchLine(line))?;
        if stock.count == 0 {
            return Err(TradeError::SoldOut(stock.item.clone()));
        }
        if price_cents > customer.money_cents {
            return Err(InventoryError::CannotAfford {
                price_cents,
                money_cents: customer.money_cents,
            }
            .into());
        }
        let item = stock.item.clone();
        customer.add(&item, stock.pack, catalogue)?;
        customer.pay(price_cents)?;
        if let Some(stock) = self.stock.get_mut(line) {
            stock.count -= 1;
            stock.moves(1.0, rules);
        }
        Ok(Receipt {
            item,
            paid_cents: price_cents,
        })
    }

    /// Has the shop feel what is short in all of them. `seed` is its number: some have none
    /// left when others still do.
    pub fn feel(
        &mut self,
        shortages: &[Shortage],
        seed: u64,
        supply: &SupplyRules,
        rules: &EconomyRules,
    ) {
        // What people no longer want does not come from anywhere.
        if self.kind == ShopKind::YardSale {
            return;
        }
        let full = rules.stock_count.max(0.0);
        for (line, stock) in self.stock.iter_mut().enumerate() {
            let here = shortages
                .iter()
                .find(|it| it.good.items().contains(&stock.item.as_str()));
            let short = here.map_or(0.0, |it| it.short.clamp(0.0, 1.0));
            if short == stock.short {
                continue;
            }
            stock.short = short;
            stock.dearer = supply.dearer(short);
            stock.at_most = (short > 0.0).then(|| {
                let luck = SeededRng::new(seed)
                    .fork(line as u64 ^ 0x7368_6f72)
                    .next_f64();
                if luck < supply.sold_out_share * short {
                    0
                } else {
                    (full * (1.0 - supply.fewer_most * short)).ceil().max(1.0) as u32
                }
            });
            if let Some(most) = stock.at_most {
                stock.count = stock.count.min(most);
            }
            stock.moves(0.0, rules);
        }
    }

    /// Has the shop hear that so many packs of an item were bought in a shop near by: it gets
    /// a little dearer here too.
    pub fn hears_of(&mut self, item: &str, packs: f64, rules: &EconomyRules) {
        if let Some(stock) = self.stock.iter_mut().find(|stock| stock.item == item) {
            stock.moves(packs, rules);
        }
    }

    /// Lets `dt` seconds pass: prices go back towards what they were, and
    /// shelves fill up again.
    pub fn pass(&mut self, dt: f64, supply: &SupplyRules, rules: &EconomyRules) {
        let minutes = (dt / 60.0).max(0.0);
        let settles = rules.price_settles_minutes.max(0.0);
        let left = if settles > 0.0 {
            0.5_f64.powf(minutes / settles)
        } else {
            0.0
        };
        let full = rules.stock_count.max(0.0) as u32;
        for stock in &mut self.stock {
            if stock.wanted != 0.0 {
                stock.moves(stock.wanted * (left - 1.0), rules);
            }
            // What is sold at a yard sale is gone.
            let refills = self.kind != ShopKind::YardSale && rules.restock_minutes > 0.0;
            let full = stock.at_most.unwrap_or(full).min(full);
            if stock.count >= full || !refills {
                stock.on_its_way = 0.0;
                continue;
            }
            let slower = 1.0 + (supply.slower_most - 1.0).max(0.0) * stock.short;
            stock.on_its_way += minutes / (rules.restock_minutes * slower);
            let packs = stock.on_its_way.floor();
            stock.on_its_way -= packs;
            stock.count = stock.count.saturating_add(packs as u32).min(full);
        }
    }

    /// What the shop would pay for one of an item, in cents, if it deals in
    /// it: the buy-back share of its own price.
    pub fn offers_for(&self, item: &str, rules: &EconomyRules) -> Option<i64> {
        let stock = self.stock.iter().find(|stock| stock.item == item)?;
        let one_cents = stock.price_cents as f64 / f64::from(stock.pack.max(1));
        Some((one_cents * rules.buy_back.clamp(0.0, 1.0)).floor() as i64)
    }

    /// Buys one of an item from `customer`, if the shop deals in it, for
    /// what it offers for it. Only a whole pack goes back on the shelf. The
    /// price of the item comes down.
    pub fn buy_from(
        &mut self,
        item: &str,
        customer: &mut Inventory,
        rules: &EconomyRules,
    ) -> Result<Receipt, TradeError> {
        let paid = self
            .offers_for(item, rules)
            .ok_or_else(|| TradeError::NotWanted(item.to_owned()))?;
        customer.remove(item, 1)?;
        customer.money_cents += paid;
        if let Some(stock) = self.stock.iter_mut().find(|stock| stock.item == item) {
            stock.moves(-1.0 / f64::from(stock.pack.max(1)), rules);
            if stock.pack == 1 {
                stock.count = stock.count.saturating_add(1);
            }
        }
        Ok(Receipt {
            item: item.to_owned(),
            paid_cents: -paid,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn map_categories_become_shop_kinds() {
        for (category, kind) in [
            ("coffee_shop", Some(ShopKind::Cafe)),
            ("surf_shop", Some(ShopKind::Sport)),
            ("mexican_restaurant", Some(ShopKind::Food)),
            ("gas_station", Some(ShopKind::Fuel)),
            ("convenience_store", Some(ShopKind::Grocery)),
            ("clothing_store", Some(ShopKind::Clothing)),
            ("hardware_store", Some(ShopKind::Hardware)),
            ("gift_shop", Some(ShopKind::General)),
            ("cocktail_bar", Some(ShopKind::Bar)),
            ("sports_bar", Some(ShopKind::Bar)),
            ("dive_bar", Some(ShopKind::Bar)),
            ("irish_pub", Some(ShopKind::Bar)),
            ("dance_club", Some(ShopKind::Bar)),
            ("smoothie_juice_bar", Some(ShopKind::Cafe)),
            ("bar_and_grill_restaurant", Some(ShopKind::Food)),
            ("liquor_store", Some(ShopKind::Grocery)),
            ("dive_shop", Some(ShopKind::Sport)),
            ("blow_dry_bar", None),
            ("barber", None),
            ("airport_lounge", None),
            ("elementary_school", None),
            ("law_firm", None),
        ] {
            assert_eq!(ShopKind::from_category(category), kind, "{category}");
        }
        for kind in ShopKind::ALL {
            assert_eq!(ShopKind::from_index(kind.index()), Some(kind));
        }
        assert_eq!(ShopKind::from_index(200), None);
    }

    #[test]
    fn a_bar_is_open_past_midnight_and_shut_by_day() {
        let open = |hour: f64| ShopKind::Bar.is_open(hour);
        assert!(open(17.0) && open(23.9) && open(0.0) && open(1.9));
        assert!(!open(2.0) && !open(12.0) && !open(16.9));
        assert!(ShopKind::Cafe.is_open(6.0) && !ShopKind::Cafe.is_open(18.0));
        assert!(ShopKind::Fuel.is_open(0.0) && ShopKind::Fuel.is_open(23.9));
    }

    #[test]
    fn the_same_seed_gives_the_same_shop_and_seeds_differ() {
        let catalogue = Catalogue::built_in();
        let rules = EconomyRules::default();
        let a = Shop::stocked(ShopKind::Sport, 7, &catalogue, &rules);
        assert_eq!(a, Shop::stocked(ShopKind::Sport, 7, &catalogue, &rules));
        let names: std::collections::BTreeSet<String> = (0..40)
            .map(|seed| shop_name(ShopKind::Cafe, seed))
            .collect();
        assert!(names.len() > 25, "only {} names in 40", names.len());
        assert!(a.stock.iter().any(|stock| stock.item == "wingsuit"));
        assert!(a.stock.iter().all(|stock| stock.item != "coffee"));
        // Prices stay within the spread of the usual price.
        for stock in &a.stock {
            let usual =
                catalogue.get(&stock.item).unwrap().price_cents as f64 * f64::from(stock.pack);
            let ratio = stock.price_cents as f64 / usual;
            assert!((0.89..1.11).contains(&ratio), "{stock:?}");
        }
    }

    #[test]
    fn a_yard_sale_has_one_each_of_a_few_things_for_little_and_no_more_come() {
        let (catalogue, rules) = (Catalogue::built_in(), EconomyRules::default());
        let mut names = std::collections::BTreeSet::new();
        for seed in 0..60 {
            let mut sale = Shop::yard_sale(seed, &catalogue, &rules);
            assert_eq!(sale, Shop::yard_sale(seed, &catalogue, &rules));
            let (least, most) = YARD_SALE_THINGS;
            assert!((least..=most).contains(&sale.stock.len()), "{sale:?}");
            for stock in &sale.stock {
                let new_cents = catalogue.get(&stock.item).unwrap().price_cents;
                assert!(stock.count == 1 && stock.price_cents % 100 == 0);
                assert!(
                    stock.price_cents <= (new_cents / 2 + 50).max(100),
                    "{stock:?}"
                );
                names.insert(stock.item.clone());
            }
            let mut bag = Inventory::new(1_000_000, 200.0);
            sale.sell_to(0, &mut bag, &catalogue, &rules).unwrap();
            sale.pass(100_000.0, &SupplyRules::default(), &rules);
            assert_eq!(sale.stock[0].count, 0, "another one has come");
        }
        assert!(names.len() > 12, "{names:?}");
    }

    #[test]
    fn buying_moves_money_and_goods_and_fails_whole() {
        let catalogue = Catalogue::built_in();
        let rules = EconomyRules {
            price_spread: 0.0,
            stock_count: 1.0,
            ..EconomyRules::default()
        };
        let mut shop = Shop::stocked(ShopKind::Cafe, 3, &catalogue, &rules);
        let coffee = shop.stock.iter().position(|s| s.item == "coffee").unwrap();
        let mut bag = Inventory::new(1_000, 60.0);
        let receipt = shop.sell_to(coffee, &mut bag, &catalogue, &rules).unwrap();
        assert_eq!(receipt.paid_cents, 450);
        assert_eq!((bag.money_cents, bag.count("coffee")), (550, 1));
        assert_eq!(
            shop.sell_to(coffee, &mut bag, &catalogue, &rules),
            Err(TradeError::SoldOut("coffee".to_owned()))
        );
        assert_eq!(
            shop.sell_to(99, &mut bag, &catalogue, &rules),
            Err(TradeError::NoSuchLine(99))
        );
        // Too poor: nothing changes.
        let mut poor = Inventory::new(100, 60.0);
        let water = shop.stock.iter().position(|s| s.item == "water").unwrap();
        let before = (shop.clone(), poor.clone());
        assert!(matches!(
            shop.sell_to(water, &mut poor, &catalogue, &rules),
            Err(TradeError::Inventory(InventoryError::CannotAfford { .. }))
        ));
        assert_eq!((shop.clone(), poor.clone()), before);
        // Too heavy: nothing changes either.
        let mut full = Inventory::new(10_000, 0.1);
        assert!(matches!(
            shop.sell_to(water, &mut full, &catalogue, &rules),
            Err(TradeError::Inventory(InventoryError::TooHeavy { .. }))
        ));
        assert_eq!(full.money_cents, 10_000);
    }

    #[test]
    fn small_things_are_sold_by_the_pack_and_bought_back_one_by_one() {
        let catalogue = Catalogue::built_in();
        let rules = EconomyRules {
            price_spread: 0.0,
            ..EconomyRules::default()
        };
        let mut shop = Shop::stocked(ShopKind::Sport, 3, &catalogue, &rules);
        let line = shop
            .stock
            .iter()
            .position(|stock| stock.item == "rubber-balls")
            .unwrap();
        let mut bag = Inventory::new(1_000, 60.0);
        assert_eq!(
            shop.sell_to(line, &mut bag, &catalogue, &rules)
                .unwrap()
                .paid_cents,
            500
        );
        assert_eq!((bag.money_cents, bag.count("rubber-balls")), (500, 20));
        let packs = shop.stock[line].count;
        shop.buy_from("rubber-balls", &mut bag, &rules).unwrap();
        assert_eq!((bag.money_cents, bag.count("rubber-balls")), (510, 19));
        assert_eq!(shop.stock[line].count, packs);
        assert_eq!(shop.offers_for("coffee", &rules), None);
    }

    #[test]
    fn a_shop_buys_back_what_it_deals_in_for_less() {
        let catalogue = Catalogue::built_in();
        let rules = EconomyRules {
            price_spread: 0.0,
            ..EconomyRules::default()
        };
        let mut shop = Shop::stocked(ShopKind::Cafe, 3, &catalogue, &rules);
        let mut bag = Inventory::new(0, 60.0);
        bag.add("coffee", 1, &catalogue).unwrap();
        bag.add("rope", 1, &catalogue).unwrap();
        let receipt = shop.buy_from("coffee", &mut bag, &rules).unwrap();
        assert_eq!(receipt.paid_cents, -180);
        assert_eq!((bag.money_cents, bag.count("coffee")), (180, 0));
        assert_eq!(
            shop.buy_from("rope", &mut bag, &rules),
            Err(TradeError::NotWanted("rope".to_owned()))
        );
        assert!(shop.buy_from("coffee", &mut bag, &rules).is_err());
    }

    #[test]
    fn prices_rise_as_things_sell_and_settle_again() {
        let catalogue = Catalogue::built_in();
        let rules = EconomyRules::default();
        let mut shop = Shop::stocked(ShopKind::Cafe, 3, &catalogue, &rules);
        let coffee = shop.stock.iter().position(|s| s.item == "coffee").unwrap();
        let usual = shop.stock[coffee].usual_cents;
        let mut bag = Inventory::new(100_000, 60.0);
        for sold in 1..=12_u32 {
            let asked = shop.stock[coffee].price_cents;
            let receipt = shop.sell_to(coffee, &mut bag, &catalogue, &rules).unwrap();
            assert_eq!(receipt.paid_cents, asked);
            assert_eq!(shop.stock[coffee].count, 12 - sold);
            assert!(shop.stock[coffee].price_cents >= asked);
        }
        // As dear as it gets, and no other price has moved.
        let dear = shop.stock[coffee].price_cents;
        assert!((dear as f64 / usual as f64 - 1.5).abs() < 0.01, "{dear}");
        for (line, stock) in shop.stock.iter().enumerate() {
            assert!(line == coffee || stock.price_cents == stock.usual_cents);
        }
        // Nobody gets rich by buying and selling back.
        let mut trade = bag.clone();
        while shop.buy_from("coffee", &mut trade, &rules).is_ok() {}
        assert!(trade.money_cents < 100_000);
        assert!(shop.stock[coffee].price_cents < dear);
        // Half way back after the time the rules say, and all of it later.
        let mut shop = Shop::stocked(ShopKind::Cafe, 3, &catalogue, &rules);
        for _ in 0..4 {
            shop.sell_to(
                coffee,
                &mut Inventory::new(100_000, 60.0),
                &catalogue,
                &rules,
            )
            .unwrap();
        }
        for _ in 0..600 {
            shop.pass(1.0, &SupplyRules::default(), &rules);
        }
        assert!((shop.stock[coffee].wanted - 2.0).abs() < 1e-6);
        assert_eq!(shop.stock[coffee].count, 11);
        shop.pass(36_000.0, &SupplyRules::default(), &rules);
        assert_eq!(shop.stock[coffee].price_cents, usual);
        assert_eq!(shop.stock[coffee].count, 12);
    }

    #[test]
    fn prices_stand_still_when_the_rules_say_so() {
        let catalogue = Catalogue::built_in();
        let rules = EconomyRules {
            price_moves: 0.0,
            restock_minutes: 0.0,
            ..EconomyRules::default()
        };
        let mut shop = Shop::stocked(ShopKind::Cafe, 3, &catalogue, &rules);
        let mut bag = Inventory::new(100_000, 60.0);
        shop.sell_to(0, &mut bag, &catalogue, &rules).unwrap();
        shop.pass(36_000.0, &SupplyRules::default(), &rules);
        assert_eq!(shop.stock[0].price_cents, shop.stock[0].usual_cents);
        assert_eq!(shop.stock[0].count, 11);
    }

    #[test]
    fn shops_keep_hours_unless_the_rules_say_not() {
        let catalogue = Catalogue::built_in();
        let rules = EconomyRules::default();
        let cafe = Shop::stocked(ShopKind::Cafe, 1, &catalogue, &rules);
        assert!(cafe.is_open(9.0, &rules));
        assert!(!cafe.is_open(21.0, &rules));
        let always = EconomyRules {
            keep_hours: 0.0,
            ..rules
        };
        assert!(cafe.is_open(21.0, &always));
        assert!(ShopKind::Fuel.is_open(3.0));
    }

    #[test]
    fn a_day_has_its_offer_and_regulars_pay_less_but_nobody_gains_by_selling_back() {
        let (catalogue, rules) = (Catalogue::built_in(), EconomyRules::default());
        let mut shop = Shop::stocked(ShopKind::Grocery, 5, &catalogue, &rules);
        let offers: std::collections::BTreeSet<Option<usize>> = (0..30)
            .map(|day| {
                shop.put_up_offer(5, day, &rules);
                shop.offer
            })
            .collect();
        assert!(offers.len() > 2 && !offers.contains(&None), "{offers:?}");
        let line = shop.offer.unwrap();
        let usual = shop.stock[line].price_cents;
        let asks = |of| shop.asks_cents(line, of, &rules).unwrap();
        assert!(asks(Customer::Anybody) < usual * 3 / 4);
        assert_eq!(asks(Customer::Regular), asks(Customer::Anybody));
        assert!(asks(Customer::Owner(0.6)) < asks(Customer::Regular));
        let other = (line + 1) % shop.stock.len();
        let full = shop.stock[other].price_cents;
        assert_eq!(
            shop.asks_cents(other, Customer::Anybody, &rules),
            Some(full)
        );
        assert!(shop.asks_cents(other, Customer::Regular, &rules) < Some(full));
        // Not even an owner who pays nothing.
        for line in 0..shop.stock.len() {
            let item = shop.stock[line].item.clone();
            let pack = i64::from(shop.stock[line].pack);
            let back = shop.offers_for(&item, &rules).unwrap() * pack;
            assert!(shop.asks_cents(line, Customer::Owner(0.0), &rules).unwrap() >= back);
        }
        let mut bag = Inventory::new(100_000, 60.0);
        let paid = shop.sell_as_to((line, Customer::Anybody), &mut bag, &catalogue, &rules);
        assert_eq!(paid.unwrap().paid_cents, 100_000 - bag.money_cents);
        let mut sale = Shop::yard_sale(3, &catalogue, &rules);
        sale.put_up_offer(3, 1, &rules);
        assert_eq!(sale.offer, None);
    }

    #[test]
    fn what_is_short_is_dearer_and_rarer_until_it_comes_again() {
        let catalogue = Catalogue::built_in();
        let (rules, supply) = (EconomyRules::default(), SupplyRules::default());
        let short = |short| {
            [Shortage {
                good: crate::Good::Coffee,
                cause: crate::Cause::Harbour,
                short,
            }]
        };
        let line = |shop: &Shop| shop.stock.iter().position(|s| s.item == "coffee").unwrap();
        let mut sold_out = 0;
        for seed in 0..200 {
            let mut shop = Shop::stocked(ShopKind::Cafe, seed, &catalogue, &rules);
            let at = line(&shop);
            let before = shop.clone();
            shop.feel(&short(1.0), seed, &supply, &rules);
            let ratio = shop.stock[at].price_cents as f64 / before.stock[at].price_cents as f64;
            assert!((ratio - 1.6).abs() < 0.01, "{ratio}");
            for (other, was) in shop.stock.iter().zip(&before.stock) {
                assert!(other.item == "coffee" || other == was);
            }
            let left = shop.stock[at].count;
            assert!(left <= 3, "{left}");
            sold_out += u32::from(left == 0);
            // It takes longer to come, and never fills the shelf.
            shop.stock[at].count = 0;
            shop.pass(rules.restock_minutes * 60.0 * 2.0, &supply, &rules);
            assert_eq!(shop.stock[at].count, 0);
            shop.pass(36_000.0, &supply, &rules);
            assert_eq!(shop.stock[at].count, left);
            // It is over.
            shop.feel(&[], seed, &supply, &rules);
            assert_eq!(shop.stock[at].price_cents, before.stock[at].price_cents);
            shop.pass(36_000.0, &supply, &rules);
            assert_eq!(shop.stock[at].count, 12);
        }
        assert!((45..95).contains(&sold_out), "{sold_out} of 200 have none");
    }

    #[test]
    fn a_shop_that_closes_sells_everything_for_less_but_not_for_less_than_it_pays() {
        let (catalogue, rules) = (Catalogue::built_in(), EconomyRules::default());
        let mut shop = Shop::stocked(ShopKind::Sport, 4, &catalogue, &rules);
        for (off, asks) in [(0.0, 1.0), (0.5, 0.5), (0.9, 0.4)] {
            shop.all_off = off;
            for (line, stock) in shop.stock.iter().enumerate() {
                let asked = shop.asks_cents(line, Customer::Anybody, &rules).unwrap();
                let share = asked as f64 / stock.price_cents as f64;
                assert!((share - asks).abs() < 0.01, "{share} at {off} off");
            }
        }
    }

    #[test]
    fn what_is_bought_up_in_one_shop_gets_dearer_in_the_next() {
        let (catalogue, rules) = (Catalogue::built_in(), EconomyRules::default());
        let mut shop = Shop::stocked(ShopKind::Cafe, 4, &catalogue, &rules);
        let before = shop.clone();
        shop.hears_of("coffee", 3.0, &rules);
        shop.hears_of("wingsuit", 3.0, &rules);
        let dearer = |(now, was): (&Stock, &Stock)| now.price_cents > was.price_cents;
        let changed = shop
            .stock
            .iter()
            .zip(&before.stock)
            .filter(|it| dearer(*it));
        assert_eq!(changed.count(), 1);
    }
}
