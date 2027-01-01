//! A walker who has lost their way in the hills. Somebody who was out with them waits on the
//! trail and says roughly where they were last seen; the walker calls for help now and then.
//! Whoever finds them takes them back, slowly, because they have hurt a foot. If nobody does,
//! a rescue crew fetches them in the end.

use super::super::PlayServer;
use super::super::far_rescue::Plight;
use super::super::far_rescue::spots::{aside, direction_words};
use super::super::occasions::{Figure, SEEN_WITHIN_M, is_in_reach, nearest_m};
use super::super::town::festive::{given_name, way_to};
use super::{Due, Offer, Surprise};
use crate::ServerContext;
use crate::play::server::Player;
use ow_geo::Geodetic;
use ow_math::DVec3;
use ow_port_net::PeerId;
use ow_session::StandIn;
use ow_sound::NoiseKind;
use std::f64::consts::TAU;

/// How far from a player whoever waits is, in metres.
const WAITS_AT_M: (f64, f64) = (62.0, 120.0);
/// How far from buildings the two are at least, in metres, how high over the sea, and how
/// steep the ground may be where the walker is, in radians.
const WILD_M: f64 = 70.0;
const OVER_SEA_M: f64 = 8.0;
const GENTLE_RAD: f64 = 0.42;
/// How many places are tried for each of them at a time.
const TRIES: usize = 40;
/// How near one has to be to either to talk to them, in metres.
const REACH_M: f64 = 3.0;
/// How near whoever waits the walker is back, and how close behind a player they keep, in
/// metres.
const BACK_WITHIN_M: f64 = 7.0;
const KEEPS_M: f64 = 1.8;
/// How far a player may go ahead before the walker says something, in metres, and how often
/// they do, in seconds.
const TOO_FAR_M: f64 = 16.0;
const SAYS_EVERY_S: f64 = 12.0;
/// Whoever goes farther ahead than this has left them behind, in metres: they sit down and wait
/// for somebody else.
const LEFT_BEHIND_M: f64 = 90.0;
/// How near whoever brings them back their friends are to have their share in it, in metres.
const HELPS_WITHIN_M: f64 = 60.0;
/// Nobody calls who has somebody this near, in metres.
const SEES_THEM_M: f64 = 7.0;
/// How far from every player both have to be to be gone, in metres.
const GONE_BEYOND_M: f64 = 420.0;
/// The colours of what the two wear.
const JACKET: [f32; 4] = [0.75, 0.25, 0.02, 1.0];
const SHIRT: [f32; 4] = [0.05, 0.25, 0.3, 1.0];

/// How far a search has come.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stage {
    Missing,
    /// They go with a player.
    With(PeerId),
    Back,
}

pub(super) struct Search {
    pub(super) friend: Figure,
    pub(super) hiker: Figure,
    /// The number of the walker, whom their name and looks go by.
    id: u64,
    stage: Stage,
    since_s: f64,
    calls_in_s: f64,
}

/// The search there is, if any.
#[derive(Default)]
pub(super) struct Searches {
    pub(super) now: Option<Search>,
    due: Due,
}

impl Searches {
    pub(super) fn has_one(&self) -> bool {
        self.now.is_some()
    }
}

/// So many metres as somebody says it who has not measured it.
fn about_m(away_m: f64) -> f64 {
    ((away_m / 50.0).round() * 50.0).max(50.0)
}

impl PlayServer {
    /// Whether a place is out in the hills.
    fn is_wild(&self, at: Geodetic) -> bool {
        at.height_m > self.config.ocean.level_m() + OVER_SEA_M
            && self.is_clear_of_buildings(at, WILD_M)
            && !self.town.is_driven(at)
    }

    /// Has a walker be missing near a player on foot in the hills when it is time.
    pub(super) fn look_for_hikers(
        &mut self,
        asked: Option<Surprise>,
        looked_s: f64,
        context: &mut ServerContext<'_>,
    ) {
        let players = self.watchers();
        self.surprises.search.now.take_if(|search| {
            let away_m = [&search.friend, &search.hiker]
                .map(|figure| nearest_m(&players, figure.place.to_ecef()));
            let away_m = away_m[0].min(away_m[1]);
            let is_over =
                away_m > GONE_BEYOND_M || (search.stage == Stage::Back && away_m > SEEN_WITHIN_M);
            if is_over {
                context.world.despawn(search.friend.entity);
                context.world.despawn(search.hiker.entity);
            }
            is_over
        });
        if self.surprises.search.now.is_some() {
            return;
        }
        let walkers: Vec<Geodetic> = self
            .players
            .values()
            .filter(|player| Self::is_about(player))
            .map(|player| player.place)
            .filter(|at| self.is_wild(*at))
            .collect();
        let Some(near) = self.place_among(&walkers) else {
            return;
        };
        let rules = self.surprises.rules.hiker;
        let lot = self.surprises.rng.next_f64();
        let when_s = (rules.every_s, rules.not_before_s);
        let is_due = self.surprises.search.due.step(looked_s, when_s, lot);
        if asked != Some(Surprise::LostHiker) && !is_due {
            return;
        }
        // Tried again a little later where there is no room for it.
        self.surprises.search.due.in_s = Some(20.0);
        let Some((waits, lost)) = self.lost_near(near, &players) else {
            return;
        };
        let next_s = self.surprises.waits_s(rules.every_s);
        self.surprises.search.due.in_s = Some(next_s);
        let id = self.surprises.rng.next_u64();
        let person = self.person_size();
        let turned_rad = self.surprises.rng.range(0.0, TAU);
        self.surprises.search.now = Some(Search {
            friend: Figure::new(
                context.world,
                (StandIn::Person, person, SHIRT),
                (waits, way_to(waits, lost).1),
            ),
            hiker: Figure::new(
                context.world,
                (StandIn::Sitting, person, JACKET),
                (lost, turned_rad),
            ),
            id,
            stage: Stage::Missing,
            since_s: 0.0,
            calls_in_s: 4.0,
        });
        Self::log_occasion("a walker is missing and sits", lost, context);
        Self::log_occasion("whoever waits for them stands", waits, context);
        self.tell_around(waits, context, |player| {
            let (away_m, way_rad) = way_to(player.place, waits);
            format!(
                "Somebody on the trail calls for help, {away_m:.0} m to the {}.",
                direction_words(way_rad)
            )
        });
    }

    /// Where somebody waits on a trail and where the one they lost is, both out of sight.
    fn lost_near(&mut self, near: Geodetic, players: &[DVec3]) -> Option<(Geodetic, Geodetic)> {
        let rules = self.surprises.rules.hiker;
        let least_m = rules.least_away_m.max(20.0);
        let far_m = (least_m, rules.most_away_m.max(least_m + 1.0));
        let mut trails: Vec<Geodetic> = self
            .town
            .on_paths_near(near, WAITS_AT_M)
            .into_iter()
            .filter(|at| nearest_m(players, at.to_ecef()) > SEEN_WITHIN_M)
            .collect();
        for _ in 0..TRIES {
            if trails.is_empty() {
                return None;
            }
            let waits = trails.swap_remove(self.surprises.rng.index(trails.len()));
            let height_m = self
                .ground
                .height_m(waits.latitude_rad, waits.longitude_rad);
            let Some(height_m) = height_m else {
                continue;
            };
            let waits = Geodetic { height_m, ..waits };
            if !self.is_wild(waits) {
                continue;
            }
            for _ in 0..TRIES {
                let rng = &mut self.surprises.rng;
                let (sin, cos) = rng.range(0.0, TAU).sin_cos();
                let away_m = rng.range(far_m.0, far_m.1);
                let at = aside(waits, sin * away_m, cos * away_m);
                let Some(height_m) = self.ground.height_m(at.latitude_rad, at.longitude_rad) else {
                    continue;
                };
                let at = Geodetic { height_m, ..at };
                let is_free = nearest_m(players, at.to_ecef()) > SEEN_WITHIN_M
                    && self.slope_rad(at).is_some_and(|slope| slope < GENTLE_RAD)
                    && self.is_wild(at)
                    && self.is_open(at, 1.5);
                if is_free {
                    return Some((waits, at));
                }
            }
        }
        None
    }

    /// Whom of the two a player can talk to.
    pub(super) fn hiker_offer(&self, player: &Player) -> Option<Offer> {
        let search = self.surprises.search.now.as_ref()?;
        if search.stage != Stage::Missing {
            return None;
        }
        if is_in_reach(player, search.hiker.place, REACH_M) {
            return Some(Offer::HelpHiker);
        }
        is_in_reach(player, search.friend.place, REACH_M).then_some(Offer::AskFriend)
    }

    pub(super) fn ask_friend(&mut self) -> String {
        let Some(search) = &self.surprises.search.now else {
            return String::new();
        };
        let (away_m, way_rad) = way_to(search.friend.place, search.hiker.place);
        format!(
            "{} left the trail and did not come back. Look about {:.0} m to the {}, and listen.",
            given_name(search.id),
            about_m(away_m),
            direction_words(way_rad)
        )
    }

    pub(super) fn help_hiker(&mut self, peer: PeerId) -> String {
        let Some(search) = &mut self.surprises.search.now else {
            return String::new();
        };
        search.stage = Stage::With(peer);
        search.calls_in_s = SAYS_EVERY_S;
        let (away_m, way_rad) = way_to(search.hiker.place, search.friend.place);
        format!(
            "You found me! I have hurt my foot, so go slowly. My friend waits {away_m:.0} m to the {}.",
            direction_words(way_rad)
        )
    }

    pub(super) fn search_goes_on(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let watch = &mut self.surprises.watch;
        (watch.friend, watch.hiker, watch.hiker_follows) = (None, None, false);
        let Some(mut search) = self.surprises.search.now.take() else {
            return;
        };
        let rules = self.surprises.rules.hiker;
        search.since_s += dt;
        search.calls_in_s -= dt;
        let hiker = search.hiker.place;
        match search.stage {
            Stage::Missing => {
                if search.calls_in_s <= 0.0 {
                    search.calls_in_s = rules.calls_every_s.max(2.0);
                    self.hiker_calls(hiker, context);
                }
                if search.since_s > rules.crew_after_s.max(0.0) {
                    context.world.despawn(search.friend.entity);
                    context.world.despawn(search.hiker.entity);
                    self.surprises.watch.hikers_back.1 += 1;
                    self.gets_stuck(Some(search.id), hiker, hiker, Plight::Lost, context);
                    return;
                }
            }
            Stage::With(peer) => {
                let leads = self
                    .players
                    .get(&peer)
                    .filter(|player| player.character.is_alive())
                    .map(|player| player.place)
                    .filter(|leads| way_to(hiker, *leads).0 < LEFT_BEHIND_M);
                match leads {
                    None => {
                        search.stage = Stage::Missing;
                        (search.since_s, search.calls_in_s) = (0.0, 1.0);
                        search.hiker.becomes(StandIn::Sitting, context.world);
                    }
                    Some(leads) => {
                        let (from_m, to_rad) = way_to(hiker, leads);
                        if from_m > KEEPS_M {
                            let speed_m_s = ((from_m - KEEPS_M) * 1.5 + 0.4).min(rules.walks_m_s);
                            let (sin, cos) = to_rad.sin_cos();
                            let step_m = speed_m_s * dt;
                            let next = aside(hiker, sin * step_m, cos * step_m);
                            search.hiker.becomes(StandIn::Person, context.world);
                            search.hiker.goes(next, to_rad, &self.ground, context.world);
                        }
                        if from_m > TOO_FAR_M && search.calls_in_s <= 0.0 {
                            search.calls_in_s = SAYS_EVERY_S;
                            self.tell_player(peer, "Not so fast! Wait for me.", context);
                        }
                    }
                }
                let (left_m, way_rad) = way_to(search.friend.place, search.hiker.place);
                if left_m < BACK_WITHIN_M && matches!(search.stage, Stage::With(_)) {
                    search.stage = Stage::Back;
                    let waits = search.friend.place;
                    search
                        .friend
                        .goes(waits, way_rad, &self.ground, context.world);
                    self.is_brought_back(peer, search.id, context);
                }
            }
            Stage::Back => {}
        }
        let watch = &mut self.surprises.watch;
        if search.stage != Stage::Back {
            watch.friend = Some(search.friend.place);
            watch.hiker = Some(search.hiker.place);
            watch.hiker_follows = matches!(search.stage, Stage::With(_));
        }
        self.surprises.search.now = Some(search);
    }

    /// The walker calls, and whoever is near enough hears where from.
    fn hiker_calls(&mut self, at: Geodetic, context: &mut ServerContext<'_>) {
        let within_m = self.surprises.rules.hiker.heard_within_m;
        self.noise.make(NoiseKind::Help, at.to_ecef(), 0.0);
        let hears: Vec<(PeerId, &'static str)> = self
            .players
            .iter()
            .filter(|(_, player)| Self::is_about(player))
            .filter_map(|(peer, player)| {
                let (away_m, way_rad) = way_to(player.place, at);
                (SEES_THEM_M..within_m)
                    .contains(&away_m)
                    .then(|| (*peer, direction_words(way_rad)))
            })
            .collect();
        for (peer, way) in hears {
            let words = format!("Somebody calls for help, to the {way}.");
            self.tell_player(peer, &words, context);
        }
    }

    fn is_brought_back(&mut self, peer: PeerId, id: u64, context: &mut ServerContext<'_>) {
        self.surprises.watch.hikers_back.0 += 1;
        let cents = (self.surprises.rules.hiker.reward_dollars.max(0.0) * 100.0).round() as i64;
        let said = format!(
            "{}! I was so worried. Take this for your trouble: {}.",
            given_name(id),
            ow_inventory::money_text(cents)
        );
        // Each of those who went with them has the whole of it, as on a mission.
        for helper in self.with_friends_within(peer, HELPS_WITHIN_M) {
            if let Some(player) = self.players.get_mut(&helper) {
                player.inventory.money_cents += cents;
            }
            self.tell_of_occasion(helper, said.clone(), context);
        }
    }
}
