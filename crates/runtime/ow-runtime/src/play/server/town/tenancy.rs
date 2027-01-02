//! How the town changes from one day to the next: shops that close down for good and others
//! that open in their place, houses that are taken down and built anew, and what runs short in
//! the shops.
//!
//! What the map has for a shop is changed the way a place that somebody built changes it: the
//! tiles are read again without the old shop and with the new one ([`ow_built::Lets`]). Every
//! player is told the day and the rules, and draws the same.

use super::{ShopUnit, Town, apart, door_of};
use crate::ServerContext;
use crate::play::server::PlayServer;
use ow_agents::month_and_day;
use ow_built::{GeoPoint, Held, HouseStage, Lets, Rebuilding, Stage, Terms};
use ow_economy::{
    EconomyRules, Good, Lately, RebuildRules, ShopKind, Shortage, SupplyRules, TenancyRules,
    shop_name,
};
use ow_geo::Geodetic;
use ow_port_net::{Delivery, PeerId};
use ow_port_telemetry::Severity;
use ow_session::{KeptHome, KeptShop, ShopLets};
use ow_sound::NoiseKind;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

/// Two shops of one name with doors nearer each other than this are the same one, in metres:
/// a door may have moved a little when the map was made anew.
pub(super) const SAME_SHOP_M: f64 = 30.0;
/// How far the front door of a house somebody owns may be from its walls, in metres: its step
/// is before it.
const DOOR_BY_WALL_M: f64 = 3.0;
const HOURS_A_DAY: f64 = 24.0;
const SECONDS_A_DAY: f64 = 86_400.0;
/// How many days back the weather still has things run short.
const WEATHER_LASTS_DAYS: i64 = 2;
/// How short something is when people notice and the phone tells of it, from 0 to 1.
pub(super) const NOTICED_FROM: f64 = 0.2;
/// How long a message about it is shown, in seconds.
const NEWS_FOR_S: f64 = 8.0;

/// What a keeper says whose shop closes for good, has only just opened, or has its sales.
const CLOSING_DOWN: &str = "We are closing down for good. Everything has to go!";
const JUST_OPENED: &str = "We have only just opened. Have a look round!";
const SALES: &str = "The sales are on. Have a look!";
/// The same of a bar.
const HAPPY_HOUR: &str = "It is happy hour. Have a look!";

/// What there is of shops and houses that change and of things that run short, for checks and
/// tools.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TurnoverWatch {
    /// How many houses near the players are being taken down or built.
    pub house_sites: usize,
    /// How many houses near the players could be rebuilt, and how many others stand there than
    /// on the map, or are being built.
    pub houses: (usize, usize),
    /// How many houses stay as they are because players own them.
    pub homes_held: usize,
    /// How many shops near the players sell off what they have, and how many are new.
    pub closing: usize,
    /// How many have only just opened.
    pub opened: usize,
    /// How many shops near the players stand empty or are being fitted out.
    pub empty: usize,
    /// How many shops near the players others have than the map says.
    pub others: usize,
    /// How many shops stay as they are because players own them.
    pub held: usize,
    /// How many times it was made known who has the shops.
    pub told: u64,
    /// What is short, and how short, from 0 to 1.
    pub short: Vec<(Good, f64)>,
    /// How many times the phones told of something in the town.
    pub news: u64,
}

/// What a shop that players own is known by: its name and the bits of its latitude and
/// longitude.
type KeptAs = (String, u64, u64);

fn kept_as(kept: &KeptShop) -> KeptAs {
    let (north, east) = (kept.latitude_rad.to_bits(), kept.longitude_rad.to_bits());
    (kept.name.clone(), north, east)
}

/// What a house that a player owns is known by: the bits of the latitude and the longitude of
/// its door.
type HomeAs = (u64, u64);

fn home_as(home: &KeptHome) -> HomeAs {
    (home.latitude_rad.to_bits(), home.longitude_rad.to_bits())
}

/// How the shops and the houses change, and what is short in the shops.
#[derive(Default)]
pub(super) struct Turnover {
    pub(super) rules: TenancyRules,
    pub(super) rebuild: RebuildRules,
    pub(super) supply: SupplyRules,
    /// Who has the shops today; `None` where they all stay as they are.
    lets: Option<Arc<Lets>>,
    /// The day the shops are as they are on, counted from 1 January 1970.
    day: Option<i64>,
    /// The shops that players own, and what keeps them as they are.
    held: BTreeMap<KeptAs, Held>,
    /// The houses that players own, each by its number and how many stood there before it.
    homes: BTreeMap<HomeAs, (u64, i64)>,
    /// The players who know who has the shops.
    told: BTreeSet<PeerId>,
    /// What is short in all shops, and the day that was looked at.
    pub(super) shortages: Vec<Shortage>,
    supply_day: Option<i64>,
    /// Whether the shops have their sales.
    has_sales: bool,
    /// When the ground shook last, by the world's clock in seconds.
    quake_at_s: Option<f64>,
    /// What the phones tell of, and how much of it each player has been told.
    news: Vec<String>,
    heard: BTreeMap<PeerId, usize>,
    watch: TurnoverWatch,
}

impl Turnover {
    pub(super) fn new(rules: TenancyRules, rebuild: RebuildRules, supply: SupplyRules) -> Self {
        Self {
            rules,
            rebuild,
            supply,
            ..Self::default()
        }
    }

    /// Who has the shops on a day.
    fn lets_on(&self, day: i64) -> Option<Lets> {
        let rules = &self.rules;
        let has_tenancy = rules.enabled >= 0.5;
        let houses = self.rebuilding();
        if !has_tenancy && houses.is_none() {
            return None;
        }
        let (trades_days, empty_days) = rules.days();
        let everywhere = rules.everywhere.round().clamp(0.0, 255.0) as usize;
        Some(Lets {
            day,
            terms: Terms {
                trades_days,
                empty_days,
                closing_days: rules.closing_days.max(0.0),
                fitting_days: rules.fitting_days.max(0.0),
                opening_days: rules.opening_days.max(0.0),
            },
            // Without any that may follow, every shop stays.
            follow: if has_tenancy {
                TenancyRules::follow()
            } else {
                Vec::new()
            },
            held: self.held.values().copied().collect(),
            everywhere: (everywhere > 0)
                .then(|| Stage::ALL.get(everywhere).copied())
                .flatten(),
            houses,
        })
    }

    /// How houses are rebuilt, if they are.
    fn rebuilding(&self) -> Option<Rebuilding> {
        let rules = &self.rebuild;
        let (stands_days, takes_days) = rules.days();
        let everywhere = rules.everywhere.round().clamp(0.0, 255.0) as usize;
        (rules.enabled >= 0.5).then(|| Rebuilding {
            stands_days,
            takes_days,
            kept: self.homes.values().copied().collect(),
            everywhere: (everywhere > 0)
                .then(|| HouseStage::ALL.get(everywhere).copied())
                .flatten(),
        })
    }

    /// How much less a shop asks for everything, as a share of its prices.
    fn all_off(&self, unit: &ShopUnit) -> f64 {
        let off = match unit.stage {
            Stage::ClosingDown => self.rules.closing_share,
            Stage::JustOpened => self.rules.opening_share,
            _ if self.has_sales && unit.is_indoors() && unit.shop.kind != ShopKind::Fuel => {
                self.supply.sales_share
            }
            _ => 0.0,
        };
        off.clamp(0.0, 1.0)
    }

    /// How many times its usual price fuel costs now.
    pub(super) fn fuel_dearer(&self) -> f64 {
        let fuel = self.shortages.iter().find(|it| it.good == Good::Fuel);
        fuel.map_or(1.0, |it| self.supply.dearer(it.short))
    }

    /// Has the phones tell of something.
    pub(super) fn tell(&mut self, words: String) {
        self.news.push(words);
    }
}

impl Town {
    /// Has the shops go on for `passed_s` seconds on a day: what is short, what costs less and
    /// what comes in again.
    pub(super) fn keep_shops(&mut self, passed_s: f64, day: i64) {
        let economy: EconomyRules = self.economy;
        for unit in &mut self.shops {
            let seed = u64::from(unit.seed);
            if unit.is_indoors() {
                unit.shop.put_up_offer(seed, day, &economy);
            }
            unit.shop.all_off = self.turnover.all_off(unit);
            let supply = &self.turnover.supply;
            let short = &self.turnover.shortages;
            unit.shop.feel(short, seed, supply, &economy);
            unit.shop.pass(passed_s, supply, &economy);
        }
    }

    /// Has the shops near one hear what was bought there.
    pub(super) fn spread_word(&mut self, shop: usize, item: &str) {
        let supply = self.turnover.supply;
        let Some(from) = self.shops.get(shop).map(|unit| unit.door) else {
            return;
        };
        if supply.enabled < 0.5 || supply.spreads <= 0.0 {
            return;
        }
        for (index, unit) in self.shops.iter_mut().enumerate() {
            let is_near =
                index != shop && unit.is_set_up() && apart(from, unit.door).0 <= supply.spreads_m;
            if is_near {
                unit.shop.hears_of(item, supply.spreads, &self.economy);
            }
        }
    }

    /// What a keeper greets a customer with, if there is something they should know.
    pub(super) fn notice_of(&self, shop: usize) -> Option<&'static str> {
        let unit = self.shops.get(shop)?;
        match unit.stage {
            Stage::ClosingDown => {
                return Some(CLOSING_DOWN);
            }
            Stage::JustOpened => return Some(JUST_OPENED),
            _ => {}
        }
        let sells = |good: Good| {
            let has = |item: &str| unit.shop.stock.iter().any(|stock| stock.item == item);
            good.items().iter().any(|item| has(item))
        };
        let mut shortages = self.turnover.shortages.iter();
        let short = shortages.find(|it| it.short >= NOTICED_FROM && sells(it.good));
        short.map(Shortage::words).or_else(|| {
            let words = match unit.shop.kind {
                ShopKind::Bar => HAPPY_HOUR,
                _ => SALES,
            };
            (unit.shop.all_off > 0.0).then_some(words)
        })
    }

    /// What people have to say about shops and what is in them, the most noticeable first:
    /// what is short, and which shop near a place is new or closes down.
    pub(super) fn shop_talk(&self, from: Geodetic, within_m: f64) -> Option<String> {
        let mut shortages = self.turnover.shortages.iter();
        if let Some(short) = shortages.find(|it| it.short >= NOTICED_FROM) {
            return Some(short.words().to_owned());
        }
        let near = self.shops.iter().filter(|unit| unit.is_set_up());
        let told = near.filter_map(|unit| {
            let words = match unit.stage {
                Stage::JustOpened => format!("There is a new shop: {}.", unit.shop.name),
                Stage::ClosingDown => format!("{} is closing down.", unit.shop.name),
                _ => return None,
            };
            let away_m = apart(from, unit.door).0;
            (away_m <= within_m).then_some((away_m, words))
        });
        let nearest = told.min_by(|a, b| a.0.total_cmp(&b.0));
        nearest
            .map(|(_, words)| words)
            .or_else(|| self.site_talk(from, within_m).map(str::to_owned))
    }
}

impl PlayServer {
    /// Who has the shops today, for whoever reads the tiles.
    pub(in crate::play::server) fn shop_lets(&self) -> Option<Arc<Lets>> {
        self.town.turnover.lets.clone()
    }

    /// Notes that the ground shook at a second of play.
    pub(in crate::play::server) fn note_quake(&mut self, seconds: f64) {
        self.town.turnover.quake_at_s = Some(self.world_time(seconds).unix_seconds);
        self.town.turnover.supply_day = None;
    }

    /// Has the shops that players own stay as they are, as long as they own them. Returns
    /// whether it was not known of one before.
    fn hold_owned(&mut self) -> bool {
        let Some(lets) = self.town.turnover.lets.clone() else {
            return false;
        };
        let owned = (self.players.values())
            .flat_map(|player| &player.work.shops)
            .chain(self.parked.values().flat_map(|parked| &parked.work.shops));
        let held = &self.town.turnover.held;
        let new: Vec<&KeptShop> = owned
            .filter(|kept| !held.contains_key(&kept_as(kept)))
            .collect();
        if new.is_empty() {
            return false;
        }
        let mut found = Vec::new();
        for tile in self.ground.built_tiles() {
            for kept in &new {
                let door = Geodetic::new(kept.latitude_rad, kept.longitude_rad, kept.height_m);
                let is_it = |(kind, seed): (u8, u32)| {
                    kind == kept.kind
                        && ShopKind::from_index(kind)
                            .is_some_and(|kind| shop_name(kind, u64::from(seed)) == kept.name)
                };
                let there = tile.places.iter().find_map(|place| {
                    let at = door_of(tile, place)?.point;
                    let at = Geodetic::from_degrees(at.latitude_deg, at.longitude_deg, 0.0);
                    if apart(door, at).0 > SAME_SHOP_M {
                        return None;
                    }
                    let (kind, seed) = place.of_map();
                    let turn = lets.turn_of((kind, seed), &is_it)?;
                    Some(Held { seed, turn })
                });
                found.extend(there.map(|held| (kept_as(kept), held)));
            }
        }
        let is_new = !found.is_empty();
        self.town.turnover.held.extend(found);
        is_new
    }

    /// The same for the houses that players own.
    fn hold_homes(&mut self) -> bool {
        let held = &self.town.turnover.homes;
        let owned = (self.players.values())
            .flat_map(|player| &player.homes)
            .chain(self.parked.values().flat_map(|parked| &parked.homes));
        let new: Vec<&KeptHome> = owned
            .filter(|home| !held.contains_key(&home_as(home)))
            .collect();
        let mut found = Vec::new();
        for home in new {
            let (north, east) = (home.latitude_rad, home.longitude_rad);
            let door = GeoPoint::new(east.to_degrees(), north.to_degrees());
            // A house may stand in the tile beside that of its door.
            let mut near = self.ground.built_tiles().filter(|tile| {
                let bounds = tile.id.bounds();
                bounds
                    .expanded(bounds.width_rad() * 0.1)
                    .contains(north, east)
            });
            let house = near.find_map(|tile| tile.house_by(door, DOOR_BY_WALL_M));
            found.extend(house.map(|house| (home_as(home), house)));
        }
        let is_new = !found.is_empty();
        self.town.turnover.homes.extend(found);
        is_new
    }

    /// Forgets the shops and houses that nobody owns any more. That is done at night only, so that a shop
    /// does not turn into another while its owner stands in it.
    fn let_go_of_sold(&mut self) {
        let owned: BTreeSet<KeptAs> = (self.players.values())
            .flat_map(|player| &player.work.shops)
            .chain(self.parked.values().flat_map(|parked| &parked.work.shops))
            .map(kept_as)
            .collect();
        let held = &mut self.town.turnover.held;
        held.retain(|kept, _| owned.contains(kept));
        let owned: BTreeSet<HomeAs> = (self.players.values())
            .flat_map(|player| &player.homes)
            .chain(self.parked.values().flat_map(|parked| &parked.homes))
            .map(home_as)
            .collect();
        let homes = &mut self.town.turnover.homes;
        homes.retain(|home, _| owned.contains(home));
    }

    /// Has the shops be those of today, and has every player know.
    pub(in crate::play::server) fn step_turnover(
        &mut self,
        has_time_to_look: bool,
        context: &mut ServerContext<'_>,
    ) {
        let seconds = context.clock.simulated_seconds();
        let turns_at = self.town.turnover.rules.turns_at_hour;
        let day = ((self.local_hours(seconds) - turns_at) / HOURS_A_DAY).floor() as i64;
        let is_new_day = self.town.turnover.day != Some(day);
        if is_new_day {
            self.let_go_of_sold();
        }
        let is_held = has_time_to_look && (self.hold_owned() | self.hold_homes());
        if is_new_day || is_held {
            self.town.turnover.day = Some(day);
            let lets = self.town.turnover.lets_on(day).map(Arc::new);
            if lets != self.town.turnover.lets {
                self.town.turnover.lets = lets;
                self.town.turnover.told.clear();
                self.change_map();
            }
        }
        let here = &self.players;
        let turnover = &mut self.town.turnover;
        turnover.told.retain(|peer| here.contains_key(peer));
        turnover.heard.retain(|peer, _| here.contains_key(peer));
        let new: Vec<PeerId> = (here.keys())
            .filter(|peer| !turnover.told.contains(peer))
            .copied()
            .collect();
        // A recording that is played back has nobody to tell.
        if !new.is_empty() && self.playback.is_none() {
            let lets = ShopLets {
                lets: turnover.lets.as_deref().cloned(),
            }
            .encode();
            for peer in new {
                let ports = &mut *context.ports;
                let sent = ports
                    .net
                    .send(peer, Delivery::ReliableOrdered, lets.clone());
                match sent {
                    Ok(()) => {
                        turnover.told.insert(peer);
                        turnover.watch.told += 1;
                    }
                    Err(error) => ports.telemetry.log(
                        Severity::Warning,
                        "play",
                        &format!("who has the shops not sent to peer {}: {error}", peer.0),
                    ),
                }
            }
        }
        if has_time_to_look {
            self.look_at_supply(seconds, context);
            self.tell_town_news(seconds);
            self.note_turnover(context);
        }
    }

    /// Looks at what is short today, once a day and after each earthquake.
    fn look_at_supply(&mut self, seconds: f64, context: &mut ServerContext<'_>) {
        let day = (self.local_hours(seconds) / HOURS_A_DAY).floor() as i64;
        if self.town.turnover.supply_day == Some(day) {
            return;
        }
        let now_s = self.world_time(seconds).unix_seconds;
        let days = (day - WEATHER_LASTS_DAYS..=day).map(|day| self.weather_model.day(day, true));
        let (rain_mm, hottest_c) = days.fold((0.0_f64, f64::NEG_INFINITY), |(rain, heat), day| {
            (rain.max(day.rain_mm), heat.max(day.high_c))
        });
        let date = month_and_day(day);
        let turnover = &mut self.town.turnover;
        let quake_days_ago = turnover.quake_at_s.map(|at| (now_s - at) / SECONDS_A_DAY);
        let supply = turnover.supply;
        let shortages = supply.shortages(&Lately {
            day,
            date,
            rain_mm,
            hottest_c,
            quake_days_ago,
        });
        let begins = (self.town.festival)
            .on(day)
            .filter(|festival| self.town.festival.on(day - 1) != Some(*festival));
        // Where every day is one it never ends.
        let ends = (self.town.festival)
            .closes_on(day)
            .filter(|festival| self.town.festival.on(day + 1) != Some(*festival));
        let turnover = &mut self.town.turnover;
        let is_first = turnover.supply_day.is_none() && turnover.quake_at_s.is_none();
        let was_short = |good: Good| {
            let mut before = turnover.shortages.iter();
            before.any(|it| it.good == good && it.short >= NOTICED_FROM)
        };
        let news: Vec<&'static str> = (shortages.iter())
            .filter(|it| it.short >= NOTICED_FROM && !was_short(it.good))
            .map(Shortage::words)
            .collect();
        for words in &news {
            let line = format!("in all the shops: {words}");
            context.ports.telemetry.log(Severity::Info, "play", &line);
            if !is_first {
                turnover.tell(format!("News: {words}"));
            }
        }
        if !is_first && let Some(festival) = begins {
            turnover.tell(festival.begins_words().to_owned());
        }
        if !is_first && let Some(festival) = ends {
            turnover.tell(festival.ends_words().to_owned());
        }
        turnover.has_sales = supply.enabled >= 0.5 && supply.has_sales(date);
        turnover.shortages = shortages;
        turnover.supply_day = Some(day);
        let short = turnover.shortages.iter().map(|it| (it.good, it.short));
        turnover.watch.short = short.collect();
    }

    /// Tells the players what is new in the town, one thing after the other.
    fn tell_town_news(&mut self, seconds: f64) {
        let on_line: BTreeSet<PeerId> = (self.players.iter())
            .filter(|(_, player)| self.has_masts_at(player.place))
            .map(|(peer, _)| *peer)
            .collect();
        let turnover = &mut self.town.turnover;
        for (peer, player) in &mut self.players {
            let heard = turnover.heard.entry(*peer).or_insert(turnover.news.len());
            let Some(words) = turnover.news.get(*heard) else {
                continue;
            };
            if !on_line.contains(peer) || !player.world_known || player.said.is_some() {
                continue;
            }
            *heard += 1;
            turnover.watch.news += 1;
            player.said = Some((words.clone(), seconds + NEWS_FOR_S));
            self.noise
                .make(NoiseKind::Buzz, player.place.to_ecef(), 0.0);
        }
    }

    /// Notes for checks and tools how the shops are.
    fn note_turnover(&mut self, context: &mut ServerContext<'_>) {
        let places = self.ground.built_tiles().flat_map(|tile| &tile.places);
        let watch = &mut self.town.turnover.watch;
        (watch.closing, watch.opened, watch.empty, watch.others) = (0, 0, 0, 0);
        for place in places {
            match place.letting.stage {
                Stage::Trading => {}
                Stage::ClosingDown => watch.closing += 1,
                Stage::JustOpened => watch.opened += 1,
                Stage::Vacant | Stage::OpeningSoon => watch.empty += 1,
            }
            watch.others += usize::from(place.of_map() != (place.kind, place.seed));
        }
        watch.held = self.town.turnover.held.len();
        watch.homes_held = self.town.turnover.homes.len();
        (watch.house_sites, watch.houses) = (0, (0, 0));
        for tile in self.ground.built_tiles() {
            let rebuilt = &tile.changed.rebuilt;
            let (could_be, others) = rebuilt.count();
            watch.house_sites += rebuilt.sites.len();
            watch.houses.0 += could_be;
            watch.houses.1 += others;
        }
        let before = context.world.resource::<TurnoverWatch>();
        let is_as_before = before.is_some_and(|it| {
            (it.closing, it.opened, it.empty, it.others)
                == (watch.closing, watch.opened, watch.empty, watch.others)
        });
        if before.is_none_or(|it| (it.house_sites, it.houses) != (watch.house_sites, watch.houses))
        {
            let line = format!(
                "of {} houses round the players that could be rebuilt {} are being taken down or \
                 built, and {} are others than on the map",
                watch.houses.0, watch.house_sites, watch.houses.1
            );
            context.ports.telemetry.log(Severity::Info, "play", &line);
        }
        if !is_as_before {
            let line = format!(
                "of the shops round the players {} close down, {} are new, {} stand empty and {} \
                 are others than on the map",
                watch.closing, watch.opened, watch.empty, watch.others
            );
            context.ports.telemetry.log(Severity::Info, "play", &line);
        }
        context.world.insert_resource(watch.clone());
    }
}

/// Every line people, shops and phones have for how the town changes, for the books of phrases.
#[cfg(test)]
pub(super) fn everything_said_of_shops() -> Vec<String> {
    let mut lines: Vec<String> = [
        CLOSING_DOWN,
        JUST_OPENED,
        SALES,
        HAPPY_HOUR,
        "Cup of coffee: $4.10, scarce",
    ]
    .map(str::to_owned)
    .into();
    lines.extend(super::sites::SITE_TALK.map(str::to_owned));
    for (good, cause) in Shortage::EVERY {
        let short = 1.0;
        let words = Shortage { good, cause, short }.words();
        lines.extend([words.to_owned(), format!("News: {words}")]);
    }
    for festival in ow_agents::Festival::ALL {
        lines.extend(
            [
                festival.is_on_words(),
                festival.begins_words(),
                festival.ends_words(),
                festival.is_coming_words(),
            ]
            .map(str::to_owned),
        );
    }
    lines
}
