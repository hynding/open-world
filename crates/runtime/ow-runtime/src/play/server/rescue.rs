//! Swimmers in trouble, and the lifeguard who swims out for them.
//!
//! Now and then, in daylight, a swimmer off the beach near a player can no longer
//! make it back and calls for help. A lifeguard comes running along the sand, swims
//! out, brings them in and looks after them until they are on their feet. A player
//! who swims out first can take hold of them and bring them in instead. Nobody
//! drowns. By day lifeguards stand at their posts and look out to sea, and the one who
//! comes is the one of the nearest post, which is empty until they are back.

use super::PlayServer;
use super::town::apart;
use crate::sea::sea_map;
use crate::{ServerContext, spawn_replicated};
use ow_character::Mode;
use ow_entity::{Entity, World};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, SeededRng, Transform};
use ow_ocean::RescueRules;
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_session::{Appearance, StandIn};
use ow_sky::sun_elevation_rad;
use ow_sound::NoiseKind;
use std::collections::BTreeMap;
use std::f64::consts::TAU;

/// The red of a lifeguard, and what the swimmer wears.
pub(super) const GUARD_COLOR: [f32; 4] = [0.72, 0.05, 0.04, 1.0];
const SWIMMER_COLOR: [f32; 4] = [0.08, 0.3, 0.55, 1.0];
/// How many places near a player are looked at for a rip current that a swimmer is caught in.
const RIP_TRIES: u32 = 60;
/// How far along the beach a lifeguard swims with someone in tow to be out of a rip, in
/// metres, and how fast that carries them out for it to be worth it, in metres per second.
const ASIDE_M: f64 = 26.0;
const ASIDE_FROM_M_S: f64 = 0.3;
/// How deep the water is where a swimmer gets into trouble, in metres.
const TROUBLE_DEPTH_M: (f64, f64) = (1.9, 7.0);
/// How far from dry sand that is, in metres.
const OUT_M: (f64, f64) = (24.0, 90.0);
/// How far apart the places looked at toward the shore are, in metres.
const LOOKED_EVERY_M: f64 = 6.0;
/// How many ways are looked for the shore, and how many places are tried.
const WAYS: u32 = 16;
const TRIES: u32 = 8;
/// How high over the sea sand is dry, in metres, and how much farther up the beach
/// someone is brought.
const DRY_M: f64 = 0.3;
const UP_THE_BEACH_M: f64 = 3.0;
/// How far everything stays from buildings and piers, in metres.
const CLEAR_M: f64 = 5.0;
/// From how deep people swim, in metres, and the share of their height that is
/// under the surface then.
pub(super) const SWIMS_FROM_M: f64 = 1.45;
pub(super) const SHARE_UNDER: f64 = 0.94;
/// In how much water a player who has someone in tow has brought them in, in metres.
const STANDS_IN_M: f64 = 1.0;
/// How near a lifeguard takes hold of a swimmer, how far behind they are towed, and
/// how near someone counts as there, in metres.
const REACHES_M: f64 = 1.3;
const TOWED_BEHIND_M: f64 = 1.0;
const THERE_M: f64 = 0.2;
/// How near a player can take hold of a swimmer, in metres, and how fast the
/// swimmer is pulled after them at most, in metres per second.
const HOLD_WITHIN_M: f64 = 2.6;
const PULLED_M_S: f64 = 4.0;
/// How far beside a swimmer on the sand the lifeguard kneels, in metres.
const KNEELS_BESIDE_M: f64 = 0.8;
/// How fast they walk off afterwards, in metres per second, for how long at most,
/// in seconds, and how far from every player they are gone, in metres.
const WALKS_M_S: f64 = 1.3;
const WALKS_FOR_S: f64 = 120.0;
const OUT_OF_SIGHT_M: f64 = 110.0;
/// How far from every player a swimmer in trouble is left behind, in metres.
const LEFT_BEHIND_M: f64 = 600.0;
/// How far off players are told of it, in metres, and how long, in seconds.
const TOLD_WITHIN_M: f64 = 200.0;
const TOLD_FOR_S: f64 = 7.0;
/// How high the sun has to be, in radians: there are no lifeguards at night.
const SUN_RAD: f64 = 0.05;
/// How near a player has to be for the lifeguards at their posts to be there, in metres.
const POSTS_WITHIN_M: f64 = 350.0;
/// How fast a lifeguard goes back to their post, in metres per second.
const JOGS_M_S: f64 = 2.6;
/// How often the dice are thrown, in ticks.
const EVERY_TICKS: u64 = 60;
/// Mixed into the seed of who gets into trouble.
const TROUBLE_SALT: u64 = 0x7265_7363_7565;

/// A request for a swimmer near a player to get into trouble, put in the server's
/// world as a resource by a tool or a check. It is taken on the next tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GetIntoTrouble;

/// What has come of swimmers in trouble, kept as a resource of the server's world
/// for checks and tools to read.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct RescueWatch {
    /// How many have got into trouble in this session.
    pub in_trouble: u32,
    /// How many a lifeguard brought in.
    pub by_lifeguard: u32,
    /// How many a player brought in.
    pub by_player: u32,
    /// How many were on their feet again.
    pub helped: u32,
    /// Where the swimmer is, while there is one.
    pub swimmer: Option<Geodetic>,
    /// Whether they are on the beach already.
    pub is_ashore: bool,
    /// Where the lifeguard is, once they have set out.
    pub lifeguard: Option<Geodetic>,
    /// How many lifeguards stand at their posts near players.
    pub at_posts: u32,
    /// How many set out from a post.
    pub from_posts: u32,
    /// How many swimmers a rip current had caught.
    pub in_rips: u32,
}

/// Someone who is shown and moves over the beach and through the water.
struct Walker {
    entity: Entity,
    /// East, and south as Z, of the landing, in metres.
    at: DVec3,
    heading_rad: f64,
}

/// How far a rescue has come.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Stage {
    /// The swimmer is out there. A player may have hold of them.
    Out { held_by: Option<PeerId> },
    /// The lifeguard has them in tow.
    Towed,
    /// They are on the sand, and have been looked after for so many seconds.
    Ashore(f64),
    /// They are well, and have been walking off for so many seconds.
    Well(f64),
}

/// A swimmer in trouble and who comes for them.
struct Rescue {
    /// A frame at the landing, the place on the beach nearest to them.
    frame: LocalFrame,
    /// The level unit direction out to sea.
    out: DVec3,
    /// Which way along the beach the lifeguard comes from, as a unit direction.
    along: DVec3,
    swimmer: Walker,
    guard: Option<Walker>,
    /// The number of the post the lifeguard came from, and where it is.
    post: Option<(usize, DVec3)>,
    /// Whether the lifeguard has come to the landing, from where it is straight on.
    at_landing: bool,
    /// The way the lifeguard goes round a rip current with someone in tow: the place beside it
    /// to swim to first, until they are there, and the place on the beach.
    aside: Option<DVec3>,
    lands_at: DVec3,
    since_s: f64,
    stage: Stage,
}

/// The rescue there is and what has come of others.
pub(super) struct Rescues {
    pub(super) rules: RescueRules,
    /// One at a time.
    now: Option<Rescue>,
    /// The lifeguards at their posts, by the number of the post.
    posts: BTreeMap<usize, Entity>,
    watch: RescueWatch,
}

impl Rescues {
    pub(super) fn new(rules: RescueRules) -> Self {
        Self {
            rules,
            now: None,
            posts: BTreeMap::new(),
            watch: RescueWatch::default(),
        }
    }
}

impl Walker {
    /// Goes toward a place for one step. Returns whether they are there.
    fn goes(&mut self, to: DVec3, step_m: f64) -> bool {
        let way = to - self.at;
        let left_m = way.length();
        if left_m <= THERE_M {
            return true;
        }
        self.at += way * (step_m / left_m).min(1.0);
        self.heading_rad = way.x.atan2(-way.z);
        false
    }

    fn faces(&mut self, to: DVec3) {
        let way = to - self.at;
        self.heading_rad = way.x.atan2(-way.z);
    }
}

/// Where a point of a frame is, at a height.
fn place_of(frame: &LocalFrame, at: DVec3, height_m: f64) -> Geodetic {
    let place = Geodetic::from_ecef(frame.to_world(DVec3::new(at.x, 0.0, at.z)));
    Geodetic::new(place.latitude_rad, place.longitude_rad, height_m)
}

impl PlayServer {
    /// How deep the sea is at a place, in metres; less than nothing over dry land.
    fn depth_at(&self, frame: &LocalFrame, at: DVec3) -> Option<f64> {
        let place = place_of(frame, at, 0.0);
        let floor_m = self
            .ground
            .height_m(place.latitude_rad, place.longitude_rad)?;
        Some(self.config.ocean.level_m() - floor_m)
    }

    /// One tick of whoever is in trouble out there and those who fetch them.
    pub(super) fn step_rescues(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let tick = context.clock.tick().0;
        let asked = context.world.remove_resource::<GetIntoTrouble>().is_some();
        if self.rescues.now.is_none() {
            let mut rng = SeededRng::new(self.config.weather_seed ^ TROUBLE_SALT).fork(tick);
            let is_due = tick.is_multiple_of(EVERY_TICKS)
                && rng.chance(self.rescues.rules.chance(dt * EVERY_TICKS as f64));
            if asked || (is_due && self.is_daylight(context)) {
                self.gets_into_trouble(&mut rng, context);
            }
        }
        if let Some(rescue) = self.rescues.now.take() {
            self.rescues.now = self.go_on_with_rescue(rescue, dt, context);
        }
        if tick.is_multiple_of(EVERY_TICKS) {
            self.man_posts(context);
        }
        let now = self.rescues.now.as_ref();
        let place = |walker: &Walker| {
            context
                .world
                .get::<Transform>(walker.entity)
                .map(|transform| Geodetic::from_ecef(transform.translation))
        };
        self.rescues.watch.swimmer = now.and_then(|rescue| place(&rescue.swimmer));
        self.rescues.watch.lifeguard = now.and_then(|rescue| rescue.guard.as_ref()).and_then(place);
        self.rescues.watch.is_ashore =
            now.is_some_and(|rescue| matches!(rescue.stage, Stage::Ashore(_) | Stage::Well(_)));
        context.world.insert_resource(self.rescues.watch);
    }

    /// How far the water carries somebody in `dt` seconds who swims in it at a place, in
    /// metres.
    fn carried_m(&self, frame: &LocalFrame, at: DVec3, dt: f64) -> DVec3 {
        let swims = |at: DVec3| self.depth_at(frame, at).is_some_and(|m| m > SWIMS_FROM_M);
        if !swims(at) {
            return DVec3::ZERO;
        }
        let place = place_of(frame, at, 0.0);
        // What is reckoned at the place itself is turned to the frame of the landing.
        let carried = LocalFrame::at(place).direction_to_world(self.sea_runs_m_s(place));
        let carried = frame.direction_to_local(carried) * dt;
        DVec3::new(carried.x, 0.0, carried.z)
    }

    fn is_daylight(&self, context: &ServerContext<'_>) -> bool {
        let now = self.world_time(context.clock.simulated_seconds());
        sun_elevation_rad(now, self.config.start) > SUN_RAD
    }

    /// Looks for deep enough water near a player with a beach before it. Returns a
    /// frame at the landing, the way out to sea and how far out it is in metres.
    fn deep_water_near(
        &self,
        near: Geodetic,
        rng: &mut SeededRng,
    ) -> Option<(LocalFrame, DVec3, f64)> {
        let level = Geodetic::new(near.latitude_rad, near.longitude_rad, 0.0);
        let frame = LocalFrame::at(level);
        let way = |turn: f64| DVec3::new((turn * TAU).sin(), 0.0, -(turn * TAU).cos());
        let steps = (OUT_M.1 / LOOKED_EVERY_M) as u32;
        let within_m = self.rescues.rules.within_m.max(0.0);
        let somewhere =
            |rng: &mut SeededRng| way(rng.next_f64()) * (within_m * rng.next_f64().sqrt());
        // Most of those a lifeguard goes out for are in a rip current.
        let mut in_rips = Vec::new();
        if rng.chance(self.rescues.rules.in_rip_share.clamp(0.0, 1.0)) {
            let looked_at = (0..RIP_TRIES).map(|_| somewhere(&mut *rng));
            in_rips.extend(looked_at.filter(|at| self.is_rip_at(place_of(&frame, *at, 0.0))));
            in_rips.truncate(TRIES as usize);
        }
        for number in 0..in_rips.len() + TRIES as usize {
            let at = in_rips.get(number).copied();
            let at = at.unwrap_or_else(|| somewhere(&mut *rng));
            let is_deep = self
                .depth_at(&frame, at)
                .is_some_and(|deep_m| (TROUBLE_DEPTH_M.0..TROUBLE_DEPTH_M.1).contains(&deep_m));
            if !is_deep {
                continue;
            }
            // The nearest dry sand, whichever way that is.
            let landing = (1..=steps).find_map(|step| {
                let out_m = f64::from(step) * LOOKED_EVERY_M;
                (0..WAYS).find_map(|number| {
                    let shoreward = way(f64::from(number) / f64::from(WAYS));
                    let is_dry = self
                        .depth_at(&frame, at + shoreward * out_m)
                        .is_some_and(|deep_m| deep_m < -DRY_M);
                    is_dry.then_some((shoreward, out_m + UP_THE_BEACH_M))
                })
            });
            let Some((shoreward, out_m)) = landing.filter(|(_, out_m)| *out_m >= OUT_M.0) else {
                continue;
            };
            let landing = at + shoreward * out_m;
            let is_clear = (0..=2).all(|part| {
                let between = at + shoreward * (out_m * f64::from(part) * 0.5);
                self.is_clear_of_buildings(place_of(&frame, between, 0.0), CLEAR_M)
            });
            if is_clear {
                let here = LocalFrame::at(place_of(&frame, landing, 0.0));
                let out = here.to_local(place_of(&frame, at, 0.0).to_ecef());
                let out = DVec3::new(out.x, 0.0, out.z).try_normalize()?;
                return Some((here, out, out_m));
            }
        }
        None
    }

    /// Has a swimmer near a player call for help, if there is water for one.
    fn gets_into_trouble(&mut self, rng: &mut SeededRng, context: &mut ServerContext<'_>) {
        let near: Vec<Geodetic> = self.players.values().map(|player| player.place).collect();
        let Some(near) = near.get(rng.index(near.len().max(1))) else {
            return;
        };
        let Some((frame, out, out_m)) = self.deep_water_near(*near, rng) else {
            return;
        };
        // The lifeguard comes from the side with more beach.
        let sideways = DVec3::new(-out.z, 0.0, out.x);
        let far_m = self.rescues.rules.comes_from_m;
        let room_m = |along| self.dry_along(&frame, along, far_m).length();
        let along = if room_m(sideways) < room_m(sideways * -1.0) {
            sideways * -1.0
        } else {
            sideways
        };
        let swimmer = self.appears(&frame, out * out_m, SWIMMER_COLOR, context);
        let place = place_of(&frame, swimmer.at, self.config.ocean.level_m());
        self.rescues.watch.in_trouble += 1;
        let in_rip = self.is_rip_at(place);
        self.rescues.watch.in_rips += u32::from(in_rip);
        self.rescues.now = Some(Rescue {
            frame,
            out,
            along,
            swimmer,
            guard: None,
            post: None,
            at_landing: false,
            aside: None,
            lands_at: DVec3::ZERO,
            since_s: 0.0,
            stage: Stage::Out { held_by: None },
        });
        let words = if in_rip {
            "A rip current has someone out in the water. They are calling for help."
        } else {
            "Someone is calling for help out in the water."
        };
        self.tell_of_rescue(place, words, context);
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!(
                "a swimmer is in trouble {}{out_m:.0} m off the beach and {:.0} m from a player, \
                 at {:.6}, {:.6}",
                if in_rip { "in a rip current " } else { "" },
                apart(*near, place).0,
                place.latitude_rad.to_degrees(),
                place.longitude_rad.to_degrees()
            ),
        );
    }

    fn appears(
        &self,
        frame: &LocalFrame,
        at: DVec3,
        color: [f32; 4],
        context: &mut ServerContext<'_>,
    ) -> Walker {
        let look = Appearance::Figure {
            kind: StandIn::Person,
            size: self.person_size(),
            color,
            ground_drop: 0.0,
            dents: ow_session::Dents::NONE,
        };
        let transform = Self::person_transform(place_of(frame, at, 0.0), 0.0);
        let (entity, _) = spawn_replicated(context.world, transform, look);
        Walker {
            entity,
            at,
            heading_rad: 0.0,
        }
    }

    fn tell_of_rescue(&mut self, place: Geodetic, words: &str, context: &ServerContext<'_>) {
        let until_s = context.clock.simulated_seconds() + TOLD_FOR_S;
        for player in self.players.values_mut() {
            if apart(player.place, place).0 <= TOLD_WITHIN_M {
                player.said = Some((words.to_owned(), until_s));
            }
        }
    }

    /// Puts someone where they are now: on the sand, or afloat on the waves.
    fn show_walker(
        &self,
        frame: &LocalFrame,
        walker: &Walker,
        kinds: (StandIn, StandIn),
        seconds: f64,
        world: &mut World,
    ) {
        let place = place_of(frame, walker.at, 0.0);
        let Some(floor_m) = self
            .ground
            .height_m(place.latitude_rad, place.longitude_rad)
        else {
            return;
        };
        let deep_m = self.config.ocean.level_m() - floor_m;
        let (height_m, kind) = if deep_m > SWIMS_FROM_M {
            let (east, north) = sea_map(place);
            let ocean = &self.config.ocean;
            let surface_m = ocean.height_over_m(east, north, seconds, deep_m);
            let under_m = f64::from(self.person_size().y) * SHARE_UNDER;
            ((surface_m - under_m).max(floor_m), kinds.1)
        } else {
            (floor_m, kinds.0)
        };
        let place = Geodetic::new(place.latitude_rad, place.longitude_rad, height_m);
        if let Some(transform) = world.get_mut::<Transform>(walker.entity) {
            *transform = Self::person_transform(place, walker.heading_rad);
        }
        if let Some(Appearance::Figure { kind: shown, .. }) =
            world.get_mut::<Appearance>(walker.entity)
            && *shown != kind
        {
            *shown = kind;
        }
    }

    /// How far someone goes in one step from where they are, in metres.
    fn rescue_step_m(&self, frame: &LocalFrame, at: DVec3, dt: f64) -> f64 {
        let rules = &self.rescues.rules;
        let speed_m_s = match self.depth_at(frame, at) {
            Some(deep_m) if deep_m > SWIMS_FROM_M => rules.swims_m_s,
            Some(deep_m) if deep_m > 0.2 => rules.wades_m_s,
            _ => rules.runs_m_s,
        };
        speed_m_s.max(0.1) * dt
    }

    /// Moves a rescue on by a tick. Returns it unless it is over.
    fn go_on_with_rescue(
        &mut self,
        mut rescue: Rescue,
        dt: f64,
        context: &mut ServerContext<'_>,
    ) -> Option<Rescue> {
        let rules = self.rescues.rules;
        let seconds = context.clock.simulated_seconds();
        let frame = rescue.frame;
        rescue.since_s += dt;
        let here = place_of(&frame, rescue.swimmer.at, self.config.ocean.level_m());
        let nearest_m = self
            .players
            .values()
            .map(|player| apart(player.place, here).0)
            .fold(f64::INFINITY, f64::min);
        if nearest_m > LEFT_BEHIND_M {
            end_rescue(rescue, context.world);
            return None;
        }

        if rescue.guard.is_none() && rescue.since_s >= rules.sets_out_after_s {
            rescue.post = self.nearest_post(&frame);
            let from = if let Some((number, at)) = rescue.post {
                self.rescues.watch.from_posts += 1;
                if let Some(entity) = self.rescues.posts.remove(&number) {
                    context.world.despawn(entity);
                }
                at
            } else {
                self.dry_along(&frame, rescue.along, rules.comes_from_m)
            };
            rescue.guard = Some(self.appears(&frame, from, GUARD_COLOR, context));
            let blown_at = frame.to_world(from);
            self.noise.make(NoiseKind::Whistle, blown_at, 0.0);
            context.ports.telemetry.log(
                Severity::Info,
                "play",
                &format!("a lifeguard comes running from {:.0} m away", from.length()),
            );
        }

        // The water carries whoever is in it, but nobody away from who has hold of them. Once
        // out of a rip the lifeguard knows how to come in without being carried back.
        if matches!(rescue.stage, Stage::Out { held_by: None }) {
            rescue.swimmer.at += self.carried_m(&frame, rescue.swimmer.at, dt);
        }
        if let Some(guard) = rescue.guard.as_mut()
            && (matches!(rescue.stage, Stage::Out { .. }) || rescue.aside.is_some())
        {
            guard.at += self.carried_m(&frame, guard.at, dt);
        }

        let mut brought_in_by = None;
        // How the swimmer looks out in the water, and either of them on the sand.
        let mut afloat = StandIn::Struggling;
        let (mut swimmer_stands, mut guard_stands) = (StandIn::Person, StandIn::Person);
        match rescue.stage {
            Stage::Out { held_by } => {
                let holder = held_by.and_then(|peer| self.may_hold(peer, &frame, &rescue));
                if let Some((to, player_m)) = holder {
                    afloat = StandIn::Floating;
                    let gap = to - rescue.swimmer.at;
                    let left_m = gap.length() - TOWED_BEHIND_M;
                    if left_m > 0.0 {
                        let step_m = left_m.min(PULLED_M_S * dt);
                        rescue.swimmer.at += gap * (step_m / gap.length());
                        // On their back, head first.
                        rescue.swimmer.heading_rad = (-gap.x).atan2(gap.z);
                    }
                    let shallow = |deep_m: Option<f64>| deep_m.is_some_and(|m| m < STANDS_IN_M);
                    if shallow(player_m) && shallow(self.depth_at(&frame, rescue.swimmer.at)) {
                        brought_in_by = held_by;
                        rescue.stage = Stage::Ashore(0.0);
                    }
                } else if held_by.is_some() {
                    rescue.stage = Stage::Out { held_by: None };
                }
                if let Some(guard) = rescue.guard.as_mut() {
                    let to = if rescue.at_landing {
                        rescue.swimmer.at
                    } else {
                        DVec3::ZERO
                    };
                    let step_m = self.rescue_step_m(&frame, guard.at, dt);
                    let is_near = (guard.at - rescue.swimmer.at).length() < REACHES_M;
                    if is_near {
                        guard.faces(rescue.swimmer.at);
                        if rescue.stage == (Stage::Out { held_by: None }) {
                            rescue.stage = Stage::Towed;
                            // Not against a rip, but out of it along the beach first.
                            let at = place_of(&frame, guard.at, 0.0);
                            if self.rip_m_s(at) > ASIDE_FROM_M_S {
                                let far = |way: DVec3| self.dry_along(&frame, way, ASIDE_M);
                                let beside = |way: DVec3| {
                                    self.rip_m_s(place_of(&frame, guard.at + way * ASIDE_M, 0.0))
                                };
                                let ways = [rescue.along, rescue.along * -1.0];
                                let [one, other] = ways.map(beside);
                                let way = if one <= other { ways[0] } else { ways[1] };
                                rescue.aside = Some(guard.at + way * ASIDE_M);
                                rescue.lands_at = far(way);
                            }
                        }
                    } else if guard.goes(to, step_m) {
                        rescue.at_landing = true;
                    }
                }
            }
            Stage::Towed => {
                afloat = StandIn::Floating;
                if let Some(guard) = rescue.guard.as_mut() {
                    let step_m = self
                        .rescue_step_m(&frame, guard.at, dt)
                        .min(rules.tows_m_s.max(0.1) * dt);
                    // Past the rip is enough, however far out it took them on the way.
                    if let Some(aside) = rescue.aside {
                        let along = |at: DVec3| at.dot(rescue.along);
                        let left_m = along(aside - guard.at);
                        let way = rescue.along * left_m.signum();
                        if left_m.abs() < 1.0 {
                            rescue.aside = None;
                        } else {
                            guard.goes(guard.at + way * left_m.abs(), step_m);
                        }
                    } else if guard.goes(rescue.lands_at, step_m) {
                        self.rescues.watch.by_lifeguard += 1;
                        rescue.stage = Stage::Ashore(0.0);
                        context.ports.telemetry.log(
                            Severity::Info,
                            "play",
                            &format!(
                                "a lifeguard brought a swimmer in after {:.0} s",
                                rescue.since_s
                            ),
                        );
                    }
                    rescue.swimmer.at = guard.at + rescue.out * TOWED_BEHIND_M;
                    rescue.swimmer.heading_rad = guard.heading_rad + TAU * 0.5;
                }
            }
            Stage::Ashore(treated_s) => {
                (swimmer_stands, afloat) = (StandIn::Kneeling, StandIn::Swimming);
                let mut cared_for = false;
                if let Some(guard) = rescue.guard.as_mut() {
                    let beside = rescue.swimmer.at + rescue.along * KNEELS_BESIDE_M;
                    let step_m = self.rescue_step_m(&frame, guard.at, dt);
                    if guard.goes(beside, step_m) {
                        guard.faces(rescue.swimmer.at);
                        guard_stands = StandIn::Kneeling;
                        cared_for = true;
                    }
                }
                let treated_s = if cared_for { treated_s + dt } else { treated_s };
                rescue.stage = Stage::Ashore(treated_s);
                if treated_s >= rules.treats_s {
                    self.rescues.watch.helped += 1;
                    rescue.stage = Stage::Well(0.0);
                    self.tell_of_rescue(here, "The swimmer is on their feet again.", context);
                    context.ports.telemetry.log(
                        Severity::Info,
                        "play",
                        "a swimmer who was in trouble is on their feet again",
                    );
                }
            }
            Stage::Well(walked_s) => {
                afloat = StandIn::Swimming;
                let step_m = WALKS_M_S * dt;
                let ways = [rescue.along * -1.0, rescue.along];
                let mut guard = rescue.guard.as_mut();
                if let Some((_, post)) = rescue.post
                    && let Some(guard) = guard.take()
                {
                    guard.goes(post, JOGS_M_S * dt);
                }
                let walkers = [Some(&mut rescue.swimmer), guard];
                for (walker, way) in walkers.into_iter().zip(ways) {
                    let Some(walker) = walker else { continue };
                    let next = walker.at + (way * 2.0 - rescue.out * 0.3) * step_m;
                    // On along the sand, and up it a little where the sea is near.
                    let is_dry = self.depth_at(&frame, next).is_some_and(|m| m < 0.0);
                    let to = if is_dry {
                        walker.at + way * 2.0
                    } else {
                        walker.at + (way - rescue.out * 2.0)
                    };
                    walker.goes(to, step_m);
                }
                rescue.stage = Stage::Well(walked_s + dt);
                if nearest_m > OUT_OF_SIGHT_M || walked_s > WALKS_FOR_S {
                    end_rescue(rescue, context.world);
                    return None;
                }
            }
        }
        if let Some(peer) = brought_in_by {
            self.thank_for_rescue(peer, here, context);
        }

        let shown = (swimmer_stands, afloat);
        self.show_walker(&frame, &rescue.swimmer, shown, seconds, context.world);
        if let Some(guard) = &rescue.guard {
            let shown = (guard_stands, StandIn::Swimming);
            self.show_walker(&frame, guard, shown, seconds, context.world);
        }
        Some(rescue)
    }

    /// The nearest post of a lifeguard to a landing that is near enough: its number and where
    /// it is from there.
    fn nearest_post(&self, frame: &LocalFrame) -> Option<(usize, DVec3)> {
        let posts = self.config.lifeguard_posts.iter().enumerate();
        posts
            .map(|(number, post)| {
                let at = frame.to_local(post.place.to_ecef());
                (number, DVec3::new(at.x, 0.0, at.z))
            })
            .filter(|(_, at)| at.length() <= self.rescues.rules.post_within_m)
            .min_by(|a, b| a.1.length().total_cmp(&b.1.length()))
    }

    /// Has lifeguards stand at the posts near players by day, but for the one who is out.
    fn man_posts(&mut self, context: &mut ServerContext<'_>) {
        if self.config.lifeguard_posts.is_empty() {
            return;
        }
        let is_day = self.rescues.rules.enabled >= 0.5 && self.is_daylight(context);
        let is_out = self.rescues.now.as_ref().and_then(|rescue| rescue.post);
        for number in 0..self.config.lifeguard_posts.len() {
            let Some(post) = self.config.lifeguard_posts.get(number) else {
                continue;
            };
            let (at, heading_rad) = (post.place, post.heading_rad);
            let mut players = self.players.values();
            let wanted = is_day
                && is_out.is_none_or(|(out, _)| out != number)
                && players.any(|player| apart(player.place, at).0 <= POSTS_WITHIN_M);
            let ground_m = self.ground.height_m(at.latitude_rad, at.longitude_rad);
            match (self.rescues.posts.get(&number).copied(), ground_m) {
                (Some(entity), _) if !wanted => {
                    context.world.despawn(entity);
                    self.rescues.posts.remove(&number);
                }
                (None, Some(ground_m)) if wanted => {
                    let stands = Geodetic::new(at.latitude_rad, at.longitude_rad, ground_m);
                    let frame = LocalFrame::at(stands);
                    let guard = self.appears(&frame, DVec3::ZERO, GUARD_COLOR, context);
                    if let Some(transform) = context.world.get_mut::<Transform>(guard.entity) {
                        *transform = Self::person_transform(stands, heading_rad);
                    }
                    self.rescues.posts.insert(number, guard.entity);
                }
                _ => {}
            }
        }
        self.rescues.watch.at_posts = self.rescues.posts.len() as u32;
    }

    /// The farthest place along the beach from a landing, up to so many metres,
    /// that can be run to over dry sand.
    fn dry_along(&self, frame: &LocalFrame, along: DVec3, far_m: f64) -> DVec3 {
        let steps = (far_m.max(0.0) / LOOKED_EVERY_M) as u32;
        (1..=steps)
            .map(|step| along * (f64::from(step) * LOOKED_EVERY_M))
            .take_while(|at| {
                self.depth_at(frame, *at).is_some_and(|m| m < 0.0)
                    && self.is_clear_of_buildings(place_of(frame, *at, 0.0), 1.0)
            })
            .last()
            .unwrap_or(DVec3::ZERO)
    }

    /// Where a player is who has hold of a swimmer, and how deep the water is there
    /// in metres, as long as they can hold on.
    fn may_hold(
        &self,
        peer: PeerId,
        frame: &LocalFrame,
        rescue: &Rescue,
    ) -> Option<(DVec3, Option<f64>)> {
        let player = self.players.get(&peer).filter(|player| is_free(player))?;
        let local = frame.to_local(player.place.to_ecef());
        let at = DVec3::new(local.x, 0.0, local.z);
        let is_near = (at - rescue.swimmer.at).length() < HOLD_WITHIN_M * 2.0;
        is_near.then(|| (at, self.depth_at(frame, at)))
    }

    /// Thanks a player who brought a swimmer in.
    fn thank_for_rescue(&mut self, peer: PeerId, place: Geodetic, context: &mut ServerContext<'_>) {
        self.rescues.watch.by_player += 1;
        self.tell_of_rescue(place, "The swimmer is safe on the beach.", context);
        if let Some(player) = self.players.get_mut(&peer) {
            player.said = Some((
                "You brought them in. \"Thank you. I could not get back.\"".to_owned(),
                context.clock.simulated_seconds() + TOLD_FOR_S,
            ));
        }
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            "a player brought a swimmer in who was in trouble",
        );
    }

    /// Whether a player is beside a swimmer they can take hold of, and whether they
    /// have hold of them already.
    fn swimmer_in_reach(&self, peer: PeerId, player: &super::Player) -> Option<bool> {
        let rescue = self.rescues.now.as_ref()?;
        let Stage::Out { held_by } = rescue.stage else {
            return None;
        };
        if held_by == Some(peer) {
            return Some(true);
        }
        let local = rescue.frame.to_local(player.place.to_ecef());
        let away = DVec3::new(local.x, 0.0, local.z) - rescue.swimmer.at;
        (held_by.is_none() && is_free(player) && away.length() < HOLD_WITHIN_M).then_some(false)
    }

    /// What a player beside a swimmer in trouble is told.
    pub(super) fn rescue_prompt(&self, peer: PeerId, player: &super::Player) -> Option<String> {
        let words = if self.swimmer_in_reach(peer, player)? {
            "Swim to the beach, or press E to let go"
        } else {
            "Press E to take hold of them"
        };
        Some(words.to_owned())
    }

    /// The use key beside a swimmer in trouble. Returns whether it was for that.
    pub(super) fn use_swimmer(&mut self, peer: PeerId, context: &mut ServerContext<'_>) -> bool {
        let Some(player) = self.players.get(&peer) else {
            return false;
        };
        let Some(has_hold) = self.swimmer_in_reach(peer, player) else {
            return false;
        };
        if let Some(rescue) = self.rescues.now.as_mut() {
            rescue.stage = Stage::Out {
                held_by: (!has_hold).then_some(peer),
            };
        }
        if !has_hold {
            context.ports.telemetry.log(
                Severity::Info,
                "play",
                "a player took hold of a swimmer in trouble",
            );
        }
        true
    }
}

/// Whether a player has their hands free and is in the water or on their feet.
fn is_free(player: &super::Player) -> bool {
    player.driving.is_none()
        && player.riding.is_none()
        && player.air.is_none()
        && !player.is_carried()
        && !player.composure.is_down()
        && matches!(player.character.mode, Mode::Swimming | Mode::OnFoot)
}

/// Takes everyone in a rescue out of the world.
fn end_rescue(rescue: Rescue, world: &mut World) {
    world.despawn(rescue.swimmer.entity);
    if let Some(guard) = rescue.guard {
        world.despawn(guard.entity);
    }
}
