//! Thieves: now and then somebody snatches a bag from whoever they pass near a player, and
//! runs. A player can catch them, by hand, with a net or in any other way that stops them;
//! then the bag lies in the street, and whoever was robbed waits to have it back.
//!
//! Stopping a thief is no offence, and nobody thinks the worse of a player for it. All of
//! it is in the `theft` rules.

use super::work::{roughly, way};
use super::{Composure, Person, Town, apart, given, offset};
use crate::play::server::{PlayServer, Player};
use crate::{ServerContext, spawn_replicated};
use ow_agents::{Deed, TheftRules};
use ow_entity::Entity;
use ow_geo::{Geodetic, LocalFrame};
use ow_inventory::money_text;
use ow_math::{SeededRng, Transform, Vec3};
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_props::Prop;
use ow_session::{Appearance, PrimitiveShape};

/// Mixed into the session's number for when bags are snatched.
const THEFT_SALT: u64 = 0x0074_6869_6566;
/// How often it is looked whether somebody passes somebody with a bag, in ticks.
const LOOKS_EVERY_TICKS: u64 = 15;
/// Somebody nearer than this sees the player and thinks better of it, in metres.
const TOO_NEAR_M: f64 = 5.0;
/// How long a thief runs on before it is looked at again, in seconds.
const RUNS_ON_S: f64 = 1.0;
/// How large a bag is, in metres, and its colour.
const BAG_SIZE_M: Vec3 = Vec3::new(0.32, 0.36, 0.14);
const BAG_COLOR: [f32; 4] = [0.33, 0.12, 0.05, 1.0];
/// How high and how far to the side of whoever carries it a bag is, in metres.
const CARRIED_AT_M: (f64, f64) = (0.75, 0.32);
/// How near a bag in the street a player is to pick it up, and how near whoever was robbed
/// to give it back, in metres.
const PICKS_UP_WITHIN_M: f64 = 2.0;
const GIVES_WITHIN_M: f64 = 2.5;
/// How far away players are told of it, in metres.
const TOLD_WITHIN_M: f64 = 160.0;
/// Where a snatched bag is.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Bag {
    /// The thief runs with it.
    Taken,
    /// It lies in the street.
    Lies(Geodetic),
    /// A player has it.
    With(PeerId),
}

/// A bag that was snatched.
struct Theft {
    thief: u64,
    robbed: u64,
    /// What whoever was robbed is called.
    name: String,
    /// The player it happened near.
    near: PeerId,
    bag: Bag,
    entity: Entity,
    /// How long ago it was, in seconds.
    since_s: f64,
}

/// The thieves of a session.
pub(super) struct Thieves {
    pub(super) rules: TheftRules,
    now: Option<Theft>,
    /// How long until the next, in seconds of play on foot, once that has been drawn.
    next_s: Option<f64>,
    watch: TheftWatch,
}

/// What has come of thieves in a session, kept as a resource of the server's world for
/// checks and tools to read.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct TheftWatch {
    /// How many bags have been snatched.
    pub snatched: u32,
    /// How many of them were brought back.
    pub brought_back: u32,
    /// Where the thief is who runs now.
    pub thief: Option<Geodetic>,
    /// Where the bag lies.
    pub bag: Option<Geodetic>,
    /// Where whoever was robbed waits.
    pub robbed: Option<Geodetic>,
}

impl Thieves {
    pub(super) fn new(rules: TheftRules) -> Self {
        Self {
            rules,
            now: None,
            next_s: None,
            watch: TheftWatch::default(),
        }
    }
}

impl Town {
    /// Whether somebody is a thief on the run, or after something that a mission has players
    /// keep whole, so that stopping them is no offence.
    pub(in crate::play::server) fn is_thief(&self, id: u64) -> bool {
        self.thief_on_the_run() == Some(id) || self.fair_game.contains(&id)
    }

    /// Whether somebody snatched the bag that is sought, whether or not they still have it.
    pub(super) fn has_stolen(&self, id: u64) -> bool {
        let theft = self.thieves.now.as_ref();
        theft.is_some_and(|theft| theft.thief == id)
    }

    /// The thief who runs now, by number.
    pub(super) fn thief_on_the_run(&self) -> Option<u64> {
        let theft = self.thieves.now.as_ref()?;
        (theft.bag == Bag::Taken).then_some(theft.thief)
    }

    /// Somebody who passes somebody else near one of `players`: the thief, whoever is
    /// robbed, and the player.
    fn passes_by(&self, players: &[(PeerId, Geodetic)]) -> Option<(u64, u64, PeerId)> {
        let rules = &self.thieves.rules;
        let (peer, about) = players.iter().find_map(|(peer, at)| {
            let about: Vec<&Person> = self
                .people
                .iter()
                .filter(|person| person.is_free())
                .filter(|person| {
                    let (over_m, up_m) = apart(*at, person.place);
                    (TOO_NEAR_M..rules.within_m).contains(&over_m) && up_m.abs() < TOO_NEAR_M
                })
                .collect();
            (about.len() > 1).then_some((*peer, about))
        })?;
        about.iter().enumerate().find_map(|(index, thief)| {
            let robbed = about
                .iter()
                .skip(index + 1)
                .find(|other| apart(thief.place, other.place).0 < rules.snatches_within_m)?;
            Some((thief.id, robbed.id, peer))
        })
    }
}

/// Where a bag is carried by somebody at a place who faces `heading_rad`.
fn carried(at: Geodetic, heading_rad: f64) -> Transform {
    let (up_m, aside_m) = CARRIED_AT_M;
    let frame = LocalFrame::at(at);
    let beside = offset(
        &frame,
        heading_rad.cos() * aside_m,
        -heading_rad.sin() * aside_m,
        at.height_m + up_m,
    );
    PlayServer::person_transform(beside, heading_rad)
}

impl PlayServer {
    /// What somebody is told of a snatched bag.
    pub(in crate::play::server) fn theft_prompt(
        &self,
        peer: PeerId,
        player: &Player,
    ) -> Option<String> {
        let theft = self.town.thieves.now.as_ref()?;
        let person = |id: u64| self.town.people.iter().find(|person| person.id == id);
        match theft.bag {
            Bag::Taken => {
                let (far_m, direction) = way(player.place, person(theft.thief)?.place);
                (far_m < TOLD_WITHIN_M)
                    .then(|| format!("Stop the thief: {} {direction}", roughly(far_m)))
            }
            Bag::Lies(at) => {
                let (far_m, direction) = way(player.place, at);
                (far_m < TOLD_WITHIN_M).then(|| {
                    let far = roughly(far_m);
                    format!("The bag of {} lies there: {far} {direction}", theft.name)
                })
            }
            Bag::With(holder) if holder == peer => {
                let (far_m, direction) = way(player.place, person(theft.robbed)?.place);
                let far = roughly(far_m);
                Some(format!("Bring {} the bag: {far} {direction}", theft.name))
            }
            Bag::With(_) => None,
        }
    }

    /// What a player is told who stands by a snatched bag.
    pub(super) fn bag_prompt(&self, player: &Player) -> Option<String> {
        let theft = self.town.thieves.now.as_ref()?;
        self.bag_in_reach(player)
            .then(|| format!("Press E to pick up the bag of {}", theft.name))
    }

    /// Whether a snatched bag lies within reach of a player.
    fn bag_in_reach(&self, player: &Player) -> bool {
        let theft = self.town.thieves.now.as_ref();
        theft.is_some_and(|theft| match theft.bag {
            Bag::Lies(at) => {
                Self::has_hands_free(player) && apart(player.place, at).0 < PICKS_UP_WITHIN_M
            }
            _ => false,
        })
    }

    /// Has a player pick up a snatched bag, if one lies within reach.
    pub(super) fn pick_up_bag(&mut self, peer: PeerId) -> bool {
        let is_near = self
            .players
            .get(&peer)
            .is_some_and(|player| self.bag_in_reach(player));
        if let Some(theft) = self.town.thieves.now.as_mut().filter(|_| is_near) {
            theft.bag = Bag::With(peer);
        }
        is_near
    }

    /// One tick of the thieves.
    pub(super) fn step_thieves(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        if let Some(theft) = self.town.thieves.now.take() {
            self.town.thieves.now = self.step_theft(theft, dt, context);
        } else if self.town.thieves.rules.enabled >= 0.5 {
            self.wait_for_a_thief(dt, context);
        }
        let place = |id: u64| {
            let mut people = self.town.people.iter();
            people
                .find(|person| person.id == id)
                .map(|person| person.place)
        };
        let theft = self.town.thieves.now.as_ref();
        let watch = TheftWatch {
            thief: theft
                .filter(|theft| theft.bag == Bag::Taken)
                .and_then(|theft| place(theft.thief)),
            bag: theft.and_then(|theft| match theft.bag {
                Bag::Lies(at) => Some(at),
                _ => None,
            }),
            robbed: theft.and_then(|theft| place(theft.robbed)),
            ..self.town.thieves.watch
        };
        self.town.thieves.watch = watch;
        context.world.insert_resource(watch);
    }

    /// Waits until the next bag is due and somebody passes somebody else near a player.
    fn wait_for_a_thief(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let on_foot: Vec<(PeerId, Geodetic)> = self
            .players
            .iter()
            .filter(|(_, player)| Self::has_hands_free(player))
            .map(|(peer, player)| (*peer, player.place))
            .collect();
        if on_foot.is_empty() {
            return;
        }
        let thieves = &mut self.town.thieves;
        let next_s = thieves.next_s.get_or_insert_with(|| {
            let mut rng = SeededRng::new(self.config.weather_seed ^ THEFT_SALT)
                .fork(u64::from(thieves.watch.snatched));
            thieves.rules.next_in_s(rng.next_f64())
        });
        *next_s -= dt;
        if *next_s > 0.0 || !context.clock.tick().0.is_multiple_of(LOOKS_EVERY_TICKS) {
            return;
        }
        let Some((thief, robbed, near)) = self.town.passes_by(&on_foot) else {
            return;
        };
        let mut name = String::new();
        let mut at = None;
        for person in &mut self.town.people {
            if person.id == robbed {
                person.waits_robbed(near);
                given(&person.identity).clone_into(&mut name);
                at = Some(person.place);
            } else if person.id == thief {
                person.composure = Composure::Fleeing { left_s: RUNS_ON_S };
            }
        }
        let Some(at) = at else {
            return;
        };
        if let Some(player) = self.players.get(&near).map(|player| player.place) {
            self.town.runs_from(thief, player);
        }
        let look = Appearance::Primitive {
            shape: PrimitiveShape::Prop(Prop::Handbag),
            size: BAG_SIZE_M,
            color: BAG_COLOR,
        };
        let (entity, _) = spawn_replicated(context.world, carried(at, 0.0), look);
        self.tell_near(at, &format!("{name}: Stop, thief! My bag!"), context);
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!(
                "a thief snatched a bag at {:.6}, {:.6}",
                at.latitude_deg(),
                at.longitude_deg()
            ),
        );
        self.town.thieves.next_s = None;
        self.town.thieves.watch.snatched += 1;
        self.town.thieves.now = Some(Theft {
            thief,
            robbed,
            name,
            near,
            bag: Bag::Taken,
            entity,
            since_s: 0.0,
        });
    }

    /// Ends the wait of whoever was robbed and takes the bag away.
    fn theft_is_over(&mut self, theft: &Theft, words: &str, context: &mut ServerContext<'_>) {
        context.world.despawn(theft.entity);
        let mut people = self.town.people.iter_mut();
        let Some(person) = people.find(|person| person.id == theft.robbed) else {
            return;
        };
        if person.is_with(theft.near) {
            person.is_let_go();
        }
        let at = person.place;
        if !words.is_empty() {
            self.tell_near(at, words, context);
        }
        context
            .ports
            .telemetry
            .log(Severity::Info, "play", "a snatched bag is no longer sought");
    }

    /// One tick of a snatched bag: what becomes of it.
    fn step_theft(
        &mut self,
        mut theft: Theft,
        dt: f64,
        context: &mut ServerContext<'_>,
    ) -> Option<Theft> {
        let rules = self.town.thieves.rules;
        theft.since_s += dt;
        let robbed = self.town.people.iter();
        let robbed = robbed
            .filter(|person| person.id == theft.robbed && person.is_with(theft.near))
            .map(|person| person.place)
            .next();
        let Some(robbed) = robbed else {
            // They have been taken away with their street, or nobody is near them any more.
            context.world.despawn(theft.entity);
            return None;
        };
        let mut shown = None;
        match theft.bag {
            Bag::Taken => {
                let mut people = self.town.people.iter_mut();
                let thief = people.find(|person| person.id == theft.thief);
                let away_m = |at: Geodetic| {
                    let far = self
                        .players
                        .values()
                        .map(|player| apart(player.place, at).0);
                    far.fold(f64::INFINITY, f64::min)
                };
                let Some(thief) = thief.filter(|thief| {
                    theft.since_s < rules.runs_s && away_m(thief.place) < rules.escapes_beyond_m
                }) else {
                    let words = format!("The thief has got away with the bag of {}.", theft.name);
                    self.theft_is_over(&theft, &words, context);
                    return None;
                };
                if thief.composure.is_down() || thief.composure.is_held() {
                    let at = thief.place;
                    let ground_m =
                        self.ground
                            .surface_m(at.latitude_rad, at.longitude_rad, at.height_m);
                    let at = Geodetic {
                        height_m: ground_m.unwrap_or(at.height_m),
                        ..at
                    };
                    theft.bag = Bag::Lies(at);
                    let mut lies = at;
                    lies.height_m += f64::from(BAG_SIZE_M.z) * 0.5;
                    let flat = ow_math::Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
                    let upright = Self::person_transform(lies, thief.heading_rad);
                    shown = Some(upright.with_rotation(upright.rotation * flat));
                    context.ports.telemetry.log(
                        Severity::Info,
                        "play",
                        "a thief was caught and dropped the bag",
                    );
                } else {
                    if matches!(
                        thief.composure,
                        Composure::Calm | Composure::Returning | Composure::Fleeing { .. }
                    ) {
                        thief.composure = Composure::Fleeing { left_s: RUNS_ON_S };
                    }
                    shown = Some(carried(thief.place, thief.heading_rad));
                }
            }
            Bag::Lies(_) | Bag::With(_) if theft.since_s > rules.waits_s.max(rules.runs_s) => {
                let words = format!("{} has given the bag up.", theft.name);
                self.theft_is_over(&theft, &words, context);
                return None;
            }
            Bag::Lies(_) => {}
            Bag::With(peer) => {
                let Some(player) = self.players.get_mut(&peer) else {
                    self.theft_is_over(&theft, "", context);
                    return None;
                };
                shown = Some(carried(player.place, player.character.facing_rad));
                if Self::has_hands_free(player) && apart(player.place, robbed).0 < GIVES_WITHIN_M {
                    let cents = rules.reward_cents();
                    player.inventory.money_cents += cents;
                    player
                        .regard
                        .note(theft.robbed, Deed::Helped, &self.town.regard);
                    let words = format!(
                        "{}: My bag! Thank you. Here is {}.",
                        theft.name,
                        money_text(cents)
                    );
                    self.theft_is_over(&theft, &words, context);
                    self.town.thieves.watch.brought_back += 1;
                    context.ports.telemetry.log(
                        Severity::Info,
                        "play",
                        "a player brought a snatched bag back",
                    );
                    return None;
                }
            }
        }
        if let (Some(shown), Some(transform)) =
            (shown, context.world.get_mut::<Transform>(theft.entity))
        {
            *transform = shown;
        }
        Some(theft)
    }
}
