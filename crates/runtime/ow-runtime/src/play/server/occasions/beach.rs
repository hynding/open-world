//! A clean-up of the beach that players can help at, and weddings on the sand.
//!
//! The beach is found as the sea lions find it: by the water's edge nearest to a spot of each
//! cell of the map. The rows of cells take turns, so that no beach has everything on one day.

use super::super::PlayServer;
use super::super::town::market::solid_of;
use super::super::wildlife::{cell_of, spot_of};
use super::{
    APPEAR_WITHIN_M, Figure, Offer, SEEN_WITHIN_M, VANISH_BEYOND_M, from_there, is_in_reach,
    nearest_m,
};
use crate::ServerContext;
use crate::occasion_mesh::clean_up_solids;
use crate::occasion_mesh::{LITTER_M, TENT_M, WEDDING_M, chairs, wedding_solids};
use crate::play::server::offered::Sight;
use ow_agents::{Beat, BeatStop};
use ow_entity::World;
use ow_geo::Geodetic;
use ow_inventory::money_text;
use ow_math::{DVec3, SeededRng};
use ow_port_net::PeerId;
use ow_port_physics::{BodyId, PhysicsPort};
use ow_session::StandIn;
use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::{PI, TAU};

/// Which of the places of a cell is theirs: none that animals have.
const PLACE: u8 = 41;
/// Every so many rows of cells one has a clean-up, and the next a wedding.
const ROWS_EACH: u64 = 3;
/// How far apart two of them are at least, in metres.
const APART_M: f64 = 220.0;
/// For how many stretches of the beach a place is looked for at a time.
const PLACES_A_LOOK: usize = 3;
/// How far inland of the water's edge they may be, in metres, how far the ground may be over
/// or under their middle, and how high over the sea it has to be, in metres.
const INLAND_M: [f64; 6] = [26.0, 32.0, 20.0, 38.0, 46.0, 15.0];
const LEVEL_M: f64 = 0.28;
const OVER_SEA_M: f64 = 1.2;
/// How far they stay from buildings, in metres.
const CLEAR_M: f64 = 9.0;
/// How far from the tent the litter lies along the beach, and towards the land and the sea, in
/// metres.
const LITTER_ALONG_M: f64 = 42.0;
const LITTER_AHEAD_M: (f64, f64) = (-9.0, 17.0);
/// How far from the tent none lies, in metres.
const LITTER_FROM_M: f64 = 4.5;
/// How many places a helper goes round, and how long they kneel at one, in seconds.
const HELPER_STOPS: usize = 6;
const KNEELS_S: (f64, f64) = (4.0, 9.0);
const HELPER_M_S: (f64, f64) = (0.8, 1.15);
/// How near one has to be to pick litter up, to the table of the tent, and to the couple, in
/// metres.
const LITTER_REACH_M: f64 = 1.5;
const TENT_REACH_M: f64 = 3.0;
const COUPLE_REACH_M: f64 = 3.6;
/// The share of the chairs somebody sits on.
const CHAIRS_TAKEN: f64 = 0.85;
/// How far through a wedding the guests get up to dance, from 0 to 1.
const DANCE_FROM: f64 = 0.45;
/// How fast they go over to it, in metres per second, and how long after one another they set
/// out, in seconds.
const GUEST_M_S: f64 = 1.1;
const SETS_OUT_EVERY_S: f64 = 1.3;
/// Where the middle of the dancing is, behind the chairs, in metres, and how far from it the
/// innermost and the outermost dance.
const DANCE_AHEAD_M: f64 = -9.6;
const DANCE_ROUND_M: (f64, f64) = (2.0, 3.6);
/// How far from the middle the couple goes round as they dance, in metres, and how long once
/// round takes, in seconds.
const COUPLE_APART_M: f64 = 0.42;
const COUPLE_TURNS_S: f64 = 14.0;
/// Where the couple, whoever marries them and whoever plays stand, to the right and ahead, in
/// metres.
const COUPLE_AT_M: (f64, f64) = (0.55, 3.35);
const REGISTRAR_AT_M: (f64, f64) = (0.0, 3.95);
const PLAYER_AT_M: (f64, f64) = (3.1, 3.2);

const HELPER_SHIRT: [f32; 4] = [0.02, 0.28, 0.45, 1.0];
const TENT_CLOTH: [f32; 4] = [0.06, 0.38, 0.55, 1.0];
const ARCH_CLOTH: [f32; 4] = [0.8, 0.78, 0.74, 1.0];
const SUIT: [f32; 4] = [0.02, 0.022, 0.03, 1.0];
const GOWN: [f32; 4] = [0.82, 0.82, 0.8, 1.0];
/// What guests wear.
const DRESSES: [[f32; 4]; 7] = [
    [0.42, 0.16, 0.22, 1.0],
    [0.14, 0.3, 0.26, 1.0],
    [0.5, 0.36, 0.14, 1.0],
    [0.16, 0.22, 0.42, 1.0],
    [0.55, 0.5, 0.44, 1.0],
    [0.36, 0.2, 0.4, 1.0],
    [0.24, 0.24, 0.27, 1.0],
];
/// The colours of litter: cups and bottles.
const LITTER_COLORS: [[f32; 4]; 4] = [
    [0.6, 0.05, 0.04, 1.0],
    [0.3, 0.55, 0.62, 1.0],
    [0.62, 0.6, 0.55, 1.0],
    [0.05, 0.3, 0.12, 1.0],
];

type Cell = (i64, i64);
/// A piece of litter: the clean-up it is at, and its number there.
pub(super) type LitterAt = (Cell, usize);

/// What is held at a place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    CleanUp,
    Wedding,
}

struct Site {
    kind: Kind,
    /// The day it is held on.
    day: u64,
    at: Geodetic,
    /// Which way the sea is, as a compass direction in radians. All of it faces that way.
    seaward_rad: f64,
    solid: Option<BodyId>,
    /// The tent or the chairs, and those who stay where they are.
    still: Vec<Figure>,
    helpers: Vec<(Beat, Figure)>,
    /// The pieces of litter, by their numbers, that still lie there.
    litter: BTreeMap<usize, Figure>,
    /// The two who marry, and the guests with where each dances, to the right and ahead in
    /// metres from the middle.
    couple: Vec<Figure>,
    guests: Vec<Guest>,
}

struct Guest {
    figure: Figure,
    /// Where they go from their chair to where they dance, to the right and ahead in metres.
    way: Vec<(f64, f64)>,
    sets_out_s: f64,
}

/// What is held on the beach.
#[derive(Default)]
pub(super) struct Held {
    /// The place on the beach of each cell looked at, if it has one, with the way to the sea.
    places: BTreeMap<Cell, Option<(Geodetic, f64)>>,
    /// The cells a player has been near since it was looked at last.
    seen: BTreeSet<Cell>,
    sites: BTreeMap<Cell, Site>,
    /// The litter players have picked up, by the day, the cell and the number.
    picked: BTreeSet<(u64, Cell, usize)>,
    /// How many pieces each player has with them.
    carried: BTreeMap<PeerId, u32>,
    /// The weddings each player has wished well, by day and cell.
    wished: BTreeSet<(PeerId, u64, Cell)>,
}

impl Site {
    fn all(self) -> impl Iterator<Item = Figure> {
        self.still
            .into_iter()
            .chain(self.helpers.into_iter().map(|(_, figure)| figure))
            .chain(self.litter.into_values())
            .chain(self.couple)
            .chain(self.guests.into_iter().map(|guest| guest.figure))
    }

    fn spot(&self, at: (f64, f64)) -> Geodetic {
        from_there(self.at, self.seaward_rad, at)
    }

    /// Takes all of it away.
    fn ends(mut self, physics: &mut dyn PhysicsPort, world: &mut World) {
        if let Some(body) = self.solid.take() {
            let _ = physics.remove_body(body);
        }
        for figure in self.all() {
            world.despawn(figure.entity);
        }
    }
}

/// Where somebody is who has gone so many metres along a line, and which way they look, as a
/// direction in radians from ahead to the right; and whether they are at its end.
fn gone(line: &[(f64, f64)], mut metres: f64) -> ((f64, f64), f64, bool) {
    let mut looks_rad = 0.0;
    for pair in line.windows(2) {
        let (from, to) = (pair[0], pair[1]);
        let way = (to.0 - from.0, to.1 - from.1);
        let long_m = way.0.hypot(way.1);
        if long_m < 1e-6 {
            continue;
        }
        looks_rad = way.0.atan2(way.1);
        if metres < long_m {
            let share = metres / long_m;
            return (
                (from.0 + way.0 * share, from.1 + way.1 * share),
                looks_rad,
                false,
            );
        }
        metres -= long_m;
    }
    (line.last().copied().unwrap_or_default(), looks_rad, true)
}

fn site_rng(cell: Cell, day: u64) -> SeededRng {
    SeededRng::new(day ^ (cell.0 as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)).fork(cell.1 as u64)
}

impl Held {
    /// Lets go of what was kept of a player who has left.
    pub(in crate::play::server) fn forget(&mut self, peer: PeerId) {
        self.carried.remove(&peer);
        self.wished.retain(|(of, ..)| *of != peer);
    }
}

impl PlayServer {
    /// A level place on dry sand near the spot of a cell, with the way to the sea. `None` while
    /// the ground there has not arrived.
    fn beach_place(&self, cell: Cell) -> Option<Option<(Geodetic, f64)>> {
        let haunt = (cell.0, cell.1, PLACE);
        let spot = spot_of(
            haunt,
            &mut SeededRng::new(u64::from(PLACE)).fork(cell.0 as u64),
        );
        self.ground
            .height_m(spot.latitude_rad, spot.longitude_rad)?;
        let Some((bed, seaward_rad)) = self.bed_near(spot) else {
            return Some(None);
        };
        let sea_m = self.config.ocean.level_m();
        let half = (f64::from(WEDDING_M.x) * 0.5, f64::from(WEDDING_M.z) * 0.5);
        let place = INLAND_M.into_iter().find_map(|inland_m| {
            let on_sand = |at: (f64, f64)| {
                let at = from_there(bed, seaward_rad, (at.0, at.1 - inland_m));
                let height_m = self.ground.height_m(at.latitude_rad, at.longitude_rad)?;
                Some(Geodetic { height_m, ..at })
            };
            let middle = on_sand((0.0, 0.0))?;
            let corners = [
                (-1.0, -1.0),
                (1.0, -1.0),
                (1.0, 1.0),
                (-1.0, 1.0),
                (0.0, -2.2),
            ];
            let is_level = corners.into_iter().all(|(right, ahead)| {
                on_sand((right * half.0, ahead * half.1))
                    .is_some_and(|at| (at.height_m - middle.height_m).abs() < LEVEL_M)
            });
            let is_good = is_level
                && middle.height_m > sea_m + OVER_SEA_M
                && !self.town.is_driven(middle)
                && self.is_clear_of_buildings(middle, CLEAR_M);
            is_good.then_some((middle, seaward_rad))
        });
        Some(place)
    }

    /// Puts out what is held on the beach near the players, and takes away what is over.
    pub(super) fn look_at_the_beach(&mut self, players: &[DVec3], context: &mut ServerContext<'_>) {
        let local_hours = self.local_hours(context.clock.simulated_seconds());
        let rules = self.occasions.beach;
        // What is held at a place, by the weather of whoever is nearest to it.
        let skies = self.skies();
        let held_at = |at: DVec3| {
            let outdoors = skies.at(at).outdoor_share();
            (
                rules.clean_up_on(local_hours, outdoors),
                rules.wedding_on(local_hours, outdoors),
            )
        };
        let mut near = BTreeSet::new();
        for player in players {
            let (row, column) = cell_of(Geodetic::from_ecef(*player));
            near.extend(
                (-1..=1).flat_map(|north| (-1..=1).map(move |east| (row + north, column + east))),
            );
        }
        let held = &mut self.occasions.held;
        held.places.retain(|cell, _| near.contains(cell));
        held.seen.retain(|cell| near.contains(cell));
        let over: Vec<Cell> = held
            .sites
            .iter()
            .filter(|(_, site)| {
                let (clean_up, wedding) = held_at(site.at.to_ecef());
                let on = match site.kind {
                    Kind::CleanUp => clean_up,
                    Kind::Wedding => wedding,
                };
                let away_m = nearest_m(players, site.at.to_ecef());
                away_m > VANISH_BEYOND_M || (on != Some(site.day) && away_m > SEEN_WITHIN_M)
            })
            .map(|(cell, _)| *cell)
            .collect();
        for cell in over {
            if let Some(site) = held.sites.remove(&cell) {
                site.ends(context.ports.physics.as_mut(), context.world);
            }
        }
        let is_held = |at: &DVec3| held_at(*at) != (None, None);
        if !players.iter().any(is_held) {
            // What is held from here on begins before the eyes of whoever is there.
            held.seen = near;
            return;
        }
        // A few places are looked for at a time, and first where the ground has arrived.
        let unknown = near
            .iter()
            .filter(|cell| !self.occasions.held.places.contains_key(cell));
        let found: Vec<_> = unknown
            .filter_map(|cell| Some((*cell, self.beach_place(*cell)?)))
            .take(PLACES_A_LOOK)
            .collect();
        self.occasions.held.places.extend(found);
        for cell in near {
            let Some(Some((at, seaward_rad))) = self.occasions.held.places.get(&cell).copied()
            else {
                continue;
            };
            let away_m = nearest_m(players, at.to_ecef());
            let row = cell.0.rem_euclid(ROWS_EACH as i64) as u64;
            let held = match held_at(at.to_ecef()) {
                (Some(day), _) if (row + day).is_multiple_of(ROWS_EACH) => {
                    Some((Kind::CleanUp, day))
                }
                (_, Some(day)) if (row + day) % ROWS_EACH == 1 => Some((Kind::Wedding, day)),
                _ => None,
            };
            let is_first = self.occasions.held.seen.insert(cell);
            let Some((kind, day)) = held else { continue };
            let is_apart = self
                .occasions
                .held
                .sites
                .values()
                .all(|site| site.at.to_ecef().distance(at.to_ecef()) > APART_M);
            let comes = is_apart
                && away_m < APPEAR_WITHIN_M
                && (is_first || away_m > SEEN_WITHIN_M)
                && !Self::is_ceded(&self.ceded, at.to_ecef());
            if !comes {
                continue;
            }
            let site = match kind {
                Kind::CleanUp => self.clean_up(cell, day, (at, seaward_rad), context),
                Kind::Wedding => self.wedding(cell, day, (at, seaward_rad), context),
            };
            let what = match kind {
                Kind::CleanUp => "people clean the beach",
                Kind::Wedding => "people marry on the beach",
            };
            Self::log_occasion(what, at, context);
            self.occasions.held.sites.insert(cell, site);
        }
    }

    fn clean_up(
        &self,
        cell: Cell,
        day: u64,
        (at, seaward_rad): (Geodetic, f64),
        context: &mut ServerContext<'_>,
    ) -> Site {
        let mut rng = site_rng(cell, day);
        let sea_m = self.config.ocean.level_m();
        let dry = |spot: (f64, f64)| {
            let place = from_there(at, seaward_rad, spot);
            let height_m = self
                .ground
                .height_m(place.latitude_rad, place.longitude_rad)?;
            (height_m > sea_m + OVER_SEA_M * 0.5).then_some(Geodetic { height_m, ..place })
        };
        let spot = |rng: &mut SeededRng| {
            (0..8).find_map(|_| {
                let spot = (
                    rng.range(-LITTER_ALONG_M, LITTER_ALONG_M),
                    rng.range(LITTER_AHEAD_M.0, LITTER_AHEAD_M.1),
                );
                let is_off = spot.0.hypot(spot.1) > LITTER_FROM_M;
                dry(spot).filter(|_| is_off).map(|place| (spot, place))
            })
        };
        let person = self.person_size();
        let world = &mut *context.world;
        let tent = Figure::new(
            world,
            (StandIn::CleanUpTent, TENT_M, TENT_CLOTH),
            (at, seaward_rad),
        );
        let organiser = Figure::new(
            world,
            (StandIn::Person, person, HELPER_SHIRT),
            (from_there(at, seaward_rad, (0.3, -0.1)), seaward_rad),
        );
        let rules = self.occasions.beach;
        let mut litter = BTreeMap::new();
        for number in 0..rules.clean_up_litter.max(0.0) as usize {
            let look = (
                StandIn::Litter,
                LITTER_M,
                LITTER_COLORS[rng.index(LITTER_COLORS.len())],
            );
            let turned_rad = rng.range(0.0, TAU);
            let Some((_, place)) = spot(&mut rng) else {
                continue;
            };
            if !self.occasions.held.picked.contains(&(day, cell, number)) {
                litter.insert(number, Figure::new(world, look, (place, turned_rad)));
            }
        }
        let mut helpers = Vec::new();
        for _ in 0..rules.clean_up_helpers.max(0.0) as usize {
            let stops = (0..HELPER_STOPS)
                .filter_map(|_| {
                    let (at, _) = spot(&mut rng)?;
                    Some(BeatStop {
                        at,
                        waits_s: rng.range(KNEELS_S.0, KNEELS_S.1),
                        faces_rad: None,
                    })
                })
                .collect();
            let speed_m_s = rng.range(HELPER_M_S.0, HELPER_M_S.1);
            if let Some(beat) = Beat::new(stops, speed_m_s) {
                let look = (StandIn::Person, person, HELPER_SHIRT);
                helpers.push((beat, Figure::new(world, look, (at, seaward_rad))));
            }
        }
        Site {
            kind: Kind::CleanUp,
            day,
            at,
            seaward_rad,
            solid: solid_of(
                context.ports.physics.as_mut(),
                at,
                seaward_rad,
                &clean_up_solids(TENT_M),
            ),
            still: vec![tent, organiser],
            helpers,
            litter,
            couple: Vec::new(),
            guests: Vec::new(),
        }
    }

    fn wedding(
        &self,
        cell: Cell,
        day: u64,
        (at, seaward_rad): (Geodetic, f64),
        context: &mut ServerContext<'_>,
    ) -> Site {
        let mut rng = site_rng(cell, day);
        let person = self.person_size();
        let world = &mut *context.world;
        let mut figure = |kind, color, spot: (f64, f64), turned_rad: f64| {
            let place = from_there(at, seaward_rad, spot);
            let height_m = self
                .ground
                .height_m(place.latitude_rad, place.longitude_rad)
                .unwrap_or(at.height_m);
            let place = Geodetic { height_m, ..place };
            Figure::new(
                world,
                (kind, person, color),
                (place, seaward_rad + turned_rad),
            )
        };
        let (aside, ahead) = COUPLE_AT_M;
        let couple = vec![
            figure(StandIn::Gowned, GOWN, (-aside, ahead), PI * 0.5),
            figure(StandIn::Person, SUIT, (aside, ahead), -PI * 0.5),
        ];
        let registrar = figure(StandIn::Person, DRESSES[6], REGISTRAR_AT_M, PI);
        let plays = figure(StandIn::Strumming, DRESSES[3], PLAYER_AT_M, -PI * 0.6);
        let mut guests = Vec::new();
        for chair in chairs() {
            if !rng.chance(CHAIRS_TAKEN) {
                continue;
            }
            let number = guests.len();
            let chair = (f64::from(chair.x), f64::from(-chair.z));
            // Every other one dances in an inner ring.
            let round_m = if number.is_multiple_of(2) {
                DANCE_ROUND_M.1
            } else {
                DANCE_ROUND_M.0
            };
            let turn = number as f64 * 0.62 + rng.range(-0.1, 0.1);
            let spot = (round_m * turn.sin(), DANCE_AHEAD_M + round_m * turn.cos());
            // Out of the row to the way between the chairs, down it, and round the others.
            let row = chair.1 - 0.42;
            let way = vec![
                chair,
                (chair.0, row),
                (0.25 * chair.0.signum(), row),
                (0.25 * chair.0.signum(), -5.0),
                spot,
            ];
            let color = DRESSES[rng.index(DRESSES.len())];
            guests.push(Guest {
                figure: figure(StandIn::Sitting, color, chair, 0.0),
                way,
                sets_out_s: number as f64 * SETS_OUT_EVERY_S,
            });
        }
        let look = (StandIn::Wedding, WEDDING_M, ARCH_CLOTH);
        let chairs = Figure::new(context.world, look, (at, seaward_rad));
        Site {
            kind: Kind::Wedding,
            day,
            at,
            seaward_rad,
            solid: solid_of(
                context.ports.physics.as_mut(),
                at,
                seaward_rad,
                &wedding_solids(WEDDING_M),
            ),
            still: vec![chairs, registrar, plays],
            helpers: Vec::new(),
            litter: BTreeMap::new(),
            couple,
            guests,
        }
    }

    /// Has everybody on the beach do what they do by now.
    pub(super) fn beach_goes_on(&mut self, context: &mut ServerContext<'_>) {
        let seconds = context.clock.simulated_seconds();
        let local_hours = self.local_hours(seconds);
        let rules = self.occasions.beach;
        let ground = &self.ground;
        let world = &mut *context.world;
        for site in self.occasions.held.sites.values_mut() {
            let (at, seaward_rad) = (site.at, site.seaward_rad);
            for (beat, figure) in &mut site.helpers {
                let now = beat.at(seconds);
                let place = from_there(at, seaward_rad, now.at);
                figure.goes(place, seaward_rad + now.heading_rad, ground, world);
                figure.becomes(
                    if now.waits_at.is_some() {
                        StandIn::Kneeling
                    } else {
                        StandIn::Person
                    },
                    world,
                );
            }
            if site.kind != Kind::Wedding {
                continue;
            }
            let danced = rules.wedding_share(local_hours) - DANCE_FROM;
            let long_h = rules.wedding_until_hour - rules.wedding_from_hour;
            let danced_s = danced * long_h * 3_600.0;
            if danced_s <= 0.0 {
                continue;
            }
            for guest in &mut site.guests {
                let went_m = (danced_s - guest.sets_out_s).max(0.0) * GUEST_M_S;
                if went_m <= 0.0 {
                    continue;
                }
                let (spot, looks_rad, is_there) = gone(&guest.way, went_m);
                let looks_rad = if is_there {
                    // To the middle of the dancing.
                    (-spot.0).atan2(DANCE_AHEAD_M - spot.1)
                } else {
                    looks_rad
                };
                let place = from_there(at, seaward_rad, spot);
                let figure = &mut guest.figure;
                figure.goes(place, seaward_rad + looks_rad, ground, world);
                let kind = if is_there {
                    StandIn::Dancing
                } else {
                    StandIn::Person
                };
                figure.becomes(kind, world);
            }
            for (figure, side) in site.couple.iter_mut().zip([-1.0, 1.0]) {
                let from = (side * COUPLE_AT_M.0, COUPLE_AT_M.1);
                let middle = (0.0, DANCE_AHEAD_M);
                let way = [
                    from,
                    (side * 0.3, COUPLE_AT_M.1 - 0.8),
                    (side * 0.3, -5.0),
                    (side * COUPLE_APART_M, middle.1),
                ];
                let (mut spot, mut looks_rad, is_there) = gone(&way, danced_s * GUEST_M_S);
                if is_there {
                    // Round each other from where they come to.
                    let long_m: f64 = way
                        .windows(2)
                        .map(|pair| (pair[1].0 - pair[0].0).hypot(pair[1].1 - pair[0].1))
                        .sum();
                    let turn = (danced_s - long_m / GUEST_M_S) / COUPLE_TURNS_S * TAU;
                    let (sin, cos) = turn.sin_cos();
                    spot = (
                        side * COUPLE_APART_M * cos,
                        middle.1 - side * COUPLE_APART_M * sin,
                    );
                    looks_rad = (-spot.0).atan2(middle.1 - spot.1);
                }
                let place = from_there(at, seaward_rad, spot);
                figure.goes(place, seaward_rad + looks_rad, ground, world);
            }
        }
    }

    /// What the use control would do for a player on the beach.
    pub(super) fn beach_offer(&self, peer: PeerId, player: &super::super::Player) -> Option<Offer> {
        self.occasions
            .held
            .sites
            .iter()
            .find_map(|(cell, site)| match site.kind {
                Kind::CleanUp => {
                    let litter = site
                        .litter
                        .iter()
                        .find(|(_, piece)| is_in_reach(player, piece.place, LITTER_REACH_M));
                    if let Some((number, _)) = litter {
                        return Some(Offer::PickUp((*cell, *number)));
                    }
                    let table = site.spot((0.0, 1.2));
                    is_in_reach(player, table, TENT_REACH_M).then_some(Offer::HandIn(*cell))
                }
                Kind::Wedding => {
                    let is_new = !self
                        .occasions
                        .held
                        .wished
                        .contains(&(peer, site.day, *cell));
                    let is_near = site
                        .couple
                        .iter()
                        .any(|figure| is_in_reach(player, figure.place, COUPLE_REACH_M));
                    (is_new && is_near).then_some(Offer::Wish(*cell))
                }
            })
    }

    /// One of two who marry.
    pub(in crate::play::server) fn couple_sight(&self, cell: (i64, i64)) -> Option<Sight> {
        let site = self.occasions.held.sites.get(&cell)?;
        Some(Sight::Entity(site.couple.first()?.entity))
    }

    /// A piece of litter.
    pub(in crate::play::server) fn litter_sight(&self, (cell, number): LitterAt) -> Option<Sight> {
        let site = self.occasions.held.sites.get(&cell)?;
        Some(Sight::Entity(site.litter.get(&number)?.entity))
    }

    pub(super) fn hand_in_prompt(&self, peer: PeerId) -> String {
        match self.occasions.held.carried.get(&peer) {
            Some(1) => "Press E to hand in 1 piece of litter".to_owned(),
            Some(pieces) => format!("Press E to hand in {pieces} pieces of litter"),
            None => "Press E to ask about the beach clean-up".to_owned(),
        }
    }

    pub(super) fn pick_litter_up(
        &mut self,
        peer: PeerId,
        (cell, number): LitterAt,
        context: &mut ServerContext<'_>,
    ) -> String {
        let held = &mut self.occasions.held;
        let Some(site) = held.sites.get_mut(&cell) else {
            return String::new();
        };
        if let Some(piece) = site.litter.remove(&number) {
            context.world.despawn(piece.entity);
            held.picked.insert((site.day, cell, number));
        }
        let carried = held.carried.entry(peer).or_default();
        *carried += 1;
        match carried {
            1 => "You have 1 piece of litter. Bring it to the blue tent.".to_owned(),
            pieces => format!("You have {pieces} pieces of litter. Bring them to the blue tent."),
        }
    }

    pub(super) fn hand_litter_in(&mut self, peer: PeerId, cell: Cell) -> String {
        let held = &mut self.occasions.held;
        let left = held.sites.get(&cell).map_or(0, |site| site.litter.len());
        let each = self.occasions.beach.clean_up_pay_cents(1);
        let Some(pieces) = held.carried.remove(&peer) else {
            return if left == 0 {
                "The beach is clean here. Thank you all!".to_owned()
            } else if each > 0 {
                format!(
                    "Bring us the litter from round here: {} for each piece.",
                    money_text(each)
                )
            } else {
                "Would you help us with the litter round here?".to_owned()
            };
        };
        let cents = self.occasions.beach.clean_up_pay_cents(pieces);
        self.occasions.watch.handed_in += pieces;
        if let Some(player) = self.players.get_mut(&peer) {
            player.inventory.money_cents += cents;
        }
        if left == 0 {
            format!(
                "{} for you, and that was the last of it. Thank you!",
                money_text(cents)
            )
        } else {
            format!("{} for you. Thank you for helping!", money_text(cents))
        }
    }

    pub(super) fn wish_well(&mut self, peer: PeerId, cell: Cell) -> String {
        let held = &mut self.occasions.held;
        if let Some(site) = held.sites.get(&cell) {
            held.wished.insert((peer, site.day, cell));
        }
        self.occasions.watch.wished += 1;
        "Thank you! Stay a while and dance with us.".to_owned()
    }

    pub(super) fn note_beach(&mut self) {
        let sites = || self.occasions.held.sites.values();
        let of = |kind: Kind| {
            sites()
                .filter(|site| site.kind == kind)
                .map(|site| (site.at, site.seaward_rad))
                .collect()
        };
        let (clean_ups, weddings) = (of(Kind::CleanUp), of(Kind::Wedding));
        let pieces = sites().flat_map(|site| site.litter.values());
        let litter = pieces.map(|piece| piece.place).collect();
        let guests = || sites().flat_map(|site| &site.guests);
        let dance = guests().filter(|guest| guest.figure.kind == StandIn::Dancing);
        let guests = (guests().count(), dance.count());
        let watch = &mut self.occasions.watch;
        (watch.clean_ups, watch.weddings) = (clean_ups, weddings);
        (watch.litter, watch.guests) = (litter, guests);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn somebody_goes_along_a_line_to_its_end() {
        let line = [(0.0, 0.0), (0.0, 2.0), (3.0, 2.0)];
        assert_eq!(gone(&line, 1.0), ((0.0, 1.0), 0.0, false));
        let (at, looks_rad, is_there) = gone(&line, 3.0);
        assert!((at.0 - 1.0).abs() < 1e-9 && !is_there);
        assert!((looks_rad - PI * 0.5).abs() < 1e-9, "to the right");
        assert_eq!(gone(&line, 9.0), ((3.0, 2.0), PI * 0.5, true));
    }
}
