//! Those who take houses down and build others: a few of them by day at each house where work
//! goes on, and what is heard of it.
//!
//! Which houses those are, and what stands there, follows from the day and is read from the
//! tiles ([`ow_built::HouseSite`]). Here is only who is seen at work.

use super::{APPEAR_WITHIN_M, INDOORS_BEYOND_M, Town, VANISH_BEYOND_M, apart};
use crate::play::server::PlayServer;
use crate::{ServerContext, spawn_replicated};
use ow_built::{HouseSite, HouseStage};
use ow_destruction::Material;
use ow_entity::{Entity, World};
use ow_geo::{Geodetic, TileId};
use ow_math::{DVec3, SeededRng, Vec3};
use ow_port_telemetry::Severity;
use ow_session::{Appearance, Dents, StandIn};
use ow_sound::NoiseKind;
use std::collections::BTreeMap;

/// What they wear, as linear red, green, blue and alpha. Whoever wears one of these is drawn in
/// a hard hat, trousers and boots.
pub(crate) const BUILDER_COLORS: [[f32; 4]; 3] = [
    [0.8, 0.42, 0.02, 1.0],
    [0.55, 0.7, 0.04, 1.0],
    [0.16, 0.2, 0.3, 1.0],
];
/// How long one goes on with the hammer, and how long they then look at what they did, at
/// least and at most, in seconds.
const STRIKES_S: (f64, f64) = (2.5, 7.0);
const RESTS_S: (f64, f64) = (3.0, 14.0);
/// How long it is from one blow to the next, and how long an arm is seen to strike, in seconds.
const BLOW_EVERY_S: f64 = 0.85;
const BLOW_FOR_S: f64 = 0.3;
/// How hard a blow is, in joules.
const BLOW_J: f64 = 18.0;
/// The most that are at work at one house.
const CREW_MOST: f64 = 6.0;
/// Mixed into the number of a house for who works there.
const CREW_SALT: u64 = 0x6372_6577;

/// What people say of a house near by where work goes on.
pub(super) const SITE_TALK: [&str; 3] = [
    "They are taking down the old house down the street.",
    "They are building a new house down the street. What a noise!",
    "The new house down the street is almost done.",
];

fn said_of(stage: HouseStage) -> &'static str {
    let [down, new, done] = SITE_TALK;
    match stage {
        HouseStage::ComingDown | HouseStage::Cleared => down,
        HouseStage::Finishing => done,
        _ => new,
    }
}

/// What there is of houses that are rebuilt, for checks and tools.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SiteWatch {
    /// The houses near the players that are being rebuilt, and how far each is.
    pub sites: Vec<(Geodetic, HouseStage)>,
    /// Where somebody is at work, and at what stage the house there is.
    pub at_work: Vec<(Geodetic, HouseStage)>,
    /// How many are at work in all.
    pub crew: usize,
    /// How many blows were struck.
    pub blows: u64,
}

/// Somebody at work.
struct Hand {
    entity: Entity,
    at: DVec3,
    color: [f32; 4],
    /// How long they go on with what they do, and whether that is striking, in seconds.
    left_s: f64,
    strikes: bool,
    /// How long until the next blow, in seconds.
    next_s: f64,
    is_up: bool,
}

/// Those at work at one house.
struct Crew {
    middle: Geodetic,
    stage: HouseStage,
    hands: Vec<Hand>,
    rng: SeededRng,
}

/// Everybody at work on houses.
#[derive(Default)]
pub(super) struct Crews {
    out: BTreeMap<(TileId, u32), Crew>,
    /// The places that have been looked at since a player came near, and whether somebody was
    /// to be at work there then.
    seen: BTreeMap<(TileId, u32), bool>,
    watch: SiteWatch,
}

fn look(size: Vec3, color: [f32; 4], strikes: bool) -> Appearance {
    Appearance::Figure {
        kind: if strikes {
            StandIn::Striking
        } else {
            StandIn::Person
        },
        size,
        color,
        ground_drop: 0.0,
        dents: Dents::NONE,
    }
}

/// The middle of a house where work goes on.
fn middle_of(site: &HouseSite) -> Option<Geodetic> {
    let corners = &site.house.footprint;
    let share = 1.0 / corners.len().max(1) as f64;
    let sum = (corners.iter()).fold((0.0, 0.0), |sum, at| {
        (
            sum.0 + at.latitude_deg * share,
            sum.1 + at.longitude_deg * share,
        )
    });
    let height_m = f64::from(site.house.base_m);
    (!corners.is_empty()).then(|| Geodetic::from_degrees(sum.0, sum.1, height_m))
}

/// What is struck with what at a stage.
fn heard_at(stage: HouseStage) -> Material {
    match stage {
        HouseStage::Cleared => Material::Masonry,
        HouseStage::Floored => Material::Concrete,
        _ => Material::Wood,
    }
}

impl Crew {
    fn leave(self, world: &mut World) {
        for hand in self.hands {
            world.despawn(hand.entity);
        }
    }
}

impl Town {
    /// What people say of a house within some metres that is being rebuilt.
    pub(super) fn site_talk(&self, from: Geodetic, within_m: f64) -> Option<&'static str> {
        let near = self.crews.watch.sites.iter();
        near.map(|(at, stage)| (apart(from, *at).0, *stage))
            .filter(|(away_m, _)| *away_m <= within_m)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, stage)| said_of(stage))
    }
}

impl PlayServer {
    /// Has those at work on houses come, strike and go home, for `dt` seconds.
    pub(in crate::play::server) fn step_builders(
        &mut self,
        has_time_to_look: bool,
        dt: f64,
        context: &mut ServerContext<'_>,
    ) {
        if has_time_to_look {
            self.builders_come_and_go(context);
        }
        let size = self.person_size();
        let crews = &mut self.town.crews;
        for crew in crews.out.values_mut() {
            for hand in &mut crew.hands {
                hand.left_s -= dt;
                if hand.left_s <= 0.0 {
                    hand.strikes = !hand.strikes;
                    let (least, most) = if hand.strikes { STRIKES_S } else { RESTS_S };
                    hand.left_s = crew.rng.range(least, most);
                    hand.next_s = 0.0;
                }
                hand.next_s -= dt;
                if hand.strikes && hand.next_s <= 0.0 {
                    hand.next_s = BLOW_EVERY_S;
                    crews.watch.blows += 1;
                    let noise = NoiseKind::Struck(heard_at(crew.stage), Material::Steel);
                    self.noise.make(noise, hand.at, BLOW_J);
                }
                let is_up = hand.strikes && hand.next_s > BLOW_EVERY_S - BLOW_FOR_S;
                if is_up != hand.is_up {
                    hand.is_up = is_up;
                    let _ = context
                        .world
                        .insert(hand.entity, look(size, hand.color, is_up));
                }
            }
        }
        if has_time_to_look {
            context.world.insert_resource(self.town.crews.watch.clone());
        }
    }

    fn builders_come_and_go(&mut self, context: &mut ServerContext<'_>) {
        let hours = self.local_hours(context.clock.simulated_seconds());
        let rules = self.town.turnover.rebuild;
        let skies = self.skies();
        let works_at = |at: Geodetic| rules.at_work(hours, skies.at(at.to_ecef()).rain_mm_h);
        let watchers = self.watchers();
        let near_m = |at: Geodetic| {
            let at = at.to_ecef();
            let away = watchers.iter().map(|watcher| watcher.distance(at));
            away.fold(f64::MAX, f64::min)
        };
        let mut sites: BTreeMap<(TileId, u32), (Geodetic, &HouseSite)> = BTreeMap::new();
        for tile in self.ground.built_tiles() {
            for site in &tile.changed.rebuilt.sites {
                if let Some(middle) = middle_of(site) {
                    sites.insert((tile.id, site.building), (middle, site));
                }
            }
        }
        let size = self.person_size();
        let crews = &mut self.town.crews;
        crews.watch.sites = (sites.values())
            .map(|(middle, site)| (*middle, site.stage))
            .collect();
        let gone: Vec<(TileId, u32)> = (crews.out.iter())
            .filter(|(key, crew)| {
                let away_m = near_m(crew.middle);
                let is_as_was = (sites.get(*key)).is_some_and(|(_, it)| it.stage == crew.stage);
                !is_as_was
                    || away_m > VANISH_BEYOND_M
                    || (away_m > INDOORS_BEYOND_M && !works_at(crew.middle))
            })
            .map(|(key, _)| *key)
            .collect();
        for key in gone {
            if let Some(crew) = crews.out.remove(&key) {
                crew.leave(context.world);
            }
        }
        let count = rules.crew.clamp(0.0, CREW_MOST) as usize;
        let mut seen = BTreeMap::new();
        for (key, (middle, site)) in &sites {
            let away_m = near_m(*middle);
            if away_m > APPEAR_WITHIN_M {
                continue;
            }
            let first_seen = !crews.seen.contains_key(key);
            let works = works_at(*middle);
            seen.insert(*key, works);
            let comes = works && (first_seen || away_m > INDOORS_BEYOND_M);
            if !comes
                || crews.out.contains_key(key)
                || Self::is_ceded(&self.ceded, middle.to_ecef())
            {
                continue;
            }
            let mut rng = SeededRng::new(site.house.number() ^ CREW_SALT);
            let hands: Vec<Hand> = (site.posts().into_iter().take(count))
                .map(|post| {
                    let at = post.point;
                    let (north, east) = (at.latitude_deg, at.longitude_deg);
                    let mut at = Geodetic::from_degrees(north, east, post.height_m);
                    if site.stage.has_walls() {
                        let on =
                            self.ground
                                .surface_m(at.latitude_rad, at.longitude_rad, at.height_m);
                        at.height_m = on.unwrap_or(at.height_m);
                    }
                    let color = BUILDER_COLORS[rng.index(BUILDER_COLORS.len())];
                    let place = Self::person_transform(at, post.heading_rad);
                    Hand {
                        entity: spawn_replicated(context.world, place, look(size, color, false)).0,
                        at: at.to_ecef(),
                        color,
                        left_s: rng.range(0.0, RESTS_S.1),
                        strikes: false,
                        next_s: 0.0,
                        is_up: false,
                    }
                })
                .collect();
            let line = format!(
                "{} are at work on a house ({:?}) at {:.6}, {:.6}",
                hands.len(),
                site.stage,
                middle.latitude_deg(),
                middle.longitude_deg()
            );
            context.ports.telemetry.log(Severity::Info, "play", &line);
            let crew = Crew {
                middle: *middle,
                stage: site.stage,
                hands,
                rng,
            };
            crews.out.insert(*key, crew);
        }
        crews.seen = seen;
        let at_work = crews.out.values();
        crews.watch.at_work = at_work.map(|crew| (crew.middle, crew.stage)).collect();
        crews.watch.crew = crews.out.values().map(|crew| crew.hands.len()).sum();
    }
}
