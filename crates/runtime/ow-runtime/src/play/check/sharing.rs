//! Two friends at one table: what the checks of things done together share.

use super::together::{Table, table_on};
use super::town::choice_for;
use super::{Coast, lock};
use crate::play::PlayConfig;
use ow_port_net::Delivery;
use ow_port_physics::PhysicsPort;
use ow_session::{GroupAsk, PlayerActivity, PlayerInput, PlayerStatus};

/// The longest a player is given to stand in the world, in seconds.
const STANDS_S: f64 = 30.0;
/// The longest an answer takes over a slow link, in seconds.
const ANSWER_S: f64 = 4.0;
/// How long a player waits for something to do with E, in seconds: what they have just been
/// told is shown before that.
const OFFERED_S: f64 = 12.0;
/// The longest walk, in seconds.
const WALKS_S: f64 = 60.0;

/// The seats of the two.
pub(super) const ADA: usize = 0;
pub(super) const BO: usize = 1;

fn ask(table: &mut Table, seat: usize, ask: &GroupAsk) {
    let net = &mut table.seats[seat].client.ports_mut().net;
    let _ = net.broadcast(Delivery::ReliableOrdered, ask.encode());
}

/// Has whoever sits first ask whoever sits second, Bo, into their group, and Bo go in.
pub(super) fn befriend(table: &mut Table) -> Result<(), String> {
    ask(table, ADA, &GroupAsk::Invite("Bo".to_owned()));
    table.until("Bo being asked", ANSWER_S, |table| {
        table.seats[BO].client.session().group.asked_by == ["Ada"]
    })?;
    ask(table, BO, &GroupAsk::Join("Ada".to_owned()));
    table.until("the two being friends", ANSWER_S, |table| {
        let mut seats = table.seats.iter();
        seats.all(|seat| seat.client.session().group.members.len() == 1)
    })?;
    Ok(())
}

/// Two players in one world.
pub(super) struct Two {
    pub(super) table: Table,
}

impl Two {
    /// Two who stand where players start on a coast, and are nobody's friends yet.
    pub(super) fn strangers(
        coast: &Coast,
        physics: Box<dyn PhysicsPort>,
        adjust: impl FnOnce(&mut PlayConfig),
    ) -> Result<Self, String> {
        let mut table = table_on(coast, physics, |config| {
            for (rule, value) in [("ecology.plants", 0.0), ("economy.offer_share", 0.0)] {
                let _ = config.rules.set(rule, value);
            }
            adjust(config);
        })?;
        table.sit_as("Ada", 31);
        table.sit_as("Bo", 32);
        table.until("Ada and Bo standing in the world", STANDS_S, |table| {
            let mut seats = table.seats.iter();
            seats.all(|seat| {
                seat.activity() == Some(PlayerActivity::OnFoot)
                    && !lock(&seat.shared).people.is_empty()
            })
        })?;
        Ok(Self { table })
    }

    /// Two friends in one group.
    pub(super) fn friends(
        coast: &Coast,
        physics: Box<dyn PhysicsPort>,
        adjust: impl FnOnce(&mut PlayConfig),
    ) -> Result<Self, String> {
        let mut two = Self::strangers(coast, physics, adjust)?;
        two.make_friends()?;
        Ok(two)
    }

    /// Has Ada ask Bo into her group, and Bo go in.
    pub(super) fn make_friends(&mut self) -> Result<(), String> {
        befriend(&mut self.table)
    }

    /// Has Ada ask somebody else into her group, by their name, and them go in.
    pub(super) fn comes_into_the_group(&mut self, seat: usize, name: &str) -> Result<(), String> {
        ask(&mut self.table, ADA, &GroupAsk::Invite(name.to_owned()));
        self.table
            .until("somebody being asked", ANSWER_S, |table| {
                table.seats[seat].client.session().group.asked_by == ["Ada"]
            })?;
        ask(&mut self.table, seat, &GroupAsk::Join("Ada".to_owned()));
        self.table
            .until("their being a friend", ANSWER_S, |table| {
                !table.seats[seat].client.session().group.members.is_empty()
            })?;
        Ok(())
    }

    pub(super) fn status(&self, seat: usize) -> PlayerStatus {
        let shared = lock(&self.table.seats[seat].shared);
        shared.status.clone().unwrap_or_default()
    }

    /// Where a player's own screen has them, in metres east and north of the start.
    pub(super) fn at(&self, seat: usize) -> (f64, f64) {
        let own = self.table.seats[seat].own(&self.table.frame);
        own.unwrap_or((f64::NAN, f64::NAN))
    }

    pub(super) fn apart_m(&self) -> f64 {
        let (ada, bo) = (self.at(ADA), self.at(BO));
        (ada.0 - bo.0).hypot(ada.1 - bo.1)
    }

    pub(super) fn set(&mut self, seat: usize, change: impl FnOnce(&mut PlayerInput)) {
        change(&mut lock(&self.table.seats[seat].shared).input);
    }

    pub(super) fn run(&mut self, seconds: f64) {
        self.table.run(seconds);
    }

    /// Runs until something is so of what a player is told.
    pub(super) fn until(
        &mut self,
        what: &str,
        seat: usize,
        seconds: f64,
        mut is_so: impl FnMut(&PlayerStatus) -> bool,
    ) -> Result<f64, String> {
        let done = self.table.until(what, seconds, |table| {
            let shared = lock(&table.seats[seat].shared);
            shared.status.as_ref().is_some_and(&mut is_so)
        });
        done.map_err(|error| {
            let told = self.status(seat);
            format!(
                "{error}: {:?}, {:?}, {:?}, {:?}",
                told.activity, told.prompt, told.panel, told.scenario_text
            )
        })
    }

    /// Runs until a player does this.
    pub(super) fn doing(
        &mut self,
        what: &str,
        seat: usize,
        seconds: f64,
        activity: PlayerActivity,
    ) -> Result<f64, String> {
        self.until(what, seat, seconds, |told| told.activity == activity)
    }

    /// Walks a player to a place in metres east and north of the start.
    pub(super) fn walk(
        &mut self,
        seat: usize,
        to: (f64, f64),
        within_m: f64,
    ) -> Result<(), String> {
        let frame = self.table.frame;
        let walked = self.table.until("a walk", WALKS_S, |table| {
            let Some(own) = table.seats[seat].own(&frame) else {
                return false;
            };
            let (east, north) = (to.0 - own.0, to.1 - own.1);
            let mut shared = lock(&table.seats[seat].shared);
            let far_m = east.hypot(north);
            shared.input.heading_rad = east.atan2(north) as f32;
            shared.input.forward = match far_m {
                far_m if far_m <= within_m => 0.0,
                far_m if far_m <= within_m + 1.0 => 0.4,
                _ => 1.0,
            };
            far_m <= within_m
        });
        self.set(seat, |input| input.forward = 0.0);
        walked.map_err(|error| format!("{error}: to {to:?} from {:?}", self.at(seat)))?;
        self.run(0.6);
        Ok(())
    }

    /// Presses E.
    pub(super) fn press(&mut self, seat: usize) {
        self.set(seat, |input| input.use_presses += 1);
        self.run(0.8);
    }

    /// Presses E once it is said to do this.
    pub(super) fn uses(&mut self, seat: usize, offers: &str) -> Result<PlayerStatus, String> {
        self.until(offers, seat, OFFERED_S, |told| {
            told.prompt.ends_with(offers)
        })?;
        self.press(seat);
        Ok(self.status(seat))
    }

    /// Chooses the line of the open panel that has these words.
    pub(super) fn says(&mut self, seat: usize, words: &str) -> Result<PlayerStatus, String> {
        self.until(words, seat, ANSWER_S, |told| {
            choice_for(told, words).is_ok()
        })?;
        let choice = choice_for(&self.status(seat), words)?;
        Ok(self.choose(seat, choice))
    }

    /// Chooses a line of the open panel.
    pub(super) fn choose(&mut self, seat: usize, choice: u8) -> PlayerStatus {
        self.set(seat, |input| {
            input.choice = choice;
            input.choice_presses += 1;
        });
        self.run(0.8);
        self.status(seat)
    }
}
