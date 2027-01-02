//! Striking, blocking, being hurt, mending and first aid.
//!
//! A player on foot strikes whoever stands just in front of them and holds
//! a guard up. A blow hurts one region of the body: sore legs limp, sore
//! arms strike weaker, and a head or a chest hurt enough puts someone on
//! the ground for a while. Most people run from a blow; a bold few strike
//! back. What hurts mends by itself, and sooner with food or first aid,
//! which can be given to someone who is down. Nobody dies of a blow, nobody
//! bleeds, and players cannot hurt each other unless the rules let them.
//! All of it is in the `strike` rules; how a body is hurt is `ow_bodies`.

use super::knock::PUSHED_HIGH;
use super::{Person, Town, apart, given, offset};
use crate::ServerContext;
use crate::play::GroundTiles;
use crate::play::server::PlayServer;
use crate::play::server::ragdoll::Fall;
use ow_agents::{Composure, ConflictRules, Deed, Offence, Thrown};
use ow_bodies::{Bout, Injuries, Region, StrikeRules, landed};
use ow_character::Mode;
use ow_entity::World;
use ow_geo::{Geodetic, LocalFrame};
use ow_inventory::WornAt;
use ow_math::{DVec3, SeededRng, hypot, wrap_angle};
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_session::{Appearance, PlayerInput, StandIn};
use ow_sound::NoiseKind;

/// How far above and below someone's feet a blow of theirs reaches the feet
/// of another, in metres.
const REACH_UP_DOWN_M: f64 = 1.2;
/// How far to either side of where they face a guard covers, in radians.
const GUARD_COVERS_RAD: f64 = 1.2;
/// The share of the wait between two blows for which someone who is not a
/// player keeps their guard up.
const OTHERS_GUARD_SHARE: f64 = 0.4;
/// How near whoever they fight someone comes, as a share of their reach.
const COMES_WITHIN_SHARE: f64 = 0.8;
/// Someone farther than this from whoever struck them lets them go, in
/// metres.
const LETS_GO_M: f64 = 15.0;
/// How long a player is told about a blow, in seconds.
const TOLD_FOR_S: f64 = 4.0;
/// How near someone on the ground a player must be to help them, in metres.
const HELP_REACH_M: f64 = 2.2;
/// What the catalogue calls a first aid kit.
const FIRST_AID_KIT: &str = "first-aid-kit";
/// Mixed into the numbers drawn for where blows land.
const BLOWS_SEED: u64 = 0x0062_6c6f_7773;

/// How someone stands in a fight: what hurts, and their blows and guard.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(in crate::play::server) struct Fighter {
    pub(in crate::play::server) injuries: Injuries,
    pub(in crate::play::server) bout: Bout,
}

impl Fighter {
    /// How they are drawn on their feet.
    pub(in crate::play::server) fn figure(&self, rules: &StrikeRules) -> StandIn {
        if self.bout.is_guarding() {
            StandIn::Guarding
        } else if self.bout.is_striking(rules) {
            StandIn::Striking
        } else {
            StandIn::Person
        }
    }

    /// The share of their usual speed they can move at, 0 to 1.
    pub(in crate::play::server) fn pace(&self, rules: &StrikeRules) -> f64 {
        let guard = if self.bout.is_guarding() {
            rules.guard_pace.clamp(0.0, 1.0)
        } else {
            1.0
        };
        self.injuries.pace(rules) * guard
    }

    /// Takes a blow from someone at `from`, facing `facing_rad` themselves
    /// at `at`. Returns where it landed and whether it was blocked.
    /// What they wear takes the share `guards` gives of a blow to a region.
    fn takes(
        &mut self,
        blow: &Blow,
        at: Geodetic,
        facing_rad: f64,
        guards: impl Fn(Region) -> f64,
        rules: &StrikeRules,
    ) -> Hit {
        let (east, north) = way_to(at, blow.from);
        let faces = wrap_angle(east.atan2(north) - facing_rad).abs() <= GUARD_COVERS_RAD;
        let blocked = faces && self.bout.is_guarding();
        let (region, share) = landed(blow.roll, blow.low, blow.strength, blocked, rules);
        let share = share * (1.0 - guards(region).clamp(0.0, 1.0));
        self.injuries.harm(region, share);
        Hit {
            region,
            share,
            blocked,
        }
    }
}

/// A blow as it lands.
pub(super) struct Blow {
    pub(super) from: Geodetic,
    pub(super) heading_rad: f64,
    pub(super) low: bool,
    /// The striker's share of their usual strength, 0 to 1.
    pub(super) strength: f64,
    pub(super) roll: f64,
}

/// What a blow did.
pub(super) struct Hit {
    pub(super) region: Region,
    pub(super) share: f64,
    pub(super) blocked: bool,
}

/// What someone answers to: which way it came from, what the law makes of
/// it, and what the player did, as a sentence says it.
pub(super) struct Dealt {
    /// The compass direction it went, in radians.
    pub(super) heading_rad: f64,
    /// How many times as bad as a plain blow it is to the law.
    pub(super) times: f64,
    pub(super) did: &'static str,
}

/// What has come of blows in a session, kept as a resource of the server's
/// world for checks and tools to read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct StrikeWatch {
    /// How many blows of players have landed on someone.
    pub landed: u32,
    /// How many blows have landed on players.
    pub taken: u32,
    /// How many blows were stopped by a guard.
    pub blocked: u32,
    /// How many times someone was put on the ground by a blow, players
    /// included.
    pub floored: u32,
    /// How many people are striking back now.
    pub fighting: usize,
    /// How many people hurt somewhere are about.
    pub hurt: usize,
    /// How many times someone has been given first aid or a hand up.
    pub helped: u32,
    /// Where the people who would strike back are.
    pub bold: Vec<Geodetic>,
}

/// The way over the ground from one place to another, in metres east and
/// north.
fn way_to(from: Geodetic, to: Geodetic) -> (f64, f64) {
    let there = LocalFrame::at(from).to_local(to.to_ecef());
    (there.x, -there.z)
}

/// Whether a blow from `from` towards `heading_rad` reaches someone at `at`,
/// and how far off they are, in metres.
fn reaches(from: Geodetic, heading_rad: f64, at: Geodetic, rules: &StrikeRules) -> Option<f64> {
    let (over_m, up_m) = apart(from, at);
    let (east, north) = way_to(from, at);
    let aside = wrap_angle(east.atan2(north) - heading_rad).abs();
    (over_m <= rules.reach_m && up_m.abs() <= REACH_UP_DOWN_M && aside <= rules.arc_rad)
        .then_some(over_m)
}

/// How a blow that puts someone down sends them.
fn sent_back(at: Geodetic, heading_rad: f64, facing_rad: f64, rules: &StrikeRules) -> Fall {
    let way = DVec3::new(heading_rad.sin(), 0.0, -heading_rad.cos());
    Fall {
        velocity: LocalFrame::at(at).direction_to_world(way).as_vec3()
            * rules.sends_m_s.max(0.0) as f32,
        topple: PUSHED_HIGH,
        facing_rad,
    }
}

impl Person {
    /// Whether they strike back when they are struck.
    pub(super) fn is_bold(&self, rules: &StrikeRules) -> bool {
        self.identity.traits.boldness > rules.stands_ground_above
    }

    /// Goes down from a blow that sent them towards `heading_rad`.
    fn is_floored(&mut self, heading_rad: f64, conflict: &ConflictRules, rules: &StrikeRules) {
        let (east, north) = self.local();
        self.composure = Composure::Down {
            left_s: rules.out_seconds.max(0.0),
        };
        self.fall = Some(sent_back(self.place, heading_rad, self.heading_rad, rules));
        self.thrown = Some(Thrown::pushed(
            (east, north, self.place.height_m),
            heading_rad,
            conflict,
        ));
        self.heading_rad = heading_rad;
        self.fighter.injuries.come_round(rules);
        self.fighter.bout.call_off();
        self.foe = None;
    }

    /// Goes after whoever struck them and squares up to them for a tick.
    /// Returns a blow of theirs that lands now, if one does.
    fn fights(
        &mut self,
        foe: Geodetic,
        dt: f64,
        ground: &GroundTiles,
        rules: &StrikeRules,
    ) -> bool {
        let (east, north) = way_to(self.place, foe);
        let left = hypot(east, north);
        self.heading_rad = east.atan2(north);
        let wanted = rules.reach_m * COMES_WITHIN_SHARE;
        let bout = &mut self.fighter.bout;
        let lands = bout.pass(dt, rules);
        if left > wanted {
            let pace = self.fighter.injuries.pace(rules);
            let step = (rules.comes_at_m_s.max(0.0) * pace * dt).min(left - wanted);
            let mut place = offset(
                &LocalFrame::at(self.place),
                east / left * step,
                north / left * step,
                self.place.height_m,
            );
            if let Some(height) =
                ground.surface_m(place.latitude_rad, place.longitude_rad, place.height_m)
            {
                place.height_m = height;
            }
            self.place = place;
            bout.set_guard(false, rules);
        } else if !bout.begin(rules.others_every_s, rules) {
            let guards = bout.waited(rules.others_every_s) < OTHERS_GUARD_SHARE;
            bout.set_guard(guards && !bout.is_striking(rules), rules);
        }
        lands
    }

    /// Draws them with their arms as they hold them.
    pub(super) fn draw_arms(&self, rules: &StrikeRules, world: &mut World) {
        if self.ragdoll.is_some() {
            return;
        }
        let wanted = if self.composure.is_held() {
            // Struggling.
            StandIn::Guarding
        } else if self.plays() {
            StandIn::Strumming
        } else if self.dances() {
            StandIn::Dancing
        } else if self.leads_tour() && self.composure == Composure::Calm {
            // With a flag, for the others to see them by.
            StandIn::BearingFlag
        } else if let Some(gesture) = self.gestures().filter(|_| !self.sits()) {
            gesture
        } else if self.films() {
            StandIn::Filming
        } else if self.sits() {
            StandIn::Sitting
        } else {
            self.fighter.figure(rules)
        };
        if let Some(Appearance::Figure { kind, .. }) = world.get_mut::<Appearance>(self.entity)
            && *kind != wanted
        {
            *kind = wanted;
        }
    }
}

impl Town {
    /// The person on the ground nearest a place and within reach of a hand.
    fn fallen_near(&self, place: Geodetic) -> Option<usize> {
        self.people
            .iter()
            .enumerate()
            .filter(|(_, person)| person.composure.is_flat())
            .map(|(index, person)| (index, apart(place, person.place)))
            .filter(|(_, (over_m, up_m))| *over_m <= HELP_REACH_M && up_m.abs() <= REACH_UP_DOWN_M)
            .min_by(|a, b| a.1.0.total_cmp(&b.1.0))
            .map(|(index, _)| index)
    }

    /// Whom a player's blow reaches, as things stood at the tick `seen`.
    fn struck_by(
        &self,
        from: Geodetic,
        heading_rad: f64,
        seen: u64,
        rules: &StrikeRules,
    ) -> Option<usize> {
        self.people
            .iter()
            .enumerate()
            .filter(|(_, person)| person.composure.can_be_knocked())
            .filter_map(|(index, person)| {
                let stood = person.trail.at(seen).unwrap_or(person.place);
                Some((index, reaches(from, heading_rad, stood, rules)?))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(index, _)| index)
    }
}

impl PlayServer {
    /// Whether a player is on their feet with their hands free.
    pub(in crate::play::server) fn has_hands_free(player: &super::Player) -> bool {
        player.driving.is_none()
            && player.riding.is_none()
            && player.air.is_none()
            && !player.is_carried()
            && player.character.mode == Mode::OnFoot
            && player.character.is_alive()
            && !player.composure.is_down()
    }

    /// The strike control: a player on their feet turns to where they look,
    /// `heading_rad`, and begins a blow. Returns whether they did.
    pub(in crate::play::server) fn strike_pressed(
        &mut self,
        peer: PeerId,
        heading_rad: f64,
    ) -> bool {
        let rules = self.town.strike;
        if let Some(player) = self.players.get_mut(&peer)
            && Self::has_hands_free(player)
            && player.holds.is_none()
            && player.fighter.bout.begin(
                rules.every_s * player.inventory.swing(&self.town.catalogue).wait_times,
                &rules,
            )
        {
            player.character.facing_rad = heading_rad;
            player.character.leaves_cover();
            return true;
        }
        false
    }

    /// A number from 0 to 1 for where the next blow lands.
    pub(super) fn blow_roll(&mut self) -> f64 {
        self.town.blows += 1;
        SeededRng::new(BLOWS_SEED).fork(self.town.blows).next_f64()
    }

    /// One tick of blows, guards, sore bodies and mending. `asks` is what
    /// a player asks for, if anything has been heard of them.
    pub(in crate::play::server) fn step_brawl(
        &mut self,
        asks: impl Fn(PeerId) -> Option<PlayerInput>,
        dt: f64,
        context: &mut ServerContext<'_>,
    ) {
        let rules = self.town.strike;
        let peers: Vec<PeerId> = self.players.keys().copied().collect();
        let mut blows = Vec::new();
        for peer in &peers {
            let ask = asks(*peer).unwrap_or_default();
            let Some(player) = self.players.get_mut(peer) else {
                continue;
            };
            player.fighter.injuries.pass(dt, &rules);
            if !Self::has_hands_free(player) {
                player.fighter.bout.call_off();
                continue;
            }
            let lands = player.fighter.bout.pass(dt, &rules);
            // Whoever has hold of someone has no hands for a guard.
            let holds = player.holds.is_some();
            player.keeps_hold = holds && ask.guard;
            player
                .fighter
                .bout
                .set_guard(ask.guard && !holds && player.lifts.is_none(), &rules);
            if player.fighter.bout.is_guarding() || holds {
                // A guard or a grip faces where its holder looks.
                player.character.facing_rad = f64::from(ask.heading_rad);
                player.character.leaves_cover();
            }
            if lands {
                blows.push((*peer, ask.crouch, ask.seen_tick));
            }
        }
        for (peer, low, seen) in blows {
            self.player_strikes(peer, low, seen, context);
        }
        self.people_strike_back(dt, context);

        let mut watch = StrikeWatch {
            fighting: 0,
            hurt: 0,
            bold: Vec::new(),
            ..self.town.strike_watch.clone()
        };
        for person in &mut self.town.people {
            person.fighter.injuries.pass(dt, &rules);
            person.draw_arms(&rules, context.world);
            watch.fighting += usize::from(person.foe.is_some());
            watch.hurt += usize::from(person.fighter.injuries.any());
            if person.is_bold(&rules) && !person.composure.is_down() {
                watch.bold.push(person.place);
            }
        }
        self.town.strike_watch = watch.clone();
        context.world.insert_resource(watch);
    }

    /// A player's blow lands on whoever it reaches.
    fn player_strikes(
        &mut self,
        peer: PeerId,
        low: bool,
        seen: u64,
        context: &mut ServerContext<'_>,
    ) {
        let roll = self.blow_roll();
        if self.is_kept_from_harming(peer, context.clock.simulated_seconds()) {
            return;
        }
        let Some(player) = self.players.get(&peer) else {
            return;
        };
        // What is in the hand reaches farther and strikes harder.
        let swing = player.inventory.swing(&self.town.catalogue);
        let rules = StrikeRules {
            reach_m: self.town.strike.reach_m + swing.reach_m,
            harm: self.town.strike.harm * swing.harm_times,
            ..self.town.strike
        };
        let blow = Blow {
            from: player.place,
            heading_rad: player.character.facing_rad,
            low,
            strength: player.fighter.injuries.strength(&rules),
            roll,
        };
        let person_m = self
            .town
            .struck_by(blow.from, blow.heading_rad, seen, &rules)
            .and_then(|index| {
                Some((
                    index,
                    apart(blow.from, self.town.people.get(index)?.place).0,
                ))
            });
        // Another player, if the rules let players hurt each other.
        let other = self
            .players
            .iter()
            .filter(|(other, player)| {
                rules.players >= 0.5 && **other != peer && Self::has_hands_free(player)
            })
            .filter_map(|(other, player)| {
                let far = reaches(blow.from, blow.heading_rad, player.place, &rules)?;
                Some((*other, far))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((other, far)) = other
            && person_m.is_none_or(|(_, person_m)| far < person_m)
        {
            self.town.strike_watch.landed += 1;
            self.strike_player(other, &blow, "Another player", &rules, context);
            return;
        }
        let Some((index, _)) = person_m else {
            if self
                .beat_panel(peer, (blow.heading_rad, false), context)
                .is_none()
                && !self.strike_room(peer, blow.heading_rad, context)
            {
                self.strike_street(peer, blow.heading_rad, context);
            }
            return;
        };
        let Some(person) = self.town.people.get_mut(index) else {
            return;
        };
        let (at, facing_rad) = (person.place, person.heading_rad);
        if self.safety.covers(at) {
            return;
        }
        let hit = person.fighter.takes(&blow, at, facing_rad, |_| 0.0, &rules);
        self.noise.make(NoiseKind::Punch, at.to_ecef(), 0.0);
        let dealt = Dealt {
            heading_rad: blow.heading_rad,
            times: swing.harm_times.max(1.0),
            did: "struck",
        };
        self.person_answers(peer, index, &hit, &dealt, context);
    }

    /// Someone a player has struck, by hand or from afar, goes down, strikes
    /// back or runs, and the law hears of it.
    pub(super) fn person_answers(
        &mut self,
        peer: PeerId,
        index: usize,
        hit: &Hit,
        dealt: &Dealt,
        context: &mut ServerContext<'_>,
    ) {
        let rules = self.town.strike;
        let conflict = self.town.conflict;
        let Some(person) = self.town.people.get_mut(index) else {
            return;
        };
        let id = person.id;
        let name = given(&person.identity).to_owned();
        let at = person.place;
        let floored = person.fighter.injuries.floors(&rules);
        let mut fights = false;
        if floored {
            person.is_floored(dealt.heading_rad, &conflict, &rules);
        } else if person.composure.is_held() {
            // They can do neither.
        } else if person.is_bold(&rules) {
            person.composure = Composure::Fighting {
                left_s: rules.cools_after_s.max(0.0),
            };
            person.crossing = None;
            person.foe = Some(peer);
            fights = true;
        }
        self.note_deed(peer, id, Deed::Harmed);
        // Whoever does not strike back runs, and so do those who saw it.
        self.town.frighten(at, conflict.push_seen_within_m);
        let follows = if self.town.is_thief(id) {
            ""
        } else {
            self.offend_times(peer, Offence::Strike, dealt.times, context)
        };
        let watch = &mut self.town.strike_watch;
        watch.landed += 1;
        watch.blocked += u32::from(hit.blocked);
        watch.floored += u32::from(floored);
        let how = dealt.did;
        let did = if hit.blocked {
            format!("{name} blocked your blow.")
        } else if floored {
            format!("{name} is down, and will come round.")
        } else if fights {
            format!("You {how} {name}, who comes at you.")
        } else {
            format!("You {how} {name}, who runs.")
        };
        let now = context.clock.simulated_seconds();
        if let Some(player) = self.players.get_mut(&peer) {
            player.said = Some((format!("{did}{follows}"), now + TOLD_FOR_S));
        }
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!(
                "a player's blow landed on someone's {}{}",
                hit.region.name(),
                if hit.blocked {
                    ", blocked"
                } else if floored {
                    " and put them down"
                } else {
                    ""
                }
            ),
        );
    }

    /// Those who strike back come at whoever struck them.
    fn people_strike_back(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let rules = self.town.strike;
        let mut blows = Vec::new();
        for person in &mut self.town.people {
            let Some(peer) = person.foe else {
                continue;
            };
            let foe = self
                .players
                .get(&peer)
                .filter(|player| Self::has_hands_free(player))
                .map(|player| player.place)
                .filter(|place| apart(person.place, *place).0 <= LETS_GO_M);
            let Some(foe) = foe.filter(|_| person.composure.is_fighting()) else {
                // Enough: back to where they were going.
                person.foe = None;
                person.fighter.bout.call_off();
                if person.composure.is_fighting() {
                    person.composure = Composure::Returning;
                }
                continue;
            };
            let lands = person.fights(foe, dt, &self.ground, &rules);
            if let Some(shown) = context.world.get_mut::<ow_math::Transform>(person.entity) {
                *shown = Self::person_transform(person.place, person.heading_rad);
            }
            if lands && reaches(person.place, person.heading_rad, foe, &rules).is_some() {
                blows.push((
                    peer,
                    given(&person.identity).to_owned(),
                    person.place,
                    person.heading_rad,
                    person.fighter.injuries.strength(&rules),
                ));
            }
        }
        // Whoever an officer holds cannot answer, and the officer lets nobody at them.
        blows.retain(|(peer, ..)| !self.is_held_by_police(*peer));
        for (peer, name, from, heading_rad, strength) in blows {
            let blow = Blow {
                from,
                heading_rad,
                low: false,
                strength,
                roll: self.blow_roll(),
            };
            self.strike_player(peer, &blow, &name, &rules, context);
        }
    }

    /// A blow lands on a player.
    pub(super) fn strike_player(
        &mut self,
        peer: PeerId,
        blow: &Blow,
        by: &str,
        rules: &StrikeRules,
        context: &mut ServerContext<'_>,
    ) {
        let usual_harm = self.town.strike.harm;
        let at = self.players.get(&peer).map(|player| player.place);
        if at.is_some_and(|at| self.safety.covers(at)) {
            return;
        }
        let full = self.character_rules.health;
        let Some(player) = self.players.get_mut(&peer) else {
            return;
        };
        let facing_rad = player.character.facing_rad;
        let (inventory, catalogue) = (&player.inventory, &self.town.catalogue);
        let guards = |region| inventory.guards(worn_over(region), catalogue);
        let hit = player
            .fighter
            .takes(blow, player.place, facing_rad, guards, rules);
        self.noise
            .make(NoiseKind::Punch, player.place.to_ecef(), 0.0);
        // A blow never takes the last of anyone's health.
        let least = rules.health_least.clamp(0.0, 1.0) * full;
        let cost = rules.health_cost.max(0.0) * full * hit.share / usual_harm.max(1e-6);
        let left = (player.character.health - cost).max(least);
        player.character.health = player.character.health.min(left);
        let floored = player.fighter.injuries.floors(rules);
        if floored {
            player.composure = Composure::Down {
                left_s: rules.out_seconds.max(0.0),
            };
            player.fall = Some(sent_back(player.place, blow.heading_rad, facing_rad, rules));
            player.fighter.injuries.come_round(rules);
            player.fighter.bout.call_off();
        }
        let said = if hit.blocked {
            format!("You blocked a blow from {by}.")
        } else if floored {
            format!("{by} put you down. You will come round.")
        } else {
            format!("{by} struck you: your {}.", hurts(hit.region))
        };
        player.said = Some((said, context.clock.simulated_seconds() + TOLD_FOR_S));
        let watch = &mut self.town.strike_watch;
        watch.taken += 1;
        watch.blocked += u32::from(hit.blocked);
        watch.floored += u32::from(floored);
    }

    /// What the use control would do for someone on the ground, if anyone
    /// is within reach of a hand.
    pub(super) fn help_prompt(&self, player: &super::Player) -> Option<String> {
        let person = self.town.people.get(self.town.fallen_near(player.place)?)?;
        let name = given(&person.identity);
        Some(if player.inventory.count(FIRST_AID_KIT) > 0 {
            format!("Press E to give {name} first aid")
        } else {
            format!("Press E to help {name} up")
        })
    }

    /// Whether a player has a first aid kit with them and is beside someone on the ground, who
    /// then comes before whatever stands there to ride or to open.
    fn may_treat(&self, player: &super::Player) -> bool {
        player.is_on_own_feet()
            && player.inventory.count(FIRST_AID_KIT) > 0
            && self.town.fallen_near(player.place).is_some()
    }

    /// What such a player is told.
    pub(in crate::play::server) fn treat_prompt(&self, player: &super::Player) -> Option<String> {
        self.may_treat(player)
            .then(|| self.help_prompt(player))
            .flatten()
    }

    /// The use key of such a player. Returns whether it was for that.
    pub(in crate::play::server) fn treat(
        &mut self,
        peer: PeerId,
        context: &mut ServerContext<'_>,
    ) -> bool {
        let may = self.players.get(&peer).is_some_and(|p| self.may_treat(p));
        may && self.help_up(peer, context)
    }

    /// Helps whoever lies within reach: with a first aid kit what hurts is
    /// treated and the law thinks better of it; with bare hands they are
    /// only up sooner. Returns true when there was someone to help.
    pub(super) fn help_up(&mut self, peer: PeerId, context: &mut ServerContext<'_>) -> bool {
        let Some(player) = self.players.get_mut(&peer) else {
            return false;
        };
        let Some(index) = self.town.fallen_near(player.place) else {
            return false;
        };
        let Some(person) = self.town.people.get_mut(index) else {
            return false;
        };
        let name = given(&person.identity).to_owned();
        let treated = player
            .inventory
            .use_item(FIRST_AID_KIT, &self.town.catalogue)
            .is_ok();
        if treated {
            person.fighter.injuries.treat(1.0);
            player.attention.make_amends(self.town.law.first_aid_amends);
        }
        let (helped, at) = (person.id, person.place);
        person.composure = Composure::Down { left_s: 0.0 };
        player
            .regard
            .note(person.id, Deed::Helped, &self.town.regard);
        let said = if treated {
            format!("You gave {name} first aid. They are getting up.")
        } else {
            format!("You give {name} a hand up.")
        };
        let seconds = context.clock.simulated_seconds();
        player.said = Some((said, seconds + TOLD_FOR_S));
        (self.town).turn_to(ow_agents::Event::Rescue, at, &[helped], seconds);
        self.town.strike_watch.helped += 1;
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            if treated {
                "a player gave someone first aid"
            } else {
                "a player helped someone up"
            },
        );
        true
    }
}

/// Where what guards a region is worn.
fn worn_over(region: Region) -> WornAt {
    match region {
        Region::Head => WornAt::Head,
        Region::Torso | Region::Arms => WornAt::Body,
        Region::Legs => WornAt::Legs,
    }
}

/// How a region that hurts reads after "your".
fn hurts(region: Region) -> &'static str {
    match region {
        Region::Head => "head rings",
        Region::Torso => "chest aches",
        Region::Arms => "arms ache",
        Region::Legs => "legs ache",
    }
}
