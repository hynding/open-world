//! How people take a player who comes up to them: as somebody they have met, by what there was
//! between them and how long ago, and otherwise by the hour, the weather and how they feel.

use super::buskers::number_of;
use super::{Player, given};
use crate::dates::clock_text;
use crate::play::server::PlayServer;
use ow_agents::{
    Expected, KeptAcquaintance, Mood, Regard, Stance, Topic, regular_line, small_thing,
};
use ow_session::KeptMeeting;

/// Rain that somebody speaks of, in millimetres an hour.
const WET_MM_H: f64 = 0.2;
/// How long the keeper of a shop speaks of a guest before they have something else to tell, in
/// seconds.
const SPEAKS_OF_GUESTS_S: f64 = 20.0;
/// How long after their hour somebody who is at a shop every day is still waited for, in hours.
const WAITED_FOR_H: f64 = 0.5;

/// Who has met a player, as it is kept.
pub(in crate::play::server) fn kept_met(regard: &Regard) -> Vec<KeptMeeting> {
    let met = regard.all_met().map(|met| KeptMeeting {
        id: met.id,
        last_day: met.last_day,
        times: met.times,
        deed: met.deed,
    });
    met.collect()
}

/// What people think of a player and who has met them, from how it was kept.
pub(in crate::play::server) fn regard_of(thinks: &[(u64, f32)], met: &[KeptMeeting]) -> Regard {
    let thinks = thinks.iter().map(|(id, thinks)| (*id, f64::from(*thinks)));
    let met = met.iter().map(|met| KeptAcquaintance {
        id: met.id,
        last_day: met.last_day,
        times: met.times,
        deed: met.deed,
    });
    Regard::kept(thinks).with_met(met)
}

impl PlayServer {
    /// How somebody on the street greets a player who comes up to them.
    pub(super) fn greeting_for(&self, player: &Player, id: u64, seconds: f64) -> Topic<'static> {
        let recall = player.regard.recall(self.missions.own_of(id));
        let stance = self.stance(player, id);
        // Who did them a good or a bad turn is known by that.
        let is_of_a_deed = recall.is_some_and(|recall| recall.deed.is_some());
        match (stance, recall) {
            (Stance::Stranger, Some(recall)) => Topic::GreetingAgain(recall),
            (_, Some(recall)) if is_of_a_deed => Topic::GreetingAgain(recall),
            (Stance::Wary, _) => Topic::WaryGreeting,
            (Stance::Friend, _) => Topic::FriendGreeting,
            (Stance::Stranger, None) => {
                let mut people = self.town.people.iter();
                let mood = people.find(|person| person.id == id);
                let skies = self.skies();
                Topic::GreetingNow {
                    hour: self.hour(seconds),
                    is_wet: skies.at(player.place.to_ecef()).rain_mm_h > WET_MM_H,
                    mood: mood.map_or(Mood::Content, |person| person.mood),
                    turn: self.town.today.unsigned_abs(),
                }
            }
        }
    }

    /// How somebody on the street is, and what they add to it: what they have seen or what has
    /// made their day what it is, or else where they are going.
    pub(super) fn how_is(
        &self,
        id: u64,
        hour: f64,
        seconds: f64,
    ) -> (Topic<'static>, Option<String>) {
        let mut people = self.town.people.iter();
        let Some(person) = people.find(|person| person.id == id) else {
            return (Topic::HowAreYou, None);
        };
        let topic = Topic::Feeling(person.mood);
        if person.news.is_some() || self.town.living.goals < 0.5 {
            return (topic, self.day_of(id, hour, seconds));
        }
        let thing = small_thing(&person.identity, self.town.today)
            .filter(|(mood, _)| *mood == person.mood)
            .map(|(_, line)| line.to_owned());
        let told = thing
            .or_else(|| person.bound_told(hour, self.is_working_day(seconds)))
            .map(|line| match self.company_said_by(id) {
                Some(company) => format!("{line} {company}"),
                None => line,
            });
        (topic, told.or_else(|| self.day_of(id, hour, seconds)))
    }

    /// What the keeper of a shop has to tell of somebody who is there every day, now and then.
    pub(super) fn guest_told(&self, shop: usize, seconds: f64) -> Option<String> {
        let number = number_of(self.town.shops.get(shop)?);
        if (seconds / SPEAKS_OF_GUESTS_S).floor() as i64 % 2 != 0 {
            return None;
        }
        let hour = self.hour(seconds);
        let mut guests = self.town.people.iter().filter_map(|person| {
            let (habit, shop, _) = person.ways.usual.as_ref()?;
            (*shop == number).then_some((person, habit))
        });
        let (person, habit) = guests.next()?;
        let clock = clock_text((habit.hour * 4.0).round() / 4.0);
        let when = if habit.hour > hour {
            Expected::Later(&clock)
        } else if person.ways.been == 0 && hour - habit.hour < WAITED_FOR_H {
            Expected::Now
        } else {
            Expected::Been
        };
        Some(regular_line(given(&person.identity), when))
    }
}
