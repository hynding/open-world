//! Days that are not like others: holidays, what is held on the beach at the weekend, and small
//! things that happen to people in the street.
//!
//! What there is follows from the date, the hour and the place, so that nothing of it has to be
//! kept: a session that is loaded again finds the same. Nobody sees anybody or anything of it
//! come or go.

mod beach;
mod finds;
pub(super) mod parade;
mod treats;

use super::offered::Sight;
use super::town::festive::beside;
use super::{PlayServer, Player};
use crate::play::GroundTiles;
use crate::{ServerContext, spawn_replicated};
use ow_agents::{BeachRules, Cause, FindRules, Holiday, HolidayRules, MarchRules};
use ow_character::Mode;
use ow_entity::{Entity, World};
use ow_geo::Geodetic;
use ow_math::{DVec3, SeededRng, Transform, Vec3};
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_session::{Appearance, Dents, StandIn};

/// How often it is looked over what is to be put out, in ticks.
const LOOK_EVERY_TICKS: u64 = 30;
/// How near a player something is put out, how near it may be to somebody who would see that,
/// and how far off it is taken away, in metres.
pub(super) const APPEAR_WITHIN_M: f64 = 170.0;
pub(super) const SEEN_WITHIN_M: f64 = 60.0;
pub(super) const VANISH_BEYOND_M: f64 = 230.0;
/// How long what somebody says is shown, in seconds.
const TOLD_FOR_S: f64 = 6.0;
/// The farthest a player may be above or under something and still reach it, in metres.
const LEVEL_WITHIN_M: f64 = 2.0;
/// Mixed into the session's seed for what happens to people in the street.
const FINDS_SALT: u64 = 0x6C6F_7374_2061_6E64;

/// What there is of these days in a session, kept as a resource of the server's world for checks
/// and tools to read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct OccasionWatch {
    /// The number of the holiday that houses are dressed up for, 0 for none.
    pub holiday: u8,
    /// Where people clean the beach, and which way the sea is from there, in radians.
    pub clean_ups: Vec<(Geodetic, f64)>,
    /// The litter that still lies there.
    pub litter: Vec<Geodetic>,
    /// How many pieces players have brought to a tent.
    pub handed_in: u32,
    /// Where people marry, and which way the sea is from there, in radians.
    pub weddings: Vec<(Geodetic, f64)>,
    /// How many are at a wedding, and how many of them dance.
    pub guests: (usize, usize),
    /// How many times a player has wished a couple well.
    pub wished: u32,
    /// Where those are who go from door to door.
    pub trick_or_treaters: Vec<Geodetic>,
    /// The doors near a player where there are sweets tonight.
    pub treat_doors: Vec<Geodetic>,
    /// How many times a player was given some.
    pub treats: u32,
    /// Where those are who go in a parade, and how many stand and watch it.
    pub marching: Vec<Geodetic>,
    /// How many stand and watch it.
    pub watching: usize,
    /// What those who go there want, if it is no parade.
    pub march_for: Option<Cause>,
    /// How many times a player has asked one of them what it is about, and has gone with them
    /// for long enough to be thanked.
    pub march_asked: u32,
    /// The same of those who were thanked.
    pub marched_along: u32,
    /// The wallets that lie in the street, and whose they are.
    pub wallets: Vec<(Geodetic, u64)>,
    /// Where those are whose wallets players have with them.
    pub losers: Vec<Geodetic>,
    /// How many wallets players have given back, and how many they have kept.
    pub given_back: (u32, u32),
    /// Where dogs are that have run off, and where whoever looks for each is.
    pub lost_dogs: Vec<(Geodetic, Geodetic)>,
    /// How many of them players have brought back.
    pub dogs_brought: u32,
}

/// Everything there is of such days.
pub(super) struct Occasions {
    pub(super) holiday: HolidayRules,
    pub(super) beach: BeachRules,
    pub(super) finds: FindRules,
    pub(super) march: MarchRules,
    ticks: u64,
    held: beach::Held,
    treats: treats::Treats,
    parade: parade::Marching,
    lost: finds::Lost,
    watch: OccasionWatch,
}

impl Occasions {
    /// Lets go of what was kept of a player who has left.
    pub(super) fn forget(&mut self, peer: PeerId) {
        self.held.forget(peer);
    }

    pub(super) fn new(
        (holiday, beach, finds, march): (HolidayRules, BeachRules, FindRules, MarchRules),
        seed: u64,
    ) -> Self {
        Self {
            holiday,
            beach,
            finds,
            march,
            ticks: 0,
            held: beach::Held::default(),
            treats: treats::Treats::default(),
            parade: parade::Marching::default(),
            lost: finds::Lost::new(SeededRng::new(seed ^ FINDS_SALT)),
            watch: OccasionWatch::default(),
        }
    }
}

/// A figure that goes where it is told.
pub(super) struct Figure {
    pub(super) entity: Entity,
    kind: StandIn,
    pub(super) place: Geodetic,
    pub(super) heading_rad: f64,
}

impl Figure {
    pub(super) fn new(
        world: &mut World,
        (kind, size, color): (StandIn, Vec3, [f32; 4]),
        (place, heading_rad): (Geodetic, f64),
    ) -> Self {
        let look = Appearance::Figure {
            kind,
            size,
            color,
            ground_drop: 0.0,
            dents: Dents::NONE,
        };
        let at = PlayServer::person_transform(place, heading_rad);
        Self {
            entity: spawn_replicated(world, at, look).0,
            kind,
            place,
            heading_rad,
        }
    }

    /// Puts it on the ground at a place whose height is about right, unless it is there.
    pub(super) fn goes(
        &mut self,
        at: Geodetic,
        heading_rad: f64,
        ground: &GroundTiles,
        world: &mut World,
    ) {
        let near_m = self.place.height_m;
        let height_m = ground
            .surface_m(at.latitude_rad, at.longitude_rad, near_m)
            .unwrap_or(near_m);
        let place = Geodetic { height_m, ..at };
        if (place, heading_rad) == (self.place, self.heading_rad) {
            return;
        }
        (self.place, self.heading_rad) = (place, heading_rad);
        if let Some(transform) = world.get_mut::<Transform>(self.entity) {
            *transform = PlayServer::person_transform(place, heading_rad);
        }
    }

    /// Puts it at a place as high as that is, turned as given.
    pub(super) fn is_at(&mut self, at: Geodetic, heading_rad: f64, world: &mut World) {
        if (at, heading_rad) == (self.place, self.heading_rad) {
            return;
        }
        (self.place, self.heading_rad) = (at, heading_rad);
        if let Some(transform) = world.get_mut::<Transform>(self.entity) {
            *transform = PlayServer::person_transform(at, heading_rad);
        }
    }

    /// Has it hold itself in another way.
    pub(super) fn becomes(&mut self, kind: StandIn, world: &mut World) {
        if self.kind == kind {
            return;
        }
        self.kind = kind;
        if let Some(Appearance::Figure { kind: shown, .. }) =
            world.get_mut::<Appearance>(self.entity)
        {
            *shown = kind;
        }
    }
}

/// A place so far to the right and ahead of another that faces a way, at its height, in metres.
pub(super) fn from_there(at: Geodetic, faces_rad: f64, (right_m, ahead_m): (f64, f64)) -> Geodetic {
    let (sin, cos) = faces_rad.sin_cos();
    beside(
        at,
        cos * right_m + sin * ahead_m,
        cos * ahead_m - sin * right_m,
    )
}

/// How far the nearest of some players is from a place, in metres.
pub(super) fn nearest_m(players: &[DVec3], at: DVec3) -> f64 {
    let away = players.iter().map(|player| player.distance(at));
    away.fold(f64::MAX, f64::min)
}

/// Whether a place is within reach.
pub(super) fn is_in_reach(player: &Player, at: Geodetic, reach_m: f64) -> bool {
    let (away_m, up_m) = super::town::apart(player.place, at);
    away_m < reach_m && up_m.abs() < LEVEL_WITHIN_M
}

/// What a press of the use control would do about one of these.
#[derive(Debug, Clone, PartialEq)]
enum Offer {
    /// Pick a piece of litter up.
    PickUp(beach::LitterAt),
    /// Hand litter in at a tent, or hear what is done there.
    HandIn((i64, i64)),
    /// Wish a couple well.
    Wish((i64, i64)),
    /// Say "trick or treat" at the door of a building.
    Treat(u64),
    /// Pick a wallet up.
    TakeWallet,
    /// Give a wallet back to whoever lost it.
    GiveWallet,
    /// Read the tag of a dog.
    TakeDog,
    /// Ask somebody who marches what it is about.
    AskMarch(Cause),
}

impl PlayServer {
    /// One tick of the days that are not like others.
    pub(super) fn step_occasions(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        self.occasions.ticks += 1;
        if self.occasions.ticks % LOOK_EVERY_TICKS == 1 {
            let players = self.watchers();
            self.look_at_the_beach(&players, context);
            self.look_for_treats(&players, context);
            self.look_for_parade(&players, context);
            self.look_for_finds(&players, context);
        }
        self.beach_goes_on(context);
        self.treats_go_on(context);
        self.parade_goes_on(dt, context);
        self.finds_go_on(dt, context);
        self.note_occasions(context);
    }

    /// The number of the holiday houses are dressed up for now, 0 for none, and the share of
    /// them that are.
    pub(super) fn dressed_for(&self, seconds: f64) -> (u8, f32) {
        let now = self.occasions.holiday.now(self.local_hours(seconds));
        now.map_or((0, 0.0), |(holiday, _)| {
            let share = self.occasions.holiday.house_share.clamp(0.0, 1.0);
            (holiday.number(), share as f32)
        })
    }

    /// Whether there is a parade at a moment, where the weather lets this share of people out
    /// of doors.
    fn has_parade(&self, seconds: f64, outdoors: f64) -> bool {
        self.occasions
            .holiday
            .has_parade(self.local_hours(seconds), outdoors)
    }

    /// What the use control would do for a player about one of these, if anything.
    fn occasion_offer(&self, peer: PeerId, player: &Player) -> Option<Offer> {
        let is_free = player.driving.is_none()
            && player.riding.is_none()
            && player.air.is_none()
            && player.character.mode == Mode::OnFoot
            && player.character.is_alive();
        if !is_free {
            return None;
        }
        self.find_offer(peer, player)
            .or_else(|| self.march_offer(player))
            .or_else(|| self.beach_offer(peer, player))
            .or_else(|| self.treat_offer(peer, player))
    }

    /// What the use control would do about one of these, in words.
    pub(super) fn occasion_prompt(&self, peer: PeerId, player: &Player) -> Option<String> {
        let offer = self.occasion_offer(peer, player)?;
        Some(match offer {
            Offer::PickUp(_) => "Press E to pick up the litter".to_owned(),
            Offer::HandIn(_) => self.hand_in_prompt(peer),
            Offer::Wish(_) => "Press E to wish them well".to_owned(),
            Offer::Treat(_) => "Press E to say trick or treat".to_owned(),
            Offer::TakeWallet => "Press E to pick up the wallet".to_owned(),
            Offer::GiveWallet => self.wallet_prompt(peer)?,
            Offer::TakeDog => "Press E to read the tag on the dog's collar".to_owned(),
            Offer::AskMarch(_) => "Press E to ask what the march is about".to_owned(),
        })
    }

    /// What or whom those words are about.
    pub(super) fn occasion_sight(&self, peer: PeerId, player: &Player) -> Option<Sight> {
        match self.occasion_offer(peer, player)? {
            Offer::PickUp(at) => self.litter_sight(at),
            Offer::Wish(cell) => self.couple_sight(cell),
            offer @ (Offer::TakeWallet | Offer::GiveWallet | Offer::TakeDog) => {
                self.find_sight(peer, &offer)
            }
            Offer::HandIn(_) | Offer::Treat(_) | Offer::AskMarch(_) => None,
        }
    }

    /// The use control about one of these. Returns whether the press was used up.
    pub(super) fn use_occasion(&mut self, peer: PeerId, context: &mut ServerContext<'_>) -> bool {
        let Some(player) = self.players.get(&peer) else {
            return false;
        };
        let Some(offer) = self.occasion_offer(peer, player) else {
            return false;
        };
        let seconds = context.clock.simulated_seconds();
        let said = match offer {
            Offer::PickUp(litter) => self.pick_litter_up(peer, litter, context),
            Offer::HandIn(site) => self.hand_litter_in(peer, site),
            Offer::Wish(site) => self.wish_well(peer, site),
            Offer::Treat(building) => self.take_treat(peer, building, seconds),
            Offer::TakeWallet => self.take_wallet(peer, context),
            Offer::GiveWallet => self.give_wallet(peer),
            Offer::TakeDog => self.take_dog(peer),
            Offer::AskMarch(cause) => {
                self.occasions.watch.march_asked += 1;
                cause.words().to_owned()
            }
        };
        self.tell_of_occasion(peer, said, context);
        true
    }

    /// Says something to a player, and to the log.
    pub(super) fn tell_of_occasion(
        &mut self,
        peer: PeerId,
        said: String,
        context: &mut ServerContext<'_>,
    ) {
        let until_s = context.clock.simulated_seconds() + TOLD_FOR_S;
        context
            .ports
            .telemetry
            .log(Severity::Info, "play", &format!("a player is told: {said}"));
        if let Some(player) = self.players.get_mut(&peer) {
            player.said = Some((said, until_s));
        }
    }

    /// Writes down where something begins that is put out for one of these days.
    pub(super) fn log_occasion(what: &str, at: Geodetic, context: &mut ServerContext<'_>) {
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!(
                "{what} at {:.6}, {:.6}",
                at.latitude_deg(),
                at.longitude_deg()
            ),
        );
    }

    fn note_occasions(&mut self, context: &mut ServerContext<'_>) {
        let holiday = self.dressed_for(context.clock.simulated_seconds()).0;
        self.occasions.watch.holiday = holiday;
        self.note_beach();
        self.occasions.watch.trick_or_treaters = self.occasions.treats.places().collect();
        self.occasions.watch.marching = self.occasions.parade.places().collect();
        self.occasions.watch.watching = self.occasions.parade.watching();
        self.occasions.watch.march_for = self.occasions.parade.cause();
        self.note_finds();
        context.world.insert_resource(self.occasions.watch.clone());
    }

    /// Whether it is the evening on which children go from door to door at a place, in
    /// Earth-centred metres.
    fn has_treats(&self, seconds: f64, at: DVec3) -> bool {
        let outdoors = self.weather_near(at).outdoor_share();
        self.occasions
            .holiday
            .has_treats(self.local_hours(seconds), outdoors)
    }

    /// Whether the house of a building is dressed up for a holiday.
    fn is_dressed(&self, holiday: Holiday, building: u64, seconds: f64) -> bool {
        let (now, share) = self.dressed_for(seconds);
        now == holiday.number() && HolidayRules::is_decorated(f64::from(share), building)
    }
}
