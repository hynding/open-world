//! People who play music on the street, and those who stop to listen.

use ow_math::SeededRng;
use ow_rules::rule_struct;

rule_struct! {
    /// How music is played on the streets.
    pub struct StreetRules under "street" {
        /// How many people live and walk about for each one of the usual.
        people: 1.0 => (0.0, 200.0),
        /// 1 has those on paths walk spread over the whole width and go slower the closer
        /// together they are, as real crowds do; 0 has everyone keep to the edge at their own
        /// pace.
        crowding: 0.0 => (0.0, 1.0),
        /// 1 has people play outside shops; 0 has nobody.
        buskers: 1.0,
        /// The share of shops that have somebody play outside at a time,
        /// from 0 to 1.
        busker_share: 0.12,
        /// The hour of the day from which they play.
        busker_from_hour: 11.0,
        /// The hour of the day at which they stop.
        busker_until_hour: 22.0,
        /// How long somebody plays in one place, in hours of the day.
        busker_hours: 2.0,
        /// They play while at least this share of those who would be out are
        /// not kept in by the weather, from 0 to 1.
        busker_weather: 0.7,
        /// How far off those who walk by hear it and turn aside, in metres.
        gathers_within_m: 14.0,
        /// The share of those who walk by that stop, from 0 to 1.
        listener_share: 0.5,
        /// The most who stand there at once.
        listeners_most: 6.0,
        /// The shortest that someone listens, in seconds.
        listens_least_s: 25.0,
        /// The longest that someone listens, in seconds.
        listens_most_s: 90.0,
        /// The share of those who listen that leave a coin, from 0 to 1.
        tip_share: 0.4,
        /// What they leave, in dollars, and what a player does.
        tip_dollars: 1.0,
        /// 1 has markets held; 0 has none.
        markets: 1.0,
        /// How many days a week they are held: Saturday first, then Wednesday,
        /// Sunday, Friday, Thursday, Tuesday and Monday.
        market_days_a_week: 2.0,
        /// The hour of the day from which stalls are out.
        market_from_hour: 8.0,
        /// The hour of the day at which they are taken in.
        market_until_hour: 14.0,
        /// They are held while at least this share of those who would be out
        /// are not kept in by the weather, from 0 to 1.
        market_weather: 0.5,
        /// The fewest shops there are along the street of a market.
        market_shops_least: 5.0,
        /// The share of those who walk by a stall that stop at it, from 0 to
        /// 1.
        browser_share: 0.4,
        /// The shortest that someone looks a stall over, in seconds.
        browses_least_s: 8.0,
        /// The longest that someone looks a stall over, in seconds.
        browses_most_s: 35.0,
        /// The share of stalls with somebody at them who came for the market,
        /// from 0 to 1.
        visitors_per_stall: 0.8,
        /// 1 has food trucks stop near shops; 0 has none.
        trucks: 1.0,
        /// The share of the good places for one that have one, from 0 to 1.
        truck_share: 0.6,
        /// The fewest shops there are near a truck.
        truck_shops_least: 3.0,
        /// The hour of the day from which they sell lunch.
        truck_lunch_from_hour: 11.0,
        /// The hour of the day at which they leave after lunch.
        truck_lunch_until_hour: 14.5,
        /// The hour of the day from which they sell in the evening.
        truck_evening_from_hour: 17.0,
        /// The hour of the day at which they leave for the night.
        truck_evening_until_hour: 21.5,
        /// They come while at least this share of those who would be out are
        /// not kept in by the weather, from 0 to 1.
        truck_weather: 0.5,
        /// 1 has people sell what they no longer want on the grass before their houses; 0 has
        /// nobody.
        yard_sales: 1.0,
        /// The share of the houses with a good place for it that have one on a day for it, from
        /// 0 to 1.
        yard_sale_share: 0.35,
        /// How many days a week there are any: Saturday first, then Sunday, Friday, Thursday,
        /// Wednesday, Tuesday and Monday.
        yard_sale_days_a_week: 2.0,
        /// The hour of the day from which the tables are out.
        yard_sale_from_hour: 8.0,
        /// The hour of the day at which they are taken in.
        yard_sale_until_hour: 14.0,
        /// There are some while at least this share of those who would be out are not kept in by
        /// the weather, from 0 to 1.
        yard_sale_weather: 0.7,
        /// 1 has mail brought to the houses on foot; 0 has none.
        mail: 1.0,
        /// How many days a week it comes: Monday first, and Sunday last.
        mail_days_a_week: 6.0,
        /// The hour of the day at which the first house of a round has its mail.
        mail_from_hour: 9.5,
        /// The hour of the day at which whoever brings it is done.
        mail_until_hour: 16.0,
        /// It comes while at least this share of those who would be out are not kept in by the
        /// weather, from 0 to 1: rain keeps nobody from it, but a storm does.
        mail_weather: 0.1,
        /// About how long a house takes, with the way to the next, in seconds.
        mail_house_s: 24.0,
        /// How long whoever brings it stands at the door or the letter box, in seconds.
        mail_stands_s: 3.5,
        /// 1 has the windows of tall buildings cleaned from platforms; 0 has none.
        window_cleaners: 1.0,
        /// How many days a week they work: Monday first, and Sunday last.
        cleaners_days_a_week: 5.0,
        /// The hour of the day from which they are at work.
        cleaners_from_hour: 7.5,
        /// The hour of the day at which they are done.
        cleaners_until_hour: 16.5,
        /// They work while at least this share of those who would be out are not kept in by
        /// the weather, from 0 to 1.
        cleaners_weather: 0.7,
        /// The share of the tall buildings that are cleaned on a day, from 0 to 1.
        cleaners_share: 0.25,
        /// How long they take over a storey, in seconds.
        cleaners_storey_s: 28.0,
        /// How long their platform takes from one storey to the next, in seconds.
        cleaners_moves_s: 11.0,
        /// 1 has concerts held in the streets that have markets; 0 has none.
        concerts: 1.0,
        /// How many days a week they are held: Thursday first, then Friday,
        /// Saturday, Sunday, Wednesday, Tuesday and Monday.
        concert_days_a_week: 1.0,
        /// The hour of the day from which a band plays.
        concert_from_hour: 17.0,
        /// The hour of the day at which it stops.
        concert_until_hour: 21.0,
        /// They are held while at least this share of those who would be out
        /// are not kept in by the weather, from 0 to 1.
        concert_weather: 0.5,
        /// How many people have come when it begins.
        concert_crowd: 28.0,
        /// The share of those who walk by a concert that stay for some of it,
        /// from 0 to 1.
        concert_share: 0.4,
        /// 1 has films shot in the streets that have markets; 0 has none.
        films: 1.0,
        /// How many days a week one is shot: Tuesday first, then Monday, Friday,
        /// Wednesday, Thursday, Sunday and Saturday.
        film_days_a_week: 2.0,
        /// The hour of the day from which the crew is there.
        film_from_hour: 9.0,
        /// The hour of the day at which it leaves.
        film_until_hour: 16.0,
        /// One is shot while at least this share of those who would be out are not
        /// kept in by the weather, from 0 to 1.
        film_weather: 0.7,
        /// How many people have stopped to watch when it begins.
        film_crowd: 10.0,
        /// How long a take is that a player is in, in seconds.
        film_take_s: 20.0,
        /// What a player gets for it, in dollars.
        film_pays_dollars: 60.0,
        /// 1 has people stop and watch where something has happened: a fire, water that
        /// shoots up, somebody who is helped; 0 has nobody.
        onlookers: 1.0,
        /// How far off they notice it, in metres.
        onlooks_within_m: 40.0,
        /// The share of those who pass near that stop, from 0 to 1.
        onlooker_share: 0.55,
        /// The most who stand there at once.
        onlookers_most: 9.0,
        /// The shortest that someone looks on, in seconds.
        onlooks_least_s: 20.0,
        /// The longest that someone looks on, in seconds.
        onlooks_most_s: 100.0,
        /// The share of them who film it with their phone, from 0 to 1.
        films_share: 0.45,
        /// How far off those who walk by come to an ice cream truck that sells, in metres.
        ice_cream_within_m: 30.0,
        /// The share of them who do, from 0 to 1.
        ice_cream_share: 0.6,
        /// How far off people hear it at home and come out for it, in metres.
        ice_cream_homes_within_m: 45.0,
        /// The share of the houses there somebody comes out of, from 0 to 1.
        ice_cream_homes_share: 0.3,
        /// The most from the street who stand in line at one at once.
        ice_cream_most: 4.0,
        /// The shortest that someone is at the window or in line, in seconds.
        ice_cream_least_s: 9.0,
        /// The longest that someone is, in seconds.
        ice_cream_most_s: 26.0,
        /// How long an ice cream lasts whoever bought it, in seconds.
        ice_cream_lasts_s: 110.0,
        /// The shortest that someone stays, in seconds.
        stays_least_s: 60.0,
        /// The longest that someone stays, in seconds.
        stays_most_s: 400.0,
    }
}

/// Mixed into the number of a house for who comes out of it.
const OUT_SALT: u64 = 0x6f75_7421;
/// How early each day of the week becomes a market day as there are more of
/// them, from Thursday on.
const MARKET_DAYS: [f64; 7] = [4.0, 3.0, 0.0, 2.0, 6.0, 5.0, 1.0];
/// The same for the days of yard sales.
const YARD_SALE_DAYS: [f64; 7] = [3.0, 2.0, 0.0, 1.0, 6.0, 5.0, 4.0];
/// The same for working days.
const WORKING_DAYS: [f64; 7] = [3.0, 4.0, 5.0, 6.0, 0.0, 1.0, 2.0];
/// Mixed into the number of a building for how far those are who clean it.
const BEGUN_SALT: u64 = 0x0062_6567_756e;
/// The same for the days mail comes.
const MAIL_DAYS: [f64; 7] = [3.0, 4.0, 5.0, 6.0, 0.0, 1.0, 2.0];
/// Mixed into the number of a house for the days it has a yard sale.
const YARD_SALE_SALT: u64 = 0x7961_7264;
/// The same for the days of concerts.
const CONCERT_DAYS: [f64; 7] = [0.0, 1.0, 2.0, 3.0, 6.0, 5.0, 4.0];
/// The same for the days films are shot.
const FILM_DAYS: [f64; 7] = [4.0, 2.0, 6.0, 5.0, 1.0, 0.0, 3.0];

/// Whether the day of a moment is among so many a week, by their order.
pub(crate) fn is_one_of_the_days(local_hours: f64, order: &[f64; 7], days_a_week: f64) -> bool {
    // The days are counted from a Thursday.
    let weekday = (local_hours / 24.0).floor().rem_euclid(7.0) as usize;
    order.get(weekday).is_some_and(|place| *place < days_a_week)
}

impl StreetRules {
    /// Which turn at playing it is, counted from long ago, and whether anyone
    /// plays then. `local_hours` counts the hours of local time from the same
    /// moment always, 1 January 1970, and `outdoor_share` is how many the weather lets out, 0
    /// to 1.
    pub fn turn(&self, local_hours: f64, outdoor_share: f64) -> (u64, bool) {
        let turn = (local_hours / self.busker_hours.max(0.1)).floor().max(0.0) as u64;
        let hour = local_hours.rem_euclid(24.0);
        let plays = self.buskers >= 0.5
            && (self.busker_from_hour..self.busker_until_hour).contains(&hour)
            && outdoor_share >= self.busker_weather;
        (turn, plays)
    }

    /// The number of whoever plays outside a shop in a turn, if anybody does.
    pub fn plays_outside(&self, shop: u64, turn: u64) -> Option<u64> {
        let mut rng = SeededRng::new(0x6775_6974_6172 ^ shop).fork(turn);
        (rng.next_f64() < self.busker_share).then(|| rng.next_u64())
    }

    /// Whether someone with a number stops for whoever has another, and if so
    /// for how long, in seconds, and what they leave, in cents.
    pub fn listens(&self, who: u64, to: u64) -> Option<(f64, i64)> {
        let mut rng = SeededRng::new(who).fork(to);
        if rng.next_f64() >= self.listener_share {
            return None;
        }
        let least_s = self.listens_least_s.max(0.0);
        let for_s = rng.range(least_s, self.listens_most_s.max(least_s + 1.0));
        let leaves = rng.next_f64() < self.tip_share;
        let cents = if leaves { self.tip_cents() } else { 0 };
        Some((for_s, cents))
    }

    /// Whether markets are held at a moment of local time, given as in
    /// [`Self::turn`].
    pub fn market_is_held(&self, local_hours: f64, outdoor_share: f64) -> bool {
        self.markets >= 0.5
            && is_one_of_the_days(local_hours, &MARKET_DAYS, self.market_days_a_week)
            && (self.market_from_hour..self.market_until_hour)
                .contains(&local_hours.rem_euclid(24.0))
            && outdoor_share >= self.market_weather
    }

    /// Whether food trucks are where they stop at a moment of local time, given
    /// as in [`Self::turn`].
    pub fn trucks_are_out(&self, local_hours: f64, outdoor_share: f64) -> bool {
        let hour = local_hours.rem_euclid(24.0);
        self.trucks >= 0.5
            && ((self.truck_lunch_from_hour..self.truck_lunch_until_hour).contains(&hour)
                || (self.truck_evening_from_hour..self.truck_evening_until_hour).contains(&hour))
            && outdoor_share >= self.truck_weather
    }

    /// On which day it is that there are yard sales at a moment of local time, given as in
    /// [`Self::turn`], counted from the same day always. `None` when there are none.
    pub fn yard_sales_on(&self, local_hours: f64, outdoor_share: f64) -> Option<u64> {
        let are_on = self.yard_sales >= 0.5
            && is_one_of_the_days(local_hours, &YARD_SALE_DAYS, self.yard_sale_days_a_week)
            && (self.yard_sale_from_hour..self.yard_sale_until_hour)
                .contains(&local_hours.rem_euclid(24.0))
            && outdoor_share >= self.yard_sale_weather;
        are_on.then_some((local_hours / 24.0).floor().max(0.0) as u64)
    }

    /// Whether the house of a number has a yard sale on a day there are some, and if so the
    /// number of what is sold at it.
    pub fn has_yard_sale(&self, house: u64, day: u64) -> Option<u64> {
        let mut rng = SeededRng::new(house ^ YARD_SALE_SALT).fork(day);
        (rng.next_f64() < self.yard_sale_share).then(|| rng.next_u64())
    }

    /// How far the mail has come at a moment of local time, given as in [`Self::turn`]: how
    /// many houses of a round have had theirs. `None` when none is brought.
    pub fn mail_has_come_to(&self, local_hours: f64, outdoor_share: f64) -> Option<u64> {
        let hour = local_hours.rem_euclid(24.0);
        let comes = self.mail >= 0.5
            && is_one_of_the_days(local_hours, &MAIL_DAYS, self.mail_days_a_week)
            && (self.mail_from_hour..self.mail_until_hour).contains(&hour)
            && outdoor_share >= self.mail_weather;
        let passed_s = (hour - self.mail_from_hour) * 3_600.0;
        comes.then(|| (passed_s / self.mail_house_s.max(1.0)).max(0.0) as u64)
    }

    /// Whether the windows of tall buildings are cleaned at a moment of local time, given as in
    /// [`Self::turn`].
    pub fn windows_are_cleaned(&self, local_hours: f64, outdoor_share: f64) -> bool {
        self.window_cleaners >= 0.5
            && is_one_of_the_days(local_hours, &WORKING_DAYS, self.cleaners_days_a_week)
            && (self.cleaners_from_hour..self.cleaners_until_hour)
                .contains(&local_hours.rem_euclid(24.0))
            && outdoor_share >= self.cleaners_weather
    }

    /// Whether the building of a number has its windows cleaned on a day.
    pub fn cleans(&self, building: u64, day: u64) -> bool {
        SeededRng::new(building).fork(day).next_f64() < self.cleaners_share
    }

    /// Before which of so many storeys those are who clean the building of a number, after so
    /// many seconds of play, counted from the lowest as 0. Between two storeys it is a part.
    /// They go down from the highest and up again.
    pub fn cleaners_storey(&self, seconds: f64, building: u64, storeys: u32) -> f64 {
        let highest = f64::from(storeys.saturating_sub(1));
        if highest < 1.0 {
            return 0.0;
        }
        let (stands_s, moves_s) = (
            self.cleaners_storey_s.max(0.0),
            self.cleaners_moves_s.max(0.1),
        );
        let step_s = stands_s + moves_s;
        let begun_s = SeededRng::new(building ^ BEGUN_SALT).next_f64() * highest * 2.0 * step_s;
        let steps = (seconds + begun_s) / step_s;
        let moved = ((steps.fract() * step_s - stands_s) / moves_s).max(0.0);
        let gone = (steps.floor() + moved).rem_euclid(highest * 2.0);
        (gone - highest).abs()
    }

    /// Whether concerts are held at a moment of local time, given as in
    /// [`Self::turn`].
    pub fn concert_is_held(&self, local_hours: f64, outdoor_share: f64) -> bool {
        self.concerts >= 0.5
            && is_one_of_the_days(local_hours, &CONCERT_DAYS, self.concert_days_a_week)
            && (self.concert_from_hour..self.concert_until_hour)
                .contains(&local_hours.rem_euclid(24.0))
            && outdoor_share >= self.concert_weather
    }

    /// Whether films are shot at a moment of local time, given as in [`Self::turn`].
    pub fn film_is_shot(&self, local_hours: f64, outdoor_share: f64) -> bool {
        self.films >= 0.5
            && is_one_of_the_days(local_hours, &FILM_DAYS, self.film_days_a_week)
            && (self.film_from_hour..self.film_until_hour).contains(&local_hours.rem_euclid(24.0))
            && outdoor_share >= self.film_weather
    }

    /// What a player gets for being in one, in cents.
    pub fn film_pay_cents(&self) -> i64 {
        (self.film_pays_dollars.max(0.0) * 100.0).round() as i64
    }

    /// Whether someone with a number stays for some of the concert of another,
    /// and if so for how long, in seconds.
    pub fn stays(&self, who: u64, concert: u64) -> Option<f64> {
        let mut rng = SeededRng::new(who).fork(concert);
        let least_s = self.stays_least_s.max(0.0);
        (rng.next_f64() < self.concert_share)
            .then(|| rng.range(least_s, self.stays_most_s.max(least_s + 1.0)))
    }

    /// Whether someone with a number stops at the stall of another, and if so
    /// for how long, in seconds.
    pub fn browses(&self, who: u64, stall: u64) -> Option<f64> {
        let mut rng = SeededRng::new(who).fork(stall);
        let least_s = self.browses_least_s.max(0.0);
        (rng.next_f64() < self.browser_share)
            .then(|| rng.range(least_s, self.browses_most_s.max(least_s + 1.0)))
    }

    /// Whether someone with a number stops to look on at what has happened, which has
    /// another, and if so for how long, in seconds, and whether they film it.
    pub fn looks_on(&self, who: u64, at: u64) -> Option<(f64, bool)> {
        let mut rng = SeededRng::new(who).fork(at);
        if self.onlookers < 0.5 || rng.next_f64() >= self.onlooker_share {
            return None;
        }
        let least_s = self.onlooks_least_s.max(0.0);
        let for_s = rng.range(least_s, self.onlooks_most_s.max(least_s + 1.0));
        Some((for_s, rng.next_f64() < self.films_share))
    }

    /// Whether someone with a number buys an ice cream from a truck where it stands, which has
    /// another, and if so how long that takes them, in seconds.
    pub fn buys_ice_cream(&self, who: u64, truck: u64) -> Option<f64> {
        let buys = SeededRng::new(who).fork(truck).next_f64() < self.ice_cream_share;
        buys.then(|| self.takes_s(who))
    }

    /// How long somebody with a number is in line and at the window, in seconds.
    pub fn takes_s(&self, who: u64) -> f64 {
        let least_s = self.ice_cream_least_s.max(0.0);
        SeededRng::new(who).range(least_s, self.ice_cream_most_s.max(least_s + 1.0))
    }

    /// Whether somebody comes out of the house of a number for a truck that stands where it
    /// can be heard from there, which has another.
    pub fn comes_out(&self, house: u64, truck: u64) -> bool {
        SeededRng::new(house ^ OUT_SALT).fork(truck).next_f64() < self.ice_cream_homes_share
    }

    /// What one coin is worth, in cents.
    pub fn tip_cents(&self) -> i64 {
        (self.tip_dollars.max(0.0) * 100.0).round() as i64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn window_cleaners_go_down_a_building_and_up_again() {
        let rules = StreetRules::default();
        // The second day from 1 January 1970 was a Friday, the third a Saturday.
        assert!(rules.windows_are_cleaned(24.0 + 10.0, 1.0));
        assert!(!rules.windows_are_cleaned(48.0 + 10.0, 1.0));
        assert!(!rules.windows_are_cleaned(24.0 + 20.0, 1.0));
        assert!(!rules.windows_are_cleaned(24.0 + 10.0, 0.2), "in a storm");
        let step_s = rules.cleaners_storey_s + rules.cleaners_moves_s;
        let at: Vec<f64> = (0..=2_000)
            .map(|step| rules.cleaners_storey(f64::from(step) * 0.5, 7, 6))
            .collect();
        assert!(at.iter().all(|storey| (0.0..=5.0).contains(storey)));
        assert!(at.contains(&0.0) && at.contains(&5.0));
        let most = 0.5 / rules.cleaners_moves_s + 1e-6;
        assert!(at.windows(2).all(|two| (two[1] - two[0]).abs() <= most));
        let round_s = step_s * 10.0;
        let again = rules.cleaners_storey(round_s, 7, 6) - rules.cleaners_storey(0.0, 7, 6);
        assert!(again.abs() < 1e-6, "{again}");
        let share = (0..1_000).filter(|day| rules.cleans(3, *day)).count();
        assert!((200..300).contains(&share), "{share}");
    }

    #[test]
    fn mail_comes_from_monday_to_saturday_in_all_but_the_worst_weather() {
        let rules = StreetRules::default();
        // The days are counted from a Thursday.
        let on = |day: f64, hour: f64, share: f64| rules.mail_has_come_to(day * 24.0 + hour, share);
        for day in [0.0, 1.0, 2.0, 4.0, 5.0, 6.0] {
            assert!(on(day, 11.0, 1.0).is_some(), "{day}");
        }
        assert_eq!(on(3.0, 11.0, 1.0), None, "on a Sunday");
        assert_eq!(on(0.0, 8.0, 1.0), None);
        assert_eq!(on(0.0, 17.0, 1.0), None);
        assert!(on(0.0, 11.0, 0.2).is_some(), "in the rain");
        assert_eq!(on(0.0, 11.0, 0.0), None);
        assert!(on(0.0, 12.0, 1.0) > on(0.0, 11.0, 1.0));
    }

    #[test]
    fn some_buy_an_ice_cream_and_some_houses_send_somebody() {
        let rules = StreetRules::default();
        let share = |count: usize| count as f64 / 2_000.0;
        let buy: Vec<f64> = (0..2_000)
            .filter_map(|who| rules.buys_ice_cream(who, 7))
            .collect();
        assert!((share(buy.len()) - rules.ice_cream_share).abs() < 0.05);
        let (least, most) = (rules.ice_cream_least_s, rules.ice_cream_most_s);
        assert!(buy.iter().all(|for_s| (least..=most).contains(for_s)));
        let out = (0..2_000)
            .filter(|house| rules.comes_out(*house, 7))
            .count();
        assert!((share(out) - rules.ice_cream_homes_share).abs() < 0.05);
    }

    #[test]
    fn yard_sales_are_on_the_mornings_of_a_weekend_and_not_always_at_the_same_houses() {
        let rules = StreetRules::default();
        // The first day of 1970 was a Thursday, so the third was a Saturday.
        let day = |number: f64, hour: f64| rules.yard_sales_on(number * 24.0 + hour, 1.0);
        assert_eq!(day(2.0, 10.0), Some(2));
        assert_eq!(day(3.0, 10.0), Some(3));
        for number in [0.0, 1.0, 4.0, 5.0, 6.0] {
            assert_eq!(day(number, 10.0), None, "{number}");
        }
        assert_eq!(day(2.0, 15.0), None, "in the afternoon");
        assert_eq!(rules.yard_sales_on(58.0, 0.4), None, "in the rain");
        let on = |day: u64| -> Vec<u64> {
            (0..2_000)
                .filter(|house| rules.has_yard_sale(*house, day).is_some())
                .collect()
        };
        let share = on(2).len() as f64 / 2_000.0;
        assert!((share - rules.yard_sale_share).abs() < 0.05, "{share}");
        assert_ne!(on(2), on(3));
    }

    #[test]
    fn they_play_in_turns_by_day_in_fair_weather() {
        let rules = StreetRules::default();
        let noon = 24.0 * 9_000.0 + 12.5;
        let (turn, plays) = rules.turn(noon, 1.0);
        assert!(plays);
        assert_eq!(rules.turn(noon + 1.0, 1.0), (turn, true));
        assert_eq!(rules.turn(noon + 2.0, 1.0), (turn + 1, true));
        assert!(!rules.turn(noon, 0.3).1, "in the rain");
        assert!(!rules.turn(noon + 12.0, 1.0).1, "at night");
        let quiet = StreetRules {
            buskers: 0.0,
            ..rules
        };
        assert!(!quiet.turn(noon, 1.0).1);
    }

    #[test]
    fn trucks_sell_at_lunch_and_in_the_evening_but_not_in_the_rain() {
        let rules = StreetRules::default();
        let day = 20_078.0 * 24.0;
        for (hour, are_out) in [
            (9.0, false),
            (12.0, true),
            (15.5, false),
            (19.0, true),
            (22.0, false),
        ] {
            assert_eq!(rules.trucks_are_out(day + hour, 1.0), are_out, "{hour}");
        }
        assert!(!rules.trucks_are_out(day + 12.0, 0.2));
    }

    #[test]
    fn markets_are_held_on_saturday_and_wednesday_mornings() {
        let rules = StreetRules::default();
        // 21 December 2024 was a Saturday, 20,078 days after the first.
        let days: Vec<bool> = (20_078..20_085)
            .map(|day| rules.market_is_held(f64::from(day) * 24.0 + 10.0, 1.0))
            .collect();
        assert_eq!(days, [true, false, false, false, true, false, false]);
        assert!(!rules.market_is_held(20_078.0 * 24.0 + 15.0, 1.0));
        assert!(!rules.market_is_held(20_078.0 * 24.0 + 10.0, 0.2));
        let daily = StreetRules {
            market_days_a_week: 7.0,
            ..rules
        };
        assert!((0..7).all(|day| daily.market_is_held(f64::from(day) * 24.0 + 9.0, 1.0)));
    }

    #[test]
    fn concerts_are_held_on_thursday_evenings() {
        let rules = StreetRules::default();
        let held = |day: u32, hour: f64| {
            let hours = f64::from(day) * 24.0 + hour;
            rules.concert_is_held(hours, 1.0)
        };
        // 19 December 2024 was a Thursday.
        assert!(held(20_076, 18.0) && held(20_083, 20.5));
        assert!(!held(20_076, 12.0) && !held(20_077, 18.0));
        let stay = (0..1_000).filter_map(|who| rules.stays(who, 7)).count();
        assert!((330..470).contains(&stay), "{stay}");
    }

    #[test]
    fn films_are_shot_on_mondays_and_tuesdays() {
        let rules = StreetRules::default();
        // 23 December 2024 was a Monday, 20,080 days after the first.
        let days: Vec<bool> = (20_078..20_085)
            .map(|day| rules.film_is_shot(f64::from(day) * 24.0 + 10.0, 1.0))
            .collect();
        assert_eq!(days, [false, false, true, true, false, false, false]);
        assert!(!rules.film_is_shot(20_080.0 * 24.0 + 20.0, 1.0));
        assert!(!rules.film_is_shot(20_080.0 * 24.0 + 10.0, 0.1));
        assert_eq!(rules.film_pay_cents(), 6_000);
    }

    #[test]
    fn some_look_on_and_some_of_those_film() {
        let rules = StreetRules::default();
        let on: Vec<(f64, bool)> = (0..4_000)
            .filter_map(|who| rules.looks_on(who, 11))
            .collect();
        let share = on.len() as f64 / 4_000.0;
        assert!((share - rules.onlooker_share).abs() < 0.04, "{share}");
        let films = on.iter().filter(|(_, films)| *films).count() as f64 / on.len() as f64;
        assert!((films - rules.films_share).abs() < 0.05, "{films}");
        let none = StreetRules {
            onlookers: 0.0,
            ..rules
        };
        assert!((0..100).all(|who| none.looks_on(who, 11).is_none()));
    }

    #[test]
    fn a_share_of_shops_has_music_and_a_share_of_people_stops() {
        let rules = StreetRules::default();
        let with = (0..4_000)
            .filter(|shop| rules.plays_outside(*shop, 7).is_some())
            .count() as f64;
        assert!((with / 4_000.0 - rules.busker_share).abs() < 0.02, "{with}");
        assert_eq!(rules.plays_outside(5, 9), rules.plays_outside(5, 9));
        let stops: Vec<(f64, i64)> = (0..4_000).filter_map(|who| rules.listens(who, 3)).collect();
        let share = stops.len() as f64 / 4_000.0;
        assert!((share - rules.listener_share).abs() < 0.04, "{share}");
        let tips = stops.iter().filter(|(_, cents)| *cents == 100).count() as f64;
        assert!((tips / stops.len() as f64 - rules.tip_share).abs() < 0.05);
        for (for_s, _) in stops {
            assert!((rules.listens_least_s..rules.listens_most_s).contains(&for_s));
        }
    }
}
