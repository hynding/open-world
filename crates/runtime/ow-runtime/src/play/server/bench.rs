//! Sitting down on the benches along the streets and the seats in halls.
//!
//! Whoever sits gets their breath back sooner, wins back health and stops
//! aching. Any move gets them up again, and so does the bench being knocked
//! over.

use super::damage::StandingKey;
use super::offered::{BENCH_M, CHAIR_M, Sight};
use super::town::{Panel, apart_within};
use super::{PlayServer, Player};
use crate::{PlayerInputs, ServerContext};
use ow_built::CHAIR_OUT_M;
use ow_character::{Mode, RestRules};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::DVec3;
use ow_port_net::PeerId;

/// How far in front of a bench someone who gets up stands, in metres.
const STANDS_AHEAD_M: f64 = 0.8;
/// Two people sit this far apart, in metres along the bench.
const APART_M: f64 = 0.8;
/// A stick pushed less than this is not a move.
const MOVES_FROM: f32 = 0.3;

/// A place on a bench.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Sits {
    /// Which bench.
    bench: StandingKey,
    /// Which end of it: 0 or 1.
    end: usize,
    /// Where that is.
    seat: Seat,
}

/// A bench near enough to sit down on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Bench {
    pub(super) key: StandingKey,
    /// Its foot.
    pub(super) foot: Geodetic,
    /// The compass direction it faces, in radians.
    pub(super) heading_rad: f64,
    /// How people sit on it.
    pub(super) way: BenchWay,
}

/// How people sit on something.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum BenchWay {
    /// Two beside each other.
    Bench,
    /// Two on chairs that face each other over a table.
    Table,
    /// One alone, who gets up to stand `beside` it.
    Chair { beside: Geodetic },
}

impl Bench {
    /// How many people it is for.
    fn seats(&self) -> usize {
        match self.way {
            BenchWay::Chair { .. } => 1,
            BenchWay::Bench | BenchWay::Table => 2,
        }
    }

    /// Whether it is two chairs at a table.
    pub(super) fn is_a_table(&self) -> bool {
        self.way == BenchWay::Table
    }
}

/// Where whoever sits at an end of a bench is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Seat {
    /// Where their feet are, on the ground.
    pub(super) place: Geodetic,
    /// Where they stand before they sit down and once they are up.
    pub(super) before: Geodetic,
    /// The compass direction they look, in radians.
    pub(super) heading_rad: f64,
}

/// The seat at an end of a bench, 0 or 1.
pub(super) fn seat_at(bench: &Bench, end: usize) -> Seat {
    if let BenchWay::Chair { beside } = bench.way {
        return Seat {
            place: bench.foot,
            before: beside,
            heading_rad: bench.heading_rad,
        };
    }
    if bench.is_a_table() {
        // Whoever sits to the right looks to the left. They come from the street.
        let side = end as f64 * 2.0 - 1.0;
        let along_m = side * CHAIR_OUT_M;
        return Seat {
            place: by_bench(bench, 0.0, along_m),
            before: by_bench(bench, STANDS_AHEAD_M, along_m),
            heading_rad: bench.heading_rad - side * std::f64::consts::FRAC_PI_2,
        };
    }
    Seat {
        place: by_bench(bench, 0.0, end_along_m(end)),
        before: by_bench(bench, STANDS_AHEAD_M, end_along_m(end)),
        heading_rad: bench.heading_rad,
    }
}

/// Who sits, kept as a resource of the server's world for checks and tools
/// to read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BenchWatch {
    /// The benches near the players: where each is and the compass direction
    /// it faces, in radians.
    pub benches: Vec<(Geodetic, f64)>,
    /// How many players sit now.
    pub sitting: usize,
    /// How many of the people on the streets do.
    pub townspeople: usize,
    /// What [`super::damage::Damage::standing_change`] said when the benches were noted.
    of_change: u64,
}

/// A place `ahead_m` metres in front of the middle of a bench and `along_m`
/// metres along it.
pub(super) fn by_bench(bench: &Bench, ahead_m: f64, along_m: f64) -> Geodetic {
    let ahead = ow_character::heading_vector(bench.heading_rad);
    let along = DVec3::new(-ahead.z, 0.0, ahead.x);
    let at = LocalFrame::at(bench.foot).to_world(ahead * ahead_m + along * along_m);
    let at = Geodetic::from_ecef(at);
    Geodetic::new(at.latitude_rad, at.longitude_rad, bench.foot.height_m)
}

/// How far along a bench from its middle someone sits at an end of it, 0 or
/// 1, in metres.
fn end_along_m(end: usize) -> f64 {
    (end as f64 - 0.5) * APART_M
}

impl PlayServer {
    /// The ends of benches players sit on.
    pub(super) fn seats_taken(&self) -> Vec<(StandingKey, usize)> {
        self.players
            .values()
            .filter_map(|player| player.sits)
            .map(|sits| (sits.bench, sits.end))
            .collect()
    }

    /// Whether a player stands right at a free seat, so that they mean to sit down rather than to
    /// speak to whoever works near by.
    pub(super) fn is_at_a_seat(&self, player: &Player) -> bool {
        self.seat_away_m(player).is_some()
    }

    /// How far off the free seat is that a player stands right at, in metres, if there is one.
    pub(super) fn seat_away_m(&self, player: &Player) -> Option<f64> {
        const RIGHT_AT_M: f64 = 0.8;
        let (bench, end) = self.bench_near(player)?;
        let seat = seat_at(&bench, end).place.to_ecef();
        let away_m = seat.distance(player.place.to_ecef());
        (away_m <= RIGHT_AT_M).then_some(away_m)
    }

    /// The bench a player may sit down on, and which end of it is free.
    fn bench_near(&self, player: &Player) -> Option<(Bench, usize)> {
        if self.rest_rules.enabled < 0.5
            || !Self::has_hands_free(player)
            || player.character.mode != Mode::OnFoot
        {
            return None;
        }
        let taken = |bench: &Bench, end: usize| {
            self.players
                .values()
                .filter_map(|other| other.sits)
                .any(|sits| sits.bench == bench.key && sits.end == end)
                || self.town.has_seat(bench.key, end)
                || self.town.has_hall_seat(bench.key)
        };
        let here = player.place.to_ecef();
        // Whoever is far off over the ground is farther still in a straight line, or all but.
        let by_m = self.rest_rules.reach_m + 1.0;
        let is_by = |seat: &Bench| apart_within(seat.foot, player.place, by_m).is_some();
        self.damage
            .benches_near(player.place, self.rest_rules.reach_m)
            .chain(self.town.hall_seats().filter(is_by))
            .map(|bench| (bench, bench.foot.to_ecef().distance(here)))
            .filter(|(_, far)| *far <= self.rest_rules.reach_m)
            .filter_map(|(bench, far)| {
                let end = (0..bench.seats()).find(|end| !taken(&bench, *end))?;
                Some((bench, end, far))
            })
            .min_by(|a, b| a.2.total_cmp(&b.2))
            .map(|(bench, end, _)| (bench, end))
    }

    /// What the use control would do with a bench.
    pub(super) fn bench_prompt(&self, player: &Player) -> Option<String> {
        if player.sits.is_some() {
            let neighbour = self.neighbour(player);
            return Some(match neighbour.filter(|_| player.panel == Panel::Closed) {
                Some((_, who)) => {
                    let name = super::town::given(&who);
                    format!("Press E to talk to {name}. Move to get up")
                }
                None => "Move to get up".to_owned(),
            });
        }
        self.bench_near(player)
            .map(|_| "Press E to sit down".to_owned())
    }

    /// The seat those words are about.
    pub(super) fn bench_sight(&self, player: &Player) -> Option<Sight> {
        let (bench, _) = self.bench_near(player)?;
        let size_m = match bench.seats() {
            1 => CHAIR_M,
            _ => BENCH_M,
        };
        Some(Sight::spot(bench.foot, bench.heading_rad, size_m))
    }

    /// The use control by a bench. Returns whether the press was used up.
    pub(super) fn use_bench(&mut self, peer: PeerId) -> bool {
        let Some(player) = self.players.get(&peer) else {
            return false;
        };
        if player.sits.is_some() {
            if player.panel != Panel::Closed {
                if let Some(player) = self.players.get_mut(&peer) {
                    player.panel = Panel::Closed;
                }
            } else if !self.speak_to_neighbour(peer) {
                self.gets_up(peer);
            }
            return true;
        }
        let Some((bench, end)) = self.bench_near(player) else {
            return false;
        };
        if let Some(player) = self.players.get_mut(&peer) {
            player.sits = Some(Sits {
                bench: bench.key,
                end,
                seat: seat_at(&bench, end),
            });
            player.fighter.bout.call_off();
        }
        true
    }

    /// Stands a player up in front of the bench they sit on.
    fn gets_up(&mut self, peer: PeerId) {
        let Some(player) = self.players.get_mut(&peer) else {
            return;
        };
        let Some(sits) = player.sits.take() else {
            return;
        };
        let at = sits.seat.before;
        let height_m = self
            .ground
            .surface_m(at.latitude_rad, at.longitude_rad, sits.seat.place.height_m)
            .unwrap_or(sits.seat.place.height_m);
        player.place = Geodetic::new(at.latitude_rad, at.longitude_rad, height_m);
    }

    /// One tick of the players who sit.
    pub(super) fn step_benches(
        &mut self,
        inputs: &PlayerInputs,
        dt: f64,
        context: &mut ServerContext<'_>,
    ) {
        let rules = self.rest_rules;
        let full = self.character_rules;
        let mut up = Vec::new();
        // Nothing is looked for while nobody sits.
        let sits = self.players.values().any(|player| player.sits.is_some());
        let seats = || self.damage.benches().chain(self.town.hall_seats());
        let standing: Vec<StandingKey> = if sits {
            seats().map(|bench| bench.key).collect()
        } else {
            Vec::new()
        };
        for (peer, player) in &mut self.players {
            let Some(sits) = player.sits else {
                continue;
            };
            let input = inputs.of(*peer).copied().unwrap_or_default();
            let moves = input.forward.abs() > MOVES_FROM
                || input.right.abs() > MOVES_FROM
                || input.jump
                || player.composure.is_down()
                || !player.character.is_alive();
            if moves || !standing.contains(&sits.bench) {
                up.push(*peer);
                continue;
            }
            player.place = sits.seat.place;
            player.character.facing_rad = sits.seat.heading_rad;
            player.character.velocity = DVec3::ZERO;
            player.speed_m_s = 0.0;
            player.climb_m_s = 0.0;
            player.above_m = 0.0;
            rests(player, dt, &rules, &full);
        }
        for peer in up {
            self.gets_up(peer);
        }
        // Where the benches are is told anew only when something has come or gone.
        let of_change = self.damage.standing_change();
        let known = context.world.resource_mut::<BenchWatch>();
        let known = known.filter(|watch| watch.of_change == of_change);
        let benches = match known {
            Some(watch) => std::mem::take(&mut watch.benches),
            None => (self.damage.benches())
                .map(|bench| (bench.foot, bench.heading_rad))
                .collect(),
        };
        let sitting = self.players.values().filter(|it| it.sits.is_some());
        let watch = BenchWatch {
            benches,
            of_change,
            sitting: sitting.count(),
            townspeople: self.town.sitting(),
        };
        context.world.insert_resource(watch);
    }
}

/// What `dt` seconds of sitting do for a player.
fn rests(player: &mut Player, dt: f64, rules: &RestRules, full: &ow_character::CharacterRules) {
    let character = &mut player.character;
    let breath_s = full.stamina_recovery * rules.stamina_times.max(0.0) * dt;
    character.stamina_s = (character.stamina_s + breath_s).min(full.stamina_s);
    let health = full.health * rules.health_per_minute.max(0.0) * dt / 60.0;
    character.health = (character.health + health).min(full.health);
    if rules.eases_in_s > 0.0 {
        player.fighter.injuries.treat(dt / rules.eases_in_s);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_destruction::{ObjectKey, ObjectKind};
    use ow_geo::TileId;

    #[test]
    fn two_at_a_table_look_at_each_other_and_come_from_the_street() {
        let foot = Geodetic::from_degrees(34.0, -118.5, 20.0);
        let bench = Bench {
            key: (
                TileId::containing(15, foot.latitude_rad, foot.longitude_rad),
                ObjectKey::new(ObjectKind::Prop, 1),
            ),
            foot,
            heading_rad: 0.7,
            way: BenchWay::Table,
        };
        let frame = LocalFrame::at(foot);
        let [left, right] = [0, 1].map(|end| seat_at(&bench, end));
        let (a, b) = (
            frame.to_local(left.place.to_ecef()),
            frame.to_local(right.place.to_ecef()),
        );
        assert!((a.distance(b) - 2.0 * CHAIR_OUT_M).abs() < 0.01);
        let looks = ow_character::heading_vector(left.heading_rad);
        assert!(looks.dot((b - a).normalize_or(DVec3::ZERO)) > 0.99);
        assert!(looks.dot(ow_character::heading_vector(right.heading_rad)) < -0.99);
        let ahead = ow_character::heading_vector(bench.heading_rad);
        assert!(frame.to_local(left.before.to_ecef()).dot(ahead) > 0.5);
    }
}
